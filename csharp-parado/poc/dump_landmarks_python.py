#!/usr/bin/env python3
"""Dump dos landmarks do Python v1.2, no MESMO formato do binário Rust.

Gera, para cada vídeo v01–v07, `<saida>/landmarks_<video>_python.bin`:
float32 little-endian, layout [quadro][478][x, y, z] em PIXELS, com a MESMA
conversão do contato_visual.py (`p.x*w, p.y*h, p.z*w`) e as MESMAS opções do
Python v1.2 (running_mode=VIDEO, num_faces=1, confianças padrão do MediaPipe
0,5 — `confianca_minima` não setada no padrão). Quadro sem detecção = 478×3
NaN, igual ao lado Rust. É esse arquivo que o `comparar.py` usa.

O Python v1.2 NÃO guarda landmarks em nenhum JSON — por isso este dump
existe: sem ele não há como calcular a diferença Rust vs Python.

Rodar com um Python que tenha mediapipe 0.10.32 + opencv (o .venv pinado
da v1.3 NÃO existe mais neste servidor — verificado 2026-12-05; recriar com
`python3 -m venv` + `pip install -r
../teste-02/programa/requirements.txt`, ou rodar no PC do Tony).
NÃO modifica nenhum arquivo do teste-02 — só lê os vídeos e o modelo.

Uso:
    python3 dump_landmarks_python.py [--videos DIR] [--modelo ARQ] [--saida DIR] [--max-quadros N]
"""

import argparse
import math
import os
import struct
import sys

VIDEOS = [
    "v01_videoconferencia.mp4",
    "v02_olhando_tela.mp4",
    "v03_fone_tela.mp4",
    "v04_telefone_tela.mp4",
    "v05_oculos_tela.mp4",
    "v06_oculos_luz_fraca.mp4",
    "v07_lado_oculos.mp4",
]
N_LANDMARKS = 478


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--videos", default="/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos")
    ap.add_argument("--modelo", default="/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task")
    ap.add_argument("--saida", default="/home/hatch/workspace/prototipo-teste/teste-03/poc/resultados")
    ap.add_argument("--max-quadros", type=int, default=0)
    args = ap.parse_args()

    import cv2
    import mediapipe as mp

    os.makedirs(args.saida, exist_ok=True)
    if not os.path.exists(args.modelo):
        sys.exit(f"modelo não encontrado: {args.modelo}")

    opcoes = mp.tasks.vision.FaceLandmarkerOptions(
        base_options=mp.tasks.BaseOptions(model_asset_buffer=open(args.modelo, "rb").read()),
        running_mode=mp.tasks.vision.RunningMode.VIDEO,
        num_faces=1,
    )
    for nome in VIDEOS:
        # Detector novo por vídeo: o `detect_for_video` exige timestamps
        # sempre crescentes; reutilizar o mesmo entre vídeos reiniciaria o
        # relógio em 0 e o MediaPipe recusaria ("Input timestamp must be
        # monotonically increasing"). Mesmo erro corrigido no lado Rust.
        detector = mp.tasks.vision.FaceLandmarker.create_from_options(opcoes)
        caminho = os.path.join(args.videos, nome)
        cap = cv2.VideoCapture(caminho)
        if not cap.isOpened():
            sys.exit(f"não abriu o vídeo: {caminho}")
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        largura = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
        altura = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
        saida_bin = os.path.join(args.saida, f"landmarks_{nome[:-4]}_python.bin")
        lidos = 0
        detectados = 0
        ultimo_ms = -1
        with open(saida_bin, "wb") as f:
            while True:
                if args.max_quadros > 0 and lidos >= args.max_quadros:
                    break
                ok, bgr = cap.read()
                if not ok:
                    break
                rgb = cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB)
                # Timestamp igual ao contato_visual.py (achar): tempo do vídeo
                # em ms, sempre crescente (ultimo_ms + 1 no mínimo).
                ms = max(int(lidos * 1000.0 / fps), ultimo_ms + 1)
                ultimo_ms = ms
                res = detector.detect_for_video(
                    mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb), ms
                )
                if res.face_landmarks:
                    detectados += 1
                    pts = res.face_landmarks[0]
                    for p in pts[:N_LANDMARKS]:
                        f.write(struct.pack("<fff", p.x * largura, p.y * altura, p.z * largura))
                    for _ in range(len(pts), N_LANDMARKS):
                        f.write(struct.pack("<fff", math.nan, math.nan, math.nan))
                else:
                    nan = struct.pack("<f", math.nan)
                    f.write(nan * (N_LANDMARKS * 3))
                lidos += 1
        cap.release()
        detector.close()
        print(f"{nome}: {largura}x{altura} {fps:.0f}fps quadros={lidos} "
              f"deteccao={detectados}/{lidos} ({100.0 * detectados / max(lidos, 1):.1f}%) "
              f"-> {saida_bin}")
    print("OK")


if __name__ == "__main__":
    main()
