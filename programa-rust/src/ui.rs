//! Interface — JANELA ÚNICA (egui), vídeo à esquerda, painel Settings
//! à direita, na ordem DELE.
//!
//! Espelhos no Python (`janela_controle.py`, SOMENTE LEITURA) e no mapa
//! do layout dele (`teste-02/indicadores/LAYOUT_AICONTACT.md`):
//! - Seções, na ordem dele: Fonte → Cor da íris → Brilho → Resolução →
//!   Tela dividida → Contorno → Contato (com a contagem 5:00 ao lado do
//!   botão) → Temporização → Calibração → Proteções → Câmera → Câmera
//!   virtual → Centro → Prévia → Estado.
//! - Splash 2,5 s ao abrir (a janela nasce antes do modelo, com
//!   "Contato Visual" + versão + "carregando o detector...").
//! - Contagem 5:00 COM o corte (no zero, contato desliga); o botão de
//!   contato, o checkbox "Contato ligado (G)" e as teclas E e G ficam
//!   desabilitados durante a contagem (B12).
//! - Botão de estado Semi/No/Full (ciclo Semi → Completo → Não → Semi;
//!   a ordem é nossa — a inspeção mapeou os 3 estados, não a ordem).
//! - Tela dividida (real | efeito, só na prévia); contorno do rosto
//!   (ligado por padrão); indicador de baixa resolução; aviso de pouca
//!   luz; teclas (as dele onde existem: X/A/S/Esc — ver a auditoria).
//!
//! REGRAS DURAS (BURACOS_V12.md — os buracos que esta frente resolve):
//! - **B1 (QUEBRA): JANELA ÚNICA, SEMPRE. NÃO EXISTE `--duas-janelas`.
//!   Nenhum segundo modo, nenhum fallback com duas janelas.** O egui
//!   desenha a prévia e o painel na MESMA janela.
//! - **B2 (QUEBRA): UMA ÚNICA FONTE DE VERDADE para o estado.** A UI
//!   escreve o DESEJO do utilizador num `DesejoUi` partilhado; o loop
//!   principal lê esse desejo UMA VEZ por quadro e aplica-o à `Config`;
//!   as TECLAS são tratadas SÓ aqui (o loop não tem o seu próprio
//!   tratamento de teclas). Nada de `aplicar_ui` por cima da config a
//!   cada quadro — foi o que revertia as teclas G/V/I/D/X/N/T/B/A/H/O/+/-.
//! - **B4 (DEGRADA):** a prévia tem de ser barata — uma textura por
//!   quadro, sem realocar por quadro. Se o p90 com a janela passar de
//!   33 ms, a Fase 3 mede e decide (prévia menor / 15 fps) — NUNCA
//!   voltar a duas janelas.
//! - **B6 (DEGRADA):** os botões Câmera 0–3 ficam DESABILITADOS em modo
//!   arquivo (não reiniciar o vídeo do começo).
//! - **B7 (COSMÉTICO):** os rótulos "real"/"efeito" da tela dividida NÃO
//!   podem ser cobertos pelo texto de estado — aqui o texto de estado
//!   vive no painel (secção Estado), nunca por cima da prévia.
//! - **B8 (COSMÉTICO):** o menu de perfil mostra o perfil ATIVO na
//!   abertura (derivado dos ângulos da `Config`, como o `nome_perfil`
//!   do Python — nunca em branco).
//! - **B12 (COSMÉTICO):** a tecla E NÃO cicla o estado durante a contagem
//!   (como o botão, que fica desabilitado); o checkbox "Contato ligado
//!   (G)" e a tecla G também ficam BLOQUEADOS na contagem (decisão do
//!   Silvio ~21:05 — o G a funcionar na contagem não é importante,
//!   retira-se; o comportamento antigo pausava a contagem, como no
//!   Python).
//! - **B16 (NÃO TESTÁVEL AQUI):** fechar a janela pelo X e o diálogo
//!   "Abrir arquivo de vídeo..." — só no Windows (E8).
//!
//! O que NÃO vai para a UI: nada de pagamento (sem trial, PayPal, IAP,
//! Terms, login) — fora por decisão do Silvio. Nada do painel de debug
//! `ModalButton` dele (resto do exemplo do MediaPipe).
//!
//! CONTRATO COM A FRENTE M (`main.rs`) — como o loop usa esta UI:
//! - O `main` cria o `EstadoUi` (`Arc<Mutex<DesejoUi>>`, vazio) e passa-o
//!   a `AppContatoVisual::nova(&cfg, estado)`; a `nova` enche-o com o
//!   desejo inicial derivado da `Config` (`DesejoUi::da_config`).
//! - A cada quadro o loop faz UM `lock` + `clone` do `DesejoUi`,
//!   aplica os campos persistentes à `Config`, age sobre os pedidos
//!   de uma só vez (`calibrar`, `apagar_calibracao`, `sair`,
//!   `gravar`, `trocar_fonte`, `perfil`) e ZERA-OS no mutex (escrever
//!   `None`/`false` de volta). A UI nunca escreve esses pedidos no
//!   clone local do quadro — só pelos métodos `pedir_*` — por isso
//!   um pedido nunca ressuscita depois de o loop o consumir.
//! - A cada quadro o loop chama `mostrar_previa(&quadro)` (o quadro
//!   mais novo) e `escrever_status(&medidas, &texto)`; quando a fonte
//!   real muda chama `definir_fonte_real(...)` (B5: o rótulo mostra a
//!   fonte REAL, não a pedida); quando a contagem muda chama
//!   `atualizar_contagem(restante, cortou)`; quando a gravação muda
//!   chama `definir_gravando(...)`; quando a luz é fraca chama
//!   `definir_luz_baixa(true)`; quando a calibração muda chama
//!   `definir_calibrado(...)`.
//! - O `eframe::run_native` recebe esta `App` (ela implementa
//!   `eframe::App`); a detecção/correção corre noutra thread ou no
//!   próprio `update` — decisão da frente M. O que a UI garante: o
//!   `update` nunca bloqueia à espera de quadro ou de modelo.
//! - `trocar_fonte`: `Some("webcam")` = voltar à webcam com a câmera
//!   atual; `Some("arquivo:<caminho>")` = abrir esse vídeo. A UI só
//!   emite estes pedidos; quem reabre (e quem NÃO retenta a cada
//!   quadro quando falha — B5) é o loop.
//! - `perfil`: `Some("nvidia-20-30")` etc. — o loop aplica os ângulos
//!   de `PERFIS`/`PERFIS_CABECA` (o `aplicar_ui` do Python) e zera.
//! - `gravar`: `Some(true)` = começar, `Some(false)` = parar.
//! - Não há diálogo nativo de arquivo neste crate (nenhuma dependência
//!   de diálogo): o botão "Abrir arquivo de vídeo..." usa o caminho
//!   digitado no campo; o diálogo nativo é item do E8, no Windows.

use crate::config::Config;
use crate::tipos::{EstadoContato, Fonte, Lente, Medidas, Modo, Quadro, Resolucao};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Duração do splash ao abrir (o `desenhar_splash` do Python, 2,5 s).
pub const SPLASH_DURACAO: Duration = Duration::from_millis(2500);

/// Intervalo mínimo entre duas subidas de textura da prévia (ms).
/// 33 ms = ~30 fps, o padrão da v1.1; a contingência do p90 (B4) é
/// subir para 66 ms (~15 fps) — nunca duas janelas.
pub const PREVIA_INTERVALO_MS_PADRAO: u64 = 33;

/// Perfis de alcance (o `PERFIS` do Python: vertical_total,
/// vertical_zero, lado_total, lado_zero, em graus). Só para derivar o
/// perfil ativo a partir da `Config` (B8) e para o ciclo da tecla L.
pub const PERFIS: [(&str, (f64, f64, f64, f64)); 4] = [
    ("normal", (15.0, 30.0, 5.0, 12.0)),
    ("amplo", (15.0, 30.0, 10.0, 20.0)),
    ("nvidia", (15.0, 25.0, 15.0, 25.0)),
    ("nvidia-20-30", (20.0, 30.0, 20.0, 30.0)),
];

/// Nome do perfil ativo a partir dos ângulos da `Config` (o
/// `nome_perfil` do Python). Sem correspondência, cai em
/// `nvidia-20-30`, que é o padrão da v1.2 — nunca em branco (B8).
pub fn perfil_de_config(cfg: &Config) -> &'static str {
    for (nome, (vt, vz, lt, lz)) in PERFIS {
        if cfg.vertical_total == vt
            && cfg.vertical_zero == vz
            && cfg.lado_total == lt
            && cfg.lado_zero == lz
        {
            return nome;
        }
    }
    "nvidia-20-30"
}

/// Ordem das lentes no ciclo da tecla I (o `CORES_IRIS_ORDEM` do
/// Python): real → marrom → verde → azul → cinza → real.
pub const LENTES_ORDEM: [Lente; 5] = [
    Lente::Real,
    Lente::Marrom,
    Lente::Verde,
    Lente::Azul,
    Lente::Cinza,
];

/// Ordem dos modos no ciclo da tecla V (o `MODOS` do Python).
pub const MODOS_ORDEM: [Modo; 5] = [
    Modo::Warp,
    Modo::Geometrico,
    Modo::Overlay,
    Modo::TransplanteIris,
    Modo::Desligado,
];

/// Cicla o estado do contato: Semi → Completo → Não → Semi (a ordem
/// é nossa; a inspeção mapeou os 3 estados, não a ordem do botão dele).
pub fn proximo_estado(estado: EstadoContato) -> EstadoContato {
    match estado {
        EstadoContato::Semi => EstadoContato::Completo,
        EstadoContato::Completo => EstadoContato::Nao,
        EstadoContato::Nao => EstadoContato::Semi,
    }
}

/// Nome curto do estado, como o rótulo do botão do Python.
pub fn nome_estado(estado: EstadoContato) -> &'static str {
    match estado {
        EstadoContato::Semi => "Semi",
        EstadoContato::Completo => "Full",
        EstadoContato::Nao => "No",
    }
}

/// Texto MM:SS da contagem (o `contagem_texto` do Python).
pub fn contagem_mmss(restante: f64) -> String {
    let resto = restante.max(0.0);
    format!("{:02}:{:02}", (resto / 60.0) as u64, (resto % 60.0) as u64)
}

/// O desejo do utilizador, escrito pela UI e lido pelo loop principal
/// UMA VEZ por quadro (B2).
///
/// Dois tipos de campo, com regras diferentes:
/// - **Persistentes**: o estado desejado inteiro (modo, força, brilhos,
///   ...). A UI é a ÚNICA escritora deles; o loop só os lê. Por isso
///   uma tecla nunca é revertida: a tecla escreve no MESMO `DesejoUi`
///   que os controlos da janela (o defeito B2 era a tecla escrever no
///   `cfg` e a janela copiar o seu desejo por cima no quadro seguinte).
/// - **Pedidos de uma só vez** (`calibrar`, `apagar_calibracao`,
///   `sair`, `gravar`, `trocar_fonte`, `perfil`): o loop age e ZERA.
///   A UI escreve-os SÓ pelos métodos `pedir_*` (que trancam o mutex
///   e tocam só nesse campo), nunca pelo clone local do quadro — senão
///   um pedido já consumido ressuscitava.
#[derive(Clone, Debug, PartialEq)]
pub struct DesejoUi {
    // --- persistentes (o estado desejado) ---
    /// Contato ligado? (`false` = estado Não; `true` = Semi ou Full.)
    pub ligado: bool,
    /// Estado do contato (Semi / Não / Completo).
    pub estado_contato: EstadoContato,
    /// Modo de correção (Warp / Geométrico / Overlay / Desligado).
    pub modo: Modo,
    /// Perfil de alcance ativo (nome; o loop aplica os ângulos).
    pub perfil_ativo: String,
    /// Mostrar a prévia na janela.
    pub mostrar_previa: bool,
    /// Força da correção, 0 a 1.
    pub forca: f64,
    /// Brilhos do overlay (0,5–1,5): íris, pupila, esclera.
    pub brilho_iris: f64,
    pub brilho_pupila: f64,
    pub brilho_esclera: f64,
    /// Só o aviso de pouca luz (não ajusta brilho — como o dele).
    pub brilho_auto: bool,
    /// Temporizar o contato (faz e desfaz).
    pub temporizar_contato: bool,
    /// Tempos aleatórios (5–10 s / 3–5 s) em vez dos fixos.
    pub temporizar_aleatorio: bool,
    /// Segundos em contato / de pausa (quando o aleatório desliga).
    pub tempo_contato: f64,
    pub tempo_pausa: f64,
    /// Proteger o reflexo da íris / guarda de oclusão.
    pub proteger_reflexo: bool,
    pub oclusao: bool,
    /// Filtro de resolução (o dele: Low 2 MP / Medium 3 MP / High 4 MP).
    pub resolucao: Resolucao,
    /// Cor da íris (lente).
    pub cor_iris: Lente,
    /// Prévia metade real / metade com efeito.
    pub tela_dividida: bool,
    /// Aviso "centralize o rosto".
    pub mensagem_centro: bool,
    /// Expandir o olho ao olhar para baixo.
    pub expandir_baixo: bool,
    /// Desenhar o contorno do rosto (ligado por padrão, como o dele).
    pub contorno_rosto: bool,
    /// Fonte pedida: "webcam" ou "arquivo".
    pub fonte: String,
    /// Caminho do vídeo quando a fonte é arquivo.
    pub arquivo_video: String,
    /// Índice da webcam (botões Câmera 0–3).
    pub camera: u32,
    /// Backend da câmera virtual ("auto" | "obs" | "unitycapture").
    pub camera_virtual_backend: String,
    /// Nome do dispositivo virtual (`None` = o primeiro).
    pub camera_virtual_nome: Option<String>,

    // --- pedidos de uma só vez (o loop consome e zera) ---
    /// Pedido de começar a calibração (tecla C / botão).
    pub calibrar: bool,
    /// Pedido de apagar a calibração (tecla K / botão).
    pub apagar_calibracao: bool,
    /// Pedido de fechar o programa (Q / Esc / X / botão Sair).
    pub sair: bool,
    /// Pedido de gravação: `Some(true)` começa, `Some(false)` para.
    pub gravar: Option<bool>,
    /// Pedido de trocar a fonte: `"webcam"` ou `"arquivo:<caminho>"`.
    pub trocar_fonte: Option<String>,
    /// Pedido de trocar o perfil: `Some("nvidia-20-30")` etc.
    pub perfil: Option<String>,
}

impl DesejoUi {
    /// Desejo inicial a partir da `Config` (o `__init__` da janela do
    /// Python, que lia o `cfg` para cada controlo).
    pub fn da_config(cfg: &Config) -> Self {
        DesejoUi {
            ligado: cfg.estado_contato != EstadoContato::Nao,
            estado_contato: cfg.estado_contato,
            modo: cfg.modo,
            perfil_ativo: perfil_de_config(cfg).to_string(),
            mostrar_previa: true,
            forca: cfg.forca,
            brilho_iris: cfg.brilho_iris,
            brilho_pupila: cfg.brilho_pupila,
            brilho_esclera: cfg.brilho_esclera,
            brilho_auto: cfg.brilho_auto,
            temporizar_contato: cfg.temporizar_contato,
            temporizar_aleatorio: cfg.temporizar_aleatorio,
            tempo_contato: cfg.tempo_contato,
            tempo_pausa: cfg.tempo_pausa,
            proteger_reflexo: cfg.proteger_reflexo,
            oclusao: cfg.oclusao,
            resolucao: cfg.resolucao,
            cor_iris: cfg.cor_iris,
            tela_dividida: cfg.tela_dividida,
            mensagem_centro: cfg.mensagem_centro,
            expandir_baixo: cfg.expandir_baixo,
            contorno_rosto: cfg.contorno_rosto,
            fonte: cfg.fonte.clone(),
            arquivo_video: cfg.arquivo_video.clone(),
            camera: cfg.camera,
            camera_virtual_backend: cfg.camera_virtual_backend.clone(),
            camera_virtual_nome: cfg.camera_virtual_nome.clone(),
            calibrar: false,
            apagar_calibracao: false,
            sair: false,
            gravar: None,
            trocar_fonte: None,
            perfil: None,
        }
    }

    /// Copia SÓ os campos persistentes para `destino` — os pedidos de
    /// uma só vez ficam intactos (é isto que a UI escreve de volta a
    /// cada quadro; ver o contrato no topo do ficheiro).
    pub fn escrever_persistente(&self, destino: &mut DesejoUi) {
        destino.ligado = self.ligado;
        destino.estado_contato = self.estado_contato;
        destino.modo = self.modo;
        destino.perfil_ativo = self.perfil_ativo.clone();
        destino.mostrar_previa = self.mostrar_previa;
        destino.forca = self.forca;
        destino.brilho_iris = self.brilho_iris;
        destino.brilho_pupila = self.brilho_pupila;
        destino.brilho_esclera = self.brilho_esclera;
        destino.brilho_auto = self.brilho_auto;
        destino.temporizar_contato = self.temporizar_contato;
        destino.temporizar_aleatorio = self.temporizar_aleatorio;
        destino.tempo_contato = self.tempo_contato;
        destino.tempo_pausa = self.tempo_pausa;
        destino.proteger_reflexo = self.proteger_reflexo;
        destino.oclusao = self.oclusao;
        destino.resolucao = self.resolucao;
        destino.cor_iris = self.cor_iris;
        destino.tela_dividida = self.tela_dividida;
        destino.mensagem_centro = self.mensagem_centro;
        destino.expandir_baixo = self.expandir_baixo;
        destino.contorno_rosto = self.contorno_rosto;
        destino.fonte = self.fonte.clone();
        destino.arquivo_video = self.arquivo_video.clone();
        destino.camera = self.camera;
        destino.camera_virtual_backend = self.camera_virtual_backend.clone();
        destino.camera_virtual_nome = self.camera_virtual_nome.clone();
    }
}

impl Default for DesejoUi {
    fn default() -> Self {
        DesejoUi::da_config(&Config::default())
    }
}

/// Estado partilhado entre a UI (egui) e o loop principal.
/// `Arc<Mutex<...>>`: a UI escreve, o loop lê — uma vez por quadro.
pub type EstadoUi = Arc<Mutex<DesejoUi>>;

/// A aplicação egui (janela única). Guarda a textura da prévia, o
/// `EstadoUi` partilhado e o estado que o loop lhe entrega para mostrar
/// (medidas, texto, fonte real, contagem, calibração, gravação, luz).
pub struct AppContatoVisual {
    /// O desejo partilhado (a UI escreve, o loop lê — B2).
    estado: EstadoUi,
    /// Instante em que a janela nasceu (o splash dura 2,5 s).
    inicio: Instant,
    /// Textura da prévia (criada uma vez por tamanho — B4).
    textura: Option<egui::TextureHandle>,
    /// Tamanho da textura actual.
    textura_tamanho: (u32, u32),
    /// Quadro mais novo entregue por `mostrar_previa`, por subir.
    quadro_pendente: Option<Quadro>,
    /// Última subida de textura (para o intervalo mínimo da prévia).
    ultima_previa: Instant,
    /// Intervalo mínimo entre subidas de textura (ms; contingência B4).
    previa_intervalo_ms: u64,
    /// Medidas do último `escrever_status`.
    medidas: Medidas,
    /// Texto de estado do último `escrever_status`.
    texto_status: String,
    /// Fonte REAL em uso (o loop diz; o rótulo nunca mente — B5).
    fonte_real: Fonte,
    /// Câmara real em uso (índice; o loop diz — B5/B14).
    camera_real: u32,
    /// Segundos que restam na contagem (`None` = ainda sem medir).
    contagem_restante: Option<f64>,
    /// A contagem chegou a zero e o contato foi desligado.
    contagem_cortou: bool,
    /// O programa está calibrado (o loop diz).
    calibrado: bool,
    /// A gravação está ligada (o loop diz; a tecla R inverte-a).
    gravando: bool,
    /// Luz fraca no ambiente (o loop diz; só aviso — B11).
    luz_baixa: bool,
    /// Aviso de uma só vez para mostrar na secção Estado (ex.: a tecla
    /// M sem modelo — B18 — ou o botão de arquivo sem caminho).
    mensagem_aviso: Option<String>,
}

impl AppContatoVisual {
    /// Cria a aplicação (não abre a janela — isso é do `eframe::run_native`,
    /// chamado pelo `main.rs`). Enche o `EstadoUi` partilhado com o
    /// desejo inicial derivado da `Config`.
    pub fn nova(cfg: &Config, estado: EstadoUi) -> Self {
        let desejo = DesejoUi::da_config(cfg);
        *estado.lock().unwrap_or_else(|e| e.into_inner()) = desejo;
        AppContatoVisual {
            estado,
            inicio: Instant::now(),
            textura: None,
            textura_tamanho: (0, 0),
            quadro_pendente: None,
            ultima_previa: Instant::now(),
            previa_intervalo_ms: PREVIA_INTERVALO_MS_PADRAO,
            medidas: Medidas::default(),
            texto_status: String::new(),
            fonte_real: cfg.fonte_enum(),
            camera_real: cfg.camera,
            contagem_restante: None,
            contagem_cortou: false,
            calibrado: cfg.calibrado.is_some(),
            gravando: false,
            luz_baixa: false,
            mensagem_aviso: None,
        }
    }

    /// Mostra um quadro novo na prévia (o `mostrar_previa_bgr` do Python).
    /// Só guarda o quadro (com o intervalo mínimo da prévia, para não
    /// subir textura a mais de ~30 fps); a subida para a GPU acontece
    /// no `update`, na thread do egui. Uma textura por quadro, sem
    /// realocar a textura (B4): a `TextureHandle` é criada uma vez por
    /// tamanho e reutilizada com `set`.
    pub fn mostrar_previa(&mut self, quadro: &Quadro) {
        // Contingência do p90 (B4): se o quadro anterior foi há menos
        // do que o intervalo, este é descartado — o pendente é quase
        // tão novo e a prévia não pesa no loop.
        if self.quadro_pendente.is_some()
            && self.ultima_previa.elapsed().as_millis()
                < u128::from(self.previa_intervalo_ms)
        {
            return;
        }
        self.quadro_pendente = Some(quadro.clone());
    }

    /// Escreve o status (ms, estado, contato, trocas, calibrado, modo...)
    /// — o `escrever_status` do Python. O `texto` é a linha de estado
    /// que o loop já compõe (ex.: "corrigindo 70% [warp] | ..."); as
    /// medidas dão os números para os rótulos.
    pub fn escrever_status(&mut self, medidas: &Medidas, texto: &str) {
        self.medidas = *medidas;
        self.texto_status = texto.to_string();
    }

    /// Desenha o splash de 2,5 s (o `desenhar_splash` do Python).
    /// Devolve o quadro do splash: fundo escuro, moldura centrada e
    /// barra de progresso — o texto ("Contato Visual" + versão +
    /// "carregando o detector...") é desenhado pelo egui por cima, em
    /// `desenhar_splash_egui`, porque rasterizar letras em RGB24 à mão
    /// seria reinventar uma fonte. O `main` pode mostrar este quadro
    /// como primeira prévia antes de haver vídeo.
    pub fn splash(largura: u32, altura: u32) -> Quadro {
        let mut q = Quadro::novo(largura.max(1), altura.max(1));
        let (w, h) = (q.largura, q.altura);
        // Fundo escuro.
        for y in 0..h {
            for x in 0..w {
                let i = q.indice(x, y);
                q.rgb[i] = 18;
                q.rgb[i + 1] = 22;
                q.rgb[i + 2] = 30;
            }
        }
        // Moldura centrada (metade da largura, um terço da altura).
        let (mx0, mx1) = (w / 4, w - w / 4);
        let (my0, my1) = (h / 3, h - h / 3);
        for x in mx0..mx1 {
            for &y in &[my0, my1.saturating_sub(1)] {
                if y < h {
                    let i = q.indice(x, y);
                    q.rgb[i] = 90;
                    q.rgb[i + 1] = 110;
                    q.rgb[i + 2] = 140;
                }
            }
        }
        for y in my0..my1 {
            for &x in &[mx0, mx1.saturating_sub(1)] {
                if x < w {
                    let i = q.indice(x, y);
                    q.rgb[i] = 90;
                    q.rgb[i + 1] = 110;
                    q.rgb[i + 2] = 140;
                }
            }
        }
        // Barra de progresso (40% cheia) perto do fundo da moldura.
        let (bx0, bx1) = (mx0 + w / 20, mx1 - w / 20);
        let (by0, by1) = (my1.saturating_sub(h / 12).max(my0 + 1), my1.saturating_sub(2).max(my0 + 1));
        let meio = bx0 + (bx1 - bx0) * 2 / 5;
        for y in by0..by1.max(by0 + 1) {
            for x in bx0..bx1 {
                if x < w && y < h {
                    let i = q.indice(x, y);
                    if x < meio {
                        q.rgb[i] = 70;
                        q.rgb[i + 1] = 140;
                        q.rgb[i + 2] = 220;
                    } else {
                        q.rgb[i] = 50;
                        q.rgb[i + 1] = 60;
                        q.rgb[i + 2] = 75;
                    }
                }
            }
        }
        q
    }

    // -- setters chamados pelo loop (frente M) -----------------------

    /// A fonte REAL em uso (B5: o rótulo mostra a fonte real, não a
    /// pedida — quando a troca falha, o loop mantém a antiga e diz).
    pub fn definir_fonte_real(&mut self, fonte: Fonte, camera: u32) {
        self.fonte_real = fonte;
        self.camera_real = camera;
    }

    /// Segundos que restam na contagem + se o corte já aconteceu.
    /// É isto que desabilita o botão de estado e a tecla E (B12).
    pub fn atualizar_contagem(&mut self, restante: Option<f64>, cortou: bool) {
        self.contagem_restante = restante;
        self.contagem_cortou = cortou;
    }

    /// A gravação está ligada (para o rótulo do botão e a tecla R).
    pub fn definir_gravando(&mut self, gravando: bool) {
        self.gravando = gravando;
    }

    /// Luz fraca no ambiente (só aviso, não ajusta brilho — B11).
    pub fn definir_luz_baixa(&mut self, luz_baixa: bool) {
        self.luz_baixa = luz_baixa;
    }

    /// O programa está calibrado (rótulo da secção Calibração).
    pub fn definir_calibrado(&mut self, calibrado: bool) {
        self.calibrado = calibrado;
    }

    /// Intervalo mínimo da prévia em ms (contingência do p90, B4:
    /// 33 = ~30 fps, 66 = ~15 fps).
    pub fn definir_previa_intervalo_ms(&mut self, ms: u64) {
        self.previa_intervalo_ms = ms;
    }

    /// A contagem 5:00 está a correr (botão, checkbox G e teclas E/G
    /// desabilitados — B12).
    pub fn em_contagem(&self) -> bool {
        matches!(self.contagem_restante, Some(r) if r > 0.0) && !self.contagem_cortou
    }

    // -- acesso ao desejo partilhado (B2) ---------------------------

    fn travar(&self) -> MutexGuard<'_, DesejoUi> {
        self.estado.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Cópia do desejo (o loop do Python fazia `ler()` com trava; o
    /// custo é de microssegundos — a estrutura só tem números e
    /// duas ou três strings curtas).
    fn ler_desejo(&self) -> DesejoUi {
        self.travar().clone()
    }

    /// Escreve de volta SÓ os campos persistentes (nunca os pedidos
    /// de uma só vez — ver `DesejoUi::escrever_persistente`).
    fn escrever_desejo(&self, novo: &DesejoUi) {
        let mut d = self.travar();
        novo.escrever_persistente(&mut d);
    }

    /// Pedidos de uma só vez (trancam o mutex e tocam só no campo).
    fn pedir_calibrar(&self) {
        self.travar().calibrar = true;
    }
    fn pedir_apagar_calibracao(&self) {
        self.travar().apagar_calibracao = true;
    }
    fn pedir_sair(&self) {
        self.travar().sair = true;
    }
    fn pedir_gravar(&self, ligar: bool) {
        self.travar().gravar = Some(ligar);
    }
    fn pedir_troca_fonte(&self, alvo: String) {
        self.travar().trocar_fonte = Some(alvo);
    }
    fn pedir_perfil(&self, nome: String) {
        self.travar().perfil = Some(nome);
    }

    // -- teclas (SÓ aqui — B2) ---------------------------------------

    /// Teclas de atalho (as do `main` do Python, 2949–3055). O loop
    /// NÃO trata teclas. Teclas de texto dentro de um campo de texto
    /// não viram atalho (o `update` nem chama isto quando o egui está
    /// a receber texto — o equivalente ao `_ao_teclar` do Python, que
    /// ignorava teclas dentro de Entry/Spinbox).
    ///
    /// Mapa (o dele onde existe, ver a auditoria A44/A52):
    /// G liga/desliga · C calibra · R grava/para · K apaga calibração ·
    /// +/= e − força ±0,05 · L cicla o perfil · M "meu modelo" (B18) ·
    /// V cicla o modo · H reflexo · O oclusão · B/A aviso de pouca luz ·
    /// T temporizar · I cicla a lente · D/X tela dividida · S traz a
    /// janela para frente · E cicla o estado (BLOQUEADA na contagem —
    /// B12) · N contorno · Q/Esc sair.
    fn tratar_teclas(&mut self, ctx: &egui::Context, desejo: &mut DesejoUi) {
        const TECLAS: &[egui::Key] = &[
            egui::Key::G,
            egui::Key::C,
            egui::Key::R,
            egui::Key::K,
            egui::Key::Plus,
            egui::Key::Equals,
            egui::Key::Minus,
            egui::Key::L,
            egui::Key::M,
            egui::Key::V,
            egui::Key::H,
            egui::Key::O,
            egui::Key::B,
            egui::Key::A,
            egui::Key::T,
            egui::Key::I,
            egui::Key::D,
            egui::Key::X,
            egui::Key::S,
            egui::Key::E,
            egui::Key::N,
            egui::Key::Q,
            egui::Key::Escape,
        ];
        let premidas: Vec<egui::Key> =
            ctx.input(|i| TECLAS.iter().copied().filter(|k| i.key_pressed(*k)).collect());
        for tecla in premidas {
            match tecla {
                egui::Key::Q | egui::Key::Escape => self.pedir_sair(),
                egui::Key::G => {
                    // B12: bloqueada durante a contagem, como o checkbox
                    // (decisão do Silvio ~21:05 — o G a funcionar na
                    // contagem não é importante, retira-se).
                    if !self.em_contagem() {
                        // Liga/desliga o contato (o checkbox "Contato
                        // ligado"): Não → Semi; Semi/Full → Não.
                        desejo.estado_contato =
                            if desejo.estado_contato == EstadoContato::Nao {
                                EstadoContato::Semi
                            } else {
                                EstadoContato::Nao
                            };
                        desejo.ligado = desejo.estado_contato != EstadoContato::Nao;
                    }
                }
                egui::Key::C => self.pedir_calibrar(),
                egui::Key::R => self.pedir_gravar(!self.gravando),
                egui::Key::K => self.pedir_apagar_calibracao(),
                egui::Key::Plus | egui::Key::Equals => {
                    desejo.forca = (desejo.forca + 0.05).min(1.0);
                }
                egui::Key::Minus => {
                    desejo.forca = (desejo.forca - 0.05).max(0.0);
                }
                egui::Key::L => {
                    // Cicla o perfil (normal → amplo → nvidia →
                    // nvidia-20-30 → normal, o `list(PERFIS)` do Python).
                    let nomes: Vec<&str> = PERFIS.iter().map(|(n, _)| *n).collect();
                    let atual = nomes
                        .iter()
                        .position(|n| *n == desejo.perfil_ativo)
                        .unwrap_or(0);
                    let prox = nomes[(atual + 1) % nomes.len()];
                    desejo.perfil_ativo = prox.to_string();
                    self.pedir_perfil(prox.to_string());
                }
                egui::Key::M => {
                    // B18: não há "meu modelo" neste programa (o
                    // `modelos/meu_modelo.onnx` do Python não existe
                    // aqui) — avisar em vez de calar.
                    self.mensagem_aviso = Some(
                        "Meu modelo não encontrado — a tecla M não muda nada (B18)."
                            .to_string(),
                    );
                }
                egui::Key::V => {
                    let i = MODOS_ORDEM
                        .iter()
                        .position(|m| *m == desejo.modo)
                        .unwrap_or(0);
                    desejo.modo = MODOS_ORDEM[(i + 1) % MODOS_ORDEM.len()];
                }
                egui::Key::H => desejo.proteger_reflexo = !desejo.proteger_reflexo,
                egui::Key::O => desejo.oclusao = !desejo.oclusao,
                egui::Key::B | egui::Key::A => desejo.brilho_auto = !desejo.brilho_auto,
                egui::Key::T => desejo.temporizar_contato = !desejo.temporizar_contato,
                egui::Key::I => {
                    let i = LENTES_ORDEM
                        .iter()
                        .position(|l| *l == desejo.cor_iris)
                        .unwrap_or(0);
                    desejo.cor_iris = LENTES_ORDEM[(i + 1) % LENTES_ORDEM.len()];
                }
                egui::Key::D | egui::Key::X => {
                    desejo.tela_dividida = !desejo.tela_dividida;
                }
                egui::Key::S => {
                    // O dele usa `s` para o painel de configurações;
                    // aqui a janela JÁ é o programa inteiro — o `s`
                    // só a traz para frente (o `mostrar` do Python).
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                egui::Key::E => {
                    // B12: durante a contagem o estado não cicla
                    // (como o botão, que fica desabilitado).
                    if !self.em_contagem() {
                        desejo.estado_contato = proximo_estado(desejo.estado_contato);
                        desejo.ligado = desejo.estado_contato != EstadoContato::Nao;
                    }
                }
                egui::Key::N => desejo.contorno_rosto = !desejo.contorno_rosto,
                _ => {}
            }
        }
    }

    // -- desenho ------------------------------------------------------

    /// Sobe o quadro pendente para a textura (uma textura por quadro;
    /// a `TextureHandle` só é recriada quando o tamanho muda — B4).
    fn enviar_textura(&mut self, ctx: &egui::Context) {
        let Some(quadro) = self.quadro_pendente.take() else {
            return;
        };
        let imagem = egui::ColorImage::from_rgb(
            [quadro.largura as usize, quadro.altura as usize],
            &quadro.rgb,
        );
        let tamanho = (quadro.largura, quadro.altura);
        match &mut self.textura {
            Some(t) if self.textura_tamanho == tamanho => {
                t.set(imagem, egui::TextureOptions::default());
            }
            _ => {
                self.textura =
                    Some(ctx.load_texture("previa", imagem, egui::TextureOptions::default()));
                self.textura_tamanho = tamanho;
            }
        }
        self.ultima_previa = Instant::now();
    }

    /// O splash de 2,5 s: "Contato Visual" + versão +
    /// "carregando o detector..." (a janela nasce antes do modelo).
    /// (egui 0.38: `Panel::show` recebe `&mut Ui`, não `&Context`.)
    fn desenhar_splash_egui(&self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() / 3.0);
                ui.heading("Contato Visual");
                ui.label(format!("versão {}", env!("CARGO_PKG_VERSION")));
                ui.add_space(12.0);
                ui.label("carregando o detector...");
            });
        });
    }

    /// A prévia (centro da janela): o vídeo, ou o aviso quando a
    /// prévia está desligada / ainda não há quadro. Com a tela
    /// dividida, os rótulos "real" | "efeito" vão nos cantos de cima
    /// da imagem, com fundo escuro — e o texto de estado vive no
    /// painel, nunca por cima da prévia (B7: sem sobreposição).
    fn desenhar_previa(&self, ui: &mut egui::Ui, desejo: &DesejoUi) {
        if !desejo.mostrar_previa {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2.0 - 10.0).max(0.0));
                ui.label("prévia desligada");
            });
            return;
        }
        let Some(textura) = &self.textura else {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2.0 - 20.0).max(0.0));
                ui.label("Contato Visual");
                ui.label("carregando o detector...");
            });
            return;
        };
        let (w, h) = (self.textura_tamanho.0 as f32, self.textura_tamanho.1 as f32);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let disp = ui.available_size();
        let escala = (disp.x / w).min(disp.y / h);
        let tamanho = egui::vec2(w * escala, h * escala);
        let resp = ui
            .with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.add(egui::Image::new((textura.id(), tamanho)))
            })
            .inner;
        // B7: rótulos da tela dividida nos cantos de cima da imagem.
        if desejo.tela_dividida {
            let p = ui.painter();
            let fundo = egui::Color32::from_black_alpha(140);
            let letra = egui::FontId::proportional(14.0);
            let r = resp.rect;
            for (texto, canto) in [
                ("real", egui::Align2::LEFT_TOP),
                ("efeito", egui::Align2::RIGHT_TOP),
            ] {
                let pos = match canto {
                    egui::Align2::LEFT_TOP => r.left_top() + egui::vec2(8.0, 6.0),
                    _ => r.right_top() + egui::vec2(-8.0, 6.0),
                };
                let galley = p.layout_no_wrap(
                    texto.to_string(),
                    letra.clone(),
                    egui::Color32::WHITE,
                );
                let fundo_rect = match canto {
                    egui::Align2::LEFT_TOP => egui::Rect::from_min_size(
                        pos - egui::vec2(4.0, 2.0),
                        galley.size() + egui::vec2(8.0, 4.0),
                    ),
                    _ => egui::Rect::from_min_size(
                        pos - egui::vec2(galley.size().x + 4.0, 2.0),
                        galley.size() + egui::vec2(8.0, 4.0),
                    ),
                };
                p.rect_filled(fundo_rect, 2.0, fundo);
                p.text(pos, canto, texto, letra.clone(), egui::Color32::WHITE);
            }
        }
    }

    /// O painel Settings, na ordem DELE (ver o topo do ficheiro).
    /// Cada secção é um cabeçalho aberto por padrão, como os
    /// `LabelFrame` do Python.
    fn desenhar_painel(&mut self, ui: &mut egui::Ui, desejo: &mut DesejoUi) {
        // --- Fonte de vídeo (v0.8, A67) ---
        egui::CollapsingHeader::new("Fonte de vídeo")
            .default_open(true)
            .show(ui, |ui| {
                if ui
                    .radio_value(&mut desejo.fonte, "webcam".to_string(), "Webcam (ao vivo)")
                    .changed()
                {
                    self.pedir_troca_fonte("webcam".to_string());
                }
                if ui
                    .radio_value(&mut desejo.fonte, "arquivo".to_string(), "Arquivo de vídeo")
                    .changed()
                    && !desejo.arquivo_video.trim().is_empty()
                {
                    self.pedir_troca_fonte(format!("arquivo:{}", desejo.arquivo_video.trim()));
                }
                ui.text_edit_singleline(&mut desejo.arquivo_video);
                if ui.button("Abrir arquivo de vídeo...").clicked() {
                    // B16: o diálogo nativo só existe no Windows (E8)
                    // — sem dependência de diálogo neste crate, o botão
                    // usa o caminho digitado no campo acima.
                    if desejo.arquivo_video.trim().is_empty() {
                        self.mensagem_aviso = Some(
                            "Digite o caminho do vídeo no campo acima — o diálogo de \
                             arquivo só existe no Windows (E8)."
                                .to_string(),
                        );
                    } else {
                        desejo.fonte = "arquivo".to_string();
                        self.pedir_troca_fonte(format!(
                            "arquivo:{}",
                            desejo.arquivo_video.trim()
                        ));
                    }
                }
            });

        // --- Cor da íris (lentes) (v0.8, A67; tecla I) ---
        egui::CollapsingHeader::new("Cor da íris (lentes)")
            .default_open(true)
            .show(ui, |ui| {
                ui.radio_value(&mut desejo.cor_iris, Lente::Real, "Real (a minha) (I)");
                ui.radio_value(&mut desejo.cor_iris, Lente::Marrom, "Marrom (lente 1) (I)");
                ui.radio_value(&mut desejo.cor_iris, Lente::Verde, "Verde (lente 2) (I)");
                ui.radio_value(&mut desejo.cor_iris, Lente::Azul, "Azul (lente 3) (I)");
                ui.radio_value(&mut desejo.cor_iris, Lente::Cinza, "Cinza (lente 4) (I)");
            });

        // --- Brilho dos olhos (overlay): 3 sliders + aviso (A38) ---
        egui::CollapsingHeader::new("Brilho dos olhos (overlay)")
            .default_open(true)
            .show(ui, |ui| {
                ui.add(egui::Slider::new(&mut desejo.brilho_iris, 0.5..=1.5).text("Íris"));
                ui.add(egui::Slider::new(&mut desejo.brilho_pupila, 0.5..=1.5).text("Pupila"));
                ui.add(egui::Slider::new(&mut desejo.brilho_esclera, 0.5..=1.5).text("Esclera"));
                ui.checkbox(&mut desejo.brilho_auto, "Aviso de pouca luz (B)");
                ui.label("O aviso só avisa — os sliders são manuais.");
                if self.luz_baixa && desejo.brilho_auto {
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 120, 40),
                        "Pouca luz no ambiente — acenda mais luz.",
                    );
                }
            });

        // --- Resolução (A46) ---
        egui::CollapsingHeader::new("Resolução")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Filtro (vale na próxima abertura):");
                egui::ComboBox::from_id_salt("resolucao")
                    .selected_text(match desejo.resolucao {
                        Resolucao::Nenhum => "Padrão (640x480)",
                        Resolucao::Baixa => "Baixa — 2 MP (1920x1080)",
                        Resolucao::Media => "Média — 3 MP (2048x1536)",
                        Resolucao::Alta => "Alta — 4,1 MP (2560x1600)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut desejo.resolucao,
                            Resolucao::Nenhum,
                            "Padrão (640x480)",
                        );
                        ui.selectable_value(
                            &mut desejo.resolucao,
                            Resolucao::Baixa,
                            "Baixa — 2 MP (1920x1080)",
                        );
                        ui.selectable_value(
                            &mut desejo.resolucao,
                            Resolucao::Media,
                            "Média — 3 MP (2048x1536)",
                        );
                        ui.selectable_value(
                            &mut desejo.resolucao,
                            Resolucao::Alta,
                            "Alta — 4,1 MP (2560x1600)",
                        );
                    });
                // Indicador de baixa resolução (o
                // `aviso_baixa_resolucao` do Python).
                if desejo.resolucao == Resolucao::Baixa {
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 120, 40),
                        "Resolução baixa (filtro 2 MP).",
                    );
                }
            });

        // --- Tela dividida (v0.8, A67; teclas D/X) ---
        egui::CollapsingHeader::new("Tela dividida")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(
                    &mut desejo.tela_dividida,
                    "Real | efeito — para calibrar (D)",
                );
            });

        // --- Contorno do rosto (v0.9, A75; tecla N) ---
        egui::CollapsingHeader::new("Contorno do rosto")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut desejo.contorno_rosto, "Mostrar contorno do rosto (N)");
            });

        // --- Contato (v0.9, A72/A40/A73) ---
        egui::CollapsingHeader::new("Contato")
            .default_open(true)
            .show(ui, |ui| {
                // Checkbox "Contato ligado (G)": Não ↔ Semi. BLOQUEADO
                // durante a contagem 5:00 (B12 — decisão do Silvio
                // ~21:05: o G a funcionar na contagem não é importante,
                // retira-se; o comportamento antigo pausava a contagem,
                // como no Python). O checkbox FICA — só não mexe
                // enquanto a contagem corre, como o botão e a tecla E.
                let contando = self.em_contagem();
                let mut ligado = desejo.estado_contato != EstadoContato::Nao;
                if ui
                    .add_enabled(!contando, egui::Checkbox::new(&mut ligado, "Contato ligado (G)"))
                    .changed()
                {
                    desejo.estado_contato = if ligado {
                        EstadoContato::Semi
                    } else {
                        EstadoContato::Nao
                    };
                    desejo.ligado = ligado;
                }
                // Botão de estado, desabilitado durante a contagem
                // (o dele esconde o botão; B12).
                let rotulo = format!(
                    "Estado do contato: {} (E)",
                    nome_estado(desejo.estado_contato)
                );
                if ui.add_enabled(!contando, egui::Button::new(rotulo)).clicked() {
                    desejo.estado_contato = proximo_estado(desejo.estado_contato);
                    desejo.ligado = desejo.estado_contato != EstadoContato::Nao;
                }
                // Visor da contagem MM:SS, junto do botão (como o
                // `countdownText` dele, na tela principal).
                match (self.contagem_restante, self.contagem_cortou) {
                    (_, true) => {
                        ui.label("contagem 00:00 — contato desligado");
                    }
                    (Some(r), false) => {
                        ui.label(format!("contagem {}", contagem_mmss(r)));
                    }
                    (None, false) => {}
                }
                ui.label("Modo:");
                ui.radio_value(&mut desejo.modo, Modo::Warp, "Warp (modelo) (V)");
                ui.radio_value(&mut desejo.modo, Modo::Geometrico, "Geométrico (leve) (V)");
                ui.radio_value(&mut desejo.modo, Modo::Overlay, "Overlay (olhos AR) (V)");
                ui.radio_value(
                    &mut desejo.modo,
                    Modo::TransplanteIris,
                    "Transplante de íris (V)",
                );
                ui.radio_value(&mut desejo.modo, Modo::Desligado, "Desligado (V)");
                // Perfil (B8: abre a mostrar o perfil ativo).
                ui.label("Perfil de alcance (L):");
                let antes = desejo.perfil_ativo.clone();
                egui::ComboBox::from_id_salt("perfil")
                    .selected_text(desejo.perfil_ativo.clone())
                    .show_ui(ui, |ui| {
                        for (nome, _) in PERFIS {
                            ui.selectable_value(
                                &mut desejo.perfil_ativo,
                                nome.to_string(),
                                nome,
                            );
                        }
                    });
                if desejo.perfil_ativo != antes {
                    let nome = desejo.perfil_ativo.clone();
                    self.pedir_perfil(nome);
                }
                ui.label("Força do contato:");
                let mut pct = desejo.forca * 100.0;
                ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).suffix("%"));
                desejo.forca = (pct / 100.0).clamp(0.0, 1.0);
            });

        // --- Temporização do contato ---
        egui::CollapsingHeader::new("Temporização do contato")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(
                    &mut desejo.temporizar_contato,
                    "Temporizar contato (T) — faz e desfaz",
                );
                ui.checkbox(
                    &mut desejo.temporizar_aleatorio,
                    "Tempos aleatórios (5–10 s / 3–5 s)",
                );
                ui.horizontal(|ui| {
                    ui.label("Em contato (s):");
                    ui.add_enabled(
                        !desejo.temporizar_aleatorio,
                        egui::DragValue::new(&mut desejo.tempo_contato)
                            .range(1.0..=10.0)
                            .speed(0.1),
                    );
                    ui.label("Pausa (s):");
                    ui.add_enabled(
                        !desejo.temporizar_aleatorio,
                        egui::DragValue::new(&mut desejo.tempo_pausa)
                            .range(0.5..=5.0)
                            .speed(0.1),
                    );
                });
            });

        // --- Calibração ---
        egui::CollapsingHeader::new("Calibração")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Calibrar (C)").clicked() {
                        self.pedir_calibrar();
                    }
                    if ui.button("Apagar calibração (K)").clicked() {
                        self.pedir_apagar_calibracao();
                    }
                });
                ui.label(if self.calibrado {
                    "Calibrado"
                } else {
                    "SEM calibrar (C)"
                });
            });

        // --- Proteções ---
        egui::CollapsingHeader::new("Proteções")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut desejo.proteger_reflexo, "Proteger reflexo (H)");
                ui.checkbox(&mut desejo.oclusao, "Guarda de oclusão (O)");
            });

        // --- Câmera (v0.8, A67; B6) ---
        egui::CollapsingHeader::new("Câmera")
            .default_open(true)
            .show(ui, |ui| {
                let em_arquivo = desejo.fonte == "arquivo";
                ui.horizontal(|ui| {
                    for i in 0..4u32 {
                        // B6: em modo arquivo os botões não fazem nada
                        // (não reiniciar o vídeo do começo).
                        if ui
                            .add_enabled(!em_arquivo, egui::Button::new(format!("Câmera {i}")))
                            .clicked()
                        {
                            desejo.camera = i;
                            self.pedir_troca_fonte("webcam".to_string());
                        }
                    }
                });
                // B5: o rótulo mostra a fonte REAL (a que o loop diz).
                let fonte_real = match &self.fonte_real {
                    Fonte::Webcam(_) => "webcam".to_string(),
                    Fonte::Arquivo(c) => format!("arquivo ({c})"),
                };
                ui.label(format!(
                    "Câmera atual: {}  |  fonte: {}",
                    self.camera_real, fonte_real
                ));
            });

        // --- Câmera virtual (v1.1) ---
        egui::CollapsingHeader::new("Câmera virtual")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Backend (reabre a câmera virtual):");
                egui::ComboBox::from_id_salt("backend_virtual")
                    .selected_text(desejo.camera_virtual_backend.clone())
                    .show_ui(ui, |ui| {
                        for nome in ["auto", "obs", "unitycapture"] {
                            ui.selectable_value(
                                &mut desejo.camera_virtual_backend,
                                nome.to_string(),
                                nome,
                            );
                        }
                    });
                ui.label("Nome do dispositivo (vazio = o primeiro):");
                let mut nome = desejo.camera_virtual_nome.clone().unwrap_or_default();
                if ui.text_edit_singleline(&mut nome).changed() {
                    desejo.camera_virtual_nome = if nome.trim().is_empty() {
                        None
                    } else {
                        Some(nome)
                    };
                }
                ui.label(
                    "“unitycapture” usa a nossa câmera “Contato Visual Virtual Camera” \
                     quando instalada; sem ela, o programa segue só com a prévia.",
                );
            });

        // --- Centro e olhar para baixo (v0.8, A67) ---
        egui::CollapsingHeader::new("Centro e olhar para baixo")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut desejo.mensagem_centro, "Aviso “centralize o rosto”");
                ui.checkbox(
                    &mut desejo.expandir_baixo,
                    "Expandir o olho ao olhar para baixo",
                );
            });

        // --- Prévia e saída (v0.7, A61) ---
        egui::CollapsingHeader::new("Prévia e saída")
            .default_open(true)
            .show(ui, |ui| {
                ui.checkbox(&mut desejo.mostrar_previa, "Mostrar prévia");
                let rotulo_gravar = if self.gravando {
                    "Parar gravação (R)"
                } else {
                    "Gravar (R)"
                };
                if ui.button(rotulo_gravar).clicked() {
                    self.pedir_gravar(!self.gravando);
                }
                if ui.button("Sair (Q)").clicked() {
                    self.pedir_sair();
                }
            });

        // --- Estado ---
        egui::CollapsingHeader::new("Estado")
            .default_open(true)
            .show(ui, |ui| {
                ui.label(format!(
                    "{:.0} ms/quadro (média {:.0}, p90 {:.0})",
                    self.medidas.ms_quadro, self.medidas.ms_media, self.medidas.ms_p90
                ));
                ui.label(format!(
                    "{} quadros, {} com rosto",
                    self.medidas.quadros, self.medidas.detectados
                ));
                if !self.texto_status.is_empty() {
                    ui.label(self.texto_status.clone());
                }
                ui.label(format!(
                    "modo {}  |  estado {}",
                    match desejo.modo {
                        Modo::Warp => "warp",
                        Modo::Geometrico => "geometric",
                        Modo::Overlay => "overlay",
                        Modo::TransplanteIris => "transplante",
                        Modo::Desligado => "desligado",
                    },
                    nome_estado(desejo.estado_contato)
                ));
                if let Some(aviso) = &self.mensagem_aviso {
                    ui.colored_label(egui::Color32::from_rgb(220, 120, 40), aviso.clone());
                }
                ui.label("Fechar esta janela encerra o programa.");
            });
    }
}

impl eframe::App for AppContatoVisual {
    /// Um quadro do egui: teclas → splash (2,5 s) → prévia + painel.
    /// Nunca bloqueia à espera de quadro ou de modelo; pede
    /// `request_repaint` a cada quadro (programa de vídeo).
    /// (eframe 0.38: o método do trait é `ui(&mut Ui, &mut Frame)`,
    /// não `update(&Context, &mut Frame)`; `egui::SidePanel` não
    /// existe — é `egui::Panel::right` + `exact_size`.)
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // `Context` próprio (clone barato, Arc interno): evita o
        // conflito de empréstimo entre `ui` (`&mut`) e o `ctx` usado
        // pelo resto do corpo.
        let ctx = ui.ctx().clone();

        // B16: fechar pelo X encerra o programa (o loop lê `sair`).
        if ctx.input(|i| i.viewport().close_requested()) {
            self.pedir_sair();
        }

        let mut desejo = self.ler_desejo();

        // Teclas SÓ aqui (B2). Dentro de um campo de texto a tecla é
        // texto, não atalho (o `_ao_teclar` do Python).
        if !ctx.egui_wants_keyboard_input() {
            self.tratar_teclas(&ctx, &mut desejo);
        }

        // Q / Esc / X / botão Sair pediram para sair: fechar a janela.
        // (Antes do splash, para o Q valer também nos 2,5 s iniciais.)
        if self.travar().sair {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Splash 2,5 s ao abrir (a janela nasce antes do modelo).
        if self.inicio.elapsed() < SPLASH_DURACAO {
            self.desenhar_splash_egui(ui);
            self.escrever_desejo(&desejo);
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }

        // Uma textura por quadro, sem realocar (B4).
        self.enviar_textura(&ctx);

        // Janela única: vídeo à esquerda, painel Settings à direita.
        egui::Panel::right("painel_settings")
            .exact_size(360.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.desenhar_painel(ui, &mut desejo);
                });
            });
        egui::CentralPanel::default().show(ui, |ui| {
            self.desenhar_previa(ui, &desejo);
        });

        self.escrever_desejo(&desejo);

        ctx.request_repaint();
    }
}
