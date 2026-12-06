//! FASE 3 — FRENTE M2, B10 em modo warp VERDADEIRO.
//!
//! Ficheiro SEPARADO do `buracos_fase3.rs` de propósito: o `ort` só
//! permite UM ambiente por processo (`only one environment is allowed
//! per process`). No `buracos_fase3.rs` o primeiro `Corretor::novo`
//! fica com o ambiente e todos os outros caem para o geométrico —
//! por isso a medição B10-warp de lá é, na prática, geométrica.
//! Este binário de testes é outro processo: o primeiro `Corretor`
//! aqui tem a sessão `warp.onnx` de verdade.
//!
//! Correr: `cargo test --release --test buracos_fase3_warp -- --test-threads=1`

use contato_visual::config::Config;
use contato_visual::contato;
use contato_visual::correcao::Corretor;
use contato_visual::tipos::{Modo, Ponto, Quadro};
use std::path::{Path, PathBuf};

const BASE: &str = "/home/hatch/workspace/prototipo-teste/teste-03";
const ORT_DYLIB: &str =
    "/home/hatch/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0";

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
    // A frente M1 regenera os dumps Rust em paralelo (ver buracos_fase3.rs):
    // dump curto -> gémeo Python, valores idênticos (Fase 1: 0,000 px).
    let irmao = nome.replace(".bin", "_python.bin");
    let caminho_py = caminho_dump(&irmao);
    let bytes_py = std::fs::read(&caminho_py).unwrap_or_else(|e| {
        panic!("dump Rust curto e gémeo Python em falta: {} ({e})", caminho_py.display())
    });
    eprintln!(
        "nota: dump {nome} só com {} quadros (M1 a regenerar); a usar o gémeo Python ({})",
        bytes.len() / por_quadro,
        bytes_py.len() / por_quadro
    );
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

/// Xadrez 1 px (preto/branco): qualquer warp, mesmo sub-pixel, muda
/// pixels — o gradiente suave não distinguia um warp pequeno da
/// identidade (a interpolação bilinear de uma rampa arredonda para o
/// mesmo u8). Só para a prova da sessão; a medição B10 usa o gradiente.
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

/// B10 em modo warp com a sessão de verdade, num SÓ teste (a ordem
/// dentro do ficheiro é a ordem de execução com `--test-threads=1`,
/// e o `ort` só deixa UM ambiente por processo: o primeiro `Corretor`
/// fica com a sessão warp; os seguintes caem para o geométrico).
#[test]
fn b10_warp_sessao_real_e_rosto_pequeno_v05() {
    // (1) Prova de que a sessão warp existe NESTE processo: com os
    // mesmos landmarks e o mesmo quadro, o warp produz pixels
    // diferentes do geométrico. Sem a sessão, o warp caía para o
    // geométrico e as saídas eram idênticas.
    let dumps = ler_dump("landmarks_v02_olhando_tela.bin");
    let quadro = quadro_xadrez();
    let mut warp = novo_corretor(Modo::Warp);
    warp.definir_contato(true);
    let mut geometrico = novo_corretor(Modo::Geometrico);
    geometrico.definir_contato(true);
    let mut saida_warp = quadro.clone();
    let mut saida_geo = quadro.clone();
    let mut tempo = 0.0f64;
    let mut warp_aplicou = false;
    let mut geo_aplicou = false;
    for p in dumps.iter().filter_map(|o| o.as_ref()).take(30) {
        let pe = reescalar(p, 960, 540);
        saida_warp = warp.corrigir(&quadro, Some(&pe), tempo);
        saida_geo = geometrico.corrigir(&quadro, Some(&pe), tempo);
        warp_aplicou |= warp.corrigindo();
        geo_aplicou |= geometrico.corrigindo();
        tempo += 1.0 / 30.0;
    }
    assert!(warp_aplicou, "o warp não aplicou em 30 quadros do v02");
    assert!(geo_aplicou, "o geométrico não aplicou em 30 quadros do v02");
    assert!(
        saida_warp.rgb != quadro.rgb,
        "o warp não mudou nenhum pixel em 30 quadros do v02"
    );
    assert!(
        saida_geo.rgb != quadro.rgb,
        "o geométrico não aplicou nada em 5 quadros do v02"
    );
    assert!(
        saida_warp.rgb != saida_geo.rgb,
        "warp == geometrico: a sessão warp não existe neste processo (caiu para o geométrico)"
    );
    eprintln!("B10-warp: sessão warp real confirmada (saídas warp != geometrico)");

    // (2) O caso do BURACOS era o warp a 100% no v05: olho médio
    // ~12 px a 640 (bruto em ~100%) e a correção a aplicar — o aviso
    // NÃO pode disparar nesses quadros (regra correcao.rs:2164).
    // Reusa-se o `warp` acima (já com a sessão real); volta-se ao
    // gradiente (o xadrez era só para a prova da sessão).
    let quadro = quadro_gradiente();
    let dumps = ler_dump("landmarks_v05_oculos_tela.bin");
    let n = dumps.len();
    let mut total = 0usize;
    let mut bruto = 0usize;
    let mut aviso = 0usize;
    let mut corrigiu = 0usize;
    let mut violacao = 0usize;
    tempo = 0.0;
    for q in 0..n {
        let Some(p) = &dumps[q] else {
            tempo += 1.0 / 25.0;
            continue;
        };
        let pe = reescalar(p, 960, 540);
        let largura_media =
            (contato::largura_olho(&pe, 0) + contato::largura_olho(&pe, 1)) / 2.0;
        let _ = warp.corrigir(&quadro, Some(&pe), tempo);
        total += 1;
        if largura_media < 18.0 {
            bruto += 1;
        }
        if warp.rosto_pequeno() {
            aviso += 1;
        }
        if warp.corrigindo() {
            corrigiu += 1;
        }
        if warp.rosto_pequeno() && warp.corrigindo() {
            violacao += 1;
        }
        tempo += 1.0 / 25.0;
    }
    eprintln!(
        "B10 v05 warp (sessão real): bruto {bruto}/{total} ({:.1}%), corrigidos {corrigiu}/{total} ({:.1}%), aviso {aviso}/{total} ({:.1}%)",
        bruto as f64 / total as f64 * 100.0,
        corrigiu as f64 / total as f64 * 100.0,
        aviso as f64 / total as f64 * 100.0
    );
    assert!(
        bruto as f64 / total as f64 > 0.5,
        "v05 devia ter o olho bruto pequeno na maioria dos quadros"
    );
    assert_eq!(violacao, 0, "aviso disparou em quadros CORRIGIDOS no warp (B10)");
    // A regra exata (correcao.rs:2164): aviso = bruto && !corrigiu.
    assert_eq!(
        aviso,
        total - corrigiu,
        "o aviso não é exatamente bruto && !corrigiu"
    );
    // No modo do BURACOS (warp a 100% no v05) o aviso cai de 100%
    // (Python) para 3,3% (2/60) — só nos quadros em que o warp não aplica.
    assert!(
        aviso as f64 / total as f64 * 100.0 < 5.0,
        "aviso em {aviso}/{total} quadros do v05 em warp (sessão real)"
    );
}
