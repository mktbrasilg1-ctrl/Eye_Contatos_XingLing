//! Configuração do programa — os valores padrão são os DELE (AICONTACT)
//! onde a auditoria dizia DIFERENTE, e os do Python v1.2 no resto.
//! Arquivo: `config.json` ao lado do executável (mesmo formato do Python:
//! chaves que faltam usam o padrão daqui).
//!
//! Os 8 DIFERENTE da auditoria v2 (AUDITORIA_PARIDADE_V2.md) NASCEM IGUAIS
//! no Rust, com os valores exatos dele — e são medidos na Fase 3; se algum
//! piorar o resultado medido, os números vão para o relatório para o Silvio
//! decidir (mesma regra da v1.3, RELATORIO_TESTE13.md §4.4):
//! 1. Métrica do olho aberto DELE (`Quaternion.Angle − 80`, landmarks
//!    190/133/159, fecha > 90°, reabre < 85°) — implementada em `contato.rs`.
//!    (Na v1.0 ela NÃO foi adotada: diz "fechado" em 9–12% dos quadros com
//!    o olho aberto. Aqui ela nasce igual por ordem; a Fase 3 mede.)
//! 2. Centragem dos offsets DELE (`(xAxisOffset − 3)` / `(yAxisOffset − 3)`)
//!    — `deslocamento_centrado = true` aqui (no Python era `false`/cru).
//! 3. RGB exatos das lentes DELE (anel marrom #B46323, verde #B0B88F,
//!    azul #B1C2D2, cinza #9CACAF) E o mecanismo dele (cor clara desenhada
//!    POR CIMA da íris, não tint escuro multiplicativo) — em `overlay.rs`.
//! 4. Resoluções DELE (Low 2 MP / Medium 3 MP / High 4 MP) — `resolucao`
//!    usa os valores de `megaPixels` da cena dele; o padrão continua
//!    640x480 (escolha nossa para o Xeon — 1080p já passa de 33 ms em luz
//!    fraca, E-V10-4).
//! 5. Gravação 1920x990 @30 POR PADRÃO (`gravacao_1920 = true` aqui; no
//!    Python era `false` porque o loop estourou o p90 na v1.1 — a Fase 3
//!    mede no Rust).
//! 6–8. Embalagem dos modelos (3 TFLite separados dele vs 1 bundle nosso):
//!    FICA O BUNDLE — o crate `mediapipe` 0.1.0 (provado na Fase 1) SÓ
//!    aceita o bundle `face_landmarker.task`; separar os modelos exigiria
//!    reimplementar o grafo inteiro (rota tract, NÃO provada). O bundle
//!    contém os mesmos modelos dele (o detector de curto alcance dentro
//!    dele tem 229.746 B vs 222.634 B dele). Decisão documentada, não
//!    esquecida — ver `deteccao.rs` e o relatório final da Fase 2.
//! Bônus (secundário DIFERENTE da auditoria v2, §5.2): `expandEyes` é
//! ADITIVO como o dele (+0,25 em x / +0,40 em y na escala da esclera,
//! +2,0 no offset do delineador/máscara; a íris NÃO muda de tamanho) —
//! o `expandir_fator` 1,15 do Python NÃO existe aqui; as constantes estão
//! em `contato.rs`.

use crate::tipos::{EstadoContato, Fonte, Lente, Modo, Resolucao};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Nome do arquivo de configuração (ao lado do executável).
pub const ARQ_CONFIG: &str = "config.json";

/// Toda a configuração do programa. `#[serde(default)]` em tudo: um
/// `config.json` antigo ou incompleto continua valendo, e o que faltar
/// usa o padrão daqui (igual ao `carregar_config` do Python).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    // --- núcleo (v0.3–v0.4, base Broadcast) ---
    /// Força da correção, 0 a 1.
    pub forca: f64,
    /// Sem calibrar: a câmera está tantos graus acima da tela.
    pub camera_acima: f64,
    /// [cima, direita] medido com a calibração, ou `None`.
    pub calibrado: Option<[f64; 2]>,
    /// Centro da íris quando olha para a lente ([ao_longo, para_baixo]
    /// em fração da largura do olho) — o `centro_iris_cal` do Python:
    /// gravado no `config.json` quando a calibração termina e
    /// restaurado ao arranque. `None` = só da sessão. (M-ligação: a
    /// chave existe e o apagar limpa-a; o restaurar/gravar do valor
    /// real precisa de um getter na P1 — ver o relatório.)
    pub centro_iris_cal: Option<[f64; 2]>,
    /// Até "total" graus corrige 100%; a partir de "zero" não corrige nada.
    pub vertical_total: f64,
    pub vertical_zero: f64,
    pub lado_total: f64,
    pub lado_zero: f64,
    /// Trava da cabeça separada em pitch e yaw.
    pub cabeca_cima_total: f64,
    pub cabeca_cima_zero: f64,
    pub cabeca_lado_total: f64,
    pub cabeca_lado_zero: f64,
    /// Modo de correção.
    pub modo: Modo,
    /// Proteger o reflexo da íris ao corrigir.
    pub proteger_reflexo: bool,
    /// Guarda contra mão/cabelo no olho (heurística).
    pub oclusao: bool,
    /// Fração de pele na caixa do olho para considerar coberto.
    pub oclusao_limiar: f64,
    /// Quadros seguidos cobertos até desligar.
    pub oclusao_quadros: u32,
    /// Exigir também íris inválida/muito pequena.
    pub oclusao_dois_sinais: bool,
    /// Íris/largura do olho abaixo disto = inválida.
    pub oclusao_iris_min: f64,
    /// Quadros sem rodar o detector (0 = todo quadro).
    pub pular: u32,
    /// Ajusta "pular" sozinho se ficar lento.
    pub auto_pular: bool,
    /// Pula a inferência do warp quando o giro quase não mudou.
    pub reusar_mapa: bool,
    /// Graus de mudança no giro até reutilizar o mapa de fluxo.
    pub reusar_mapa_giro: f64,
    /// Girar a caixa do olho pelo yaw da cabeça.
    pub compensar_pose: bool,
    /// Compensar 50% do yaw primeiro.
    pub compensar_pose_fracao: f64,
    /// Olho abaixo disto (num quadro de 640) = rosto pequeno.
    pub olho_min_px: f64,
    /// Mudança na força até reutilizar o mapa.
    pub reusar_mapa_forca: f64,

    // --- base AICONTACT (v0.5–v0.6) ---
    /// Brilhos padrão DELE (PlayerPrefs): íris 0,5 / esclera 1,0 / pupila 0,5.
    pub brilho_iris: f64,
    pub brilho_pupila: f64,
    pub brilho_esclera: f64,
    /// Só aviso de pouca luz (não ajusta nada; fator_auto = 1,0 sempre).
    pub brilho_auto: bool,
    /// Faz e desfaz o contato (só no overlay).
    pub temporizar_contato: bool,
    /// Segundos olhando para a câmera (se aleatório desligado).
    pub tempo_contato: f64,
    /// Segundos de pausa entre contatos (se aleatório desligado).
    pub tempo_pausa: f64,
    /// Desenha o overlay quando o warp não aplica.
    pub overlay_plano_b: bool,
    /// Contato 5–10 s / pausa 3–5 s, sorteados (o dele).
    pub temporizar_aleatorio: bool,
    /// Pupila 0,5–1,2x, passo 0,01/0,1 s.
    pub pupila_respira: bool,
    /// xAxisOffset = ângulo × 0,25; yAxisOffset 8/9/11 por terço da tela.
    pub deslocamento_iris: bool,
    /// Máscara pelos 9 landmarks da pálpebra.
    pub mascara_9_pontos: bool,
    /// "" = 640x480 padrão; baixa/média/alta = filtros dele.
    pub resolucao: Resolucao,

    // --- v0.8 (A4/A67) ---
    /// Lente padrão DELE: LENS_NUMBER 1 (marrom).
    pub cor_iris: Lente,
    /// Prévia metade real / metade com efeito.
    pub tela_dividida: bool,
    /// Avisa "centralize o rosto" (landmark 195 ao centro).
    pub mensagem_centro: bool,
    /// Distância do landmark 195 ao centro (num quadro de 640) até
    /// avisar. Equivalente calibrado do `distanceBuffer = 15` dele (a
    /// escala exata em unidades do Unity não está no pacote — o
    /// DESCONHECIDO que resta; só o teste ao vivo fecha).
    pub centro_limite_px: f64,
    /// Íris no terço de baixo + contato → o olho desenhado alarga.
    pub expandir_baixo: bool,
    /// Fonte de quadros, como no Python: "webcam" ou "arquivo".
    /// (O índice da webcam fica em `camera`; o caminho do vídeo em
    /// `arquivo_video`. `fonte_enum()` junta os três num `Fonte`.)
    pub fonte: String,
    /// Índice da webcam (botões na janela, como os dele).
    pub camera: u32,
    /// Caminho do vídeo quando a fonte é arquivo.
    pub arquivo_video: String,

    // --- v0.9 (A5/A72–A75) ---
    /// Desenha o contorno do rosto na saída, ligado por padrão como no
    /// build PayPal dele.
    pub contorno_rosto: bool,
    /// Contagem regressiva de 5:00 (300 s); no zero o contato forçado
    /// desliga — vem junto, como o dele (decisão do Silvio).
    pub contagem_segundos: f64,
    /// Detectar num quadro menor (metade) — candidato, False.
    pub detectar_reduzido: bool,
    /// Escala do quadro da detecção (0,5 = metade).
    pub detectar_escala: f64,

    // --- v1.0 (auditoria de parâmetros) ---
    /// Com a cabeça reta (|rolagem| < 10°) a posição da íris desenhada é
    /// a íris real — a compensação dx/dy não se aplica.
    pub regra_cabeca_reta: bool,
    /// DELE (nascido IGUAL): `true` = offsets centrados em 3
    /// (`(xAxisOffset − 3)` / `(yAxisOffset − 3)`).
    pub deslocamento_centrado: bool,
    /// Linha do delineador na pálpebra de cima.
    pub delineador: bool,
    /// Sombra suave sob a pálpebra de cima.
    pub sombra: bool,
    /// Fator da compensação da íris no overlay (0,25 = o dele).
    pub overlay_desloc_fator: f64,
    /// No modo overlay, com a cabeça além da trava, desenhar o overlay
    /// a 0,7 como o plano B.
    pub overlay_perfil: bool,
    /// Em luz fraca, o overlay usa sozinho o brilho "claro" (o dele NÃO
    /// faz — o nosso vai além dele aqui; decisão registrada no
    /// RELATORIO_TESTE10.md).
    pub claro_auto_luz_fraca: bool,
    /// DELE (nascido IGUAL): gravar em 1920x990 como ele (upscale com
    /// letterbox). A Fase 3 mede se o p90 aguenta.
    pub gravacao_1920: bool,
    /// Backend da câmera virtual ("auto" | "obs" | "unitycapture").
    pub camera_virtual_backend: String,
    /// Nome amigável do dispositivo virtual, ou `None`.
    pub camera_virtual_nome: Option<String>,

    /// Estado do contato (Semi/No/Full) — nasce Semi, como o dele.
    pub estado_contato: EstadoContato,

    // --- v1.1 (Path A — transplante de íris, REDESENHO_FASE1 §4.2) ---
    /// Fonte de amostragem da textura da íris: `"nativo"` (D-01, o
    /// quadro nativo + landmarks nativos, por referência) ou
    /// `"trabalho"` (fallback: amostra do quadro de trabalho 640×480).
    pub transplante_fonte: String,
    /// Largura do halo do feather, gama 2–6, padrão 3 (o
    /// `EyeSizeSensitivity` mapeado, §2.2; clamp −1→3, <2→2, >6→6).
    pub transplante_sensibilidade: i32,
    /// One Euro sobre centro + raio da íris (§3(h)).
    pub transplante_one_euro: bool,
    /// Correspondência de cor da íris transplantada com a de origem
    /// (ganho RGB por canal sobre o disco, §3(i)).
    pub transplante_cor_match: bool,
    /// Quadro dador de referência — v2, por defeito desligado (D-11).
    /// A v1 usa só a íris do quadro actual; este campo existe já para
    /// a v2 não mudar o formato do `config.json`.
    pub transplante_doador: bool,
    /// G7 — piso do raio da íris (px, no quadro de trabalho): abaixo
    /// disto o olho passa o original. Padrão 4,0 (o
    /// `IRIS_RAIO_MIN_PX` do desenho, §3(g), calibrado na Fase 3 —
    /// era 6,0; ver `RELATORIO_FASE3_MEDICAO.md`).
    pub transplante_raio_min_px: f64,
    /// G2 — desacordo máximo entre os dois diâmetros da íris (fração
    /// da média): acima disto o olho passa o original. Padrão 0,40 (o
    /// `IRIS_DIAM_DESACORDO_MAX` do desenho, §3(g), calibrado na
    /// Fase 3 — era 0,25; ver `RELATORIO_FASE3_MEDICAO.md`).
    pub transplante_diam_desacordo_max: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            forca: 0.7,
            camera_acima: 10.0,
            calibrado: None,
            centro_iris_cal: None,
            vertical_total: 20.0,
            vertical_zero: 30.0,
            lado_total: 20.0,
            lado_zero: 30.0,
            cabeca_cima_total: 15.0,
            cabeca_cima_zero: 25.0,
            cabeca_lado_total: 25.0,
            cabeca_lado_zero: 30.0,
            modo: Modo::Warp,
            proteger_reflexo: true,
            oclusao: true,
            oclusao_limiar: 0.65,
            oclusao_quadros: 4,
            oclusao_dois_sinais: true,
            oclusao_iris_min: 0.20,
            pular: 1,
            auto_pular: true,
            reusar_mapa: true,
            reusar_mapa_giro: 2.0,
            compensar_pose: true,
            compensar_pose_fracao: 0.5,
            olho_min_px: 18.0,
            reusar_mapa_forca: 0.05,
            brilho_iris: 0.5,
            brilho_pupila: 0.5,
            brilho_esclera: 1.0,
            brilho_auto: true,
            temporizar_contato: true,
            tempo_contato: 4.0,
            tempo_pausa: 1.2,
            overlay_plano_b: true,
            temporizar_aleatorio: true,
            pupila_respira: true,
            deslocamento_iris: true,
            mascara_9_pontos: true,
            resolucao: Resolucao::Nenhum,
            cor_iris: Lente::Marrom,
            tela_dividida: false,
            mensagem_centro: true,
            centro_limite_px: 60.0,
            expandir_baixo: true,
            fonte: "webcam".to_string(),
            camera: 0,
            arquivo_video: String::new(),
            contorno_rosto: true,
            contagem_segundos: 300.0,
            detectar_reduzido: false,
            detectar_escala: 0.5,
            regra_cabeca_reta: true,
            deslocamento_centrado: true,
            delineador: true,
            sombra: true,
            overlay_desloc_fator: 0.25,
            // Decisão do Silvio ~23:31 (2026-12-05): o plano B CONTINUA
            // a agir de perfil — nada se retira. `overlay_perfil` ON
            // por defeito, por consistência com o plano B (que já é
            // `true`): no modo overlay, de perfil, desenha-se a 0,7
            // como o plano B faz no warp/geométrico. Antes era `false`
            // (v1.0: "para medir e, se ficar errado, voltar para
            // False") — medido na bateria pós-fix: v03 0,0%, v07 2,6%.
            overlay_perfil: true,
            claro_auto_luz_fraca: true,
            gravacao_1920: true,
            camera_virtual_backend: "auto".to_string(),
            camera_virtual_nome: None,
            estado_contato: EstadoContato::Semi,
            transplante_fonte: "nativo".to_string(),
            transplante_sensibilidade: 3,
            transplante_one_euro: true,
            transplante_cor_match: true,
            transplante_doador: false,
            transplante_raio_min_px: 4.0,
            transplante_diam_desacordo_max: 0.40,
        }
    }
}

impl Config {
    /// Junta `fonte` + `camera` + `arquivo_video` num `Fonte`.
    pub fn fonte_enum(&self) -> Fonte {
        if self.fonte == "arquivo" {
            Fonte::Arquivo(self.arquivo_video.clone())
        } else {
            Fonte::Webcam(self.camera)
        }
    }

    /// Carrega `config.json` se existir; o que faltar usa o padrão.
    /// Se o modo for inválido, volta para `warp` (como o Python).
    pub fn carregar() -> Self {
        let mut cfg = Config::default();
        if let Ok(texto) = std::fs::read_to_string(ARQ_CONFIG) {
            if let Ok(lido) = serde_json::from_str::<Config>(&texto) {
                cfg = lido;
            }
        }
        if !matches!(
            cfg.modo,
            Modo::Warp
                | Modo::Geometrico
                | Modo::Overlay
                | Modo::TransplanteIris
                | Modo::Desligado
        ) {
            cfg.modo = Modo::Warp;
        }
        cfg
    }

    /// Salva a configuração em `config.json`.
    pub fn salvar(&self) -> Result<(), Box<dyn std::error::Error>> {
        let texto = serde_json::to_string_pretty(self)?;
        std::fs::write(ARQ_CONFIG, texto)?;
        Ok(())
    }

    /// Caminho do modelo do rosto (o bundle, igual ao do Python).
    /// O bundle fica em `modelos/face_landmarker.task` ao lado do programa;
    /// se não existir, procura no caminho do teste-02 (só para os testes
    /// da Fase 3 neste servidor — no PC do Tony o modelo vem junto).
    pub fn caminho_modelo() -> PathBuf {
        let local = PathBuf::from("modelos/face_landmarker.task");
        if local.exists() {
            return local;
        }
        PathBuf::from(
            "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task",
        )
    }

    /// Caminho do modelo de warp (`warp.onnx`), mesma regra do modelo.
    pub fn caminho_warp() -> PathBuf {
        let local = PathBuf::from("modelos/warp.onnx");
        if local.exists() {
            return local;
        }
        PathBuf::from("/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/warp.onnx")
    }
}
