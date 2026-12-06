"""Testes da v0.8 (teste-02, R-C5) — o que o harness de video nao cobre.

1. `compor_previa` (tela dividida): metade real / metade com efeito,
   rotulos e linha no meio; custo por quadro.
2. `abrir_fonte` / `ler_fonte` (modo arquivo de video): abre, falta,
   vazio e volta ao comeco quando acaba.
3. Expandir ao olhar para baixo (A45): mecanismo com landmarks
   sinteticos (a condicao quase nao acontece nos 7 videos — a iris
   fica no terco de cima — entao o mecanismo e provado aqui).
4. Cor da iris (A67): as 4 lentes mudam o matiz do olho para o lado
   da cor pedida, preservando a luminancia (textura).
5. Mensagem de centro (A44): distancia do landmark 195 ao centro.
6. Janela de controle (sob X virtual): botoes de camera, radio de
   cor, tela dividida, fonte — o que o usuario pediu chega no `ler()`.
7. Modo video fim a fim: o programa de verdade com `--video`,
   400 quadros (o video tem ~300 — prova que volta ao comeco).

Uso (com o venv do teste_video, sob X virtual para os itens 6-7):
    xvfb-run -a venv/bin/python testar_v08.py [--sem-janela]

Saida: impresso no terminal + testes/resultados_v08_testes.json.
"""

import argparse
import json
import sys
import time
import types
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
PROJETO = RAIZ / "programa"
VIDEOS = (Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing"
          / "projeto-contato-visual" / "teste_video" / "videos")
sys.path.insert(0, str(PROJETO))

import contato_visual as cvmod  # noqa: E402

RESULTADOS = {"passou": [], "falhou": []}


def check(nome, cond, detalhe=""):
    (RESULTADOS["passou"] if cond else RESULTADOS["falhou"]).append(nome)
    print(("PASS " if cond else "FAIL ") + nome
          + (f" — {detalhe}" if detalhe else ""))


def landmarks_olho(p, i, cx, cy):
    """Preenche os landmarks de um olho sintetico em p (centro cx, cy)."""
    a, b, iris_idx, cima, baixo = cvmod.OLHOS[i]
    p[a] = [cx - 20, cy, 0]
    p[b] = [cx + 20, cy, 0]
    p[iris_idx] = [cx, cy, 0]
    for k in range(1, 5):
        p[iris_idx + k] = [cx + (8 if k % 2 else -8),
                           cy + (8 if k > 2 else -8), 0]
    p[cima] = [cx, cy - 8, 0]
    p[baixo] = [cx, cy + 8, 0]
    sup, inf = cvmod.PALPEBRAS[i]
    for j, idx in enumerate(sup):
        t = j / 8.0
        p[idx] = [cx - 20 + 40 * t, cy - 8 * np.sin(np.pi * t), 0]
    for j, idx in enumerate(inf):
        t = j / 8.0
        p[idx] = [cx - 20 + 40 * t, cy + 8 * np.sin(np.pi * t), 0]


def teste_previa():
    print("--- tela dividida (compor_previa) ---")
    quadro = np.random.randint(0, 255, (480, 640, 3), dtype=np.uint8)
    saida = np.random.randint(0, 255, (480, 640, 3), dtype=np.uint8)
    check("sem dividir = saida espelhada",
          np.array_equal(cvmod.compor_previa(quadro, saida, False),
                         cv2.flip(saida, 1)))
    div = cvmod.compor_previa(quadro, saida, True)
    fo, fs = cv2.flip(quadro, 1), cv2.flip(saida, 1)
    check("dividida: esquerda = original (abaixo do rotulo)",
          np.array_equal(div[40:, :318], fo[40:, :318]))
    check("dividida: direita = saida (abaixo do rotulo)",
          np.array_equal(div[40:, 322:], fs[40:, 322:]))
    check("dividida: linha branca no meio",
          bool((div[:, 320] == 255).all()))
    check("dividida: rotulo 'real' desenhado",
          bool((div[5:25, 8:60] != fo[5:25, 8:60]).any()))
    check("dividida: rotulo 'efeito' desenhado",
          bool((div[5:25, 328:400] != fs[5:25, 328:400]).any()))
    t0 = time.monotonic()
    for _ in range(100):
        cvmod.compor_previa(quadro, saida, True)
    custo = (time.monotonic() - t0) * 10
    # 2 flips + copia + 2 textos: cabe no orcamento de 33 ms com folga.
    check(f"compor_previa custa {custo:.2f} ms/quadro (< 3 ms)",
          custo < 3.0, f"{custo:.2f} ms")


def teste_fonte():
    print("--- modo arquivo de video (abrir_fonte / ler_fonte) ---")
    v04 = str(VIDEOS / "v04_telefone_tela.mp4")
    cap, fonte = cvmod.abrir_fonte("arquivo", 0, v04, 640, 480)
    check("abrir_fonte arquivo ok", cap is not None and fonte == "arquivo")
    cap2, fonte2 = cvmod.abrir_fonte("arquivo", 0, "/nao/existe.mp4", 640, 480)
    check("abrir_fonte arquivo inexistente -> (None, arquivo)",
          cap2 is None and fonte2 == "arquivo")
    cap3, fonte3 = cvmod.abrir_fonte("arquivo", 0, "", 640, 480)
    check("abrir_fonte arquivo vazio -> (None, arquivo)",
          cap3 is None and fonte3 == "arquivo")
    # Volta ao comeco: ler o video inteiro 2x (v04 tem ~300 quadros).
    n = 0
    while n < 700:
        bom, q = cvmod.ler_fonte(cap, "arquivo")
        if not bom:
            break
        n += 1
    check(f"ler_fonte leu {n} quadros (video tem ~300: voltou ao comeco)",
          n >= 600, f"{n} quadros")
    cap.release()
    # Webcam inexistente nao levanta SystemExit (a troca nao derruba).
    cap4, fonte4 = cvmod.abrir_fonte("webcam", 99, "", 640, 480)
    check("abrir_fonte camera 99 -> (None, webcam), sem SystemExit",
          cap4 is None and fonte4 == "webcam")


def teste_expandir_cor_centro():
    print("--- expandir, cor da iris, centro (landmarks sinteticos) ---")
    cfg = dict(cvmod.carregar_config())
    cfg["calibrado"] = None
    cfg["forca"] = 0.7
    cfg["modo"] = "overlay"
    cfg["temporizar_contato"] = False
    cfg["pupila_respira"] = False
    cfg["deslocamento_iris"] = False
    corr = cvmod.Corretor(cfg, threads=1, semente=1)
    p = np.zeros((478, 3), dtype=np.float32)
    landmarks_olho(p, 0, 300, 400)  # olho 0 no terco de baixo (y=400)
    landmarks_olho(p, 1, 340, 240)  # olho 1 no meio (y=240)
    p[195] = [320, 400, 0]
    p[4] = [320, 250, 0]
    p[168] = [320, 230, 0]
    p[10] = [320, 100, 0]
    p[152] = [320, 300, 0]
    p[234] = [200, 200, 0]
    p[454] = [440, 200, 0]
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    # Iris cinza neutra (128): cada lente tem que mover o matiz para o
    # lado da cor pedida (razao entre canais), sem mudar a textura.
    cv2.circle(quadro, (300, 400), 10, (128, 128, 128), -1)
    cv2.circle(quadro, (340, 240), 10, (128, 128, 128), -1)
    # Mascara com e sem expandir (olho 0, recorte 80x80 em (260, 360)).
    m1 = corr._mascara_olho(p, 0, 80, 80, 260, 360, 20, 10,
                            np.array([40.0, 40.0]), np.array([1.0, 0.0]),
                            np.array([0.0, 1.0]), 8.0, expandir=1.0)
    m2 = corr._mascara_olho(p, 0, 80, 80, 260, 360, 20, 10,
                            np.array([40.0, 40.0]), np.array([1.0, 0.0]),
                            np.array([0.0, 1.0]), 8.0, expandir=1.15)
    check(f"mascara expande 15% (soma {m1.sum():.0f} -> {m2.sum():.0f})",
          m2.sum() > m1.sum() * 1.05, f"{m1.sum():.0f} -> {m2.sum():.0f}")
    saida = quadro.copy()
    corr._desenhar_overlay(saida, quadro, p, cvmod.OLHOS[0], 0, forca=0.7)
    check("expand disparou no olho de baixo (terco baixo + contato)",
          corr.vezes_expandir[0] == 1, f"{corr.vezes_expandir[0]}x")
    check("expand NAO disparou no olho do meio",
          corr.vezes_expandir[1] == 0, f"{corr.vezes_expandir[1]}x")
    # Cor da iris: cada lente move o matiz para o lado da cor pedida
    # (razao entre canais BGR), preservando a luminancia. A iris de
    # teste e cinza neutra, entao a cor real tem razoes ~1,0.
    def cor_no_disco(s, cx, cy, r=4):
        yy, xx = np.mgrid[0:480, 0:640]
        m = (xx - cx) ** 2 + (yy - cy) ** 2 <= r * r
        return s[m].mean(axis=0)
    # Forca 1,0 aqui: com forca 0,7 a mistura com o original dilui o
    # matiz (70% lente + 30% real) e a razao fica abaixo do alvo.
    saida1 = quadro.copy()
    corr._desenhar_overlay(saida1, quadro, p, cvmod.OLHOS[0], 0, forca=1.0)
    base = cor_no_disco(saida1, 300, 400)
    check(f"lente real: disco cinza (BGR {base.round(0)})",
          abs(base[0] / max(base[2], 1) - 1) < 0.15, f"BGR {base.round(0)}")
    for cor, razao, limite in (("marrom", lambda c: c[2] / max(c[0], 1), 1.5),
                               ("verde", lambda c: c[1] / max(c[2], 1), 1.3),
                               ("azul", lambda c: c[0] / max(c[2], 1), 2.0),
                               ("cinza", lambda c: max(c) / max(min(c), 1), 1.1)):
        cfg_c = dict(cfg)
        cfg_c["cor_iris"] = cor
        corr_c = cvmod.Corretor(cfg_c, threads=1, semente=1)
        s_c = quadro.copy()
        corr_c._desenhar_overlay(s_c, quadro, p, cvmod.OLHOS[0], 0, forca=1.0)
        c = cor_no_disco(s_c, 300, 400)
        valor = razao(c)
        if cor == "cinza":
            ok = valor < limite
        else:
            ok = valor > limite
        check(f"lente {cor}: razao {valor:.2f} (limite {limite}) BGR {c.round(0)}",
              bool(ok), f"BGR {c.round(0)}")
    # Centro: nariz a 160 px do centro -> fora; no centro -> dentro.
    cfg3 = dict(cfg)
    cfg3["mensagem_centro"] = True
    corr3 = cvmod.Corretor(cfg3, threads=1, semente=1)
    corr3.corrigir(quadro, p, 1.0)
    check(f"centro: dist {corr3.dist_centro:.0f} px, fora do centro",
          corr3.rosto_fora_centro and "centralize o rosto" in corr3.estado,
          f"dist {corr3.dist_centro:.0f}")
    p[195] = [320, 240, 0]
    corr3.corrigir(quadro, p, 2.0)
    check("centro: nariz no centro -> sem aviso",
          not corr3.rosto_fora_centro
          and "centralize o rosto" not in corr3.estado,
          f"dist {corr3.dist_centro:.0f}")


class JanelaFalsa:
    """Janela de mentira para testar o aplicar_ui sem display."""

    def __init__(self, desejo):
        self._desejo = dict(desejo)
        self._pedidos = {"calibrar": False, "apagar": False, "sair": False,
                         "gravar": False}
        self.status = None

    def ler(self):
        return dict(self._desejo)

    def consumir(self, pedido):
        feito = self._pedidos.get(pedido, False)
        self._pedidos[pedido] = False
        return feito

    def escrever_status(self, *a):
        self.status = a


def teste_aplicar_ui():
    print("--- aplicar_ui (novas chaves) ---")
    cfg = dict(cvmod.carregar_config())
    cfg["calibrado"] = None
    cfg["modo"] = "overlay"
    corr = cvmod.Corretor(cfg, threads=1, semente=1)
    desejo = dict(cfg)
    desejo.update({"ligado": True, "mostrar_previa": True, "modo": "overlay",
                   "perfil": None, "cor_iris": "verde", "tela_dividida": True,
                   "mensagem_centro": True, "expandir_baixo": True,
                   "fonte": "arquivo", "arquivo_video": "/tmp/x.mp4",
                   "camera": 2})
    falsa = JanelaFalsa(desejo)
    ligado, previa, sair, fonte, arquivo, camera = cvmod.aplicar_ui(
        falsa, cfg, corr, 10.0)
    check("aplicar_ui devolve 6 valores (fonte/arquivo/camera)",
          (fonte, arquivo, camera) == ("arquivo", "/tmp/x.mp4", 2),
          f"{fonte} {arquivo} {camera}")
    check("aplicar_ui aplica cor_iris e tela_dividida no cfg",
          cfg["cor_iris"] == "verde" and cfg["tela_dividida"] is True)
    check("aplicar_ui aplica fonte/arquivo/camera no cfg",
          cfg["fonte"] == "arquivo" and cfg["arquivo_video"] == "/tmp/x.mp4"
          and cfg["camera"] == 2)
    check("aplicar_ui nao sai nem desliga",
          ligado is True and sair is False and previa is True)


def teste_janela_real():
    print("--- janela de controle de verdade (X virtual) ---")
    from janela_controle import JanelaControle
    cfg = dict(cvmod.carregar_config())
    cfg["calibrado"] = None
    cfg["modo"] = "overlay"
    janela = JanelaControle(cfg, list(cvmod.PERFIS), cvmod.MODOS)
    janela.start()
    time.sleep(1.5)
    if janela.erro is not None:
        check(f"janela abriu (erro: {janela.erro})", False)
        return
    check("janela abriu sem erro", True)
    janela._var_cor.set("azul")
    time.sleep(0.3)
    check("radio cor da iris -> desejo['cor_iris'] == 'azul'",
          janela.ler()["cor_iris"] == "azul", janela.ler()["cor_iris"])
    janela._var_dividida.set(True)
    time.sleep(0.3)
    check("checkbox tela dividida -> desejo True",
          janela.ler()["tela_dividida"] is True)
    janela._botoes_camera[2].invoke()
    time.sleep(0.3)
    check("botao Camera 2 -> desejo['camera'] == 2",
          janela.ler()["camera"] == 2, str(janela.ler()["camera"]))
    janela._var_fonte.set("arquivo")
    janela._var_arquivo.set("/tmp/video.mp4")
    time.sleep(0.3)
    check("fonte arquivo + caminho chegam no desejo",
          janela.ler()["fonte"] == "arquivo"
          and janela.ler()["arquivo_video"] == "/tmp/video.mp4")
    janela._var_centro.set(False)
    janela._var_expandir.set(False)
    time.sleep(0.3)
    check("checkboxes centro/expandir chegam no desejo",
          janela.ler()["mensagem_centro"] is False
          and janela.ler()["expandir_baixo"] is False)
    janela.pedir("sair")
    time.sleep(0.5)


def teste_modo_video(max_quadros=400):
    print("--- modo video fim a fim (main com --video) ---")
    v04 = str(VIDEOS / "v04_telefone_tela.mp4")
    arq_config = PROJETO / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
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
        if contador["n"] >= max_quadros:
            return ord("q")
        return waitkey_orig(ms)

    cv2.waitKey = waitkey_falso
    sys.argv = ["contato_visual.py", "--video", v04, "--sem-virtual",
                "--pular", "1"]
    try:
        cvmod.main()
    finally:
        cv2.imshow = imshow_orig
        cv2.waitKey = waitkey_orig
        if config_orig is not None:
            arq_config.write_bytes(config_orig)
        elif arq_config.exists():
            arq_config.unlink()
    # v04 tem ~300 quadros: 400 mostrados so com o video voltando ao comeco.
    check(f"modo video: {len(tempos)} quadros mostrados (video tem ~300)",
          len(tempos) >= 380, f"{len(tempos)} quadros")


def main():
    ap = argparse.ArgumentParser(description="Testes da v0.8")
    ap.add_argument("--sem-janela", action="store_true",
                    help="pula os testes que precisam de display")
    ap.add_argument("--saida", default=str(
        AQUI / "resultados_v08_testes.json"))
    args = ap.parse_args()
    # O teste do aplicar_ui salva o config.json (a janela salva quando
    # algo muda) — guardar e restaurar, para nao sujar o programa.
    arq_config = PROJETO / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    try:
        teste_previa()
        teste_fonte()
        teste_expandir_cor_centro()
        teste_aplicar_ui()
        if not args.sem_janela:
            teste_janela_real()
            teste_modo_video()
    finally:
        if config_orig is not None:
            arq_config.write_bytes(config_orig)
        elif arq_config.exists():
            arq_config.unlink()
    saida = {"versao": cvmod.VERSAO,
             "passou": RESULTADOS["passou"],
             "falhou": RESULTADOS["falhou"],
             "total_passou": len(RESULTADOS["passou"]),
             "total_falhou": len(RESULTADOS["falhou"])}
    Path(args.saida).write_text(
        json.dumps(saida, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"\n{len(RESULTADOS['passou'])} passaram, "
          f"{len(RESULTADOS['falhou'])} falharam — {args.saida}")
    return 1 if RESULTADOS["falhou"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
