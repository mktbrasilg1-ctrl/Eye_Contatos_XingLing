//! Câmera virtual — o `abrir_virtual` do Python, com o `virtualcam`.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `abrir_virtual` (2069–2109), `camera_virtual_backend` /
//!   `camera_virtual_nome` (configuração).
//! - Pesquisa: `teste-02/indicadores/PESQUISA_CAMERA_VIRTUAL.md` e a
//!   pasta `teste-02/camera-virtual/` (pacote UnityCapture, MIT, com
//!   CLSIDs próprios e o nome "Contato Visual Virtual Camera").
//!
//! ESTADO ATUAL (2026-12-06):
//! - O backend UnityCapture NÃO está implementado em Rust: o caminho é
//!   FFI para a DLL do pacote `teste-02/camera-virtual/` (trabalho
//!   separado). Pedir `unitycapture` devolve erro a explicar isso.
//! - O backend por agora é o `obs` (o mesmo mecanismo do pyvirtualcam
//!   no Python) e a câmera virtual fica DESLIGADA por padrão neste
//!   servidor.
//! - O código aqui é escrito de forma que o backend troque sem tocar
//!   no resto do programa (o `main.rs` só vê `CameraVirtual`).
//! - As opções de backend estão documentadas em
//!   `teste-03/CAMERA_VIRTUAL_LICENCA.md`.
//!
//! DOIS FACTOS APURADOS NESTA FRENTE (verificados no docs.rs do
//! `virtualcam` 1.0.0, 2026-12-05 — ver CAMERA_VIRTUAL_LICENCA.md §2):
//! 1. O crate NÃO tem backend UnityCapture (`BackendKind` só tem
//!    `Auto | MediaFoundation | Obs | V4l2`). O backend `unitycapture`
//!    da configuração NÃO pode ser aberto por este crate: `abrir`
//!    devolve erro a explicar isso (o caminho UnityCapture é FFI
//!    para a DLL, trabalho separado, opção C do documento).
//! 2. O `Auto` do crate, no Windows 11, prefere a VCam MediaFoundation
//!    própria dele (que exige registar a `VCamSource.dll` com admin).
//!    `Auto` resolve aqui para `Obs` — o mecanismo do Python — e nunca
//!    para a VCam do crate.
//!
//! BURACOS QUE ESTA FRENTE RESOLVE (BURACOS_V12.md):
//! - **B13 (COSMÉTICO):** a mensagem da câmera virtual enganava no Linux
//!   ("câmera virtual ativa" sem ela estar; e mandava instalar o OBS
//!   quando a correção era o `v4l2loopback`). A mensagem TEM de refletir
//!   o estado REAL do backend: `mensagem_estado` nunca diz "ativa" sem
//!   a câmera estar aberta, e a orientação é por plataforma.
//! - **B15 (NÃO TESTÁVEL AQUI):** câmera virtual ao vivo (OBS /
//!   UnityCapture) — só no PC do Tony (E8). Neste servidor, documentar
//!   como NÃO TESTADO, sem fingir que testou.
//!
//! REGRAS: a câmera virtual recebe o quadro COM o efeito (não a webcam
//! crua), na resolução de trabalho; nunca bloquear o loop (se o envio
//! falhar, registar e continuar — o programa não pode morrer por causa
//! da câmera virtual). Por isso `enviar` nunca chama
//! `sleep_until_next_frame()` do crate (que esperaria pelo ritmo de
//! 30 fps): o ritmo é do loop principal, não da câmera virtual.

use crate::config::Config;
use crate::tipos::Quadro;

/// Quadros por segundo da câmera virtual (o `fps=30` do Python).
pub const FPS_VIRTUAL: f64 = 30.0;

/// Nome amigável da nossa câmera virtual (o mesmo do pacote
/// `teste-02/camera-virtual/` — só vale quando o filtro UnityCapture
/// nosso estiver instalado; sem nome, o backend usa o primeiro
/// dispositivo disponível).
pub const NOME_VIRTUAL: &str = "Contato Visual Virtual Camera";

/// Backend da câmera virtual (o `camera_virtual_backend` do Python).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendVirtual {
    /// Tenta os backends na ordem (o "auto" do pyvirtualcam).
    Auto,
    /// Fila OBS (o mecanismo do pyvirtualcam / do crate `virtualcam`).
    Obs,
    /// A nossa, UnityCapture (MIT) — só depois do teste ao vivo (E7).
    UnityCapture,
}

impl BackendVirtual {
    /// Lê o backend da configuração (`"auto" | "obs" | "unitycapture"`).
    /// Desconhecido devolve erro a listar os válidos (o Python faz o
    /// mesmo: `backend 'x' nao existe nesta plataforma`).
    pub fn de_config(texto: &str) -> Result<Self, Box<dyn std::error::Error>> {
        match texto.trim().to_ascii_lowercase().as_str() {
            "auto" | "" => Ok(BackendVirtual::Auto),
            "obs" => Ok(BackendVirtual::Obs),
            "unitycapture" | "unity_capture" | "unity-capture" => {
                Ok(BackendVirtual::UnityCapture)
            }
            outro => Err(Box::from(format!(
                "backend '{outro}' desconhecido (válidos: auto, obs, unitycapture)"
            ))),
        }
    }

    /// Nome do backend, como na configuração (para as mensagens).
    pub fn nome(&self) -> &'static str {
        match self {
            BackendVirtual::Auto => "auto",
            BackendVirtual::Obs => "obs",
            BackendVirtual::UnityCapture => "unitycapture",
        }
    }
}

/// Uma câmera virtual aberta.
pub struct CameraVirtual {
    /// Nome do dispositivo ("Contato Visual Virtual Camera" quando a
    /// nossa estiver instalada; `None` = o primeiro disponível).
    pub nome: Option<String>,
    /// O backend está realmente ativo?
    pub ativa: bool,
    /// Backend pedido (o que a mensagem de estado mostra).
    backend: BackendVirtual,
    /// Resolução de trabalho com que a câmera foi aberta.
    largura: u32,
    altura: u32,
    /// Quadros enviados com sucesso desde a abertura.
    quadros_enviados: u64,
    /// Falhas seguidas no envio (zera a cada envio com sucesso).
    falhas_consecutivas: u32,
    /// Último erro de envio (para a mensagem de estado).
    ultimo_erro: Option<String>,
    /// Porque é que a câmera está desligada/indisponível (`None` =
    /// desligada por opção, sem erro).
    motivo_indisponivel: Option<String>,
    /// A câmera do crate — só existe no Windows (o crate compila no
    /// Linux, mas neste servidor a câmera virtual fica desligada).
    #[cfg(target_os = "windows")]
    camera: Option<virtualcam::Camera>,
}

impl CameraVirtual {
    /// Abre a câmera virtual (ou devolve o erro sem matar o programa).
    /// `backend` e `nome` vêm da configuração; a resolução é a de
    /// trabalho (`resolucao` da configuração, 640x480 por padrão).
    /// O Python devolve `None` quando falha e segue só com a prévia;
    /// aqui o `Err` faz o mesmo papel — quem chama regista a mensagem
    /// (`mensagem_estado` do erro, via `desligada`) e continua.
    pub fn abrir(cfg: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let backend = BackendVirtual::de_config(&cfg.camera_virtual_backend)?;
        let (largura, altura) =
            crate::webcam::tamanho_resolucao(cfg.resolucao).unwrap_or((640, 480));
        let nome = cfg.camera_virtual_nome.clone();

        // O crate `virtualcam` 1.0.0 NÃO tem backend UnityCapture
        // (BackendKind = Auto | MediaFoundation | Obs | V4l2). Pedir
        // `unitycapture` aqui não é "tentar e falhar no build": é erro
        // directo, a explicar que esse caminho é FFI para a DLL do
        // pacote `teste-02/camera-virtual/` e ainda não existe em Rust.
        if backend == BackendVirtual::UnityCapture {
            return Err(Box::from(
                "backend 'unitycapture' indisponível: o crate virtualcam 1.0.0 \
                não tem backend UnityCapture (só auto/mediafoundation/obs/v4l2); \
                o caminho UnityCapture é FFI para a DLL do pacote \
                teste-02/camera-virtual/ e ainda não está implementado — \
                o backend por agora é o OBS.",
            ));
        }

        Self::abrir_plataforma(nome, backend, largura, altura)
    }

    /// Uma câmera virtual DESLIGADA (para o `main` guardar quando
    /// `abrir` falha ou quando a câmera está desligada por opção).
    /// `enviar` nela é um no-op e `mensagem_estado` diz a verdade.
    pub fn desligada(
        backend: BackendVirtual,
        nome: Option<String>,
        motivo: Option<String>,
    ) -> Self {
        CameraVirtual {
            nome,
            ativa: false,
            backend,
            largura: 0,
            altura: 0,
            quadros_enviados: 0,
            falhas_consecutivas: 0,
            ultimo_erro: None,
            motivo_indisponivel: motivo,
            #[cfg(target_os = "windows")]
            camera: None,
        }
    }

    /// Backend pedido.
    pub fn backend(&self) -> BackendVirtual {
        self.backend
    }

    /// Resolução com que a câmera foi aberta (0x0 se desligada).
    pub fn tamanho(&self) -> (u32, u32) {
        (self.largura, self.altura)
    }

    /// Quadros enviados com sucesso desde a abertura.
    pub fn quadros_enviados(&self) -> u64 {
        self.quadros_enviados
    }

    /// Falhas seguidas no envio (0 = o último envio correu bem).
    pub fn falhas_consecutivas(&self) -> u32 {
        self.falhas_consecutivas
    }

    /// Último erro de envio, se houver.
    pub fn ultimo_erro(&self) -> Option<&str> {
        self.ultimo_erro.as_deref()
    }

    /// Envia um quadro COM o efeito para a câmera virtual.
    /// Nunca bloqueia o loop: não espera pelo ritmo de 30 fps (o ritmo
    /// é do loop principal) e não aloca — envia o `rgb` do quadro tal
    /// como está (RGB24, o formato interno do programa e o formato de
    /// entrada do crate; o backend OBS converte para NV12 lá dentro).
    /// Se falhar, devolve o erro e o chamador regista e continua.
    /// Se a câmera está desligada, não faz nada (`Ok`) — o programa
    /// segue só com a prévia, como o Python sem câmera virtual.
    /// O quadro TEM de ter a resolução de trabalho com que a câmera foi
    /// aberta; outro tamanho é erro (nunca enviar um buffer com o
    /// tamanho errado para o backend).
    pub fn enviar(&mut self, quadro: &Quadro) -> Result<(), Box<dyn std::error::Error>> {
        if !self.ativa {
            return Ok(());
        }
        if quadro.largura != self.largura
            || quadro.altura != self.altura
            || quadro.rgb.len() != (self.largura * self.altura * 3) as usize
        {
            return Err(Box::from(format!(
                "quadro {}x{} ({} bytes) não cabe na câmera virtual {}x{} \
                (esperados {} bytes RGB24)",
                quadro.largura,
                quadro.altura,
                quadro.rgb.len(),
                self.largura,
                self.altura,
                self.largura * self.altura * 3,
            )));
        }
        #[cfg(target_os = "windows")]
        {
            let camara = match self.camera.as_mut() {
                Some(c) => c,
                None => {
                    return Err(Box::from(
                        "câmera virtual marcada como ativa mas sem câmera do crate \
                        (estado inconsistente — nunca devia acontecer)",
                    ))
                }
            };
            if let Err(erro) = camara.send(&quadro.rgb) {
                self.falhas_consecutivas += 1;
                let texto = erro.to_string();
                self.ultimo_erro = Some(texto.clone());
                return Err(Box::from(format!(
                    "falha ao enviar quadro para a câmera virtual (backend {}): {texto}",
                    self.backend.nome(),
                )));
            }
            self.quadros_enviados += 1;
            self.falhas_consecutivas = 0;
        }
        #[cfg(not(target_os = "windows"))]
        {
            // Fora do Windows `ativa` nunca é `true` (`abrir` devolve
            // sempre `Err`); se chegou aqui, o estado é inconsistente.
            return Err(Box::from(
                "câmera virtual marcada como ativa fora do Windows \
                (estado inconsistente — nunca devia acontecer)",
            ));
        }
        Ok(())
    }

    /// Mensagem HONESTA do estado (B13): "ativa (OBS)", "desligada",
    /// "OBS não instalado", etc. Nunca mentir sobre o estado.
    /// A orientação é por plataforma (B13): no Linux não se manda
    /// instalar o OBS — os backends Windows não existem lá.
    pub fn mensagem_estado(&self) -> String {
        if self.ativa {
            let nome = self.nome.as_deref().unwrap_or("primeiro dispositivo");
            let mut texto = format!(
                "Câmera virtual ativa: {nome} (backend OBS, {}x{} @30 fps, \
                {} quadros enviados)",
                self.largura, self.altura, self.quadros_enviados,
            );
            if self.falhas_consecutivas > 0 {
                texto.push_str(&format!(
                    " — {} falha(s) seguida(s) no envio (última: {})",
                    self.falhas_consecutivas,
                    self.ultimo_erro.as_deref().unwrap_or("?"),
                ));
            }
            return texto;
        }
        match &self.motivo_indisponivel {
            Some(motivo) => format!(
                "Câmera virtual indisponível (backend {}): {motivo} \
                Por enquanto só a prévia.",
                self.backend.nome(),
            ),
            None => "Câmera virtual desligada (só a prévia).".to_string(),
        }
    }

    /// Abertura por plataforma (o `abrir_virtual` do Python, 2069–2109).
    /// No Windows constrói a câmera do crate `virtualcam`; fora do
    /// Windows devolve sempre `Err` com a orientação certa (B13) — a
    /// câmera virtual fica DESLIGADA por padrão neste servidor.
    #[cfg(target_os = "windows")]
    fn abrir_plataforma(
        nome: Option<String>,
        backend: BackendVirtual,
        largura: u32,
        altura: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // `Auto` resolve para `Obs` (o mecanismo do Python): nunca para
        // o `MediaFoundation` do crate, que instalaria a VCam própria
        // dele (`VCamSource.dll`, registo com admin).
        let _ = backend; // `Auto` e `Obs` dão no mesmo aqui.
        let mut construtor = virtualcam::Camera::builder(largura, altura, FPS_VIRTUAL)
            .format(virtualcam::PixelFormat::RGB)
            .backend(virtualcam::BackendKind::Obs);
        if let Some(n) = &nome {
            construtor = construtor.device(n.clone());
        }
        let camera = construtor.build().map_err(|erro| {
            Box::from(format!(
                "não consegui abrir a câmera virtual (backend obs): {erro}. \
                Instale o OBS Studio 26.1 ou superior (só precisa de estar \
                instalado — não precisa de estar a correr) e rode de novo."
            ))
        })?;
        Ok(CameraVirtual {
            nome,
            ativa: true,
            backend,
            largura,
            altura,
            quadros_enviados: 0,
            falhas_consecutivas: 0,
            ultimo_erro: None,
            motivo_indisponivel: None,
            camera: Some(camera),
        })
    }

    /// Fora do Windows não há backend OBS nem UnityCapture (B13): o
    /// OBS não cria `/dev/video*` no Linux e o `pyvirtualcam` caía no
    /// `v4l2loopback` — que aqui nem existe (sem módulo carregado, sem
    /// `/dev/video*`). Não se tenta o `v4l2` neste servidor: o programa
    /// é Windows e a câmera virtual fica desligada por padrão aqui.
    #[cfg(not(target_os = "windows"))]
    fn abrir_plataforma(
        nome: Option<String>,
        backend: BackendVirtual,
        _largura: u32,
        _altura: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let _ = (nome, backend);
        Err(Box::from(
            "os backends 'obs' e 'unitycapture' só existem no Windows; \
            neste servidor Linux o único transporte seria o v4l2loopback \
            (módulo 'modprobe v4l2loopback' + /dev/video*), que não está \
            instalado aqui — e este programa é Windows. A câmera virtual \
            fica desligada neste servidor.",
        ))
    }
}
