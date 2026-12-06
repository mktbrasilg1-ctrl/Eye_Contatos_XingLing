"""R-C3 — medir o ms/quadro fim a fim COM a janela de controle aberta.

Roda o programa de verdade (main() do contato_visual.py) duas vezes
sob X virtual, com a camera trocada por um video de teste (v04) e a
camera virtual desligada (--sem-virtual):
  A) sem a janela de controle (import forçado a falhar);
  B) com a janela de controle aberta (tkinter de verdade).
A tecla Q e simulada apos N quadros. O tempo por quadro e o intervalo
entre chamadas de cv2.imshow (leitura + detector + correcao + janela
+ previa) — fim a fim, nao so a correcao.

Uso (com o venv do teste_video, sob X virtual):
    xvfb-run -a venv/bin/python testar_janela.py [--max 300]

Saida: testes/resultados_janela.json + impresso no terminal.
Roda em Linux, sem webcam e sem Windows: mede o custo da janela
nesta CPU, NAO prova como fica no Windows com webcam real.
"""

import argparse
import json
import sys
import time
import types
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


def rodar(max_quadros, com_janela, pular=1):
    """Uma passada do main() com a camera = video. Devolve as metricas."""
    # Camera trocada pelo video de teste.
    video = str(VIDEO)
    cvmod.abrir_camera = lambda indice, largura, altura: cv2.VideoCapture(video)
    # Janela desligada (A) ou de verdade (B).
    if com_janela:
        sys.modules.pop("janela_controle", None)
    else:
        falso = types.ModuleType("janela_controle")

        class JanelaControleFalha:
            def __init__(self, *a, **k):
                raise RuntimeError("janela desligada para o teste")

        falso.JanelaControle = JanelaControleFalha
        sys.modules["janela_controle"] = falso
    # imshow: registra o instante de cada quadro mostrado.
    tempos = []
    imshow_orig = cv2.imshow

    def imshow_registrada(nome, quadro):
        tempos.append(time.monotonic())
        return imshow_orig(nome, quadro)

    cv2.imshow = imshow_registrada
    # waitKey: sai com Q apos max_quadros quadros.
    waitkey_orig = cv2.waitKey
    contador = {"n": 0}

    def waitkey_falso(ms=1):
        contador["n"] += 1
        if contador["n"] >= max_quadros:
            return ord("q")
        return waitkey_orig(ms)

    cv2.waitKey = waitkey_falso
    # v1.1 (janela unica) — a medicao e por imshow/waitKey falsos: so
    # existem no modo --duas-janelas (na janela unica a previa vai
    # para o Label e as teclas chegam por ler_tecla; o teste da janela
    # unica e testar_janela_unica.py).
    sys.argv = ["contato_visual.py", "--camera", "0", "--sem-virtual",
                "--pular", str(pular), "--duas-janelas"]
    t0 = time.monotonic()
    try:
        cvmod.main()
    finally:
        cv2.imshow = imshow_orig
        cv2.waitKey = waitkey_orig
    parede = time.monotonic() - t0
    intervalos = [(b - a) * 1000 for a, b in zip(tempos, tempos[1:])]
    # Os 30 primeiros quadros tem aquecimento (modelo, janela); o resto
    # e o regime.
    regime = intervalos[30:] if len(intervalos) > 30 else intervalos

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

    return {"com_janela": com_janela,
            "quadros_mostrados": len(tempos),
            "tempo_parede_s": round(parede, 1),
            "todos": resumo(intervalos),
            "regime_apos_30": resumo(regime)}


def main():
    ap = argparse.ArgumentParser(description="R-C3: ms/quadro com a janela aberta")
    ap.add_argument("--max", type=int, default=300)
    ap.add_argument("--pular", type=int, default=1)
    ap.add_argument("--saida", default=str(
        AQUI / "resultados_janela.json"))
    args = ap.parse_args()
    if not VIDEO.exists():
        print(f"Video nao encontrado: {VIDEO}")
        return 1
    # O config.json e o mesmo nas duas passadas (o programa pode salvar).
    arq_config = PROJETO / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    resultados = []
    try:
        for com_janela in (False, True):
            print(f"--- {'COM' if com_janela else 'SEM'} janela de controle ---")
            res = rodar(args.max, com_janela, pular=args.pular)
            resultados.append(res)
            r = res["regime_apos_30"]
            print(f"  quadros {res['quadros_mostrados']}  parede {res['tempo_parede_s']} s  "
                  f"regime: media {r['media_ms']} ms  p50 {r['p50_ms']}  "
                  f"p90 {r['p90_ms']}  max {r['max_ms']}")
        a, b = resultados
        delta = round(b["regime_apos_30"]["media_ms"]
                      - a["regime_apos_30"]["media_ms"], 2)
        print(f"\nCusto da janela: {delta:+.2f} ms/quadro "
              f"(media em regime, {b['regime_apos_30']['n']} quadros)")
        print(f"Meta < 33 ms: {'OK' if b['regime_apos_30']['p90_ms'] < 33 else 'ESTOUROU'} "
              f"(p90 com janela: {b['regime_apos_30']['p90_ms']} ms)")
        saida = {"versao": cvmod.VERSAO, "video": VIDEO.name,
                 "max_quadros": args.max, "pular": args.pular,
                 "passadas": resultados,
                 "custo_janela_ms_media": delta}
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
