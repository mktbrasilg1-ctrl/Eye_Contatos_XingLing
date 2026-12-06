//! Detecção do rosto — o `Rosto` do Python e a fonte de vídeo.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `Rosto` (linhas 576–629), `achar` (611–629): Face Landmarker, 478 pontos.
//! - Fonte de vídeo por arquivo: `abrir_fonte` (2110), `ler_fonte` (2137)
//!   (no Python via OpenCV; aqui via ffmpeg, como na prova da Fase 1).
//!
//! REGRAS (prova da Fase 1 + BURACOS_V12.md):
//! - **Detector novo por vídeo.** O `detect_for_video` exige timestamps
//!   SEMPRE crescentes para o mesmo detector; reutilizar o mesmo entre
//!   vídeos reinicia o relógio em 0 e o MediaPipe recusa ("Input timestamp
//!   must be monotonically increasing"). A prova falhou assim duas vezes.
//!   Quem troca de vídeo cria um `Detector` novo. (Também isola o
//!   rastreador por vídeo — o item 11 da agenda da v1.3 no Python.)
//! - **O detector pertence a UMA thread só (o loop principal).** Nunca
//!   chamar `detectar` de duas threads — foi o deadlock B1 no Python
//!   (`--duas-janelas` travava em `detect_for_video → future.result()`).
//!   O Rust nem tem `--duas-janelas`: janela única, sem exceção.
//! - **Embalagem dos modelos: FICA O BUNDLE.** O crate `mediapipe` 0.1.0
//!   só aceita o bundle `face_landmarker.task` (3.758.596 B, que contém
//!   o detector de curto alcance dele, 229.746 B, e o mesh+íris). Os 3
//!   TFLite separados dele (1.212.479 / 2.539.984 / 222.634 B) NÃO podem
//!   ser carregados por este crate — separá-los exigiria reimplementar o
//!   grafo inteiro (rota tract, NÃO provada). Decisão documentada com o
//!   motivo (igual à v1.0); ver `config.rs` e o relatório final da Fase 2.
//! - O `libmediapipe.so` já está em cache em
//!   `~/.cache/mediapipe-rs/0.10.35/libmediapipe.so` (Fase 1). Em outra
//!   máquina ele baixa sozinho na primeira execução (ou `MEDIAPIPE_LIB`
//!   aponta para a lib). NUNCA baixar nada por OTA sem decisão do Tonny.
//! - Timestamps: milissegundos desde o início do vídeo, `quadro * 1000 /
//!   fps`, sempre crescentes (a prova usava `max(ts, ultimo + 1)`).
//!
//! NOTA DE ESCOPO: a detecção é sempre no quadro inteiro, como o Python
//! por padrão. O `detectar_reduzido` do `config.rs` (detectar na metade,
//! candidato da v0.9, `False` por padrão) NÃO está implementado aqui —
//! é decisão de quem chama / da frente M, não deste módulo.

use crate::tipos::{Ponto, Quadro};
use mediapipe::{
    Confidence, Delegate, FaceLandmarker, Image, IouThreshold, ModelSource, Size, Timestamp,
};
use std::io::Read;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

/// Número de landmarks por rosto (468 do mesh + 10 da íris).
pub const N_LANDMARKS: usize = 478;

/// Detector de rosto (Face Landmarker, 1 rosto, modo VÍDEO, CPU).
/// Envolve o `mediapipe::FaceLandmarker` — o mesmo da prova da Fase 1
/// (`poc/src/main.rs`, `criar_landmarker` — COPIAR O PADRÃO DE LÁ, não
/// reinventar: `ModelSource::path`, `num_faces(1)`, `build_for_video`).
///
/// NÃO guardar o detector num `Arc` nem partilhar entre threads: ele
/// pertence a UMA thread só, o loop principal (regra B1, acima).
pub struct Detector {
    landmarker: FaceLandmarker,
    /// Último timestamp (ms) entregue ao `detect_for_video`, ou -1 antes
    /// do primeiro quadro. É a guarda do Python (`Rosto.ultimo_ms`):
    /// `ts = max(timestamp_ms, ultimo_ms + 1)` — o MediaPipe recusa
    /// qualquer timestamp que não seja estritamente crescente, e é esta
    /// guarda que torna o loop do arquivo seguro: quando o vídeo volta
    /// ao início, o relógio do arquivo recomeça em 0, mas o relógio do
    /// detector continua a subir. NÃO substitui a regra "detector novo
    /// por vídeo" quando se troca de ARQUIVO (aí cria-se um `Detector`
    /// novo, com o rastreador limpo); a guarda só cobre o loop do
    /// mesmo arquivo e chamadas com o mesmo timestamp.
    ultimo_ms: i64,
}

impl Detector {
    /// Cria o detector a partir do bundle `face_landmarker.task`.
    /// Criação medida na Fase 1: ~140–375 ms (inclui carregar a lib).
    ///
    /// Opções idênticas às do Python v1.2 e às da prova: modo VÍDEO,
    /// 1 rosto, delegate CPU, confianças padrão do MediaPipe
    /// (detecção 0,5 / presença 0,5 / tracking IoU 0,5).
    ///
    /// Embalagem: FICA O BUNDLE — o crate só aceita o bundle; os 3
    /// TFLite separados exigiriam reimplementar o grafo (rota tract,
    /// NÃO provada). Ver o cabeçalho deste arquivo.
    pub fn novo(modelo: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if !modelo.exists() {
            return Err(format!("modelo não encontrado: {}", modelo.display()).into());
        }
        // Cópia exata de `criar_landmarker` da prova (`poc/src/main.rs`).
        // Na 1ª execução o crate usa o `libmediapipe.so` em cache
        // (`~/.cache/mediapipe-rs/0.10.35/`) ou baixa o wheel oficial
        // PyPI com SHA-256 fixado em código (loader.rs do crate);
        // `MEDIAPIPE_LIB` aponta uma lib própria.
        let landmarker = FaceLandmarker::builder(ModelSource::path(modelo))
            .delegate(Delegate::Cpu)
            .num_faces(NonZeroU32::new(1).unwrap())
            .min_face_detection_confidence(Confidence::HALF)
            .min_face_presence_confidence(Confidence::HALF)
            .min_tracking_confidence(IouThreshold::HALF)
            .build_for_video()?;
        Ok(Detector {
            landmarker,
            ultimo_ms: -1,
        })
    }

    /// Detecta o rosto num quadro RGB. `timestamp_ms` é o tempo do vídeo
    /// em ms, SEMPRE crescente para este detector. Devolve `None` quando
    /// nenhum rosto é detectado, ou os 478 pontos em PIXELS
    /// (x * largura, y * altura, z * largura — a conversão do Python).
    ///
    /// O timestamp entregue ao MediaPipe é
    /// `max(timestamp_ms, ultimo_ms + 1)` (a guarda do `achar` do
    /// Python) — nunca se entrega um timestamp repetido ou menor.
    pub fn detectar(
        &mut self,
        quadro: &Quadro,
        timestamp_ms: i64,
    ) -> Result<Option<Vec<Ponto>>, Box<dyn std::error::Error>> {
        if quadro.largura == 0 || quadro.altura == 0 {
            return Err("quadro com largura ou altura zero".into());
        }
        // `Image::from_rgb` já recusa um `rgb` cujo tamanho não seja
        // exatamente `largura * altura * 3` (erro `BufferSize` do crate),
        // por isso não há verificação de tamanho aqui.
        let imagem = Image::from_rgb(
            Size {
                width: quadro.largura,
                height: quadro.altura,
            },
            &quadro.rgb,
        )?;
        let ts = timestamp_ms.max(self.ultimo_ms.saturating_add(1));
        self.ultimo_ms = ts;
        let res = self
            .landmarker
            .detect_for_video(&imagem, Timestamp::from_millis(ts))?;
        let Some(primeiro) = res.landmarks.first() else {
            return Ok(None);
        };
        // MESMA conversão do Python (`achar`) e da prova:
        // (p.x * w, p.y * h, p.z * w). O `z` é a profundidade relativa
        // do modelo, multiplicada pela largura como no Python — não é
        // uma coordenada de pixel, e é assim de propósito.
        let largura = quadro.largura as f32;
        let altura = quadro.altura as f32;
        let mut pontos = Vec::with_capacity(N_LANDMARKS);
        for p in primeiro.iter() {
            pontos.push(Ponto {
                x: p.point.x() * largura,
                y: p.point.y() * altura,
                z: p.point.z() * largura,
            });
        }
        Ok(Some(pontos))
    }
}

/// Informações de um arquivo de vídeo, lidas com o ffprobe.
/// O mesmo padrão da prova (`poc/src/main.rs`, `info_video`).
struct InfoVideo {
    largura: u32,
    altura: u32,
    fps: f64,
}

fn info_video(caminho: &Path) -> Result<InfoVideo, Box<dyn std::error::Error>> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,avg_frame_rate,nb_frames",
            "-of",
            "default=noprint_wrappers=1",
        ])
        .arg(caminho)
        .output()?;
    if !out.status.success() {
        return Err(format!("ffprobe falhou em {}", caminho.display()).into());
    }
    let texto = String::from_utf8_lossy(&out.stdout);
    let mut largura = 0u32;
    let mut altura = 0u32;
    // Padrão 25 fps quando o arquivo não informa a taxa (igual à prova).
    let mut fps = 25.0f64;
    for linha in texto.lines() {
        let (chave, valor) = match linha.split_once('=') {
            Some((c, v)) => (c.trim(), v.trim()),
            None => continue,
        };
        match chave {
            "width" => largura = valor.parse().unwrap_or(0),
            "height" => altura = valor.parse().unwrap_or(0),
            "avg_frame_rate" => {
                if let Some((n, d)) = valor.split_once('/') {
                    let n: f64 = n.parse().unwrap_or(25.0);
                    let d: f64 = d.parse().unwrap_or(1.0);
                    if d > 0.0 && n > 0.0 {
                        fps = n / d;
                    }
                }
            }
            // `nb_frames` não é usado: o fim do arquivo é o EOF do
            // stdout do ffmpeg, e o loop recomeça o processo.
            _ => {}
        }
    }
    if largura == 0 || altura == 0 {
        return Err(format!("ffprobe não devolveu dimensões de {}", caminho.display()).into());
    }
    if !(fps > 0.0) || !fps.is_finite() {
        fps = 25.0;
    }
    Ok(InfoVideo {
        largura,
        altura,
        fps,
    })
}

/// Abre o ffmpeg decodificando o arquivo em `rgb24` no stdout.
/// O mesmo padrão da prova (`poc/src/main.rs`, `abrir_ffmpeg`).
fn abrir_ffmpeg(caminho: &Path) -> Result<Child, Box<dyn std::error::Error>> {
    let child = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(caminho)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(child)
}

/// Fonte de vídeo por arquivo (decodificação via ffmpeg, como na prova).
/// Espelho do `ler_fonte` do Python para `fonte == "arquivo"`.
pub struct FonteVideo {
    /// Largura do vídeo em pixels.
    pub largura: u32,
    /// Altura do vídeo em pixels.
    pub altura: u32,
    /// Quadros por segundo do arquivo.
    pub fps: f64,
    /// Quadros lidos até agora (para o timestamp: `lidos * 1000 / fps`).
    pub lidos: u64,
    /// Passagens completas pelo arquivo (Fase 3, frente M3): conta
    /// quantas vezes o vídeo recomeçou do início. O `--uma-passagem`
    /// do `main.rs` lê-o para sair depois de uma passagem completa.
    passagens: u64,
    /// Caminho do arquivo (para reabrir no loop e para o rótulo da
    /// fonte real — B5: o rótulo mostra a fonte REAL).
    caminho: PathBuf,
    /// Processo ffmpeg a decodificar (`None` entre o fim do arquivo e
    /// a reabertura no loop, ou depois de uma falha).
    processo: Option<Child>,
    /// Stdout do ffmpeg, de onde saem os quadros `rgb24`.
    saida: Option<ChildStdout>,
    /// Bytes de um quadro (`largura * altura * 3`).
    quadro_bytes: usize,
    /// Buffer de leitura reutilizado entre quadros — evita uma
    /// alocação por quadro no caminho quente (B4). O `Quadro`
    /// devolvido copia dele (uma alocação por quadro, a do próprio
    /// quadro — igual ao `cap.read()` do OpenCV no Python).
    buf: Vec<u8>,
}

impl FonteVideo {
    /// Abre o arquivo (ffprobe para as informações, ffmpeg para decodificar
    /// em `rgb24` — o mesmo padrão da prova, `poc/src/main.rs`).
    pub fn abrir(caminho: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let info = info_video(caminho)?;
        let mut processo = abrir_ffmpeg(caminho)?;
        let saida = processo.stdout.take();
        let quadro_bytes = info.largura as usize * info.altura as usize * 3;
        Ok(FonteVideo {
            largura: info.largura,
            altura: info.altura,
            fps: info.fps,
            lidos: 0,
            passagens: 0,
            caminho: caminho.to_path_buf(),
            processo: Some(processo),
            saida,
            quadro_bytes,
            buf: vec![0u8; quadro_bytes],
        })
    }

    /// Caminho do arquivo aberto (a fonte REAL — para o rótulo, B5).
    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    /// Passagens completas pelo arquivo até agora (0 = ainda na
    /// primeira). Sobe quando o vídeo recomeça do início.
    pub fn passagens(&self) -> u64 {
        self.passagens
    }

    /// Mata o ffmpeg atual (se houver) e reabre o arquivo do início,
    /// zerando `lidos`. É o loop do arquivo: quando o vídeo acaba,
    /// volta ao começo em vez de encerrar o programa (como o
    /// `ler_fonte` do Python). Devolve `false` se não conseguiu
    /// reabrir (ffmpeg sem stdout ou falha ao lançar).
    fn reiniciar(&mut self) -> bool {
        if let Some(mut processo) = self.processo.take() {
            let _ = processo.kill();
            let _ = processo.wait();
        }
        self.saida = None;
        self.lidos = 0;
        match abrir_ffmpeg(&self.caminho) {
            Ok(mut processo) => {
                self.saida = processo.stdout.take();
                self.processo = Some(processo);
                let ok = self.saida.is_some();
                // Reabertura com sucesso = uma passagem completa.
                if ok {
                    self.passagens += 1;
                }
                ok
            }
            Err(_) => false,
        }
    }

    /// Lê o próximo quadro, ou `None` no fim do arquivo.
    /// O loop do arquivo volta ao início (como no Python).
    ///
    /// `None` só acontece quando nem depois de reabrir o arquivo vem
    /// quadro nenhum (arquivo vazio/corrompido, ou o ffmpeg falhou) —
    /// o fim normal do arquivo NÃO devolve `None`: reabre e continua.
    /// Um erro de leitura que não seja fim de arquivo também devolve
    /// `None` (a fonte está quebrada de verdade, como no Python);
    /// quem chama decide o que fazer (a frente M: não tentar reabrir
    /// a cada quadro — B5).
    pub fn ler_quadro(&mut self) -> Option<Quadro> {
        // Duas tentativas no máximo: a leitura normal e, se o arquivo
        // acabou, uma depois de reabrir do início. Sem loop infinito:
        // se a segunda também chegar ao fim, o arquivo não tem quadros.
        for tentativa in 0..2 {
            if self.processo.is_none() && !self.reiniciar() {
                return None;
            }
            let Some(saida) = self.saida.as_mut() else {
                return None;
            };
            match saida.read_exact(&mut self.buf) {
                Ok(()) => {
                    self.lidos += 1;
                    return Some(Quadro {
                        largura: self.largura,
                        altura: self.altura,
                        rgb: self.buf.clone(),
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    // Fim do arquivo (ou ffmpeg terminado). Na primeira
                    // tentativa, volta ao início; na segunda, desiste.
                    if tentativa == 0 {
                        if !self.reiniciar() {
                            return None;
                        }
                        continue;
                    }
                    return None;
                }
                Err(_) => {
                    // Fonte quebrada de verdade: fecha o ffmpeg e
                    // devolve `None` sem tentar de novo neste quadro.
                    if let Some(mut processo) = self.processo.take() {
                        let _ = processo.kill();
                        let _ = processo.wait();
                    }
                    self.saida = None;
                    return None;
                }
            }
        }
        None
    }

    /// Timestamp em ms do próximo quadro (`lidos * 1000 / fps`).
    pub fn timestamp_ms(&self) -> i64 {
        (self.lidos as f64 * 1000.0 / self.fps) as i64
    }
}

impl Drop for FonteVideo {
    /// Fecha o ffmpeg ao largar a fonte — sem deixar processo aberto
    /// quando o programa sai (regra da frente M).
    fn drop(&mut self) {
        if let Some(mut processo) = self.processo.take() {
            let _ = processo.kill();
            let _ = processo.wait();
        }
    }
}

/// Caminho do modelo do rosto (o bundle). Ver `config::Config::caminho_modelo`.
pub fn caminho_modelo_padrao() -> PathBuf {
    crate::config::Config::caminho_modelo()
}
