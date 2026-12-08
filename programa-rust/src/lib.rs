//! Contato Visual — biblioteca do programa (a `main.rs` é só a entrada).
//!
//! Transfusão do Python v1.2 (`teste-02/programa/contato_visual.py`,
//! SOMENTE LEITURA) para Rust. O comportamento é o do Python, com os
//! valores DELE (AICONTACT) onde a auditoria dizia DIFERENTE — ver
//! `CONTRATO.md` na raiz do crate. Nada copiado dele: código nosso,
//! tecnologias abertas sob suas licenças, sem pagamento.

pub mod camera_virtual;
pub mod cli;
pub mod config;
pub mod contato;
pub mod correcao;
pub mod deteccao;
pub mod gravacao;
pub mod overlay;
pub mod tipos;
pub mod transplante;
pub mod ui;
pub mod webcam;
