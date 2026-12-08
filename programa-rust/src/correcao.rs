//! Correção do olhar — os modos warp e geométrico (técnicas NOSSAS) e o
//! núcleo `Corretor` do Python.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `Corretor` (920–2040), `corrigir` (1223–1531) — a entrada principal;
//! - `criar_sessao` (871), `rodar_warp` (879), `deformar` (892) — o warp;
//! - `caindo`/`caindo_suave`/`subindo`/`suavizar_subida` (528–552),
//!   `OneEuro` (554–574) — suavização;
//! - `recortar` (735), `caixa_olho` (769), `levantar_reflexo` (822),
//!   `cor_pele` (904), `borda` (729) — utilidades de imagem;
//! - `_girar_olho` (1532), `_alvo_iris` (1645), `_mascara_olho` (1668),
//!   `_girar_geometrico` (1980) — os dois caminhos de desenho;
//! - `_calibrar` (1113), `comecar_calibracao` (1109), `reiniciar` (949).
//!
//! REGRAS:
//! - O warp USA o `ort` com `load-dynamic` — o padrão da Fase 1
//!   (`poc/src/main.rs`, FASE B: `Tensor::from_array`, `session.run`,
//!   `try_extract_tensor`, `ORT_DYLIB_PATH`). O download padrão do
//!   `ort-sys` é BLOQUEADO (cdn.pyke.io 403); nunca o reativar.
//! - `reusar_mapa`: pular a inferência do warp quando o giro quase não
//!   mudou (limiar `reusar_mapa_giro` 2,0° / `reusar_mapa_forca` 0,05).
//! - `pular` / `auto_pular`: detecção a cada `pular + 1` quadros; o
//!   `auto_pular` ajusta sozinho se ficar lento. Piso 1 (detecção a cada
//!   2 quadros) — a v0.8 corrigiu o bug da v0.7 em que `pular == 0`
//!   parava o detector depois do aquecimento.
//! - A suavização OneEuro (corte_min 1,0, beta 0,2) é a do Python.
//! - O overlay NÃO vive aqui — vive em `overlay.rs` (a técnica dele).
//!   O `corrigir` chama o overlay quando o modo é Overlay ou quando o
//!   plano B dispara (`overlay_plano_b`).
//! - BURACO B4 (p90 com a janela acima de 33 ms): este módulo não pode
//!   alocar por quadro no caminho quente — reutilizar os buffers
//!   (mapa de fluxo, quadro de saída) entre quadros.
//!
//! MÉTRICA DO OLHO ABERTO: a razão do Python (abre ≥ 0,18 / fecha ≤
//! 0,10) NÃO é usada em lado nenhum aqui — vale a métrica DELE
//! (`Quaternion.Angle − 80`, 190/133/159, fecha > 90°, reabre < 85°),
//! ver `contato.rs`. Onde o Python usava a razão (alvo, calibração,
//! "lugar usual"), usa-se o booleano da métrica dele.
//!
//! O QUE FICOU DE FORA (decisões registadas no relatório da P1):
//! - `desloc_ultimo` (métrica de naturalidade v1 do Python) não é
//!   guardado: o deslocamento é calculado dentro do `overlay.rs` e o
//!   `Corretor` não o recebe de volta — é métrica de teste, não do
//!   programa.
//! - `caixa_olho` / `diametro_iris` existem também em `overlay.rs`
//!   (cópias privadas da frente P2 — decisão do coordenador, STATUS
//!   item 4); a unificação fica para depois da Fase 2.

use crate::config::Config;
use crate::contato::{
    deslocamento_centrado, distancia_centro, diametro_iris, largura_olho, leitura_olhar,
    rolagem_cabeca, RngSimples, OLHOS, ROLAGEM_TRAVA, ROLAGEM_VOLTA,
};
use crate::overlay::{
    self, ContextoOverlay, EstadoFade, EstadoPupila, CAIXA_ALT, CAIXA_LARG, FRACAO_CANTOS,
};
use crate::tipos::{Modo, Ponto, Quadro, Resolucao};
use crate::transplante::{desenhar_transplante, EstadoTransplante, ResultadoTransplante};
use ndarray::{Array2, Array4};
use ort::session::Session;
use ort::value::TensorRef;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Tamanho do recorte que o modelo enxerga (o `LARG, ALT` do Python)
/// — os mesmos `CAIXA_LARG/CAIXA_ALT` do `overlay.rs`.
pub const LARG: usize = CAIXA_LARG as usize;
pub const ALT: usize = CAIXA_ALT as usize;

/// Giro máximo em graus (o `GIRO_MAX` do Python).
pub const GIRO_MAX: f64 = 30.0;

/// Landmarks das bochechas (o `cor_pele` do Python, 904–919).
const BOCHECHA_ESQ: usize = 234;
const BOCHECHA_DIR: usize = 454;

/// Janela da calibração: o Python calibra em 2,5 s (`_calibrar`); a
/// janela de 3,0 s é a do `main.rs` (margem para quadros lentos).
const CALIBRACAO_DURACAO_S: f64 = 2.5;
/// A calibração só começa a amostrar depois de 0,7 s (a pessoa olhar
/// para a câmera) e precisa de 10 amostras no mínimo.
const CALIBRACAO_ESPERA_S: f64 = 0.7;
const CALIBRACAO_MIN_AMOSTRAS: usize = 10;

/// Segurar o último rosto por 0,25 s quando o detector o perde por um
/// instante (novidade 0.3.1 do Python).
const SEGURAR_ROSTO_S: f64 = 0.25;

/// Rampa de 150 ms da força (o `passo = dt / 0,15` do Python).
const RAMPA_FORCA_S: f64 = 0.15;

/// Limiar de força abaixo do qual não há correção (o `0,005` do Python).
const FORCA_MINIMA: f64 = 0.005;

/// Giro abaixo disto (em warp/geometric) é "não aplica" (o `0,05` do Python).
const GIRO_MINIMO: f64 = 0.05;

/// Histerese do aviso "centralize o rosto" (B9): entra acima do limite,
/// só sai abaixo de 80% dele — sem isto o aviso tremeluzia.
const CENTRO_SAIDA_FRACAO: f64 = 0.8;

// ---------------------------------------------------------------------------
// Mapa de fluxo do warp (64×96×3: flow_x, flow_y, bright)
// ---------------------------------------------------------------------------

/// O mapa que o `warp.onnx` devolve, já na orientação da imagem
/// (desespelhado quando o olho é o direito). Layout (y, x, canal):
/// canal 0 = flow_x, 1 = flow_y, 2 = bright.
#[derive(Clone)]
struct MapaFluxo {
    dados: Vec<f32>,
}

impl MapaFluxo {
    fn novo() -> Self {
        MapaFluxo {
            dados: vec![0.0; 3 * ALT * LARG],
        }
    }

    fn get(&self, y: usize, x: usize, c: usize) -> f32 {
        self.dados[(y * LARG + x) * 3 + c]
    }

    fn set(&mut self, y: usize, x: usize, c: usize, v: f32) {
        self.dados[(y * LARG + x) * 3 + c] = v;
    }

    /// Amostra bilinear com a borda replicada (o `cv2.remap` do Python
    /// com `INTER_LINEAR` + `BORDER_REPLICATE`).
    fn amostrar(&self, x: f64, y: f64) -> [f32; 3] {
        amostrar_f32_3(&self.dados, LARG, ALT, x, y)
    }

    /// Espelha na horizontal e nega o flow_x (o `desespelhar` do Python).
    /// É a sua própria inversa: aplicado duas vezes volta ao original.
    fn espelhar_x_em_si(&mut self) {
        for y in 0..ALT {
            for x in 0..LARG / 2 {
                let x2 = LARG - 1 - x;
                let (a0, a1, a2) = (self.get(y, x, 0), self.get(y, x, 1), self.get(y, x, 2));
                let (b0, b1, b2) = (
                    self.get(y, x2, 0),
                    self.get(y, x2, 1),
                    self.get(y, x2, 2),
                );
                self.set(y, x, 0, -b0);
                self.set(y, x, 1, b1);
                self.set(y, x, 2, b2);
                self.set(y, x2, 0, -a0);
                self.set(y, x2, 1, a1);
                self.set(y, x2, 2, a2);
            }
        }
    }

    /// Mistura com o mapa anterior: `self = anterior + (self − anterior) × parte`
    /// (o Python: `mapa = anterior + (mapa − anterior) * parte`).
    fn misturar_com(&mut self, anterior: &MapaFluxo, parte: f64) {
        let parte = parte as f32;
        for k in 0..self.dados.len() {
            self.dados[k] = anterior.dados[k] + (self.dados[k] - anterior.dados[k]) * parte;
        }
    }

    /// Quanto o fluxo mudou face ao mapa anterior (média de |Δ| nos dois
    /// canais de fluxo) — o `mudou` do Python.
    fn diferenca_media_fluxo(&self, outro: &MapaFluxo) -> f64 {
        let mut soma = 0.0f64;
        let mut n = 0u64;
        for y in 0..ALT {
            for x in 0..LARG {
                for c in 0..2 {
                    soma += (self.get(y, x, c) - outro.get(y, x, c)).abs() as f64;
                    n += 1;
                }
            }
        }
        if n == 0 {
            0.0
        } else {
            soma / n as f64
        }
    }
}

// ---------------------------------------------------------------------------
// Suavização (o OneEuro e as rampas do Python, 528–574)
// ---------------------------------------------------------------------------

/// Suavizador OneEuro (o `OneEuro` do Python, 554–574).
#[derive(Clone, Copy, Debug)]
pub struct OneEuro {
    corte_min: f64,
    beta: f64,
    valor: Option<f64>,
    vel: f64,
}

impl OneEuro {
    pub fn novo(corte_min: f64, beta: f64) -> Self {
        OneEuro {
            corte_min,
            beta,
            valor: None,
            vel: 0.0,
        }
    }

    pub fn filtrar(&mut self, x: f64, dt: f64) -> f64 {
        if self.valor.is_none() || !(0.0 < dt && dt < 1.0) {
            self.valor = Some(x);
            self.vel = 0.0;
            return x;
        }
        let parte = |corte: f64| {
            let r = 2.0 * std::f64::consts::PI * corte * dt;
            r / (r + 1.0)
        };
        let valor = self.valor.unwrap();
        self.vel += parte(1.0) * ((x - valor) / dt - self.vel);
        let novo = valor + parte(self.corte_min + self.beta * self.vel.abs()) * (x - valor);
        self.valor = Some(novo);
        novo
    }
}

/// Rampa de descida (o `caindo` do Python): 1 em `total`, 0 em `zero`.
pub fn caindo(x: f64, total: f64, zero: f64) -> f64 {
    ((zero - x) / (zero - total)).clamp(0.0, 1.0)
}

/// Rampa de descida em S (o `caindo_suave` do Python, 538–545):
/// 1 até `total`, 0 a partir de `zero`, em curva em S entre os dois.
pub fn caindo_suave(x: f64, total: f64, zero: f64) -> f64 {
    let t = ((x - total) / (zero - total)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Rampa de subida (o `subindo` do Python): 0 em `zero`, 1 em `total`.
pub fn subindo(x: f64, zero: f64, total: f64) -> f64 {
    ((x - zero) / (total - zero)).clamp(0.0, 1.0)
}

/// 0 abaixo de `zero`, 1 acima de `total`, suave entre os dois
/// (o `suavizar_subida` do Python, 548–552).
pub fn suavizar_subida(x: f64, zero: f64, total: f64) -> f64 {
    let t = ((x - zero) / (total - zero)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 no meio da caixa do olho, caindo suavemente a 0 na beirada
/// (o `borda` do Python, 729–732).
fn borda(t: f64) -> f64 {
    let x = ((1.0 - (t - 0.5).abs() * 2.0) / 0.3).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

// ---------------------------------------------------------------------------
// Amostragem bilinear (convenção do cv2.remap: inteiro = centro do pixel)
// ---------------------------------------------------------------------------

/// Amostra bilinear RGB (f32) com a borda replicada.
fn amostrar_u8(rgb: &[u8], largura: u32, altura: u32, x: f64, y: f64) -> [f32; 3] {
    if largura == 0 || altura == 0 || rgb.is_empty() {
        return [0.0; 3];
    }
    let x = x.clamp(0.0, largura as f64 - 1.0);
    let y = y.clamp(0.0, altura as f64 - 1.0);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(largura - 1);
    let y1 = (y0 + 1).min(altura - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let mut px = [0.0f32; 3];
    for c in 0..3 {
        let i00 = ((y0 * largura + x0) * 3 + c as u32) as usize;
        let i10 = ((y0 * largura + x1) * 3 + c as u32) as usize;
        let i01 = ((y1 * largura + x0) * 3 + c as u32) as usize;
        let i11 = ((y1 * largura + x1) * 3 + c as u32) as usize;
        px[c] = (rgb[i00] as f64 * (1.0 - fx) * (1.0 - fy)
            + rgb[i10] as f64 * fx * (1.0 - fy)
            + rgb[i01] as f64 * (1.0 - fx) * fy
            + rgb[i11] as f64 * fx * fy) as f32;
    }
    px
}

/// Amostra bilinear de um plano f32 (um canal de um `Array4` NCHW),
/// com a borda replicada.
fn amostrar_plano(arr: &Array4<f32>, canal: usize, x: f64, y: f64) -> f64 {
    let (w, h) = (LARG as f64, ALT as f64);
    let x = x.clamp(0.0, w - 1.0);
    let y = y.clamp(0.0, h - 1.0);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(LARG - 1);
    let y1 = (y0 + 1).min(ALT - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let v00 = arr[[0, canal, y0, x0]] as f64;
    let v10 = arr[[0, canal, y0, x1]] as f64;
    let v01 = arr[[0, canal, y1, x0]] as f64;
    let v11 = arr[[0, canal, y1, x1]] as f64;
    v00 * (1.0 - fx) * (1.0 - fy) + v10 * fx * (1.0 - fy) + v01 * (1.0 - fx) * fy + v11 * fx * fy
}

/// Amostra bilinear de um buffer HWC f32 (3 canais), com a borda replicada.
fn amostrar_f32_3(dados: &[f32], largura: usize, altura: usize, x: f64, y: f64) -> [f32; 3] {
    if largura == 0 || altura == 0 || dados.is_empty() {
        return [0.0; 3];
    }
    let x = x.clamp(0.0, largura as f64 - 1.0);
    let y = y.clamp(0.0, altura as f64 - 1.0);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(largura - 1);
    let y1 = (y0 + 1).min(altura - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let mut px = [0.0f32; 3];
    for c in 0..3 {
        let i00 = (y0 * largura + x0) * 3 + c;
        let i10 = (y0 * largura + x1) * 3 + c;
        let i01 = (y1 * largura + x0) * 3 + c;
        let i11 = (y1 * largura + x1) * 3 + c;
        px[c] = (dados[i00] as f64 * (1.0 - fx) * (1.0 - fy)
            + dados[i10] as f64 * fx * (1.0 - fy)
            + dados[i01] as f64 * (1.0 - fx) * fy
            + dados[i11] as f64 * fx * fy) as f32;
    }
    px
}

/// Amostra bilinear de um buffer HWC f32 com ZERO fora da borda
/// (o `BORDER_CONSTANT, borderValue=0` do `warpAffine` do reflexo):
/// cada texel fora do retângulo vale 0.
fn amostrar_f32_3_zero(dados: &[f32], largura: usize, altura: usize, x: f64, y: f64) -> [f32; 3] {
    if largura == 0 || altura == 0 || dados.is_empty() {
        return [0.0; 3];
    }
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let mut px = [0.0f32; 3];
    for (dx, wx) in [(0i64, 1.0 - fx), (1i64, fx)] {
        for (dy, wy) in [(0i64, 1.0 - fy), (1i64, fy)] {
            let xx = x0 + dx;
            let yy = y0 + dy;
            if xx >= 0 && yy >= 0 && xx < largura as i64 && yy < altura as i64 {
                let base = (yy as usize * largura + xx as usize) * 3;
                for c in 0..3 {
                    px[c] += dados[base + c] * (wx * wy) as f32;
                }
            }
        }
    }
    px
}

/// Amostra bilinear dentro de uma caixa do quadro, com a borda da CAIXA
/// replicada (o `cv2.remap` sobre o recorte `quadro[y0:y1, x0:x1]` do
/// modo geométrico). `(x, y)` são relativos à caixa.
fn amostrar_u8_caixa(
    quadro: &Quadro,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    x: f64,
    y: f64,
) -> [f32; 3] {
    let w = (x1 - x0).max(1) as f64;
    let h = (y1 - y0).max(1) as f64;
    let ax = (x0 as f64 + x.clamp(0.0, w - 1.0)).clamp(0.0, quadro.largura as f64 - 1.0);
    let ay = (y0 as f64 + y.clamp(0.0, h - 1.0)).clamp(0.0, quadro.altura as f64 - 1.0);
    amostrar_u8(&quadro.rgb, quadro.largura, quadro.altura, ax, ay)
}

// ---------------------------------------------------------------------------
// Geometria da caixa do olho (o `caixa_olho` do Python, 769–800)
// ---------------------------------------------------------------------------

/// A caixa (inclinada) do olho + o retângulo reto que a contém.
#[derive(Clone, Copy, Debug)]
struct GeometriaOlho {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    origem: (f64, f64),
    cruz: (f64, f64),
    desce: (f64, f64),
    largura: f64,
    altura: f64,
}

/// Retângulo reto da imagem que contém a caixa (inclinada) do olho.
/// `giro_caixa` em graus (E3). `None` quando o olho é demasiado pequeno.
/// (O `overlay.rs` tem a sua própria cópia que só devolve o retângulo —
/// ver o cabeçalho: a unificação fica para depois.)
fn caixa_olho_geometria(
    quadro: &Quadro,
    canto_a: Ponto,
    canto_b: Ponto,
    giro_caixa: f64,
) -> Option<GeometriaOlho> {
    let eixo = (
        canto_b.x as f64 - canto_a.x as f64,
        canto_b.y as f64 - canto_a.y as f64,
    );
    let dist = (eixo.0 * eixo.0 + eixo.1 * eixo.1).sqrt();
    if dist < 10.0 {
        return None;
    }
    let largura = dist / FRACAO_CANTOS;
    let altura = largura * CAIXA_ALT / CAIXA_LARG;
    let mut ex = (eixo.0 / dist, eixo.1 / dist);
    let mut ey = (-ex.1, ex.0);
    if giro_caixa != 0.0 {
        let t = giro_caixa.to_radians();
        let (c, s) = (t.cos(), t.sin());
        ex = (c * ex.0 - s * ex.1, s * ex.0 + c * ex.1);
        ey = (c * ey.0 - s * ey.1, s * ey.0 + c * ey.1);
    }
    let cruz = (ex.0 * largura, ex.1 * largura);
    let desce = (ey.0 * altura, ey.1 * altura);
    let meio = (
        (canto_a.x as f64 + canto_b.x as f64) / 2.0,
        (canto_a.y as f64 + canto_b.y as f64) / 2.0,
    );
    let origem = (
        meio.0 - (cruz.0 + desce.0) / 2.0,
        meio.1 - (cruz.1 + desce.1) / 2.0,
    );
    let cantos = [
        origem,
        (origem.0 + cruz.0, origem.1 + cruz.1),
        (origem.0 + desce.0, origem.1 + desce.1),
        (origem.0 + cruz.0 + desce.0, origem.1 + cruz.1 + desce.1),
    ];
    let min_x = cantos.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let min_y = cantos.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let max_x = cantos.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
    let max_y = cantos.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
    let x0 = (min_x.floor() as i32 - 2).max(0);
    let y0 = (min_y.floor() as i32 - 2).max(0);
    let x1 = (max_x.ceil() as i32 + 2).min(quadro.largura as i32);
    let y1 = (max_y.ceil() as i32 + 2).min(quadro.altura as i32);
    if x1 - x0 < 8 || y1 - y0 < 8 {
        return None;
    }
    Some(GeometriaOlho {
        x0,
        y0,
        x1,
        y1,
        origem,
        cruz,
        desce,
        largura,
        altura,
    })
}

/// Recorta um olho alinhado pelos cantos (o `recortar` do Python, 735–767).
/// Enche `saida` ([1,3,64,96], RGB 0–1, NCHW): amostra bilinear a 192×128
/// e reduz com média de blocos 2×2 (o `INTER_AREA` do Python).
/// `tmp` é o buffer reutilizado do 192×128×3.
fn recortar_entrada(
    quadro: &Quadro,
    geo: &GeometriaOlho,
    saida: &mut Array4<f32>,
    tmp: &mut Vec<f32>,
) {
    const W2: usize = LARG * 2;
    const H2: usize = ALT * 2;
    tmp.resize(W2 * H2 * 3, 0.0);
    for j in 0..H2 {
        for i in 0..W2 {
            let u = (i as f64 + 0.5) / W2 as f64;
            let v = (j as f64 + 0.5) / H2 as f64;
            let mx = geo.origem.0 + u * geo.cruz.0 + v * geo.desce.0 - 0.5;
            let my = geo.origem.1 + u * geo.cruz.1 + v * geo.desce.1 - 0.5;
            let px = amostrar_u8(&quadro.rgb, quadro.largura, quadro.altura, mx, my);
            let base = (j * W2 + i) * 3;
            tmp[base] = px[0];
            tmp[base + 1] = px[1];
            tmp[base + 2] = px[2];
        }
    }
    for y in 0..ALT {
        for x in 0..LARG {
            for c in 0..3 {
                let mut soma = 0.0f32;
                for dy in 0..2 {
                    for dx in 0..2 {
                        soma += tmp[((2 * y + dy) * W2 + (2 * x + dx)) * 3 + c];
                    }
                }
                saida[[0, c, y, x]] = soma / 4.0 / 255.0;
            }
        }
    }
}

/// Espelha a entrada do modelo na horizontal (o olho direito é mostrado
/// espelhado ao modelo — o `entrada[:, :, ::-1]` do Python).
fn espelhar_entrada(entrada: &mut Array4<f32>) {
    for c in 0..3 {
        for y in 0..ALT {
            for x in 0..LARG / 2 {
                let x2 = LARG - 1 - x;
                let a = entrada[[0, c, y, x]];
                entrada[[0, c, y, x]] = entrada[[0, c, y, x2]];
                entrada[[0, c, y, x2]] = a;
            }
        }
    }
}

/// Aplica o mapa no próprio recorte 64×96 (o `deformar` do Python, 892–900).
/// Usado só pela rede pessoal (`meu_modelo.onnx`).
fn deformar(entrada: &Array4<f32>, mapa: &MapaFluxo, saida: &mut Array4<f32>) {
    for y in 0..ALT {
        for x in 0..LARG {
            let m = borda((x as f64 + 0.5) / LARG as f64) * borda((y as f64 + 0.5) / ALT as f64);
            let sx = x as f64 + m * mapa.get(y, x, 0) as f64 / 2.0 * LARG as f64;
            let sy = y as f64 + m * mapa.get(y, x, 1) as f64 / 2.0 * ALT as f64;
            let brilho = m * mapa.get(y, x, 2) as f64;
            for c in 0..3 {
                let v = amostrar_plano(entrada, c, sx, sy) + brilho;
                saida[[0, c, y, x]] = v.clamp(0.0, 1.0) as f32;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Morfologia (abertura: erode + dilate) — o `levantar_reflexo` do Python
// ---------------------------------------------------------------------------

/// Extremo deslizante 1D (mínimo ou máximo) sobre uma janela de raio
/// `raio` com a borda replicada. O(n) com uma deque monótona — o
/// núcleo da erosão/dilatação separável.
fn deslizar_extremo(entrada: &[f32], saida: &mut [f32], raio: usize, minimo: bool) {
    let n = entrada.len();
    if n == 0 {
        return;
    }
    let mut deque: VecDeque<usize> = VecDeque::new();
    let mut adicionado: isize = -1;
    for i in 0..n {
        let direita = (i + raio).min(n - 1) as isize;
        while adicionado < direita {
            adicionado += 1;
            let j = adicionado as usize;
            let v = entrada[j];
            while let Some(&tras) = deque.back() {
                let vt = entrada[tras];
                if (minimo && vt >= v) || (!minimo && vt <= v) {
                    deque.pop_back();
                } else {
                    break;
                }
            }
            deque.push_back(j);
        }
        let esquerda = i.saturating_sub(raio);
        while let Some(&frente) = deque.front() {
            if frente < esquerda {
                deque.pop_front();
            } else {
                break;
            }
        }
        saida[i] = entrada[*deque.front().expect("janela de morfologia vazia")];
    }
}

/// Extremo ao longo das linhas (HWC, 3 canais). `tmp_in`/`tmp_out` são
/// buffers reutilizados com pelo menos `largura` valores.
fn extremo_linhas(
    foto: &[f32],
    saida: &mut [f32],
    largura: usize,
    altura: usize,
    raio: usize,
    minimo: bool,
    tmp_in: &mut [f32],
    tmp_out: &mut [f32],
) {
    for y in 0..altura {
        for c in 0..3 {
            for x in 0..largura {
                tmp_in[x] = foto[(y * largura + x) * 3 + c];
            }
            deslizar_extremo(&tmp_in[..largura], &mut tmp_out[..largura], raio, minimo);
            for x in 0..largura {
                saida[(y * largura + x) * 3 + c] = tmp_out[x];
            }
        }
    }
}

/// Extremo ao longo das colunas (HWC, 3 canais).
fn extremo_colunas(
    foto: &[f32],
    saida: &mut [f32],
    largura: usize,
    altura: usize,
    raio: usize,
    minimo: bool,
    tmp_in: &mut [f32],
    tmp_out: &mut [f32],
) {
    for x in 0..largura {
        for c in 0..3 {
            for y in 0..altura {
                tmp_in[y] = foto[(y * largura + x) * 3 + c];
            }
            deslizar_extremo(&tmp_in[..altura], &mut tmp_out[..altura], raio, minimo);
            for y in 0..altura {
                saida[(y * largura + x) * 3 + c] = tmp_out[y];
            }
        }
    }
}

/// Abertura morfológica com elemento quadrado de raio `raio`
/// (erode e depois dilate, separável, borda replicada — o
/// `cv2.erode` + `cv2.dilate` com `BORDER_REPLICATE` do Python).
/// `foto` e `saida` têm `largura*altura*3` valores; `tmp` é o
/// intermediário com o mesmo tamanho.
fn abrir_morfologico(
    foto: &[f32],
    saida: &mut [f32],
    largura: usize,
    altura: usize,
    raio: usize,
    tmp: &mut [f32],
    tmp_in: &mut [f32],
    tmp_out: &mut [f32],
) {
    // Erode (mínimo): linhas e depois colunas, foto -> tmp.
    extremo_linhas(foto, tmp, largura, altura, raio, true, tmp_in, tmp_out);
    extremo_colunas(tmp, saida, largura, altura, raio, true, tmp_in, tmp_out);
    // Dilate (máximo): linhas e depois colunas, saida -> tmp -> saida.
    extremo_linhas(saida, tmp, largura, altura, raio, false, tmp_in, tmp_out);
    extremo_colunas(tmp, saida, largura, altura, raio, false, tmp_in, tmp_out);
}

/// Mediana de um vetor (o `np.median` do Python). Ordena uma cópia.
fn mediana(mut valores: Vec<f32>) -> f32 {
    if valores.is_empty() {
        return 0.0;
    }
    valores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let meio = valores.len() / 2;
    if valores.len() % 2 == 1 {
        valores[meio]
    } else {
        (valores[meio - 1] + valores[meio]) / 2.0
    }
}

/// Mediana por componente de uma lista de leituras [cima, direita]
/// (o `np.median(amostras, axis=0)` da calibração).
fn mediana_leituras(amostras: &[[f64; 2]]) -> [f64; 2] {
    let mut xs: Vec<f64> = amostras.iter().map(|a| a[0]).collect();
    let mut ys: Vec<f64> = amostras.iter().map(|a| a[1]).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let meio = |v: &Vec<f64>| {
        if v.is_empty() {
            0.0
        } else if v.len() % 2 == 1 {
            v[v.len() / 2]
        } else {
            (v[v.len() / 2 - 1] + v[v.len() / 2]) / 2.0
        }
    };
    [meio(&xs), meio(&ys)]
}

/// Cor média da bochecha (o `cor_pele` do Python, 904–919): mediana
/// das janelas 7×7 nos landmarks 234 e 454, por canal RGB.
/// Devolve `None` sem amostras válidas.
fn cor_pele(p: &[Ponto], quadro: &Quadro) -> Option<[f32; 3]> {
    if p.len() < 478 {
        return None;
    }
    let mut amostras: Vec<[f32; 3]> = Vec::new();
    for idx in [BOCHECHA_ESQ, BOCHECHA_DIR] {
        let x = p[idx].x as i32;
        let y = p[idx].y as i32;
        let x0 = (x - 3).max(0);
        let y0 = (y - 3).max(0);
        let x1 = (x + 4).min(quadro.largura as i32);
        let y1 = (y + 4).min(quadro.altura as i32);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let mut rs = Vec::new();
        let mut gs = Vec::new();
        let mut bs = Vec::new();
        for yy in y0..y1 {
            for xx in x0..x1 {
                let k = quadro.indice(xx as u32, yy as u32);
                rs.push(quadro.rgb[k] as f32);
                gs.push(quadro.rgb[k + 1] as f32);
                bs.push(quadro.rgb[k + 2] as f32);
            }
        }
        if !rs.is_empty() {
            amostras.push([mediana(rs), mediana(gs), mediana(bs)]);
        }
    }
    if amostras.is_empty() {
        return None;
    }
    // Mediana das (até 2) medianas — com 2 valores é a média.
    let mut cor = [0.0f32; 3];
    for c in 0..3 {
        let mut vs: Vec<f32> = amostras.iter().map(|a| a[c]).collect();
        vs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        cor[c] = if vs.len() == 1 {
            vs[0]
        } else {
            (vs[0] + vs[vs.len() - 1]) / 2.0
        };
    }
    Some(cor)
}

// ---------------------------------------------------------------------------
// ONNX Runtime (o padrão da Fase 1 — `poc/src/main.rs`, FASE B)
// ---------------------------------------------------------------------------

/// Caminho do modelo pessoal (`meu_modelo.onnx`): ao lado do programa,
/// senão no caminho do teste-02 (a mesma regra do `Config::caminho_warp`).
fn caminho_meu_modelo() -> PathBuf {
    let local = PathBuf::from("modelos/meu_modelo.onnx");
    if local.exists() {
        return local;
    }
    PathBuf::from("/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/meu_modelo.onnx")
}

/// Cria uma sessão ONNX (1 thread intra-op, 1 inter-op — o
/// `criar_sessao` do Python, 871–876). O `env` é criado uma vez no
/// `Corretor::novo` e partilhado pelas duas sessões.
fn criar_sessao(
    env: &ort::environment::Environment,
    caminho: &Path,
) -> Result<Session, Box<dyn std::error::Error>> {
    let builder = Session::builder(env)?;
    let builder = builder.with_intra_threads(1)?;
    let mut builder = builder.with_inter_threads(1)?;
    let sessao = builder.commit_from_file(caminho)?;
    Ok(sessao)
}

/// Corre o `warp.onnx` (o `rodar_warp` do Python, 879–888): entradas
/// `img` [1,3,64,96] e `turn` [1,2]; saídas `flow` [1,2,64,96] e
/// `bright` [1,1,64,96]. Enche `mapa` (orientação do modelo — o
/// chamador desespelha quando o olho é o direito).
/// As entradas são vistas sem cópia (`from_array_view`) sobre os
/// buffers reutilizados do `Corretor` (B4).
fn inferir_warp(
    sessao: &mut Session,
    entrada: &Array4<f32>,
    giro: &Array2<f32>,
    mapa: &mut MapaFluxo,
) -> Result<(), Box<dyn std::error::Error>> {
    let img = TensorRef::from_array_view(entrada)?;
    let turn = TensorRef::from_array_view(giro)?;
    let saidas = sessao.run(ort::inputs!["img" => img, "turn" => turn])?;
    let (forma_fluxo, fluxo) = saidas["flow"].try_extract_tensor::<f32>()?;
    if forma_fluxo.num_elements() != 2 * ALT * LARG {
        return Err(format!(
            "warp.onnx devolveu flow com {} elementos (esperava {})",
            forma_fluxo.num_elements(),
            2 * ALT * LARG
        )
        .into());
    }
    let (forma_brilho, brilho) = saidas["bright"].try_extract_tensor::<f32>()?;
    if forma_brilho.num_elements() != ALT * LARG {
        return Err(format!(
            "warp.onnx devolveu bright com {} elementos (esperava {})",
            forma_brilho.num_elements(),
            ALT * LARG
        )
        .into());
    }
    for y in 0..ALT {
        for x in 0..LARG {
            mapa.set(y, x, 0, fluxo[y * LARG + x]);
            mapa.set(y, x, 1, fluxo[ALT * LARG + y * LARG + x]);
            mapa.set(y, x, 2, brilho[y * LARG + x]);
        }
    }
    Ok(())
}

/// Corre a rede pessoal (`meu_modelo.onnx`, o `redesenho` do Python):
/// entradas `movido` / `original` [1,3,64,96] e `giro` [1,2]; saída
/// `residuo` [1,3,64,96] (CHW). Enche `residuo` (reutilizado).
fn inferir_redesenho(
    sessao: &mut Session,
    movido: &Array4<f32>,
    original: &Array4<f32>,
    giro: &Array2<f32>,
    residuo: &mut Vec<f32>,
) -> Result<(), Box<dyn std::error::Error>> {
    let m = TensorRef::from_array_view(movido)?;
    let o = TensorRef::from_array_view(original)?;
    let g = TensorRef::from_array_view(giro)?;
    let saidas = sessao.run(ort::inputs!["movido" => m, "original" => o, "giro" => g])?;
    let (forma, dados) = saidas["residuo"].try_extract_tensor::<f32>()?;
    if forma.num_elements() != 3 * ALT * LARG {
        return Err(format!(
            "meu_modelo.onnx devolveu residuo com {} elementos (esperava {})",
            forma.num_elements(),
            3 * ALT * LARG
        )
        .into());
    }
    residuo.clear();
    residuo.extend_from_slice(dados);
    Ok(())
}

// ---------------------------------------------------------------------------
// Aplicar o mapa do warp na imagem (a 2.ª metade do `_girar_olho`)
// ---------------------------------------------------------------------------

/// Aplica o mapa de fluxo no quadro completo, dentro da caixa do olho
/// (o `_girar_olho` do Python, 1532–1639, 2.ª metade). `mapa` está na
/// orientação da imagem (já desespelhado quando o olho é o direito);
/// `residuo` (HWC f32, 96×64, orientação da imagem, RGB) é a correção
/// da rede pessoal, quando existe; `destaque` é a camada do reflexo —
/// `(camada, origem, largura, altura)` da camada, em pixels do quadro —
/// e `centro_iris` o centro da íris em pixels do quadro.
/// A máscara é `borda(pu) × borda(pv)` (1 no meio da caixa, 0 na
/// beirada) e só se escreve onde ela é > 0. (`saida` é a imagem com a
/// correção; `fonte` é a imagem sem o reflexo.)
fn aplicar_mapa(
    saida: &mut Quadro,
    fonte: &Quadro,
    geo: &GeometriaOlho,
    mapa: &MapaFluxo,
    residuo: Option<&[f32]>,
    destaque: Option<(&[f32], (i32, i32), usize, usize)>,
    centro_iris: (f64, f64),
) {
    // Reflexo: deslocamento da íris no recorte 96×64, amostrado no
    // centro da íris (o `mx, my` do Python). O reflexo segue metade do
    // movimento da íris (`REFLEXO_SEGUE` = 0,5).
    let desloc_reflexo: Option<(f64, f64)> = destaque.map(|_| {
        let pu_iris = (((centro_iris.0 - geo.origem.0) * geo.cruz.0
            + (centro_iris.1 - geo.origem.1) * geo.cruz.1)
            / (geo.largura * geo.largura))
            .clamp(0.0, 1.0);
        let pv_iris = (((centro_iris.0 - geo.origem.0) * geo.desce.0
            + (centro_iris.1 - geo.origem.1) * geo.desce.1)
            / (geo.altura * geo.altura))
            .clamp(0.0, 1.0);
        let ix = ((pu_iris * LARG as f64) as usize).min(LARG - 1);
        let iy = ((pv_iris * ALT as f64) as usize).min(ALT - 1);
        let mx = mapa.get(iy, ix, 0).clamp(-1.0, 1.0) as f64;
        let my = mapa.get(iy, ix, 1).clamp(-1.0, 1.0) as f64;
        (
            (mx / 2.0 * geo.cruz.0 + my / 2.0 * geo.desce.0) * 0.5,
            (mx / 2.0 * geo.cruz.1 + my / 2.0 * geo.desce.1) * 0.5,
        )
    });
    for gy in geo.y0.max(0)..(geo.y1 as u32).min(saida.altura) as i32 {
        for gx in geo.x0.max(0)..(geo.x1 as u32).min(saida.largura) as i32 {
            // Coordenadas normalizadas da caixa (centro do pixel).
            let pu = (((gx as f64 + 0.5 - geo.origem.0) * geo.cruz.0
                + (gy as f64 + 0.5 - geo.origem.1) * geo.cruz.1)
                / (geo.largura * geo.largura));
            let pv = (((gx as f64 + 0.5 - geo.origem.0) * geo.desce.0
                + (gy as f64 + 0.5 - geo.origem.1) * geo.desce.1)
                / (geo.altura * geo.altura));
            let mascara = borda(pu) * borda(pv);
            if mascara <= 0.0 {
                continue;
            }
            // Fluxo e brilho no mapa (o `cv2.remap` do Python, replicate).
            let fx = pu * LARG as f64 - 0.5;
            let fy = pv * ALT as f64 - 0.5;
            let fluxo = mapa.amostrar(fx, fy);
            // O fluxo desloca metade do seu valor, pesado pela máscara,
            // ao longo dos eixos da caixa (o `a, d` do Python).
            let a = mascara * fluxo[0] as f64 / 2.0;
            let d = mascara * fluxo[1] as f64 / 2.0;
            let sx = gx as f64 + a * geo.cruz.0 + d * geo.desce.0;
            let sy = gy as f64 + a * geo.cruz.1 + d * geo.desce.1;
            let luz = mascara * fluxo[2] as f64 * 255.0;
            let mut px = amostrar_u8(&fonte.rgb, fonte.largura, fonte.altura, sx, sy);
            px[0] += luz as f32;
            px[1] += luz as f32;
            px[2] += luz as f32;
            if let Some(res) = residuo {
                // O resíduo é amostrado nas coordenadas do mapa (já na
                // orientação da imagem) e pesa `mascara × 255`.
                let extra = amostrar_f32_3(res, LARG, ALT, fx, fy);
                px[0] += extra[0] * mascara as f32 * 255.0;
                px[1] += extra[1] * mascara as f32 * 255.0;
                px[2] += extra[2] * mascara as f32 * 255.0;
            }
            if let Some((camada, origem, larg_c, alt_c)) = destaque {
                // `warpAffine` com translação = deslocamento do reflexo,
                // zero fora da camada (o `BORDER_CONSTANT` do Python).
                let (dx, dy) = desloc_reflexo.unwrap_or((0.0, 0.0));
                let camada_px = amostrar_f32_3_zero(
                    camada,
                    larg_c,
                    alt_c,
                    gx as f64 - origem.0 as f64 + dx,
                    gy as f64 - origem.1 as f64 + dy,
                );
                px[0] += camada_px[0];
                px[1] += camada_px[1];
                px[2] += camada_px[2];
            }
            let k = saida.indice(gx as u32, gy as u32);
            for c in 0..3 {
                // O `+ 0,5` do Python (arredondar ao converter para u8).
                saida.rgb[k + c] = (px[c] as f64 + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Aplica o modo geométrico dentro da caixa do olho (o
/// `_girar_geometrico` do Python, 1980–2033). `alvo` é o centro para
/// onde a íris deve ir, em pixels do quadro (o `_alvo_iris`);
/// `centro_iris` é o landmark da íris (p[468]/p[473]); `ao_longo` é o
/// eixo do olho (canto_b − canto_a, unitário); `forca` é a força deste
/// olho (0–1). A rede pessoal NÃO se aplica aqui (ela foi treinada
/// sobre o warp). (`saida` é a imagem com a correção; `quadro` é a fonte.)
fn aplicar_geometrico(
    saida: &mut Quadro,
    quadro: &Quadro,
    geo: &GeometriaOlho,
    alvo: (f64, f64),
    centro_iris: (f64, f64),
    ao_longo: (f64, f64),
    raio: f64,
    comp: f64,
    forca: f64,
) {
    // O deslocamento é escalado pela força e travado em 35% da largura.
    let mut desloc_x = (alvo.0 - centro_iris.0) * forca;
    let mut desloc_y = (alvo.1 - centro_iris.1) * forca;
    let norma = (desloc_x * desloc_x + desloc_y * desloc_y).sqrt();
    if norma < 0.5 {
        return;
    }
    let maximo = 0.35 * comp;
    if norma > maximo {
        desloc_x *= maximo / norma;
        desloc_y *= maximo / norma;
    }
    let para_baixo = (-ao_longo.1, ao_longo.0);
    let raio_x = raio * 1.9;
    let raio_y = raio * 1.6;
    // O Python usa `np.arange` (coordenadas inteiras, sem +0,5) e o
    // remap é relativo à caixa, com a borda DA CAIXA replicada.
    for gy in geo.y0.max(0)..(geo.y1 as u32).min(saida.altura) as i32 {
        for gx in geo.x0.max(0)..(geo.x1 as u32).min(saida.largura) as i32 {
            let rel_x = gx as f64 - centro_iris.0;
            let rel_y = gy as f64 - centro_iris.1;
            let ao = rel_x * ao_longo.0 + rel_y * ao_longo.1;
            let ab = rel_x * para_baixo.0 + rel_y * para_baixo.1;
            let dist = ((ao / raio_x).powi(2) + (ab / raio_y).powi(2)).sqrt();
            let peso = 1.0 - suavizar_subida(dist, 0.7, 1.0);
            if peso <= 0.0 {
                continue;
            }
            // dst(gx, gy) = src(gx − desloc × peso): a íris move-se
            // PARA o alvo (amostrar atrás do deslocamento).
            let movido = amostrar_u8_caixa(
                quadro,
                geo.x0,
                geo.y0,
                geo.x1,
                geo.y1,
                gx as f64 - desloc_x * peso - geo.x0 as f64,
                gy as f64 - desloc_y * peso - geo.y0 as f64,
            );
            let k = saida.indice(gx as u32, gy as u32);
            for c in 0..3 {
                let origem = saida.rgb[k + c] as f64;
                saida.rgb[k + c] =
                    (origem * (1.0 - peso) + movido[c] as f64 * peso).clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Alvo da íris (o `_alvo_iris` do Python, 1645–1667): para onde a íris
/// deve ir, em pixels do quadro. Devolve `(alvo, raio, comp)`:
/// - `alvo`: centro calibrado da íris (onde ela estava quando a pessoa
///   olhava para a lente) ou, sem calibrar, o meio do olho subido pela
///   altura da câmera (`camera_acima`, 10°);
/// - `raio`: raio da íris em pixels (diâmetro × 12/11,7 / 2);
/// - `comp`: largura do olho (distância entre os cantos).
fn alvo_iris(
    p: &[Ponto],
    i: usize,
    centro_iris_cal: Option<[f64; 2]>,
    camera_acima: f64,
) -> ((f64, f64), f64, f64) {
    let (a, b, _, _, _) = OLHOS[i];
    let comp = (((p[b].x - p[a].x) as f64).powi(2) + ((p[b].y - p[a].y) as f64).powi(2))
        .sqrt()
        .max(1e-3);
    let ao_longo = (
        (p[b].x - p[a].x) as f64 / comp,
        (p[b].y - p[a].y) as f64 / comp,
    );
    let para_baixo = (-ao_longo.1, ao_longo.0);
    let meio = (
        (p[a].x as f64 + p[b].x as f64) / 2.0,
        (p[a].y as f64 + p[b].y as f64) / 2.0,
    );
    let raio = diametro_iris(p, i) * 12.0 / 11.7 / 2.0;
    let alvo = if let Some(cal) = centro_iris_cal {
        (
            meio.0 + ao_longo.0 * (cal[0] * comp) + para_baixo.0 * (cal[1] * comp),
            meio.1 + ao_longo.1 * (cal[0] * comp) + para_baixo.1 * (cal[1] * comp),
        )
    } else {
        let sobe = raio * camera_acima.to_radians().sin();
        (
            meio.0 - para_baixo.0 * sobe,
            meio.1 - para_baixo.1 * sobe,
        )
    };
    (alvo, raio, comp)
}

// ---------------------------------------------------------------------------
// Proteção do reflexo (o `levantar_reflexo` do Python, 814–866)
// ---------------------------------------------------------------------------

/// Reflexo mais estreito que 34% do diâmetro da íris.
const REFLEXO_LARG_MAX: f64 = 0.34;
/// Dentro de 40% do diâmetro: conta tudo; na borda da íris: não conta.
const REFLEXO_DISCO_CHEIO: f64 = 0.4;
const REFLEXO_DISCO_ZERO: f64 = 0.5;
/// Quanto mais claro que o entorno o ponto precisa de ser.
const REFLEXO_LUZ_ZERO: f64 = 14.0;
const REFLEXO_LUZ_CHEIA: f64 = 34.0;

/// Tira o reflexo do retângulo do olho e devolve a camada de luz.
///
/// `fonte` é o quadro inteiro (a camada limpa é escrita no retângulo,
/// em `geo`); `centro_iris` é o centro da íris em coordenadas do
/// retângulo; `diametro` é o diâmetro da íris em pixels. `camada` sai
/// com o tamanho do retângulo (HWC f32, RGB), a zeros fora do reflexo.
/// Devolve `true` quando há reflexo que valha a pena (soma ≥ 34).
/// Os buffers (`buf_foto`, `buf_morf`, `buf_inter`, `tmp_a`, `tmp_b`)
/// são os reutilizados do `Corretor` (B4 — nada alocado por quadro).
fn levantar_reflexo(
    fonte: &mut Quadro,
    geo: &GeometriaOlho,
    centro_iris: (f64, f64),
    diametro: f64,
    camada: &mut Vec<f32>,
    buf_foto: &mut Vec<f32>,
    buf_morf: &mut Vec<f32>,
    buf_inter: &mut Vec<f32>,
    tmp_a: &mut Vec<f32>,
    tmp_b: &mut Vec<f32>,
) -> bool {
    if !diametro.is_finite() || diametro < 6.0 {
        return false; // pequeno demais na imagem para separar reflexo de ruído
    }
    let alcance = (((REFLEXO_LARG_MAX * diametro - 1.0) / 2.0).ceil() as i64).clamp(1, 16) as usize;
    let metade = REFLEXO_DISCO_ZERO * diametro + alcance as f64 + 1.0;
    let larg_r = (geo.x1 - geo.x0).max(0) as usize;
    let alt_r = (geo.y1 - geo.y0).max(0) as usize;
    if larg_r == 0 || alt_r == 0 {
        return false;
    }
    let (cx, cy) = centro_iris;
    let wx0 = (cx - metade).floor().max(0.0) as usize;
    let wy0 = (cy - metade).floor().max(0.0) as usize;
    let wx1 = (cx + metade).ceil().min(larg_r as f64) as usize;
    let wy1 = (cy + metade).ceil().min(alt_r as f64) as usize;
    if wx1 <= wx0 + 2 || wy1 <= wy0 + 2 {
        return false;
    }
    let w = wx1 - wx0;
    let h = wy1 - wy0;
    // Janela em f32 RGB.
    buf_foto.clear();
    buf_foto.resize(w * h * 3, 0.0);
    for j in 0..h {
        for i in 0..w {
            let k = fonte.indice(
                (geo.x0 as usize + wx0 + i) as u32,
                (geo.y0 as usize + wy0 + j) as u32,
            );
            let base = (j * w + i) * 3;
            buf_foto[base] = fonte.rgb[k] as f32;
            buf_foto[base + 1] = fonte.rgb[k + 1] as f32;
            buf_foto[base + 2] = fonte.rgb[k + 2] as f32;
        }
    }
    // Abertura morfológica (mínimo e depois máximo): apaga pontos
    // brilhantes estreitos e deixa o resto como estava.
    buf_morf.clear();
    buf_morf.resize(w * h * 3, 0.0);
    buf_inter.clear();
    buf_inter.resize(w * h * 3, 0.0);
    let tmp_n = w.max(h);
    tmp_a.resize(tmp_n, 0.0);
    tmp_b.resize(tmp_n, 0.0);
    abrir_morfologico(buf_foto, buf_morf, w, h, alcance, buf_inter, tmp_a, tmp_b);
    // Camada do tamanho do retângulo, a zeros fora da janela.
    camada.clear();
    camada.resize(larg_r * alt_r * 3, 0.0);
    let mut soma = 0.0f64;
    for j in 0..h {
        for i in 0..w {
            let base = (j * w + i) * 3;
            let extra = [
                buf_foto[base] - buf_morf[base],
                buf_foto[base + 1] - buf_morf[base + 1],
                buf_foto[base + 2] - buf_morf[base + 2],
            ];
            // Brilho como o olho pesa as cores (RGB: 0,299 R + 0,587 G
            // + 0,114 B — o Python usa BGR, os pesos são os mesmos,
            // só muda a ordem dos canais).
            let luz = 0.299 * extra[0] as f64 + 0.587 * extra[1] as f64 + 0.114 * extra[2] as f64;
            let dist = (((wx0 + i) as f64 + 0.5 - cx).powi(2)
                + ((wy0 + j) as f64 + 0.5 - cy).powi(2))
            .sqrt()
                / diametro;
            let peso = suavizar_subida(luz, REFLEXO_LUZ_ZERO, REFLEXO_LUZ_CHEIA)
                * (1.0 - suavizar_subida(dist, REFLEXO_DISCO_CHEIO, REFLEXO_DISCO_ZERO));
            soma += luz * peso;
            let base_camada = ((wy0 + j) * larg_r + (wx0 + i)) * 3;
            for c in 0..3 {
                camada[base_camada + c] = extra[c].max(0.0) * peso as f32;
            }
        }
    }
    if soma < REFLEXO_LUZ_CHEIA {
        return false; // nem um pixel de reflexo
    }
    // Limpa: foto menos a camada, dentro da janela.
    for j in 0..h {
        for i in 0..w {
            let base = (j * w + i) * 3;
            let base_camada = ((wy0 + j) * larg_r + (wx0 + i)) * 3;
            let k = fonte.indice(
                (geo.x0 as usize + wx0 + i) as u32,
                (geo.y0 as usize + wy0 + j) as u32,
            );
            for c in 0..3 {
                fonte.rgb[k + c] =
                    (buf_foto[base + c] - camada[base_camada + c]).clamp(0.0, 255.0) as u8;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Corretor
// ---------------------------------------------------------------------------

/// Contadores de diagnóstico do Corretor (os `vezes_*` do Python) +
/// as últimas medidas. A Fase 3 lê-os com `Corretor::estatisticas`
/// para medir o programa (quantas vezes o mapa foi reusado, quantas
/// vezes o plano B desenhou, etc.). Sem o acessor estes contadores
/// seriam código morto (só escritos, nunca lidos).
#[derive(Clone, Copy, Debug, Default)]
pub struct Estatisticas {
    /// Quantas vezes o mapa de fluxo foi reusado, por olho.
    pub vezes_reuso: [u64; 2],
    /// Quantas vezes o rosto foi segurado (0,25 s sem detecção).
    pub vezes_hold: u64,
    /// Trocas contato/pausa registadas por `definir_contato`.
    pub trocas_contato: u64,
    /// Quantas vezes o rosto saiu do centro.
    pub vezes_fora_centro: u64,
    /// Quantos quadros com algum olho a expandir.
    pub vezes_expandir: u64,
    /// Quantas vezes o plano B desenhou o overlay.
    pub vezes_plano_b: u64,
    /// Quantos quadros com a cabeça reta.
    pub vezes_cabeca_reta: u64,
    /// Quantas avaliações de luz foram feitas.
    pub vezes_claro_auto: u64,
    /// Quantas vezes o overlay em perfil desenhou.
    pub vezes_overlay_perfil: u64,
    /// Quantas vezes o transplante de íris aplicou (Path A).
    pub vezes_transplante: u64,
    /// Quantas vezes o gate do transplante passou o original (G1–G7).
    pub vezes_transplante_gate: u64,
    /// Gate do transplante por motivo (índice `MotivoGate::indice`,
    /// ordem G1, G2, G3, G4, G5-oclusão, G5-reflexo, G7) — para a
    /// Fase 3 calibrar os limiares por motivo.
    pub vezes_transplante_gate_motivos: [u64; 7],
    /// Última distância do landmark 195 ao centro, em pixels.
    pub dist_centro: f64,
    /// Última luz média medida (0–1), se já avaliada.
    pub luz_media: Option<f64>,
}

/// O corretor de olhar (o `Corretor` do Python, 920–2040).
///
/// Guarda o estado entre quadros: as sessões ONNX, os filtros, a
/// calibração, a força por olho, os mapas de fluxo reutilizados e os
/// buffers (B4 — nada alocado no caminho quente).
pub struct Corretor {
    /// Instantâneo da configuração (a UI muda-o via `atualizar_config`).
    cfg: Config,
    /// Sessão do `warp.onnx` (`None` sem o modelo — B18, cai para
    /// o modo geométrico).
    sessao_warp: Option<Session>,
    /// Sessão da rede pessoal (`meu_modelo.onnx`, `None` sem ela).
    sessao_redesenho: Option<Session>,
    /// Usar a rede pessoal quando ela existe (padrão: sim).
    usar_redesenho: bool,
    /// Suavizadores OneEuro do olhar (um por componente).
    filtros: [OneEuro; 2],
    /// "Lugar usual" (para onde a pessoa mais olha, assumido a tela).
    usual: Option<[f64; 2]>,
    n_usual: u64,
    /// Tempo do quadro anterior (para o `dt`); `None` no primeiro.
    tempo: Option<f64>,
    /// Tempo do quadro atual (para o `estado_texto` e as janelas de 5 s).
    tempo_atual: f64,
    /// Força atual por olho (0–1, rampa de 150 ms).
    forca_atual: [f64; 2],
    /// Mapa de fluxo guardado por olho (reutilizado quando o giro
    /// quase não muda).
    mapas: [Option<MapaFluxo>; 2],
    /// Mapa da inferência atual (reutilizado, nunca alocado por quadro).
    buf_mapa: MapaFluxo,
    /// Giro do último quadro em que o modelo rodou, por olho.
    ultimo_giro: [Option<[f64; 2]>; 2],
    /// Força do último quadro em que o modelo rodou, por olho.
    ultima_forca: [f64; 2],
    /// Quantas vezes o mapa foi reutilizado, por olho.
    vezes_reuso: [u64; 2],
    /// Amostras da calibração em curso (`None` = não está a calibrar).
    amostras: Option<Vec<[f64; 2]>>,
    /// Início da calibração em curso.
    inicio_calib: Option<Instant>,
    /// Calibração terminada e ainda não entregue ao `main.rs`
    /// (`tomar_calibrado` consome-a).
    calibracao_pendente: Option<[f64; 2]>,
    /// Centro da íris na calibração [ao_longo, para_baixo], em fração
    /// da largura do olho (`None` = sem calibrar).
    centro_iris_cal: Option<[f64; 2]>,
    /// Quadros seguidos com o olho coberto, por olho.
    oclusao_cont: [u32; 2],
    /// Olho coberto neste momento, por olho.
    ocluido: [bool; 2],
    /// Último aviso de oclusão (limitado a 1 por 5 s).
    aviso_oclusao: Option<Instant>,
    /// Últimos pontos válidos (para segurar o rosto 0,25 s).
    ultimo_p: Option<Vec<Ponto>>,
    /// Tempo dos últimos pontos válidos.
    tempo_ultimo_p: Option<f64>,
    /// Quantas vezes o rosto foi segurado.
    vezes_hold: u64,
    /// O rosto está pequeno demais para a correção aparecer (B10:
    /// só vale quando a correção não foi aplicada neste quadro).
    rosto_pequeno: bool,
    /// Algum olho foi corrigido neste quadro.
    corrigiu_neste_quadro: bool,
    /// O último quadro não tinha rosto (para o `estado_texto`).
    sem_rosto: bool,
    /// Estado da máquina de contato (vindo de `definir_contato`).
    em_contato: bool,
    /// Trocas contato/pausa.
    trocas_contato: u64,
    /// Fade do overlay, por olho.
    fade: [EstadoFade; 2],
    /// Respiração da pupila, por olho.
    pupila: [EstadoPupila; 2],
    /// Gerador aleatório (tempos da pupila; a máquina tem o seu).
    rng: RngSimples,
    /// Rolagem da cabeça em graus (landmarks 4/168).
    rolagem: f64,
    /// A cabeça está reta (|rolagem| ≤ 18°, histerese 20°/18°).
    cabeca_reta: bool,
    /// Olhos abertos (métrica DELE, com histerese).
    olho_aberto: [bool; 2],
    /// Distância do landmark 195 ao centro do quadro, em pixels.
    dist_centro: f64,
    /// O rosto está fora do centro (B9, com histerese).
    rosto_fora_centro: bool,
    /// Quantas vezes o rosto saiu do centro.
    vezes_fora_centro: u64,
    /// O olho está a expandir (íris no terço de baixo + contato).
    expandir_ativo: [bool; 2],
    /// Quantas vezes algum olho expandiu.
    vezes_expandir: u64,
    /// Tempo do primeiro rosto (janela de 5 s da luz e da resolução).
    tempo_inicio: Option<f64>,
    /// Última avaliação da luz (1×/s, nos 5 s iniciais).
    tempo_ultima_luz: Option<f64>,
    /// Última luz média medida (0–1).
    luz_media: Option<f64>,
    /// Aviso de pouca luz (só aviso, nunca ajusta o brilho).
    aviso_luz_baixa: bool,
    /// Baixa resolução decidida nos 5 s iniciais (`None` = ainda não).
    aviso_baixa_resolucao: Option<bool>,
    /// Quantas vezes o plano B desenhou o overlay.
    vezes_plano_b: u64,
    /// Quantos quadros com a cabeça reta.
    vezes_cabeca_reta: u64,
    /// Quantas avaliações de luz foram feitas.
    vezes_claro_auto: u64,
    /// Quantas vezes o overlay em perfil desenhou.
    vezes_overlay_perfil: u64,
    /// Quantas vezes o transplante de íris aplicou (Path A).
    vezes_transplante: u64,
    /// Gate do transplante por motivo (ver `Estatisticas`).
    vezes_transplante_gate_motivos: [u64; 7],
    /// Quantas vezes o gate do transplante passou o original (G1–G7).
    vezes_transplante_gate: u64,
    /// Estado One Euro do transplante, por olho (centro + raio).
    transplante_estado: [EstadoTransplante; 2],
    // --- buffers reutilizados (B4) ---
    /// Entrada do warp [1,3,64,96], RGB 0–1.
    entrada_warp: Array4<f32>,
    /// Giro para o warp [1,2] (giro_usado, já com o espelho do olho 1).
    giro_warp: Array2<f32>,
    /// Recorte movido pelo mapa (entrada da rede pessoal).
    buf_movido: Array4<f32>,
    /// Resíduo da rede pessoal (CHW, 3×64×96).
    buf_residuo: Vec<f32>,
    /// Resíduo em HWC (96×64×3), na orientação da imagem.
    buf_residuo_hwc: Vec<f32>,
    /// Recorte 192×128×3 (supersample do `recortar_entrada`).
    buf_recorte: Vec<f32>,
    /// Quadro sem o reflexo (cópia reutilizada do quadro de entrada).
    fonte: Quadro,
    /// Camada do reflexo por olho (tamanho do retângulo do olho).
    destaque_camada: [Vec<f32>; 2],
    /// Há reflexo guardado neste olho?
    destaque_tem: [bool; 2],
    /// Origem da camada no quadro (x0, y0 do retângulo).
    destaque_origem: [(i32, i32); 2],
    /// Tamanho da camada (largura, altura do retângulo).
    destaque_tamanho: [(usize, usize); 2],
    /// Janela do reflexo em f32.
    buf_foto: Vec<f32>,
    /// Janela sem o reflexo (abertura morfológica).
    buf_morf: Vec<f32>,
    /// Intermediário da abertura morfológica.
    buf_morf_inter: Vec<f32>,
    /// Buffers de linha da morfologia (tamanho = max(largura, altura)).
    buf_linha_a: Vec<f32>,
    buf_linha_b: Vec<f32>,
    /// Já se avisou que o warp falhou (avisar uma vez só).
    aviso_warp_falhou: bool,
}

impl Corretor {
    /// Cria o corretor. NUNCA falha por falta do modelo: sem
    /// `warp.onnx` (ou sem o ONNX Runtime) o modo warp cai para o
    /// geométrico (B18) e o programa continua. O ambiente `ort` é
    /// criado uma vez e partilhado pelas duas sessões.
    pub fn novo(cfg: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let mut sessao_warp = None;
        let mut sessao_redesenho = None;
        let env = match ort::init().with_name("contato_visual").build() {
            Ok(env) => Some(env),
            Err(erro) => {
                eprintln!(
                    "Aviso: ONNX Runtime nao carregou ({erro}); modo warp cai para geometrico (B18)."
                );
                None
            }
        };
        if let Some(env) = &env {
            let caminho_warp = Config::caminho_warp();
            if caminho_warp.exists() {
                match criar_sessao(env, &caminho_warp) {
                    Ok(sessao) => sessao_warp = Some(sessao),
                    Err(erro) => eprintln!(
                        "Aviso: warp.onnx nao abriu ({erro}); modo warp cai para geometrico (B18)."
                    ),
                }
            } else {
                eprintln!(
                    "Aviso: warp.onnx nao encontrado em {}; modo warp cai para geometrico (B18).",
                    caminho_warp.display()
                );
            }
            let caminho_modelo = caminho_meu_modelo();
            if caminho_modelo.exists() {
                match criar_sessao(env, &caminho_modelo) {
                    Ok(sessao) => sessao_redesenho = Some(sessao),
                    Err(erro) => eprintln!(
                        "Aviso: meu_modelo.onnx nao abriu ({erro}); a rede pessoal fica desligada."
                    ),
                }
            }
        }
        Ok(Corretor {
            cfg: cfg.clone(),
            sessao_warp,
            sessao_redesenho,
            usar_redesenho: true,
            filtros: [OneEuro::novo(1.0, 0.2); 2],
            usual: None,
            n_usual: 0,
            tempo: None,
            tempo_atual: 0.0,
            forca_atual: [0.0, 0.0],
            mapas: [None, None],
            buf_mapa: MapaFluxo::novo(),
            ultimo_giro: [None, None],
            ultima_forca: [0.0, 0.0],
            vezes_reuso: [0, 0],
            amostras: None,
            inicio_calib: None,
            calibracao_pendente: None,
            // Restaurado do `config.json` ao arranque (o `calibrado`
            // já vinha no `cfg` clonado em `cfg: cfg.clone()` acima).
            centro_iris_cal: cfg.centro_iris_cal,
            oclusao_cont: [0, 0],
            ocluido: [false, false],
            aviso_oclusao: None,
            ultimo_p: None,
            tempo_ultimo_p: None,
            vezes_hold: 0,
            rosto_pequeno: false,
            corrigiu_neste_quadro: false,
            sem_rosto: true,
            em_contato: true,
            trocas_contato: 0,
            fade: [EstadoFade::novo(); 2],
            pupila: [EstadoPupila::novo(); 2],
            rng: RngSimples::novo(),
            rolagem: 0.0,
            cabeca_reta: true,
            olho_aberto: [false, false],
            dist_centro: 0.0,
            rosto_fora_centro: false,
            vezes_fora_centro: 0,
            expandir_ativo: [false, false],
            vezes_expandir: 0,
            tempo_inicio: None,
            tempo_ultima_luz: None,
            luz_media: None,
            aviso_luz_baixa: false,
            aviso_baixa_resolucao: None,
            vezes_plano_b: 0,
            vezes_cabeca_reta: 0,
            vezes_claro_auto: 0,
            vezes_overlay_perfil: 0,
            vezes_transplante: 0,
            vezes_transplante_gate_motivos: [0; 7],
            vezes_transplante_gate: 0,
            transplante_estado: [EstadoTransplante::default(); 2],
            entrada_warp: Array4::zeros((1, 3, ALT, LARG)),
            giro_warp: Array2::zeros((1, 2)),
            buf_movido: Array4::zeros((1, 3, ALT, LARG)),
            buf_residuo: Vec::new(),
            buf_residuo_hwc: Vec::new(),
            buf_recorte: Vec::new(),
            fonte: Quadro::novo(0, 0),
            destaque_camada: [Vec::new(), Vec::new()],
            destaque_tem: [false, false],
            destaque_origem: [(0, 0), (0, 0)],
            destaque_tamanho: [(0, 0), (0, 0)],
            buf_foto: Vec::new(),
            buf_morf: Vec::new(),
            buf_morf_inter: Vec::new(),
            buf_linha_a: Vec::new(),
            buf_linha_b: Vec::new(),
            aviso_warp_falhou: false,
        })
    }

    /// Repõe o estado de corrida (o `reiniciar` do Python, 949–996):
    /// o "lugar usual", a força, os mapas, a calibração em curso, o
    /// centro da íris calibrado, a oclusão, o rosto segurado, os
    /// contadores de reuso e de plano B, a pupila e o fade. NÃO toca
    /// nas sessões, na configuração, no gerador aleatório nem na
    /// `calibracao_pendente` (uma calibração terminada continua a ser
    /// entregue ao `main.rs` uma vez — o Python também não apagava o
    /// `cfg.calibrado` no `reiniciar`).
    pub fn reiniciar(&mut self) {
        self.usual = None;
        self.n_usual = 0;
        self.tempo = None;
        self.forca_atual = [0.0, 0.0];
        self.mapas = [None, None];
        self.amostras = None;
        self.inicio_calib = None;
        self.centro_iris_cal = None;
        self.oclusao_cont = [0, 0];
        self.ocluido = [false, false];
        self.aviso_oclusao = None;
        self.ultimo_p = None;
        self.tempo_ultimo_p = None;
        self.vezes_hold = 0;
        self.rosto_pequeno = false;
        self.corrigiu_neste_quadro = false;
        self.ultimo_giro = [None, None];
        self.ultima_forca = [0.0, 0.0];
        self.vezes_reuso = [0, 0];
        self.trocas_contato = 0;
        self.vezes_plano_b = 0;
        self.vezes_overlay_perfil = 0;
        self.vezes_transplante = 0;
        self.vezes_transplante_gate_motivos = [0; 7];
        self.vezes_transplante_gate = 0;
        self.transplante_estado = [EstadoTransplante::default(); 2];
        self.fade = [EstadoFade::novo(); 2];
        self.pupila = [EstadoPupila::novo(); 2];
        // O Python repõe também a rolagem, a cabeça reta e os
        // contadores de centro/luz/expandir. O `olho_aberto` do Python
        // volta a [True, True] — aqui volta a [false, false]: o
        // `olhos_abertos()` alimenta a contagem da máquina, por isso
        // os olhos têm de ser medidos de novo antes de a contagem
        // poder começar (a mesma razão do `[false, false]` do `novo`).
        // Os filtros OneEuro NÃO são repostos (o Python também não os
        // repõe no `reiniciar`).
        self.rolagem = 0.0;
        self.cabeca_reta = true;
        self.olho_aberto = [false, false];
        self.vezes_cabeca_reta = 0;
        self.vezes_claro_auto = 0;
        self.vezes_fora_centro = 0;
        self.expandir_ativo = [false, false];
        self.vezes_expandir = 0;
        self.dist_centro = 0.0;
        self.rosto_fora_centro = false;
        self.tempo_inicio = None;
        self.tempo_ultima_luz = None;
        self.luz_media = None;
        self.aviso_luz_baixa = false;
        self.aviso_baixa_resolucao = None;
        self.destaque_tem = [false, false];
    }

    /// Começa a calibração (o `comecar_calibracao` do Python, 1109):
    /// o loop corre `corrigir` 3,0 s mesmo com o contato desligado e
    /// a calibração recolhe amostras nesse tempo.
    pub fn comecar_calibracao(&mut self) {
        self.amostras = Some(Vec::new());
        self.inicio_calib = Some(Instant::now());
    }

    /// Apaga a calibração (o `apagar_calibracao` do Python): limpa o
    /// centro da íris calibrado, a calibração em curso e a pendente,
    /// e o `calibrado` do instantâneo (o `main.rs` apaga o seu e grava).
    pub fn apagar_calibracao(&mut self) {
        self.centro_iris_cal = None;
        self.amostras = None;
        self.inicio_calib = None;
        self.calibracao_pendente = None;
        self.cfg.calibrado = None;
    }

    /// Recebe a configuração nova da UI (impedimento M1): copia campo
    /// a campo, SEM alocar. O `calibrado` NÃO vem daqui — é o Corretor
    /// que o possui (a calibração escreve-o; o `main.rs` lê-o com
    /// `tomar_calibrado` e grava-o). Campos de outros módulos (fonte,
    /// câmera, gravação, câmera virtual, contagem) não são copiados:
    /// o Corretor não os usa.
    pub fn atualizar_config(&mut self, cfg: &Config) {
        self.cfg.forca = cfg.forca;
        self.cfg.camera_acima = cfg.camera_acima;
        self.cfg.vertical_total = cfg.vertical_total;
        self.cfg.vertical_zero = cfg.vertical_zero;
        self.cfg.lado_total = cfg.lado_total;
        self.cfg.lado_zero = cfg.lado_zero;
        self.cfg.cabeca_cima_total = cfg.cabeca_cima_total;
        self.cfg.cabeca_cima_zero = cfg.cabeca_cima_zero;
        self.cfg.cabeca_lado_total = cfg.cabeca_lado_total;
        self.cfg.cabeca_lado_zero = cfg.cabeca_lado_zero;
        self.cfg.modo = cfg.modo;
        self.cfg.proteger_reflexo = cfg.proteger_reflexo;
        self.cfg.oclusao = cfg.oclusao;
        self.cfg.oclusao_limiar = cfg.oclusao_limiar;
        self.cfg.oclusao_quadros = cfg.oclusao_quadros;
        self.cfg.oclusao_dois_sinais = cfg.oclusao_dois_sinais;
        self.cfg.oclusao_iris_min = cfg.oclusao_iris_min;
        self.cfg.reusar_mapa = cfg.reusar_mapa;
        self.cfg.reusar_mapa_giro = cfg.reusar_mapa_giro;
        self.cfg.reusar_mapa_forca = cfg.reusar_mapa_forca;
        self.cfg.compensar_pose = cfg.compensar_pose;
        self.cfg.compensar_pose_fracao = cfg.compensar_pose_fracao;
        self.cfg.olho_min_px = cfg.olho_min_px;
        self.cfg.brilho_iris = cfg.brilho_iris;
        self.cfg.brilho_pupila = cfg.brilho_pupila;
        self.cfg.brilho_esclera = cfg.brilho_esclera;
        self.cfg.brilho_auto = cfg.brilho_auto;
        self.cfg.temporizar_contato = cfg.temporizar_contato;
        self.cfg.tempo_contato = cfg.tempo_contato;
        self.cfg.tempo_pausa = cfg.tempo_pausa;
        self.cfg.overlay_plano_b = cfg.overlay_plano_b;
        self.cfg.temporizar_aleatorio = cfg.temporizar_aleatorio;
        self.cfg.pupila_respira = cfg.pupila_respira;
        self.cfg.deslocamento_iris = cfg.deslocamento_iris;
        self.cfg.mascara_9_pontos = cfg.mascara_9_pontos;
        self.cfg.resolucao = cfg.resolucao;
        self.cfg.cor_iris = cfg.cor_iris;
        self.cfg.centro_limite_px = cfg.centro_limite_px;
        self.cfg.expandir_baixo = cfg.expandir_baixo;
        self.cfg.regra_cabeca_reta = cfg.regra_cabeca_reta;
        self.cfg.deslocamento_centrado = cfg.deslocamento_centrado;
        self.cfg.delineador = cfg.delineador;
        self.cfg.sombra = cfg.sombra;
        self.cfg.overlay_desloc_fator = cfg.overlay_desloc_fator;
        self.cfg.overlay_perfil = cfg.overlay_perfil;
        self.cfg.claro_auto_luz_fraca = cfg.claro_auto_luz_fraca;
        self.cfg.mensagem_centro = cfg.mensagem_centro;
        self.cfg.transplante_fonte = cfg.transplante_fonte.clone();
        self.cfg.transplante_sensibilidade = cfg.transplante_sensibilidade;
        self.cfg.transplante_one_euro = cfg.transplante_one_euro;
        self.cfg.transplante_cor_match = cfg.transplante_cor_match;
        self.cfg.transplante_doador = cfg.transplante_doador;
        self.cfg.transplante_raio_min_px = cfg.transplante_raio_min_px;
        self.cfg.transplante_diam_desacordo_max = cfg.transplante_diam_desacordo_max;
    }

    /// Recebe o estado da máquina de contato (impedimento M4): o
    /// `main.rs` chama-o depois de `maquina.atualizar` em cada quadro,
    /// para a pausa não perder o fade de 0,5 s (o `corrigir` continua
    /// a correr enquanto o fade está ativo — ver `fade_ativo`).
    pub fn definir_contato(&mut self, em_contato: bool) {
        if em_contato != self.em_contato {
            self.trocas_contato += 1;
        }
        self.em_contato = em_contato;
    }

    /// Liga/desliga a rede pessoal (o `usar_redesenho` do Python).
    pub fn definir_usar_redesenho(&mut self, usar: bool) {
        self.usar_redesenho = usar;
    }

    /// Olhos abertos no último `corrigir` (métrica DELE, com
    /// histerese — impedimento M3). Antes do primeiro quadro com
    /// rosto, `[false, false]` (a contagem não começa antes da
    /// primeira medição real).
    pub fn olhos_abertos(&self) -> [bool; 2] {
        self.olho_aberto
    }

    /// Algum fade ainda está ativo (alfa > 0): o `main.rs` usa-o para
    /// continuar a chamar `corrigir` durante o fade de 0,5 s da pausa
    /// (impedimento M4).
    pub fn fade_ativo(&self) -> bool {
        self.fade[0].alfa > 0.0 || self.fade[1].alfa > 0.0
    }

    /// Algum olho foi corrigido no último `corrigir`.
    pub fn corrigindo(&self) -> bool {
        self.corrigiu_neste_quadro
    }

    /// O rosto está fora do centro (aviso "centralize o rosto", B9).
    pub fn rosto_fora_centro(&self) -> bool {
        self.rosto_fora_centro
    }

    /// O rosto está pequeno demais para a correção aparecer (B10).
    pub fn rosto_pequeno(&self) -> bool {
        self.rosto_pequeno
    }

    /// Aviso de pouca luz (só aviso, nos 5 s iniciais).
    pub fn aviso_luz_baixa(&self) -> bool {
        self.aviso_luz_baixa
    }

    /// Baixa resolução decidida nos 5 s iniciais (`None` = ainda não).
    pub fn aviso_baixa_resolucao(&self) -> Option<bool> {
        self.aviso_baixa_resolucao
    }

    /// Contadores de diagnóstico + últimas medidas (ver `Estatisticas`).
    pub fn estatisticas(&self) -> Estatisticas {
        Estatisticas {
            vezes_reuso: self.vezes_reuso,
            vezes_hold: self.vezes_hold,
            trocas_contato: self.trocas_contato,
            vezes_fora_centro: self.vezes_fora_centro,
            vezes_expandir: self.vezes_expandir,
            vezes_plano_b: self.vezes_plano_b,
            vezes_cabeca_reta: self.vezes_cabeca_reta,
            vezes_claro_auto: self.vezes_claro_auto,
            vezes_overlay_perfil: self.vezes_overlay_perfil,
            vezes_transplante: self.vezes_transplante,
            vezes_transplante_gate_motivos: self.vezes_transplante_gate_motivos,
            vezes_transplante_gate: self.vezes_transplante_gate,
            dist_centro: self.dist_centro,
            luz_media: self.luz_media,
        }
    }

    /// Está a calibrar (`amostras is not None` no Python).
    pub fn calibrando(&self) -> bool {
        self.amostras.is_some()
    }

    /// Entrega a calibração terminada ao `main.rs` (impedimento M2):
    /// devolve `Some([cima, direita])` uma vez e limpa a pendência.
    /// O `main.rs` escreve-o no seu `cfg.calibrado` e grava.
    pub fn tomar_calibrado(&mut self) -> Option<[f64; 2]> {
        self.calibracao_pendente.take()
    }

    /// Centro da íris medido na calibração, para o `main.rs` o gravar
    /// no `config.json`. CÓPIA, sem limpar: ao contrário do
    /// `calibracao_pendente` (só pendência de entrega), este campo é
    /// estado vivo do Corretor — `girar_geometrico` (`:2348`) e o
    /// overlay (`:2393`) lêem-no em cada quadro; um `.take()` aqui
    /// apagá-lo-ia a seguir ao primeiro quadro e a correção voltava
    /// ao alvo sem calibrar. O `main.rs` só grava quando o valor
    /// difere do que já tem no `cfg` (comparação lá).
    pub fn centro_iris_cal(&self) -> Option<[f64; 2]> {
        self.centro_iris_cal
    }

    /// Linha de estado (o `self.estado` do Python, 1512–1536),
    /// calculada quando pedida, sem guardar String. O `main.rs`
    /// mostra-a na janela.
    pub fn estado_texto(&self) -> String {
        if self.amostras.is_some() {
            return "CALIBRANDO: olhe para a CAMERA".to_string();
        }
        if self.sem_rosto {
            return "sem rosto".to_string();
        }
        if self.cfg.modo == Modo::Desligado {
            return "DESLIGADO (tecla V para trocar o modo)".to_string();
        }
        let mut estado = if self.ocluido[0] || self.ocluido[1] {
            "mao/cabelo no olho: sem correcao".to_string()
        } else {
            let media = (self.forca_atual[0] + self.forca_atual[1]) / 2.0;
            if media > 0.05 {
                let nome_modo = match self.cfg.modo {
                    Modo::Warp => "warp",
                    Modo::Geometrico => "geometric",
                    Modo::Overlay => "overlay",
                    Modo::TransplanteIris => "transplante",
                    Modo::Desligado => "desligado",
                };
                format!("corrigindo {:3.0}% [{}]", media * 100.0, nome_modo)
            } else {
                "olhando longe/piscando: sem correcao".to_string()
            }
        };
        if self.rosto_pequeno {
            estado += " | rosto pequeno: chegue mais perto da camera";
        }
        if !self.cabeca_reta {
            estado += &format!(" | cabeca inclinada {:+.0} graus", self.rolagem);
        }
        // O aviso de pouca luz só se mostra nos 5 s iniciais (a
        // corrotina dele desliga o indicador depois disso; o valor
        // medido fica registrado).
        if self.aviso_luz_baixa {
            if let Some(t0) = self.tempo_inicio {
                if self.tempo_atual - t0 <= 5.0 {
                    estado += " | pouca luz: acenda mais luz";
                }
            }
        }
        if self.cfg.mensagem_centro && self.rosto_fora_centro {
            estado += " | centralize o rosto";
        }
        if self.aviso_baixa_resolucao == Some(true) {
            if let Some(t0) = self.tempo_inicio {
                if self.tempo_atual - t0 <= 5.0 {
                    estado += " | resolução baixa";
                }
            }
        }
        estado
    }
}

impl Corretor {
    /// Devolve o quadro com os olhos corrigidos (não altera o original)
    /// — o `corrigir` do Python (1223–1540), com as diferenças
    /// registradas no relatório da P1:
    /// - o temporizador e a contagem vivem na `MaquinaContato` (o
    ///   `main.rs` chama-a antes); aqui só se lê `em_contato`
    ///   (via `definir_contato`);
    /// - a razão de olho aberto do Python (0,10/0,18) é a métrica
    ///   DELE (`leitura_olhar`, `contato.rs`);
    /// - o aviso "centralize o rosto" tem histerese (B9): entra acima
    ///   do limite, só sai abaixo de 80% dele (o Python usava um
    ///   limiar seco);
    /// - nos retornos antecipados (sem rosto, sem leitura, a calibrar)
    ///   os avisos ficam como estavam (o Python já tinha atualizado o
    ///   `rosto_pequeno` no início; aqui o valor só é escrito no fim
    ///   de um quadro completo — ver B10).
    /// Sem fonte nativa: o transplante amostra do quadro de trabalho
    /// (fallback D-01); com ela, amostra do nativo
    /// (`corrigir_com_fonte_nativa`).
    pub fn corrigir(&mut self, quadro: &Quadro, p: Option<&[Ponto]>, tempo: f64) -> Quadro {
        self.corrigir_com_fonte_nativa(quadro, p, tempo, None)
    }

    /// O `corrigir` com a fonte nativa opcional (Path A, D-01 opção C):
    /// `nativo` é o quadro nativo + landmarks nativos, ambos por
    /// referência (zero-copy — o `bruto` vive no loop do `main.rs` até
    /// `corrigir` retornar). O transplante extrai o crop do olho em
    /// coordenadas nativas e amostra a textura daí; a composição é no
    /// quadro de trabalho. `None` = amostrar do quadro de trabalho
    /// (o fallback, seleccionado também por `transplante_fonte`).
    pub fn corrigir_com_fonte_nativa(
        &mut self,
        quadro: &Quadro,
        p: Option<&[Ponto]>,
        tempo: f64,
        nativo: Option<(&Quadro, &[Ponto])>,
    ) -> Quadro {
        self.tempo_atual = tempo;
        // 1. Resolver os pontos: segurar o último rosto por 0,25 s
        // quando o detector o perde por um instante (novidade 0.3.1).
        let mut pontos_hold: Vec<Ponto> = Vec::new();
        let pontos: &[Ponto] = match p {
            Some(pontos) if pontos.len() >= 478 => {
                match &mut self.ultimo_p {
                    Some(buf) => {
                        buf.clear();
                        buf.extend_from_slice(pontos);
                    }
                    None => {
                        self.ultimo_p = Some(pontos.to_vec());
                    }
                }
                self.tempo_ultimo_p = Some(tempo);
                self.sem_rosto = false;
                pontos
            }
            _ => {
                let segurar = match (&self.ultimo_p, self.tempo_ultimo_p) {
                    (Some(ult), Some(t0)) if tempo - t0 <= SEGURAR_ROSTO_S => {
                        self.vezes_hold += 1;
                        pontos_hold = ult.clone();
                        true
                    }
                    _ => false,
                };
                if segurar {
                    self.sem_rosto = false;
                    &pontos_hold
                } else {
                    self.forca_atual = [0.0, 0.0];
                    self.mapas = [None, None];
                    self.sem_rosto = true;
                    return quadro.clone();
                }
            }
        };
        let p = pontos;

        // Rosto pequeno demais no quadro: a correção fica invisível
        // (olho com 12 px no v05, nada mudou nos pixels).
        let largura_media_olho = (largura_olho(p, 0) + largura_olho(p, 1)) / 2.0;
        let rosto_pequeno_bruto =
            largura_media_olho < self.cfg.olho_min_px * (quadro.largura as f64 / 640.0);

        let dt = match self.tempo {
            Some(t0) => tempo - t0,
            None => 1.0 / 30.0,
        }
        .clamp(0.0, 0.1); // B3: mesmo teto de 0,1 s do loop (main.rs DT_TETO_S) e da máquina (contato.rs:507).
        self.tempo = Some(tempo);
        self.corrigiu_neste_quadro = false;

        // v0.8 (A67/A44) — mensagem de centro: distância do landmark
        // 195 ao centro do quadro (B9, com histerese: entra acima do
        // limite, sai abaixo de 80% dele, para não tremeluzir).
        self.dist_centro = distancia_centro(p, quadro.largura, quadro.altura);
        let limite_centro = self.cfg.centro_limite_px * (quadro.largura as f64 / 640.0);
        if self.dist_centro > limite_centro && !self.rosto_fora_centro {
            self.vezes_fora_centro += 1;
            self.rosto_fora_centro = true;
        } else if self.dist_centro < limite_centro * CENTRO_SAIDA_FRACAO {
            self.rosto_fora_centro = false;
        }

        // v0.6 (A34) — rolagem da cabeça (landmarks 4/168) com
        // histerese: sai de reto acima de 20 graus, só volta a reto
        // dentro de 18. A cabeça NÃO desliga a correção — ela compensa
        // (giro_caixa) e só avisa (decisão testada na v0.6).
        self.rolagem = rolagem_cabeca(p);
        if self.rolagem.abs() > ROLAGEM_TRAVA {
            self.cabeca_reta = false;
        } else if self.rolagem.abs() <= ROLAGEM_VOLTA {
            self.cabeca_reta = true;
        }
        if self.cabeca_reta {
            self.vezes_cabeca_reta += 1;
        }

        // expandEyes DELE (A45): íris no terço de baixo + contato.
        // O EFEITO vive no overlay.rs; aqui fica só o estado por olho.
        for i in 0..2 {
            let iris_idx = OLHOS[i].2;
            self.expandir_ativo[i] = self.cfg.expandir_baixo
                && self.em_contato
                && p[iris_idx].y as f64 > 2.0 * quadro.altura as f64 / 3.0;
        }
        if self.expandir_ativo[0] || self.expandir_ativo[1] {
            self.vezes_expandir += 1;
        }

        // v1.0 (A38) — aviso de pouca luz igual ao dele: a corrotina
        // dele reavalia 1×/s nos 5 s iniciais; a fórmula é a média
        // simples (r+g+b)/3 sobre todos os pixels. O aviso continua
        // sendo só aviso: não ajusta brilho (fator_auto = 1,0 sempre).
        if self.tempo_inicio.is_none() {
            self.tempo_inicio = Some(tempo);
        }
        if self.cfg.brilho_auto {
            if let Some(t0) = self.tempo_inicio {
                if tempo - t0 <= 5.0 {
                    let reavaliar = match self.tempo_ultima_luz {
                        None => true,
                        Some(t) => tempo - t >= 1.0,
                    };
                    if reavaliar {
                        self.tempo_ultima_luz = Some(tempo);
                        let luz = overlay::luz_media(quadro);
                        self.luz_media = Some(luz);
                        self.aviso_luz_baixa = luz < 0.5;
                        self.vezes_claro_auto += 1;
                        if self.aviso_luz_baixa {
                            eprintln!(
                                "pouca luz no ambiente (lum {luz:.2}); acenda mais luz"
                            );
                        }
                    }
                }
            }
        }
        // v0.9 (A74) — indicador de baixa resolução, como o
        // lowResolution dele: decidido nos 5 s iniciais.
        if self.aviso_baixa_resolucao.is_none() {
            if let Some(t0) = self.tempo_inicio {
                if tempo - t0 <= 5.0 {
                    self.aviso_baixa_resolucao =
                        Some(matches!(self.cfg.resolucao, Resolucao::Baixa));
                }
            }
        }

        // Para onde os olhos apontam (métrica DELE, com histerese).
        let leitura = match leitura_olhar(p, self.olho_aberto) {
            Some(l) => l,
            None => return quadro.clone(),
        };
        self.olho_aberto = leitura.olhos_abertos;
        let (cima_cab, lado_cab, _) = leitura.cabeca;
        let cabeca_mag = (cima_cab * cima_cab + lado_cab * lado_cab).sqrt();
        // v1.0 (§5) — cabeça além da trava (o overlay não aplica): o
        // limite é o "zero" da trava de cabeça.
        let cabeca_travada = cima_cab.abs() > self.cfg.cabeca_cima_zero
            || lado_cab.abs() > self.cfg.cabeca_lado_zero;
        let olhar_bruto = [leitura.olhar.0, leitura.olhar.1]; // (vertical, horizontal) → [f64; 2] (calibrar/usual indexam).

        // Calibração em curso: recolhe amostras e devolve o quadro
        // como está até terminar (2,5 s).
        if self.amostras.is_some() {
            let ambos_abertos = self.olho_aberto[0] && self.olho_aberto[1];
            if self.calibrar(olhar_bruto, ambos_abertos, p) {
                return quadro.clone();
            }
        }

        // "Lugar usual" = onde a pessoa mais olha (assumido como a
        // tela): média corrente com constante de tempo de 60 s.
        if self.olho_aberto[0] && self.olho_aberto[1] && cabeca_mag <= 20.0 {
            self.n_usual += 1;
            let parte = (dt / 60.0).max(1.0 / self.n_usual as f64);
            match self.usual {
                None => self.usual = Some(olhar_bruto),
                Some(u) => {
                    self.usual = Some([
                        u[0] + (olhar_bruto[0] - u[0]) * parte,
                        u[1] + (olhar_bruto[1] - u[1]) * parte,
                    ]);
                }
            }
        }

        // Olhar relativo ao zero (calibrado, ou usual + altura da câmera).
        let olhar_sem_filtro = if let Some(cal) = self.cfg.calibrado {
            [olhar_bruto[0] - cal[0], olhar_bruto[1] - cal[1]]
        } else {
            let usual = self.usual.unwrap_or(olhar_bruto);
            [
                olhar_bruto[0] - usual[0] - self.cfg.camera_acima,
                olhar_bruto[1] - usual[1],
            ]
        };
        let olhar = [
            self.filtros[0].filtrar(olhar_sem_filtro[0], dt),
            self.filtros[1].filtrar(olhar_sem_filtro[1], dt),
        ];
        let preciso = [-olhar[0], -olhar[1]]; // giro necessário para encarar a câmera
        // Módulo do olhar em graus (gate G4 do transplante: fora do
        // cone ~20°–30° desliga-se).
        let olhar_mag = (olhar[0] * olhar[0] + olhar[1] * olhar[1]).sqrt();

        // E6 — curva em S nos limiares de olhar e cabeça.
        let trava_geral = caindo_suave(
            (olhar[0] * olhar[0] + olhar[1] * olhar[1]).sqrt(),
            self.cfg.vertical_total,
            self.cfg.vertical_zero,
        ) * caindo_suave(olhar[1].abs(), self.cfg.lado_total, self.cfg.lado_zero)
            * caindo_suave(
                cima_cab.abs(),
                self.cfg.cabeca_cima_total,
                self.cfg.cabeca_cima_zero,
            )
            * caindo_suave(
                lado_cab.abs(),
                self.cfg.cabeca_lado_total,
                self.cfg.cabeca_lado_zero,
            )
            * self.cfg.forca.clamp(0.0, 1.0);

        // E3 — giro da caixa para compensar o yaw da cabeça.
        let giro_caixa = if self.cfg.compensar_pose {
            -lado_cab * self.cfg.compensar_pose_fracao
        } else {
            0.0
        };

        // v0.6 (A37) — a pupila respira: 0,5–1,2×, passo 0,01 a cada
        // 0,1 s, limites sorteados a cada ciclo (min 0,5–1,0, max
        // 1,0–1,2). Só no modo overlay e no transplante (D-07).
        if matches!(self.cfg.modo, Modo::Overlay | Modo::TransplanteIris) {
            for i in 0..2 {
                let novo_min = self.rng.uniforme(0.5, 1.0);
                let novo_max = self.rng.uniforme(1.0, 1.2);
                let ativo = self.cfg.pupila_respira;
                self.pupila[i].atualizar(dt, ativo, novo_min, novo_max);
            }
        }

        // Fonte dos pixels: sem o reflexo, para o giro não deformá-lo.
        if self.cfg.proteger_reflexo {
            if self.fonte.largura != quadro.largura || self.fonte.altura != quadro.altura {
                self.fonte = Quadro::novo(quadro.largura, quadro.altura);
            }
            self.fonte.rgb.copy_from_slice(&quadro.rgb);
            for i in 0..2 {
                let (a, b, iris, _, _) = OLHOS[i];
                let geo = match caixa_olho_geometria(quadro, p[a], p[b], giro_caixa) {
                    Some(g) => g,
                    None => {
                        self.destaque_tem[i] = false;
                        continue;
                    }
                };
                let centro = (
                    p[iris].x as f64 - geo.x0 as f64,
                    p[iris].y as f64 - geo.y0 as f64,
                );
                let diametro = diametro_iris(p, i);
                let achado = levantar_reflexo(
                    &mut self.fonte,
                    &geo,
                    centro,
                    diametro,
                    &mut self.destaque_camada[i],
                    &mut self.buf_foto,
                    &mut self.buf_morf,
                    &mut self.buf_morf_inter,
                    &mut self.buf_linha_a,
                    &mut self.buf_linha_b,
                );
                self.destaque_tem[i] = achado;
                self.destaque_origem[i] = (geo.x0, geo.y0);
                self.destaque_tamanho[i] = (
                    (geo.x1 - geo.x0).max(0) as usize,
                    (geo.y1 - geo.y0).max(0) as usize,
                );
            }
        } else {
            self.destaque_tem = [false, false];
        }

        let mut saida = quadro.clone();
        if self.cfg.modo == Modo::Desligado {
            self.forca_atual = [0.0, 0.0];
            self.mapas = [None, None];
            // v0.9 (A75) — o contorno é da cena, não do efeito: o loop
            // desenha-o na saída, depois de corrigir.
            self.rosto_pequeno = rosto_pequeno_bruto;
            return saida;
        }

        // A fonte limpa sai do `self` para o loop (o `girar_olho`
        // precisa de `&mut self` e da fonte ao mesmo tempo).
        let mut fonte_local = std::mem::replace(&mut self.fonte, Quadro::novo(0, 0));
        let fonte_ref: &Quadro = if self.cfg.proteger_reflexo {
            &fonte_local
        } else {
            quadro
        };
        for i in 0..2 {
            let coberto = self.olho_coberto(quadro, p, i, giro_caixa);
            // Alvo: a razão do Python (subindo 0,10→0,18) é o booleano
            // da métrica DELE (contrato: sem razão em lado nenhum).
            let mut alvo = if self.olho_aberto[i] { trava_geral } else { 0.0 };
            if coberto {
                alvo = 0.0;
            }
            // v0.5 — na pausa do contato, o alvo é zero: o olho volta
            // ao natural (a rampa de 150 ms suaviza a saída). Overlay
            // e transplante (D-07); warp/geometric não temporizam.
            if matches!(self.cfg.modo, Modo::Overlay | Modo::TransplanteIris)
                && self.cfg.temporizar_contato
                && !self.em_contato
            {
                alvo = 0.0;
            }
            // v0.7 (A60/A62) — fade do overlay, igual ao dele. Só no
            // overlay e no transplante (D-07): a rampa de 150 ms
            // continua para warp/geometric.
            if matches!(self.cfg.modo, Modo::Overlay | Modo::TransplanteIris) {
                let aberto = self.olho_aberto[i];
                let reta = self.cabeca_reta;
                self.fade[i].atualizar(alvo, dt, aberto, reta);
            }
            let passo = dt.max(0.0) / RAMPA_FORCA_S; // liga/desliga suave em 150 ms
            self.forca_atual[i] += (alvo - self.forca_atual[i]).clamp(-passo, passo);
            let giro = [
                (preciso[0] * self.forca_atual[i]).clamp(-GIRO_MAX, GIRO_MAX),
                (preciso[1] * self.forca_atual[i]).clamp(-GIRO_MAX, GIRO_MAX),
            ];
            let forca = self.forca_atual[i];
            let modo = self.cfg.modo;
            if forca < FORCA_MINIMA
                || (modo != Modo::Overlay
                    && modo != Modo::TransplanteIris
                    && giro[0].hypot(giro[1]) < GIRO_MINIMO)
            {
                self.mapas[i] = None;
                let diametro = diametro_iris(p, i);
                let diametro_ok = diametro.is_finite() && diametro > 0.0;
                let aberto = self.olho_aberto[i];
                // v0.5 — plano B: o warp não aplica (cabeça virada além
                // da trava, força zero), mas o olho está aberto e a íris
                // é válida — desenha o overlay com força 0,7 em vez de
                // deixar o olho como está.
                if (modo == Modo::Warp || modo == Modo::Geometrico)
                    && self.cfg.overlay_plano_b
                    && aberto
                    && !coberto
                    && diametro_ok
                {
                    self.desenhar_overlay_olho(&mut saida, quadro, p, i, 0.7, 1.0, giro_caixa);
                    self.vezes_plano_b += 1;
                    self.corrigiu_neste_quadro = true;
                // v1.0 (§5) — overlay em perfil a 0,7: no modo overlay,
                // com a cabeça além da trava (e SÓ nesse caso), desenha
                // o overlay a 0,7 como o plano B.
                } else if modo == Modo::Overlay
                    && self.cfg.overlay_perfil
                    && self.em_contato
                    && cabeca_travada
                    && aberto
                    && !coberto
                    && diametro_ok
                {
                    self.desenhar_overlay_olho(&mut saida, quadro, p, i, 0.7, 1.0, giro_caixa);
                    self.vezes_overlay_perfil += 1;
                    self.corrigiu_neste_quadro = true;
                // Fase 2 — transplante em perfil a 0,7: o mesmo caso
                // do overlay_perfil, com a textura real da íris. Sem
                // isto o transplante ficava mudo nos vídeos de perfil
                // (v03/v07: 0% aplicado, 0 gates) porque a `trava_geral`
                // zera a força quando a cabeça vira — e o gate G4 do
                // transplante é sobre o OLHAR, não sobre a cabeça, por
                // isso não disparava. O gate G1–G7 continua a correr
                // dentro do transplante; usa o mesmo `overlay_perfil`
                // (paridade: um só comportamento de perfil).
                } else if modo == Modo::TransplanteIris
                    && self.cfg.overlay_perfil
                    && self.em_contato
                    && cabeca_travada
                    && aberto
                    && !coberto
                    && diametro_ok
                {
                    let aplicado = self.desenhar_transplante_olho(
                        &mut saida,
                        quadro,
                        p,
                        i,
                        0.7,
                        1.0,
                        giro_caixa,
                        olhar_mag,
                        dt,
                        coberto,
                        nativo,
                    );
                    if aplicado {
                        self.corrigiu_neste_quadro = true;
                    }
                }
                continue;
            }
            let aplicado = match modo {
                Modo::Overlay => {
                    let alfa = self.fade[i].alfa.clamp(0.0, 1.0);
                    let f = forca.clamp(0.0, 1.0);
                    self.desenhar_overlay_olho(&mut saida, quadro, p, i, f, alfa, giro_caixa);
                    true
                }
                Modo::TransplanteIris => {
                    let alfa = self.fade[i].alfa.clamp(0.0, 1.0);
                    let f = forca.clamp(0.0, 1.0);
                    self.desenhar_transplante_olho(
                        &mut saida,
                        quadro,
                        p,
                        i,
                        f,
                        alfa,
                        giro_caixa,
                        olhar_mag,
                        dt,
                        coberto,
                        nativo,
                    )
                }
                Modo::Geometrico => self.girar_geometrico(&mut saida, quadro, p, i, giro_caixa),
                Modo::Warp => {
                    if self.girar_olho(&mut saida, fonte_ref, p, i, giro, giro_caixa) {
                        true
                    } else {
                        // B18 — sem o modelo (ou com o warp falhado), o
                        // geométrico é o caminho de reserva.
                        self.girar_geometrico(&mut saida, quadro, p, i, giro_caixa)
                    }
                }
                Modo::Desligado => false, // inalcançável (verificado acima)
            };
            if aplicado {
                self.corrigiu_neste_quadro = true;
            }
        }
        // Repõe a fonte limpa no `self` (ver o `mem::replace` acima).
        std::mem::swap(&mut self.fonte, &mut fonte_local);
        // B10 — o aviso de rosto pequeno só vale quando a correção
        // NÃO foi aplicada neste quadro (falha da correção, não só
        // um olho pequeno no quadro).
        self.rosto_pequeno = rosto_pequeno_bruto && !self.corrigiu_neste_quadro;
        saida
    }

    /// Modo warp: corre o `warp.onnx` e aplica o mapa (`_girar_olho`
    /// do Python, 1532–1639). Devolve `false` quando não aplica (sem
    /// geometria, sem sessão, inferência falhada) — o chamador cai
    /// para o geométrico (B18).
    fn girar_olho(
        &mut self,
        saida: &mut Quadro,
        fonte: &Quadro,
        p: &[Ponto],
        i: usize,
        giro: [f64; 2],
        giro_caixa: f64,
    ) -> bool {
        let (a, b, iris, _, _) = OLHOS[i];
        let geo = match caixa_olho_geometria(fonte, p[a], p[b], giro_caixa) {
            Some(g) => g,
            None => return false,
        };
        recortar_entrada(fonte, &geo, &mut self.entrada_warp, &mut self.buf_recorte);
        // Os modelos só conhecem um olho: o outro é mostrado espelhado.
        let espelho = i == 1;
        if espelho {
            espelhar_entrada(&mut self.entrada_warp);
        }
        let giro_usado = if espelho {
            [giro[0], -giro[1]]
        } else {
            giro
        };
        self.giro_warp[[0, 0]] = giro_usado[0] as f32;
        self.giro_warp[[0, 1]] = giro_usado[1] as f32;

        // E1c — se o giro e a força quase não mudaram, o mapa anterior
        // já é a resposta: pula a inferência do modelo neste quadro.
        let reutilizar = self.cfg.reusar_mapa
            && self.mapas[i].is_some()
            && self.ultimo_giro[i].is_some()
            && {
                let ultimo = self.ultimo_giro[i].unwrap();
                (giro_usado[0] - ultimo[0]).abs() < self.cfg.reusar_mapa_giro
                    && (giro_usado[1] - ultimo[1]).abs() < self.cfg.reusar_mapa_giro
                    && (self.forca_atual[i] - self.ultima_forca[i]).abs()
                        < self.cfg.reusar_mapa_forca
            };
        let mut residuo_pronto = false;
        if reutilizar {
            self.vezes_reuso[i] += 1;
        } else {
            // Inferência no `buf_mapa` (orientação do modelo).
            let inferiu = match self.sessao_warp.as_mut() {
                Some(sessao) => {
                    match inferir_warp(
                        sessao,
                        &self.entrada_warp,
                        &self.giro_warp,
                        &mut self.buf_mapa,
                    ) {
                        Ok(()) => true,
                        Err(erro) => {
                            if !self.aviso_warp_falhou {
                                self.aviso_warp_falhou = true;
                                eprintln!("Aviso: warp falhou ({erro}); a cair para geometrico.");
                            }
                            false
                        }
                    }
                }
                None => false,
            };
            if !inferiu {
                return false;
            }
            // Rede pessoal (se treinada): redesenha detalhes por cima
            // do recorte movido — o mapa ainda está na orientação do
            // modelo aqui, antes do desespelhar.
            if self.sessao_redesenho.is_some() && self.usar_redesenho {
                deformar(&self.entrada_warp, &self.buf_mapa, &mut self.buf_movido);
                if let Some(sessao) = self.sessao_redesenho.as_mut() {
                    match inferir_redesenho(
                        sessao,
                        &self.buf_movido,
                        &self.entrada_warp,
                        &self.giro_warp,
                        &mut self.buf_residuo,
                    ) {
                        Ok(()) => {
                            self.converter_residuo(espelho);
                            residuo_pronto = true;
                        }
                        Err(erro) => {
                            eprintln!("Aviso: rede pessoal falhou ({erro}); seguindo sem ela.");
                        }
                    }
                }
            }
            if espelho {
                self.buf_mapa.espelhar_x_em_si();
            }
            // Mistura com a resposta anterior para não tremeluzir.
            if let Some(anterior) = self.mapas[i].as_ref() {
                let mudou = self.buf_mapa.diferenca_media_fluxo(anterior);
                let parte = 0.25 + 0.75 * (mudou / 0.004).min(1.0);
                self.buf_mapa.misturar_com(anterior, parte);
            }
            if self.mapas[i].is_none() {
                self.mapas[i] = Some(MapaFluxo::novo());
            }
            std::mem::swap(&mut self.buf_mapa, self.mapas[i].as_mut().unwrap());
            self.ultimo_giro[i] = Some(giro_usado);
            self.ultima_forca[i] = self.forca_atual[i];
        }
        // Mapa reusado + rede pessoal (o Python calculava o resíduo
        // sempre, nos dois caminhos): desespelha-se o mapa guardado
        // para a orientação do modelo.
        if reutilizar && self.sessao_redesenho.is_some() && self.usar_redesenho {
            let mut mapa_modelo = self.mapas[i].as_ref().unwrap().clone();
            if espelho {
                mapa_modelo.espelhar_x_em_si();
            }
            deformar(&self.entrada_warp, &mapa_modelo, &mut self.buf_movido);
            if let Some(sessao) = self.sessao_redesenho.as_mut() {
                match inferir_redesenho(
                    sessao,
                    &self.buf_movido,
                    &self.entrada_warp,
                    &self.giro_warp,
                    &mut self.buf_residuo,
                ) {
                    Ok(()) => {
                        self.converter_residuo(espelho);
                        residuo_pronto = true;
                    }
                    Err(erro) => {
                        eprintln!("Aviso: rede pessoal falhou ({erro}); seguindo sem ela.");
                    }
                }
            }
        }
        let mapa = self.mapas[i].as_ref().unwrap();
        let residuo = if residuo_pronto {
            Some(&self.buf_residuo_hwc[..])
        } else {
            None
        };
        let destaque = if self.destaque_tem[i] {
            Some((
                &self.destaque_camada[i][..],
                self.destaque_origem[i],
                self.destaque_tamanho[i].0,
                self.destaque_tamanho[i].1,
            ))
        } else {
            None
        };
        let centro_iris = (p[iris].x as f64, p[iris].y as f64);
        aplicar_mapa(saida, fonte, &geo, mapa, residuo, destaque, centro_iris);
        true
    }

    /// Converte o resíduo da rede pessoal (CHW, 3×64×96) para HWC
    /// (96×64×3), na orientação da imagem: sem inversão de canais
    /// (o nosso quadro é RGB; o Python invertia para BGR) e com
    /// espelho horizontal quando o olho é o direito (o
    /// `residuo[:, ::-1]` do Python).
    fn converter_residuo(&mut self, espelho: bool) {
        self.buf_residuo_hwc.clear();
        self.buf_residuo_hwc.resize(3 * ALT * LARG, 0.0);
        for y in 0..ALT {
            for x in 0..LARG {
                let xs = if espelho { LARG - 1 - x } else { x };
                for c in 0..3 {
                    self.buf_residuo_hwc[(y * LARG + x) * 3 + c] =
                        self.buf_residuo[(c * ALT + y) * LARG + xs];
                }
            }
        }
    }

    /// Modo geométrico: move a íris como um disco rígido
    /// (`_girar_geometrico` do Python, 1980–2033). A rede pessoal NÃO
    /// se aplica aqui (ela foi treinada sobre o warp). Devolve `true`
    /// quando aplicou a correção — e também quando o deslocamento é
    /// < 0,5 px: o olho já está no alvo, "nada para mover" é uma
    /// correção aplicada, não falhada (B10, consolidação Fase 3; sem
    /// isto o aviso "rosto pequeno" disparava em 48,2% do v05 em
    /// modo geométrico apesar de o olho já estar no alvo).
    fn girar_geometrico(
        &mut self,
        saida: &mut Quadro,
        quadro: &Quadro,
        p: &[Ponto],
        i: usize,
        giro_caixa: f64,
    ) -> bool {
        let (a, b, iris, _, _) = OLHOS[i];
        let geo = match caixa_olho_geometria(quadro, p[a], p[b], giro_caixa) {
            Some(g) => g,
            None => return false,
        };
        let (alvo, raio, comp) = alvo_iris(p, i, self.centro_iris_cal, self.cfg.camera_acima);
        let centro_iris = (p[iris].x as f64, p[iris].y as f64);
        let ao_longo = (
            (p[b].x - p[a].x) as f64 / comp,
            (p[b].y - p[a].y) as f64 / comp,
        );
        // O deslocamento é escalado pela força e travado em 35% da
        // largura; abaixo de 0,5 px não há nada para mover — e o olho
        // já está no alvo, por isso conta como corrigido (B10: o
        // chamador marca `corrigiu_neste_quadro` e o aviso de rosto
        // pequeno não dispara). Sem geometria (`None` acima) continua
        // a ser falha (`false`).
        let desloc_x = (alvo.0 - centro_iris.0) * self.forca_atual[i];
        let desloc_y = (alvo.1 - centro_iris.1) * self.forca_atual[i];
        if (desloc_x * desloc_x + desloc_y * desloc_y).sqrt() < 0.5 {
            return true;
        }
        aplicar_geometrico(
            saida,
            quadro,
            &geo,
            alvo,
            centro_iris,
            ao_longo,
            raio,
            comp,
            self.forca_atual[i],
        );
        true
    }

    /// Desenha o overlay AR num olho, com o contexto preenchido a
    /// partir do Corretor (o `_desenhar_overlay` do Python, 1716–1979
    /// — o desenho em si vive no `overlay.rs`).
    fn desenhar_overlay_olho(
        &mut self,
        saida: &mut Quadro,
        quadro: &Quadro,
        p: &[Ponto],
        i: usize,
        forca: f64,
        alfa: f64,
        giro_caixa: f64,
    ) {
        let iris_idx = OLHOS[i].2;
        let ctx = ContextoOverlay {
            rolagem: self.rolagem,
            giro_caixa,
            pupila_escala: self.pupila[i].escala,
            centro_iris_cal: self.centro_iris_cal,
            aviso_luz_baixa: self.aviso_luz_baixa,
            desloc_centrado: deslocamento_centrado(
                self.rolagem,
                p[iris_idx].y as f64,
                quadro.altura,
                &self.cfg,
            ),
        };
        overlay::desenhar_overlay(saida, quadro, p, i, forca, alfa, &self.cfg, &ctx);
    }

    /// Desenha o transplante de íris num olho (Path A, D-01–D-14), com
    /// o contexto preenchido a partir do Corretor — espelho de
    /// `desenhar_overlay_olho`. O desenho em si vive em
    /// `transplante.rs`; aqui é só o adaptador + contadores
    /// (`vezes_transplante` / `vezes_transplante_gate`, para a Fase 3
    /// medir). Devolve `true` quando aplicou (para
    /// `corrigiu_neste_quadro` e para o aviso B10 não disparar em
    /// falso, como o geométrico já faz); com o gate fechado passa o
    /// original — NÃO chama o overlay (D-08: o transplante não é o
    /// plano B do warp, e o comportamento fica previsível e medível).
    #[allow(clippy::too_many_arguments)]
    fn desenhar_transplante_olho(
        &mut self,
        saida: &mut Quadro,
        quadro: &Quadro,
        p: &[Ponto],
        i: usize,
        forca: f64,
        alfa: f64,
        giro_caixa: f64,
        olhar_mag: f64,
        dt: f64,
        coberto: bool,
        nativo: Option<(&Quadro, &[Ponto])>,
    ) -> bool {
        let iris_idx = OLHOS[i].2;
        let ctx = ContextoOverlay {
            rolagem: self.rolagem,
            giro_caixa,
            pupila_escala: self.pupila[i].escala,
            centro_iris_cal: self.centro_iris_cal,
            aviso_luz_baixa: self.aviso_luz_baixa,
            desloc_centrado: deslocamento_centrado(
                self.rolagem,
                p[iris_idx].y as f64,
                quadro.altura,
                &self.cfg,
            ),
        };
        match desenhar_transplante(
            saida,
            quadro,
            p,
            i,
            forca,
            alfa,
            &self.cfg,
            &ctx,
            nativo,
            &mut self.transplante_estado[i],
            self.olho_aberto[i],
            coberto,
            olhar_mag,
            dt,
        ) {
            ResultadoTransplante::Aplicado => {
                self.vezes_transplante += 1;
                true
            }
            ResultadoTransplante::Gate(m) => {
                self.vezes_transplante_gate += 1;
                self.vezes_transplante_gate_motivos[m.indice()] += 1;
                false
            }
            ResultadoTransplante::NaoAplicavel => false,
        }
    }

    /// Recolhe uma amostra da calibração (o `_calibrar` do Python,
    /// 1113–1142). Devolve `true` enquanto está a calibrar (o
    /// chamador devolve o quadro como está); `false` quando terminou
    /// (com sucesso ou sem amostras suficientes).
    fn calibrar(&mut self, leitura: [f64; 2], olhos_abertos: bool, p: &[Ponto]) -> bool {
        let inicio = match self.inicio_calib {
            Some(t) => t,
            None => return false,
        };
        let passou = inicio.elapsed().as_secs_f64();
        // Espera a pessoa olhar para a câmera (0,7 s) e só amostra
        // com os olhos abertos (métrica DELE).
        if passou > CALIBRACAO_ESPERA_S && olhos_abertos {
            if let Some(amostras) = &mut self.amostras {
                amostras.push(leitura);
            }
        }
        if passou < CALIBRACAO_DURACAO_S {
            return true;
        }
        let amostras = self.amostras.take();
        self.inicio_calib = None;
        match amostras {
            Some(amostras) if amostras.len() >= CALIBRACAO_MIN_AMOSTRAS => {
                let med = mediana_leituras(&amostras);
                self.cfg.calibrado = Some(med);
                self.calibracao_pendente = Some(med);
                // Centro da íris quando olha para a lente (para o modo
                // geométrico e o overlay): deslocamento da íris em
                // relação ao meio do olho, em (ao_longo, para_baixo).
                // Com dois olhos, a mediana é a média dos dois.
                let mut desloc: Vec<[f64; 2]> = Vec::new();
                for i in 0..2 {
                    let (a, b, iris, _, _) = OLHOS[i];
                    let comp = (((p[b].x - p[a].x) as f64).powi(2)
                        + ((p[b].y - p[a].y) as f64).powi(2))
                    .sqrt()
                    .max(1e-3);
                    let ao_longo = (
                        (p[b].x - p[a].x) as f64 / comp,
                        (p[b].y - p[a].y) as f64 / comp,
                    );
                    let para_baixo = (-ao_longo.1, ao_longo.0);
                    let meio = (
                        (p[a].x as f64 + p[b].x as f64) / 2.0,
                        (p[a].y as f64 + p[b].y as f64) / 2.0,
                    );
                    let d = (
                        p[iris].x as f64 - meio.0,
                        p[iris].y as f64 - meio.1,
                    );
                    desloc.push([
                        (d.0 * ao_longo.0 + d.1 * ao_longo.1) / comp,
                        (d.0 * para_baixo.0 + d.1 * para_baixo.1) / comp,
                    ]);
                }
                self.centro_iris_cal = Some(mediana_leituras(&desloc));
                println!("Calibrado e salvo.");
                false
            }
            _ => {
                println!("Calibracao falhou (poucas leituras). Tente de novo.");
                false
            }
        }
    }

    /// Guarda de oclusão (heurística NOSSA, não existe no dele — o
    /// `_olho_coberto` do Python, 1144–1183): quando a mão cobre o
    /// olho, a maior parte da caixa fica da cor da pele da bochecha
    /// (a íris some). Exige vários quadros seguidos para não desligar
    /// por engano.
    fn olho_coberto(&mut self, quadro: &Quadro, p: &[Ponto], i: usize, giro_caixa: f64) -> bool {
        if !self.cfg.oclusao {
            return false;
        }
        let (a, b, _, _, _) = OLHOS[i];
        let geo = match caixa_olho_geometria(quadro, p[a], p[b], giro_caixa) {
            Some(g) => g,
            None => return self.ocluido[i],
        };
        let pele = match cor_pele(p, quadro) {
            Some(c) => c,
            None => return self.ocluido[i],
        };
        let mut perto = 0u64;
        let mut total = 0u64;
        for gy in geo.y0.max(0)..(geo.y1 as u32).min(quadro.altura) as i32 {
            for gx in geo.x0.max(0)..(geo.x1 as u32).min(quadro.largura) as i32 {
                let k = quadro.indice(gx as u32, gy as u32);
                let ok = (0..3).all(|c| (quadro.rgb[k + c] as f32 - pele[c]).abs() < 45.0);
                if ok {
                    perto += 1;
                }
                total += 1;
            }
        }
        let fracao = if total == 0 {
            0.0
        } else {
            perto as f64 / total as f64
        };
        // E4 — segundo sinal: a íris tem que estar inválida/muito
        // pequena também. Sozinha, a cor de pele desliga com armação
        // grossa de óculos ou sombra forte (falso positivo).
        let mut coberto_agora = fracao > self.cfg.oclusao_limiar;
        if coberto_agora && self.cfg.oclusao_dois_sinais {
            let larg = ((p[b].x - p[a].x) as f64).hypot((p[b].y - p[a].y) as f64);
            let razao = diametro_iris(p, i) / larg.max(1e-6);
            let iris_invalida = !razao.is_finite() || razao < self.cfg.oclusao_iris_min;
            coberto_agora = iris_invalida;
        }
        if coberto_agora {
            self.oclusao_cont[i] += 1;
        } else {
            self.oclusao_cont[i] = 0;
        }
        let coberto = self.oclusao_cont[i] >= self.cfg.oclusao_quadros;
        if coberto && !self.ocluido[i] {
            let agora = Instant::now();
            let deve_avisar = match self.aviso_oclusao {
                Some(t) => agora.duration_since(t).as_secs_f64() > 5.0,
                None => true,
            };
            if deve_avisar {
                self.aviso_oclusao = Some(agora);
                eprintln!("olho {i} coberto (fracao de pele {fracao:.2}); correcao desligada");
            }
        }
        self.ocluido[i] = coberto;
        coberto
    }
}
