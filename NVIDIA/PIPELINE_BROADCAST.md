# Pipeline do NVIDIA Broadcast Eye Contact (Maxine) — e como adaptar para o nosso projeto CPU

Data: 2026-12-04. Português simples, sem inventar.

**Regra deste documento:** tudo que vem de fonte pública traz a fonte.
Tudo que não foi encontrado em fonte pública está marcado como **DESCONHECIDO**.
Nada do modelo proprietário Maxine foi extraído, copiado ou reutilizado:
os modelos nem estão no instalador do Broadcast v2.3.0 — chegam por OTA
depois de confirmar uma RTX (ver `inspecao-broadcast/INSPECAO_BROADCAST.md`).
O objetivo aqui é entender o **passo a passo** e copiar a **ideia**, não o código.

**Para quem é:** Tonny. PC: Xeon E5-2630 v3, RX 580 8 GB, 16 GB RAM,
Windows 10/11 sempre, sem NPU, sem RTX, não troca a placa.
Nosso projeto: `v0.3.1/` — MediaPipe Face Landmarker + `warp.onnx`
(base icontact) + modo Geometric + câmera virtual do OBS, só CPU.
Meta: abaixo de 33 ms por quadro.

---

## Fontes usadas (o que cada uma realmente diz)

| # | Fonte | O que ela diz (resumo) |
|---|---|---|
| F1 | Blog técnico NVIDIA, "Improve Human Connection in Video Conferences with NVIDIA Maxine Eye Contact", 2023-01-12 — https://developer.nvidia.com/blog/improve-human-connection-in-video-conferences-with-nvidia-maxine-eye-contact/ | A descrição mais completa do pipeline: eye patch, landmarks 2D + pose 6DOF, normalização pela pose, recorte 256×64, encoder-decoder desembaraçado, blending de volta, cone de ~20°, queda suave, piscada/oclusão, latência < 5 ms com TensorRT, treino com ~4 milhões de imagens (25% sintéticas). |
| F2 | Docs NVIDIA Maxine NIM, Eye Contact — Overview — https://docs.nvidia.com/nim/maxine/eye-contact/1.0.0/overview | Mesma arquitetura em resumo: patch extraído pelo face tracking, pose entra na rede, encoder estima o olhar + embeddings, decoder redireciona, blending com transformação inversa. Plataforma: CUDA + TensorRT + Triton. |
| F3 | Docs NVIDIA Maxine AR SDK — Using the AR Features, Eye Contact — https://docs.nvidia.com/maxine/ar/1.1.0/API/Architecture/using-ar-features.html | Como chamar o recurso: `GazeRedirection`, modos Gaze Estimation (só estima, `GazeRedirect=false`) e Gaze Redirection (`=true`, devolve a imagem inteira corrigida). Só **um rosto** por quadro. Saídas: vetor de olhar (pitch, yaw em radianos), landmarks, pose da cabeça (quaternion), translação da cabeça. Look Away aleatório opcional e Range Control. |
| F4 | Docs NVIDIA Maxine AR SDK — Properties for Eye Contact — https://docs.nvidia.com/maxine/ar/1.1.0/API/Architecture/properties.html | Os parâmetros exatos: `BatchSize` máx. 1, landmarks 68 ou 126, `DetectClosure` padrão **ligado**, `EyeSizeSensitivity` 2–5, `UseCudaGraph`, `EnableLookAway`, e todos os limiares de pitch/yaw (ver passo 8). |
| F5 | Docs NVIDIA Maxine NIM — Advanced Usage — https://docs.nvidia.com/nim/maxine/eye-contact/1.0.0/advanced-usage | Os mesmos parâmetros na versão NIM (servidor): `temporal`, `detect_closure` (padrão 0 no NIM), `eye_size_sensitivity` 2–6 (padrão 3), `enable_lookaway`, limiares (ver passo 8). Modelos baixados do NGC na primeira execução do container. |
| F6 | Ganin et al., DeepWarp (ECCV 2016) — https://arxiv.org/abs/1607.07215 | A família "warp": rede que recebe o recorte do olho + ângulo desejado e devolve um **campo de fluxo** (para onde cada pixel vai) + correção de brilho, em grossa-para-fina. É a ideia ancestral do nosso `warp.onnx`. |
| F7 | Isikdogan et al., "Eye Contact Correction using Deep Neural Networks" (ECC-Net, Intel, 2019) — https://ar5iv.labs.arxiv.org/html/1906.05378 | O modelo "warp por olho" feito para CPU: recorte de **um olho só**, redimensionado para **64×32**, rede encoder-decoder estilo U-Net que devolve **campo de fluxo (2 canais) + mapa de brilho (1 canal)**. Sem ângulo de entrada na inferência (o alvo é sempre o centro). Mecanismos de controle (força, distância, pose, abertura do olho) + filtro temporal alfa-beta sobre o campo de fluxo. Treino bidirecional, olho esquerdo espelhado para virar direito. Roda em tempo real em CPU comum. |
| F8 | Hsu et al., "Look at Me!" (2019) — https://people.cs.nycu.edu.tw/~yushuen/data/LookAtMe19.pdf | Variante warp: CNN que calcula o campo de fluxo para deslocar os pixels da região dos olhos, com perdas para preservar a forma do olho/pálpebra e a cor ao redor. |
| F9 | NVIDIA Broadcast 1.4 (jan/2023) — https://www.nvidia.com/en-in/geforce/news/jan-2023-nvidia-broadcast-update/ | Eye Contact lançado no Broadcast 1.4 (beta). "Os olhos mantêm a cor natural e as piscadas, e há um recurso de desligamento caso você olhe para longe demais." |
| F10 | Inspeção local do instalador v2.3.0 — `inspecao-broadcast/INSPECAO_BROADCAST.md` | Instalador 198.199.864 bytes, SHA256 `c59e4bcb…`, 7-Zip SFX, 283 entradas (265 arquivos + 18 diretórios) / ~700 MB descompactados, **nenhum `.onnx`/`.trt`/`.pt`**. Modelos chegam por OTA. UI Electron + `NvBroadcastCore.dll` (3 MB) + câmera virtual própria (~563 KB) + OpenCV 4.10 (72 MB). |

---

## 1. O pipeline do Broadcast / Maxine, passo a passo

São **10 passos**. Os passos 1–6 são "achar o olho e medir para onde ele olha".
Os passos 7–8 são "a rede que corrige". Os passos 9–10 são "devolver e sair".

```
Webcam (até 1920x1080 @ 30 fps, Windows, RTX)
  |
  v
[1] Captura do quadro
  |
  v
[2] Detecção do rosto (face detection) — 1 rosto, o maior
  |
  v
[3] Landmarks 2D (68 ou 126 pontos) + confiança de cada ponto
  |
  v
[4] Pose da cabeça 6DOF (quaternion + translação)
  |
  v
[5] Normalização do rosto pela pose
  |
  v
[6] Recorte do eye patch: 256 x 64 px, UM recorte com os DOIS olhos
  |
  v
[7] Rede encoder-decoder desembaraçada: estima o olhar + embeddings,
      gira SÓ o fator "olhar" e REGENERA o patch inteiro
  |
  v
[8] Controles: faixa de ~20°, queda suave, piscada/oclusão, look away,
      filtro temporal
  |
  v
[9] Blending do patch corrigido de volta no quadro (transformação inversa)
  |
  v
[10] Saída: quadro corrigido -> câmera virtual do Broadcast
       -> Zoom / Meet / Teams / OBS (o app aparece como "NVIDIA Broadcast")
```


### Nota da Rodada 33 — o passo que faltava no diagrama: ligar os buffers

O diagrama de 10 passos acima mostra o que acontece **dentro** de cada efeito
(o GazeWarp, do passo 1 ao 10). Mas antes de rodar qualquer efeito, o grafo
**liga os buffers** de cada nó — e isso não estava no diagrama. A Rodada 33
provou (item 59, `INSPECAO_BROADCAST_RODADA33.md` §3.1) que o ligador do
grafo por quadro (`1453e0`, 0x1458a7/0x1458b0, e o Run de nível superior
`149c80`, 0x14a340/0x14a349/0x14b06c) escreve, para cada nó, `+0x50` (Src) e
`+0x58` (Dst) a partir das entradas de ligação de 0x18 bytes (`+0` = Src,
`+8` = Dst, `+0x10` = flag) — e que o Dst do nó atual vira a Src do próximo
nó (encadeamento). Ou seja, a ordem por quadro é:

```
ligar os buffers (1453e0/149c80: Src/Dst de cada nó)
  → resolver a Src de reserva, se preciso (147700/1478c0)
  → rodar o efeito (slot 6: GazeWarp 168a60, Blur 15b450, AIGS 159af0, SuperRes 16f5e0)
  → encadear: Dst do nó atual = Src do próximo
```

No nosso projeto (v0.4, item V0.4-1): uma função `bind_frame(src, dst)`
chamada antes do `run`, com a regra "Dst do estágio anterior = Src do
próximo" — hoje o v0.3.1 passa o quadro direto ao warp, sem esse passo
explícito.

**Nota do "Mode" (Rodada 33, item 64):** o parâmetro "Mode" do GreenScreen
é um enum 0–3 no SDK, mas o call site do AIGS o booleaniza (`setne`):
só 0 (Quality) e 1 (Performance) chegam ao NvVFX. O mesmo nome "Mode" é
usado pelo frame-gen e pelo SuperRes, cada um com o seu significado —
não generalizar. Para o nosso warp, o equivalente é um toggle
qualidade/performance (V0.4-3).

### Nota da Rodada 34 — P3 espúrio, família lazy de 27 stubs, contador 300 e mapa de Mode do frame-gen

A Rodada 34 (`INSPECAO_BROADCAST_RODADA34.md` §3) fechou quatro pontos que o diagrama precisava: (1) **P3 ESPÚRIO (item 82, C12):** o VA `0x1802867d5` da 'tabela de 48 thunks' é um erro de leitura — a primeira série de registos está em `0x1802865d5` (ficheiro `0x2851d5`); não há tabela de thunks em `.rdata`, só unwind/handler do `__CxxFrameHandler4`. (2) **Família lazy (item 80):** 27 stubs lazy NvVFX/NvCVImage **(C91 (40): a sub-família é 27; a família completa é 64 — 27 NvVFX/NvCVImage + 13 NvAR + 24 cu)**. (3) **Contador 300 (item 81):** o contador com teto de 300 vive em `0x151410` (frame-gen), não no seu chamador. (4) **Mapa de Mode do frame-gen (itens 76–81, C11):** `16ac60` é Relighting, não SuperRes; o SuperRes não tem 'Mode'; o Mode 3 é inalcançável em qualquer lugar (só 0/1 no handle e 2 no GreenScreen interno).

No nosso projeto (v0.4): não procurar tabela de thunks onde só há unwind-info; contar os stubs lazy por família (NvVFX/NvCVImage, NvAR, cu); e mapear o 'Mode' por efeito, sem generalizar (ver Nota da Rodada 33).

### Nota da Rodada 35 — quem carrega o Core (e o que isso muda no diagrama)

A Rodada 35 resolveu o pendente maior da 34 (item 92,
`INSPECAO_BROADCAST_RODADA35.md` §3.1): quem carrega o
`NvBroadcastCore.dll` é o addon nativo Node
**`NvBroadcastBackendComm.node`** (1.391.104 B), carregado pelo `main.js`
do `app.asar` via `require(backend_node_path)`. O `.node` carrega o Core
dinamicamente (`LoadLibraryExW` + `GetProcAddress`) numa **thread em
segundo plano** (loader `0x4e6f0`; HMODULE guardado em singleton+0x18) e
resolve 7 das 10 exportações `NVMXNCLT_*` (Initialize com struct
`{1, 1000, 1000}`, SetObject, GetObject, GetUint64, SetUint32,
SetCoreBackendMetadata, Uninitialize). O JS nunca nomeia o Core — zero
ocorrências de `NvBroadcastCore` no asar inteiro. E o filtro de câmera
virtual (`NvVirtualCameraFilter_x64.dll`) fala com o Core por **memória
compartilhada** (`NvMxnCltShmConsumer`), não por LoadLibrary.

No nosso projeto (v0.4, item 93 do PLANO §7.3): carregar o modelo ONNX
numa thread à parte, com um validador "modelo carregado?" (erro distinto
se não carregou) e só aceitar comandos depois do init — o mesmo desenho
do `.node`, sem travar a UI.

**Nota do FaceTrack (Rodada 35, itens 108–116):** o Broadcast rastreia o
rosto com um nó próprio (`NvMaxineFaceTrack`, 0x858 B) que detecta a caixa
do rosto, calcula o centro, **suaviza o centro temporalmente** (anel de
amostras, média/desvio-padrão, mistura exponencial α=1/20 ou 1/40,
limiares 0.2/0.08) e escolhe a escala de processamento por **bucket**
(3/4, 2/3, 1/2, 1/3) conforme o tamanho do rosto. Os landmarks são
**fixos em 68** no cliente (a fábrica escreve `0x44` em `+0x158`) — e a
**normalização pela pose NÃO está no Core** (0 ocorrências de
`quaternion`; só translação da cabeça chega ao cliente): ela vive dentro
do `nvARPose.dll`/modelo. Para nós: suavizar o centro do recorte com o
mesmo desenho (item 90) e usar só 68 dos 478 pontos do MediaPipe
(item 92); a nossa normalização pela pose continua sendo a receita
pública Sugano/Zhang (experimento 3 da v0.4).

### Nota da Rodada 36 — a detecção agora está fechada de ponta a ponta

A Rodada 36 fechou o último elo da cadeia detecção → landmarks (`INSPECAO_BROADCAST_RODADA36.md` §3.1): o FaceDetect tem vtable própria (`0x180247640`), slot 1 cria o efeito `"FaceBoxDetection"` (`NvAR_Create`), slot 2 configura (ModelDir → CudaStream → **`Temporal = 1`** → Load) e o Run liga o array de caixas de saída e chama `NvAR_Run`. O FaceTrack sabe quem escreve o seu `+0x648` (o slot 1 do Upscale, via `NvVFX_CreateEffect`) e quem chama os seus slots 8/14 (`13f850` e `14c1b0`); o slot 7 só corre via tail-call do slot 8. O byte `+0x1ad` do GazeWarp é o `EnableLookAway` — e o reload por quadro **não** o reaplica, só o `EyeSizeSensitivity`: um toggle de lookaway em runtime só vale depois de reconstruir o grafo. As 12 tabelas de resolução são um lookup pré-computado (4 buckets 3/4, 2/3, 1/2, 1/3) com fallback racional — nunca estendido em runtime. E o carregador do `.node` está fechado: o prefixo é o directório do exe (`ui\`), sem fallback, e o caminho final do Core é `...\ui\NvBroadcastCore.dll` — com a discrepância de o instalador só trazer o Core em `nv\`. No nosso projeto (v0.4, itens 94–97 do PLANO §7.3): parâmetro que não passa pelo reload por quadro espera a reconstrução; detecção com `Temporal` = 1; tabela de resoluções pré-computada + fallback; caminho do modelo resolvido a partir do exe **com** fallback.

### Nota da Rodada 37 — o fps chega ao preset pela config da app, o executor não re-executa o slot 2, e o caminho do Core é plano

A Rodada 37 provou a hipótese fps 30/60 da Rodada 36 (`INSPECAO_BROADCAST_RODADA37.md` §3.1): o slot 14 do FaceTrack escolhe o preset por vizinho mais próximo sobre o fps (chaves 30 e 60), e o fps vem do payload de vídeo da app — app JS → .node (caso 7) → SetObject(36) → worker do Core → `singleton+0x3058/+0x305c` **(C286 (42))** → reconfiguração live → preset. O copy-ctor do FaceTrack (`13d790`) e o cloner (`13fc00`) estão confirmados, e o `126460` é o orquestrador de reconcile/rebind do grafo (fresh/incremental/resolution-retarget). O executor **não** re-executa o slot 2 depois de uma mudança de parâmetro — só um reconcile completo o faz — o que **confirma** o item 94 da v0.4 (PLANO §7.3): um toggle de lookaway em runtime só vale depois de reconstruir o grafo. O caminho do Core está fechado: o script de instalação NVI2 **achata** `ui\` e `nv\` num único directório (`%ProgramFiles%\NVIDIA Corporation\NVIDIA Broadcast`) — não há `ui\` instalado, e a discrepância da Rodada 36 não existe (C31/C32). O thunk `0x21b5d0` é inalcançável a partir do Core (zero referências estáticas; 140 thunks irmãos na mesma situação **— C92 (40): o regex estrito encontra 202 sequências, não 140; a conclusão mantém-se**). O range do `QualityLevel` é público (0–4, 8–11, 12–15, 16–19, 21, 23; default 21 = `STREAMING_MEDIUM`), confirmado no Core. O objecto central do MTC Core tem o papel fechado mas o nome C++ continua DESCONHECIDO; a struct do thread offline (0x170 B) está mapeada; o helper `0xf66bc` é CRT do VS2019, não código do app; o mapa das 19 SetObject directas está fechado (e `eyeContact` = tipo 8 na tabela de efeitos do `.node`); a cadeia do ModelDir chega até ao slot 2, mas quem chama o slot 2 do FaceTrack e de onde vem o valor continuam DESCONHECIDOS. No nosso projeto (v0.4): o fps da câmara deve fluir da config para o preset (não ser lido do quadro em runtime); parâmetro que não passa pelo reload por quadro espera a reconstrução (confirmado); caminho do modelo resolvido a partir do exe **com** fallback; e validar o range de qualquer parâmetro antes de aplicar (o setup do Broadcast não valida o QualityLevel).

### Nota da Rodada 38 — o `+0x00` é um flag de origem, o fps vem da config com omissão 30/1, e o slot 3 do VSR escreve o QualityLevel

A Rodada 38 (`INSPECAO_BROADCAST_RODADA38.md` §3) fechou o formato de vídeo por dentro: o campo `+0x00` do struct de formato é um flag de origem — 0 = formato da câmara live, 1 = formato da fonte de fundo — escrito só pelo `BackgroundSourceSwap` (`12b5b0`), que é o worker que troca a fonte de fundo quando o utilizador escolhe uma imagem ou um vídeo de fundo. O singleton da superfície de entrada regista as superfícies do preset (4 imagens BGRA/U8, preenchidas a preto opaco) num registo tudo-ou-nada. O fps chega ao preset a partir da config da app, verbatim, com omissão 30/1 — não há nenhuma constante 30000/1001 no programa **(C93 (40): ERRADO em parte — a constante 30000 ocorre 5× como timeout/campo de struct (fns `0x2af0`, `0x2b30`, `0x12f330`, `0x191760` ×2), nunca como fps; 1001 ocorre 0×; a conclusão (fps 30/1) mantém-se)**. E o slot 3 do nó VideoSuperRes escreve o QualityLevel (e o Strength, com clamp [0,1]) — o default de fábrica 21 pode ser sobreposto em runtime, embora a app 2.3.0 nunca o faça. No nosso projeto (v0.4): o fps da câmara deve fluir da config para o preset (não ser lido do quadro em runtime); validar o range de qualquer parâmetro antes de aplicar (o setup do Broadcast não valida o QualityLevel); preencher o buffer composto a preto opaco após (re)alocar; e usar um flag de origem para distinguir o formato da câmara live do formato da fonte de fundo.

### Nota da Rodada 39 — o ModelDir vem do sistema OTA e é copiado em todos os níveis; o QualityLevel passa em bruto; os números do STED não são os do Maxine

A Rodada 39 (`INSPECAO_BROADCAST_RODADA39.md` §3) fechou a origem do valor do ModelDir: os caminhos dos modelos vêm do sistema OTA da NVIDIA, resolvidos uma vez por dispositivo numa tabela de 15 slots × 260 caracteres, copiados por inteiro para cada novo objecto de grafo **(C210 (40): o destino da cópia do blob é o node-manager (`*(grafo+0x58)`), não o grafo)**, e despachados por nome de efeito (`0x144d80`) para o slot 2 de cada nó — que os copia de novo para os seus sub-nós. Nenhum nível passa o ponteiro da string sem cópia. O QualityLevel é carregado em bruto do campo `+0x188` e passado a `NvVFX_SetU32` sem nenhuma validação de gama no Core — a validação, se existir, vive no efeito NvVFX. E os números do STED (entrada 128×128 de face completa) foram verificados contra o artigo e refutados como números do modelo Maxine embarcado, que usa um único remendo 256×64 com os dois olhos juntos. No nosso projeto (v0.4): resolver os caminhos dos modelos uma vez no arranque e passá-los por cópia a cada efeito (nunca passar o ponteiro sem cópia); validar o range de qualquer parâmetro no setter antes de aplicar (o Core não valida o QualityLevel); e não usar os números do STED como especificação do modelo embarcado.



### Nota da Rodada 40 — Lookaway fechado como negativo, chamador do VSR slot 3 encontrado, cooldown de latência é 120 s

A Rodada 40 (`INSPECAO_BROADCAST_RODADA40.md` §0–§2, 51 frentes A–AY) fechou o lookaway como negativo — nenhum escritor de `blob+0x40 ≠ 0` existe em todo o Core, por isso o lookaway nunca é enviado ≠ 0 ao NvAR (item 353; o candidato da R39 tinha o offset errado, C76). O chamador do slot 3 do VideoSuperRes foi encontrado (`0x14c1b0`, itens 247/358) e o `0xf1cef` é um dispatcher de jump-table de 6 vias, sem loop (item 249, C77). Os contratos de `136910`/`121000`/`128380` e de `1206f0` foram resolvidos (itens 254/350, 255/357) e o `+0xd0` é o struct de formato. O gateway MCP local foi mapeado (`127.0.0.1:18100–18109`). E o cooldown de latência é 120 s, não 60 s (C94, item 411): o portão em `1286a0` exige `(now_ns − last_ns)/60.000.000.000 >= 2`. No nosso projeto (v0.4): nenhum efeito directo — as correcções C76–C277 alimentam os mestres e o índice; o lookaway negativo confirma que o nosso parâmetro equivalente não precisa de escritor fora do setup.

### Nota da Rodada 41 — Os olhos são um invólucro fino em volta de um efeito fechado; nenhum peso no instalador; OTA dispara 1×; offline falha seco sem os modelos

A Rodada 41 (`INSPECAO_BROADCAST_RODADA41.md` §3, 5 frentes) respondeu à pergunta principal — como ele faz os olhos: o Core não faz os olhos. O quadro entra inteiro, o FaceTrack entrega imagem (não landmarks), o GazeWarp entrega a imagem inteira ao `GazeRedirection` dentro do `nvARPose.dll`, e lá dentro acontece tudo: 68 landmarks, pose 6DOF, normalização, um único remendo 256×64 com os dois olhos juntos, rede que regenera o patch em vez de deslocar pixels. Não há fórmula olhar→px no host; o efeito reduz-se progressivamente e desliga-se além de 20°/30° (olhar) e 15°/25°/25°/30° (cabeça). A F1 confirmou que não há nenhum peso no instalador (0 ficheiros de modelo em 283 entradas). A F2 resolveu o OTA: dispara uma só vez, na primeira inicialização do Core, e quem baixa é o utilitário, na instalação — o Core só resolve caminhos via `nvngx.dll`. A F3 fechou o offline: não tem carregador próprio, usa o mesmo `setEffectCombinations` do live e falha seco sem GPU RTX, sem as DLLs do SDK e sem os modelos nos diretórios de slot OTA. No nosso projeto (v0.4): 9 acções de tradução CPU no relatório §3.0 (Run magro, expor pitch/yaw, suavizar o centro com guarda de desvio-padrão, não parar sem rosto, olho mínimo parametrizável, patch único 4:1 como arquitectura futura, centros dos olhos como média de 4 pontos, curva em S na queda, documentar parâmetros a quente vs. setup) — entram no `CHECKLIST_NOSSO.md` com as fontes.


### Nota da Rodada 42 — Censo instalador-vs-instalado (265 = 117 + 144 + 4), 0 pesos, handshake Verify resolvido, mutex sem log

A Rodada 42 (`INSPECAO_BROADCAST_RODADA42.md` §3, 6 frentes) fechou o mapa instalador-vs-instalado por censo com fecho aritmético: 265 arquivos = 117 instalados como estão + 144 que só existem durante a instalação + 4 órfãos que nunca chegam ao disco (o 4.º é novo). A conclusão formal dos pesos: 0 ficheiros de modelo no payload, re-verificada com listagem nova (0 diffs em 284 blocos) — e a única ressalva (a `NVPrxy32.dll`) foi fechada na mesma rodada por verificação de secção. A listagem da R41 §6 resolveu o handshake Verify (a extensão espera; o Core só cria e sinaliza `_0`; o mismatch real é por-feature) e os mic profiles + a origem do `model_path` (scan de `.trtpkg` por directório). Os olhos fecharam os 3 restos: o mutex do GazeWarp não loga nada (stringstream morto, Run continua em aberto) e ninguém lê as saídas do olhar fora do Core (o `.node` só pede estado/quadro do preview). O housekeeping reparou as 53 linhas §4 truncadas (0 restantes) e adjudicou D4 (`memSpace` é 1/0/1/2) e D5 (o worker caso 36 escreve no singleton). No nosso projeto (v0.4): as 9 traduções CPU do OLHOS §7 da R41 entraram no `CHECKLIST_NOSSO.md`; as 6 novas desta rodada (não copiar o fail-open do mutex, distinguir os 3 códigos de espera, wrappers de trace, sync por eventos, vinheta que segue o rosto, expor pitch/yaw) juntam-se a elas como follow-up.

### Nota da Rodada 43 — Por que 68 landmarks e por que QualityLevel 21; `skipotadownload` é leitura morta; provedor CUDA resolvido; fade e matriz provados negativos no Core

A Rodada 43 (`INSPECAO_BROADCAST_RODADA43.md` §3, 6 frentes) respondeu às duas perguntas do roteiro. L2: o 68 nasce num só lugar — um literal `0x44` no ctor embutido do GazeWarp, na fábrica `13bbc0`; é a propriedade `NvAR_Parameter_Config_Landmarks_Size` do AR SDK (68 ou 126), e o 68 é o esquema Multi-PIE/iBUG 300-W, a variante menor — o efeito só precisa de pose + olhos, e os 58 pontos extra do 126 custam inferência sem mudar a pose nem o patch. O 68 é enviado uma só vez no setup, e se falhar o setup aborta; não há nenhum buffer de landmarks no Core. L3: 21 = `STREAMING_MEDIUM`, o modo do VFX SDK para webcam/streaming, cravado a literal em 7 sítios independentes, sempre com `Strength = 0.5f`, e ninguém decide em runtime nesta build — o único emissor ao NvVFX é o setup do VSR, condicionado à dirty flag, e as duas rotas que poderiam mudar o valor são latentes, sem remetente. A listagem da R42 §6 fechou 8 dos 9 alvos: `skipotadownload` é uma leitura morta (o valor é lido, nunca testado — o download corre sempre que o gate RTX+driver passa); o `FeatureVersionList.txt` só é lido em modo `--offline`, que ninguém passa na instalação; o `RunTimeConfig` escreve `auto_launch_on_reboot` e o `SetInstallDirPermissions` abre o DACL do `%ProgramData%`; as duas cópias de `MaxineThinClientExt.dll` diferem só em CheckSum + assinatura. A triagem do §0(f) resolveu 16 perguntas e 4 como negativas: memSpace confirmado pelo header público (0=CPU, 1=GPU, 2=PINNED), CAE4↔CAO2 é o mesmo `std::deque<double>`, o CSTMGR tem 3 estados (o 4 não existe), e quatro nomes C++ provados irrecuperáveis no binário. Os olhos fecharam os 3 restos: o provedor CUDA é o loader próprio do Core (só Driver API `cu*` via `nvcuda.dll`, sonda de stub, CUDA ≥ 12.0); os 26 nomes JS do `.node` mapeados e os 7 sítios de `GetObject` ligados aos métodos de preview (estado por polling, quadro por tick de 15 ms, captura = re-encodificação do último quadro em BMP base64); D-OLHOS-2 fechado (sensibilidade 2–6, defeito 3); fade e matriz de normalização provados negativos no Core — vivem dentro do `nvARPose.dll`. No nosso projeto (v0.4): 22 entradas novas [ ] no `CHECKLIST_NOSSO.md` (md5 `72ac3589…`) — entre elas, resolver funções em runtime com tabela de versões e fallback explícito, separar estado/quadro/fotografia, copiar a assimetria de erros do Run, e definir e medir os NOSSOS limiares de fade e matriz de normalização.

### Nota da Rodada 44 — Por que presets de fps 30/60 (ninguém decide — a câmara decide, o Core quantiza); dois ligadores, não um; o lookaway É enviado (premissa da R40 invertida); GetPreviewState resolvida; stub 36 corrigido

A Rodada 44 (`INSPECAO_BROADCAST_RODADA44.md` §3, 6 frentes) respondeu às três perguntas do roteiro. L4: ninguém "decide" 30 vs 60 — o fps é a taxa do modo de câmara escolhido pelo utilizador (lista de modos do hardware; os 5 presets da UI são todos 30 fps e servem só como constrangimentos iniciais de pré-visualização); o Core quantiza para o preset interno mais próximo numa tabela de exactamente 2 entradas no slot 14 do FaceTrack (`0x161920`: 30→25/20/30/0.2f/0.08f, 60→50/40/60/0.2f/0.08f; empate fica em 30); a cadeia completa vai do JS (`CoreCommApi`) ao ctor caso 7, à state machine caso 7 (struct 0x50 B), ao `SetObject(36)`, ao worker caso 36 (halving de frame-gen — C303 corrige o palpite "resolução VSR ímpar" da R40-AU), ao grafo e ao dispatcher `0x14c1b0` (gate `den != 0`, `fps = num/den`). L5: não há UM ligador, há DOIS — `0x1453e0` (linkGraph) e `0x149c80` (retargetGraph) — e a ligação NÃO é refeita por quadro: só no reconcile, em três modos (fresh/incremental/retarget), com cadeia linear + um só buffer temporário partilhado e zero cópias entre efeitos; mudar um parâmetro só re-despacha slots (caminho rápido `0x129510`, preset em falta → 2 "preciso de reconcile"); o commit inter-grafo `0x14d110` resolve as dependências cruzadas (máscara AIGS, resize condicional ao FaceTrack, blur a seguir ao anterior); fail-fast com unlink do nó falho; três mutexes (reconcile, graph manager, `NBXStreamCaptureMutex` com timeout de 5 s); parar o grafo é sincronizar o stream CUDA primeiro. L6: a premissa estava INVERTIDA — o lookaway É enviado (=1) sempre que o contacto ocular é ligado, pelo caminho do toggle (`SetUint32` caso 8 → `60650` → `88c80` → `8f610` → slot 3 `13cd00` → setup `1672a0` → `NvAR_SetU32("NvAR_Parameter_Config_EnableLookAway")` → `NvAR_Load`); a R40 só tinha visto o caminho preset/reconcile (C304 corrige o item 353); a sensibilidade depois de um toggle cai para 2 por uma quirk do `blob+0x3c = 1` (não copiar); o lookaway é uma capacidade sempre-ligada por decisão de produto, com a afinação no servidor. A listagem da R43 §6 decidiu o C301 (C306: PIPELINE 217 e 651 — o cliente fixa 68; 126 é a outra variante do SDK, sem caminho no cliente), estreitou o item 873 por asm completo (2ª descompilação de `0x1a1c90` falhou com `Response buffer size exceeded`) e deixou 4 das 18 perguntas do §0(f) estreitadas. Os olhos resolveram a struct GetPreviewState (64 B, campo a campo), corrigiram o stub 36 (36 = `CUDA_ERROR_CALL_REQUIRES_NEWER_DRIVER`) e o `0xd7770` (CreatePreview, não CopyPreviewFrame — o verdadeiro é `0xd74a0`). No nosso projeto (v0.4): 61 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 4 por referência (canónico 542 → 1073 linhas, md5 `718cf9cb…`) — entre elas, cadeia linear + um só buffer temporário, dois ligadores distintos, saída como descritor com comparação campo a campo, retarget cirúrgico por efeito, quatro granularidades de mudança, duas camadas de ligação, fail-fast com unlink, e o "olhar natural" como um interruptor com dois efeitos (corrigir + vaguear), com a afinação num ficheiro de configuração e sem copiar a quirk da sensibilidade 2 após o toggle.

### Nota da Rodada 45 — A saída até à câmera virtual (funil que não toca no quadro + ponte SHM de 3 slots); o host é write-only (13 verbos, zero leituras); enumeração MediaFoundation; censo RTTI do .node reproduzido; preview de media morreu no Core

A Rodada 45 (`INSPECAO_BROADCAST_RODADA45.md` §3, 5 frentes) fechou o fio da saída e o fio do modelo. L7: o quadro corrigido sai do grafo por um funil `0x3cb80` que não lhe toca, passa por uma ponte de memória partilhada com 3 slots e seqlock (2 MB, 60+ fps, ≤5 ms) e chega à câmera virtual DirectShow que o OBS lê; o Pacer dita o ritmo; não há uma bomba única (callback → fila do grafo → Pacer → PushFrame); NVPrxy32/64 é um proxy do instalador, sem papel na saída. L8: o host fala 13 verbos NvAR e zero leituras (não existe nenhuma função `NvAR_Get*`); o setup envia 9 parâmetros (6 fatais, 3 log-and-continue) e regista 3 buffers de saída que nunca lê; por quadro só entrega o quadro + as dimensões + a sensibilidade quando muda; o modelo localiza-se por scan + `.trtpkg` + substring (primeiro match vence) e em falta o único recurso é o erro `0xffffe2ac`; o "offset do olhar" é do Vignette, não do GazeWarp (C319); a flag `nó+0x10` tem consumidor no Run do Vignette, mas para o GazeWarp continua sem leitor. A listagem da R44 §6 resolveu 25 perguntas e estreitou 20: a enumeração de câmaras é MediaFoundation (C328), os presets 1–4 são todos 30 fps, o censo RTTI do .node foi reproduzido exactamente (111/233/95), o contrato exit-code do utilitário OTA foi mapeado dos dois lados (−1000 = sem internet), o NVI2.dll está no payload, e o censo dos stores `0x15` ficou 35/35 classificado. Os olhos: a preview de media morreu no Core (`0xd7770` devolve sempre `0xffffdc70`, a janela nativa nunca é criada); a `PreviewVideoSession` tem uma máquina de estados legível com chave de geração por seek; `frameRevision` é `session+0x2d0`; e o interior do efeito (EnableLookAway) continua DESCONHECIDO após 5 ângulos — o host está mapeado até à porta, e só o `nvARPose.dll`/`.trtpkg` a abre. No nosso projeto (v0.4): 70 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 6 por referência (canónico 1073 → 1795 linhas, md5 `1d68a3d7…`) — entre elas, saída por memória partilhada com 3 slots e seqlock, host write-only com severidade por parâmetro, enumeração por `MFEnumDeviceSources` com o atributo VIDCAP, e os 3 buffers de saída **com leitores** (o original regista-os e nunca os lê).


### Nota da Rodada 46 — O toggle mapeado dos dois lados; 15 kernels NvCV classificados; grafo com duas filas e atraso de 1 quadro no PIP estrutural; escritor do ring buffer `0xd7900` (C324 revogada); chave 65 existe; ramo VFX só desmonta

A Rodada 46 (`INSPECAO_BROADCAST_RODADA46.md` §3, 10 frentes) fechou a fronteira do toggle e do grafo. O toggle do eye contact está mapeado dos dois lados: no `.node`, o método `CoreCommApi` → `0x51ca0` modo 4 → registo `'eyeContact'` (chave 8, tipo 1) → payload de 1 byte `enabled` → `SetUint32(8, enabled)`; no Core, o `0x60650` recebe `(enable, lookaway)`, regista `[CRMAIN] enableEyecontact: Enable: X Lookaway: Y` e força lookaway a 1 — e o `.node` nunca envia `SetObject` com chave 8 (a leitura R40-AU está refutada). Os 15 kernels NvCV classificam-se por operação (0 cópias, 2 conversões, 2 escritas de alfa, 2 blends, 9 composições) e o runner `0x134470` despacha-os por completo; o escritor por-quadro do ring buffer da preview é o `0xd7900` (anel de 1 slot, contador + geração + PTS) — e a C324 fica **revogada**: `obj+0x1b0` É escrito por quadro. O grafo tem duas filas (combinações `+0x888`, drenadas em síncrono no push, e quadros `+0x3b8`/`+0x618`, consumidas pela thread FG), o atraso de 1 quadro no PIP é estrutural e propositado (o callback de captura oferece o quadro N e compõe o PIP com o processado N−1 na mesma chamada), e a ordem dos nós por quadro é resize → Denoising → Transfer → GazeRedirection → FaceTrack → Relighting → GreenScreen → Blur; o destino `+0x60` chega a `+0x3190` por commit → pós-processo → transferência → callback. O registo de `0x51ca0` tem 15 entradas e a chave 65 existe (o negativo da R45 está refutado); o ramo VFX só desmonta e devolve sempre `0xffffe2b1`; as entradas de 24 B do handler 0x55 são efeitos não suportados nesta GPU (tabela global de exactamente 2 entradas). O `nvARPose.dll` NÃO está no payload (verificado por 3 vias) — o interior do efeito continua DESCONHECIDO. No nosso projeto (v0.4): 74 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 3 por referência (canónico 1795 → 2385 linhas, md5 `26c84e68…`) — entre elas, duas filas separadas (comandos e quadros), atraso de 1 quadro no PIP como comportamento intencional, ordem canónica do pipeline, evento "quadro pronto" só como sinal, e fallback "pós-processo falhou → composto nativo".

### Nota da Rodada 47 — KE-1a resolvido como negativo; escritor de `nó+0x18` é o Setup; escritor de `handle+0x1a8` é o worker `0x1286a0`; (92) HRESULT `0xe0e00000`; (8)/60 `WarmLaunch`; `0x159a0` é CopyFromSharedSurface; os "SHM" são ficheiros em %LOCALAPPDATA%

A Rodada 47 (`INSPECAO_BROADCAST_RODADA47.md` §3, 10 frentes) fechou os residuais da R46. O KE-1a resolveu-se como negativo — nenhum dos 4 kernels só-registados tem chamador no Core (o nvcc regista a família inteira, o host usa um subconjunto) — e a ordem dos canais corrigiu-se (4=RGB, 5=BGR, 6=RGBA, 7=BGRA; o formato de trabalho é BGRA). O escritor de `nó+0x18 ≠ 0` é o `Setup` de cada efeito (o CUstream da camada de saída do nó); o Core nunca chama `cuStreamCreate` — os streams nascem em `NvAR_CudaStreamCreate` dentro do `nvARPose.dll`. O escritor de `handle+0x1a8` é o worker por quadro `0x1286a0` e o valor é o `NvCVImage*` do quadro em processamento (o commit usa-o como fallback); a chave `+0x1c` da árvore é a posição sequencial de montagem. O HRESULT da fase `exe` sem `onError` é `0xe0e00000` (85–90%) e não existe conversão exit-code→HRESULT em lado nenhum. O evento de performance (8)/60 é `('WarmLaunch', warmBootUpTimeInMS, 'ms')`, provado nos dois lados. O `0x159a0` é `CopyFromSharedSurface` (o anel chama-se "swapchain" com "slots") e os "SHM" são ficheiros em %LOCALAPPDATA% abertos por `CreateFileA` — `OpenFileMappingA` não existe em nenhum dos dois binários. No nosso projeto (v0.4): 31 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 1 por referência (canónico 2385 → 2462 linhas, md5 `63b14f7d…`) — entre elas, um stream por camada de saída, handle global do quadro corrente com fallback no commit, construção preguiçosa do grafo, ordem canónica dos locks, e memória partilhada por ficheiro em %LOCALAPPDATA%.
### Nota da Rodada 48 — KE-5 a 100% (PTX LZ4 + matriz host), Q2 (thunk atravessado), Q3 (stream morre com o stage), Q4 (qualidade sem consumidor, janela de latência), OLHOS (OL-13 barreira pré-Run), GRAFO (`CoreCommApi`), OTA (20/21 e campo +24), PERGUNTAS ((8)/74 e (17)), RING (M3 feedback VDC, M1 quadros, M4 PIDs)

A Rodada 48 (`INSPECAO_BROADCAST_RODADA48.md` §3, 10 frentes) fechou os residuais da R47. O KE-5 fechou-se a 100% por um terceiro caminho: o PTX embutido é LZ4-block (descodificador próprio 5/5 OK; PTX 8.7, sm_52; 68 `.entry` = 68 stubs) e a função host `0xecb30` constrói a matriz YUV→RGB por Kr/Kb e prova que a linha 0 é R e a linha 2 é B (BT.601 studio); o alfa vive no byte 3 e o YUV→RGB deixa-o a 0. O Q2 atravessou o thunk `0x75b50` — é o `call_js_cb` da threadsafe function de captura — e o 5.º qword do registo do builder é o ponteiro para os bytes da imagem; o escritor dos arrays do singleton NÃO EXISTE (prova exaustiva). O Q3 revogou uma leitura da R47: o Core DESTRÓI os streams dos stages (VA correcto de `NvAR_CudaStreamDestroy` é `0x1802490f8`; o `0x180248af8` era a string `"model"`) e o `0x142390` é o stage de pós-processamento. O Q4 provou que a qualidade não tem consumidor vivo no Core, que as 5 funções `0x21fxxx` são conclusão-por-erro do file preview, que os mutexes do descritor estão mortos, que o vector `+0x218` é uma janela circular de latências (o nosso monitor de latência copia este desenho) e que os 6 bytes do desc48 têm todos leitor. Os olhos fecharam o OL-13 a 100%: `0x13ce60` (253 B) é a barreira entre streams CUDA paralelos antes do Run; `0x12a6b0` é `std::try_lock`, `0x7ce0` é a negociação de formato DirectShow, `0x16160` é o accessor lazy do singleton consumidor. O GRAFO fixou o nome NAPI exacto `CoreCommApi` e a cadeia apply → setter; a OTA fechou o campo +24 (empacotado: série GPU / tensor cores) e as identidades 20 = Video Super Resolution e 21 = Video Frame Generation, mas o nome de `0xffffe2b1` continua DESCONHECIDO (SELECTOR ~60%). As PERGUNTAS resolveram o esquema da config de dump ((8)/74) e a fórmula por píxel da (17) via PTX (`over = dst + (src−dst)·A/255`). O RING reclassificou os canais: M3 é o feedback VDC de 13 bytes, M1 são os quadros, M4 são 2 listas de PIDs, e o flip é o sinal de `biHeight`. No nosso projeto (v0.4): 33 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 1 por referência (canónico 2462 → 2522 linhas, md5 `6fae9954…`) — entre elas, formato BGRA + matriz BT.601 studio, par criar/destruir simétrico com dreno, monitor de latência por janela circular, triple-buffer com seqlock, e arranque lazy e idempotente da câmara virtual.

### Nota da Rodada 49 — Par 64 bits FECHADO a 100%, fábrica SourceReaderCallback, 4.º qword = 4 Bpp, qualityMode = relight, CheckMediaType, FrameConfig, ciclo App a ~90%, descodificador da config, CRC-32, SetFormat trocado

A Rodada 49 (`INSPECAO_BROADCAST_RODADA49.md` §3, 10 frentes) fechou os residuais da R48. O par 64 bits fechou-se a 100%: o RGBA64 sai com as metades trocadas (sem perda) e o BGRA64 funde R e B num OR (perda irreversível) — o único leitor espera o layout correcto e o round-trip não preserva a imagem; o global host `matRgb2Yuv` não tem escritor no pacote. A fábrica `0x1f16e0` cria `SourceReaderCallback` (RTTI lida directamente: 5 bases, vtable primária com 6 slots, secundária com 29) e os callbacks de Telemetry `+0x68`/`+0x108` foram identificados a 100% (`NvTelemetry64.dll` exporta 25/25) — mas os nomes C++ de S/T/O continuam DESCONHECIDOS (755 `.pdb` no disco, 0 do Broadcast). O 4.º qword do payload é a constante 4 (bytes por pixel) e a captura "PNG em memória" não é PNG — é RGBA cru. O Q3 fechou 7 de 9: o builder só conhece 9 tipos, `0x125550` tem 3 chamadores directos, o retarget/rebind/stream estão fechados, o escritor de R=fps é o `ResolutionRetarget` e o nó tipo 21 é `PVSR`. O `qualityMode` é um booleano do relight (98%), o invocador das 5 funções `0x21fxxx` foi provado AUSENTE, e o `0x136910` é o inicializador do compositor. Os olhos fecharam o `0x7ce0` como `CheckMediaType` (não SetFormat), o stub do CFG, o Output Bridge como Boost.Interprocess, a "tabela de modelos" como 15 PATHS ANSI — e o hash `8257aa14…` revelou-se a chave do descodificador da config (reconciliação com as PERGUNTAS). O GRAFO resolveu o layout do `FrameConfig` a 95% e a tabela de 15 efeitos, e corrigiu a tabela NAPI da R48 (deslocada de um) e a máscara do export `0x9ab0` ({24, 38, 61}). A OTA resolveu o ciclo de topo App a ~90% e o valor 46 ("no RTX GPU"), mas o nome de `0xffffe2b1` continua DESCONHECIDO (SELECTOR ~55–60%). As PERGUNTAS resolveram o descodificador da config (SUB nos pares, XOR nos ímpares, chave de 64 chars) e os valores por defeito do dump. O RING fechou o validador `[MDFLIO]`, o triple-buffer, o checksum M2 como CRC-32 e provou que o slot 3 é `SetFormat` e o slot 4 `GetFormat` — trocados face ao SDK. No nosso projeto (v0.4): 68 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 1 por referência (canónico 2522 → 2624 linhas, md5 `e3a1e592…`) — entre elas, empacotar 16 bits por metades nomeadas, registo de captura com `bytes_por_pixel = 4`, toggle "Qualidade do relight", separar CheckMediaType de SetFormat, FrameConfig com mapa vestigial vazio, e IAMStreamConfig na ordem correcta do SDK.

### Nota da Rodada 50 — Kernels 64 bits código morto; DeviceInfo+0x04 (1=MF, 2=DShow); notif+0x10 = sizeof; vsrEnabled = id 5; Transfer PFG/PBG = mesmo nó; caminho vivo com relight próprio; invocador 0x21fxxx AUSENTE; produtor do código 1 NÃO EXISTE; codec único SUB/XOR; FrameConfig sentinela −1; PerformSteps = entrada de topo; Base64 + codificador + nlohmann/json 3.11.2; REVERSÃO Get/Set

A Rodada 50 (`INSPECAO_BROADCAST_RODADA50.md` §3, 10 frentes) fechou os residuais da R49. O KE fechou o item 1326 a 100%: os 12 kernels YUV→RGB de 64 bits são código morto — dos 49 launchers registados em `0xece10`, só 3 são chamados, todos `uchar BGRA32`; o lançamento fecha-se a 100% (registo de 49 pares, `__cudaPushCallConfiguration` → stub → `cudaLaunchKernel`, bloco (32,2,1)); o `0xecb30` é o construtor de matrizes FFmpeg `AVColorSpace`; o despachante `0xbfdf0` só corre para ficheiros de vídeo, nunca para a câmara ao vivo; o `matRgb2Yuv` continua sem escritor (censo negativo exaustivo). O Q1 fechou o campo de tipo a 100% — `DeviceInfo+0x04` DWORD (1 = MF, 2 = DShow), os dois escritores traçados — mas os nomes dos métodos de `SourceReaderBase` continuam DESCONHECIDOS (755 `.pdb`, 0 do Broadcast). O Q2 resolveu o item 1335 a 100%: `notif+0x10` é o `sizeof` do payload tal como é passado a `CoreNotify`; a pré-despacho `0x1800408d0` é um gancho de telemetria de carga alta (só tipos 17, 18, 25). O Q3 provou que `vsrEnabled` é o id 5 (ARF) presente e activo, que o default-PVSR nasce sob a chave 12 (PFG) e que Transfer PFG/PBG criam o MESMO stage — mas abriu uma contradição (EC→preset 5, que o dispatch rejeita) e as expansões literais dos 14 presets continuam DESCONHECIDAS. O Q4 fechou o residual do item 1346: o caminho vivo NÃO reutiliza o parser relight `0x18005f3a0` — tem o seu próprio bloco (6 chaves, struct 0x58 B, sem `qualityMode`) — e provou por 5 vias que o invocador das 5 funções `0x21fxxx` NÃO EXISTE; o F122 tem 3 chamadores e o `0xffffe2b1` é o erro de falha de aplicação de formato. Os olhos fecharam o item 1360 como negativo a 100% — o produtor do código 1 NÃO EXISTE (4 call sites do Core e 2 da vcam, todos código 2) — e o item 1367 (f4 = numerador, f5 = denominador); não há desvio de +4 em cbFormat/pbFormat (a R49 estava errada); há UM só codec (SUB-par/XOR-ímpar para descodificar, ADD-par/XOR-ímpar para codificar) para a config JSON e os nomes das SHMs; o header tem CRC-32 em +0x10 e a cauda são 3 nomes de SHM codificados. O GRAFO provou que `FrameConfig+0x68` é um sentinela −1, que o mapa está sempre vazio e que mode 21 é `STREAMING_MEDIUM`. A OTA provou que `0xffffe2b1` NÃO é `NvCV_Status` (o mapeamento por offset da R49 estava errado), que `0x10165650` é `InvokeCheck` e `0x101622a0` um helper — e que `PerformSteps` é a entrada COM de topo chamada pelo `setup.exe`; a lista IDL de CNVAppPhase fechou-se a 100% (item 1395) e a hipótese "19 via o acessor" foi refutada. As PERGUNTAS resolveram 3/3 a 100%: a segunda chave global é o alfabeto Base64, o `0x9bcb0` é o CODIFICADOR (não um descodificador) e o carimbo é o nlohmann/json 3.11.2. O RING reverteu a R49: NÃO há troca Get/Set — as vtables estão CORRECTAS segundo a definição oficial (Set-antes-de-Get), e a entrada R49-RI-6 do checklist fica SUPERADA. No nosso projeto (v0.4): 65 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 0 por referência (canónico 2624 → 2721 linhas, md5 `d9762c5c…`) — entre elas, trabalhar sempre em 8 bits BGRA32, dedup de câmaras por symbolic link, envelope de notificação com sizeof, Transfer como um só stage, relight vivo sem qualityMode, codec SUB/XOR com flag de direcção, header de SHM com CRC-32, e IAMStreamConfig na ordem oficial Set-antes-de-Get.

### Nota da Rodada 51 — Enum +0x4c NVDEC; blocklist + Mode48; tipo 14 + associated_effects; 14 expansões literais + EC→5; apply por thunk + relight 51; 8 B opacos + seqlock; interiores + packing; PerformSteps + CLSID-alias; imageBase64 + json_value; código 1 negativo + 15 efeitos

A Rodada 51 (`INSPECAO_BROADCAST_RODADA51.md` §3, 10 frentes) fechou os residuais da R50. O KE fechou o item 1410 a 100%: o enum `+0x4c` é `cudaVideoSurfaceFormat` (NVDEC), membro `m_eOutputFormat` do `NvDecoder`; o produtor é `HandleVideoSequence` `0xe0f60`; defeito latente: o despachante `0xbfdf0` envia P016 e YUV444_16Bit para o wrapper 422. O Q1 fechou o item 1416: `DeviceInfo+0x01/+0x08` são a consulta à blocklist de nomes amigáveis (4 nomes, todos TRUE) — DShow BLOQUEIA, MF só regista; layout do `Mode48` completo; fillers DShow `0x201030` e MF `0x1f85d0`; mapeador `0x1fb300`; lista `+0x90` = vector de ponteiros COM, árvore `+0xa8` sempre vazia; nomes de `SourceReaderBase` continuam DESCONHECIDOS (item 1330, só PDB). O Q2 fechou o produtor do tipo 14 a 100% e o consumidor de `singleton+0xf720` a 95%; a propriedade JS do tipo 4 é `associated_effects`; o id `0x1d8e` é um id numérico de sítio de log (7566); o produtor dos tipos 17/18/25 continua DESCONHECIDO (item 1424). O Q3 resolveu as 14 expansões literais dos presets e a contradição EC→5 (item 1433, 90% — colisão de numerações); campo `0x100` dos registos VSR resolvido; origem do preset 21 no mapa A resolvida; fg/bg do Transfer continuam DESCONHECIDOS (item 1338). O Q4 fechou o sítio do vcall do apply a 100% (thunk `0x18004bf40`, slot +0x08); relight effectId = 51 (`virtualDeskLight`), eyeContact = 8; a tabela de 1.642 RVAs é a tabela de acessos voláteis do MSVC; 56 slots `napi_*` por delay-import de `node.exe`; o nome de +0x00 continua DESCONHECIDO (item 1453, semântica estreitada a 85%). Os olhos fecharam o item 1468 a 95% (8 B opacos: a lista de entradas está sempre vazia), refutaram a hipótese fps (1469), identificaram a classe de `0x14b40` (1476, wrapper sobre `boost::interprocess::mapped_region`), provaram a negativa do CRC-32 (1477) e fecharam o residual do acessor COM de `Flags` (item 1395); novos achados: flag ready header+0x18c4, protocolo seqlock exacto, contador de consumo e a 'SHM' como ficheiro temporário mapeado. O GRAFO fechou os 4 interiores do item 1494 em estrutura (motor de conflitos de 19 regras, lista de carga reconstruída do zero, gate 'Action required') e resolveu o packing do item 1491 (FrameConfig 0x90 B completo, stride embutido 0x80 B). A OTA fechou o endereço da implementação de `PerformSteps` (`0x101a8de0`, item 1501) e o CLSID-alias do `setup.exe` (`{f49035c3…}`, item 1502); o nome de `0xffffe2b1` continua DESCONHECIDO, estreitado a erro genérico interno do Core (−7503, item 1392). As PERGUNTAS fecharam o consumidor de `imageBase64` (lado `.node`), a distinção dos 2 construtores `json_value` e o negativo dos iteradores dataflow; PQ-C-1 mata a P-AX2 e a entrada R50-PQ-3 do checklist fica SUPERADA. O RING fechou o produtor do código 1 como negativo provado (item 1526) e os 15 efeitos + tipo de processador 1 (item 1523); corrigiu a R50 RG-13 (C538: as escritas estão no ctor `0x20f160`, r13=0); IAMStreamConfig a 95% (item 1527). No nosso projeto (v0.4): 73 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 0 por referência (canónico 2721 → 2827 linhas, md5 `ce69b76f…`) — entre elas, formato de superfície com 6 valores, blocklist assimétrica DShow/MF, `Mode48` com 1 código por modo, apply por fila assíncrona com vtable, relight 51 / eyeContact 8, lista de resoluções sempre vazia, seqlock + flag ready, ficheiro temporário mapeado, motor de 19 regras de conflitos, PerformSteps como forwarder fino, `imageBase64` como bytes inline tipo 3, e código 1 sem produtor.

### Nota da Rodada 52 — P216=5 (SDK 13.x), layouts NVDEC sem desvio, Mode48+0x10 morto, vector IMoniker, produtores HighLoad no Core, _Move, __LINE__, duas numerações, fgxMultiplier, kind 10, EyeSizeSensitivity 2–5, CNVInstaller, ASL, IKsPropertySet

A Rodada 52 (`INSPECAO_BROADCAST_RODADA52.md` §3, 10 frentes) fechou os residuais da R51. O KE fechou o valor 5 a 100%: é `cudaVideoSurfaceFormat_P216` (header 13.0, valores explícitos; carimbo de link 2026-10-06 confirma o SDK 13.x) — e refutou os "desvios" de layout da R51 (a comparação usava o header 7.0; CAPS 88 B e CREATEINFO 112 B são exactamente os dos headers 10.0–13.1); bónus: a segunda struct NVDEC é o `CUVIDRECONFIGUREDECODERINFO` (128 B) de `0xe23b0`. O Q1 fechou o byte Mode48+0x10 como morto (sempre 0, nunca lido), `lista+0x90` como `std::vector<IMoniker*>`, a tabela código→nome completa (0–0x37, 0x36=`HEVC_ES`, 0x37=`Other`) e o 5.º argumento do Attach como "already in queue"; os nomes de `SourceReaderBase` continuam DESCONHECIDOS (item 1330, só PDB). O Q2 revogou a R51: os produtores dos tipos 17/18/25 vivem TODOS dentro do Core (vídeo-25 `0x1801286a0`, áudio `0x180107f30`, GPU `0x180176780`/`0x18017bb80`); o slot `+0x08` de `std::function` é `_Move`; o id de log é `__LINE__` (85%); o dreno da telemetria acontece após o 7.º roubo. O Q3 provou as duas numerações (efeito 0–20 vs preset 0–22) — os rótulos do conversor da R50/R51 estavam sistematicamente deslocados; as 9 expansões continuam DESCONHECIDAS como literais (0%), mas PFG/PBG são presets vivos; o "2" da cauda é o `fgxMultiplier`; o preset 4 nunca é produzido (o VSR contorna o builder pelo pós-processo). O Q4 fechou o campo 6 do cabeçalho volátil (`VolatileInfoTableSize`), caracterizou os 56 `lock` fora da tabela a 100% (hipótese por-instrução refutada — é por-unidade-de-compilação) e provou que o kind 10 é alcançável pelo patcher de arranque (kinds 4/5/6/9 mortos). Os olhos fecharam os campos 2000/5000 como mortos de escrita, o lado Core do ficheiro temporário (ProgramData + nome de 36 chars, codec SUB/XOR, handshake 0→1→2), o timeout como TOTAL por fase (2× 300 s) e `0x14b40` como função auxiliar sem RTTI (não é classe); o fio contínuo: o efeito é o NvAR `GazeRedirection` e `EyeSizeSensitivity` 2–5 é o tamanho da região dos olhos. O GRAFO fechou o consumidor das listas (`0x8f270` → `0x7b770` → `0x7ba20` → `0x115500` → `0x12e750`) e resolveu a tensão GR-12 a 85% (load 5 = VSR, load 0x14 = VFG); 13 = relighting ("RLG"). A OTA fechou o sub-objecto `+0x24` como `CNVInstaller` (PerformSteps real `0x1025ec00`) e os dois UUIDs v4 (GUID do produto e `CLSID_UseNVExtensionSite`); o nome de `0xffffe2b1` continua DESCONHECIDO (caracterização a 100%: erro genérico interno do Core, −7503). As PERGUNTAS fecharam o produtor do `+0x38` como o picker livePortrait da UI JS (negativo no Core) e o `0x183d0` como `create<object_t>` factorizado. O RING fechou 0x400 = ASL, a ausência do relighting da tabela de 15, o caminho de preenchimento do mapa +0x8 e o andador MP4 (item 1514); corrigiu a "tabela ~0x2a66e8" (é unwind/EH, não ponteiros) e a ordem IKsPropertySet (Set(3)/Get(4)/QuerySupported(5) — a vtable NÃO está trocada). No nosso projeto (v0.4): 72 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 0 por referência (canónico 2827 → 2931 linhas, md5 `e22f846c…`) — entre elas, P216 com caminho próprio de 16 bits 422, structs NVDEC pelos offsets do header 13.x, struct própria de reconfiguração, dedup de câmaras por symbolic link na árvore, `_Move` no `std::function`, `fgxMultiplier` na cauda do frame-gen, kind 10 por `bg_blur == "local"`, `EyeSizeSensitivity` 2–5 como tamanho da região dos olhos, e IKsPropertySet Set-antes-de-Get.

### Nota da Rodada 53 — Flag VSR nativa, message_type 2 + limiar, modelType, toolchain volátil, contador de frames + UUIDv4, prova da cópia + minimumGpuSeries, delegação à DLL de extensão, dispatcher 33 casos, órfãos + GUID + IKsPropertySet

A Rodada 53 (`INSPECAO_BROADCAST_RODADA53.md` §3, 10 frentes) fechou os residuais da R52. O KE fechou o ramo criar-vs-reconfigurar de `0xe23b0` a 100%: testa só o estado da primeira configuração (decoder+0x2c/+0x30/+0x34 == 0 → cria; senão reconfigura), nunca compara formatos; retornos 1 = tratado localmente (só a área de display mudou), decoder+0x910 = sucesso do reconfigurar, 0 = falha do driver, throw 801 = mudança não suportada; o segundo chamador `HandlePictureDecode` (`0xdfcc0`) cresce superfícies a pedido até 1000× com `Sleep(1)`; bit 1 de flags = `bMemoryOptimize`; flags 0x8f8/0x8f9 vestigiais; criação usa min() — e os nomes dos campos de AV1 em formato+0x40/+0x44 continuam DESCONHECIDOS (item 1700). O Q1 fechou o byte Mode48+0x10 a 100% — é a flag "resolução nativa" (VSR), revogando a hipótese "morto/reservado" da R52 (item 1642) — e `DeviceInfo+0x08` como o booleano da blocklist (item 1647); o tipo do elemento de `lista+0x68` continua DESCONHECIDO (item 1644, 90%); `DeviceInfo+0x04` é a etiqueta do enumerador (item 1701) e o byte `lista+0x28` fica DESCONHECIDO (item 1702). O Q2 fechou os residuais do item 1648: `message_type` é sempre 2 (1 e 3 são ramos mortos), a tensão `+0x20` RESOLVEU-SE a 100% (mesmo campo, duas representações, convertidas pelo callback `.node` `0x18005db50`) e a fórmula do limiar está completa (budget × 1.1, cooldown de 120 s); correcções C599 ("janela 300" é um timeout de 300 ms) e C600 (o "type-26 branch" é o epílogo comum); o item 1559 fechou para os tipos 17/18/23/24/25 e fica aberto para 4/11/15; as capacidades dos anéis ficam DESCONHECIDAS (item 1705). O Q3 fechou o "1" da cauda a 100% — é o `modelType` da geração de frames (0/1/2, default 1, item 1575) — e provou que não há caminho vivo para o AR/preset 5: o Auto Frame ao vivo é o efeito 4 → preset 1 → stage `["NvMaxine_FACE_TRACK"]`; o Transfer tem vtable provada por RTTI e o Setup delega ao Resize embutido em +0x178; TRN ≠ Transfer; a cauda é um template constante de conversor; as 9 expansões literais ficam a 0% (negativo exaustivo). O Q4 fechou o campo 2 do cabeçalho volátil como a versão da toolchain MSVC (linker 14.29 → `0x80028002`, 14.44 → `0x80038003`, item 1668, 90%) e estreitou os 56 `lock` à hipótese por-unidade-de-compilação a 85% (item 1669); o nome de +0x00 continua DESCONHECIDO (semântica 90%, itens 1585/1453). Os olhos fecharam [mapeado+8] como contador de frames (0 no handshake, +1 por frame no vcam, item 1672), as 3 strings codificadas como UUIDv4 frescos gerados no ctor do bridge — e corrigiram o sentido da transformada: o Core CODIFICA (flag 0), o vcam DESCODIFICA (flag 1) — e os defaults `Landmarks_Size` = 68, `EyeSizeSensitivity` = 3, com clamp [2, 6] e −1→3 (item 1675; gama efectiva 2–6, não 2–5); o patch do modelo é fixo 256×64 normalizado e o que cresce com a sensibilidade é a região de blend (OL-3, 85%) — regra CPU proposta: margem de blend = largura de um olho × (0.25 + 0.25×(s−2)); o GUID `9279cdca-…` ESTÁ nos dois binários (forma string 1× em cada `.rdata`). O GRAFO provou a cópia a 100% (VSR→desc10, VFG→desc11, dois caminhos independentes, item 1676), resolveu o load 6 como video_denoise (código 18) e fechou o `minimumGpuSeries` por cadeia completa até `getGPUPerfInfo` (item 1678) — resolvendo a pergunta (108) da triagem; os nomes de tipo C++ do holder/bloco ficam DESCONHECIDOS (item 1691). A OTA provou que não há uma classe concreta única do lado NVI2 — a NVI2 delega inteiramente à DLL de extensão carregada (`CNVUISite` / `CMaxineThinClientExtSite`, item 1683) — e que o resolvedor `NvCV_GetErrorStringFromCode` vive na DLL nvvfx, não no Core (item 1618, 90%); o nome de `0xffffe2b1` continua 0% (item 1392). As PERGUNTAS resolveram 5/5: não há contradição de polaridade no retorno de `0x19baa0` (item 1686 a 100%), `0x19b530` constrói um valor JSON (item 1712), `0x502e0` é um trampolim `GetProcAddress` (item 1713), `showWebcamFrameSelect` só existe nos dois livePortrait e está dormente na config expedida (item 1714) e o dispatcher SetObject tem 33 casos + default, não 35 (item 1715); o `main.9a096b52.js` tem 6.632.460 B, não 6.498.249 B (C604). O RING fechou o negativo dos 5 órfãos como estrutural (a tabela de nomes do builder tem exactamente 16 entradas) — 0x400000/0x80000/0x100000 entram na máscara de batch, 0x1000000/0x200000 não (itens 1632/1688) — e confirmou a ordem IKsPropertySet Set(3)/Get(4)/QuerySupported(5) por três fontes publicadas (item 1693); o texto literal de ks.h/ksproxy.h fica por recuperar. No nosso projeto (v0.4): 71 entradas novas [ ] no `CHECKLIST_NOSSO.md` + 4 emendas (canónico 2931 → 3035 linhas, md5 `6ac12a52…`) — entre elas, ramo criar-vs-reconfigurar sem comparação de formatos, flag VSR nativa, tensão `+0x20` como duas representações do mesmo campo, `modelType` 0/1/2, toolchain volátil por versão do linker, contador de frames em [mapeado+8], UUIDv4 frescos no bridge, `EyeSizeSensitivity` 2–6 com default 3, patch fixo 256×64 com blend linear, prova da cópia VSR/VFG, `minimumGpuSeries` por `getGPUPerfInfo`, delegação à DLL de extensão, resolvedor no nvvfx, trampolim `GetProcAddress` e dispatcher de 33 casos.

### Nota da Rodada 54 — 801 é CUresult, anéis fps×5, flag GPU-util, parsers CUDA, 3.º dword = modelType, Rich 13/14, throttle LOG_EVERY_N, dois blends, halo da sensibilidade, texto exacto da UI, NVVideoEffects.dll, UpdateTelemetryEndpoint, mapa GUID→string + catch no .node

A Rodada 54 (`INSPECAO_BROADCAST_RODADA54.md` §3, 10 frentes) fechou os residuais da R53. O KE provou que 801 = `CUDA_ERROR_NOT_SUPPORTED` (CUresult, `cuda.h`) — a R53 dizia "não é um CUresult" (C605) — com 7 throws de imediato fixo (4 em HandleVideoSequence + 3 em ReconfigureDecoder, C606) e tradução MDFLIO 801 → −9114, outros → −7600; `0x8f8` = `m_bReconfigExternal` a ~90% (setter `setReconfigParams` na linhagem do sample) mas ninguém o põe a 1 nesta build (100%), e `0x8f9` é a flag "forçar reconfiguração completa" (nome DESCONHECIDO, C607); os nomes dos campos de AV1 em +0x40/+0x44 continuam DESCONHECIDOS (item 1700) mas a semântica está a 100% (dimensões máximas do frame do cabeçalho da sequência AV1). O Q1 fechou `DeviceInfo+0x04` a 100% — 1 = MF, 2 = DShow, confirmado pelo enumerador público (item 1701) — e o thunk `0x6ff84` como só alcançável por fall-through de `0x6ff50` (item 1704); a cadeia +0x38 está completa até à tabela de modos mas o dispatcher força +0x38 = 0 nos três caminhos do caso 0x24 (item 1642, residual para a R55); o byte `lista+0x28` fica DESCONHECIDO com negativo 100% DLL-wide (item 1702) e o tipo do elemento de `lista+0x68` continua DESCONHECIDO (item 1644, ~100% negativo; conjunto S da R53 corrigido — C608). O Q2 fechou as capacidades dos anéis a 100% — anel de vídeo obj+0x230 = (int64)(fps × 5.0), 150 slots a 30 fps, 300 a 60 fps; anel do contador de performance +0x30: 20 amostras, 160 B (item 1705; layout do vector corrigido — C612) — e provou que os tipos 4/11/15 NÃO têm produtor dentro do Core (censo exaustivo dos 14 sítios do dispatcher, item 1559) enquanto o tipo 6 tem produtor (`0x18003d0d0`); a flag `enable_gpu_utilization_indicator` é lida/escrita no preload.js via IPC sobre `global_config.json` e controla `showGPUUtilizationIndicator` no renderer (item 1717, 85%; ligação checkbox→toggle por confirmar); a semântica de `message_type` 1 vs 3 continua DESCONHECIDA (item 1648 — só runtime, A16). O Q3 fechou o 3.º dword a 100% — é o `modelType` (item 1706; o consumidor de feature+0x110 vive fora do Core, na biblioteca Maxine) — e provou que `0x19d390` = `cudaGetDevice` (não «cudaSetValidDevices», C613) e `0x19d4d0` = `cudaDeviceProp` (0x30C B, fingerprint 6/6); o campo 21 é um código de modo/qualidade com default "performance" e o 0.5f é um float do mesmo struct (papel por provar, item 1707); as 5 funções de cópia são copy-ctors DISTINTOS (item 1720, 50%); a ligação AutoFocus→efeito 4 e o consumidor FACE_TRACK ficam DESCONHECIDOS (itens 1718/1719). O Q4 descodificou o Rich em 13/14 prodids (123 entradas, 8 PEs) — prodid 253 (0x00FD) continua DESCONHECIDO — e caracterizou o residual `movzbl` 7% por inteiro ao nível do sítio (35 listados; 0/1642 entradas apontam para NOP; contagens npad corrigidas — C615; item 1708); o campo 2 do cabeçalho volátil favorece a decomposição 2× USHORT a ~70% (item 1668) e 36/56 `lock` são refcounts `std::atomic` de shared_ptr (gap4/gap7 = mecanismo (b); gap3 DESCONHECIDO, item 1669); o nome de +0x00 continua DESCONHECIDO (17 candidatos, 0 acertos, itens 1585/1453). Os olhos resolveram o contador de 300 frames a 100% como throttle de log `LOG_EVERY_N` do glog — NÃO é uma janela (C616) — e [mapeado+8] como drenável até zero, não heartbeat monótono (C617); [mapeado+4] continua DESCONHECIDO (item 1709); o blend dividiu-se em dois — o blend do patch vive DENTRO do modelo NvAR fechado e o blend do Core é o compositor terminal de camadas do grafo (C618, item 1722, 85%); o sítio de chamada virtual do setter `0x13cd00` fica DESCONHECIDO (item 1721); e a regra do halo fechou a 85% (item 1723) — a sensibilidade NÃO muda os olhos dentro do patch, muda o HALO para fora do rect: halo(s) = w × (0.25 + 0.25 × (s−2)), s 2–6, patch W = 5w, H = 1.25w, área tocada 1.5×–4.5× do patch (~16% de um frame 640×480 em s=3); a progressão linear é ESCOLHA NOSSA. O GRAFO fechou o texto exacto da UI a 100% — "Requires a {{series}}-series GPU or newer." (renderer bundle, byte 2961647; número nu, sem "RTX", C619; vive no renderer bundle, não no electron `main.js`, C620; item 1678) — e re-confirmou os nomes de tipo C++ a 0% por busca exaustiva (293 RTTI no Core + 111 no `.node`; PDB GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, item 1691). A OTA fechou a instrução exacta a 100% — `0x10004f0f: mov %eax,(%ebx)` (bytes `89 03`) no copy-assign `0x10004eb0` (item 1710) — e o ficheiro nvvfx a 100%: `NVVideoEffects.dll` (UTF-16 em `0x1802447b8`), com a construção do caminho a 95% em `0x18011cb30` (variável `NV_VIDEO_EFFECTS_PATH` incl. ramo `USE_APP_PATH`, `ProgramFiles`, `SetDllDirectoryW`, carregador `0x18011a650`; gémeo `0x18011c700` para `NVCVImage.dll`; instalador com 265 ficheiros, 0 DLLs nvvfx/NVCVImage/nvAR — vêm por OTA; VAs de log da R53 corrigidas — C621; item 1711); o nome de `0xffffe2b1` continua 0% (item 1392; resolvedor em `NVVideoEffects.dll`). As PERGUNTAS resolveram 4/5 + 1 parcial: fast-path {24,38,61} inerte (item 1724, 85%), dispatcher SetObject com o parâmetro nomeado nos 33 casos + default (item 1715, ~99%; chaves 0x23/0x25/0x40/0x56/0x57 são callbacks de telemetria, vtable `ITelemetry` em `0x18023fa90`), `0x52c50` = `nlohmann::detail::parser::parse` (item 1712, 100%), `0x49570` = `UpdateTelemetryEndpoint` (item 1725, 100%) e o mapa estático GUID→string do `.node` com 51 pares (item 1726, 90%; livePortrait mapeia para outros GUIDs, nunca para 'livePortrait') — e provou que o `.node` TEM excepções C++ (852 funções com handler EH/UH em 2.560 entradas `.pdata`), ao contrário do Core; as correcções C622–C624 revogam a "tabela de GUIDs" da R53. O RING re-confirmou os 5 órfãos como DESCONHECIDOS por negativo estrutural em três tabelas fechadas (itens 1632/1688) — 0x800 ganha o nome `3dvcMagicMirror` e VSR/VFG mapeiam para GUIDs placeholder (`a1b2c3d4-…`, `b2c3d4e5-…`); o GUID `9279cdca-…` existe agora num 3.º binário (vcam x86) sem nome simbólico (item 1692); a ordem IKsPropertySet mantém-se a 100% e o texto literal de ks.h continua por recuperar (item 1693). No nosso projeto (v0.4): 90 entradas novas [ ] no `CHECKLIST_NOSSO.md` (88 das frentes + 2 da síntese; canónico 3035 → 3125 linhas, md5 `2154363c…`) — entre elas, anel de vídeo fps×5 e anel de performance de 20 amostras, flag GPU-util por config JSON vs IPC de dados, `cudaGetDevice`/`cudaDeviceProp` como parsers, 3.º dword = modelType, Rich 13/14, throttle de log por contador rolante, dois blends separados, regra do halo da sensibilidade, texto exacto da UI sem "RTX", `NVVideoEffects.dll` por `SetDllDirectoryW` + `LoadLibraryExW`, `UpdateTelemetryEndpoint`, mapa GUID→nome com fallback `INVALID_GUID` e dispatcher SetObject completo com fast-path inerte.

### Nota da Rodada 55 — modo+0x10 é slot a zero, payload 0x50 B do caso 0x24, checkbox GPU-util não chama o toggle, QualityLevel 21 + strength 0.5f, 56 locks = mecanismo (b), string estática é gancho vestigial, CRT constrói os mapas, pares GUID→GUID em dois níveis, 4 tabelas sem nomes para os órfãos, windows-rs confirma a ordem IKsPropertySet

A Rodada 55 (`INSPECAO_BROADCAST_RODADA55.md` §0, 10 frentes) fechou os residuais da R54. O KE provou que −9114 e −7600 são de enums diferentes — −9114 no bloco denso `0xFFFFDC62–0xFFFFDC73` (−9122..−9105, 17 valores, 86 ocorrências, região MDFLIO) e −7600 na família interna `0xFFFFE2xx` do Core (24 ocorrências), a mesma de `0xffffe2b1` — mas os nomes dos campos de AV1 em +0x40/+0x44 continuam DESCONHECIDOS (item 1700): o repo `FFmpeg/nv-codec-headers` existe (master, commit `f2053071`, SDK 13.1.15) mas a árvore dá 404 e a API 403; a terminologia da especificação AV1 (`max_frame_width`/`max_frame_height`) corrobora a semântica, não o nome do campo. O Q1 fechou o produtor último de modo+0x10 a 100% (residual do item 1642): a tabela final é construída por `0x68530` a partir do vector de `0x701b0` e o loop de conversão escreve 0 constante em modo+0x10 e +0x14 — o campo é um slot a zero sintetizado na conversão; o payload 0x50 B do caso 0x24 foi mapeado a 95% (item 1729) e os 5 thunks `jmp 0x23b40` estão mortos (C610 fechada, C627 refuta a inferência "manager+0x88" da R53); o byte `lista+0x28` (item 1702) e o tipo de `lista+0x68` (item 1644) continuam DESCONHECIDOS. O Q2 estreitou os tipos 4/11/15 a 90% (item 1559): nenhum produtor no Core nem no instalador, mas os tipos existem no protocolo com layouts conhecidos no consumo do `.node`; o dispatcher `0x3fc60` valida o domínio 1–26 e rejeita 19/20/21 com `0xfffff05e` (item 1730); os dois canais indirectos foram mapeados a 95% (wrapper `0x18003fdf0`, cadeia `0x18003d0d0`→`0x180032a20`); o item 1717 fechou a 100% — a checkbox do indicador GPU NÃO chama o toggle do preload (`toggleGPUUtilizationIndicator`/`getGPUUtilizationIndicatorEnabled` são código morto); os payloads de tipo 5 e 14 foram verificados Core ↔ `.node` a 100%; `message_type` 1 vs 3 continua DESCONHECIDO (item 1648, só runtime). O Q3 fechou a tabela do enum do campo 21 a 100% (item 1736): é o `QualityLevel` do VSR (default 21 = STREAMING_MEDIUM) e o 0.5f é o strength do VSR a 90%; a ligação AutoFocus→efeito 4 continua DESCONHECIDA (item 1718, 0% — a tradução 29→4 é a montante da fila pré-construída) e o consumidor FACE_TRACK fica por identificar (item 1719, 60% — o mapa em +0x7e8 é o ponto de passagem); o Setup do Transfer é o slot +0x10 da vtable e o blob rdx é opaco (item 1707, 65%); as 5 cópias são duas famílias de copy-ctors de stride 0x268 B (item 1720, 60%). O Q4 fechou o item 1669 como mecanismo (b) a 90%: os 20 locks do gap3 são `InterlockedIncrement`/`Decrement` sobre o contador `0x1802d5454` — os 56 locks ficam todos explicados (gap4 27 + gap7 9 + gap3 20); o prodid 253 (0x00FD) continua DESCONHECIDO como nome mas estreitado à família 1400 (253–259) antes de CVTPGD (254, atestado em `comp_id.txt` — C633 corrige a R54); a regra do npad foi caracterizada até ao limite do binário (75% — o discriminador é a variável, npad segue cargas `volatile`, nunca RMW atómicos); o nome do campo 2 do cabeçalho volátil continua DESCONHECIDO (item 1668 — o `COFF.h` actual do LLVM tem 0 ocorrências de "Volatile") e o nome de +0x00 também (itens 1585/1453 — a struct não é a `NvCVImage` pública). Os olhos estreitaram [mapeado+4] (item 1709): o bloco é o canal 3 do "Output Bridge Shared Memory" (controlo de 12 B); o sítio de chamada virtual do setter `0x13cd00` continua DESCONHECIDO (item 1721) com exclusão sistemática de 132 sítios `call *0x18`; o atribuidor de nomes de efeito `0x2a840` fixa a numeração interna 1–12 (item 1737); o blend mantém 85% (item 1722 — o corpo do criador do nó `'blend-layer'` foi lido) e o halo é POR PATCH, não por olho (item 1723, estrutural 85%). O GRAFO re-confirmou os nomes de tipo C++ a 0% por busca exaustiva em 9 PEs (≈ 4 500 nomes RTTI, item 1691); o bloco é o par Producer/Consumer 3 do "Output Bridge Shared Memory". A OTA fechou a proveniência da string estática a 100% (item 1738): o acessor `0x130a30` é um static mágico C++11 de inicializador vazio — um gancho vestigial, e o caminho vivo é sempre a variável de ambiente; o ramo `USE_APP_PATH` foi mapeado a 95% (item 1740 — constrói o caminho relativo-à-raiz `"\\NVVideoEffects.dll"`, não carrega a partir do directório da app; desfecho em runtime A16); o nome de `0xffffe2b1` continua 0% (item 1392 — o doc público Return Codes lista 49 nomes `NVCV_ERR_*` sem valores). As PERGUNTAS fecharam PQ-L20 a 100% (item 1741 — o CRT constrói os mapas no carregamento da DLL, `0x1c590` no índice 204 do array `_initterm`), PQ-L21 a 100% (itens 1742/1743/1744 — strings 2–3 do Click são `requestedState`/`additionalData`, +0x20 do VSR é a output height, bg-mode em +0x4 — C634/C635 corrigem a R54), PQ-L22 a 100% (item 1745 — os 51 pares GUID→string estão agora todos determinados) e PQ-L23 (itens 1746/1747 — resolução em dois níveis no `main.js`, handler `0xcf7f8` = `__GSHandlerCheckEH` a 95%); PQ-L24 fica DESCONHECIDO (item 1750 — ângulo JS esgotado) e PQ-L25 fechou a 90% (item 1748 — o `.node` usa N-API cru, sem catch: uma excepção C++ escapa do `.node`). O RING fechou o negativo dos 5 órfãos em quatro tabelas lidas por inteiro (itens 1751/1752/1753 — mapas do registo `0x86470`, códigos curtos do logger `0x908d0`, conversor `0x88290` + chamador `0x87ec0`, censo de imediatos em 17 binários); o GUID `9279cdca-…` continua DESCONHECIDO mas o accessor da vcam x86 foi mapeado (item 1754); a ordem IKsPropertySet mantém-se a 100% e ganhou uma 4.ª confirmação publicada — o trait windows-rs (C637 corrige a afirmação da síntese de que a rota estava "esgotada") — mas o texto literal de ks.h/ksproxy.h continua por recuperar (item 1693). No nosso projeto (v0.4): 52 entradas novas [ ] no `CHECKLIST_NOSSO.md` (50 das frentes + 2 da síntese; canónico 3125 → 3177 linhas, md5 `8892e0d1…`) — entre elas, modo+0x10 como slot a zero, checkbox GPU-util como código morto, QualityLevel 21 + strength 0.5f, 56 locks como mecanismo (b), caminho vivo sempre por variável de ambiente, CRT a construir os mapas, 51 pares GUID→string determinados e 4 tabelas sem nomes para os órfãos. Adenda (2.ª passagem de verificação, 2026-12-07 ~22:30–23:00 UTC): as 10 frentes foram re-executadas como verificação independente — 8 itens novos 1755–1762, 17 correcções C638–C654, +35 entradas no checklist (canónico 3177 → 3212 linhas); totais 1714 itens (1452 por inteiro + 262 parciais). Correcções principais: 253 = AliasObj1400 (C642); grupos genéricos do `.node` A {15,23,24} + B {17,18,25} (C638); payload de tipo 14 {slotA, ebx|2, r14} (C639); canal 3 = 2072 B, não o controlo de 12 B (C649); setter em 0x13cd00 (C650); header `nvVideoEffects.h` existe no GitHub público (C645); contagem RTTI 1 371, não ≈ 4 500 (C647); efeito 4 = CamAutoframe (C653); `0xffffe2b1` com produtor em `0x7ba20` (C654).

### Nota da Rodada 56 — nomes AV1 fechados, item 1729 fechado, ebx do VSR = 1, ligação AutoFocus→CamAutoframe, consumidor FACE_TRACK dentro do Run, +0x00 = valid, 4 canais SHM + Produtor 2 = 6360 B, VDC Monitor, USE_APP_PATH inalcançável, tabela local de erros, HandlerData[0] descodificado, override + máscara do validador

A Rodada 56 (`INSPECAO_BROADCAST_RODADA56.md` §0, 10 frentes) fechou os residuais da R55. O KE fechou os nomes dos campos de AV1 a 100% (item 1700): `CUVIDAV1SEQHDR.max_width`/`max_height` (+0x40/+0x44), lidos directamente em `dynlink_nvcuvid.h` 13.1.15 (commit `f2053071`) — os candidatos da R55 caem (C655); os nomes de −9114/−7600 continuam DESCONHECIDOS com prova do negativo completa (itens 1727/1728) e o comportamento em tempo real fica A16 (item 1716). O Q1 fechou o item 1729 a 100%: +0xe4 deviceIndex, +0xe8 deviceUUID, +0x108 friendlyName, +0x128 selectedResolution {w,h,fpsNum,fpsDen}, +0x138 {isVsrResolution, isFrameGenResolution}; `payload+0x30`/2 é a Frame Generation a dobrar o frame rate; o byte `lista+0x28` (item 1702) e o tipo de `lista+0x68` (item 1644) continuam DESCONHECIDOS, e o layout da lista foi revisto (C656–C661). O Q2 fechou o `ebx` (effect) a 100% — VSR = 1, FG = 2 (item 1757, parcial — o slotA vive em `0x90f60`, o verificador de restrições de GPU, cujo registo global nunca é preenchido pelo Core, item 1766); os 5 sítios do sender emitem todos selector 1 → `message_type` 2 (item 1648, C664); o wrapper `0x3fdf0` vive em sub-objecto+0xbc48, não em obj+0xbc48 (C662). O Q3 fechou a ligação AutoFocus→efeito 4 a 90% (item 1718): o `.node` traduz por FLAG (64) → `r12d = 4` (`CamAutoframe`); o id 29 é dado morto e a hipótese "29→15" cai (C666); o consumidor FACE_TRACK fechou a 95% (item 1719) — a saída é consumida dentro do próprio `Run` pelos sub-estágios `NvMaxine_NPP_RESIZE` e `Upscale`, com as classes provadas por RTTI; o blob do Transfer mantém-se opaco a 70% (item 1707) e `0xffffe2b2` = −7502, nome DESCONHECIDO (item 1761 — a R55 escrevia −7610). O Q4 resolveu o nome de +0x00 como `valid` (~95%, item 1585 — flip) pela etiqueta do próprio logger, e refutou a leitura "fps = 30/1" (C668); o campo 2 do cabeçalho volátil é `min_version`/`max_version` (item 1668, ~95%, C667/C670) e o npad subiu a 80% (item 1708). Os olhos leram a tabela completa de criação dos 4 canais (item 1709): frame, 6360 B, controlo 12 B, 2072 B — o Produtor 2 = 6360 B provado do lado do produtor e não existe "Producer 3"; a hipótese "canal 1" sobe para ~60%; o sítio do setter continua DESCONHECIDO com o limite confirmado por um método novo (item 1721); os setters irmãos são de Vignette/Denoising/AIGS, não do gaze (item 1759 — 1.º default da vinheta 0,6625, struct de params 720 B, Blur v×14+1, C671–C674); o blend ganhou uma terceira fonte pública (NGC, item 1722, 85%) e o halo continua POR PATCH com refinamento empírico bloqueado (item 1723). O GRAFO fechou o papel de `0x212270` (~90%) como ciclo do VDC Monitor (item 1691 — máquina de estados, timeouts a zero, recuperação L424 morta) e estendeu o negativo dos nomes C++ a 100% sobre o pacote inteiro (36 PEs, 16 807 nomes RTTI, 0 nomes de holder/bloco). A OTA fechou o mecanismo estático do ramo `USE_APP_PATH` a 100% (item 1740): inalcançável na configuração enviada, desfecho determinístico NULL + erro 126 com a variável definida; a tabela local de `NvCV_GetErrorStringFromCode` (`0x11d0b0`) foi descodificada por inteiro e −7503 provou não estar nela (item 1392 — cai no formatador COM `0x19d7e0(6503)`); o nome de `0xffffe2b1` continua 0%. As PERGUNTAS descodificaram o `HandlerData[0]` a 95% (item 1749 — flip: FuncInfo EH4 empacotado, cookie-offset verificado 5/5) mas documentaram o paradoxo honesto (item 1778: os handlers, como desmontados, não consomem o layout) e identificaram o handler `0xd193c` (item 1779); os nomes das chaves 24/38 continuam DESCONHECIDOS com rotas esgotadas (item 1750) e a excepção C++ que escapa do `.node` mata o processo main sem ser reportada pelo crashpad (item 1748, 90% → 95%). O RING fechou o override de `0x8a467` e a máscara de `0x74ba0` (item 1753, POR INTEIRO): o validador `0x74030` tem tabela exacta de 12 regras + 2 gates e contrato tri-estado 1/2/3; os órfãos ganharam identidade comportamental (~85%) mas os nomes continuam DESCONHECIDOS (itens 1632/1688). No nosso projeto (v0.4): 70 entradas novas [ ] no `CHECKLIST_NOSSO.md` (canónico 3212 → 3282 linhas) — entre elas, nomes AV1 `max_width`/`max_height`, divisão do numerador por Frame Generation, `ebx` VSR=1/FG=2, tradução AutoFocus por flag, consumidor FACE_TRACK dentro do Run, `valid` como nome de +0x00, `min_version`/`max_version`, 4 canais SHM com Produtor 2 = 6360 B, VDC Monitor, ramo `USE_APP_PATH` inalcançável, tabela local de erros, HandlerData[0] como FuncInfo empacotado e validador de máscara com 12 regras. Totais: 1731 itens (1471 por inteiro + 260 parciais), C1–C682; 8 desconhecidos inalterados 3/5/0.

### Nota da Rodada 57 — validade em +0x18c4, paradoxo dos handlers resolvido, runner 0x144d80, validador "Effect compatibility matrix", gate é latch, ksproxy.h literal, fallback −7503 fechado, 0x45650 função própria, 4 parciais viram por inteiro

A Rodada 57 (`INSPECAO_BROADCAST_RODADA57.md` §0, 10 frentes) fechou os residuais da R56. O KE provou que −7600 vive também no utilitário OTA — é um retorno de falha genérico da camada OFEFCT/CUDA-init (Core 24 sítios + OTA 9 `mov $0xffffe250` reais; item 1728 estreitado, nome continua DESCONHECIDO; item novo 1780) — e estreitou o tempo real (item 1716, A16) com o censo QPC por slots IAT verdadeiros (12/6/10/16/8/2/2/7, zero na região do descodificador `0xe0000–0xe3000`, `rdtsc` 0; item novo 1781); o fecho AV1 foi confirmado sem resíduo (item 1700). O Q1 corrigiu `0x45650` como função própria de 15 B (C684) e leu `0x71580` como "Set Camera Device" (415 linhas); confirmou `r9` = lista em `0x207d00` a 100% (item 1785); fechou o elemento 0x68 B como `CameraDeviceEntry` (item 1786), o modo de 48 B (item 1787), S como cópia de um CameraMode (item 1788, sem escritor de imediatos — os valores nascem na enumeração, item 1789), o mapa `+0xa8` como `std::map<std::wstring, bool>` com 4 nomes de câmaras virtuais (itens 1790–1792) mas sem lookup no Core (item 1793, parcial); localizou o produtor JS no bundle do renderer (item 1794); e fechou os itens 1702 e 1644 como DESCONHECIDO 0% com regra de parada (flips; C685: o caminho de log do `.node` põe `+0xe4 = 0`, não 12). O Q2 fechou `0x21`/`0x22` como `CU_DEVICE_ATTRIBUTE_PCI_BUS_ID`/`PCI_DEVICE_ID` a 100% (item 1798) e corrigiu a "tabela de GPUs" — não há tabela estática, é enumeração viva NvAPI + CUDA casada por PCI IDs (C686); `arch` = `NV_GPU_ARCH_INFO.architecture`, limiar `0x160` = Turing ou mais recente (~90%, item 1799); a entrada do registo global fechou com `+0x18 = minimumGpuSeries` (C687, 95%, item 1800) e o registo provou não ser preenchido pelo Core (item 1766); os callbacks do setup `0x333f0` vão para `gaze+0x290` (item 1801); o `message_type` mapeou 1→2, 2→3, resto→1 (C689, item 1648); o handler de notificações do `.node` (`0x5ca90`) foi mapeado por inteiro (item 1803); o tipo 4 é PRODUZIDO NO CORE (item 1804) e o censo do dispatcher fechou com 14 sítios (C688) — 11 e 15 sem produtor no Core (item 1559); o slotA é `registo[20/21].slot` (item 1757); 4 IDs NvAPI ficam por nomear (item 1805, parcial); o wrapper `0x3fdf0` é passthrough do dispatcher (item 1806). O Q3 resolveu o parser IPC do Core na substância (handlers constroem o slot localmente; rota `r12d=4` via `0x61ff0`, C691; cadeia upstream completa; tabela id→bit completa, C692 — itens 1808–1816); corrigiu a contagem 514 (C690: 454 %rax + 54 %rdx + 3 %rbx + 1 %r11 + 1 %r8 + 1 %r9); e identificou o runner do grafo como `0x144d80` (itens 1820–1821); os nomes das 5 cópias ficam DESCONHECIDOS [BLOQUEADO] (item 1720) e o nome de −7502 idem (item 1761). O Q4 resolveu os campos +0x16..+0x20 do formato externo (itens 1822–1824: `reserved[2]`, `pitch` escalar, `pixels`, padding; hipótese `pitch[4]` refutada) e o formato externo 0x88 B vs cache 24 B (item 1825); `NvCVImage` é implementado no Core mas a API C é carregada dinamicamente (item 1826); o formato 30 continua sem nome; o npad subiu a ~90% (a declaração `volatile` na fonte; item 1708) e o RichPE `KNOWN_PRODUCT_IDS` passou a nota permanente do item 1708 (decisão da síntese); os nomes do winnt.h continuam a 0% (item 1668). Os olhos corrigiram a validade: NÃO vive no bloco de controlo de 12 B — vive em `+0x18c4` da vista de 6360 B (canal 2), com sombra tri-estado em `+0x3184` (C693, item 1709); o sítio do setter continua DESCONHECIDO mas o espaço de busca está caracterizado por três métodos novos — fábrica por nome `0x13bbc0`, origem dos registos nos 132 sítios, discriminador multi-slot (C694, item 1721); os defaults de todos os efeitos foram provados num segundo sítio (a fábrica), com a discrepância nova do Blur (ctor 10,0 vs fórmula do setter 8,0; item 1759); o blend mantém 85% com o NIM relido na íntegra e os defaults de lookaway corrigidos para 3/8 (C695, item 1722); o halo é POR PATCH com refinamento empírico bloqueado e critérios de passa/falha (item 1723). O GRAFO fechou o sítio de incremento de `[view+8]` no vcam a 100% estática (`0x180017280`/`0x10014900`, item 1691) e identificou `0x8680` como `RTXVirtualCameraStream::FillBuffer` (~90% o nome, item 1827); os timeouts `+0x18a8`/`+0x18ac` têm semântica a ~90% (curto/longo, µs; item 1828, parcial); os nomes C++ do holder/bloco ficam com REGRA DE PARADA (item 1691). A OTA fechou a cadeia completa do fallback local a 100% — `NvCV_GetErrorStringFromCode(−7503)` devolve deterministicamente `'NvCV error string unavailable'` (C696 corrige a R56); `0x19d7e0` devolve sempre a tabela CUDA de 134 entradas, 6503 fora dela (item 1776, ramo local FECHADO); os 18 sítios de `0xffffe2b1` foram mapeados por função (item 1392, rotas estáticas ESGOTADAS); o censo de ambiente é exacto — 4 variáveis, `USE_APP_PATH` só valor comparado, override com 3 referências, não 5 (C697, item 1740). As PERGUNTAS resolveram o paradoxo dos handlers a 100% (flip, item 1778 — era leitura errada de `DispatcherContext.HandlerData`) e nomearam `0xd193c` como `__C_specific_handler` a 95% (flip, item 1779); leram o decoder `0xcfe6c` + worker `0xd3ad4` na íntegra (item 1829); fecharam a rota e o comportamento das chaves 24/38 (mapa chave→caso completo; nomes 0% — item 1830; C698: o stub `0xfec0` é do Core); e deram o mecanismo exacto da excepção C++ que escapa do `.node` — `terminate() → abort() → __fastfail`, Crashpad não notificado (item 1748, 95%). O RING fechou o nome do validador `0x74030` como o predicado da "Effect compatibility matrix" (~95–100%, item 1753), o corpo completo de `0x748b0` (busca recursiva por aparagem das pontas com memoização) e o setter do gate `0x88370` como INEXISTENTE — o gate é um latch de primeira consulta (C699); a lista de 15 efeitos do processor-type foi descodificada por inteiro (item 1834); os órfãos continuam DESCONHECIDOS com estreitamento ~90% (itens 1632/1688); o GUID continua DESCONHECIDO (item 1692); e o texto literal de `ksproxy.h` foi RECUPERADO do SDK oficial da Microsoft (item 1693, residual FECHA). No nosso projeto (v0.4): 81 entradas novas [ ] no `CHECKLIST_NOSSO.md` (KE 5, Q1 20, Q2 14, Q4 5, OLHOS 9, GRAFO 5, OTA 8, PERGUNTAS 8, RING 7; canónico 3282 → 3363 linhas, md5 `8bdd1eaa…`). Totais: 1786 itens (1524 por inteiro + 262 parciais), C1–C699; 8 desconhecidos inalterados 3/5/0.

### Nota da Rodada 58 — decimais da família `0xFFFFD1xx` corrigidos, 4 IDs NvAPI a 100%, registo preenchido pelo Core, blob = CUstream, `0x144d80` não é o runner, vector global é glog log_sinks, FillBuffer a 100%, família BackgroundSourceSwap de 5, sub-helpers EH4 nomeados, 4 parciais viram por inteiro

A Rodada 58 (`INSPECAO_BROADCAST_RODADA58.md` §0, 10 frentes) fechou os residuais da R57. O KE corrigiu os decimais da família `0xFFFFD1xx` — −12002/−12001/−12000, não −11937/−11936 (C700, item 1780 corrigido; papéis por sítio: Core 11 imediatos em 3 funções + OTA 6 na MESMA função — função gémea de probe CUDA-init; −6 = `NVAPI_NVIDIA_DEVICE_NOT_FOUND` a 90%; mínimo de driver 572.61; item novo 1835, nomes simbólicos por fechar) — e provou 0 imediatos reais em dxcompiler/d3dcompiler/NVI2 (item 1837); o tempo real estreitou-se com o retry `Sleep(1)`×1000 do probe CUDA (item 1836, A16). O Q1 leu `0x1e9b40` na íntegra (1709 linhas) e isolou o lookup do mapa de exclusão — teste de substring (`towlower` + `std::wstring::find`), varrimento linear, não `map::find` (item 1793, flip); o comparador `0x1e3c30` é o `less` de wstring (item 1840); o efeito da exclusão é log "Unsupported device", `flags |= 4`, sufixo " (Unsupported)", dispositivo descartado (item 1841); a tabela de efeitos foi descodificada por inteiro (15 × 0xe8 B, item 1847) e o "kind 12" provou ser o caso 12 do switch `0x55d00` = `CORE_EVENT_CAPTURE_IMAGE` (C704, item 1848); a IAT `0x229d68` é `ole32:CoCreateInstance`, não SetupAPI (C701). O Q2 resolveu os 4 IDs NvAPI a 100% via `nvapi_interface.h` oficial (item 1805, flip — `0xD8265D24`=GetArchInfo, `0x1BE0B8E5`=GetBusId, `0x2A0A350F`=GetBusSlotId, `0xAFD1B02C`=GetGPUInfo; C707 corrige "PCI device ID"); o censo dos wrappers subiu para 10, não 5, com 193 B, não 40 B (C706); o registo global É preenchido pelo Core — inicializador estático fn `0x1250` (item 1766, flip; C705 refuta a R57); slotA dos selectores 20/21 = 3 (item 1757, flip); `+0x4` é padding de alinhamento (85–90%) e `+0x8` é numérico `0x1000`/`0x2000`, não nome (C708, item 1800); `state_type=1` provou NÃO ser produzido pelo Core (item 1734); tipos 11/15 sem produtor, com regra de parada (item 1559). O Q3 resolveu o produtor do blob — é o CUstream de `NvAR_CudaStreamCreate` (item 1707 estreitado; `0x125b70` devolve `0x1802c4620`, singleton TLS); corrigiu o nome em `0x61ff0` — é "MicEchocan", não "AutoFocus/CamAutoframe" (C709; AutoFocus = CamAutoframe = SetObject índice 29 → handler `0x5dc80` → entrada id 15 → bit 0x40); o bit `0x800` é morto/ignorado (C710); e corrigiu o runner — `0x144d80` NÃO é o runner que chama os Setups (C712, itens 1820/1821); as funções `0x15b9c0`/`0x15a670`/`0x161f80` são código morto neste DLL, não nomeáveis como `NvMaxineResize`/`NvMaxineTransfer` aqui (C711); os produtores das entradas em fila ficam DESCONHECIDOS (item 1859). O Q4 provou que a sessão é o NvCVImage de 0x928 B (item 1866) e corrigiu fmt+0x1c..+0x23 — NÃO é `pixels`: +0x1c = QualityLevel 21, +0x20 = strength 0.5f (C713, item 1824); +0x08/+0x0c do modo são framerateNumerator/framerateDenominator (C714, item 1822); o formato 30 NÃO pertence ao enum dos modos da câmara (90%, item 1871); o npad foi confirmado ao nível da fonte (doc `/volatileMetadata` da Microsoft, ~95%, item 1708); o nome do formato 30 fica DESCONHECIDO 0% com regra de parada. Os olhos provaram que o vector global `0x1802c5330` é a lista `log_sinks` do glog — NÃO é o gaze, e ninguém o preenche neste binário (C717, item 1873); os caminhos `0x1f1de0`/`0x194aa0` foram EXCLUÍDOS como caminho do setter (C715, item 1874 — `0x1f1de0` é um inversor de scanlines do VIDSRC); os floats da vinheta subiram para ~85% (`strength` 0–1 e `faceTracking` booleano confirmados no esquema do bundle UI; item 1759); o campo derivado do Blur `obj+0x130` é `blurRadius` = `strength*14+1`, com o cru em +0x134 (C716, item 1875); o nome de [mapeado+4] e o sítio do setter continuam DESCONHECIDOS (itens 1709/1721). O GRAFO fechou o mapeamento exacto slot→nome da vtable primária de `RTXVirtualCameraStream` (8 slots, três vias; `0x8680` = FillBuffer a 100%, item 1827) e corrigiu `0x6db0` — é o DESTRUTOR, não o ctor (ctor real `0x6100–0x64a5`; C719/C720, item 1876); `CAMThread` é o público, 120 B (item 1877); o consumidor chama-se `NvMxnCltShmConsumer` (item 1878, parcial); slots 16/17 da vtable secundária = `GetDeliveryBuffer`/`Deliver` (item 1879). A OTA identificou o objecto de `0x1a1b40` — singleton de carregamento preguiçoso do driver CUDA da cudart estática (90%, item 1880) — e reconciliou a colisão `BackgroundSourceSwap` — NÃO é colisão, é uma família de 5 funções (entrada `0x7ba20`, escritor por frame `0x12b5b0`, prepare `0x12e750`, cancel/restore `0x12da10`, staging `0x221cd0`; C721/C722, item 1881); o nome de `0xffffe2b1` continua 0% (item 1392). As PERGUNTAS nomearam 4 dos 5 sub-helpers do worker `0xd3ad4` via PDB do CRT 14.22 extraído do próprio instalador + servidor público de símbolos da Microsoft (`0xd1f34`=`__FrameHandler4::StateFromIp` 90%, `0xd4720`=`__FrameHandler4::FrameUnwindToState` 90%, `0xd0028`=`__FrameHandler4::FrameUnwindToEmptyState` 85%, `0xd2c14`=`FindHandler<__FrameHandler4>` 90%; itens 1885–1889) — `0xd087c` é só um getter TLS de 18 B, nome DESCONHECIDO (item 1888; C723 corrige o "type-matching via `0xd087c`" da R57; C724: os dumps da R57 de `0xd4720`/`0xd2c14` estavam truncados); os nomes das chaves 24/38 ficam DESCONHECIDOS com regra de parada (item 1750, hipótese legacy ~60%). O RING fechou dois negativos novos — 'relighting' NÃO é um órfão (é o nome descritivo de VKL, bit 0x20) e o bit `0x800000` está provado morto — e mapeou a cadeia da matriz de compatibilidade de ponta a ponta a 100% (Core `0x74030` → `0x74ce0` → `.node` → renderer `compatibilityList` → `preload.js` → gateway → MCP `instructions`; item 1753); os nomes dos 5 órfãos e do GUID continuam DESCONHECIDOS (itens 1632/1688, 1692 — o GUID não é da Microsoft, é próprio da NVIDIA). No nosso projeto (v0.4): 85 entradas novas [ ] no `CHECKLIST_NOSSO.md` (KE 4, Q1 18, Q2 8, Q3 15, Q4 14, OLHOS 6, GRAFO 5, OTA 5, PERGUNTAS 7, RING 3; canónico 3363 → 3448 linhas, md5 `a87ad9985d047a557983fa18afde1f74`). Totais: 1841 itens (1562 por inteiro + 279 parciais), C1–C724; 8 desconhecidos inalterados 3/5/0.

### Nota da Rodada 59 — dispatcher `0x57110` de 14 casos, `"Loading"` é placeholder síncrono, slot IAT `0x14cb00` = `napi_get_value_int32`, tabela de efeitos com nomes JS exactos, `SampleCB` lido por inteiro, gate 4K confirmado, `0x144d80` É o dispatcher de Setup (C712 corrigida), `CameraMode` 48 B, vinheta `strength` a ~95%, vtable secundária 23/23, GUID VIDSRC = `IID_IMF2DBuffer`, UI só conhece −12000, novo membro −7513, `0x221cd0` alcançável só via EH, `0xd087c` = `_GetThrowImageBase`, 3 nomes novos de órfãos, GUID é nome de objecto SHM, 6 parciais viram por inteiro

A Rodada 59 (`INSPECAO_BROADCAST_RODADA59.md` §0, 10 frentes) fechou os residuais da R58. O Q1 provou que `0x57800`/`0x57b00` não são funções — são offsets dentro do dispatcher `0x57110` (14 casos, jump table `0x57c38`; C725, item novo 1890); os 3 leitores de `+0xe4` são os casos 7/12/13 (item 1891); `"Loading"` NÃO é fallback — é o retorno síncrono placeholder `{env, "Loading"}` da cauda comum de `0x5bae0`, com o resultado real por `napi_queue_async_work` (C729, item 1894); o slot IAT `0x14cb00` é `node.exe:napi_get_value_int32` a 100% (delay-load IAT, 56 entradas; C731, item 1896); `+0x04==1` de `CameraDeviceEntry` NÃO tem escritor nesta build (item 1842, regra de parada; C732); a tabela de efeitos ganhou o mapa completo com nomes JS exactos — `+0x38` = `effect_category`, `+0x3c` = `effect_input_type`, `+0x98` = size, `+0x9c` = `effect_defaultInputValue` (50 vídeo / 1 áudio) — item 1847 FLIP (C733/C734); `0x1ff770` = `ISampleGrabberCB::SampleCB` (corpo lido por inteiro, 556 linhas; único caller é o SampleGrabber; C735, item 1899); `CameraMode` = 0x30 B com conversão completa em `0x201030` (whitelist de 12 resoluções + bandas de fps 14–31/49–61, alvos 30/60) e gate 4K confirmado pela síntese com segunda leitura — só 3840×2160 entra na pontuação (C739, item 1902); SetFormat vive em `0x2001a0` (C741, item 1904); vtables do helper 29 (interna) / 35 (externa) slots, não 12 (C740, item 1903). O Q2 fechou o constrangimento de `0x019185BE` a 100% (wrapper `0x19a2b0`, struct V2/52 B, `+0x24` = enum de sono da GPU; item 1851) e subiu `0x14B83A5F` = GetSerialNumber de ~70% para ~90% (C743); o dtor do registo é `0x226df0`, não `0x26df0`, e o registo É libertado no exit via atexit — NÃO é "leaked de propósito" (C744/C745, item novo 1906; refuta R58-Q2-7). O Q3 resolveu os produtores das entradas em fila a ~90% (JS `CoreCommApi` → `0x51ca0`, entradas de 0x48 B, `+0x30` = índice do pedido JS; item 1859 FLIP); `+0x8` = tag de família/domínio (1 mic, 2 speaker, 3 vídeo/outro; item 1818); e CORRIGIU a C712 — `0x144d80` É o dispatcher de Setup por estágio (invocação via vtable+0x10 por `call *%r15`; C747, itens 1820/1821). O Q4 decodificou o `CameraMode` de 48 B por inteiro no builder MF `0x1f85d0` — vector em +0x18 = exactamente 1 uint64, código de subtipo 0–55, não 0–24 (C748, item 1870 FLIP); resolveu o conflito +0x0c — modo+0x0c é o denominador de `MF_MT_FRAME_RATE`, "format" é o campo +0x0c do descritor de rebind (C749, item 1872 FLIP; bug-vs-intencional no item novo 1911, A16); o npad foi medido por censo de 1642 acessos (loads→nop depois 91%, stores→nop antes 74%, atómicos 0%; C751, item 1708); o header de metadados voláteis tem 24 B, não 16 (C750, item 1668). Os olhos provaram que o GUID do VIDSRC é `IID_IMF2DBuffer` a ~95% (QI em `0x1f28c4`; C752, item novo 1914); a vinheta subiu — `+0x314` = `strength` a ~95% (default 0.6625, sentinela −1.0; C753), `+0x318` = falloff/raio com fórmulas exactas `f1 = 1−0.45A`, `f2 = 1.2−0.6A`, `+0x31c` vestigial (item 1759); o centro da vinheta com faceTracking é o centro da face − centro da frame, por-frame (item novo 1918); o bloco de controlo de 12 B é do PRODUTOR 2 (canal 2), não do canal 1 (C754, item 1709); o sítio do setter `0x13cd00` continua DESCONHECIDO (item 1721). O GRAFO fechou a vtable secundária (`CBaseOutputPin`) a 100% — 23/23 slots nomeados (item 1879, Nota R59; C758); `CMediaType` = 0x58 B, não 0x50 (`m_tStart` pin+0xc0, `m_tStop` +0xc8, `m_dRate` +0xd0; C757, item novo 1921); sub-vtables `IPin` (18 slots) e `IQualityControl` (5 slots) completas (item 1922); nomes de +0x18a8/+0x18ac DESCONHECIDOS por regra de parada (C759, item 1828). O KE provou que a UI só conhece −12000 da família `0xFFFFD1xx` ("Application error / Unable to find {{NVIDIA}} GPU on the machine.", 30 locales) e encontrou um novo membro — −7513 (`0xFFFFE2A7`), com 5 produtores no Core e mensagem na UI (item novo 1925); o GUID canónico do PDB do Core é `62815B39-099A-4325-A9F2-D76832BBEC34` (C760 corrige a forma raw da R58); a via PDB está fechada nos servidores públicos; o tempo real estreitou-se com o censo dinâmico — `GetTickCount64` resolvido por delay-load mas morto, `GetSystemTimePreciseAsFileTime` consumido 1× fora do descodificador (item novo 1926, A16). A OTA provou que `0x221cd0` É alcançável, SÓ via EH, como funclet de `0x12b5b0` (exactamente 3 dwords no ficheiro; C762, item 1884 FLIP); o nome da classe do singleton continua DESCONHECIDO com prova de PORQUÊ (não-polimórfica, sem vptr/RTTI; C761, item 1880). As PERGUNTAS fecharam `0xd087c` = `_GetThrowImageBase` a 95% (item 1888 FLIP) e corrigiram TLS+0x68 — é a throw image base, NÃO "o objecto de excepção corrente" (C763 corrige R58-PQ-1d/C723); `0xd2678` = `CatchIt<__FrameHandler4>` a 95% (C764); `0xd0128` NÃO é `__AdjustPointer` (C765); `0xd3de4` = leitor de tryblock (item novo 1929). O RING encontrou 3 nomes novos de efeitos/serviços na app, candidatos aos 5 órfãos por eliminação — `livePortrait`, `speechLivePortrait`, `S2S` (~40% o conjunto; C767/C768, itens 1632/1688) — e estabeleceu o papel do GUID a ~90–95%: é o nome (string, 36 caracteres) do objecto de memória partilhada 1 do Output Bridge (Boost.Interprocess; C769, item 1692), com um segundo nome de SHM descoberto (`8257aa14f57b434a6b2a98c`, canal 2). No nosso projeto (v0.4): 150 entradas novas [ ] no `CHECKLIST_NOSSO.md` (Q1 39, Q2 6, Q3 23, Q4 25, OLHOS 14, GRAFO 13, KE 5, OTA 5, PERGUNTAS 17, RING 3; canónico 3448 → 3598 linhas, md5 `ae4cea777a8190080a478b5ed0aba122`). Totais: 1882 itens (1591 por inteiro + 291 parciais), C1–C769; 8 desconhecidos inalterados 3/5/0.

### Passo 1 — Captura do quadro

- **Broadcast:** pega o quadro da webcam. A recomendação prática (XDA, guia de uso)
  é **não passar de 1920×1080 a 30 fps**, porque resolução maior pesa na GPU
  junto com o efeito. Requisito oficial: RTX 2060 ou melhor, 8 GB RAM,
  Windows 10/11 64-bit, driver 572.61+. O app em si é grátis.
- **Nosso (v0.3.1):** `cv2.VideoCapture` com DSHOW, padrão **640×480**
  (antes era 1280×720). Motivo: no Xeon, cada pixel a mais custa ms.
  A prévia na tela é reduzida para 640 de largura.
- **Adaptação:** nenhuma mudança aqui — 640×480 é a decisão certa para CPU.
  Só lembrar: a NVIDIA trabalha em 1080p porque a GPU aguenta; nós não.

### Passo 2 — Detecção do rosto

- **Broadcast:** face detection do Maxine. Em vídeo (modo temporal), só
  **um rosto** é devolvido: o maior no primeiro quadro, depois ele é
  **rastreado** nos quadros seguintes (F3). Se nenhum rosto for achado,
  não há correção — o quadro passa intacto.
- **Nosso:** MediaPipe Face Landmarker, `num_faces=1`, modo VIDEO.
  Sem rosto, `corrigir()` devolve o quadro intacto. Na v0.3.1, se o
  detector perder o rosto por até **0,25 s**, seguramos os últimos
  pontos (anti-tremeluzir) — no teste com vídeos, isso subiu a detecção
  de 56% para 82% num vídeo de luz fraca.
- **Adaptação:** já estamos alinhados. A diferença é que o Maxine
  rastreia o rosto entre quadros dentro do próprio detector (temporal);
  nós seguramos os pontos por 0,25 s por fora. Isso é suficiente por
  enquanto — não vale trocar o detector só por isso.

### Passo 3 — Landmarks 2D + confiança

- **Broadcast:** landmarks **2D, 68 pontos** (o cliente fixa 68 — C306; 126 é a outra variante válida do SDK, sem caminho no cliente), cada ponto com um valor de **confiança**. É essa
  confiança que depois decide se o olho está visível ou coberto (passo 8).
  Se os landmarks não forem passados, o recurso roda a detecção sozinho
  e pega o maior rosto (F3).
- **Nosso:** MediaPipe devolve **478 pontos 3D** (x, y, z). Usamos:
  cantos dos olhos (33/133 e 362/263), centros das íris (468 e 473),
  pálpebras (159/145 e 386/374) e pontos da cabeça (10, 152, 234, 454).
  O MediaPipe **não** devolve confiança por ponto na nossa chamada —
  por isso a nossa guarda de oclusão é uma heurística (cor de pele),
  não confiança de landmark.
- **Adaptação:** manter os 478 pontos 3D — eles são **mais** informação
  que os 68/126 2D da NVIDIA, e já temos eles de graça. O que falta é
  um sinal de confiança: quando o MediaPipe perder o rosto, já tratamos
  (hold de 0,25 s). Não há nada a copiar aqui.

### Passo 4 — Pose da cabeça 6DOF

- **Broadcast:** a pose da cabeça sai do face tracking como
  **quaternion + translação (x, y, z)** (F3, F4). "6DOF" = 3 rotações
  (pitch = cima/baixo, yaw = lado, roll = inclinação) + 3 translações.
  A pose tem dois usos: (a) normalizar o rosto (passo 5) e (b) entrar
  na rede de eye contact junto com o patch (F2).
- **Nosso:** `angulos_cabeca(p)` calcula pitch e yaw a partir dos
  pontos 3D do MediaPipe (vetor através da face + vetor queixo–testa).
  Roll **não** é calculado separadamente — mas o recorte já é alinhado
  pela linha dos cantos dos olhos, o que corrige o roll na prática.
  Translação (distância) **não** é medida — usamos o tamanho do olho
  em pixels como proxy de distância (aviso "rosto pequeno" abaixo de
  18 px de olho num quadro de 640).
- **Adaptação (v0.4, prioridade média):** calcular a distância
  aproximada (tamanho do olho / tamanho esperado) e usá-la como um
  dos fatores de força, como o ECC-Net faz (F7, seção 7). Hoje só
  avisamos "rosto pequeno"; o ideal é a força cair junto com a
  distância, não só o aviso.

### Passo 5 — Normalização do rosto pela pose

- **Broadcast:** "This head pose is then used to normalize the face
  in the video frame" (F1). Ou seja: antes de recortar, o rosto é
  girado/escalado para uma posição padrão, para a rede sempre ver
  o olho do mesmo jeito, qualquer que seja a pose da cabeça.
  **Como** exatamente é feita essa normalização (qual matriz, qual
  ponto de referência) — **DESCONHECIDO**: o blog e as docs dizem
  *que* normaliza, não *como*.
- **Nosso:** não normalizamos o rosto inteiro. Normalizamos **cada
  olho separadamente**: o recorte é construído ao longo do eixo
  canto–canto do olho (isso tira o roll) e com tamanho proporcional
  à distância entre os cantos (isso tira a escala). A pose da cabeça
  **não** entra no recorte — ela só entra depois, como trava de força
  (cabeça > 20° começa a desligar, > 35° desliga).
- **Adaptação (v0.4, prioridade alta — ver seção 3):** o nosso
  recorte já faz metade da normalização da NVIDIA (roll + escala).
  O que falta é a normalização pela **pose**: girar o recorte para
  compensar o yaw/pitch da cabeça antes de mandar para o `warp.onnx`.
  Isso é um experimento, não uma certeza — o `warp.onnx` foi treinado
  com recortes alinhados pelos cantos, sem normalização de pose.
  Testar em vídeo antes de adotar.

### Passo 6 — O recorte dos olhos (o passo que o Tonny perguntou)

- **Broadcast / Maxine:** **UM recorte só, com os dois olhos juntos:
  256×64 px**, cortado do quadro já normalizado (F1, F2). Proporção
  4:1 (largo e baixo — cabem os dois olhos lado a lado). É esse
  patch único que entra na rede. A rede devolve o patch inteiro
  corrigido, e ele é colado de volta.
- **Nosso (v0.3.1):** **DOIS recortes separados, um por olho:
  96×64 px cada** (`LARG, ALT = 96, 64` em `contato_visual.py`).
  Cada recorte é alinhado pelos cantos daquele olho
  (`recortar()` usa `cv2.remap` em 192×128 e reduz para 96×64).
  A largura do recorte é `distância entre os cantos / 0,55`
  (`FRACAO_CANTOS = 0.55`) — ou seja, o recorte é ~1,8× mais largo
  que o olho. A altura é a largura × 64/96. O olho esquerdo é
  **espelhado** antes de entrar no modelo, porque o modelo só
  conhece um olho (o direito) — e desespelhado depois.
- **A família warp (F6, F7) usa um olho por vez:** o ECC-Net (F7)
  recebe um patch de **um olho só, 64×32 px**, e o DeepWarp (F6)
  também trabalha por olho. O `warp.onnx` herdado do icontact segue
  essa família: entrada `img [1,3,64,96]` + `turn [1,2]`,
  saídas `flow [1,2,64,96]` + `bright [1,1,64,96]`
  (verificado em 2026-12-04). Ou seja: **o nosso recorte por olho
  não é um erro — é a arquitetura warp.** A NVIDIA usa um patch
  único porque a rede dela é **generativa** (passo 7), não warp.
- **O que mudar (detalhado na seção 3):** não trocar o recorte por
  256×64 agora — o `warp.onnx` não aceitaria. O ganho real está
  em (a) normalizar o recorte pela pose, (b) testar um recorte
  único 256×64 só quando houver um modelo generativo próprio,
  (c) manter a proporção e o espelhamento como estão.

### Passo 7 — A rede que corrige (o coração — e a maior diferença)

**Broadcast / Maxine — rede generativa, desembaraçada:**

- Arquitetura **encoder-decoder desembaraçada** (F1, F2). O encoder
  separa ("desembaraça") o conteúdo do patch em fatores latentes:
  (a) fatores que não são da pessoa — iluminação, sombras, balanço
  de branco, matiz, desfoque; (b) fatores da pessoa — cor da pele,
  forma do rosto e do olho, **óculos**, olhar; (c) pose da cabeça.
  Cada fator tem um "estado" (Ri) codificado por ângulo de rotação.
- Para corrigir, a rede **gira só o fator "olhar"** e manda todos os
  fatores (originais + transformado) para o decoder, que
  **regenera o patch inteiro** — ele redesenha os olhos olhando
  para a frente, mantendo luz, cor, óculos e pose.
- Perdas de treino (F1): reconstrução L1 (pixel a pixel),
  perda funcional L2 (diferença nas features, prioriza a posição
  da íris), perda de desembaraço (misturar fatores e recuperar).
- Treino: **~4 milhões de imagens, ~25% sintéticas** (F1).
- Latência: **< 5 ms por quadro** com TensorRT em GPU NVIDIA (F1).
- **Arquitetura exata — DESCONHECIDO:** número de camadas, número
  de parâmetros, tamanho dos embeddings, como o estado Ri é
  calculado — nada disso é público. O modelo em si é fechado e
  chega por OTA.

**Nosso — rede warp, por olho:**

- O `warp.onnx` **não regenera nada**: ele devolve um **campo de
  fluxo** (para onde cada pixel vai, 2 canais) + um **mapa de brilho**
  (1 canal, para clarear o branco do olho que some ao girar).
  É a mesma ideia do ECC-Net (F7) e do DeepWarp (F6): "desloca os
  pixels que já existem, não inventa pixel novo". Vantagens: não
  alucina detalhe (não inventa cílio, não muda a cor do olho),
  é leve, e a força pode ser escalada multiplicando o fluxo.
  Desvantagem: se o olho precisa "aparecer" onde não havia pixel
  (olhar muito para o lado), não há o que deslocar — deforma.
- Entrada: o recorte 96×64 + o giro desejado `turn [pitch, yaw]`
  em graus (nós calculamos o giro a partir da leitura do olhar
  menos a calibração — ver passo 8). Saída: fluxo + brilho.
- Depois do warp, o nosso **modelo pessoal** (U-Net residual,
  treinado com os olhos do Tonny) pode retocar o recorte movido.
  Isso é o mais perto que chegamos do "regenerar" da NVIDIA —
  mas é um retoque, não uma regeneração.
- Latência medida: correção warp **p90 72–76 ms** neste computador
  Linux de teste; Geometric **3–10 ms** no mesmo vídeo
  (`TESTE_VIDEOS.md`). Ou seja: o warp é o gargalo, não o detector.
- **Adaptação:** não dá para virar generativo sem treinar um modelo
  generativo novo (meses de trabalho + dados). O caminho realista
  na v0.4 é: (a) deixar o warp mais rápido (ver seção 5),
  (b) melhorar o modelo pessoal para ele fazer mais do trabalho
  de "regenerar" (treino com mais pares, mais épocas),
  (c) manter o Geometric como plano B rápido.

### Passo 8 — Controles: faixa, queda suave, piscada, oclusão, look away, temporal

É aqui que a NVIDIA e o nosso projeto mais se parecem — e onde os
números dela são públicos e copiáveis.

| Controle | Broadcast / Maxine (fonte) | Nosso v0.3.1 | Adaptação |
|---|---|---|---|
| Faixa de trabalho (olhar) | Cone de **~20°** de pitch e yaw (F1). NIM: `gaze_pitch/yaw_threshold_low` padrão **20°**, `high` padrão **30°** (F5). Abaixo de 20° corrige 100%; de 20° a 30° a correção vai sumindo; acima de 30° desliga. | Perfil "normal": vertical 15° total / 30° zero; lateral 5° total / 12° zero. Perfil "amplo": lateral 10°/20°. Perfil "nvidia": 15°/25°. Ou seja: o nosso lateral é **mais estreito** que o da NVIDIA (12° vs 30°). | **v0.4, prioridade alta:** criar um perfil "nvidia-20-30" com lateral 20°/30° e vertical 20°/30°, igual aos padrões do NIM, e testar em vídeo se deforma menos do que tememos. O medo de deformar a 15° veio de um teste com foto; em vídeo pode ser diferente. |
| Faixa de trabalho (cabeça) | NIM: `head_pitch_threshold_low` **15°**, `high` **25°**; `head_yaw_threshold_low` **25°**, `high` **30°** (F5). | Cabeça: começa a desligar a 20°, desliga a 35° (qualquer direção). | **v0.4:** separar pitch e yaw da cabeça como a NVIDIA faz (pitch 15°/25°, yaw 25°/30°), em vez de um único limite 20°/35°. É só mudar `trava_geral` em `corrigir()`. |
| Queda suave (transição) | "Transition region": o olhar redirecionado vai do centro para o olhar real **aos poucos**, com velocidade parecida com o movimento natural do olho; quando chega perto do olhar real, desliga de vez (F1, "Addressing transitional drop-off"). Sacadas rápidas também entram nessa transição. | `caindo()` = rampa linear entre "total" e "zero" + suavização de 150 ms na força (`passo = dt / 0.15`) + filtro OneEuro no olhar. | Já temos o equivalente. **v0.4, prioridade baixa:** trocar a rampa linear por uma curva em S (como `suavizar_subida`, que já existe no código) nos limiares de olhar/cabeça, para a transição ficar ainda mais parecida com a da NVIDIA. |
| Piscada | "Capable of detecting and preserving eye blinks" (F1). AR SDK: `DetectClosure` padrão **ligado** (F4); NIM: `detect_closure` padrão 0, opcional (F5). | Abertura do olho: correção sobe de 0,10 a 0,18 (`subindo(abertos[i], 0.10, 0.18)`) — olho fechado = força zero. | Alinhado. Nada a mudar. |
| Oclusão (mão/objeto) | "Turns off the gaze redirection effect after detecting an occlusion indicated by the **low confidence of landmark estimation**" (F1). Ou seja: a NVIDIA usa a **confiança dos landmarks** como sinal. | Guarda de oclusão própria: fração de cor de pele na caixa do olho > 0,65 por 4 quadros seguidos (tecla O desliga). Não existe no icontact. | **v0.4, prioridade média:** a nossa heurística é o ponto fraco (pode desligar com armação grossa de óculos). Melhorar: exigir também que a íris suma (diâmetro da íris inválido) antes de desligar — dois sinais em vez de um. |
| Reflexo especular (brilho do olho) | **DESCONHECIDO** para a Maxine: nenhuma fonte pública descreve como ela trata o reflexo. O blog diz que o encoder preserva "iluminação" como fator, mas não diz como o brilho é tratado ao girar. | Portado do icontact na v0.3: tira o brilho antes do giro (abertura morfológica, brilho mais estreito que 34% do diâmetro da íris) e recoloca depois, seguindo **metade** do movimento da íris (tecla H). | Nada a copiar da NVIDIA aqui — o nosso método já é o conhecido na literatura warp. Manter. |
| Óculos | O encoder trata óculos como fator da pessoa, preservado na regeneração (F1). Detalhes de como — **DESCONHECIDO**. | A coleta avisa de reflexo forte; o treino pode incluir óculos (`--oculos`). O warp deforma o reflexo da lente junto com o olho se a proteção H estiver desligada. | Manter H ligado por padrão (já está). |
| Look away (evitar olhar fixo) | Opcional, desligado por padrão: de vez em quando desvia o olhar por um instante para não parecer "olhar fixo". AR SDK: `EnableLookAway`, `LookAwayOffsetMax` padrão 5° (0–10°), intervalo mín. 100 quadros, faixa 250 (F4). NIM: mesmos nomes (F5). | **Não temos.** | **v0.4, prioridade baixa (opcional):** um "look away" leve e opcional (desligado por padrão), só para reuniões longas. Não é o foco do Tonny — deixar para depois da v0.4. |
| Tamanho do olho (sensibilidade) | `EyeSizeSensitivity` 2–5 (AR SDK) / 2–6 (NIM), padrão **3**. Valor maior = região do olho maior (F4, F5). | Aviso "rosto pequeno" se o olho < 18 px num quadro de 640. Sem parâmetro de sensibilidade. | **v0.4, prioridade média:** transformar o 18 px fixo num parâmetro de config (ex. `olho_min_px`, 14–24), equivalente ao `EyeSizeSensitivity` da NVIDIA. |
| Filtro temporal | `Temporal` = otimização temporal dos landmarks; no AR SDK só com `BatchSize=1` (F4). NIM: `temporal` padrão ligado (F5). | OneEuro no olhar (corte mín. 1,0, beta 0,2) + mistura do mapa de fluxo com o anterior (25% + 75% conforme a mudança) + hold de rosto 0,25 s. | Alinhado na ideia (filtrar o **fluxo**, não os pixels — igual ao ECC-Net, F7). Nada a mudar. |
| Estimação sem redirecionar | Modo "gaze estimation-only": devolve pitch/yaw sem corrigir (F1, F3). | Não temos modo só-estimação — mas o `leitura_olhar()` já calcula o olhar; seria só expor na tela. | **v0.4, prioridade baixa:** tecla para mostrar o olhar estimado (pitch/yaw) na tela, útil para calibrar. |

### Passo 9 — Blending de volta no quadro

- **Broadcast:** o patch corrigido volta ao quadro original com a
  **transformação inversa** da normalização (F1, F2). O resto do
  quadro não é tocado — só a região dos olhos muda.
- **Nosso:** `_girar_olho()` aplica o mapa de fluxo nos pixels
  originais da câmera (mantém a nitidez — não usa o recorte
  pequeno), com máscara de borda suave (`borda()` = 1 no meio,
  0 na beirada, curva em S) e soma o mapa de brilho. Depois soma
  o resíduo do modelo pessoal e recoloca o reflexo.
  É o equivalente funcional da "transformação inversa" da NVIDIA,
  feito por olho em vez de por patch único.
- **Adaptação:** nenhuma. O nosso blending já é o correto para
  a arquitetura warp. Só cuidar para a máscara não deixar borda
  visível — já é suave.

### Passo 10 — Saída pela câmera virtual

- **Broadcast:** o quadro corrigido sai pela **câmera virtual
  própria** (`NvVirtualCameraFilter_x64.dll`, ~563 KB, mais a
  versão x86). O usuário escolhe "NVIDIA Broadcast" como câmera
  no Zoom/Meet/Teams/OBS. Tudo local, sem nuvem.
- **Nosso:** `pyvirtualcam` → **OBS Virtual Camera**. O usuário
  escolhe "OBS Virtual Camera" na reunião. Também local, sem nuvem.
  O OBS precisa estar instalado, mas não precisa ficar aberto.
- **Adaptação:** nenhuma — a câmera virtual do OBS é o equivalente
  correto no nosso caso. Criar um driver próprio (como a NVIDIA
  fez) seria meses de trabalho e exigiria assinatura de driver
  no Windows. Não vale.

---

## 2. Diagrama do fluxo — lado a lado

```
BROADCAST / MAXINE (GPU, TensorRT)          NOSSO v0.3.1 (CPU, ONNX Runtime)
─────────────────────────────────          ─────────────────────────────────
Webcam até 1080p30                         Webcam 640x480 (DSHOW)
  |                                          |
  v                                          v
Face detection (1 rosto, maior)            MediaPipe Face Landmarker (1 rosto)
  |                                          |
  v                                          v
Landmarks 2D 68/126 + confiança            Landmarks 3D 478 pontos
  |                                          |
  v                                          v
Pose 6DOF (quaternion+translação)          Pose: pitch/yaw dos pontos 3D
  |                                          |
  v                                          v
Normaliza o rosto pela pose                Normaliza CADA OLHO pelos cantos
  |                                          |  (roll + escala; pose não entra)
  v                                          v
Recorte ÚNICO 256x64 (2 olhos)             Recorte POR OLHO 96x64 (x2)
  |                                          |  (esquerdo espelhado)
  v                                          v
Encoder desembaraçado:                     warp.onnx: fluxo + brilho
  estima olhar + embeddings                   (desloca pixels, não regenera)
  |                                          |
  v                                          v
Decoder REGENERA o patch                   Aplica o fluxo nos pixels
  com olhar para a frente                     originais + brilho
  |                                          |
  v                                          v
Controles: 20°/30°, piscada,               Controles: perfis normal/amplo/
  oclusão por confiança,                     nvidia, piscada 0,10-0,18,
  look away, temporal                        oclusão por cor de pele,
  |                                          hold 0,25 s, OneEuro
  v                                          v
Blending inverso no quadro                 Máscara de borda suave por olho
  |                                          |  (+ modelo pessoal + reflexo)
  v                                          v
Câmera virtual NVIDIA                      OBS Virtual Camera (pyvirtualcam)
  |                                          |
  v                                          v
Zoom / Meet / Teams                        Zoom / Meet / Teams
```

A diferença central, em uma frase: **a NVIDIA regenera os olhos;
nós deslocamos os pixels dos olhos.** Tudo o mais — detecção,
landmarks, pose, recorte, controles, blending, câmera virtual —
é o mesmo desenho, com nomes e números diferentes.

---

## 3. O recorte dos olhos — comparação detalhada e o que mudar

### 3.1 O que a NVIDIA faz (fontes públicas)

| Item | Broadcast / Maxine |
|---|---|
| Quantos recortes | **1 recorte único** com os dois olhos |
| Tamanho | **256 × 64 px** (proporção 4:1) |
| De onde sai | Do quadro **já normalizado pela pose** da cabeça |
| O que entra na rede | O patch 256×64 + a pose da cabeça |
| O que sai da rede | O patch inteiro regenerado, com o olhar para a frente |
| Por que um patch único | A rede generativa precisa ver os dois olhos juntos para manter simetria, óculos e luz coerentes |

### 3.2 O que o nosso faz hoje (v0.3.1, lido do código)

| Item | Contato Visual v0.3.1 |
|---|---|
| Quantos recortes | **2 recortes, um por olho** |
| Tamanho | **96 × 64 px cada** (proporção 3:2) |
| De onde sai | Do quadro original, alinhado pelo eixo canto–canto de cada olho |
| Largura do recorte | Distância entre os cantos / **0,55** → ~1,8× a largura do olho |
| Altura do recorte | Largura × 64/96 |
| Amostragem | `cv2.remap` em 192×128, reduzido para 96×64 (`INTER_AREA`) |
| Espelhamento | Olho esquerdo é espelhado antes do modelo e desespelhado depois (o modelo só conhece o olho direito) |
| O que entra no modelo | Recorte 96×64 RGB (0–1) + giro `turn [pitch, yaw]` em graus |
| O que sai do modelo | `flow [1,2,64,96]` + `bright [1,1,64,96]` |
| Normalização por pose | **Não há** — a pose só entra como trava de força depois |

### 3.3 O que mudar no nosso recorte — e o que NÃO mudar

**NÃO mudar agora:**

1. **Não trocar 2× 96×64 por 1× 256×64.** O `warp.onnx` espera
   exatamente 96×64 por olho. Trocar o recorte sem trocar o modelo
   quebra tudo. Um patch único só faz sentido com um modelo
   generativo novo — que não existe ainda.
2. **Não tirar o espelhamento.** Ele existe porque o modelo foi
   treinado só com o olho direito (mesma decisão do ECC-Net, F7:
   "treinamos só com olhos direitos, espelhando os esquerdos").
   Tirar o espelhamento pioraria a correção horizontal.
3. **Não mudar a proporção 96×64 nem o `FRACAO_CANTOS = 0,55` sem
   testar em vídeo.** Esses números vêm do icontact e funcionam
   nos testes com 7 vídeos (v02/v04 corrigem sem deformar).

**Mudar na v0.4 (experimento, testar em vídeo antes de adotar):**

1. **Normalizar o recorte pela pose (prioridade alta).**
   Hoje o recorte corrige roll (pelo eixo dos cantos) e escala
   (pela distância dos cantos), mas não o yaw/pitch da cabeça.
   A NVIDIA normaliza o rosto inteiro pela pose antes de recortar.
   Experimento: em `recortar()`, girar a caixa do olho pelo yaw
   da cabeça (compensar parte do yaw antes de mandar ao modelo),
   começando com 50% da compensação e medindo em vídeo se a
   deformação diminui quando a cabeça está virada. Se piorar,
   reverter — é um parâmetro, não uma certeza.
2. **Recorte com margem para o branco do olho (prioridade média).**
   O ECC-Net (F7) observa que o mapa de brilho existe porque,
   ao girar, falta branco do olho para recuperar. O nosso recorte
   já é 1,8× o olho, mas vale testar `FRACAO_CANTOS = 0,50`
   (recorte 2× o olho) em vídeo: se a deformação na borda diminuir,
   adotar; se ficar mais lento ou mais borrado, voltar para 0,55.
3. **Patch único como protótipo futuro (prioridade baixa, fora da v0.4).**
   Só quando (e se) treinarmos um modelo generativo próprio:
   aí sim o recorte passa a ser 256×64 único, normalizado pela
   pose, como a NVIDIA. Não é trabalho da v0.4 — é trabalho de
   um modelo novo.

---

## 4. Tabela de adaptação — passo a passo (resumo)

| Passo Broadcast | O que a v0.3.1 faz hoje | O que falta / como adaptar (CPU) | Desconhecido? |
|---|---|---|---|
| 1. Captura | 640×480 DSHOW | Nada — 640×480 é a decisão certa | Não |
| 2. Detecção do rosto | MediaPipe, 1 rosto, hold 0,25 s | Nada | Não |
| 3. Landmarks | 478 pontos 3D | Nada — mais pontos que a NVIDIA | Não |
| 4. Pose 6DOF | Pitch/yaw dos pontos 3D | Medir distância pelo tamanho do olho (v0.4, média) | Não (a pose exata da NVIDIA é quaternion; a nossa é equivalente) |
| 5. Normalização pela pose | Só roll + escala, por olho | Compensar yaw/pitch no recorte (v0.4, alta — experimento) | **DESCONHECIDO:** como a NVIDIA normaliza exatamente |
| 6. Recorte 256×64 único | 2× 96×64 por olho | Não trocar agora; testar margem 0,50 (v0.4, média) | Não |
| 7. Rede generativa | Warp (fluxo+brilho) + Geometric + modelo pessoal | Deixar o warp mais rápido; modelo pessoal fazer mais do "regenerar" (v0.4, alta) | **DESCONHECIDO:** arquitetura, camadas, parâmetros, pesos da Maxine |
| 8a. Faixa olhar 20°/30° | Normal 5°/12°, amplo 10°/20° | Perfil "nvidia-20-30" (v0.4, alta) | Não |
| 8b. Faixa cabeça 15°/25° pitch, 25°/30° yaw | 20°/35° único | Separar pitch e yaw (v0.4, alta) | Não |
| 8c. Queda suave | Rampa linear + 150 ms + OneEuro | Curva em S nos limiares (v0.4, baixa) | Não |
| 8d. Piscada | Abertura 0,10–0,18 | Nada | Não |
| 8e. Oclusão | Cor de pele > 0,65, 4 quadros | Exigir também íris sumida (v0.4, média) | **DESCONHECIDO:** limiar de confiança da NVIDIA |
| 8f. Reflexo | Tira e recoloca (metade do movimento) | Nada — a NVIDIA não documenta isso | **DESCONHECIDO** para a Maxine |
| 8g. Look away | Não temos | Opcional, desligado por padrão (depois da v0.4) | Não |
| 8h. Tamanho do olho | Aviso < 18 px | Parâmetro `olho_min_px` (v0.4, média) | Não |
| 8i. Temporal | OneEuro + mistura do fluxo + hold | Nada | Não |
| 9. Blending | Máscara suave por olho | Nada | Não |
| 10. Câmera virtual | OBS via pyvirtualcam | Nada | Não |
| Motor de inferência | TensorRT + CUDA + Tensor Cores | **ONNX Runtime CPU** — é a troca central, não tem volta | Não |
| Latência | < 5 ms/quadro (GPU) | Warp p90 72–76 ms aqui; meta < 33 ms total no Xeon | Não |

---

## 5. O que NÃO dá para saber (modelo fechado)

Marque estes itens como **DESCONHECIDO** em qualquer discussão futura.
Não invente número para eles.

1. **Código-fonte do Broadcast / Maxine.** Não está no instalador
   (só nomes e tamanhos de arquivos). Não foi desmontado nem será.
2. **Pesos do modelo Eye Contact.** Chegam por OTA após confirmar
   RTX. Não estão no instalador, não foram baixados, não serão copiados.
3. **Arquitetura exata da rede Maxine.** Sabemos que é encoder-decoder
   desembaraçado (F1). Não sabemos: número de camadas, canais,
   tamanho dos embeddings, como o estado Ri é calculado, nem o
   tamanho do modelo em MB.
4. **Como a normalização pela pose é feita.** Sabemos *que* existe
   (F1). Não sabemos a matriz, o ponto de referência, nem quanto
   ela compensa.
5. **Como a Maxine trata o reflexo especular.** Nenhuma fonte pública
   descreve. O nosso método (tirar e recolocar) vem do icontact,
   não da NVIDIA.
6. **Limiar de confiança de landmark para oclusão.** Sabemos que
   existe (F1). Não sabemos o valor.
7. **Por que o Broadcast 2.3.0 não lista o Eye Contact entre os
   efeitos do File Processor.** A NVIDIA não diz. Não assumir.
8. **Latência e qualidade exatas no PC do Tonny.** Só o teste dele
   no Windows com webcam real responde. Os ms deste Linux não valem
   para o Xeon.

---

## 6. Próximas mudanças no nosso código — v0.4, em ordem

Ordem = maior ganho para o objetivo (olhos naturais ao vivo no Xeon),
com menor risco.

### Prioridade 1 — Deixar o warp mais rápido (o gargalo)

- **O quê:** hoje a correção warp tem p90 de 72–76 ms neste Linux;
  o Geometric tem 3–10 ms. O warp sozinho já estoura a meta de 33 ms.
- **Como:** (a) rodar o `warp.onnx` num recorte menor quando o olho
  é pequeno (ex. 64×48 em vez de 96×64, com `cv2.resize` de volta);
  (b) testar `threads=4` no ONNX Runtime no Xeon (hoje o padrão é 2);
  (c) pular a inferência do warp em quadros alternados e reutilizar
  o mapa de fluxo do quadro anterior (o fluxo muda devagar).
- **Motivo:** sem isso, nada mais adianta — o programa não chega
  a 30 fps no Xeon nem com o resto perfeito.
- **Como medir:** `TESTE_VIDEOS.md` de novo, mesmos 7 vídeos,
  comparar p90 do warp antes/depois.

### Prioridade 2 — Perfil "nvidia-20-30" (faixa igual à da NVIDIA)

- **O quê:** novo perfil em `PERFIS` com olhar 20° total / 30° zero
  (pitch e yaw) e cabeça pitch 15°/25°, yaw 25°/30° — os números
  exatos dos padrões do NIM (F5).
- **Motivo:** o nosso perfil "normal" é mais estreito que o da
  NVIDIA no lateral (12° vs 30°). Pode ser que estejamos desligando
  a correção cedo demais por medo de deformar — medo que veio de
  um teste com foto, não de vídeo.
- **Como medir:** mesmos 7 vídeos + teste no PC do Tonny com G
  ligando/desligando. Se deformar, voltar ao perfil normal.

### Prioridade 3 — Normalizar o recorte pela pose (experimento)

- **O quê:** compensar parte do yaw/pitch da cabeça dentro de
  `recortar()`, antes do modelo (ver seção 3.3, item 1).
- **Motivo:** é o passo 5 da NVIDIA que mais nos falta. Pode
  diminuir a deformação com a cabeça virada.
- **Risco:** o `warp.onnx` não foi treinado com essa normalização.
  Por isso é experimento com botão de voltar, não mudança definitiva.

### Prioridade 4 — Oclusão com dois sinais

- **O quê:** só considerar o olho coberto se (a) a fração de pele
  for alta **e** (b) o diâmetro da íris ficar inválido/muito pequeno.
- **Motivo:** a heurística atual pode desligar com armação grossa
  de óculos ou sombra forte. Dois sinais erram menos que um.

### Prioridade 5 — Parâmetro de tamanho mínimo do olho

- **O quê:** trocar o 18 px fixo por `olho_min_px` no `config.json`
  (equivalente ao `EyeSizeSensitivity` 2–6 da NVIDIA).
- **Motivo:** o Tonny pode sentar mais perto ou mais longe; o
  programa deve se adaptar a ele, não o contrário.

### Depois da v0.4 (não agora)

- Look away opcional (desligado por padrão).
- Tecla para mostrar o olhar estimado (pitch/yaw) na tela.
- Patch único 256×64 — só com um modelo generativo novo.
- Treinar um modelo generativo próprio — trabalho de meses, não de uma versão.

---

## 7. Resumo em linguagem simples

O Broadcast faz assim: pega o quadro, acha o rosto, marca 68 pontos (C306),
mede a posição da cabeça, gira o rosto para uma posição padrão,
recorta **os dois olhos juntos num retângulo de 256×64**, manda esse
retângulo para uma rede que **redesenha os olhos olhando para a câmera**
(mantendo a cor, a luz e os óculos), cola o retângulo de volta no quadro
e manda tudo para a câmera virtual. Se o olhar ou a cabeça passar de
~20°, ele vai desligando aos poucos; se piscar ou a mão tapar o olho,
ele desliga. Tudo isso em menos de 5 ms, porque roda na placa RTX.

Nós fazemos quase o mesmo desenho, mas com as peças trocadas para
caber no Xeon: MediaPipe em vez do detector da NVIDIA, **um recorte
de 96×64 por olho** em vez de um recorte único, e um modelo que
**desloca os pixels** em vez de redesenhar — porque deslocar é leve
e roda em CPU, e redesenhar precisaria da RTX. O que falta copiar
de verdade são os números (faixa de 20°/30°) e a normalização pela
pose — e o que falta resolver de verdade é a velocidade do warp.

O modelo da NVIDIA não está no instalador e não dá para copiar.
O caminho continua sendo o nosso: warp + Geometric + modelo pessoal,
cada versão um pouco mais perto do comportamento dele.
