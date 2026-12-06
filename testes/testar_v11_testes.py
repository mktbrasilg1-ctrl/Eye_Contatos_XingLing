#!/usr/bin/env python3
"""Testes da v1.1 (teste-02, R-C8) — o que o harness de video nao cobre.

1. Padroes v1.1: camera_virtual_backend "auto", camera_virtual_nome
   None, overlay_olhar_fator 1.5, overlay_desloc_teto 0.35.
2. Backend da camera virtual: pedido inexistente ou de Windows no
   Linux devolve None (nao levanta) e o programa segue so com a previa.
3. Olhar maior (E-V11-1): o fator multiplica o vetor do olhar e o
   teto trava o deslocamento total (0.35/0.70 larguras de olho).
4. Janela: as chaves novas chegam ao desejo (backend auto por padrao).
5. Recorte de perfil (E-V11-2): _recorte_com_margem e _mapear_recorte
   (funcoes puras do testar_v11.py).
6. Janela unica (adendo do Silvio, 2026-12-05 ~06:12): video dentro
   da janela (Label com PhotoImage), secoes na ordem dele, teclas
   pela janela (ler_tecla), Entry nao vira atalho, pulo adaptativo
   da previa. Precisa de tela (rodar sob xvfb-run); sem tela, os
   testes desta secao sao pulados.

Uso (com o .venv pinado):
    .../projeto-contato-visual/.venv/bin/python testar_v11_testes.py

Saida: impresso no terminal + testes/resultados_v11_testes.json.
"""
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
sys.path.insert(0, str(RAIZ / "programa"))
sys.path.insert(0, str(AQUI))
import contato_visual as cvmod  # noqa: E402
import testar_v11 as exp11  # noqa: E402
from janela_controle import (  # noqa: E402
    CHAVES_SIMPLES, JanelaControle, _bgr_para_foto)

RESULTADOS = []


def registrar(nome, passou, detalhe=""):
    RESULTADOS.append({"teste": nome, "passou": bool(passou), "detalhe": detalhe})
    print(f"  [{'OK' if passou else 'FALHOU'}] {nome} {detalhe}")


def _rosto_sintetico(desloc_iris_x=0.0):
    """Landmarks sinteticos de um rosto de frente (640x480), igual ao
    do testar_v10_testes.py. `desloc_iris_x` move a iris do olho
    esquerdo para a esquerda (olhar para o lado) — para medir o
    vetor do olhar no overlay."""
    p = np.zeros((478, 3), dtype=np.float32)
    p[:, 0] = 320.0
    p[:, 1] = 240.0
    for idx in cvmod.CONTORNO_ROSTO:
        p[idx] = (320 + 60 * np.cos(idx), 240 + 80 * np.sin(idx), 0)
    for cima, baixo in cvmod.PALPEBRAS:
        for j, idx in enumerate(cima):
            p[idx] = (300 + j * 3.75, 232 + 2 * np.sin(j), 0)
        for j, idx in enumerate(baixo):
            p[idx] = (300 + j * 3.75, 248 - 2 * np.sin(j), 0)
    p[33] = (300, 240, 0); p[133] = (330, 240, 0)
    p[468] = (315 + desloc_iris_x, 240, 0)
    p[159] = (315, 232, 0); p[145] = (315, 248, 0)
    p[468 + 1] = (313 + desloc_iris_x, 238, 0)
    p[468 + 3] = (317 + desloc_iris_x, 238, 0)
    p[468 + 2] = (313 + desloc_iris_x, 242, 0)
    p[468 + 4] = (317 + desloc_iris_x, 242, 0)
    p[362] = (340, 240, 0); p[263] = (310, 240, 0)
    p[473] = (325, 240, 0)
    p[386] = (325, 232, 0); p[374] = (325, 248, 0)
    p[473 + 1] = (323, 238, 0); p[473 + 3] = (327, 238, 0)
    p[473 + 2] = (323, 242, 0); p[473 + 4] = (327, 242, 0)
    p[195] = (320, 280, 0); p[152] = (320, 380, 0); p[10] = (320, 120, 0)
    p[168] = (320, 200, 0); p[4] = (320, 260, 0)
    p[234] = (220, 240, 0); p[454] = (420, 240, 0)
    return p


def _corretor(cfg_extra=None):
    cfg = dict(cvmod.PADRAO)
    cfg["calibrado"] = None
    cfg["forca"] = 1.0
    cfg["modo"] = "overlay"
    cfg["oclusao"] = False
    if cfg_extra:
        cfg.update(cfg_extra)
    return cvmod.Corretor(cfg, threads=1, semente=1234)


def _rodar(corr, quadro, p, n=15):
    """Simula n quadros a 30 fps (a forca sobe em rampa de 150 ms e o
    fade do overlay sobe 0,2 a cada 0,1 s — com 1 quadro so o overlay
    nao aparece)."""
    saida = None
    for k in range(n):
        saida = corr.corrigir(quadro, p, k / 30.0)
    return saida


def teste_padroes():
    print("--- 1. padroes v1.1 ---")
    registrar("backend padrao auto",
              cvmod.PADRAO["camera_virtual_backend"] == "auto",
              f"={cvmod.PADRAO['camera_virtual_backend']!r}")
    registrar("nome da camera virtual padrao None",
              cvmod.PADRAO["camera_virtual_nome"] is None)
    registrar("olhar_fator padrao 1.5 (E-V11-1, adotado)",
              cvmod.PADRAO["overlay_olhar_fator"] == 1.5,
              f"={cvmod.PADRAO['overlay_olhar_fator']}")
    registrar("desloc_teto padrao 0.35",
              cvmod.PADRAO["overlay_desloc_teto"] == 0.35,
              f"={cvmod.PADRAO['overlay_desloc_teto']}")
    # v1.2: a versao andou para 1.2; o teste acompanha a versao
    # corrente (o comportamento da v1.1 continua coberto abaixo).
    registrar("versao 1.2", cvmod.VERSAO == "1.2", f"={cvmod.VERSAO}")


def teste_backend():
    print("--- 2. backend da camera virtual (Linux: falha limpa) ---")
    for backend in ("inexistente", "unitycapture", "obs", "auto"):
        try:
            v = cvmod.abrir_virtual(640, 480, backend)
            registrar(f"backend {backend!r} devolve None (sem travar)",
                      v is None, f"-> {v}")
        except Exception as erro:  # noqa: BLE001
            registrar(f"backend {backend!r} devolve None (sem travar)",
                      False, f"levantou {erro}")


def teste_olhar_maior():
    print("--- 3. olhar maior (fator x teto) ---")
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    # Iris 5 px a esquerda do meio do olho (olho de 30 px): o vetor
    # do olhar tem ~5 px; com forca 1.0, fator 1.0 -> ~5 px e
    # fator 2.0 -> ~10 px (abaixo do teto 0,35 x 30 = 10,5 px).
    p = _rosto_sintetico(desloc_iris_x=-5.0)
    c1 = _corretor({"overlay_olhar_fator": 1.0, "overlay_desloc_teto": 0.35})
    _rodar(c1, quadro, p)
    d1 = float(np.linalg.norm(c1.desloc_ultimo[0])) if c1.desloc_ultimo[0] is not None else -1
    c2 = _corretor({"overlay_olhar_fator": 2.0, "overlay_desloc_teto": 0.35})
    _rodar(c2, quadro, p)
    d2 = float(np.linalg.norm(c2.desloc_ultimo[0])) if c2.desloc_ultimo[0] is not None else -1
    registrar("fator 1.0: desloc ~5 px",
              4.0 < d1 < 6.0, f"desloc={d1:.2f}")
    registrar("fator 2.0: desloc ~10 px (2x)",
              9.0 < d2 < 11.0, f"desloc={d2:.2f}")
    registrar("fator 2.0 e o dobro do 1.0",
              abs(d2 / max(d1, 1e-6) - 2.0) < 0.15,
              f"razao={d2 / max(d1, 1e-6):.2f}")
    # Iris 15 px a esquerda: vetor de ~15 px; teto 0,35 trava em 10,5
    # px e teto 0,70 deixa ir ate 21 px.
    p2 = _rosto_sintetico(desloc_iris_x=-15.0)
    c3 = _corretor({"overlay_olhar_fator": 1.0, "overlay_desloc_teto": 0.35})
    _rodar(c3, quadro, p2)
    d3 = float(np.linalg.norm(c3.desloc_ultimo[0])) if c3.desloc_ultimo[0] is not None else -1
    c4 = _corretor({"overlay_olhar_fator": 1.0, "overlay_desloc_teto": 0.70})
    _rodar(c4, quadro, p2)
    d4 = float(np.linalg.norm(c4.desloc_ultimo[0])) if c4.desloc_ultimo[0] is not None else -1
    registrar("teto 0.35: desloc travado em 10,5 px",
              10.0 < d3 < 11.0, f"desloc={d3:.2f}")
    registrar("teto 0.70: desloc ~15 px (sem travar)",
              14.0 < d4 < 16.0, f"desloc={d4:.2f}")


def teste_janela():
    print("--- 4. janela (chaves novas) ---")
    registrar("CHAVES_SIMPLES tem camera_virtual_backend",
              "camera_virtual_backend" in CHAVES_SIMPLES)
    registrar("CHAVES_SIMPLES tem camera_virtual_nome",
              "camera_virtual_nome" in CHAVES_SIMPLES)
    janela = JanelaControle(dict(cvmod.PADRAO), list(cvmod.PERFIS),
                            cvmod.MODOS)
    desejo = janela.ler()
    registrar("desejo traz backend auto por padrao",
              desejo.get("camera_virtual_backend") == "auto",
              f"={desejo.get('camera_virtual_backend')!r}")
    registrar("desejo traz nome None por padrao",
              desejo.get("camera_virtual_nome") is None)


def teste_recorte_perfil():
    print("--- 5. recorte de perfil (helpers do E-V11-2) ---")
    quadro = np.zeros((480, 640, 3), dtype=np.uint8)
    rec = exp11._recorte_com_margem(quadro, (100, 100, 50, 60), 1.5)
    registrar("recorte 1.5x e quadrado (90x90)",
              rec is not None and rec[0].shape[:2] == (90, 90),
              f"shape={None if rec is None else rec[0].shape[:2]}")
    registrar("recorte 1.5x comeca em (80, 85)",
              rec is not None and (rec[1], rec[2]) == (80, 85),
              f"origem={None if rec is None else (rec[1], rec[2])}")
    # Recorte na borda: prende dentro do quadro.
    rec2 = exp11._recorte_com_margem(quadro, (0, 0, 50, 50), 2.0)
    registrar("recorte na borda nao sai do quadro",
              rec2 is not None and rec2[1] == 0 and rec2[2] == 0)
    # Recorte pequeno demais: None.
    rec3 = exp11._recorte_com_margem(quadro, (100, 100, 10, 10), 1.0)
    registrar("recorte < 40 px devolve None", rec3 is None)
    # Mapear de volta: ponto (10, 20, z=5) no recorte (x0=100, y0=50,
    # largura 200) -> (110, 70, z=16) no quadro inteiro (z x 640/200).
    p_rec = np.array([[10.0, 20.0, 5.0]], dtype=np.float32)
    p = exp11._mapear_recorte(p_rec, 100, 50, 200)
    registrar("mapear recorte soma a origem e reescala o z",
              (abs(p[0, 0] - 110.0) < 1e-6 and abs(p[0, 1] - 70.0) < 1e-6
               and abs(p[0, 2] - 16.0) < 1e-6),
              f"p={p[0].tolist()}")


def teste_janela_unica():
    """6. janela unica (adendo do Silvio): video dentro da janela."""
    print("--- 6. janela unica (video + painel, ordem dele) ---")
    janela = JanelaControle(dict(cvmod.PADRAO), list(cvmod.PERFIS),
                            cvmod.MODOS, titulo="Contato Visual 1.1")
    janela.start()
    time.sleep(1.0)
    if janela.erro is not None or janela._raiz is None:
        registrar("janela unica abre (sem tela: pulado)",
                  True, f"erro={janela.erro!r}")
        return
    try:
        registrar("titulo da janela unica",
                  janela._raiz.title() == "Contato Visual 1.1",
                  f"={janela._raiz.title()!r}")

        def secoes(widget):
            out = []
            for w in widget.winfo_children():
                if type(w).__name__ == "Labelframe":
                    out.append(w.cget("text"))
                out += secoes(w)
            return out

        esperado = ["Fonte de vídeo", "Cor da íris (lentes)",
                    "Brilho dos olhos (overlay)", "Resolução",
                    "Tela dividida", "Contorno do rosto", "Contato",
                    "Temporização do contato", "Calibração", "Proteções",
                    "Câmera", "Câmera virtual",
                    "Centro e olhar para baixo", "Prévia e saída", "Estado"]
        obtido = secoes(janela._painel_interno)
        registrar("secoes do painel na ordem dele",
                  obtido == esperado, f"={obtido}")
        # Previa: entrega um quadro e o Label ganha imagem.
        quadro = np.zeros((480, 640, 3), dtype=np.uint8)
        quadro[:] = (30, 120, 200)
        janela.mostrar_previa_bgr(quadro)
        time.sleep(0.3)
        registrar("previa vira imagem no Label",
                  bool(janela._rot_previa.cget("image")))
        tempos = janela.previa_ms()
        registrar("conversao da previa medida (< 50 ms)",
                  bool(tempos) and max(tempos) < 50.0,
                  f"ms={[round(t, 2) for t in tempos]}")
        # _bgr_para_foto direto (precisa da raiz aberta).
        foto, metodo = _bgr_para_foto(quadro)
        registrar("conversao direta usa pillow (esta no .venv)",
                  metodo == "pillow", f"metodo={metodo}")
        # Teclas: o handler enfileira; ler_tecla consome; vazio = 0xFF.
        class Ev:
            widget = janela._raiz
            keysym = "g"
            char = "g"

        janela._ao_teclar(Ev())
        registrar("tecla 'g' chega na fila do loop",
                  janela.ler_tecla() == ord("g"))
        registrar("fila vazia devolve 0xFF",
                  janela.ler_tecla() == 0xFF)
        # Entry focado: a tecla e texto, nao atalho.
        entry = None

        def achar_entry(w):
            nonlocal entry
            for c in w.winfo_children():
                if type(c).__name__ == "Entry":
                    entry = c
                    return
                achar_entry(c)

        achar_entry(janela._painel_interno)
        registrar("painel tem Entry (nome da camera virtual)",
                  entry is not None)

        class EvEntry:
            widget = entry
            keysym = "q"
            char = "q"

        if entry is not None:
            janela._ao_teclar(EvEntry())
            registrar("tecla com Entry focado nao vira atalho",
                      janela.ler_tecla() == 0xFF)
        # Pulo adaptativo: com _previa_pular > 0, _atualizar_previa
        # nao converte (roda na thread da janela, via after).
        estado = {}
        janela.mostrar_previa_bgr(quadro)

        def _pular_na_janela():
            with janela._trava:
                janela._previa_pular = 1
                n_antes = len(janela._previa_ms)
            janela._atualizar_previa()
            with janela._trava:
                estado["n_depois"] = len(janela._previa_ms)
                estado["n_antes"] = n_antes
                estado["pular"] = janela._previa_pular

        janela._raiz.after(0, _pular_na_janela)
        time.sleep(0.3)
        registrar("pulo adaptativo: sem conversao quando pular > 0",
                  estado.get("n_depois") == estado.get("n_antes")
                  and estado.get("pular") == 0,
                  f"n {estado.get('n_antes')}->{estado.get('n_depois')}")
    finally:
        try:
            janela._raiz.after(0, janela._raiz.destroy)
        except Exception:  # noqa: BLE001 - janela ja fechada
            pass
        time.sleep(0.3)


def main():
    teste_padroes()
    teste_backend()
    teste_olhar_maior()
    teste_janela()
    teste_recorte_perfil()
    teste_janela_unica()
    ok = sum(1 for r in RESULTADOS if r["passou"])
    print(f"\n{ok}/{len(RESULTADOS)} passando")
    (AQUI / "resultados_v11_testes.json").write_text(
        json.dumps({"versao": cvmod.VERSAO, "testes": RESULTADOS},
                   indent=2, ensure_ascii=False), encoding="utf-8")
    return 0 if ok == len(RESULTADOS) else 1


if __name__ == "__main__":
    raise SystemExit(main())
