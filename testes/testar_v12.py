#!/usr/bin/env python3
"""Experimento da v1.2 (R-C9) — E-V12-1: BlazeFace full-range no perfil.

Roda com o venv do teste_video (mediapipe 1.3.0 + Python 3.12.3),
o UNICO com mediapipe novo o bastante para o full-range:
    .../projeto-contato-visual/teste_video/venv/bin/python testar_v12.py

NAO usa o .venv pinado (mediapipe 0.10.32 — o grafo FaceDetector
dele falha com o full-range) e NAO instala nada nele.

Dois caminhos para o BlazeFace full-range
(programa/modelos/blaze_face_full_range.tflite, 1.083.786 B,
md5 5de376fc... — "Full Range Face Detection", CenterNet, 2020-12-14):

  (1) mediapipe 1.3.0: a task FaceDetector aceita o modelo full-range
      (o 0.10.32 falhava com RET_CHECK failure no
      TensorsToDetectionsCalculator).
  (2) TFLite direto: ai_edge_litert (o sucessor do tflite-runtime —
      o tflite-runtime nao tem wheel para este Python/plataforma)
      num venv SEPARADO (.venv-v12-exp), com a decodificacao
      CenterNet feita na mao. O decodificador foi validado contra
      a task (1) nos mesmos quadros (ver _validar_decodificador):
      grade de ancoras 48x48, letterbox 192x144 + pad, caixas
      quadradas no espaco 192x192, NMS IoU 0,3, score >= 0,5.

Protocolo (igual ao da v1.1, E-V11-2): 200 quadros por video,
passo 1, videos de perfil v01/v03/v07 (+ v02 de controle).
Mede: (a) % de quadros com caixa do full-range (e ms/caixa);
(b) % de quadros com landmarks quando o landmarker roda no recorte
da caixa full-range, margens 1,2 / 1,5 / 2,0; (c) checagem direta
sem reuso de landmarks velhos — o braco IMAGE do landmarker faz
detect() novo em cada recorte, sem tracking e sem timestamp
(o braco VIDEO, com cvmod.Rosto, existe so para comparar com a
v1.1, que usava esse caminho).

Nada aqui muda o programa: so mede. A decisao fica no relatorio.

Requisito do sistema (mediapipe 1.3.0): libEGL.so.1 e
libGLESv2.so.2 — o libmediapipe.so do 1.3.0 liga contra elas
(o do 0.10.32 nao ligava, por isso a v1.1 nunca viu isso).
Nesta VM foram instalados os pacotes do Ubuntu libegl1 + libgles2
(+ libegl-mesa0 + libglvnd0, ja presentes as dependencias).
Sem elas, a criacao da task falha com OSError libEGL.so.1.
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
sys.path.insert(0, str(RAIZ / "programa"))
# LiteRT mora no venv separado do experimento (.venv-v12-exp):
# o venv 1.3.0 nao tem ai_edge_litert e nao se instala nada nele.
sys.path.insert(0, str(AQUI / ".venv-v12-exp" / "lib" / "python3.12"
                       / "site-packages"))
import contato_visual as cvmod  # noqa: E402

VIDEOS = Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing" \
    / "projeto-contato-visual" / "teste_video" / "videos"
INDICADORES = AQUI  # resultados JSON agora vivem em testes/ (antes: testes/)
QUADROS_V12 = AQUI / "quadros_v12" / "perfil"
MODELOS = RAIZ / "programa" / "modelos"

PERFIL = ("v01_videoconferencia.mp4", "v03_fone_tela.mp4",
          "v07_lado_oculos.mp4")
CONTROLE = ("v02_olhando_tela.mp4",)
MARGENS = (1.2, 1.5, 2.0)
MODELO_FULL = MODELOS / "blaze_face_full_range.tflite"
MODELO_CURTO = MODELOS / "blaze_face_short_range.tflite"
LANDMARKER = MODELOS / "face_landmarker.task"

# Decodificador CenterNet do BlazeFace full-range, validado contra
# a task do mediapipe 1.3.0 (ver _validar_decodificador):
#  - entrada 192x192, letterbox: o quadro 640x480 vira 192x144
#    + 24 px de pad preto em cima e embaixo, normalizado [-1, 1];
#  - 2304 ancoras numa grade unica 48x48 (stride 4), centros
#    ((x+0,5)/48, (y+0,5)/48), tamanho 0,05;
#  - regressor [16]: [yc, xc, h, w, kp0x, kp0y, ... kp5x, kp5y]
#    (ordem reversa), decodificado como
#    centro = ancora + reg * 0,005 ; tamanho = reg * 0,005
#    (ancora 0,05 / escala 10);
#  - score = sigmoide(classificador); NMS IoU 0,3; score >= 0,5.
_GRADE = 48
_ANCORAS = np.array([((x + 0.5) / _GRADE, (y + 0.5) / _GRADE)
                     for y in range(_GRADE) for x in range(_GRADE)])
_ESCALA_DEC = 0.005
_PAD_TOPO = 24  # (192 - 144) / 2


def _resumo(v):
    if not v:
        return {"n": 0}
    o = sorted(v)
    return {"n": len(v),
            "media": round(float(np.mean(v)), 3),
            "p90": round(float(o[min(len(o) - 1, int(0.9 * len(o)))]), 3),
            "max": round(float(np.max(v)), 3)}


def _criar_detector_task(caminho, confianca=0.5):
    """FaceDetector (task) do mediapipe 1.3.0, modo IMAGE."""
    import mediapipe as mp
    opcoes = mp.tasks.vision.FaceDetectorOptions(
        base_options=mp.tasks.BaseOptions(model_asset_path=str(caminho)),
        running_mode=mp.tasks.vision.RunningMode.IMAGE,
        min_detection_confidence=float(confianca))
    return mp.tasks.vision.FaceDetector.create_from_options(opcoes)


def _caixas_task(detector, quadro):
    """Caixas (x, y, w, h, score) da task num quadro BGR 640x480."""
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


class FullRangeLiteRT:
    """BlazeFace full-range via LiteRT direto + decodificacao na mao."""

    def __init__(self, caminho=MODELO_FULL, confianca=0.5):
        from ai_edge_litert.interpreter import Interpreter
        self.it = Interpreter(model_path=str(caminho))
        self.it.allocate_tensors()
        det_in = self.it.get_input_details()[0]
        self.ind_entrada = det_in["index"]
        saidas = self.it.get_output_details()
        self.ind_reg = [d for d in saidas
                        if d["shape"].tolist() == [1, 2304, 16]][0]["index"]
        self.ind_cls = [d for d in saidas
                        if d["shape"].tolist() == [1, 2304, 1]][0]["index"]
        self.confianca = float(confianca)

    def _preparar(self, quadro):
        """Letterbox 192x144 + pad preto, normalizado [-1, 1]."""
        pequeno = cv2.resize(quadro, (192, 144))
        rgb = cv2.cvtColor(pequeno, cv2.COLOR_BGR2RGB).astype(np.float32)
        img = np.zeros((192, 192, 3), dtype=np.float32)
        img[_PAD_TOPO:_PAD_TOPO + 144, :, :] = rgb
        return np.expand_dims(img / 127.5 - 1.0, 0)

    def _decodificar(self, reg, cls):
        """Regressores+classificadores -> deteccoes no espaco 192x192.

        Devolve lista de (score, x1, y1, x2, y2) em coords normalizadas
        do espaco do modelo, ja com NMS (IoU 0,3)."""
        sc = 1.0 / (1.0 + np.exp(-np.asarray(cls, dtype=np.float64)))
        idx = np.where(sc >= self.confianca)[0]
        idx = idx[np.argsort(-sc[idx])]
        dets = []
        for i in idx:
            ax, ay = _ANCORAS[i]
            r = reg[i]
            cx = ax + r[1] * _ESCALA_DEC
            cy = ay + r[0] * _ESCALA_DEC
            w = r[3] * _ESCALA_DEC
            h = r[2] * _ESCALA_DEC
            kp = [(ax + r[4 + 2 * k] * _ESCALA_DEC,
                   ay + r[5 + 2 * k] * _ESCALA_DEC) for k in range(6)]
            dets.append({"score": float(sc[i]),
                         "box_m": (cx - w / 2, cy - h / 2,
                                   cx + w / 2, cy + h / 2),
                         "kp_m": kp})
        keep = []
        for d in dets:
            ok = True
            for k in keep:
                ax1, ay1, ax2, ay2 = d["box_m"]
                bx1, by1, bx2, by2 = k["box_m"]
                iw = max(0.0, min(ax2, bx2) - max(ax1, bx1))
                ih = max(0.0, min(ay2, by2) - max(ay1, by1))
                inter = iw * ih
                union = ((ax2 - ax1) * (ay2 - ay1)
                         + (bx2 - bx1) * (by2 - by1) - inter)
                if inter / max(union, 1e-9) > 0.3:
                    ok = False
                    break
            if ok:
                keep.append(d)
        return keep

    def detectar(self, quadro):
        """Deteccoes no quadro 640x480: (x, y, w, h, score) em px."""
        self.it.set_tensor(self.ind_entrada, self._preparar(quadro))
        self.it.invoke()
        reg = self.it.get_tensor(self.ind_reg)[0]
        cls = self.it.get_tensor(self.ind_cls)[0, :, 0]
        caixas = []
        for d in self._decodificar(reg, cls):
            x1, y1, x2, y2 = d["box_m"]
            # Espaco do modelo -> quadro: x direto; y tira o pad.
            px1 = x1 * 640.0
            py1 = (y1 * 192 - _PAD_TOPO) / 144 * 480.0
            px2 = x2 * 640.0
            py2 = (y2 * 192 - _PAD_TOPO) / 144 * 480.0
            caixas.append((int(round(px1)), int(round(py1)),
                           int(round(px2 - px1)), int(round(py2 - py1)),
                           d["score"]))
        return caixas


def _recorte_com_margem(quadro, caixa, margem):
    """Recorte quadrado ao redor da caixa, com margem. Devolve
    (recorte, x0, y0) ou None se pequeno demais. (Igual a v1.1.)"""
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


def _criar_landmarker_imagem():
    """FaceLandmarker em modo IMAGE: detect() novo a cada chamada,
    sem tracking e sem reuso de landmarks velhos."""
    import mediapipe as mp
    opcoes = mp.tasks.vision.FaceLandmarkerOptions(
        base_options=mp.tasks.BaseOptions(
            model_asset_buffer=LANDMARKER.read_bytes()),
        running_mode=mp.tasks.vision.RunningMode.IMAGE,
        num_faces=1)
    return mp.tasks.vision.FaceLandmarker.create_from_options(opcoes)


def _landmarks_imagem(landmarker, bgr):
    """Landmarks (478, 3) em px ou None — checagem direta, sem reuso."""
    import mediapipe as mp
    rgb = cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB)
    res = landmarker.detect(
        mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb))
    if not res.face_landmarks:
        return None
    h, w = bgr.shape[:2]
    return np.array([(p.x * w, p.y * h, p.z * w)
                     for p in res.face_landmarks[0]], dtype=np.float32)


def _iou(a, b):
    ax1, ay1, ax2, ay2 = a[0], a[1], a[0] + a[2], a[1] + a[3]
    bx1, by1, bx2, by2 = b[0], b[1], b[0] + b[2], b[1] + b[3]
    iw = max(0, min(ax2, bx2) - max(ax1, bx1))
    ih = max(0, min(ay2, by2) - max(ay1, by1))
    inter = iw * ih
    union = (ax2 - ax1) * (ay2 - ay1) + (bx2 - bx1) * (by2 - by1) - inter
    return inter / max(union, 1e-9)


def _validar_decodificador(task_full, litert, quadros):
    """Acordo task (1.3.0) x LiteRT direto nos mesmos quadros.

    quadros: lista de (video, indice, quadro). Devolve o resumo do
    acordo (IoU da caixa, diferenca de score, erro dos keypoints —
    o LiteRT nao devolve keypoints aqui, so a caixa e o score)."""
    import mediapipe as mp
    ious, dscores, n_ambos, n_so_task, n_so_litert = [], [], 0, 0, 0
    for _nome, _i, q in quadros:
        ct = _caixas_task(task_full, q)
        cl = litert.detectar(q)
        bt = max(ct, key=lambda c: c[2] * c[3]) if ct else None
        bl = max(cl, key=lambda c: c[2] * c[3]) if cl else None
        if bt and bl:
            n_ambos += 1
            ious.append(_iou(bt, bl))
            dscores.append(abs(bt[4] - bl[4]))
        elif bt:
            n_so_task += 1
        elif bl:
            n_so_litert += 1
    return {"n_quadros": len(quadros), "n_ambos": n_ambos,
            "n_so_task": n_so_task, "n_so_litert": n_so_litert,
            "iou_medio": round(float(np.mean(ious)), 3) if ious else 0.0,
            "iou_min": round(float(np.min(ious)), 3) if ious else 0.0,
            "diff_score_media": round(float(np.mean(dscores)), 3)
            if dscores else 0.0,
            "diff_score_max": round(float(np.max(dscores)), 3)
            if dscores else 0.0}


def exp_perfil_fullrange(max_quadros=200, passo=1):
    """E-V12-1: full-range (task 1.3.0 + LiteRT direto) no perfil.

    Para cada video: caixa % e ms dos 3 detectores (task full,
    task curto, LiteRT full) + landmarks no recorte da caixa, com
    margens 1,2/1,5/2,0, em dois bracos — IMAGE (direto, sem reuso)
    e VIDEO (Rosto, igual a v1.1, para comparar com o baseline).
    O braco IMAGE do LiteRT nao se repete no VIDEO: a caixa dele
    e a mesma da task a menos de ~5 px (ver acordo)."""
    import mediapipe as mp
    print(f"  mediapipe {mp.__version__}", flush=True)
    task_full = _criar_detector_task(MODELO_FULL)
    task_curto = _criar_detector_task(MODELO_CURTO)
    litert = FullRangeLiteRT()
    rosto_base = cvmod.Rosto()
    rosto_recorte = cvmod.Rosto()
    landmarker_img = _criar_landmarker_imagem()
    out = {"videos": {}, "acordo_task_litert": None}
    videos = list(PERFIL) + list(CONTROLE)
    quadros_validacao = []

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
        n_total = len(quadros)
        linha = {"video": nome, "n_quadros": n_total}

        # (0) Base: landmarker no quadro inteiro, dois bracos.
        det_base_video = sum(
            1 for q, t in zip(quadros, tempos)
            if rosto_base.achar(q, t) is not None)
        det_base_img = sum(
            1 for q in quadros
            if _landmarks_imagem(landmarker_img, q) is not None)
        linha["base_video_pct"] = round(100 * det_base_video / n_total, 1)
        linha["base_imagem_pct"] = round(100 * det_base_img / n_total, 1)
        print(f"  {nome}: base video {linha['base_video_pct']}% "
              f"imagem {linha['base_imagem_pct']}%", flush=True)

        # (a) Caixas dos 3 detectores.
        detectores = (("task_full", lambda q: _caixas_task(task_full, q)),
                      ("task_curto", lambda q: _caixas_task(task_curto, q)),
                      ("litert_full", lambda q: litert.detectar(q)))
        caixas_por_detector = {}
        for rotulo, fn in detectores:
            n_caixa = 0
            ms_caixa = []
            caixas = []
            for q in quadros:
                t0 = time.monotonic()
                cs = fn(q)
                ms_caixa.append((time.monotonic() - t0) * 1000)
                if not cs:
                    caixas.append(None)
                    continue
                n_caixa += 1
                caixas.append(max(cs, key=lambda c: c[2] * c[3]))
            caixas_por_detector[rotulo] = caixas
            linha[rotulo] = {
                "caixa_pct": round(100 * n_caixa / max(n_total, 1), 1),
                "ms_caixa": _resumo(ms_caixa)}
            print(f"    {rotulo}: caixa {linha[rotulo]['caixa_pct']}% "
                  f"ms {_resumo(ms_caixa)['media']} "
                  f"(p90 {_resumo(ms_caixa)['p90']})", flush=True)

        # Acordo task-full x LiteRT-full, quadro a quadro.
        ious = []
        for ct, cl in zip(caixas_por_detector["task_full"],
                          caixas_por_detector["litert_full"]):
            if ct and cl:
                ious.append(_iou(ct, cl))
        linha["acordo_task_litert"] = {
            "n_ambos": len(ious),
            "iou_medio": round(float(np.mean(ious)), 3) if ious else 0.0,
            "iou_min": round(float(np.min(ious)), 3) if ious else 0.0}

        # (b) Landmarker no recorte da caixa, por margem e por braco.
        linha["recorte"] = {}
        for rotulo in ("task_full", "task_curto", "litert_full"):
            bracos = ("imagem", "video") if rotulo != "litert_full" \
                else ("imagem",)
            rec = {m: {"imagem": {"ok": 0, "ms": []},
                       "video": {"ok": 0, "ms": []}}
                   for m in MARGENS}
            for q, t, caixa in zip(quadros, tempos,
                                   caixas_por_detector[rotulo]):
                if caixa is None:
                    continue
                for margem in MARGENS:
                    recorte = _recorte_com_margem(q, caixa, margem)
                    if recorte is None:
                        continue
                    sub, _x0, _y0 = recorte
                    t0 = time.monotonic()
                    ok_img = _landmarks_imagem(landmarker_img, sub) \
                        is not None
                    rec[margem]["imagem"]["ms"].append(
                        (time.monotonic() - t0) * 1000)
                    if ok_img:
                        rec[margem]["imagem"]["ok"] += 1
                    if "video" in bracos:
                        t0 = time.monotonic()
                        ok_vid = rosto_recorte.achar(sub, t) is not None
                        rec[margem]["video"]["ms"].append(
                            (time.monotonic() - t0) * 1000)
                        if ok_vid:
                            rec[margem]["video"]["ok"] += 1
            linha["recorte"][rotulo] = {}
            for margem in MARGENS:
                linha["recorte"][rotulo][str(margem)] = {}
                for braco in bracos:
                    r = rec[margem][braco]
                    linha["recorte"][rotulo][str(margem)][braco] = {
                        "pct": round(100 * r["ok"] / max(n_total, 1), 1),
                        "ms_media": round(float(np.mean(r["ms"])), 2)
                        if r["ms"] else 0.0}
            print(f"    recorte {rotulo}: " + " ".join(
                f"{m}: img "
                f"{linha['recorte'][rotulo][str(m)]['imagem']['pct']}%"
                + (f" / vid "
                   f"{linha['recorte'][rotulo][str(m)]['video']['pct']}%"
                   if "video" in bracos else "")
                for m in MARGENS), flush=True)

        # Quadros de checagem visual (0, 50, 100, 150).
        (QUADROS_V12).mkdir(parents=True, exist_ok=True)
        for fi in (0, 50, 100, 150):
            if fi >= n_total:
                continue
            q = quadros[fi].copy()
            for rotulo, cor in (("task_full", (0, 200, 0)),
                                ("task_curto", (255, 150, 0)),
                                ("litert_full", (255, 0, 255))):
                caixa = caixas_por_detector[rotulo][fi]
                if caixa is None:
                    continue
                x, y, w, h = caixa[:4]
                cv2.rectangle(q, (x, y), (x + w, y + h), cor, 2)
                cv2.putText(q, rotulo, (x, max(12, y - 5)),
                            cv2.FONT_HERSHEY_SIMPLEX, 0.45, cor, 1)
            cv2.imwrite(str(QUADROS_V12 / f"{nome[:-4]}_q{fi:03d}.png"), q)
            if fi in (0, 50, 100, 150):
                quadros_validacao.append((nome, fi, quadros[fi]))
        out["videos"][nome] = linha

    out["acordo_task_litert"] = _validar_decodificador(
        task_full, litert, quadros_validacao)
    print(f"  acordo task x LiteRT: "
          f"{out['acordo_task_litert']}", flush=True)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--quadros", type=int, default=200)
    ap.add_argument("--passo", type=int, default=1)
    args = ap.parse_args()

    try:
        _criar_detector_task(MODELO_FULL)
    except OSError as erro:
        print("ERRO: o mediapipe 1.3.0 nao carregou a task "
              f"({erro}). Falta libEGL.so.1 / libGLESv2.so.2 no "
              "sistema (pacotes libegl1 + libgles2 do Ubuntu). "
              "Nada a ver com o .venv pinado.")
        raise SystemExit(1)

    resultado = exp_perfil_fullrange(max_quadros=args.quadros,
                                     passo=args.passo)
    resultado["experimento"] = (
        "E-V12-1: BlazeFace full-range no perfil — task mediapipe 1.3.0 "
        "vs TFLite direto (LiteRT, decodificacao CenterNet na mao) vs "
        "BlazeFace curto (task 1.3.0); landmarker no recorte, "
        "margens 1,2/1,5/2,0, bracos IMAGE (direto, sem reuso) e "
        "VIDEO (Rosto, igual a v1.1)")
    resultado["baseline_v11"] = {
        "fonte": "testes/resultados_v11_perfil.json (mediapipe "
                 "0.10.32, .venv pinado)",
        "caixa_curto_pct": {"v01_videoconferencia.mp4": 89.5,
                            "v03_fone_tela.mp4": 100.0,
                            "v07_lado_oculos.mp4": 81.0},
        "recorte_curto_pct": {
            "v01_videoconferencia.mp4": {"1.2": 0.0, "1.5": 0.0,
                                         "2.0": 0.5},
            "v03_fone_tela.mp4": {"1.2": 22.0, "1.5": 21.5, "2.0": 4.0},
            "v07_lado_oculos.mp4": {"1.2": 2.5, "1.5": 6.0,
                                    "2.0": 12.0}},
        "base_pct": {"v01_videoconferencia.mp4": 0.0,
                     "v03_fone_tela.mp4": 37.3,
                     "v07_lado_oculos.mp4": 65.7}}
    (INDICADORES).mkdir(parents=True, exist_ok=True)
    caminho = INDICADORES / "resultados_v12_perfil.json"
    caminho.write_text(json.dumps(resultado, indent=1,
                                  ensure_ascii=False))
    print(f"salvo {caminho}")

    # Detalhe do caminho LiteRT (decodificador + acordo), separado.
    detalhe = {
        "caminho": "TFLite direto (ai_edge_litert 2.4.1, venv "
                   ".venv-v12-exp) + decodificacao CenterNet na mao",
        "modelo": {"arquivo": "blaze_face_full_range.tflite",
                   "bytes": MODELO_FULL.stat().st_size,
                   "entrada": [1, 192, 192, 3],
                   "saidas": {"regressor": [1, 2304, 16],
                              "classificador": [1, 2304, 1]}},
        "decodificador": {
            "pre_processo": "letterbox 640x480 -> 192x144 + 24 px pad "
                            "preto em cima/embaixo, [-1, 1]",
            "ancoras": "grade unica 48x48 (stride 4), centros "
                       "((x+0,5)/48, (y+0,5)/48), tamanho 0,05",
            "regressor": "[yc, xc, h, w, kp0x, kp0y, ..., kp5x, kp5y] "
                         "(ordem reversa); centro = ancora + reg*0,005; "
                         "tamanho = reg*0,005 (ancora 0,05 / escala 10)",
            "score": "sigmoide(classificador) >= 0,5",
            "nms": "IoU 0,3"},
        "acordo_task_litert": resultado["acordo_task_litert"],
        "nota": "O tflite-runtime nao tem wheel para este "
                "Python/plataforma (pip: 'No matching distribution'); "
                "ai_edge_litert 2.4.1 e o sucessor oficial (LiteRT), "
                "mesmo interpretador TFLite. A task 1.3.0 tambem usa "
                "LiteRT por baixo — os dois caminhos rodam o mesmo "
                ".tflite; a diferenca e so o pre-processo (o resize "
                "interno da task) e a decodificacao.",
    }
    caminho2 = INDICADORES / "resultados_v12_perfil_fullrange.json"
    caminho2.write_text(json.dumps(detalhe, indent=1,
                                   ensure_ascii=False))
    print(f"salvo {caminho2}")


if __name__ == "__main__":
    main()
