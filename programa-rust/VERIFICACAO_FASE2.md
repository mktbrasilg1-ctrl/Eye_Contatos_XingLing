# VERIFICAÇÃO DA FASE 2 (VRF) — Revisão do código Rust, SEM compilar

- **Data:** 2026-12-05 ~21:15
- **Ordem:** Silvio (16:28/16:41) — transfusão primeiro, verificação depois,
  compilar/testar SÓ NO FINAL. **Nenhum comando `cargo` foi corrido nesta
  revisão** (`build`/`check`/`test`/`fmt` — proibido); nenhum `.rs` nem o
  `Cargo.toml` foi editado. Só leitura.
- **Âmbito:** crate `contato_visual` em `teste-03/contato-visual/`
  (11 ficheiros `.rs`, 6.722 linhas no total). Python v1.2 só lido.
  `teste-03/poc/` e `teste-02/` não foram tocados.
- **Método:** leitura integral de todos os módulos + `CONTRATO.md`,
  `STATUS_FASE2.md`, `BURACOS_V12.md`, `AUDITORIA_PARIDADE_V2.md`
  (§1/§5.1/§5.2), `CAMERA_VIRTUAL_LICENCA.md` e o Python de referência.
  Nomes de API de crates foram conferidos contra o código-fonte em cache
  em `~/.cargo/registry/src/` (mediapipe 0.1.0, virtualcam 1.0.0,
  egui 0.38.0, nokhwa 0.10.11) — o que NÃO está na cache está marcado
  como "só a compilação prova". Números da revisão no fim (§6).

## 0. Veredicto em uma frase

**6 frentes escritas e, no geral, fiéis ao contrato; 1 erro de compilação
provável encontrado por leitura (`ui.rs:1206`); 1 divergência de fundo
entre o texto do CONTRATO e o código (a centragem −3, DIFERENTE nº 2);
o programa NÃO pode correr sem a frente P1 (21 `todo!()` em
`contato.rs`/`correcao.rs` — o coração do programa é esqueleto por
bloqueio fora desta revisão); e 3 riscos de compilação que só o `cargo
build` prova (eframe nem sequer está na cache local).**

---

## 1. Resumo do estado por módulo

| Módulo | Linhas | Estado | `todo!()` |
|---|---|---|---|
| `tipos.rs` | 122 | Completo; é o contrato, respeitado | 0 |
| `config.rs` | 316 | Completo; padrões dele corretos | 0 |
| `contato.rs` (P1) | 190 | **ESQUELETO — bloqueado** | **14** |
| `correcao.rs` (P1) | 107 | **ESQUELETO — bloqueado** (só `caindo`/`subindo` têm corpo) | **7** |
| `deteccao.rs` (D) | 387 | Completo | 0 |
| `overlay.rs` (P2) | 1203 | Completo | 0 |
| `gravacao.rs` (R) | 739 | Completo | 0 |
| `webcam.rs` (W) | 414 | Completo | 0 |
| `ui.rs` (U) | 1243 | Completo, **com 1 erro provável de compilação** | 0 |
| `camera_virtual.rs` (V) | 370 | Completo | 0 |
| `main.rs` (M) | 1561 | Completo (sem `todo!()` em código) | 0 |
| `lib.rs` / `Cargo.toml` | 18 / 52 | Completos | — |

### 1.1 `tipos.rs` — conforme
Todos os tipos do contrato existem (`Ponto`, `Quadro` + `novo`/`indice`,
`Rosto`, `Modo`, `EstadoContato`, `Lente`, `Resolucao`, `Fonte`,
`Medidas`). Nenhuma frente os alterou. Nota menor: `Quadro::indice`
não verifica limites — quem chama tem de estar dentro (o `overlay.rs`
verifica; o `main.rs` também, via tamanhos iguais).

### 1.2 `config.rs` — conforme, com 2 ressalvas de documentação
- Padrões corretos: `deslocamento_centrado = true`, `gravacao_1920 =
  true`, `cor_iris = Marrom`, `estado_contato = Semi`,
  `contagem_segundos = 300.0`, `centro_limite_px = 60.0`,
  `resolucao = Nenhum`, `modo = Warp`. `carregar`/`salvar`/`fonte_enum`/
  `caminho_modelo`/`caminho_warp` existem com as assinaturas do contrato.
- **Ressalva 1 (doc errado):** o cabeçalho, linha 11, diz que a métrica
  do olho aberto está "implementada em `contato.rs`" — **é falso**:
  `abertura_olho_dele` é `todo!()` (`contato.rs:105`). O doc tem de ser
  corrigido quando a P1 existir (ver P2-7).
- **Ressalva 2 (código morto):** em `carregar`, o teste
  `!matches!(cfg.modo, Warp | Geometrico | Overlay | Desligado)` nunca
  dispara (cobre todas as variantes). Inofensivo.
- **Ressalva 3:** `caminho_modelo`/`caminho_warp` caem para um caminho
  absoluto `/home/hatch/workspace/.../teste-02/...` quando não há
  `modelos/` local. Só serve para os testes neste servidor; no PC do
  Tony o `modelos/` tem de existir ao lado do executável — a CMP deve
  confirmar isso na embalagem.

### 1.3 `contato.rs` + `correcao.rs` — ESQUELETO (bloqueio P1, fora desta revisão)
- **NÃO foram implementados, reescritos nem continuados aqui** — só
  registados. `contato.rs`: 14 `todo!()` (linhas 93, 98, 105, 110, 115,
  120, 127, 133, 158, 166, 172, 177, 183, 188). `correcao.rs`: 7
  `todo!()` (linhas 47, 53, 58, 75, 80, 91, 95). Total: **21 `todo!()`**.
- O que EXISTE de real: as constantes aditivas do `expandEyes`
  (`EXPANDIR_X = 0.25`, `EXPANDIR_Y = 0.40`, `EXPANDIR_OFFSET = 2.0`,
  `contato.rs:134-136`), o módulo `lm` com os índices dos landmarks
  (incl. 190/133/159 da métrica dele), as structs `LeituraOlhar` e
  `MaquinaContato` (só os campos) e, em `correcao.rs`, as rampas
  `caindo`/`subindo` com corpo (linhas 89-96).
- **Consequência direta:** `main.rs` chama `Corretor::novo(&cfg)` e
  `MaquinaContato::nova(&cfg)` no arranque — ambos são `todo!()`, por
  isso **o programa entra em pânico ao arrancar** até a P1 existir.
  Tudo o que depende deles está listado no §1.8.

### 1.4 `deteccao.rs` (D) — conforme
- `Detector::novo`/`detectar`, `FonteVideo::abrir`/`ler_quadro`/
  `timestamp_ms`/`caminho`, `caminho_modelo_padrao` — assinaturas do
  contrato respeitadas. Zero `todo!()`.
- **APIs do crate `mediapipe` 0.1.0 conferidas no código-fonte em cache**
  (não só na palavra da frente D): `FaceLandmarker::builder(ModelSource::path(..))`,
  `.delegate(Delegate::Cpu)`, `.num_faces(NonZeroU32)`,
  `.min_face_detection_confidence(Confidence::HALF)`,
  `.min_face_presence_confidence(Confidence::HALF)`,
  `.min_tracking_confidence(IouThreshold::HALF)`, `.build_for_video()`,
  `Image::from_rgb(Size { width, height }, &[u8])`,
  `.detect_for_video(&imagem, Timestamp::from_millis(ts))`,
  `res.landmarks: Vec<Vec<NormalizedLandmark>>`,
  `p.point.x()/y()/z()` — todos existem. **Risco baixo aqui.**
- Guarda de timestamp `max(ts, ultimo_ms + 1)` implementada; detector
  novo por vídeo documentado e aplicado no `main.rs` (só ao trocar de
  arquivo). `detectar_reduzido` NÃO implementado aqui — documentado, e
  a frente M implementou-o no `main.rs` (`Programa::detectar`).
- Nota: o cabeçalho diz que os timestamps são `quadro * 1000 / fps`,
  mas o `main.rs` passa tempo de parede (`Instant`) — divergência de
  documentação; a decisão (tempo de parede) está registada no STATUS
  (M item 7) e é consciente. O `ler_quadro` faz 1 alocação por quadro
  (`self.buf.clone()`) — reconhecido no próprio ficheiro.

### 1.5 `overlay.rs` (P2) — conforme, com ressalvas
- Camadas **na ordem dele** (A12): esclera → íris → sombra → delineador
  → máscara → pupila → glint → lente. Lentes com os RGB exatos
  (ver §4, item 3). `expandEyes` aditivo. Fade 0,5 s sem clamp
  (vai a 1,2/−0,2). Pupila respira. Contorno de 36 pontos. B11 fechado
  como comportamento dele (`luz_media`, mesma fórmula do Python).
- **Ressalva 1 (a mais importante desta revisão):** a centragem −3
  (§4, item 2) — o código implementa o "centrado" do Python v1.0
  (`dy = -(terco − 9) * fator`, `dx` sem centragem), NÃO o
  `(offset − 3)` literal do CONTRATO/`config.rs`. Ver P1-3.
- **Ressalva 2:** `desenhar_overlay` (8 parâmetros, com `ctx:
  &ContextoOverlay`) **não é chamado por ninguém** — o único chamador
  seria `Corretor::corrigir` (esqueleto). A assinatura nunca foi
  verificada contra um chamador real (ver P1-4).
- **Ressalva 3:** duplicação com a P1 (`caixa_olho`, `diametro_iris`
  reimplementados aqui) — decisão do coordenador já registada no STATUS
  (P2 item 4); a unificação fica para quando a P1 existir.
- **Ressalva 4:** ~10 alocações de `Vec` por olho por quadro
  (linhas 478-479, 498-500, 526, 611, 940, 977, 1047, 1177) — o B4
  ("sem alocação por quadro no caminho quente") não está cumprido no
  overlay; só a medição da Fase 3 diz se o p90 aguenta (ver P2-4).
- **Ressalva 5:** o `+2,0` do `expandEyes` é somado a **todos** os
  pontos da máscara (pálpebra de cima e de baixo) e, no fallback de
  elipse, ao centro inteiro — a auditoria (§5.2) atribui o +2,0 ao
  offset do delineador/máscara; deslocar a pálpebra de baixo 2 px para
  baixo pode não ser o efeito dele. Baixo risco, a medir na Fase 3.

### 1.6 `gravacao.rs` (R) — conforme, com 2 defeitos de lógica
- Comando FFmpeg dele conferido (17 argumentos + saída):
  `rawvideo bgr24 → libx264 CRF 18 ultrafast zerolatency`,
  1920×990 por padrão, thread própria + fila máx. 60, mux final com
  nome novo + intermediários apagados, letterbox 640×480→1320×990.
  Zero `todo!()`.
- **Defeito 1 (P2-1):** `parar()` não é idempotente — `tmp_video`/
  `tmp_audio` nunca são limpos; uma 2ª chamada volta a correr o mux e
  devolve `Ok(Some(caminho de um ficheiro já apagado))`.
- **Defeito 2 (P2-2):** não existe `quadros()` nem nenhum getter dos
  contadores (`quadros`/`quadros_escritos`/`quadros_descartados` são
  privados) — o impedimento M nº 6 confirma-se.
- Nomes em **UTC** (não hora local como o Python) — confirmado;
  decisão do Silvio pendente (STATUS R item 2). Sem fallback OpenCV —
  documentado; sem FFmpeg no PATH, `iniciar()` devolve `Err`.

### 1.7 `webcam.rs` (W) — conforme no código, NÃO verificável nas APIs
- 3 tentativas (MJPEG → escolhido → qualquer), `escolher_formato`
  (maior que caiba na pedida), `tamanho_resolucao` exato
  (1920×1080 = 2,07 MP; 2048×1536 = 3,15 MP; 2560×1600 = 4,10 MP),
  `ler_quadro` RGB24, nunca reabre (B5), `listar()` via `query`.
  `input-native` ligado no `Cargo.toml` (o bloqueador da frente W
  está resolvido). `output-threaded` NÃO ligado — decisão do
  coordenador confirmada no `Cargo.toml`.
- **Problema:** o `nokhwa-core` (onde vivem `CameraFormat`,
  `RequestedFormat`, `FrameFormat`, `Resolution`,
  `Buffer::resolution`/`decode_image`,
  `CameraInfo::human_name`/`as_index`, `ApiBackend`) **não está na
  cache local do cargo** — só o `nokhwa` 0.10.11 (fachada) está. Nenhum
  desses nomes foi verificável por leitura aqui; só a compilação prova
  (ver P1-1).
- **Docs desatualizados no próprio ficheiro:** o cabeçalho (linha 23)
  ainda diz que o `Cargo.toml` fixa o nokhwa "SEM features" — **falso
  desde que o coordenador ligou o `input-native`**; e a linha 55 diz
  que "o detector é que vai para outra thread (B1)" — **contradiz o
  `main.rs`**, onde o detector corre na thread do loop principal
  (ver P2-8).

### 1.8 `ui.rs` (U) — conforme, com 1 erro provável de compilação
- Janela única, 15 secções na ordem dele, `DesejoUi` como única fonte
  de verdade (persistentes vs. pedidos de uma só vez), 22 teclas
  mapeadas, splash 2,5 s, contagem com corte, B6/B7/B8/B12/B18
  tratados no código. Zero `todo!()`.
- **Erro provável (P0-1):** `ui.rs:1206` chama
  `ctx.wants_keyboard_input()` — **esse método não existe no egui
  0.38.0** (revisto todo o `src/` do egui em cache: zero ocorrências
  de `wants_keyboard_input`; o método chama-se
  `egui_wants_keyboard_input()`, `context.rs:3521`). É o erro de
  compilação mais certo desta revisão.
- **Rótulo errado (P2-3):** a resolução Alta aparece como
  "Alta — 3,7 MP (2560x1440)" (`ui.rs:894` e `ui.rs:915`), mas o código
  usa 2560×1600 (4,10 MP) em `webcam.rs:80-88`. Rótulo e código
  divergem.
- Sem diálogo nativo de arquivo (`rfd` não adicionado) — decisão do
  coordenador confirmada; o botão usa o caminho digitado (B16 fica
  para o E8/Windows).
- Checkbox G continua a funcionar durante a contagem (pausa a
  contagem, como no Python) — decisão do coordenador registada no
  STATUS (U item 2), vai para o Silvio.

### 1.9 `camera_virtual.rs` (V) — conforme
- `abrir`/`enviar`/`mensagem_estado`/`desligada` com as assinaturas do
  contrato. `Auto` resolve para `Obs`; `unitycapture` devolve erro
  direto e explicado; B13 (mensagem = estado real, por plataforma).
  Zero `todo!()`.
- **APIs do crate `virtualcam` 1.0.0 conferidas no código-fonte em
  cache:** `Camera::builder(u32, u32, f64)`, `.format(PixelFormat::RGB)`,
  `.backend(BackendKind::Obs)`, `.device(String)`, `.build()`,
  `.send(&[u8])`, `PixelFormat::RGB`, `BackendKind::{Auto,
  MediaFoundation, Obs, V4l2}` — todos existem. **Risco baixo aqui.**
- **Pendente (não é defeito de código):** a decisão de licença AGPL
  continua por tomar (Silvio); o campo `license` do `Cargo.toml`
  continua a dizer `"MIT OR Apache-2.0"` — inconsistente com o
  `virtualcam` AGPL se a opção A for escolhida (ver §6, Decisão
  necessária). `mensagem_estado` diz sempre "(backend OBS, ...)"
  mesmo quando o backend pedido é `Auto` (cosmético — o `Auto`
  resolve para OBS, por isso é verdade na prática).

### 1.10 `main.rs` (M) — conforme nas chamadas; bloqueado pela P1
- Todas as chamadas entre módulos foram conferidas assinatura a
  assinatura (ver §2.2) — **nenhuma chamada com assinatura errada
  encontrada por leitura**. Loop um quadro por vez, `dt` com teto
  0,1 s (B3, no loop), B5/B6/B12/B18 aplicados, `--duas-janelas` é
  erro explícito, UI na thread `"interface"` com `AppPartilhada`.
- **Riscos:** (a) `AppContatoVisual: Send` só a compilação prova
  (ver P1-2); (b) `eframe`/`epaint`/`winit` **não estão na cache do
  cargo** — o primeiro build baixa a árvore toda do eframe (ver
  P0-3); (c) `run_native` fora da thread principal falha sempre no
  Linux (winit) — o código já trata com aviso e segue sem interface,
  mas no Windows está por provar; (d) sem handler SIGINT (M item 8
  confirmado — `grep` por `sigint|ctrl_c|signal` em `main.rs`/`lib.rs`
  devolve vazio).
- **Impedimentos M 1–8 (todos confirmados por leitura):**
  1. Sem `Corretor::atualizar_config` — mudar modo/força/brilho na UI
     não chega ao efeito (o `Corretor` nem existe além do esqueleto).
  2. Sem API de calibração — nada põe `cfg.calibrado`; `comecar_calibracao`
     é `todo!()`; o `main.rs` só guarda `calibrando_ate`.
  3. `olhos_abertos` é proxy (`pontos.is_some()`, `main.rs`) até existir
     `leitura_olhar`.
  4. Pausa do temporizador = passthrough (`quadro.clone()`) — perde o
     fade 0,5 s até a P1 receber o estado da máquina.
  5. Contorno desenhado pelo loop (decisão do coordenador — mantida;
     a P1 NÃO o deve desenhar dentro de `corrigir`).
  6. Sem `quadros()` no gravador (confirmado — §1.6, defeito 2).
  7. Timestamps = tempo de parede (decisão consciente — mantida).
  8. Sem handler SIGINT (confirmado — ver acima).

---

## 2. Conformidade do contrato

### 2.1 Tabela por módulo

| Item do contrato | Estado | Evidência |
|---|---|---|
| `tipos.rs` — tipos partilhados, sem mudança | ✅ Conforme | Todos os tipos presentes; nenhuma frente os alterou |
| `config.rs` — `Config` + `carregar`/`salvar`/`fonte_enum` | ✅ Conforme | Assinaturas e padrões corretos (§1.2) |
| `deteccao.rs` — `Detector::novo/detectar`, `FonteVideo` | ✅ Conforme | `ler_quadro() -> Option<Quadro>` mantido (decisão do coordenador, STATUS D) |
| `contato.rs` / `correcao.rs` — assinaturas do esqueleto | ⚠️ **Esqueleto** | Assinaturas preservadas, corpos `todo!()` (21) — bloqueio P1 |
| `overlay.rs` — `desenhar_overlay` | ⚠️ **Assinatura mudada (com aprovação)** | Ganhou o 8.º parâmetro `ctx: &ContextoOverlay` (`overlay.rs:363`) — decisão do coordenador registada no STATUS (P2 item 1); **nenhum chamador existe** para a verificar |
| `overlay.rs` — `FATOR_OLHAR`/`DESLOC_TETO` como constantes | ✅ Conforme (com decisão) | Ficam em `overlay.rs`, não no config — decisão do coordenador (STATUS P2 item 2) |
| `gravacao.rs` — `GravadorSessao` completo | ✅ Conforme | 18 funções (8 públicas + 10 privadas), zero `todo!()`; sem `quadros()` (ver §1.6) |
| `webcam.rs` — `Camera::abrir/ler_quadro/listar`, `tamanho_resolucao` | ✅ Conforme | `input-native` ligado no `Cargo.toml` (bloqueador W resolvido) |
| `ui.rs` — janela única, `DesejoUi`, setters | ✅ Conforme | Sem `rfd` (decisão do coordenador, STATUS U item 1) |
| `camera_virtual.rs` — `abrir/enviar/mensagem_estado` | ✅ Conforme | `Auto` → `Obs` enquanto não há decisão (STATUS V) |
| `main.rs` — usa só assinaturas existentes | ✅ Conforme | Ver §2.2 — nenhuma chamada com assinatura errada |

### 2.2 Chamadas entre módulos — verificação independente (frente M diz que conferiu; conferido de novo)

Todas as chamadas em `main.rs` existem com essa assinatura no módulo chamado:

| Chamada em `main.rs` | Alvo | Bate? |
|---|---|---|
| `Config::carregar()`, `cfg.salvar()`, `cfg.fonte_enum()` | `config.rs:274,288,264` | ✅ |
| `Config::caminho_modelo()`, `Config::caminho_warp()` | `config.rs:298,309` | ✅ |
| `Detector::novo(&Path)`, `detector.detectar(&Quadro, i64)` | `deteccao.rs:83,113` | ✅ |
| `FonteVideo::abrir(&Path)`, `video.ler_quadro()`, `video.caminho()` | `deteccao.rs:266,321,285` | ✅ |
| `Corretor::novo(&Config)`, `corretor.corrigir(&Quadro, Option<&[Ponto]>, f64)`, `comecar_calibracao()`, `reiniciar()` | `correcao.rs:47,69,57,52` | ✅ (assinaturas; corpos `todo!()`) |
| `MaquinaContato::nova(&Config)`, `maquina.atualizar(&Config, f64, bool)`, `desligar_forcado()`, campos `estado`/`contagem_ativa`/`contagem_restante` | `contato.rs:157,165,183,147-151` | ✅ (corpos `todo!()`) |
| `GravadorSessao::novo(&Config)`, `gravando()`, `iniciar(u32,u32,u32)`, `gravar(&Quadro)`, `parar()` | `gravacao.rs:131,161,174,285,320` | ✅ |
| `CameraVirtual::abrir(&Config)`, `desligada(BackendVirtual, Option<String>, Option<String>)`, `backend()`, `enviar(&mut self, &Quadro)`, `mensagem_estado()`, campo `nome` | `camera_virtual.rs:137,165,186,221,279,109` | ✅ |
| `BackendVirtual::de_config(&str)` | `camera_virtual.rs:80` | ✅ |
| `AppContatoVisual::nova(&Config, EstadoUi)`, `mostrar_previa(&Quadro)`, `escrever_status(&Medidas, &str)`, `definir_fonte_real(Fonte, u32)`, `atualizar_contagem(Option<f64>, bool)`, `definir_gravando(bool)`, `definir_calibrado(bool)`, `definir_luz_baixa(bool)`, `definir_previa_intervalo_ms(u64)` | `ui.rs:380,410,427,501,508,514,524,519,530` | ✅ |
| `ui::PERFIS`, `ui::perfil_de_config(&Config)`, `ui::contagem_mmss(f64)` | `ui.rs:101,111,162` | ✅ |
| `webcam::tamanho_resolucao(Resolucao)`, `Camera::abrir(u32, Resolucao)`, `cam.ler_quadro()`, campos `indice`/`nome` | `webcam.rs:80,206,249,170-178` | ✅ |
| `overlay::luz_media(&Quadro)`, `overlay::desenhar_contorno(&mut Quadro, &[Ponto])` | `overlay.rs:337,744` | ✅ |
| `eframe::run_native(&str, NativeOptions, Box<dyn FnOnce…>)`, `AppPartilhada: eframe::App` | `main.rs:452-458` + eframe 0.38 (não em cache — só a compilação prova) | ⚠️ por provar |

Chamadas entre módulos (fora do `main.rs`):

| Chamada | Alvo | Bate? |
|---|---|---|
| `correcao.rs` → `overlay::desenhar_overlay` (doc do módulo) | `overlay.rs:363` (8 params, com `ContextoOverlay`) | ⚠️ **Nunca acontece** — `corrigir` é `todo!()`; não há nenhum `ContextoOverlay` construído em lado nenhum do crate |
| `overlay.rs` → `contato::{EXPANDIR_X, EXPANDIR_Y, EXPANDIR_OFFSET}` | `contato.rs:134-136` | ✅ |
| `ui.rs` → setters de `DesejoUi` (`pedir_*`) | `ui.rs:575-596` | ✅ |
| `camera_virtual.rs` → `webcam::tamanho_resolucao` | `webcam.rs:80` | ✅ |
| `deteccao.rs` → `Config::caminho_modelo()` | `config.rs:298` | ✅ |
| `gravacao.rs` → (nenhuma chamada a outro módulo) | — | ✅ |

**Nenhuma divergência de assinatura encontrada por leitura** fora do
`desenhar_overlay` (aprovado) e dos esqueletos da P1.

---

## 3. Buracos B1–B18 — estado no código Rust

Legenda: **R** = resolvido no código (falta provar em execução, CMP/E8) ·
**P** = parcialmente · **B** = bloqueado pela P1 · **E8** = só fecha no PC
do Tony · **F** = fechado por documentação.

| Buraco | Estado | Onde / porquê |
|---|---|---|
| B1 duas-janelas trava | **R** | Janela única; `--duas-janelas` é erro (`main.rs`); detector numa só thread; sem `imshow`/`waitKey`. Por provar em execução (o programa não corre sem a P1). |
| B2 teclas revertidas | **R** | `DesejoUi` única fonte de verdade, lido 1×/quadro (`main.rs:ler_desejo`); teclas só em `ui.rs`. Ressalva: o corte da contagem e o B18 escrevem de volta no desejo (exceções documentadas; o B18 sem janela de graça — ver P3). |
| B3 contagem salta 5,11 s | **P** | `dt` com teto 0,1 s **no loop** (`main.rs`); **mas** `MaquinaContato::atualizar` é `todo!()` (`contato.rs:166`) — o teto dentro da máquina não existe. Depende da P1. |
| B4 p90 > 33 ms com janela | **P** | UI: textura reutilizada + intervalo configurável (`ui.rs`). **Mas** o overlay aloca ~10 `Vec` por olho por quadro e o `main.rs` clona quadros várias vezes; "sem alocação no caminho quente" era da P1 (bloqueada). Só a Fase 3/CMP mede. |
| B5 troca de fonte falha | **R** | Só a pedido (`trocar_fonte`), sem retry; rótulo = fonte real (`definir_fonte_real`); `abrir_e_verificar`. |
| B6 botão Câmera reinicia vídeo | **R** | Botões desabilitados em modo arquivo (`ui.rs`) + loop ignora troca para a fonte atual (`main.rs:trocar_fonte`). |
| B7 rótulos cobertos | **R** | Rótulos "real"/"efeito" com fundo nos cantos da imagem; texto de estado no painel, nunca por cima da prévia (`ui.rs:desenhar_previa`). |
| B8 perfil em branco | **R** | `perfil_de_config` deriva do `cfg`, nunca vazio (cai em `nvidia-20-30`). |
| B9 "centralize" em ~100% | **B** | `distancia_centro` é `todo!()` (`contato.rs:127`); não há condição com histerese em lado nenhum. Frente P1. |
| B10 "rosto pequeno" com warp a 100% | **B** | Depende de `Corretor::corrigindo()` (`todo!()`, `correcao.rs:91`) e da lógica P1; `olho_min_px` só declarado no config. |
| B11 pouca luz em vídeo normal | **F** | Fechado como comportamento dele (P2): `luz_media` com a fórmula dele; 0,40 < 0,5 dispara — a medição não diverge. Se o Silvio quiser distinguir v06 (0,205) de vídeo interno normal, o limiar teria de baixar — decisão dele. |
| B12 tecla E na contagem | **P** | UI feita: botão desabilitado + E bloqueada via `em_contagem` (`ui.rs`). **Mas** `em_contagem` da máquina é `todo!()` (`contato.rs:172`) e a contagem vive na P1 — em execução, nada disto funciona sem ela. Checkbox G continua a funcionar na contagem (decisão do coordenador — vai para o Silvio). |
| B13 mensagem da câmera virtual engana | **R** | `mensagem_estado` honesta, por plataforma (`camera_virtual.rs:279`). |
| B14 troca de câmera 0–3 ao vivo | **E8** | Código completo; sem `/dev/video` aqui. Só o PC do Tony fecha. |
| B15 câmera virtual ao vivo | **E8** | Código completo; decisão de licença AGPL pendente (Silvio). Só o PC do Tony fecha. |
| B16 fechar pelo X / diálogo de arquivo | **E8** | X pede `sair` (`ui.rs`); **diálogo de arquivo NÃO existe** (`rfd` não adicionado — decisão do coordenador). Só o Windows/E8 fecha. |
| B17 tudo o que precisa de webcam/Windows | **E8** | Por definição. |
| B18 tecla M sem retorno | **R** | UI avisa ("Meu modelo não encontrado", `ui.rs`); `main.rs` cai para o geométrico com aviso no arranque e ao pedir warp. |

**Resumo B1–B18:** resolvidos no código 9 (B1, B2, B5, B6, B7, B8, B13,
B18 + B11 fechado por documentação); parciais 3 (B3, B4, B12 — todos com
a metade da P1 em falta); bloqueados pela P1: 2 (B9, B10); só E8: 4
(B14–B17, B16 incluído).

---

## 4. Os 8 DIFERENTE — nascem iguais?

| # | DIFERENTE | Estado | Evidência |
|---|---|---|---|
| 1 | Métrica do olho aberto DELE (`Quaternion.Angle − 80`, 190/133/159, fecha > 90°, reabre < 85°) | ❌ **Pendente (esqueleto)** | `abertura_olho_dele` é `todo!()` (`contato.rs:105`). Só os índices 190/133/159 estão declarados (`lm`, `contato.rs:56-60`). Nada implementado. A Fase 3 mede quando a P1 existir. |
| 2 | Centragem `-3` (`deslocamento_centrado = true`) | ⚠️ **Implementado com ressalva — ver P1-3** | `deslocamento_centrado = true` é o padrão (`config.rs`). **Mas** o código (`overlay.rs:415-424`) faz `dy = -(terco − 9) * fator` e `dx = -rolagem * fator` — isto é o "centrado" do Python v1.0 (centro no terço do meio, 9), **não** o `(xAxisOffset − 3)` / `(yAxisOffset − 3)` literal do CONTRATO e do `config.rs`. Em `dx` não há nenhuma subtração. O Python v1.2 faz exatamente o mesmo (CV 1808-1813), por isso a transfusão é fiel ao Python — mas o CONTRATO diz outra coisa. A Fase 3 tem de medir as duas leituras. |
| 3 | RGB exatos das lentes + desenho POR CIMA | ✅ **Implementado** | `LENTE_MARROM (180,99,36)`, `VERDE (176,185,143)`, `AZUL (177,195,211)`, `CINZA (156,172,176)` (`overlay.rs:80-83`) — iguais às médias do anel da auditoria §5.1 (180,2/99,2/35,8; 176,2/185,0/143,2; 177,2/194,9/210,5; 156,4/172,3/175,8), arredondadas. Camada 8 (lente) desenhada por cima da íris, só no anel (0,30–1,00 r), sem tocar no glint nem na pupila. Ordem das camadas = dele. |
| 4 | Resoluções 2/3/4 MP | ✅ **Implementado, com ressalva** | `tamanho_resolucao` (`webcam.rs:80-88`): Baixa 1920×1080, Média 2048×1536, Alta 2560×1600; padrão 640×480. **Ressalva:** o rótulo da UI diz "Alta — 3,7 MP (2560x1440)" (`ui.rs:894,915`) — diverge do código (ver P2-3). |
| 5 | Gravação 1920×990 por padrão | ✅ **Implementado** | `gravacao_1920 = true` por padrão (`config.rs`); `GRAVACAO_LARGURA/ALTURA = 1920/990` (`gravacao.rs:61-62`); letterbox para 1920×990. A Fase 3 mede se o p90 aguenta. |
| 6–8 | Embalagem dos modelos (3 TFLite dele vs 1 bundle nosso) | 📄 **Documentado (divergência assumida)** | FICA O BUNDLE (`face_landmarker.task`) — documentado com o motivo em `config.rs`, `deteccao.rs` e no relatório da frente D: o crate `mediapipe` 0.1.0 só aceita o bundle; separar exigiria reimplementar o grafo (rota tract, NÃO provada). Não é "igual", é uma divergência consciente e registada. |
| Bónus | `expandEyes` ADITIVO | ✅ **Implementado, com ressalva** | Constantes `EXPANDIR_X/Y/OFFSET` (`contato.rs:134-136`); uso aditivo em `overlay.rs` (máscara e delineador). **Ressalvas:** a base ao vivo é `r_iris` em pixels — a conversão Unity→px NÃO está na inspeção (o próprio `overlay.rs` diz "não inventada"); a Fase 3 mede. O `+2,0` é aplicado a todos os pontos da máscara, não só à pálpebra de cima (ver §1.5, ressalva 5). O `expandir_fator` 1,15 do Python **não existe** aqui. ✅ |

---

## 5. Problemas ordenados por risco (para a frente CMP)

**P0 — bloqueiam a compilação ou a execução:**

| # | Problema | Ficheiro:linha | O que a CMP deve fazer |
|---|---|---|---|
| P0-1 | `ctx.wants_keyboard_input()` — método **não existe** no egui 0.38.0 (só `egui_wants_keyboard_input()`, `context.rs:3521`). Erro de compilação provável (E0599). | `ui.rs:1206` | Trocar por `ctx.egui_wants_keyboard_input()`. |
| P0-2 | 21 `todo!()` na P1 — `Corretor::novo` / `MaquinaContato::nova` entram em pânico no arranque; o binário não corre. | `contato.rs:93-188`, `correcao.rs:47-95` | **Não tentar "testar o programa"** sem a decisão do agente principal sobre a P1. A compilação em si passa (os `todo!()` compilam), mas qualquer execução morre no arranque. |
| P0-3 | `eframe` / `epaint` / `winit` **não estão na cache local do cargo** (só o `egui` 0.38.0 está). O primeiro build tem de baixar a árvore toda do eframe. Além disso, `run_native` fora da thread principal falha sempre no Linux (winit exige a thread principal) — o código já trata com aviso e segue sem interface, mas no Windows está por provar. | `main.rs` (thread `"interface"`, `run_native`) | Antes do build: confirmar rede para o crates.io e o portão de RAM (≥ 500 MB). No build, verificar o comportamento headless neste servidor e registar o erro do winit. Se o `run_native` fora do `main` falhar também no Windows, aplicar o fallback já documentado no `main.rs` (trocar: `run_native` no `main`, `rodar` na thread). |

**P1 — prováveis erros de compilação ou divergências de fundo:**

| # | Problema | Ficheiro:linha | O que a CMP deve fazer |
|---|---|---|---|
| P1-1 | `nokhwa-core` **não está na cache local** — nenhuma API dele usada em `webcam.rs` foi verificável por leitura: `CameraFormat`, `RequestedFormat`/`RequestedFormatType`, `FrameFormat`, `Resolution`, `Buffer::resolution()`/`decode_image::<RgbFormat>()`, `CameraInfo::human_name()`/`as_index()`, `ApiBackend`. | `webcam.rs:57-63, 206-414` | No primeiro erro de compilação, conferir estes nomes primeiro (E0599/E0308). A frente W disse que verificou o `Cargo.toml` do crate em cache — mas o `nokhwa-core` não está na cache; a verificação dela não cobre estes nomes. |
| P1-2 | `AppContatoVisual: Send` não provado — o `Arc<Mutex<AppContatoVisual>>` atravessa para a thread da interface; se algum campo não for `Send`, o `spawn` falha a compilar. | `main.rs` (spawn da thread `"interface"`), `ui.rs:338` | Se o build falhar com "cannot be sent between threads", aplicar o fallback documentado no `main.rs` (ver P0-3). |
| P1-3 | **Centragem −3: texto vs código.** CONTRATO e `config.rs` dizem `(offset − 3)`; o código faz `dy = -(terco − 9) * fator` e `dx` sem subtração nenhuma. É fiel ao Python v1.0, mas não ao CONTRATO literal. | `overlay.rs:415-424`, `config.rs:146-147`, `CONTRATO.md` (§ 8 DIFERENTE, item 2) | Não é erro de compilação — é decisão de conteúdo: a Fase 3 tem de medir as duas leituras (terço−9 vs offset−3) e o coordenador/Silvio decidir qual é "nascer igual". Não fechar o DIFERENTE nº 2 como "implementado" até lá. |
| P1-4 | `desenhar_overlay` (8 params, com `ContextoOverlay`) **não é chamado por ninguém**; nenhum `ContextoOverlay` é construído em lado nenhum. Quando a P1 existir, o `Corretor` (hoje só `_privado: ()`) tem de o preencher. | `overlay.rs:363`, `correcao.rs:39-41` | Quando o `Corretor` existir, verificar a chamada `corrigir → desenhar_overlay` com o `ctx` preenchido (rolagem, giro_caixa, pupila_escala, centro_iris_cal, aviso_luz_baixa) — hoje é código morto. |

**P2 — defeitos de lógica / divergências (não bloqueiam a compilação):**

| # | Problema | Ficheiro:linha | O que a CMP deve fazer |
|---|---|---|---|
| P2-1 | `GravadorSessao::parar()` não é idempotente: `tmp_video`/`tmp_audio` nunca são limpos; 2ª chamada volta a correr o mux e devolve `Ok(Some(caminho de ficheiro já apagado))`. | `gravacao.rs:321,348-349,411` | Limpar `tmp_video`/`tmp_audio` no fim de `parar()` e devolver `Ok(None)` se já estiver parado. |
| P2-2 | Sem `quadros()` nem getters dos contadores do gravador (impedimento M nº 6). | `gravacao.rs:86-126` | Adicionar getters (`quadros`/`quadros_escritos`/`quadros_descartados`) ou confirmar com o coordenador que não são precisos. |
| P2-3 | Rótulo da resolução Alta: "3,7 MP (2560x1440)" vs código 2560×1600 (4,10 MP). | `ui.rs:894,915` vs `webcam.rs:80-88` | Corrigir o rótulo para "Alta — 4 MP (2560x1600)". |
| P2-4 | Overlay aloca ~10 `Vec` por olho por quadro; `main.rs` clona quadros várias vezes (`espelhar`, `compor_previa`, `quadro.clone()` no passthrough). B4 "sem alocação no caminho quente" não cumprido. | `overlay.rs:478-479,498-500,526,611,940,977,1047,1177`; `main.rs:compor_previa/espelhar` | Medir o p90 na Fase 3; se estourar, reutilizar buffers (o `Corretor` devia guardar os buffers — depende da P1). |
| P2-5 | Nomes de gravação em **UTC**, não hora local (diferença cosmética de −3 h no PC do Tony). | `gravacao.rs:668-739` (`nome_arquivo`/`data_hora_agora`) | Decisão do Silvio (STATUS R item 2) — manter UTC ou passar a local. |
| P2-6 | Sem handler SIGINT: Ctrl+C mata o programa sem parar o gravador (o mux final não corre, temporários ficam). | `main.rs` (ausência — `grep sigint\|ctrl_c\|signal` vazio) | Adicionar handler (ex.: `ctrlc` crate) ou registar como item pós-P1. |
| P2-7 | Doc errado: `config.rs` diz que a métrica do olho aberto está "implementada em `contato.rs`" — é `todo!()`. | `config.rs:11` | Corrigir o comentário quando a P1 existir. |
| P2-8 | Docs desatualizados em `webcam.rs`: linha 23 diz que o `Cargo.toml` fixa o nokhwa "SEM features" (falso — `input-native` ligado); linha 55 diz que o detector "vai para outra thread" (contradiz o `main.rs`). | `webcam.rs:23,55` | Corrigir os comentários. |
| P2-9 | `mensagem_estado` diz sempre "(backend OBS, ...)" mesmo com backend `Auto`; e o campo `license` do `Cargo.toml` ("MIT OR Apache-2.0") é inconsistente com o `virtualcam` AGPL se a opção A for escolhida. | `camera_virtual.rs:279-286`, `Cargo.toml:22` | Cosmético no 1º (o `Auto` resolve para OBS); o 2º depende da decisão de licença do Silvio (ver §6). |

**P3 — baixos (registar, não bloquear):**

| # | Problema | Ficheiro:linha |
|---|---|---|
| P3-1 | `main.rs:1173` — ramo `pular == 0` morto (`pular` nasce com piso 1 e nunca desce abaixo de 1). Inofensivo. | `main.rs:1173` |
| P3-2 | B18: o fallback para o geométrico escreve `d.modo = Geometrico` no desejo partilhado **sem** janela de graça (o corte da contagem tem 200 ms; este não) — pode haver 1 quadro de flicker se a UI escrever por cima. | `main.rs:688,1031` |
| P3-3 | `expandir` em `desenhar_overlay` não verifica "contato ligado" explicitamente — usa o `forca < 0.05` como proxy (retorno antecipado). | `overlay.rs:430` |
| P3-4 | `aplicar_desejo` usa `if let Ok(mut d) = self.estado.lock()` — ignora silenciosamente um trinco envenenado (o resto do código usa `unwrap_or_else(into_inner)`). | `main.rs:688,1031` e `aplicar_desejo` |
| P3-5 | `ms_gravar` (`Vec<f64>`, 1 por quadro) cresce sem limite durante a sessão. | `gravacao.rs:112-113` |
| P3-6 | `caminho_modelo`/`caminho_warp` caem para caminho absoluto `/home/hatch/...` — só para testes aqui. | `config.rs:298-315` |
| P3-7 | Cabeçalho de `deteccao.rs` diz timestamps `quadro * 1000 / fps`, mas o `main.rs` passa tempo de parede — decisão consciente (STATUS M item 7), mas o doc diverge. | `deteccao.rs:28-30` |

**O que a leitura NÃO encontrou (e só a compilação prova):** nomes de API
do `epaint` usados pela UI (`TextureHandle::set`,
`ColorImage::from_rgb`) — o `epaint` não está na cache local (ver P0-3);
nomes do `eframe` (`run_native`, `NativeOptions`, `ViewportBuilder`) —
idem; nomes do `nokhwa-core` (ver P1-1); `AppContatoVisual: Send`
(ver P1-2); e qualquer erro de tipos entre módulos que a leitura não
apanhe (ex.: coerções `Box<AppPartilhada>` → `Box<dyn App>`).

---

## 6. Relatório final (formato pedido)

### Feito
- Revisão integral por leitura dos 11 ficheiros `.rs` do crate
  (6.722 linhas) + `Cargo.toml`, `CONTRATO.md`, `STATUS_FASE2.md`,
  `BURACOS_V12.md`, `AUDITORIA_PARIDADE_V2.md` (§1/§5.1/§5.2) e
  `CAMERA_VIRTUAL_LICENCA.md`, sem correr nenhum comando `cargo` e sem
  editar nenhum `.rs`.
- Verificação independente das chamadas entre módulos (§2.2): nenhuma
  chamada com assinatura errada encontrada por leitura.
- Verificação dos nomes de API contra o código-fonte em cache:
  `mediapipe` 0.1.0 e `virtualcam` 1.0.0 conferidos e corretos;
  `egui` 0.38.0 conferido — **1 método inexistente encontrado**
  (`wants_keyboard_input`, P0-1).
- Tabelas de conformidade do contrato (§2), B1–B18 (§3) e dos 8
  DIFERENTE (§4); lista de problemas ordenada por risco com
  ficheiro:linha e ação para a CMP (§5).
- Confirmação/ajuste de todos os itens do `STATUS_FASE2.md` (§1.10 e
  abaixo): impedimentos M 1–8 todos confirmados; nomes UTC confirmados;
  `rfd` ausente (decisão do coordenador); checkbox G na contagem a
  funcionar (decisão do Silvio pendente); `quadros()` ausente;
  SIGINT ausente; `AppContatoVisual: Send` por provar;
  `output-threaded` não ligado (confirmado no `Cargo.toml`).

### Testado, com números
- **Só leitura — nada foi compilado nem executado** (ordem do Silvio).
  Números desta revisão (leitura, não execução):
  - Ficheiros lidos: 11 `.rs` + `Cargo.toml` + 5 documentos de referência.
  - Linhas revistas: 6.722 (tipos 122, config 316, contato 190,
    correcao 107, deteccao 387, overlay 1203, gravacao 739, webcam 414,
    ui 1243, camera_virtual 370, main 1561, lib 18).
  - `todo!()`: **21** (14 em `contato.rs` + 7 em `correcao.rs`); 0 nos
    outros 9 ficheiros (o `todo!()` do `main.rs:76` é só um comentário).
  - Chamadas entre módulos verificadas: **~30 em `main.rs` + 6 entre
    módulos** — todas com a assinatura certa por leitura.
  - Nomes de API de crates conferidos na cache: mediapipe 0.1.0
    (11 nomes — todos existem), virtualcam 1.0.0 (8 nomes — todos
    existem), egui 0.38.0 (13 nomes — 12 existem, **1 não existe**:
    `wants_keyboard_input`), nokhwa 0.10.11 fachada (5 nomes — existem).
  - RGB das lentes conferidos contra a auditoria §5.1: 4/4 exatos
    (arredondamento correto das médias do anel).
  - B1–B18: 9 resolvidos no código + 1 fechado por documentação, 3
    parciais, 2 bloqueados pela P1, 4 só E8.
  - 8 DIFERENTE: 3 implementados (nº 3, 4, 5), 1 implementado com
    ressalva (nº 2 — centragem), 1 pendente (nº 1 — esqueleto),
    1 documentado como divergência assumida (nº 6–8 — bundle),
    bónus `expandEyes` implementado com ressalva.

### Não testado e motivo
- **Compilação** (`cargo build`/`check`/`test`/`fmt`) — proibido nesta
  etapa por ordem do Silvio; é a frente CMP. Por isso os itens P0-3,
  P1-1, P1-2 e os nomes do `epaint`/`eframe` ficam por provar.
- **Execução** (7 vídeos, p90, detecção, gravação, UI, câmera virtual)
  — impossível sem a P1: o programa entra em pânico no arranque
  (`Corretor::novo`/`MaquinaContato::nova` são `todo!()`).
- **Webcam ao vivo / Windows / câmera virtual / fechar pelo X /
  diálogo de arquivo** (B14–B17) — sem equipamento aqui; só o PC do
  Tony (E8).

### Problemas
- 3 em P0 (§5): `wants_keyboard_input` inexistente (`ui.rs:1206`); 21
  `todo!()` da P1; `eframe`/`epaint`/`winit` fora da cache local.
- 4 em P1 (§5): `nokhwa-core` fora da cache; `Send` por provar;
  centragem −3 (texto vs código); `desenhar_overlay` sem chamador.
- 9 em P2 + 7 em P3 (§5): `parar()` não idempotente; sem `quadros()`;
  rótulo da Alta errado; alocações por quadro no overlay; nomes UTC;
  sem SIGINT; docs desatualizados (`config.rs:11`, `webcam.rs:23,55`,
  `deteccao.rs:28-30`); licença do `Cargo.toml` vs AGPL.
- **Atenção:** 2 dos 8 DIFERENTE não estão fechados (nº 1 pendente por
  bloqueio; nº 2 com divergência texto-vs-código) e 2 buracos (B9, B10)
  estão bloqueados pela P1.

### Decisão necessária
1. **Frente P1 (a decisão é do agente principal, não desta revisão):**
   `contato.rs`/`correcao.rs` continuam esqueleto por bloqueio; sem
   ela, a CMP compila mas não testa nada — o programa morre no arranque.
   A VRF não implementou, reescreveu nem continuou esse pedido.
2. **Centragem −3 (DIFERENTE nº 2):** o CONTRATO diz `(offset − 3)` e
   o código faz `(terço − 9)` em `dy` (e nada em `dx`). Qual das duas
   leituras é "nascer igual"? A Fase 3 tem de medir as duas; o
   coordenador/Silvio decide antes de fechar o item.
3. **Licença da câmera virtual (AGPL):** opção A (aceitar AGPL, rever
   o campo `license` do `Cargo.toml` e criar `THIRD-PARTY-NOTICES`),
   B (fila OBS própria) ou C (UnityCapture MIT por FFI)? Enquanto não
   houver decisão, o código fica como está (opção A escrita, backend
   `obs`, desligada neste servidor).
4. **Nomes de gravação UTC vs hora local** (diferença cosmética de
   −3 h no PC do Tony) — manter UTC ou passar a local?
5. **Checkbox G durante a contagem** (continua a funcionar e pausa a
   contagem, como no Python) — confirmar que é isto que o Silvio quer.
6. **`rfd` (diálogo nativo de arquivo):** adicionar só com aprovação
   na etapa final (decisão do coordenador) — o botão hoje usa o caminho
   digitado.
