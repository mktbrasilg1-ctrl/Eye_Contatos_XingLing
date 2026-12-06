//! Prova de conceito — Fase 1 da migração Rust (teste-03/poc).
//!
//! Rota primária: crate `mediapipe` 0.1.0 (Tasks C API, MediaPipe 0.10.35),
//! mesmo bundle `face_landmarker.task`, mesmos 478 landmarks do Python v1.2.
//!
//! O que este programa faz (e o que NÃO faz):
//! - Decodifica cada um dos 7 vídeos com o ffmpeg CLI (rawvideo rgb24,
//!   quadro a quadro via pipe — NUNCA carrega o vídeo inteiro na RAM) e
//!   roda `detect_for_video` em cada quadro, com as MESMAS opções do Python
//!   v1.2: `running_mode=VIDEO`, `num_faces=1`, delegate CPU, confianças
//!   padrão do MediaPipe (detecção 0,5 / presença 0,5 / tracking IoU 0,5).
//! - Mede por vídeo: detecção %, ms/quadro (média/p50/p90, sem o 1º quadro
//!   de warmup), quadros/s do loop de detecção, nº de landmarks do 1º rosto.
//! - Grava os landmarks de cada quadro em `<saida>/landmarks_<video>.bin`:
//!   f32 little-endian, layout [quadro][478][x, y, z] em PIXELS, com a
//!   MESMA conversão do Python (`x*w, y*h, z*w`). Quadro sem detecção =
//!   478×3 NaN. É esse arquivo que o `comparar.py` usa para a diferença
//!   Rust vs Python (o Python não guarda landmarks em nenhum JSON — ver
//!   `dump_landmarks_python.py`).
//! - Fase B (opcional, `--com-warp`): `warp.onnx` via crate `ort`
//!   (load-dynamic), 100 inferências com entrada zero, verificando que a
//!   saída `flow` é zero — igual ao teste da avaliação.
//! - Pico de memória: lido de /proc/self/status (VmHWM) no fim. O
//!   `/usr/bin/time -v` pedido nas instruções NÃO EXISTE neste servidor
//!   (verificado 2026-12-05) — o VmHWM é o substituto documentado.
//! - NÃO compara nada sozinho: a comparação e o veredito PASSA/FALHA são
//!   do `comparar.py`, contra os limites decididos (média ≤ 2 px, máx ≤ 8 px,
//!   detecção ± 2 pp, ms/quadro 7,8–14,0, pico ≤ 1 GB).
//!
//! Uso:
//!   poc_fase1 [--videos DIR] [--modelo ARQ] [--warp ARQ] [--saida DIR]
//!             [--max-quadros N] [--fumaca] [--com-warp]
//!
//! Variáveis de ambiente:
//!   ORT_DYLIB_PATH — caminho da libonnxruntime.so (só para --com-warp).
//!   MEDIAPIPE_LIB  — se setada, o crate usa essa lib em vez de baixar o
//!                    wheel oficial PyPI na 1ª execução (download com
//!                    SHA-256 fixado em código, cache em $XDG_CACHE_HOME).

use mediapipe::{
    Confidence, Delegate, FaceLandmarker, Image, IouThreshold, ModelSource, Size, Timestamp,
};
use ort::session::Session;
use ort::value::Tensor;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

const VIDEOS: [&str; 7] = [
    "v01_videoconferencia.mp4",
    "v02_olhando_tela.mp4",
    "v03_fone_tela.mp4",
    "v04_telefone_tela.mp4",
    "v05_oculos_tela.mp4",
    "v06_oculos_luz_fraca.mp4",
    "v07_lado_oculos.mp4",
];
const N_LANDMARKS: usize = 478;

// Detecção de referência do Python v1.2 (medida, nos 7 vídeos, na ordem v01–v07).
const DETECCAO_PYTHON_PCT: [f64; 7] = [0.0, 100.0, 37.3, 100.0, 96.0, 99.3, 65.7];

struct Args {
    videos_dir: PathBuf,
    modelo: PathBuf,
    warp: PathBuf,
    saida: PathBuf,
    max_quadros: usize, // 0 = todos
    fumaca: bool,
    com_warp: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        videos_dir: PathBuf::from(
            "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos",
        ),
        modelo: PathBuf::from(
            "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task",
        ),
        warp: PathBuf::from(
            "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/warp.onnx",
        ),
        saida: PathBuf::from("/home/hatch/workspace/prototipo-teste/teste-03/poc/resultados"),
        max_quadros: 0,
        fumaca: false,
        com_warp: false,
    };
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--videos" => a.videos_dir = PathBuf::from(it.next().expect("--videos precisa de valor")),
            "--modelo" => a.modelo = PathBuf::from(it.next().expect("--modelo precisa de valor")),
            "--warp" => a.warp = PathBuf::from(it.next().expect("--warp precisa de valor")),
            "--saida" => a.saida = PathBuf::from(it.next().expect("--saida precisa de valor")),
            "--max-quadros" => {
                a.max_quadros = it
                    .next()
                    .expect("--max-quadros precisa de valor")
                    .parse()
                    .expect("--max-quadros precisa ser número")
            }
            "--fumaca" => a.fumaca = true,
            "--com-warp" => a.com_warp = true,
            "--ajuda" | "-h" | "--help" => {
                eprintln!("uso: poc_fase1 [--videos DIR] [--modelo ARQ] [--warp ARQ] [--saida DIR] [--max-quadros N] [--fumaca] [--com-warp]");
                std::process::exit(0);
            }
            outro => panic!("argumento desconhecido: {outro} (use --ajuda)"),
        }
    }
    a
}

fn stats(mut ms: Vec<f64>) -> (f64, f64, f64, f64) {
    // (média, p50, p90, máx). Vetor vazio -> zeros.
    if ms.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = ms.iter().sum::<f64>() / ms.len() as f64;
    let p50 = ms[ms.len() / 2];
    let p90 = ms[((ms.len() as f64 * 0.9) as usize).saturating_sub(1).min(ms.len() - 1)];
    let max = ms[ms.len() - 1];
    (mean, p50, p90, max)
}

/// Lê /proc/self/status e devolve o pico de RSS (VmHWM) em MB.
fn pico_memoria_mb() -> f64 {
    let s = fs::read_to_string("/proc/self/status").unwrap_or_default();
    for linha in s.lines() {
        if let Some(resto) = linha.strip_prefix("VmHWM:") {
            let kb: f64 = resto
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            return kb / 1024.0;
        }
    }
    0.0
}

struct InfoVideo {
    largura: usize,
    altura: usize,
    fps: f64,
    quadros: usize, // nb_frames do ffprobe (0 se indisponível)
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
    let mut largura = 0usize;
    let mut altura = 0usize;
    let mut fps = 25.0f64;
    let mut quadros = 0usize;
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
                    if d > 0.0 {
                        fps = n / d;
                    }
                }
            }
            "nb_frames" => quadros = valor.parse().unwrap_or(0),
            _ => {}
        }
    }
    if largura == 0 || altura == 0 {
        return Err(format!("ffprobe não devolveu dimensões de {}", caminho.display()).into());
    }
    Ok(InfoVideo {
        largura,
        altura,
        fps,
        quadros,
    })
}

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

/// Processa um vídeo: decodifica quadro a quadro e detecta. Devolve
/// (quadros lidos, quadros com detecção, nº de landmarks do 1º rosto com
/// detecção, tempos de detect_for_video em ms, tempo de parede do loop em s).
/// Se `dump` for Some, grava os landmarks de cada quadro no .bin
/// (f32 LE, [quadro][478][x,y,z] em pixels; NaN quando sem detecção).
fn processar_video(
    lm: &mut FaceLandmarker,
    caminho: &Path,
    info: &InfoVideo,
    max_quadros: usize,
    mut dump: Option<&mut BufWriter<File>>,
) -> Result<(usize, usize, usize, Vec<f64>, f64), Box<dyn std::error::Error>> {
    let frame_bytes = info.largura * info.altura * 3;
    let mut child = abrir_ffmpeg(caminho)?;
    let mut stdout = child.stdout.take().expect("ffmpeg sem stdout");
    let mut buf = vec![0u8; frame_bytes];
    let mut tempos: Vec<f64> = Vec::new();
    let mut lidos = 0usize;
    let mut detectados = 0usize;
    let mut n_landmarks = 0usize;
    let t_loop = Instant::now();
    loop {
        if max_quadros > 0 && lidos >= max_quadros {
            break;
        }
        match stdout.read_exact(&mut buf) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e.into()),
        }
        let img = Image::from_rgb(
            Size {
                width: info.largura as u32,
                height: info.altura as u32,
            },
            &buf,
        )?;
        // Timestamp igual ao do Python: tempo do vídeo em ms, sempre crescente.
        // v04 é 30 fps (passo 33 ms); os demais 25 fps (passo 40 ms).
        let ts_ms = (lidos as f64 * 1000.0 / info.fps) as i64;
        let t = Instant::now();
        let res = lm.detect_for_video(&img, Timestamp::from_millis(ts_ms))?;
        tempos.push(t.elapsed().as_secs_f64() * 1000.0);
        if let Some(primeiro) = res.landmarks.first() {
            detectados += 1;
            if n_landmarks == 0 {
                n_landmarks = primeiro.len();
            }
            if let Some(w) = dump.as_deref_mut() {
                for p in primeiro.iter() {
                    // MESMA conversão do Python (contato_visual.py, achar):
                    // (p.x * w, p.y * h, p.z * w).
                    let x = p.point.x() * info.largura as f32;
                    let y = p.point.y() * info.altura as f32;
                    let z = p.point.z() * info.largura as f32;
                    w.write_all(&x.to_le_bytes())?;
                    w.write_all(&y.to_le_bytes())?;
                    w.write_all(&z.to_le_bytes())?;
                }
                // Se o rosto tiver menos de 478 pontos, completa com NaN
                // para manter o layout fixo [478][3] por quadro.
                for _ in primeiro.len()..N_LANDMARKS {
                    for _ in 0..3 {
                        w.write_all(&f32::NAN.to_le_bytes())?;
                    }
                }
            }
        } else if let Some(w) = dump.as_deref_mut() {
            for _ in 0..N_LANDMARKS * 3 {
                w.write_all(&f32::NAN.to_le_bytes())?;
            }
        }
        lidos += 1;
    }
    let parede_s = t_loop.elapsed().as_secs_f64();
    // Fecha o ffmpeg: mata o processo (ele pode estar esperando mais saída).
    let _ = child.kill();
    let _ = child.wait();
    Ok((lidos, detectados, n_landmarks, tempos, parede_s))
}

fn criar_landmarker(modelo: &Path) -> Result<FaceLandmarker, Box<dyn std::error::Error>> {
    // Na 1ª execução o crate baixa o libmediapipe (~34 MB) do wheel oficial
    // PyPI e verifica o SHA-256 fixado em código (loader.rs). Ver
    // RUST_AVALIACAO.md §1.1. MEDIAPIPE_LIB aponta uma lib própria.
    let lm = FaceLandmarker::builder(ModelSource::path(modelo))
        .delegate(Delegate::Cpu)
        .num_faces(NonZeroU32::new(1).unwrap())
        .min_face_detection_confidence(Confidence::HALF)
        .min_face_presence_confidence(Confidence::HALF)
        .min_tracking_confidence(IouThreshold::HALF)
        .build_for_video()?;
    Ok(lm)
}

/// Fase B: warp.onnx via ort (load-dynamic), igual ao teste da avaliação.
fn fase_warp(warp: &Path) -> Result<(f64, f64, f64), Box<dyn std::error::Error>> {
    let dylib = env::var("ORT_DYLIB_PATH").map_err(|_| {
        "ORT_DYLIB_PATH não setada — aponte para libonnxruntime.so.1.32.0 (ver Cargo.toml)"
    })?;
    if !Path::new(&dylib).exists() {
        return Err(format!("ORT_DYLIB_PATH aponta arquivo inexistente: {dylib}").into());
    }
    let t0 = Instant::now();
    let env_ort = ort::init().with_name("poc_fase1").build()?;
    let mut session = Session::builder(&env_ort)?.commit_from_file(warp)?;
    println!(
        "FASE B: sessao ort warp.onnx criada em {:.1} ms",
        t0.elapsed().as_secs_f64() * 1000.0
    );
    for input in session.inputs() {
        println!("FASE B: input {} {:?}", input.name(), input.dtype());
    }
    for output in session.outputs() {
        println!("FASE B: output {} {:?}", output.name(), output.dtype());
    }
    let img = Tensor::from_array(ndarray::Array4::<f32>::zeros((1, 3, 64, 96)))?;
    let turn = Tensor::from_array(ndarray::Array2::<f32>::zeros((1, 2)))?;
    let _ = session.run(ort::inputs!["img" => img.clone(), "turn" => turn.clone()])?; // warmup
    let mut tempos: Vec<f64> = Vec::with_capacity(100);
    for _ in 0..100 {
        let t = Instant::now();
        let outputs = session.run(ort::inputs!["img" => img.clone(), "turn" => turn.clone()])?;
        tempos.push(t.elapsed().as_secs_f64() * 1000.0);
        let (shape, data) = outputs["flow"].try_extract_tensor::<f32>()?;
        assert_eq!(shape.num_elements(), 2 * 64 * 96);
        assert!(
            data.iter().all(|&v| v == 0.0),
            "saida com entrada zero devia ser zero"
        );
    }
    let (mean, p50, p90, _) = stats(tempos);
    println!(
        "FASE B: warp.onnx 100 inferencias (entrada zero): media={:.2} ms p50={:.2} ms p90={:.2} ms; flow zero confirmado",
        mean, p50, p90
    );
    Ok((mean, p50, p90))
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args();
    fs::create_dir_all(&args.saida)?;
    if !args.modelo.exists() {
        return Err(format!("modelo não encontrado: {}", args.modelo.display()).into());
    }

    let t0 = Instant::now();
    let mut lm = criar_landmarker(&args.modelo)?;
    println!(
        "FaceLandmarker criado em {:.1} ms (inclui download/cache do libmediapipe na 1a vez)",
        t0.elapsed().as_secs_f64() * 1000.0
    );

    // ---------- FUMAÇA: 1 quadro do v02, só para provar que o crate funciona ----------
    if args.fumaca {
        let video = args.videos_dir.join("v02_olhando_tela.mp4");
        let info = info_video(&video)?;
        println!(
            "FUMACA: {} ({}x{}, {:.0} fps, {} quadros no arquivo)",
            video.display(),
            info.largura,
            info.altura,
            info.fps,
            info.quadros
        );
        let (lidos, detectados, n_lm, tempos, _) =
            processar_video(&mut lm, &video, &info, 1, None)?;
        println!(
            "FUMACA: quadros={} detectados={} landmarks={} ms/quadro={:.2}",
            lidos,
            detectados,
            n_lm,
            tempos.first().copied().unwrap_or(0.0)
        );
        if detectados == 0 {
            println!("FUMACA: AVISO — nenhum rosto no 1o quadro do v02 (o Python detecta 100% nele)");
        } else {
            println!("FUMACA: OK — crate mediapipe 0.1.0 carrega o bundle e detecta");
        }
        println!("FUMACA: pico de memoria (VmHWM) = {:.1} MB", pico_memoria_mb());
        return Ok(());
    }

    // ---------- COMPARAÇÃO: os 7 vídeos ----------
    let mut linhas_json = String::new();
    linhas_json.push_str("{\n  \"programa\": \"poc_fase1\",\n  \"crate_mediapipe\": \"0.1.0\",\n  \"modelo\": \"");
    linhas_json.push_str(&json_escape(&args.modelo.display().to_string()));
    linhas_json.push_str("\",\n  \"limites\": {\"dif_media_px_max\": 2.0, \"dif_max_px_max\": 8.0, \"deteccao_pp_max\": 2.0, \"ms_quadro_python\": [7.8, 14.0], \"pico_memoria_mb_max\": 1024.0},\n  \"referencia_python_v12_deteccao_pct\": [0.0, 100.0, 37.3, 100.0, 96.0, 99.3, 65.7],\n  \"videos\": [\n");

    for (i, nome) in VIDEOS.iter().enumerate() {
        let caminho = args.videos_dir.join(nome);
        let info = info_video(&caminho)?;
        // Landmarker novo por vídeo: o `detect_for_video` exige timestamps
        // sempre crescentes; reutilizar o mesmo entre vídeos reiniciaria o
        // relógio em 0 e o MediaPipe recusaria ("Input timestamp must be
        // monotonically increasing"). Também isola o rastreador por vídeo,
        // como o Python deveria fazer (agenda v1.3, item 11).
        let mut lm_video = criar_landmarker(&args.modelo)?;
        let bin_path = args.saida.join(format!("landmarks_{}.bin", nome.trim_end_matches(".mp4")));
        let mut dump_arq = BufWriter::new(File::create(&bin_path)?);
        let (lidos, detectados, n_lm, tempos, parede_s) =
            processar_video(&mut lm_video, &caminho, &info, args.max_quadros, Some(&mut dump_arq))?;
        drop(dump_arq);
        let warmup = tempos.first().copied().unwrap_or(0.0);
        let (mean, p50, p90, max) = stats(tempos.get(1..).unwrap_or(&[]).to_vec());
        let det_pct = if lidos > 0 {
            100.0 * detectados as f64 / lidos as f64
        } else {
            0.0
        };
        let fps_medido = if parede_s > 0.0 {
            lidos as f64 / parede_s
        } else {
            0.0
        };
        println!(
            "{}: {}x{} {:.0}fps quadros={} detecao={}/{} ({:.1}%, Python {:.1}%) landmarks={} ms/quadro media={:.2} p50={:.2} p90={:.2} max={:.2} warmup={:.2} fps_loop={:.1}",
            nome, info.largura, info.altura, info.fps, lidos, detectados, lidos, det_pct,
            DETECCAO_PYTHON_PCT[i], n_lm, mean, p50, p90, max, warmup, fps_medido
        );
        linhas_json.push_str(&format!(
            "    {{\"video\": \"{}\", \"largura\": {}, \"altura\": {}, \"fps\": {}, \"quadros\": {}, \"detectados\": {}, \"deteccao_pct\": {:.2}, \"deteccao_python_pct\": {}, \"landmarks\": {}, \"ms_media\": {:.3}, \"ms_p50\": {:.3}, \"ms_p90\": {:.3}, \"ms_max\": {:.3}, \"ms_warmup\": {:.3}, \"fps_loop\": {:.2}}}{}\n",
            nome, info.largura, info.altura, info.fps, lidos, detectados, det_pct,
            DETECCAO_PYTHON_PCT[i], n_lm, mean, p50, p90, max, warmup, fps_medido,
            if i + 1 == VIDEOS.len() { "" } else { "," }
        ));
    }

    // ---------- Fase B (warp), só com --com-warp ----------
    let mut warp_json = String::from("null");
    if args.com_warp {
        match fase_warp(&args.warp) {
            Ok((mean, p50, p90)) => {
                warp_json = format!(
                    "{{\"ms_media\": {:.3}, \"ms_p50\": {:.3}, \"ms_p90\": {:.3}, \"flow_zero\": true}}",
                    mean, p50, p90
                );
            }
            Err(e) => {
                println!("FASE B: FALHOU — {e}");
                warp_json = format!("{{\"erro\": \"{}\"}}", json_escape(&e.to_string()));
            }
        }
    }

    linhas_json.push_str(&format!(
        "  ],\n  \"warp\": {},\n  \"pico_memoria_mb\": {:.1}\n}}\n",
        warp_json,
        pico_memoria_mb()
    ));
    let json_path = args.saida.join("resultados_fase1.json");
    fs::write(&json_path, &linhas_json)?;
    println!("JSON escrito em {}", json_path.display());
    println!("Pico de memoria (VmHWM) = {:.1} MB", pico_memoria_mb());
    println!("OK");
    Ok(())
}
