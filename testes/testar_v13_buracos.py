#!/usr/bin/env python3
"""Frente V — verificacao END-TO-END do Contato Visual v1.2 (rodada de qualidade v1.3).

Roda o programa DE VERDADE (main() de contato_visual.py) sob Xvfb, com o
.venv pinado, e dirige CADA controle pela janela unica (tk vars, botoes,
teclas sintetizadas) e pelo teclado. So encontra e documenta — NAO corrige
codigo. Cada cenario roda num processo proprio (um `main()` por processo)
e devolve um JSON em indicadores/resultados_v13_<cenario>.json + PNGs em
quadros_v13/ (previa entregue a janela + captura da tela inteira via
PIL.ImageGrab, que funciona sob Xvfb).

Uso (com o .venv pinado):
    xvfb-run -a -s "-screen 0 1280x1024x24" .../.venv/bin/python \
        testar_v13_buracos.py --cenario controles
    ... --cenario sete --video v04_telefone_tela.mp4
    ... --cenario contagem | sem_virtual | backend_obs | sem_webcam \
        | duas_janelas | baixa_res

Cenarios:
  controles   v04, warp: todos os botoes/sliders/teclas, gravacao, troca
              de fonte/camera, calibracao, contagem (visor + botao).
  sete        um video (arg --video) x 3 modos (warp/geometric/overlay)
              com a janela aberta: ms, corrigindo %, estado, protecoes.
  contagem    contagem_segundos=8 no config: o corte acontece? o botao
              desabilita durante a contagem? da para ligar de novo?
  sem_virtual v04 SEM --sem-virtual: o que acontece com a camera virtual
              no Linux (sem v4l2loopback/OBS).
  backend_obs v04, --backend-camera obs, sem --sem-virtual.
  sem_webcam  sem --video e sem webcam: o programa abre? com que erro?
  duas_janelas v04 com --duas-janelas: o modo antigo ainda abre?
  baixa_res   resolucao=baixa no config: aviso_baixa_resolucao?
"""

import argparse
import contextlib
import io
import json
import subprocess
import sys
import threading
import time
from collections import Counter
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
PROJETO = AQUI / "programa"
VIDEOS = (Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing"
          / "projeto-contato-visual" / "teste_video" / "videos")
SAIDA = AQUI / "indicadores"
QUADROS = AQUI / "quadros_v13"
GRAVACOES = Path.home() / "Videos" / "ContatoVisual" / "Gravacoes"
sys.path.insert(0, str(PROJETO))

import contato_visual as cvmod  # noqa: E402
import janela_controle as jmod  # noqa: E402


# ------------------------------------------------------------------ #
# Instrumentacao (somente leitura/observacao; nenhum comportamento muda)
# ------------------------------------------------------------------ #
class Instrumentos:
    def __init__(self):
        self.janela = None
        self.corretor = None
        self.previas_tempos = []   # t_monotonic de cada previa entregue
        self.ultima_previa = None  # so o quadro mais recente (nao guardar todos: OOM)
        self.corrigir_log = []     # um item por chamada de corrigir()
        self.ler_fonte_log = []    # (ok, pos_no_video)
        self.saida = io.StringIO()
        self.erro_main = None
        self.fim_main = threading.Event()

    def instalar(self):
        init_orig = jmod.JanelaControle.__init__

        def init_registrada(self_j, *a, **k):
            self.janela = self_j
            return init_orig(self_j, *a, **k)

        jmod.JanelaControle.__init__ = init_registrada
        sys.modules["janela_controle"] = jmod

        cinit_orig = cvmod.Corretor.__init__

        def cinit_registrado(self_c, *a, **k):
            self.corretor = self_c
            return cinit_orig(self_c, *a, **k)

        cvmod.Corretor.__init__ = cinit_registrado

        corr_orig = cvmod.Corretor.corrigir

        def corr_registrada(self_c, quadro, p, tempo):
            saida = corr_orig(self_c, quadro, p, tempo)
            c = self_c
            self.corrigir_log.append({
                "modo": c.modo,
                "forca_media": float(np.mean(c.forca_atual)),
                "forca_max": float(max(c.forca_atual)),
                "estado": c.estado,
                "estado_contato": getattr(c, "estado_contato", ""),
                "contagem_restante": getattr(c, "contagem_restante", None),
                "contagem_cortou": getattr(c, "contagem_cortou", False),
                "aviso_luz_baixa": getattr(c, "aviso_luz_baixa", None),
                "luz_media": getattr(c, "luz_media", None),
                "vezes_contorno": getattr(c, "vezes_contorno", 0),
                "vezes_plano_b": getattr(c, "vezes_plano_b", 0),
                "vezes_expandir": list(getattr(c, "vezes_expandir", [0, 0])),
                "rosto_fora_centro": getattr(c, "rosto_fora_centro", False),
                "dist_centro": getattr(c, "dist_centro", 0.0),
                "cabeca_reta": getattr(c, "cabeca_reta", True),
                "rolagem": getattr(c, "rolagem", 0.0),
            })
            return saida

        cvmod.Corretor.corrigir = corr_registrada

        ler_orig = cvmod.ler_fonte

        def ler_registrada(cap, fonte):
            ok, quadro = ler_orig(cap, fonte)
            try:
                pos = cap.get(cv2.CAP_PROP_POS_FRAMES)
            except Exception:  # noqa: BLE001
                pos = None
            self.ler_fonte_log.append((bool(ok), pos))
            return ok, quadro

        cvmod.ler_fonte = ler_registrada

        most_orig = jmod.JanelaControle.mostrar_previa_bgr

        def most_registrada(self_j, quadro):
            self.previas_tempos.append(time.monotonic())
            self.ultima_previa = quadro
            return most_orig(self_j, quadro)

        jmod.JanelaControle.mostrar_previa_bgr = most_registrada

    def rodar_main(self, argv):
        """Roda main() numa thread, com stdout capturado. Devolve o codigo."""
        sys.argv = argv
        codigo = {"valor": None}

        def alvo():
            try:
                with contextlib.redirect_stdout(self.saida):
                    cvmod.main()
                codigo["valor"] = 0
            except SystemExit as erro:
                codigo["valor"] = erro.code
                self.erro_main = str(erro)
            except BaseException as erro:  # noqa: BLE001
                codigo["valor"] = f"EXCECAO {type(erro).__name__}: {erro}"
                self.erro_main = repr(erro)
            finally:
                self.fim_main.set()

        t = threading.Thread(target=alvo, name="main-v13", daemon=True)
        t.start()
        return t

    # -- esperas ----------------------------------------------------- #
    def esperar_janela(self, timeout=30):
        t0 = time.monotonic()
        while self.janela is None and time.monotonic() - t0 < timeout:
            time.sleep(0.1)
        return self.janela is not None

    def esperar_quadros(self, n, timeout=90):
        """Espera ate corrigir() ter sido chamado n vezes no total."""
        t0 = time.monotonic()
        while len(self.corrigir_log) < n and time.monotonic() - t0 < timeout:
            time.sleep(0.05)
        return len(self.corrigir_log)

    def esperar_previas(self, n, timeout=90):
        t0 = time.monotonic()
        while len(self.previas_tempos) < n and time.monotonic() - t0 < timeout:
            time.sleep(0.05)
        return len(self.previas_tempos)

    # -- acoes na thread do Tk --------------------------------------- #
    def tk(self, fn, timeout=10):
        """Roda fn() na thread da janela (after(0)) e espera terminar."""
        if self.janela is None or self.janela._raiz is None:
            return {"erro": "sem janela"}
        feito = threading.Event()
        caixa = {}

        def embrulho():
            try:
                caixa["valor"] = fn()
            except BaseException as erro:  # noqa: BLE001
                caixa["erro"] = repr(erro)
            feito.set()

        self.janela._raiz.after(0, embrulho)
        feito.wait(timeout)
        return caixa

    def tecla(self, keysym):
        """Tecla sintetizada na janela (passa por _ao_teclar, como o usuario).

        Sob Xvfb nao ha gerenciador de janelas para dar foco: sem
        focus_force() o <Key> gerado nao dispara o bind (verificado
        em /tmp/test_tecla2.py — teste 1 nada, teste 2 com foco dispara).
        O programa tambem nao chama focus_force() ao abrir: sem clicar
        na janela, a primeira tecla se perde (ele mesmo avisa "clique
        na janela antes").
        """
        def _foco_e_tecla():
            self.janela._raiz.focus_force()
            self.janela._raiz.event_generate("<Key>", keysym=keysym)
        return self.tk(_foco_e_tecla)

    def pedir(self, pedido):
        self.janela.pedir(pedido)

    # -- leituras ----------------------------------------------------- #
    def snap(self):
        """Estado observavel agora: desejo, config, corretor, rotulos."""
        out = {}
        j = self.janela
        if j is not None:
            out["desejo"] = j.ler()
            out["rotulos"] = self.tk(lambda: {
                "ms": j._rot_ms.cget("text"),
                "estado": j._rot_estado.cget("text"),
                "contato": j._rot_contato.cget("text"),
                "contagem": j._rot_contagem.cget("text"),
                "cal": j._rot_cal.cget("text"),
                "camera": j._rot_camera.cget("text"),
                "botao_estado": j._botao_estado.cget("text"),
                "botao_estado_state": j._botao_estado.cget("state"),
                "perfil_var": j._var_perfil.get(),
                "previa_texto": j._rot_previa.cget("text"),
                "spin_contato_state": j._spin_contato.cget("state"),
                "spin_pausa_state": j._spin_pausa.cget("state"),
            }).get("valor", {})
            out["previa_ms"] = j.previa_ms()
        try:
            out["config"] = json.loads(
                (PROJETO / "config.json").read_text(encoding="utf-8"))
        except Exception:  # noqa: BLE001
            out["config"] = None
        c = self.corretor
        if c is not None:
            out["corretor"] = {
                "modo": c.modo, "estado": c.estado,
                "estado_contato": getattr(c, "estado_contato", ""),
                "trocas_contato": getattr(c, "trocas_contato", 0),
                "contagem_restante": getattr(c, "contagem_restante", None),
                "contagem_cortou": getattr(c, "contagem_cortou", False),
                "aviso_luz_baixa": getattr(c, "aviso_luz_baixa", None),
                "luz_media": getattr(c, "luz_media", None),
                "luz_avaliacoes": getattr(c, "luz_avaliacoes", 0),
                "aviso_baixa_resolucao": getattr(c, "aviso_baixa_resolucao", None),
                "vezes_contorno": getattr(c, "vezes_contorno", 0),
                "vezes_plano_b": getattr(c, "vezes_plano_b", 0),
                "vezes_expandir": list(getattr(c, "vezes_expandir", [0, 0])),
                "calibrado": c.cfg.get("calibrado"),
                "usar_redesenho": getattr(c, "usar_redesenho", None),
                "redesenho": getattr(c, "redesenho", "NAO_LIDO"),
                "amostras_calib": c.amostras is not None,
            }
        out["quadros_corrigir"] = len(self.corrigir_log)
        out["previas"] = len(self.previas_tempos)
        return out

    def foto(self, tag):
        """Salva a ultima previa + captura da tela inteira. Devolve caminhos."""
        QUADROS.mkdir(parents=True, exist_ok=True)
        caminhos = {}
        if self.ultima_previa is not None:
            p = QUADROS / f"{tag}_previa.png"
            cv2.imwrite(str(p), self.ultima_previa)
            caminhos["previa"] = str(p)
        try:
            from PIL import ImageGrab
            img = ImageGrab.grab()
            p = QUADROS / f"{tag}_janela.png"
            img.save(str(p))
            caminhos["janela"] = str(p)
        except Exception as erro:  # noqa: BLE001
            caminhos["janela_erro"] = repr(erro)
        return caminhos

    def stdout(self):
        return self.saida.getvalue()

    def encerrar(self, timeout=20):
        """Pede saida pela janela e espera o main terminar."""
        try:
            self.pedir("sair")
        except Exception:  # noqa: BLE001
            pass
        ok = self.fim_main.wait(timeout)
        if not ok:
            try:
                self.tecla("q")
            except Exception:  # noqa: BLE001
                pass
            ok = self.fim_main.wait(10)
        return ok


def estatisticas_segmento(log, inicio, fim):
    """Estatisticas de um trecho do corrigir_log (por modo real)."""
    seg = log[inicio:fim]
    if not seg:
        return {"n": 0}
    por_modo = {}
    for modo in ("warp", "geometric", "overlay", "desligado"):
        m = [e for e in seg if e["modo"] == modo]
        if not m:
            continue
        com_rosto = [e for e in m if e["estado"] != "sem rosto"]
        corr = [e for e in com_rosto if e["forca_media"] > 0.05]
        por_modo[modo] = {
            "n": len(m),
            "com_rosto": len(com_rosto),
            "corrigindo_pct": round(100 * len(corr) / max(len(com_rosto), 1), 1),
            "forca_media": round(float(np.mean([e["forca_media"] for e in m])), 3),
            "forca_max": round(max(e["forca_max"] for e in m), 3),
            "estados": dict(Counter(e["estado"] for e in m).most_common(5)),
            "fora_centro_pct": round(
                100 * sum(1 for e in m if e["rosto_fora_centro"]) / len(m), 1),
            "dist_centro_media": round(
                float(np.mean([e["dist_centro"] for e in m])), 1),
            "vezes_contorno_fim": m[-1]["vezes_contorno"],
            "vezes_plano_b_fim": m[-1]["vezes_plano_b"],
            "vezes_expandir_fim": m[-1]["vezes_expandir"],
            "aviso_luz_baixa": m[-1]["aviso_luz_baixa"],
            "luz_media": m[-1]["luz_media"],
        }
    return {"n": len(seg), "por_modo": por_modo}


def intervalos_previa(inst, inicio, fim):
    ts = list(inst.previas_tempos[inicio:fim])
    if len(ts) < 3:
        return {"n": len(ts)}
    d = sorted((b - a) * 1000 for a, b in zip(ts, ts[1:]))
    d = d[1:] if len(d) > 1 else d  # descarta o 1o (carregamento/splash)
    if not d:
        return {"n": len(ts)}
    return {"n": len(d), "media_ms": round(sum(d) / len(d), 2),
            "p50_ms": round(d[len(d) // 2], 2),
            "p90_ms": round(d[min(len(d) - 1, int(0.9 * len(d)))], 2),
            "max_ms": round(max(d), 2)}


# ------------------------------------------------------------------ #
# Cenario: teclas — todas as teclas de atalho, com foco, + o salto
# do dt quando o contato fica desligado um tempo (a contagem pula)
# ------------------------------------------------------------------ #
def cenario_teclas(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(30)
    j = inst.janela
    obs = []
    obs.append({"passo": "inicio", "snap": inst.snap(),
                "fotos": inst.foto("teclas-inicio")})

    def esperar_mais(n):
        inst.esperar_quadros(len(inst.corrigir_log) + n)

    # Salto do dt: contato off 5 s de parede, depois on.
    cont_antes = inst.corretor.contagem_restante
    inst.tk(lambda: j._var_ligado.set(False))
    time.sleep(5)
    meio = inst.corretor.contagem_restante  # corrigir parado: nao deve andar
    inst.tk(lambda: j._var_ligado.set(True))
    esperar_mais(3)
    cont_depois = inst.corretor.contagem_restante
    obs.append({"passo": "dt-salto-contato-off-5s",
                "detalhe": {"contagem_antes": cont_antes,
                            "contagem_durante_off": meio,
                            "contagem_depois_on": cont_depois,
                            "salto_s": (cont_antes - cont_depois)
                            if cont_antes and cont_depois else None},
                "snap": inst.snap()})
    # Teclas, uma por uma.
    for tecla in ("g", "v", "i", "d", "n", "e", "t", "b", "h", "o", "l", "m",
                  "c", "k", "s", "x", "a", "+", "-"):
        antes = inst.snap()
        antes_saida = inst.stdout()
        inst.tecla(tecla)
        esperar_mais(6)
        depois = inst.snap()
        antes_cfg = antes.get("config") or {}
        depois_cfg = depois.get("config") or {}
        mudancas = {k: (antes_cfg.get(k), depois_cfg.get(k))
                    for k in set(antes_cfg) | set(depois_cfg)
                    if antes_cfg.get(k) != depois_cfg.get(k)}
        obs.append({"passo": f"tecla-{tecla}", "snap": depois,
                    "detalhe": {"mudancas_config": mudancas,
                                "stdout_novo": inst.stdout()[len(antes_saida):]
                                .strip().splitlines(),
                                "desejo_antes": antes.get("desejo"),
                                "desejo_depois": depois.get("desejo"),
                                "corretor_antes": antes.get("corretor"),
                                "corretor_depois": depois.get("corretor")}})
        if tecla == "c":
            time.sleep(3)  # calibracao leva 2,5 s
    # Tecla E durante a contagem (o botao de estado esta desabilitado):
    # o E ainda cicla? (o estado atual depois das teclas acima e o que for)
    obs.append({"passo": "tecla-e-durante-contagem",
                "detalhe": {"botao_estado_state":
                            inst.snap()["rotulos"].get("botao_estado_state")},
                "snap": inst.snap()})
    ok = inst.encerrar()
    return {"cenario": "teclas", "passos": obs, "encerrou": ok,
            "stdout": inst.stdout(), "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenario: tecla_rq — gravar pela tecla R e sair pela tecla Q
# ------------------------------------------------------------------ #
def cenario_tecla_rq(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    antes_arqs = {p.name for p in GRAVACOES.glob("*.mp4")} if GRAVACOES.exists() else set()
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(30)
    obs = []
    antes_saida = inst.stdout()
    inst.tecla("r")
    inst.esperar_quadros(len(inst.corrigir_log) + 10)
    time.sleep(2)
    obs.append({"passo": "tecla-r-ligar",
                "stdout_novo": inst.stdout()[len(antes_saida):].strip().splitlines()})
    antes_saida = inst.stdout()
    inst.tecla("r")
    time.sleep(3)
    obs.append({"passo": "tecla-r-parar",
                "stdout_novo": inst.stdout()[len(antes_saida):].strip().splitlines()})
    novos = []
    if GRAVACOES.exists():
        novos = sorted([p for p in GRAVACOES.glob("*.mp4")
                        if p.name not in antes_arqs],
                       key=lambda p: p.stat().st_mtime)
    # Sair pela tecla Q (nao pelo botao).
    antes_q = time.monotonic()
    inst.tecla("q")
    saiu = inst.fim_main.wait(15)
    obs.append({"passo": "tecla-q-sair", "saiu": saiu,
                "segundos_ate_sair": round(time.monotonic() - antes_q, 2)})
    return {"cenario": "tecla_rq", "passos": obs,
            "arquivos_novos": [p.name for p in novos],
            "encerrou": saiu, "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenario: checkboxes — os interruptores da janela nao testados nos
# outros cenarios (centro, expandir, aviso de luz, protecoes,
# backend da camera virtual)
# ------------------------------------------------------------------ #
def cenario_checkboxes(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(30)
    j = inst.janela
    obs = []

    def esperar_mais(n):
        inst.esperar_quadros(len(inst.corrigir_log) + n)

    def passo(nome, detalhe=None):
        o = {"passo": nome, "snap": inst.snap()}
        if detalhe is not None:
            o["detalhe"] = detalhe
        obs.append(o)
        return o

    passo("inicio")
    # Centro e olhar para baixo.
    inst.tk(lambda: j._var_centro.set(False))
    esperar_mais(8)
    passo("mensagem-centro-off")
    inst.tk(lambda: j._var_centro.set(True))
    esperar_mais(5)
    inst.tk(lambda: j._var_expandir.set(False))
    esperar_mais(8)
    passo("expandir-baixo-off")
    inst.tk(lambda: j._var_expandir.set(True))
    esperar_mais(5)
    # Aviso de pouca luz (brilho_auto) e protecoes, pela janela.
    inst.tk(lambda: j._var_auto.set(False))
    esperar_mais(8)
    passo("aviso-luz-off")
    inst.tk(lambda: j._var_auto.set(True))
    esperar_mais(5)
    inst.tk(lambda: j._var_reflexo.set(False))
    esperar_mais(8)
    passo("proteger-reflexo-off")
    inst.tk(lambda: j._var_reflexo.set(True))
    esperar_mais(5)
    inst.tk(lambda: j._var_ocl.set(False))
    esperar_mais(8)
    passo("oclusao-off")
    inst.tk(lambda: j._var_ocl.set(True))
    esperar_mais(5)
    # Backend da camera virtual pela janela (sem dispositivo aqui:
    # deve falhar com aviso e seguir so com a previa).
    antes_saida = inst.stdout()
    inst.tk(lambda: j._var_backend.set("obs"))
    esperar_mais(10)
    passo("backend-obs-janela", {"stdout_novo": inst.stdout()[len(antes_saida):]
                                 .strip().splitlines()})
    inst.tk(lambda: j._var_backend.set("auto"))
    esperar_mais(5)
    passo("fim", {"fotos": inst.foto("checkboxes-fim")})
    ok = inst.encerrar()
    return {"cenario": "checkboxes", "passos": obs, "encerrou": ok,
            "stdout": inst.stdout(), "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenario: controles (v04) — todos os botoes, sliders e teclas
# ------------------------------------------------------------------ #
def cenario_controles(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    obs = []
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(30)
    j = inst.janela

    def passo(nome, detalhe=None):
        o = {"passo": nome, "snap": inst.snap()}
        if detalhe is not None:
            o["detalhe"] = detalhe
        obs.append(o)
        return o

    def esperar_mais(n):
        inst.esperar_quadros(len(inst.corrigir_log) + n)

    # 1. Inicio: o que a janela mostra ao abrir.
    passo("inicio", {"fotos": inst.foto("01-inicio")})
    # 2. Contato off/on pelo checkbox. (Com o contato off o corrigir()
    # nao e chamado: esperar por quadros travaria 90 s no timeout —
    # espera por tempo de parede aqui.)
    inst.tk(lambda: j._var_ligado.set(False))
    time.sleep(1)
    passo("contato-off")
    inst.tk(lambda: j._var_ligado.set(True))
    esperar_mais(10)
    passo("contato-on")
    # 3. Modos pelo radio.
    for modo in ("geometric", "overlay", "desligado", "warp"):
        inst.tk(lambda m=modo: j._var_modo.set(m))
        esperar_mais(12)
        passo(f"modo-{modo}", {"fotos": inst.foto(f"03-modo-{modo}")})
    # 4. Cor da iris (em overlay, para a lente aparecer).
    inst.tk(lambda: j._var_modo.set("overlay"))
    esperar_mais(10)
    for cor in ("azul", "verde", "cinza", "real", "marrom"):
        inst.tk(lambda c=cor: j._var_cor.set(c))
        esperar_mais(8)
        passo(f"cor-{cor}")
    inst.foto("04-iris-azul-marrom")
    # 5. Sliders de brilho.
    inst.tk(lambda: j._vars_brilho["brilho_iris"].set(1.5))
    inst.tk(lambda: j._vars_brilho["brilho_esclera"].set(0.5))
    inst.tk(lambda: j._vars_brilho["brilho_pupila"].set(1.5))
    esperar_mais(10)
    passo("brilho-alto", {"fotos": inst.foto("05-brilho-alto")})
    inst.tk(lambda: j._vars_brilho["brilho_iris"].set(0.5))
    inst.tk(lambda: j._vars_brilho["brilho_esclera"].set(1.0))
    inst.tk(lambda: j._vars_brilho["brilho_pupila"].set(0.5))
    esperar_mais(10)
    passo("brilho-padrao")
    # 6. Tela dividida: verifica a linha branca no meio da previa.
    inst.tk(lambda: j._var_dividida.set(True))
    esperar_mais(8)
    fotos = inst.foto("06-dividida")
    meio = None
    if inst.ultima_previa is not None:
        q = inst.ultima_previa
        coluna = q[:, q.shape[1] // 2].astype(np.float32)
        meio = {"coluna_meio_branca_pct": round(
            100 * float((coluna.mean(axis=1) > 200).mean()), 1),
            "largura": int(q.shape[1])}
    passo("dividida-on", {"fotos": fotos, "meio": meio})
    inst.tk(lambda: j._var_dividida.set(False))
    esperar_mais(8)
    passo("dividida-off")
    # 7. Contorno off/on: o contador anda?
    antes = inst.corretor.vezes_contorno
    inst.tk(lambda: j._var_contorno.set(False))
    esperar_mais(30)
    durante_off = inst.corretor.vezes_contorno
    inst.tk(lambda: j._var_contorno.set(True))
    esperar_mais(30)
    durante_on = inst.corretor.vezes_contorno
    passo("contorno-off-on", {"fotos": inst.foto("07-contorno"),
                              "vezes_antes": antes,
                              "vezes_off_30q": durante_off,
                              "vezes_on_30q": durante_on})
    # 8. Forca pelo slider + teclas +/-.
    inst.tk(lambda: j._var_forca.set(30.0))
    esperar_mais(8)
    passo("forca-30")
    inst.tecla("plus")
    esperar_mais(5)
    passo("tecla-mais")
    inst.tecla("minus")
    esperar_mais(5)
    passo("tecla-menos")
    # 9. Perfil pelo OptionMenu.
    inst.tk(lambda: j._var_perfil.set("amplo"))
    esperar_mais(8)
    passo("perfil-amplo")
    inst.tk(lambda: j._var_perfil.set("nvidia-20-30"))
    esperar_mais(8)
    passo("perfil-nvidia-20-30")
    # 10. Temporizacao: aleatorio off, tempos fixos, trocas em overlay.
    inst.tk(lambda: j._var_modo.set("overlay"))
    inst.tk(lambda: j._var_aleat.set(False))
    esperar_mais(5)
    inst.tk(lambda: j._var_tempo_contato.set(2.0))
    inst.tk(lambda: j._var_tempo_pausa.set(1.0))
    esperar_mais(5)
    passo("temporizacao-fixa")
    trocas_antes = inst.corretor.trocas_contato
    time.sleep(8)
    passo("temporizacao-8s", {"trocas_antes": trocas_antes,
                              "trocas_depois": inst.corretor.trocas_contato})
    inst.tk(lambda: j._var_aleat.set(True))
    esperar_mais(5)
    passo("temporizacao-aleatoria")
    # 11. Calibracao pelo botao (pedir = o que o botao faz) + apagar.
    inst.pedir("calibrar")
    time.sleep(3.5)
    passo("calibrar", {"fotos": inst.foto("11-calibrado")})
    inst.pedir("apagar")
    esperar_mais(5)
    passo("apagar-calibracao")
    # 12. Gravacao pelo botao: grava ~3 s, para, verifica o arquivo final.
    antes_arqs = {p.name for p in GRAVACOES.glob("*.mp4")} if GRAVACOES.exists() else set()
    inst.pedir("gravar")
    esperar_mais(10)
    passo("gravando")
    time.sleep(3)
    inst.pedir("gravar")
    time.sleep(3)
    novos = []
    if GRAVACOES.exists():
        novos = sorted([p for p in GRAVACOES.glob("*.mp4")
                        if p.name not in antes_arqs],
                       key=lambda p: p.stat().st_mtime)
    info_grav = {"arquivos_novos": [p.name for p in novos]}
    if novos:
        f = novos[-1]
        info_grav["final"] = str(f)
        info_grav["tamanho_bytes"] = f.stat().st_size
        try:
            r = subprocess.run(["ffprobe", "-v", "error", "-show_entries",
                                "stream=codec_type,codec_name,width,height",
                                "-show_entries", "format=duration",
                                "-of", "json", str(f)],
                               capture_output=True, text=True, timeout=30)
            info_grav["ffprobe"] = json.loads(r.stdout) if r.stdout else r.stderr
        except Exception as erro:  # noqa: BLE001
            info_grav["ffprobe_erro"] = repr(erro)
        info_grav["intermediarios_restantes"] = [
            p.name for p in GRAVACOES.glob("*-video.mp4")]
    passo("gravacao-parada", info_grav)
    # 13. Botao Camera 1 (em modo arquivo: o que acontece?).
    inst.tk(lambda: j._botoes_camera[1].invoke())
    esperar_mais(12)
    passo("camera-1")
    # 14. Troca de fonte: arquivo v02, depois webcam (sem webcam aqui).
    v02 = str(VIDEOS / "v02_olhando_tela.mp4")
    inst.tk(lambda: j._var_arquivo.set(v02))
    inst.tk(lambda: j._var_fonte.set("arquivo"))
    esperar_mais(15)
    passo("fonte-v02", {"fotos": inst.foto("14-fonte-v02")})
    inst.tk(lambda: j._var_fonte.set("webcam"))
    esperar_mais(12)
    passo("fonte-webcam-falha")
    inst.tk(lambda: j._var_fonte.set("arquivo"))
    esperar_mais(10)
    passo("fonte-volta-arquivo")
    # 15. Teclas, uma por uma (stdout + cfg antes/depois).
    for tecla in ("g", "v", "i", "d", "n", "e", "t", "b", "h", "o", "l", "m",
                  "c", "k", "s", "x", "a"):
        antes_cfg = dict(inst.snap().get("config") or {})
        antes_saida = inst.stdout()
        inst.tecla(tecla)
        esperar_mais(6)
        depois = inst.snap()
        depois_cfg = depois.get("config") or {}
        mudancas = {k: (antes_cfg.get(k), depois_cfg.get(k))
                    for k in set(antes_cfg) | set(depois_cfg)
                    if antes_cfg.get(k) != depois_cfg.get(k)}
        novo_stdout = inst.stdout()[len(antes_saida):].strip().splitlines()
        obs.append({"passo": f"tecla-{tecla}", "snap": depois,
                    "detalhe": {"mudancas_config": mudancas,
                                "stdout_novo": novo_stdout}})
        if tecla == "c":
            time.sleep(3)  # calibracao leva 2,5 s
    # 16. Previa off/on.
    inst.tk(lambda: j._var_previa.set(False))
    esperar_mais(6)
    passo("previa-off", {"fotos": inst.foto("16-previa-off")})
    inst.tk(lambda: j._var_previa.set(True))
    esperar_mais(6)
    passo("previa-on")
    # 17. Resolucao (vale na proxima abertura, segundo o rotulo).
    inst.tk(lambda: j._var_res.set("Baixa — 2 MP (1920x1080)"))
    esperar_mais(6)
    passo("resolucao-baixa")
    inst.tk(lambda: j._var_res.set("Padrão (640x480)"))
    esperar_mais(5)
    # 18. Estatisticas fim a fim da corrida inteira.
    fim = len(inst.corrigir_log)
    stats = estatisticas_segmento(inst.corrigir_log, 30, fim)
    inte = intervalos_previa(inst, 30, len(inst.previas_tempos))
    passo("fim", {"fotos": inst.foto("18-fim"),
                  "stats_geral": stats, "intervalos_previa": inte})
    ok = inst.encerrar()
    return {"cenario": "controles", "video": "v04", "passos": obs,
            "encerrou": ok, "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenario: sete — um video x 3 modos, com a janela aberta
# ------------------------------------------------------------------ #
def cenario_sete(inst, video_nome):
    video = str(VIDEOS / video_nome)
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(30)
    j = inst.janela
    segmentos = []
    for modo in ("warp", "geometric", "overlay"):
        inst.tk(lambda m=modo: j._var_modo.set(m))
        inicio = len(inst.corrigir_log)
        inicio_prev = len(inst.previas_tempos)
        inst.esperar_quadros(inicio + 120)
        fim = len(inst.corrigir_log)
        # espera o modo assentar (o auto-geometrico pode ter trocado antes)
        stats = estatisticas_segmento(inst.corrigir_log, inicio, fim)
        inte = intervalos_previa(inst, inicio_prev, len(inst.previas_tempos))
        fotos = inst.foto(f"sete-{video_nome[:3]}-{modo}")
        segmentos.append({"modo_pedido": modo, "quadros": fim - inicio,
                          "stats": stats, "intervalos_previa": inte,
                          "fotos": fotos})
    # loop no fim do video: a posicao volta a 0?
    pos = [p for ok, p in inst.ler_fonte_log if ok and p is not None]
    voltas = sum(1 for a, b in zip(pos, pos[1:]) if b is not None and a is not None
                 and b < a - 10)
    ok = inst.encerrar()
    return {"cenario": "sete", "video": video_nome, "segmentos": segmentos,
            "loop_voltas_detectadas": voltas,
            "pos_max": max(pos) if pos else None,
            "encerrou": ok, "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenario: contagem (acelerada: contagem_segundos=8 no config)
# ------------------------------------------------------------------ #
def cenario_contagem(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    (PROJETO / "config.json").write_text(
        json.dumps({"contagem_segundos": 8.0}, indent=2), encoding="utf-8")
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--pular", "1"])
    if not inst.esperar_janela():
        return {"erro": "a janela nao abriu", "stdout": inst.stdout()}
    inst.esperar_quadros(20)
    j = inst.janela
    obs = []
    obs.append({"passo": "inicio", "snap": inst.snap()})
    # espera o corte (ate 30 s de parede)
    t0 = time.monotonic()
    cortou = False
    while time.monotonic() - t0 < 30:
        if inst.corretor and inst.corretor.contagem_cortou:
            cortou = True
            break
        time.sleep(0.2)
    time.sleep(1)
    obs.append({"passo": "apos-corte", "cortou": cortou,
                "snap": inst.snap(), "fotos": inst.foto("contagem-corte")})
    # da para ligar o contato de novo depois do corte?
    inst.tk(lambda: j._var_ligado.set(True))
    inst.esperar_quadros(len(inst.corrigir_log) + 10)
    obs.append({"passo": "religar-apos-corte", "snap": inst.snap()})
    # e a tecla E, durante a contagem (botao desabilitado)? Ja cortou;
    # testa o E agora (botao habilitado de novo).
    inst.tecla("e")
    inst.esperar_quadros(len(inst.corrigir_log) + 6)
    obs.append({"passo": "tecla-e-apos-corte", "snap": inst.snap()})
    ok = inst.encerrar()
    return {"cenario": "contagem", "contagem_segundos_config": 8.0,
            "passos": obs, "encerrou": ok, "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


# ------------------------------------------------------------------ #
# Cenarios curtos: camera virtual, backend, sem webcam, duas janelas,
# baixa resolucao
# ------------------------------------------------------------------ #
def cenario_curto(inst, nome, argv_extra, esperar=40):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    argv = ["contato_visual.py", "--video", video] + argv_extra
    inst.rodar_main(argv)
    abriu = inst.esperar_janela(timeout=25)
    if abriu:
        inst.esperar_quadros(esperar)
    snap = inst.snap() if abriu else {}
    ok = False
    if abriu:
        ok = inst.encerrar()
    return {"cenario": nome, "argv": argv, "janela_abriu": abriu,
            "snap": snap, "encerrou": ok, "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


def cenario_sem_webcam(inst):
    inst.rodar_main(["contato_visual.py", "--sem-virtual"])
    inst.fim_main.wait(30)
    time.sleep(1)
    return {"cenario": "sem_webcam", "janela_abriu": inst.janela is not None,
            "encerrou": inst.fim_main.is_set(), "stdout": inst.stdout(),
            "erro_main": inst.erro_main}


def cenario_duas_janelas(inst):
    video = str(VIDEOS / "v04_telefone_tela.mp4")
    # cv2.waitKey remendado: conta as chamadas e devolve Q depois de N.
    chamadas = {"n": 0}
    wait_orig = cv2.waitKey

    def wait_remendado(ms):
        chamadas["n"] += 1
        if len(inst.corrigir_log) >= 60:
            return ord("q")
        return wait_orig(ms)

    cv2.waitKey = wait_remendado
    inst.rodar_main(["contato_visual.py", "--video", video, "--sem-virtual",
                     "--duas-janelas", "--pular", "1"])
    inst.fim_main.wait(60)
    try:
        visivel = cv2.getWindowProperty("Contato Visual 1.2",
                                        cv2.WND_PROP_VISIBLE)
    except Exception as erro:  # noqa: BLE001
        visivel = repr(erro)
    return {"cenario": "duas_janelas", "encerrou": inst.fim_main.is_set(),
            "waitKey_chamadas": chamadas["n"],
            "quadros_corrigir": len(inst.corrigir_log),
            "janela_opencv_visivel_antes_de_sair": visivel,
            "stdout": inst.stdout(), "erro_main": inst.erro_main}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cenario", required=True,
                    choices=["controles", "sete", "contagem", "sem_virtual",
                             "backend_obs", "sem_webcam", "duas_janelas",
                             "baixa_res", "teclas", "tecla_rq", "checkboxes"])
    ap.add_argument("--video", default="v04_telefone_tela.mp4")
    args = ap.parse_args()

    # Config limpo no inicio de cada cenario (salvo o que o cenario pedir).
    try:
        (PROJETO / "config.json").unlink()
    except FileNotFoundError:
        pass
    SAIDA.mkdir(parents=True, exist_ok=True)
    QUADROS.mkdir(parents=True, exist_ok=True)

    inst = Instrumentos()
    inst.instalar()
    if args.cenario == "controles":
        res = cenario_controles(inst)
    elif args.cenario == "teclas":
        res = cenario_teclas(inst)
    elif args.cenario == "tecla_rq":
        res = cenario_tecla_rq(inst)
    elif args.cenario == "checkboxes":
        res = cenario_checkboxes(inst)
    elif args.cenario == "sete":
        res = cenario_sete(inst, args.video)
    elif args.cenario == "contagem":
        res = cenario_contagem(inst)
    elif args.cenario == "sem_virtual":
        res = cenario_curto(inst, "sem_virtual", [])
    elif args.cenario == "backend_obs":
        res = cenario_curto(inst, "backend_obs", ["--backend-camera", "obs"])
    elif args.cenario == "sem_webcam":
        res = cenario_sem_webcam(inst)
    elif args.cenario == "duas_janelas":
        res = cenario_duas_janelas(inst)
    elif args.cenario == "baixa_res":
        (PROJETO / "config.json").write_text(
            json.dumps({"resolucao": "baixa"}, indent=2), encoding="utf-8")
        res = cenario_curto(inst, "baixa_res", [])
    res["quando"] = time.strftime("%Y-%m-%d %H:%M:%S")
    nome = f"resultados_v13_{args.cenario}"
    if args.cenario == "sete":
        nome += "_" + args.video[:3]
    caminho = SAIDA / (nome + ".json")
    caminho.write_text(json.dumps(res, indent=2, ensure_ascii=False,
                                default=str),
                       encoding="utf-8")
    print(f"[{args.cenario}] salvo em {caminho}")
    print(f"[{args.cenario}] encerrou={res.get('encerrou')} "
          f"erro_main={res.get('erro_main')}")
    print(f"[{args.cenario}] stdout (ultimas 15 linhas):")
    for linha in inst.stdout().strip().splitlines()[-15:]:
        print("   |", linha)


if __name__ == "__main__":
    main()
