# AVALIAÇÃO — RUST COMO ALTERNATIVA DE PILHA (teste-03)

**Data:** 2026-12-05 · **Frente:** RUST-AVALIACAO · **Ordem do Silvio (~16:18):**
o Unity/C# não funciona aqui (o servidor não aguenta o Editor), então verificar
as possibilidades de algo mais próximo deles com qualidade. Ele propõe **Rust**
(todo mundo migrando para Rust; mais agilidade, menos gargalo, resolve os
problemas).

**Correção de sequência do Silvio (~16:28) — vale para esta avaliação:**
esta frente é **SÓ PESQUISA E DOCUMENTAÇÃO, SEM teste de compilação**.
Compilar e executar é a ÚLTIMA coisa (Fase 3), só depois da transfusão escrita
e verificada. A ordem de execução, se o Rust for escolhido, é:
**(1) TRANSFUSÃO** — mover o programa funcionando (Python v1.2) para o Rust,
com TODAS as mudanças e TODAS as situações, resolvendo os 18 buracos B1–B18
na nova tecnologia; **(2) VERIFICAÇÃO** — conferir buracos e dificuldades até
tudo estar 100%, sem buraco, todos os pendentes resolvidos; **(3) COMPILAR /
TESTAR POR ÚLTIMO**; **(4) SÓ DEPOIS DE 100% — LIMPEZA** da base local
(apagar a estrutura Python e as outras tecnologias da base local, manter só a
nova tecnologia + nova config + os arquivos de referência/mapas; nada apagado
do GitHub — tudo já está salvo no repo organizado, 180 arquivos — e nada
apagado antes dos 100%). Nota honesta: apagar arquivos libera **disco** (já
há 141 GB livres), não RAM — o gargalo de compilação é o que está RODANDO,
não o que está guardado.

**O que esta frente fez e o que NÃO fez:** pesquisa com fontes e versões
(§1–§7) + leitura do plano (`PLANO_DESENVOLVIMENTO.md`), da pilha
(`PILHA_TECNOLOGIA.md`), da pesquisa do plugin Unity
(`PESQUISA_MEDIAPIPE_UNITY.md`) e do código Python v1.2. **Nada foi
compilado até o fim, nenhum binário foi produzido, nenhum teste foi
executado, nenhum arquivo do projeto foi editado, nada foi ao GitHub.**
O teste pequeno de compilação que estava na ordem original foi **cancelado**
pela correção das 16:28: ele tinha começado (toolchain instalada, projeto de
teste criado, build iniciado) e foi **interrompido** quando a correção chegou.
O que ficou dele é só o que foi observado até a interrupção, registrado na
§6 como evidência parcial — não como teste concluído. Nenhum código do
AICONTACT foi copiado; sem pagamento; sem credencial.

---

## 0. O contexto — o que o Rust teria que fazer (não reinventar)

| Item | Valor (fonte) |
|---|---|
| Programa | Contato ocular ao vivo, CPU, Windows 10/11, alvo **<33 ms/quadro** |
| PC do Tony | Xeon E5-2630 v3, 16 GB RAM, AMD RX 580 8 GB, webcam USB, sem RTX, sem NPU |
| Programa dele (AICONTACT v1.0.1) | Unity 2022.3.62f1 / C# Mono + MediaPipe Unity Plugin v0.16.3 + DirectShow UnityCam; técnica só AR overlay; 3 modelos TFLite no pacote |
| Nosso Python v1.2 (teste-02/, congelado) | Funciona e está medido: corrigindo warp 100/0/95,3/90,6/86,7/0%, overlay 67,3/82,3/67,2/54,0%; detecção 0/100/37,3/100/96/99,3/65,7%; p90 com janela única **40–48 ms NESTA VM** (acima dos 33 ms); loop sem janela 7,8–14,0 ms/quadro; **18 buracos B1–B18** na verificação v1.3 |
| Modelos (já no servidor) | `face_landmarker.task` **3.758.596 B** (oficial Google, md5 `b0e7274907a1644404fef66b28dd6d85`) e `warp.onnx` **2.531.703 B** (Icontact, MIT) |
| Conteúdo do bundle (verificado aqui com `unzip -l`) | `face_detector.tflite` 229.746 B + `face_landmarks_detector.tflite` 2.553.590 B + `geometry_pipeline_metadata_landmarks.binarypb` 19.376 B + `face_blendshapes.tflite` 955.312 B |
| `warp.onnx` (verificado em `contato_visual.py` 879–893) | Entradas `img [1,3,64,96]` float + `turn [1,2]` float; saídas `flow [1,2,64,96]` + `bright [1,1,64,96]`; 111 nós, opset 17; com entrada zero a saída é zero |
| Vídeos de teste | v01–v07, 960×540, 25 fps, ~15,8 s cada, em `.../projeto-contato-visual/teste_video/videos/` |
| Servidor | Linux Ubuntu 24.04.5, sem GPU/webcam, RAM quase esgotada, 141 GB livres em disco (ver §6) |

**A pergunta que esta avaliação responde:** o Rust cobre as 7 dimensões do
programa com peças reais, maduras e gratuitas — e o que ele resolve que o
Python e o Unity/C# não resolvem, e o que ele custa?

---

## 1. MediaPipe em Rust — o que existe de verdade

**Primeiro fato: o Google não publica API oficial em Rust.** O MediaPipe
oficial existe para Python, Android, iOS, Web (WASM) e C++ (mais a Tasks C
API). Em Rust, tudo é comunidade ou FFI. As rotas reais, em ordem de
viabilidade:

### 1.1 Rota primária — crate `mediapipe` 0.1.0 (bindings da Tasks C API)

| Item | Valor |
|---|---|
| Crate | `mediapipe` **0.1.0** — "Safe Rust bindings to the Google MediaPipe Tasks C API" |
| Repositório | https://github.com/nikicat/mediapipe-rs |
| Docs | https://docs.rs/mediapipe/0.1.0 |
| Licença | Apache-2.0 · MSRV Rust 1.85 |
| MediaPipe embutido | **0.10.35** (a versão atual do Google) |
| O que cobre | **FaceDetector + FaceLandmarker** (o resto da API tem o mesmo formato, mas só esses dois estão prontos) |
| Saída do FaceLandmarker | **478 landmarks** por rosto (468 da malha + 10 da íris), blendshapes opcionais, matriz de transformação opcional |
| Modos | `detect` (imagem), `detect_for_video` (vídeo, com `Timestamp`), `build_stream` (live stream com callback) |
| Opções do builder | delegate (CPU), `num_faces`, `min_face_detection_confidence`, `min_face_presence_confidence`, `min_tracking_confidence`, `output_blendshapes`, `output_transformation_matrixes` |
| Como chega a lib nativa | A crate **não linka** a lib — faz `dlopen` na primeira execução; baixa o `libmediapipe` (~34 MB) do **wheel oficial PyPI** `mediapipe-0.10.35`, verifica **SHA-256 fixado em código** e guarda em `$XDG_CACHE_HOME/mediapipe-rs/`; variável `MEDIAPIPE_LIB` permite apontar uma lib própria; sem a feature `download`, é preciso fornecer a lib |
| Plataformas pré-compiladas | linux-x86_64, macos-aarch64, windows-x86_64, windows-aarch64. **Não há linux-aarch64** (Pi/Jetson: compilar `//mediapipe/tasks/c:libmediapipe.so` do zero com Bazel) |
| SHA-256 fixado (linux-x86_64) | `db9a579df48cffe9570cd3e93f6a5d2dd089a1103b846c60c5b5de8a21c38db0` (wheel `mediapipe-0.10.35-py3-none-manylinux_2_28_x86_64.whl`, em `src/loader.rs`) |
| Maturidade | **v0.1.0, ~310 downloads** (contagem lib.rs) — muito jovem, **mantenedor único** (nikicat). O desenho é bom: carrega os dois layouts de ABI (pré/pós-renomeação `Mp*` de 2026-05-14) e os tipos carregam o espaço de coordenadas (`PixelPoint` vs `NormalizedPoint`, conversão só via `to_pixels(size)`) — é o tipo de detalhe que evita o erro clássico de trocar px por normalizado |

**Por que esta é a rota primária:** é a **Task API de verdade** — o mesmo
bundle `face_landmarker.task`, os mesmos 478 landmarks com os mesmos índices
(468–477 = íris), o mesmo grafo interno, CPU, um rosto por vez. Nada de
reembalar modelo, nada de reimplementar grafo. O README do crate diz, com
razão, que todo outro binding Rust de MediaPipe estava abandonado (2020–2022)
ou era só WASM, e que a maioria usava a Solutions API que o Google
descontinuou em 2023.

**Riscos (honestos):** versão 0.1.0 com um mantenedor só — se ele parar, o
projeto assume a manutenção (o código é pequeno e Apache-2.0, mas é um
risco); a lib nativa é baixada na primeira execução (precisa de internet
uma vez — há aqui e no PC do Tony — ou a lib tem de ser embarcada junto ao
programa, o que é permitido: é a lib oficial do Google, Apache-2.0).

### 1.2 Rota de fallback A — tract 0.23.11 (inferência pura em Rust)

| Item | Valor |
|---|---|
| Crate | `tract` **0.23.11** — "Tiny, no-nonsense, self contained, TensorFlow and ONNX inference" |
| Repositório | https://github.com/sonos/tract · Docs https://docs.rs/tract/0.23.11 |
| Licença | MIT OR Apache-2.0 · MSRV Rust 1.91 |
| Uso real | Motor de inferência da **Sonos** em produção (wake-word, reconhecimento de fala em streaming) — é o runtime Rust mais provado que existe |
| Formatos | ONNX ✓ · NNEF ✓ · **TensorFlow Lite (legacy) ✓** · TensorFlow 1 frozen graph (legacy) ✓ — tabela da documentação do próprio tract; exemplo `tflite-mobilenet-v3` no repositório |

**O que o tract NÃO resolve sozinho:** o `face_landmarker.task` é um zip.
Com o tract, seria preciso descompactar o bundle, carregar
`face_detector.tflite` + `face_landmarks_detector.tflite` (+ `face_blendshapes.tflite`
só se blendshapes for ligado) e **reimplementar em Rust a lógica do grafo
Tasks** — detecção, NMS, cálculo do ROI do rosto, recorte/normalização,
landmarks, tracking entre quadros. Isso é trabalho real, sem referência
pronta em Rust, e é exatamente o que a Tasks C API (rota 1.1) já faz.

**Cobertura de operadores — NÃO provada:** o tract marca o TFLite como
"legacy" e a cobertura de ops para o BlazeFace e o FaceMesh V2 não está
provada. Verificação feita aqui: `strings` nos dois `.tflite` não achou
nomes de operadores customizados (só a string de metadado "MediaPipe"; o
modelo de blendshapes usa `strided_slice` e ops padrão) — mas isso **não
prova** que o tract carrega os dois modelos. **Verificação da Fase 3:**
um programa mínimo que carrega os dois `.tflite` no tract e roda um quadro
— se algum operador faltar, o tract recusa na carga, com o nome do
operador no erro.

### 1.3 Rota de fallback B — ort 2.0.0-rc.15 (ONNX Runtime) para o warp — e para o rosto em ONNX

| Item | Valor |
|---|---|
| Crate | `ort` **2.0.0-rc.15** — "A safe Rust wrapper for ONNX Runtime 1.31" |
| Repositório | https://github.com/pykeio/ort · Docs https://ort.pyke.io/ |
| Licença | MIT OR Apache-2.0 · MSRV Rust 1.92 · ~19,8 M downloads totais no crates.io |
| Estado | 2.0.0 ainda em release candidate (rc.13 em 2026-07-28, rc.15 atual); usado por Hugging Face TEI, Google Magika, fastembed-rs, Ultralytics YOLO Rust |
| Binários | Por padrão baixa binários pré-compilados do CDN do mantenedor (`cdn.pyke.io`); alternativamente `load-dynamic` (carrega a `.so`/`.dll` em tempo de execução, sem link) |

**Para o `warp.onnx`, o `ort` é o caminho natural:** é o mesmo ONNX Runtime
que o Python usa (onnxruntime 1.32.0), mesmo modelo, mesmo opset 17, mesma
CPU. Nada a converter.

**Bloqueio medido neste servidor (ver §6):** o download padrão do `ort`
(`download-binaries`) **falha aqui** — `cdn.pyke.io` responde **403 "Your
request was blocked"** (WAF do CDN). A saída **identificada, NÃO verificada:**
usar `load-dynamic` + a `libonnxruntime.so` do **wheel oficial PyPI**
(`onnxruntime` 1.32.0, 27,8 MB — o `pypi.org` responde 200 daqui). É o
mesmo contorno documentado publicamente para esse caso.

**Para o rosto em ONNX (sem TFLite):** existe a conversão de terceiros
**NardoCreations/mediapipe-face-onnx** (Hugging Face,
https://huggingface.co/NardoCreations/mediapipe-face-onnx): o
`face_landmarker.task` oficial convertido de TFLite para ONNX com `tf2onnx`
(opset 17) — `detector` (BlazeFace, entrada 1×128×128×3) + `mesh` (entrada
1×256×256×3, 478 pontos × 3), com resposta dentro de **3·10⁻⁴** do TFLite
original; pesos do Google inalterados, Apache-2.0. É um artefato de
**terceiro** (não do Google): usá-lo exigiria fixar o hash e verificar o
conteúdo antes de qualquer uso. Com ele, detecção + malha + íris rodariam
todas sob o `ort`, sem TFLite e sem o crate `mediapipe` — mas a lógica do
grafo (NMS, ROI, tracking) continuaria sendo nossa, como na rota tract.

### 1.4 Descartadas

| Opção | Por quê |
|---|---|
| **WasmEdge mediapipe-rs** (https://github.com/WasmEdge/mediapipe-rs) | Biblioteca Rust para tarefas MediaPipe, com `FaceLandmarkerBuilder` e exemplo com o nosso `.task` — mas roda **só dentro do sandbox WasmEdge (WASI-NN)**. Para um programa desktop nativo, seria empilhar um runtime WASM inteiro por baixo do programa. Não é o caminho nativo. |
| **FFI direto ao C++ do MediaPipe (Bazel)** | O Google não distribui lib C pré-compilada para desktop; compilar o MediaPipe do zero exige Bazel + toolchain C++ pesada — o mesmo custo que o plugin Unity tem, sem o Unity. O crate `mediapipe` (§1.1) já entrega o equivalente via wheel oficial. |
| **`tauri-plugin-mediapipe` 0.1.0-alpha.2** | Pré-alfa, só mão (`hand_landmarker`); a inferência roda em **WASM dentro do WebView**, não nativa; Windows/Linux **não testados**. Não serve. |

### 1.5 Íris — algum crate entrega pronto?

**Não, e não precisa.** Nenhum crate entrega "iris tracking pronto" além
do resultado do FaceLandmarker: o bundle devolve **478 landmarks**, e os
10 da íris são os índices **468–477** (5 por olho: centro + 4 do contorno)
— os mesmos índices que o Python já usa. O modelo separado `iris_landmark`
(2.539.984 B, da via legada do AICONTACT) **não é necessário** na via Task
API. O que é nosso de qualquer forma — centro da íris, direção do olhar,
rolagem, olho aberto, temporização, overlay em camadas — é lógica nossa,
igual em qualquer linguagem. O que o Rust precisa entregar é só o
**resultado** (os 478 pontos por quadro, rápido) — e as rotas 1.1/1.2/1.3
entregam isso, cada uma com seu custo.

### 1.6 Veredito da dimensão 1 — VIÁVEL, com ressalvas

O MediaPipe em Rust **existe e cobre o nosso caso**: a rota primária é o
crate `mediapipe` 0.1.0 (Task API de verdade, mesmo bundle, mesmos 478
landmarks), com dois fallbacks reais (tract para os `.tflite`, ort+ONNX
para o warp e, se preciso, para o rosto convertido). O que **não** existe
é um "pip install mediapipe" em Rust — não há pacote oficial do Google, e
a rota primária depende de um crate v0.1.0 de mantenedor único, com
download da lib nativa na primeira execução. O risco é gerenciável
(fallbacks documentados), mas tem que ser assumido com os olhos abertos.

---

## 2. Captura de webcam em Rust

| Item | Valor |
|---|---|
| Crate | `nokhwa` **0.10.11** (15/05/2026) — "A Simple-to-use, cross-platform Rust Webcam Capture Library" |
| Repositório | https://github.com/l1npengtul/nokhwa · Docs https://docs.rs/nokhwa/0.10.11 |
| Licença | Apache-2.0 |
| Backends (`input-native`) | **V4L2 no Linux · MediaFoundation no Windows · AVFoundation no macOS** — uma API só |
| Formatos | MJPEG, NV12, YUY2, RGB24, GRAY; lista de dispositivos, consulta de capacidades (resoluções, fps) |
| Estado | Mantido, sem pressa: ~800 estrelas, ~57 issues abertas, último push em maio/2026; releases 0.10.9 (jul/2025) → 0.10.10 (nov/2025) → 0.10.11 (mai/2026) |
| Ressalvas conhecidas | Issue #225 (aberta desde jan/2026): pedir MJPEG e chamar `buffer()` devolve RGB cru (3,68 MB em vez de ~18 KB); a documentação é **silente sobre newest-vs-oldest frame** (se o quadro devolvido é o mais recente ou o mais antigo da fila — importa para a latência); defeitos no backend macOS (SIGABRT e outros — **irrelevante aqui: o alvo é Windows**) |

**Veredito: resolve.** O `nokhwa` cobre a webcam no Windows (MediaFoundation)
e no Linux (V4L2 — o que permite testar a captura em modo arquivo/webcam
aqui, se houvesse câmera). O risco é baixo-médio: é o crate padrão para isso
em Rust, mas tem as ressalvas acima e o ritmo de manutenção é lento. A
alternativa seria o crate `opencv` (bindings do OpenCV — pesado para
instalar no Windows) ou MediaFoundation direto via `windows-rs` (mais
trabalho manual). Nenhuma das duas é melhor como primeira tentativa.

---

## 3. Câmera virtual no Windows em Rust

Três vias, em ordem de viabilidade:

### 3.1 Crate `virtualcam` 1.0.0 — o equivalente Rust do pyvirtualcam

| Item | Valor |
|---|---|
| Crate | `virtualcam` **1.0.0** (22/07/2026) — "Cross-platform Rust output for virtual cameras" |
| Docs | https://docs.rs/virtualcam/1.0.0 · lib.rs https://lib.rs/crates/virtualcam |
| Licença | **AGPL-3.0** — ver ressalva abaixo |
| Tamanho | 5,5K linhas (sem comentários), 3 releases (1 estável) |
| API | Uma só: `Camera::builder(largura, altura, fps).format(...).build()`, `camera.send(&frame)`; aceita RGB, BGR, RGBA, cinza, I420, NV12, YUYV, UYVY |
| Backends | **Windows 11 `media-foundation`** (VCam própria embutida) · **Windows 10/11 `obs`** (fila de memória compartilhada do OBS Virtual Camera) · **Linux `v4l2`** (v4l2loopback, mmap) |
| Ordem automática | No Windows 11, usa a MediaFoundation se a VCam estiver registrada; senão, OBS |
| Uso real | Usado pelo `quest-scrcpy-obs` (cliente scrcpy em Rust) para expor a tela como webcam no Zoom/Discord/navegador |

**O backend `obs` é o MESMO mecanismo do Python:** escreve quadros NV12
com timestamp na fila de memória compartilhada que o filtro DirectShow do
OBS Virtual Camera lê — o OBS nem precisa estar rodando, só instalado
(OBS Studio 26.1+). É o caminho que o nosso Python já usa e funciona.

**Ressalva de licença — AGPL-3.0:** é copyleft forte. Incluir o crate
significa que o **binário distribuído carrega as obrigações da AGPL**
(disponibilizar o fonte correspondente completo a quem receber o binário).
O nosso programa é gratuito, então a AGPL não impede nada — mas é uma
obrigação a assumir e documentar (o `quest-scrcpy-obs` registra exatamente
isso no `THIRD-PARTY-NOTICES.md` dele). Se o Silvio não quiser AGPL no
programa, a via 3.2 resolve sem ela.

**Ressalva de idade:** 1.0.0 de julho/2026 — jovem, poucas releases. E o
backend MediaFoundation exige compilar fonte C++/WinRT e registrar a
`VCamSource.dll` com `regsvr32` **com admin** (instalador próprio do
crate, com hashes SHA-256 fixados).

### 3.2 Escrever a fila OBS em Rust, sem o crate (via `windows-rs`)

O protocolo é público e está no `pyvirtualcam` (`native_windows_obs/` —
`shared-memory-queue.c`, copiado do OBS): detectar o OBS pela chave de
registro do filtro DirectShow (CLSID
`{A3FCE0F5-3493-419F-958A-ABA1250EC20B}`), criar a fila com
`video_queue_create(largura, altura, intervalo)`, converter o quadro para
**NV12** (único formato do OBS Virtual Camera) e escrever com
`video_queue_write(dados, timestamp)` — timestamp de
`QueryPerformanceCounter`. É trabalho pequeno-médio, todo em Rust com
`windows-rs`, sem dependência AGPL e sem DLL nova. É a via recomendada se
a AGPL for um problema.

### 3.3 Outras vias

| Via | Situação |
|---|---|
| **FFI para o UnityCapture (MIT)** | O mesmo filtro do plano C# — pacote já pesquisado em `teste-02/camera-virtual/` (CLSIDs próprios). Em Rust, seria FFI para a DLL C, como o C# faria interop. Válido, mas é a mesma DLL a compilar/instalar no Windows. |
| **DirectShow do zero via `windows-rs`** (0.58.0, `Win32_Media_DirectShow`) | Os bindings existem, mas escrever um filtro-fonte COM do zero é o caminho mais difícil — e a Microsoft marca o DirectShow como **legado** (recomenda MediaFoundation). Não é a primeira tentativa. |
| **`MFCreateVirtualCamera` (Windows 11)** | API moderna do Windows — mas **só existe no Windows 11** (build 22000+). No Windows 10 o caminho é o OBS. O PC do Tony é Windows 10/11 (confirmar qual na E8) — a via OBS cobre os dois. |

**Veredito: resolvido por duas vias** (`virtualcam` com AGPL, ou fila OBS
própria sem AGPL). **Validação só no Windows** (E8): nada disso pode ser
testado neste servidor Linux.

---

## 4. Interface em Rust

O que a janela precisa ter (do layout dele, `LAYOUT_AICONTACT.md`): janela
única, vídeo à esquerda, painel Settings à direita com rolagem, 4 botões de
cor da íris, 3 sliders de brilho (íris/esclera/pupila), resolução, tela
dividida, contorno do rosto, contato + contagem 5:00, temporização,
calibração, proteções, câmera, câmera virtual, centro, prévia, estado
(ms/quadro) — ~30 controles + 22 atalhos de teclado. Tudo isso existe como
widget nas frameworks abaixo.

| Framework | Versão (crates.io, 2026-12-05) | Licença | Modelo | Estado | Para a nossa janela |
|---|---|---|---|---|---|
| **egui** (+ eframe, wgpu) | **0.38.0** · MSRV 1.95 | MIT OR Apache-2.0 | Immediate mode, tudo em código Rust | 0.x, muito usado (Rerun, etc.); releases com breaking changes | **Recomendada (primária).** Upload de textura por quadro é natural (é o que ferramentas de vídeo em egui fazem); sliders, botões, toggles, painéis com rolagem e atalhos de teclado são de primeira classe; binário único, sem webview |
| **iced** | **0.14.0** · MSRV 1.88 | MIT | Elm-style (estado, mensagens, view) | 0.x; o próprio README o chama de experimental; árvore de dependências enxuta (140 crates); sem a11y estável | Viável, mas experimental e sem a vantagem do egui para vídeo ao vivo |
| **slint** | **1.19.1** · MSRV 1.95 | GPL-3.0-only OU LicenseRef-Slint-Royalty-free-2.0 OU comercial | Declarativo (.slint compilado) | **Único 1.x estável** do grupo desenhado por framework; backend de software existe; usado pelo LibrePCB (C++) | **Segunda opção.** Visual mais nativo e declarativo; a licença GPL-3.0 como opção é compatível com programa gratuito, mas restringe redistribuição fechada — registrar |
| **tauri** | 2.x estável; **3.0.0-alpha.6** no crates.io | Apache-2.0 OR MIT | Webview do sistema (HTML/TS) + núcleo Rust | 2 é estável | **Descartado para este programa.** Soma npm + WebView2 no Windows; o quadro de vídeo teria de atravessar a webview (latência); o plugin MediaPipe de Tauri é WASM pré-alfa (§1.4). Complexidade sem ganho para vídeo + painel |

**Veredito: egui (primário), slint (segundo).** Nenhuma das duas é o Unity
uGUI dele — a interface ficaria *parecida* (mesma organização, mesmos
botões e posições), não *idêntica* em toolkit. Isso é o mesmo tipo de
diferença que o tkinter já tem hoje; o que muda é o acabamento, não as
funções.

---

## 5. Gravação

**Via recomendada: ffmpeg por linha de comando, via `std::process::Command`
— o MESMO comando do Python, sem binding nenhum.**

- O Python já grava assim (`GravadorSessao`): rawvideo bgr24 → libx264
  **CRF 18, preset ultrafast, tune zerolatency**, 30 fps; faixa silenciosa
  `anullsrc` 48 kHz estéreo → aac; nome `yyyy-MM-dd-HH-mm-ss-XXXXX`; pasta
  `Videos/ContatoVisual/Gravacoes`; mux final, intermediários apagados;
  escrita em thread com fila. Em Rust é o mesmo `Command::new("ffmpeg")`
  com os mesmos argumentos, mesma thread + fila (com `std::thread` +
  `std::sync::mpsc`).
- **ffmpeg 8.1.2 já está presente neste servidor** (medido). No Windows,
  embarca-se o `ffmpeg.exe` público (o mesmo que o plano C# prevê — o
  `ffmpeg.exe` dele é do RockVR, proprietário, não reutilizável).
- A alternativa com binding (`ffmpeg-next` **8.1.0**) existe, mas exige as
  bibliotecas de desenvolvimento do FFmpeg **7–8** — e o Ubuntu 24.04
  empacota FFmpeg **6.x** (seria preciso PPA ou compilar o FFmpeg do zero:
  10–20 minutos + ~1 GB) — e no Windows tem o problema conhecido de link
  estático (faltam libs de sistema como `BCrypt*`, `MF*`, DirectShow).
  Nenhum ganho sobre o CLI para o nosso caso.

**Veredito: resolvido, risco zero.** A gravação é a dimensão mais simples
da pilha em Rust — é literalmente o mesmo comando, chamado de outra
linguagem.

---

## 6. O que compila e testa NESTE servidor vs o que só o Windows / o PC do Tony fecha

*Avaliada SÓ com os fatos medidos — nenhum teste de compilação foi
executado nesta frente, por ordem da correção das 16:28.*

### 6.1 Fatos medidos

| Item | Medido | Quando / por quem |
|---|---|---|
| cargo/rustc | **NÃO instalados** (rustup e crates.io alcançáveis) | agente principal, ~16:19 |
| Disco | **143 GB livres** em `/home` | agente principal, ~16:19; confirmado 142 GB depois |
| CPU | 4 núcleos, carga **0,19** | agente principal, ~16:19 |
| RAM | 7.934 MB totais; **só 158 MB livres / 367 MB disponíveis**; swap 1.024 MB com **447 MB já em uso — a máquina já está fazendo swap** | agente principal, ~16:19 |
| RAM (minhas medições) | 184 MiB livres / 354 MiB disponíveis; depois 196/241; depois 154/690 (o "disponível" flutua com cache) | esta frente, durante o trabalho |
| `/tmp` | **tmpfs de 512 MB** — encheu a **100%** durante a tentativa interrompida (projeto de teste + wheel); o diretório de build **NÃO pode ficar em /tmp** | esta frente |
| Toolchain (instalada ANTES da correção) | rustup, perfil minimal, **stable 1.100.1 (2026-11-25)**; `~/.rustup` 600 MB + `~/.cargo` 195 MB | esta frente, antes das 16:28 — **nada instalado depois da correção** |
| Build parcial (antes da interrupção) | `cargo build --release -j1` do projeto de teste levou **3m28s** até travar no download do `ort-sys` — medida de velocidade de compilação parcial, **não de sucesso** | esta frente |
| `ort` download-binaries | **BLOQUEADO aqui:** `cdn.pyke.io` responde **403 "Your request was blocked"** (WAF do CDN); verificado com `curl` e com User-Agent de navegador; a URL é a do `dist.tsv` do `ort-sys` | esta frente |
| Swap de 75 GB (tentativa de resolver a RAM) | **Tentado e BLOQUEADO:** por ordem do Silvio (~16:31–16:33), converter 75 GB de disco em swap — arquivo criado corretamente (`/home/hatch/swapfile-75g`, NOCOW, `fallocate` 75G OK, `mkswap` OK, 75 GiB), mas o `swapon` falhou: **"Operation not permitted"**, mesmo como root COM `CAP_SYS_ADMIN` (bit 21 confirmado). Teste com arquivo pequeno (128 MB, mesma preparação) falhou do mesmo jeito — **o `swapon` em si está bloqueado nesta máquina (nível de plataforma/sandbox)**, não é o arquivo nem o tamanho. Arquivo removido; disco de volta a 141 GB livres. A swap pré-existente de 1 GB (`/dev/loop0`, ~478 MB em uso) continua funcionando. **Não tentar o `swapon` de novo** | agente principal, ~16:31–16:33 |
| PyPI | `pypi.org` responde **200** daqui | esta frente |
| ffmpeg | **8.1.2** presente no servidor | esta frente |
| Vídeos e modelos | v01–v07 (960×540, 25 fps) e os dois modelos presentes, com os tamanhos conferidos (§0) | esta frente |

**Restrição da Fase 3 (RAM é o gargalo, e não há como aumentá-la com swap):**
instalar o Rust não é problema (~1 GB); compilar um programa Rust
**pequeno** deve funcionar; compilar um projeto **grande** (FFI MediaPipe /
tract / ort / crates de UI) é arriscado agora — o `rustc` come memória
(crates pesados levam **1–2 GB cada**) e precisaria de `-j1` + paciência ou
memória liberada. A saída que o Silvio ordenou — converter 75 GB de disco
em swap — **foi tentada e está bloqueada em nível de plataforma** (`swapon`
recusado mesmo como root com `CAP_SYS_ADMIN`; ver tabela acima): a RAM da
Fase 3 é a que existe (a disponível flutua entre ~367 e ~690 MB conforme os
agentes terminam), e a alternativa é liberar RAM parando processos ociosos
ou compilar com `-j1` e aceitar a lentidão. Rodar um binário Rust já
compilado aqui (modo arquivo de vídeo nos 7 vídeos) seria leve (dezenas de
MB) — **é a COMPILAÇÃO que pesa, não a execução.**

### 6.2 O que DÁ para compilar e testar aqui (Fase 3, depois da transfusão + verificação)

- Compilar o programa Rust (pequeno a médio; `-j1`; diretório de build
  fora do `/tmp`, ex.: `~/.cache` ou scratch no workspace; paciência).
- Rodar em **modo arquivo de vídeo nos 7 vídeos** (decodificação via
  ffmpeg CLI, como o Python faz; o binário é leve) e medir ms/quadro e
  detecção % com a mesma lógica de harness.
- Testes unitários com `cargo test` (lógica E2, fade, pupila, expansão,
  temporização, contagem).
- Verificar o download de primeira execução do `libmediapipe`
  (files.pythonhosted.org — PyPI alcançável) e o contorno do `ort`
  (`load-dynamic` + lib do wheel PyPI) — **ambos identificados, nenhum dos
  dois executado**: são itens da Fase 3, não fatos desta avaliação.

### 6.3 O que NÃO DÁ aqui — só no Windows / no PC do Tony

| Item | Por quê | Onde fecha |
|---|---|---|
| Webcam real | Sem `/dev/video` aqui (regra A16, como sempre) | E8 (Tony) |
| Câmera virtual (qualquer via) | Só existe e só se registra no Windows, com admin | E8 (Tony) |
| `.exe` final | Cross-compile para Windows existe em princípio (alvo `x86_64-pc-windows-gnu` via mingw), mas o `.exe` não pode ser executado nem validado aqui; o alvo MSVC precisa de toolchain Microsoft | E8 (Tony) |
| p90 final com janela única | Só vale no hardware dele (Xeon, Windows nativo) | E8 (Tony) |
| Escala do `distanceBuffer = 15` (o DESCONHECIDO) | Precisa da cena ao vivo | E8 (Tony) |
| Teste ao vivo completo (E7) | Webcam + Windows + uso real | E8 (Tony) |

### 6.4 O teste de compilação — cancelado, com o registro do que foi observado

O teste pequeno estava na ordem original ("se der") e foi **cancelado pela
correção das 16:28**. O que foi observado até a interrupção, sem enfeite:

1. O toolchain instala normalmente (rustup, perfil minimal, stable
   1.100.1).
2. O projeto de teste (binário mínimo com `mediapipe` 0.1.0 + `ort`
   2.0.0-rc.15 + `ndarray`, para rodar o FaceLandmarker em 100 quadros do
   v02 e o `warp.onnx` 100 vezes) resolveu as dependências no crates.io e
   compilou as dependências por 3m28s com `-j1`, até o `ort-sys` falhar no
   download dos binários pré-compilados (403 do CDN, §6.1).
3. A troca para `load-dynamic` foi escrita no `Cargo.toml`, mas o build
   **não foi retomado** — a correção chegou antes. **Não está verificado.**
4. **Nenhum binário foi produzido, nada foi executado, nenhum número de
   ms/quadro em Rust existe.** O código-fonte do teste ficou guardado
   (não compilado) em `~/.cache/rust-avaliacao/teste/` (fora do workspace,
   fora do projeto) para a Fase 3, se o Rust for escolhido; os artefatos
   parciais de compilação foram apagados.

---

## 7. Comparação honesta — Python vs Unity/C# vs Rust + o custo da terceira troca

### 7.1 Lado a lado, camada por camada

| # | Camada | Python v1.2 (o que funciona hoje) | Unity/C# (a pilha dele) | Rust (avaliado aqui) |
|---|---|---|---|---|
| 1 | Linguagem / runtime | Python 3.12 + OpenCV; 5 pacotes pinados; `instalar.bat` + `verificar.py` | Unity 2022.3.62f1 Mono, C#; Editor 3–5 GB download, ~7–10 GB disco; conta Unity ID + licença Personal (grátis abaixo de US$ 200 mil); splash "Made with Unity" no Personal 2022.3 | Rust stable 1.100.1; `cargo`, binário único; **gratuito, sem conta, sem licença, sem splash** |
| 2 | Motor do olhar | MediaPipe Python 0.10.32, `FaceLandmarker`, bundle único | MediaPipe Unity Plugin v0.16.3, Task API, bundle único (478 landmarks) | **O mesmo motor, por outra amarra:** crate `mediapipe` 0.1.0 (Tasks C API, MediaPipe 0.10.35, mesmo bundle, mesmos 478 landmarks) — ou tract/ort como fallback |
| 3 | Modelos | `face_landmarker.task` oficial Google + `warp.onnx` (Icontact MIT) | 3 TFLite separados no pacote (via legada — **removida do plugin na v0.15.0**; o caminho suportado hoje é o bundle único) | **Os mesmos arquivos servem** (bundle único na rota `mediapipe`; `.tflite` separados na rota tract; ONNX convertido na rota ort) |
| 4 | Técnica do contato | 3 modos: warp (padrão) + geométrico + overlay | Só overlay (AR) | Os 3 modos são portáveis: overlay é desenho 2D; geométrico é matemática; warp é ONNX sob o `ort` |
| 5 | Câmera virtual | pyvirtualcam + OBS (depende do OBS instalado) — PIOR da auditoria | UnityCam DirectShow embutida (DLL proprietária — não reutilizável; UnityCapture MIT no lugar) | `virtualcam` 1.0.0 (**AGPL-3.0**) com backend OBS (mesmo mecanismo do Python) ou Win11 MF; ou fila OBS própria sem AGPL; ou UnityCapture via FFI |
| 6 | Gravação | FFmpeg CLI, CRF 18, 1920×990 @30 | FFmpeg embutido (RockVR), mesmo comando | **FFmpeg CLI, o mesmo comando** — risco zero |
| 7 | Interface | tkinter, janela única, mesmas funções | Unity uGUI, janela única, layout dele | egui 0.38.0 (primária) ou slint 1.19.1 — mesma organização, toolkit diferente |
| 8 | Persistência | `config.json` | PlayerPrefs | `config.json` / TOML / `serde` — trivial |
| 9 | Loop / temporização | `time.monotonic()`, 30 fps | Corrotinas Unity | Loop próprio com `Instant` / thread dedicada — trivial |
| 10 | **Compila e testa AQUI?** | **Sim** — é o que foi feito até hoje (7 vídeos, harness, 18 buracos achados) | **Não** — Editor não abre (sem GPU, SO fora do suportado, RAM abaixo do mínimo); todo teste real só no PC do Tony | **Sim, com as restrições de RAM da §6** — é a única das três que compila e testa neste servidor |
| 11 | Distribuição | Python + venv + `instalar.bat` | `.exe` único + pasta `Data` (zip, como ele) | **Binário único** (+ a lib do MediaPipe e o ffmpeg ao lado, se embarcados) |

### 7.2 O ponto honesto sobre desempenho — "Rust é mais rápido" precisa de medida

A detecção roda no **mesmo núcleo nativo** nas três pilhas (C++ do
MediaPipe / ONNX Runtime). A linguagem só troca o **invólucro** — e o
Python já mede o loop sem janela em **7,8–14,0 ms/quadro** em todos os
modos. O que estoura o p90 (40–48 ms nesta VM) é a **janela + a contenção
desta VM**, não o Python em si. O ganho do Rust é **plausível, não
medido**: sem GIL, sem pausas de GC, janela egui/wgpu em vez de
tkinter/Xvfb, loop sem interpretador. Mas o custo da janela em Rust
**não foi medido** — só a Fase 3 mede, nos 7 vídeos, com e sem janela.
Quem prometer que o Rust "resolve os 33 ms" sem essa medida está
vendendo palpite. O que o Rust resolve **com certeza** é: compilar aqui,
distribuir um binário único, e eliminar as classes inteiras de bug que o
compilador pega (uso após free, data race, null) — os 18 buracos B1–B18,
que são de **lógica** (thread presa, atalho revertido, contagem que pula),
teriam de ser re-verificados um a um na nova tecnologia de qualquer forma.

### 7.3 O custo da terceira troca (Python → C# → Rust)

| O que existe hoje | Tamanho / medida | No Rust, perde-se? |
|---|---|---|
| Programa Python `contato_visual.py` + `janela_controle.py` | **4.005 linhas**, 71 defs | **Sim** — reescrita total em Rust |
| Harnesses de teste | **8.914 linhas** | **Sim** — refeitos em Rust (o harness novo pode reaproveitar a ideia, não o código) |
| Relatórios e medições v0.5–v1.2 | 8 relatórios + JSONs, 7 vídeos | **Sim, como evidência** — tudo a remediar no Rust |
| Testes unitários | v1.2 **26/26** passando | **Sim** — refeitos (`cargo test`) |
| E7 preparado (`ROTEIRO_E7.md`, `medir_e7.py`) | Preparado para o Python | **Sim** — roteiro e medidor refeitos para o Rust |
| O mapa (75 itens A1–A75, 72 parâmetros, CHECKLIST) | Documentação | **Não** — é agnóstico de linguagem e continua sendo a referência; é o que torna qualquer porte possível |
| Modelos públicos | Arquivos + origem verificada | **Não** — os mesmos arquivos servem (§1) |
| O que o C# já tem pronto e se perde | `ESPECIFICACAO_CSHARP.md` (586 linhas), `PESQUISA_MEDIAPIPE_UNITY.md`, `PLANO_DESENVOLVIMENTO.md` (E0–E9) | **A especificação sobrevive como referência** (é agnóstica), mas o trabalho de porte teria de ser refeito para o Rust; o plano E0–E9 teria de ser reescrito (as etapas são as mesmas, as peças mudam) |
| Decisão pendente | Unity em espera até a decisão (HOLD) | O Rust, se escolhido, substitui o C# como alvo da reconstrução |

**O que só o Rust resolve:** compilar e testar **aqui** (o Unity não
consegue), desempenho nativo sem GC/interpretador, binário único sem venv
e sem Editor, sem conta e sem licença. **O que só o C# tem:** ser a pilha
dele (mesmo plugin, mesma Task API, mesma câmera DirectShow, mesma UI
uGUI). **O que o Rust NÃO resolve:** não é a pilha dele — a distância
para o Unity é a mesma do Python; o igual, nos três casos, são os
**modelos públicos do MediaPipe**, não o framework. E a vantagem de
"compilar aqui" só aparece na **Fase 3**, depois da transfusão já escrita
e verificada — ou seja, o grosso do trabalho (transfusão + verificação)
acontece no escuro nas três opções; o Rust só muda o que acontece no fim.

### 7.4 Recomendação fundamentada (não é uma ordem — a decisão é do Silvio)

**O Rust é viável e é a melhor alternativa entre as três, SE a decisão for
trocar de pilha.** É a única opção que compila e testa neste servidor, é
gratuita (sem conta, sem licença, sem splash), e todas as 7 dimensões têm
caminho concreto com fontes e versões (§1–§6). As condições, sem esconder:

1. **Aceitar o recomeço do zero pela terceira vez** (Python → C# → Rust),
   com o custo da §7.3 — e a ordem da transfusão (§0): transfusão
   completa primeiro (com os 18 buracos resolvidos na nova tecnologia),
   verificação até 100%, compilar/testar por último, limpeza local só
   depois dos 100%.
2. **Aceitar o risco do crate `mediapipe` 0.1.0** (jovem, mantenedor único,
   download da lib na primeira execução) — com os fallbacks documentados
   (tract para os `.tflite`; ort + ONNX convertido para o rosto e para o
   warp) e a verificação deles na Fase 3.
3. **Decidir a licença da câmera virtual:** `virtualcam` (AGPL-3.0,
   assumir as obrigações) ou escrever a fila OBS própria (sem AGPL).
4. **Aceitar que o ganho de desempenho é plausível, não medido** — o
   número que vale é o da Fase 3, nos 7 vídeos, com e sem janela.

Se a prioridade for **"o mais próximo dele"**, a resposta continua sendo
o **C#** — mas com o preço de nada poder ser construído ou testado aqui.
Se a prioridade for **"não recomeçar"**, a resposta é ficar no **Python
v1.2** e fechar os 18 buracos. Se a prioridade for **"algo com qualidade
que funcione aqui, sem pagar nada e sem depender do Editor dele"**, a
resposta é o **Rust** — com as 4 condições acima.

---

## 8. O que foi instalado / criado / NÃO feito nesta frente

| Item | Estado |
|---|---|
| Toolchain Rust (rustup, perfil minimal, stable 1.100.1) | **Instalado antes da correção das 16:28**, sob a ordem anterior: `~/.rustup` 600 MB + `~/.cargo` 195 MB. Nada instalado depois. |
| Projeto de teste (fonte) | Só o fonte, **não compilado até o fim**: `~/.cache/rust-avaliacao/teste/` (`Cargo.toml` + `src/main.rs` + `Cargo.lock`) — fora do workspace, fora do projeto, guardado para a Fase 3 |
| Artefatos parciais de compilação | **Apagados** (`target/` removido após a interrupção) |
| `libonnxruntime.so.1.32.0` (34,8 MB) | Extraído do wheel oficial PyPI para a Fase 3: `~/.cache/rust-avaliacao/wheel/` — não usado, não linkado, não executado |
| Arquivos do projeto (`teste-02/`, `teste-03/`, repo) | **Nenhum editado**, exceto este documento |
| GitHub | **Nada enviado** |
| Código do AICONTACT | **Nada copiado** |
| Pagamento / credencial | **Nenhum** |

---

## 9. Fontes

- Crate `mediapipe` 0.1.0 — https://crates.io/crates/mediapipe · https://docs.rs/mediapipe/0.1.0 · https://github.com/nikicat/mediapipe-rs (README e `src/loader.rs` lidos no fonte baixado do crates.io: MediaPipe 0.10.35, SHA-256 do wheel, plataformas)
- Crate `ort` 2.0.0-rc.15 — https://crates.io/crates/ort · https://ort.pyke.io/ · https://github.com/pykeio/ort (README, `dist.tsv` e `Cargo.toml` lidos no fonte; contorno `load-dynamic` + wheel PyPI documentado em https://importstatic.com/ai/onnxruntime-github-404-rust-go)
- Crate `tract` 0.23.11 — https://crates.io/crates/tract · https://github.com/sonos/tract (tabela de formatos e exemplo `tflite-mobilenet-v3` na documentação)
- `mediapipe-face-onnx` (conversão TFLite→ONNX) — https://huggingface.co/NardoCreations/mediapipe-face-onnx
- WasmEdge mediapipe-rs — https://github.com/WasmEdge/mediapipe-rs
- `tauri-plugin-mediapipe` 0.1.0-alpha.2 — https://docs.rs/crate/tauri-plugin-mediapipe/0.1.0-alpha.2
- Crate `nokhwa` 0.10.11 — https://crates.io/crates/nokhwa · https://github.com/l1npengtul/nokhwa (versões e backends; ressalvas: issue #225 e análise em https://git.lyte.dev/lytedev/deck-pose/raw/commit/25e2eb5dac47cf40c1cc635a730ce308f7899f57/doc/cross-platform.md)
- Crate `virtualcam` 1.0.0 — https://lib.rs/crates/virtualcam · https://docs.rs/virtualcam/1.0.0 (backends, licença AGPL-3.0; uso no `quest-scrcpy-obs`: https://github.com/eonaho/quest-scrcpy-obs/blob/HEAD/THIRD-PARTY-NOTICES.md)
- `windows-rs` 0.58.0 (DirectShow) — https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Media/DirectShow/index.html · DirectShow como legado: https://learn.microsoft.com/en-us/windows/win32/directshow/directshow-reference
- pyvirtualcam, backend Windows OBS (fila de memória compartilhada, CLSID do filtro) — https://deepwiki.com/letmaik/pyvirtualcam/3.2-windows-(obs-and-unity-capture) · https://deepwiki.com/letmaik/pyvirtualcam/4.4-platform-specific-internals
- GUIs Rust (comparação, nov/2026) — https://ruststudio.org/rust-gui-framework-comparison · https://goldstrikearch.github.io/rust-gui-desktop-ecosystem-state/ (egui 0.38.0, iced 0.14.0, slint 1.19.1, tauri 2 estável / 3.0.0-alpha.6 — versões conferidas no crates.io via `cargo info` em 2026-12-05)
- `ffmpeg-next` 8.1.0 / `ez-ffmpeg` (exigência de FFmpeg 7.1–8.x; Ubuntu 24.04 com FFmpeg 6.x) — https://github.com/yeautyye/ez-ffmpeg/blob/HEAD/docs/INSTALL.md
- Face Landmarker (Google AI Edge, 478 landmarks) — https://developers.google.com/edge/mediapipe/solutions/vision/face_landmarker
- Medições do servidor — agente principal ~16:19 (RAM/disco/CPU) + medições desta frente (§6.1); `ffmpeg 8.1.2` medido no servidor
- Contexto do projeto — `teste-02/indicadores/PILHA_TECNOLOGIA.md` · `teste-02/indicadores/AUDITORIA_PARIDADE_V2.md` · `teste-02/indicadores/BURACOS_V12.md` · `teste-03/PLANO_DESENVOLVIMENTO.md` · `teste-03/PESQUISA_MEDIAPIPE_UNITY.md` · `teste-02/programa/contato_visual.py` (warp.onnx, linhas 879–893)

---

*Avaliação concluída 2026-12-05. Só pesquisa e documentação, por ordem da
correção das 16:28. Nenhum programa foi reescrito, nada foi compilado até o
fim, nada foi ao GitHub. A decisão — Python, C# ou Rust — é do Silvio.*
