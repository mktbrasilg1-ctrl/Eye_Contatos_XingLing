# INSPEÇÃO AICONTACT — RODADA A1
## Inventário completo do pacote Windows, técnica AR Eyes mapeada, modelos DENTRO do pacote (diferente do Broadcast), sem verificação de GPU no código, licença PayPal mapeada (sem pagar, sem ativar)

**Data:** 2026-12-05 (~02:52–03:10 -03)
**Status:** COMPLETA — 30 itens resolvidos (A1–A30), 0 correções (primeira rodada deste alvo; não há rodadas anteriores para corrigir). *(Correção C-A11, Rodada A5: o cabeçalho dizia "34 itens (A1–A34)" — errado. São 30 resolvidos, 26 por inteiro + 4 parciais (A4, A6, A14, A19), + 6 pendentes (A31–A36) no §6.)*
**Alvo:** FaceStream AICONTACT v1.0.1 para Windows (64-bit), pacote `Windows-AICONTACT-PayPal-1.zip`.
**Fonte do download:** link direto do Dropbox na homepage https://aicontact.ai/ (sem conta, sem cadastro, sem pagamento).
**Regras absolutas respeitadas:** sem instalar/rodar o programa; análise estrutural apenas; sem extrair/copiar/reutilizar/reconstruir o modelo proprietário deles; sem burlar verificação/licença; sem OTA; sem copiar código/ativos/texto do produto; sem sugerir gasto, RTX, NPU ou cartão; nada apagado; nada enviado ao GitHub. **Só Windows:** nada da versão Mac entra nesta inspeção (ordem do Silvio, ~02:53) — o pacote é Windows, o PC do Tony é Windows 10/11, o nosso programa é Windows.
**Contexto:** o Broadcast fica guardado (690 itens, Rounds 33–40, mestres e índice mantidos) e o foco muda para o AICONTACT porque ele funciona sem placa de vídeo — o caminho mais rápido e seguro para o nosso. O objetivo é usar os resultados de AMBOS para criar o nosso melhorado.

---

## 0. Verificação de abertura

- **Arquivo baixado:** `~/workspace/icontact/Windows-AICONTACT-PayPal-1.zip`, **121.826.640 bytes**, SHA256 `e0e9fb75876b279710c41cd99feec88cdb29dca01752a52ec51cc5da1e668dcd`, Zip válido.
- **Preço conhecido antes de abrir (homepage, ordem do Silvio):** teste grátis de **13 dias, $0**; assinatura mensal **$6** com renovação automática; **Lifetime Pass $60**. (A pesquisa anterior dizia 14 dias — a homepage diz 13; vale a homepage.)
- **O que já se sabia do site (pesquisa de 2026-12-05 ~02:45):** app desktop Windows 64-bit + macOS 12.3+, câmera virtual (FaceStream Virtual Camera) para Zoom/Teams/Meet; técnica "AR eyes" (redesenha os olhos para a câmera); dilatação da pupila, troca de cor do olho, sliders de brilho; **sem GPU moderna** — "quase qualquer laptop ou desktop da última década", webcam 720p+; processamento no próprio computador, vídeo nunca enviado a eles; conta obrigatória, 18+; limites: ponto ideal de movimento da cabeça, reflexo de óculos, não cobrir os olhos.

---

## 1. Inventário do pacote

### A1 — O zip externo contém UM zip interno (RESOLVIDO)
`Windows-AICONTACT-PayPal-1.zip` (121.826.640 B) contém um único arquivo: `Windows/AI Contact W_PayPal V1_0_1 B2.zip`, **121.807.754 B**, datado de 2025-10-01. O zip interno foi extraído para `~/workspace/icontact/extraido/` e removido depois da extração (o conteúdo extraído é o inventário; o zip externo original está intacto).

### A2 — O pacote extraído: 197 arquivos, 270 MB, aplicação Unity (RESOLVIDO)
`~/workspace/icontact/extraido/AI Contact/` — 197 arquivos, 270 MB. É um build **Unity 2022.3.62f1** (`globalgamemanagers` e `UnityPlayer.dll` trazem a string `2022.3.62f1`), **Mono** (não IL2CPP — existe `Assembly-CSharp.dll` com o código C# da aplicação), versão do app **1.0.1** (`globalgamemanagers`, confere com o nome do zip `V1_0_1`). Uma única cena: `Assets/Scenes/Main Scene.unity`. `app.info`: `FaceStreamCorporation` / `AICONTACT`. `boot.config`: `gfx-enable-gfx-jobs=1`, `build-guid=337f6d1f3cae41078e66ad4fcf028367`.

### A3 — Arquivos principais e hashes (RESOLVIDO)
| Arquivo | Tamanho | SHA256 (início) |
|---|---|---|
| `AICONTACT.exe` (launcher Unity) | 666.624 B | `03692b78…` |
| `UnityPlayer.dll` | 31.100.784 B | `04e79d02…` |
| `AICONTACT_Data/Managed/Assembly-CSharp.dll` (código do app) | 393.216 B | `2a29db1f…` |
| `AICONTACT_Data/Managed/Mediapipe.Runtime.dll` | 1.846.784 B | `482df745…` |
| `AICONTACT_Data/Plugins/x86_64/mediapipe_c.dll` | 12.825.600 B | `a96cea0e…` |
| `AICONTACT_Data/Plugins/x86_64/UnityCamService.dll` (câmera virtual) | 60.416 B | `5dcd5a23…` |
| `AICONTACT_Data/Plugins/x86_64/UnityWebcam.dll` | 21.504 B | `226f86cb…` |
| `AICONTACT_Data/Plugins/x86_64/VideoCaptureLib.dll` (gravação) | 279.040 B | `d8e5a1bd…` |
| `AICONTACT_Data/StreamingAssets/mediapipe` (modelos, §2) | 3.696.861 B | `ff4c92c9…` |
| `AICONTACT_Data/StreamingAssets/RockVR/FFmpeg/Windows/ffmpeg.exe` | 36.226.560 B | `c4b892aa…` |
| `AICONTACT_Data/globalgamemanagers` | 107.060 B | `0d40c0a7…` |
| `AICONTACT_Data/level0` | 453.316 B | `b556f6b3…` |
| `AICONTACT_Data/sharedassets0.assets.resS` (recursos, 81 MB) | 81.401.808 B | — |
| `AICONTACT_Data/sharedassets0.resource` (48 MB) | 48.724.657 B | — |

Hashes completos verificados com `sha256sum` durante a rodada (ver §7).

### A4 — NÃO há instalador da câmera virtual no pacote (RESOLVIDO, parcial)
Não existe `.msi`, `.exe` de setup nem driver `.sys`/`.inf` no pacote. A câmera virtual é instalada pelo próprio app via `RegisterVirtualCamera.cs` + `UnityCamService.dll` (§4). O FAQ do site confirma o fluxo no Windows: baixar, instalar o AICONTACT, abrir e assinar o teste — a câmera aparece como "FaceStream Virtual Camera". **Parcial:** onde exatamente a string do nome amigável "FaceStream Virtual Camera" vive no pacote é DESCONHECIDO — ela não aparece como literal em `Assembly-CSharp.dll`, `level0`, `globalgamemanagers` ou `resources.assets` (ver A31).

### A5 — Log de desenvolvimento deixado dentro do pacote (RESOLVIDO, incidental)
`AI Contact/VideoCaptureLib_Log.txt` (67.874 B, 2025-08-13) é um log de uma sessão de gravação na máquina do desenvolvedor. Ele revela: caminho do build `C:\Users\Shoaib Riaz\Desktop\Builds\AR Lens\`, destino das gravações `C:\Users\Shoaib Riaz\Videos\AICONTACT\Recordings\`, e o comando FFmpeg exato da gravação: vídeo `rawvideo rgb24 30 fps 1920x990 → libx264 crf 18 preset ultrafast tune zerolatency vflip` para `.mp4`, e áudio `f32le 48000 Hz estéreo` para `.wav`. Não é um defeito de segurança nosso para explorar — é só evidência do fluxo de gravação (§5).

### A6 — NÃO há `third-party-notices.txt` no pacote Windows (RESOLVIDO)
A política de privacidade do site diz que o arquivo `third-party-notices.txt` é instalado com o AICONTACT (em `AICONTACT_Data\StreamingAssets` no Windows). Ele **não está** neste zip. Ou o zip do Dropbox é um build anterior à inclusão, ou o arquivo só aparece após a instalação/ativação. DESCONHECIDO qual dos dois — registrado para a Rodada A2.

### A7 — Firebase configurado no pacote (RESOLVIDO)
`AICONTACT_Data/StreamingAssets/google-services-desktop.json` existe: projeto Firebase **`aicontact-a5219`**, 1 cliente. É a infraestrutura de conta do app (a política diz que a conta é obrigatória). Nenhuma chave foi reproduzida neste relatório.

### A8 — Unity IAP 4.11.0 + Unity Services Core 1.14.0 (RESOLVIDO)
`StreamingAssets/UnityServicesProjectConfiguration.json`: ambiente `production`, Unity Services Core 1.14.0, Unity Purchasing 4.11.0. Há DLLs de compra da Apple no build Windows (`UnityEngine.Purchasing.AppleCore/Stores`, `AppleTangle.cs`, `AppleStoreKitTestTangle.cs`) — restos do build multiplataforma, sem função no Windows.

---

## 2. A técnica dos olhos — AR Eyes, não warp

### A9 — Os modelos VÊM DENTRO do pacote (RESOLVIDO — diferença central contra o Broadcast)
`AICONTACT_Data/StreamingAssets/mediapipe` (3.696.861 B) é um bundle UnityFS (Unity 2022.3.6f1) cujo manifesto (`mediapipe.manifest`) lista exatamente 3 assets: `Assets/face_landmark.bytes`, `Assets/iris_landmark.bytes`, `Assets/face_detection_short_range.bytes`. São os **3 modelos MediaPipe TensorFlow Lite** do pipeline de face + íris, **embarcados no pacote** — o oposto do Broadcast, cujo instalador não tinha nenhum modelo (pesos só por OTA, R39 item 208). Consequência direta: o AICONTACT é autocontido — nada precisa ser baixado depois para os olhos funcionarem. **Parcial:** o tamanho em bytes de cada um dos 3 modelos dentro do bundle é DESCONHECIDO — o parse do diretório UnityFS (LZ4) não foi concluído nesta rodada (o cabeçalho foi lido: fileSize 3.696.861, blocks-info 66 B comprimidos / 91 B, flags 0x243; a descompressão do bloco falhou nas 3 tentativas). Vai para a Rodada A2 com um leitor UnityFS adequado.

### A10 — O pipeline é MediaPipe FaceMesh + IrisTracking, CPU (RESOLVIDO)
`Assembly-CSharp.dll` traz as soluções MediaPipe Unity: `FaceDetectionSolution` / `FaceDetectionGraph`, `FaceMeshSolution` / `FaceMeshGraph`, `IrisTrackingSolution` / `IrisTrackingGraph`, com configurações `FaceDetectionConfig`, `FaceMeshConfig`, `IrisTrackingConfig` (métodos `InitializeMaxNumFaces`, `InitializeRefineFaceLandmarks`, `InitializeSmoothLandmarks`). `sharedassets0.assets` contém o texto dos grafos MediaPipe: `iris_tracking_cpu.pbtxt` e `iris_tracking_gpu.pbtxt` ("MediaPipe graph that performs iris tracking on desktop with TensorFlow Lite"), com calculadoras `FaceLandmarkFrontCpu/Gpu`, `IrisLandmarksFromFaceLandmarksCpu/Gpu`, `ConcatenateNormalizedLandmarkListCalculator`, `SplitNormalizedLandmarkListVectorCalculator`. Os streams: `FACE_LANDMARKS:face_landmarks`, `LEFT_EYE_IRIS_LANDMARKS`, `RIGHT_EYE_IRIS_LANDMARKS`, `face_landmarks_with_iris`. O comentário do grafo diz: "Iris tracking currently only handles one [face]" e "Defines how many faces to detect" — **o rastreamento é de UM rosto por vez**. O grafo de CPU é o do desktop (`iris_tracking_cpu.pbtxt`); o de GPU existe no texto, mas nada no código do app indica que ele seja usado no Windows — DESCONHECIDO se o caminho GPU chega a ser ativado (Rodada A2).

### A11 — A mesma família de modelos do NOSSO programa (RESOLVIDO)
Os 3 modelos são os mesmos da família que o nosso programa usa (MediaPipe Face Landmarker, em Python): detecção de rosto de curto alcance + 468 landmarks + íris. Isso significa que a base de detecção do AICONTACT é a mesma tecnologia que já roda no nosso — a diferença está no que ele faz DEPOIS dos landmarks (§A12), não na detecção.

### A12 — Os olhos são DESENHADOS em camadas, não deformados (RESOLVIDO — a técnica)
O `AICONTACTManager.cs` e os scripts `Iris.cs`, `Sclera.cs`, `EyeLiner.cs`, `EyeMask.cs`, `Glint.cs`, `FaceOutline.cs`, `Colors.cs` montam olhos de realidade aumentada por cima dos olhos reais. Os objetos nomeados em `sharedassets0.assets` mostram a pilha de camadas: `Iris Upper Layer`, `Iris Lower Layer`, `Iris Lower Layer Shadow`, `Iris Outer Layer`, `Eye Liner`, `Eye Masking Layer`, `Masking Layer Sprite`, `Glint`, `Glint [N]`, `Glint [Y]`, `Pupil`, `Lens 1–4` (cada uma com slider), `Color Mask`, `Mask Coordinates`, `Mask SoftnessX`, `Mask SoftnessY`, `Eye Layer Points`, `Expand AR Eyes`. Ou seja: ele **redesenha** esclera + íris + pupila + brilho (glint) + delineador, alinhados aos landmarks da íris, por cima do vídeo — e não deforma os pixels do olho real como o warp da NVIDIA nem regenera o olho como o modelo generativo do Maxine. É uma terceira técnica: **overlay AR**.

### A13 — Parâmetros dos olhos (RESOLVIDO)
Métodos e campos em `Assembly-CSharp.dll`: `SetIrisColor`, `SetNewIrisColorAndBrightness`, `PickColorFromSlider`, `irisColor`; brilho por camada com sliders — `SetIrisBrightness`, `SetPupilBrightness`, `SetScleraBrightness`, `SetUnderLinerBrightness`, `OnIrisBrightnessSliderValueChange`, `OnPupilBrightnessSliderValueChange`, `OnScleraBrightnessSliderValueChange`, `irisBrightnessSlider`, `pupilBrightnessSlider`, `scleraBrightnessSlider`, `get/set_IrisColorBrightness`, `get/set_PupilColorBrightness`, `get/set_ScleraColorBrightness`, `autoBrightness`, `AdjustBrightness`, `CalculateLightIntensityCoroutine`; dilatação da pupila — `PupilDilation` (corrotina `<PupilDilation>d__85`), `dilationSpeed`, `Pupil Dilation`; temporização do contato — `EyeContactTiming` (corrotina `<EyeContactTiming>d__87`), `EyeContactStates`, `FullEyeContact`, `CameraEyeContact`; lentes — `SpawnLens`, `Lens 1–4` + sliders; `SetNonFilterImage`. As cores de íris oferecidas no site: marrom, verde, azul, cinza.

### A14 — Limites de movimento da cabeça (RESOLVIDO, parcial)
O FAQ do site diz: há um "ponto ideal" de movimento — virar demais a cabeça para os lados/cima/baixo "obviamente torna impossível fazer contato visual realista, e o efeito será arruinado"; a webcam não pode ficar acima das sobrancelhas nem abaixo do queixo; não cobrir os olhos nem esfregar os olhos (o software procura os olhos que sumiram e gera glitches). No código, nenhum limite numérico de ângulo foi encontrado nas strings — **o valor em graus é DESCONHECIDO** (não há equivalente ao `trava_geral` 20°/35° do nosso nem aos 15°/25°/30° do perfil NIM do Broadcast). Rodada A2.

### A15 — O que a técnica AR Eyes NÃO faz (RESOLVIDO)
Não há no pacote nenhum modelo generativo, nenhum warp de fluxo óptico e nenhuma rede de "gaze redirection" — os únicos modelos são os 3 do MediaPipe (§A9). A "correção" do olhar é geométrica + desenho: posicionar as camadas do olho AR sobre os landmarks da íris. Isso explica por que roda em CPU de qualquer PC: o trabalho pesado é só a detecção MediaPipe (a mesma que o nosso já roda), e o resto é desenho 2D no Unity.

---

## 3. Requisitos e travas — licença PayPal, sem verificação de GPU

### A16 — NÃO há verificação de hardware/GPU no código do app (RESOLVIDO)
Varredura de `Assembly-CSharp.dll`: nenhuma string de verificação de GPU, marca de placa, "RTX", "Tensor", "CUDA" ou bloqueio por hardware. As únicas referências a hardware são do próprio motor Unity (`supportsComputeShaders`, `OpenGLES`) e as constantes de resolução `_1280x720` e `_1920x1080`. **Não existe o equivalente ao `isTensorCoreGPU()` do Broadcast** — o app não recusa rodar por falta de placa. É por isso que o site pode prometer "quase qualquer computador da última década".

### A17 — Requisitos declarados (site + pacote) (RESOLVIDO)
Windows 64-bit (x64) Intel ou AMD, Windows 11 recomendado (o FAQ antigo dizia "Windows 2015 e mais novos"); webcam 720p ou superior (1080p recomendado); luz ambiente boa. Nenhum requisito de RAM, CPU ou GPU está no pacote — o FAQ não cita números. O PC do Tony (Xeon E5-2630 v3, 16 GB, RX 580, Windows 10/11, webcam USB) atende tudo o que é declarado.

### A18 — Licença por assinatura PayPal, com trial (RESOLVIDO)
`Assembly-CSharp.dll` traz `PayPalSubscriptionScreenHandler.cs` (`CallPayPalSubscriptionAPI`, `OnPayPalAccountButtonClick`, `OnSubscribeButtonClick`, `OnUpdateSubscriptionDataComplete`), `FreeTrialScreenHandler.cs` (`freeTrialOver`), `InAppPurchaseScreenHandler.cs` (`InitiatePurchase`, `ProcessPurchase`, `OnPurchaseComplete`, `OnPurchaseFailed`, `BuySubscription`, `Buy Subscription`), `SubscriptionManager`, e os campos `subscriptionId`, `subscriptionProductId`, `subscriptionURL`, `subscription_date`, `subscriptionBuyingDate`, `subscriptionDueDataAndTime`, `TrialStartingDate`, `isSubscribed`, `ValidateSubscription`, `VerifySubscriptionExpiry`, `SubscriptionTimeOver`, `getExpireDate`. A URL de checkout do PayPal está em `level0`/`globalgamemanagers`: `https://www.paypal.com/webapps/billing/plans/subscribe`. **Nada foi pago, nenhuma conta criada, nada ativado** — só o mapeamento.

### A19 — Conta de usuário com servidor próprio (RESOLVIDO, parcial)
`DatabaseManager.cs` tem as corrotinas `LoginCouroutine`, `RegisterUserCouroutine`, `GetUserCouroutine`, `UpdateUserCouroutine` (campos `email`, `emailInputFieldSignIn/SignUp`, `confirmPasswordInputFieldSignUp`, `PasswordInputField`, `LoginData`, `OnGetUserComplete`), e o app usa `HttpWebRequest`/`DownloadHandler` (`AICONTACTManager` e `DatabaseManager`). O domínio do servidor de contas aparece em `level0`/`globalgamemanagers`: **`http://FaceStreamconnect.com`** (sem "s" — http, não https). **Parcial:** as rotas/endpoints exatos (login, registro, validação) não aparecem como literais no código — DESCONHECIDO (provavelmente montados em tempo de execução ou no Firebase, projeto `aicontact-a5219`). Também há `Mono.Data.Sqlite.dll` no pacote — possível cache local de usuário. Rodada A2.

### A20 — EULA: licença pessoal, não comercial (RESOLVIDO)
O texto da EULA da FaceStream está embutido em `level0`/`globalgamemanagers`: licença "non-exclusive, non-transferable, non-sublicensed, **non-commercial and personal**" — proibido uso comercial sem licença deles. A EULA cita os outros produtos da empresa: **AICONTACT, FixRBF, GOATiate, GOOFme**. Links legais no pacote: `https://www.FaceStreamAI.com/legal`, `https://FaceStreamAI.com/legal/FaceStreamPrivacyPolicy`.

### A21 — Telemetria do Unity, não deles (RESOLVIDO)
Os únicos endpoints de rede encontrados no pacote, além do PayPal e do `FaceStreamconnect.com`, são os do Unity Cloud (`api.uca.cloud.unity3d.com/v1/events`, `cdp.cloud.unity3d.com/v1/events`, `config.uca.cloud.unity3d.com`, `perf-events.cloud.unity3d.com`, `dashboard.unity3d.com`) — telemetria/análise do motor Unity, padrão de qualquer build Unity. Nenhum endpoint de envio de vídeo foi encontrado — coerente com a política de privacidade ("a análise da câmera roda inteiramente no seu próprio computador; vídeo e imagens nunca são enviados para nós").

### A22 — Sem mecanismo de auto-atualização no app (RESOLVIDO)
Nenhum código de verificação de atualização ou download de atualização no `Assembly-CSharp.dll` (só `UpdateUser` do DatabaseManager — registro de usuário — e `ApplicationVersion`/`appVersion`). O app não baixa nada por conta própria depois de instalado, além das chamadas de conta/assinatura.

---

## 4. Câmera virtual — DirectShow "UnityCam"

### A23 — A câmera virtual é um filtro DirectShow COM chamado UnityCam (RESOLVIDO)
`UnityCamService.dll` (60.416 B) é internamente `UnityCaptureService.dll`: exporta `DllMain`, `DllCanUnloadNow`, `DllGetClassObject`, `DllRegisterServer`, `DllUnregisterServer` — o padrão de um **filtro de origem DirectShow registrado via COM** (mesma classe de mecanismo da OBS Virtual Camera). Strings UTF-16 no DLL: `UnityCam`, `UnityCam_Read`, `UnityCam_Write`, `UnityCam_Data`, `Source`, `Stream`, `InprocServer32`, `CLSID\%ls`, `ThreadingModel`, formatos `RGB 24`, `RGB 32`, `ARGB VGA`, `RGB 565/555`, `yOverlay`. O app registra a câmera por `RegisterVirtualCamera.cs`.

### A24 — O caminho do quadro até a câmera virtual (RESOLVIDO)
`UnityWebcam.dll` (21.504 B, namespace `mray`): `CreateTextureWrapper`, `DeleteTextureWrapper`, `SendTexture`, `UnityPluginLoad/Unload`, `UnityRenderEvent`, `UnitySetGraphicsDevice`, `SendImage` — ele empurra a textura renderizada do Unity para a câmera virtual. `VideoCaptureLib.dll` (279.040 B) tem os exports `VideoCaptureLib_*`, `AudioCaptureLib_*`, `ExtractFrameLib_*`, `MuxingLib_*`, `VideoStreamingLib_*` (Get/Clean/WriteFrame/Muxing) — captura, muxagem e streaming de vídeo/áudio; o FFmpeg embutido faz a gravação (§A5). O fluxo é: webcam (Unity `WebCamTexture` via `WebCamSource.cs`) → MediaPipe → render Unity com os olhos AR → `UnityWebcam`/`UnityCam` → DirectShow → Zoom/Teams/Meet.

### A25 — Gravação embutida com FFmpeg (RESOLVIDO)
`StreamingAssets/RockVR/FFmpeg/Windows/ffmpeg.exe` (36.226.560 B) + `Spatial Media Metadata Injector.exe` (7.412.100 B, RockVR) + `ScreenRecordingManager.cs`. A gravação é 1920x990 a 30 fps, H.264 CRF 18, preset ultrafast, tune zerolatency, com áudio WAV 48 kHz estéreo (§A5). Isso é funcionalidade do app (gravar a chamada com os olhos AR), não do pipeline de contato visual.

---

## 5. Comparação com o Broadcast — e o que serve para o nosso

### A26 — Tabela comparativa (RESOLVIDO)

| Ponto | NVIDIA Broadcast 2.3.0 | FaceStream AICONTACT 1.0.1 | O nosso (v0.4, 2026-12-05) |
|---|---|---|---|
| Técnica dos olhos | Warp/generativo (Maxine GazeWarp, 15 parâmetros, rede neural) | **Overlay AR**: desenha esclera/íris/pupila/glint sobre os landmarks | Warp ONNX + modo Geometric |
| Modelos | **NÃO vêm no instalador** — só por OTA (R39 item 208) | **Vêm no pacote** — 3 modelos MediaPipe TFLite (3,7 MB) | warp.onnx local + MediaPipe |
| Detecção | FaceDetect/FaceTrack próprios (NvAR) | MediaPipe (FaceDetection + FaceMesh 468 + Iris) | MediaPipe Face Landmarker |
| Motor | GPU RTX (Tensor Cores) + verificação `isTensorCoreGPU()` | **CPU** — sem verificação de GPU no código | **CPU** (Xeon) |
| Verificação de hardware | Sim — trava RTX (P5 do roteiro de foco) | **Não** — roda em qualquer PC da última década | Não |
| Câmera virtual | Própria (NvBroadcast, driver) | DirectShow COM "UnityCam" | OBS Virtual Camera (pyvirtualcam) |
| Tempo por quadro | Dentro do orçamento (GPU) | DESCONHECIDO (sem teste ao vivo) | **15–20 ms** (v0.4, alvo <33 ms atingido) |
| Licença | Grátis com RTX | Trial 13 dias $0, depois $6/mês ou $60 vitalício (PayPal) | Nossa, livre |
| Offline | Funciona offline depois do OTA | Autocontido — modelos no pacote | Totalmente offline |
| Limite de cabeça | Pose 6DOF completa | "Ponto ideal" — virar demais arruína o efeito (sem nº em graus) | Trava 20°/35° |
| Oclusão | DetectClosure (nunca acionado) | Sem número interno; o efeito quebra se cobrir os olhos | E4: dois sinais, 0 falsos disparos (v0.4) |

### A27 — O que o AICONTACT responde que o Broadcast não respondia (RESOLVIDO)
1. **Dá para fazer contato visual em CPU, sem GPU** — provado por um produto real no mercado, com a mesma família de modelos que o nosso usa. A pergunta P5 do roteiro de foco (a trava RTX é necessidade técnica ou bloqueio?) ganha a resposta: **bloqueio** — a mesma função existe em CPU num produto concorrente.
2. **Os modelos podem vir no pacote** — a pergunta F1 do roteiro (os pesos estão no instalador?) tem agora as duas respostas: no Broadcast, não; no AICONTACT, sim. O nosso já faz assim (warp.onnx local).
3. **Existe uma terceira técnica** — além do warp (NVIDIA) e do generativo (Maxine), o overlay AR: desenhar os olhos. É mais barato em CPU que o warp e não deforma nada — mas depende de desenhar bem (o site admite que 80% não notam; 20% notam).
4. **A câmera virtual pode ser um filtro DirectShow simples** — o "UnityCam" mostra que não precisa de driver complexo: um filtro COM registrado + envio de textura resolve. O nosso já usa o mesmo mecanismo (OBS Virtual Camera).

### A28 — O que do AICONTACT serve para o nosso (RESOLVIDO)
- **A prova de conceito CPU** — o ponto mais importante: valida o motor CPU do nosso.
- **A ideia do overlay AR como plano B** — se o warp falhar em algum caso (perfil de lado, óculos), desenhar a íris sobre os landmarks é uma alternativa mais leve que já existe no mercado. Não é para copiar o desenho deles — é para saber que o caminho existe.
- **Os 3 modelos MediaPipe no pacote** — o nosso já usa a mesma família; nada a mudar, só a confirmação de que a escolha estava certa.
- **Os sliders de brilho por camada** — o nosso não tem ajuste de brilho do olho; a ideia (ajustar íris/pupila/esclera à luz ambiente) é um item para a lista de prioridades (v0.5).
- **A temporização do contato (EyeContactTiming)** — eles fazem e desfazem o contato em vez de olhar fixo ("olhar de psicopata", nas palavras do FAQ deles). O nosso liga/desliga em 150 ms (E6, curva em S na v0.4) — a ideia de temporizar o contato é um item para a lista.

### A29 — O que o AICONTACT NÃO resolve para nós (RESOLVIDO)
- A qualidade do overlay AR é pior que a do warp/generativo (o próprio site admite os 20% que notam e o limite de movimento da cabeça). Não é um substituto do nosso warp — é um plano B.
- A latência dele é DESCONHECIDA (sem teste ao vivo aqui; o teste ao vivo no PC do Tony é E7, fim da fila por A16).
- É um produto pago com conta e assinatura — não podemos usar o programa dele no nosso, só aprender com a técnica.

### A30 — O Broadcast continua valendo (RESOLVIDO)
Nada do AICONTACT invalida os 690 itens do Broadcast. O mapa do Broadcast (a cadeia FaceDetect → FaceTrack → GazeWarp, os 15 parâmetros, o QualityLevel 21, o fps 30/60, o ligador de grafo) continua sendo a referência de qualidade máxima. O AICONTACT entra como a referência de **custo mínimo em CPU**. O nosso melhorado usa os dois: a qualidade do mapa do Broadcast + a prova de CPU do AICONTACT.

---

## 6. O que ficou para a Rodada A2

- **A31** — Onde vive a string do nome amigável "FaceStream Virtual Camera" (não está em `Assembly-CSharp.dll`, `level0`, `globalgamemanagers` nem `resources.assets`; pode estar em `sharedassets0.assets.resS` ou ser montada em tempo de execução).
- **A32** — Tamanho em bytes de cada um dos 3 modelos MediaPipe dentro do bundle UnityFS (`face_landmark`, `iris_landmark`, `face_detection_short_range`) — precisa de um leitor UnityFS (o parse LZ4 do blocks-info falhou).
- **A33** — Endpoints exatos do servidor de contas (`FaceStreamconnect.com` — rotas de login/registro/validação) e onde a expiração da assinatura é verificada (local com `ValidateSubscription`/`VerifySubscriptionExpiry` ou no servidor).
- **A34** — Se o grafo MediaPipe de GPU (`iris_tracking_gpu.pbtxt`) chega a ser usado no Windows, ou se só o de CPU roda; e o limite de ângulo da cabeça em graus, se existir no código (não apareceu nas strings).
- **A35** — Por que o `third-party-notices.txt` (prometido na política de privacidade) não está no pacote Windows.
- **A36** — `getExpireDate` / `subscriptionDueDataAndTime`: como o trial de 13 dias é contado (data de início local vs servidor) — sem ativar nada, só pelo código.

**8 desconhecidos do Broadcast:** inalterados (3 resolvidos, 5 parciais, 0 desconhecidos) — nenhum item desta rodada toca neles; o AICONTACT é um alvo separado, com seus próprios DESCONHECIDOS listados acima (A31–A36).

---

## 7. Evidência e arquivos

- Pacote: `~/workspace/icontact/Windows-AICONTACT-PayPal-1.zip` (SHA256 `e0e9fb75…`, 121.826.640 B).
- Extraído: `~/workspace/icontact/extraido/AI Contact/` (197 arquivos, 270 MB).
- Ferramentas: `unzip`, `strings` (ASCII e UTF-16), `objdump -p` (exports PE), `python3` (parse do cabeçalho UnityFS, hashes).
- Hashes SHA256 verificados nesta rodada: AICONTACT.exe `03692b78…`, UnityPlayer.dll `04e79d02…`, Assembly-CSharp.dll `2a29db1f…`, Mediapipe.Runtime.dll `482df745…`, mediapipe_c.dll `a96cea0e…`, UnityCamService.dll `5dcd5a23…`, UnityWebcam.dll `226f86cb…`, VideoCaptureLib.dll `d8e5a1bd…`, mediapipe `ff4c92c9…`, ffmpeg.exe `c4b892aa…`, globalgamemanagers `0d40c0a7…`, level0 `b556f6b3…`.
- Este relatório: `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md`.
