# INSPEÇÃO AICONTACT — RODADA A4 (FaceStream, Windows)

Data: 2026-12-05. Continuação da A3. Mesma metodologia das rodadas
do Broadcast: inspecionar sem instalar/rodar, análise estrutural,
Windows somente, cada achado com evidência, não achado =
DESCONHECIDO com o que resolveria.

Alvos: A64 (sobra da A3) + A65 (o ponto onde o pagamento entra) +
A66 (núcleo vs camada) + A67 (comparativo com o teste-02 v0.7).

**Isto é MAPEAMENTO, não remoção.** Nada aqui desliga, remove ou
contorna nenhuma verificação de licença/pagamento, nem no pacote
nem em programa recompilado; nenhum código dele foi extraído para
reutilizar. O que esta rodada faz é registrar onde a camada de
pagamento se liga ao resto e o que cada lado faz — só isso.

## §0. Resumo

- **A64 (áudio da gravação): RESOLVIDO — é SILÊNCIO.** O
  `.wav` capta o que o `AudioListener` do Unity ouve — e não há
  microfone em lugar nenhum do app (zero ocorrências de
  `Microphone` no IL inteiro) nem `AudioSource` tocando na cena;
  os únicos sons do app são cliques curtos de UI. Na prática o
  wav é silêncio, salvo um clique se o usuário clicar num botão
  durante a gravação.
- **A65 (o ponto do pagamento): RESOLVIDO, com 1 ressalva
  honesta.** O portão é uma **troca de telas**: o
  `SplashScreenHandler.DisplayNextScreen` (2,5 s após o splash)
  decide qual tela aparece, e só a tela principal (5) liga o
  núcleo. O núcleo (pipeline de contato com os olhos) **nunca
  lê nenhum estado de licença** — nenhuma leitura de
  `SubscriptionId`, `subscription_date` ou `next_billing_time`
  fora das classes da licença. O **único acoplamento** é o
  gatilho: `MainScreenHandler.Start` → `AICONTACTManager.
  SpawnLens()` → `mediaPipeSolution.SetActive(true)` — é o
  único lugar do código inteiro que liga a Solution (GO 592,
  que nasce inativa). Ressalva: a ordem de `Start` entre
  `UIManager` e `MainScreenHandler` não está no pacote — não dá
  para fechar se o `SpawnLens` começa na carga da cena ou só
  após o portão (novo desconhecido A70, com o que resolveria).
- **A66 (núcleo vs camada): RESOLVIDO** — tabela completa: o
  que é contato com os olhos, o que é só licença/pagamento, o
  que é compartilhado e o que é terceiro/exemplo/morto.
- **A67 (comparativo A4 → nosso): RESOLVIDO** — 6 itens [N]
  para a v0.8 (cor da íris, tela dividida, modo arquivo de
  vídeo, mensagem de centro, botões de câmera, expandir ao
  olhar para baixo) + notas (gravação e fade já em andamento na
  v0.7; o áudio da gravação dele é silêncio, então vídeo só
  equivale).
- **2 itens novos (A68–A69)** + **1 correção (C-A10)** — a A3
  errou sobre o `File.Delete`: há dois, e os intermediários da
  gravação SÃO apagados após o mux.
- **Sobra 1 desconhecido (A70)** para a A5.
- **8 desconhecidos do Broadcast: INALTERADOS.**

## §1. Os alvos (A64–A67)

### A64 — O que o áudio da gravação capta (RESOLVIDO — silêncio)

**O `.wav` capta a mixagem da cena do Unity — e a cena não tem
nada para ouvir. Sem microfone, sem som: silêncio.**

- `AudioCapture` (IL, linha 53345, `RockVR.Video`): classe
  `MonoBehaviour` com `[RequireComponent(typeof(AudioListener))]`
  — o Unity põe um `AudioListener` no mesmo GameObject quando o
  componente entra. É componente do GO 278 `'Video Capture'`
  (MBs 2138/2139 de 32 B + `VideoCaptureCtrl` MB 2140, que
  guarda o campo `_audioCapture`; conferido por parse manual
  do `level0`).
- `OnAudioFilterRead(float[] data, int32 channels)` (IL, linha
  ~53675): o Unity chama esse método com o áudio que passa
  pelo `AudioListener`; se o status for "gravando", copia
  **2048 floats** (`Marshal.Copy`, 2048 × 4 B = 8192 B) para o
  buffer e chama o nativo `AudioCaptureLib_WriteFrame`. Ou
  seja: o wav recebe **o que o ouvinte da cena ouve**.
- `StartCapture` (IL, linha ~53450): usa
  `AudioSettings.get_outputSampleRate()` e o FFmpeg com
  `-f f32le -ar 48000 -ac 2` (igual ao log da A3) — 48 kHz
  estéreo.
- **Não há microfone:** grep por `Microphone` no
  `Assembly-CSharp.il` inteiro = **zero ocorrências**. Nenhuma
  classe do app lê microfone, nenhum `AudioSource` da cena
  toca som de microfone, e o `level0` não traz nenhum
  componente de áudio além do que o `RequireComponent` força.
- Os únicos sons do app: os cliques curtos de UI do LeanAudio
  (`AudioSource.PlayClipAtPoint`, IL linhas 3416 e 19383) —
  `AudioSource`s temporários criados na hora do clique. Se o
  usuário clicar num botão durante a gravação, o clique entra
  no wav; fora isso, o `data[]` que o `OnAudioFilterRead`
  recebe é zero.
- Prova pelo log (`VideoCaptureLib_Log.txt`, sessão de
  2025-08-13): **1053 escritas de áudio de 8192 B** (o buffer
  cheio, contínuo) e **382 quadros de vídeo de 5.702.400 B**
  (1920×990×3) — o fluxo de áudio é contínuo, mas o conteúdo
  é o silêncio da cena (o log só registra bytes, não o
  conteúdo — o conteúdo vem do mecanismo acima).
- **Veredicto:** microfone NÃO; o áudio é a mixagem da cena,
  que na prática é silêncio. O que fecharia de vez: ouvir um
  `.wav` gravado ao vivo (não executável aqui, regra A16) —
  mas o mecanismo já fecha a questão: sem fonte de microfone,
  não há voz no arquivo.
- Para o nosso: a gravação da v0.7 pode ser só vídeo sem
  perder nada em relação ao resultado efetivo dele (ver A67).

### A65 — O PONTO DO PAGAMENTO (RESOLVIDO, com ressalva)

**O portão é uma troca de telas. A camada de pagamento não
entra no pipeline: ela decide qual tela aparece, e só a tela
principal liga o núcleo. O único fio entre os dois lados é o
gatilho `MainScreenHandler.Start` → `SpawnLens()` →
`mediaPipeSolution.SetActive(true)`.**

#### 1. O mapa do portão — a cadeia de telas

Telhas (`ScreenName`, IL linha 40868): `SplashScreen = 0`,
`FreeTrialScreen = 1`, `PayPalSubscriptionScreen = 2`,
`InAppPurchaseSubscriptionScreen = 3`,
`TermsAndConditionsScreen = 4`, `MainScreen = 5`.
`UIManager.DisplaySpecificScreen(n)` (IL, linha ~40739) só faz
uma coisa: desativa todas as telas e ativa a pedida
(`SetActive`). É um interruptor de telas, sem lógica.

O fluxo, passo a passo:

1. **Carga da cena:** `UIManager.Start` → `SetupScreens()` →
   `DisplaySpecificScreen(0)` = splash. Todas as telas nascem
   inativas no `level0` (Splash 372, Trial 457, PayPal 508,
   IAP 557, Terms 157 — todas `m_IsActive = False`), exceto a
   principal (`MainScreenScreen` GO 427, `m_IsActive = True` —
   ver o item 5, a ressalva).
2. **`SplashScreenHandler.Start`** (IL, linha 45921):
   `Invoke("DisplayNextScreen", 2.5)` — o portão abre 2,5 s
   depois do splash.
3. **`DisplayNextScreen`** — o portão em si:
   - `appVersion == PayPal (0)` e existe `SubscriptionId`
     salvo → `StartCoroutine(CallPayPalSubscriptionAPI(
     SubscriptionId))` (tela 2, PayPal).
   - `appVersion == PayPal (0)` e NÃO existe → tela 1 (Trial).
   - `appVersion == InAppPurchase (1)` → tela 3 (IAP).
4. **`CallPayPalSubscriptionAPI(id)`** (corrotina,
   `PayPalSubscriptionScreenHandler`, IL linha ~45600):
   `GET https://api.paypal.com/v1/billing/subscriptions/{id}`
   com `Authorization: Basic Base64(clientId + ":" +
   clientSecretKey)`; parse do JSON (`APIResponse.status`,
   `billing_info.next_billing_time`):
   - `status == "CANCELLED"` → `DisplayValidationErrorPanel(1)`.
   - `SubscriptionTimeOver(next_billing_time) == false` (vencido)
     → `DisplayValidationErrorPanel(2)`.
   - Válido → `PreferenceManager.set_SubscriptionId(id)` e:
     `TermsAndConditionsStatus == "Not Accepted"` → tela 4
     (Termos); senão → tela 5 (Main).
   - `WebException` SEM resposta (sem internet, por exemplo)
     → nada acontece: nenhum erro, nenhuma troca de tela — o
     app fica na tela do PayPal.
   - `SubscriptionTimeOver` (IL, linha ~45540): faz
     `ParseExact(next_billing_time, "yyyy-MM-ddTHH:mm:ssZ")`
     e devolve **true quando a data ainda está no futuro**
     (assinatura válida) — o nome está invertido (ver A69).
5. **`ValidateSubscription`** (IL, linha 45314): só é chamada
   de UM lugar — `PayPalSubscriptionScreenHandler.Update`,
   quando o usuário aperta **Enter** (`KeyCode` 0x0d, IL linha
   45308). Lê o campo de texto do painel ativo (verificação
   ou erro): vazio → erro 0; tem que ter **14 caracteres e
   conter "-"** (o código de assinatura do PayPal que o
   usuário digita) → senão erro 0; válido → a corrotina do
   item 4. Não há botão ligado a ele no código — só a tecla
   Enter.
6. **Tela Trial — `FreeTrialScreenHandler.Start`** (IL, linha
   41753): se `TRIAL_STARTING_DATE` vazio → grava a data de
   agora e mostra "13"; senão restantes = `13 − (agora −
   início).Days` (mínimo 0; "0" à esquerda se < 10; cinza se
   < 4, amarelo senão). `freeTrialOver` é setado
   (`restantes == 0`), mas **nunca é lido em lugar nenhum**
   (ver A69) — o fim do trial não bloqueia nada por si só.
   Depois: se existe `SubscriptionId` → revalida no PayPal
   (item 4); senão → **tela 2 (PayPal)**. `OnYesPleaseButtonClick`:
   abre a `subscriptionURL` no navegador + tela 2.
7. **Tela IAP — `InAppPurchaseScreenHandler`** (IL, linha
   41902; ramo morto na A59, mas o fluxo de conta existe):
   `Start` tenta login automático com as credenciais salvas
   (`PreferenceManager.Credentials`, JSON `LoginData`).
   `OnGetUserComplete` (IL, linha 42148): pedido falhou →
   **re-tenta `GetUser` sem limite**; `subscription_date`
   vazio → painel de compra; `VerifySubscriptionExpiry(
   subscription_date)` (IL, linha 42240: `30 − (agora −
   data).Days > 0`, ou seja, válido por menos de 30 dias) →
   `terms_accepted == "false"` → tela 4, senão tela 5;
   vencido → "Your subscription has expired" + painel de
   compra. `OnRestoreButtonClick` (IL, linha 42486): o mesmo
   teste, com "You haven't subscribed this package" se a data
   estiver vazia. `OnPurchaseComplete` (IL, linha 42552):
   morto — nunca chamado por nenhuma loja (A59); gravaria
   `subscription_date = agora` no servidor.
8. **Tela Termos — `TermsAndConditionsScreenHandler`** (IL,
   linha 45995): `DisplayMainScreen` (IL, linha 46182) →
   `DatabaseManager.UpdateUser(..., OnUpdateTermsAcceptedDataComplete)`.
   `OnUpdateTermsAcceptedDataComplete` (IL, linha 46224):
   sucesso → **tela 5 (Main)**; falha → **re-tenta** com um
   `UserData` cujo `subscription_date` é a string `"True"`
   (`bool.ToString()`) — esquisitice, ver A69.
9. **Tela principal — `MainScreenHandler`** (IL, linha 43033):
   `OnEnable` (IL, linha 43094) → `AICONTACTManager.Setup()`
   (só faz algo se as camadas já existirem; no IAP sem e-mail
   esconde o botão de logout e inicia o `CountdownCouroutine`).
   `Start` (IL, linha 43106, só na primeira ativação) →
   `StartCoroutine(AICONTACTManager.SpawnLens())` + liga o
   toggle de webcam + lista as webcams (`WebCamTexture.devices`
   → botões) + liga os toggles de modo.

#### 2. O que inicializa ANTES do portão (na carga, antes dos 2,5 s)

- `UIManager.SetupScreens` (tela 0, splash).
- `AICONTACTManager.Start` (IL, linha 34776): liga o
  componente `UnityCam` na câmera (`GetComponent<UnityCam>().
  set_enabled(true)`), `layerGenerated = false`, posiciona o
  `nonFilterBody`. Ou seja: a câmera virtual é ligada na
  carga — antes do portão.
- `RegisterVirtualCamera.Start` (IL, linha 41041): tenta
  rodar `\\x64\\Register.bat` (IL, linha 41100) — o arquivo
  não existe no pacote (A31/A49), então o registro não roda.
- `ScreenRecordingManager.Start` (GO 84, ativo): liga o
  painel Windows, desliga o do macOS (A3).
- `DatabaseManager.Awake` (GO 162, ativo): singleton; nada
  mais na carga (login só na tela IAP).
- `Main Camera` (GO 327), `Main Canvas` (GO 594),
  `Annotation Layer` (GO 601) e as anotações — ativos.
- **O que NÃO inicializa antes:** a Solution (GO 592,
  `'Solution'`, `m_IsActive = False` na cena — conferido no
  `level0`); `Bootstrap`, `IrisTrackingSolution`, `WebCamSource`
  e `FaceMesh` não rodam; nenhuma camada de olho existe
  (`left/rightEyeIris`, `Sclera`, `Glint` nulos na cena);
  `layerGenerated = false`; `AICONTACTManager.Update` só
  processa landmarks se `layerGenerated` (IL, linha ~34835:
  `brfalse` pula o bloco).

#### 3. O gatilho — o único ponto de ligação

- `AICONTACTManager.SpawnLens()` (IL, linha 35558) é chamado
  de **UM só lugar**: `MainScreenHandler.Start` (IL, linha
  43112).
- Primeiro passo do `SpawnLens` (`<SpawnLens>d__80.MoveNext`,
  IL linha 37587): **`mediaPipeSolution.SetActive(true)`**
  (IL, linha 37619) — ativa o GO 592 `'Solution'`. É o
  **único `SetActive(true)` no `mediaPipeSolution` em todo o
  IL** (todos os outros usos do campo são
  `GetComponent<Bootstrap>` / `GetComponent<IrisTrackingSolution>`
  / `Solution.Stop()` / `Solution.Play()` — só em `ScaleAndPosition`
  (Iris/Sclera/Glint), `OnCameraChanged`, `SetMode`,
  `OnSwitchCameraButtonClick` e `ToggleBrightnessAdjuster`,
  todos caminhos da tela principal).
- Depois: 3× `WaitWhile` — espera a lista de íris esquerda
  ter 5 pontos (`<SpawnLens>b__80_0`), a direita 5
  (`b__80_1`) e a de face 468 (`b__80_2`); instancia as
  camadas (`EyeMask` por ponto de anotação, íris/esclera/
  glint/delineador); `Sclera.Setup(...)`;
  `MainScreenHandler.Setup()`; inicia `PupilDilation()`;
  `CameraEyeContact(SemiEyeContact)`; `layerGenerated = true`
  (IL, linha 38312).
- Com a Solution ativa, o `Bootstrap.Start` roda (grafo CPU,
  `iris_tracking_cpu`, timeout 50.000 µs — A2/A54), o
  `FaceMesh.<Start>` inicia o grafo e o `WebCamSource.Play`
  liga a webcam (`WebCamTexture.Play`, IL linhas 66679 e
  66836). A partir daí os landmarks fluem e o `Update` do
  `AICONTACTManager` move as camadas a cada quadro.

#### 4. O pipeline NÃO depende da assinatura

- **Zero leituras** de `SubscriptionId`, `subscription_date`
  ou `next_billing_time` em: `AICONTACTManager` (`Update`,
  `Setup`, `Start`, `ToggleFilter`, `ScaleAndPosition`),
  `Bootstrap`, `IrisTrackingSolution` / `FaceMesh`,
  `WebCamSource`, `Iris` / `Sclera` / `Glint` / `EyeLiner` /
  `EyeMask`. As únicas leituras de `SubscriptionId` no IL
  inteiro: `SplashScreenHandler.DisplayNextScreen`,
  `FreeTrialScreenHandler.Start` e o handler do PayPal. As
  únicas de `subscription_date`: `InAppPurchaseScreenHandler`
  (`OnGetUserComplete`, `OnRestoreButtonClick`) e o retry dos
  Termos. `VerifySubscriptionExpiry`: só no IAP.
  `SubscriptionManager`: só no `OnProductFetched` morto (A59)
  e na classe de exemplo `BuyingSubscription`.
- `AICONTACTManager.Update` lê `DatabaseManager.currentUser.
  email` só para padrões de UI por versão (tela dividida e
  contorno ligados no build PayPal; esconder logout no IAP
  sem e-mail) — é conta, não assinatura.
- Ou seja: o portão controla **o acesso à tela principal**;
  o núcleo, uma vez ligado, não consulta a licença em nenhum
  quadro.

#### 5. A ressalva honesta — o que NÃO dá para fechar só com o pacote

- O GO da tela principal (`MainScreenScreen`, GO 427) nasce
  **ativo** (`m_IsActive = True`) na cena, enquanto as outras
  telas nascem inativas. O `UIManager.Start` desativa todas
  as telas e mostra o splash — mas a ordem em que o Unity
  chama os `Start` de `UIManager` e de `MainScreenHandler`
  não está no pacote (a ordem de execução fica nas
  configurações do projeto, que não vêm no build).
- Dois cenários possíveis:
  - **(a) `UIManager.Start` primeiro:** a tela principal é
    desativada antes do `MainScreenHandler.Start` rodar — o
    `SpawnLens` só começa quando a tela principal for
    ativada, ou seja, **só após o portão**.
  - **(b) `MainScreenHandler.Start` primeiro:** o `SpawnLens`
    começa na carga da cena, a Solution ativa e o pipeline
    roda **antes do portão** (em segundo plano — a tela
    principal é desativada logo depois pelo `SetupScreens`, e
    o usuário continua sem acesso até validar).
- Indício (não prova): o pathID do `UI Manager` (297) é menor
  que o da tela principal (427), e a ordem de carga do Unity
  costuma seguir a ordem do arquivo — o que sugere o cenário
  (a). Mas pathID não é prova de ordem de `Start`.
- **O que resolveria:** um log ao vivo com timestamps de
  `Start`/`SpawnLens` (não executável aqui, regra A16) ou as
  configurações de Script Execution Order do projeto (não
  estão no pacote). Novo desconhecido: **A70**.
- Mesmo no cenário (b), o usuário não usa o app sem passar o
  portão: a tela principal só volta com
  `DisplaySpecificScreen(5)`, que só acontece após a
  validação. O portão controla o acesso; o núcleo não lê a
  licença.

#### 6. O que isso significa para a ideia do Silvio (o ponto antes do pagamento)

- O mapa mostra o ponto: a camada de pagamento é uma **troca
  de telas por cima do núcleo** — ela não está dentro do
  pipeline. O núcleo é montado com tecnologia aberta (o
  plugin MediaPipe para Unity, os 3 modelos públicos do
  Google, o Unity, o FFmpeg/RockVR) + o código do próprio app
  dele (`AICONTACTManager`, `Iris`/`Sclera`/`Glint`/`EyeLiner`,
  `MainScreenHandler`, os handlers de tela).
- Uma coisa precisa ficar registrada com clareza: o fato de o
  pagamento ter sido colocado depois **não muda a licença do
  código dele** — o app dele é dele (EULA: licença pessoal,
  não comercial; não há licença aberta no app dele). O que
  qualquer um pode usar livremente são as **tecnologias
  abertas** (cada uma com a sua licença) e as
  **ideias/parâmetros mapeados** — que é exatamente o que o
  nosso faz: não copiamos o código dele, construímos o nosso
  a partir dos parâmetros mapeados e da tecnologia aberta.
  Mapear o ponto serve para entender onde cada coisa vive —
  não muda a licença de nada.

### A66 — Núcleo vs camada (RESOLVIDO)

**NÚCLEO — contato com os olhos (o programa em si)**

| Classe | IL | O que faz | Onde vive |
|---|---|---|---|
| `AICONTACTManager` | 34513 | O maestro: webcam, landmarks, camadas, temporização, fade, brilho, ângulo | GO 174 `'AICONTACT Manager'` (MB 2027), ativo |
| `MainScreenHandler` | 43033 | Tela principal: câmera, modos, sliders, cores, botões; chama o `SpawnLens` | GO 427 `'MainScreenScreen'` |
| `Iris` / `Sclera` / `Glint` / `EyeLiner` / `EyeMask` | 33456 / 41230 / 32942 / 31660 / 32214 | As camadas do olho AR (desenho, fade, posição) | Prefabs; instanciados pelo `SpawnLens` |
| `AnnotationPoint` / `FaceOutline` / `Filter` / `BrightnessSlider` | 38412 / 32425 / 38434 / 45223 | Pontos de anotação (9 por pálpebra), contorno do rosto, filtros 2/3/4 MP, sliders | Cena / prefabs |
| `EyeContactStates` / `FadeType` | — | Estados (Semi/No/Full) e tipos de fade | Enums |
| `Bootstrap` / `IrisTrackingSolution` / `FaceMesh` / `GraphRunner` / `Solution` | 59802 / 78903 / — / 60678 / 69138 | Plugin MediaPipe para Unity (aberto): grafo CPU, webcam, landmarks | GO 592 `'Solution'` (MB 2443/2472), nasce inativo |
| `WebCamSource` / `ImageSource` / `ImageSourceProvider` | 65350 / — / 67255 | Fonte de imagem (webcam ou arquivo) | GO 592 `'Solution'` |
| `UnityCam` / `RegisterVirtualCamera` | 48587 / 41041 | Câmera virtual DirectShow "UnityCam" + tentativa de registro (`Register.bat` ausente) | `camera` GO (327) / GO 31 |
| `ScreenRecordingManager` / `VideoCaptureCtrl` / `VideoCaptureCtrlBase` / `VideoCapture` / `AudioCapture` / `VideoMuxing` / `PathConfig` / `StringUtils` | 40208 / 57919 / 54950 / — / 53345 / 57787 / 55168 / 55884 | Gravação (tecla R, FFmpeg, mp4 + wav, mux final) | GO 84 / GO 278 `'Video Capture'` (MB 2140) |
| `UIManager` / `ApplicationScreen` / `ScreenName` / `Panel` | 40642 / — / 40868 / — | Troca de telas (o interruptor que o portão usa) | GO 297 `'UI Manager'` |

**CAMADA — só licença, pagamento, conta e trial**

| Classe | IL | O que faz |
|---|---|---|
| `PayPalSubscriptionScreenHandler` | 45246 | Tela do PayPal: `ValidateSubscription`, `CallPayPalSubscriptionAPI`, `SubscriptionTimeOver`, erros 0/1/2 |
| `FreeTrialScreenHandler` | 41753 | Tela do trial: 13 dias locais (`TRIAL_STARTING_DATE`), `freeTrialOver` (morto) |
| `InAppPurchaseScreenHandler` | 41902 | Tela IAP (ramo morto): login, restaurar, `VerifySubscriptionExpiry` (30 dias) |
| `DatabaseManager` | 38484 | Conta no servidor `snapcamera-be.invo.zone/api/user/`: Login/Register/GetUser/UpdateUser |
| `UserData` / `Response` / `LoginData` | 39908 / — / — | Dados do usuário (`email`, `subscription_date`, `terms_accepted`) e respostas JSON |
| `APIResponse` / `BillingInfo` | ~45886 / 45902 | Resposta do PayPal (`status`, `next_billing_time`) |
| `TermsAndConditionsScreenHandler` | 45995 | Tela de Termos/EULA/privacidade + aceite (portão) |
| `BuyingSubscription` | 53036 | Exemplo do Unity IAP — morto, nunca instanciado (A59) |
| `SubscriptionManager` (Unity Purchasing) | — | Só no `OnProductFetched` morto e no exemplo |

**COMPARTILHADO — serve aos dois lados**

| Classe | IL | Por quê |
|---|---|---|
| `PreferenceManager` | 39948 | PlayerPrefs: chaves da licença (`SUBSCRIPTION_ID`, `TRIAL_STARTING_DATE`, `TERMS_AND_CONDITIONS_STATUS`, `CREDENTIALS`) E das preferências do núcleo (`LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS`) — ver A68 |
| `SplashScreenHandler` | 45921 | Arranque + o portão (`DisplayNextScreen`, 2,5 s) |
| `ApplicationVersion` | 38460 | `PayPal = 0` / `InAppPurchase = 1` — escolhe qual portão existe (valor só da cena: 0) |
| `Colors` / `Loader` / `PasswordInputField` | — | UI genérica (cores, carregador, campo de senha) |

**TERCEIRO / EXEMPLO / MORTO — não é nem núcleo nem camada**

- Plugin MediaPipe completo (todos os grafos/soluções, ex.:
  `FaceDetection`, `HandTracking`, `PoseTracking`,
  `SelfieSegmentation`, `HairSegmentation`, `HolisticTracking`
  — só `IrisTracking`/`FaceMesh` são usados).
- `LeanTween` (`LT*`), `LeanAudio`, `Modal`/`ModalButton`
  (painel de debug da cena de exemplo, A58), `GUIConsole`,
  `StandaloneFileBrowser`, classes `Testing*`, `HelloWorld`,
  `CubeGenerator` etc. — bibliotecas e restos de exemplo
  embarcados no build. Total no DLL: 350 entradas de classe
  (186 públicas + 161 aninhadas + resto).

### A67 — Comparativo A4: o que o nosso (teste-02 v0.7) ainda não tem

Comparado com a v0.6 (concluída) + v0.7 (em andamento, R-C4:
gravação + fade):

| # | O que ele tem e o nosso não | Para o nosso |
|---|---|---|
| 1 | Gravação da sessão (A61) | Em andamento na v0.7. Nota da A64: o áudio dele é silêncio — gravar só vídeo equivale ao resultado efetivo dele. |
| 2 | Fade de 0,5 s (A60/A62) | Em andamento na v0.7. |
| 3 | Cor da íris / lentes 1–4 (`LENS_NUMBER`, padrão 1; 4 `irisButtonRings`; `OnIrisButtonClick`) — marrom/verde/azul/cinza | [N] v0.8 — trocar a cor da íris como opção (o nosso hoje mantém a cor real). |
| 4 | Tela dividida (real vs AR lado a lado, `splitScreenToggle`) | [N] v0.8 — prévia dividida no nosso. |
| 5 | Modo arquivo de vídeo (`Mode()`/`SetMode()`: webcam ou vídeo pré-gravado com o efeito) | [N] v0.8 — modo arquivo de vídeo ao vivo (o nosso hoje só usa vídeo nos testes, fora do ao vivo). |
| 6 | Mensagem "centralize o rosto" (`Face Center Message`, `distanceBuffer = 15`) | [N] v0.8 — aviso na tela quando o rosto sai do centro (o nosso tem a trava, mas sem mensagem). |
| 7 | Botões de câmera na tela (`WebCamTexture.devices` → botões; `OnCameraButtonClick`) | [N] v0.8 (pequeno) — botões de câmera na janela de controle (o nosso já tem `--camera N` na linha de comando). |
| 8 | Expandir ao olhar para baixo (`expandEyes`, `lookingDownwardTracking` GOs 602–605) | [N] v0.8 — expandir o olho ao olhar para baixo (pegar o parâmetro dele). |
| 9 | Painel de debug `ModalButton`, IAP/loja, PayPal/conta/trial | NÃO FAZER — resto de exemplo, ramo morto e licença (nada disso existe no nosso, que é gratuito). |

## §2. Detalhamento novo (A68–A69)

### A68 — `PreferenceManager`: as 8 chaves locais (tudo em PlayerPrefs)

Toda a memória local do app passa por aqui (IL, linha 39948).
PlayerPrefs é armazenamento local do Unity (no Windows, no
registro do usuário — docs do Unity); nenhuma chave é cifrada.

| Chave | Padrão | Quem lê/escreve |
|---|---|---|
| `CREDENTIALS` | `LoginData` vazio serializado em JSON | Login automático da tela IAP (`InAppPurchaseScreenHandler.Start`) |
| `TRIAL_STARTING_DATE` | nulo | Trial (`FreeTrialScreenHandler.Start`) |
| `SUBSCRIPTION_ID` | nulo | O portão (`DisplayNextScreen`, trial, PayPal) |
| `TERMS_AND_CONDITIONS_STATUS` | `"Not Accepted"` | O portão (após validar no PayPal ou no IAP) |
| `LENS_NUMBER` | 1 | Cor da íris (lentes 1–4) |
| `IRIS_COLOR_BRIGHTNESS` | 0,5 | Slider de brilho da íris |
| `SCLERA_COLOR_BRIGHTNESS` | 1,0 | Slider de brilho da esclera |
| `PUPIL_COLOR_BRIGHTNESS` | 0,5 | Slider de brilho da pupila |

Ou seja: a licença vive em 4 chaves de texto claro; as
preferências do núcleo, em outras 4. Nada aqui é verificado
contra servidor na abertura — só o `SUBSCRIPTION_ID` é
revalidado no PayPal quando existe.

### A69 — 5 esquisitices do portão (quirks, todos com evidência)

1. **`freeTrialOver` é escrito e nunca lido.** Setado no
   `FreeTrialScreenHandler.Start` (IL, linhas 41845/41850);
   grep por leitores no IL inteiro = **zero**. O fim do trial
   não bloqueia nada por si só — o que manda é a troca de
   telas.
2. **O retry dos Termos grava `subscription_date = "True"`.**
   `OnUpdateTermsAcceptedDataComplete` (IL, linha 46224): se
   o `UpdateUser` falha, re-tenta com um `UserData` novo cujo
   `subscription_date` é `bool.ToString()` de `true` — a
   string literal `"True"` como data de assinatura.
3. **`SubscriptionTimeOver` tem o nome invertido.** Devolve
   `true` quando a assinatura **ainda vale**
   (`next_billing_time` no futuro) e `false` quando venceu —
   o contrário do que o nome diz (IL, linha ~45540).
4. **`ValidateSubscription` só dispara com Enter.** Só há um
   chamador (o `Update` do PayPal screen, tecla `Return`
   0x0d); nenhum botão da tela chama a validação.
5. **PayPal offline = silêncio; `GetUser` sem resposta =
   retry infinito.** `WebException` sem resposta não mostra
   erro nem muda de tela (o app fica na tela do PayPal);
   `OnGetUserComplete` com pedido falho chama `GetUser` de
   novo com o mesmo callback, sem limite visível.

## §3. Correções à A3

| # | Correção |
|---|---|
| C-A10 | A61: "nenhum `File.Delete` foi achado no código RockVR" — **ERRADO**. Há exatamente dois `File.Delete` no `Assembly-CSharp.dll` inteiro: `AudioCapture.Cleanup` (IL, linha 53440) e `VideoCapture.Cleanup` (IL, linha 56214). E eles são chamados: `VideoCaptureCtrl.VideoMergeThreadFunction` chama `VideoCaptureCtrl.Cleanup()` logo após o mux (IL, linha 58515), que apaga os dois intermediários (o vídeo, se `mode != 1` e o arquivo existir; o wav, se existir). **Correção: os intermediários NÃO ficam — são apagados após o mux.** O que fica é só o mp4 final (caminho guardado em `PathConfig.lastVideoFile`). A mesma correção vale para a linha da A61 na lista de prioridades ("intermediários ficam"). |

## §4. O que ficou — para a Rodada A5

| Item | O que falta |
|---|---|
| A70 | A ordem exata de `Start` entre `UIManager` e `MainScreenHandler` — o `SpawnLens` começa na carga da cena ou só após o portão? Resolveria: um log ao vivo com timestamps (não executável aqui, regra A16) ou as configurações de Script Execution Order do projeto (não estão no pacote). |

## §5. Evidências

- `~/workspace/icontact/rodadaA2/Assembly-CSharp.il` —
  referências: `SplashScreenHandler` (45921),
  `PayPalSubscriptionScreenHandler` (45246),
  `ValidateSubscription` (45314),
  `<CallPayPalSubscriptionAPI>d__14.MoveNext` (~45600),
  `SubscriptionTimeOver` (~45540), `FreeTrialScreenHandler`
  (41753), `InAppPurchaseScreenHandler` (41902),
  `VerifySubscriptionExpiry` (42240),
  `OnGetUserComplete` (42148), `OnRestoreButtonClick`
  (42486), `OnPurchaseComplete` (42552),
  `TermsAndConditionsScreenHandler` (45995),
  `DisplayMainScreen` (46182),
  `OnUpdateTermsAcceptedDataComplete` (46224),
  `MainScreenHandler` (43033), `OnEnable` (43094), `Start`
  (43106), `AICONTACTManager` (34513), `Awake`/`Setup`/`Start`
  (34660/34694/34776), `SpawnLens` (35558),
  `<SpawnLens>d__80.MoveNext` (37587), `b__80_0/1/2`
  (36639/36660/36681), `UIManager` (40642),
  `DisplaySpecificScreen` (~40739), `ScreenName` (40868),
  `PreferenceManager` (39948), `DatabaseManager` (38484),
  `AudioCapture` (53345), `OnAudioFilterRead` (~53675),
  `VideoCaptureCtrl` (57919), `VideoCaptureCtrl.Cleanup`
  (58540), `VideoMergeThreadFunction` (58430),
  `VideoCapture.Cleanup` (56196), `Bootstrap` (59802),
  `WebCamSource` (65350), `UnityCam` (48587),
  `RegisterVirtualCamera` (41041).
- `~/workspace/icontact/rodadaA4/hierarquia.py`,
  `gos.py`, `gos2.py`, `uimanager.py`, `mbs_go278.py` —
  estados dos GOs no `level0`: Solution 592 `False`,
  MainScreenScreen 427 `True`, Splash 372 / Trial 457 /
  PayPal 508 / IAP 557 / Terms 157 `False`, AICONTACT
  Manager 174 / UI Manager 297 / Database Manager 162 /
  Screen Recording Manager 84 / Video Capture 278 /
  Main Camera 327 `True`; GO 278 tem 3 MBs (2138, 2139,
  2140).
- `VideoCaptureLib_Log.txt` — 382 escritas de vídeo de
  5.702.400 B e 1053 de áudio de 8192 B.
- `~/workspace/icontact/rodadaA2/CENA_LEVEL0_NOTAS.md` —
  Bootstrap MB 2443 / GO 592, `mediaPipeSolution = (0,592)`.

## §6. Contagem

- Rodada A4: **A64, A65, A66, A67 resolvidos (4)** + **2 itens
  novos (A68–A69)** + **1 correção (C-A10)**.
- Total AICONTACT: **69 itens (A1–A69)** — 68 resolvidos
  por inteiro + 1 parcial (A4).
- Sobra 1 desconhecido (A70) para a A5.
- 8 desconhecidos do Broadcast: **inalterados**.

## §7. Próxima rodada (A5)

Alvo: A70 (ordem de `Start`) + o que a A4 deixar. Mesma
metodologia, Windows somente.
