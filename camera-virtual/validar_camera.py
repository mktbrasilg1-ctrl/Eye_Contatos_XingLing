#!/usr/bin/env python3
"""Validar a camera virtual propria no PC do Tony (Windows 10/11).

Roda no Windows, com o .venv do projeto (pyvirtualcam 0.15.0):
    .venv\\Scripts\\python.exe camera-virtual\\validar_camera.py

O que faz:
  1. Lista os backends do pyvirtualcam neste Windows (esperado: obs e
     unitycapture) e a versao do pyvirtualcam.
  2. Abre a nossa camera pelo nome ("Contato Visual Virtual Camera")
     com backend='unitycapture' e envia 60 quadros de teste (um
     gradiente animado, para confirmar que o quadro chega e muda).
  3. Devolve OK ou o erro exato — sem abrir o Zoom (a prova no Zoom
     e o passo seguinte, no roteiro E7).

Se a camera nao estiver instalada: o passo 2 falha com a mensagem do
pyvirtualcam (ex.: "device not found") — instalar primeiro com
instalar.bat (admin) e rodar de novo. Se o backend 'unitycapture'
nao existir, o pyvirtualcam nao e o 0.15.0 ou nao esta no Windows.
"""
import sys
import time

NOME = "Contato Visual Virtual Camera"


def main():
    try:
        import numpy as np
        import pyvirtualcam
        from pyvirtualcam import camera as _pvc
    except ImportError as erro:
        print(f"FALHOU: pyvirtualcam nao instalado ({erro}).")
        print("Instale o projeto de novo (requirements.txt: "
              "pyvirtualcam==0.15.0).")
        return 1
    print(f"pyvirtualcam {pyvirtualcam.__version__}")
    print(f"backends: {sorted(_pvc.BACKENDS.keys())}")
    if "unitycapture" not in _pvc.BACKENDS:
        print("FALHOU: backend 'unitycapture' nao existe aqui.")
        print("Esperado no Windows com pyvirtualcam 0.15.0: obs e "
              "unitycapture.")
        return 1
    try:
        cam = pyvirtualcam.Camera(width=640, height=480, fps=30,
                                  fmt=pyvirtualcam.PixelFormat.BGR,
                                  backend="unitycapture", device=NOME)
    except Exception as erro:
        print(f"FALHOU ao abrir '{NOME}' (backend unitycapture): {erro}")
        print("A camera esta instalada? Rode instalar.bat como "
              "administrador e tente de novo.")
        return 1
    print(f"Aberta: {cam.device} (backend {cam.backend})")
    try:
        t0 = time.monotonic()
        for i in range(60):
            quadro = np.zeros((480, 640, 3), dtype=np.uint8)
            # Gradiente animado: prova que o quadro chega e muda.
            quadro[:, :, 0] = (i * 4) % 256
            quadro[:, :, 1] = np.linspace(0, 255, 640, dtype=np.uint8)
            quadro[:, :, 2] = 128
            cam.send(quadro)
            cam.sleep_until_next_frame()
        print(f"OK: 60 quadros enviados em {time.monotonic() - t0:.1f} s.")
        print("A camera aceita quadros. Proximo passo: abrir o Zoom/Teams,")
        print(f"escolher '{NOME}' e confirmar que o gradiente aparece.")
        return 0
    finally:
        cam.close()


if __name__ == "__main__":
    raise SystemExit(main())
