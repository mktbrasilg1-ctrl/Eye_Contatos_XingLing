//! BENCH DO RESIZE — compara o `redimensionar_rgb` atual (bilinear
//! escalar f64, o de `main.rs`) com uma versão separável (mesma conta,
//! índices e pesos pré-calculados por linha/coluna) e com vizinho mais
//! próximo (só referência — NÃO adotar sem medir qualidade). Mede tempo
//! e compara os píxeis byte a byte. Correr:
//! `cargo test --release --test bench_resize -- --test-threads=1 --nocapture --ignored`

use contato_visual::deteccao::FonteVideo;
use contato_visual::tipos::Quadro;
use std::path::Path;
use std::time::Instant;

const VIDEO: &str = "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos/v06_oculos_luz_fraca.mp4";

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

/// Cópia exata do `redimensionar_rgb` de `main.rs` (o atual).
fn resize_atual(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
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

/// Bilinear separável: mesma conta por píxel que o atual, mas os
/// índices de origem e os pesos são pré-calculados UMA vez por coluna
/// (x0, x1, fx) e por linha (y0, y1, fy). Dentro do laço interno só
/// restam 4 bases de linha + 12 multiplicações f64 por píxel.
/// A ordem das operações por canal é a mesma do atual, por isso a
/// saída deve ser byte a byte igual.
fn resize_separavel(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == nova_larg && h == nova_alt {
        return quadro.clone();
    }
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    let ex = w as f64 / nova_larg as f64;
    let ey = h as f64 / nova_alt as f64;
    // Pré-cálculo por coluna: (x0, x1, fx) — com o clamp do `amostrar`.
    let mut colunas: Vec<(usize, usize, f64)> = Vec::with_capacity(nova_larg as usize);
    for x in 0..nova_larg {
        let sx = ((x as f64 + 0.5) * ex - 0.5).clamp(0.0, w as f64 - 1.0);
        let x0 = sx.floor() as usize;
        let x1 = (x0 + 1).min(w as usize - 1);
        colunas.push((x0, x1, sx - x0 as f64));
    }
    // Pré-cálculo por linha: (y0, y1, fy).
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

/// Bilinear separável em f32 — mesma estrutura do separável, mas com
/// pesos e contas em f32 (só para medir o teto; a saída pode diferir
/// em ±1 em alguns píxeis).
fn resize_separavel_f32(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == nova_larg && h == nova_alt {
        return quadro.clone();
    }
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    let ex = w as f32 / nova_larg as f32;
    let ey = h as f32 / nova_alt as f32;
    let mut colunas: Vec<(usize, usize, f32)> = Vec::with_capacity(nova_larg as usize);
    for x in 0..nova_larg {
        let sx = ((x as f32 + 0.5) * ex - 0.5).clamp(0.0, w as f32 - 1.0);
        let x0 = sx.floor() as usize;
        let x1 = (x0 + 1).min(w as usize - 1);
        colunas.push((x0, x1, sx - x0 as f32));
    }
    let mut linhas: Vec<(usize, usize, f32)> = Vec::with_capacity(nova_alt as usize);
    for y in 0..nova_alt {
        let sy = ((y as f32 + 0.5) * ey - 0.5).clamp(0.0, h as f32 - 1.0);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(h as usize - 1);
        linhas.push((y0, y1, sy - y0 as f32));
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
                let v = rgb[b00 + c] as f32 * fx1 * fy1
                    + rgb[b10 + c] as f32 * fx * fy1
                    + rgb[b01 + c] as f32 * fx1 * fy
                    + rgb[b11 + c] as f32 * fx * fy;
                saida.rgb[i + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    saida
}

/// Vizinho mais próximo — só referência de teto de velocidade.
fn resize_vizinho(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    for y in 0..nova_alt {
        let sy = ((y as f64 + 0.5) * h as f64 / nova_alt as f64) as u32;
        let sy = sy.min(h - 1);
        for x in 0..nova_larg {
            let sx = ((x as f64 + 0.5) * w as f64 / nova_larg as f64) as u32;
            let sx = sx.min(w - 1);
            let src = ((sy * w + sx) * 3) as usize;
            let dst = ((y * nova_larg + x) * 3) as usize;
            saida.rgb[dst] = quadro.rgb[src];
            saida.rgb[dst + 1] = quadro.rgb[src + 1];
            saida.rgb[dst + 2] = quadro.rgb[src + 2];
        }
    }
    saida
}

fn mediana(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[test]
#[ignore]
fn bench_resize_v06() {
    let mut fonte = FonteVideo::abrir(Path::new(VIDEO)).expect("abrir vídeo");
    let bruto = fonte.ler_quadro().expect("ler quadro");
    assert_eq!((bruto.largura, bruto.altura), (960, 540));
    // Aquecimento.
    let _ = resize_atual(&bruto, 640, 480);
    let _ = resize_separavel(&bruto, 640, 480);
    let _ = resize_separavel_f32(&bruto, 640, 480);
    let _ = resize_vizinho(&bruto, 640, 480);
    let mut t_atual = Vec::new();
    let mut t_sep = Vec::new();
    let mut t_sep32 = Vec::new();
    let mut t_viz = Vec::new();
    let mut saida_atual = Quadro::novo(1, 1);
    let mut saida_sep = Quadro::novo(1, 1);
    let mut saida_sep32 = Quadro::novo(1, 1);
    for _ in 0..20 {
        let t = Instant::now();
        saida_atual = resize_atual(&bruto, 640, 480);
        t_atual.push(t.elapsed().as_secs_f64() * 1000.0);
        let t = Instant::now();
        saida_sep = resize_separavel(&bruto, 640, 480);
        t_sep.push(t.elapsed().as_secs_f64() * 1000.0);
        let t = Instant::now();
        saida_sep32 = resize_separavel_f32(&bruto, 640, 480);
        t_sep32.push(t.elapsed().as_secs_f64() * 1000.0);
        let t = Instant::now();
        let _ = resize_vizinho(&bruto, 640, 480);
        t_viz.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let iguais = saida_atual.rgb == saida_sep.rgb;
    let mut diferem = 0usize;
    let mut maior_dif = 0u8;
    for (a, b) in saida_atual.rgb.iter().zip(saida_sep.rgb.iter()) {
        let d = a.abs_diff(*b);
        if d > 0 {
            diferem += 1;
            if d > maior_dif {
                maior_dif = d;
            }
        }
    }
    eprintln!("resize 960x540 -> 640x480 (20x, mediana):");
    eprintln!("  atual (bilinear escalar): {:.2} ms", mediana(t_atual));
    eprintln!("  separavel (bilinear):     {:.2} ms", mediana(t_sep));
    eprintln!(
        "  separavel f32:            {:.2} ms",
        mediana(t_sep32)
    );
    eprintln!("  vizinho (referencia):     {:.2} ms", mediana(t_viz));
    eprintln!(
        "  separavel == atual byte a byte: {} (bytes que diferem: {}, maior dif: {})",
        iguais, diferem, maior_dif
    );
    let mut diferem32 = 0usize;
    let mut maior_dif32 = 0u8;
    for (a, b) in saida_atual.rgb.iter().zip(saida_sep32.rgb.iter()) {
        let d = a.abs_diff(*b);
        if d > 0 {
            diferem32 += 1;
            if d > maior_dif32 {
                maior_dif32 = d;
            }
        }
    }
    eprintln!(
        "  separavel f32 vs atual: bytes que diferem: {} de {} ({:.3}%), maior dif: {}",
        diferem32,
        saida_atual.rgb.len(),
        diferem32 as f64 / saida_atual.rgb.len() as f64 * 100.0,
        maior_dif32
    );
}
