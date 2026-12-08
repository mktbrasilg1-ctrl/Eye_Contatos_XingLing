//! Lógica de contato — quando corrigir, quando não corrigir, e para onde.
//!
//! Espelhos no Python (`contato_visual.py`, SOMENTE LEITURA):
//! - `estado_contato_nome` / `proximo_estado_contato` (431–454);
//! - `angulos_cabeca` (631), `rolagem_cabeca` (644), `largura_olho` (662),
//!   `abertura` (674), `diametro_iris` (680), `leitura_olhar` (687);
//! - `Corretor._calibrar` (1113), `_olho_coberto` (1144),
//!   `_sortear_tempo_contato` (1093), `contagem_texto` (1072),
//!   `reiniciar` (949), `comecar_calibracao` (1109).
//! - A métrica do olho aberto DELE (A43) foi reconstruída no experimento
//!   E-V10-1 do v1.0 (`testar_v10.py`, `v4_olho_aberto` — código nosso):
//!   4 objetos `lookingDownwardTracking` nos landmarks 190/133/133/159;
//!   a direção é o vetor 159−133 (olho esquerdo) / 386−263 (direito);
//!   V_4 = ângulo entre essa direção e o "para cima" da imagem − 80°.
//!
//! VALORES DELE (nascem IGUAIS — ver `config.rs`):
//! - **Métrica do olho aberto DELE** (`Quaternion.Angle − 80`, landmarks
//!   190/133/159, fecha > 90°, reabre < 85°, histerese 5°). NÃO usar a
//!   razão de abertura do Python (abre ≥ 0,18 / fecha ≤ 0,10). A Fase 3
//!   mede se ela piora (na v1.0 ela dizia "fechado" em 9–12% dos quadros
//!   com o olho aberto — E-V10-1: 8,7% no v04, 11,6% no v03 — e dizia
//!   "aberto" durante piscadas reais); se piorar, os números vão para o
//!   relatório.
//! - **Rolagem:** trava em ±20°, volta quando volta a ±18° (histerese 2°).
//!   A cabeça NÃO desliga a correção — compensa e avisa (decisão da v0.6).
//! - **straightFace:** |ângulo| < 10° por olho — sem isso, sem compensação.
//! - **Centragem DELE:** `(xAxisOffset − 3)` / `(yAxisOffset − 3)`
//!   (`deslocamento_centrado = true`). A centragem é calculada AQUI
//!   (`deslocamento_centrado`) e passada ao overlay em
//!   `ContextoOverlay.desloc_centrado` — o overlay NÃO calcula o seu
//!   próprio deslocamento (fonte única; ver P1-3 no relatório da P1).
//! - **expandEyes ADITIVO (DELE):** íris no terço de baixo + contato →
//!   esclera +0,25 em x / +0,40 em y, delineador/máscara +2,0 no offset;
//!   **a íris NÃO muda de tamanho**. O `expandir_fator` 1,15 do Python NÃO
//!   existe aqui.
//! - **Temporização DELE:** contato 5–10 s / pausa 3–5 s, sorteados
//!   (`Random.Range(5,11)` e `(3,6)` dele).
//! - **Contagem 5:00 COM o corte:** no zero, o contato desliga à força
//!   (`NoEyeContact`). O botão de contato fica desabilitado durante a
//!   contagem (e a tecla E também — B12).
//!
//! BURACOS QUE ESTA FRENTE RESOLVE (BURACOS_V12.md):
//! - **B3 (DEGRADA):** a contagem saltava 5,11 s num quadro ao religar o
//!   contato porque o `dt` não tinha teto. **O `dt` aqui tem teto de 0,1 s,
//!   sempre** — ver `MaquinaContato::atualizar`.
//! - **B9 (COSMÉTICO):** o aviso "centralize o rosto" ficava ligado em
//!   ~100% dos quadros de 5/7 vídeos. A condição agora tem histerese
//!   (entra acima do limite, só sai abaixo de 80% dele) — ver
//!   `Corretor` em `correcao.rs` (`rosto_fora_centro`).
//! - **B10 (COSMÉTICO):** "rosto pequeno: chegue mais perto" em 100% do
//!   v05 enquanto o warp corrigia 100%. O aviso agora só dispara quando
//!   a correção de facto NÃO aplica (olho pequeno demais para a caixa
//!   existir) — ver `Corretor` em `correcao.rs` (`rosto_pequeno`).
//! - **B12 (COSMÉTICO, parte):** a tecla E não pode ciclar o estado
//!   durante a contagem — o bloqueio vive aqui (`em_contagem()`).
//!
//! DESVIOS DO ESQUELETO (registados no relatório da P1):
//! - `leitura_olhar` perdeu o `cfg` (o Python não o usa) e ganhou o
//!   estado anterior dos olhos (`abertos_antes`), porque a histerese
//!   90°/85° precisa dele; devolve `Option` (o Python devolve `None`
//!   quando nenhum olho tem medida válida).

use crate::config::Config;
use crate::tipos::{EstadoContato, Modo, Ponto};

/// Landmarks dos olhos (índices do FaceMesh, iguais aos do Python).
/// Olho esquerdo: 33 (canto externo), 133 (canto interno), 159 (pálpebra
/// superior), 145 (pálpebra inferior), 468–472 (íris). Olho direito:
/// 263, 362, 386, 374, 473–477. Centro do rosto: 195. Nariz: 4. Queixo: 168.
/// Métrica DELE do olho aberto: landmarks 190/133/159.
pub mod lm {
    pub const CANTO_ESQ_FORA: usize = 33;
    pub const CANTO_ESQ_DENTRO: usize = 133;
    pub const PALPEBRA_ESQ_CIMA: usize = 159;
    pub const PALPEBRA_ESQ_BAIXO: usize = 145;
    pub const CANTO_DIR_FORA: usize = 263;
    pub const CANTO_DIR_DENTRO: usize = 362;
    pub const PALPEBRA_DIR_CIMA: usize = 386;
    pub const PALPEBRA_DIR_BAIXO: usize = 374;
    /// Centros da íris (MediaPipe Iris): 468 (esquerdo), 473 (direito).
    /// Os 4 pontos do contorno seguem por offset +1…+4 (469–472 / 474–477)
    /// — ver `transplante::iris_pontos` (Path A); o código nunca atribui
    /// direcção a cada ponto do contorno, só os usa aos pares (D-01 §3(a)).
    pub const IRIS_ESQ_CENTRO: usize = 468;
    pub const IRIS_DIR_CENTRO: usize = 473;
    /// Landmarks da métrica DELE do olho aberto (190/133/159).
    pub const OLHO_ABERTO_A: usize = 190;
    pub const OLHO_ABERTO_B: usize = 133;
    pub const OLHO_ABERTO_C: usize = 159;
    pub const CENTRO_ROSTO: usize = 195;
    pub const NARIZ: usize = 4;
    pub const QUEIXO: usize = 168;
}

/// Olhos (o `OLHOS` do Python, 237): (canto_a, canto_b, centro_íris,
/// pálpebra_cima, pálpebra_baixo). O eixo a→b aponta sempre para o
/// mesmo lado da imagem (+x), por isso no olho direito a ordem é
/// (362, 263) — canto interno primeiro.
pub const OLHOS: [(usize, usize, usize, usize, usize); 2] =
    [(33, 133, 468, 159, 145), (362, 263, 473, 386, 374)];

/// Ângulos da cabeça em graus: (pitch, yaw, roll).
pub type Angulos = (f64, f64, f64);

/// Trava da rolagem (A34): sai de reto acima de 20°, só volta a reto
/// dentro de 18° (histerese 2°).
pub const ROLAGEM_TRAVA: f64 = 20.0;
pub const ROLAGEM_VOLTA: f64 = 18.0;

/// straightFace (A41): |rolagem| < 10° por olho — sem isso, sem
/// compensação da íris (a posição é a íris real).
pub const CABECA_RETA_LIMITE: f64 = 10.0;

/// Métrica DELE do olho aberto (A43): fecha acima de 90°, reabre
/// abaixo de 85° (histerese 5°). O ângulo devolvido por
/// `abertura_olho_dele` é o θ; V_4 = θ − 80 (V_4 > 10 ⟺ θ > 90°).
pub const OLHO_FECHA_ACIMA: f64 = 90.0;
pub const OLHO_REABRE_ABAIXO: f64 = 85.0;

/// Leitura do olhar num quadro (o `leitura_olhar` do Python).
#[derive(Clone, Copy, Debug, Default)]
pub struct LeituraOlhar {
    /// Para onde a pessoa olha, em graus: (vertical, horizontal).
    pub olhar: (f64, f64),
    /// Ângulos da cabeça: (pitch, yaw, roll).
    pub cabeca: Angulos,
    /// Olhos abertos (métrica DELE, com histerese)?
    pub olhos_abertos: [bool; 2],
    /// Diâmetro da íris em pixels, por olho.
    pub diametro_iris: [f64; 2],
    /// Largura do olho em pixels, por olho.
    pub largura_olho: [f64; 2],
}

/// Gerador pseudoaleatório pequeno (xorshift64*) — o crate não tem
/// `rand` e a transfusão não pode acrescentar dependências sem
/// aprovação. Semente do relógio do sistema; `nova_com_semente` só
/// existe para os testes repetirem a mesma sequência.
pub struct RngSimples {
    estado: u64,
}

impl RngSimples {
    pub fn novo() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e3779b97f4a7c15);
        // Mistura com o pid para dois arranques no mesmo nanossegundo
        // não sortearem igual; garante estado diferente de zero.
        let mut s = nanos ^ ((std::process::id() as u64) << 32) ^ 0x9e3779b97f4a7c15;
        if s == 0 {
            s = 0x2545f4914f6cdd1d;
        }
        RngSimples { estado: s }
    }

    pub fn nova_com_semente(semente: u64) -> Self {
        RngSimples {
            estado: if semente == 0 { 1 } else { semente },
        }
    }

    fn proximo_u64(&mut self) -> u64 {
        // xorshift64*: período 2^64 − 1, bom o bastante para sortear
        // tempos e limites da pupila.
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545f4914f6cdd1d)
    }

    /// Inteiro em [min, max] (inclusivo), como o `randint` do Python.
    pub fn inteiro(&mut self, min: i64, max_inclusivo: i64) -> i64 {
        debug_assert!(min <= max_inclusivo);
        let n = (max_inclusivo - min + 1) as u64;
        min + (self.proximo_u64() % n) as i64
    }

    /// Real em [min, max), como o `uniform` do Python.
    pub fn uniforme(&mut self, min: f64, max: f64) -> f64 {
        let f = (self.proximo_u64() >> 11) as f64 / (1u64 << 53) as f64;
        min + f * (max - min)
    }
}

/// Ângulos da cabeça a partir dos landmarks (o `angulos_cabeca` do Python).
/// Devolve (pitch, yaw, roll) em graus; (0, 0, 0) sem landmarks suficientes.
/// O Python devolve (lado, cima) = (yaw, pitch); aqui junta-se a rolagem.
pub fn angulos_cabeca(p: &[Ponto]) -> Angulos {
    if p.len() < 478 {
        return (0.0, 0.0, 0.0);
    }
    let atraves = (
        (p[454].x - p[234].x) as f64,
        (p[454].y - p[234].y) as f64,
        (p[454].z - p[234].z) as f64,
    );
    let n_at = (atraves.0 * atraves.0 + atraves.1 * atraves.1 + atraves.2 * atraves.2)
        .sqrt()
        + 1e-9;
    let atraves = (atraves.0 / n_at, atraves.1 / n_at, atraves.2 / n_at);
    let mut baixo = (
        (p[152].x - p[10].x) as f64,
        (p[152].y - p[10].y) as f64,
        (p[152].z - p[10].z) as f64,
    );
    let ponto = baixo.0 * atraves.0 + baixo.1 * atraves.1 + baixo.2 * atraves.2;
    baixo = (
        baixo.0 - atraves.0 * ponto,
        baixo.1 - atraves.1 * ponto,
        baixo.2 - atraves.2 * ponto,
    );
    let n_ba = (baixo.0 * baixo.0 + baixo.1 * baixo.1 + baixo.2 * baixo.2).sqrt() + 1e-9;
    let baixo = (baixo.0 / n_ba, baixo.1 / n_ba, baixo.2 / n_ba);
    // frente = −(através × baixo)
    let frente = (
        -(atraves.1 * baixo.2 - atraves.2 * baixo.1),
        -(atraves.2 * baixo.0 - atraves.0 * baixo.2),
        -(atraves.0 * baixo.1 - atraves.1 * baixo.0),
    );
    let lado = frente.0.atan2(-frente.2).to_degrees();
    let cima = (-frente.1).clamp(-1.0, 1.0).asin().to_degrees();
    (cima, lado, rolagem_cabeca(p))
}

/// Rolagem da cabeça em graus (o `rolagem_cabeca` do Python).
/// Ângulo do vetor 168→4 (glabela → ponta do nariz), que aponta para
/// baixo com o rosto reto. Em coordenadas de imagem (y para baixo):
/// reto = 0; positivo = cabeça inclinada para a direita da imagem.
/// É a mesma conta dele (`Atan2(.y, .x) + 90` no Unity, y para cima).
pub fn rolagem_cabeca(p: &[Ponto]) -> f64 {
    if p.len() < 478 {
        return 0.0;
    }
    let dx = (p[lm::NARIZ].x - p[lm::QUEIXO].x) as f64;
    let dy = (p[lm::NARIZ].y - p[lm::QUEIXO].y) as f64;
    if dx.abs() < 1e-6 && dy.abs() < 1e-6 {
        return 0.0;
    }
    dx.atan2(dy).to_degrees()
}

/// Métrica DELE do olho aberto: o ângulo θ em graus entre o vetor
/// pálpebra-cima − canto-interno e o "para cima" da imagem (0, −1).
/// É o V_4 dele sem o −80: fecha > 90°, reabre < 85° (A43).
/// Olho 0 (esquerdo): vetor 159−133. Olho 1 (direito): vetor 386−263.
/// O landmark 190 é posicionado no objeto dele mas NÃO entra na conta
/// do ângulo (A2) — por isso não aparece aqui.
/// Devolve 0,0 sem landmarks suficientes.
pub fn abertura_olho_dele(p: &[Ponto], olho: usize) -> f64 {
    if p.len() < 478 || olho > 1 {
        return 0.0;
    }
    let (_, b, _, cima, _) = OLHOS[olho];
    let vx = (p[cima].x - p[b].x) as f64;
    let vy = (p[cima].y - p[b].y) as f64;
    let n = (vx * vx + vy * vy).sqrt();
    if n < 1e-9 {
        return 0.0;
    }
    // cos θ = v · (0,−1) / |v| = −vy / |v|
    (-vy / n).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Variante 3D da métrica DELE: o mesmo ângulo, mas com o vetor 3D
/// (p[cima] − p[b]) contra o "para cima" (0, −1, 0). O `Quaternion.Angle`
/// dele é 3D; o mapa não diz qual das duas o `Update()` dele usa — a
/// v1.0 mediu a 2D (E-V10-1) e é ela que o `Corretor` usa; a Fase 3
/// mede as duas.
pub fn abertura_olho_dele_3d(p: &[Ponto], olho: usize) -> f64 {
    if p.len() < 478 || olho > 1 {
        return 0.0;
    }
    let (_, b, _, cima, _) = OLHOS[olho];
    let vx = (p[cima].x - p[b].x) as f64;
    let vy = (p[cima].y - p[b].y) as f64;
    let vz = (p[cima].z - p[b].z) as f64;
    let n = (vx * vx + vy * vy + vz * vz).sqrt();
    if n < 1e-9 {
        return 0.0;
    }
    (-vy / n).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Classifica um olho com a histerese DELE (A43): acima de 90° fecha,
/// abaixo de 85° reabre; entre os dois fica como estava.
pub fn classificar_olho_aberto(angulo: f64, aberto_antes: bool) -> bool {
    if angulo > OLHO_FECHA_ACIMA {
        false
    } else if angulo < OLHO_REABRE_ABAIXO {
        true
    } else {
        aberto_antes
    }
}

/// Largura do olho em pixels (o `largura_olho` do Python, por olho).
pub fn largura_olho(p: &[Ponto], olho: usize) -> f64 {
    if p.len() < 478 || olho > 1 {
        return 0.0;
    }
    let (a, b, _, _, _) = OLHOS[olho];
    let dx = (p[b].x - p[a].x) as f64;
    let dy = (p[b].y - p[a].y) as f64;
    (dx * dx + dy * dy).sqrt()
}

/// Diâmetro da íris em pixels (o `diametro_iris` do Python).
pub fn diametro_iris(p: &[Ponto], olho: usize) -> f64 {
    if p.len() < 478 || olho > 1 {
        return 0.0;
    }
    let (_, _, i, _, _) = OLHOS[olho];
    let d1 = {
        let dx = (p[i + 1].x - p[i + 3].x) as f64;
        let dy = (p[i + 1].y - p[i + 3].y) as f64;
        (dx * dx + dy * dy).sqrt()
    };
    let d2 = {
        let dx = (p[i + 2].x - p[i + 4].x) as f64;
        let dy = (p[i + 2].y - p[i + 4].y) as f64;
        (dx * dx + dy * dy).sqrt()
    };
    (d1 + d2) / 2.0
}

/// Leitura completa do olhar (o `leitura_olhar` do Python, 687–728).
/// `abertos_antes` é o estado anterior dos olhos (a histerese 90°/85°
/// precisa dele). Devolve `None` quando nenhum olho tem medida válida
/// (raio ou eixo inválido) — o Python devolve `None` nesse caso e o
/// `corrigir` devolve o quadro como está.
pub fn leitura_olhar(p: &[Ponto], abertos_antes: [bool; 2]) -> Option<LeituraOlhar> {
    if p.len() < 478 {
        return None;
    }
    let mut soma = (0.0, 0.0);
    let mut n = 0usize;
    let mut diametros = [0.0; 2];
    let mut larguras = [0.0; 2];
    for olho in 0..2 {
        let (a, b, i, _, _) = OLHOS[olho];
        let diametro = diametro_iris(p, olho);
        diametros[olho] = diametro;
        larguras[olho] = largura_olho(p, olho);
        let raio = diametro * 12.0 / 11.7; // raio do globo ocular em pixels
        let eixo = (
            (p[b].x - p[a].x) as f64,
            (p[b].y - p[a].y) as f64,
        );
        let comp = (eixo.0 * eixo.0 + eixo.1 * eixo.1).sqrt();
        if raio < 1.0 || comp < 1e-3 {
            continue;
        }
        let ao_longo = (eixo.0 / comp, eixo.1 / comp);
        let para_baixo = (-ao_longo.1, ao_longo.0);
        let d = (
            p[i].x as f64 - (p[a].x as f64 + p[b].x as f64) / 2.0,
            p[i].y as f64 - (p[a].y as f64 + p[b].y as f64) / 2.0,
        );
        let graus = |v: f64| (v / raio).clamp(-1.0, 1.0).asin().to_degrees();
        soma.0 += graus(-(d.0 * para_baixo.0 + d.1 * para_baixo.1));
        soma.1 += graus(d.0 * ao_longo.0 + d.1 * ao_longo.1);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let (cima, lado, rolagem) = angulos_cabeca(p);
    let mut abertos = [false; 2];
    for olho in 0..2 {
        abertos[olho] = classificar_olho_aberto(abertura_olho_dele(p, olho), abertos_antes[olho]);
    }
    Some(LeituraOlhar {
        olhar: (soma.0 / n as f64 + cima, soma.1 / n as f64 + lado),
        cabeca: (cima, lado, rolagem),
        olhos_abertos: abertos,
        diametro_iris: diametros,
        largura_olho: larguras,
    })
}

/// Distância do landmark 195 ao centro do quadro, em pixels (a
/// `mensagem_centro` do Python; o `distanceBuffer = 15` dele, cujo
/// equivalente calibrado é `centro_limite_px` = 60 px a 640).
pub fn distancia_centro(p: &[Ponto], largura: u32, altura: u32) -> f64 {
    if p.len() < 478 {
        return 0.0;
    }
    let dx = p[lm::CENTRO_ROSTO].x as f64 - largura as f64 / 2.0;
    let dy = p[lm::CENTRO_ROSTO].y as f64 - altura as f64 / 2.0;
    (dx * dx + dy * dy).sqrt()
}

/// A íris deste olho está no terço de baixo do quadro?
fn iris_no_terco_baixo(p: &[Ponto], olho: usize, altura: u32) -> bool {
    if p.len() < 478 || olho > 1 {
        return false;
    }
    let (_, _, i, _, _) = OLHOS[olho];
    p[i].y as f64 > 2.0 * altura as f64 / 3.0
}

/// Condição do `expandEyes` DELE: íris no terço de baixo + contato ligado.
/// O EFEITO é aditivo (ver as constantes abaixo) e vive no `overlay.rs`.
/// Vale para o quadro (qualquer dos olhos no terço de baixo); o
/// `Corretor` aplica a mesma condição por olho.
pub fn deve_expandir(p: &[Ponto], altura: u32, contato_ligado: bool) -> bool {
    contato_ligado && (iris_no_terco_baixo(p, 0, altura) || iris_no_terco_baixo(p, 1, altura))
}

/// Constantes ADITIVAS do `expandEyes` DELE (auditoria v2, §5.2):
/// a esclera ganha +0,25 em x e +0,40 em y; delineador e máscara ganham
/// +2,0 no offset; a íris NÃO muda de tamanho.
pub const EXPANDIR_X: f64 = 0.25;
pub const EXPANDIR_Y: f64 = 0.40;
pub const EXPANDIR_OFFSET: f64 = 2.0;

/// Deslocamento centrado da íris DELE (A41, `ScaleAndPosition`) — FONTE
/// ÚNICA da centragem: o `Corretor` calcula-o por olho e passa-o ao
/// overlay em `ContextoOverlay.desloc_centrado`; o overlay NÃO calcula
/// o seu próprio deslocamento (P1-3).
///
/// - `xAxisOffset = rolagem × 0,25`; `yAxisOffset` = 8/9/11 por terço da
///   tela (cima/meio/baixo, pela altura da íris).
/// - Centrado em 3: `dx = −(xAxisOffset − 3)`, `dy = −(yAxisOffset − 3)` —
///   na escala que o overlay/Python v1.2 já usavam: o `dx` herda a escala
///   de `dx = −rolagem × fator` (1 unidade de xAxisOffset = 1 px, por
///   isso o −3 vale 3 px); o `dy` herda a de `dy = −terço × fator`
///   (1 unidade de yAxisOffset = `fator` px, por isso o −3 vale
///   `3 × fator` px). A escala Unity→px exata NÃO está na inspeção —
///   a Fase 3 mede as duas leituras (terço−9 vs offset−3).
/// - Com a cabeça reta (`regra_cabeca_reta` e |rolagem| < 10°) a posição
///   é a íris real: (0, 0) — a regra `straightFace` dele.
/// - Com `deslocamento_centrado = false`, volta o cru do Python v1.2
///   (`dx = −rolagem × fator`, `dy = −terço × fator`).
/// `fator` é `cfg.overlay_desloc_fator` (0,25, o dele).
pub fn deslocamento_centrado(rolagem: f64, y_iris: f64, altura: u32, cfg: &Config) -> (f64, f64) {
    if cfg.regra_cabeca_reta && rolagem.abs() < CABECA_RETA_LIMITE {
        return (0.0, 0.0);
    }
    let fator = cfg.overlay_desloc_fator;
    let terco = if y_iris < altura as f64 / 3.0 {
        8.0
    } else if y_iris < 2.0 * altura as f64 / 3.0 {
        9.0
    } else {
        11.0
    };
    if cfg.deslocamento_centrado {
        // −(xAxisOffset − 3) com xAxisOffset = rolagem × fator;
        // −(yAxisOffset − 3) × fator.
        (3.0 - rolagem * fator, -(terco - 3.0) * fator)
    } else {
        (-rolagem * fator, -terco * fator)
    }
}

/// Máquina de estados do contato + temporização + contagem 5:00.
/// Junta o `temporizar` do Python, os 3 estados (Semi/No/Full) e o
/// `countdownTime = 300` dele.
///
/// O temporizador (ciclo contato/pausa) só corre no modo overlay — como
/// no Python, onde o bloco do temporizador só existe com
/// `modo == "overlay"` — e no modo transplante (Path A, D-07, que herda
/// o temporizador). Em warp/geometric o Semi comporta-se como o
/// Completo (contato sempre); a diferença Semi/Completo só existe no
/// overlay e no transplante. O olho aberto NÃO trava a máquina: a piscada é tratada
/// dentro do `Corretor` (fade a zero na hora, alvo a zero por olho),
/// como no Python; a máquina só precisa dos olhos abertos para
/// começar a contagem no primeiro rosto.
pub struct MaquinaContato {
    /// Estado atual (nasce Semi, como o dele).
    pub estado: EstadoContato,
    /// A contagem de 5:00 está a correr?
    pub contagem_ativa: bool,
    /// Segundos que restam na contagem.
    pub contagem_restante: f64,
    /// Fase atual do ciclo: true = em contato, false = em pausa.
    em_contato: bool,
    /// Segundos decorridos na fase atual.
    tempo_fase: f64,
    /// Duração sorteada da fase atual (5–10 s contato / 3–5 s pausa).
    limite_fase: f64,
    /// Sorteios do ciclo e dos limites da pupila (o `rng` do Python).
    rng: RngSimples,
}

impl MaquinaContato {
    pub fn nova(cfg: &Config) -> Self {
        let mut rng = RngSimples::novo();
        let limite_fase = sortear_limite(&mut rng, cfg, true);
        MaquinaContato {
            estado: cfg.estado_contato,
            contagem_ativa: false,
            contagem_restante: cfg.contagem_segundos.max(0.0),
            em_contato: true,
            tempo_fase: 0.0,
            limite_fase,
            rng,
        }
    }

    /// Avança a máquina um quadro. `dt` é o tempo desde o quadro anterior
    /// em segundos — **COM TETO DE 0,1 s (B3)**: nunca deixar o `dt`
    /// saltar segundos inteiros na contagem.
    /// `olhos_abertos` é a medida real do `Corretor` (os dois olhos
    /// abertos, métrica DELE) — só serve para começar a contagem no
    /// primeiro rosto. Devolve `true` quando o contato está ligado
    /// neste quadro (a fase do ciclo; a piscada não desliga a máquina).
    pub fn atualizar(&mut self, cfg: &Config, dt: f64, olhos_abertos: bool) -> bool {
        let dt = dt.clamp(0.0, 0.1); // B3: teto de 0,1 s, sempre.
        // Contagem 5:00: começa no primeiro rosto (como o Python, que
        // a começa com o primeiro rosto) e corre pelo relógio — como a
        // dele, que começa no arranque do programa (`SpawnLens`).
        if !self.contagem_ativa && olhos_abertos {
            self.contagem_ativa = true;
            self.contagem_restante = cfg.contagem_segundos.max(0.0);
        }
        // B3 (consolidação Fase 3): com o contato desligado
        // (estado Nao) a contagem fica PARADA — como no Python, onde
        // o visor congelava (299,019 -> 299,011 em 5 s off). O
        // decremento só corre quando o contato está ligado; ao
        // religar, retoma de onde parou.
        if self.contagem_ativa
            && self.contagem_restante > 0.0
            && self.estado != EstadoContato::Nao
        {
            self.contagem_restante = (self.contagem_restante - dt).max(0.0);
        }
        if self.estado == EstadoContato::Nao {
            self.em_contato = false;
            return false;
        }
        if self.estado == EstadoContato::Completo {
            self.em_contato = true;
            return true;
        }
        // Semi: o ciclo só existe no overlay (Python) e no transplante
        // (Path A, D-07 — o transplante herda o temporizador do overlay)
        // e só com o temporizador ligado; fora disso o contato fica
        // sempre ligado.
        if !(cfg.temporizar_contato
            && matches!(cfg.modo, Modo::Overlay | Modo::TransplanteIris))
        {
            self.em_contato = true;
            self.tempo_fase = 0.0;
            self.limite_fase = sortear_limite(&mut self.rng, cfg, true);
            return true;
        }
        self.tempo_fase += dt;
        if self.tempo_fase >= self.limite_fase {
            self.tempo_fase = 0.0;
            self.em_contato = !self.em_contato;
            self.limite_fase = sortear_limite(&mut self.rng, cfg, self.em_contato);
        }
        self.em_contato
    }

    /// A contagem está a correr? (Durante ela, o botão de contato, o
    /// checkbox G e as teclas E/G ficam desabilitados — B12.)
    pub fn em_contagem(&self) -> bool {
        self.contagem_ativa
    }

    /// Texto da contagem no formato MM:SS (o `contagem_texto` do Python).
    pub fn contagem_texto(&self) -> String {
        let resto = self.contagem_restante.max(0.0);
        format!("{:02}:{:02}", (resto / 60.0) as u32, (resto % 60.0) as u32)
    }

    /// Cicla o estado Semi → Completo → Não → Semi (a ordem é nossa; a
    /// inspeção mapeou os 3 estados, não a ordem do botão dele).
    /// Ao mudar, a fase recomeça (tempo a zero, limite sorteado de novo).
    pub fn ciclar_estado(&mut self) {
        self.estado = match self.estado {
            EstadoContato::Semi => EstadoContato::Completo,
            EstadoContato::Completo => EstadoContato::Nao,
            EstadoContato::Nao => EstadoContato::Semi,
        };
        self.tempo_fase = 0.0;
        self.em_contato = self.estado != EstadoContato::Nao;
        // Limite sorteado de novo (o aleatório é o padrão; se o
        // `temporizar_aleatorio` estiver desligado, o próximo
        // `atualizar` repõe o valor fixo do config ao virar a fase).
        self.limite_fase = if self.em_contato {
            self.rng.inteiro(5, 10) as f64
        } else {
            self.rng.inteiro(3, 5) as f64
        };
    }

    /// Desliga o contato à força (o corte da contagem no zero).
    pub fn desligar_forcado(&mut self) {
        self.estado = EstadoContato::Nao;
        self.em_contato = false;
        self.tempo_fase = 0.0;
    }
}

/// Duração da fase atual, como o dele (A39): contato `Random.Range(5,11)`
/// = 5–10 s; pausa `Random.Range(3,6)` = 3–5 s. Com
/// `temporizar_aleatorio` desligado, usa os valores fixos do config
/// (4,0/1,2 s da v0.5).
fn sortear_limite(rng: &mut RngSimples, cfg: &Config, em_contato: bool) -> f64 {
    if !cfg.temporizar_aleatorio {
        return if em_contato {
            cfg.tempo_contato
        } else {
            cfg.tempo_pausa
        };
    }
    if em_contato {
        rng.inteiro(5, 10) as f64
    } else {
        rng.inteiro(3, 5) as f64
    }
}
