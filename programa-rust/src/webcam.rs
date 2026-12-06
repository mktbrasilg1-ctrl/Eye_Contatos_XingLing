//! Captura da webcam — o `abrir_camera` do Python, com o `nokhwa`.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `abrir_camera` (2049), `abrir_fonte` (2110), `ler_fonte` (2137).
//!
//! REGRAS (RUST_AVALIACAO.md §2):
//! - Crate `nokhwa` 0.10.11 (MediaFoundation no Windows, V4L2 no Linux).
//!   A câmara devolve os quadros no formato que ela oferecer; este módulo
//!   converte para RGB24 (o formato interno do programa).
//! - Resoluções (os filtros DELE): baixa 1920x1080 (2,07 MP), média
//!   2048x1536 (3,15 MP), alta 2560x1600 (4,10 MP — o 4 MP DELE; nem toda
//!   webcam oferece 2560x1600 — se ela não oferecer, usar a maior
//!   disponível abaixo e registar). O padrão é 640x480 (escolha nossa
//!   para o Xeon).
//! - **NÃO TESTÁVEL AQUI (B14):** trocar de câmera 0–3 com webcam de
//!   verdade só fecha no PC do Tony (E8). Neste servidor não há
//!   `/dev/video` — documentar como NÃO TESTADO, sem fingir que testou.
//! - A troca de fonte que falha NÃO pode tentar reabrir a câmera a cada
//!   quadro (B5 — o `main.rs` é que gere a nova tentativa, com espera;
//!   este módulo só devolve o erro).
//!
//! REQUISITO DE COMPILAÇÃO — LER ANTES DE USAR:
//! - O `Cargo.toml` do crate fixa `nokhwa = "0.10.11"` SEM features.
//!   As features por omissão do nokhwa 0.10.11 são SÓ `decoding`
//!   (verificado no `Cargo.toml` do crate, na cache do cargo): NENHUM
//!   backend de captura vem ligado — nem V4L2 (Linux), nem
//!   MediaFoundation (Windows). Sem `features = ["input-native"]` na
//!   dependência, `Camera::new` falha SEMPRE com
//!   `UnsupportedOperationError`, em qualquer plataforma. O coordenador
//!   tem de ligar a feature; este módulo já está escrito para ela.
//!   (Ver o relatório da frente W, "Decisão necessária".)
//!
//! COMO ABRE (o `abrir_camera` do Python, 2049–2068, traduzido):
//! - O Python tenta MJPG primeiro e depois sem MJPG; em cada tentativa
//!   abre, pede largura/altura e 30 fps, e só aceita a câmera se o
//!   PRIMEIRO quadro vier. Aqui são 3 tentativas, na mesma ordem:
//!   1. MJPEG na resolução pedida a 30 fps (o `Closest` do nokhwa);
//!   2. abrir sem exigir formato, listar o que a câmera oferece e
//!      escolher o melhor que caiba na pedida (ver `escolher_formato`);
//!   3. abrir sem exigir nada e ficar com o que a câmera der.
//!   Cada tentativa só vale se o primeiro quadro vier — o quadro de
//!   verificação é descartado (é um fluxo ao vivo, como no Python).
//! - O `Closest` do nokhwa-core 0.1.9 tem um defeito que a tentativa 2
//!   contorna: ele escolhe a resolução mais próxima, mas depois procura
//!   os fps SÓ entre os formatos com a resolução PEDIDA (não a mais
//!   próxima encontrada) — se a câmera não oferecer a resolução exata
//!   pedida naquele formato, o `fulfill` devolve `None` e a tentativa 1
//!   falha mesmo havendo uma resolução abaixo que serviria. É por isso
//!   que a escolha "maior disponível abaixo" é feita aqui, à mão.
//!
//! NOTA PARA A FRENTE M: o `nokhwa::Camera` só é `Send` com a feature
//! `output-threaded` (`camera-sync-impl`), que NÃO está ligada — por
//! isso esta `Camera` também NÃO é `Send`: ela vive na thread que a
//! abriu (o loop principal), como o `VideoCapture` do Python. O
//! detector é que vai para outra thread (B1), nunca a câmera.

use crate::tipos::{Quadro, Resolucao};
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
    Resolution,
};
use nokhwa::{native_api_backend, query as consultar_cameras, Camera as CameraNokhwa};

/// Os fps que o Python pede à câmera (`CAP_PROP_FPS`, 30).
pub const FPS_PADRAO: u32 = 30;

/// A resolução padrão quando o filtro é `Nenhum` (escolha nossa para o
/// Xeon — 1080p já passa de 33 ms em luz fraca, E-V10-4).
pub const RESOLUCAO_PADRAO: (u32, u32) = (640, 480);

/// Resolução pedida para a webcam (os filtros dele).
/// Devolve (largura, altura) — `None` = 640x480 padrão.
///
/// Os valores conferidos (pixels = largura × altura):
/// - Baixa 1920x1080 = 2.073.600 px = 2,07 MP (o "Low 2 MP" dele);
/// - Média 2048x1536 = 3.145.728 px = 3,15 MP (o "Medium 3 MP" dele);
/// - Alta 2560x1600 = 4.096.000 px = 4,10 MP (o "High 4 MP" dele).
/// O padrão 640x480 = 307.200 px = 0,31 MP (escolha nossa, não dele).
pub fn tamanho_resolucao(res: Resolucao) -> Option<(u32, u32)> {
    match res {
        Resolucao::Nenhum => None,
        Resolucao::Baixa => Some((1920, 1080)),
        Resolucao::Media => Some((2048, 1536)),
        // 4 MP DELE (2560x1600 = 4,10 MP). Nem toda webcam oferece;
        // ver `Camera::abrir` — cair para a maior disponível abaixo.
        Resolucao::Alta => Some((2560, 1600)),
    }
}

/// Preferência de formato na escolha (o Python tenta MJPG primeiro).
/// MJPEG primeiro porque é o que permite 30 fps nas resoluções altas
/// por USB; a seguir os formatos crus (sem custo de descodificação) e
/// por fim YUYV/NV12 (precisam de conversão para RGB).
fn preferencia_formato(formato: FrameFormat) -> u32 {
    match formato {
        FrameFormat::MJPEG => 0,
        FrameFormat::RAWRGB => 1,
        FrameFormat::RAWBGR => 2,
        FrameFormat::YUYV => 3,
        FrameFormat::NV12 => 4,
        // Cinzento nunca é escolhido: o `RgbFormat` nem o aceita como
        // formato pedido (não está em `color_frame_formats`).
        FrameFormat::GRAY => 5,
    }
}

/// Distância dos fps ao alvo de 30 (para desempatar: o mais perto de 30).
fn distancia_fps(fps: u32) -> u32 {
    fps.abs_diff(FPS_PADRAO)
}

/// Escolhe, entre os formatos que a câmera oferece, o melhor para a
/// resolução pedida: a MAIOR resolução que caiba DENTRO da pedida
/// (as duas dimensões dentro — nunca acima), preferindo MJPEG, com os
/// fps o mais perto de 30. Se NENHUMA resolução couber na pedida
/// (todas acima), usa a MENOR disponível acima — nunca ficar sem
/// câmera quando a câmera oferece alguma coisa.
///
/// Só entram formatos de cor (MJPEG/YUYV/NV12/RAWRGB/RAWBGR); o
/// cinzento (GRAY, câmaras de infravermelhos) fica de fora, porque o
/// programa precisa de cor para os olhos.
fn escolher_formato(compativeis: &[CameraFormat], pedida: (u32, u32)) -> Option<CameraFormat> {
    let candidatos: Vec<CameraFormat> = compativeis
        .iter()
        .copied()
        .filter(|f| {
            matches!(
                f.format(),
                FrameFormat::MJPEG
                    | FrameFormat::YUYV
                    | FrameFormat::NV12
                    | FrameFormat::RAWRGB
                    | FrameFormat::RAWBGR
            )
        })
        .collect();
    if candidatos.is_empty() {
        return None;
    }
    // Os que cabem na pedida e os que passam dela, separados.
    let (mut dentro, mut fora): (Vec<CameraFormat>, Vec<CameraFormat>) = candidatos
        .into_iter()
        .partition(|f| f.width() <= pedida.0 && f.height() <= pedida.1);
    // Dentro: maior primeiro (mais pixels), depois MJPEG, depois fps.
    dentro.sort_by(|a, b| {
        let pa = a.width() * a.height();
        let pb = b.width() * b.height();
        pb.cmp(&pa)
            .then_with(|| preferencia_formato(a.format()).cmp(&preferencia_formato(b.format())))
            .then_with(|| distancia_fps(a.frame_rate()).cmp(&distancia_fps(b.frame_rate())))
            .then_with(|| a.frame_rate().cmp(&b.frame_rate()))
    });
    // Fora (só se nada couber): menor primeiro.
    fora.sort_by(|a, b| {
        let pa = a.width() * a.height();
        let pb = b.width() * b.height();
        pa.cmp(&pb)
            .then_with(|| preferencia_formato(a.format()).cmp(&preferencia_formato(b.format())))
            .then_with(|| distancia_fps(a.frame_rate()).cmp(&distancia_fps(b.frame_rate())))
            .then_with(|| a.frame_rate().cmp(&b.frame_rate()))
    });
    dentro.into_iter().next().or_else(|| fora.into_iter().next())
}

/// Uma webcam aberta (nokhwa).
pub struct Camera {
    /// Índice da webcam (0–3, como os botões dele).
    pub indice: u32,
    /// O nome da câmera, como o sistema a chama (para o rótulo da
    /// fonte REAL — B5: o rótulo mostra a fonte que está mesmo aberta).
    pub nome: String,
    /// O filtro pedido (o `resolucao` do config).
    pub resolucao_pedida: Resolucao,
    /// A resolução real que ficou (pode ser menor que a pedida — ver
    /// `escolher_formato`). A `ler_quadro` actualiza-a se um quadro
    /// chegar com outras dimensões.
    pub resolucao_real: (u32, u32),
    /// O formato real que ficou (MJPEG/YUYV/NV12/...) — para o rótulo
    /// e para depurar.
    pub formato_real: FrameFormat,
    /// Os fps reais do formato que ficou.
    pub fps_real: u32,
    /// O último erro de leitura (para o `main.rs` decidir — B5: este
    /// módulo NUNCA tenta reabrir sozinho).
    pub ultimo_erro: Option<String>,
    camera: CameraNokhwa,
}

impl Camera {
    /// Abre a webcam `indice` com a resolução pedida (ou 640x480).
    /// Se a resolução pedida não existir, usa a maior disponível abaixo
    /// e regista qual ficou (em `resolucao_real` e no stderr).
    ///
    /// Três tentativas, como o Python (MJPG primeiro, depois sem ele):
    /// 1. MJPEG na resolução pedida a 30 fps;
    /// 2. abrir sem exigir formato e escolher o melhor que caiba na
    ///    pedida (ver `escolher_formato`);
    /// 3. abrir sem exigir nada e ficar com o que a câmera der.
    /// Cada tentativa só vale se o primeiro quadro vier (o Python faz
    /// o mesmo: `cam.read()` a seguir ao `isOpened()`).
    ///
    /// Se nenhuma tentativa resultar, devolve o erro — quem decide a
    /// nova tentativa é o `main.rs` (B5). NÃO TESTADO com webcam de
    /// verdade aqui (B14): neste servidor não há `/dev/video`.
    pub fn abrir(indice: u32, resolucao: Resolucao) -> Result<Self, Box<dyn std::error::Error>> {
        let pedida = tamanho_resolucao(resolucao).unwrap_or(RESOLUCAO_PADRAO);
        let mut erros: Vec<String> = Vec::new();

        match tentar_mjpeg(indice, pedida).and_then(|cam| verificar(cam, indice, resolucao, pedida))
        {
            Ok(camera) => return Ok(camera),
            Err(erro) => erros.push(format!("MJPEG: {erro}")),
        }
        match tentar_escolhido(indice, pedida)
            .and_then(|cam| verificar(cam, indice, resolucao, pedida))
        {
            Ok(camera) => return Ok(camera),
            Err(erro) => erros.push(format!("escolhido: {erro}")),
        }
        match tentar_qualquer(indice).and_then(|cam| verificar(cam, indice, resolucao, pedida)) {
            Ok(camera) => return Ok(camera),
            Err(erro) => erros.push(format!("qualquer: {erro}")),
        }

        Err(format!(
            "Nao consegui abrir a camera {indice}. Feche outros programas que usam a webcam ou tente: contato-visual --camera 1. ({})",
            erros.join("; ")
        )
        .into())
    }

    /// Lê o próximo quadro (RGB24), ou `None` se a câmera falhou.
    /// Falha NÃO é fatal aqui — quem decide a nova tentativa é o `main.rs`
    /// (B5: nunca reabrir a câmera a cada quadro).
    ///
    /// A câmera devolve o quadro no formato que ela oferecer (MJPEG,
    /// YUYV, NV12 ou cru); a conversão para RGB24 é do `RgbFormat` do
    /// nokhwa (`decode_image`), que descodifica o JPEG com o crate
    /// `image` e converte os outros à mão. O `Vec` descodificado passa
    /// a ser o `rgb` do `Quadro` sem cópia extra (o tipo `image` só
    /// aparece por inferência — nunca é nomeado aqui, por isso o
    /// crate `image` NÃO precisa de estar nas dependências).
    ///
    /// A resolução do quadro é lida em CADA quadro (`resolution()` do
    /// `Buffer`): se a câmera renegociar, o `Quadro` segue o quadro
    /// real e `resolucao_real` é actualizada — o resto do programa
    /// nunca recebe um quadro com o tamanho errado.
    pub fn ler_quadro(&mut self) -> Option<Quadro> {
        let quadro = match self.camera.frame() {
            Ok(quadro) => quadro,
            Err(erro) => {
                self.ultimo_erro = Some(erro.to_string());
                return None;
            }
        };
        let resolucao = quadro.resolution();
        let largura = resolucao.width();
        let altura = resolucao.height();
        if largura == 0 || altura == 0 {
            self.ultimo_erro = Some("quadro com resolucao zero".to_string());
            return None;
        }
        let rgb = match quadro.decode_image::<RgbFormat>() {
            Ok(imagem) => imagem.into_raw(),
            Err(erro) => {
                self.ultimo_erro = Some(erro.to_string());
                return None;
            }
        };
        if rgb.len() != (largura * altura * 3) as usize {
            self.ultimo_erro = Some(format!(
                "quadro RGB com {} bytes para {largura}x{altura}",
                rgb.len()
            ));
            return None;
        }
        if (largura, altura) != self.resolucao_real {
            self.resolucao_real = (largura, altura);
        }
        self.ultimo_erro = None;
        Some(Quadro {
            largura,
            altura,
            rgb,
        })
    }

    /// Lista as webcams disponíveis (índices). Vazio neste servidor
    /// (sem `/dev/video`) — NÃO TESTADO aqui (B14).
    ///
    /// Índices que o sistema devolve como texto (IP cameras, etc.) e
    /// que não dão um `u32` ficam de fora — os botões dele são 0–3.
    /// Um erro ao consultar (sem backend de captura ligado, sem
    /// permissões) devolve vazio, sem rebentar: não haver câmera é
    /// um estado normal, não um erro fatal.
    pub fn listar() -> Vec<u32> {
        let backend = native_api_backend().unwrap_or(ApiBackend::Auto);
        let infos = match consultar_cameras(backend) {
            Ok(infos) => infos,
            Err(_) => return Vec::new(),
        };
        let mut indices: Vec<u32> = infos
            .iter()
            .filter_map(|info| info.index().as_index().ok())
            .collect();
        indices.sort_unstable();
        indices.dedup();
        indices
    }
}

/// Tentativa 1: MJPEG na resolução pedida a 30 fps (o Python tenta
/// MJPG primeiro). Se a câmera não oferecer essa resolução em MJPEG,
/// o `Closest` do nokhwa-core falha (ver o defeito documentado no
/// cabeçalho do módulo) e a tentativa 2 trata do caso.
fn tentar_mjpeg(indice: u32, pedida: (u32, u32)) -> Result<CameraNokhwa, String> {
    let pedido = CameraFormat::new(
        Resolution::new(pedida.0, pedida.1),
        FrameFormat::MJPEG,
        FPS_PADRAO,
    );
    let formato =
        RequestedFormat::with_formats(RequestedFormatType::Closest(pedido), &[FrameFormat::MJPEG]);
    CameraNokhwa::new(CameraIndex::Index(indice), formato)
        .map_err(|erro| format!("MJPEG {}x{} a 30 fps: {erro}", pedida.0, pedida.1))
}

/// Tentativa 2: abrir sem exigir formato, listar o que a câmera
/// oferece e pedir o melhor que caiba na pedida (ver
/// `escolher_formato`). É esta tentativa que aplica a regra "se não
/// oferecer, usar a maior disponível abaixo".
fn tentar_escolhido(indice: u32, pedida: (u32, u32)) -> Result<CameraNokhwa, String> {
    let mut cam = CameraNokhwa::new(
        CameraIndex::Index(indice),
        RequestedFormat::new::<RgbFormat>(RequestedFormatType::None),
    )
    .map_err(|erro| format!("abrir camera {indice}: {erro}"))?;
    let compativeis = cam
        .compatible_camera_formats()
        .map_err(|erro| format!("listar formatos da camera {indice}: {erro}"))?;
    let escolhido = escolher_formato(&compativeis, pedida)
        .ok_or_else(|| format!("camera {indice} nao oferece nenhum formato de cor"))?;
    // `set_camera_requset` — o nome tem o erro de ortografia do
    // próprio nokhwa (`requset`); é o método não-obsoleto para pedir
    // um formato (o `set_camera_format` está obsoleto desde 0.10.0).
    cam.set_camera_requset(RequestedFormat::with_formats(
        RequestedFormatType::Exact(escolhido),
        &[escolhido.format()],
    ))
    .map_err(|erro| {
        format!(
            "pedir {}x{} {:?} a {} fps: {erro}",
            escolhido.width(),
            escolhido.height(),
            escolhido.format(),
            escolhido.frame_rate()
        )
    })?;
    Ok(cam)
}

/// Tentativa 3: abrir sem exigir nada e ficar com o que a câmera der
/// (o formato que o backend escolher sozinho).
fn tentar_qualquer(indice: u32) -> Result<CameraNokhwa, String> {
    CameraNokhwa::new(
        CameraIndex::Index(indice),
        RequestedFormat::new::<RgbFormat>(RequestedFormatType::None),
    )
    .map_err(|erro| format!("abrir camera {indice} sem formato: {erro}"))
}

/// Verifica uma câmera acabada de abrir (o `cam.read()` do Python):
/// abre o fluxo e lê o primeiro quadro. O quadro é descartado — é um
/// fluxo ao vivo. Se o fluxo não abrir ou o primeiro quadro não vier,
/// a câmera é descartada (o `Drop` do nokhwa fecha o fluxo) e o erro
/// volta para a próxima tentativa. Se a resolução real ficar abaixo da
/// pedida, regista no stderr (a regra do contrato: "registar").
fn verificar(
    mut cam: CameraNokhwa,
    indice: u32,
    resolucao_pedida: Resolucao,
    pedida: (u32, u32),
) -> Result<Camera, String> {
    cam.open_stream()
        .map_err(|erro| format!("abrir o fluxo da camera {indice}: {erro}"))?;
    match cam.frame() {
        Ok(_) => {}
        Err(erro) => return Err(format!("primeiro quadro da camera {indice}: {erro}")),
    }
    let formato = cam.camera_format();
    let real = (formato.width(), formato.height());
    if real != pedida {
        eprintln!(
            "webcam {indice}: a resolucao pedida {}x{} nao existe; a usar {}x{} ({:?}, {} fps)",
            pedida.0,
            pedida.1,
            real.0,
            real.1,
            formato.format(),
            formato.frame_rate()
        );
    }
    Ok(Camera {
        indice,
        nome: cam.info().human_name(),
        resolucao_pedida,
        resolucao_real: real,
        formato_real: formato.format(),
        fps_real: formato.frame_rate(),
        ultimo_erro: None,
        camera: cam,
    })
}
