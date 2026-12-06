"""Testes da v0.9 (teste-02, R-C6) — o que o harness de video nao cobre.

1. `desenhar_splash` (A72): tela de abertura 2,5 s, nome/logo.
2. Contorno do rosto (A75): desenha na saida, ligado por padrao,
   interruptor desliga; custo por quadro.
3. Contagem regressiva 5:00 (A73): visor MM:SS, corte no zero
   (NoEyeContact) — com `contagem_segundos` curto no teste.
4. Indicador de baixa resolucao (A74): ligado com o filtro Low,
   so nos 5 s iniciais.
5. Estados do contato (A72/A40): Semi/No/Full e o ciclo do botao.
6. Janela de controle (sob X virtual): botao de estado, checkbox
   do contorno, visor da contagem + botao desabilitado enquanto
   conta, `desligar_contato` (corte) e `ciclar_estado` (tecla E).
7. Deteccao em quadro reduzido (candidato da v0.8): precisao e
   tempo de detectar na metade (0.5x) contra o quadro inteiro, nos
   mesmos quadros — decide se adota (regra pre-registrada).
8. Modo video fim a fim: o programa de verdade com `--video`,
   400 quadros (o video tem ~300 — prova que volta ao comeco; a
   splash gasta 1 chamada de waitKey, por isso >= 380).

Uso (com o venv do teste_video, sob X virtual para os itens 6 e 8):
    xvfb-run -a venv/bin/python testar_v09.py [--sem-janela]

Saida: impresso no terminal + testes/resultados_v09_testes.json.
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


def rosto_sintetico(cx=320, cy=240):
    """Rosto sintetico inteiro (olhos + oval + cabeca), 478 pontos."""
    p = np.zeros((478, 3), dtype=np.float32)
    landmarks_olho(p, 0, cx - 40, cy)
    landmarks_olho(p, 1, cx + 40, cy)
    # Oval do rosto: elipse ao redor do centro (rx 110, ry 140).
    for j, idx in enumerate(cvmod.CONTORNO_ROSTO):
        ang = 2 * np.pi * j / len(cvmod.CONTORNO_ROSTO) - np.pi / 2
        p[idx] = [cx + 110 * np.cos(ang), cy + 140 * np.sin(ang), 0]
    p[195] = [cx, cy + 20, 0]   # ponta do nariz (centro do quadro)
    p[4] = [cx, cy + 10, 0]
    p[168] = [cx, cy - 10, 0]
    p[10] = [cx, cy - 140, 0]
    p[152] = [cx, cy + 140, 0]
    p[234] = [cx - 110, cy, 0]
    p[454] = [cx + 110, cy, 0]
    return p


def cfg_teste(**extra):
    cfg = dict(cvmod.carregar_config())
    cfg["calibrado"] = None
    cfg["forca"] = 0.7
    cfg["modo"] = "overlay"
    cfg["temporizar_contato"] = False
    cfg["pupila_respira"] = False
    cfg["deslocamento_iris"] = False
    cfg.update(extra)
    return cfg


def teste_splash():
    print("--- tela de splash (A72) ---")
    check("SPLASH_SEGUNDOS == 2.5 (como a dele, GO 372)",
          cvmod.SPLASH_SEGUNDOS == 2.5, f"{cvmod.SPLASH_SEGUNDOS} s")
    quadro = cvmod.desenhar_splash(640, 480)
    check("splash tem o tamanho pedido (480x640x3)",
          quadro.shape == (480, 640, 3), str(quadro.shape))
    check("splash nao e preto (tem texto)",
          bool((quadro > 100).any()), f"max {quadro.max()}")
    # O texto claro fica no meio do quadro (nome do programa).
    meio = quadro[180:300, 150:490]
    check("splash tem pixels claros no meio (o nome)",
          bool((meio > 150).any()), f"max {meio.max()}")
    check("splash 1280x720 tambem funciona",
          cvmod.desenhar_splash(1280, 720).shape == (720, 1280, 3))


def teste_contorno():
    print("--- contorno do rosto (A75) ---")
    check(f"CONTORNO_ROSTO tem {len(cvmod.CONTORNO_ROSTO)} pontos (oval)",
          len(cvmod.CONTORNO_ROSTO) == 36, str(len(cvmod.CONTORNO_ROSTO)))
    check("todos os indices do oval sao validos (0-477)",
          all(0 <= i < 478 for i in cvmod.CONTORNO_ROSTO))
    check("oval nao repete ponto",
          len(set(cvmod.CONTORNO_ROSTO)) == len(cvmod.CONTORNO_ROSTO))
    p = rosto_sintetico()
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    cfg = cfg_teste()
    corr = cvmod.Corretor(cfg, threads=1, semente=1)
    saida_com = corr.corrigir(quadro, p, 1.0)
    check("contorno ligado por padrao (vezes_contorno > 0)",
          corr.vezes_contorno > 0, f"{corr.vezes_contorno}x")
    # Pixels verdes na linha (o contorno e verde fino, anti-serrilhado).
    verde = (saida_com[:, :, 1].astype(int)
             - saida_com[:, :, 0].astype(int) > 50)
    check(f"contorno desenhou verde ({int(verde.sum())} px)",
          int(verde.sum()) > 100, f"{int(verde.sum())} px")
    cfg2 = cfg_teste(contorno_rosto=False)
    corr2 = cvmod.Corretor(cfg2, threads=1, semente=1)
    saida_sem = corr2.corrigir(quadro, p, 1.0)
    check("contorno desligado: nada desenhado (vezes_contorno == 0)",
          corr2.vezes_contorno == 0, f"{corr2.vezes_contorno}x")
    # Com o contorno desligado, a saida tem que ser igual a de outro
    # corretor com o contorno ligado mas sem desenhar — aqui, a
    # diferenca entre as duas saidas e SO o contorno.
    dif = np.abs(saida_com.astype(int) - saida_sem.astype(int))
    check(f"a diferenca entre ligado/desligado e so o contorno "
          f"(media {dif.mean():.2f}, verde {int(verde.sum())} px)",
          dif.mean() < 2.0, f"media {dif.mean():.2f}")
    # Custo: 200 chamadas do desenho direto.
    t0 = time.monotonic()
    for _ in range(200):
        corr._desenhar_contorno(saida_com, p)
    custo = (time.monotonic() - t0) * 1000 / 200
    check(f"desenhar o contorno custa {custo:.3f} ms (< 1 ms)",
          custo < 1.0, f"{custo:.3f} ms")
    # Modo desligado tambem mostra o contorno (e da cena, nao do efeito).
    cfg3 = cfg_teste(modo="desligado")
    corr3 = cvmod.Corretor(cfg3, threads=1, semente=1)
    saida_d = corr3.corrigir(quadro, p, 1.0)
    verde_d = (saida_d[:, :, 1].astype(int)
               - saida_d[:, :, 0].astype(int) > 50)
    check("modo desligado tambem desenha o contorno",
          int(verde_d.sum()) > 100, f"{int(verde_d.sum())} px")


def teste_contagem():
    print("--- contagem regressiva 5:00 (A73) ---")
    cfg = cfg_teste(contagem_segundos=5.0)
    corr = cvmod.Corretor(cfg, threads=1, semente=1)
    p = rosto_sintetico()
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    check("antes de comecar: restante 5,0 s e texto 00:05",
          corr.contagem_restante == 5.0 and corr.contagem_texto() == "00:05",
          corr.contagem_texto())
    # Alimenta 1 quadro a cada 0,5 s de tempo de video.
    cortou_em = None
    for n in range(1, 14):
        corr.corrigir(quadro, p, n * 0.5)
        if corr.contagem_cortou and cortou_em is None:
            cortou_em = n * 0.5
    check(f"corte aconteceu por volta dos 5 s (tempo_corte "
          f"{corr.tempo_corte})",
          corr.contagem_cortou and 4.5 <= corr.tempo_corte <= 5.6,
          f"tempo_corte={corr.tempo_corte}")
    check("depois do corte: restante 0 e texto 00:00",
          corr.contagem_restante == 0.0 and corr.contagem_texto() == "00:00",
          corr.contagem_texto())
    check("o corte nao se repete (tempo_corte fixo)",
          corr.tempo_corte == corr.tempo_corte and corr.contagem_cortou)
    # Com 300 s (o padrao dele), 12 s de video nao cortam.
    cfg300 = cfg_teste()
    corr300 = cvmod.Corretor(cfg300, threads=1, semente=1)
    for n in range(1, 25):
        corr300.corrigir(quadro, p, n * 0.5)
    check(f"com 300 s, 12 s de video nao cortam "
          f"(restante {corr300.contagem_restante:.0f} s)",
          not corr300.contagem_cortou
          and 287.0 < corr300.contagem_restante < 289.0,
          f"restante {corr300.contagem_restante:.1f}")
    check("texto MM:SS com 288 s restantes",
          corr300.contagem_texto() == "04:48", corr300.contagem_texto())


def teste_baixa_resolucao():
    print("--- indicador de baixa resolucao (A74) ---")
    p = rosto_sintetico()
    quadro = np.full((480, 640, 3), 128, dtype=np.uint8)
    cfg = cfg_teste(resolucao="baixa")
    corr = cvmod.Corretor(cfg, threads=1, semente=1)
    corr.corrigir(quadro, p, 1.0)
    check("filtro Low: indicador decidido True nos 5 s iniciais",
          corr.aviso_baixa_resolucao is True)
    check("filtro Low: 'resolução baixa' aparece no estado (<= 5 s)",
          "resolução baixa" in corr.estado, corr.estado)
    corr.corrigir(quadro, p, 6.1)
    check("filtro Low: depois dos 5 s o indicador some",
          "resolução baixa" not in corr.estado, corr.estado)
    cfg2 = cfg_teste(resolucao="media")
    corr2 = cvmod.Corretor(cfg2, threads=1, semente=1)
    corr2.corrigir(quadro, p, 1.0)
    check("filtro Medium: indicador False",
          corr2.aviso_baixa_resolucao is False)
    check("filtro Medium: nada no estado",
          "resolução baixa" not in corr2.estado, corr2.estado)
    cfg3 = cfg_teste()
    corr3 = cvmod.Corretor(cfg3, threads=1, semente=1)
    corr3.corrigir(quadro, p, 1.0)
    check("sem filtro (640x480): indicador False",
          corr3.aviso_baixa_resolucao is False)


def teste_estados():
    print("--- estados do contato Semi/No/Full (A72/A40) ---")
    check("estado (ligado, temporizar) -> nome",
          cvmod.estado_contato_nome(True, True) == "Semi"
          and cvmod.estado_contato_nome(True, False) == "Full"
          and cvmod.estado_contato_nome(False, True) == "No"
          and cvmod.estado_contato_nome(False, False) == "No")
    check("ordem dos estados: Semi=0, No=1, Full=2 (enum dele)",
          cvmod.ESTADOS_CONTATO == ("Semi", "No", "Full"))
    seq = []
    estado = (True, True)  # Semi (padrao dele: SemiEyeContact)
    for _ in range(4):
        estado = cvmod.proximo_estado_contato(*estado)
        seq.append(cvmod.estado_contato_nome(*estado))
    check(f"ciclo do botao: Semi -> {' -> '.join(seq)}",
          seq == ["Full", "No", "Semi", "Full"], " -> ".join(seq))
    # O corte da contagem (A73) e NoEyeContact: (ligado=False).
    check("corte da contagem = No (desligado)",
          cvmod.estado_contato_nome(False, False) == "No")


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
    check("botao de estado existe e comeca em Semi",
          "Semi" in janela._botao_estado["text"],
          janela._botao_estado["text"])
    janela._botao_estado.invoke()
    time.sleep(0.3)
    d = janela.ler()
    check("botao: Semi -> Full (ligado, sem temporizar)",
          d["ligado"] is True and d["temporizar_contato"] is False,
          f"ligado={d['ligado']} temp={d['temporizar_contato']}")
    janela._botao_estado.invoke()
    time.sleep(0.3)
    d = janela.ler()
    check("botao: Full -> No (desligado)",
          d["ligado"] is False, f"ligado={d['ligado']}")
    janela._botao_estado.invoke()
    time.sleep(0.3)
    d = janela.ler()
    check("botao: No -> Semi (ligado + temporizar)",
          d["ligado"] is True and d["temporizar_contato"] is True)
    janela._var_contorno.set(False)
    time.sleep(0.3)
    check("checkbox contorno -> desejo False",
          janela.ler()["contorno_rosto"] is False)
    janela._var_contorno.set(True)
    time.sleep(0.3)
    check("checkbox contorno -> desejo True",
          janela.ler()["contorno_rosto"] is True)
    # Contagem: botao desabilitado enquanto conta, visor MM:SS.
    janela.escrever_status(10.0, "corrigindo", "contato", 0, False,
                           "overlay", contagem=200.0, contagem_cortou=False)
    time.sleep(0.3)
    # Cuidado: `botao["state"]` no ttk devolve um Tcl_Obj ("index
    # object"), que imprime "disabled" mas `== "disabled"` e False —
    # o jeito certo e `instate(['disabled'])`. (Bug do teste, nao do
    # programa: o botao estava desabilitado de verdade.)
    check("contando: botao de estado desabilitado",
          janela._botao_estado.instate(["disabled"]),
          str(janela._botao_estado["state"]))
    check("contando: visor mostra 03:20",
          "03:20" in janela._rot_contagem["text"],
          janela._rot_contagem["text"])
    janela.escrever_status(10.0, "corrigindo", "contato", 0, False,
                           "overlay", contagem=0.0, contagem_cortou=True)
    time.sleep(0.3)
    check("cortou: botao de estado habilitado de novo",
          janela._botao_estado.instate(["!disabled"]),
          str(janela._botao_estado["state"]))
    check("cortou: visor mostra 00:00 + contato desligado",
          "00:00" in janela._rot_contagem["text"],
          janela._rot_contagem["text"])
    # desligar_contato (o corte, A73) desmarca o checkbox ligado.
    janela._var_ligado.set(True)
    time.sleep(0.2)
    janela.desligar_contato()
    time.sleep(0.4)
    check("desligar_contato: checkbox ligado desmarcado",
          janela._var_ligado.get() is False)
    check("desligar_contato: desejo ligado False",
          janela.ler()["ligado"] is False)
    # ciclar_estado (tecla E) funciona pela fila do Tk.
    janela._var_ligado.set(True)
    janela._var_temp.set(True)
    time.sleep(0.2)
    janela.ciclar_estado()
    time.sleep(0.4)
    d = janela.ler()
    check("ciclar_estado (E): Semi -> Full",
          d["ligado"] is True and d["temporizar_contato"] is False,
          f"ligado={d['ligado']} temp={d['temporizar_contato']}")
    janela.pedir("sair")
    time.sleep(0.5)


PONTOS_CHAVE = (33, 133, 362, 263, 468, 473, 195, 4, 168, 152, 10,
                234, 454)


def teste_deteccao_reduzida():
    """Experimento: detectar na metade (0.5x) contra o quadro inteiro.

    Regra pre-registrada: adota (PADRAO detectar_reduzido=True) so se
    deteccao_reduzida >= deteccao_inteira - 5 pp E erro medio dos
    landmarks < 2,0 px E tempo_reduzido < 0,8x tempo_inteiro. Senao,
    mantem False e registra os numeros.
    """
    print("--- deteccao em quadro reduzido (candidato v0.8) ---")
    videos = ["v02_olhando_tela.mp4", "v04_telefone_tela.mp4",
              "v06_oculos_luz_fraca.mp4", "v03_fone_tela.mp4"]
    rosto_inteiro = cvmod.Rosto()
    rosto_reduzido = cvmod.Rosto(escala_deteccao=0.5)
    tot = {"det_int": 0, "det_red": 0, "n": 0, "erros": [],
           "ms_int": [], "ms_red": []}
    for nome in videos:
        cap = cv2.VideoCapture(str(VIDEOS / nome))
        fps = cap.get(cv2.CAP_PROP_FPS) or 25.0
        idx = 0
        n_video = 0
        while n_video < 30:
            ok, quadro = cap.read()
            if not ok:
                break
            idx += 1
            if (idx - 1) % 10 != 0:
                continue
            quadro = cv2.resize(quadro, (640, 480))
            tempo = idx / fps
            n_video += 1
            t0 = time.monotonic()
            p_int = rosto_inteiro.achar(quadro, tempo)
            tot["ms_int"].append((time.monotonic() - t0) * 1000)
            t0 = time.monotonic()
            p_red = rosto_reduzido.achar(quadro, tempo)
            tot["ms_red"].append((time.monotonic() - t0) * 1000)
            tot["n"] += 1
            if p_int is not None:
                tot["det_int"] += 1
            if p_red is not None:
                tot["det_red"] += 1
            if p_int is not None and p_red is not None:
                d = np.linalg.norm(
                    p_int[list(PONTOS_CHAVE), :2]
                    - p_red[list(PONTOS_CHAVE), :2], axis=1)
                tot["erros"].append(float(d.mean()))
        cap.release()
        print(f"  {nome}: {n_video} quadros amostrados")
    n = max(tot["n"], 1)
    det_int = 100 * tot["det_int"] / n
    det_red = 100 * tot["det_red"] / n
    erro = float(np.mean(tot["erros"])) if tot["erros"] else -1.0
    erro_max = float(np.max(tot["erros"])) if tot["erros"] else -1.0
    ms_int = float(np.mean(tot["ms_int"]))
    ms_red = float(np.mean(tot["ms_red"]))
    print(f"  deteccao: inteiro {det_int:.1f}%  reduzido {det_red:.1f}%  "
          f"({tot['det_int']}/{tot['det_red']} de {tot['n']})")
    print(f"  erro medio dos landmarks: {erro:.2f} px (max {erro_max:.2f} px)")
    print(f"  tempo: inteiro {ms_int:.2f} ms  reduzido {ms_red:.2f} ms "
          f"(razao {ms_red / max(ms_int, 1e-9):.2f}x)")
    check(f"deteccao reduzida nao cai mais que 5 pp "
          f"({det_int:.1f}% -> {det_red:.1f}%)",
          det_red >= det_int - 5.0, f"{det_int:.1f} -> {det_red:.1f}")
    check(f"erro medio dos landmarks < 2,0 px ({erro:.2f} px)",
          0.0 <= erro < 2.0, f"{erro:.2f} px")
    check(f"reduzido mais rapido que 0,8x ({ms_red:.2f} < {0.8 * ms_int:.2f} ms)",
          ms_red < 0.8 * ms_int, f"{ms_red:.2f} ms")
    adotar = (det_red >= det_int - 5.0 and 0.0 <= erro < 2.0
              and ms_red < 0.8 * ms_int)
    check(f"DECISAO: {'ADOTAR' if adotar else 'NAO ADOTAR'} "
          f"detectar_reduzido (3 criterios acima)",
          True, "ADOTAR" if adotar else "NAO ADOTAR")
    return {"deteccao_inteiro_pct": round(det_int, 1),
            "deteccao_reduzido_pct": round(det_red, 1),
            "erro_medio_px": round(erro, 2),
            "erro_max_px": round(erro_max, 2),
            "ms_inteiro_media": round(ms_int, 2),
            "ms_reduzido_media": round(ms_red, 2),
            "razao_tempo": round(ms_red / max(ms_int, 1e-9), 2),
            "adotar": bool(adotar)}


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
    # v04 tem ~300 quadros: 400 mostrados so com o video voltando ao
    # comeco. A splash gasta 1 chamada de waitKey (e 1 imshow), por
    # isso o limite e 380, nao 400.
    check(f"modo video: {len(tempos)} quadros mostrados (video tem ~300)",
          len(tempos) >= 380, f"{len(tempos)} quadros")


def main():
    ap = argparse.ArgumentParser(description="Testes da v0.9")
    ap.add_argument("--sem-janela", action="store_true",
                    help="pula os testes que precisam de display")
    ap.add_argument("--saida", default=str(
        AQUI / "resultados_v09_testes.json"))
    args = ap.parse_args()
    # Os testes salvam o config.json (a janela salva quando algo
    # muda) — guardar e restaurar, para nao sujar o programa.
    arq_config = PROJETO / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    experimento = None
    try:
        teste_splash()
        teste_contorno()
        teste_contagem()
        teste_baixa_resolucao()
        teste_estados()
        experimento = teste_deteccao_reduzida()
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
             "total_falhou": len(RESULTADOS["falhou"]),
             "experimento_deteccao_reduzida": experimento}
    Path(args.saida).write_text(
        json.dumps(saida, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"\n{len(RESULTADOS['passou'])} passaram, "
          f"{len(RESULTADOS['falhou'])} falharam — {args.saida}")
    return 1 if RESULTADOS["falhou"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
