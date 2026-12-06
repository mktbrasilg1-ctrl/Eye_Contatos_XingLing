# ÍNDICE — Itens resolvidos da inspeção AICONTACT (FaceStream)

Pasta organizada igual à do Broadcast: tudo que foi coletado e
achado está aqui, com índice, para criar o nosso. A base dele é a
mesma tecnologia que a nossa (MediaPipe), então ficou fácil
identificar como ele fez, o que ele fez e quais foram os parâmetros
dele — para fazer o nosso e melhorar o nosso.

## 0. Total consolidado (atualizado a cada rodada)

- **Rodada A1 (2026-12-05): 30 itens resolvidos (A1–A30)** (26
  por inteiro + 4 parciais: A4, A6, A14, A19); + 6 pendentes
  (A31–A36). (Correção C-A11: o cabeçalho da A1 dizia "34 itens
  (A1–A34)" — errado; 30 + 6 = 36 numerados, não 34.)
- **Rodada A2 (2026-12-05): A31–A36 resolvidos (5 por inteiro +
  1 parcial: A35) + 20 itens novos (A37–A56) + 8 correções
  (C-A1–C-A8).**
- **Total: 56 itens (A1–A56) — 54 por inteiro + 2 parciais
  (A4, A35).** Os parciais da A1: A14 e A19 agora inteiros; A6
  inteiro como fato (o "porquê" virou o A35); A4 segue parcial.
- **Rodada A3 (2026-12-05): A35 + A57–A61 resolvidos (6) + 2
  itens novos (A62–A63) + 1 correção (C-A9).**
- **Total: 63 itens (A1–A63) — 62 por inteiro + 1 parcial
  (A4).** A35 saiu da lista de parciais; só o A4 segue parcial.
- **Rodada A4 (2026-12-05): A64–A67 resolvidos (4) + 2 itens
  novos (A68–A69) + 1 correção (C-A10).**
- **Total: 69 itens (A1–A69) — 68 por inteiro + 1 parcial
  (A4).**
- **Rodada A5 (2026-12-05): A70, A71, A72 resolvidos (3) + 3
  itens novos (A73–A75) + 5 correções (C-A11–C-A15).**
- **Total: 75 itens (A1–A75) — 74 por inteiro + 1 parcial
  (A4).**
- **DESCONHECIDOS do AICONTACT: 0.** A inspeção fecha aqui no
  que o pacote permite determinar; reabre-se a A6 só se o
  programa dele mudar ou o Silvio pedir outro alvo.
- Os 8 desconhecidos do Broadcast estão **inalterados** (3
  resolvidos, 5 parciais, 0 desconhecidos) — alvo separado.

## 1. Itens resolvidos — Rodada A1

### Inventário do pacote
| Item | O que foi resolvido |
|---|---|
| A1 | O zip externo contém UM zip interno (`AI Contact W_PayPal V1_0_1 B2.zip`, 121.807.754 B, 2025-10-01) |
| A2 | Pacote extraído: 197 arquivos, 270 MB, aplicação Unity 2022.3.62f1, Mono, v1.0.1, uma cena (`Main Scene.unity`) |
| A3 | Arquivos principais e hashes: `AICONTACT.exe` (666 KB), `UnityPlayer.dll` (31 MB), `Assembly-CSharp.dll` (393 KB), `Mediapipe.Runtime.dll`, `mediapipe_c.dll` (12,8 MB), `UnityCamService.dll`, `UnityWebcam.dll`, `VideoCaptureLib.dll`, `ffmpeg.exe` (36 MB), `StreamingAssets/mediapipe` (3,7 MB) |
| A4 | NÃO há instalador da câmera virtual no pacote (parcial) |
| A5 | Log de desenvolvimento deixado no pacote (incidental): caminho do build e comando FFmpeg da gravação (1920x990 @30 fps, H.264 CRF 18) |
| A6 | NÃO há `third-party-notices.txt` no pacote Windows (prometido na política de privacidade) — o "porquê" virou o A35, resolvido na A3 |
| A7 | Firebase configurado no pacote (projeto `aicontact-a5219`) |
| A8 | Unity IAP 4.11.0 + Unity Services Core 1.14.0 |

### A técnica dos olhos — AR Eyes, não warp
| Item | O que foi resolvido |
|---|---|
| A9 | Os modelos VÊM DENTRO do pacote — diferença central contra o Broadcast (que não tinha nenhum no instalador, só OTA) |
| A10 | Pipeline MediaPipe FaceDetection + FaceMesh (468 landmarks) + IrisTracking, com grafos CPU e GPU; um rosto por vez |
| A11 | A mesma família de modelos do NOSSO programa |
| A12 | Os olhos são DESENHADOS em camadas, não deformados: esclera, íris superior/inferior, sombra, delineador, máscara, pupila, glint, lentes 1–4, alinhadas aos landmarks da íris |
| A13 | Parâmetros dos olhos: cor da íris (marrom/verde/azul/cinza), brilho por camada com sliders, dilatação da pupila (corrotina), temporização do contato (`EyeContactTiming`, `EyeContactStates`, `FullEyeContact`), `autoBrightness` |
| A14 | Limites de movimento da cabeça: "ponto ideal" no FAQ, sem número em graus no código (parcial na A1 — resolvido na A2, ver A34/A42: ±20°/±18°) |
| A15 | O que a técnica AR Eyes NÃO faz |

### Requisitos e travas
| Item | O que foi resolvido |
|---|---|
| A16 | NÃO há verificação de hardware/GPU no código — a trava RTX é bloqueio, não necessidade técnica (responde a P5) |
| A17 | Requisitos declarados: Windows 64-bit, Win 11 recomendado, webcam 720p+ — o PC do Tony atende tudo |
| A18 | Licença por assinatura PayPal, com trial: 13 dias $0, $6/mês, $60 vitalício (`PayPalSubscriptionScreenHandler`, `FreeTrialScreenHandler`, `SubscriptionManager`, `ValidateSubscription`/`VerifySubscriptionExpiry`, `getExpireDate`) |
| A19 | Conta de usuário com servidor próprio (`DatabaseManager`: Login/Register/GetUser/UpdateUser; domínio `http://FaceStreamconnect.com`, sem https — rotas exatas DESCONHECIDAS) (parcial na A1 — resolvido na A2, ver A33: `snapcamera-be.invo.zone/api/user/`) |
| A20 | EULA: licença pessoal, não comercial |
| A21 | Telemetria é só do Unity Cloud; nenhum endpoint de envio de vídeo |
| A22 | Sem mecanismo de auto-atualização no app |

### Câmera virtual — DirectShow "UnityCam"
| Item | O que foi resolvido |
|---|---|
| A23 | A câmera virtual é um filtro DirectShow COM chamado UnityCam (`UnityCamService.dll` = `UnityCaptureService.dll`, `DllRegisterServer`/`DllGetClassObject`, RGB 24/32/ARGB) |
| A24 | Caminho do quadro: webcam → MediaPipe → render Unity com olhos AR → DirectShow → Zoom/Teams/Meet |
| A25 | Gravação embutida com FFmpeg |

### Comparação com o Broadcast — e o que serve para o nosso
| Item | O que foi resolvido |
|---|---|
| A26 | Tabela comparativa (Broadcast / AICONTACT / nosso v0.4) |
| A27 | O que o AICONTACT responde que o Broadcast não respondia |
| A28 | O que do AICONTACT serve para o nosso |
| A29 | O que o AICONTACT NÃO resolve para nós |
| A30 | O Broadcast continua valendo |

## 2. Os parâmetros dele — para fazer o nosso

| Parâmetro dele | Valor | Onde usar no nosso |
|---|---|---|
| Modelos | 3 MediaPipe TFLite no pacote: `face_detection_short_range` 222.634 B, `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B | Mesma família pública que já usamos (`face_landmarker.task`) |
| Landmarks | 468 (FaceMesh) + íris | Nosso Face Landmarker já usa 468 |
| Técnica | Overlay AR em camadas, não warp | Teste-02 (v0.5): overlay como alternativa/plano B |
| Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa | Confirma: nosso CPU está certo |
| Brilho | Sliders manuais por camada (íris, esclera, pupila); `autoBrightness` é só aviso de pouca luz (média < 0,5, 5 s iniciais) | Teste-02: `brilho_iris/pupila/esclera` + `brilho_auto` |
| Pupila | Dilatação por corrotina: escala 0,5–1,2, passo 0,01/0,1 s, limites aleatórios | v0.6 [x] |
| Temporização | `EyeContactTiming`: contato 5–10 s / pausa 3–5 s, aleatório | v0.6 [x] — ciclo real 5–10 s / 3–5 s |
| Ângulo da cabeça | Rolagem ±20° (volta ±18°); centro: landmark 195, distância 15; olho aberto 90°/85° | v0.6 [x] — rolagem ±20° com compensação |
| Posição da íris | Ponto médio das pálpebras + offsets (x−3)/(y−3); `xAxisOffset = ângulo × 0,25`; `yAxisOffset` 8/9/11 por terço da tela | v0.6 [x] — ângulo × 0,25; 8/9/11 |
| Olho | 9 landmarks por pálpebra (A47) | v0.6 [x] — máscara de 9 pontos |
| Filtros | Low 2 MP / Medium 3 MP / High 4 MP | v0.6 [x] — `--resolucao baixa/media/alta` |
| Trial/licença | Trial local 13 dias (PlayerPrefs); PayPal verificado no `api.paypal.com`, expiração local | O nosso é totalmente gratuito — sem trial, sem conta, sem servidor |
| Ponto do pagamento | Portão = troca de telas (`DisplayNextScreen`, 2,5 s); só a tela 5 liga o núcleo (`SpawnLens` → `Solution.SetActive(true)`); o núcleo nunca lê a licença | O nosso não tem portão — liga direto |
| Chaves locais | 8 PlayerPrefs: `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`, `LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` (0,5/1,0/0,5) | Preferências do nosso: `config.json` (nossas chaves) |
| Áudio da gravação | O `.wav` é o que o `AudioListener` ouve = silêncio (sem microfone) | Gravação do nosso pode ser só vídeo |
| Câmera virtual | Filtro DirectShow "UnityCam" (registro via `Register.bat` ausente neste zip) | Nosso usa OBS Virtual Camera (equivalente) |
| Motor | CPU, sem trava | Nosso: CPU Xeon, 7,3–13,4 ms/quadro no harness (v0.9); p90 fim a fim 32–36 ms |
| Fade das camadas | Alfa linear, passo 0,2/0,1 s, 0,5 s total; fechar o olho some na hora, perder o alinhamento some devagar | v0.7 [x] — fade 0,5 s |
| Gravação | Tecla R; tela do app 1920x990 @30 COM o efeito; mp4 (H.264 CRF 18) + wav separado; `%USERPROFILE%\Videos\AICONTACT\Recordings\`; nome data-hora + 5 aleatórios; mux final | v0.7 [x] — gravação da sessão |
| Debug | 5 botões `ModalButton` (painel de exemplo do MediaPipe, vivo no app) | NÃO copiar — resto de exemplo (A58/A63) |

## 1b. Itens resolvidos — Rodada A2

### Os 6 desconhecidos

| Item | O que foi resolvido |
|---|---|
| A31 | "FaceStream Virtual Camera" NÃO EXISTE no pacote (varredura byte a byte, 0 arquivos); a câmera é "UnityCam" em tudo; o nome do site é marketing. Bônus: o `Register.bat` não existe — o registro não roda neste zip. |
| A32 | `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B (total 3.975.097 B). |
| A33 | Backend `https://snapcamera-be.invo.zone/api/user/` (4 endpoints: GET `{email}`, POST `login`/`register`, PATCH `update`); PayPal `api.paypal.com/v1/billing/subscriptions/{id}`; expiração verificada LOCAL (30 dias / `next_billing_time` vs relógio do PC). `FaceStreamconnect.com` só na EULA; Firebase é resto. |
| A34 | Grafo de GPU nunca usado no Windows (cena em CPU, `Bootstrap._preferableInferenceMode = 1`); rolagem ±20° (volta ±18°); centro `distanceBuffer = 15` (landmark 195); olho aberto 90°/85°. |
| A35 | PARCIAL — arquivo ausente e sem referência no pacote; motivo exato DESCONHECIDO. (→ resolvido na A3, ver §1c.) |
| A36 | Trial contado localmente: `TRIAL_STARTING_DATE` no PlayerPrefs, restantes = 13 − dias; sem servidor. |

### Detalhamento (A37–A56)

| Item | O que foi resolvido |
|---|---|
| A37 | Dilatação da pupila: escala 0,5–1,2, passo 0,01/0,1 s, limites aleatórios |
| A38 | autoBrightness = aviso de pouca luz (média (r+g+b)/3 < 0,5, só 5 s); não ajusta brilho |
| A39 | `EyeContactTiming`: contato 5–10 s / pausa 3–5 s, aleatório |
| A40 | `CameraEyeContact`: Semi = ciclo, No = segue a íris, Full = trava na câmera |
| A41 | Pipeline de render em camadas (`Iris.ScaleAndPosition`, offsets, `ToggleIris`/`FadeFilter`) |
| A42 | Ângulo de rolagem: landmarks 4/168, `Atan2 × 57,29578 + 90`, ±20°/±18°, `xAxisOffset = ângulo × 0,25` |
| A43 | Olho aberto: `Quaternion.Angle − 80`; fecha > 90°, reabre < 85° (landmarks 190/133/159) |
| A44 | Centro do rosto: landmark 195 vs centro, `distanceBuffer = 15` |
| A45 | `yAxisOffset` 8/9/11 por terço da tela; `expandEyes` ao olhar para baixo com contato ligado |
| A46 | Filtros Low 2 MP / Medium 3 MP / High 4 MP |
| A47 | Pontos de anotação: 9 por pálpebra por olho (índices FaceMesh) |
| A48 | Valores de cena: `dilationSpeed` 0,01, `fadeSpeed` 0,2, `threshold` 0,075 (morto), `straightFaceBuffer` 2,25 (morto) |
| A49 | `Register.bat` ausente — registro da câmera morto neste zip |
| A50 | Validação PayPal: código 14 caracteres com "-", `api.paypal.com`, Basic auth com segredo embutido, `CANCELLED` → erro 1, vencido → erro 2 |
| A51 | Expiração sempre local: 30 dias (`VerifySubscriptionExpiry`) e `next_billing_time` (`SubscriptionTimeOver`, com folga de fuso) |
| A52 | Endpoints do `DatabaseManager` + JSON `Response`/`UserData` |
| A53 | `GpuManager.Initialize`: espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows |
| A54 | Grafos `iris_tracking_cpu/gpu/opengles` em `sharedassets0.assets`; timeout 50.000 µs |
| A55 | `'Graph Config Button'` (GO 583) sem handler no C# — provável resto (correção C-A9: TEM handler — `Button.onClick` → `ModalButton.OpenAndPause()`; ver §1c) |
| A56 | `UnityWebcam.dll`/`VideoCaptureLib.dll`; `OnCameraChanged` reinicia o MediaPipe |

## 1c. Itens resolvidos — Rodada A3

### Os 6 desconhecidos

| Item | O que foi resolvido |
|---|---|
| A35 | RESOLVIDO — `third-party-notices.txt` é entregável manual do publicador; o Unity NÃO o gera no build standalone (docs: `Third Party Notices.md` é arquivo de autoria de pacote). Este zip (build 2025-10-01, v1.0.1 B2) não o traz; o texto legal atual (2026-12-01.1, `aicontact.ai/legal`) diz que ele acompanha o programa e é publicado em `aicontact.ai/legal` — o zip é anterior à inclusão. |
| A57 | RESOLVIDO (sem valores) — `clientId`/`clientSecretKey` vivem serializados na cena (`level0`, MB 2378, GO 508 `'PayPalSubscriptionScreen'`), primeiros dois campos serializados, ambos presentes e não-vazios (valores NUNCA lidos/registrados); nenhuma atribuição em código; o Unity carrega na abertura da cena e o `CallPayPalSubscriptionAPI` monta o Basic auth com eles. |
| A58 | RESOLVIDO — o botão `'Graph Config Button'` (GO 583) TEM função: `Button.onClick` (1 chamada persistente) → `ModalButton.OpenAndPause()` no `ModalButton` do mesmo GO (MB 2493, alvo confirmado byte a byte, 464/464 B); abre o painel modal de config do grafo e pausa a solução MediaPipe. São 5 botões `ModalButton` na cena (painel de debug da cena de exemplo do MediaPipe). |
| A59 | RESOLVIDO — IAP no Windows é ramo morto: `appVersion` nunca é escrito em código (só o valor da cena: 0 = PayPal); a tela IAP existe (GO 557) e é alcançável, mas o caminho da loja não existe (`UnityPurchasing.Initialize` só na classe de exemplo `BuyingSubscription`, sem MB na cena, nunca instanciada; handler não implementa `IStoreListener`; `OnPurchaseComplete`/`OnProductFetched` nunca chamados por nenhuma loja). O que funciona na tela IAP é login/restaurar pelo `DatabaseManager` + checagem local de 30 dias. |
| A60 | RESOLVIDO — `FadeFilter` existe em 4 classes (`EyeLiner`, `Glint`, `Iris`, `Sclera`): rampa LINEAR do alfa, passo `fadeSpeed` (0,2) a cada 0,1 s — 5 passos, 0,5 s no total, RGB preservado; fade-in passa de 1,2 e fade-out de −0,2 (sem clamp); `ToggleX`: mesmo estado → volta; `Gradually` → fade; `Immediately` → alfa 0/1 na hora. |
| A61 | RESOLVIDO — gravação: tecla R com a tela principal ativa; grava a tela do app (render da câmera 1920x990 @30, COM os olhos AR); vídeo `.mp4` (H.264 CRF 18) + áudio `.wav` separado (f32le 48 kHz estéreo); destino `%USERPROFILE%\Videos\AICONTACT\Recordings\` (`GetFolderPath(MyVideos)` + `"/AICONTACT/Recordings/"` — campo chamado `myDocumentsPath`, nome enganoso); nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios, diferentes para vídeo e áudio); ao parar, `VideoMuxing` junta os dois num mp4 final com nome novo (intermediários são apagados após o mux; só o mp4 final fica — correção C-A10). |

### Detalhamento novo (A62–A63)

| Item | O que foi resolvido |
|---|---|
| A62 | `increment[]` morto (9 constantes `[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]`, nunca lido) + `lastFadeType`: fechar o olho some na hora (`Immediately`), perder o alinhamento some devagar (`Gradually`), voltar a olhar mantém o último tipo. |
| A63 | Comparativo A3 → nosso: (1) gravação da sessão [N] v0.7; (2) fade de 0,5 s no overlay [N] v0.7; (3) painel de debug `ModalButton` — NÃO FAZER (resto de exemplo); (4) `brilho_auto` aviso só + compensar rolagem — já feito na v0.6. |

### Correções à A2 (C-A9)

| # | Correção |
|---|---|
| C-A9 | A55: o botão `'Graph Config Button'` TEM handler — `Button.onClick` → `ModalButton.OpenAndPause()` (alvo confirmado byte a byte). Não é resto sem função. |

## 1d. Itens resolvidos — Rodada A4

### Os 4 alvos

| Item | O que foi resolvido |
|---|---|
| A64 | Áudio da gravação = SILÊNCIO: o `.wav` capta o que o `AudioListener` ouve; zero `Microphone` no IL inteiro; os únicos sons são cliques curtos de UI (`PlayClipAtPoint`). `AudioCapture` é componente do GO 278 `'Video Capture'`; log com 1053 escritas de áudio de 8192 B (fluxo contínuo, conteúdo silêncio). |
| A65 | **O PONTO DO PAGAMENTO**: o portão é uma troca de telas — `SplashScreenHandler.DisplayNextScreen` (2,5 s) decide a tela; só a tela principal (5) liga o núcleo. O núcleo nunca lê estado de licença (zero leituras de `SubscriptionId`/`subscription_date`/`next_billing_time` fora das classes da licença). Único acoplamento: `MainScreenHandler.Start` → `SpawnLens()` → `mediaPipeSolution.SetActive(true)` (único no IL inteiro; GO 592 `'Solution'` nasce inativo). Ressalva: a ordem de `Start` entre `UIManager` e `MainScreenHandler` não está no pacote — não dá para fechar se o `SpawnLens` começa na carga ou só após o portão (A70). O pagamento ser posterior não muda a licença do código dele (EULA: pessoal, não comercial) — o livre são as tecnologias abertas + os parâmetros mapeados. |
| A66 | Núcleo vs camada: núcleo = `AICONTACTManager`, `MainScreenHandler`, camadas do olho (`Iris`/`Sclera`/`Glint`/`EyeLiner`/`EyeMask`), plugin MediaPipe (`Bootstrap`, `IrisTrackingSolution`, `FaceMesh`, `WebCamSource`), `UnityCam`, gravação (RockVR); camada = PayPal/Trial/IAP/`DatabaseManager`/`UserData`/Termos/`BuyingSubscription`; compartilhado = `PreferenceManager` (8 chaves), `SplashScreenHandler`, `ApplicationVersion`; terceiro/exemplo/morto = LeanTween, LeanAudio, `ModalButton`, `Testing*` etc. (350 entradas de classe no DLL). |
| A67 | Comparativo A4 → nosso: gravação e fade já em andamento na v0.7; 6 itens [N] para a v0.8 (cor da íris, tela dividida, modo arquivo de vídeo, mensagem de centro, botões de câmera, expandir ao olhar para baixo); NÃO FAZER: debug `ModalButton`, IAP, PayPal/conta/trial. |

### Detalhamento novo (A68–A69)

| Item | O que foi resolvido |
|---|---|
| A68 | `PreferenceManager`: as 8 chaves do PlayerPrefs (nada cifrado) — licença: `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS` (padrão `"Not Accepted"`); núcleo: `LENS_NUMBER` (1), `IRIS_COLOR_BRIGHTNESS` (0,5), `SCLERA_COLOR_BRIGHTNESS` (1,0), `PUPIL_COLOR_BRIGHTNESS` (0,5). |
| A69 | 5 esquisitices do portão: `freeTrialOver` escrito e nunca lido; retry dos Termos grava `subscription_date = "True"`; `SubscriptionTimeOver` com o nome invertido (true = ainda vale); `ValidateSubscription` só com Enter; PayPal offline = silêncio e `GetUser` sem resposta = retry infinito. |

### Correções à A3 (C-A10)

| # | Correção |
|---|---|
| C-A10 | A61: "nenhum `File.Delete` no código RockVR" — ERRADO. Há dois (`AudioCapture.Cleanup`, IL 53440; `VideoCapture.Cleanup`, IL 56214) e o `VideoMergeThreadFunction` chama `VideoCaptureCtrl.Cleanup()` logo após o mux (IL 58515). Os intermediários NÃO ficam — são apagados após o mux; só o mp4 final fica. |

## 1e. Itens resolvidos — Rodada A5

### Os 3 alvos

| Item | O que foi resolvido |
|---|---|
| A70 | **A ordem de `Start`: RESOLVIDO — cenário (a) da A4.** O `UIManager.Start` roda antes do `MainScreenHandler.Start`; o `SpawnLens` só começa **após o portão**. Quatro ordenações do pacote apontam para o mesmo lado (arquivo `level0`: GO 297 posição #296, GO 427 posição #426; MBs: 2159 byte 391.672 antes de 2297 byte 415.952; hierarquia: `UI Manager [297] / Canvas [147] / MainScreenScreen [427]` — a tela principal é neta do UI Manager; pathID 297 < 427) e não existe mecanismo que inverta a ordem: zero `DefaultExecutionOrder` no IL, zero `Script Execution Order` em toda a árvore, `MonoManager` só com hashes + lista de scripts (sem campo de ordem). Ressalva: o manual do Unity diz que a ordem padrão não é contrato garantido entre builds/versões — o veredicto vale para este build exato (Unity 2022.3.62f1). |
| A71 | **Conferência final: FEITA.** 69 itens conferidos contra os relatórios A1–A4: numeração completa (1–69, sem pulo), sem duplicata real (A35 duas vezes de propósito), correções C-A1–C-A10 presentes, totais certos, verificações por amostragem no IL (A42, A48, A54, A68, A32). Achou 5 correções (C-A11–C-A15). |
| A72 | **Paridade: FEITA.** 6 telas + 27 recursos listados: o nosso já tem 15 (14 recursos + tela principal), 6 em andamento na v0.8, 5 faltam ([N] v0.9), 7 fora/não se aplicam (4 telas de pagamento + logout/login + botão do site + debug). |

### Detalhamento novo (A73–A75)

| Item | O que foi resolvido |
|---|---|
| A73 | Contagem regressiva de 5:00 na tela principal: `countdownTime = 300.` (construtor), `CountdownCouroutine` mostra o `countdown` (MM:SS), esconde o `cameraEyeContactButton`, e no zero chama `CameraEyeContact(1)` = NoEyeContact (Semi=0, No=1, Full=2). Iniciada no `Setup` e no fim do `SpawnLens`. [N] v0.9 (com decisão: o corte aos 5:00 vai como opção desligada por padrão). |
| A74 | Indicador de baixa resolução: `ChooseFilterQuality` liga `lowResolution` com o filtro "Low" (2 MP) e desliga com "Medium"/"High"; a corrotina de luz desliga os dois indicadores após os 5 s. [N] v0.9. |
| A75 | Contorno do rosto: `ToggleFilterOutline(bool)` + `faceOutlines` (4 GOs) + interruptor `faceOutlineToggle`; ligado por padrão no build PayPal. [N] v0.9. |

### Correções da A5 (C-A11–C-A15)

| # | Correção |
|---|---|
| C-A11 | A1: "34 itens (A1–A34)" — ERRADO. São 30 resolvidos (A1–A30), 26 inteiros + 4 parciais, + 6 pendentes (A31–A36). |
| C-A12 | Índice §1c, A61: "(intermediários ficam)" — ERRADO. Apagados após o mux (C-A10); só o mp4 final fica. |
| C-A13 | Índice §1/§1b: A14, A19, A6, A55 e A35 sem apontar para a resolução posterior — apontamentos acrescentados (histórico preservado). |
| C-A14 | Índice §2: 8 linhas com o estado do nosso parado na v0.5 — atualizadas para v0.6 [x] / v0.7 [x]. |
| C-A15 | A2, A51 item 2: o sentido do `SubscriptionTimeOver` estava invertido — retorna **verdadeiro** quando a assinatura **ainda vale** (`due − now ≥ 0`) e **falso** quando venceu; o nome está invertido (a A4 estava certa). |

### Correções à A1 (C-A1–C-A8)

| # | Correção |
|---|---|
| C-A1 | Servidor de contas não é `FaceStreamconnect.com` — é `snapcamera-be.invo.zone/api/user/` |
| C-A2 | Firebase é resto (sem DLLs, sem chamadas) |
| C-A3 | Grafos de GPU existem mas nunca são usados no Windows |
| C-A4 | `autoBrightness` não ajusta brilho — só aviso de pouca luz |
| C-A5 | Nome amigável não existe no pacote; a câmera é "UnityCam" |
| C-A6 | Ciclo real 5–10 s / 3–5 s (aleatório), não 4,0 s / 1,2 s |
| C-A7 | `Register.bat` não existe — registro não roda neste zip |
| C-A8 | Limite de cabeça agora tem números: ±20°/±18°, centro 15, olho 90°/85° |

## 3. DESCONHECIDOS

**Zero.** Todos os desconhecidos foram fechados na A5 (A70 —
ver §1e). A inspeção está completa no que o pacote permite
determinar. Se o programa dele mudar (nova versão) ou o Silvio
pedir outro alvo, abre-se a A6.

## 4. Arquivos desta pasta

- `Windows-AICONTACT-PayPal-1.zip` — o programa baixado (117 MB,
  SHA256 `e0e9fb75876b279710c41cd99feec88cdb29dca01752a52ec51cc5da1e668dcd`)
- `extraido/` — o pacote extraído (197 arquivos, 270 MB)
- `INSPECAO_AICONTACT_RODADA_A1.md` — relatório da Rodada A1 (34 itens)
- `INSPECAO_AICONTACT_RODADA_A2.md` — relatório da Rodada A2
  (A31–A36 + A37–A56 + C-A1–C-A8)
- `INSPECAO_AICONTACT_RODADA_A3.md` — relatório da Rodada A3
  (A35 + A57–A61 + A62–A63 + C-A9)
- `INSPECAO_AICONTACT_RODADA_A4.md` — relatório da Rodada A4
  (A64–A67 + A68–A69 + C-A10)
- `INSPECAO_AICONTACT_RODADA_A5.md` — relatório da Rodada A5
  (A70–A72 + A73–A75 + C-A11–C-A15)
- `INDICE_ITENS_AICONTACT.md` — este índice
- `rodadaA2/` — evidências da Rodada A2 (`Assembly-CSharp.il`,
  `Mediapipe.Runtime.il`, `iris_tracking_*.pbtxt`,
  `CENA_LEVEL0_NOTAS.md`)
- `rodadaA3/` — evidências da Rodada A3 (`dump_level0.py`,
  `dump_scripts.py`, `map_mbs.py`, `map_mbs_out.txt`,
  `parse_button.py`, `method_scan.py`, `screen_scan.py`)
- `rodadaA4/` — evidências da Rodada A4 (`hierarquia.py`,
  `gos.py`, `gos2.py`, `uimanager.py`, `mbs_go278.py`)
- `rodadaA5/` — evidências da Rodada A5 (`ordem_level0.py`,
  `hierarquia_ordem.py`, `verificacao_a70.py`,
  `conferencia_a71.py`)
