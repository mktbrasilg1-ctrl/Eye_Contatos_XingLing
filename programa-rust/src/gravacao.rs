//! Gravação da sessão — o `GravadorSessao` do Python, com o FFmpeg.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `GravadorSessao` (2182–2451): `iniciar` (2267), `_escrever` (2324),
//!   `gravar` (2347), `parar` (2386), `_nome` (2241), `_aleatorio` (2237),
//!   `_ajustar_tamanho` (2245), `_fechar_entrada` (2368), `ms_media` /
//!   `ms_p90` (2441–2451).
//!
//! VALORES DELE (A61):
//! - Grava a SAÍDA COM o efeito (não a webcam crua), 1920x990 @30,
//!   H.264 CRF 18, preset ultrafast, tune zerolatency — o mesmo comando
//!   dele. **1920x990 é o PADRÃO aqui** (`gravacao_1920 = true`, nascido
//!   IGUAL — ver `config.rs`); a Fase 3 mede se o p90 aguenta (na v1.1
//!   o loop estourou para 37–72 ms com ela ligada).
//! - Áudio silencioso: `anullsrc` 48 kHz estéreo (`pcm_f32le`) → aac no
//!   mux (o `.wav` dele capta o que o `AudioListener` ouve = silêncio;
//!   zero `Microphone` no IL — A64).
//! - Nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios); pasta
//!   `Vídeos/ContatoVisual/Gravacoes`; no fim, o mux junta vídeo + áudio
//!   num mp4 final COM NOME NOVO e os intermediários são APAGADOS (C-A10).
//!   (Detalhe: no Python o vídeo e o áudio temporários partilham a MESMA
//!   base de nome — `base + "-video.mp4"` / `base + "-audio.wav"` — e só
//!   o final ganha um nome novo; é o que este módulo faz. Ver o relatório
//!   da frente R.)
//!
//! REGRAS (lições da v0.7):
//! - Escrever direto no pipe do FFmpeg trava o loop (256 ms no 1º quadro,
//!   até 46 ms depois) — por isso **thread própria + fila (máx. 60)**.
//! - `gravar()` só enfileira (0,22 ms medidos no Python com FFmpeg);
//!   nunca bloquear o loop principal. O redimensionamento para 1920x990
//!   e a conversão RGB→BGR acontecem NA THREAD DE ESCRITA, não no loop
//!   (no Python o resize era no `gravar()`; aqui sai do caminho quente).
//! - Tecla R + botão na janela; só grava com a tela principal ativa.
//!
//! DIVERGÊNCIAS REGISTADAS (vs Python):
//! - Sem fallback OpenCV: o Python caía para `cv2.VideoWriter` quando
//!   não havia FFmpeg; este crate não tem binding OpenCV, por isso
//!   `iniciar()` devolve `Err` se o `ffmpeg` não estiver no PATH.
//! - Sem `chrono`/`rand`: os crates não estão no `Cargo.toml` e não se
//!   pode compilar nesta etapa para os validar; data/hora (algoritmo
//!   civil-a-partir-de-dias) e os 5 aleatórios (xorshift, semente =
//!   nanos + pid + contador) são só-std.
//! - `std::process::Child::wait` não tem timeout e `JoinHandle::join`
//!   também não: os timeouts (10 s a fechar o FFmpeg, 15 s à espera da
//!   thread, 60 s no áudio, 120 s no mux) são feitos com `try_wait()` /
//!   `recv_timeout()` em laço, como no Python.

use crate::config::Config;
use crate::tipos::Quadro;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Pasta das gravações (a do Python: `Vídeos/ContatoVisual/Gravacoes`).
pub const PASTA_GRAVACOES: &str = "Videos/ContatoVisual/Gravacoes";

/// Resolução da gravação DELE (1920x990 @30).
pub const GRAVACAO_LARGURA: u32 = 1920;
pub const GRAVACAO_ALTURA: u32 = 990;
pub const GRAVACAO_FPS: u32 = 30;

/// Tamanho máximo da fila de quadros (o do Python: 60; cheia, descarta).
pub const FILA_MAX: usize = 60;

/// Timeout para fechar o FFmpeg ao parar (o do Python: 10 s).
pub const TIMEOUT_FECHAR_SEGS: u64 = 10;
/// Timeout à espera de a thread de escrita esvaziar a fila (o do
/// Python: `join(timeout=15)`).
pub const TIMEOUT_THREAD_SEGS: u64 = 15;
/// Timeout da faixa de áudio silenciosa (o do Python: 60 s).
pub const TIMEOUT_AUDIO_SEGS: u64 = 60;
/// Timeout do mux final (o do Python: 120 s).
pub const TIMEOUT_MUX_SEGS: u64 = 120;

/// O que a thread de escrita devolve quando termina: quantos quadros
/// escreveu de facto e o primeiro erro de escrita, se houve.
struct ResultadoEscrita {
    escritos: u64,
    erro: Option<String>,
}

/// Gravador da sessão (FFmpeg CLI, thread própria + fila).
pub struct GravadorSessao {
    /// Está a gravar neste momento?
    pub gravando: bool,
    /// Pasta das gravações (`~/Videos/ContatoVisual/Gravacoes`).
    pasta: PathBuf,
    /// Tamanho de saída pedido: (1920, 990) quando `gravacao_1920`
    /// está ligado, `None` = na resolução de trabalho.
    tamanho_saida: Option<(u32, u32)>,
    /// Largura/altura de saída da sessão atual.
    largura_saida: u32,
    altura_saida: u32,
    /// Caminho do `ffmpeg` encontrado no PATH (`None` = não há).
    ffmpeg: Option<PathBuf>,
    /// Processo FFmpeg da sessão atual (o `stdin` vive na thread).
    processo: Option<Child>,
    /// fps da sessão atual.
    fps: u32,
    /// Quadros enfileirados com sucesso nesta sessão.
    quadros: u64,
    /// Quadros escritos de facto pela thread nesta sessão.
    quadros_escritos: u64,
    /// Quadros descartados porque a fila estava cheia.
    quadros_descartados: u64,
    /// ms gastos por `gravar()` (enfileirar), um por chamada.
    ms_gravar: Vec<f64>,
    /// Vídeo temporário da sessão (`base-video.mp4`).
    tmp_video: Option<PathBuf>,
    /// Áudio temporário da sessão (`base-audio.wav`, criado no `parar`).
    tmp_audio: Option<PathBuf>,
    /// Último arquivo final devolvido por `parar()`.
    arquivo_final: Option<PathBuf>,
    /// Extremidade de envio da fila (a thread tem a de receção).
    canal: Option<SyncSender<Quadro>>,
    /// Sinal para a thread parar depois de esvaziar a fila.
    parar_fila: Option<std::sync::Arc<AtomicBool>>,
    /// Receção do `ResultadoEscrita` da thread.
    fim_escrita: Option<Receiver<ResultadoEscrita>>,
    /// Primeiro erro de escrita da thread, se houve.
    erro: Option<String>,
}

impl GravadorSessao {
    /// Cria o gravador (não começa a gravar). `tamanho_saida` é
    /// (1920, 990) quando `gravacao_1920` está ligado, ou a resolução de
    /// trabalho quando está desligado.
    pub fn novo(cfg: &Config) -> Self {
        let tamanho_saida = if cfg.gravacao_1920 {
            Some((GRAVACAO_LARGURA, GRAVACAO_ALTURA))
        } else {
            None
        };
        GravadorSessao {
            gravando: false,
            pasta: pasta_padrao(),
            tamanho_saida,
            largura_saida: 0,
            altura_saida: 0,
            ffmpeg: procurar_ffmpeg(),
            processo: None,
            fps: GRAVACAO_FPS,
            quadros: 0,
            quadros_escritos: 0,
            quadros_descartados: 0,
            ms_gravar: Vec::new(),
            tmp_video: None,
            tmp_audio: None,
            arquivo_final: None,
            canal: None,
            parar_fila: None,
            fim_escrita: None,
            erro: None,
        }
    }

    /// Está a gravar?
    pub fn gravando(&self) -> bool {
        self.gravando
    }

    /// Quadros enfileirados para gravar na sessão atual (Fase 3,
    /// frente M3 — impedimento M6: o loop e as estatísticas finais
    /// precisam desta contagem; sem ela só havia `ms_media`/`ms_p90`).
    /// 0 quando nunca se gravou nesta sessão; depois de `parar()`
    /// fica o total da última sessão (para as estatísticas finais).
    pub fn quadros(&self) -> u64 {
        self.quadros
    }

    /// Quadros escritos de facto pela thread na sessão atual (só
    /// conhecido depois de `parar()`; 0 antes disso).
    pub fn quadros_escritos(&self) -> u64 {
        self.quadros_escritos
    }

    /// Quadros descartados porque a fila estava cheia, na sessão atual.
    pub fn quadros_descartados(&self) -> u64 {
        self.quadros_descartados
    }

    /// Começa a gravação (abre o FFmpeg e a thread de escrita).
    ///
    /// Espelho do `iniciar` do Python (2267–2323): se já estiver a
    /// gravar não faz nada (`Ok(())`); cria a pasta; o vídeo temporário
    /// é `base-video.mp4` e o áudio `base-audio.wav` (mesma base);
    /// o comando FFmpeg é o mesmo dele (rawvideo bgr24 → libx264
    /// CRF 18, ultrafast, zerolatency). Devolve `Err` se a pasta não
    /// puder ser criada ou se não houver FFmpeg (sem fallback OpenCV
    /// neste crate — ver o cabeçalho do módulo).
    pub fn iniciar(&mut self, largura: u32, altura: u32, fps: u32) -> Result<(), Box<dyn std::error::Error>> {
        if self.gravando {
            return Ok(());
        }
        std::fs::create_dir_all(&self.pasta).map_err(|e| {
            format!("nao consegui criar a pasta de gravacao {}: {}", self.pasta.display(), e)
        })?;
        let ffmpeg = match &self.ffmpeg {
            Some(caminho) => caminho.clone(),
            None => {
                return Err("ffmpeg nao encontrado no PATH; gravacao precisa do FFmpeg".into());
            }
        };
        let base = nome_arquivo();
        self.tmp_video = Some(self.pasta.join(format!("{}-video.mp4", base)));
        self.tmp_audio = Some(self.pasta.join(format!("{}-audio.wav", base)));
        self.fps = if fps == 0 { GRAVACAO_FPS } else { fps };
        self.quadros = 0;
        self.quadros_escritos = 0;
        self.quadros_descartados = 0;
        self.ms_gravar.clear();
        self.arquivo_final = None;
        self.erro = None;
        // v1.0 (A61): o gravador escreve no tamanho de saída (1920x990
        // se pedido), não no tamanho de trabalho.
        if let Some((larg, alt)) = self.tamanho_saida {
            self.largura_saida = larg;
            self.altura_saida = alt;
        } else {
            self.largura_saida = largura;
            self.altura_saida = altura;
        }
        let (largura_saida, altura_saida) = (self.largura_saida, self.altura_saida);
        let tmp_video = self.tmp_video.clone().expect("tmp_video definido acima");
        // O comando DELE (Python 2293–2300), argumento a argumento:
        // rawvideo bgr24 → libx264 CRF 18, ultrafast, zerolatency.
        // Os quadros chegam em RGB24 (`Quadro`); a thread de escrita
        // converte para BGR24 antes de escrever no pipe.
        let mut filho = Command::new(&ffmpeg)
            .args([
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "bgr24",
                "-s",
                format!("{}x{}", largura_saida, altura_saida).as_str(),
                "-r",
                self.fps.to_string().as_str(),
                "-i",
                "-",
                "-an",
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
                "-vcodec",
                "libx264",
                "-crf",
                "18",
                "-tune",
                "zerolatency",
            ])
            .arg(&tmp_video)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let entrada = filho.stdin.take().ok_or("ffmpeg sem stdin")?;
        self.processo = Some(filho);
        // Se a thread não puder ser criada, matar o FFmpeg que já
        // arrancou em vez de o deixar órfão.
        let spawn_thread = {
            let (enviar, receber) = sync_channel::<Quadro>(FILA_MAX);
            let parar = std::sync::Arc::new(AtomicBool::new(false));
            let (fim_enviar, fim_receber) = std::sync::mpsc::channel::<ResultadoEscrita>();
            let parar_thread = std::sync::Arc::clone(&parar);
            let res = std::thread::Builder::new()
                .name("gravador-sessao".to_string())
                .spawn(move || {
                    thread_escrita(receber, entrada, largura_saida, altura_saida, parar_thread, fim_enviar);
                });
            (res, enviar, parar, fim_receber)
        };
        let (res, enviar, parar, fim_receber) = spawn_thread;
        match res {
            Ok(_handle) => {
                self.canal = Some(enviar);
                self.parar_fila = Some(parar);
                self.fim_escrita = Some(fim_receber);
            }
            Err(e) => {
                if let Some(mut filho) = self.processo.take() {
                    let _ = filho.kill();
                    let _ = filho.wait();
                }
                return Err(Box::new(e));
            }
        }
        self.gravando = true;
        Ok(())
    }

    /// Enfileira um quadro para gravar (NÃO bloqueia o loop).
    ///
    /// Espelho do `gravar` do Python (2347–2367): se não estiver a
    /// gravar, não faz nada; se a fila estiver cheia, o quadro é
    /// descartado e contado (nunca trava). Mede o custo em ms. O
    /// redimensionamento para o tamanho de saída e a conversão
    /// RGB→BGR acontecem na thread de escrita, por isso aqui só se
    /// clona o quadro e se enfileira.
    pub fn gravar(&mut self, quadro: &Quadro) {
        if !self.gravando {
            return;
        }
        let Some(canal) = &self.canal else {
            return;
        };
        let t0 = Instant::now();
        match canal.try_send(quadro.clone()) {
            Ok(()) => {
                self.quadros += 1;
            }
            Err(std::sync::mpsc::TrySendError::Full(_)) => {
                self.quadros_descartados += 1;
            }
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                // A thread morreu (erro de escrita); o quadro conta
                // como descartado e o erro fica registado no `parar`.
                self.quadros_descartados += 1;
            }
        }
        self.ms_gravar.push(t0.elapsed().as_secs_f64() * 1000.0);
    }

    /// Para a gravação: fecha a entrada, espera o FFmpeg, faz o mux
    /// final com nome novo e APAGA os intermediários.
    ///
    /// Espelho do `parar` do Python (2386–2440): espera a thread
    /// esvaziar a fila (15 s); fecha o stdin e espera o FFmpeg (10 s,
    /// mata se não sair); gera a faixa silenciosa (`anullsrc` 48 kHz
    /// estéreo, `pcm_f32le`) com a duração dos quadros escritos
    /// (mín. 0,1 s) e faz o mux vídeo + áudio num mp4 final COM NOME
    /// NOVO (`-c:v copy -c:a aac -shortest`); apaga os intermediários
    /// (C-A10). Se o mux falhar, fica o vídeo sem áudio (o temporário).
    /// Devolve `Ok(None)` se não havia gravação nenhuma.
    pub fn parar(&mut self) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
        if !self.gravando && self.tmp_video.is_none() {
            return Ok(None);
        }
        // Espera a thread esvaziar a fila antes de fechar a entrada.
        if let Some(sinal) = &self.parar_fila {
            sinal.store(true, Ordering::Relaxed);
        }
        // Soltar o emissor: a thread sai quando a fila esvaziar (o
        // `recv` devolve `Disconnected` depois dos itens em fila).
        self.canal = None;
        if let Some(fim) = self.fim_escrita.take() {
            match fim.recv_timeout(Duration::from_secs(TIMEOUT_THREAD_SEGS)) {
                Ok(resultado) => {
                    self.quadros_escritos = resultado.escritos;
                    self.erro = resultado.erro;
                }
                Err(_) => {
                    // Timeout de 15 s: a thread continua presa; fechar
                    // o processo abaixo mata o FFmpeg e a escrita falha
                    // de seguida, o que a faz sair.
                }
            }
        }
        self.parar_fila = None;
        self.fechar_processo();
        self.gravando = false;

        let mut final_path = self.tmp_video.clone();
        let tmp_video = self.tmp_video.clone();
        let tmp_audio = self.tmp_audio.clone();
        if let (Some(ffmpeg), Some(video)) = (self.ffmpeg.clone(), tmp_video.clone()) {
            if video.exists() {
                let duracao = (self.quadros_escritos as f64 / self.fps.max(1) as f64).max(0.1);
                let audio = tmp_audio.clone().unwrap_or_else(|| {
                    self.pasta.join(format!("{}-audio.wav", nome_arquivo()))
                });
                let audio_str = audio.to_string_lossy().into_owned();
                let video_str = video.to_string_lossy().into_owned();
                let mux = (|| -> Result<PathBuf, Box<dyn std::error::Error>> {
                    rodar_ffmpeg(
                        &ffmpeg,
                        &[
                            "-y",
                            "-f",
                            "lavfi",
                            "-i",
                            "anullsrc=r=48000:cl=stereo",
                            "-t",
                            format!("{:.3}", duracao).as_str(),
                            "-c:a",
                            "pcm_f32le",
                            audio_str.as_str(),
                        ],
                        TIMEOUT_AUDIO_SEGS,
                    )?;
                    let novo_final = self.pasta.join(format!("{}.mp4", nome_arquivo()));
                    let final_str = novo_final.to_string_lossy().into_owned();
                    rodar_ffmpeg(
                        &ffmpeg,
                        &[
                            "-y",
                            "-i",
                            video_str.as_str(),
                            "-i",
                            audio_str.as_str(),
                            "-c:v",
                            "copy",
                            "-c:a",
                            "aac",
                            "-shortest",
                            final_str.as_str(),
                        ],
                        TIMEOUT_MUX_SEGS,
                    )?;
                    Ok(novo_final)
                })();
                match mux {
                    Ok(novo_final) => {
                        // C-A10 (Rodada A4): os intermediários SÃO
                        // apagados após o mux; só o mp4 final fica.
                        let _ = std::fs::remove_file(&video);
                        let _ = std::fs::remove_file(&audio);
                        final_path = Some(novo_final);
                    }
                    Err(_) => {
                        // Mux final falhou; fica o vídeo sem áudio.
                        final_path = Some(video);
                    }
                }
            }
        } else if let Some(video) = tmp_video {
            // Sem FFmpeg no `parar` (não devia acontecer: o `iniciar`
            // exige-o): o final também ganha nome novo, como no Python.
            if video.exists() {
                let novo_final = self.pasta.join(format!("{}.mp4", nome_arquivo()));
                match std::fs::rename(&video, &novo_final) {
                    Ok(()) => final_path = Some(novo_final),
                    Err(_) => final_path = Some(video),
                }
            }
        }
        self.arquivo_final = final_path.clone();
        Ok(final_path)
    }

    /// Fecha o stdin (já largado pela thread ao sair) e espera o
    /// processo FFmpeg (10 s; mata se não sair). Espelho do
    /// `_fechar_entrada` do Python (2368–2385).
    fn fechar_processo(&mut self) {
        if let Some(mut filho) = self.processo.take() {
            let inicio = Instant::now();
            loop {
                match filho.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {
                        if inicio.elapsed() > Duration::from_secs(TIMEOUT_FECHAR_SEGS) {
                            let _ = filho.kill();
                            let _ = filho.wait();
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    Err(_) => {
                        let _ = filho.kill();
                        break;
                    }
                }
            }
        }
    }

    /// ms médio por quadro enfileirado (para a janela).
    pub fn ms_media(&self) -> f64 {
        if self.ms_gravar.is_empty() {
            0.0
        } else {
            self.ms_gravar.iter().sum::<f64>() / self.ms_gravar.len() as f64
        }
    }

    /// p90 de ms por quadro enfileirado.
    pub fn ms_p90(&self) -> f64 {
        if self.ms_gravar.is_empty() {
            return 0.0;
        }
        let mut ordenado = self.ms_gravar.clone();
        ordenado.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let indice = ((0.9 * ordenado.len() as f64) as usize).min(ordenado.len() - 1);
        ordenado[indice]
    }
}

/// Thread de escrita: tira quadros da fila, redimensiona para o tamanho
/// de saída com letterbox (bilinear, como o `cv2.INTER_LINEAR` do
/// Python), converte RGB→BGR e escreve no stdin do FFmpeg.
/// Espelho do `_escrever` do Python (2324–2346).
fn thread_escrita(
    receptor: Receiver<Quadro>,
    entrada: ChildStdin,
    largura_saida: u32,
    altura_saida: u32,
    parar: std::sync::Arc<AtomicBool>,
    fim: std::sync::mpsc::Sender<ResultadoEscrita>,
) {
    let mut escritos: u64 = 0;
    let mut erro: Option<String> = None;
    let mut saida = BufWriter::with_capacity(1 << 20, entrada);
    loop {
        match receptor.recv_timeout(Duration::from_millis(100)) {
            Ok(quadro) => {
                let dados = redimensionar_para_bgr(&quadro, largura_saida, altura_saida);
                match saida.write_all(&dados).and_then(|()| saida.flush()) {
                    Ok(()) => escritos += 1,
                    Err(e) => {
                        // Pipe partido / FFmpeg morto: regista e sai,
                        // como o Python (BrokenPipeError → `_erro`).
                        erro = Some(e.to_string());
                        break;
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // `Receiver::is_empty` não existe no std: sem quadro há
                // 100 ms, a fila estava vazia no timeout. Se `parar`
                // está marcado, esvazia o que tenha chegado entretanto
                // (corrida entre o timeout e o `parar`) e sai.
                if parar.load(Ordering::Relaxed) {
                    while let Ok(quadro) = receptor.try_recv() {
                        let dados =
                            redimensionar_para_bgr(&quadro, largura_saida, altura_saida);
                        match saida.write_all(&dados).and_then(|()| saida.flush()) {
                            Ok(()) => escritos += 1,
                            Err(e) => {
                                erro = Some(e.to_string());
                                break;
                            }
                        }
                    }
                    break;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                // Emissor largado e fila vazia: nada mais a escrever.
                break;
            }
        }
    }
    let _ = saida.flush();
    // Largar o `BufWriter` fecha o stdin do FFmpeg (EOF) — o processo
    // termina a codificação e sai; o `parar()` espera por ele.
    drop(saida);
    let _ = fim.send(ResultadoEscrita { escritos, erro });
}

/// Redimensiona o quadro para o tamanho de saída, com letterbox
/// (barras pretas, sem deformar), e devolve os bytes em BGR24.
/// Espelho do `_ajustar_tamanho` do Python (2245–2265): escala =
/// min(larg/w, alt/h), INTER_LINEAR. `None` no Python = sem mudar;
/// aqui o tamanho de saída já vem resolvido no `iniciar`.
fn redimensionar_para_bgr(quadro: &Quadro, largura_saida: u32, altura_saida: u32) -> Vec<u8> {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == 0 || h == 0 || quadro.rgb.len() < (w * h * 3) as usize {
        return vec![0u8; (largura_saida * altura_saida * 3) as usize];
    }
    if w == largura_saida && h == altura_saida {
        return converter_bgr(&quadro.rgb);
    }
    let escala = ((largura_saida as f64 / w as f64).min(altura_saida as f64 / h as f64));
    let novo_w = ((w as f64 * escala) as u32).max(1);
    let novo_h = ((h as f64 * escala) as u32).max(1);
    let x0 = (largura_saida - novo_w) / 2;
    let y0 = (altura_saida - novo_h) / 2;
    // Redimensiona (bilinear) para novo_w x novo_h em RGB...
    let mut pequeno = vec![0u8; (novo_w * novo_h * 3) as usize];
    for y in 0..novo_h {
        for x in 0..novo_w {
            let sx = (x as f64 + 0.5) / escala - 0.5;
            let sy = (y as f64 + 0.5) / escala - 0.5;
            let px = amostrar_bilinear(&quadro.rgb, w, h, sx, sy);
            let i = ((y * novo_w + x) * 3) as usize;
            pequeno[i] = px[0];
            pequeno[i + 1] = px[1];
            pequeno[i + 2] = px[2];
        }
    }
    // ...e cola no centro de um fundo preto, já em BGR24.
    let mut saida = vec![0u8; (largura_saida * altura_saida * 3) as usize];
    for y in 0..novo_h {
        for x in 0..novo_w {
            let origem = ((y * novo_w + x) * 3) as usize;
            let destino = (((y0 + y) * largura_saida + (x0 + x)) * 3) as usize;
            saida[destino] = pequeno[origem + 2];
            saida[destino + 1] = pequeno[origem + 1];
            saida[destino + 2] = pequeno[origem];
        }
    }
    saida
}

/// Converte um buffer RGB24 para BGR24 (troca R e B por pixel).
fn converter_bgr(rgb: &[u8]) -> Vec<u8> {
    let mut bgr = Vec::with_capacity(rgb.len());
    for px in rgb.chunks_exact(3) {
        bgr.push(px[2]);
        bgr.push(px[1]);
        bgr.push(px[0]);
    }
    bgr
}

/// Amostra um pixel RGB por interpolação bilinear, com as coordenadas
/// presas às bordas (o `INTER_LINEAR` do OpenCV, sem borda refletida).
fn amostrar_bilinear(rgb: &[u8], largura: u32, altura: u32, x: f64, y: f64) -> [u8; 3] {
    let x = x.clamp(0.0, largura as f64 - 1.0);
    let y = y.clamp(0.0, altura as f64 - 1.0);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(largura - 1);
    let y1 = (y0 + 1).min(altura - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let mut px = [0u8; 3];
    for c in 0..3 {
        let i00 = ((y0 * largura + x0) * 3 + c as u32) as usize;
        let i10 = ((y0 * largura + x1) * 3 + c as u32) as usize;
        let i01 = ((y1 * largura + x0) * 3 + c as u32) as usize;
        let i11 = ((y1 * largura + x1) * 3 + c as u32) as usize;
        let v = rgb[i00] as f64 * (1.0 - fx) * (1.0 - fy)
            + rgb[i10] as f64 * fx * (1.0 - fy)
            + rgb[i01] as f64 * (1.0 - fx) * fy
            + rgb[i11] as f64 * fx * fy;
        px[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    px
}

/// Pasta padrão das gravações: `%USERPROFILE%\Videos\ContatoVisual\Gravacoes`
/// no Windows, `$HOME/Videos/ContatoVisual/Gravacoes` no Unix (o
/// `Path.home()` do Python). Sem a variável, cai no diretório atual.
fn pasta_padrao() -> PathBuf {
    let base = std::env::var("USERPROFILE")
        .ok()
        .map(PathBuf::from)
        .or_else(|| std::env::var("HOME").ok().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(PASTA_GRAVACOES)
}

/// Procura o `ffmpeg` no PATH (o `shutil.which("ffmpeg")` do Python),
/// sem lançar processos: percorre as entradas do PATH à procura de
/// `ffmpeg` (ou `ffmpeg.exe` no Windows).
fn procurar_ffmpeg() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for entrada in std::env::split_paths(&path) {
        for nome in ["ffmpeg", "ffmpeg.exe"] {
            let candidato = entrada.join(nome);
            if candidato.is_file() {
                return Some(candidato);
            }
        }
    }
    None
}

/// Corre um comando FFmpeg e espera até `timeout_segs` (o
/// `subprocess.run(..., check=True, timeout=...)` do Python): mata o
/// processo se passar do tempo; erro se a saída for diferente de zero.
fn rodar_ffmpeg(
    ffmpeg: &std::path::Path,
    args: &[&str],
    timeout_segs: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut filho = Command::new(ffmpeg)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let inicio = Instant::now();
    loop {
        match filho.try_wait()? {
            Some(estado) => {
                if estado.success() {
                    return Ok(());
                }
                return Err(format!("ffmpeg saiu com {}", estado).into());
            }
            None => {
                if inicio.elapsed() > Duration::from_secs(timeout_segs) {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    return Err(format!("ffmpeg excedeu {} s", timeout_segs).into());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// Nome de arquivo no padrão dele: `yyyy-MM-dd-HH-mm-ss-XXXXX`.
/// Espelho do `_nome` + `_aleatorio` do Python (2237–2244): data/hora
/// local (aqui UTC do relógio do sistema — ver o relatório da frente
/// R) + 5 caracteres de A–Z0–9.
pub fn nome_arquivo() -> String {
    let (ano, mes, dia, hora, minuto, segundo) = data_hora_agora();
    format!(
        "{:04}-{:02}-{:02}-{:02}-{:02}-{:02}-{}",
        ano,
        mes,
        dia,
        hora,
        minuto,
        segundo,
        aleatorio5()
    )
}

/// Data/hora atual como (ano, mês, dia, hora, minuto, segundo), em UTC.
/// Conversão dias→civil de Howard Hinnant (o `strftime` do Python usa
/// a hora local; ver o relatório da frente R).
fn data_hora_agora() -> (i64, u32, u32, u32, u32, u32) {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    let hora = (resto / 3600) as u32;
    let minuto = ((resto % 3600) / 60) as u32;
    let segundo = (resto % 60) as u32;
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if mes <= 2 {
        ano += 1;
    }
    (ano, mes, dia, hora, minuto, segundo)
}

/// 5 caracteres aleatórios de A–Z0–9 (o `_aleatorio` do Python).
/// xorshift64* com semente de nanos + pid + contador atómico — sem
/// crate `rand` (não está no `Cargo.toml`).
fn aleatorio5() -> String {
    const ALFABETO: &[u8; 36] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    static CONTADOR: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let pid = std::process::id() as u64;
    let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let mut estado = nanos
        ^ pid.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ n.wrapping_mul(0x2545_F491_4F6C_DD1D)
        ^ 0xA076_1D64_78BD_642F;
    if estado == 0 {
        estado = 0x9E37_79B9_7F4A_7C15;
    }
    let mut s = String::with_capacity(5);
    for _ in 0..5 {
        // xorshift64*.
        estado ^= estado >> 12;
        estado ^= estado << 25;
        estado ^= estado >> 27;
        let v = estado.wrapping_mul(0x2545_F491_4F6C_DD1D);
        s.push(ALFABETO[((v >> 32) as usize) % 36] as char);
    }
    s
}
