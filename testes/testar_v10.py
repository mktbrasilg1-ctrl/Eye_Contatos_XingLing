#!/usr/bin/env python3
"""Experimentos da v1.0 (R-C7) — teste-02.

Roda com o .venv PINADO (mediapipe 0.10.32 + pyvirtualcam 0.15.0),
o mesmo que o Tony instala (ver EQUIVALENCIA_AMBIENTE.md):
    .../projeto-contato-visual/.venv/bin/python testar_v10.py [opcoes]

Experimentos (cada um salva seu JSON em testes/):
  E-V10-1  olho aberto: metrica dele (Quaternion.Angle - 80, 190/133/159)
           contra a nossa (razao de abertura) nos 7 videos.
  E-V10-2  custo do resize sozinho: INTER_AREA vs INTER_LINEAR,
           640x480 -> 320x240 e -> 480x270 (micro-benchmark).
  E-V10-3  luz: formula dele (media simples (r+g+b)/3) contra a nossa
           (luminancia ponderada) nos 7 videos; reavaliacao 1x/s.
  E-V10-4  ms/quadro a 1280x720 e 1920x1080 (deteccao + correcao).
  E-V10-5  deteccao em perfil: confianca minima 0,5/0,3/0,2 e
           deteccao em dois passos (0,5x -> ROI em resolucao cheia).
  E-V10-6  metrica de naturalidade v1 (deslocamento relativo + borda).

Nada aqui muda o programa: so mede. As decisoes de adotar/reverter
ficam no RELATORIO_TESTE10.md.
"""
import argparse
import json
import math
import sys
import time
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
sys.path.insert(0, str(RAIZ / "programa"))
import contato_visual as cvmod  # noqa: E402

VIDEOS = Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing" \
    / "projeto-contato-visual" / "teste_video" / "videos"
INDICADORES = AQUI  # resultados JSON agora vivem em testes/ (antes: testes/)


def v4_olho_aberto(p, olho):
    """V_4 dele, equivalente 2D/3D (A43).

    Ele: 4 objetos `lookingDownwardTracking` nas posicoes dos
    landmarks 190/133/133/159; direcao = normalizar(pos[159] -
    pos[133]); o objeto [2] recebe essa direcao como `up`;
    V_4 = Quaternion.Angle(rot[1], rot[2]) - 80. Acima de 90
    (V_4 > 10) -> eyesOpen = false; abaixo de 85 (V_4 <= 5) ->
    eyesOpen = true (histerese de 5 graus). O objeto [0] (190)
    e posicionado mas nao entra na conta do angulo.
    Aqui: o angulo entre o vetor (159 - 133) e o "para cima" da
    imagem (0, -1, 0) — o `up` do objeto [1], que nao gira.
    Devolve (V_4_2d, V_4_3d, theta_2d_graus).
    """
    _, _, _, cima, _ = olho
    a, b = olho[0], olho[1]
    # Olho esquerdo: 133 (canto externo) -> 159 (palpebra de cima).
    # Olho direito: 263 (canto externo) -> 386 (palpebra de cima).
    v2 = p[cima, :2] - p[b, :2]
    n2 = float(np.linalg.norm(v2)) or 1.0
    cos2 = float(np.clip((-v2[1]) / n2, -1.0, 1.0))  # ponto com (0,-1)
    theta2 = math.degrees(math.acos(cos2))
    v3 = p[cima] - p[b]
    n3 = float(np.linalg.norm(v3)) or 1.0
    cos3 = float(np.clip((-v3[1]) / n3, -1.0, 1.0))
    theta3 = math.degrees(math.acos(cos3))
    return theta2 - 80.0, theta3 - 80.0, theta2


def v4_olho_aberto_relativo(p, olho):
    """V_4 com o `up` relativo a cabeca (variante E-V10-1b).

    Em vez do "para cima" da imagem, usa o perpendicular ao eixo
    do olho (canto interno -> canto externo), que gira com a
    cabeca. Testa a hipotese de que os objetos `lookingDownward-
    Tracking` dele sao filhos de um pai ancorado no rosto (o
    pacote nao diz o pai dos objetos — DESCONHECIDO). Se essa
    variante nao disparar "fechado" em video frontal, ela e a
    equivalente correta; se disparar igual, a metrica dele e
    ruidosa por natureza e a nossa razao continua melhor.
    """
    _, _, _, cima, _ = olho
    a, b = olho[0], olho[1]
    eixo = p[b, :2] - p[a, :2]
    comp = float(np.linalg.norm(eixo)) or 1.0
    ao_longo = eixo / comp
    para_cima = np.array([ao_longo[1], -ao_longo[0]])  # perp., aponta p/ cima
    v = p[cima, :2] - p[b, :2]
    n = float(np.linalg.norm(v)) or 1.0
    coseno = float(np.clip(float(v @ para_cima) / n, -1.0, 1.0))
    theta = math.degrees(math.acos(coseno))
    return theta - 80.0


def exp_olho_aberto(passo=1, max_quadros=300, confianca=None):
    """E-V10-1: metrica do olho aberto dele contra a nossa."""
    rosto = cvmod.Rosto()
    if confianca is not None:
        # Rosto aceita confianca minima via config (v1.0, E-V10-5).
        rosto = cvmod.Rosto(confianca_minima=float(confianca))
    out = []
    for caminho in sorted(VIDEOS.glob("*.mp4")):
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        idx, n, ultimo = 0, 0, None
        v4_e, v4_d, v4_3d_e, razao_e, razao_d = [], [], [], [], []
        v4r_e, v4r_d = [], []
        concorda, discordam, fechado_nosso, fechado_dele = 0, 0, 0, 0
        fechado_rel = 0
        # Piscadas reais (nossa razao < 0,10): o que diz o V_4 dele nelas.
        v4_nas_piscadas, v4r_nas_piscadas = [], []
        while n < max_quadros:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n += 1
            if idx % 2 == 1 or ultimo is None:
                p = rosto.achar(quadro, tempo)
                if p is not None:
                    ultimo = p
            else:
                p = ultimo
            if p is None:
                continue
            ve2, ve3, _ = v4_olho_aberto(p, cvmod.OLHOS[0])
            vd2, vd3, _ = v4_olho_aberto(p, cvmod.OLHOS[1])
            vre = v4_olho_aberto_relativo(p, cvmod.OLHOS[0])
            vrd = v4_olho_aberto_relativo(p, cvmod.OLHOS[1])
            re = cvmod.abertura(p, cvmod.OLHOS[0])
            rd = cvmod.abertura(p, cvmod.OLHOS[1])
            v4_e.append(ve2); v4_d.append(vd2); v4_3d_e.append(ve3)
            v4r_e.append(vre); v4r_d.append(vrd)
            razao_e.append(re); razao_d.append(rd)
            # Classificacao com histerese simplificada (estado por quadro,
            # sem memoria): fechado = V_4 > 10; aberto = V_4 <= 5.
            fechado_d = (ve2 > 10.0) or (vd2 > 10.0)
            fechado_n = (re <= 0.10) or (rd <= 0.10)
            fechado_r = (vre > 10.0) or (vrd > 10.0)
            if fechado_d:
                fechado_dele += 1
            if fechado_n:
                fechado_nosso += 1
                v4_nas_piscadas.append(max(ve2, vd2))
                v4r_nas_piscadas.append(max(vre, vrd))
            if fechado_r:
                fechado_rel += 1
            if fechado_d == fechado_n:
                concorda += 1
            else:
                discordam += 1
        cap.release()
        nq = max(len(v4_e), 1)
        out.append({
            "video": caminho.name,
            "quadros_com_rosto": len(v4_e),
            "v4_esq_media": round(float(np.mean(v4_e)), 1) if v4_e else None,
            "v4_dir_media": round(float(np.mean(v4_d)), 1) if v4_d else None,
            "v4_esq_min": round(float(np.min(v4_e)), 1) if v4_e else None,
            "v4_esq_max": round(float(np.max(v4_e)), 1) if v4_e else None,
            "v4_3d_esq_media": round(float(np.mean(v4_3d_e)), 1) if v4_3d_e else None,
            "razao_esq_media": round(float(np.mean(razao_e)), 3) if razao_e else None,
            "razao_dir_media": round(float(np.mean(razao_d)), 3) if razao_d else None,
            "fechado_nosso_pct": round(100 * fechado_nosso / nq, 1),
            "fechado_dele_pct": round(100 * fechado_dele / nq, 1),
            "fechado_dele_relativo_pct": round(100 * fechado_rel / nq, 1),
            "v4_rel_esq_media": round(float(np.mean(v4r_e)), 1) if v4r_e else None,
            "v4_rel_esq_max": round(float(np.max(v4r_e)), 1) if v4r_e else None,
            "v4_nas_piscadas_media": round(float(np.mean(v4_nas_piscadas)), 1)
            if v4_nas_piscadas else None,
            "v4_rel_nas_piscadas_media": round(float(np.mean(v4r_nas_piscadas)), 1)
            if v4r_nas_piscadas else None,
            "concordancia_pct": round(100 * concorda / nq, 1),
            "discordancia_pct": round(100 * discordam / nq, 1),
        })
        print(f"  {caminho.name}: V4 esq {out[-1]['v4_esq_media']} "
              f"({out[-1]['v4_esq_min']}..{out[-1]['v4_esq_max']}) "
              f"razao {out[-1]['razao_esq_media']} "
              f"fechado nosso {out[-1]['fechado_nosso_pct']}% "
              f"dele {out[-1]['fechado_dele_pct']}% "
              f"dele_rel {out[-1]['fechado_dele_relativo_pct']}% "
              f"V4rel {out[-1]['v4_rel_esq_media']} "
              f"(max {out[-1]['v4_rel_esq_max']}) "
              f"V4 nas piscadas {out[-1]['v4_nas_piscadas_media']} "
              f"V4rel nas piscadas {out[-1]['v4_rel_nas_piscadas_media']} "
              f"concorda {out[-1]['concordancia_pct']}%")
    return out


def exp_resize():
    """E-V10-2: custo do resize sozinho."""
    rng = np.random.default_rng(0)
    quadro = rng.integers(0, 256, (480, 640, 3), dtype=np.uint8)
    quadro720 = rng.integers(0, 256, (720, 1280, 3), dtype=np.uint8)
    res = {}
    for nome, src, dst in (
            ("640x480->320x240", quadro, (320, 240)),
            ("640x480->480x270", quadro, (480, 270)),
            ("1280x720->640x360", quadro720, (640, 360)),
            ("1280x720->1280x720", quadro720, (1280, 720))):
        for interp, rot in ((cv2.INTER_AREA, "AREA"), (cv2.INTER_LINEAR, "LINEAR")):
            tempos = []
            for _ in range(200):
                t0 = time.monotonic()
                cv2.resize(src, dst, interpolation=interp)
                tempos.append((time.monotonic() - t0) * 1000)
            chave = f"{nome} {rot}"
            res[chave] = {
                "media_ms": round(float(np.mean(tempos)), 3),
                "p90_ms": round(float(np.percentile(tempos, 90)), 3),
                "max_ms": round(float(np.max(tempos)), 3),
            }
            print(f"  {chave}: media {res[chave]['media_ms']} ms "
                  f"p90 {res[chave]['p90_ms']} ms max {res[chave]['max_ms']} ms")
    return res


def exp_luz(passo=1, max_quadros=300):
    """E-V10-3: formula de luz dele contra a nossa, nos 7 videos."""
    out = []
    for caminho in sorted(VIDEOS.glob("*.mp4")):
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        idx, n = 0, 0
        simples, ponderada = [], []
        # Simulacao da corrotina dele: 1 avaliacao por segundo nos 5 s.
        amostras_1s = []
        while n < max_quadros:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n += 1
            f = quadro.astype(np.float32) / 255.0
            simples.append(float(np.mean(f)))
            ponderada.append(float(np.mean(
                0.114 * f[:, :, 0] + 0.587 * f[:, :, 1] + 0.299 * f[:, :, 2])))
            if tempo <= 5.0 and abs(tempo - round(tempo)) < 1.0 / max(fps, 1):
                amostras_1s.append(float(np.mean(f)))
        cap.release()
        out.append({
            "video": caminho.name,
            "media_simples_media": round(float(np.mean(simples)), 3),
            "media_ponderada_media": round(float(np.mean(ponderada)), 3),
            "simples_abaixo_05_pct": round(
                100 * sum(1 for v in simples if v < 0.5) / max(len(simples), 1), 1),
            "ponderada_abaixo_05_pct": round(
                100 * sum(1 for v in ponderada if v < 0.5) / max(len(ponderada), 1), 1),
            "amostras_1s_primeiros_5s": [round(v, 3) for v in amostras_1s[:5]],
            "aviso_simples_5s": bool(amostras_1s and np.mean(amostras_1s[:5]) < 0.5),
            "aviso_ponderada_5s": bool(ponderada and ponderada[0] < 0.5),
        })
        print(f"  {caminho.name}: simples {out[-1]['media_simples_media']} "
              f"ponderada {out[-1]['media_ponderada_media']} "
              f"abaixo 0,5: simples {out[-1]['simples_abaixo_05_pct']}% "
              f"ponderada {out[-1]['ponderada_abaixo_05_pct']}% "
              f"1s {out[-1]['amostras_1s_primeiros_5s']}")
    return out


def exp_resolucao(videos=("v02_olhando_tela.mp4", "v04_telefone_tela.mp4",
                          "v06_oculos_luz_fraca.mp4"),
                  max_quadros=100, pular=1):
    """E-V10-4: ms/quadro a 1280x720 e 1920x1080 (deteccao + correcao)."""
    out = []
    for larg, alt in ((1280, 720), (1920, 1080)):
        for nome_video in videos:
            caminho = VIDEOS / nome_video
            cap = cv2.VideoCapture(str(caminho))
            fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
            cfg = dict(cvmod.PADRAO)
            cfg["calibrado"] = None
            cfg["forca"] = 0.7
            rosto = cvmod.Rosto()
            corr_w = cvmod.Corretor(dict(cfg, modo="warp"), threads=1, semente=1234)
            corr_o = cvmod.Corretor(dict(cfg, modo="overlay"), threads=1, semente=1234)
            idx, n, ultimo = 0, 0, None
            ms_rosto, ms_w, ms_o, det = [], [], [], 0
            while n < max_quadros:
                ok, quadro = cap.read()
                if not ok:
                    break
                idx += 1
                quadro = cv2.resize(quadro, (larg, alt))
                tempo = idx / fps
                n += 1
                t0 = time.monotonic()
                if pular and ultimo is not None and idx % (pular + 1) != 1:
                    p = ultimo
                    ms_rosto.append(0.0)
                else:
                    p = rosto.achar(quadro, tempo)
                    ms_rosto.append((time.monotonic() - t0) * 1000)
                    if p is not None:
                        ultimo = p
                if p is not None:
                    det += 1
                    t1 = time.monotonic()
                    corr_w.corrigir(quadro, p, tempo)
                    ms_w.append((time.monotonic() - t1) * 1000)
                    t1 = time.monotonic()
                    corr_o.corrigir(quadro, p, tempo)
                    ms_o.append((time.monotonic() - t1) * 1000)
            cap.release()
            linha = {
                "resolucao": f"{larg}x{alt}", "video": nome_video,
                "quadros": n, "deteccao_pct": round(100 * det / max(n, 1), 1),
                "ms_rosto_media": round(float(np.mean(ms_rosto)), 2) if ms_rosto else 0.0,
                "ms_rosto_p90": round(float(np.percentile(ms_rosto, 90)), 2) if ms_rosto else 0.0,
                "ms_warp_media": round(float(np.mean(ms_w)), 2) if ms_w else 0.0,
                "ms_overlay_media": round(float(np.mean(ms_o)), 2) if ms_o else 0.0,
                "ms_total_warp_media": round(
                    float(np.mean(ms_rosto)) + float(np.mean(ms_w)), 2)
                if ms_rosto and ms_w else 0.0,
                "ms_total_overlay_media": round(
                    float(np.mean(ms_rosto)) + float(np.mean(ms_o)), 2)
                if ms_rosto and ms_o else 0.0,
            }
            out.append(linha)
            print(f"  {larg}x{alt} {nome_video}: det {linha['deteccao_pct']}% "
                  f"rosto {linha['ms_rosto_media']} ms (p90 {linha['ms_rosto_p90']}) "
                  f"warp {linha['ms_warp_media']} ms overlay {linha['ms_overlay_media']} ms "
                  f"total warp {linha['ms_total_warp_media']} ms "
                  f"overlay {linha['ms_total_overlay_media']} ms")
    return out


def exp_deteccao_perfil(max_quadros=300, passo=1):
    """E-V10-5: deteccao em perfil — confianca minima e dois passos.

    (a) confianca minima do FaceLandmarker (0,5 padrao / 0,3 / 0,2):
    deteccao % nos 3 videos de perfil (v01/v03/v07) e nos 4 frontais.
    (b) dois passos, como o dele (detector curto alcance primeiro):
    detectar a 0,5x, recortar o ROI do rosto em resolucao cheia e
    rodar o landmarker no recorte; medir deteccao % e ms.
    """
    out = {"confianca": [], "dois_passos": []}
    for conf in (0.5, 0.3, 0.2):
        rosto = cvmod.Rosto(confianca_minima=float(conf))
        for caminho in sorted(VIDEOS.glob("*.mp4")):
            cap = cv2.VideoCapture(str(caminho))
            fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
            idx, n, det = 0, 0, 0
            ms = []
            while n < max_quadros:
                ok, quadro = cap.read()
                if not ok:
                    break
                idx += 1
                if (idx - 1) % passo != 0:
                    continue
                quadro = cv2.resize(quadro, (640, 480))
                tempo = idx / fps
                n += 1
                t0 = time.monotonic()
                p = rosto.achar(quadro, tempo)
                ms.append((time.monotonic() - t0) * 1000)
                if p is not None:
                    det += 1
            cap.release()
            linha = {"confianca": conf, "video": caminho.name,
                     "deteccao_pct": round(100 * det / max(n, 1), 1),
                     "ms_media": round(float(np.mean(ms)), 2) if ms else 0.0}
            out["confianca"].append(linha)
            print(f"  conf {conf} {caminho.name}: det {linha['deteccao_pct']}% "
                  f"{linha['ms_media']} ms")
    # (b) dois passos: 0,5x -> ROI -> resolucao cheia.
    rosto_meio = cvmod.Rosto(escala_deteccao=0.5)
    rosto_cheio = cvmod.Rosto()
    for caminho in sorted(VIDEOS.glob("*.mp4")):
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        idx, n, det1, det2 = 0, 0, 0, 0
        ms1, ms2 = [], []
        while n < max_quadros:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n += 1
            t0 = time.monotonic()
            p_meio = rosto_meio.achar(quadro, tempo)
            ms1.append((time.monotonic() - t0) * 1000)
            if p_meio is None:
                continue
            det1 += 1
            # ROI do rosto em resolucao cheia, com margem.
            xs, ys = p_meio[:, 0], p_meio[:, 1]
            x0 = max(0, int(xs.min()) - 20); y0 = max(0, int(ys.min()) - 20)
            x1 = min(640, int(xs.max()) + 20); y1 = min(480, int(ys.max()) + 20)
            if x1 - x0 < 40 or y1 - y0 < 40:
                continue
            recorte = quadro[y0:y1, x0:x1]
            t0 = time.monotonic()
            p_roi = rosto_cheio.achar(recorte, tempo)
            ms2.append((time.monotonic() - t0) * 1000)
            if p_roi is not None:
                det2 += 1
        cap.release()
        linha = {"video": caminho.name,
                 "deteccao_passo1_pct": round(100 * det1 / max(n, 1), 1),
                 "deteccao_passo2_pct": round(100 * det2 / max(n, 1), 1),
                 "ms_passo1_media": round(float(np.mean(ms1)), 2) if ms1 else 0.0,
                 "ms_passo2_media": round(float(np.mean(ms2)), 2) if ms2 else 0.0,
                 "ms_total_media": round(
                     (float(np.mean(ms1)) if ms1 else 0.0)
                     + (float(np.mean(ms2)) if ms2 else 0.0), 2)}
        out["dois_passos"].append(linha)
        print(f"  2 passos {caminho.name}: passo1 {linha['deteccao_passo1_pct']}% "
              f"passo2 {linha['deteccao_passo2_pct']}% "
              f"ms {linha['ms_total_media']} "
              f"({linha['ms_passo1_media']} + {linha['ms_passo2_media']})")
    return out


def exp_naturalidade(max_quadros=300, passo=1, cfg_extra=None):
    """E-V10-6: metrica de naturalidade v1 (primeira versao).

    (a) deslocamento relativo: |desloc| da iris / largura do olho
    (o quanto a iris desenhada se afastou da posicao real, em
    larguras de olho). Acima de ~0,35 o olho comeca a parecer
    "colado" (o mesmo teto 0,35 que ja trava o desloc no codigo).
    (b) borda: diferenca media na coroa ao redor do disco da iris
    (r_iris x 1,0-1,3) entre a saida e o original — o quanto a
    borda do disco desenhado "aparece" (costura visivel).
    Medido no modo overlay, nos 7 videos. `cfg_extra` sobrepoe o
    PADRAO (experimentos A/B da v1.0).
    """
    out = []
    rosto = cvmod.Rosto()
    for caminho in sorted(VIDEOS.glob("*.mp4")):
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        cfg = dict(cvmod.PADRAO)
        if cfg_extra:
            cfg.update(cfg_extra)
        cfg["calibrado"] = None
        cfg["forca"] = 0.7
        cfg["modo"] = "overlay"
        corr = cvmod.Corretor(cfg, threads=1, semente=1234)
        idx, n, ultimo = 0, 0, None
        desloc_rel, bordas = [], []
        while n < max_quadros:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n += 1
            if idx % 2 == 1 or ultimo is None:
                p = rosto.achar(quadro, tempo)
                if p is not None:
                    ultimo = p
            else:
                p = ultimo
            if p is None:
                continue
            saida = corr.corrigir(quadro, p, tempo)
            if float(np.mean(corr.forca_atual)) < 0.05:
                continue
            for i, olho in enumerate(cvmod.OLHOS):
                d = corr.desloc_ultimo[i] if hasattr(corr, "desloc_ultimo") else None
                if d is None:
                    continue
                larg = float(np.linalg.norm(p[olho[1], :2] - p[olho[0], :2])) or 1.0
                desloc_rel.append(float(np.linalg.norm(d)) / larg)
                # Borda: coroa ao redor do disco da iris desenhada.
                centro = p[olho[2], :2] + d
                r = max(cvmod.diametro_iris(p, olho) / 2.0, 1.0)
                x0 = max(0, int(centro[0] - r * 1.4)); x1 = min(640, int(centro[0] + r * 1.4))
                y0 = max(0, int(centro[1] - r * 1.4)); y1 = min(480, int(centro[1] + r * 1.4))
                if x1 - x0 < 4 or y1 - y0 < 4:
                    continue
                yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32)
                dist = np.hypot(xx - centro[0], yy - centro[1])
                coroa = (dist >= r * 1.0) & (dist <= r * 1.3)
                if int(coroa.sum()) < 5:
                    continue
                dif = np.abs(saida[y0:y1, x0:x1].astype(np.float32)
                             - quadro[y0:y1, x0:x1].astype(np.float32)).mean(axis=2)
                bordas.append(float(dif[coroa].mean()))
        cap.release()
        out.append({
            "video": caminho.name,
            "desloc_rel_medio": round(float(np.mean(desloc_rel)), 3) if desloc_rel else 0.0,
            "desloc_rel_p90": round(float(np.percentile(desloc_rel, 90)), 3) if desloc_rel else 0.0,
            "desloc_rel_max": round(float(np.max(desloc_rel)), 3) if desloc_rel else 0.0,
            "borda_media": round(float(np.mean(bordas)), 2) if bordas else 0.0,
            "borda_p90": round(float(np.percentile(bordas, 90)), 2) if bordas else 0.0,
        })
        print(f"  {caminho.name}: desloc_rel {out[-1]['desloc_rel_medio']} "
              f"(p90 {out[-1]['desloc_rel_p90']}, max {out[-1]['desloc_rel_max']}) "
              f"borda {out[-1]['borda_media']} (p90 {out[-1]['borda_p90']})")
    return out


def main():
    ap = argparse.ArgumentParser(description="Experimentos da v1.0 (R-C7)")
    ap.add_argument("--exp", default="todos",
                    choices=["todos", "olho", "resize", "luz", "resolucao",
                             "deteccao", "naturalidade", "centragem",
                             "desloc", "perfil", "claro_max"])
    ap.add_argument("--max", type=int, default=300)
    args = ap.parse_args()
    tudo = {}
    if args.exp in ("todos", "olho"):
        print("--- E-V10-1 olho aberto (dele x nosso) ---")
        tudo["olho_aberto"] = exp_olho_aberto(max_quadros=args.max)
        (INDICADORES / "resultados_v10_olho_aberto.json").write_text(
            json.dumps(tudo["olho_aberto"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "resize"):
        print("--- E-V10-2 custo do resize ---")
        tudo["resize"] = exp_resize()
        (INDICADORES / "resultados_v10_resize.json").write_text(
            json.dumps(tudo["resize"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "luz"):
        print("--- E-V10-3 luz (dele x nossa) ---")
        tudo["luz"] = exp_luz(max_quadros=args.max)
        (INDICADORES / "resultados_v10_luz.json").write_text(
            json.dumps(tudo["luz"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "resolucao"):
        print("--- E-V10-4 ms a 1280x720 e 1920x1080 ---")
        tudo["resolucao"] = exp_resolucao(max_quadros=100)
        (INDICADORES / "resultados_v10_resolucao.json").write_text(
            json.dumps(tudo["resolucao"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "deteccao"):
        print("--- E-V10-5 deteccao em perfil ---")
        tudo["deteccao"] = exp_deteccao_perfil(max_quadros=args.max)
        (INDICADORES / "resultados_v10_deteccao.json").write_text(
            json.dumps(tudo["deteccao"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "naturalidade"):
        print("--- E-V10-6 naturalidade v1 ---")
        tudo["naturalidade"] = exp_naturalidade(max_quadros=args.max)
        (INDICADORES / "resultados_v10_naturalidade.json").write_text(
            json.dumps(tudo["naturalidade"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "centragem"):
        print("--- E-V10-7 centragem (A41) ---")
        tudo["centragem"] = exp_ab_centragem(max_quadros=200)
        (INDICADORES / "resultados_v10_centragem.json").write_text(
            json.dumps(tudo["centragem"], indent=2, ensure_ascii=False,
                       default=str),
            encoding="utf-8")
    if args.exp in ("todos", "desloc"):
        print("--- E-V10-8 desloc x 0,35 (§5) ---")
        tudo["desloc"] = exp_ab_desloc(max_quadros=200)
        (INDICADORES / "resultados_v10_desloc.json").write_text(
            json.dumps(tudo["desloc"], indent=2, ensure_ascii=False,
                       default=str),
            encoding="utf-8")
    if args.exp in ("todos", "perfil"):
        print("--- E-V10-9 overlay em perfil (§5) ---")
        tudo["perfil"] = exp_ab_perfil(max_quadros=args.max)
        (INDICADORES / "resultados_v10_perfil.json").write_text(
            json.dumps(tudo["perfil"], indent=2, ensure_ascii=False,
                       default=str),
            encoding="utf-8")
    if args.exp in ("todos", "claro_max"):
        print("--- E-V10-10 claro no maximo em v06 (§5) ---")
        tudo["claro_max"] = exp_claro_max(max_quadros=args.max)
        (INDICADORES / "resultados_v10_claro_max.json").write_text(
            json.dumps(tudo["claro_max"], indent=2, ensure_ascii=False,
                       default=str),
            encoding="utf-8")
    print("OK")
    return 0




def _rodar_ab(videos, cfg_extra, max_quadros=200, passo=1, quadros=None):
    """Roda processar_video com uma sobreposicao de config (A/B).

    Devolve {video: {modo: metricas}} + naturalidade do overlay.
    Um Rosto novo por variante (a deteccao varia entre corridas —
    ver RELATORIO_TESTE09.md — entao diferencas pequenas nao decidem).
    """
    import testar_teste02 as harness
    cfg = dict(cvmod.carregar_config())
    cfg.update(cfg_extra or {})
    rosto = cvmod.Rosto(
        confianca_minima=(float(cfg["deteccao_confianca"])
                          if cfg.get("deteccao_confianca") is not None else None))
    out = {}
    for nome in videos:
        caminho = VIDEOS / nome
        res = harness.processar_video(
            caminho, rosto, passo=passo, max_quadros=max_quadros,
            pasta_quadros=(Path(quadros) / nome.replace(".mp4", "")
                           if quadros else None),
            threads=1, pular=1, cfg_base=cfg)
        out[nome] = res
    nat = exp_naturalidade(max_quadros=max_quadros, passo=passo,
                           cfg_extra=cfg_extra)
    return out, {n["video"]: n for n in nat}


def _resumir_ab(rotulo, resultado, naturalidade):
    for nome, res in resultado.items():
        ov = res.get("overlay", {})
        nat = naturalidade.get(nome, {})
        print(f"  [{rotulo}] {nome}: overlay corrigindo {ov.get('corrigindo_pct')}% "
              f"diff {ov.get('diff_olho_media')} lum "
              f"{ov.get('lum_olho_antes_media')}->{ov.get('lum_olho_depois_media')} "
              f"ms {ov.get('ms_total_media')} planoB {ov.get('vezes_plano_b')} "
              f"perfil {ov.get('vezes_overlay_perfil')} "
              f"cabeca_reta {ov.get('vezes_cabeca_reta')}x "
              f"claro_auto {ov.get('vezes_claro_auto')}x "
              f"desloc_rel {nat.get('desloc_rel_medio')} "
              f"(p90 {nat.get('desloc_rel_p90')}, max {nat.get('desloc_rel_max')}) "
              f"borda {nat.get('borda_media')} (p90 {nat.get('borda_p90')})")
    return resultado


def exp_ab_centragem(max_quadros=200):
    """E-V10-7: centragem dos offsets (A41) — centrado x cru.

    Centrado: dy = -(terco-9)*0,25 (padrao v0.6). Cru: dy = -terco*0,25
    (como o caminho AO VIVO dele, sem o -3 — o -3 so existe no
    caminho de video). Videos frontais, onde a compensacao age.
    """
    videos = ["v02_olhando_tela.mp4", "v04_telefone_tela.mp4",
              "v05_oculos_tela.mp4", "v06_oculos_luz_fraca.mp4"]
    print("--- E-V10-7 centragem: centrado (padrao) ---")
    a, nat_a = _rodar_ab(videos, {"deslocamento_centrado": True},
                         max_quadros=max_quadros)
    _resumir_ab("centrado", a, nat_a)
    print("--- E-V10-7 centragem: cru (sem centragem) ---")
    b, nat_b = _rodar_ab(videos, {"deslocamento_centrado": False},
                         max_quadros=max_quadros)
    _resumir_ab("cru", b, nat_b)
    return {"centrado": a, "cru": b,
            "naturalidade_centrado": nat_a, "naturalidade_cru": nat_b}


def exp_ab_desloc(max_quadros=200):
    """E-V10-8: deslocamento da iris x 0,35 no overlay (§5.2).

    O item e o FATOR da compensacao: angulo x 0,35 em vez de x 0,25
    (o dele usa x 0,25, A2) — para o overlay mexer mais (ele e mais
    sutil que o warp). Se deformar ou ficar estranho, volta para 0,25.
    """
    videos = ["v02_olhando_tela.mp4", "v04_telefone_tela.mp4",
              "v05_oculos_tela.mp4", "v06_oculos_luz_fraca.mp4"]
    print("--- E-V10-8 desloc: fator 0,25 (o dele, padrao) ---")
    a, nat_a = _rodar_ab(videos, {"overlay_desloc_fator": 0.25},
                         max_quadros=max_quadros)
    _resumir_ab("fator 0,25", a, nat_a)
    print("--- E-V10-8 desloc: fator 0,35 ---")
    b, nat_b = _rodar_ab(videos, {"overlay_desloc_fator": 0.35},
                         max_quadros=max_quadros)
    _resumir_ab("fator 0,35", b, nat_b)
    return {"fator_0_25": a, "fator_0_35": b,
            "naturalidade_0_25": nat_a, "naturalidade_0_35": nat_b}


def exp_ab_perfil(max_quadros=300):
    """E-V10-9: overlay em perfil a 0,7 (§5) — medir em v03/v07.

    Salva os PNGs antes/depois em quadros_v10_ab_perfil/ para o
    julgamento visual (um olho olhando para a camera numa cabeca de
    lado estaria errado — criterio da v0.5).
    """
    videos = ["v03_fone_tela.mp4", "v07_lado_oculos.mp4"]
    print("--- E-V10-9 perfil: overlay_perfil False (padrao) ---")
    a, nat_a = _rodar_ab(videos, {"overlay_perfil": False},
                         max_quadros=max_quadros,
                         quadros=AQUI / "quadros_v10_ab_perfil_off")
    _resumir_ab("perfil off", a, nat_a)
    print("--- E-V10-9 perfil: overlay_perfil True (0,7) ---")
    b, nat_b = _rodar_ab(videos, {"overlay_perfil": True},
                         max_quadros=max_quadros,
                         quadros=AQUI / "quadros_v10_ab_perfil_on")
    _resumir_ab("perfil on", b, nat_b)
    return {"off": a, "on": b,
            "naturalidade_off": nat_a, "naturalidade_on": nat_b}


def exp_claro_max(max_quadros=300):
    """E-V10-10: claro no maximo em v06 (§5) — os 3 sliders em 1,5.

    Compara: padrao v1.0 (brilhos 0,5/1,0/0,5 + claro automatico em
    luz fraca) x preset "claro" (1,5/0,7/0,6) x tudo em 1,5.
    """
    videos = ["v06_oculos_luz_fraca.mp4", "v02_olhando_tela.mp4"]
    variantes = {
        "padrao_v10": {},
        "claro_preset": {"brilho_iris": 1.5, "brilho_esclera": 0.7,
                         "brilho_pupila": 0.6, "claro_auto_luz_fraca": False},
        "claro_max": {"brilho_iris": 1.5, "brilho_esclera": 1.5,
                      "brilho_pupila": 1.5, "claro_auto_luz_fraca": False},
    }
    out = {}
    for rotulo, cfg_extra in variantes.items():
        print(f"--- E-V10-10 claro: {rotulo} ---")
        res, nat = _rodar_ab(videos, cfg_extra, max_quadros=max_quadros)
        _resumir_ab(rotulo, res, nat)
        out[rotulo] = {"videos": res, "naturalidade": nat}
    return out


if __name__ == "__main__":
    raise SystemExit(main())
