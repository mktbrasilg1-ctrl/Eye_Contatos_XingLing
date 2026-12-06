//! DIAGNÓSTICO DO p90 DO v06 — medição, não teste passa/falha.
//!
//! A bateria pós-fix deixou o v06 com p90 35,8 ms nos dois modos warp
//! (médias bem: 22,1/23,9 ms) — o único vídeo acima dos 33 ms, nas duas
//! baterias. Este harness repete o v06 (e o v02 como controlo) pelas
//! peças reais do programa — `FonteVideo`, `Detector` (nativo, cadência
//! `pular=1`), `Corretor::corrigir`, `desenhar_contorno` — e mede cada
//! fase por quadro, para dizer QUE fase é lenta e em QUE quadros.
//!
//! O `ms` do binário começa DEPOIS de `ler_quadro` (o `t0` do loop): o
//! total aqui é medido da mesma forma (descodificação à parte, só para
//! contexto). Correr:
//! `cargo test --release --test diagnostico_v06 -- --test-threads=1 --nocapture --ignored`

use contato_visual::config::Config;
use contato_visual::correcao::Corretor;
use contato_visual::deteccao::{Detector, FonteVideo};
use contato_visual::overlay;
use contato_visual::tipos::{escalar_pontos, Modo, Ponto, Quadro};
use std::path::Path;
use std::time::Instant;

const VIDEOS_DIR: &str =
    "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos";
const MODELO: &str =
    "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task";
const ORT_DYLIB: &str =
    "/home/hatch/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0";

fn garantir_ort() {
    if Path::new(ORT_DYLIB).exists() {
        std::env::set_var("ORT_DYLIB_PATH", ORT_DYLIB);
    }
}

/// Cópia do `redimensionar_rgb` de `main.rs` (bilinear separável —
/// o fix do p90 do v06; saída byte a byte igual à versão escalar).
fn redimensionar_rgb(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == nova_larg && h == nova_alt {
        return quadro.clone();
    }
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    let ex = w as f64 / nova_larg as f64;
    let ey = h as f64 / nova_alt as f64;
    let mut colunas: Vec<(usize, usize, f64)> = Vec::with_capacity(nova_larg as usize);
    for x in 0..nova_larg {
        let sx = ((x as f64 + 0.5) * ex - 0.5).clamp(0.0, w as f64 - 1.0);
        let x0 = sx.floor() as usize;
        let x1 = (x0 + 1).min(w as usize - 1);
        colunas.push((x0, x1, sx - x0 as f64));
    }
    let mut linhas: Vec<(usize, usize, f64)> = Vec::with_capacity(nova_alt as usize);
    for y in 0..nova_alt {
        let sy = ((y as f64 + 0.5) * ey - 0.5).clamp(0.0, h as f64 - 1.0);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(h as usize - 1);
        linhas.push((y0, y1, sy - y0 as f64));
    }
    let rgb = &quadro.rgb;
    let lw = w as usize;
    for y in 0..nova_alt as usize {
        let (y0, y1, fy) = linhas[y];
        let base_y0 = y0 * lw * 3;
        let base_y1 = y1 * lw * 3;
        let fy1 = 1.0 - fy;
        for x in 0..nova_larg as usize {
            let (x0, x1, fx) = colunas[x];
            let fx1 = 1.0 - fx;
            let b00 = base_y0 + x0 * 3;
            let b10 = base_y0 + x1 * 3;
            let b01 = base_y1 + x0 * 3;
            let b11 = base_y1 + x1 * 3;
            let i = (y * nova_larg as usize + x) * 3;
            for c in 0..3 {
                let v = rgb[b00 + c] as f64 * fx1 * fy1
                    + rgb[b10 + c] as f64 * fx * fy1
                    + rgb[b01 + c] as f64 * fx1 * fy
                    + rgb[b11 + c] as f64 * fx * fy;
                saida.rgb[i + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    saida
}

fn pct(v: &[f64], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = (p / 100.0 * (s.len() - 1) as f64).round() as usize;
    s[idx.min(s.len() - 1)]
}

fn media(v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.iter().sum::<f64>() / v.len() as f64
}

struct QuadroMedido {
    n: usize,
    total: f64,
    resize: f64,
    det: f64,
    corr: f64,
    contorno: f64,
    detetou: bool,     // quadro com deteção (não hold)
    tem_rosto: bool,   // pontos presentes (detetados ou hold)
}

fn replay(video: &str, fps: f64, total: usize, modo: Modo) -> Vec<QuadroMedido> {
    garantir_ort();
    let caminho = Path::new(VIDEOS_DIR).join(video);
    let mut fonte = FonteVideo::abrir(&caminho).expect("abrir vídeo");
    let mut det = Detector::novo(Path::new(MODELO)).expect("criar detector");
    let mut cfg = Config::default();
    cfg.modo = modo;
    let mut corr = Corretor::novo(&cfg).expect("Corretor::novo");
    corr.definir_contato(true);
    let mut pontos: Option<Vec<Ponto>> = None;
    let mut out = Vec::with_capacity(total);
    let mut n: u64 = 0;
    while out.len() < total {
        let t_dec = Instant::now();
        let Some(bruto) = fonte.ler_quadro() else {
            break;
        };
        let _ms_dec = t_dec.elapsed().as_secs_f64() * 1000.0;
        n += 1;
        // t0 do loop: o ms do binário começa aqui (depois de ler).
        let t0 = Instant::now();
        let t = Instant::now();
        let quadro = redimensionar_rgb(&bruto, 640, 480);
        let ms_resize = t.elapsed().as_secs_f64() * 1000.0;
        let ts_ms = (n as i64) * 22; // parede ~22 ms/quadro (V0r provou)
        let detectar_agora = n % 2 == 1 || pontos.is_none();
        let t = Instant::now();
        let mut detetou = false;
        if detectar_agora {
            let res = det.detectar(&bruto, ts_ms).expect("detectar");
            match res {
                Some(p) => {
                    let fx = 640.0f32 / bruto.largura as f32;
                    let fy = 480.0f32 / bruto.altura as f32;
                    pontos = Some(escalar_pontos(p, fx, fy));
                    detetou = true;
                }
                None => pontos = None,
            }
        }
        let ms_det = t.elapsed().as_secs_f64() * 1000.0;
        let tempo_s = n as f64 / fps;
        let t = Instant::now();
        let mut saida = corr.corrigir(&quadro, pontos.as_deref(), tempo_s);
        let ms_corr = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        if let Some(p) = &pontos {
            overlay::desenhar_contorno(&mut saida, p);
        }
        let ms_contorno = t.elapsed().as_secs_f64() * 1000.0;
        let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
        out.push(QuadroMedido {
            n: n as usize,
            total: total_ms,
            resize: ms_resize,
            det: ms_det,
            corr: ms_corr,
            contorno: ms_contorno,
            detetou,
            tem_rosto: pontos.is_some(),
        });
    }
    let est = corr.estatisticas();
    eprintln!(
        "  [{} {:?}] reuso_mapa={:?} plano_b={} overlay_perfil={} detetados={}",
        video,
        modo,
        est.vezes_reuso,
        est.vezes_plano_b,
        est.vezes_overlay_perfil,
        out.iter().filter(|q| q.tem_rosto).count()
    );
    out
}

fn relatorio(rotulo: &str, ms: &[QuadroMedido]) {
    let todos: Vec<f64> = ms.iter().map(|q| q.total).collect();
    let sem_aquecimento: Vec<f64> = ms.iter().skip(10).map(|q| q.total).collect();
    let det: Vec<f64> = ms.iter().map(|q| q.det).collect();
    let corr: Vec<f64> = ms.iter().map(|q| q.corr).collect();
    let resize: Vec<f64> = ms.iter().map(|q| q.resize).collect();
    let contorno: Vec<f64> = ms.iter().map(|q| q.contorno).collect();
    let lentos: Vec<&QuadroMedido> = ms.iter().filter(|q| q.total > 33.0).collect();
    let det_quadros: Vec<f64> = ms
        .iter()
        .filter(|q| q.detetou)
        .map(|q| q.total)
        .collect();
    let hold_quadros: Vec<f64> = ms
        .iter()
        .filter(|q| !q.detetou && q.tem_rosto)
        .map(|q| q.total)
        .collect();
    eprintln!("== {rotulo} (n={}) ==", ms.len());
    eprintln!(
        "  total: media {:.1} | p50 {:.1} | p90 {:.1} | p99 {:.1} | max {:.1} | sem-aquec media {:.1} p90 {:.1}",
        media(&todos),
        pct(&todos, 50.0),
        pct(&todos, 90.0),
        pct(&todos, 99.0),
        todos.iter().cloned().fold(0.0, f64::max),
        media(&sem_aquecimento),
        pct(&sem_aquecimento, 90.0),
    );
    eprintln!(
        "  det:   media {:.1} | p50 {:.1} | p90 {:.1} | max {:.1}",
        media(&det),
        pct(&det, 50.0),
        pct(&det, 90.0),
        det.iter().cloned().fold(0.0, f64::max)
    );
    eprintln!(
        "  corr:  media {:.1} | p50 {:.1} | p90 {:.1} | p99 {:.1} | max {:.1}",
        media(&corr),
        pct(&corr, 50.0),
        pct(&corr, 90.0),
        pct(&corr, 99.0),
        corr.iter().cloned().fold(0.0, f64::max)
    );
    eprintln!(
        "  resize: media {:.2} p90 {:.2} max {:.2} | contorno: media {:.2} p90 {:.2} max {:.2}",
        media(&resize),
        pct(&resize, 90.0),
        resize.iter().cloned().fold(0.0, f64::max),
        media(&contorno),
        pct(&contorno, 90.0),
        contorno.iter().cloned().fold(0.0, f64::max),
    );
    eprintln!(
        "  quadros >33 ms: {} ({:.1}%) | media total em quadros COM deteção {:.1} (n={}) vs HOLD {:.1} (n={})",
        lentos.len(),
        lentos.len() as f64 / ms.len() as f64 * 100.0,
        media(&det_quadros),
        det_quadros.len(),
        media(&hold_quadros),
        hold_quadros.len(),
    );
    if !lentos.is_empty() {
        let mut lentos_ord = lentos.clone();
        lentos_ord.sort_by(|a, b| b.total.partial_cmp(&a.total).unwrap());
        eprintln!("  10 quadros mais lentos (n | total | det | corr | contorno | detetou):");
        for q in lentos_ord.iter().take(10) {
            eprintln!(
                "    #{} | {:.1} | {:.1} | {:.1} | {:.2} | {}",
                q.n, q.total, q.det, q.corr, q.contorno, q.detetou
            );
        }
        let media_det_lentos = media(
            &lentos_ord.iter().map(|q| q.det).collect::<Vec<f64>>(),
        );
        let media_corr_lentos = media(
            &lentos_ord.iter().map(|q| q.corr).collect::<Vec<f64>>(),
        );
        eprintln!(
            "  nos quadros lentos: det media {:.1} | corr media {:.1}",
            media_det_lentos, media_corr_lentos
        );
    }
}

#[test]
#[ignore]
fn diagnostico_v06_p90() {
    let v06_warp = replay("v06_oculos_luz_fraca.mp4", 25.0, 495, Modo::Warp);
    relatorio("v06 warp", &v06_warp);
    let v06_geo = replay("v06_oculos_luz_fraca.mp4", 25.0, 495, Modo::Geometrico);
    relatorio("v06 geometrico", &v06_geo);
    let v06_over = replay("v06_oculos_luz_fraca.mp4", 25.0, 495, Modo::Overlay);
    relatorio("v06 overlay", &v06_over);
    let v02_warp = replay("v02_olhando_tela.mp4", 25.0, 396, Modo::Warp);
    relatorio("v02 warp (controlo)", &v02_warp);
}
