# INSPEÇÃO AICONTACT — RODADA A2 (FaceStream, Windows)

Data: 2026-12-05. Continuação da A1. Mesma metodologia das rodadas
do Broadcast: inspecionar sem instalar/rodar, análise estrutural,
Windows somente, cada achado com evidência, não achado =
DESCONHECIDO com o que resolveria.

Alvos: A31–A36 (os 6 desconhecidos da A1) + detalhamento da
dilatação da pupila, do autoBrightness, da temporização do contato
(`EyeContactTiming`, `EyeContactStates`, `FullEyeContact`) e do
pipeline de render dos olhos em camadas — tudo para alimentar a
construção do teste-02.

## §0. Resumo

- **A31–A34 e A36: RESOLVIDOS (5 de 6). A35: PARCIAL.**
- **A31 (nome amigável): veredicto NEGATIVO** — a string
  "FaceStream Virtual Camera" NÃO EXISTE em nenhum arquivo do
  pacote (varredura byte a byte, ASCII + UTF-16LE, na árvore
  extraída inteira). O nome real da câmera é **"UnityCam"** — no
  filtro DirectShow, no `WebCamTexture.devices` e no log. O nome
  "FaceStream Virtual Camera" existe só no site/FAQ (marketing).
  Bônus: o `Register.bat` que o próprio app tenta rodar NÃO EXISTE
  no pacote — o caminho de registro da câmera está morto neste zip.
- **A32 (modelos): RESOLVIDO** — `face_landmark` 1.212.479 B,
  `iris_landmark` 2.539.984 B, `face_detection_short_range`
  222.634 B (total 3.975.097 B), TFLite, no bundle UnityFS
  `StreamingAssets/mediapipe`.
- **A33 (servidor de contas): RESOLVIDO** — o backend NÃO é
  `FaceStreamconnect.com` (correção da A1: esse domínio só aparece
  no texto da EULA). O backend real é
  `https://snapcamera-be.invo.zone/api/user/` (hardcoded no
  construtor do `DatabaseManager`), com 4 endpoints. A verificação
  da expiração é **local** (relógio do PC), não no servidor. O
  Firebase é resto (sem DLLs no `Managed/`). A verificação PayPal
  usa `api.paypal.com` com Basic auth e segredo embutido no app.
- **A34 (GPU + ângulo): RESOLVIDO** — o grafo de GPU **nunca** é
  usado no Windows: o `Bootstrap` da cena está configurado para CPU
  (`_preferableInferenceMode = 1`), então o `GpuManager` nem é
  inicializado. O limite de ângulo da cabeça **existe e é ±20° de
  rolagem** (volta a valer dentro de ±18°, histerese de 2°), mais um
  limite de distância do centro (`distanceBuffer = 15`, landmark
  195) e um limite de olho aberto (fecha acima de 90°, reabre
  abaixo de 85°).
- **A35 (third-party-notices): PARCIAL** — o arquivo está ausente
  e não é referenciado em lugar nenhum do pacote; o motivo exato
  não dá para determinar só com o pacote Windows.
- **A36 (trial 13 dias): RESOLVIDO** — contado **localmente**:
  data de início gravada no PlayerPrefs (`TRIAL_STARTING_DATE`) no
  primeiro uso; restantes = 13 − dias decorridos (relógio local).
  Nenhum servidor participa da contagem.
- **Detalhamento (A37–A56, 20 itens novos):** dilatação da pupila (escala 0,5–1,2,
  passo 0,01 a cada 0,1 s, limites aleatórios); autoBrightness NÃO
  ajusta brilho — é só um aviso de pouca luz (média (r+g+b)/3 <
  0,5, só nos primeiros 5 s); temporização do contato: contato
  5–10 s / pausa 3–5 s, aleatórios; estados Semi/No/Full; pipeline
  de render em camadas com posicionamento por landmarks e
  compensação de rolagem; valores de cena (`dilationSpeed` 0,01,
  `fadeSpeed` 0,2, `threshold` 0,075 e `straightFaceBuffer` 2,25 —
  estes dois últimos são campos mortos, nunca lidos no código).
- **8 desconhecidos do Broadcast: INALTERADOS** (3 resolvidos,
  5 parciais, 0 desconhecidos).

## §1. Os 6 desconhecidos (A31–A36)

### A31 — Onde vive "FaceStream Virtual Camera" (RESOLVIDO, negativo)

**Não vive em lugar nenhum do pacote.**

- Varredura byte a byte (Python, `open(...,'rb')`) sobre TODA a
  árvore extraída (`extraido/`, 197 arquivos): a string não aparece
  em **nenhum** arquivo, nem em ASCII nem em UTF-16LE.
- No IL inteiro (`Assembly-CSharp.il`, 90.506 linhas) a palavra
  "FaceStream" não aparece em nenhum `ldstr` — o código do app
  nunca menciona o nome.
- O nome real, em todos os lugares do pacote, é **"UnityCam"**:
  - `UnityCamService.dll` (60.416 B, PE32+ nativo, nome interno
    `UnityCaptureService.dll`): strings UTF-16 `UnityCam`,
    `UnityCam_Read`, `UnityCam_Write`, `UnityCam_Data`; PDB
    `D:\Development\GitRepos\UnityCam\UnityWebcam\x64\Release\UnityCamService.pdb`;
    exporta `DllRegisterServer` e registra o filtro na categoria
    `CLSID\{860BB310-5D01-11d0-BD3B-00A0C911CE86}\Instance\`
    (categoria de dispositivo de entrada de vídeo do DirectShow).
  - `RegisterVirtualCamera.Start()` (`Assembly-CSharp.il`,
    linhas 41041–41228): enumera `WebCamTexture.devices` e filtra
    com o predicado `device.name == "UnityCam"` (igualdade exata);
    se acha, loga `"{name} virtual camera already exists"`.
  - O nome "FaceStream Virtual Camera" aparece só no site/FAQ
    (fonte da A1, §0/§4): marketing, não o nome do dispositivo.
- **Bônus (A49): o registro não roda neste zip.** Se a câmera não
  existe, o `Start()` monta o caminho
  `Application.dataPath + "\x64\Register.bat"`, loga `"Path: ..."`,
  testa `File.Exists` e só então roda `cmd.exe /C "..."` com verbo
  `runas` (elevação) e `WaitForExit()`. Mas **não existe pasta
  `x64` nem `Register.bat` no pacote** (confirmado por `find` e
  pelo `unzip -l` do zip): `File.Exists` é falso e o `.bat` nunca
  roda. O zip distribuído não consegue registrar a câmera pelo
  próprio código — o `.bat` só existiria numa instalação feita por
  outro meio (instalador ausente no pacote, ver A4 da A1).

### A32 — Tamanho de cada modelo MediaPipe (RESOLVIDO)

Bundle UnityFS `StreamingAssets/mediapipe`: 3 `TextAsset` + 1
`AssetBundle`. Lido com UnityPy 1.25.4 (`m_Script`, conferido
nesta rodada — mesmos números da sessão anterior):

| Modelo | Bytes |
|---|---|
| `face_landmark` | 1.212.479 |
| `iris_landmark` | 2.539.984 |
| `face_detection_short_range` | 222.634 |
| **Total** | **3.975.097 (~3,79 MB)** |

Cabeçalho FlatBuffer/TFLite (primeiros bytes `0x1C 0x00 0x00
0x00`, "TFL3" no offset 4 — padrão TFLite). São os 3 modelos
públicos do MediaPipe (Google), não modelos próprios dele.

### A33 — Endpoints do servidor de contas + onde a expiração é verificada (RESOLVIDO)

**Backend de contas — `DatabaseManager` (classe em
`Assembly-CSharp.il`, linhas 38484–38720):**

- URL base **hardcoded no construtor** (`.ctor`, linha 38710):
  `ldstr "https://snapcamera-be.invo.zone/api/user/"` →
  campo privado `backendURL`. O nome do host (`snapcamera-be`)
  indica backend reaproveitado de um produto "Snap Camera".
- 4 endpoints (corrotinas `d__7/d__9/d__11/d__13`, todas com
  `UnityWebRequest` + `Content-Type: application/json` +
  `Newtonsoft.Json.JsonConvert.SerializeObject`):
  - `GET https://snapcamera-be.invo.zone/api/user/{email}`
    (`GetUserCouroutine`) — busca o usuário pelo e-mail.
  - `POST https://snapcamera-be.invo.zone/api/user/login`
    (`LoginCouroutine`, corpo `LoginData{email, password}`).
  - `POST https://snapcamera-be.invo.zone/api/user/register`
    (`RegisterUserCouroutine`, corpo `UserData`).
  - `PATCH https://snapcamera-be.invo.zone/api/user/update`
    (`UpdateUserCouroutine`, corpo `UserData`).
- Resposta JSON: `Response{code, status, message, user}` com
  `UserData{email, password, subscription_date, terms_accepted}`
  (linhas 39908–39944).
- **Correção da A1 (C-A1):** `http://FaceStreamconnect.com` NÃO é
  o servidor de contas — aparece só no texto da EULA/privacidade
  (link do site). O domínio de contas é o `snapcamera-be.invo.zone`.
- **Firebase é resto (C-A2):** `google-services-desktop.json`
  (projeto `aicontact-a5219`, RTDB
  `https://aicontact-a5219-default-rtdb.firebaseio.com`) existe em
  `StreamingAssets/`, mas **não há nenhuma DLL Firebase em
  `Managed/`** e nenhum código chama Firebase — configuração
  deixada de outro projeto.
- **Verificação PayPal (A50):**
  `PayPalSubscriptionScreenHandler.CallPayPalSubscriptionAPI(id)`
  (`d__14`, linhas 45538–45800) faz `GET
  https://api.paypal.com/v1/billing/subscriptions/{id}` com
  `System.Net.HttpWebRequest` **síncrono** (`GetResponse()` dentro
  da corrotina — bloqueia a thread principal enquanto espera) e
  header `Authorization: Basic Base64(clientId + ":" +
  clientSecretKey)`. `clientId` e `clientSecretKey` são campos
  `[SerializeField] [TextArea]` do handler (valores NÃO
  registrados aqui — segredo embutido no app). Resposta
  desserializada em `APIResponse{status, billing_info{
  next_billing_time}}`.
- **Onde a expiração é verificada — LOCAL, em 3 lugares (A51):**
  1. `InAppPurchaseScreenHandler.VerifySubscriptionExpiry(data)`:
     `(DateTime.Now − DateTime.Parse(data)).Days`; expirado se
     `dias >= 30` (constante `0x1e` = 30). Comparação local.
  2. `PayPalSubscriptionScreenHandler.SubscriptionTimeOver(data)`:
     `DateTime.ParseExact(data, "yyyy-MM-ddTHH:mm:ssZ",
     InvariantCulture)` vs `DateTime.Now`; retorna verdadeiro se
     agora passou do `next_billing_time`. Comparação local — com
     detalhe: o "Z" é tratado como literal (data sem fuso) e
     comparado com o relógio local, então há uma folga de até
     3 h no Brasil (UTC−3).
     *(Correção C-A15, Rodada A5: o sentido estava invertido.
     O método calcula `due − now` (IL 45429–45500): diferença
     negativa (vencido) → retorna **falso**; ≥ 0 (ainda vale) →
     retorna **verdadeiro**. O chamador confirma (IL_0114–011d):
     verdadeiro → salva o id e vai para Termos/Principal; falso
     → erro 2. O nome está invertido — a A4 (A69 #3) estava
     certa. O resto deste item — "Z" literal e folga de fuso —
     continua certo.)*
  3. `ValidateSubscription()` (PayPal): lê um código digitado
     pelo usuário; exige 14 caracteres **e** conter "-"
     (formato do ID de assinatura do PayPal, `I-...`) e chama
     `CallPayPalSubscriptionAPI`. Na resposta: status
     `CANCELLED` → `DisplayValidationErrorPanel(1)`; passou do
     `next_billing_time` → painel de erro (2); válido → salva o
     `SubscriptionId` no PlayerPrefs e mostra a tela de termos
     (4) ou a principal (5).
  - O servidor (PayPal) só **fornece** a data de vencimento; a
    **decisão** expirou/não-expirou é local, no relógio do PC.

### A34 — Grafo de GPU no Windows + limite de ângulo da cabeça (RESOLVIDO)

**GPU: NUNCA usada no Windows.**

- O `Bootstrap` (componente do GO 592 `'Solution'` na cena
  `level0`) foi lido byte a byte do `level0` (parse manual do
  SerializedFile — o UnityPy 1.25.4 falha ao ler `MonoBehaviour`
  deste arquivo, erro "Expected to read N bytes, but only read
  32 bytes"; os dados brutos estão lá e foram parseados à mão).
  Componente MB 2443 (48 B): campos serializados em ordem
  `_defaultImageSource = 0` (WebCamSource),
  **`_preferableInferenceMode = 1` (CPU)**,
  `_assetLoaderType = 1` (AssetBundle `"mediapipe"`/`"Cache"`),
  `_enableGlog = 1`. Enum `InferenceMode`: `GPU = 0`, `CPU = 1`
  (`Assembly-CSharp.il`, linhas 67872–67873).
- `Bootstrap.Init()` só chama `GpuManager.Initialize()` se
  `inferenceMode == GPU (0)`; com CPU (1), pula.
- O `IrisTrackingSolution` (MB 2472, 76 B, GO 592) TEM os 3
  grafos atribuídos: `_cpuConfig = (sharedassets0, 136)
  iris_tracking_cpu`, `_gpuConfig = (sharedassets0, 137)
  iris_tracking_gpu`, `_openGlEsConfig = (sharedassets0, 135)
  iris_tracking_opengles`, `_timeoutMicrosec = 50000`. Os 3
  `.pbtxt` foram extraídos de `sharedassets0.assets`
  (`iris_tracking_cpu` 3.720 caracteres, `_gpu` 5.053,
  `_opengles` 4.764 — grafos padrão do MediaPipe, com os
  comentários originais; o de CPU usa `FaceLandmarkFrontCpu` +
  `IrisLandmarksFromFaceLandmarksCpu`, o de GPU usa
  `ImageFrameToGpuBufferCalculator` + `FaceLandmarkFrontGpu` +
  `IrisLandmarksFromFaceLandmarksGpu`).
- `GraphRunner.get_configType()` só retorna GPU (2) se
  `GpuManager.IsInitialized()` **e** `_gpuConfig != null`. Como o
  `GpuManager` nunca é inicializado (modo CPU na cena), o grafo
  usado é **sempre o de CPU**. `GpuManager.Initialize()`
  (`Mediapipe.Runtime.dll`, `d__17`) espera até 100 quadros pelo
  contexto GL nativo e cria os `GpuResources` — caminho que nunca
  é percorrido aqui. Correção da A1 (C-A3): os grafos de GPU
  existem no pacote, mas são letra morta no Windows.

**Ângulo da cabeça: existe, e é rolagem de ±20°.**

- `AICONTACTManager.Update()` (linhas 34800–35170) calcula o
  ângulo a cada quadro a partir dos landmarks 4 e 168 (FaceMesh):
  `angle = Atan2(pos[4] − pos[168]).y, .x) × 57,29578 + 90`.
  Com o rosto reto o vetor 168→4 aponta para baixo e o ângulo é
  0° — ou seja, é a **rolagem do rosto no plano da imagem**, em
  graus.
  - `faceDirection`: `angle >= 20` → `"Right"`;
    `angle <= −20` → `"Left"`; senão `"Straight"`.
  - `straightFace` (com histerese): sai de reto quando
    `|angle| > 20°`; só volta a reto quando `|angle| <= 18°`
    (banda de 2°). O campo `straightFaceBuffer` (cena: 2,25,
    Range 0–3) **nunca é lido no código** — campo morto; os
    limites reais são os ±20°/±18° fixos no código.
  - Compensação: `iris.xAxisOffset = angle × 0,25` (esquerda
    negativo, direita positivo) — a íris desenhada desloca um
    pouco para compensar a rolagem.
- **Centro do rosto (A44):** `MainScreenHandler.Update()` (linhas
  43251–43460) mede `Vector2.Distance(landmark 195,
  faceInCenter[0].position)` e compara com `distanceBuffer`
  (MB 2297 da cena, valor lido: **15**). Acima de 15 → mostra os
  objetos `faceNotInCentered` + a mensagem "Face Center"; abaixo
  → `faceInCenter`. É distância 2D em unidades do Unity, não
  ângulo — o giro de guinada (virar a cabeça para o lado) é pego
  por aqui (o landmark 195, no nariz, sai do centro). Atalhos:
  tecla `a` (0x61) alterna o ajuste de brilho, `s` (0x73) o
  painel de configurações.
- **Olho aberto (A43):** ainda no `Update()`, usa os landmarks
  190/133/159 nos 4 objetos de `lookingDownwardTracking`: o
  ângulo entre duas orientações (`Quaternion.Angle − 80`); acima
  de **90°** (`V_4 > 10`) → `eyesOpen = false`; abaixo de **85°**
  (`V_4 <= 5`) → `eyesOpen = true` (histerese de 5°).
- **Posição vertical (A45):** `Iris.Update()` divide a tela em
  terços (`Screen.height / 3`): `yAxisOffset` = 11 (terço de
  baixo), 9 (meio) ou 8 (cima); se a íris está no terço de baixo
  E o contato está ligado → `expandEyes = true` (alarga o olho
  quando olha para baixo).

### A35 — Por que não há `third-party-notices.txt` no Windows (PARCIAL)

- Verificado: o arquivo **não existe** no pacote e **não é
  referenciado em nenhum arquivo** (grep `-ri
  "third-party-notices"` na árvore extraída: zero ocorrências).
- A EULA e a Política de Privacidade **estão** presentes no
  pacote; só o arquivo de avisos de terceiros falta.
- Motivo exato: **DESCONHECIDO**. O Unity gera esse arquivo no
  build só para certos conjuntos de pacotes (os que trazem
  avisos de terceiros que exigem atribuição), ou o publicador
  pode tê-lo removido. Não dá para determinar só com o pacote
  Windows — seria preciso o projeto Unity ou o pacote Mac (fora
  do escopo: Windows somente). Fica para a A3 como A57.

### A36 — Como o trial de 13 dias é contado (RESOLVIDO)

**Local, sem servidor.**

- `FreeTrialScreenHandler.Start()` (linhas 41753–41900) lê
  `PreferenceManager.get_TrialStartingDate()` — que é
  `PlayerPrefs.GetString("TRIAL_STARTING_DATE")`.
  - Se vazio (primeiro uso): grava `DateTime.Now.ToString()`
    como início e mostra `"13"` (cor amarelo-escuro).
  - Senão: `restantes = 13 − (DateTime.Now − início).Days`
    (constante `0x0d` = 13), mínimo 0; `freeTrialOver =
    (restantes == 0)`; cor cinza se < 4 dias, amarela se >= 4.
- Depois: se existe `PlayerPrefs "SUBSCRIPTION_ID"`, chama
  `CallPayPalSubscriptionAPI(id)`; senão mostra a tela do PayPal.
- A contagem usa só o relógio local e o PlayerPrefs — nenhum
  servidor participa. (Consequência observada, sem testar:
  apagar o PlayerPrefs reiniciaria o trial — é o desenho dele,
  não uma sugestão de uso.)

## §2. Detalhamento — como o olho é feito

### A37 — Dilatação da pupila (corrotina `PupilDilation`)

`AICONTACTManager.PupilDilation()` (`d__85`, linhas 37128–37355),
iniciada no fim da corrotina `SpawnLens` (quando as lentes/camadas
nascem). Loop infinito, passo a cada **0,1 s** (`WaitForSeconds(0.1)`):

- Fase `"Increase"`: `currentValue` começa em 1,0 e soma
  `dilationSpeed` a cada passo; a escala local das DUAS pupilas
  vira `Vector3(currentValue, currentValue)`. Ao passar de
  `maxValue`, vira `"Decrease"` e sorteia `minValue =
  Random.Range(0,5; 1,0)`.
- Fase `"Decrease"`: subtrai `dilationSpeed` a cada passo; ao
  cair abaixo de `minValue`, vira `"Increase"` e sorteia
  `maxValue = Random.Range(1,0; 1,2)`.
- Ou seja, a pupila respira entre ~0,5× e ~1,2×, com limites
  aleatórios a cada ciclo. `dilationSpeed` na cena: **0,01**
  (cada passo de 0,1 s muda 1% — ciclo completo de ~1,0→1,2 leva
  ~2 s; de 1,0→0,5 leva ~5 s).

### A38 — autoBrightness / `CheckLightIntensity` (não ajusta brilho)

- `CalculateLightIntensityCoroutine()` (`d__78`, linhas
  36721–36890), iniciada por `SetWebcamTexture()`: a cada 1 s,
  enquanto `seconds < 5` e a webcam estiver tocando, chama
  `CheckLightIntensity()`; depois dos 5 s, chama
  `DisableLightIntensityIndicator()` e
  `DisableLowResolutionIndicator()` e fica repetindo isso — ou
  seja, **a checagem de luz só roda nos primeiros 5 s**.
- `CheckLightIntensity()` (linhas 35433–35554): copia o quadro
  inteiro da webcam para a CPU (`GetPixels()` → `Texture2D` →
  `SetPixels()` → `Apply()` → `GetPixels()`), calcula
  `lightIntensity = média de (r+g+b)/3 sobre TODOS os pixels`
  (0–1). Se o Animator da tela principal tem o bool `"Toggle"`
  ligado **e** `lightIntensity < 0,5` → mostra o objeto
  `lowLightWarning`; senão esconde.
- **Correção da A1 (C-A4):** `autoBrightness` NÃO ajusta o brilho
  das camadas — `lightIntensity` não é lido em nenhum outro lugar
  do código. O "auto" dele é só o aviso de pouca luz. Os sliders
  de brilho são manuais (`BrightnessSlider`, valores salvos no
  PlayerPrefs: `IrisColorBrightness`, `ScleraColorBrightness`,
  `PupilColorBrightness`) e aplicados via
  `SpriteRenderer.set_color` (`Iris.SetIrisColor`,
  `SetPupilBrightness`, e equivalentes na `Sclera`).

### A39 — Temporização do contato (`EyeContactTiming`)

`AICONTACTManager.EyeContactTiming()` (`d__87`, linhas
36890–37128), 1 tick por segundo, loop infinito. `isFollowingIris
= true` = a íris desenhada SEGUE a íris real (olhar natural, sem
correção); `false` = íris travada olhando para a câmera (contato
ligado).

- Contato **ligado** (`isFollowingIris = false`): dura
  `Random.Range(5, 11)` = **5–10 s**; ao expirar, desliga e
  sorteia a pausa.
- Contato **desligado** (`isFollowingIris = true`): dura
  `Random.Range(3, 6)` = **3–5 s**; ao expirar, religa.
- Ciclo: ~5–10 s olhando para a câmera, 3–5 s de olhar natural,
  repetindo. (`Random.Range(int, int)` é [mín, máx), então os
  intervalos exatos são 5–10 e 3–5.)
- **Correção (C-A6):** o teste-02 usa 4,0 s / 1,2 s como
  aproximação — os números reais dele são estes (aleatórios,
  5–10 / 3–5). A lista de prioridades foi atualizada.

### A40 — Estados do contato (`CameraEyeContact`)

`CameraEyeContact(EyeContactStates state)` (linhas 36027–36100);
enum `EyeContactStates`: `SemiEyeContact = 0`, `NoEyeContact =
1`, `FullEyeContact = 2`.

- `SemiEyeContact (0)`: para a corrotina de temporização (se
  houver) e (re)inicia `EyeContactTiming()` — o ciclo liga/desliga.
- `NoEyeContact (1)`: para a temporização e põe
  `isFollowingIris = true` nos dois olhos (olhar natural sempre).
- `FullEyeContact (2)`: para a temporização e põe
  `isFollowingIris = false` nos dois olhos (contato sempre).

### A41 — Pipeline de render dos olhos em camadas

- Classes: `Iris` (íris + `irisOuterLayer` + `pupil` + `glint`),
  `Sclera`, `Glint`, `EyeMask` (máscara, `layerPrefab`), `EyeLiner`
  (delineador). Os prefabs vêm de `sharedassets0.assets`:
  `irisPrefab (2,928)`, `scleraPrefab (2,889)`, `glintPrefab
  (2,1167)`, `layerPrefab (2,1115)`, `eyeLinerPrefab (2,1125)`.
- `Iris.Setup(olho, actualIrisPosition, initialPosition,
  finalPosition, scalingInitialValue, scalingFinalValue)`:
  `isFollowingIris` começa `false`; guarda as 5 referências de
  posição/escala.
- `Iris.Update()`: liga/desliga `iris/irisOuterLayer/pupil/glint`
  conforme a tela principal (Screen 5) está ativa; chama
  `ScaleAndPosition()` se há valores de escala; calcula
  `yAxisOffset` e `expandEyes` (§1, A45).
- `Iris.ScaleAndPosition()` (linhas 33632–33841): o coração do
  posicionamento.
  - Fonte de vídeo (`ImageSourceType.VideoSource = 2`): posição =
    ponto médio (`initialPosition + finalPosition) / 2`, mais
    `right × (−(xAxisOffset − 3))` (olho direito) ou
    `right × (xAxisOffset − 3)` (esquerdo), mais
    `up × (yAxisOffset − 3)`. Os offsets são centrados em 3.
  - Webcam: se `isFollowingIris` → posição =
    `actualIrisPosition` (segue a íris real). Se NÃO segue
    (contato ligado) → posição = ponto médio; e se `|angle| <
    10°` → `straightFace = true` (por olho, mais rígido que os
    ±20° do manager) e posição = `actualIrisPosition`; senão
    `straightFace = false` e valem os offsets
    `(xAxisOffset − 3)` / `(yAxisOffset − 3)`.
- `ToggleIris(bool, FadeType)` + corrotina `FadeFilter`: o fade é
  por alfa do `SpriteRenderer` (preserva r,g,b, anima o alfa);
  `fadeSpeed` na cena: **0,2**; `lastFadeType` na cena: 0
  (`Gradually`).
- `AICONTACTManager.ToggleFilter()` (chamado no fim do
  `Update()`): liga/desliga o `EyeLiner` de cada ponto de
  anotação conforme o estado dos olhos.
- As camadas nascem em `SpawnLens` (que no fim inicia
  `PupilDilation()` e marca `layerGenerated = true`); o
  `Update()` do manager só processa os landmarks quando
  `layerGenerated` é verdadeiro.

### A42–A45 — Ângulos e limites (ver §1, A34)

Resumidos na tabela de parâmetros (§5).

### A46 — Filtros Low/Medium/High (resolução da webcam)

`AICONTACTManager.filters` (cena): 3 `Filter{filterName,
megaPixels, scleraSprite, lensSprite}` — `Low` (2 MP), `Medium`
(3 MP), `High` (4 MP), todos com os mesmos sprites
(`scleraSprite (2,190)`, `lensSprite (2,193)`). É o seletor de
qualidade/resolução da webcam, não de efeito.

### A47 — Pontos de anotação das pálpebras

4 listas de 9 `AnnotationPoint{indexNumber, pointAnnotation,
spawnedLayer, eyeLiner}` (cena, MB 2027):

- `leftEyeUpper`: 133, 173, 157, 158, 159, 160, 161, 246, 33
- `leftEyeLower`: 133, 155, 154, 153, 145, 144, 163, 7, 33
- `rightEyeUpper`: 263, 466, 388, 387, 386, 385, 384, 398, 362
- `rightEyeLower`: 263, 249, 390, 373, 374, 380, 381, 382, 362

São os landmarks FaceMesh do contorno dos olhos (9 por pálpebra
por olho) usados para montar a máscara e o delineador.

### A48 — Valores de cena do `AICONTACTManager` (MB 2027, GO 174)

| Campo | Valor na cena |
|---|---|
| `appVersion` | 0 = PayPal |
| `dilationSpeed` | 0,01 |
| `fadeSpeed` | 0,2 |
| `lastFadeType` | 0 = Gradually |
| `currentEyeContactState` | 0 = SemiEyeContact |
| `straightFaceBuffer` | 2,25 (Range 0–3) — **morto, nunca lido** |
| `threshold` | 0,075 — **morto, nunca lido** |
| `mediaPipeSolution` | GO 592 `'Solution'` |
| `currentFilter` | `""` (vazio) |

### A52–A54 — Infra MediaPipe (detalhes)

- `OnCameraChanged()`: para a solução, põe
  `Bootstrap._defaultImageSource = 0` (WebCamSource), recria a
  fonte e dá `Play()` — trocar de câmera reinicia o MediaPipe.
- `AICONTACTManager.Update()`: tecla `Esc` (0x1b) fecha o app;
  `x` (0x78) alterna a visão lado a lado (se a tela 5 estiver
  ativa); no início, se `filterImage.texture` existe e `setStream`
  é falso, inicia `SetNonFilterImage()` e marca `setStream`.
- `GraphRunner` (solução): `_timeoutMicrosec = 50000` (50 ms).
- Atalhos do `MainScreenHandler`: `a` = brilho, `s` =
  configurações (ver A44).

### A55–A56 — Observações incidentais

- **A55:** o GO 583 `'Graph Config Button'` existe na cena (botão
  de trocar a config do grafo, resto do exemplo do MediaPipe),
  mas nenhum handler foi encontrado no C# — provavelmente sem
  função neste build.
- **A56:** `UnityWebcam.dll` (21.504 B, namespace `mray`, PDB
  `C:\Users\Torso\Documents\Development\GITRepos\UnityCam\...`)
  empurra a textura renderizada para a câmera virtual
  (`SendTexture`, `UnityRenderEvent`); `VideoCaptureLib.dll`
  (279.040 B) tem captura/muxagem/streaming (FFmpeg embutido faz
  a gravação).

## §3. Correções à A1

| # | Correção |
|---|---|
| C-A1 | A19: o servidor de contas NÃO é `FaceStreamconnect.com` (só aparece no texto da EULA). O backend é `https://snapcamera-be.invo.zone/api/user/`, 4 endpoints (§1, A33). |
| C-A2 | A19/A7: Firebase é resto — sem DLLs em `Managed/`, sem chamadas no código. Só o `google-services-desktop.json` ficou. |
| C-A3 | A10: os grafos de GPU existem no pacote (`iris_tracking_gpu`), mas **nunca são usados** no Windows (cena em CPU). |
| C-A4 | A13: `autoBrightness` não ajusta brilho — é só o aviso de pouca luz (`lightIntensity < 0,5`, primeiros 5 s). Os sliders são manuais. |
| C-A5 | A23/A31: o nome amigável "FaceStream Virtual Camera" não existe no pacote; a câmera é "UnityCam" em tudo. O nome do site é marketing. |
| C-A6 | A13/teste-02: o ciclo real de temporização é **5–10 s ligado / 3–5 s desligado (aleatório)**, não 4,0 s / 1,2 s (aproximação do teste-02). |
| C-A7 | A4/A31: o `Register.bat` não existe no pacote — o registro da câmera pelo próprio app não roda neste zip. |
| C-A8 | A14: o limite de cabeça agora TEM números: rolagem ±20° (volta ±18°), centro `distanceBuffer = 15`, olho aberto 90°/85°. |

## §4. O que ficou — para a Rodada A3

| Item | O que falta |
|---|---|
| A35 | Por que o `third-party-notices.txt` não está no pacote Windows (motivo exato). Resolveria: o projeto Unity ou o pacote Mac (fora do escopo) — ou a documentação do Unity sobre quando o arquivo é gerado. |
| A57 | De onde vêm os valores de `clientId`/`clientSecretKey` do PayPal (campos serializados na cena — valores NÃO extraídos aqui) e se são as credenciais de produção. Resolveria: ler o MB do `PayPalSubscriptionScreenHandler` na cena (valores são segredo — só confirmar a origem, sem registrar o valor). |
| A58 | O que o botão `'Graph Config Button'` (GO 583) faz — nenhum handler no C#. Resolveria: procurar o `onClick` na cena ou confirmar que é resto sem função. |
| A59 | O fluxo Unity IAP (`SubscriptionManager`/`getExpireDate`, `VerifySubscriptionExpiry` 30 dias) no Windows — o app é PayPal no Windows; o IAP é do Mac ou resto? Resolveria: mapear quem chama `InAppPurchaseScreenHandler` na cena. |
| A60 | Detalhar `FadeFilter` (curva do fade com `fadeSpeed` 0,2) e o `increment[]` (não serializado, montado em código). |
| A61 | Detalhar a gravação (`VideoCaptureLib` + FFmpeg: quando grava, para onde vai o arquivo, formato). |

## §5. Parâmetros dele — atualizados para o nosso

| Parâmetro dele | Valor (A2) | Onde usar no nosso |
|---|---|---|
| Modelos | `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B | Mesma família pública que já usamos |
| Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa | Confirma: nosso CPU está certo |
| Ângulo da cabeça | Rolagem ±20° (volta ±18°); centro: landmark 195, distância 15; olho aberto 90°/85° | Nossa trava de cabeça (v0.5): hoje travamos sem número — usar ±20° como referência e medir |
| Temporização | Contato 5–10 s / pausa 3–5 s, aleatório | Teste-02 usa 4,0/1,2 s (aproximação) — alinhar para 5–10/3–5 na v0.6 |
| Pupila | Escala 0,5–1,2, passo 0,01/0,1 s, limites aleatórios | Futuro (v0.6): respirar a pupila no overlay |
| Luz | Média (r+g+b)/3 < 0,5 → aviso; só 5 s iniciais; não ajusta nada | Nosso `brilho_auto`: hoje ajusta; o dele só avisa — decidir na v0.6 |
| Brilho | Sliders manuais por camada (PlayerPrefs) | Teste-02 já tem (0,5–1,5) |
| Posição da íris | Ponto médio das pálpebras + offsets (x−3)/(y−3); `xAxisOffset = ângulo × 0,25`; `yAxisOffset` 8/9/11 por terço da tela | Nosso overlay: hoje move a íris original — comparar com o deslocamento dele |
| Olho | 9 landmarks por pálpebra (listas A47) | Nossa máscara elíptica: usar os 9 pontos como referência na v0.6 |
| Filtros | Low 2 MP / Medium 3 MP / High 4 MP | Seleção de resolução da webcam (futuro) |
| Trial/licença | Trial local 13 dias (PlayerPrefs); assinatura PayPal verificada no `api.paypal.com`, expiração comparada localmente | O nosso é totalmente gratuito — sem trial, sem conta, sem servidor (decisão do Silvio) |
| Câmera virtual | Filtro DirectShow "UnityCam" (registro via `Register.bat` ausente neste zip) | Nosso usa OBS Virtual Camera (equivalente) |

## §6. Evidências

- `~/workspace/icontact/rodadaA2/Assembly-CSharp.il` — 90.506
  linhas (monodis de `Assembly-CSharp.dll`).
- `~/workspace/icontact/rodadaA2/Mediapipe.Runtime.il` — 428.393
  linhas (monodis de `Mediapipe.Runtime.dll`, `GpuManager`).
- `~/workspace/icontact/rodadaA2/iris_tracking_cpu.pbtxt`,
  `iris_tracking_gpu.pbtxt`, `iris_tracking_opengles.pbtxt` —
  grafos extraídos de `sharedassets0.assets` (UnityPy 1.25.4).
- `~/workspace/icontact/rodadaA2/CENA_LEVEL0_NOTAS.md` —
  valores lidos byte a byte do `level0` (Bootstrap MB 2443,
  IrisTrackingSolution MB 2472, MainScreenHandler MB 2297,
  AICONTACTManager MB 2027) com o método de parse.
- Método do parse da cena: `SerializedFile` via UnityPy
  (tabela de objetos: `pathID → byte_start/byte_size`) + leitura
  manual dos campos serializados na ordem de declaração
  (`PPtr` = fileID int32 + pathID int64; `string` = int32 +
  bytes; listas = int32 + elementos; alinhamento 4). O UnityPy
  não consegue `read()` os `MonoBehaviour` do `level0` — os
  dados brutos estão lá e foram lidos à mão.
- Hashes conferidos nesta rodada: modelos via UnityPy
  (tamanhos acima); `UnityCamService.dll` 60.416 B (A1:
  `5dcd5a23…`).

## §7. Próxima rodada (A3)

Alvos: A35 (ainda aberto) + A57–A61 (§4). Mesma metodologia,
Windows somente.

## §8. Contagem

- Rodada A2: **A31–A36 resolvidos (5 inteiros + 1 parcial)** +
  **20 itens novos (A37–A56)** + **8 correções (C-A1–C-A8)**.
- Total AICONTACT: **56 itens (A1–A56)** — 54 resolvidos por
  inteiro + 2 parciais (A4, A35). Os 4 parciais da A1 ficaram
  assim: A14 e A19 agora resolvidos por inteiro (C-A8, C-A1);
  A6 resolvido por inteiro como fato (o "porquê" virou o A35,
  parcial); A4 segue parcial. 5 novos desconhecidos (A57–A61)
  para a A3.
- 8 desconhecidos do Broadcast: **inalterados**.
