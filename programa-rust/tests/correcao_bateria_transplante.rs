//! BATERIA COMPLETA PÓS-FIX — correção % em modo TRANSPLANTE DE ÍRIS (Path A).
//!
//! Mede, por vídeo, a % de quadros detetados em que o corretor aplica o
//! transplante (`corrigindo()` depois de `corrigir_com_fonte_nativa()`),
//! com o contato forçado (definir_contato(true)) e os landmarks dos dumps
//! da Fase 1. Ao contrário das outras baterias, esta passa a FONTE NATIVA
//! (D-01 opção C): o quadro nativo (gradiente, na resolução do dump) +
//! os landmarks nativos, por referência — o transplante amostra a textura
//! daí; os landmarks de trabalho (reescalados para 640x480) vão no
//! parâmetro normal. O denominador é quadros COM deteção.
//!
//! Ficheiro SEPARADO por modo de propósito: o `ort` só permite UM
//! ambiente por processo — este binário de testes é outro processo e
//! o transplante é desenho puro (não precisa da sessão warp).
//!
//! Isto é uma MEDIÇÃO, não um teste passa/falha: as asserções só
//! apanham quebras estruturais. A bateria completa nos 7 vídeos é da
//! Fase 3; aqui fica o protocolo. Correr:
//! `cargo test --release --test correcao_bateria_transplante -- --test-threads=1 --nocapture`

use contato_visual::config::Config;
use contato_visual::correcao::Corretor;
use contato_visual::tipos::{Modo, Ponto, Quadro};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// (média, p50, p90) em ms de uma amostra de durações por quadro.
/// Fase 3: custo isolado da correção por modo, no mesmo protocolo.
fn resumo_ms(v: &[f64]) -> (f64, f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let media = s.iter().sum::<f64>() / s.len() as f64;
    let p = |q: f64| {
        let i = (q * s.len() as f64) as usize;
        s[i.min(s.len() - 1)]
    };
    (media, p(0.5), p(0.9))
}

fn env_f64(nome: &str) -> Option<f64> {
    std::env::var(nome).ok().and_then(|v| v.parse().ok())
}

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

fn quadro_gradiente(larg: u32, alt: u32) -> Quadro {
    let mut q = Quadro::novo(larg, alt);
    for y in 0..alt {
        for x in 0..larg {
            let i = q.indice(x, y);
            q.rgb[i] = (x * 255 / larg) as u8;
            q.rgb[i + 1] = (y * 255 / alt) as u8;
            q.rgb[i + 2] = 160;
        }
    }
    q
}

fn novo_corretor(modo: Modo) -> Corretor {
    garantir_ort();
    let mut cfg = Config {
        modo,
        ..Config::default()
    };
    // Fase 3 — calibração A/B por variáveis de ambiente (sem editar
    // código a cada variante; a variante corre no relatório):
    // F3_RAIO_MIN_PX (G7, padrão 4,0), F3_DESACORDO_MAX (G2, padrão
    // 0,25), F3_FONTE (nativo|trabalho), F3_COR_MATCH (0|1),
    // F3_SENSIBILIDADE (halo s=2..6, padrão 3).
    if let Some(v) = env_f64("F3_RAIO_MIN_PX") {
        cfg.transplante_raio_min_px = v;
    }
    if let Some(v) = env_f64("F3_DESACORDO_MAX") {
        cfg.transplante_diam_desacordo_max = v;
    }
    if let Ok(f) = std::env::var("F3_FONTE") {
        cfg.transplante_fonte = f;
    }
    if let Some(v) = env_f64("F3_COR_MATCH") {
        cfg.transplante_cor_match = v != 0.0;
    }
    if let Some(v) = env_f64("F3_SENSIBILIDADE") {
        cfg.transplante_sensibilidade = v as i32;
    }
    Corretor::novo(&cfg).expect("Corretor::novo")
}

#[test]
fn correcao_bateria_transplante() {
    let mut corr = novo_corretor(Modo::TransplanteIris);
    corr.definir_contato(true);
    let quadro = quadro_gradiente(640, 480);
    // Variante efectiva (para o log se auto-descrever).
    let fonte_trabalho =
        std::env::var("F3_FONTE").map(|f| f == "trabalho").unwrap_or(false);
    let listar = std::env::var("F3_LISTAR").map(|v| v == "1").unwrap_or(false);
    eprintln!(
        "cfg transplante: raio_min_px={} desacordo_max={} fonte={} cor_match={} sensibilidade={}",
        env_f64("F3_RAIO_MIN_PX").unwrap_or(4.0),
        env_f64("F3_DESACORDO_MAX").unwrap_or(0.40),
        if fonte_trabalho { "trabalho" } else { "nativo" },
        env_f64("F3_COR_MATCH").unwrap_or(1.0),
        env_f64("F3_SENSIBILIDADE").unwrap_or(3.0),
    );
    eprintln!("modo=transplante | video | detetados | corrigindo | corrigindo% | aviso_rosto_pequeno% | transplante | gate");
    for (nome, dump, larg, alt, fps) in VIDEOS_DUMP {
        // Estado fresco por vídeo, como o harness do Python (um
        // Corretor novo por vídeo): sem isto o `usual` (e os filtros)
        // passam de um vídeo para o outro e a força do v06/v07 sai
        // errada (o `usual` fica com o olhar dos vídeos anteriores).
        corr.reiniciar();
        let dumps = ler_dump(dump);
        let n = dumps.len();
        // Fonte nativa (D-01): o quadro nativo é o gradiente na
        // resolução do dump; os landmarks nativos são os do dump.
        let quadro_nativo = quadro_gradiente(larg, alt);
        let mut tempo = 0.0f64;
        let mut det = 0usize;
        let mut corr_n = 0usize;
        let mut aviso = 0usize;
        let mut ms_corr: Vec<f64> = Vec::with_capacity(n);
        let mut aplicados: Vec<usize> = Vec::new();
        let (t0, g0, m0) = (
            corr.estatisticas().vezes_transplante,
            corr.estatisticas().vezes_transplante_gate,
            corr.estatisticas().vezes_transplante_gate_motivos,
        );
        for (q, p) in dumps.iter().enumerate() {
            let Some(p) = p else {
                tempo += 1.0 / fps;
                continue;
            };
            let pe = reescalar(p, larg, alt);
            let nativo = if fonte_trabalho {
                None
            } else {
                Some((&quadro_nativo, p.as_slice()))
            };
            let t_corr = Instant::now();
            let _ = corr.corrigir_com_fonte_nativa(
                &quadro,
                Some(&pe),
                tempo,
                nativo,
            );
            ms_corr.push(t_corr.elapsed().as_secs_f64() * 1000.0);
            det += 1;
            if corr.corrigindo() {
                corr_n += 1;
                aplicados.push(q);
            }
            if corr.rosto_pequeno() {
                aviso += 1;
            }
            tempo += 1.0 / fps;
        }
        let pct = if det > 0 {
            corr_n as f64 / det as f64 * 100.0
        } else {
            0.0
        };
        let pct_aviso = if det > 0 {
            aviso as f64 / det as f64 * 100.0
        } else {
            0.0
        };
        let est = corr.estatisticas();
        let mut motivos = [0u64; 7];
        for i in 0..7 {
            motivos[i] = est.vezes_transplante_gate_motivos[i] - m0[i];
        }
        let (ms_media, ms_p50, ms_p90) = resumo_ms(&ms_corr);
        eprintln!(
            "modo=transplante | {nome} | detetados {det}/{n} | corrigindo {corr_n} | {pct:.1}% | aviso {pct_aviso:.1}% | transplante {} | gate {} | motivos G1/G2/G3/G4/G5oc/G5re/G7 {motivos:?} | corr_ms media {ms_media:.2} p50 {ms_p50:.2} p90 {ms_p90:.2}",
            est.vezes_transplante - t0,
            est.vezes_transplante_gate - g0,
        );
        if listar {
            let primeiros: Vec<usize> = aplicados.iter().take(20).copied().collect();
            eprintln!("modo=transplante | {nome} | quadros_aplicados {primeiros:?} (total {})", aplicados.len());
        }
        if nome == "v02" {
            assert!(det > 300, "v02 devia ter >300 quadros detetados no dump");
            assert!(
                pct > 30.0,
                "v02 transplante devia corrigir >30% dos quadros detetados, deu {pct:.1}%"
            );
            assert!(
                corr.estatisticas().vezes_transplante - t0 > 0,
                "v02 devia ter pelo menos um transplante aplicado"
            );
        }
    }
}
