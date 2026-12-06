# PESQUISA — MediaPipe Unity Plugin (homuler/MediaPipeUnityPlugin)

**Frente:** E1-PESQUISA — reconstrução C#/Unity (teste-03)
**Data da pesquisa:** 2026-12-05
**Objetivo:** mapear como o plugin funciona para a frente de código (E1) implementar o núcleo sem adivinhar. Só pesquisa e documentação — nada instalado, nenhum código escrito aqui.
**Regra de fundo:** a DLL `mediapipe_c.dll` do AICONTACT é proprietária e NÃO pode ser reutilizada. O plugin tem que vir do repositório público abaixo. Nosso código será escrito por nós; os exemplos oficiais servem só como referência de uso da API.

---

## 1. O plugin — identidade e versão recomendada

| Item | Valor |
|---|---|
| Repositório | https://github.com/homuler/MediaPipeUnityPlugin |
| Licença do plugin | MIT (arquivo `LICENSE` do repo) |
| Licença do MediaPipe (dentro) | Apache License 2.0 |
| MediaPipe embutido | **v0.10.22** (README do `master`, consultado em 2026-12-05) |
| Unity exigido | **>= 2022.3** (`package.json`: `"unity": "2022.3"`) — compatível com o **Unity 2022.3.62f1** do AICONTACT |
| Nome do pacote UPM | `com.github.homuler.mediapipe` |
| **Versão recomendada** | **v0.16.3** (2025-11-08) — última entrada do `CHANGELOG.md` e `"version": "0.16.3"` em `Packages/com.github.homuler.mediapipe/package.json` no `master` |
| Versão anterior relevante | v0.16.0 (2025-02-18): MediaPipe 0.10.20, OpenCV 4.10.0, fim do suporte a Unity 2021; v0.16.2 (2025-10-12): MediaPipe 0.10.22 |

**Por que v0.16.3 e não uma mais antiga:** é a mais recente, traz o MediaPipe 0.10.22 (o mesmo da base do AICONTACT, na medida do que o mapa registrou), exige Unity >= 2022.3 (nossa versão-alvo exata) e corrige um crash do HolisticLandmarker quando o rosto é perdido (#1418). Atenção: a página de Releases do GitHub, na consulta de 2026-12-05, exibia como destaque a v0.16.0 — confirmar na E0, no momento do download, que o artefato baixado é mesmo o da **v0.16.3** (conferir o `package.json` dentro do pacote).

---

## 2. Instalação no projeto (o que a E0 vai executar)

Fonte principal: README do repo + `docs/Build.md`.

### 2.1 Via pacote pré-compilado (recomendado — é o caminho da E0)

1. Baixar da página de Releases (https://github.com/homuler/MediaPipeUnityPlugin/releases) um destes artefatos da v0.16.3:
   | Arquivo | Conteúdo |
   |---|---|
   | `MediaPipeUnityPlugin-all.zip` | Todo o código-fonte + bibliotecas nativas (com símbolos — para desenvolvimento) |
   | `MediaPipeUnityPlugin-all-stripped.zip` | Igual, com símbolos removidos (para produção — biblioteca menor) |
   | `com.github.homuler.mediapipe-*.tgz` | Pacote tarball para o Unity Package Manager |
   | `MediaPipeUnityPlugin.*.unitypackage` | Pacote no formato clássico `.unitypackage` |
2. Importar no projeto Unity 2022.3.62f1:
   - `.unitypackage`: `Assets > Import Package > Custom Package…`
   - `.tgz`: Package Manager > `+` > `Add package from tarball…`
   - `.zip` (`-all`): descompactar o conteúdo do projeto de exemplo por cima do projeto (é o formato que já traz a pasta `StreamingAssets` com os recursos prontos — preferível se formos rodar as cenas de exemplo).
3. O repositório **não inclui** as bibliotecas nativas nem os modelos — só o pacote pré-compilado os traz. Clonar o repo puro sem compilar não funciona.

### 2.2 Via compilação própria (só se o pré-compilado não servir)

Só é necessário se: quiser reduzir o tamanho da biblioteca, usar calculadores fora do pacote, usar versão diferente/customizada do MediaPipe, ou testar recurso ainda não lançado. **Não é o nosso caso inicial.**

Se um dia for preciso (`docs/Build.md`):
- Recomendado: fork do repo + workflow GitHub Actions `build-package` (não exige máquina local potente).
- Local no Windows: Docker Desktop com **contêineres Windows** (exige backend Hyper-V — **Windows 10/11 Home não é suportado**), imagem `docker/windows/x86_64/Dockerfile`, comando dentro do contêiner: `python build.py build --desktop cpu --opencv cmake -v`.
- No host Windows (sem Docker): MSYS2 + Python >= 3.9.0 e < 3.13.0 + Visual C++ Build Tools 2022 + WinSDK + Bazelisk (renomeado para `bazel.exe`) + NuGet + NumPy; **não** definir `core.autocrlf` no `.gitconfig` (o checkout tem que preservar os fins de linha); usar `cmd.exe` (MSYS2 dá problema em alguns comandos).
- Comando de build para CPU (o nosso caso): `python build.py build --desktop cpu --opencv cmake -vv`. Para limitar às soluções que usamos: `--solutions face_mesh` (exemplo da doc; ver §6 sobre o que isso ainda inclui na v0.16).
- A biblioteca nativa resultante no Windows é `libmediapipe_c.dll`, instalada em `Packages/com.github.homuler.mediapipe/Runtime/Plugins`. É **esta** DLL — compilada do código público — que o nosso programa vai usar; jamais a `mediapipe_c.dll` do AICONTACT.

---

## 3. As duas APIs do plugin — qual usar

O plugin tem duas camadas. **A decisão entre elas é o ponto mais importante desta pesquisa.**

### 3.1 Task API (recomendada — o caminho suportado hoje)

API de alto nível (`Mediapipe.Tasks.Vision.*`), espelha a API oficial do MediaPipe Tasks. É o que tem tutorial oficial, cenas de exemplo e manutenção ativa.

| Tarefa | Classe | Modelo (.task único) | Saída |
|---|---|---|---|
| Face detection | `FaceDetector` | `face_detector.task` (blazeface curto alcance) | caixas + confiança |
| Face landmark detection | `FaceLandmarker` | `face_landmarker.task` (`face_landmarker_v2_with_blendshapes.bytes` no pacote) | **478 landmarks** por rosto (468 da malha + 10 da íris), blendshapes opcionais, matriz de transformação facial opcional |

O `FaceLandmarker` já entrega **detecção + malha 468 + íris em uma única chamada** — ou seja, cobre sozinho o que no AICONTACT são três modelos separados. É o caminho mais simples e o que a E1 deve tentar primeiro.

### 3.2 Legacy / CalculatorGraph (a via que o AICONTACT usa — hoje sem suporte)

A API de baixo nível (`Mediapipe.CalculatorGraph`, grafos `.pbtxt`, `Packet`, `OutputStream`) ainda existe no plugin e permite rodar os grafos legados `face_detection` → `face_landmark` → `iris_landmark` com os **3 arquivos `.tflite` separados**. Mas:

- As **soluções legadas foram removidas do plugin na v0.15.0** (CHANGELOG: "remove legacy solutions (#1233)"); as cenas de exemplo legadas restantes em `Assets/MediaPipeUnity/Samples/Scenes/Legacy/` são só `Holistic` e `MediaPipe Video` — **não há mais cena de exemplo de FaceMesh nem de IrisTracking**.
- O suporte a essas soluções terminou no próprio MediaPipe ("Legacy Solutions… support for these solutions has ended" — README).
- Ou seja: replicar o encadeamento exato de 3 modelos do AICONTACT exigiria montar o grafo `.pbtxt` à mão, sem exemplo oficial atual. É viável (a API de grafo existe), mas é o caminho sem rede de apoio.

**Recomendação para a E1:** implementar o núcleo com a **Task API (`FaceLandmarker`)** primeiro. Só avaliar o grafo legado de 3 modelos se algum parâmetro do AICONTACT provar ser inalcançável pela Task API (ex.: se precisarmos dos 5 landmarks da íris por olho com a precisão do modelo `iris_landmark` separado, ou do comportamento exato de `refine_landmarks`). Registrar a decisão e os números na E1 — não trocar de via por palpite.

---

## 4. Mapa da API (Task API — FaceLandmarker e FaceDetector)

Namespaces e classes confirmados no código-fonte do `master` e no tutorial `docs/Tutorial-Task-API.md`.

### 4.1 Criação da tarefa

```csharp
using Mediapipe.Tasks.Vision.FaceLandmarker;   // FaceLandmarker, FaceLandmarkerOptions, FaceLandmarkerResult
using Mediapipe.Tasks.Vision.FaceDetector;     // FaceDetector, FaceDetectorOptions (se precisar detecção separada)
```

- `FaceLandmarker.CreateFromOptions(FaceLandmarkerOptions options)` → `FaceLandmarker` (descartável com `using`; há sobrecarga com `GpuResources` como 2º argumento — **não usar no Windows**, ver §5).
- `FaceDetector.CreateFromOptions(FaceDetectorOptions options)` → `FaceDetector` (mesmo padrão).

### 4.2 Opções — `FaceLandmarkerOptions` (construtor, valores-padrão do código-fonte)

| Parâmetro | Tipo | Padrão | Uso no nosso caso |
|---|---|---|---|
| `baseOptions` | `Tasks.Core.BaseOptions` | obrigatório | ver §4.3 |
| `runningMode` | `Tasks.Vision.Core.RunningMode` | `IMAGE` | **`VIDEO`** (quadros contínuos da webcam) |
| `numFaces` | `int` | `1` | **`1` — um rosto por vez (regra do projeto)** |
| `minFaceDetectionConfidence` | `float` | `0.5f` | limiar de detecção do rosto |
| `minFacePresenceConfidence` | `float` | `0.5f` | limiar de presença na malha |
| `minTrackingConfidence` | `float` | `0.5f` | limiar de tracking entre quadros |
| `outputFaceBlendshapes` | `bool` | `false` | `false` (não precisamos de blendshapes; ligar só se a E4 quiser) |
| `outputFaceTransformationMatrixes` | `bool` | `false` | `false` (idem) |
| `resultCallback` | `ResultCallback` | `null` | só para `LIVE_STREAM` |

**Não existe** `refineLandmarks` nas opções do plugin: o modelo `face_landmarker` da Task API já devolve os 478 landmarks (468 + 10 da íris) por padrão. Confirmar na E1 se os índices 468–477 correspondem à íris (centro + contorno) como na documentação do Google.

### 4.3 Opções base — `Tasks.Core.BaseOptions`

- `new Tasks.Core.BaseOptions(Tasks.Core.BaseOptions.Delegate.CPU, modelAssetBuffer: modelAsset.bytes)` — **Delegate.CPU é o nosso modo, sempre.**
- Alternativas do enum: `Delegate.GPU`, `Delegate.EDGETPU_NNAPI` — **não usar** (ver §5).
- O modelo pode ser passado como bytes (`modelAssetBuffer`, via `TextAsset` no Inspector) ou como caminho (`modelAssetPath`). Se o modelo estiver em `StreamingAssets` e não existir como arquivo local, preparar antes com:
  - `var resourceManager = new StreamingAssetsResourceManager();`
  - `yield return resourceManager.PrepareAssetAsync(modelPath, overwrite: true);`

### 4.4 Execução por modo

| Modo | Método | Retorno |
|---|---|---|
| `IMAGE` | `faceLandmarker.Detect(Image image)` / `Detect(image, imageProcessingOptions)` | `FaceLandmarkerResult` (síncrono) |
| `VIDEO` | `faceLandmarker.DetectForVideo(Image image, long timestampMillisec)` | `FaceLandmarkerResult` (síncrono) |
| `LIVE_STREAM` | `faceLandmarker.DetectAsync(Image image, long timestampMillisec)` | resultado via `resultCallback` (assíncrono) |

- O timestamp em `VIDEO`/`LIVE_STREAM` é monotônico em milissegundos — o tutorial usa `System.Diagnostics.Stopwatch.ElapsedMilliseconds`.
- **Evitar alocação por quadro:** cada `Detect*` aloca as listas do resultado. Para o loop a 30 fps usar as variantes com reuso:
  - `faceLandmarker.TryDetectForVideo(image, timestampMillisec, imageProcessingOptions, ref result)` (e `TryDetect` para IMAGE). Preparar o resultado com `FaceLandmarkerResult.Alloc(capacidade, ...)`.
  - `DetectAsync` já evita alocações internamente, mas o callback roda **fora da thread principal** — não chamar API da Unity dentro dele (copiar os dados e processar no `Update`).
- `FaceDetector` segue o mesmo padrão (`Detect` / `DetectForVideo` / `DetectAsync`, opções `minDetectionConfidence` padrão 0.5, `minSuppressionThreshold` padrão 0.3, `numFaces` padrão 3 → fixar em 1 se usado).

### 4.5 Resultado — `FaceLandmarkerResult` (struct, campos `readonly`)

| Campo | Tipo | Conteúdo |
|---|---|---|
| `faceLandmarks` | `List<NormalizedLandmarks>` | um item por rosto; `faceLandmarks[0].landmarks` é a lista de landmarks |
| `faceBlendshapes` | `List<Classifications>` | `null` se `outputFaceBlendshapes = false` |
| `facialTransformationMatrixes` | `List<Matrix4x4>` | `null` se `outputFaceTransformationMatrixes = false` |

- Cada landmark é `NormalizedLandmark` (`x`, `y`, `z` normalizados 0–1, origem no **canto superior-esquerdo** — sistema de coordenadas do MediaPipe, invertido em Y em relação ao da Unity).
- Conversão para a tela: helper `Mediapipe.Unity.CoordinateSystem` — `screenRect.GetPoint(in landmark)` (extensão de `Rect`); ignorar `z` para overlay 2D.
- `FaceLandmarkerResult.Alloc(int capacity, bool outputFaceBlendshapes, bool outputFaceTransformationMatrixes)` e `CloneTo(ref FaceLandmarkerResult destination)` existem para reuso sem alocação.
- **Índices que nos interessam (a confirmar na E1 contra o modelo):** malha 468 landmarks (0–467); íris 468–477 (5 por olho: centro + 4 do contorno). Os índices de contorno dos olhos/pálpebras usados pelo AICONTACT (ex.: 33, 133, 159, 145, 362, 263, 386, 374) são os mesmos da malha 468 — o mapa do AICONTACT continua válido aqui.

### 4.6 Alimentação da webcam — `WebCamTexture` → `Image`

Duas formas documentadas (tutorial):

1. **Via `Texture2D` (simples, lenta — evitar no loop):**
   `tmpTexture.SetPixels32(webCamTexture.GetPixels32()); tmpTexture.Apply(); using var image = new Image(tmpTexture);`
   O tutorial avisa: `SetPixels32` é muito lento.
2. **Via `Experimental.TextureFrame` (recomendada):**
   ```csharp
   using var textureFrame = new Experimental.TextureFrame(webCamTexture.width, webCamTexture.height, TextureFormat.RGBA32);
   textureFrame.ReadTextureOnCPU(webCamTexture, flipHorizontally: false, flipVertically: true);
   using var image = textureFrame.BuildCPUImage();
   ```
   - O `flipVertically: true` corrige a diferença de origem (Unity: canto inferior-esquerdo; MediaPipe: superior-esquerdo). Sem ele a imagem chega invertida e os landmarks saem espelhados em Y.
   - Classe marcada como **experimental** — pode mudar em versões futuras; fixar a versão do plugin (v0.16.3) evita surpresa.
   - A partir da v0.16.0 também é possível criar `Image`/`ImageFrame` a partir de `Texture2D` (`new Image(texture2D)`).
- Abertura da câmera (padrão Unity): `WebCamTexture.devices[0]`, `new WebCamTexture(nome, largura, altura, fps)`, `Play()`, esperar `webCamTexture.width > 16` antes de usar (no macOS o conteúdo pode não estar legível de imediato; no Windows, manter a espera por segurança). Padrão do tutorial: 1280×720 @ 30 fps — ajustar ao que a webcam suportar.
- Rotação/espelhamento: se a câmera for frontal ou a imagem vier rotacionada, usar `Experimental.ImageTransformationOptions.Build(shouldFlipHorizontally: webCamDevice.isFrontFacing, isVerticallyFlipped: webCamTexture.videoVerticallyMirrored, rotation: (RotationAngle)webCamTexture.videoRotationAngle)` e passar `Tasks.Vision.Core.ImageProcessingOptions(rotationDegrees: ...)` ao `Detect*`. No nosso caso (webcam USB de mesa, Tony) a rotação deve ser 0 — confirmar na E7.

---

## 5. Seleção do grafo CPU e um rosto por vez

- **CPU é a única opção no Windows:** o README afirma `GPU mode is not supported on macOS and Windows`, e "for the libraries distributed on the release page, only the CPU is available for use on Windows and macOS". O grafo de GPU **nunca** é usado no Windows — nem no AICONTACT, nem aqui.
- Seleção: `BaseOptions.Delegate.CPU` (§4.3). Não há grafo a escolher manualmente na Task API: o grafo interno do `FaceLandmarker` já é o de CPU quando o delegate é CPU.
- `GpuResources` / `GpuManager.Initialize()` só servem para compartilhar contexto OpenGL no Android — **não usar no Windows** (o tutorial adverte que falha com OpenGL Core).
- **Um rosto:** `numFaces: 1` em `FaceLandmarkerOptions` (já é o padrão) — e, se o `FaceDetector` for usado separadamente, `numFaces: 1` nele também (o padrão dele é 3).
- Na API legada de grafos (se um dia for usada), o equivalente seria o grafo `*_desktop_live.pbtxt` com o lado CPU (`--desktop cpu` no build) — sem uso previsto.

---

## 6. Como os modelos entram (StreamingAssets)

### 6.1 Via Task API (nosso caminho principal)

- O pacote pré-compilado já traz os modelos em `PackageResources/MediaPipe` — o tutorial cita `face_landmarker_v2_with_blendshapes.bytes` pronto para arrastar como `TextAsset` no Inspector.
- Para o **build do jogador** (não o Editor): o `Asset Loader Type` do `AppSettings.asset` (`Assets/MediaPipeUnity/Samples/Scenes/AppSettings.asset`) tem que estar em **`StreamingAssets`** (o padrão `Local` só funciona no Editor). Com `MediaPipeUnityPlugin-all.zip`, a pasta `StreamingAssets` já vem com os recursos.
- Caminho com `StreamingAssetsResourceManager.PrepareAssetAsync` (§4.3) quando o modelo é referenciado por caminho.

### 6.2 Os 3 arquivos separados do AICONTACT — onde ficam nesta história

Os 3 `.tflite` do AICONTACT (`face_detection_short_range` 222.634 B, `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B) são os modelos dos **grafos legados** e **não** são os modelos da Task API. O modelo da Task API é um **bundle único** (`face_landmarker.task`, que internamente contém os mesmos três modelos + metadados). Consequências:

| Ponto | Situação |
|---|---|
| Baixar os 3 `.tflite` separados | Só faz sentido se a E1 optar pela via legada (§3.2). Fonte pública: repositório do MediaPipe / Google AI Edge (modelos `face_detection_short_range.tflite`, `face_landmark.tflite`, `iris_landmark.tflite` do MediaPipe Solutions). **Não extrair os do pacote do AICONTACT.** |
| Usar o bundle único | É o padrão do plugin e do tutorial; os 3 modelos entram juntos, sem configuração manual de grafo. |
| Equivalência de resultado | O bundle `face_landmarker` usa os mesmos modelos-base; a diferença está no empacotamento e nos limiares-padrão, não na rede. A E1 deve medir se os 478 landmarks do bundle reproduzem os índices/parâmetros mapeados do AICONTACT (A1–A75). |

---

## 7. Limitações conhecidas

1. **GPU indisponível no Windows/macOS** — só CPU nos binários distribuídos. Para nós é uma confirmação, não um problema: o projeto é CPU por definição.
2. **Crash do Editor/aplicação:** o plugin usa bibliotecas nativas; um bug nelas pode derrubar o UnityEditor ou o programa com `SIGABRT` em vez de lançar exceção. O tutorial avisa explicitamente que, no Windows, parte do código pode fazer o Editor travar. Em Linux/macOS o plugin intercepta o `SIGABRT`; no Windows, não há essa proteção documentada. **Implicação para a E1:** tratar todo erro de inicialização antes de rodar o grafo, e nunca deixar o grafo rodando sem `Dispose`/`using`.
3. **Sem referência de API oficial:** a doc do repo diz "API Reference — 🚧 Under construction". A fonte de verdade são os **comentários XML no código-fonte** (`Packages/com.github.homuler.mediapipe/Runtime/Scripts/...`) + o tutorial + os exemplos. A E1 deve ler os `.cs` do pacote instalado, não adivinhar assinaturas.
4. **Custo de portar C++ → C#:** o objetivo declarado do plugin é portar a API C++ "uma por uma" para C#; o próprio README admite perda de performance quando muitas APIs são chamadas em loop. Somado às alocações por `Detect*` (§4.4), o orçamento de <33 ms/quadro precisa ser medido na E1 — não assumido.
5. **Build a partir do código-fonte é pesado:** Bazel + Docker + MSVC 2022; no Windows exige contêiner Windows (Hyper-V, sem suporte a Home). Por isso a E0 usa o pacote pré-compilado.
6. **`TextureFrame` é experimental** e pode mudar — fixar a versão do plugin.
7. **Callback de `LIVE_STREAM` fora da thread principal** — não tocar em objetos Unity no callback.
8. **Troca de foco da janela:** corrigido na v0.16.0 (#1301) — o grafo continua rodando se outra janela ganhar foco; verificar na E1 mesmo assim (nosso programa roda junto com OBS/navegador).
9. **Jitter de landmarks:** corrigido na v0.16.0 (#1311, ajuste do momento da cópia do quadro) — se houver tremor nos olhos na E1, verificar se é o mesmo sintoma.
10. **Nada de `DllNotFoundException` se…:** as causas documentadas são biblioteca nativa ausente/incompatível (ex.: `.so` do Linux num Windows) ou OpenCV mal linkado. No Windows, a DLL tem que estar em `Packages/com.github.homuler.mediapipe/Runtime/Plugins` — a E0 confere isso na instalação.

---

## 8. Exemplos oficiais (referência de uso da API — não copiar o código)

No pacote, em `Assets/MediaPipeUnity/Samples/Scenes/`:

| Cena / pasta | O que mostra |
|---|---|
| `Face Detection/` | `FaceDetector` (Task API) — detecção com caixas |
| `Face Landmark Detection/` | `FaceLandmarker` (Task API) — malha 468 + íris, o exemplo mais próximo do nosso núcleo |
| `Tutorial/Tasks/FaceLandmarkerRunner.cs` | O tutorial passo a passo (§4): webcam → `TextureFrame` → `DetectForVideo` → `faceLandmarks[0].landmarks[10]` → overlay na tela |
| `Legacy/Holistic/`, `Legacy/MediaPipe Video/` | Grafos legados restantes — **sem** FaceMesh/Iris (removidos na v0.15.0) |
| `AppSettings.asset` | `assetLoaderType` (Local vs StreamingAssets) e `preferableInferenceMode` (CPU) |

**Regra:** ler esses exemplos para entender a chamada da API; o código do nosso programa é escrito por nós, do zero, com os nossos parâmetros (A1–A75) e a nossa arquitetura (E1–E9 do `PLANO_DESENVOLVIMENTO.md`).

---

## 9. Esboço do fluxo — pseudocódigo (nosso, não copiado)

Fluxo do núcleo (E1), em pseudocódigo de referência. Nomes de classes/métodos são os reais do plugin (§4); a lógica é nossa.

```
INICIALIZAÇÃO (uma vez, na cena):
  1. Abrir a webcam:
       dispositivo = WebCamTexture.devices[0]            // a webcam USB
       webcam = new WebCamTexture(dispositivo.name, 1280, 720, 30)
       webcam.Play()
       esperar até webcam.width > 16                     // quadro legível
  2. Preparar o modelo (bundle único, via StreamingAssets no build):
       resourceManager.PrepareAssetAsync("face_landmarker_v2_with_blendshapes.bytes")
       OU TextAsset modelAsset arrastado no Inspector (Editor)
  3. Criar a tarefa — CPU, VIDEO, 1 rosto:
       options = new FaceLandmarkerOptions(
           baseOptions: new BaseOptions(Delegate.CPU, modelAssetBuffer: modelAsset.bytes),
           runningMode: RunningMode.VIDEO,
           numFaces: 1,
           minFaceDetectionConfidence: 0.5f,   // calibrar na E1/E7
           minFacePresenceConfidence: 0.5f,
           minTrackingConfidence: 0.5f)
       faceLandmarker = FaceLandmarker.CreateFromOptions(options)
  4. Alocar o quadro reutilizável:
       textureFrame = new TextureFrame(webcam.width, webcam.height, RGBA32)
       result = FaceLandmarkerResult.Alloc(capacidade: 1)
       stopwatch.Start()                                  // timestamps monotônicos

LOOP (a cada quadro, no Update/corrotina):
  5. Copiar o quadro da webcam com a correção de orientação:
       textureFrame.ReadTextureOnCPU(webcam, flipHorizontally: false, flipVertically: true)
       image = textureFrame.BuildCPUImage()
  6. Inferir (síncrono, sem alocar):
       ok = faceLandmarker.TryDetectForVideo(image, stopwatch.ElapsedMilliseconds, ref result)
  7. Se ok e result.faceLandmarks.Count > 0:
       landmarks = result.faceLandmarks[0].landmarks     // 478 NormalizedLandmark
       irisEsquerda = landmarks[468..472]                 // confirmar índices na E1
       irisDireita  = landmarks[473..477]
       // → daqui em diante é NOSSA lógica (E2): centro da íris, direção do olhar,
       //   contato visual, overlay em camadas — igual aos parâmetros A1–A75
     senão:
       sem rosto neste quadro → manter último estado / contador de perda
  8. Descartar `image` (using) e aguardar o fim do quadro (WaitForEndOfFrame)

ENCERRAMENTO:
  9. faceLandmarker.Dispose() (using), textureFrame.Dispose(), webcam.Stop()
```

Variante a avaliar na E1 se o `DetectForVideo` síncrono estourar o orçamento: `RunningMode.LIVE_STREAM` + `DetectAsync` + callback que só copia o resultado para a thread principal (nunca desenha no callback).

---

## 10. O que precisa ser provado com teste na E1

1. **Os 478 landmarks do bundle batem com o mapa do AICONTACT?** Confirmar os índices da íris (468–477) e dos contornos dos olhos (33/133/159/145/362/263/386/374) no resultado real, e se a precisão da íris equivale à do modelo `iris_landmark` separado.
2. **Tempo por quadro em CPU:** medir `TryDetectForVideo` + cópia do quadro no PC de referência — o orçamento é <33 ms/quadro. Medir em 1280×720 e, se estourar, em resoluções menores (o AICONTACT aceita Low/Medium/High).
3. **Estabilidade:** rodar o loop por minutos sem crash do Editor/player no Windows (limitação §7 item 2) e sem vazamento (Dispose correto de `Image`/`TextureFrame`/tarefa).
4. **Um rosto, sem oscilação:** com `numFaces = 1`, o resultado não alterna entre rostos quando há mais de uma pessoa no quadro; e o tracking (`minTrackingConfidence`) não perde o rosto em piscadas.
5. **Orientação:** confirmar que `flipVertically: true` (e nenhum flip horizontal) reproduz a imagem sem espelhamento — os landmarks esquerdo/direito têm que corresponder aos olhos reais esquerdo/direito.
6. **Modo VIDEO vs LIVE_STREAM:** decidir com números qual deles mantém <33 ms sem travar a thread principal.
7. **Decisão Task API vs grafo legado:** se algum item 1–6 falhar de forma estrutural na Task API, avaliar o grafo legado de 3 modelos (§3.2) — com custo/benefício documentado, não por preferência.
8. **Alocação zero no loop:** confirmar que `TryDetectForVideo` + `Alloc`/`CloneTo` não alocam por quadro (GC em loop derruba o fps).

---

## 11. Fontes

- Repositório: https://github.com/homuler/MediaPipeUnityPlugin (README, consultado 2026-12-05; commit `eeeb7c9` no `master`)
- Releases: https://github.com/homuler/MediaPipeUnityPlugin/releases
- Tutorial Task API: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/docs/Tutorial-Task-API.md
- Guia de build: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/docs/Build.md
- CHANGELOG: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/CHANGELOG.md (v0.16.3 — 2025-11-08; v0.16.2 — 2025-10-12; v0.16.0 — 2025-02-18; v0.15.0 — 2024-08-17, remoção das soluções legadas)
- `package.json` do pacote: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/Packages/com.github.homuler.mediapipe/package.json (`com.github.homuler.mediapipe`, v0.16.3, Unity 2022.3)
- `FaceLandmarkerOptions.cs`: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/Packages/com.github.homuler.mediapipe/Runtime/Scripts/Tasks/Vision/FaceLandmarker/FaceLandmarkerOptions.cs
- `FaceLandmarkerResult.cs`: https://github.com/homuler/MediaPipeUnityPlugin/blob/master/Packages/com.github.homuler.mediapipe/Runtime/Scripts/Tasks/Vision/FaceLandmarker/FaceLandmarkerResult.cs
- Cenas de exemplo: https://github.com/homuler/MediaPipeUnityPlugin/tree/master/Assets/MediaPipeUnity/Samples/Scenes
- Face Landmarker (Google AI Edge, referência dos 478 landmarks e das opções): https://developers.google.com/edge/mediapipe/solutions/vision/face_landmarker

---

*Documento de pesquisa — frente E1-PESQUISA, teste-03. Nenhum arquivo do projeto foi instalado ou alterado; nenhum código, DLL ou asset do AICONTACT foi copiado.*
