//! FASE 3 — FRENTE M2: fechar B1–B18 com teste cada um.
//!
//! NÃO edita `src/*.rs`. Os testes usam SÓ a API pública do lib
//! (`contato_visual`), o binário compilado (`CARGO_BIN_EXE_...`) e
//! leitura de fontes (`include_str!`) para asserções estruturais onde
//! o código vive no binário (`main.rs`) ou é privado (`tratar_teclas`).
//!
//! Correr com UMA thread de testes (o contador de alocações do B4
//! conta o processo inteiro):
//!   CARGO_BUILD_JOBS=1 cargo test --release --test buracos_fase3 -- --test-threads=1
//!
//! Os testes que correm o `Corretor` precisam do ORT (`ORT_DYLIB_PATH`)
//! e dos modelos (fallback absoluto para `teste-02/programa/modelos/`).
//! Os testes que correm o binário usam `--video` e matam o processo
//! depois de provar que ele trabalha (o modo arquivo dá loop para
//! sempre); o `cwd` é `tmp_build/buracos_fase3_run` para o `config.json`
//! que o programa grava ao encerrar não sujar a raiz do crate.

use contato_visual::camera_virtual::{BackendVirtual, CameraVirtual};
use contato_visual::cli::{analisar_args_de, ParseArgs};
use contato_visual::config::Config;
use contato_visual::contato::{self, MaquinaContato};
use contato_visual::correcao::Corretor;
use contato_visual::overlay;
use contato_visual::tipos::{Modo, Ponto, Quadro};
use contato_visual::ui::{self, AppContatoVisual, DesejoUi};
use contato_visual::webcam::Camera as Webcam;
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Caminhos (absolutos — estáveis neste servidor)
// ---------------------------------------------------------------------------

const BASE: &str = "/home/hatch/workspace/prototipo-teste/teste-03";
const VIDEOS: &str =
    "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos";
const ORT_DYLIB: &str =
    "/home/hatch/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0";

/// (nome, ficheiro de dumps, largura original, altura original, fps)
/// O nº de quadros DERIVA do tamanho do ficheiro (5736 B/quadro): a
/// frente M1 regenera os dumps (60 quadros em 2026-12-05 ~23:01) e o
/// teste não pode depender de um nº fixo.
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

fn caminho_video(nome: &str) -> PathBuf {
    Path::new(VIDEOS).join(nome)
}

fn garantir_ort() {
    if Path::new(ORT_DYLIB).exists() {
        std::env::set_var("ORT_DYLIB_PATH", ORT_DYLIB);
    }
}

// ---------------------------------------------------------------------------
// Contador de alocações (B4) — alocador global do binário de testes
// ---------------------------------------------------------------------------

static ALOC_N: AtomicUsize = AtomicUsize::new(0);
static ALOC_BYTES: AtomicUsize = AtomicUsize::new(0);
static DESALOC_BYTES: AtomicUsize = AtomicUsize::new(0);

struct Contador;

unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALOC_N.fetch_add(1, Ordering::Relaxed);
        ALOC_BYTES.fetch_add(l.size(), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        DESALOC_BYTES.fetch_add(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static GLOBAL: Contador = Contador;

fn ler_contador() -> (usize, usize, usize) {
    (
        ALOC_N.load(Ordering::Relaxed),
        ALOC_BYTES.load(Ordering::Relaxed),
        DESALOC_BYTES.load(Ordering::Relaxed),
    )
}

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

/// Lê um dump da Fase 1: [quadro][478][x,y,z] f32 LE em pixels.
/// O nº de quadros deriva do tamanho do ficheiro (ver VIDEOS_DUMP).
/// A frente M1 regenera os dumps Rust em paralelo (60 quadros ~23:01,
/// 5 quadros ~23:05): se o dump Rust tiver < 30 quadros, usa-se o
/// dump PYTHON gémeo (`*_python.bin`, full-length e estável) — os
/// valores são idênticos (Fase 1: diferença 0,000 px entre os dois).
/// Devolve, por quadro, `Some(Vec<Ponto>)` ou `None` (sem detecção = NaN).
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
    assert_eq!(bytes_py.len() % por_quadro, 0, "dump {irmao} com tamanho inválido");
    eprintln!("nota: dump {nome} só com {} quadros (M1 a regenerar); a usar o gémeo Python ({})", bytes.len() / por_quadro, bytes_py.len() / por_quadro);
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

/// Reescala landmarks da resolução original para o tamanho de trabalho
/// do programa (640x480 — `tamanho_resolucao(Nenhum)` no `main.rs`).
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

/// Quadro sintético 640x480 com gradiente (qualquer warp muda pixels —
/// um quadro uniforme não distinguia "corrigiu" de "não corrigiu").
fn quadro_gradiente() -> Quadro {
    let mut q = Quadro::novo(640, 480);
    for y in 0..480 {
        for x in 0..640 {
            let i = q.indice(x, y);
            q.rgb[i] = (x * 255 / 640) as u8;
            q.rgb[i + 1] = (y * 255 / 480) as u8;
            q.rgb[i + 2] = 160; // média ~0,54: sem o aviso de pouca luz no teste
        }
    }
    q
}

/// 478 pontos com o 195 numa posição controlada (o resto no centro).
fn pontos_com_195(x195: f32, y195: f32) -> Vec<Ponto> {
    let mut p = vec![Ponto { x: 320.0, y: 240.0, z: 0.0 }; 478];
    p[195] = Ponto { x: x195, y: y195, z: 0.0 };
    p
}

fn novo_corretor(modo: Modo) -> Corretor {
    garantir_ort();
    let mut cfg = Config::default();
    cfg.modo = modo;
    Corretor::novo(&cfg).expect("Corretor::novo")
}

// ---------------------------------------------------------------------------
// B1 — `--duas-janelas` trava (deadlock do detector)
// ---------------------------------------------------------------------------

#[test]
fn b1_duas_janelas_e_erro_explicito() {
    // Parser puro (cli.rs): `--duas-janelas` é erro, sem sair do processo.
    let argv: Vec<String> = ["contato-visual", "--duas-janelas"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    match analisar_args_de(&argv) {
        ParseArgs::Erro(msg) => assert!(
            msg.contains("--duas-janelas nao existe (B1)"),
            "mensagem sem o erro B1: {msg}"
        ),
        outro => panic!("--duas-janelas devia ser erro, voltou {outro:?}"),
    }
    // As flags da Fase 3 existem e são lidas (`--max-quadros` / `--uma-passagem`).
    let argv: Vec<String> = ["contato-visual", "--video", "v04.mp4", "--max-quadros", "60"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    match analisar_args_de(&argv) {
        ParseArgs::Args(a) => {
            assert_eq!(a.max_quadros, Some(60));
            assert_eq!(a.video.as_deref(), Some("v04.mp4"));
        }
        outro => panic!("--max-quadros devia ser aceite, voltou {outro:?}"),
    }
    let argv: Vec<String> = ["contato-visual", "--uma-passagem"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    match analisar_args_de(&argv) {
        ParseArgs::Args(a) => assert!(a.uma_passagem),
        outro => panic!("--uma-passagem devia ser aceite, voltou {outro:?}"),
    }
    // O binário também: `--duas-janelas` sai com código 2 e a mensagem.
    let bin = env!("CARGO_BIN_EXE_contato_visual");
    let saida = Command::new(bin)
        .arg("--duas-janelas")
        .output()
        .expect("correr o binário");
    assert_eq!(saida.status.code(), Some(2), "esperava código 2");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        erro.contains("--duas-janelas nao existe"),
        "mensagem sem o erro B1: {erro}"
    );
    // O uso também tem de dizer que não existe.
    let ajuda = Command::new(bin).arg("--help").output().expect("correr --help");
    let texto = String::from_utf8_lossy(&ajuda.stderr);
    assert!(texto.contains("Nao existe --duas-janelas"), "uso: {texto}");
}

#[test]
fn b1_detector_uma_thread_so_estrutural() {
    // O detector só é chamado no loop principal: a CHAMADA
    // `.detect_for_video(` existe num único sítio (deteccao.rs) e
    // nunca há Arc/Mutex sobre ele.
    let deteccao = include_str!("../src/deteccao.rs");
    assert_eq!(
        deteccao.matches(".detect_for_video(").count(),
        1,
        "detect_for_video fora de deteccao.rs"
    );
    assert!(
        !include_str!("../src/main.rs").contains("detect_for_video"),
        "o loop principal chama detect_for_video diretamente"
    );
    assert!(
        deteccao.contains("NÃO guardar o detector num `Arc`"),
        "a regra B1 sumiu do deteccao.rs"
    );
    let main = include_str!("../src/main.rs");
    assert!(
        !main.contains("Arc<Detector>") && !main.contains("Mutex<Detector>"),
        "detector partilhado entre threads"
    );
    // P0-3 (Fase 3): o loop corre na thread "loop" (`executar_loop`) e
    // o `run_native` na thread principal; o detector é criado DENTRO
    // da thread do loop (executar_loop) e usado só lá (Programa::detectar).
    // Só UMA thread é criada no main.rs — a do loop.
    assert_eq!(
        main.matches("std::thread::Builder::new()").count(),
        1,
        "threads a mais no main.rs"
    );
    assert!(main.contains(".name(\"loop\".to_string())"), "thread do loop");
    assert!(main.contains("fn executar_loop("), "executar_loop em falta");
    assert!(
        main.contains("o detector é chamado de uma thread só"),
        "a regra B1 sumiu do main.rs"
    );
    // Nenhum `imshow`/`waitKey` (o par que travava com o Tk no Python).
    assert!(!main.contains("imshow") && !main.contains("waitKey"));
    // Detector novo por vídeo ao trocar de ARQUIVO (o rastreador recomeça).
    assert!(main.contains("Detector::novo(&Config::caminho_modelo())"));
}

#[test]
fn b1_binario_trabalha_sem_travar_no_video() {
    // Prova em execução: o binário abre o v04, processa 60 quadros e
    // SAI com código 0 — o B1 do Python parava em `detect_for_video`
    // (futuro que nunca completa, CPU ~0%) e nunca saía sozinho.
    // (`--max-quadros` é da Fase 3, frente M3: sem ele o modo arquivo
    // dá loop para sempre e nenhuma corrida terminava sozinha.)
    garantir_ort();
    let bin = env!("CARGO_BIN_EXE_contato_visual");
    let video = caminho_video("v04_telefone_tela.mp4");
    assert!(video.exists(), "vídeo em falta: {}", video.display());
    let run_dir = Path::new(BASE).join("contato-visual/tmp_build/buracos_fase3_run");
    std::fs::create_dir_all(&run_dir).unwrap();
    let inicio = Instant::now();
    let mut filho = Command::new(bin)
        .arg("--video")
        .arg(&video)
        .arg("--max-quadros")
        .arg("60")
        .env("ORT_DYLIB_PATH", ORT_DYLIB)
        .current_dir(&run_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("lançar o binário");
    // Esperar até 60 s pela saída limpa (o B1 travado nunca chegava cá).
    let mut saiu = false;
    while inicio.elapsed() < Duration::from_secs(60) {
        if let Ok(Some(_)) = filho.try_wait() {
            saiu = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(saiu, "o binário não saiu em 60 s com --max-quadros 60 (travou? B1?)");
    let saida = filho.wait_with_output().expect("recolher saída");
    assert!(
        saida.status.success(),
        "o binário saiu com erro: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(
        stdout.contains("Contato Visual 1.2.0 | fonte=arquivo"),
        "linha de arranque em falta: {stdout}"
    );
    assert!(
        stdout.contains("Limite de 60 quadro(s) atingido."),
        "o limite de quadros não foi atingido: {stdout}"
    );
    assert!(stdout.contains("Encerrado."), "não encerrou limpo: {stdout}");
    eprintln!(
        "B1 execução: 60 quadros do v04 em {:?} e saída limpa (código 0)",
        inicio.elapsed()
    );
}

// ---------------------------------------------------------------------------
// B2 — teclas revertidas pela janela
// ---------------------------------------------------------------------------

#[test]
fn b2_desejo_ui_unica_fonte_de_verdade() {
    // Os pedidos de uma só vez sobrevivem ao `escrever_persistente`
    // (a UI escreve-os SÓ pelos `pedir_*`); os persistentes copiam-se.
    let mut desejo = DesejoUi::da_config(&Config::default());
    desejo.modo = Modo::Overlay;
    desejo.forca = 0.42;
    let mut destino = DesejoUi::da_config(&Config::default());
    destino.calibrar = true;
    destino.gravar = Some(false);
    desejo.escrever_persistente(&mut destino);
    assert_eq!(destino.modo, Modo::Overlay, "a tecla V foi revertida");
    assert!((destino.forca - 0.42).abs() < 1e-9, "o slider +/- foi revertido");
    assert!(destino.calibrar, "o pedido calibrar perdeu-se");
    assert_eq!(destino.gravar, Some(false), "o pedido gravar perdeu-se");
    // O desejo inicial nasce do config (a janela não impõe outro estado).
    let cfg = Config::default();
    let d0 = DesejoUi::da_config(&cfg);
    assert_eq!(d0.modo, cfg.modo);
    assert!((d0.forca - cfg.forca).abs() < 1e-9);
    assert_eq!(d0.cor_iris, cfg.cor_iris);
    // Teclas SÓ na UI: o `main.rs` não trata nenhuma tecla.
    let main = include_str!("../src/main.rs");
    assert!(!main.contains("tratar_teclas"), "teclas no loop principal");
    assert!(!main.contains("egui::Key"), "egui::Key no main.rs");
    // ... e o loop lê o desejo UMA VEZ por quadro (definição + 1 chamada).
    assert_eq!(main.matches("ler_desejo(").count(), 2, "ler_desejo");
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("fn tratar_teclas"), "tratar_teclas fora da ui.rs");
    // As 22 teclas do BURACOS §1 estão todas mapeadas na UI.
    for tecla in [
        "Key::G", "Key::V", "Key::I", "Key::D", "Key::X", "Key::N", "Key::E", "Key::T",
        "Key::B", "Key::A", "Key::H", "Key::O", "Key::L", "Key::M", "Key::C", "Key::K",
        "Key::S", "Key::Plus", "Key::Minus", "Key::R", "Key::Q", "Key::Escape",
    ] {
        assert!(ui.contains(tecla), "tecla {tecla} em falta na ui.rs");
    }
}

// ---------------------------------------------------------------------------
// B3 — contagem 5:00 salta segundos ao religar
// ---------------------------------------------------------------------------

#[test]
fn b3_dt_com_teto_na_maquina() {
    // O salto do Python (5,11 s num quadro): aqui um `dt` de 5 s ou de
    // 90 s só avança a contagem 0,1 s — o teto está na máquina.
    let cfg = Config::default();
    let mut maq = MaquinaContato::nova(&cfg);
    assert_eq!(maq.contagem_restante, 300.0);
    // Começa a contagem (dois olhos abertos, primeiro rosto).
    assert!(maq.atualizar(&cfg, 1.0 / 30.0, true));
    assert!(maq.contagem_ativa);
    let antes = maq.contagem_restante;
    maq.atualizar(&cfg, 5.0, true); // o intervalo do B3 (5 s sem corrigir)
    assert!(
        (antes - maq.contagem_restante - 0.1).abs() < 1e-9,
        "dt=5 s avançou {} s (esperava 0,1)",
        antes - maq.contagem_restante
    );
    let antes = maq.contagem_restante;
    maq.atualizar(&cfg, 90.0, true); // o salto de ~90 s da rodada `controles`
    assert!(
        (antes - maq.contagem_restante - 0.1).abs() < 1e-9,
        "dt=90 s avançou {} s (esperava 0,1)",
        antes - maq.contagem_restante
    );
    // O `dt` negativo também não anda para trás.
    let antes = maq.contagem_restante;
    maq.atualizar(&cfg, -3.0, true);
    assert!((maq.contagem_restante - antes).abs() < 1e-9);
    // O teto existe nos 3 sítios (loop, máquina, `corrigir` interno).
    let main = include_str!("../src/main.rs");
    assert!(main.contains("const DT_TETO_S: f64 = 0.1;"));
    assert!(main.contains(".clamp(0.0, DT_TETO_S)"));
    let contato = include_str!("../src/contato.rs");
    assert!(contato.contains("let dt = dt.clamp(0.0, 0.1);"));
    let correcao = include_str!("../src/correcao.rs");
    assert!(correcao.contains(".clamp(0.0, 0.1); // B3: mesmo teto de 0,1 s"));
}

#[test]
fn b3_religar_com_dt_grande_nao_salta_no_corrigir() {
    // O `dt` interno do `corrigir` também tem teto: um salto de 5 s no
    // relógio não rebenta o fade nem a força — corre e devolve um quadro.
    let mut corr = novo_corretor(Modo::Geometrico);
    corr.definir_contato(true);
    let quadro = quadro_gradiente();
    let pts = pontos_com_195(320.0, 240.0);
    let s1 = corr.corrigir(&quadro, Some(&pts), 0.0);
    assert_eq!((s1.largura, s1.altura), (640, 480));
    let s2 = corr.corrigir(&quadro, Some(&pts), 5.0); // 5 s de intervalo
    assert_eq!((s2.largura, s2.altura), (640, 480));
    // A contagem da MÁQUINA, com o mesmo salto, avança 0,1 s (não 5 s).
    let cfg = Config::default();
    let mut maq = MaquinaContato::nova(&cfg);
    maq.atualizar(&cfg, 1.0 / 30.0, true);
    let antes = maq.contagem_restante;
    maq.atualizar(&cfg, 5.0, true);
    assert!((antes - maq.contagem_restante - 0.1).abs() < 1e-9);
}

#[test]
fn b3_contagem_com_contato_desligado_medicao() {
    // FIX APLICADO (consolidação Fase 3, contato.rs): com o contato
    // DESLIGADO a contagem fica PARADA — como no Python, onde o
    // visor congelava (299,019 -> 299,011 em 5 s off). Antes do fix
    // este teste media a divergência (5,00 s em 5 s de parede); agora
    // mede o comportamento correto: ~0 s. E com o contato LIGADO a
    // contagem continua a avançar (o fix não a trava em geral).
    let mut cfg = Config::default();
    cfg.estado_contato = contato_visual::tipos::EstadoContato::Nao;
    let mut maq = MaquinaContato::nova(&cfg);
    maq.atualizar(&cfg, 1.0 / 30.0, true); // começa a contagem
    let antes = maq.contagem_restante;
    for _ in 0..150 {
        maq.atualizar(&cfg, 1.0 / 30.0, true); // 5 s de parede, contato off
    }
    let avancou = antes - maq.contagem_restante;
    eprintln!("B3: com contato DESLIGADO, 5 s de parede avançam {avancou:.2} s na contagem (Python: ~0 s)");
    assert!(
        avancou.abs() < 1e-9,
        "a contagem devia ficar PARADA com o contato desligado (avançou {avancou:.2} s)"
    );
    // Contato ligado (padrão Semi): os mesmos 5 s avançam 5,00 s.
    let cfg2 = Config::default();
    let mut maq2 = MaquinaContato::nova(&cfg2);
    maq2.atualizar(&cfg2, 1.0 / 30.0, true);
    let antes2 = maq2.contagem_restante;
    for _ in 0..150 {
        maq2.atualizar(&cfg2, 1.0 / 30.0, true);
    }
    let avancou2 = antes2 - maq2.contagem_restante;
    assert!(
        (avancou2 - 5.0).abs() < 0.01,
        "com o contato ligado a contagem devia avançar ~5 s (avançou {avancou2:.2} s)"
    );
}

// ---------------------------------------------------------------------------
// B4 — p90 com janela acima de 33 ms (PARCIAL: alocações no caminho quente)
// ---------------------------------------------------------------------------

#[test]
fn b4_alocacoes_por_quadro_medidas() {
    // Mede o caminho quente real: `corrigir` em modo Overlay, com
    // proteger_reflexo + oclusão ligados, sobre landmarks reais do v02.
    // Uma thread de testes (`--test-threads=1`): o contador é do processo.
    //
    // MÉTODO CORRIGIDO (consolidação Fase 3): a versão anterior zerava
    // o contador e media o líquido ABSOLUTO da janela — e deu
    // -5.681.287 B. O método é falho, não o programa: libertações
    // dentro da janela de buffers alocados ANTES dela (aquecimento:
    // `ultimo_p`, buffers de morfologia, etc.) entram como líquido
    // negativo sem a alocação correspondente. O método certo é o
    // DELTA em regime estacionário: lê-se o contador antes (t0) e
    // depois (t1) de uma janela de quadros, já com os buffers
    // estabilizados, e o líquido da janela é
    // (aloc(t1)-aloc(t0)) - (livre(t1)-livre(t0)). Medem-se DUAS
    // janelas seguidas: a 1.ª ainda pode apanhar o fim do aquecimento;
    // a 2.ª é o regime estacionário puro — é nela que se deteta fuga
    // (líquido ~0) e é nela que cai o assert. O bruto por quadro
    // (alocações que acontecem de facto) mede-se no total das janelas.
    let dumps = ler_dump("landmarks_v02_olhando_tela.bin");
    let mut corr = novo_corretor(Modo::Overlay);
    corr.definir_contato(true);
    let quadro = quadro_gradiente();
    // Aquecimento alargado (20 quadros): estabilizar os buffers
    // internos de 1.ª vez (`ultimo_p`, `usual`, etc.).
    let mut tempo = 0.0f64;
    let detetados: Vec<&Vec<Ponto>> = dumps.iter().filter_map(|o| o.as_ref()).collect();
    assert!(detetados.len() >= 80, "v02 devia ter >= 80 quadros com rosto");
    for p in detetados.iter().take(20) {
        let pe = reescalar(p, 960, 540);
        corr.corrigir(&quadro, Some(&pe), tempo);
        tempo += 1.0 / 30.0;
    }
    // Duas janelas de 30 quadros em regime estacionário.
    let mut janelas: Vec<(usize, usize, usize)> = Vec::new();
    for _ in 0..2 {
        let (a0, b0, l0) = ler_contador();
        let mut medidos = 0usize;
        for p in detetados.iter().skip(20).take(30) {
            let pe = reescalar(p, 960, 540);
            let _ = corr.corrigir(&quadro, Some(&pe), tempo);
            medidos += 1;
            tempo += 1.0 / 30.0;
        }
        let (a1, b1, l1) = ler_contador();
        janelas.push((a1 - a0, b1 - b0, l1 - l0));
        assert_eq!(medidos, 30);
    }
    let (n_aloc, bytes, _bytes_livres) = janelas.iter().fold((0, 0, 0), |acc, j| {
        (acc.0 + j.0, acc.1 + j.1, acc.2 + j.2)
    });
    let medidos = 60usize;
    let por_quadro = bytes as f64 / medidos as f64;
    let aloc_por_quadro = n_aloc as f64 / medidos as f64;
    let liquido_j1 = janelas[0].1 as i64 - janelas[0].2 as i64;
    let liquido_j2 = janelas[1].1 as i64 - janelas[1].2 as i64;
    eprintln!(
        "B4: {medidos} quadros overlay: {n_aloc} alocações ({aloc_por_quadro:.1}/quadro), \
         {bytes} B brutos ({por_quadro:.0} B/quadro), líquido janela1 {liquido_j1} B, janela2 {liquido_j2} B"
    );
    // Há alocações por quadro (PARCIAL, não zero): o clone do quadro
    // (640x480x3 = 921.600 B) acontece 1x/quadro no `corrigir`.
    assert!(aloc_por_quadro > 0.0, "zero alocações — o B4 estaria resolvido");
    assert!(
        por_quadro >= 921_600.0,
        "esperava >= 921.600 B/quadro (1 clone de quadro); mediu {por_quadro:.0}"
    );
    // Sem fuga em regime estacionário: o líquido da 2.ª janela é ~0
    // (os temporários são libertados dentro do quadro). A 1.ª janela
    // só se regista — ainda pode levar com o fim do aquecimento.
    assert!(
        liquido_j2.abs() < 2_000_000,
        "líquido da janela estacionária demasiado alto: {liquido_j2} B (janela1: {liquido_j1} B)"
    );
}

#[test]
fn b4_overlay_hotspot_tempo() {
    // DIAGNÓSTICO (consolidação Fase 3): onde está o custo do overlay?
    // A M1 mediu o overlay a 38,8 ms de média (6/7 vídeos acima de
    // 33 ms) contra 29,0 ms do geométrico. Compara-se o `corrigir`
    // sobre os MESMOS landmarks do v02 (30 quadros, 2 repetições,
    // usa-se o mínimo — menos contaminado pelo escalonador) em 3
    // configurações:
    //   (a) geometrico, contato on — base (disco rígido);
    //   (b) overlay, contato off — clone do quadro + bookkeeping,
    //       sem desenhar nada (o fade leva a força a 0);
    //   (c) overlay, contato on — desenho em camadas + fade + máquina.
    // (c)-(b) = custo do desenho em camadas; (b) = custo fixo do
    // `corrigir`. Medem-se também as alocações por quadro de cada
    // configuração (contador do processo, `--test-threads=1`).
    // Sem asserts de tempo — é medição, não regressão: só se afirma
    // que as 3 configurações produzem quadros 640x480.
    let dumps = ler_dump("landmarks_v02_olhando_tela.bin");
    let detetados: Vec<&Vec<Ponto>> = dumps.iter().filter_map(|o| o.as_ref()).collect();
    assert!(detetados.len() >= 60, "v02 devia ter >= 60 quadros com rosto");
    let quadro = quadro_gradiente();
    let medir = |modo: Modo, contato: bool| -> (f64, f64) {
        let mut corr = novo_corretor(modo);
        corr.definir_contato(contato);
        let mut tempo = 0.0f64;
        // Aquecimento (10 quadros): estabilizar buffers e, no overlay
        // com contato off, deixar a força cair a 0 antes de medir.
        for p in detetados.iter().take(10) {
            let pe = reescalar(p, 960, 540);
            corr.corrigir(&quadro, Some(&pe), tempo);
            tempo += 1.0 / 30.0;
        }
        let mut melhor_ms = f64::INFINITY;
        let mut melhor_aloc = 0.0f64;
        for _ in 0..2 {
            let (a0, b0, _) = ler_contador();
            let inicio = Instant::now();
            for p in detetados.iter().skip(10).take(30) {
                let pe = reescalar(p, 960, 540);
                let s = corr.corrigir(&quadro, Some(&pe), tempo);
                assert_eq!((s.largura, s.altura), (640, 480));
                tempo += 1.0 / 30.0;
            }
            let ms = inicio.elapsed().as_secs_f64() * 1000.0 / 30.0;
            let (a1, b1, _) = ler_contador();
            let aloc = (a1 - a0) as f64 / 30.0;
            // O bruto em bytes inclui o `reescalar` do teste; as
            // ALOCAÇÕES (nº) são comparáveis entre configurações.
            let _ = (b0, b1);
            if ms < melhor_ms {
                melhor_ms = ms;
                melhor_aloc = aloc;
            }
        }
        (melhor_ms, melhor_aloc)
    };
    let (geo_ms, geo_aloc) = medir(Modo::Geometrico, true);
    let (ov_off_ms, ov_off_aloc) = medir(Modo::Overlay, false);
    let (ov_on_ms, ov_on_aloc) = medir(Modo::Overlay, true);
    eprintln!(
        "B4-hotspot (corrigir, v02, ms/quadro, melhor de 2): geometrico {geo_ms:.2} ({geo_aloc:.0} aloc/q), \
         overlay contato-off {ov_off_ms:.2} ({ov_off_aloc:.0} aloc/q), overlay contato-on {ov_on_ms:.2} ({ov_on_aloc:.0} aloc/q); \
         desenho-em-camadas ~= {:.2} ms/quadro",
        ov_on_ms - ov_off_ms
    );
}

#[test]
fn b4_sitios_de_alocacao_quantificados() {
    // Quantificação por leitura (a decisão é pela medição da M1):
    // - clone do MapaFluxo: 3*64*96 f32 = 73.728 B, POR OLHO, mas SÓ
    //   quando a rede pessoal existe (sessao_redesenho.is_some()).
    let correcao = include_str!("../src/correcao.rs");
    assert!(correcao.contains(
        "let mut mapa_modelo = self.mapas[i].as_ref().unwrap().clone();"
    ));
    assert!(correcao.contains(
        "if reutilizar && self.sessao_redesenho.is_some() && self.usar_redesenho {"
    ));
    // - VecDeque nova por chamada de morfologia (deslizar_extremo).
    assert!(correcao.contains("let mut deque: VecDeque<usize> = VecDeque::new();"));
    // - cor_pele: 3 Vec por bochecha + amostras + vs por canal.
    assert!(correcao.contains("let mut amostras: Vec<[f32; 3]> = Vec::new();"));
    assert!(correcao.contains("let mut rs = Vec::new();"));
    // - overlay: ~10 Vec por olho por quadro.
    let overlay = include_str!("../src/overlay.rs");
    assert!(overlay.contains("let mut dist_orig = vec![0.0f32; w_c * h_c];"));
    assert!(overlay.contains("let mut desenhado = recorte.clone();"));
    // - o clone do quadro, 1x/quadro, em todos os caminhos do corrigir.
    assert!(correcao.contains("return quadro.clone();"));
    // O clone do mapa NÃO corre aqui: meu_modelo.onnx não existe.
    assert!(!Path::new("modelos/meu_modelo.onnx").exists());
    assert!(!Path::new(
        "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/meu_modelo.onnx"
    )
    .exists());
    // Tamanho do mapa: CAIXA 96x64 (overlay.rs) -> 3*64*96*4 B.
    assert!(overlay.contains("pub const CAIXA_LARG: f64 = 96.0;"));
    assert!(overlay.contains("pub const CAIXA_ALT: f64 = 64.0;"));
    assert_eq!(3 * 64 * 96 * 4, 73_728);
}

// ---------------------------------------------------------------------------
// B5 — troca de fonte que falha retenta a cada quadro e a janela mente
// ---------------------------------------------------------------------------

#[test]
fn b5_fonte_que_falha_nao_retenta_e_sai_limpo() {
    // Uma fonte que não abre: o programa tenta 1x (pedida) + 1x
    // (webcam de reserva) e SAI com erro — não fica a retentar.
    garantir_ort();
    let bin = env!("CARGO_BIN_EXE_contato_visual");
    let run_dir = Path::new(BASE).join("contato-visual/tmp_build/buracos_fase3_run");
    std::fs::create_dir_all(&run_dir).unwrap();
    let inicio = Instant::now();
    let saida = Command::new(bin)
        .arg("--video")
        .arg("/tmp/buracos_fase3_video_inexistente.mp4")
        .env("ORT_DYLIB_PATH", ORT_DYLIB)
        .current_dir(&run_dir)
        .output()
        .expect("correr o binário");
    let duracao = inicio.elapsed();
    assert!(
        duracao < Duration::from_secs(20),
        "demorou {duracao:?} — parece retentar a fonte"
    );
    assert_ne!(saida.status.code(), Some(0), "devia falhar sem fonte");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        erro.contains("Nao consegui abrir nenhuma fonte de video"),
        "erro esperado em falta: {erro}"
    );
    // Só UM aviso de troca falhada (não 12x como no Python).
    assert_eq!(
        erro.matches("nao consegui trocar a fonte").count(),
        0,
        "o binário não devia tentar trocar em arranque: {erro}"
    );
}

#[test]
fn b5_troca_so_a_pedido_e_rotulo_e_a_fonte_real_estrutural() {
    let main = include_str!("../src/main.rs");
    // A troca só dispara pelo pedido `trocar_fonte` (nunca pelos
    // persistentes fonte/arquivo_video/camera).
    assert!(main.contains("só o pedido `trocar_fonte` troca"));
    assert!(main.contains("if let Some(alvo) = &pedidos.trocar_fonte {"));
    // Sem retry: a falha guarda o aviso e mantém a atual.
    assert!(main.contains("nao consegui trocar a fonte ({erro}); mantive a atual"));
    // O rótulo é a fonte REAL (definir_fonte_real com fonte_real()).
    assert!(main.contains("app.definir_fonte_real(fonte_real.clone(), camera_idx);"));
    assert!(main.contains("fn fonte_real(&self) -> Fonte"));
    // A UI mostra a fonte real que o loop lhe entrega.
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("B5: o rótulo mostra a fonte REAL"));
    assert!(ui.contains("Câmera atual: {}  |  fonte: {}"));
}

// ---------------------------------------------------------------------------
// B6 — botão Câmera 1 em modo arquivo reinicia o vídeo
// ---------------------------------------------------------------------------

#[test]
fn b6_botoes_de_camera_desabilitados_em_modo_arquivo() {
    let ui = include_str!("../src/ui.rs");
    // Botões desabilitados quando a fonte pedida é arquivo.
    assert!(ui.contains("let em_arquivo = desejo.fonte == \"arquivo\";"));
    assert!(ui.contains(".add_enabled(!em_arquivo, egui::Button::new(format!(\"Câmera {i}\")))"));
    assert!(ui.contains("B6: em modo arquivo os botões não fazem nada"));
    // O loop também ignora o pedido quando a fonte pedida já é a atual.
    let main = include_str!("../src/main.rs");
    assert!(main.contains("if nova == self.fonte.fonte_real() {"));
    assert!(main.contains("quando a fonte pedida já é a atual (B6)"));
}

// ---------------------------------------------------------------------------
// B7 — rótulos real/efeito cobertos pelo texto de estado
// ---------------------------------------------------------------------------

#[test]
fn b7_rotulos_real_efeito_sem_sobreposicao() {
    let ui = include_str!("../src/ui.rs");
    // Os rótulos vivem na prévia (desenhar_previa), com fundo escuro,
    // nos cantos de cima da imagem.
    assert!(ui.contains("B7: rótulos da tela dividida nos cantos de cima da imagem."));
    assert!(ui.contains("(\"real\", egui::Align2::LEFT_TOP)"));
    assert!(ui.contains("(\"efeito\", egui::Align2::RIGHT_TOP)"));
    assert!(ui.contains("p.rect_filled(fundo_rect, 2.0, fundo);"));
    // O texto de estado vive no painel (secção Estado), nunca por cima
    // da prévia: a prévia não recebe texto de estado.
    assert!(ui.contains("egui::CollapsingHeader::new(\"Estado\")"));
    assert!(ui.contains("vive no painel (secção Estado), nunca por cima da prévia."));
    // O `compor_previa` do main não desenha texto nenhum (só pixels).
    let main = include_str!("../src/main.rs");
    assert!(main.contains("\"efeito\" NÃO são desenhados aqui: a UI desenha-os por"));
    assert!(!main.contains("layout_no_wrap"), "texto desenhado no main.rs");
}

// ---------------------------------------------------------------------------
// B8 — menu de perfil em branco na abertura
// ---------------------------------------------------------------------------

#[test]
fn b8_perfil_ativo_na_abertura_nunca_em_branco() {
    // O padrão (nvidia-20-30) deriva-se dos ângulos do config.
    assert_eq!(ui::perfil_de_config(&Config::default()), "nvidia-20-30");
    // Cada perfil dos PERFIS é reconhecido pelos seus ângulos.
    for (nome, (vt, vz, lt, lz)) in ui::PERFIS {
        let mut cfg = Config::default();
        cfg.vertical_total = vt;
        cfg.vertical_zero = vz;
        cfg.lado_total = lt;
        cfg.lado_zero = lz;
        assert_eq!(ui::perfil_de_config(&cfg), nome, "perfil {nome}");
        // ... e o desejo inicial mostra-o (nunca "").
        let d = DesejoUi::da_config(&cfg);
        assert_eq!(d.perfil_ativo, nome);
        assert!(!d.perfil_ativo.is_empty());
    }
    // Ângulos sem correspondência caem no padrão — nunca em branco.
    let mut cfg = Config::default();
    cfg.vertical_total = 99.0;
    assert_eq!(ui::perfil_de_config(&cfg), "nvidia-20-30");
    assert!(!DesejoUi::da_config(&cfg).perfil_ativo.is_empty());
}

// ---------------------------------------------------------------------------
// B9 + B10 — medição nos 7 vídeos (dumps da Fase 1, 640x480)
// ---------------------------------------------------------------------------

/// Corre o `corrigir` sobre os dumps de um vídeo e devolve, por quadro
/// com detecção: (dist_centro, fora_centro, largura_media_olho,
/// rosto_pequeno, corrigiu). `corrigiu` = `corrigindo()` — algum olho
/// foi corrigido neste quadro (a regra B10 usa-o).
fn medir_video(
    video: &str,
    dump: &str,
    larg: u32,
    alt: u32,
    fps: f64,
    modo: Modo,
) -> Vec<(f64, bool, f64, bool, bool)> {
    let dumps = ler_dump(dump);
    let n = dumps.len();
    let mut corr = novo_corretor(modo);
    corr.definir_contato(true);
    let quadro = quadro_gradiente();
    let mut tempo = 0.0f64;
    let mut out = Vec::new();
    for q in 0..n {
        let Some(p) = &dumps[q] else {
            tempo += 1.0 / fps;
            continue;
        };
        let pe = reescalar(p, larg, alt);
        let largura_media =
            (contato::largura_olho(&pe, 0) + contato::largura_olho(&pe, 1)) / 2.0;
        let _ = corr.corrigir(&quadro, Some(&pe), tempo);
        out.push((
            corr.estatisticas().dist_centro,
            corr.rosto_fora_centro(),
            largura_media,
            corr.rosto_pequeno(),
            corr.corrigindo(),
        ));
        tempo += 1.0 / fps;
    }
    let _ = video;
    out
}

#[test]
fn b9_centralize_o_rosto_taxa_nos_7_videos() {
    // Regra do Rust (correcao.rs:1841-1846): entra > 60 px (a 640),
    // sai < 48 px (0,8x). Os vídeos são enquadrados fora do centro
    // (BURACOS §3 B9) — a taxa continua alta neles; o que mudou é a
    // histerese (não tremeluzir) e o v06 centrado ficar a 0%.
    let mut tabela = String::new();
    for (nome, dump, larg, alt, fps) in VIDEOS_DUMP {
        let med = medir_video(nome, dump, larg, alt, fps, Modo::Geometrico);
        let total = med.len() as f64;
        if total == 0.0 {
            // v01 tem 0,8% de detecção: nos primeiros 60 quadros pode
            // não haver nenhum rosto — sem medida, não é falha.
            tabela.push_str(&format!("{nome}: sem detecção nos quadros do dump\n"));
            continue;
        }
        let fora = med.iter().filter(|m| m.1).count() as f64;
        let dist_media = med.iter().map(|m| m.0).sum::<f64>() / total;
        let pct = if total > 0.0 { fora / total * 100.0 } else { 0.0 };
        tabela.push_str(&format!(
            "{nome}: {}/{} quadros fora do centro ({pct:.1}%), dist média {dist_media:.0} px\n",
            fora as usize,
            med.len()
        ));
        if nome == "v06" {
            assert!(
                pct < 10.0,
                "v06 é o vídeo centrado (11-26 px no BURACOS) e devia ficar ~0%: {pct:.1}%"
            );
        }
        if nome == "v02" || nome == "v04" {
            // Vídeos com o rosto longe do centro (96-142 px no BURACOS).
            assert!(
                dist_media > 60.0,
                "{nome}: dist média {dist_media:.0} px devia ser > 60 px"
            );
        }
    }
    eprintln!("B9 taxas (modo geometrico, dumps Fase 1 -> 640x480):\n{tabela}");
}

#[test]
fn b9_histerese_entra_acima_sai_abaixo_de_80() {
    // Histerese exata: entra > 60 px, fica entre 48 e 60, sai < 48 px.
    let mut corr = novo_corretor(Modo::Geometrico);
    corr.definir_contato(true);
    let quadro = quadro_gradiente();
    let mut tempo = 0.0f64;
    let passo = |corr: &mut Corretor, x195: f32, tempo: &mut f64| {
        let pts = pontos_com_195(x195, 240.0);
        let _ = corr.corrigir(&quadro, Some(&pts), *tempo);
        *tempo += 1.0 / 30.0;
        corr.rosto_fora_centro()
    };
    assert!(!passo(&mut corr, 320.0, &mut tempo), "centrado devia ser false");
    assert!(passo(&mut corr, 320.0 + 100.0, &mut tempo), "100 px devia entrar");
    assert!(
        passo(&mut corr, 320.0 + 55.0, &mut tempo),
        "55 px (entre 48 e 60) devia FICAR ligado"
    );
    assert!(
        !passo(&mut corr, 320.0 + 47.0, &mut tempo),
        "47 px (< 48) devia sair"
    );
    assert!(
        !passo(&mut corr, 320.0 + 55.0, &mut tempo),
        "55 px devia FICAR desligado (só reentra > 60)"
    );
    assert!(passo(&mut corr, 320.0 + 61.0, &mut tempo), "61 px devia reentrar");
    // O limite é o landmark 195 ao centro, 60 px a 640 (config).
    assert_eq!(Config::default().centro_limite_px, 60.0);
    assert!((contato::distancia_centro(&pontos_com_195(420.0, 240.0), 640, 480) - 100.0).abs() < 1e-3);
}

#[test]
fn b10_rosto_pequeno_so_sem_correcao() {
    // v05: olho médio ~12 px a 640 (bruto em ~100% dos quadros) e o
    // warp/geometrico corrige — o aviso NÃO pode disparar nesses quadros.
    let med = medir_video("v05", "landmarks_v05_oculos_tela.bin", 960, 540, 25.0, Modo::Geometrico);
    let total = med.len() as f64;
    let bruto = med.iter().filter(|m| m.2 < 18.0).count() as f64;
    let aviso = med.iter().filter(|m| m.3).count() as f64;
    let corrigiu = med.iter().filter(|m| m.4).count() as f64;
    // Invariante da regra (correcao.rs:2164): aviso = bruto && !corrigiu.
    let violacao = med.iter().filter(|m| m.3 && m.4).count();
    eprintln!(
        "B10 v05 geometrico: {}/{} quadros bruto olho<18px ({:.1}%), {}/{} corrigidos ({:.1}%), aviso em {}/{} ({:.1}%)",
        bruto as usize, med.len(), bruto / total * 100.0,
        corrigiu as usize, med.len(), corrigiu / total * 100.0,
        aviso as usize, med.len(), aviso / total * 100.0
    );
    assert!(
        bruto / total > 0.5,
        "v05 devia ter o olho bruto pequeno na maioria dos quadros"
    );
    assert_eq!(violacao, 0, "aviso disparou em quadros CORRIGIDOS (B10)");
    // A regra exata (correcao.rs:2164): aviso = bruto && !corrigiu.
    // Aqui o bruto é 100%, por isso o aviso tem de ser EXATAMENTE
    // os quadros não corrigidos — nem mais (o bug do B10) nem menos.
    // No geométrico o aviso é 25% (15/60) porque o geométrico NÃO
    // aplica em 15 quadros (outra questão — não é o B10); no warp
    // (o modo do BURACOS) o aviso cai para 3,3% — ver o ficheiro warp.
    assert_eq!(
        aviso as usize,
        (total - corrigiu) as usize,
        "o aviso não é exatamente bruto && !corrigiu"
    );
}

// (O B10 em modo warp com a sessão de verdade está no
// `buracos_fase3_warp.rs` — ficheiro/processo separado, porque o `ort`
// só permite um ambiente por processo e neste ficheiro o ambiente já
// está gasto pelos testes anteriores; aqui o "warp" caía para o
// geométrico. A regra é a mesma nos dois modos — ver o relatório.)

// ---------------------------------------------------------------------------
// B11 — aviso de pouca luz em vídeo normal (fechado por documentação)
// ---------------------------------------------------------------------------

#[test]
fn b11_regra_dele_dispara_a_040_em_video_normal() {
    // A fórmula é a média simples (r+g+b)/3 e o limiar é 0,5 — a
    // MESMA do Python e DELE. Confirmado por medição nos vídeos
    // (ffmpeg, 20 amostras 160x90): v01 0,434 / v02 0,410 / v03 0,496 /
    // v04 0,399 / v05 0,646 / v06 0,192 / v07 0,287 — 6 de 7 vídeos
    // normais ficam abaixo de 0,5, por isso o aviso dispara neles
    // (comportamento DELE, não divergência — VRF-1 fechou por doc).
    let mut quadro = Quadro::novo(4, 4);
    quadro.rgb.fill(102); // 102/255 = 0,40 (o v04)
    assert!((overlay::luz_media(&quadro) - 0.40).abs() < 0.01);
    assert!(overlay::luz_media(&quadro) < 0.5, "v04 (0,40) dispara o aviso");
    quadro.rgb.fill(165); // 0,647 (o v05) — não dispara
    assert!(overlay::luz_media(&quadro) > 0.5, "v05 (0,65) não dispara");
    quadro.rgb.fill(51); // 0,20 (o v06, escuridão de verdade)
    assert!(overlay::luz_media(&quadro) < 0.5);
    // O aviso é SÓ aviso (não ajusta brilho): o `corrigir` não muda
    // nenhum brilho por causa da luz — o código só regista o flag.
    let correcao = include_str!("../src/correcao.rs");
    assert!(correcao.contains("self.aviso_luz_baixa = luz < 0.5;"));
    assert!(correcao.contains("sendo só aviso: não ajusta brilho (fator_auto = 1,0 sempre)"));
}

// ---------------------------------------------------------------------------
// B12 — tecla E, botão, checkbox G e tecla G bloqueados na contagem
// ---------------------------------------------------------------------------

#[test]
fn b12_e_botao_e_g_bloqueados_na_contagem() {
    // `em_contagem` é a trava que o botão, o checkbox G e as teclas
    // E/G consultam.
    let cfg = Config::default();
    let estado = std::sync::Arc::new(std::sync::Mutex::new(DesejoUi::da_config(&cfg)));
    let mut app = AppContatoVisual::nova(&cfg, estado);
    assert!(!app.em_contagem(), "sem contagem ao abrir");
    app.atualizar_contagem(Some(299.0), false);
    assert!(app.em_contagem(), "299 s restantes = em contagem");
    app.atualizar_contagem(Some(0.0), false);
    assert!(!app.em_contagem(), "0 s = contagem terminada");
    app.atualizar_contagem(Some(150.0), true); // cortou
    assert!(!app.em_contagem(), "cortou = botão volta a valer");
    // O botão usa `add_enabled(!contando)`, o checkbox G usa
    // `add_enabled(!contando, egui::Checkbox::new(...))`, e as
    // teclas E e G `if !em_contagem()`.
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("let contando = self.em_contagem();"));
    assert!(ui.contains("if ui.add_enabled(!contando, egui::Button::new(rotulo)).clicked()"));
    assert!(ui.contains(
        ".add_enabled(!contando, egui::Checkbox::new(&mut ligado, \"Contato ligado (G)\"))"
    ));
    assert!(ui.contains("if !self.em_contagem() {"));
    // A tecla G tem a sua própria guarda (não cai no `if` do E).
    assert!(ui.contains("B12: bloqueada durante a contagem, como o checkbox"));
    // O comportamento antigo (G a funcionar na contagem, a pausar)
    // foi RETIRADO por decisão do Silvio ~21:05 — nenhuma menção
    // dele pode restar no código.
    assert!(!ui.contains("continua a funcionar"));
    // A contagem vem da MÁQUINA (não de um proxy): o loop entrega
    // `contagem_restante` da `MaquinaContato` ao `atualizar_contagem`.
    let main = include_str!("../src/main.rs");
    assert!(main.contains("app.atualizar_contagem(contagem, self.corte_aplicado);"));
    assert!(main.contains("if self.maquina.contagem_ativa {"));
}

// ---------------------------------------------------------------------------
// B13 — mensagem da câmera virtual engana no Linux
// ---------------------------------------------------------------------------

#[test]
fn b13_mensagem_da_camera_virtual_e_o_estado_real() {
    let cfg = Config::default();
    // No Linux não há backend OBS/UnityCapture: abrir falha com a
    // orientação certa (modprobe v4l2loopback), NÃO "instale o OBS".
    // (`CameraVirtual` não implementa `Debug`, por isso o `match`.)
    let msg = match CameraVirtual::abrir(&cfg) {
        Ok(_) => panic!("a câmera virtual devia falhar no Linux"),
        Err(e) => e.to_string(),
    };
    assert!(msg.contains("modprobe v4l2loopback"), "orientação Linux: {msg}");
    assert!(
        !msg.contains("Instale o OBS Studio"),
        "a mensagem do B13 voltou: {msg}"
    );
    // A desligada diz a verdade: indisponível + motivo + só a prévia.
    let desligada = CameraVirtual::desligada(
        BackendVirtual::Auto,
        None,
        Some(msg.clone()),
    );
    let estado = desligada.mensagem_estado();
    assert!(estado.contains("indisponível"), "estado: {estado}");
    assert!(estado.contains("v4l2loopback"), "estado sem o motivo: {estado}");
    assert!(estado.contains("só a prévia"), "estado: {estado}");
    assert!(!estado.contains("ativa"), "diz ativa sem estar: {estado}");
    // Sem motivo, diz desligada (nunca mente).
    let sem_motivo = CameraVirtual::desligada(BackendVirtual::Obs, None, None);
    assert_eq!(
        sem_motivo.mensagem_estado(),
        "Câmera virtual desligada (só a prévia)."
    );
    // Enviar numa desligada é no-op (não rebenta o loop).
    let mut d = CameraVirtual::desligada(BackendVirtual::Auto, None, Some(msg));
    let quadro = Quadro::novo(640, 480);
    assert!(d.enviar(&quadro).is_ok());
}

// ---------------------------------------------------------------------------
// B14–B17 — SÓ E8 (sem webcam / Windows / GPU aqui)
// ---------------------------------------------------------------------------

#[test]
fn b14_troca_de_camera_so_e8_sem_webcam_aqui() {
    // NÃO TESTADO aqui: não há /dev/video* nem webcam neste servidor.
    assert!(!Path::new("/dev/video0").exists(), "havia webcam afinal?");
    assert!(
        Webcam::listar().is_empty(),
        "listar() devolveu câmaras: {:?}",
        Webcam::listar()
    );
    // O código existe (botões 0-3 na UI, Camera::abrir com 3 tentativas).
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("for i in 0..4u32"));
    let webcam = include_str!("../src/webcam.rs");
    assert!(webcam.contains("pub fn abrir(indice: u32, resolucao: Resolucao)"));
    eprintln!("B14 NÃO TESTADO: sem webcam aqui; fechar no PC do Tony (E8).");
}

#[test]
fn b15_camera_virtual_ao_vivo_so_e8() {
    // NÃO TESTADO aqui: a câmera virtual só abre no Windows.
    assert!(cfg!(not(target_os = "windows")));
    assert!(CameraVirtual::abrir(&Config::default()).is_err());
    eprintln!("B15 NÃO TESTADO: sem backend virtual no Linux; fechar no PC do Tony (E8).");
}

#[test]
fn b16_fechar_pelo_x_e_dialogo_so_e8() {
    // O X pede `sair` (o loop lê-o) — mas sem gestor de janelas aqui
    // o clique no X não pode ser feito; o diálogo nativo não existe
    // (sem `rfd` no Cargo.toml — decisão do coordenador).
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("if ctx.input(|i| i.viewport().close_requested()) {"));
    assert!(ui.contains("self.pedir_sair();"));
    let cargo = include_str!("../Cargo.toml");
    assert!(!cargo.contains("rfd"), "rfd apareceu no Cargo.toml?");
    assert!(ui.contains("o diálogo nativo só existe no Windows (E8)"));
    eprintln!("B16 NÃO TESTADO: sem gestor de janelas aqui; fechar no Windows (E8).");
}

#[test]
fn b17_tudo_o_que_precisa_de_webcam_windows_gpu_so_e8() {
    // Por definição (regra A16): este servidor é Linux, sem webcam,
    // sem GPU, sem DISPLAY — tudo o que precisa disso é E8.
    assert!(cfg!(target_os = "linux"));
    assert!(std::env::var("DISPLAY").is_err() || std::env::var("DISPLAY").unwrap().is_empty());
    assert!(!Path::new("/dev/video0").exists());
    eprintln!("B17 NÃO TESTADO: latência/p90 reais, calibração ao vivo, oclusão real — PC do Tony (E8).");
}

// ---------------------------------------------------------------------------
// B18 — tecla M sem retorno quando o modelo não existe
// ---------------------------------------------------------------------------

#[test]
fn b18_tecla_m_avisa_quando_nao_ha_modelo() {
    // `meu_modelo.onnx` não existe em lado nenhum (local nem fallback).
    assert!(!Path::new("modelos/meu_modelo.onnx").exists());
    assert!(!Path::new(
        "/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/meu_modelo.onnx"
    )
    .exists());
    // A tecla M avisa em vez de calar (ui.rs) e o arranque cai para o
    // geométrico com aviso quando o warp não existe (main.rs).
    let ui = include_str!("../src/ui.rs");
    assert!(ui.contains("Meu modelo não encontrado — a tecla M não muda nada (B18)."));
    let main = include_str!("../src/main.rs");
    assert!(main.contains("AVISO (B18): o modelo do warp (modelos/warp.onnx) nao foi"));
    // O `warp.onnx` EXISTE aqui (fallback teste-02), por isso o modo
    // warp arranca — a queda para o geométrico sem modelo não é
    // testável neste servidor sem apagar o modelo (não se apaga).
    assert!(Config::caminho_warp().exists(), "warp.onnx devia existir");
    // Sem o modelo pessoal, o `Corretor` corre na mesma (sessão None)
    // e a correção aplica (warp ou geométrico de reserva).
    let mut corr = novo_corretor(Modo::Warp);
    corr.definir_contato(true);
    let quadro = quadro_gradiente();
    let dumps = ler_dump("landmarks_v02_olhando_tela.bin");
    let mut aplicou = false;
    let mut tempo = 0.0f64;
    for p in dumps.iter().filter_map(|o| o.as_ref()).take(30) {
        let pe = reescalar(p, 960, 540);
        let _ = corr.corrigir(&quadro, Some(&pe), tempo);
        if corr.corrigindo() {
            aplicou = true;
            break;
        }
        tempo += 1.0 / 30.0;
    }
    assert!(aplicou, "a correção não aplicou em 30 quadros do v02 em warp");
}
