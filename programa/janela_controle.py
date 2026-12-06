"""Janela UNICA do teste-02 (Contato Visual) — v1.1.

Uma janela so, como a dele (ver ``../docs/LAYOUT_AICONTACT.md``):
o video ao vivo a esquerda, o painel Settings a direita, na ordem do
uso — fonte, cor da iris, brilho por camada, resolucao, tela dividida,
contorno do rosto, contato, temporizacao, calibracao, protecoes, camera,
camera virtual, centro, previa/saida, estado. So a organizacao foi
aproveitada; nenhum texto, imagem ou ativo dele foi copiado, e os
rotulos sao nossos, em portugues.

Antes (v0.6-v1.0) eram DUAS janelas separadas — a previa OpenCV e o
painel tkinter cinza. O Silvio viu o print e mandou igualar: agora a
previa vive DENTRO desta janela (um Label com PhotoImage, atualizado
pela thread da janela a ~30 fps) e a janela OpenCV nao existe mais
(modo padrao). O modo antigo continua atras de ``--duas-janelas``.

Como funciona: a janela roda numa thread propria (daemon). O loop de
video (thread principal) entrega cada quadro com ``mostrar_previa_bgr``
(so guarda a referencia, custo de microssegundos) e le as teclas com
``ler_tecla`` (a fila que os atalhos do teclado alimentam — sem
``cv2.waitKey``, que nao existe mais sem a janela OpenCV). A thread da
janela converte o quadro (Pillow, que ja vem no .venv; sem ele, cai
para PPM via ``tk.PhotoImage``) e atualiza o Label. A meta de
< 33 ms/quadro nao muda: a conversao roda na thread da janela, fora
do caminho critico do loop.

Uso (em contato_visual.py, dentro de main()):
    janela = JanelaControle(cfg, list(PERFIS), MODOS)
    janela.start()                      # abre a janela (ou falha e segue)
    ...
    # a cada quadro, depois de medir os ms:
    ligado, mostrar_previa, sair = aplicar_ui(janela, cfg, corretor, ms_medio)
    janela.mostrar_previa_bgr(previa)   # a previa vai para o Label
    tecla = janela.ler_tecla()          # 0xFF = nenhuma tecla

Se o Tkinter nao conseguir abrir (sem tela, por exemplo), a thread
guarda o erro em ``janela.erro`` e o programa segue so com o
teclado. Fechar esta janela (X) encerra o programa, igual a Q.
"""

import threading
import time
import tkinter as tk
from tkinter import filedialog, ttk

import cv2

try:
    from PIL import Image, ImageTk
    _TEM_PILLOW = True
except ImportError:  # sem Pillow: cai para PPM (so stdlib + cv2)
    Image = ImageTk = None
    _TEM_PILLOW = False

# Chaves do config.json que a janela pode pedir para mudar.
CHAVES_SIMPLES = (
    "forca", "brilho_iris", "brilho_pupila", "brilho_esclera",
    "brilho_auto", "temporizar_contato", "temporizar_aleatorio",
    "tempo_contato", "tempo_pausa", "proteger_reflexo", "oclusao",
    "resolucao",
    # v0.8 (A67): cor da iris, tela dividida, mensagem de centro,
    # expandir ao olhar para baixo, fonte de video e camera.
    "cor_iris", "tela_dividida", "mensagem_centro", "expandir_baixo",
    "fonte", "arquivo_video", "camera",
    # v0.9 (A75): contorno do rosto (interruptor, ligado por padrao).
    "contorno_rosto",
    # v1.1: backend e nome da camera virtual (UnityCapture propria).
    "camera_virtual_backend", "camera_virtual_nome",
)

RESOLUCOES = (
    ("Padrão (640x480)", ""),
    ("Baixa — 2 MP (1920x1080)", "baixa"),
    ("Média — 3 MP (2048x1536)", "media"),
    ("Alta — 3,7 MP (2560x1440)", "alta"),
)

MODOS_ROTULO = (
    ("Warp (modelo)", "warp"),
    ("Geométrico (leve)", "geometric"),
    ("Overlay (olhos AR)", "overlay"),
    ("Desligado", "desligado"),
)

# A previa e no maximo 640 de largura (o loop ja reduz); o Label do
# video fica fixo nesse tamanho, como a janela dele.
PREVIA_LARGURA = 640
PREVIA_ALTURA = 480
# Intervalo da atualizacao da previa na tela (ms). 33 ms = ~30 fps.
# v1.2: o valor de verdade vem do config (previa_intervalo_ms) — a
# instancia le o cfg no __init__; esta constante e so o padrao.
# O teste da janela unica pode subir (ex.: 66 ms = ~15 fps) para medir
# o efeito no p90 fim a fim.
PREVIA_INTERVALO_MS = 33
# Forcar o caminho PPM (sem Pillow) na conversao da previa — o teste
# da janela unica usa para comparar com o caminho Pillow.
_FORCAR_PPM = False


def _bgr_para_foto(quadro):
    """Converte um quadro BGR (numpy) em PhotoImage do tkinter.

    Pillow (ImageTk) se existir; sem ele, PPM via ``tk.PhotoImage``
    (o PPM sai do ``cv2.imencode``, sem dependencia nova). Devolve
    (foto, metodo) — metodo "pillow" ou "ppm", para o teste medir.
    """
    rgb = cv2.cvtColor(quadro, cv2.COLOR_BGR2RGB)
    if _TEM_PILLOW and not _FORCAR_PPM:
        return ImageTk.PhotoImage(Image.fromarray(rgb)), "pillow"
    ok, buf = cv2.imencode(".ppm", rgb)
    if not ok:
        raise RuntimeError("nao consegui codificar a previa em PPM")
    return tk.PhotoImage(data=buf.tobytes()), "ppm"


class JanelaControle(threading.Thread):
    """A janela unica do programa (video + painel). So stdlib + Pillow.

    Roda numa thread propria; o loop de video entrega os quadros e
    le as teclas por metodos com trava (ver o docstring do modulo).
    """

    def __init__(self, cfg, perfis, modos, titulo="Contato Visual"):
        super().__init__(daemon=True, name="janela-controle")
        self._trava = threading.Lock()
        # O que o usuario pediu (escrito pela janela, lido pelo video).
        self._desejo = {
            "ligado": True,
            "modo": cfg.get("modo", "warp"),
            "perfil": None,  # nome do perfil; None = nao mexer
            "mostrar_previa": True,
            "resolucao": cfg.get("resolucao", ""),
            # v0.8 (A67): fonte de video e camera (botoes, como os dele).
            "fonte": cfg.get("fonte", "webcam"),
            "arquivo_video": cfg.get("arquivo_video", ""),
            "camera": int(cfg.get("camera", 0) or 0),
        }
        for chave in CHAVES_SIMPLES:
            self._desejo[chave] = cfg.get(chave)
        self._desejo["forca"] = float(cfg.get("forca", 0.7))
        # Estado do video (escrito pelo loop, lido pela janela).
        self._status = {
            "ms": None, "estado": "", "contato": "",
            "trocas": 0, "calibrado": bool(cfg.get("calibrado")),
            "modo": cfg.get("modo", "warp"),
            # v0.9 (A73): contagem regressiva — segundos restantes
            # (None = ainda sem medir) e se o corte ja aconteceu.
            "contagem": None, "contagem_cortou": False,
        }
        # Pedidos de uma vez so (o loop consome e zera).
        self._pedidos = {"calibrar": False, "apagar": False, "sair": False,
                         "gravar": False}
        self._perfis = list(perfis)
        self._modos = list(modos)
        self._cfg_perfil = cfg
        self.erro = None
        self._raiz = None
        self._titulo = titulo
        # v1.1 (janela unica) — a previa que o loop entrega (so a
        # referencia, sem copiar pixels) e as teclas que o usuario
        # digitou na janela (o loop consome, como o waitKey fazia).
        self._previa_bgr = None
        self._previa_nova = False
        self._teclas = []
        self.fechada = False
        # v1.1 — se uma conversao demorar (> 8 ms), a thread da janela
        # esta sem CPU/GIL: pula as proximas atualizacoes para nao
        # pesar no loop de video (a previa congela um instante e volta
        # sozinha). Medido na v1.1: sem isso o p90 fim a fim vai a
        # 46-48 ms nesta VM de 1,5 CPU; com o pulo, ver
        # resultados_janela_unica*.json.
        self._previa_pular = 0
        # Medicao da conversao da previa (ms por atualizacao; o teste
        # da janela unica le e zera).
        self._previa_ms = []
        self._foto_previa = None
        # v1.2 (R-C9) — intervalo da previa configuravel (contingencia
        # do p90 da janela unica; 33 ms = ~30 fps, padrao da v1.1).
        self._previa_intervalo_ms = int(
            cfg.get("previa_intervalo_ms", PREVIA_INTERVALO_MS)
            or PREVIA_INTERVALO_MS)

    # -- API usada pelo loop de video (thread-safe) -------------------
    def ler(self):
        """Copia do que o usuario pediu (dicionario)."""
        with self._trava:
            return dict(self._desejo)

    def consumir(self, pedido):
        """True se o pedido foi feito desde a ultima leitura (e zera)."""
        with self._trava:
            feito = self._pedidos.get(pedido, False)
            self._pedidos[pedido] = False
            return feito

    def escrever_status(self, ms, estado, contato, trocas, calibrado, modo,
                         contagem=None, contagem_cortou=False):
        """Atualiza o que a janela mostra (chamado a cada quadro)."""
        with self._trava:
            self._status.update({
                "ms": ms, "estado": estado, "contato": contato,
                "trocas": trocas, "calibrado": calibrado, "modo": modo,
                "contagem": contagem, "contagem_cortou": contagem_cortou,
            })

    def pedir(self, pedido):
        with self._trava:
            self._pedidos[pedido] = True

    def mostrar_previa_bgr(self, quadro):
        """Entrega um quadro BGR para o Label do video (v1.1).

        So guarda a referencia e marca como novo — nao copia pixels,
        nao converte nada aqui: a conversao acontece na thread da
        janela, fora do caminho critico do loop de video.
        """
        with self._trava:
            self._previa_bgr = quadro
            self._previa_nova = True

    def ler_tecla(self):
        """Uma tecla digitada na janela, ou 0xFF se nao houve nenhuma.

        Substitui o ``cv2.waitKey(1)`` do modo antigo: o loop chama
        uma vez por quadro e trata o codigo igual ao de antes (ord
        da letra, 27 = Esc). Nunca bloqueia.
        """
        with self._trava:
            if self._teclas:
                return self._teclas.pop(0)
            return 0xFF

    def previa_ms(self):
        """Tempos de conversao da previa (ms) desde a ultima leitura."""
        with self._trava:
            tempos = list(self._previa_ms)
            self._previa_ms = []
            return tempos

    # -- Acoes pedidas pelo loop de video (v0.9, A72/A40/A73) ---------
    # O loop roda noutra thread: os pedidos vao pela fila de eventos
    # do Tk (`after(0, ...)`), para o checkbox e o botao mudarem na
    # thread da janela — sem isso o rotulo e o desejo dessincronizam.
    def ciclar_estado(self):
        """Troca o estado do contato (Semi -> Full -> No), como o botao."""
        if self._raiz is None:
            return
        try:
            self._raiz.after(0, self._ciclar_estado_contato)
        except Exception:  # noqa: BLE001 - janela fechada
            pass

    def desligar_contato(self):
        """Desliga o contato (o corte da contagem 5:00, A73)."""
        if self._raiz is None:
            return
        try:
            self._raiz.after(0, lambda: self._var_ligado.set(False))
        except Exception:  # noqa: BLE001 - janela fechada
            pass

    def mostrar(self):
        """Traz a janela para frente (atalho S, v1.0 A44/A52).

        O dele usa `s` para o painel de configuracoes; aqui a janela
        JA e o programa inteiro — o `s` so a traz para frente. Vai
        pela fila de eventos do Tk (`after(0, ...)`), como os outros
        pedidos: a janela roda noutra thread.
        """
        if self._raiz is None:
            return
        try:
            self._raiz.after(0, self._trazer_para_frente)
        except Exception:  # noqa: BLE001 - janela fechada
            pass

    def _trazer_para_frente(self):
        try:
            self._raiz.lift()
            self._raiz.focus_force()
        except Exception:  # noqa: BLE001 - janela fechada
            pass

    # -- Internos da janela (so rodam na thread da janela) ------------
    def _set(self, chave, valor):
        with self._trava:
            self._desejo[chave] = valor

    def run(self):
        try:
            raiz = tk.Tk()
        except Exception as erro:  # sem tela, por exemplo
            self.erro = erro
            return
        self._raiz = raiz
        raiz.title(self._titulo)
        raiz.resizable(False, False)
        raiz.protocol("WM_DELETE_WINDOW", self._ao_fechar)
        # v1.1 — os atalhos do teclado agora chegam pela janela (nao
        # ha mais janela OpenCV com waitKey). Teclas de texto dentro
        # de Entry/Spinbox nao viram atalho (ver _ao_teclar).
        raiz.bind("<Key>", self._ao_teclar)
        self._construir(raiz)
        self._raiz.after(200, self._atualizar_rotulos)
        self._raiz.after(self._previa_intervalo_ms, self._atualizar_previa)
        try:
            raiz.mainloop()
        except Exception as erro:  # noqa: BLE001 - registrar e seguir
            self.erro = erro

    def _ao_fechar(self):
        self.fechada = True
        self.pedir("sair")
        try:
            self._raiz.destroy()
        except Exception:  # noqa: BLE001 - janela ja fechada
            pass

    def _ao_teclar(self, evento):
        """Tecla digitada na janela -> fila do loop (v1.1).

        So letras e Esc viram atalho (o mesmo conjunto do waitKey de
        antes). Dentro de Entry/Spinbox a tecla e texto, nao atalho:
        sem isso, digitar o nome da camera virtual ligaria e
        desligaria coisas. No maximo 8 na fila (o loop consome uma
        por quadro; o resto e tecla velha).
        """
        widget = getattr(evento, "widget", None)
        if widget is not None:
            nome = type(widget).__name__
            if nome in ("Entry", "Spinbox"):
                return
        if getattr(evento, "keysym", "") == "Escape":
            codigo = 27
        else:
            caractere = getattr(evento, "char", "")
            if not caractere:
                # Tecla sintetizada (teste) ou sem char: o keysym de
                # uma letra so vale como ela (ex.: keysym "g" -> "g").
                keysym = getattr(evento, "keysym", "")
                if len(keysym) == 1:
                    caractere = keysym
            if not caractere:
                return
            codigo = ord(caractere.lower())
        with self._trava:
            self._teclas.append(codigo)
            del self._teclas[:max(0, len(self._teclas) - 8)]

    def _atualizar_previa(self):
        """Pinta o quadro mais novo no Label do video (v1.1).

        Roda na thread da janela a cada ~33 ms (30 fps de tela — o
        loop de video nao espera por ela). Se nao ha quadro novo,
        nao faz nada. Se a previa esta desligada no painel, mostra
        o aviso em vez da imagem. O tempo de conversao fica em
        ``_previa_ms`` para o teste medir.
        """
        if self._raiz is None:
            return
        with self._trava:
            quadro = self._previa_bgr
            novo = self._previa_nova
            self._previa_nova = False
            desejo = dict(self._desejo)
            pular = self._previa_pular
            if pular > 0:
                self._previa_pular = pular - 1
        try:
            if not desejo.get("mostrar_previa", True):
                if self._rot_previa.cget("image"):
                    self._rot_previa.config(image="", text="prévia desligada")
                    self._foto_previa = None
            elif pular > 0:
                pass  # conversao lenta antes: pula esta, sem pesar no loop
            elif novo and quadro is not None:
                t0 = time.monotonic()
                foto, _metodo = _bgr_para_foto(quadro)
                ms = (time.monotonic() - t0) * 1000
                with self._trava:
                    self._previa_ms.append(ms)
                    if ms > 8.0:
                        self._previa_pular = 2
                self._foto_previa = foto  # segura a referencia (senao some)
                self._rot_previa.config(image=foto, text="")
        except Exception:  # noqa: BLE001 - janela fechando
            pass
        try:
            self._raiz.after(self._previa_intervalo_ms, self._atualizar_previa)
        except Exception:  # noqa: BLE001 - janela fechada
            pass

    def _construir(self, raiz):
        """Monta a janela unica: video a esquerda, painel a direita.

        A ordem das secoes e a dele (LAYOUT_AICONTACT.md §1.2):
        fonte, cor da iris, brilho por camada (+ aviso de pouca luz),
        resolucao, tela dividida, contorno do rosto — e depois o nosso:
        contato, temporizacao, calibracao, protecoes, camera, camera
        virtual, centro, previa/saida, estado. O painel rola (o video
        fica fixo): sao mais secoes que cabem na altura da tela.
        """
        principal = ttk.Frame(raiz)
        principal.pack(fill="both", expand=True)

        # --- Video, a esquerda --------------------------------------
        video = ttk.Frame(principal, width=PREVIA_LARGURA,
                          height=PREVIA_ALTURA)
        video.pack(side="left", fill="both", padx=8, pady=8)
        video.pack_propagate(False)
        self._rot_previa = ttk.Label(
            video, text="Contato Visual\ncarregando o detector...",
            anchor="center", justify="center")
        self._rot_previa.pack(fill="both", expand=True)

        # --- Painel Settings, a direita (com rolagem) ----------------
        painel = ttk.Frame(principal)
        painel.pack(side="right", fill="y", padx=(0, 8), pady=8)
        tela = tk.Canvas(painel, width=360, highlightthickness=0)
        barra = ttk.Scrollbar(painel, orient="vertical",
                              command=tela.yview)
        tela.configure(yscrollcommand=barra.set)
        tela.pack(side="left", fill="y", expand=True)
        barra.pack(side="right", fill="y")
        interno = ttk.Frame(tela)
        # A largura do painel interno ACOMPANHA a do canvas: sem isso
        # um rotulo comprido (ex.: a nota da camera virtual) alargava
        # o painel para ~770 px e os controles sumiam para a direita,
        # fora da area visivel do canvas.
        id_janela = tela.create_window((0, 0), window=interno, anchor="nw")
        tela.bind("<Configure>", lambda e: tela.itemconfig(
            id_janela, width=tela.winfo_width()))
        self._painel_interno = interno  # para o teste verificar a ordem

        def _rolar(evento):
            if getattr(evento, "num", 0) == 4:
                tela.yview_scroll(-1, "units")
            elif getattr(evento, "num", 0) == 5:
                tela.yview_scroll(1, "units")
            elif getattr(evento, "delta", 0):
                tela.yview_scroll(int(-evento.delta / 120), "units")

        tela.bind("<Button-4>", _rolar)
        tela.bind("<Button-5>", _rolar)
        tela.bind("<MouseWheel>", _rolar)

        def _ajustar_rolagem(_evento=None):
            tela.configure(scrollregion=tela.bbox("all"))

        interno.bind("<Configure>", _ajustar_rolagem)

        self._secao_fonte(interno)
        self._secao_cor(interno)
        self._secao_brilho(interno)
        self._secao_resolucao(interno)
        self._secao_dividida(interno)
        self._secao_contorno(interno)
        self._secao_contato(interno)
        self._secao_temporizacao(interno)
        self._secao_calibracao(interno)
        self._secao_protecoes(interno)
        self._secao_camera(interno)
        self._secao_camera_virtual(interno)
        self._secao_centro(interno)
        self._secao_previa(interno)
        self._secao_estado(interno)

    # -- Secoes do painel (na ordem dele, depois o nosso) --------------
    def _secao_fonte(self, raiz):
        # Fonte de video — v0.8 (A67). Webcam ou arquivo de video
        # (Mode()/SetMode() dele). Trocar reabre a fonte sem
        # reiniciar; se nao abrir, fica na atual.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Fonte de vídeo")
        f.pack(fill="x", padx=8, pady=4)
        self._var_fonte = tk.StringVar(
            value=str(self._desejo.get("fonte", "webcam")))
        self._var_fonte.trace_add(
            "write", lambda *a: self._set("fonte", self._var_fonte.get()))
        for rotulo, valor in (("Webcam (ao vivo)", "webcam"),
                              ("Arquivo de vídeo", "arquivo")):
            ttk.Radiobutton(f, text=rotulo, value=valor,
                            variable=self._var_fonte).pack(**pad)
        self._var_arquivo = tk.StringVar(
            value=str(self._desejo.get("arquivo_video", "")))
        self._var_arquivo.trace_add(
            "write", lambda *a: self._set(
                "arquivo_video", self._var_arquivo.get()))
        ttk.Entry(f, textvariable=self._var_arquivo, width=40).pack(**pad)
        ttk.Button(f, text="Abrir arquivo de vídeo...",
                   command=self._escolher_arquivo).pack(pady=2)

    def _secao_cor(self, raiz):
        # Cor da iris (lentes) — v0.8 (A67). As 4 lentes dele
        # (LENS_NUMBER 1–4) + "Real" (a cor da pessoa, como o nosso
        # sempre fez). Tecla I troca no teclado tambem.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Cor da íris (lentes)")
        f.pack(fill="x", padx=8, pady=4)
        self._var_cor = tk.StringVar(
            value=str(self._desejo.get("cor_iris", "real")))
        self._var_cor.trace_add(
            "write", lambda *a: self._set("cor_iris", self._var_cor.get()))
        for rotulo, valor in (("Real (a minha)", "real"),
                              ("Marrom (lente 1)", "marrom"),
                              ("Verde (lente 2)", "verde"),
                              ("Azul (lente 3)", "azul"),
                              ("Cinza (lente 4)", "cinza")):
            ttk.Radiobutton(f, text=f"{rotulo} (I)", value=valor,
                            variable=self._var_cor).pack(**pad)

    def _secao_brilho(self, raiz):
        # Brilho dos olhos (overlay) — os 3 sliders dele
        # (BrightnessSlider: iris, esclera, pupila) + o aviso de
        # pouca luz (o autoBrightness dele NAO ajusta brilho — so
        # avisa quando a luz media fica abaixo de 0,5, A38).
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Brilho dos olhos (overlay)")
        f.pack(fill="x", padx=8, pady=4)
        self._vars_brilho = {}
        self._rots_brilho = {}
        for chave, rotulo in (("brilho_iris", "Íris"),
                              ("brilho_pupila", "Pupila"),
                              ("brilho_esclera", "Esclera")):
            ttk.Label(f, text=f"{rotulo}:").pack(**pad)
            linha = ttk.Frame(f)
            linha.pack(fill="x", padx=8)
            var = tk.DoubleVar(value=float(self._desejo[chave]))
            var.trace_add(
                "write", lambda *a, c=chave, v=var: self._set(
                    c, round(v.get(), 2)))
            rot = ttk.Label(linha, text="")
            rot.pack(side="right")
            self._vars_brilho[chave] = var
            self._rots_brilho[chave] = rot
            ttk.Scale(linha, from_=0.5, to=1.5, orient="horizontal",
                      variable=var).pack(side="left", fill="x", expand=True)
        self._var_auto = tk.BooleanVar(value=bool(self._desejo["brilho_auto"]))
        self._var_auto.trace_add(
            "write", lambda *a: self._set("brilho_auto", self._var_auto.get()))
        ttk.Checkbutton(f, text="Aviso de pouca luz (B)",
                        variable=self._var_auto).pack(**pad)
        ttk.Label(f, text="O aviso só avisa — os sliders são manuais.",
                  foreground="gray").pack(**pad)

    def _secao_resolucao(self, raiz):
        # Filtro de resolucao — Low 2 MP / Medium 3 MP / High 4 MP
        # (A46; a nossa "Alta" e 3,7 MP, corrigido na v1.0). Vale na
        # proxima abertura (a webcam ja abriu com a atual).
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Resolução")
        f.pack(fill="x", padx=8, pady=4)
        ttk.Label(f, text="Filtro (vale na próxima abertura):").pack(**pad)
        self._var_res = tk.StringVar(value=self._rotulo_resolucao(
            self._desejo["resolucao"]))
        self._var_res.trace_add(
            "write", lambda *a: self._set(
                "resolucao", self._valor_resolucao(self._var_res.get())))
        ttk.OptionMenu(f, self._var_res, self._var_res.get(),
                       *[r for r, _ in RESOLUCOES]).pack(**pad)

    def _secao_dividida(self, raiz):
        # Tela dividida — v0.8 (A67): metade real / metade com efeito,
        # para ajustar os sliders olhando os dois lados, como o dele
        # (splitScreenToggle, desligado por padrao).
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Tela dividida")
        f.pack(fill="x", padx=8, pady=4)
        self._var_dividida = tk.BooleanVar(
            value=bool(self._desejo.get("tela_dividida", False)))
        self._var_dividida.trace_add(
            "write", lambda *a: self._set(
                "tela_dividida", self._var_dividida.get()))
        ttk.Checkbutton(f, text="Real | efeito — para calibrar (D)",
                        variable=self._var_dividida).pack(**pad)

    def _secao_contorno(self, raiz):
        # Contorno do rosto — v0.9 (A75). Como o `faceOutlineToggle`
        # dele: ligado por padrao (build PayPal). Tecla N tambem.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Contorno do rosto")
        f.pack(fill="x", padx=8, pady=4)
        self._var_contorno = tk.BooleanVar(
            value=bool(self._desejo.get("contorno_rosto", True)))
        self._var_contorno.trace_add(
            "write", lambda *a: self._set(
                "contorno_rosto", self._var_contorno.get()))
        ttk.Checkbutton(f, text="Mostrar contorno do rosto (N)",
                        variable=self._var_contorno).pack(**pad)

    def _secao_contato(self, raiz):
        # Contato — ligar/desligar, estado, modo, perfil, forca. O
        # botao de estado e como o cameraEyeContactButton dele:
        # Semi -> Full -> No. A contagem 5:00 (A73) fica aqui, junto
        # do botao — como o countdownText dele, que fica na tela
        # principal junto do botao de contato.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Contato")
        f.pack(fill="x", padx=8, pady=4)
        self._var_ligado = tk.BooleanVar(value=True)
        self._var_ligado.trace_add(
            "write", lambda *a: self._set("ligado", self._var_ligado.get()))
        ttk.Checkbutton(f, text="Contato ligado (G)",
                        variable=self._var_ligado).pack(**pad)

        # v0.9 (A72/A40) — botao unico de estado do contato. Semi =
        # temporizar ligado (faz e desfaz); No = contato desligado
        # (olhar natural); Full = contato sempre. A ordem do ciclo e
        # nossa (nao esta na inspecao). Durante a contagem 5:00 o
        # botao fica desabilitado (o dele esconde o botao).
        self._botao_estado = ttk.Button(
            f, text="Estado do contato: Semi (E)",
            command=self._ciclar_estado_contato)
        self._botao_estado.pack(**pad)
        # v0.9 (A73) — visor da contagem regressiva (MM:SS, como o dele).
        self._rot_contagem = ttk.Label(f, text="")
        self._rot_contagem.pack(**pad)

        ttk.Label(f, text="Modo:").pack(**pad)
        self._var_modo = tk.StringVar(value=self._desejo["modo"])
        self._var_modo.trace_add(
            "write", lambda *a: self._set("modo", self._var_modo.get()))
        for rotulo, valor in MODOS_ROTULO:
            if valor in self._modos:
                ttk.Radiobutton(f, text=f"{rotulo} (V)", value=valor,
                                variable=self._var_modo).pack(**pad)

        ttk.Label(f, text="Perfil de alcance (L):").pack(**pad)
        self._var_perfil = tk.StringVar(value="")
        self._var_perfil.trace_add(
            "write", lambda *a: self._set("perfil", self._var_perfil.get()))
        ttk.OptionMenu(f, self._var_perfil, "",
                       *self._perfis).pack(**pad)

        ttk.Label(f, text="Força do contato:").pack(**pad)
        linha = ttk.Frame(f)
        linha.pack(fill="x", padx=8)
        self._var_forca = tk.DoubleVar(value=self._desejo["forca"] * 100)
        self._var_forca.trace_add(
            "write", lambda *a: self._set(
                "forca", round(self._var_forca.get() / 100, 2)))
        self._rot_forca = ttk.Label(linha, text="")
        self._rot_forca.pack(side="right")
        ttk.Scale(linha, from_=0, to=100, orient="horizontal",
                  variable=self._var_forca).pack(
                      side="left", fill="x", expand=True)

    def _secao_temporizacao(self, raiz):
        # Temporizacao do contato — contato 5–10 s / pausa 3–5 s,
        # aleatorio (como o dele), ou fixo 4,0 / 1,2 s.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Temporização do contato")
        f.pack(fill="x", padx=8, pady=4)
        self._var_temp = tk.BooleanVar(
            value=bool(self._desejo["temporizar_contato"]))
        self._var_temp.trace_add(
            "write", lambda *a: self._set(
                "temporizar_contato", self._var_temp.get()))
        ttk.Checkbutton(f, text="Temporizar contato (T) — faz e desfaz",
                        variable=self._var_temp).pack(**pad)
        self._var_aleat = tk.BooleanVar(
            value=bool(self._desejo["temporizar_aleatorio"]))
        self._var_aleat.trace_add(
            "write", lambda *a: self._ao_mudar_aleatorio())
        ttk.Checkbutton(f, text="Tempos aleatórios (5–10 s / 3–5 s)",
                        variable=self._var_aleat).pack(**pad)
        linha = ttk.Frame(f)
        linha.pack(fill="x", padx=8)
        ttk.Label(linha, text="Em contato (s):").pack(side="left")
        self._var_tempo_contato = tk.DoubleVar(
            value=float(self._desejo["tempo_contato"]))
        self._var_tempo_contato.trace_add(
            "write", lambda *a: self._set(
                "tempo_contato", round(self._var_tempo_contato.get(), 1)))
        self._spin_contato = tk.Spinbox(
            linha, from_=1.0, to=10.0, increment=0.5, width=5,
            textvariable=self._var_tempo_contato)
        self._spin_contato.pack(side="left", padx=4)
        ttk.Label(linha, text="Pausa (s):").pack(side="left")
        self._var_tempo_pausa = tk.DoubleVar(
            value=float(self._desejo["tempo_pausa"]))
        self._var_tempo_pausa.trace_add(
            "write", lambda *a: self._set(
                "tempo_pausa", round(self._var_tempo_pausa.get(), 1)))
        self._spin_pausa = tk.Spinbox(
            linha, from_=0.5, to=5.0, increment=0.1, width=5,
            textvariable=self._var_tempo_pausa)
        self._spin_pausa.pack(side="left", padx=4)
        self._ao_mudar_aleatorio()

    def _secao_calibracao(self, raiz):
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Calibração")
        f.pack(fill="x", padx=8, pady=4)
        linha = ttk.Frame(f)
        linha.pack(fill="x", padx=8, pady=4)
        ttk.Button(linha, text="Calibrar (C)",
                   command=lambda: self.pedir("calibrar")).pack(
                       side="left", padx=2)
        ttk.Button(linha, text="Apagar calibração (X)",
                   command=lambda: self.pedir("apagar")).pack(
                       side="left", padx=2)
        self._rot_cal = ttk.Label(f, text="")
        self._rot_cal.pack(**pad)

    def _secao_protecoes(self, raiz):
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Proteções")
        f.pack(fill="x", padx=8, pady=4)
        self._var_reflexo = tk.BooleanVar(
            value=bool(self._desejo["proteger_reflexo"]))
        self._var_reflexo.trace_add(
            "write", lambda *a: self._set(
                "proteger_reflexo", self._var_reflexo.get()))
        ttk.Checkbutton(f, text="Proteger reflexo (H)",
                        variable=self._var_reflexo).pack(**pad)
        self._var_ocl = tk.BooleanVar(value=bool(self._desejo["oclusao"]))
        self._var_ocl.trace_add(
            "write", lambda *a: self._set("oclusao", self._var_ocl.get()))
        ttk.Checkbutton(f, text="Guarda de oclusão (O)",
                        variable=self._var_ocl).pack(**pad)

    def _secao_camera(self, raiz):
        # Camera — v0.8 (A67). Botoes como os dele
        # (WebCamTexture.devices): trocar so reabre se a camera
        # abrir — se falhar, fica na atual e avisa na tela.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Câmera")
        f.pack(fill="x", padx=8, pady=4)
        linha = ttk.Frame(f)
        linha.pack(fill="x", padx=8, pady=4)
        self._botoes_camera = []
        for i in range(4):
            botao = ttk.Button(linha, text=f"Câmera {i}",
                               command=lambda i=i: self._set("camera", i))
            botao.pack(side="left", padx=2)
            self._botoes_camera.append(botao)
        self._rot_camera = ttk.Label(f, text="")
        self._rot_camera.pack(**pad)

    def _secao_camera_virtual(self, raiz):
        # Camera virtual — v1.1. Backend do pyvirtualcam (a janela
        # troca e o programa reabre a camera virtual): auto = tenta
        # todos (OBS hoje); obs; ou unitycapture = a nossa
        # (UnityCapture MIT, ver ../camera-virtual/ — instalar
        # primeiro no Windows). O nome e o dispositivo dentro do
        # backend (vazio = o primeiro).
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Câmera virtual")
        f.pack(fill="x", padx=8, pady=4)
        ttk.Label(f, text="Backend (reabre a câmera virtual):").pack(**pad)
        self._var_backend = tk.StringVar(
            value=str(self._desejo.get("camera_virtual_backend", "auto")))
        self._var_backend.trace_add(
            "write", lambda *a: self._set(
                "camera_virtual_backend", self._var_backend.get()))
        ttk.OptionMenu(f, self._var_backend, self._var_backend.get(),
                       "auto", "obs", "unitycapture").pack(**pad)
        ttk.Label(f, text="Nome do dispositivo (vazio = o primeiro):").pack(**pad)
        self._var_nome_virtual = tk.StringVar(
            value=str(self._desejo.get("camera_virtual_nome") or ""))
        self._var_nome_virtual.trace_add(
            "write", lambda *a: self._set(
                "camera_virtual_nome",
                self._var_nome_virtual.get() or None))
        ttk.Entry(f, textvariable=self._var_nome_virtual, width=40).pack(**pad)
        ttk.Label(f, text="“unitycapture” usa a nossa câmera "
                  "“Contato Visual Virtual Camera” quando instalada; "
                  "sem ela, o programa segue só com a prévia.",
                  foreground="gray", wraplength=340, justify="left").pack(**pad)

    def _secao_centro(self, raiz):
        # Centro e olhar para baixo — v0.8 (A67). O aviso "centralize
        # o rosto" aparece NA PREVIA (o estado do corretor, como a
        # Face Center Message dele); aqui fica so o interruptor.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Centro e olhar para baixo")
        f.pack(fill="x", padx=8, pady=4)
        self._var_centro = tk.BooleanVar(
            value=bool(self._desejo.get("mensagem_centro", True)))
        self._var_centro.trace_add(
            "write", lambda *a: self._set(
                "mensagem_centro", self._var_centro.get()))
        ttk.Checkbutton(f, text="Aviso “centralize o rosto”",
                        variable=self._var_centro).pack(**pad)
        self._var_expandir = tk.BooleanVar(
            value=bool(self._desejo.get("expandir_baixo", True)))
        self._var_expandir.trace_add(
            "write", lambda *a: self._set(
                "expandir_baixo", self._var_expandir.get()))
        ttk.Checkbutton(f, text="Expandir o olho ao olhar para baixo",
                        variable=self._var_expandir).pack(**pad)

    def _secao_previa(self, raiz):
        # Previa e saida — v0.7 (A61): gravar a sessao (tecla R)
        # grava a saida com o efeito; o botao so pede, o loop
        # liga/desliga de verdade.
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Prévia e saída")
        f.pack(fill="x", padx=8, pady=4)
        self._var_previa = tk.BooleanVar(value=True)
        self._var_previa.trace_add(
            "write", lambda *a: self._set(
                "mostrar_previa", self._var_previa.get()))
        ttk.Checkbutton(f, text="Mostrar prévia",
                        variable=self._var_previa).pack(**pad)
        ttk.Button(f, text="Gravar / parar gravação (R)",
                   command=lambda: self.pedir("gravar")).pack(pady=2)
        ttk.Button(f, text="Sair (Q)",
                   command=lambda: self.pedir("sair")).pack(pady=6)

    def _secao_estado(self, raiz):
        # Estado — ms/quadro, estado do contato, calibracao, camera.
        # (A contagem 5:00 fica na secao Contato, junto do botao.)
        pad = {"padx": 8, "pady": 4}
        f = ttk.LabelFrame(raiz, text="Estado")
        f.pack(fill="x", padx=8, pady=4)
        self._rot_ms = ttk.Label(f, text="— ms/quadro")
        self._rot_ms.pack(**pad)
        self._rot_estado = ttk.Label(f, text="")
        self._rot_estado.pack(**pad)
        self._rot_contato = ttk.Label(f, text="")
        self._rot_contato.pack(**pad)
        ttk.Label(f, text="Fechar esta janela encerra o programa.",
                  foreground="gray").pack(**pad)

    def _ciclar_estado_contato(self):
        """Troca o estado do contato (v0.9, A72/A40 — Semi -> Full -> No).

        Roda na thread da janela (chamado pelo botao ou pelo
        `ciclar_estado`, que posta via `after(0, ...)`). Muda as
        variaveis do tkinter; os traces levam para o desejo, e o
        `aplicar_ui` leva para o programa. A ordem do ciclo e nossa
        (nao esta na inspecao — so os 3 estados e o que cada um faz).
        """
        ligado = self._var_ligado.get()
        temp = self._var_temp.get()
        if ligado and temp:
            self._var_ligado.set(True)
            self._var_temp.set(False)   # Semi -> Full
        elif ligado:
            self._var_ligado.set(False)
            self._var_temp.set(False)   # Full -> No
        else:
            self._var_ligado.set(True)
            self._var_temp.set(True)    # No -> Semi

    def _rotulo_resolucao(self, valor):
        for rotulo, codigo in RESOLUCOES:
            if codigo == valor:
                return rotulo
        return RESOLUCOES[0][0]

    def _valor_resolucao(self, rotulo):
        for nome, codigo in RESOLUCOES:
            if nome == rotulo:
                return codigo
        return ""

    def _ao_mudar_aleatorio(self):
        aleat = self._var_aleat.get()
        self._set("temporizar_aleatorio", aleat)
        estado = "disabled" if aleat else "normal"
        for spin in (self._spin_contato, self._spin_pausa):
            try:
                spin.config(state=estado)
            except Exception:  # noqa: BLE001 - ainda construindo
                pass

    def _escolher_arquivo(self):
        """v0.8 (A67) — escolhe o video pre-gravado da fonte de video."""
        caminho = filedialog.askopenfilename(
            title="Escolher vídeo",
            filetypes=[("Vídeos", "*.mp4 *.avi *.mov *.mkv"),
                       ("Todos os arquivos", "*.*")])
        if caminho:
            self._var_arquivo.set(caminho)
            self._var_fonte.set("arquivo")

    def _atualizar_rotulos(self):
        if self._raiz is None:
            return
        with self._trava:
            st = dict(self._status)
            desejo = dict(self._desejo)
        self._rot_forca.config(text=f"{desejo['forca'] * 100:.0f}%")
        for chave, rot in self._rots_brilho.items():
            rot.config(text=f"{desejo[chave]:.2f}")
        ms = st["ms"]
        self._rot_ms.config(
            text=f"{ms:.0f} ms/quadro" if ms is not None else "— ms/quadro")
        self._rot_estado.config(text=f"{st['estado']}  |  modo {st['modo']}")
        self._rot_contato.config(
            text=f"contato: {st['contato']} ({st['trocas']} trocas)")
        # v0.9 (A72/A40) — o rotulo do botao de estado segue o desejo
        # (a tecla G/T tambem muda o estado, e o botao acompanha).
        estado = ("No" if not desejo["ligado"] else
                  "Semi" if desejo["temporizar_contato"] else "Full")
        self._botao_estado.config(
            text=f"Estado do contato: {estado} (E)")
        # v0.9 (A73) — visor da contagem (MM:SS) e botao de estado
        # desabilitado enquanto ela conta (o dele esconde o botao).
        contagem = st.get("contagem")
        cortou = st.get("contagem_cortou", False)
        if contagem is None:
            self._rot_contagem.config(text="")
        elif cortou:
            self._rot_contagem.config(text="contagem 00:00 — contato desligado")
        else:
            resto = max(0.0, contagem)
            self._rot_contagem.config(
                text=f"contagem {int(resto // 60):02d}:{int(resto % 60):02d}")
        contando = contagem is not None and contagem > 0 and not cortou
        self._botao_estado.config(
            state="disabled" if contando else "normal")
        self._rot_cal.config(
            text="Calibrado" if st["calibrado"] else "SEM calibrar (C)")
        self._rot_camera.config(
            text=f"Câmera atual: {desejo.get('camera', 0)}  |  "
                 f"fonte: {desejo.get('fonte', 'webcam')}")
        try:
            self._raiz.after(200, self._atualizar_rotulos)
        except Exception:  # noqa: BLE001 - janela fechada
            pass
