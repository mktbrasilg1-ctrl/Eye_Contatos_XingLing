//! Overlay AR em camadas — A TÉCNICA DELE (desenhar os olhos por cima).
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `_desenhar_overlay` (1716–1979) — a entrada principal;
//! - `_mascara_olho` (1668), `_alvo_iris` (1645) — máscara e alvo da íris;
//! - `_desenhar_contorno` (1077) — o contorno do rosto (36 pontos);
//! - `_atualizar_fade` (1184) — o fade.
//!
//! VALORES DELE (nascem IGUAIS — ver `config.rs`):
//! - **RGB exatos das lentes DELE** (auditoria v2, §5.1 — anel das
//!   texturas Lens 1–4, médias): marrom #B46323 (180, 99, 36), verde
//!   #B0B88F (176, 185, 143), azul #B1C2D2 (177, 195, 211), cinza
//!   #9CACAF (156, 172, 176). **E o mecanismo DELE: a cor clara é
//!   desenhada POR CIMA da íris** (o sprite dele) — NÃO o tint escuro
//!   multiplicativo do Python (marrom 101,67,50 etc.). A íris desenhada
//!   move os pixels originais (a textura e a cor reais); onde ela saiu
//!   fica esclera com a cor do branco do olho amostrada.
//! - **Camadas, na ordem dele (A12):** esclera, íris, sombra, delineador,
//!   máscara, pupila, glint, lentes. (O Python desenhava pupila/glint
//!   antes do delineador/sombra; aqui a ordem é a DELE. O aro —
//!   escurecer a borda do disco — é nosso, e fica dentro da camada da
//!   íris. A "máscara" dele é a composição final: o alfa do blend é
//!   `máscara × força × fade`.)
//! - **Fade 0,5 s (DELE):** alfa linear, passo 0,2 a cada 0,1 s (5 passos,
//!   0,5 s), SEM clamp interno (vai a 1,2 / −0,2 no último passo, como o
//!   dele); só o alfa muda, o RGB fica. `lastFadeType`: o olho fecha →
//!   desaparece de uma vez (Immediately); perder o alinhamento → some
//!   devagar (Gradually). O estado do fade (alfa, tempo acumulado,
//!   último tipo) vive em `EstadoFade` — o chamador (o `Corretor`,
//!   frente P1) guarda um por olho; `atualizar_fade` é o passo puro.
//! - **Pupila respira:** 0,5–1,2x, passo 0,01/0,1 s, limites aleatórios.
//!   O estado vive em `EstadoPupila` (o chamador sorteia os limites —
//!   não há `rand` neste crate — e passa-os a `atualizar`).
//! - **Brilhos padrão DELE:** íris 0,5 / esclera 1,0 / pupila 0,5.
//! - **brilho_auto SÓ AVISO:** média (r+g+b)/3 < 0,5, só nos 5 s iniciais,
//!   reavaliado 1x/s; NÃO ajusta brilho (fator_auto = 1,0 sempre).
//! - **Deslocamento da íris:** xAxisOffset = ângulo × 0,25; yAxisOffset
//!   8/9/11 por terço da tela; centrado em 3 (`deslocamento_centrado`).
//! - **Máscara de 9 pontos** da pálpebra; **straightFace** 10°.
//! - **`expandEyes` ADITIVO (DELE, auditoria §5.2):** esclera +0,25 em x /
//!   +0,40 em y, delineador/máscara +2,0 no offset; a íris NÃO muda de
//!   tamanho. As constantes estão em `contato.rs` (`EXPANDIR_X/Y/OFFSET`).
//!   Conversão para pixels: as constantes somam-se a uma base medida AO
//!   VIVO a cada quadro — aqui a base é o raio da íris em pixels
//!   (`r_iris`); o offset +2,0 é um deslocamento de 2,0 px para baixo
//!   (a pálpebra de cima desce quando se olha para baixo). A escala exata
//!   Unity→px NÃO está na inspeção (§5.2: "não inventada") — a Fase 3
//!   mede o efeito ao vivo e decide se a base está certa.
//! - **BGR → RGB:** o Python trabalha em BGR (OpenCV); o `Quadro` aqui é
//!   RGB24. As duas cores chapadas do Python foram convertidas: sombra
//!   BGR (40,35,30) → RGB (30,35,40); delineador BGR (30,25,20) → RGB
//!   (20,25,30). O resto das contas é simétrico por canal.
//!
//! BURACO QUE ESTA FRENTE RESOLVE (BURACOS_V12.md):
//! - **B11 (COSMÉTICO) — FECHADO, como comportamento DELE.** O aviso de
//!   pouca luz disparava em vídeo normal (v04, luz 0,40–0,42). Verificado
//!   com a regra DELE (`luz_media`, a média simples (r+g+b)/3 < 0,5,
//!   Python 1340–1351): 0,40 < 0,5 dispara — ou seja, pela regra dele o
//!   aviso ESTÁ certo em v04 (e em v02, 0,43, e v07, 0,31). A nossa
//!   medição NÃO diverge da dele: é a mesma fórmula sobre todos os
//!   pixels. Não há nada a corrigir na medição; o B11 fecha documentando
//!   que o aviso é o comportamento dele, não um erro nosso. (Se o Silvio
//!   quiser distinguir cena escura de verdade — só v06, 0,205 — de vídeo
//!   interno normal, o limiar teria de baixar, p. ex. para 0,25 — mas
//!   isso DESVIA da regra dele; é decisão dele, não desta frente.)
//!
//! O QUE NÃO VIVE AQUI (fica no `Corretor`, frente P1 — o estado entre
//! quadros): `forca_atual` (rampa de 150 ms), `fade` por olho
//! (`EstadoFade`), `pupila_escala` por olho (`EstadoPupila`), `rolagem`,
//! `centro_iris_cal`, `aviso_luz_baixa`, `giro_caixa` (E3). O
//! `desenhar_overlay` recebe esse estado pronto em `ContextoOverlay`.
//! As métricas (`desloc_ultimo`, contadores) também ficam no `Corretor`.

use crate::config::Config;
use crate::contato::{EXPANDIR_OFFSET, EXPANDIR_X, EXPANDIR_Y};
use crate::tipos::{Lente, Ponto, Quadro};

/// RGB do anel de cada lente DELE (auditoria v2, §5.1 — médias do anel).
/// A cor é desenhada POR CIMA da íris (mecanismo dele).
pub const LENTE_MARROM: (u8, u8, u8) = (180, 99, 36); // #B46323
pub const LENTE_VERDE: (u8, u8, u8) = (176, 185, 143); // #B0B88F
pub const LENTE_AZUL: (u8, u8, u8) = (177, 195, 211); // #B1C2D2
pub const LENTE_CINZA: (u8, u8, u8) = (156, 172, 176); // #9CACAF

/// RGB da lente pedida (`Real` não tem cor — devolve `None`).
pub fn rgb_lente(lente: Lente) -> Option<(u8, u8, u8)> {
    match lente {
        Lente::Real => None,
        Lente::Marrom => Some(LENTE_MARROM),
        Lente::Verde => Some(LENTE_VERDE),
        Lente::Azul => Some(LENTE_AZUL),
        Lente::Cinza => Some(LENTE_CINZA),
    }
}

/// Olhos (o `OLHOS` do Python, 237): (canto_a, canto_b, centro_íris,
/// pálpebra_cima, pálpebra_baixo). Olho 0: cantos 33/133, íris 468;
/// olho 1: cantos 362/263, íris 473.
pub const OLHOS: [(usize, usize, usize, usize, usize); 2] =
    [(33, 133, 468, 159, 145), (362, 263, 473, 386, 374)];

/// Pálpebras, 9 pontos por pálpebra (o `PALPEBRAS` do Python, 484–488).
/// `[olho][0]` = cima, `[olho][1]` = baixo.
pub const PALPEBRAS: [[[usize; 9]; 2]; 2] = [
    [
        [133, 173, 157, 158, 159, 160, 161, 246, 33],
        [133, 155, 154, 153, 145, 144, 163, 7, 33],
    ],
    [
        [263, 466, 388, 387, 386, 385, 384, 398, 362],
        [263, 249, 390, 373, 374, 380, 381, 382, 362],
    ],
];

/// Contorno do rosto, oval de 36 pontos (o `CONTORNO_ROSTO` do Python,
/// 418–422 — A75, `faceOutlines` dele).
pub const CONTORNO_ROSTO: [usize; 36] = [
    10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152,
    148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109,
];

/// Fator do vetor do OLHAR no overlay (o `overlay_olhar_fator` da v1.2
/// do Python, 1.5 — ADOTADO na v1.1: diff_olho +6%, corrigindo % igual,
/// ms igual, visual natural). Não há campo no `config.rs` — o
/// coordenador decide se entra no config; o valor aqui é o da v1.2.
pub const FATOR_OLHAR: f64 = 1.5;

/// Teto do deslocamento TOTAL da íris no overlay (o
/// `overlay_desloc_teto` da v1.2, 0,35 larguras de olho — validado na
/// v1.0). Também sem campo no `config.rs`; valor da v1.2.
pub const DESLOC_TETO: f64 = 0.35;

/// Tamanho do recorte que o modelo enxerga (o `LARG, ALT` do Python,
/// 238) e a fração cantos/largura (`FRACAO_CANTOS`, 239) — definem a
/// caixa do olho (`caixa_olho`).
pub const CAIXA_LARG: f64 = 96.0;
pub const CAIXA_ALT: f64 = 64.0;
pub const FRACAO_CANTOS: f64 = 0.55;

/// Estado entre quadros que o `desenhar_overlay` precisa e não calcula.
/// O `Corretor` (frente P1) preenche-o a cada quadro a partir do seu
/// estado; o overlay só o lê.
#[derive(Clone, Copy, Debug)]
pub struct ContextoOverlay {
    /// Rolagem da cabeça em graus (o `rolagem_cabeca` do Python, 644).
    pub rolagem: f64,
    /// Giro da caixa do olho em graus (E3, `compensar_pose`); 0,0 = sem giro.
    pub giro_caixa: f64,
    /// Escala atual da respiração da pupila deste olho (0,5–1,2x, A37).
    pub pupila_escala: f64,
    /// Centro da íris medido na calibração [ao_longo, para_baixo], em
    /// fração da largura do olho (`centro_iris_cal`); `None` = sem calibrar.
    pub centro_iris_cal: Option<[f64; 2]>,
    /// O aviso de pouca luz está ligado (para o `claro_auto_luz_fraca`).
    pub aviso_luz_baixa: bool,
    /// Deslocamento centrado da íris (dx, dy) em pixels, calculado
    /// pelo Corretor (`contato::deslocamento_centrado`, A41 — FONTE
    /// ÚNICA, P1-3). O overlay soma-o ao deslocamento e limita; não
    /// calcula o seu próprio.
    pub desloc_centrado: (f64, f64),
}

impl Default for ContextoOverlay {
    fn default() -> Self {
        ContextoOverlay {
            rolagem: 0.0,
            giro_caixa: 0.0,
            pupila_escala: 1.0,
            centro_iris_cal: None,
            aviso_luz_baixa: false,
            desloc_centrado: (0.0, 0.0),
        }
    }
}

/// Estado do fade de um olho (o `_atualizar_fade` do Python).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoFade {
    /// Desaparece de uma vez (o olho fecha).
    Imediato,
    /// Some devagar, 0,5 s (perde o alinhamento / pausa / oclusão).
    Gradual,
}

/// Estado do fade de um olho, guardado entre quadros (o `fade`,
/// `fade_tempo` e `ultimo_fade` do Python, 1033–1035). Nasce com alfa 0
/// e último tipo Gradual — como o Python, que arranca a 0 e sobe
/// devagar no primeiro contato.
#[derive(Clone, Copy, Debug)]
pub struct EstadoFade {
    /// Alfa atual (0–1,2 — sem clamp, como o dele).
    pub alfa: f64,
    /// Tempo acumulado desde o último passo de 0,1 s.
    pub tempo: f64,
    /// Último tipo usado (0 = Gradual, 1 = Imediato, no Python).
    pub ultimo_tipo: TipoFade,
}

impl EstadoFade {
    pub fn novo() -> Self {
        EstadoFade {
            alfa: 0.0,
            tempo: 0.0,
            ultimo_tipo: TipoFade::Gradual,
        }
    }

    /// O `_atualizar_fade` do Python (1184–1222), fiel:
    /// - olho fechou → some na hora (`Imediato`), alfa = 0,0;
    /// - alvo zero (pausa, oclusão, olhar longe) ou cabeça torta → some
    ///   devagar (`Gradual`), −0,2 a cada 0,1 s, sem clamp (vai a −0,2);
    /// - voltou a olhar → se o último fade foi `Imediato`, aparece de uma
    ///   vez (alfa = 1,0); senão sobe devagar, +0,2 a cada 0,1 s, sem
    ///   clamp (vai a 1,2).
    /// `alvo` é a força-alvo do contato (0 = sem contato); `dt` em
    /// segundos (o Python acumula `fade_tempo` com `max(dt, 0)`).
    pub fn atualizar(&mut self, alvo: f64, dt: f64, olho_aberto: bool, cabeca_reta: bool) {
        if !olho_aberto {
            self.alfa = 0.0;
            self.ultimo_tipo = TipoFade::Imediato;
            self.tempo = 0.0;
            return;
        }
        if alvo <= 0.005 || !cabeca_reta {
            self.ultimo_tipo = TipoFade::Gradual;
            self.tempo += dt.max(0.0);
            let consumido = (self.tempo / 0.1).floor() * 0.1;
            self.tempo -= consumido;
            self.alfa = atualizar_fade(self.alfa, alvo, consumido, TipoFade::Gradual);
            return;
        }
        if self.ultimo_tipo == TipoFade::Imediato {
            self.alfa = 1.0;
            self.tempo = 0.0;
        } else {
            self.tempo += dt.max(0.0);
            let consumido = (self.tempo / 0.1).floor() * 0.1;
            self.tempo -= consumido;
            self.alfa = atualizar_fade(self.alfa, alvo, consumido, TipoFade::Gradual);
        }
    }
}

/// Estado da respiração da pupila de um olho (o `pupila_escala`,
/// `pupila_dir`, `pupila_min/max` e `tempo_pupila` do Python, 988–995 e
/// 1281–1297 — A37). Nasce a 1,0x, a crescer, limites 0,5–1,2.
#[derive(Clone, Copy, Debug)]
pub struct EstadoPupila {
    /// Escala atual (0,5–1,2x).
    pub escala: f64,
    /// +1 = a crescer, −1 = a diminuir.
    pub direcao: i32,
    /// Limite de baixo do ciclo atual (sorteado: 0,5–1,0).
    pub minimo: f64,
    /// Limite de cima do ciclo atual (sorteado: 1,0–1,2).
    pub maximo: f64,
    /// Tempo acumulado desde o último passo de 0,1 s.
    pub tempo: f64,
}

impl EstadoPupila {
    pub fn novo() -> Self {
        EstadoPupila {
            escala: 1.0,
            direcao: 1,
            minimo: 0.5,
            maximo: 1.2,
            tempo: 0.0,
        }
    }

    /// Avança a respiração: passo 0,01 a cada 0,1 s. Ao bater no limite,
    /// prende, inverte a direção e sorteia o limite oposto do próximo
    /// ciclo. `novo_min` / `novo_max` são os limites sorteados pelo
    /// chamador (Python: `uniform(0,5, 1,0)` / `uniform(1,0, 1,2)`) —
    /// passam-se os dois porque só no passo se sabe qual vai ser preciso.
    /// `ativo` = `cfg.pupila_respira && modo == overlay`.
    pub fn atualizar(&mut self, dt: f64, ativo: bool, novo_min: f64, novo_max: f64) {
        if !ativo {
            return;
        }
        self.tempo += dt.max(0.0);
        while self.tempo >= 0.1 {
            self.tempo -= 0.1;
            self.escala += 0.01 * self.direcao as f64;
            if self.direcao > 0 && self.escala >= self.maximo {
                self.escala = self.maximo;
                self.direcao = -1;
                self.minimo = novo_min;
            } else if self.direcao < 0 && self.escala <= self.minimo {
                self.escala = self.minimo;
                self.direcao = 1;
                self.maximo = novo_max;
            }
        }
    }
}

/// Atualiza o fade de um olho: passo 0,2 a cada 0,1 s, 5 passos, 0,5 s,
/// SEM clamp (vai a 1,2 / −0,2 no último passo, como o dele).
/// Passo puro (sem estado): `dt` é o tempo ACUMULADO desde o último
/// passo — o chamador acumula (como o `fade_tempo` do Python) e passa o
/// total; os passos consumidos são `floor(dt / 0,1)`. Quem chama por
/// quadro deve usar `EstadoFade::atualizar`, que acumula o resto.
/// `tipo`: `Imediato` = o olho fechou → 0,0 já; `Gradual` = rampa para
/// o `alvo` (desce se `alvo <= 0,005`, sobe senão). Devolve o alfa novo.
pub fn atualizar_fade(alfa_atual: f64, alvo: f64, dt: f64, tipo: TipoFade) -> f64 {
    match tipo {
        TipoFade::Imediato => 0.0,
        TipoFade::Gradual => {
            let passos = (dt / 0.1).floor().max(0.0) as u32;
            let mut alfa = alfa_atual;
            if alvo <= 0.005 {
                // Some devagar; o último passo vai a −0,2 (a guarda
                // `alfa >= 0,0` é a do `while` do Python).
                for _ in 0..passos {
                    if alfa >= 0.0 {
                        alfa -= 0.2;
                    } else {
                        break;
                    }
                }
            } else {
                // Volta devagar; o último passo vai a 1,2.
                for _ in 0..passos {
                    if alfa <= 1.0 {
                        alfa += 0.2;
                    } else {
                        break;
                    }
                }
            }
            alfa
        }
    }
}

/// Média simples (r+g+b)/3 do quadro, 0–1 (a fórmula DELE da luz —
/// Python 1345: `np.mean(quadro / 255)` sobre todos os pixels).
/// Aviso de pouca luz quando < 0,5, só nos 5 s iniciais (ver `contato.rs`
/// para o `brilho_auto`). B11: a 0,40–0,42 (v04) o aviso dispara — e
/// está certo, pela regra dele (ver o cabeçalho do módulo).
pub fn luz_media(quadro: &Quadro) -> f64 {
    let n = quadro.rgb.len() as u64;
    if n == 0 {
        return 0.0;
    }
    let soma: u64 = quadro.rgb.iter().map(|&b| b as u64).sum();
    soma as f64 / n as f64 / 255.0
}

/// Desenha o overlay AR num olho, no quadro de saída (o
/// `_desenhar_overlay` do Python, 1716–1979). `saida` já é uma cópia do
/// quadro; `olho`: 0 = esquerdo, 1 = direito; `forca`: 0–1 (força do
/// contato neste quadro); `alfa`: o fade atual (0–1 — o chamador passa
/// `clip(fade, 0, 1)`, como o Python); `ctx`: o estado entre quadros
/// (rolagem, pupila, calibração, aviso de luz).
///
/// Desenha, NA ORDEM DELE (A12): esclera, íris (com os pixels originais
/// movidos — onde ela saiu fica esclera com a cor do branco amostrada),
/// sombra, delineador, máscara (a composição final, com alfa =
/// `máscara × força × fade`), pupila, glint, lente (a cor clara POR CIMA
/// da íris, no anel — mecanismo dele, §5.1).
///
/// A íris NÃO muda com o `expandEyes`; a esclera/máscara alarga de forma
/// aditiva (constantes de `contato.rs`) quando a íris está no terço de
/// baixo do quadro e `cfg.expandir_baixo`.
#[allow(clippy::too_many_arguments)]
pub fn desenhar_overlay(
    saida: &mut Quadro,
    quadro: &Quadro,
    p: &[Ponto],
    olho: usize,
    forca: f64,
    alfa: f64,
    cfg: &Config,
    ctx: &ContextoOverlay,
) {
    if olho > 1 || p.len() < 478 {
        return;
    }
    if saida.largura != quadro.largura || saida.altura != quadro.altura {
        return;
    }
    let forca = forca.clamp(0.0, 1.0);
    if forca < 0.05 || alfa <= 0.0 {
        return;
    }
    let (a, b, iris_idx, cima_idx, baixo_idx) = OLHOS[olho];
    let (x0, y0, x1, y1) = match caixa_olho(quadro, p[a], p[b], ctx.giro_caixa) {
        Some(c) => c,
        None => return,
    };
    let (w_c, h_c) = ((x1 - x0) as usize, (y1 - y0) as usize);
    if w_c < 8 || h_c < 8 {
        return;
    }
    let altura_quadro = quadro.altura as f64;
    let centro_iris = (p[iris_idx].x as f64, p[iris_idx].y as f64);
    let (alvo, _raio, comp) = alvo_iris(p, OLHOS[olho], cfg, ctx.centro_iris_cal);

    // --- deslocamento da íris: correção do olhar + compensação dele ---
    // (alvo − centro) × força × 1,5, com teto 0,35 larguras de olho (v1.1).
    let mut desloc = (
        (alvo.0 - centro_iris.0) * forca * FATOR_OLHAR,
        (alvo.1 - centro_iris.1) * forca * FATOR_OLHAR,
    );
    let maximo = DESLOC_TETO * comp;
    desloc = limitar_vetor(desloc, maximo);
    // v0.6 (A41) — deslocamento da íris dele, FONTE ÚNICA no Corretor
    // (P1-3): `ctx.desloc_centrado` já traz (dx, dy) com os valores
    // dele — `−(xAxisOffset − 3)` / `−(yAxisOffset − 3)` — calculados
    // por `contato::deslocamento_centrado` (a regra straightFace e o
    // terço 8/9/11 vivem lá). O overlay NÃO calcula o seu próprio
    // deslocamento; aqui só se soma e limita. Antes: o overlay
    // calculava `dx = −rolagem × fator` e `dy = −(terço − 9) × fator`
    // (centrado no terço do meio, não no 3 do contrato).
    if cfg.deslocamento_iris {
        let (dx, dy) = ctx.desloc_centrado;
        desloc = limitar_vetor((desloc.0 + dx, desloc.1 + dy), maximo);
    }
    let centro_desenho = (centro_iris.0 + desloc.0, centro_iris.1 + desloc.1);

    // v0.8 (A67/A45) — expandEyes: íris no terço de baixo + contato.
    let expandir = cfg.expandir_baixo && centro_iris.1 > 2.0 * altura_quadro / 3.0;

    // --- recorte e geometria do olho ---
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
    let r_iris = ((p[iris_idx + 1].x as f64 - p[iris_idx + 3].x as f64).powi(2)
        + (p[iris_idx + 1].y as f64 - p[iris_idx + 3].y as f64).powi(2))
    .sqrt()
    .max(1.0)
        / 2.0;
    let ry = (((p[baixo_idx].x as f64 - p[cima_idx].x as f64).powi(2)
        + (p[baixo_idx].y as f64 - p[cima_idx].y as f64).powi(2))
    .sqrt()
        / 2.0)
        .max(r_iris * 0.9);
    let (cx, cy) = (centro_iris.0 - x0 as f64, centro_iris.1 - y0 as f64);
    let (tx, ty) = (centro_desenho.0 - x0 as f64, centro_desenho.1 - y0 as f64);

    // --- máscara do olho (9 pontos da pálpebra, com borda suave) ---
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
        return;
    }

    // Distâncias à íris original e à íris desenhada, por pixel.
    let mut dist_orig = vec![0.0f32; w_c * h_c];
    let mut dist_alvo = vec![0.0f32; w_c * h_c];
    let mut dentro_iris = 0usize;
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let d_o = (((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt()) as f32;
            let d_a = (((x as f64 - tx).powi(2) + (y as f64 - ty).powi(2)).sqrt()) as f32;
            dist_orig[i] = d_o;
            dist_alvo[i] = d_a;
            if d_o <= (r_iris * 0.7) as f32 {
                dentro_iris += 1;
            }
        }
    }
    if dentro_iris < 5 {
        return;
    }

    // --- amostrar a cor do branco do olho (mediana fora da íris) ---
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

    // --- brilhos (fator_auto = 1,0 sempre; brilho_auto é só o aviso) ---
    let (mut b_iris, mut b_esclera, mut b_pupila) =
        (cfg.brilho_iris, cfg.brilho_esclera, cfg.brilho_pupila);
    // v1.0 (§5) — claro automático em luz fraca: o dele NÃO faz (só
    // avisa) — o nosso vai além dele aqui (RELATORIO_TESTE10.md).
    let claro_auto = cfg.claro_auto_luz_fraca && ctx.aviso_luz_baixa;
    if claro_auto {
        b_iris = 1.5;
        b_esclera = 0.7;
        b_pupila = 0.6;
    }

    let mut desenhado = recorte.clone();
    let r_iris_f = r_iris as f32;

    // --- 1. ESCLERA: o lugar de onde a íris saiu vira esclera ---
    for i in 0..(w_c * h_c) {
        let peso = 1.0 - suavizar_subida(dist_orig[i] as f64 / r_iris.max(1e-6), 0.8, 1.0) as f32;
        if peso > 0.0 {
            for c in 0..3 {
                let alvo_c = (cor_esclera[c] * b_esclera as f32).clamp(0.0, 255.0);
                desenhado[i * 3 + c] =
                    desenhado[i * 3 + c] * (1.0 - peso) + alvo_c * peso;
            }
        }
    }

    // --- 2. ÍRIS: move-se com os pixels originais (textura e cor reais) ---
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let peso_disco =
                1.0 - suavizar_subida(dist_alvo[i] as f64 / r_iris.max(1e-6), 0.8, 1.0) as f32;
            if peso_disco > 0.0 {
                // warpAffine com BORDER_REPLICATE: amostra o recorte em
                // (x − dx, y − dy), bilinear, com a borda replicada.
                let movido = amostrar_bilinear(
                    &recorte,
                    w_c,
                    h_c,
                    x as f64 - desloc.0,
                    y as f64 - desloc.1,
                );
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

    // --- 3. SOMBRA: faixa escura e suave sob a pálpebra de cima ---
    if cfg.sombra {
        // Cor chapada do Python, BGR (40,35,30) → RGB (30,35,40).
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
        // Cor chapada do Python, BGR (30,25,20) → RGB (20,25,30).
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
        // Polilinha aberta (o `cv2.polylines` do Python com
        // isClosed=False não fecha a linha).
        let espessura = (r_iris * 0.12).round() as i32;
        let espessura = espessura.max(1);
        let mut masc_linha = vec![0.0f32; w_c * h_c];
        rasterizar_polelinha_espessa(&mut masc_linha, w_c, h_c, &pts_cima, espessura);
        blur_gaussiano(
            &mut masc_linha,
            w_c,
            h_c,
            (r_iris * 0.15).max(0.8) as f32,
        );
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

    // --- 5. MÁSCARA: é a composição final (ver abaixo) ---
    // (A máscara do olho já limitou todas as camadas através do alfa
    // final; nada a desenhar aqui — a ordem é a dele.)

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

    // --- 7. GLINT: ponto brilhante no alto da íris desenhada ---
    let (gx, gy) = (
        tx - r_iris * 0.3,
        ty - r_iris * 0.35,
    );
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
    // O anel da textura dele é a cor da lente; o centro é a pupila
    // escura. Reconstrução nossa (a textura não foi copiada): mistura
    // da cor do anel só no anel da íris desenhada (0,30–1,00 r, com
    // bordas suaves), pesada pelo disco desenhado, sem tocar no glint
    // nem no centro (pupila). A cor passa pelo slider de brilho da
    // íris, como o sprite dele passa pelo dele.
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
                // Perfil do anel: 0 até 0,30r, sobe até 0,85 a 0,45r,
                // plano até 0,85r, desce a 0 a 1,00r.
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
                    // Só onde o disco da íris foi desenhado.
                    let peso_disco = 1.0
                        - suavizar_subida(dist_alvo[i] as f64 / r_iris.max(1e-6), 0.8, 1.0)
                            as f32;
                    peso *= peso_disco;
                    // Não tingir o glint.
                    let d_glint =
                        ((x as f64 - gx).powi(2) + (y as f64 - gy).powi(2)).sqrt();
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

    // --- composição final com a máscara (camada 5, na ordem dele) ---
    // alfa = máscara × força × fade (o fade multiplica o alfa, A60).
    for y in 0..h_c {
        for x in 0..w_c {
            let i = y * w_c + x;
            let a = (mascara[i] as f64 * forca * alfa).clamp(0.0, 1.0) as f32;
            if a > 0.0 {
                let idx = saida.indice(x as u32 + x0 as u32, y as u32 + y0 as u32);
                for c in 0..3 {
                    let v = recorte[i * 3 + c] * (1.0 - a) + desenhado[i * 3 + c] * a;
                    saida.rgb[idx + c] = v.clamp(0.0, 255.0).round() as u8;
                }
            }
        }
    }
}

/// Desenha o contorno do rosto (oval de 36 pontos do FaceMesh), linha
/// fina verde na saída, ligado por padrão (o `_desenhar_contorno` do
/// Python, A75). O chamador verifica `cfg.contorno_rosto` antes de
/// chamar (a assinatura não recebe o config). Sem antialiasing — o
/// Python usa `LINE_AA`; aqui é Bresenham de 1 px (a diferença é só
/// visual, na borda da linha).
pub fn desenhar_contorno(saida: &mut Quadro, p: &[Ponto]) {
    if p.len() < 478 {
        return;
    }
    let verde = (0u8, 255u8, 0u8);
    for k in 0..CONTORNO_ROSTO.len() {
        let a = p[CONTORNO_ROSTO[k]];
        let b = p[CONTORNO_ROSTO[(k + 1) % CONTORNO_ROSTO.len()]];
        linha_bresenham(
            saida,
            a.x.round() as i32,
            a.y.round() as i32,
            b.x.round() as i32,
            b.y.round() as i32,
            verde,
        );
    }
}

// ---------------------------------------------------------------------------
// Utilidades (espelhos do Python — só leitura)
// ---------------------------------------------------------------------------

/// `0 abaixo de zero, 1 acima de total, suave entre os dois`
/// (o `suavizar_subida` do Python, 548–552).
pub(crate) fn suavizar_subida(x: f64, zero: f64, total: f64) -> f64 {
    let t = ((x - zero) / (total - zero)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Limita um vetor (dx, dy) à norma máxima (o teto do deslocamento).
pub(crate) fn limitar_vetor(v: (f64, f64), maximo: f64) -> (f64, f64) {
    let norma = (v.0 * v.0 + v.1 * v.1).sqrt();
    if norma > maximo && norma > 0.0 {
        (v.0 * maximo / norma, v.1 * maximo / norma)
    } else {
        v
    }
}

/// Retângulo reto da imagem que contém a caixa (inclinada) do olho
/// (o `caixa_olho` do Python, 769–800). Devolve (x0, y0, x1, y1) ou
/// `None` (olho demasiado pequeno). `giro_caixa` em graus (E3).
pub(crate) fn caixa_olho(quadro: &Quadro, canto_a: Ponto, canto_b: Ponto, giro_caixa: f64) -> Option<(i32, i32, i32, i32)> {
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
    Some((x0, y0, x1, y1))
}

/// Diâmetro da íris em pixels (o `diametro_iris` do Python, 680–686):
/// média das duas medidas do MediaPipe.
fn diametro_iris(p: &[Ponto], iris_idx: usize) -> f64 {
    let d1 = ((p[iris_idx + 1].x as f64 - p[iris_idx + 3].x as f64).powi(2)
        + (p[iris_idx + 1].y as f64 - p[iris_idx + 3].y as f64).powi(2))
    .sqrt();
    let d2 = ((p[iris_idx + 2].x as f64 - p[iris_idx + 4].x as f64).powi(2)
        + (p[iris_idx + 2].y as f64 - p[iris_idx + 4].y as f64).powi(2))
    .sqrt();
    (d1 + d2) / 2.0
}

/// Onde a íris deveria estar olhando para a câmera (o `_alvo_iris` do
/// Python, 1645–1666). Devolve (alvo, raio, comp): o alvo em pixels, o
/// raio do globo ocular e a largura do olho.
pub(crate) fn alvo_iris(
    p: &[Ponto],
    olho: (usize, usize, usize, usize, usize),
    cfg: &Config,
    centro_iris_cal: Option<[f64; 2]>,
) -> ((f64, f64), f64, f64) {
    let (a, b, iris_idx, _, _) = olho;
    let canto_a = (p[a].x as f64, p[a].y as f64);
    let canto_b = (p[b].x as f64, p[b].y as f64);
    let eixo = (canto_b.0 - canto_a.0, canto_b.1 - canto_a.1);
    let comp = (eixo.0 * eixo.0 + eixo.1 * eixo.1).sqrt().max(1e-6);
    let ao_longo = (eixo.0 / comp, eixo.1 / comp);
    let para_baixo = (-ao_longo.1, ao_longo.0);
    let meio_olho = ((canto_a.0 + canto_b.0) / 2.0, (canto_a.1 + canto_b.1) / 2.0);
    let raio = diametro_iris(p, iris_idx) * 12.0 / 11.7 / 2.0;
    let alvo = if let Some(cal) = centro_iris_cal {
        (
            meio_olho.0 + ao_longo.0 * (cal[0] * comp) + para_baixo.0 * (cal[1] * comp),
            meio_olho.1 + ao_longo.1 * (cal[0] * comp) + para_baixo.1 * (cal[1] * comp),
        )
    } else {
        let subida = raio * (cfg.camera_acima.to_radians().sin());
        (meio_olho.0 - para_baixo.0 * subida, meio_olho.1 - para_baixo.1 * subida)
    };
    (alvo, raio, comp)
}

/// Máscara do olho: polígono dos 9 pontos da pálpebra (o `_mascara_olho`
/// do Python, 1668–1714 — v0.6, A47), com borda suavizada por blur
/// proporcional ao tamanho do olho. Cai para a elipse da v0.5 se os
/// pontos falharem. `expandir`: o `expandEyes` dele — ADITIVO
/// (+0,25/+0,40 na esclera, +2,0 no offset da máscara; a íris não muda).
#[allow(clippy::too_many_arguments)]
pub(crate) fn mascara_olho(
    p: &[Ponto],
    olho: usize,
    w_c: usize,
    h_c: usize,
    x0: i32,
    y0: i32,
    rx: f64,
    ry: f64,
    meio: (f64, f64),
    ao_longo: (f64, f64),
    para_baixo: (f64, f64),
    r_iris: f64,
    expandir: bool,
    usar_9_pontos: bool,
) -> Vec<f32> {
    if !usar_9_pontos {
        return elipse_mascara(w_c, h_c, meio, ao_longo, para_baixo, rx, ry, r_iris, expandir);
    }
    let cima = PALPEBRAS[olho][0];
    let baixo = PALPEBRAS[olho][1];
    // cima + baixo[1:-1] invertida, sem repetir os cantos.
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(16);
    for &idx in cima.iter() {
        pts.push((p[idx].x as f64 - x0 as f64, p[idx].y as f64 - y0 as f64));
    }
    for &idx in baixo[1..8].iter().rev() {
        pts.push((p[idx].x as f64 - x0 as f64, p[idx].y as f64 - y0 as f64));
    }
    if !pts.iter().all(|&(x, y)| x.is_finite() && y.is_finite()) {
        return elipse_mascara(w_c, h_c, meio, ao_longo, para_baixo, rx, ry, r_iris, expandir);
    }
    if expandir {
        // Aditivo, ao redor do centro do olho: a esclera ganha +0,25
        // em x e +0,40 em y (base ao vivo = r_iris, em pixels); a
        // máscara ganha +2,0 de offset para baixo (a pálpebra de cima
        // desce quando se olha para baixo).
        for pt in pts.iter_mut() {
            let sx = (pt.0 - meio.0).signum();
            let sy = (pt.1 - meio.1).signum();
            pt.0 += sx * EXPANDIR_X * r_iris;
            pt.1 += sy * EXPANDIR_Y * r_iris;
        }
        for pt in pts.iter_mut() {
            pt.1 += EXPANDIR_OFFSET;
        }
    }
    if pts.iter().any(|&(x, y)| {
        x < -5.0 || x > w_c as f64 + 5.0 || y < -5.0 || y > h_c as f64 + 5.0
    }) {
        return elipse_mascara(w_c, h_c, meio, ao_longo, para_baixo, rx, ry, r_iris, expandir);
    }
    let pts_int: Vec<(i32, i32)> = pts
        .iter()
        .map(|&(x, y)| (x.round() as i32, y.round() as i32))
        .collect();
    let mut mascara = vec![0.0f32; w_c * h_c];
    preencher_poligono(&mut mascara, w_c, h_c, &pts_int);
    if mascara.iter().fold(0.0f32, |m, &v| m.max(v)) <= 0.0 {
        return elipse_mascara(w_c, h_c, meio, ao_longo, para_baixo, rx, ry, r_iris, expandir);
    }
    let sigma = (1.5f64).max(r_iris * 0.2) as f32;
    blur_gaussiano(&mut mascara, w_c, h_c, sigma);
    for v in mascara.iter_mut() {
        *v = v.clamp(0.0, 1.0);
    }
    mascara
}

/// Elipse de recurso da máscara (a v0.5): `1 − suavizar_subida(dist,
/// 0,75, 1,0)` no referencial do olho. Com `expandir`, os eixos ganham
/// +0,25/+0,40 × r_iris e o centro desce 2,0 px (o mesmo aditivo).
#[allow(clippy::too_many_arguments)]
fn elipse_mascara(
    w_c: usize,
    h_c: usize,
    meio: (f64, f64),
    ao_longo: (f64, f64),
    para_baixo: (f64, f64),
    rx: f64,
    ry: f64,
    r_iris: f64,
    expandir: bool,
) -> Vec<f32> {
    let (rx_e, ry_e, cy) = if expandir {
        (
            rx + EXPANDIR_X * r_iris,
            ry + EXPANDIR_Y * r_iris,
            meio.1 + EXPANDIR_OFFSET,
        )
    } else {
        (rx, ry, meio.1)
    };
    let mut out = vec![0.0f32; w_c * h_c];
    for y in 0..h_c {
        for x in 0..w_c {
            let rel_x = (x as f64 - meio.0) * ao_longo.0 + (y as f64 - cy) * ao_longo.1;
            let rel_y = (x as f64 - meio.0) * para_baixo.0 + (y as f64 - cy) * para_baixo.1;
            let dist = ((rel_x / rx_e.max(1e-6)).powi(2) + (rel_y / ry_e.max(1e-6)).powi(2)).sqrt();
            out[y * w_c + x] = (1.0 - suavizar_subida(dist, 0.75, 1.0)) as f32;
        }
    }
    out
}

/// Preenche um polígono (scanline, paridade par/ímpar) com 1,0.
/// O `cv2.fillPoly` do Python; os pontos já vêm arredondados.
fn preencher_poligono(buf: &mut [f32], largura: usize, altura: usize, pts: &[(i32, i32)]) {
    if pts.len() < 3 {
        return;
    }
    let min_y = pts.iter().map(|p| p.1).min().unwrap_or(0).max(0);
    let max_y = pts
        .iter()
        .map(|p| p.1)
        .max()
        .unwrap_or(0)
        .min(altura as i32 - 1);
    for y in min_y..=max_y {
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..pts.len() {
            let (x1, y1) = pts[i];
            let (x2, y2) = pts[(i + 1) % pts.len()];
            if (y1 <= y && y2 > y) || (y2 <= y && y1 > y) {
                let t = (y as f32 + 0.5 - y1 as f32) / (y2 as f32 - y1 as f32);
                xs.push(x1 as f32 + t * (x2 as f32 - x1 as f32));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for par in xs.chunks_exact(2) {
            let xa = par[0].ceil() as i32;
            let xb = par[1].floor() as i32;
            for x in xa.max(0)..=xb.min(largura as i32 - 1) {
                buf[y as usize * largura + x as usize] = 1.0;
            }
        }
    }
}

/// Blur gaussiano separável (o `cv2.GaussianBlur` do Python, sigma em
/// pixels). Borda replicada, como o OpenCV (`BORDER_DEFAULT` aqui é
/// aproximado por replicar — a diferença é sub-pixel na borda).
pub(crate) fn blur_gaussiano(buf: &mut [f32], largura: usize, altura: usize, sigma: f32) {
    if sigma <= 0.0 || largura == 0 || altura == 0 {
        return;
    }
    let raio = (sigma * 3.0).ceil() as i32;
    if raio < 1 {
        return;
    }
    let mut kernel: Vec<f32> = Vec::with_capacity((2 * raio + 1) as usize);
    let mut soma = 0.0f32;
    for k in -raio..=raio {
        let v = (-((k * k) as f32) / (2.0 * sigma * sigma)).exp();
        kernel.push(v);
        soma += v;
    }
    if soma <= 0.0 {
        return;
    }
    for v in kernel.iter_mut() {
        *v /= soma;
    }
    let mut tmp = vec![0.0f32; buf.len()];
    for y in 0..altura {
        for x in 0..largura {
            let mut acc = 0.0f32;
            for (ki, k) in (-raio..=raio).enumerate() {
                let xx = (x as i32 + k).clamp(0, largura as i32 - 1) as usize;
                acc += buf[y * largura + xx] * kernel[ki];
            }
            tmp[y * largura + x] = acc;
        }
    }
    for y in 0..altura {
        for x in 0..largura {
            let mut acc = 0.0f32;
            for (ki, k) in (-raio..=raio).enumerate() {
                let yy = (y as i32 + k).clamp(0, altura as i32 - 1) as usize;
                acc += tmp[yy * largura + x] * kernel[ki];
            }
            buf[y * largura + x] = acc;
        }
    }
}

/// Rasteriza uma polilinha aberta com espessura (o `cv2.polylines` do
/// Python, sem fechar) num buffer f32, com 1,0 na linha. A espessura
/// é o diâmetro do carimbo circular ao longo da linha.
pub(crate) fn rasterizar_polelinha_espessa(
    buf: &mut [f32],
    largura: usize,
    altura: usize,
    pts: &[(f64, f64)],
    espessura: i32,
) {
    if pts.len() < 2 {
        return;
    }
    let raio = (espessura as f32 / 2.0).max(0.5);
    for seg in pts.windows(2) {
        let (x0, y0) = seg[0];
        let (x1, y1) = seg[1];
        let dist = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        let passos = (dist.ceil() as i32).max(1);
        for s in 0..=passos {
            let t = s as f64 / passos as f64;
            let cx = x0 + (x1 - x0) * t;
            let cy = y0 + (y1 - y0) * t;
            carimbar_disco(buf, largura, altura, cx, cy, raio);
        }
    }
}

/// Carimba um disco de raio `raio` (centro em float) com 1,0 no buffer.
fn carimbar_disco(buf: &mut [f32], largura: usize, altura: usize, cx: f64, cy: f64, raio: f32) {
    let r = raio.ceil() as i32;
    let x0 = (cx as i32 - r).max(0);
    let x1 = (cx as i32 + r).min(largura as i32 - 1);
    let y0 = (cy as i32 - r).max(0);
    let y1 = (cy as i32 + r).min(altura as i32 - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
            if d <= raio as f64 {
                buf[y as usize * largura + x as usize] = 1.0;
            }
        }
    }
}

/// Linha de Bresenham de 1 px (o `cv2.polylines` com espessura 1 do
/// Python, sem antialiasing). Escreve fora dos limites? Não — corta.
fn linha_bresenham(
    saida: &mut Quadro,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    cor: (u8, u8, u8),
) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut erro = dx + dy;
    let (mut x, mut y) = (x0, y0);
    loop {
        if x >= 0 && y >= 0 && (x as u32) < saida.largura && (y as u32) < saida.altura {
            let idx = saida.indice(x as u32, y as u32);
            saida.rgb[idx] = cor.0;
            saida.rgb[idx + 1] = cor.1;
            saida.rgb[idx + 2] = cor.2;
        }
        if x == x1 && y == y1 {
            break;
        }
        let erro2 = 2 * erro;
        if erro2 >= dy {
            erro += dy;
            x += sx;
        }
        if erro2 <= dx {
            erro += dx;
            y += sy;
        }
    }
}

/// Amostra bilinear com a borda replicada (o `warpAffine` com
/// `BORDER_REPLICATE` do Python). `x, y` em coordenadas do recorte.
pub(crate) fn amostrar_bilinear(recorte: &[f32], largura: usize, altura: usize, x: f64, y: f64) -> [f32; 3] {
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = (x - x0) as f32;
    let fy = (y - y0) as f32;
    let mut out = [0.0f32; 3];
    for (dy, wy) in [(0.0f64, 1.0 - fy), (1.0, fy)] {
        for (dx, wx) in [(0.0f64, 1.0 - fx), (1.0, fx)] {
            let xx = (x0 + dx).clamp(0.0, (largura - 1) as f64) as usize;
            let yy = (y0 + dy).clamp(0.0, (altura - 1) as f64) as usize;
            let idx = (yy * largura + xx) * 3;
            let w = wx * wy;
            for c in 0..3 {
                out[c] += recorte[idx + c] * w;
            }
        }
    }
    out
}

/// Lê o recorte (x0, y0, w, h) do quadro para um buffer f32 RGB.
pub(crate) fn ler_recorte_f32(quadro: &Quadro, x0: i32, y0: i32, w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let src = quadro.indice((x0 as usize + x) as u32, (y0 as usize + y) as u32);
            let dst = (y * w + x) * 3;
            out[dst] = quadro.rgb[src] as f32;
            out[dst + 1] = quadro.rgb[src + 1] as f32;
            out[dst + 2] = quadro.rgb[src + 2] as f32;
        }
    }
    out
}

/// Mediana (o `np.median` do Python: com N par, a média dos dois meios).
/// Ordena o vetor no lugar.
pub(crate) fn mediana(valores: &mut [f32]) -> f32 {
    if valores.is_empty() {
        return 0.0;
    }
    valores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = valores.len();
    if n % 2 == 1 {
        valores[n / 2]
    } else {
        (valores[n / 2 - 1] + valores[n / 2]) / 2.0
    }
}
