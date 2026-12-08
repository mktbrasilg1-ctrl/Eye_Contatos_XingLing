# Plano Mestre — Contato Visual (Tonny)

**Documento único de consulta. Atualizado em 2026-12-04 03:46 -03 com TUDO que já
passamos: objetivo, situação, configuração e limitações do PC, regras de como fazer,
ferramentas, o que já foi feito, o que foi aprendido do Broadcast e do teste com vídeos,
e o fluxo até o objetivo. Quando for verificar ou consultar alguma coisa, buscar AQUI
primeiro — nada pode se perder.**

Tudo aqui é Windows 10/11 — sempre. Linux/Mac só entram como fonte de ideia/código
para converter PARA Windows, nunca como destino.

## 1. Objetivo — só os olhos

- **Único objetivo: contato visual / eye contact AO VIVO na webcam.**
- Não é desfoque de fundo, não é enquadramento automático, não é outro efeito.
- Uso em reuniões (Zoom / Meet / Teams) via câmera virtual do OBS.
- Referência: NVIDIA Broadcast / Maxine Eye Contact — criar o NOSSO sistema com a
  mesma função e a melhor qualidade possível na máquina do Tonny, não copiar o
  modelo fechado da NVIDIA.
- É de extrema importância para o Tonny.
- Regra do Tonny: ele dá autonomia total para inspecionar/entender o Broadcast por
  todos os meios possíveis, mas sempre respeitando as limitações técnicas da máquina
  dele (CPU, sem RTX, sem NPU).

## 2. Configuração e limitações do computador do Tonny — NÃO esquecer

- PC: CPU **Xeon E5-2630 v3** (plataforma X99), **16 GB RAM**, placa de vídeo **AMD RX 580 8 GB**,
  webcam USB comum.
- Sistema operacional base: **sempre Windows 10 e Windows 11** (usa os dois).
- **Sem NPU** — não é Copilot+ PC. Windows Studio Effects exige NPU, por isso não roda
  neste PC, e não adianta atualizar o Windows.
- **Sem placa NVIDIA RTX** — NVIDIA Broadcast Eye Contact exige RTX 2060 ou melhor
  + Tensor Cores. Tonny já testou e confirmou: ao vivo, só funciona estável em RTX.
- **NÃO vai trocar a placa de vídeo.** Não oferecer RTX 2060 como solução.
- **Evitar gastar dinheiro.** Preferência por gratuito / open source / GitHub.
- CPU precisa ter AVX2 (Xeon E5 v3/v4 tem).
- Meta de desempenho: **abaixo de 33 ms por quadro** (para ~30 fps).
- Limite de envio de arquivo: só permite 100 MB — por isso o instalador do Broadcast
  (192-193 MB na lembrança dele, 198,2 MB no real) não pôde ser enviado, e foi baixado
  direto no servidor.
- Perguntas ainda sem resposta (não assumir): CPU exata v3 ou v4? Usa óculos?
  Uso principal é reunião ao vivo ou vídeo gravado?

## 3. Situação — o que já sabemos

- Não existe outro aplicativo maduro, ao vivo, só na CPU, comprovado no Win10 + Win11
  com RX 580. Pesquisa profunda entregue em página "Opções de Contato Visual".
- Dos 50 repositórios GitHub pesquisados, só ~8 são apps de correção ao vivo e só 3-4
  dizem funcionar no Windows só na CPU. O resto é biblioteca, pesquisa, estimativa de
  olhar ou infraestrutura. Nenhum foi testado no PC do Tonny.
- Top 3 gratuitos para testar primeiro (ainda não testados por ele):
  1. amanvicky/Open-Broadcast — sem GPU, Geometric + Neural, Windows setup.bat/run.bat
  2. aarontran321/FaceRay — CPU, MediaPipe, OBS Virtual Camera (só verificado no macOS)
  3. amanvicky/Gazester — Windows install.bat, CNN + MediaPipe (sem saída de câmera virtual declarada)
- Alternativas pagas/hardware já apresentadas (FaceStream AICONTACT, Casablanca,
  Center Cam, PlexiCam, teleprompters) — nenhuma escolhida/testada ainda.

## 4. Nosso projeto — Contato Visual

- Base: **icontact (berkayozdemr/icontact)**, portado de Rust para Python.
- Pipeline nosso: Webcam → MediaPipe Face Landmarker → modelo warp.onnx (desloca pixels
  do olho) → OBS Virtual Camera → Zoom/Meet/Teams. Só a região dos olhos muda.
- Modelo pessoal: U-Net residual, treinado com os próprios olhos do Tonny
  (coletar.py → treinar.py), só é salvo se melhorar de verdade no teste final.
- Original v0.2 em: `~/workspace/projetos/contato-visual/v0.2-original/` — NÃO tocar.
- **v0.3 entregue** em `~/workspace/projetos/contato-visual/v0.3/`:
  modo Geometric (tecla V), proteção de reflexo especular (tecla H),
  guarda de oclusão (tecla O), padrão 640x480, pulo de quadros, verificar.py/bat,
  PROJETO.md v0.3 + ANALISE_PROFUNDA.md.
  Zip: `~/workspace/projetos/contato-visual/contato-visual-v0.3.zip`
- **v0.3.1 entregue** em `~/workspace/projetos/contato-visual/v0.3.1/`:
  3 melhorias após teste com 7 vídeos (ver seção 8): segura o rosto 0,25 s
  (anti-tremeluzir), aviso "rosto pequeno: chegue mais perto da câmera"
  (olho < 18 px a 640), troca automática para o Geometric se continuar lento
  (> 40 ms mesmo pulando 2 quadros). Zip: `contato-visual-v0.3.1.zip`.
- v0.3 e v0.3.1 NÃO foram testadas no Windows com webcam real — só teste interno
  em Linux (fumaça com imagem sintética + 7 vídeos). Primeiro teste no PC do Tonny
  ainda pendente: instalar.bat → verificar.bat → iniciar.bat, anotar ms/quadro.

## 5. Repositórios e ferramentas para usar

- **icontact** — base do projeto (MIT/Apache-2.0).
- **Open-Broadcast** — ideia do modo Geometric (sem licença, NÃO copiar código, só a ideia).
- **FaceRay / Gazester** — referências de CPU + MediaPipe.
- **storytold/craft-anything** — metodologia de inspeção: Study → Build → Check → Ready,
  modos Clean room / Deep, 320 ferramentas, evidência com confiança e limitações.
  Apache-2.0, ~48 mil estrelas, early alpha. Decisão registrada: NÃO clonar/compilar
  o craft-anything-cli aqui (sem toolchain Rust, build grande, pouca RAM livre —
  travaria o trabalho). Usar o checklist dele com ferramentas simples
  (file, strings, PE, listagem 7z).
- **Ghidra / radare2 / Rizin + Cutter** — ferramentas clássicas de engenharia reversa,
  gratuitas, para análise estrutural quando necessário.
- **NVIDIA Broadcast v2.3.0** — referência oficial, NÃO fonte de código/modelo.
  Página: https://www.nvidia.com/pt-br/geforce/broadcasting/broadcast-app/
  Download oficial: https://international.download.nvidia.com/Windows/broadcast/2.3.0/NVIDIA_Broadcast_v2.3.0.71988672.exe

## 6. Regras da engenharia reversa / inspeção do Broadcast — como fazer

- Baixar SÓ do site oficial da NVIDIA, nunca de mirror.
- Inspecionar SEM instalar/rodar (aqui é Linux, sem GPU Nvidia).
- Análise estrutural apenas: tamanho, hash, tipo de instalador, PE, DLLs, strings,
  nomes/tamanhos de arquivos e modelos (metadados).
- **NÃO extrair, copiar, reutilizar ou reconstruir o modelo proprietário Maxine,
  NÃO quebrar licença ou proteção, NÃO burlar verificação de GPU.**
- O que aprender: pipeline, resolução de entrada, etapas, como o Eye Contact
  é organizado — e aplicar as IDEIAS ao nosso projeto open-source.
- Metodologia Craft Anything: Study com evidência (o que foi verificado, confiança,
  cobertura, limitações), "checked, not guessed" — não adivinhar. Tudo que não foi
  encontrado em fonte pública ou na inspeção é marcado como DESCONHECIDO.
- **Confirmação do Tonny (2026-12-04 05:54): FOCO TOTAL 100% no executável
  do Broadcast.** Ele não vai comprar nada, não vai instalar hardware NPU —
  tem que usar a máquina que ele já tem, com as ferramentas disponíveis.
  Antes de mexer em repositórios ou qualquer outra coisa, a primeira coisa
  e mais importante é a engenharia reversa completa do executável
  (configuração, metodologia, como ele utiliza tudo) para ter a base
  completa; se não tem a informação completa, tem que buscar. Seguir à
  risca, com os registros como já estão sendo feitos.

## 7. O que foi aprendido do Broadcast — inspeção + pipeline

### 7.1 Inspeção do instalador (relatório completo em inspecao-broadcast/INSPECAO_BROADCAST.md)

- Baixado do domínio oficial `international.download.nvidia.com`, sem mirror.
- Tamanho exato: **198.199.864 bytes = 189,0 MiB (198,2 MB)**. SHA256:
  `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`.
  Versão 2.3.0, build 71988672. Nada foi instalado, executado ou extraído além
  de listagem por metadados.
- Tipo: auto-extrator **7-Zip SFX**. Casquinha PE32 de 32 bits (~1 MB) que extrai
  para `%temp%\NVIDIAMaxineClient` e roda `setup.exe`.
- Descompactado: **283 entradas (265 arquivos + 18 diretórios) / 733.905.263 bytes (~700 MiB)**.
- **Achado principal: os modelos Maxine NÃO estão no instalador.** Nenhum
  `.onnx`, `.trt`, `.engine`, `.pt` ou `.weights`. Os modelos chegam por OTA
  após a instalação (manifesto `FeatureVersionList.txt` + `NvBroadcastInstallerOTAUtility.exe`
  + libcurl/libssl), só após confirmação de RTX. Ou seja: não existe "arquivo do
  Eye Contact" para copiar — o caminho continua sendo criar o nosso próprio modelo.
- Organização que vale copiar: UI Electron separada do processamento
  (`NVIDIA Broadcast.exe` 201 MB + `app.asar` 104 MB na frente;
  `NvBroadcastCore.dll` de só 3 MB atrás), câmera virtual como peça pequena
  e separada (~563 KB, x64/x86), OpenCV 4.10 empacotado inteiro (72 MB —
  valida nosso uso de OpenCV/biblioteca pronta), configuração fora do código
  (`.bin`/JSONs de config). Manter detecção, correção, reflexo, oclusão e saída
  virtual como peças independentes com liga/desliga.
- A NVIDIA shippa uma Skill para agentes dentro do instalador
  (`skills/nvidia-broadcast/SKILL.md`, 41.930 bytes) e um servidor MCP
  (`NvBroadcastMCP.exe`, 828 KB) — confirma que operar por comandos externos
  e documentar o programa em texto simples é um desenho válido.
- Limite principal: não dá para aprender o comportamento interno do Eye Contact
  nem copiar nada de IA desta inspeção — nada foi rodado (Linux, sem RTX),
  os modelos não estão no pacote, TensorRT/CUDA não aparecem como runtime
  instalável — o processamento de IA depende de runtime baixado depois
  + Tensor Cores, que a RX 580 não tem. É o limite físico do projeto.
  **Atualização 2026-12-04 04:00:** as DLLs pequenas e o `app.asar` JÁ foram
  inspecionados por dentro (strings, cabeçalho PE, cabeçalho JSON do asar) —
  ver §7.4 e `MAPEAMENTO_COMPLETO.md`.

### 7.2 Pipeline do Broadcast / Maxine — 10 passos (detalhes em PIPELINE_BROADCAST.md)

Fontes públicas: blog técnico NVIDIA Maxine Eye Contact (2023-01-12), docs Maxine
NIM + AR SDK, DeepWarp (arXiv:1607.07215), ECC-Net Intel (2019).

1. Captura — até 1920×1080 @ 30 fps, Windows, RTX.
2. Detecção do rosto — 1 rosto, o maior, depois rastreado.
3. Landmarks 2D — 68 pontos no cliente (126 é a outra variante válida do SDK, sem caminho no cliente — C301), cada um com confiança.
4. Pose da cabeça 6DOF (quaternion + translação).
5. Normalização do rosto pela pose.
6. **Recorte do eye patch — um recorte único de 256×64 px com os dois olhos**,
   do quadro normalizado.
7. Rede encoder-decoder desembaraçada: estima o olhar + embeddings, gira só o
   fator "olhar" e **REGENERA o patch inteiro**. Treino: ~4 milhões de imagens,
   25% sintéticas. Latência < 5 ms/quadro com TensorRT.
8. Controles — cone de ~20°, queda suave, piscada/oclusão, look away opcional,
   filtro temporal. Números públicos: olhar 20°/30° (low/high), cabeça pitch
   15°/25° e yaw 25°/30°, piscada via `DetectClosure`, `EyeSizeSensitivity` 2–6
   (padrão 3).
9. Blending do patch de volta com transformação inversa.
10. Saída pela câmera virtual própria do Broadcast → Zoom/Meet/Teams/OBS.

Diferenças centrais para o nosso:
- Recorte: NVIDIA 256×64 único, normalizado pela pose. Nós: dois recortes 96×64
  por olho, alinhados pelos cantos (`FRACAO_CANTOS = 0,55`, olho esquerdo espelhado).
  Não é erro nosso — é a arquitetura warp (ECC-Net/DeepWarp também trabalham por
  olho, 64×32 no ECC-Net). Trocar para 256×64 agora quebraria o `warp.onnx`;
  o ganho real é normalizar o recorte pela pose.
- Modelo: NVIDIA **regenera** os olhos; nós **deslocamos** os pixels
  (fluxo + brilho, como o ECC-Net). Por isso o nosso não inventa detalhes,
  mas deforma quando o olhar é muito grande.
- Controles: nosso perfil "normal" é mais estreito no lateral (5°/12° vs 20°/30°
  da NVIDIA) — provavelmente desligamos cedo demais.
- O que NÃO dá para saber (8 itens DESCONHECIDO no documento): código-fonte,
  pesos, arquitetura exata, como normaliza, como trata reflexo, limiar de
  confiança, etc. **Atualização 2026-12-04 04:00:** mapeamento completo
  concluído (`MAPEAMENTO_COMPLETO.md`) — 2 resolvidos (código-fonte e File
  Processor, ambos negativo verificado), 3 parcialmente (pesos, arquitetura,
  normalização), 3 continuam desconhecidos (reflexo, limiar de oclusão,
  latência no PC do Tonny). Ver §7.4.
  **Atualização 2026-12-04 (segunda rodada):** nova contagem — 2 resolvidos,
  **4 parcialmente** (entra a latência: mecanismo e fórmula exatos do
  Broadcast decodificados do binário — aviso a 110% do orçamento de quadro,
  36,67 ms a 30 fps, evento 25), **2 continuam desconhecidos** (reflexo e
  limiar de oclusão — agora com o motivo: não existem no cliente, vivem no
  modelo por OTA). `nvbcast_vfx_rl` identificado como "Studio lighting
  models". Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA2.md`.

### 7.4 Mapeamento completo (2026-12-04 04:00) — fonte principal: o executável

Detalhe completo em `MAPEAMENTO_COMPLETO.md` e em
`BROADCAST_ANALISE.md` (§3.2–3.4, §5, §6, §7, §10). Resumo:

- **Inspeção profunda do binário (extraído do programa):**
  `NvBroadcastCore.dll` (3.209.328 bytes): CUDA 716× nas strings, TensorRT
  3×, `onnx` 0×, `cudnn` 0×, seção `.nv_fatb` 259 KB (kernels CUDA
  embutidos), exports `NVMXNCLT_*` (Maxine Thin Client) e
  `NVAFXPLUGINAPI_*` (Start/StopPipeline), imports `nvcuvid.dll`,
  `nvEncodeAPI64.dll` (NVENC), OpenCV 4.10 (só 11 funções), Media
  Foundation, D3D11. Nome interno do Eye Contact: `GazeRedirection`,
  classe `NvMaxineGazeWarp`, pacote OTA `nvbcast_ar_gw_v0_8`.
  Parâmetros do SDK: `EyeSizeSensitivity` 2–6 (padrão 3),
  `Output_GazeDirection`, `OutputGazeVector`.
  `app.asar` (109.414.492 bytes): cabeçalho JSON de 4.724.563 bytes,
  **17.860 arquivos**; a lógica do Eye Contact NÃO está na UI
  (`eye_contact` 1× no bundle, só em tabela de localização; gateway MCP
  0 menções ao olho; `main.js` ofuscado).
- **Trava RTX é dupla — técnica + intencional (5 camadas, com strings
  exatas do programa):** instalador (`.nvi`: `NvBroadcastSupportedGPUCheck`
  + `NvBroadcastMinDrvCheck`, driver 572.61, mensagem "NVIDIA Broadcast
  does not support your current GPU. An NVIDIA RTX-enabled GPU is
  required."); checagem offline (`isTensorCoreGPU()`); validação OTA por
  GPU ("OTA validation failed for all available tensor-core GPUs.");
  download condicionado ("No Tensor core GPU found!"); em execução ("No
  Nvidia RTX GPU found in active mode."). Critério: Tensor Cores + driver
  ≥ 572.61. "GeForce" aparece 0×; nenhuma lista de GPUs no pacote.
- **Pesos:** NÃO estão no instalador (verificado no programa). Oferecidos
  publicamente em parte: NGC/NIM v1.5.1 e AR SDK (`nvargazeredirection`),
  formato **TensorRT** (não ONNX), conta NGC + chave de API obrigatórias.
  Tamanho DESCONHECIDO. Licença restritiva (destilação proibida) — NÃO
  baixar nem reutilizar; treinar do zero com dados próprios continua sendo
  o caminho.
- **O que muda na v0.4:** manter as prioridades do §7.3 e acrescentar
  parâmetro de sensibilidade de tamanho do olho (2–6, padrão 3), inspirado
  em `EyeSizeSensitivity`; expor/logar o vetor de olhar para debug. O nome
  interno `GazeWarp` confirma que nosso warp está no caminho certo.
  Não procurar lógica de IA no JS da UI; não tentar decifrar os `.bin`.

### 7.5 Terceira rodada (2026-12-04, 04:51–09:00 -03, aprox.) — Ghidra + todas as áreas

Detalhe completo em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA3.md`,
`BROADCAST_ANALISE.md` §3.6 e §10.15–10.21, `MAPEAMENTO_COMPLETO.md` §4.5.

- **Ghidra 12.2 instalado de verdade** (OpenJDK 25 — o 21 foi recusado;
  modo headless, heap 768 MB; script próprio `DecompileAddrs.java`).
  DIE 4.0.0 instalado (inventário de compiladores: 3 toolchains no pacote;
  UI Electron com Squirrel 1.0.0-1.9.1). FLOSS 3.2.0 com timeout (600 s,
  sem resultado) e capa 10.0.0 sem regras (não rodou) — tudo registrado
  com erro exato.
- **Descompilação do Core:** setup do GazeWarp é a função real
  `FUN_1801672a0` @ 0x1801672a0 — ordem exata: ModelDir → criar
  GazeRedirection → CUDAStream → **UseCudaGraph = 0 (desligado
  explicitamente)** → Landmarks_Size → EyeSizeSensitivity → EnableLookAway
  → carregar → OutputGazeVector → **OutputHeadTranslation (3 floats) —
  o cliente lê a translação da cabeça** → OutputGazeDirection. Latência é
  a função real `FUN_1801286a0` @ 0x1801286a0 — janela deslizante (ring
  buffer + soma), evento `video-effects-quality-drop-lowend-GPU`,
  callback 25, **cooldown > 120 s confirmado** (relógio em ns). **(C94 (40): confirmado — 120 s; a correcção da R13 ('60 s') estava errada; ver C86/C108.)**
- **Descompilação do ThinClientExt:** `isTensorCoreGPU()` é
  `FUN_10004ff0` (enumera dispositivos, propriedades 0x20010/0x20050,
  retorna 1 se valor > 351); o portão é `FUN_1000c46c` — se não é Tensor
  Core **OU** driver **< 0xdfad** → "Error in installer extension."
  (linha 751). **Limiar do driver é o inteiro 57261** — "572.61" é só a
  forma de exibição. **O instalador escreve `127.0.0.1
  maxine-plugin-extensions.nvidia.com` no hosts do Windows.**
- **Run 4 do Ghidra — CONCLUÍDA e registrada em tempo real:**
  `isTensorCoreGPU()` usa **NvAPI** (não SetupDi — correção da 2ª
  rodada): `NvAPI_EnumPhysicalGPUs` (0xe5ac921f) +
  `NvAPI_GPU_GetArchInfo` (0xd8265d24) + `NvAPI_GPU_GetGPUInfo`
  (0xafd1b02c) + `NvAPI_SYS_GetDriverAndBranchVersion` (0x2926aaad),
  resolvidas dinamicamente por `nvapi_QueryInterface` (IDs confirmados
  na tabela oficial `NVIDIA/nvapi`, MIT). **0x20010/0x20050/351
  RESOLVIDOS:** 0x20010 = `NV_GPU_ARCH_INFO_V2` (arquitetura, offset 4),
  0x20050 = `NV_GPU_INFO_V2` (`tensorCores`, offset 20), limiar 351 =
  Turing (0x160) ou mais novo; lógica: `tensorCores != 0` **E**
  `architecture_id > 351`. Prova em assembly: `mov %eax,%esi` após o
  `call isTensorCoreGPU` + tail-jmp p/ `FUN_1000c46c` — o ESI do portão
  É o retorno. `FUN_1000c563` é epílogo de sucesso (não gatilho OTA).
  Novos desconhecidos: 3 IDs NvAPI privados (0xad298d3f, 0x33c7358c,
  0x593e8644) e o nome da função do 2º local de chamada (0x1000b6df).
- **Arquivo completado com todas as áreas** (não só os olhos): fundo
  virtual, áudio/voz (driver `.inf` completo — USB falso
  `USB\VID_0956&PID_9001`, "RTX-Audio Point", microfone e alto-falante
  virtuais; `DriverVer` 08/06/2026 1.1.0.1 diverge do `.nvi` 1.0.1.42),
  enquadramento, luz virtual (5 HDRs `vkl_*` no pacote base),
  processamento de arquivos (`eyeContact` ausente — reforça o negativo),
  telemetria (única URL nvidia.com no Core é de telemetria),
  dispositivos/resolução + Stream Deck/S2S/LivePortrait (12 ferramentas
  MCP: 10 de agente + 2 do Stream Deck). Arquitetura thin client → servidor
  Maxine por UDP com **Opus/SRTP**.
- **Contagem mantida: 2 resolvidos, 4 parcialmente, 2 desconhecidos (5 e
  6)** — com provas mais fortes (bateria nova de palavras
  blink/glasses/reflect/iris/pupil/sclera/eyelid/wink = 0 no cliente).
  Novos desconhecidos: valores de `minimumTensorCores` (só os nomes dos
  campos existem); 3 IDs NvAPI privados (0xad298d3f, 0x33c7358c,
  0x593e8644) e o nome da função do 2º local de chamada de
  `isTensorCoreGPU()` (0x1000b6df). **Resolvidos na run 4:**
  significado de 0x20010/0x20050/351 e o papel de `FUN_1000c563()`.
- **O que muda na v0.4 (novo):** expor/logar a translação da cabeça
  (como o vetor de olhar); aviso de latência alta no limiar 110%
  (36,67 ms a 30 fps) em vez de só trocar para Geometric em silêncio;
  `UseCudaGraph = 0` é só nota (não usamos CUDA).

### 7.6 Quarta rodada (2026-12-04, 05:43–) — `CheckConstraint`, init NvAPI, fim dos 2 desconhecidos

Detalhe completo em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA4.md`,
`BROADCAST_ANALISE.md` §3.7, `MAPEAMENTO_COMPLETO.md` §1 e §5.

- **2º local de chamada RESOLVIDO: `CMaxineThinClientExtSite::CheckConstraint`**
  (`FUN_1000b520` @ 0x1000b520, Ghidra run 5a). Avaliador genérico de
  **6 constraints** por nome, com out-param 1 (passou) ou **7**
  (arquitetura incompatível): `NvBroadcastMinDrvCheck` (driver >= 57261),
  `NvBroadcastSupportedGPUCheck` (portão RTX pela via genérica),
  **`RTXVoiceRemovalCheck` (nome NOVO — só no código, em nenhum `.nvi`)**,
  `OemInfNbxInstallSupportCheck`, `NvBroadcastOfflineGpuArchCheck`,
  `NvBroadcastInstallerArchCheck`. Arquivo-fonte embutido:
  `MaxineThinClientExtSite.cpp`, linhas 570–571.
- **Init NvAPI descompilado** (`FUN_10077a20`/`FUN_10077970`/`FUN_10077b60`):
  carrega `nvapi.dll` **ou `nvpowerapi.dll`** (índice 1, nunca usado aqui);
  resolve `nvapi_QueryInterface` ou `nvapi_pepQueryInterface`; modo 1
  chama `0xad298d3f(1)` (nunca usado aqui — código morto neste build).
  **Hooks de tracing em volta de TODA chamada NvAPI** (4 thunks):
  `hook1(funcId, &slot8bytes)` antes, `hook2(funcId, &slot, status)`
  depois; só mantidos se ambos resolverem (objdump-verificado — o Ghidra
  tinha invertido um teste). **17 variantes de hash, 0 acertos: IDs NvAPI
  não são deriváveis do nome** — brute-force por nome é beco sem saída.
  As duas cópias do ThinClientExt são o mesmo código (562 bytes
  diferentes, todos fora do código — só assinatura).
- **DESCONHECIDO nº 5 (reflexo) — RESOLVIDO (negativo documentado):**
  nenhum parâmetro de reflexo no AR SDK nem no NIM; "eyeglasses" é fator
  latente do sujeito que o modelo preserva; reflexo forte só degrada o
  efeito (StoryCut/NIM oficial).
- **DESCONHECIDO nº 6 (oclusão) — PARCIALMENTE RESOLVIDO:** não há limiar
  numérico — é a flag **`DetectClosure`**, padrão **On** no AR SDK
  (padrão 0 no NIM 1.0.0 — divergência registrada); o cliente nunca
  ajusta → ligada no Broadcast.
- **Contagem nova: 3 resolvidos (1, 5, 7), 5 parcialmente (2, 3, 4, 6, 8),
  0 desconhecidos** — primeira vez sem nenhum dos 8 totalmente
  desconhecido. Ressalva: "parcial" não é "100% rastreado" — o que falta
  continua no modelo por OTA ou só existe no PC do Tonny com RTX.
- **Novos itens p/ v0.4:** transição **linear** entre Low e High (não
  corte seco) no perfil "nvidia-20-30"; oclusão como flag de fechamento,
  não limiar numérico; `EyeSizeSensitivity` aceitar 2–6 e documentar a
  divergência (NIM 2–6 vs AR SDK latest 2–5); `MultiPerson` (até 8
  faces) e `GazeRedirect` (estimation-only) só registrar, não copiar.
- **capa com regras oficiais:** zip baixou (1.057 regras), mas a execução
  travou (timeout 300 s, EXIT=124) — mesma classe de falha do FLOSS.
  Telemetria do gateway MCP lida por completo (**não vaza caminhos de
  arquivo**). `.rsrc` do instalador/`setup.exe` extraído. Divergência
  VAD confirmada (`.inf` 1.1.0.1 vs `.nvi` 1.0.1.42).
  `NvBroadcastContainer` não existe no pacote (resto de arquitetura
  antiga).
- **Runs 6 e 7 do Ghidra no Core — CONCLUÍDAS (reforço do Tonny 06:01:
  o desconhecido tem que ser descoberto, análise linha por linha até
  100% do executável).** Run 6 (`FindGazeWarp`, EXIT=0, 290 s): 3 strings
  com xrefs em 8 funções; RTTI `.?AVNvMaxineGazeWarp@@` é a única outra
  ocorrência do nome da classe no Core. Run 7 (`-noanalysis`, EXIT=0,
  23 s, 0 ERROR): 7 funções, 3.267 linhas, análise linha por linha no
  §3.11 do relatório: `getOTAPaths` (mapa de 5 pacotes OTA — `vfx_rl`
  pedido por nome, fora do manifesto de 9 pacotes), fábrica de efeitos
  (12 nomes, mutex próprio +0x26), criação preguiçosa, **Run por quadro
  do GazeWarp (handle +0x150, origem +0x50, destino +0x58, mutex global
  5.000 ms, EyeSizeSensitivity +0x1a8 só com reload do efeito)**,
  roteador de parâmetro (vtable +0x10, desconhecido → -12), executor do
  pipeline (resize → face track → green screen/denoise → gaze → relight
  → blur); `FUN_180143190` (códigos de tipo 0/1/2/0xc/0xd) sem papel
  confirmado — **resolvido na rodada 5 (montador da cadeia)**.
  **Imports do Core: 0 NvAR — SDK dinâmico via `nvARPose.dll`, não
  estático (correção da rodada 5)**; CUDA/TensorRT/NvAPI por
  `LoadLibrary`/`GetProcAddress`. **capa no `NvBroadcastMCP.exe`
  FUNCIONOU (EXIT=0, 213 s, 97 linhas)**: WinHTTP + named pipe,
  RC4/XOR/Base64, hash FNV (10×), anti-análise, 46× link dinâmico,
  inspeção de PE.

### 7.7 Quinta rodada (2026-12-04, 06:07–) — `CheckConstraint` fechado, thunks NvAR, cadeia do quadro, atalhos CPU

Detalhe completo em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA5.md`,
`BROADCAST_ANALISE.md` §3.8, `MAPEAMENTO_COMPLETO.md` §4.7.

- **As 6 funções do `CheckConstraint` descompiladas** (Ghidra run 5b,
  ThinR4, EXIT=0, 1.418 linhas): `IsRTXVoiceAppInstalled`,
  `NVSupportRTXBroadcast`, `SupportNBXInstallPackage`,
  `IsOfflineGpuArchitectureMatch` (turing 0x160, ampere 0x170, ada
  0x190, blackwell 0x1b0), `IsInstallerArchitectureMatch` ("x64" ↔ x86,
  "arm64" ↔ ARM64, via `IsWow64Process2`), busca de pacote no manifesto.
  **Código 7 = "arquitetura de GPU incompatível" (fechado).**
- **CORREÇÃO — SDK dinâmico, não estático:** os 5 thunks resolvem
  `NvAR_SetObject` / `NvAR_SetS32` / `NvAR_SetU32` / `NvAR_Load` /
  `NvAR_Run` por `GetProcAddress` (cache thread-safe; falta → -11); o
  carregador (`FUN_180154740`) lê o diretório dos modelos (OTA), ou
  `NV_AR_SDK_PATH`, ou `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`,
  e carrega **`nvARPose.dll`**.
- **`FUN_180143190` RESOLVIDO — montador da cadeia de efeitos**
  (Denoising → GazeRedirection → Face Track → GreenScreen → Transfer →
  Transfer → Blur → Vignette → Relighting; o gaze é montado logo depois
  do denoise, antes do fundo e da luz). `FUN_180126460` = (re)construtor
  da cadeia; `FUN_18013ce60` = preparação por quadro (sync de eventos
  CUDA). Inventário NvAR completo: 15 parâmetros; o cliente não ajusta
  `DetectClosure`, limiares, `MultiPerson`, `GazeRedirect` nem
  `ModelCacheDir`.
- **ATALHO — DirectML na RX 580 (reforço do Tonny 06:07, todas as
  vertentes):** docs do ONNX Runtime exigem só DirectX 12 ("AMD GCN 1st
  Gen and above") — a RX 580 (Polaris, GCN 4ª geração) se qualifica;
  `warp.onnx` é opset 17 e não usa `GridSample` nem `DeformConv`;
  `onnxruntime-directml` 1.24.4 tem wheel `cp312-win_amd64` (PyPI).
  **A testar no PC do Tonny — item novo da v0.4.** ECC-Net prova que
  fluxo+brilho roda em tempo real na CPU, mas os pesos não são públicos
  (patente US 11,699,217) — não existe modelo público pronto com a
  qualidade do Broadcast para baixar. Regra (MEMORY.md 06:13): **não
  recriar os arquivos do Broadcast sem a trava nem burlar a checagem
  deles** — o atalho é no NOSSO sistema (CPU, sem RTX/NPU), com a
  estrutura/metodologia extraída.
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** Ghidra 12.2: sintaxe `-script` não existe mais —
  usar `-process <prog> -postScript <script>` (3 tentativas registradas
  com o erro exato). capa: subconjunto de regras falha por dependências
  entre regras; **com as 1.057 regras o capa NÃO terminou no
  ThinClientExt (timeout 600 s, EXIT=124, 0 linhas)** — mesmo da rodada
  4; próxima tentativa: backend `pefile`.

### 7.8 Sexta rodada (2026-12-04, 06:27–) — os 3 modos de reconcile, capa encerrado, caminho da instalação e o pensamento do programador

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA6.md`,
`BROADCAST_ANALISE.md` §3.9 e §10.22, `MAPEAMENTO_COMPLETO.md` §4.8.

- **As 3 variantes de "processar um quadro" — RESOLVIDO (correção da
  hipótese da rodada 5):** são os **3 modos de reconcile do grafo de
  nós** (`fresh` / `incremental` / `resolution-retarget`,
  `FUN_180146450` / `FUN_180149230` / `FUN_18014b770`), todos chamados
  SÓ por `FUN_180126460` (r2 `axt`). Despacho: mudança de resolução →
  retarget; sem grafo anterior → fresh; senão → incremental.
- **`FUN_180144300` (destruir nós obsoletos) e `FUN_180144cd0` (busca
  no mapa) — RESOLVIDOS**; run 11 do Ghidra (EXIT=0, 0 ERROR, 624
  linhas): `FUN_180144000`, `FUN_180120490` (insert no mapa, não
  criação do nó) e `FUN_18014c1b0` (aplicar presets — o Face Track
  recebe o fps; nó nulo → -12) **[correção da rodada 12: antes
  registrado como proporção largura/altura do quadro]**.
- **capa com backend `pefile` no ThinClientExt — ENCERRADO:** o backend
  só cobre escopo de arquivo (1.397 regras, 7.946 features, 3 casaram:
  PDB path, COM DLL, anti-debug leve); `vivisect` não termina.
- **Manifesto do `setup.exe` — RESOLVIDO** (5 GUIDs `supportedOS`;
  requisito Win 10 vive no `setup.cfg`); **`NvBroadcastContainer` —
  RESOLVIDO** (entrada legada de desinstalação, sem binário).
- **Caminho completo da instalação — MAPEADO passo a passo** (reforço
  do Tonny, 06:32): SFX → NVI2 → portões → fases → OTA → lançamento;
  `MinDrvCheck` + `SupportedGPUCheck` vivem no pacote `NvModels`
  v0.9.0.5, não no do cliente; extensão COM com 37 métodos; OTA baixa
  os 9 pacotes v0.8.0 (incl. `nvbcast_ar_gw_v0_8`, o do olhar);
  `skipotadownload` = true. **Pensamento do programador — REGISTRADO**
  (reforço do Tonny, 06:34; `BROADCAST_ANALISE.md` §10.22): tudo é um
  portão sim/não com mensagem própria; a trava da placa é um portão no
  meio do caminho; cada etapa gera o artefato que a próxima precisa; o
  mesmo padrão se repete em runtime.
- **OTA utility offline — NÃO executado; só o que seria preciso**
  (flags por strings); **pende da decisão do Tonny.**
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** Novos parciais: `skipotadownload`, ordem
  NVI2↔`CustomInstallPhase`, `FUN_180143cc0` / `FUN_1801453e0` /
  `FUN_18014d110` sem análise linha por linha.
- **Novo item p/ v0.4:** logs por falha no estilo do reconcile
  ("Failed to initialize / reconfigure / retarget Node Manager...",
  "Could not initialize newly created node graphs", "Could not
  retarget node graph buffers", "Post-process parameter preset count
  mismatch") no nosso log em arquivo.

### 7.9 Sétima rodada (2026-12-04, 06:38–) — ordem NVI2↔CustomInstallPhase, skipotadownload, ciclo de vida do nó, executor, inventário de mensagens

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA7.md`,
`BROADCAST_ANALISE.md` §10.23–§10.26, `MAPEAMENTO_COMPLETO.md` §4.9.

- **Ordem NVI2↔CustomInstallPhase — RESOLVIDA no essencial:**
  `FUN_1000c160` é um despachante por nome de ação; quem chama é
  `CInstallationCheckingBase::PerformExtensionsCallbackAction`
  (`FUN_100f1840`), no pre-install check, no install check e no corredor
  genérico de fases. Caminho de 14 passos fechado — o portão da placa
  fica no passo 11, depois de copiar tudo.
- **skipotadownload — padrão `true`, efeito em runtime DESCONHECIDO
  (correção da run 14b):** padrão `true` (`NvMaxineModels.nvi`
  linha 17); ordem no código: construir-propriedade →
  `isTensorCoreGPU()` → portão (aborta antes de baixar) → epílogo →
  download. **O epílogo chama `InstallOTADependencies`
  INCONDICIONALMENTE — não há `if (skipotadownload)` no código lido;
  a afirmação anterior ("com `true`, o instalador pula o OTA") foi
  retirada.** Onde o valor do bool é lido foi RESOLVIDO na rodada 8
  (§7.10): é buscado do mapa para um objeto na pilha que ninguém lê
  — propriedade morta. `InstallOTADependencies`, `ProcessOTAFeatureDownload` e
  `ProcessOTAFeatureVerification` descompilados; **run 14b fechou os
  helpers: 21 eventos de progresso por feature (0–100% em passos de
  5%), `--getfeaturecount` com timeout de 10 s**.
- **Ciclo de vida do nó — RESOLVIDO linha por linha (init + retarget):**
  `FUN_1801453e0` e `FUN_180149c80`; destroy/recreate só dos nós
  sensíveis à resolução. **Executor `FUN_18014d110` — RESOLVIDO linha
  por linha:** monta e valida a corrente; ordem fixa dos 7 tipos com o
  olhar em 3º; `"AIGS mask is invalid"` nas junções GreenScreen/Blur.
- **Inventário das mensagens de erro do instalador — FEITO** (.nvi,
  NVI2, extensão, OTA, Core). **OTA offline — NÃO executado; só
  registrado; pende da decisão do Tonny.**
- **Incidente:** a run 13 do Ghidra (Core) foi morta por restart do
  serviço (SIGTERM) e o JDK 25 sumiu (diretório de sistema efêmero);
  o replay de apt do sistema estava reinstalando os pacotes. **Resolvido
  nesta rodada:** JDK 25 Temurin em `~/.cache/jdk/` (sobrevive a
  restarts); run 13 refeita como 13c (EXIT=0, 8/8 funções) — o "buffer
  temporário do grafo" é um `NvCVImage`; fase A do executor reseta os
  nós (correção). Run 14 **concluída como 14b** (EXIT=0, 0 ERROR, 1.211
  linhas, 7/7 funções) — ver a correção do `skipotadownload` acima.
  Faltam para a rodada 8: onde o valor de `skipotadownload` é lido;
  GUID de `IID_INVExtensionSite`; `FUN_100f1840` linha por linha.
  **(Resolvidos na rodada 8 — ver §7.10.)**
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Novo item p/ v0.4:** ordem denoise → olhar → fundo → luz como
  padrão documentado; "máscara inválida → log e não executa" como
  equivalente do nosso guarda de oclusão; retarget só do que depende
  da resolução (MAPEAMENTO_COMPLETO.md item 20).

### 7.10 Oitava rodada (2026-12-04) — skipotadownload, GUIDs, PerformExtensionsCallbackAction, roteador, carregadores

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA8.md`,
`BROADCAST_ANALISE.md` §10.27, `MAPEAMENTO_COMPLETO.md` §4.10.

- **skipotadownload — RESOLVIDO (é escrito, nunca lido):** 1 xref no
  pacote; 0 condições no `.nvi`; 0 no utilitário OTA. **Correção:**
  o construtor BUSCA o valor no mapa de propriedades (não registra).
  O objeto na pilha nunca é lido — propriedade morta.
- **GUIDs — RESOLVIDOS:** `IID_INVExtensionSite =
  {7DE104B3-F612-43D5-99F6-89E4888AC024}` (4 provas);
  `CLSID_UseNVExtensionSite =
  {F9FF88F6-68E8-4EC9-87C7-E97CDB51F2F2}` (call site + 2 cópias do
  ThinClientExt). Guarda CFG é stub vazio. 3ª interface do site
  `{3D3F02A4-...}` sem nome (rodada 9). IIDs das 3 fases:
  Analyze, Initialization, after constraints check.
- **`PerformExtensionsCallbackAction` + corredor — RESOLVIDOS linha
  por linha:** loop pelos sites; `__RTDynamicCast` CNVExtension →
  INVExtension; `CustomInstallPhase` slot 20 da interface (slot 12
  na classe); fases initialization → Analyze → constraints → after
  constraints check; 3 callbacks com IIDs próprios; ordem do
  `InternalLoad` fechada.
- **Roteador `FUN_180144d80` — RESOLVIDO:** 3º argumento = contexto
  opaco repassado ao vtable+0x10 do nó; presets em offsets fixos do
  grafo; Relighting com 2 roteações (máscara GreenScreen + próprio).
- **Carregadores do Core — RESOLVIDOS:** `FUN_18019f290`
  (`cuStreamSynchronize_ptsz`); loader do `NVCVImage.dll` (app →
  `NV_VIDEO_EFFECTS_PATH`/`USE_APP_PATH` → `%ProgramFiles%\NVIDIA
  Corporation\NVIDIA Video Effects\`); `FUN_180154f60`
  (`NvAR_CudaStreamDestroy`, -11 se ausente); `FUN_18011a650`
  (carregador seguro de DLL com verificação de assinatura).
- **Incidentes:** run 17 falhou por disco cheio (`/tmp` tmpfs 512 MB)
  e por caminho com `.` (`.cache`) recusado pelo Ghidra. **Lição
  registrada: projetos Ghidra em `~/workspace/ghidra_proj_r<N>/`**
  (nem `/tmp`, nem `.cache`). Correção de leitura: o alvo do
  carregador é `FUN_18011a650`, não `0x1801a650`.
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Novo item p/ v0.4:** validar antes de carregar + erro com o
  caminho; variável de ambiente → diretório padrão; contexto opaco
  repassado (MAPEAMENTO_COMPLETO.md item 21).
- **Faltam para a rodada 9:** vtable+0x10 de um nó concreto (o que
  faz com o 2º argumento); identidade da 3ª interface `{3D3F02A4-...}`;
  `FUN_100ce720`; verificação de assinatura (`FUN_18011a920`,
  `FUN_180118110`); `FUN_1801a1b40`/`FUN_1801b11a0`; OTA offline só
  com decisão do Tonny. **(Todos resolvidos na rodada 9 — ver §7.11;
  OTA offline continua pendente da decisão do Tonny.)**

### 7.11 Nona rodada (2026-12-04) — a vtable do `NvMaxineGazeWarp`, a fábrica do nó, a verificação de assinatura e a 3ª interface

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA9.md`,
`BROADCAST_ANALISE.md` §10.28, `MAPEAMENTO_COMPLETO.md` §4.11.

- **A vtable do `NvMaxineGazeWarp` inteira — RESOLVIDA (0x1802478c0,
  15 slots):** slot 0 destrutor; slot 1 criar efeito; **slot 2
  configurar** (`FUN_1801672a0`); slots 3/4 aplicar/ler configurações
  (clamp 2–6, padrão 3, no código); slot 5 liberar efeito; slot 6
  Run por quadro; slot 9 liberar a imagem do nó
  (`NvCVImage_Dealloc` em +0x70); slot 10 retorna 1; slot 14 grava
  um dword em +0x14; slots 7/8/11/12 e 13 stubs.
- **O 2º argumento do slot 2 (3º do roteador) — RESOLVIDO: é o CUDA
  stream (CUstream).** Guardado em nó+0x18 e passado como
  `NvAR_Parameter_Config_CUDAStream`. Correção do resumo da rodada 8:
  não é o ponteiro do grafo — é o stream no início do contexto de
  reconciliação; nas chamadas de 2 args fica 0 (stream padrão).
- **Ordem exata do configurar:** preset → criar efeito se nulo →
  ModelDir (só se o flag +0x140 != 0 — **o ModelDir É a string do
  preset**, correção da rodada 3) → CUDAStream → `UseCudaGraph`=0 →
  `Landmarks_Size`=68 → `EyeSizeSensitivity`=3 → `EnableLookAway` →
  `NvAR_Load` → saídas (`OutputGazeVector`, `OutputHeadTranslation`,
  `GazeDirection`). Cada falha tem sua mensagem própria.
- **A fábrica do nó — RESOLVIDA:** `FUN_180142050` (wrapper) →
  `FUN_180141e80` ("constrói tudo ou desfaz tudo": em erro destrói
  os nós já criados via destrutor com delete e loga via
  `FUN_18013c630`); `FUN_18013bbc0` despacha por `strcmp` — 12 tipos
  em ordem fixa; GazeRedirection = 0x1b0 bytes, padrões 68 e 3 no
  construtor.
- **Verificação de assinatura — RESOLVIDA:** `FUN_18011a920`
  (`crypt32.dll` preguiçoso, 9 funções, OIDs, tolerância +2 s,
  CryptSvc, `WinVerifyTrust` com `WINTRUST_ACTION_GENERIC_VERIFY_V2`,
  fallback em 0x800b010a); `FUN_180118110` — **override por registro**
  com o GUID `{41FCC608-4DEF-8496-9B7D-3EB4FFA675D6}` (valor DWORD != 0
  → carrega mesmo sem assinatura válida).
- **`FUN_100ce720` — RESOLVIDO linha por linha (run 22b, NVI2):**
  `DllManager::GetClassObject`; correção de atribuição (é do NVI2,
  não do Thin); `IID_IClassFactory` provado byte a byte.
- **3ª interface — papel RESOLVIDO, nome sem nome:** o motor pede
  por `QueryInterface` em `CNVCustomPhase::InvokePhase`
  (`FUN_1011ea80`); caminho de build registrado (Jenkins, VS2022,
  `installer_core_vs2017`).
- **`FUN_1801a1b40` / `FUN_1801b11a0` — RESOLVIDOS:** singleton do
  contexto CUDA; o slot vtable+0x10 é um padrão de interface
  repetido (configurar/obter).
- **Incidente:** a run 22 do Ghidra foi lançada por engano sobre o
  ThinClientExt (o alvo era do NVI2) — descartada e relançada como
  22b. Ghidra runs 21, 22b, CoreR9b (EXIT=0).
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Novo item p/ v0.4:** separar criar → configurar → rodar → liberar
  e guardar o contexto no nó; "constrói tudo ou desfaz tudo";
  clamp 2–6 com padrão 3 no setter (MAPEAMENTO_COMPLETO.md item 22).
- **Faltam para a rodada 10:** quem liga o flag nó+0x140 (candidato
  `FUN_180169400`); `FUN_180117dd0` + `FUN_180116900`/`FUN_1801169c0`;
  os outros 10 GUIDs da tabela do NVI2; quem lê o dword em +0x14 e
  o sentido do slot 10; OTA offline só com decisão do Tonny.

### 7.12 Décima rodada (2026-12-04) — preset é string, fps [registrado como aspect ratio — corrigido na rodada 12], slot 10, testador de build, pinning e os 10 GUIDs

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA10.md`,
`BROADCAST_ANALISE.md` §10.29, `MAPEAMENTO_COMPLETO.md` §4.12.

- **Os 4 ângulos da rodada 9 foram TODOS resolvidos.**
- **(1) +0x140 — RESOLVIDO, com correção: não é um flag, é o size
  da `std::string` do preset** (+0x130 buffer, +0x140 size, +0x148
  capacity). O teste do slot 2 lê o size: preset vazio pula o
  ModelDir. Correção da rodada 2: 0x180169400 é um trecho do Run
  (slot 6), não uma função de recarga — é onde o byte sujo +0x1ac
  dispara reaplicação de `EyeSizeSensitivity` + `NvAR_Load`.
- **(2) Testador de build, signingTime e pinning — RESOLVIDOS
  (Ghidra runs 24–25).** `FUN_180117dd0(build)`:
  `VerifyVersionInfoW` primeiro, `CurrentBuildNumber` do registro
  como fallback, com cache. Limiares e o que destravam: 6000 =
  caminho SetupAPI p/ localizar o driver; 9200 = sem checagem do
  CryptSvc e 6ª chave só abaixo; 14212 = carga verificada de DLLs
  `nv*`; 17130 = chave do override no driver, driver via
  `nvldumdx.dll`, caminho rápido. `FUN_180116900` = signingTime
  (OID 1.2.840.113549.1.9.5 + `CryptDecodeObjectEx`).
  `FUN_1801169c0` = pinning: 6 chaves públicas RSA 2048 bits em
  DER, comparadas por `memcmp`. `FUN_180118110` (override)
  COMPLETO: GUID `{41FCC608-...}` via `StringFromGUID2`, chave
  escolhida pelo build, `RegEnumValueW` comparando nomes de
  valores; achou valor com esse nome e dado != 0 → retorna 1.
- **(3) Os 10 GUIDs do NVI2 — RESOLVIDOS (papel + classe).** Um
  IID por classe de ação/fase (`CNVMsiPhase`,
  `CNVFirewallPhase`, `CNVAssemblyActionPair`,
  `CNVGlobalAssemblyCachePhase`, `CNVFileActionSizeInfo`,
  `CNVExtension` = `IID_INVExtensionSite`, `CNVServiceAction`,
  `CNVShortcutAction`, `CNVFileAction`, `CNVRegistryAction`,
  `CNVStandardPropertyAction`), todos com a mesma base
  `{5484B80A-...}`. Nomes das interfaces: sem prova (internet
  não conhece os GUIDs).
- **(4) +0x14 e slot 10 — RESOLVIDOS.** +0x14 é um float: a taxa
  de quadros (fps), aplicada SÓ aos nós FaceTrack **[correção da
  rodada 12: antes registrado como proporção largura/altura do
  quadro]**. Slot 10 é o predicado "nó sensível à resolução"
  (nome exato sem prova), chamado só nos reconciles incremental
  e retarget.
- **Ferramentas:** radare2 5.5.0 instalado (`/usr/bin/r2`, não
  usado nesta rodada); Ghidra runs 24–25, projeto
  `ghidra_proj_r10/ghidra_proj24` (lição: reutilizar com
  `-process NvBroadcastCore.dll`).
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Novos itens p/ v0.4:** fallback em camadas (DirectML → CPU);
  caminho do modelo como string com flag "sujo"; fps só
  no FaceTrack **[correção da rodada 12: antes registrado como
  aspect ratio]**; recalcular o recorte quando a resolução mudar
  (MAPEAMENTO_COMPLETO.md item 23).
- **Faltam para a rodada 11:** `FUN_1801164f0` /
  `FUN_18011a540` / `FUN_1801161a0` / `FUN_180118800`; resto do
  verificador `FUN_18011a920`; quem preenche ctx+0x18/ctx+0x20;
  nomes das 10 interfaces do NVI2; OTA offline só com decisão do
  Tonny.

### 7.13 Décima primeira rodada (2026-12-04) — verificador fechado, localizadores, escritor do fps [registrado como aspect ratio — corrigido na rodada 12], nomes das interfaces

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Verificador `FUN_18011a920` agora 100% interpretado:**
  `FUN_180117ab0` (Win7+/diretórios de sistema — CryptSvc só no
  pré-Win8 e só p/ DLL em diretório de sistema) e `FUN_1801185b0`
  (parser DER do OID Microsoft 1.3.6.1.4.1.311.3.3.1, UTCTime
  `yyyymmddhhmmss`).
- **Localizadores:** `FUN_1801164f0` (diretório do driver via D3DKMT,
  vendor 0x10de; campo +0x21c com condição == 0, papel exato aberto)
  e `FUN_18011a540` (GetSystemDirectoryW); `FUN_1801161a0` (SetupAPI,
  hardware IDs `PCI\VEN_10DE&CC_0300/0302`) e `FUN_180118800`
  (wrapper RegQueryValueExW, `CurrentBuildNumber`).
- **Escritor de grafo+0x1a0/+0x1a8 achado:** `FUN_180122460`
  (retarget de resolução) — par guardado em 32 e 64 bits; a versão
  64 bits vai para o ctx e vira o fps do FaceTrack **[correção da
  rodada 12: antes registrado como aspect ratio — os uints do pedido
  (grafo+0x114/+0x118) são fps num/den, resolvido na rodada 12]**.
- **Nomes das interfaces:** 8 confirmados por offset exato no
  `.tlb`, 3 parciais (diferença sistemática 0x64, base vs. numerada
  em aberto); GUID base comum
  `{5484B80A-784B-47E8-B6E8-F0A013C8EFC8}` ainda sem nome. Scanner
  RTTI corrigido (atributos do ClassHierarchyDescriptor não têm
  que ser 0).
- **Novo item p/ v0.4 (item 24):** no retarget de resolução,
  fotografar a resolução nova antes de usar (MAPEAMENTO_COMPLETO.md
  item 24).
- **Faltam para a rodada 12:** significado dos uints do pedido de
  retarget (o que `FUN_180076bc0` devolve); nome do GUID base comum
  e base vs. numerada nos 3 parciais; campo +0x21c do D3DKMT;
  `FUN_180121d30` e `FUN_180122200` (cópia do pedido e o double em
  grafo+0x230). OTA offline só com decisão do Tonny.
  **[Fechado na rodada 12 — ver §7.14: uints do pedido = fps num/den;
  GUID base = `LIBID_NVI2Lib`; +0x21c continua sem papel confirmado,
  mas os tipos D3DKMT foram corrigidos (31=`PHYSICALADAPTERDEVICEIDS`,
  48=`QUERYREGISTRY`).]**

### 7.14 Décima segunda rodada (2026-12-04) — pedido de retarget fechado (fps), GUID base = LIBID_NVI2Lib, D3DKMT corrigido

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA12.md`,
`BROADCAST_ANALISE.md` §10.31, `MAPEAMENTO_COMPLETO.md` §4.14.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Pedido de retarget — RESOLVIDO (Ghidra run 27, projeto
  `CoreR10`, EXIT=0, 1.250 linhas, 6 funções).** `FUN_180076bc0` =
  construtor de cópia do struct de 0x80 bytes (aloca a lista
  interna, devolve o destino); `FUN_180121d30` = cópia-atribuição
  (reusa a lista; +0x24 não é copiado por nenhuma das duas);
  `FUN_180122200` = fps como double em grafo+0x230 (0.0 se zero).
  **Correção da rodada 11: pedido+0x0c/+0x10 = fps num/den, não
  largura/altura; slot 14 do FaceTrack = fps, não aspect ratio.**
  3 call sites por função: `FUN_18012b5b0` (BackgroundSourceSwap —
  copia o pedido guardado, sobrescreve largura/altura/fps; o 2º
  argumento em `0x18012bb23` confirmado no desassembly:
  `rdx = rsp+0xf0`), `FUN_18012cd70` (entrada do retarget — 4
  mutexes, log com `elapsedMs`), `FUN_18012ec50` (rebind da troca
  de fundo — replay da imagem parada em cache). Erro de retarget:
  `0xffffe2b1` (-7503).
- **GUIDs — base RESOLVIDA como `LIBID_NVI2Lib`** (GUID da própria
  biblioteca de tipos — 3 provas convergentes); `IID_INVExtension`,
  `IID_INVExtensionSite`, `IID_INVMsiPhase` e
  `IID_INVStandardPropertyAction` **RESOLVIDOS**; GUIDs da tabela
  `{6E9CBF32}` (provável `IID_INVMsiPhase2`, não provado) e
  `{CFDE84A5}` (**NÃO é o StdProp**) continuam parciais; enigma
  `0x64` **RESOLVIDO** (interfaces adjacentes, não erro do
  scanner). Bônus: `IID_INVExtension2`, `IID_INVActionPhase`,
  `IID_INVStandardAction`.
- **D3DKMT — tipos CORRIGIDOS** (31=`PHYSICALADAPTERDEVICEIDS`,
  buffer 28 bytes = `sizeof(D3DKMT_QUERY_DEVICE_IDS)` exato;
  48=`QUERYREGISTRY`; "índice != 0" era hAdapter != 0). Campo
  +0x21c e seletor = 2 continuam sem papel confirmado (layout de
  `D3DKMT_ADAPTERREGISTRYINFO` sem fonte pública).
- **Novo item p/ v0.4:** o FaceTrack recebe o fps (não a proporção)
  — e o pedido de retarget (resolução + fps juntos) é o modelo a
  copiar: guardar a última resolução válida e só sobrescrever
  largura/altura/fps a cada retarget.
- **Faltam para a rodada 13:** GUIDs restantes da DLL (DLL[0,1,2],
  DLL[40..63]); campos desconhecidos do pedido; layout de
  `D3DKMT_ADAPTERREGISTRYINFO` (+0x21c e seletor = 2); quem lê
  grafo+0x230 e o que o slot 14 do FaceTrack faz com o fps. OTA
  offline só com decisão do Tonny.

### 7.15 Décima terceira rodada (2026-12-04) — .tlb re-parseado, executor de quadros, reconcile com 3 modos, slot 14, D3DKMT empírico

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA13.md`,
`BROADCAST_ANALISE.md` §10.32, `MAPEAMENTO_COMPLETO.md` §4.15.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **CORREÇÃO DE BASE — parse do `.tlb` refeito do zero (Ghidra não;
  scripts `parse_tlb.py`/`analyze2.py`/`analyze3.py`).** O parse da
  rodada 12 estava desalinhado +8 bytes (só 150 GUIDs lidos). Correto:
  300 typeinfos, 275 GUIDs, 1186 nomes. **7 tis sem nome resolvidas;
  {6E9CBF32}=INVMsiPhase2 confirmado; ti 0x3fac=
  INVStandardPropertyAction; correção: INVExtension3 NÃO é DLL[11]
  (DLL[11]=INVPropertyValue); DLL[0..63] mapeado (só DLL[0,1,2] sem
  nome no `.tlb`); mapa `.data` com 64 slots (não 63); 59 coclasses →
  interfaces (toda fase implementa os 4 ajudantes + a sua).**
- **Executor de quadros — RESOLVIDO (Ghidra run CoreR13, projeto
  `ghidra_proj28`, EXIT=0, 7 funções).** `FUN_1801286a0` = "Process Next
  frame": fila (timeout 300) → roda o grafo → média móvel (ring +0x218,
  contagem +0x230, soma +0x238) → evento 25 se média > 110% do orçamento.
  **CORREÇÃO: cooldown do evento 25 é 60 s, não ">120 s" (rodada 3).** **C94 (40): esta correcção estava ERRADA — o cooldown é 120 s, não 60 s (comparador `>= 2`, não `> 1`; a R3 estava certa).**
  `FUN_180122200` tem exatamente 2 callers e **retorna** o fps double
  (não escreve grafo+0x230 — correção da rodada 12). `FUN_180122370` =
  portão de enfileirar o primeiro quadro (4 call sites).
  `FUN_1801286a0` tem 7 call sites (6× grafo+0x618, 1× grafo+0x3b8).
- **Reconcile com 3 modos — RESOLVIDO.** `FUN_18014c1b0` = reconcile por
  hash FNV-1a, 4 call sites (atualizar parâmetros, init total,
  reconfigurar, retarget), sempre (node_manager, &bloco48, grafo+0x60).
  **Slot 14 do FaceTrack recebe o fps float e o guarda em +0x14.**
  Orquestrador `FUN_180126460`: flag → retarget (`FUN_18014b770`);
  lista nova → reconfigurar (`FUN_180149230`); senão init total
  (`FUN_180146450`). Todo reconcile começa reaplicando os parâmetros.
- **D3DKMT — layout empírico (parcial).** Imports confirmados por strings
  em VA (`gdi32.dll`, `D3DKMTEnumAdapters2`, `D3DKMTQueryAdapterInfo`,
  L"\SystemRoot\system32\"). Type 31 = PHYSICALADAPTERDEVICEIDS (28
  bytes), Type 48 = QUERYREGISTRY (0x432 bytes; [0]=2, **+0x21c tem que
  ser 0 — provado**, +0x220 caminho do driver com prefixo trocado pelo
  System32 real). **Divergência +1 vs a ordem atual do Learn** (30/47)
  — identidades provadas pela forma dos buffers; struct de 4 strings
  (0x820) não bate com o layout (0x432); nomes dos campos no
  `d3dkmthk.h` real continuam sem confirmação.
- **Campos do pedido:** bloco ativo (grafo+0x188) mapeado; pedido guardado
  (grafo+0x108): +0x14/+0x18 comparados (hipótese: segundo par
  largura/altura, não confirmado), +0x24 não copiado, demais sem nome.
  **Quem lê grafo+0x230 continua sem resposta** (o retarget escreve; os
  7 call sites passam sub-objetos).
- **Novo item p/ v0.4 (correção):** o aviso de latência alta usa cooldown
  de **60 s** entre avisos (não 120 s) — o item 5 de §7.3 já foi corrigido **(C94 (40): ERRADO — o cooldown é 120 s, não 60 s)**
  nesta rodada. E o
  padrão "reconcile sempre reaplica os parâmetros antes de decidir o
  modo" é o modelo a copiar para recarregar o nosso grafo.
- **Faltam para a rodada 14:** descompilar `FUN_180132ec0`,
  `FUN_180126460` inteiro, `FUN_18012d180`, `FUN_18012d360`,
  `FUN_18012df60`, `FUN_18012e750`, `FUN_1801453e0`, `FUN_180149c80`,
  `FUN_18014d110`; quem lê grafo+0x230 e quem escreve grafo+0x848;
  fechar o ângulo 3 com o `d3dkmthk.h` real (UAPI do Linux ou crate
  `winapi`); DLL[0,1,2] em outros binários/RTTI; de onde vêm +0x14/+0x18
  do pedido. OTA offline só com decisão do Tonny.

### 7.16 Décima quarta rodada (2026-12-04) — fila, orquestrador, loops FG/BG, D3DKMT fechado, parciais 2/3/4 na ordem do Tonny

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA14.md`,
`BROADCAST_ANALISE.md` §10.33, `MAPEAMENTO_COMPLETO.md` §4.16.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).**
- **Ghidra run CoreR14 (EXIT=0, 2.146 linhas, projeto `ghidra_proj29`):
  `FUN_180132ec0` = `QueueManager::Push`** (ring buffer; cheia +
  esperar=0 descarta o mais antigo e loga `"Dropping frame: "`; cheia
  + esperar=1 espera até 300 ms e retorna 5; cada push faz BGRA→BGR,
  falha → 0x14; o primeiro quadro espera, não descarta);
  **`FUN_180126460` = orquestrador `NodeGraphRetention` inteiro**
  (portão: manager nulo → fresh `FUN_180146450`; manager existe →
  incremental `FUN_180149230`; retarget → `FUN_18014b770`; log com
  `mode=… requestedPresets=… missingPresets=… elapsedMs=…`);
  **4 funções do meio resolvidas** (`FUN_18012d180` BG Start
  Streaming, `FUN_18012d360` FG Start Streaming com **catch-up do
  BG**, `FUN_18012df60` BG Stop Streaming com código −7505,
  `FUN_18012e750` BackgroundSourceSwap prepare com erros −41/−40/
  −7509/−7510); executor `FUN_18014d110` (7 estágios por hash FNV-1a,
  máscara AIGS), init `FUN_1801453e0` e retarget `FUN_180149c80` de
  um grafo. **O grafo tem DOIS processadores:** FG em +0x3b8 e BG em
  +0x618.
- **Ângulo 2 parcial, com correção de método:** varredura por offset
  sozinho mistura objetos (+0x848 é nível 0–3 em `FUN_180161990` e
  índice de ring em `FUN_1800cc710`). Provado: +0x848 do grafo = janela
  da média móvel do BG (escritores: retarget fps×5, construtores 15/0,
  cópia de 16 bytes); leitor com base provada: `FUN_180160ed0`. Sem
  prova de base: funções de thread `FUN_1800cc710`/`FUN_1800cac10`,
  `FUN_180139a30`/`FUN_18013d790`, `FUN_1800774e0`.
- **Ângulo 3 FECHADO no essencial — CORREÇÃO da rodada 13: NÃO há
  divergência "+1".** Enum confirmado por 2 headers reais (UAPI Linux
  + winapi-rs 0.3.7): 30=`PHYSICALADAPTERCOUNT`,
  31=`PHYSICALADAPTERDEVICEIDS`, 32=`DRIVERCAPS_EXT`,
  47=`GET_DEVICE_VIDPN_OWNERSHIP_INFO`, 48=`QUERYREGISTRY`,
  49=`KMD_DRIVER_VERSION`. A leitura do Learn na rodada 12 omitia
  `PHYSICALADAPTERCOUNT`=30. Struct `D3DKMT_QUERYREGISTRY` não existe
  em header público alcançável; layout empírico (+0x00=2, +0x21c=0,
  +0x220 caminho WCHAR) continua valendo, com os nomes dos campos do
  meio como inferência.
- **Parciais 2, 3 e 4 — ordem de prioridade do Tonny (2026-12-04
  11:04 -03): PRIMEIRO 2, 3 e 4; o 1 só depois da estrutura completa,
  com o tempo; o 5 só testando, com toda a informação primeiro.**
  Inventário NvAR completo (15 strings); **`Temporal`=1 é da detecção
  de rosto** (`FUN_18015f260`, FaceBoxDetection), NÃO do olhar;
  **formato do modelo `.trtpkg` confirmado** (pacote OTA
  `nvbcast_ar_gw_v0_8`); `NvMaxineModels.nvi` lido por completo (197
  linhas); prova negativa reforçada (0 `closure`/`occlu`/`blink`/
  `confiden` e 0 `normali`/`frontal`/`quaternion` no Core — o cliente
  não tem limiar de oclusão nem normalização pela pose). Tabela
  completa AR SDK 1.1.0 (Tabela 3-7) + NIM 1.1.0 lida:
  `DetectClosure` padrão On (AR SDK) vs 0 (NIM);
  `EyeSizeSensitivity` faixa **2–5 (AR SDK) vs 2–6 (NIM)**; limiares
  Low/High com semântica exata (olhar 20/30, cabeça pitch 15/25, yaw
  25/30; Low = começa a transição, High = redireção desligada);
  `detect_closure` desligado = estimativa continua durante a oclusão
  (modo só-estimativa); arquitetura conceitual completa
  (encoder-decoder desembaraçado, fatores latentes + estados Ri, ~4M
  imagens, 25% sintéticas, Key68/Key126); pose usada DUAS vezes
  (normaliza o recorte 256×64 E alimenta a rede). O cliente do
  Broadcast põe só ModelDir, CUDAStream, `UseCudaGraph`=0,
  `Landmarks_Size`=68, `EyeSizeSensitivity`=3, `EnableLookAway` —
  todo o resto vale o padrão do AR SDK.
- **Novos itens p/ v0.4 (MAPEAMENTO_COMPLETO.md itens 25, 26, 27):**
  fila com descartar-ou-esperar-300-ms (o primeiro quadro espera);
  dois processadores com catch-up e log de reconcile com modo e
  contadores; tabela completa de parâmetros como referência do perfil
  "nvidia-20-30" e do guarda de oclusão. Detalhe em §7.3 (itens 8–10).
- **Faltam para a rodada 15 (na ordem do Tonny, 2/3/4 primeiro):**
  descompilar o Run do GazeWarp (`FUN_180168a60`, slot 6) e checar o
  sample público `GazeRedirect` do AR SDK (parcial 2); buscar limiar
  de fechamento no `nvARPose.dll` por strings/xrefs (parcial 3);
  registrar o gap exato da pose vs o público (parcial 4);
  descompilar `FUN_180160ed0` por inteiro + provar o argumento da
  thread em `FUN_1800d5120`; descompilar `FUN_18012b5b0` e
  `FUN_18012ec50`; quem lê o +0x230 do grafo em si; nomes dos campos
  do meio do QUERYREGISTRY; DLL[0,1,2]; mapa[33] d0=3, d1=15; campos
  do pedido. OTA offline só com decisão do Tonny.

### 7.17 Décima quinta rodada (2026-12-04) — Run do GazeWarp, sample público, loader do `nvARPose.dll`, FaceTrack, threads e troca de fundo

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA15.md`,
`BROADCAST_ANALISE.md` §10.34, `MAPEAMENTO_COMPLETO.md` §4.17.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** Parciais 2 e 4 no teto do executável
  (parcial-final); o 3 esgotou o instalador.
- **Ghidra run CoreR15 (EXIT=0, 2.162 linhas, projeto `ghidra_proj30`):
  `FUN_180160ed0`, `FUN_1800d5120`, `FUN_18012b5b0`,
  `FUN_18012ec50`.** Run do GazeWarp `FUN_180168a60` lido por inteiro
  da descompilação da rodada 4.
- **Run do GazeWarp — o cliente é um invólucro fino:** por quadro só
  imagem inteira + largura + altura; nenhum landmark, nenhuma pose,
  nenhum vetor de olhar; nenhuma suavização temporal no cliente;
  flag suja +0x1ac reaplica SÓ a `EyeSizeSensitivity` e zera. Tudo o
  mais vive dentro de `nvARPose.dll`/`.trtpkg`.
- **Sample público `GazeRedirectionApp` (MIT, clonado):** interface
  completa (19 parâmetros, 10 saídas); limiar de confiança média dos
  landmarks **0,15**; fórmulas públicas quaternion→matriz e média de
  quaternions (reutilizáveis com atribuição); 0 `DetectClosure`;
  `bUseCudaGraph=true` no sample (o Broadcast põe 0). Modelos e
  header `nvARGazeRedirection.h` NÃO estão no repositório.
- **Loader `FUN_180154740`:** ModelDir → `NV_AR_SDK_PATH` →
  `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`. 3ª prova
  negativa do limiar de fechamento (0 ocorrências nos 9 binários).
- **Gap exato da pose em 5 itens** (ponto de referência, escala,
  matriz, ordem, índices de landmark). Cliente só lê
  `HeadPose`/`OutputHeadTranslation`.
- **`FUN_180160ed0` (FaceTrack):** recorte +0x838..+0x850 (0,5,
  contador +0x828++); escala +0x848 (3/4, 2/3, 1/2, 1/3, 1/1) com
  cache FNV-1a; redimensiona → processa → copia de volta.
  **Correção da rodada 14:** +0x848 aqui é enum de escala, não a
  janela de 15 quadros.
- **Argumento da thread PROVADO** em `FUN_1800d5120` (pipeline
  offline `[MDFLIO]`, arquivo → arquivo, guarda −3): struct
  `{grafo, função}` + `_beginthreadex` via trampolim
  `FUN_1800bdd20`; primeiro erro vence em `grafo+0xb1c` (CAS
  atômico). 9 workers por flags +0x148/+0x14c/+0x154.
- **`FUN_18012b5b0` (BackgroundSourceSwap):** init Basic/Full, bloco
  de ~600 bytes, thread produtora via `FUN_180016610` com
  `&LAB_18012b050`, validação do primeiro quadro (erro −40), commit
  com +0x3b0/+0x900/+0x8fc/+0x8f8. **`FUN_18012ec50` (rebind):**
  replay da imagem parada após retarget — sem ela o fundo fica
  preto. Códigos: −3, −15, −40, −7503, −7505.
- **Novos itens p/ v0.4 (§7.3 itens 11–16):** flag suja no Run;
  guarda de confiança 0,15; experimento de normalização pela pose
  com a matriz 4×4 do MediaPipe; fórmula quaternion→matriz e média
  de quaternions (MIT); re-enfileirar o último quadro após remontar
  o grafo; códigos de erro distintos com log `"... | status="`.
- **Faltam para a rodada 16:** identidade dos 9 workers do pipeline
  offline; produtora de fundo `0x18012b050` + trampolim
  `FUN_180016610` + `FUN_18012ade0`; divisor +0x850; `FUN_1800d6080`
  (destino do primeiro erro em +0xb1c); quem escreve as flags de
  modo +0x148/+0x14c/+0x154. OTA offline só com decisão do Tonny.

### 7.3 Prioridades para a v0.4 (em ordem)

1. Deixar o warp mais rápido — gargalo: correção warp p90 72–76 ms vs Geometric
   3–10 ms nos testes com vídeos; sem isso não chega a 30 fps no Xeon.
   Como: recorte menor quando o olho é pequeno, `threads=4` no ONNX Runtime,
   reutilizar o mapa de fluxo em quadros alternados.
2. Perfil "nvidia-20-30" — olhar 20°/30° e cabeça pitch 15°/25°, yaw 25°/30°,
   iguais aos padrões do NIM, testado em vídeo antes de adotar.
3. Normalizar o recorte pela pose (experimento) — compensar parte do yaw/pitch
   da cabeça em `recortar()`, com botão de voltar, porque o `warp.onnx` não
   foi treinado com essa normalização.
4. Oclusão com dois sinais; parâmetro `olho_min_px`.
5. **Novo (3ª rodada, corrigido na 13ª):** aviso de latência alta no
   limiar do Broadcast (110% do orçamento de quadro — 36,67 ms a 30 fps,
   evento 25, cooldown **60 s — corrigido na rodada 13; antes constava
   "> 120 s" por erro de leitura**) na tela/log, em vez de só trocar para Geometric em silêncio; **(C94 (40): a correcção da R13 estava errada — o cooldown é 120 s)**
   expor/logar a translação da cabeça (3 floats, como o
   `OutputHeadTranslation` do Broadcast) para debug, junto com o vetor de
   olhar.
6. **Novo (5ª rodada — ATALHO, testar primeiro no PC do Tonny):**
   rodar o `warp.onnx` pelo **DirectML** (`DmlExecutionProvider`, com
   fallback para CPU) — a RX 580 (Polaris, DirectX 12) se qualifica
   segundo os docs do ONNX Runtime, o modelo é opset 17 e não usa as
   ops que o DirectML não suporta; medir ms/quadro no PC dele contra os
   72–76 ms (p90) da CPU neste computador. Se o DirectML rodar o warp
   na RX 580, o gargalo da v0.3.1 some sem trocar hardware.
7. **Novo (6ª rodada):** logs por falha no estilo do reconcile do
   Broadcast ("Failed to initialize / reconfigure / retarget Node
   Manager...", "Could not initialize newly created node graphs",
   "Could not retarget node graph buffers", "Post-process parameter
   preset count mismatch") no nosso log em arquivo — hoje o nosso log
   não distingue esses casos; e documentar o desenho "destruir o
   obsoleto + adicionar só o que falta" (já existe no nosso projeto:
   só recarregar quando a sensibilidade muda) como equivalente ao da
   NVIDIA.
8. **Novo (14ª rodada):** fila com duas regras — cheia + sem espera =
   descartar o quadro mais antigo e logar "dropping frame"; cheia +
   com espera = esperar até 300 ms e só então desistir; o primeiro
   quadro da sessão sempre espera (não descarta).
9. **Novo (14ª rodada):** log de recarregamento com modo e contadores
   no estilo do `NodeGraphRetention` (`mode=fresh|incremental|
   resolution-retarget requestedPresets=… missingPresets=…
   elapsedMs=…`), não só "ok"; e, quando houver fundo virtual no
   nosso projeto, manter correção dos olhos e fundo em ritmos
   separados com catch-up do mais lento (sem travar o mais rápido).
10. **Novo (14ª rodada):** o perfil "nvidia-20-30" (item 2) usa os
    números com a semântica oficial confirmada (Low = começa a
    transição, High = redireção desligada, transição linear;
    olhar 20/30, cabeça pitch 15/25, yaw 25/30); o guarda de oclusão
    (tecla O) segue a semântica do `detect_closure` (ligado =
    piscada/oclusão travam a correção e o quadro original é mantido).
    Não confundir o `temporal` do NIM (padrão `0xffffffff`) com o
    `Temporal=1` da detecção de rosto do cliente.
11. **Novo (15ª rodada):** no Run por quadro, reaplicar um parâmetro
    só quando a flag suja estiver ligada e zerar a flag depois —
    nunca reaplicar tudo a cada quadro (como o Broadcast faz com a
    `EyeSizeSensitivity`).
12. **Novo (15ª rodada):** usar **0,15** como referência do guarda
    de confiança média dos landmarks (sample público do AR SDK:
    abaixo de 0,15 de confiança média → sem rosto); medir o nosso
    guarda de oclusão contra os vídeos com esse número como ponto
    de partida.
13. **Novo (15ª rodada, extensão do item 3):** experimento de
    normalização pela pose usando a matriz 4×4 do MediaPipe Face
    Landmarker (que já entrega a transformação facial) —
    frontalizar o rosto, recortar os dois olhos num patch só e
    comparar com os dois recortes 96×64 atuais; com chave de
    desligar, medido nos vídeos antes de adotar. O gap exato do
    Broadcast (ponto de referência, escala, matriz, ordem, índices
    de landmark) está em `BROADCAST_ANALISE.md` §10.34.
14. **Novo (15ª rodada):** usar a fórmula pública quaternion→matriz
    e a média de quaternions do sample do AR SDK (MIT, com
    atribuição) para suavizar a pose no nosso projeto — o Broadcast
    NÃO suaviza no cliente, então é melhoria nossa, não cópia.
15. **Novo (15ª rodada):** se o nosso grafo for remontado (troca de
    resolução/modo), re-enfileirar o último quadro processado antes
    de continuar — o quadro não pode ficar preto (como o Broadcast
    faz com o replay da imagem parada).
16. **Novo (15ª rodada):** códigos de erro distintos por falha, com
    log no estilo `"... | status="` — nunca um código genérico só
    (o Broadcast usa −3, −15, −40, −7503, −7505, cada um com seu
    significado).
17. **Novo (16ª rodada):** um só sinal de parada global — flag
    atômica + broadcast em todas as filas — em vez de cada thread
    verificar o seu próprio erro: quando um estágio falha, todos
    os outros acordam e saem juntos (como o `FUN_1800d6080` do
    Broadcast: `+0xb18 = 1` + broadcast em 14 condvars).
18. **Novo (16ª rodada):** divisor do recorte como fator 1.0–2.0
    com limiares 1.42/1.76 para trocar a escala de processamento
    (3/4 → 2/3 → 1/2) em vez de processar sempre em tamanho cheio
    — e a força com padrão 0.5 quando não informada (−1).
19. **Novo (16ª rodada):** decidir passthrough vs re-encode pelo
    codec da fonte vs do container — se são iguais, copiar sem
    decodificar (mais rápido, sem perda); só decodificar quando
    precisa processar ou o codec muda (como o `Initialize` do
    File Processor: `+0x148 = 1` passthrough, `= 2` decode).
20. **Novo (17ª rodada):** preset de encode "médio/equilibrado" como
    padrão + contra-rotação antes de codificar — o Broadcast usa o
    preset NVENC P4 (Medium/Balanced) e, quando o vídeo de origem
    está girado, contra-roda (360° − ângulo) para deixar em pé antes
    de codificar, com o quadro em BGRA (4 bytes por pixel).
21. **Novo (17ª rodada):** validar a fonte com portões em ordem e
    contar todos os motivos de rejeição — extensão → streams →
    codec → bit depth → resolução (360p–4096, par) — e dizer ao
    usuário tudo o que está errado de uma vez, em vez de parar no
    primeiro erro (como a sonda do File Processor: motivos contados,
    lista sem duplicar, máx. 6).
22. **Novo (17ª rodada):** probe da fonte antes de qualquer
    processamento — existir, ser arquivo, não estar vazio, abrir
    no leitor, extrair metadados (largura/altura, fps, bitrate, bit
    depth, rotação, codec) — com a distinção MP4 fragmentado vs
    normal (o fragmentado vem de gravação/captura progressiva).
23. **Novo (18ª rodada):** demux guarda clones dos tipos nativos
    e reusa no `mux`; força PCM16 quando o áudio vai ser
    re-encodado (o demux clona o tipo de áudio e o de vídeo e o
    `mux` reusa esses clones).
24. **Novo (18ª rodada):** bitrate alvo = bitrate da fonte
    escalado pela razão de áreas no upscale, senão 0,1 bit por
    pixel por quadro, com piso 1 Mbps e teto 60 Mbps; fps de saída
    = fps da fonte × multiplicador (1–4, padrão 1).
25. **Novo (18ª rodada):** distinguir MP4 fragmentado andando as
    boxes (máx. 1024); ler `MF_MT_MINIMUM_DISPLAY_APERTURE`
    (`MFVideoArea`) antes de `MF_MT_FRAME_SIZE` — a área exibida
    pode ser menor que o quadro codificado.
26. **Novo (18ª rodada):** guardar os parâmetros dos nós do grafo
    num vetor retido e só reconstruir o grafo (reconciliação
    completa) quando o processador está parado ou a atualização
    incremental falha; backpressure de 16 pacotes na fila de vídeo
    entre demux/processamento e encode; erro próprio (−9112) para
    pacote nulo/vazio.
27. **Novo (19ª rodada):** o encoder do File Processor sempre recebe
    ARGB 8 bits, com delay 3 — o formato de entrada do encode deve
    ser um só e fixo, sem variar por quadro.
28. **Novo (19ª rodada):** o push de quadros tem duas camadas de
    entrada (0 = vídeo principal, 1 = fundo) e, se o grafo ainda
    não existe, o primeiro push reconstrói o grafo a partir dos
    parâmetros retidos e reempurra o fundo guardado; quadros
    descartados por falta de fila são logados no máximo 1 vez a
    cada 1000.
29. **Novo (19ª rodada):** a reconciliação incremental é o caminho
    normal (aplica só os parâmetros mudados no nó, com hash FNV-1a
    para achar os slots); a completa só roda quando o grafo está
    parado ou a incremental falha (retorno 2); o vetor de
    parâmetros é sempre consumido — quem chama não pode
    reutilizá-lo.
30. **Novo (19ª rodada):** o decoder do File Processor é o
    `NvDecoder` do SDK com duas mudanças que valem copiar — o
    display imediato após decodificar (sem esperar o callback do
    parser) e a espera de reconfiguração com teto de 1000 ms antes
    de descartar o quadro; e os 5 helpers de plano do encoder
    (offsets, alturas e larguras de croma por formato) são tabelas
    prontas para o nosso `CopyToDeviceFrame`.
31. **Novo (19ª rodada):** o reset do processador de arquivo deve
    seguir o padrão do cleanup do Broadcast — soltar filas,
    contadores e tipos clonados e repor os padrões (fps 30/1),
    mas preservar configuração, metadados e duração; e devolver o
    total estimado de quadros como valor de retorno do reset.
32. **Novo (20ª rodada):** o push de quadro não copia o buffer —
    o descritor só aponta para ele e carrega um contador
    sequencial global e um timestamp de alta precisão (QPC em ns)
    junto; e a reconciliação completa reconstrói a tabela de
    parâmetros do zero (a incremental atualiza no lugar), com
    carregamento antecipado opcional que só pula quando falha.
33. **Novo (20ª rodada):** quando não há efeitos, desviar o fluxo
    (não processar); quando o processamento de vídeo falha, parar
    com erro — quando o de áudio falha, só deixar o áudio passar
    sem processar e seguir; e medir o tempo de cada fase de
    inicialização separadamente com o relógio de alta precisão
    (telemetria no estilo `"Offline mode init time: Xms
    (videoInit=Ams audioInit=Bms startPipeline=Cms"`).

34. **Novo (21ª rodada):** a fila de quadros é um ring buffer com
    duas regras — cheia + sem espera = descartar o quadro mais
    antigo e logar; cheia + com espera = esperar até 300 ms e só
    então desistir; e o push converte o quadro de BGRA para BGR
    na entrada da fila — como o `QueueManager::Push` do
    Broadcast (flag 0 = descarta-mais-antigo, flag 1 = espera
    bloqueante com timeout de 300 ms, `BGRA to BGR transfer`
    com fator 1.0).
35. **Novo (21ª rodada):** cada quadro de vídeo reinicia o
    temporizador de ociosidade (30 s); e desligar os efeitos por
    ociosidade não é desligar direto — é reconciliar o grafo com
    a lista vazia de efeitos em modo override — como o Broadcast
    (`FUN_180114280` a cada quadro, `FUN_18012e600` com
    `FUN_18012f220(grafo, &vetorVazio, 1)`).
36. **Novo (21ª rodada):** carregamento preguiçoso (lazy) do
    frame-gen — se a superfície de entrada ainda não existe, o
    primeiro quadro carrega (não é erro); efeito desconhecido é
    erro fatal (código 2), sem fallback; e log de "fila não
    criada" no máximo 1 vez a cada 1000 tentativas, não a cada
    quadro — como o Broadcast (`"first frame will load"`,
    `"Effect not yet implemented"` + retorno 2, contador de log
    que volta a 1 a cada 1000).
37. **Novo (22ª rodada):** o temporizador de ociosidade (30 s)
    é reiniciado por cada quadro de vídeo, cada quadro de áudio
    e cada reconciliação — no nosso projeto, reiniciar o timer
    também a cada quadro processado (não só a cada quadro de
    vídeo), como o Broadcast (4 call sites do `114280`).
38. **Novo (22ª rodada):** medidor de latência com o código
    exato — média móvel sobre uma janela, limiar = 110% do
    orçamento do quadro (36,67 ms a 30 fps), aviso no máximo 1
    vez por minuto, e log detalhado (latência média, limiar,
    orçamento, fps, janela, nº do quadro) — como o Broadcast
    (`FUN_1801286a0`, evento 25, cooldown de 60 s **— C94 (40): ERRADO, é 120 s**).
39. **Novo (22ª rodada):** no pop da fila, esperar até 95% do
    intervalo do quadro antes de desistir (pacing), com o tempo
    de espera limitado a 50 ms; e detectar quadros fora de ordem
    pelo nº de sequência, logando quando aparecer — como o
    Broadcast (`FUN_1801322e0`, constante 0.05, clamp de 50 ms).
40. **Novo (23ª rodada):** processador de nó com cópia do vetor
    de sub-nós antes de iterar (o grafo pode mudar durante o
    processamento), validação das contagens (bindings vs
    sub-nós) antes de rodar, e chamada do efeito pela vtable
    (slot 6) — como o Broadcast (`FUN_1801478c0`).
41. **Novo (23ª rodada):** cadeia de pós-processo com superfície
    encadeada — a saída de um nó alimenta a entrada do próximo
    (`+0x58` → `+0x50`); quando o formato difere, converter com
    escala 1.0f em vez de realocar — como o Broadcast
    (`FUN_180147700`, `FUN_18011d9d0`).
42. **Novo (23ª rodada):** ring buffer circular com CÓPIA do
    pacote no push (não guardar por referência), grow dobrando
    a capacidade (mínimo 8) com rotação preservando a ordem
    lógica, e pop que libera o buffer — como o Broadcast
    (`FUN_1800bdec0`, `c62f0`/`c6110`, `d2a40`, `c4f60`).
43. **Novo (23ª rodada):** dois caminhos de atualização de
    efeitos — o rápido (reter o grafo e atualizar os parâmetros
    no lugar, sem reconstruir) e o lento (reconcile completo,
    reconstruindo a tabela do zero); o rápido desiste com o
    motivo no log ("requires full reconcile: basic-not-initialized
    / null-node-manager / missing-preset / parameter-update-failed")
    — como o Broadcast (`FUN_180129510` vs `FUN_180128fb0`,
    despachante `FUN_180130100`).
44. **Novo (23ª rodada):** retarget de resolução com portão —
    só re-dispatchar o grafo se a resolução de entrada/saída
    mudou ou o VSR ainda não confere; senão, só atualizar os
    metadados e logar; e no retarget, destruir e reconstruir o
    pipeline de frame-gen do zero — como o Broadcast
    (`FUN_180122460`, `FUN_180121fd0`).
45. **Novo (23ª rodada):** commit do pós-processo com portão
    (flag no handle + superfícies com buffer próprio) e
    ramificação por vetor de bindings vazio vs não-vazio —
    como o Broadcast (`FUN_180134830`, `FUN_180144a90`,
    `FUN_180125670`).
46. **Novo (23ª rodada):** descritor de imagem com defaults
    lazy (BGRA/U8) e portão "resolvível" (só usar se tem buffer
    próprio e largura não-zero; senão, usar os defaults e deixar
    o primeiro quadro carregar) — como o Broadcast
    (`NvCVImage`, `FUN_180125970`, "first frame will load").
47. **Novo (24ª rodada):** commit do pós-processo com dois
    destinos — bindings vazio = cópia direta; bindings
    não-vazio = 1º binding válido (portões de formato, erro
    −9) — como o Broadcast (`FUN_1801562f0`,
    `FUN_180155db0`).
48. **Novo (24ª rodada):** check "nó de pós-processo existe e
    tem sub-nós" para escolher o descritor + despachante-mestre
    do commit (1º binding com modo 2 ou 7 e flag ligada) —
    como o Broadcast (`FUN_180146e10`, `FUN_180134470`).
49. **Novo (24ª rodada):** verificador de igualdade do grafo
    (reusar se idêntico ao estado salvo, senão reconstruir) —
    como o Broadcast (`FUN_180146e30`).
50. **Novo (24ª rodada):** construtor do grafo em 4 passos
    (set params → init nós → init PP → finalizador) +
    inicializador de nó que encadeia os sub-nós com buffer
    temporário — como o Broadcast (`FUN_180146450`,
    `FUN_1801453e0`).
51. **Novo (24ª rodada):** fiação da ordem por tabela id→nome
    (Denoising → Transfer → GazeRedirection → FACE_TRACK →
    Relighting → GreenScreen → Blur) + casos especiais
    (gaze↔facetrack, máscara AIGS) — como o Broadcast
    (`FUN_18014d110`).
52. **Novo (24ª rodada):** inicializador por sub-nó que entrega
    o caminho do modelo ao efeito pela virtual slot 2 (no nosso:
    o caminho do `warp.onnx` ao efeito dos olhos) — como o
    Broadcast (`FUN_180144d80`, gaze → `manager+0x949`).
53. **Novo (24ª rodada):** reset de nó/sub-nó com array de flags
    por sub-nó — como o Broadcast (`FUN_1801444e0`,
    `FUN_18013c9c0`, `nó+0xd8`).
54. **Novo (25ª rodada):** factory por seletor de nome — criar o
    efeito por `strcmp` com o nome (`"GazeRedirection"` →
    olhos), com pós-criação (slot 1) logo depois e erro
    `"Failed to create node " + nome` se falhar — como o
    Broadcast (`FUN_18013bbc0`, `FUN_180140410`). No nosso:
    criar o efeito dos olhos por nome, com o caminho do
    `warp.onnx` entregue no initialize (slot 2).
55. **Novo (25ª rodada):** inicializador de camadas de saída —
    alocar as imagens de saída por tipo de camada
    (`NvMaxineLayerType` < 4), com o formato por tipo — como
    o Broadcast (`FUN_180135e30`). No nosso: alocar os buffers
    de saída (quadro corrigido, máscara) por tipo, com o
    formato certo por camada.
56. **Novo (25ª rodada):** retarget sem reconstruir — ao trocar
    a resolução, comparar o descritor salvo com o atual e só
    reinicializar os nós "resolution-sensitive", liberando e
    refazendo só os buffers temporários — como o Broadcast
    (`FUN_18014b770`, `FUN_180149c80`, log `"Retargeted"`).
    No nosso: ao trocar a resolução da webcam, só recriar o
    que depende dela (o warp), não o grafo todo.
57. **Novo (25ª rodada, extensão do item 8):** fila ring com
    descarte do mais antigo quando cheia, com log "worker
    behind" — como o Broadcast (`FUN_180153020`,
    `"Frame-gen pipeline: queue full (worker behind),
    dropping oldest queued frame"`). No nosso: quando
    descartar por fila cheia, logar que o consumidor está
    atrás, não só "dropping frame".
58. **Novo (25ª rodada, CONFIRMA o item 7):** ao mudar a
    sensibilidade do olho, recarregar o modelo — não é um
    parâmetro de runtime: o Broadcast re-ajusta
    `EyeSizeSensitivity` e dá reload (`FUN_180168a60`,
    `"Error re-loading Gaze Redirection effect"`). O nosso
    projeto já faz isso ("só recarregar quando a
    sensibilidade muda", item 7) — a 25ª rodada confirma
    que o desenho está certo; manter.
59. **Novo (25ª rodada):** snapshot/clone do detector — ao
    reconstruir o grafo, clonar o FaceTrack (slot 7 = clone)
    em vez de recriar do zero — como o Broadcast
    (`FUN_18013fc00`, `FUN_18013d790`, `FUN_180160b40`).
    No nosso: clonar o estado do detector/landmarker ao
    reconstruir, em vez de recriar.
60. **Novo (25ª rodada):** setter de parâmetro por nome — tabela
    nome→valor no efeito, com atribuição só se o valor mudou
    — como o Broadcast (`FUN_18013c720`, tabela em
    `subNó+0xf0`). No nosso: tabela de parâmetros do efeito
    (nome → valor) para entregar caminhos (`warp.onnx`) e
    configs sem acoplar o código.
61. **Novo (26ª rodada):** inicializador de buffers de trabalho
    + flag "inicializado" — o efeito só marca "pronto" depois
    de alocar os buffers de trabalho (com as dimensões do
    quadro), setar os parâmetros do modelo e carregá-lo;
    qualquer uso antes disso retorna erro — como o Broadcast
    (`FUN_18014e590`, flag `+0x1c0`). No nosso: o `iniciar()`
    do efeito (MediaPipe + warp) só marca "pronto" depois de
    alocar os recortes e carregar o `warp.onnx`; o loop
    principal recusa processar antes disso.
62. **Novo (26ª rodada):** histórico de quadros — guardar o
    quadro anterior (copiar o atual para o anterior a cada
    quadro novo, com flag "tem histórico") para suavizar o
    olhar entre quadros — como o Broadcast (`FUN_18014df70`,
    `+0x218 ← +0x1d8`, `+0x1b4 = 1`). No nosso: manter o
    último resultado do Face Landmarker (landmarks + olhar)
    e interpolar com o atual, em vez de usar só o quadro
    corrente.
63. **Novo (26ª rodada, extensão do item 7):** setter com clamp
    e flag "mudou" para todo parâmetro ajustável — faixa
    definida (ex.: sensibilidade 2–6, default 3, −1 =
    default), valor clampado na entrada, flag "mudou" que
    dispara o recarregamento do que depende dele — como o
    Broadcast (slot 3 do GazeWarp, `FUN_18013cd00`,
    `+0x1ac = 1`). No nosso: o `set_sensibilidade()` da
    v0.3 já segue esse molde; aplicar o mesmo a qualquer
    parâmetro novo (força do warp, tamanho do recorte).
64. **Novo (27ª rodada):** reset/invalidação por estágio —
    todo estágio tem um "desfazer" (desalocar os buffers,
    destruir o handle, marcar sujo) chamado no retarget —
    como o Broadcast (slot 9: Blur `15bb40` = 7 Deallocs +
    destrói o handle `+0x138`; Upscaler `15dc60` = 4 Deallocs;
    ambos `+0x10 = 0`). No nosso: um `reset()` por estágio
    que libera os recortes e marca o estágio para
    reinicializar.
65. **Novo (27ª rodada):** flag "sensível à resolução" por
    estágio — só os estágios cuja geometria depende do
    tamanho do quadro são destruídos e recriados no retarget;
    os outros ficam — como o Broadcast (slot 10: só o
    GazeWarp retorna 1; o `149c80` recria com reload). No
    nosso: marcar o estágio dos olhos como
    resolution-sensitive e recriá-lo quando a resolução
    mudar, sem tocar no detector.
66. **Novo (27ª rodada):** modos de blend com nome — a
    composição final usa operações nomeadas (Multiply,
    DarkenAlpha; sobre zero = transparente, sobre constante
    = cor constante), não números mágicos — como o Broadcast
    (modo 2 = Multiply, modo 7 = DarkenAlpha; kernels
    `compositeOverZeroGPU`/`compositeOverConstantGPU`). No
    nosso: nomear os modos de mistura do compositor final.
67. **Novo (27ª rodada):** eager load com adiamento — se as
    dimensões ainda não são conhecidas na criação, adiar o
    carregamento do modelo para o primeiro quadro (retorno
    "ainda não", não erro) — como o Broadcast (`1517c0`: sem
    dimensões → log "eager load skipped", −7; com dimensões
    → carrega e loga "model loaded at effect-enable"). No
    nosso: só carregar o `warp.onnx` quando o primeiro
    quadro chegar com tamanho conhecido.
68. **Novo (28ª rodada):** conversão de cor em volta de qualquer
    operação em espaço pré-multiplicado — como o Broadcast
    (`156540` premultiplied→straight e `156660`
    straight→premultiplied, com portões de formato e grade
    16×16 ao redor do blur). No nosso: o mesmo par de
    conversões ao redor de qualquer passo que trabalhe em
    espaço pré-multiplicado.
69. **Novo (28ª rodada):** registro central de recursos na
    inicialização do módulo, não no primeiro quadro — como o
    Broadcast (o `155730` é um inicializador estático C++ que
    o CRT roda no carregamento do DLL e registra os 15
    kernels). No nosso: registrar kernels/recursos no init,
    não no primeiro quadro. E rebind por comparação de
    descritor inteiro (formato, tamanho, planar, gpu_mem)
    antes de realocar — como o `147f70`: só realoca a saída
    se algo mudou.
70. **Novo (29ª rodada):** blur separável em 2 direções com
    intermediário transposto — como o Broadcast (`171f60`: o
    mesmo kernel `172370` nas duas direções, com a grade
    transposta na segunda; a saída final volta para a imagem
    intermediária `+0x288`). No nosso: se o blur for
    separável, transpor o intermediário em vez de ter dois
    kernels diferentes; e os portões de formato (formato,
    nº de componentes, GPU, planar) são os mesmos em toda
    operação de imagem, com o mesmo código de erro −9.
71. **Novo (29ª rodada):** ordem fixa de fiação com portão de
    presença em dois mapas — como o Broadcast (`143190`:
    Denoising → olhos → FaceTrack → Relighting → GreenScreen
    +Resize → Transfer ×2 → Blur → Vignette-blend; cada camada
    só é criada se o id estiver no mapa de entrada E no mapa
    de camadas; o Denoising exige o FaceTrack). No nosso: a
    ordem das camadas é fixa e declarada, não descoberta em
    runtime; e a contagem final de camadas é guardada no
    manager (`+0x108`).
72. **Novo (29ª rodada):** destruir por reset + cleanup + dtor
    sob mutex, iterando uma cópia do vetor — como o Broadcast
    (`143cc0`: sincroniza o stream, trava o mutex, copia o
    vetor de sub-nós, reseta cada um (`13c9c0`) e roda o
    cleanup (slot 5), aborta no primeiro erro, destrói o
    stream e desaloca os temporários; `143f00`: destruir UM
    sub-nó = reset + cleanup + deleting dtor). No nosso: o
    teardown copia a lista antes de iterar e nunca destrói
    sem sincronizar o stream antes.

73. **Novo (30ª rodada):** flags em par setar/limpar, sem limpeza
    por quadro — como o Broadcast (slot 12 seta o flag, slot 13
    limpa via reset `13c9c0`; o fundo verde, depois do primeiro bind,
    reutiliza a imagem em cache até o reset). No nosso: o estado
    "efeito ligado" só muda em setar/reset, nunca no laço por quadro.
74. **Novo (30ª rodada):** teardown em ordem fixa — como o Broadcast
    (destrutor do manager: set → holders → mapa → `shared_ptr` →
    set/mapa → mutexes; Stop mestre: thread FG → grafo FG → thread BG
    → grafo BG → mapas; retarget destrói e recria o frame-gen). No
    nosso: parar e destruir sempre na mesma ordem, sem atalho.
75. **Novo (30ª rodada):** guarda de mutex com timeout de 5 s e
    exceção em caso de falha, e registro de kernel em dois modos
    (eager no carregamento vs. lazy na primeira chamada). No nosso:
    a trava do teardown tem timeout explícito, e cada kernel/módulo é
    registrado uma vez, antes do primeiro uso.
76. **Novo (31ª rodada):** registro de parâmetros por tipo — cada
    efeito tem o seu par getter/setter (slots 3/4): o setter copia
    registro → nó e marca o flag "sujo", o getter copia nó →
    registro. No nosso: cada efeito guarda os seus parâmetros no
    mesmo registro, mas com o seu próprio par de funções, e todo
    float de parâmetro passa por um validador (não-finito → log +
    valor padrão, como a força do VSR com padrão 0,5).
77. **Novo (31ª rodada):** cada entrada de efeito carrega a sua
    taxa de quadros (numerador/denominador) na cauda do registro, e
    o Stop restaura a taxa do pipeline a partir da entrada do Blur
    — só se os dois forem != 0 — e zera os contadores de quadros.
    No nosso: a taxa viaja junto com o quadro e o Stop restaura a
    taxa a partir da entrada, com o mesmo portão.
78. **Novo (31ª rodada):** compositor global no molde
    construir-no-primeiro-uso / destruir-na-saída (via `atexit`),
    nunca destruído à mão no caminho ao vivo; e conversão YUV→RGB
    como tabela (matriz 3×3 + offsets), não como um conversor
    único — uma variação por formato/profundidade. No nosso: o
    compositor segue o mesmo molde de ciclo de vida, e a conversão
    de cor usa a mesma tabela de matriz + offsets.
79. **Novo (32ª rodada):** força de efeito como float 0–1 com
    sentinela −1,0 → padrão 0,5, clamp, valor derivado guardado à
    parte (raio = força×14+1) e getter que só devolve o parâmetro
    — como o Blur (`13cc50`/`13ca80`). No nosso: a força de cada
    efeito segue o mesmo molde.
80. **Novo (32ª rodada):** par (qualidade int + força float) com
    caminho sujo — só reaplicar no Run quando o flag sujo estiver
    ligado, com log "Setting ... to: " antes de cada setter por
    nome, e limpar o flag depois — como o SuperResolution (`16f5e0`,
    `+0x1b0`). No nosso: o par de parâmetros de um efeito segue o
    mesmo caminho sujo.
81. **Novo (32ª rodada):** trocar a combinação de efeitos =
    criar sessão nova e destruir a velha, nunca trocar dentro da
    sessão viva — como o Broadcast (`7e120`); e configurar cada
    efeito na ordem criar → ModelDir → parâmetro próprio →
    CudaGraph desligado → stream → Load, com o estado de saída
    liberado e realocado a cada reconfiguração — como o AIGS
    (`158620`). No nosso: a troca de efeitos e o configurar seguem
    a mesma ordem e o mesmo ciclo de vida.
82. **Novo (33ª rodada):** "ligador" explícito Src→Dst por quadro — o Broadcast separa "ligar os buffers" (`1453e0`/`149c80`) de "rodar o efeito" (slot 6) e de "resolver a Src" (`147700`). No nosso: uma função `bind_frame(src, dst)` chamada antes do `run`, com a regra "Dst do estágio anterior = Src do próximo".
83. **Novo (33ª rodada):** ordem do slot 2 do AIGS como checklist de inicialização — criar efeito → ModelDir → parâmetros (Mode/Strength) → CudaStream → Load → estado (slot 9, `AllocateState`, separado do slot 2). No nosso: separar "carregar modelo" de "alocar estado por resolução".
84. **Novo (33ª rodada):** "Mode" como booleano de qualidade — o Broadcast só usa Quality/Performance (0/1) no GreenScreen. No nosso: um toggle qualidade/performance (ex.: resolução interna do warp 2× vs 1×) com o padrão "0 = qualidade, ≠0 = performance".
85. **Novo (33ª rodada):** se um quadro estourar os 33 ms, repetir o último quadro é melhor que travar — como o frame-gen do Broadcast gera quadros intermediários quando o pipeline atrasa. Registrar a decisão no `PLANO_MESTRE`.
86. **Novo (33ª rodada):** o modo offline (`InitLocalProcessorOffline`/`StopProcessMediaFile`) processa arquivo de mídia com o mesmo grafo do ao vivo — valida o plano de testar o v0.3.1 primeiro em vídeo gravado (sem webcam) antes do ao vivo.
87. **Novo (34ª rodada):** retarget por resolução — o Broadcast chama o slot 10 (`*0x50`) logo depois de ligar os buffers, para reinicializar o nó sensível à resolução quando a saída muda de tamanho. No nosso: depois de `bind_frame`, se a resolução mudou, realocar o estado antes do próximo `run`.
88. **Novo (34ª rodada):** cadeia-padrão sem tabela de ligações — quando não há ligações explícitas, o Broadcast liga Src = Dst anterior (0 no primeiro) e Dst = saída do grafo. No nosso: `bind_frame` com fallback "em cadeia" quando não há mapa de ligações.
89. **Novo (34ª rodada):** contador com teto para logar só a primeira ocorrência — o frame-gen conta re-inicializações e só loga quando o contador é 1 (teto 300, volta a −299). No nosso: logar a primeira vez que um evento raro acontece, não a cada quadro.
90. **Novo (35ª rodada):** suavização temporal do centro do rosto com anel de amostras — média e desvio-padrão da distância normalizada, mistura exponencial com alfa 1/20 (preset 30) ou 1/40 (preset 60), limiares 0.2 (distância) e 0.08 (desvio) — como o FaceTrack (`161b00`). No nosso: suavizar o centro do recorte dos olhos com o mesmo desenho (anel + média/desvio + alfa), em vez de suavizar o ângulo final.
91. **Novo (35ª rodada):** bucket de resolução por tamanho do rosto — fator 1.0–2.0 com limiares 1.42/1.76, escala de entrada do rastreador 3/4 → 2/3 → 1/2 → 1/3 por bucket (como o FaceTrack, slots 3/6, `160a30`). No nosso: escolher a escala de processamento pelo tamanho do rosto detectado (rosto grande = escala menor), com cache por (L, A, bucket).
92. **Novo (35ª rodada):** landmarks fixos em 68 no cliente do Broadcast (a fábrica escreve `0x44` em `+0x158` do nó GazeWarp); o nosso MediaPipe entrega 478 — usar só o subconjunto de 68 pontos equivalentes, sem tentar 126.
93. **Novo (35ª rodada):** padrão de carregamento em thread em segundo plano + validador "core carregado?" (−10 se não carregado) + máquina de estados de init (como o `.node`: loader `0x4e6f0`, validador `0x4e0b0`, Initialize `{1, 1000, 1000}`). No nosso: carregar o modelo ONNX numa thread à parte e só aceitar comandos depois do init, com erro distinto se o modelo não carregou.
94. **Novo (36ª rodada):** toggle de lookaway só vale na reconstrução do grafo — o `EnableLookAway` nunca é reaplicado no Run (o dirty flag só reaplica o `EyeSizeSensitivity`); no nosso, mudanças de parâmetro que não passam pelo reload por quadro têm que esperar a reconstrução. **(CONFIRMADO na 37ª rodada, item 151:** o executor `14d110` só chama os slots 11/12, o binder `1478c0` só o slot 6, e o Run do GazeWarp só reaplica o `EyeSizeSensitivity`; o slot 2 só re-executa num reconcile completo — ao qual o caminho de atualização de parâmetros escala quando idle/falha.)
95. **Novo (36ª rodada):** detecção com `Temporal = 1` — a detecção de rosto roda com suavização temporal ligada (`NvAR_Parameter_Config_Temporal` = 1, erro `"Error setting face tracking mode"`); no nosso, o detector de rosto deve manter o modo temporal ligado (o FaceDetect do Broadcast é o único que o define).
96. **Novo (36ª rodada):** buckets de resolução como lookup, não como cálculo — 12 tamanhos exactos × 4 buckets (3/4, 2/3, 1/2, 1/3), com `ceil` e arredondamento para par nos buckets 0/1, e um fallback racional para tamanhos fora da tabela; no nosso, pré-computar a tabela de resoluções no init e usar o fallback só fora dela.
97. **Novo (36ª rodada):** o carregador tem de resolver o caminho do modelo a partir do directório do exe, COM fallback — o `.node` do Broadcast não tem fallback (prefixo = directório do exe, sem alternativa) e depende de o instalador achatar `ui\` e `nv\` num único directório (o Core fica ao lado do exe); no nosso, resolver o caminho do modelo a partir do exe **com** fallback para o directório de instalação, para não reproduzir essa fragilidade. **(C32, 37ª rodada:** a 36 dizia que o instalador copiava o Core "para `ui/`" — errado; o instalador achata o layout; a recomendação mantém-se.)

## 8. Teste interno com vídeos — o que foi feito e achado

Relatório completo em `v0.3.1/TESTE_VIDEOS.md`. 7 vídeos gratuitos (Pexels,
licença livre), cortados para ≤20 s em 960×540: reunião, homem olhando para a
tela, fone olhando para baixo, telefone, mulher de óculos olhando para o laptop,
óculos com luz fraca, vista de lado com óculos. Harness `testar_videos.py` roda
warp E geometric nos mesmos quadros (1 em cada 5, 640×480).

- Funcionou: v02 e v04 (de frente, perto) — correção visível nos dois modos,
  sutil, sem deformar a íris e sem apagar o brilho. Detecção 98–99%,
  corrigindo 93–99%. v06/v07 (luz fraca, lado, reflexo): correção desligou
  corretamente, não inventou olho nem estragou a imagem. Nada travou.
- 3 maiores problemas: (1) warp lento e oscilante (p90 72–76 ms vs geometric
  3–10 ms; total 50–85 ms/quadro neste computador); (2) rosto some e volta fora
  do caso ideal (detecção v01 1%, v03 8%, v07 25%, v06 56%); (3) rosto longe =
  correção invisível (v05, olho com 12 px, corrige 85% mas nada muda nos pixels).
- Melhorias da v0.3.1 (testadas antes/depois nos mesmos 7 vídeos): segura o
  rosto 0,25 s (v06 56,4% → 82,1%, v07 25% → 42%); aviso de rosto pequeno
  (olho < 18 px); troca automática para o Geometric se continuar lento.
- Ressalva: ms da 2ª rodada ficaram maiores porque a inspeção do Broadcast
  rodava junto neste computador. Não comparar ms entre rodadas. Este VM tem
  poucos núcleos compartilhados — o Xeon de 8 núcleos do Tonny deve ser mais
  rápido. O número real só existe no PC dele.

## 9. Fluxo / rotina — seguir até o objetivo

1. ~~Baixar o Broadcast e inspecionar~~ — CONCLUÍDO (seção 7.1).
2. ~~Teste interno com vários vídeos~~ — CONCLUÍDO (seção 8) → v0.3.1.
3. ~~Mapear o pipeline do Broadcast~~ — CONCLUÍDO (seção 7.2).
4. **Avisar o Tonny** ao fim de cada etapa: o que aconteceu, o que funcionou,
   o que falhou, o que melhorou. Ele pediu expressamente para ser avisado.
5. **Aplicar o que foi aprendido** do Broadcast + vídeos na v0.4 (prioridades
   na seção 7.3), sempre 100% Windows 10/11, sempre CPU, sempre 640x480 como padrão.
6. **Primeiro teste no PC do Tonny** (só ele pode fazer): instalar.bat →
   verificar.bat → iniciar.bat, anotar ms, testar G (liga/desliga), V (warp/geometric),
   H (reflexo), O (oclusão), depois chamada de teste no Zoom/Teams/Meet com OBS Virtual Camera.
7. **Coleta e treino do modelo pessoal** só depois que o modo warp ficar natural ao vivo:
   coletar.bat (8 rodadas) → treinar.bat → comparar com M e comparacao.png.
   Se o teste honesto mostrar melhora zero, NÃO usar o modelo pessoal.
8. **Repetir o ciclo** (testar → analisar → melhorar) até: olho natural ao vivo,
   abaixo de 33 ms/quadro no Xeon, funciona no Win10 e no Win11, aparece como
   câmera no Zoom/Teams/Meet.

## 10. O que ainda só o teste real pode provar

- Se fica natural num rosto real ao vivo.
- Quantos ms/quadro dá no Xeon E5-2630 (não no servidor de teste).
- Se a OBS Virtual Camera aparece e funciona no Windows dele.
- Óculos, luz fraca, mão/cabelo cobrindo o olho, cabeça virada — na vida real.

## 11. Arquivos principais — onde buscar

- Este arquivo: `~/workspace/projetos/contato-visual/PLANO_MESTRE.md`
- `~/workspace/projetos/contato-visual/v0.2-original/` — original, intocado
- `~/workspace/projetos/contato-visual/v0.3/` — v0.3 entregue
- `~/workspace/projetos/contato-visual/v0.3.1/` — v0.3.1 entregue (TESTE_VIDEOS.md)
- `~/workspace/projetos/contato-visual/contato-visual-v0.3.zip` — zip da v0.3
- `~/workspace/projetos/contato-visual/contato-visual-v0.3.1.zip` — zip da v0.3.1
- `~/workspace/projetos/contato-visual/inspecao-broadcast/` — download + INSPECAO_BROADCAST.md + INSPECAO_BROADCAST_PROFUNDA.md + INSPECAO_BROADCAST_RODADA2.md + INSPECAO_BROADCAST_RODADA3.md + instalador v2.3.0
- `~/workspace/projetos/contato-visual/PIPELINE_BROADCAST.md` — pipeline 10 passos + adaptação
- `~/workspace/projetos/contato-visual/BROADCAST_ANALISE.md` — análise individual do Broadcast: tudo sobre ele num arquivo só para consultar direto, sem ficar preso só na memória; complemento do Plano Mestre
- `~/workspace/projetos/contato-visual/MAPEAMENTO_COMPLETO.md` — mapeamento completo concluído 2026-12-04 04:00, atualizado na 2ª e 3ª rodadas: 8 DESCONHECIDOS (2 resolvidos, 4 parcialmente, 2 continuam), trava RTX (limiar do driver é o inteiro 57261; hosts file), pesos, o que muda na v0.4
- `~/workspace/research_notes/github-eye-contact-50-repos-20261204-0458/report.md` — pesquisa dos 50 repos
- `~/workspace/research_notes/eye-contact-alternatives-amd-20261204-0133/report.md` — pesquisa de alternativas

## 12. Regra Mestre — Loop de 400 rodadas (extremamente importante)

**Registrado em 2026-12-04 04:58 a pedido do Tonny. Seguir esta linha de raciocínio sempre.**

- A inspeção do Broadcast funciona em **rodadas, quase um loop infinito: até 400 rodadas** (meta estendida por Silvio em 2026-12-04 ~23:31: de 100 para 400 no total — mais 300 rodadas além das 100 já planejadas; ir pegando e jogando nelas tudo o que for aparecendo, rodada após rodada, sem parar e sem perguntar).
- **ARQUIVO DE REGRAS — FONTE ÚNICA DA VERDADE (Silvio, 2026-12-04 ~23:44):** as regras do projeto vivem em **`REGRAS.md`** (nas duas pastas, idênticas, md5 `c76e0201e503e6c726a8546b9ab13c30`) — arquivo especializado SOMENTE para regras: **NÍVEL 1 ABSOLUTAS (A1–A15, nunca quebrar)** e **NÍVEL 2 COMUNS (C1–C7, maleáveis)**. Os mestres citam este arquivo em vez de repetir as regras; cada briefing de rodada inclui `REGRAS.md`; os subagentes estão sujeitos às mesmas regras absolutas (**A15**). O texto de regras já existente neste §12 fica como registro histórico — nada é apagado; regras novas vão para `REGRAS.md`.
- Cada rodada testa de uma forma **diferente**: verifica, tenta, busca alternativa,
  sempre mexendo no executável, trabalhando com ele, destrinchando totalmente
  o arquivo do NVIDIA Broadcast.
- Sempre focado no **executável** e sempre no **direcionamento dos olhos**,
  mas pegando **tudo que aparecer na frente** — todas as informações do executável.
- Se tiver dúvida sobre um assunto, vai pesquisar na internet sobre aquele
  assunto e **volta para a rodada e para o objetivo**, sempre focado.
- Ao fim de cada rodada, documentar o que foi feito e o que ainda falta, para
  a próxima rodada começar de onde esta parou, com um ângulo diferente.
- Não parar no "desconhecido" sem tentar outra forma. O objetivo sempre é
  extrair o máximo possível do executável, anotando tudo, sem faltar nada.
- **Documentar em tempo real (regra do Tonny, 2026-12-04 05:40):** cada achado,
  ferramenta, erro e log é salvo no arquivo na hora, não só no final da
  rodada, para não perder nada se cair a energia ou o trabalho parar. O que
  já foi feito fica salvo e registrado, e a próxima rodada continua de onde
  parou até ter 100% do executável da NVIDIA.
- **REGRA BLOQUEADA (Tonny, 2026-12-04 06:29): NÃO perguntar e NÃO sugerir
  RTX (nem 2060, nem nenhuma), NÃO sugerir comprar placa, NPU ou qualquer
  hardware, NÃO sugerir nada pago e NÃO sugerir nada que peça cartão de
  crédito. Tonny não tem cartão de crédito, não vai comprar cartão, não vai
  gastar dinheiro com isso. Tudo que gasta dinheiro já está removido/bloqueado
  automaticamente — não perguntar novamente. Foco só no objetivo: verificar
  o arquivo executável e criar o nosso próprio programa, gratuito, no PC que
  ele já tem.**
- **Caminho do nosso próprio sistema (regra do Tonny, 2026-12-04 06:13):**
  NÃO recriar os arquivos do Broadcast sem a trava nem burlar a checagem
  deles — mesmo se desse, não adiantaria, porque o modelo não está no
  instalador e precisa de CUDA/Tensor Cores que a RX 580 não tem. O caminho
  é criar o NOSSO próprio sistema, com a mesma estrutura do Broadcast e sem
  trava, rodando no processador (CPU), sem RTX e sem NPU — igual ao contorno
  do bloqueio NPU do Windows Studio Effects. A engenharia reversa serve para
  copiar a estrutura/metodologia, não o arquivo deles. Quando a base do
  executável estiver completa (100% rastreado), aplicar tudo na v0.4 do nosso
  projeto (Contato Visual).
- **Alternativas ao CUDA / ponto em comum (anotado 2026-12-04 06:18):** o ponto
  em comum entre NVIDIA (CUDA/Tensor Core) e Windows Studio Effects (NPU) é
  a inferência de rede neural — a mesma matemática (multiplicação de matriz),
  só muda o hardware que acelera. Alternativas ao CUDA para o nosso sistema,
  a investigar por qualidade/velocidade no PC do Tonny: ONNX Runtime em CPU
  (o que já usamos), DirectML (roda na RX 580 via DirectX 12, promissor),
  OpenVINO (CPU), Vulkan/ROCm (limitados no Windows). Qualidade tem que ser
  igual à do Broadcast, senão não vale. Windows Studio Effects é um segundo
  ângulo a analisar depois (não destravar NPU que não existe, e sim entender
  a estrutura dele) — o foco agora continua 100% no rastreamento do
  executável do Broadcast.
- **Pensamento do programador / caminho da instalação (regra do Tonny,
  2026-12-04 06:34 — base da base, fundamental):** entender o núcleo da
  instalação — o programador colocou um bloqueio sim/não (tem placa? sim →
  instala, não → trava), e depois da checagem vem o caminho e a ordem: quais
  programas ele checa, em que ordem, o que instala primeiro, o que gera
  depois. Se entender o caminho, entende a tecnologia, porque entende o
  pensamento de quem programou. Isso tem que estar registrado nos arquivos.
- **Ordem de prioridade dos 5 parciais (Tonny, 2026-12-04 11:04):** PRIMEIRO
  o 2 (arquitetura exata do modelo), o 3 (número interno da oclusão) e o 4
  (normalização exata pela pose) — são os mais importantes, porque através
  deles dá para buscar as outras informações. O 1 (pesos) só se descobre
  depois de saber toda a estrutura e ter o código, com o tempo. O 5
  (latência no PC dele) não dá para analisar sem placa — só testando, e para
  testar precisa ter toda a informação primeiro. Então: 2, 3 e 4 primeiro,
  depois o restante.
- **REGRA ABSOLUTA DE AVISO (Tonny, 2026-12-04 17:37 — já tinha sido
  pedida antes e não foi seguida):** ao fim de CADA rodada, avisar o Tonny
  IMEDIATAMENTE, na hora, com o que foi resolvido e a contagem dos 8
  DESCONHECIDOS. Nunca acumular duas ou mais rodadas num só aviso, nunca
  pular uma rodada, nunca deixar o Tonny descobrir que rodadas terminaram
  só quando ele pergunta. As rodadas 24–27 foram feitas mas o aviso não
  chegou — ele só soube quando perguntou "E aí?" às 17:35. Isso não pode
  se repetir. O aviso é parte da rodada: a rodada só está completa quando
  o Tonny foi avisado.
- **REGRA ABSOLUTA DE AVISO AO SILVIO (Silvio, 2026-12-04 ~20:51):** ao
  fim de CADA rodada, assim que ela termina, avisar o Silvio
  IMEDIATAMENTE, na hora, com o que foi resolvido e a contagem dos 8
  DESCONHECIDOS. Nunca acumular duas ou mais rodadas num só aviso, nunca
  pular uma rodada. A rodada só está completa quando o Silvio foi avisado.
  Esta regra vale além da regra de avisar o Tonny (2026-12-04 17:37,
  mesmo teor) — os dois têm que ser avisados ao fim de cada rodada.
- **REGRA ABSOLUTA DE NÃO PERGUNTAR SE CONTINUA (Silvio, 2026-12-04 ~21:09):** NUNCA perguntar ao usuário se deve continuar — continuar criando rodadas, rodada após rodada, até 400 rodadas. O agente principal continua por conta própria; o usuário só é informado ao fim de cada rodada (regra de aviso acima).
- **REGRA ABSOLUTA DA META DE 400 RODADAS (Silvio, 2026-12-04 ~23:31):** o loop passa de 100 para **400 rodadas no total** — criar MAIS 300 rodadas além das 100 já planejadas. Vai pegando e jogando nelas tudo o que for aparecendo, rodada após rodada, sem parar e sem perguntar. Terminou uma rodada, começa outra, arrumando tudo e registrando todas as informações. Rodada atual no registro: 40 (em andamento); faltam 360.
- **REGRA GERAL ABSOLUTA DE MÁXIMO PARALELISMO (Silvio, 2026-12-04 ~23:41):** vale para TODAS as rodadas, não só para uma — usar o **MÁXIMO de agentes paralelos em cada rodada** e o **MÁXIMO do poder de processamento da máquina** — nada pode ficar ocioso. Acelerar o processo sempre que for possível: mais agentes, mais frentes em paralelo, pesquisar, consultar, verificar, sem tempo parado. O NVIDIA Broadcast é um sistema complexo e temos que montar o quebra-cabeça inteiro de como ele funciona — focado nos olhos, mas cobrindo tudo: cada situação, cada framework, cada função. Cada frente paralela trabalha com evidência e projeto Ghidra próprios, sem tocar nos mesmos arquivos ao mesmo tempo. Da Rodada 41 em diante, cada rodada já nasce com o máximo de frentes paralelas que a máquina aguentar. (Aplicada já na Rodada 40: 5 frentes em vez de 3.)
- **REGRA GERAL ABSOLUTA DE NENHUM AGENTE OCIOSO (Silvio, 2026-12-04 ~23:43):** vale para TODAS as rodadas — **nenhum agente ou subagente pode ficar ocioso**. Se um agente terminou uma coisa, ele é chamado na hora para outra situação — sempre há coisa para fazer. Terminou uma tarefa, começa outra: verificar, consultar, informar, mapear, corrigir. Tudo pode ser feito ao mesmo tempo, e o tempo ganho é o que agiliza o trabalho. Quando uma frente terminar antes das outras, ela é redirecionada na hora para o próximo alvo pendente, nunca fica aguardando.
- **REGRA ABSOLUTA DE CORRIGIR, CONFIRMAR E REGISTRAR TUDO (Silvio, 2026-12-04 ~22:34):** corrigir o que está errado, o que está certo está certo, e CONFIRMAR a informação verdadeira — nenhum buraco no sistema pode ficar sem a gente entender o porquê. Descobrir a metodologia completa de como o sistema funciona, da estrutura ao passo a passo: o pensamento do programador, o que ele fez, como fez, onde fez, como está fazendo, as tecnologias. Questionar tudo, e verificar/consultar tudo com os sistemas de decodificação (Ghidra, objdump, strings, Python) para entender. Regra de registro: se ao pesquisar uma coisa você achar outra coisa em outro local, mesmo aleatória, IDENTIFICAR e SALVAR na hora — registrar tudo que achar, documentar tudo, com a referência cruzada (ex.: "o item 222 é referente a isso aqui"). Nada encontrado pode ficar sem registro.
- **REGRA ABSOLUTA DO ARQUIVO ABSOLUTO E DO TOTAL CONSOLIDADO (Silvio, 2026-12-04 ~22:32 / ~22:35 / ~22:36):** colocar as informações no arquivo absoluto — os mestres (PLANO_MESTRE §12, nas duas cópias, md5-idênticos) — e seguir as regras a cada rodada: passar as informações ao Silvio, verificar e seguir adiante; arrumar as pendências e os erros, corrigir, e achar onde está a situação certa para colocar a informação correta no sistema que está sendo arrumado e identificado pelo NVIDIA Broadcast. Manter no topo do `INDICE_ITENS_RESOLVIDOS.md` a seção "Total consolidado", atualizada a cada rodada, com: (a) itens resolvidos, (b) correções, (c) achados bônus, (d) buracos do roteiro e quantos ainda abertos, (e) pendências da próxima rodada, (f) itens parciais e os 8 desconhecidos, (g) estimativa do total mapeado com a ressalva honesta de que o total final não pode ser conhecido ainda, porque cada rodada descobre coisas novas. Ajustar e arrumar os MDs já cadastrados (mestres nas duas cópias, índice, relatórios das rodadas, `ROTEIRO_FALTA.md`, `INVENTARIO_BONUS.md`), corrigindo o que estiver desatualizado ou inconsistente; todas as pendências e buracos entram no índice e no roteiro, e as próximas rodadas já nascem com esses alvos — nada fica fora da listagem, nada fica sem rodada para resolver.
- **REGRA ABSOLUTA DE SUBIR PARA O GITHUB (Tonny, 2026-12-04 17:55):**
  toda vez que uma rodada terminar, subir também os arquivos atualizados
  direto para o GitHub, no repositório tonnyrox/Nvidia_Broadcast_XingLing,
  nas duas pastas (`projeto-contato-visual/` e `inspecao-broadcast/`), para
  deixar tudo registrado lá, em formato correto, e não perder nada. Nada
  pode se perder. O upload para o GitHub é parte da rodada, como o aviso:
  a rodada só está completa quando os arquivos estão no GitHub e o Tonny
  foi avisado. Usar a API do GitHub (bulk upload em
  `~/workspace/custom-connectors/custom.github/bin/github_bulk_upload.py`),
  nunca o .exe (198 MB, acima do limite) e nunca pesos copiados.
- **REGRA DA PENDÊNCIA (Tonny, 2026-12-04 17:58):** item pendente NÃO
  trava a rodada nem o upload. Achou uma informação que depende de outra?
  Sobe assim mesmo, deixando BEM CLARO, com observação explícita, o que
  ficou faltando, item por item. Senão nunca se passa para a próxima
  rodada — o trabalho é sempre puxar um novelo, cada rodada puxa uma
  informação nova. Marca-se o que falta, com clareza, e segue.
- **O TRABALHO É UM QUEBRA-CABEÇA (Tonny, 2026-12-04 18:00):** pode ficar
  pendente, mas tem que continuar de onde parou, com a observação. Uma
  função vai para um caminho, mas você não tem todo esse caminho — você
  pega a parte do caminho que achou e registra o que encontrou, deixa
  guardado e bem claro: "tem que voltar nesse ponto aqui para achar
  algumas coisas". O Ghidra pega parte do programa até achar algumas
  coisas, e assim se cria um fluxo: encontra os pedaços de cada coisa e
  vai montando, como um quebra-cabeça. Essa é a melhor forma, e tem que
  ficar bem claro em todo lugar.
- Rodadas feitas até agora: 1 = inspeção inicial, 2 = radare2/pefile/objdump,
  **3 = concluída (Ghidra + alternativas — ver §7.5, incl. run 4 do Ghidra
  com o decode NvAPI do `isTensorCoreGPU()`, registrada em tempo real)**,
  **4 = concluída (ver §7.6 — `CheckConstraint`, init NvAPI, fim dos 2
  desconhecidos restantes: reflexo resolvido, oclusão parcialmente
  resolvida; contagem nova 3/5/0)**.
  Próximas rodadas: 5 a 100, cada uma com um ângulo diferente, até não
  haver mais informação nova ou o Tonny pedir para parar.
- Cada rodada entrega um relatório `inspecao-broadcast/INSPECAO_BROADCAST_RODADA<N>.md`
  e atualiza `BROADCAST_ANALISE.md` e `MAPEAMENTO_COMPLETO.md`.

## 13. Histórico de atualizações deste arquivo

- 2026-12-04 (criação): objetivo, PC, situação, projeto v0.3, repositórios, regras, fluxo.
- 2026-12-04 04:00: mapeamento completo concluído, com prioridade corrigida
  pelo Tonny (fonte principal = o executável, internet só como complemento).
  Inspeção profunda do binário: strings e PE de `NvBroadcastCore.dll`, OTA
  utility, MCP exe, câmera virtual, `.nvi`; cabeçalho JSON do `app.asar`
  (17.860 arquivos). Trava RTX dupla (técnica + intencional, 5 camadas,
  critério Tensor Cores + driver ≥ 572.61). Pesos: não estão no instalador;
  oferecidos em parte via NGC/NIM v1.5.1 e AR SDK, formato TensorRT, conta
  NGC + chave obrigatórias — não baixar nem reutilizar. 8 DESCONHECIDOS:
  2 resolvidos, 3 parcialmente, 3 continuam. Novo item p/ v0.4: sensibilidade
  de tamanho do olho (2–6, padrão 3). Detalhe em MAPEAMENTO_COMPLETO.md §7.4.
- 2026-12-04 (3ª rodada): Ghidra 12.2 instalado (JDK 25), DIE 4.0.0,
  descompilação do Core e do ThinClientExt — setup do GazeWarp
  (`FUN_1801672a0`: ModelDir primeiro, UseCudaGraph=0, OutputHeadTranslation),
  latência (`FUN_1801286a0`: janela deslizante, cooldown > 120 s confirmado), **(C94 (40): confirmado — 120 s.)**
  `isTensorCoreGPU` (`FUN_10004ff0`) e portão RTX+driver (`FUN_1000c46c`,
  limiar inteiro **57261**), hosts file (`127.0.0.1
  maxine-plugin-extensions.nvidia.com`). Arquivo completado com todas as
  áreas (fundo, áudio/voz, enquadramento, luz, arquivos, telemetria,
  Stream Deck/S2S/LivePortrait). Contagem mantida: 2 resolvidos, 4
  parcialmente, 2 desconhecidos (5 e 6). Novos itens p/ v0.4: aviso de
  latência alta (110%, 36,67 ms) e expor a translação da cabeça. Detalhe
  em §7.5, BROADCAST_ANALISE.md §3.6 e MAPEAMENTO_COMPLETO.md §4.5.
  Run 4 do Ghidra **concluída e registrada em tempo real** após o
  fechamento inicial: `isTensorCoreGPU()` usa **NvAPI** (correção da
  2ª rodada), 0x20010/0x20050/351 resolvidos, `FUN_1000c563` é epílogo
  de sucesso; novos desconhecidos: 3 IDs NvAPI privados.
- 2026-12-04 (4ª rodada): `CheckConstraint` descompilado (Ghidra run 5a,
  `FUN_1000b520` — 6 constraints, incluindo a nova `RTXVoiceRemovalCheck`
  e o código de falha 7); init NvAPI + 4 thunks (hooks de tracing pré/pós
  em toda chamada NvAPI; `nvpowerapi.dll` e modo 1 são código morto neste
  build); **17 variantes de hash, 0 acertos — IDs NvAPI não são
  deriváveis do nome**; duas cópias do ThinClientExt idênticas; `.rsrc`
  do instalador/`setup.exe`; telemetria do gateway MCP (não vaza caminhos
  de arquivo); divergência VAD (`.inf` 1.1.0.1 vs `.nvi` 1.0.1.42).
  **Os 2 desconhecidos restantes mudaram de status:** nº 5 (reflexo)
  RESOLVIDO como negativo documentado e nº 6 (oclusão) PARCIALMENTE
  RESOLVIDO (flag `DetectClosure`, padrão On no AR SDK). **Contagem nova:
  3 resolvidos, 5 parcialmente, 0 desconhecidos.** Novos itens p/ v0.4:
  transição linear Low→High, oclusão como flag, `EyeSizeSensitivity`
  2–6 com divergência documentada. **Confirmação do Tonny (05:54): FOCO
  TOTAL 100% no executável** — nada de comprar/NPU; engenharia reversa
  completa primeiro, repositórios depois. **Reforço do Tonny (06:01): o
  desconhecido tem que ser descoberto — análise linha por linha, código
  por código, até 100% do executável.** Runs 6 e 7 do Ghidra no Core
  concluídas (classe `NvMaxineGazeWarp`: `getOTAPaths`, fábrica de
  efeitos, criação preguiçosa, Run por quadro com mutex de 5.000 ms e
  reload na mudança de sensibilidade, roteador de parâmetro, executor do
  pipeline; `FUN_180143190` sem papel confirmado — **resolvido na rodada
  5 (montador da cadeia)**. Imports do Core: 0 NvAR — **SDK dinâmico
  via `nvARPose.dll`, não estático (correção da rodada 5)**. Detalhe em
  §7.6, BROADCAST_ANALISE.md §3.7 e
  MAPEAMENTO_COMPLETO.md §1, §4.6 e §5.
- 2026-12-04 (6ª rodada): as 3 variantes de "processar um quadro"
  **RESOLVIDAS** — os 3 modos de reconcile do grafo de nós (`fresh` /
  `incremental` / `resolution-retarget`); `FUN_180144300` (destruir nós
  obsoletos) e `FUN_180144cd0` (busca no mapa) **RESOLVIDOS**; run 11 do
  Ghidra (`FUN_180144000`, `FUN_180120490`, `FUN_18014c1b0` — fps
  para o Face Track [registrado como proporção largura/altura —
  corrigido na rodada 12], erro -12); **capa com backend
  `pefile` no ThinClientExt ENCERRADO**; manifesto do `setup.exe`
  **RESOLVIDO** (5 GUIDs `supportedOS`; Win 10 vive no `setup.cfg`);
  `NvBroadcastContainer` **RESOLVIDO** (entrada legada de
  desinstalação); flags da OTA utility mapeadas por strings (teste
  offline **pende da decisão do Tonny**); **caminho completo da
  instalação mapeado passo a passo** e **pensamento do programador
  REGISTRADO** (portões sim/não, ordem ambiente → SO/arquitetura →
  driver/GPU → pacote → migração → instalar; "preparar → colocar →
  configurar → ligar"). **REGRA BLOQUEADA do Tonny (06:29):** nada de
  RTX, nada de comprar hardware, nada pago, nada de cartão de crédito.
  Contagem dos 8 originais sem mudança: 3 resolvidos, 5 parcialmente,
  0 desconhecidos. Novo item p/ v0.4: logs por falha no estilo do
  reconcile. Detalhe em §7.8, BROADCAST_ANALISE.md §3.9 e §10.22,
  MAPEAMENTO_COMPLETO.md §4.8 e §5 item 19.
- 2026-12-04 (9ª rodada): vtable do `NvMaxineGazeWarp` inteira
  RESOLVIDA (0x1802478c0, 15 slots); **o 2º argumento do slot 2 (3º
  do roteador) é o CUDA stream**; ordem exata do configurar (preset
  → criar → ModelDir = string do preset → CUDAStream →
  `UseCudaGraph`=0 → `Landmarks_Size`=68 → `EyeSizeSensitivity`=3 →
  `EnableLookAway` → `NvAR_Load` → saídas); fábrica do nó RESOLVIDA
  (12 tipos por `strcmp`, GazeRedirection = 0x1b0, padrões 68 e 3 no
  construtor; `FUN_180141e80` = "constrói tudo ou desfaz tudo");
  verificação de assinatura RESOLVIDA (`WinVerifyTrust` + override
  por registro com o GUID `{41FCC608-...}`); `FUN_100ce720`
  RESOLVIDO linha por linha (DllManager, correção: é do NVI2);
  3ª interface — papel RESOLVIDO (`QueryInterface` em
  `CNVCustomPhase::InvokePhase`, caminho de build Jenkins/VS2022),
  nome continua sem nome; `FUN_1801a1b40`/`FUN_1801b11a0`
  RESOLVIDOS. Ghidra runs 21, 22b, CoreR9b (EXIT=0). Incidente: run
  22 lançada por engano sobre o Thin — descartada, relançada como
  22b. Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Novo item p/ v0.4: separar criar →
  configurar → rodar → liberar e guardar o contexto no nó
  (MAPEAMENTO_COMPLETO.md item 22). Detalhe em §7.11,
  BROADCAST_ANALISE.md §10.28, MAPEAMENTO_COMPLETO.md §4.11 e §5
  item 22.
- 2026-12-04 (rodada 10): os 4 ângulos da rodada 9 TODOS RESOLVIDOS.
  (1) +0x140 não é flag — é o size da `std::string` do preset;
  0x180169400 é trecho do Run, não função de recarga (correção da
  rodada 2). (2) Testador de build (`VerifyVersionInfoW` +
  `CurrentBuildNumber`), signingTime (OID 1.2.840.113549.1.9.5),
  pinning (6 chaves RSA DER), override COMPLETO (chave por build +
  `RegEnumValueW`); tabela final dos limiares 6000/9200/14212/17130.
  (3) Os 10 GUIDs do NVI2: um IID por classe de ação/fase (RTTI);
  nomes das interfaces sem prova. (4) +0x14 = fps (só
  FaceTrack) [registrado como aspect ratio — corrigido na rodada
  12]; slot 10 = "sensível à resolução". radare2 5.5.0
  instalado. Ghidra runs 24–25. Contagem dos 8 originais sem
  mudança: 3 resolvidos, 5 parcialmente, 0 desconhecidos. Novos
  itens p/ v0.4: fallback em camadas; preset como string com flag
  "sujo"; fps só no FaceTrack [correção da rodada 12]; recalcular recorte ao mudar
  a resolução (MAPEAMENTO_COMPLETO.md item 23). Detalhe em §7.12,
  BROADCAST_ANALISE.md §10.29, MAPEAMENTO_COMPLETO.md §4.12 e §5
  item 23.
- 2026-12-04 (11ª rodada — completada após parar no meio, sem
  relatório final): verificador 100% interpretado; localizadores
  D3DKMT/SetupAPI/registro; escritor do fps achado [registrado como
  aspect ratio — corrigido na rodada 12]
  (`FUN_180122460`, retarget); nomes das interfaces: 8 confirmados,
  3 parciais. Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Novo item p/ v0.4: fotografar a
  resolução nova no retarget (MAPEAMENTO_COMPLETO.md item 24).
  Detalhe em §7.13, BROADCAST_ANALISE.md §10.30,
  MAPEAMENTO_COMPLETO.md §4.13 e §5 item 24.
- 2026-12-04 (12ª rodada): pedido de retarget **RESOLVIDO**
  (`FUN_180076bc0` = construtor de cópia do struct 0x80 bytes;
  `FUN_180121d30` = cópia-atribuição; `FUN_180122200` = fps como
  double em grafo+0x230); **correção da rodada 11: pedido+0x0c/+0x10
  = fps num/den, não largura/altura; slot 14 do FaceTrack = fps,
  não aspect ratio**; 3 call sites por função (`FUN_18012b5b0`,
  `FUN_18012cd70`, `FUN_18012ec50`); GUID base **RESOLVIDA** como
  `LIBID_NVI2Lib`; `IID_INVExtension`, `IID_INVExtensionSite`,
  `IID_INVMsiPhase` e `IID_INVStandardPropertyAction`
  **RESOLVIDOS**; enigma `0x64` **RESOLVIDO**; D3DKMT
  **corrigido** (31=`PHYSICALADAPTERDEVICEIDS`,
  48=`QUERYREGISTRY`); campo +0x21c continua sem papel confirmado.
  Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Novo item p/ v0.4: o FaceTrack
  recebe o fps — e o pedido de retarget (resolução + fps juntos) é
  o modelo a copiar. Detalhe em §7.14, BROADCAST_ANALISE.md
  §10.31, MAPEAMENTO_COMPLETO.md §4.14.
- 2026-12-04 (13ª rodada): parse do `.tlb` refeito do zero (correção
  de base: 300 typeinfos, 275 GUIDs, 1186 nomes); 7 tis sem nome
  resolvidas; {6E9CBF32}=INVMsiPhase2 confirmado; ti 0x3fac=
  INVStandardPropertyAction; DLL[0..63] mapeado (só DLL[0,1,2] sem
  nome); mapa `.data` com 64 slots; `FUN_1801286a0` = "Process Next
  frame" (**cooldown corrigido para 60 s** **— C94 (40): ERRADO, é 120 s**); `FUN_180122200` retorna
  o fps (não escreve +0x230); `FUN_18014c1b0` = reconcile FNV-1a;
  slot 14 do FaceTrack recebe o fps float; orquestrador com os 3
  modos nomeados; D3DKMT empírico (31/48 provados pela forma dos
  buffers). Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Detalhe em §7.15,
  BROADCAST_ANALISE.md §10.32, MAPEAMENTO_COMPLETO.md §4.15.
- 2026-12-04 (14ª rodada): `FUN_180132ec0` = `QueueManager::Push`
  (descarta o mais antigo ou espera até 300 ms; o primeiro quadro
  espera); orquestrador `NodeGraphRetention` inteiro (portão
  fresh/incremental/retarget, log com modo e contadores); 4 funções
  do meio resolvidas (loops FG/BG com catch-up do BG; BG Stop com
  código −7505; BackgroundSourceSwap prepare com erros −41/−40/
  −7509/−7510); executor com 7 estágios por hash FNV-1a e máscara
  AIGS; init/retarget de grafo. **Ângulo 3 FECHADO no essencial —
  correção da rodada 13: NÃO há divergência "+1"** (UAPI Linux +
  winapi-rs 0.3.7). **Parciais 2/3/4 na ordem do Tonny:**
  inventário NvAR (15 strings); `Temporal`=1 é da detecção de rosto,
  não do olhar; formato `.trtpkg` confirmado; pacote OTA
  `nvbcast_ar_gw_v0_8`; prova negativa reforçada (0 `closure`/
  `occlu`/`blink`/`confiden`, 0 `normali`/`frontal`/`quaternion` no
  Core); tabela completa AR SDK 1.1.0 + NIM 1.1.0 (`DetectClosure`
  On vs 0; `EyeSizeSensitivity` 2–5 vs 2–6; limiares Low/High com
  semântica exata; arquitetura conceitual completa; pose usada 2
  vezes). Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parciais, 0 desconhecidos. Novos itens p/ v0.4 (§7.3 itens 8–10;
  MAPEAMENTO_COMPLETO.md itens 25–27). Detalhe em §7.16,
  BROADCAST_ANALISE.md §10.33, MAPEAMENTO_COMPLETO.md §4.16.

- 2026-12-04 (15ª rodada): Run do GazeWarp completo (só
  imagem+largura+altura por quadro, sem suavização no cliente);
  sample público `GazeRedirectionApp` do AR SDK (MIT) com limiar de
  confiança 0,15 e fórmulas quaternion→matriz e média de quaternions;
  loader do `nvARPose.dll` decodificado com 3ª prova negativa do
  limiar de fechamento; gap exato da pose em 5 itens; FaceTrack
  (escala 3/4–1/1 com cache FNV-1a, correção do +0x848 da rodada 14);
  argumento da thread provado (struct `{grafo, função}` + trampolim
  `FUN_1800bdd20`, primeiro erro em `grafo+0xb1c`); pipeline offline
  `[MDFLIO]`; BackgroundSourceSwap e rebind com replay. Contagem dos
  8 originais sem mudança: 3 resolvidos, 5 parciais, 0 desconhecidos.
  Novos itens p/ v0.4 (§7.3 itens 11–16; MAPEAMENTO_COMPLETO.md itens
  28–33). Detalhe em §7.17, BROADCAST_ANALISE.md §10.34,
  MAPEAMENTO_COMPLETO.md §4.17.

### 7.18 Décima sexta rodada (2026-12-04) — 9 workers do pipeline offline, produtora de fundo, divisor do FaceTrack, sinal de parada, Initialize e flags de modo

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA16.md`,
`BROADCAST_ANALISE.md` §10.35, `MAPEAMENTO_COMPLETO.md` §4.18.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** Pipeline offline `[MDFLIO]` agora mapeado por
  inteiro (workers, Initialize, construtor, mux, sinal de parada,
  cadeia de anéis).
- **Ghidra runs CoreR16 / CoreR16b / CoreR16c (todos EXIT=0):
  5.815 + 3.769 + 464 linhas, projetos `ghidra_proj31/32/33`.**
  9 workers com nome de thread no próprio código: `processPCMAudio`
  (`d2eb0`), `decodeAudio` (`c7510`, MFT, renegociação máx. 4x),
  `processAudioFrames` (`d2b40`), `encodeAudioPCM` (`cc710`,
  timestamp, anel `+0xa20`), `encodeAudio` (`cac10`, AAC via MFT),
  `decodeVideo` (`c8a80`, CUDA/NVDEC), `processVideoFrames`
  (`d34a0`, callback `+0x50` ou `receiveVideoPacket`),
  `encodeVideo` (`ccc40`, CUDA/NVENC, rotação com scratch),
  `mux` (`d0060`, SinkWriter em `+0x20`, sempre nasce). Cadeia:
  demux → filas → encode → mux; todos saem com `+0xb18 != 0`.
- **Produtora de fundo:** `0x18012b050` é um thunk de 9 bytes
  (`→ FUN_18012d180`, BG Start Streaming, rodada 14); vizinho
  `0x18012b060` é o par do FG. Trampolim `FUN_180016610`
  (`função(arg)` + `_Cnd_do_broadcast_at_thread_exit()` + free).
  `FUN_18012ade0` = move de 24 bytes.
- **Divisor `+0x850` do FaceTrack — fórmula exata:**
  `(clamp(x, 0, 100) + 100) × 0,01`, [1.0, 2.0], inicial 1.0f;
  escala `+0x848` por limiares 1.42/1.76/2.5 (bucket 3
  inalcançável); mesma função aplica a força (`-1` → 0.5
  padrão, senão clamp [0, 1] → `+0x704` + `"Strength"` no efeito).
- **Sinal de parada `FUN_1800d6080`:** `+0xb18 = 1` atômico +
  broadcast em 14 condvars; 7 call sites.
- **Initialize `FUN_1800c2880` + construtor `FUN_1800be390`:**
  `+0x154` pela extensão (`.mp4`→0, `.m4a`/`.m4v`/`.wav`→1,
  `.mp3`→2, outra→3 = erro −10006); `+0x148` 1=passthrough /
  2=decode; `+0x14c` 2=decode+re-encode; `+0x151` 0=re-encode puro
  / 1=efeitos ligados; AV1 → HEVC. `FUN_1800d4550` = cleanup.
  `receiveVideoPacket` (primeiro erro −9112) e
  `receiveAudioPacket` (gap-fill, máx. 8).
- **CORREÇÃO da rodada 15:** `+0x0` = entrada, `+0x20` = saída
  do pipeline offline (a 15 inverteu). Erros −91xx: −9102,
  −9103, −9104, −9107, −9109, −9110, −9111, −9112; −10006;
  −7512/−7600.
- **Novos itens p/ v0.4 (§7.3 itens 17–19):** sinal de parada
  global (flag atômica + broadcast em todas as filas); divisor
  do recorte 1.0–2.0 com limiares 1.42/1.76; passthrough vs
  re-encode pelo codec da fonte vs do container.
- **Faltam para a rodada 17:** nuance da classe 1 de saída
  (`.m4a`/`.m4v` passam mesmo pelo empacotador PCM?); nomes dos
  codecs de áudio 0..3; `FUN_180023170`; `encodeVideo` e
  `decodeVideo` por inteiro (já descompilados, não lidos);
  quem chama `FUN_1800bbce0` (entrada do File Processor).
  OTA offline só com decisão do Tonny.

### 7.19 Décima sétima rodada (2026-12-04) — mux, encodeVideo/decodeVideo, codecs de áudio, entrada do File Processor, sonda e probe

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA17.md`,
`BROADCAST_ANALISE.md` §10.36, `MAPEAMENTO_COMPLETO.md` §4.19.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** A rodada 17 fechou o File Processor, não o
  modelo dos olhos.
- **Ghidra runs CoreR17 / CoreR17b (todos EXIT=0): 530 + 1.648
  linhas, projetos `ghidra_proj34/35`.** Reutilizado o descompilado
  da rodada 16 para `mux`, `encodeVideo` e `decodeVideo`.
- **`mux` (`FUN_1800d0060`) por inteiro:** SinkWriter com a URL =
  arquivo de saída `+0x20` (falha → −9111); dreno intercalado por
  PTS (anéis +0xa20 áudio / +0xa48 vídeo, menor timestamp +0x18
  primeiro; stream 0 = áudio, 1 = vídeo); Finalize → `+0xb28` = nº
  de amostras de vídeo, `+0x3df` = 1. **Nuance da classe 1 FECHADA:
  o `mux` não distingue `.m4a`/`.m4v` de `.wav`** — só testa
  `+0x154 == 1` → PCM (`{00000001-...}`, 16 bits); caminho AAC usa
  `{00001610-...}`, espera a flag `+0x588`, copia o blob
  `+0x4d0..+0x4d8` para `MF_MT_USER_DATA`, profile level 0x29 = 41
  (AAC LC).
- **`decodeVideo` (`c8a80`) por inteiro:** NVDEC, codec 0→4 (H264),
  1→8 (HEVC), 2→0xb (11, AV1), outro→0xc (12); anel de pacotes do
  demux `+0x268..+0x280`; fim põe `+0x3da = 1` + broadcast +0x7a0.
  `+0x490` = fonte de vídeo do demux; `+0x3e0` = par de áudio.
- **`encodeVideo` (`ccc40`) por inteiro:** GUIDs NVENC por VA —
  0 → H264 `{6BC82762-...}`, 1 → HEVC `{790CDC88-...}`, 2 → AV1
  `{0A352289-...}`; **preset `NV_ENC_PRESET_P4_GUID`
  `{90A7B826-DF06-4862-B9D2-CD6D73A08681}`** — P4 = "Medium /
  Balanced (recommended)"; `+0x4b8` = altura, `+0x4bc` = largura;
  rotação com scratch `+0x4b0 × +0x4ac × 4` (`+0x4ac` = largura,
  `+0x4b0` = altura), ângulo = `360 − +0x4a0` (contra-rotação);
  sequence header AV1 RECONSTRUÍDO (parseia OBUs, extrai com
  `c3900`, reconstrói com `bdb30`, publica com `c0770` em
  `+0x590..+0x598` + flag `+0x640`); duração do quadro =
  `+0x4c4×10^7/+0x4c0` (`+0x4c0` = fps num, `+0x4c4` = fps den);
  pacotes de 0x28 bytes para o anel +0xa48 via `d38c0` (AV1 via
  `c17f0`, que descarta OBUs de sequence header e temporal
  delimiter).
- **`Initialize` conferido no assembly:** os offsets reais são
  `+0x148/+0x150/+0x14c/+0x151/+0xf8/+0x40` — a tabela da rodada 16
  está certa, só a transcrição do Ghidra estava errada (aviso "Type
  propagation not settling"). **Correção: o 2º argumento de
  `FUN_1800cfbd0` é `+0x88` (classe do container de entrada), não
  `+0x154`.**
- **Codecs de áudio 0..3 — RESOLVIDOS: 0 = AAC** (`{00001610-...}`),
  **1 = MP3** (`{00000055-...}`), **2 = PCM** (`{00000001-...}`),
  **3 = Opus** (`{0000704F-...}`), **4 = IEEE Float**
  (`{00000003-...}`), outro → −1. Float nunca passa direto.
- **`FUN_180023170` = destrutor de `std::vector`** (elementos de
  0x2c0 = 704 bytes); destrói a fonte de fundo antiga antes do move
  para o slot `+0x888`.
- **`FUN_1800ba210` = `NvMxnCltMediaFileIO_CreateHandle`** (ponto de
  entrada exportado; portões: handle nulo → −4, params nulos → −41,
  info de saída nula → −41); **único chamador de `FUN_1800bbce0`
  em todo o Core: `0x1800ba36c`**. Quem chama o CreateHandle vive
  fora do Core (fronteira).
- **Sonda `FUN_1800c1a10`:** `+0x88` = classe do container de
  entrada; portões em ordem (extensão → streams → codec de vídeo
  → bit depth → tamanho do quadro → codec de áudio), cada um soma
  1 motivo em `+0xd8` via `FUN_1800c7420`; **vídeo só entra como
  .mp4 (classe 0) + H264 (codec 0)**; resolução 360p–4096, par.
- **Classe de entrada (`FUN_1800db810`): `.mp4`→0, `.m4a`→1,
  `.mp3`→2, `.wav`→3, outra→−1 — sem `.m4v` na entrada.**
- **Probe `FUN_1800c3bf0` + `extractStreamMetadata`
  (`FUN_1800dac30`):** arquivo existe/é arquivo/não está vazio →
  SourceReader → metadados; **MP4 fragmentado detectado por
  `FUN_1800dc8a0`** (retorna 2 → flag `+0x8e`); struct de vídeo
  (base `+0x90`): largura, altura, fps num/den, bitrate, PAR
  num/den, bit depth, rotação, codec; struct de áudio (base
  `+0xb8`): rate, canais, bits, bitrate_bps, codec; duração em
  `+0xd0`; motivos em `+0xd8`/`+0xdc..` (máx. 6, sem duplicar).
- **Correção de GUIDs:** `MF_MT_FRAME_RATE` = `{C459A2E8-...}`
  (dd08) e `MF_MT_PIXEL_ASPECT_RATIO` = `{C6376A1E-...}` (dd18) —
  a rodada 17 tinha invertido os dois no relatório antes de
  corrigir. Chave `{D7388766-...}` (blob de 16 bytes, `MFVideoArea`)
  — identidade exata não confirmada, candidato
  `MF_MT_MINIMUM_DISPLAY_APERTURE`.
- **Novos itens p/ v0.4 (§7.3 itens 20–22):** preset P4 +
  contra-rotação (360° − ângulo) antes de codificar; validar a fonte
  com portões em ordem contando todos os motivos de rejeição; probe
  da fonte antes de tudo, com a distinção MP4 fragmentado vs normal.
- **Faltam para a rodada 18:** quem cria `+0x3e0`/`+0x490`; campos
  de encode `+0x4c0`/`+0x4c4`/`+0x498`/`+0x49c`/`+0x4b8`/`+0x4bc`/
  `+0x4b4`/`+0x4c8` e a ligação da rotação `+0x124` → `+0x4a0`;
  elemento de 0x2c0 do vetor; `FUN_1800dc8a0`; chave
  `{D7388766-...}`; helpers NVDEC/NVENC. OTA offline só com decisão
  do Tonny.

### 7.20 Décima oitava rodada (2026-12-04) — demux, campos de encode, `run`, andador de boxes, chave de aperture, helpers NVDEC/NVENC, `BackgroundSourceSwap` e `NodeGraphRetention`

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA18.md`,
`BROADCAST_ANALISE.md` §10.37, `MAPEAMENTO_COMPLETO.md` §4.20.

- **Contagem dos 8 originais: sem mudança (3 resolvidos — 1, 5 e 7;
  5 parciais — 2, 3, 4, 6 e 8; 0 desconhecidos).** A rodada 18
  fechou o File Processor de ponta a ponta, não o modelo dos olhos.
- **Ghidra runs CoreR18 / CoreR18b (todos EXIT=0): 1.793 + 2.074
  linhas, projetos `ghidra_proj36/37`.**
- **Demux (`FUN_1800c92f0`) por inteiro:** `MFStartup(0x20070, 0)`
  (falha → −9107) → `MFCreateSourceReaderFromURL` (falha → −10002)
  → `GetNativeMediaType` → clones em `+0x3e0` (áudio) e `+0x490`
  (vídeo — **correção: é um `IMFMediaType` clonado, não o objeto
  demuxer**); `output_fps_multiplier` (`+0x68`, 1–4); força PCM16
  no re-encode p/ PCM/Opus; estimativas `+0xa18`/`+0xa10`.
- **Campos de encode (demux, só em re-encode):** `+0x498`/`+0x49c`
  = fonte; `+0x4b8`/`+0x4bc` = saída (**correção da 17: `+0x4b8`
  é largura, `+0x4bc` é altura**); `+0x4a0` = rotação (`+0x124`);
  `+0x4b4` = 1 com efeitos e rotação; `+0x4c0`/`+0x4c4` = fps
  (fonte × multiplicador); `+0x4c8` = bitrate (fonte escalado pela
  razão de áreas, teto 60 Mbps; senão 0,1 bpp, piso 1 Mbps).
- **`run` (`FUN_1800d5120`) por inteiro:** 7 threads + demux
  síncrono; erro `+0xb1c` (primeiro vence).
- **MP4 fragmentado (`FUN_1800dc8a0`):** `moov` com `mvex` +
  `moof` = fragmentado (2); máx. 1024 boxes.
- **Chave `{D7388766-...}` RESOLVIDA: `MF_MT_MINIMUM_DISPLAY_APERTURE`.**
- **Helpers NVDEC/NVENC:** `NvDecoder::Decode`, construtor
  (abre `sei_message.txt` com o flag SEI), destrutor;
  `NvEncoderCuda`, `CreateDefaultEncoderParams` (ramos H264/HEVC/
  AV1), `GetSequenceParams`, `CopyToDeviceFrame`. Repositório
  interno: `maxine-thin-client`, lib `mediafile_io`.
- **Elemento de 0x2c0 bytes = bloco de parâmetros de um nó do
  grafo:** `+0x888` = cópia retida (`NodeGraphRetention`),
  `+0x290` = preparo; `BackgroundSourceSwap` (primeiro quadro do
  fundo); `update params` (reconciliação incremental; completa via
  `12f330` só se parado ou se falhar). Mapa campo a campo continua
  desconhecido.
- **`receiveVideoPacket` (`FUN_1800d4380`):** backpressure 16
  pacotes, erro **−9112**. **Correção:** as escritas
  `+0x4b4=0`/`+0x4c0=30`/`+0x4c4=1` são do cleanup
  `FUN_1800d4550`, não do `d4380`.
- **Novos itens p/ v0.4 (23–26 no §7.3):** clones dos tipos
  nativos + PCM16; bitrate alvo; MP4 fragmentado +
  `MF_MT_MINIMUM_DISPLAY_APERTURE`; parâmetros retidos +
  backpressure de 16 pacotes + erro −9112.
- **Abertos para a 19:** `FUN_18012f330` e `FUN_180129510`; quem
  escreve `+0x11f8`/`+0x11f0`/`+0x11f4` no `NvEncoder`; callbacks
  NVDEC e helpers de plano; `FUN_1800d4550` por inteiro;
  `FUN_18012b070` e `FUN_180115590`. OTA offline só com decisão
  do Tonny.

### 7.21 Décima nona rodada (2026-12-04) — reconciliação completa e incremental por dentro, quem escreve os campos do `NvEncoder`, callbacks NVDEC por inteiro, helpers de plano, cleanup e PushVideoFrame

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA19.md`,
`BROADCAST_ANALISE.md` §10.38, `MAPEAMENTO_COMPLETO.md` §4.21.

- **Contagem dos 8 originais: sem mudança (3 resolvidos — 1, 5 e 7;
  5 parciais — 2, 3, 4, 6 e 8; 0 desconhecidos).**
- **Ghidra runs CoreR19 / CoreR19b (todos EXIT=0): 1.680 + 1.618
  linhas, projetos `ghidra_proj38/39`.**
- **Reconciliação completa (`FUN_18012f330`) e incremental
  (`FUN_180129510`) por inteiro:** portão frame generation
  (−7382), flag `+0x101`, para/sobe thread BG, aplica no nó via
  `FUN_180128fb0`, objeto 0xd0 bytes em `+0x8a0` (thread
  `FUN_180016820`); incremental com portões
  "basic-not-initialized"/"null-node-manager" (retorno 2), hash
  FNV-1a, preset ausente → retorno 2. Retornos: 0/2/status.
- **Quem escreve `+0x11f8`/`+0x11f0`/`+0x11f4` RESOLVIDO:**
  construtor base `FUN_1800e3640`; encoder sempre ARGB, delay 3,
  NVENC API 13; `FUN_1800c4a10` = sonda `QuerySupportedVideoCodecs`.
  **Correções da 18 (anotadas no trecho antigo):** `+0x10` =
  `m_hEncoder` (tabela `m_nvenc` em `+0xa10`); `+0x58` =
  `nvEncGetEncodeCaps` (`capsToQuery` = 30).
- **Callbacks NVDEC por inteiro:** 4 thunks; `HandleVideoSequence`
  (formatos 0–5 = NV12/P016/YUV444/YUV444_16Bit/NV16/P216,
  nº de planos de croma (1 para 420/422, 2 para 444)
  **[correção da rodada 21 — o rótulo antigo "deinterlace
  Bob/Adaptive" estava errado; ver §3.3.2 do relatório da
  21]**); `HandlePictureDecode` (espera de
  reconfiguração até 1000 ms, display imediato); `HandlePictureDisplay`
  (despejo SEI, `cuvidMapVideoFrame64`, 2–3 cópias); `GetOperatingPoint`
  (só AV1). **5 helpers de plano por inteiro** (NV16/P210
  confirmados, U8 fora dos switches).
- **Cleanup (`FUN_1800d4550`) por inteiro:** retorna o antigo
  `+0xa18`, preserva config/metadados. **PushVideoFrame por
  inteiro:** 2 camadas, reconstrução a partir dos retidos, log de
  descarte 1/1000. **Classe do grafo = `NodeGraphRetention`.**
- **Novos itens p/ v0.4 (27–31 no §7.3):** encoder sempre ARGB;
  push com 2 camadas + reconstrução + log 1/1000; incremental como
  caminho normal; display imediato + espera de reconfiguração +
  helpers de plano; reset que preserva config e devolve o total de
  quadros.
- **Abertos para a 20:** `FUN_1800dfa50` (handler SEI) e o alvo do
  1º slot da vtable do `NvDecoder`; `FUN_1800e23b0`
  (reconfiguração do decoder); `FUN_18012caa0` (push normal);
  `FUN_180128fb0`; `FUN_1800c4a10` (resto); `PushVideoFrameOffline`;
  `FUN_18012de20`/`FUN_18012df60` e o objeto 0xd0 bytes em
  `+0x8a0`; enum `NV_ENC_CAPS` valor 30; tipos SEI 136/137/144/
  147; o 2 em `uReserved1[0]`; dwords AV1 em +0x40/+0x44; mapa
  completo do bloco 0x2c0. OTA offline só com decisão do Tonny.

### 7.22 Vigésima rodada (2026-12-04) — handler SEI, reconfiguração do decoder, push normal, aplicar-no-nó, sonda H264-somente, pipeline offline, parar/notificar, objeto de ociosidade e enums conferidos

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA20.md`,
`BROADCAST_ANALISE.md` §10.39, `MAPEAMENTO_COMPLETO.md` §4.22.

- **Ghidra run CoreR20 (EXIT=0): 13 funções, 1.529 linhas, projeto
  `ghidra_proj40`.**
- **Handler SEI (`FUN_1800dfa50`) por inteiro** — 2 slots por
  quadro × 32 quadros, sem interpretar tipos. **1º slot da vtable
  do `NvDecoder` RESOLVIDO** (`0x1800e0f60` =
  `HandleVideoSequence`, vtable de um único slot). Os 4 callbacks
  do parser estão todos resolvidos.
- **`ReconfigureDecoder` (`FUN_1800e23b0`) por inteiro** — portões
  de bit depth/croma/resolução, exceção VP9, retorno `+0x910`.
- **Push normal (`FUN_18012caa0`) por inteiro** — sem cópia do
  quadro, descritor com contador global + timestamp QPC, erro novo
  −7381. **Aplicar-no-nó (`FUN_180128fb0`) por inteiro** — a
  completa reconstrói a tabela do zero; eager load do frame-gen
  opcional.
- **Sonda `QuerySupportedVideoCodecs` por inteiro** — H264-somente
  (GUID `{6BC82762-4E63-4CA4-AA85-1E50F321F6BF}`), `hevc=0, av1=0`
  sempre. **Pipeline offline por inteiro** — falha de vídeo fatal,
  falha de áudio só desvia; telemetria de tempo por fase com QPC.
- **`12de20`/`12df60` por inteiro** — liberar buffers retidos,
  segunda thread do grafo, mapa novo do bloco 0x2c0 (ints +0x2a0/
  +0x2a4 do efeito 2). **Objeto 0xd0 bytes em `+0x8a0` RESOLVIDO
  como temporizador de ociosidade** (30 s, `"Timeout. Idling
  camera effects down to save resources"`).
- **`param_6` parcialmente resolvido** — campo de 8 bytes do
  descritor, atravessa sem ser lido. **Enums conferidos no header
  do SDK 13** — `NV_ENC_CAPS` 30 = `ASYNC_ENCODE_SUPPORT`; SEI
  136/137/144/147 resolvidos (144 com divergência de tamanho:
  DLL escreve 8, payload padrão é 4).
- **Correção à 19 (anotada no trecho antigo):** o 2 do parser não
  é `uReserved1[0]` — é o bit 1 do dword de flags no offset 20 do
  `CUVIDPARSERPARAMS`, e o flag `+0x90f` é sempre 0 nos dois call
  sites do construtor — a espera de reconfiguração é código morto
  nesta build. **Dwords AV1 em +0x40/+0x44 parcialmente
  resolvidos** — máximo corrido de largura/altura do stream AV1;
  a origem dos bytes no driver não foi confirmada.
- **Novos itens p/ v0.4 (32–33 no §7.3):** push sem cópia +
  contador global e timestamp QPC; completa reconstrói a tabela do
  zero; desvia sem efeitos, vídeo-fatal/áudio-não-fatal, telemetria
  por fase com QPC.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e 7),
  5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 21:** `FUN_180115300` (push offline real),
  `FUN_1800739e0` (caminho ao vivo do callback de mídia),
  `FUN_1800e5b30` (consulta por GUID da sonda),
  `FUN_1800df910`/`FUN_1800df960` (fator de altura de croma /
  nº de planos de croma por formato), `FUN_18012e600` (idle-down de fato),
  **[Correção da rodada 21:** o rótulo antigo "deinterlace por
  formato" estava errado — o `+0x38` é o nº de planos de croma
  (1 para 420/422, 2 para 444). Ver §3.3.2 do relatório da 21.]
  `FUN_1800558f0` (função da thread do objeto 0xd0),
  `FUN_180016610` (trampolim da thread BG), `FUN_180122370`/
  `FUN_180122eb0`/`FUN_180128450`/`FUN_1801286a0` (push/desmonta/
  sentinela da fila `+0x618`), `FUN_18007e120`/`FUN_18007d390`/
  `FUN_18007a670` (init vídeo/áudio offline), `FUN_1800739f0`
  (StartPipeline), `FUN_180126460`/`FUN_180125970`/`FUN_180125550`
  (init/finaliza/limpa do nó). Identificar: nome do invólucro
  `0x1800bc8e0`; sentido do bit 1 do flags dword do parser (offset
  20); conteúdo que o driver escreve em `raw_seqhdr_data[0..8]`
  para AV1; sentido exato do `param_6`; resto do mapa do bloco
  0x2c0; chaves dos mapas limpos pelo `d4550`. OTA offline só com
  decisão do Tonny.

### 7.23 Vigésima primeira rodada (2026-12-04) — push offline/ao vivo e `param_6`/`param_7`, fila ring buffer, threads FG/BG, sonda por GUID, croma, grafo de nós por inteiro e `ProcessMediaFile`

- **Push offline/ao vivo e `param_6`/`param_7` — RESOLVIDO:**
  `FUN_180115300` = guarda-NULL + tail-jump para o
  `PushVideoFrame` (o push offline não tem corpo próprio);
  `FUN_1800739e0` = thunk puro para o `FUN_1800baae0`
  (`NvMxnCltMediaFileIO_ReceiveVideoPacket`: handle NULL → −4,
  senão `FUN_1800bca30()`); `FUN_180122370` = guarda da fila
  (`*(grafo+0x408) == 0` → 34) + repasse ao `FUN_180132ec0`. O
  `PushVideoFrame` tem **7 parâmetros, não 6**: `param_6` =
  ponteiro de função (callback), copiado para o descritor
  (`desc+0x38`), nunca chamado nem lido — sempre NULL nos
  chamadores observados, sentido fino sem confirmação;
  `param_7` = "input layer" (0 = vídeo normal, 1 = fundo, outro
  → −40). Log `"Queue is not created. Not pushing the frame."`
  **1 vez a cada 1000 tentativas**; **cada quadro de vídeo
  reinicia o temporizador de ociosidade de 30 s**
  (`FUN_180114280(grafo+0x8a0)`).
- **Fila ring buffer (`QueueManager::Push`, `FUN_180132ec0`) —
  RESOLVIDO:** slots de 0x50 bytes; cheia + flag 0 →
  **descarta o mais antigo** (log `"Dropping frame: "`); cheia
  + flag 1 → **espera bloqueante com timeout de 300 ms**
  (timeout → log `"Localprocessing frame push timeout
  occurred."`, retorno 5); conversão **BGRA→BGR** no push via
  `FUN_18011d9d0(desc+0x30, slot+0x30, 1.0f, 0)` (falha →
  retorno 20). Descritor de quadro (0x50 bytes): `+0x00` =
  {0, tipo 3}, `+0x08` = {altura, largura}, `+0x30` = ponteiro
  do objeto de memória CPU, `+0x38` = `param_6`, `+0x40` =
  contador sequencial global, `+0x48` = timestamp QPC em ns.
- **Ociosidade e threads — RESOLVIDO:** `FUN_18012e600` =
  desligar por ociosidade = reconcilia o grafo com lista vazia
  em modo override; `FUN_180114280` = reiniciar o temporizador
  — CONFIRMADO (grava QPC em ns em `obj+0xc8`);
  `FUN_180016610` = trampolim da thread BG — CONFIRMADO (struct
  16 bytes; `LAB_18012b060` → `FUN_18012d360(grafo)`,
  `LAB_18012b050` → `FUN_18012d180(grafo)`).
  `FUN_18012d360` = thread **FG** (fila `+0x3b8`): pop,
  catch-up de BG com fórmula e abandono após 99 falhas (log
  `"BG pull stalled: ..."`), post-process-execute/transfer,
  entrega via callback `+0x128`. `FUN_18012d180` = thread
  **BG** (fila `+0x618`): pop com `+0x3a8 == 0` é o
  sentinela/EOS — a thread sai.
- **Sonda por GUID (`FUN_1800e5b30`) — RESOLVIDO:** wrapper do
  `nvEncGetEncodeCaps` (`NV_ENC_CAPS_PARAM` com `version =
  0x7001000d`); no call site da sonda, `capsToQuery = 0x10 = 16
  = NV_ENC_CAPS_WIDTH_MAX` — pergunta a largura máxima para o
  H264, `h264 = (maxWidth > 0)`. Não é consulta de preset.
- **Croma — RESOLVIDO, com CORREÇÃO à 20:**
  `FUN_1800df910` = fator de altura de croma (1.0f para 444/422,
  0.5f para 420); `FUN_1800df960` = nº de planos de croma (2
  para 444, 1 no resto). **O `+0x38` do decoder NÃO é
  "deinterlace" — é o nº de planos de croma** (prova: o
  `e00d0` usa o `+0x38` como multiplicador da altura de croma;
  o `HandleVideoSequence` escreve 1 por padrão, 2 só para os
  formatos 2 e 3 — os valores coincidiam com o enum
  `cudaVideoDeinterlaceMode` e geraram o palpite errado).
  Formatos de saída em `decoder+0x4c`: 420 → 0/1, 444 → 2/3,
  422 → 4/5.
- **Grafo de nós por inteiro — RESOLVIDO:** `FUN_180122eb0` =
  desmontar/limpar o nó (junta a thread do nó — a terceira
  thread do grafo —, destrói fila, node manager, pipeline e
  interpolador de frame-gen); `FUN_180126460` = inicializar o
  grafo (dispatch por id: 22 = no-effect, resto desconhecido =
  **erro fatal 2**; três modos fresh/incremental/
  resolution-retarget; pós-processo VSR com presets por nome —
  `"VideoSuperRes"` → 21, `"GreenScreen"` → 0, Vignette → 17);
  `FUN_180125970` = ativar o frame-gen (**lazy load**: se a
  superfície não existe, `"first frame will load"`; configura
  com `fgxMultiplier` em `+0xe4` e 2º parâmetro em `+0xe8`).
- **`ProcessMediaFile` (`FUN_180039f20`, 11.236 bytes) —
  RESOLVIDO por inteiro:** portões de entrada (−41, −10001,
  −9106 para já-em-andamento); junta a thread do run anterior;
  loop por efeito (entrada de 0x18 bytes; nome via
  `FUN_18002a840`); switch por id de ENTRADA: 1/2/3 =
  background, 4 = face zoom, **5 = VSR (portão de GPU,
  capability 20; se 0 → `"requires Amepere or newer"` — typo no
  binário — −7388)**, 12/18 = relight, **15 = strength +
  faceTracking (candidato ao contato visual — NÃO confirmado)**,
  **20 = frame-gen (portão de GPU, capability 21; se 0 →
  `"requires Ada or newer"`, −7387)**; áudio MicDenoise/
  MicEchocan/MicStudiovoice; `CreatePipeline` (handle em
  `+0xf568`); **passthrough do pipeline ao vivo** para o run
  offline; **modelo + StartPipeline numa background thread**.
  O `"king"` é a cauda da string `"faceTracking"`, não nome de
  parâmetro. **CORREÇÃO da 22, anotada aqui: o efeito 15 NÃO é
  o contato visual — é a vinheta (`CamVignette`); os olhos são
  o id 8 (`CamEyecontact`).** **CUIDADO:** `39f20` e `126460`
  usam `__chkstk` — offsets do bloco derivados da pilha do
  Ghidra não são confiáveis.
- **Tensão 5 vs 21 (VSR) — RESOLVIDA: três numerações.** Id de
  ENTRADA 5 = `CamSuperres`; nó 5 = o nó de pós-processo, que
  vem do id de entrada 7 (`CamEffect7`, sem nome próprio);
  preset 21 = o id na lista de presets do pós-processo. A
  conversão vive no `FUN_180123c50` (descompilado na 22), que
  pula o id 5 — o VSR não vira nó, é só pós-processo.
  GreenScreen (0) e Vignette (17) têm o mesmo id nas duas.
  **CORREÇÃO da 22, anotada aqui: não são duas numerações —
  são três (a redação da 21 está corrigida).**
- **Invólucro `0x1800bc8e0` — PAPEL RESOLVIDO, NOME
  IRRESOLVÍVEL PELO EXECUTÁVEL:** três adaptadores de ABI em
  cascata (`73920` → `ba820` → `bc8e0` → `c4a10`) para o mesmo
  `QuerySupportedVideoCodecs`; 38 exports só por ordinal, sem
  name table.
- **Empurradores de fundo — RESOLVIDO:** `FUN_18002bf70` (só
  se `+0xf572 == 0`) e `FUN_18002bff0` empurram como camada de
  FUNDO (`param_7 = 1`); `FUN_180079e80` = push offline com
  checagem (senão −7379); `FUN_180039690` = callback de
  EOS/falha do processador offline de vídeo (status 5 e 18 =
  fim de stream); `FUN_180073930` = invólucro do StartPipeline.
- **Mapas do `d4550` — PARCIALMENTE RESOLVIDO:** 7 mapas por
  swap-com-vazio; layout `{+0x08 = buckets, +0x10 = nº de
  buckets, +0x18 = size/seed, +0x20 = nº de elementos}`; mapa
  `+0x148`/`+0x160` consultado por chave int (id de efeito);
  chaves dos outros 5 mapas não identificadas.
- **Bloco 0x2c0 (atualizado):** `+0x00` = id, `+0x08` =
  enabled, `+0x2b8` = multiplier do frame-gen (default 2, ≤4),
  `+0x2bc` = modelType do frame-gen (default 1, >2 → 1); ids
  (entrada): 1 = `CamBkgblur`, 2 = `CamBkgreplace`, 3 =
  `CamBkgremoval`, 4 = `CamAutoframe`, 5 = `CamSuperres`, 6 =
  `CamDenoise`, **8 = `CamEyecontact`**, 12 = `CamRelighting`,
  15 = `CamVignette`, 18 = `CamVirtualdesklight`, 20 =
  `CamFrameGen`; nós internos: 0 = GreenScreen, 1 = autoframe,
  2/13 = fundo, 5 = VSR (do id 7), 6 = denoise/superres,
  **7 = olhos**, 17 = Vignette, 19 = desk light, 21 = VSR
  (preset), 22 = no-effect. **CORREÇÃO da 22, anotada aqui: o
  efeito 15 é a vinheta, não os olhos; o id 6 é o denoise; os
  olhos são o id 8 (nó 7).**
- **Novos itens p/ v0.4 (§7.3 itens 34–36):** fila ring buffer
  com descarte-mais-antigo vs espera de 300 ms e conversão
  BGRA→BGR no push; reinício do temporizador de ociosidade a
  cada quadro + desligamento por reconciliação com lista vazia
  em modo override; lazy load do frame-gen, erro fatal 2 para
  efeito desconhecido, log de "Queue is not created" 1 vez a
  cada 1000.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 22:** `FUN_1800bca30`, `FUN_1800ba830`,
  `FUN_180123c50`, `FUN_1801286a0`, `FUN_180128420`,
  `FUN_18002a840` + mapa id→nome (nome do efeito 15 e dos ids
  6/7/13/19); call sites do `FUN_180114280`; 2º parâmetro fgx
  em `nó+0xe8`; chaves dos 5 mapas restantes; resto do mapa do
  bloco 0x2c0; sentido fino do `param_6`. OTA offline só com
  decisão do Tonny.
  **Todos resolvidos na 22 (§7.24), exceto: chaves dos 5–6
  mapas restantes do `d4550`, resto do mapa do bloco 0x2c0 e o
  sentido fino do `param_6` (segue aberto).**

### 7.24 Vigésima segunda rodada (2026-12-04) — o tradutor de ids e a tabela id→nome (os olhos são o id 8), o corpo ao vivo por inteiro, o pop com pacing e latência, o áudio e o frame-gen

- **A tabela id→nome (`FUN_18002a840`) — RESOLVIDO — o maior
  achado da rodada:** um `switch` puro que preenche uma
  `std::string` com o nome do efeito — **não há mapa**: o
  `local_728` do `39f20` é a string de saída desta função (a
  pista da 21, "descobrir onde o mapa é populado", estava
  errada). Ids 1..20 por jump table (`0x18002ab10`); id 0 e
  id > 20 → default `"CamEffect"` + nº decimal (via
  `FUN_180055d30`, conversão int→string com a mágica
  `0xcccccccd`, + `FUN_180013570`). Tabela: 1 =
  `CamBkgblur` (lido do `.rdata` em `0x18022bbf8`), 2 =
  `CamBkgreplace`, 3 = `CamBkgremoval`, 4 = `CamAutoframe`,
  5 = `CamSuperres`, 6 = `CamDenoise`, **8 =
  `CamEyecontact`**, 12 = `CamRelighting`, 15 =
  `CamVignette`, 18 = `CamVirtualdesklight`, 20 =
  `CamFrameGen`; 0, 7, 9, 10, 11, 13, 14, 16, 17, 19, 21+ =
  `CamEffect<N>`. **CORREÇÃO à 21: o efeito 15 NÃO é o
  contato visual — é a vinheta (`CamVignette`); os params
  "strength + faceTracking" do case 15 do `39f20` são os da
  vinheta. Os olhos são o id 8 de entrada.**
- **O tradutor (`FUN_180123c50`) — RESOLVIDO:** itera o mapa
  de efeitos de entrada em `+0x148`/`+0x160` e insere cada
  bloco 0x2c0 na tabela de presets em `+0x60` via
  `FUN_1801209d0` (o `insert` do `unordered_map<int, Bloco>`:
  FNV-1a da chave de 4 bytes, nó de 0x2d0 bytes, chave em
  `+0x10`, valor em `+0x18`). Tabela de tradução (jump table
  `0x180124b98`, conferida no DLL — o Ghidra fundiu os cases
  5 e 6): 0 → 22; 1 → 0, depois 2; 2 → 0, depois 13; 3 → 0;
  4 → 1; **5 → nada (pulado — o VSR não vira nó, é só
  pós-processo)**; 6 → 6; 7 → 5; **8 → 7 (os olhos viram o nó
  7, na 1ª categoria do dispatch do `126460`)**; 15 → 17 (só
  se `!bVar9`); 18 → 19; 20 → frame-gen (só flags, sem nó);
  9, 10, 11, 12, 13, 14, 16, 17, 19 → `"Invalid Effect in
  JSON"` + erro fatal 6. Preâmbulo: procura os ids 5 e 3 no
  mapa e a chave 15 na tabela de slots; se 5 e 3 existem e
  estão habilitados e a chave 15 existe → `bVar9 = true` e a
  vinheta (nó 17) NÃO é inserida (o porquê não está no
  executável). **Tensão 5 vs 21, fechamento final — são três
  numerações:** entrada/API 5 = `CamSuperres`; nó 5 = o nó de
  pós-processo, que vem do id de entrada 7 (`CamEffect7`, sem
  nome próprio); preset 21 = o id na lista de presets do
  pós-processo. O id 12 (`CamRelighting`) é rejeitado na
  conversão ao vivo (erro 6) mas aceito offline.
- **O corpo ao vivo por inteiro — RESOLVIDO:**
  `FUN_1800ba830` = `NvMxnCltMediaFileIO_Initialize` (NULL →
  −41; aloca o objeto de 0x130 bytes, construtor
  `FUN_1800bb5b0`, loga `"NvMxnCltMediaFileIO_Initialize
  successful"`, retorno 0). `FUN_1800bca30` = invólucro de
  posse/liberação em volta de `FUN_1800d4380`: resolve o
  handle de 64 bits para a sessão via `FUN_1800bd0d0`
  (busca num `unordered_map<uint64, shared_ptr<Sessão>>` com
  **hash FNV-1a de 64 bits** — basis
  `0xcbf29ce484222325`, primo `0x100000001b3` — chave em
  nó+0x10, valor em nó+0x18; não achou → −4) e solta o
  `shared_ptr` no fim. `FUN_1800d4380` = `receiveVideoPacket`:
  data/size nulos → log, `*(+0xb1c) = −9112` e
  `FUN_1800d6080` (strip down); senão trava `+0x920` e
  **espera enquanto a fila em `+0x918` tiver > 15 pacotes
  (backpressure: no máximo 16)**, empurra `{data, data+size}`
  na fila em `+0x8f8` (`FUN_1800bdec0`), `+0xa00++`,
  broadcast em `+0x970`; se já houve erro → `"Pipeline
  already errored out. Dropping video packet."`.
- **O pop (`FUN_1801286a0`) — RESOLVIDO:** tira o quadro via
  `FUN_1801322e0(queueMgr, 300, &desc)`; queue manager nulo →
  0x22; node manager nulo → `"Error running node graph"`,
  0x10; roda o grafo via `FUN_180144520` (itera a árvore
  ordenada em `manager+0xf8`, busca cada nó na hash map por id
  e chama `FUN_1801478c0`; falha → `"Could not process node
  graphs"`). **Medidor de latência com o código exato:** ring
  buffer de doubles (`+0x218`/`+0x220`, soma em `+0x238`),
  média / nº de amostras, fps via `FUN_180122200` (razão
  num/den em `+0x198`/`+0x19c`), orçamento = `1000.0/fps`,
  **limiar = orçamento × 1.1** (o double `1.1` em
  `0x180245be0`); se a média passa e já passou > 60 s desde a **(C94 (40): ERRADO — > 120 s)**
  última notificação (`+0x248`), chama o callback em `+0x240`
  com o **evento 25** (`"video-effects-quality-drop-lowend-GPU"`,
  37 chars) e loga `"Sending high effect latency notification
  (VIDEO, event 25) | average frame latency = X ms exceeds
  threshold Y ms (frame budget Z ms + 10%) | fps = W, window =
  N frames, frame = M"`. Fila vazia → log `"The frame queue is
  empty."` **1 vez a cada 100**. O dequeue (`FUN_1801322e0`)
  tem **pacing**: espera até 95% do intervalo do quadro
  (`(1000/fps − (1000/fps)×0,05) × 1.000.000 ns`, a constante
  `0.05` em `0x180247000`), **limitada a 50 ms** (log 1 vez a
  cada 300); se a geração da fila (`+0x76`) muda durante a
  espera → `"Queue pop interrupted by queue reset during
  pacing"` + retorno 5; **detecção de fora de ordem** (`"Out
  of order frame detected in QueueManager - Popped frame = X,
  Previously popped frame = Y"`); falha na cópia da imagem →
  `"Copy camera image failed | NvCV_Status=X ..."` 1 vez a
  cada 300, retorno 20; timeout → 5; vazio sem espera → 3.
- **Os 2 call sites do `FUN_180114280` — RESOLVIDO (os dois
  são do ÁUDIO):** `0x1801098e5` em `FUN_1801092a0` = a thread
  `Run()` do processador de áudio (loop enquanto `+0xd0 != 0`;
  dorme 10 ms em polling sem modelo; espera amostras no ring
  buffer em `+0xa0`; roda o modelo via `FUN_18010afa0` —
  falha → `"Audio Model Run is failing. Status: X"` 1 vez a
  cada 100 + passthrough; passthrough → `"Running in
  Passthrough mode"` 1 vez a cada 1000; profiling
  `"Audio-Buffer-Mic-Local"` (22 chars) se `+0x2c0 == 0` ou
  `"Audio-Buffer-Speaker-Local"` (26 chars) se `== 1`;
  relatório de estatísticas a cada ≥1500 ms via
  `FUN_180107f30`; log final `"Processing time X secs for Y
  secs audio (Z secs processing time per sec of audio) for
  model : <nome> on <mic|spkr> pipeline <...>"` + `"Run()
  thread Ended"`; lançada por `FUN_180110ce0`, que loga
  `"Setting best GPU index = ..."` e `"Function pointers
  already fetched."`). `0x18010b88e` em `FUN_18010b840` = o
  processador de um quadro de áudio (confere amostras/canais
  do modelo, senão −42; modelo ausente → `FUN_180113440` +
  passthrough `FUN_180108910`). Chamadores do `10b840`:
  `FUN_1800785d0` (`"DrainNvAfx: PushAudioFrame failed: "`) e
  `FUN_180078f80` (`"[CRMAIN] Audio effect failed."`, 2
  chamadas). **O temporizador de ociosidade de 30 s é
  reiniciado por cada quadro de vídeo, cada quadro de áudio e
  cada reconciliação** (4 call sites no total).
- **Frame-gen — RESOLVIDO:** `nó+0xe8` = **`fgxModelType`**
  (e `nó+0xe4` = `fgxMultiplier`): o case 20 do `123c50`
  escreve `+0xe4` de bloco+0x2b8 e `+0xe8` de bloco+0x2bc;
  o `152f70` limita multiplier a [2,4] (`pipeline+0x10c`) e
  modelType a >2 → 1 (`pipeline+0x110`), com 8 parâmetros no
  total (largura/altura → `+0x114`/`+0x118`, mais 3 campos do
  descritor de superfície → `+0x11c`/`+0x120`/`+0x124`;
  defaults lazy 0, 0, 7, 1, 0). `FUN_18014dd90` = a sonda de
  disponibilidade do frame-gen, **cacheada (só roda uma vez
  por processo**, double-checked locking em `DAT_1802c49a0`/
  `DAT_1802c49f0`; sucesso → `"Frame generation availability
  probe succeeded | elapsedMs=X"`; falha → `"... probe failed
  with NvCV status X"`); se ela falha, o `123c50` rejeita a
  combinação inteira (retorno 2) antes de mudar o modo de
  saída.
- **Mapas do `d4550` — PARCIALMENTE RESOLVIDO:** o mapa
  `+0x148`/`+0x160` é o mapa de efeitos de entrada, chave =
  id (numeração JSON), nós `{próximo @+0x00, ? @+0x08, id
  @+0x10, payload @+0x18}`; o construtor `FUN_1800be390`
  inicializa os 7 mapas vazios; `FUN_1800cc710` opera o
  `+0xa20` e `FUN_1800ccc40` o `+0xa48`. Chaves dos outros
  mapas seguem sem identificação.
  **CORREÇÃO da 23 (§7.25): `+0xa20` e `+0xa48` NÃO são
  mapas e não têm chaves** — são ring buffers circulares de
  pacotes com timestamp (áudio PCM e vídeo codificado), com
  o mesmo layout do ring `+0x8f8`; `cc710`/`ccc40` são as
  threads `encodeAudioPCM`/`encodeVideo` do processador de
  arquivo offline. Restam 3 mapas sem chave identificada
  (`+0x268`, `+0x730`, `+0x830`). **CORREÇÃO da 24
  (§7.26): os 3 também NÃO são mapas — são rings
  (`+0x260` ring de pacotes de vídeo do demux, `+0x728`
  ring de quadros decodificados, `+0x830` ring PCM);
  não resta nenhum mapa sem chave no `d4550` além do
  `+0x148`.**
- **Bloco 0x2c0 (atualizado):** `+0x00` = id, `+0x08` =
  enabled, **+0x2b8 = multiplier do frame-gen (uint, default
  2, ≤4), +0x2bc = modelType do frame-gen (uint, default 1,
  >2 → 1)** — provado nos dois sentidos (o `39f20` escreve,
  o `123c50` lê). Ids por nome (entrada): 1 = `CamBkgblur`,
  2 = `CamBkgreplace`, 3 = `CamBkgremoval`, 4 =
  `CamAutoframe`, 5 = `CamSuperres`, 6 = `CamDenoise`, **8 =
  `CamEyecontact`**, 12 = `CamRelighting`, 15 =
  `CamVignette`, 18 = `CamVirtualdesklight`, 20 =
  `CamFrameGen`; nós internos: 0 = GreenScreen, 1 =
  autoframe, 2/13 = nós de fundo, 5 = VSR (do id 7), 6 =
  denoise/superres, **7 = olhos**, 17 = Vignette, 19 = desk
  light, 21 = VSR (preset), 22 = no-effect.
- **Novos itens p/ v0.4 (§7.3 itens 37–39):** reinício do
  temporizador de ociosidade por cada quadro de vídeo, de
  áudio e cada reconciliação; medidor de latência com o código
  exato (média móvel, limiar 110%, aviso 1 vez por minuto, log
  detalhado); pacing no pop da fila (esperar até 95% do
  intervalo, clamp de 50 ms) + detecção de fora de ordem.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 23:** `FUN_1801478c0` (o processamento de
  um nó — onde o nó 7 dos olhos executa), `FUN_1800d6080`
  (strip down pipeline), `FUN_1800bdec0` (push na fila de
  pacotes ao vivo), `FUN_1800cc710`/`FUN_1800ccc40` (chaves
  dos mapas `+0xa20`/`+0xa48`); os campos `[3]`, `[4]` e o
  byte `+0x17` do descritor de superfície do frame-gen; a
  identidade fina do id de entrada 7 (`CamEffect7` → nó 5);
  quem preenche o mapa de efeitos `+0x148`/`+0x160`; o
  motivo da supressão da vinheta (`bVar9`); o id 12
  rejeitado ao vivo; sentido fino do `param_6`. OTA offline
  só com decisão do Tonny.

### 7.25 Vigésima terceira rodada (2026-12-04) — o processador de nó, o strip down, os rings de pacotes, o descritor do frame-gen, o id 7, o default 12, o reconcile e o commit

- **Processador de nó — RESOLVIDO:** `FUN_1801478c0` =
  "processar um nó do grafo" (1.708 bytes): copia o vetor de
  sub-nós para a pilha e itera a cópia; valida os bindings do
  pós-processo (mesmo nº de elementos, senão −1); por sub-nó,
  chama a **virtual no slot 6 da vtable (`*(subNó+0x30)`)**
  — é aí que o nó 7 dos olhos executa. **Não existe `147d60`
  como função separada.**
- **Bindings, segundo chamador e commit — RESOLVIDO:**
  `147700` (ligar os bindings, flag 0 = só ligar, flag != 0
  = converter com 1.0f); `144a90` (sem call site direto;
  modo `+0xf0`: 0 → nada, 1 → commit); `134830` (portões:
  `handle+0x1d0` e 3 superfícies resolvíveis; < 256 bindings:
  vazio → `1562f0`, não-vazio → `155db0`).
- **Strip down e push — RESOLVIDO:** `d6080` (flag `+0xb18`
  + broadcast em 14 condvars); `bdec0` = push no ring com
  CÓPIA do pacote (correção à 22: não é `push_back` de
  vetor) + grow `c62f0`/`c6110` + pop `d2a40`.
- **Encode — RESOLVIDO (CORREÇÃO à 22):** `cc710` =
  `encodeAudioPCM`, `ccc40` = `encodeVideo` (codec por
  `+0x40`, GUIDs NVENC confirmados, preset P4, rotação,
  OBU AV1); **`+0xa20`/`+0xa48` são rings de pacotes com
  timestamp, não mapas** (push `d38c0` com MOVE).
- **Descritor do frame-gen — RESOLVIDO (campos) e PARCIAL
  (preenchedor):** `NvCVImage`: pixelFormat default 7 BGRA,
  componentType default 1 U8, byte `+0x17` = `planar`
  (**CORREÇÃO da 26:** a 25 lia `reserved`; o `reserved`
  é `+0x1a`–`+0x1b`); portão "resolvível" + defaults
  (0, 0, 7, 1, 0); `125b70` singleton, `125b10` seletor
  (`+0x38`/`+0xb8`), `125970` eager load, `12d360` "FG
  Start Streaming", `125670`
  executor (não o preenchedor), `121fd0` reset do pipeline.
  Handle com 4 descritores espaçados de 0x40.
- **Id 7 e default 12 — RESOLVIDO (mecanismo):** case 7 =
  case 6 (só muda a chave, 7→nó 5); sem case 7 no `39f20`,
  sem nome no `2a840` — o motivo não está no executável.
  Default 12 do `126460` com frame-gen ligado e sem VSR de
  entrada (único produtor do nó 12).
- **Reconcile — RESOLVIDO:** `128fb0` (reconcile completo,
  preenche `+0x130` a partir do vetor), `129510` (update
  rápido, no lugar; falha → "requires full reconcile"),
  `122460` (retarget com portão; `+0x230 = fps × 5.0`); os
  3 modos com as strings exatas: fresh / incremental /
  resolution-retarget.
- **Entradas — RESOLVIDO:** `12f330` = `SetEffectCombinations`
  (sonda `14dd90`, thread `16610`, reconcile no `+0x3b8`,
  timer de ociosidade de 30 s + `114280`); `130100` =
  despachante "reter ou reconciliar"; `33a40` =
  **`InitLocalProcessorOffline` (nome confirmado)**;
  `7e120` (insere em `param_2+0x28`, id 2 via callback,
  `115520`); `7d390` (áudio L/R, 48000 Hz); `12b5b0` =
  `BackgroundSourceSwap` (default chave 2 em `+0xa8`,
  retarget em `+0x618`); `122eb0` teardown; `125550` limpar
  cache.
- **Mapa `+0x148` — SEM PRODUTOR após 5 runs:** nenhum
  caminho observado escreve nele. Próximos alvos: `20e70`,
  `1154a0`, `115520`, `76430`, `77b30`.
- **Novos itens p/ v0.4 (§7.3 itens 40–46):** cópia do vetor
  + validação de bindings + virtual no slot 6; superfície
  encadeada + conversão 1.0f; ring com cópia no push + grow
  com rotação; reter-no-lugar vs reconcile completo; retarget
  com portão + reset do pipeline; commit com portão; descritor
  com defaults lazy ("first frame will load").
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 24:** a vtable do sub-nó (`subNó+0x30`);
  `1562f0`/`155db0`; `146e10`; `125bf0`/`125690`/`134a10`;
  quem preenche o mapa `+0x148` (`20e70`, `1154a0`,
  `115520`, `76430`, `77b30`); os 3 mapas restantes; o papel
  fino do nó interno 12; o 4º argumento do `1209d0`; quem
  chama o `144a90`. OTA offline só com decisão do Tonny.

### 7.26 Vigésima quarta rodada (2026-12-04) — os destinos do commit, o check global, o construtor fresh, o inicializador de nó, o finalizador, o inicializador de sub-nó e a vtable do sub-nó

- **Destinos do commit — RESOLVIDOS:** `1562f0` (bindings
  vazio = cópia direta, portões de formato, erro −9) e
  `155db0` (bindings não-vazio: 1º válido copia via
  `1573d0` se modo == 2 ou `157230` se modo == 7; nenhum
  → −7). A struct em `nó+0x110` é `{modo, bindings}`.
  **Check global — RESOLVIDO:** `146e10` = "nó PP existe e
  tem sub-nós". **Despachante-mestre — RESOLVIDO:**
  `134470` (destinos `155770`/`155db0`/`155a00`/`1562f0`/
  `1560e0`). **Verificador — RESOLVIDO:** `146e30` (decide
  incremental vs fresh). **Candidatos ao descritor —
  RESOLVIDOS (nenhum escreve):** `125bf0` (contexto do nó
  PP — **CORREÇÃO da 24: o retorno é usado**), `125690`
  (frame-gen: pipeline vs `NvMaxineFrameGeneration`),
  `134a10` (post-process-transfer). **Quem chama o `144a90`
  — RESOLVIDO:** o `125670` (guarda + tail-jump —
  **CORREÇÃO da 24: o descompilado da 23 fundiu o corpo do
  `144a90`**).
- **Construtor fresh — RESOLVIDO:** `146450` (set params →
  init nós → init PP → finalizador). **Inicializador de nó
  — RESOLVIDO:** `1453e0` (fia a cadeia `+0x50`/`+0x58`
  com o buffer temporário `nó+0x20`; não cria sub-nós).
  **Finalizador — RESOLVIDO:** `14d110` com a **tabela
  id→nome**: 6 Denoising, 12 Transfer, 7 GazeRedirection, 1
  FACE_TRACK, 19 RELIGHTING, 0 GreenScreen, 2 NPP_BLUR —
  a ordem da execução, chaveada por seletor; gaze ligado ao
  facetrack via `14cad0`; máscara AIGS via slots 11 e 12.
- **Nó 12 — RESOLVIDO:** é o `"Transfer"` (pass-through;
  o default `enabled = 0` é inerte por isso).
  **Inicializador de sub-nó — RESOLVIDO:** `144d80`
  chama a virtual do **slot 2** = `initialize(subNó, nó,
  caminhoDoModelo)` — gaze → `manager+0x949`. **Insert —
  RESOLVIDO (com CORREÇÃO):** `1206f0` só insere
  descritores no mapa; o factory é o `135e30` (alvo da 25).
  **Resets — RESOLVIDOS:** `1444e0` e `13c9c0` (slot 13).
- **Vtable do sub-nó:** slot 2 = initialize, slot 6 =
  processar quadro, slot 11 = setar máscara, slot 12 =
  setar flag, slot 13 = reset. O corpo do slot 6 do nó 7
  vive no efeito, fora do DLL.
  > **CORREÇÃO (rodada 25, §7.27): o corpo do slot 6 do
  > GazeWarp NÃO vive fora do DLL — é o `168a60` (5.536
  > bytes), e o slot 2 é o `1672a0`, ambos NESTE DLL.**
- **CORREÇÃO da 24: os 4 "mapas" são rings; não existe 4º
  argumento do `1209d0`.** **Produtor do `+0x148` — continua
  sem identificação** (novo suspeito: cluster `13b4a0`).
  > **REFUTADO na rodada 25 (§7.27): o `13b4a0` é o
  > destrutor do `NvMaxineBlur`. O produtor continua sem
  > identificação. E o factory NÃO é o `135e30` (é o
  > inicializador das camadas de saída; o factory é o
  > `13bbc0`).**
- **Novos itens p/ v0.4 (§7.3 itens 47–53):** commit com
  dois destinos + portões de formato; check de existência
  do nó PP para escolher o descritor; verificador de
  igualdade (reusar vs reconstruir); construtor em 4 passos;
  fiação por tabela id→nome + casos especiais; inicializador
  que entrega o caminho do modelo pela virtual slot 2;
  reset com array de flags por sub-nó.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 25:** o factory `135e30`; os destinos do
  commit `155770`/`155a00`/`1560e0` e os kernels de cópia;
  os construtores `149230`/`14b770`; o preenchedor do
  descritor `handle+0x38`; o produtor do `+0x148` (cluster
  `13b4a0`); o `13c720` e os caminhos de modelo no manager;
  os slots restantes da vtable do sub-nó. OTA offline só com
  decisão do Tonny.

### 7.27 Vigésima quinta rodada (2026-12-04) — o inicializador de camadas de saída, os 3 destinos do commit, os construtores incremental/retarget, o frame-gen, o factory de efeitos, os slots do GazeWarp e o snapshot

- **`135e30` NÃO é o factory — CORREÇÃO à 24:** é o
  inicializador das camadas de saída (`NvMaxine_NUM_LAYERS`
  = 4; `NvCVImage_Alloc` por tipo, formatos 2 e 5). **O
  factory de verdade é o `13bbc0`** (12 nomes por `strcmp`;
  `GazeRedirection` → GazeWarp 0x1b0, `EyeSizeSensitivity`
  padrão 3, 68 landmarks; pós-criação `140410`).
- **`13b4a0` NÃO é o produtor do `+0x148` — hipótese da 24
  REFUTADA:** é o destrutor do `NvMaxineBlur`. O produtor
  continua sem identificação.
- **API `NvCVImage` por delay-load** (stubs `11d600`/
  `11d8e0`/`11d6f0`/`11d440`); **`13c720` = setar parâmetro
  string do sub-nó por nome**; **RTTI: 13 classes
  `NvMaxine*`, vtables completas (slots 0–14)** — o sub-nó
  É o `NvMaxineNode`; slot 7/8 só o FaceTrack; slot 10 do
  GazeWarp só os olhos.
- **Destinos do commit — RESOLVIDOS:** `155770`, `155a00`,
  `1560e0` (o byte é a contagem de bindings; kernels são
  lançadores CUDA, o código de pixel é SASS).
- **Construtores incremental/retarget — RESOLVIDOS:**
  `149230` reusa os nós; `14b770`/`149c80` só reinicializam
  os nós "resolution-sensitive" (log `"Retargeted"`).
- **Frame-gen — RESOLVIDO:** `153020` enfileira (ring com
  descarte do mais antigo); `151410` interpola (fator 2–4,
  passthrough no 1º quadro); `125690` despacha (fila vs
  direto); trabalhadora `153310`. O preenchedor do
  descritor `handle+0x38` continua aberto (candidata
  `12d360`).
- **Slots do GazeWarp — RESOLVIDOS (lidos linha por linha):**
  slot 1 (`166f00`) cria o handle (`+0x150`); slot 2
  (`1672a0`) ajusta 9 parâmetros (`UseCudaGraph = 0`,
  Landmarks_Size 68, EyeSizeSensitivity, EnableLookAway,
  Load, buffers de saída, ModelDir condicional); slot 5
  (`167230`) cleanup; **slot 6 (`168a60`) por quadro —
  CORREÇÃO à 24: o corpo ESTÁ neste DLL** (seta
  Input/Output_Image e W/H; **mudar a sensibilidade exige
  recarregar o modelo**; Run via `1551f0`); o cliente não
  passa landmarks por quadro. Layout do GazeWarp (0x1b0)
  consolidado.
- **Snapshot — RESOLVIDO:** `13fc00` busca o nó id 1 e
  clona o FaceTrack via `13d790` (slot 7 = clone,
  `160b40`); `125c00` (string + retorno −1); `1221c0`
  (dtor da base).
- **Novos itens p/ v0.4 (§7.3 itens 54–60):** factory por
  seletor de nome + pós-criação; camadas de saída por tipo;
  retarget sem reconstruir; fila ring com descarte + log
  "worker behind"; recarregar o modelo ao mudar a
  sensibilidade (**confirma o item 7 do §7.3 — o nosso
  desenho já está certo**); clone do FaceTrack ao
  reconstruir; setter de parâmetro por nome.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 26:** kernels CUDA restantes e helpers de
  lançamento; nomes dos slots 1/3/4/7/8/9/10/14; produtor do
  `+0x148`; escritor dos caminhos de modelo; site exato do
  `handle+0x38` (`12d360`); enums `NvCVImage` (header
  público); worker `153310` e helpers do frame-gen; como os
  landmarks chegam ao GazeWarp (`14cad0`). OTA offline só com
  decisão do Tonny.

### 7.28 Vigésima sexta rodada (2026-12-04) — o fatbin CUDA, os lançadores, os enums NvCVImage, o VIOPipeline, os nomes dos slots, o alimentador de quadros, o worker do frame-gen e o buffer temporário do nó 7

- **Fatbin CUDA no DLL:** seções `.nv_fatb` (255.968 bytes)
  e `.nvFatBi`; o código de pixel dos kernels é SASS dentro
  do próprio DLL. Os 5 lançadores dos destinos do commit +
  os 5 helpers (cadeia push → lançador → pop →
  `cudaLaunchKernel` → `cudaPeekAtLastError`, erro −1209).
- **Enums `NvCVImage` confirmados no header público:**
  PixelFormat 2 = A, 5 = BGR, 7 = BGRA; MemSpace 1 = GPU.
  **CORREÇÕES à 25:** `memSpace=1` é GPU (não CPU_PINNED),
  `+0x17` é `planar` (não `reserved`), os portões leem
  `numComponents`/`planar`/`gpuMem`/`pixelBytes`.
- **Sessão = `mediafile_io::VIOPipeline`:** `be390` = o
  produtor ESTÁTICO do `+0x148`; o produtor DINÂMICO
  continua sem identificação. **Hipótese `7d800`
  refutada:** é o ResolutionRetarget ao vivo (3 caminhos,
  logs).
- **Nomes dos slots fechados:** slot 1 = criar o handle;
  slot 3 = setter (GazeWarp: sensibilidade 2–6, `+0x1ac = 1`
  dispara o reload; Relighting: carrega o HDRI); slot 4 =
  getter; slot 7 = clonar; slot 8 = copiar para si; slot 9
  = invalidar; slot 10 = booleano (só os olhos retornam 1);
  slot 11 = setar máscara; slot 12 = setar flag; slot 13 =
  no-op; slot 14 = selecionar preset. Faltam os slots 9 do
  Blur e do Upscaler.
  **CORREÇÃO (rodada 27, §3.3/§3.4): slot 10 =
  "resolution-sensitive"** (o nó é destruído e recriado
  quando a resolução muda); **os slots 9 do Blur e do
  Upscaler foram resolvidos** (Blur: 7 Deallocs + destrói o
  handle `+0x138`; Upscaler: 4 Deallocs).
- **Escritor dos caminhos de modelo:** cadeia mapeada
  (`128fb0` → `126460` → `14b770` → `149c80` → `144d80`);
  o ponteiro do manager vive em `VIOPipeline+0x58`;
  nenhum escritor no DLL.
- **Alimentador `12d360`** ("FG Start Streaming") monta o
  descritor por quadro e alimenta o despachante `125690`
  ou o callback `+0x128`; sincroniza o fundo por catch-up.
- **Worker do frame-gen `153310`** (construtor + loop) e
  helpers: `153ca0`, `150740`, `152800`, `14e590` (liga o
  flag `+0x1c0 = 1`), `14df70` (avança o histórico),
  `153760`/`1537f0` (cria/para a thread).
- **Landmarks para o GazeWarp:** não há caminho de
  landmarks no cliente — o `14cad0` inicializa o buffer
  temporário de destino do nó 7 (os olhos); o cliente liga
  as superfícies; os landmarks são extraídos dentro do
  SDK/do modelo.
  **PRECISÃO (rodada 27, §3.6):** o `14cad0` é chamado para
  o nó 6 (Denoising) E o nó 7 (GazeRedirection), só para o
  primeiro nó do caminho e só quando o FACE_TRACK existe no
  grafo.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Novos itens no §7.3 (61–63):** inicializador de buffers
  de trabalho + flag "inicializado"; histórico de quadros;
  setter com clamp e flag "mudou" para todo parâmetro.
- **Abertos para a 27:** slots 9 do Blur (`15bb40`) e do
  Upscaler (`15dc60`); produtor dinâmico do `+0x148`;
  escritor dos caminhos de modelo; slots 5/6/8 da vtable
  do `VIOPipeline`; os 2 slots de kernel sem lançador;
  o significado exato do slot 10; o `14d110` por inteiro;
  o `153ab0` e o trampolim `16610`; o `1517c0`. OTA offline
  só com decisão do Tonny.

### 7.29 Vigésima sétima rodada (2026-12-04) — os 2 lançadores restantes, o registrador de kernels (modos 2/7 = Multiply/DarkenAlpha), o slot 10 ("resolution-sensitive"), os slots 9 do Blur/Upscaler, a vtable da sessão corrigida, o `14d110` por inteiro, o snapshot e o insert genérico

- **Os 2 lançadores "sem dono" EXISTEM:** `157720` (12 args,
  `compositeOverConstantGPU`, → `0x2c4d18`) e `157a80` (9
  args, `compositeOverZeroGPU`, → `0x2c4d20`) — array de
  kernels completo (11/11)
  **[CORREÇÃO (rodada 28, §3.5): 15 slots (`0x2c4d00`–
  `0x2c4d70`), não 11 — e os lançadores SÃO chamados por
  `call` direto]**. **O registrador `1567e0`**
  registra 15 kernels com os nomes mangled do fatbin; **os
  modos 2/7 são Multiply e DarkenAlpha**.
- **Slot 10 = "resolution-sensitive" (RESOLVIDO):** call
  sites `14a35a`/`14b095` no `149c80`; se 1, o nó é
  destruído e recriado com reload quando a resolução muda.
  Só o GazeWarp retorna 1.
- **Slots 9 do Blur e do Upscaler (RESOLVIDO):** Blur =
  7 Deallocs + destrói o handle `+0x138` via `19d250`;
  Upscaler = 4 Deallocs; ambos `+0x10 = 0`. Slot 9 fechado
  em todas as classes.
- **Vtable do `VIOPipeline` CORRIGIDA:** tem SÓ 4 slots
  (`_Destroy`, `_Delete`, deleting dtor, `_Get_deleter` =
  NULL). Os "slots 4/7/13/16/20" da 26 eram os COLs das
  vtables vizinhas (`Concurrency::invalid_operation` e
  `Concurrency::details::_DefaultPPLTaskScheduler`).
- **O `14d110` por inteiro:** tabela id→nome de 7 entradas
  (0 GreenScreen, 1 FACE_TRACK, 2 BLUR, 6 Denoising, 7
  GazeRedirection, 12 Transfer, 19 RELIGHTING); fiação por
  máscara AIGS (erro `"AIGS mask is invalid"`); `14cad0`
  para o nó 6 E o nó 7 (só para o primeiro nó do caminho e
  só com FACE_TRACK).
- **O snapshot `13fc00` e o insert genérico `13d1a0`:**
  o `13fc00` clona o FaceTrack e insere a chave 1 no mapa
  `VIOPipeline+0x1d0` (retorna 7); o `13d1a0` tem só 3 call
  sites e NENHUM insere no mapa `+0x130` — o produtor
  dinâmico do `+0x148` continua sem identificação (os
  leitores buscam a chave 5 = VSR).
- **O `CreateHandle` `ba210`** (único chamador do `bbce0`):
  cadeia de criação fechada — nenhum dos três seta
  `VIOPipeline+0x58`, então o escritor dos caminhos de
  modelo vive fora do DLL.
- **`153ab0`** (limpeza da fila) **e `1517c0`** (eager load
  do frame-gen, −7 sem dimensões) fecham o ciclo de vida
  da thread e o carregamento do modelo do frame-gen.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Novos itens no §7.3 (64–67):** reset/invalidação por
  estágio; flag "sensível à resolução"; modos de blend com
  nome; eager load com adiamento.
- **Abertos para a 28:** os gêmeos `140670`/`141280`; o
  `13d470`; o `156540`/`156660` (conversão de cor); o
  `155730` e quem o chama; os kernels `157fa0`/`157e80`
  (setAlphaValue/setAlphaMask); o `13c9c0` e o `146f0`; o
  `128fb0` por inteiro. OTA offline só com decisão do
  Tonny.

### 7.30 Vigésima oitava rodada (2026-12-04) — os gêmeos get-or-create, o insert do mapa, a conversão de cor, o inicializador CRT, os 15 kernels fechados e o `EffectCombinationUpdate` por inteiro

- **Os gêmeos `140670`/`141280`:** get-or-create de nó de camada
  no grafo (output-layer / blend-layer). Portão
  `*(param_6+8)==0` → −1; busca o id no mapa de nós do grafo
  (FNV-1a); se não achou, cria o stream (`154ec0`) e o grafo do
  nó (`142050`/`141e80`), tag `holder+0x144 = id`, insere nos
  dois índices (`13d1a0` no `unordered_map +0xb8`, `13d470` no
  `std::set +0xf8`, chave `{ordinal_da_camada, id}`); se achou,
  religa via `147f70`. Chamados só pelo `143190` (11 sites, ids
  6, 7, 7, 1, 1, 19, 0, 12, 13, 2 e 17-blend). **Descartados
  como produtores do `+0x148`.** O id 13 não foi identificado.
- **O `13d470`:** insert do `std::set` (árvore rubro-negra,
  nó de 0x28 bytes, só a chave, sem valor) — não é o par do
  `13d1a0` no mesmo mapa.
- **Conversão de cor (`156540`/`156660`):** wrappers com
  portões de formato (formato, nº de componentes, GPU, planar)
  e grade 16×16; o blur trabalha em espaço pré-multiplicado
  (`straight → premult → blur → premult → straight`). O `171f60`
  (o blur em si) fica para a 29.
- **O `155730`:** inicializador estático C++ — o CRT o executa
  no carregamento do DLL (`1b3494` → `_initterm`/`_initterm_e`
  sobre a tabela `0x180229e88`–`0x18022a638`); registra os 15
  kernels antes de qualquer efeito rodar.
- **Os 15 kernels fechados:** `157fa0`/`157e80` TÊM lançador
  (mesmo molde dos outros 13); correção à 27 — o array de
  globais tem 15 slots (`0x2c4d00`–`0x2c4d70`), não 11; os
  lançadores SÃO chamados por `call` direto; os 4 sem chamador
  direto (`157720`, `157a80`, `157e80`, `157fa0`) são código
  morto nesta build.
- **O `128fb0` (`EffectCombinationUpdate`) por inteiro:** limpa
  o mapa de entrada (`7d0c0`), reinserir todas as entradas via
  `76000` (o produtor do `+0x148` — **resolvido**), destrói o
  cache do snapshot (`125550`), reconstrói o grafo (`126460`).
  O mapa é reconstruído do zero a cada `SetEffectCombinations`.
- **CoreR28c (10 funções):** `76000` (insert do mapa de
  entrada, cópia de 0x2c0 bytes por valor), `7d0c0` (`clear`),
  `142050`/`141e80` (criadores do grafo do nó), `147f70`
  (rebind por comparação de descritor inteiro), `1472c0` (log
  "Created"/"Rebound"), `125550` (destruidor do cache),
  `125b70` (getter do singleton TLS), `154ec0` (criador do
  stream CUDA via `NvAR_CudaStreamCreate`, −11 se ausente),
  `13ca00` (liberador dos handles a jusante).
- **Correção de registro:** a 27 afirmou ter atualizado os
  mestres (§10.46/§4.29/§7.29), mas a conferência no início da
  28 mostrou que essas seções não existiam — os três mestres
  foram atualizados com o conteúdo da 27 durante a 28.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Novos itens no §7.3 (68–69):** conversão de cor em volta de
  operação pré-multiplicada; registro central de recursos na
  inicialização do módulo; rebind por comparação de descritor.
- **REGRA DA PENDÊNCIA (Tonny, 2026-12-04 17:58):** item
  pendente NÃO trava a rodada nem o upload — marca-se o que
  falta, com clareza, item por item, e segue para a próxima.
- **Abertos para a 29:** o `171f60` (o blur em si); o `143190`
  por inteiro e o id 13; o `143cc0`; o `125970`/`134290`/`122eb0`;
  os slots 6 do Resize/AIGS. OTA offline só com decisão do
  Tonny.

### 7.31 Vigésima nona rodada (2026-12-04) — o blur separável, o criador de camadas por inteiro com o id 13 resolvido, o desanexador, os dois fins do `EffectCombinationUpdate` e os slots 6 do Resize e do AIGS

- **O `171f60` (o blur em si):** separável em 2 direções com
  intermediário transposto, 4 lançamentos por quadro; os 2 call
  sites no `15bbd0` são ramos alternativos pelo flag `+0x440`.
- **O `143190` por inteiro:** 9 buscas FNV-1a verificadas; ordem
  fixa de criação; **o id 13 é o segundo Transfer (resolvido)**;
  o Denoising exige o FaceTrack no mapa_2; `*(manager+0x108)` =
  contagem final de camadas.
- **O `143cc0` por inteiro:** desanexador (sync do stream, mutex,
  reset + slot 5 por sub-nó, destrói o stream). **CORREÇÃO à 28:**
  o 2º `13c9c0` é do `143f00`, não do `143cc0`.
- **O `125970` / `134290` / `122eb0`:** os dois fins do `128fb0`
  (eager load do frame-gen; teardown do compositor; stop
  processing and clear — os dois últimos idênticos aos da 21).
- **Os outros 4 call sites do `76000`** conferidos (retarget,
  init offline, troca de fundo ×2).
- **Os slots 6 do Resize (`15a790`) e do AIGS (`159af0`)** por
  inteiro (ROI/letterbox/despacho por formato; portões e bind once).
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Novos itens no §7.3 (70–72):** blur separável com intermediário
  transposto; ordem fixa de fiação com portão de presença; destruir
  por reset + cleanup + dtor sob mutex.
- **REGRA DA PENDÊNCIA (Tonny, 2026-12-04 17:58):** item
  pendente NÃO trava a rodada nem o upload — marca-se o que
  falta, com clareza, item por item, e segue para a próxima.
- **Abertos para a 30:** os inicializadores `171ed0`/`172510`; o
  `13f270` por inteiro; o `143f00` no Ghidra e o `13d560`; os flags
  `+0x440` (Blur) e `+0x190` (AIGS); as funções `121fd0`, `133d70`,
  `12df60`, `12fc90`; o `121000`. OTA offline só com decisão do
  Tonny.

### 7.32 Trigésima rodada (2026-12-04) — os inicializadores (correção à 29), o destrutor do manager, o `143f00` no Ghidra, o guarda de mutex, os flags `+0x440`/`+0x190`, os 4 chamadores do teardown e o find do mapa_2

- **Os inicializadores `171ed0`/`172510` — CORREÇÃO à hipótese da
  29:** cada um registra UM kernel só (`172370` fastBlur; `172810`
  vinheta DarkenAlpha `OptEllParaboloidSeg`); os outros 5 lançadores
  são lazy-init na primeira chamada (globais + resolvedor `1b39a4`).
- **O `13f270` por inteiro:** destrutor do manager (set → holders →
  mapa → `shared_ptr` → set/mapa → 2 mutexes). O 2º `13ff10` é do
  `13ee20` (construtor/reset).
- **O `143f00` no Ghidra:** log `"[OFEFCT] <verbo> post-process
  node: <nome>"` (verbos `Clearing`/`Removed`/`Discarding`); depois
  `13c9c0`, slot 5, slot 0 com arg 1.
- **O `13d560` por inteiro:** guarda de mutex com
  `WaitForSingleObject` 5.000 ms e exceção (`"Wait for mutex
  failed "` + código).
- **Os flags `+0x440` (Blur) e `+0x190` (AIGS):** seta o slot 12 via
  `14d110` (`dl = 1`), limpa o slot 13 via o reset `13c9c0`; sem
  limpeza por quadro. As 3 vtables lidas no `.rdata`.
- **As 4 funções chamadoras:** `121fd0` (reset do retarget),
  `133d70` (destrutor do compositor), `12df60` (BG Stop, erro
  −7505), `12fc90` (Stop mestre FG+BG, limpa os mapas `+0x28` e
  `+0xa8`).
- **O `121000` por inteiro:** find FNV-1a do mapa_2 (chave em
  `nó+0x10`, sentinela em `*(mapa+8)`).
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Novos itens no §7.3 (73–75):** flags em par setar/limpar; teardown
  em ordem fixa; guarda com timeout e registro em dois modos.
- **REGRA DA PENDÊNCIA (Tonny, 2026-12-04 17:58):** item
  pendente NÃO trava a rodada nem o upload — marca-se o que
  falta, com clareza, item por item, e segue para a próxima.
- **Abertos para a 31:** os 4 call sites do slot 12 fora do
  `14d110`; os campos `+0x2a0`/`+0x2a4` da entrada do Blur; o
  `13f3f0`; o 3º argumento do `11e450("SrcImage0")`; o chamador
  do `133d70` e a cadeia `115280` → `115130` → `12fc90`; o
  `13cde0`; o registrador `ece10`. OTA offline só com decisão do
  Tonny.

### 7.33 Trigésima primeira rodada (2026-12-04) — os 4 call sites do slot 12 (correção), os campos `+0x2a0`/`+0x2a4`, o logador `13f3f0`, Src/Dst do AIGS, o destrutor via `atexit`, o slot 12 do Relighting e o registrador YUV→RGB

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA31.md` (931 linhas). Ghidra CoreR31: 9/9 funções, 2.244 linhas, EXIT=0. Escrita por dois agentes em paralelo (§§3.1–3.3 e §§3.4–3.7, fechadas pelas §§3.8/4/5/6) e fundida numa só versão consolidada (§§0–6, 3.0–3.8, sem duplicatas). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

- **Slot 12:** correção à 30 — só os 4 sites dentro do `14d110` são slot 12 de efeito; os outros 4 são offsets `0x60` de outras vtables (MF SourceReader `GetPresentationAttribute`, fonte MF, captura VIDSRC) ou um campo de função (resampler de áudio).
- **`+0x2a0`/`+0x2a4`:** registro genérico por tipo (slots 3/4 por nó). Blur = fps num/den; SuperResolution = int `+0x188` (sem nome) + força do VSR float padrão 0,5 (validador com log `"[OFEFCT] Invalid non-finite VSR strength; using default: "`).
- **`13f3f0`:** logador de erro NvCV (`"<msg> | NvCV_Status=<n> (<texto>)"`).
- **AIGS:** Src ← `+0x50`, Dst ← `+0x58` (correção à 30).
- **Compositor:** singleton `0x1802c4620`, construído na primeira necessidade, destruído só na saída via `atexit`. `115280`/`115130` = destruidor/destrutor da sessão.
- **Relighting:** slot 12 = `13cde0`, `xchg` atômico de `+0x260`. **SuperResolution identificado** (vtable `0x180247a78`, RTTI `.?AVNvMaxineSuperResolution@@`).
- **`ece10`:** 49 kernels YUV→RGB + 3 constantes. **`1b39a4` = `_Init_thread_header`** (correção à 30 e à §3.7 da 31).
- **Método RTTI:** COLs guardam RVA32 — usar para identificar vtables novas.
- **v0.4:** par getter/setter por tipo com flag de sujo; validador de float; compositor no molde construir/destruir-na-saída; tabela YUV→RGB.

  §7.33. Abertos para a 32: o par do Blur (`13cc50`/`13ca80`); o int do SuperRes (`+0x188`); o `+0x58` do AIGS; as 4 chamadoras do `115280` e o salto para o thunk `0x18021b4a0`; confirmar o IID `{279A808D...}` no `mfobjects.idl`; o stub `11e510`. **Resolvido na própria 31:** o GUID `{6C990D33...}` é o `MF_PD_DURATION` (a duração do arquivo, lida pelo `0dac30` via `GetPresentationAttribute`). OTA offline só com decisão do Tonny.

### 7.34 Trigésima segunda rodada (2026-12-04) — o par do Blur (força com sentinela −1,0 e raio = força×14+1), o int do SuperRes (nível de qualidade do VSR), o slot 2 do AIGS por inteiro (Mode + CudaGraph 0), as 4 chamadoras do `115280`, o stub `NvVFX_SetObject` e os dois GUIDs

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA32.md` (531 linhas). Ghidra CoreR32: 11/11 funções, 2.217 linhas, EXIT=0; CoreR32b: 1/5 (`158620`, 687 linhas) + 4× "NO FUNCTION AT". Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

- **Par do Blur `13cc50`/`13ca80`:** força float 0–1, sentinela −1,0 → padrão 0,5, clamp; raio = força×14+1 em `+0x130`, força em `+0x134`, `+0x10 = 0`; getter devolve só a força. **CORREÇÃO C10 (Rodada 33):** o raio em `+0x130` só é escrito no caminho não-sentinela; no caminho do sentinela (−1,0 → 0,5) o `+0x130` mantém o valor anterior. **CORREÇÃO à §3.5 item 4 da 31:** quarteto da entrada em `+0x298`/`+0x29c`/`+0x2a0`/`+0x2a4`; `+0x280..+0x28c` é o destino no pipeline.
- **SuperRes `+0x188` = nível de qualidade do VSR** (log `"Setting VSR quality level to: "` no slot 6 `16f5e0`); slot 6 com caminho sujo, guardas −12 e "Must set source and destination buffers", `11e220` = Run; slots 1/2 criam `"VideoSuperRes"` e configuram (stream → CudaStream → Load).
- **AIGS:** `+0x58` = Dst, `+0x50` = Src; slot 11 (`13cb00`) = ponteiro da imagem em cache em `+0x188`. Quem escreve o `+0x58` continua aberto (não é o slot 2 nem o executor `1478c0`). **CORREÇÃO C9 (33):** o executor `1478c0` ESCREVE o `+0x50` uma vez (0x147d55, nó 0) — a 32 errou para o `+0x50`; para o `+0x58` a 32 estava certa (só leitura). **RESOLVIDO na 33 (item 59):** quem escreve o `+0x58` é o ligador do grafo `1453e0`/`149c80`; nenhum dos 4 candidatos (`153020`/`151410`/`12d360`/`13c720`) escreve.
- **4 chamadoras do `115280`:** `76d80`, `774e0` (destrutor do objeto dono da sessão), `7a790`, `7e120` (substituir sessão / aplicar nova combinação). Nomes das 4 chamadoras de 2º nível — RESOLVIDO EM PARTE na 33: `33a40` = `InitLocalProcessorOffline`, `278c0` = rollback dele, `45f50` = `StopProcessMediaFile` (1.564 B — **CORREÇÃO C4:** a função de 1.564 B é a `45f50`, não a `45ef0`, que tem 85 B); `24290` NÃO é chamadora do `115280` (**CORREÇÃO C5:** o ponto 0x24a67 chama o `774e0`). Nomes de `76d80`/`77742`/`45ef0` continuam DESCONHECIDOS (R34-2/R34-3).
- **(ESPÚRIO — ver C12) Thunk `0x18021b4a0`:** tabela em `.rdata` (VA `0x1802867d5`) com 48 registros de 5 bytes (`0x2e` + RVA32); zero referências de 8 bytes; não é tabela CFG. **NÃO CONFIRMADO na 33:** nenhuma referência a esse VA no Core DLL (zero lea/call/jmp, zero RVA32, zero relocações) — ver R34-1. **CORREÇÃO C12 (Rodada 34):** P3 ESPÚRIO — o VA estava errado por 0x200; o início real da primeira série é `0x1802865d5`; são 45 registos em 3 séries dentro do fluxo xdata do `__CxxFrameHandler4`, não uma tabela de thunks; nada referencia nenhum dos dois VAs em nenhum dos 6 módulos.
- **Stub `11e510` = `NvVFX_SetObject`** (string + GetProcAddress).
- **GUIDs:** IID `{279A808D...}` = `IID_IMFMediaSource` (no `mfidl.idl`, não no `mfobjects.idl`); `{6C990D33...}` = `MF_PD_DURATION` (confirmação independente da 31).
- **Par do AIGS `13cc40`/`13ca70`:** byte `registro+1` ↔ `nó+0x1d8` = parâmetro `"Mode"` do GreenScreen.
- **Slot 2 do AIGS `158620` por inteiro:** criar → ModelDir (preset) → Mode → CudaGraph 0 → stream → Load → estado de saída realocado.
- **v0.4:** itens 79–81 em §7.3.

  §7.34. Abertos para a 33: quem escreve o `+0x58` do AIGS; os nomes das 4 chamadoras do `115280`; a identidade da tabela de 48 registros em `.rdata` (VA `0x1802867d5`); a semântica do "Mode" do GreenScreen; os nomes dos stubs lazy `11e750`/`11e390`/`11e220`/`11e2d0`/`11e170`/`11dce0`/`11e690`/`11dc30`/`11ded0`. OTA offline só com decisão do Tonny.

### 7.35 Trigésima terceira rodada (2026-12-04) — o escritor do `+0x58` do AIGS (ligador do grafo), os nomes do modo offline, o "Mode" do GreenScreen, os 9 stubs lazy, o Load Config e a correção do raio do Blur

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA33.md` (853 linhas). Ferramentas: `objdump`/`strings`/Python + Craft Anything CLI v0.6.1 em Clean Room (`core-target-open`/`core-archive-show` recusados — Deep não usado, decisão do Tonny); Ghidra 12.2 + JDK 25 instalado durante a rodada (projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33`, 47 MB, Core analisado em 4m02s, smoke test 4/4 MATCH com a 32). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

- **P1 — o escritor do `+0x58` (item 59):** o ligador do grafo por quadro — `1453e0` (0x1458b0) e `149c80` (0x14a349, 0x14b06c/0x14b080) — a partir das entradas de ligação de 0x18 bytes (`+0` = Src, `+8` = Dst, `+0x10` = flag). O `+0x50` tem ainda os escritores de reserva `147700` e `1478c0` (0x147d55). Nenhum dos 4 candidatos da tarefa (`153020`/`151410`/`12d360`/`13c720`) escreve `+0x50`/`+0x58` de um nó. O Dst de cada nó (inclusive do GazeWarp) é decidido por quadro pelo grafo, não pelo efeito.
- **P2 — nomes do modo offline (itens 60–63):** `33a40` = `InitLocalProcessorOffline`, `278c0` = rollback dele, `45f50` = `StopProcessMediaFile`, `7e120` = `initVideoProcessorOffline` (nomes provados pelas strings de log). `24290` NÃO é chamadora do `115280` (o ponto 0x24a67 chama o `774e0`). Nomes de `76d80`/`77742`/`45ef0` continuam DESCONHECIDOS.
- **P4 — "Mode" do GreenScreen (item 64):** enum 0–3 no SDK (bit 0 = Qualidade/Performance, bit 1 = cadeira em primeiro plano/fundo), mas o call site do AIGS booleaniza (`setne` em 0x158c29): só 0 e 1 chegam ao NvVFX.
- **P5 — os 9 stubs lazy (itens 65–73):** `11e750` = `NvVFX_SetU32`, `11e390` = `NvVFX_SetF32`, `11e220` = `NvVFX_Run`, `11e2d0` = `NvVFX_SetCudaStream`, `11e170` = `NvVFX_Load`, `11dce0` = `NvVFX_CreateEffect`, `11e690` = `NvVFX_SetString`, `11dc30` = `NvVFX_AllocateState`, `11ded0` = `NvVFX_DeallocateState` (nomes provados por string + GetProcAddress).
- **Load Config (item 74):** o diretório existe (RVA `0x266a50`, 312 bytes), com SecurityCookie `0x1802ad708` e ponteiros GuardCF/XFG — mas CFG continua desligado (sem tabela de funções, sem o bit 0x4000).
- **Blur — correção do raio (item 75, C10):** o `+0x130` só é escrito no caminho não-sentinela; no caminho do sentinela (−1,0 → 0,5) o raio mantém o valor anterior.
- **Correções C4–C10 à rodada 32:** C4 — a função de 1.564 B é a `45f50`, não a `45ef0` (85 B); C5 — o ponto 0x24a67 chama o `774e0`, não o `7a790`; C6 — o ponto 0x33b44 chama o `7e120`, não o `7a790`; C7 — o `115280` tem 4 chamadores diretos (6 pontos de chamada), não 1; C8 — há Load Config (o motivo de CFG desligado é a falta da tabela e do bit, não a falta do diretório); C9 — o executor `1478c0` ESCREVE o `+0x50` uma vez (0x147d55); C10 — o raio do Blur só vale no caminho não-sentinela. As correções foram aplicadas também nos trechos antigos dos mestres (§7.34/§10.51/§4.34).
- **(ESPÚRIO — ver C12) P3 NÃO confirmado:** nenhuma referência ao VA `0x1802867d5` no Core DLL (zero lea/call/jmp, zero RVA32, zero relocações) — ver R34-1. **CORREÇÃO C12 (Rodada 34):** P3 FECHADO COMO ESPÚRIO — ver §7.36 (item 82).
- **Bônus (R33-B1–B12 + inventário paralelo B1–B11):** tabela completa de 20 nomes NvVFX/NvCVImage; frame-gen com duas entradas e multiplicador 2–4; checagem de contagem do grafo; OpenCV 4.10 + NVDEC/NVENC no Core; efeito "Vignette"; skill/MCP que vem no produto; telemetria e OTA; câmera virtual e VAD; UI Electron em 56 idiomas; contador com teto de 300 no frame-gen; seção `.nv_fatb` (fatbin CUDA).
- **v0.4 (novos, §3.7 da 33):** V0.4-1 — "ligador" explícito Src→Dst por quadro (`bind_frame`); V0.4-2 — ordem do slot 2 como checklist de inicialização (criar → ModelDir → parâmetros → CudaStream → Load → estado); V0.4-3 — "Mode" como booleano qualidade/performance; V0.4-4 — repetir o último quadro se um quadro estourar os 33 ms (referência: frame-gen); V0.4-5 — o modo offline valida testar primeiro em vídeo gravado. Detalhe em `INSPECAO_BROADCAST_RODADA33.md` §3.7; os itens entram no §7.3 na rodada 34.
- **Correção de sincronização (housekeeping da 33):** as cópias dos mestres em `inspecao-broadcast/` estavam paradas na 31 e as de `projeto-contato-visual/` já estavam na 32 (commits `fc7bd51`/`ba13f3e`/`f10b2e0` atualizaram só as cópias do projeto). Corrigido copiando as cópias mais novas por cima — os 4 pares agora são md5-idênticos. Detalhe em `inspecao-broadcast/CORRECAO_SINCRONIZACAO_MESTRES.md`. Regra daqui em diante: atualizar as DUAS cópias e conferir o md5 antes de subir ao GitHub.
- **Índice de itens resolvidos:** as rodadas 1–31 nunca numeraram os seus itens — não existe lista escrita dos itens 1–48 (ver `inspecao-broadcast/INDICE_ITENS_RESOLVIDOS.md`, criado na 34). Os itens 49–75 estão numerados nas rodadas 32–33. Da 34 em diante, cada item resolvido ganha o seu número na hora.

  §7.35. Abertos para a 34: R34-1 — a fonte do VA `0x1802867d5` nos outros módulos do instalador (ou fechar o P3 como endereço espúrio); R34-2 — o ponto de entrada de `76d80`/`77742`/`33a40`/`24290` fora do Core; R34-3 — o papel exato do `45ef0` (85 B) e o seu chamador `5ffbd`; R34-4 — os valores de "Mode" do frame-gen e do SuperRes; R34-5 — as duas importações extras do stub `11e170`; R34-6 — os outros nomes NvVFX/NvCVImage; R34-7 — o contador com teto de 300 em `151410`. OTA offline só com decisão do Tonny.

### 7.36 Trigésima quarta rodada (2026-12-04) — P3 espúrio fechado, o mapa de Mode do frame-gen, a família de 27 stubs lazy, o contador 300 e as descompilações do Ghidra

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA34.md`. Três frentes em paralelo (Parte A: R34-1/R34-2; Parte B: R34-4 a R34-7; Parte C: Ghidra + varredura de verificação). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

- **P3 FECHADO COMO ESPÚRIO (item 82, CORREÇÃO C12):** o VA `0x1802867d5` da 32 estava errado por 0x200 — o início real da primeira série de registos é `0x1802865d5` (ficheiro `0x2851d5`). São 45 registos em 3 séries (15+19+11, RVAs `0x21b280`–`0x21b440`, `0x21b480`–`0x21b5d0`, `0x21b610`–`0x21b850`, passo 0x20, primeiro byte `0x2e` + RVA32), dentro do fluxo xdata do `__CxxFrameHandler4` (102 unwind infos em RVA 0x286000–0x287000) — não é uma tabela de thunks chamável; nada referencia nenhum dos dois VAs em nenhum dos 6 módulos.
- **Entradas dos ajudantes de 1º nível (itens 83–85):** `76d80` via thunk ajustador `0x21b5d0` (quem chama o thunk continua DESCONHECIDO); `77742` via `je` de `774e0` em 0x776f3 (cadeia: stub `0x2269d0` → `24290` → `774e0` → `77742` → `115280` ×2); `24290` = destrutor do objecto global em `.data` `0x2b2f70`, via stub `atexit` `0x2269d0`, roda na saída — nome DESCONHECIDO; `33a40` (`InitLocalProcessorOffline`): cadeia completa export `NVMXNCLT_SetObject` (`0x9ab0`) → `0x5b170` → `0x39f20` (`ProcessMediaFile`) → `lea` em 0x3c7de → factory `0x12b50` (ponteiro em `+0x168` de um worker de 0x170 B) → `_beginthreadex` → thread proc `0x16640` (`call *%r12` em 0x167c9). **RESOLVIDO NA 35 (item 92):** o carregador é o addon `.node` `NvBroadcastBackendComm.node` — ver §7.37.
- **Mode do frame-gen (itens 76–78, CORREÇÃO C11):** mapa 0→0, 2→2, senão→1 — modos 0, 1, 2 chegam ao NvVFX, 3 nunca. `16ac60` NÃO é SuperRes — é o slot 2 do Studio Relighting (vtable `0x1802479d0`; slot 1 `16a470` cria "Relighting" + "GreenScreen"); o verdadeiro slot 2 do SuperRes é `16ee30`, sem SetU32 e sem Mode; o controlo de qualidade é `"QualityLevel"` no slot 6 (`+0x188` bruto). Mode do Relighting: `+0x264` booleanizado (0/1); handle do GreenScreen = constante 2 — o Mode 2 só é alcançável aí. **Mode 3 inalcançável em todo o DLL.**
- **Stub Load (item 79):** `11e170` importa ainda `SetDllDirectoryW` (repõe a busca de DLLs no directório Maxine) e `GetLastError` (só se `SetDllDirectoryW` devolver 0, valor descartado).
- **Família lazy completa (item 80):** os 20 nomes NvVFX/NvCVImage resolvem-se pelo seu próprio stub; mais 5 stubs lazy fora da tabela — a família completa é **27**. **C91 (40): a família completa é 64, não 27 (27 NvVFX/NvCVImage + 13 NvAR + 24 cu); `NvCVImage_Alloc` tem 98 sítios/37 funções e `NvCVImage_Dealloc` 148/61, não 20; a tabela falhou `NvVFX_SetImage` (22 sítios) e `NvVFX_SetObject` (2 sítios) — a sub-família NvVFX/NvCVImage é 27, não 25; a aritmética `20 + 5 = 27` é inconsistente (20 + 5 = 25).**
- **Contador 300 (item 81):** em `151410` conta entradas no ramo de re-inicialização (não quadros); o log só dispara quando o contador B==1, uma vez por cada 300 re-inits; nada pára ou repõe no tecto. **CORREÇÃO C18 (35):** o contador A é guardado em registro+0x75a8 mas nunca é formatado — ver §7.37 (item 101).
- **Ghidra — descompilações novas (itens 86–91):** `151410` (Run do frame-gen: multiplicador 2–4, recarrega se as dimensões mudam, contador 300, callback por quadro com timestamps em ns); `12d360` (alimentador FG: "FG Start Streaming", catch-up do BG com tecto de 100 tentativas); `144d80` (roteador: despacho por nome em 8 efeitos, GazeWarp → `graph+0x949`, Relighting regista-se 2×); `141e80` (construtor de grafo, 0x148 B); `142050` (alocador de grafo, valida a camada de saída); `167230` (slot 5 do GazeWarp: liberta o handle `+0x150`, repõe `+0x178→+0x180` / `+0x160→+0x168`, zera `+0x190`/`+0x198`/`+0x1a0`). `1453e0`/`149c80`/`774e0`/`7e120` confirmados (MATCH) — com um **segundo laço no `1453e0`** (0x146102–0x146184, cadeia-padrão sem tabela de ligações) e a chamada ao slot 10 (`*0x50`) depois de cada ligação no `149c80` (caminho de retarget). `774e0` cai em `77742` (sem `ret` próprio, epílogo partilhado em 0x779d5).
- **Varredura de verificação (6/6):** sentinela do raio do Blur, `45ef0`=85 B / `45f50`=1.564 B, executor `1478c0` escreve `+0x50` uma vez, Load Config, vtable do AIGS (9 slots), vtable do GazeWarp (slots 2/5/6 + slot 10 devolve 1, o do AIGS devolve 0).
- **Correcções C11–C17 à 33/32:** C11 — `16ac60` é Relighting, não SuperRes; C12 — VA do P3 errado por 0x200, P3 espúrio; C13 — `0x21b5de` é o `jmp` dentro do thunk `0x21b5d0`, não um thunk; C14 — a nota "zero chamadores" da 33 só cobriu `call` (há entradas via `jmp`/`je`/`lea`); C15 — o `149c80` NÃO chama o `1453e0` (as chamadas em 0x14bb67/0x14bb98 estão em `14b770` e têm o `149c80` como alvo); C16 — o `13c720` atribui o preset na entrada do mapa, não remove; C17 — o rótulo do Ghidra `_Mtx_destroy_in_situ` em `1bacd4` está errado (não é erro da 33).
- **Incidente:** o JDK sumiu a meio da Parte C (reset do rootfs da célula) e foi reinstalado dos `.deb`s em cache — registar em `SETUP_GHIDRA.md` na 35. O agente da Parte C apanhou um erro próprio de transcrição de endereço (região `0x177xxx`); os ficheiros errados ficam marcados como não-evidência.
- **v0.4 (novos):** itens 87–89 em §7.3.

  §7.36. Abertos para a 35: quem carrega o Core e chama os seus exports (addon `.node` no Electron? caminho dinâmico? outro DLL do instalador?); quem chama o thunk `0x21b5d0` (`76d80`); o nome de `24290`; a gama a montante de `"QualityLevel"` do SuperRes; o prefixo de log de R34-7; a nota do JDK em `SETUP_GHIDRA.md`. OTA offline só com decisão do Tonny.

### 7.37 Trigésima quinta rodada (2026-12-04) — quem carrega o Core, o mapa completo da vtable do GazeWarp, o FaceTrack por inteiro e o prefixo do log do contador 300

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA35.md`. Três frentes em paralelo (Parte A: R35-1 quem carrega o Core; Parte B: R35-2/3/4 pendências finas + nota do JDK; Parte C: Ghidra — GazeWarp/FaceTrack). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

- **Quem carrega o Core (itens 92–97) — RESOLVIDO, o pendente maior da 34:** o addon nativo Node **`NvBroadcastBackendComm.node`** (`NvMaxineClient/ui/`, 1.391.104 B, SHA256 `78c8bb42…ea81d`, N-API `napi_register_module_v1`), carregado pelo `main.js` do `app.asar` via `require(backend_node_path)` (115 usos de `backend_comm`; zero ocorrências de `NvBroadcastCore` no asar inteiro, 109 MB — o JS nunca nomeia o Core). O `.node` carrega o Core **dinamicamente** (`LoadLibraryExW` + `GetProcAddress`, sem importação estática) numa thread em segundo plano: loader `0x4e6f0` (monta `<prefixo> + "NvBroadcastCore.dll"`, helper `0x4d2f0`, HMODULE em singleton+0x18, validador `0x4e0b0` retorna −10 se NULL). **7 de 10** exports `NVMXNCLT_*` resolvidos: Initialize `0x57110` (RVA 0x9820, struct `{1, 1000, 1000}`), SetObject `0x502e0` (0x9ab0), GetObject `0x50820` (0x92f0), GetUint64 `0x504c0` (0x9760), SetUint32 `0x50630` (0xa1f0), SetCoreBackendMetadata `0x5e370` (0x9960), Uninitialize `0x4f4b0` (0xa380). `GetUint32` (0x96a0), `SetString` (0xa130) e `SetUint64` (0xa2c0) **não estão no `.node`** — quem as chama continua DESCONHECIDO. Bônus: o filtro de câmera virtual fala com o Core por **memória compartilhada** (`NvMxnCltShmConsumer`); o `.node` também carrega `avatar_profile.dll` pelo mesmo mecanismo.
- **Thunk `0x21b5d0` (item 98) — resolvido como NEGATIVO:** nenhum chamador do thunk em nenhum dos 6 módulos extraídos, em nenhuma forma procurada (0 qwords na faixa, 0 RVA32 de `0x21b5d0`/`0x21b5de` fora do xdata, 0 relocações). A busca **estática** está fechada; restam vtable construída em runtime ou módulo não extraído. Quem chama continua DESCONHECIDO.
- **Nome de `24290` (item 99) — DESCONHECIDO; objeto descrito:** tamanho ≥ 0x30a8 B, não polimórfico (nenhuma escrita de vtable no construtor `0x1f0a0` nem na base `0x20aa0`, objeto zero-inicializado em `.data 0x2b2f70`), padrão MSVC "magic static" (guard `0x2c2bc8`, stub atexit `0x2269d0`, 5 sítios), acessor `0x2e520` com **133 call sites** — o singleton central do Core (sessão/engine principal, dono de pipelines, áudio, config global e notificação de display — interpretação não provada).
- **SuperRes (item 100):** slot 6 `16f5e0` tem exatamente 5 ops NvVFX — **QualityLevel e Strength são os ÚNICOS controles de parâmetro**. Validador de Strength `170ab0`: clamp [0, 1], NaN → 0.5 (logs 0x17/0x1a/0x1e). **Default da fábrica (`0x13c18e`): QualityLevel = 0x15 = 21, Strength = 0.5f.** Slot 3 copia `settings+0x2a0` cru (sem clamp). **Range upstream DESCONHECIDO** — nenhum escritor provado de `settings+0x2a0` (candidato não provado em `0x5b170`, +0x2a0 = 1, sem vínculo estabelecido) **[CORREÇÃO C28 (36, item 138):** o candidato foi REFUTADO — o `0x5b170` é o worker do SetObject (handler de configuração de vídeo/frame de saída da chave 36) e o `0xfec0` é um stub de 3 bytes, não memcpy. Ver §7.38.**.
- **R34-7 (item 101, CORREÇÃO C18):** o contador total A é guardado em registro+0x75a8 mas **nunca é formatado** por nenhum código do DLL; `0x18022a7f8` não é tabela de formato — é o argumento "file" (string vazia) de todos os 9 sítios de `18fcb0`. Linha viva exata (sink `0xd150` registrado no load): `W2026-12-04 20:36:17.123456 ( 1234) [WARN] [OFEFCT] Frame-gen loading model on the FRAME path (expected at effect-enable)` — nem A, nem o id 316, nem o file aparecem. Fallback (sem sink): `W20261204 20:36:17.123456 1234:316] [OFEFCT] …`.
- **Vtable do GazeWarp (itens 102–107) — mapa completo 15/15:** 0=`13b790` destrutor (ordem vtable → slot 5 → `+0x160` → preset → base → delete; **C19:** o Ghidra escreve `param_1 + 0x2c`, o assembly prova `nó+0x160`), 1=`166f00` criar-efeito-se-nulo via `154e10` = `NvAR_Create` lazy (o efeito vive no `nvARPose.dll`; o Core só guarda o handle `+0x150`), 2=`1672a0` configurar, 3=`13cd00`/`4=`13caa0` setter/getter `EyeSizeSensitivity` (clamp 2–6, padrão 3, sujo `+0x1ac`, byte `+0x1ad` copiado de `reg+0x40` — papel DESCONHECIDO **[RESOLVIDO na 36, item 127:** `+0x1ad` = `EnableLookAway` — ver §7.38.**), 5=`167230` libertar, 6=`168a60` Run, 7/8/11/12=`fec0` (retorna 0), 9=`128680` `NvCVImage_Dealloc(nó+0x70)`, 10=`31770` retorna **1** (só o GazeWarp; AIGS `11030` retorna 0), 13=`ff20`, 14=`129ce0` escreve dword em `+0x14`. Slots 9/13/14 partilhados com a classe-base (`NvMaxineNode`). **C20:** `11d6f0` = `NvCVImage_Dealloc` (não inicializa); `11d440` = `NvCVImage_Alloc`.
- **FaceTrack (itens 108–112):** vtable própria `0x180247708`, nó 0x858 B, construtor `139a30` (12 tabelas de resolução: 320×180 … 3840×2160; sub-nós FaceBoxDetection `+0x170`, Resize `+0x350`, Upscale `+0x4c8`). Slots 1/2/5 fazem fan-out para os 3 sub-nós. Slot 3 `161990`: bucket 0–3 por fator 1.0–2.0 (limiares 1.42/1.76/2.5; bucket 3 inalcançável por este setter) + `Strength` (0–1, −1→0.5) para um handle em `+0x648` (quem escreve `+0x648` é DESCONHECIDO — R36) **[RESOLVIDO na 36, item 120:** o slot 1 do Upscale (`15cef0`) via `NvVFX_CreateEffect("Upscale", &FaceTrack+0x648)` — ver §7.38.**. Slot 6 `160ed0` (Run): detecção → centro (`cx = x + w*0.5`) → **suavização temporal `161b00`** (anel de doubles, média/desvio-padrão, mistura exponencial α=1/20 ou 1/40, limiares 0.2/0.08) → cache por `(L, A, bucket)` (FNV-1a; `160a30`: 3/4, 2/3, 1/2, 1/3, 1/1) → Upscale/Resize. Slots 7/8: par get/set do bloco de resultados; slot 9: reset por quadro; slot 14 `161920`: preset mais próximo (30/60) — o que o float de entrada representa é DESCONHECIDO.
- **Landmarks e pose (itens 114–116):** `Temporal` = 1 é definido **só pelo Upscale** (slot 2 `15f260`) — P-O5 resolvido; o GazeWarp nunca o toca. **[CORREÇÃO C22 (36ª rodada):** o `Temporal` = 1 é definido pelo slot 2 do **FaceDetect** (`15f260`), não do Upscale — ver §7.38. O item 114 passa a: "Temporal = 1 só no FaceDetect; nunca no GazeWarp nem no Upscale".** **Landmarks fixos em 68** (fábrica escreve `0x44` em `+0x158`; sem caminho para 126). **Normalização pela pose NÃO está no Core:** 0 ocorrências de `quaternion`; só 5 parâmetros de saída NvAR (`BoundingBoxes`, `GazeDirection`, `OutputGazeVector`, `OutputHeadTranslation`, `Image`) — nenhuma rotação; nenhum array de landmarks no Core. O #4 fica estreitado ("vive no `nvARPose.dll`/modelo"), não resolvido.
- **Carregador do `nvARPose.dll` (item 113):** `154740` (env `NV_AR_SDK_PATH` / `USE_APP_PATH` / `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`, `SetDllDirectoryW`, `PathAppendW "\nvARPose.dll"`, `11a650` com verificação de assinatura Authenticode) + getter lazy `1546d0` (10 sítios de chamada).
- **Separação `774e0`/`77742`/`779d5` (item 117) — FEITA e verificada:** 610/659/56 B (iguais ao `.pdata`); tentativa 1 falhou (createFunction por fluxo) e foi recuperada na tentativa 2 com corpos explícitos do `.pdata`. `779d5` é o ajudante partilhado de release por contagem (slots 0/1 da vtable).
- **`faceTracking` é uma definição do utilizador (item 118):** `2e5a0` constrói a lista de efeitos activos a partir das definições (`"CamEyecontact"`, `"strength"`, `"faceTracking"`, `"CamVignette"`, `"CamDenoise"`, `"CamAutoframe"`, `"CamRelighting"`, `"CamBkgremoval"`/`"CamBkgreplace"`, `"CamSuperres"` + `"qualityLevel"`, `"CamFrameGen"` + `"multiplier"`/`"model"`, áudio, `"outputWidth"`/`"outputHeight"`).
- **Vtable `0x1802477a0` é do Transfer (item 119):** hipótese inicial (FaceTrack) corrigida pelo descompilado (`13ba50`: `NvMaxineTransfer::vftable`).
- **Correções C18–C20 à 34:** C18 — o contador A nunca é formatado; `0x18022a7f8` não é tabela de formato (ver item 101). C19 — offset do Ghidra no destrutor `13b790` (`nó+0x160`, não `param_1 + 0x2c`). C20 — `11d6f0` = Dealloc, `11d440` = Alloc (a 34 §3.3.1 conflacionou os dois).
- **Incidentes:** o `7z` tinha sumido do servidor (mesmo reset de rootfs da 34); reinstalado via `apt --fix-broken install` + `p7zip-full` — e o `apt` reinstalou de passagem o OpenJDK 25.0.5.1. A nota do JDK da 34 foi registrada em `SETUP_GHIDRA.md` §5 (R35-5). A Parte C apanhou um erro próprio de transcrição de endereço (`18012e5a0` em vez de `18002e5a0`); o bloco errado fica marcado como não-evidência.
- **v0.4 (novos):** itens 90–93 em §7.3.
- **Regra absoluta nova (Silvio, 2026-12-04 ~20:51):** ao fim de CADA rodada, avisar o Silvio IMEDIATAMENTE, na hora, com o que foi resolvido e a contagem dos 8 DESCONHECIDOS — além do aviso ao Tonny. Registrada no §12, nas duas cópias, junto com esta rodada.

  §7.37. Abertos para a 36: quem escreve `FaceTrack+0x648` e quem chama os slots 7/8/14 do FaceTrack; descompilar `138d00` (tabelas de resolução) e `11c6c0` (carregador do NvCVImage); o papel do byte `+0x1ad` do GazeWarp; fechar o carregador (setter do prefixo singleton+0x8, wrappers `0x5e370`/`0x4f4b0`, máquina de estados `0x57110`, cruzar as tabelas de ponteiros do `.node` com os RVAs do Core — pode fechar o chamador do thunk `0x21b5d0`); o payload SetObject do lado do app para o range de `"QualityLevel"`; o slot 2 e o Run do FaceDetect. OTA offline só com decisão do Tonny.

### 7.38 Trigésima sexta rodada — FaceTrack e FaceDetect fechados, tabelas de resolução, byte +0x1ad, carregador fechado, SuperRes upstream (2026-12-04)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA36.md`. Três frentes em paralelo (Parte A: FaceTrack/FaceDetect; Parte B: `138d00`/`11c6c0`/`+0x1ad`; Parte C: loader/SuperRes). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **FaceTrack `+0x648` (item 120) — RESOLVIDO:** é o handle do efeito NvVFX `"Upscale"`: `FaceTrack+0x648` = sub-nó Upscale (`+0x4c8`) + `0x180`. Único escritor: o slot 1 do Upscale (`15cef0`), via `NvVFX_CreateEffect("Upscale", &handle)`. O slot 3 do FaceTrack (`161990`) lê esse handle e aplica-lhe o `Strength` do utilizador. O `"Strength"` do Upscale tem dois escritores (slot 2 do Upscale, a partir do seu `+0x23c` = 0.5f; slot 3 do FaceTrack, valor do utilizador) — ordem provável: o valor do FaceTrack vence.
- **Slots 7/8/14 do FaceTrack (itens 121–123) — RESOLVIDO:** slot 8 tem um único chamador, `13f850` (copia o bloco de resultados do grafo A para o grafo B; chamado só de `126460`, chamado pelo `ResolutionRetarget` `122460` e por `128fb0` — o bloco é transportado entre grafos durante o retarget/reconstrução, não a cada quadro). Slot 14 tem um único chamador, `14c1b0` ("apply post-process parameter preset", float = `(double)struct[+0x18] / (double)struct[+0x20]`, 4 chamadores; hipótese forte: taxa de quadros 30/60 — não provada). Slot 7 não tem chamador directo: só corre via tail-call do slot 8 (`160a20: jmp *0x38`). **C24:** a hipótese D4 da 35 (executor `14d110` ou Run do GazeWarp `168a60`) está refutada — zero chamadas `*0x38/*0x40/*0x70` em ambos.
- **FaceDetect (itens 124–126) — RESOLVIDO:** vtable `0x180247640` (15 slots). Slot 1 `15ee30`: `NvAR_Create("FaceBoxDetection", +0x130)`. Slot 2 `15f260`: ModelDir → `NvAR_SetString` → `NvAR_SetCudaStream` → **`NvAR_SetU32("NvAR_Parameter_Config_Temporal", 1)`** → `NvAR_Load`; erro `"Error setting face tracking mode"` no passo do `Temporal`. Run `15fe90`: `NvAR_SetObject` Input_Image, binding de primeira corrida do array de caixas (`+0x1d0` ptr / `+0x1d8` flag / `+0x1d9` contagem), `NvAR_Run`. Leitor da caixa `15f230` confirmado como a 35. O FaceDetect só entrega o array de caixas — landmarks (68) e pose vivem dentro do efeito `nvARPose.dll`. **C21:** a 35 rotulou `0x180247640` como "Upscale" — é a do FaceDetect; a vtable real do Upscale é `0x1802475b8`. **C22:** o `Temporal` = 1 é do FaceDetect, não do Upscale (item 114 corrigido). **C23:** o wrapper `155670` resolve `NvAR_SetU32`, não `NvVFX_SetU32`.
- **Byte `+0x1ad` do GazeWarp (item 127) — RESOLVIDO:** é o `EnableLookAway` — slot 2 (`1672a0`, `0x18016805c`) chama `NvVFX_SetU32(handle, "NvAR_Parameter_Config_EnableLookAway", byte)`; erro `"Error setting look away"`. O setter (slot 3) copia `reg+0x40 → +0x1ad`. Assimetria: o reload por quadro no Run (`1696f6`) reaplica só o `EyeSizeSensitivity` — o `EnableLookAway` nunca é reaplicado no Run; só vale quando o slot 2 voltar a correr (rebuild). Quem escreve `reg+0x40` continua por identificar. **(C304 (44): RESOLVIDO — o escritor existe: o caminho do toggle (`SetUint32` caso 8 → `60650` → … → slot 3 `13cd00` → setup `1672a0`) envia lookaway = 1 quando o contacto ocular é ligado; item 926.)**
- **Tabelas de resolução (itens 128–129) — RESOLVIDO:** `unordered_map<(L,A), unordered_map<bucket, (inW,inH,backW,backH)>>` em FaceTrack `+0x138`; 12 chaves (640×360, 640×480, 960×540, 960×720, 1024×576, 1024×768, 1280×720, 1280×960, 1920×1080, 1440×1080, 2560×1440, 3840×2160); razões b0 3/4, b1 2/3, b2 1/2, b3 1/3; `ceil` e arredondamento para par nos buckets 0/1; `(backW,backH)` = projecção de volta — explica os valores "+2 px" (642, 1281, 2562, 1026, 1708). **C25:** a 35 §4.2 misturava chaves e valores e faltava a chave 1024×576. O `138d00` é um insert-em-massa FNV-1a (não calcula nada) — **C26**; o cálculo vive no `160a30` e só corre como fallback. **C27:** nenhum caminho de miss no Run insere no mapa — o mapa nunca é estendido em runtime. Segundo chamador do `138d00`: `0x18013e93d` em `13d790` (tabela byte-idêntica).
- **`11c6c0` (item 130) — RESOLVIDO:** carregador do `NVCVImage.dll`, gémeo do `154740` (env `NV_VIDEO_EFFECTS_PATH`, directório `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\`, sem log de sucesso). Único chamador directo: o getter lazy `11c650` (cache `DAT_1802c4458`), 9 sítios de chamada — tudo o que toca em `NvCVImage` passa por ele.
- **`39f20` (item 131) — RESOLVIDO (parcial):** `ProcessMediaFile` offline; o uso de `"faceTracking"` é a construção da chave para ler a definição. Tangencial ao live. Bónus: `155140` é o wrapper lazy do `NvAR_Load` (cache `DAT_1802c4cb8`, nulo → −11).
- **Carregador fechado (itens 132–136) — RESOLVIDO:** o setter do prefixo (singleton+0x8) ESTÁ isolado — único setter em `0x6a1ef` (função `0x67fb0`), via `0x4d450` (directório do exe que carregou o `.node`), um único call site — **C29**. Caminho final do Core: `...\ui\NvBroadcastCore.dll` — **C30** (a 35 inferiu `...\nv\`); **DISCREPÂNCIA:** o instalador só tem o Core em `NvMaxineClient/nv/` — sem cópia em `ui/` (pendente P1: o instalador copia-o na instalação?). Wrappers: `0x5e370` SetCoreBackendMetadata regista o callback `0x5db50` com `(&callback, 8)`; `0x4f4b0` Uninitialize chama com `(&one, 4)`. Máquina de estados `0x57110`: 14 casos (0–13) + switch interno de drain (códigos 1–13) — mapa completo no relatório. Tabelas de ponteiros do `.node` × RVAs do Core: **negativo** — 14 entradas todas internas ao `.node`, zero VAs/RVAs do Core; o chamador do thunk `0x21b5d0` não está no `.node`. **DLLs não verificados FECHADOS (item 137):** nenhum módulo do payload chama `NVMXNCLT_GetUint32`/`SetString`/`SetUint64` nem referencia `NvBroadcastCore` além do `.node` (36 entradas testadas). Bónus: as duas `opencv_world4100.dll` são builds distintos **(C282 (41): mesmo tamanho, mesma build 4.10.0, mas NÃO byte-idênticas — 5.751 bytes diferem, só PE CheckSum + overlay Authenticode depois de `.reloc`; SHA256 `4e26a644…` vs `f943ac35…`)**.
- **SuperRes upstream (itens 138–140) — RESOLVIDO:** candidato `0x5b170` **REFUTADO** — é o worker do SetObject (handler de configuração de vídeo/frame de saída da chave 36, payload de 80 bytes), não SuperRes; **C28:** o `0xfec0` é um stub de 3 bytes (`33 c0 c3`), não memcpy. Mapa chave→tamanho do SetObject do Core (`0x9ab0`) completo (chaves 24/38/61 directas ao worker; desconhecida → −40; tamanho errado → −41/−42) e dispatch do worker `0x5b170` (chaves 4–87, 34 entradas; único chamador `0xa105`). O remetente do payload da chave 36 é o case 7 da máquina de estados (`0x5788a`). **O app NÃO envia QualityLevel:** 0 ocorrências no renderer JS, no `main.js` e no `.node`; `qualityMode` é um booleano (padrão false) nos defaults de relight; o único QualityLevel em toda a cadeia é o default de fábrica 21 do Core (item 100). O range upstream permanece DESCONHECIDO.
- **Correções C21–C30 à 35:** C21 — vtable `0x180247640` é do FaceDetect, não do Upscale (Upscale = `0x1802475b8`). C22 — `Temporal` = 1 é do FaceDetect (item 114). C23 — `155670` = `NvAR_SetU32`. C24 — D4 refutada. C25 — tabelas: 4 sub-entradas de 5 dwords; falta a chave 1024×576; "+2 px" são `backW`. C26 — `138d00` só insere; o cálculo é do `160a30`. C27 — o mapa nunca é estendido em runtime. C28 — `0xfec0` é stub, não memcpy; `0x5b170` refutado. C29 — setter do prefixo isolado (`0x6a1ef`). C30 — caminho final `...\ui\`, não `...\nv\`.
- **v0.4 (novo):** toggle de lookaway só na reconstrução; detecção com `Temporal` = 1; buckets de resolução como lookup + fallback racional; carregador com fallback de caminho — itens 94–97 em §7.3.
- **#4 estreitado:** landmarks (68) e pose vivem dentro do efeito `nvARPose.dll` — o FaceTrack/FaceDetect só entregam o array de caixas; a normalização pela pose dentro do modelo continua sem evidência.

  §7.38. Abertos para a 37: escritores de `grafo+0x1a0/+0x1a8` (float do slot 14 — confirmar/refutar a hipótese fps 30/60); descompilar o copy-ctor `13d790` e o chamador `13fc00`, o papel/nome de `126460`, o byte `+0x108` do grafo; o escritor de `reg+0x40` (origem do `EnableLookAway`) e se o executor volta a correr o slot 2 depois de uma mudança de parâmetro; a discrepância `ui\` vs `nv\` do caminho do Core (script NVI2); o chamador do thunk `0x21b5d0` via vtables/COM em `.data`; o range de `QualityLevel` (docs públicos do Maxine SDK, senão limite permanente do app); o nome de `24290`; o tipo da struct do argumento da thread do loader; o helper `0xf66bc`; o mapa chave→remetente das 16 call sites directas de SetObject; a origem do ModelDir do slot 2 do FaceDetect. OTA offline só com decisão do Tonny.

### 7.39 Trigésima sétima rodada — fps 30/60 provado, copy-ctor do FaceTrack, reconcile do grafo, executor não re-executa o slot 2, caminho do Core fechado, thunk inalcançável, QualityLevel, MTC Core, mapa SetObject 19/19, ModelDir até ao slot 2 (2026-12-04/05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA37.md`. Três frentes em paralelo (Parte A: grafo/lookaway; Parte B: caminho/thunk/QualityLevel; Parte C: R37-7). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **fps 30/60 (itens 141–144) — RESOLVIDO:** o float do slot 14 é o fps (num/den do formato de entrada); o slot 14 (`161920`) é um selector de preset por vizinho mais próximo com chaves 30 e 60 (29,97 → 30; 59,94 → 60) — **fecha a metade aberta do item 122 da R36**. Writers de `grafo+0x1a0/+0x1a8`: `122460` (ResolutionRetarget) e `125c70` (init do processador local), ambos copiando em qword `grafo+0x114/+0x118` para o bloco de preset em `grafo+0x188`. Layout do struct de formato de 0x80 bytes em `grafo+0x108`: inW/inH em `+0x10c/+0x110`, fps num/den em `+0x114/+0x118`, outW/outH em `+0x11c/+0x120`, `+0x1c` = 21 (QualityLevel), `+0x20` = 0.5f (Strength); `122200` é o getter de fps; `grafo+0x230` = contagem de quadros de 5 s (`fps * 5.0`). Cadeia completa: app JS → .node (caso 7) → SetObject(36, 0x50 B) → worker `0x5b170` caso 36 → `singleton+0x3058/+0x305c` → `33830` → `7d800` (reconfiguração live) → `115310` → `12cd70` → `122460` → `121d30` → preset → `14c1b0` → slot 14. **(C286 (42): o caso 36 do worker escreve no singleton `DAT_1802b2f70`, não na sessão de 0x928 B.)**
- **Copy-ctor e reconcile (itens 145–148) — RESOLVIDO (excepto o nome do campo `+0x00`):** `13d790` É o copy constructor do FaceTrack (reconstrói tabelas de resolução e sub-nós do zero, zera handles, delega a cópia de estado a `160b40`); `13fc00` é o cloner (único chamador `0x1801291b3` em `128fb0`). `126460` É o orquestrador de reconcile/rebind do grafo (três modos: fresh/incremental/resolution-retarget; sincronização inter-grafos via `13f850`; nome candidato `NodeGraphRetention::reconcile`). `grafo+0x108` = campo `+0x00` do struct de formato; é 0 no caminho live (ctor `20f90` zera, `33830` nunca escreve, `076bc0` preserva) — nome/semântica exacta DESCONHECIDA. **C35 (38):** existe um builder — `12b5b0` (BackgroundSourceSwap) escreve 1 em dois sítios (`12b90c`, `12c3f1`); `+0x00` é um flag de origem (0 = câmara live, 1 = fonte de fundo); o nome C++ continua DESCONHECIDO. `20f90` (ctor do struct de formato): defaults `+0x1c = 21` (QualityLevel) e `+0x20 = 0.5f` (Strength) — confirma o default de fábrica do SuperRes (R35 item 100).
- **EnableLookAway e executor (itens 149–152) — PARCIAL:** o setter do slot 3 é `13cd00` (`13ccc0` é um wrapper diferente, chama `1668f0`); `reg+0x40` (EnableLookAway) viaja como `registo+0x58` nos registos de preset de 0x2c0 bytes, default 0 (off) — **writer de um valor não-zero DESCONHECIDO** (empacotamento no .node addon). O executor **NÃO** re-executa o slot 2 após mudança de parâmetro: `14d110` só chama slots 11/12, `1478c0` só o slot 6 (Run), o Run do GazeWarp reaplica só o `EyeSizeSensitivity`; o slot 2 só re-executa num reconcile completo — **v0.4 item 94 CONFIRMADO**. Consumidor do flag `nó+0x10` do GazeWarp: DESCONHECIDO (suspeita: gating no setup genérico). **C41 (38):** a suspeita está invalidada — os 514 sítios não são wrappers de setup de nó (`0xc7510` é descodificador de áudio do Media Foundation); o consumidor continua DESCONHECIDO. **(C304 (44): o writer de lookaway ≠ 0 existe — é o toggle, que envia 1; ver item 926. A conclusão 'writer DESCONHECIDO' desta secção fica corrigida.)**
- **Caminho do Core (item 153) — RESOLVIDO:** o script NVI2 (`NvMaxineClient.nvi`, linhas 121/122/193) ACHATA `ui\` e `nv\` num único directório — exe, Core e `.node` ficam lado a lado em `%ProgramFiles%\NVIDIA Corporation\NVIDIA Broadcast`; não há `ui\` instalado. **C31:** a hipótese da R36 item 133 ("ou o instalador copia o Core para `ui/` ou o load falharia") está errada nas duas pernas. **C32:** a premissa do v0.4 item 97 muda — o exemplo deixa de ser "o instalador copia para ui/" e passa a ser "o instalador achata o layout; o loader assume que o Core está ao lado do exe"; a recomendação (resolver a partir do exe COM fallback) mantém-se.
- **Thunk `0x21b5d0` (item 154) — FECHADO como inalcançável a partir do Core:** zero referências estáticas (qword, `lea`, `.pdata`, `.data`, COM); os 140 thunks irmãos também não têm referências **(C92 (40): o regex estrito encontra 202 sequências, não 140 — nenhum subconjunto natural reproduz 140; a conclusão mantém-se)**; o alvo `0x76d80` = libertar o objecto via `115280` e depois `free` do holder (entrada de vtable de destrutor/`Release` de classe com herança múltipla). O único hit dword é coincidência dentro de xdata (região já fechada como espúria na R34). Os 38 exports do Core têm zero exports COM. Se algum dia aparecer um chamador, será noutro DLL, não neste. **(38, item 176):** varredura de 28 módulos do instalador — zero referências; fora do Core também fechado.
- **QualityLevel (item 155) — RESOLVIDO:** enum público do VFX SDK — valores válidos 0–4, 8–11, 12–15, 16–19, 21, 23 (reservados 5–7, 20, 22); default de fábrica 21 = `STREAMING_MEDIUM`, confirmado no Core (factory `0x13c18e`, setup `0x16f5e0` → `NvVFX_SetU32("QualityLevel", 21)`); o default de fábrica (`0x13c18e`) escreve `+0x188`. **C44 (38):** o VSR slot 3 (`0x170c30`) também escreve `+0x188` (QualityLevel) e `+0x18c` (Strength, com clamp [0,1]); o setup não valida/clampa o QualityLevel. **C45 (38):** a afirmação de que nenhuma escrita em `+0x188` estava numa função de slot de vtable está errada — o slot 3 é o writer e o slot 4 (`0x16ee10`) é o getter. A chave `"qualityLevel"` (minúscula) só existe no caminho offline (`ProcessMediaFile`). Modos streaming exigem GPU Ampere+ (User Guide) — GPU-only, referência/bónus para o PC do Tonny.
- **MTC Core e thread offline (itens 156–157) — PARCIAL/RESOLVIDO:** o objecto central do MTC Core (`0x2b2f70`, dtor `0x24290`) tem o papel totalmente caracterizado — inicialização real `0x36d70` ("Entering Maxine Core initialization", "MTC Core initialized"), threads `0x2b450` (janela oculta `DisplayAdaptorNotiWindow` + `RegisterDeviceNotificationA`), `0x36cd0` (refresh de GPU), `0x377d0` (perf monitor), `0x36d50` (`0x33830`), telemetria `0x344c0`/`0x347e0`, fallback OTA `0x3e480`, melhor GPU `0x2d9a0`, 33 MB em `+0x2f10` — mas o **nome C++ continua DESCONHECIDO** (pista não provada: `NvMxnClt_CoreMain`, via `NvMxnClt_CoreMain_MediaFileIOWrapper`) **(C58 (39): improvável por meios estáticos — singleton não-polimórfico, sem nome RTTI; ver item 212)**. Struct de 0x170 B do argumento do thread offline: cadeia `NVMXNCLT_SetObject → 0x5b170 → 0x39f20 → factory 0x12b50 → _beginthreadex → 0x16640 → 0x33a40` (InitLocalProcessorOffline); layout completo (timestamp QPC, hasAudio/hasVideo, video config 0x80 B, audio config 28 B, vector de registos de 0x2c0 B movido, contexto offline 0x90 B com lista+vector, singleton, fn pointer); trampolim `0x16610`. **É o thread offline de arquivo de mídia, não o loader live.**
- **Helper CRT e mapa SetObject (itens 158–160) — RESOLVIDO:** `0xf66bc` = `__acrt_GetModuleFileNameA` (CRT VS2019), chamado por `_configure_narrow_argv` (`0xea47c`) — não é código do app nem do loader. Mapa chave→remetente das **19** SetObject directas do `.node` fechado 19/19 (JS: `IsUserAuthenticated`→38, `processMediaFile`→75, `stopProcessMediaFile`→77, `InvokeCameraSetting`→50, `SendPerfEvent`→60, `SendCrashEvent`→61, `SendClickEvent`→64, `SendMcpEvent`→86, `SendStreamDeckEvent`→87, `StartAudioDump`→73, `StopAudioDump`→74; internas: NativeMediaPreview 80/81×6/82). **C33:** a decomposição da R36 estava errada — 29 = 8 + 1 + 1 (tail) + 19 directas, não 8+1+4+16; tamanhos incluem `0x00` e `0x60`. **C34:** as 19 chaves são imediatos, não campos de struct. Bónus: tabela effectId→tipo do `.node` — **`eyeContact` = tipo 8** **(C207 (40): a coluna 'tipo' não é campo de tabela — é a saída do switch de `processMediaFile`; o qword `+8` guarda outros ints pequenos)**.
- **ModelDir (item 161) — PARCIAL:** cadeia até ao slot 2 fechada — FaceDetect slot 2 e GazeWarp slot 2 recebem o ModelDir como `param_3` (string) → `NvAR_SetString("NvAR_Parameter_Config_ModelDir", …)`; FaceTrack slot 2 (`0x160d30`) faz fan-out com cópias da string para FaceDetect/Upscale/Resize. Mas **o chamador do FaceTrack slot 2 e a origem do VALOR da string são DESCONHECIDOS** (não hardcoded no Core; não no `global_config.*` verificado; não nas 19 SetObject directas; linker `0x149c80` chama slots 1/5/9/10 mas não o 2; 514 sites `call *0x10(%reg)` **triados por função na 38 (itens 183–185)** — chamador não encontrado; varredura JSON completa sem chave ModelDir; origem do VALOR excluída de .node, SetObject, `global_config.*`, worker `0x5b170` e máquina de estados do .node).
- **Correções C31–C34 à 36:** C31 — instalador não copia o Core para `ui/` nem o load falharia (layout plano). C32 — premissa do v0.4 item 97 corrigida (instalador achata o layout). C33 — SetObject: 29 = 8+1+1+19, não 8+1+4+16. C34 — chaves das directas são imediatos.
- **v0.4:** item 94 CONFIRMADO (item 151); item 97 com premissa corrigida (C32); nenhum item novo — a lição nova é o padrão "default sensato embutido + enum documentado + validar o range antes de aplicar" (item 155) e o fps fluir da config da app para o preset (item 144).

  §7.39. Abertos para a 38: semântica/nome do campo `+0x00` do struct de formato (`grafo+0x108`); writer exacto de `registo+0x58` (lookaway não-zero) no .node addon; consumidor do flag `nó+0x10` do GazeWarp (wrappers de setup genérico, ex. `0xc7510`); `136910`/`1377c0`/`137460`/`1376b0` (registo do preset no singleton da superfície de entrada); `12b5b0` (origens restantes do struct de formato); valores exactos de fps enviados pela app (30/1 vs 30000/1001); chamadores de `122200`; chamador do thunk `0x21b5d0` fora do Core (outros módulos do instalador ou trace em runtime, fora de escopo); slots 2/3 do nó VideoSuperRes (`0x16ee30`/`0x170c30`); custom actions `SetInstallDirPermissions`/`RunTimeConfig`; nome C++ do singleton `0x2b2f70` (candidato não provado `NvMxnClt_CoreMain`) e os singletons `0x30e50`/`0x31180`; membros internos da struct de 0x170 B; campos dos payloads `SendPerfEvent` (60), chave 81 e `StopAudioDump` (74); **chamador do FaceTrack slot 2 + origem do VALOR do ModelDir** (triar os 514 `call *0x10`; varrer todas as chaves JSON; checar máquina de estados/worker); limitação do Ghidra local (9 endereços falham em `createFunction` apesar do `.pdata`). OTA offline só com decisão do Tonny.

### 7.40 Trigésima oitava rodada — `+0x00` = formato de fundo, singleton da superfície de entrada, BackgroundSourceSwap, fps 30/1 provado, slot 3 do VSR escreve QualityLevel, thunk fechado em todo o instalador, Ghidra 8/9 resolvido por projeto fresco (2026-12-04)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA38.md`. Três frentes em paralelo (Parte A: grafo/formato; Parte B: lookaway/ModelDir/fps; Parte C: thunk/VSR/singleton/payloads/Ghidra). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. Diretrizes novas do operador aplicadas (22:34 corrigir/confirmar/registrar tudo; 22:35 arquivo absoluto; 22:36 arrumar os MDs) — ver §12.

- **`+0x00` do struct de formato (itens 162–164) — SEMÂNTICA RESOLVIDA, nome C++ DESCONHECIDO:** o builder é `12b5b0` (BackgroundSourceSwap), em dois sítios (`12b90c` struct na pilha, `12c3f1` directo em `sessão+0x80`), sempre o valor 1. `+0x00` é um flag booleano de origem — 0 = formato da câmara live, 1 = formato da fonte de fundo; 7 consumidores censados (`122460`, `122eb0`, `123c50`, `126460` ×4, um invertido em `127344`). Todos os outros 8 call sites de `121d30` apenas copiam/preservam `+0x00`; `sessão+0x310` é uma cópia guardada de `sessão+0x80`. **C35:** o candidato da 37 ("formato/preset ainda não vinculado") está refutado. **C36:** `121d30` copia `+0x6c` E `+0x6d`, e não copia o dword de gap `+0x24`.
- **Singleton da superfície de entrada (itens 167–171) — RESOLVIDO:** `136910` = registador das superfícies do preset **(C225 (40): 136910 é o alocador INICIAL das 4 imagens de staging do pós-processador — chamado de `126460` e de `137c10`; `1377c0` é só limpeza do bitset)** (4× `NvCVImage_Alloc` BGRA/U8, fill de preto opaco `0xff000000` via `cuMemsetD32Async`); **C37:** tem 3 chamadores, não 2 (`137c10` é o terceiro). `1377c0` = limpeza do bitset (único chamador `126460`). `137460` = registador tudo-ou-nada de surface specs de 20 B (só kind 7/VIGNETTE na prática; **C38**); `1376b0` = limpeza do vector de entradas de 24 B (o "double Dealloc" não é bug — `NvCVImage_Dealloc` zera o struct). Layout do singleton consolidado (vector de 16 B, bitset `+0x18`, 5 imagens `+0x38/+0x78/+0xb8/+0xf8/+0x168`, stream `+0x1c8`, flag `+0x1d0`, mutexes); `+0x58` é `imagem1+0x20`, o ponteiro do buffer de píxeis (**C39**); bitmask de tipos em `126460` = bits **1, 4, 6, 7, 12, 19** (**C40**).
- **(CORRIGIDO — ver C50/C55) BackgroundSourceSwap (itens 172–173) — RESOLVIDO (com sub-pendências):** `12b5b0` (5.347 B) é o worker de troca da fonte de fundo, chamado de PushVideoFrame `12b070` via o trampolim `0x115300`; fluxo completo (caminho principal + alternativo, thread de fundo `0x16610`, estados 2=running/3=error. **C61 (39):** `0x16610` é o trampolim genérico de arranque de `_beginthreadex` (par `{obj, fn}` de 16 B no heap), não um proc de thread específico., blob de presets de 0x2b8 B com QualityLevel=21 e Strength=0.5f, `076000` = merge de presets, `076bc0` = cópia do struct. **C55 (39):** `076000` é insert de `std::unordered_map` (FNV-1a), não merge/aplicação de presets. **C50 (39):** `076bc0` não é cópia de 256 B — copia 9 dwords `+0x00..+0x20`, um contentor em `+0x28` e campos até `+0x78`.). Quem escreve `sessão+0xc/+0x10` a montante continua DESCONHECIDO.
- **fps (item 174) — RESOLVIDO (transporte + omissão):** os valores são `selectedResolution.framerateNumerator/Denominator` do JS, passados verbatim (setter `0x55d00` → caso 7 → SetObject(36) → `singleton+0x3058/+0x305c` → preset); omissão da app 30/1; **(C286 (42): o caso 36 escreve no singleton, não na sessão.)** não há nenhuma constante 30000/1001 em nenhuma camada **(C93 (40): ERRADO em parte — a constante 30000 ocorre 5× como timeout/campo de struct (fns `0x2af0`, `0x2b30`, `0x12f330`, `0x191760` ×2), nunca como fps; 1001 ocorre 0×; a conclusão (fps 30/1) mantém-se)**. O valor por câmara depende da enumeração do dispositivo (só captura live).
- **Getter de fps (item 175) — RESOLVIDO:** `122200` tem exactamente 2 chamadores directos (`122460`, `1286a0`); `125c70` não o chama.
- **Lookaway (item 165) — DESCONHECIDO:** nenhuma string `lookAway` no Core, no `.node` nem no JS; o packer do `.node` nunca o constrói; o registo é construído a zero e o lookaway permanece 0 em todos os efeitos activos. `13cd00` (único writer de `registo+0x58`) não foi descompilado — pendente para a 39. **C48 (39):** `13cd00` NÃO é writer de `registo+0x58` — é o slot 3 do GazeWarp (setter de EyeSizeSensitivity); o padrão `cmp *(%r8+0x58),%r8b` não existe em lado nenhum do DLL.
- **Consumidor de GazeWarp `nó+0x10` (item 166) — DESCONHECIDO:** **C41:** a premissa de que os 514 sites são wrappers de setup de nó está ERRADA (`0xc7510` é descodificador de áudio do Media Foundation); **C42:** o espaço de pesquisa correcto é a cadeia de setup do GazeWarp.
- **Thunk fora do Core (item 176) — RESOLVIDO (negativo):** zero referências em 28 módulos do instalador (opencv, NVI2, VAD ×2, filtro da câmara virtual ×2, Electron, SwiftShader — o único hit é um ponteiro próprio do SwiftShader). Dentro e fora do Core, fechado.
- **Slots 2/3 do VSR (itens 177–178) — RESOLVIDO:** slot 2 (`0x16ee30`) = init/load (guarda stream `+0x18` e ModelDir `+0x190`, `NvVFX_Load`; não escreve `+0x188`); slot 3 (`0x170c30`) = parameter setter E ESCREVE `+0x188` (QualityLevel) e `+0x18c` (Strength, clamp [0,1]) — **C44:** "só o factory escreve QualityLevel" está ERRADO (o default 21 pode ser sobreposto em runtime; nenhum sender encontrado — item 140 da 36 mantém-se); **C45:** "nenhuma escrita em `+0x188` está numa função de slot" está ERRADO (slot 3 é o writer, slot 4 `0x16ee10` é o getter). Chamador do slot 3 entre 132 sites não isolado (39).
- **Custom actions (item 179) — RESOLVIDO:** `SetInstallDirPermissions` (SDDL `D:(A;CI;GA;;;WD)` via `SetNamedSecurityInfoW`) e `RunTimeConfig` são só permissões/config; o DLL não tem import `CopyFile`.
- **Singleton `0x2b2f70` (item 180) — PARCIAL:** nome C++ continua DESCONHECIDO (candidato `NvMxnClt_CoreMain` não provado); **C46:** `0x30e50`/`0x31180` NÃO são singletons — são handlers de chegada/remoção de adaptador de display; o dtor `0x24290` nunca faz join da thread de telemetria `+0xf708` (join pré-dtor).
- **Struct de 0x170 B (item 181) — PARCIAL:** campos de `+0x98` nomeados (`bnr`/`rec`/`studio_voice`/`bnr_strength`/`bnr_rec_strength`/`rec_strength`=`min(...)`); **C47:** `+0x18` é uma config combinada de media source, não "video source config"; strings de `+0x18`, `shared_ptr` `+0x70/+0x78` e `+0xd0` sem nome; `0x7d390` = `initAudioProcessorOffline`.
- **Payloads (item 182) — PARCIAL:** chave 74 nomeada (`stopAudioDump` `+0x00`, `stopLocalAudioDump` `+0x38`); chave 60 com papéis caracterizados mas nomes literais DESCONHECIDOS; chave 81 com origens e enum de estado 1–6 mapeados, nomes literais DESCONHECIDOS.
- **FaceTrack slot 2 / ModelDir (itens 183–186) — DESCONHECIDO/PARCIAL:** chamador do slot 2 **ENCONTRADO na 39 (item 203): `0x144d80`**, dispatcher por nome de efeito chamado pelo linker `149c80` em 4 sítios; origem do VALOR **RESOLVIDA na 39 (item 208):** sistema OTA (`0x130ad0`/`getOTAPaths` → static 15×260 B → blob no grafo via `126460` → `144d80` → slot 2 → `NvAR_SetString`); varredura JSON completa (`0x2c9f0` só lê `av_stream_dump_config`; `0x19aec0`/`0x91840` só thresholds e `effect_processor_type`) — nenhuma chave ModelDir; origem do VALOR excluída de .node, 19 SetObject, `global_config.*`, worker `0x5b170` e máquina de estados; não há equivalente live do loop de callback offline `0x7e120` tipo 2 — init live por descompilar por inteiro (39).
- **Achados laterais salvos na hora (itens 187–189, diretriz 22:34):** `151410`/`1517c0` chamam o slot 2 do próprio nó frame-gen com a string em `+0x188`; `0x16a070` é ele próprio um slot 2 de pai. **C54 (39):** é o slot 2 do **Vignette** (vtable `0x247950`).; `0x91840` lê só `effect_processor_type`; packer do `.node` começa em `0x51ca0`, não `0x51c40` (**C43**).
- **Ghidra (item 190) — PARCIAL:** re-import fresco + re-análise resolveu 8 dos 9 endereços da 37 (só `0x9820` persiste — código válido, zero xrefs, janela `0x9600–0x9aaf` não descoberta. **C68 (39):** era erro de endereço (`18009820` em vez de `180009820`); com os VAs correctos o analisador já tinha criado as funções (nomes/símbolos/tamanhos = `.pdata`); a região tem 303 rótulos sem gap > 0x40.); regra nova em `SETUP_GHIDRA.md` §8: tentar primeiro num projecto fresco antes de declarar indescompilável; projecto fresco por rodada; `ghidra_proj_r33` só como modelo.
- **Alvo `0x76d80` (item 191) — RESOLVIDO (negativo mantém-se):** nenhum chamador directo além do thunk; nenhuma vtable noutro módulo confirmada.
- **Correções C35–C47 à 37/36/35:** C35 (builder de `+0x00` existe; flag de origem); C36 (`121d30` copia `+0x6c` e `+0x6d`, não `+0x24`); C37 (`136910` tem 3 chamadores); C38 (array de `137460` só kind 7 — auto-correcção da Parte A); C39 (`+0x58` = `imagem1+0x20` — auto-correcção); C40 (bitmask bits 1, 4, 6, 7, 12, 19 — auto-correcção); C41 (514 sites não são wrappers de nó); C42 (premissa da R38-3 invalidada por C41); C43 (packer do .node em `0x51ca0`); C44 (slot 3 do VSR escreve QualityLevel); C45 (slot 3 é writer, slot 4 é getter); C46 (`0x30e50`/`0x31180` não são singletons); C47 (`+0x18` = config combinada de media source).
- **v0.4:** nenhum item novo — reforços: (a) fps flui da config da app com omissão 30/1 verbatim — validar os ranges no setter (o Core não valida o QualityLevel no slot 6); (b) preencher o buffer composto a preto opaco após (re)alocar; (c) registo de preset tudo-ou-nada; (d) flag de origem do formato (0 live / 1 fundo) como padrão útil.
- **#4 estreitado:** a origem do ModelDir (que aponta para onde a pose vive) foi excluída de todas as fontes verificáveis — a pose continua dentro do `nvARPose.dll`/modelo, fora do instalador.

  §7.40. Abertos para a 39: nome C++ do campo `+0x00` e writer de `sessão+0xc/+0x10`; writer de lookaway ≠ 0 (`13cd00` por descompilar); consumidor de GazeWarp `nó+0x10` (vtable de `0x16a070`); chamador do FaceTrack slot 2 e origem do VALOR do ModelDir (init live `128fb0`/`12b5b0` por inteiro; `GetModuleFileName`); chamador do VSR slot 3 (walker `16390`); nome C++ do singleton `0x2b2f70` e nomes literais das chaves 60/81/74 e de `+0x18`/`+0xd0`; G13/G7/G9 (verificações); G14/G15/G20; papéis de `076000`/`1206f0`/`122370`/`0x16610`/`19e4f0`; causa exacta do Ghidra em `0x9820`; segunda confirmação do range do QualityLevel; valor de fps por câmara, latência real e v0.4 (só o teste live no PC do Tonny); reconstrução da numeração 1–48 (G18). OTA offline só com decisão do Tonny.

### 7.41 Trigésima nona rodada — ModelDir RESOLVIDO (OTA), chamador do FaceTrack slot 2 ENCONTRADO, `0x9820` era erro de endereço, QualityLevel com 2ª confirmação, G7/G9/G18 fechados (2026-12-04/05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA39.md`. Três frentes em paralelo (Parte A: grafo/lookaway/slot 2, Ghidra `ghidra_proj_r39a`; Parte B: ModelDir/nomes/papéis, Ghidra `ghidra_proj_r39b` + `ghidra_proj_r39b_fresh`; Parte C: roteiro/`0x9820`/QualityLevel/numeração, Ghidra `ghidra_proj_r39c` + `ghidra_proj_r39c_fresh`). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #4 estreitado: a cadeia do ModelDir está fechada de ponta a ponta; a pose em si continua dentro do `nvARPose.dll`/modelo.

- **Origem do VALOR do ModelDir (item 208) — RESOLVIDA (sistema OTA):** o valor é uma string de caminho por efeito que vem do sistema OTA da NVIDIA, resolvida uma vez por dispositivo numa tabela de 15 slots × 260 caracteres (`MAX_PATH`) dentro de um objecto magic-static (`0x1802ac400`, getter `0x130a30`), copiada por inteiro para cada novo objecto de grafo, e despachada por nome de efeito na (re)inicialização do nó. `0x130ad0` (init OTA, via guarda `0x130aa0` a partir de `0x122230`) constrói 6 registos OTA (`nvbcast`, `nvbcast_vfx_gs`, `nvbcast_ar_fd`, `nvbcast_vfx_lld`, `nvbcast_ar_gw`, `nvbcast_vfx_rl`) **(C280 (41): o `getOTAPaths` é `0x130ad0`; `0x11c000` é o entry helper de OTA, que valida e delega a `0x11b760`)** e chama `0x11c000` (`getOTAPaths`), que preenche o blob de 15 slots; slot 0 = directório base do SDK, slot 1 → GreenScreen, slot 4 → FaceTrack/FaceBoxDetection, slot 7 → Denoising, slot 8 → Gaze/Vignette/VSR, slot 14 → Relighting. `0x126460` (reconcile, em `0x127114`) copia o blob inteiro de 0xf3c B para cada novo objecto de grafo em `+0x129` **(C210 (40): o destino da cópia do blob é o node-manager (`*(grafo+0x58)`), não o grafo)** e põe o flag `+0x128 = 1`. **C56:** o blob de presets de 0x2b8 B NÃO é a fonte do valor (só tem escalares). **C57:** a avenida `GetModuleFileName` está refutada — os 5 sítios do Core + 4 do `.node` estão todos contabilizados e nenhum constrói um caminho de modelo (item 210). Isto fecha os itens 183/185 da 38 e a metade "origem do valor" do item 161 da 37.
- **Chamador do FaceTrack slot 2 (item 203) — ENCONTRADO: `0x144d80`, dispatcher de slot 2 por nó.** Chamado pelo linker do grafo `149c80` em 4 sítios **(C244 (40): só 2 são em `149c80` (`0x14a413`, `0x14b144`); os outros 2 são em `1453e0` (`0x145922`, `0x146156`))**; despacha pelo nome do nó em `nó+0x08` (string RTTI) via `13cad0` (strcmp) e passa o campo de grafo correspondente como `param_3` ao slot 2 do nó (`+0x539` FaceTrack/FaceBoxDetection **e Vignette (slot 4)**, `+0x22d` GreenScreen, `+0x949` Gaze/VSR (slot 8), `+0x845` Denoising, `+0xf61` Relighting) **(C245 (40): Vignette → `+0x539`, VideoSuperRes → `+0x949`; o resumo anterior punha Vignette em `+0x949` por erro (B1.4))**. A string escolhida é copiada para uma `std::string` na pilha (`007f00`) antes da chamada — **o ModelDir é copiado em todos os níveis; "passado sem cópia" está refutado**. O slot 2 do FaceTrack (`160d30`) reencaminha para os 3 sub-nós (`+0x170`/`+0x4c8`/`+0x350`) e não guarda ModelDir (C59). **C62:** o `param_1` de `144d80` é o objecto de grafo/sessão **(C211 (40): CORRIGIDO — o `param_1` de `144d80` é o node-manager, não o grafo)**, e o seu flag `+0x128` é posto pela cópia do blob de `126460` **(C83 (39): o flag do grafo é posto por `126460`; o descritor de contexto de ligação de 24 B é escrito pelo próprio `149c80`)**. Chamadas de slot 2 são indirectas por registo — o grep ingénuo `call *0x10(%reg)` encontra zero em código de grafo (item 204).
- **Lookaway (itens 196–199) — cadeia completa, writer FECHADO como negativo na R40 (C76, item 353):** `13cd00` é o slot 3 do GazeWarp (setter de EyeSizeSensitivity: clamp −1→3, <2→2, >6→6; escreve `nó+0x1a8`, `nó+0x1ac = 1`, `nó+0x1ad = param_2+0x40`, `nó+0x10 = 0`), NÃO é writer de `registo+0x58` (**C48** — o padrão `cmp *(%r8+0x58),%r8b` ocorre zero vezes no DLL). `0x132dc0` não é um limite de instrução (está a meio do `lea` em `0x132dc2`); `1322e0` é o pop do QueueManager (**C49**). Header do registo mapeado (item 198): registos de efeito têm 0x2c0 B, `+0x00` = dword do tipo de efeito, `+0x08..+0x2c0` = blob de parâmetros. Cadeia completa: `param+0x40` → slot 3 `13cd00` → `nó+0x1ad` → slot 2 `1672a0` → NvAR `EnableLookAway`. O writer de lookaway ≠ 0 continua DESCONHECIDO (candidato não provado: `registo+0x58` = `blob+0x50`, na região zerada por `memset`) **(C76 (40): o candidato `registo+0x58` = `blob+0x50` tem o OFFSET ERRADO; e o lookaway foi FECHADO como negativo — nenhum escritor ≠ 0 existe em todo o Core, item 353)**. **(C304 (44): INVERTIDO — o lookaway É enviado (=1) pelo caminho do toggle; 'nenhum escritor ≠ 0' valia só para o caminho preset/reconcile; item 926.)**
- **Formato / `rsp+0x128` / trampolim (itens 192–195):** `rsp+0x128` em `12b5b0` é o campo `+0x38` (tamanho) do contentor embutido do próprio struct de formato, zerado incondicionalmente por `076bc0` — o gate do blob é constante-verdadeiro no caminho principal (**C50**). `076bc0` NÃO é uma cópia de 256 B (9 dwords `+0x00..+0x20`, contentor em `+0x28`, campos até `+0x78`). Chamadores do trampolim `0x115300` ENCONTRADOS (item 194): `0x79e80`/`0x79ea0`, via accessor do singleton `0x2e520` → `0x1802b2f70`. Nome C++ de `+0x00` e writer de `sessão+0xc/+0x10` continuam DESCONHECIDOS (item 195) — só o ctor da sessão ou um trace em runtime os dariam.
- **Vtables (itens 200–202):** `0x16a070` é o slot 2 do **Vignette** (vtable `0x247950`), não de um nó pai do GazeWarp (**C54**). Mapa completo das 12 vtables de nós lido da `.rdata` com RTTI — 15 slots cada; **a AIGS tem 15 slots, não 12** como a 35 afirmava (**C51**). `15e5e0` não aparece em `core_dis.txt` — fantasma de dessincronização do objdump; o slot 2 real do GazeWarp é `1672a0` (**C53**). Consumidor de GazeWarp `nó+0x10` continua DESCONHECIDO (só escritas `= 0` conhecidas, pelos setters de slot 3).
- **VSR slot 3 (item 206) — chamador continua DESCONHECIDO:** 132 sítios `call *0x18` triados (72 funções), zero em código de grafo, zero no worker `0x5b170`. `16390` NÃO é um walker — é um helper de inserção de stream `std::basic_ostream` (strings "ios_base::badbit/failbit/eofbit set", ~300 call sites) (**C52**); o script de sonda `Disasm16390.java` falha a compilar (pacote errado do `Disassembler` no Ghidra 12.2).
- **Nomes / singleton / struct 0x170 B (itens 211–213):** avenida RTTI FECHADA para o nome do singleton — a classe é não-polimórfica (o ctor `0x1f0a0` não escreve vtable), nenhuma classe `NvMxnClt_CoreMain` existe no RTTI (**C58**). Censo de chamadores de slot 2 corrigido: `0x10a960`/`0x10ae00`/`0x10dc70` são walks de buckets de unordered_map, não chamadores de slot 2 (**C67**); `0xf1cef` por resolver. Copy/move ctors dos sub-structs (`0x20c50`/`0x20d00`/`0x20e70`) resolvidos por desmontagem manual — o Ghidra falha neles mesmo em projecto fresco (**C64**). Strings de `+0x18`, pointee do `shared_ptr` e `+0xd0` sem nome; dword `+0x18` de `+0x98` sem nome.
- **Papéis restantes (itens 214–221):** `0x16610` = trampolim genérico de arranque de `_beginthreadex` (par `{obj, fn}` de 16 B no heap) (**C61**). `0x19e4f0` = release refcounted com sync de stream CUDA quando o tracing está activo; classe do objecto DESCONHECIDA. `076000` = insert de `std::unordered_map` (FNV-1a), NÃO "merge/aplicação de presets" (**C55**). `04e1b0` = crescimento/alocação de vector; `1206f0` = insert de `unordered_map<int, valor de 24 B>` (contrato DESCONHECIDO); `122370` = submit do queue-manager; `1285a0` = cópia de registo 0x2b8 B + fixup de tamanho de saída do VSR — o seu `param_3` é o registo de ORIGEM, não toca no bitset (**C63**). Campos do singleton: `+0x138/+0x140` vector de `NvCVImage*`, `+0x150/+0x158` segundo intervalo (tipo DESCONHECIDO), `+0x168` 5.ª imagem; **`+0x30` = contagem de bits do bitset** (**C66**). `0x151410` = FrameGeneration::ProcessFrame (multiplier clamp [2,4], contador 300); `0x1220d0` = **destrutor** do FrameGeneration, não ctor (**C65**). `0x1453e0`/`0x149c80` = (re)inicializadores do grafo; `0x13fc00` = duplicação do FaceTrack. Quatro carregadores de DLL (nvAR/NVCVImage/nppidei/nppig) partilham o slot 0 do static como directório base do SDK (item 209).
- **`0x9820` (itens 222–224) — RESOLVIDO: era um erro de endereço, não uma limitação do Ghidra.** As sondas usavam `18009820` (8 dígitos) em vez de `180009820`. Com os VAs correctos o analisador já tinha criado as funções com nomes, símbolos e tamanhos iguais ao `.pdata` (303 rótulos na janela 0x9600–0x9ab0, sem gap > 0x40). A sonda `Probe9820b.java` prova os dois lados: `DECOMPILE OK` nos endereços correctos, o erro exacto da 38 reproduzido nos errados (**C68–C70**). `NVMXNCLT_InitializeMaxineThinClientCore` descompilado: valida `param_1 != 0`, exige `param_2 == 0x28` (40 B), delega a `0x36d70` (item 223; **C69:** o nome é `...InitializeMaxineThinClientCore`, não `...Initialize`). Janela de exportações 0x9600–0x9ab0 mapeada (10 exports NVMXNCLT); **o DLL tem 38 exports, não 26** (**C74**, coordenador). **C75 (coordenador):** o enquadramento "mesma classe que `0x9820`" da Parte B está errado; a classe de dessincronização genuína mantém-se para `0x16390`/`0x16610`/`0x20c50`/`0x20d00`/`0x20e70`.
- **Roteiro (itens 225–240):** G13 parcial — despacho de blending no host mapeado (registrador `1567e0`, 15 kernels; despachador `0x134470`; OverZero/OverConstant `1562f0`; modos 2=Multiply / 7=DarkenAlpha) + semântica "over" documentada (NvCVImage API Guide: src-over-bg/constante, fonte não pré-multiplicada, alfa do destino intocado); fórmula exacta por píxel DESCONHECIDA (vive no SASS; PTX 8.7/sm_52 existe no fatbin mas sem `.entry` dos kernels de composite; sem `cuobjdump`/`nvdisasm` no servidor); âmbito corrigido — os kernels de composite são o compositor de fundo, NÃO o blend do remendo ocular. G7 FECHADO — números do STED verificados contra o artigo (DenseNet, 128×128, 5 blocos, growth 32, bottleneck 2×2, embeddings 1024/16×2/16×3, λR=200 λF=20 λPL=5 λEC=2 λD=2, PatchGAN 70×70/14×14, GazeCapture 1.474 participantes) **e refutados como números do Maxine** (remendo único 256×64, ~4M imagens, 25% sintéticas) (**C72**). G9 FECHADO — desenho de oclusão verificado (flag `DetectClosure` on/off, default On AR SDK / 0 NIM, nunca ajustado pelo Broadcast; sem limiar numérico no executável). G14 parcial — papel dos 3 IDs NvAPI refinado (resolvidos em `0x19a0c0` via `nvapi_QueryInterface`, globais `0x2d5468`/`0x2d5488`/`0x2d5490`, ramo `ebx==0 → Initialize` / `ebx==1 → mistério(1)`; VAs corrigidos: `0x18019a0f3`/`0x18019a171`/`0x18019a18b` — **C71**); nomes continuam DESCONHECIDOS. G15 sem novidade (3 hipóteses inalteradas). G20 parcial — negativo reforçado (sem limites de duração/tamanho no instalador; "file too large" é entrada genérica do CRT; sem `NvVFX.dll` no servidor). QualityLevel com 2ª confirmação independente (VFX Python Bindings IntEnum + VFX SDK 1.3.0 PDF §8 — mesma tabela; reservados 5–7, 20, 22; default 21 = STREAMING_MEDIUM) e ausência de tabela no Core provada ao nível da instrução (valor carregado em bruto de `+0x188` e passado a `NvVFX_SetU32`; só o retorno é verificado — itens 236–237). G18 FECHADO como veredicto negativo — numeração 1–48 NÃO reconstruível (235 subsecções R2–31, 205 marcadores RESOLVIDO, nenhuma granularidade dá 48; item 238). Pendências de teste live registadas (item 239).
- **Correções C48–C75 à 38/37/36/35:** C48 (`13cd00` não é writer de `+0x58`); C49 (`132dc0` não é limite de instrução; `1322e0` é pop do QueueManager); C50 (`076bc0`/`rsp+0x128`); C51 (AIGS tem 15 slots); C52 (`16390` não é walker); C53 (`15e5e0` é fantasma); C54 (`0x16a070` é slot 2 do Vignette); C55 (`076000` é insert de mapa); C56 (blob de presets não é fonte do ModelDir); C57 (avenida `GetModuleFileName` refutada); C58 (`NvMxnClt_CoreMain` improvável por meios estáticos); C59 (FaceTrack não guarda ModelDir); C60 (VAs de strings — offsets crus ≠ VAs); C61 (`0x16610` é trampolim genérico de `_beginthreadex`); C62 (`144d80` recebe o objecto de grafo; `+0x128` posto por `126460`); C63 (`1285a0` não toca no bitset); C64 (`0x20c50`/`0x20d00`/`0x20e70`/`0x16610` são funções `.pdata` válidas; o Ghidra falha nelas mesmo em projecto fresco); C65 (`0x1220d0` é o destrutor do FrameGeneration); C66 (`+0x30` é a contagem de bits do bitset); C67 (`0x10a960`/`0x10ae00`/`0x10dc70` são walks de buckets de mapa); C68 (`0x9820` era erro de endereço); C69 (nome da exportação `NVMXNCLT_InitializeMaxineThinClientCore`); C70 (conclusões da sonda R38 substituídas); C71 (VAs dos IDs NvAPI + sítio `0x19a0c0`); C72 (entrada 128×128 do STED não é a entrada do Maxine); C73 (ficheiro `r39c_decompiled_9820_neighbors.txt` espúrio — auto-correcção da Parte C); C74 (coordenador: 38 exports, não 26); C75 (coordenador: `0x9820` era erro de endereço, não dessincronização).
- **v0.4:** nenhum item novo — reforços: (a) resolver os caminhos dos modelos uma vez no arranque e passá-los por cópia a cada efeito (o Broadcast copia a string em todos os níveis); (b) validar o range no setter do nosso lado antes de aplicar (o Core passa o QualityLevel em bruto a `NvVFX_SetU32` sem validação de gama); (c) o blending Maxine verificável é o despacho do compositor de fundo (src-over-bg/constante, fonte não pré-multiplicada, alfa do destino intocado) — o nosso blend de remendo ocular continua a ser uma máscara suave por olho; (d) a oclusão é um único flag on/off, nunca ajustado pelo Broadcast — a nossa guarda de oclusão de dois sinais continua a ser a única defesa mensurável; (e) não usar os números do STED como especificação do modelo embarcado.
- **#4 estreitado:** a cadeia do ModelDir está agora fechada de ponta a ponta (OTA → static 15×260 → blob no grafo → despacho `144d80` → slot 2 → `NvAR_SetString`); a pose em si continua dentro do `nvARPose.dll`/modelo, fora do instalador.

  §7.41. Abertos para a 40: writer de lookaway ≠ 0 (origem de `param+0x40`; identidade de `0xc3bf0`); consumidor de GazeWarp `nó+0x10` + writer de `+0x10 = 1`; chamador do VSR slot 3 (`170c30`); `0xf1cef`; contratos de `0x136910`/`0x121000`/`0x128380` e de `0x1206f0`; nomes de `+0x18`/`+0xd0`, do dword `+0x18` de `+0x98` e das chaves 60/81/74; nome C++ do singleton `0x2b2f70` e classe do objecto de `19e4f0`; writer de `sessão+0xc/+0x10` e nome C++ de `+0x00`; writers dos sub-nós do FaceTrack e helpers `161f80`/`15b9c0`; classe de dessincronização do Ghidra + correcção do `Disasm16390.java`; fórmula SASS dos kernels de composite e slots OTA 2/3/5/6/9–13; fps por câmara, latência real e v0.4 (só o teste live no PC do Tonny). OTA offline só com decisão do Tonny.

### 7.42 Quadragésima rodada — Lookaway FECHADO como negativo, chamador do VSR slot 3 ENCONTRADO (`14c1b0`), contratos de `136910`/`121000`/`128380`/`1206f0` resolvidos, `0xf1cef` é dispatcher de jump-table, `+0xd0` é o struct de formato, gateway MCP mapeado, cooldown de latência é 120 s (não 60 s) (2026-12-05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA40.md` (§0–§2). 51 frentes em paralelo (A–AY). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **Lookaway (item 353) — CORRIGIDO na R44 (C304):** o veredicto 'FECHADO como negativo' valia só para o caminho preset/reconcile; o lookaway **É** enviado (=1) pelo caminho do toggle (`SetUint32` caso 8 → `60650` → `88c80` → `8f610` → slot 3 `13cd00` → setup `1672a0` → `NvAR_SetU32("NvAR_Parameter_Config_EnableLookAway")` → `NvAR_Load`; item 926). O candidato da R39 (`registo+0x58` = `blob+0x50`) tinha o OFFSET ERRADO (C76).
- **Chamador do VSR slot 3 (itens 247/358) — ENCONTRADO: `0x14c1b0`.** `0xf1cef` (item 249) é dispatcher de jump-table de 6 vias, sem loop (C77).
- **Contratos resolvidos (itens 254/350, 255/357):** `136910`/`121000`/`128380` (reconcile) e `1206f0` = insert de `unordered_map<int,24B>` (semântica parcialmente fixada); `+0xd0` é o struct de formato.
- **Gateway MCP local mapeado (`127.0.0.1:18100–18109`).**
- **Cooldown de latência é 120 s, não 60 s (C94, item 411):** o portão em `1286a0` exige `(now_ns − last_ns)/60.000.000.000 >= 2`; a R13 leu o comparador como '> 1'.
- **Correções C76–C277** (ver índice §4); itens 241–690.
- **Nota de síntese (R41):** as secções da Rodada 40 faltavam nos 4 mestres — a síntese da R40 (relatório de 50 linhas, só §0–§2) nunca as acrescentou. Acrescentadas agora na síntese da R41 (§7.42/§10.59/§4.42 + nota R40 no PIPELINE + linhas R40/R41 no ANALISE §12). O relatório da R40 não foi editado (história congelada).

  §7.42. Abertos para a 41: F1 (pesos no instalador), F2 (OTA: quando/para onde), F3 (offline: NvAR_Load/ModelDir), housekeeping (C76–C277 + A1–A11), OLHOS (foco nos olhos, L1 adiantado + P1). Itens de teste live no FIM DA FILA (A16).

### 7.43 Quadragésima primeira rodada — Os olhos são um invólucro fino em volta de um efeito fechado (patch único 256×64, regenerado — não deslocado); nenhum peso no instalador; OTA dispara 1× na primeira inicialização do Core; offline falha seco sem os modelos (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA41.md`. Cinco frentes em paralelo — OLHOS (prioritária), F1, F2, F3, housekeeping. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #4 estreitados, não resolvidos.

- **OLHOS (itens 691–709) — a cadeia dos olhos:** o quadro entra inteiro no FaceTrack, que detecta o rosto, suaviza o centro e entrega um quadro recortado/reescalado; o GazeWarp entrega-o **inteiro** ao efeito `GazeRedirection` dentro do `nvARPose.dll`; tudo o que é olho — landmarks, pose 6DOF, normalização, recorte, rede — acontece lá dentro. O Core nunca vê um landmark nem calcula um deslocamento: só liga buffers, passa 7 parâmetros e lê de volta vetores que ninguém no Core lê. **O recorte é um único remendo 256×64 px com os dois olhos juntos**, cortado do quadro já normalizado pela pose (blog NVIDIA 2023-01-12; negativo no Core: zero `256`/`64`). Landmarks da região: esquema público iBUG 68 pontos — olho direito 36–41, olho esquerdo 42–47; centros = média de (37,38,40,41) e (43,44,46,47) — esquema público, **não verificado dentro do Core** (parcial, item 698). **Não há fórmula olhar→px no host:** o vetor de olhar (2 floats) é saída, não entrada; o decoder **regenera** o patch inteiro; o efeito reduz-se progressivamente e desliga-se além dos limiares (olhar 20°/30°, cabeça pitch 15°/25°, yaw 25°/30°, docs NIM). GazeWarp Run `168a60` verificado por assembly (1.211 instruções); `NvAR_Run` tem só 2 chamadores no Core (FaceDetect, GazeWarp); mutex global com timeout 5.000 ms (fluxo pós-timeout RESOLVIDO na R42, C287: o timeout NÃO loga — stringstream construído e destruído sem logger — o Run continua em `1696ea` e o `ReleaseMutex` é incondicional, fail-open). Tradução CPU: 9 acções no relatório §3.0, para o `CHECKLIST_NOSSO.md`.
- **F1 (itens 710–723) — nenhum peso no instalador (CONFIRMADO):** nova listagem `7z l` (283 entradas = 265 arquivos + 18 diretórios, 733.905.263 B); varredura de 17 extensões de modelo: 0 ficheiros; 26 DLLs por secção + entropia (máx. 7,11 em `.text`); `.nv_fatb` = 5 módulos PTX 8.7 + 5 cubins (kernels CUDA, não pesos); pacote "NvModels" é o downloader OTA; `FeatureVersionList.txt` lista 9 pacotes v0.8.0 sem ficheiro local. **C282:** as duas cópias do `opencv_world4100.dll` não são byte-idênticas (mesma build 4.10.0; 5.751 bytes diferem — só PE CheckSum + overlay Authenticode).
- **F2 (itens 724–738) — OTA:** o Core nunca baixa nada. Gatilho de vídeo = primeira inicialização do Core (`0x36d70` → `0x3e480` → `0x122230` → `0x130aa0` → `0x130ad0`, 1× por processo); gatilho de áudio = primeira validação do processador de áudio; quem baixa é o utilitário `NvBroadcastInstallerOTAUtility.exe`, na instalação. Caminhos via `nvngx.dll` (`NVSDK_NGX_OTA_UPDATES_GetPath`, registo `NGXPath`/`FullPath`); 6 registos de vídeo → slots 0, 1, 4, 7, 8, 14; nenhuma URL no Core nem no utilitário. **C278:** `ar_gw` → slot 8 (+0x828), `vfx_rl` → slot 14 (+0xe40). **C279:** nome de exibição `"NVIDIA MaxineThinClient Dependency DLLs"`. **C280:** `0x11c000` é o entry helper de OTA; o `getOTAPaths` é `0x130ad0`. **C281:** driver mínimo 572.61 (double, qword `0x4081e4e147ae147b`).
- **F3 (itens 739–752) — offline:** nenhum slot 2 salta o `Load` com `ModelDir` vazio (a guarda salta só o `SetString`); o offline **não tem carregador próprio** — usa o mesmo `setEffectCombinations` do live (`ProcessMediaFile → … → 0x144d80 → slot 2 → Load`); falha de vídeo é fatal, falha de áudio = bypass. O offline precisa, por ordem: GPU RTX, DLLs do SDK carregáveis, diretórios de slot OTA (0/1/4/7/8/14), ficheiros de modelo (nomes DESCONHECIDOS do lado do Core). Tabela NvCV completa extraída da cópia do Core a `0x11d0b0`; 0x13 é código próprio do Core, não NvCV.
- **Housekeeping:** lote C76–C277 + auditoria A1–A11 fechado (261 verificações, 0 falhas); 46 linhas §4 truncadas reparadas, 53 continuam (D2, R42); índice duplicado substituído por ponteiro; **C283:** vtable FaceTrack adjudicada — 15 entradas (slots 12–14 = `0xfec0`, `0xff20`, `0x161920`); **C284:** a afirmação da síntese da R40 sobre as linhas "60 s" era falsa — a correcção foi feita agora pelo lote da R41.
- **Correções C278–C284** (ver índice §4); itens 691–753 (49 por inteiro, 14 parciais).

  §7.43. Abertos para a 42: F4–F5 + listagem da R41 §6 (F2 11 alvos, F3 4, F1 4, OLHOS D-OLHOS-3/4/5, housekeeping D2/D4/D5; follow-up: 9 traduções CPU para o `CHECKLIST_NOSSO.md`). Itens de teste live no FIM DA FILA (A16).

### 7.44 Quadragésima segunda rodada — Instalador vs instalado por censo (265 = 117 + 144 + 4 órfãos); 0 pesos no payload, conclusão formal; handshake Verify resolvido; mutex sem log; ninguém lê as saídas do olhar (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA42.md`. Seis frentes em paralelo — F4+F5, §6 F1/F2/F3, OLHOS, D2, D4+D5, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #3 estreitados, não resolvidos.

- **F4+F5 (itens 754–773) — instalador vs instalado + 0 pesos (CONFIRMADO, 2.ª verificação):** stub SFX 7-Zip genérico de 2010, config vazia (20 B), cauda Authenticode 10.682 B; payload re-confirmado (283 entradas, 0 diffs de tamanho/CRC em 284 blocos vs R41); **censo com fecho aritmético 265 = 117 instalados + 144 só-instalação + 4 órfãos** (o 4.º é novo: `skillspector-baseline.yaml` — C290); ordem MSVCRT → VAD → VC → Client → Models (OTA) → `--wmb` → LaunchApp; sub-pacote fantasma `NvMaxineDependencies`; OTA ~1,5 GB orçados, quem baixa é o utilitário na instalação; **`skipotadownload=true` registado, leitor DESCONHECIDO**; **C289:** `vc_redist` é local no payload, não download externo; mapa final por camada; a instalação também apaga (71+ deletes, inclui o utilitário OTA que vivia em `NvVirtualCamera\`); veredicto formal F5: **0 pesos no payload** (20 padrões de extensão, 0 ocorrências; `.nv_fatb` = kernels CUDA; ressalva da `NVPrxy32.dll` fechada na mesma rodada pela S6-2); segundo par "mesmo tamanho, bytes diferentes" (`MaxineThinClientExt.dll`, CRCs `18EFB36F` vs `A0FEBC20`).
- **§6 F1/F2/F3 (itens 774–792) — listagem da R41 §6:** diff exacto da overlay opencv (121 ranges, 5.751 B: 3 B CheckSum + 5.748 B de certificado); **`NVPrxy32.dll` verificada por secção** (1.060.976 B, 6 secções standard, nenhuma de peso — fecha o item 714); 5 `.hdr` todos `#?RADIANCE`; `.bin` fechado pelo limite G16; exports NvAFX confirmados por byte read (`NvAFX_Load`/`NvAFX_Run`); campos `u32?` do GetPath = padding (+0x18 real, significado DESCONHECIDO); dword 113 estreitado (1 = base, 113 = modelo); **handshake Verify RESOLVIDO** (a extensão espera; Core e utilitário só criam + sinalizam `_0`; mismatch real é por-feature, não por-GPU; struct+0x70 = 0 provado); slots OTA 2/3/5/6/9–13 nunca tocados (4 sites `+0x129` adjudicados como áudio); static +0x04=−1 é valor inicial (sentinela deviceIndex=−1, inferência); wstrings 1/2 sem dono; **mic profiles + origem do `model_path` RESOLVIDOS** (`0x111240` Init, 4 ramos; `0x10efb0` scan de `.trtpkg`; `"UpdateMicProfilesOTAPath"` é só log); nomes de modelo por slot = scan em runtime, sem nomes fixos; produtor do +19 = cópias verbatim (bytes 0x98–0x9F sem semântica); ModelDir default do NvVFX DESCONHECIDO; `vfx_rl` — hipótese 3 (manifesto antigo) é a mais forte; `skipotadownload` sem leitor (só o motor NVI2); GetPath-download dentro do `nvngx.dll` DESCONHECIDO; duas listas do utilitário (`nvbcast_*` 10 vs `nvbroadcast_*` 8).
- **OLHOS (itens 793–801) — os 3 restos da R41 fechados:** **D-OLHOS-4: o mutex NÃO loga** (stringstream construído e destruído sem logger — C287 corrige o item 706; o Run continua em `1696ea`, `ReleaseMutex` incondicional — fail-open); timeout não distingue `TIMEOUT`/`ABANDONED`/`FAILED`; **D-OLHOS-5: `19d0d0`/`19e650` = wrappers CUDA com trace** (`cudaEventRecord`/`cudaStreamWaitEvent`), `13ce60` = sync de streams por quadro, `16a26c` = rótulo no Run da `NvMaxineVignette` (a vinheta segue o rosto); **D-OLHOS-3: ninguém lê as saídas do GazeWarp fora do Core** (negativo com a cadeia completa: `.node` só pede `0x53`/`0x54` = `GetPreviewState`/`CopyPreviewFrame`; `main.js` 932 strings, 0 de olhar; asar 0 ocorrências); **C288:** o payload tem 1 ficheiro `.node`, não 7.
- **Housekeeping:** D2 — **53/53 linhas §4 reparadas, 0 truncadas restantes** (índice md5 `78766974…`); **D4: `memSpace` é 1/0/1/2, tabela CAS1 correcta (C285)**; **D5: o worker caso 36 escreve no singleton, não na sessão (C286)**; CHECKLIST — as 9 traduções CPU do OLHOS §7 entraram no canónico (md5 `5f61b271…`); cópias `teste-02/` e `upload-organizado-rust/docs/` sincronizadas.
- **Correções C285–C290** (ver índice §4); itens 754–801 (37 por inteiro, 11 parciais); 9 itens parciais da R41 passaram a por inteiro (706, 713, 714, 721, 730, 731, 735, 737, 748).

  §7.44. Abertos para a 43: L2+L3 + listagem da R42 §6 (F4+F5 9 alvos, §6 7+1, OLHOS R43-1/2/3, D2 H-D2-2, D4+D5 P-AS9 + nome do singleton). Itens de teste live no FIM DA FILA (A16).

### 7.45 Quadragésima terceira rodada — Por que 68 landmarks e por que QualityLevel 21; listagem da R42 §6 fechada; provedor CUDA resolvido; D-OLHOS-2 fechado; fade e matriz provados negativos no Core (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA43.md`. Seis frentes em paralelo — L2, L3, LISTA-A, LISTA-B, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados, não resolvidos.

- **L2 (itens 802–816) — por que 68 landmarks:** o 68 nasce num só lugar — literal `0x44` no ctor embutido do GazeWarp, na fábrica `13bbc0` (`movl $0x44,0x158(%rbx)`); propriedade `NvAR_Parameter_Config_Landmarks_Size` do AR SDK (aceita 68 ou 126); 68 = esquema Multi-PIE/iBUG 300-W, a variante menor — o efeito só precisa de pose + olhos, os 58 pontos extra do 126 custam inferência sem mudar a pose nem o patch; campo `nó+0x158` escrita 1×/leitura 1×; enviado por `NvAR_SetU32` no setup e falha **aborta** o setup; zero buffers de landmarks no Core; 126 não existe no Core; item 698 estreitado (índices 36–47 inverificáveis no Core). **C301:** "68 ou 126" no MAPA/ANALISE/PLANO = valores do SDK, não escolha do cliente.
- **L3 (itens 817–837) — por que QualityLevel 21:** 21 = `STREAMING_MEDIUM`, modo do VFX SDK para webcam/streaming, o equilibrado da família (23 é o máximo); cravado a literal em 7 sítios independentes, sempre com `Strength = 0.5f`; **ninguém decide em runtime nesta build** — sem UI, config, preset ou mensagem do app; único emissor ao NvVFX é o setup do VSR `0x16f5e0` (condicionado à dirty flag `+0x1b0`); slot 3 `0x170c30` escreve `+0x188` sem validar; dispatcher `0x14c1b0`; rota `SetObject` chave 65 → `0x64cc0` latente, sem remetente nesta build; bundle do renderer existe (`main.9a096b52.js`, QualityLevel 0×); `qualityMode` bool não mapeia para QualityLevel; notificação "quality-drop-lowend-GPU" é aviso, não mudança automática; mapa `CamSuperres`: {2,21}→"performance", {4,19,23}→"quality"; **C291:** preset builder `0x8f610` = 3.653 B, não ~57 KB; **C292:** caveat do item 307 fechado (bundle existe); **C293:** escritores de `+0x188` são fábrica + slot 3, defaults 21 do struct de formato têm 3 ctors; **C294:** pergunta (9) parcialmente fechada — init live `0x114da0` descompilado (654 B).
- **LISTA-A (itens 838–846) — 8 resolvidos, 1 DESCONHECIDO (slot dirs):** `skipotadownload` é leitura morta (literal existe em UTF-16LE, `0xec98c`; valor lido, nunca testado — download corre sempre que o gate RTX+driver ≥572.61 passa); `FeatureVersionList.txt` só em `--offline`, utilitário lançado sem argumentos, `install`=1 por omissão; `RunTimeConfig` + `SetInstallDirPermissions` resolvidos (SDDL `D:(A;CIOI;GA;;;WD)(A;CIOI;GA;;;AC)`, `auto_launch_on_reboot` em `global_config.json`); duas `MaxineThinClientExt.dll` diferem só em CheckSum + 560 B de certificado (mesmo código, assinado 2× com 9 s); `NvMaxineDependencies` resto de template inerte; `DownloadUrl` metadado de fallback NVI2, `MSVCRTExt.dll` não descarrega nada; ramo `else` de `copyNvStreamerConfigFiles` morto, sem `onError`; `RTXVoiceRemovalWarningMessage` só em 2 idiomas (0x0404, 0x0422), string morta. **C295–C300.**
- **LISTA-B (itens 847–870) — triagem das 46 perguntas do §0(f):** são **5 wstrings**, não 3; Unregister recebe 18 registos (rl/stdvoice NÃO ficam por desinstalar — S6-19 refutada); **memSpace RESOLVIDO** — header público `nvCVImage.h` (0=CPU, 1=GPU, 2=PINNED); **CAE4↔CAO2 RESOLVIDO** — mesmo `std::deque<double>` em FaceTrack+0x7e8; singleton: DESCONHECIDO provado irrecuperável (censo RTTI: 293 TDs, 558 COLs, 240 vtables); `0x155670` wrapper de `NvAR_SetU32`, DLL `nvARPose.dll`; **GazeWarp+0x1a8=EyeSizeSensitivity (int)**, +0x1ad=EnableLookAway; **CSTMGR RESOLVIDO**: estados 1=Listening, 2=Processing, 3=Playback, estado 4 não existe (rejeita id∉{1,2,3} com −5002); X1 resolvido como negativo; init live `0x114da0` descompilado (654 B); writer de sessão+0xc/+0x10 = o próprio ctor (valor 0); triagem: 44 únicas — resolvidas 7, negativas 4, estreitadas 4, ainda abertas 29 (antes da LISTA-A e do OLHOS).
- **OLHOS (itens 871–890) — os 3 restos da R42 fechados:** provedor CUDA essencialmente resolvido — Core usa só Driver API (`cu*`) de `nvcuda.dll` via `LoadLibraryExA`; ctor `1adda0` exige CUDA ≥12.0; carregador `1a1c90` usa `cuGetProcAddress_v2`; sonda de string vazia distingue stub (0x22=34); tabela 446 sítios/361 símbolos; wrappers são `cuEventRecord`/`cuStreamWaitEvent`; 26 métodos JS mapeados no init do `.node`; `captureNativeMediaPreviewFrame` re-encoda o último quadro em BMP data URL (teto 128 MB); gateway: 22 ficheiros, 0 ocorrências de gaze/GetObject; **D-OLHOS-2 FECHADO**: setter slot 3 `13cd00` (clamp 2–6, defeito 3, `-1`=defeito); fade NEGATIVO no Core (20.0f/25.0f 0 ocorrências); matriz de normalização NEGATIVA no Core (15 `NvAR_Parameter_*`, sem matriz); **C302:** delta do asar 4.724.580 estava CERTO; `/tmp/r42_main.js` e `/tmp/r42_effectService.js` são fatias a offset bruto; `main.js` verdadeiro SHA `193b549d…`. **(C314 (44): 446/361 reconciliados como 444 resoluções versionadas (359 nomes base) + GetProcAddress inicial + sonda; item 999.)**
- **CHECKLIST:** 22 entradas novas [ ] + 3 por referência (R42: 5 novas + 1 ref; R43: L2 5, L3 5, LA 2, OLHOS 5 novas + 2 refs; LISTA-B 0); canónico 290 → 542 linhas, md5 `72ac3589…`; cópias `teste-02/` e `upload-organizado-rust/docs/` sincronizadas; caminho real do espelho teste-02 é `teste-02/CHECKLIST_NOSSO.md` (não `teste-02/indicadores/`, que não existe).
- **Correções C291–C302** (ver índice §4); itens 802–890 (72 por inteiro, 17 parciais); 3 itens parciais da R42 passaram a por inteiro (760, 762, 790); 20 das 44 perguntas únicas do §0(f) resolvidas (16 + 4 negativas) e 6 estreitadas; 18 perguntas ainda abertas.

  §7.45. Abertos para a 44: L4+L5+L6 + listagem da R43 §6 (R44-L3-a…i, D-L2-1…4, LA-1…12, LB-1…6, OLHOS restos: D-OLHOS-6 parcial, D-OLHOS-7, campos da struct GetPreviewState, flag +0x10 do nó GazeWarp). Itens de teste live no FIM DA FILA (A16).

### 7.46 Quadragésima quarta rodada — L4 (ninguém decide 30 vs 60), L5 (dois ligadores, ligação só no reconcile), L6 (o lookaway É enviado — premissa da R40 invertida), LISTA (C301 decidido, item 873 estreitado), OLHOS (GetPreviewState resolvida, stub 36 corrigido), CHECKLIST (61 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA44.md`. Seis frentes em paralelo — L4, L5, L6, LISTA, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados.

- **L4 (itens 891–904) — ninguém "decide" 30 vs 60:** o fps é a taxa do modo de câmara escolhido pelo utilizador (lista de modos do hardware; matcher `_0x865a62`); os 5 presets da UI são todos 30 fps (só constrangimentos iniciais de pré-visualização); o Core quantiza para o preset interno mais próximo no slot 14 do FaceTrack (`0x161920`, tabela exactamente 2 entradas: 30→25/20/30/0.2f/0.08f, 60→50/40/60/0.2f/0.08f; empate fica em 30 via `jbe`). Cadeia completa: JS → `CoreCommApi` (`0x5bae0`) → ctor `0x55d00` caso 7 → state machine `0x57110` caso 7 (struct 0x50 B) → `SetObject(0x24)` → worker `0x5b170` caso 36 (halving de frame-gen, UUID lookup, VSR scan, escreve `singleton+0x3050..+0x305c`) → `33830` → `20e70` → `7d800` → `115310` → `12cd70` → `122460` → `121d30` → `grafo+0x114/+0x118` → `14c1b0` (teste de nome, `den!=0`, `fps=num/den`) → slot 14. Fora de gama: 24→30, 29.97→30, 45→30 (empate), 59.94→60, 120→60, 0→30; `den=0` → o slot 14 não corre; 24/120 não existem em lado nenhum. **C303:** o halving é normalização de frame-gen (`isFrameGenResolution`), não o palpite "resolução VSR ímpar" da R40-AU (AU3.2). Clarificação: o "slot 7" é o caso 7 do .node, não um slot de vtable.
- **L5 (itens 905–925) — dois ligadores, não um; a ligação NÃO é refeita por quadro:** `0x1453e0` (linkGraph, criação/reconfiguração) e `0x149c80` (retargetGraph, saída mudou), chamadores disjuntos, strings de erro distintas; a ligação só acontece no reconcile (`0x126460` → fresh/incremental/retarget → `0x146450`/`0x149230`/`0x14b770` → ligador → commit `0x14d110`), fica guardada como ponteiros `in/out` (`+0x50/+0x58`) em cada nó CHN; por quadro cada efeito lê os ponteiros já ligados. Binding explícito (validação por elo, flag "já inicializado" por nó em config+0xd8, só inicializa o que falta) vs reconstrução linear (cadeia linear + UM buffer temporário partilhado `config+0x20`; último nó `+0x58 = descritor-alvo`). Descritor-alvo (config+0xa0) = `{w,h,format,type,layout,memSpace}` — mapeamento exacto dos 8 args de `NvCVImage_Alloc` (asm autoritativo; o descompilador lê `byte@+6` onde o asm prova `byte@0x18`). Retarget por comparação de descritores (cache config+0x128 + flag pendente +0x140, só limpa no sucesso); só os nós sensíveis à resolução são destruídos e recriados (`vtable+0x50`); tag de log `"[OFEFCT] "` é um typo literal. Config do grafo mapeado (0x00 handle, 0x08 vector<CHN*>, 0x20 temporário, 0x60 destino, 0xa0 descritor, 0xa8 bindings, 0xc0 ids de preset, 0xd8 flags, 0x128 cache, 0x140 pendente, 0x144 preset id); registo hash FNV-1a de 64 bits; nó CHN com 11 virtuais mapeados por papel (nomes irrecuperáveis). Dispatcher de slots `0x14c1b0` corre ANTES de ligar (aspect ratio do FaceTrack por `vtable+0x70`; guarda nº de presets == nº de nós). Caminho rápido de parâmetros `0x129510` só re-despacha slots (preset em falta → 2 "preciso de reconcile"); `0x128fb0` (combinações) e `0x122460` (resolução, com atalho metadata-only). Cinco casos de mudança de elo; dirty flags por dono, só o sucesso limpa. Fail-fast com unlink do nó falho; nunca "usar o quadro anterior" nem "saltar o nó". Commit inter-grafo `0x14d110` (máscara AIGS, resize condicional ao FaceTrack, blur a seguir ao anterior, `0x14cad0` materializa o destino `+0x60`). Inicialização por nome (`0x144d80`, tabela de modelos no graphMgr; o Relighting regista o GreenScreen primeiro); `0x13c9c0` = mesmo reset no commit e no teardown; teardown `0x143cc0`. Três mutexes (reconcile, graph manager, `NBXStreamCaptureMutex` global com nome, timeout 5 s). Parar o grafo = sincronizar o stream CUDA primeiro (`0x19e4f0` → `0x19f290`).
- **L6 (itens 926–941) — a premissa está INVERTIDA: o lookaway É enviado (=1) sempre que o contacto ocular é ligado:** caminho do toggle `SetUint32` caso 8 (`0x5d000`, `mov $0x1,%r8b`) → `60650` ("enableEyecontact", Enable +0x00, EyeSize=3 +0x08, Lookaway +0x114) → `577a0` → `88c80` (só o tipo 8 lê `change+0x114 → struct+0xe60`) → `86ea0` → `8f610` ramo 1 (`blob+0x40 = 1`; `blob+0x3c = 1`) → `92b10` → `8f270` → `7b770` → `7ba20` → `115590` → `130100` → `129510` → `14c1b0` → slot 3 `13cd00` (`nó+0x1ad = blob+0x40`, dirty) → setup `1672a0` envia SEMPRE (`NvAR_SetU32("NvAR_Parameter_Config_EnableLookAway", +0x1ad)`, sem teste ao valor) → `NvAR_Load`; o Run não reenvia. Censo de `+0x1ad`: exactamente 2 acessos (escrita `0x18013cd39`, leitura `0x18016805c`). `SetObject` caso 8 também chama `60650` com `lookaway = payload[1]` (valor DESCONHECIDO). Zero `lookaway`/`LookAway` no .node e no main.js; remetente exacto do toggle DESCONHECIDO. Quirk: `blob+0x3c = 1` → o slot 3 fixa a sensibilidade em 2 depois de um toggle (o 3 da change struct é ignorado) — parece um bug, NÃO copiar. Classificação: capacidade sempre-ligada por decisão de produto (o cliente diverge do omissão 0 do NIM 1.0.0); a afinação vive no servidor (`video_client_config.json`, 4 chaves em `super_config_helper.json`, ficheiro ausente no payload). **C304:** item 353 corrigido (só valia para o caminho preset/reconcile). **C305:** R40-A §A4 — são 60 sítios `movdqa`, não 19, e são inicializações SSO de `std::string` vazias, não construtores de registos 0x2c0; `51ca0` é um parser de objectos JS.
- **LISTA (itens 942–986) — 15 resolvidos, 15 parciais, 10 DESCONHECIDOS, 4 bloqueados, 1 A16:** payload da chave 65 (0x58 B) mapeado, `0x44(%rsp)` = qualityLevel; 5 stores de `0x15` classificados (incl. `0x102ae0` = comprimento 21 de "VirtualDeviceSelected"; novo censo: 82 ocorrências de `0x15`); consumidor de `qualityMode` é o Core (`defs+0x2f30`, 9+ leituras); executores do slot 6 são `0x1478c0` e `0x151410` (o thunk `0x126b0` é um virtual de `std::basic_streambuf`, não o executor — armadilha: VAs `1800126b0` vs `180126b03` diferem ~1,13 MB); dword 113 = campo por-feature da tabela de áudio nos dois binários (cruzamento resolvido; significado no NGX bloqueado); `"APPID"` é um literal UTF-16LE separado; escritor de GazeWarp+0x1a8/+0x1ad é o slot 3 `0x13cd00`; **blob de parâmetros tem 0x2b8 B, não ~0xB8 (C307, item 746)**; **L3-6 errado — 10 escritas xmm no preset `+0xd00` em `0x88c80` (C308, item 822)**; `nvbcast_vfx_rl` = "Studio lighting models" (WHAT resolvido; WHY fora do manifesto aberto); `"CamAsl"` = chave de nome de efeito de câmara (expansão aberta); slot 10 do VSR = `0x11030` return-false (nome C++ aberto); **C301 decidido (C306):** PIPELINE 217 e 651 — "o utilizador escolhe o tamanho" está errado, o cliente fixa 68; 27/52 inalterados (domínio do SDK); NVI2 sem download e sem `onError` nas fases vc_redist/copyFile → a fase falharia (erro exacto do motor não observável). Censo RTTI do Core reproduzido (282 TDs, 519 COLs, 209 vtables — mais estrito que a R43); censo do .node (95 vtables) NÃO reproduzido → R45. 4 das 18 perguntas do §0(f) estreitadas: (19), (22), (26), (37).
- **OLHOS (itens 987–1001) — GetPreviewState RESOLVIDA; stub 36 CORRIGIDO; carregador CUDA estreitado por asm; `0xd7770` NÃO é o CopyPreviewFrame:** struct GetPreviewState 64 B resolvida campo a campo (`+0x00` chave do chamador, `+0x10/+0x14` flags, `+0x20` posição, `+0x28` comparado com `session+0x1c8`, `+0x30` progresso /1e7 → segundos, `+0x38` erro de descodificação); cadeia `NVMXNCLT_GetObject` (`0x92f0`) → `0x592b0` (jump-table, 11 ids) → … → `0xd76d0`; registo por hash FNV-1a sobre os 8 bytes do VALOR da chave; trigger em 4 bools → `0x905c0` → `PostMessageW(HWND, 0x8471, …)` ou `KillTimer(HWND, 1)`; nomes dos campos JS revelados pelo ctor `0x91fc0`. **C311:** 36 = `CUDA_ERROR_CALL_REQUIRES_NEWER_DRIVER`; `cudaErrorMissingConfiguration` = 52/1. **C313:** `0xd7770` = CreatePreview (devolve sempre `0xffffdc70` por construção); o verdadeiro CopyPreviewFrame é `0xd74a0` (ring-buffer, só copia se a sequência mudou). Item 873: 2ª tentativa de descompilação de `0x1a1c90` falhou com erro novo (`Response buffer size exceeded`); estreitado por asm completo (caminho principal 444 sítios/359 nomes base + fallback 445 blocos/445 nomes literais; `call_once` `0x1b0d10`; regra por símbolo "falhou ou NULL → stub `0x19ff30`"; tabelas em JSON). Catálogo `0x130ad0` (`nvbcast_ar_gw` = "Face Gaze Warp Models", código `0x71`); scan `.trtpkg` (`0x10efb0`); zero `.trtpkg`/`nvARPose` no workspace. Setup do GazeWarp: stream → `UseCudaGraph=0` → Landmarks=68 → sensibilidade → look-away; erros nos dois últimos só logam. Setter `13cd00`: clamp −1→3, <2→2, >6→6, dirty=1. Flag `+0x10`: DESCONHECIDO (estreitado) — campo da base `NvMaxineNode`, limpo por todos os setters, nenhum leitor encontrado. **C309/C310/C312/C314:** offsets do OL-9 da R43 desviados de 8; sítios GetObject trocados (0x8e6e5 = seek, 0x8f125 = get-state); "flags +0x14/+0x18 no suspend" sem suporte; 446/361 = 444 resoluções versionadas + GetProcAddress inicial + sonda.
- **CHECKLIST:** 61 entradas novas [ ] + 4 por referência (L4: 9, L5: 20, L6: 7, LISTA: 13, OLHOS: 12); canónico 542 → 1073 linhas, md5 `718cf9cb…`; 3 cópias idênticas; linha 23 reescrita por C304 nesta síntese.
- **Correções C303–C314** (ver índice §4); itens 891–1001 (78 por inteiro, 33 parciais); 0 parciais antigos viraram por inteiro; triagem §0(f): 107 perguntas únicas (36 resolvidas, 10 estreitadas, 61 abertas); 47 perguntas novas (63)–(109).

  §7.46. Abertos para a 45: L7+L8 + listagem da R44 §6. Itens de teste live no FIM DA FILA (A16).

### 7.47 Quadragésima quinta rodada — L7 (a saída até à câmera virtual), L8 (o host é write-only: 13 verbos, zero leituras), LISTA (25 perguntas resolvidas + 20 estreitadas, censo RTTI do .node reproduzido), OLHOS (preview de media morreu no Core; "offset do olhar" é do Vignette; interior do efeito continua DESCONHECIDO), CHECKLIST (70 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA45.md`. Cinco frentes em paralelo — L7, L8, LISTA, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4 e #8 estreitados; #6 estreitado na fronteira.

- **L7 (itens 1002–1022) — a saída sai do grafo por um funil que não toca no quadro:** o quadro corrigido sai do grafo e entra no OutputBridge (funil `0x3cb80`, que não o modifica); de lá segue por uma ponte de memória partilhada com 3 slots e seqlock (2 MB, 60+ fps, ≤5 ms) até à câmera virtual DirectShow que o OBS lê; NVPrxy32/64 é um proxy do instalador (NVI2), sem papel na saída; o Pacer dita o ritmo de entrega; a pergunta (69) resolveu-se como negativo estrutural (não há uma bomba única — callback → fila do grafo → Pacer → PushFrame).
- **L8 (itens 1023–1040) — o host fala 13 verbos e zero leituras:** o vocabulário NvAR do Core é Create/Destroy/SetU32/SetS32/SetObject/SetString/SetCudaStream/SetF32Array/Run/Load/CudaStreamCreate/CudaStreamDestroy/GetVersion — não existe nenhuma função `NvAR_Get*`; o setup `1672a0` envia 9 parâmetros (6 fatais — Create, ModelDir, CUDAStream, Landmarks_Size=68, Load, 3× outputs — e 3 log-and-continue — UseCudaGraph=0, Sensitivity=3, LookAway); por quadro só entrega o quadro + as dimensões + a sensibilidade quando muda (dirty `+0x1ac`); os 3 buffers de saída (olhar 2 floats, cabeça 3 floats, direcção 12 B) são registados e **nunca lidos**; o modelo localiza-se por scan + `.trtpkg` + substring (primeiro match vence) e em falta o único recurso é o erro `0xffffe2ac`; o catálogo `0x130ad0` tem 5 entradas, todas com o código `0x71` (113) — código da família. **C316:** o gate do ModelDir é "string vazia", não "ainda não configurado". **C317:** só DOIS `0x166ce0` no setup; o `0xc` é o tamanho do `SetObject`. **C318:** o erro do `Landmarks_Size` ABORTA o setup. **C319:** o setter `0x13cd50` e o helper `0x16a1f0` são do VIGNETTE (vtable `0x180247950`), não do GazeWarp — o GazeWarp não tem parâmetros de "offset do olhar". A flag `nó+0x10` TEM consumidor — o Run do Vignette lê-na e põe-na a 1; para o nó GazeWarp continua sem leitor.
- **LISTA (itens 1041–1088) — 19 resolvidos, 14 estreitados, 6 abertos, 4 bloqueados, 2 desconhecidos, 3 A16:** a enumeração de câmaras é **MediaFoundation** (`MFEnumDeviceSources`, atributo VIDCAP), não DirectShow (**C328**); os presets 1–4 são todos 30 fps (1920×1080/1280×720/960×540/640×480); os bytes `+0x40..+0x4f` da chave 36 são zero; `0x19f290` e `0x160d20` mapeados por dentro; os 4 parâmetros do servidor são 0/5/100/250 (docs NIM 1.0.0 — com a ressalva do config; o código usa sensibilidade 2–6, não 2–5); `0x39f20` = ProcessMediaFile (11.149 B; **C321**); o launcher `nvngx_update.exe`, o `.nv_fatb` (kernels sm_52), o `EnableConfigEncryption` (filtro `.nvi`), o warm boot e o contrato exit-code == contagem de features (ambos os lados; −1000 = sem internet) resolvidos; a 5ª wstring é a chave de registo (morta); **NVI2.dll ESTÁ no payload** (7.281.776 B, SHA256 `041158e3…`); o censo RTTI do .node foi **reproduzido exactamente** (111 TDs, 233 COLs, 95 vtables — **C326:** o teste correcto é q == COL VA, não q−8); o censo dos stores `0x15` — 35/35 classificados (29 são presets QualityLevel 21 + Strength 0.5f); `0x64cc0` = handler de enableVSR (already-current / deferred / aplicar / restaurar nativo); as 10 escritas em `rbp+0x1c90` estão TODAS em `0x88c80` (**C327**); a VA do literal "APPID" é `0x100eca18`, não `0x100ec9d8` (**C325**); os nomes literais das chaves 60/81/74 estão confirmados ausentes dos binários examinados (G19 estreita-se).
- **OLHOS (itens 1089–1100) — a preview de media morreu no Core, não na UI; o host está mapeado até à porta do efeito fechado:** `0x166ce0` é `std::vector<int>::resize` (só dois resizes no setup; **C317**); o runner NvCV `0x134470` despacha por flag para os kernels `0x156xxx`/`0x157xxx` (operação exacta por descompilar); os handlers 0x1b/0x30/0x35/0x4c/0x4e/0x4f resolvidos (0x30 devolve o tipo de processador do efeito: 0 CPU, 1 GPU, 2 PINNED; 0x3f parcial); o handler 0x55 copia até 50 entradas de 24 B (struct de 1208 B; o que significam continua aberto); **C320:** `0x736f0` = CreatePipeline; **C321:** `0x39f20` = ProcessMediaFile; o CreatePreview é o caso 0x50 → `0x2aec0` → `0xd7770`, que devolve sempre `0xffffdc70` por construção — a janela nativa nunca é criada; **C323:** a tabela de métodos JS estava incompleta — são 30 métodos, não 26; a `PreviewVideoSession` tem uma máquina de estados legível (comandos tipados, chave de geração por seek, contador de geração, posição em 100 ns) e **C324:** `obj+0x1b0` (GetPreviewState +0x28) nunca é escrito — sempre 0, campo morto; `frameRevision` é `session+0x2d0`, escrito pelo CopyPreviewFrame via `0x90de0`; **C322:** as search strings do scan — studio_voice `"studio_voice"`, mic profiles `"studio_voice_mic_profiles_48k"`, só dereverb/denoiser/dereverb_denoiser usam string vazia; a tabela OTA `0x111240` é o Init áudio completo (com retry "com grafos → sem grafos → sair") — o ramo VFX não está aqui; **o interior do efeito (EnableLookAway) continua DESCONHECIDO após 5 ângulos** (item 1100) — só o `nvARPose.dll` ou o `.trtpkg` resolve (OTA — decisão do Tonny, A8).
- **CHECKLIST:** 70 entradas novas [ ] + 6 por referência (L7: 21, L8: 15, LISTA: 23, OLHOS: 11); canónico 1073 → 1795 linhas, md5 `1d68a3d7…`; 3 cópias idênticas; 22 itens LISTA sem tradução registados como tal; as linhas R44-L4-2 (DirectShow → MediaFoundation, C328) e R44-OL-11 (removido o "offset do olhar", C319) corrigidas nesta síntese.
- **Correções C315–C328** (ver índice §4); itens 1002–1100 (56 por inteiro, 43 parciais); 0 parciais antigos viraram por inteiro; triagem §0(f): 107 perguntas únicas (61 resolvidas, 30 estreitadas, 16 abertas); 25 perguntas resolvidas + 20 estreitadas nesta rodada. **C315:** o SHA256 real do `app.asar` é `24d74cb07d6d10c77b1c7554f353fad39fe4e948a79eef1536cf5e0322cc4b30` (109.414.492 B, ambas as cópias) — o `c0150079…` da R43/R44 não corresponde a nenhuma cópia no disco.

  §7.47. Abertos para a 46: as 16 perguntas abertas do §0(f) — (6), (7), (8), (12), (17), (18), (24), (25), (28), (31), (38), (45), (48), (72), (80), (83) — + estreitados por fechar ((63), (67), (68), (73), (75), (77), (78), (79), (89), (92), (102), (103), (107)) + interior do efeito (1100) + kernels NvCV + escritor do ring buffer + ramo VFX da OTA. Itens de teste live no FIM DA FILA (A16).
### 7.48 Quadragésima sexta rodada — TOGGLE (o botão liga/desliga mapeado dos dois lados), KERNELS (15 kernels NvCV classificados), GRAFO (duas filas, atraso de 1 quadro estrutural, ordem dos nós), RING (escritor `0xd7900`, anel de 1 slot), OTA (chave 65 existe; ramo VFX só desmonta; handler 0x55 = efeitos não suportados), OLHOS (terceiro Load; latch por nó; App Tracker 0x818 B; interior continua DESCONHECIDO), CHECKLIST (74 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA46.md`. Dez frentes em paralelo — Q1, Q2, Q3, Q4, EFEITO, KERNELS, RING, OLHOS, GRAFO, OTA (+ verificação decisiva: o `nvARPose.dll` NÃO está no payload — 3 vias). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira, sem nenhum se resolver.

- **Q1 (itens 1101–1106) — (6) A16; (7) `desc+0x34` copiado e nunca lido; (12) `param_1` é um CUstream; (63) MF primeiro COM retry DirectShow; (73) prefixo em `0x191760`; (8) DESCONHECIDO:** o `desc+0x34` é copiado por `0x7d390` para `session+0x2e60` e nunca mais lido (1 acesso no Core todo); o `param_1` de `0x19e4f0` é um CUstream — a pergunta dissolve-se, mas o mesmo `+0x1c8` é escrito como timestamp QPC em ns por `0x133790` (conflito aberto); a enumeração de câmaras é MediaFoundation primeiro **COM retry DirectShow** (`0x1e9b40`, `CLSID_SystemDeviceEnum`) — **C329** corrige a C328, que estava incompleta; o método do slot `+0x28` é `0x1fc830`, não `0x1fc140` (**C330**), e o slot `+0x68` é o `GetAllocatedString` do symbolic link (**C331**); a extracção exacta media-type → (w,h,fps) vive nos virtuais `0x1f85d0`/`0x1f2b70`; o prefixo do log é construído em `0x191760` (tabela INFO/WARNING/ERROR/FATAL); os literais das chaves 60/81/74 não aparecem em nenhum binário examinado — só fonte/PDB ou schema externo resolve.
- **Q2 (itens 1107–1112) — (24) `+8` é o ID do efeito; (25) RESOLVIDO como negativo; (89) UpdateConfig começa em `0x8dd0`; (17) fatbin só com composição; (67) vtable `NvMaxineNode` com 15 slots; (18) papéis NvAPI resolvidos, nomes DESCONHECIDOS:** o `+8` da tabela effectId é o ID numérico do efeito, chave de despacho (eyeContact 0x8, backgroundblur 0x38, … 15 entradas); `"unknown_process"` tem 5 referências, todas escritas, 0 leitores, 0 ocorrências em 8 binários — RESOLVIDO como negativo por decisão da síntese; UpdateConfig começa em `0x8dd0` (**C332**), edita `<config>\global_config.json`, retorna 1/0, nunca cria o ficheiro; `0x590e0` = `std::string::_Tidy` (**C333**); o fatbin do Core tem PTX 8.7/sm_52 (5 blobs) + 5 ELF, só kernels de composição — nenhum kernel de olhar; falta o CUDA toolkit para a fórmula SASS; a vtable é a do `NvMaxineNode` (RTTI), 15 slots (slot 14 = `0x129ce0`), Run = slot 6, slots 11/12 mortos em todos os efeitos; o 4.º ID NvAPI `0x14B83A5F` foi encontrado.
- **Q3 (itens 1113–1118) — (75) vectores do nó = sync CUDA; (28) layout da tabela de áudio corrigido; (45) `GetPath` é resolução pura; (38) esquema `NVAR_MODEL_DIR`; (79) caminho até ao portão; (31) A16:** os dois vectores do nó são o mecanismo de sync de streams CUDA — `+0x20..+0x30` = `vector<CUstream>` (emprestado), `+0x38..+0x40` = `vector<CUevent>` (detido, criado lazy por `0x13ce60`); o layout da tabela de áudio é `{ string nome; u32 dword @+0x20 }`, sem campo double (**C334**); a API `NVSDK_NGX_OTA_UPDATES_*` é privada; o `GetPath` é resolução pura (o download vive em `Install` + `nvngx_update.exe`) e a implementação está no `nvngx.dll`; sem `ModelDir`, o SDK tenta `NVAR_MODEL_DIR` e o utilitário OTA tem o esquema irmão `NV_AR_SDK_PATH`/`USE_APP_PATH` (**C336**); o caminho do default de arranque está mapeado até ao portão (`.node` `0x64eb0` → loader `0x50a80` → aplicação; `global_config.bin` tratado em `0x4e0b0`, ramo encriptado — sem bypass, A8).
- **Q4 (itens 1119–1124) — (77) toggle `.node` → chave 8 tipo 1; (78) `SetObject` caso 8 nunca enviado — R40-AU refutada; (68) `0x146450`/`0x149230` não produzem píxeis; (83) só o slot 0 é formato; (72) desc48 mapeado; (48) A16:** o toggle é o método JS `CoreCommApi` (`.node` `0x5bae0`) → `0x51ca0` modo 4 → registo `'eyeContact'` (chave 8, tipo 1) → payload de 1 byte `enabled` → `SetUint32(8, enabled)`; "tipo 8" era a **chave**, não o tipo (**C337**); o `.node` nunca envia `SetObject` com chave 8 (censo dos 13 casos do dispatcher; o caso 3 é um validador, não um remetente) e só o tipo 0xb (`studioVoice`, chave 45) constrói payload de 8 B; o `0x146450` liga todos os nós e o `0x149230` só os novos (hash FNV-1a), e o 3.º argumento é a colecção de nós (`+0x60`), não o desc48 (**C338**); só o slot 0 (0x80 B) é cópia de formato — o slot 1 (0x290 B) é estado + 4 mutexes e o slot 2 (0x618 B) é o processador local + contentores; o desc48 está mapeado por inteiro (escritor `0x125c70`; `0x14c1b0` só lê `+0x18`/`+0x20`).
- **EFEITO (itens 1125–1129) — D-L8-3 GazeDirection = par de `NvAR_Point3f`; D-L8-6 contrato do `NvAR_Load`; (80) comportamento do lookaway por documento, interior DESCONHECIDO; EF-5 toggle do Core `0x60650`; EF-6 host entrega o quadro inteiro:** o GazeDirection é um par de `NvAR_Point3f` (guia AR SDK); o host declara 12 B contra 24 B documentados; o host envia 6 parâmetros no `NvAR_Load` e deixa 11 no defeito; a sensibilidade 2–5 vs 2–6 explica-se pelo NIM; os limiares de fade estão confirmados por documento (20/20/15/25 → 30/30/25/30); o EnableLookAway vagueia em momento aleatório (±5°, olhos seguem o olhar relativo; com os defeitos, a cada 100–350 quadros ≈ 3,3–11,7 s a 30 fps) — a duração não está quantificada; o toggle do Core `0x60650` recebe `(enable, lookaway)`, regista `[CRMAIN] enableEyecontact: Enable: X Lookaway: Y` e força lookaway a 1; o host entrega o quadro inteiro e nada mais — o Run do GazeWarp nunca pede a caixa da face nem envia landmarks; o patch 256×64 é cortado lá dentro.
- **KERNELS (itens 1130–1133) — 15 kernels: 0 cópias, 2 conversões, 2 alfas, 2 blends, 9 composições; runner `0x134470` despachado; `0x13ce60` = sincronizador de streams por nó (D-L8-7); KE-1a DESCONHECIDO:** os 15 kernels `0x156xxx`/`0x157xxx` são stubs de lançamento CUDA (empacotar args → `0x19f390` config → `0x19da70` launch); a operação vem do nome registado por `0x1567e0`; as cópias puras são `NvCVImage_Transfer`, não kernels; o runner `0x134470` despacha por completo (entradas de 24 B, tipos 2/7, flags `+0x18`) com fallback `NvCVImage_Transfer` / `0x1562f0` / `0x1560e0`; o `0x13ce60` é o sincronizador de streams por nó (um evento CUDA por stream de entrada, `cudaEventCreateWithFlags(…,2)`, `cudaEventRecord` no produtor, `cudaStreamWaitEvent` no stream do nó) — e o `pdata_r33.json` está errado para ele (**C339**: 40 B vs 253 B reais); os 4 kernels só-registados (`0x157fa0`/`0x157e80`/`0x157a80`/`0x157720`) não têm chamador conhecido — fechados por regra de parada.
- **RING (itens 1134–1140) — escritor por-quadro `0xd7900`, anel de 1 slot; +0x258 = chave de geração; C324 REVOGADA; D-L7-2 transformação exacta do nome SHM; D-L7-5 FillBuffer = `0x8680`; Pacer com tecto de 300 ms:** o escritor por-quadro da preview é o `0xd7900` (745 B); os 3 candidatos da R45 são outro objecto; o anel é **1 slot** (ASSIGN, não push_back), com contador +0x250, geração +0x258 e PTS +0x260; **+0x258 é a chave de geração, não tempo** (**C343**); **C324 REVOGADA** — `obj+0x1b0` É escrito por quadro (`0xd7b55`) (**C341**); a transformação do nome SHM é exacta — base de 36 chars, ADD-par/XOR-ímpar com o template cíclico de 23 hex `"8257aa14f57b434a6b2a98c"` (i%23); os offsets da conf são **+0x310c/+0x3130/+0x3154** (**C342**); FillBuffer = `0x8680`, índice 34 da vtable primária `0x59558`; os GUIDs de subtipo são DESCONHECIDOS (preenchidos em runtime por call_once); o Pacer tem tecto confirmado — `max_queue = max(2, 300 ms / período)`, descarte do mais antigo (a 30 fps = 9 quadros).
- **OLHOS (itens 1141–1146) — terceiro sítio `Load`; D-L8-4 latch por nó (censo de 13 `cmpb`); D-L8-1 DESCONHECIDO; D-L8-5 os 4 parâmetros do servidor; (107) setter verbatim; D-L7-4 App Tracker 0x818 B:** o terceiro sítio `Load` é o setup do FaceTrack `0x15f260` — ModelDir → stream CUDA → Temporal=1 → Load, os 4 passos **fatais**; `Landmarks_Size=68` é parâmetro do GazeWarp, não do FaceDetect; o censo de `cmpb` tem 13 sítios, não 3 (**C340**); a flag é um **latch por nó** (FaceDetect, FaceTrack, FrameGeneration e Vignette lêem/escrevem o seu `+0x10`); o do GazeWarp é só-escrito/vestigial; o filler `graphMgr+0x949` continua DESCONHECIDO (5 ângulos esgotados, 0 escritores no Core); os 4 parâmetros do servidor são 0=`enable_lookaway`, 5=`lookaway_max_offset`, 100=`lookaway_interval_min`, 250=`lookaway_interval_range` (NIM + AR SDK: próximo lookaway em 100–350 quadros) e o host só aplica o primeiro; o setter `0x170c30` copia `blob+0x2a0` **verbatim** para `nó+0x188` e o apply `0x16F5E0` reencaminha-o para `NvVFX_SetU32("QualityLevel", …)` — o interior do NvVFX continua DESCONHECIDO; o App Tracker é um bloco de **0x818 B** com RW lock, contador DLL-loaded + array 256×int32 e contador streaming-active + array 256×int32.
- **GRAFO (itens 1147–1163) — duas filas; push com cópia BGRA→BGR e descarte; atraso de 1 quadro no PIP estrutural; dispatcher `0x144520` → executor `0x1478c0` → `Run` slot 6; `0x164300` = `Run` do Denoising; ordem dos nós por quadro; descarga commit → pós-processo → transferência → callback:** o worker tem duas filas — combinações de efeitos (`+0x888`, itens de 0x2c0 B, drenadas em síncrono no push) e quadros (`+0x3b8` FG / `+0x618` BG, consumidas pela thread FG `0x12d360` com pop de 300 ms e pacing de 95% do intervalo) — **C345**; o push copia o quadro (BGRA→BGR) e descarta o quadro que entra quando a fila está cheia — nunca bloqueia a captura; o **atraso de 1 quadro no PIP é estrutural e propositado** (o callback de captura oferece o quadro N e compõe o PIP com o processado N−1 na mesma chamada — nunca espera pelo grafo); os nós correm por travessia em ordem da árvore `manager+0xf8` (`0x144520`, só chamado pelo `0x1286a0`) → hash FNV-1a → executor `0x1478c0` → `Run` na vtable slot 6; o `0x164300` é o `Run` do Denoising (vtable base `0x180247830`, RTTI `.?AVNvMaxineDenoising@@`); a ordem por quadro é resize → Denoising → Transfer → GazeRedirection → FaceTrack → Relighting → GreenScreen → Blur; o destino `+0x60` chega a `+0x3190` por commit (`0x134470`) → pós-processo (`0x125670→0x134830`) → transferência (`0x134a10`, `+0xb8→+0xf8`) → callback `+0x128` — falta 1 micro-passo (quem escreve `handle+0x1a8`); **o evento 6 não entrega píxeis** — o `0x408d0` é só telemetria (**C344**); o nó Transfer (id 12) é um pass-through inerte, não o DtoH; "−4" não é retorno do `0x115300` (**C346**).
- **OTA (itens 1164–1168) — o registo de `0x51ca0` tem 15 entradas, a chave 65 existe; NVI2: enum 1 → fail, 2 → ignore; APPID sempre método índice 5; ramo VFX só desmonta; handler 0x55 = efeitos não suportados:** o registo de `0x51ca0` tem 15/15 entradas (lidas dos bytes do .node); `videoSuperResolution` = entrada 5, chave 65, tipo 12, flag 4096 — o negativo da R45 está **refutado** (**C350**); o payload é `item+0x38` (**C348**) e a 4.ª tabela é `ctx+0xc8` (**C349**); o parser NVI2 prova o mecanismo — enum 1 → `onError="fail"`, 2 → `"ignore"`; `copyFile` com fonte em falta = `0x80070002`; o consumidor de "APPID" é sempre o método índice 5 de uma vtable COM/ATL nas 3 DLLs (Ext.dll passa string vazia, NVI2.dll passa o GUID `{F370E41B-AFAD-4B49-AFD4-0FEF3FC1375D}`, NVI2UI.dll passa string vazia) e a VA correcta é `0x100ec9d8` (**C347**, corrige a C325); o ramo VFX (0x112fe7) só desmonta (liberta `+0x3c0`/`+0x3c8`, `0x114940`, destrói o efeito anterior via `0x10a960` — **C351**, o destruidor) e devolve sempre `0xffffe2b1` (nome exacto DESCONHECIDO); a resolução de `nvbcast_ar_gw` vive no construtor da tabela de modelos `0x130ad0` + getOTAPaths + download OTA; as entradas de 24 B do handler 0x55 são efeitos NÃO suportados nesta GPU (tabela global de exactamente 2 entradas, vector em `+0x7d20`/`+0x7d28` — **C352**).
- **CHECKLIST:** 74 entradas novas [ ] + 3 por referência (Q1: 4, Q2: 6, Q3: 5, Q4: 5, EFEITO: 5, KERNELS: 4, RING: 10, OLHOS: 6, GRAFO: 14, OTA: 15); canónico 1795 → 2385 linhas, md5 `26c84e68…`; 3 cópias idênticas; as linhas R44-L6-1 (nota C304 aplicada + confirmação R46), R44-L4-2 e R45-LI-15 (MF primeiro COM retry DirectShow, **C329**) corrigidas nesta síntese.
- **Correções C329–C352** (ver índice §4); itens 1101–1168 (38 por inteiro, 30 parciais); 0 parciais antigos viraram por inteiro; triagem §0(f): 107 perguntas únicas (72 resolvidas, 30 estreitadas, 5 abertas); 11 perguntas resolvidas + 9 estreitadas nesta rodada. **C341:** REVOGA a C324 — `obj+0x1b0` É escrito por quadro. **C350:** o negativo da R45 sobre a chave 65 está refutado — a chave 65 existe.

  §7.48. Abertos para a 47: as 5 perguntas abertas do §0(f) — (6), (8), (17), (31), (48) — + KE-1a + residuais da R46 por frente (ver relatório R46 §6) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).

### 7.49 Quadragésima sétima rodada — KE-1a resolvido como negativo, Q1 (media-type + `+0x1c8` + slot `+0x108`), Q3 (escritor de `nó+0x18` é o Setup), GRAFO (escritor de `handle+0x1a8`, chave `+0x1c` da árvore, OL-3), OTA ((92) HRESULT `0xe0e00000`), PERGUNTAS ((8)/60 `WarmLaunch`), RING (`0x159a0` é CopyFromSharedSurface; SHM são ficheiros em %LOCALAPPDATA%), OLHOS (IDs do tracker são PIDs; lado Core de (107) resolvido), CHECKLIST (31 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA47.md`. Dez frentes em paralelo — KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira, sem nenhum se resolver.

- **KE (itens 1169–1170) — KE-1a RESOLVIDO como negativo; KE-5 ordem dos canais corrigida (4=RGB, 5=BGR, 6=RGBA, 7=BGRA):** nenhum dos 4 kernels só-registados tem chamador no Core — provado por 5 vias; grupo de controlo: 50 de 68 stubs registados não têm chamador (o nvcc regista a família inteira, o host usa um subconjunto); o formato de trabalho do pipeline é BGRA; `0x11d440` é só um thunk preguiçoso de `GetProcAddress("NvCVImage_Alloc")` — a API NvCVImage vive numa DLL externa fora do instalador.
- **Q1 (itens 1171–1173) — (63) extracção exacta do media-type; (12) ambiguidade de `+0x1c8` decidida; slot `+0x108` = ActivateObject:** a extracção exacta vive em `0x1f85d0` — `GetNativeMediaType(-4, i)` → GUID do subtipo → classificador `0x1fb300` (tabela 0–55) → `GetUINT64` tamanho (HI=largura, LO=altura) e fps (HI=num, LO=den, den 0→1); fase 2 filtra para 12 resoluções fixas e fps ∈ [49,61], o mais próximo de 60.0; dois objectos distintos partilham `+0x1c8` — S (heap 0x1e0 B) tem timestamp QPC em ns, T (singleton global `0x2c4620`) tem CUstream; IMFAttributes tem 30 métodos, não 29; o escritor do CUstream é `0x136910` (candidatos R46 refutados).
- **Q2 (itens 1174–1179) — a cópia de `+8` é um dword; 2 DESCONHECIDOS (escritor dos arrays do singleton, 5.º qword do builder):** o `+8` é copiado como dword em `0x521c2–0x521c6` (reg+0x30) e `0x522d2–0x522d6` (pedido+0x1fc); dispara só para os eventos 3/4/5 e só se o nome JS coincidir; a cópia de 5 qwords NÃO transporta o `+8` (no builder é só comparado); o escritor dos arrays `+0xb8`/`+0xc0`/`+0xc8`/`+0xd0` e a identidade do 5.º qword do builder ficam DESCONHECIDOS por regra de parada.
- **Q3 (itens 1180–1182) — escritor de `nó+0x18 ≠ 0` é o Setup; o Core nunca chama `cuStreamCreate`:** o `Setup` (virtual `+0x10`) de cada efeito escreve `nó+0x18 = param_2` (o CUstream da camada de saída); os streams nascem em `NvAR_CudaStreamCreate` dentro do `nvARPose.dll`; FaceDetect é a excepção (fica 0); `+0x18` é o CUstream da camada do nó — nós da mesma camada partilham o stream; layout do stage (0x148 B, ctor `0x13ed00`).
- **Q4 (itens 1183–1187) — 5 alvos, 5 RESOLVIDOS; (72) refutada; constante 5.0:** 0 leituras directas da qualidade num censo de 21 funções — slot 0 = confirmado, slot 1 = ao vivo, slot 2 = guardado (ciclo preparar/cancelar); ordem canónica dos locks `+0x8a8` → `+0x228` → `+0x138` → `+0x188` → `+0x1d8`; o 2.º contentor `+0x618` é o processador BG, par do `+0x3b8` (FG); a hipótese "descritor nunca lido" está REFUTADA (`0x14d110` lê `+0xc0`/`+0xd0`/`+0xe8` e faz o commit entre grafos; o blob `+0x129`–`+0x1064` é uma tabela de strings por nó); a constante `_DAT_180245be8` é o double 5.0.
- **OLHOS (itens 1188–1195) — (107) lado Core resolvido; IDs do tracker são PIDs; (83) resolvida; D-L8-1 resolvida em substância; OL-13 parcial (60%); (80) registado:** o Core não importa NvVFX estaticamente — usa stubs preguiçosos com GetProcAddress, carregando `NVVideoEffects.dll` de `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\`; os IDs do tracker são PIDs (`GetCurrentProcessId`); helpers do tracker mapeados (mutex inter-processo, backoff exponencial, monitor com ops 3/4/5/6); o filler do D-L8-1 é o `memcpy` de 0xF3C B da tabela OTA estática no reconcile `0x126460` — o gate está sempre aberto.
- **GRAFO (itens 1196–1207) — escritor de `handle+0x1a8` resolvido; chave `+0x1c` é a posição sequencial; OL-3 resolvido (90%):** o handle é o singleton global estático `DAT_1802c4620`; só 3 funções escrevem `+0x1a8` — ctor (= 0), teardown (= 0) e o worker por quadro `0x1286a0`; o valor é o `NvCVImage*` do quadro em processamento e o commit usa-o como fallback; a árvore é um `std::map<int posição, int stageId>`; o despachante percorre posições `0..N−1` e resolve cada stage por FNV-1a; o "graphMgr" não existe no lado JS/`.node` — nasce preguiçosamente no Core, no reconcile `0x126460`.
- **OTA (itens 1208–1215) — (92) HRESULT `0xe0e00000`; nome de `0xffffe2b1` DESCONHECIDO; `0xffffe2a6` estabelecido; 20/21 indicados:** o HRESULT da fase `exe` sem `onError` é `0xe0e00000` (throw em `CNVAppPhase::InvokePhase`, linha 375); falha de exit code → `0xe0e00059`; não existe conversão exit-code→HRESULT em lado nenhum; `CConfigOnErrorEnum` tem 3 valores {failInstall=0, fail=1, ignore=2}; novo membro `0xffffe2a6` = acção==3 (efeito não suportado); identidade 20=VSR / 21=VFG indicada a ~90%; domínio `arch` a 100%; campo +24 com hipótese série GeForce (70–75%).
- **PERGUNTAS (itens 1216–1219) — (8)/60 `('WarmLaunch', warmBootUpTimeInMS, 'ms')`; (8)/74 e (8)/81 DESCONHECIDO; (17) bloqueada por ferramenta com inventário completo:** o evento de performance está provado nos dois lados (`app.asar` extraído de raiz — 17.860 ficheiros; tabela de strings do `main.js` descodificada por execução em Node, 932 entradas; builder do Core `0x429a0`); (8)/74 e (8)/81 fechados como DESCONHECIDO por regra de parada (23 binários pesquisados); (17) com parser próprio de `.nv_fatb` (5 fatbins, 10 entradas, PTX 8.7, sm_52) + inventário ELF completo dos 5 cubins (78 símbolos) e tecto absoluto provado — nenhum kernel de warp/gaze no Core.
- **RING (itens 1220–1224) — `0x159a0` é CopyFromSharedSurface; polaridade de `local_176`; escritores de `+0x1d0`/`+0x2d0`/`+0x10`/`+0x14`; SHM são ficheiros em %LOCALAPPDATA%:** o anel chama-se "swapchain" com "slots"; 4 caminhos de cópia (32+flip, 32 sem flip, 24+flip, 24 sem flip); seqlock com 2 tentativas; `local_176 == 1` suprime a notificação `0x8471`; `+0x1d0` é flag "dead" com escritores não-ctor; os "SHM" são ficheiros em %LOCALAPPDATA% abertos por `CreateFileA` — `OpenFileMappingA` não existe em nenhum dos dois binários; M4: 0x818 B, canal de mensagens com 2 regiões de 1 KB.
- **CHECKLIST:** 31 entradas novas [ ] + 1 por referência (KE: 2, Q1: 1, Q2: 1, Q3: 1, Q4: 5, OLHOS: 6, GRAFO: 8, OTA: 1, PERGUNTAS: 1, RING: 5); canónico 2385 → 2462 linhas, md5 `63b14f7d…`; 3 cópias idênticas.
- **Correções C353–C388** (ver índice §4); itens 1169–1224 (42 por inteiro, 14 parciais); 11 parciais antigos viraram por inteiro (1103, 1104, 1122, 1123, 1131, 1136, 1137, 1139, 1143, 1158, 1165); triagem §0(f): 107 perguntas únicas (79 resolvidas, 25 estreitadas, 3 abertas); 7 perguntas resolvidas + 2 estreitadas de abertas nesta rodada. **C386:** os "SHM" são ficheiros em %LOCALAPPDATA%, não mapeamentos nomeados — `OpenFileMappingA` não existe em nenhum dos dois binários. **C379:** o veredicto da R46 Q1-6 está revogado para a chave 60 — os literais estavam no asar.


### 7.50 Quadragésima oitava rodada — KE-5 fechado a 100% (PTX LZ4 + matriz host BT.601), Q2 (thunk `0x75b50` + 5.º qword + escritor dos arrays não existe), Q3 (tempo de vida do stream — destruição EXISTE, C400 revoga a R47), Q4 (qualidade sem consumidor, janela de latência, desc48 com leitor), OLHOS (OL-13 a 100% — barreira pré-Run), GRAFO (nome NAPI exacto `CoreCommApi`), OTA (campo +24 e 20/21 a 100%; `0xffffe2b1` ainda DESCONHECIDO), PERGUNTAS ((8)/74 esquema + (17) fórmula por PTX), RING (M3 = feedback VDC de 13 B; M1 = quadros; M4 = 2 listas de PIDs), CHECKLIST (33 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA48.md`. Dez frentes em paralelo — KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira, sem nenhum se resolver.

- **KE (itens 1225–1230) — KE-5 FECHADO a 100% (terceiro caminho: PTX LZ4 + matriz host); `ComponentOffsets` ausente; par 16 bits por fechar:** o PTX embutido é LZ4-block (descodificador próprio 5/5 OK: 1368→6272, 22424→279170, 7984→55057, 3040→8928, 1160→4244 B; PTX 8.7, sm_52; 68 `.entry` = 68 stubs); a função host `0xecb30` constrói a matriz YUV→RGB por Kr/Kb (BT.601 0.299/0.114, BT.709 0.2126/0.0722, BT.2020 0.2627/0.0593; escalas studio 1.1643835/1.1383928; `cudaMemcpyToSymbol` 3×) e prova que a linha 0 é R e a linha 2 é B (BT.601 studio: R `[1.1643835, 0, 1.596027]`, B `[1.1643835, 2.017232, 0]`); alfa no byte 3 (YUV→RGB deixa byte 3 = 0, posto depois pelo grafo); `ComponentOffsets` tem 0 ocorrências em todo o pacote (negativo); o par 16 bits RGBA64/BGRA64 fica parcial.
- **Q1 (itens 1231–1237) — `0x205e90` devolve o ÍNDICE; tabela de nomes 0–55 corrigida; cauda de `0x1f2d90`; nomes C++ DESCONHECIDOS (só PDB):** `0x205e90` devolve o índice do modo correspondente (w,h,fps, wildcard de fps), não a contagem (**C392**); tabela de nomes `0x1fbc40` classes 0–55 + default `"Base"` — classes 54/55 trocadas na R47 (**C393**); cauda de `0x1f2d90`: retry morto (só RGB32), três GetUINT32 (YUV_MATRIX/NOMINAL_RANGE/CHROMA_SITING), GUID `0x25dd48` → MF_MT_YUV_MATRIX (**C395**); `0x1f1970` default stride; catálogo dos 5 sítios `*0x108` (4× `IMFActivate::ActivateObject` + 1× callbacks de Telemetry, **C396**); nomes C++ de S/T/O DESCONHECIDOS — só o PDB `NvBroadcastCore.pdb` (GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`, age 1) os resolveria.
- **Q2 (itens 1238–1242) — thunk `0x75b50` atravessado; 5.º qword = ponteiro da imagem; escritor dos arrays NÃO EXISTE:** o thunk `0x75b50` é o `call_js_cb` da threadsafe function `"Notification for in mem capture image"` — cadeia Core → `0x5db50` caso 6 → `0x5d800` → tsfn → builder `0x5c560` → JS (segunda tsfn `"General Notification"`, thunk `0x75b30` → builder `0x5ca90`); o 5.º qword do registo do builder é o ponteiro para os bytes da imagem capturada (`memcpy` para ArrayBuffer `event_data.rawImage`); payload 0x38 B `{size, width, height, +0x18 ?, data_ptr, effect_id @+0x28}`; o 4.º qword (`+0x18`) fica parcial; o escritor dos arrays do singleton `+0xb8`/`+0xc0`/`+0xc8`/`+0xd0` NÃO EXISTE neste binário (prova exaustiva por 4 métodos) — arrays são perfis de avatar "baked", leitores mortos/defensivos.
- **Q3 (itens 1243–1252) — ids de camada mapeados; tempo de vida do stream FECHADO — a destruição EXISTE (C400 revoga a R47); `0x142390` = pós-processamento:** 9 dos 23 presets construídos pelo builder `0x143190` (0 MSK, 1 AF, 2 BLR, 6 DNO, 7 EC, 12 PFG, 13 PBG, 17 VIG blend-layer, 19 VKL); o stream nasce na criação do stage, sobrevive a rebinds e morre quando o stage é destruído — a destruição EXISTE (thunk `0x154f60`, teardown `0x143cc0`, dreno `cudaStreamSynchronize` `0x19e4f0`); VA de `NvAR_CudaStreamDestroy` corrigido para `0x1802490f8` (**C400** — o `0x180248af8` da R47 é a string `"model"`); `0x142390` é o stage de pós-processamento criar/revincular; 7 residuais parciais para a R49 (14 presets sem stage, Transfer PFG/PBG, `0x125550`, `0x14b770`, `0x1484b0`, `0x147f70`, stream NvVFX).
- **Q4 (itens 1253–1257) — qualidade sem consumidor vivo; 5 funções `0x21fxxx` = conclusão-por-erro; mutexes mortos; janela de latência; desc48 com leitor:** a qualidade (`+0x1c` = 21 = STREAMING_MEDIUM) não tem consumidor vivo no Core (115 leituras de `+0x1c`, 0 de decisão); as 5 funções `0x21fxxx` são os 5 caminhos de conclusão-por-erro do file preview worker (tag `[MDFLIO]`, só se o quadro ainda for o corrente); os mutexes `+0x00`/`+0x50` do descritor nunca são bloqueados (mortos); o vector `+0x218` é uma janela circular de latências por quadro (doubles, ms; tamanho = fps×5; média vs `1000/R × 1,1`; evento 25 com travão de 2 min; R = provavelmente o fps, ~85%); os 6 bytes do desc48 têm todos leitor em `0x131e40` (**C407** refuta a R46).
- **OLHOS (itens 1258–1266) — OL-13 a 100% (barreira pré-Run); `0x12a6b0` std::try_lock; `0x7ce0` negociação de formato; `0x16160` accessor do singleton; D-L8-1 residuais 65%:** `0x13ce60` (253 B, não 40 B — `.pdata` divide-a em 3) é a barreira entre streams CUDA paralelos (`cudaEventRecord`/`cudaStreamWaitEvent`, `cudaEventDisableTiming`); `0x12a6b0` (327 B) = `std::try_lock` do MSVC para 4 mutexes, `0x12a540` (364 B) = `std::lock`; `0x7ce0` (vcam) = negociação de formato DirectShow (tabela 2D, divisão /20, **C411**); `0x178a0` falha por throw de excepção C++ (**C413**); `0x159a0`/`0x161f0` = triple-buffer com seqlock por slot; `0x16160` é o accessor lazy do singleton consumidor (NÃO destructor, **C412**), GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715`; D-L8-1: `0x111240` é um inicializador de ÁUDIO (não da tabela de vídeo), 228 B/slot DESCONHECIDOS, init estática resolvida (90%) por hash SHA-256 idêntico.
- **GRAFO (itens 1267–1279) — nome NAPI exacto `CoreCommApi`; cadeia apply → setter; objIds 24/46/61; `0x12cd70`/`0x12ec50` = retargets:** `processador+0x108` = flag fonte de fundo (escritor do 1: `0x12b5b0`); `handle+0x00` = vector 4×0x10 B (ctor `0x133b20`, **C416**); `+0x1d0 = 1` escrito por `0x136910`; cadeia JS→Core completa `CoreCommApi → 0x5bae0 → 0x51ca0 → vtable[3] 0x57110 → modo 4 → 0x502e0 → export 0x9ab0 → setter 0x5b170` (apply começa em `0x57110`, não `0x5711a`, **C418**); tabela nome → callback dos 51 métodos NAPI; objId 24 = no-op (stub `0xfec0`), 46 = sem handler (−2), 61 = log de crash; `0x12cd70`/`0x12ec50` são retargets de resolução, não gatilhos de reconcile; unordered_map 16 slots / 8 lógicos / mask 7.
- **OTA (itens 1280–1291) — motor Env/Std isolado; cauda do InvokeApp a 100%; campo +24 e 20/21 a 100%; `0xffffe2b1` ainda DESCONHECIDO:** `InvokePhase` (Env `0x1017ede0`, Std `0x1024bd40`) com decisão fail/ignore (abort sse `this+0x2c==1` OU (`==0` AND onError==1)); cauda de `InvokeApp` (`0x10111410`): exit code vs lista SuccessCodes, senão `0xe0e00059`; interface `INVAppSuccessCode` (IID `{E309D885-F1EF-4471-9386-778F5F94FBC5}`); censo `0xffffe2xx` completo (15 códigos) + resolver `NvCV_GetErrorStringFromCode` (`0x1400163a0`); e2ac=MODEL provado (~95%), b1 ainda DESCONHECIDO (SELECTOR ~60%, UNIMPLEMENTED ~30%); campo +24 empacotado (low dword = minimum GPU series 30/40, high dword = minimum tensor cores 0); **20 = Video Super Resolution, 21 = Video Frame Generation**; ciclo de topo App estreitado (só 2 instanciações `INVCommonPhaseImpl`; App usa InvokePhase autónomo `0x1010f210`).
- **PERGUNTAS (itens 1292–1296) — (8)/74 esquema resolvido; (8)/81 mecanismo mapeado, nomes DESCONHECIDOS; (17) fórmula por píxel resolvida via PTX:** `av_stream_dump_config = {enabled, dump_directory}` vive em `%ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\config\global_config.bin` (o `.json` é nome lógico/override); valores por defeito DESCONHECIDOS (`.bin` ofuscado, 6 vias de cifra excluídas, período 32/64); (8)/81: builder do objecto de estado (15 propriedades) + notificação (`state_type` ∈ {1,2,3}, enum diferente do 1–6) — nomes dos estados 1–6 DESCONHECIDOS; (17): payloads PTX são LZ4-block (SHA-256 idênticos aos da KE) e a fórmula é `over = dst + (src−dst)·A/255` (+0.5, truncar), YUV↔RGB matmul 3×3 + offsets + clamp, rotação 180° por inversão de índices, blur por `fma`, vinheta elíptica com limiar 1.0; bytes SASS DESCONHECIDOS-por-ferramenta (só nvdisasm/cuobjdump).
- **RING (itens 1297–1323) — M3 = feedback VDC de 13 B; M1 = quadros; M4 = 2 listas de PIDs; flip = sinal de biHeight:** `+0x1880` é o sinal de flip `filtro+0x19e8` (±1) e `+0x187c` o byte de flip; `biHeight = h × sinal de flip` (OBS −1, apps +1); `0xe780` = slot 3 da vtable `0x59828` (gate/override do OBS); M3: ficheiro de 13 bytes (estado `+0x0`, contador `+0x8`), canal de feedback VDC com ack por quadro; M1 = os quadros de vídeo; M2: origem por `memcpy`, chave `"8257aa14f57b434a6b2a98c"`; M4: payload = 2 listas de PIDs ≤256 (DLL-loaded, streaming-active), produtor `0x212dc0` = "VDC App Tracker function", cabeçalho (locks `+0x0`/`+0x4`, refcount `+0x8`, em-curso `+0xc`); `0x137d0` é um acessor TLS, não do M4 (**C435**); 6 residuais parciais para a R49.
- **CHECKLIST:** 33 entradas novas [ ] + 1 por referência (KE: 4, Q1: 3, Q2: 1, Q3: 3, Q4: 4, OLHOS: 16, GRAFO: 0, OTA: 0, PERGUNTAS: 1, RING: 1); canónico 2462 → 2522 linhas, md5 `6fae9954…`; 3 cópias idênticas.
- **Correções C389–C435** (ver índice §4); itens 1225–1323 (74 por inteiro, 25 parciais); 9 parciais antigos viraram por inteiro (1170, 1178, 1179, 1194, 1207, 1212, 1214, 1217, 1219); triagem §0(f): 107 perguntas únicas (80 resolvidas, 24 estreitadas, 3 abertas); (17) resolvida (fórmula sem o toolkit) + (8) estreitada (74 esquema resolvido, 81 nomes + valores por defeito por fechar). **C400:** a R47 errou o VA de `NvAR_CudaStreamDestroy` — o Core destrói os streams dos stages. **C389:** "78 símbolos" → 73. **C386→C435:** ver índice §4.

  §7.49. Abertos para a 48:

  §7.50. Abertos para a 49: residuais da R48 por frente (ver relatório R48 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16). KE-5 90%→100% + residuais da R47 por frente (ver relatório R47 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).

### 7.51 Quadragésima nona rodada — Par 64 bits FECHADO a 100%, fábrica SourceReaderCallback, 4.º qword = 4 Bpp, Transfer/retarget/stream, qualityMode = relight, CheckMediaType, FrameConfig, ciclo App a ~90%, descodificador da config, CRC-32, SetFormat trocado, CHECKLIST (68 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA49.md`. Dez frentes em paralelo — KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira, sem nenhum se resolver.

- **KE (itens 1324–1326) — Par 64 bits FECHADO a 100% (RGBA64 metades trocadas sem perda, BGRA64 R|B com perda irreversível; único leitor espera o layout correcto; round-trip não preserva a imagem); `matRgb2Yuv` sem escritor no pacote (1 ocorrência, uma leitura); lançamento dos kernels 64 bits por traçar:** o executor simbólico simulou os 12 escritores `YuvToRgb` 64 bits do PTX1 — RGBA64 sai `[B, 0, R, G]`, BGRA64 sai `[R|B, 0, 0, G]`; o global host `matRgb2Yuv` (`0x1802c3100`) tem 0 escritas no Core (**C436** corrige a frase da R48 sobre a cópia por `memcpy`).
- **Q1 (itens 1327–1330) — Fábrica `0x1f16e0` cria `SourceReaderCallback` (RTTI directa: 5 bases; vtable primária 6 slots, secundária 29); 3 sítios + fábrica-irmã `0x1ff200` (DShow); callbacks de Telemetry `+0x68`/`+0x108` identificados a 100% (`NvTelemetry64.dll` 25/25 exports); nomes C++ de S/T/O DESCONHECIDOS — só PDB (755 `.pdb`, 0 do Broadcast):** a vtable `0x262110` tem 6 slots, não 30 (**C439**); o objecto de `ActivateObject` em `0x1ec9ed` não é a saída da fábrica (**C440**).
- **Q2 (itens 1331–1336) — 4.º qword `+0x18` = constante 4 (bytes por pixel, 4 canais RGBA); dois escritores byte-idênticos, busca exaustiva sem terceiro; três provas de que o buffer é RGBA cru; a captura "PNG em memória" não é PNG (C442); nenhum caminho indirecto lê `+0x18`:** o produtor é `NVMXNCLT_SetCoreBackendMetadata` → setter `0x180045530` → `CoreNotify 0x18003fc60`.
- **Q3 (itens 1337–1345) — Builder só conhece 9 tipos (FNV-1a 9/9); `0x125550` tem 3 chamadores directos (todos em `0x128fb0`); `0x14b770` = retarget, `0x1484b0` = reconciliador de pós-processamento, `0x147f70` = rebind por snapshot de 16 B; ciclo de vida do stream NvVFX completo (thunks `0x11dd90`/`0x11de30`); escritor de modo = `ResolutionRetarget 0x122460` (R = fps, 90%); nó tipo 21 = `PVSR`, podado no reconcile:** **C444** (`0x125550` TEM chamadores), **C445** (`"NvVFX_CudaStreamDestroy"` não está em `0x14f1fa`), **C446–C450** (R, divisão inteira, ctor do processador-local, tamanhos, aspecto vs fps).
- **Q4 (itens 1346–1352) — `qualityMode` é um booleano do relight, defeito `true` (98%), guardado em `+0x128` via `NVMXNCLT_SetObject`; comportamento das 5 funções `0x21fxxx` a 100%, invocador provado AUSENTE (negativo); `0x136910` é o inicializador do compositor (4× `NvCVImage_Alloc` BGRA/U8, preto opaco); F122 monta o desc48 do formato externo (fps 30/1 por defeito):** **C451** (`0x136910` lê desc48+0x8/+0xc), **C452** (`0x131e40` é o aplicador do formato), **C453** (helper `0x1800d93b0` só em 3 das 5).
- **OLHOS (itens 1353–1369) — `0x7ce0` = `CheckMediaType` (não SetFormat); slot 15 = DecideBufferSize (base `_purecall`); slot 9 = SetMediaType (95%); `0x200e0` = `CMediaType::Set`; `0x10010` = aplicador de formato; `0x1802162d0` é o stub no-op do CFG; Output Bridge = Boost.Interprocess (mapa completo); "tabela de modelos" = tabela de 15 PATHS ANSI de 260 B; hash `8257aa14…` = chave do descodificador da config (reconciliação com as PERGUNTAS):** **C454** (CheckMediaType), **C455** (stub CFG), **C456** (tabela de paths), **C457** (hash lido), **C458** (gate `+0x18c4`).
- **GRAFO (itens 1370–1391) — Layout do `FrameConfig` a 95% (mapa em `+0x28`, `[3]`/`[4]` = fps num/den, `[5]`/`[6]` = w/h de saída; mapa sempre vazio); 8 métodos NAPI extra; jump table re-decodificada (idêntica); eyeContact sem actualizar em quente; flag `+0x2f6b` bloqueia eyeContact/bgBlur com −901; tabela estática de 15 efeitos; tabela NAPI da R48 deslocada de um (C460); máscara do export `0x9ab0` = {24, 38, 61} (C461); T1 pelo dispatcher `0x5d000` (C462).**
- **OTA (itens 1392–1396) — Ciclo de topo App a ~90% (novo App IID `{089538BF-…}`, executor `0x101622a0`; driver real no payload SFX); escritor de `this+0x2c` resolvido (1→"fail" / 2→"ignore"); valor 46 = "no RTX GPU" a 100%; 19 DESCONHECIDO (via TLS); `0xffffe2b1` ainda DESCONHECIDO — SELECTOR ~55–60% (contra-indícios novos):** **C465** (GUID é IID, não CLSID), **C466** (`+0x78` é enum), **C467** (e2aa/e2ab rebaixados).
- **PERGUNTAS (itens 1397–1399) — 1293 RESOLVIDO a 100%: descodificador Core `0x19baa0` / `.node` `0x9b130` (SUB-par/XOR-ímpar, chave de 64 chars `8257aa14…`); `global_config.bin` e `common_config.bin` a 100,0% printable, round-trip byte a byte; `av_stream_dump_config = {"dump_directory": "", "enabled": false}`; 1294 (nomes dos estados) e 1296 (`envydis` indisponível) DESCONHECIDOS por regra de parada:** **C468** (o descodificador é o chamado do loader), **C469** (a cifra mista explica as medições da R48).
- **RING (itens 1400–1406) — `0xc1a10` = validador de ficheiro de origem `[MDFLIO]` (6 razões acumuladas); listas locais preenchidas pelo tracker `0x212dc0`; escritor de `produtor+0x31f8` = ctor (`movl $0x3`, triple-buffer); checksum M2 = CRC-32/ISO-HDLC (Core `0x214500`, não vcam `0x14500` — C470); locks M4 com timeout de 1 s e throw; slot 3 = `SetFormat`, slot 4 = `GetFormat` — trocados face ao SDK (C473); RTTI com RVAs de 32 bits.**
- **CHECKLIST:** 68 entradas novas [ ] + 1 por referência (KE: 5, Q1: 4, Q2: 1, Q3: 9, Q4: 7, OLHOS: 17, GRAFO: 12, OTA: 5, PERGUNTAS: 1, RING: 7); canónico 2522 → 2624 linhas, md5 `e3a1e592…`; 3 cópias idênticas.
- **Correções C436–C474** (ver índice §4); itens 1324–1406 (69 por inteiro, 14 parciais); 19 parciais antigos viraram por inteiro (1230, 1236, 1241, 1248, 1249, 1250, 1251, 1252, 1253, 1265, 1268, 1291, 1293, 1318, 1319, 1320, 1321, 1322, 1323); triagem §0(f): 107 perguntas únicas (80 resolvidas, 24 estreitadas, 3 abertas); (8) estreitada de novo (valores por defeito resolvidos, nomes + SASS por fechar); §0(f) harmonizado (linha resumo da R45 "61/30/16" actualizada para 80/24/3). **C454:** `0x7ce0` é CheckMediaType, não SetFormat. **C468:** o descodificador é o Core `0x19baa0` / `.node` `0x9b130`. **C470:** o checksum é o Core `0x214500`.

  §7.51. Abertos para a 50: residuais da R49 por frente (ver relatório R49 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).


