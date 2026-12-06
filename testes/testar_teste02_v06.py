"""Teste interno em video do Contato Visual 0.6 (teste-02, base AICONTACT).

Abre os 7 videos de teste (os mesmos do teste-01), processa quadros
amostrados (640x480) e roda os modos warp, geometric, overlay E
overlay_claro (overlay com sliders de brilho alterados) nos MESMOS
quadros e com os MESMOS pontos do rosto. Mede ms/quadro (rosto +
correcao separados), taxa de deteccao, % de quadros corrigindo,
quanto os olhos mudaram, luminancia media da regiao dos olhos
antes/depois (para provar o efeito dos sliders de brilho), trocas
de contato (temporizacao), acionamentos do plano B e as novidades
da 0.6: rolagem da cabeca (graus), escala da pupila (0,5-1,2x),
aviso de pouca luz, deslocamento da iris (px) e trocas de olho
aberto/fechado. Salva quadros antes/depois (PNG).

Uso (com o venv do teste_video):
    venv/bin/python testar_teste02.py [--videos .../teste_video/videos]
        [--passo 1] [--max 300] [--threads 1] [--pular 1]

Saida: testes/resultados_teste06.json + quadros em quadros_v06/.
Roda em Linux, sem webcam e sem Windows: mede o algoritmo e a
performance nesta CPU, NAO prova como fica no Windows com webcam real.
"""

import argparse
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
PROJETO = RAIZ / "programa"
VIDEOS_PADRAO = (Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing"
                 / "projeto-contato-visual" / "teste_video" / "videos")
sys.path.insert(0, str(PROJETO))

import contato_visual as cvmod  # noqa: E402

MODOS = ("warp", "geometric", "overlay", "overlay_claro")


def olho_bbox(p, olho):
    """Retangulo (x0, y0, x1, y1) ao redor de um olho, em pixels."""
    a, b, _, cima, baixo = olho
    xs = [p[a, 0], p[b, 0], p[cima, 0], p[baixo, 0]]
    ys = [p[a, 1], p[b, 1], p[cima, 1], p[baixo, 1]]
    m = 6
    return (max(0, int(min(xs)) - m), max(0, int(min(ys)) - m),
            int(max(xs)) + m, int(max(ys)) + m)


def medir_olhos(antes, depois, p):
    """Quanto os olhos mudaram (media da diferenca absoluta na caixa do olho)."""
    diffs, fracs = [], []
    for olho in cvmod.OLHOS:
        x0, y0, x1, y1 = olho_bbox(p, olho)
        a = antes[y0:y1, x0:x1].astype(np.float32)
        d = depois[y0:y1, x0:x1].astype(np.float32)
        if a.size == 0:
            continue
        dif = np.abs(a - d).mean(axis=2)
        diffs.append(float(dif.mean()))
        fracs.append(float((dif > 10).mean()))
    if not diffs:
        return 0.0, 0.0
    return float(np.mean(diffs)), float(np.mean(fracs))


def medir_lum_olho(quadro, p):
    """Luminancia media da regiao dos olhos (para medir o efeito dos sliders)."""
    valores = []
    for olho in cvmod.OLHOS:
        x0, y0, x1, y1 = olho_bbox(p, olho)
        pedaco = quadro[y0:y1, x0:x1].astype(np.float32)
        if pedaco.size:
            valores.append(float(np.mean(
                0.114 * pedaco[:, :, 0] + 0.587 * pedaco[:, :, 1]
                + 0.299 * pedaco[:, :, 2])))
    return float(np.mean(valores)) if valores else 0.0


def processar_video(caminho, rosto, passo=1, max_quadros=300, pasta_quadros=None,
                    threads=1, pular=1):
    """Roda os 4 modos no mesmo video. Devolve dict com as metricas."""
    cap = cv2.VideoCapture(str(caminho))
    if not cap.isOpened():
        return {"video": caminho.name, "erro": "nao abriu"}
    fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
    total = int(cap.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
    largura = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH) or 0)
    altura = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT) or 0)

    cfg_base = cvmod.carregar_config()
    cfg_base["calibrado"] = None
    cfg_base["forca"] = 0.7
    corretores = {}
    for modo in MODOS:
        cfg = dict(cfg_base)
        if modo == "overlay_claro":
            cfg["modo"] = "overlay"
            cfg["brilho_iris"] = 1.5
            cfg["brilho_esclera"] = 0.7
            cfg["brilho_pupila"] = 0.6
        else:
            cfg["modo"] = modo
        # Semente fixa: a temporizacao e a pupila sao aleatorias como as
        # dele, mas o teste tem que medir igual toda vez.
        c = cvmod.Corretor(cfg, threads=threads, semente=1234)
        c.modo = cfg["modo"]
        corretores[modo] = c

    stats = {m: {"ms_corr": [], "corrigindo": 0, "forca": [], "diff_olho": [],
                 "frac_mudou": [], "hold": 0, "lum_antes": [], "lum_depois": []}
             for m in MODOS}
    rosto_pequeno_n = 0
    ms_rosto, n_amostrados, n_rosto, n_rosto_fresco = [], 0, 0, 0
    abertos, olhar_v, olhar_h, cabeca = [], [], [], []
    rolagens = []  # v0.6 (A34): rolagem da cabeca em graus, por quadro
    amostras_salvas = []  # (indice, antes, saidas, forca_warp) p/ salvar depois
    idx = 0
    ultimo_detectado = None
    while n_amostrados < max_quadros:
        ok, quadro = cap.read()
        if not ok:
            break
        idx += 1
        if (idx - 1) % passo != 0:
            continue
        quadro = cv2.resize(quadro, (640, 480))
        tempo = idx / fps
        n_amostrados += 1
        t0 = time.monotonic()
        if pular and ultimo_detectado is not None and idx % (pular + 1) != 1:
            p = ultimo_detectado
            ms_rosto.append(0.0)
        else:
            p = rosto.achar(quadro, tempo)
            ms_rosto.append((time.monotonic() - t0) * 1000)
            if p is not None:
                ultimo_detectado = p
        fresco = p is not None
        if fresco:
            n_rosto += 1
            n_rosto_fresco += 1
            p_medir = p
        else:
            ultimo = corretores["warp"].ultimo_p
            t_ultimo = corretores["warp"].tempo_ultimo_p
            if ultimo is None or t_ultimo is None or tempo - t_ultimo > 0.25:
                continue
            n_rosto += 1
            p_medir = ultimo
        abertos.append(float(np.mean([cvmod.abertura(p_medir, o) for o in cvmod.OLHOS])))
        leitura = cvmod.leitura_olhar(p_medir)
        if leitura is not None:
            olhar_v.append(float(leitura[0]))
            olhar_h.append(float(leitura[1]))
        lado_c, cima_c = cvmod.angulos_cabeca(p_medir)
        cabeca.append(float(np.hypot(lado_c, cima_c)))
        rolagens.append(float(cvmod.rolagem_cabeca(p_medir)))
        saidas = {}
        lum_antes = medir_lum_olho(quadro, p_medir)
        for modo, corr in corretores.items():
            hold_antes = corr.vezes_hold
            t1 = time.monotonic()
            saida = corr.corrigir(quadro, p if fresco else None, tempo)
            stats[modo]["ms_corr"].append((time.monotonic() - t1) * 1000)
            stats[modo]["hold"] += corr.vezes_hold - hold_antes
            stats[modo]["forca"].append(float(np.mean(corr.forca_atual)))
            if np.mean(corr.forca_atual) > 0.05:
                stats[modo]["corrigindo"] += 1
            d, f = medir_olhos(quadro, saida, p_medir)
            stats[modo]["diff_olho"].append(d)
            stats[modo]["frac_mudou"].append(f)
            stats[modo]["lum_antes"].append(lum_antes)
            stats[modo]["lum_depois"].append(medir_lum_olho(saida, p_medir))
            saidas[modo] = saida
        if corretores["warp"].rosto_pequeno:
            rosto_pequeno_n += 1
        if len(amostras_salvas) < 3:
            amostras_salvas.append((idx, quadro.copy(), dict(saidas),
                                    float(np.mean(corretores["warp"].forca_atual))))
    cap.release()

    def media(v):
        return round(float(np.mean(v)), 2) if v else 0.0

    def perc(v, q):
        return round(float(np.percentile(v, q)), 2) if v else 0.0

    res = {
        "video": caminho.name,
        "fps": round(fps, 2), "quadros_total": total,
        "resolucao_original": f"{largura}x{altura}",
        "amostrados": n_amostrados, "com_rosto": n_rosto,
        "deteccao_pct": round(100 * n_rosto_fresco / max(n_amostrados, 1), 1),
        "com_rosto_hold_pct": round(100 * n_rosto / max(n_amostrados, 1), 1),
        "ms_rosto_media": media(ms_rosto), "ms_rosto_p90": perc(ms_rosto, 90),
        "abertura_olho_media": media(abertos),
        "quadros_olho_fechado_pct": round(
            100 * sum(1 for a in abertos if a < 0.10) / max(len(abertos), 1), 1),
        "olhar_vertical_graus_media": media(olhar_v),
        "olhar_horizontal_graus_media": media(olhar_h),
        "cabeca_graus_media": media(cabeca),
        "cabeca_graus_max": round(max(cabeca), 1) if cabeca else 0.0,
        "rolagem_graus_media": media([abs(r) for r in rolagens]),
        "rolagem_graus_max": round(max([abs(r) for r in rolagens]), 1) if rolagens else 0.0,
        "rolagem_alta_pct": round(
            100 * sum(1 for r in rolagens if abs(r) > 20) / max(len(rolagens), 1), 1),
        "rosto_pequeno_pct": round(100 * rosto_pequeno_n / max(n_rosto, 1), 1),
    }
    for modo, st in stats.items():
        n = max(len(st["ms_corr"]), 1)
        corr = corretores[modo]
        res[modo] = {
            "ms_corr_media": media(st["ms_corr"]),
            "ms_corr_p90": perc(st["ms_corr"], 90),
            "ms_total_media": round(res["ms_rosto_media"] + media(st["ms_corr"]), 1),
            "corrigindo_pct": round(100 * st["corrigindo"] / max(n_rosto, 1), 1),
            "forca_media": media(st["forca"]),
            "forca_max": round(max(st["forca"]), 2) if st["forca"] else 0.0,
            "diff_olho_media": media(st["diff_olho"]),
            "frac_olho_mudou_pct": round(100 * media(st["frac_mudou"]), 1),
            "vezes_hold": st["hold"],
            "lum_olho_antes_media": media(st["lum_antes"]),
            "lum_olho_depois_media": media(st["lum_depois"]),
            "trocas_contato": corr.trocas_contato,
            "tempo_em_contato_pct": round(
                100 * corr.tempo_em_contato / max(corr.tempo_total, 1e-9), 1),
            "vezes_plano_b": corr.vezes_plano_b,
            # Novidades 0.6.
            "pupila_escala_min": round(min(corr.pupila_min_obs), 2),
            "pupila_escala_max": round(max(corr.pupila_max_obs), 2),
            "aviso_luz_baixa": bool(corr.aviso_luz_baixa),
            "desloc_iris_x_medio_px": round(
                corr.soma_desloc_x / max(corr.n_desloc, 1), 2),
            "desloc_iris_y_medio_px": round(
                corr.soma_desloc_y / max(corr.n_desloc, 1), 2),
            "trocas_olho": [int(v) for v in corr.trocas_olho],
            "cabeca_reta_final": bool(corr.cabeca_reta),
        }
    if pasta_quadros is not None and amostras_salvas:
        pasta_quadros.mkdir(parents=True, exist_ok=True)
        base = caminho.stem
        amostras_salvas.sort(key=lambda a: a[3])
        for n, (qi, antes, saidas, forc) in enumerate(amostras_salvas):
            cv2.imwrite(str(pasta_quadros / f"{base}_q{n}_antes.png"), antes)
            for modo in MODOS:
                cv2.imwrite(str(pasta_quadros / f"{base}_q{n}_{modo}.png"),
                            saidas[modo])
            faixa = np.hstack([antes] + [saidas[m] for m in MODOS])
            cv2.imwrite(str(pasta_quadros / f"{base}_q{n}_lado_a_lado.png"), faixa)
    return res


def main():
    ap = argparse.ArgumentParser(description="Teste interno em video do Contato Visual 0.6")
    ap.add_argument("--videos", default=str(VIDEOS_PADRAO))
    ap.add_argument("--passo", type=int, default=1)
    ap.add_argument("--max", type=int, default=300)
    ap.add_argument("--threads", type=int, default=1)
    ap.add_argument("--pular", type=int, default=1,
                    help="quadros sem rodar o detector (0 = todo quadro)")
    ap.add_argument("--saida", default=str(AQUI / "resultados_teste06.json"))
    ap.add_argument("--quadros", default=str(AQUI / "quadros_v06"),
                    help="pasta dos PNGs antes/depois (a v0.5 fica em quadros/)")
    args = ap.parse_args()

    pasta = Path(args.videos)
    arquivos = sorted(pasta.glob("*.mp4"))
    if not arquivos:
        print(f"Nenhum video em {pasta}")
        return 1
    print(f"Contato Visual {cvmod.VERSAO} — teste-02 (overlay AR) em video (Linux, sem webcam)")
    print(f"{len(arquivos)} videos, 1 em cada {args.passo} quadros, max {args.max} por video\n")

    rosto = cvmod.Rosto()
    resultados = []
    for caminho in arquivos:
        print(f"--- {caminho.name} ---")
        t0 = time.monotonic()
        res = processar_video(caminho, rosto, args.passo, args.max,
                              Path(args.quadros), threads=args.threads,
                              pular=args.pular)
        res["tempo_teste_s"] = round(time.monotonic() - t0, 1)
        resultados.append(res)
        print(f"  deteccao {res['deteccao_pct']}%  rosto {res['ms_rosto_media']} ms "
              f"(p90 {res['ms_rosto_p90']})  olhar V {res['olhar_vertical_graus_media']} "
              f"H {res['olhar_horizontal_graus_media']}  cabeca {res['cabeca_graus_media']} "
              f"(max {res['cabeca_graus_max']})  rolagem {res['rolagem_graus_media']} "
              f"(max {res['rolagem_graus_max']}, >20 em {res['rolagem_alta_pct']}%)")
        for modo in MODOS:
            m = res[modo]
            print(f"  [{modo:13s}] total {m['ms_total_media']} ms  corrigindo "
                  f"{m['corrigindo_pct']}%  forca {m['forca_media']} (max {m['forca_max']})  "
                  f"olho mudou {m['diff_olho_media']} / {m['frac_olho_mudou_pct']}% px  "
                  f"lum {m['lum_olho_antes_media']} -> {m['lum_olho_depois_media']}  "
                  f"trocas {m['trocas_contato']} contato {m['tempo_em_contato_pct']}%  "
                  f"planoB {m['vezes_plano_b']}x  pupila {m['pupila_escala_min']}-"
                  f"{m['pupila_escala_max']}x  luz_baixa {m['aviso_luz_baixa']}  "
                  f"desloc {m['desloc_iris_x_medio_px']}/{m['desloc_iris_y_medio_px']} px")
        print()
    Path(args.saida).write_text(json.dumps(resultados, indent=2, ensure_ascii=False),
                                encoding="utf-8")
    print(f"Resultados salvos em {args.saida}")
    print(f"Quadros antes/depois em {args.quadros}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
