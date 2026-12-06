//! DIAGNÓSTICO (não é teste de regressão) — porque é que o overlay
//! quase nunca aplica em v03/v06/v07.
//!
//! Replica a porta de entrada do `corrigir` (correcao.rs) com as
//! funções PÚBLICAS do crate (`leitura_olhar`, `caindo_suave`) sobre
//! os dumps da Fase 1: por vídeo, a fração de quadros em que
//! `trava_geral` (o produto das 4 curvas em S — olhar, lado, cabeça
//! cima/lado) é zero, em que os olhos estão fechados pela métrica
//! DELE, e em que a cabeça está além da trava (`cabeca_travada`).
//!
//! CAVEAT: usa o olhar BRUTO (sem o "usual", sem o filtro OneEuro e
//! sem calibração que o `corrigir` aplica) — é uma aproximação do
//! mecanismo, não o valor exato quadro a quadro. Serve para confirmar
//! ou refutar a explicação, não para substituir a medição.
//!
//! Correr:
//! `cargo test --release --test diagnostico_overlay -- --test-threads=1 --nocapture`

use contato_visual::contato::leitura_olhar;
use contato_visual::correcao::caindo_suave;
use contato_visual::tipos::Ponto;
use std::path::{Path, PathBuf};

const BASE: &str = "/home/hatch/workspace/prototipo-teste/teste-03";

const VIDEOS_DUMP: [(&str, &str); 7] = [
    ("v01", "landmarks_v01_videoconferencia.bin"),
    ("v02", "landmarks_v02_olhando_tela.bin"),
    ("v03", "landmarks_v03_fone_tela.bin"),
    ("v04", "landmarks_v04_telefone_tela.bin"),
    ("v05", "landmarks_v05_oculos_tela.bin"),
    ("v06", "landmarks_v06_oculos_luz_fraca.bin"),
    ("v07", "landmarks_v07_lado_oculos.bin"),
];

fn caminho_dump(nome: &str) -> PathBuf {
    Path::new(BASE).join("poc/resultados").join(nome)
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

#[test]
fn diagnostico_overlay_porta() {
    // Limites do Config::default (config.rs): vertical 20/30, lado
    // 20/30, cabeça cima 15/25, cabeça lado 25/30; trava da cabeça:
    // |cima| > 25 ou |lado| > 30.
    eprintln!("video | det | olhos_fechados% | ambos_abertos% | um_aberto% | trava_zero% | trava<0.5% | cabeca_travada% | olhar_mag_medio | cabeca_cima_medio | cabeca_lado_medio");
    for (nome, dump) in VIDEOS_DUMP {
        let dumps = ler_dump(dump);
        let mut abertos = [false, false];
        let mut det = 0usize;
        let mut fechados = 0usize;
        let mut ambos_abertos = 0usize;
        let mut um_aberto = 0usize;
        let mut trava_zero = 0usize;
        let mut trava_baixa = 0usize;
        let mut travada = 0usize;
        let mut soma_mag = 0.0f64;
        let mut soma_cima = 0.0f64;
        let mut soma_lado = 0.0f64;
        for d in dumps.iter() {
            let Some(p) = d else { continue };
            let Some(l) = leitura_olhar(p, abertos) else {
                continue;
            };
            abertos = l.olhos_abertos;
            det += 1;
            if !l.olhos_abertos[0] && !l.olhos_abertos[1] {
                fechados += 1;
            }
            if l.olhos_abertos[0] && l.olhos_abertos[1] {
                ambos_abertos += 1;
            } else if l.olhos_abertos[0] || l.olhos_abertos[1] {
                um_aberto += 1;
            }
            let mag = (l.olhar.0 * l.olhar.0 + l.olhar.1 * l.olhar.1).sqrt();
            let trava = caindo_suave(mag, 20.0, 30.0)
                * caindo_suave(l.olhar.1.abs(), 20.0, 30.0)
                * caindo_suave(l.cabeca.0.abs(), 15.0, 25.0)
                * caindo_suave(l.cabeca.1.abs(), 25.0, 30.0);
            if trava == 0.0 {
                trava_zero += 1;
            }
            if trava < 0.5 {
                trava_baixa += 1;
            }
            if l.cabeca.0.abs() > 25.0 || l.cabeca.1.abs() > 30.0 {
                travada += 1;
            }
            soma_mag += mag;
            soma_cima += l.cabeca.0.abs();
            soma_lado += l.cabeca.1.abs();
        }
        let f = |n: usize| {
            if det > 0 {
                n as f64 / det as f64 * 100.0
            } else {
                0.0
            }
        };
        eprintln!(
            "{} | det {} | fechados {:.1}% | ambos {:.1}% | um {:.1}% | trava_zero {:.1}% | trava<0.5 {:.1}% | travada {:.1}% | mag {:.1} | cima {:.1} | lado {:.1}",
            nome,
            det,
            f(fechados),
            f(ambos_abertos),
            f(um_aberto),
            f(trava_zero),
            f(trava_baixa),
            f(travada),
            if det > 0 { soma_mag / det as f64 } else { 0.0 },
            if det > 0 { soma_cima / det as f64 } else { 0.0 },
            if det > 0 { soma_lado / det as f64 } else { 0.0 },
        );
    }
}
