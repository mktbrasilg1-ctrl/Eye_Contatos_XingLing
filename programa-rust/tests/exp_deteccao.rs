//! EXPERIMENTO — queda de deteção do programa completo vs prova Fase 1.
//!
//! Achado da Fase 3 (§3.4 do RELATORIO_CONSOLIDACAO_FASE3.md): o programa
//! completo deteta menos que a prova nos mesmos vídeos — v03 10% vs 60%,
//! v05 81% vs 100%, v07 28% vs 100%; v01/v02/v04/v06 iguais.
//!
//! Este teste é DIAGNÓSTICO (`#[ignore]` — nunca corre na bateria dos
//! 51 testes): varia UM fator de cada vez e mede a deteção % em cada
//! variante, com o `Detector` do próprio crate.
//!
//! Variantes (vídeos v07, v03, v05 + v02 controlo):
//! - V0 programa: 640x480 (bilinear EXATA do `main.rs`), ts = n*22 ms
//!   (relógio de parede simulado, cadência do loop do programa), cadência
//!   do programa (pular=1: detetar em n ímpar ou quando sem rosto).
//! - V1 resolução: nativa (960x540 / 540x960), resto igual ao V0.
//! - V2 timestamps: 640x480, ts = tempo de vídeo (n*1000/fps), resto = V0.
//! - V3 cadência: 640x480, ts = n*22 ms, detetar em TODOS os quadros.
//! - V4 poc: nativa, ts = tempo de vídeo, todos os quadros — deve
//!   reproduzir a prova (v07 100%, v03 60%, v05 100%); valida o harness.
//! - V5 ts-grande: nativa, ts = 1_000_000 + tempo de vídeo, todos os
//!   quadros — testa se a MAGNITUDE absoluta do timestamp importa.
//! - V0r parede-real (só v07): 640x480, ts = relógio de parede REAL com
//!   pausa para ~22 ms/quadro, cadência do programa — confirma que o
//!   ts sintético do V0 replica o programa.
//!
//! Métricas por variante: tentativas (chamadas a `detectar`), acertos
//! diretos (chamadas que devolveram rosto), deteção direta % (por
//! chamada), cobertura % (quadros com `pontos.is_some()` — deteção OU
//! reuso, a MESMA métrica do programa, `main.rs:1126`), maior série
//! seguida de falhas.
//!
//! Correr: `cargo test --release --test exp_deteccao -- --ignored --nocapture`

use contato_visual::deteccao::{Detector, FonteVideo};
use contato_visual::tipos::Quadro;
use std::path::Path;
use std::time::{Duration, Instant};

const VIDEOS_DIR: &str =
    "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos";
const MODELO: &str =
    "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task";

/// (nome curto, ficheiro, largura nativa, altura nativa, fps, quadros)
/// O nº de quadros é do ffprobe (nb_frames) — o `FonteVideo` faz LOOP
/// infinito no arquivo (nunca devolve None no fim normal), por isso o
/// harness TEM de parar ao fim de N quadros.
const VIDEOS: [(&str, &str, u32, u32, f64, usize); 4] = [
    ("v07", "v07_lado_oculos.mp4", 540, 960, 25.0, 500),
    ("v03", "v03_fone_tela.mp4", 960, 540, 25.0, 488),
    ("v05", "v05_oculos_tela.mp4", 960, 540, 25.0, 500),
    ("v02", "v02_olhando_tela.mp4", 960, 540, 25.0, 396),
];

/// Amostra bilinear com a borda presa — CÓPIA EXATA da
/// `amostrar_bilinear_rgb` do `main.rs` (diagnóstico: o V0 tem de
/// redimensionar exatamente como o programa).
fn amostrar_bilinear_rgb(rgb: &[u8], largura: u32, altura: u32, x: f64, y: f64) -> [u8; 3] {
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

/// Redimensiona um quadro RGB (bilinear) — CÓPIA EXATA da
/// `redimensionar_rgb` do `main.rs`.
fn redimensionar_rgb(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == nova_larg && h == nova_alt {
        return quadro.clone();
    }
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    let ex = w as f64 / nova_larg as f64;
    let ey = h as f64 / nova_alt as f64;
    for y in 0..nova_alt {
        for x in 0..nova_larg {
            let sx = (x as f64 + 0.5) * ex - 0.5;
            let sy = (y as f64 + 0.5) * ey - 0.5;
            let px = amostrar_bilinear_rgb(&quadro.rgb, w, h, sx, sy);
            let i = saida.indice(x, y);
            saida.rgb[i] = px[0];
            saida.rgb[i + 1] = px[1];
            saida.rgb[i + 2] = px[2];
        }
    }
    saida
}

#[derive(Clone, Copy, PartialEq)]
enum FonteTs {
    /// n * 22 ms — relógio de parede simulado (cadência do loop do programa).
    Parede22,
    /// n * 1000 / fps — tempo de vídeo (a prova).
    Video,
    /// 1_000_000 + tempo de vídeo — magnitude absoluta grande.
    Grande,
}

#[derive(Clone, Copy, PartialEq)]
enum Cadencia {
    /// Regra do programa (pular=1): n ímpar ou sem rosto.
    Programa,
    /// Todos os quadros (a prova).
    Todos,
}

struct Resultado {
    quadros: usize,
    tentativas: usize,
    acertos: usize,
    cobertura: usize,
    maior_falha: usize,
    ms_det_total: f64,
}

fn correr_variante(
    video_arq: &str,
    fps: f64,
    total_quadros: usize,
    redimensionar: bool,
    ts: FonteTs,
    cadencia: Cadencia,
) -> Resultado {
    let caminho = Path::new(VIDEOS_DIR).join(video_arq);
    let mut fonte = FonteVideo::abrir(&caminho).expect("abrir vídeo");
    let mut det = Detector::novo(Path::new(MODELO)).expect("criar detector");
    let mut pontos: Option<Vec<contato_visual::tipos::Ponto>> = None;
    let mut r = Resultado {
        quadros: 0,
        tentativas: 0,
        acertos: 0,
        cobertura: 0,
        maior_falha: 0,
        ms_det_total: 0.0,
    };
    let mut falha_corrente = 0usize;
    let mut n: u64 = 0; // quadro_n do programa (começa em 1)
    while r.quadros < total_quadros {
        let Some(bruto) = fonte.ler_quadro() else {
            break;
        };
        n += 1;
        let quadro = if redimensionar {
            redimensionar_rgb(&bruto, 640, 480)
        } else {
            bruto
        };
        let ts_ms: i64 = match ts {
            FonteTs::Parede22 => (n as i64) * 22,
            FonteTs::Video => (n as f64 * 1000.0 / fps) as i64,
            FonteTs::Grande => 1_000_000 + (n as f64 * 1000.0 / fps) as i64,
        };
        let detectar_agora = match cadencia {
            Cadencia::Programa => n % 2 == 1 || pontos.is_none(),
            Cadencia::Todos => true,
        };
        if detectar_agora {
            let t = Instant::now();
            let res = det.detectar(&quadro, ts_ms).expect("detectar");
            r.ms_det_total += t.elapsed().as_secs_f64() * 1000.0;
            r.tentativas += 1;
            match res {
                Some(p) => {
                    r.acertos += 1;
                    pontos = Some(p);
                }
                None => {
                    pontos = None;
                }
            }
        }
        if pontos.is_some() {
            r.cobertura += 1;
            falha_corrente = 0;
        } else {
            falha_corrente += 1;
            if falha_corrente > r.maior_falha {
                r.maior_falha = falha_corrente;
            }
        }
        r.quadros += 1;
    }
    r
}

/// V0r — parede REAL com pausa para ~22 ms/quadro (só v07): confirma que
/// o ts sintético n*22 do V0 replica o programa.
fn correr_variante_parede_real(video_arq: &str, fps: f64, total_quadros: usize) -> Resultado {
    let _ = fps;
    let caminho = Path::new(VIDEOS_DIR).join(video_arq);
    let mut fonte = FonteVideo::abrir(&caminho).expect("abrir vídeo");
    let mut det = Detector::novo(Path::new(MODELO)).expect("criar detector");
    let mut pontos: Option<Vec<contato_visual::tipos::Ponto>> = None;
    let mut r = Resultado {
        quadros: 0,
        tentativas: 0,
        acertos: 0,
        cobertura: 0,
        maior_falha: 0,
        ms_det_total: 0.0,
    };
    let mut falha_corrente = 0usize;
    let mut n: u64 = 0;
    let inicio = Instant::now();
    while r.quadros < total_quadros {
        let Some(bruto) = fonte.ler_quadro() else {
            break;
        };
        n += 1;
        let quadro = redimensionar_rgb(&bruto, 640, 480);
        let ts_ms = inicio.elapsed().as_millis() as i64;
        let detectar_agora = n % 2 == 1 || pontos.is_none();
        if detectar_agora {
            let t = Instant::now();
            let res = det.detectar(&quadro, ts_ms).expect("detectar");
            r.ms_det_total += t.elapsed().as_secs_f64() * 1000.0;
            r.tentativas += 1;
            match res {
                Some(p) => {
                    r.acertos += 1;
                    pontos = Some(p);
                }
                None => {
                    pontos = None;
                }
            }
        }
        if pontos.is_some() {
            r.cobertura += 1;
            falha_corrente = 0;
        } else {
            falha_corrente += 1;
            if falha_corrente > r.maior_falha {
                r.maior_falha = falha_corrente;
            }
        }
        r.quadros += 1;
        // Pausa para o loop durar ~22 ms/quadro, como o programa.
        let alvo = Duration::from_millis(22 * n);
        let decorrido = inicio.elapsed();
        if alvo > decorrido {
            std::thread::sleep(alvo - decorrido);
        }
    }
    r
}

fn imprimir(video: &str, variante: &str, r: &Resultado) {
    let direta = if r.tentativas > 0 {
        100.0 * r.acertos as f64 / r.tentativas as f64
    } else {
        0.0
    };
    let cobertura = if r.quadros > 0 {
        100.0 * r.cobertura as f64 / r.quadros as f64
    } else {
        0.0
    };
    let ms_det = if r.tentativas > 0 {
        r.ms_det_total / r.tentativas as f64
    } else {
        0.0
    };
    println!(
        "{:<4} {:<10} quadros={:>3} tentativas={:>3} acertos={:>3} direta={:>5.1}% cobertura={:>5.1}% maior_falha={:>3} ms_det={:.1}",
        video, variante, r.quadros, r.tentativas, r.acertos, direta, cobertura, r.maior_falha, ms_det
    );
}

#[test]
#[ignore]
fn experimento_queda_deteccao() {
    println!("vídeo variante   quadros tentativas acertos direta cobertura maior_falha ms_det");
    println!("---- ----------  ------- ---------- ------- ------ --------- ----------- ------");
    for (nome, arq, _w, _h, fps, total) in VIDEOS {
        // V0 — programa (linha de base: deve reproduzir ~28% v07, ~10% v03, ~81% v05).
        let r = correr_variante(arq, fps, total, true, FonteTs::Parede22, Cadencia::Programa);
        imprimir(nome, "V0-programa", &r);
        // V1 — só a resolução muda (nativa).
        let r = correr_variante(arq, fps, total, false, FonteTs::Parede22, Cadencia::Programa);
        imprimir(nome, "V1-resolucao", &r);
        // V2 — só os timestamps mudam (tempo de vídeo).
        let r = correr_variante(arq, fps, total, true, FonteTs::Video, Cadencia::Programa);
        imprimir(nome, "V2-timestamps", &r);
        // V3 — só a cadência muda (todos os quadros).
        let r = correr_variante(arq, fps, total, true, FonteTs::Parede22, Cadencia::Todos);
        imprimir(nome, "V3-cadencia", &r);
        // V4 — prova (nativa + tempo de vídeo + todos): validação do harness.
        let r = correr_variante(arq, fps, total, false, FonteTs::Video, Cadencia::Todos);
        imprimir(nome, "V4-poc", &r);
        // V5 — magnitude absoluta do timestamp.
        let r = correr_variante(arq, fps, total, false, FonteTs::Grande, Cadencia::Todos);
        imprimir(nome, "V5-ts-grande", &r);
        println!();
    }
    // V0r — parede real, só v07 (sanidade do ts sintético).
    let r = correr_variante_parede_real("v07_lado_oculos.mp4", 25.0, 500);
    imprimir("v07", "V0r-parede", &r);
    println!();
    println!("Referências: programa C1 — v07 26,6-30,4% / v03 9,0-10,7% / v05 81,2% / v02 99,7%;");
    println!("prova Fase 1 — v07 100% / v03 60,0% / v05 100% / v02 100%.");
}
