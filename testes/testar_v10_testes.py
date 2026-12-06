#!/usr/bin/env python3
"""Testes da v1.0 (teste-02, R-C7) — o que o harness de video nao cobre.

1. Padroes iguais aos dele (A68): brilho_iris 0,5 / esclera 1,0 /
   pupila 0,5; lente padrao "marrom" (LENS_NUMBER 1).
2. Luz igual a dele (A38): formula simples (r+g+b)/3; reavalia 1x/s
   nos 5 s; aviso some depois dos 5 s.
3. Regra straightFace (A41): |rolagem| < 10 graus -> dx/dy = 0.
4. Delineador e sombra (A12): desenham (diff no olho sobe) e
   desligam por config.
5. Atalhos iguais aos dele (A44/A52): X tela dividida, A brilho,
   S janela, Esc fecha (o codigo mapeia os 4).
6. Filtro "Alta" 3,7 MP (A46): RESOLUCOES["alta"] = 2560x1440
   (3,69 MP) e o rotulo da janela diz 3,7 MP.
7. Gravacao 1920x990 (A61): GravadorSessao com tamanho_saida
   (1920, 990) produz video 1920x990 (o harness tambem testa).
8. Janela: `mostrar()` nao quebra sem janela aberta; `ciclar_estado`
   e `desligar_contato` continuam valendo sem janela.

Uso (com o .venv pinado):
    .../projeto-contato-visual/.venv/bin/python testar_v10_testes.py

Saida: impresso no terminal + testes/resultados_v10_testes.json.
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
import contato_visual as cvmod  # noqa: E402
from janela_controle import JanelaControle  # noqa: E402

RESULTADOS = []


def registrar(nome, passou, detalhe=""):
    RESULTADOS.append({"teste": nome, "passou": bool(passou), "detalhe": detalhe})
    print(f"  [{'OK' if passou else 'FALHOU'}] {nome} {detalhe}")


def _rosto_sintetico():
    """Landmarks sinteticos de um rosto de frente (640x480).

    Ordem importa: os arcos (contorno e palpebras) vem primeiro, os
    landmarks que o programa le diretamente (cantos dos olhos, iris,
    nariz, testa, queixo, laterais) vem depois — senao os arcos
    sobrescrevem os valores que definem a abertura, a rolagem e os
    angulos da cabeca.
    """
    p = np.zeros((478, 3), dtype=np.float32)
    p[:, 0] = 320.0
    p[:, 1] = 240.0
    # Contorno do rosto (36 pontos do oval, aproximado).
    for idx in cvmod.CONTORNO_ROSTO:
        p[idx] = (320 + 60 * np.cos(idx), 240 + 80 * np.sin(idx), 0)
    # Palpebras (9 pontos por olho, A47).
    for cima, baixo in cvmod.PALPEBRAS:
        for j, idx in enumerate(cima):
            p[idx] = (300 + j * 3.75, 232 + 2 * np.sin(j), 0)
        for j, idx in enumerate(baixo):
            p[idx] = (300 + j * 3.75, 248 - 2 * np.sin(j), 0)
    # Olho esquerdo: cantos 33/133, iris 468, cima 159, baixo 145.
    p[33] = (300, 240, 0); p[133] = (330, 240, 0)
    p[468] = (315, 240, 0)
    p[159] = (315, 232, 0); p[145] = (315, 248, 0)
    p[468 + 1] = (313, 238, 0); p[468 + 3] = (317, 238, 0)
    p[468 + 2] = (313, 242, 0); p[468 + 4] = (317, 242, 0)
    # Olho direito: cantos 362/263, iris 473, cima 386, baixo 374.
    p[362] = (340, 240, 0); p[263] = (310, 240, 0)
    p[473] = (325, 240, 0)
    p[386] = (325, 232, 0); p[374] = (325, 248, 0)
    p[473 + 1] = (323, 238, 0); p[473 + 3] = (327, 238, 0)
    p[473 + 2] = (323, 242, 0); p[473 + 4] = (327, 242, 0)
    # Nariz/ponta (195), queixo (152), testa (10), glabela (168), ponta (4).
    p[195] = (320, 280, 0); p[152] = (320, 380, 0); p[10] = (320, 120, 0)
    p[168] = (320, 200, 0); p[4] = (320, 260, 0)
    p[234] = (220, 240, 0); p[454] = (420, 240, 0)
    return p


def _corretor(cfg_extra=None):
    cfg = dict(cvmod.PADRAO)
    cfg["calibrado"] = None
    cfg["forca"] = 0.7
    cfg["modo"] = "overlay"
    # A guarda de oclusao fica desligada nos testes unitarios: o quadro
    # sintetico (cinza uniforme) dispara o sinal de pele e a iris
    # sintetica e pequena — o overlay nunca desenharia. A guarda e
    # testada pelo harness de video, nao aqui.
    cfg["oclusao"] = False
    if cfg_extra:
        cfg.update(cfg_extra)
    return cvmod.Corretor(cfg, threads=1, semente=1234)


def _rodar(corr, quadro, p, n=15):
    """Simula n quadros a 30 fps (t = k/30). Precisa de varios quadros
    porque o fade do overlay comeca em 0 e sobe 0,2 a cada 0,1 s, e a
    forca sobe em rampa de 150 ms — com um so quadro o overlay nao
    aparece e os contadores ficam em 0."""
    saida = None
    for k in range(n):
        saida = corr.corrigir(quadro, p, k / 30.0)
    return saida


def teste_padroes():
    print("--- 1. padroes iguais aos dele (A68) ---")
    registrar("brilho_iris padrao 0,5", cvmod.PADRAO["brilho_iris"] == 0.5,
              f"={cvmod.PADRAO['brilho_iris']}")
    registrar("brilho_pupila padrao 0,5", cvmod.PADRAO["brilho_pupila"] == 0.5,
              f"={cvmod.PADRAO['brilho_pupila']}")
    registrar("brilho_esclera padrao 1,0", cvmod.PADRAO["brilho_esclera"] == 1.0,
              f"={cvmod.PADRAO['brilho_esclera']}")
    registrar("lente padrao marrom", cvmod.PADRAO["cor_iris"] == "marrom",
              f"={cvmod.PADRAO['cor_iris']}")
    registrar("lente marrom = 1", cvmod.LENTES["marrom"] == 1)


def teste_luz():
    print("--- 2. luz igual a dele (A38) ---")
    # Quadro cinza 0,4 (abaixo de 0,5) e 0,6 (acima): a formula simples
    # e a ponderada dao o mesmo valor num cinza puro — o teste usa um
    # quadro colorido onde elas diferem e confere a simples.
    quadro = np.zeros((480, 640, 3), dtype=np.uint8)
    quadro[:, :, 0] = 255  # so azul (BGR): simples 1/3, ponderada 0,114
    quadro[:, :, 1] = 0
    quadro[:, :, 2] = 0
    corr = _corretor()
    p = _rosto_sintetico()
    corr.corrigir(quadro, p, 0.0)
    registrar("formula simples (azul puro -> 0,333)",
              corr.luz_media is not None and abs(corr.luz_media - 1 / 3) < 0.01,
              f"luz_media={corr.luz_media}")
    registrar("aviso liga com luz 0,333 < 0,5", corr.aviso_luz_baixa is True)
    # Reavalia 1x/s: avaliacoes em t=0, 1, 2, 3 (4 ate 3 s).
    for t in (0.5, 1.0, 1.5, 2.0, 2.5, 3.0):
        corr.corrigir(quadro, p, t)
    registrar("reavalia 1x/s (4 avaliacoes ate 3 s)",
              corr.luz_avaliacoes == 4,
              f"avaliacoes={corr.luz_avaliacoes}")
    # Depois dos 5 s, nao reavalia mais e o estado nao mostra o aviso.
    for t in (5.5, 6.0, 7.0):
        corr.corrigir(quadro, p, t)
    registrar("para de avaliar depois dos 5 s",
              corr.luz_avaliacoes == 4,
              f"avaliacoes={corr.luz_avaliacoes}")
    registrar("estado sem 'pouca luz' depois dos 5 s",
              "pouca luz" not in corr.estado,
              f"estado={corr.estado!r}")
    # Quadro claro: aviso desligado.
    claro = np.full((480, 640, 3), 200, dtype=np.uint8)
    corr2 = _corretor()
    corr2.corrigir(claro, p, 0.0)
    registrar("quadro claro nao avisa", corr2.aviso_luz_baixa is False,
              f"luz_media={corr2.luz_media}")


def teste_straight_face():
    print("--- 3. regra straightFace (A41) ---")
    # Rosto reto (rolagem 0): a compensacao zera (dx=dy=0).
    corr = _corretor()
    p = _rosto_sintetico()
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    _rodar(corr, quadro, p)
    registrar("cabeca reta: rolagem ~0", abs(corr.rolagem) < 1.0,
              f"rolagem={corr.rolagem:.2f}")
    registrar("cabeca reta: compensacao zerada (vezes_cabeca_reta>0)",
              corr.vezes_cabeca_reta > 0,
              f"vezes={corr.vezes_cabeca_reta}")
    registrar("cabeca reta: desloc y ~0",
              abs(corr.soma_desloc_y) < 1e-6,
              f"soma_dy={corr.soma_desloc_y:.3f}")
    # Rosto inclinado (rolagem 15 graus): a compensacao age.
    p2 = _rosto_sintetico()
    # Gira os pontos do nariz para inclinar a cabeca 15 graus.
    ang = np.radians(15)
    for idx in (4, 168):
        x, y = p2[idx, 0] - 320, p2[idx, 1] - 240
        p2[idx, 0] = 320 + x * np.cos(ang) - y * np.sin(ang)
        p2[idx, 1] = 240 + x * np.sin(ang) + y * np.cos(ang)
    corr2 = _corretor()
    _rodar(corr2, quadro, p2)
    registrar("cabeca inclinada: rolagem ~15",
              10.0 < abs(corr2.rolagem) < 20.0,
              f"rolagem={corr2.rolagem:.2f}")
    registrar("cabeca inclinada: compensacao age (desloc x > 0)",
              corr2.soma_desloc_x > 0,
              f"soma_dx={corr2.soma_desloc_x:.2f}")
    # Com a regra desligada, a cabeca reta tambem compensa.
    corr3 = _corretor({"regra_cabeca_reta": False})
    _rodar(corr3, quadro, p)
    registrar("regra desligada: cabeca reta compensa (dy != 0)",
              abs(corr3.soma_desloc_y) > 0,
              f"soma_dy={corr3.soma_desloc_y:.3f}")


def teste_delineador_sombra():
    print("--- 4. delineador e sombra (A12) ---")
    p = _rosto_sintetico()
    quadro = np.full((480, 640, 3), 150, dtype=np.uint8)
    # Desenha um olho simples: esclera clara + iris escura.
    cv2.circle(quadro, (315, 240), 12, (90, 90, 90), -1)
    cv2.circle(quadro, (325, 240), 12, (90, 90, 90), -1)
    base = _corretor({"delineador": False, "sombra": False})
    saida_base = _rodar(base, quadro, p)
    com = _corretor({"delineador": True, "sombra": True})
    saida_com = _rodar(com, quadro, p)

    def diff_olho(saida):
        d = []
        for olho in cvmod.OLHOS:
            x0 = int(min(p[olho[0], 0], p[olho[1], 0])) - 6
            x1 = int(max(p[olho[0], 0], p[olho[1], 0])) + 6
            y0 = int(p[olho[3], 1]) - 6
            y1 = int(p[olho[4], 1]) + 6
            a = quadro[y0:y1, x0:x1].astype(np.float32)
            b = saida[y0:y1, x0:x1].astype(np.float32)
            d.append(float(np.abs(a - b).mean()))
        return float(np.mean(d))

    d_base = diff_olho(saida_base)
    d_com = diff_olho(saida_com)
    registrar("delineador+sombra mudam o olho (diff sobe)",
              d_com > d_base, f"base={d_base:.2f} com={d_com:.2f}")
    registrar("delineador sozinho muda o olho",
              diff_olho(_rodar(_corretor({"delineador": True,
                                          "sombra": False}), quadro, p))
              > d_base)
    registrar("sombra sozinha muda o olho",
              diff_olho(_rodar(_corretor({"delineador": False,
                                          "sombra": True}), quadro, p))
              > d_base)


def teste_atalhos():
    print("--- 5. atalhos iguais aos dele (A44/A52) ---")
    fonte = Path(cvmod.__file__).read_text(encoding="utf-8")
    registrar("X = tela dividida",
              'tecla in (ord("d"), ord("x"))' in fonte)
    registrar("A = brilho auto",
              'tecla in (ord("b"), ord("a"))' in fonte)
    registrar("S = janela de configuracoes",
              'tecla == ord("s")' in fonte
              and "janela_controle.mostrar()" in fonte)
    registrar("Esc fecha (27 no break)",
              "tecla in (ord(\"q\"), 27)" in fonte)
    registrar("K = apagar calibracao (X mudou de funcao)",
              'tecla == ord("k")' in fonte)
    registrar("JanelaControle.mostrar existe",
              hasattr(JanelaControle, "mostrar"))


def teste_alta():
    print("--- 6. filtro Alta 3,7 MP (A46) ---")
    larg, alt = cvmod.RESOLUCOES["alta"]
    mp = larg * alt / 1e6
    registrar("alta = 2560x1440", (larg, alt) == (2560, 1440),
              f"={larg}x{alt}")
    registrar("alta = 3,69 MP (nao 4)", abs(mp - 3.69) < 0.01,
              f"={mp:.2f} MP")
    fonte_j = (Path(cvmod.__file__).parent / "janela_controle.py"
               ).read_text(encoding="utf-8")
    registrar("rotulo da janela diz 3,7 MP",
              "Alta — 3,7 MP (2560x1440)" in fonte_j)
    registrar("rotulo 4 MP nao existe mais",
              "4 MP (2560x1440)" not in fonte_j)


def teste_gravacao_1920():
    print("--- 7. gravacao 1920x990 (A61) ---")
    import tempfile
    tmp = Path(tempfile.mkdtemp(prefix="grav1920_"))
    grav = cvmod.GravadorSessao(pasta=tmp, tamanho_saida=(1920, 990))
    ok = grav.iniciar(640, 480, 30)
    registrar("gravador 1920 inicia", ok)
    if ok:
        quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
        for _ in range(30):
            grav.gravar(quadro)
        final = grav.parar()
        registrar("final existe", final is not None and final.exists(),
                  f"final={final}")
        if final is not None and final.exists():
            cap = cv2.VideoCapture(str(final))
            w = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
            h = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
            cap.release()
            registrar("video final 1920x990", (w, h) == (1920, 990),
                      f"={w}x{h}")
            registrar("ms_gravar medio < 33 ms (orcamento do quadro)",
                      grav.ms_media() < 33.0, f"={grav.ms_media():.2f} ms")


def teste_janela_sem_tela():
    print("--- 8. janela sem tela (mostrar/ciclar/desligar) ---")
    janela = JanelaControle(dict(cvmod.PADRAO), list(cvmod.PERFIS),
                            ("warp", "geometric", "overlay", "desligado"))
    try:
        janela.mostrar()
        janela.ciclar_estado()
        janela.desligar_contato()
        registrar("mostrar/ciclar/desligar sem janela nao quebra", True)
    except Exception as erro:  # noqa: BLE001 - o teste registra
        registrar("mostrar/ciclar/desligar sem janela nao quebra", False,
                  str(erro))


def main():
    t0 = time.monotonic()
    teste_padroes()
    teste_luz()
    teste_straight_face()
    teste_delineador_sombra()
    teste_atalhos()
    teste_alta()
    teste_gravacao_1920()
    teste_janela_sem_tela()
    n_ok = sum(1 for r in RESULTADOS if r["passou"])
    print(f"\n{n_ok}/{len(RESULTADOS)} passando "
          f"({time.monotonic() - t0:.1f} s)")
    (AQUI / "resultados_v10_testes.json").write_text(
        json.dumps({"versao": cvmod.VERSAO, "testes": RESULTADOS,
                    "passando": n_ok, "total": len(RESULTADOS)},
                   indent=2, ensure_ascii=False), encoding="utf-8")
    return 0 if n_ok == len(RESULTADOS) else 1


if __name__ == "__main__":
    raise SystemExit(main())
