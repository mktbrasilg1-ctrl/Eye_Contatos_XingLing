//! Testes unitários REAIS (Fase 3, frente M3) — o crate tinha 0 testes
//! (`cargo test` só validava a compilação do harness).
//!
//! Cobre o que é puro e determinístico, sem modelo, sem webcam, sem
//! ffmpeg e sem janela: o parser da CLI (`cli`), a máquina de contato
//! (`contato::MaquinaContato`), a fórmula de centragem
//! (`deslocamento_centrado`), os passos do fade de 0,5 s
//! (`overlay::atualizar_fade` / `EstadoFade`) e o padrão do nome de
//! ficheiro da gravação + `GravadorSessao::quadros()` (`gravacao`).
//! Nada aqui toca em disco (só `procurar_ffmpeg` lê o PATH) nem em
//! rede. A frente dos buracos usa `tests/buracos_fase3.rs` — este
//! ficheiro é só da frente M3.

use contato_visual::cli::{analisar_args_de, ParseArgs};
use contato_visual::config::Config;
use contato_visual::contato::{deslocamento_centrado, MaquinaContato};
use contato_visual::gravacao::{nome_arquivo, GravadorSessao};
use contato_visual::overlay::{atualizar_fade, EstadoFade, TipoFade};
use contato_visual::tipos::{escalar_pontos, EstadoContato, Modo, Ponto, Quadro, Resolucao};
use contato_visual::ui::contagem_mmss;

/// Comparação de f64 com tolerância (os passos de 0,2 acumulam erro
/// de representação binária: 0,2 + 0,2 + ... nunca dá 1,0 exato).
fn quase(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn argv(partes: &[&str]) -> Vec<String> {
    partes.iter().map(|s| s.to_string()).collect()
}

fn args_de(partes: &[&str]) -> contato_visual::cli::Args {
    match analisar_args_de(&argv(partes)) {
        ParseArgs::Args(a) => a,
        outro => panic!("esperava Args, veio {outro:?} para {partes:?}"),
    }
}

fn erro_de(partes: &[&str]) -> String {
    match analisar_args_de(&argv(partes)) {
        ParseArgs::Erro(m) => m,
        outro => panic!("esperava Erro, veio {outro:?} para {partes:?}"),
    }
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[test]
fn cli_todos_os_flags() {
    let a = args_de(&[
        "contato-visual",
        "--video",
        "v.mp4",
        "--camera",
        "1",
        "--modo",
        "overlay",
        "--resolucao",
        "media",
        "--previa-largura",
        "480",
        "--previa-intervalo-ms",
        "66",
        "--max-quadros",
        "100",
        "--uma-passagem",
        "--gravar",
    ]);
    assert_eq!(a.video.as_deref(), Some("v.mp4"));
    assert_eq!(a.camera, Some(1));
    assert_eq!(a.modo, Some(Modo::Overlay));
    assert_eq!(a.resolucao, Some(Resolucao::Media));
    assert_eq!(a.previa_largura, Some(480));
    assert_eq!(a.previa_intervalo_ms, Some(66));
    assert_eq!(a.max_quadros, Some(100));
    assert!(a.uma_passagem);
    assert!(a.gravar);
}

#[test]
fn cli_valores_inline_com_igual() {
    let a = args_de(&[
        "contato-visual",
        "--video=v.mp4",
        "--modo=warp",
        "--max-quadros=50",
        "--camera=2",
    ]);
    assert_eq!(a.video.as_deref(), Some("v.mp4"));
    assert_eq!(a.modo, Some(Modo::Warp));
    assert_eq!(a.max_quadros, Some(50));
    assert_eq!(a.camera, Some(2));
    assert!(!a.uma_passagem);
}

#[test]
fn cli_padroes_sem_argumentos() {
    let a = args_de(&["contato-visual"]);
    assert!(a.video.is_none());
    assert!(a.camera.is_none());
    assert!(a.modo.is_none());
    assert!(a.resolucao.is_none());
    assert!(a.previa_largura.is_none());
    assert!(a.previa_intervalo_ms.is_none());
    assert!(a.max_quadros.is_none());
    assert!(!a.uma_passagem);
    assert!(!a.gravar);
}

#[test]
fn cli_modos_e_resolucoes() {
    assert_eq!(args_de(&["p", "--modo", "geometric"]).modo, Some(Modo::Geometrico));
    assert_eq!(args_de(&["p", "--modo", "geometrico"]).modo, Some(Modo::Geometrico));
    assert_eq!(args_de(&["p", "--modo", "desligado"]).modo, Some(Modo::Desligado));
    assert_eq!(args_de(&["p", "--modo", "off"]).modo, Some(Modo::Desligado));
    assert_eq!(args_de(&["p", "--resolucao", "baixa"]).resolucao, Some(Resolucao::Baixa));
    assert_eq!(args_de(&["p", "--resolucao", "alta"]).resolucao, Some(Resolucao::Alta));
    assert_eq!(args_de(&["p", "--resolucao", "padrao"]).resolucao, Some(Resolucao::Nenhum));
}

#[test]
fn cli_max_quadros_zero_e_invalido() {
    assert!(erro_de(&["p", "--max-quadros", "0"]).contains("maior que 0"));
    assert!(erro_de(&["p", "--max-quadros", "abc"]).contains("invalido"));
    assert!(erro_de(&["p", "--max-quadros"]).contains("falta o valor"));
    assert!(erro_de(&["p", "--max-quadros", "-5"]).contains("invalido"));
}

#[test]
fn cli_uma_passagem_nao_aceita_valor() {
    assert!(erro_de(&["p", "--uma-passagem=x"]).contains("nao aceita valor"));
}

#[test]
fn cli_sem_auto_geometrico() {
    // Consolidação Fase 3: a flag desliga a troca automática
    // warp -> geométrico (medir o warp puro); por padrão é `false`.
    let a = args_de(&["p", "--video", "v.mp4", "--modo", "warp", "--sem-auto-geometrico"]);
    assert!(a.sem_auto_geometrico);
    assert!(!args_de(&["p"]).sem_auto_geometrico);
    assert!(erro_de(&["p", "--sem-auto-geometrico=x"]).contains("nao aceita valor"));
}

#[test]
fn cli_gravar() {
    // Fixes V3: a flag liga a gravação sem janela; por padrão é `false`.
    let a = args_de(&["p", "--video", "v.mp4", "--gravar"]);
    assert!(a.gravar);
    assert!(!args_de(&["p"]).gravar);
    assert!(erro_de(&["p", "--gravar=x"]).contains("nao aceita valor"));
}

#[test]
fn cli_duas_janelas_nao_existe() {
    // B1: `--duas-janelas` é erro explícito, não flag ignorada.
    let msg = erro_de(&["p", "--duas-janelas"]);
    assert!(msg.contains("nao existe"), "{msg}");
}

#[test]
fn cli_argumento_desconhecido_e_modo_invalido() {
    assert!(erro_de(&["p", "--nao-existe"]).contains("desconhecido"));
    assert!(erro_de(&["p", "--modo", "banana"]).contains("desconhecido"));
    assert!(erro_de(&["p", "--resolucao", "gigante"]).contains("desconhecida"));
    assert!(erro_de(&["p", "--previa-largura", "0"]).contains("maior que 0"));
}

#[test]
fn cli_help() {
    assert!(matches!(analisar_args_de(&argv(&["p", "--help"])), ParseArgs::Ajuda));
    assert!(matches!(analisar_args_de(&argv(&["p", "-h"])), ParseArgs::Ajuda));
}

// ---------------------------------------------------------------------------
// Máquina de contato — temporização Semi (valores fixos, sem aleatório)
// ---------------------------------------------------------------------------

/// Config de teste: overlay + temporizador com tempos fixos
/// (4,0 s contato / 1,2 s pausa), sem aleatório — determinístico.
fn cfg_temporizador() -> Config {
    let mut cfg = Config::default();
    cfg.modo = Modo::Overlay;
    cfg.estado_contato = EstadoContato::Semi;
    cfg.temporizar_contato = true;
    cfg.temporizar_aleatorio = false;
    cfg.tempo_contato = 4.0;
    cfg.tempo_pausa = 1.2;
    cfg
}

#[test]
fn maquina_semi_ciclo_contato_pausa() {
    let cfg = cfg_temporizador();
    let mut m = MaquinaContato::nova(&cfg);
    // 39 quadros a 0,1 s = 3,9 s: ainda em contato.
    for _ in 0..39 {
        assert!(m.atualizar(&cfg, 0.1, false), "devia estar em contato");
    }
    // 40.º quadro: 4,0 s — vira a pausa.
    assert!(!m.atualizar(&cfg, 0.1, false), "devia ter entrado em pausa");
    // 11 quadros de pausa (1,1 s): ainda em pausa.
    for _ in 0..11 {
        assert!(!m.atualizar(&cfg, 0.1, false), "devia continuar em pausa");
    }
    // 52.º quadro: 1,2 s de pausa — volta o contato.
    assert!(m.atualizar(&cfg, 0.1, false), "devia ter voltado ao contato");
}

#[test]
fn maquina_nao_sempre_desligado_e_completo_sempre_ligado() {
    let mut cfg = cfg_temporizador();
    cfg.estado_contato = EstadoContato::Nao;
    let mut m = MaquinaContato::nova(&cfg);
    for _ in 0..10 {
        assert!(!m.atualizar(&cfg, 0.1, true));
    }
    cfg.estado_contato = EstadoContato::Completo;
    let mut m = MaquinaContato::nova(&cfg);
    for _ in 0..10 {
        assert!(m.atualizar(&cfg, 0.1, false));
    }
}

#[test]
fn maquina_dt_tem_teto_de_0_1s() {
    // B3: um dt de 5 s conta como 0,1 s — a contagem e o ciclo não saltam.
    let mut cfg = cfg_temporizador();
    cfg.contagem_segundos = 1.0;
    let mut m = MaquinaContato::nova(&cfg);
    for _ in 0..9 {
        assert!(m.atualizar(&cfg, 5.0, true));
    }
    assert!(quase(m.contagem_restante, 0.1), "restante={}", m.contagem_restante);
    m.atualizar(&cfg, 5.0, true);
    assert!(quase(m.contagem_restante, 0.0), "restante={}", m.contagem_restante);
    // E o ciclo também só andou 0,1 s por quadro: ainda em contato.
    let mut m2 = MaquinaContato::nova(&cfg_temporizador());
    for _ in 0..39 {
        assert!(m2.atualizar(&cfg_temporizador(), 5.0, false));
    }
    assert!(!m2.atualizar(&cfg_temporizador(), 5.0, false));
}

#[test]
fn maquina_contagem_5_00_comeca_no_primeiro_rosto_e_corta_no_zero() {
    let mut cfg = cfg_temporizador();
    cfg.contagem_segundos = 1.0;
    let mut m = MaquinaContato::nova(&cfg);
    assert!(!m.contagem_ativa, "a contagem nao comeca sem rosto");
    assert_eq!(m.contagem_texto(), "00:01");
    // Sem olhos abertos, a contagem não arranca.
    m.atualizar(&cfg, 0.1, false);
    assert!(!m.contagem_ativa);
    // Primeiro rosto: arranca e corre pelo relógio.
    m.atualizar(&cfg, 0.1, true);
    assert!(m.contagem_ativa);
    assert!(quase(m.contagem_restante, 0.9), "restante={}", m.contagem_restante);
    for _ in 0..9 {
        m.atualizar(&cfg, 0.1, true);
    }
    assert!(quase(m.contagem_restante, 0.0), "restante={}", m.contagem_restante);
    assert_eq!(m.contagem_texto(), "00:00");
    // Não passa de zero.
    m.atualizar(&cfg, 0.1, true);
    assert!(quase(m.contagem_restante, 0.0));
}

#[test]
fn maquina_contagem_texto_e_mmss() {
    let cfg = Config::default();
    assert_eq!(cfg.contagem_segundos, 300.0);
    let m = MaquinaContato::nova(&cfg);
    assert_eq!(m.contagem_texto(), "05:00");
    assert_eq!(contagem_mmss(300.0), "05:00");
    assert_eq!(contagem_mmss(65.0), "01:05");
    assert_eq!(contagem_mmss(0.0), "00:00");
    assert_eq!(contagem_mmss(-5.0), "00:00");
}

#[test]
fn maquina_ciclar_estado_e_corte() {
    let cfg = cfg_temporizador();
    let mut m = MaquinaContato::nova(&cfg);
    assert_eq!(m.estado, EstadoContato::Semi);
    m.ciclar_estado();
    assert_eq!(m.estado, EstadoContato::Completo);
    m.ciclar_estado();
    assert_eq!(m.estado, EstadoContato::Nao);
    assert!(!m.atualizar(&cfg, 0.1, true));
    m.ciclar_estado();
    assert_eq!(m.estado, EstadoContato::Semi);
    // O corte da contagem desliga à força (uma vez só, como o Python).
    m.desligar_forcado();
    assert_eq!(m.estado, EstadoContato::Nao);
    assert!(!m.atualizar(&cfg, 0.1, true));
}

// ---------------------------------------------------------------------------
// Centragem (offset − 3) — a fórmula DELE (A41, P1-3)
// ---------------------------------------------------------------------------

#[test]
fn centragem_cabeca_reta_e_zero() {
    let cfg = Config::default();
    assert!(cfg.deslocamento_centrado, "nasce IGUAL a ele");
    // Cabeça reta (|rolagem| < 10°): a posição é a íris real — (0, 0).
    assert_eq!(deslocamento_centrado(0.0, 240.0, 480, &cfg), (0.0, 0.0));
    assert_eq!(deslocamento_centrado(9.9, 240.0, 480, &cfg), (0.0, 0.0));
    assert_eq!(deslocamento_centrado(-9.9, 100.0, 480, &cfg), (0.0, 0.0));
}

#[test]
fn centragem_offset_menos_3() {
    let cfg = Config::default();
    // rolagem 20° → xAxisOffset = 20 × 0,25 = 5; dx = −(5 − 3) = −2.
    // Terço do meio → yAxisOffset 9; dy = −(9 − 3) × 0,25 = −1,5.
    let (dx, dy) = deslocamento_centrado(20.0, 240.0, 480, &cfg);
    assert!(quase(dx, -2.0), "dx={dx}");
    assert!(quase(dy, -1.5), "dy={dy}");
    // Terço de cima (8) → dy = −(8 − 3) × 0,25 = −1,25.
    let (_, dy) = deslocamento_centrado(20.0, 100.0, 480, &cfg);
    assert!(quase(dy, -1.25), "dy={dy}");
    // Terço de baixo (11) → dy = −(11 − 3) × 0,25 = −2,0.
    let (_, dy) = deslocamento_centrado(20.0, 400.0, 480, &cfg);
    assert!(quase(dy, -2.0), "dy={dy}");
    // Rolagem negativa: dx = −(−5 − 3) = +8.
    let (dx, _) = deslocamento_centrado(-20.0, 240.0, 480, &cfg);
    assert!(quase(dx, 8.0), "dx={dx}");
    // Com a cabeça reta desligada, rolagem 0 também centra em 3:
    // dx = −(0 − 3) = +3; dy = −(9 − 3) × 0,25 = −1,5.
    let mut cfg2 = Config::default();
    cfg2.regra_cabeca_reta = false;
    let (dx, dy) = deslocamento_centrado(0.0, 240.0, 480, &cfg2);
    assert!(quase(dx, 3.0), "dx={dx}");
    assert!(quase(dy, -1.5), "dy={dy}");
}

#[test]
fn centragem_crua_quando_desligada() {
    // `deslocamento_centrado = false` = o cru do Python v1.2
    // (dx = −rolagem × fator, dy = −terço × fator) — sem o −3.
    let mut cfg = Config::default();
    cfg.deslocamento_centrado = false;
    let (dx, dy) = deslocamento_centrado(20.0, 240.0, 480, &cfg);
    assert!(quase(dx, -5.0), "dx={dx}");
    assert!(quase(dy, -2.25), "dy={dy}");
}

// ---------------------------------------------------------------------------
// Fade de 0,5 s — 5 passos de 0,2 a cada 0,1 s, sem clamp
// ---------------------------------------------------------------------------

#[test]
fn fade_puro_cinco_passos_meio_segundo() {
    // Descer: 1,0 → 0,0 em 0,5 s (5 passos).
    assert!(quase(atualizar_fade(1.0, 0.0, 0.5, TipoFade::Gradual), 0.0));
    // Um passo a mais vai a −0,2 (sem clamp, como o dele). Nota: 0,6 s
    // NÃO chega — `0,6 / 0,1` dá 5,999… em vírgula flutuante e o
    // `floor` dá 5 passos; 0,65 s dá 6 passos.
    assert!(quase(atualizar_fade(1.0, 0.0, 0.65, TipoFade::Gradual), -0.2));
    // Subir: 0,0 → 1,0 em 0,5 s; um passo a mais vai a 1,2.
    assert!(quase(atualizar_fade(0.0, 1.0, 0.5, TipoFade::Gradual), 1.0));
    assert!(quase(atualizar_fade(0.0, 1.0, 0.65, TipoFade::Gradual), 1.2));
    // Menos de 0,1 s: zero passos, alfa não mexe.
    assert!(quase(atualizar_fade(0.7, 0.0, 0.05, TipoFade::Gradual), 0.7));
    assert!(quase(atualizar_fade(0.7, 1.0, 0.0, TipoFade::Gradual), 0.7));
    // Imediato (olho fechou): 0,0 já, qualquer que seja o alfa.
    assert_eq!(atualizar_fade(0.7, 1.0, 0.5, TipoFade::Imediato), 0.0);
}

#[test]
fn fade_estado_sobe_e_desce_em_meio_segundo() {
    let mut f = EstadoFade::novo();
    assert_eq!(f.alfa, 0.0);
    // Sobe devagar: 0,5 s chegam a 1,0.
    f.atualizar(1.0, 0.5, true, true);
    assert!(quase(f.alfa, 1.0), "alfa={}", f.alfa);
    // Desce devagar: 0,5 s chegam a 0,0 (a pausa não perde o fade).
    f.atualizar(0.0, 0.5, true, true);
    assert!(quase(f.alfa, 0.0), "alfa={}", f.alfa);
    // O tempo acumula-se entre quadros: dois passos de 0,05 s fazem
    // um passo de 0,1 s (0,2 de alfa).
    let mut g = EstadoFade::novo();
    g.atualizar(1.0, 0.05, true, true);
    assert!(quase(g.alfa, 0.0), "alfa={}", g.alfa);
    g.atualizar(1.0, 0.05, true, true);
    assert!(quase(g.alfa, 0.2), "alfa={}", g.alfa);
}

#[test]
fn fade_olho_fechado_e_imediato_e_reabre_de_uma_vez() {
    let mut f = EstadoFade::novo();
    f.atualizar(1.0, 0.5, true, true);
    assert!(quase(f.alfa, 1.0));
    // Olho fechou: some na hora (Imediato).
    f.atualizar(1.0, 0.1, false, true);
    assert_eq!(f.alfa, 0.0);
    assert_eq!(f.ultimo_tipo, TipoFade::Imediato);
    // Voltou a olhar depois de um Imediato: aparece de uma vez.
    f.atualizar(1.0, 0.0, true, true);
    assert_eq!(f.alfa, 1.0);
}

// ---------------------------------------------------------------------------
// Gravação — padrão do nome de ficheiro + quadros()
// ---------------------------------------------------------------------------

#[test]
fn gravacao_nome_arquivo_padrao() {
    // `AAAA-MM-DD-HH-MM-SS-XXXXX` (5 aleatórios A–Z0–9 no fim).
    for _ in 0..3 {
        let nome = nome_arquivo();
        let partes: Vec<&str> = nome.split('-').collect();
        assert_eq!(partes.len(), 7, "nome={nome}");
        assert_eq!(partes[0].len(), 4, "nome={nome}");
        assert!(partes[0].chars().all(|c| c.is_ascii_digit()), "nome={nome}");
        for p in &partes[1..6] {
            assert_eq!(p.len(), 2, "nome={nome}");
            assert!(p.chars().all(|c| c.is_ascii_digit()), "nome={nome}");
        }
        let mes: u32 = partes[1].parse().unwrap();
        let dia: u32 = partes[2].parse().unwrap();
        let hora: u32 = partes[3].parse().unwrap();
        assert!((1..=12).contains(&mes), "nome={nome}");
        assert!((1..=31).contains(&dia), "nome={nome}");
        assert!(hora <= 23, "nome={nome}");
        assert_eq!(partes[6].len(), 5, "nome={nome}");
        assert!(
            partes[6].chars().all(|c| c.is_ascii_alphanumeric() && !c.is_ascii_lowercase()),
            "nome={nome}"
        );
    }
    // Dois nomes seguidos não colidem (o sufixo aleatório + contador).
    assert_ne!(nome_arquivo(), nome_arquivo());
}

#[test]
fn gravacao_quadros_conta_zero_sem_gravar() {
    let cfg = Config::default();
    let mut g = GravadorSessao::novo(&cfg);
    assert_eq!(g.quadros(), 0);
    assert_eq!(g.quadros_escritos(), 0);
    assert_eq!(g.quadros_descartados(), 0);
    assert!(!g.gravando());
    // `gravar` sem `iniciar` não faz nada — e não conta.
    g.gravar(&Quadro::novo(640, 480));
    assert_eq!(g.quadros(), 0);
}

/// Fix da queda de deteção (Fase 3): os landmarks detetados no quadro
/// nativo são escalados para o quadro de trabalho antes da correção.
/// O `z` acompanha o `x` (foi multiplicado pela largura na conversão).
#[test]
fn escalar_pontos_nativo_para_trabalho() {
    // v07: nativo 540x960 -> trabalho 640x480 (fx = 640/540, fy = 0,5).
    let pontos = vec![Ponto {
        x: 270.0,
        y: 480.0,
        z: 54.0,
    }];
    let saida = escalar_pontos(pontos, 640.0 / 540.0, 480.0 / 960.0);
    assert_eq!(saida.len(), 1);
    assert!((saida[0].x - 320.0).abs() < 1e-3, "x={}", saida[0].x);
    assert!((saida[0].y - 240.0).abs() < 1e-3, "y={}", saida[0].y);
    assert!((saida[0].z - 64.0).abs() < 1e-3, "z={}", saida[0].z);
    // v03/v05: nativo 960x540 -> trabalho 640x480 (fx = 2/3, fy = 8/9).
    let pontos = vec![Ponto {
        x: 480.0,
        y: 270.0,
        z: 96.0,
    }];
    let saida = escalar_pontos(pontos, 640.0 / 960.0, 480.0 / 540.0);
    assert!((saida[0].x - 320.0).abs() < 1e-3, "x={}", saida[0].x);
    assert!((saida[0].y - 240.0).abs() < 1e-3, "y={}", saida[0].y);
    assert!((saida[0].z - 64.0).abs() < 1e-3, "z={}", saida[0].z);
    // Fatores 1 = identidade (webcam já a 640x480); vetor vazio passa.
    let pontos = vec![Ponto {
        x: 100.0,
        y: 100.0,
        z: 10.0,
    }];
    let saida = escalar_pontos(pontos, 1.0, 1.0);
    assert_eq!(saida[0], Ponto {
        x: 100.0,
        y: 100.0,
        z: 10.0,
    });
    assert!(escalar_pontos(vec![], 2.0, 0.5).is_empty());
}
