# Lista de prioridades — o que falta para o nosso ficar tão bom quanto o deles

**Regra (Silvio, 2026-12-05 ~02:34):** metade dos agentes de um
lado (construção do nosso), metade do outro (pesquisa no Broadcast).
A lista de prioridades é a palavra certa: ela diz o que faltou num
certo ponto para poder implementar. Para implementar, precisa da
informação — e a informação se caça diretamente no programa dele.
Se o índice já tem a resposta, dá o check naquele item, pronto:
o índice já tem a informação total. Se a questão já foi resolvida,
já entendeu o raciocínio do programador.

**A raiz de entender todo o programa:** a gente mudou o motor —
se fosse a placa de vídeo, seria o processador, no nosso caso.
Mesmo trocando um pelo outro, a qualidade é a mesma, só mudaram
os motores. Por isso, em cada item, sempre olhar os parâmetros
que ele utilizou na programação que ele fez. Se é um bloqueio
dele, entender qual foi o bloqueio e por que ele fez — mas antes
disso, tentar substituir uma coisa pela outra (placa → processador).

Legenda: `[x]` resolvido no índice / implementado no nosso ·
`[~]` em andamento · `[ ]` falta · `[R]` caçar no Broadcast ·
`[N]` implementar no nosso.

## Prioridade 1 — o que trava o nosso hoje

- [x] E1 — Warp mais rápido. Antes: p90 72–76 ms, total 50–85 ms.
  Depois (v0.4, 2026-12-05): warp p90 10–18 ms, total 15–20 ms
  (quadros seguidos, v02/v04/v05). Threads 1, reuso do mapa (giro
  2°), detector pula 1 quadro. E1a inviável (entrada fixa 64×96).
  (Parâmetro dele: GazeWarp slot 6 Run por quadro, 15 parâmetros.)
- [x] E6 — Transição em curva em S. |Δforça| v04 0,0061 → 0,0040;
  v06 0,0184 → 0,0172 (p90 0,037 → 0,0254). Força média igual.
- [x] E3 — Recorte do olho compensando a pose da cabeça (yaw).
  v06 olho 3,43 → 2,90 com força igual; sem deformação.
- [x] E2 — Perfil "nvidia-20-30": olhar 20°/30°, cabeça
  pitch 15°/25°, yaw 25°/30°. v04 corrigindo 85,7% → 92,9%;
  v05 51,5% → 77,8%. Virou o padrão.
- [x] E4 — Oclusão com dois sinais (pele + íris). O sinal único
  disparava em 40/80 quadros com rosto no v02; dois sinais: 0.
- [x] E5 — olho_min_px no config (14–24), no lugar de 18 px fixo.
  18 px confirmado (14 erra no v01/v05, 24 erra no v04).
- [ ] E7 — Primeiro teste ao vivo no PC do Tony. Não executável
  aqui (A16) — único item que falta para fechar a v0.4.

## Prioridade 2 — perguntas para caçar no Broadcast (roteiro F1–F5, L1–L8)

- [R] F1 — Os pesos estão no instalador? (re-varrer as 283 entradas)
- [R] F2 — Quando e para onde o OTA baixa cada modelo?
- [R] F3 — O que o modo offline precisa no disco?
- [R] F4 — Instalador vs instalado: o que vem no .exe e o que fica
  no disco depois de rodar + OTA.
- [R] P5 — A verificação de GPU: onde está, qual API, o que faz se
  falhar — necessidade técnica ou bloqueio? (só mapear, sem burlar)
- [R] L1 — Por que FaceDetect → FaceTrack → GazeWarp → nvARPose?
- [R] L7 — Para onde vai a saída, até a câmera virtual?

## Prioridade 3 — já resolvido no índice (check direto)

- [x] Landmarks: 68 fixos (R35).
- [x] QualityLevel padrão: 21 STREAMING_MEDIUM (R37).
- [x] fps: presets 30/60 (R37).
- [x] Lookaway: existe mas nunca é enviado (R36/R40 — fechado
  como negativo na R40).
- [x] ModelDir: vem do sistema OTA, 6 registros (R39 item 208).
- [x] VSR slot 3: chamador encontrado `14c1b0` (R40).
- [x] Cooldown de latência: 120 s, não 60 s (R40 C94).

## Montagem e teste — 2026-12-05 (segunda frente do nosso)

- [x] Instalar (Linux, adaptação do instalar.bat): `.venv` novo,
  Python 3.12.3, os 5 pacotes pinados, `pip check` OK.
- [x] Verificar (verificar.py, nos dois venvs): tudo OK, menos
  webcam (não há neste Linux — esperado) e câmera virtual do OBS
  (sem v4l2loopback no Linux — esperado; no Windows usa o driver
  da OBS). Detalhes em `RELATORIO_MONTAGEM_TESTE.md`.
- [x] Teste completo nos 7 vídeos (v0.3.1 íntegra, snapshot md5
  `2376901e`): 6 de 7 vídeos reproduzem o baseline exatamente.
  Warp p90 70–77 ms, geometric 3–10 ms, total frontal 58–74 ms
  (meta < 33 ms — E1). Números em
  `teste_video/resultados_montagem_2026-12-05.json`.
- [x] v06 divergente explicado: o arquivo de vídeo mudou (495
  quadros agora, ~390 no baseline) — re-rodado sozinho 2×,
  determinístico: detecção 98,0%, corrigindo 92,9%. Não é bug.
- [ ] Atualizar a linha do v06 em `TESTE_VIDEOS.md` com os números
  novos (detecção 98,0%, corrigindo 90,9%, olho mudou 2,45).
- [x] E1–E6: implementação em andamento pelo outro agente da
  frente do nosso (contato_visual.py já modificado por ele). — LINHA
  OBSOLETA, BAIXADA na R-C10 (2026-12-05, AGENDA §6 item 10): E1–E6
  estão todos `[x]` na Prioridade 1 com os números da v0.4; não havia
  nada para implementar.
- [ ] E7 — teste ao vivo no PC do Tonny (Windows, webcam real):
  não executável aqui, fim da fila (A16).
- [ ] Harness: usar um `Rosto()` novo por vídeo (hoje o estado
  carrega entre vídeos — v06: 90,9% na corrida completa vs 92,9%
  sozinho).

## Como a lista anda

- Item `[R]` resolvido pela pesquisa → vira `[N]` (implementar
  no nosso) ou `[x]` (já estava no índice).
- Item `[N]` implementado e medido → `[x]` com os números
  antes/depois nos 7 vídeos.
- Item que piorar → volta para `[ ]` com o motivo.
- Nada entra na lista sem fonte (rodada e item) e nada sai sem
  evidência.

## O que o AICONTACT responde que o Broadcast não respondia (Rodada A1, 2026-12-05)

Fonte: `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` (34 itens A1–A34).

- [x] **Contato visual em CPU, sem GPU, é possível** — provado por um produto real no mercado. A pergunta P5 (a trava RTX é necessidade técnica ou bloqueio?) está respondida: **bloqueio**. O nosso motor CPU está validado.
- [x] **Os modelos podem vir no pacote** — o AICONTACT embarca os 3 modelos MediaPipe TFLite (3,7 MB) no pacote. O nosso já faz assim (warp.onnx local). A pergunta F1 agora tem as duas respostas: Broadcast não, AICONTACT sim.
- [x] **Terceira técnica existe: overlay AR** — desenhar esclera/íris/pupila/glint sobre os landmarks, em vez de deformar os pixels (warp) ou regenerar (generativo). Plano B para o nosso se o warp falhar (perfil de lado, óculos).
- [x] **Câmera virtual pode ser filtro DirectShow simples** — "UnityCam" (COM, DllRegisterServer) + envio de textura. O nosso já usa o mesmo mecanismo (OBS Virtual Camera).
- [x] **A detecção é a mesma família que a nossa** — MediaPipe FaceDetection + FaceMesh 468 + Iris, os mesmos 3 modelos. A escolha do nosso estava certa.
- [x] **v0.5 — Sliders de brilho por camada** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05): `brilho_iris/pupila/esclera` (0.5–1.5) + `brilho_auto`. Luminância do olho antes→depois, variante claro vs padrão: v02 +2.03 vs +0.58; v04 +2.30 vs +0.75; v05 +1.26 vs +0.89; v06 +2.49 vs +1.18. Relatório: `~/workspace/prototipo-teste/teste-02/indicadores/RELATORIO_TESTE02.md`.
- [x] **v0.5 — Temporizar o contato** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05): ciclo 4.0 s contato / 1.2 s pausa. Tempo em contato medido: 79.6–86.6% (esperado 76.9%); trocas por vídeo: 3–4. Por isso o "corrigindo" do overlay é menor que o do warp (81% vs 100% no v02) — de propósito.
- [x] **v0.5 — Overlay AR como plano B** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05): modo overlay próprio + plano B nos modos warp/geometric (força 0.7 quando o warp não aplica). Acionamentos do plano B: v03 414x, v07 586x, v06 84x, v05 56x, v04 22x. Nos vídeos de perfil (v03, v07) é a única coisa que muda o olho. Limite: o modo overlay em si não desenha além da trava da cabeça (0% em v03/v07) — mesma limitação do AICONTACT. Números: overlay total 9.3–18.6 ms/quadro, todos < 33 ms; efeito mais sutil que o warp (diferença no olho 1.25–1.62 vs 2.78–3.59 nos frontais).
- [ ] **E7 — Teste ao vivo no PC do Tony** — único item que falta para fechar a v0.5 (e a v0.4). Não executável aqui (regra A16).
- [x] **A31 — Nome amigável (Rodada A2, 2026-12-05)** — RESOLVIDO (negativo): "FaceStream Virtual Camera" NÃO EXISTE no pacote; a câmera é "UnityCam" em tudo (filtro, `WebCamTexture.devices`, log). O nome do site é marketing. Bônus: o `Register.bat` não existe no pacote — o registro não roda neste zip.
- [x] **A32 — Tamanhos dos modelos (A2)** — RESOLVIDO: `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B (total 3.975.097 B).
- [x] **A33 — Servidor de contas (A2)** — RESOLVIDO: backend `https://snapcamera-be.invo.zone/api/user/` (GET `{email}`, POST `login`/`register`, PATCH `update`); PayPal `api.paypal.com/v1/billing/subscriptions/{id}`; expiração verificada LOCAL. `FaceStreamconnect.com` só na EULA; Firebase é resto. Nada disso entra no nosso (o nosso é gratuito, sem conta, sem servidor).
- [x] **A34 — GPU + ângulo (A2)** — RESOLVIDO: grafo de GPU nunca usado no Windows (cena em CPU); rolagem ±20° (volta ±18°); centro `distanceBuffer = 15` (landmark 195); olho aberto 90°/85°.
- [x] **A35 — Por que o third-party-notices.txt não está no pacote (A3)** — RESOLVIDO: o arquivo é entregável manual do publicador; o Unity NÃO o gera no build standalone (docs: `Third Party Notices.md` é arquivo de autoria de pacote). Este zip (build 2025-10-01, v1.0.1 B2) não o traz; o texto legal atual (2026-12-01.1, `aicontact.ai/legal`) diz que ele acompanha o programa e é publicado em `aicontact.ai/legal` — o zip é anterior à inclusão. Nada disso entra no nosso.
- [x] **A36 — Trial 13 dias (A2)** — RESOLVIDO: contado localmente (`TRIAL_STARTING_DATE` no PlayerPrefs, restantes = 13 − dias). Nada disso entra no nosso (gratuito, sem trial).
- [x] **v0.6 — Temporização igual à dele (A39)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): ciclo 4,0/1,2 s trocado pelo real dele — contato 5–10 s / pausa 3–5 s, aleatório, só no overlay. Tempo em contato medido 66,6–86,3% (esperado ~65%); 1 troca por vídeo em 12 s. O overlay corrigindo cai de propósito (v02 81% → 67,3%) porque só desenha durante o contato, como o dele.
- [x] **v0.6 — Dilatação da pupila (A37)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): pupila respira no overlay, escala 0,5–1,2×, passo 0,01/0,1 s, limites aleatórios. Escala observada 0,55–1,2× em todos os vídeos com overlay.
- [x] **v0.6 — Ângulo da cabeça ±20° (A42/A44)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): rolagem dos landmarks 4/168 (Atan2), ±20° com volta a ±18° (histerese 2°); olho aberto com histerese (fecha 0,10, reabre 0,18). Rolagem média: v02 5,0°, v04 10,3°, v05 10,7°, v06 6,0°, v03 28,8° (> 20° em 100%), v07 36,9° (> 20° em 93,3% — inflada pela virada de lado, mesma fórmula dele). **A trava dura de rolagem foi testada e REVERTIDA** (cortava 10,8 pp no v04; o dele compensa em vez de desligar) — a rolagem alimenta o deslocamento da íris e o aviso, não zera a correção. Histerese do olho aberto no plano B: v07 586 → 576 acionamentos (piscada não dispara mais).
- [x] **v0.6 — Deslocamento da íris (A41)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): `xAxisOffset = ângulo × 0,25`, `yAxisOffset` 8/9/11 por terço da tela, aplicado no overlay junto com os pixels da íris. Deslocamento médio no overlay: v02 1,36/0,25 px, v04 2,3/0,23 px, v05 2,68/0,2 px, v06 1,31/0,18 px.
- [x] **v0.6 — Máscara pelos 9 pontos (A47)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): polígono com os 9 landmarks por pálpebra, borda suave; elipse como fallback. Quantidade de mudança no olho inalterada (overlay 1,11–1,54 vs 0,97–1,62 na v0.5) — desenha a mesma área, seguindo o formato real da pálpebra.
- [x] **v0.6 — `brilho_auto` igual ao dele? (A38)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05, R-C2): virou aviso, como o dele — `brilho_auto` só acende "pouca luz" (média < 0,5, 5 s iniciais), não clareia mais o overlay. Aviso disparou em v02, v04, v06, v07. Custo medido: ganho de luminância do overlay padrão caiu (v06 +1,18 → −0,07; claro +2,49 → +0,69); sliders continuam funcionando (claro > padrão em todos os frontais). Decisão do Silvio (2026-12-05): fica igual ao dele, aviso só — SEM voltar o auto-ajuste (`brilho_auto_ajusta` descartado). Regra geral: seguir sempre tudo igual ao dele, mesmos parâmetros, mesma coisa; na dúvida, pesquisar no dele e aplicar igual.
- [x] **v0.6 — Seleção de resolução (A46)** — IMPLEMENTADO no teste-02 (2026-12-05, R-C2): `--resolucao baixa|media|alta` (1920×1080 / 2048×1536 / 2560×1440) ou `resolucao` no config.json; padrão continua 640×480. Verificado na linha de comando (o mapeamento aparece no log); sem webcam aqui, o tempo real em 2–4 MP não foi medido. Relatório: `~/workspace/prototipo-teste/teste-02/indicadores/RELATORIO_TESTE06.md`.
- [x] **A57 — Origem das credenciais PayPal (A3)** — RESOLVIDO (sem valores): `clientId`/`clientSecretKey` vivem serializados na cena (`level0`, MB 2378, GO 508 `'PayPalSubscriptionScreen'`), ambos presentes e não-vazios (valores NUNCA lidos/registrados); nenhuma atribuição em código; o Unity carrega na abertura da cena. Nada disso entra no nosso (sem PayPal, sem conta, sem servidor).
- [x] **A58 — Botão "Graph Config" (A3)** — RESOLVIDO: ELE TEM FUNÇÃO (correção C-A9 da A2): `Button.onClick` → `ModalButton.OpenAndPause()` no `ModalButton` do mesmo GO 583 (alvo confirmado byte a byte); abre o painel modal de config do grafo e pausa a solução MediaPipe. São 5 botões `ModalButton` na cena (painel de debug da cena de exemplo do MediaPipe). O nosso NÃO precisa disso (resto de exemplo — não copiar).
- [x] **A59 — Fluxo Unity IAP no Windows (A3)** — RESOLVIDO (ramo morto): `appVersion` nunca é escrito em código (só o valor da cena: 0 = PayPal); a tela IAP existe (GO 557) e é alcançável, mas o caminho da loja não existe (`UnityPurchasing.Initialize` só na classe de exemplo `BuyingSubscription`, sem MB na cena, nunca instanciada; handler não implementa `IStoreListener`; `OnPurchaseComplete`/`OnProductFetched` nunca chamados por nenhuma loja). O que funciona na tela IAP é login/restaurar pelo servidor + checagem local de 30 dias. Nada disso entra no nosso.
- [x] **A60 — FadeFilter em detalhe (A3)** — RESOLVIDO: a mesma corrotina em 4 classes (`EyeLiner`, `Glint`, `Iris`, `Sclera`): alfa linear, passo `fadeSpeed` (0,2) a cada 0,1 s — 5 passos, 0,5 s no total, RGB preservado; sem clamp (vai a 1,2 / −0,2 no último passo). `ToggleX`: mesmo estado → volta; `Gradually` → fade; `Immediately` → alfa 0/1 na hora.
- [x] **A61 — Gravação em detalhe (A3)** — RESOLVIDO: tecla R com a tela principal ativa; grava a tela do app (render 1920x990 @30, COM os olhos AR), não a webcam crua; vídeo `.mp4` (H.264 CRF 18) + áudio `.wav` separado (f32le 48 kHz estéreo); destino `%USERPROFILE%\Videos\AICONTACT\Recordings\`; nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios, diferentes para vídeo e áudio); ao parar, `VideoMuxing` junta os dois num mp4 final com nome novo. **Correção C-A10 (A4): os intermediários NÃO ficam — há dois `File.Delete` no código RockVR e o `VideoMergeThreadFunction` apaga os dois após o mux; só o mp4 final fica.**
- [x] **A62 — `increment[]` + `lastFadeType` (A3)** — RESOLVIDO: `increment` = 9 constantes `[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]`, nunca lido (morto); `lastFadeType`: fechar o olho some na hora (`Immediately`), perder o alinhamento some devagar (`Gradually`), voltar a olhar mantém o último tipo.
- [x] **A63 — Comparativo A3 (A3)** — RESOLVIDO: o que o nosso ainda não tem — (1) gravação [N] v0.7; (2) fade de 0,5 s [N] v0.7; (3) painel de debug `ModalButton` — NÃO FAZER; (4) `brilho_auto` aviso só + compensar rolagem — já feito na v0.6.
- [x] **v0.7 — Gravação da sessão (A61/A63)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05): tecla R (a mesma dele; apagar calibração passou para X) grava a SAÍDA (com o efeito) — FFmpeg (H.264 CRF 18) ou `VideoWriter`, pasta `Vídeos/ContatoVisual/Gravacoes`, nome `yyyy-MM-dd-HH-mm-ss-XXXXX`, vídeo + áudio silencioso (A64: o dele capta silêncio), mux final com nome novo; intermediários APAGADOS após o mux (C-A10). Custo: enfileirar 0,08–0,22 ms (p90 0,09–0,10 ms; thread + fila, 120/120 escritos, 0 descartes); final verificado com ffprobe (h264 + aac, 4,0 s). Relatório: `~/workspace/prototipo-teste/teste-02/indicadores/RELATORIO_TESTE07.md`.
- [x] **v0.7 — Fade de 0,5 s no overlay (A60/A62/A63)** — IMPLEMENTADO e MEDIDO no teste-02 (2026-12-05): alfa linear, passo 0,2 a cada 0,1 s (5 passos, 0,5 s, sem clamp — vai a 1,2/−0,2); fechar o olho some na hora, perder o alinhamento some devagar, voltar usa o último tipo. Entrada gradual medida 0,4 s (v02/v05/v06; 0,5 s nominal, diferença é quantização em quadros); no v04 a mediana é 0,03 s (2 de 3 entradas imediatas após piscar — a máquina dele). A rampa de 150 ms continua para warp/geometric. Nada piorou: corrigindo idêntico à v0.6 nos 7 vídeos.
- [x] **A64 — Áudio da gravação (A4)** — RESOLVIDO (silêncio): o `.wav` capta o que o `AudioListener` do Unity ouve; zero `Microphone` no IL inteiro; os únicos sons do app são cliques curtos de UI. `AudioCapture` é componente do GO 278 `'Video Capture'`; log com 1053 escritas de áudio de 8192 B. Para o nosso: a gravação da v0.7 pode ser só vídeo sem perder nada em relação ao resultado efetivo dele.
- [x] **A65 — O ponto do pagamento (A4)** — RESOLVIDO (com ressalva): o portão é uma troca de telas — `SplashScreenHandler.DisplayNextScreen` (2,5 s) decide a tela; só a tela principal (5) liga o núcleo. O núcleo nunca lê estado de licença. Único acoplamento: `MainScreenHandler.Start` → `SpawnLens()` → `mediaPipeSolution.SetActive(true)` (único no IL; GO 592 `'Solution'` nasce inativo). Ressalva RESOLVIDA na A5 (A70): o `UIManager.Start` roda primeiro (4 ordenações do pacote + nenhum mecanismo de inversão) — o `SpawnLens` só começa após o portão. O pagamento ser posterior não muda a licença do código dele (EULA: pessoal, não comercial) — o livre são as tecnologias abertas + os parâmetros mapeados. Nada disso entra no nosso (que é gratuito, sem portão).
- [x] **A66 — Núcleo vs camada (A4)** — RESOLVIDO: núcleo = `AICONTACTManager`, `MainScreenHandler`, camadas do olho, plugin MediaPipe, `UnityCam`, gravação; camada = PayPal/Trial/IAP/`DatabaseManager`/Termos; compartilhado = `PreferenceManager` (8 chaves), `SplashScreenHandler`, `ApplicationVersion`; terceiro/exemplo/morto = LeanTween, LeanAudio, `ModalButton`, `Testing*` (350 entradas de classe no DLL).
- [x] **A67 — Comparativo A4 (A4)** — RESOLVIDO: gravação e fade já em andamento na v0.7; 6 itens [N] para a v0.8 (abaixo); NÃO FAZER: debug `ModalButton`, IAP, PayPal/conta/trial.
- [x] **A68 — PreferenceManager: 8 chaves (A4)** — RESOLVIDO: tudo em PlayerPrefs, nada cifrado — licença: `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS` (padrão `"Not Accepted"`); núcleo: `LENS_NUMBER` (1), `IRIS_COLOR_BRIGHTNESS` (0,5), `SCLERA_COLOR_BRIGHTNESS` (1,0), `PUPIL_COLOR_BRIGHTNESS` (0,5).
- [x] **A69 — 5 esquisitices do portão (A4)** — RESOLVIDO: `freeTrialOver` escrito e nunca lido; retry dos Termos grava `subscription_date = "True"`; `SubscriptionTimeOver` com o nome invertido (true = ainda vale); `ValidateSubscription` só com Enter; PayPal offline = silêncio e `GetUser` sem resposta = retry infinito.
- [x] **v0.8 — Cor da íris / lentes 1–4 (A67)** — IMPLEMENTADO e MEDIDO (2026-12-05, R-C5): real (lente 0, padrão) / marrom (1) / verde (2) / azul (3) / cinza (4); tint preservando a luminância; tecla I + rádios na janela. Unitário: real cinza (137,137,137), marrom R/B 1,81, verde G/R 1,67, azul B/R 2,27, cinza 1,03. Em vídeo o efeito é sutil na média da caixa do olho (azul v02: B 58,1→59,8, R 92,9→91,2); corrigindo % não muda.
- [x] **v0.8 — Tela dividida (A67)** — IMPLEMENTADO e MEDIDO: prévia real | efeito (linha branca, rótulos), só na prévia — a câmera virtual manda o quadro inteiro com efeito. Tecla D + checkbox na janela. Custo 1,34 ms/quadro. 18 quadros lado a lado em `quadros_v08/`.
- [x] **v0.8 — Modo arquivo de vídeo (A67)** — IMPLEMENTADO e MEDIDO: `--video` ou botão na janela; aplica o efeito ao vivo num vídeo pré-gravado, volta ao começo quando acaba (400 quadros mostrados num vídeo de ~300); troca de fonte/câmera sem reiniciar, sem derrubar o programa se a nova não abrir.
- [x] **v0.8 — Mensagem de centro (A67)** — IMPLEMENTADO e MEDIDO: landmark 195 ao centro, limite calibrado 60 px a 640 (o `distanceBuffer = 15` dele não é 15 px a 640 — a escala exata em unidades do Unity não está no pacote). v06 (centrado) 0% fora; v02/v04/v05 100%, v03 87,9%, v07 99%.
- [x] **v0.8 — Botões de câmera na janela (A67)** — IMPLEMENTADO e MEDIDO: Câmera 0–3 + rótulo de fonte atual; testado na janela de verdade sob X virtual.
- [x] **v0.8 — Expandir ao olhar para baixo (A67)** — IMPLEMENTADO e MEDIDO (só por landmarks sintéticos): íris no terço de baixo + contato → máscara alarga 15% (`expandir_fator = 1,15`, fator exato dele DESCONHECIDO). Íris no terço de baixo: 0% nos 7 vídeos — o mecanismo quase não acontece neles; em uso real (olhando para baixo) dispara.
- [x] **v0.8 — p90 fim a fim (observação da R-C3)** — MEDIDO: piso do `pular` em 1; p90 com janela 29,73–33,06 ms (era 34,36), sem janela 32,06–33,01. Bug achado e corrigido no caminho: na v0.7, `pular = 0` fazia `quadro_n % 1 == 1` (nunca) — o detector parava após o aquecimento e os landmarks congelavam; a média de 12,48 ms da v0.7 era artificialmente baixa. Com o piso em 1 os landmarks ficam frescos; o p90 fica no limite porque a detecção custa ~14 ms/quadro de 960×540 nesta CPU. Candidato v0.9: detectar em quadro reduzido.
- [x] **A70 — Ordem de `Start` (A5)** — RESOLVIDO (cenário (a) da A4): o `UIManager.Start` roda antes do `MainScreenHandler.Start`; o `SpawnLens` só começa **após o portão**. Evidência: arquivo `level0` (GO 297 posição #296, GO 427 posição #426), MBs (2159 byte 391.672 antes de 2297 byte 415.952), hierarquia (`UI Manager [297] / Canvas [147] / MainScreenScreen [427]` — a tela principal é neta do UI Manager), pathID 297 < 427; zero `DefaultExecutionOrder` no IL, zero `Script Execution Order` no pacote, `MonoManager` sem campo de ordem. Ressalva: o manual do Unity diz que a ordem padrão não é contrato garantido entre builds/versões — vale para este build exato (Unity 2022.3.62f1).
- [x] **A71 — Conferência final (A5)** — FEITA: 69 itens conferidos, sem número pulado e sem duplicata real; achou 5 correções (C-A11–C-A15). Verificações por amostragem no IL: A42 (57,29578), A48 (campos mortos), A54 (50.000), A68 (8 chaves), A32 (soma 3.975.097 B).
- [x] **A72 — Paridade (A5)** — FEITA: 6 telas + 27 recursos listados; o nosso já tem 15, 6 em andamento na v0.8, 5 faltam ([N] v0.9 abaixo), 7 fora/não se aplicam. Telas de pagamento FORA.
- [x] **A73 — Contagem regressiva 5:00 (A5)** — NOVO: `countdownTime = 300.`; `CountdownCouroutine` mostra o `countdown` (MM:SS), esconde o `cameraEyeContactButton`, e no zero chama `CameraEyeContact(1)` = NoEyeContact (Semi=0, No=1, Full=2). Iniciada no `Setup` e no fim do `SpawnLens`.
- [x] **A74 — Indicador de baixa resolução (A5)** — NOVO: `ChooseFilterQuality` liga `lowResolution` com o filtro "Low" (2 MP) e desliga com "Medium"/"High"; a corrotina de luz desliga os dois indicadores após os 5 s.
- [x] **A75 — Contorno do rosto (A5)** — NOVO: `ToggleFilterOutline(bool)` + `faceOutlines` (4 GOs) + interruptor `faceOutlineToggle`; ligado por padrão no build PayPal.
- [x] **v0.9 — Tela inicial / splash (A72)** — IMPLEMENTADO e MEDIDO (2026-12-05, R-C6): janela nasce antes do modelo, "Contato Visual" + versão + "carregando o detector...", 2,5 s (loop só de espera, sem gastar o contador de `waitKey`); funciona em 1280×720; no teste fim a fim (`--video`, 400 quadros) o splash não come quadros.
- [x] **v0.9 — Contorno do rosto (A75)** — IMPLEMENTADO e MEDIDO: oval do FaceMesh, 36 pontos, linha verde fina na SAÍDA (prévia + câmera virtual; aparece até com o contato desligado), ligado por padrão, tecla N + checkbox na janela. Desenhado em todos os quadros com rosto (v02 300x, v04 277x, v06 300x, v07 299x; v01 0x — sem rosto); teste sintético 1506 px verdes, 0 px desligado; custo 0,034 ms/chamada.
- [x] **v0.9 — Contagem regressiva 5:00 (A73)** — IMPLEMENTADO e MEDIDO, COM O CORTE, igual ao dele: visor MM:SS + botão de estado desabilitado durante a contagem + no zero o contato forçado desliga (`CameraEyeContact(1)` = NoEyeContact). Teste com 5 s: corte aos 5,03 s, texto "00:05" → "00:00", sem repetir; com 300 s, 12 s de vídeo não cortam (restante 288 s, "04:48"). No harness: restante 288,0 s no fim, `cortou False` em todos (nenhum vídeo tem 5 min). Decisão do Silvio (2026-12-05): fazer IGUAL ao dele, tudo — o corte vem junto, não como opção desligada.
- [x] **v0.9 — Indicador de baixa resolução (A74)** — IMPLEMENTADO e MEDIDO: filtro Low → True nos 5 s iniciais, aparece no estado (" | resolução baixa"), some depois dos 5 s; Medium → False; sem filtro → False. No harness `baixa_res False` em todos (resolução padrão, sem filtro Low — o comportamento Low foi provado nos testes unitários).
- [x] **v0.9 — Botão de estado do contato (A72/A40)** — IMPLEMENTADO e MEDIDO: botão único na janela (Semi → Full → No → Semi; a ordem do ciclo é nossa — a inspeção mapeou os 3 estados, não a ordem do botão dele), rótulo derivado do desejo a cada 200 ms, desabilitado durante a contagem (o dele esconde o botão), tecla E. Estado inicial Semi, como o dele.
- [x] **v0.9 — Detecção em quadro reduzido (candidato v0.8)** — TENTADO e NÃO ADOTADO (regra pré-registrada): detecção 72,0% → 71,2% (−0,8 pp, dentro dos 5 pp), erro médio dos landmarks 1,75 px (máx 7,85 px, < 2,0 px), mas tempo só 0,89–0,91× (13,55 vs 15,21 ms; 12,03 vs 13,2 ms) — precisa < 0,8×. O resize (1–2 ms) come quase todo o ganho. `detectar_reduzido` continua `False`; nada piorou (corrigindo idêntico à v0.8 nos 7 vídeos; todos os modos 7,3–13,4 ms). Testes: 48/49 passando (`resultados_v09_testes.json` — o 1 que "falha" é o critério de tempo do experimento, o veredicto "não adotar", não um bug). p90 fim a fim com janela 32,13–35,63 ms em 2 corridas (v0.8: 29,73–33,06) — no limite, varia entre corridas; não é regressão da v0.9 (novidades custam < 0,1 ms/quadro). Relatório: `~/workspace/prototipo-teste/teste-02/indicadores/RELATORIO_TESTE09.md`.
- [x] **v0.9 — Paridade (A72)** — FEITA: depois da v0.9 o nosso tem 26 de 33 (6 telas + 27 recursos); os 7 restantes são os fora/não se aplicam (4 telas de pagamento + logout/login + botão do site + debug).
- [x] **v1.0 — ONDE O DELE AINDA É MELHOR (adendo do Silvio, 2026-12-05 ~04:38)** — RESOLVIDO 2026-12-05 ~05:40 (v1.0, R-C7). Seção §5 do `RELATORIO_TESTE09.md`, item por item (relatório: `teste-02/indicadores/RELATORIO_TESTE10.md`):
  - p90: detectar a cada 3 quadros (`pular=2`) — MEDIDO e NÃO ADOTADO: corrigindo cai até 2,5 pp (v04 warp 95,3%→92,8%, overlay 82,3%→79,8%) e o p90 fim a fim NÃO cai (com janela 30,76 ms vs 30,07 ms com pular=1; sem janela 31,78 vs 31,40 ms) — fica pular=1. Custo do resize sozinho (E-V10-2): 640×480→320×240 LINEAR 0,125 ms (AREA 0,19 ms); →480×270 LINEAR 0,40 ms (AREA 1,95 ms) — o resize é barato, não é ele que comeu o ganho do quadro reduzido na v0.9. 3 corridas no PC do Tony: E7, não executável aqui (A16).
  - Overlay: íris ×0,35 (E-V10-8) — NÃO ADOTADO: fator da compensação 0,25→0,35 não muda corrigindo nem diff_olho (v04 2,61→2,60; v05 2,84→2,83); fica o 0,25 dele. Métrica de naturalidade v1 DEFINIDA (E-V10-6): desloc_rel (teto 0,35) + borda (coroa r×1,0–1,3); v1.0: v02 0,042/1,98; v04 0,074/3,08; v05 0,173/3,15; v06 0,082/3,05 — max ≤ 0,35 em todos (depois de corrigir o `desloc_ultimo` velho, §8 do relatório). Claro no máximo em v06 (E-V10-10): tudo 1,5 dá diff 3,44 / lum +2,40 (padrão v1.0: 3,21 / +1,66) mas piora a borda em v04/v05 — sem mudança de código (slider manual + claro automático).
  - Perfil: detecção em dois passos (E-V10-5) — NÃO ADOTADO: confiança 0,5→0,2 não ajuda (v03 5,3%→2,0%); dois passos piora (passo 2 v03/v07 0,3% — o recorte mata o landmarker) e custa ~24 ms. Overlay em perfil a 0,7 (E-V10-9) — NÃO ADOTADO: desenha 400× (v03) / 378× (v07), diff sobe (v03 2,90→3,59), mas o check visual mostra um ponto branco de glint flutuando sobre o olho fechado/para baixo de uma cabeça de lado — o critério da v0.5 se mantém; fica `overlay_perfil = False`.
  - Luz fraca: claro automático ADOTADO (vai além dele — registrado como diferença de decisão); claro no máximo MEDIDO (E-V10-10, acima); reforço de contorno/pupila ADOTADO (aro ×0,7, pupila 0,30+0,70×b em luz fraca). v06: overlay diff 2,55 (v0.9) → 3,26 (v1.0), lum +1,16 → +1,6.
  - Resolução/câmera virtual: ms a 1280×720 e 1920×1080 MEDIDO (E-V10-4) — detecção p90 plana (~13–14 ms); 720p dentro da meta (13,7–21,9 ms); 1080p estoura em luz fraca (v06 35,9 ms warp / 34,3 ms overlay). Câmera virtual própria: pesquisa feita (`PESQUISA_CAMERA_VIRTUAL.md` — UnityCapture, MIT) — implementação vai para a v1.1.
- [x] **v1.0 — Auditoria de parâmetros (Silvio, 2026-12-05 ~04:39)** — agente separado verificando TODOS os parâmetros de A1–A5 contra a evidência (IL, level0, cena) e comparando com o nosso (`PARAMETROS_VERIFICADOS.md`, em `teste-02/indicadores/`; pareamento nossa classe ↔ classe dele, Silvio ~04:42). O que ele achar DIFERENTE ou FALTANDO entra aqui como [N] para a v1.0 (ainda não entregue quando a v0.9 fechou). — LINHA BAIXADA na R-C10 (2026-12-05, AGENDA §6 item 12): entregue — `PARAMETROS_VERIFICADOS.md` existe (72 parâmetros: 46 IGUAL, 12 DIFERENTE, 2 FALTA, 1 DESCONHECIDO +2 DIF/+2 DESC secundários, 11 NÃO APLICÁVEL) e os DIFERENTE + FALTA viraram os [N] da v1.0, hoje todos `[x]` (seção "Auditoria de parâmetros"). Restam só os 3 DESCONHECIDOS — 2 fechados na auditoria v2 (RGB das lentes, expandEyes) e 1 aberto (escala do distanceBuffer, só o teste ao vivo fecha).

## Auditoria de parâmetros — resultado (2026-12-05 ~04:39)

Ver `teste-02/indicadores/PARAMETROS_VERIFICADOS.md`: 72 parâmetros
verificados — 46 IGUAL, 12 DIFERENTE, 2 FALTA, 1 DESCONHECIDO
(+2 DIFERENTE e +2 DESCONHECIDO secundários), 11 NÃO APLICÁVEL. Os
DIFERENTE + FALTA viram os [N] abaixo (v1.0, próxima versão após a
v0.9). Os 3 DESCONHECIDO (1 primário + 2 secundários) já estavam registrados
(escala do centro — v0.8; RGB das lentes — v0.8; fator do expandEyes
— v0.8) e o relatório diz o que resolveria cada um.

- [x] **v1.0 — Brilhos padrão iguais aos dele (A68)** — RESOLVIDO: íris 0,5 / esclera 1,0 / pupila 0,5 no PADRAO. Medido nos 7 vídeos: corrigindo % idêntico à v0.9; overlay diff_olho subiu (v02 1,50→1,99; v04 1,16→2,15; v06 2,55→3,26 — junto com delineador/sombra/claro automático). Check visual v02: olho natural, sem "olho morto".
- [x] **v1.0 — Lente padrão igual à dele (A68)** — RESOLVIDO: `cor_iris` padrão "marrom" (`LENS_NUMBER` 1). Teste unitário: marrom = 1; vídeo: B/R da íris sobe como esperado (teste de unidade com íris cinza: marrom R/B 1,81 — v0.8).
- [x] **v1.0 — Olho aberto: alinhar a métrica (A43)** — INVESTIGADO e NÃO ADOTADO (E-V10-1): a métrica dele (V_4 = Quaternion.Angle − 80) diz "fechado" em 8,7% (v04) / 11,6% (v03) dos quadros com o olho aberto, e "aberto" durante piscadas reais (v07, V_4 médio −22,9 com a nossa razão < 0,10); a variante relativa à cabeça não corrige — o erro é o jitter dos landmarks no segmento curto 159−133. Adotar faria o overlay sumir 9–12% do tempo sem motivo. Mantemos a razão (abre ≥ 0,18 / fecha ≤ 0,10).
- [x] **v1.0 — Regra straightFace por olho |ângulo| < 10° (A41)** — IMPLEMENTADO e MEDIDO: com |rolagem| < 10°, dx/dy = 0 (posição = íris real). Contador `vezes_cabeca_reta`: v02 396×, v04 326×, v05 206×, v06 312× (em 600 chamadas). Testes unitários 35/35.
- [x] **v1.0 — Centragem dos offsets em 3 (A41)** — INVESTIGADO e NÃO ADOTADO (E-V10-7): centrado × cru sem diferença clara (corrigindo igual nos 4 vídeos; diff v05 2,96 vs 2,84; desloc_rel v04 0,057 vs 0,063) — fica o cru, como o caminho AO VIVO dele (o −3 só existe no caminho de vídeo). `deslocamento_centrado = False`.
- [x] **v1.0 — Delineador e sombra no overlay (A12)** — IMPLEMENTADO e MEDIDO: camada 6 delineador (linha escura na pálpebra de cima, alfa 0,4) e camada 7 sombra (faixa sob a pálpebra, alfa máx 0,25). Testes unitários 35/35 (cada camada sozinha muda o olho). Custo junto com o resto: overlay +1–2 ms/quadro.
- [x] **v1.0 — Luz igual à dele (A38)** — RESOLVIDO: fórmula simples (r+g+b)/3 (E-V10-3: difere ≤ 0,006 da ponderada nos 7 vídeos — não-operação nos números, adotada porque é a dele); reavalia 1×/s nos 5 s iniciais; aviso some após 5 s. `luz_media`/`luz_avaliacoes` no estado.
- [x] **v1.0 — Filtro "Alta" de 4 MP de verdade (A46)** — RESOLVIDO com correção do rótulo: "Alta — 3,7 MP (2560x1440)" (janela, --help, PADRAO, RESOLUCOES). Um 4 MP de verdade (2560×1600) não é resolução padrão de webcam, e 1080p já passa de 33 ms em luz fraca (E-V10-4: v06 35,9 ms).
- [x] **v1.0 — Gravação em 1920×990 (A61)** — IMPLEMENTADO como opção: `GravadorSessao(pasta, tamanho_saida=(1920, 990))`, letterbox sem distorção; `gravacao_1920` (padrão False). Harness: ffmpeg_1920 120/120, 0 descartes, 4,12 ms/quadro (p90 5,18, max 53,86), final 4.867.803 B, 1920×990, h264+aac.
- [x] **v1.0 — Atalhos iguais aos dele (A44/A52)** — RESOLVIDO: X tela dividida (D continua), A brilho auto (B continua), S traz a janela para frente (novo `mostrar()`), Esc fecha (Q continua); apagar calibração X → K. Testes unitários 35/35.
- [x] **v1.0 — Embalagem dos modelos (A32)** — INVESTIGADO e NÃO ADOTADO: `face_landmarker.task` já contém o detector de curto alcance dele (229.746 B vs 222.634 B dele) e um só modelo de landmarks (mesh+íris); o blendshapes (955 KB) não é usado. Separar só reembalaria os mesmos bytes — nenhuma vantagem.

## Certificação da instalação (2026-12-05 ~04:43)

Ver `teste-02/indicadores/CERTIFICACAO_INSTALACAO.md`: 32 itens
verificados — 26 OK, 5 DIVERGENTE, 0 FALTA, 1 NÃO VERIFICÁVEL
(E7, só no PC do Tony). Os 5 DIVERGENTE viram os 2 [N] abaixo.

- [x] **v1.0 — Ambiente de medição ≠ ambiente de instalação (certificação)** — RESOLVIDO 2026-12-05 ~04:53: v0.9 re-rodada inteira com o `.venv` pinado (mediapipe 0.10.32 + pyvirtualcam 0.15.0) — ver `teste-02/indicadores/EQUIVALENCIA_AMBIENTE.md` + `resultados_teste09_venv-pinado.json` + `quadros_v09_pinned/` (126 PNGs). Detecção idêntica nos 7 vídeos (0,0/100/37,3/100/96,0/99,3/65,7); corrigindo idêntico exceto v06 +0,7 pp (1 quadro na borda, variação entre corridas); ms/quadro 7,9–13,8 ms (era 7,3–13,4 ms, +0,1 a +1,2 ms — mesma faixa, ainda <33 ms); gravação FFmpeg 120/120, 0 descartes. O harness agora registra `"ambiente"` (interpretador + versões) em todo JSON, e as medições da v1.0 em diante rodam com o `.venv` pinado. Câmera virtual: `abrir_virtual` exercido com pyvirtualcam 0.15.0 instalado — sem `/dev/video` aqui, degrada com elegância (None + aviso); abrir uma câmera de verdade continua não verificável aqui (só no Windows com OBS — E7).
- [x] **v1.0 — Sincronizar documentação (certificação)** — RESOLVIDO 2026-12-05 ~04:53: (a) cabeçalho da seção "Auditoria de parâmetros" corrigido para 72 parâmetros — 46/12/2/1 (+2 DIF e +2 DESC secundários)/11; (b) 3 comentários velhos de `brilho_auto` no `contato_visual.py` corrigidos (linhas 111, 247, 1561 — agora dizem "só aviso de pouca luz, não ajusta nada; fator_auto = 1.0 sempre"); (c) INDICE §2 "Motor" atualizado para "7,3–13,4 ms/quadro no harness (v0.9); p90 fim a fim 32–36 ms"; (d) lista "Arquivos desta pasta" do `ROTEIRO_CONSTRUCAO.md` agora menciona `PARAMETROS_VERIFICADOS.md`, `CERTIFICACAO_INSTALACAO.md` e `EQUIVALENCIA_AMBIENTE.md`.

## v1.1 (R-C8) — o que ficou da v1.0 (2026-12-05 ~05:40)

Ver `teste-02/indicadores/RELATORIO_TESTE10.md` §9 e
`teste-02/indicadores/RELATORIO_TESTE11.md` (R-C8 CONCLUÍDA
2026-12-05 ~06:30).

- [ ] **E7 — Teste ao vivo no PC do Tony** — único item que fecha v0.4 até v1.1; não executável aqui (A16): Windows 10/11, webcam real, OBS Virtual Camera. Medir: p90 fim a fim com janela (3 corridas), ms a 1280×720, compatibilidade da câmera virtual, claro automático com luz real. PREPARAÇÃO PRONTA na v1.1 (`teste-02/teste_ao_vivo/`: ROTEIRO_E7.md, medir_e7.py, rodar_e7.bat; medir_e7.py fase 2 atualizada para a janela única — fim por `pedir("sair")`, intervalos por `mostrar_previa_bgr`; teste seco aqui com v04, 5 s: 122 quadros, p90 43,91 ms).
- [x] **v1.1 — Câmera virtual própria no Windows** — RESOLVIDO 2026-12-05 ~06:00: pacote pronto em `teste-02/camera-virtual/` (README, PATCH_CONTATO_VISUAL.md, build.bat, instalar/desinstalar.bat, ContatoVisualVirtualCamera.iss, validar_camera.py). Licença MIT confirmada nos cabeçalhos do UnityCapture (filtro MIT, plugin zlib); CLSIDs próprios gerados (filtro 64 `{41538128-EE05-4B37-92FE-039C222837EE}`); nome "Contato Visual Virtual Camera". Correção: os objetos `UnityCapture_*` de memória compartilhada SÃO o protocolo (o backend unitycapture do pyvirtualcam abre por esse nome) — o patch só muda CLSID + nome. Verificação só por leitura do repo oficial (commit `3ed54c3`); nada compilado/copiado. **v1.1 mantém OBS + pyvirtualcam; a câmera própria vem depois do E7.**
- [x] **v1.1 — p90 no PC do Tony + o que domina os quadros de detecção** — PREPARAÇÃO PRONTA na v1.1 (E7, acima). Aqui o p90 com janela (duas janelas) é 30,20 ms (v1.0: 30,07 ms); o custo está dentro do detector. O p90 COM A JANELA ÚNICA nesta VM é 39,97–47,93 ms — ver o item da janela única abaixo; a pergunta 1 do E7 decide se é contenção desta VM.
- [x] **v1.1 — Naturalidade v2** — RESOLVIDO 2026-12-05 (E-V11-1): **adotado overlay_olhar_fator = 1.5, teto 0.35.** 6 variantes nos 4 vídeos frontais: diff +3–6% (v02 2,97→3,16; v04 2,61→2,72; v06 4,11→4,36), corrigindo igual, visual natural. Fator 2,0 e teto 0,50/0,70 REJEITADOS (olho âmbar assimétrico em close-up, v02 q181). Limiar validado: ~0,20 rel estranho em close-ups, >0,50 aceitável em rostos pequenos. Ver `resultados_v11_olhar.json` + `quadros_v11/olhar/`.
- [x] **v1.1 — Detector de perfil** — INVESTIGADO 2026-12-05 (E-V11-2), **nada adotado**: o gargalo é o landmarker, não o detector (BlazeFace curto acha a caixa em 89,5–100% dos quadros de perfil, mas o landmarker no recorte devolve 0–22%; fallback recupera 0–6,5%). Espelho, rotação ±20°/±30° e Haar (308–531 ms/quadro) rejeitados. Full-range bloqueado no mediapipe 0.10.32 (grafo da task não aceita a saída CenterNet) — item para v1.2+.
- [x] **v1.1 — Gravação 1920 antes de ligar por padrão** — DECIDIDO 2026-12-05 (E-V11-3): **`gravacao_1920` fica False por padrão.** Loop: p90 37,14 → 72,79 ms; fim a fim com janela: p90 52,88 → 77,62 ms (o encoder FFmpeg a 1920 compete com o detector pela CPU). A gravação 1920 continua como opção; o custo ao vivo entra no E7 (pergunta 6).
- [x] **v1.1 — Janela única, igual à dele (adendo do Silvio, 2026-12-05 ~06:12)** — FEITO 2026-12-05: o Silvio viu o print e mandou igualar — o nosso eram DUAS janelas (prévia OpenCV + painel tkinter) e o dele é UMA (vídeo à esquerda, Settings à direita). Agora é uma janela só: a prévia vive dentro da janela (Label com PhotoImage, Pillow; sem Pillow cai para PPM), teclas pela janela (`ler_tecla`, Entry não vira atalho), seções na ordem dele (Fonte → Cor → Brilho → Resolução → Tela dividida → Contorno → Contato com a contagem 5:00 → Temporização → Calibração → Proteções → Câmera → Câmera virtual → Centro → Prévia → Estado), pulo adaptativo da prévia (conversão > 8 ms pula 2 atualizações). Print em `teste-02/print_v11_unica.png`. **Custo médio +0,75–1,04 ms/quadro; p90 fim a fim 39,97–47,93 ms nesta VM (duas janelas: 30,20 ms)** — investigado: PPM pior que Pillow; mesmo sem prévia a janela custa ~+5 ms na cauda (thread Tk + Xvfb nesta VM de 1,5 CPU); o E7 decide no PC do Tony (6 núcleos, Windows nativo). Modo antigo atrás de `--duas-janelas`. Ver `RELATORIO_TESTE11.md` §6 + `testar_janela_unica.py` + `resultados_janela_unica*.json`.

## v1.2 (R-C9) — o que ficou da v1.1 (2026-12-05 ~06:30)

Ver `teste-02/indicadores/RELATORIO_TESTE11.md` §8.

- [ ] **E7 — Teste ao vivo no PC do Tony** — único item que fecha v0.4 até v1.2 (ver acima).
- [x] **v1.2 — Detector de perfil (full-range)** — RESOLVIDO 2026-12-05 (E-V12-1): **REJEITADO** — o full-range piora no perfil: caixas v01 68,0% (curto 89,5%), v03 100% (100%), v07 0,0% (curto 81,0%); landmarks no recorte v03 full 8,0/13,5/6,5% (curto 25,0/38,5/5,5%), v07 full 0% (curto 0,5/5,5/14,0%). Os dois caminhos funcionam (mediapipe 1.3.0 aceita o full-range; TFLite direto via ai_edge_litert 2.4.1, IoU médio 0,88 contra a task) — o problema é o MODELO, não a plumbing. Aceitar o limite (igual ao AICONTACT — trava de cabeça, plano B cobre em warp/geometric). Correções metodológicas registradas no relatório: a "detecção %" do harness é cobertura com reuso (pular=1), não taxa direta por quadro (v03 8,0%, v07 28,5% sem reuso); o braço VIDEO subconta landmarks no recorte (o IMAGE é a medida direta). Nada adotado no programa.
- [x] **v1.2 — Câmera virtual própria no PC do Tony** — DOCUMENTADO 2026-12-05: roteiro E7 §4 com o passo a passo de compilar/instalar/validar/trocar o backend — só depois do E7 (`teste-02/camera-virtual/` pronto, nada compilado aqui).
- [x] **v1.2 — Gravação 1920 por padrão** — DECIDIDO 2026-12-05: fica False por padrão; só vira padrão se o E7 medir p90 < 33 ms com ela ligada (roteiro E7 §2.1).
- [x] **v1.2 — p90 da janela única no PC do Tony** — CONTINGÊNCIA PRONTA 2026-12-05 (E-V12-2): `previa_largura` + `previa_intervalo_ms` no config e na linha de comando (`--previa-largura`, `--previa-intervalo-ms`); medido nesta VM (v04, 300 quadros): base 640/33 p90 46,76 ms; 480/33 38,24 ms; 640/66 39,86 ms; 480/66 37,57 ms; 320/66 36,84 ms — economia de ~7–10 ms, nenhuma variante chega a 33 ms aqui; padrão continua 640/33 (desligado). Se o E7 estourar lá também: primeiro 480/66, depois 320/66 — sem voltar para duas janelas.
- [x] **v1.2 — INSTALACAO.md (adendo do Silvio, 2026-12-05 ~06:37)** — FEITO 2026-12-05: documento completo em `teste-02/programa/INSTALACAO.md` + cópia idêntica no repositório (md5 `3901c233…`). Procedência verificada: `face_landmarker.task` byte-idêntico ao download oficial do Google (md5 conferido); `warp.onnx` do Icontact (MIT). Modelos já estão no repositório desde o commit original (`3f1e7f4`) — o upload da v1.2 não acrescenta peso nenhum. `verificar.py` resgatado (faltava no teste-02) e testado com a v1.2.

## v1.3 (R-C10) — o que ficou da v1.2 (2026-12-05 ~07:00)

Ver `teste-02/indicadores/RELATORIO_TESTE12.md` §6.

- [ ] **E7 — Teste ao vivo no PC do Tony** — único item que fecha v0.4 até v1.2 (ver acima). — **SUPERADO PELO REDIRECIONAMENTO (R-C10, 2026-12-05 ~16:07):** o E7 do Python não será executado; o teste ao vivo passa a ser do programa C# quando ele existir (etapa E8 do plano de desenvolvimento, teste-03). A linha não foi apagada — é o registro da decisão. A preparação feita (roteiro E7, `medir_e7.py`, `rodar_e7.bat`, pacote `camera-virtual/`) serve ao C# com adaptação.
- [N→C#] **v1.3 — Câmera virtual própria no PC do Tony** — compilar/instalar/validar DEPOIS do E7 (`teste-02/camera-virtual/` pronto, roteiro E7 §4). — **REDIRECIONADO PARA O C# (R-C10):** não vira [x] no Python; entra no programa novo (etapa E5 do plano, UnityCapture MIT, interop C#).
- [N→C#] **v1.3 — Gravação 1920 por padrão** — só depois do E7 medir o custo ao vivo (aqui fica False). — **REDIRECIONADO PARA O C# (R-C10):** no programa novo entra **1920×990 @30 por padrão** (valor exato dele, A61), com a ressalva medida (p90 37→73 ms na v1.1 — só fica ligado de fato se o teste ao vivo medir p90 < 33 ms com ela ligada).
- [N→C#] **v1.3 — Harness: registrar as duas taxas de detecção** — a cobertura com reuso (a "detecção %" de hoje, que o programa de fato entrega) e a taxa direta por quadro (sem reuso), para não confundir as duas leituras (correção E-V12-1 §1.1). — **REDIRECIONADO PARA O C# (R-C10):** o harness do programa novo registra as duas leituras desde o começo (etapa E7 do plano).
- [N→C#] **v1.3 — `medir_e7.py`: flags `--previa-largura` e `--previa-intervalo-ms`** — hoje ele fixa o `sys.argv` e a contingência no E7 só entra pelo `config.json`. — **REDIRECIONADO PARA O C# (R-C10):** o medidor do programa novo já nasce com as flags de prévia (e com `--largura/--altura`, ligar `gravacao_1920` e registrar a configuração em vigor — lacunas da AGENDA §4.2).

## v1.3 (R-C10) — CONGELAMENTO DO PYTHON v1.2 E REDIRECIONAMENTO PARA C# (2026-12-05 ~16:07)

Ver `teste-02/indicadores/RELATORIO_TESTE13.md` (relatório de passagem, §0–§8).

**Decisão do Silvio (2026-12-05 ~16:07):** o nosso vai para a MESMA
tecnologia dele — C# Unity. O programa novo é refeito do começo, do
zero, com tudo igual ao dele (funções, layout, botões e posições dos
botões, informações — só o nosso código será um pouco diferente, para
não ser 100% o código dele). O programa novo é outra rodada, com outro
coordenador (teste-03, `PLANO_DESENVOLVIMENTO.md`, etapas E0–E9).

**Python v1.2 — CONGELADO como referência medida (não mexer mais).**
Verificado na R-C10: `contato_visual.py` e `janela_controle.py` com
diff ZERO contra os backups `contato_visual_v12.py` /
`janela_controle_v12.py` (md5 `cbe50a71…` / `65295edc…`); mtimes 09:34
(antes da rodada); VERSAO = "1.2"; não existe `CORRECAO_V13.md` nem
`resultados_teste13.json` (a frente C foi parada antes de terminar e
não alterou o código); o log `contato-visual.log` gerado pelas
corridas foi removido. Os 18 buracos B1–B18 (`BURACOS_V12.md`: 2 QUEBRA,
4 DEGRADA, 8 COSMÉTICO, 4 NÃO TESTÁVEL AQUI) ficam registrados como
defeitos do Python congelado — a correção deles no Python não acontece;
o C# nasce sem eles.

**Os 8 DIFERENTE são a base da especificação C# (não [x] aqui).**
Auditoria de paridade v2: 72 parâmetros 52 IGUAL / **8 DIFERENTE** /
0 FALTA / 1 DESCONHECIDO / 11 N/A — os números NÃO mudam (o Python
continua DIFERENTE). No C# eles entram iguais desde o começo, com os
valores exatos dele (`RELATORIO_TESTE13.md` §4.4): (1) métrica do olho
aberto `Quaternion.Angle − 80`, landmarks 190/133/159, fecha > 90° /
reabre < 85°; (2) offsets centrados `(xAxisOffset − 3)` /
`(yAxisOffset − 3)`; (3) RGB das lentes #B46323 / #B0B88F / #B1C2D2 /
#9CACAF com o mecanismo de sprite claro por cima da íris; (4)
resoluções Low 2 MP / Medium 3 MP / High 4 MP; (5) gravação 1920×990
@30 por padrão; (6–8) 3 modelos separados — `face_landmark` 1.212.479 B,
`iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B;
+ bônus `expandEyes` aditivo (+0,25/+0,40 na esclera, +2,0 no
delineador/máscara, íris sem mudar). Ressalvas medidas que a decisão
não apaga: 4 deles já tinham sido investigados na v1.0 e NÃO adotados
com número (métrica do olho aberto erra 9–12%; 1080p já passa de 33 ms
em luz fraca; gravação 1920 estourou o p90 de 37→73 ms; separar os
modelos só reembalaria os mesmos bytes) — medir no C# e decidir com
número, sem reverter unilateralmente.

**O que foi feito na R-C10:** verificação end-to-end (18 buracos),
auditoria de paridade v2, agenda (16 itens únicos), pilha/tecnologia
(9 camadas) e esta especificação de passagem. **O que foi parado:**
a correção Python (frente C). **O que NÃO vai para o C#:** pagamento
(trial/PayPal/IAP/Termos/conta), debug `ModalButton`, nada copiado
dele (A8). **O que só o teste ao vivo fecha (agora no C#, etapa E8):**
câmera virtual própria, p90 final, escala do `distanceBuffer`.
