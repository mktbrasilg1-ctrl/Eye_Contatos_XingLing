#!/usr/bin/env python3
"""Medir o teste ao vivo (E7) no PC do Tony — Windows 10/11, webcam real.

Roda no Windows, com o .venv pinado do projeto (mediapipe 0.10.32 +
pyvirtualcam 0.15.0):
    .venv\\Scripts\\python.exe teste-ao-vivo\\medir_e7.py [--segundos 60]

O que mede (duas fases, sem mexer no programa):
  Fase 1 — loop direto (60 s): webcam real -> Rosto + Corretor
  (overlay, forca 0.7). Por quadro: ms_rosto, ms_corr, ms_total,
  deteccao (sim/nao), corrigindo (forca > 0.05), desloc_rel da iris.
  Fase 2 — programa de verdade (60 s): main() com a janela de
  controle aberta e a camera virtual ligada; o tempo por quadro e o
  intervalo entre previas (fim a fim, como no teste da janela).

Saida: teste-ao-vivo/resultados/e7_<data-hora>.json (+ um .json por
fase). O Tony manda esses arquivos de volta — e com eles a gente
compara com os numeros medidos aqui (p90 30,07 ms com janela, v1.0)
e decide o que falta. Nao precisa de GPU nem de RTX: e CPU, como o
programa foi feito para ser.

Se a webcam nao abrir, o script diz qual indice tentou e para — nao
trava. Se a camera virtual nao estiver instalada, a fase 2 roda so
com a previa (e avisa).
"""
import argparse
import json
import sys
import threading
import time
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (antes: pasta teste-02)
sys.path.insert(0, str(RAIZ / "programa"))
import contato_visual as cvmod  # noqa: E402
import janela_controle as jmod  # noqa: E402

RESULTADOS = AQUI / "resultados"


def _resumo(v):
    if not v:
        return {"n": 0}
    o = sorted(v)
    return {"n": len(v),
            "media_ms": round(float(np.mean(v)), 2),
            "p50_ms": round(float(o[len(o) // 2]), 2),
            "p90_ms": round(float(o[min(len(o) - 1, int(0.9 * len(o)))]), 2),
            "max_ms": round(float(np.max(v)), 2)}


def fase1_loop_direto(segundos=60, camera=0):
    """Fase 1: webcam real -> detector + corretor, sem janela."""
    print(f"--- Fase 1: loop direto ({segundos} s, camera {camera}) ---")
    cap = cv2.VideoCapture(camera, cv2.CAP_DSHOW)
    if not cap.isOpened():
        cap = cv2.VideoCapture(camera)
    if not cap.isOpened():
        return {"fase": 1, "erro": f"webcam {camera} nao abriu"}
    cap.set(cv2.CAP_PROP_FRAME_WIDTH, 640)
    cap.set(cv2.CAP_PROP_FRAME_HEIGHT, 480)
    largura = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH) or 640)
    altura = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT) or 480)
    print(f"Webcam aberta: {largura}x{altura}")
    rosto = cvmod.Rosto()
    cfg = dict(cvmod.PADRAO)
    cfg["calibrado"] = None
    cfg["forca"] = 0.7
    cfg["modo"] = "overlay"
    corr = cvmod.Corretor(cfg, threads=1, semente=1234)
    ms_rosto, ms_corr, ms_total, desloc_rel = [], [], [], []
    n, det, corrigindo = 0, 0, 0
    t_fim = time.monotonic() + segundos
    ultimo = None
    while time.monotonic() < t_fim:
        ok, quadro = cap.read()
        if not ok:
            time.sleep(0.01)
            continue
        if (quadro.shape[1], quadro.shape[0]) != (640, 480):
            quadro = cv2.resize(quadro, (640, 480))
        tempo = time.monotonic()
        n += 1
        t0 = time.monotonic()
        p = rosto.achar(quadro, tempo)
        ms_rosto.append((time.monotonic() - t0) * 1000)
        if p is not None:
            det += 1
            ultimo = p
        else:
            # Sem deteccao neste quadro, usa o ultimo rosto por ate
            # 0,25 s (o mesmo criterio do harness) — senao pula.
            t_ultimo = getattr(corr, "tempo_ultimo_p", None)
            if (ultimo is None or t_ultimo is None
                    or tempo - t_ultimo > 0.25):
                ms_corr.append(0.0)
                ms_total.append((time.monotonic() - t0) * 1000)
                continue
            p = ultimo
        t1 = time.monotonic()
        corr.corrigir(quadro, p, tempo)
        ms_corr.append((time.monotonic() - t1) * 1000)
        ms_total.append((time.monotonic() - t0) * 1000)
        if float(np.mean(corr.forca_atual)) > 0.05:
            corrigindo += 1
        for i, olho in enumerate(cvmod.OLHOS):
            d = corr.desloc_ultimo[i]
            if d is None:
                continue
            larg = float(np.linalg.norm(p[olho[1], :2] - p[olho[0], :2])) or 1.0
            desloc_rel.append(float(np.linalg.norm(d)) / larg)
    cap.release()
    res = {"fase": 1, "segundos": segundos, "camera": camera,
           "resolucao_webcam": f"{largura}x{altura}",
           "quadros": n,
           "deteccao_pct": round(100 * det / max(n, 1), 1),
           "corrigindo_pct": round(100 * corrigindo / max(n, 1), 1),
           "ms_rosto": _resumo(ms_rosto),
           "ms_corr": _resumo(ms_corr),
           "ms_total": _resumo(ms_total),
           "desloc_rel": _resumo(desloc_rel)}
    print(f"  quadros {n} det {res['deteccao_pct']}% "
          f"corrigindo {res['corrigindo_pct']}%")
    print(f"  ms_total media {res['ms_total']['media_ms']} "
          f"p90 {res['ms_total']['p90_ms']} max {res['ms_total']['max_ms']}")
    print(f"  ms_rosto p90 {res['ms_rosto']['p90_ms']} "
          f"ms_corr p90 {res['ms_corr']['p90_ms']}")
    return res


def fase2_programa_completo(segundos=60):
    """Fase 2: main() de verdade, com janela e camera virtual.

    v1.1 (janela unica) — o programa agora abre UMA janela so (video
    dentro da janela de controle): nao ha mais cv2.waitKey/imshow no
    loop, entao o fim e simulado pedindo "sair" na janela apos
    `segundos` segundos (a espera e por tempo, nao por quadros — ao
    vivo nao ha numero fixo de quadros). O tempo por quadro e o
    intervalo entre quadros entregues a previa (fim a fim)."""
    print(f"--- Fase 2: programa completo ({segundos} s, com janela) ---")
    tempos = []
    mostrar_orig = jmod.JanelaControle.mostrar_previa_bgr

    def mostrar_registrada(self, quadro):
        tempos.append(time.monotonic())
        return mostrar_orig(self, quadro)

    jmod.JanelaControle.mostrar_previa_bgr = mostrar_registrada
    instancias = []
    init_orig = jmod.JanelaControle.__init__

    def init_registrada(self, *a, **k):
        instancias.append(self)
        return init_orig(self, *a, **k)

    jmod.JanelaControle.__init__ = init_registrada
    sys.argv = ["contato_visual.py", "--camera", "0", "--pular", "1"]
    t0 = time.monotonic()

    def _encerrar():
        # Espera `segundos` e pede "sair" na janela (o loop encerra
        # pelo aplicar_ui, como se o usuario fechasse a janela).
        time.sleep(segundos)
        if instancias:
            instancias[0].pedir("sair")

    timer = threading.Thread(target=_encerrar, daemon=True)
    timer.start()
    # Rede de seguranca: se a janela nao abrir, o programa cai para a
    # previa OpenCV (duas_janelas) — ai o fim vem pelo waitKey, como
    # antes. Sem ela, a fase 2 ficaria rodando para sempre.
    waitkey_orig = cv2.waitKey
    t_fim = time.monotonic() + segundos

    def waitkey_tempo(ms=1):
        if time.monotonic() >= t_fim:
            return ord("q")
        return waitkey_orig(ms)

    cv2.waitKey = waitkey_tempo
    try:
        cvmod.main()
    finally:
        cv2.waitKey = waitkey_orig
        jmod.JanelaControle.mostrar_previa_bgr = mostrar_orig
        jmod.JanelaControle.__init__ = init_orig
    # tempos[0] e a splash (antes do detector carregar); o primeiro
    # intervalo e o carregamento, nao um quadro — descarta.
    intervalos = [(b - a) * 1000 for a, b in zip(tempos, tempos[1:])]
    intervalos = intervalos[1:] if intervalos else intervalos
    regime = intervalos[30:] if len(intervalos) > 30 else intervalos
    res = {"fase": 2, "segundos": segundos,
           "quadros_mostrados": len(tempos) - 1,
           "tempo_parede_s": round(time.monotonic() - t0, 1),
           "ms_fim_a_fim": _resumo(intervalos),
           "ms_fim_a_fim_regime_apos_30": _resumo(regime)}
    r = res["ms_fim_a_fim_regime_apos_30"]
    print(f"  quadros {len(tempos) - 1} p90 fim a fim {r['p90_ms']} ms "
          f"(media {r['media_ms']}, max {r['max_ms']})")
    print(f"  Meta < 33 ms: {'OK' if r['p90_ms'] < 33 else 'ESTOUROU'}")
    return res


def main():
    ap = argparse.ArgumentParser(description="E7: medir o teste ao vivo")
    ap.add_argument("--segundos", type=int, default=60)
    ap.add_argument("--camera", type=int, default=0)
    ap.add_argument("--fase", type=int, choices=[1, 2, 0], default=0,
                    help="0 = as duas fases; 1 ou 2 = so uma")
    args = ap.parse_args()
    RESULTADOS.mkdir(parents=True, exist_ok=True)
    carimbo = time.strftime("%Y-%m-%d-%H-%M-%S")
    print(f"Contato Visual {cvmod.VERSAO} — E7 (teste ao vivo)")
    print(f"Python {sys.version.split()[0]} | {sys.executable}")
    resultados = {"versao": cvmod.VERSAO, "quando": carimbo,
                  "segundos_por_fase": args.segundos}
    if args.fase in (0, 1):
        resultados["fase1"] = fase1_loop_direto(args.segundos, args.camera)
    if args.fase in (0, 2):
        resultados["fase2"] = fase2_programa_completo(args.segundos)
    saida = RESULTADOS / f"e7_{carimbo}.json"
    saida.write_text(json.dumps(resultados, indent=2, ensure_ascii=False),
                     encoding="utf-8")
    print(f"\nResultados salvos em {saida}")
    print("Mande esse arquivo de volta (e o que voce viu na tela).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
