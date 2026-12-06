"""Teste interno em video do Contato Visual 0.9 (teste-02, base AICONTACT).

Abre os 7 videos de teste (os mesmos do teste-01), processa quadros
amostrados (640x480) e roda os modos warp, geometric, overlay,
overlay_claro (overlay com sliders de brilho alterados) E overlay_cor
(overlay com a iris azul, lente 3) nos MESMOS quadros e com os MESMOS
pontos do rosto. Mede ms/quadro (rosto + correcao separados), taxa de
deteccao, % de quadros corrigindo, quanto os olhos mudaram, luminancia
media da regiao dos olhos antes/depois (para provar o efeito dos
sliders de brilho), trocas de contato (temporizacao), acionamentos do
plano B e as novidades da 0.6: rolagem da cabeca (graus), escala da
pupila (0,5-1,2x), aviso de pouca luz, deslocamento da iris (px) e
trocas de olho aberto/fechado. Novidades da 0.7: o fade do overlay
(alfa 0,2/0,1 s, 0,5 s; some na hora quando o olho fecha) e a gravacao
da sessao (tecla R: saida com efeito em mp4 + audio, nome com data +
5 aleatorios; custo por quadro medido; arquivo verificado com
ffprobe). Novidades da 0.8: cor da iris (lente azul medida pela cor
media BGR do olho), mensagem de centro (distancia do landmark 195 ao
centro do quadro), expandir ao olhar para baixo (iris no terco de
baixo + contato ligado) e a taxa de quadros com a iris no terco de
baixo. Novidades da 0.9: contorno do rosto (vezes desenhado), contagem
regressiva 5:00 (restante no fim, corte) e indicador de baixa
resolucao. Salva quadros antes/depois (PNG) e compara com a v0.8.

Uso (com o .venv pinado — o mesmo que o Tony instala; ver
`programa/requirements.txt` e `docs/EQUIVALENCIA_AMBIENTE.md`):
    ../../repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/.venv/bin/python testar_teste02.py
        [--videos .../teste_video/videos]
        [--passo 1] [--max 300] [--threads 1] [--pular 1]

O interpretador e as versões (mediapipe/cv2/onnxruntime/numpy,
pyvirtualcam presente ou não) ficam registrados no JSON de saída
(campo "ambiente") — todo relatório cita qual interpretador rodou
o harness (certificação, item A10).

Saida: testes/resultados_teste09.json + quadros em quadros_v09/.
Roda em Linux, sem webcam e sem Windows: mede o algoritmo e a
performance nesta CPU, NAO prova como fica no Windows com webcam real.
"""

import argparse
import json
import re
import subprocess
import sys
import tempfile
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

MODOS = ("warp", "geometric", "overlay", "overlay_claro", "overlay_cor")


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


def medir_cor_olho(quadro, p):
    """Cor media BGR da regiao dos olhos (v0.8: medir a lente colorida)."""
    valores = []
    for olho in cvmod.OLHOS:
        x0, y0, x1, y1 = olho_bbox(p, olho)
        pedaco = quadro[y0:y1, x0:x1].astype(np.float32)
        if pedaco.size:
            valores.append(pedaco.reshape(-1, 3).mean(axis=0))
    if not valores:
        return [0.0, 0.0, 0.0]
    return [round(float(v), 1) for v in np.mean(valores, axis=0)]


def _tempo_fade_entrada(serie, fps):
    """Tempo (s) para o fade ir de 0 a >= 1,0 (A60: 0,5 s).

    A serie e o alfa medio do fade por quadro no modo overlay. Cada
    entrada comeca quando o fade sai de 0 e termina no primeiro
    quadro com fade >= 1,0. Depois de cheia, so conta outra entrada
    quando o fade voltar a 0 (senao cada quadro em 1,0 contaria como
    uma entrada de 1 quadro). Devolve (mediana, n_entradas,
    n_imediatas): imediata e a entrada de 1 quadro (olho fechou e
    reabriu — o ultimo tipo era Immediately, como o dele).
    """
    entradas = []
    inicio = None
    cheio = False
    for idx, valor in enumerate(serie):
        if cheio:
            if valor <= 0.0:
                cheio = False
            continue
        if inicio is None:
            if valor > 0.0:
                inicio = idx
        elif valor >= 1.0:
            entradas.append((idx - inicio) / max(fps, 1.0))
            inicio = None
            cheio = True
        elif valor <= 0.0:
            inicio = None
    if not entradas:
        return 0.0, 0, 0
    entradas.sort()
    mediana = round(float(entradas[len(entradas) // 2]), 2)
    imediatas = sum(1 for e in entradas if e <= 1.0 / max(fps, 1.0) + 0.01)
    return mediana, len(entradas), imediatas


def testar_gravacao(caminho, rosto, threads=1, pular=1, max_quadros=120):
    """Grava a saida do overlay (FFmpeg e VideoWriter) e mede o custo.

    Roda o video com o Corretor em overlay e alimenta o GravadorSessao
    com a saida (COM o efeito). Verifica o mp4 final com ffprobe
    (streams, duracao, nome no padrao data-hora + 5 aleatorios) e se
    os intermediarios ficaram na pasta (como no dele).
    """
    saida = {}
    for metodo in ("ffmpeg", "opencv", "ffmpeg_1920"):
        cap = cv2.VideoCapture(str(caminho))
        if not cap.isOpened():
            return {"video": caminho.name, "erro": "nao abriu"}
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        cfg = dict(cvmod.carregar_config())
        cfg["calibrado"] = None
        cfg["forca"] = 0.7
        cfg["modo"] = "overlay"
        corr = cvmod.Corretor(cfg, threads=threads, semente=1234)
        tmp = Path(tempfile.mkdtemp(prefix=f"grav_{metodo}_"))
        # v1.0 (A61): o terceiro metodo grava em 1920x990 (upscale com
        # letterbox), como a tela dele — mede o custo do resize e o
        # tamanho final contra a gravacao na resolucao de trabalho.
        if metodo == "ffmpeg_1920":
            grav = cvmod.GravadorSessao(pasta=tmp, tamanho_saida=(1920, 990))
        else:
            grav = cvmod.GravadorSessao(pasta=tmp)
        if metodo == "opencv":
            grav.ffmpeg = None  # forca o fallback do VideoWriter
        ok = grav.iniciar(640, 480, 30)
        n, ultimo = 0, None
        idx = 0
        while n < max_quadros:
            bom, quadro = cap.read()
            if not bom:
                break
            idx += 1
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            if pular and ultimo is not None and idx % (pular + 1) != 1:
                p = ultimo
            else:
                p = rosto.achar(quadro, tempo)
                if p is not None:
                    ultimo = p
            saida_q = corr.corrigir(quadro, p, tempo)
            grav.gravar(saida_q)
            n += 1
        cap.release()
        final = grav.parar()
        res = {"metodo": metodo, "quadros_gravados": grav.quadros,
               "quadros_escritos": grav.quadros_escritos,
               "quadros_descartados": grav.quadros_descartados,
               "ms_gravar_media": round(grav.ms_media(), 2),
               "ms_gravar_p90": round(grav.ms_p90(), 2),
               "ms_gravar_max": round(max(grav.ms_gravar), 2) if grav.ms_gravar else 0.0,
               "arquivo_final": str(final) if final else None,
               "tamanho_final_B": int(final.stat().st_size) if final and final.exists() else 0,
               "intermediarios_ficam": bool(
                   grav.tmp_video is not None and grav.tmp_video.exists())}
        if final is not None and final.exists():
            res["nome_no_padrao"] = bool(re.match(
                r"^\d{4}-\d{2}-\d{2}-\d{2}-\d{2}-\d{2}-[A-Z0-9]{5}\.mp4$",
                final.name))
            probe = subprocess.run(
                ["ffprobe", "-v", "error",
                 "-show_entries", "stream=codec_type,codec_name,width,height",
                 "-show_entries", "format=duration",
                 "-of", "json", str(final)],
                capture_output=True, text=True, timeout=30)
            try:
                dados = json.loads(probe.stdout or "{}")
                res["streams"] = [
                    (s.get("codec_type"), s.get("codec_name"))
                    for s in dados.get("streams", [])]
                res["largura_altura"] = [
                    (s.get("width"), s.get("height"))
                    for s in dados.get("streams", [])
                    if s.get("codec_type") == "video"]
                res["duracao_s"] = round(
                    float(dados.get("format", {}).get("duration", 0)), 2)
            except (ValueError, KeyError):
                res["streams"] = []
                res["largura_altura"] = []
                res["duracao_s"] = 0.0
        saida[metodo] = res
    return {"video": caminho.name, "gravacao": saida}


def processar_video(caminho, rosto, passo=1, max_quadros=300, pasta_quadros=None,
                    threads=1, pular=1, cfg_base=None):
    """Roda os 4 modos no mesmo video. Devolve dict com as metricas.

    `cfg_base`: config base para os Corretores (None = a do disco).
    Serve aos experimentos A/B da v1.0 (testar_v10.py), que passam
    uma base com um item trocado (ex.: overlay_desloc_fator=0.35)
    sem tocar no config.json do programa.
    """
    cap = cv2.VideoCapture(str(caminho))
    if not cap.isOpened():
        return {"video": caminho.name, "erro": "nao abriu"}
    fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
    total = int(cap.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
    largura = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH) or 0)
    altura = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT) or 0)

    cfg_base = dict(cfg_base) if cfg_base is not None \
        else cvmod.carregar_config()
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
        elif modo == "overlay_cor":
            # v0.8 (A67): overlay com a lente azul (lente 3) — medir a
            # cor media BGR do olho contra o overlay com a cor real.
            cfg["modo"] = "overlay"
            cfg["cor_iris"] = "azul"
        else:
            cfg["modo"] = modo
        # Semente fixa: a temporizacao e a pupila sao aleatorias como as
        # dele, mas o teste tem que medir igual toda vez.
        c = cvmod.Corretor(cfg, threads=threads, semente=1234)
        c.modo = cfg["modo"]
        corretores[modo] = c

    stats = {m: {"ms_corr": [], "corrigindo": 0, "forca": [], "diff_olho": [],
                 "frac_mudou": [], "hold": 0, "lum_antes": [], "lum_depois": [],
                 "fade": [],  # v0.7 (A60): alfa do fade do overlay por quadro
                 # v0.8 (A67/A44/A45): distancia do landmark 195 ao centro
                 # e cor media BGR do olho, por quadro.
                 "dist_centro": [], "fora_centro": 0, "cor_bgr": []}
             for m in MODOS}
    rosto_pequeno_n = 0
    terco_baixo_n = 0  # v0.8 (A45): quadros com a iris no terco de baixo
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
        # v0.8 (A45): a iris esta no terco de baixo da tela? (condicao
        # do expandEyes dele — a taxa nos videos deve ser ~0%, porque
        # a iris fica no terco de cima; ver RELATORIO_TESTE08.md).
        iris_y = float(np.mean([p_medir[468, 1], p_medir[473, 1]]))
        if iris_y > 2 * 480 / 3:
            terco_baixo_n += 1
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
            # v0.8 (A67/A44/A45): distancia ao centro e cor do olho.
            stats[modo]["dist_centro"].append(float(corr.dist_centro))
            if corr.rosto_fora_centro:
                stats[modo]["fora_centro"] += 1
            if modo in ("overlay", "overlay_cor"):
                stats[modo]["cor_bgr"].append(medir_cor_olho(saida, p_medir))
            if modo in ("overlay", "overlay_claro"):
                stats[modo]["fade"].append(float(np.mean(corr.fade)))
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
        # v0.8 (A45): quadros com a iris no terco de baixo da tela.
        "iris_terco_baixo_pct": round(
            100 * terco_baixo_n / max(n_rosto, 1), 1),
    }
    for modo, st in stats.items():
        n = max(len(st["ms_corr"]), 1)
        corr = corretores[modo]
        entrada_s, n_entradas, n_imediatas = _tempo_fade_entrada(st["fade"], fps)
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
            # Novidades 0.7 — fade do overlay (A60/A62).
            "fade_max": round(max(st["fade"]), 2) if st["fade"] else 0.0,
            "fade_passos": [int(v) for v in corr.fade_passos],
            "fade_imediato_n": [int(v) for v in corr.fade_imediato],
            "fade_entrada_s": entrada_s,
            "fade_entradas_n": n_entradas,
            "fade_entradas_imediatas_n": n_imediatas,
            # Novidades 0.8 — mensagem de centro (A44) e expandir (A45).
            "dist_centro_media_px": media(st["dist_centro"]),
            "dist_centro_p90_px": perc(st["dist_centro"], 90),
            "fora_centro_pct": round(
                100 * st["fora_centro"] / max(n_rosto, 1), 1),
            "vezes_fora_centro": int(corr.vezes_fora_centro),
            "vezes_expandir": [int(v) for v in corr.vezes_expandir],
            # Novidades 0.9 — contorno do rosto (A75), contagem 5:00
            # (A73) e indicador de baixa resolucao (A74).
            "vezes_contorno": int(corr.vezes_contorno),
            "contagem_restante_s": round(corr.contagem_restante, 1),
            "contagem_cortou": bool(corr.contagem_cortou),
            "tempo_corte_s": (round(corr.tempo_corte, 1)
                              if corr.tempo_corte is not None else None),
            "aviso_baixa_resolucao": bool(corr.aviso_baixa_resolucao),
            # Novidades 1.0 — straightFace (A41), claro automatico e
            # overlay em perfil (§5), luz reavaliada 1x/s (A38).
            "vezes_cabeca_reta": int(corr.vezes_cabeca_reta),
            "vezes_claro_auto": int(corr.vezes_claro_auto),
            "vezes_overlay_perfil": int(corr.vezes_overlay_perfil),
            "luz_avaliacoes_n": int(corr.luz_avaliacoes),
            "luz_media": (round(corr.luz_media, 3)
                          if corr.luz_media is not None else None),
            # Novidade 0.8 — cor media BGR do olho (lente azul, A67).
            "cor_olho_media_bgr": (
                [round(float(v), 1) for v in np.mean(st["cor_bgr"], axis=0)]
                if st["cor_bgr"] else [0.0, 0.0, 0.0]),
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


def ambiente_execucao():
    """Interpretador e versões que rodaram este harness (certificação A10).

    Registrado em todo JSON de saída para que o relatório cite qual
    ambiente mediu os números — o .venv pinado (mediapipe 0.10.32 +
    pyvirtualcam) é o que o Tony instala; o venv do teste_video
    (mediapipe 1.3.0, sem pyvirtualcam) mediu as v0.5–v0.9.
    """
    import mediapipe as mp
    import onnxruntime as ort
    try:
        import pyvirtualcam
        pvc = pyvirtualcam.__version__
    except Exception:
        pvc = None
    return {
        "interpretador": sys.executable,
        "python": sys.version.split()[0],
        "mediapipe": mp.__version__,
        "opencv": cv2.__version__,
        "onnxruntime": ort.__version__,
        "numpy": np.__version__,
        "pyvirtualcam": pvc,
    }


def main():
    ap = argparse.ArgumentParser(description="Teste interno em video do Contato Visual 1.0")
    ap.add_argument("--videos", default=str(VIDEOS_PADRAO))
    ap.add_argument("--passo", type=int, default=1)
    ap.add_argument("--max", type=int, default=300)
    ap.add_argument("--threads", type=int, default=1)
    ap.add_argument("--pular", type=int, default=1,
                    help="quadros sem rodar o detector (0 = todo quadro)")
    ap.add_argument("--saida", default=str(AQUI / "resultados_teste10.json"))
    ap.add_argument("--quadros", default=str(AQUI / "quadros_v10"),
                    help="pasta dos PNGs antes/depois (a v0.9 fica em quadros_v09/)")
    ap.add_argument("--sem-gravacao", action="store_true",
                    help="pula o teste de gravacao da sessao")
    ap.add_argument("--cfg", default=None,
                    help="JSON com chaves de config para sobrepor ao PADRAO "
                    "(experimentos A/B da v1.0, ex.: {\"overlay_desloc_fator\": 0.35})")
    args = ap.parse_args()

    pasta = Path(args.videos)
    arquivos = sorted(pasta.glob("*.mp4"))
    if not arquivos:
        print(f"Nenhum video em {pasta}")
        return 1
    print(f"Contato Visual {cvmod.VERSAO} — teste-02 (overlay AR) em video (Linux, sem webcam)")
    print(f"{len(arquivos)} videos, 1 em cada {args.passo} quadros, max {args.max} por video\n")

    # v0.9 (candidato) — o detector reduzido so vale se o experimento
    # de testar_v09.py adotou (PADRAO detectar_reduzido); senao, o
    # quadro inteiro, como sempre.
    cfg_h = cvmod.carregar_config()
    if args.cfg:
        cfg_h.update(json.loads(Path(args.cfg).read_text(encoding="utf-8")))
        print(f"sobreposicao de config: {args.cfg}\n")
    rosto = cvmod.Rosto(escala_deteccao=(
        float(cfg_h.get("detectar_escala", 0.5))
        if cfg_h.get("detectar_reduzido", False) else None),
        confianca_minima=(
            float(cfg_h["deteccao_confianca"])
            if cfg_h.get("deteccao_confianca") is not None else None))
    print(f"deteccao: {'reduzida 0.5x' if rosto.escala_deteccao else 'quadro inteiro'}\n")
    resultados = []
    for caminho in arquivos:
        print(f"--- {caminho.name} ---")
        t0 = time.monotonic()
        res = processar_video(caminho, rosto, args.passo, args.max,
                              Path(args.quadros), threads=args.threads,
                              pular=args.pular, cfg_base=cfg_h)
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
                  f"desloc {m['desloc_iris_x_medio_px']}/{m['desloc_iris_y_medio_px']} px  "
                  f"centro {m['dist_centro_media_px']} px "
                  f"(fora {m['fora_centro_pct']}%)  expandir {m['vezes_expandir']}")
            if modo in ("overlay", "overlay_claro"):
                print(f"  [{'fade':13s}] max {m['fade_max']}  passos "
                      f"{m['fade_passos']}  imediato {m['fade_imediato_n']}x  "
                      f"entrada {m['fade_entrada_s']} s (dele: 0,5 s; "
                      f"{m['fade_entradas_n']} entradas, "
                      f"{m['fade_entradas_imediatas_n']} imediatas)")
            if modo in ("overlay", "overlay_cor"):
                print(f"  [{'cor olho':13s}] BGR medio {m['cor_olho_media_bgr']}")
            print(f"  [{'v0.9':13s}] contorno {m['vezes_contorno']}x  "
                  f"contagem {m['contagem_restante_s']} s restantes "
                  f"(cortou {m['contagem_cortou']})  "
                  f"baixa_res {m['aviso_baixa_resolucao']}")
        print(f"  iris no terco de baixo: {res['iris_terco_baixo_pct']}% dos quadros")
        print()
    # v0.7 (A61) — gravacao da sessao: v04 (frontal) nos dois metodos.
    gravacao = None
    if not args.sem_gravacao:
        print("--- gravacao da sessao (v04, overlay) ---")
        gravacao = testar_gravacao(
            pasta / "v04_telefone_tela.mp4", rosto,
            threads=args.threads, pular=args.pular)
        for metodo, g in gravacao.get("gravacao", {}).items():
            print(f"  [{metodo:7s}] quadros {g['quadros_gravados']} "
                  f"(escritos {g['quadros_escritos']}, descartados "
                  f"{g['quadros_descartados']})  "
                  f"gravar {g['ms_gravar_media']} ms (p90 {g['ms_gravar_p90']}, "
                  f"max {g['ms_gravar_max']})  "
                  f"final {g['tamanho_final_B']} B  nome_ok {g.get('nome_no_padrao')}  "
                  f"streams {g.get('streams')} {g.get('largura_altura')}  "
                  f"duracao {g.get('duracao_s')} s  "
                  f"intermediarios {g['intermediarios_ficam']}")
        print()
    # Comparacao com a v0.9 pinada (antes/depois, mesmo ambiente):
    # warp/geometric nao podem piorar. A base e o re-run da v0.9 com
    # o .venv pinado (resultados_teste09_venv-pinado.json), nao o
    # JSON original da v0.9 (mediapipe 1.3.0) — ver EQUIVALENCIA_AMBIENTE.md.
    comparacao = None
    caminho_v09 = AQUI / "resultados_teste09_venv-pinado.json"
    if caminho_v09.exists():
        dados_v09 = json.loads(caminho_v09.read_text(encoding="utf-8"))
        lista_v09 = dados_v09["videos"] if isinstance(dados_v09, dict) else dados_v09
        v09 = {r["video"]: r for r in lista_v09}
        comparacao = {}
        print("--- comparacao com a v0.9 (venv pinado) ---")
        for res in resultados:
            ant = v09.get(res["video"], {})
            linha = {}
            for modo in ("warp", "geometric", "overlay"):
                a = ant.get(modo, {})
                linha[modo] = {
                    "corrigindo_v09": a.get("corrigindo_pct"),
                    "corrigindo_v10": res[modo]["corrigindo_pct"],
                    "ms_total_v09": a.get("ms_total_media"),
                    "ms_total_v10": res[modo]["ms_total_media"],
                    "diff_olho_v09": a.get("diff_olho_media"),
                    "diff_olho_v10": res[modo]["diff_olho_media"],
                }
            comparacao[res["video"]] = linha
            print(f"  {res['video']}: warp corrigindo "
                  f"{linha['warp']['corrigindo_v09']}% -> {linha['warp']['corrigindo_v10']}%  "
                  f"total {linha['warp']['ms_total_v09']} -> {linha['warp']['ms_total_v10']} ms;  "
                  f"overlay corrigindo {linha['overlay']['corrigindo_v09']}% -> "
                  f"{linha['overlay']['corrigindo_v10']}%  "
                  f"total {linha['overlay']['ms_total_v09']} -> {linha['overlay']['ms_total_v10']} ms  "
                  f"diff_olho {linha['overlay']['diff_olho_v09']} -> {linha['overlay']['diff_olho_v10']}")
        print()
    saida_final = {"versao": cvmod.VERSAO, "videos": resultados,
                   "gravacao": gravacao, "comparacao_v09": comparacao,
                   "ambiente": ambiente_execucao()}
    Path(args.saida).write_text(json.dumps(saida_final, indent=2, ensure_ascii=False),
                                encoding="utf-8")
    print(f"Resultados salvos em {args.saida}")
    print(f"Quadros antes/depois em {args.quadros}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
