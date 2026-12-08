//! Argumentos da linha de comando (sem `clap` — não está no Cargo.toml).
//!
//! Vive na biblioteca (não no `main.rs`) para os testes de integração
//! (`tests/unidades.rs`) poderem chamar o parser sem correr o programa:
//! `analisar_args_de` é puro — devolve `ParseArgs` em vez de sair.
//! O `main.rs` traduz o resultado em saída do processo (código 2 no
//! erro de uso, como o `argparse` do Python; código 0 no `--help`).
//!
//! NÃO EXISTE `--duas-janelas` (B1): passar esse argumento é erro.
//!
//! Fase 3 (frente M3): `--max-quadros N` e `--uma-passagem` — o modo
//! arquivo faz loop infinito por desenho, por isso nenhuma corrida
//! automatizada terminava sozinha; com uma destas flags o programa
//! processa N quadros (ou uma passagem completa pelo vídeo) e sai
//! com código 0 imprimindo as estatísticas finais.

use crate::tipos::{Modo, Resolucao};
use std::str::FromStr;

/// Os argumentos aceites.
#[derive(Default, Debug)]
pub struct Args {
    pub video: Option<String>,
    pub camera: Option<u32>,
    pub modo: Option<Modo>,
    pub resolucao: Option<Resolucao>,
    pub previa_largura: Option<u32>,
    pub previa_intervalo_ms: Option<u64>,
    /// Processar no máximo N quadros e sair com código 0 (Fase 3).
    /// `None` = sem limite (loop infinito, como antes).
    pub max_quadros: Option<u64>,
    /// Uma passagem completa pelo vídeo e sair (Fase 3): atalho para
    /// o modo arquivo; só faz sentido com `--video` — em webcam nunca
    /// dispara (não há fim de arquivo) e o programa segue até Q/Esc.
    pub uma_passagem: bool,
    /// Começar a gravar pela linha de comando (fixes V3): sem janela,
    /// a gravação só arrancava com a tecla R ou o botão. `false` = não
    /// gravar (o normal); a gravação pára no fim da corrida
    /// (`encerrar`) com o mux final.
    pub gravar: bool,
    /// Desligar a troca automática warp -> geométrico quando o
    /// programa fica lento (consolidação Fase 3): sem ela, o warp
    /// troca sozinho para geométrico acima de 40 ms de média com
    /// `pular >= 2` e a medição do warp sai mista. Só para medição /
    /// diagnóstico — no uso normal a troca automática mantém-se.
    pub sem_auto_geometrico: bool,
}

/// Resultado do parser puro.
#[derive(Debug)]
pub enum ParseArgs {
    /// Argumentos válidos.
    Args(Args),
    /// Erro de uso (mensagem, sem o texto de ajuda).
    Erro(String),
    /// `--help` / `-h` (imprimir o uso e sair com 0).
    Ajuda,
}

pub fn imprimir_uso() {
    eprintln!(
        "Uso: contato-visual [--video CAMINHO] [--camera N] [--modo MODO]\n\
         \x20     [--resolucao RES] [--previa-largura N] [--previa-intervalo-ms MS]\n\
         \x20     [--max-quadros N] [--uma-passagem] [--sem-auto-geometrico]\n\
         \x20     [--gravar]\n\
         \n\
         \x20 --video CAMINHO        abre um video pre-gravado em vez da webcam\n\
         \x20 --camera N             indice da webcam (0-3; padrao: o do config)\n\
         \x20 --modo MODO            warp | geometrico | overlay | transplante | desligado\n\
         \x20 --resolucao RES        baixa (2 MP) | media (3 MP) | alta (4 MP) | padrao\n\
         \x20 --previa-largura N     largura da previa (padrao 640; contingencia do p90:\n\
         \x20                        480, depois 320 — nunca duas janelas)\n\
         \x20 --previa-intervalo-ms MS  intervalo da previa (padrao 33 = ~30 fps;\n\
         \x20                        contingencia do p90: 66 = ~15 fps)\n\
         \x20 --max-quadros N        processa N quadros e sai (codigo 0) com as\n\
         \x20                        estatisticas finais; para corridas automatizadas\n\
         \x20 --uma-passagem         uma passagem completa pelo video e sai (so\n\
         \x20                        em modo arquivo; em webcam nao dispara)\n\
         \x20 --gravar                comeca a gravar pela linha de comando (sem\n\
         \x20                        janela; para no fim da corrida, com o mux)\n\
         \x20 --sem-auto-geometrico  desliga a troca automatica warp -> geometrico\n\
         \x20                        (medicao do warp puro; no uso normal mantem-se)\n\
         \n\
         \x20 Nao existe --duas-janelas (B1): a janela e sempre unica."
    );
}

/// Próximo valor de um argumento: `--flag valor` ou `--flag=valor`.
fn proximo_valor(argv: &[String], i: &mut usize, inline: &Option<String>, nome: &str) -> Result<String, String> {
    if let Some(v) = inline {
        return Ok(v.clone());
    }
    *i += 1;
    match argv.get(*i) {
        Some(v) => Ok(v.clone()),
        None => Err(format!("falta o valor de {nome}")),
    }
}

fn numero<T: FromStr>(texto: &str, nome: &str) -> Result<T, String> {
    match texto.parse::<T>() {
        Ok(v) => Ok(v),
        Err(_) => Err(format!("valor invalido para {nome}: {texto}")),
    }
}

fn modo_de_texto(texto: &str) -> Result<Modo, String> {
    match texto.trim().to_ascii_lowercase().as_str() {
        "warp" => Ok(Modo::Warp),
        "geometric" | "geometrico" => Ok(Modo::Geometrico),
        "overlay" => Ok(Modo::Overlay),
        "transplante" | "transplante_iris" => Ok(Modo::TransplanteIris),
        "desligado" | "off" => Ok(Modo::Desligado),
        outro => Err(format!(
            "modo desconhecido: {outro} (validos: warp, geometrico, overlay, transplante, desligado)"
        )),
    }
}

fn resolucao_de_texto(texto: &str) -> Result<Resolucao, String> {
    match texto.trim().to_ascii_lowercase().as_str() {
        "baixa" => Ok(Resolucao::Baixa),
        "media" => Ok(Resolucao::Media),
        "alta" => Ok(Resolucao::Alta),
        "padrao" | "nenhum" | "" => Ok(Resolucao::Nenhum),
        outro => Err(format!(
            "resolucao desconhecida: {outro} (validas: baixa, media, alta, padrao)"
        )),
    }
}

/// Parser puro dos argumentos (`argv[0]` é o nome do programa, como
/// em `std::env::args()`). Não sai do processo: o erro e o `--help`
/// voltam como `ParseArgs` e quem chama decide.
pub fn analisar_args_de(argv: &[String]) -> ParseArgs {
    let mut args = Args::default();
    let mut i = 1;
    while i < argv.len() {
        let arg = &argv[i];
        let (nome, inline) = match arg.split_once('=') {
            Some((n, v)) => (n.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        let resultado: Result<(), String> = (|| {
            match nome.as_str() {
                "--video" => {
                    args.video = Some(proximo_valor(argv, &mut i, &inline, "--video")?)
                }
                "--camera" => {
                    args.camera = Some(numero(
                        &proximo_valor(argv, &mut i, &inline, "--camera")?,
                        "--camera",
                    )?)
                }
                "--modo" => {
                    args.modo = Some(modo_de_texto(&proximo_valor(
                        argv, &mut i, &inline, "--modo",
                    )?)?)
                }
                "--resolucao" => {
                    args.resolucao = Some(resolucao_de_texto(&proximo_valor(
                        argv, &mut i, &inline, "--resolucao",
                    )?)?)
                }
                "--previa-largura" => {
                    let v: u32 = numero(
                        &proximo_valor(argv, &mut i, &inline, "--previa-largura")?,
                        "--previa-largura",
                    )?;
                    if v == 0 {
                        return Err("--previa-largura tem de ser maior que 0".to_string());
                    }
                    args.previa_largura = Some(v);
                }
                "--previa-intervalo-ms" => {
                    let v: u64 = numero(
                        &proximo_valor(argv, &mut i, &inline, "--previa-intervalo-ms")?,
                        "--previa-intervalo-ms",
                    )?;
                    if v == 0 {
                        return Err("--previa-intervalo-ms tem de ser maior que 0".to_string());
                    }
                    args.previa_intervalo_ms = Some(v);
                }
                "--max-quadros" => {
                    let v: u64 = numero(
                        &proximo_valor(argv, &mut i, &inline, "--max-quadros")?,
                        "--max-quadros",
                    )?;
                    if v == 0 {
                        return Err("--max-quadros tem de ser maior que 0".to_string());
                    }
                    args.max_quadros = Some(v);
                }
                "--uma-passagem" => {
                    if inline.is_some() {
                        return Err("--uma-passagem nao aceita valor".to_string());
                    }
                    args.uma_passagem = true;
                }
                "--gravar" => {
                    if inline.is_some() {
                        return Err("--gravar nao aceita valor".to_string());
                    }
                    args.gravar = true;
                }
                "--sem-auto-geometrico" => {
                    if inline.is_some() {
                        return Err("--sem-auto-geometrico nao aceita valor".to_string());
                    }
                    args.sem_auto_geometrico = true;
                }
                "--duas-janelas" => {
                    return Err(
                        "--duas-janelas nao existe (B1): a janela e sempre unica; \
                         nao ha modo de duas janelas."
                            .to_string(),
                    );
                }
                "-h" | "--help" => return Ok(()),
                outro => return Err(format!("argumento desconhecido: {outro}")),
            }
            Ok(())
        })();
        match resultado {
            Ok(()) => {
                if nome == "-h" || nome == "--help" {
                    return ParseArgs::Ajuda;
                }
            }
            Err(msg) => return ParseArgs::Erro(msg),
        }
        i += 1;
    }
    ParseArgs::Args(args)
}

/// Parser para o `main`: lê `std::env::args()` e traduz o resultado
/// em saída do processo (erro → mensagem + uso + código 2; ajuda →
/// uso + código 0), como o `argparse` do Python.
pub fn analisar_args() -> Args {
    let argv: Vec<String> = std::env::args().collect();
    match analisar_args_de(&argv) {
        ParseArgs::Args(args) => args,
        ParseArgs::Erro(msg) => {
            eprintln!("ERRO: {msg}\n");
            imprimir_uso();
            std::process::exit(2);
        }
        ParseArgs::Ajuda => {
            imprimir_uso();
            std::process::exit(0);
        }
    }
}
