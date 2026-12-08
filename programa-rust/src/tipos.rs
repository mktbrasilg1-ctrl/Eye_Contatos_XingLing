//! Tipos partilhados por todos os módulos. Estes tipos SÃO o contrato:
//! nenhuma frente muda a assinatura deles sem avisar o coordenador.
//!
//! Convenções (iguais às do Python e às da prova da Fase 1):
//! - Quadros são RGB, linha a linha, 3 bytes por pixel (`rgb24`).
//! - Landmarks são `Ponto` em PIXELS: (x * largura, y * altura, z * largura),
//!   a mesma conversão do Python (`achar`) e da prova (`poc/`).
//! - Timestamps de vídeo são milissegundos desde o início do vídeo,
//!   SEMPRE crescentes para o mesmo detector (a prova falhou quando o
//!   relógio reiniciou em 0 no vídeo seguinte — detector novo por vídeo).

use serde::{Deserialize, Serialize};

/// Um landmark em pixels (x, y, z). O `z` é a profundidade relativa,
/// já multiplicada pela largura, como no Python.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ponto {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Escala landmarks de um quadro para outro (fatores por eixo).
/// O `z` escala com o `x`: na conversão ele foi multiplicado pela
/// largura (`z * largura`), por isso acompanha o fator horizontal.
/// Sem efeito quando os fatores são 1 (o quadro já é o de trabalho).
pub fn escalar_pontos(mut pontos: Vec<Ponto>, fx: f32, fy: f32) -> Vec<Ponto> {
    if fx != 1.0 || fy != 1.0 {
        for p in pontos.iter_mut() {
            p.x *= fx;
            p.y *= fy;
            p.z *= fx;
        }
    }
    pontos
}

/// Um quadro de vídeo em RGB (3 bytes por pixel, linha a linha).
#[derive(Clone, Debug)]
pub struct Quadro {
    pub largura: u32,
    pub altura: u32,
    /// `largura * altura * 3` bytes, RGB.
    pub rgb: Vec<u8>,
}

impl Quadro {
    pub fn novo(largura: u32, altura: u32) -> Self {
        Quadro {
            largura,
            altura,
            rgb: vec![0u8; (largura * altura * 3) as usize],
        }
    }

    /// Índice do pixel (x, y) no vetor `rgb`.
    pub fn indice(&self, x: u32, y: u32) -> usize {
        ((y * self.largura + x) * 3) as usize
    }
}

/// Resultado da detecção num quadro: `None` = nenhum rosto.
pub type Rosto = Option<Vec<Ponto>>;

/// Modo de correção (o `modo` do Python).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    /// Warp pelo modelo ONNX (`warp.onnx`, via `ort`) — técnica nossa.
    Warp,
    /// Correção geométrica (transformação da caixa do olho) — técnica nossa.
    #[serde(alias = "geometric")]
    Geometrico,
    /// Overlay AR em camadas (técnica dele: desenhar os olhos).
    Overlay,
    /// Transplante de íris (Path A, técnica NOSSA: redesenhar os olhos
    /// com a textura real da íris — amostragem + re-renderização, sem
    /// modelo). Serde: `"transplante_iris"`.
    TransplanteIris,
    /// Contato desligado (olhar natural, sem correção).
    Desligado,
}

/// Estado do contato (os 3 estados dele: Semi / No / Full).
/// `Semi` = temporizar ligado (faz e desfaz); `Nao` = contato desligado
/// (olhar natural); `Completo` = contato sempre (sem temporizar).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoContato {
    Semi,
    Nao,
    Completo,
}

/// A lente de cor da íris (as 4 dele, `LENS_NUMBER` 1–4), mais `Real`
/// (mantém a cor da pessoa).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lente {
    Real,
    Marrom,
    Verde,
    Azul,
    Cinza,
}

/// Filtro de resolução (os filtros dele: Low 2 MP / Medium 3 MP / High 4 MP).
/// `Nenhum` = 640x480 padrão (escolha nossa para o Xeon — ver `config.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolucao {
    /// O Python grava `""` para o padrão — aceitar na leitura.
    #[serde(alias = "")]
    Nenhum,
    Baixa,
    Media,
    Alta,
}

/// Fonte de quadros (a `fonte` do Python).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fonte {
    Webcam(u32),
    Arquivo(String),
}

/// Estatísticas do loop (para a janela e para os testes).
#[derive(Clone, Copy, Debug, Default)]
pub struct Medidas {
    /// ms/quadro do último quadro.
    pub ms_quadro: f64,
    /// Média móvel de ms/quadro.
    pub ms_media: f64,
    /// p90 de ms/quadro.
    pub ms_p90: f64,
    /// Quadros processados desde o início.
    pub quadros: u64,
    /// Quadros com rosto detectado.
    pub detectados: u64,
}
