//! BATERIA COMPLETA PÓS-FIX — correção % em modo WARP.
//!
//! Mede, por vídeo, a % de quadros detetados em que o corretor aplica a
//! correção (`corrigindo()` depois de `corrigir()`), com o contato
//! forçado (definir_contato(true)) e os landmarks dos dumps da Fase 1
//! (nativos, reescalados para o quadro de trabalho 640x480 — o mesmo
//! que o programa faz pós-fix). O denominador é quadros COM deteção
//! (o `None` do dump é saltado, como no `medir_video` do B9/B10).
//!
//! Ficheiro SEPARADO por modo de propósito: o `ort` só permite UM
//! ambiente por processo — o primeiro `Corretor` fica com a sessão
//! warp; os seguintes caem para o geométrico. Este binário de testes
//! é outro processo: o corrector aqui tem a sessão `warp.onnx` de
//! verdade (provado no início do teste, padrão do B10-warp).
//!
//! Isto é uma MEDIÇÃO, não um teste passa/falha: as asserções só
//! apanham quebras estruturais (nunca corrigir no v02, sessão warp
//! ausente). Correr:
//! `cargo test --release --test correcao_bateria_warp -- --test-threads=1 --nocapture`

use contato_visual::config::Config;
use contato_visual::contato;
use contato_visual::correcao::Corretor;
use contato_visual::tipos::{Modo, Ponto, Quadro};
use std::path::{Path, PathBuf};

const BASE: &str = "/home/hatch/workspace/prototipo-teste/teste-03";
const ORT_DYLIB: &str =
    "/home/hatch/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0";

const VIDEOS_DUMP: [(&str, &str, u32, u32, f64); 7] = [
    ("v01", "landmarks_v01_videoconferencia.bin", 960, 540, 25.0),
    ("v02", "landmarks_v02_olhando_tela.bin", 960, 540, 25.0),
    ("v03", "landmarks_v03_fone_tela.bin", 960, 540, 25.0),
    ("v04", "landmarks_v04_telefone_tela.bin", 960, 540, 30.0),
    ("v05", "landmarks_v05_oculos_tela.bin", 960, 540, 25.0),
    ("v06", "landmarks_v06_oculos_luz_fraca.bin", 960, 540, 25.0),
    ("v07", "landmarks_v07_lado_oculos.bin", 540, 960, 25.0),
];

fn caminho_dump(nome: &str) -> PathBuf {
    Path::new(BASE).join("poc/resultados").join(nome)
}

fn garantir_ort() {
    if Path::new(ORT_DYLIB).exists() {
        std::env::set_var("ORT_DYLIB_PATH", ORT_DYLIB);
    }
}

fn ler_dump(nome: &str) -> Vec<Option<Vec<Ponto>>> {
    let caminho = caminho_dump(nome);
    let bytes = std::fs::read(&caminho)
        .unwrap_or_else(|e| panic!("dump em falta: {} ({e})", caminho.display()));
    let por_quadro = 478 * 3 * 4;
    assert_eq!(bytes.len() % por_quadro, 0, "dump {nome} com tamanho inválido");
    if bytes.len() / por_quadro >= 30 {
        return parse_dump(&bytes);
    }
    let irmao = nome.replace(".bin", "_python.bin");
    let caminho_py = caminho_dump(&irmao);
    let bytes_py = std::fs::read(&caminho_py).unwrap_or_else(|e| {
        panic!("dump Rust curto e gémeo Python em falta: {} ({e})", caminho_py.display())
    });
    parse_dump(&bytes_py)
}

fn parse_dump(bytes: &[u8]) -> Vec<Option<Vec<Ponto>>> {
    let por_quadro = 478 * 3 * 4;
    let quadros_esperados = bytes.len() / por_quadro;
    let mut out = Vec::with_capacity(quadros_esperados);
    for q in 0..quadros_esperados {
        let base = q * por_quadro;
        let x0 = f32::from_le_bytes(bytes[base..base + 4].try_into().unwrap());
        if x0.is_nan() {
            out.push(None);
            continue;
        }
        let mut pts = Vec::with_capacity(478);
        for i in 0..478 {
            let o = base + i * 12;
            pts.push(Ponto {
                x: f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()),
                y: f32::from_le_bytes(bytes[o + 4..o + 8].try_into().unwrap()),
                z: f32::from_le_bytes(bytes[o + 8..o + 12].try_into().unwrap()),
            });
        }
        out.push(Some(pts));
    }
    out
}

/// Reescala landmarks da resolução original para o trabalho (640x480).
fn reescalar(p: &[Ponto], larg_orig: u32, alt_orig: u32) -> Vec<Ponto> {
    let sx = 640.0 / larg_orig as f32;
    let sy = 480.0 / alt_orig as f32;
    p.iter()
        .map(|pt| Ponto {
            x: pt.x * sx,
            y: pt.y * sy,
            z: pt.z * sx,
        })
        .collect()
}

fn quadro_gradiente() -> Quadro {
    let mut q = Quadro::novo(640, 480);
    for y in 0..480 {
        for x in 0..640 {
            let i = q.indice(x, y);
            q.rgb[i] = (x * 255 / 640) as u8;
            q.rgb[i + 1] = (y * 255 / 480) as u8;
            q.rgb[i + 2] = 160;
        }
    }
    q
}

/// Xadrez 1 px: qualquer warp, mesmo sub-pixel, muda pixels.
fn quadro_xadrez() -> Quadro {
    let mut q = Quadro::novo(640, 480);
    for y in 0..480 {
        for x in 0..640 {
            let i = q.indice(x, y);
            let v = if (x + y) % 2 == 0 { 255 } else { 0 };
            q.rgb[i] = v;
            q.rgb[i + 1] = if x % 2 == 0 { 200 } else { 40 };
            q.rgb[i + 2] = 160;
        }
    }
    q
}

fn novo_corretor(modo: Modo) -> Corretor {
    garantir_ort();
    let mut cfg = Config::default();
    cfg.modo = modo;
    Corretor::novo(&cfg).expect("Corretor::novo")
}

#[test]
fn correcao_bateria_warp() {
    // (0) Prova de que a sessão warp existe NESTE processo.
    let dumps = ler_dump("landmarks_v02_olhando_tela.bin");
    let quadro = quadro_xadrez();
    let mut warp = novo_corretor(Modo::Warp);
    warp.definir_contato(true);
    let mut geometrico = novo_corretor(Modo::Geometrico);
    geometrico.definir_contato(true);
    let mut saida_warp = quadro.clone();
    let mut saida_geo = quadro.clone();
    let mut tempo = 0.0f64;
    for p in dumps.iter().filter_map(|o| o.as_ref()).take(30) {
        let pe = reescalar(p, 960, 540);
        saida_warp = warp.corrigir(&quadro, Some(&pe), tempo);
        saida_geo = geometrico.corrigir(&quadro, Some(&pe), tempo);
        tempo += 1.0 / 30.0;
    }
    assert!(
        saida_warp.rgb != saida_geo.rgb,
        "warp == geometrico: a sessão warp não existe neste processo"
    );
    eprintln!("sessao warp real confirmada (warp != geometrico)");

    // (1) Correção % por vídeo, com o `warp` acima (sessão real).
    let quadro = quadro_gradiente();
    eprintln!("modo=warp | video | detetados | corrigindo | corrigindo% | aviso_rosto_pequeno% | plano_b | overlay_perfil");
    for (nome, dump, larg, alt, fps) in VIDEOS_DUMP {
        // Estado fresco por vídeo, como o harness do Python (um
        // Corretor novo por vídeo): sem isto o `usual` (e os filtros)
        // passam de um vídeo para o outro e a força do v06/v07 sai
        // errada (o `usual` fica com o olhar dos vídeos anteriores).
        warp.reiniciar();
        let dumps = ler_dump(dump);
        let n = dumps.len();
        let mut tempo = 0.0f64;
        let mut det = 0usize;
        let mut corr = 0usize;
        let mut aviso = 0usize;
        let (pb0, op0) = (
            warp.estatisticas().vezes_plano_b,
            warp.estatisticas().vezes_overlay_perfil,
        );
        for q in 0..n {
            let Some(p) = &dumps[q] else {
                tempo += 1.0 / fps;
                continue;
            };
            let pe = reescalar(p, larg, alt);
            let _ = warp.corrigir(&quadro, Some(&pe), tempo);
            det += 1;
            if warp.corrigindo() {
                corr += 1;
            }
            if warp.rosto_pequeno() {
                aviso += 1;
            }
            tempo += 1.0 / fps;
        }
        let pct = if det > 0 {
            corr as f64 / det as f64 * 100.0
        } else {
            0.0
        };
        let pct_aviso = if det > 0 {
            aviso as f64 / det as f64 * 100.0
        } else {
            0.0
        };
        eprintln!(
            "modo=warp | {nome} | detetados {det}/{n} | corrigindo {corr} | {pct:.1}% | aviso {pct_aviso:.1}% | plano_b {} | overlay_perfil {}",
            warp.estatisticas().vezes_plano_b - pb0,
            warp.estatisticas().vezes_overlay_perfil - op0,
        );
        if nome == "v02" {
            assert!(det > 300, "v02 devia ter >300 quadros detetados no dump");
            assert!(
                pct > 50.0,
                "v02 warp devia corrigir >50% dos quadros detetados, deu {pct:.1}%"
            );
        }
    }
}
