//! Entrada do programa — O LOOP PRINCIPAL (frente M).
//!
//! Tradução do `main` do Python v1.2 (`contato_visual.py`, 2533+,
//! SOMENTE LEITURA), com o `aplicar_ui` (2453) e o `compor_previa`
//! (2155) embutidos aqui. Nada deste ficheiro corre no Python; tudo
//! o que ele faz é o que o Python fazia, com as correções B1–B18.
//!
//! ARQUITETURA (decisões do coordenador + contrato com a frente U):
//! - O LOOP PRINCIPAL corre na thread do `main`. É ele que abre a
//!   fonte e chama o detector — o detector é chamado de UMA thread só
//!   (B1) e a câmera (`nokhwa`, sem `output-threaded`) vive na thread
//!   que a abriu. Não se criam threads para o detector nem para a
//!   câmera. (O gravador já tem a sua thread própria, dentro de
//!   `gravacao.rs`.)
//! - A INTERFACE corre no `main` (thread principal), com o
//!   `eframe::run_native` — o winit 0.30 exige o loop de eventos na
//!   thread principal e ENTRA EM PÂNICO fora dela (P0-3, Fase 3:
//!   antes corria na thread `"interface"` e o pânico matava só a
//!   thread, sem sequer imprimir o aviso). O LOOP PRINCIPAL corre
//!   numa thread à parte (`"loop"`, `Programa::rodar` — já estava
//!   isolado). Se o `run_native` falhar (sem DISPLAY no Linux, ou
//!   pânico do winit), o `main` apanha o erro/pânico, imprime o
//!   aviso e segue SEM interface, à espera que o loop termine —
//!   como o Python seguia sem a janela de controle. Quando o loop
//!   termina (Q/Esc, fim de `--max-quadros`/`--uma-passagem`,
//!   SIGINT, fonte morta), põe `sair` no desejo partilhado e a UI
//!   fecha a janela sozinha no próximo quadro (o `ui()` já fecha
//!   quando `sair` está marcado — `escrever_desejo` nunca toca nos
//!   pedidos de uma só vez, por isso nada o apaga). Se a janela for
//!   fechada primeiro, o `main` põe `sair` e espera pelo loop.
//! - A `AppContatoVisual` vive num `Arc<Mutex<...>>` partilhado entre
//!   as duas threads: a thread da interface corre o `update` através
//!   do adaptador `AppPartilhada`, e o loop chama os setters da UI
//!   (`mostrar_previa`, `escrever_status`, `definir_fonte_real`,
//!   ...) trancando o mesmo mutex, UMA VEZ por quadro. É isto que o
//!   contrato da frente U descreve ("a cada quadro o loop chama ...").
//! - O desejo do utilizador viaja no `EstadoUi` (`Arc<Mutex<DesejoUi>>`):
//!   a UI escreve, o loop lê UMA VEZ por quadro (B2) e zera os pedidos
//!   de uma só vez no mesmo trinco (ler + zerar é atómico).
//!
//! INVARIANTE DOS TRINCOS (para não haver deadlock): o loop NUNCA
//! segura o trinco do `EstadoUi` enquanto adquire o trinco da App.
//! Ele lê/zera o desejo (trinco do `EstadoUi`, microssegundos, e
//! larga-o) e só depois tranca a App para os setters. O `update` da
//! UI faz o contrário (segura a App e tranca o `EstadoUi` dentro),
//! mas isso é seguro porque ninguém faz o inverso.
//!
//! REGRAS DO LOOP (BURACOS_V12.md):
//! - B1: janela única, sempre. NÃO EXISTE `--duas-janelas`: passar
//!   esse argumento é erro com mensagem. Detector novo por vídeo
//!   (ao trocar de ARQUIVO; entre webcams o relógio é o mesmo).
//! - B2: o desejo da UI é lido UMA VEZ por quadro; as teclas vivem
//!   SÓ na UI. Exceção documentada: no corte da contagem o loop
//!   escreve `estado_contato = Nao` / `ligado = false` de volta no
//!   `DesejoUi` (o equivalente ao `desligar_contato()` do Python) —
//!   e reafirma-o por 200 ms, porque um clone da UI feito antes do
//!   corte podia repor o valor antigo por um quadro. O loop nunca
//!   escreve mais nada nos persistentes.
//! - B3: o `dt` tem teto de 0,1 s, sempre (também dentro de
//!   `MaquinaContato::atualizar`, pela frente P1).
//! - B5: a troca de fonte que falha NÃO é tentada de novo — fica a
//!   fonte atual e o aviso; só um novo pedido da UI tenta outra vez.
//!   O rótulo mostra a fonte REAL (`definir_fonte_real`). A troca
//!   nunca se dispara pelos campos persistentes (`fonte` /
//!   `arquivo_video` / `camera`): só o pedido `trocar_fonte` troca —
//!   senão um pedido falhado seria retentado a cada quadro.
//! - B6: em modo arquivo os botões de câmera estão desabilitados na
//!   UI; o loop também ignora um pedido de troca para a fonte que já
//!   está aberta (não reinicia o vídeo).
//! - B12: a tecla E e o botão de estado são bloqueados pela UI
//!   durante a contagem (`em_contagem`); o loop só lhe entrega os
//!   números (`atualizar_contagem`).
//! - B18: sem `warp.onnx`, o modo warp cai para o geométrico com
//!   aviso claro — no arranque e sempre que o utilizador o pedir.
//! - Sair limpo: ao sair, o gravador é parado (o FFmpeg fecha e o
//!   mux final corre), a fonte larga-se (o `Drop` da `FonteVideo`
//!   mata o ffmpeg; o `Drop` do nokhwa fecha a câmera) e o config
//!   é salvo. Sem webcam e sem vídeo, o programa sai com erro claro
//!   em vez de travar.
//!
//! O QUE ESTE FICHEIRO NÃO FAZ (fica noutras frentes):
//! - Não implementa `contato.rs` nem `correcao.rs` (frente P1,
//!   entregue ~18:58, zero `todo!()`): usa SÓ as assinaturas que já
//!   existem. A M-ligação ligou os 4 pontos da P1 aqui (impedimentos
//!   M1–M4 resolvidos — ver o relatório da frente M-ligação).
//! - O contorno do rosto é desenhado AQUI (depois de `corrigir`),
//!   não dentro de `corrigir` — ver o relatório (P1 não o desenhar
//!   lá dentro, para não sair duas vezes).
//! - A prévia é montada AQUI (`compor_previa`: espelhar + tela
//!   dividida + linha do meio). Os rótulos "real"/"efeito" são da UI
//!   (B7), não deste ficheiro.
//!
//! ORDEM (Silvio): compilar/testar SÓ NO FINAL. Este ficheiro foi
//! escrito sem compilar; a compilação é a última etapa da Fase 2.

use contato_visual::camera_virtual::{BackendVirtual, CameraVirtual};
use contato_visual::cli::{analisar_args, Args};
use contato_visual::config::Config;
use contato_visual::contato::MaquinaContato;
use contato_visual::correcao::Corretor;
use contato_visual::deteccao::{Detector, FonteVideo};
use contato_visual::gravacao::GravadorSessao;
use contato_visual::overlay;
use contato_visual::tipos::{escalar_pontos, EstadoContato, Fonte, Medidas, Modo, Ponto, Quadro};
use contato_visual::ui::{self, AppContatoVisual, DesejoUi, EstadoUi};
use contato_visual::webcam::{tamanho_resolucao, Camera};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// Constantes (os números do Python, com a origem)
// ---------------------------------------------------------------------------

/// Quadros seguidos sem imagem até desistir da fonte (o `falhas > 100`
/// do Python).
const FALHAS_MAX: u32 = 100;

/// Teto do `dt` em segundos (B3 — o salto de 5,11 s da v1.2).
const DT_TETO_S: f64 = 0.1;

/// `dt` do primeiro quadro (o `1 / 30` do `corrigir` do Python).
const DT_PRIMEIRO_S: f64 = 1.0 / 30.0;

/// Janela da calibração em segundos: o Python calibra em 2,5 s
/// (`_calibrar`: acaba aos 2,5 s); 3,0 s dá margem para quadros
/// lentos. Durante ela o `corrigir` corre mesmo com o contato
/// desligado (o `corretor.amostras is not None` do Python).
const CALIBRACAO_JANELA_S: f64 = 3.0;

/// Graça do corte da contagem em ms (ver B2 no cabeçalho): durante
/// ela o loop reafirma `estado_contato = Nao` no desejo partilhado,
/// para um clone da UI feito antes do corte não repor o estado
/// antigo por um quadro. 200 ms é impercetível para o utilizador.
const CORTE_GRACA_MS: u64 = 200;

/// Aviso de pouca luz: só nos 5 s iniciais, reavaliado 1x/s (a regra
/// DELE — `luz_media < 0,5`; ver `overlay.rs`, B11). Aos 5 s a
/// corrotina dele desliga os indicadores (A74).
const LUZ_JANELA_S: f64 = 5.0;
const LUZ_INTERVALO_S: f64 = 1.0;

/// Janela do `auto_pular` em quadros (o `quadro_n - desde_auto >= 60`
/// do Python) e os limiares (lento > 28 ms, rápido < 15 ms; o
/// `auto_geometrico` dispara acima de 40 ms).
const AUTO_PULAR_JANELA: u64 = 60;
const AUTO_PULAR_LENTO_MS: f64 = 28.0;
const AUTO_PULAR_RAPIDO_MS: f64 = 15.0;
const AUTO_GEOMETRICO_MS: f64 = 40.0;

/// Amostras de ms/quadro guardadas para o p90 (o Python guardava
/// todas; aqui chega a 600 e descarta-se a metade mais antiga).
const P90_AMOSTRAS_MAX: usize = 600;

/// Largura padrão da prévia (o `previa_largura` 640 da v1.2).
const PREVIA_LARGURA_PADRAO: u32 = 640;

/// Tamanho da janela (vídeo 640 + painel 360 + margens).
const JANELA_LARGURA: f32 = 1024.0;
const JANELA_ALTURA: f32 = 540.0;

/// Trava da cabeça por perfil (o `PERFIS_CABECA` do Python, 720–727:
/// cima_total, cima_zero, lado_total, lado_zero). NÃO existe no
/// `ui.rs` (só lá está o `PERFIS` do alcance) — os valores são os do
/// Python, grau a grau. A frente U tem o `PERFIS`; este é o par dele.
const PERFIS_CABECA: [(&str, (f64, f64, f64, f64)); 4] = [
    ("normal", (20.0, 35.0, 20.0, 35.0)),
    ("amplo", (20.0, 35.0, 20.0, 35.0)),
    ("nvidia", (20.0, 35.0, 20.0, 35.0)),
    ("nvidia-20-30", (15.0, 25.0, 25.0, 30.0)),
];

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// SIGINT (Fase 3, frente M3 — impedimento M8): Ctrl+C para o programa
// com limpeza em vez de o matar sem estatísticas. O handler só marca
// uma flag atómica (é seguro em handler de sinal: não aloca, não
// tranca nada); o loop lê-a uma vez por quadro e sai pelo caminho
// normal (`rodar` → `encerrar`: para o gravador, salva o config e
// imprime as estatísticas finais). Sem `ctrlc` nem `signal-hook`:
// `libc::signal` chega — o `libc` já estava no Cargo.lock.
// ---------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, Ordering};

/// Ctrl+C recebido (marcado pelo handler, lido pelo loop).
static SIGINT_RECEBIDO: AtomicBool = AtomicBool::new(false);

/// Handler de SIGINT: só marca a flag. Nunca chama nada que aloque
/// ou tranque — handlers de sinal não podem.
extern "C" fn ao_sigint(_sinal: libc::c_int) {
    SIGINT_RECEBIDO.store(true, Ordering::SeqCst);
}

/// Instala o handler de SIGINT (uma vez, no arranque do `main`).
fn instalar_sigint() {
    unsafe {
        libc::signal(libc::SIGINT, ao_sigint as *const () as libc::sighandler_t);
    }
}

/// O loop deve parar por Ctrl+C?
fn sigint_pedido() -> bool {
    SIGINT_RECEBIDO.load(Ordering::SeqCst)
}

// Fonte aberta (webcam ou arquivo) — o `abrir_fonte` / `ler_fonte`
// ---------------------------------------------------------------------------

/// Uma fonte aberta. A webcam é a `Camera` do nokhwa (não é `Send`:
/// vive nesta thread); o arquivo é o `FonteVideo` (ffmpeg).
enum FonteAberta {
    Webcam(Camera),
    Arquivo(FonteVideo),
}

impl FonteAberta {
    /// Lê o próximo quadro, ou `None` se a fonte falhou. No arquivo,
    /// o fim normal NÃO devolve `None`: o `FonteVideo` volta ao início
    /// sozinho (como o `ler_fonte` do Python); `None` é a fonte
    /// quebrada de verdade — e quem decide o que fazer é o loop (B5:
    /// nunca reabrir a câmera a cada quadro).
    fn ler_quadro(&mut self) -> Option<Quadro> {
        match self {
            FonteAberta::Webcam(cam) => cam.ler_quadro(),
            FonteAberta::Arquivo(video) => video.ler_quadro(),
        }
    }

    /// A fonte REAL em uso (para o rótulo — B5).
    fn fonte_real(&self) -> Fonte {
        match self {
            FonteAberta::Webcam(cam) => Fonte::Webcam(cam.indice),
            FonteAberta::Arquivo(video) => {
                Fonte::Arquivo(video.caminho().to_string_lossy().into_owned())
            }
        }
    }

    /// Descrição curta para os avisos ("webcam 0 (Nome)" / "arquivo (...)").
    fn descricao(&self) -> String {
        match self {
            FonteAberta::Webcam(cam) => format!("webcam {} ({})", cam.indice, cam.nome),
            FonteAberta::Arquivo(video) => {
                format!("arquivo ({})", video.caminho().display())
            }
        }
    }

    /// Passagens completas pelo arquivo (0 na webcam e enquanto a
    /// primeira passagem corre). O `--uma-passagem` lê-o no loop.
    fn passagens(&self) -> u64 {
        match self {
            FonteAberta::Webcam(_) => 0,
            FonteAberta::Arquivo(video) => video.passagens(),
        }
    }
}

/// Abre a fonte pedida e verifica que ela entrega imagem (o primeiro
/// quadro do Python, descartado — serve para validar a fonte e para o
/// tamanho). Devolve `Err` com o motivo quando não abre ou não
/// entrega imagem; quem chama decide o que fazer (o `main` volta para
/// a webcam no arranque; o loop mantém a atual na troca — B5).
fn abrir_e_verificar(fonte: &Fonte, cfg: &Config) -> Result<FonteAberta, String> {
    let mut aberta = match fonte {
        Fonte::Webcam(indice) => FonteAberta::Webcam(
            Camera::abrir(*indice, cfg.resolucao).map_err(|e| e.to_string())?,
        ),
        Fonte::Arquivo(caminho) => {
            if caminho.trim().is_empty() {
                return Err("modo arquivo sem caminho de video".to_string());
            }
            FonteAberta::Arquivo(
                FonteVideo::abrir(Path::new(caminho)).map_err(|e| e.to_string())?,
            )
        }
    };
    match aberta.ler_quadro() {
        Some(_) => Ok(aberta),
        None => Err("a fonte abriu mas nao entregou imagem".to_string()),
    }
}

/// Abre a câmera virtual, ou devolve uma DESLIGADA com o motivo
/// (B13: a mensagem diz a verdade — nunca "ativa" sem estar).
fn abrir_virtual_ou_desligada(cfg: &Config) -> CameraVirtual {
    match CameraVirtual::abrir(cfg) {
        Ok(v) => v,
        Err(erro) => {
            eprintln!("Aviso: camera virtual indisponivel ({erro}); so a previa.");
            let backend = BackendVirtual::de_config(&cfg.camera_virtual_backend)
                .unwrap_or(BackendVirtual::Auto);
            CameraVirtual::desligada(
                backend,
                cfg.camera_virtual_nome.clone(),
                Some(erro.to_string()),
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Desejo da UI (B2) — ler UMA VEZ por quadro, zerar os pedidos
// ---------------------------------------------------------------------------

/// Os pedidos de uma só vez do `DesejoUi`, já consumidos (o loop age
/// sobre eles e não os volta a ver).
struct Pedidos {
    sair: bool,
    calibrar: bool,
    apagar_calibracao: bool,
    gravar: Option<bool>,
    trocar_fonte: Option<String>,
    perfil: Option<String>,
}

/// Lê o desejo UMA VEZ (um trinco, um clone) e zera os pedidos de uma
/// só vez no MESMO trinco — ler + zerar é atómico, por isso um pedido
/// nunca ressuscita nem um pedido novo é zerado por engano.
fn ler_desejo(estado: &EstadoUi) -> (DesejoUi, Pedidos) {
    let mut d = estado.lock().unwrap_or_else(|e| e.into_inner());
    let copia = d.clone();
    let pedidos = Pedidos {
        sair: d.sair,
        calibrar: d.calibrar,
        apagar_calibracao: d.apagar_calibracao,
        gravar: d.gravar.take(),
        trocar_fonte: d.trocar_fonte.take(),
        perfil: d.perfil.take(),
    };
    d.calibrar = false;
    d.apagar_calibracao = false;
    d.sair = false;
    (copia, pedidos)
}

/// Tranca a App partilhada (mesma política de trinco envenenado da
/// `ui.rs`: usa o valor mesmo que um trinco anterior tenha falhado).
fn travar_app<'a>(app: &'a Arc<Mutex<AppContatoVisual>>) -> MutexGuard<'a, AppContatoVisual> {
    app.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------------------
// Adaptador eframe: a App partilhada corre o `ui` na thread da UI
// ---------------------------------------------------------------------------

/// A `App` que o `eframe::run_native` recebe: tranca a
/// `AppContatoVisual` partilhada e delega-lhe o `ui`. É isto que
/// permite ao loop chamar os setters da UI (`mostrar_previa`, ...)
/// sem a UI deixar de ser dona do desenho.
/// (eframe 0.38: o método do trait é `ui(&mut Ui, &mut Frame)`.)
struct AppPartilhada {
    app: Arc<Mutex<AppContatoVisual>>,
}

impl eframe::App for AppPartilhada {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let mut app = travar_app(&self.app);
        eframe::App::ui(&mut *app, ui, frame);
    }
}

// ---------------------------------------------------------------------------
// Imagem: espelhar, compor a prévia, redimensionar (o `compor_previa`)
// ---------------------------------------------------------------------------

/// Redimensiona um quadro RGB (bilinear, o `INTER_LINEAR` do OpenCV,
/// sem borda refletida — o mesmo da `gravacao.rs`). Devolve o próprio
/// quadro (clonado) quando o tamanho já é o pedido.
///
/// Bilinear SEPARÁVEL (diagnóstico do p90 do v06, 2026-12-05): a conta
/// por píxel é a mesma do `amostrar_bilinear_rgb` antigo, mas os índices
/// de origem e os pesos são pré-calculados UMA vez por coluna (x0, x1,
/// fx) e por linha (y0, y1, fy) — a versão escalar gastava ~13,7 ms por
/// quadro 960×540 → 640×480 e era a maior fase do loop (54% do total
/// no v06 warp); a separável gasta ~7,4 ms e a saída é byte a byte
/// igual (medido em `tests/bench_resize.rs`, 0 bytes a diferir).
fn redimensionar_rgb(quadro: &Quadro, nova_larg: u32, nova_alt: u32) -> Quadro {
    let (w, h) = (quadro.largura, quadro.altura);
    if w == 0 || h == 0 || nova_larg == 0 || nova_alt == 0 {
        return Quadro::novo(nova_larg.max(1), nova_alt.max(1));
    }
    if w == nova_larg && h == nova_alt {
        return quadro.clone();
    }
    let mut saida = Quadro::novo(nova_larg, nova_alt);
    let ex = w as f64 / nova_larg as f64;
    let ey = h as f64 / nova_alt as f64;
    // Pré-cálculo por coluna: (x0, x1, fx) — com o clamp da borda.
    let mut colunas: Vec<(usize, usize, f64)> = Vec::with_capacity(nova_larg as usize);
    for x in 0..nova_larg {
        let sx = ((x as f64 + 0.5) * ex - 0.5).clamp(0.0, w as f64 - 1.0);
        let x0 = sx.floor() as usize;
        let x1 = (x0 + 1).min(w as usize - 1);
        colunas.push((x0, x1, sx - x0 as f64));
    }
    // Pré-cálculo por linha: (y0, y1, fy).
    let mut linhas: Vec<(usize, usize, f64)> = Vec::with_capacity(nova_alt as usize);
    for y in 0..nova_alt {
        let sy = ((y as f64 + 0.5) * ey - 0.5).clamp(0.0, h as f64 - 1.0);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(h as usize - 1);
        linhas.push((y0, y1, sy - y0 as f64));
    }
    let rgb = &quadro.rgb;
    let lw = w as usize;
    for y in 0..nova_alt as usize {
        let (y0, y1, fy) = linhas[y];
        let base_y0 = y0 * lw * 3;
        let base_y1 = y1 * lw * 3;
        let fy1 = 1.0 - fy;
        for x in 0..nova_larg as usize {
            let (x0, x1, fx) = colunas[x];
            let fx1 = 1.0 - fx;
            let b00 = base_y0 + x0 * 3;
            let b10 = base_y0 + x1 * 3;
            let b01 = base_y1 + x0 * 3;
            let b11 = base_y1 + x1 * 3;
            let i = (y * nova_larg as usize + x) * 3;
            for c in 0..3 {
                let v = rgb[b00 + c] as f64 * fx1 * fy1
                    + rgb[b10 + c] as f64 * fx * fy1
                    + rgb[b01 + c] as f64 * fx1 * fy
                    + rgb[b11 + c] as f64 * fx * fy;
                saida.rgb[i + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    saida
}

/// Espelha um quadro na horizontal (o `cv2.flip(..., 1)` do Python:
/// a prévia é espelhada, como um espelho; a câmera virtual NÃO é).
fn espelhar(quadro: &Quadro) -> Quadro {
    let mut saida = Quadro::novo(quadro.largura, quadro.altura);
    let w = quadro.largura;
    for y in 0..quadro.altura {
        for x in 0..w {
            let src = quadro.indice(w - 1 - x, y);
            let dst = saida.indice(x, y);
            saida.rgb[dst] = quadro.rgb[src];
            saida.rgb[dst + 1] = quadro.rgb[src + 1];
            saida.rgb[dst + 2] = quadro.rgb[src + 2];
        }
    }
    saida
}

/// Monta a prévia que aparece na tela (o `compor_previa` do Python,
/// 2155). Sem dividir: o quadro com efeito, espelhado. Dividida:
/// metade esquerda = o quadro original, metade direita = o quadro
/// com efeito, espelhados, com uma linha branca no meio. Os rótulos
/// "real" / "efeito" NÃO são desenhados aqui: a UI desenha-os por
/// cima da imagem (B7 — sem sobreposição com o texto de estado).
/// A câmera virtual continua a mandar o quadro inteiro com efeito.
fn compor_previa(quadro: &Quadro, saida: &Quadro, dividida: bool) -> Quadro {
    let corr = espelhar(saida);
    if !dividida {
        return corr;
    }
    if quadro.largura != saida.largura || quadro.altura != saida.altura {
        return corr;
    }
    let orig = espelhar(quadro);
    let (w, h) = (corr.largura, corr.altura);
    let meio = w / 2;
    let mut previa = corr;
    for y in 0..h {
        for x in 0..meio {
            let src = orig.indice(x, y);
            let dst = previa.indice(x, y);
            previa.rgb[dst] = orig.rgb[src];
            previa.rgb[dst + 1] = orig.rgb[src + 1];
            previa.rgb[dst + 2] = orig.rgb[src + 2];
        }
        // Linha branca de 2 px no meio (o `cv2.line(..., 2)` do Python).
        for x in [meio, meio + 1] {
            if x < w {
                let i = previa.indice(x, y);
                previa.rgb[i] = 255;
                previa.rgb[i + 1] = 255;
                previa.rgb[i + 2] = 255;
            }
        }
    }
    previa
}

// ---------------------------------------------------------------------------
// Utilidades do loop
// ---------------------------------------------------------------------------

/// Média móvel exponencial 0,9/0,1 (o `ms_medio` do Python).
fn ema(atual: f64, novo: f64) -> f64 {
    if atual == 0.0 {
        novo
    } else {
        atual * 0.9 + novo * 0.1
    }
}

/// p90 das amostras (a mesma fórmula do `ms_p90` da `gravacao.rs`).
fn p90(amostras: &[f64]) -> f64 {
    if amostras.is_empty() {
        return 0.0;
    }
    let mut ordenado = amostras.to_vec();
    ordenado.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let indice = ((0.9 * ordenado.len() as f64) as usize).min(ordenado.len() - 1);
    ordenado[indice]
}

fn nome_modo(modo: Modo) -> &'static str {
    match modo {
        Modo::Warp => "warp",
        Modo::Geometrico => "geometric",
        Modo::Overlay => "overlay",
        Modo::TransplanteIris => "transplante",
        Modo::Desligado => "desligado",
    }
}

// ---------------------------------------------------------------------------
// O programa (o loop principal)
// ---------------------------------------------------------------------------

/// Tudo o que o loop precisa, junto. Criado no `main`, corrido em
/// `rodar`, encerrado em `encerrar`.
struct Programa {
    cfg: Config,
    estado: EstadoUi,
    app: Arc<Mutex<AppContatoVisual>>,
    detector: Detector,
    corretor: Corretor,
    maquina: MaquinaContato,
    gravador: GravadorSessao,
    virtual_cam: CameraVirtual,
    fonte: FonteAberta,
    /// Resolução de trabalho da sessão (fixa — o filtro de resolução
    /// "vale na próxima abertura", como diz a UI).
    larg_trab: u32,
    alt_trab: u32,
    previa_largura: u32,
    /// Limite de quadros da corrida (`--max-quadros`; `None` = sem
    /// limite, loop infinito como antes).
    max_quadros: Option<u64>,
    /// Sair depois de uma passagem completa pelo vídeo
    /// (`--uma-passagem`; só dispara em modo arquivo).
    uma_passagem: bool,
    /// Passagens do arquivo quando o loop começou (referência do
    /// `--uma-passagem`).
    passagens_iniciais: u64,
    /// O `warp.onnx` existe? (B18 — verificado uma vez, no arranque.)
    warp_existe: bool,

    // --- estado do loop ---
    inicio: Instant,
    quadro_n: u64,
    pontos: Option<Vec<Ponto>>,
    /// Landmarks NATIVOS da última detecção (antes de escalar para o
    /// trabalho) — o transplante (Path A, D-01 opção C) amostra a
    /// textura da íris daí. Guardam-se ao mesmo tempo que `pontos`,
    /// por isso os dois ficam sempre sincronizados; sem detecção,
    /// `None` (e o transplante cai para o quadro de trabalho).
    pontos_nativos: Option<Vec<Ponto>>,
    /// Quadros sem rodar o detector (piso 1, v0.8 — com `pular == 0`
    /// o detector parava depois do aquecimento).
    pular: u32,
    desde_auto: u64,
    auto_geometrico: bool,
    /// `--sem-auto-geometrico` (consolidação Fase 3): desliga a
    /// troca automática warp -> geométrico, para medir o warp puro.
    sem_auto_geometrico: bool,
    ms_medio: f64,
    ms_rosto_medio: f64,
    ms_corr_medio: f64,
    amostras_ms: Vec<f64>,
    detectados: u64,
    falhas: u32,
    aviso_fonte: String,
    corte_aplicado: bool,
    corte_instante: Option<Instant>,
    /// A contagem já correu alguma vez (para detetar o corte mesmo
    /// que a máquina a desative ao chegar a zero — ver `rodar`).
    contagem_ja_ativa: bool,
    calibrando_ate: Option<Instant>,
    ultimo_save: Instant,
    save_pendente: bool,
    luz_baixa: bool,
    luz_ultimo_check: Instant,
    /// Backend/nome da câmera virtual com que ela está aberta (para
    /// reabrir quando a UI mudar um dos dois, como o Python).
    backend_virtual: String,
    nome_virtual: Option<String>,
    /// Últimos valores enviados à UI (para só chamar os setters
    /// quando mudam — menos um motivo para trancar a App).
    fonte_real_enviada: Option<(Fonte, u32)>,
    gravando_enviado: Option<bool>,
    calibrado_enviado: Option<bool>,
    luz_enviada: Option<bool>,
}

impl Programa {
    /// Aplica o desejo da UI (o `aplicar_ui` do Python, 2453): os
    /// campos persistentes vão para o `cfg`, os pedidos de uma só vez
    /// são executados. NÃO dispara nenhuma troca de fonte pelos campos
    /// persistentes (B5) — só o pedido `trocar_fonte` troca. Quando o
    /// `cfg` muda, marca-o para salvar (1x/s, no máximo).
    fn aplicar_desejo(&mut self, desejo: &DesejoUi, pedidos: &Pedidos, agora: Instant) {
        let mut mudou = false;

        // --- modo (com o B18: sem modelo, o warp não entra) ---
        if desejo.modo != self.cfg.modo {
            if desejo.modo == Modo::Warp && !self.warp_existe {
                eprintln!(
                    "AVISO (B18): o modelo do warp (modelos/warp.onnx) nao foi \
                     encontrado; o modo fica no geometrico. Para usar o warp, \
                     ponha o warp.onnx em modelos/ ao lado do programa."
                );
                // Repõe o desejo para a realidade, para o botão da UI
                // acompanhar (mesma exceção do corte da contagem).
                if let Ok(mut d) = self.estado.lock() {
                    d.modo = Modo::Geometrico;
                }
                self.cfg.modo = Modo::Geometrico;
            } else {
                self.cfg.modo = desejo.modo;
            }
            mudou = true;
        }

        // --- estado do contato (a UI é a fonte de verdade) ---
        // Nos 200 ms depois do corte, o loop reafirma o Não (ver B2
        // no cabeçalho); depois disso o desejo volta a mandar — o
        // utilizador pode ligar de novo pelo botão (o corte não se
        // repete, como no Python).
        let em_graca_corte = self
            .corte_instante
            .map(|t| agora.duration_since(t) < Duration::from_millis(CORTE_GRACA_MS))
            .unwrap_or(false);
        if em_graca_corte {
            self.maquina.estado = EstadoContato::Nao;
            self.cfg.estado_contato = EstadoContato::Nao;
        } else if desejo.estado_contato != self.maquina.estado {
            self.maquina.estado = desejo.estado_contato;
            self.cfg.estado_contato = desejo.estado_contato;
            mudou = true;
        }

        // --- perfil (o pedido `perfil`; os ângulos do `aplicar_ui`) ---
        if let Some(nome) = &pedidos.perfil {
            if ui::perfil_de_config(&self.cfg) != nome.as_str() && self.aplicar_perfil(nome) {
                mudou = true;
            }
        }

        // --- campos persistentes (o loop de chaves do `aplicar_ui`) ---
        if self.cfg.forca != desejo.forca {
            self.cfg.forca = desejo.forca;
            mudou = true;
        }
        if self.cfg.brilho_iris != desejo.brilho_iris {
            self.cfg.brilho_iris = desejo.brilho_iris;
            mudou = true;
        }
        if self.cfg.brilho_pupila != desejo.brilho_pupila {
            self.cfg.brilho_pupila = desejo.brilho_pupila;
            mudou = true;
        }
        if self.cfg.brilho_esclera != desejo.brilho_esclera {
            self.cfg.brilho_esclera = desejo.brilho_esclera;
            mudou = true;
        }
        if self.cfg.brilho_auto != desejo.brilho_auto {
            self.cfg.brilho_auto = desejo.brilho_auto;
            mudou = true;
        }
        if self.cfg.temporizar_contato != desejo.temporizar_contato {
            self.cfg.temporizar_contato = desejo.temporizar_contato;
            mudou = true;
        }
        if self.cfg.temporizar_aleatorio != desejo.temporizar_aleatorio {
            self.cfg.temporizar_aleatorio = desejo.temporizar_aleatorio;
            mudou = true;
        }
        if self.cfg.tempo_contato != desejo.tempo_contato {
            self.cfg.tempo_contato = desejo.tempo_contato;
            mudou = true;
        }
        if self.cfg.tempo_pausa != desejo.tempo_pausa {
            self.cfg.tempo_pausa = desejo.tempo_pausa;
            mudou = true;
        }
        if self.cfg.proteger_reflexo != desejo.proteger_reflexo {
            self.cfg.proteger_reflexo = desejo.proteger_reflexo;
            mudou = true;
        }
        if self.cfg.oclusao != desejo.oclusao {
            self.cfg.oclusao = desejo.oclusao;
            mudou = true;
        }
        if self.cfg.resolucao != desejo.resolucao {
            // O filtro "vale na próxima abertura" (diz a UI): o
            // tamanho de trabalho desta sessão não muda.
            self.cfg.resolucao = desejo.resolucao;
            mudou = true;
        }
        if self.cfg.cor_iris != desejo.cor_iris {
            self.cfg.cor_iris = desejo.cor_iris;
            mudou = true;
        }
        if self.cfg.tela_dividida != desejo.tela_dividida {
            self.cfg.tela_dividida = desejo.tela_dividida;
            mudou = true;
        }
        if self.cfg.mensagem_centro != desejo.mensagem_centro {
            self.cfg.mensagem_centro = desejo.mensagem_centro;
            mudou = true;
        }
        if self.cfg.expandir_baixo != desejo.expandir_baixo {
            self.cfg.expandir_baixo = desejo.expandir_baixo;
            mudou = true;
        }
        if self.cfg.contorno_rosto != desejo.contorno_rosto {
            self.cfg.contorno_rosto = desejo.contorno_rosto;
            mudou = true;
        }
        // A fonte e a câmera voltam para o `cfg` (para salvar e para o
        // rótulo), mas NÃO trocam nada sozinhas (B5): só o pedido
        // `trocar_fonte` troca.
        if self.cfg.fonte != desejo.fonte {
            self.cfg.fonte = desejo.fonte.clone();
            mudou = true;
        }
        if self.cfg.arquivo_video != desejo.arquivo_video {
            self.cfg.arquivo_video = desejo.arquivo_video.clone();
            mudou = true;
        }
        if self.cfg.camera != desejo.camera {
            self.cfg.camera = desejo.camera;
            mudou = true;
        }
        if self.cfg.camera_virtual_backend != desejo.camera_virtual_backend {
            self.cfg.camera_virtual_backend = desejo.camera_virtual_backend.clone();
            mudou = true;
        }
        if self.cfg.camera_virtual_nome != desejo.camera_virtual_nome {
            self.cfg.camera_virtual_nome = desejo.camera_virtual_nome.clone();
            mudou = true;
        }

        // --- pedidos de uma só vez ---
        if pedidos.calibrar {
            self.corretor.comecar_calibracao();
            self.calibrando_ate =
                Some(agora + Duration::from_secs_f64(CALIBRACAO_JANELA_S));
            println!("Calibrando: olhe para a CAMERA (2,5 s).");
        }
        if pedidos.apagar_calibracao {
            self.cfg.calibrado = None;
            self.cfg.centro_iris_cal = None;
            // M-ligação (impedimento M2): o método existe agora na P1
            // (`correcao.rs:1543`) e limpa o centro da íris calibrado,
            // a calibração em curso e a pendente, e o `calibrado` do
            // instantâneo interno.
            self.corretor.apagar_calibracao();
            mudou = true;
            println!("Calibracao apagada.");
        }
        if let Some(ligar) = pedidos.gravar {
            if ligar {
                if !self.gravador.gravando() {
                    match self.gravador.iniciar(self.larg_trab, self.alt_trab, 30) {
                        Ok(()) => println!("Gravando (tecla R para parar)."),
                        Err(erro) => eprintln!(
                            "Nao consegui comecar a gravacao ({erro}); ver o log."
                        ),
                    }
                }
            } else if self.gravador.gravando() {
                match self.gravador.parar() {
                    Ok(Some(final_path)) => {
                        println!("Gravacao parada: {}", final_path.display())
                    }
                    Ok(None) => println!("Gravacao parada."),
                    Err(erro) => eprintln!("A gravacao parou com erro ({erro})."),
                }
            }
        }
        if let Some(alvo) = &pedidos.trocar_fonte {
            match interpretar_troca(alvo, desejo.camera) {
                Some(nova) => self.trocar_fonte(nova),
                None => {
                    self.aviso_fonte = format!("pedido de fonte invalido: {alvo}");
                    eprintln!("Aviso: {}", self.aviso_fonte);
                }
            }
        }

        // --- câmera virtual: backend ou nome mudaram (a UI pede; o
        // loop reabre — como o Python). Se a nova não abrir, fica sem
        // câmera virtual (só a prévia) e avisa, sem travar.
        if desejo.camera_virtual_backend != self.backend_virtual
            || desejo.camera_virtual_nome != self.nome_virtual
        {
            self.reabrir_virtual();
        }

        if mudou {
            // M-ligação (impedimento M1): o Corretor guarda um
            // instantâneo da configuração; sem isto, mudar modo/força/
            // brilho na UI não chegava ao efeito.
            self.corretor.atualizar_config(&self.cfg);
            self.save_pendente = true;
        }
    }

    /// Aplica um perfil: os ângulos de alcance (`PERFIS`, da UI) e os
    /// da trava da cabeça (`PERFIS_CABECA`, aqui). O `aplicar_ui` do
    /// Python fazia os dois juntos.
    fn aplicar_perfil(&mut self, nome: &str) -> bool {
        let alcance = ui::PERFIS
            .iter()
            .find(|(n, _)| *n == nome)
            .map(|(_, v)| *v);
        let cabeca = PERFIS_CABECA
            .iter()
            .find(|(n, _)| *n == nome)
            .map(|(_, v)| *v);
        match (alcance, cabeca) {
            (Some((vt, vz, lt, lz)), Some((ct, cz, clt, clz))) => {
                self.cfg.vertical_total = vt;
                self.cfg.vertical_zero = vz;
                self.cfg.lado_total = lt;
                self.cfg.lado_zero = lz;
                self.cfg.cabeca_cima_total = ct;
                self.cfg.cabeca_cima_zero = cz;
                self.cfg.cabeca_lado_total = clt;
                self.cfg.cabeca_lado_zero = clz;
                println!("Perfil de alcance: {nome}.");
                true
            }
            _ => {
                eprintln!("Aviso: perfil desconhecido: {nome}");
                false
            }
        }
    }

    /// Troca a fonte (o pedido `trocar_fonte` da UI). Só reabre se a
    /// nova abrir — se falhar, fica a atual e avisa (B5: sem travar o
    /// programa ao vivo, sem retentar a cada quadro). Ignora o pedido
    /// quando a fonte pedida já é a atual (B6).
    fn trocar_fonte(&mut self, nova: Fonte) {
        if nova == self.fonte.fonte_real() {
            return;
        }
        match abrir_e_verificar(&nova, &self.cfg) {
            Ok(candidata) => {
                // Detector novo por vídeo (B1): ao trocar de ARQUIVO
                // o rastreador recomeça limpo. Entre webcams o
                // relógio é o mesmo (tempo de parede) e o detector
                // fica — o `deteccao.rs` só exige o novo por vídeo.
                let mut novo_detector = None;
                if matches!(nova, Fonte::Arquivo(_)) {
                    match Detector::novo(&Config::caminho_modelo()) {
                        Ok(d) => novo_detector = Some(d),
                        Err(erro) => eprintln!(
                            "Aviso: nao consegui criar um detector novo para o \
                             video ({erro}); mantive o anterior."
                        ),
                    }
                }
                // Instalar: a fonte antiga larga-se aqui (o `Drop`
                // mata o ffmpeg / fecha a câmera).
                self.fonte = candidata;
                if let Some(d) = novo_detector {
                    self.detector = d;
                }
                self.pontos = None;
                self.corretor.reiniciar();
                self.aviso_fonte.clear();
                println!("Fonte trocada: {}", self.fonte.descricao());
            }
            Err(erro) => {
                self.aviso_fonte =
                    format!("nao consegui trocar a fonte ({erro}); mantive a atual");
                eprintln!("Aviso: {}", self.aviso_fonte);
            }
        }
    }

    /// Reabre a câmera virtual com o backend/nome atuais do `cfg`.
    fn reabrir_virtual(&mut self) {
        self.virtual_cam = abrir_virtual_ou_desligada(&self.cfg);
        self.backend_virtual = self.cfg.camera_virtual_backend.clone();
        self.nome_virtual = self.cfg.camera_virtual_nome.clone();
        println!("{}", self.virtual_cam.mensagem_estado());
    }

    /// Deteta o rosto no quadro NATIVO e devolve os landmarks em pixels
    /// do quadro de TRABALHO (`larg_trab` × `alt_trab`).
    ///
    /// A deteção corre SEMPRE na resolução nativa: o experimento da
    /// queda de deteção (Fase 3, `tests/exp_deteccao.rs`) provou que
    /// detetar a 640×480 derruba a deteção nos vídeos difíceis (v07
    /// 26,6% → 100% na nativa; v03 8,6% → 62,1%; v05 81,8% → 100%) e
    /// que nem os timestamps (V2 ≡ V0) nem a cadência (V3 ≈ V0) explicam
    /// a queda. O redimensionar 960×540 → 640×480 (e 540×960 → 640×480
    /// no v07) distorce a proporção do rosto; o modelo deteta pior.
    /// Os pontos são escalados para o trabalho — a correção, o contorno
    /// e a prévia continuam a trabalhar a 640×480, sem mudar nada.
    /// Com `detectar_reduzido`, deteta na metade (ou na escala do
    /// config) do NATIVO e repõe primeiro para o nativo, depois para
    /// o trabalho. Quando o nativo JÁ é o trabalho (p. ex. webcam a
    /// 640×480), a escala é 1 e nada muda.
    fn detectar(
        &mut self,
        quadro_nativo: &Quadro,
        ts_ms: i64,
    ) -> Result<Option<Vec<Ponto>>, Box<dyn std::error::Error>> {
        let escala = self.cfg.detectar_escala;
        let mut pontos = if self.cfg.detectar_reduzido && escala > 0.0 && escala < 1.0 {
            let dw = ((quadro_nativo.largura as f64 * escala) as u32).max(1);
            let dh = ((quadro_nativo.altura as f64 * escala) as u32).max(1);
            let pequeno = redimensionar_rgb(quadro_nativo, dw, dh);
            let mut pontos = self.detector.detectar(&pequeno, ts_ms)?;
            let inv = 1.0 / escala as f32;
            if let Some(ps) = &mut pontos {
                for p in ps.iter_mut() {
                    p.x *= inv;
                    p.y *= inv;
                    p.z *= inv;
                }
            }
            pontos
        } else {
            self.detector.detectar(quadro_nativo, ts_ms)?
        };
        // Nativo -> trabalho (o `escalar_pontos` de `tipos.rs`).
        // Guardam-se os pontos nativos ANTES de escalar (D-01): o
        // transplante amostra a íris daí, por referência, sem cópia
        // de píxeis. Com `detectar_reduzido` os pontos já voltaram
        // à escala nativa (× 1/escala) acima.
        self.pontos_nativos = pontos.clone();
        let fx = self.larg_trab as f32 / quadro_nativo.largura as f32;
        let fy = self.alt_trab as f32 / quadro_nativo.altura as f32;
        if let Some(ps) = pontos.take() {
            pontos = Some(escalar_pontos(ps, fx, fy));
        }
        Ok(pontos)
    }

    /// O corte da contagem (uma vez só): o contato desliga à força, a
    /// UI passa a mostrá-lo desligado e o programa avisa. É o bloco
    /// `if corretor.contagem_cortou and not corte_aplicado` do Python.
    fn aplicar_corte_contagem(&mut self) {
        self.corte_aplicado = true;
        self.corte_instante = Some(Instant::now());
        self.maquina.desligar_forcado();
        self.cfg.estado_contato = EstadoContato::Nao;
        self.save_pendente = true;
        // O equivalente ao `janela_controle.desligar_contato()` do
        // Python — ver B2 no cabeçalho.
        if let Ok(mut d) = self.estado.lock() {
            d.estado_contato = EstadoContato::Nao;
            d.ligado = false;
        }
        println!("Contagem 5:00 zerou: contato desligado (como o dele).");
    }

    /// Ajuste automático do `pular` (o bloco `auto_pular` do Python) e
    /// a troca automática para o geométrico quando nem pulando 2
    /// quadros o programa acompanha (novidade 0.3.1, uma vez por
    /// sessão, sem salvar no config).
    fn ajustar_pular(&mut self) {
        if self.ms_medio > AUTO_PULAR_LENTO_MS && self.pular < 2 {
            self.pular += 1;
            println!(
                "Lento ({:.0} ms): pulando {} quadro(s).",
                self.ms_medio, self.pular
            );
        } else if self.ms_medio < AUTO_PULAR_RAPIDO_MS && self.pular > 1 {
            self.pular -= 1;
            println!(
                "Rapido ({:.0} ms): pulando {} quadro(s).",
                self.ms_medio, self.pular
            );
        }
        if self.ms_medio > AUTO_GEOMETRICO_MS
            && self.pular >= 2
            && self.cfg.modo == Modo::Warp
            && !self.auto_geometrico
            && !self.sem_auto_geometrico
        {
            self.auto_geometrico = true;
            self.cfg.modo = Modo::Geometrico;
            if let Ok(mut d) = self.estado.lock() {
                d.modo = Modo::Geometrico;
            }
            println!(
                "Lento ({:.0} ms): troquei para o modo Geometric (mais leve). \
                 Aperte V para voltar ao warp.",
                self.ms_medio
            );
        }
    }

    /// Avalia a luz fraca (1x/s, só nos 5 s iniciais — B11/A74). Aos
    /// 5 s o aviso desliga, como a corrotina dele.
    fn avaliar_luz(&mut self, quadro: &Quadro, agora: Instant) {
        if self.inicio.elapsed().as_secs_f64() >= LUZ_JANELA_S {
            if self.luz_baixa {
                self.luz_baixa = false;
            }
            return;
        }
        if agora.duration_since(self.luz_ultimo_check).as_secs_f64() < LUZ_INTERVALO_S {
            return;
        }
        self.luz_ultimo_check = agora;
        self.luz_baixa = overlay::luz_media(quadro) < 0.5;
    }

    /// A linha de estado (as `linhas` do Python, juntas com " | " —
    /// a UI mostra-as na secção Estado, nunca por cima da prévia).
    fn texto_status(&self, estado_txt: &str) -> String {
        let mut partes: Vec<String> = Vec::new();
        partes.push(estado_txt.to_string());
        partes.push(format!(
            "{:.0} ms (rosto {:.0} + corrige {:.0})  forca {:.0}%  alcance {}",
            self.ms_medio,
            self.ms_rosto_medio,
            self.ms_corr_medio,
            self.cfg.forca * 100.0,
            ui::perfil_de_config(&self.cfg)
        ));
        partes.push(format!(
            "modo {}  {}",
            nome_modo(self.cfg.modo),
            if self.cfg.calibrado.is_some() {
                "calibrado"
            } else {
                "SEM calibrar (C)"
            }
        ));
        if self.maquina.contagem_ativa {
            if self.corte_aplicado {
                partes.push("contagem 00:00 — contato desligado".to_string());
            } else {
                partes.push(format!(
                    "contagem {}",
                    ui::contagem_mmss(self.maquina.contagem_restante)
                ));
            }
        }
        if self.gravador.gravando() {
            partes.push("GRAVANDO (R para parar)".to_string());
        }
        if !self.aviso_fonte.is_empty() {
            partes.push(self.aviso_fonte.clone());
        }
        partes.push(self.virtual_cam.mensagem_estado());
        partes.join("  |  ")
    }

    /// Salva o `config.json` no máximo 1x/s (o `aplicar_ui` do Python:
    /// slider arrastado não salva a cada quadro).
    fn salvar_se_preciso(&mut self, agora: Instant) {
        if self.save_pendente && agora.duration_since(self.ultimo_save) >= Duration::from_secs(1)
        {
            if let Err(erro) = self.cfg.salvar() {
                eprintln!("Aviso: nao consegui salvar config.json ({erro}).");
            }
            self.ultimo_save = agora;
            self.save_pendente = false;
        }
    }

    /// O loop principal, um quadro por vez: ler → desejo da UI (1x) →
    /// detetar → máquina de contato → corrigir → contorno → gravar →
    /// câmera virtual → prévia + status. Sai no `sair` da UI ou
    /// quando a fonte morre de vez (100 falhas).
    fn rodar(&mut self) {
        // `--uma-passagem`: a referência é o contador do arquivo agora.
        self.passagens_iniciais = self.fonte.passagens();
        let mut t_anterior = Instant::now();
        loop {
            // Ctrl+C (SIGINT): sair pelo caminho normal, com limpeza
            // e estatísticas finais — não morrer a meio do quadro.
            if sigint_pedido() {
                println!("Interrompido (SIGINT); a encerrar...");
                break;
            }
            // 1. Ler o quadro. Falha NÃO é fatal aqui — quem decide a
            // nova tentativa é o utilizador (B5); só se desiste
            // quando a fonte para de vez (o `falhas > 100` do Python).
            let Some(bruto) = self.fonte.ler_quadro() else {
                self.falhas += 1;
                if self.falhas > FALHAS_MAX {
                    eprintln!("A fonte parou de entregar imagem.");
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            self.falhas = 0;
            self.quadro_n += 1;
            // `--uma-passagem`: o vídeo recomeçou = a passagem acabou.
            // O quadro lido já é da passagem seguinte — descarta-se
            // sem processar, para a contagem ser exatamente uma passagem.
            if self.uma_passagem && self.fonte.passagens() > self.passagens_iniciais {
                break;
            }
            // O `inicio` do Python (depois de ler): o ms do quadro
            // NÃO inclui a espera pela câmera.
            let t0 = Instant::now();
            let dt = if self.quadro_n == 1 {
                DT_PRIMEIRO_S
            } else {
                // B3: teto de 0,1 s, sempre.
                t0.duration_since(t_anterior)
                    .as_secs_f64()
                    .clamp(0.0, DT_TETO_S)
            };
            t_anterior = t0;

            // 2. O arquivo pode ter outro tamanho; a webcam pode
            // renegociar: tudo é normalizado para o tamanho de
            // trabalho (o `cv2.resize` do Python no modo arquivo).
            // O `bruto` (nativo) fica vivo: a deteção corre nele
            // (ver `detectar`) e só depois os pontos passam ao trabalho.
            let quadro = if bruto.largura != self.larg_trab || bruto.altura != self.alt_trab {
                redimensionar_rgb(&bruto, self.larg_trab, self.alt_trab)
            } else {
                bruto.clone()
            };
            // Tempo de parede desde o arranque (o `inicio` do Python,
            // `time.monotonic()`): é o `tempo` do `corrigir` e o
            // timestamp do detector — sempre crescente, mesmo quando
            // o vídeo volta ao início (o relógio do arquivo
            // recomeçaria em 0; o de parede não).
            let tempo_s = self.inicio.elapsed().as_secs_f64();
            let ts_ms = self.inicio.elapsed().as_millis() as i64;

            // 3. Ler o desejo da UI UMA VEZ (B2) e aplicá-lo.
            let (desejo, pedidos) = ler_desejo(&self.estado);
            if pedidos.sair {
                break;
            }
            let agora = Instant::now();
            self.aplicar_desejo(&desejo, &pedidos, agora);

            // 4. Detetar (com `pular` / `auto_pular`; piso 1 — com
            // `pular == 0` o detector parava depois do aquecimento,
            // v0.8). Sem rosto anterior, deteta sempre (landmarks
            // frescos).
            let detectar_agora = self.pular == 0
                || self.quadro_n % (u64::from(self.pular) + 1) == 1
                || self.pontos.is_none();
            let t_det = Instant::now();
            if detectar_agora {
                // Deteção no quadro NATIVO (`bruto`); os pontos
                // voltam já em pixels do quadro de trabalho.
                match self.detectar(&bruto, ts_ms) {
                    Ok(novos) => self.pontos = novos,
                    Err(erro) => eprintln!(
                        "Aviso: deteccao falhou ({erro}); mantive os landmarks anteriores."
                    ),
                }
            }
            let ms_rosto = t_det.elapsed().as_secs_f64() * 1000.0;
            self.ms_rosto_medio = ema(self.ms_rosto_medio, ms_rosto);
            if self.pontos.is_some() {
                self.detectados += 1;
            }

            // 5. Máquina de contato: temporização + contagem 5:00.
            // `olhos_abertos` é a métrica DELE (com histerese) do
            // último `corrigir` (M-ligação, impedimento M3): antes do
            // primeiro quadro com rosto é `[false, false]`, por isso a
            // contagem só começa depois da primeira medição real.
            let olhos_abertos = self.corretor.olhos_abertos().iter().all(|&b| b);
            let contato_ligado = self.maquina.atualizar(&self.cfg, dt, olhos_abertos);
            // M-ligação (impedimento M4): a máquina manda o estado à P1
            // em cada quadro, para a pausa não perder o fade de 0,5 s.
            self.corretor.definir_contato(contato_ligado);
            if self.maquina.contagem_ativa {
                self.contagem_ja_ativa = true;
            }
            let ligado = self.maquina.estado != EstadoContato::Nao;
            let calibrando = self
                .calibrando_ate
                .map(|ate| Instant::now() < ate)
                .unwrap_or(false);

            // 6. Corrigir — ou passar o quadro direto quando o contato
            // está desligado (o `saida, corretor.estado = quadro,
            // "DESLIGADO"` do Python). Na pausa do temporizador o
            // `corrigir` continua a correr enquanto o fade de 0,5 s
            // está ativo (M-ligação, impedimento M4).
            let t_corr = Instant::now();
            let corrigir_agora =
                (ligado && contato_ligado) || calibrando || self.corretor.fade_ativo();
            let mut saida = if corrigir_agora {
                // Fonte nativa (D-01 opção C): o `bruto` vive no loop
                // até `corrigir` retornar; os pontos nativos são os da
                // mesma detecção que os de trabalho. Sem eles, o
                // transplante amostra do quadro de trabalho.
                let nativo = self
                    .pontos_nativos
                    .as_ref()
                    .map(|pn| (&bruto, pn.as_slice()));
                self.corretor.corrigir_com_fonte_nativa(
                    &quadro,
                    self.pontos.as_deref(),
                    tempo_s,
                    nativo,
                )
            } else {
                quadro.clone()
            };
            // M-ligação (impedimento M2): a calibração terminada chega
            // aqui uma vez (`tomar_calibrado` limpa a pendência); vai
            // para o `cfg` e grava-se com o throttle de 1 s.
            if let Some(cal) = self.corretor.tomar_calibrado() {
                self.cfg.calibrado = Some(cal);
                self.save_pendente = true;
            }
            // M-ligação (follow-up P1): o centro da íris medido na
            // calibração (`correcao.rs:2461`) chega aqui e vai para o
            // `cfg`, gravando-se com o throttle de 1 s. O getter é
            // uma cópia (não `.take()`) porque o Corretor continua a
            // usá-lo em cada quadro; grava-se só quando difere do
            // que já está no `cfg`, para não marcar `save_pendente`
            // em todos os quadros.
            if let Some(centro) = self.corretor.centro_iris_cal() {
                if self.cfg.centro_iris_cal != Some(centro) {
                    self.cfg.centro_iris_cal = Some(centro);
                    self.save_pendente = true;
                }
            }
            // Contorno do rosto (A75, ligado por padrão): o loop
            // desenha-o na saída, depois de corrigir — ver o
            // relatório (a P1 não o desenhar dentro de `corrigir`).
            if corrigir_agora && self.cfg.contorno_rosto {
                if let Some(p) = &self.pontos {
                    overlay::desenhar_contorno(&mut saida, p);
                }
            }
            let ms_corr = t_corr.elapsed().as_secs_f64() * 1000.0;
            self.ms_corr_medio = ema(self.ms_corr_medio, ms_corr);

            // 7. O corte da contagem (uma vez só — como o Python, que
            // o aplicava depois de corrigir).
            if !self.corte_aplicado
                && self.contagem_ja_ativa
                && self.maquina.contagem_restante <= 0.0
            {
                self.aplicar_corte_contagem();
            }

            // 8. Gravar a SAÍDA (com o efeito). Só enfileira (o
            // `gravar` nunca bloqueia o loop).
            if self.gravador.gravando() {
                self.gravador.gravar(&saida);
            }

            // 9. Câmera virtual (o quadro COM o efeito, sem espelhar).
            // Falha NÃO mata o loop: regista-se e a câmera fica
            // desligada (como o Python, que punha `virtual = None`).
            if let Err(erro) = self.virtual_cam.enviar(&saida) {
                eprintln!(
                    "Aviso: camera virtual falhou ({erro}); seguindo so com a previa."
                );
                let backend = self.virtual_cam.backend();
                let nome = self.virtual_cam.nome.clone();
                self.virtual_cam =
                    CameraVirtual::desligada(backend, nome, Some(erro.to_string()));
            }

            // 10. Medidas do quadro + ajuste automático do `pular`.
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            self.ms_medio = ema(self.ms_medio, ms);
            self.amostras_ms.push(ms);
            if self.amostras_ms.len() > P90_AMOSTRAS_MAX {
                self.amostras_ms.drain(..P90_AMOSTRAS_MAX / 2);
            }
            let medidas = Medidas {
                ms_quadro: ms,
                ms_media: self.ms_medio,
                ms_p90: p90(&self.amostras_ms),
                quadros: self.quadro_n,
                detectados: self.detectados,
            };
            if self.cfg.auto_pular && self.quadro_n - self.desde_auto >= AUTO_PULAR_JANELA {
                self.desde_auto = self.quadro_n;
                self.ajustar_pular();
            }
            self.avaliar_luz(&quadro, agora);

            // 11. Prévia + status — UM trinco na App por quadro.
            let estado_txt = if !ligado {
                "DESLIGADO"
            } else if self.pontos.is_none() {
                "sem rosto"
            } else if contato_ligado {
                "corrigindo"
            } else {
                "pausa"
            };
            let texto = self.texto_status(estado_txt);
            {
                let mut app = travar_app(&self.app);
                if desejo.mostrar_previa {
                    let mut previa =
                        compor_previa(&quadro, &saida, self.cfg.tela_dividida);
                    if previa.largura > self.previa_largura {
                        let nova_alt = ((previa.altura as u64
                            * u64::from(self.previa_largura))
                            / u64::from(previa.largura))
                        .max(1) as u32;
                        previa = redimensionar_rgb(&previa, self.previa_largura, nova_alt);
                    }
                    app.mostrar_previa(&previa);
                }
                app.escrever_status(&medidas, &texto);
                // Fonte REAL (B5) — só quando muda.
                let fonte_real = self.fonte.fonte_real();
                let camera_idx = match &self.fonte {
                    FonteAberta::Webcam(cam) => cam.indice,
                    FonteAberta::Arquivo(_) => self.cfg.camera,
                };
                if self.fonte_real_enviada.as_ref() != Some(&(fonte_real.clone(), camera_idx)) {
                    app.definir_fonte_real(fonte_real.clone(), camera_idx);
                    self.fonte_real_enviada = Some((fonte_real, camera_idx));
                }
                let contagem = if self.maquina.contagem_ativa {
                    Some(self.maquina.contagem_restante.max(0.0))
                } else {
                    None
                };
                app.atualizar_contagem(contagem, self.corte_aplicado);
                let gravando = self.gravador.gravando();
                if self.gravando_enviado != Some(gravando) {
                    app.definir_gravando(gravando);
                    self.gravando_enviado = Some(gravando);
                }
                let calibrado = self.cfg.calibrado.is_some();
                if self.calibrado_enviado != Some(calibrado) {
                    app.definir_calibrado(calibrado);
                    self.calibrado_enviado = Some(calibrado);
                }
                if self.luz_enviada != Some(self.luz_baixa) {
                    app.definir_luz_baixa(self.luz_baixa);
                    self.luz_enviada = Some(self.luz_baixa);
                }
            }

            // 12. Salvar o config (no máximo 1x/s).
            self.salvar_se_preciso(Instant::now());

            // `--max-quadros`: N quadros processados, sair com código 0.
            if let Some(max) = self.max_quadros {
                if self.quadro_n >= max {
                    println!("Limite de {max} quadro(s) atingido.");
                    break;
                }
            }
        }
    }

    /// Encerrar limpo: parar a gravação (o FFmpeg fecha e o mux
    /// final corre), salvar o config. A fonte larga-se com o
    /// `Programa` (o `Drop` mata o ffmpeg / fecha a câmera).
    fn encerrar(&mut self) {
        if self.gravador.gravando() {
            match self.gravador.parar() {
                Ok(Some(final_path)) => {
                    println!("Gravacao parada: {}", final_path.display())
                }
                Ok(None) => println!("Gravacao parada."),
                Err(erro) => eprintln!("A gravacao parou com erro ({erro})."),
            }
        }
        if let Err(erro) = self.cfg.salvar() {
            eprintln!("Aviso: nao consegui salvar config.json ({erro}).");
        }
        self.imprimir_estatisticas_finais();
        println!("Encerrado.");
    }

    /// Estatísticas finais (Fase 3, frente M3): quadros processados,
    /// ms/quadro médio e p90, deteção % e quadros gravados. Imprime-se
    /// em TODA a saída limpa — Q/Esc, `--max-quadros`,
    /// `--uma-passagem`, SIGINT e fonte morta — para as corridas
    /// automatizadas terem números sem medidor externo.
    fn imprimir_estatisticas_finais(&self) {
        let deteccao_pct = if self.quadro_n > 0 {
            self.detectados as f64 * 100.0 / self.quadro_n as f64
        } else {
            0.0
        };
        println!("--- Estatisticas finais ---");
        println!("quadros processados: {}", self.quadro_n);
        println!("ms/quadro medio: {:.1}", self.ms_medio);
        println!("ms/quadro p90: {:.1}", p90(&self.amostras_ms));
        println!(
            "deteccao: {:.1}% ({} de {} quadros com rosto)",
            deteccao_pct, self.detectados, self.quadro_n
        );
        if self.gravador.quadros() > 0 || self.gravador.quadros_escritos() > 0 {
            println!(
                "quadros gravados: {} enfileirados, {} escritos, {} descartados",
                self.gravador.quadros(),
                self.gravador.quadros_escritos(),
                self.gravador.quadros_descartados()
            );
        }
    }
}

/// Interpreta o pedido `trocar_fonte` da UI: `"webcam"` ou
/// `"arquivo:<caminho>"`. `None` = pedido mal formado.
fn interpretar_troca(alvo: &str, camera: u32) -> Option<Fonte> {
    if alvo == "webcam" {
        Some(Fonte::Webcam(camera))
    } else if let Some(caminho) = alvo.strip_prefix("arquivo:") {
        if caminho.trim().is_empty() {
            None
        } else {
            Some(Fonte::Arquivo(caminho.to_string()))
        }
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Entrada
// ---------------------------------------------------------------------------

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = analisar_args();
    let mut cfg = Config::carregar();
    // A linha de comando vale sobre o config (como o Python).
    if let Some(video) = &args.video {
        cfg.fonte = "arquivo".to_string();
        cfg.arquivo_video = video.clone();
    }
    if let Some(camera) = args.camera {
        cfg.camera = camera;
    }
    if let Some(modo) = args.modo {
        cfg.modo = modo;
    }
    if let Some(resolucao) = args.resolucao {
        cfg.resolucao = resolucao;
    }
    // `--max-quadros` / `--uma-passagem` ficam no `args` e descem
    // para o `Programa` dentro de `executar_loop`.
    instalar_sigint();

    // --- estado partilhado + app ---
    // A janela nasce antes do detector, para a splash aparecer de
    // verdade (como o Python). O desejo partilhado nasce vazio e a
    // `nova` enche-o a partir do `cfg`.
    let estado: EstadoUi = Arc::new(Mutex::new(DesejoUi::default()));
    let app = Arc::new(Mutex::new(AppContatoVisual::nova(
        &cfg,
        Arc::clone(&estado),
    )));
    // Contingência do p90 (B4): o intervalo da prévia vale sobre o
    // padrão de 33 ms — 66 ms = ~15 fps, nunca duas janelas.
    if let Some(ms) = args.previa_intervalo_ms {
        travar_app(&app).definir_previa_intervalo_ms(ms);
    }

    // --- loop principal numa thread à parte (P0-3) ---
    // O detector e a câmera são criados DENTRO da thread do loop
    // (`executar_loop`): a câmera vive na thread que a abriu (B1) e
    // o detector é chamado de uma thread só — nada deles atravessa
    // threads. Só o `cfg`, o desejo e a App partilhada atravessam
    // (todos `Send` — a App já era partilhada com a thread da UI).
    let estado_loop = Arc::clone(&estado);
    let app_loop = Arc::clone(&app);
    let handle = std::thread::Builder::new()
        .name("loop".to_string())
        .spawn(move || executar_loop(args, cfg, estado_loop, app_loop))
        .map_err(|e| format!("nao consegui criar a thread do loop: {e}"))?;

    // --- interface no `main` (P0-3, DECIDIDO) ---
    // O winit 0.30 exige o loop de eventos na thread principal: fora
    // dela entra em pânico (antes, na thread `"interface"`, o pânico
    // matava só a thread e o aviso nunca chegava a imprimir). O
    // `catch_unwind` apanha esse pânico — o `run_native` sem DISPLAY
    // no Linux pode tanto devolver `Err` como entrar em pânico — e o
    // programa segue sem interface, à espera que o loop termine.
    let titulo = format!("Contato Visual {}", env!("CARGO_PKG_VERSION"));
    let app_para_ui = Arc::clone(&app);
    let resultado_ui = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let aplicacao = AppPartilhada { app: app_para_ui };
        let opcoes = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([JANELA_LARGURA, JANELA_ALTURA]),
            ..Default::default()
        };
        eframe::run_native(&titulo, opcoes, Box::new(move |_cc| {
            Ok(Box::new(aplicacao))
        }))
    }));
    match resultado_ui {
        Ok(Ok(())) => {
            // Janela fechada pelo utilizador (X/Q/Esc): pedir ao loop
            // que saia e esperar por ele.
            if let Ok(mut d) = estado.lock() {
                d.sair = true;
            }
        }
        Ok(Err(erro)) => {
            eprintln!(
                "Aviso: a janela de controle nao abriu ({erro}); o programa                  segue sem interface — sem previa na tela e sem teclas."
            );
        }
        Err(_) => {
            eprintln!(
                "Aviso: a janela de controle nao abriu (panico do winit/eframe);                  o programa segue sem interface — sem previa na tela e sem teclas."
            );
        }
    }

    // Esperar o loop terminar e propagar o erro dele (ex.: nenhuma
    // fonte de vídeo). Se o loop entrou em pânico, é erro também.
    // (`executar_loop` devolve `Result<(), String>` — `Box<dyn Error>`
    // não é `Send` e não pode atravessar para a thread do loop.)
    match handle.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(msg)) => Err(msg.into()),
        Err(_) => Err("a thread do loop terminou em panico".into()),
    }
}

/// O loop principal e tudo o que ele precisa (corre na thread
/// `"loop"`, criada pelo `main`). É o corpo do antigo `main()` a
/// partir do B18: detector, corretor, máquina, gravador, câmera
/// virtual, fonte, banner, `Programa::rodar` + `encerrar`.
/// Devolve `Result<(), String>`: `Box<dyn Error>` não é `Send` e não
/// pode sair da thread do loop pelo `JoinHandle`.
/// No fim põe `sair` no desejo partilhado — se a janela estiver
/// aberta, ela fecha-se sozinha no próximo quadro (o `ui()` fecha
/// quando `sair` está marcado, e `escrever_desejo` nunca toca nos
/// pedidos de uma só vez, por isso nada o apaga).
fn executar_loop(
    args: Args,
    mut cfg: Config,
    estado: EstadoUi,
    app: Arc<Mutex<AppContatoVisual>>,
) -> Result<(), String> {
    let fonte_inicial = cfg.fonte_enum();
    let (larg_trab, alt_trab) = tamanho_resolucao(cfg.resolucao).unwrap_or((640, 480));
    let previa_largura = args.previa_largura.unwrap_or(PREVIA_LARGURA_PADRAO);
    let max_quadros = args.max_quadros;
    let uma_passagem = args.uma_passagem;
    let sem_auto_geometrico = args.sem_auto_geometrico;

    // --gravar (fixes V3): começar a gravar sem janela — o pedido
    // entra no desejo partilhado e o primeiro quadro consome-o
    // exactamente como a tecla R (`aplicar_desejo`); o `encerrar`
    // pára a gravação (mux) e imprime as estatísticas finais.
    if args.gravar {
        let mut d = estado.lock().unwrap_or_else(|e| e.into_inner());
        d.gravar = Some(true);
    }

    // --- warp sem modelo (B18) — no arranque ---
    let warp_existe = Config::caminho_warp().exists();
    if cfg.modo == Modo::Warp && !warp_existe {
        eprintln!(
            "AVISO (B18): o modelo do warp (modelos/warp.onnx) nao foi encontrado; \
             o modo comeca no geometrico. Para usar o warp, ponha o warp.onnx em \
             modelos/ ao lado do programa."
        );
        cfg.modo = Modo::Geometrico;
    }

    // --- detector (uma thread só: o loop principal — B1) ---
    let modelo = Config::caminho_modelo();
    println!("Detector: {}", modelo.display());
    let detector = Detector::novo(&modelo)
        .map_err(|e| format!("nao consegui carregar o detector de rosto: {e}"))?;

    // --- corretor + máquina de contato (frente P1 — entregue) ---
    let corretor = Corretor::novo(&cfg).map_err(|e| e.to_string())?;
    let maquina = MaquinaContato::nova(&cfg);

    // --- gravador + câmera virtual (nunca matam o programa) ---
    let gravador = GravadorSessao::novo(&cfg);
    let virtual_cam = abrir_virtual_ou_desligada(&cfg);

    // --- fonte (webcam ou arquivo; sem ela, volta para a webcam) ---
    let fonte = match abrir_e_verificar(&fonte_inicial, &cfg) {
        Ok(f) => f,
        Err(erro) => {
            if fonte_inicial != Fonte::Webcam(cfg.camera) {
                eprintln!(
                    "Aviso: a fonte pedida nao abriu ({erro}); voltando para a webcam."
                );
                match abrir_e_verificar(&Fonte::Webcam(cfg.camera), &cfg) {
                    Ok(f) => f,
                    Err(erro_webcam) => {
                        return Err(format!(
                            "Nao consegui abrir nenhuma fonte de video (pedida: {erro}; \
                             webcam: {erro_webcam})."
                        ));
                    }
                }
            } else {
                return Err(format!("Nao consegui abrir nenhuma fonte de video: {erro}."));
            }
        }
    };
    println!(
        "Contato Visual {} | fonte={} {}x{} | pular={} (auto {}) | modo {}",
        env!("CARGO_PKG_VERSION"),
        fonte.descricao(),
        larg_trab,
        alt_trab,
        cfg.pular,
        cfg.auto_pular,
        nome_modo(cfg.modo)
    );
    if sem_auto_geometrico {
        println!(
            "auto-geometrico desligado (--sem-auto-geometrico): o modo warp nao troca sozinho."
        );
    }
    println!("{}", virtual_cam.mensagem_estado());
    println!(
        "Teclas (clique na janela antes): C calibrar | G liga/desliga | V modo \
         warp/geometric/overlay/transplante/desligado | H reflexo | O oclusao | A/B brilho auto | \
         T temporizar contato | +/- forca | L alcance | M meu modelo | R gravar/parar | \
         K apagar calibracao | I cor da iris | X/D tela dividida | S configuracoes | \
         E estado do contato (Semi/Full/No) | N contorno do rosto | Q sair (Esc tambem sai)"
    );

    // --- loop ---
    // O `pular` nasce do config (com o piso 1, v0.8); o backend/nome
    // com que a câmera virtual abriu (para detetar a mudança pedida
    // pela UI — o `abrir_virtual_ou_desligada` usou o `cfg`).
    let pular_inicial = cfg.pular.max(1);
    let backend_virtual = cfg.camera_virtual_backend.clone();
    let nome_virtual = cfg.camera_virtual_nome.clone();
    let agora = Instant::now();
    let mut programa = Programa {
        cfg,
        estado: estado.clone(),
        app,
        detector,
        corretor,
        maquina,
        gravador,
        virtual_cam,
        fonte,
        larg_trab,
        alt_trab,
        previa_largura,
        max_quadros,
        uma_passagem,
        passagens_iniciais: 0,
        warp_existe,
        inicio: agora,
        quadro_n: 0,
        pontos: None,
        pontos_nativos: None,
        pular: pular_inicial,
        desde_auto: 0,
        auto_geometrico: false,
        sem_auto_geometrico,
        ms_medio: 0.0,
        ms_rosto_medio: 0.0,
        ms_corr_medio: 0.0,
        amostras_ms: Vec::new(),
        detectados: 0,
        falhas: 0,
        aviso_fonte: String::new(),
        corte_aplicado: false,
        corte_instante: None,
        contagem_ja_ativa: false,
        calibrando_ate: None,
        ultimo_save: agora,
        save_pendente: false,
        luz_baixa: false,
        luz_ultimo_check: agora,
        backend_virtual,
        nome_virtual,
        fonte_real_enviada: None,
        gravando_enviado: None,
        calibrado_enviado: None,
        luz_enviada: None,
    };

    programa.rodar();
    programa.encerrar();
    if let Ok(mut d) = estado.lock() {
        d.sair = true;
    }
    Ok(())
}
