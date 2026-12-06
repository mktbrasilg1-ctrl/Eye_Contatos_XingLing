"""R-C8 (v1.1) — medir o ms/quadro fim a fim com a JANELA UNICA aberta.

Roda o programa de verdade (main() do contato_visual.py) duas vezes
sob X virtual, com a camera trocada por um video de teste (v04) e a
camera virtual desligada (--sem-virtual):
  A) sem janela nenhuma (import forçado a falhar — a base do loop);
  B) com a janela unica de verdade (video dentro da janela, tkinter).
O tempo por quadro e o intervalo entre quadros entregues a previa —
no modo A, entre chamadas de cv2.imshow (testar_janela.rodar); no
modo B, entre chamadas de JanelaControle.mostrar_previa_bgr (o mesmo
instante: um quadro inteiro do loop). O video acaba sozinho (277
quadros) e o loop encerra apos 100 leituras falhadas.

Alem do p90, mede o custo da conversao da previa (BGR -> PhotoImage)
na thread da janela — fora do caminho critico do loop, mas dividindo
a mesma CPU.

Uso (com o venv do teste_video, sob X virtual):
    xvfb-run -a venv/bin/python testar_janela_unica.py [--max 300]

Saida: testes/resultados_janela_unica.json + impresso no terminal.
Roda em Linux, sem webcam e sem Windows: mede o custo da janela
nesta CPU, NAO prova como fica no Windows com webcam real.
"""

import argparse
import json
import sys
import time
from pathlib import Path

import cv2

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
PROJETO = RAIZ / "programa"
VIDEO = (Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing"
         / "projeto-contato-visual" / "teste_video" / "videos"
         / "v04_telefone_tela.mp4")
sys.path.insert(0, str(PROJETO))

import contato_visual as cvmod  # noqa: E402
import janela_controle as jmod  # noqa: E402
import testar_janela as tjanela  # noqa: E402


def resumo(v):
    if not v:
        return {"n": 0}
    ordenado = sorted(v)
    return {"n": len(v),
            "media_ms": round(sum(v) / len(v), 2),
            "p50_ms": round(ordenado[len(ordenado) // 2], 2),
            "p90_ms": round(ordenado[min(len(ordenado) - 1,
                                         int(0.9 * len(ordenado)))], 2),
            "max_ms": round(max(v), 2)}


def rodar_unica(max_quadros, ppm=False, intervalo_ms=33, previa_largura=640):
    """Uma passada do main() com a janela unica. Devolve as metricas."""
    # Camera trocada pelo video de teste.
    video = str(VIDEO)
    cvmod.abrir_camera = lambda indice, largura, altura: cv2.VideoCapture(video)
    # Experimentos da v1.1/v1.2: caminho PPM e intervalo da previa.
    jmod._FORCAR_PPM = bool(ppm)
    # v1.2: o intervalo e a largura da previa vao pela linha de comando
    # (flags --previa-intervalo-ms / --previa-largura, valem sobre o
    # config) — o modulo nao e mais remendado aqui.
    # Janela unica de verdade: o teste A trocou sys.modules
    # ["janela_controle"] pelo modulo falso; aqui volta o modulo REAL
    # (jmod) — se so apagasse a entrada, o import dentro do main()
    # carregaria o arquivo DE NOVO num objeto diferente, e os patches
    # abaixo nao valeriam para a classe que o main() usa.
    sys.modules["janela_controle"] = jmod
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
    sys.argv = ["contato_visual.py", "--camera", "0", "--sem-virtual",
                "--pular", "1",
                "--previa-intervalo-ms", str(int(intervalo_ms)),
                "--previa-largura", str(int(previa_largura))]
    t0 = time.monotonic()
    try:
        cvmod.main()
    finally:
        jmod.JanelaControle.mostrar_previa_bgr = mostrar_orig
        jmod.JanelaControle.__init__ = init_orig
    parede = time.monotonic() - t0
    # tempos[0] e a splash (antes do detector carregar); o primeiro
    # intervalo e o carregamento, nao um quadro — descarta.
    intervalos = [(b - a) * 1000 for a, b in zip(tempos, tempos[1:])]
    intervalos = intervalos[1:] if intervalos else intervalos
    # Os 30 primeiros quadros tem aquecimento (modelo, janela); o resto
    # e o regime.
    regime = intervalos[30:] if len(intervalos) > 30 else intervalos
    # Custo da conversao da previa, medido dentro da janela.
    conv = []
    if instancias:
        janela = instancias[0]
        conv = janela.previa_ms()
        try:
            janela._raiz.after(0, janela._raiz.destroy)
        except Exception:  # noqa: BLE001 - janela ja fechada
            pass
        time.sleep(0.2)
    return {"com_janela": True, "janela": "unica",
            "quadros_mostrados": len(tempos) - 1,
            "tempo_parede_s": round(parede, 1),
            "todos": resumo(intervalos),
            "regime_apos_30": resumo(regime),
            "conversao_previa_ms": resumo(conv),
            "conversao_metodo": ("ppm" if ppm else
                                 "pillow" if jmod._TEM_PILLOW else "ppm"),
            "previa_intervalo_ms": int(intervalo_ms),
            "previa_largura": int(previa_largura)}


def main():
    ap = argparse.ArgumentParser(
        description="R-C8: ms/quadro com a janela unica aberta")
    ap.add_argument("--max", type=int, default=300)
    ap.add_argument("--ppm", action="store_true",
                    help="experimento: forcar o caminho PPM (sem Pillow)")
    ap.add_argument("--intervalo", type=int, default=33,
                    help="experimento: intervalo da previa na tela (ms)")
    ap.add_argument("--largura-previa", type=int, default=640,
                    help="v1.2: largura da previa na janela unica (px)")
    ap.add_argument("--so-unica", action="store_true",
                    help="pular a passada SEM janela (so medir a unica)")
    ap.add_argument("--saida", default=str(
        AQUI / "resultados_janela_unica.json"))
    args = ap.parse_args()
    if not VIDEO.exists():
        print(f"Video nao encontrado: {VIDEO}")
        return 1
    # O config.json e o mesmo nas duas passadas (o programa pode salvar).
    arq_config = PROJETO / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    resultados = []
    try:
        res_a = None
        if not args.so_unica:
            print("--- SEM janela nenhuma ---")
            res_a = tjanela.rodar(args.max, com_janela=False, pular=1)
            resultados.append(res_a)
            r = res_a["regime_apos_30"]
            print(f"  quadros {res_a['quadros_mostrados']}  parede "
                  f"{res_a['tempo_parede_s']} s  regime: media {r['media_ms']} ms  "
                  f"p50 {r['p50_ms']}  p90 {r['p90_ms']}  max {r['max_ms']}")
        print("--- COM janela unica "
              f"({'ppm' if args.ppm else 'pillow'}, "
              f"previa {args.largura_previa}px a cada {args.intervalo} ms) ---")
        res_b = rodar_unica(args.max, ppm=args.ppm,
                            intervalo_ms=args.intervalo,
                            previa_largura=args.largura_previa)
        resultados.append(res_b)
        r = res_b["regime_apos_30"]
        print(f"  quadros {res_b['quadros_mostrados']}  parede "
              f"{res_b['tempo_parede_s']} s  regime: media {r['media_ms']} ms  "
              f"p50 {r['p50_ms']}  p90 {r['p90_ms']}  max {r['max_ms']}")
        c = res_b["conversao_previa_ms"]
        print(f"  conversao da previa ({res_b['conversao_metodo']}): "
              f"media {c.get('media_ms')} ms  p90 {c.get('p90_ms')}  "
              f"max {c.get('max_ms')}  n={c.get('n')}")
        if res_a is not None:
            delta = round(res_b["regime_apos_30"]["media_ms"]
                          - res_a["regime_apos_30"]["media_ms"], 2)
            print(f"\nCusto da janela unica: {delta:+.2f} ms/quadro "
                  f"(media em regime, {res_b['regime_apos_30']['n']} quadros)")
        else:
            delta = None
        print(f"Meta < 33 ms: "
              f"{'OK' if res_b['regime_apos_30']['p90_ms'] < 33 else 'ESTOUROU'} "
              f"(p90 com janela unica: {res_b['regime_apos_30']['p90_ms']} ms)")
        saida = {"versao": cvmod.VERSAO, "video": VIDEO.name,
                 "max_quadros": args.max, "pular": 1,
                 "passadas": resultados,
                 "custo_janela_unica_ms_media": delta}
    finally:
        if config_orig is not None:
            arq_config.write_bytes(config_orig)
        elif arq_config.exists():
            arq_config.unlink()
    Path(args.saida).write_text(json.dumps(saida, indent=2, ensure_ascii=False),
                                encoding="utf-8")
    print(f"Resultados salvos em {args.saida}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
