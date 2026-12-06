# RELATÓRIO DE COMPILAÇÃO — CMP Fase 2 (contato_visual)

- **Data:** 2026-12-05, 21:19–22:45 UTC (18:19–19:45 -03)
- **Ordem:** Silvio (16:28/16:41) — compilar/testar SÓ NO FINAL. Follow-up
  VRF-2 (~19:11 -03): aplicar 2 correções antes de (re)compilar.
- **Âmbito:** crate `contato_visual` em `teste-03/contato-visual/`
  (pacote `contato_visual`, binário `target/release/contato_visual`).
  `teste-03/poc/` e `teste-02/` não foram tocados.
- **Mudança de cenário durante a CMP:** quando a CMP começou, a P1 era
  esqueleto (21 `todo!()`, pânico esperado no arranque). Durante a CMP, o
  coordenador implementou a P1 por ordem do Silvio (~18:24 — "vai no
  arquivo executável do programa e verifica o que nele fez e arruma"):
  `contato.rs` tem agora 601 linhas e `correcao.rs` 2551 linhas, com
  **zero `todo!()`** (só resta a palavra `todo!()` num comentário em
  `main.rs:76`). A CMP **não** implementou a P1 — só aplicou as 2
  correções de uma linha da VRF-2 em `correcao.rs`, explicitamente
  ordenadas no follow-up. O programa já não entra em pânico no arranque:
  correu de facto nos 7 vídeos (ver §Testado).

## Feito

- Lidos `VERIFICACAO_FASE2.md`, `CONTRATO.md`, `STATUS_FASE2.md` antes
  de compilar.
- **Portão de RAM:** 35 tentativas 21:19–21:53 UTC, disponível sempre
  229–376 MB, nenhuma janela ≥ 500 MB. Às ~21:54 UTC o runtime reiniciou
  e matou o vigia na tentativa 35/60 (nenhum build tinha começado);
  depois do reinício o disponível saltou para **1745 MB** e o build
  arrancou logo. Nenhum processo alheio encerrado (o mais pesado é o
  `hatch daemon`, ~410 MB — é o runtime); sem swap/zram; `drop_caches`
  recusado (`/proc/sys/vm/drop_caches`: Read-only file system).
- **Correção P0-1 (VRF):** `ui.rs:1206` — `ctx.wants_keyboard_input()`
  (não existe no egui 0.38.0) → `ctx.egui_wants_keyboard_input()`
  (confirmado em `egui-0.38.0/src/context.rs:3521`).
- **Correções VRF-2 (follow-up, antes de recompilar):**
  1. `correcao.rs:1437` — `RngSimples::nova()` → `RngSimples::novo()`
     (N0-1; `contato.rs` só define `novo()` :138 e `nova_com_semente`
     :152; `contato.rs:486` já usava `novo()`).
  2. `correcao.rs:1829-1833` — `dt` interno do `corrigir` sem teto →
     `.clamp(0.0, 0.1)` (mesmo teto do loop, `main.rs:113 DT_TETO_S`, e
     da máquina, `contato.rs:507`).
- **Build 1 — FALHA (956 s, código 101):** `v4l2-sys-mit v0.3.0`
  (dependência do nokhwa no Linux): o `bindgen` não encontrou o
  `libclang` — não existe nenhum `libclang*.so` no servidor, nem
  `clang`/`llvm`. Correção de ambiente: `apt-get update` (RC 0) +
  `apt-get install -y --no-install-recommends libclang-dev` (RC 0;
  `libclang.so` em `/usr/lib/llvm-18/lib/`). Log:
  `apt_libclang.log`. (Mudança de sistema registada; nada a ver com o
  código do programa.)
- **Build 2 — FALHA (330 s, código 101): 20 erros na lib**, todos
  corrigidos um a um, verificados no código-fonte dos crates em
  `~/.cargo/registry/src/`:
  1. `ui.rs:1196` E0407 + `ui.rs:1192` E0046 — o trait `eframe::App`
     no eframe 0.38 **não tem `update`**; o método é
     `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)`.
  2. `ui.rs:1228` E0433 — `egui::SidePanel` **não existe** no egui
     0.38.0 (zero ocorrências no fonte); substituído por
     `egui::Panel::right("painel_settings").exact_size(360.0)`
     (`Panel::exact_size` = "enforce this exact size").
  3. `ui.rs:735` + `ui.rs:1235` E0308 — `CentralPanel::show` recebe
     `&mut Ui`, não `&Context`. `desenhar_splash_egui` passou a
     receber `&mut Ui`; no `impl App`, `let ctx = ui.ctx().clone()`
     (clone barato, Arc interno) evita o conflito de empréstimo entre
     o `ui: &mut Ui` e o `ctx` usado pelo corpo.
  4. `correcao.rs:778,779,819,820,821` E0599 (×5) — `Tensor::
     from_array_view` não existe no ort 2.0.0-rc.15; a vista sem
     cópia vive em **`TensorRef::from_array_view`** (e o
     `ort::inputs!` aceita `ValueRef` via
     `From<ValueRef> for SessionInputValue`, confirmado no fonte do
     ort). Import trocado (`use ort::value::TensorRef;`); **sem
     cópia** — o desenho B4 da P1 mantém-se.
  5. `correcao.rs:1933,1944,1947,1948,1956,1958,1960,1961` (E0308 ×4
     + E0277 ×5) — `leitura.olhar` é `(f64, f64)` (`contato.rs:118`)
     mas `calibrar`/`usual`/indexações esperam `[f64; 2]`. Correção
     de uma linha no único sítio de uso: `correcao.rs:1926`
     `let olhar_bruto = [leitura.olhar.0, leitura.olhar.1];`
     (9 erros resolvidos com 1 linha).
  6. `gravacao.rs:503` E0599 — `Receiver::is_empty` não existe no
     `std::sync::mpsc::Receiver`. No braço `Timeout` do loop de
     escrita: se `parar` está marcado, esvazia com `try_recv` o que
     tenha chegado entre o timeout e o `parar` e sai (a fila já
     estava vazia há 100 ms no timeout).
- **Build 3 — FALHA (25 s, código 101): 3 erros no binário** — o
  adaptador `main.rs:452` `AppPartilhada` também implementava
  `update` e delegava `eframe::App::update`. Corrigido para
  `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)`
  com `eframe::App::ui(&mut *app, ui, frame)` (+ comentário do
  cabeçalho atualizado).
- **Build 4 — SUCESSO (8 s, código 0, incremental).**
- **`cargo test --release` — RC 0 (9 s).** **`cargo clippy --release
  --all-targets` — RC 0 (222 s)** (1ª tentativa: clippy não instalado;
  instalado por `rustup component add clippy`, RC 0, clippy 0.1.100).
- **7 vídeos corridos** (ver §Testado). Erro meu na 1ª tentativa
  (7× código 101 em 0,4–1,2 s): o `ort` load-dynamic precisa de
  `ORT_DYLIB_PATH` em **runtime**, não só no build — o script não o
  definia. Corrigido no runner (`rodar_7_videos_cmp.py`) e repetido.
- **Medição de débito sem tocar no código:** o modo arquivo faz loop
  infinito (ver §Problemas) — medi o débito contando as passagens
  completas pelo vídeo através dos processos `ffmpeg` filhos
  (`medir_debito.py`; cada passagem = 1 ffmpeg novo; quadros por
  vídeo confirmados por `ffprobe`: v01 500, v02 396, v03 488, v04 277,
  v05 500, v06 495, v07 500).

## Testado, com números

### `cargo build --release`

| Build | Resultado | Tempo | Erros |
|---|---|---|---|
| 1 | FALHA 101 | 956 s | 1 (ambiente: `v4l2-sys-mit`/`libclang` em falta) |
| 2 | FALHA 101 | 330 s | 20 na lib (listados em §Feito) |
| 3 | FALHA 101 | 25 s | 3 no bin (`AppPartilhada::update`) |
| 4 | **SUCESSO 0** | 8 s | 0 |

- Binário: `target/release/contato_visual`, **36.185.784 bytes**,
  2026-12-05 22:23 UTC. Total de crates compilados no log: 370 linhas
  `Compiling` (eframe/epaint/winit/nokhwa-core/ort-sys/mediapipe
  baixados e compilados no build 1 — a VRF tinha razão, não estavam
  na cache). `CARGO_BUILD_JOBS=1`, `CARGO_TARGET_DIR` no crate,
  `TMPDIR` no crate (`tmp_build`, disco grande), `ORT_DYLIB_PATH`
  para o `libonnxruntime.so.1.32.0` em cache.
- Avisos do build final: 5 no lib (3× parênteses desnecessários
  `correcao.rs:884,887` + 1× expressão inalcançável
  `camera_virtual.rs:272` + 1× campo nunca lido `quadro_bytes`) e 1
  no manifesto: dependência `virtualcam` não usada — só é usada no
  Windows (`#[cfg(target_os = "windows")]`, `camera_virtual.rs:126`);
  no Linux o aviso é esperado.

### `cargo test --release`

- **RC 0, 9 s. 0 testes** — não há nenhum `#[test]` no crate; o
  `cargo test` só valida a compilação do harness de testes.

### `cargo clippy --release --all-targets`

- **RC 0, 222 s, 0 erros. 36 avisos no lib + 2 no bin** (duplicados):
  14× doc-list sem indentação, 6× demasiados argumentos (8/7, 9/7,
  10/7 — `desenhar_overlay` tem 8), 4× `needless_range_loop`,
  3× tipo muito complexo, 3× parênteses desnecessários, 2×
  `chunks_exact`, 1× `virtualcam` não usada (Linux), 1× inalcançável,
  1× `let...else`, 1× comparação negada, 1× campo nunca lido. Tudo
  estilo — nenhum erro.

### 7 vídeos (modo arquivo, `--video`, com `ORT_DYLIB_PATH`)

Arranque (igual nos 7): detector carrega (`face_landmarker.task`,
XNNPACK delegate criado), banner `Contato Visual 1.2.0 |
fonte=arquivo (...) 640x480 | pular=1 (auto true) | modo warp`,
aviso de câmera virtual indisponível no Linux (esperado), `pouca luz
no ambiente (lum 0.44)` no v01. Nenhum pânico do programa em nenhuma
das 7 corridas com o ambiente correto.

| Vídeo | Quadros | Passagens | ms/quadro médio | Débito | Pico RSS |
|---|---|---|---|---|---|
| v01_videoconferencia | 500 | 7 em 75 s | **23,9 ms** | 41,8 q/s | 156,8 MiB |
| v02_olhando_tela | 396 | 7 em 60 s | **23,9 ms** | 41,9 q/s | ~166 MiB |
| v03_fone_tela | 488 | 4 em 50 s | **27,0 ms** | 37,0 q/s | 146,2 MiB |
| v04_telefone_tela | 277 | 8 em 50 s | **24,7 ms** | 40,4 q/s | 161,9 MiB |
| v05_oculos_tela | 500 | 5 em 50 s | **23,7 ms** | 42,2 q/s | 159,1 MiB |
| v06_oculos_luz_fraca | 495 | 4 em 50 s | **26,6 ms** | 37,6 q/s | 159,0 MiB |
| v07_lado_oculos | 500 | 4 em 50 s | **25,3 ms** | 39,5 q/s | 161,4 MiB |

- **Média dos 7: ~25,0 ms/quadro; todos abaixo do orçamento de
  33 ms/quadro** (sem janela — ver §Não testado). Pico de RSS
  146–162 MiB (limite da Fase 1: 1 GB). CPU ~99% de 1 núcleo durante
  as corridas.
- `Lento (28 ms): pulando 2 quadro(s)` apareceu **1×** na corrida de
  300 s do v01 (o `auto_pular` subiu o `pular` de 1 para 2); o
  débito estável ficou nos 23,9 ms/quadro.
- Código de saída das corridas: **-9 (morto pelo medidor)** — o
  programa não sai sozinho em modo arquivo (loop infinito por
  desenho, ver §Problemas); as medições foram encerradas
  externamente após 50–75 s (v01: 300 s na 1ª tentativa).
- Tentativa falhada registada (erro do runner, não do programa):
  1ª ronda sem `ORT_DYLIB_PATH` — 7× código 101 em 0,4–1,2 s,
  `thread 'main' panicked at ort-2.0.0-rc.15/src/lib.rs:236:
  Failed to load ONNX Runtime dylib: failed to load from
  'libonnxruntime.so': dlopen failed`.

## Não testado e motivo

- **p90 com janela (B4):** sem janela neste servidor — a thread da
  interface morre no arranque (ver §Problemas) e a prévia nunca é
  desenhada; o débito medido (~25 ms/quadro) é **loop sem janela**.
  O p90 com janela só se mede no PC do Tony (E8) ou sob Xvfb com
  janela aberta.
- **Exatidão da deteção vs Python (478 landmarks, diferença em px):**
  este binário não despeja landmarks; a prova da Fase 1 já a mediu
  (0,000 px) no `poc/`. Comparar o programa completo exigiria um
  modo `--dump` ou harness de teste — não existe.
- **Detalhe por etapa (ms de detetar/warp/overlay):** sem
  instrumentação no programa; só o débito ponta-a-ponta foi medido.
- **Webcam ao vivo, câmera virtual, gravação, Windows, fecho pelo X,
  teclas, calibração, corte da contagem, B9/B10:** sem
  webcam/Windows/tela aqui; só E8 (PC do Tony).
- **Saída limpa / SIGINT:** não há handler SIGINT (VRF P2-6
  confirmado); as corridas foram mortas com SIGKILL e o programa
  não imprime estatísticas finais.
- **Saída por fim de vídeo:** não existe — o modo arquivo faz loop
  infinito por desenho (`main.rs:324`, `deteccao.rs: reiniciar()`).
  Não há flag `--max-quadros` (ver §Decisão necessária).

## Problemas

1. **P0-3 confirmado, com nuance:** `run_native` na thread
   `"interface"` **não devolve `Err` — entra em pânico** no Linux
   (`winit-0.30.13 .../linux/mod.rs:725`: "Initializing the event
   loop outside of the main thread..."). O pânico mata só a thread;
   o programa segue sem interface (a mensagem `Aviso: a janela de
   controle nao abriu...` nunca chega a imprimir). No Windows está
   por provar (o fallback documentado no `main.rs` — `run_native`
   no `main` — continua por testar).
2. **`ORT_DYLIB_PATH` é preciso em runtime, não só no build.**
   Sem ele o binário entra em pânico no arranque
   (`ort/.../lib.rs:236`, `dlopen failed`) antes de qualquer quadro.
   A embalagem tem de resolver isto (ver §Decisão necessária).
3. **Deriva de API entre o que as frentes escreveram e os crates
   0.38/2.0.0-rc.15:** 23 erros de compilação (20 lib + 3 bin),
   todos corrigidos e listados em §Feito. A VRF por leitura apanhou
   1 (P0-1); os outros 22 só a compilação provou.
4. **`libclang` em falta no servidor:** o `v4l2-sys-mit` (nokhwa no
   Linux) precisa dele para o `bindgen`. Instalado `libclang-dev`
   via apt (mudança de sistema, registada em §Feito).
5. **Zero testes no crate:** nenhum `#[test]`; `cargo test` não
   prova comportamento, só compilação.
6. **Clippy: 36 avisos no lib** (estilo; ver §Testado) — nenhum erro.
7. **v03/v06 mais lentos (27,0 / 26,6 ms/quadro):** mais perto do
   teto de 33 ms; com a janela aberta (B4) podem estourar neste
   servidor — não medido.
8. **Aviso `virtualcam` não usada no Linux:** esperado (só Windows);
   não remover a dependência.
9. **Vigia de RAM morto pelo reinício do runtime** (tentativa 35/60,
   21:53 UTC; nenhum build tinha começado) — o build recomeçou do
   zero a seguir, com a janela de 1745 MB; nada se perdeu (o log
   `build_cmp.log` regista as 35 tentativas).
10. **Licença da câmera virtual:** tema **FECHADO por ordem do
    Silvio (~18:19)** — sem licença, sem opções, sem discussão.
    Não se levanta aqui.

## Decisão necessária

1. **Embalagem do ONNX Runtime (runtime):** o binário precisa de
   `ORT_DYLIB_PATH` a apontar para o `libonnxruntime.so.1.32.0` em
   runtime. Para o PC do Tony: enviar o `.so`/`.dll` ao lado do
   executável com um lançador que define a variável, ou outra forma
   de ligação? Decisão do coordenador (a CMP só regista o facto).
2. **Flag de teste `--max-quadros` (ou `--uma-passagem`):** o modo
   arquivo faz loop infinito, por isso nenhuma corrida automatizada
   termina sozinha. Vale a pena uma flag para as medições da Fase 3
   (uma passagem e sai com estatísticas), ou mantém-se a morte
   externa? Sugestão da CMP, não decidida.
3. **Fallback do `run_native` (P0-3):** o `main.rs` documenta trocar
   `run_native` para o `main` se falhar no Windows. A thread da
   interface entra em pânico no Linux em vez de devolver `Err` —
   aceita-se o pânico da thread (programa segue sem UI) ou aplica-se
   já o fallback? No Windows só o E8 prova.
4. **Re-VRF da P1:** a P1 foi implementada durante a CMP (ordem do
   Silvio ~18:24); os achados da VRF dependentes da P1 (B3/B9/B10/B12
   parciais, `desenhar_overlay` sem chamador, centragem −3) precisam
   de nova verificação — já ordenada ao coordenador no follow-up;
   fica pendente com ele, não com a CMP.

## Ficheiros

- `contato-visual/RELATORIO_COMPILACAO.md` — este relatório.
- `contato-visual/build_cmp.log` — log completo (vigia de RAM,
  4 builds, test, clippy).
- `contato-visual/rodar_7_videos_cmp.log` — saídas das corridas
  (ronda 1 falhada + v01 300 s + v02 parcial).
- `contato-visual/medir_v01.log` — medição limpa do v01 (75 s).
- `contato-visual/medir_debito.py` — medidor por contagem de
  passagens ffmpeg (v01–v07).
- `contato-visual/rodar_7_videos_cmp.py` — runner dos 7 vídeos
  (com `ORT_DYLIB_PATH`).
- `contato-visual/vigia_build_cmp.sh` — vigia de RAM (morto pelo
  reinício do runtime na tentativa 35/60).
- `contato-visual/apt_libclang.log`, `contato-visual/rustup_clippy.log`.
- Binário: `contato-visual/target/release/contato_visual`
  (36.185.784 bytes).
