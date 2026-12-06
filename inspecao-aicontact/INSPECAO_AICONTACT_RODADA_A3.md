# INSPEÇÃO AICONTACT — RODADA A3 (FaceStream, Windows)

Data: 2026-12-05. Continuação da A2. Mesma metodologia das rodadas
do Broadcast: inspecionar sem instalar/rodar, análise estrutural,
Windows somente, cada achado com evidência, não achado =
DESCONHECIDO com o que resolveria.

Alvos: A35 + A57–A61 (os 6 desconhecidos que sobraram da A2) +
comparativo com o teste-02 v0.6 (só registrar — NÃO mexer no
teste-02).

## §0. Resumo

- **A35, A57, A58, A59, A60, A61: RESOLVIDOS (6 de 6).**
- **A35 (third-party-notices): RESOLVIDO** — o arquivo é um
  entregável manual do publicador, o Unity NÃO o gera no build
  standalone; este zip (build de 2025-10-01, v1.0.1 B2) não o
  traz; o texto legal atual (2026-12-01) diz que ele acompanha o
  programa e é publicado em `aicontact.ai/legal` — o zip é
  anterior à inclusão (ou nunca foi incluído no zip Windows).
- **A57 (credenciais PayPal): RESOLVIDO (sem valores)** —
  `clientId`/`clientSecretKey` vivem serializados na cena
  (`level0`, MB 2378, GO 508 `'PayPalSubscriptionScreen'`),
  primeiros dois campos serializados, ambos presentes e
  não-vazios (verificado estruturalmente — valores NUNCA lidos,
  NUNCA registrados, NUNCA impressos); nenhuma atribuição em
  código (zero `stfld` no IL); o Unity carrega na abertura da
  cena e o `CallPayPalSubscriptionAPI` monta o Basic auth com
  eles.
- **A58 (botão "Graph Config"): RESOLVIDO — ELE TEM FUNÇÃO.**
  Correção da A2 (C-A9): o botão (GO 583) TEM um `onClick` — 1
  chamada persistente para `ModalButton.OpenAndPause()` no
  `ModalButton` do MESMO GameObject (MB 2493, alvo confirmado
  byte a byte, 464/464 B consumidos). Abre o painel modal de
  config do grafo E pausa a solução MediaPipe. São 5 botões
  `ModalButton` na cena (painel de debug da cena de exemplo do
  MediaPipe, vivo no app final).
- **A59 (IAP no Windows): RESOLVIDO — ramo morto.** O
  `appVersion` nunca é escrito em código (só o valor da cena:
  0 = PayPal); a tela IAP existe na cena (GO 557) e é alcançável
  pelos botões Assinar/Sair, mas o caminho da loja NÃO existe:
  `UnityPurchasing.Initialize` só é chamado dentro da classe de
  exemplo `BuyingSubscription` (sem MB na cena, nunca
  instanciada); o handler não implementa `IStoreListener`;
  `OnPurchaseComplete`/`OnProductFetched` nunca são chamados por
  nenhuma loja (`OnProductFetched` só registra a data de
  expiração no log). O que funciona na tela IAP é login/cadastro/
  restaurar pelo `DatabaseManager` + checagem local de 30 dias.
- **A60 (FadeFilter): RESOLVIDO** — a mesma corrotina existe em
  4 classes (`EyeLiner`, `Glint`, `Iris`, `Sclera`): rampa
  LINEAR do alfa, passo = `fadeSpeed` (0,2) a cada
  `WaitForSeconds(0,1)` — 5 passos, 0,5 s no total, RGB
  preservado; fade-in 0→1 (passa de 1,2 no último passo, sem
  clamp), fade-out 1→0 (passa de −0,2); `ToggleX(bool, FadeType)`:
  mesmo estado → volta; `Gradually` → para a corrotina antiga e
  inicia o fade; `Immediately` → põe o alfa em 0 ou 1 na hora.
- **A61 (gravação): RESOLVIDO** — tecla `R` (0x72) com a tela
  principal ativa; grava a TELA do app (render da câmera,
  1920x990 @30, COM os olhos AR), não a webcam crua; vídeo
  `.mp4` (H.264 CRF 18) + áudio `.wav` separado (f32le 48 kHz
  estéreo); destino `%USERPROFILE%\Videos\AICONTACT\Recordings\`;
  nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios, diferentes
  para vídeo e áudio); ao parar, `VideoMuxing` junta os dois
  num mp4 final com nome novo (os intermediários ficam — nenhum
  `File.Delete` no código).
- **2 itens novos (A62–A63)** + **1 correção (C-A9)**.
- **Sobra 1 desconhecido (A64)** para a A4: o que o áudio da
  gravação capta (microfone ou silêncio).
- **8 desconhecidos do Broadcast: INALTERADOS.**

## §1. Os 6 alvos (A35, A57–A61)

### A35 — Por que não há `third-party-notices.txt` no Windows (RESOLVIDO)

**O arquivo é um entregável manual do publicador — o Unity não o
gera no build. Este zip é anterior à inclusão dele.**

- A política de privacidade atual do site (aicontact.ai/legal,
  versão 2026-12-01.1, vigente desde 1º de dezembro de 2026)
  diz, na seção 4 (Licença): *"The notices and the full licence
  texts are in the file third-party-notices.txt, which is
  installed with AICONTACT. On macOS it is inside the
  application bundle, at Contents/Resources/Data/StreamingAssets;
  on Windows it is in the AICONTACT_Data\StreamingAssets folder
  next to the executable. The same file is published at
  https://aicontact.ai/legal."*
- O zip que temos é o build **v1.0.1 B2 de 2025-10-01** — mais de
  um ano ANTES dessa versão do texto legal. O arquivo não está
  neste zip (confirmado na A1/A2: zero ocorrências em toda a
  árvore extraída) e não é referenciado em nenhum arquivo do
  pacote (grep `-ri "third-party-notices"`: zero; grep
  `-ri "third-party"`: só o texto da EULA/privacidade dentro do
  `level0` e uma lista de bibliotecas dentro do
  `mediapipe_c.dll` — nenhum dos dois fala do arquivo).
- O Unity **não gera** esse arquivo no build standalone. A
  documentação do Unity (Manual, "Add required legal files to
  your package") diz que o `Third Party Notices.md` é criado
  pelo Package Manager quando se CRIA um pacote UPM — é um
  arquivo de autoria do pacote, não uma saída do build. Não há
  nenhum passo de build que o emitiria em
  `AICONTACT_Data\StreamingAssets`. O texto legal dentro do
  pacote (tela de Termos, `level0`) também NÃO menciona o
  arquivo — todas as ocorrências de "third-party" ali são sobre
  login com redes sociais e provedores terceiros.
- **Veredicto:** o publicador passou a incluir o arquivo numa
  versão posterior a este zip (ou nunca o incluiu no zip
  Windows) — é um arquivo que ele mesmo tem que colocar na
  distribuição. Resolveria de vez: um build Windows mais novo
  (fora do escopo — só temos este zip) ou o pacote Mac.
- Consequência para o nosso: nada — o nosso é nosso, sem
  componentes de terceiros que exijam esse arquivo.

### A57 — Origem de `clientId`/`clientSecretKey` do PayPal (RESOLVIDO, sem valores)

**Vivem serializados na cena (`level0`), carregados pelo Unity
na abertura. Valores NUNCA lidos, NUNCA registrados.**

- Os campos são os dois PRIMEIROS campos serializados da classe
  `PayPalSubscriptionScreenHandler` (IL, linhas 45246–45260):
  `private string clientId` (`[SerializeField] [TextArea]`) e
  `private string clientSecretKey` (idem). Nenhum outro lugar do
  código atribui valor a eles: grep por
  `stfld string PayPalSubscriptionScreenHandler::clientId` /
  `clientSecretKey` no IL inteiro = **zero ocorrências**.
- O MonoBehaviour está na cena: **MB 2378, GO 508
  `'PayPalSubscriptionScreen'`** (mapeado via
  `MonoScript` em `globalgamemanagers.assets`, script 297).
  Parse estrutural do MB (ordem de declaração dos campos):
  as duas strings estão presentes e **não-vazias** — verificado
  só pelo comprimento, sem ler o conteúdo.
- Mecanismo: o Unity desserializa os valores do `level0` quando
  a cena abre e preenche os campos privados; o
  `CallPayPalSubscriptionAPI(id)` (A2, A50) monta o header
  `Authorization: Basic Base64(clientId + ":" +
  clientSecretKey)` e faz `GET
  https://api.paypal.com/v1/billing/subscriptions/{id}`.
- Ou seja: são as credenciais REST do PayPal embutidas no app,
  editáveis pelo desenvolvedor no Inspector do Unity (campo
  `TextArea`), e distribuídas dentro do `level0` do build.
  Nada disso entra no nosso (o nosso não tem PayPal, não tem
  conta, não tem servidor — decisão do Silvio).

### A58 — O botão `'Graph Config Button'` (GO 583) (RESOLVIDO)

**ELE TEM FUNÇÃO — a A2 errou (correção C-A9). Abre o painel de
config do grafo e pausa a solução MediaPipe.**

- GO 583 `'Graph Config Button'`, componentes: 1720
  `RectTransform`, 1137 `CanvasRenderer`, 2467 (Image, alvo
  gráfico do botão), 2466 `Button`, 2493 `ModalButton`.
- O `Button` MB 2466 (464 B) foi parseado byte a byte (layout
  `Selectable`/`Button` do Unity 2022.3, ancorado nos
  `AnimationTriggers`; parse consumiu **464/464 B**):
  `m_OnClick` tem **1 chamada persistente** — alvo (arquivo 0,
  pathID **2493**) = o `ModalButton` do MESMO GameObject 583,
  tipo `Mediapipe.Unity.UI.ModalButton, Assembly-CSharp`,
  método **`OpenAndPause`**, modo Persistent, estado
  RuntimeOnly.
- `ModalButton.OpenAndPause()` (IL, linha 72541) chama
  `Modal.OpenAndPause(_contents)` (linha 72405): `Modal.Open`
  instancia o conteúdo dentro do painel modal, ajusta a escala
  e ativa o painel; depois `solution.Pause()` pausa o grafo
  MediaPipe enquanto o modal está aberto. É o comportamento
  padrão da cena de exemplo do plugin MediaPipe para Unity.
- São **5 botões `ModalButton`** na cena (todos com `Button` +
  `ModalButton` no mesmo GO): GO 577 `'Console Button'`
  (MB 2500), GO 580 `'ImageSource Config Button'` (MB 2482),
  GO 581 `'Global Config Button'` (MB 2492), GO 583
  `'Graph Config Button'` (MB 2493), GO 599 `'MenuButton'`
  (MB 2498). É o painel de debug da cena de exemplo do
  MediaPipe, mantido vivo no app final — provavelmente invisível
  ou fora da tela principal (não aparece no fluxo normal do
  app). O nosso NÃO precisa disso (resto de exemplo — ver A63).

### A59 — Fluxo Unity IAP no Windows (RESOLVIDO)

**Ramo morto: a tela IAP existe, mas o caminho da loja não.
O build Windows é sempre PayPal.**

- `ApplicationVersion`: `PayPal = 0`, `InAppPurchase = 1` (IL,
  linhas 38460–38475). O valor na cena
  (`AICONTACTManager` MB 2027) é **0 (PayPal)** — e o campo
  **nunca é escrito em código** (zero `stfld ...appVersion` no
  IL inteiro). O build Windows é PayPal por construção; o ramo
  IAP só existiria se a cena tivesse valor 1 (build da Mac App
  Store, fora do escopo).
- Arranque (`SplashScreenHandler.DisplayNextScreen`, chamado
  2,5 s após o splash): se `appVersion == PayPal (0)` e existe
  `SubscriptionId` salvo → valida no PayPal; se não existe →
  mostra a tela de trial (1). Se `appVersion == InAppPurchase
  (1)` → mostra a tela IAP (3). Ou seja, no Windows a tela IAP
  nunca aparece no arranque.
- A tela IAP **existe na cena** (GO 557
  `'InAppPurchaseScreen'`, MB 2432
  `InAppPurchaseScreenHandler`) e é alcançável pelos botões
  Assinar/Sair da tela principal (`MainScreenHandler.
  OnSubscribeButtonClick` / `OnLogoutButtonClick` → tela 3).
  Mas o que funciona nela é só login/cadastro/restaurar pelo
  `DatabaseManager` + `VerifySubscriptionExpiry` (30 dias,
  local) — o mesmo servidor de contas do PayPal.
- O caminho da loja NÃO existe:
  - `UnityPurchasing.Initialize` é chamado em UM só lugar no
    IL inteiro (linha 53078) — dentro de
    `Samples.Purchasing.Core.BuyingSubscription.
    InitializePurchasing()`, a classe de EXEMPLO do pacote
    Unity IAP. Essa classe **não tem MB na cena** (zero
    ocorrências no `level0`) e nunca é instanciada por nenhum
    código do app (só se referencia a si mesma) — código morto
    de exemplo, embarcado no build.
  - `InAppPurchaseScreenHandler` estende `MonoBehaviour` puro
    — **não implementa `IStoreListener`** — então nenhum
    callback de loja chega nele.
  - `OnPurchaseComplete(Product)` (linha 42532) e
    `OnProductFetched(Product)` (linha 42618) nunca são
    chamados por nenhuma loja. O segundo só faz
    `Debug.Log(SubscriptionManager(product, null).
    getSubscriptionInfo().getExpireDate())` — registra a data
    no log e mais nada. O primeiro atualizaria o
    `subscription_date` do usuário no servidor — caminho que
    nunca é percorrido.
- Detalhes de UI por versão (`AICONTACTManager.Update`): se
  `appVersion == PayPal`, a cada quadro liga
  `ToggleSideBySideView(true)` e `ToggleFilterOutline(true)`
  (padrões só do build PayPal); se IAP, o ramo verifica o
  e-mail do usuário logado. `Setup()`: se IAP e sem e-mail,
  esconde o botão de logout da tela principal.
- Para o nosso: nada — o nosso não tem loja, não tem conta,
  não tem assinatura. O que fica é o aprendizado: o fluxo de
  compra dele no Windows é 100% PayPal via web, fora do app.

### A60 — `FadeFilter` em detalhe (RESOLVIDO)

**A mesma corrotina existe em 4 classes, com a mesma curva:
alfa linear, passo 0,2 a cada 0,1 s, 0,5 s no total.**

- Classes com `FadeFilter(bool)` + `ToggleX(bool, FadeType)`:
  `EyeLiner` (IL 31954), `Glint` (33156), `Iris` (33980),
  `Sclera` (41479). A corrotina foi lida por inteiro no
  `EyeLiner` (`<FadeFilter>d__15`, `MoveNext`, 367 B) e o
  padrão foi conferido nas outras três (mesmos `ldfld
  fadeSpeed` + `WaitForSeconds(0,1)` nos 4 `MoveNext`).
- A curva (fade-in, `_toggle = true`): `value` começa em 0;
  a cada passo `value += AICONTACTManager.Instance.fadeSpeed`
  (**0,2** na cena); o `SpriteRenderer.color` vira
  `(r, g, b, value)` — **só o alfa muda, RGB é preservado**;
  espera `WaitForSeconds(0,1)`; repete enquanto `value <= 1`.
  Fade-out: `value` começa em 1 e subtrai 0,2 por passo até
  `value < 0`. Ou seja: **5 passos × 0,1 s = 0,5 s**, linear.
  Detalhe: não há clamp — no último passo o alfa vai a **1,2**
  (fade-in) ou **−0,2** (fade-out) antes de sair do loop.
- `ToggleX(bool _toggle, FadeType _fadeType)`: se o estado já
  é o pedido → volta sem fazer nada; se `FadeType.Gradually
  (0)` → para a corrotina antiga (se houver) e inicia o
  `FadeFilter`; se `FadeType.Immediately (1)` → põe o alfa em
  0 ou 1 direto, sem corrotina.
- Quem chama: `AICONTACTManager.ToggleFilter()` (chamado no
  fim do `Update()`), que aplica o mesmo `(toggle, fadeType)`
  nas escleras (`ToggleSclera`), nas íris (`ToggleIris`) e nos
  delineadores de cada ponto de anotação
  (`ToggleEyeLiner`) — tudo junto, no mesmo quadro.
- Para o nosso: a nossa rampa de entrada/saída do overlay hoje
  é 150 ms; a curva dele é 0,5 s linear em passos de 0,1 s —
  ver A63 (item [N] para a v0.7).

### A61 — Gravação em detalhe (RESOLVIDO)

**Tecla R grava a tela do app (com os olhos AR) em mp4 +
áudio wav separado, em `%USERPROFILE%\Videos`, e depois junta
os dois num mp4 final.**

- Gatilho: `ScreenRecordingManager.Update()` — tecla **`R`**
  (0x72), só se a tela principal (5, `MainScreen`) estiver
  ativa E o GO `windowsScreenRecording` estiver ativo. O
  `ScreenRecordingManager` está na cena (MB 1935, GO 84
  `'Screen Recording Manager'`); `Start()` liga o painel
  Windows e desliga o do macOS. Não há botão de UI chamando
  `ScreenRecording()` — só a tecla R.
- Portão por versão (`ScreenRecording()`): se `appVersion ==
  PayPal (0)` → grava direto; se `InAppPurchase (1)` → só
  grava se o usuário estiver logado (e-mail não vazio), senão
  mostra a mensagem de login (`DisplaySignInMessageCouroutine`).
- O que é gravado: o `VideoCaptureCtrl` (MB 2140, GO 278
  `'Video Capture'`) rendeiriza a câmera do Unity num
  `RenderTexture` (`RenderCameraToRenderTexture`) e entrega os
  quadros ao `VideoCaptureLib` nativo — ou seja, grava **a
  tela do app (webcam + olhos AR compostos), não a webcam
  crua**. Prova: o quadro no log tem 5.702.400 bytes =
  1920×990×3 (RGB), que é o tamanho da janela do jogo, não o
  da webcam.
- Comandos FFmpeg (do log de desenvolvimento
  `VideoCaptureLib_Log.txt`, sessão de 2025-08-13 na máquina
  do desenvolvedor — `C:\Users\Shoaib Riaz\...`):
  - Vídeo: `"...ffmpeg.exe" -f rawvideo -pix_fmt rgb24 -r 30
    -s 1920x990 -i - -y -preset ultrafast -pix_fmt yuv420p
    -vcodec libx264 -crf 18 -vf vflip -framerate 30 -tune
    zerolatency "<dest>.mp4"`
  - Áudio: `"...ffmpeg.exe" -f f32le -ar 48000 -ac 2 -i - -y
    -preset ultrafast -tune zerolatency "<dest>.wav"`
  - O binário é o do pacote:
    `StreamingAssets/RockVR/FFmpeg/Windows/ffmpeg.exe`
    (o `ffmpeg.exe` de 36 MB da A1); os templates
    (`-preset ultrafast`, `-crf`, `libx264`, `yuv420p`)
    estão dentro do `VideoCaptureLib.dll` nativo.
- Destino: `PathConfig.SaveFolder` =
  `Environment.GetFolderPath(MyVideos = 14)` +
  `"/AICONTACT/Recordings/"` — no log:
  `C:\Users\Shoaib Riaz\Videos\AICONTACT\Recordings\`.
  Detalhe: o campo que guarda esse caminho chama-se
  `myDocumentsPath` no código, mas recebe `MyVideos` (0x0e)
  — nome enganoso, valor certo.
- Nomes: `GetMp4FileName(nome)` = `GetTimeString()` + `"-"`
  + nome + `".mp4"`, onde `GetTimeString()` =
  `yyyy-MM-dd-HH-mm-ss` e o nome é `GetRandomString(5)` —
  5 caracteres aleatórios. Vídeo e áudio ganham sufixos
  **diferentes** (no log: `...-XEA5U.mp4` e
  `...-73CZD.wav`). Há também `GetH264FileName` (`.h264`) e
  `GetPngFileName` (`.jpg`) no `StringUtils`, para outros
  modos de captura.
- Depois de parar: `VideoMuxing.Muxing()` (IL, linha 57826)
  cria um mp4 final com nome NOVO (`SaveFolder` +
  `GetMp4FileName(GetRandomString(5))`) e chama o nativo
  `MuxingLib_Get(bitrate, videoPath, audioPath, ffmpegPath)` +
  `MuxingLib_Muxing(handle)` — junta vídeo + áudio num só
  arquivo. A thread `videoMergeThread` só espera os dois
  terminarem e limpa (`Cleanup`, `GC.Collect`); **nenhum
  `File.Delete` foi achado no código RockVR** — os
  intermediários (mp4 sem áudio + wav) aparentemente ficam
  na pasta junto com o final.
- Para o nosso: ver A63 (item [N] para a v0.7 — gravação da
  sessão com a mesma ideia, sem copiar o código dele).

## §2. Detalhamento novo (A62–A63)

### A62 — `increment[]` (morto) e `lastFadeType` (a máquina do fade)

- `increment`: campo `private float32[]` do
  `AICONTACTManager` (IL, linha 34630), criado no construtor
  com 9 constantes: **[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]**
  (rampa triangular 0→2→0, decodificada da seção de dados da
  DLL — o IL só traz o hash do blob). **Nunca é lido em lugar
  nenhum** (zero `ldfld ...::increment` no IL inteiro) —
  campo morto, resto de uma versão anterior do fade (provável
  curva antiga em 9 passos). Não afeta nada.
- `lastFadeType` (campo privado, valor na cena: 0 =
  `Gradually`): a máquina de decisão fica no
  `AICONTACTManager.ToggleFilter()`:
  - rosto reto (`straightFace`) E olhos abertos → liga as
    camadas (`toggle = true`) com o `lastFadeType` guardado
    (mantém o último);
  - rosto reto E olhos fechados → desliga (`toggle = false`)
    com `FadeType.Immediately (1)` e grava `lastFadeType = 1`;
  - rosto torto E olhos abertos → desliga com
    `FadeType.Gradually (0)` e grava `lastFadeType = 0`.
  - Ou seja: fechar o olho some na hora; perder o
    alinhamento some devagar (0,5 s); voltar a olhar aparece
    com o último tipo usado.

### A63 — Comparativo A3: o que o nosso (teste-02 v0.6) ainda não tem

Comparado com a v0.6 (concluída 2026-12-05 ~03:38, R-C2):

| # | O que ele tem e o nosso não | Para o nosso |
|---|---|---|
| 1 | Gravação da sessão (A61): tecla R, FFmpeg, mp4 + wav, pasta Vídeos, nome com data + 5 aleatórios, mux final | [N] v0.7 — gravar a nossa saída (com o efeito) em vídeo, com a mesma ideia (tecla, pasta, nome). Sem copiar o código dele; o nosso pode usar o FFmpeg se presente ou o `VideoWriter` do OpenCV. |
| 2 | Fade de 0,5 s ao ligar/desligar as camadas (A60/A62): alfa linear, passo 0,2 a cada 0,1 s; fechar o olho some na hora, perder o alinhamento some devagar | [N] v0.7 — alinhar a rampa de entrada/saída do nosso overlay com a curva dele (hoje a nossa é 150 ms). |
| 3 | Painel de debug do MediaPipe (A58): 5 botões `ModalButton` (Console, ImageSource, Global, Graph, Menu) | NÃO FAZER — resto da cena de exemplo, sem função para o usuário. Registrar para não copiar por engano. |
| 4 | `brilho_auto` só aviso (A38) e compensar a rolagem em vez de travar (A42) | Já feito na v0.6 (decisão do Silvio: seguir sempre igual ao dele). Nada a fazer. |

## §3. Correções à A2

| # | Correção |
|---|---|
| C-A9 | A55: o botão `'Graph Config Button'` (GO 583) **TEM** handler — `Button.onClick` → `ModalButton.OpenAndPause()` no `ModalButton` do mesmo GO (alvo confirmado byte a byte). Não é resto sem função; é o painel de debug da cena de exemplo do MediaPipe, vivo no app. |

## §4. O que ficou — para a Rodada A4

| Item | O que falta |
|---|---|
| A64 | O que o áudio da gravação capta (microfone ou silêncio). O `AudioCapture` lê o `AudioListener` do Unity (`OnAudioFilterRead`, f32le 48 kHz estéreo) — mas se o microfone está ligado não dá para ver no pacote. Resolveria: a cena (ver se há `AudioSource` de microfone) ou um teste ao vivo (não executável aqui, regra A16). |

## §5. Evidências

- `~/workspace/icontact/rodadaA3/dump_level0.py`,
  `dump_scripts.py`, `map_mbs.py`, `parse_button.py`,
  `method_scan.py`, `screen_scan.py` — scripts desta rodada.
- `~/workspace/icontact/rodadaA3/map_mbs_out.txt` — listagem
  de MBs do `level0` (765 MonoBehaviour, 604 GameObjects).
- `~/workspace/icontact/rodadaA2/Assembly-CSharp.il` —
  referências: `PayPalSubscriptionScreenHandler` (45246),
  `InAppPurchaseScreenHandler` (41902),
  `BuyingSubscription` (53036), `ApplicationVersion`
  (38460), `ScreenRecordingManager` (40208),
  `VideoCaptureCtrl` (57919), `VideoMuxing` (57826),
  `PathConfig` (55170), `StringUtils` (55885),
  `EyeLiner.FadeFilter` (31954), `Glint` (33156), `Iris`
  (33980), `Sclera` (41479), `ModalButton` (72495),
  `Modal.OpenAndPause` (72405).
- `aicontact.ai/legal` (versão 2026-12-01.1) — texto que
  promete o `third-party-notices.txt` no
  `AICONTACT_Data\StreamingAssets` (Windows) e em
  `aicontact.ai/legal`.
- Docs do Unity, "Add required legal files to your package"
  — o `Third Party Notices.md` é arquivo de autoria de
  pacote, não saída de build.
- `VideoCaptureLib_Log.txt` — comandos FFmpeg e destinos da
  gravação (sessão de 2025-08-13).

## §6. Contagem

- Rodada A3: **A35 + A57–A61 resolvidos (6)** + **2 itens
  novos (A62–A63)** + **1 correção (C-A9)**.
- Total AICONTACT: **63 itens (A1–A63)** — 62 resolvidos
  por inteiro + 1 parcial (A4). (A35 saiu da lista de
  parciais; só o A4 segue parcial.)
- Sobra 1 desconhecido (A64) para a A4.
- 8 desconhecidos do Broadcast: **inalterados**.

## §7. Próxima rodada (A4)

Alvo: A64 (áudio da gravação) + o que a A3 deixar. Mesma
metodologia, Windows somente.
