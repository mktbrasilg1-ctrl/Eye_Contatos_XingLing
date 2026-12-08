//! Transplante de íris (Path A) — o motor de REDESENHO dos olhos.
//!
//! Desenho: `RELATORIO_REDESENHO_FASE1.md` (decisões D-01–D-14).
//! Código NOSSO, sem modelo novo, sem licença, sem treino, sem GPU:
//! amostra-se a textura REAL da íris do próprio quadro e re-renderiza-se
//! centrada a olhar para a câmera; a área vacada preenche-se com esclera
//! amostrada + difusão leve nossa (tipo Telea, sem modelo neural).
//!
//! NÃO é o `inferir_redesenho` / `meu_modelo.onnx` de `correcao.rs`
//! (a rede pessoal residual por cima do warp, inerte por falta do
//! ficheiro) — esse resíduo fica intocado (D-12) e o nome "redesenho"
//! não é reutilizado aqui.
//!
//! Por olho e por quadro (a ordem é a do desenho, §3):
//! (a) centro + raio da íris a partir dos 5 landmarks (468–477);
//! (b) amostragem da textura real da íris (fonte nativa, D-01 — ou do
//!     quadro de trabalho, por `transplante_fonte`);
//! (c) re-renderização centrada no alvo (`alvo_iris`, sem o
//!     `FATOR_OLHAR 1,5` do overlay — D-14);
//! (d) preenchimento da área vacada com esclera amostrada + difusão;
//! (e) recorte pela máscara da pálpebra de 9 pontos;
//! (f) feather smoothstep na largura do halo (`halo(s)`, §2.2);
//! (g) gating conservador por olho G1–G7 (passa o original, nunca
//!     congela olho aberto antigo);
//! (h) One Euro só sobre centro + raio; o resto (rampa 150 ms, fade
//!     0,5 s, pupila, lentes, temporizador) é o que o `Corretor` já tem.
//!
//! O `desenhar_transplante` tem a assinatura gémea de
//! `overlay::desenhar_overlay`; o estado entre quadros (One Euro +
//! centro prévio) vive em `EstadoTransplante`, guardado no `Corretor`
//! (um por olho). Os buffers são alocados por chamada, como o overlay
//! faz — a reutilização B4 é optimização medida da Fase 3, se o timer
//! mostrar que a alocação pesa (o crop é 96×64 no trabalho; o nativo
//! é só lido, nunca copiado para lado nenhum — a amostragem lê directo
//! do quadro nativo, D-01 opção C).

use crate::config::Config;
use crate::contato::{diametro_iris, EXPANDIR_OFFSET, OLHOS};
use crate::correcao::{suavizar_subida, OneEuro};
use crate::overlay::{
    amostrar_bilinear, blur_gaussiano, caixa_olho, ler_recorte_f32, limitar_vetor,
    mascara_olho, mediana, rasterizar_polelinha_espessa, rgb_lente, ContextoOverlay,
    DESLOC_TETO, PALPEBRAS,
};
use crate::tipos::{Ponto, Quadro};

// ---------------------------------------------------------------------------
// Constantes do desenho (ponto de partida POR MEDIR na Fase 3 — ver §8)
// ---------------------------------------------------------------------------

/// G7 — íris com raio abaixo disto (px, no quadro de trabalho) passa o
/// original: poucos píxeis para amostrar com qualidade.
///
/// Padrão 4,0 — calibrado na Fase 3 (era 6,0 no desenho): a 4,0 o v04
/// passa de 0% para 77,3% de correcção e o G7 desaparece (0 gates);
/// a 5,0 ainda ficam 19 gates G7; abaixo de 4,0 (3,0/2,0) o ganho é
/// só no v05 (18,2%/83,4%), onde a íris tem 2,7 px e o transplante é
/// um disco de ~3 px invisível à vista — ver RELATORIO_FASE3_MEDICAO.md.
pub const IRIS_RAIO_MIN_PX: f64 = 4.0;

/// G2 — diâmetro da íris plausível face à largura do olho (fracção).
pub const IRIS_DIAM_MIN_FRACAO: f64 = 0.25;
pub const IRIS_DIAM_MAX_FRACAO: f64 = 0.55;

/// G2 — desacordo máximo entre os dois diâmetros da íris (fracção da média).
/// Calibrado na Fase 3: padrão 0,40 (era 0,25 no desenho) — v06 73,3%→89,7%; a 0,60 o v06 só ganha +1,0 pp e o v07 salta para 56,8%, mas em perfil a íris é elipse e o disco circular flutua sobre os óculos (lado-a-lado Fase 3).
pub const IRIS_DIAM_DESACORDO_MAX: f64 = 0.40;

/// G2 — distância máxima do centro da íris ao centro do olho (fracção
/// da largura do olho): acima disto os landmarks estão errados.
pub const IRIS_DIST_CENTRO_MAX_FRACAO: f64 = 0.6;

/// G4 — cone de trabalho do olhar, em graus (fora dele desliga-se).
pub const CONE_GAZE_GRAUS: f64 = 30.0;

/// G3 — salto máximo do centro da íris entre quadros (fracção da largura
/// do olho) que o One Euro ainda explica; acima disto é gate.
pub const SALTO_CENTRO_MAX_FRACAO: f64 = 0.25;

/// G5 — fracção máxima do disco da íris coberta de reflexo (glint) para
/// ainda se amostrar; acima disto não se amostra através do reflexo.
pub const GLINT_FRACAO_MAX: f64 = 0.5;

/// Brilho de um píxel de glint: os 3 canais acima disto é reflexo
/// especular (quase branco), não textura da íris.
pub const GLINT_BRANCO_MIN: f32 = 235.0;

/// One Euro sobre centro + raio (D-06): valores canónicos do filtro,
/// ponto de partida por medir — NÃO mapeados.
pub const ONE_EURO_MIN_CUTOFF: f64 = 1.0;
pub const ONE_EURO_BETA: f64 = 0.007;

/// Passos da difusão leve da esclera (família Telea, sem modelo).
pub const DIFUSAO_PASSOS: usize = 3;

// ---------------------------------------------------------------------------
// Geometria da íris — lacuna L1: a íris ganha identidade própria
// ---------------------------------------------------------------------------

/// A íris de um olho: centro + raio + os 5 pontos MediaPipe.
#[derive(Clone, Copy, Debug)]
pub struct Iris {
    /// Centro MediaPipe da íris (468 / 473), em pixels do quadro dado.
    pub centro: (f64, f64),
    /// Raio de desenho: diâmetro médio dos dois pares × 12,0/11,7 / 2
    /// (o mesmo `alvo_iris` que os três modos já partilham — §3(a)).
    pub raio: f64,
    /// Os 5 pontos: [centro, +1, +2, +3, +4] (468–472 / 473–477).
    pub pontos: [Ponto; 5],
    /// Os dois diâmetros (d1 = |+1 − +3|, d2 = |+2 − +4|).
    pub diametros: (f64, f64),
}

/// Os 5 pontos da íris de um olho (`None` sem landmarks suficientes).
/// Importar daqui — não criar uma terceira cópia de `diametro_iris` (L6).
pub fn iris_pontos(p: &[Ponto], olho: usize) -> Option<[Ponto; 5]> {
    if p.len() < 478 || olho > 1 {
        return None;
    }
    let base = OLHOS[olho].2;
    Some([
        p[base],
        p[base + 1],
        p[base + 2],
        p[base + 3],
        p[base + 4],
    ])
}

/// Centro + raio da íris a partir dos 5 landmarks (`None` sem geometria).
/// O raio usa o diâmetro médio dos dois pares (mais estável que um só
/// par) com o factor 12,0/11,7 do geométrico — a mesma definição de
/// `alvo_iris` (`correcao.rs` / `overlay.rs`), sem uma terceira.
/// A direcção de cada ponto do contorno NÃO é atribuída aqui (D3 L1):
/// a íris é tratada como disco circular; a forma elíptica visível vem
/// da máscara da pálpebra, não dos pontos do contorno (§3(a) ponto 4).
pub fn iris_geometria(p: &[Ponto], olho: usize) -> Option<Iris> {
    let pontos = iris_pontos(p, olho)?;
    let d = |a: Ponto, b: Ponto| {
        ((a.x as f64 - b.x as f64).powi(2) + (a.y as f64 - b.y as f64).powi(2)).sqrt()
    };
    let d1 = d(pontos[1], pontos[3]);
    let d2 = d(pontos[2], pontos[4]);
    let diametro = (d1 + d2) / 2.0;
    // `diametro_iris` (contato.rs) calcula o mesmo diâmetro médio —
    // a igualdade é a invariante que os testes verificam (L6).
    debug_assert!((diametro - diametro_iris(p, olho)).abs() < 1e-6);
    Some(Iris {
        centro: (pontos[0].x as f64, pontos[0].y as f64),
        raio: diametro * 12.0 / 11.7 / 2.0,
        pontos,
        diametros: (d1, d2),
    })
}

/// Centro do olho — média dos 4 pontos da pálpebra SEM cantos (D-10,
/// hipótese de trabalho: CHECKLIST R41-O7; a confirmar em vídeo real
/// contra o centro de 6 pontos). Os 4 pontos são os dois do meio da
/// pálpebra de cima e os dois do meio da de baixo (`PALPEBRAS[olho]`).
/// Referência do vector do olhar (§3(a) ponto 6); a v1 usa-o na
/// validação G2 (a íris tem de estar perto do centro do olho).
pub fn centro_olho_4_pontos(p: &[Ponto], olho: usize) -> Option<(f64, f64)> {
    if p.len() < 478 || olho > 1 {
        return None;
    }
    let idx = [
        PALPEBRAS[olho][0][3],
        PALPEBRAS[olho][0][4],
        PALPEBRAS[olho][1][3],
        PALPEBRAS[olho][1][4],
    ];
    let mut sx = 0.0;
    let mut sy = 0.0;
    for &i in idx.iter() {
        sx += p[i].x as f64;
        sy += p[i].y as f64;
    }
    Some((sx / 4.0, sy / 4.0))
}

// ---------------------------------------------------------------------------
// Halo / sensibilidade (§2.2) e feather (§3(f))
// ---------------------------------------------------------------------------

/// Clamp da sensibilidade, igual ao setter mapeado: −1→3, <2→2, >6→6.
pub fn clamp_sensibilidade(s: i32) -> i32 {
    if s == -1 {
        3
    } else {
        s.clamp(2, 6)
    }
}

/// Largura do halo: `halo(s) = w × (0,25 + 0,25 × (s−2))`, s 2–6.
/// s=2 → 0,25w; s=3 (padrão) → 0,50w; s=6 → 1,25w (item 1723).
pub fn halo_px(largura_olho: f64, sensibilidade: i32) -> f64 {
    let s = clamp_sensibilidade(sensibilidade) as f64;
    largura_olho * (0.25 + 0.25 * (s - 2.0))
}

/// Feather smoothstep (D-02): dentro do patch alfa = 1; na faixa do
/// halo (largura `halo`) cai de 1 a 0 em curva em S; fora, alfa = 0.
/// `dist_fora` = distância em px para fora da abertura da pálpebra
/// (0 dentro). O Poisson fica adiado (gatilho no §3(f)).
pub fn feather_alpha(dist_fora: f64, halo: f64) -> f64 {
    if halo <= 0.0 {
        return if dist_fora <= 0.0 { 1.0 } else { 0.0 };
    }
    1.0 - suavizar_subida(dist_fora / halo, 0.0, 1.0)
}

/// Distância (px) de cada píxel à região binária — 0 dentro, distância
/// euclidiana aproximada (chamfer 1 / √2, duas passagens) fora.
/// É o que mede a "faixa do halo" a partir da borda da pálpebra.
pub fn distancia_borda(dentro: &[bool], largura: usize, altura: usize) -> Vec<f32> {
    let n = largura * altura;
    let mut dist = vec![f32::INFINITY; n];
    for i in 0..n {
        if dentro[i] {
            dist[i] = 0.0;
        }
    }
    if largura == 0 || altura == 0 {
        return dist;
    }
    let diag = std::f32::consts::SQRT_2;
    // Passagem para a frente (cima-esquerda → baixo-direita).
    for y in 0..altura {
        for x in 0..largura {
            let i = y * largura + x;
            let mut melhor = dist[i];
            if x > 0 {
                melhor = melhor.min(dist[i - 1] + 1.0);
            }
            if y > 0 {
                melhor = melhor.min(dist[i - largura] + 1.0);
                if x > 0 {
                    melhor = melhor.min(dist[i - largura - 1] + diag);
                }
                if x + 1 < largura {
                    melhor = melhor.min(dist[i - largura + 1] + diag);
                }
            }
            dist[i] = melhor;
        }
    }
    // Passagem para trás (baixo-direita → cima-esquerda).
    for y in (0..altura).rev() {
        for x in (0..largura).rev() {
            let i = y * largura + x;
            let mut melhor = dist[i];
            if x + 1 < largura {
                melhor = melhor.min(dist[i + 1] + 1.0);
            }
            if y + 1 < altura {
                melhor = melhor.min(dist[i + largura] + 1.0);
                if x + 1 < largura {
                    melhor = melhor.min(dist[i + largura + 1] + diag);
                }
                if x > 0 {
                    melhor = melhor.min(dist[i + largura - 1] + diag);
                }
            }
            dist[i] = melhor;
        }
    }
    dist
}

// ---------------------------------------------------------------------------
// Gating conservador por olho — G1–G7 (§3(g))
// ---------------------------------------------------------------------------

/// Motivo pelo qual o olho passa o original (nunca se congela um olho
/// aberto antigo; nunca se inventa íris).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotivoGate {
    /// G1 — olho fechado / pestanejo (métrica DELE 90°/85°).
    OlhoFechado,
    /// G2 — íris inválida (diâmetro fora da faixa, diâmetros em
    /// desacordo, centro fora da pálpebra / longe do centro do olho).
    IrisInvalida,
    /// G3 — o centro saltou mais do que o One Euro explica.
    SaltoCentro,
    /// G4 — fora do cone ~20°–30° (olhar ou cabeça).
    Perfil,
    /// G5 — olho coberto (mão/cabelo/óculos) ou reflexo a tapar a íris.
    Oclusao,
    /// G5 (reflexo) — glint a cobrir mais de metade do disco.
    Reflexo,
    /// G7 — íris com poucos píxeis para amostrar.
    IrisPequena,
}

impl MotivoGate {
    /// Índice estável 0..7 para contadores (ordem da enumeração).
    pub fn indice(self) -> usize {
        match self {
            MotivoGate::OlhoFechado => 0,
            MotivoGate::IrisInvalida => 1,
            MotivoGate::SaltoCentro => 2,
            MotivoGate::Perfil => 3,
            MotivoGate::Oclusao => 4,
            MotivoGate::Reflexo => 5,
            MotivoGate::IrisPequena => 6,
        }
    }
}

/// Resultado do transplante num olho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultadoTransplante {
    /// A íris foi transplantada neste olho.
    Aplicado,
    /// O gate fechou: o olho passa o original (conta `vezes_transplante_gate`).
    Gate(MotivoGate),
    /// Não aplicável por estrutura (sem geometria, força/fade a zero):
    /// não é gate, não conta.
    NaoAplicavel,
}

/// Condições do gate, já medidas. A primeira avaliação corre com
/// `mascara_centro = 1.0` e `glint_fracao = 0.0` (assume-se que passam)
/// e a segunda, depois de calculadas máscara e fonte, com os valores
/// reais — a ordem dos testes garante que a segunda só pode fechar por
/// G2 (máscara) ou G5-reflexo.
#[derive(Clone, Copy, Debug)]
pub struct CondicoesGate {
    pub olho_aberto: bool,
    pub coberto: bool,
    pub olhar_mag_graus: f64,
    pub raio_px: f64,
    pub diam_fracao: f64,
    pub diam_desacordo: f64,
    pub dist_centro_fracao: f64,
    pub mascara_centro: f32,
    pub glint_fracao: f64,
}

/// Os dois limiares do gate que a Fase 3 calibra por medição (G7 e
/// G2). Vivem na `Config` (`transplante_raio_min_px` /
/// `transplante_diam_desacordo_max`); os padrões são as constantes do
/// desenho. `de_config` é o único sítio que lê a config para o gate.
#[derive(Clone, Copy, Debug)]
pub struct LimiaresGate {
    pub raio_min_px: f64,
    pub diam_desacordo_max: f64,
}

impl Default for LimiaresGate {
    fn default() -> Self {
        LimiaresGate {
            raio_min_px: IRIS_RAIO_MIN_PX,
            diam_desacordo_max: IRIS_DIAM_DESACORDO_MAX,
        }
    }
}

impl LimiaresGate {
    pub fn de_config(cfg: &Config) -> Self {
        LimiaresGate {
            raio_min_px: cfg.transplante_raio_min_px,
            diam_desacordo_max: cfg.transplante_diam_desacordo_max,
        }
    }
}

/// Avalia o gate por olho, por quadro; basta um falhar para esse olho
/// passar o original. Ordem: G1, G5 (oclusão), G4, G7, G2, G5 (reflexo).
/// Os dois limiares calibráveis vêm de `lim` (config, Fase 3); os
/// restantes são as constantes do desenho, por calibrar noutra fase.
pub fn avaliar_gate(c: &CondicoesGate, lim: &LimiaresGate) -> Option<MotivoGate> {
    if !c.olho_aberto {
        return Some(MotivoGate::OlhoFechado);
    }
    if c.coberto {
        return Some(MotivoGate::Oclusao);
    }
    if !c.olhar_mag_graus.is_finite() || c.olhar_mag_graus > CONE_GAZE_GRAUS {
        return Some(MotivoGate::Perfil);
    }
    if !c.raio_px.is_finite() || c.raio_px < lim.raio_min_px {
        return Some(MotivoGate::IrisPequena);
    }
    if !c.diam_fracao.is_finite()
        || c.diam_fracao < IRIS_DIAM_MIN_FRACAO
        || c.diam_fracao > IRIS_DIAM_MAX_FRACAO
        || !c.diam_desacordo.is_finite()
        || c.diam_desacordo > lim.diam_desacordo_max
        || !c.dist_centro_fracao.is_finite()
        || c.dist_centro_fracao > IRIS_DIST_CENTRO_MAX_FRACAO
        || c.mascara_centro < 0.3
    {
        return Some(MotivoGate::IrisInvalida);
    }
    if !c.glint_fracao.is_finite() || c.glint_fracao > GLINT_FRACAO_MAX {
        return Some(MotivoGate::Reflexo);
    }
    None
}

// ---------------------------------------------------------------------------
// Estado entre quadros (One Euro só sobre centro + raio — D-06)
// ---------------------------------------------------------------------------

/// Estado do transplante de um olho, guardado no `Corretor`.
#[derive(Clone, Copy, Debug)]
pub struct EstadoTransplante {
    pub filtro_cx: OneEuro,
    pub filtro_cy: OneEuro,
    pub filtro_r: OneEuro,
    /// Último centro filtrado (para o gate G3).
    pub centro_previo: Option<(f64, f64)>,
}

impl Default for EstadoTransplante {
    fn default() -> Self {
        EstadoTransplante {
            filtro_cx: OneEuro::novo(ONE_EURO_MIN_CUTOFF, ONE_EURO_BETA),
            filtro_cy: OneEuro::novo(ONE_EURO_MIN_CUTOFF, ONE_EURO_BETA),
            filtro_r: OneEuro::novo(ONE_EURO_MIN_CUTOFF, ONE_EURO_BETA),
            centro_previo: None,
        }
    }
}

impl EstadoTransplante {
    /// Repõe os filtros no valor cru (o gate G3 usa-o quando o centro
    /// salta: o filtro recomeça no valor novo em vez de ficar preso).
    fn repor(&mut self, centro: (f64, f64), raio: f64) {
        *self = EstadoTransplante::default();
        self.filtro_cx.filtrar(centro.0, 1.0 / 30.0);
        self.filtro_cy.filtrar(centro.1, 1.0 / 30.0);
        self.filtro_r.filtrar(raio, 1.0 / 30.0);
        self.centro_previo = Some(centro);
    }
}

// ---------------------------------------------------------------------------
// Fonte da textura (D-01, opção C)
// ---------------------------------------------------------------------------

/// O crop do olho na fonte de amostragem + a íris lá dentro.
struct FonteIris {
    /// Crop f32 RGB da fonte (nativo ou trabalho).
    recorte: Vec<f32>,
    larg: usize,
    alt: usize,
    /// Centro da íris no crop, em px da fonte.
    centro: (f64, f64),
    /// Raio da íris no crop, em px da fonte (x e y separados: o
    /// trabalho pode ter escala não uniforme face ao nativo, ex. v07).
    raio_x: f64,
    raio_y: f64,
}

/// Um píxel quase branco é glint (reflexo especular), não textura.
fn e_glint(px: [f32; 3]) -> bool {
    px[0] >= GLINT_BRANCO_MIN && px[1] >= GLINT_BRANCO_MIN && px[2] >= GLINT_BRANCO_MIN
}

/// Mediana por canal dos píxeis do anel da íris na fonte, excluindo o
/// glint. Devolve também (píxeis do disco, píxeis de glint) para o
/// gate G5. A cor robusta τ_iris (§3(b) ponto 3): a mediana atenua os
/// brilhos especulares; serve à correspondência de cor e de fallback
/// se a textura falhar (disco de cor lisa).
fn cor_anel_fonte(fonte: &FonteIris) -> Option<([f32; 3], usize, usize)> {
    let (mut rs, mut gs, mut bs) = (Vec::new(), Vec::new(), Vec::new());
    let mut n_disco = 0usize;
    let mut n_glint = 0usize;
    let x0 = (fonte.centro.0 - fonte.raio_x).floor().max(0.0) as usize;
    let x1 = (fonte.centro.0 + fonte.raio_x).ceil() as usize;
    let y0 = (fonte.centro.1 - fonte.raio_y).floor().max(0.0) as usize;
    let y1 = (fonte.centro.1 + fonte.raio_y).ceil() as usize;
    for y in y0..=y1.min(fonte.alt.saturating_sub(1)) {
        for x in x0..=x1.min(fonte.larg.saturating_sub(1)) {
            let u = (x as f64 + 0.5 - fonte.centro.0) / fonte.raio_x.max(1e-6);
            let v = (y as f64 + 0.5 - fonte.centro.1) / fonte.raio_y.max(1e-6);
            let d = (u * u + v * v).sqrt();
            if d > 1.0 {
                continue;
            }
            n_disco += 1;
            let k = (y * fonte.larg + x) * 3;
            let px = [fonte.recorte[k], fonte.recorte[k + 1], fonte.recorte[k + 2]];
            if e_glint(px) {
                n_glint += 1;
                continue;
            }
            if (0.45..=1.0).contains(&d) {
                rs.push(px[0]);
                gs.push(px[1]);
                bs.push(px[2]);
            }
        }
    }
    if rs.len() >= 5 {
        Some((
            [mediana(&mut rs), mediana(&mut gs), mediana(&mut bs)],
            n_disco,
            n_glint,
        ))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// O transplante em si
// ---------------------------------------------------------------------------

/// Desenha o transplante de íris num olho, no quadro de saída (assinatura
/// gémea de `overlay::desenhar_overlay`). `saida` já é uma cópia do
/// quadro; `olho`: 0 = esquerdo, 1 = direito; `forca`: 0–1 (força do
/// contato neste quadro, com a rampa de 150 ms do `Corretor`); `alfa`:
/// o fade actual (0–1 — o chamador passa `clip(fade, 0, 1)`); `ctx`:
/// o estado entre quadros (rolagem, pupila, calibração, aviso de luz);
/// `fonte_nativa`: o quadro nativo + landmarks nativos, por referência
/// (zero-copy, D-01 opção C) — `None` = amostrar do quadro de trabalho;
/// `estado`: o One Euro deste olho; `olho_aberto`/`coberto`: a métrica
/// DELE e a guarda de oclusão do `Corretor`; `olhar_mag_graus`: o módulo
/// do olhar filtrado, em graus (gate G4); `dt`: segundos desde o quadro
/// anterior (One Euro, com teto de 0,1 s do chamador).
///
/// Camadas, na ordem dele (A12): esclera (amostrada + difusão), íris
/// (textura real re-renderizada), sombra, delineador, máscara
/// (a composição final, com feather smoothstep do halo), pupila, glint
/// (sintético, D-04), lente (tint sobre o disco transplantado, D-07).
/// O `ctx.desloc_centrado` NÃO é somado ao deslocamento (D-14: o
/// deslocamento é `(alvo − centro) × força`, sem `FATOR_OLHAR 1,5` nem
/// compensação dele — a do geométrico).
#[allow(clippy::too_many_arguments)]
pub fn desenhar_transplante(
    saida: &mut Quadro,
    quadro: &Quadro,
    p: &[Ponto],
    olho: usize,
    forca: f64,
    alfa: f64,
    cfg: &Config,
    ctx: &ContextoOverlay,
    fonte_nativa: Option<(&Quadro, &[Ponto])>,
    estado: &mut EstadoTransplante,
    olho_aberto: bool,
    coberto: bool,
    olhar_mag_graus: f64,
    dt: f64,
) -> ResultadoTransplante {
    if olho > 1 || p.len() < 478 {
        return ResultadoTransplante::NaoAplicavel;
    }
    if saida.largura != quadro.largura || saida.altura != quadro.altura {
        return ResultadoTransplante::NaoAplicavel;
    }
    let forca = forca.clamp(0.0, 1.0);
    // Sem piso próprio de força nem de `alfa`: o dispatch já só
    // chega aqui com `forca >= FORCA_MINIMA` (0,005), e o `alfa` é
    // um fator de mistura na composição (como no overlay), não um
    // gate. Um piso de 0,05 aqui deixava o modo mudo nos vídeos em
    // que o olhar anda perto do centro (v03/v07: 0% aplicado sem
    // nenhum gate contado) — corrigido na Fase 2 após a bateria.
    let (a, b, _, cima_idx, baixo_idx) = OLHOS[olho];

    // --- (a) centro + raio da íris (trabalho) ---
    let iris = match iris_geometria(p, olho) {
        Some(i) => i,
        None => return ResultadoTransplante::NaoAplicavel,
    };
    let comp = ((p[b].x as f64 - p[a].x as f64).powi(2)
        + (p[b].y as f64 - p[a].y as f64).powi(2))
    .sqrt()
    .max(1e-6);
    let centro_olho = centro_olho_4_pontos(p, olho).unwrap_or((
        (p[a].x as f64 + p[b].x as f64) / 2.0,
        (p[a].y as f64 + p[b].y as f64) / 2.0,
    ));
    let dist_centro = ((iris.centro.0 - centro_olho.0).powi(2)
        + (iris.centro.1 - centro_olho.1).powi(2))
    .sqrt();
    let diam_medio = (iris.diametros.0 + iris.diametros.1) / 2.0;
    let diam_desacordo = if diam_medio > 1e-6 {
        (iris.diametros.0 - iris.diametros.1).abs() / diam_medio
    } else {
        f64::INFINITY
    };

    // --- (g) gate, 1ª passagem (só o barato; máscara e glint assumem-se bons) ---
    let cond_cheap = CondicoesGate {
        olho_aberto,
        coberto,
        olhar_mag_graus,
        raio_px: iris.raio,
        diam_fracao: diam_medio / comp,
        diam_desacordo,
        dist_centro_fracao: dist_centro / comp,
        mascara_centro: 1.0,
        glint_fracao: 0.0,
    };
    if let Some(m) = avaliar_gate(&cond_cheap, &LimiaresGate::de_config(cfg)) {
        return ResultadoTransplante::Gate(m);
    }

    // --- (h) One Euro só sobre centro + raio; G3 detecta o salto ---
    let (fcx, fcy, fr) = if cfg.transplante_one_euro {
        if let Some(prev) = estado.centro_previo {
            let salto = ((iris.centro.0 - prev.0).powi(2) + (iris.centro.1 - prev.1).powi(2))
                .sqrt();
            if salto > SALTO_CENTRO_MAX_FRACAO * comp {
                // O salto excede o que o filtro explica: gate, e o
                // filtro recomeça no valor novo (não fica preso).
                estado.repor(iris.centro, iris.raio);
                return ResultadoTransplante::Gate(MotivoGate::SaltoCentro);
            }
        }
        let cx = estado.filtro_cx.filtrar(iris.centro.0, dt);
        let cy = estado.filtro_cy.filtrar(iris.centro.1, dt);
        let r = estado.filtro_r.filtrar(iris.raio, dt);
        estado.centro_previo = Some((cx, cy));
        (cx, cy, r)
    } else {
        estado.centro_previo = Some(iris.centro);
        (iris.centro.0, iris.centro.1, iris.raio)
    };
    let r_iris = fr.max(1.0);

    // --- alvo + deslocamento (D-14): (alvo − centro) × força, teto 0,35× ---
    let (alvo, _raio_alvo, _comp_alvo) =
        crate::overlay::alvo_iris(p, OLHOS[olho], cfg, ctx.centro_iris_cal);
    let desloc = limitar_vetor(
        (
            (alvo.0 - fcx) * forca,
            (alvo.1 - fcy) * forca,
        ),
        DESLOC_TETO * comp,
    );
    let (tx, ty) = (fcx + desloc.0, fcy + desloc.1);

    // --- (e) caixa + recorte + máscara (trabalho) ---
    let (x0, y0, x1, y1) = match caixa_olho(quadro, p[a], p[b], ctx.giro_caixa) {
        Some(c) => c,
        None => return ResultadoTransplante::NaoAplicavel,
    };
    let (w_c, h_c) = ((x1 - x0) as usize, (y1 - y0) as usize);
    if w_c < 8 || h_c < 8 {
        return ResultadoTransplante::NaoAplicavel;
    }
    let altura_quadro = quadro.altura as f64;
    let expandir = cfg.expandir_baixo && iris.centro.1 > 2.0 * altura_quadro / 3.0;
    let recorte = ler_recorte_f32(quadro, x0, y0, w_c, h_c);
    let eixo = (p[b].x as f64 - p[a].x as f64, p[b].y as f64 - p[a].y as f64);
    let comp_eixo = (eixo.0 * eixo.0 + eixo.1 * eixo.1).sqrt().max(1e-6);
    let ao_longo = (eixo.0 / comp_eixo, eixo.1 / comp_eixo);
    let para_baixo = (-ao_longo.1, ao_longo.0);
    let meio = (
        (p[a].x as f64 + p[b].x as f64) / 2.0 - x0 as f64,
        (p[a].y as f64 + p[b].y as f64) / 2.0 - y0 as f64,
    );
    let rx = comp_eixo / 2.0;
    let ry = (((p[baixo_idx].x as f64 - p[cima_idx].x as f64).powi(2)
        + (p[baixo_idx].y as f64 - p[cima_idx].y as f64).powi(2))
    .sqrt()
        / 2.0)
        .max(r_iris * 0.9);
    let (cx, cy) = (fcx - x0 as f64, fcy - y0 as f64);
    let (tx_c, ty_c) = (tx - x0 as f64, ty - y0 as f64);
    let mascara = mascara_olho(
        p,
        olho,
        w_c,
        h_c,
        x0,
        y0,
        rx,
        ry,
        meio,
        ao_longo,
        para_baixo,
        r_iris,
        expandir,
        cfg.mascara_9_pontos,
    );
    if mascara.iter().fold(0.0f32, |m, &v| m.max(v)) <= 0.0 {
        return ResultadoTransplante::NaoAplicavel;
    }

    // Distâncias à íris original (filtrada) e à íris desenhada, por pixel.
    let mut dist_orig = vec![0.0f32; w_c * h_c];
    let mut dist_alvo = vec![0.0f32; w_c * h_c];
    let mut dentro_iris = 0usize;
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let d_o = (((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt()) as f32;
            let d_a = (((x as f64 - tx_c).powi(2) + (y as f64 - ty_c).powi(2)).sqrt()) as f32;
            dist_orig[i] = d_o;
            dist_alvo[i] = d_a;
            if d_o <= (r_iris * 0.7) as f32 {
                dentro_iris += 1;
            }
        }
    }
    if dentro_iris < 5 {
        return ResultadoTransplante::NaoAplicavel;
    }

    // --- (b) fonte da textura (D-01): nativo quando há, senão trabalho ---
    let usar_nativo = cfg.transplante_fonte == "nativo" && fonte_nativa.is_some();
    let fonte = if usar_nativo {
        let (qn, pn) = fonte_nativa.unwrap();
        let sx = qn.largura as f64 / quadro.largura as f64;
        let sy = qn.altura as f64 / quadro.altura as f64;
        let (nx0, ny0, nx1, ny1) = match caixa_olho(qn, pn[a], pn[b], ctx.giro_caixa) {
            Some(c) => c,
            None => return ResultadoTransplante::NaoAplicavel,
        };
        let (nw, nh) = ((nx1 - nx0) as usize, (ny1 - ny0) as usize);
        if nw < 8 || nh < 8 {
            return ResultadoTransplante::NaoAplicavel;
        }
        FonteIris {
            recorte: ler_recorte_f32(qn, nx0, ny0, nw, nh),
            larg: nw,
            alt: nh,
            centro: (fcx * sx - nx0 as f64, fcy * sy - ny0 as f64),
            raio_x: r_iris * sx,
            raio_y: r_iris * sy,
        }
    } else {
        FonteIris {
            recorte: recorte.clone(),
            larg: w_c,
            alt: h_c,
            centro: (cx, cy),
            raio_x: r_iris,
            raio_y: r_iris,
        }
    };

    // Cor robusta τ_iris + fracção de glint (D-04: o reflexo separa-se
    // ANTES de amostrar — os píxeis de glint não entram na textura).
    let (tau_iris, n_disco, n_glint) = match cor_anel_fonte(&fonte) {
        Some(v) => v,
        None => return ResultadoTransplante::Gate(MotivoGate::IrisInvalida),
    };
    let glint_fracao = if n_disco > 0 {
        n_glint as f64 / n_disco as f64
    } else {
        0.0
    };

    // --- (g) gate, 2ª passagem (máscara no centro + reflexo, valores reais) ---
    let mx = (cx.round() as i32).clamp(0, w_c as i32 - 1) as usize;
    let my = (cy.round() as i32).clamp(0, h_c as i32 - 1) as usize;
    let cond_full = CondicoesGate {
        mascara_centro: mascara[my * w_c + mx],
        glint_fracao,
        ..cond_cheap
    };
    if let Some(m) = avaliar_gate(&cond_full, &LimiaresGate::de_config(cfg)) {
        return ResultadoTransplante::Gate(m);
    }
    // Nota: a fonte já foi extraída com o centro/raio FILTRADOS
    // (o One Euro correu antes da extracção), por isso a textura e o
    // desenho usam a mesma geometria estabilizada — nada a repor aqui.

    // --- brilhos (iguais aos do overlay) ---
    let (mut b_iris, mut b_esclera, mut b_pupila) =
        (cfg.brilho_iris, cfg.brilho_esclera, cfg.brilho_pupila);
    let claro_auto = cfg.claro_auto_luz_fraca && ctx.aviso_luz_baixa;
    if claro_auto {
        b_iris = 1.5;
        b_esclera = 0.7;
        b_pupila = 0.6;
    }

    let mut desenhado = recorte.clone();
    let r_iris_f = r_iris as f32;

    // --- 0b. cor da esclera (mediana fora da íris, como o overlay) ---
    let mut rs: Vec<f32> = Vec::new();
    let mut gs: Vec<f32> = Vec::new();
    let mut bs: Vec<f32> = Vec::new();
    for i in 0..(w_c * h_c) {
        if mascara[i] > 0.5 && dist_orig[i] > (r_iris * 1.3) as f32 {
            rs.push(recorte[i * 3]);
            gs.push(recorte[i * 3 + 1]);
            bs.push(recorte[i * 3 + 2]);
        }
    }
    let cor_esclera: [f32; 3] = if rs.len() >= 5 {
        [mediana(&mut rs), mediana(&mut gs), mediana(&mut bs)]
    } else {
        [235.0, 235.0, 235.0]
    };

    // --- 1. ESCLERA: o lugar de onde a íris saiu vira esclera ---
    for i in 0..(w_c * h_c) {
        let peso = 1.0 - suavizar_subida(dist_orig[i] as f64 / r_iris.max(1e-6), 0.8, 1.0) as f32;
        if peso > 0.0 {
            for c in 0..3 {
                let alvo_c = (cor_esclera[c] * b_esclera as f32).clamp(0.0, 255.0);
                desenhado[i * 3 + c] = desenhado[i * 3 + c] * (1.0 - peso) + alvo_c * peso;
            }
        }
    }

    // --- (d) difusão leve (tipo Telea, sem modelo): propaga a esclera
    // real vizinha para dentro do crescente, 3 passos de média dos 4
    // vizinhos — só o crescente (dist_orig ≤ r, dentro da máscara).
    // A esclera chapada (mediana) fica plana no interior; a difusão
    // suaviza a costura na borda do crescente. Custo por medir (§5.2).
    for _ in 0..DIFUSAO_PASSOS {
        let anterior = desenhado.clone();
        for y in 0..h_c {
            for x in 0..w_c {
                let i = y * w_c + x;
                if dist_orig[i] > r_iris_f || mascara[i] <= 0.0 {
                    continue;
                }
                let mut soma = [0.0f32; 3];
                let mut n = 0u32;
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && nx < w_c as i32 && ny < h_c as i32 {
                        let j = (ny as usize * w_c + nx as usize) * 3;
                        for c in 0..3 {
                            soma[c] += anterior[j + c];
                        }
                        n += 1;
                    }
                }
                if n > 0 {
                    for c in 0..3 {
                        desenhado[i * 3 + c] = soma[c] / n as f32;
                    }
                }
            }
        }
    }

    // --- 2. ÍRIS: a textura real re-renderizada no alvo (REDESENHO,
    // não movimento de píxel): cada píxel do disco desenhado amostra a
    // fonte nativa na posição correspondente; o glint não viaja com a
    // textura — é substituído por τ_iris e redesenhado sintético (D-04).
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let peso_disco =
                1.0 - suavizar_subida(dist_alvo[i] as f64 / r_iris.max(1e-6), 0.8, 1.0) as f32;
            if peso_disco > 0.0 {
                let u = (x as f64 - tx_c) / r_iris.max(1e-6);
                let v = (y as f64 - ty_c) / r_iris.max(1e-6);
                let sx = fonte.centro.0 + u * fonte.raio_x;
                let sy = fonte.centro.1 + v * fonte.raio_y;
                let mut movido = amostrar_bilinear(&fonte.recorte, fonte.larg, fonte.alt, sx, sy);
                if e_glint(movido) {
                    movido = tau_iris;
                }
                for c in 0..3 {
                    let v = (movido[c] * b_iris as f32).clamp(0.0, 255.0);
                    desenhado[i * 3 + c] =
                        desenhado[i * 3 + c] * (1.0 - peso_disco) + v * peso_disco;
                }
            }
        }
    }
    // Aro (nosso, dentro da camada da íris): escurece a borda do disco.
    let fator_aro: f32 = if claro_auto { 0.7 } else { 0.85 };
    for i in 0..(w_c * h_c) {
        if dist_alvo[i] > r_iris_f * 0.85 && dist_alvo[i] <= r_iris_f {
            for c in 0..3 {
                desenhado[i * 3 + c] = (desenhado[i * 3 + c] * fator_aro).clamp(0.0, 255.0);
            }
        }
    }

    // --- correspondência de cor (§3(i), opcional): o disco renderizado
    // é ganho-corrigido para a cor da íris de origem NO QUADRO DE
    // TRABALHO, já com o brilho herdado (b_iris) — a correcção só tira
    // a divergência da amostragem (nativo vs trabalho), não desfaz o
    // brilho dele. Ganho por canal, limitado a [0,5, 2,0].
    if cfg.transplante_cor_match {
        let mut rs_o: Vec<f32> = Vec::new();
        let mut gs_o: Vec<f32> = Vec::new();
        let mut bs_o: Vec<f32> = Vec::new();
        let mut rs_r: Vec<f32> = Vec::new();
        let mut gs_r: Vec<f32> = Vec::new();
        let mut bs_r: Vec<f32> = Vec::new();
        for i in 0..(w_c * h_c) {
            let d_o = dist_orig[i] as f64 / r_iris.max(1e-6);
            let d_a = dist_alvo[i] as f64 / r_iris.max(1e-6);
            if (0.45..=1.0).contains(&d_o) && mascara[i] > 0.5 {
                let px = [recorte[i * 3], recorte[i * 3 + 1], recorte[i * 3 + 2]];
                if !e_glint(px) {
                    rs_o.push(px[0]);
                    gs_o.push(px[1]);
                    bs_o.push(px[2]);
                }
            }
            if (0.45..=1.0).contains(&d_a) {
                rs_r.push(desenhado[i * 3]);
                gs_r.push(desenhado[i * 3 + 1]);
                bs_r.push(desenhado[i * 3 + 2]);
            }
        }
        if rs_o.len() >= 5 && rs_r.len() >= 5 {
            let tau_orig = [
                mediana(&mut rs_o),
                mediana(&mut gs_o),
                mediana(&mut bs_o),
            ];
            let tau_rend = [
                mediana(&mut rs_r),
                mediana(&mut gs_r),
                mediana(&mut bs_r),
            ];
            let mut ganho = [1.0f32; 3];
            for c in 0..3 {
                let esperado = tau_orig[c] * b_iris as f32;
                ganho[c] = (esperado / tau_rend[c].max(1.0)).clamp(0.5, 2.0);
            }
            if ganho.iter().any(|&g| (g - 1.0).abs() > 0.01) {
                for i in 0..(w_c * h_c) {
                    let d_a = dist_alvo[i] as f64 / r_iris.max(1e-6);
                    if (0.45..=1.0).contains(&d_a) {
                        for c in 0..3 {
                            desenhado[i * 3 + c] =
                                (desenhado[i * 3 + c] * ganho[c]).clamp(0.0, 255.0);
                        }
                    }
                }
            }
        }
    }

    // --- 3. SOMBRA: faixa escura e suave sob a pálpebra de cima ---
    if cfg.sombra {
        let cor_sombra = [30.0f32, 35.0, 40.0];
        for y in 0..h_c {
            for x in 0..w_c {
                let i = y * w_c + x;
                let subida = ((meio.1 - y as f64) / ry.max(1e-6)).clamp(0.0, 1.0);
                let peso = (subida * subida) as f32 * mascara[i] * 0.25;
                if peso > 0.0 {
                    for c in 0..3 {
                        desenhado[i * 3 + c] =
                            desenhado[i * 3 + c] * (1.0 - peso) + cor_sombra[c] * peso;
                    }
                }
            }
        }
    }

    // --- 4. DELINEADOR: linha fina e escura na pálpebra de cima ---
    if cfg.delineador {
        let cor_linha = [20.0f32, 25.0, 30.0];
        let pts_cima: Vec<(f64, f64)> = PALPEBRAS[olho][0]
            .iter()
            .map(|&idx| {
                (
                    p[idx].x as f64 - x0 as f64,
                    p[idx].y as f64 - y0 as f64 + if expandir { EXPANDIR_OFFSET } else { 0.0 },
                )
            })
            .collect();
        let espessura = ((r_iris * 0.12).round() as i32).max(1);
        let mut masc_linha = vec![0.0f32; w_c * h_c];
        rasterizar_polelinha_espessa(&mut masc_linha, w_c, h_c, &pts_cima, espessura);
        blur_gaussiano(&mut masc_linha, w_c, h_c, (r_iris * 0.15).max(0.8) as f32);
        for i in 0..(w_c * h_c) {
            let peso = (masc_linha[i] * mascara[i]).clamp(0.0, 1.0) * 0.4;
            if peso > 0.0 {
                for c in 0..3 {
                    desenhado[i * 3 + c] =
                        desenhado[i * 3 + c] * (1.0 - peso) + cor_linha[c] * peso;
                }
            }
        }
    }

    // --- 5. MÁSCARA: a composição final, com feather smoothstep do halo ---
    // (o blur gaussiano da máscara é substituído pelo feather explícito
    // do desenho: alfa = 1 dentro da abertura, smoothstep a 0 na faixa
    // do halo — D-02. A distância mede-se da borda da abertura.)
    let dentro: Vec<bool> = mascara.iter().map(|&m| m > 0.5).collect();
    let dist_fora = distancia_borda(&dentro, w_c, h_c);
    let halo = halo_px(comp, cfg.transplante_sensibilidade);

    // --- 6. PUPILA: escurece o centro do disco (respira, A37) ---
    let r_pupila = (r_iris * 0.45 * ctx.pupila_escala).max(1.0) as f32;
    let fator_pupila: f32 = if claro_auto {
        (0.30 + 0.70 * b_pupila) as f32
    } else {
        (0.45 + 0.55 * b_pupila) as f32
    };
    for i in 0..(w_c * h_c) {
        if dist_alvo[i] <= r_pupila {
            for c in 0..3 {
                desenhado[i * 3 + c] = (desenhado[i * 3 + c] * fator_pupila).clamp(0.0, 255.0);
            }
        }
    }

    // --- 7. GLINT: ponto brilhante sintético no alto da íris desenhada ---
    let (gx, gy) = (tx_c - r_iris * 0.3, ty_c - r_iris * 0.35);
    let r_glint = (r_iris * 0.14).max(1.0);
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let d = ((x as f64 - gx).powi(2) + (y as f64 - gy).powi(2)).sqrt();
            if d <= r_glint {
                desenhado[i * 3] = 245.0;
                desenhado[i * 3 + 1] = 245.0;
                desenhado[i * 3 + 2] = 245.0;
            }
        }
    }

    // --- 8. LENTE: a cor clara POR CIMA da íris (mecanismo dele, §5.1) ---
    if let Some((lr, lg, lb)) = rgb_lente(cfg.cor_iris) {
        let cor_lente = [
            (lr as f32 * b_iris as f32).clamp(0.0, 255.0),
            (lg as f32 * b_iris as f32).clamp(0.0, 255.0),
            (lb as f32 * b_iris as f32).clamp(0.0, 255.0),
        ];
        for y in 0..h_c {
            for x in 0..w_c {
                let i = y * w_c + x;
                let d = dist_alvo[i] as f64 / r_iris.max(1e-6);
                let peso_f64: f64 = if d < 0.30 {
                    0.0
                } else if d < 0.45 {
                    0.85 * suavizar_subida(d, 0.30, 0.45)
                } else if d <= 0.85 {
                    0.85
                } else if d < 1.0 {
                    0.85 * (1.0 - suavizar_subida(d, 0.85, 1.0))
                } else {
                    0.0
                };
                let mut peso = peso_f64 as f32;
                if peso > 0.0 {
                    let peso_disco = 1.0
                        - suavizar_subida(dist_alvo[i] as f64 / r_iris.max(1e-6), 0.8, 1.0)
                            as f32;
                    peso *= peso_disco;
                    let d_glint = ((x as f64 - gx).powi(2) + (y as f64 - gy).powi(2)).sqrt();
                    if d_glint <= r_glint {
                        peso = 0.0;
                    }
                }
                if peso > 0.0 {
                    for c in 0..3 {
                        desenhado[i * 3 + c] =
                            desenhado[i * 3 + c] * (1.0 - peso) + cor_lente[c] * peso;
                    }
                }
            }
        }
    }

    // --- composição final com a máscara + feather do halo (camada 5) ---
    // alfa = feather(máscara, halo) × força × fade.
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let a = (feather_alpha(dist_fora[i] as f64, halo) * forca * alfa).clamp(0.0, 1.0)
                as f32;
            if a > 0.0 {
                let idx = saida.indice(x as u32 + x0 as u32, y as u32 + y0 as u32);
                for c in 0..3 {
                    let v = recorte[i * 3 + c] * (1.0 - a) + desenhado[i * 3 + c] * a;
                    saida.rgb[idx + c] = v.clamp(0.0, 255.0).round() as u8;
                }
            }
        }
    }
    ResultadoTransplante::Aplicado
}

// ---------------------------------------------------------------------------
// Testes unitários da geometria (Fase 3, critério A6)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod testes {
    use super::*;
    use crate::overlay::ContextoOverlay;

    fn quase(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    /// Landmarks sintéticos (478) com dois olhos bem formados a 640×480:
    /// olho 0: cantos (100,100)–(160,100), íris centrada em (130,100),
    /// contorno ±10 px; olho 1: espelho em (180,100)–(240,100).
    /// Pálpebras desenhadas como elipses (cima y≈90, baixo y≈110).
    fn pontos_sinteticos() -> Vec<Ponto> {
        let mut p = vec![Ponto::default(); 478];
        let poe = |p: &mut Vec<Ponto>, i: usize, x: f32, y: f32| {
            p[i] = Ponto { x, y, z: 0.0 };
        };
        // Olho 0 (esquerdo).
        poe(&mut p, 33, 100.0, 100.0);
        poe(&mut p, 133, 160.0, 100.0);
        poe(&mut p, 173, 150.0, 92.0);
        poe(&mut p, 157, 140.0, 90.0);
        poe(&mut p, 158, 130.0, 90.0);
        poe(&mut p, 159, 125.0, 90.0);
        poe(&mut p, 160, 120.0, 90.0);
        poe(&mut p, 161, 110.0, 92.0);
        poe(&mut p, 246, 105.0, 95.0);
        poe(&mut p, 155, 150.0, 108.0);
        poe(&mut p, 154, 140.0, 110.0);
        poe(&mut p, 153, 130.0, 110.0);
        poe(&mut p, 145, 125.0, 110.0);
        poe(&mut p, 144, 120.0, 110.0);
        poe(&mut p, 163, 110.0, 108.0);
        poe(&mut p, 7, 105.0, 105.0);
        poe(&mut p, 468, 130.0, 100.0);
        poe(&mut p, 469, 120.0, 100.0);
        poe(&mut p, 470, 130.0, 90.0);
        poe(&mut p, 471, 140.0, 100.0);
        poe(&mut p, 472, 130.0, 110.0);
        // Olho 1 (direito).
        poe(&mut p, 362, 240.0, 100.0);
        poe(&mut p, 263, 180.0, 100.0);
        poe(&mut p, 466, 190.0, 92.0);
        poe(&mut p, 388, 200.0, 90.0);
        poe(&mut p, 387, 210.0, 90.0);
        poe(&mut p, 386, 215.0, 90.0);
        poe(&mut p, 385, 220.0, 90.0);
        poe(&mut p, 384, 230.0, 92.0);
        poe(&mut p, 398, 235.0, 95.0);
        poe(&mut p, 249, 190.0, 108.0);
        poe(&mut p, 390, 200.0, 110.0);
        poe(&mut p, 373, 210.0, 110.0);
        poe(&mut p, 374, 215.0, 110.0);
        poe(&mut p, 380, 220.0, 110.0);
        poe(&mut p, 381, 230.0, 108.0);
        poe(&mut p, 382, 235.0, 105.0);
        poe(&mut p, 473, 210.0, 100.0);
        poe(&mut p, 474, 200.0, 100.0);
        poe(&mut p, 475, 210.0, 90.0);
        poe(&mut p, 476, 220.0, 100.0);
        poe(&mut p, 477, 210.0, 110.0);
        p
    }

    /// Quadro sintético 640×480: pele + íris castanha desenhada nos
    /// dois olhos + glint de 2 px no olho 0.
    fn quadro_sintetico() -> Quadro {
        let mut q = Quadro::novo(640, 480);
        for y in 0..480 {
            for x in 0..640 {
                let i = q.indice(x, y);
                q.rgb[i] = 200;
                q.rgb[i + 1] = 170;
                q.rgb[i + 2] = 140;
            }
        }
        for &(cx, cy) in &[(130i32, 100i32), (210, 100)] {
            for y in (cy - 10)..=(cy + 10) {
                for x in (cx - 10)..=(cx + 10) {
                    let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f64).sqrt();
                    if d <= 10.0 {
                        let i = q.indice(x as u32, y as u32);
                        q.rgb[i] = 90;
                        q.rgb[i + 1] = 60;
                        q.rgb[i + 2] = 30;
                    }
                }
            }
        }
        // Glint de 2 px no olho 0 (não viaja com a textura — D-04).
        for (x, y) in [(127, 97), (128, 97)] {
            let i = q.indice(x, y);
            q.rgb[i] = 250;
            q.rgb[i + 1] = 250;
            q.rgb[i + 2] = 250;
        }
        q
    }

    fn cond_base() -> CondicoesGate {
        CondicoesGate {
            olho_aberto: true,
            coberto: false,
            olhar_mag_graus: 5.0,
            raio_px: 10.0,
            diam_fracao: 0.33,
            diam_desacordo: 0.0,
            dist_centro_fracao: 0.05,
            mascara_centro: 1.0,
            glint_fracao: 0.0,
        }
    }

    #[test]
    fn iris_centro_raio_a_partir_dos_5_pontos() {
        let p = pontos_sinteticos();
        let iris = iris_geometria(&p, 0).expect("íris do olho 0");
        assert!(quase(iris.centro.0, 130.0) && quase(iris.centro.1, 100.0));
        // d1 = |469−471| = 20, d2 = |470−472| = 20; raio = 20×12/11,7/2.
        assert!(quase(iris.diametros.0, 20.0));
        assert!(quase(iris.diametros.1, 20.0));
        assert!(quase(iris.raio, 20.0 * 12.0 / 11.7 / 2.0));
        // A mesma definição de `diametro_iris` (contato.rs) — L6.
        assert!(quase(2.0 * iris.raio * 11.7 / 12.0, diametro_iris(&p, 0)));
        let iris1 = iris_geometria(&p, 1).expect("íris do olho 1");
        assert!(quase(iris1.centro.0, 210.0));
        assert!(iris_pontos(&p, 2).is_none());
        assert!(iris_geometria(&vec![Ponto::default(); 100], 0).is_none());
    }

    #[test]
    fn centro_olho_4_pontos_sem_cantos() {
        let p = pontos_sinteticos();
        let (x, y) = centro_olho_4_pontos(&p, 0).expect("centro do olho 0");
        // (158+159+153+145)/4 = (130+125+130+125)/4 = 127,5; y = 100.
        assert!(quase(x, 127.5));
        assert!(quase(y, 100.0));
        assert!(centro_olho_4_pontos(&p, 2).is_none());
    }

    #[test]
    fn tabela_halo_s_2_a_6() {
        let w = 60.0;
        assert!(quase(halo_px(w, 2), 0.25 * w));
        assert!(quase(halo_px(w, 3), 0.50 * w));
        assert!(quase(halo_px(w, 4), 0.75 * w));
        assert!(quase(halo_px(w, 5), 1.00 * w));
        assert!(quase(halo_px(w, 6), 1.25 * w));
    }

    #[test]
    fn clamp_sensibilidade_igual_ao_setter() {
        assert_eq!(clamp_sensibilidade(-1), 3);
        assert_eq!(clamp_sensibilidade(0), 2);
        assert_eq!(clamp_sensibilidade(1), 2);
        assert_eq!(clamp_sensibilidade(2), 2);
        assert_eq!(clamp_sensibilidade(3), 3);
        assert_eq!(clamp_sensibilidade(6), 6);
        assert_eq!(clamp_sensibilidade(7), 6);
        assert_eq!(clamp_sensibilidade(100), 6);
    }

    #[test]
    fn feather_smoothstep_no_halo() {
        let halo = 30.0;
        assert!(quase(feather_alpha(0.0, halo), 1.0));
        assert!(quase(feather_alpha(halo / 2.0, halo), 0.5));
        assert!(quase(feather_alpha(halo, halo), 0.0));
        assert!(quase(feather_alpha(halo * 2.0, halo), 0.0));
        // Derivada zero nas extremidades (curva em S, não linear):
        // a meio da primeira metade cai menos que a linear.
        assert!(feather_alpha(halo * 0.25, halo) > 0.75);
    }

    #[test]
    fn distancia_borda_chamfer() {
        // 5×5, 3×3 central dentro.
        let mut dentro = vec![false; 25];
        for y in 1..4 {
            for x in 1..4 {
                dentro[y * 5 + x] = true;
            }
        }
        let d = distancia_borda(&dentro, 5, 5);
        assert!(quase(d[12] as f64, 0.0)); // centro do 3×3
        assert!(quase(d[2] as f64, 1.0)); // acima do centro
        assert!(quase(d[0] as f64, std::f32::consts::SQRT_2 as f64)); // canto
        assert!(quase(d[24] as f64, std::f32::consts::SQRT_2 as f64));
    }

    #[test]
    fn gate_todos_os_motivos() {
        assert_eq!(avaliar_gate(&cond_base(), &LimiaresGate::default()), None);
        let mut c = cond_base();
        c.olho_aberto = false;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::OlhoFechado));
        let mut c = cond_base();
        c.coberto = true;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::Oclusao));
        let mut c = cond_base();
        c.olhar_mag_graus = 35.0;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::Perfil));
        let mut c = cond_base();
        c.raio_px = 3.0;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisPequena));
        let mut c = cond_base();
        c.diam_fracao = 0.10;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisInvalida));
        let mut c = cond_base();
        c.diam_desacordo = 0.5;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisInvalida));
        let mut c = cond_base();
        c.dist_centro_fracao = 0.8;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisInvalida));
        let mut c = cond_base();
        c.mascara_centro = 0.0;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisInvalida));
        let mut c = cond_base();
        c.glint_fracao = 0.8;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::Reflexo));
        // Prioridade: olho fechado ganha ao perfil.
        let mut c = cond_base();
        c.olho_aberto = false;
        c.olhar_mag_graus = 40.0;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::OlhoFechado));
    }

    #[test]
    fn gate_limiares_calibraveis_por_config() {
        // Fase 3: os dois limiares vêm da config, não das constantes.
        // Raio 3,0 px: gate com o padrão (4,0), passa com piso 2,0.
        let mut c = cond_base();
        c.raio_px = 3.0;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisPequena));
        let lim = LimiaresGate { raio_min_px: 2.0, ..LimiaresGate::default() };
        assert_eq!(avaliar_gate(&c, &lim), None);
        // Desacordo 0,50: gate com o padrão (0,40), passa com 0,60.
        let mut c = cond_base();
        c.diam_desacordo = 0.5;
        assert_eq!(avaliar_gate(&c, &LimiaresGate::default()), Some(MotivoGate::IrisInvalida));
        let lim = LimiaresGate { diam_desacordo_max: 0.6, ..LimiaresGate::default() };
        assert_eq!(avaliar_gate(&c, &lim), None);
        // `de_config` lê os campos novos da Config.
        let cfg = Config { transplante_raio_min_px: 3.0, transplante_diam_desacordo_max: 0.4, ..Config::default() };
        let lim = LimiaresGate::de_config(&cfg);
        assert_eq!((lim.raio_min_px, lim.diam_desacordo_max), (3.0, 0.4));
    }

    #[test]
    fn transplante_aplica_no_quadro_sintetico() {
        let p = pontos_sinteticos();
        let quadro = quadro_sintetico();
        let mut saida = quadro.clone();
        let cfg = Config::default();
        let ctx = ContextoOverlay::default();
        let mut estado = EstadoTransplante::default();
        let r = desenhar_transplante(
            &mut saida,
            &quadro,
            &p,
            0,
            0.7,
            1.0,
            &cfg,
            &ctx,
            None,
            &mut estado,
            true,
            false,
            5.0,
            1.0 / 30.0,
        );
        assert_eq!(r, ResultadoTransplante::Aplicado);
        // Algum píxel da caixa do olho mudou (a íris foi redesenhada).
        let mudou = saida.rgb != quadro.rgb;
        assert!(mudou, "o transplante devia alterar o quadro");
    }

    #[test]
    fn transplante_gate_olho_fechado_e_perfil() {
        let p = pontos_sinteticos();
        let quadro = quadro_sintetico();
        let cfg = Config::default();
        let ctx = ContextoOverlay::default();
        let mut estado = EstadoTransplante::default();
        let mut saida = quadro.clone();
        let r = desenhar_transplante(
            &mut saida,
            &quadro,
            &p,
            0,
            0.7,
            1.0,
            &cfg,
            &ctx,
            None,
            &mut estado,
            false, // olho fechado (G1)
            false,
            5.0,
            1.0 / 30.0,
        );
        assert_eq!(r, ResultadoTransplante::Gate(MotivoGate::OlhoFechado));
        assert_eq!(saida.rgb, quadro.rgb, "gate passa o original");
        let mut saida = quadro.clone();
        let r = desenhar_transplante(
            &mut saida,
            &quadro,
            &p,
            0,
            0.7,
            1.0,
            &cfg,
            &ctx,
            None,
            &mut estado,
            true,
            false,
            40.0, // fora do cone (G4)
            1.0 / 30.0,
        );
        assert_eq!(r, ResultadoTransplante::Gate(MotivoGate::Perfil));
        assert_eq!(saida.rgb, quadro.rgb, "gate passa o original");
    }

    #[test]
    fn transplante_amostra_do_nativo_quando_ha() {
        let p = pontos_sinteticos();
        let quadro = quadro_sintetico();
        // Nativo 960×540: mesmos landmarks escalados (1,5× / 1,125×).
        let sx = 960.0f32 / 640.0;
        let sy = 540.0f32 / 480.0;
        let p_nat: Vec<Ponto> = p
            .iter()
            .map(|pt| Ponto {
                x: pt.x * sx,
                y: pt.y * sy,
                z: pt.z * sx,
            })
            .collect();
        let mut nativo = Quadro::novo(960, 540);
        for y in 0..540 {
            for x in 0..960 {
                let i = nativo.indice(x, y);
                nativo.rgb[i] = 200;
                nativo.rgb[i + 1] = 170;
                nativo.rgb[i + 2] = 140;
            }
        }
        // Íris nativa castanha no olho 0, centrada no landmark nativo
        // (130×1,5, 100×1,125) = (195, 112,5), raio ≈ 15 px.
        for y in 97i32..=127 {
            for x in 180i32..=210 {
                let d = (((x - 195).pow(2) + (y - 112).pow(2)) as f64).sqrt();
                if d <= 15.0 {
                    let i = nativo.indice(x as u32, y as u32);
                    nativo.rgb[i] = 90;
                    nativo.rgb[i + 1] = 60;
                    nativo.rgb[i + 2] = 30;
                }
            }
        }
        // `transplante_fonte` já é "nativo" por defeito (Config::default).
        let cfg = Config::default();
        let ctx = ContextoOverlay::default();
        let mut estado = EstadoTransplante::default();
        let mut saida = quadro.clone();
        let r = desenhar_transplante(
            &mut saida,
            &quadro,
            &p,
            0,
            0.7,
            1.0,
            &cfg,
            &ctx,
            Some((&nativo, &p_nat)),
            &mut estado,
            true,
            false,
            5.0,
            1.0 / 30.0,
        );
        assert_eq!(r, ResultadoTransplante::Aplicado);
        assert_ne!(saida.rgb, quadro.rgb);
        // Sem nativo, o mesmo config cai para o trabalho (D-01 fallback).
        let mut estado = EstadoTransplante::default();
        let mut saida2 = quadro.clone();
        let r = desenhar_transplante(
            &mut saida2,
            &quadro,
            &p,
            0,
            0.7,
            1.0,
            &cfg,
            &ctx,
            None,
            &mut estado,
            true,
            false,
            5.0,
            1.0 / 30.0,
        );
        assert_eq!(r, ResultadoTransplante::Aplicado);
    }
}
