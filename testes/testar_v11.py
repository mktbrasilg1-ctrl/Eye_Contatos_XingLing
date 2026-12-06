#!/usr/bin/env python3
"""Experimentos da v1.1 (R-C8) — teste-02.

Roda com o .venv PINADO (mediapipe 0.10.32 + pyvirtualcam 0.15.0),
o mesmo que o Tony instala (ver EQUIVALENCIA_AMBIENTE.md):
    .../projeto-contato-visual/.venv/bin/python testar_v11.py [opcoes]

Experimentos (cada um salva seu JSON em testes/):
  E-V11-1  naturalidade v2: deslocamento do OLHAR maior no overlay
           (overlay_olhar_fator 1.0/1.5/2.0 x overlay_desloc_teto
           0.35/0.50/0.70) — diff_olho, desloc_rel, borda, corrigindo
           + quadros para a validacao visual (olhar humano).
  E-V11-2  detector de perfil: espelho, rotacao, cascata Haar de
           perfil e BlazeFace full-range como primeiro passo, com
           recorte com margem -> landmarker; deteccao % em v01/v03/v07
           (+ v02 de controle) e, se algum recuperar landmarks,
           corrigindo % com o harness.
  E-V11-3  gravacao 1920 fim a fim: loop manual (ms_gravar, descartes,
           tamanho do arquivo) + main() de verdade com a janela
           (p90 fim a fim, 1920 on/off) — decide se vira padrao.
  E-V11-4  camera virtual: selecao de backend (auto/obs/unitycapture)
           no Linux (o que falha e como falha) + verificacao do
           UnityCapture (licenca, CLSIDs, protocolo) + janela.

Nada aqui muda o programa: so mede. As decisoes de adotar/reverter
ficam no RELATORIO_TESTE11.md.
"""
import argparse
import hashlib
import json
import sys
import time
import zipfile
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
sys.path.insert(0, str(RAIZ / "programa"))
import contato_visual as cvmod  # noqa: E402
import testar_teste02 as harness  # noqa: E402
import testar_v10 as v10  # noqa: E402

VIDEOS = Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing" \
    / "projeto-contato-visual" / "teste_video" / "videos"
INDICADORES = AQUI  # resultados JSON agora vivem em testes/ (antes: testes/)
QUADROS_V11 = AQUI / "quadros_v11"
MODELOS = RAIZ / "programa" / "modelos"

FRONTAIS = ("v02_olhando_tela.mp4", "v04_telefone_tela.mp4",
            "v05_oculos_tela.mp4", "v06_oculos_luz_fraca.mp4")
PERFIL = ("v01_videoconferencia.mp4", "v03_fone_tela.mp4",
          "v07_lado_oculos.mp4")


def _resumo(v):
    if not v:
        return {"n": 0}
    o = sorted(v)
    return {"n": len(v),
            "media": round(float(np.mean(v)), 3),
            "p90": round(float(o[min(len(o) - 1, int(0.9 * len(o)))]), 3),
            "max": round(float(np.max(v)), 3)}


def exp_olhar_maior(max_quadros=200):
    """E-V11-1: olhar maior no overlay (fator x teto).

    Variantes (olhar, teto): A (1.0, 0.35) = v1.0; B (1.5, 0.35);
    C (2.0, 0.35); D (1.0, 0.50); E (1.5, 0.50); F (2.0, 0.70).
    Mede corrigindo %, diff_olho e naturalidade (desloc_rel + borda)
    nos 4 videos frontais, via _rodar_ab da v1.0 (harness + E-V10-6).
    """
    variantes = {
        "A_olhar1.0_teto0.35": {"overlay_olhar_fator": 1.0,
                                "overlay_desloc_teto": 0.35},
        "B_olhar1.5_teto0.35": {"overlay_olhar_fator": 1.5,
                                "overlay_desloc_teto": 0.35},
        "C_olhar2.0_teto0.35": {"overlay_olhar_fator": 2.0,
                                "overlay_desloc_teto": 0.35},
        "D_olhar1.0_teto0.50": {"overlay_olhar_fator": 1.0,
                                "overlay_desloc_teto": 0.50},
        "E_olhar1.5_teto0.50": {"overlay_olhar_fator": 1.5,
                                "overlay_desloc_teto": 0.50},
        "F_olhar2.0_teto0.70": {"overlay_olhar_fator": 2.0,
                                "overlay_desloc_teto": 0.70},
    }
    out = {}
    for nome, cfg_extra in variantes.items():
        print(f"  variante {nome} ...", flush=True)
        resultado, nat = v10._rodar_ab(
            list(FRONTAIS), cfg_extra, max_quadros=max_quadros, passo=1)
        linha = {}
        for video, res in resultado.items():
            ov = res.get("overlay", {})
            n = nat.get(video, {})
            linha[video] = {
                "corrigindo_pct": ov.get("corrigindo_pct"),
                "diff_olho_media": ov.get("diff_olho_media"),
                "lum_olho_antes_media": ov.get("lum_olho_antes_media"),
                "lum_olho_depois_media": ov.get("lum_olho_depois_media"),
                "ms_total_media": ov.get("ms_total_media"),
                "desloc_rel_medio": n.get("desloc_rel_medio"),
                "desloc_rel_p90": n.get("desloc_rel_p90"),
                "desloc_rel_max": n.get("desloc_rel_max"),
                "borda_media": n.get("borda_media"),
                "borda_p90": n.get("borda_p90"),
            }
        out[nome] = linha
        for video, l in linha.items():
            print(f"    {video}: corrigindo {l['corrigindo_pct']}% "
                  f"diff {l['diff_olho_media']} "
                  f"desloc_rel {l['desloc_rel_medio']} "
                  f"(p90 {l['desloc_rel_p90']}, max {l['desloc_rel_max']}) "
                  f"borda {l['borda_media']} (p90 {l['borda_p90']})",
                  flush=True)
    return out


def exp_olhar_quadros(videos=("v02_olhando_tela.mp4", "v05_oculos_tela.mp4"),
                      variantes=None, max_quadros=300):
    """E-V11-1 (visual): guarda os 3 quadros de maior desloc_rel por
    video/variante (antes/depois do overlay), para a validacao contra
    o olhar humano — o teto "estranho" se decide olhando, nao por
    numero. So as variantes com teto maior (D/E/F)."""
    if variantes is None:
        variantes = {
            "D_olhar1.0_teto0.50": {"overlay_olhar_fator": 1.0,
                                    "overlay_desloc_teto": 0.50},
            "E_olhar1.5_teto0.50": {"overlay_olhar_fator": 1.5,
                                    "overlay_desloc_teto": 0.50},
            "F_olhar2.0_teto0.70": {"overlay_olhar_fator": 2.0,
                                    "overlay_desloc_teto": 0.70},
        }
    pasta_base = QUADROS_V11 / "olhar"
    pasta_base.mkdir(parents=True, exist_ok=True)
    rosto = cvmod.Rosto()
    out = {}
    for nome, cfg_extra in variantes.items():
        for video in videos:
            caminho = VIDEOS / video
            cap = cv2.VideoCapture(str(caminho))
            fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
            cfg = dict(cvmod.PADRAO)
            cfg.update(cfg_extra)
            cfg["calibrado"] = None
            cfg["forca"] = 0.7
            cfg["modo"] = "overlay"
            corr = cvmod.Corretor(cfg, threads=1, semente=1234)
            idx, n, ultimo = 0, 0, None
            melhores = []  # (desloc_rel, idx, antes, depois)
            while n < max_quadros:
                ok, quadro = cap.read()
                if not ok:
                    break
                idx += 1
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
                if float(np.mean(corr.forca_atual)) < 0.5:
                    continue
                dmax = 0.0
                for i, olho in enumerate(cvmod.OLHOS):
                    d = corr.desloc_ultimo[i]
                    if d is None:
                        continue
                    larg = float(np.linalg.norm(
                        p[olho[1], :2] - p[olho[0], :2])) or 1.0
                    dmax = max(dmax, float(np.linalg.norm(d)) / larg)
                if dmax <= 0:
                    continue
                melhores.append((dmax, idx, quadro.copy(), saida.copy()))
                melhores.sort(key=lambda t: -t[0])
                melhores = melhores[:3]
            cap.release()
            pasta = pasta_base / nome
            pasta.mkdir(parents=True, exist_ok=True)
            base = video.replace(".mp4", "")
            regs = []
            for k, (dmax, qi, antes, depois) in enumerate(melhores):
                cv2.imwrite(str(pasta / f"{base}_top{k}_antes.png"), antes)
                cv2.imwrite(str(pasta / f"{base}_top{k}_depois.png"), depois)
                faixa = np.hstack([antes, depois])
                cv2.imwrite(str(pasta / f"{base}_top{k}_lado_a_lado.png"), faixa)
                regs.append({"quadro": qi, "desloc_rel": round(dmax, 3)})
            out[f"{nome}/{video}"] = regs
            print(f"  {nome} {video}: top desloc_rel "
                  f"{[r['desloc_rel'] for r in regs]}", flush=True)
    return out

def _md5_bytes(dados):
    return hashlib.md5(dados).hexdigest()


def _detector_do_bundle():
    """E-V11-2 (0): o detector curto alcance avulso e o mesmo que vem
    dentro do face_landmarker.task? Compara md5 dos arquivos dentro
    do bundle (um .task e um zip) com o .tflite baixado."""
    out = {"bundle_entradas": [], "curto_avulso_md5": None,
           "curto_avulso_bytes": None, "igual_ao_bundle": None}
    avulso = MODELOS / "blaze_face_short_range.tflite"
    if avulso.exists():
        dados = avulso.read_bytes()
        out["curto_avulso_md5"] = _md5_bytes(dados)
        out["curto_avulso_bytes"] = len(dados)
    bundle = MODELOS / "face_landmarker.task"
    if bundle.exists():
        with zipfile.ZipFile(bundle) as z:
            for info in z.infolist():
                dados = z.read(info.filename)
                out["bundle_entradas"].append({
                    "nome": info.filename, "bytes": len(dados),
                    "md5": _md5_bytes(dados)})
                if (out["curto_avulso_md5"] is not None
                        and _md5_bytes(dados) == out["curto_avulso_md5"]):
                    out["igual_ao_bundle"] = info.filename
    print(f"  bundle: {out['bundle_entradas']}")
    print(f"  curto avulso md5 {out['curto_avulso_md5']} "
          f"igual ao do bundle: {out['igual_ao_bundle']}")
    return out


def _criar_blazeface(caminho, confianca=0.5):
    """FaceDetector (BlazeFace) a partir do .tflite avulso, modo IMAGE."""
    import mediapipe as mp
    opcoes = mp.tasks.vision.FaceDetectorOptions(
        base_options=mp.tasks.BaseOptions(model_asset_path=str(caminho)),
        running_mode=mp.tasks.vision.RunningMode.IMAGE,
        min_detection_confidence=float(confianca))
    return mp.tasks.vision.FaceDetector.create_from_options(opcoes)


def _caixas_blazeface(detector, quadro):
    """Caixas (x, y, w, h, score) do BlazeFace num quadro BGR 640x480."""
    import mediapipe as mp
    rgb = cv2.cvtColor(quadro, cv2.COLOR_BGR2RGB)
    res = detector.detect(
        mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb))
    caixas = []
    for d in res.detections:
        b = d.bounding_box
        score = float(d.categories[0].score) if d.categories else 0.0
        caixas.append((int(b.origin_x), int(b.origin_y),
                       int(b.width), int(b.height), score))
    return caixas


def _caixas_haar(cascata, quadro):
    """Caixas de perfil (esquerdo + direito via espelho) do Haar."""
    cinza = cv2.cvtColor(quadro, cv2.COLOR_BGR2GRAY)
    caixas = []
    for c in cascata.detectMultiScale(cinza, scaleFactor=1.1,
                                      minNeighbors=5, minSize=(30, 30)):
        x, y, w, h = (int(v) for v in c)
        caixas.append((x, y, w, h, 1.0))
    espelho = cv2.flip(cinza, 1)
    largura = quadro.shape[1]
    for c in cascata.detectMultiScale(espelho, scaleFactor=1.1,
                                      minNeighbors=5, minSize=(30, 30)):
        x, y, w, h = (int(v) for v in c)
        caixas.append((largura - (x + w), y, w, h, 1.0))
    return caixas


def _recorte_com_margem(quadro, caixa, margem):
    """Recorte quadrado ao redor da caixa, com margem. Devolve
    (recorte, x0, y0) ou None se pequeno demais."""
    x, y, w, h = caixa[:4]
    cx, cy = x + w / 2.0, y + h / 2.0
    lado = max(w, h) * float(margem)
    x0 = int(max(0, cx - lado / 2.0))
    y0 = int(max(0, cy - lado / 2.0))
    x1 = int(min(quadro.shape[1], cx + lado / 2.0))
    y1 = int(min(quadro.shape[0], cy + lado / 2.0))
    if x1 - x0 < 40 or y1 - y0 < 40:
        return None
    return quadro[y0:y1, x0:x1], x0, y0


def _mapear_recorte(p_rec, x0, y0, largura_recorte):
    """Landmarks do recorte -> coordenadas do quadro inteiro.

    achar() devolve pixels da imagem de entrada (x*w, y*h, z*w):
    soma o deslocamento do recorte e reescala o z para a largura
    do quadro inteiro (640), senao os angulos da cabeca (que usam
    o z) ficam achatados.
    """
    p = np.array(p_rec, dtype=np.float32)
    p[:, 0] += x0
    p[:, 1] += y0
    p[:, 2] *= 640.0 / max(float(largura_recorte), 1.0)
    return p


def exp_perfil(max_quadros=200, passo=1):
    """E-V11-2: detector de perfil — o que falta e um detector que
    ache rosto de perfil, nao um ajuste (E-V10-5 ja esgotou
    confianca e dois passos com o detector do bundle).

    (a) espelho: deteccao % no quadro espelhado (vies de direcao).
    (b) rotacao: +-20/+-30 graus (cabeca inclinada confunde o
    detector?).
    (c) Haar de perfil (haarcascade_profileface.xml, que ja vem no
    opencv-contrib-python) como primeiro passo + recorte com margem
    (1.2/1.5/2.0) -> landmarker no recorte.
    (d) BlazeFace full-range (.tflite avulso, 1.083.786 B) como
    primeiro passo, mesmo recorte — e o detector sozinho (full vs
    short) para referencia.
    Mede deteccao % em v01/v03/v07 (+ v02 de controle) e ms.
    """
    out = {"bundle_vs_avulso": _detector_do_bundle(),
           "espelho": [], "rotacao": [], "haar": [], "blazeface": []}
    videos = list(PERFIL) + ["v02_olhando_tela.mp4"]

    # (a) espelho + (b) rotacao: so o Rosto do bundle.
    rosto = cvmod.Rosto()
    for nome in videos:
        caminho = VIDEOS / nome
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        quadros = []
        idx, n = 0, 0
        while n < max_quadros:
            ok, q = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadros.append(cv2.resize(q, (640, 480)))
            n += 1
        cap.release()
        tempo_base = [i / fps for i in range(1, len(quadros) + 1)]
        det = sum(1 for q, t in zip(quadros, tempo_base)
                  if rosto.achar(cv2.flip(q, 1), t) is not None)
        linha = {"video": nome, "deteccao_espelho_pct":
                 round(100 * det / max(len(quadros), 1), 1)}
        out["espelho"].append(linha)
        print(f"  espelho {nome}: det {linha['deteccao_espelho_pct']}%")
        for ang in (-30, -20, 20, 30):
            det = 0
            for q, t in zip(quadros, tempo_base):
                m = cv2.getRotationMatrix2D((320, 240), ang, 1.0)
                qr = cv2.warpAffine(q, m, (640, 480))
                if rosto.achar(qr, t) is not None:
                    det += 1
            linha = {"video": nome, "angulo": ang,
                     "deteccao_pct": round(100 * det / max(len(quadros), 1), 1)}
            out["rotacao"].append(linha)
            print(f"  rotacao {ang:+d} {nome}: det {linha['deteccao_pct']}%")

    # (c) Haar e (d) BlazeFace como primeiro passo + recorte.
    cascata = cv2.CascadeClassifier(
        cv2.data.haarcascades + "haarcascade_profileface.xml")
    bf_curto = _criar_blazeface(MODELOS / "blaze_face_short_range.tflite")
    bf_longo = _criar_blazeface(MODELOS / "blaze_face_full_range.tflite")
    rosto_recorte = cvmod.Rosto()
    for nome in videos:
        caminho = VIDEOS / nome
        cap = cv2.VideoCapture(str(caminho))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        quadros = []
        idx, n = 0, 0
        while n < max_quadros:
            ok, q = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % passo != 0:
                continue
            quadros.append(cv2.resize(q, (640, 480)))
            n += 1
        cap.release()
        tempos = [i / fps for i in range(1, len(quadros) + 1)]
        for rotulo, fn_caixas in (("haar", lambda q: _caixas_haar(cascata, q)),
                                  ("blazeface_curto",
                                   lambda q: _caixas_blazeface(bf_curto, q)),
                                  ("blazeface_longo",
                                   lambda q: _caixas_blazeface(bf_longo, q))):
            n_total = len(quadros)
            n_caixa = 0
            ms_caixa = []
            rec = {m: {"ok": 0, "ms": []} for m in (1.2, 1.5, 2.0)}
            erro_detector = None
            for q, t in zip(quadros, tempos):
                t0 = time.monotonic()
                try:
                    caixas = fn_caixas(q)
                except Exception as erro:  # noqa: BLE001 - o detector
                    # pode nao rodar neste ambiente (ex.: o BlazeFace
                    # full-range nao roda no grafo do mediapipe 0.10.32
                    # — ver o relatorio); registra uma vez e para.
                    if erro_detector is None:
                        erro_detector = str(erro)[:300]
                    break
                ms_caixa.append((time.monotonic() - t0) * 1000)
                if not caixas:
                    continue
                n_caixa += 1
                # A maior caixa (o rosto principal; so ha um por vez).
                caixa = max(caixas, key=lambda c: c[2] * c[3])
                for margem in (1.2, 1.5, 2.0):
                    recorte = _recorte_com_margem(q, caixa, margem)
                    if recorte is None:
                        continue
                    sub, x0, y0 = recorte
                    t0 = time.monotonic()
                    p_rec = rosto_recorte.achar(sub, t)
                    rec[margem]["ms"].append((time.monotonic() - t0) * 1000)
                    if p_rec is not None:
                        rec[margem]["ok"] += 1
            linha = {"video": nome, "detector": rotulo,
                     "caixa_pct": round(100 * n_caixa / max(n_total, 1), 1),
                     "ms_caixa_media": round(float(np.mean(ms_caixa)), 2)
                     if ms_caixa else 0.0,
                     "erro": erro_detector}
            for margem in (1.2, 1.5, 2.0):
                r = rec[margem]
                linha[f"recorte_{margem}_pct"] = round(
                    100 * r["ok"] / max(n_total, 1), 1)
                linha[f"recorte_{margem}_ms_media"] = round(
                    float(np.mean(r["ms"])), 2) if r["ms"] else 0.0
            out["haar" if rotulo == "haar" else "blazeface"].append(linha)
            if erro_detector:
                print(f"  {rotulo} {nome}: ERRO no detector: {erro_detector}")
                continue
            print(f"  {rotulo} {nome}: caixa {linha['caixa_pct']}% "
                  f"recorte 1.2 {linha['recorte_1.2_pct']}% "
                  f"1.5 {linha['recorte_1.5_pct']}% "
                  f"2.0 {linha['recorte_2.0_pct']}% "
                  f"ms caixa {linha['ms_caixa_media']} "
                  f"+ recorte {linha['recorte_1.5_ms_media']}")
    return out


class RostoPerfil:
    """Rosto com fallback de perfil (E-V11-2): tenta o detector do
    bundle; se falhar, usa o detector de caixas (Haar ou BlazeFace)
    + recorte com margem -> landmarker no recorte, com os landmarks
    mapeados de volta para o quadro inteiro. So existe para medir:
    a adocao no programa depende do resultado do experimento."""

    def __init__(self, detector="blazeface_longo", margem=1.5):
        self.base = cvmod.Rosto()
        self.recorte_rosto = cvmod.Rosto()
        self.margem = float(margem)
        self.detector_nome = detector
        if detector == "haar":
            self.cascata = cv2.CascadeClassifier(
                cv2.data.haarcascades + "haarcascade_profileface.xml")
            self.fn_caixas = lambda q: _caixas_haar(self.cascata, q)
        else:
            caminho = (MODELOS / "blaze_face_full_range.tflite"
                       if detector == "blazeface_longo" else
                       MODELOS / "blaze_face_short_range.tflite")
            det = _criar_blazeface(caminho)
            self.fn_caixas = lambda q: _caixas_blazeface(det, q)
        self.vezes_fallback = 0
        self.vezes_fallback_ok = 0

    def achar(self, quadro, tempo):
        p = self.base.achar(quadro, tempo)
        if p is not None:
            return p
        caixas = self.fn_caixas(quadro)
        if not caixas:
            return None
        self.vezes_fallback += 1
        caixa = max(caixas, key=lambda c: c[2] * c[3])
        recorte = _recorte_com_margem(quadro, caixa, self.margem)
        if recorte is None:
            return None
        sub, x0, y0 = recorte
        p_rec = self.recorte_rosto.achar(sub, tempo)
        if p_rec is None:
            return None
        self.vezes_fallback_ok += 1
        return _mapear_recorte(p_rec, x0, y0, sub.shape[1])

def exp_gravacao_loop(max_quadros=120):
    """E-V11-3 (a): loop manual Rosto+Corretor+GravadorSessao em v04.

    Mede o custo da gravacao DENTRO do loop (o resize para 1920x990
    acontece em gravar(), na thread do video — nao na do gravador):
    ms_total por quadro, ms_gravar (media/p90/max), descartes e o
    tamanho do arquivo final. 640 (padrao) contra 1920x990 (opcao).
    """
    out = []
    video = VIDEOS / "v04_telefone_tela.mp4"
    for rotulo, tamanho in (("640", None), ("1920", (1920, 990))):
        pasta = Path("/tmp") / f"v11_gravacao_{rotulo}"
        pasta.mkdir(parents=True, exist_ok=True)
        for velho in pasta.glob("*.mp4"):
            velho.unlink()
        rosto = cvmod.Rosto()
        cfg = dict(cvmod.PADRAO)
        cfg["calibrado"] = None
        cfg["forca"] = 0.7
        cfg["modo"] = "overlay"
        corr = cvmod.Corretor(cfg, threads=1, semente=1234)
        gravador = cvmod.GravadorSessao(pasta=pasta, tamanho_saida=tamanho)
        cap = cv2.VideoCapture(str(video))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        idx, n, ultimo = 0, 0, None
        ms_total = []
        gravador.iniciar(640, 480, 30)
        while n < max_quadros:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n += 1
            t0 = time.monotonic()
            if idx % 2 == 1 or ultimo is None:
                p = rosto.achar(quadro, tempo)
                if p is not None:
                    ultimo = p
            else:
                p = ultimo
            if p is None:
                continue
            saida = corr.corrigir(quadro, p, tempo)
            gravador.gravar(saida)
            ms_total.append((time.monotonic() - t0) * 1000)
        cap.release()
        final = gravador.parar()
        ms_g = gravador.ms_gravar
        tamanho_bytes = final.stat().st_size if final and final.exists() else 0
        n_frames = 0
        if final and final.exists():
            c2 = cv2.VideoCapture(str(final))
            n_frames = int(c2.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
            c2.release()
        linha = {"tamanho": rotulo,
                 "quadros": n,
                 "ms_total": _resumo(ms_total),
                 "ms_gravar": _resumo(ms_g),
                 "descartados": int(gravador.quadros_descartados),
                 "escritos": int(gravador.quadros_escritos),
                 "arquivo_bytes": int(tamanho_bytes),
                 "arquivo_quadros": int(n_frames)}
        out.append(linha)
        print(f"  gravacao {rotulo}: ms_total media "
              f"{linha['ms_total']['media']} p90 {linha['ms_total']['p90']} "
              f"max {linha['ms_total']['max']} | ms_gravar media "
              f"{linha['ms_gravar']['media']} p90 {linha['ms_gravar']['p90']} "
              f"max {linha['ms_gravar']['max']} | descartados "
              f"{linha['descartados']} | arquivo {tamanho_bytes} B "
              f"({n_frames} quadros)", flush=True)
    return out


def _rodar_main_gravacao(max_quadros, com_janela, gravacao_1920):
    """E-V11-3 (b): main() de verdade com a camera = v04, tecla R no
    comeco (liga a gravacao) e Q apos max_quadros. Devolve o p90 fim
    a fim (intervalos entre imshow) e os arquivos novos de gravacao.
    Segue o padrao de testar_janela.py."""
    import types
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    cvmod.abrir_camera = lambda indice, largura, altura: cv2.VideoCapture(video)
    if com_janela:
        sys.modules.pop("janela_controle", None)
    else:
        falso = types.ModuleType("janela_controle")

        class JanelaControleFalha:
            def __init__(self, *a, **k):
                raise RuntimeError("janela desligada para o teste")

        falso.JanelaControle = JanelaControleFalha
        sys.modules["janela_controle"] = falso
    tempos = []
    imshow_orig = cv2.imshow

    def imshow_registrada(nome, quadro):
        tempos.append(time.monotonic())
        return imshow_orig(nome, quadro)

    cv2.imshow = imshow_registrada
    waitkey_orig = cv2.waitKey
    contador = {"n": 0}

    def waitkey_falso(ms=1):
        contador["n"] += 1
        if contador["n"] == 2:
            return ord("r")  # liga a gravacao no comeco
        if contador["n"] >= max_quadros:
            return ord("q")
        return waitkey_orig(ms)

    cv2.waitKey = waitkey_falso
    pasta_grav = Path.home() / "Videos" / "ContatoVisual" / "Gravacoes"
    antes = set(p.name for p in pasta_grav.glob("*.mp4")) if pasta_grav.exists() else set()
    # v1.1 (janela unica) — o teste falsifica cv2.waitKey/imshow para
    # contar quadros e apertar R/Q: so existe waitKey no modo
    # --duas-janelas (na janela unica as teclas chegam por ler_tecla).
    sys.argv = ["contato_visual.py", "--camera", "0", "--sem-virtual",
                "--pular", "1", "--duas-janelas"]
    t0 = time.monotonic()
    try:
        cvmod.main()
    finally:
        cv2.imshow = imshow_orig
        cv2.waitKey = waitkey_orig
    parede = time.monotonic() - t0
    intervalos = [(b - a) * 1000 for a, b in zip(tempos, tempos[1:])]
    regime = intervalos[30:] if len(intervalos) > 30 else intervalos
    novos = []
    if pasta_grav.exists():
        for p in pasta_grav.glob("*.mp4"):
            if p.name not in antes:
                c2 = cv2.VideoCapture(str(p))
                nq = int(c2.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
                c2.release()
                novos.append({"arquivo": p.name,
                              "bytes": int(p.stat().st_size),
                              "quadros": nq})
                try:
                    p.unlink()
                except OSError:
                    pass
    return {"com_janela": com_janela, "gravacao_1920": gravacao_1920,
            "quadros_mostrados": len(tempos),
            "tempo_parede_s": round(parede, 1),
            "regime_apos_30": _resumo(regime),
            "gravacoes_novas": novos}


def exp_gravacao_fim_a_fim(max_quadros=300):
    """E-V11-3 (b): p90 fim a fim com a gravacao ligada, 1920 on/off,
    sem e com a janela. O config.json e restaurado no fim."""
    arq_config = RAIZ / "programa" / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    out = []
    try:
        for gravacao_1920 in (False, True):
            cfg = dict(cvmod.carregar_config())
            cfg["gravacao_1920"] = gravacao_1920
            cvmod.salvar_config(cfg)
            for com_janela in (False, True):
                print(f"  --- gravacao_1920={gravacao_1920} "
                      f"{'COM' if com_janela else 'SEM'} janela ---",
                      flush=True)
                res = _rodar_main_gravacao(max_quadros, com_janela,
                                           gravacao_1920)
                out.append(res)
                r = res["regime_apos_30"]
                print(f"    p90 {r['p90']} ms media {r['media']} "
                      f"max {r['max']} | gravacoes: {res['gravacoes_novas']}",
                      flush=True)
    finally:
        if config_orig is not None:
            arq_config.write_bytes(config_orig)
        elif arq_config.exists():
            arq_config.unlink()
    return out


def exp_camera_virtual():
    """E-V11-4: selecao de backend + verificacao do UnityCapture.

    No Linux, os backends do Windows nao existem: o que se mede e
    que cada pedido falha de forma limpa (None + mensagem clara) e
    que o programa segue so com a previa. A verificacao do
    UnityCapture e por leitura do fonte (licenca, CLSIDs, nomes da
    memoria compartilhada) — sem compilar, sem copiar o codigo.
    """
    import pyvirtualcam
    out = {"pyvirtualcam": pyvirtualcam.__version__,
           "backends_neste_linux": None,
           "abrir": {}}
    try:
        from pyvirtualcam import camera as _pvc
        out["backends_neste_linux"] = sorted(_pvc.BACKENDS.keys())
    except Exception as erro:  # noqa: BLE001
        out["backends_neste_linux"] = f"erro: {erro}"
    for backend in ("auto", "obs", "unitycapture"):
        v = cvmod.abrir_virtual(640, 480, backend)
        out["abrir"][backend] = {"ok": v is not None,
                                  "esperado_linux": False}
        print(f"  backend {backend}: -> {v} (esperado: None no Linux)",
              flush=True)
    out["unitycapture_verificacao"] = {
        "repo": "https://github.com/schellingb/UnityCapture",
        "commit_head": "3ed54c325e0ad71afcf4f246c07e5e17b3d7f2d2",
        "verificado_em": "2026-12-05 (leitura do fonte, sem compilar)",
        "licenca_filtro": "MIT — cabecalho de Source/UnityCaptureFilter.cpp "
                          "(Copyright 2018 Bernhard Schelling; baseado no "
                          "UnityCam 2016 MHD Yamen Saraiji)",
        "licenca_plugin": "zlib — cabecalho de Source/UnityCapturePlugin.cpp",
        "clsid_original_64": "{5c2cd55c-92ad-4999-8666-912bd3e70010}",
        "clsid_original_props_64": "{5c2cd55c-92ad-4999-8666-912bd3e70011}",
        "clsid_original_32": "{5c2cd55c-92ad-4999-8666-912bd3e70020}",
        "nome_original": "Unity Video Capture",
        "memoria_compartilhada": ["UnityCapture_Mutx0", "UnityCapture_Want0",
                                  "UnityCapture_Sent0", "UnityCapture_Data0"],
        "memoria_compartilhada_observacao":
            "Os nomes SAO o protocolo: o backend unitycapture do "
            "pyvirtualcam abre esses objetos pelo nome. Trocar o nome "
            "quebraria a compatibilidade — o patch so muda CLSID e nome "
            "amigavel (correcao a PESQUISA_CAMERA_VIRTUAL.md §5).",
        "resolucoes_do_filtro": ["1920x1080", "1280x720", "960x540",
                                 "640x360", "480x270", "256x144",
                                 "2560x1440", "3840x2160", "1440x1080",
                                 "960x720"],
        "clsid_nosso_64": "{41538128-EE05-4B37-92FE-039C222837EE}",
        "clsid_nosso_props_64": "{7D748EA2-FD0B-4AF9-84C3-E04655F0BA4B}",
        "clsid_nosso_32": "{820EF618-58F2-438C-B3E0-F803311EBCB8}",
        "clsid_nosso_props_32": "{52DC2DEC-AE6D-412C-AD14-EE5ADB2118B5}",
        "nome_nosso": "Contato Visual Virtual Camera",
        "padrao_programa": "auto (OBS + pyvirtualcam; a camera propria "
                           "so depois do teste ao vivo E7)",
    }
    return out


def exp_janela_backend():
    """E-V11-4 (janela): abre a janela de controle de verdade (precisa
    de tela/X virtual), troca o backend para unitycapture e confirma
    que o desejo chega ao programa. Sem tela, registra 'sem_tela'."""
    out = {"janela_abriu": False, "backend_padrao": None,
           "backend_trocado": None}
    try:
        import tkinter as tk
        from janela_controle import JanelaControle
    except Exception as erro:  # noqa: BLE001
        out["erro"] = f"sem tkinter/janela: {erro}"
        return out
    cfg = dict(cvmod.PADRAO)
    janela = JanelaControle(cfg, list(cvmod.PERFIS), cvmod.MODOS)
    janela.start()
    time.sleep(1.5)
    if janela.erro is not None or janela._raiz is None:
        out["erro"] = f"janela nao abriu: {janela.erro}"
        return out
    out["janela_abriu"] = True
    out["backend_padrao"] = janela.ler().get("camera_virtual_backend")
    janela._raiz.after(0, lambda: janela._var_backend.set("unitycapture"))
    janela._raiz.after(0, lambda: janela._var_nome_virtual.set(
        "Contato Visual Virtual Camera"))
    time.sleep(1.0)
    desejo = janela.ler()
    out["backend_trocado"] = desejo.get("camera_virtual_backend")
    out["nome_trocado"] = desejo.get("camera_virtual_nome")
    janela.pedir("sair")
    time.sleep(0.5)
    print(f"  janela: backend padrao {out['backend_padrao']} -> "
          f"trocado {out['backend_trocado']} "
          f"nome {out.get('nome_trocado')}", flush=True)
    return out


def main():
    ap = argparse.ArgumentParser(description="Experimentos da v1.1 (R-C7)")
    ap.add_argument("--exp", default="todos",
                    choices=["todos", "olhar", "olhar_quadros", "perfil",
                             "gravacao", "gravacao_fim_a_fim", "camera",
                             "janela"])
    ap.add_argument("--max", type=int, default=200)
    args = ap.parse_args()
    tudo = {}
    if args.exp in ("todos", "olhar"):
        print("--- E-V11-1 olhar maior (fator x teto) ---")
        tudo["olhar_maior"] = exp_olhar_maior(max_quadros=args.max)
        (INDICADORES / "resultados_v11_olhar.json").write_text(
            json.dumps(tudo["olhar_maior"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "olhar_quadros"):
        print("--- E-V11-1 quadros para validacao visual ---")
        tudo["olhar_quadros"] = exp_olhar_quadros(max_quadros=300)
        (INDICADORES / "resultados_v11_olhar_quadros.json").write_text(
            json.dumps(tudo["olhar_quadros"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "perfil"):
        print("--- E-V11-2 detector de perfil ---")
        tudo["perfil"] = exp_perfil(max_quadros=args.max)
        (INDICADORES / "resultados_v11_perfil.json").write_text(
            json.dumps(tudo["perfil"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "gravacao"):
        print("--- E-V11-3 gravacao 1920 (loop manual) ---")
        tudo["gravacao_loop"] = exp_gravacao_loop()
        (INDICADORES / "resultados_v11_gravacao_loop.json").write_text(
            json.dumps(tudo["gravacao_loop"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "gravacao_fim_a_fim"):
        print("--- E-V11-3 gravacao 1920 (fim a fim, com janela) ---")
        tudo["gravacao_fim_a_fim"] = exp_gravacao_fim_a_fim(max_quadros=300)
        (INDICADORES / "resultados_v11_gravacao_fim_a_fim.json").write_text(
            json.dumps(tudo["gravacao_fim_a_fim"], indent=2,
                       ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "camera"):
        print("--- E-V11-4 camera virtual (backends) ---")
        tudo["camera_virtual"] = exp_camera_virtual()
        (INDICADORES / "resultados_v11_camera_virtual.json").write_text(
            json.dumps(tudo["camera_virtual"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    if args.exp in ("todos", "janela"):
        print("--- E-V11-4 janela (troca de backend) ---")
        tudo["janela_backend"] = exp_janela_backend()
        (INDICADORES / "resultados_v11_janela_backend.json").write_text(
            json.dumps(tudo["janela_backend"], indent=2, ensure_ascii=False),
            encoding="utf-8")
    print("OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
