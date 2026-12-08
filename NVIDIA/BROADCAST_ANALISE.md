# Análise Individual — NVIDIA Broadcast (Eye Contact / Maxine)

**Arquivo individual do Broadcast. Tudo que for encontrado sobre o Broadcast vai
aqui — download, inspeção, pipeline, código-fonte, como é feito, pesos, trava RTX,
metodologia — para consultar direto, sem ficar preso só na memória e sem se perder.
Complemento do PLANO_MESTRE.md: este arquivo é só o Broadcast; o Plano Mestre
continua sendo o arquivo das regras, do objetivo e do fluxo geral.**

Atualizado em: 2026-12-04 04:00 -03 — mapeamento completo concluído
(MAPEAMENTO_COMPLETO.md). Inspeção profunda do executável feita: strings,
PE e cabeçalho do `app.asar` extraídos diretamente do programa.
**Segunda rodada concluída em 2026-12-04 (04:06–04:30 -03):** inventário PE
completo (32 arquivos), radare2 instalado, desmontagem direcionada com
`objdump` + caça de xrefs — ver §3.4 e
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA2.md`.
**Terceira rodada concluída em 2026-12-04 (04:51–09:00 -03, aprox.):**
Ghidra 12.2 instalado (com JDK 25), DIE 4.0.0, descompilação do Core e do
ThinClientExt (`isTensorCoreGPU`, escrita no hosts, portão RTX+driver),
extração completa do gateway MCP do `app.asar`, leitura do `.inf` do driver
de voz e dos 5 HDRs da luz virtual — ver §3.6 e
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA3.md`.

**Regra do Tonny para este arquivo (2026-12-04 03:54): a fonte principal é SEMPRE
o executável / programa baixado do NVIDIA Broadcast, não a internet. Inspecionar
a fundo o arquivo executável, focar no código que está dentro do programa e
extrair a informação diretamente dele. A internet só entra como complemento,
para tirar dúvidas. Toda informação tem que ser originada do programa real,
porque estamos criando o nosso a partir dele. Neste arquivo, separar claramente:
"extraído do executável" vs "complemento da internet".**

**Regra do Tonny (2026-12-04 04:56): este arquivo tem que ter TUDO do arquivo
em si, extração completa — não só os olhos. O foco na verificação é os olhos,
que é o nosso objetivo principal, mas se descobrir informação de outra área
dentro do arquivo (fundo, áudio, enquadramento, luz, etc.), cadastra e registra
também. Nada pode faltar.**

**Regra Mestre — Loop de 100 rodadas (2026-12-04 04:58, extremamente importante):
a inspeção funciona em rodadas, quase um loop infinito, até 100 rodadas. Cada
rodada testa de uma forma diferente, verifica, tenta, busca alternativa, sempre
mexendo no executável, sempre focado no executável e nos olhos, mas pegando
tudo que aparecer. Se tiver dúvida, pesquisa na internet sobre aquele assunto
e volta para a rodada e para o objetivo. Ao fim de cada rodada, documentar o
que foi feito e o que falta, para a próxima começar de onde parou. Rodadas:
1 = inspeção inicial, 2 = radare2/pefile/objdump, **3 = concluída (Ghidra +
alternativas — ver §3.6)**, 4 a 100 = próximas, cada uma com ângulo diferente.**

**Regra do caminho do nosso sistema (2026-12-04 06:13): NÃO recriar os arquivos
do Broadcast sem a trava nem burlar a checagem deles — mesmo se desse, não
adiantaria, porque o modelo não está no instalador e precisa de CUDA/Tensor
Cores que a RX 580 não tem. O caminho é criar o NOSSO próprio sistema, com a
mesma estrutura do Broadcast e sem trava, rodando no processador (CPU), sem
RTX e sem NPU. A engenharia reversa serve para copiar a estrutura/metodologia,
não o arquivo deles. Quando a base estiver 100% rastreada, aplicar tudo na
v0.4 do projeto Contato Visual.**

## 1. O que é o programa

- NVIDIA Broadcast, versão **2.3.0** (build 71988672), app gratuito para RTX.
- Página oficial: https://www.nvidia.com/pt-br/geforce/broadcasting/broadcast-app/
- Funções: Voz de estúdio, redução de ruído/eco, fundo virtual, luz virtual,
  **Eye Contact (contato visual)**, enquadramento automático, RTX Video Super
  Resolution, processador de arquivos, servidor MCP.
- Para nós, só interessa o **Eye Contact**. O resto é contexto.
- Requisitos oficiais: Windows 10/11 64-bit, GPU GeForce RTX 2060 / Quadro RTX 3000 /
  TITAN RTX / RTX Spark ou superior, 8 GB RAM, CPU i5 8600 / Ryzen 5 2600 ou superior,
  driver 572.61 ou superior, internet durante a instalação.

## 2. Download — o arquivo que foi baixado

- URL oficial: https://international.download.nvidia.com/Windows/broadcast/2.3.0/NVIDIA_Broadcast_v2.3.0.71988672.exe
- Arquivo local: `inspecao-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`
- Tamanho exato: **198.199.864 bytes = 189,0 MiB (198,2 MB)**
  (Tonny lembrava 192–193 MB; o valor real é 189 MiB)
- SHA256: `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`
- Motivo do download no servidor: o upload só permite 100 MB, então o arquivo
  de ~198 MB não pôde ser enviado pelo Tonny.
- Nada foi instalado, executado ou extraído além de listagem por metadados.

## 3. Inspeção do instalador — o que tem dentro

Relatório completo: `inspecao-broadcast/INSPECAO_BROADCAST.md` (222 linhas).

- Tipo: auto-extrator **7-Zip SFX**. Casquinha PE32 de 32 bits (~1 MB) que extrai
  para `%temp%\NVIDIAMaxineClient` e roda `setup.exe`.
- Descompactado: **283 entradas (265 arquivos + 18 diretórios) / 733.905.263 bytes (~700 MiB)**.
- Pastas principais:
  - `NvMaxineClient/ui/` — interface (Electron/Chromium)
  - `NvMaxineClient/nv/` — núcleo do Broadcast + comunicação
  - `NvMaxineModels/` — utilitários e manifesto de modelos
  - `NvMaxineVAD/` — driver de áudio virtual
  - `NvMaxineVirtualCamera/x64` e `/x86` — filtro de câmera virtual (32 e 64 bits)
- Organização: UI Electron separada do processamento
  (`NVIDIA Broadcast.exe` 201 MB + `app.asar` 104 MB na frente;
  `NvBroadcastCore.dll` de só 3 MB atrás), câmera virtual pequena e separada
  (~563 KB), OpenCV 4.10 empacotado inteiro (72 MB), configuração fora do código
  (`.bin`/JSONs de config).
- A NVIDIA shippa uma Skill para agentes dentro do instalador
  (`skills/nvidia-broadcast/SKILL.md`, 41.930 bytes, + `evals.json`, `BENCHMARK.md`)
  e um servidor MCP (`NvBroadcastMCP.exe`, 828 KB).

### 3.1 O achado principal — os modelos NÃO estão no instalador

- **Nenhum `.onnx`, `.trt`, `.engine`, `.pt` ou `.weights` no instalador.**
- Os modelos Maxine chegam por **OTA após a instalação**
  (manifesto `FeatureVersionList.txt` de 232 bytes +
  `NvBroadcastInstallerOTAUtility.exe` + `libcurl`/`libssl`),
  só após confirmação de RTX.
- Ou seja: **não existe "arquivo do Eye Contact" para copiar.**
  Não há código-fonte do modelo nem pesos dentro do arquivo baixado.
- Limite: nada foi rodado (Linux, sem RTX) e os modelos não estão no pacote
  — o processamento de IA depende de runtime baixado depois + Tensor Cores,
  que a RX 580 não tem. **Atualização 2026-12-04 04:00:** as DLLs pequenas e
  o `app.asar` JÁ foram inspecionados por dentro (strings, cabeçalho PE e
  cabeçalho JSON do asar) — ver §3.2 e §3.3. O que continua fechado: os
  modelos (só por OTA após RTX) e o conteúdo dos `.bin` cifrados.

### 3.2 Inspeção profunda do binário — extraído do executável (2026-12-04)

Ferramentas: `strings`, `pefile` (cabeçalho PE: imports/exports/seções),
listagem 7z. Detalhe completo em
`inspecao-broadcast/INSPECAO_BROADCAST_PROFUNDA.md` e em
`MAPEAMENTO_COMPLETO.md` §4.

**`NvMaxineClient/nv/NvBroadcastCore.dll` (3.209.328 bytes, x64):**
- Compilado **ter 2026-10-06 19:46:46** (rabin2 -I, 2ª rodada), GUID
  `62815B39099A4325A9F2D76832BBEC341`, canary + NX, PDB
  `NvBroadcastCore.pdb`. Inventário PE completo dos 32 arquivos do pacote
  em `~/.cache/bc2/pe_inventory.txt` (736 linhas) — ver §3.4.
- Seções PE: `.text` 2.258.944, `.rdata` 532.992, `.data` 28.672,
  `.nv_fatb` **259.072** (fat binary CUDA — kernels compilados embutidos),
  `.nvFatBi` 512, `.rsrc` 46.080.
- Contagens de strings (case-insensitive): CUDA **716**, TensorRT 3, Gaze 11,
  EyeContact 2, nvml 31, **onnx 0, cudnn 0**.
- Strings do Eye Contact: `CamEyecontact`, `enableEyecontact: Enable:`,
  `eye_contact`, classe `NvMaxineGazeWarp`, efeito `GazeRedirection`,
  `Face Gaze Warp Models`, `Error creating/loading/re-loading Gaze
  Redirection effect`, `Error setting CUDA graph for gazewarp`,
  `Error setting eye size sensitivity`, `Error setting output gaze
  direction`, `Error setting output gaze vector`,
  `NvAR_Parameter_Config_EyeSizeSensitivity`,
  `NvAR_Parameter_Output_GazeDirection`,
  `NvAR_Parameter_Output_OutputGazeVector`.
- Strings de GPU/validação: `GPU UUID = `, `CUDA device count = `,
  `CUDA device GPU name = `, `GPU Device ID = `, `GPU subSystemId = `,
  `best GPU major/minor = `, `tensorCores=`, `| Number of tensor cores : `,
  `Trying next tensor-core GPU if available.`, `using CUDA device `,
  `failed to destroy its CUDA context`, `pipeline is Nvidia Maxine`,
  `%ProgramW6432%\NVIDIA Corporation\NVSMI\`, `rolling avg raw GPU util`,
  `Best GPU preselection failed. Trying OTA validation fallback across
  tensor-core GPUs.`, `OTA validation failed for all available tensor-core
  GPUs.`, `No tensor-core GPU candidate available for OTA validation.`,
  `Video OTA validation failed for GPU index = `,
  `Video OTA validation passed but GPU info refresh failed for GPU index = `,
  `No Tensor core GPU found!`, `No Nvidia RTX GPU found in active mode.
  Device ID: `, `Model validation failed.`,
  `after successful Video OTA validation.`,
  `An error occurred while creating a TensorRT context`,
  `TensorRT enqueue failed`.
- Imports: `nvcuvid.dll` (decodificação por hardware), `nvEncodeAPI64.dll`
  (NVENC), `opencv_world4100.dll` (só 11 funções: `imread`, `flip`,
  `resize`, `cvtColor`, `putText`, `getTextSize`...), `libcurl.dll`,
  `MFPlat.dll`/`MFReadWrite.dll` (Media Foundation), `d3d11.dll`
  (`D3D11CreateDevice`), `pdh.dll` (contadores de desempenho — uso de GPU),
  `bcrypt.dll`, `dbghelp.dll`.
- Exports (38): `NVMXNCLT_*` — **Maxine Thin Client**
  (`NVMXNCLT_InitializeMaxineThinClientCore`, `Get/SetObject`,
  `Get/SetUint32/64`, `SetString`, `FreeMemory`);
  `NVAFXPLUGINAPI_*` (`StartPipeline`/`StopPipeline`,
  `MapDispatchTable`, `GetEffectEndpoint`, `EnumAudioEndpoints`,
  `TestDenoiserEffect`); `NvCVImage`; `NvOptimusEnablementCuda`.
- **O que isso prova:** o núcleo é um *thin client* que empurra os quadros
  para a GPU via CUDA/TensorRT/NVENC; o código de GPU já vem embutido
  (`.nv_fatb`); não há nada de ONNX/CPU no núcleo.

**`NvMaxineModels/NvBroadcastInstallerOTAUtility.exe` (2.481.264 bytes):**
- CUDA 679 ocorrências nas strings, TensorRT 3, Gaze 11. Seção
  `.nv_fatb` de 67.584 bytes.
- Classes de efeito: `NvMaxineAIGS`, `NvMaxineBlur`, `NvMaxineDenoising`,
  `NvMaxineFaceDetect`, `NvMaxineFaceTrack`, `NvMaxineFrameGeneration`,
  **`NvMaxineGazeWarp`**, `NvMaxineResize`, `NvMaxineStudioRelighting`,
  `NvMaxineSuperResolution`, `NvMaxineTransfer`, `NvMaxineUpscaler`,
  `NvMaxineVignette`.
- Kernels CUDA de compositing: `compositeGPU_kernel`,
  `blendSingleLayerGPU_*`, `compositeOverZeroGPU_kernel`.
- Flags de linha de comando: `--filepath` (arquivo de versão de features
  p/ instalação offline), `--getfeaturecount`, `--install`, `--offline`,
  `--uninstall`, `--retries`.
- Exports: `NvAFX_CreateEffect`, `NvAFX_DestroyEffect`, `NvAFX_Load`,
  `NvAFX_Run`, `NvAFX_SetString`, `NvAFX_SetU32`,
  `NvCV_GetErrorStringFromCode` — o utilitário OTA é construído sobre o
  mesmo SDK Maxine (API NvAFX).

**`NvMaxineClient/nv/NvBroadcastMCP.exe` (828.016 bytes):**
- Ponte stdio → HTTP do gateway. Strings: *"Bridges an MCP client that
  speaks stdio to the NVIDIA Broadcast"*, *"NVIDIA Broadcast is not
  running. Start it and try again."*, *"No readable gateway config;
  NVIDIA Broadcast is not running."*
- Imports: `WINHTTP.dll` (WinHttpConnect/OpenRequest/SendRequest...),
  `WINTRUST.dll` (`WinVerifyTrust`), `CRYPT32.dll`. Sem exports.

**`NvMaxineVirtualCamera/x64/NvVirtualCameraFilter_x64.dll` (563.312 bytes):**
- Classes `RTXVirtualCamera` / `RTXVirtualCameraStream`. Exports COM
  padrão: `DllCanUnloadNow`, `DllGetClassObject`, `DllMain`,
  `DllRegisterServer`, `DllUnregisterServer`. Sem verificação de GPU.
  Flip/rotação via WindowsCodecs (EXIF JPEG).

**`NvMaxineModels/NvMaxineModels.nvi` (18.811 bytes):**
- `<custom name="NvBroadcastSupportedGPUCheck" ... level="critical"/>`
- `<custom name="NvBroadcastMinDrvCheck" ... level="critical"/>`
- `<string name="SupportedDriverVersion" value="572.61"/>`
- Mensagem exata: *"NVIDIA Broadcast does not support your current GPU. An
  NVIDIA RTX-enabled GPU is required."*

**`NvMaxineClient/nv/MaxineThinClientExt.dll`:**
- Função `isTensorCoreGPU()` + driver ≥ 572.61. Mensagem: *"It's not a RTX
  system with a driver version greater than or equal to 572.61"*
  (relatório profundo).
- **2ª rodada (2026-12-04):** a DLL **não tem nenhum import de CUDA/NVML**
  — só KERNEL32, ADVAPI32, SHELL32, ole32, OLEAUT32, SHLWAPI e
  **SETUPAPI (25 funções)**. A checagem offline **enumera os dispositivos
  de vídeo pelo SetupDi e lê a versão do driver no registro** — não
  consulta a CUDA. A camada 2 da trava é, portanto, uma checagem de
  **dispositivo + registro**, não uma prova de capacidade de GPU. Ver §3.4
  e §6.
- **CORREÇÃO — 3ª rodada, run 4 do Ghidra (ver §3.6):** a conclusão acima
  está **superada**. O `isTensorCoreGPU()` (`FUN_10004ff0`) usa **NvAPI**
  resolvida dinamicamente por `nvapi_QueryInterface` (por isso não há
  import estático de NvAPI/CUDA/NVML): `NvAPI_EnumPhysicalGPUs`
  (0xe5ac921f) + `NvAPI_GPU_GetArchInfo` (0xd8265d24) +
  `NvAPI_GPU_GetGPUInfo` (0xafd1b02c) +
  `NvAPI_SYS_GetDriverAndBranchVersion` (0x2926aaad). A checagem é:
  `tensorCores` (offset 20 de `NV_GPU_INFO_V2`, versão 0x20050) != 0
  **E** arquitetura (offset 4 de `NV_GPU_ARCH_INFO_V2`, versão 0x20010)
  **> 0x15f (351)** = Turing (0x160) ou mais novo. Os imports SETUPAPI
  existem na DLL, mas servem a outras funções da extensão do instalador.
  Confirmado contra a tabela oficial pública `NVIDIA/nvapi`
  (`nvapi_interface.h` + `nvapi.h`, MIT).
- **2ª rodada:** o Core também valida na telemetria — *"Init telemetry
  graphic driver validation failed | Not Tensorcore GPU."*

**`NvMaxineClient/nv/psl.dll` (30.832 bytes):** só strings genéricas, nada
de Eye Contact.

### 3.3 `app.asar` — a interface (extraído do executável, 2026-12-04)

- Arquivo: `NvMaxineClient/ui/resources/app.asar`, **109.414.492 bytes**.
  Cabeçalho: 16 bytes iniciais + JSON de **4.724.563 bytes** (cada arquivo
  com hash SHA256 de integridade, blocos de 4.194.304 bytes). Lido sem
  extrair os 104 MB.
- **17.860 arquivos, 104.689.912 bytes:** `node_modules/` 17.800 arquivos
  (inclui `@modelcontextprotocol`), `build/` 59 arquivos (o app),
  `package.json` 1 arquivo.
- **A lógica do Eye Contact NÃO está na UI.** Nenhum arquivo com
  eye/gaze/rtx/gpu no nome (só ícones `edit-eye-dropper`). No bundle
  principal (`build/static/js/main.9a096b52.js`, 6.632.460 bytes),
  `eye_contact` aparece **1 vez** e `eyeContact` **1 vez** — só em tabela
  de strings de localização. `gaze`: 0 vezes.
- **Gateway MCP legível, sem nenhuma menção ao olho:**
  `build/electron/gateway/tools/effects.tools.js`,
  `services/effectService.js`, `constants.js`, `gatewayServer.js` — 0
  ocorrências de "eye". Os ids de efeito são dinâmicos: o gateway valida
  o `effectId` contra um catálogo que vem do app em execução.
- **Código Electron principal ofuscado:** `build/electron/main.js`
  (191.173 bytes) e `build/electron/nbx-gateway.js` (45.251 bytes) usam
  ofuscação por array de strings com rotação (`a23_0x...`). Não vale a
  pena tentar ler; a lógica de IA não está lá.

### 3.4 Segunda rodada — desmontagem direcionada (extraído do executável, 2026-12-04)

Detalhe completo: `inspecao-broadcast/INSPECAO_BROADCAST_RODADA2.md`.
Ferramentas: `pefile` (inventário dos 32 PEs), `rabin2` (radare2 5.5.0,
**instalado via apt nesta rodada**), `objdump` (desmontagem direcionada),
script próprio de xrefs (LEA RIP-relativos no Core, referências absolutas
no ThinClientExt 32 bits). **Ghidra não instalado nesta rodada — decisão
registrada:** precisaria de OpenJDK (~200 MB) + download (~400 MB) + ≥ 2 GB
de RAM; a máquina tinha ~1 GB livre. **Atualização (rodada 3): essa decisão
foi revertida — o Ghidra 12.2 FOI instalado, com OpenJDK 25, em modo
headless com heap de 768 MB (ver §3.6).** FLOSS/capa não tentados (sem valor aqui:
as strings estão em claro). Metodologia de análise estática da internet
aplicada (identificação → strings ASCII+UTF-16 → imports/exports →
desmontagem → xrefs).

**Achados novos:**
- **Função de setup do GazeWarp (Core 0x180167c00):** constrói os nomes
  dos parâmetros como `std::string` e chama um setter genérico do SDK
  (call 0x180155670). Parâmetros ajustados: `NvAR_Parameter_Config_Landmarks_Size`
  ("Error setting number of landmark points" — o cliente escolhe 68 ou
  126 pontos), `NvAR_Parameter_Config_EyeSizeSensitivity`,
  `NvAR_Parameter_Config_EnableLookAway`, `UseCudaGraph`, e as saídas
  `NvAR_Parameter_Output_GazeDirection` /
  `NvAR_Parameter_Output_OutputGazeVector`. Região 0x180169400 é o caminho
  de **recarga** ("Error re-loading Gaze Redirection effect"). **Nenhuma
  checagem de faixa (2–6) do EyeSizeSensitivity no cliente** — a faixa é
  aplicada dentro do SDK/modelo.
- **Mecanismo de latência decodificado (Core 0x180128a00):** constantes
  **1000.0** (0x180232058) e **1.1** (0x180245be0); auxiliar 0x180122200
  retorna `campo[0x198]/campo[0x19c]` = fps. Limiar = **(1000/fps) × 1,1
  = 110% do orçamento de quadro** (a 30 fps: 33,33 ms → **36,67 ms**).
  Log: *"Sending high effect latency notification (VIDEO, event 25) |
  average frame latency = ... ms (frame budget ... ms + ... ms exceeds
  threshold ..."*. Cooldown: divisor 60.000.000.000 (`movabs
  $0xDF8475800`) comparado com 2 — coerente com relógio em nanossegundos
  e **~120 s entre avisos (inferência, unidade não provada)**. Evento
  com campos 0x25 (37) e 0x2f (47).
- **`specular` é do relighting, não do olho:** 1 ocorrência no Core
  (VA 0x18022cc78), em bloco de parâmetros de relighting (`specular=`,
  `, specular strength: `, `Error Setting Specular Strength`,
  `ProcessMediaFile: relight effect id=`). **Nenhuma string sobre reflexo
  no olho** nos 9 binários. **`DetectClosure` 0 vezes** em todos os
  binários e na Skill — o cliente nunca ajusta piscada/oclusão; fica no
  padrão do SDK/modelo.
- **`nvbcast_vfx_rl` identificado:** é **"Studio lighting models"**
  (relighting / luz virtual; efeito `virtual_key_light`, warmth 0–1 na
  Skill). Mas o manifesto continua sem ele — motivo DESCONHECIDO, com 3
  hipóteses (download sob demanda ao ligar a luz virtual; embutido no
  pacote base `nvbcast`; manifesto antigo v0.8.0).
- **URL de download dos modelos: negativo verificado** — nenhuma string
  `ota-downloads` nos 9 binários; a URL não está fixa no programa,
  provavelmente vem do servidor (API de config localizada).
- **`.bin` cifrados — só metadados:** `common_config.bin` 452 bytes,
  entropia 6,93; `global_config.bin` 24.576 bytes, entropia 7,12;
  compartilham os primeiros **13 bytes** do cabeçalho
  (`8b 66 76 65 b5 3e 76 72 ac 70 7a 36 3e 57`). Conteúdo DESCONHECIDO;
  não tentei decifrar.
- **Caminhos PDB** revelam o build: instalador em
  `C:\JenkinsLocalRoot\workspace\InstallCore_VS2022\...`, ThinClientExt
  em `C:\OWN_WORK\Office_Work\Codebase\maxine-thin-client\...`, OTA
  utility em `C:\builds\maxine-clients\maxine-thin-client\...`,
  telemetria em `C:\dvs\p4\build\sw\gcomp\rel\src\NvTelemetry\...`,
  OpenCV em `C:\Users\siddherthab\Downloads\opencv-4.10.0\...`.
- **`NvTelemetry64.dll`** (8.169.072 bytes, 31 exports): cliente de
  telemetria completo (sockets, LDAP, certificados). O Core **não a
  importa diretamente** — carregamento provavelmente dinâmico (não
  provado).

### 3.5 Configs — lido diretamente do programa (2026-12-04)

- `super_config_helper.json`: **124 chaves**. Look-away:
  `video_override_server_lookaway_config`, `video_max_look_away_offset`,
  `video_min_look_away_interval`, `video_look_away_interval_range` →
  `video_client_config.json`. `default_value_eyecontact` →
  `defaults_config.json > defaults > MaxineEffects > CameraEffects >
  eyeContact > enabled`. `default_value_natural_gaze` → `eyeContact >
  value > checkbox` (checkbox "natural gaze"). Defaults de
  microfone/fundo/livePortrait/S2S, chaves `mai_*`/`liveportrait`/`s2s`,
  `auth_override.json` (auth_endpoint, token_endpoint, kas_endpoint,
  client_id, grant_type), chaves GUID ofuscadas em `global_config.json`.
  **O look-away é configurado no servidor** (`override_server_...`) — no
  nosso projeto ele é local.
- `telemetry_config.json`: logLevel 3, `activationUrl`
  `https://activation.gfe.nvidia.com`, destino "maxine",
  `workingDirectory` `<RoamingAppData>/nvidia-broadcast/telemetry/`,
  `logFilePath` `<ProgramData>/NVIDIA Corporation/NVIDIA Broadcast/logs/NvTelemetry.log`,
  productVersion 2.3.0.71988672.
- `common_config.bin` (452 bytes) e `global_config.bin` (24.576 bytes):
  **cifrados/ofuscados** — mesmos 16 bytes iniciais
  (`8b 66 76 65 b5 3e 76 72 ac 70 7a 36 3e 57 99 07`), resto de alta
  entropia, zero strings legíveis. **Conteúdo DESCONHECIDO; não tentei
  decifrar.**
- `FeatureVersionList.txt` (232 bytes): 9 pacotes v0.8.0 (ver §5).
- `effects.md` (Skill): `eye_contact` é **só liga/desliga, sem parâmetro
  de força** — único efeito de câmera sem ajuste.
- `file-processing.md`: entradas `.mp4`/`.m4a`/`.mp3`/`.wav`, 1–32 efeitos
  únicos, efeitos de speaker rejeitados, extensão de saída derivada da
  entrada, sem sobrescrever o input. **Não menciona `eye_contact`.**

### 3.6 Terceira rodada — Ghidra instalado e descompilação (extraído do executável, 2026-12-04)

Detalhe completo: `inspecao-broadcast/INSPECAO_BROADCAST_RODADA3.md`.

**Ferramentas — o que funcionou e o que não funcionou:**
- **Ghidra 12.2 — FUNCIONOU.** Download oficial GitHub
  (`NationalSecurityAgency/ghidra`, release `Ghidra_12.2_build`,
  `ghidra_12.2_PUBLIC_20261016.zip`, 569.712.708 bytes), instalado em
  `~/.cache/bc3/ghidra/ghidra_12.2_PUBLIC/`. Exige **JDK 25+** (OpenJDK 21
  foi instalado primeiro e recusado: "unsupported java version"; OpenJDK 25
  25.0.5.1 funcionou). Modo headless (`analyzeHeadless`) com heap de 768 MB
  (`GHIDRA_HEADLESS_MAXMEM=768M`). Tropeços registrados: sem `JAVA_HOME` →
  "Unable to prompt user for JDK path, no TTY detected"; o script `Decompile`
  não existe mais no 12.2 (escrevi `DecompileAddrs.java` +
  `FindTensorCheck.java` próprios); caminho de projeto com `.` não é
  permitido; o diretório do projeto tem que existir antes; API mudou
  (`getDecompiledFunction()` no lugar de `getDecompile()`; `Data` em
  `ghidra.program.model.listing`). Runs 1–4 com exit 0 (run 4: 247 s,
  `decompiled_helpers.txt` 26.107 bytes, log com 0 ERROR); run 4
  descompilou os helpers do ThinClientExt e **resolveu o significado de
  0x20010/0x20050/351: é NvAPI, não SetupDi** (ver abaixo, "Run 4").
- **Detect It Easy (DIE) 4.0.0 — FUNCIONOU** (`.deb` do GitHub
  `horsicq/DIE-engine` release 4.0.0; `dpkg -i` + `apt-get install -f`).
  Inventário de compiladores: Core/MCP/OTA utility/BackendComm = MSVC
  19.29.30154 (VS2019 16.11); ThinClientExt e `setup.exe` = MSVC 19.44.35222
  (VS2022 17.14); `NvTelemetry64.dll` = MSVC 19.39.33523 LTCG (VS2022
  17.9.1); `opencv_world4100.dll` = MSVC 19.38.33140 [C], Direct3D 11,
  **Intel IPP**; UI `NVIDIA Broadcast.exe` = MSVC 16.00, Chromium WebView,
  SQLite 3 estático, **Squirrel 1.0.0-1.9.1** (auto-update do Electron);
  instalador SFX = **7-Zip (ovem) SFX**, VS2019 16.9-16.10, Authenticode
  [PKCS #7, after overlay]. Quase todos com Debug [CodeView, VC Feature,
  **POGO**]. O pacote mistura 3 toolchains; o ThinClientExt (checagem de
  GPU) é o componente mais novo.
- **FLOSS 3.2.0 (`flare-floss`) — NÃO funcionou aqui (timeout 600 s):**
  ficou preso em "analyzing program" (emulação vivisect) no
  `MaxineThinClientExt.dll`, morto pelo timeout (exit 124), sem nenhuma
  string decodificada. Armadilha: `pip install floss` instala um
  pacote-fantasma 0.1 — o verdadeiro é `flare-floss` (o mesmo vale para
  `capa` → `flare-capa`). Não vale repetir igual: as strings já estão em
  claro.
- **capa 10.0.0 (`flare-capa`) — instalado, mas sem regras, não rodou:**
  o pacote pip não inclui as regras ("default embedded rules not found!",
  exit 10). A tentativa de baixar o repositório de regras
  (`mandiant/capa-rules`) foi bloqueada por verificação de risco de execução
  — conteúdo não usado. Fica para a rodada 4 (release oficial com regras
  empacotadas ou Docker oficial).
- **Cutter / x64dbg / PE-bear / Binary Ninja Free / IDA Free — não testados**
  (GUI sem display neste servidor, ou exigem conta/licença). Não tentado ≠
  não funciona. Ângulo para a rodada 4 com outro ambiente.
- **Craft Anything — decisão mantida (não compilado):** sem toolchain Rust,
  build grande, pouca RAM.

**Descompilação do Core (Ghidra, runs 1–2):**
- **Setup do GazeWarp — função real `FUN_1801672a0` @ 0x1801672a0** (o
  endereço 0x180167c00 da rodada 2 é dentro dela). Ordem exata: (1)
  `NvAR_Parameter_Config_ModelDir` (diretório dos modelos, vindo por OTA)
  — erro "Error setting Model Dir" — **NOVO**; (2) criar efeito
  `GazeRedirection` — "Error creating Gaze Redirection effect"; (3)
  `NvAR_Parameter_Config_CUDAStream` — "Error setting CUDA stream"; (4)
  `NvAR_Parameter_Config_UseCudaGraph` = **0 (desligado explicitamente!)**
  — "Error setting CUDA graph for gazewarp:" — **NOVO**; (5)
  `Landmarks_Size` (campo 0x2b), `EyeSizeSensitivity` (campo 0x35),
  `EnableLookAway` (byte 0x1ad); (6) carregar efeito — "Error loading Gaze
  Redirection effect"; (7) saídas: `OutputGazeVector` (2 floats),
  **`OutputHeadTranslation` (3 floats) — NOVO: o cliente lê a translação
  da cabeça**, `OutputGazeDirection` (3 floats, 12 bytes, zero).
  Offsets do objeto: `param_1[0x2a]` = handle do efeito; `param_1[3]` =
  CUDA stream; `param_1[0x2c]` = vetor de olhar; `param_1[0x2f]` =
  translação da cabeça; `param_1[0x32..0x34]` = direção do olhar.
- **Função de latência — real `FUN_1801286a0` @ 0x1801286a0** (o endereço
  0x180128a00 da rodada 2 é dentro dela): loop "Process Next frame", fila
  com espera de 300, "The frame queue is empty" (1 em 100), "Queue manager
  is null", "Node manager is null", "Error running node graph"; medição por
  quadro "Video Frame Local"; **janela deslizante (ring buffer + soma
  acumulada)**; limiar = `(1000/fps) × 1,1`; evento nomeado
  **`video-effects-quality-drop-lowend-GPU`** (VA 0x180230250, 37 chars +
  null); callback código 0x19 = 25; **cooldown: `(agora - último) /
  60.000.000.000 > 1` **(C94 (40): o comparador correcto é `>= 2`, não `> 1` — a fórmula como escrita daria > 60 s)** — relógio em nanossegundos confirmado
  (QueryPerformanceCounter → ns) — portanto > 120 s entre avisos (agora
  confirmado, não mais inferido)**. Log exato: "Sending high effect latency
  notification (VIDEO, event 25) | average frame latency = X ms exceeds
  threshold Y ms (frame budget Z ms + 10%) | fps = W, window = N frames,
  frame = M". Contador de quadros em `param_1+0x1b8`. Retornos 0x22 (34) e
  0x10 (16) nos erros.

**Descompilação do ThinClientExt (Ghidra, run 3, exit 0, 229 s, 0 ERROR):**
- **`FUN_10004ff0` = `isTensorCoreGPU()`:** enumera dispositivos via
  `FUN_10077bc0`; para cada um lê a propriedade `0x20010`
  (`FUN_10077c80`) e `0x20050` (`FUN_10077d40`); retorna 1 se algum
  passa (`local_164 != 0` e valor `> 0x15f` = 351); -1 se o handle for
  nulo. Provado: sem imports estáticos de CUDA/NVML.
- **Run 4 do Ghidra — CONCLUÍDA (exit 0, 247 s, 0 ERROR): os 4 helpers
  são thunks de resolução por hash via `nvapi_QueryInterface` — o
  `isTensorCoreGPU()` usa NvAPI, não SetupDi (correção da rodada 2).**
  IDs confirmados na tabela oficial pública `NVIDIA/nvapi`
  (`nvapi_interface.h`, MIT, 1.114 linhas): `0xe5ac921f` =
  `NvAPI_EnumPhysicalGPUs`, `0xd8265d24` = `NvAPI_GPU_GetArchInfo`,
  `0xafd1b02c` = `NvAPI_GPU_GetGPUInfo`, `0x2926aaad` =
  `NvAPI_SYS_GetDriverAndBranchVersion`, `0x0150e828` =
  `NvAPI_Initialize`. Estruturas confirmadas no `nvapi.h` oficial:
  0x20010 = `NV_GPU_ARCH_INFO_V2` (16 bytes; **offset 4 =
  architecture_id**), 0x20050 = `NV_GPU_INFO_V2` (80 bytes; **offset 20
  = tensorCores**, offset 16 = rayTracingCores — este NÃO é consultado).
  Enum: TU100 = 0x160 — o limiar `> 0x15f` (351) é **Turing ou mais
  novo** (Volta GV100 = 0x150 fica abaixo, embora tenha Tensor Cores —
  por isso as duas condições). Lógica completa: `tensorCores != 0` **E**
  `architecture_id > 351` → retorna 1. Prova em assembly (objdump):
  `1000c390: call isTensorCoreGPU; 1000c395: mov %eax,%esi` (ESI =
  retorno, salvo em `local_78`) e tail-jmp `1000c454: jmp FUN_1000c46c`
  — o ESI do portão É o retorno de `isTensorCoreGPU()` (provado, não
  inferido). `FUN_1000c563` é o **epílogo de sucesso** do
  `CustomInstallPhase` (libera COM), **não** o gatilho do download OTA.
  `FUN_100081a0` = `RemoveDNSEntryFromHostFile` (copia hosts →
  `hosts_out` pulando os 3 marcadores, apaga o original, renomeia).
  **2º local de chamada** de `isTensorCoreGPU()`: 0x1000b6df (função sem
  nome — escreve 1 num out-param se retornar diferente de zero).
  **3 IDs NvAPI privados NÃO identificados** (não estão na tabela
  pública; dxvk-nvapi também os registra como "Unknown function ID"):
  `0xad298d3f` (init, chamado com arg 1), `0x33c7358c` e `0x593e8644`
  (hooks antes/depois de cada chamada NvAPI). Tentativa de brute-force
  de hash (crc32/fnv/djb2/sdbm/joaat/ror13, ~150 nomes) falhou — não são
  hashes de nome, são IDs NvAPI.
- **`FUN_10007b00` = `CMaxineThinClientExtSite::SetDNSEntryInHostFile`:**
  primeiro remove a entrada anterior (`FUN_100081a0()` — "Removed previous
  Maxine Client DNS entry" / "Failed to remove Maxine Client DNS entry...
  forcing new entry..."), depois abre `\System32\drivers\etc\hosts` e
  **acrescenta exatamente**:
  ```
  #NVIDIA Maxine Client host name mappings
  127.0.0.1 maxine-plugin-extensions.nvidia.com
  #End of NVIDIA Maxine Client mapping
  ```
  e regrava o arquivo (ofstream, com critical sections). Se a leitura
  falhar: "Unable to read host file". Retorna 1. **O instalador escreve
  `127.0.0.1 maxine-plugin-extensions.nvidia.com` no hosts do Windows**
  (removido na desinstalação). Caminho-fonte no binário:
  `C:\OWN_WORK\Office_Work\Codebase\maxine-thin-client\installer\installer_ext\windows\MaxineThinClientExt\MaxineThinClientExt\MaxineThinClientExtSite.cpp`.
- **`FUN_1000c46c` = o portão RTX + driver:** chamado logo depois de
  `isTensorCoreGPU()` no `CustomInstallPhase` (`FUN_1000c160` — o retorno
  é guardado em `local_78`, logado "Return value of isTensorCoreGPU() =
  %d", depois `FUN_1000c46c()`; o ESI testado é esse retorno). Lê a versão
  do driver via `FUN_10077e00`. Portão: erro **OU** ESI != 1 (não é Tensor
  Core) **OU** versão **< 0xdfad** → lança "Error in installer extension."
  (linha 0x2ef = 751, código 0xe0e00000). Senão loga (nível 6): **"It's a
  RTX system with a driver version greater than or equal to 572.61. Driver
  version = "** + o número, e chama `FUN_1000c563()` (continuação — a
  confirmar na rodada 4). **Precisão nova: o limiar do driver é o inteiro
  57261 (0xdfad)** — "572.61" é só a forma de exibição.

**Outros achados da rodada 3 ([EXE]):**
- **HDRI da luz virtual — 5 arquivos distintos:** `NvMaxineClient/nv/vkl_*.hdr`,
  Radiance HDR 2048×1024, 8.388.673 bytes cada, md5 diferentes:
  cool_01 `2eb6c3aa3086485dfd66d3b5a4d9c46f`, cool_02
  `652eeef78e5ac92739d4e854abaaf970`, mid
  `ae200115bb6e4602a1f44636fb27cf4f`, warm_01
  `9c481e350f0a743b2f7bfe6973fa8bc4`, warm_02
  `f3056357539aa9616092ed414297a048`. São os 5 presets (cool 01/02, mid,
  warm 01/02) referenciados no BackendComm.node. Reforça que
  `nvbcast_vfx_rl` pode estar embutido no pacote base `nvbcast` ou ser
  baixado sob demanda.
- **Única URL nvidia.com no Core — e ela é só de telemetria:**
  `https://localized-config-api.gx.nvidia.com/v1?product=Maxine&project=Localized-Config-Maxine`
  aparece **1 vez**, em contexto de telemetria ("Entered Update Telemetry
  Endpoint" / "Retrieving telemetry endpoints" / "Error in telemetry
  endpoints curl call:"). Explica `"eventsUrl": "!localized"` do
  `telemetry_config.json`. Contagem: Core 1×; OTA utility 0×; ThinClientExt
  0×; NvTelemetry64 0×; BackendComm.node 0×. Outras URLs são só DigiCert
  (CRL/OCSP). **URL de download dos modelos: continua DESCONHECIDA, mas
  com fronteira precisa** — não está fixa em nenhum binário; vem do
  instalador (`.nvi`) ou da resposta da API de config localizada.
- **OTA utility sem URL nenhuma** (negativo verificado): 0 ocorrências de
  `ota.nvidia.com`/`ota-downloads.nvidia.com`/`gfe.nvidia.com` nas strings.
- **Instalador — 5 pacotes, dependências e fases (`.nvi`):**
  `MSVCRuntime2019` (oculto, `no-arp`), `NvModels` ("OTA Dependencies"),
  `NvVirtualCamera`, `NvMaxineClient`, `BroadcastVoice.Driver` v1.0.1.42
  (`hasDriver=true`, timestamp 2025-05-19 — componente mais novo). Cliente
  `requires NvModels` + `requires NvVirtualCamera`; na desinstalação remove
  `BroadcastVoice.Driver` e `NvBroadcastContainer`. Checagens críticas:
  `NvBroadcastInstallerArchCheck` (cliente) + `NvBroadcastMinDrvCheck` e
  `NvBroadcastSupportedGPUCheck` (em `NvMaxineModels.nvi`, `level="critical"`)
  — a trava de GPU vive no pacote de **modelos**, não no do cliente. Fases:
  `RunTimeConfig`, `SetInstallDirPermissions`, `runWarmBoot` (roda OTA
  utility na instalação, `onError="ignore"`), `LaunchApp`/`LaunchAppSilent`
  após fechar o instalador, kill via `taskkill.exe`. Modelos `.nvi`:
  `skipotadownload=true`, ação `InstallOTADependencies`,
  `sizeKB="1500000"` (~1,5 GB de orçamento declarado). Timestamps `.nvi`
  são do template (2022-08-22/23), exceto VAD (2025-05-19).
- **Driver de voz virtual — `.inf` lido por completo**
  (`NvMaxineVAD/nvrtxvad.inf`, 8.489 bytes, copyright 2025):
  `DriverVer = 08/06/2026, 1.1.0.1` — **diverge do `.nvi` (1.0.1.42)** (o
  `.inf` é mais novo que o metadado do instalador; anotado como
  divergência). Classe `MEDIA`, `ClassGUID
  {4d36e96c-e325-11ce-bfc1-08002be10318}`, `PnpLockdown=1`, catálogo
  `nvrtxvad.cat`. O dispositivo virtual se apresenta como **USB falso**:
  `USB\VID_0956&PID_9001` (VID 0956 = NVIDIA). `DeviceDesc "NVIDIA
  Broadcast"`, FriendlyName **"RTX-Audio Point"**, nomes KS `RTXWave13` /
  `RTXTopo13`. Interfaces `KSCATEGORY_AUDIO` + `RENDER` + `CAPTURE` +
  Topology — serve como microfone **e** alto-falante virtuais. Serviço
  kernel (`ServiceType=1`, `StartType=3` manual),
  `%10%\system32\drivers\nvrtxvad64v.sys`. Arquivos: `nvrtxvad64v.sys`
  (62.696), `nvrtxvad32v.sys` (54.504), `nvrtxaudcap64v.dll` (179.312),
  `nvrtxaudcap32v.dll` (156.272), `nvrtxvad.cat` (11.767).
- **Câmera virtual `.nvi`:** título "Camera (NVIDIA Broadcast)", instala
  em `%ProgramFiles%\NVIDIA Broadcast\NvVirtualCamera`, settings em
  `%CommonAppData%\NVIDIA\NVIDIAMaxineClient\Settings\NvMaxineVirtualCamera`,
  `StateTransitionMaxTime` 30000 ms, depende de MSVCRuntime2019 (depois) e
  NvModels (antes), mata `NVIDIA Broadcast UI.exe` na instalação.
- **Gateway MCP extraído do `app.asar`** (22 arquivos JS, gateway não
  ofuscado; `main.js`/`nbx-gateway.js` continuam ofuscados): **12
  ferramentas MCP** — 10 de agente (`get_broadcast_state`, `set_effects`,
  `describe_effects`, `submit_file_processing`, `get_file_processing_jobs`,
  `wait_for_processing_update`, `control_file_processing_jobs`,
  `list_devices`, `set_active_device`, `set_camera_resolution`) **+ 2 do
  Stream Deck** (`get_effect_status`, `toggle_effect`, `tier: STREAM_DECK`,
  não de agente). **O `NvBroadcastMCP.exe` não contém nenhum nome de
  ferramenta** nas strings — só ponte stdio→HTTP; os nomes vivem no gateway
  Electron. `streamDeck.tools.js`: integração Elgato Stream Deck
  (`GATEWAY_CLIENT_TYPE.StreamDeck`, `getEffectStatus(device)`,
  `hasSelectedDevice(device)`, `toggle(device, accessLevel)`, tipos
  `Camera`/`Mic`/`Spkr`). Enums em `constants.js`: `MCP_ERROR_REASON` (17:
  `LEGACY_SECURITY_REJECTION`, `UNSUPPORTED_VERSION`, `INVALID_PARAMS`,
  `INTERNAL_ERROR`, `PARSE_ERROR`, `REQUEST_CANCELLED`,
  `FILE_INVALID_INPUT`, `FILE_PATH_NOT_FOUND`, `FILE_EFFECT_UNSUPPORTED`,
  `FILE_JOB_NOT_FOUND`, `FILE_PROCESSOR_NOT_READY`, `RATE_LIMITED`,
  `TOO_MANY_INFLIGHT`, `DEVICE_NOT_SELECTED`, `PAYLOAD_TOO_LARGE`,
  `UNSUPPORTED_MEDIA_TYPE`, `UNKNOWN`); `MCP_WARNING_REASON`
  (`DEVICE_NOT_SELECTED`, `EFFECT_INCOMPATIBLE`, `EFFECT_SKIPPED`,
  `FRAME_RATE_FALLBACK`); `MCP_TELEMETRY_STATUS` (`SUCCESS`,
  `PARTIAL_SUCCESS`, `FAILED`, `CANCELLED`, `TIMEOUT`, `REJECTED`,
  `RATE_LIMITED`); `MCP_TRANSPORT` (`modern`, `legacy`, `legacy-stateless`);
  `GATEWAY_TELEMETRY_LIMITS` (ex.: `McpMetadataBytes` 1024,
  `RequestNameBytes` 96, `RequestParamsBytes` 4096, `ResponseDetailsBytes`
  8192, `TelemetryQueueEntries` 256, `ClientNameCharacters` 128);
  `GATEWAY_TELEMETRY_DETAIL_VERSION = 1`. **`/mcp-info`:** página HTML
  (`infoPage.js`, CSP estrita `default-src 'none'`, `frame-ancestors
  'none'`), mostra porta, versão do app e JSON de config MCP
  (`http://127.0.0.1:<port>/gateway`). Telemetria do gateway:
  `gateway/telemetry.js` (40.504 bytes) + `requestTelemetry.js`.
- **`NvBroadcastBackendComm.node` — esquema de metadados dos efeitos:**
  strings de exibição (incl. traduções: "Eye contact / Redirects your gaze
  toward the camera", "Natural Gaze", "Virtual key light / Relights you as
  if you had a virtual key light"); esquema por efeito (`effect_label`,
  `effect_canonical_label`, `effect_description`,
  `effect_guidance_message`, `effect_defaultInputValue`,
  `effect_defaultCheckboxState`, `effect_checkbox_text`, `group`,
  **`gpuRequirement` com `minimumGpuArchitecture` / `minimumGpuSeries` /
  `minimumTensorCores`** — cada efeito tem requisito mínimo de GPU, mas
  **os valores numéricos não estão no pacote** — só os nomes dos campos, 1
  ocorrência em todo o pacote, só no `.node`, 0 no JS do gateway; valores
  vêm do Core em tempo de execução). Carrega o Core dinamicamente
  (`NVMXNCLT_InitializeMaxineThinClientCore`, "Unable to get func pointer
  for initialization", "Maxine core dll is not loaded"). Efeitos do File
  Processor: `bgEffect`, `bgFilePath`, `autoFrame`, `zoomPercent`,
  `faceTracking`, `relight`, `hdriFilePath`, `verticalFov`,
  `specularStrength`, `qualityMode`, `outputWidth`, `outputHeight`,
  `frameGen`, `multiplier`, `studioVoiceMicProfile`, `bnrStrength`,
  `recStrength` — **`eyeContact` NÃO está na lista** (confirma o negativo
  da rodada 1). Parâmetros do relight: `selectedHDRIFile`, `useHDRIasBG`,
  `specular_strength`, `vertical_fov`, `rotationAngle`, `intensity`,
  `faceTracking`. Outros: `avatar_profile.dll` / "Loading avatar profile",
  `baked-avatar-image`, `isAIGeneratedImage`, `3dvcMagicMirror`,
  `NvMxnClt_SplitScreen`, `NvMxnClt_Passthrough` (modos de preview),
  `text_prompt`, `enable_secure_avatar_loading`, "572.61". Perfis Studio
  Voice no binário: 7 nomes (`default, bright, colored, flat, full, thin,
  warm`) — mas a Skill diz para só enviar os 4 do enum anunciado
  (`default`, `bright`, `full`, `warm`).
- **Skill/MCP — docs lidos por completo** (`skills/nvidia-broadcast/`, 15
  arquivos): SKILL.md (41.930 bytes, CC-BY-4.0 AND Apache-2.0, autor
  "NVIDIA Broadcast Team <broadcast-skills-dev@nvidia.com>", versão 1.0.0),
  `effects.md` (10 efeitos de câmera, 3 de microfone, 2 de alto-falante,
  com params exatos — `eye_contact` só liga/desliga; VSR: borda curta
  ≤2160, máx 4096/dimensão; frame gen multiplier 2|4, model
  performance|balanced|quality; incompatibilidades: background_replace vs
  background_blur, noise_removal vs studio_voice por ordem),
  `file-processing.md` (entradas `.mp4`/`.m4a`/`.mp3`/`.wav`, 1–32 efeitos,
  batch/cursor, status queued/in_progress/completed/failed/cancelled/
  mixed/paused_by_user, speaker rejeitado, `.mp3`+áudio → `.m4a`, sem
  sobrescrever input), `connection.md` (gateway
  `http://127.0.0.1:18100/gateway`, portas 18100–18109,
  `%APPDATA%/nvidia-broadcast/gateway.json` base64 `{port}`, sem
  credencial, **superfície não autenticada em loopback** — qualquer processo
  local tem o mesmo acesso; WSL NAT não alcança loopback, mirrored sim;
  `--launch-hidden`; erros -33102/-33103 rate limit), `installation.md`
  (só com consentimento explícito; metadados
  `https://ota.nvidia.com/release/available?product=rtxb&channel=OFFICIAL&version=$installed&cpuArchType=$arch`;
  instalador em `ota-downloads.nvidia.com` com SHA-512 + Authenticode
  `CN=NVIDIA Corporation,...`; checar tamanho antes de hash/assinatura;
  build 2.2.x não tem gateway; arquitetura lida do registro, não do
  processo), `troubleshooting.md` (tabela completa de sintomas),
  `mcp-tool-contract.md` (revisado 2026-08-14: 10 ferramentas extended-tier,
  shapes de dispositivos, códigos -32602/-32603/-33102/-33103/-33201,
  `restore_previous_live`), `BENCHMARK.md` (avaliação 2026-10-02, evaluator
  1.5.6, agentes Claude Code Opus 4.8 + Codex GPT-5.5, 22 tarefas, overall
  77,9%/74,1%, segurança 100%, correctness 29,1%→53,6% / 30,0%→49,1%),
  `evals.json`, `launch_broadcast.ps1` (Apache-2.0, copyright 2026,
  `Start-Process... NVIDIA Broadcast.exe --launch-hidden -WindowStyle
  Hidden`), `skill-card.md`, `skill.oms.sig`,
  `config/skillspector-baseline.yaml`.
- **`.bin` cifrados — só metadados** (regra: NÃO decifrar): por blocos de
  4 KB — `common_config.bin` 452 bytes, entropia 6,93, maior sequência
  imprimível 5; `global_config.bin` 24.576 bytes, entropia 7,02–7,09 em 6
  blocos, maior sequência 12. Compartilham os primeiros 13 bytes
  (`8b 66 76 65 b5 3e 76 72 ac 70 7a 36 3e`). Entropia uniforme ~7,0, sem
  magia conhecida (não PK/7z/ELF/PE). Conteúdo continua DESCONHECIDO por
  decisão.
- **Negativos verificados com bateria nova de palavras** (ASCII + UTF-16,
  `blink|glasses|reflect|iris|pupil|sclera|eyelid|wink`, nos 9 binários):
  Core 0, OTA utility 0, ThinClientExt só `RegQueryReflectionKey` (API de
  registro, irrelevante), MCP exe 0, BackendComm.node 0, UI exe só "blink"
  do Chromium (irrelevante), NvTelemetry64 só "reflection" do protobuf
  (irrelevante), câmera virtual 0, opencv só `BORDER_REFLECT` e "Iris"
  (termo de câmera no fonte do OpenCV). **Nenhum** tratamento de
  piscada/íris/reflexo/óculos existe no cliente.
- **Telemetria config** (`telemetry_config.json`, 463 bytes): logLevel 3,
  `eventsUrl` "!localized", `activationUrl`
  https://activation.gfe.nvidia.com, destino acl SYSTEM_WIDE nome "maxine",
  workingDirectory `<RoamingAppData>/nvidia-broadcast/telemetry/`,
  logFilePath `<ProgramData>/NVIDIA Corporation/NVIDIA Broadcast/logs/NvTelemetry.log`,
  productVersion 2.3.0.71988672.
- **`super_config_helper.json` — mapa completo de 124 chaves em 11
  arquivos:** prova a arquitetura **thin client → servidor Maxine por
  UDP**: áudio (`maxine_audio_uri`, `udp_host`,
  `jitter_buffer_latency_ms`, `input_audio_encoder_bitrate`; transporte
  `udp_in_opussrtp_udp_out_opussrtp_mic.json` — **Opus/SRTP por UDP**,
  `sample_rate_hz`); vídeo (`maxine_video_uri`, `encoder_bitrate`,
  `vbv_buffer_size`, `quality_vs_speed`, `output_corrupt_frames`);
  LivePortrait (`lp_mode`, `aux_img_encoder_bitrate`); MAI/S2S tradução
  fala-a-fala (`ptt_audio_config`: `feed_untranslated_audio_to_mic`,
  `feed_translated_audio_to_speaker`, `max_duration_seconds`,
  `inputlang`/`outputlang`/`voice`, `video_picture_in_picture_config`);
  Auth OAuth2 (`auth_endpoint`, `token_endpoint`, `kas_endpoint`,
  `client_id`, `response_type`, `scope`, `redirect_url` server+port1/2/3,
  `client_secret`, `grant_type`, `enable_authz`); Defaults
  (`eyeContact.enabled` + `eyeContact.value.checkbox` natural gaze,
  `backgroundblur.enabled`, `livePortrait.enabled` + `value.image`,
  mic/speaker bnr/rec, S2S); Global (40 chaves: GUIDs ofuscados
  `MaxineClientEffect`, flags `lp_show_*`, `av_stream_dump_config` com
  `dump_directory`, `auto_launch_on_reboot`). Look-away é config de
  **servidor** (`video_override_server_lookaway_config`,
  `video_max_look_away_offset`, `video_min_look_away_interval`,
  `video_look_away_interval_range`).

### 3.7 Quarta rodada — `CheckConstraint`, init NvAPI e os 2 desconhecidos restantes (extraído do executável, 2026-12-04)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA4.md` (452 linhas).

**[EXE] O 2º local de chamada de `isTensorCoreGPU()` (0x1000b6df) —
RESOLVIDO: `CMaxineThinClientExtSite::CheckConstraint`** (Ghidra run 5a,
`FUN_1000b520` @ 0x1000b520; string UTF-16 em VA 0x100edcd8; arquivo-fonte
`MaxineThinClientExtSite.cpp`, linhas 570–571, HRESULTs `0x80070057` /
`0x80004003`). É o avaliador genérico das checagens nomeadas do
instalador — **6 constraints**: `NvBroadcastMinDrvCheck` (driver >=
57261, senão falha; log "Failed to retrieve the driver version."),
`NvBroadcastSupportedGPUCheck` (`FUN_10013a00()` E `isTensorCoreGPU()`),
**`RTXVoiceRemovalCheck` (nome NOVO — só existe dentro de
`CheckConstraint`, em nenhum `.nvi` nem no `setup.exe`; passa quando
`FUN_100148d0` retorna 0, sentido provável: RTX Voice antigo não
instalado → nada a remover)**, `OemInfNbxInstallSupportCheck`,
`NvBroadcastOfflineGpuArchCheck` (out = **7** quando a arquitetura
offline é incompatível), `NvBroadcastInstallerArchCheck` (out = **7**).
Nome desconhecido → log "Constraint name is not understood." O `.nvi`
do pacote só pede `NvBroadcastSupportedGPUCheck`. As funções internas
(`FUN_100148d0`, `FUN_10013a00`, `FUN_10013a90`, `FUN_10013160`,
`FUN_10012a00`, `FUN_1005c000`) ficam para a rodada 5.

**[EXE] As duas cópias do `MaxineThinClientExt.dll` são o mesmo código:**
562 bytes diferentes, todos fora das seções de código (`.text`,
`.rdata`, `.data`, `.fptable`, `.rsrc`, `.reloc` = 0 diferentes) — só
checksum do cabeçalho PE e assinatura Authenticode. Nada a re-analisar.

**[EXE] Init NvAPI descompilado (Ghidra run 5a + objdump da DLL inteira,
311.798 linhas):** `FUN_10077970` carrega `nvapi.dll` (índice 0) ou
**`nvpowerapi.dll`** (índice 1, via `LoadLibraryEx` flag 0x800);
`FUN_10077a20` resolve `nvapi_QueryInterface` (índice 0) ou
`nvapi_pepQueryInterface` (índice 1, "pep" = private entry point),
resolve `0xad298d3f` e `NvAPI_Initialize` (0x150e828); modo 0 chama
`NvAPI_Initialize()`, modo 1 chama `0xad298d3f(1)`; resolve os hooks
`0x33c7358c`/`0x593e8644` e **só os mantém se AMBOS resolverem**
(objdump 0x10077afc–0x10077b04 — a descompilação do Ghidra tinha o
segundo teste invertido; corrigido pelo assembly). `FUN_10077b60` =
init preguiçoso (espera até 10× `Sleep(100)`). **4 thunks**
(0x10077bc0/0x10077c80/0x10077d40/0x10077e00) resolvem e cacheiam
`NvAPI_EnumPhysicalGPUs`, `NvAPI_GPU_GetArchInfo`,
`NvAPI_GPU_GetGPUInfo`, `NvAPI_SYS_GetDriverAndBranchVersion`
(`FUN_10077e00` = a que o `CheckConstraint` usa). **Hooks de tracing em
volta de TODA chamada NvAPI** (objdump 0x10077c20–0x10077c67):
pré-hook `hook1(funcId, &slot8bytes)`; chamada; pós-hook
`hook2(funcId, &slot, NvAPI_Status)`. **Código morto delimitado:** os 4
thunks passam sempre `(0, 0)`; nenhum outro chamador existe na DLL —
`nvpowerapi.dll`, `pepQueryInterface` e `0xad298d3f(1)` nunca rodam
neste build (biblioteca genérica compartilhada). Conteúdo do slot de 8
bytes: DESCONHECIDO (só observável rodando).

**[EXE] IDs NvAPI NÃO são deriváveis do nome:** 17 variantes de hash
(crc32, fnv1a, fnv1, djb2, djb2a, sdbm, java31, joaat, ror13 + NUL /
sem prefixo / minúsculas) contra 5 pares confirmados — **0 acertos**.
Os IDs são constantes arbitrárias da NVIDIA. Brute-force por nome é
beco sem saída. Os 3 IDs ficam sem nome, com o papel delimitado acima.

**[EXE] `.rsrc` do instalador e do `setup.exe` (pefile):** `setup.exe`
manifesto 2.025 bytes (`requireAdministrator`, Common-Controls 6.0,
`dpiAwareness = system`, `supportedOS` Win10/11 — GUIDs completos
pendentes), 16 ícones, 30 tabelas de strings em 30 idiomas (inclui
pt-BR 1046); instalador SFX manifesto 392 bytes (só
`requireAdministrator`).

**[EXE] `NvBroadcastContainer`:** referenciado no `.nvi` (linha 51,
desinstalação) e no ThinClientExt (`Session`, `MessageBus`, `Watchdog`,
`LocalSystem`), mas **não existe no pacote** (283 entradas: 265 arquivos + 18 diretórios). Resto de
arquitetura antiga, baixa prioridade.

**[EXE] Telemetria do gateway MCP (leitura completa de
`gateway/telemetry.js`, 40.504 bytes):** fila 256 eventos (descarta e
conta `dropped` quando cheia), lotes de 32, `setImmediate(flush)`; por
evento: nome da ferramenta, status, código de erro, `retryable`, efeitos
(`effectId` até 128 chars, `enabled`, `parameterCount`, `parameters`);
só números/booleanos vão com valor; strings só se no `enum` (até 64
chars); **caminhos de arquivo/imagem NUNCA vão com valor** (só
`backgroundSourceProvided` + extensão). Payload exato de rede continua
DESCONHECIDO.

**[EXE] Divergência VAD confirmada:** `.inf` `DriverVer = 08/06/2026,
1.1.0.1` vs `.nvi` `1.0.1.42`.

**[NET] DESCONHECIDO nº 5 (reflexo) — RESOLVIDO (negativo documentado):**
nenhum parâmetro de reflexo no AR SDK nem no NIM (tabelas completas);
blog NVIDIA (2023): "eyeglasses" é fator latente **do sujeito**,
"environmental lighting, shadows" são fatores **não do sujeito** — os
óculos são preservados ao regenerar o patch, sem passo de remover e
recolocar reflexo. StoryCut (NIM oficial): "Clear glasses are fine.
Strong reflections, or sunglasses that hide the eyes, reduce the
effect." + ao piscar/fechar, o quadro original é mantido.

**[NET] DESCONHECIDO nº 6 (oclusão) — PARCIALMENTE RESOLVIDO:** não há
limiar numérico — é a flag **`DetectClosure`**, padrão **On** no AR SDK
(latest, Tabela 3-7) e padrão **0** no NIM 1.0.0 (divergência registrada).
O cliente nunca ajusta → vale o padrão do SDK: **ligada no Broadcast**.
Número interno (se existir) continua no modelo por OTA. Tabela completa
do NIM 1.0.0 (faixas e padrões, todos batendo com o binário):
`temporal` (padrão `0xffffffff`), `eye_size_sensitivity` 2–6 padrão 3,
`enable_lookaway` 0/1 padrão 0, `lookaway_max_offset` 1–10 padrão 5,
`lookaway_interval_min` 1–600 padrão 100,
`lookaway_interval_range` 1–600 padrão 250, olhar pitch/yaw low 20 /
high 30, cabeça pitch low 15 / high 25, cabeça yaw low 25 / high 30.
Semântica exata: abaixo do Low redireciona sempre; entre Low e High
transição **linear** até o olhar estimado; acima do High não redireciona.
**Parâmetros novos do AR SDK latest que o cliente não usa:**
`MultiPerson` (0/1, padrão 0 — até 8 faces), `GazeRedirect`
(estimation-only com 0), `EyeSizeSensitivity` faixa **2–5** (diverge do
NIM 2–6), `UseCudaGraph` padrão False (recomendado só no Windows on Arm
/ RTX Spark — explica o cliente desligar), `ModelCacheDir` /
`ModelCacheMode` (só Windows on Arm), landmarks `Mode` 0 Performance /
1 Quality, saídas `Pose` (quaternion, OpenGL), `LandmarksConfidence`,
`BoundingBoxesConfidence`.

**[FALHOU no ThinClientExt / FUNCIONOU no MCP.exe] capa com regras
oficiais:** zip `capa-rules` v10.0.0 baixou (1.057 regras), mas a
execução travou no ThinClientExt — timeout 300 s, EXIT=124, 0 linhas de
saída (mesma classe de falha do FLOSS: pesado demais para esta VM).
**No `NvBroadcastMCP.exe` (828 KB) FUNCIONOU: EXIT=0, 213 s, 97 linhas**
— WinHTTP + named pipe, RC4/XOR/Base64, hash FNV (10×), anti-análise
(detecção de ferramentas/processos de análise), 46× link dinâmico
(GetProcAddress), inspeção de PE. Detalhe em
`INSPECAO_BROADCAST_RODADA4.md` §3.13. Tentativa no ThinClientExt com
subconjunto de regras fica para a rodada 5.

**[EXE] Runs 6 e 7 do Ghidra no Core — CONCLUÍDAS (reforço do Tonny
06:01: análise linha por linha).** Run 6 (`FindGazeWarp.java`, EXIT=0,
290 s): 3 strings com xrefs em 8 funções — `"Face Gaze Warp Models"` @
0x180246b88 ← `FUN_180130ad0`; `"GazeRedirection"` @ 0x180247938 ← 7
funções (`FUN_180144d80`, `FUN_180143190`, `FUN_18014d110`,
`FUN_1801672a0` [setup, rodada 3], `FUN_18013bbc0`, `FUN_180166f00`,
`FUN_180168a60`); RTTI `.?AVNvMaxineGazeWarp@@` @ 0x1802b19e8 — **não
há outra ocorrência em claro de `NvMaxineGazeWarp` no Core**. Run 7
(`-noanalysis`, EXIT=0, 23 s, 0 ERROR): as 7 funções descompiladas
(3.267 linhas, `decompiled_r4_core_gazewarp.txt`). Análise linha por
linha em `INSPECAO_BROADCAST_RODADA4.md` §3.11 — resumo:
- `FUN_180130ad0` = `NvMaxineLocalProcessor::getOTAPaths`: mapa de 5
  pacotes OTA pedidos por nome (`nvbcast_vfx_gs` → "Green Screen
  Models", `nvbcast_ar_fd` → "Face Detection Models", `nvbcast_vfx_lld`
  → "Low Light Webcam Denoise Models", `nvbcast_ar_gw` → "Face Gaze
  Warp Models" → campo +0x724, `nvbcast_vfx_rl` → "Studio lighting
  models" → campo +0x828). **Manifesto `FeatureVersionList.txt` lido
  (9 pacotes v0.8.0): `nvbcast_vfx_rl` NÃO está nele — mas o Core pede
  o pacote por nome.** O porquê exato continua sem prova direta; o
  manifesto local lista só os pacotes do "NvModels".
- `FUN_18013bbc0` = fábrica de efeitos por nome (12 nomes; cada wrapper
  com mutex próprio em +0x26 e vftable própria).
- `FUN_180166f00` = criação preguiçosa do GazeWarp
  (`FUN_180154e10("GazeRedirection")`; erro "Error creating Gaze
  Redirection effect").
- `FUN_180168a60` = **Run por quadro do GazeWarp**: handle +0x150,
  origem +0x50, destino +0x58; seta `Input_Image`/`Output_Image`
  (flag 0x40), `Input_Width`/`Input_Height` (da struct da imagem);
  mutex global com `WaitForSingleObject(mutex, 5000)`; se a flag suja
  (+0x1ac) está ligada, seta `EyeSizeSensitivity` (+0x1a8) e
  **recarrega o efeito** (`FUN_180155140`) — **mudar a sensibilidade
  não é ao vivo, exige reload**; Run = `FUN_1801551f0`; erros com a tag
  [GazeRedirection] ("Error setting srcImg/dstImg/width/height",
  "Error setting eye size sensitivity", "Error re-loading Gaze
  Redirection effect", "An error occured while running the effect"
  [sic]).
- `FUN_180144d80` = roteador de parâmetro por nome de efeito (vtable
  +0x10; desconhecido → -12). `FUN_18014d110` = executor do pipeline
  por quadro (percorre os efeitos habilitados; "AIGS mask is invalid";
  ordem: resize → face track → green screen/denoise → gaze → relight
  → blur). `FUN_180143190` = montador da cadeia de efeitos — **RESOLVIDO
  na rodada 5** (ver §3.8): tipo → efeito (6 Denoising, 7
  GazeRedirection, 1 Face Track, 0 GreenScreen, 0xc/0xd Transfer, 2
  Blur, 0x11 Vignette, 0x13 Relighting).
**[EXE] Imports do Core (pefile): 0 imports NvAR.** A rodada 4 concluiu
"SDK linkado estaticamente" — **CORRIGIDO na rodada 5: o SDK é carregado
dinamicamente de `nvARPose.dll`** (ver §3.8). Fora: nvcuvid (decode),
nvEncodeAPI64 (NVENC), OpenCV só 11 funções
(imread/flip/resize/putText/cvtColor), pdh (contadores de CPU), libcurl
(HTTP), Media Foundation (captura/arquivo), wevtapi (event log), dbghelp
(símbolos/stack), d3d11, bcrypt (RNG), WIC. CUDA/TensorRT/NvAPI por
`LoadLibrary`/`GetProcAddress` (dinâmico — por isso não há imports
`cuda*`). Detalhe em `INSPECAO_BROADCAST_RODADA4.md` §3.11–3.12.

### 3.8 Quinta rodada — `CheckConstraint` fechado, thunks NvAR identificados, atalhos CPU (extraído do executável, 2026-12-04)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA5.md`.

**[EXE] As 6 constraints FECHADAS** (Ghidra run 5b, ThinR4, EXIT=0, 6
funções, 1.418 linhas): `FUN_100148d0` = `IsRTXVoiceAppInstalled`
(retorna 1 se o RTX Voice está instalado; a constraint passa quando
retorna 0 — nada a remover); `FUN_10013a00` lê a flag
`NVSupportRTXBroadcast`; `FUN_10013a90` lê a flag
`SupportNBXInstallPackage`; `FUN_10013160` =
`IsOfflineGpuArchitectureMatch` (mapeia `turing` → 0x160, `ampere` →
0x170, `ada` → 0x190, `blackwell` → 0x1b0; verifica se o id está na
lista do instalador offline); `FUN_10012a00` =
`IsInstallerArchitectureMatch` (`"x64"` casa com máquina x86,
`"arm64"` com ARM64, via `IsWow64Process2`); `FUN_1005c000` busca um
pacote pelo nome no manifesto (`PackageUtil.cpp`). **Código 7 =
"arquitetura de GPU incompatível"**, distinto de 0 (falha) e 1
(passou).

**[EXE] CORREÇÃO — o AR SDK é carregado dinamicamente, não linkado
estaticamente.** Os 5 thunks descompilados (Ghidra run 8, Core, EXIT=0,
19 funções) resolvem a função NvAR por `GetProcAddress` na primeira
chamada (cache global, init thread-safe; falta → retorna -11):
`FUN_180155420` = **`NvAR_SetObject`**, `FUN_1801554f0` =
**`NvAR_SetS32`** (largura/altura), `FUN_180155670` =
**`NvAR_SetU32`** (EyeSizeSensitivity), `FUN_180155140` =
**`NvAR_Load`**, `FUN_1801551f0` = **`NvAR_Run`**. O carregador
(`FUN_180154740`, run 10) lê o diretório dos modelos (OTA), ou a
variável `NV_AR_SDK_PATH` (`"USE_APP_PATH"` = diretório do app), ou o
padrão `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`; depois
`SetDllDirectoryW` + carrega **`nvARPose.dll`** (log `"nvAR LL done"`).
A API NvAR é pública e documentada; o segredo é o modelo dentro da
DLL/pacote OTA.

**[EXE] `FUN_180143190` — RESOLVIDO: montador da cadeia de efeitos.**
Ghidra + radare2 `pdf` (849 linhas) + `r2 psz` nos ponteiros: monta a
lista ordenada de efeitos chamando `FUN_180140670`, com os códigos de
tipo → efeito: 6 `Denoising`, 7 `GazeRedirection`, 1
`NvMaxine_FACE_TRACK`, 0 `GreenScreen`, 0xc/0xd `Transfer`, 2
`NvMaxine_NPP_BLUR`, 0x11 `NvMaxine_EFFECT_VIGNETTE` (por
`FUN_180141280`), 0x13 `NvMaxine_EFFECT_STUDIO_RELIGHTING`. Ordem de
montagem: Denoising → GazeRedirection → Face Track → GreenScreen →
Transfer → Transfer → Blur → Vignette → Relighting. **O gaze é montado
logo depois do denoise e ANTES do fundo, da luz e do blur.** Único
chamador: `FUN_180126460` (o (re)construtor da cadeia, que monta o mapa
tipo→nó e chama o montador quando o tamanho da cadeia é 0).

**[EXE] Cadeia do quadro fechada:** `FUN_18013ce60` = preparação por
quadro — sincronização CUDA (cria evento CUDA, copia o slot,
`cudaStreamWaitEvent`) antes de cada Run. Os 3 chamadores de
`FUN_18014d110` são 3 variantes de "processar um quadro" (2, 5 e 3
argumentos; identidade de cada uma não provada — fica para a rodada 6).
Inventário NvAR completo: só o Core e o OTAUtility têm
`NvAR_Parameter_*` (15 parâmetros; o cliente **não ajusta**
`DetectClosure`, limiares de olhar/cabeça, `MultiPerson`,
`GazeRedirect`, `ModelCacheDir` — valem os padrões do SDK).

**[NET] ATALHO — DirectML na RX 580 (a testar no PC do Tonny).** Docs
do ONNX Runtime: o DirectML EP "requer um dispositivo com DirectX 12",
com "AMD GCN 1st Gen (Radeon HD 7000 series) and above" — a **RX 580
(Polaris, GCN 4ª geração, DX12 FL 12_0) se qualifica**. O EP atual usa
DirectML 1.15.2 e suporta até opset 20; o `warp.onnx` é opset 17 e suas
operações (Conv, Relu, Tanh, Resize, Concat, Add, Mul, Div, Clip, Pad,
Transpose, Reshape, Slice, Shape, Cast, Abs, Exp, AveragePool) **não
incluem `GridSample` nem `DeformConv`** (as duas que o DirectML não
suporta). O pacote `onnxruntime-directml` 1.24.4 tem wheel
`cp312-win_amd64` (PyPI) — instala no Python 3.12 do Windows sem CUDA.
Ressalvas: DirectML está em "sustained engineering"; algumas ops podem
cair para a CPU; o ganho real só existe medindo no PC dele. **v0.4:
tentar `DmlExecutionProvider` com fallback para CPU no `warp.onnx`.**
ECC-Net (Intel, arXiv 1906.05378) prova que fluxo+brilho roda em tempo
real na CPU — mas os pesos não são públicos (patente US 11,699,217).
Não existe modelo público pronto com a qualidade do Broadcast para
baixar; o caminho é treinar o nosso com os dados dele.

### 3.9 Sexta rodada — os 3 modos de reconcile, capa encerrado, caminho da instalação e o pensamento do programador (extraído do executável, 2026-12-04)

- **[EXE] As 3 variantes de "processar um quadro" — RESOLVIDO (correção
  da hipótese da rodada 5):** `FUN_180146450`, `FUN_180149230` e
  `FUN_18014b770` NÃO são ao vivo/arquivo/outro modo de processar
  quadro. São os **3 modos de reconcile do grafo de nós**, cada um
  terminando no executor `FUN_18014d110(param_1)`, todos chamados SÓ
  por `FUN_180126460` (r2 `axt`, 3 call sites vizinhos
  0x180127ec7/0x180127ec0/0x180127ea2) — o orquestrador
  "NodeGraphRetention | reconcile", nome vindo do próprio log:
  `"NodeGraphRetention | reconcile done | mode=" + ("fresh"|
  "incremental"|"resolution-retarget") + " requestedPresets=...
  missingPresets=... effectMapSize=... vsrEnabled=...
  postProcessInit=... postProcessDeactivate=... fgxEnabled=..."`.
  Despacho: `local_14c3 != 0` → resolution-retarget; senão
  `local_ff8 == 0` (sem grafo anterior) → fresh; senão → incremental.
  `FUN_180146450` = **fresh** (inicializa o Node Manager — "Failed to
  initialize Node Manager..."; inicializa TODOS os grafos via
  `FUN_1801453e0` — "Could not initialize node graphs"; inicializa o
  grafo de pós-processamento — "Could not initialize post-processing
  node graph"; depois o executor). `FUN_180149230` = **incremental**
  (reconfigura o Node Manager — "Failed to reconfigure Node
  Manager..."; inicializa só os nós NOVAMENTE CRIADOS por busca
  FNV-1a no mapa atual — "Could not initialize newly created node
  graphs"; pós-processamento só se a flag `param_5`; depois o
  executor). `FUN_18014b770` = **resolution-retarget** (trava o mutex
  do gerenciador no início, destrava no fim; "Failed to retarget Node
  Manager..."; redireciona cada grafo via `FUN_180149c80` — "Could not
  retarget node graph buffers"; redireciona os buffers do
  pós-processamento — "Could not retarget post-processing node graph
  buffers"; depois o executor). As três alocam o mesmo buffer de ~1 MB
  no stack (`auStack_f423d [999685]`, `[999669]` na terceira — 16 bytes
  de diferença, só alinhamento).
- **[EXE] `FUN_180144300` e `FUN_180144cd0` — RESOLVIDOS (run 9,
  análise linha por linha nesta rodada):** ambas são operações de mapa
  do (re)construtor da cadeia, com o mesmo hash FNV-1a-64 (base
  `0xcbf29ce484222325`, primo `0x100000001b3`) sobre os 4 bytes da
  chave, bucket = hash & máscara. `FUN_180144300` = destruir os nós
  obsoletos do grafo antigo (coleta os códigos de tipo encontrados no
  novo mapa num vetor, chama `FUN_180144000` por código, retorna o
  primeiro erro não zero; o chamador registra "Failed to destroy stale
  node graph with error " se falhar). `FUN_180144cd0` = busca no mapa
  ("o tipo já existe?", retorna booleano). Sequência completa do
  (re)construtor, fechada: montar mapa (`FUN_180121df0`) → montar a
  cadeia (`FUN_180143190`) → destruir os nós obsoletos
  (`FUN_180144300` → `FUN_180144000` por nó) → para cada nó da nova
  lista, se o tipo falta (`FUN_180144cd0` = false), registrar o nó
  (`FUN_180120490`) → destruir o mapa (`FUN_1801217c0`).
- **[EXE] Run 11 do Ghidra (EXIT=0, 0 ERROR, 624 linhas):**
  `FUN_180144000(param_1, code)` = destruir UM nó por código de tipo
  (busca FNV-1a; log via `FUN_1801472c0("Destroying",...,
  "retained-graph",...)`; destrói o objeto com `FUN_180143cc0`; libera
  a memória; apaga do unordered_map, decrementa a contagem em
  `param_1+200`, desvincula da lista intrusiva, apaga as entradas
  correspondentes do segundo mapa em `param_1+0xf8` — uma árvore, byte
  de cor em `+0x19`; código ausente → retorna 0).
  `FUN_180120490` = inserção no unordered_map (operator[]/emplace),
  NÃO é a criação do nó em si — refinamento: quando o tipo falta, o
  reconciliador só REGISTRA o tipo no mapa; a criação acontece no
  insert do montador (`FUN_180140670`) ou no init (`FUN_1801453e0`).
  `FUN_18014c1b0(param_1, param_2, param_3)` = aplicar presets ao Node
  Manager — o primeiro passo comum dos 3 modos: para cada preset,
  busca FNV-1a no mapa atual; se o nó é `NvMaxine_FACE_TRACK` e
  `*(param_2+0x20) != 0`, calcula
  `local_f8[0] = (float)(*(param_2+0x18) / *(param_2+0x20))` —
  **a taxa de quadros (fps)** — **[correção da rodada 12: os dois
  qwords do ctx são fps num/den (pedido+0x0c/+0x10), não
  largura/altura — ver §10.31]** — e chama a vtable `+0x70`; depois as
  vtables `+0x18`/`+0x20` aplicam o parâmetro. Pós-processamento:
  contagem divergente → log "Post-process parameter preset count
  mismatch" (61 caracteres) e retorno -1; nó nulo → **-12** (mesmo
  código do roteador de parâmetro para "desconhecido", rodada 4).
- **[EXE] capa com backend `pefile` no ThinClientExt — ENCERRADO:**
  tentativa direta FALHOU em 8 s (EXIT=1): `NotImplementedError:
  PefileFeatureExtract can only be used to extract file features`
  (`pefile.py:215`, em `get_functions()`; traceback completo em
  `~/.cache/bc6/capa_thin_pefile_debug.err`). Causa raiz: o backend
  `pefile` do capa 10.0.0 só implementa features de arquivo; a análise
  completa sempre chama `get_functions()`, então qualquer regra com
  escopo de função quebra a execução — limitação por desenho desta
  versão, não do binário. Solução que FUNCIONOU (EXIT=0, 3 s): script
  próprio (`capa_pefile_fileonly.py`) usando a API do capa
  (`capa.rules.get_rules` + `PefileFeatureExtractor` +
  `find_file_capabilities`, só escopo de arquivo): **1.397 regras
  carregadas, 7.946 features de arquivo extraídas, 3 regras de escopo
  de arquivo casaram:** `contains PDB path`
  (`C:\OWN_WORK\Office_Work\Codebase\maxine-thin-client\installer\
  installer_ext\windows\MaxineThinClientExt\Build\Extensions\Out\
  MaxineThinClientExt\Win32\Release\MaxineThinClientExt.pdb`, offset
  0xfb6ec); `implement COM DLL` (exporta `DllCanUnloadNow`,
  `DllGetClassObject`, `DllRegisterServer`); `reference analysis tools
  strings` (import `IsDebuggerPresent` 0x100dc254 + `OutputDebugStringW`
  e a classe `.?AVDebugOutputLogManager@Logging@Nvidia@@` — anti-debug
  leve). Conclusão: capa no ThinClientExt está fechado — `vivisect`
  não termina nesta VM (2 timeouts) e `pefile` só cobre escopo de
  arquivo; a cobertura de nível de função já é dada pelo Ghidra/radare2
  nas rodadas 3–6.
- **[EXE] Manifesto do `setup.exe` + `NvBroadcastContainer` —
  RESOLVIDOS:** manifesto XML (2.022 bytes, offset 0xcc78b, salvo em
  `~/.cache/bc6/setup_manifest.xml`): Common-Controls 6.0.0.0 (x86),
  `requireAdministrator`, `uiAccess="false"`, `dpiAwareness="system"`,
  5 GUIDs `supportedOS`: `{e2011457-1546-43c5-a5fe-008deee3d3f0}`
  (Vista), `{35138b9a-5d96-4fbd-8e2d-a2440225f93a}` (Win 7),
  `{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}` (Win 8),
  `{1f676c76-80e1-4239-95bb-83d0f6d0da78}` (Win 8.1),
  `{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}` (**Win 10/11** — o mesmo
  GUID cobre os dois). O manifesto declara Vista→Win 11; o requisito
  real Win 10 vem do `setup.cfg` (`<os min="10.0" level="critical">`),
  não do manifesto. Nem o SFX nem o ThinClientExt têm `supportedOS`.
  `NvBroadcastContainer` — resolvido como entrada legada de
  desinstalação: `grep -a` em todo o pacote (283 entradas: 265 arquivos + 18 diretórios) acha a
  string num ÚNICO lugar — `NvMaxineClient.nvi`, linha 51:
  `<package type="uninstalls" package="NvBroadcastContainer"/>`. Não
  existe em nenhum binário ("container" no ThinClientExt são genéricos
  — `PackageContainer`, "cannot compare iterators of different
  containers" — e no Core são FFmpeg/media-container). É o nome do
  pacote antigo (arquitetura de contêiner anterior) que o instalador
  2.3.0 **remove na desinstalação** — não é componente atual, sem
  binário, sem código. Item fechado.
- **[EXE] OTA utility offline — NÃO executado; só o que seria preciso:**
  flags provadas por strings em `NvBroadcastInstallerOTAUtility.exe`
  (em `NvMaxineModels/`, 2.481.264 bytes), sem rodar: `--filepath
  <path>` ("path to the feature version file for offline install");
  `--getfeaturecount` ("number of features downloaded by the OTA
  utility"); `--offline` ("add entries for features offline");
  `--retries=<count>` / `--r` ("number of retries in case of failure");
  `--wmb` (usado pela fase `runWarmBoot` do `.nvi` do cliente,
  `onError="ignore"`); `--uninstall` (usado na desinstalação de
  modelos); logs de resultado `"Adding offline config entries failed"`
  / `"Adding offline config entries success"`; o utilitário lê
  `..\..\..\installer\bin\OTA\Production\FeatureVersionList.txt`
  (caminho relativo embutido). O que seria preciso para o teste offline
  (decisão do Tonny): rodar o utilitário isolado, sem rede, só com
  `--getfeaturecount` / `--offline --filepath <FeatureVersionList.txt
  local>` e observar o que ele escreve (entradas de config offline)
  sem baixar nada. Risco: mesmo com `--offline` ele pode tentar a
  rede; o teste precisaria de rede bloqueada e cópia do ambiente.
  **Pendente da decisão dele.**
- **[EXE] O caminho completo da instalação, passo a passo (reforço do
  Tonny, 2026-12-04 06:32):** Passo 0 — SFX (198.199.864 bytes),
  config 7-Zip SFX verbatim: `Delete="%temp%\NVIDIAMaxineClient"`,
  `InstallPath="%temp%\NVIDIAMaxineClient"`, `OverwriteMode="0"`,
  `RunProgram=".\setup.exe"`, `SelfDelete="0"`, `GUIMode="0"`,
  `Progress="yes"` — apaga e recria `%temp%\NVIDIAMaxineClient`,
  extrai as 283 entradas (265 arquivos + 18 diretórios), roda `setup.exe`, não se auto-apaga.
  Passo 1 — `setup.exe` + NVI2 (`setup.cfg`, instalador mínimo
  2.1002.64.316): constraints pré-instalação (PACKAGES, REQUIRED,
  FILES, INSTALL/MSI/WUINSTALL, PNP, REBOOT, DUPLICATES, `diskSpace2`
  retry preInstall, `DependentAppsConstraint` com aviso para fechar
  Teams/ms-teams/slack/obs64/obs32/twitchstudioagent/xsplit.core/atMgr/
  discord/skype/chrome/zoom/msedge/firefox, `CheckSelfRunConstraint`
  retry para fechar "NVIDIA Broadcast.exe, NVIDIA Broadcast UI.exe"
  preInstall); sub-pacotes `NVIDIABroadcast` (crítico;
  `CheckIfNotADowngrade` + `<os min="10.0" level="critical">` — **o
  requisito Win 10 vive aqui**; dependência `after
  BroadcastVoice.Driver`), `BroadcastVoice.Driver` (oculto),
  `NvMaxineDependencies` (oculto), `NvVirtualCamera` (demand, oculto);
  pacotes de desenvolvimento CUDA (`cublas`, `cudart`, `nvcc`,
  `nvrtc`, `npp`, `cusolver` etc.) explicitamente **desselecionados** —
  o instalador do Broadcast não traz o CUDA toolkit. Passo 2 —
  checagens de GPU/driver (a trava, no meio do caminho):
  `NvMaxineClient.nvi` → constraint custom
  `NvBroadcastInstallerArchCheck` (crítica;
  `InstallerArchitecture` = `"x64"`); `NvMaxineModels.nvi` (pacote
  "NvModels", "OTA Dependencies", v0.9.0.5, disposition demand,
  oculto; depende de `MSVCRuntime2019`) → constraints custom
  `NvBroadcastMinDrvCheck` (crítica; driver ≥ **572.61**,
  `SupportedDriverVersion` = `"572.61"`) e
  `NvBroadcastSupportedGPUCheck` (crítica; "An NVIDIA RTX-enabled GPU
  is required."). **Os dois nomes de checagem do mapeamento vivem
  AQUI — no pacote de modelos, não no pacote do cliente.** Por dentro
  do binário (rodadas 3–5): `isTensorCoreGPU()` (NvAPI: Tensor Cores +
  arquitetura > 351) → portão `FUN_1000c46c` (driver ≥ inteiro 57261)
  → `CheckConstraint` (6 constraints, código 7 = arquitetura
  incompatível). Passo 2b — a extensão que roda as checagens (COM, não
  exports): `MaxineThinClientExt.dll` tem só 5 exports, todos COM
  (`DllCanUnloadNow`, `DllGetClassObject`, `DllInstall`,
  `DllRegisterServer`, `DllUnregisterServer`); todo o resto são métodos
  da classe `CMaxineThinClientExtSite` (strings UTF-16, 37 métodos):
  ciclo de vida (`Analyze`, `AfterInstallSelection`,
  `CalculateProgressIndex`, `HandleCmdParams`, `ProcessOptionFlags`,
  `GetOptionValue`, `GetInstallerPropertyValue`,
  `GetPackagePropertyValue`, `SetTransientPackageProperty`); checagens
  (`CheckConstraint`, `GetNVDisplayDevices`,
  `IsInstallerArchitectureMatch`, `IsOfflineGpuArchitectureMatch`,
  `IsRTXVoiceAppInstalled`, `IsMaxineAppSelectedForInstall`,
  `IsNewMaxineVoiceDriverInstallNeeded`, `IsInfFlagSet`,
  `DecideSkipMaxineVoiceDriver`); instalação (`CustomInstallPhase`,
  `CustomUninstallPhase`, `InstallOTADependencies`,
  `ProcessOTAFeatureDownload`, `ProcessOTAFeatureVerification`,
  `GetOTAPhaseDisplayProperties`, `CreateFeatureVerificationEvents`);
  mudanças no sistema (`SetDNSEntryInHostFile`,
  `RemoveDNSEntryFromHostFile`, `SetInstallDirPermissions`,
  `SetFolderPermissions`, `SetRunTimeConfig`, `UpdateConfig`,
  `UpdateConfigFromJSON`, `UpdateConfigs`,
  `RemoveDependenciesForUninstall`, `RemoveRequireDependency`,
  `CloseHandles`, `SetInternetConnectivityCheckFailMessage`); e
  `Global\OTA_Utility_Install_%d_%d` (mutex/evento nomeado do utilitário
  OTA). As ações `.nvi` (`SetInstallDirPermissions`, `RunTimeConfig`,
  `InstallOTADependencies`) são chamadas por COM através dessa classe
  — por isso não aparecem como exports. Passo 3 — matar o app antigo e
  limpar: fases do `NvMaxineClient.nvi` em ordem de arquivo:
  `createAppSettingsRegistry` (`HKCU\Software\NVIDIA Corporation\
  NVIDIA Broadcast\Settings`), `createEulaRejected/AcceptedRegistryFlag`
  (`IsEulaAccepted` 0/1 REG_DWORD por `Global:EulaAccepted`),
  `checkIfNvMaxineClientIsStillRunning` (define
  `ForceKillNvMaxineClient`), `killNvMaxineClientV` (`taskkill.exe /f
  /t /im "NVIDIA Broadcast.exe"`), `deleteDeprecatedFiles` (apaga
  `NVIDIAMaxineClient_electron.exe` — resto da UI antiga).
  **Fases comentadas (código morto no `.nvi`):**
  `checkIfNvMaxineClientIsRunning` + `shutdownNvMaxineClient` (o app
  com `-shutdown`, desligamento gracioso) e o kill de
  `NvMaxineClientBinaryOLDName` — substituídos pelo `taskkill`. O
  pacote da câmera virtual faz o mesmo para a UI
  (`shutdownNvBroadcastV`, `killNvBroadcast`, `killNvBroadcastCore`).
  Passo 4 — copiar os arquivos (o que vai para onde): destino principal
  `${{NvidiaProgramFiles}}\NVIDIA Broadcast` (`InstallLocation`).
  `copyFiles`: EULA.txt/pdf + `buildinfo.txt` ("71988672").
  `copyNvUIFiles`: `NVIDIA Broadcast.exe` (Electron, 201 MB),
  `NvBroadcastCore.dll`, `vk_swiftshader.dll`, `libGLESv2.dll`,
  `libEGL.dll`, `ffmpeg.dll`, `d3dcompiler_47.dll`, `resources.pak`,
  `chrome_*.pak`, `icudtl.dat`, `v8_context_snapshot.bin`,
  `snapshot_blob.bin`, 60 `locales\*.pak` (incl. `pt-BR.pak`),
  `resources\app.asar` (104 MB), `NvBroadcastBackendComm.node`.
  `copyLicenses`: `ThirdPartyLicenses.txt` + `THIRD_PARTY_LICENSES.md`.
  `copyNvidiaBroadcastSkill`: a Skill completa (`skills\
  nvidia-broadcast\SKILL.md`, `BENCHMARK.md`, `skill-card.md`,
  `skill.oms.sig`, `references\*.md`, `evals\evals.json`,
  `scripts\launch_broadcast.ps1`). `copyNvCoreFiles`:
  `libcrypto-3-x64`, `libcurl`, `NvBroadcastMCP.exe`, `psl`,
  `libssl-3-x64`, `opencv_world4100.dll` (compartilhada),
  `NvTelemetry64.dll`. `copyNvStreamerConfigFiles` (filtro
  `EnableConfigEncryption` ON): cria `%ProgramData%\NVIDIA
  Corporation\NVIDIA Broadcast\config` e copia **`common_config.bin`
  + `global_config.bin`** (cifradas — por decisão, não decifrar; se o
  filtro estivesse off, seriam `defaults_config.json` +
  `global_config.json`). `deleteLegacyGatewayAccessConfigFile`: apaga
  `config\gateway_access.json`. `copyNvTelemetryConfigFile`:
  `telemetry_config.json`. `copyNvImageFiles`: `%ProgramData%\...\
  assets\sample-background.png`, os 5 HDRs `vkl_*`,
  `maxine-camera-output-unavailable.png`. `createlogfolder` +
  `createTempDataFolder`: `...\logs` e `...\temp`. O pacote `NvModels`
  copia `NvBroadcastInstallerOTAUtility.exe` + `opencv_world4100.dll`
  (compartilhada) para o mesmo `InstallLocation`. Drivers:
  `NvMaxineVirtualCamera.nvi` (`copyCameraFiles` + `copyX86Files` +
  `registerFilterDLLs`) e `NvMaxineVAD.nvi` (`copyFileX86`/
  `copyFileX64`; `nvrtxvad.inf`, Class MEDIA, DriverVer 08/06/2026
  1.1.0.1, `nvrtxvad.cat`, `.sys` 32/64 + DLLs de captura). Passo 5 —
  registro, atalhos e permissões: `creatingInstallLocationRegistries`:
  `HKLM\<NvidiaSoftwareKey>\Global\NvBroadcast` com
  `RBXInstallLocation` e `RBXAppPath`. `addNvAppLaunchHostKey` (em
  `installClose`): `HKLM\...\Uninstall\{B2FE1952-0186-46C3-BAEC-
  A80AA35AC5B8}_NVIDIABroadcast` → `ProductHostExeCmd` = caminho do
  app. `createDesktopShortcut` (salvo `skipDesktopShortcut`) e
  `createStartMenuShortcut` (grupo "NVIDIA Corporation"). Ações custom
  da extensão: `SetInstallDirPermissions` e `RunTimeConfig`
  (`onError="ignore"`). Passo 6 — OTA (onde os modelos entram):
  `runWarmBoot`: `NvBroadcastInstallerOTAUtility.exe --wmb`
  (`onError="ignore"`). `AutoLaunchAppAfterReboot` /
  `NoAutoLaunchAppAfterReboot`: o app com
  `--configure-auto-launch-on-reboot true|false` (`noelevate`).
  `LaunchApp` / `LaunchAppSilent` (em `installClose`; silencioso com
  `-minimized`; nenhum roda se `RebootRequired` ou
  `skipStartAfterInstall`). A fase `installOTADependencies` do pacote
  `NvModels` chama a ação `InstallOTADependencies` da extensão, com
  `OTAUtilityPath` = caminho do utilitário e `DisplayText` =
  "Downloading required components" — **é essa fase que baixa os 9
  pacotes do `FeatureVersionList.txt` (todos v0.8.0): `nvbcast`,
  `nvbcast_vfx_gs_v0_8`, `nvbcast_ar_fd_v0_8`, `nvbcast_afx_bnr_v0_8`,
  `nvbcast_afx_rec_v0_8`, `nvbcast_afx_bnrrec_v0_8`,
  `nvbcast_vfx_lld_v0_8`, `nvbcast_ar_gw_v0_8` (o do olhar!) e
  `nvbcast_afx_stdvoice_v0_8` — sem `nvbcast_vfx_rl`**. Propriedade do
  pacote: `skipotadownload` = **true** (o comportamento exato em
  runtime dessa flag não é provado pelo `.nvi` — ver §4 da rodada 6).
  Na desinstalação, `uninstallOTADependencies` roda o utilitário com
  `--uninstall`. **Onde os modelos ficam:** o `getOTAPaths` do Core
  (rodada 4) lê o diretório de modelos (OTA), e é de lá que o carregador
  (`FUN_180154740`) carrega o `nvARPose.dll` — ou seja, o modelo do
  olhar chega por OTA para o diretório de modelos e o SDK é carregado
  de lá. Passo 7 — desinstalação (o caminho de volta, também no
  `.nvi`): `shutdownNvMaxineClientV` (app `--cleanup`),
  `killNvMaxineClient` (taskkill), `deleteProgramDataDirs` (config,
  assets, temp), `deleteDir` (InstallLocation/locales, resources,
  skills), `deleteUserAppDataDir` (`%APPDATA%\nvidia-broadcast`),
  `clearOtherRegistryData` (apaga toda a árvore HKCU do app).
  Dependências de desinstalação: `uninstalls NvBroadcastContainer`
  (o pacote antigo — ver §3.9 acima) e `uninstalls
  BroadcastVoice.Driver` (ao desinstalar). **Limite honesto:** a ordem
  interna com que o NVI2 chama `CustomInstallPhase` em relação às
  fases do `.nvi` não está escrita em nenhum `.nvi` — está na lógica
  do `NVI2.dll`, não descompilada nesta rodada. O que os arquivos
  provam é ONDE a extensão entra (constraints + 2 custom actions +
  `InstallOTADependencies`) e O QUE cada checagem faz (binário,
  rodadas 3–5). A ordem exata NVI2↔extensão fica para a rodada 7
  (descompilar os pontos de chamada do `NVI2.dll`, se valer a pena).
- **[EXE] Novos itens para a v0.4 (desta rodada):** logs por falha no
  estilo do reconcile ("Failed to initialize / reconfigure / retarget
  Node Manager...", "Could not initialize newly created node graphs",
  "Could not retarget node graph buffers", "Post-process parameter
  preset count mismatch") no nosso log em arquivo; registrar que o
  Face Track recebe a taxa de quadros (fps) — **[correção da rodada
  12: antes registrado como proporção largura/altura — ver §10.31]**;
  o desenho "destruir o obsoleto + adicionar só o que falta" já existe
  no nosso projeto (só recarregar quando a sensibilidade muda) — manter
  e documentar como equivalente ao da NVIDIA.
- **Novos DESCONHECIDOS desta rodada:** efeito exato de
  `skipotadownload` = true (só se prova descompilando
  `InstallOTADependencies` / `ProcessOTAFeatureDownload` ou testando);
  ordem exata NVI2↔`CustomInstallPhase`; `FUN_180143cc0` e
  `FUN_1801453e0` ainda não descompilados linha por linha;
  `FUN_18014d110` (executor) ainda não analisado linha por linha;
  `nvbcast_vfx_rl` fora do manifesto — com dado novo: pacote
  `NvModels` é v0.9.0.5 e o `FeatureVersionList.txt` é v0.8.0
  (diferença de versão entre pacote e lista).

## 4. Pipeline do Eye Contact — 10 passos

Detalhes completos: `PIPELINE_BROADCAST.md` (562 linhas, com fontes citadas).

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
   15°/25° e yaw 25°/30°, piscada via `DetectClosure`,
   `EyeSizeSensitivity` 2–6 (padrão 3).
9. Blending do patch de volta com transformação inversa.
10. Saída pela câmera virtual própria do Broadcast → Zoom/Meet/Teams/OBS.

Fontes públicas: blog técnico NVIDIA Maxine Eye Contact (2023-01-12),
docs Maxine NIM + AR SDK, DeepWarp (arXiv:1607.07215), ECC-Net Intel (2019).

### 4.1 Como o nosso pipeline se compara

- Recorte: NVIDIA 256×64 único, normalizado pela pose. Nós: dois recortes
  96×64 por olho, alinhados pelos cantos. Trocar para 256×64 agora quebraria
  o `warp.onnx`; o ganho real é normalizar o recorte pela pose.
- Modelo: NVIDIA **regenera** os olhos; nós **deslocamos** os pixels
  (fluxo + brilho, como o ECC-Net). Por isso o nosso não inventa detalhes,
  mas deforma quando o olhar é muito grande.
- Controles: nosso perfil "normal" é mais estreito no lateral (5°/12° vs
  20°/30° da NVIDIA) — provavelmente desligamos cedo demais.

## 5. Pesos — são oferecidos? (resolvido em 2026-12-04)

**Extraído do executável:**
- **Os pesos NÃO estão no instalador v2.3.0.** Verificado no programa: 0
  arquivos `.onnx`/`.trt`/`.engine`/`.pt`/`.weights` entre as 283 entradas (265 arquivos + 18 diretórios).
- Eles chegam por OTA, após confirmação de RTX. Manifesto
  `FeatureVersionList.txt` (232 bytes): **9 pacotes, todos v0.8.0**:
  `nvbcast`, `nvbcast_vfx_gs_v0_8`, `nvbcast_ar_fd_v0_8`,
  `nvbcast_afx_bnr_v0_8`, `nvbcast_afx_rec_v0_8`,
  `nvbcast_afx_bnrrec_v0_8`, `nvbcast_vfx_lld_v0_8`,
  **`nvbcast_ar_gw_v0_8`** (o pacote do Eye Contact — "gaze warp"),
  `nvbcast_afx_stdvoice_v0_8`.
  Detalhe: os binários listam um **10º pacote, `nvbcast_vfx_rl`, que NÃO
  está no manifesto** — **2ª rodada (2026-12-04): identificado como
  "Studio lighting models" (relighting / luz virtual)**. O motivo da
  ausência no manifesto continua DESCONHECIDO (3 hipóteses em §3.4).
- Canal OTA (Skill oficial dentro do instalador): metadados em
  `https://ota.nvidia.com/release/available?product=rtxb&channel=OFFICIAL&version=$installed&cpuArchType=$arch`
  (aarch64 ou x86_64); instalador em `ota-downloads.nvidia.com` com SHA-512
  + assinatura Authenticode `CN=NVIDIA Corporation,...`.

**Complemento da internet — onde são oferecidos publicamente:**
- **NGC / NIM v1.5.1 (Linux):** `nvcr.io/nim/nvidia/maxine-eye-contact:1.5.1`.
  Modelos baixados do NGC na **primeira execução** do container, perfis por
  *compute capability*, `backend:trt`. **Conta NGC + chave de API
  obrigatórias.**
- **AR SDK:** feature `nvargazeredirection`. O SDK Core **não inclui os
  modelos** — um script busca no NGC.
- **Formato: TensorRT, não ONNX.** Não há versão ONNX pública.
- **Tamanho dos pesos: DESCONHECIDO.**

**Licença (complemento da internet — docs NVIDIA):**
- NVIDIA Software License Agreement + Community Model License (limitada,
  revogável). Produção exige NIM + AI Enterprise, salvo exceção RTX —
  **não verificado se o Eye Contact está na lista da exceção**.
- **Alerta:** a definição de *Derivative Model* cobre **destilação a
  partir de pesos ou saídas da Maxine**. Treinar do zero com dados próprios
  não é coberto — é o nosso caminho.
- **NÃO baixar nem reutilizar pesos proprietários sem licença clara. NÃO
  baixar modelos por OTA.**

## 6. Trava RTX — técnica ou intencional? (resolvido em 2026-12-04)

**Resposta: as duas.** Dependência técnica real **+** verificação
intencional. Tudo provado por strings extraídas do próprio programa.

**Verificação intencional — 5 camadas (extraído do executável):**
1. **Instalador** (`NvMaxineModels.nvi`): `NvBroadcastSupportedGPUCheck` +
   `NvBroadcastMinDrvCheck`, `level="critical"`, driver 572.61, mensagem
   *"NVIDIA Broadcast does not support your current GPU. An NVIDIA
   RTX-enabled GPU is required."*
2. **Checagem offline** (`MaxineThinClientExt.dll`): função
   `isTensorCoreGPU()` + driver ≥ 572.61 — *"It's not a RTX system with a
   driver version greater than or equal to 572.61"*. **2ª rodada:** a DLL
   não importa CUDA/NVML — a checagem enumera dispositivos pelo SetupDi
   e lê o driver no registro (checagem de dispositivo + registro, não
   prova de Tensor Cores). A telemetria também valida
   (*"Init telemetry graphic driver validation failed | Not Tensorcore
   GPU."*). **3ª rodada (Ghidra, descompilação):** `isTensorCoreGPU()` é a
   função real `FUN_10004ff0` — enumera os dispositivos, lê as propriedades
   `0x20010` e `0x20050` de cada um e retorna 1 se algum passa (valor
   `> 0x15f` = 351); o significado exato dessas propriedades foi
   **resolvido na run 4 do Ghidra (ver correção abaixo)**. O portão é a
   função `FUN_1000c46c`, chamada
   logo depois no `CustomInstallPhase`: se o retorno de `isTensorCoreGPU()`
   != 1 **OU** a versão do driver **< 0xdfad** → lança "Error in installer
   extension." (linha 751) e a instalação trava. **Precisão nova: o limiar
   do driver é o inteiro 57261 (0xdfad)** — "572.61" é só a forma de
   exibição. Se passa, loga *"It's a RTX system with a driver version
   greater than or equal to 572.61. Driver version = "* + o número.
   **Bônus (3ª rodada): o instalador escreve `127.0.0.1
   maxine-plugin-extensions.nvidia.com` no arquivo hosts do Windows**
   (função `CMaxineThinClientExtSite::SetDNSEntryInHostFile`, com os
   comentários `#NVIDIA Maxine Client host name mappings` e `#End of
   NVIDIA Maxine Client mapping`; removido na desinstalação).
   **CORREÇÃO — 3ª rodada, run 4 do Ghidra (CONCLUÍDA):** a conclusão da
   2ª rodada ("SetupDi/registro") está **superada**. O `isTensorCoreGPU()`
   usa **NvAPI** resolvida dinamicamente por `nvapi_QueryInterface`
   (strings `nvapi_QueryInterface` em VA 0x100e08c4 e
   `nvapi_pepQueryInterface` em 0x100e08dc; `GetProcAddress` em IAT
   0x100dc070): `NvAPI_EnumPhysicalGPUs` (0xe5ac921f) +
   `NvAPI_GPU_GetArchInfo` (0xd8265d24) + `NvAPI_GPU_GetGPUInfo`
   (0xafd1b02c) + `NvAPI_SYS_GetDriverAndBranchVersion` (0x2926aaad) —
   IDs confirmados na tabela oficial pública `NVIDIA/nvapi`
   (`nvapi_interface.h`, MIT). **Lógica decodificada completa:**
   `NV_GPU_INFO_V2.tensorCores` (offset 20, versão 0x20050) != 0 **E**
   `NV_GPU_ARCH_INFO_V2.architecture_id` (offset 4, versão 0x20010) **>
   0x15f (351)** = Turing (0x160) ou mais novo. O campo
   `rayTracingCores` (offset 16) **não** é consultado. Prova em assembly:
   `1000c390: call isTensorCoreGPU; mov %eax,%esi` + tail-jmp p/
   `FUN_1000c46c` — o ESI do portão É o retorno de `isTensorCoreGPU()`.
   `FUN_1000c563` é o epílogo de sucesso, **não** o gatilho OTA. 2º local
   de chamada: 0x1000b6df. **3 IDs NvAPI privados sem identificação:**
   0xad298d3f, 0x33c7358c, 0x593e8644 (não estão na tabela pública;
   dxvk-nvapi também os registra como "Unknown function ID").
3. **Validação OTA por GPU** (`NvBroadcastCore.dll`): *"Best GPU
   preselection failed. Trying OTA validation fallback across tensor-core
   GPUs."* / *"OTA validation failed for all available tensor-core GPUs."*
4. **Download condicionado** (OTA utility): *"Downloading models for GPU
   index = "*, *"No Tensor core GPU found!"*.
5. **Em execução** (`NvBroadcastCore.dll`): *"No Nvidia RTX GPU found in
   active mode. Device ID: "*.

**Critério da trava: Tensor Cores + driver ≥ 572.61.** Detalhe: "GeForce"
aparece **0 vezes** em todos os binários; nenhuma lista de GPUs suportadas
foi encontrada no pacote — pode estar só no servidor OTA ou nos `.bin`
cifrados.

**Dependência técnica real (extraído do executável):** CUDA 716× no Core
(679× na OTA utility), TensorRT 3×, seção `.nv_fatb` (kernels CUDA
embutidos, 259 KB no Core), erros *"An error occurred while creating a
TensorRT context"* e *"TensorRT enqueue failed"*, imports `nvcuvid.dll`,
`nvEncodeAPI64.dll` (NVENC), `d3d11.dll`, `onnx` **0×**, `cudnn` **0×**.
O núcleo é um *thin client* (exports `NVMXNCLT_*`) que empurra os quadros
para a GPU. **Não existe modo CPU documentado** (complemento da internet:
docs NIM — CUDA 12.8.1, TensorRT 10.9.0.34).

**O que seria preciso trocar para rodar na CPU (e o que se perde):**
TensorRT→ONNX Runtime, CUDA→CPU, modelo generativo→warp/Geometric.
Perde-se velocidade (< 5 ms → warp p90 72–76 ms no nosso teste; Geometric
3–10 ms) e a regeneração de detalhes (o warp deforma em ângulo grande).
Detalhe em `MAPEAMENTO_COMPLETO.md` §2.3.

## 7. O que era DESCONHECIDO e foi resolvido (2026-12-04)

Do PIPELINE_BROADCAST.md, 8 itens. Detalhe completo em
`MAPEAMENTO_COMPLETO.md` §1.

| # | Item | Resultado |
|---|---|---|
| 1 | Código-fonte | **Resolvido (negativo verificado):** não existe como código aberto; só samples que chamam o SDK (`github.com/NVIDIA-Maxine/AR-SDK-Samples`). |
| 2 | Pesos | **Parcialmente resolvido:** não estão no instalador (verificado no programa); oferecidos via NGC/NIM v1.5.1 e AR SDK, formato TensorRT, conta NGC + chave obrigatórias. Tamanho DESCONHECIDO. |
| 3 | Arquitetura exata | **Parcial:** blog só conceitual; STED-gaze é o análogo público (DenseNet, 128×128, gargalo 2×2, perdas λR=200 λF=20 λPL=5 λEC=2 λD=2, GAN PatchGAN, GazeCapture; código 404). **14ª rodada — AVANÇOU:** arquitetura conceitual completa confirmada em 2 fontes públicas (NIM Overview + blog): encoder-decoder desembaraçado, fatores latentes (luz/sombra/balanço de branco/matiz/desfoque; pele/forma do rosto e dos olhos/óculos/olhar; pose), estado Ri por ângulos de rotação, decoder regenera o patch 256×64; treino ~4M imagens, 25% sintéticas; 2 variantes (Key68/Key126). Camada por camada continua DESCONHECIDA — vive no `.trtpkg`. Nome interno confirmado no binário: `NvMaxineGazeWarp` / `GazeRedirection`. **15ª rodada — AVANÇOU até o teto do executável (parcial-final):** Run do cliente lido por inteiro — por quadro só imagem+largura+altura, nenhuma suavização no cliente; interface do sample público completa (19 parâmetros, 10 saídas); fórmulas públicas quaternion→matriz e média de quaternions (MIT); limiar de confiança média dos landmarks 0,15. Não há mais onde procurar no executável. |
| 4 | Como normaliza pela pose | **Parcial:** receita Sugano/Zhang pública (M = S·R, referência ponto médio do olho; ETH-XGaze 960 px/600 mm/224×224; STED 500 mm/600 mm/128×128). **14ª rodada — AVANÇOU no caminho:** blog + NIM confirmam que a pose 6DOF normaliza o rosto → recorte 256×64 → rede, E que a pose é alimentada na rede como entrada. **Prova negativa no cliente:** 0 ocorrências de `normali`/`frontal`/`quaternion` no Core — o cliente não normaliza; o recorte normalizado é feito DENTRO do modelo. Matemática exata (matriz/ponto de referência/escala) continua DESCONHECIDA. **15ª rodada — gap exato em 5 itens (parcial-final):** ponto de referência, escala, matriz a partir do quaternion, ordem (normalizar o rosto e depois recortar, ou o contrário), índices de landmark da caixa 256×64. O cliente só lê `HeadPose`/`OutputHeadTranslation` como saída; a fórmula pública quaternion→matriz do sample (MIT) é só para desenho, não a do modelo. |
| 5 | Como trata reflexo | **RESOLVIDO (negativo documentado, 4ª rodada):** não há tratamento dedicado de reflexo no cliente nem parâmetro no SDK/NIM (tabelas completas lidas). Blog NVIDIA (2023): "eyeglasses" é um fator latente do sujeito que o modelo preserva ao regenerar o patch — não há passo de remover/recolocar reflexo. StoryCut (NIM oficial): "Clear glasses are fine. Strong reflections, or sunglasses that hide the eyes, reduce the effect." + ao piscar/fechar, o quadro original é mantido. O mecanismo interno em nível de pixel continua dentro do modelo por OTA. **3ª rodada:** bateria nova (`blink|glasses|reflect|iris|pupil|sclera|eyelid|wink`, ASCII + UTF-16) = **0 no cliente** — prova negativa. |
| 6 | Limiar de confiança p/ oclusão | **PARCIALMENTE RESOLVIDO (4ª rodada):** não existe limiar numérico como parâmetro — o controle é a flag **`DetectClosure`**, padrão **On** no AR SDK (latest, Tabela 3-7) e padrão **0** no NIM 1.0.0 (divergência registrada). O cliente do Broadcast nunca ajusta → vale o padrão do SDK: **detecção de fechamento/oclusão LIGADA**. O número interno (se existir) vive no modelo por OTA. **2ª rodada:** `DetectClosure` 0 ocorrências nos binários e na Skill. **3ª rodada:** mesma bateria nova = 0. Tabela completa do NIM 1.0.0 (faixas/padrões) e semântica exata (transição linear Low→High) registradas no §3.7. **14ª rodada — AVANÇOU na semântica:** NIM 1.1.0 documenta que com `detect_closure` DESLIGADO a estimativa do olhar continua durante a oclusão (modo só-estimativa); ligado, piscada/oclusão travam a redireção. Divergência de padrão confirmada nas docs 1.1.0 (AR SDK On vs NIM 0). **Prova negativa reforçada no cliente:** 0 ocorrências de `closure`/`occlu`/`blink`/`confiden` no Core — nenhum limiar de oclusão no cliente. Tabela completa AR SDK 1.1.0 (Tabela 3-7) + NIM 1.1.0 registrada no §10.33. **15ª rodada — 3ª prova negativa e teto do instalador:** 0 ocorrências relevantes nos 9 binários principais (só ruído de C++); loader do `nvARPose.dll` decodificado (ModelDir → `NV_AR_SDK_PATH` → `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`) — o número interno só existe no `.trtpkg`. O número público que existe é outro: **0,15** de confiança média dos landmarks (sample `GazeRedirectionApp`) — portão de "tem rosto", não de olho fechado. |
| 7 | Eye Contact no File Processor 2.3.0 | **Resolvido (negativo verificado):** não é nomeado nas release notes nem no `file-processing.md` da Skill. Irrelevante para o Tonny (exige RTX). **3ª rodada, reforçado:** `eyeContact` ausente da lista de efeitos do File Processor no `BackendComm.node`. **15ª rodada, reforçado:** `FUN_1800d5120` é o run do pipeline offline (`[MDFLIO]`, arquivo → arquivo) com os mesmos nós/efeitos — sem recurso próprio de olhos. |
| 8 | Latência/qualidade no PC do Tonny | **Parcialmente resolvido (2ª rodada):** mecanismo e fórmula exatos do Broadcast conhecidos do binário — aviso quando a latência média passa de **110% do orçamento de quadro** (36,67 ms a 30 fps), evento 25, cooldown ~120 s (inferido). **3ª rodada (Ghidra):** função real `FUN_1801286a0` descompilada — janela deslizante (ring buffer + soma acumulada), evento nomeado `video-effects-quality-drop-lowend-GPU`, callback 0x19 = 25, **cooldown > 120 s confirmado** (relógio em nanossegundos, `(agora - último) / 60.000.000.000 > 1`). **13ª rodada — CORREÇÃO: o cooldown é 60 s, não ">120 s"** (o divisor é 60.000.000.000 ns = 60 s; a leitura da 3ª rodada errou a unidade) **— C94 (40): esta correcção estava ERRADA; o cooldown é 120 s (comparador `>= 2`); a 3ª rodada estava certa**. A latência real no PC dele continua DESCONHECIDA — só o teste dele responde. |

**Contagem (4ª rodada): 3 resolvidos (1, 5 e 7), 5 parcialmente (2, 3, 4,
6 e 8), 0 desconhecidos** — pela primeira vez nenhum dos 8 originais
está totalmente desconhecido. Ressalva: "parcial" não é "100%
rastreado" — o que falta nos 5 parciais continua dentro do modelo por
OTA (pesos, arquitetura exata, número interno de oclusão, normalização
exata pela pose) ou só existe no PC do Tonny com RTX (latência). A base
do executável está completa no nível do que o programa expõe.

**Novos DESCONHECIDOS encontrados na inspeção profunda:**
- Conteúdo dos `.bin` cifrados (`common_config.bin`, `global_config.bin`) —
  não tentei decifrar (regra: não quebrar proteção). **2ª rodada:** só
  metadados novos — entropia 6,93/7,12, primeiros 13 bytes do cabeçalho em
  comum. **3ª rodada:** metadados completos por bloco de 4 KB
  (entropia 6,93 / 7,02–7,09, maior sequência imprimível 5 / 12 caracteres).
- Por que `nvbcast_vfx_rl` está nos binários mas não no manifesto OTA.
  **2ª rodada: parcialmente resolvido** — é "Studio lighting models"
  (relighting); a ausência no manifesto continua desconhecida, com 3
  hipóteses (§3.4). **3ª rodada: mais perto** — os 5 HDRs da luz virtual
  vêm no pacote base (§3.6), o que reforça a hipótese de embutido no
  `nvbcast` ou download sob demanda. **4ª rodada (runs 6/7): mais perto
  ainda** — o Core pede o pacote por nome no `getOTAPaths`
  (`FUN_180130ad0`: `nvbcast_vfx_rl` → "Studio lighting models" → campo
  +0x828); o manifesto `FeatureVersionList.txt` (9 pacotes, lido por
  completo) NÃO o lista. O porquê exato continua sem prova direta (só o
  servidor OTA diria); hipótese mais forte: o manifesto local lista só
  os pacotes do "NvModels" e o `vfx_rl` resolve no servidor ou para os
  arquivos locais.
- URL exata de download dos modelos (só aparece
  `localized-config-api.gx.nvidia.com/v1?product=Maxine&project=Localized-Config-Maxine`).
  **2ª rodada: negativo verificado** — nenhuma string `ota-downloads` nos
  9 binários; a URL não está fixa no programa, provavelmente vem do
  servidor. **3ª rodada: fronteira precisa** — a única URL nvidia.com no
  Core é de telemetria; a URL de download não está em nenhum binário (OTA
  utility também tem 0 ocorrências).
- Se existe lista de GPUs suportadas fora do pacote (não há no instalador).
  **3ª rodada:** o esquema `minimumGpuArchitecture` /
  `minimumGpuSeries` / `minimumTensorCores` existe por efeito (só no
  `BackendComm.node`), mas os **valores numéricos não estão no pacote** —
  vêm do Core em tempo de execução. Valores de `minimumTensorCores`:
  DESCONHECIDO (novo).
- O que significam as propriedades `0x20010` / `0x20050` e o limiar 351 no
  `isTensorCoreGPU()` — **RESOLVIDO na 3ª rodada, run 4 do Ghidra:**
  0x20010 = `NV_GPU_ARCH_INFO_V2` (arquitetura, offset 4), 0x20050 =
  `NV_GPU_INFO_V2` (`tensorCores`, offset 20), limiar 351 = Turing
  (0x160) ou mais novo. A checagem usa **NvAPI** (não SetupDi — correção
  da conclusão da 2ª rodada). E o que `FUN_1000c563()` faz depois do
  portão — **RESOLVIDO na run 4:** é o epílogo de sucesso do
  `CustomInstallPhase`, **não** o gatilho do download OTA.
- 3 IDs NvAPI privados sem identificação (novo, run 4 da 3ª rodada):
  `0xad298d3f`, `0x33c7358c`, `0x593e8644` — não estão na tabela pública
  `nvapi_interface.h`; dxvk-nvapi também os registra como "Unknown
  function ID". **4ª rodada — papel delimitado, nomes seguem privados:**
  `0xad298d3f` = inicializador alternativo (arg 1) só no caminho morto
  (nenhum chamador usa modo 1); `0x33c7358c`/`0x593e8644` = hooks
  pré/pós-chamada (tracing) em volta de TODA chamada NvAPI —
  `hook1(funcId, &slot8bytes)`, `hook2(funcId, &slot, status)`; só são
  mantidos se ambos resolverem (objdump-verificado). **IDs NvAPI não são
  deriváveis do nome** (17 variantes de hash, 0 acertos) — brute-force
  por nome é beco sem saída.
- Nome da função que chama `isTensorCoreGPU()` em 0x1000b6df (2º local de
  chamada, run 4 da 3ª rodada). **RESOLVIDO na 4ª rodada:
  `CMaxineThinClientExtSite::CheckConstraint`** — avaliador genérico com
  6 constraints, incluindo a nova `RTXVoiceRemovalCheck`. **5ª rodada:
  as 6 funções internas descompiladas e o sentido do código 7 fechado**
  ("arquitetura de GPU incompatível"); `FUN_100148d0` =
  `IsRTXVoiceAppInstalled` (retorna 1 se instalado; a constraint passa
  quando retorna 0 — confirmado).
- `NvBroadcastContainer` (novo, 4ª rodada): referenciado no `.nvi` e no
  ThinClientExt, mas não existe no pacote — resto de arquitetura antiga,
  baixa prioridade. DESCONHECIDO.
- Conteúdo do slot de 8 bytes dos hooks NvAPI (novo, 4ª rodada):
  DESCONHECIDO — só observável rodando (sem RTX não dá).

## 8. Metodologia usada para inspecionar

- Craft Anything (storytold/craft-anything, Apache-2.0, ~48 mil estrelas):
  Study → Build → Check → Ready, modos Clean room / Deep, 320 ferramentas,
  evidência com confiança/cobertura/limitações, "checked, not guessed".
- Decisão registrada: NÃO clonar/compilar o `craft-anything-cli` aqui
  (sem toolchain Rust, build grande, pouca RAM livre — travaria o trabalho).
  Usar o checklist dele com ferramentas simples (file, strings, PE, listagem 7z).
- Ferramentas clássicas: Ghidra / radare2 / Rizin + Cutter, quando necessário,
  para análise estrutural.

## 9. Regras — o que pode e o que não pode

- Pode: baixar só do site oficial, inspecionar por metadados, pesquisar fontes
  públicas, aprender o pipeline e aplicar as IDEIAS ao nosso projeto.
- Não pode: extrair, copiar, reutilizar ou reconstruir o modelo proprietário
  Maxine, quebrar licença ou proteção, burlar verificação de GPU, baixar
  modelos por OTA, instalar/rodar o Broadcast aqui.
- Tudo que for encontrado vai para ESTE arquivo, com fonte e data, para
  consultar direto — sem ficar preso só na memória.

## 10. O programa parte por parte — o que é, como funciona, com que dados

Cada parte com a origem marcada: **[EXE]** = extraído do executável,
**[NET]** = complemento da internet, **DESCONHECIDO** = sem fonte.

### 10.1 Captura
- **[EXE]** O núcleo importa `MFPlat.dll`/`MFReadWrite.dll` (Media
  Foundation do Windows) e `d3d11.dll` (`D3D11CreateDevice`) — captura e
  apresentação por Direct3D/Media Foundation. `nvcuvid.dll` (decodificação
  por hardware) e `nvEncodeAPI64.dll` (NVENC) para vídeo.
- **[NET]** Até 1920×1080 @ 30 fps (docs NIM / blog). Formato interno de
  imagem: `NvCVImage` com `PixelFormat`/`ComponentType` (exports do Core).
- **DESCONHECIDO:** resolução exata de captura do Eye Contact em cada modo
  (não está no instalador; a rede chega por OTA).

### 10.2 Detecção do rosto
- **[EXE]** Classe `NvMaxineFaceDetect` e `NvMaxineFaceTrack` (OTA utility).
  Feature `nvbcast_ar_fd_v0_8` no manifesto OTA.
- **[NET]** 1 rosto, o maior, depois rastreado (blog técnico).
- **DESCONHECIDO:** modelo/detector exato (não está no instalador).

### 10.3 Landmarks
- **[NET]** 68 ou 126 pontos 2D, cada um com confiança (docs Maxine) — são as duas variantes válidas do SDK.
- **[EXE, 3ª rodada]** O cliente escolhe o número: parâmetro
  `NvAR_Parameter_Config_Landmarks_Size` (campo 0x2b da struct do efeito),
  ajustado no setup do GazeWarp (`FUN_1801672a0`) — 68 ou 126.
- **[EXE, Rodada 43 — RESOLVIDO, C301]** O Broadcast 2.3.0 usa **68**: o literal `0x44` está cravado no ctor embutido do GazeWarp, na fábrica `13bbc0` (`movl $0x44,0x158(%rbx)`); o 126 não tem nenhum caminho no cliente (itens 802–816). O modelo de landmarks não está no instalador.

### 10.4 Pose da cabeça
- **[NET]** 6DOF (quaternion + translação), usada para normalizar o rosto
  (blog técnico).
- **DESCONHECIDO:** como é calculada exatamente (não está no instalador).

### 10.5 Recorte (eye patch)
- **[NET]** Um recorte único de **256×64 px com os dois olhos**, do quadro
  normalizado pela pose (blog técnico).
- **[EXE]** Indireto: o efeito se chama `GazeRedirection`, classe
  `NvMaxineGazeWarp`, pacote OTA `nvbcast_ar_gw_v0_8` ("gaze warp").
- **DESCONHECIDO:** a posição exata do recorte em pixels e a fórmula de
  normalização (não estão no instalador).

### 10.6 Rede (o modelo)
- **[EXE]** Nome interno: `GazeRedirection` / `NvMaxineGazeWarp` / `Face
  Gaze Warp Models`. Parâmetros do SDK: `NvAR_Parameter_Config_EyeSizeSensitivity`,
  `NvAR_Parameter_Output_GazeDirection`,
  `NvAR_Parameter_Output_OutputGazeVector`. "Error setting CUDA graph for
  gazewarp" — usa CUDA graph. Formato: TensorRT (erros *"TensorRT context"*,
  *"TensorRT enqueue failed"*; `onnx` 0× nas strings).
- **[EXE, 2ª rodada]** A função de setup (Core 0x180167c00) ajusta os
  parâmetros **por nome (string)** via setter genérico do SDK, nesta ordem:
  `NvAR_Parameter_Config_Landmarks_Size` (número de pontos de landmarks —
  68 no cliente; 126 é variante do SDK sem caminho no cliente, C301), `NvAR_Parameter_Config_EyeSizeSensitivity`,
  `NvAR_Parameter_Config_EnableLookAway`, `UseCudaGraph`, e as saídas de
  vetor de olhar. Região 0x180169400 é o caminho de recarga do efeito.
  Nenhuma checagem de faixa (2–6) do EyeSizeSensitivity no cliente.
- **[EXE, 3ª rodada]** Função real descompilada com o Ghidra:
  `FUN_1801672a0` @ 0x1801672a0. Ordem exata completa: (1)
  `NvAR_Parameter_Config_ModelDir` (diretório dos modelos, vindo por OTA)
  — **primeiro passo, novo**; (2) criar `GazeRedirection`; (3)
  `NvAR_Parameter_Config_CUDAStream`; (4) `NvAR_Parameter_Config_UseCudaGraph`
  = **0 (CUDA graphs desligados explicitamente no cliente)** — novo; (5)
  `Landmarks_Size`, `EyeSizeSensitivity`, `EnableLookAway`; (6) carregar o
  efeito; (7) saídas `OutputGazeVector` (2 floats),
  **`OutputHeadTranslation` (3 floats) — novo: o cliente lê a translação
  da cabeça**, `OutputGazeDirection` (3 floats, 12 bytes, zero). Erro
  próprio para cada passo ("Error setting Model Dir", "Error creating Gaze
  Redirection effect", "Error setting CUDA stream", "Error setting CUDA
  graph for gazewarp:", "Error setting number of landmark points", "Error
  setting eye size sensitivity", "Error setting look away", "Error loading
  Gaze Redirection effect", "Error setting output gaze vector", "Error
  setting output head translation", "Error setting output gaze direction").
- **[EXE, 4ª rodada] Run por quadro descompilado (Ghidra,
  `FUN_180168a60` @ 0x180168a60, 811 linhas):** handle +0x150, origem
  +0x50, destino +0x58; seta `NvAR_Parameter_Input_Image` /
  `Output_Image` (flag 0x40), `Input_Width` / `Input_Height` (da struct
  da imagem); mutex global com `WaitForSingleObject(mutex, 5000)`; se a
  flag suja (+0x1ac) está ligada, seta `EyeSizeSensitivity` (+0x1a8) e
  **recarrega o efeito** — mudar a sensibilidade não é ao vivo; Run =
  `FUN_1801551f0`; erros com a tag [GazeRedirection] e o erro de
  digitação "occured" no binário. **Fábrica de efeitos**
  (`FUN_18013bbc0` @ 0x18013bbc0, 279 linhas): cria o wrapper pelo nome
  (12 nomes; mutex próprio +0x26, vftable própria). **Criação preguiçosa**
  (`FUN_180166f00` @ 0x180166f00): só cria o efeito na primeira vez
  (`FUN_180154e10("GazeRedirection")`). **Roteador de parâmetro**
  (`FUN_180144d80` @ 0x180144d80): por nome de efeito, chama o método
  virtual +0x10; desconhecido → -12. **Executor do pipeline**
  (`FUN_18014d110` @ 0x18014d110, 557 linhas): percorre os efeitos
  habilitados por quadro (resize → face track → green screen/denoise →
  gaze → relight → blur; "AIGS mask is invalid"). **Mapa OTA**
  (`FUN_180130ad0` @ 0x180130ad0, 641 linhas): 5 pacotes pedidos por
  nome, `nvbcast_ar_gw` → "Face Gaze Warp Models" (+0x724),
  `nvbcast_vfx_rl` → "Studio lighting models" (+0x828).
  `FUN_180143190` — **RESOLVIDO na rodada 5: montador da cadeia de
  efeitos** (tipo → efeito; gaze logo depois do denoise, antes do fundo
  e da luz). **Thunks NvAR identificados na rodada 5 (GetProcAddress):
  `NvAR_SetObject` / `NvAR_SetS32` / `NvAR_SetU32` / `NvAR_Load` /
  `NvAR_Run`, carregados de `nvARPose.dll` (OTA) — SDK dinâmico, NÃO
  estático (correção da rodada 4).** Detalhe em
  `INSPECAO_BROADCAST_RODADA4.md` §3.11–3.12 e `INSPECAO_BROADCAST_RODADA5.md` §3.2–3.7.
- **[NET]** Encoder-decoder desembaraçado que **regenera o patch inteiro**.
  Treino: ~4 milhões de imagens, 25% sintéticas. Latência < 5 ms com
  TensorRT. Análogo público: STED-gaze (ver §7 item 3).
- **DESCONHECIDO:** arquitetura exata, camadas, tamanho dos pesos.

### 10.7 Controles
- **[EXE]** `eye_contact` é **só liga/desliga, sem parâmetro de força**
  (`effects.md` da Skill). `EyeSizeSensitivity` 2–6 (padrão 3) — parâmetro
  do SDK (strings do Core). Look-away é config de **servidor**
  (`video_override_server_lookaway_config`, `video_max_look_away_offset`,
  `video_min_look_away_interval`, `video_look_away_interval_range`).
  Checkbox "natural gaze" (`default_value_natural_gaze` →
  `eyeContact > value > checkbox`).
- **[EXE, 2ª rodada] Latência medida pelo próprio programa:** o Broadcast
  mede a latência média dos quadros e avisa (evento 25) quando ela passa
  de **110% do orçamento de quadro** — constantes 1000.0 e 1.1 no binário
  (a 30 fps: 36,67 ms), com cooldown de ~120 s entre avisos (inferido).
  Ver §3.4. **Modelo para o nosso projeto:** nosso v0.3.1 já troca
  sozinho para Geometric quando lento — vale um aviso equivalente de
  "latência alta" no mesmo limiar.
- **[EXE, 3ª rodada] Latência confirmada por descompilação (Ghidra,
  `FUN_1801286a0` @ 0x1801286a0):** janela deslizante (ring buffer + soma
  acumulada), média = soma / tamanho da janela; evento nomeado
  `video-effects-quality-drop-lowend-GPU`; callback código 0x19 = 25;
  **cooldown > 120 s confirmado** (relógio em nanossegundos:
  `(agora - último) / 60.000.000.000 > 1`). Log exato: "Sending high effect
  latency notification (VIDEO, event 25) | average frame latency = X ms
  exceeds threshold Y ms (frame budget Z ms + 10%) | fps = W, window = N
  frames, frame = M".
- **[NET]** Cone ~20°, olhar 20°/30° (low/high), cabeça pitch 15°/25° e
  yaw 25°/30°, com **transição linear entre Low e High** (abaixo do Low
  redireciona sempre; acima do High não redireciona). Piscada/oclusão
  via `DetectClosure` — **4ª rodada:** flag, padrão **On** no AR SDK
  (padrão 0 no NIM 1.0.0); o cliente nunca ajusta → ligada no Broadcast.
  `EyeSizeSensitivity` 2–6 padrão 3 no NIM; **2–5 no AR SDK latest**
  (divergência entre docs). Parâmetros novos do AR SDK latest que o
  cliente não usa: `MultiPerson` (até 8 faces), `GazeRedirect`
  (estimation-only), `UseCudaGraph` (só Windows on Arm / RTX Spark),
  `ModelCacheDir`/`ModelCacheMode` (só Windows on Arm), landmarks `Mode`
  0 Performance / 1 Quality.
- **Resolvido na 4ª rodada:** como o reflexo é tratado (não há tratamento
  dedicado — óculos = fator latente; reflexo forte degrada o efeito) e
  o controle de oclusão (flag `DetectClosure`, ligada por padrão).

### 10.8 Blending
- **[EXE]** Kernels CUDA de compositing embutidos na OTA utility:
  `compositeGPU_kernel`, `blendSingleLayerGPU_*`,
  `compositeOverZeroGPU_kernel`, `compositeOverConstantGPU_kernel`.
  OpenCV só com 11 funções (`imread`, `flip`, `resize`, `cvtColor`,
  `putText`...) — o blending pesado é CUDA, não OpenCV.
- **DESCONHECIDO:** a fórmula exata de blending do patch de volta
  (transformação inversa) — não está no instalador.

### 10.9 Saída
- **[EXE]** Saída pela câmera virtual própria (filtro DirectShow, §10.10).
  Strings: `degree rotation but no effects are applied; leaving frames as
  stored` (quando nenhum efeito está ativo, o quadro passa intacto).
- **[NET]** A câmera virtual aparece no Zoom/Meet/Teams/OBS como webcam.

### 10.10 Câmera virtual
- **[EXE]** `NvVirtualCameraFilter_x64.dll` (563.312 bytes) e versão x86
  (449.136 bytes). Classes `RTXVirtualCamera` / `RTXVirtualCameraStream`.
  Exports COM padrão (`DllGetClassObject`, `DllRegisterServer`...).
  **Sem verificação de GPU.** Flip/rotação via WindowsCodecs (EXIF JPEG).
- **[EXE, 3ª rodada]** Imagem placeholder
  `maxine-camera-output-unavailable.png` (1.554.279 bytes) em
  `NvMaxineClient/nv/`. Instalador (`.nvi`): título "Camera (NVIDIA
  Broadcast)", instala em `%ProgramFiles%\NVIDIA Broadcast\NvVirtualCamera`,
  settings em `%CommonAppData%\NVIDIA\NVIDIAMaxineClient\Settings\NvMaxineVirtualCamera`,
  `StateTransitionMaxTime` 30000 ms, depende de MSVCRuntime2019 (depois) e
  NvModels (antes), mata `NVIDIA Broadcast UI.exe` na instalação.
- Peça pequena e separada — desenho que copiamos com o OBS Virtual Camera.

### 10.11 UI
- **[EXE]** Electron/React: `NVIDIA Broadcast.exe` 201 MB +
  `app.asar` 104 MB (17.860 arquivos; `build/` 59 arquivos é o app;
  resto é `node_modules/`). Bundle principal
  `build/static/js/main.9a096b52.js` (6.632.460 bytes) cita `eye_contact`
  **1 vez** (tabela de localização). Gateway MCP legível, 0 menções ao
  olho — ids de efeito dinâmicos. `main.js` e `nbx-gateway.js` ofuscados
  (array de strings com rotação).
- **Conclusão:** a UI só liga/desliga o efeito por id; a inteligência não
  está na UI.

### 10.12 Instalador
- **[EXE]** 7-Zip SFX (casquinha PE32 ~1 MB), extrai para
  `%temp%\NVIDIAMaxineClient` e roda `setup.exe`. 283 entradas (265 arquivos + 18 diretórios) /
  733.905.263 bytes. Checagens críticas no `.nvi` (§6). OpenCV 4.10
  inteiro (72 MB). Config fora do código (`.bin`/JSONs).
- **[EXE, 3ª rodada]** 5 pacotes: `MSVCRuntime2019` (oculto, `no-arp`),
  `NvModels` ("OTA Dependencies"), `NvVirtualCamera`, `NvMaxineClient`,
  `BroadcastVoice.Driver` v1.0.1.42 (`hasDriver=true`, timestamp 2025-05-19
  — componente mais novo). Cliente `requires NvModels` + `requires
  NvVirtualCamera`; na desinstalação remove `BroadcastVoice.Driver` e
  `NvBroadcastContainer`. Fases: `RunTimeConfig`, `SetInstallDirPermissions`,
  `runWarmBoot` (roda o OTA utility na instalação, `onError="ignore"`),
  `LaunchApp`/`LaunchAppSilent` após fechar o instalador, kill via
  `taskkill.exe`. Modelos `.nvi`: `skipotadownload=true`, ação
  `InstallOTADependencies`, `sizeKB="1500000"` (~1,5 GB de orçamento
  declarado). Timestamps `.nvi` são do template (2022-08-22/23), exceto
  VAD (2025-05-19). **O instalador escreve `127.0.0.1
  maxine-plugin-extensions.nvidia.com` no hosts do Windows** (ver §3.6 e
  §6, camada 2).
- SHA256 do exe: `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`.

### 10.13 OTA
- **[EXE]** Manifesto `FeatureVersionList.txt` (9 pacotes v0.8.0, incl.
  `nvbcast_ar_gw_v0_8`). Utilitário `NvBroadcastInstallerOTAUtility.exe`
  (flags `--install/--offline/--uninstall/--retries/--filepath/--getfeaturecount`).
  Download condicionado à GPU (*"Downloading models for GPU index = "*).
  Metadados: `https://ota.nvidia.com/release/available?product=rtxb&channel=OFFICIAL&version=$installed&cpuArchType=$arch`;
  downloads em `ota-downloads.nvidia.com` (SHA-512 + Authenticode).
  Telemetria: `https://activation.gfe.nvidia.com`.
- **DESCONHECIDO:** URL exata de download dos modelos; por que
  `nvbcast_vfx_rl` está nos binários mas não no manifesto.

### 10.14 Skill / MCP
- **[EXE]** Skill oficial dentro do instalador
  (`skills/nvidia-broadcast/SKILL.md`, 41.930 bytes, CC-BY-4.0 AND
  Apache-2.0, autor "NVIDIA Broadcast Team
  <broadcast-skills-dev@nvidia.com>", versão 1.0.0, + `evals.json`,
  `BENCHMARK.md`, docs `effects.md`, `file-processing.md`,
  `installation.md`, `troubleshooting.md`, `mcp-tool-contract.md`,
  `skill-card.md`, `skill.oms.sig`, `launch_broadcast.ps1`,
  `config/skillspector-baseline.yaml`).
  `NvBroadcastMCP.exe` (828 KB) — ponte stdio → HTTP. Gateway em
  `http://127.0.0.1:<porta>/gateway`, portas 18100–18109 (padrão 18100),
  config `%APPDATA%\nvidia-broadcast\gateway.json` (base64),
  endpoint `/mcp-info`, `gateway-user-config.json`, verificação de
  assinatura do bridge. **Só existe na 2.3.x.**
- Ferramentas MCP (contrato da Skill, 10 de agente): `get_broadcast_state`,
  `set_effects`, `describe_effects`, `submit_file_processing`,
  `get_file_processing_jobs`, `wait_for_processing_update`,
  `control_file_processing_jobs`, `list_devices`, `set_active_device`,
  `set_camera_resolution`.
- **[EXE, 3ª rodada] 12 ferramentas no gateway extraído do `app.asar` —
  as 10 de agente + 2 do Stream Deck** (`get_effect_status`,
  `toggle_effect`, `tier: STREAM_DECK`, não de agente — é por isso que o
  contrato da Skill lista só 10). **O `NvBroadcastMCP.exe` não contém
  nenhum nome de ferramenta** nas strings — só ponte stdio→HTTP; os nomes
  vivem no gateway Electron. Enums (`constants.js`): `MCP_ERROR_REASON`
  (17: `LEGACY_SECURITY_REJECTION`, `UNSUPPORTED_VERSION`,
  `INVALID_PARAMS`, `INTERNAL_ERROR`, `PARSE_ERROR`,
  `REQUEST_CANCELLED`, `FILE_INVALID_INPUT`, `FILE_PATH_NOT_FOUND`,
  `FILE_EFFECT_UNSUPPORTED`, `FILE_JOB_NOT_FOUND`,
  `FILE_PROCESSOR_NOT_READY`, `RATE_LIMITED`, `TOO_MANY_INFLIGHT`,
  `DEVICE_NOT_SELECTED`, `PAYLOAD_TOO_LARGE`, `UNSUPPORTED_MEDIA_TYPE`,
  `UNKNOWN`); `MCP_WARNING_REASON` (`DEVICE_NOT_SELECTED`,
  `EFFECT_INCOMPATIBLE`, `EFFECT_SKIPPED`, `FRAME_RATE_FALLBACK`);
  `MCP_TELEMETRY_STATUS` (`SUCCESS`, `PARTIAL_SUCCESS`, `FAILED`,
  `CANCELLED`, `TIMEOUT`, `REJECTED`, `RATE_LIMITED`); `MCP_TRANSPORT`
  (`modern`, `legacy`, `legacy-stateless`); `GATEWAY_TELEMETRY_LIMITS`
  (`McpMetadataBytes` 1024, `RequestNameBytes` 96, `RequestParamsBytes`
  4096, `ResponseDetailsBytes` 8192, `TelemetryQueueEntries` 256,
  `ClientNameCharacters` 128); `GATEWAY_TELEMETRY_DETAIL_VERSION = 1`.
  **`/mcp-info`:** página HTML (`infoPage.js`, CSP estrita
  `default-src 'none'`, `frame-ancestors 'none'`), mostra porta, versão do
  app e o JSON de config MCP. Telemetria do gateway:
  `gateway/telemetry.js` (40.504 bytes) + `requestTelemetry.js`.
- Erros: `-33102`/`-33103` (rate limit), `-33201`
  (`device_not_selected`), `requiresUserInput` com `frameRateOptions`.
- **[EXE, 3ª rodada] Skill — docs lidos por completo (15 arquivos):**
  `effects.md` (10 efeitos de câmera, 3 de microfone, 2 de alto-falante;
  `eye_contact` só liga/desliga; VSR borda curta ≤2160, máx 4096/dimensão;
  frame gen multiplier 2|4, model performance|balanced|quality;
  incompatibilidades: background_replace vs background_blur, noise_removal
  vs studio_voice por ordem); `file-processing.md` (1–32 efeitos,
  batch/cursor, status queued/in_progress/completed/failed/cancelled/
  mixed/paused_by_user, speaker rejeitado, `.mp3`+áudio → `.m4a`, sem
  sobrescrever input); `connection.md` (gateway sem credencial —
  **superfície não autenticada em loopback**, qualquer processo local tem
  o mesmo acesso; WSL NAT não alcança loopback, mirrored sim;
  `--launch-hidden`; erros -33102/-33103); `installation.md` (só com
  consentimento explícito; metadados
  `https://ota.nvidia.com/release/available?product=rtxb&channel=OFFICIAL&version=$installed&cpuArchType=$arch`;
  instalador em `ota-downloads.nvidia.com` com SHA-512 + Authenticode;
  build 2.2.x não tem gateway; arquitetura lida do registro, não do
  processo); `troubleshooting.md`; `mcp-tool-contract.md` (revisado
  2026-08-14: 10 ferramentas extended-tier, códigos -32602/-32603/
  -33102/-33103/-33201, `restore_previous_live`); `BENCHMARK.md`
  (avaliação 2026-10-02, evaluator 1.5.6, Claude Code Opus 4.8 + Codex
  GPT-5.5, 22 tarefas, overall 77,9%/74,1%, segurança 100%, correctness
  29,1%→53,6% / 30,0%→49,1%); `evals.json`;
  `launch_broadcast.ps1` (Apache-2.0, copyright 2026,
  `Start-Process... NVIDIA Broadcast.exe --launch-hidden -WindowStyle
  Hidden`).

### 10.15 Fundo virtual
- **[EXE]** Efeitos (Skill `effects.md`): `background_blur` (desfoque),
  `background_replace` (trocar por imagem), `background_remove` (remover).
  Incompatibilidade: `background_replace` vs `background_blur` não podem
  ficar juntos. Feature OTA `nvbcast_vfx_gs_v0_8` (segmentação de fundo).
  Classes no OTA utility: `NvMaxineBlur`, `NvMaxineTransfer`.
- **[EXE, 3ª rodada]** No `BackendComm.node`: descritores `bgEffect`,
  `bgFilePath` (File Processor). No `super_config_helper.json`:
  `backgroundblur.enabled` nos defaults.
- **DESCONHECIDO:** modelo de segmentação exato (não está no instalador).

### 10.16 Áudio / voz
- **[EXE]** Efeitos de microfone (Skill): `noise_removal` (redução de
  ruído), `room_echo_removal` (eco), `studio_voice` (voz de estúdio, perfis
  `default`/`bright`/`full`/`warm` no enum anunciado — mas o binário lista
  7 nomes: `default, bright, colored, flat, full, thin, warm`). Efeitos de
  alto-falante: `speaker_noise_removal`, `speaker_echo_removal`.
  Incompatibilidade por ordem: `noise_removal` vs `studio_voice`.
  Features OTA: `nvbcast_afx_bnr_v0_8`, `nvbcast_afx_rec_v0_8`,
  `nvbcast_afx_bnrrec_v0_8`, `nvbcast_afx_stdvoice_v0_8`.
  Classes: `NvMaxineDenoising`.
- **[EXE, 3ª rodada] Driver de voz virtual (`NvMaxineVAD`):** `.inf`
  completo — `DriverVer = 08/06/2026, 1.1.0.1` (diverge do `.nvi`
  1.0.1.42), classe `MEDIA`, `ClassGUID
  {4d36e96c-e325-11ce-bfc1-08002be10318}`, `PnpLockdown=1`. O dispositivo se
  apresenta como **USB falso** `USB\VID_0956&PID_9001`, FriendlyName
  **"RTX-Audio Point"**, nomes KS `RTXWave13` / `RTXTopo13`, interfaces
  `KSCATEGORY_AUDIO` + `RENDER` + `CAPTURE` + Topology — microfone **e**
  alto-falante virtuais. Serviço kernel manual,
  `%10%\system32\drivers\nvrtxvad64v.sys`. Arquivos: `nvrtxvad64v.sys`
  (62.696), `nvrtxvad32v.sys` (54.504), `nvrtxaudcap64v.dll` (179.312),
  `nvrtxaudcap32v.dll` (156.272), `nvrtxvad.cat` (11.767). O driver só
  instala se o pacote do app for selecionado e a versão instalada for
  menor que a selecionada (strings do ThinClientExt: "As Maxine appliation
  package is skipped..." — typo original "appliation").
- **[EXE, 3ª rodada]** Arquitetura de áudio: thin client → servidor Maxine
  por UDP, **Opus/SRTP** (`udp_in_opussrtp_udp_out_opussrtp_mic.json`,
  `sample_rate_hz`, `jitter_buffer_latency_ms`,
  `input_audio_encoder_bitrate`). File Processor: `bnrStrength`,
  `recStrength`, `studioVoiceMicProfile`.
- **DESCONHECIDO:** modelos de áudio exatos (não estão no instalador).

### 10.17 Enquadramento (auto frame)
- **[EXE]** Efeito `auto_frame` (Skill `effects.md`): enquadramento
  automático com `zoomPercent` e `faceTracking`. Classes:
  `NvMaxineFaceDetect`, `NvMaxineFaceTrack`. Feature OTA
  `nvbcast_ar_fd_v0_8`.
- **[EXE, 3ª rodada]** File Processor: `autoFrame`, `zoomPercent`,
  `faceTracking`. No `super_config_helper.json`: chaves de vídeo
  (`encoder_bitrate`, `vbv_buffer_size`, `quality_vs_speed`,
  `output_corrupt_frames`).
- **DESCONHECIDO:** limites de zoom e suavização exatos (não estão no
  instalador).

### 10.18 Luz virtual (relighting)
- **[EXE]** Efeito `virtual_key_light` (Skill): "Relights you as if you
  had a virtual key light". Feature OTA `nvbcast_vfx_lld_v0_8` + pacote
  `nvbcast_vfx_rl` ("Studio lighting models", nos binários mas fora do
  manifesto — motivo DESCONHECIDO, 3 hipóteses em §3.4). Classe:
  `NvMaxineStudioRelighting`. Parâmetros: `selectedHDRIFile`,
  `useHDRIasBG`, `specular_strength`, `vertical_fov`, `rotationAngle`,
  `intensity`, `faceTracking`. `specular` no Core é daqui (1 ocorrência),
  não do olho.
- **[EXE, 3ª rodada] 5 arquivos HDRI no instalador:**
  `NvMaxineClient/nv/vkl_cool_01.hdr`, `vkl_cool_02.hdr`, `vkl_mid.hdr`,
  `vkl_warm_01.hdr`, `vkl_warm_02.hdr` — Radiance HDR 2048×1024,
  8.388.673 bytes cada, md5 diferentes (cool_01
  `2eb6c3aa3086485dfd66d3b5a4d9c46f`, cool_02
  `652eeef78e5ac92739d4e854abaaf970`, mid
  `ae200115bb6e4602a1f44636fb27cf4f`, warm_01
  `9c481e350f0a743b2f7bfe6973fa8bc4`, warm_02
  `f3056357539aa9616092ed414297a048`). São os 5 presets de luz.
  File Processor: `relight`, `hdriFilePath`, `verticalFov`,
  `specularStrength`.
- **DESCONHECIDO:** por que `nvbcast_vfx_rl` falta no manifesto; modelo de
  relighting exato.

### 10.19 Processamento de arquivos (File Processor)
- **[EXE]** Processa vídeo/áudio gravado com os mesmos efeitos (sem câmera
  ao vivo). Entradas `.mp4`/`.m4a`/`.mp3`/`.wav`, 1–32 efeitos únicos,
  efeitos de speaker rejeitados, extensão de saída derivada da entrada,
  sem sobrescrever o input. Status: queued/in_progress/completed/failed/
  cancelled/mixed/paused_by_user. `.mp3`+áudio → `.m4a`.
- **[EXE, 3ª rodada]** Efeitos do File Processor (descritores no
  `BackendComm.node`): `bgEffect`, `bgFilePath`, `autoFrame`,
  `zoomPercent`, `faceTracking`, `relight`, `hdriFilePath`, `verticalFov`,
  `specularStrength`, `qualityMode`, `outputWidth`, `outputHeight`,
  `frameGen`, `multiplier`, `studioVoiceMicProfile`, `bnrStrength`,
  `recStrength` — **`eyeContact` NÃO está na lista** (Eye Contact não
  existe no File Processor 2.3.0 — §7 item 7, resolvido).
- **DESCONHECIDO:** limites de duração/tamanho de arquivo (não estão no
  instalador).

### 10.20 Telemetria
- **[EXE]** `NvTelemetry64.dll` (8.169.072 bytes, 31 exports): cliente de
  telemetria completo (sockets, LDAP, certificados). O Core **não a importa
  diretamente** — carregamento provavelmente dinâmico (não provado).
  `telemetry_config.json` (463 bytes): logLevel 3, `eventsUrl`
  "!localized", `activationUrl` https://activation.gfe.nvidia.com,
  destino acl SYSTEM_WIDE nome "maxine", workingDirectory
  `<RoamingAppData>/nvidia-broadcast/telemetry/`, logFilePath
  `<ProgramData>/NVIDIA Corporation/NVIDIA Broadcast/logs/NvTelemetry.log`,
  productVersion 2.3.0.71988672.
- **[EXE, 3ª rodada]** A única URL nvidia.com no Core é de telemetria:
  `https://localized-config-api.gx.nvidia.com/v1?product=Maxine&project=Localized-Config-Maxine`
  (1 ocorrência; contexto: "Entered Update Telemetry Endpoint" /
  "Retrieving telemetry endpoints" / "Error in telemetry endpoints curl
  call:") — explica `"eventsUrl": "!localized"`. O Core também valida o
  driver na telemetria ("Init telemetry graphic driver validation failed |
  Not Tensorcore GPU."). Telemetria do gateway MCP: `gateway/telemetry.js`
  (40.504 bytes) + `requestTelemetry.js`, com limites
  (`McpMetadataBytes` 1024, `RequestNameBytes` 96, `RequestParamsBytes`
  4096, `ResponseDetailsBytes` 8192, `TelemetryQueueEntries` 256,
  `ClientNameCharacters` 128) e `GATEWAY_TELEMETRY_DETAIL_VERSION = 1`.
- **DESCONHECIDO:** o que exatamente é enviado por evento (o conteúdo dos
  payloads não está no instalador).

### 10.21 Dispositivos, resolução e áreas novas (Stream Deck, S2S, LivePortrait)
- **[EXE]** Ferramentas MCP de dispositivos: `list_devices`,
  `set_active_device`, `set_camera_resolution`. Config do gateway:
  `%APPDATA%/nvidia-broadcast/gateway.json` (base64 `{port}`).
- **[EXE, 3ª rodada] Stream Deck:** 2 ferramentas MCP (`get_effect_status`,
  `toggle_effect`, `tier: STREAM_DECK`), integração Elgato
  (`GATEWAY_CLIENT_TYPE.StreamDeck`, `getEffectStatus(device)`,
  `hasSelectedDevice(device)`, `toggle(device, accessLevel)`, tipos
  `Camera`/`Mic`/`Spkr`).
- **[EXE, 3ª rodada] S2S (tradução fala-a-fala):** `mai_client_config_mic.json`
  e `audio_interpreter_client_config_mic.json` — `ptt_audio_config`
  (`feed_untranslated_audio_to_mic`, `feed_translated_audio_to_speaker`,
  `max_duration_seconds`), `inputlang`/`outputlang`/`voice`,
  `video_picture_in_picture_config`.
- **[EXE, 3ª rodada] LivePortrait:** `liveportrait_client_config.json`
  (`lp_mode`, `aux_img_encoder_bitrate`); defaults
  `livePortrait.enabled` + `value.image`; flags `lp_show_*`
  (filebrowser, camera_snaps, prebaked_avatar, videoframe_select,
  webcam_frame_select_option); `avatar_profile.dll` / "Loading avatar
  profile", `baked-avatar-image`, `isAIGeneratedImage`, `3dvcMagicMirror`.
- **[EXE, 3ª rodada] Vídeo (RTX Video):** VSR (borda curta ≤2160, máx
  4096/dimensão), frame generation (multiplier 2|4, model
  performance|balanced|quality). Classes: `NvMaxineSuperResolution`,
  `NvMaxineFrameGeneration`, `NvMaxineUpscaler`, `NvMaxineVignette`,
  `NvMaxineResize`, `NvMaxineAIGS`, `NvMaxineTransfer`.
- **[EXE, 3ª rodada] Auth OAuth2** (`auth_override.json`):
  `auth_endpoint`, `token_endpoint`, `kas_endpoint`, `client_id`,
  `response_type`, `scope`, `redirect_url` (server + port1/2/3),
  `client_secret`, `grant_type`, `enable_authz`.
- **[EXE, 3ª rodada] Modos de preview:** `NvMxnClt_SplitScreen`,
  `NvMxnClt_Passthrough`. Outros: `text_prompt`,
  `enable_secure_avatar_loading`, `av_stream_dump_config` (dump de streams
  para depuração: `enabled`, `dump_directory`), `auto_launch_on_reboot`.
- **DESCONHECIDO:** comportamento em execução de S2S/LivePortrait/VSR
  (não dá para rodar sem RTX).

### 10.22 O pensamento do programador — o núcleo da instalação [EXE]

Reforço do Tonny (2026-12-04 06:34): registrar o pensamento de quem
programou — é a base da base. Ele colocou um bloqueio sim/não na
instalação (tem placa? sim → instala, não → trava), e depois da
checagem vem o caminho e a ordem — quais programas ele checa, em que
ordem, o que instala primeiro, o que gera depois. Se entender o
caminho, entende a tecnologia, porque entende o pensamento de quem
programou. Tudo abaixo é extraído dos arquivos (`.nvi`, `setup.cfg`,
binário descompilado nas rodadas 3–6) — não é palpite. O caminho
completo, passo a passo, está no §3.9 desta seção e em
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA6.md` §3.7–§3.8.

**1. O padrão mental: tudo é um portão sim/não, com mensagem própria.**
O programador não escreveu "se der errado, pare". Ele escreveu uma
árvore de decisões em que **cada portão tem um nome, uma pergunta
sim/não, um nível (error / critical / wait / retry / warn) e um texto
de erro próprio, traduzido em mais de 30 idiomas.** Exemplos literais:
`NvBroadcastMinDrvCheck` → "NVIDIA Broadcast requires an NVIDIA
display driver version 572.61 or later. Please install the driver and
try again." (critical); `NvBroadcastSupportedGPUCheck` → "NVIDIA
Broadcast does not support your current GPU. An NVIDIA RTX-enabled GPU
is required." (critical); `NvBroadcastInstallerArchCheck` → "This
installer is not compatible with your system's architecture."
(critical); `CheckIfNotADowngrade` → "NotAnUpgradeMessage" (critical);
`os min="10.0"` → "MinWin10OSRequiredMessage" (critical); `diskSpace2`
→ retry (não trava de primeira: tenta de novo);
`DependentAppsConstraint` → warn (só avisa para fechar Teams, OBS,
Zoom etc. — não bloqueia); `CheckSelfRunConstraint` → retry (fecha o
app e tenta de novo). Ou seja: **o instalador falha cedo, falha com um
motivo exato e traduzido, e distingue o que é erro fatal do que é aviso
ou nova tentativa.** É o mesmo estilo dentro do Core: cada passo do
setup do GazeWarp tem seu próprio log de erro ("Error setting Model
Dir", "Error creating Gaze Redirection effect", "Error setting CUDA
stream"...), e o reconcile tem 3 modos nomeados com um log que diz o
modo (`fresh` / `incremental` / `resolution-retarget`).

**2. A ordem dos portões (o caminho da decisão).** A trava da placa
NÃO é o primeiro portão — é um portão no meio do caminho:
1. **Ambiente** (`setup.cfg`, antes de qualquer arquivo): tem pacote?
   Falta pacote obrigatório? Falta arquivo? Outro instalador rodando?
   Precisa reiniciar? Pacote corrompido? Tem espaço em disco? Tem app
   dependente aberto? O próprio app está rodando?
2. **Sistema operacional e arquitetura:** Win 10 ou mais
   (`<os min="10.0">`, critical) e não é downgrade
   (`CheckIfNotADowngrade`); `NvBroadcastInstallerArchCheck`
   (`InstallerArchitecture` = `"x64"`, critical).
3. **Driver e GPU** (pacote `NvModels`, constraints custom, critical):
   `NvBroadcastMinDrvCheck` (driver ≥ 572.61) e
   `NvBroadcastSupportedGPUCheck` (RTX). Por dentro, no binário:
   `isTensorCoreGPU()` (NvAPI: Tensor Cores **E** arquitetura > 351)
   → portão `FUN_1000c46c` (driver ≥ inteiro 57261; se erro **OU**
   não-Tensor-Core **OU** driver menor → log + exceção "Error in
   installer extension.", código 0xe0e00000, linha 751 do `.cpp`;
   senão log "It's a RTX system with a driver version greater than or
   equal to 572.61" → epílogo `FUN_1000c563`) → `CheckConstraint`
   (6 constraints por nome, out 1 = passou, 7 = arquitetura
   incompatível). **O pensamento aqui: o portão é duplo — primeiro a
   pergunta "é Tensor Core?" (hardware), depois "o driver é novo o
   bastante?" (software) — e só as duas juntas deixam passar.**
4. **Pacote específico:** `IsOfflineGpuArchitectureMatch` (o id da
   arquitetura está na lista do instalador offline? turing 0x160,
   ampere 0x170, ada 0x190, blackwell 0x1b0) e
   `IsInstallerArchitectureMatch` ("x64" ↔ x86, "arm64" ↔ ARM64).
5. **Migração:** `IsRTXVoiceAppInstalled` — se o RTX Voice antigo está
   instalado, a constraint **passa quando retorna 0** (nada a remover);
   se está instalado, ele é removido automaticamente. **O pensamento:
   o instalador novo absorve o produto antigo — não deixa dois
   programas fazendo a mesma coisa.**
6. **Só então: instalar** (fases do §3.9, na ordem do arquivo).

**3. Depois do portão: o que instala primeiro, o que gera depois.**
A ordem das fases no `.nvi` é o pensamento de "preparar → colocar →
configurar → ligar": **preparar** (registro de settings + flag do EULA
→ matar o app antigo com `taskkill` → apagar o arquivo da UI antiga)
→ **colocar, primeiro o maior/mais independente** (UI Electron + Core
+ `app.asar` → licenças → Skill → DLLs do núcleo → **configs
cifradas** `.bin` → imagens/HDRs → pastas de log e temp) →
**configurar** (registro `RBXInstallLocation`/`RBXAppPath`/
`ProductHostExeCmd` → atalhos → permissões → runtime config) →
**ligar** (`runWarmBoot`, OTA utility `--wmb` → auto-launch no reboot
→ lançar o app, ou minimizado no silencioso). **Gerar (o que um passo
cria para o próximo):** o SFX gera `%temp%\NVIDIAMaxineClient` → o
setup gera `InstallLocation` + `%ProgramData%\...\config|assets|logs|
temp` + registro + atalhos + a entrada no `hosts` (`127.0.0.1
maxine-plugin-extensions.nvidia.com`, feita pela extensão) → o OTA
gera o diretório de modelos → o app, ao rodar, gera logs, temp e dados
do usuário (`%APPDATA%\nvidia-broadcast`). **O pensamento: cada etapa
deixa o artefato que a próxima etapa precisa — nada é gerado "depois"
sem motivo.** O `hosts` é a prova mais clara: o programador faz o nome
`maxine-plugin-extensions.nvidia.com` apontar para o próprio PC
(127.0.0.1) porque o "servidor" Maxine é local — o thin client fala
com o servidor por UDP na própria máquina.

**4. O mesmo pensamento, em runtime (o programa instalado pensa igual
ao instalador).** O Core repete o padrão portão→caminho: setup do
GazeWarp (ModelDir → criar efeito → CUDAStream → UseCudaGraph=0 →
Landmarks → EyeSizeSensitivity → EnableLookAway → carregar → saídas;
cada passo com seu erro próprio); reconcile do grafo (cadeia vazia? →
`fresh`; tem grafo anterior? → `incremental`; mudou a resolução? →
`resolution-retarget`; depois, destruir o obsoleto e adicionar só o
que falta); latência (média > 110% do orçamento → evento 25 →
cooldown > 120 s); oclusão (não é um número, é uma flag
`DetectClosure`, On). **Conclusão do pensamento:** o programador do
Broadcast pensa em **portões nomeados, modos nomeados e logs por
falha** — em instalação e em runtime. Entender essa grade é entender a
tecnologia: para o NOSSO sistema, o equivalente é o que já fazemos (só
recarregar o modelo quando a sensibilidade muda; trocar para Geometric
quando lento) — e o que falta copiar é o desenho de log por falha de
cada modo e de cada passo, que o nosso `contato_visual.py` ainda não
tem (item novo da v0.4).

**5. As chaves de escape que o programador deixou.** `skipotadownload`
= **true** no pacote `NvModels` — existe uma chave para pular o
download OTA (instalador offline); o efeito exato em runtime não é
provado pelo `.nvi`. As fases comentadas no `.nvi` (desligamento
gracioso com `-shutdown` e o kill do binário antigo) mostram a
evolução: o desligamento gracioso foi substituído pelo `taskkill` — o
programador trocou "pedir para fechar" por "forçar o fechamento".

**Atualização da rodada 7 (corrigida pela run 14b):** o ramo
`InstallOTADependencies` **constrói** o objeto da propriedade
`skipotadownload` (`FUN_10030bf0` = construtor `CNVBoolProp`), checa a
placa (`isTensorCoreGPU()`), aplica o portão (`FUN_1000c46c`) e só então
o epílogo chama `InstallOTADependencies` — **incondicionalmente** (não
há `if (skipotadownload)` em `FUN_1000c160`, `FUN_1000c563` nem
`FUN_10011b40`). A afirmação anterior desta atualização ("com o padrão
`true`, o instalador pula o download") foi retirada: onde o valor do
bool é lido e como ele muda o comportamento continua DESCONHECIDO
(rodada 8). Ver §10.24.

### 10.23 Ordem NVI2 ↔ CustomInstallPhase [EXE] (rodada 7)

`CustomInstallPhase` = `FUN_1000c160` (`CMaxineThinClientExtSite`, vtable
slot 12 do objeto COM). É um **despachante por nome de ação**: compara a
string da ação com `FUN_10018d30` e chama, nesta ordem:
`SetInstallDirPermissions` → `FUN_100055c0`;
`RunTimeConfig` → `FUN_10007680` + `FUN_10009720`;
`SetDNSEntryInHostFile` → `FUN_10007b00`;
`InstallOTADependencies` → ramo OTA (§10.24);
outro nome → `FUN_10033010` + retorna 1.

Quem chama: `CInstallationCheckingBase::PerformExtensionsCallbackAction`
(`FUN_100f1840`, NVI2.dll, arquivo-fonte
`C:\JenkinsLocalRoot\workspace\InstallCore_VS2022\sw\rel\gpu_drv\installer_core\installer_core_vs2017\NVI2\InstallationStepper.cpp`),
invocado por `fcn.100f07a0` (corredor genérico, 3 call sites),
`CInstallationInstallChecking.virtual_60` e
`CInstallationPreinstallCheck.virtual_48` — ou seja, o callback roda tanto
no pre-install check quanto no install check. O NVI2 não tem o literal
`"CustomInstallPhase"`: a chamada é por vtable. Site nulo → log
`"PerformExtensionsCallbackAction: skipping null extension site for ...
(extension not loaded)"` e segue; sem a interface →
`"Phase is not implemented in extensions"` /
`"Extension does not implement required interface"`.
Carregamento: `"Loading Extension DLL"` → `"Loaded Extension DLL"` →
`"Got class factory CLSID_UseNVExtensionSite"` →
`"Got interface IID_INVExtensionSite"` (GUID não extraído — rodada 8).

Ordem completa da instalação (14 passos, `.nvi` + código): SFX →
`setup.cfg` → constraints do pacote NvModels (`NvBroadcastMinDrvCheck`,
`NvBroadcastSupportedGPUCheck`) → constraint do cliente
(`NvBroadcastInstallerArchCheck`) → fases `copy*`/`create*` → checar/matar
o app antigo → `installDirPermissions` → `RunTimeConfig` →
`SetDNSEntryInHostFile` (hosts 127.0.0.1) → `copyOfflineInstallerFiles`
(copia o utilitário OTA) → `installOTADependencies` (portão da placa aqui,
passo 11 de 14) → `runWarmBoot` (`--wmb`) → auto-launch na reboot →
`LaunchApp`/`LaunchAppSilent`.

### 10.24 skipotadownload e o download OTA [EXE] (rodada 7)

`NvMaxineModels.nvi` linha 17: `<bool name="skipotadownload" value="true"/>`
(padrão do pacote). Ordem exata no ramo `InstallOTADependencies` de
`FUN_1000c160`: obter objetos do instalador (4 chamadas vtable) →
`FUN_10030bf0(..., "skipotadownload")` (**constrói o objeto da
propriedade booleana `CNVBoolProp` — correção da 1ª escrita, que o
chamava de "leitor"; ver run 14b**) →
`isTensorCoreGPU()` (log `"Return value of isTensorCoreGPU() = %d"`) →
`FUN_1000c46c()` (portão: driver < 57261 ou sem Tensor Cores → exceção
`0xe0e00000` `"Error in installer extension."`, aborta ANTES de baixar) →
epílogo `FUN_1000c563` → `FUN_10011b40` = `InstallOTADependencies`
(call site 0x1000c5c4).

**Correção da run 14b (Ghidra, 1.211 linhas, EXIT=0, 0 ERROR): o epílogo
`FUN_1000c563` chama `InstallOTADependencies` INCONDICIONALMENTE — não
há `if (skipotadownload)` em `FUN_1000c160`, `FUN_1000c563` nem
`FUN_10011b40`.** A afirmação anterior ("com `true` o instalador pula o
OTA") era uma inferência, NÃO provada — fica retirada. Provado: padrão
`true` no `.nvi`; objeto da propriedade construído no ramo OTA; portão
antes do download. **Onde o valor do bool é lido e como ele muda o
comportamento continua DESCONHECIDO** (candidatos: `FUN_1000e6c0`/
`FUN_1000ec20`, avaliação de condição do motor NVI2, ou o utilitário OTA
via a lista de features). Próximo ângulo da rodada 8.

`InstallOTADependencies` (`FUN_10011b40`): `FUN_1000e6c0` **lê as
propriedades de progresso** (`ProgressTitleFull`, `ProgressIndex`,
`ProgressCount`, via `FUN_100154a0`/`FUN_10015580`); logs de progresso
(`"Setting initial progress bar properties for OTA phase"`,
`"Current text displayed on the progress bar:"`,
`"Current progressIndex of the progress bar:"`,
`"Current maximum progress count of the progress bar:"`,
`"OTA Utility path:"`, `"Text to be displayed during OTA Utility
execution:"`); `FUN_1000ec20` **roda o utilitário OTA com
`--getfeaturecount`, timeout de 10.000 ms** (`FUN_10069e30`), e devolve
o nº de features (DWORD); se != 0, monta a linha de comando com
`FUN_1002fd90` (**helper de concatenação de `CAutoString` — correção:
não é o lançador; o lançador é `FUN_10069e30`**) e lança o utilitário
como processo separado; `FUN_100118b0` **escreve as propriedades de
progresso** (`ProgressTitleFull`, `ProgressIndex`, `ProgressCount`,
via `FUN_100156f0`/`FUN_10015850`).

`ProcessOTAFeatureDownload` (`FUN_1000f170`) e
`ProcessOTAFeatureVerification` (`FUN_10010e50` → `FUN_10011027`):
loop por índice de feature com **eventos nomeados do Windows**;
0 features → `"Nothing to download, returning early"`; download cria
`"Creating OTA Utility's download progress events for feature:<i>"` e
espera em `FUN_1000f3d8()` — **descompilado linha por linha na run
14b: `WaitForMultipleObjects(0x16 = 22 handles, INFINITE)` — 21 eventos
de progresso + handle do processo; por feature, 21 eventos (0..20) =
0%..100% em passos de 5%; evento 20 = 100% → próxima feature
(`"Download progress event for 100% download of a feature signalled,
moving to the next feature"`); processo saiu → `"OTA Utility process
exited"`; progresso nunca volta (`"Progress should only increase,
skipping download progress update"`); tudo pronto → `"All the features
are downloaded"`; espera falhou → `"The events wait failed, moving to
the next feature"` (pula e segue)**; verificação usa
`WaitForMultipleObjects(2, INFINITE)`: processo saiu →
`"OTA Utility process exited"`; evento da feature →
`"OTA Utility's feature verification event signalled for
featureIndex:<i>"`; espera falhou → `"The events wait failed, moving to
the next feature"` (pula e segue).

OTA offline (só registro, sem executar — aguarda decisão do Tonny):
flags do utilitário `--install/--uninstall/--offline/--filepath/--retries/
--getfeaturecount/--wmb`; arquivo de versão
`..\..\..\installer\bin\OTA\Production\FeatureVersionList.txt`;
erros: `"Adding offline config entries failed"`,
`"Install failed for GPU index = "`, `"Profile update error"`,
`"Error in get CUDA device attribute (Multiprocessor count). Error = "`,
`"Failed to execute nvngx_update.exe"`.

### 10.25 Ciclo de vida do nó e o executor [EXE] (rodada 7)

**Init** `FUN_1801453e0(manager, grafo)`: grafo nulo → -12. Ramo
pós-processo (`grafo == *(manager+0xb0)`): `FUN_1801444e0` limpa as
ligações; contagem ≠ nº de nós → -1 +
`"Post-process graph binding count does not match node count"`; nó
inválido → -6 + `"Post-process graph binding is invalid while
initializing"`; por nó `+0x11=1`, `+0x13=0`, `+0x50=saída anterior`,
`+0x58=entrada seguinte`; mutex + roteador `FUN_180144d80` (3 args);
erro → `"Failed to initialize node <nome>"`. Ramo principal: buffer
temporário via `FUN_18011d6f0` + `FUN_18011d440` (falha →
`"Error initializing node graph temporary buffer"`); encadeia
`+0x50/+0x58` (último recebe `grafo[0x14]`); mutex + roteador (2 args).
Buffer de pilha de 999.557 bytes.

**Retarget** `FUN_180149c80`: nulo → -12; cauda inválida → -6. Compara
dimensões guardadas com o descritor de cauda; mudou ou flag `+0x28` →
atualiza, `local_1c8=1`, log `"Retargeted"` (tag `"retained-graph"`).
Ramo pós-processo: reset por vtable `+0x48` →
`"Could not reset post-process node state while retargeting"`; se
retargetou: `+0x50` pergunta, log `"Initializing post-process node after
output retarget"`, destroy `+0x28` / recreate `+8` / roteador →
`"Could not destroy/recreate/reinitialize post-process node while
retargeting"`. Ramo principal: realoca o buffer
(`"Error reallocating node graph temporary buffer during resolution
retarget"`); por nó: reset `+0x48` →
`"Could not reset resolution-owned node state while retargeting"`;
se sensível à resolução: log `"Reinitializing resolution-sensitive node
after output retarget | preset="`, destroy/recreate/roteador com as
mensagens `"Could not destroy/recreate/reinitialize resolution-sensitive
node while retargeting"`. Epílogo: zera o flag `+0x28`.

**Executor** `FUN_18014d110`: NÃO executa os efeitos — monta e valida a
corrente. A: presets por `FUN_18013c9c0`. B: acha o resize
(`"NvMaxine_NPP_RESIZE"`). C: ordena os 7 tipos —
Denoising(6) → Transfer(0xc) → **GazeRedirection(7)** → FaceTrack(1) →
StudioRelighting(0x13) → GreenScreen(0) → Blur(2) — o olhar fica em 3º,
depois do denoise e antes do fundo e da luz. D: encadeia par a par;
GreenScreen/Blur sem máscara AIGS válida → log `"AIGS mask is invalid"`
(3 ocorrências, linhas 0x692/0x69f/0x6ac); vtable `+0x58` (set input),
`+0x60` (enable); Gaze seguido de Relighting/FaceTrack →
`resize+0x60 = FUN_180160d20(FaceTrack)`, `resize+0x12 = 1`.

Lição para a v0.4: a ordem denoise → olhar → fundo → luz é o padrão a
copiar; "máscara inválida → log e não executa" é o padrão do nosso guarda
de oclusão; o flag `+0x13 = 1` (nó pronto) equivale ao "rosto segurado".

**Atualização da rodada 7 (run 13c):** os 8 helpers do ciclo de vida
foram descompilados — **o "buffer temporário do grafo" é um `NvCVImage`**
(imagem CUDA do SDK de efeitos de vídeo): `FUN_18011d440` carrega
`NvCVImage_Alloc` por `GetProcAddress` (retorna -11 se o ponteiro é
nulo) e `FUN_18011d6f0` carrega `NvCVImage_Dealloc`; a DLL vem de
`FUN_18011c650()` (nome não é string plana no Core; a DLL não está no
pacote). `FUN_180143cc0` destrói o objeto do nó (sinaliza via
`FUN_18019e4f0`, mutex, destroy `+0x28` por nó, zera `*grafo`);
`FUN_1801444e0` sincroniza o vetor de ligações do pós-processo com o nº
de nós; `FUN_18014cad0` realoca o `NvCVImage` de encadeamento (falha →
`"Error initializing node graph temporary destination buffer"`, 58
caracteres); `FUN_18013c9c0` reseta o nó; `FUN_18013ca00` libera os
recursos do nó; `FUN_18019e4f0` sincroniza a stream CUDA com rastreio
(`"cudaStreamSynchronize"`, evento 0x83) quando o profiling está ligado.
**Correção:** a fase A do executor reseta os nós (`FUN_18013c9c0`) —
não aplica presets.

### 10.27 Oitava rodada — skipotadownload, GUIDs, PerformExtensionsCallbackAction, roteador e carregadores [EXE] (rodada 8)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA8.md`
(728 linhas, Ghidra runs 15–20).

**skipotadownload — RESOLVIDO (é escrito, nunca lido).** A string tem
1 xref no pacote inteiro (o construtor em `FUN_1000c160`, 0x1000c376);
o NVI2.dll e o utilitário OTA não a têm; `NvMaxineModels.nvi` tem 0
`condition` — nenhuma fase a referencia. O objeto `CNVBoolProp` é
construído na pilha (12 bytes) e nunca lido depois. **Correção da
rodada 7:** o construtor (`FUN_10030bf0` → `FUN_10030ad0`, run 15)
**BUSCA** o valor atual no mapa de propriedades (vtable+0x30 do mapa,
com `&this+4` como out-param; erro → throw em `NVProp.h:427`;
falha de alocação → `atlcomcli.h:820`, `0x8007000e`) — não registra a
propriedade. O mapa vem da chamada vtable+0x48 de `*param_3`
(`local_9c` é out-param, não 0 — correção da leitura da run 12). O
valor morre na pilha sem uso. Propriedade morta (write-only).

**GUIDs — RESOLVIDOS.** `IID_INVExtensionSite =
{7DE104B3-F612-43D5-99F6-89E4888AC024}` (4 provas: o `push 0x1043b2d0`
como `riid` no `CreateInstance` do `InternalLoad`; as 3 ocorrências
no ThinClientExt; a cadeia RTTI; o mapa COM da extensão).
`CLSID_UseNVExtensionSite = {F9FF88F6-68E8-4EC9-87C7-E97CDB51F2F2}`
(`FUN_100ce720(this+0x40, 0x1043dcc0, &factory)` no `InternalLoad`,
antes do log "Got class factory"; o mesmo GUID nas 2 cópias do
ThinClientExt, offset 0xdd090). **Correção:** o CLSID NÃO está na
tabela de 11 GUIDs (0x1043b280–0x1043b320) — está em 0x1043dcc0.
A guarda CFG é um stub vazio (`call [0x1042e5ec]` → 0x10002900 =
`ret 0`). O objeto da extensão implementa 3 interfaces (mapa COM em
`.rdata`): IID_INVExtensionSite (offset 0x10), IID_IDispatch
(0x10, dual) e uma 3ª `{3D3F02A4-A8CA-47A2-A372-DD864925B31C}`
(offset 0x30, sem nome no binário — rodada 9). IIDs das 3 fases:
Analyze `{BFEADCB6-1870-476F-9ACC-FAFE6A6D7E3F}`, Initialization
`{AE9EA50B-0609-4727-B5DC-8592B8701F4C}`, after constraints check
`{910B15FF-BC47-4123-8A55-4FDE858E787F}`.

**`PerformExtensionsCallbackAction` (`FUN_100f1840`, run 16) —
RESOLVIDO linha por linha:** loop pela lista de sites (nulo → log
"skipping null extension site ... (extension not loaded)"); vtable+0x1c
devolve o `CNVExtension*` (erro → throw 0x365; nulo → 0xe0e00000,
0x366); `__RTDynamicCast` para `INVExtension*`; BSTRs; vtable+0x50 =
`CustomInstallPhase` (slot 20 da interface; slot 12 na classe
concreta — rodada 7); erro → throw 0x369; log "Call … to perform …";
`FUN_100f1bee()` libera o site. **Corredor `FUN_100f07a0`:** fases
**initialization → Analyze → (constraints) → after constraints
check**, com 3 callbacks (`FUN_100f1380`, `FUN_100f1520`,
`FUN_100f5a00`, run 18): os dois primeiros pedem uma interface por
IID e chamam vtable+0xc (ou logam "No … work to be done in the
extension" e retornam 0); o terceiro é uma cadeia de 3 saltos
(vtable+0x1c → vtable+0x1c → vtable+0x2c → vtable+0xc), com throws
0x80070057 (linha 1347) e 0xe0e00000 (linhas 1357/1361). Helpers:
`FUN_100061a0` = `CStringT::SetString` (marca a fase atual);
`FUN_10005ac0` = gerenciador de strings ATL; `FUN_100067e0` = cópia
de CString; `FUN_102efc40` = `GetModuleFileNameW` (caminho da DLL);
`FUN_102efb90` = "caminho da DLL da extensão" (string guardada ou
caminho do módulo); `FUN_10006770` = Release do site. **Ordem do
`InternalLoad`:** caminho → "Loading Extension DLL" → carrega →
"Loaded Extension DLL" → `FUN_100ce720(CLSID)` → "Got class factory"
→ `CreateInstance(NULL, IID, &site)` → "Got interface".

**Roteador `FUN_180144d80` (run 17) — RESOLVIDO:** o 3º argumento é
um contexto opaco repassado ao vtable+0x10 do nó (o roteador não o
lê; no pós-processo é `*graph`, no principal são 2 args). Nó nulo →
-12. Despacho por nome (8 tipos): FaceTrack/FaceBoxDetection →
GreenScreen → GazeRedirection → Denoising → StudioRelighting →
Vignette → VideoSuperRes → genérico. **Presets em offsets fixos do
grafo:** FaceTrack/Vignette +0x539, GreenScreen +0x22d,
GazeRedirection/VideoSuperRes +0x949, Denoising +0x845,
StudioRelighting +0xf61. Relighting recebe 2 roteações (máscara
GreenScreen + próprio) — confirma o executor (run 7).

**Carregadores do Core (runs 17/19/20) — RESOLVIDOS:**
`FUN_18019f290` = `cuStreamSynchronize_ptsz` + log de erro
(`FUN_1801b2280`, sem args, checa via `FUN_1801a1b40`/`FUN_1801b11a0`
— rodada 9). `FUN_18011c650`/`FUN_18011c6c0` = loader do
`NVCVImage.dll`: app → `NV_VIDEO_EFFECTS_PATH` / `USE_APP_PATH` →
`%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\` →
`SetDllDirectoryW` → `PathAppendW("\NVCVImage.dll")` → carrega; erro
→ `"[OFEFCT] An error occured while loading NVCVImage dll . Error =
<cód>. Path = <caminho>"`. `FUN_180154f60` =
`NvAR_CudaStreamDestroy` preguiçoso (via `FUN_180154740`, o loader do
AR SDK), -11 se ausente. **`FUN_18011a650` = carregador seguro de
DLL:** caminho tem que ser absoluto, arquivo tem que existir e não
ser diretório, sonda de leitura com `CreateFileW`, **verificação de
assinatura** (`FUN_18011a920`/`FUN_180118110` — rodada 9; o
NvCVImage carrega com verificação ligada), `LoadLibraryExW` com os
flags de busca limpos (`& 0xffffe8f7`).

**Incidentes:** run 17 falhou 2 vezes — disco cheio (`/tmp` é tmpfs
de 512 MB) e caminho com `.` recusado pelo Ghidra (`.cache`).
**Lição:** projetos Ghidra em `~/workspace/ghidra_proj_r<N>/`
(nem `/tmp`, nem `.cache`). **Correção de leitura:** o alvo do
carregador é `FUN_18011a650`, não `0x1801a650` (um dígito a menos na
leitura do r2) — por isso o Ghidra dizia "NO FUNCTION" e o r2 lia
0xFF na região errada.

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
0 desconhecidos).** Novos itens p/ v0.4 (§5 do relatório da rodada):
padrão "validar antes de carregar + erro com o caminho", padrão
"variável de ambiente → diretório padrão", padrão "contexto opaco
repassado" do roteador.

### 10.28 Nona rodada — a vtable do `NvMaxineGazeWarp`, a fábrica do nó, a verificação de assinatura e a 3ª interface [EXE] (rodada 9)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA9.md`
(Ghidra runs 21, 22b, CoreR9b).

**Ângulo 1 — a vtable do `NvMaxineGazeWarp` inteira — RESOLVIDO.**
A vtable está em **0x1802478c0** (`.rdata`, file offset 0x2464c0) —
provado pelo disassembly do despachante (`lea rax, [0x1802478c0]`
+ `mov [rbx], rax` no ramo GazeRedirection). 15 slots:

| Slot | Endereço | Papel |
|---|---|---|
| 0 | 0x18013b790 | Destrutor: repõe a vtable, chama o slot 5, destrói a string +0x160, libera o preset +0x130, chama o destrutor base `FUN_18013b2d0`; se arg2&1, `free(0x1b0)` |
| 1 | 0x180166f00 | Criar efeito: se handle +0x150==0, `FUN_180154e10("GazeRedirection")`; erro → `"Error creating Gaze Redirection effect"` |
| 2 | **0x1801672a0** | **Configurar (o método do roteador)** — ver abaixo |
| 3 | 0x18013cd00 | Aplicar configurações: lê `arg2+0x3c` (EyeSizeSensitivity): -1→3, <2→2, >6→6; grava em +0x1a8; copia byte `arg2+0x40` → +0x1ad; +0x1ac=1 (sujo), +0x10=0 |
| 4 | 0x18013caa0 | Ler configurações: +0x1a8 → `arg2+0x3c`; retorna 0 |
| 5 | 0x180167230 | Liberar efeito: se handle!=0, `FUN_180155000(handle)`; zera +0x150; copia +0x178→+0x180 e +0x160→+0x168; zera +0x190/+0x198/+0x1a0 |
| 6 | 0x180168a60 | Run por quadro: se handle==0 → `"Effect handle is nullptr"`; recebe só `this` |
| 7–8, 11–12 | 0x18000fec0 | stub — retorna 0 |
| 9 | 0x180128680 | Liberar a imagem do nó: `FUN_18011d6f0(nó+0x70)` — resolve `NvCVImage_Dealloc` com preguiça (via loader `FUN_18011c650`) e chama com a imagem em +0x70; retorna 0 |
| 10 | 0x180031770 | Retorna 1 sempre (constante "verdadeiro") |
| 13 | 0x18000ff20 | stub vazio |
| 14 | 0x180129ce0 | Gravar campo: `*(nó+0x14) = *param_2`; retorna 0 |

**O slot 2 — `FUN_1801672a0(this, ctx, preset)` — RESOLVIDO, o
2º argumento é o CUDA stream.** Ordem exata: (1) copia o preset
para o nó+0x130; (2) se o handle é nulo, cria o efeito (slot 1);
(3) se o flag +0x140 != 0, aplica `ModelDir` com a string do nó
(`FUN_1801555b0`) — **o ModelDir É a string do preset que o
roteador passa** (correção da rodada 3); (4) guarda o `ctx` em
nó+0x18 e passa como `NvAR_Parameter_Config_CUDAStream` —
**o "contexto opaco" do roteador é o CUstream**, o 1º qword do
contexto de reconciliação; nas chamadas de 2 args o r8 fica 0
(stream padrão); (5) `UseCudaGraph`=0 → `Landmarks_Size`=68 →
`EyeSizeSensitivity`=3 → `EnableLookAway` (byte +0x1ad) →
`NvAR_Load` → saídas `OutputGazeVector` (2), `OutputHeadTranslation`
(3), `GazeDirection` (12 bytes). Cada falha tem sua mensagem
(`"Error setting CUDA graph for gazewarp:"`, `"Error setting eye
size sensitivity"`, `"Error setting look away"`, `"Error setting
output gaze vector/head translation/gaze direction"`). **Aberto:**
quem liga o flag +0x140 (nenhum escritor nas funções
descompiladas; candidato `FUN_180169400`, reload — rodada 10).

**A fábrica do nó — `FUN_180142050` + `FUN_18013bbc0` (run 21).**
`FUN_180142050` é um wrapper: camada de saída inválida →
`"Invalid output layer used for node creation"`; senão chama
`FUN_180141e80` (fábrica de fato — run CoreR9b: aloca um contexto
de 0x148 bytes, inicializa com `FUN_18013ed00`, percorre a lista
chamando `FUN_180140410` por elemento; em caso de erro destrói os
nós já criados via destrutor com delete, loga via `FUN_18013c630`
e retorna o erro; em caso de sucesso guarda a config em +0xa0 e
copia os campos para +0x128/+0x130/+0x138 — "constrói tudo ou
desfaz tudo").
`FUN_18013bbc0` cria o nó por `strcmp` do nome — 12 tipos em ordem
fixa: GreenScreen (0x1f0), `NvMaxine_FACE_TRACK` (0x858),
`Upscale` prefixo (0x288), `NvMaxine_NPP_RESIZE` (0x178),
Transfer (0x2f0, com `NvMaxineResize` embutido), `NvMaxine_NPP_BLUR`
(0x480), Denoising (0x220), **`GazeRedirection` (0x1b0, 432 bytes)**,
`NvMaxine_EFFECT_VIGNETTE` (0x358), VideoSuperRes (0x220),
VideoFrameGeneration (0x2d8), `NvMaxine_EFFECT_STUDIO_RELIGHTING`
(0x358). Nome desconhecido → nulo. O construtor do GazeRedirection
grava os padrões: **+0x158 = 68 (Landmarks_Size), +0x1a8 = 3
(EyeSizeSensitivity)** — os números da documentação estão no
construtor, não vêm de config externa.

**Verificação de assinatura — `FUN_18011a920` / `FUN_180118110`
(run 21) — RESOLVIDO.** `FUN_18011a920`: carrega `crypt32.dll`
com preguiça e resolve 9 funções; `CryptQueryObject` +
`CryptMsgGetParam` + `CertFindCertificateInStore`; marca
`*param_2` se o emissor começa com `"NVIDIA "`; checa os OIDs
1.2.840.113549.1.9.6 e 1.3.6.1.4.1.311.3.3.1 com tolerância de
timestamp de +2 s; checa se o **CryptSvc** está rodando (se não
estiver, confia sem verificar); por fim `WinVerifyTrust` com o
GUID `WINTRUST_ACTION_GENERIC_VERIFY_V2`
`{00AAC56B-CD44-11D0-8CC2-00C04FC295EE}`, com fallback em
0x800b010a via `CertGetIssuerCertificateFromStore`.
`FUN_180118110` (quando a assinatura falha): loga `"*** WARNING -
PE SIGNATURE VERIFICATION FAILED !!!"` com o caminho e o código —
e tem um **override por registro**: procura um valor com o nome do
GUID `{41FCC608-4DEF-8496-9B7D-3EB4FFA675D6}` em HKLM
`SOFTWARE\NVIDIA Corporation\Global` (ou
`SYSTEM\ControlSet001\Services\nvlddmkm`), nas duas visões WOW64;
se existir e for != 0, loga `"*** Signature override detected..."`
e **retorna 1 — a DLL é carregada mesmo sem assinatura válida**.

**`FUN_100ce720` (run 22b, NVI2) — RESOLVIDO linha por linha.**
Correção de atribuição: o endereço existe nos dois binários, mas a
função é do **NVI2.dll** (no Thin é só o rabo de outra função).
É o `DllManager::GetClassObject`: `EnterCriticalSection(this+4)`,
chama `(*this)[0x20]`, chama o ponteiro em `this+0x2c` =
`DllGetClassObject(rclsid, IID_IClassFactory, ppv)`, com o GUID em
0x1043b080 provado byte a byte como
`IID_IClassFactory = {00000001-0000-0000-C000-000000000046}`; erro
→ throw via `FUN_100069d0`.

**3ª interface `{3D3F02A4-A8CA-47A2-A372-DD864925B31C}` — papel
resolvido, nome continua sem nome.** O motor NVI2 a pede por
`QueryInterface` dentro de `CNVCustomPhase::InvokePhase`
(`FUN_1011ea80`, `NVCustomPhase.cpp`, 1.710 bytes) — o trecho em
0x1011ed40–0x1011ed56 confirmado por objdump. A função valida os
args (nulo → throw 0x80004003; tipo != 1 e != 2 → throw
0xe0e00000), loga `"Executing custom phase"` com a ação, e o
caminho de build revela o ambiente deles:
`C:\JenkinsLocalRoot\workspace\InstallCore_VS2022\sw\rel\gpu_drv\installer_core\installer_core_vs2017\NVI2\NVCustomPhase.cpp`.
Busca na internet pelo GUID exato não devolveu nada útil — é uma
interface privada da NVIDIA.

**`FUN_1801a1b40` / `FUN_1801b11a0` (run 21) — RESOLVIDOS.**
`FUN_1801a1b40` é o singleton preguiçoso do contexto do driver
CUDA. `FUN_1801b11a0` chama o **mesmo slot vtable+0x10** de outro
objeto — o slot 2 ("configurar/obter") é um padrão de interface
repetido no código; com flag 0 devolve o valor, com flag 1 tenta
recriar (`FUN_1801b1270`, `FUN_18019f950`/`FUN_1801b1510`,
`FUN_18019feb0`) e valida com `FUN_1801aec40`.

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
0 desconhecidos).** Novos itens p/ v0.4: padrão "criar → configurar
→ rodar → liberar" com flag de reaplicar ModelDir; guardar o
contexto de execução no nó (lá o CUDA stream; aqui threads/modo);
clamp 2–6 com padrão 3 no setter (prova de código); validar o
`warp.onnx` antes de carregar com erro com caminho; um erro, uma
mensagem.

### 10.29 Décima rodada — preset é string (não flag), fps só no FaceTrack [registrado como aspect ratio — corrigido na rodada 12, ver §10.31], slot 10 é "sensível à resolução", testador de build, pinning de chaves e os 10 GUIDs [EXE] (rodada 10)

**Nó+0x140 — RESOLVIDO, com correção: é o size da string do
preset.** +0x130 é uma `std::string` MSVC (buffer +0x130, size
+0x140, capacity +0x148). O construtor zera os 3 campos
(capacity=15, buf[0]=0) e o destrutor (slot 0) libera o buffer se
capacity >= 0x10 e zera size/capacity. Quem "escreve" +0x140 é a
cópia do preset dentro do próprio slot 2 (`FUN_1801672a0`); o
teste `param_1[0x28]==0` significa "preset vazio" — vazio pula o
ModelDir, não vazio aplica o ModelDir com a string. **Correção da
rodada 2:** 0x180169400 NÃO é função de recarga — o `.pdata`
prova que está dentro do Run (`FUN_180168a60`, slot 6); é o
trecho que, se o byte sujo +0x1ac != 0, reaplica
`EyeSizeSensitivity` e chama `NvAR_Load`, depois zera +0x1ac.
**+0x14 — RESOLVIDO: é um float, a taxa de quadros (fps),
aplicada SÓ aos nós FaceTrack. [Correção da rodada 12: antes
registrado como proporção largura/altura — os dois qwords do ctx
(+0x18/+0x20) são fps num/den, não largura/altura; ver §10.31.]** `FUN_18014c1b0`
(aplicar presets) chama `FUN_18013cad0(nó,
"NvMaxine_FACE_TRACK")` por nó; só o FaceTrack recebe o slot 14
com a razão `[ctx+0x18]/[ctx+0x20]`; todos recebem os slots 3 e 4.
Os outros `+0x14` do binário são de structs diferentes (chave de
hash-map FNV-1a; descritor de imagem com campos nomeados
`cached_type:` / `new_gpu_mem:` etc.). **Slot 10 — RESOLVIDO (o
papel; o nome exato não está no binário): predicado "nó sensível
à resolução".** Chamado pela vtable (`*0x50`) só nos reconciles
incremental (`FUN_180149230`) e retarget (`FUN_18014b770`),
gated pelo byte 0x40(%rsp); o retorno decide a
(re)inicialização do nó. Logs: `"Initializing post-process node
after output retarget"` e `"Reinitializing resolution-sensitive
node after output retarget | preset="`. Para o GazeWarp retorna 1
sempre — sempre reinicializado após retarget. Os "chamadores
diretos" de `FUN_180031770` em 0x1801b2f14–0x1801b31b5 são
helpers de inicialização estática/CRT (o linker fundiu os
`mov eax,1; ret` — ICF), não chamadores do slot 10. **Setters
vizinhos do slot 3:** 0x18013cd00 é uma fileira de setters
minúsculos (EyeSizeSensitivity; triplo de floats +0x314/+0x318/
+0x31c; byte +0x190; byte +0x440; `xchg` +0x260) — 0x18013cdd0 é
o slot 12 da vtable `NvMaxine_NPP_BLUR` e 0x18013cde0 o slot 12
de `NvMaxine_EFFECT_STUDIO_RELIGHTING`.

**`FUN_180117dd0(build)` — "o Windows tem build >= X?" —
RESOLVIDO (run 24).** Primeiro `VerifyVersionInfoW` com
`VerSetConditionMask(0, VER_BUILDNUMBER, VER_GREATER_EQUAL)`; se
mentir (sem manifesto), fallback lê
`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\CurrentBuildNumber`
via Advapi32 carregado por `GetProcAddress` (`RegOpenKeyExW` /
`RegCloseKey`), exige tipo REG_SZ e converte a string decimal
dígito a dígito (`*10+d`), com cache global. Limiares nos 8 call
sites: 6000 (Vista), 9200 (Win8), 14212, 17130. **O que cada um
destrava (run 25):** 6000 → caminho SetupAPI em `FUN_18011a0d0`
(abaixo disso, erro 0x78); 9200 → sem checagem do CryptSvc no
verificador e 6ª chave fixada só abaixo de 9200; 14212 → carga
verificada de DLLs `nv*` (`FUN_18011a7f0` / `FUN_1801191d0` via
`FUN_18011a0d0`); 17130 → chave do override no driver
(`SYSTEM\ControlSet001\Services\nvlddmkm`, senão
`SOFTWARE\NVIDIA Corporation\Global`), driver via
`nvldumdx.dll` (`FUN_180119820`) e caminho rápido de localização
(`FUN_18011a0d0`).
**`FUN_180118110` (override) — completo (run 25).** Registra o
aviso de falha com nome e erro em hex; monta o GUID
`{41FCC608-4DEF-8496-9B7D-3EB4FFA675D6}`, converte com
`StringFromGUID2` (Ole32), abre a chave (tentando acessos
`{0x100, 0x200, 0}`) e **enumera todos os valores com
`RegEnumValueW`** comparando cada nome com a string do GUID; se
achar um valor com esse nome e dado DWORD != 0 → flag global = 1,
`"*** Signature override detected..."` e **retorna 1 (carrega
mesmo sem assinatura)**. **`FUN_180116900` — signingTime —
RESOLVIDO (run 24):** procura o OID `1.2.840.113549.1.9.5`
(signingTime) nos atributos autenticados e o decodifica com
`CryptDecodeObjectEx` (0x10001). **`FUN_1801169c0` — pinning de
chaves — RESOLVIDO (run 24):** 6 tabelas de 270 bytes na pilha,
cada uma um DER `SEQUENCE { INTEGER módulo 2048 bits, INTEGER
65537 }` — chaves públicas RSA fixas da NVIDIA; aceita o buffer
se for `memcmp`-idêntico a uma das 5 chaves (ou à 6ª, só no
Windows pré-8). **Os 10 GUIDs do NVI2 — RESOLVIDOS (o papel de
cada um; os nomes das interfaces continuam sem prova).** Cada
GUID é o IID de uma interface COM de uma classe de ação/fase do
instalador; cada entrada de mapa é `{pIID, pBase={5484B80A-784B-
47E8-B6E8-F0A013C8EFC8}, flags=0x20001}` e tem 3 thunks em
`.text`; seguindo as 2 vtables até o COL/RTTI: `CNVMsiPhase`
(`{6E9CBF32-...}`), `CNVFirewallPhase` (`{06BA1977-...}`),
`CNVAssemblyActionPair` (`{84A97748-...}`),
`CNVGlobalAssemblyCachePhase` (`{0549BEBF-...}`),
`CNVFileActionSizeInfo` (`{F50BEE9D-...}`), `CNVExtension`
(`{7DE104B3-...}` = `IID_INVExtensionSite`), `CNVServiceAction`
(`{BCEE04CF-...}`), `CNVShortcutAction` (`{16C293A6-...}`),
`CNVFileAction` (`{12C8CB56-...}`), `CNVRegistryAction`
(`{04FA5836-...}`), `CNVStandardPropertyAction`
(`{CFDE84A5-...}`). Internet não conhece nenhum deles (prova
negativa). **Ferramentas:** radare2 5.5.0 instalado no fim da
rodada (`/usr/bin/r2`, não usado — o trabalho foi
objdump/Python/Ghidra); Ghidra runs 24–25 (projeto
`ghidra_proj_r10/ghidra_proj24`); lição: reutilizar projeto com
`-process NvBroadcastCore.dll` (o `-import` falha com
"conflicting program file").

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
0 desconhecidos).** Novos itens p/ v0.4: fallback em camadas
(DirectML → CPU, como o verificador: API → registro, rápido →
SetupAPI); guardar o caminho do modelo como string com flag
"sujo" que reaplica no próximo quadro; fps entregue ao
FaceTrack (não a todos os nós) — [correção da rodada 12: antes
registrado como aspect ratio — ver §10.31]; recalcular o recorte quando a
resolução da webcam mudar (nó sensível à resolução).

### 10.30 Décima primeira rodada — verificador 100% interpretado, localizadores D3DKMT/SetupAPI, escritor do fps [registrado como aspect ratio — corrigido na rodada 12, ver §10.31] e nomes das interfaces [EXE] (rodada 11)

Relatório completo em
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA11.md`. Ghidra run 26
(projeto reutilizado `ghidra_proj_r10/ghidra_proj24`, EXIT=0, análise
341 s) descompilou os 6 localizadores; run 26b falhou (projeto
`CoreR11b` não existia — em `-process` o projeto tem que existir
antes) e foi refeita como run 26c com o projeto existente `CoreR10`
(8 funções, `~/.cache/bc11/decompiled_r11_ctx.txt`).

**Verificador `FUN_18011a920` — agora 100% interpretado.** Os dois
buracos que faltavam foram fechados na run 26:

- `FUN_180117ab0(caminho)` — decide se o CryptSvc é checado no
  pré-Win8: `VerifyVersionInfoW` (major ≥ 6, minor ≥ 1, build 0 —
  na prática **Win7+**); se o SO for mais velho que Win7 → retorna
  true direto (CryptSvc sempre checado). Se Win7+: compara o
  caminho completo do arquivo (prefixo) com os 3 diretórios de
  sistema via `SHGetFolderPathW` — CSIDL `0x24` (Windows), `0x26`
  (System32), `0x2a` (Program Files). DLL num desses diretórios →
  true; fora → false (e o pré-Win8 pula direto para o
  `WinVerifyTrust`).
- `FUN_1801185b0(dados, tamanho, flag)` — parser DER/ASN.1 recursivo
  escrito à mão: varre TLVs (tag + comprimento, inclusive longo);
  se `param_3 == 0`, procura o OID tag `0x06`, comprimento 11,
  bytes `2b 06 01 04 01 82 37 03 03 01` = **1.3.6.1.4.1.311.3.3.1**
  (carimbo de tempo da Microsoft) e chama a si mesmo com
  `param_3 = 1`; se `param_3 != 0` e a tag é `0x18` (UTCTime), lê
  até 14 dígitos `yyyymmddhhmmss`, aceita fração `.fff` e `Z`
  final, retorna o decimal `yyyymmddhhmmss`.

**Localizadores de diretório (ângulo 1):**

- `FUN_1801164f0` — diretório do driver NVIDIA: carrega `gdi32.dll`
  e resolve `D3DKMTEnumAdapters2` + `D3DKMTQueryAdapterInfo`;
  enumera adaptadores (entrada de 20 bytes, 1º dword = hAdapter),
  filtra por vendor ID `0x10de` (NVIDIA) e hAdapter != 0
  **[correção da rodada 12: não é "índice != 0", é o handle do
  adaptador]**; primeira consulta tipo `0x1f` (31) =
  `KMTQAITYPE_PHYSICALADAPTERDEVICEIDS` (buffer 0x1c = 28 bytes =
  `sizeof(D3DKMT_QUERY_DEVICE_IDS)` exato; VendorID em +4), segunda
  consulta tipo `0x30` (48) = `KMTQAITYPE_QUERYREGISTRY`, buffer
  `0x432` bytes, só prossegue se `*(int*)(buf+0x21c) == 0` (papel
  exato do campo +0x21c não confirmado, só a condição); copia a
  descrição em `buf+0x220` e normaliza o prefixo
  `\SystemRoot\system32\` (21 wchar) para o System32 real via
  `FUN_18011a540`. **[Correção da rodada 12: a rodada 11 havia
  identificado os tipos como `DRIVERCAPS_EXT` (31) e
  `KMD_DRIVER_VERSION` (48) por contagem ingênua da página Learn —
  o enum pula o valor 14; valores explícitos no header do kernel
  Linux (port verbatim do `d3dkmthk.h`) provam 31 =
  `PHYSICALADAPTERDEVICEIDS` e 48 = `QUERYREGISTRY`; e o
  `DRIVERCAPS_EXT` tem só 4 bytes, incompatível com o buffer de 28
  bytes — ver §10.31.]**
- `FUN_18011a540` — `GetSystemDirectoryW` (duas chamadas: tamanho,
  depois preenchimento; falha → NULL).

**SetupAPI e registro (ângulo 2):**

- `FUN_1801161a0` — "há placa NVIDIA de vídeo presente?": carrega
  `Setupapi.dll` (5 funções); `SetupDiGetClassDevsW(0, 0, 0, 6)`
  (`DIGCF_PRESENT | DIGCF_ALLCLASSES`); enumera com
  `SetupDiEnumDeviceInfo` (`SP_DEVINFO_DATA.cbSize = 0x20`) e
  procura na propriedade 2 (`SPDRP_HARDWAREID`, lista multi-sz) as
  substrings `PCI\VEN_10DE&CC_0300` (VGA) e
  `PCI\VEN_10DE&CC_0302` (3D), confirmadas em UTF-16 em
  `DAT_1802ac3c8`. Não é o `isTensorCoreGPU()` (NvAPI, rodada 3) —
  aqui o critério é só presença PCI NVIDIA classe 0300/0302.
- `FUN_180118800` — wrapper de `RegQueryValueExW` (duas chamadas:
  tamanho, depois valor; aloca tamanho+2 para `REG_SZ`/`REG_EXPAND_SZ`
  ou +4 para `REG_MULTI_SZ`); chamado em `FUN_180117dd0` com
  `L"CurrentBuildNumber"` (testador de build do Windows).

**Quem escreve grafo+0x1a0/+0x1a8 — o escritor do fps [registrado
como "aspect ratio" — corrigido na rodada 12, ver §10.31]
(ângulo 4, parcial):** `FUN_180122460` (retarget de resolução) é o
único escritor como número:
`*(ulonglong *)(param_1+0x1a0) = (ulonglong)*(uint *)(param_1+0x114)`,
`*(ulonglong *)(param_1+0x1a8) = (ulonglong)*(uint *)(param_1+0x118)`.
Ele rejeita dimensões inválidas (`param_2+4/+8 == 0` →
`"Resolution retarget rejected invalid dimensions "`, retorno
`0x14`); pula se o grafo não está inicializado
(`"Resolution retarget skipped because local processor is not fully
initialized; old=... new=..."`, retorno 2); copia o pedido
(0x28 bytes) para grafo+0x108 via `FUN_180121d30` (largura
+0x10c, altura +0x110, origem +0x114/+0x118); e fotografa a
resolução nova: `+0x190=+0x10c`, `+0x194=+0x110`,
`+0x198=+0x114` (u32), `+0x19c=+0x118` (u32), `+0x1a0=(u64)+0x114`,
`+0x1a8=(u64)+0x118`; `+0x188=0`, `+0x18c=3`, `+0x1b4=+0x175`.
**O par é guardado duas vezes (32 bits e 64 bits)** — a versão 64
bits vai para o ctx (`local_10d8` em `FUN_180126460`) e é dividida
como double em `FUN_18014c1b0` para o fps do FaceTrack
**[correção da rodada 12: não é aspect ratio — os uints do pedido
+0x0c/+0x10 são fps num/den, resolvido na rodada 12 (§10.31);
`FUN_180122200` devolve o fps como double em grafo+0x230]**.
Os 3 call sites (`0x18012bb32`, `0x18012ce91`, `0x18012ed2d`), nos
três o pedido vem de `FUN_180076bc0` — identificados por função na
rodada 12: `FUN_18012b5b0` (BackgroundSourceSwap),
`FUN_18012cd70` (entrada do retarget de resolução),
`FUN_18012ec50` (rebind da troca de fundo). Descartados como escritores:
`FUN_18001f0a0`/`FUN_180021060` (moves de `std::string` de OUTRO
objeto — configuração com strings em +0x180/+0x198/+0x200) e
`FUN_180137c10` (retarget do **compositor**, `"Compositor
retargeted to <largura>x<altura>"`, realoca pós-processo da CPU em
+0x38/+0x78/+0xb8/+0xf8; o `+0x1a8=0` dele é do compositor).
Achados laterais da run 26c: `FUN_1801377c0` (limpar bitset),
`FUN_180126390` (wrapper de init do grafo — `"Node graph
initialization failed with status "`), `FUN_180128fb0`
(`EffectCombinationUpdate`, `"Previous node manager state cache
not cleared - destroying now"`), `FUN_180136910` (alocação GPU do
pós-processo).

**Nomes das interfaces do NVI2 (ângulo 5 — 8 resolvidos, 3
parciais):** tabela de tipos do `nvi2.tlb` (dword após o nome ==
offset do typeinfo da entrada do GUID) + RTTI do `NVI2.dll`
(scanner corrigido `rtti_nvi2e.py` v3: registro de 28 bytes
`[pTypeDescriptor][offset][0][-1][0][64][pClassDescriptor]`,
validação `base0 == própria classe`; **correção de bug do v2:** o
campo de atributos do `ClassHierarchyDescriptor` (cd+4) não tem
que ser 0 — é 5 para `CNVMsiPhase` — exigir 0 rejeitava todas as
hierarquias verdadeiras; 2.286 registros válidos). Confirmados por
offset exato: `INVFirewallPhase` `{06BA1977-F5EE-4E51-AE44-CA6531D60E70}`,
`INVAssemblyActionPair` `{84A97748-13F3-4BB5-A20F-31709B134F25}`,
`INVGlobalAssemblyCachePhase` `{0549BEBF-6F41-421F-B1F9-E73A4C954F4E}`,
`INVFileActionSizeInfo` `{F50BEE9D-BD7C-4506-9103-B0E3C992ECB4}`,
`INVServiceAction2` `{BCEE04CF-2855-45F1-AAE5-21292B4DF4A6}`,
`INVShortcutAction2` `{16C293A6-9840-461E-8504-7FDFE9BE702C}`,
`INVFileAction5` `{12C8CB56-214A-46E8-9A32-0A30348B7EA1}`,
`INVRegistryAction2` `{04FA5836-C180-4B66-8948-385FFC867A3C}`.
Parciais (diferença sistemática de `0x64` = 1 registro de typeinfo;
tabela de nomes aponta o nome base, RTTI confirma a família, mas a
classe também implementa a variante numerada): `INVMsiPhase`
`{6E9CBF32-000A-4435-96AE-2DD6918F95A6}` (0x2f44 vs 0x2fa8;
implementa `INVMsiPhase2`/`INVMsiPhase`/`INVMsiPhaseDispatch`),
`INVExtension` `{7DE104B3-F612-43D5-99F6-89E4888AC024}` (0x1edc vs
0x1f40; implementa `INVExtension3` via
`IInModDispatchImpl<INVExtension3, IID_INVExtensionSite>`),
`INVStandardPropertyAction` `{CFDE84A5-9FCC-4BED-80A7-9DBFA0DC1102}`
(0x4010 vs 0x3fac). Mapa em `.data`: entradas de 28 bytes
`[0, 0, pIID, pBaseGUID, 0x20001, 0, 0]` — o `pBaseGUID` é o MESMO
nas 11 e aponta para `{5484B80A-784B-47E8-B6E8-F0A013C8EFC8}`
(`0x1043b180`), a interface base comum (qual é, ainda não
identificado).
**[Resolvido na rodada 12 — ver §10.31: o GUID base é
`LIBID_NVI2Lib` (o GUID da própria biblioteca de tipos, não um
IID); `IID_INVExtension` = `{B3F7D85B-02A7-4D0B-9FDE-BF16E3B96F3D}`
e `IID_INVExtensionSite` = `{7DE104B3-...}` resolvidos;
`IID_INVMsiPhase` = `{F98034A5-FF73-4C28-AB9C-EE71E5C0339F}` e
`IID_INVStandardPropertyAction` =
`{2F673647-C3E1-4588-BD37-02224217F6DE}` resolvidos; os GUIDs da
tabela `{6E9CBF32}` (provável `IID_INVMsiPhase2`, não provado) e
`{CFDE84A5}` (NÃO é o StdProp — variante irmã, não provada)
continuam parciais; o enigma `0x64` resolvido — nome e GUID
pertenciam a interfaces ADJACENTES diferentes.]**

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
0 desconhecidos).** A rodada 11 fechou buracos do caminho de
instalação e do grafo; os 8 não mudam (vivem no modelo OTA ou no
PC com RTX).

### 10.31 Décima segunda rodada — pedido de retarget fechado (é fps, não largura/altura), GUID base = LIBID_NVI2Lib, D3DKMT corrigido [EXE] (rodada 12)

Relatório completo em
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA12.md`. Ghidra run 27
(projeto reutilizado `ghidra_proj_r10/ghidra_proj24`, EXIT=0,
`~/.cache/bc12/decompiled_r12.txt`, 1.250 linhas, 6 funções).

**Pedido de retarget — RESOLVIDO.** `FUN_180076bc0` é o construtor
de cópia do pedido (struct de 0x80 bytes): recebe (destino, origem),
copia os campos, aloca a lista interna (`FUN_1801b2e48(0x2d0)`) e
devolve o destino — por isso os 3 call sites do retarget usam o
RETORNO dele como 2º argumento de `FUN_180122460`.
`FUN_180121d30` é a cópia-atribuição do mesmo struct (reusa a cabeça
de lista em vez de alocar de novo); o campo +0x24 NÃO é copiado por
nenhuma das duas. Layout: +0x00 dword (=1), +0x04 largura, +0x08
altura, **+0x0c num fps, +0x10 den fps**, +0x14/+0x18/+0x1c/+0x20
(desconhecido), +0x24 (não copiado), +0x28, +0x30 lista, +0x40
vetor, +0x58/+0x60, +0x68, +0x6c byte, +0x6d byte, +0x70/+0x78.
**CORREÇÃO da rodada 11: +0x0c/+0x10 são fps num/den, NÃO
largura/altura de processamento** — os dois construtores usam o
padrão (30, 1); `FUN_18012b5b0` usa o fps do objeto de mídia
(+0x288/+0x28c) quando é vídeo com fps conhecido, senão (30, 1)
com sobrescrita de objeto+0xc/+0x10. Consequência:
`FUN_180122200` devolve `(double)+0x198 / (double)+0x19c` (0.0 se
zero) — **grafo+0x230 = fps em double** — e o slot 14 do FaceTrack
em `FUN_18014c1b0` recebe o **fps (float)**, não o aspect ratio.
Os 3 call sites identificados por função: `FUN_18012b5b0`
(BackgroundSourceSwap — copia o pedido guardado `param_1+0x80`,
sobrescreve largura/altura/fps, falha → log `"BackgroundSourceSwap |
background producer retarget failed | ..."` e `0xffffe2b1`; o 2º
argumento da chamada em `0x18012bb23` não aparece no decompilado,
mas o desassembly confirma `rdx = rsp+0xf0` = a cópia do pedido
guardado), `FUN_18012cd70` (entrada do retarget de resolução —
rejeita dimensões 0, trava 4 mutexes, chama o retarget, rebind do
fundo via `FUN_18012ec50` se `+0x278 != 0`, espelha
`param_2+0x6c→+0x102`, `+0x70→+0x128`, `+0x78→+0x130`, log
`"Resolution retarget entry completed | new=<w>x<h> elapsedMs="`),
`FUN_18012ec50` (rebind da troca de fundo — retorna 0 se
`+0x718 == 0`; sem dimensões usa o cache `+0x8fc`/`+0x8f8`; se
`+0x3a8 == 0` reproduz a imagem parada em cache, log `"BG
replacement retarget replayed cached still image | size=<w>x<h>"`).
Pensamento do programador: o pedido nunca é montado do zero — é
sempre uma CÓPIA do pedido guardado, com só largura, altura e fps
sobrescritos; resolução e tempo viajam no mesmo struct.

**GUIDs — base RESOLVIDA; Extension RESOLVIDA nos dois; MsiPhase /
StdProp com base RESOLVIDA e GUID da tabela parcial.** Parser da
tabela de nomes do `nvi2.tlb` construído e verificado (768 entradas;
A = offset do typeinfo definidor; B não é offset). Tabela de GUIDs
do `.tlb`: base `0x7ba4`, passo `0x18`, 150 registros. **GUID base
`{5484B80A-784B-47E8-B6E8-F0A013C8EFC8}` = `LIBID_NVI2Lib`** (GUID da
própria biblioteca de tipos, não IID) — 3 provas: 1º registro da
tabela com `ti = 0xfffffffe`; pBaseGUID comum nas 63 entradas do
mapa `.data`; RTTI referencia `LIBID_NVI2Lib` nas bases
`IDispatchImpl`. Mapa `.data`: 63 entradas de 28 bytes em raw
`0x5a3f18..0x5a45fc`; pIIDs cobrem os 64 GUIDs da DLL exceto DLL[3]
(o LIBID) e DLL[29] `{CFDE84A5}` (StdProp — não exposto por nenhuma
classe). `IID_INVExtension` = `{B3F7D85B-02A7-4D0B-9FDE-BF16E3B96F3D}`
(ti `0x1edc`); `IID_INVExtensionSite` =
`{7DE104B3-F612-43D5-99F6-89E4888AC024}` (ti `0x1f40` + no mapa
`.data`); `IID_INVMsiPhase` = `{F98034A5-FF73-4C28-AB9C-EE71E5C0339F}`
(ti `0x2f44`); `IID_INVStandardPropertyAction` =
`{2F673647-C3E1-4588-BD37-02224217F6DE}` (ti `0x4010`). GUIDs da
tabela ainda parciais: `{6E9CBF32}` (ti `0x2fa8`, só `ppProductCode`;
provável `IID_INVMsiPhase2`, não provado — `INVMsiPhase2` tem
A=`0xffffffff`, B=`0x3ed0`, que não é início de typeinfo) e
`{CFDE84A5}` (ti `0x3fac`, só `ppNewKeyName`; **NÃO é o
StdProp** — variante irmã, não provada). Bônus: `IID_INVExtension2`
= `{83CD21A3-47B2-473B-8F7D-FDD0E86C8478}`, `IID_INVActionPhase` =
`{81D172E2-1412-452C-9DC2-285BD1084CA2}`, `IID_INVStandardAction` =
`{2AC5377C-168B-4E52-8060-F77485ABCBDA}`. **Enigma `0x64` da rodada
11 RESOLVIDO:** nome e GUID pertenciam a interfaces ADJACENTES
diferentes (nome base vs. interface exposta/numerada), não erro do
scanner.

**D3DKMT — tipos CORRIGIDOS; campo +0x21c continua PARCIAL.**
`FUN_1801164f0` relida com registradores conferidos:
`D3DKMTEnumAdapters2` 2 vezes (contagem, depois buffer contagem×
0x14); entrada de 20 bytes, 1º dword = hAdapter (exigido != 0 —
**correção: não é "índice != 0"**). Consulta 1: tipo `0x1f` (31) =
`KMTQAITYPE_PHYSICALADAPTERDEVICEIDS` (header do kernel Linux,
valor explícito 31 — a contagem ingênua da Learn errava em 1
depois do 13 porque o enum pula o 14); buffer 0x1c = 28 bytes =
`sizeof(D3DKMT_QUERY_DEVICE_IDS)` exato (`PhysicalAdapterIndex`
+0, deixado em 0, + `D3DKMT_DEVICE_IDS` 6×u32: VendorID +4,
DeviceID +8, SubVendorID +0xc, SubSystemID +0x10, RevisionID
+0x14, BusType +0x18); teste VendorID == `0x10de`. Consulta 2:
tipo `0x30` (48) = `KMTQAITYPE_QUERYREGISTRY`; buffer 0x432;
1º dword = 2 (seletor de entrada); `*(buf+0x21c) == 0`; string
WCHAR em +0x220 (265 WCHARs) = caminho do driver. Prova extra:
`D3DKMT_DRIVERCAPS_EXT` tem só 4 bytes (página Learn) —
incompatível com o buffer de 28 bytes. **Não identificado:** o
significado do seletor = 2 e o papel exato de +0x21c (hipótese
mais forte: status de saída que tem que ser 0, não provado); o
layout de `D3DKMT_ADAPTERREGISTRYINFO` não está em nenhuma fonte
pública alcançável (Learn só lista o nome; kernel não define a
struct; crate windows não expõe). Próxima tentativa: o
`d3dkmthk.h` atual do WDK.

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
0 desconhecidos).** A rodada 12 não tocou nos 8; fechou buracos do
caminho de instalação e do grafo e corrigiu 3 conclusões da rodada
11. **Novo item para a v0.4:** o FaceTrack do Broadcast recebe o
fps, não a proporção — no nosso projeto, o equivalente é registrar
que o slot de "proporção" do FaceTrack carrega na verdade a taxa de
quadros; e o pedido de retarget (resolução + fps juntos) é o modelo
a copiar: guardar a última resolução válida e só sobrescrever
largura/altura/fps a cada retarget.

### 10.32 Décima terceira rodada — .tlb re-parseado (correções), executor de quadros, reconcile com 3 modos nomeados, slot 14 com fps, D3DKMT empírico [EXE] (rodada 13)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA13.md`.

**CORREÇÃO DE BASE: o parse do `.tlb` da rodada 12 estava desalinhado.**
A tabela de nomes era lida de 0xcd04 em vez do início real do segmento
0x9f00, e o TypeInfo de offset 0 em vez da base 0x5f4; só 150 registros
GUID tinham sido lidos. O parse antigo estava deslocado +8 bytes: os
nomes saíam certos, mas o campo "A" era na verdade o hreftype da
próxima entrada. Formato correto (crate `msft-typelib` 0.2.0, docs.rs):
cabeçalho 0x54 bytes, diretório de segmentos 15×16 bytes após a tabela
de offsets; `TypeInfoBase` 0x64 bytes (+0x00 typekind, +0x04 memoffset,
+0x2C guid_offset, +0x34 name_offset, +0x4C cimpltypes, +0x4E cb_size_vft,
+0x54 datatype1); entrada de nome = cabeçalho de 12 bytes `[hreftype]
[next_hash][namelen u8][flags u8][hashcode u16]` + nome com padding a 4
(bytes de padding 0x57 'W'); GUID = 24 bytes `[GUID][hreftype]
[next_hash]`; RefRecord = 16 bytes. Parse correto de `nvi2.tlb`
(168.480 bytes): nrtypeinfos = **300**, varflags 0x41 (SYS_WIN32),
versão 1.2, 1186 nomes, 275 GUIDs (273 hreftypes distintos — a única
"colisão" é hreftype −1 compartilhado pelos 3 GUIDs stdole
{DE77BA63/64/65-517C-11D1-A2DA-0000F8773CE9}). Tipos: 140 Dispatch, 59
Coclass, 40 Interface, 30 Alias, 29 Enum, 1 Record, 1 Union. Toda
interface tem cimpl=1 (só IDispatch herdado) e size=4; as funções no
.tlb são só os métodos próprios (INVExtension 8 + 7 IDispatch = 15
slots de vtable, batendo com a rodada 9).

**As 7 tis "sem nome" — TODAS RESOLVIDAS (Dispatch):** 0x17d4 =
**INVManifestFile4** (1 func: CopyWithOverwrite, memid 30); 0x1838 =
**INVOptionHandler** (2: Option 1, InvokeHandler 2); 0x1900 =
**INVPackageDependency2** (2: Affinity 100 get+put); 0x1c20 =
**INVGlobalConfig2** (1: FindSubPackageConfigFiles 101); 0x1a2c =
**INVKeyValuePair** (7: Item 0, IsTransient 1, Key 2, Monitor 3,
Unmonitor 4); 0x1af4 = **INVList** (14: Item 0, _newEnum −4, Count 1,
ToArray 2, RemoveHead 3, RemoveTail 4, PeekHead 5, PeekTail 6, AddHead 7,
AddTail 8, RemoveAt 9, InsertAt 10, RemoveAll 11); 0x19c8 =
**INVPropertyMap** (11: Item 0, _newEnum −4, IsTransient 1, At 2, Keys 3,
Values 4, Pairs 5, Monitor 6, Unmonitor 7). GUIDs: INVManifestFile4
{55388A72-940C-47A5-ADCC-721B82250F18}, INVOptionHandler
{7580A5D0-2F14-4E43-9DFC-087237A093B7}, INVPackageDependency2
{0A294377-7442-4175-916D-4BE223CD98A5}, INVGlobalConfig2
{655C47FB-B86A-457B-BF83-53B3492C7CCA}, INVKeyValuePair
{8296EE4B-9841-4798-9739-61CAC1CD25AE}, INVList
{16ACD08B-AFC1-4DDE-8FD5-6C5B38B29076}, INVPropertyMap
{CBCC28B0-0207-4A6C-A8FB-67197F22CFA1}. Todas estão no mapa `.data`.

**{6E9CBF32} = INVMsiPhase2 — CONFIRMADO** (ti 0x2fa8, Dispatch, 2
funcs = uma propriedade `Type`, memid 200, get+put). A leitura da
rodada 12 ("único membro ppProductCode") era artefato do parse
desalinhado. INVMsiPhase = MsiFile (101), Properties (102), ProductCode
(103). **Nenhuma coclasse implementa INVMsiPhase2** — exposta só pelo
mapa `.data` (DLL[19], mapa[57]).

**ti 0x3fac = INVStandardPropertyAction — RESOLVIDO** (Dispatch, 4 funcs
= 2 propriedades: `Name` memid 101 get+put, `value` memid 102 get+put).
NÃO é interface de registro: `KeyName`/`ValueName`/`ValueType`/`value`
são de INVRegistryAction (ti 0x3ee4, 8 funcs, 4 propriedades) e
`NewKeyName` de INVRegistryAction2 (ti 0x3f48). A hipótese da rodada 12
("interface de ação de chave de registro") está refutada. GUID
{CFDE84A5-9FCC-4BED-80A7-9DBFA0DC1102}, DLL[29].

**CORREÇÃO: INVExtension3 NÃO é DLL[11].** INVExtension3 = ti 0x283c,
GUID {C49172EF-B760-4255-A159-2280D5F82F23}, Dispatch, 1 func =
propriedade `Module` (memid 9). **DLL[11]
{21433093-63FF-4527-8AB0-033BBB5B8795} = INVPropertyValue** (ti 0x28a0,
Dispatch, 6 funcs: Item 0, IsTransient 1, ChangeItem 2, Monitor 3,
Unmonitor 4). INVExtension2 = ti 0x27d8 {83CD21A3-47B2-473B-8F7D-
FDD0E86C8478} (igual à rodada 12); INVExtension = ti 0x1edc
{B3F7D85B-02A7-4D0B-9FDE-BF16E3B96F3D}; INVExtensionSite = ti 0x1f40
{7DE104B3-F612-43D5-99F6-89E4888AC024}.

**DLL[0..63] mapeado.** DLL[0] {7453EDC0-13EE-40A1-8FF-747E4B0B6C4B},
DLL[1] {F8327083-FC47-4560-A264-EFEB1E988A10}, DLL[2]
{A7500C0D-5CD5-48FD-B07B-5FD952298479} — **NÃO estão na tabela GUID do
.tlb** (275 entradas conferidas); estão no mapa `.data` (mapa[19,17,18])
— IIDs expostos para QueryInterface mas declarados só no C++ da DLL,
não no IDL. Identidade ainda desconhecida (candidato: a 3ª interface da
rodada 9). DLL[3] = LIBID_NVI2Lib. DLL[4..63] todos com nome (ex.:
DLL[8] INVInstaller19, DLL[9] INVInstallManager, DLL[19] INVMsiPhase2,
DLL[24] INVExtensionSite, DLL[29] INVStandardPropertyAction, DLL[40]
INVConstraint4, DLL[52] INVStandardPhaseDispatch2, DLL[63]
INVProxyMethod).

**Mapa `.data` da NVI2.dll — 64 slots, não 63** (NVI2.dll é PE32, base
0x10000000; mapa VA 0x105a5d18; raw 0x5a3f18..0x5a4618; entradas de 28
bytes `[d0, d1, pIID, pBase, f5, d6, d7]`): grupo A mapa[0..31] (32) +
terminador mapa[32] = `[0,0,0xffffffff,0,0,0,0]` + grupo B mapa[33..63]
(31). A rodada 12 parou em 63 e perdeu a última: mapa[63] = DLL[29]
INVStandardPropertyAction — **todos os 64 GUIDs da DLL estão cobertos**
(63 como pIID + LIBID como pBase). Depois do mapa: 8 bytes zero, depois
dados do registrador ATL (`VCRegStringValue`, `VCRegNode`,
`VCXmlBuilder`, …). Toda entrada: pBase = LIBID, f5 = 0x20001,
d0=d1=d6=d7=0 — **exceto mapa[33] (INVRejectTest, primeiro do grupo B):
d0=3, d1=15** (significado desconhecido; não é a contagem do grupo B
— 31 entradas; nem a contagem de coclasses — INVRejectTest é
implementado por 10 coclasses NVRejectTest*). **O mapa VA 0x105a5d18
tem ZERO referências de código** (busca de bytes no arquivo inteiro);
DLL[0,1,2] também só aparecem no mapa. O mapa é alcançado
indiretamente (objeto de módulo ATL / class factory), coerente com o
`InternalQueryInterface` do ATL. A LIBID é copiada para um global do
módulo ATL no init da DLL (0x10001080: `movups 0x1043b180,%xmm0` em
0x100010ed → `movups %xmm0,0x105e97ec`) — confirma o papel de pBase
(o IDispatchImpl carrega o typelib pela LIBID do módulo).

**59 coclasses NV* → interfaces resolvidas** (cadeias RefTable).
Padrão do programador: **toda coclasse de fase implementa os mesmos 4
ajudantes — INVConditionCheckHelper (0x2d50), INVValidationPhase
(0x445c), INVCloseInstallActionPhase (0x2b5c), INVActionText (0x5a3c) —
mais a sua interface de fase.** Exemplos: NVMsiPhase = INVMsiPhase + 4
ajudantes (NÃO INVMsiPhase2); NVPackage = INVPackage + INVPackage2..10
(cimpl=10 — INVPackage11..15 existem no .tlb mas nenhuma coclasse as
implementa); NVCustomPhase = INVCustomPhase + ajudantes +
INVConditionCheckHelper; NVInstallManager = INVInstallManager +
INVInstallerTest; 10 NVRejectTest* = só INVRejectTest;
NVStandardPropertyAction = só INVStandardPropertyAction.

**FUN_1801286a0 = "Process Next frame" — RESOLVIDO** (Ghidra run CoreR13,
`decompiled_r13.txt` linhas 1–366). Tira um quadro da fila
(`FUN_1801322e0`, fila em +0x50, timeout 300; fila nula → "Queue manager
is null in Process Next frame", 0x22; fila vazia → "The frame queue is
empty.", só a cada 100 vezes); roda o grafo (`FUN_180144520`, node
manager em +0x58; nulo → "Node manager is null in Process Next frame";
falha → "Error running node graph", 0x10); mede a latência
(QueryPerformanceCounter/Frequency; amostra via `FUN_180173e40`,
"Video Frame Local"); média móvel no ring buffer em +0x218 (contagem
+0x230, soma +0x238, contador +0x1b8); limiar = (DAT_180232058 / fps) ×
1,1 (constante em 0x180245be0); dispara o evento 25
("video-effects-quality-drop-lowend-GPU") quando média > limiar **E**
mais de **60 s** desde a última notificação (+0x248) **(C94 (40): ERRADO — mais de 120 s)**, via callback em
+0x240 `(0x19, 0, &evento, 0x30)`, com o log "Sending high effect
latency notification (VIDEO, event 25) | average frame latency = X ms
exceeds threshold Y ms (frame budget Z ms + 10%) | fps = F, window = N
frames, frame = M". **CORREÇÃO da rodada 3: o cooldown é 60 s, não
">120 s".** **(C94 (40): esta correcção estava errada — o cooldown é 120 s)** No fim copia o bloco de 48 bytes +0x188..0x1b7 para a saída
(descritor de 80 bytes), incrementa +0x1b8, sincroniza o stream CUDA se
+0x1c0 != 0.

**FUN_180122200 — exatamente 2 call sites** (0x180122670 no retarget
FUN_180122460; 0x180128a14 em FUN_1801286a0). Retorna o fps como double
(num/den de +0x198/+0x19c). **CORREÇÃO da rodada 12: não escreve
grafo+0x230.**

**FUN_180122370 — 4 call sites** (BackgroundSourceSwap ×2, FUN_18012caa0,
FUN_18012ec50). Se +0x50 == 0 retorna 0x22, senão `FUN_180132ec0()`. No
BackgroundSourceSwap é o **portão de enfileirar o primeiro quadro**
((grafo+0x618, &struct80, 1); falha → "BackgroundSourceSwap | first
frame queue failed | generation=<grafo+0x2a8> status=<eax>").

**FUN_1801286a0 — 7 call sites:** BackgroundSourceSwap; FUN_18012d180;
FUN_18012d360 (×2 — uma com grafo+0x3b8, outra com +0x618); FUN_18012df60;
FUN_18012e750; FUN_18012ec50. Seis passam grafo+0x618, uma passa
grafo+0x3b8 (segundo sub-objeto processador). As 4 funções do meio
(0x18012d180, 0x18012d360, 0x18012df60, 0x18012e750) seguem sem nome.

**FUN_18014c1b0 = reconcile por hash FNV-1a — RESOLVIDO, 4 call sites,**
todos (node_manager, &bloco48, hash_owner=grafo+0x60): FUN_180129510
(atualizar parâmetros — "Setting effect parameters for N effects"),
FUN_180146450 (init total), FUN_180149230 (reconfigurar), FUN_18014b770
(retarget). Para cada nó no bucket do node manager que casa com
nome+config do bloco: se o nome é "NvMaxine_FACE_TRACK" e fps den != 0
→ chama o **slot 14 da vtable (0x70) com o fps float =
(double)bloco+0x18 / (double)bloco+0x20**; depois os slots 0x18 e 0x20
(configurar/aplicar). Segunda fase sobre a lista em param_1+0xb0
(pós-processamento): contagem de presets divergente → log "Post process
parameter preset co..." e retorno −1; senão, por id u32 (pulando 0x16),
busca no hash de param_3 e chama slots 0x18/0x20.

**Slot 14 do FaceTrack — RESOLVIDO o que faz com o fps:** recebe o fps
como float e o **guarda no nó em +0x14** (implementação do slot 14,
rodada 9). O fps depois é usado pelo Run (slot 6). A nota de plano da
rodada 12 estava mal associada: FUN_18014c1b0 **não é** o slot 14 — é a
função de reconcile que **chama** o slot 14. Correção de leitura: o
Ghidra mostrou o 1º argumento de FUN_18014c1b0 como "local_58" em
FUN_180146450/FUN_180149230; o disassembly prova rcx = param_1 (node
manager), rdx = &bloco48, r8 = 3º argumento.

**Orquestrador FUN_180126460 (0x180126460..0x180128380) — RESOLVIDO:**
despacha os 3 modos de remontar o grafo (rodada 6) com (node_manager =
grafo+0x58, &bloco48 de grafo+0x188, hash_owner = grafo+0x60): flag != 0
→ **FUN_18014b770 = retarget** ("Failed to retarget Node Manager",
"Could not retarget node graph buffers", `FUN_180149c80` por grafo);
senão, se a lista em 0x400(%rbp) != NULL → **FUN_180149230 =
reconfigurar/incremental** ("Failed to reconfigure Node Manager",
"Could not initialize newly created [node graph]", só os grafos novos);
senão → **FUN_180146450 = init total** ("Failed to initialize Node
Manager", "Could not initialize node graphs", `FUN_1801453e0` por grafo
da lista em +0xc0 + pós-processamento em +0xb0 + `FUN_18014d110`).
Pensamento do programador: todo reconcile começa por FUN_18014c1b0
(reaplicar os parâmetros aos nós existentes, com o fps para o
FaceTrack) e só depois decide o modo. Um portão, três caminhos.

**Campos do pedido (ângulo 2):** bloco ativo de 48 bytes (grafo+0x188):
+0x00=0, +0x04=3, +0x08 largura, +0x0c altura, +0x10 fps num u32, +0x14
fps den u32, +0x18 fps num u64, +0x20 fps den u64, +0x28 ?, +0x2c byte
(de grafo+0x175). Pedido guardado (grafo+0x108, 0x80 bytes): +0x00 dword
(=1; 0 impede o retarget do compositor), +0x04 largura, +0x08 altura,
+0x0c fps num, +0x10 fps den, +0x14/+0x18 comparados no retarget (e
contra largura/altura em bVar5 — hipótese: segundo par largura/altura,
p.ex. resolução de origem; NÃO confirmado), +0x1c/+0x20 ?, +0x24 NÃO
copiado por nenhum copiador, +0x28 ?, +0x30 cabeça de lista, +0x40
vetor, +0x58/+0x60 ?, +0x68 ?, +0x6c/+0x6d bytes, +0x70/+0x78 ?.
**Quem lê grafo+0x230:** Process Next frame lê o +0x230 **do sub-objeto
que recebe** (grafo+0x848 ou grafo+0x5e8); o +0x230 **do grafo em si** é
escrito pelo retarget (fps×5) mas nenhum leitor foi encontrado — nenhum
call site passa o grafo em si.

**D3DKMT_ADAPTERREGISTRYINFO — layout empírico (ângulo 3, parcial).**
Imports confirmados pelas strings em VA: `gdi32.dll` (UTF-16 em
0x1802438a0), `D3DKMTEnumAdapters2` (0x1802438b8),
`D3DKMTQueryAdapterInfo` (0x1802438d0), prefixo L"\SystemRoot\system32\"
(UTF-16, 21 WCHARs, 0x1802438e8). Consulta 1: Type=31, buffer 28 bytes
(LocalAlloc LMEM_ZEROINIT) = `D3DKMT_QUERY_DEVICE_IDS`
(PhysicalAdapterIndex +0, VendorID +4 == 0x10de). Consulta 2: Type=48,
buffer 0x432 bytes; buffer[0]=2 (seletor de entrada); buffer+0x21c tem
que ser 0 (status de saída — **provado agora**: `cmp %ebx,0x21c(%rax);
jne` caminho de falha); string WCHAR em +0x220 (máx. 265 WCHARs) =
caminho do driver em forma NT. Depois: copia o caminho para o buffer de
saída; se começa com "\SystemRoot\system32\" → remonta como
`GetSystemDirectoryW()` + ("\" se preciso) + (caminho+21 WCHARs).
**Propósito: localizar o arquivo do driver no disco para o verificador
de assinatura (rodadas 10/11).** O que diz o WDK atual (Learn, lido
2026-12-04): a ordem do enum dá 30=PHYSICALADAPTERDEVICEIDS,
31=DRIVERCAPS_EXT, 47=QUERYREGISTRY, 48=KMD_DRIVER_VERSION;
`D3DKMT_ADAPTERREGISTRYINFO` = 4×WCHAR[MAX_PATH] (2080 bytes); a nota de
QUERYREGISTRY diz que o private data é a struct "where the last field
is actually variable-sized by the caller". **DIVERGÊNCIA honesta (+1):**
o código usa 31 e 48 — exatamente +1 em relação à ordem atual do Learn
nos dois casos. As identidades são provadas pela **forma dos buffers**,
então Type 31 = PHYSICALADAPTERDEVICEIDS e Type 48 = QUERYREGISTRY **no
header com que este binário foi construído**; a lista atual do Learn
está deslocada em 1. A struct de 4 strings (0x820) **não bate** com o
layout observado (0x432); os bytes do meio +0x04..0x21b nunca são lidos
por este código — significado desconhecido a partir deste binário.
**Faltam os nomes dos campos no `d3dkmthk.h` real.**

**CORREÇÃO (14ª rodada, ver §10.33): a "divergência +1" acima NÃO
existe.** Dois headers reais (UAPI do Linux + winapi-rs 0.3.7, do
Win10 SDK) confirmam que o enum é 30=`PHYSICALADAPTERCOUNT`,
31=`PHYSICALADAPTERDEVICEIDS`, 47=`GET_DEVICE_VIDPN_OWNERSHIP_INFO`,
48=`QUERYREGISTRY`, 49=`KMD_DRIVER_VERSION` — o binário (31 e 48)
está certo pelo header real; a leitura do Learn na rodada 12 é que
omitira `PHYSICALADAPTERCOUNT`=30. O struct `D3DKMT_QUERYREGISTRY`
não existe em header público alcançável; o layout empírico
(+0x00=2, +0x21c=0, +0x220 caminho WCHAR) continua valendo, com os
nomes dos campos do meio como inferência.

**Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais, 0
desconhecidos).** A rodada 13 não tocou nos 8; fechou GUIDs, executor,
reconcile, slot 14 e o layout empírico do D3DKMT, e corrigiu 4 conclusões
(cooldown 60 s **— C94 (40): ERRADO, é 120 s**, FUN_180122200 não escreve +0x230, FUN_18014c1b0 não é o
slot 14, INVExtension3 não é DLL[11]). **Novo item para a v0.4:** o
aviso de latência alta usa cooldown de **60 s** entre avisos **(C94 (40): ERRADO — 120 s)** (não
120 s); e o padrão "reconcile sempre reaplica os parâmetros antes de
decidir o modo" (init total / só os novos / retarget de buffers) é o
modelo a copiar para recarregar o nosso grafo.

### 10.33 Décima quarta rodada — fila, orquestrador, loops FG/BG, D3DKMT fechado, parciais 2/3/4 [EXE]+[NET] (rodada 14)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA14.md`.

**Run Ghidra CoreR14:** projeto `~/workspace/ghidra_proj_r14/ghidra_proj29`,
script `DecompileAddrsR4` (reutilizado da rodada 13),
`~/.cache/bc14/decompiled_r14.txt` (2.146 linhas), exit=0 (~325 s).
1ª tentativa FALHOU (exit=1 em 21 s): `analyzeHeadless` exige que o
diretório do projeto exista — lição da rodada 3 reaplicada
(`mkdir -p "$P/ghidra_proj29"`).

**FUN_180132ec0 = `QueueManager::Push` [EXE].** Assinatura
`(fila, descritor80, esperar)`. Ring buffer: capacidade +0x00, mutex
+0x08, base do buffer +0x130, leitura +0x148, escrita +0x14c,
contagens +0x150/+0x154, slot 0x50 = 80 bytes (descritor do quadro).
Cheia + `esperar==0`: **descarta o quadro mais antigo**, log
`"Dropping frame: "`. Cheia + `esperar!=0`: **espera até 300 ms**
(300.000.000 ns, mesma conversão ns de `QueryPerformanceCounter` do
`Process Next frame`); se expirar, log
`"Localprocessing frame push timeout occurred."` e retorna 5. Cada
push faz transferência **BGRA→BGR** (NvCV); falha loga
`"QueueManager::Push: BGRA to BGR transfer failed (NvCV_Status="`
e retorna 0x14 (20). Sucesso: contagens++, escrita = (escrita+1) %
capacidade, notifica a condition variable. Retornos: 0 ok, 5 timeout,
0x14 falha de transferência. `FUN_180122370` (rodada 13) é o portão:
fila em sub+0x50 == 0 → 0x22; senão Push com `esperar=1` — o
**primeiro quadro espera, não descarta**.

**FUN_180126460 = orquestrador `NodeGraphRetention`, inteiro [EXE].**
`(grafo, retarget?)`. Mede tempo com `QueryPerformanceCounter` (log
`elapsedMs`). Se pedido+0x00 == 0, atualiza o compositor com o bloco
ativo (`FUN_180136910`/`FUN_1801377c0`). `FUN_180123c50` converte os
parâmetros de efeito (falha → `"Failed to convert effect parameters
while initializing node graph, status="`). Se o node manager (+0x58)
é nulo, aloca 0x1068 bytes e constrói (`FUN_18013ee20`);
`FUN_180143190` monta a cadeia de efeitos (falha → `"Node graph
creation failed with error "` + destrói o manager). **Despacho
confirmado no decompilado:** `param_2==0` e manager era nulo →
**`FUN_180146450` (fresh)**; `param_2==0` e manager existia →
**`FUN_180149230` (incremental)**; `param_2!=0` →
**`FUN_18014b770` (retarget)** — os 3 com
`(manager, &bloco48, grafo+0x60)`. Depois: `FUN_18013f850` aplica o
estado interno em cache (falha → `"Failed to apply cached internal
state with status "` + destrói o manager) e loga
`"NodeGraphRetention | reconcile done | mode=fresh|incremental|
resolution-retarget requestedPresets=… missingPresets=…
effectMapSize=… vsrEnabled=… postProcessInit=… postProcessDeactivate=…
fgxEnabled=… fgxMultiplier=… elapsedMs=…"`. O ramo `else` (VSR) cuida
do grafo de pós-processamento (`"VSR post-process output size |
requested="`, `"Post-processing node graph creation failed with error "`,
`"Failed to destroy stale node graph with error "`).
**Pensamento do programador:** um portão, três caminhos — e tudo é
logado com o modo e os contadores. O reconcile SEMPRE reaplica os
parâmetros nos nós existentes antes de decidir o modo
(`FUN_18014c1b0` dentro de cada modo, rodada 13).

**FUN_18012d180 = `BG Start Streaming` (loop do fundo) [EXE].** Log
`"Failed to set HPCtx in BG Start Streaming"`. Loop enquanto +0x278
(streaming) != 0 e +0x27a (parar) == 0. A cada volta monta o descritor
de 48 bytes com resolução/fps de grafo+0x84..+0x90 (`+0x00=0, +0x04=3`,
`local_c8 = 0x300000000`), trava o mutex +0x1d8, chama `Process Next
frame` no **sub-objeto +0x618 (BG)**, destrava; se retorna 0 e +0x3a8
== 0, encerra. É a thread que alimenta o grafo do fundo ao vivo.

**FUN_18012d360 = `FG Start Streaming` (loop da frente) [EXE].** Log
`"Failed to set HPCtx in FG Start Streaming"`. Loop
`do…while (*(grafo+0x100) != 0)` (flag FG). A cada quadro FG:
descritor de grafo+0x04..+0x10, trava mutex +0x138, `Process Next
frame` no **sub-objeto +0x3b8 (FG)**. Depois o **catch-up do BG**: se
+0x904, +0x278 e +0x3a8 ligados, calcula o alvo
`lVar6 = (918 × 908 × fps_den) / (910 × fps_num)` e chama `Process
Next frame` no **+0x618 (BG)** com descritor zerado até
`*(grafo+0x920)` (`current_bg_idx_pull_`) alcançar o alvo; a cada
sucesso +0x920++; 100 falhas seguidas → log `"BG pull stalled:
current_bg_idx_pull_=X target=Y last_status=Z; abandoning catch-up
for this FG frame"`. Depois pós-processamento (`FUN_180125670`,
`"post-process-execute"` / `FUN_180134a10`, `"post-process-transfer"`)
e entrega do quadro pronto pelo callback em +0x128
`(buffer, largura×altura×4, timestamp)`; se falhar, callback com
`(0, 0, status)`. Callback por quadro em +0x130 se +0x6d != 0.
**O grafo tem DOIS processadores:** FG em +0x3b8 e BG em +0x618, cada
um com sua fila (+0x50), manager (+0x58), ring (+0x218), janela
(+0x230), soma (+0x238) e contador (+0x1b8); o loop FG puxa o BG para
não deixar o fundo atrasar.

**FUN_18012df60 = `BG Stop Streaming` (parada do fundo) [EXE].** Se
+0x27a estava ligado, escreve o status em +0x2b0: byte=4, código
**0xffffe2af (−7505)**, geração de +0x2a8, byte de +0x27b, e acorda a
condition +0x2c8. Zera +0x27a/+0x27b/+0x280/+0x288, copia +0x290→
+0x298. Se `FUN_180128450(+0x618)` diz que há quadro pendente, roda
`Process Next frame` uma última vez no +0x618 (dreno). Zera +0x278 e
+0x279. Dá join na thread BG (handle +0x118, id +0x120; aborta se for
a própria thread). Se +0x718: `FUN_180122eb0(+0x618)` (limpa a fila
BG). Se +0x880: `FUN_18011d780()` e zera. Depois percorre a lista de
entradas de 0x2c0 bytes (a mesma de `BackgroundSourceSwap`) e, na
entrada tipo 2, copia +0x2a0/+0x2a4 para grafo+0x8c/+0x90 **e**
+0x908/+0x910 (numerador/denominador do catch-up BG/FG), zera
+0x918, põe +0x920 = −1 e liga +0x279. **É aqui que a resolução do
fundo nasce: da entrada tipo 2 da lista de fontes.**

**FUN_18012e750 = `BackgroundSourceSwap` — prepare [EXE].** Retornos:
0xffffffd7 (−41) se param_3 == 0; 0xffffffd8 (−40) se não há entrada
tipo 2 ou processador é `"offline pull-mode"`; 0xffffe2ab (−7509) se
`"structural reconcile required | reason=processor-idle"` (FG não
streaming/inicializado ou BG não inicializado, com
`foregroundStreaming/foregroundInitialized/backgroundInitialized/
media=image|video`); 0xffffe2aa (−7510) se `"another swap is
pending"`; 0 ok. No sucesso: copia o pedido (`FUN_180121d30`
grafo+0x310 ← grafo+0x80), copia flags (+0x390=+0x3a8, +0x391=+0x278,
+0x392=+0x279) e razão (+0x398=+0x908, +0x3a0=+0x910), põe +0x27b =
mídia-é-vídeo, copia 4 ints da entrada (+0xa6..+0xa9 → +0x280..+0x28c),
`FUN_180077b30(+0x290, lista)`, zera +0x27c/+0x279, liga +0x27a=1
(troca pendente), **incrementa a geração em +0x2a8** (0 vira 1),
escreve o status (+0x2b0=1, +0x2b4=0xffffe2aa, +0x2b8=geração,
+0x2c0=+0x27b), acorda +0x2c8, drena um quadro no +0x618, dá join na
thread BG, escreve `*param_3 = geração` e loga
`"BackgroundSourceSwap | prepared | generation=N media=image|video"`.
Família de erros 0xffffe2xx: −7503 (retarget), −7505 (stop), −7509
(reconcile), −7510 (swap pendente). O executor da troca (que enfileira
o primeiro quadro via `FUN_180122370`) é `FUN_18012b5b0` — não
descompilado nesta rodada.

**FUN_18014d110 = executor (revisado linha por linha, run 7) [EXE].**
Valida os nós da lista +0xc0; acha o nó resize
(`"NvMaxine_NPP_RESIZE"`); monta a tabela ordenada de estágios
**(id, nome)**: {6 Denoising}, {12 Transfer}, {7 GazeRedirection}, {1
NvMaxine_FACE_TRACK}, {19 STUDIO_RELIGHTING}, {0 GreenScreen}, {2
NvMaxine_NPP_BLUR} — cada id é buscado no mapa +0xd0 pelo **hash
FNV-1a** dos 4 bytes do id (base 0xcbf29ce484222325, primo
0x100000001b3), casa por nome e entra na lista de execução; flags
FaceTrack presente / Relighting presente. Depois **amarra a cadeia**:
saída do nó anterior (+0x58) vira entrada do próximo (+0x50),
+0x13 = 1 (amarrado); casos especiais: se há resize e o nó é
GreenScreen, sem FaceTrack a máscara vem do buffer de entrada e
resize+0x11 = 0, com FaceTrack resize+0x11 = 1; Denoising/Gaze com
FaceTrack presente passam por `FUN_18014cad0`; **máscara AIGS**: Blur
e Relighting recebem a máscara do GreenScreen via slot +0x58 e
habilitam via slot +0x60 (=1); se a máscara é nula, loga **"AIGS
mask is invalid"** e continua. Erro → `FUN_18013f3f0` + retorno do
código.

**FUN_1801453e0 = init de um grafo (revisado linha por linha, run 8)
[EXE].** `(node_manager, descritor_do_grafo)`; só roda se o descritor
é o grafo de pós-processamento (`param_2 == manager+0xb0`). Para cada
amarração (entradas de 0x18 bytes): nó+0x11 = 1, +0x13 = 0, +0x50 =
saída anterior, +0x58 = próxima entrada; nó ainda não inicializado →
trava o mutex global DAT_1802c4990, chama o **roteador
FUN_180144d80(manager, nó, *descritor)**; falha → nó+0x50 = nó+0x58
= 0 e log `"Failed to initialize node <nome>"`. Logs: `"Post process
graph binding is in..."` / `"Post process graph binding count..."`.
Erro de contagem → −1. Segunda volta (vetor simples de nós): último
nó → saída = descritor+0x14; demais → saída = descritor+4; roteador
com 2 args. Erros: −6 / −12 (−0xc).

**FUN_180149c80 = retarget de um grafo (revisado linha por linha, run
8) [EXE].** `(node_manager, descritor)`. Nulo → −12; saída nula → −6.
Compara as dimensões guardadas (descritor+0x25..0x27) com o alvo
(descritor+0x14); se mudou, loga `"Retargeted" … "retained-graph"` e
atualiza as dimensões. Por nó de pós-processo: slot +0x48 = reset do
estado (falha → `"Could not reset post-process node state while
retargeting"`); se as dimensões mudaram, slot +0x50 = retarget dos
buffers; se falhar, log `"Initializing post-process node after output
retarget"` e **destrói (slot +0x28) e recria (slot +0x08)** o nó —
falhas → `"Could not destroy/recreate post-process node while
retargeting"`.

**Ângulo 2 — quem lê/escreve grafo+0x230 e grafo+0x848: PARCIAL, com
correção de método [EXE].** A varredura por offset sozinho mistura
objetos diferentes. +0x848 aparece em vários structs grandes que NÃO
são o grafo: em `FUN_180161990`, +0x848 é um **nível discreto 0/1/2/3**
calculado de um float por limiares (constantes em 0x180249a60/64/68),
com floats em +0x84c/+0x850 — um quantizador de nível, não contador;
em `FUN_1800cc710`, o padrão `(0x840−1) & 0x848` indexando elementos
de 8 bytes é um **índice de ring buffer** (base +0x838, tamanho
+0x840, índice +0x848, restantes +0x850) — incompatível com o layout
vetor-do-`Process Next frame`. Cada função precisa da prova de que o
registrador-base é o grafo. Sem essa prova, o acesso NÃO conta.
**Provado para o grafo:** o campo existe e é a **janela da média
móvel do processador BG**: grafo+0x830 = início do vetor (+0x218 do
sub-objeto), +0x838 = fim (+0x220), +0x840 = capacidade (+0x228),
**+0x848 = tamanho da janela (+0x230)**, +0x850 = soma (+0x238).
`Process Next frame` (re-verificado no `bc13/decompiled_r13.txt`,
linhas 193–206) lê +0x230 como contagem/limite (`!= 0`), soma a
latência do quadro em +0x238 (double) e calcula `(fim−início)/8` =
nº de amostras; o contador de quadros +0x1b8 é incrementado no fim
(+1 por quadro). **Escritores do +0x230 do grafo em si (janela):** o
retarget escreve fps×5 (5 s de quadros: 150 a 30 fps) e redimensiona
o vetor em +0x218. **Escritores do +0x848 (janela do BG):** os
construtores `FUN_180020aa0` (escreve **15** — janela padrão de 15
quadros = 0,5 s a 30 fps) e `FUN_180076840` (escreve 0), ambos
chamados de `FUN_18001f0a0` (área do construtor de cópia/moção do
grafo); `FUN_180021060` **copia 16 bytes em +0x230** (janela + soma)
de um objeto para outro (`movups`). **Leitor do +0x848 com base
provada:** `FUN_180160ed0` — `%rbx` = 1º argumento
(`mov %rcx,%rbx`), lê +0x50 (fila) e +0x58 (node manager), os mesmos
offsets que `Process Next frame` usa no sub-objeto; 4 leituras de
+0x848 (incl. bytes +0x848..+0x84b). **Não resolvido (fica para a
rodada 15):** as funções de entrada de thread `FUN_1800cc710` /
`FUN_1800cac10` (escolhidas por flag +0x154 em `FUN_1800d5120`, que
cria a thread com `call 0x1801df1f8`) — o argumento passado à thread
ainda não foi provado ser o grafo, e o padrão de índice de ring em
+0x838..+0x850 contradiz o layout vetor. Idem `FUN_180139a30` /
`FUN_18013d790` (escrevem +0x848; base com o mesmo fingerprint de
objeto grande, sem prova) e `FUN_1800774e0` (destrutor; escreve
+0x848). Próximo passo: descompilar `FUN_180160ed0` por inteiro +
provar o argumento da thread em `FUN_1800d5120`. Varredura salva em
`~/.cache/bc14/offsets2.txt` (63 acessos); script
`~/.cache/bc14/scan_offsets2.py`.

**Ângulo 3 — d3dkmthk.h real: enum CONFIRMADO, divergência "+1"
REFUTADA [EXE]+[NET].** Fontes: (a) patch do kernel Linux (spinics,
"[RFC PATCH 1/4] gpu: dxgkrnl: core code") que traz
`include/uapi/misc/d3dkmthk.h` com 1.945 linhas — o próprio autor diz
que o header foi "portado do header do Windows de uma vez" e que é
interface binária que "não pode ser mudada, porque tem que ser
binariamente compatível com o modelo de gráficos do Windows"; (b)
crate winapi-rs 0.3.7, arquivo `src/km/d3dkmthk.rs` (espelho Chromium,
blob 9ac551cee7d95e8078e91ea15679d0096681507c) — portado à mão a partir
do Windows 10 SDK. Os dois concordam exatamente:
`KMTQAITYPE_PHYSICALADAPTERCOUNT = 30`,
`PHYSICALADAPTERDEVICEIDS = 31`, `DRIVERCAPS_EXT = 32`,
`GET_DEVICE_VIDPN_OWNERSHIP_INFO = 47`, `QUERYREGISTRY = 48`,
`KMD_DRIVER_VERSION = 49`, `ADAPTERREGISTRYINFO = 8`,
`ADAPTERREGISTRYINFO_RENDER = 54` (o enum pula o valor 14:
DRIVERVERSION=13, ADAPTERTYPE=15). **CORREÇÃO da rodada 13:** NÃO há
divergência "+1" entre o binário e o header real. O Type 31 usado
pelo Core é `PHYSICALADAPTERDEVICEIDS` e o Type 48 é
`QUERYREGISTRY`, exatamente como o header manda. O que estava errado
era a leitura da página Learn na rodada 12: ela omitia o enumerador
`PHYSICALADAPTERCOUNT = 30`, e isso deslocou todos os valores
seguintes em −1 naquela leitura (30/47 em vez de 31/48). **Query 1
(Type 31) — fechada:** buffer de 28 bytes =
`D3DKMT_QUERY_DEVICE_IDS`, VendorID em +4 == 0x10de. **Query 2
(Type 48) — layout empírico completo, nomes dos campos INFERIDOS
(não provados por header):** buffer de 0x432 bytes; +0x00 = 2
(seletor de entrada); +0x21c tem que ser 0 (status de saída); string
WCHAR em +0x220 com no máximo 265 WCHARs (0x220 + 0x212 = 0x432
exato) = caminho do driver em forma NT. Reconstrução aritmética:
+0x00 QueryType (2 = pedido do caminho da imagem do driver), +0x04
QueryFlags, +0x08 ValueName[260] (520 bytes → 0x210),
+0x210/+0x214/+0x218 três UINTs, +0x21c Status, +0x220 OutputString.
O struct `D3DKMT_QUERYREGISTRY` **não existe em nenhum header
público alcançável** — não está no port UAPI (só o valor do enum),
não está no winapi-rs 0.3.7 (só o enum), não está no ReactOS, não
está documentado no Learn (a página `D3DKMT_ADAPTERREGISTRYINFO`
descreve outra coisa: 4×WCHAR[MAX_PATH], 0x820 bytes — incompatível
com o buffer 0x432 observado; são structs diferentes:
`ADAPTERREGISTRYINFO` é o tipo 8, `QUERYREGISTRY` é o tipo 48). Os
bytes +0x04..+0x21b nunca são lidos por este código — o nome de cada
campo do meio segue desconhecido a partir deste binário. **Ângulo 3
= FECHADO no que o binário + headers reais provam; o resto fica como
inferência registrada, não como fato.**

**Parciais 2, 3 e 4 — prioridade do Tonny (ordem 2026-12-04 11:04 -03)
[EXE]+[NET].** Primeiro 2, 3 e 4; o 1 (pesos) só depois da estrutura
completa, com o tempo; o 5 (latência no PC dele) só testando, com
toda a informação primeiro.

- **Executável — inventário NvAR completo (15 strings, igual à 5ª
  rodada):** Config: `CUDAStream`, `EnableLookAway`,
  `EyeSizeSensitivity`, `Landmarks_Size`, `ModelDir`, **`Temporal`**,
  `UseCudaGraph`; Entrada: `Height`, `Image`, `Width`; Saída:
  `BoundingBoxes`, `GazeDirection`, `Image`, `OutputGazeVector`,
  `OutputHeadTranslation`.
- **`Temporal` = 1 é da DETECÇÃO DE ROSTO, não do olhar [EXE]:**
  `FUN_18015f260` é o setup do `FaceBoxDetection` — põe ModelDir,
  CUDAStream e `Temporal` via o thunk SetS32 `FUN_180155670`
  (`mov $0x1,%r8d` em 0x18015f946, `lea Temporal` em 0x18015f94c, VA
  0x180249910), e a string de erro logo depois é "Error setting face
  tracking mode in Face Detection" (VA 0x180249930) / "Error loading
  FaceDetection effect" (VA 0x180249968). O setup do GazeWarp
  (`FUN_1801672a0`) põe ModelDir, CUDAStream, `UseCudaGraph`=0,
  `Landmarks_Size`=68, `EyeSizeSensitivity`=3, `EnableLookAway` — e
  saídas (vetor de olhar, translação da cabeça, direção do olhar).
  **Sem `Temporal`, sem `DetectClosure`, sem nenhum limiar no olhar.**
  Não confundir com o `temporal` do NIM (padrão `0xffffffff`) — é
  outro parâmetro, do recurso de contato visual do NIM.
- **Formato do modelo confirmado: `.trtpkg` (pacote TensorRT) [EXE]:**
  `".trtpkg"`, `"TRTpkg is missing from the "` (VA 0x180242798,
  logada em `FUN_180111240` com o caminho do ModelDir — a checagem
  de arquivo ausente do carregador de modelo), `"Face Gaze Warp
  Models"` (VA 0x180246b88) e `"nvbcast_ar_gw"` (VA 0x180246b78,
  ambas em `FUN_180130ad0` = `getOTAPaths`). Utilitário OTA: nomes
  de áudio `.trtpkg` (`/denoiser_48k.trtpkg`,
  `/dereverb_48k.trtpkg`, `/dereverb_denoiser_48k.trtpkg`,
  `/studio_voice_low_latency_48k.trtpkg`,
  `/studio_voice_mic_profiles_48k.trtpkg`), `"Downloading models for
  GPU index = "`, `"Face Gaze Warp Models"`, `"Face Detection
  Models"` — mas **nenhum nome de arquivo `.trtpkg` do olhar e
  nenhuma URL de download** no utilitário (só URLs de CRL/OCSP da
  DigiCert — revogação de certificado, não download de modelo).
- **Parcial 3 — prova negativa reforçada no cliente [EXE]:** ZERO
  ocorrências de `closure`, `occlu`, `blink`, `confiden` no Core (só
  `threshold` em contextos de monitor de performance:
  `perf_monitor_stats_threshold*`, `threshold_avg/max/min`,
  `stderrthreshold`). `DetectClosure` = 0 ocorrências em todos os
  binários (rodadas 2/3). O cliente nunca põe nenhum parâmetro de
  oclusão — os únicos controles do olhar que ele põe são
  `EyeSizeSensitivity` (2–6) e `EnableLookAway`. Qualquer número
  interno de oclusão vive dentro do modelo `.trtpkg` (pacote OTA).
- **Parcial 4 — prova negativa no cliente [EXE]:** ZERO ocorrências
  de `normali`, `frontal`, `quaternion` no Core; as strings de
  `rotation` são só rotação do quadro de vídeo (`"Honoring source
  rotation of "`, `"rotation angle: "`, transposição NPP para
  rotação, `encodeVideo: … rotation …`). O cliente NÃO faz
  normalização pela pose — ele passa Imagem + landmarks + translação
  da cabeça (`OutputHeadTranslation`, 3 floats) para o modelo; o
  recorte 256×64 normalizado pela pose é feito DENTRO do modelo
  (`nvARPose.dll` / `.trtpkg`).
- **`NvMaxineModels.nvi` lido por completo (197 linhas) [EXE]:**
  pacote `NvModels` v0.9.0.5, timestamp 2022-08-23,
  `skipotadownload=true` (propriedade morta, rodada 8), constraints
  `NvBroadcastMinDrvCheck` + `NvBroadcastSupportedGPUCheck`, driver
  `SupportedDriverVersion` 572.61, fase `installOTADependencies`
  roda o utilitário OTA (`--uninstall` na desinstalação). Nenhum
  detalhe do pacote do olhar no `.nvi` (os 9 pacotes vêm do
  `FeatureVersionList.txt`). `FeatureVersionList.txt` (232 bytes, 9
  pacotes v0.8.0): `nvbcast`, `nvbcast_vfx_gs_v0_8`,
  `nvbcast_ar_fd_v0_8`, `nvbcast_afx_bnr_v0_8`,
  `nvbcast_afx_rec_v0_8`, `nvbcast_afx_bnrrec_v0_8`,
  `nvbcast_vfx_lld_v0_8`, **`nvbcast_ar_gw_v0_8`** (AR Gaze Warp — o
  pacote do modelo de contato visual), `nvbcast_afx_stdvoice_v0_8`.
  O diretório `NvMaxineModels/` tem só `FeatureVersionList.txt`,
  `MaxineThinClientExt.dll`, `NvBroadcastInstallerOTAUtility.exe`,
  `NvMaxineModels.nvi`, `opencv_world4100.dll` — nenhum arquivo de
  modelo.
- **Tabela COMPLETA de parâmetros do contato visual (AR SDK 1.1.0,
  Tabela 3-7; NIM 1.1.0, mesmos nomes em snake_case) [NET]:**
  `ModelDir` (pasta dos `.trtpkg`); `BatchSize` máx. 1 no olhar;
  `Landmarks_Size` 68/126; `LandmarksConfidence_Size` 68/126;
  `GazeRedirect` (ligado = estima + redireciona; desligado = só
  estima); `Temporal` (0/1, otimização temporal dos landmarks);
  `DetectClosure` (flag 0/1, **padrão On no AR SDK / 0 no NIM**);
  `EyeSizeSensitivity` (**faixa 2–5 no AR SDK / 2–6 no NIM**,
  padrão 3); `UseCudaGraph` (bool, padrão False); `EnableLookAway`
  (bool, padrão false — "os olhos seguem as mudanças relativas do
  olhar estimado durante o período de desvio"); `LookAwayOffsetMax`
  (0–10, padrão 5); `LookAwayIntervalMin` (1–600, padrão 100);
  `LookAwayIntervalRange` (1–600, padrão 250);
  `GazePitchThresholdLow` (10–35°, padrão 20),
  `GazePitchThresholdHigh` (10–35°, padrão 30),
  `GazeYawThresholdLow` (10–35°, padrão 20),
  `GazeYawThresholdHigh` (10–35°, padrão 30),
  `HeadPitchThresholdLow` (10–35°, padrão 15),
  `HeadPitchThresholdHigh` (10–35°, padrão 25),
  `HeadYawThresholdLow` (10–35°, padrão 25),
  `HeadYawThresholdHigh` (10–35°, padrão 30); `temporal` só no NIM
  (uint, padrão `0xffffffff` — "quando ligado, o cálculo de
  landmarks do contato visual é otimizado temporalmente").
  Entradas (Tabela 3-8): `Image` (BGR 8 bits, buffer CUDA
  `NvCVImage`), `Width`, `Height`, `Landmarks` (opcional). Saídas
  (Tabela 3-9): `Landmarks`, `HeadPose` (`NvAR_Quaternion`,
  convenção OpenGL: x = direita da câmera, y = cima, z = em direção
  à câmera), `LandmarksConfidence`, `BoundingBoxes`,
  `OutputGazeVector` (pitch e yaw **em radianos**),
  `OutputHeadTranslation` (x,y,z), `GazeDirection` (dois
  `NvAR_Point3f` por elemento: centro entre os olhos + vetor
  unitário da direção do olhar, para visualização).
- **O que isto muda em cada parcial [NET]:** Parcial 2 — arquitetura
  conceitual completa (encoder-decoder desembaraçado, fatores
  latentes, estados Ri por ângulos de rotação, decoder regenera o
  patch 256×64; ~4M imagens, 25% sintéticas; Key68/Key126); camada
  por camada continua DESCONHECIDO (vive no `.trtpkg`). Parcial 3 —
  semântica exata do `detect_closure` (NIM 1.1.0): desligado =
  estimativa continua durante a oclusão (modo só-estimativa);
  ligado = piscada/oclusão travam a redireção; divergência de
  padrão confirmada (AR SDK On vs NIM 0); no Broadcast vale o padrão
  do AR SDK: **LIGADO**; nenhum limiar numérico publicado — é flag
  0/1. Parcial 4 — pose usada DUAS vezes (normaliza o recorte 256×64
  E alimenta a rede); matemática exata continua DESCONHECIDA. Números
  do cone com semântica exata: Low = onde a transição COMEÇA; High =
  onde termina (redirecionado = estimado, redireção desligada);
  transição linear Low→High; faixa permitida 10–35° cada.
- **O que o cliente do Broadcast põe de fato [EXE]:** ModelDir,
  CUDAStream, `UseCudaGraph`=0, `Landmarks_Size`=68,
  `EyeSizeSensitivity`=3, `EnableLookAway`. **Nunca põe:** `Temporal`
  (do olhar), `DetectClosure`, `GazeRedirect`, nenhum dos 8 limiares
  Low/High, nenhum dos 3 parâmetros de lookaway. Tudo o que o cliente
  não põe vale o padrão do AR SDK — no Broadcast: `DetectClosure` =
  On, limiares = 20/30, 20/30, 15/25, 25/30, `LookAwayOffsetMax` = 5,
  `LookAwayIntervalMin` = 100, `LookAwayIntervalRange` = 250 (estes 3
  só valem se `EnableLookAway` estiver ligado).
- **Outras áreas registradas (não só os olhos) [NET]:** AR SDK 1.1.0
  Tabelas 3-1 a 3-20 — Face Tracking (`Temporal` 1/0; com Temporal
  ligado, só 1 rosto: o maior no 1º quadro, depois rastreado);
  Landmark Tracking (`Mode` Performance 0 padrão / Quality 1;
  `BatchSize` máx. 8; Temporal só com `BatchSize`=1); Facial
  Expression (`Temporal` é bitfield: 0x001 rosto, 0x002 landmarks,
  0x004 pose, 0x010 expressões, 0x020 olhar, 0x100 realça fechamento
  de olho/boca; padrão 0x037; `PoseMode` 0=3DOF padrão, 1=6DOF;
  52 coeficientes incl. `EyeBlink_L/R`, `EyeLookDown/Up/In/Out`,
  `EyeSquint`, `EyeWide`; `CameraIntrinsicParams`: focal, cx, cy);
  3D Body Pose (`Mode` 1 padrão / 0; 34 keypoints; `TrackPeople`,
  `ShadowTrackingAge` 90, `ProbationAge` 10, `MaxTargetsTracked` 30);
  LipSync (só 16 kHz mono; `NumInitialFrames` 14, só leitura); Body
  Detection (`FullBodyOnly` 1 padrão). NIM 1.1.0 Advanced Usage:
  modelos baixados do NGC na 1ª execução e cacheáveis em
  `~/.cache/nim`; `MANIFEST_PROFILE_ID` por arquitetura; SSL
  (mtls/tls/desligado); `MAXINE_MAX_CONCURRENCY_PER_GPU`; contêiner
  NIM corrente **1.5.1** (5 nov 2026), 1.5.0 em 30 set 2026.
- **Nada instalado, rodado, baixado por OTA, burlado ou decifrado
  nesta rodada.** OTA: só leitura de strings e do `.nvi` /
  `FeatureVersionList.txt`; execução continua pendente de decisão
  do Tonny.
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** Abertos para a rodada 15: `FUN_180160ed0`
  por inteiro + argumento da thread em `FUN_1800d5120`
  (`FUN_1800cc710`/`FUN_1800cac10`/`FUN_180139a30`/`FUN_18013d790`/
  `FUN_1800774e0`); `FUN_18012b5b0` (executor da troca de fundo) e
  `FUN_18012ec50` (rebind com replay da imagem parada); quem lê o
  +0x230 do grafo em si; nomes dos campos do meio do
  `D3DKMT_QUERYREGISTRY`; DLL[0,1,2]; mapa[33] d0=3, d1=15; campos
  do pedido +0x14/+0x18/+0x1c/+0x20/+0x24/+0x28/+0x58/+0x60/+0x68/
  +0x6c/+0x6d/+0x70/+0x78. Na ordem do Tonny, a rodada 15 empurra os
  parciais 2, 3 e 4: Run do GazeWarp (`FUN_180168a60`, slot 6) e
  sample público `GazeRedirect` do AR SDK (interface documentada);
  busca de limiar de fechamento no `nvARPose.dll` por strings/xrefs;
  gap exato da normalização pela pose vs o público.

### 10.34 Décima quinta rodada — Run do GazeWarp completo, sample público do AR SDK, loader do `nvARPose.dll`, FaceTrack, threads e troca de fundo [EXE]+[NET] (rodada 15)

Relatório: `inspecao-broadcast/INSPECAO_BROADCAST_RODADA15.md`
(708 linhas). Ghidra run CoreR15 (exit 0, 2.162 linhas, projeto
`ghidra_proj30`): `FUN_180160ed0`, `FUN_1800d5120`,
`FUN_18012b5b0`, `FUN_18012ec50`.

- **Run do GazeWarp `FUN_180168a60` (slot 6) — lido por inteiro
  (descompilação da rodada 4, linhas 2457–3267):** guardas
  (handle +0x150 == 0 → `"Effect handle is nullptr"`, retorno −1;
  origem +0x50 ou destino +0x58 == 0 → `"Must set source and
  destination buffers"`, retorno −15); `FUN_18013ce60` (sync CUDA);
  por quadro o cliente alimenta o SDK com SÓ 4 coisas — imagem
  inteira (Input Image), imagem de saída (Output Image), largura e
  altura (1º e 2º u32 do NvCVImage) — **nenhum landmark, nenhuma
  pose, nenhum vetor de olhar por quadro**; mutex global
  `DAT_1802c4990` com espera de 5.000 ms (falha na espera só loga
  e continua); flag suja +0x1ac → reaplica SÓ
  `EyeSizeSensitivity` (+0x1a8) via SetS32 + `NvAR_Load` e zera a
  flag; `NvAR_Run`; falha → `"An error occured while running the
  effect"` (sic). **Nenhuma suavização temporal do olhar no
  cliente** — nenhum estado de quadro anterior. Chamado via vtable
  slot 6 (0 xrefs diretos, radare2). **Teto do parcial 2 no
  cliente:** detecção, landmarks, pose, recorte 256×64 e modelo
  vivem DENTRO de `nvARPose.dll`/`.trtpkg`.
- **Sample público `GazeRedirectionApp` (repositório
  `NVIDIA-Maxine/AR-SDK-Samples`, MIT, clonado nesta rodada):**
  `createGazeRedirectionFeature` põe 19 parâmetros (ModelDir,
  `Landmarks_Size`, `Temporal` = −1 se `bStabilizeFace` — "turn on
  all filtering" — senão 0, `GazeRedirect`, `MultiPerson`,
  `EnableLookAway`, 3 de lookaway, `CUDAStream`, `UseCudaGraph`,
  `EyeSizeSensitivity`, 8 limiares Low/High, `ModelCacheDir`,
  `ModelCacheMode`) e `NvAR_Load`; por quadro só Image/Width/
  Height de entrada e 10 saídas (Landmarks, GazeOutputLandmarks,
  LandmarksConfidence, OutputGazeVector, OutputHeadTranslation,
  HeadPose, GazeDirection, BoundingBoxes) — **confirma o Run do
  cliente**. `LANDMARKS_INFO = {{68, 0.15f}, {126, 0.15f}}` —
  **limiar de confiança média dos landmarks = 0,15** (abaixo →
  `errNoFace`); é o ÚNICO número de limiar de confiança público
  do pipeline — portão de "tem rosto", não de olho fechado.
  Padrões do motor: `bUseCudaGraph=true` (o Broadcast põe 0),
  `eyeSizeSensitivity=3`, lookaway 5/250/100, limiares 20/30,
  20/30, 15/25, 25/30. **0 ocorrências de `DetectClosure` no
  sample.** `set_rotation_from_quaternion` (quaternion→matriz
  padrão, `NvAR_Quaternion` x,y,z,w) e `average_poses` (média de
  quaternions por matriz normal + método da potência, 6 iterações)
  em `utils/renderingUtils.cpp` — **públicas, MIT, reutilizáveis**.
  O header `nvARGazeRedirection.h` NÃO está no repositório (vem
  do instalador do SDK); os modelos NÃO estão no repositório.
- **`nvARPose.dll` — loader `FUN_180154740` decodificado, ordem
  exata:** ModelDir da config → `NV_AR_SDK_PATH` (`USE_APP_PATH`
  = diretório da app) → `%ProgramFiles%\NVIDIA Corporation\
  NVIDIA AR SDK\`; `SetDllDirectoryW`; `PathAppendW("\
  nvARPose.dll")`; falha → `"An error occured while loading
  nvARPose dll: "` + `GetLastError()` + `" Path = "`; sucesso →
  `"nvAR LL done"`. **3ª prova negativa do limiar de fechamento:**
  0 ocorrências relevantes de `detectclosure`/`closure`/`blink`/
  `occlu` nos 9 binários principais (só ruído de C++: "default
  constructor closure", protobuf `Closure`). O arquivo não existe
  no pacote (0 arquivos `*nvar*`/`*pose*` no extract).
- **Gap exato da pose (parcial 4) em 5 itens:** ponto de
  referência, escala, matriz a partir do quaternion, ordem
  (normalizar rosto e depois recortar, ou o contrário), índices
  de landmark da caixa 256×64 — todos dentro do SDK. O cliente
  só lê `HeadPose`/`OutputHeadTranslation` como saída.
- **`FUN_180160ed0` = Run por quadro do FaceTrack:** guardas
  (tag `[NvMaxine_FACE_TRACK]`, −15); `DAT_18023e34c` = **0,5**;
  recorte em +0x838..+0x850 (tamanho, deslocamento =
  `dimensão / *(+0x850) + anterior`, contador +0x828++);
  **escala de processamento +0x848** (0→3/4, 1→2/3, 2→1/2,
  3→1/3, outro→1/1, com arredondamento p/ par nos casos 0 e 1)
  com **cache por hash FNV-1a**; se a resolução == fonte roda no
  lugar, senão redimensiona o buffer +0x750, roda e copia de
  volta (`NvCVImage::copyFrom`). **CORREÇÃO da rodada 14:**
  +0x848 aqui é enum de escala do FaceTrack, NÃO a janela de 15
  quadros (outro objeto). Divisor +0x850 sem valor provado.
- **`FUN_1800d5120` = run do pipeline offline (File Processor,
  `[MDFLIO]`, arquivo → arquivo):** guarda +0xf8 == 0 → retorno
  −3; log `"Loading from file: <+0x20> and saving to output
  file: <+0x0>"`. **Argumento da thread PROVADO:** struct de 16
  bytes `{grafo, função}` + `_beginthreadex(NULL, 0,
  FUN_1800bdd20, struct, 0, &id)`; o trampolim `FUN_1800bdd20`
  chama `função(grafo)` e, se o worker retorna != 0, faz `lock
  cmpxchg` em **`grafo+0xb1c`** (primeiro erro vence, atômico)
  e chama `FUN_1800d6080`; depois libera o struct. Workers por
  flag: +0x148==2 → `FUN_1800d2eb0` ou `FUN_1800c7510` (por
  +0x13c), `FUN_1800d2b40`, `FUN_1800cc710` (se +0x154==1) ou
  `FUN_1800cac10`; +0x14c==2 → `FUN_1800c8a80`, `FUN_1800d34a0`,
  `FUN_1800ccc40`; sempre → `FUN_1800d0060`. Handles em
  +0x368..+0x3d4; flag não-2 = thread não nasce (marca
  +0x3d9..+0x3de sob LOCK); handle já existe → `terminate()`.
  A identidade de cada worker fica para a rodada 16.
- **`FUN_18012b5b0` = BackgroundSourceSwap:** inicializa o
  stream de fundo (bloco de ~600 bytes: quase tudo −1,0f, 0x15,
  0,5, 2, 1; "Basic" + "Full"; falha → −7503); thread produtora
  via trampolim `FUN_180016610` com struct `{grafo,
  &LAB_18012b050}`, handle +0x118..+0x124 (só p/ vídeo na troca,
  ou quando +0x904==0/+0x3a8==0 na inicialização); valida o
  primeiro quadro (inválido → log + erro **−40**); fps =
  +0x288/+0x28c, senão +0xc/+0x10, senão 30/1; retarget
  (`FUN_180122460`, falha → −7503); enfileira pacote tipo 3
  (seq global `DAT_1802ac3fc++`, timestamp em ns) e processa o
  primeiro quadro; **commit:** imagem → guarda em +0x3b0,
  +0x900=tamanho, +0x8fc/+0x8f8=dims, +0x3a8=0; vídeo →
  +0x3a8=1, +0x908/+0x910=fps. Estado de erro +0x2a8
  (geração), +0x2b0 (2=ok, 3=erro), +0x2b4 (código), +0x2c8
  (condition variable). Falha final → −7505.
- **`FUN_18012ec50` = rebind com replay da imagem parada:**
  se +0x718==0 → 0; dims do cache +0x8fc/+0x8f8 (senão log "no
  cached BG dimensions"); retarget (falha → −7503); se
  +0x3a8!=0 → 0; sem imagem parada → log "no cached still image
  to replay"; aloca/redimensiona o wrapper +0x880 (falha →
  −7505); enfileira o pacote tipo 3 e roda "Process Next frame";
  sucesso → `"BG replacement retarget replayed cached still
  image | size=<w>x<h>"`. Sem ela o fundo ficaria preto após o
  retarget.
- **Códigos novos:** −3 = pipeline não inicializado; −15 = sem
  origem/destino; −40 = primeiro quadro de fundo inválido;
  −7503 = falha de retarget/inicialização; −7505 = falha de
  alocação.
- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5
  parciais, 0 desconhecidos).** Parciais 2 e 4 chegaram ao teto
  do executável (parcial-final); o 3 esgotou o instalador (só
  resta o `.trtpkg`). Novos itens p/ v0.4 (MAPEAMENTO_COMPLETO.md
  itens 28–33): flag suja no Run; guarda de confiança 0,15;
  experimento de normalização pela pose com a matriz 4×4 do
  MediaPipe; fórmula quaternion→matriz e média de quaternions
  (MIT); re-enfileirar o último quadro após remontar o grafo;
  códigos de erro distintos com log `"... | status="`. Abertos
  para a rodada 16: identidade dos 9 workers do pipeline
  offline; produtora de fundo `0x18012b050` + trampolim
  `FUN_180016610` + `FUN_18012ade0`; divisor +0x850;
  `FUN_1800d6080` (destino do primeiro erro em +0xb1c); quem
  escreve as flags de modo +0x148/+0x14c/+0x154. OTA offline só
  com decisão do Tonny.

### 10.35 Décima sexta rodada — 9 workers do pipeline offline, produtora de fundo, divisor do FaceTrack, sinal de parada, Initialize e flags de modo [EXE] (rodada 16)

Relatório: `inspecao-broadcast/INSPECAO_BROADCAST_RODADA16.md`
(537 linhas). Ghidra runs CoreR16 (exit 0, 5.815 linhas, projeto
`ghidra_proj31`, 13 funções), CoreR16b (exit 0, 3.769 linhas,
projeto `ghidra_proj32`, 12 funções) e CoreR16c (exit 0, 464
linhas, projeto `ghidra_proj33`, 4 funções).

- **9 workers do pipeline offline `[MDFLIO]` — identidade provada
  pelo nome de thread registrado no próprio código** (cada worker
  põe o seu nome via `FUN_180052a50` e o limpa com
  `FUN_1800bf540` no fim). Cadeia completa, na ordem do
  programador: demux → filas → encode → mux. Todos recebem o
  grafo e saem quando a flag `+0xb18` fica != 0:
  - `processPCMAudio` (`FUN_1800d2eb0`): demux/decode de áudio
    via COM — espera o demuxer `+0x3e0`, `CoInitializeEx(NULL,
    2)`, lê o formato (sample rate `+0x480`, canais `+0x484`,
    GUIDs `DAT_18025dc98`/`DAT_18025dc88`), põe `+0x488=1` +
    broadcast `+0x438` (é o que `encodeAudioPCM` espera); tira
    pacotes do anel `+0x160/+0x168/+0x170` (contagem `+0x178`,
    mutex `+0x180`, condvar `+0x1d0`); extrai o PCM (vtable
    `+0x148`/`+0x18`/`+0x118`) e empurra com `FUN_1800d39a0`
    para o anel que `processAudioFrames` lê; fim → `+0x3d9=1` +
    broadcast `+0x6c0`. Falha de COM → `"processPCMAudio:
    CoInitializeEx failed: ..."` e retorno −9107.
  - `decodeAudio` (`FUN_1800c7510`): decoder de áudio via MFT —
    `FUN_1800da440` acha o decoder (`MFTEnumEx` com flags
    `0x41`, depois `FUN_1800da8c0` escolhe o tipo PCM; sem
    decoder → `"No suitable audio decoder MFT: ..."` e retorno
    −9109); loop `ProcessOutput` (vtable +200):
    `MF_E_TRANSFORM_NEED_MORE_INPUT` pede mais;
    `MF_E_TRANSFORM_STREAM_CHANGE` renegocia o tipo (máx. 4
    vezes, senão `"decoder renegotiated its output type more
    than 4 times; giving up"`); se o formato muda no meio do
    stream depois do encoder configurado → `"decoder switched
    to X ch @ Y Hz mid-stream, after the encoder was configured
    for ..."` (erro fatal).
  - `processAudioFrames` (`FUN_1800d2b40`): tira quadros do anel
    `+0x650/+0x658/+0x660` (contagem `+0x668`, mutex `+0x670`,
    condvar `+0x6c0`); sem callback de saída (`+0x48` nulo ou
    `+0x150==0`) → enfileira no anel PCM `+0x830/+0x838/+0x840/
    +0x848/+0x850` + broadcast `+0x8a8`; senão chama o callback
    `*(+0x48)`(buffer, tamanho, `+0x480`, `+0x484`, ...). Fim →
    `+0x3db=1` + broadcast `+0x8a8`.
  - `encodeAudioPCM` (`FUN_1800cc710`): empacota o PCM com
    timestamp — tira do anel `+0x830..+0x850`; duração = bytes /
    (canais×2) × 10.000.000 / sampleRate (48.000 Hz se há
    callback em `+0x48`, senão `+0x480`/`+0x484`); empurra pacote
    de 0x30 bytes (ptr, fim, tamanho, pts, duração, flag) no
    anel `+0xa20/+0xa28/+0xa30/+0xa38/+0xa40` + broadcast
    `+0xac0`. Formato incompleto (canais==0) → `"encodeAudioPCM:
    decoded audio format is incomplete: ... ch @ ..."` e retorno
    −9110. Fim → `+0x3dd=1` + broadcast `+0xac0`.
  - `encodeAudio` (`FUN_1800cac10`): encoder **AAC** via MFT —
    `MFStartup`, `MFCreateMediaType` (entrada PCM), `"No AAC
    encoder MFT found: ..."`, `ActivateObject` do encoder,
    `SetInputType (PCM)`, `ProcessMessage (BEGIN_STREAMING)`,
    `MFCreateMemoryBuffer`/`MFCreateSample`,
    `ProcessInput`/`ProcessOutput`; bitrate com fallback:
    `"AAC encoder rejected preferred X kbps for Y ch @ Z Hz;
    fell back to W kbps"`; sucesso → `"encodeAudio: AAC X ch @
    Y Hz, Z kbps"`.
  - `decodeVideo` (`FUN_1800c8a80`): decode de vídeo via
    **CUDA/NVDEC** — `cuInit`, `cuDeviceGet`, `cuCtxCreate`
    (falhas logadas); tira pacotes do demux; abortado →
    `"Video decoding aborted"`; demux terminado → `"File
    demuxing already finished, no more video packets to
    decode"`; empurra quadros no anel `+0x730/+0x738/+0x740`
    (contagem `+0x748`).
  - `processVideoFrames` (`FUN_1800d34a0`): tira quadros do anel
    `+0x730..+0x748` (mutex `+0x750`, condvar `+0x7a0`); sem
    callback (`+0x151==0` ou `+0x50==0`) → `FUN_1800d4380`
    (`receiveVideoPacket`); senão chama o callback de
    processamento `*(+0x50)`(quadro, tamanho, `+0x4a8`,
    `+0x4a4`) — falha → `"processVideoFrames: video processing
    callback failed: ..."`; depois espera na condvar `+0x970`
    até o consumidor avançar o contador (backpressure). Fim →
    `+0x3dc=1` + broadcast `+0x970`.
  - `encodeVideo` (`FUN_1800ccc40`): encode de vídeo via
    **CUDA/NVENC** — `cuInit`/`cuDeviceGet`/`cuCtxCreate`,
    helpers `FUN_1800e8020`/`FUN_1800e3e40`/`FUN_1800e6cb0`;
    **rotação do quadro** antes de codificar (scratch com
    `cuMemAlloc`, `"staging the frame for rotation failed:
    ..."`, `"rotation did not complete: ..."`, `"restoring the
    stored orientation failed: ..."`); publica o sequence header
    (`"publishing sequence header (...)"`); `"encodeVideo: BGRA
    frame size mismatch: ..."`; `"encodeVideo: missing video
    dimensions from demux"`. Retornos: −7512, −7600, −9110.
  - `mux` (`FUN_1800d0060`): `CoInitializeEx` +
    `MFStartup(0x20070, 0)`; espera as fontes de áudio `+0x3e0`
    e vídeo `+0x490` (salvo se `+0x148==0` → só vídeo, ou
    `+0x14c==0` → só áudio); cria o SinkWriter no arquivo de
    saída `+0x20` com `MFCreateSinkWriterFromURL` (falha →
    `"mux: MFCreateSinkWriterFromURL failed: ..."`, −9111);
    `"mux: audio-only source -- skipping video stream setup"` /
    `"mux: video-only output -- skipping audio stream setup"`;
    escreve samples com `MFCreateMemoryBuffer`/`MFCreateSample`
    + `WriteSample`; `Finalize` no fim. **É o único worker que
    sempre nasce.**
- **Produtora de fundo — `0x18012b050` NÃO é uma função:** é um
  thunk de 9 bytes (`test %rcx,%rcx; jne 0x18012d180; ret`) —
  por isso o Ghidra não o descompilou (não há função nesse
  endereço). A "produtora" é só `se (grafo != 0)
  FUN_18012d180(grafo)` — **BG Start Streaming** (rodada 14).
  O vizinho `0x18012b060` é o par do FG (`→ FUN_18012d360`).
  Trampolim `FUN_180016610` (4 linhas): chama `função(arg)` do
  struct `{arg, função}`, depois
  `_Cnd_do_broadcast_at_thread_exit()`, libera o struct e
  retorna 0 — é o trampolim genérico de `std::thread`.
  `FUN_18012ade0` = move-assignment de 24 bytes (3 ponteiros,
  zera a origem), chamado sobre `+0x888` em
  `FUN_18012b5b0`.
- **Divisor `+0x850` do FaceTrack — fórmula exata
  (`FUN_180161990`):** `+0x850 = (clamp(x, 0, 100) + 100) ×
  0,01`, faixa [1.0, 2.0]; valor inicial **1.0f** (0x3f800000,
  escrito em `FUN_180139a30` e `FUN_18013d790`, na inicialização
  do bloco `+0x810..+0x850`). O divisor escolhe a escala
  `+0x848` por limiares (confirmados por `pefile`): `< 1.42` →
  0 (3/4); `< 1.76` → 1 (2/3); `< 2.5` → 2 (1/2); `≥ 2.5` → 3
  (1/3) — **o bucket 3 é inalcançável por esta função** (o
  divisor máx. é 2.0); trocar de bucket zera a flag `+0x4d8`.
  A mesma função aplica a força: `config+4 == -1.0f` → `0.5f`
  (padrão); senão `clamp(força, 0, 1.0)` → `+0x704` e
  `FUN_18011e390(handle, "Strength", força)` no efeito.
  `FUN_180160b40` é o copy-assignment do bloco `+0x7d8..+0x830`
  do nó (não o construtor).
- **Sinal de parada `FUN_1800d6080`:** põe `+0xb18 = 1`
  (atomicamente, via `xchg` — o mesmo byte que os 9 workers
  testam no loop) e dá broadcast em **14 condition variables**
  (`+0x1d0`, `+0x218`, `+0x2d8`, `+0x320`, `+0x438`, `+0x6c0`,
  `+0x7a0`, `+0x7e8`, `+0x8a8`, `+0x970`, `+0x9b8`, `+0xac0`,
  `+0x540`, `+0x5f8`). `_Cnd_broadcast` é o `notify_all` do CRT
  (wrapper `FUN_1801bae44`, IAT delay-load `0x180229e70` — fora
  dos imports estáticos; o irmão `0x1801bae5c` é o
  `notify_one`). 7 call sites: o trampolim `FUN_1800bdd20`
  (após o CAS do primeiro erro em `+0xb1c`) + 6 outros
  (`0x1800bf0a2`, `0x1800c0509`, `0x1800c05d9`,
  `0x1800c4e99`, `0x1800d4527`, `0x1800d5bef` — este dentro do
  próprio `FUN_1800d5120`). Qualquer falha grave termina no
  mesmo lugar: flag + broadcast em tudo.
- **Initialize `FUN_1800c2880` + construtor `FUN_1800be390`
  (quem escreve as flags de modo):** o construtor zera tudo e
  põe os padrões: `+0x154 = 3` (container desconhecido),
  `+0x13c = -1` (codec de áudio desconhecido), `+0x40 = -2`
  (codec de vídeo = Auto), `+0xf8 = 0` (não inicializado), e
  inicializa os mutexes/condvars. O `Initialize` (chamado por
  `FUN_1800bbce0`) decide: `+0x154 = FUN_1800cf410(extensão)`
  — `.mp4` → 0, `.m4a`/`.m4v`/`.wav` → 1, `.mp3` → 2, outra →
  3 = erro `"Output file extension not in supported set {.mp4,
  .m4a, .m4v, .wav, .mp3}: ..."` (−10006); `+0x13c` = codec de
  áudio da fonte; `+0x14c = 2` (decode + re-encode) com
  `+0x151 = 0` (re-encode puro) se sem efeitos, ou `+0x151 = 1`
  (callback de efeitos ligado — o caminho que usa o grafo com o
  GazeWarp) se com efeitos; **AV1 → HEVC** (`"AV1 output is
  unsupported by the MP4 sink; encoding as HEVC"`); `+0x148`:
  1 = passthrough de áudio (codec da fonte == codec de saída,
  sem decode), 2 = decode+processa; `+0x150`: callback de áudio
  presente. Erros: efeitos sem stream (−9104), codec não
  suportado no container (−9102), áudio sem encoder (−9103).
  Passthrough por `FUN_1800cfbd0`: codec 0 → MP4, 1 → MP3,
  2/3 → classe 1 (os nomes dos codecs 0..3 não estão no
  binário). `FUN_1800d4550` = **cleanup** do pipeline (libera
  `+0x3e0`/`+0x490`, destrói as filas) — não o init.
  `receiveVideoPacket` (`FUN_1800d4380`): pipeline já com erro
  → `"Pipeline already errored out. Dropping video packet."`;
  dados nulos → `"receiveVideoPacket: data is nullptr or size
  is 0. Processing video frame failed. Stripping down
  pipeline"`, primeiro erro `+0xb1c = -0x2398` (−9112, CAS) +
  `FUN_1800d6080`; senão empurra na fila `+0x8f8` (`+0xa00++`,
  broadcast `+0x970`). `receiveAudioPacket` (`FUN_1800d39a0`):
  empurra o PCM no anel `+0x648..+0x668` com **gap-fill**
  (`"audio gap fill: sample at X ms sits Y ms..."`, máx. 8,
  resumo em `FUN_1800cfe00`: `"audio gap fill: filled X hole(s)
  in the source audio timeline, Y ms"`).
- **CORREÇÃO da rodada 15:** `+0x0` = arquivo de **entrada** e
  `+0x20` = arquivo de **saída** do pipeline offline — a rodada
  15 inverteu os dois no §3.5.2. Prova: o log de
  `FUN_1800d5120` é montado prepondo `"Loading from file: "` à
  string de `+0x0` e anexando `" and saving to output file: "` +
  `+0x20`; e o `mux` cria o SinkWriter com `+0x20`.
- **Novos códigos de erro:** −9102 (vídeo não suportado no
  container), −9103 (áudio não suportado), −9104 (efeitos
  pedidos sem stream), −9107 (`CoInitializeEx`/`MFStartup`),
  −9109 (sem decoder MFT), −9110 (formato de áudio incompleto),
  −9111 (`mux`/SinkWriter), −9112 (pacote de vídeo nulo);
  −10006 (extensão de saída); −7512/−7600 (`encodeVideo`).
  Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parciais, 0 desconhecidos. Abertos para a 17: nuance da classe
  1 de saída (`.m4a`/`.m4v` passam mesmo pelo empacotador PCM?);
  nomes dos codecs de áudio 0..3; `FUN_180023170`; `encodeVideo`
  e `decodeVideo` por inteiro (já descompilados, não lidos);
  quem chama `FUN_1800bbce0`. OTA offline só com decisão do
  Tonny.

## 11. Documentos relacionados

- `PLANO_MESTRE.md` — regras, objetivo, fluxo geral (este arquivo é complemento)
- `inspecao-broadcast/INSPECAO_BROADCAST.md` — inspeção detalhada do instalador
- `inspecao-broadcast/INSPECAO_BROADCAST_PROFUNDA.md` — inspeção profunda
  do binário (strings, PE, asar, configs)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA2.md` — segunda rodada:
  inventário PE dos 32 arquivos, radare2, desmontagem direcionada
  (função do GazeWarp, mecanismo de latência, `isTensorCoreGPU`), novos
  status dos DESCONHECIDOS
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA3.md` — terceira rodada:
  Ghidra 12.2 instalado (JDK 25), DIE 4.0.0, descompilação do Core
  (`FUN_1801672a0`, `FUN_1801286a0`) e do ThinClientExt (`isTensorCoreGPU`,
  hosts file, portão RTX+driver 57261), gateway MCP extraído do asar,
  `.inf` do driver de voz, 5 HDRs da luz virtual, todas as áreas do
  programa (§10.15–10.21)
- `PIPELINE_BROADCAST.md` — pipeline 10 passos + adaptação passo a passo
- `MAPEAMENTO_COMPLETO.md` — mapeamento completo dos 8 DESCONHECIDOS,
  trava RTX, pesos e o que muda na v0.4
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA6.md` — sexta rodada:
  os 3 modos de reconcile, `FUN_180144300`/`FUN_180144cd0`, capa
  `pefile`, GUIDs `supportedOS`, `NvBroadcastContainer`, caminho
  completo da instalação e o pensamento do programador (§3.7–§3.8)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA8.md` — oitava rodada:
  `skipotadownload` resolvido, GUIDs (IID + CLSID), `FUN_100f1840` +
  corredor, 3 callbacks de fase, roteador `FUN_180144d80`,
  carregadores do Core (`NVCVImage.dll`, `NvAR_CudaStreamDestroy`,
  carregador seguro de DLL) (§10.27)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA9.md` — nona rodada:
  vtable do `NvMaxineGazeWarp` inteira (slot 2 = configurar, 2º
  argumento = CUDA stream), fábrica do nó (12 tipos por `strcmp`),
  verificação de assinatura (`WinVerifyTrust` + override por registro
  com GUID fixo), `FUN_100ce720` (DllManager), 3ª interface
  (`QueryInterface` em `CNVCustomPhase::InvokePhase`) (§10.28)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA10.md` — décima
  rodada: preset é string (size em +0x140), fps só no
  FaceTrack [registrado como aspect ratio — corrigido na rodada 12,
  ver §10.31], slot 10 = "sensível à resolução", testador de build
  (`VerifyVersionInfoW` + `CurrentBuildNumber`), signingTime e
  pinning de 6 chaves RSA, override completo (chave por build,
  `RegEnumValueW`), os 10 GUIDs do NVI2 por classe RTTI (§10.29)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA14.md` — décima
  quarta rodada: fila (`QueueManager::Push`), orquestrador
  `NodeGraphRetention` inteiro, loops FG/BG com catch-up, executor e
  init/retarget de grafo, D3DKMT fechado (divergência "+1" refutada),
  parciais 2/3/4 na ordem de prioridade do Tonny (inventário NvAR,
  `.trtpkg`, tabela completa AR SDK 1.1.0 + NIM 1.1.0) (§10.33)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA15.md` — décima
  quinta rodada: Run do GazeWarp completo (só imagem+largura+altura
  por quadro, sem suavização no cliente), sample público
  `GazeRedirectionApp` do AR SDK (MIT, limiar de confiança 0,15,
  quaternion→matriz e média de quaternions), loader do
  `nvARPose.dll` (ordem exata de procura) com 3ª prova negativa do
  limiar de fechamento, gap exato da pose em 5 itens, FaceTrack
  (recorte + escala 3/4–1/1 com cache FNV-1a), argumento da thread
  provado (struct `{grafo, função}` + trampolim `FUN_1800bdd20`,
  primeiro erro em `grafo+0xb1c`), pipeline offline `[MDFLIO]`,
  BackgroundSourceSwap (commit do primeiro quadro, erros −40/−7503/
  −7505) e rebind com replay da imagem parada (§10.34)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA16.md` — décima
  sexta rodada: os 9 workers do pipeline offline com nome de thread
  no código (`processPCMAudio`, `decodeAudio` MFT, `processAudioFrames`,
  `encodeAudioPCM`, `encodeAudio` AAC, `decodeVideo` CUDA/NVDEC,
  `processVideoFrames`, `encodeVideo` CUDA/NVENC com rotação,
  `mux` SinkWriter), produtora de fundo como thunk de 9 bytes,
  divisor do FaceTrack `(clamp(x,0,100)+100)×0,01` com limiares
  1.42/1.76/2.5, sinal de parada `FUN_1800d6080` (flag + 14
  broadcasts), `Initialize` + construtor com as flags de modo e o
  mapa de extensão (`.mp4`→0, `.m4a`/`.m4v`/`.wav`→1, `.mp3`→2),
  correção dos caminhos de arquivo da rodada 15 (`+0x0` = entrada,
  `+0x20` = saída) (§10.35)
- `v0.3.1/TESTE_VIDEOS.md` — teste com 7 vídeos e melhorias da v0.3.1

### 10.36 Décima sétima rodada — mux, encodeVideo/decodeVideo, codecs de áudio, entrada do File Processor, sonda e probe [EXE] (rodada 17)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA17.md`.

- **Contagem dos 8 originais: sem mudança (3 resolvidos, 5 parciais,
  0 desconhecidos).** A rodada 17 fechou o File Processor (área de
  arquivo), não o modelo dos olhos.
- **Ghidra runs CoreR17 / CoreR17b (todos EXIT=0): 530 + 1.648 linhas,
  projetos `ghidra_proj34/35`.** Reutilizado o descompilado da rodada
  16 (5.815 linhas) para `mux`, `encodeVideo` e `decodeVideo`.
- **`mux` (`FUN_1800d0060`) por inteiro:** CoInitializeEx +
  MFStartup → espera as fontes nas condvars → SinkWriter com a URL
  = arquivo de saída `+0x20` (falha → −9111) → streams de áudio
  (passthrough clona via `FUN_1800d9c90`; senão rate/canais via
  `FUN_1800d62f0`) e vídeo (passthrough clona com padrões interlace
  2, fps 1/1, frame size 30×1, bitrate 4.000.000; re-encode monta o
  tipo com o subtipo de `FUN_1800dabe0(+0x40)`, rotação
  `MF_MT_VIDEO_ROTATION`, sequence header `+0x590..+0x598` →
  `MF_MT_MPEG_SEQUENCE_HEADER`) → BeginWriting → **dreno
  intercalado por PTS** (anéis +0xa20 áudio / +0xa48 vídeo, escreve
  o menor timestamp +0x18 primeiro; CleanPoint +0x2c; stream 0 =
  áudio, 1 = vídeo) → Finalize (falha → −9111; sucesso →
  `+0xb28` = nº de amostras de vídeo, `+0x3df` = 1).
  **Nuance da classe 1 FECHADA: o `mux` NÃO distingue `.m4a`/`.m4v`
  de `.wav`** — o teste é só `+0x154 == 1` → subtipo PCM
  (`MFAudioFormat_PCM` `{00000001-...}`, 16 bits, block align
  canais×2); caminho AAC usa subtipo `{00001610-...}`, espera a
  flag `+0x588`, copia o blob de config `+0x4d0..+0x4d8` para
  `MF_MT_USER_DATA`, payload type 0, profile level 0x29 = 41 (AAC
  LC).
- **`decodeVideo` (`FUN_1800c8a80`) por inteiro:** cuInit /
  cuDeviceGet / cuCtxCreate (falhas −7512/−7512/−7600); NVDEC via
  `FUN_1800dec20` com codec de `*(param+0x128)`: **0→4 (H264),
  1→8 (HEVC), 2→0xb (11, AV1), outro→0xc (12)**; loop no anel de
  pacotes do demux `+0x268..+0x280` (mutex +0x288, condvar +0x2d8);
  decodifica com `FUN_1800df770`, entrega quadros via
  `FUN_1800bfdf0` no anel `+0x730..+0x748`; fim põe `+0x3da = 1`
  + broadcast +0x7a0. **`+0x490` = objeto-fonte de vídeo do demux;
  `+0x3e0` = o par de áudio.** [CORREÇÃO da rodada 18, ver §10.37:
  `+0x490` NÃO é o objeto demuxer — é um `IMFMediaType` clonado (o
  tipo de mídia de vídeo); `+0x3e0` é o tipo de áudio clonado.]
- **`encodeVideo` (`FUN_1800ccc40`) por inteiro:** codec de saída
  `+0x40` → GUIDs NVENC por VA: **0 → H264
  `{6BC82762-...}`; 1 → HEVC `{790CDC88-...}`; 2 → AV1
  `{0A352289-...}`**; outro → GUID zero. **Preset:
  `NV_ENC_PRESET_P4_GUID` `{90A7B826-DF06-4862-B9D2-CD6D73A08681}`
  — P4 = "Medium / Balanced (recommended)"** (confirmado por fonte
  externa, VisioForge). Exige dimensões `+0x498/+0x49c != 0`
  ("missing video dimensions from demux", −9110). Sessão NVENC:
  alloc 0x2060, `FUN_1800e8020(session, ctx, +0x4b8, +0x4bc)` —
  **+0x4b8 = altura, +0x4bc = largura** (prova do empacotamento MF
  de frame size) [CORREÇÃO da rodada 18, ver §10.37: `+0x4b8` é
  largura e `+0x4bc` é altura — a 17 tinha invertido]; `FUN_1800e3e40(session, params, &codecGUID,
  &presetGUID)`, versão dos params `0xf007000d`; rotação: se
  `+0x4c8 != 0` → params[0xb]=1, [0xf]=rotação, [0x10]=rotação×3/2,
  [0x23]=2; scratch de rotação `cuMemAlloc(+0x4b0 × +0x4ac × 4)` —
  **+0x4ac = largura, +0x4b0 = altura**. **Sequence header AV1 é
  RECONSTRUÍDO:** parseia OBUs (LEB128, bits de tipo), extrai com
  `FUN_1800c3900`, reconstrói via `FUN_1800bdb30` (primeiros bytes
  `0x81`,...), publica com "publishing sequence header (N bytes)
  for codec X", guardado por `FUN_1800c0770` em `+0x590..+0x598` +
  flag `+0x640`. **Duração do quadro `local_2980 =
  +0x4c4×10^7/+0x4c0`** (padrão 0x51615 = 333.333 = 30 fps) —
  **+0x4c0 = fps numerador, +0x4c4 = fps denominador**; PTS =
  duração × índice do quadro. Loop principal tira quadros BGRA do
  anel `+0x8f8..+0x918` (mutex +0x920, condvar +0x970, fim +0x3dc);
  tamanho tem que ser exatamente `+0x4b0×+0x4ac×4`; sem rotação →
  `FUN_1800e8800` (registra o quadro); com rotação → cuCtxPushCurrent,
  cópia para o scratch, ângulo = `360 − +0x4a0` (**contra-rotação
  para deixar em pé**), `FUN_1800de5b0` (kernel de rotação), sync —
  erros "staging the frame for rotation failed" / "rotation did not
  complete" / "restoring the stored orientation failed" (todos →
  −7600). Encode via (vtable+0x10); pacotes de saída (structs de
  0x28 bytes) vão para o anel +0xa48 via `FUN_1800d38c0` (stream 1,
  duração, keyframe = (type−2 < 2); pacotes AV1 extraídos de outro
  jeito via `FUN_1800c17f0`). Ao abortar/terminar: dreno via
  (vtable+0x18), `+0x3de = 1` + broadcast +0xac0.
- **`Initialize` conferido no assembly + chamador de
  `FUN_1800bbce0` (parcial → resolvido):** a saída descompilada da
  rodada 16 mostrava offsets `+0x29/+0x2a/+0x1f` com o aviso "Type
  propagation algorithm not settling" — **o assembly prova que os
  offsets reais são `+0x148/+0x150/+0x14c/+0x151/+0xf8/+0x40`**,
  então a tabela de flags da rodada 16 está certa; só a transcrição
  do Ghidra estava errada. Lição: com esse aviso, conferir no
  assembly. **Correção da rodada 16 (2º argumento de
  `FUN_1800cfbd0`): é `+0x88`, NÃO `+0x154`** (`mov 0x88(%rbx),
  %edx` antes dos dois `call 0x1800cfbd0`); `+0x154` só aparece no
  teste inline de passthrough. Tabela do `cfbd0`: param_2 ∈ {0,1}
  → codec tem que ser 0; == 2 → codec 1; == 3 → codec 2 ou 3;
  == −1 → nunca. Antes das decisões, o `Initialize` chama o probe
  `FUN_1800c1a10` com `pipeline+0x70` e **copia o bloco da fonte
  para o bloco de saída** (+0x90..+0xb8 → +0x104..+0x124,
  +0xb8..+0xc8 → +0x12c..+0x13c); `+0x13c` = +0xc8 (codec de áudio
  da fonte), `+0x101` = 1 (tem vídeo), `+0x102` = 1 (tem áudio),
  `+0x100` = 1. Codec de vídeo de saída `+0x40` = codec da fonte
  `+0x128` quando Auto (−2). Vídeo: efeitos (`+0x59 != 0`) sem
  vídeo → −9104; `+0x88 != 0` ou `+0x128 != 0` → erro −9102.
  **Chamador de `FUN_1800bbce0`: exatamente UM call site em todo
  o Core: `0x1800ba36c`, dentro de `FUN_1800ba210`.**
- **Nomes dos codecs de áudio 0..3 — RESOLVIDOS** (assembly de
  `FUN_1800dac30` + GUIDs por VA): o mapeador compara o GUID do
  subtipo (forma MF do `WAVE_FORMAT`) e devolve o código, guardado
  em `+0x10` do struct de áudio de 0x14 bytes `{sampleRate,
  channels, bits, bitrate_bps, codec}`: **0 = AAC**
  (`{00001610-...}`); **1 = MP3** (`{00000055-...}`, 0x55);
  **2 = PCM** (`{00000001-...}`); **3 = Opus** (`{0000704F-...}`,
  com fallback pelo fourcc "Opus" 0x7375704f); **4 = IEEE Float**
  (`{00000003-...}`); desconhecido → −1. Tabela de passthrough
  agora faz sentido total: MP4 → só AAC; classe 1 → {PCM, Opus};
  MP3 → MP3; **Float (4) nunca passa direto** (sempre re-encode).
  MP3 com efeitos de áudio é impossível (`+0x154 > 1` → "No audio
  encoder available..."; só há encoder AAC + PCM).
- **`FUN_180023170` — NÃO é trava/validação: é um destrutor de
  `std::vector`** (elementos de 0x2c0 = 704 bytes; libera
  `*param_1`, zera 3 qwords); chamado em `FUN_18012ade0` antes do
  move — destrói a fonte de fundo antiga antes de mover a nova
  para o slot `+0x888`. O que é um elemento de 0x2c0 continua sem
  nome (rodada 18).
- **`FUN_1800ba210` = `NvMxnCltMediaFileIO_CreateHandle`, o ponto
  de entrada EXPORTADO** (log "Entered
  NvMxnCltMediaFileIO_CreateHandle"); portões em ordem: param_1
  == 0 → "Handle is null", −4; param_2 == 0 → "Pipeline parameters
  are null", −41; param_3 == 0 → "Output pipeline info is null",
  −41; senão chama `FUN_1800bbce0`. **Quem chama o CreateHandle
  vive fora do Core** (UI Electron / MCP / outro chamador pela
  exportação) — fronteira.
- **`FUN_1800c1a10` = a sonda da fonte**, recebendo
  `pipeline+0x70`: (1) `+0x88 = FUN_1800db810(extensão da entrada)`
  — **+0x88 É a classe do container de entrada**; == −1 →
  "Input extension not in supported set {.mp4,.m4a,.mp3,.wav}:..."
  → −9116; (2) `FUN_1800c3bf0` = o probe do demux (SourceReader);
  (3) portões de validação em ordem, cada um somando 1 motivo em
  `+0xd8` via `FUN_1800c7420(bloco, N)` (N = 0 extensão, 1 sem
  streams, 2 codec de vídeo, 3 bit depth, 4 tamanho do quadro, 5
  codec de áudio): sem streams → "Source file has no video or audio
  streams"; com vídeo e (classe de entrada != 0 OU codec de vídeo
  `+0xb4` != 0) → "Source video codec is not supported. Codec: X"
  — **vídeo só entra como .mp4 (classe 0) + H264 (codec 0)**;
  HEVC/AV1 de entrada são recusados aqui mesmo o `decodeVideo`
  sabendo decodificá-los; bit depth (`+0xac`) > 8 → "Source video
  bit depth is not supported"; tamanho do quadro (`+0x90/+0x94`):
  0 → "unreadable", lado menor < 360 → "below 360p", lado maior >
  4096 → "exceeds 4096 per axis", ímpar → "frame size is odd";
  áudio: `cfbd0(codec de áudio +0xc8, classe de entrada +0x88)`
  falso → "Source audio codec is not supported. Codec: X" —
  **prova final de que +0x88 é a classe do container de entrada e
  `cfbd0` é "codec nativo deste container"**; fim: motivos
  (`+0xd8`) != 0 → "Source file is unsupported due to N reasons",
  −9116.
- **`FUN_1800db810` (classe do container de ENTRADA) — RESOLVIDO:**
  extrai a extensão (último `.` depois da última `/` ou `\`,
  ignorando `:` de drive), minúsculas (`tolower`), compara 4
  caracteres: **`.mp4` → 0; `.m4a` → 1; `.mp3` → 2; `.wav` → 3;
  outra → −1**. **Não há `.m4v` aqui** — o conjunto de entrada é
  `{.mp4, .m4a, .mp3, .wav}`, diferente do de saída (que tem
  `.m4v`): **`.m4v` não entra como fonte**.
- **`FUN_1800c3bf0` (o probe do demux) — RESOLVIDO:** zera o bloco
  e põe os padrões (codec de vídeo `+0xb4` = −1, codec de áudio
  `+0xc8` = −1, tamanho `+0x80` = 0, duração `+0xd0` = 0); checa o
  arquivo com `std::filesystem::status`: não existe → "Probe: file
  does not exist: ..." (−10005); não é arquivo regular → "Probe:
  path is not a file: ..." (−10002); tamanho 0 → "Probe: file is
  empty (size=0): ..." (−10002); CoInitializeEx + MFStartup
  (falha → −9117); `MFCreateSourceReaderFromURL` (falha →
  −10002); `FUN_1800dac30` extrai os metadados; **se a classe de
  entrada < 2 (.mp4 ou .m4a): `FUN_1800dc8a0` percorre as boxes do
  MP4** — retorna 2 → flag `+0x8e` (fragmentado) = 1 + log "Probe:
  ... is a fragmented MP4 (MF reported video bitrate X bps,
  duration Y ms)"; retorna 0 → "Probe: could not walk MP4 boxes
  of ... although MF opened it; reporting not fragmented". Ou seja,
  **o programa distingue MP4 fragmentado de MP4 normal**.
- **`FUN_1800dac30` = `extractStreamMetadata` — RESOLVIDO** (nome
  nos próprios logs): itera os streams com `GetNativeMediaType`
  (vtable +0x28) até falhar, para no primeiro vídeo + primeiro
  áudio. **Vídeo** (major "vids"): struct de 0x28 bytes — codec
  H264→0 / HEVC→1 / AV1→2 / outro→−1; dimensões: tenta o blob de
  16 bytes da chave `DAT_18025dd68`
  (`{D7388766-18FE-48C6-A177-EE894867C8C4}` — um `MFVideoArea` de
  16 bytes, segunda metade = largura/altura; **identidade exata
  não confirmada, candidato `MF_MT_MINIMUM_DISPLAY_APERTURE`**)
  e, se falhar, `MF_MT_FRAME_SIZE` (`{1652C33D-...}`); **fps** =
  `MF_MT_FRAME_RATE` (`{C459A2E8-3D2C-4E44-B132-FEE5156C7BB0}`,
  num/den); **bitrate** = `MF_MT_AVG_BITRATE`; **PAR** =
  `MF_MT_PIXEL_ASPECT_RATIO` (`{C6376A1E-...}`, num/den);
  **rotação** = `MF_MT_VIDEO_ROTATION` (só 90/180/270 entram, log
  "Source video is rotated X degrees for display; stored extents
  WxH"); **bit depth** do `MF_MT_MPEG2_PROFILE`: 0 → 0; H264 +
  profile 0x6e (110) → 10 bits, senão 8 bits; não-H264 → 0.
  **Layout do struct de vídeo (base `+0x90`):** `+0x00` largura,
  `+0x04` altura, `+0x08` fps num, `+0x0c` fps den, `+0x10`
  bitrate, `+0x14` PAR num, `+0x18` PAR den, `+0x1c` bit depth,
  `+0x20` rotação, `+0x24` codec. **Áudio** (major "auds"):
  struct de 0x14 bytes `{rate, canais, bits, bitrate_bps, codec}`
  — bitrate = avg bytes/s × 8, ou `MF_MT_AVG_BITRATE` se não
  houver; codec pela tabela acima. Para AAC loga
  "extractStreamMetadata: AAC source advertises Xch @ Y Hz,
  profileLevel=... payloadType=... audioSpecificConfigBytes=...";
  subtipo desconhecido → "extractStreamMetadata: audio subtype
  not recognised; Data1=0x... (fourcc='....')". **Duração:**
  `GetPresentationAttribute` (vtable +0x60) com a chave
  `DAT_18023ac70` → `+0xd0` (100 ns). **Layout do bloco da fonte
  (absoluto no pipeline):** `+0x70` caminho, `+0x80` tamanho do
  arquivo, `+0x88` classe de entrada, `+0x8c` tem vídeo, `+0x8d`
  tem áudio, `+0x8e` MP4 fragmentado, `+0x90..+0xb7` vídeo,
  `+0xb8..+0xcb` áudio, `+0xd0` duração, `+0xd8` nº de motivos +
  `+0xdc..` lista de motivos.
- **`FUN_1800c7420` (lista de motivos de rejeição):** anexa o
  código do motivo em `+0xdc..` (máx. 6, sem duplicar) e soma
  `+0xd8`; se cheia → log "Unsupported-reason list is full;
  dropping reason N".
- **`FUN_1800c0770` (publica o sequence header):** trava o mutex
  `+0x5a8`, copia a string para `+0x590`, põe `+0x640 = 1`
  (header pronto), destrava e dá broadcast em `+0x5f8` (o que o
  `mux` espera).
- **`FUN_1800c17f0` (extrator de pacotes AV1):** percorre os OBUs
  (LEB128) e **descarta os OBUs de tipo 1 (sequence header,
  `(b&0x78)==8`) e tipo 2 (temporal delimiter, `(b&0x78)==0x10`)**,
  copiando o resto — o sequence header vai separado pelo `+0x590`
  e o delimitador temporal não vai para o `mux`.
- **`FUN_1800d38c0` / `FUN_1800d2a40` (anel genérico de pacotes):**
  push copia um pacote de 0x30 bytes `{ptr, fim, tamanho,
  pts+0x18, duração+0x20, stream+0x28, keyframe+0x2c}` (cresce o
  anel com `FUN_1800c6110` se cheio, contagem em `+0x20`); pop
  libera o pacote da cabeça e anda o índice (`+0x18`), zerando-o
  quando esvazia. Layout do anel: `+0x08` array, `+0x10` máscara
  da capacidade, `+0x18` índice da cabeça, `+0x20` contagem.
- **`FUN_1800dabe0` (codec de vídeo → GUID MF):** −1/outro → GUID
  zero; **0 → `MFVideoFormat_H264` `{34363248-...}`; 1 →
  `MFVideoFormat_HEVC` `{43564548-...}`; 2 → `MFVideoFormat_AV1`
  `{31305641-...}`** — fecha o enum de vídeo 0=H264, 1=HEVC,
  2=AV1 em todo lugar.
- **`FUN_1800d9c90` = `CloneMediaType`** (MFCreateMediaType +
  CopyAllItems via vtable +0x100). **`FUN_1800d62f0` (rate/canais
  de áudio):** espera a flag `+0x488`; devolve `+0x480/+0x484`;
  **nuance: com efeitos de áudio (`+0x150 != 0`) e callback de
  saída (`+0x48 != 0`), o rate é FORÇADO para 48.000 Hz.**
  **`FUN_1800da8c0`:** enumera os tipos de saída do decoder MFT
  (vtable +0x70), escolhe o PCM, SetOutputType (vtable +0x80).
- **Correção de GUIDs [NET, complemento]:** `MF_MT_FRAME_RATE` =
  `{C459A2E8-3D2C-4E44-B132-FEE5156C7BB0}` (dd08) e
  `MF_MT_PIXEL_ASPECT_RATIO` = `{C6376A1E-8D0A-4027-BE45-
  6D9A0AD39BB6}` (dd18) — a rodada 17 tinha invertido os dois no
  relatório antes de corrigir (fonte: pacote `guid` de
  `windows-camera-go`, que cita os headers MF).
  `MF_MT_FRAME_SIZE` = `{1652C33D-...}` (dcf8) estava certo.
- **Novos itens p/ v0.4 (MAPEAMENTO_COMPLETO.md itens 37–39;
  PLANO_MESTRE.md §7.3 itens 20–22):** preset P4 como padrão +
  contra-rotação (360° − ângulo da fonte) antes de codificar, BGRA
  ×4 bytes; validar a fonte com portões em ordem (extensão →
  streams → codec → bit depth → resolução 360p–4096, par) contando
  todos os motivos de rejeição; probe da fonte antes de tudo
  (existir, ser arquivo, não estar vazio, abrir no SourceReader,
  extrair metadados) com a distinção MP4 fragmentado vs normal e a
  lista de motivos sem duplicar, máx. 6.
- **Abertos para a 18:** quem cria `+0x3e0`/`+0x490` (fontes do
  demux); de onde vêm os campos de encode `+0x4c0`/`+0x4c4` (fps),
  `+0x498`/`+0x49c` (dimensões), `+0x4b8`/`+0x4bc`, `+0x4b4`,
  `+0x4c8` e a ligação da rotação `+0x124` → `+0x4a0`; o que é um
  elemento de 0x2c0 bytes do vetor do `FUN_180023170`;
  `FUN_1800dc8a0` (andador de boxes do MP4); identidade exata da
  chave `{D7388766-...}`; helpers NVDEC/NVENC (`df770`, `dec20`,
  `df210`, `e8020`, `e3e40`, `e6cb0`, `e8800`); quem chama
  `CreateHandle` fora do Core (fronteira). OTA offline só com
  decisão do Tonny.

### 10.37 Décima oitava rodada — demux, campos de encode, `run`, andador de boxes, chave de aperture, helpers NVDEC/NVENC, `BackgroundSourceSwap` e `NodeGraphRetention` [EXE] (rodada 18)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA18.md`.

- **Contagem dos 8 originais: sem mudança (3 resolvidos — 1, 5 e 7;
  5 parciais — 2, 3, 4, 6 e 8; 0 desconhecidos).** A rodada 18
  fechou o File Processor de ponta a ponta, não o modelo dos olhos.
- **Ghidra runs CoreR18 / CoreR18b (todos EXIT=0): 1.793 + 2.074
  linhas, projetos `ghidra_proj36/37`.** Reutilizado o descompilado
  das rodadas 16–17 (`mux`, `encodeVideo`, `decodeVideo`,
  `Initialize`, construtor).
- **Demux (`FUN_1800c92f0`) por inteiro:** `CoInitializeEx` +
  `MFStartup(0x20070, 0)` (falha → −9107) → resolve o caminho p/
  URL → `MFCreateSourceReaderFromURL` (falha → −10002) →
  `GetNativeMediaType` com `FIRST_AUDIO_STREAM` (−3) e
  `FIRST_VIDEO_STREAM` (−4) → `FUN_1800d9c90` (`CloneMediaType`)
  clona o tipo de áudio em `+0x3e0` e o de vídeo em `+0x490`
  (**correção da 18: `+0x490` NÃO é "o objeto demuxer" — é um
  `IMFMediaType` clonado**). Enumera streams pelo major type GUID
  ("auds"/"vids"); `output_fps_multiplier` (`+0x68`, 1–4, senão
  log `"Invalid output_fps_multiplier=X; clamping to 1"`). Áudio
  p/ re-encode PCM/Opus (`+0x148==2` e `+0x13c ∈ {2,3}`): força
  saída PCM16 no SourceReader. Estimativas: `+0xa18` = nº total de
  quadros, `+0xa10` = amostras de áudio.
- **Campos de encode do pipeline — quem escreve é o demux, só em
  re-encode (`+0x14c==2`):** `+0x498`/`+0x49c` = largura/altura da
  fonte; `+0x4b8`/`+0x4bc` = largura/altura de saída (pedida ou da
  fonte); `+0x4a0` = rotação (`+0x124` — a ligação é a linha
  `mov 0x124(%rdi),%eax; mov %eax,0x4a0(%rdi)`); `+0x4b4` = 1 se
  há efeitos e rotação != 0; `+0x4a4`/`+0x4a8` = dimensões "em pé";
  `+0x4ac`/`+0x4b0` = o que o processador emite; `+0x4c0`/`+0x4c4`
  = fps (fonte × multiplicador, padrão 30/1); `+0x4c8` = bitrate —
  preferido: `MF_MT_AVG_BITRATE` da fonte escalado pela razão de
  áreas (teto 60 Mbps, só no upscale); fallback: 0,1 bit por pixel
  por quadro (piso 1 Mbps, teto 60 Mbps). **CORREÇÃO da 17:
  `+0x4b8` é largura e `+0x4bc` é altura (a 17 tinha invertido).**
- **`run` (`FUN_1800d5120`) por inteiro:** portão `+0xf8==0` →
  −3; 7 threads via trampolim `FUN_1800bdd20` (áudio A, decode,
  áudio B, processVideo, áudio C, encode, mux — slots `+0x368`
  a `+0x3c8`, duplicado → `terminate()`); o demux roda **síncrono
  na thread do `run`, depois das threads de pé**; fim: erro
  `+0xb1c` (primeiro erro vence) ou `"Pipeline finished in X ms"`.
- **MP4 fragmentado (`FUN_1800dc8a0`):** anda boxes de nível
  superior (máx. 1024); fragmentado = `moov` com `mvex` + pelo
  menos um `moof` (retorna 2); `mvex` sem `moof` = 1 (tratado
  como não-fragmentado em silêncio); 0 = não andou.
- **Chave `{D7388766-18FE-48C6-A177-EE894867C8C4}` RESOLVIDA:
  `MF_MT_MINIMUM_DISPLAY_APERTURE`.** Provas: bytes no `.rdata`;
  o código lê blob de 16 bytes e usa a 2ª metade como
  largura/altura (`MFVideoArea`); doc Microsoft "Picture Aspect
  Ratio" mostra o mesmo padrão canônico com fallback
  `MF_MT_GEOMETRIC_APERTURE` → `MF_MT_FRAME_SIZE`; tópico
  Microsoft Q&A "Media Foundation Wrong Size for Video" confirma
  que a área válida vai em `MF_MT_MINIMUM_DISPLAY_APERTURE`;
  commit do Wine lista o GUID no mesmo bloco de outros GUIDs
  idênticos aos do DLL. Ressalva: a linha literal `DEFINE_GUID`
  não foi vista impressa numa fonte aberta (GitLab negou acesso).
- **Helpers NVDEC/NVENC:** `df770` = `NvDecoder::Decode`
  (`CUVIDSOURCEDATAPACKET`, `cuvidParseVideoData`, throw linha
  946); `dec20` = construtor do `NvDecoder` (`cuvidCtxLockCreate`,
  stream próprio ou externo, `cuvidCreateVideoParser` com
  callbacks Sequence/DecodePicture/DisplayPicture/GetOperatingPoint/
  GetSEIMsg; **debug deixado no código: abre `sei_message.txt`
  p/ escrita quando o flag SEI está ligado**); `df210` =
  destrutor; `e8020` = construtor `NvEncoderCuda` (portões:
  `m_hEncoder==0` → throw linha 38, `cuContext==0` → throw linha
  43); `e3e40` = `CreateDefaultEncoderParams` (versões
  `0xf009000d`/`0xf007000d`, consulta de preset, ramos H264/HEVC/
  AV1 pelos GUIDs em 0x18023e350/360/370); `e6cb0` =
  `GetSequenceParams` (buffer 0x400, `nvEncGetSequenceParams`);
  `e8800` = `CopyToDeviceFrame` (portão: tipo de memória 1 ou 2;
  `CUDA_MEMCPY2D` por plano, async com stream). Fonte interna:
  `C:\builds\maxine-clients\maxine-thin-client\core\libs\
  mediafile_io\src\windows\NvDecoder.cpp` /
  `NvEncoderCuda.cpp` / `NvEncoder.cpp`. Thunks `0x180104xxx`
  são wrappers de carregamento tardio (nome exato da função CUDA
  não está no binário).
  **[CORREÇÃO da rodada 19:** a "consulta de preset" do `e3e40`
  não é `nvEncGetEncodePresetConfig` — o ponteiro em `+0x58` é
  `nvEncGetEncodeCaps` e a struct é `NV_ENC_CAPS_PARAM` (versão
  `0x7001000d`, `capsToQuery = 30`); o valor 30 do enum
  `NV_ENC_CAPS` continua sem identificar. E `+0x10` do encoder é
  o `m_hEncoder` (a tabela `m_nvenc` está em `+0xa10`), não o
  `m_nvenc` como a rodada 18 escreveu. Os valores
  `0x40000001`/`0x40000002` = **NV16/P210 confirmados** na rodada
  19 (aparecem literalmente nos switches dos 5 helpers de plano
  do encoder). Ver §10.38.]
- **Elemento de 0x2c0 bytes RESOLVIDO (papel; conteúdo parcial):**
  é o **bloco de parâmetros de um nó do grafo** (POD de 704
  bytes); o vetor em `+0x888` é a cópia retida
  (`NodeGraphRetention`), o de `+0x290` é a de preparo.
  `FUN_18012b5b0` = `BackgroundSourceSwap` (primeiro quadro do
  fundo — imagem ou vídeo — com wrapper `FUN_18011d600`/`e0`,
  pacote com timestamp de QPC, retarget do produtor, thread
  própria p/ vídeo via `FUN_180016610`); `FUN_180130100` =
  `update params` (reconciliação incremental por padrão;
  completa via `FUN_18012f330` só se o processador está parado
  ou a atualização falha). O mapa campo a campo do bloco
  continua desconhecido (padrões `-1,0`, `0,1`, `0,2`, `0,5`,
  int 21 — vivem nas structs do SDK, sem símbolos).
- **`FUN_1800d4380` = `receiveVideoPacket`:** fila de vídeo
  `+0x8f8` com backpressure (máx. 16 pacotes, condvar `+0x9b8`),
  broadcast `+0x970`, erro **−9112** p/ pacote nulo/vazio.
  Chamadores: wrapper 0x1800bca30 (demux, passthrough) e
  `processVideoFrames` (re-encode). **Correção:** as escritas
  `+0x4b4=0`/`+0x4c0=30`/`+0x4c4=1` em 0x1800d4625/0x1800d4636
  estão em `FUN_1800d4550` (cleanup/reset), não em `d4380` —
  o `d4550` solta `+0x490` e repõe os padrões do construtor.
- **Novos itens p/ v0.4 (40–43):** demux guarda clones dos tipos
  nativos e força PCM16 no re-encode; bitrate alvo = bitrate da
  fonte escalado pela razão de áreas, senão 0,1 bpp (piso 1 Mbps,
  teto 60 Mbps); distinguir MP4 fragmentado andando as boxes +
  ler `MF_MT_MINIMUM_DISPLAY_APERTURE` antes de
  `MF_MT_FRAME_SIZE`; parâmetros dos nós retidos + reconciliação
  só quando precisa + backpressure de 16 pacotes + erro −9112.
- **Abertos para a 19:** `FUN_18012f330` (reconciliação completa)
  e `FUN_180129510` (aplicar parâmetros no nó `+0x3b8`); quem
  escreve `+0x11f8`/`+0x11f0`/`+0x11f4` no `NvEncoder`;
  callbacks do parser NVDEC e helpers de plano do
  `CopyToDeviceFrame`; `FUN_1800d4550` (cleanup) por inteiro;
  `FUN_18012b070` e `FUN_180115590` (para nomear a classe do
  grafo). OTA offline só com decisão do Tonny.

### 10.38 Décima nona rodada — reconciliação completa e incremental por dentro, quem escreve os campos do `NvEncoder`, callbacks NVDEC por inteiro, helpers de plano, cleanup e PushVideoFrame [EXE] (rodada 19)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA19.md`.

- **Ghidra runs CoreR19 / CoreR19b (todos EXIT=0): 1.680 + 1.618
  linhas, projetos `ghidra_proj38/39`.** Lição operacional: não
  lançar o Ghidra via `nohup ... &` dentro de um exec curto (o
  grupo de processos morre); lançar como exec direto em primeiro
  plano e deixar o runtime acompanhar a sessão.
- **Reconciliação completa (`FUN_18012f330`,
  "SetEffectCombinations") por inteiro:** portão frame generation
  (efeito id 20 com enabled → `FUN_18014dd90()`; se indisponível,
  log linha 1235 e retorno −7382); flag `+0x101 = 1`
  ("reconciliando"); vetor vazio + streaming → para o processador
  (`+0x100`/`+0x3a8`/`+0x278` = 0, join da thread `+0x108`/`+0x110`,
  `FUN_18012de20(grafo, 0)`); vetor não vazio + parado → sobe a
  thread BG `FUN_180016610` (a mesma do `BackgroundSourceSwap`);
  por elemento, id 2 → `grafo+0x3a8` = byte +0x48 ("é vídeo" do
  fundo); espera > 25 ms pelo lock → log com `effectCount`,
  `fgxEnabled`, `bgReplaceEnabled`, `bgVideoStream`,
  `fgPushLockWaitMs`, `totalWaitMs` (linha 1312); aplica no nó via
  `FUN_180128fb0(grafo+0x3b8, ...)`; se 0 e `+0x102 == 0`, cria o
  objeto de 0xd0 bytes em `+0x8a0` (mutex `+0x50`, callback
  `FUN_18012e570` em `+0xb0`, back-pointer em `+0xb8`, timeout
  30000 em `+0xc0`, timestamp QPC em `+0xc8`) com thread
  `FUN_180016820`; Basic falhou → log linha 1257 e mapeia o status
  (46 → −7384, 19 → −7385, resto → −7383). O vetor de entrada é
  destruído em todos os caminhos.
- **Aplicar parâmetros no nó (`FUN_180129510`, incremental) por
  inteiro:** `param_1` é o nó (`grafo+0x3b8`); portões
  `nó+0x100 == 0` ("basic-not-initialized", linha 797) e
  `nó+0x58 == 0` ("null-node-manager", linha 802) → retorno 2
  (precisa da completa); por elemento copia 696 bytes (a partir
  de +8; os 8 primeiros = id) para o slot (`FUN_18011fce0`,
  escreve em `slot+0x18`); `FUN_180123c50` (converter); hash
  FNV-1a (offset `0xcbf29ce484222325`, primo `0x100000001b3`) na
  lista em nó+`0xa8`, regenera o bloco (`FUN_1801285a0`) e escreve
  no slot (`FUN_180120220`); preset ausente na lista em nó+`0x68`
  → log "missing-preset" (linha 839), retorno 2;
  `FUN_18014c1b0(node_manager, cópia de nó+0x188..0x1b4, nó+0x60)`
  ("set node parameters"): 0 → retorno 0, senão log linha 846 e
  retorno 2. Retornos: 0 = aplicado, 2 = completa, outro = status
  de `123c50`.
- **Quem escreve `+0x11f8`/`+0x11f0`/`+0x11f4` no `NvEncoder`
  RESOLVIDO:** o construtor base `FUN_1800e3640(this, deviceType,
  pDevice, largura, altura, formato, delay, b1..b4)` — `+0x11f0` =
  largura, `+0x11f4` = altura, `+0x11f8` = formato do buffer,
  `+0x2004` = delay, `+0x2028` = CUcontext, `+0x2030` =
  deviceType; zera a tabela NVENC (`+0xa10`, 0x708 bytes) e a
  config (`+0x1200`, 0xe00); abre a sessão com
  `NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS` (versão `0x7001000d`,
  apiVersion 13) via `nvEncOpenEncodeSessionEx` (`+0x108`); falha
  → exceção linha 70. `NvEncoderCuda` só repassa com deviceType
  = 1 (`NV_ENC_DEVICE_TYPE_CUDA`). Dois call sites com os mesmos
  valores fixos (formato `0x1000000` = ARGB, delay 3, bytes 0/0/1):
  `FUN_1800c4a10` (1280×720 — a sonda `QuerySupportedVideoCodecs`,
  que cria um encoder descartável só para perguntar os codecs) e
  `encodeVideo` `FUN_1800ccc40` (`+0x4b8`×`+0x4bc`, só cria se
  `+0x498`/`+0x49c` != 0). Ou seja: **o encoder do File Processor
  sempre recebe ARGB 8 bits**. Versões de struct implicam **NVENC
  API 13.0**. **Correções da 18 (anotadas no trecho antigo):**
  `+0x10` é o `m_hEncoder` (a tabela `m_nvenc` está em `+0xa10`);
  o ponteiro em `+0x58` é `nvEncGetEncodeCaps`
  (`NV_ENC_CAPS_PARAM`, `capsToQuery = 30`), não
  `nvEncGetEncodePresetConfig` — o valor 30 do enum `NV_ENC_CAPS`
  continua sem identificar.
- **Callbacks do parser NVDEC por inteiro:** os 4 endereços são
  thunks — `0x1800e23a0` = despacho virtual (`mov (%rcx),%rax;
  jmp *(%rax)`, 1º slot da vtable do `NvDecoder`, alvo ainda não
  identificado); `0x1800e00c0` = `jmp 0x1800dfcc0`;
  `0x1800e0f40` = `jmp 0x1800e00d0`; `0x1800e0f50` = `jmp
  0x1800dfa50` (handler SEI, ainda não descompilado).
  `FUN_1800e0f60` = `HandleVideoSequence` (comparado com o sample
  público do SDK — o DLL é um fork da Maxine): portões caps/
  resolução/MBCount (throws linhas 225–227, 230, 244, 257);
  reconfiguração via `FUN_1800e23b0` se o decoder já existe;
  formato de saída em `+0x4c` por croma/bit depth — **0 = NV12, 1
  = P016, 2 = YUV444, 3 = YUV444_16Bit, 4 = NV16, 5 = P216** — com
  fallback 0→1→2→3→4→5 pela máscara de caps (senão throw "No
  supported output format found", linha 300); nº de planos de
  croma `+0x38` = 1 por padrão, 2 só para os formatos 2 e 3 (a
  jump table em `0x1800e237c` é o switch por formato — `mov
  0xe237c(%r8,%rsi,4),%ecx` em `0x1800e1817`, com o caso 2 em
  `0x1800e1824` e a escrita em `0x1800e1829: mov %edx,0x38(%r14)`;
  ao lado, `0x1800e17dc` escreve a altura de croma em `+0x34`).
  **[Correção da rodada 21:** o rótulo antigo "deinterlace
  `+0x38` = 1 (Bob) / 2 (Adaptive)" estava errado — era um
  palpite pelos valores 1/2 coincidirem com o enum
  `cudaVideoDeinterlaceMode` (Bob=1, Adaptive=2). O campo é o
  nº de planos de croma: 1 para 420/422, 2 para 444. Prova: o
  `HandlePictureDisplay` (`e00d0`) usa o `+0x38` como
  multiplicador da altura de croma no tamanho do quadro em host
  e só copia o 2º plano extra quando `+0x38 == 2`. Ver §3.3.2 do
  relatório da 21.]; retorna
  `min_num_decode_surfaces` (byte +0xf do `CUVIDEOFORMAT`).
  `FUN_1800dfcc0` = `HandlePictureDecode`: espera de
  reconfiguração com `+0x90f` (máximo com `CurrPicIdx`, campo
  +0xc4 p/ AV1, +0xb8/+0xbc p/ VC1; loop com `Sleep(1)`, teto 1000
  iterações, senão devolve 0); mapa `+0xe4[CurrPicIdx]`; display
  imediato se `+0x90d` (chama `HandlePictureDisplay` direto —
  por isso o construtor anula o `pfnDisplayPicture` nesse modo).
  **[Correção da rodada 20:** o flag `+0x90f` é sempre 0 nesta
  build (os dois call sites do construtor passam `param_14 = 0`),
  então essa espera de reconfiguração é código morto — nunca
  executa. E o valor 2 que o `+0x90f` escreveria no offset 20 do
  `CUVIDPARSERPARAMS` não é `uReserved1[0]` (leitura da 19 pelo
  header antigo): é o bit 1 do dword de flags do layout atual,
  cujo `bAnnexb` documentado é o bit 0. Ver §10.39.]
  `FUN_1800e00d0` = `HandlePictureDisplay`: despejo SEI (flag
  `+0x90e`, 2 buffers por quadro em `+0x170`/`+0x178`/`+0x180`,
  tamanhos por tipo — 1 → 64 bytes, 4/5 → tamanho da tabela, 137
  → 24, 144 → 8, 147 → 1; AV1 escreve o tamanho cheio);
  `cuvidMapVideoFrame64` + `cuvidGetDecodeStatus` (log "Decode
  Error occurred for picture %d" se status 8/9); aloca quadro se
  faltar (host `new[]`, device `cuMemAlloc`/`cuMemAllocPitch`,
  pitch em `+0x7e8`); 2 cópias `cuMemcpy2DAsync` (luma + croma)
  e 3ª só se Adaptive; `cuvidUnmapVideoFrame64`; timestamp em
  `+0xc0`. `FUN_1800dfc30` = `pfnGetOperatingPoint` (só AV1, ponto
  em `+0x908`, `bOutputAllLayers` em `+0x90c`, retorno `(byte
  +0x90c << 10) | ponto`).
- **Helpers de plano do `NvEncoder` (os 5, por inteiro):**
  `e5ea0` = `GetChromaSubPlaneOffsets` (linha 962),
  `e5be0` = `GetChromaHeight` (989), `e5d40` = `GetChromaPitch`
  (929), `e6150` = `GetChromaWidthInBytes` (1020), `e6e70` =
  `GetWidthInBytes` (877) — tabelas por formato (NV12/YV12/IYUV/
  YUV444/YUV420_10BIT/YUV444_10BIT/ARGB/ARGB10/AYUV/ABGR/ABGR10/
  NV16/P210), todos com throw "Invalid Buffer format" (código 8).
  **Fechamentos:** `0x40000001`/`0x40000002` = **NV16/P210
  confirmados** (aparecem literalmente nos 5 switches); e o **U8
  (`0x40000000`) não está em nenhum dos 5 switches** (cai no
  throw) — divergência do sample público do SDK, que inclui o U8.
- **`FUN_1800d4550` (cleanup/reset) por inteiro:** resets atômicos
  (`xchg`) de `+0xb18`/`+0xb1c`/`+0x3d8–0x3df`; Release COM de
  `+0x3e0`/`+0x490`; escalares zerados e `+0x4c0 = 30`,
  `+0x4c4 = 1`; esvazia os vetores `+0x4d0`/`+0x590` sob as travas
  `+0x4f0`/`+0x5a8`; limpa o mapa `+0x158` e 4 mapas
  (`+0x260`/`+0x648`/`+0x728`/`+0x830`, chaves desconhecidas)
  **CORREÇÃO da 24 (§10.43): os 4 NÃO são mapas — são rings
  (`+0x260` ring de pacotes de vídeo do demux, `+0x648` ring
  PCM, `+0x728` ring de quadros decodificados, `+0x830` ring
  PCM); o padrão do destrutor não distingue mapa de ring.**;
  limpa as filas `+0x8f8` (vídeo) e `+0xa20`/`+0xa48` (áudio);
  zera os contadores e **retorna o valor antigo de `+0xa18`**
  (estimativa de quadros totais). NÃO reseta: threads
  `+0x368–0x3c8`, config, metadados, `+0xf8`, `+0xb20`, `+0x140`.
- **`FUN_18012b070` = PushVideoFrame por inteiro:** 7 args
  (`grafo, dados, param_3, param_4, param_5, param_6=callback,
  camada`); camada 1 = fundo, 0 = vídeo principal, outro = erro
  −40; portão `+0x4b8 == 0` (Basic não inicializado) → caminho D:
  reconstrói o grafo a partir dos retidos (`FUN_180076430` +
  `FUN_18012f220`) e reempurra o fundo guardado via
  `BackgroundSourceSwap`; quadros descartados sem fila: evento
  0x21 se camada 1, log "Queue is not created..." **1 vez a cada
  1000 quadros** (contador atômico global com teto 1000). Caminho
  A (fundo): gerencia o buffer retido `+0x3b0` (realoca se as
  dimensões mudaram), copia os dados (NULL → memset zero + errno
  22 EINVAL) e chama `BackgroundSourceSwap`. Caminho B (vídeo):
  chama `FUN_18012caa0` (push normal, 706 bytes — fica para a
  20). `FUN_180115590` = invólucro fino do `update params`
  (copia o vetor com `FUN_180076430`, chama `FUN_180130100`,
  destrói o vetor sempre). **Nome da classe do grafo:**
  `NodeGraphRetention` (nome dos logs; tag `[OFEFCT] `; sem RTTI
  no DLL, o nome C++ original continua desconhecido). Bônus:
  existe um `PushVideoFrameOffline` (variante do File Processor,
  não descompilada).
- **Mapa do bloco 0x2c0 (parcial, novo):** byte +0 = id do efeito,
  byte +8 = enabled; no efeito 2, bytes +0x48/+0x49 = flags "é
  vídeo"/"bgVideoStream". O resto continua sem mapa.
- **Novos itens p/ v0.4 (44–48):** encoder sempre ARGB, delay 3,
  sessão NVENC API 13; push com 2 camadas + reconstrução a partir
  dos retidos + log de descarte 1/1000; reconciliação incremental
  como caminho normal (vetor sempre consumido); display imediato
  após decodificar + espera de reconfiguração de 1000 ms +
  helpers de plano como tabelas prontas; reset que preserva
  config/metadados e devolve o total de quadros.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e 7),
  5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 20:** `FUN_1800dfa50` (handler SEI) e o alvo do
  1º slot da vtable do `NvDecoder`; `FUN_1800e23b0`
  (reconfiguração do decoder); `FUN_18012caa0` (push normal);
  `FUN_180128fb0` (aplicar no nó na completa); `FUN_1800c4a10`
  (resto do `QuerySupportedVideoCodecs`); `PushVideoFrameOffline`;
  `FUN_18012de20`/`FUN_18012df60` e o objeto 0xd0 bytes em
  `+0x8a0`; enum `NV_ENC_CAPS` valor 30; tipos SEI 136/137/144/
  147; o 2 em `uReserved1[0]` **[correção da rodada 20: não é
  `uReserved1[0]` — é o bit 1 do dword de flags no offset 20 do
  `CUVIDPARSERPARAMS`, e o flag `+0x90f` que o escreveria é
  sempre 0 nesta build]**; dwords AV1 em +0x40/+0x44; mapa
  completo do bloco 0x2c0. OTA offline só com decisão do Tonny.

### 10.39 Vigésima rodada — handler SEI, reconfiguração do decoder, push normal, aplicar-no-nó, sonda de codecs H264-somente, pipeline offline, parar/notificar, objeto de ociosidade e enums conferidos [EXE] (rodada 20)

Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA20.md`.

- **Ghidra run CoreR20 (EXIT=0): 13 funções, 1.529 linhas,
  projeto `ghidra_proj40`.**
- **Handler SEI (`FUN_1800dfa50` = `NvDecoder::GetSEIMessage`)
  por inteiro:** `CUVIDSEIMESSAGEINFO` = `{+0x00 dados, +0x08
  tabela (entradas 8 bytes {tipo, tamanho}), +0x10 nº msgs, +0x14
  picture_index}`; portão `picture_index > 31` → log `"Invalid
  picture index (%d)"`, retorno 0; soma os tamanhos; `+0x168`
  (`m_pCurrSEIMessage`, struct 0x18 bytes) NULL → log `"Out of
  Memory, Allocation failed for m_pCurrSEIMessage"` (log enganoso:
  testa o ponteiro, não o malloc); `malloc` + `memcpy` dos dados
  e da tabela; guarda no slot do quadro — slot A em `+0x170 +
  idx*0x30`, se ocupado slot B em `+0x188 + idx*0x30`; retorno 1.
  **2 slots por quadro, 32 quadros** (`+0x170..+0x770`, 0x600
  bytes); `+0x770` = `FILE* sei_message.txt`. O handler não
  interpreta tipos — só copia.
- **1º slot da vtable do `NvDecoder` RESOLVIDO:** vtable em
  `0x18023da48`; slot 0 = `0x1800e0f60` = `HandleVideoSequence`;
  os qwords seguintes são strings da tabela de nomes de codec —
  **vtable de um único slot**. Os 4 callbacks do parser estão
  todos resolvidos (`e23a0` = despacho virtual para
  `HandleVideoSequence`; `e00c0` → `dfcc0`; `e0f40` → `e00d0`;
  `e0f50` → `dfa50`).
- **`FUN_1800e23b0` = `NvDecoder::ReconfigureDecoder` por
  inteiro:** portões — mudança de bit depth → throw
  `"Reconfigure Not supported for bit depth change"` (código
  0x321); mudança de croma → throw `"...chroma format change"`;
  resolução acima do máximo → throw `"...width/height >
  maxwidth/maxheight"`, **exceto VP9 com `+0x8f8 == 0`** (tolerado,
  retorno 1, sem reconfigurar); só mudou a área de exibição →
  atualização barata (`+0x2c`/`+0x30`/`+0x34` via `df910`, `+0x38`
  via `df960`), retorno 1. Caminho completo: monta
  `CUVIDRECONFIGUREDECODERINFO`, copia o formato novo para
  `+0x58..+0x94`, recalcula crop/resize; se `+0x90f == 0` e
  `+0x910 < min_num_decode_surfaces` → `+0x910 = min`, `+0x8fa =
  1`; `cuvidReconfigureDecoder`; log `"Session Reconfigure Time:
  X ms"`; sucesso → `+0x8fa = 0`, **retorno `+0x910`**; falha →
  log `"Failed to Reconfigure Decoder"`, retorno 0.
- **Push normal (`FUN_18012caa0`) por inteiro:** `(grafo, dados,
  param_3, altura, largura, param_6)`; trava `+0x228`; se
  `+0x878 == 0` cria o objeto CPU via `FUN_18011d600(largura,
  altura, 7, 1)` — falha → `"Failed to create CPU memory"`,
  retorno `0xffffe2af` = **−7381 (código novo da família)**; se
  as dims mudaram, realoca via `FUN_18011d8e0` — falha →
  `"Failed to allocate CPU memory"`, −7381. `*(obj+0x20) = dados`
  — **o quadro NÃO é copiado**, o objeto só aponta para o buffer
  do chamador. Descritor `{0, tipo=3, largura, altura, 0, 0,
  flags, objPtr, param_6, contadorSequencialGlobal
  (DAT_1802ac3f8), timestampQPCns}` → `FUN_180122370(grafo+0x3b8,
  &desc, grafo+0x6d)`; sucesso 0, senão −1; destrava sempre.
- **Aplicar no nó (`FUN_180128fb0` = `EffectCombinationUpdate`)
  por inteiro:** log begin com `count` = (fim−início)/0x2c0 (4ª
  confirmação do tamanho 704); trava o mutex do nó; `+0x1b8 =
  0`, zera o vetor `+0x218`, `+0x238 = 0`; `125b70` + `1389b0`;
  se `+0x58 != 0`: `14ced0` + `14cf40`; se `+0x1e0 != 0`: log
  `"Previous node manager state cache not cleared - destroying
  now"` + `125550`; se `+0x58 != 0`: `13fc00`; `07d0c0` **limpa a
  tabela de slots**; por elemento copia 696 bytes (a partir de
  +8) e `076000` insere na tabela limpa — **a completa reconstrói
  a tabela do zero; a incremental atualiza no lugar**. Vetor
  vazio → `134290` + `125550` + `122eb0` (desmonta); senão
  `126460`; se 0 → `125970`; senão log `"Skipping frame-gen eager
  load because node graph initialization failed | status="` —
  **frame generation tem eager load opcional; falha só pula**.
  Retorno = status do `126460`.
- **Sonda `FUN_1800c4a10` = `QuerySupportedVideoCodecs` por
  inteiro:** saída struct 3 bytes `{h264@0, hevc@1, av1@2}`;
  `cuInit(0)` → falha: −2; `cuDeviceGet(&dev,0)` → −2;
  `cuCtxCreate(&ctx,0,dev)` → −2. Cria `NvEncoderCuda`
  descartável (0x2060 bytes, 1280×720, ARGB, delay 3); copia o
  GUID de 16 bytes de `DAT_18023af08`, chama `FUN_1800e5b30
  (encoder, &guid, 0x10)`; `h264 = (retorno > 0)`; `hevc = 0`,
  `av1 = 0` (zerados, nunca escritos). Destrutor `FUN_1800e8200`,
  `cuCtxDestroy`, log `"[MDFLIO]QuerySupportedVideoCodecs:
  h264=X hevc=Y av1=Z"`, retorno 0. **GUID lido direto do DLL =
  `{6BC82762-4E63-4CA4-AA85-1E50F321F6BF}` =
  `NV_ENC_CODEC_H264_GUID`; os dois GUIDs seguintes na mesma
  tabela são HEVC `{790CDC88-4522-4D7B-9425-BDA9975F7603}` e AV1
  `{0A352289-0AA7-4759-862D-5D15CD16D254}`, mas o `c4a10` não os
  usa — a sonda é H264-somente e devolve `hevc=0, av1=0`
  sempre.**
- **Pipeline offline por inteiro:** `FUN_180079ea0` =
  `PushVideoFrameOffline` — se `*(processador+0x338) == 0` →
  log `"PushVideoFrameOffline: offline video processor not
  initialized; dropping frame"`, retorno −4; senão repassa para
  `FUN_180115300` (push offline real, não descompilado).
  `FUN_180038ff0` = `HandleMediaIOVideoDataCallback` (roteador):
  estado global via `FUN_18002e520()`; se `*(global+0xf570) ==
  0` → offline (`FUN_180079ea0(global+0x2668,...)`), falha → log
  `"HandleMediaIOVideoDataCallback: PushVideoFrameOffline failed:
  X"`; senão, dados nulos → 0, senão `FUN_1800739e0
  (global+0x2660, *(global+0xf568),...)` (caminho ao vivo, não
  descompilado). `+0x2668` = contêiner do processador offline,
  `+0x2660` = pipeline ao vivo, `+0xf568` = ponteiro passado aos
  dois. `FUN_180033a40` = `InitLocalProcessorOffline`: vídeo sem
  stream → log; se `+0xf570 == 0`: `20e70` + `07e120` (init vídeo
  offline) com cronômetro — falha → status em `+0xf58c` (LOCK),
  `0278c0(..., "initVideoProcessorOffline", status)`, `+0xf588 =
  0`, string `"Media file processing - offline video processor
  init failed"` + `043280` (reporta erro), limpeza, retorno =
  status; sucesso → log `"video processor initialized with X
  effect(s)"` (X = (fim−início)/0x2c0 — 5ª confirmação do 704).
  Se `+0xf570 != 0` → log `"no video effects requested,
  bypassing offline video processor (decoded frames will be
  routed directly to encoder)"`. Áudio: sem stream → log; se
  `+0xf571 != 0` → bypass; senão `20c50` + `07d390` — falha → log
  `"initAudioProcessorOffline failed: X -- audio will pass
  through unchanged"`, `07a670`, `+0xf571 = 1`; sucesso →
  `"audio processor initialized"`. **Assimetria: falha de vídeo
  é fatal; falha de áudio só desvia e segue.** StartPipeline: se
  `+0xf589 == 0`: `0739f0(global+0x2660, *(global+0xf568))` —
  falha → mesmo padrão do vídeo (string `"Media file processing
  - starting..."`); sucesso → logs `"Offline mode init time: Xms
  (videoInit=Ams audioInit=Bms startPipeline=Cms"` e `"pipeline
  started; wall-clock since ProcessMediaFile entry=Xms"`. Se
  `+0xf589 != 0` (cancel) → log `"cancel requested before
  StartPipeline -- rolling back"`, `278c0("cancelled before
  StartPipeline", 0)`, `+0xf588 = 0`. Fim: limpeza, retorno 0.
  Correção de rota: a função `FUN_18006b670`, onde a 19 tinha
  visto o log do `PushVideoFrameOffline`, **não** é o callback de
  mídia — o trecho em `0x18006c0b7` é log de enumeração de
  endpoints de áudio.
- **`FUN_18012de20` por inteiro:** se `param_2 == 0`: trava
  `+0x228`, se `+0x878 != 0` → `FUN_18011d780()` + zera; sempre:
  trava `+0x188`, se `+0x880 != 0` → `11d780` + zera. `+0x878` =
  buffer de vídeo do `12caa0`; `+0x880` = buffer de fundo do
  `12b5b0`. `11d780` é o destrutor/liberação do objeto de memória
  CPU (confirmado no assembly: recebe o objeto em `rcx`).
- **`FUN_18012df60` (segundo passo do `12f330`, após o `128fb0`)
  por inteiro:** se `+0x27a != 0`: resultado em `+0x2b0` (`= 4`,
  `+0x2b4 = −7381`, `+0x2b8 = *(+0x2a8)`, `+0x2c0 = *(+0x27b)`)
  + `_Cnd_broadcast(+0x2c8)`. `+0x27a = 0`, `*(+0x27b) = 0` (2
  bytes), `+0x280`/`+0x288 = 0`, `+0x298 = *(+0x290)`. Se
  `FUN_180128450(grafo+0x618) != 0`: descritor zerado (só contador
  + timestamp QPC) → `FUN_1801286a0(grafo+0x618, &desc)` sob trava
  `+0x1d8` — provável quadro-sentinela (flush/EOS), interpretação
  não confirmada. `+0x278 = 0`, `+0x279 = 0` (xchg). Se `+0x120
  != 0`: se é a thread atual → `FUN_1801bb3ac(5)`; senão
  `_Thrd_join` do handle `+0x118` (falha → `bb3ac(2)`), zera
  `+0x118`/`+0x120` — **segunda thread do grafo** (a BG vive em
  `+0x108`/`+0x110`). Drena os mutexes `+0x188`/`+0x1d8` via loop
  `FUN_180075c90` alternado (termina com os dois travados). Se
  `+0x718 != 0`: `FUN_180122eb0(grafo+0x618)`. Se `+0x880 != 0`:
  `11d780` + zera. **Mapa novo do bloco 0x2c0:** varre o vetor;
  elemento `id == 2` com ints em `+0x2a0` e `+0x2a4` ambos != 0 →
  `grafo+0x90 = int@+0x2a4`, `+0x8c = int@+0x2a0`, `+0x908 =
  (ulong)int@+0x2a0`, `+0x910 = (ulong)int@+0x2a4`; `+0x918 = 0`,
  `+0x920 = −1`; `+0x279 = 1` (marca "primeiro quadro de fundo
  pendente"); para. Destrava `+0x188`/`+0x1d8`, destrói o vetor,
  retorno 0.
- **Objeto 0xd0 bytes em `+0x8a0` — RESOLVIDO como temporizador
  de ociosidade:** `FUN_180016820` (trampolim de thread, 45
  bytes): `(*(struct+0x10))(*(struct+8), *struct)`; depois
  `_Cnd_do_broadcast_at_thread_exit()`, `free(struct)`, retorno
  0. Struct 0x18 bytes `{byte flag @0, ptr @8, fn @0x10}` — o
  `12f330` aloca `{1, obj, FUN_1800558f0}`. `FUN_18012e570`
  (callback em `+0xb0`): log `"Timeout. Idling camera effects
  down to save resources"` e, se `param_1 != 0`, chama
  `FUN_18012e600(param_1)`. Timeout de 30000 ms (em `+0xc0`):
  sem atividade por 30 s, desliga os efeitos de câmera para
  economizar recursos. `FUN_18012e600` (o desligamento em si)
  não descompilado. `FUN_180076430` (helper): clona o vetor de
  parâmetros (`reserve` + `copy`) — explica seu uso em
  `12f330`/`12f220`/`115590`/caminho D do `12b070`: clona o vetor
  antes de passar às funções de reconcile que o consomem.
- **`param_6` do `PushVideoFrame`/`BackgroundSourceSwap` —
  PARCIALMENTE RESOLVIDO:** verificado no `decompiled_r18b.txt`
  (`FUN_18012b5b0`): o `param_6` é copiado para dentro dos dois
  descritores de quadro montados pelo Swap e passado junto ao
  `FUN_180122370` — no mesmo slot em que o `12caa0` o coloca
  (depois do ponteiro do objeto de memória, antes do contador
  sequencial). É um campo de 8 bytes do descritor de quadro, que
  atravessa `PushVideoFrame` → `12caa0`/`12b5b0` → `122370` sem
  ser lido nem alterado por nenhuma das três funções. O sentido
  exato depende de quem chama o `PushVideoFrame` — os chamadores
  ainda não foram mapeados.
- **Enums e sentidos conferidos no header do SDK 13:**
  `NV_ENC_CAPS` valor 30 = **`NV_ENC_CAPS_ASYNC_ENCODE_SUPPORT`**
  (enum `_NV_ENC_CAPS` do `nvEncodeAPI.h`) — o
  `CreateDefaultEncoderParams` pergunta ao driver se o encoder
  suporta encode assíncrono. Tipos SEI: **136 = Time Code**,
  **137 = Mastering Display Colour Volume** (HDR10, 24 bytes —
  confere com o despejo), **144 = Content Light Level
  Information** (payload padrão 4 bytes; o DLL escreve 8 —
  divergência anotada), **147 = Alternative Transfer
  Characteristics** (HLG, 1 byte — confere); tipo 1 = Pic Timing
  (64 bytes; 6 se MPEG-2), tipos 4/5 = tamanho da tabela.
  **Correção à rodada 19:** o "2 em `uReserved1[0]`" não é
  `uReserved1[0]` — é o **bit 1 do dword de flags no offset 20
  do `CUVIDPARSERPARAMS`** (layout atual: `bAnnexb:1,
  reserved:31`; o `bAnnexb` documentado é o bit 0, valor 1). E o
  flag `+0x90f` que o escreveria é **sempre 0** nesta build: os
  dois call sites do construtor (`FUN_1800c8a80` em `0x1800c8d3d`
  e `FUN_1800d7bf0` em `0x1800d8521`) passam `param_14 = 0`. Os
  dois call sites diferem no resto: o primeiro usa frames em
  device (`param_3 = 1`) e `clkRate = 1000` (1 kHz); o segundo
  usa frames em host (`param_3 = 0`) e `clkRate = 10000000`
  (10 MHz, o padrão); os dois escolhem o codec por switch (4 =
  H264, 8 = HEVC, 0xb = AV1, 0xc = VP9). Consequência: o caminho
  que o `+0x90f` destrava — a espera de reconfiguração no
  `HandlePictureDecode` e a supressão do auto-update de `+0x910`
  no `ReconfigureDecoder` — é **código morto nesta build**. O
  sentido pretendido do bit 1 continua sem confirmar.
  **Dwords AV1 em +0x40/+0x44 — PARCIALMENTE RESOLVIDO:** são o
  máximo corrido de largura/altura do stream AV1 (usados como
  `ulMaxWidth`/`ulMaxHeight` na reconfiguração); os 8 primeiros
  bytes do `raw_seqhdr_data` do `CUVIDEOFORMATEX`. O que o driver
  escreve ali não foi confirmado em documento público.
- **Mapa do bloco 0x2c0 (atualizado):** byte +0 = id, byte +8 =
  enabled; efeito 2: bytes +0x48/+0x49 = flags "é vídeo"/
  "bgVideoStream", ints +0x2a0/+0x2a4 = par de dimensões (provável
  largura/altura do vídeo de fundo). O resto continua sem mapa.
- **Novos itens p/ v0.4 (49–50):** push sem cópia + descritor com
  contador global e timestamp QPC em ns; completa reconstrói a
  tabela do zero; eager load do frame-gen opcional; padrão
  "desvia quando não há efeitos", assimetria vídeo-fatal/
  áudio-não-fatal, telemetria de tempo por fase com QPC.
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

### 10.40 Vigésima primeira rodada — push offline/ao vivo e `param_6`/`param_7`, fila ring buffer, threads FG/BG, sonda por GUID, croma, grafo de nós por inteiro e `ProcessMediaFile` [EXE] (rodada 21)

- **Push offline/ao vivo e `param_6`/`param_7` — RESOLVIDO:**
  `FUN_180115300` = guarda-NULL + tail-jump para o
  `PushVideoFrame` (`FUN_18012b070`) — o push offline não tem
  corpo próprio; `FUN_1800739e0` = thunk puro para o
  `FUN_1800baae0` (`NvMxnCltMediaFileIO_ReceiveVideoPacket`:
  handle NULL → −4, senão `FUN_1800bca30()`); `FUN_180122370`
  = guarda da fila (`*(grafo+0x408) == 0` → 34) + repasse ao
  `FUN_180132ec0`. O `PushVideoFrame` tem **7 parâmetros, não
  6**: `param_6` = ponteiro de função (callback, tipo `code *`),
  copiado para dentro dos descritores (`desc+0x38`) e nunca
  chamado nem lido por `12b070`/`12caa0`/`12b5b0` — em todos os
  chamadores observados ele é NULL (0), por isso o sentido fino
  continua sem confirmação; `param_7` = "input layer" (0 =
  vídeo normal → `12caa0`, 1 = fundo → `12b5b0`, outro → log
  `"Unsupported Input layer for push video frame"` e −40). O
  `12b070` loga `"Queue is not created. Not pushing the frame."`
  **1 vez a cada 1000 tentativas** (contador global + contador
  de log que volta a 1 a cada 1000) e, no caminho `param_7 ==
  0`, **cada quadro de vídeo reinicia o temporizador de
  ociosidade de 30 s** (`FUN_180114280(grafo+0x8a0)`).
- **Fila ring buffer (`QueueManager::Push`, `FUN_180132ec0`) —
  RESOLVIDO:** slots de 0x50 bytes; trava mutex em `fila+8`;
  fila parada (`+0x1b8`) → retorno 0 em silêncio; cheia +
  flag 0 → **descarta o mais antigo** (log `"Dropping frame:
  "`); cheia + flag 1 → **espera bloqueante com timeout de
  300 ms** (deadline QPC + 300.000.000 ns; timeout → log
  `"Localprocessing frame push timeout occurred."`, retorno 5);
  copia `desc+0x38`/`+0x40`/`+0x48` para o slot e converte a
  imagem **BGRA→BGR** via `FUN_18011d9d0(desc+0x30, slot+0x30,
  1.0f, 0)` (falha → retorno 20). O flag vem de
  `*(grafo+0x6d)`. Descritor de quadro (0x50 bytes, releitura
  do `12caa0`): `+0x00` = {0, tipo 3}, `+0x08` = {altura,
  largura}, `+0x10` = 0, `+0x18` = 0, `+0x20` = 0, `+0x28` =
  flags, `+0x30` = ponteiro do objeto de memória CPU,
  `+0x38` = `param_6`, `+0x40` = contador sequencial global,
  `+0x48` = timestamp QPC em ns.
- **Ociosidade e threads — RESOLVIDO:** `FUN_18012e600` =
  desligar por ociosidade — não desliga nada diretamente,
  reconcilia o grafo com lista vazia em modo override
  (`FUN_18012f220(grafo, &vetorVazio, 1)`); `FUN_180114280` =
  reiniciar o temporizador — CONFIRMADO (trava `obj+0x50`,
  QPC → ns, grava em `obj+0xc8`, destrava); `FUN_180016610` =
  trampolim da thread BG — CONFIRMADO (struct 16 bytes
  `{ponteiro @0, função @8}`; alvo `LAB_18012b060` → guarda-NULL
  → `FUN_18012d360(grafo)`; irmão `LAB_18012b050` →
  `FUN_18012d180(grafo)`). `FUN_18012d360` = main da thread
  **FG** (fila `+0x3b8`, "FG Start Streaming"): pop via
  `FUN_1801286a0`, catch-up de BG com fórmula `(+0x918 ×
  +0x908 × W) / (+0x910 × H)` e abandono após 99 falhas (log
  `"BG pull stalled: ..."`), post-process-execute/transfer e
  entrega via callback `+0x128` (`dataPtr, W*H*4, timestamp`).
  `FUN_18012d180` = main da thread **BG** (fila `+0x618`, "BG
  Start Streaming"): pop bem-sucedido com `+0x3a8 == 0` é o
  sentinela/EOS empurrado pelo `12df60` — a thread sai.
  Helpers de mutex confirmados: `FUN_1801bad18` = trava
  (try-lock, dono em `+0x48`, recursão em `+0x4c`),
  `FUN_1801bad78` = destrava.
- **Sonda por GUID (`FUN_1800e5b30`) — RESOLVIDO:** wrapper do
  `nvEncGetEncodeCaps` — monta `NV_ENC_CAPS_PARAM` na pilha
  (`version = 0x7001000d` = `NVENCAPI_STRUCT_VERSION(1)` no SDK
  13, GUID copiado, `capsToQuery = param_3`) e chama o ponteiro
  em `encoder+0x58`. No único call site (a sonda `c4a10`),
  `param_3 = 0x10 = 16 = NV_ENC_CAPS_WIDTH_MAX` — a sonda
  pergunta a largura máxima de saída para o H264 e `h264 =
  (maxWidth > 0)`. Fecha a hipótese da 20 (§3.4.1): não é
  consulta de preset.
- **Croma — RESOLVIDO, com CORREÇÃO à rodada 20:**
  `FUN_1800df910(formato)` = fator de altura de croma (1.0f
  para 444/422, 0.5f para 420); `FUN_1800df960(formato)` = nº de
  planos de croma (2 para 444, 1 no resto). **O `+0x38` do
  decoder NÃO é "deinterlace" — é o nº de planos de croma.**
  Prova: o `HandlePictureDisplay` (`e00d0`) usa o `+0x38` como
  multiplicador da altura de croma no tamanho do quadro em host
  — 420: (1×H/2+H) = 1,5 plano; 444: (2×H+H) = 3 planos; 422:
  (1×H+H) = 2 planos — e só copia o 2º plano extra quando
  `+0x38 == 2`. O `HandleVideoSequence` escreve o `+0x38` = 1
  por padrão, 2 só para os formatos 2 e 3 (switch por formato,
  jump table em `0x1800e237c`; escrita em `0x1800e1829`) — os
  valores 1/2 coincidiam com o enum `cudaVideoDeinterlaceMode`
  (Bob=1, Adaptive=2) e geraram o palpite errado. O modo
  deinterlace de verdade vive em
  `CUVIDDECODECREATEINFO.DeinterlaceMode` e não aparece neste
  campo. Correção anotada no trecho antigo (§10.39, §4.22,
  §7.22 e §3.2 da 20). Formatos de saída em `decoder+0x4c`:
  420 → 0/1, 444 → 2/3, 422 → 4/5 (8/16-bit); valores 4/5 só
  existem por derivação do código.
- **Grafo de nós por inteiro — RESOLVIDO:** `FUN_180122eb0` =
  desmontar/limpar o nó (junta a thread do nó em `+0x250`/
  `+0x258` — a terceira thread do grafo —, destrói a fila em
  `+0x50`, o node manager em `+0x58`, o pipeline de frame-gen
  em `+0xf8` e o interpolador em `+0xf0`, zera `+0xe1`,
  destrói o HPCtx, `*(nó+0x100) = 0`); `FUN_180126460` =
  inicializar o grafo (7.968 bytes: snapshot de params,
  `FUN_180123c50` = converte params, bloco default de frame-gen
  com o efeito id 5, dispatch por id — 22 = atalho "no-effect",
  {1,4,6,7,12,19} / {13,2} / 0 / 17, resto = `"Effect not yet
  implemented"` + **erro fatal 2** —, três modos
  fresh/incremental/resolution-retarget, pós-processo VSR com
  presets por nome via `FUN_180121df0` — `"VideoSuperRes"` →
  0x15=21, `"GreenScreen"` → 0, `"NvMaxine_EFFECT_VIGNETTE"` →
  0x11=17); `FUN_180125970` = ativar o frame-gen (portões
  `+0xe1`/`+0x175`/`+0xf8`; **lazy load**: se a superfície de
  entrada não existe, log `"Frame-gen input surface not
  resolvable at enable; first frame will load"` e usa defaults;
  configura com `fgxMultiplier` em `+0xe4` e o 2º parâmetro fgx
  em `+0xe8`, nome não fechado).
- **`ProcessMediaFile` (`FUN_180039f20`, 11.236 bytes) —
  RESOLVIDO por inteiro:** portões de entrada (request NULL →
  −41; path NULL → `"null input or output file path"` → −41;
  path vazio → −10001; array de efeitos NULL com contagem > 0
  → −41); guarda de "já em andamento" (`+0xf575`, −9106);
  limpa os vetores globais de 0x40 bytes em `+0xfa40` e
  `+0xfa58`; junta a thread de fundo do run anterior
  (`+0xf578`/`+0xf580`); log de início com os dois arquivos;
  loop por efeito (entrada de 0x18 bytes `{id, paramsPtr,
  paramsSize}`; `FUN_18002a840(mapa, id)` → nome; bloco 0x2c0
  com template — id em +0, floats −1.0f, 600 bytes zerados,
  cauda `0x15, 0.5f, 0, 2, 1`); switch por id de ENTRADA:
  1/2/3 = background, 4 = face zoom, **5 = VSR (portão de GPU:
  capability 0x14=20; se 0 → `"requires Amepere or newer"` —
  typo no binário — status −7388)**, 12/18 = relight (304
  bytes: HDRI, rotation/fov/intensity/specular, arredondamento
  `round(x*1000)/1000`), **15 = strength + faceTracking
  (candidato a ser o contato visual — NÃO confirmado, nenhuma
  string liga o id 15 aos olhos)**, **20 = frame-gen (portão
  de GPU: capability 0x15=21; se 0 → `"requires Ada or newer"`,
  status −7387; multiplier ≤4, default 2, modelType ≤2)**;
  áudio MicDenoise/MicEchocan/MicStudiovoice (bytes +0x28/
  +0x29/+0x2a, strengths e micProfile); `CreatePipeline`
  (`FUN_1800736f0`, handle em `+0xf568`); **passthrough do
  pipeline ao vivo** para o run offline (flags `+0xf572`/
  `+0xf573`/`+0xf574`/`+0xf576` = 1); bypass de vídeo
  (`+0xf570` = 1 sem efeitos); struct de fonte com callbacks
  `39690` (vídeo/EOS), `39830` (áudio), `37a90` e `2bff0`
  (fundo); **o carregamento de modelo + StartPipeline roda
  numa background thread** (`InitLocalProcessorOffline` passado
  como ponteiro de função para `FUN_180012b50`). O `"king"` da
  lista de strings NÃO é nome de parâmetro: são os 4 bytes
  finais da string `"faceTracking"` montada na pilha.
  **CUIDADO:** `39f20` e `126460` usam `__chkstk` (stack
  dinâmico) — offsets do bloco derivados dos nomes de locais
  da pilha do Ghidra não são confiáveis; só os valores e os
  layouts dos structs de PARAMS de entrada são.
- **Tensão 5 vs 21 (VSR) — RESOLVIDA: duas numerações.** Id
  de ENTRADA 5 = VSR; id INTERNO 21 = VSR. A conversão vive no
  `FUN_180123c50` (não descompilado). O dispatch do `126460`
  nunca vê o 21 porque o VSR é só pós-processo. GreenScreen
  (0) e Vignette (17) têm o mesmo id nas duas numerações.
- **Invólucro `0x1800bc8e0` — PAPEL RESOLVIDO, NOME
  IRRESOLVÍVEL PELO EXECUTÁVEL:** `(param_1)`: NULL → −41,
  senão `FUN_1800c4a10()` — ignora o próprio argumento. Cadeia
  `73920` → `ba820` → `bc8e0` → `c4a10`: três adaptadores de
  ABI em cascata para o mesmo `QuerySupportedVideoCodecs`. A
  tabela de exportação do DLL tem **38 funções só por ordinal,
  sem nenhum nome** (sem name table) — o nome não existe no
  binário. Registrado assim, não como desconhecido aberto.
- **Empurradores de fundo — RESOLVIDO:** `FUN_18002bf70`
  (só empurra se `+0xf572 == 0` — o flag "background bypass")
  e `FUN_18002bff0` (incondicional) empurram como camada de
  FUNDO (`param_7 = 1`, `param_6 = 0`); `FUN_180079e80` = push
  offline com checagem (`+0x28b == 0` e `+0x48 > 0`, senão
  −7379). Registros por `lea`: `2bf70` no
  `InitLocalProcessorOffline` (slot `+0x168` em
  `global+0x2a38`), `2bff0` e `38ff0` no `ProcessMediaFile`
  (slots `+0x168` e `+0x510`; vizinho `+0x508` = `38fa0`,
  áudio), `3d0d0` (PIP/split-screen/VSR) em `global+0xfbf8`.
  `FUN_180039690` = callback de EOS/falha do processador
  offline de vídeo (status 5 e 18 = fim de stream) e 2º
  chamador do caminho ao vivo; `FUN_180073930` = invólucro do
  StartPipeline (`"Initializing Core Media File IO"` +
  `FUN_1800ba830`, não descompilado — **descompilado na 22
  (§10.41): é o `NvMxnCltMediaFileIO_Initialize`, que aloca o
  objeto Media File IO de 0x130 bytes**).
- **Mapas do `d4550` — PARCIALMENTE RESOLVIDO:** o `d4550`
  limpa 7 mapas por swap-com-vazio (`+0x160` via `c6fe0`,
  `+0x268`/`+0x730`/`+0x830` via `c70e0`, `+0x8f8` via `bfa90`
  + `c70e0`, `+0xa20`/`+0xa48` via `bfa10` + `c6eb0`)
  **CORREÇÃO da 24 (§10.43): só o `+0x148`/`+0x160` é mapa
  de verdade — os outros 6 são rings (`+0x260` pacotes de
  vídeo do demux, `+0x648` PCM, `+0x728` quadros
  decodificados, `+0x830` PCM, `+0x8f8` vídeo,
  `+0xa20`/`+0xa48` áudio/vídeo codificado); o padrão do
  destrutor não distingue mapa de ring.**; layout
  do mapa `{+0x08 = buckets, +0x10 = nº de buckets, +0x18 =
  size/seed, +0x20 = nº de elementos}`; `c6fe0` destrói valores
  polimórficos (destrutor virtual), `c70e0`/`c6eb0` dão `free`
  direto (dados simples); `bfa90`/`bfa10` = swap de 5 qwords.
  O mapa `+0x148`/`+0x160` é consultado no `126460` por chave
  int (id de efeito, guardada no offset `+0x10` do nó); o mapa
  `+0x78`/`+0x90` tem o id 21 removido ao desativar o
  pós-processo. As chaves dos outros 5 mapas não foram
  identificadas. **CORREÇÃO da 24 (§10.43): os "outros 5
  mapas" não são mapas — são rings; só o `+0x148`/`+0x160`
  é mapa de verdade.**
- **Bloco 0x2c0 (atualizado):** `+0x00` = id do efeito (uint),
  `+0x08` = enabled, efeito 2: `+0x48`/`+0x49` = flags
  "é vídeo"/"bgVideoStream", `+0x2a0`/`+0x2a4` = par de
  dimensões. Ids por nome: 0 = GreenScreen, 1/2/3 =
  background, 4 = face zoom, 5 = VSR (entrada) / 21 = VSR
  (interno), 12/18 = relight, 15 = strength+faceTracking (nome
  não fechado), 17 = Vignette, 20 = frame-gen, 22 = no-effect.
  Ids 6, 7, 13, 19 seguem sem nome.
  **CORREÇÃO da 22, anotada aqui (a correção em si está em
  §10.41): o efeito 15 NÃO é o contato visual — é a vinheta
  (`CamVignette`); os params "strength + faceTracking" são os
  da vinheta. Os olhos são o id 8 (`CamEyecontact`). O id 6 =
  `CamDenoise`; 7, 13 e 19 não têm nome próprio
  (`CamEffect7`/`CamEffect13`/`CamEffect19`).**
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 22:** `FUN_1800bca30` (corpo ao vivo de
  verdade, 142 bytes), `FUN_1800ba830` (StartPipeline, 108
  bytes), `FUN_180123c50` (conversão de params, 3.996 bytes),
  `FUN_1801286a0` (pop/dequeue da fila, 2.305 bytes),
  `FUN_180128420`, `FUN_18002a840` (lookup id→nome) + onde o
  mapa `local_728` do `39f20` é populado (para fechar o nome do
  efeito 15 e dos ids 6/7/13/19); os 2 call sites do
  `FUN_180114280` (`0x1801098e5`, `0x18010b88e`); o 2º
  parâmetro fgx em `nó+0xe8` (via `FUN_180152f70`); chaves dos
  5 mapas restantes do `d4550`; resto do mapa do bloco 0x2c0;
  sentido fino do `param_6` (sempre NULL nos chamadores
  observados). OTA offline só com decisão do Tonny.
  **Todos resolvidos na 22 (§10.41), exceto: chaves dos 5–6
  mapas restantes do `d4550`, resto do mapa do bloco 0x2c0 e o
  sentido fino do `param_6` (segue aberto).**

### 10.41 Vigésima segunda rodada — o tradutor de ids e a tabela id→nome (os olhos são o id 8), o corpo ao vivo por inteiro, o pop com pacing e latência, o áudio e o frame-gen [EXE] (rodada 22)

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
  vinheta (a vinheta segue o rosto). Os olhos são o id 8 de
  entrada.**
- **O tradutor (`FUN_180123c50`, "convert effect parameters")
  — RESOLVIDO:** itera o mapa de efeitos de entrada em
  `+0x148`/`+0x160` e insere cada bloco 0x2c0 na tabela de
  presets em `+0x60` via `FUN_1801209d0` (o `insert` do
  `unordered_map<int, Bloco>`: FNV-1a da chave de 4 bytes,
  nó de 0x2d0 bytes, chave em `+0x10`, valor em `+0x18`,
  devolve `{nó*, inserido?}`; `"unordered_map/set too long"`
  se estourar). **Layout do nó do mapa (assembly):**
  `+0x00` = próximo, `+0x08` = ?, `+0x10` = id (int), `+0x18`
  = bloco+0x08..+0x2bf (696 bytes). Tabela de tradução
  (jump table `0x180124b98`, conferida no DLL — o Ghidra
  fundiu os cases 5 e 6): 0 → 22 (template no-effect); 1 →
  0, depois 2; 2 → 0, depois 13; 3 → 0; 4 → 1; **5 → nada
  (pulado — o VSR não vira nó, é só pós-processo)**; 6 → 6;
  7 → 5; **8 → 7 (os olhos viram o nó 7, na 1ª categoria do
  dispatch do `126460`)**; 15 → 17 (só se `!bVar9`); 18 →
  19; 20 → frame-gen (só flags, sem nó); 9, 10, 11, 12, 13,
  14, 16, 17, 19 → `"Invalid Effect in JSON"` + erro fatal 6.
  Preâmbulo: procura os ids 5 e 3 no mapa e a chave 15 na
  tabela de slots (`FUN_180128380`, o `contains` do mapa);
  se 5 e 3 existem e estão habilitados e a chave 15 existe →
  `bVar9 = true` e a vinheta (nó 17) NÃO é inserida (o porquê
  não está no executável). **Tensão 5 vs 21, fechamento
  final — são três numerações:** entrada/API 5 =
  `CamSuperres`; nó 5 = o nó de pós-processo, que vem do id
  de entrada 7 (`CamEffect7`, sem nome próprio); preset 21 =
  o id na lista de presets do pós-processo. O id 12
  (`CamRelighting`) é rejeitado na conversão ao vivo (erro 6)
  mas aceito offline — só a variante desk-light (18) existe
  ao vivo.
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
  `shared_ptr` no fim (decrementos atômicos + destrutores
  virtuais). `FUN_1800d4380` = `receiveVideoPacket`:
  data/size nulos → log `"receiveVideoPacket: data is nullptr
  or size is 0. ... Stripping down pipeline"`, `*(+0xb1c) =
  −9112` e `FUN_1800d6080` (strip down); senão trava
  `+0x920` e **espera enquanto a fila em `+0x918` tiver > 15
  pacotes (backpressure: no máximo 16)**, empurra
  `{data, data+size}` na fila em `+0x8f8` (`FUN_1800bdec0`),
  `+0xa00++`, broadcast em `+0x970`; se já houve erro →
  `"Pipeline already errored out. Dropping video packet."`.
- **O pop ("Process Next frame", `FUN_1801286a0`) —
  RESOLVIDO:** tira o quadro via `FUN_1801322e0(queueMgr,
  300, &desc)` (timeout 300 ms); queue manager nulo → 0x22
  (34); node manager nulo → `"Error running node graph"`,
  0x10 (16); roda o grafo via `FUN_180144520` (itera a
  árvore ordenada em `manager+0xf8`, busca cada nó na hash
  map por id e chama `FUN_1801478c0`; falha → `"Could not
  process node graphs"` + `FUN_18013f3f0` + status).
  **Medidor de latência com o código exato:** ring buffer de
  doubles (`+0x218`/`+0x220`, soma em `+0x238`), média /
  nº de amostras, fps via `FUN_180122200` (razão num/den em
  `+0x198`/`+0x19c`), orçamento = `1000.0/fps`, **limiar =
  orçamento × 1.1** (o double `1.1` em `0x180245be0`); se a
  média passa e já passou > 60 s desde a última notificação **(C94 (40): ERRADO — > 120 s)**
  (`+0x248`), chama o callback em `+0x240` com o **evento
  25** (`"video-effects-quality-drop-lowend-GPU"`, 37 chars)
  e loga `"Sending high effect latency notification (VIDEO,
  event 25) | average frame latency = X ms exceeds threshold
  Y ms (frame budget Z ms + 10%) | fps = W, window = N
  frames, frame = M"`. Fila vazia → log `"The frame queue is
  empty."` **1 vez a cada 100** (contadores `DAT_1802c48f4`/
  `DAT_1802c48f8`). O dequeue (`FUN_1801322e0`) tem
  **pacing**: espera até 95% do intervalo do quadro
  (`(1000/fps − (1000/fps)×0,05) × 1.000.000 ns`, a constante
  `0.05` em `0x180247000`), **limitada a 50 ms** (log `"Queue
  pop pacing wait clamped | requestedMs=X clampedMs=50
  frameRate=Y"` 1 vez a cada 300); se a geração da fila
  (`+0x76`) muda durante a espera → `"Queue pop interrupted
  by queue reset during pacing"` + retorno 5; **detecção de
  fora de ordem** (`"Out of order frame detected in
  QueueManager - Popped frame = X, Previously popped frame =
  Y"`); falha na cópia da imagem → `"Copy camera image
  failed | NvCV_Status=X ..."` 1 vez a cada 300, retorno 20;
  timeout → 5; vazio sem espera → 3
  (`"RTXCameraErrorStatus=3"`).
- **Os 2 call sites do `FUN_180114280` — RESOLVIDO (os dois
  são do ÁUDIO):** `0x1801098e5` em `FUN_1801092a0` = a
  thread `Run()` do processador de áudio (loop enquanto
  `+0xd0 != 0`; dorme 10 ms em polling sem modelo; espera
  amostras no ring buffer em `+0xa0`; roda o modelo via
  `FUN_18010afa0` — falha → `"Audio Model Run is failing.
  Status: X"` 1 vez a cada 100 + passthrough; passthrough →
  `"Running in Passthrough mode"` 1 vez a cada 1000;
  profiling `"Audio-Buffer-Mic-Local"` (22 chars) se
  `+0x2c0 == 0` ou `"Audio-Buffer-Speaker-Local"` (26 chars)
  se `== 1`; relatório de estatísticas a cada ≥1500 ms via
  `FUN_180107f30`; log final `"Processing time X secs for Y
  secs audio (Z secs processing time per sec of audio) for
  model : <nome> on <mic|spkr> pipeline <...>"` + `"Run()
  thread Ended"`; lançada por `FUN_180110ce0`, que loga
  `"Setting best GPU index = ..."` e `"Function pointers
  already fetched."`). `0x18010b88e` em `FUN_18010b840` = o
  processador de um quadro de áudio (confere
  amostras/canais do modelo, senão −42; modelo ausente →
  `FUN_180113440` + passthrough `FUN_180108910`; saída
  interrompida → `"Audio local processor output was
  interrupted. Returning passthrough audio."`). Chamadores do
  `10b840`: `FUN_1800785d0` (`"DrainNvAfx: PushAudioFrame
  failed: "`) e `FUN_180078f80` (`"[CRMAIN] Audio effect
  failed."`, 2 chamadas). **O temporizador de ociosidade de
  30 s é reiniciado por cada quadro de vídeo, cada quadro de
  áudio e cada reconciliação** (4 call sites no total).
- **Frame-gen — RESOLVIDO:** `nó+0xe8` = **`fgxModelType`**
  (e `nó+0xe4` = `fgxMultiplier`): o case 20 do `123c50`
  escreve `+0xe4` de bloco+0x2b8 e `+0xe8` de bloco+0x2bc
  (os mesmos offsets que o `39f20` escreve); o `152f70`
  limita multiplier a [2,4] (`pipeline+0x10c`) e modelType a
  >2 → 1 (`pipeline+0x110`), com 8 parâmetros no total
  (largura/altura → `+0x114`/`+0x118`, mais 3 campos do
  descritor de superfície → `+0x11c`/`+0x120`/`+0x124`;
  defaults lazy 0, 0, 7, 1, 0). `FUN_18014dd90` = a sonda de
  disponibilidade do frame-gen, **cacheada (só roda uma vez
  por processo**, double-checked locking em `DAT_1802c49a0`/
  `DAT_1802c49f0`, via `FUN_18011dce0("VideoFrameGeneration",
  ...)`; sucesso → `"Frame generation availability probe
  succeeded | elapsedMs=X"`; falha → `"... probe failed with
  NvCV status X"`); se ela falha, o `123c50` rejeita a
  combinação inteira (retorno 2) antes de mudar o modo de
  saída.
- **Mapas do `d4550` — PARCIALMENTE RESOLVIDO:** o mapa
  `+0x148`/`+0x160` é o mapa de efeitos de entrada, chave =
  id (numeração JSON), nós `{próximo @+0x00, ? @+0x08, id
  @+0x10, payload @+0x18}`; o construtor `FUN_1800be390`
  inicializa os 7 mapas vazios; `FUN_1800cc710` opera o
  `+0xa20` e `FUN_1800ccc40` o `+0xa48`. Chaves dos outros
  mapas seguem sem identificação. **CORREÇÃO da 24 (§10.43):
  não são 7 mapas — é 1 mapa (`+0x148`/`+0x160`) + 6 rings;
  o `cc710`/`ccc40` operam rings (encodeAudioPCM/
  encodeVideo), não mapas.**
  **CORREÇÃO da 23 (§10.42): `+0xa20` e `+0xa48` NÃO são
  mapas e não têm chaves** — são ring buffers circulares de
  pacotes com timestamp (áudio PCM e vídeo codificado), com
  o mesmo layout do ring `+0x8f8`; `cc710`/`ccc40` são as
  threads `encodeAudioPCM`/`encodeVideo` do processador de
  arquivo offline. Restam 3 mapas sem chave identificada
  (`+0x268`, `+0x730`, `+0x830`). **CORREÇÃO da 24
  (§10.43): os 3 também NÃO são mapas — são rings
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

### 10.42 Vigésima terceira rodada — o processador de nó, o strip down, os rings de pacotes, o descritor do frame-gen, o id 7, o default 12, o reconcile e o commit (rodada 23)

- **Processador de nó — RESOLVIDO:** `FUN_1801478c0` =
  "processar um nó do grafo" (1.708 bytes), o que o
  `144520` chama uma vez por nó — **é aqui que o nó 7 dos
  olhos executa**. Copia o vetor de sub-nós (`nó+0x08`/
  `+0x10`) para a pilha e itera a cópia; se o nó é o nó de
  pós-processo (`*(manager+0xb0)`), valida que o vetor de
  bindings (`nó+0xa8`/`+0xb0`, 24 bytes cada) tem o mesmo
  nº de elementos que o de sub-nós, senão erro −1 com
  `"Post-process graph binding count does not match node
  count"` (`0x180248088`). Por sub-nó: se pós-processo →
  `147700(nó, índice, quadro, superfícieEncadeada)` (o 4º
  argumento é 0 no 1º sub-nó e depois o `+0x58` do
  anterior); se não é pós-processo e índice 0 e quadro != 0
  e (`+0x13`==0 ou `+0x50`==0) → `+0x50 = quadro`; se o
  byte `+0x11`==0 pula o sub-nó; senão chama a **virtual no
  slot 6 da vtable (`*(subNó+0x30)`)** — é aí que o efeito
  roda (nó 7 = GazeWarp) — depois `13cdf0(subNó)`; erro →
  log `"[NM] Post-process graph node failed: selector=
  <subNó+0x08> err=<código>"`. Layout do sub-nó: `+0x00`
  vtable, `+0x08` selector, `+0x11` flag ativo, `+0x13` flag
  "quadro já setado", `+0x50` superfície de entrada,
  `+0x58` superfície de saída encadeada. Call sites:
  `0x1801446a4` (em `144520`) e `0x180144ac7` (em `144a90`).
  **Não existe `147d60` como função separada** — os
  endereços `147d60`/`1479a0`/`147c60` estão DENTRO do
  `1478c0` (pdata).
- **Bindings do pós-processo — RESOLVIDO:** `FUN_180147700`
  = ligar os bindings (`(nó, índice, quadro,
  superfícieEncadeada)`; único call site: `0x180147cee`).
  Guardas → erro −12; binding de 24 bytes `{fonte @+0x00,
  ? @+0x08, flag @+0x10}`; exige `*(binding+0x08)!=0` e
  `*(*(binding+0x08)+0x20)!=0`, senão −6. Flag `+0x10`==0
  → só liga `subNó+0x50` à fonte (ou ao quadro, se índice
  0, ou à superfície encadeada). Flag!=0 e encadeada!=0 e
  fonte!=0 → `subNó+0x50 = fonte` +
  `FUN_18011d9d0(encadeada, fonte, 1.0f, *nó, 0)` (o mesmo
  conversor de imagem do push/pop da fila; float 1.0f em
  `0x180232038`).
- **Segundo chamador + commit — RESOLVIDO:** `FUN_180144a90`
  (310 bytes) = o segundo chamador do `1478c0`; sem call
  site direto no DLL (alcançado por ponteiro/vtable ou de
  fora). Se o nó de pós-processo é NULL, o vetor está vazio
  ou `param_2==0` → retorno −2; senão `1478c0`; se volta 0,
  lê `*(int)(nó+0xf0)` (o modo): 0 → retorno 0; !=1 →
  retorno −1; 1 → `FUN_180134830(&DAT_1802c4620,
  **(manager+0xb0), *(nó+0xf8), *(nó+0x100), *(nó+0x108),
  nó+0x110)` (o commit). `FUN_180134830` = o commit do
  pós-processo: portões — `*(handle+0x1d0)!=0` e os três
  superfícies (`+0xf8`/`+0x100`/`+0x108`) não-NULL com
  `+0x20 != 0` (o teste de "resolvível"), senão retorno
  `0xffffffff`; se o vetor de bindings (`nó+0x110`, 24
  bytes cada) tem < 256 elementos: vazio →
  `FUN_1801562f0(param_3, param_4, &res, param_5, param_2)`;
  não-vazio → `FUN_180155db0(param_3, param_4)`; >= 256 →
  `0xffffffff`.
- **Strip down pipeline — RESOLVIDO:** `FUN_1800d6080`
  (193 bytes) = "strip down pipeline": põe
  `*(sessão+0xb18)=1` sob LOCK (o assembly mostra `xchg`)
  e dá `_Cnd_broadcast` em **14 condvars** (`+0x1d0`,
  `+0x218`, `+0x2d8`, `+0x320`, `+0x438`, `+0x6c0`,
  `+0x7a0`, `+0x7e8`, `+0x8a8`, `+0x970`, `+0x9b8`,
  `+0xac0`, `+0x540`, `+0x5f8`). Não registra o −9112 (isso
  é o chamador `d4380`); tem outros 6 call sites (`bdd42`,
  `bf0a2`, `c0509`, `c05d9`, `c4e99`, `d4527`, `d5bef`).
- **Push no ring — RESOLVIDO (com CORREÇÃO à 22):**
  `FUN_1800bdec0` (175 bytes) = o push no ring de pacotes
  ao vivo (`+0x8f8`): **NÃO é um `push_back` de vetor — é o
  push de um ring buffer circular de strings, com CÓPIA do
  pacote** (`c4f60` + `memmove`), grow por `c62f0` e pop por
  `d2a40`. Layout do ring (o mesmo nas 3 filas): `+0x00`?,
  `+0x08` array de slots, `+0x10` capacidade, `+0x18`
  cursor, `+0x20` contagem; push em
  `(contagem+cursor)&(capacidade−1)`; pop em
  `cursor&(capacidade−1)`. Ajudantes (2ª run): `c62f0`/
  `c6110` = o grow do ring (dobra a capacidade, mínimo 8,
  realoca com rotação; constantes de overflow diferentes);
  `d2a40` = o pop; `c4f60` = a reserva da string do slot.
- **Threads de encode — RESOLVIDO (com CORREÇÃO à 22):**
  `FUN_1800cc710` (1.327 bytes) = `encodeAudioPCM` (thread
  `[MDFLIO]`) e `FUN_1800ccc40` (9.959 bytes) = `encodeVideo`
  — **NÃO são operadoras de mapa: `+0xa20` e `+0xa48` são
  ring buffers de pacotes com timestamp** (nós de 0x30
  bytes `{string dados, start100ns, duration100ns, int 0,
  byte 1}` no áudio; `{string dados, timestamp100ns,
  duration100ns, int flags (1 vídeo / 0 áudio), byte
  isKeyframe}` no vídeo — o push é `d38c0`, 210 bytes, com
  MOVE dos 6 campos). `encodeAudioPCM`: espera no condvar
  `+0x438`, força 48000 Hz se `*(+0x150)!=0` e
  `*(+0x48)!=0`, tira chunks do ring de entrada
  (`+0x838`/`+0x840`/`+0x848`, contagem `+0x850`),
  duração = `((fim−início)/(canais*2))*10.000.000/taxa`
  (100ns); formato incompleto → log
  `"[MDFLIO]encodeAudioPCM: decoded audio format is
  incomplete: <canais>ch @ <taxa>"` e retorno −9110.
  `encodeVideo`: codec por `*(sessão+0x40)` — 0→H264, 1→
  HEVC, 2→AV1 (GUIDs confirmados contra o `nvEncodeAPI.h`
  público: H264 `{6BC82762-4E63-4CA4-AA85-1E50F321F6BF}`,
  HEVC `{790CDC88-4522-4D7B-9425-BDA9975F7603}`, AV1
  `{0A352289-0AA7-4759-862D-5D15CD16D254}`, preset P4
  `{90A7B826-DF06-4862-B9D2-CD6D73A08681}`); `cuInit`/
  `cuDeviceGet`/`cuCtxCreate` com logs de falha; espera
  dimensões do demux (`+0x148`/`+0x14c` — sem dimensões →
  `"encodeVideo: missing video dimensions from demux"`,
  −9110); rotação (`*(+0x4b4)!=0`, scratch
  `largura×altura×4`, ângulo `360 − *(+0x4a0)`); publica o
  sequence header (AV1: parser de OBU com varint LEB128);
  tira quadros BGRA do ring `+0x8f8` (tamanho tem que ser
  `largura×altura×4`, senão `"encodeVideo: BGRA frame size
  mismatch"` → −9110); codifica via virtual
  `(*encoder+0x10)` com timestamp `duraçãoQuadro × índice`
  (default 333333 = 30 fps); insere pacotes no ring
  `+0xa48` via `d38c0`.
- **Descritor do frame-gen — RESOLVIDO (os campos) e
  PARCIAL (o preenchedor):** o descritor é um **`NvCVImage`**:
  `[0]`=width, `[1]`=height, `[2]`=pitch (não lido),
  `[3]`=`+0x0c`=**pixelFormat** (default lazy **7 =
  NVCV_BGRA**), `[4]`=`+0x10`=**componentType** (default
  lazy **1 = NVCV_U8**), byte `+0x17`=**`planar`** (o 4º
  byte do grupo `{pixelBytes @+0x14, componentBytes
  @+0x15, numComponents @+0x16, planar @+0x17, gpuMem
  @+0x18, colorspace @+0x19, reserved @+0x1a–0x1b}`;
  **CORREÇÃO (rodada 26, §3.3):** a 25 lia `+0x17` como
  `reserved` e o grupo como `{componentLayout,
  colorSpace, memSpace, reserved}` — o header público
  `nvCVImage.h` mostra que `+0x17` é o `planar`
  (layout) e o `reserved` de verdade é `+0x1a`–`+0x1b`;
  default lazy 0; o motivo de passá-lo como 8º
  parâmetro do `152f70` não está no executável). Portão "resolvível":
  `*(desc+0x20)!=0` (`deletePtr`) E width!=0, senão log
  `"Frame-gen input surface not resolvable at enable; first
  frame will load"` (`0x1802457f0`) + defaults lazy (0, 0,
  7, 1, 0). `FUN_180125b70` = o acessor thread-safe do
  handle global `&DAT_1802c4620` (init única via
  `_Init_thread_header` + `133b20` + `atexit`);
  `FUN_180125b10` = o seletor: retorna `handle+0x38`, ou
  `handle+0xb8` se o node manager existe E `146e10()`
  passa. `FUN_180125970` = o eager load: guardas
  (`+0xe1!=0`, `+0x175==0`, `+0xf8==0`), seleciona o
  descritor (o mesmo teste), testa a resolubilidade, cria o
  pipeline em `+0xf8` (`1210a0` + `11e870`), lê os 5 campos
  (ou os defaults) e chama `152f70(pipeline, multiplier
  +0xe4, modelType +0xe8, width, height, pixelFormat,
  componentType, reserved)` — os 4 últimos na pilha, o que
  confirma a estrutura de 8 parâmetros. `FUN_18012d360` =
  "FG Start Streaming" (o loop de streaming do frame-gen):
  `215ae0` (HPCtx), pop da fila `+0x3b8` via `1286a0`,
  catch-up do fundo (`"BG pull stalled:
  current_bg_idx_pull_=... target=... last_status=...;
  abandoning catch-up for this FG frame"`),
  `134470`/`1389b0` no handle; se o pop vem vazio → o
  descritor em `handle+0x78`; senão trava `DAT_1802c4800`
  e chama `125670(fila, &DAT_1802c4658)` — e
  `DAT_1802c4658 = handle+0x38` — depois `129cf0`,
  `125bf0` + `134a10` ("post-process-transfer") ou erro
  "post-process-execute" via `12ae30`; entrega o quadro
  pelo callback `+0x128` (ponteiro, `altura×largura×4`,
  timestamp) ou, no caminho do frame-gen, `125b10` +
  `125690(fila, descritor, timestamp, fps_num)`.
  **O handle guarda QUATRO descritores `NvCVImage`
  espaçados de 0x40: `+0x38` (entrada), `+0x78`,
  `+0xb8` (entrada alternativa), `+0xf8` (saída do
  pós-processo).** `FUN_180125670` = o executor do
  pós-processo por quadro (`1478c0` + `134830`, o mesmo
  par do `144a90`) — **NÃO é o preenchedor do descritor**
  (o `param_2` só é testado contra NULL); o preenchedor
  continua sem observação direta (candidatos: `125bf0`,
  `125690`, `134a10`). `FUN_180121fd0` = "reset frame-gen
  pipeline for new output dimensions" (destrói o pipeline
  `+0xf8` e o interpolador `+0xf0`, loga, e re-roda o eager
  load `125970`).
- **Id 7 — RESOLVIDO (o mecanismo):** os cases 6 e 7 do
  `123c50` são byte a byte idênticos, só muda a chave
  (6→nó 6, 7→nó 5) e o slot de saída; o tradutor não trata o
  7 de forma especial — só o renomeia para o nó 5. Não há
  case 7 no `39f20`, nem nome no `2a840` (`"CamEffect7"`),
  nem outra referência ao 7 no DLL — o motivo não está no
  executável. **O default do `126460`:** se o frame-gen
  está ligado (`*(+0xe1)!=0`) E `*(+0x70)==0`, procura a
  chave 5 no mapa de entrada; se NÃO achou → insere na
  tabela de presets (`+0x60`) via `1209d0` um bloco default
  com a **chave 12** (template no-effect, floats −1.0f,
  cauda `{21, 0.5f, 0, 2, 1}`, `enabled` (`+0x08`)=0,
  multiplier 2, modelType 1). O nó 12 está na 1ª categoria
  do dispatch (bitmask `0x810d2`) e o `126460` é o ÚNICO
  produtor dele; o que ele faz ao rodar não está no
  executável.
- **Reconcile — RESOLVIDO:** `FUN_180128fb0` =
  "EffectCombinationUpdate" (o reconcile completo): limpa
  a tabela de slots `+0x130` (`7d0c0`), a preenche a partir
  do vetor que o chamador passa (`76000`), e chama o
  dispatch como `126460(param_1, 0)`; vetor vazio →
  `134290` + `125550` + `122eb0` (teardown); sucesso →
  `125970` (eager load). `FUN_180129510` = "Setting effect
  parameters" (o caminho rápido, de retenção): atualiza os
  parâmetros dos slots NO LUGAR (`11fce0` + cópia para
  `*slot+0x18`), re-roda o tradutor (`123c50`), re-liga os
  presets (`1285a0` + `120220` na tabela `+0x60`), verifica
  cada preset no node manager (`144bf0`) e chama
  `14c1b0` ("set node parameters"); qualquer guarda
  estrutural falha → log `"NodeGraphRetention | update
  params requires full reconcile | reason=
  basic-not-initialized | null-node-manager |
  missing-preset | parameter-update-failed"` e retorno 2
  (o reconcile completo assume). `FUN_180122460` =
  "Resolution retarget": rejeita W/H zero (retorno 0x14),
  dá join na thread trabalhadora (guarda contra deadlock
  via `GetCurrentThreadId`), aplica a nova resolução
  (`121d30`), copia o bloco de resolução `+0x188..0x1b4`,
  `*(+0x230) = (longlong)(fps × 5.0)` (o 5.0 é o double em
  `0x180245be8`; o propósito do ×5.0 não está estabelecido),
  faz o check do VSR (chave 5 no mapa de entrada + a
  superfície do handle em `+0xb8`/`+0xd8`) e decide:
  retarget completo (`133300` queue retarget +
  `137c10` compositor retarget + `126460(param_1, 1)`) ou
  só metadados (log `"ResolutionRetarget | metadata-only
  output update | ..."`). **Os 3 modos do `126460` com as
  strings exatas** (log `"NodeGraphRetention | reconcile
  done | mode=<modo> ..."`): `"fresh"` (`param_2==0`, sem
  estado incremental), `"incremental"` (`param_2==0`, com
  estado) e `"resolution-retarget"` (`param_2!=0`) — o que
  confirma a rodada 6; o dispatch lê a tabela de slots
  `+0x130` pelas chaves 5, 3 e 15 (`121000`/`128380`) para
  escolher o construtor de grafo (`146450` fresh,
  `149230` incremental, `14b770` retarget).
- **Entradas ao vivo e offline — RESOLVIDO:**
  `FUN_18012f330` = `SetEffectCombinations` (o ponto de
  entrada ao vivo): sonda o frame-gen (`14dd90`) se o id
  20 está habilitado (falha → `"Frame generation
  unavailable; rejecting setEffectCombinations before
  stream/cache update"`, `0xffffe2b2`); gerencia o ciclo de
  vida da thread trabalhadora (`16610`); chama o reconcile
  (`128fb0`) no `d4550` embutido em `+0x3b8` da sessão; e
  cria o objeto do **timer de ociosidade de 30 s** (0xd0
  bytes, callback `12e570`, timeout 30000 ms, thread
  `16820`) e chama `114280` (o reset do timer — o mesmo
  da rodada 22). `FUN_180130100` = o despachante "reter ou
  reconciliar": tenta o rápido (`129510` no `+0x3b8`); se o
  processador está parado (`reason=processor-idle`) ou o
  rápido falha (`reason=parameter-update-failed`) → o
  `12f330` (reconcile completo). `FUN_180033a40` =
  **`InitLocalProcessorOffline` — nome CONFIRMADO pelos
  próprios logs** (a minuta da 23 dizia que não estava
  confirmado): vídeo → `7e120` (init do processador de
  vídeo, que RECEBE o vetor de efeitos); áudio → `7d390`;
  pipeline → `739f0` (StartPipeline); logs `"Offline mode
  init time: <X>ms (videoInit=<Y>ms audioInit=<Z>ms
  startPipeline=<W>ms)"` e `"pipeline started; wall-clock
  since ProcessMediaFile entry=<X>ms"`. `FUN_18007e120` =
  `initVideoProcessorOffline`: insere `{id, bloco}` na
  tabela em `param_2+0x28` (um config construído pelo
  `20e70`), trata o bloco id 2 (background replace) via o
  callback em `+0x3c0`, e chama `115520`
  (`setEffectCombinations`). `FUN_18007d390` =
  `initAudioProcessorOffline`: força 48000 Hz, cria o
  processador de áudio (`764b0` + `110ce0`), `114420`
  ("L") e, se canais > 1, `78990` (o build do "R") — o
  áudio offline é estéreo como dois monos. `FUN_18012b5b0`
  = `BackgroundSourceSwap` (a troca da fonte de fundo ao
  vivo): insere o default no-effect com a **chave 2** na
  tabela `+0xa8` (o stream de fundo), chama o retarget
  (`122460`) no objeto em `+0x618` (o "background
  producer" — o `d4550` embutido em `+0x618`), empurra o
  quadro via `122370` e o processa de forma síncrona na
  1ª vez (`"BackgroundSourceSwap | committed first frame |
  generation=... media=image|video dimensions=..."`).
  `FUN_180122eb0` = "stop processing and clear" (o desmonte
  completo, na ordem inversa do init — thread, processador
  local `+0x50`, node manager `+0x58`, pipeline `+0xf8`,
  interpolador `+0xf0`, HPCtx); `FUN_180125550` = limpar o
  cache de estado do node manager (`+0x1d8`/`+0x1e0`).
- **Mapa de entrada `+0x148` — SEM PRODUTOR após 5 runs do
  Ghidra nesta rodada:** todos os caminhos observados operam
  com o VETOR de blocos e com a tabela de slots `+0x130`
  (ou a tabela `param_2+0x28` do config offline) — nenhum
  escreve no `+0x148`. Próximos alvos: `20e70`, `1154a0`,
  `115520`, `76430`, `77b30` — ou a hipótese de que o
  `+0x148` é preenchido dentro do processador de vídeo, não
  no `d4550`.
- **Layout do `d4550` (ampliado):** `+0x10c` = input W,
  `+0x110` = input H, `+0x114` = fps_num, `+0x118` =
  fps_den, `+0x11c` = output W, `+0x120` = output H;
  `+0x130` = tabela de slots; `+0x138` = mapa de entrada
  (buckets `+0x148`, máscara `+0x160`); `+0x188..0x1b4` =
  bloco de resolução (10 ints); `+0x230` = fps×5.0;
  `+0x3b8` = o `d4550` na sessão ao vivo; `+0x618` = o
  "background producer". **CORREÇÃO à 22 (§3.5.1): o call
  site `0x18012bb32` do `122460` NÃO está dentro do
  `PushVideoFrame` (`12b070`)** — está dentro do `12b5b0`,
  que o `12b070` chama em `0x18012b233`/`0x18012b406`.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 24:** a vtable do sub-nó (`subNó+0x30`,
  onde o GazeWarp executa por quadro); `FUN_1801562f0`/
  `FUN_180155db0` (os destinos do commit); `FUN_180146e10`
  (o check global do descritor); `FUN_180125bf0`/
  `FUN_180125690`/`FUN_180134a10` (candidatos a escrever o
  descritor); quem preenche o mapa `+0x148`/`+0x160`
  (`20e70`, `1154a0`, `115520`, `76430`, `77b30`); os 3
  mapas restantes (`+0x268`, `+0x730`, `+0x830`); o papel
  fino do nó interno 12; o 4º argumento do `1209d0`; quem
  chama o `144a90`. OTA offline só com decisão do Tonny.

### 10.43 Vigésima quarta rodada — os destinos do commit, o check global, o despachante-mestre, o construtor fresh, o inicializador de nó, o finalizador, o inicializador de sub-nó e a vtable do sub-nó (rodada 24)

- **Destinos do commit — RESOLVIDOS:** `FUN_1801562f0`
  (184 bytes) = commit de bindings vazio = cópia direta de
  imagem; `FUN_180155db0` (333 bytes) = commit de bindings
  não-vazio. Portões de formato (senão −9): `componentType`
  == 1 (U8) nos dois descritores, **`numComponents
  (+0x16)` == 3 no 1º e 3-ou-4 no 4º**, W/H iguais,
  **`pixelBytes (+0x14)` == 1**, **`gpuMem (+0x18)` ==
  1 (GPU)**, **`planar (+0x17)` == 0 (chunky)**.
  **CORREÇÃO (rodada 26, §3.3):** a 24 lia `+0x16` como
  "memSpace", `+0x14` como "componentLayout" e `+0x17`
  como "reserved" — o header público `nvCVImage.h` mostra
  que `+0x16` é `numComponents`, `+0x14` é `pixelBytes`,
  `+0x17` é `planar` e `+0x18` é `gpuMem`. O `155db0` varre
  os bindings a partir de `param_6+8` (stride 0x18); no
  PRIMEIRO que passa nos portões, copia via `1573d0` (se
  `*param_6==2`) ou `157230` (se `*param_6==7`); nenhum
  passa → −7. Revela: a struct em `nó+0x110` é `{modo
  @+0x00 (2 ou 7), bindings @+0x08...}` — NÃO é o vetor
  `{begin,end,cap}` de `nó+0xa8`/`+0xb0`. O significado dos
  modos 2 e 7 não está no executável.
- **Check global — RESOLVIDO:** `FUN_180146e10` (28 bytes,
  sem entrada no pdata) retorna 1 sse o nó de
  pós-processo (`manager+0xb0`) existe E seu vetor de
  sub-nós não está vazio. É o check que escolhe
  `handle+0x38` vs `handle+0xb8`. Call sites: `1259d9`,
  `125b2e`, `12842d`. Invólucro `128420` (36 bytes), único
  call site `12d6b0` no `12d360`.
- **Despachante-mestre do commit — RESOLVIDO:**
  `FUN_180134470` (946 bytes), chamado pelo `12d360` em
  `12d6db` como `134470(&DAT_1802c4620, popVazio)`.
  Portões: `+0x1d0==0` → retorno 2; `+0x1d8!=0` → retorno
  0. Flags do handle em `+0x18` (bits 1, 2, 4). Vetor de
  bindings em `handle+0x1b0`/`+0x1b8` (24 bytes cada).
  Procura o 1º binding com modo 2 ou 7 E flag `+0x10!=0`.
  Destinos: `155770`, `155db0`, `155a00`, `1562f0`,
  `1560e0` (este sob o mutex `+0x280`), mais conversões
  diretas via `11d9d0` (fallback `+0x38`→`+0x78`).
  Erro → retorno `0x22` (34) com log `" | NvCV_Status=" +
  NvCV_GetErrorStringFromCode`.
- **Verificador de igualdade — RESOLVIDO:**
  `FUN_180146e30` (1.166 bytes), único call site `127a4b`
  no `126460`. Retorna 1 sse o nó atual é idêntico ao
  estado salvo (`d4550+0x1d0`, fotografado pelo `13fc00`):
  nó existe, `*(nó+0xa0)!=0`, `*(nó+0x128)!=0`, cópia do
  descritor em `nó+0x12c..+0x144` bate, contagens de
  sub-nós/bindings/`+0xc0` batem, modo `+0xf0` e
  superfícies `+0xf8`/`+0x100`/`+0x108` batem, bindings
  batem um a um (24 bytes), seletores via `13cad0`.
  Decide incremental (`149230`) vs fresh (`146450`).
  Layout do nó ganha: `+0xa0` (ponteiro), `+0xc0` (vetor
  de ints, um por sub-nó), `+0x128` (byte flag),
  `+0x12c..+0x144` (cópia salva do descritor de entrada).
- **Candidatos ao descritor — RESOLVIDOS (nenhum escreve):**
  `125bf0` (18 bytes) retorna o 1º qword do nó de
  pós-processo (um objeto de contexto); `125690` (731
  bytes) é o despachante por quadro do frame-gen (modo
  pipeline via `153020`, senão modo interpolador com o
  objeto `NvMaxineFrameGeneration`, 0x2d8 bytes,
  construtor `121610`, byte `+0x175` = seletor
  pipeline/interpolador); `134a10` (68 bytes) é o
  "post-process-transfer" (`11d9d0(handle+0xb8,
  handle+0xf8, 1.0f, param_2, 0)` + `19e4f0(param_2)`).
  **CORREÇÃO da 24 (§10.43): o retorno do `125bf0` NÃO é
  descartado** — o `12d360` o passa como 2º argumento ao
  `134a10`. O preenchedor dos campos do descritor
  `handle+0x38` continua aberto (candidatos: `11d600`/
  `11d8e0`, `153020`/`151410`).
- **Quem chama o `144a90` — RESOLVIDO:** única referência
  no DLL inteiro é o `jne 0x180144a90` em `0x18012567c`,
  dentro do `125670`. O `125670` real tem só 22 bytes
  (guarda + tail-jump para o `144a90`). **CORREÇÃO da 24
  (§10.43): o descompilado do `125670` na 23 fundiu o
  corpo do `144a90` (o Ghidra seguiu o tail-jump); o
  `125670` não contém esse corpo.** Cadeia: `12d360` →
  `125670` → tail-jump `144a90` → `1478c0` → modo `+0xf0`
  → `134830`.
- **Construtor fresh — RESOLVIDO:** `FUN_180146450`
  (2.482 bytes), sobre o node manager: (1) `14c1b0` (falha
  → `"Failed to initialize Node Manager - Could not set
  some parameters"`); (2) por nó da lista `+0xc0`,
  `1453e0` (falha → `"Could not initialize node graphs"`);
  (3) se há nó de pós-processo (`+0xb0`), `1453e0` nele
  (falha → `"Could not initialize post-processing node
  graph"`); (4) `14d110`. A escolha do construtor no
  dispatch (`126460`, `0x180127e9b–0x180127ec7`): byte
  `[rsp+0x35]!=0` → `14b770` (retarget); senão, estado
  incremental presente → `149230`; senão → `146450`.
- **Inicializador de nó — RESOLVIDO:** `FUN_1801453e0`
  (4.198 bytes). Caminho pós-processo: copia o vetor de
  sub-nós, valida bindings == sub-nós (senão −1 +
  `"Post-process graph binding count does not match node
  count"`), `1444e0`, por sub-nó/binding exige superfícies
  resolvíveis (`+0x20!=0`, senão −6 + `"Post-process graph
  binding is invalid while initializing"`), põe
  `subNó+0x11=1`, `+0x13=0`, `+0x50` = fonte, `+0x58` =
  2ª superfície do binding, e inicializa cada sub-nó uma
  vez via `144d80` sob o mutex `DAT_1802c4990` (guarda em
  `nó+0xd8`). Caminho nó comum: copia o vetor, se >1
  sub-nó inicializa o buffer temporário via `11d440`
  (falha → `"Error initializing node graph temporary
  buffer"`), encadeia `subNó[i].+0x50 = subNó[i−1].+0x58`
  (o 1º recebe 0; o último `+0x58 = nó+0xa0`, os demais
  `+0x58 = nó+0x20`), inicializa cada um via `144d80`.
  **O `1453e0` NÃO cria sub-nós** — só fia e inicializa os
  já existentes.
- **Finalizador — RESOLVIDO:** `FUN_18014d110` (3.194
  bytes). (1) `13c9c0` em cada sub-nó; (2) procura o
  sub-nó `"NvMaxine_NPP_RESIZE"` (→ `local_170`); (3) a
  **tabela id→nome dos nós internos**: `{6, "Denoising"}`,
  `{12, "Transfer"}`, `{7, "GazeRedirection"}`, `{1,
  "NvMaxine_FACE_TRACK"}`, `{19,
  "NvMaxine_EFFECT_STUDIO_RELIGHTING"}`, `{0,
  "GreenScreen"}`, `{2, "NvMaxine_NPP_BLUR"}`; (4) monta
  a lista ordenada de sub-nós nessa ordem; (5) fia a
  execução com casos especiais: GazeRedirection ligado ao
  FaceTrack/Denoise via `14cad0`; máscara AIGS do
  GreenScreen entregue via virtuais do slot 11 (`+0x58`)
  e do slot 12 (`+0x60`); GreenScreen com resizer liga/
  desliga o resizer (`+0x11`) conforme há facetrack.
  **A ordem dos efeitos vive aqui, chaveada por strings
  de seletor, não por ids.**
- **Nó interno 12 — RESOLVIDO (nome e posição):** é o
  `"Transfer"` (2º na ordem de fiação) — transferência de
  superfície entre estágios. O template default com
  `enabled = 0` é um pass-through inerte, por isso seguro.
  O corpo por quadro não está no executável.
- **Inicializador de sub-nó — RESOLVIDO:**
  `FUN_180144d80` (1.623 bytes), `(manager, subNó, nó)`
  — os dois call sites do `1453e0` passam o nó em `r8`
  (sempre 3 args). Chama a virtual do **slot 2**
  (`*subNó+0x10`) = `initialize(subNó, nó,
  caminhoDoModelo)`, com o caminho escolhido pelo
  seletor: FaceTrack/FaceBoxDetection → `manager+0x539`;
  GreenScreen → `+0x22d` (+ `13c720`); GazeRedirection →
  **`+0x949`** (o caminho do modelo dos olhos);
  Denoising → `+0x845`; Relighting → `+0xf61` (+ `13c720`
  2×); Vignette → `+0x539`; VideoSuperRes → `+0x949`;
  outros (incl. `"Transfer"`) → string vazia; se
  `manager+0x128==0` → string vazia para todos. Sub-nó
  NULL → −12. O corpo (carregar o modelo) vive no efeito,
  fora do DLL.
- **Insert de descritores — RESOLVIDO (com CORREÇÃO):**
  `FUN_1801206f0` (725 bytes) é o `unordered_map::insert`
  para descritores de 20 bytes (FNV-1a; nó de 0x28 bytes
  `{link, prev, descritor[20]}`). **CORREÇÃO da 24
  (§10.43): o `1206f0` NÃO cria o nó** — ele insere num
  mapa LOCAL do dispatch, que depois vai ao factory
  `FUN_180135e30` (2.780 bytes, único call site `126a8d`)
  — alvo da 25.
- **Resets — RESOLVIDOS:** `FUN_1801444e0` (62 bytes) =
  reset do nó (redimensiona o array de flags `+0xd8` ao nº
  de sub-nós via `13fb40`); `FUN_18013c9c0` = reset do
  sub-nó (esvazia o vetor `+0x20`/`+0x28`, zera `+0x60`/
  `+0x68` e o short em `+0x12`, chama a virtual do **slot
  13** (`+0x68`) = reset/limpar).
- **Vtable do sub-nó, mapeada até aqui:** slot 2 (`+0x10`)
  = initialize; slot 6 (`+0x30`) = processar quadro;
  slot 11 (`+0x58`) = setar máscara AIGS; slot 12
  (`+0x60`) = setar flag 1; slot 13 (`+0x68`) = reset.
  Slots 0, 1, 3, 4, 5, 7, 8, 9, 10 sem nome. O corpo do
  slot 6 do nó 7 (o GazeWarp por quadro) vive no efeito
  Maxine, fora do DLL — o teto do que o executável
  mostra.
- **Os 4 "mapas" — CORREÇÃO da 24 (§10.43): NÃO são
  mapas, são rings.** `+0x260` = ring de pacotes de vídeo
  do demux (produtor `c92f0`: backpressure — espera no
  condvar `+0x320` enquanto `*(+0x280) > 0xf` — push
  `bda70`, sinaliza `+0x2d8`; consumidor `c8a80` lê os
  slots como `std::string`); `+0x648` = ring PCM;
  `+0x728` = ring de quadros decodificados; `+0x830` =
  ring PCM (os três já mapeados na 16). O padrão do
  destrutor não distingue mapa de ring — o uso é que
  decide.
- **4º argumento do `1209d0` — CORREÇÃO da 24 (§10.43):
  NÃO existe.** O `1209d0` (712 bytes) toma exatamente 3
  argumentos em registradores (tabela, saída, bloco de
  696 bytes); os dois `mov ... 0x20(%rsp)` da 23
  pertenciam a outras chamadas. Corpo: FNV-1a sobre os 4
  bytes da chave, máscara `tabela+0x30`, buckets em
  `tabela+0x18`; achou → escreve nó + 0; não achou →
  `malloc(0x2d0)`, copia 696 bytes para `nó+0x10`, rehash
  via `123750` se passou o load factor, liga na cadeia
  duplamente ligada, escreve nó + 1. 14 call sites.
- **Produtor do `+0x148` — continua SEM identificação:**
  os 5 candidatos (`20e70`, `1154a0`, `115520`, `76430`,
  `77b30`) não o tocam; o `76000` tem 5 call sites e
  nenhum no `+0x148`; os construtores de grafo operam no
  manager, não no `d4550`; nenhuma função do `d4550`
  passa `&mapa` a um insert; a varredura global do DLL
  não achou nenhum escritor com offset literal `+0x148`
  no `d4550` (só os 4 leitores: `122460`, `123c50`,
  `126460`, `129510`). Novo suspeito: o cluster `13b4a0`.
  (**REFUTADO na 25, §10.44: o `13b4a0` é o destrutor do
  `NvMaxineBlur`; o produtor do `+0x148` continua sem
  identificação.**)
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 25:** o factory `135e30` (2.780 bytes);
  os destinos do commit `155770`/`155a00`/`1560e0` e os
  kernels de cópia `19f460`/`157bf0`/`1578d0`/`1573d0`/
  `157230`; os construtores `149230`/`14b770` (+ `149c80`);
  o preenchedor do descritor `handle+0x38`; o produtor
  do `+0x148` (cluster `13b4a0`); o `13c720` e quem escreve
  os caminhos de modelo no manager; os slots restantes da
  vtable do sub-nó. OTA offline só com decisão do Tonny.

### 10.44 Vigésima quinta rodada — o inicializador de camadas de saída, os 3 destinos do commit, os construtores incremental/retarget, o frame-gen, o factory de efeitos, os slots do GazeWarp e o snapshot (rodada 25)

- **`135e30` NÃO é o factory — CORREÇÃO à 24 (§10.43 e
  §4 item 16 da 24):** é o inicializador das camadas de
  saída (2.780 bytes, `(manager, mapaDeDescritores)`,
  retorno 0/1/2). Portão: `manager+0x1d0 == 0` → log nível
  2, retorno 2. Percorre o mapa (nós de 0x28 bytes:
  `{link, prev, descritor[20], imagem*}`); o 3º int do
  descritor é o `NvMaxineLayerType`; se > 3 → erro
  `"NvMaxineLayerType must be less than
  NvMaxine_NUM_LAYERS"` (logo `NvMaxine_NUM_LAYERS` = 4),
  retorno 1. Senão, por tipo: `malloc(0x40)` +
  `NvCVImage_Alloc(img, manager+0x38, manager+0x3c,
  format=(tipo==0? 2: 5), type=1, chunky=0, memSpace=1,
  alignment=1)`; falha → `"Failed to initialize GPU memory
  for output layer "` + nº, retorno 2. Escreve a imagem em
  `nó+0x20` e marca o bit do tipo na bitmask em
  `manager+0x18`. Formatos 2 e 5 (e o 7 do `12b5b0`) são
  valores do enum `NvCVImage_PixelFormat` — **CONFIRMADO
  na rodada 26 (§3.3) no header público `nvCVImage.h`:
  2 = `NVCV_A`, 5 = `NVCV_BGR`, 7 = `NVCV_BGRA`** (a
  hipótese da 25 estava certa). **CORREÇÃO (rodada 26):
  o `memSpace=1` é `NVCV_GPU` (alias `NVCV_CUDA`), não
  `NVCV_CPU_PINNED` como a 25 hipotetizava** — os
  `#define`s são 0=`NVCV_CPU`, 1=`NVCV_GPU`, 2=
  `NVCV_CPU_PINNED`, 3=`NVCV_CUDA_ARRAY`; a mensagem
  "Failed to initialize GPU memory" estava certa.
- **`13b4a0` NÃO é o produtor do `+0x148` — hipótese da 24
  REFUTADA:** é o destrutor escalar do `NvMaxineBlur`
  (0x480 bytes): põe a vtable `NvMaxineBlur`, chama o slot
  5 (`15b450`, cleanup), põe a vtable `NvMaxineResize` no
  membro `+0x2c8` (o Blur TEM um Resize embutido), chama o
  dtor da base no membro e o `NvCVImage_Dealloc` ×6 em
  `+0x148`/`+0x188`/`+0x1c8`/`+0x208`/`+0x248`/`+0x288`.
  O `lea 0x148` era a 1ª imagem do Blur. O produtor do
  `+0x148` continua sem identificação.
- **Stubs `11d600`/`11d8e0`/`11d6f0`/`11d440` = a API
  `NvCVImage` por delay-load:** mesmo padrão (guarda de
  thread, `11c650()` = GetModuleHandle, `GetProcAddress`,
  cache, tail-call; −11 se não encontrada).
  `11d600` = `NvCVImage_Create`, `11d8e0` =
  `NvCVImage_Realloc`, `11d6f0` = `NvCVImage_Dealloc`,
  `11d440` = `NvCVImage_Alloc`. CUDA e `NvCVImage` NÃO
  estão nos imports estáticos (33 módulos, nenhum
  `nvcuda`/`cudart`) — resolvidos em runtime por
  `GetProcAddress` a partir do módulo carregado pelo
  `11c650`/`11c6c0`.
- **`13c720` = "setar parâmetro string do sub-nó por nome"
  — RESOLVIDO (69 bytes):** `138a00(subNó+0xf0, buf, nome)`
  busca o parâmetro na tabela em `subNó+0xf0`; se o valor
  atual difere, atribui via `007f00`. 3 call sites, todos
  no `144d80`. Os caminhos de modelo no manager são buffers
  char (C strings), não `std::string`. Quem os ESCREVE
  continua sem rastreio; o único outro leitor é a `8f610`
  (testa se o 1º byte de `manager+0x949` é zero — "o modelo
  dos olhos está configurado?", no código de
  configuração/UI).
- **RTTI revela as 13 classes `NvMaxine*` e as vtables
  completas (slots 0–14) — RESOLVIDO estruturalmente:**
  varredura de `.rdata` (218 classes):
  `NvMaxineNode` (base), `NvMaxineFrameGeneration`,
  `NvMaxineUpscaler`, `NvMaxineResize`, `NvMaxineBlur`,
  `NvMaxineFaceDetect`, `NvMaxineFaceTrack`,
  `NvMaxineTransfer`, `NvMaxineDenoising`,
  `NvMaxineGazeWarp` (os olhos, `GazeRedirection`),
  `NvMaxineVignette`, `NvMaxineStudioRelighting`,
  `NvMaxineSuperResolution`. O "sub-nó" da 24 É o objeto
  `NvMaxineNode`. Slot 0 = deleting dtor; slot 1 =
  pós-criação; slot 2 = initialize; slot 3/4 por classe;
  slot 5 = cleanup; slot 6 = processar quadro; slots 7 e 8
  SÓ o FaceTrack; slot 9 compartilhado `128680`; slot 10
  compartilhado `11030`, exceto GazeWarp `31770` (só os
  olhos têm); slot 11/12 só Blur e Relighting (máscara AIGS
  e flag); slot 13 = reset compartilhado `0ff20`; slot 14
  compartilhado `129ce0`, exceto FaceTrack `161920`. A
  vtable da BASE: slot 2 = `125c00` (o initialize da base
  = "não implementado": destrói uma string e retorna −1);
  slots 3/4/6/7/8/11/12 = stub `0fec0` (retorna 0); slots
  1 e 5 = `011c10`.
- **O factory de verdade é o `13bbc0` (2.412 bytes) —
  RESOLVIDO:** cadeia de `strcmp` sobre 12 nomes
  (GreenScreen→AIGS 0x1f0; `NvMaxine_FACE_TRACK`→FaceTrack
  0x858; `Upscale*`→Upscaler 0x288; `NvMaxine_NPP_RESIZE`→
  Resize 0x178; Transfer→0x2f0, com Resize embutido em
  `+0x178`; `NvMaxine_NPP_BLUR`→Blur 0x480; Denoising→0x220;
  `GazeRedirection`→**GazeWarp 0x1b0** (`+0x158 = 68`
  landmarks, **`+0x1a8 = 3` = `EyeSizeSensitivity` padrão
  3**); `NvMaxine_EFFECT_VIGNETTE`→Vignette 0x358, com
  FaceDetect embutido em `+0x130` (floats 0.66/1.0/0.75);
  VideoSuperRes→0x220; VideoFrameGeneration→FrameGen 0x2d8
  (4 `NvCVImage`s, **fator de interpolação padrão 2**);
  `NvMaxine_EFFECT_STUDIO_RELIGHTING`→Relighting 0x358).
  Nome desconhecido → NULL. O pós-criação é o `140410`
  (factory + slot 1; erro `"Failed to create node " +
  nome`). O construtor do Blur (`1397b0`): floats
  `+0x130 = 10.0f`, `+0x134 = 0.5f`, 6 `NvCVImage`s,
  Resize embutido em `+0x2c8`. O construtor do FaceTrack
  (`139a30`, 4.974 bytes): embute FaceDetect em `+0x170`,
  Resize em `+0x350` e Upscaler em `+0x4c8`. Cadeia de
  criação: construtor do grafo → `141e80`/`1484b0` →
  `140410` → `13bbc0` → ctor do efeito → slot 1.
- **Os 3 destinos do commit `134470` — RESOLVIDOS:**
  `155770` (269 B), `155a00` (459 B), `1560e0` (263 B) —
  mesmo molde dos dois da 24 (portões → `19f460` setup →
  kernel → `19e3c0` teardown → 0 ou −1209; portão falho →
  −9; sem binding válido → −7). **O byte é a contagem de
  bindings e a struct é o INÍCIO do array de bindings**
  (`handle+0x1b0`): só copiam com bindings quando a
  contagem é EXATAMENTE 1; o modo é `bindings[0].mode`.
  O ctx é `handle+0x1c8`. Os kernels (`157bf0`, `1578d0`,
  `1573d0`, `157230` + `156d20`/`156bb0`/`157060`/`156ea0`/
  `157580`) NÃO são código C: empacotam argumentos,
  guardam o próprio endereço num global, chamam `19f390`
  e disparam o kernel CUDA via `19da70`. O código de pixel
  é o kernel CUDA (SASS). `19f460` (191 B) = setup do
  lançamento (structs `{tilesX, tilesY, 1, 1}` e
  `{0x10, 0x10, 1, 1}`).
- **Construtores incremental e retarget — RESOLVIDOS:**
  mesmo esqueleto do fresh (`14c1b0` → passo por nó →
  passo do PP → `14d110`). O incremental (`149230`)
  REUSA os nós (FNV-1a sobre o id, busca no mapa
  `manager+0xd0`, `1453e0` por nó). O retarget (`14b770`)
  chama `149c80(manager, nó)` por nó (falha → `"Could
  not retarget node graph buffers"`). O `149c80` (6.885
  bytes) compara o descritor atual (`nó+0xa0`) com a
  cópia salva no nó (`+0x128`..`+0x140`): se difere, loga
  `"Retargeted"` + `"Reinitializing resolution-sensitive
  node after output retarget | preset="`, libera o
  contexto (`19e4f0`) e os buffers temporários
  (`NvCVImage_Dealloc` em `nó+0x20` e `nó+0x60`) e
  reinicializa via `144d80`. **O retarget NÃO reconstrói
  o grafo — só os nós "resolution-sensitive" são
  reinicializados.**
- **Frame-gen — RESOLVIDO:** `153020` (738 bytes) =
  enfileirar um quadro (fila ring em `+0xc0`, máscara
  `+0xd0`, contagem `+0xd8`; se cheia, descarta o mais
  antigo e loga `"Frame-gen pipeline: queue full (worker
  behind), dropping oldest queued frame"`; entrada de
  0x28 bytes; acorda a trabalhadora via
  `_Cnd_broadcast`). `151410` (930 bytes) = o interpolador
  ("FRAME path"): fator limitado a [2,4], `nsPorQuadro =
  fpsDen × 1e9 / fpsNum`, detecção de mudança de descritor
  (cópia salva em `+0x1c4`..`+0x1d4`), recarrega o modelo
  (slots 5/1/2 + `14e590`) com o log `"Frame-gen loading
  model on the FRAME path (expected at effect-enable)"`,
  passthrough via `150740` (desabilitado ou 1º quadro) ou
  `fator−1` quadros interpolados via o callback, com
  timestamps espaçados de `nsPorQuadro / fator`. O
  despachante `125690` (731 bytes) decide pelo flag
  `sessão+0x175`: 0 → fila (`153020`, objeto em
  `sessão+0xf8`); 1 → direto (`151410`, objeto
  `NvMaxineFrameGeneration` em `sessão+0xf0`, 0x2d8 bytes,
  4 `NvCVImage`s). A trabalhadora é a `153310` (1.101
  bytes; chama o `151410` em `1536df`). **O preenchedor
  do descritor `handle+0x38` continua aberto** — o
  descritor (≥0x28 bytes, buffer em `+0x20`) chega pronto
  da sessão via `125690` ← `12d360`; próximo candidato: a
  `12d360` (1.698 bytes).
- **Slots do `NvMaxineGazeWarp` — RESOLVIDOS (o código-
  cliente dos olhos, lido linha por linha):** slot 1
  (`166f00`): cria o handle do efeito via
  `154e10("GazeRedirection")`, guardado em `+0x150`
  (erro `"Error creating Gaze Redirection effect =
  GazeRedirection"`; idempotente). Slot 2 (`1672a0`,
  initialize): copia o caminho para `+0x130`; se sem
  handle, chama o slot 1; ajusta CUDAStream, **`UseCudaGraph
  = 0` (CUDA Graph DESLIGADO, confirma a 3ª rodada)**,
  Landmarks_Size (68), EyeSizeSensitivity, EnableLookAway;
  Load via `155140`; aloca os buffers de saída
  (`166ce0`: `+0x160` vetor de olhar, `+0x178` translação
  da cabeça); registra OutputGazeVector,
  OutputHeadTranslation, OutputGazeDirection; ModelDir via
  `1555b0` num ramo condicional. (Divergência registrada
  com a 3ª rodada: ela leu "ModelDir primeiro"; nesta
  leitura o ModelDir aparece após o Load.) Slot 5
  (`167230`, cleanup): destrói o handle (`155000`), salva
  atual→anterior (`+0x160→+0x168`, `+0x178→+0x180`).
  Slot 6 (`168a60`, por quadro, 5.536 bytes): seta
  Input_Image (`obj+0x50`), Output_Image (`obj+0x58`),
  Input_Width/Height (lidos da imagem); espera de mutex
  com log `"Wait for mutex failed "`; **se a sensibilidade
  mudou (`+0x1ac`), re-ajusta e RECARREGA o modelo via
  `155140` ("Error re-loading Gaze Redirection effect")
  — mudar a sensibilidade exige recarregar o modelo**;
  Run via `1551f0`. **O cliente NÃO passa landmarks, pose
  ou vetor de olhar por quadro** — confirma a 15ª rodada;
  os landmarks chegam via o grafo (`14cad0`, gaze↔facetrack).
  Layout do GazeWarp (0x1b0): `+0x130` string, `+0x148`
  capacidade (0xf = SSO), `+0x150` handle, `+0x158`
  Landmarks_Size (68), `+0x160`/`+0x168` vetor de olhar
  (atual/anterior), `+0x178`/`+0x180` translação da cabeça,
  `+0x1a8` EyeSizeSensitivity (3), `+0x1ac` flag
  "sensibilidade mudou". Dtor `13b790`. Os wrappers
  `155xxx` são os stubs da API NvAR (Create `154e10`,
  Destroy `155000`, Load `155140`, Run `1551f0`, Setters
  por tipo) — os nomes exatos vêm por `GetProcAddress`.
  **CORREÇÃO à 24 (§3.8.5 e §4 item 17): o corpo do slot 6
  NÃO vive fora do DLL — é o `168a60`, e o slot 2 é o
  `1672a0`, ambos NESTE DLL; os pesos é que vivem fora.**
- **Snapshot do grafo — RESOLVIDO:** `13fc00` (589 bytes)
  busca o nó de id 1 no mapa do manager (bucket com a
  constante `0xad2aca7747985764`), copia o vetor de
  sub-nós e, se há um FaceTrack, clona-o via `13d790`
  (5.477 bytes — constrói um FaceTrack novo e termina com
  o slot 7, `160b40(dst, dst, src)`), envolve-o num nó
  novo (`13ed00`, 0x148 bytes) e registra o snapshot via
  `13d1a0`; retorno 7. **Slot 7 = a cópia/clone** (só o
  FaceTrack tem os slots 7 e 8). `125c00` = destruidor de
  string que retorna −1. `1221c0` = o deleting dtor da
  base `NvMaxineNode`.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Correções à 24 anotadas nos trechos antigos (§10.43,
  §3.8.2/§3.8.5/§4 itens 12, 16 e 17 da 24): `135e30` não
  é o factory; `13b4a0` não é o produtor do `+0x148`;
  slot 6 do GazeWarp ESTÁ no DLL.**
- **Abertos para a 26:** kernels CUDA restantes
  (`156d20`/`156bb0`/`157060`/`156ea0`/`157580`) e helpers
  de lançamento; nomes dos slots 1/3/4/7/8/9/10/14;
  produtor do `+0x148` (varredura por `lea` computado);
  escritor dos caminhos de modelo; site exato do
  `handle+0x38` (candidata `12d360`); valores numéricos dos
  enums `NvCVImage_PixelFormat`/`NvCVImage_MemSpace` (no
  header público `nvCVImage.h`); worker do frame-gen
  `153310` e helpers (`153ca0`/`150740`/`152800`/`14e590`/
  `14df70`); como os landmarks chegam ao GazeWarp por
  quadro (`14cad0`). OTA offline só com decisão do Tonny.

### 10.45 Vigésima sexta rodada — o fatbin CUDA, os lançadores, os enums NvCVImage, o VIOPipeline, os nomes dos slots, o alimentador de quadros, o worker do frame-gen e o buffer temporário do nó 7 (rodada 26)

- **O código de pixel dos kernels ESTÁ no DLL (seções
  `.nv_fatb` e `.nvFatBi`):** `.nv_fatb` tem 0x3f3e0
  (255.968) bytes (VMA `0x1802ed000`) e `.nvFatBi` 0x78
  bytes; magic FATBIN (`0x466243B1`) 5×, `nv_fatbin` 1×,
  `cuModuleLoad` 3×, `__cudaRegisterFatBinary` 0×. Os
  kernels são SASS dentro do próprio DLL.
- **Os 5 lançadores dos destinos do commit (todos retornam
  `void`, nenhum chama o `19e3c0`):** `156d20` (375 B, 10
  args, global `DAT_1802c4d48`) e `156bb0` (358 B, 9 args,
  `0x2c4d50`) chamados pelo `155770` (modos 2 e 7);
  `157060` (457 B, 14 args, `0x2c4d08`) e `156ea0` (440 B,
  13 args, `0x2c4d10`) pelo `155a00`; `157580` (406 B, 11
  args, `0x2c4d00`) pelo `1560e0`. Com os 4 da 25, o array
  de globais cobre `0x2c4d00`–`0x2c4d50` (11 slots; sem
  lançador identificado em `0x2c4d18` e `0x2c4d20`). Os
  "6 uns" são a inicialização das structs grid/block de 12
  bytes (sobrescritas pelo pop), não argumentos do kernel.
  **CORREÇÃO (rodada 27, §3.1/§3.2): os 2 slots TÊM
  lançador — `157720` (419 B, 12 args, → `0x2c4d18`,
  `compositeOverConstantGPU`) e `157a80` (358 B, 9 args, →
  `0x2c4d20`, `compositeOverZeroGPU`); o array está completo
  (11/11). E os modos 2 e 7 são Multiply e DarkenAlpha
  (nomes mangled no registrador `1567e0`, 15 kernels).
  **CORREÇÃO (rodada 28, §3.5): o array tem 15 slots
  (`0x2c4d00`–`0x2c4d70`), não 11 — os 4 "sem global"
  publicam em `0x2c4d58`–`0x2c4d70`; e os lançadores SÃO
  chamados por `call` direto.**
- **Os 5 helpers de lançamento — a cadeia fechada:**
  destino → `19f460` push (structs `{tilesX, tilesY, 1}`
  e `{0x10, 0x10, 1}`) → lançador → `19f390` pop (via
  `1b2660` TLS + `1b24a0`) → `19da70` despachante
  `cudaLaunchKernel` (68 call sites; caminho rápido chama
  `19ecd0` direto; lento resolve `"cudaLaunchKernel"` por
  nome + handle via `1af6a0` no fatbin) → destino `19e3c0`
  = **`cudaPeekAtLastError`** (10 call sites; != 0 →
  retorno **−1209**). `1b2540` (267 B) = push de registro
  de 0x38 bytes (inline se contagem em `ctx+0x78` < 2, em
  `ctx+0x08 + contagem*0x38` via `1b0450`; senão nó heap
  via `1b0c20`); `1b24a0` (152 B) = pop LIFO (vazio →
  `0x34`); `1b2660` (78 B) = acessor TLS (TLS+0x9000);
  `1b2650` = relator de erro.
- **Enums `NvCVImage` — CONFIRMADO no header público
  (`NVIDIA-Maxine/Maxine-AR-SDK`, `nvar/include/nvCVImage.h`,
  cópia em `~/.cache/bc26/nvCVImage.h`):** PixelFormat 0 =
  UNKNOWN, 1 = Y, **2 = NVCV_A**, 3 = YA, 4 = RGB, **5 =
  NVCV_BGR**, 6 = RGBA, **7 = NVCV_BGRA**, 8 = ARGB (ou
  YUV420), 9 = ABGR (ou YUV422), 10 = YUV420, 11 = YUV422,
  12 = YUV444. MemSpace são `#define`s: 0 = `NVCV_CPU`,
  **1 = `NVCV_GPU`** (alias `NVCV_CUDA`), 2 =
  `NVCV_CPU_PINNED`, 3 = `NVCV_CUDA_ARRAY`. Struct
  `NvCVImage` (0x40 bytes): width+0x00, height+0x04,
  pitch+0x08, pixelFormat+0x0c, componentType+0x10,
  pixelBytes+0x14, componentBytes+0x15, numComponents+0x16,
  **planar+0x17**, gpuMem+0x18, colorspace+0x19,
  reserved[2]+0x1a, pixels+0x20, deletePtr+0x28,
  deleteProc+0x30, bufferBytes+0x38.
  **CORREÇÕES à 25:** `memSpace=1` do `135e30` é **GPU,
  não CPU_PINNED** (a mensagem "Failed to initialize GPU
  memory" estava certa); o byte `+0x17` é o **`planar`
  (layout)**, não `reserved`; os portões dos destinos do
  commit leem **`numComponents (+0x16)`** (3/3-ou-4/1),
  **`planar (+0x17)`** (0 = chunky), **`gpuMem (+0x18)`**
  (1 = GPU) e **`pixelBytes (+0x14)`** (1) — a 25 lia
  `+0x16` como "memSpace", `+0x17` como "reserved" e
  `+0x14` como "componentLayout"; o `desc3` do `155a00`
  tem `numComponents == 1` (a camada alfa), não
  "memória CPU".
- **O objeto da sessão é o `mediafile_io::VIOPipeline`:**
  `bbce0` = `std::make_shared<VIOPipeline>` (aloca 0xb40,
  `+0x08 = 1` uses, `+0x0c = 1` weaks, vtable
  `0x18023ad10`, chama `be390(obj+0x10, arg2)`); NULL no
  2º arg → −41; `*(arg2+0x10) == 0` → −10001. `be390` =
  o construtor (1.544 B): `+0x40 = −2`, `+0x68 = 1`,
  `+0x88 = −1`, `+0x4c0 = 30` (fps padrão), mutexes em
  `+0x180`/`+0x3e8`/`+0x4f0`/`+0x5a8`/`+0x670`, condvars
  em 10 offsets, mapas `_Tree` com sentinela em `+0x158`/
  `+0x260`/`+0x648`/`+0x728`. **O produtor ESTÁTICO do
  `+0x148` é o `be390`: escreve `+0x140 = 0`, `+0x148 =
  0`, `+0x150 = 0`, `+0x154 = 3`.** O produtor DINÂMICO
  (quem aloca os buckets e seta `+0x138`/`+0x160`)
  continua sem identificação; as únicas outras escritas
  em `+0x148` no DLL são de outros objetos (`1f0a0`,
  `21590`). Os 4 leitores fazem lookup inline igual
  (máscara `+0x160` & hash, buckets `+0x148`, sentinela
  `+0x138`, `nó+0x10 == 5`); três usam a constante
  `0x2d401a55eec16520`, o 4º (`129510`) usa hash FNV.
  **Hipótese `7d800` REFUTADA:** o `7d800` é a
  **reconfiguração do processador de vídeo ao vivo /
  ResolutionRetarget** — compara proporções e dimensões
  antigas/novas, atualiza as entradas de efeito id 5
  (VSR), varre o vetor de efeitos (entradas de 0x2c0
  bytes; id 2 = bgReplacement, id 5 = vsrEnabled); três
  caminhos: adiado (`"Live video processor
  reconfiguration deferred while offline resources are
  active | ..."`), metadata refresh (`1154a0`, `"Live
  video processor metadata refresh | status=..."`) e
  retarget (`115310`, `"ResolutionRetarget | attempt |
  status=..."`, `"ResolutionRetarget | skipped | ..."`);
  falha → −7513 (`−0x1d59`) ou −7503 (`−0x1d4f`).
  (O Ghidra mostra a vtable como `IOPipeline` — artefato
  do demangler; a string crua no DLL é `VIOPipeline`.)
- **Os nomes dos slots (36 funções, CoreR26b):** slot 1 =
  criar o handle do efeito (`11dce0`/`154e10` com o nome:
  `"VideoFrameGeneration"`, `"Upscale"`,
  `"FaceBoxDetection"`, `"Denoising"`, `"Relighting"` +
  `"GreenScreen"`, `"VideoSuperRes"`; FaceTrack/Vignette
  delegam aos embutidos); slot 3 = setter (Blur:
  `+0x130 = valor × 14.0 + 1.0`, `+0x134 = valor`, default
  0.5f se −1; FaceTrack: nível 0–3 por limiares 1.42/1.76/
  2.5, `"Strength"` via `11e390`; Denoising delega a
  `1668f0`; Vignette: 3 floats, defaults 0.6625/1.0/0.75;
  Relighting: **o carregador de HDRI** (`cv::imread`,
  `NvCVImage_Realloc` formato 5, ângulos × π/180);
  SuperRes; FrameGen: fator clamp [2,4] → `+0x1a8`;
  **GazeWarp: EyeSizeSensitivity −1→3, <2→2, >6→6 →
  `+0x1a8`, `+0x1ac = 1` (o flag que dispara o reload do
  modelo no slot 6), `+0x1ad` = look-away**); slot 4 =
  getter (o espelho); slot 7 = clonar (só FaceTrack,
  `160b40`); slot 8 = copiar para si (só FaceTrack,
  chama o slot 7); slot 9 = invalidar/resetar (base:
  Dealloc `+0x70`; FaceTrack: limpa o estado do rosto;
  Denoising: `"Denoise IO invalidated for resolution
  retarget"`; Relighting: realoca o estado AIGS);
  slot 10 = booleano (base 0, só o GazeWarp retorna 1 —
  o significado exato não tem nome no código); slot 11 =
  setar máscara; slot 12 = setar flag; slot 13 = no-op
  (`0ff20`); slot 14 = selecionar preset (FaceTrack:
  tabela `{30, 25, 20, 30, 0.2, 0.08}` /
  `{60, 50, 40, 60, 0.2, 0.08}`, o mais perto de
  `*param_2`). Todos os setters marcam `+0x10 = 0`
  (sujo). Faltam os slots 9 do Blur (`15bb40`) e do
  Upscaler (`15dc60`).
- **Escritor dos caminhos de modelo — cadeia mapeada,
  escritor sem dono:** o leitor `144d80` (buffers char:
  `+0x22d` GreenScreen, `+0x539` FaceTrack/Vignette,
  `+0x845` Denoising, `+0x949` Gaze/VideoSuperRes,
  `+0xf61` Relighting); o ponteiro do manager vive em
  `VIOPipeline+0x58` (`128fb0` → `126460` → `14b770` →
  `149c80` → `144d80`); nenhum store nesses offsets
  existe no DLL; o `be390` não seta `+0x58` (vem de
  copy-ctor). O escritor provavelmente é quem chama o
  construtor do manager (fora do DLL ou via OTA).
- **O alimentador de quadros `12d360` ("FG Start
  Streaming"):** loop enquanto `+0x100 != 0`; monta o
  descritor por quadro a partir das dimensões do nó
  (`+0x4`/`+0x8`/`+0xc`/`+0x10`) + timestamp em ns;
  puxa da fila `+0x3b8` via `1286a0`; sincroniza o fundo
  (catch-up: alvo `(+0x918 × +0x908 × +0x10) /
  (+0x910 × +0xc)`, fila `+0x618`, 100 falhas →
  `"BG pull stalled: ...; abandoning catch-up for this
  FG frame"`); pós-processo (`128420`, `125670`/`129cf0`/
  `134a10`); entrega pelo callback `+0x128` (buffer,
  `w×h×4`, timestamp) ou pelo despachante `125690`; o
  callback `+0x130` fecha o quadro.
- **O worker do frame-gen `153310` (construtor + loop):**
  aloca 0x2d8, vtable `NvMaxineFrameGeneration`, fator
  padrão 2 (`+0x1a8`), `+0x1b0 = 1`, `+0x1ac = 1`,
  `+0x1cc = 6` (formato RGBA das imagens de trabalho),
  `+0x1c0 = 0` (não inicializado), 4 `NvCVImage`s em
  `+0x1d8`/`+0x218`/`+0x258`/`+0x298`; o loop espera na
  condvar `+0xe`, tira do ring `+0x18`/`+0x19`/`+0x1a`/
  `+0x1b`, chama o interpolador `151410` e entrega via
  `154580`. Helpers: `153ca0` (enfileirador — tira o
  quadro mais antigo do ring `+0xe8`/`+0xf0`/`+0xf8`/
  `+0x100` e estagia via `11d9d0`; erros `"Frame-gen
  pipeline: failed to allocate queue buffer"` /
  `"... failed to stage frame into queue buffer"`);
  `150740` (passthrough — `11d9d0` para `+0x298` +
  callback `+0x2b8`; `"Error staging frame-gen real
  frame to CPU"`); `152800` (upload — `11d9d0` para
  `+0x218`; se `+0x1c0 == 0` → `"Frame-gen uploadCurrent
  before init / null input"`, −12); `14e590` (o
  inicializador — aloca as 4 imagens RGBA/U8/chunky/GPU/
  align 32, seta `"InputWidth"`/`"InputHeight"`/`"Mode"`
  (de `+0x1ac`: 1→1, 2→2, outro→1)/`"DstImage0"`
  (`+0x258`)/`"FrameMultiplier"` (`+0x1a8`), carrega o
  modelo, **seta `+0x1c0 = 1`**, loga `"Frame generation
  initialized: <w>x<h> multiplier=<f> modelType=<t>"`;
  w/h zero → `"Frame-gen allocWorkBuffers with invalid
  format"`, −7); `14df70` (avança o histórico —
  `11d9d0(+0x218 ← +0x1d8)`, `+0x1b4 = 1`; `"Error
  advancing frame-gen history buffer"`); `153760`
  (cria a thread via `_beginthreadex(16610, {obj,
  153310})`); `1537f0` (para a thread: zera `+0x18`,
  `_Cnd_broadcast(+0x70)`, `_Thrd_join`, `153ab0(+0xb8)`).
- **Como os landmarks chegam ao GazeWarp — RESOLVIDO (o
  lado do cliente):** não há caminho de landmarks no
  cliente. O `14cad0` ("Error initializing node graph
  temporary destination buffer") (re)aloca a imagem em
  `param_2+0x60` a partir do descritor em `param_2+0xa0`
  e a grava em `param_3+0x58`; é chamado pelo `14d110`
  (chamado pelos três construtores do grafo: `146450`,
  `149230`, `14b770`), que procura na lista de nós a
  entrada com `+0x10 == 7` (o nó interno 7 = os olhos)
  e inicializa o buffer temporário DESSE nó. O que o
  cliente liga entre FaceTrack e GazeWarp é a
  **superfície**; os landmarks e a pose são extraídos
  **dentro do SDK/do modelo** (fora do instalador).
  **PRECISÃO (rodada 27, §3.6):** o `14d110` busca o nó 6
  (Denoising) E o nó 7 (GazeRedirection) e chama o `14cad0`
  para aquele que estiver sendo fiado — só para o primeiro
  nó do caminho e só quando o FACE_TRACK existe no grafo.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Correções à 25 anotadas nos trechos antigos (§10.44,
  §3.1 nota e §4 item 8 da 25): PixelFormat confirmado
  (2 = A, 5 = BGR, 7 = BGRA); MemSpace corrigido (1 = GPU,
  não CPU_PINNED); `+0x17` = `planar`, não `reserved`;
  portões do commit corrigidos (`numComponents`/
  `planar`/`gpuMem`/`pixelBytes`).**
- **Abertos para a 27:** slots 9 do Blur (`15bb40`) e do
  Upscaler (`15dc60`); produtor dinâmico do `+0x148`
  (ajudantes de `_Tree` por endereço computado, `13fc00`);
  escritor dos caminhos de modelo (chamadores do
  construtor do manager); slots 5/6/8 da vtable do
  `VIOPipeline`; os 2 slots de kernel sem lançador
  (`0x2c4d18`, `0x2c4d20`); o significado exato do slot
  10; o `14d110` por inteiro; o `153ab0` e o trampolim
  `16610`; o `1517c0`. OTA offline só com decisão do Tonny.

### 10.46 Vigésima sétima rodada — os 2 lançadores restantes, o registrador de kernels (modos 2/7 = Multiply/DarkenAlpha), o slot 10 ("resolution-sensitive"), os slots 9 do Blur/Upscaler, a vtable da sessão corrigida, o `14d110` por inteiro, o snapshot e o insert genérico (rodada 27)

- **Os 2 lançadores "sem dono" EXISTEM:** `157720` (419 B,
  12 args, global `DAT_1802c4d18`) e `157a80` (358 B, 9 args,
  `DAT_1802c4d20`) — mesmo molde dos outros 9 (guardar o
  próprio endereço no global, montar o array de args, pop
  `19f390`, disparo `19da70`). O array de globais está
  completo: `0x2c4d00`–`0x2c4d50`, 11 slots, 11 lançadores.
  **CORREÇÃO (rodada 28, §3.5): 15 slots (`0x2c4d00`–
  `0x2c4d70`), não 11 — e os lançadores SÃO chamados por
  `call` direto.**
- **O registrador `1567e0` (963 bytes) e os 15 nomes de
  kernel:** guarda o handle do fatbin em `DAT_1802c4ce8` e
  `DAT_1802c4d78` e registra 15 kernels via `19f570`
  (`cudaRegisterFunction`) com os nomes mangled do fatbin:
  `setAlphaValue` (`157fa0`), `setAlphaMask` (`157e80`),
  `premultipliedToStraightColor` (`157d60`),
  `straightToPremultipliedColor` (`1580c0`),
  `blendSingleLayerGPU_Multiply` (`156d20`) e
  `blendSingleLayerGPU_DarkenAlpha` (`156bb0`),
  `compositeBlendSingleLayerOverZeroGPU_Multiply` (`1573d0`)
  e `..._DarkenAlpha` (`157230`),
  `compositeBlendSingleLayerGPU_Multiply` (`157060`) e
  `..._DarkenAlpha` (`156ea0`),
  `compositeOverZeroGPU_setAlphaMaskGPU` (`157bf0`),
  `compositeOverConstantGPU_setAlphaMaskGPU` (`1578d0`),
  `compositeOverZeroGPU` (`157a80`),
  `compositeOverConstantGPU` (`157720`), `compositeGPU`
  (`157580`). Chamado pelo `155730` (59 bytes, sem chamador
  direto no DLL — provável inicializador estático).
- **Modos 2 e 7 RESOLVIDOS no nível da operação: modo 2 =
  Multiply, modo 7 = DarkenAlpha** — o mesmo par nos dois
  destinos (`155770` e `155a00`); "sobre zero" = fundo
  transparente, "sobre constante" = cor constante (12 args
  contra 9). A matemática pixel a pixel continua em SASS.
- **Slot 10 = "resolution-sensitive" (RESOLVIDO):** os 2
  call sites são `14a35a` (linha 1167, ramo do nó de
  pós-processo, log `"Initializing post-process node after
  output retarget"`) e `14b095` (linha 1211, ramo do nó do
  grafo, log `"Reinitializing resolution-sensitive node
  after output retarget | preset="`) no `149c80`; se 1, o nó
  é destruído (slot 5) e recriado (slot 1) com reload dos
  caminhos (`144d80`) quando a resolução de saída muda. Só
  o GazeWarp retorna 1.
- **Slots 9 do Blur e do Upscaler (RESOLVIDO):** Blur
  `15bb40` = 7 Deallocs (`+0x70`/`+0x148`/`+0x188`/`+0x248`/
  `+0x288`/`+0x1c8`/`+0x208`) + destrói o handle `+0x138`
  via `19d250` (311 B, o destruidor do handle do efeito);
  Upscaler `15dc60` = 4 Deallocs; ambos `+0x10 = 0`. O slot
  9 está fechado em todas as classes.
- **Vtable do `VIOPipeline` CORRIGIDA:** tem SÓ 4 slots
  (`bcbe0` `_Destroy`, `fc30` `_Delete`, `bbb40` deleting
  dtor, `fec0` `_Get_deleter` = retorna NULL). O que a 26
  leu como "slots 4/7/13/16/20" eram os COLs das vtables
  vizinhas no `.rdata`: `23ad38` =
  `Concurrency::invalid_operation` (`67f0` deleting dtor,
  `92d0` `what()` = `this+8` ou `"Unknown exception"`) e
  `23ad50` = `Concurrency::details::_DefaultPPLTaskScheduler`
  (`d5fe0` = agenda um chore do Concurrency, lança `"Fail
  to schedule the chore!"` se falhar).
- **O `14d110` por inteiro (3.194 bytes):** 4 fases — limpa
  cada sub-nó via `13c9c0`; acha o NPP_RESIZE buscando o nó
  id 0 (GreenScreen, hash FNV `0x4d25767f9dce13f5`); monta a
  tabela id→nome de 7 entradas (0 GreenScreen, 1 FACE_TRACK,
  2 BLUR, 6 Denoising, 7 GazeRedirection, 12 Transfer, 19
  RELIGHTING); fia os nós (máscara AIGS de RELIGHTING `+0xb0`
  → GreenScreen/BLUR via slots 11/12, erro `"AIGS mask is
  invalid"` se NULL; `14cad0` para o nó 6 ou 7, só para o
  primeiro nó do caminho e só com FACE_TRACK; encadeamento
  `+0x50` = saída do anterior, `+0x13 = 1` = fiado).
- **O snapshot `13fc00` e o insert genérico `13d1a0`:** o
  `13fc00` busca o nó id 1 (FACE_TRACK, hash FNV
  `0xad2aca7747985764`), clona cada FaceTrack via `13d790`
  (buffer 0x858), aloca um holder de 0x148 bytes via
  `13ed00` (2 `NvCVImage` + tag 22 em `+0x144`) e insere
  `(chave=1, holder)` no mapa `VIOPipeline+0x1d0` via
  `13d1a0`; retorna 7 se clonou, 0 senão. O `13d1a0` é o
  insert do `unordered_map` (FNV-1a, layout base+0x00
  max_load/+0x08 cabeça/+0x10 tamanho/+0x18 buckets/+0x30
  máscara/+0x38 nº de buckets — casa com a base
  `VIOPipeline+0x130` do mapa `+0x148`); tem só 3 call
  sites e NENHUM insere no mapa `+0x130` — o produtor
  dinâmico do `+0x148` continua sem identificação (os
  leitores buscam a chave 5 = VSR, FNV
  `0x2d401a55eec16520`). O `13d470` tem 4 call sites, todos
  nos gêmeos `140670`/`141280` (3.078/3.059 bytes, mapas em
  `rbx+0xb8`/`+0xf8`, chave `{r12d, edi}`).
- **O `CreateHandle` `ba210` (único chamador do `bbce0`):**
  `NvMxnCltMediaFileIO_CreateHandle` (`"[MDFLIO]"`,
  `"Handle is null"` → −4, `"Pipeline parameters are null"`
  / `"Output pipeline info is null"` → −41) → `bbce0` →
  `be390`. Nenhum dos três seta `VIOPipeline+0x58` (o
  `be390` só faz um store de word 0 e uma cópia de 1 byte no
  copy-constructor); só existem LEITURAS dos caminhos de
  modelo no DLL e a classe do manager não tem RTTI neste
  DLL — o escritor vive FORA do DLL.
- **A limpeza da fila `153ab0` e o trampolim `16610`:** o
  `153ab0` drena o ring da fila (`+0xb8` do frame-gen: Dealloc
  + `free` por entrada, depois libera o array); o `16610`
  chama `{obj, 153310}`, `_Cnd_do_broadcast_at_thread_exit()`
  e `free(arg)`. Ciclo de vida da thread do frame-gen fechado.
- **O `1517c0` (eager load do frame-gen):** chamado pelo
  `153310` quando `+0x21 != 0`; clamp do multiplicador [2,4]
  → `+0x1a8`, modo → `+0x1ac`; sem dimensões → log `"Frame-gen
  eager load skipped (dimensions unknown); deferring to first
  frame"`, −7; com dimensões → slot 1 + slot 2 + `14e590`,
  log `"Frame generation model loaded at effect-enable | ..."`,
  retorna 0.
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5
  e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Correções à 26 anotadas nos trechos antigos (§10.45 e
  R26 §3.4/§3.9/§4 itens 18/22/23/24/25):** a vtable tem só 4
  slots (os "slots 4/7/13/16/20" eram COLs vizinhos); o
  `14cad0` é chamado para o nó 6 E o nó 7; os modos 2/7 são
  Multiply/DarkenAlpha; os lançadores `157720`/`157a80`
  identificados.**
- **Abertos para a 28:** os gêmeos `140670`/`141280`; o
  `13d470`; o `156540`/`156660` (conversão de cor);
  o `155730` e quem o chama; os kernels `157fa0`/`157e80`
  (setAlphaValue/setAlphaMask) sem lançador direto; o
  `13c9c0` e o `146f0`; o `128fb0` por inteiro. OTA offline
  só com decisão do Tonny.

### 10.47 Vigésima oitava rodada — os gêmeos get-or-create, o insert do mapa de entrada, a conversão de cor, o inicializador CRT, os 15 kernels fechados e o `EffectCombinationUpdate` por inteiro (rodada 28)

- **Correção de registro na abertura:** o relatório da 27 (§6)
  afirma que os mestres ganharam §10.46/§4.29/§7.29, mas a
  conferência direta no início da 28 mostrou que nenhuma dessas
  seções existia — os três mestres terminavam com as entradas de
  histórico da rodada 26. Os três foram atualizados com o conteúdo
  da 27 durante a 28 (20:36–20:38 UTC): `BROADCAST_ANALISE.md`
  6.921 → 7.090 linhas (§10.46 na linha 6175),
  `MAPEAMENTO_COMPLETO.md` 3.427 → 3.596 (§4.29 na linha 3501),
  `PLANO_MESTRE.md` 2.545 → 2.646 (§7.29 na linha 2596). Nada foi
  perdido e nada foi duplicado.
- **Os gêmeos `140670` (3.078 B) / `141280` (3.059 B):**
  get-or-create de nó de camada no grafo (output-layer /
  blend-layer). Mesma assinatura e mesmo esqueleto; só muda a
  camada. Portão 1: `*(param_6+8) == 0` → loga "Invalid ...
  layer used for creating node graph" e retorna −1. Busca: FNV-1a
  dos 4 bytes do id, bucket no mapa de nós do grafo (sentinela
  `grafo+0xc0`, buckets `grafo+0xd0`, chave em `nó+0x10`). Se não
  achou: cria o stream CUDA (`154ec0`, erro "Could not initialize
  CUDA stream for node graph"), cria o grafo do nó (`142050` /
  `141e80`, erro "Could not create node graph"), tag
  `holder+0x144 = id`, insere nos DOIS índices do grafo
  (`13d1a0` no `unordered_map +0xb8`, `13d470` no `std::set
  +0xf8`, chave `{ordinal_da_camada, id}`), loga `"Created"` via
  `1472c0`, retorna 0. Se achou: religa via `147f70` (erro "Could
  not rebind retained node graph output"), retorna 0. Chamados só
  pelo `143190` (11 sites: ids 6, 7, 7, 1, 1, 19, 0, 12, 13, 2 e
  17-blend). O `142050` delega parte do trabalho ao `141e80`.
  **Descartados como produtores do `+0x148`** (item 12 da §4 da
  27): inserem nos mapas DO GRAFO (`+0xb8`/`+0xf8` do objeto em
  `VIOPipeline+0x58`), não no mapa `+0x130` do `VIOPipeline`.
  O id 13 não foi identificado (o caminho até o site `143b0f`
  carrega `"Transfer"`, que a tabela do `14d110` atribui ao 12).
- **O `13d470`:** insert do `std::set` (árvore rubro-negra
  `std::_Tree`, nó de 0x28 bytes, chave de 8 bytes em `+0x1c`,
  sem valor — é um conjunto, não um mapa com valor). Guarda de
  tamanho máximo `0x666666666666666` (`2^64/40`, o `_Maxsize`
  para nós de 40 bytes). O grafo mantém DOIS índices sobre as
  mesmas camadas: um hash (busca rápida por id) e um conjunto
  ordenado (iteração em ordem — provavelmente a ordem de fiação).
- **Conversão de cor (`156540` / `156660`):** wrappers com o
  mesmo molde dos lançadores (grade `(largura+15)/16 ×
  (altura+15)/16` blocos 16×16×1, `19f460`, `19e3c0`; retorno 0,
  −1209 se o `19e3c0` falhar, **−9** se qualquer portão de formato
  falhar). `156540` (281 B, premultiplied → straight, lançador
  `157d60`, 6 args); `156660` (350 B, straight → premultiplied,
  3 imagens — a do meio é a máscara/alfa de 1 byte por pixel,
  lançador `1580c0`, 8 args). Portões: formatos espelhados
  (dst 6/src 4 ou dst 7/src 5 e vice-versa), `componentType
  (+0x10)` == 1, `numComponents (+0x16)` 4/3, largura/altura
  iguais, `gpuMem (+0x18)` == 1, `planar (+0x17)` == 0. O slot 6
  do Blur (`15bbd0`) os chama: `straight → premult → blur →
  premult → straight`. As 7 imagens do caminho (`+0x140`,
  `+0x148`, `+0x188`, `+0x1c8`, `+0x208`, `+0x248`, `+0x288`)
  são as 7 que o slot 9 (`15bb40`, R27) desaloca.
- **O `155730` (59 bytes):** nenhum `call`/`lea` dele existe no
  código — a única ocorrência do valor `0x180155730` é um qword
  em `.rdata` (`0x180229f60`), dentro de uma tabela de ponteiros
  (`0x180229e88`–`0x18022a638`, ~250 entradas). O único leitor é
  o `lea` em `0x1801b3522`, dentro do `1b3494` (o inicializador
  do módulo), que chama `1df408`/`1df402` — thunks de importação
  de `_initterm_e`/`_initterm` (`api-ms-win-crt-runtime-l1-1-0.dll`).
  Ou seja: **o `155730` é um inicializador estático C++ — o CRT o
  executa no carregamento do DLL**. Ele faz
  `DAT_1802c4cf0 = 19f520(&DAT_18032d030)` (o
  `__cudaRegisterFatBinary`), `1567e0(handle)`, `19f550(handle)`,
  `atexit(1567c0)` — os 15 kernels já estão registrados antes de
  qualquer efeito rodar.
- **Os 15 kernels fechados (correções à 27):** `157e80` (287 B,
  `setAlphaMask_kernel`, 6 args) e `157fa0` (273 B,
  `setAlphaValue_kernel`, 5 args) TÊM lançador — mesmo molde dos
  outros 13 (publicar o próprio endereço no global, grade 1×1×1,
  `19f390`, `19da70` com a função = si mesma). O array de globais
  vai até **`0x2c4d70`, 15 slots contíguos** (`0x2c4d00`–`0x2c4d70`),
  um por lançador; `0x2c4d78` é o handle do fatbin. A afirmação da
  27 "4 kernels sem global" estava ERRADA, e "os lançadores NÃO
  são chamados por `call` direto" também estava ERRADA (o commit
  → `155770`/`155a00`/`1560e0`/`1562f0` → os lançadores;
  `156540` → `157d60`; `156660` → `1580c0`). Os globais nunca são
  lidos por nenhuma instrução deste DLL (só os 15 stores) e
  nenhum dos 15 é exportado. **Os 4 sem chamador direto
  (`157720`, `157a80`, `157e80`, `157fa0`) são código morto nesta
  build.** O molde dos 15 kernels está fechado: 15/15 com
  lançador, 15/15 com global, 11 chamados diretamente, 4 sem
  chamador. O que cada kernel faz pixel a pixel continua em SASS,
  no fatbin.
- **O `13c9c0` (53 bytes) — o "reset do sub-nó + delega ao slot
  13":** `13ca00(this)` (varre o vetor `+0x38`..`+0x40` liberando
  os handles com `19cf90`, esvazia o vetor); `+0x28 = +0x20`;
  `+0x60 = +0x68 = 0`; `*(word*)(this+0x12) = 0`; termina com
  tail-call ao slot 13 da vtable. Chamadores: `14d110` (fase 1) e
  `143cc0` (2×, o desanexador). **O `146f0`:** append genérico de
  vetor (`push_back` de 8 bytes, `_Emplace_back_with_unused` da
  MSVC) — não está no `pdata`, foi lido nos bytes do DLL; 21 call
  sites. **Vtables vizinhas:** `0x180247408` = `NvMaxineAIGS`
  (GreenScreen, slot 6 = `159af0`, slot 13 = `13c980`),
  `0x180247488` = `NvMaxineResize` (slot 6 = `15a790`, slot 13 =
  `ff20`), `0x180247520` = `NvMaxineBlur` (slot 6 = `15bbd0`, slot
  13 = `13c9a0`). O slot 10 é o MESMO `11030` (retorna 0) nas três
  classes: só o GazeWarp retorna 1. **Correção:** o slot 13 NÃO é
  no-op em todas as classes — é o "reset" da classe; o slot 6 é o
  "processar um quadro" de cada sub-nó.
- **O `128fb0` por inteiro — `EffectCombinationUpdate`:**
  `(VIOPipeline, &vetor_de_efeitos)`, chamado só pelo `12f330`
  (o `SetEffectCombinations`). Em ordem: mede o tempo; loga
  `"EffectCombinationUpdate | begin | count=<n> effects=<lista>"`
  (`n = (fim-início)/0x2c0`); pré-check `1bad18`; zera `+0x1b8`,
  o vetor `+0x218` e `+0x238`; `125b70()` (getter TLS/singleton)
  → `1389b0`; se o manager (`+0x58`) existe: `14ced0`/`14cf40`;
  **o teste em `+0x1e0`** (tamanho do mapa do snapshot `+0x1d0`):
  se != 0, loga `"Previous node manager state cache not cleared -
  destroying now"` e chama `125550`; se o manager existe:
  `13fc00(manager, pipeline+0x1d0)` (o snapshot do FaceTrack);
  **`7d0c0(pipeline+0x130)` — LIMPA o mapa de entrada**; **o
  PREENCHIMENTO: para cada efeito, copia a entrada inteira de
  0x2c0 bytes para um buffer na pilha e chama `76000(pipeline+0x130,
  &saída, &cópia)`**; se `count == 0`: `134290`, `125550`,
  `122eb0` (teardown do grafo vazio); senão `126460(pipeline, 0)`
  (o inicializador do grafo), `125550`, e se ok `125970` (o eager
  load do frame-gen), senão loga `"Skipping frame-gen eager load
  because node graph initialization failed | status="`; loga
  `"EffectCombinationUpdate | end | status=<s> count=<n>
  effects=<lista> elapsedMs=<ms>"` e retorna o status.
  **O produtor do `+0x148` está RESOLVIDO: é o `76000`**, chamado
  pelo `128fb0` uma vez por efeito da nova combinação, depois de
  limpar o mapa com o `7d0c0`. Os outros 4 call sites do `76000`
  são inserções pontuais no mesmo mapa (retarget ao vivo, init
  offline, troca de fundo).
- **CoreR28c (10 funções, `decompiled_r28c.txt`, 889 linhas,
  exit 0):** `76000` (insert/find do mapa de entrada: FNV-1a do
  id, procura por `nó+0x10`, aloca nó de 0x2d0, copia 0x2c0 bytes
  por valor, rehash via `7cd70`+`4c9f0`, guarda
  `tamanho == 0x5b05b05b05b05b` → throw "unordered_map/set too
  long"); `7d0c0` (`clear`: caminho curto `7cef0` se
  `tamanho < buckets>>3`, senão libera nó por nó e reseta o
  sentinela); `142050` (portão da output-layer → −1, delega ao
  `141e80`); `141e80` ("montar tudo ou desfazer tudo": cria os
  sub-nós via `140410`, destrói os já criados se um falhar,
  copia o preset para o holder de 0x148 bytes); `147f70` (o
  rebind: compara o descritor inteiro — valid, largura, altura,
  formato, tipo, planar, gpu_mem — flag `allocation_changed`,
  refia os a jusante, erro "Error rebinding node graph tempo...");
  `1472c0` (o log "Created"/"Rebound" com os dois descritores
  `NvCVImage`); `125550` (o destruidor do cache do snapshot:
  `143cc0` + `free` por clone, depois limpa o mapa `+0x1d0`);
  `125b70` (getter do singleton TLS em `0x1802c4620`);
  `154ec0` (criador do stream CUDA via `NvAR_CudaStreamCreate`
  resolvido por `GetProcAddress`, −11 se ausente);
  `13ca00` (liberador dos handles a jusante do reset).
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e
  7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **REGRA DA PENDÊNCIA (Tonny, 2026-12-04 17:58):** item pendente
  NÃO trava a rodada nem o upload — marca-se o que falta, com
  clareza, item por item, e segue para a próxima. A CoreR28c
  ainda rodava quando a ordem de fechar chegou e terminou durante
  o fechamento — a §3.8 do relatório da 28 foi escrita com o
  resultado real dela, sem pendência dela.
- **Abertos para a 29:** o `171f60` (o blur em si); o `143190`
  por inteiro e o id 13; o `143cc0`; o `125970`/`134290`/`122eb0`;
  os slots 6 do Resize (`15a790`) e do AIGS (`159af0`). OTA
  offline só com decisão do Tonny.

### 10.48 Vigésima nona rodada — o blur separável, o criador de camadas por inteiro com o id 13 resolvido, o desanexador, os dois fins do `EffectCombinationUpdate` e os slots 6 do Resize e do AIGS (rodada 29)

- **Verificação de abertura:** ao contrário da 28, desta vez as
  seções da rodada anterior existiam de fato — §10.47 (linha 6302),
  §4.30 (linha 3652), §7.30 (linha 2692), totais 7.280 / 3.691 /
  2.750 linhas. Sem lacuna para fechar.
- **A run CoreR29 já tinha sido iniciada antes da rodada começar**
  (às 21:01 UTC, por um agente-irmão, projeto
  `ghidra_proj49`, os mesmos 8 endereços dos ângulos 1–4 e 7) e um
  rascunho do relatório já existia (cabeçalho e §3.0). Aguardou-se o
  término (21:07 UTC, exit 0), reutilizou-se a saída
  (`decompiled_r29.txt`, 2.102 linhas, 8 funções) e completou-se o
  rascunho. A §3.0 do rascunho foi verificada no assembly.
- **O `171f60` (266 B, o blur em si):** blur separável em 2 direções
  com intermediário transposto e 4 lançamentos por quadro.
  Assinatura `(img1, img2, img3, img4, raio, param_6, stream)`.
  Portões → −9 (fmt img1==img2; componentType==1; numComponents
  ∈ {3,4} e iguais; w/h img1==img2, img3==img4; img3 transposto de
  img1; gpuMem==1; planar==0). Lançamentos: `172370(img1→img2)` +
  `171dd0`(4)/`171cd0`(3) (img2→img3) + `172370(img3→img4`, grade
  transposta) + `171dd0`/`171cd0`(img4→img2, saída final em `+0x288`).
  Erros −1209 (pós-`19e3c0`) e −2009 (pós-segundo kernel). Raio =
  `2*(int)(*(float*)(+0x130) + 0.5f) + 1`. Os dois call sites no
  `15bbd0` (`15ccf9`, `15cde6`) são dois RAMOS alternativos (desvio
  em `15cc2b` pelo flag `+0x440`): com ou sem a conversão
  straight→premultiplied. Os lançadores `171cd0`/`171dd0` (251 B),
  `172370` (402 B) e os de resize `1718b0`/`171a10`/`171b70` (339 B)
  formam o cluster `0x171xxx`; os inicializadores `171ed0`/`172510`
  (129 B, na tabela do CRT) são quase certo os registradores
  desses kernels, como o `155730` é dos 15 do composite.
- **O `143190` (2.859 B, o criador de camadas) por inteiro:** status
  inicial −2; contador ordinal em `-0x49(%rbp)` (começa em 0);
  primeira ação `13ff10(manager+0xf8)` (limpa o `std::set` do
  grafo). Nove buscas por FNV-1a no mapa de entrada (ids 1, 0, 12,
  13, 2, 6, 7, 19, 17) — as 9 constantes de 64 bits foram
  verificadas uma a uma como FNV-1a do id em 4 bytes LE. Ordem de
  criação (só se o id estiver no mapa de entrada E no mapa_2):
  Denoising 6 (ordinal 0 — o portão exige o id 1 no mapa_2, ou seja,
  o denoiser só é criado se o FaceTrack estiver lá) → GazeRedirection
  7 (olhos) → FACE_TRACK 1 → Relighting 19 → GreenScreen 0 (DOIS
  sub-nós: GreenScreen + NPP_RESIZE) → Transfer 12 → **Transfer 13**
  → Blur 2 → Vignette 17 (via o gêmeo blend-layer `141280`, só se
  o `0x11` estiver no vetor de camadas). Fim: `*(manager+0x108) =
  ordinal+1` (a contagem final de camadas). **O id 13 é o segundo
  Transfer (item 30 da §4 da 28 — RESOLVIDO).** Ajudantes: `13d6e0`
  (cópia de vetor de nomes, 6×; o `pdata` corta em `13d72e`, mas o
  corpo vai até `13d77e`); `13ff10` (o `clear` do `std::set`, 104 B);
  `121000` (o find do mapa_2, sem `pdata`); `23060` (destrói o vetor
  de nomes); `0eeba0` (o vetor de 1 nome do GazeRedirection).
- **O `143cc0` (567 B, o desanexador) por inteiro:** se holder ==
  NULL → 0; senão `19e4f0(*holder)` (sincroniza o stream CUDA —
  `holder+0x00` é o handle do stream); trava o mutex global
  (`13d560`, libera com `ReleaseMutex`); copia o vetor de
  sub-holders e itera a cópia; para cada um: `13c9c0` (reset) +
  slot 5 (cleanup) — no primeiro erro, aborta e retorna o código;
  no fim `154f60(*holder)` (NvAR_CudaStreamDestroy, o par do
  `154ec0`) + `*holder = 0`, `11d6f0(holder+0x20)` e
  `11d6f0(holder+0x60)`. Chamadores (4): `12556e`, `13f270` (2×),
  `144000`. **CORREÇÃO à 28 (§3.6):** o `143cc0` chama o `13c9c0`
  só 1× (em `143d8c`) — o 2º site (`143f94`) pertence ao **`143f00`**
  (245 B, lido no assembly): destruir um sub-nó = log `" post-process
  node: <arg>"` + `13c9c0` + slot 5 + slot 0 (deleting dtor). O
  `143f00` é chamado pelo `13ff80` ("Desativar o pós-processo") e
  pelo `1484b0` (2×).
- **O `125970` (408 B, eager load do frame-gen), o `134290` (476 B)
  e o `122eb0` (1.089 B):** `125970` e `122eb0` são idênticos aos
  descompilados da 21 (`diff` vazio). `125970`: portões `+0xe1`,
  `+0x175`, `+0xf8`; superfície de entrada do singleton em `+0xb8`
  (se `146e10() != 0`) ou `+0x38`; se não resolvível, loga "Frame-gen
  input surface not resolvable at enable; first frame will load" e
  usa os defaults; cria o handle em `+0xf8` (`1210a0` + `11e870`) e
  chama `152f70`. `134290`: o teardown do compositor (o singleton):
  portão `+0x1d0`; trava dois mutexes (`+0x1e0`, `+0x230`); sincroniza
  e destrói o stream (`+0x1c8`, log "Deleting CUDA stream inside
  compositor"); desaloca 4 imagens + `134220(+0x138)` + `11d6f0(+0x168)`;
  `137880`; limpa `+0x1d0`; log "CUDA stream clear done". `122eb0`:
  join da thread, limpa `+0x50`, `134290(singleton)` se `+0x108 ==
  0`, `13f270(manager)` + free, limpa o frame-gen (`+0xf8`) e o
  interpolador (`+0xf0`), destrói o HPCtx. No `128fb0`, ramo
  `count == 0`: `134290` → `125550` → `122eb0`; ramo ok:
  `125970`.
- **Os outros 4 call sites do `76000`:** `7d800` (retarget ao vivo,
  mapa local na pilha), `7e120` (init offline, mapa em `+0x28`),
  `12b5b0` ×2 (troca de fundo: mapa local na pilha e mapa em
  `+0xa8`) — todos com a mesma cópia de 0x2c0 bytes antes do insert.
  O `7d0c0` já estava resolvido na 28 (§3.8).
- **Os slots 6 do Resize (`15a790`, 3.254 B) e do AIGS (`159af0`,
  2.740 B):** Resize: lê dims de `+0x50`/`+0x58`; ROIs de `+0x60`/
  `+0x68` se o flag `+0x12`; ROI custom com manter-proporção →
  erro −2 ("Specifying custom ROIs is currently unsupported when
  maintaining aspect ratio"); validação de ROIs → −8; letterbox
  (escalas em `+0x130`/`+0x138`, offsets em `+0x134`/`+0x13c`);
  despacho por formato: 5→5 `171a10`, 7→7 `171b70`, 2→2 `1718b0`
  (339 B cada); sem recorte ou dims iguais → `11d9d0` direto.
  AIGS: portões em ordem — handle `+0x180` == 0 → −12 ("Effect is
  not initialized"); src/dst null → −6 ("Source or destination
  image is null"); src.data == 0 → −6 ("Buffer is empty"); se não
  ligado (`+0x190 == 0` ou `+0x188 == 0`): bind once
  (`11e450` "SrcImage0"/"DstImage0", `11e5d0` "State", `13ce60`,
  `11e220(handle, 1)`); se ligado: `11d9d0(+0x188 → dst)`; dst.data
  == 0 → −6 ("Destination buffer is empty").
- **Correção de registro:** nenhuma lacuna nesta rodada (ver §0 do
  relatório da 29).
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e 7),
  5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.** Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA29.md`; nova seção
  §10.48. Abertos para a 30: os inicializadores `171ed0`/`172510`;
  o `13f270` por inteiro; o `143f00` no Ghidra e o `13d560`; os flags
  `+0x440` (Blur) e `+0x190` (AIGS); as funções `121fd0`, `133d70`,
  `12df60`, `12fc90`; o `121000`. OTA offline só com decisão do Tonny.

### 10.49 Trigésima rodada — os inicializadores `171ed0`/`172510` (correção à 29), o destrutor do manager, o `143f00` no Ghidra, o guarda de mutex, os flags `+0x440`/`+0x190`, os 4 chamadores do teardown e o find do mapa_2 (rodada 30)

- **Verificação de abertura:** as seções da rodada anterior existiam
  de fato — §10.48 (linha 6465), §4.31 (linha 3743), §7.31 (linha
  2779), totais 7.412 / 3.791 / 2.810 linhas. Sem lacuna para fechar.
  (A conferência final desta rodada está na §6 do relatório.)
  **Correção de registro:** a primeira redação desta linha citava
  §4.30/§7.30 e os totais 7.280 / 3.691 / 2.750 — números de antes
  da 29; os corretos são §4.31/§7.31 e 7.412 / 3.791 / 2.810.
- **A run CoreR30** (projeto `~/workspace/ghidra_proj_r30/ghidra_proj50`,
  script `DecompileAddrsR4` reutilizado, exit 0): 11 endereços —
  `171ed0`, `172510`, `13f270`, `143f00`, `13d560`, `121fd0`,
  `133d70`, `12df60`, `12fc90`, `121000`, `13c9c0` —
  `~/.cache/bc30/decompiled_r30.txt` (711 linhas, 11/11 funções,
  nenhuma `NO FUNCTION`). O `121000` (sem `pdata`) foi achado pelo
  Ghidra e lido também nos bytes do DLL.
- **Os inicializadores `171ed0`/`172510` (129 B cada) — CORREÇÃO à
  hipótese da 29:** cada um registra UM kernel só, não os 6
  lançadores do cluster. `171ed0`: `19f520()` → handle em
  `0x2c4df0`/`0x2c4df8`/`0x2c4e10`; `19f570(handle, 172370,
  "_Z15fastBlur_kernelPhiS_iiiiPfjjj", ...)`; `19f550`; `atexit
  (172350)`. `172510`: o mesmo molde (`0x2c4e18`/`0x2c4e20`/
  `0x2c4e38`); `19f570(handle, 172810,
  "_Z53simpleVignette_DarkenAlpha_OptEllParaboloidSeg_kernelPhiiifiiiiiif",
  ...)`; `atexit (1727f0)`. Ou seja: `172510` registra o kernel da
  vinheta DarkenAlpha com queda por parabolóide elíptico, não um
  resize. A tabela do CRT (`0x180229e88`–`0x18022a638`, 246 entradas)
  tem só esses 2 registradores no cluster. Os outros 5 lançadores
  (`171cd0`/`171dd0`/`1718b0`/`171a10`/`171b70`) são lazy-init: lançam
  via `call *%r10` com o `CUfunction` num global (`0x2c4de0`,
  `0x2c4dd0`, `0x2c4dc0`, `0x2c4da0`, `0x2c4db0`) e um contador
  (`0x2c4dc8` no `1718b0`); se desatualizado, chamam o resolvedor
  `1b39a4`. Os outros `19f570` do DLL: `1567e0` (15, composite),
  `ece10` (3.233 B, ~50, kernels YUV→RGB) e `de4e0` (2, mediafile_io).
- **O `13f270` (376 B, o destrutor do manager) por inteiro:** ordem
  `13ff10(manager+0xf8)` → loop na lista em `+0xc0` (por nó:
  `143cc0(manager, *(nó+0x18))` → `13f100(holder)` → `free 0x148`,
  `*(nó+0x18) = 0`) → `13fe50(manager+0xb8)` (limpa o mapa) →
  `143cc0(manager, *(manager+0xb0))` + `13f100` + `free 0x148`,
  `*(+0xb0) = 0` → `13f020(manager+0x110)` (destrói o vetor de
  `shared_ptr`: `lock xadd -1` no contador, deleter ou deleting dtor)
  → destruição dos nós do set (`569a0` + `free 0x28`) → `9c380
  (+0xb8)` → `1bacd4` (`_Mtx_destroy_in_situ`) em `+0x50` e `+0x00`.
  O 2º `13ff10` (site `13ef1c`) é do `13ee20` (construtor/reset,
  417 B), não do destrutor. **Correção ao descompilado do Ghidra:**
  o 2º `143cc0` leva o holder em `+0xb0` como 2º argumento (o
  Ghidra o perdeu; o assembly mostra `rdx = *(manager+0xb0)`).
  O `13f100` (356 B) desaloca as imagens em `+0x20`/`+0x60`,
  chama `234f0` em `+0x110`/`+0xa8` e destrói as strings em
  `+0xd8`/`+0xc0`.
- **O `143f00` (245 B) no Ghidra:** `(sub-nó, verbo)` — log
  `"[OFEFCT] <verbo> post-process node: <nome>"` (prefixo
  `"[OFEFCT] "` em `0x18022af28`; o nome é `param_1[1]`, o campo
  `+0x08`, o mesmo do `strcmp` `13cad0`); verbos `"Clearing"`
  (`13ff80`), `"Removed"` e `"Discarding"` (`1484b0`); depois
  `13c9c0`, slot 5, slot 0 com arg 1 (o deleting dtor roda sempre),
  e log do erro via `13f3f0` se o slot 5 falhou.
- **O `13d560` (376 B, o guarda de mutex) por inteiro:**
  `WaitForSingleObject(handle, 5000)` (importação `0x1802291b8`);
  retorno 0 → o guarda existe; falha → `"Wait for mutex failed "`
  (`0x180247b60`) + o código via `25bb0` e exceção. Chamado em 3
  lugares (`143d04`, `145912`, `146147`).
- **Os flags `+0x440` (Blur) e `+0x190` (AIGS) — quem seta e quem
  limpa:** as 3 vtables lidas no `.rdata` (AIGS `0x180247408`, Blur
  `0x180247520`, Resize `0x180247488`, 15 slots cada). Slot 12 =
  setar flag: Blur `13cdd0` (`*(+0x440) = dl; *(+0x10) = 0`),
  AIGS `13cdc0` (`*(+0x190) = dl`); chamado pelo `14d110` com
  `dl = 1` (4 sites: `14d922`, `14d9bc`, `14da15`, `14da72`), depois
  de testar o nome do sub-nó com o `strcmp` `13cad0` (pares
  Blur+GreenScreen, Blur+Relighting, GazeRedirection+Relighting) —
  e o `14d110` é o aplicador da máscara do AIGS (slot 11 seta
  `+0x188` no AIGS / `+0x140` no Blur; se `r14 == NULL`, loga
  `"AIGS mask is invalid"`). Slot 13 = reset: Blur `13c9a0`
  (zera `+0x140`, `+0x440`, `+0x10`), AIGS `13c980` (zera `+0x188`
  e `+0x190`), chamados via o reset `13c9c0` (53 B: `13ca00` esvazia
  o vetor em `+0x38`..`+0x40`; zera `+0x28`/`+0x60`/`+0x68`/`+0x12`;
  tail-call ao slot 13). **Não há limpeza por quadro:** o slot 9
  do AIGS (`159760`) recria o State e NÃO toca `+0x190`/`+0x188` —
  depois do primeiro bind, os quadros copiam `+0x188 → dst` até um
  reset. Bônus: slot 3 do Blur (`13cc50`) é o setter da força
  (`+0x130`/`+0x134`, de onde sai o raio); slot 3 do AIGS
  (`13cc40`) seta `+0x1d8`; slot 12 vizinho `13cde0` usa `xchg`
  em `+0x260` (classe não identificada). A função `251a0` também
  zera um byte em `+0x190`, mas ali `+0x188` é `std::string` —
  outra classe, não confundir. **Os dois flags nascem 0 nos
  construtores:** o ctor do Blur (`1397b0`, 456 B, 1 call site em
  `13be92`) zera `+0x440` (`xor %esi,%esi` em `1397f2`, `mov
  %sil,0x440(%rdi)` em `139942`) e fixa `+0x130 = 10.0f` /
  `+0x134 = 0.5f`; o ctor do AIGS zera `+0x180`/`+0x188`/`+0x190`.
  **Achado novo — o Blur embute um Resize:** no fim do ctor do
  Blur, `lea 0x2c8(%rdi),%rbx` (`1398f8`) aponta para um sub-objeto
  em `this+0x2c8` que recebe a vtable do Resize (`0x180247488`,
  string `"NvMaxine_NPP_RESIZE"`) — a vtable `0x180247488` ali não
  é a do Blur (a do Blur, `0x180247520`, é instalada em `1397d4`).
- **As 4 funções chamadoras:** `121fd0` (243 B, o reset do
  retarget: destrói o frame-gen `+0xf8` via `152e90`+`free` e o
  interpolador `+0xf0`, loga `"Resolution retarget reset frame
  generation pipeline for new output dimensions"` e recria via
  `125970` se `+0xe1`; 2 sites, ambos no `122460`, o retarget);
  `133d70` (378 B, o destrutor do compositor: `134290()` + 3
  mutexes + imagens + strings; sem `call` direto — só o `jmp` em
  `0x1802277c7`); `12df60` (853 B, o BG Stop Streaming: condvar
  com status 4 / erro −7505 / broadcast, join da thread BG
  (`+0x118`..`+0x124`), `122eb0` em `+0x618` se `+0x718`, releitura
  do vetor procurando o id 2 = Blur e copiando `+0x2a0`/`+0x2a4`
  para `+0x8c`/`+0x90` e `+0x908`/`+0x910`); `12fc90` (1.133 B, o
  Stop mestre FG+BG: join da thread FG (`+0x108`..`+0x114`, log
  `"Stopping frame processing thread."`), `122eb0` em `+0x3b8`,
  depois o bloco BG com `122eb0` em `+0x618` e log `"Stopping BG
  frame processing thread."`, libera `+0x878`/`+0x880` via
  `11d780`, limpa os mapas com `7d0c0` em `+0x28` e `+0xa8`; único
  call site `115172`, na `115130`, chamada pelo thunk `115280`).
- **O `121000` (0x9c bytes, o find do mapa_2) por inteiro:** FNV-1a
  padrão desenrolado sobre os 4 bytes da chave (base
  `0xcbf29ce484222325`, primo `0x100000001b3` — as 3 constantes
  testadas da 29 batem com o padrão); bucket `hash &
  *(mapa+0x30)`, entradas de 0x10 bytes, chave int em `nó+0x10`,
  próximo em `+0x08`; retorno do iterador (nó ou sentinela
  `*(mapa+8)`) em `*saída`. Chamadores: `126460` (4×) e `143190`
  (5×).
- **Contagem dos 8 originais sem mudança: 3 resolvidos (1, 5 e 7),
  5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.**
- **Abertos para a 31:** os 4 call sites do slot 12 fora do
  `14d110` (`dac30` com `dl = −1`, `19930a`, `1e0e95`,
  `207d00`); os campos `+0x2a0`/`+0x2a4` da entrada do Blur; o
  `13f3f0`; o 3º argumento do `11e450("SrcImage0")`; o chamador
  do `133d70` e a cadeia `115280` → `115130` → `12fc90`; o
  `13cde0`; o registrador `ece10`; os registradores dos 5
  lançadores lazy. OTA offline só com decisão do Tonny.

### 10.50 Trigésima primeira rodada — os 4 call sites do slot 12 fora do `14d110` (correção à 30), os campos `+0x2a0`/`+0x2a4` (fps do Blur + força do VSR), o logador `13f3f0`, Src/Dst do AIGS, o destrutor do compositor via `atexit`, o slot 12 do Relighting e o registrador YUV→RGB (rodada 31)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA31.md` (931 linhas). Run Ghidra CoreR31 (projeto `~/workspace/ghidra_proj_r31/ghidra_proj51`): 9/9 funções, 2.244 linhas, EXIT=0. Evidência em `~/.cache/bc31/`. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

**Ângulo 1 — os 4 call sites do slot 12 fora do `14d110` (CORREÇÃO à §3.0 da 30):** os 8 sites de `call *0x60` NÃO são todos o slot 12 dos efeitos. Só os 4 dentro do `14d110` são (Blur/AIGS/Relighting, com `dl = 1`). Os outros 4 são offsets `0x60` de OUTRAS vtables — ou um campo de função: (a) `0db7a1` (em `0dac30`, enumerador de tipos de mídia) = `IMFSourceReader::GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE = −1, MF_PD_DURATION = {6C990D33-BB8E-477A-8598-0D5D96FCD88A}, &PROPVARIANT)` — GUID confirmado no DLL e pela documentação pública (complemento); (b) `1993c6` (função real `1992b0`) = callback de função no campo `+0x60` do struct do resampler de áudio (interpolação por `ceil`, blocos de 0x80 bytes) — NÃO é vtable; (c) `1e0f5c` (função real `1e0de0`, abertura de fonte MF: `MFCreateSourceResolver` → `CreateObjectFromURL` → QI `{279A808D-AEC7-40C8-9C6B-A6B492C78A66}` = `IID_IMFMediaSource` → `MFRequireProtectedEnvironment`) = slot 12 do objeto-fonte MF com um struct de callback (`LAB_1801df4c0`); (d) `20941e` (em `207d00`, criação da instância de captura `[VIDSRC]`) = slot 12 do objeto de captura com um struct de 40 bytes. Nenhum deles seta flag de efeito. Lição: o offset `0x60` aparece em 4 interfaces com 4 assinaturas — "slot 12" não é um conceito único.

**Ângulo 2 — os campos `+0x2a0`/`+0x2a4` do registro de 0x2c0:** o registro é um registro GENÉRICO de parâmetros por efeito; cada tipo de nó mapeia os seus próprios parâmetros para os mesmos offsets fixos via os slots 3 (setter, registro → nó, marca sujo) e 4 (getter, nó → registro). Na entrada do Blur (id 2): `+0x2a0` = numerador e `+0x2a4` = denominador da fps (cadeia `12df60` → pipeline `+0x8c`/`+0x90`/`+0x908`/`+0x910`, com reset `+0x918 = 0`, `+0x920 = −1`, só se os dois forem != 0; espelho `12b5b0` com `+0x288`/`+0x28c` = 30/1; fórmula `12d180`). No SuperResolution: `+0x2a0` = int em `nó+0x188` (sem nome) e `+0x2a4` = float em `nó+0x18c` = **força do VSR (Video Super Resolution), padrão 0,5** (o validador `170ab0` loga `"[OFEFCT] Invalid non-finite VSR strength; using default: "` e fixa 0,5 se o float não for finito); o setter marca `nó+0x1b0 = 1` (sujo). O par do Blur (slot 3 = `13cc50`, slot 4 = `13ca80`, o getter começa em `nó+0x134`) ainda não foi descompilado — a leitura de fps é do lado do pipeline e aguarda a confirmação do lado do nó (32). O uso de `+0x900`/`+0x908`/`+0x910` no `ccc40` pertence a outro struct (contexto do escritor de arquivo) e não contradiz a leitura.

**Ângulo 3 — o `13f3f0` (235 B):** o logador de erro NvCV — `(código:int, mensagem)`: monta `"<msg> | NvCV_Status=<n> (<NvCV_GetErrorStringFromCode(n)>)"` e emite; não lança exceção nem retorna o código. Chamado pelo `143f00` com o código do slot 5 e pelo slot 6 do AIGS com −6.

**Ângulo 4 — o 3º argumento do `11e450` (stub lazy de `NvVFX_SetImage`):** Src ← `*(this+0x50)` (`"SrcImage0"`, em `15a1c1`), Dst ← `*(this+0x58)` (`"DstImage0"`, em `15a1de`). CORREÇÃO à §5 item 4 da 30 (que citava o endereço do setup da Dst com o nome da Src). O que vive em `+0x58` do AIGS continua sem identificação (32). O stub seguinte `11e510` tem o mesmo molde (outra função NvVFX, nome não lido).

**Ângulo 5 — o chamador do `133d70` e a cadeia `115280` → `115130` → `12fc90`:** NÃO há `call` direto ao `133d70`; só o `jmp` no thunk de 12 bytes em `0x1802277c0`, registrado no `atexit` (`1b31f4`) por 3 inicializadores lazy (`125b70` 1×, `12d360` 4×, `144a90` 1×) no molde de guarda CRT. O compositor é um singleton global em `0x1802c4620`, construído na primeira necessidade (`133b20`) e destruído só na saída do processo. O `115280` (60 B) é o wrapper destrutor da sessão; o `115130` (313 B) é o destrutor da sessão — libera `+0x3b0`, chama o `12fc90` (Stop mestre), destrói os mutexes, chama `terminate()` se os handles de thread `+0x110`/`+0x120` ainda estiverem setados. Chamadores do `115280`: `76d80`, `77742`, `7a790`, `7e120` (identidades para a 32) + o thunk ajustador `0x18021b4a0` (sem referência de 8 bytes no arquivo inteiro; quem salta para ele continua aberto).

**Ângulo 6 — o `13cde0`:** slot 12 do **Relighting** (vtable `0x1802479d0`, classe confirmada pela RTTI `.?AVNvMaxineStudioRelighting@@`, preset `"NvMaxine_EFFECT_STUDIO_RELIGHTING"`, objeto de `0x358` bytes no factory `13bbc0`): troca atômica (`xchg`) do byte em `+0x260` pelo `dl`, retorna 0. O trio de setters (Blur `+0x440`, AIGS `+0x190`, Relighting `+0x260`) tem o mesmo formato; só o do Relighting é atômico.

**Ângulo 7 — o registrador `0xece10` (3.233 B) e o `1b39a4`:** o `ece10` registra a família de conversão YUV→RGB — 49 kernels (`YuvToRgb`/`Yuv422ToRgb`/`Yuv444ToRgb` × uchar/ushort × RGBA32/BGRA32/RGB24/BGR24/RGBA64/BGRA64, mais as variantes Planar) + 1 `RgbToYuvKernel` (só BGRA64) + 3 constantes (`matYuv2Rgb`, `matRgb2Yuv`, `yuvOffsets`) — com o handle do módulo em dois globais (`0x1802c30d0`/`0x1802c32c8`). CORREÇÃO (à §3.7 item 4 da 30 e à §3.7 da 31): o `1b39a4` NÃO é "o resolvedor CUDA" nem "o resolvedor lazy genérico" — é o guarda CRT `_Init_thread_header` (104 B, TLS `%gs:0x58`, contador em `0x1802ad714`); o `GetProcAddress` vive no bloco guardado de cada chamador; os lançadores `0xebxxx` não usam o `1b39a4` (a resolução preguiçosa vive dentro do cudart).

**Método novo — RTTI por RVA32:** os COLs neste binário guardam RVAs de 32 bits (não ponteiros de 64 bits): `COL+12` = RVA do TypeDescriptor, nome em `+16`. Verificado: GazeWarp → `.?AVNvMaxineGazeWarp@@`; Relighting → `.?AVNvMaxineStudioRelighting@@`; SuperResolution → `.?AVNvMaxineSuperResolution@@` (vtable `0x180247a78`, slot 3 = `170c30`, slot 4 = `16ee10`, slot 9 = `128680` — o mesmo do Resize).

**v0.4 (novo):** cada entrada de efeito precisa do par getter/setter por tipo (slots 3/4) com flag de sujo; todo float de parâmetro precisa do validador (não-finito → log + padrão); "slot 12" não é um conceito único — cada classe tem o seu setter; o compositor segue o molde construir-no-primeiro-uso / destruir-na-saída; a conversão YUV→RGB precisa da tabela (matriz 3×3 + offsets), não de um conversor único.

 §10.50. Abertos para a 32: o par do Blur (`13cc50`/`13ca80`); o int do SuperRes (`+0x188`); o `+0x58` do AIGS; as 4 chamadoras do `115280` e quem salta para o thunk ajustador `0x18021b4a0`; confirmar o IID `{279A808D...}` no `mfobjects.idl`; o stub `11e510`. **Resolvido na própria 31:** o GUID `{6C990D33...}` é o `MF_PD_DURATION` (a duração do arquivo, lida pelo `0dac30` via `GetPresentationAttribute`). **Consolidação:** o relatório da 31 foi escrito por dois agentes em paralelo e fundido numa só versão (§§0–6, 3.0–3.8, sem duplicatas) — não há mais duas §§3.1. OTA offline só com decisão do Tonny.

### 10.51 Trigésima segunda rodada — o par do Blur (força com sentinela −1,0 e raio = força×14+1), o int do SuperRes (nível de qualidade do VSR), o slot 2 do AIGS por inteiro (Mode + CudaGraph 0), as 4 chamadoras do `115280`, o stub `NvVFX_SetObject` e os dois GUIDs (rodada 32)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA32.md` (531 linhas). Runs Ghidra CoreR32 (projeto `~/workspace/ghidra_proj_r32/ghidra_proj52`): 11/11 funções, 2.217 linhas, EXIT=0; CoreR32b (projeto `~/workspace/ghidra_proj_r32/ghidra_proj52b`): 1/5 funções (`158620`, 687 linhas) + 4× "NO FUNCTION AT" (`24290`, `278c0`, `45ef0`, `33a40` — o Ghidra não criou função nesses 4 inícios do `pdata`). Evidência em `~/.cache/bc32/`. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

**Ângulo 1 — o par do Blur `13cc50`/`13ca80` (slots 3/4, vtable `0x180247520` confirmada no DLL):** slot 3 lê `registro+4` como float; se `== −1.0f` → força 0,5 (padrão); senão `clamp(f, 0, 1.0)`; `nó+0x130 = força × 14.0 + 1.0` (raio, 1–15) — **CORREÇÃO C10 (33):** o `+0x130` só é escrito no caminho não-sentinela; no sentinela, mantém o valor anterior; `nó+0x134 = força`; `nó+0x10 = 0`; retorna 0. Slot 4 devolve só `nó+0x134` para `registro+4` (o raio é derivado, não é parâmetro). Fecha o ângulo 2 da 31 dos dois lados (pipeline E nó): o registro de 0x2c0 é genérico por tipo — o Blur usa `+4` para a força e `+0x2a0`/`+0x2a4` para fps num/den. **CORREÇÃO à §3.5 item 4 da 31 (origem × destino):** o quarteto `(largura, altura, fps_num, fps_den)` da ENTRADA está em `+0x298`/`+0x29c`/`+0x2a0`/`+0x2a4` (`piVar[0xa6..0xa9]`, `0xa6×4 = 0x298`); o `+0x280..+0x28c` é o DESTINO no pipeline (`12d180` copia a entrada para o pipeline). A conclusão (fps num/den em `+0x2a0`/`+0x2a4`) não muda.

**Ângulo 2 — o int do SuperRes em `+0x188` (RESOLVIDO):** é o **nível de qualidade do VSR** (int) — prova: o slot 6 (`16f5e0`, Run por quadro, 5.317 B) loga `"Setting VSR quality level to: "` + `*(int)(nó+0x188)` e chama `11e750(handle, "QualityLevel", *(int)(nó+0x188))`. O mesmo slot 6: se o flag sujo `+0x1b0 != 0`, valida a força `+0x18c` via `170ab0` (não-finito → 0,5), loga `"Setting VSR strength to: "`, chama `11e390(handle, "Strength", *(float)(nó+0x18c))` e limpa o flag (`+0x1b0 = 0`); guardas: handle `+0x180` == 0 → erro −12 (`"Super Resolution effect not initialized"`); `+0x50`/`+0x58` NULL → `"Must set source and destination buffers"`; depois `11e220(handle, 1)` = Run do efeito. Slot 1 (`16e930`): cria o seletor `"VideoSuperRes"` via `11dce0` em `+0x180`. Slot 2 (`16ee30`): guarda o stream em `+0x18`, copia o preset, cria se não existe, senão `CudaStream` + Load — o mesmo molde do GazeWarp, sem ModelDir nem parâmetros no configurar (qualidade e força vão pelo caminho sujo do slot 6).

**Ângulo 3 — o que vive no `+0x58` do AIGS (RESOLVIDO EM PARTE):** `+0x58` = ponteiro da imagem de destino (Dst); `+0x50` = Src (relido da §3.1 da 31). Slot 11 do AIGS (`13cb00`): `*(nó+0x188) = param_2` — o `+0x188` do AIGS é um ponteiro (a imagem em cache). Cuidado: o `+0x188` do SuperRes é outra coisa (int, qualidade) — mesmo offset, tipos diferentes por classe. **Quem escreve o `+0x58` continua sem identificação:** o slot 2 do AIGS (`158620`, descompilado na CoreR32b) NÃO escreve `+0x50`/`+0x58`, e o executor `1478c0` (23) também não (varredura: zero ocorrências). **CORREÇÃO C9 (33):** o executor `1478c0` ESCREVE o `+0x50` uma vez (0x147d55, nó 0) — a varredura da 32 errou para o `+0x50` (para o `+0x58` estava certa: só leitura). **RESOLVIDO na 33 (item 59):** quem escreve o `+0x58` é o ligador do grafo `1453e0`/`149c80`. Candidatos: frame-gen `153020`/`151410`, alimentador `12d360`, roteador `144d80`, `13c720`.

**Ângulo 4 — as 4 chamadoras do `115280` (RESOLVIDO EM PARTE):** nenhuma está em nenhuma vtable deste DLL (zero referências de 8 bytes) — são funções internas. `76d80` (46 B) = destruidor do holder de 8 bytes (chamado via thunk `0x18021b5d0` — **CORREÇÃO C13 (34):** `0x21b5de` é o `jmp` dentro do thunk `0x21b5d0`, não um thunk). `774e0` (função real por trás do site `77742`, 659 B no `pdata`) = destruidor do objeto dono da sessão — vetores `+0x800`–`+0x890`, `shared_ptr`s, mutexes, `24e10`/`22260`/`23170`, sessão em `+0x338` via `115280` + `free`, holder EMBUTIDO em `+0x40` via `115280` (sem `free`); chamado de `0x18024290` (2.225 B) e via thunk `0x180217e30` (ajuste `+0x2668`). `7a790` (58 B) = "fechar sessão" (zera `+0x338`, destrói, libera); chamado de `0x180278c0` (392 B) e `0x18045f50` (1.564 B) — **CORREÇÃO C4 (33):** a função de 1.564 B é a `45f50`; a `45ef0` tem 85 B. `7e120` (1.879 B) = "substituir sessão / aplicar nova combinação de efeitos" — `76000` por entrada, `77c80`, holder novo em `+0x338`, `76bc0`, `1154a0` (initVideoProcessorOffline), `115370`, zera o quarteto do Blur e chama o callback em `+0x3c0` para preenchê-lo, `115520` (setEffectCombinations); chamado de `0x18033a40` (2.682 B). Os nomes das 4 chamadoras de 2º nível — RESOLVIDO EM PARTE na 33: `33a40` = `InitLocalProcessorOffline`, `278c0` = rollback dele, `45f50` = `StopProcessMediaFile`; `24290` NÃO é chamadora do `115280` (**CORREÇÃO C5:** o ponto 0x24a67 chama o `774e0`). Nomes de `76d80`/`77742`/`45ef0` continuam DESCONHECIDOS (R34-2/R34-3).

(ESPÚRIO — ver C12) **Ângulo 5 — a tabela de thunks e o `0x18021b4a0` (RESOLVIDO EM PARTE):** o thunk é um thunk ajustador MSVC (`mov 0x30(%rdx),%rcx; add $0x40,%rcx; jmp 0x180115280`). A tabela em `.rdata` (VA `0x1802867d5`–`0x18028689b`) tem 48 registros de 5 bytes (`0x2e` + RVA32), em ordem crescente, cobrindo os thunks `0x21b280`–`0x21b5d0` (passo `0x20`), com o `0x21b4a0` no índice 36. Nenhuma referência de 8 bytes a nenhum thunk existe no arquivo — o thunk só é alcançável por chamada virtual através de uma vtable que NÃO está neste DLL. NÃO é tabela CFG (`DllCharacteristics = 0x160`, `GUARD_CF` desligado). Identidade da tabela e quem a referencia continuam abertos (33). **NÃO CONFIRMADO na 33:** nenhuma referência ao VA `0x1802867d5` no Core DLL — ver R34-1. **CORREÇÃO C12 (Rodada 34):** P3 ESPÚRIO — o VA estava errado por 0x200; o início real da primeira série é `0x1802865d5`; são 45 registos em 3 séries dentro do fluxo xdata do `__CxxFrameHandler4`, não uma tabela de thunks; nada referencia nenhum dos dois VAs em nenhum dos 6 módulos.

**Ângulo 6 — o stub `11e510` (RESOLVIDO):** é o stub lazy de **`NvVFX_SetObject`** — prova dupla: string `"NvVFX_SetObject"` em `0x1802449d8` (a do `11e450` é `"NvVFX_SetImage"` em `0x1802449c8`) e o próprio descompilado mostra `GetProcAddress(hModule, "NvVFX_SetObject")` via `11cac0`, com o mesmo molde de guarda (`1b39a4`/`1b3944`, guarda `0x1802c4560`, ponteiro `0x1802c4558`, −11 se não resolvido).

**Ângulo 7 — os dois GUIDs (RESOLVIDOS):** IID `{279A808D-AEC7-40C8-9C6B-A6B492C78A66}` = **`IID_IMFMediaSource`** (confirmado no `mfidl.idl` do Wine e do MinGW-w64 — **não** no `mfobjects.idl`, que o `mfidl.idl` importa; o item 5 da §5 da 31 citava o arquivo errado). GUID `{6C990D33...}` = `MF_PD_DURATION` — **confirmação independente** da §3.4.1 da 31 (que já o identificava), com segunda fonte pública e releitura no DLL em `0x18023ac70`; o `0dac30` lê a duração do arquivo via `IMFSourceReader::GetPresentationAttribute(0xFFFFFFFF, MF_PD_DURATION, &PROPVARIANT)`.

**Ângulo 8 — o par do AIGS `13cc40`/`13ca70` (slots 3/4, só no assembly, RESOLVIDO):** slot 3 copia 1 byte de `registro+1` para `nó+0x1d8`; slot 4 devolve. O byte `+0x1d8` é o parâmetro **`"Mode"`** do efeito GreenScreen — o slot 2 (`158620`) chama `11e750(handle, "Mode", (char)nó+0x1d8 != 0)` (string `"Mode"` em `0x180248ab8`; erro → `"Error setting the mode"`). A semântica do Mode (0/1 = quê) continua aberta.

**Ângulo 9 — o slot 2 do AIGS `158620` por inteiro (RESOLVIDO):** mutex `+0x130`; handle == 0 → slot 1 (`"Error creating g_s effect"`); ModelDir do preset se não vazio (`"Error setting the model path"`); Mode de `+0x1d8`; **`"CudaGraph" = 0`** (`"Error setting CUDA graph for aigs:"` — desligado também no AIGS); stream em `+0x18`; `"CudaStream"`; Load (`"Error loading g s effect"`); estado de saída: se `+0x1e0 != 0` → `11ded0` + zera; libera `+0x1e8`; `11dc30(handle, &local)` → `+0x1e0`; `malloc(8)` → `+0x1e8` (falha → erro −6 `"Buffer is empty"`); destrava e retorna. Mesmo molde do GazeWarp (criar → ModelDir → parâmetro próprio → CudaGraph 0 → stream → Load), com o parâmetro próprio sendo o "Mode".

**v0.4 (novo):** força de efeito como float 0–1 com sentinela −1,0 → padrão 0,5, clamp, valor derivado guardado à parte (raio = força×14+1) e getter que só devolve o parâmetro; par (qualidade int + força float) com caminho sujo — só reaplicar no Run com flag sujo, com log "Setting ... to: " antes de cada setter por nome, e limpar o flag depois; trocar a combinação de efeitos = criar sessão nova e destruir a velha, nunca trocar dentro da sessão viva; configurar de cada efeito na mesma ordem (criar → ModelDir → parâmetro próprio → CudaGraph desligado → stream → Load) com o estado de saída liberado e realocado a cada reconfiguração; duração do arquivo via `GetPresentationAttribute` com índice `0xFFFFFFFF` e chave `MF_PD_DURATION`.

 §10.51. Abertos para a 33: quem escreve o `+0x58` (Dst) do AIGS (candidatos: frame-gen `153020`/`151410`, alimentador `12d360`, roteador `144d80`, `13c720`); os nomes das 4 chamadoras do `115280` (`24290`, `278c0`, `45ef0`, `33a40` — criar as funções à mão no Ghidra ou ler o assembly); a identidade da tabela de 48 registros em `.rdata` (VA `0x1802867d5`) e quem referencia o início dela; a semântica do "Mode" do GreenScreen; os nomes dos stubs lazy `11e750`/`11e390`/`11e220`/`11e2d0`/`11e170`/`11dce0`/`11e690`/`11dc30`/`11ded0` (candidatos por string de erro vizinha). OTA offline só com decisão do Tonny.


### 10.52 Trigésima terceira rodada — o ligador do grafo escreve o `+0x58`, os nomes do modo offline, o "Mode" booleanizado, os 9 stubs lazy, o Load Config e a correção do raio do Blur (rodada 33)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA33.md` (853 linhas). Ferramentas: `objdump`/`strings`/Python + Craft Anything CLI v0.6.1 Clean Room (recusa de `core-target-open`/`core-archive-show`); Ghidra 12.2 + JDK 25 instalado durante a rodada (projeto `ghidra_proj_r33`, Core analisado em 4m02s, smoke test 4/4 MATCH com a 32). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

**Ângulo 1 — P1, o escritor do `+0x58` (item 59, RESOLVIDO):** o ligador do grafo por quadro, em dois lugares — `1453e0` (4.198 B, 0x1458b0) e `149c80` (6.885 B, 0x14a349, 0x14b06c/0x14b080) — a partir das entradas de ligação de 0x18 bytes (`+0` = Src, `+8` = Dst, `+0x10` = byte de flag). O `1453e0` liga o nó (`+0x11` = 1, `+0x13` = 0), escreve Src/Dst e chama `13d560` + o roteador `144d80`; no erro, Src = Dst = NULL. O `149c80` liga os buffers ele mesmo; o Dst do nó atual vira a Src do próximo (encadeamento, 0x14b06c/0x14b080). **CORREÇÃO C15 (34):** o `149c80` NÃO chama o `1453e0` — as chamadas em 0x14bb67/0x14bb98 estão na função seguinte `14b770` e têm o `149c80` como alvo; os 4 sítios reais do `1453e0` são 0x1467f7/0x146829 (em `146450`) e 0x149672/0x1496af (em `149230`). Escritores de reserva do `+0x50` (só Src): `147700` (0x1477ce/0x14781a/0x147841/0x147857) e `1478c0` (0x147d55, nó 0). Os 4 candidatos da tarefa não escrevem: `153020` é um inseridor de mapa da fila do frame-gen (738 B, log "Frame-gen pipeline: queue full (worker behind), dropping oldest queued frame"); `151410` é o Run do processador do frame-gen (930 B, multiplicador 2–4 em `+0x1a8`); `12d360` é o alimentador de quadros (1.698 B); `13c720` atribui o preset na entrada do mapa do nome do efeito (69 B) — **CORREÇÃO C16 (34):** não é um removedor de mapa (chama `138a00` para achar a entrada e `007f00` para atribuir a string). Método: varredura de todas as escritas `mov …,0x58(%reg)` no `core_dis.txt` (389 ocorrências, agrupadas por função via `.pdata`).

**Ângulo 2 — P2, as chamadoras do `115280` (itens 60–63, RESOLVIDO EM PARTE):** o `115280` (60 B) destrói e libera um objeto de 0x928 bytes (`115130` + `free`). Chamadores diretos (4 funções, 6 pontos): `76d80` (46 B, holder de 8 bytes), `77742`/`774e0` (659 B, destruidor com contagem de referência, `lock xadd -1` em `+0x7d8`), `7a790` (58 B, libera `this+0x338`), `7e120` (1.879 B, `initVideoProcessorOffline` — nome provado pelas strings de log). 2º nível (nomes provados por strings de log): `33a40` (2.682 B) = `InitLocalProcessorOffline` (item 60); `278c0` (392 B) = rollback dele (item 61, zera `+0xf568`/`+0xf572`–`+0xf575`); `45f50` (1.564 B) = `StopProcessMediaFile` (item 62); `24290` (2.225 B) NÃO é chamadora (item 63, destruidor do objeto principal, nome DESCONHECIDO). `76d80`, `77742`, `33a40` e `24290` têm zero chamadores diretos no DLL e não aparecem em nenhuma vtable do `.rdata` nem nas 38 exportações — entrada provável por vtable COM fora do Core (R34-2). **CORREÇÃO C14 (34):** a nota "zero chamadores" da 33 só cobriu instruções `call` — há entradas via `jmp` (thunk `0x21b5d0` → `76d80`), `je` (`774e0` → `77742`) e `lea` (`33a40`, em 0x3c7de).

(ESPÚRIO — ver C12) **Ângulo 3 — P3, a tabela de thunks (NÃO CONFIRMADO):** zero referências ao VA `0x1802867d5` no Core DLL (zero lea/call/jmp, zero RVA32 `d5 67 82 00` no arquivo inteiro, zero relocações na faixa `0x286000`–`0x288000`); o conteúdo do VA é dado denso empacotado, não ponteiros nem `jmp`. Hipóteses: o endereço veio de outro módulo, ou foi lido errado na 32 (R34-1). **CORREÇÃO C12 (34):** P3 FECHADO COMO ESPÚRIO — ver §10.53 (item 82).

**Ângulo 4 — P4, o "Mode" do GreenScreen (item 64, RESOLVIDO):** enum 0–3 no SDK público (`NVVFX_MODE`: bit 0 = Qualidade/Performance, bit 1 = cadeira em primeiro plano/fundo; modo 0 é o padrão), mas o call site do AIGS booleaniza (`setne` em 0x158c29): só 0 e 1 chegam ao `NvVFX_SetU32` (`11e750`). A string `"Mode"` (0x180248ab8) é compartilhada por 3 efeitos — AIGS, frame-gen (`14e590`) e Relighting (`16ac60`) — cada um com o seu significado (no Relighting, 0/1 booleanizado, sem eixo de cadeira). **CORREÇÃO C11 (34):** `16ac60` é o slot 2 do Studio Relighting (vtable `0x1802479d0`), não do SuperRes; o verdadeiro slot 2 do SuperRes é `16ee30`, sem chamada SetU32 e sem "Mode"; o controlo de qualidade do SuperRes é `"QualityLevel"` no slot 6 (`+0x188` bruto). Quantos valores os outros dois passam não foi verificado (R34-4).

**Ângulo 5 — P5, os stubs lazy (itens 65–73, RESOLVIDO):** cada stub resolve o ponteiro com `11cac0` + `GetProcAddress` (IAT `0x1802291e8`), guarda num slot global e dá `jmp *%rax`. Tabela: `11e750` = `NvVFX_SetU32` (12 chamadores), `11e390` = `NvVFX_SetF32` (8), `11e220` = `NvVFX_Run` (8), `11e2d0` = `NvVFX_SetCudaStream` (7), `11e170` = `NvVFX_Load` (9), `11dce0` = `NvVFX_CreateEffect` (8), `11e690` = `NvVFX_SetString` (4), `11dc30` = `NvVFX_AllocateState` (4), `11ded0` = `NvVFX_DeallocateState` (5). Re-checados: `11e450` = `NvVFX_SetImage` (22 chamadores), `11e510` = `NvVFX_SetObject` (2). O `11e170` tem um caminho extra com duas importações (`*0x180229280`, `*0x1802291a8`) não verificadas (R34-5). A tabela completa de 20 nomes NvVFX/NvCVImage está em `.rdata` 0x180244900–0x180244ac0 (R33-B1; os demais nomes ficam para R34-6).

**Ângulo 6 — Load Config (item 74, RESOLVIDO, correção C8):** o diretório existe (entrada `a`, RVA `0x266a50`, 312 bytes = 0x138): `SecurityCookie` = `0x1802ad708`, `GuardCFCheckFunctionPointer` = `0x180229e60`, `GuardCFDispatchFunctionPointer` = `0x180229e70`, `GuardXFGCheckFunctionPointer` = `0x180229e68`, `GuardFlags` = `0x100`, `VolatileMetadataPointer` = `0x18026f244` — mas `GuardCFFunctionTable` = 0, `GuardCFFunctionCount` = 0 e `DllCharacteristics` = `0x160` (sem o bit GUARD_CF 0x4000). Conclusão da 32 ("CFG desligado") continua valendo, pelo motivo certo. Seções do DLL re-lidas: `.text` 0x1000 (0x2277dc), `.rdata` 0x229000, `.data` 0x2ac000, `.pdata` 0x2dd000 (0xfb58, 5.362 funções), `.nv_fatb` 0x2ed000 (0x3f3e0, fatbin CUDA), `.nvFatBi` 0x32d000, `.rsrc` 0x32e000, `.reloc` 0x33a000 (3.316 entradas).

**Ângulo 7 — Blur, correção do raio (item 75, C10):** em `13cc50` (106 B), o `+0x130 = força×14+1` só é escrito no caminho não-sentinela (0x13cc9e); no caminho do sentinela (força −1,0 → 0,5, 0x13cc69–0x13cc71) o código salta direto para `movss → +0x134` (0x13cca6) sem reescrever o `+0x130` — o raio mantém o valor anterior. Constantes conferidas: −1,0f em 0x18023208c, 0,5f em 0x18023e34c, 14,0f em 0x180247af8, 1,0f em 0x180232038.

**Correções C4–C10 à rodada 32 (aplicadas também nos trechos antigos, §10.51):** C4 — `45ef0` tem 85 B, não 1.564 B (a de 1.564 B é a vizinha `45f50`); C5 — o ponto 0x24a67 chama o `774e0`, não o `7a790`; C6 — o ponto 0x33b44 chama o `7e120`, não o `7a790`; C7 — o `115280` tem 4 chamadores diretos (6 pontos), não 1; C8 — há Load Config; C9 — o executor `1478c0` escreve o `+0x50` uma vez (0x147d55); C10 — o raio do Blur só vale no caminho não-sentinela.

**Bônus (R33-B1–B12):** tabela NvVFX completa (20 nomes); frame-gen com `InputWidth`/`InputHeight`/`Mode`/`DstImage0`/`FrameMultiplier`/`SrcImage0`/`SrcImage1`/`ShotChange` (duas entradas, multiplicador 2–4, fila com worker); checagem de contagem do grafo (`"Post-process graph binding count does not match node count"`); OpenCV 4.10 + `nvcuvid.dll` + `nvEncodeAPI64.dll` no Core; efeito `"NvMaxine_EFFECT_VIGNETTE"`; skill/MCP no produto (19 entradas em `skills/nvidia-broadcast/`); `NvBroadcastMCP.exe` + `NvTelemetry64.dll` + OTA utility; câmera virtual e VAD; UI Electron (210.908.272 bytes + `app.asar` 109.414.492 bytes, 56 idiomas); contador com teto de 300 em `151410` (0x1802c49f4/0x1802c49f8); `.nv_fatb` (fatbin CUDA embutido).

**v0.4 (novo):** ligador explícito Src→Dst por quadro; ordem do slot 2 como checklist de inicialização; "Mode" como booleano qualidade/performance; repetir o último quadro se estourar os 33 ms; modo offline valida o teste primeiro em vídeo gravado.

 §10.52. Abertos para a 34: R34-1 — a fonte do VA `0x1802867d5` nos outros módulos (ou fechar o P3 como endereço espúrio); R34-2 — o ponto de entrada de `76d80`/`77742`/`33a40`/`24290` fora do Core; R34-3 — o papel exato do `45ef0` (85 B) e o chamador `5ffbd`; R34-4 — os valores de "Mode" do frame-gen e do SuperRes; R34-5 — as duas importações extras do stub `11e170`; R34-6 — os outros nomes NvVFX/NvCVImage; R34-7 — o contador com teto de 300 em `151410`. OTA offline só com decisão do Tonny.

### 10.53 Trigésima quarta rodada — P3 espúrio fechado, entradas dos ajudantes, Mode do frame-gen, 27 stubs lazy, contador 300 e descompilações do Ghidra (rodada 34)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA34.md`. Três frentes em paralelo (Parte A: R34-1/R34-2; Parte B: R34-4 a R34-7; Parte C: Ghidra + varredura de verificação). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

**Ângulo 1 — P3, a tabela de thunks (FECHADO COMO ESPÚRIO, item 82, CORREÇÃO C12):** o VA `0x1802867d5` da 32 estava errado por exactamente 0x200 — o início real da primeira série de registos é o ficheiro `0x2851d5` = VA `0x1802865d5`. São 45 registos em 3 séries (15+19+11), RVAs `0x21b280`–`0x21b440`, `0x21b480`–`0x21b5d0`, `0x21b610`–`0x21b850`, passo 0x20, primeiro byte `0x2e` + RVA32; `0x21b4a0` é o 37º registo em ordem de ficheiro. Vivem dentro do fluxo xdata do `__CxxFrameHandler4` (102 unwind infos em RVA 0x286000–0x287000), não são uma tabela de thunks chamável; nada referencia nenhum dos dois VAs em nenhum dos 6 módulos extraídos. Verificado byte a byte (parse dos registos, aritmética VA↔ficheiro, `je 0x180077742` em 0x776f3, `jmp 0x180076d80` em 0x21b5de, `lea → 0x180033a40` em 0x3c7de, referências `0x2b2f70`/`0x2269d0`, thunks em `0x21b280`/`0x21b850`).

**Ângulo 2 — entradas dos ajudantes de 1º nível (itens 83–85, CORREÇÃO C14):** `76d80` via thunk ajustador `0x21b5d0` — quem chama o thunk continua DESCONHECIDO. `77742` via `je` de `774e0` em 0x776f3 (cadeia: stub `0x2269d0` → `24290` → `774e0` → `77742` → `115280` ×2). `24290` = destrutor do objecto global em `.data` `0x2b2f70`, via stub `atexit` `0x2269d0`, roda na saída do processo/DLL — nome DESCONHECIDO. `33a40` (`InitLocalProcessorOffline`): cadeia completa — export `NVMXNCLT_SetObject` (`0x9ab0`) → `0x5b170` (despachante) → `0x39f20` (`ProcessMediaFile`) → `lea` em 0x3c7de → factory `0x12b50` (ponteiro em `+0x168` de um worker de 0x170 B) → `_beginthreadex` → thread proc `0x16640` (`call *%r12` em 0x167c9). **CORREÇÃO C14 à 33:** a nota "zero chamadores" só cobriu instruções `call` — há entradas via `jmp`/`je`/`lea`. **Quem carrega o Core continua DESCONHECIDO:** nenhum dos 5 módulos extraídos importa o `NvBroadcastCore.dll` (nem estático, nem delay-import, nem string do nome) — provável addon `.node` no Electron, caminho dinâmico, ou outro DLL do instalador. **RESOLVIDO NA 35 (item 92):** o carregador é o addon `.node` `NvBroadcastBackendComm.node` — ver §10.54.

**Ângulo 3 — Mode do frame-gen e do SuperRes (itens 76–78, CORREÇÃO C11):** mapa do frame-gen 0→0, 2→2, senão→1 — modos 0, 1, 2 chegam ao NvVFX, 3 nunca. `16ac60` NÃO é SuperRes — é o slot 2 do Studio Relighting (vtable `0x1802479d0` = [`13b8a0`, `16a470`, `16ac60`, `16e570`, `00fec0`]; slot 1 `16a470` cria "Relighting" + "GreenScreen"); o verdadeiro slot 2 do SuperRes é `16ee30` (vtable `0x180247a78` = [`13b990`, `16e930`, `16ee30`, `170c30`, `16ee10`, `16edb0`, `16f5e0`]), sem chamada SetU32 e sem Mode; o controlo de qualidade é `"QualityLevel"` no slot 6 (`+0x188` bruto). Mode do Relighting: `+0x264` booleanizado (0/1); handle do GreenScreen = constante 2 — o Mode 2 só é alcançável aí. **Mode 3 inalcançável em todo o DLL.**

**Ângulo 4 — stub Load e família lazy (itens 79–80):** `11e170` importa ainda KERNEL32 `SetDllDirectoryW` (repõe a busca de DLLs no directório Maxine) e `GetLastError` (só se `SetDllDirectoryW` devolver 0, valor descartado). Os 20 nomes NvVFX/NvCVImage resolvem-se pelo seu próprio stub lazy; mais 5 stubs lazy fora da tabela — a família completa é **27**. **C91 (40): a família completa é 64, não 27 (27 NvVFX/NvCVImage + 13 NvAR + 24 cu); `NvCVImage_Alloc` tem 98 sítios/37 funções e `NvCVImage_Dealloc` 148/61, não 20; a tabela falhou `NvVFX_SetImage` (22 sítios) e `NvVFX_SetObject` (2 sítios) — a sub-família NvVFX/NvCVImage é 27, não 25; a aritmética `20 + 5 = 27` é inconsistente (20 + 5 = 25).**

**Ângulo 5 — contador 300 do frame-gen (item 81):** em `151410` conta entradas no ramo de re-inicialização (não quadros); o log só dispara quando o contador B==1, uma vez por cada 300 re-inits; nada pára ou repõe no tecto. **CORREÇÃO C18 (35):** o contador A é guardado em registro+0x75a8 mas nunca é formatado — ver §10.54 (item 101).

**Ângulo 6 — Ghidra: descompilações e verificação (itens 86–91):** `151410` (Run do frame-gen, 930 B: multiplicador 2–4, recarrega se as dimensões mudam, contador 300 em `0x1802c49f8`, callback por quadro com timestamps em ns); `12d360` (alimentador FG, 1.695 B: "FG Start Streaming", catch-up do BG com tecto de 100 tentativas); `144d80` (roteador, 1.617 B: despacho por nome em 8 efeitos, GazeWarp → `graph+0x949`, Relighting regista-se 2×); `141e80` (construtor de grafo, 449 B, 0x148 B); `142050` (alocador de grafo, 816 B, valida a camada de saída); `167230` (slot 5 do GazeWarp, 101 B: liberta o handle `+0x150` via `155000`). `1453e0`/`149c80`/`774e0`/`7e120` confirmados (MATCH): **segundo laço no `1453e0`** (0x146102–0x146184, cadeia-padrão sem tabela de ligações — Src = Dst anterior, Dst = `graph+0x20` / `graph+0xa0` no último nó) e chamada ao slot 10 (`*0x50`) depois de cada ligação no `149c80` (caminho de retarget, "Initializing/Reinitializing resolution-sensitive node after output retarget"). `774e0` cai em `77742` (sem `ret` próprio, epílogo partilhado em 0x779d5). **Varredura de verificação 6/6:** sentinela do raio do Blur; `45ef0`=85 B / `45f50`=1.564 B; executor `1478c0` escreve `+0x50` uma vez (0x147d55), zero `+0x58`, uma leitura `+0x58` (0x147e2f); Load Config (RVA `0x266a50`, 312 B, `DllCharacteristics 0x160`, CFG desligado); vtable do AIGS (9 slots); vtable do GazeWarp (slots 2/5/6 + slot 10 `0x180031770` devolve 1, o slot 10 do AIGS `0x180011030` devolve 0).

**Ângulo 7 — correcções C15–C17 (à 33):** C15 — o `149c80` NÃO chama o `1453e0` em 0x14bb67/0x14bb98; essas chamadas estão em `14b770` (2.615 B) e têm o `149c80` como alvo; os 4 sítios reais do `1453e0` são 0x1467f7/0x146829 (em `146450`) e 0x149672/0x1496af (em `149230`). C16 — o `13c720` NÃO é um removedor de mapa: atribui o preset na entrada do mapa do nome do efeito (`nó+0xf0`, via `007f00` = atribuição de string). C17 — rótulo do Ghidra `_Mtx_destroy_in_situ` em `1bacd4` está errado (não é erro da 33; o assembly mostra `call 0x1801bacd4` nos 9 sítios).

  §10.53. Abertos para a 35: quem carrega o Core e chama os seus exports; quem chama o thunk `0x21b5d0` (`76d80`); o nome de `24290`; a gama a montante de `"QualityLevel"` do SuperRes; o prefixo de log de R34-7; a nota do JDK em `SETUP_GHIDRA.md`. OTA offline só com decisão do Tonny.

### 10.54 Trigésima quinta rodada — quem carrega o Core, vtable do GazeWarp 15/15, FaceTrack por inteiro, SuperRes e o log do contador 300 (rodada 35)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA35.md`. Três frentes em paralelo (Parte A: R35-1; Parte B: R35-2/3/4 + nota do JDK; Parte C: Ghidra). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

**Ângulo 1 — quem carrega o Core (itens 92–97, RESOLVIDO):** o addon nativo Node **`NvBroadcastBackendComm.node`** (`NvMaxineClient/ui/`, 1.391.104 B, SHA256 `78c8bb42…ea81d`, N-API), carregado pelo `main.js` do `app.asar` via `require(backend_node_path)` (115 usos de `backend_comm`; zero `NvBroadcastCore` no asar inteiro, 109 MB). O `.node` não importa o Core (nem estático nem delay) — carrega-o **dinamicamente** numa thread em segundo plano: loader `0x4e6f0` (helper `0x4d2f0` = `LoadLibraryExW`, HMODULE em singleton+0x18, validador `0x4e0b0` → −10 se NULL). 7 de 10 exports `NVMXNCLT_*` resolvidos por `GetProcAddress` (IAT `0x180108078`): Initialize `0x57110` (0x9820, struct `{1, 1000, 1000}`), SetObject `0x502e0` (0x9ab0), GetObject `0x50820` (0x92f0), GetUint64 `0x504c0` (0x9760), SetUint32 `0x50630` (0xa1f0), SetCoreBackendMetadata `0x5e370` (0x9960), Uninitialize `0x4f4b0` (0xa380). `GetUint32`/`SetString`/`SetUint64` não estão no `.node`. Bônus: câmera virtual por memória compartilhada (`NvMxnCltShmConsumer`); `avatar_profile.dll` carregado pelo mesmo mecanismo.

**Ângulo 2 — pendências finas (itens 98–101):** thunk `0x21b5d0` — **resolvido como negativo** (0 referências estáticas nos 6 módulos; só o registro xdata em `0x285497`); quem chama continua DESCONHECIDO. Nome de `24290` — DESCONHECIDO; objeto descrito (≥0x30a8 B, não polimórfico, magic-static, acessor `0x2e520` com 133 call sites). SuperRes slot 6 — só QualityLevel + Strength; Strength clamp [0,1], NaN→0.5 (`170ab0`); **default da fábrica: QualityLevel = 21, Strength = 0.5f**; range upstream DESCONHECIDO. R34-7 — **CORREÇÃO C18:** o contador A nunca é formatado (só guardado em registro+0x75a8); `0x18022a7f8` é o argumento "file" (string vazia), não tabela de formato; linha viva exata: `W2026-12-04 20:36:17.123456 ( 1234) [WARN] [OFEFCT] Frame-gen loading model on the FRAME path (expected at effect-enable)` (fallback sem sink: `W20261204 20:36:17.123456 1234:316] [OFEFCT] …`).

**Ângulo 3 — GazeWarp e FaceTrack no Ghidra (itens 102–119):** vtable do GazeWarp `0x1802478c0` lida por inteiro, **15/15 slots** (0=`13b790` destrutor, 1=`166f00` criar-se-nulo via `NvAR_Create` lazy, 2=`1672a0` configurar, 3=`13cd00`/4=`13caa0` setter/getter `EyeSizeSensitivity`, 5=`167230`, 6=`168a60` Run, 7/8/11/12=`fec0` → 0, 9=`128680` Dealloc, 10=`31770` → **1**, 13=`ff20`, 14=`129ce0`). **C19:** Ghidra escreve `param_1 + 0x2c` no destrutor; o assembly prova `nó+0x160`. **C20:** `11d6f0` = `NvCVImage_Dealloc`, `11d440` = `NvCVImage_Alloc`. FaceTrack: vtable própria `0x180247708`, nó 0x858 B, construtor `139a30` (12 tabelas de resolução, sub-nós FaceBoxDetection `+0x170`, Resize `+0x350`, Upscale `+0x4c8`); slots 1/2/5 fan-out; slot 3 bucket 0–3 + Strength (handle `+0x648` — escritor DESCONHECIDO); slot 6 Run com suavização temporal `161b00` (anel, média/desvio, α=1/20 ou 1/40, limiares 0.2/0.08) e cache por bucket (3/4, 2/3, 1/2, 1/3, 1/1); slots 7/8 bloco de resultados, slot 9 reset, slot 14 preset 30/60. `Temporal` = 1 só no Upscale (`15f260`) — P-O5 resolvido. **Landmarks fixos em 68** (fábrica `0x44` em `+0x158`). **Pose NÃO está no Core** (0 `quaternion`, sem saída de rotação) — #4 estreitado. Carregador do `nvARPose.dll`: `154740` + `1546d0` + `11a650` (assinatura verificada). Separação `774e0`/`77742`/`779d5` feita e verificada (610/659/56 B). `faceTracking` é toggle das definições (`2e5a0`). Vtable `0x1802477a0` é do Transfer, não do FaceTrack. Fábrica `13bbc0` descompilada (12 tipos, com tamanhos e construtores — ver §3.3 da 35).

**Ângulo 4 — correcções C18–C20 (à 34):** C18 — o contador A nunca é formatado; `0x18022a7f8` não é tabela de formato. C19 — offset do Ghidra no destrutor `13b790` (`nó+0x160`). C20 — `11d6f0` = Dealloc, `11d440` = Alloc.

**Ângulo 5 — housekeeping:** nota do JDK da 34 registrada em `SETUP_GHIDRA.md` §5 (R35-5); `7z` reinstalado após sumir (reset de rootfs). Regra absoluta nova (Silvio, 2026-12-04 ~20:51): avisar o Silvio ao fim de CADA rodada — registrada no PLANO §12.

  §10.54. Abertos para a 36: quem escreve `FaceTrack+0x648` e quem chama os slots 7/8/14 do FaceTrack; descompilar `138d00` e `11c6c0`; o papel do byte `+0x1ad` do GazeWarp; fechar o carregador (setter do prefixo, wrappers `0x5e370`/`0x4f4b0`, máquina de estados `0x57110`, tabelas de ponteiros do `.node` × RVAs do Core); o payload SetObject para o range de `"QualityLevel"`; o slot 2 e o Run do FaceDetect. OTA offline só com decisão do Tonny.

### 10.55 Trigésima sexta rodada — FaceTrack e FaceDetect fechados, tabelas de resolução, byte +0x1ad, carregador fechado, SuperRes upstream (2026-12-04)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA36.md`. Três frentes em paralelo (Parte A: FaceTrack/FaceDetect, Ghidra com projectos próprios `ghidra_proj_r36a`; Parte B: `138d00`/`11c6c0`/`+0x1ad`, projecto `ghidra_proj_r36b`; Parte C: loader/SuperRes, sem Ghidra). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **FaceTrack `+0x648` (item 120):** handle do efeito NvVFX `"Upscale"` — `FaceTrack+0x648` = sub-nó Upscale (`+0x4c8`) + `0x180`. Único escritor: o slot 1 do Upscale (`15cef0`), via `11dce0` = wrapper lazy de `NvVFX_CreateEffect("Upscale", &handle)`. Cadeia: fábrica `13bbc0` → ctor FaceTrack `139a30` (constrói o Upscale embutido via `13ae00`, handle a zero) → slot 1 do FaceTrack (`160c50`) faz fan-out e chama o slot 1 do Upscale → `NvVFX_CreateEffect` → slot 3 do FaceTrack (`161990`) aplica o `Strength` do utilizador. Dois escritores do `Strength` do Upscale: slot 2 do Upscale (`15d350`, do seu `+0x23c` = 0.5f) e slot 3 do FaceTrack (valor do utilizador) — o do FaceTrack provavelmente vence.
- **Slots 7/8/14 do FaceTrack (itens 121–123):** slot 8 — um único chamador, `13f850` (740 B), que encontra o nó FaceTrack pelo nome em dois grafos e copia o bloco de resultados do grafo A para o grafo B (`call *0x40(%rax)` a `0x18013fa96`); chamado só de `0x180127f7f`, em `126460` (conversão de unidades de tempo + sincronização entre grafos), chamado pelo `ResolutionRetarget` (`122460`) e por `128fb0`. Slot 14 — um único chamador, `14c1b0` (2.327 B, "apply post-process parameter preset"), float = `(double)struct[+0x18] / (double)struct[+0x20]` de um bloco de preset de 48 bytes; depois do slot 14 chama os slots 3 e 4 do FaceTrack com os parâmetros do preset; 4 chamadores (`129510`, `146450`, `149230`, `14b770`); `129510` é chamado de `1302e2` (em `130100`), que copia um vector de registos de 0x2c0 bytes como lista de presets. Hipótese forte (não provada): o float é a taxa de quadros ≈30/60 fps. Slot 7 — sem chamador directo; o slot 8 (`160a20`, 13 B) é um tail-call ao slot 7 (`jmp *0x38(%rax)`). **C24:** D4 da 35 refutada — executor `14d110` e Run do GazeWarp `168a60` varridos na íntegra, zero chamadas `*0x38/*0x40/*0x70`.
- **FaceDetect (itens 124–126):** vtable `0x180247640` lida directamente do DLL (`.rdata` VA `0x229000` → offset `0x227c00`): 0=`13b640`, 1=`15ee30`, 2=`15f260`, 5=`15f1f0`, 6=`15fe90`, 9=`128680`, 10=`11030`, 14=`129ce0`; slots 3/4/7/8/11/12 = stub `fec0`, 13 = `ff20`. Vtable real do Upscale: `0x1802475b8` (0=`13bae0`, 1=`15cef0`, 2=`15d350`, 5=`15d2d0`, 6=`15dcb0`, 9=`15dc60`, 10=`11030`, 14=`129ce0`). **C21:** a 35 rotulou `0x180247640` como "Upscale". Slot 1 `15ee30` (941 B): `154e10("FaceBoxDetection", param_1 + 0x130)` = `NvAR_Create` lazy; handle em `+0x130`. Slot 2 `15f260` (3.087 B): ModelDir (não vazio) → `NvAR_SetString` (`1555b0`) → `NvAR_SetCudaStream` (`155290`) → **`NvAR_SetU32("NvAR_Parameter_Config_Temporal", 1)`** (`155670`) → `NvAR_Load` (`155140`); erros via `13f3f0` (tag `"FaceBoxDetection"`): `"Error setting model directory"`, `"Error setting CUDA stream"`, **`"Error setting face tracking mode"`**, `"Error loading FaceDetection effect"`. **C22:** o `Temporal` = 1 é do FaceDetect (item 114 corrigido). **C23:** `155670` resolve `NvAR_SetU32`, não `NvVFX_SetU32`. Run `15fe90` (2.505 B): guardas Src (`+0x50`) / Dst (`+0x58`) nulos → `"Must set source and destination b[uffer]"`, −15; `155420(handle, "NvAR_Parameter_Input_Image", Src, 0x40)` = `NvAR_SetObject` (64 B); primeira corrida: `15ec40(nó+0x1b8, 1, &tmp)` garante 1 caixa; `*(nó+0x1d0) = *(nó+0x1b8)`; `*(nó+0x1d9) = (char)((*(nó+0x1c0) - *(nó+0x1b8)) >> 4)`; `*(nó+0x1d8) = 0`; `155420(handle, "NvAR_Parameter_Output_BoundingBoxes", &nó+0x1d0, 0x10)`; depois `1551f0(handle)` = `NvAR_Run`. Leitor `15f230` (35 B) confirmado instrução a instrução como a 35 §4.5.
- **Byte `+0x1ad` (item 127):** `EnableLookAway` — slot 2 (`1672a0`, `0x18016805c`): `movzbl 0x1ad(%r14)` → `NvVFX_SetU32(handle, "NvAR_Parameter_Config_EnableLookAway", byte)`, a seguir ao `EyeSizeSensitivity`; erro `"Error setting look away"` (`0x18024a060`). Setter (slot 3, `13cd00`): `reg+0x40 → nó+0x1ad`. Ordem do slot 2: ModelDir → CUDAStream → UseCudaGraph=0 → Landmarks_Size=68 → EyeSizeSensitivity (de `+0x1a8`) → EnableLookAway (de `+0x1ad`) → Load. O reload por quadro no Run (`1696f6`, dirty flag `+0x1ac`) reaplica só o `EyeSizeSensitivity` e chama `NvAR_Load` (`155140`) — o `EnableLookAway` nunca é reaplicado no Run. Escritor de `reg+0x40` por identificar (nenhuma chave `"lookAway"` no DLL; o valor chega no bloco de parâmetros por nó, aplicado via vtable slot 3 — `call *0x18(%rax)`: 130 sítios em 72 funções).
- **Tabelas de resolução (itens 128–129):** `unordered_map<(L,A), unordered_map<bucket, (inW,inH,backW,backH)>>` em FaceTrack `+0x138`; 12 chaves (640×360, 640×480, 960×540, 960×720, 1024×576, 1024×768, 1280×720, 1280×960, 1920×1080, 1440×1080, 2560×1440, 3840×2160); razões b0 3/4, b1 2/3, b2 1/2, b3 1/3; `ceil` + arredondamento para par nos buckets 0/1; `(backW,backH)` = `(inW×den/num, inH×den/num)` — explica os "+2 px". **C25:** a 35 §4.2 misturava chaves e valores e faltava 1024×576. O `138d00` (836 B) é `insert_range(map, first, last)` — registos de 0x48 bytes, chave de 8 bytes `(L, A)`, hash FNV-1a 64-bit (base `0xcbf29ce484222325`, primo `0x100000001b3`), nó de 0x58 bytes, rehash com `max_load_factor` 1.0f; não calcula nenhum valor — **C26**. O cálculo vive no `160a30` (257 B, razões exactas, outro 1/1) e só corre como fallback. Ajudantes: `139050` (insert do mapa interno, registos de 5 dwords), `139370` (insert por cópia), `139710` (constrói mapa vazio + insere), `139670` (copia mapa interno). **C27:** nenhum caminho de miss no Run `160ed0` insere no mapa — o mapa nunca é estendido em runtime. Segundo chamador do `138d00`: `0x18013e93d` em `13d790` (5.477 B), tabela byte-idêntica (0 diferenças em 456 dwords); o papel exacto do `13d790` não está provado.
- **`11c6c0` (item 130):** carregador do `NVCVImage.dll` (1.017 B), gémeo do `154740` com 6 diferenças: env `NV_VIDEO_EFFECTS_PATH` (não `NV_AR_SDK_PATH`); directório `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\` (não `NVIDIA AR SDK`); DLL `NVCVImage.dll`; global `DAT_1802c4250`; erro `"An error occured while loading NVCVImage dll . Error = "`; nenhum log de sucesso. Único chamador directo: o getter lazy `11c650` (cache `DAT_1802c4458`), 9 sítios de chamada — a família de wrappers NvCVImage.
- **`39f20` (item 131):** `ProcessMediaFile` (11.236 B) — processamento offline de ficheiro; `"faceTracking"` é a construção da chave para ler a definição (string copiada byte a byte para um buffer de stack; `movsd` a `0x18003a865` carrega `"faceTrac"` como constante double), o mesmo padrão do `2e5a0` (35 §5.1) no caminho offline. Bónus: `155140` (173 B) é o wrapper lazy do `NvAR_Load` (cache `DAT_1802c4cb8`, nulo → −11).
- **Carregador fechado (itens 132–136):** singleton do `.node` em `0x18015f1e0` (`+0x8` prefixo, `+0x10` `"NvBroadcastCore.dll"`, `+0x18` HMODULE, `+0x20` `"avatar_profile.dll"`); init estático `0x4d760` zera `+0x8`; único setter `0x6a1ef` em `0x67fb0–0x6a3f6` (`call 0x4d450` → rbx; `mov %rbx,0x8(%rax)`); `0x4d450` tem um único call site — **C29**. `0x4d450` = directório do EXE que carregou o `.node` (`GetModuleFileNameW(NULL)` → varredura reversa até o último `\`). Caminho final: `...\ui\NvBroadcastCore.dll` — **C30**; discrepância: o instalador só tem o Core em `NvMaxineClient/nv/` (sem cópia em `ui/`); helper `0x4d2f0` (`LoadLibraryExW`) sem fallback. Wrappers: `0x5e370` SetCoreBackendMetadata resolve `"NVMXNCLT_SetCoreBackendMetadata"` (NULL → log + −4.0) e chama com `rcx=&slot` (ponteiro para `0x5db50`, 0x813 B, sem strings), `rdx=8` → regista um callback; `0x4f4b0` Uninitialize chama com `rcx=&int local(1)`, `rdx=4`. Máquina de estados `0x57110`: 14 casos (0–13) + switch interno de drain (códigos 1–13) — mapa completo no relatório; case 3 = `GetUint64` com o wrapper `0x504c0` a fixar a chave em 0x20 (`this+0x208`); case 7 = remetente do payload da chave 36. Wrapper SetObject (`0x502e0`): bitmask de bypass `0x2000004001000000` (bits 24, 38, 61 saltam o validador "core carregado?"); 29 call sites de SetObject no `.node`. Tabelas de ponteiros do `.node` × RVAs do Core: **negativo** — tabela `.rdata` (arquivo 0x128da8–0x128e18) com 14 entradas todas internas ao `.node`; busca binária por VAs (8 bytes LE) e RVAs (4 bytes LE) do Core — zero; varredura por qwords fora da imagem — zero ponteiros externos. DLLs não verificados **fechados** (item 137): 36 entradas testadas (`strings -a` + `strings -e l` + `objdump -p`), todos 0/0 para `NVMXNCLT_GetUint32`/`SetString`/`SetUint64` e `NvBroadcastCore` — nenhum módulo do payload os chama além do `.node`. Bónus: as duas `opencv_world4100.dll` são builds distintos (md5 `032b6ac6…` vs `f2b45927…`) **(C282 (41): mesmo tamanho, mesma build 4.10.0, mas NÃO byte-idênticas — 5.751 bytes diferem, só PE CheckSum + overlay Authenticode depois de `.reloc`; SHA256 `4e26a644…` vs `f943ac35…`)**.
- **SuperRes upstream (itens 138–140):** `0x5b170` **refutado** como QualityLevel — bloco dentro do case da chave 36 do worker (0x5b524–0x5c4c3; payload de 80 bytes), handler de configuração de vídeo/frame de saída: trava singleton+0xf020/+0xf070, lê singleton+0x3020, payload `rdi+0x30` dividido por 2 quando par, ramo de "recriar imagem temporária de saída" (`"Failed to recreate temporary output image"`, `0x18022f800`); struct local `rbp+0x2a0=1`, `+0x2ac=0x20`, `+0x2a4..0x2b4` = singleton+0x3050..0x305c; cálculo `(singleton+0x3058)/(singleton+0x305c ou 1)` e singleton+0x3050/+0x3054 passados como **inteiros** — não um float Strength em [0,1]. **C28:** `0xfec0` é um stub de 3 bytes (`33 c0 c3`, confirmado nos bytes brutos em offset `.text`), não memcpy; o Core importa o `memcpy` real separadamente (IAT hint 60); as chamadas em 0x5c39b/0x332b3/0x3d99b não copiam nada nesta build. Mapa chave→tamanho do SetObject do Core (`0x9ab0`) completo (chaves 24/38/61 directas ao worker; desconhecida → −40; tamanho errado → −41/−42; ex.: 4/5/6/33/34 → 12 B; 8 → 3 B; 9/10/0x28/0x33 → 0x58; 0x1e/0x3c → 0x28; 0x21/0x32 → 8 B; 0x23/0x25 → 0x20; 0x24 → 0x50; 0x3b → 0x10; 0x4d → 0; 0x70 → 0x70); cruzamento `.node` ↔ Core compatível. Worker `0x5b170`: dispatch `add $-4,%edx; cmp $0x53` (chaves 4–87), jump table com 34 entradas (36→0x5b524, 24→0x5c602, 38→0x5c612, 61→0x5c671, demais → 0x5cdeb); único chamador `0xa105` em `0x9ab0`. **O app não envia QualityLevel:** 0 ocorrências em `main.9a096b52.js` (6.632.460 B), `main.js` e `.node`; `qualityMode` é um booleano (padrão `!0x1` = false) nos defaults de relight; `"videoSuperResolution"` aparece 11 vezes só como chave de estado de `cameraEffects`. O único QualityLevel em toda a cadeia é o default de fábrica 21 (item 100). **(C286 (42): o caso 36 do worker escreve no singleton `DAT_1802b2f70`, não na sessão de 0x928 B — ver R42-D4D5 §2.)**

  §10.55. Abertos para a 37: escritores de `grafo+0x1a0/+0x1a8` (float do slot 14 — confirmar/refutar a hipótese fps 30/60); descompilar o copy-ctor `13d790` e o chamador `13fc00`, o papel/nome de `126460`, o byte `+0x108` do grafo; o escritor de `reg+0x40` (origem do `EnableLookAway`) e se o executor volta a correr o slot 2 depois de uma mudança de parâmetro; a discrepância `ui\` vs `nv\` do caminho do Core (script NVI2); o chamador do thunk `0x21b5d0` via vtables/COM em `.data`; o range de `QualityLevel` (docs públicos do Maxine SDK, senão limite permanente do app); o nome de `24290`; o tipo da struct do argumento da thread do loader; o helper `0xf66bc`; o mapa chave→remetente das 16 call sites directas de SetObject; a origem do ModelDir do slot 2 do FaceDetect. OTA offline só com decisão do Tonny.

### 10.56 Trigésima sétima rodada — fps 30/60 provado, copy-ctor do FaceTrack, reconcile do grafo, executor não re-executa o slot 2, caminho do Core fechado, thunk inalcançável, QualityLevel, MTC Core, mapa SetObject 19/19, ModelDir até ao slot 2 (2026-12-04/05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA37.md`. Três frentes em paralelo (Parte A: grafo/lookaway, Ghidra `ghidra_proj_r37a`; Parte B: caminho/thunk/QualityLevel, sem Ghidra; Parte C: R37-7, Ghidra `ghidra_proj_r37c` + `ghidra_proj_r37c_node`). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **fps 30/60 (itens 141–144):** `14c1b0` calcula `float = (double)*(qword)(param_2+0x18) / (double)*(qword)(param_2+0x20)` do bloco de preset de 48 bytes em `grafo+0x188` (`+0x1a0`/`+0x1a8`); o slot 14 (`161920`, 112 B) é um selector de preset por vizinho mais próximo sobre `DAT_180249a30` (chave 30 → 25/20/30/0.2f/0.08f; chave 60 → 50/40/60/0.2f/0.08f; melhor inicial FLT_MAX; distância `fabsf(fps − chave)`); grava no FaceTrack `+0x7d0` (chave), `+0x7d4` (25/50), `+0x7d8` (20/40), `+0x7dc` (30/60), `+0x7e0`/`+0x7e4` (0.2f/0.08f), fps bruto em `nó+0x14`. Writers de `grafo+0x1a0/+0x1a8`: `122460` e `125c70`, ambos copiando em qword `grafo+0x114/+0x118` (fps num/den) para o bloco (`+0x188`=0, `+0x18c`=3, `+0x190`=inW, `+0x194`=inH, `+0x198`=num, `+0x19c`=den, `+0x1b4`=byte `grafo+0x175`). Struct de formato (0x80 B, `121d30` → `grafo+0x108`): `+0x00`=0 no live, `+0x04`=inW, `+0x08`=inH, `+0x0c`=fpsNum, `+0x10`=fpsDen, `+0x14`=outW, `+0x18`=outH, `+0x1c`=21, `+0x20`=0.5f, `+0x28`=vector, `+0x68`=−1, `+0x6c`=0, `+0x70`/`+0x78`=0. `122200` = getter de fps; `grafo+0x230` = `fps * 5.0` (janela de 5 s). Cadeia: app JS → .node caso 7 → SetObject(36) → worker `0x5b170` caso 36 (`movups` em `0x5bc94` → `singleton+0x3058/+0x305c` **(C286 (42): o caso 36 escreve no singleton `DAT_1802b2f70`, não na sessão de 0x928 B)**) → `33830` (monta o struct; inW ← `param_1+0x2f08`, inH ← `param_1+0x2f04`, fpsNum ← `param_1+0x3058`, fpsDen ← `param_1+0x305c`, outW ← `param_1+0x2f34`, outH ← `param_1+0x2f38` **(C162 (40): a fonte é o `param_1` de `33830` — objecto maior, campos até `+0x3200` — não a sessão de 0x928 B; os valores continuam correctos)**) → `20e70` → `7d800` (reconfiguração live; único chamador `0x1800339f1` em `33830`; adia se offline activo, senão `115310` → `12cd70` → `122460`) → `121d30` → preset → `14c1b0` → slot 14. Não confundir com o objecto de config do frame-gen (`grafo+0xf8`, ctor `1210a0`, setter `152f70`, habilitador `125970`, dispatch `125690`): os seus `+0x114/+0x118` são largura/altura da superfície, não fps.
- **Copy-ctor e reconcile (itens 145–148):** `13d790` (5.477 B) = copy constructor do FaceTrack — `121610(param_1, "NvMaxine_FACE_TRACK")`, reconstrói as tabelas de resolução do zero (`139050`/`139370`/`139710`/`139670` + `138d00`, segundo chamador, `0x18013e93d`), reconstrói os sub-nós (`"FaceBoxDetection"` em `+0x170`, `"NvMaxine_NPP_RESIZE"`, `"Upscale"`), zera handles, `param_1[0xfc] = 0x3da3d70a3e4ccccd` ({0.2f, 0.08f}), termina com `160b40` (cópia de estado: preset `+0x7d0`/`+0x7d8`/`+0x7e0`, anel de suavização `+0x7e8` via `160870`, `+0x810..+0x830`; NÃO copia o mapa `+0x138` nem os handles). `13fc00` = cloner (encontra o FaceTrack via `13cad0`, hash `0xad2aca7747985764`; aloca 0x858 B; chama `13d790`; regista via `13ed00` + `146f0`; notifica via `13d1a0`; retorna 7; único chamador `0x1801291b3` em `128fb0`). `126460` = orquestrador de reconcile/rebind do grafo (`(grafo, char modo)`; conversão QPC→ns; se `grafo+0x108 == 0` → preset → `136910` + `1377c0`; `123c50` = "convert effect parameters while initializing node graph"; presets default com sentinelas −1.0f; reconcile `1209d0`/`120ca0`/`1206f0`/`135e30`; node manager `13ee20` 0x1068 B; checa nós 5/3/15; fase final `146450` (fresh) / `149230` (incremental) / `14b770` (resolution-retarget), cada um chama `14c1b0`, depois `13f850` e `129d00`; log `"NodeGraphRetention | reconcile done | mode=…"`; chamadores `122b58` (em `122460`, modo=1), `129303` (em `128fb0`), auto-recursão `1263bb`). `grafo+0x108` = campo `+0x00` do struct de formato, 0 no caminho live (ctor `20f90` zera `+0x00..+0x1b`; `33830` nunca escreve `+0x00`; `076bc0` preserva) — nome/semântica DESCONHECIDA. **C35 (38):** existe um builder — `12b5b0` (BackgroundSourceSwap) escreve 1 em dois sítios (`12b90c`, `12c3f1`); `+0x00` é um flag de origem (0 = câmara live, 1 = fonte de fundo); o nome C++ continua DESCONHECIDO. `20f90` (195 B): defaults `+0x1c = 0x15` (21) e `+0x20 = 0x3f000000` (0.5f); `+0x68 = −1`.
- **EnableLookAway e executor (itens 149–152):** setter slot 3 = `13cd00` (após padding int3 em `0x13ccfa`; `13ccc0` é outro wrapper, chama `1668f0`): `reg+0x3c` (int, clamp [2,6], sentinela −1 → 3) → `nó+0x1a8` (EyeSizeSensitivity); `movb $1, nó+0x1ac` (dirty); `reg+0x40` (byte) → `nó+0x1ad` (EnableLookAway); `movb $0, nó+0x10`. Setters irmãos: `13cd50` (floats `reg+0x2c/+0x30/+0x34` com checagem de NaN → `nó+0x314/+0x318/+0x31c`; byte `reg+0x38` → `nó+0x310`) e `13cdc0` (`mov %dl, nó+0x190`). O valor viaja nos registos de preset de 0x2c0 bytes (app → .node SetObject → Core → `130100` → `129510` → `14c1b0` → slot 3): `reg+0x3c` = `registo+0x54`, `reg+0x40` = `registo+0x58`; origens: config de efeitos da app (vector de registos, `outer+0x190..0x198` / `grafo+0x60`) ou presets default do Core (`126460`, sentinelas −1.0f, `memset(…, 0, 600)`) — default lookaway = 0 (off); writer de valor não-zero DESCONHECIDO. Executor `14d110` (3.191 B): só slots 11 (`+0x58`) e 12 (`+0x60`); zero slot 2/3/6; chama `14cad0` (preparação de superfície) e `13c9c0` (reset + tail-call slot 13); chamadores `146d60`, `149bd6`, `14c0f4`. Binder `1478c0` (1.702 B): por nó, se `+0x11 != 0` chama slot 6 (Run) + `13cdf0` (releases de refcount); chamadores `1446a4`, `144ac7`; nenhuma chamada de slot 2. Run do GazeWarp (`168a60`): dirty `+0x1ac` testada em `0x1801696f6`; reload reaplica só EyeSizeSensitivity + `NvAR_Load` (`155140`); limpa a dirty em `0x1801698dd`; nenhum acesso a `+0x10`. Censo de slot 2: 514 sites `call *0x10(%reg)` em ~150 funções; `14d110`, `1478c0` e `168a60` ausentes do censo. Caminho de atualização: `130100` → `129510` ("Setting effect parameters for N effects") → `14c1b0` (slots 14/3/4); se idle ou falha → reconcile via `12f330`; chamador de `130100`: `0x1801155c1` em `115590`; único chamador de `115590`: `0x18007bf39` em `7ba20`. Consumidor de `nó+0x10` do GazeWarp: DESCONHECIDO (13 sites `movb $1,0x10(` checados; nenhum a menos de 60 linhas após um slot 2). **C41 (38):** a premissa de que os 514 sítios são wrappers de setup de nó está errada — `0xc7510` é descodificador de áudio do Media Foundation; o consumidor continua DESCONHECIDO. Helpers: `13c9c0` = reset do nó + tail-call slot 13; `13cdf0` = releases de refcount (`19e4f0`); `16a1f0` = validação de dimensões de quadro.
- **Caminho do Core (item 153):** `.nvi` `NvMaxineClient.nvi` (32.105 B, 437 linhas): `InstallLocation` = `${NvidiaProgramFiles}\NVIDIA Broadcast`; `copyNvUIFiles` linha 121 `ui\NVIDIA Broadcast.exe` → `${InstallLocation}\NVIDIA Broadcast.exe`; linha 122 `nv\NvBroadcastCore.dll` → `${InstallLocation}\NvBroadcastCore.dll`; linha 193 `ui\NvBroadcastBackendComm.node` → `${InstallLocation}\NvBroadcastBackendComm.node`. `NvidiaProgramFiles` = `${ProgramFiles}\NVIDIA Corporation` (strings UTF-16 no `NVI2.dll`); `RBXInstallLocation` em `HKLM\SOFTWARE\NVIDIA Corporation\Global\NvBroadcast` (linha 272). Os outros 4 `.nvi` foram revistos: zero referências ao Core (`NvMaxineModels` só copia `NvBroadcastInstallerOTAUtility.exe` e `opencv_world4100.dll`; `NvMaxineVAD` tem `InstallLocation=""`; `NvMaxineVirtualCamera` só menciona `NvBroadcastCore` em fases de kill por nome de processo). **C31/C32** (ver §5).
- **Thunk `0x21b5d0` (item 154):** adjustor thunk MSVC (`mov 0x30(%rdx),%rcx; add $0x338,%rcx; jmp 0x180076d80`); sem entrada no `.pdata`; alvo `0x76d80` (46 B) = release via `115280` + `free` (IAT `0x229850`), via `0x1b2e84` → `0x1b336c` → `0x1df186`. Zero referências qword no ficheiro inteiro; o único hit dword (`0x0021b5d0` a RVA `0x286897`) cai dentro de xdata (registos de unwind das funções `0x76840–0x7d172`, região da R34). 140 adjustor thunks irmãos (regex `mov 0x30/0x20(%rdx),%rcx; [add $imm,%rcx;] jmp rel32`) — nenhum com uma única referência qword. Os 3 ponteiros de `.data` para `.text` são CRT (`abort`, wrapper, `exit`). 38 exports, zero COM. `.node` re-verificado: zero. Controlos: FaceTrack slot 1 (`0x180160c50`) 1 vez na vtable `0x180247708`; Upscale slot 1 1 vez; stub `fec0` 129 vezes.
- **QualityLevel (item 155):** docs públicas `docs.nvidia.com/maxine/vfx/latest/Filters/VideoSuperResolution.html` e `vfx-python/latest/api.html` (lidas 2026-12-05): enum 0 `VSR_Bicubic`, 1 Low, 2 Medium, 3 High (default da API Python), 4 Ultra, 8–11 Denoise, 12–15 Deblur, 16–19 HighBitrate, **21 `STREAMING_MEDIUM`**, 23 `STREAMING_ULTRA`; reservados 5–7, 20, 22; `Strength` float [0.0, 1.0] (default 1.0 na API Python); modos streaming exigem Ampere+. Core 2.3.0: factory `0x13bbc0` ramo `0x13c129` (string `"VideoSuperRes"`, VA `0x180245088`): vtable `0x180247a78` (`0x13c172`), `0x13c18e: movl $0x15,0x188(%rbx)` (QualityLevel = 21), `0x13c198: movl $0x3f000000,0x18c(%rbx)` (Strength = 0.5f), `0x13c1c9: movl $0x2,0x1e8(%rbx)`. Vtable `0x180247a78`: 0=`13b990`, 1=`16e930`, 2=`16ee30`, 3=`170c30`, 4=`16ee10`, 5=`16edb0`, 6=`16f5e0` (5.317 B), 7/8=`fec0`, 9=`128680`, 10=`11030`, 11/12=`fec0`, 13=`ff20`, 14=`129ce0`, 15=floats 0.75/0.6. Setup slot 6 (`0x16f5e0`, `0x16ffed–0x170026`): log `"Setting VSR quality level to: "` + valor, `NvVFX_SetU32(handle, "QualityLevel", nó+0x188)` via `0x11e750`; sem validação/clamp. Varredura de escritores de `+0x188` (20 ocorrências de `mov … 0x188`): nenhum nos slots da vtable `0x247a78` — único escritor é o default de fábrica `0x13c18e`. **C44 (38):** o VSR slot 3 (`0x170c30`, 57 B) também escreve `+0x188` (`param+0x2a0` → QualityLevel) e `+0x18c` (Strength, clamp [0,1] via `0x170ab0`); o factory default 21 pode ser sobreposto em runtime via o slot 3; nenhum sender encontrado. **C45 (38):** a afirmação de que nenhuma escrita em `+0x188` estava numa função de slot de vtable está errada — o slot 3 é o writer e o slot 4 (`0x16ee10`) é o getter. Chave `"qualityLevel"` (VA `0x18022bbc0`) só no caminho offline (`0x2f272` em `0x2e5a0`, `0x3b32a`, parser de descritor de efeito de ficheiro de mídia). Caveat: docs lidas são do VFX SDK actual; correspondência sustentada por 3 pontos independentes desta build (21 = `STREAMING_MEDIUM`; log + `NvVFX_SetU32` no Core; streaming = caso de uso do Broadcast).
- **MTC Core (item 156):** `0x36d70` (2.643 B), chamado só de `0x9939` (em `Initialize` `0x9820`); logs `"[CRMAIN] "` (`0x18022a9e8`): "Entering Maxine Core initialization", "Initializing MTC Core", "MTC Core initialized. Overall Status: ", "MTC Core initialize duration =  ", "Maxine Core already initialized. Returning success.", "Best GPU preselection failed. Trying OTA validation fallback across tensor-core GPUs.", "Graphic driver validation failed | error: ". `SetPriorityClass(..., 0x8000)`; mutex do singleton `+0xf108`; struct de GPU `+0xf2e0` ↔ `+0xf400`; `0x344c0` (telemetria) e `0x3e480` (fallback OTA); aloca 0x1fa4000 B (33 MB) em `+0x2f10`; flag de inicializado em `+4`. 4 threads via trampolim `0x16610` (arg 0x10 B `{singleton, fn}`): `0x2b450` → `+0xf538` (janela `DisplayAdaptorNotiWindow`, `0x18022ba38`, `WNDCLASSA` com `lpfnWndProc = 0x4aad0`, `CreateWindowExA` oculta, `SetWindowLongPtrA(hWnd, -0x15, singleton)`, `RegisterDeviceNotificationA` com `DEV_BROADCAST_DEVICEINTERFACE` tipo 5, guid `0x18022a6a0`, handle `+0xf550`, HWND `+0xf548`; loop `GetMessageA` até `WM_CLOSE`); `0x36cd0` → `+0xf564` (refresh de GPU); `0x377d0` (perf monitor; logs com nome em `+0xf2e4`, deviceId `+0xf3f0`, subSystemId `+0xf3f4`; `0x173f40` + `0x175b90`); `0x36d50` → `+0xf560` (`0x33830(singleton, 0)`, só se `0x90dd0(singleton+0x3200) != 0`). Objecto global `.data 0x2b2f70` (acessor `0x2e520`, magic-static, guard `0x2c2bc8`, ctor `0x1f0a0`, atexit `0x2269d0`, dtor `0x24290`, 133 call sites): dono dos grafos/pipelines, áudio/vídeo, `global_config.bin` (`0x2c9f0`), janela de display adaptor, threads persistentes `+0xf538`/`+0xf578` + telemetria `+0xf708`, 33 MB em `+0x2f10`, arquivo `audio_no_effect_<timestamp>.wav`, flag em `+4`; sem vtable/RTTI. Apoio: `0x344c0` (telemetria; thread `0x347e0`, handle `+0xf708/+0xf710`; dtor `0x24290` nunca faz join da thread `+0xf708` (38, item 180 — o join é pré-dtor)); `0x3e480` (fallback OTA; validador `0x7e110(singleton+0x2668)`; refresh `0x2db00`; struct de GPU 0xA0 B para `+0xf2e0`/`+0xf400`; prefixo de log `0x18022af28`); `0x2d9a0` ("Finding best GPU device"; `0x105ec0` enumera CUDA); `0x25b80` (move-assign de `std::thread`; confirma `+0xf578` como membro `std::thread`). Nome C++ DESCONHECIDO; pista não provada `NvMxnClt_CoreMain` **(C58 (39): improvável por meios estáticos — singleton não-polimórfico, sem nome RTTI; ver item 212)** (só `NvMxnClt_CoreMain_MediaFileIOWrapper`, 4 logs `::CreatePipeline`/`::GetProgress`/`::StartPipeline`/`::StopPipeline`; wrapper destruído via `+0x2668`, `0x774e0 → 77742 → 115280`); `PTR_18022a7f8` vale 0 na imagem (contexto de log global, não nome de arquivo-fonte).
- **Struct do thread offline (item 157):** `NVMXNCLT_SetObject` → worker `0x5b170` → `0x39f20` (de `0x5cdae`) → factory `0x12b50` (único call site `0x3c849` em `0x39f20`) → `_beginthreadex` (IAT `0x180229970`, stub `0x1df1f8`) → thread proc `0x16640` (única referência `lea` em `0x12c63`). Factory (340 B): aloca 0x170 B; `_beginthreadex(0, 0, 0x16640, struct, 0, thrdaddr = param_1 + 1)`; guarda o handle em `*param_1`; NULL → `0x1bb3ac(6)`. Thread proc (478 B): desempacota, chama `(*+0x168)(+0x160, &cópia_d0, &vector, &cópia_98, &cópia_18, byte+0x10, byte+0x8, qword+0x0)`, `_Cnd_do_broadcast_at_thread_exit()`, destrói `+0xf8` (`0x22260`), vector `+0xb8` (`0x23170`), struct (`0x22d20`), libera os 0x170 B. Layout: `+0x00` qword timestamp QPC; `+0x08` byte hasAudio; `+0x10` byte hasVideo; `+0x18` 0x80 B video source config (5 dwords + byte + 2 `std::string` em `+0x18`/`+0x38` + 3 qwords + `shared_ptr` em `+0x70`/`+0x78`); `+0x98` 28 B audio source config; `+0xb8` 24 B `std::vector` de registos de 0x2c0 B MOVIDO de `rbp+0x90`; `+0xd0` 0x90 B offline processing context (9 dwords + qword + região move/swap de 5 qwords `+0x30`–`+0x58` + `std::list` de nós de 0x2d0 B + `std::vector` de 8 B em `+0x40`); `+0x160` singleton; `+0x168` fn pointer `0x33a40`. Handle: `0x25b80(&singleton+0xf578, &rbp+0x110)` em `0x3c84e`. Trampolim `0x16610` (41 B): `fn(ctx)` + broadcast-at-exit + `free`. `0x20e70` (284 B) = copy-ctor da struct de `+0xd0`; `0x7e120` (1.875 B) = initVideoProcessorOffline (itera registos de 0x2c0 B; tipo 2 → callback `*(param_1+0x3c0)(registo+0x50, out, 1, *(param_1+0x3c8))`; `setEffectCombinations` via `0x76bc0`/`0x1154a0`/`0x115370`). `0x33a40` (0xa7a B) = InitLocalProcessorOffline (logs próprios; assinatura `(singleton, &ctx_d0, &effects_vector, &audio_cfg, &video_cfg, hasVideo, hasAudio, qpc_timestamp)`).
- **Helper CRT (item 158):** `0xf66bc` (286 B) = `__acrt_GetModuleFileNameA` (Ghidra library-match VS2019): `GetModuleFileNameW(NULL, buf, 0x105)`; falha → `GetLastError` + `__acrt_errno_map_os_error`; sucesso → wide→narrow via `__acrt_wcs_to_mbs_cp` com CP_UTF8 (65001) quando o locale é UTF-8, senão ANSI/OEM conforme `__acrt_AreFileApisANSI()`. Chamador `0xea47c` (390 B) = `_configure_narrow_argv` (`__acrt_initialize_multibyte()`; `__acrt_GetModuleFileNameA(0, &DAT_18015e240, 0x104)`; parseia a linha de comando em argv). Vizinhos CRT: `0xd649c` (`_LocaleUpdate::_LocaleUpdate`), `0xe75e8` (`__acrt_wcs_to_mbs_cp`), `0xef85c` (`__acrt_AreFileApisANSI`), `0xd871c` (`__acrt_errno_map_os_error`). Não é código do app nem do loader; nenhuma ação de loader depende dela.
- **Mapa SetObject (itens 159–160):** 29 `call 0x1800502e0` no `.node` = 8 (switch interno `0x5743e–0x5750e`) + 1 (case 5, `0x576e1`) + 1 (tail compartilhada `0x57bff`) + **19 directas**. Wrapper `0x502e0` (`this=rcx, key=edx, data=r8, size=r9d`; chama `NVMXNCLT_SetObject` em `0x503fd`; bitmask de bypass `0x2000004001000000`, chaves 24/38/61). Remetentes JS identificados via a função de registo `0x67fb0` (`lea <função>` + `napi_create_string_utf8` com o nome a seguir; bloco `0x68a3b`/`0x68a5d` verificado): `IsUserAuthenticated`→38 (0x10 B, 2 qwords), `processMediaFile`→75 (0x38 B, descritor de efeito de arquivo de mídia: `std::string` effectId + floats bnrStrength/recStrength −1.0 + flags studioVoice/micProfile + perfMode), `stopProcessMediaFile`→77 (0 B, sinal puro), `InvokeCameraSetting`→50 (8 B, 1× uint32), `SendPerfEvent`→60 (0x28 B, `{string_view, u32, string_view}`, campos não nomeados) **(38, item 182):** papéis dos 3 campos caracterizados, nomes literais DESCONHECIDOS, `SendCrashEvent`→61 (0x40 B, `{4× qword zero, 2× string_view}`), `SendClickEvent`→64 (0x30 B, 3× string_view), `SendMcpEvent`→86 (0x60 B, 6 string_views com limites 0x400/0x60/0x1000/0x40/0x2000/0x40, via `0x65da0`), `SendStreamDeckEvent`→87 (0x40 B, 4 string_views), `StartAudioDump`→73 (0x38 B, `{u64 flag=1, 6× qword zero}`; directório de dump vem do `global_config.bin`), `StopAudioDump`→74 (0x70 B, dword 1 em `+0x00` e `+0x38`) **(38, item 182):** `+0x00` = `stopAudioDump`, `+0x38` = `stopLocalAudioDump` (pelos logs do Core); as 6 `string_view`s continuam sem nome. Internas NativeMediaPreview: Initialize→80 (0x38 B, path + handle/bounds; `CoInitializeEx` + `MFStartup`, once-only `0x18015f1a8`), frame pump/restart/DOM suspend/pause fence/seek/NVDEC stop fence→81 (0x28 B, `{qword timestamp-100ns, dword estado=5, qword, qword, qword}`, timestamp double × `1.0e7`), destroy→82 (8 B, 1× ponteiro). Tabela effectId→tipo (`.rdata 0x149f60`, 15 entradas, passo 0xE8 B): `backgroundblur`=1, `bgReplacement`=2, `backgroundremove`=3, `AutoFocus`=4, `videoSuperResolution`=5, `videoDenoise`=6, **`eyeContact`=8**, `vignette`=15, `virtualDeskLight`=18, `videoFrameGeneration`=20, áudio fora do switch (`microphoneNoiseRemoval`, `microphoneEchoCancellation`, `speakerNoiseRemoval`, `speakerEchoCancellation`, `studioVoice`); casos `0x80000 → 17` e `0x10 → 12` existem no switch mas sem entrada na tabela. **C33/C34** (ver §5).
- **ModelDir (item 161):** FaceDetect slot 2 (`0x15f260`, 0xc24 B; `core_dis.txt` linhas 356545–356575): `(node, cudaStream, modelDirString=r8)`; `param_3[2] == 0` → pula; senão `NvAR_SetString` (`0x1555b0`, handle `node+0x130`, `"NvAR_Parameter_Config_ModelDir"`, `0x1802498a8`, call `0x15f2bb`) → `NvAR_SetCudaStream` (`0x155290`) → `NvAR_SetU32` Temporal=1 (`0x155670`) → `NvAR_Load` (`0x155140`); string zerada no fim. GazeWarp slot 2 (`0x1672a0`, 0x17b2 B; `core_dis.txt` linhas 365020–365050): mesmo padrão (`cmpq $0x0,0x140(%r14)`; string em `0x18(%rbx)`; `lea 0x1802498a8,%rdx`; handle `0x150(%r14)`; `call 0x1555b0` em `0x167655`). FaceTrack slot 2 (`0x160d30`, 0xf2 B; linhas 358314–358384): guarda `param_2` (CUDA stream) em `node+0x18`; chama o slot 2 dos sub-nós `+0x170` (FaceDetect), `+0x4c8` (Upscale), `+0x350` (Resize), cada um com uma CÓPIA da string (`0x5a50` copy ctor, `0x6280` dtor); falha → log via `0x13c630`. Irmãos NvVFX usam `"ModelDir"` (VA `0x1802494b8`) via trampolim lazy `0x11e690` (`NvVFX_SetString` por `GetProcAddress`, ponteiro `0x2c4568`): `0x158620` (GreenScreen), `0x162ce0` (Denoising), `0x16ac60` (Relighting). Negativos: ModelDir não é hardcoded (varredura `models|NvMaxineModels|model_dir|ModelDir|\.onnx|\.bin`); `global_config.*` verificado só lê `av_stream_dump_config`; nenhuma das 19 SetObject directas é um caminho de modelo; executor `0x1478c0` só chama slot 6; linker `0x149c80` chama slots 1/5/9/10 (dois blocos idênticos); `0x1453e0` só chama IAT; builder `0x13d790` só faz `memcpy` + carrega 8 vtables, não chama slots; `"NvAR_Parameter_Config_ModelDir"` tem só 2 referências no Core (`0x15f2ad`, `0x167647`); 514 sites `call *0x10(%reg)` **triados por função na 38 (itens 183–185)** — chamador não encontrado; varredura JSON completa (`0x2c9f0`/`0x19aec0`/`0x91840`) sem chave ModelDir; origem do VALOR excluída de .node, SetObject, `global_config.*`, worker `0x5b170` e máquina de estados do .node. Ghidra desync: 9 endereços falham em `createFunction` apesar do `.pdata` (`0x1672a0`, `0x158620`, `0x162ce0`, `0x16ac60`, `0x13d790`, `0x13b230`, `0x13b680`, `0x11e690`, `0x9820`) — `.pdata` é autoritativo; contornado com `core_dis.txt` + bytes brutos.

  §10.56. Abertos para a 38: semântica/nome do campo `+0x00` do struct de formato (`grafo+0x108`); writer exacto de `registo+0x58` (lookaway não-zero); consumidor do flag `nó+0x10` do GazeWarp; `136910`/`1377c0`/`137460`/`1376b0`; `12b5b0`; valores exactos de fps enviados pela app; chamadores de `122200`; chamador do thunk `0x21b5d0` fora do Core; slots 2/3 do nó VideoSuperRes; custom actions `SetInstallDirPermissions`/`RunTimeConfig`; nome C++ do singleton `0x2b2f70` e os singletons `0x30e50`/`0x31180`; membros internos da struct de 0x170 B; campos dos payloads `SendPerfEvent` (60), chave 81 e `StopAudioDump` (74); **chamador do FaceTrack slot 2 + origem do VALOR do ModelDir**; limitação do Ghidra local (9 endereços). OTA offline só com decisão do Tonny.

### 10.57 Trigésima oitava rodada — `+0x00` = formato de fundo, singleton da superfície de entrada, BackgroundSourceSwap, fps 30/1 provado, slot 3 do VSR escreve QualityLevel, thunk fechado em todo o instalador, Ghidra 8/9 resolvido por projeto fresco (2026-12-04)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA38.md`. Três frentes em paralelo (Parte A: grafo/formato, Ghidra `ghidra_proj_r38a`, 17/17 descompilações; Parte B: lookaway/ModelDir/fps, Ghidra `ghidra_proj_r38b` + `ghidra_proj_r38b_node`; Parte C: thunk/VSR/singleton/payloads/Ghidra, Ghidra `ghidra_proj_r38c` + `ghidra_proj_r38c_fresh`). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. Incidente de ambiente: `java` e `7z` sumiram de novo no início da rodada (reset do rootfs, como nas R34/R35) — reinstalados via apt (OpenJDK 25.0.5.1); registrado em `SETUP_GHIDRA.md` §5.

- **`+0x00` (itens 162–164):** builder `12b5b0` (BackgroundSourceSwap), dois sítios (`12b90c` struct na pilha, `12c3f1` directo em `sessão+0x80`), sempre 1; `+0x00` = flag booleano de origem (0 = câmara live, 1 = fonte de fundo); 7 consumidores censados (`122460` @`122ab2`, `122eb0` @`12306e`, `123c50` @`123d37`, `126460` @`1264e4`/`126ee5`/`1272a6`/`127344` — o último invertido). Falsos positivos descartados: `1534d9` (flag do objecto de config do frame-gen em `grafo+0xf8`) e `1f1f62` (struct na pilha). `121d30` (191 B): copia dwords `+0x00..+0x20`, vector em `+0x28`, dword `+0x68`, bytes `+0x6c` E `+0x6d`, qwords `+0x70`/`+0x78`; não copia o gap `+0x24` (C36). Os outros 8 call sites de `121d30` só copiam/preservam; `sessão+0x310` = cópia guardada de `sessão+0x80`.
- **Singleton da superfície de entrada (itens 167–171):** `136910` (2.881 B) = registador das superfícies do preset **(C225 (40): 136910 é o alocador INICIAL das 4 imagens de staging do pós-processador — chamado de `126460` e de `137c10`; `1377c0` é só limpeza do bitset)** — guarda `+0x1d0`/`+0x1c8`, `11dd90` (ensure/lock), 4× `NvCVImage_Alloc` (w=inW, h=inH, format=7/BGRA, type=1/U8, layout=0, memSpace 1/0/1/2, alignment=1) **(C285 (42): valores reais verificados nos 4 call sites de `136910` e nos 4 de `137c10`; `+0x78` é CPU (0); tabela CAS1/C243 confirmada: `+0x38` GPU (1), `+0x78` CPU (0), `+0xb8` GPU (1), `+0xf8` CPU-pinned (2))** em `+0x38`/`+0x78`/`+0xb8`/`+0xf8` (logs "Error allocating GPU/CPU output composite image", "Error allocating GPU/CPU post-processing output image"); fill de preto opaco `cuMemsetD32Async(singleton+0x58, 0xff000000, (pitch*height)>>2, stream)`; 3 chamadores (`126525`, `127385`, `138891` em `137c10` — C37). `1377c0` (181 B) = limpeza do bitset `+0x18` (preserva os bits ≥ o valor em `+0x30` — a contagem de bits do bitset, **C66 (39)** — põe `+0x1d8 = 0`; único chamador `12652d`). `137460` (577 B) = registador tudo-ou-nada de surface specs de 20 B (`{kind, flag, format, type, id}`; kind 2 ou 7; kind 7 exige format=2, type=1; entradas de 24 B no vector `+0x1b0`); único chamador `126f03` — só o tipo `0x11` (VIGNETTE) empurra directamente um elemento kind 7 (C38); tipo `0x16` põe `[r15+0xe0] = 1` e `+0x1d8 = 1`; bitmask de tipos = bits 1, 4, 6, 7, 12, 19 (C40). `1376b0` (271 B) = limpeza do vector (Dealloc ×2 + free por entrada — o "double Dealloc" não é bug). Elenco: `125b70` accessor do singleton (`&DAT_1802c4620`, ctor `133b20`); `137880` limpeza total; `1389b0` release do stream sob lock; `134290` teardown (Dealloc ×4, `NvVFX_CudaStreamDestroy`, `134220(+0x138)`); `137c10` compositor retarget (valida inW/inH, primeiro registo via `136910`); `1223a0` logger (`"[OFEFCT] " + msg + " | RTXCameraErrorStatus=" + level`); thunks lazy `11d440`/`11d6f0`/`11d600`/`11d8e0`/`1052e0`/`11de30`; `NvCVImage+0x20` = ponteiro do buffer de píxeis (C39: `singleton+0x58` = `imagem1+0x20`).
- **(CORRIGIDO — ver C50/C55) `12b5b0` (itens 172–173):** BackgroundSourceSwap (5.347 B), chamado de PushVideoFrame `12b070` (1.329 B) via trampolim `0x115300` (null-check, sem `.pdata`; chamador do trampolim DESCONHECIDO). Assinatura `(sessão, frameData*, frameSize, inH, inW, frameMeta)`; sessão `+0x80` formato, `+0x310` cópia, `+0x618` grafo, `+0x880` `NvCVImage*` do frame wrapper, `+0x8fc/0x8f8/0x900` último frame aceite, `+0x908/+0x910` fps da fonte de fundo, `+0x2a8` geração, `+0x2b0` estado (2=running, 3=error), `+0x2b4` código (`-40` frame inválido, `-7503` retarget/init, `-7505` queue/process, `-21`), `+0x2b8` geração copiada, `+0x2c0` byte media, `+0x2c8` condvar. Blob de presets de 0x2b8 B (só se o qword em `rsp+0x128` for 0): sentinelas −1.0f, movaps de `0x180245bf0`/`0x180245c00`, `+0x2a0` = 21 (QualityLevel), `+0x2a4` = 0.5f (Strength), `+0x2b0` = 2, `+0x2b4` = 1. `076000` = merge/aplicação de presets (papel exacto DESCONHECIDO); `076bc0` = cópia do struct (256 B). **C55 (39):** `076000` é insert de `std::unordered_map` (FNV-1a), não merge/aplicação de presets. **C50 (39):** `076bc0` não é cópia de 256 B — copia 9 dwords `+0x00..+0x20`, um contentor em `+0x28` e campos até `+0x78`; `rsp+0x128` é o campo `+0x38` do contentor embutido do struct de formato (gate constante-verdadeiro). `NvCVImage_Create` (8 args) e `NvCVImage_Realloc` (8 args) com (BGRA, U8, CHUNKY, CPU, align 1); `imagem+0x20 = param_2` (ponteiro dos dados do frame). Thread de fundo: `_beginthreadex(0, 0, 0x16610, arg, 0, &tid)` — proc `0x16610` não descompilado. **C61 (39):** `0x16610` é o trampolim genérico de arranque de `_beginthreadex` (par `{obj, fn}` de 16 B no heap). Quem escreve `sessão+0xc/+0x10` a montante DESCONHECIDO.
- **fps (itens 174–175):** valores = `selectedResolution.framerateNumerator/Denominator` do JS, verbatim (setter `0x55d00` → `this+0x130/+0x134` → caso 7 `+0x30/+0x34` → SetObject(36) → `singleton+0x3058/+0x305c` **(C286 (42))** → `33830` → `7d800` → `122460` → slot 14); omissão da app 30/1; zero constantes 30000/1001 em JS/`.node`/Core **(C93 (40): ERRADO em parte — a constante 30000 ocorre 5× como timeout/campo de struct (fns `0x2af0`, `0x2b30`, `0x12f330`, `0x191760` ×2), nunca como fps; 1001 ocorre 0×; a conclusão (fps 30/1) mantém-se)**; valor por câmara depende da enumeração do dispositivo (só captura live). `122200` (45 B, sem `.pdata`): `fps = num/den` de `grafo+0x198/+0x19c`, 0.0 se qualquer um for 0; exactamente 2 chamadores directos (`122460` em `122670`, `1286a0` em `128a14` — log de latência alta, evento 25).
- **(CORRIGIDO — ver C48/C49) Lookaway (item 165):** zero `lookAway` no Core, no `.node` e no JS (bundle do renderer `main.9a096b52.js` extraído do `app.asar`); packer do `.node` (`0x51ca0`) copia a série `param_1 + 0x80..0x1a8` por `memcpy` sem escrita pontual; único writer conhecido de `registo+0x58` é `13cd00` (0x200 B, sem `.pdata`, não descompilado — `createFunction` falhou). **C48 (39):** `13cd00` NÃO é writer de `registo+0x58` — é o slot 3 do GazeWarp (setter de EyeSizeSensitivity, 70 B, descompilado no projecto fresco); o padrão `cmp *(%r8+0x58),%r8b` não existe no DLL.; o registo é construído a zero (`132dc0` em `126460`: `MOVL $0x0,0x58(%r8)`). **C49 (39):** `0x132dc0` não é um limite de instrução (está a meio do `lea` em `0x132dc2`, zero referências); `1322e0` é o pop do QueueManager.; lookaway = 0 em todos os efeitos activos. **C76 (40): lookaway FECHADO como negativo na R40 — nenhum escritor ≠ 0 de `registo+0x58` existe em todo o Core (item 353).** **(C304 (44): INVERTIDO — o lookaway É enviado (=1) pelo caminho do toggle; ver item 926.)**
- **(CORRIGIDO — ver C54) GazeWarp `+0x10` (item 166):** consumidor NÃO encontrado; C41/C42 — os 514 `call *0x10(%reg)` não são wrappers de setup de nó (`0xc7510`, 18 sítios, é descodificador de áudio MF; wrappers de topo são helpers COM/MF); espaço correcto: cadeia de setup do GazeWarp (`0x16a070` é ele próprio um slot 2 de pai — item 187). **C54 (39):** é o slot 2 do **Vignette** (vtable `0x247950`).. **RESOLVIDO na 40 → item 246: `nó+0x10` é flag byte 'inicializado/carregado' por efeito; GazeWarp SEM leitor e SEM escritor de =1.**
- **Thunk fora do Core (item 176):** varredura byte-exacta (qword `0x18021b5d0` e RVA `0x21b5d0`) em 28 módulos — zero referências; único hit qword (`vk_swiftshader.dll`) é ponteiro próprio do SwiftShader (base preferida partilhada `0x180000000`).
- **VSR slots 2/3 (itens 177–178):** slot 2 `0x16ee30` (1.953 B) = init/load (stream `+0x18`, ModelDir `+0x190`, slot 1, `NvVFX_SetCudaStream`, `NvVFX_Load`; não escreve `+0x188`); slot 3 `0x170c30` (57 B) = parameter setter — `param+0x2a0` → `+0x188` (QualityLevel), `param+0x2a4` → clamp [0,1] via `0x170ab0` → `+0x18c` (Strength), `+0x1b0 = 1` (C44/C45). Chamador do slot 3 entre 132 `call *0x18` não isolado (walker `16390` por descompilar, R39).
- **Custom actions (item 179):** `MaxineThinClientExt.dll` (1.249.392 B, 32-bit, base `0x10000000`, PDB `C:\b\6\s\Win_Clnt\MaxineThinClientSetup\Release\MaxineThinClientExt.pdb`): `SetInstallDirPermissions` (`0x55c0` → `0x5390`, SDDL `D:(A;CI;GA;;;WD)`, `SetNamedSecurityInfoW`); `RunTimeConfig` (`0x7680`+`0x9720`) só config; zero imports `CopyFile`.
- **Singleton (item 180):** nome C++ DESCONHECIDO; C46 — `0x30e50`/`0x31180` são handlers de chegada/remoção de adaptador de display, não singletons; dtor `0x24290` nunca faz join de `+0xf708` (join pré-dtor); accessor `0x2e520` amostrado fora das exports sem nome de classe; `.node` strings só `InitializeMaxineThinClientCore`, `LoadMaxineThinClientDLL`, `MaxineCoreLoadAndInitializeCheck::…`.
- **Struct 0x170 B (item 181):** `+0x98` nomeado (`bnr`/`rec`/`studio_voice`/`bnr_strength`/`bnr_rec_strength`/`rec_strength`=`min(...)`, dword `+0x18` DESCONHECIDO); C47 — `+0x18` é config combinada de media source; `0x7d390` = `initAudioProcessorOffline` (1.129 B, lido por inteiro).
- **Payloads (item 182):** chave 74 — `+0x00` = `stopAudioDump`, `+0x38` = `stopLocalAudioDump` (pelos logs do Core), 6 `string_view`s sem nome; chave 60 — papéis dos 3 campos caracterizados, nomes literais DESCONHECIDOS; chave 81 — origens dos qwords + enum de estado 1–6 mapeados, nomes literais DESCONHECIDOS.
- **FaceTrack slot 2 / ModelDir (itens 183–186):** chamador do slot 2 **ENCONTRADO na 39 (item 203): `0x144d80`**, dispatcher por nome de efeito chamado pelo linker `149c80` em 4 sítios **(C244 (40): só 2 são em `149c80` (`0x14a413`, `0x14b144`); os outros 2 são em `1453e0` (`0x145922`, `0x146156`))**; origem do VALOR **RESOLVIDA na 39 (item 208):** sistema OTA (`0x130ad0`/`getOTAPaths` → static 15×260 B → blob no grafo via `126460` → `144d80` → slot 2 → `NvAR_SetString`); `0x2c9f0` lê só `av_stream_dump_config`; `0x19aec0` (3 chamadores) lê só thresholds de performance e `effect_processor_type`; `0x91840` (item 188) lê só `effect_processor_type`; origem do VALOR excluída de .node, 19 SetObject, `global_config.*`, worker `0x5b170` (chaves 24/38/61) e máquina de estados do `.node`; não há equivalente live do loop de callback offline `0x7e120` tipo 2 (init live por descompilar por inteiro, R39). Laterais (itens 187–189): `151410`/`1517c0` chamam o slot 2 do próprio nó frame-gen com a string em `+0x188`; packer do `.node` em `0x51ca0` (16.377 B), struct de efeito de 0x58 B, `memcpy` em `0x51d70` (C43).
- **Ghidra (item 190):** re-import fresco + re-análise completa (`ghidra_proj_r38c_fresh`, 3m24s) resolveu 8/9 (`0x1672a0` 6.031 B, `0x158620` 4.379 B, `0x162ce0` 5.464 B, `0x16ac60` 5.665 B, `0x13d790` 5.477 B, `0x13b230` 153 B dtor FaceDetect, `0x13b680` 263 B dtor FaceTrack, `0x11e690` 191 B trampolim lazy); só `0x9820` persiste (`IllegalArgumentException: Function body must contain the entrypoint`; código válido, zero xrefs, janela `0x9600–0x9aaf` não descoberta; sonda `Probe9820.java`). **C68 (39):** era erro de endereço (`18009820` em vez de `180009820`); com os VAs correctos o analisador já tinha criado as funções (nomes/símbolos/tamanhos = `.pdata`); a região tem 303 rótulos sem gap > 0x40. **C70 (39):** as conclusões da sonda R38 ficam substituídas pelos itens 222–223.. Regra nova em `SETUP_GHIDRA.md` §8.
- **Alvo `0x76d80` (item 191):** negativo mantém-se.
- **Correções C35–C47 à 37/36/35:** C35 (builder de `+0x00` existe — `12b5b0`; flag de origem); C36 (`121d30` copia `+0x6c` e `+0x6d`, não `+0x24`); C37 (`136910` tem 3 chamadores); C38 (array de `137460` só kind 7 — auto-correcção da Parte A); C39 (`+0x58` = `imagem1+0x20` — auto-correcção); C40 (bitmask bits 1, 4, 6, 7, 12, 19 — auto-correcção); C41 (514 sites não são wrappers de nó); C42 (premissa da R38-3 invalidada por C41); C43 (packer do .node em `0x51ca0`); C44 (slot 3 do VSR escreve QualityLevel); C45 (slot 3 é writer, slot 4 é getter); C46 (`0x30e50`/`0x31180` não são singletons); C47 (`+0x18` = config combinada de media source).
- **v0.4:** nenhum item novo — reforços: fps flui da config da app com omissão 30/1 verbatim (validar os ranges no setter); preencher o buffer composto a preto opaco após (re)alocar; registo de preset tudo-ou-nada; flag de origem do formato (0 live / 1 fundo).
- **#4 estreitado:** origem do VALOR do ModelDir **RESOLVIDA na 39 (item 208 — OTA)**; a cadeia do ModelDir está agora fechada de ponta a ponta; a pose em si continua dentro do `nvARPose.dll`/modelo.

  §10.57. Abertos para a 39: nome C++ do campo `+0x00` e writer de `sessão+0xc/+0x10`; writer de lookaway ≠ 0 (`13cd00` por descompilar); consumidor de GazeWarp `nó+0x10` (vtable de `0x16a070`); chamador do FaceTrack slot 2 e origem do VALOR do ModelDir (init live `128fb0`/`12b5b0` por inteiro; `GetModuleFileName`); chamador do VSR slot 3 (walker `16390`); nome C++ do singleton `0x2b2f70` e nomes literais das chaves 60/81/74 e de `+0x18`/`+0xd0`; G13/G7/G9 (verificações); G14/G15/G20; papéis de `076000`/`1206f0`/`122370`/`0x16610`/`19e4f0`; causa exacta do Ghidra em `0x9820`; segunda confirmação do range do QualityLevel; valor de fps por câmara, latência real e v0.4 (só o teste live no PC do Tonny); reconstrução da numeração 1–48 (G18). OTA offline só com decisão do Tonny.

### 10.58 Trigésima nona rodada — ModelDir RESOLVIDO (OTA), chamador do FaceTrack slot 2 ENCONTRADO, `0x9820` era erro de endereço, QualityLevel com 2ª confirmação, G7/G9/G18 fechados (2026-12-04/05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA39.md`. Três frentes em paralelo (Parte A: grafo/lookaway/slot 2, Ghidra `ghidra_proj_r39a`; Parte B: ModelDir/nomes/papéis, Ghidra `ghidra_proj_r39b` + `ghidra_proj_r39b_fresh`; Parte C: roteiro/`0x9820`/QualityLevel/numeração, Ghidra `ghidra_proj_r39c` + `ghidra_proj_r39c_fresh`). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #4 estreitado: a cadeia do ModelDir está fechada de ponta a ponta; a pose em si continua dentro do `nvARPose.dll`/modelo.

- **ModelDir (itens 208–210):** origem do VALOR RESOLVIDA — sistema OTA: `0x130ad0` (init OTA, via guarda `0x130aa0` a partir de `0x122230`) constrói 6 registos OTA (`nvbcast`, `nvbcast_vfx_gs`, `nvbcast_ar_fd`, `nvbcast_vfx_lld`, `nvbcast_ar_gw`, `nvbcast_vfx_rl`) **(C280 (41): o `getOTAPaths` é `0x130ad0`; `0x11c000` é o entry helper de OTA, que valida e delega a `0x11b760`)** e chama `0x11c000` (`getOTAPaths`), que preenche um blob de 15 slots × 260 B (`MAX_PATH`) no magic static `0x1802ac400` (getter `0x130a30`); slot 0 = directório base do SDK, slot 1 → GreenScreen, slot 4 → FaceTrack/FaceBoxDetection, slot 7 → Denoising, slot 8 → Gaze/Vignette/VSR, slot 14 → Relighting. `0x126460` (reconcile, em `0x127114`) copia o blob inteiro de 0xf3c B para cada novo objecto de grafo em `+0x129` **(C210 (40): o destino da cópia do blob é o node-manager (`*(grafo+0x58)`), não o grafo)** e põe o flag `+0x128 = 1`. Quatro carregadores de DLL partilham o slot 0 do static como directório base do SDK — nvAR (`0x154740`, env `NV_AR_SDK_PATH`), NVCVImage (`0x11c6c0`, env `NV_VIDEO_EFFECTS_PATH`), nppidei (`0x170fc0`)/nppig (`0x171470`, registo `RBXInstallLocation` via `0x170c70`, `%ProgramFiles%` fallbacks, `USE_APP_PATH`). Censo `GetModuleFileName`: avenida REFUTADA (5 sítios do Core + 4 do `.node`, nenhum constrói caminho de modelo; VAs correctos: `"ModelDir"` `0x1802494b8`, `"NvAR_Parameter_Config_ModelDir"` `0x1802498a8` — C60).
- **FaceTrack slot 2 (itens 203–204):** chamador ENCONTRADO — `0x144d80`, dispatcher de slot 2 por nome de efeito, chamado pelo linker `149c80` em 4 sítios **(C244 (40): só 2 são em `149c80` (`0x14a413`, `0x14b144`); os outros 2 são em `1453e0` (`0x145922`, `0x146156`))**; passa o campo de grafo correspondente (`+0x539` FaceTrack/FaceBoxDetection **e Vignette (slot 4)**, `+0x22d` GreenScreen, `+0x949` Gaze/VSR (slot 8), `+0x845` Denoising, `+0xf61` Relighting) **(C245 (40): Vignette → `+0x539`, VideoSuperRes → `+0x949`; o resumo anterior punha Vignette em `+0x949` por erro (B1.4))** como `param_3` ao slot 2 do nó, depois de copiar a string para a pilha (`007f00`) — ModelDir copiado em todos os níveis. Slot 2 do FaceTrack (`160d30`) reencaminha para os 3 sub-nós (`+0x170`/`+0x4c8`/`+0x350`) e não guarda ModelDir (C59). Chamadas de slot 2 são indirectas por registo (o grep `call *0x10(%reg)` encontra zero em código de grafo). Censo corrigido: `0x10a960`/`0x10ae00`/`0x10dc70` são walks de buckets de unordered_map (C67); `0xf1cef` por resolver **(R40, item 249: RESOLVIDO — dispatcher de jump-table de 6 vias, sem loop; C77 (40): `0xf1cef` NÃO itera nenhuma lista)**.
- **Lookaway / formato (itens 192–199):** `13cd00` = slot 3 do GazeWarp (setter de EyeSizeSensitivity), NÃO writer de `registo+0x58` (C48); `0x132dc0` não é limite de instrução, `1322e0` é o pop do QueueManager (C49); header do registo: 0x2c0 B, `+0x00` = tipo de efeito; cadeia do lookaway completa até ao NvAR, mas o writer de lookaway ≠ 0 continua DESCONHECIDO. `rsp+0x128` em `12b5b0` = campo `+0x38` do contentor embutido do struct de formato (gate constante-verdadeiro — C50); `076bc0` não é cópia de 256 B; chamadores do trampolim `0x115300` ENCONTRADOS (`0x79e80`/`0x79ea0` via accessor `0x2e520`); nome de `+0x00` e writer de `sessão+0xc/+0x10` DESCONHECIDOS.
- **Vtables / VSR slot 3 (itens 200–206):** `0x16a070` = slot 2 do Vignette (C54); mapa completo das 12 vtables (15 slots cada, RTTI); AIGS tem 15 slots, não 12 (C51); `15e5e0` é fantasma de dessincronização do objdump (C53); consumidor de `+0x10` DESCONHECIDO. Chamador do VSR slot 3 DESCONHECIDO (132 sítios `call *0x18` triados); `16390` é helper de inserção de stream `std::basic_ostream`, NÃO walker (C52); `Disasm16390.java` falha a compilar.
- **Nomes / singleton / papéis (itens 211–221):** avenida RTTI FECHADA para o nome do singleton — classe não-polimórfica, sem nome no binário (C58). `0x16610` = trampolim genérico de `_beginthreadex` (C61). `0x19e4f0` = release refcounted com sync de stream CUDA (classe DESCONHECIDA). `076000` = insert de unordered_map (C55); `04e1b0` = crescimento de vector; `1206f0` = insert de mapa (contrato DESCONHECIDO); `122370` = submit do queue-manager; `1285a0` = cópia de registo 0x2b8 B + fixup VSR (C63). Singleton: `+0x138/+0x140` vector de `NvCVImage*`, `+0x150/+0x158` segundo intervalo (tipo DESCONHECIDO), `+0x168` 5.ª imagem, `+0x30` = contagem de bits do bitset (C66). `0x151410` = FrameGeneration::ProcessFrame; `0x1220d0` = destrutor do FrameGeneration (C65). `0x1453e0`/`0x149c80` = (re)inicializadores do grafo. Copy/move ctors `0x20c50`/`0x20d00`/`0x20e70` resolvidos por desmontagem manual — o Ghidra falha neles mesmo em projecto fresco (C64).
- **`0x9820` (itens 222–224):** causa RESOLVIDA — erro de endereço (`18009820` em vez de `180009820`); com os VAs correctos o analisador já tinha criado as funções (nomes/símbolos/tamanhos = `.pdata`; 303 rótulos, sem gap > 0x40). Sonda `Probe9820b.java` prova os dois lados (C68–C70). `NVMXNCLT_InitializeMaxineThinClientCore` descompilado: valida `param_1 != 0`, exige `param_2 == 0x28` (40 B), delega a `0x36d70` (C69). Janela de exportações 0x9600–0x9ab0 mapeada (10 exports NVMXNCLT); DLL tem 38 exports no total (C74, coordenador). C75 (coordenador): `0x9820` era erro de endereço, não dessincronização.
- **Roteiro (itens 225–240):** G13 parcial — despacho de blending no host mapeado (`1567e0` 15 kernels, `0x134470`, `1562f0` OverZero/OverConstant, modos 2/7) + semântica "over" documentada (NvCVImage API Guide); fórmula por píxel DESCONHECIDA (SASS; PTX 8.7/sm_52 no fatbin sem `.entry` dos kernels; sem `cuobjdump`/`nvdisasm`); âmbito corrigido (compositor de fundo, não blend do remendo ocular). G7 FECHADO — números do STED verificados e refutados como números do Maxine (C72). G9 FECHADO — flag `DetectClosure` on/off, nunca ajustado; sem limiar numérico no executável. G14 parcial — papel dos 3 IDs NvAPI refinado (`0x19a0c0`, VAs `0x18019a0f3`/`0x18019a171`/`0x18019a18b` — C71); nomes DESCONHECIDOS. G15 sem novidade. G20 parcial — negativo reforçado. QualityLevel: 2ª confirmação independente (VFX Python Bindings + VFX SDK 1.3.0 PDF §8) e ausência de tabela no Core provada ao nível da instrução (valor em bruto de `+0x188` → `NvVFX_SetU32`, só o retorno verificado). G18 FECHADO como veredicto negativo (numeração 1–48 não reconstruível). Pendências de teste live registadas (item 239).
- **Correções C48–C75** (ver PLANO §7.41).
- **v0.4:** nenhum item novo — reforços: resolver os caminhos dos modelos uma vez no arranque e passá-los por cópia a cada efeito; validar o range no setter antes de aplicar; o blending Maxine verificável é o despacho do compositor de fundo; a guarda de oclusão de dois sinais continua a ser a única defesa mensurável; não usar os números do STED como especificação do modelo embarcado.
- **#4 estreitado:** a cadeia do ModelDir está agora fechada de ponta a ponta; a pose em si continua dentro do `nvARPose.dll`/modelo.

  §10.58. Abertos para a 40: writer de lookaway ≠ 0 (origem de `param+0x40`; identidade de `0xc3bf0`); consumidor de GazeWarp `nó+0x10` + writer de `+0x10 = 1`; chamador do VSR slot 3 (`170c30`); `0xf1cef`; contratos de `0x136910`/`0x121000`/`0x128380` e de `0x1206f0`; nomes de `+0x18`/`+0xd0`, do dword `+0x18` de `+0x98` e das chaves 60/81/74; nome C++ do singleton `0x2b2f70` e classe do objecto de `19e4f0`; writer de `sessão+0xc/+0x10` e nome C++ de `+0x00`; writers dos sub-nós do FaceTrack e helpers `161f80`/`15b9c0`; classe de dessincronização do Ghidra + correcção do `Disasm16390.java`; fórmula SASS dos kernels de composite e slots OTA 2/3/5/6/9–13; fps por câmara, latência real e v0.4 (só o teste live no PC do Tonny). OTA offline só com decisão do Tonny.

### 10.59 Quadragésima rodada — Lookaway FECHADO como negativo, chamador do VSR slot 3 ENCONTRADO (`14c1b0`), contratos de `136910`/`121000`/`128380`/`1206f0` resolvidos, `0xf1cef` é dispatcher de jump-table, `+0xd0` é o struct de formato, gateway MCP mapeado, cooldown de latência é 120 s (não 60 s) (2026-12-05)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA40.md` (§0–§2). 51 frentes em paralelo (A–AY). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.

- **Lookaway (item 353) — CORRIGIDO na R44 (C304):** o veredicto 'FECHADO como negativo' valia só para o caminho preset/reconcile; o lookaway **É** enviado (=1) pelo caminho do toggle (item 926). O candidato da R39 (`registo+0x58` = `blob+0x50`) tinha o OFFSET ERRADO (C76).
- **Chamador do VSR slot 3 (itens 247/358) — ENCONTRADO: `0x14c1b0`.** `0xf1cef` (item 249) é dispatcher de jump-table de 6 vias, sem loop (C77).
- **Contratos resolvidos (itens 254/350, 255/357):** `136910`/`121000`/`128380` (reconcile) e `1206f0` = insert de `unordered_map<int,24B>` (semântica parcialmente fixada); `+0xd0` é o struct de formato.
- **Gateway MCP local mapeado (`127.0.0.1:18100–18109`).**
- **Cooldown de latência é 120 s, não 60 s (C94, item 411):** o portão em `1286a0` exige `(now_ns − last_ns)/60.000.000.000 >= 2`; a R13 leu o comparador como '> 1'.
- **Correções C76–C277** (ver índice §4); itens 241–690.
- **Nota de síntese (R41):** as secções da Rodada 40 faltavam nos 4 mestres — a síntese da R40 (relatório de 50 linhas, só §0–§2) nunca as acrescentou. Acrescentadas agora na síntese da R41 (§7.42/§10.59/§4.42 + nota R40 no PIPELINE + linhas R40/R41 no ANALISE §12). O relatório da R40 não foi editado (história congelada).

  §10.59. Abertos para a 41: F1 (pesos no instalador), F2 (OTA: quando/para onde), F3 (offline: NvAR_Load/ModelDir), housekeeping (C76–C277 + A1–A11), OLHOS (foco nos olhos, L1 adiantado + P1). Itens de teste live no FIM DA FILA (A16).

### 10.60 Quadragésima primeira rodada — Os olhos são um invólucro fino em volta de um efeito fechado (patch único 256×64, regenerado — não deslocado); nenhum peso no instalador; OTA dispara 1× na primeira inicialização do Core; offline falha seco sem os modelos (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA41.md`. Cinco frentes em paralelo — OLHOS (prioritária), F1, F2, F3, housekeeping. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #4 estreitados, não resolvidos.

- **OLHOS (itens 691–709) — a cadeia dos olhos:** o quadro entra inteiro no FaceTrack, que detecta o rosto, suaviza o centro e entrega um quadro recortado/reescalado; o GazeWarp entrega-o **inteiro** ao efeito `GazeRedirection` dentro do `nvARPose.dll`; tudo o que é olho — landmarks, pose 6DOF, normalização, recorte, rede — acontece lá dentro. O Core nunca vê um landmark nem calcula um deslocamento: só liga buffers, passa 7 parâmetros e lê de volta vetores que ninguém no Core lê. **O recorte é um único remendo 256×64 px com os dois olhos juntos**, cortado do quadro já normalizado pela pose (blog NVIDIA 2023-01-12; negativo no Core: zero `256`/`64`). Landmarks da região: esquema público iBUG 68 pontos — olho direito 36–41, olho esquerdo 42–47; centros = média de (37,38,40,41) e (43,44,46,47) — esquema público, **não verificado dentro do Core** (parcial, item 698). **Não há fórmula olhar→px no host:** o vetor de olhar (2 floats) é saída, não entrada; o decoder **regenera** o patch inteiro; o efeito reduz-se progressivamente e desliga-se além dos limiares (olhar 20°/30°, cabeça pitch 15°/25°, yaw 25°/30°, docs NIM). GazeWarp Run `168a60` verificado por assembly (1.211 instruções); `NvAR_Run` tem só 2 chamadores no Core (FaceDetect, GazeWarp); mutex global com timeout 5.000 ms (fluxo pós-timeout RESOLVIDO na R42, C287: o timeout NÃO loga — stringstream construído e destruído sem logger — o Run continua em `1696ea` e o `ReleaseMutex` é incondicional, fail-open). Tradução CPU: 9 acções no relatório §3.0, para o `CHECKLIST_NOSSO.md`.
- **F1 (itens 710–723) — nenhum peso no instalador (CONFIRMADO):** nova listagem `7z l` (283 entradas = 265 arquivos + 18 diretórios, 733.905.263 B); varredura de 17 extensões de modelo: 0 ficheiros; 26 DLLs por secção + entropia (máx. 7,11 em `.text`); `.nv_fatb` = 5 módulos PTX 8.7 + 5 cubins (kernels CUDA, não pesos); pacote "NvModels" é o downloader OTA; `FeatureVersionList.txt` lista 9 pacotes v0.8.0 sem ficheiro local. **C282:** as duas cópias do `opencv_world4100.dll` não são byte-idênticas (mesma build 4.10.0; 5.751 bytes diferem — só PE CheckSum + overlay Authenticode).
- **F2 (itens 724–738) — OTA:** o Core nunca baixa nada. Gatilho de vídeo = primeira inicialização do Core (`0x36d70` → `0x3e480` → `0x122230` → `0x130aa0` → `0x130ad0`, 1× por processo); gatilho de áudio = primeira validação do processador de áudio; quem baixa é o utilitário `NvBroadcastInstallerOTAUtility.exe`, na instalação. Caminhos via `nvngx.dll` (`NVSDK_NGX_OTA_UPDATES_GetPath`, registo `NGXPath`/`FullPath`); 6 registos de vídeo → slots 0, 1, 4, 7, 8, 14; nenhuma URL no Core nem no utilitário. **C278:** `ar_gw` → slot 8 (+0x828), `vfx_rl` → slot 14 (+0xe40). **C279:** nome de exibição `"NVIDIA MaxineThinClient Dependency DLLs"`. **C280:** `0x11c000` é o entry helper de OTA; o `getOTAPaths` é `0x130ad0`. **C281:** driver mínimo 572.61 (double, qword `0x4081e4e147ae147b`).
- **F3 (itens 739–752) — offline:** nenhum slot 2 salta o `Load` com `ModelDir` vazio (a guarda salta só o `SetString`); o offline **não tem carregador próprio** — usa o mesmo `setEffectCombinations` do live (`ProcessMediaFile → … → 0x144d80 → slot 2 → Load`); falha de vídeo é fatal, falha de áudio = bypass. O offline precisa, por ordem: GPU RTX, DLLs do SDK carregáveis, diretórios de slot OTA (0/1/4/7/8/14), ficheiros de modelo (nomes DESCONHECIDOS do lado do Core). Tabela NvCV completa extraída da cópia do Core a `0x11d0b0`; 0x13 é código próprio do Core, não NvCV.
- **Housekeeping:** lote C76–C277 + auditoria A1–A11 fechado (261 verificações, 0 falhas); 46 linhas §4 truncadas reparadas, 53 continuam (D2, R42); índice duplicado substituído por ponteiro; **C283:** vtable FaceTrack adjudicada — 15 entradas (slots 12–14 = `0xfec0`, `0xff20`, `0x161920`); **C284:** a afirmação da síntese da R40 sobre as linhas "60 s" era falsa — a correcção foi feita agora pelo lote da R41.
- **Correções C278–C284** (ver índice §4); itens 691–753 (49 por inteiro, 14 parciais).

  §10.60. Abertos para a 42: F4–F5 + listagem da R41 §6 (F2 11 alvos, F3 4, F1 4, OLHOS D-OLHOS-3/4/5, housekeeping D2/D4/D5; follow-up: 9 traduções CPU para o `CHECKLIST_NOSSO.md`). Itens de teste live no FIM DA FILA (A16).


### 10.61 Quadragésima segunda rodada — Instalador vs instalado por censo (265 = 117 + 144 + 4 órfãos); 0 pesos no payload, conclusão formal; handshake Verify resolvido; mutex sem log; ninguém lê as saídas do olhar (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA42.md`. Seis frentes em paralelo — F4+F5, §6 F1/F2/F3, OLHOS, D2, D4+D5, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #3 estreitados, não resolvidos.

- **F4+F5 (itens 754–773) — instalador vs instalado + 0 pesos (CONFIRMADO, 2.ª verificação):** stub SFX 7-Zip genérico de 2010, config vazia (20 B), cauda Authenticode 10.682 B; payload re-confirmado (283 entradas, 0 diffs de tamanho/CRC em 284 blocos vs R41); **censo com fecho aritmético 265 = 117 instalados + 144 só-instalação + 4 órfãos** (o 4.º é novo: `skillspector-baseline.yaml` — C290); ordem MSVCRT → VAD → VC → Client → Models (OTA) → `--wmb` → LaunchApp; sub-pacote fantasma `NvMaxineDependencies`; OTA ~1,5 GB orçados, quem baixa é o utilitário na instalação; **`skipotadownload=true` registado, leitor DESCONHECIDO**; **C289:** `vc_redist` é local no payload, não download externo; mapa final por camada; a instalação também apaga (71+ deletes, inclui o utilitário OTA que vivia em `NvVirtualCamera\`); veredicto formal F5: **0 pesos no payload** (20 padrões de extensão, 0 ocorrências; `.nv_fatb` = kernels CUDA; ressalva da `NVPrxy32.dll` fechada na mesma rodada pela S6-2); segundo par "mesmo tamanho, bytes diferentes" (`MaxineThinClientExt.dll`, CRCs `18EFB36F` vs `A0FEBC20`).
- **§6 F1/F2/F3 (itens 774–792) — listagem da R41 §6:** diff exacto da overlay opencv (121 ranges, 5.751 B: 3 B CheckSum + 5.748 B de certificado); **`NVPrxy32.dll` verificada por secção** (1.060.976 B, 6 secções standard, nenhuma de peso — fecha o item 714); 5 `.hdr` todos `#?RADIANCE`; `.bin` fechado pelo limite G16; exports NvAFX confirmados por byte read (`NvAFX_Load`/`NvAFX_Run`); campos `u32?` do GetPath = padding (+0x18 real, significado DESCONHECIDO); dword 113 estreitado (1 = base, 113 = modelo); **handshake Verify RESOLVIDO** (a extensão espera; Core e utilitário só criam + sinalizam `_0`; mismatch real é por-feature, não por-GPU; struct+0x70 = 0 provado); slots OTA 2/3/5/6/9–13 nunca tocados (4 sites `+0x129` adjudicados como áudio); static +0x04=−1 é valor inicial (sentinela deviceIndex=−1, inferência); wstrings 1/2 sem dono; **mic profiles + origem do `model_path` RESOLVIDOS** (`0x111240` Init, 4 ramos; `0x10efb0` scan de `.trtpkg`; `"UpdateMicProfilesOTAPath"` é só log); nomes de modelo por slot = scan em runtime, sem nomes fixos; produtor do +19 = cópias verbatim (bytes 0x98–0x9F sem semântica); ModelDir default do NvVFX DESCONHECIDO; `vfx_rl` — hipótese 3 (manifesto antigo) é a mais forte; `skipotadownload` sem leitor (só o motor NVI2); GetPath-download dentro do `nvngx.dll` DESCONHECIDO; duas listas do utilitário (`nvbcast_*` 10 vs `nvbroadcast_*` 8).
- **OLHOS (itens 793–801) — os 3 restos da R41 fechados:** **D-OLHOS-4: o mutex NÃO loga** (stringstream construído e destruído sem logger — C287 corrige o item 706; o Run continua em `1696ea`, `ReleaseMutex` incondicional — fail-open); timeout não distingue `TIMEOUT`/`ABANDONED`/`FAILED`; **D-OLHOS-5: `19d0d0`/`19e650` = wrappers CUDA com trace** (`cudaEventRecord`/`cudaStreamWaitEvent`), `13ce60` = sync de streams por quadro, `16a26c` = rótulo no Run da `NvMaxineVignette` (a vinheta segue o rosto); **D-OLHOS-3: ninguém lê as saídas do GazeWarp fora do Core** (negativo com a cadeia completa: `.node` só pede `0x53`/`0x54` = `GetPreviewState`/`CopyPreviewFrame`; `main.js` 932 strings, 0 de olhar; asar 0 ocorrências); **C288:** o payload tem 1 ficheiro `.node`, não 7.
- **Housekeeping:** D2 — **53/53 linhas §4 reparadas, 0 truncadas restantes** (índice md5 `78766974…`); **D4: `memSpace` é 1/0/1/2, tabela CAS1 correcta (C285)**; **D5: o worker caso 36 escreve no singleton, não na sessão (C286)**; CHECKLIST — as 9 traduções CPU do OLHOS §7 entraram no canónico (md5 `5f61b271…`); cópias `teste-02/` e `upload-organizado-rust/docs/` sincronizadas.
- **Correções C285–C290** (ver índice §4); itens 754–801 (37 por inteiro, 11 parciais); 9 itens parciais da R41 passaram a por inteiro (706, 713, 714, 721, 730, 731, 735, 737, 748).

  §10.61. Abertos para a 43: L2+L3 + listagem da R42 §6 (F4+F5 9 alvos, §6 7+1, OLHOS R43-1/2/3, D2 H-D2-2, D4+D5 P-AS9 + nome do singleton). Itens de teste live no FIM DA FILA (A16).

### 10.62 Quadragésima terceira rodada — Por que 68 landmarks e por que QualityLevel 21; listagem da R42 §6 fechada; provedor CUDA resolvido; D-OLHOS-2 fechado; fade e matriz provados negativos no Core (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA43.md`. Seis frentes em paralelo — L2, L3, LISTA-A, LISTA-B, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados, não resolvidos.

- **L2 (itens 802–816) — por que 68 landmarks:** o 68 nasce num só lugar — literal `0x44` no ctor embutido do GazeWarp, na fábrica `13bbc0` (`movl $0x44,0x158(%rbx)`); propriedade `NvAR_Parameter_Config_Landmarks_Size` do AR SDK (aceita 68 ou 126); 68 = esquema Multi-PIE/iBUG 300-W, a variante menor — o efeito só precisa de pose + olhos, os 58 pontos extra do 126 custam inferência sem mudar a pose nem o patch; campo `nó+0x158` escrita 1×/leitura 1×; enviado por `NvAR_SetU32` no setup e falha **aborta** o setup; zero buffers de landmarks no Core; 126 não existe no Core; item 698 estreitado (índices 36–47 inverificáveis no Core). **C301:** "68 ou 126" no MAPA/ANALISE/PLANO = valores do SDK, não escolha do cliente.
- **L3 (itens 817–837) — por que QualityLevel 21:** 21 = `STREAMING_MEDIUM`, modo do VFX SDK para webcam/streaming, o equilibrado da família (23 é o máximo); cravado a literal em 7 sítios independentes, sempre com `Strength = 0.5f`; **ninguém decide em runtime nesta build** — sem UI, config, preset ou mensagem do app; único emissor ao NvVFX é o setup do VSR `0x16f5e0` (condicionado à dirty flag `+0x1b0`); slot 3 `0x170c30` escreve `+0x188` sem validar; dispatcher `0x14c1b0`; rota `SetObject` chave 65 → `0x64cc0` latente, sem remetente nesta build; bundle do renderer existe (`main.9a096b52.js`, QualityLevel 0×); `qualityMode` bool não mapeia para QualityLevel; notificação "quality-drop-lowend-GPU" é aviso, não mudança automática; mapa `CamSuperres`: {2,21}→"performance", {4,19,23}→"quality"; **C291:** preset builder `0x8f610` = 3.653 B, não ~57 KB; **C292:** caveat do item 307 fechado (bundle existe); **C293:** escritores de `+0x188` são fábrica + slot 3, defaults 21 do struct de formato têm 3 ctors; **C294:** pergunta (9) parcialmente fechada — init live `0x114da0` descompilado (654 B).
- **LISTA-A (itens 838–846) — 8 resolvidos, 1 DESCONHECIDO (slot dirs):** `skipotadownload` é leitura morta (literal existe em UTF-16LE, `0xec98c`; valor lido, nunca testado — download corre sempre que o gate RTX+driver ≥572.61 passa); `FeatureVersionList.txt` só em `--offline`, utilitário lançado sem argumentos, `install`=1 por omissão; `RunTimeConfig` + `SetInstallDirPermissions` resolvidos (SDDL `D:(A;CIOI;GA;;;WD)(A;CIOI;GA;;;AC)`, `auto_launch_on_reboot` em `global_config.json`); duas `MaxineThinClientExt.dll` diferem só em CheckSum + 560 B de certificado (mesmo código, assinado 2× com 9 s); `NvMaxineDependencies` resto de template inerte; `DownloadUrl` metadado de fallback NVI2, `MSVCRTExt.dll` não descarrega nada; ramo `else` de `copyNvStreamerConfigFiles` morto, sem `onError`; `RTXVoiceRemovalWarningMessage` só em 2 idiomas (0x0404, 0x0422), string morta. **C295–C300.**
- **LISTA-B (itens 847–870) — triagem das 46 perguntas do §0(f):** são **5 wstrings**, não 3; Unregister recebe 18 registos (rl/stdvoice NÃO ficam por desinstalar — S6-19 refutada); **memSpace RESOLVIDO** — header público `nvCVImage.h` (0=CPU, 1=GPU, 2=PINNED); **CAE4↔CAO2 RESOLVIDO** — mesmo `std::deque<double>` em FaceTrack+0x7e8; singleton: DESCONHECIDO provado irrecuperável (censo RTTI: 293 TDs, 558 COLs, 240 vtables); `0x155670` wrapper de `NvAR_SetU32`, DLL `nvARPose.dll`; **GazeWarp+0x1a8=EyeSizeSensitivity (int)**, +0x1ad=EnableLookAway; **CSTMGR RESOLVIDO**: estados 1=Listening, 2=Processing, 3=Playback, estado 4 não existe (rejeita id∉{1,2,3} com −5002); X1 resolvido como negativo; init live `0x114da0` descompilado (654 B); writer de sessão+0xc/+0x10 = o próprio ctor (valor 0); triagem: 44 únicas — resolvidas 7, negativas 4, estreitadas 4, ainda abertas 29 (antes da LISTA-A e do OLHOS).
- **OLHOS (itens 871–890) — os 3 restos da R42 fechados:** provedor CUDA essencialmente resolvido — Core usa só Driver API (`cu*`) de `nvcuda.dll` via `LoadLibraryExA`; ctor `1adda0` exige CUDA ≥12.0; carregador `1a1c90` usa `cuGetProcAddress_v2`; sonda de string vazia distingue stub (0x22=34); tabela 446 sítios/361 símbolos; wrappers são `cuEventRecord`/`cuStreamWaitEvent`; 26 métodos JS mapeados no init do `.node`; `captureNativeMediaPreviewFrame` re-encoda o último quadro em BMP data URL (teto 128 MB); gateway: 22 ficheiros, 0 ocorrências de gaze/GetObject; **D-OLHOS-2 FECHADO**: setter slot 3 `13cd00` (clamp 2–6, defeito 3, `-1`=defeito); fade NEGATIVO no Core (20.0f/25.0f 0 ocorrências); matriz de normalização NEGATIVA no Core (15 `NvAR_Parameter_*`, sem matriz); **C302:** delta do asar 4.724.580 estava CERTO; `/tmp/r42_main.js` e `/tmp/r42_effectService.js` são fatias a offset bruto; `main.js` verdadeiro SHA `193b549d…`.
- **CHECKLIST:** 22 entradas novas [ ] + 3 por referência (R42: 5 novas + 1 ref; R43: L2 5, L3 5, LA 2, OLHOS 5 novas + 2 refs; LISTA-B 0); canónico 290 → 542 linhas, md5 `72ac3589…`; cópias `teste-02/` e `upload-organizado-rust/docs/` sincronizadas; caminho real do espelho teste-02 é `teste-02/CHECKLIST_NOSSO.md` (não `teste-02/indicadores/`, que não existe).
- **Correções C291–C302** (ver índice §4); itens 802–890 (72 por inteiro, 17 parciais); 3 itens parciais da R42 passaram a por inteiro (760, 762, 790); 20 das 44 perguntas únicas do §0(f) resolvidas (16 + 4 negativas) e 6 estreitadas; 18 perguntas ainda abertas.

  §10.62. Abertos para a 44: L4+L5+L6 + listagem da R43 §6 (R44-L3-a…i, D-L2-1…4, LA-1…12, LB-1…6, OLHOS restos: D-OLHOS-6 parcial, D-OLHOS-7, campos da struct GetPreviewState, flag +0x10 do nó GazeWarp). Itens de teste live no FIM DA FILA (A16).

### 10.63 Quadragésima quarta rodada — L4 (ninguém decide 30 vs 60), L5 (dois ligadores, ligação só no reconcile), L6 (o lookaway É enviado — premissa da R40 invertida), LISTA (C301 decidido, item 873 estreitado), OLHOS (GetPreviewState resolvida, stub 36 corrigido), CHECKLIST (61 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA44.md`. Seis frentes em paralelo — L4, L5, L6, LISTA, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados.

- **L4 (itens 891–904) — ninguém "decide" 30 vs 60:** o fps é a taxa do modo de câmara escolhido pelo utilizador (lista de modos do hardware; matcher `_0x865a62`); os 5 presets da UI são todos 30 fps (só constrangimentos iniciais de pré-visualização); o Core quantiza para o preset interno mais próximo no slot 14 do FaceTrack (`0x161920`, tabela exactamente 2 entradas: 30→25/20/30/0.2f/0.08f, 60→50/40/60/0.2f/0.08f; empate fica em 30 via `jbe`). Cadeia completa: JS → `CoreCommApi` (`0x5bae0`) → ctor `0x55d00` caso 7 → state machine `0x57110` caso 7 (struct 0x50 B) → `SetObject(0x24)` → worker `0x5b170` caso 36 (halving de frame-gen, UUID lookup, VSR scan, escreve `singleton+0x3050..+0x305c`) → `33830` → `20e70` → `7d800` → `115310` → `12cd70` → `122460` → `121d30` → `grafo+0x114/+0x118` → `14c1b0` (teste de nome, `den!=0`, `fps=num/den`) → slot 14. Fora de gama: 24→30, 29.97→30, 45→30 (empate), 59.94→60, 120→60, 0→30; `den=0` → o slot 14 não corre; 24/120 não existem em lado nenhum. **C303:** o halving é normalização de frame-gen (`isFrameGenResolution`), não o palpite "resolução VSR ímpar" da R40-AU (AU3.2). Clarificação: o "slot 7" é o caso 7 do .node, não um slot de vtable.
- **L5 (itens 905–925) — dois ligadores, não um; a ligação NÃO é refeita por quadro:** `0x1453e0` (linkGraph, criação/reconfiguração) e `0x149c80` (retargetGraph, saída mudou), chamadores disjuntos, strings de erro distintas; a ligação só acontece no reconcile (`0x126460` → fresh/incremental/retarget → `0x146450`/`0x149230`/`0x14b770` → ligador → commit `0x14d110`), fica guardada como ponteiros `in/out` (`+0x50/+0x58`) em cada nó CHN; por quadro cada efeito lê os ponteiros já ligados. Binding explícito (validação por elo, flag "já inicializado" por nó em config+0xd8, só inicializa o que falta) vs reconstrução linear (cadeia linear + UM buffer temporário partilhado `config+0x20`; último nó `+0x58 = descritor-alvo`). Descritor-alvo (config+0xa0) = `{w,h,format,type,layout,memSpace}` — mapeamento exacto dos 8 args de `NvCVImage_Alloc` (asm autoritativo; o descompilador lê `byte@+6` onde o asm prova `byte@0x18`). Retarget por comparação de descritores (cache config+0x128 + flag pendente +0x140, só limpa no sucesso); só os nós sensíveis à resolução são destruídos e recriados (`vtable+0x50`); tag de log `"[OFEFCT] "` é um typo literal. Config do grafo mapeado (0x00 handle, 0x08 vector<CHN*>, 0x20 temporário, 0x60 destino, 0xa0 descritor, 0xa8 bindings, 0xc0 ids de preset, 0xd8 flags, 0x128 cache, 0x140 pendente, 0x144 preset id); registo hash FNV-1a de 64 bits; nó CHN com 11 virtuais mapeados por papel (nomes irrecuperáveis). Dispatcher de slots `0x14c1b0` corre ANTES de ligar (aspect ratio do FaceTrack por `vtable+0x70`; guarda nº de presets == nº de nós). Caminho rápido de parâmetros `0x129510` só re-despacha slots (preset em falta → 2 "preciso de reconcile"); `0x128fb0` (combinações) e `0x122460` (resolução, com atalho metadata-only). Cinco casos de mudança de elo; dirty flags por dono, só o sucesso limpa. Fail-fast com unlink do nó falho; nunca "usar o quadro anterior" nem "saltar o nó". Commit inter-grafo `0x14d110` (máscara AIGS, resize condicional ao FaceTrack, blur a seguir ao anterior, `0x14cad0` materializa o destino `+0x60`). Inicialização por nome (`0x144d80`, tabela de modelos no graphMgr; o Relighting regista o GreenScreen primeiro); `0x13c9c0` = mesmo reset no commit e no teardown; teardown `0x143cc0`. Três mutexes (reconcile, graph manager, `NBXStreamCaptureMutex` global com nome, timeout 5 s). Parar o grafo = sincronizar o stream CUDA primeiro (`0x19e4f0` → `0x19f290`).
- **L6 (itens 926–941) — a premissa está INVERTIDA: o lookaway É enviado (=1) sempre que o contacto ocular é ligado:** caminho do toggle `SetUint32` caso 8 (`0x5d000`, `mov $0x1,%r8b`) → `60650` ("enableEyecontact", Enable +0x00, EyeSize=3 +0x08, Lookaway +0x114) → `577a0` → `88c80` (só o tipo 8 lê `change+0x114 → struct+0xe60`) → `86ea0` → `8f610` ramo 1 (`blob+0x40 = 1`; `blob+0x3c = 1`) → `92b10` → `8f270` → `7b770` → `7ba20` → `115590` → `130100` → `129510` → `14c1b0` → slot 3 `13cd00` (`nó+0x1ad = blob+0x40`, dirty) → setup `1672a0` envia SEMPRE (`NvAR_SetU32("NvAR_Parameter_Config_EnableLookAway", +0x1ad)`, sem teste ao valor) → `NvAR_Load`; o Run não reenvia. Censo de `+0x1ad`: exactamente 2 acessos (escrita `0x18013cd39`, leitura `0x18016805c`). `SetObject` caso 8 também chama `60650` com `lookaway = payload[1]` (valor DESCONHECIDO). Zero `lookaway`/`LookAway` no .node e no main.js; remetente exacto do toggle DESCONHECIDO. Quirk: `blob+0x3c = 1` → o slot 3 fixa a sensibilidade em 2 depois de um toggle (o 3 da change struct é ignorado) — parece um bug, NÃO copiar. Classificação: capacidade sempre-ligada por decisão de produto (o cliente diverge do omissão 0 do NIM 1.0.0); a afinação vive no servidor (`video_client_config.json`, 4 chaves em `super_config_helper.json`, ficheiro ausente no payload). **C304:** item 353 corrigido (só valia para o caminho preset/reconcile). **C305:** R40-A §A4 — são 60 sítios `movdqa`, não 19, e são inicializações SSO de `std::string` vazias, não construtores de registos 0x2c0; `51ca0` é um parser de objectos JS.
- **LISTA (itens 942–986) — 15 resolvidos, 15 parciais, 10 DESCONHECIDOS, 4 bloqueados, 1 A16:** payload da chave 65 (0x58 B) mapeado, `0x44(%rsp)` = qualityLevel; 5 stores de `0x15` classificados (incl. `0x102ae0` = comprimento 21 de "VirtualDeviceSelected"; novo censo: 82 ocorrências de `0x15`); consumidor de `qualityMode` é o Core (`defs+0x2f30`, 9+ leituras); executores do slot 6 são `0x1478c0` e `0x151410` (o thunk `0x126b0` é um virtual de `std::basic_streambuf`, não o executor — armadilha: VAs `1800126b0` vs `180126b03` diferem ~1,13 MB); dword 113 = campo por-feature da tabela de áudio nos dois binários (cruzamento resolvido; significado no NGX bloqueado); `"APPID"` é um literal UTF-16LE separado; escritor de GazeWarp+0x1a8/+0x1ad é o slot 3 `0x13cd00`; **blob de parâmetros tem 0x2b8 B, não ~0xB8 (C307, item 746)**; **L3-6 errado — 10 escritas xmm no preset `+0xd00` em `0x88c80` (C308, item 822)**; `nvbcast_vfx_rl` = "Studio lighting models" (WHAT resolvido; WHY fora do manifesto aberto); `"CamAsl"` = chave de nome de efeito de câmara (expansão aberta); slot 10 do VSR = `0x11030` return-false (nome C++ aberto); **C301 decidido (C306):** PIPELINE 217 e 651 — "o utilizador escolhe o tamanho" está errado, o cliente fixa 68; 27/52 inalterados (domínio do SDK); NVI2 sem download e sem `onError` nas fases vc_redist/copyFile → a fase falharia (erro exacto do motor não observável). Censo RTTI do Core reproduzido (282 TDs, 519 COLs, 209 vtables — mais estrito que a R43); censo do .node (95 vtables) NÃO reproduzido → R45. 4 das 18 perguntas do §0(f) estreitadas: (19), (22), (26), (37).
- **OLHOS (itens 987–1001) — GetPreviewState RESOLVIDA; stub 36 CORRIGIDO; carregador CUDA estreitado por asm; `0xd7770` NÃO é o CopyPreviewFrame:** struct GetPreviewState 64 B resolvida campo a campo (`+0x00` chave do chamador, `+0x10/+0x14` flags, `+0x20` posição, `+0x28` comparado com `session+0x1c8`, `+0x30` progresso /1e7 → segundos, `+0x38` erro de descodificação); cadeia `NVMXNCLT_GetObject` (`0x92f0`) → `0x592b0` (jump-table, 11 ids) → … → `0xd76d0`; registo por hash FNV-1a sobre os 8 bytes do VALOR da chave; trigger em 4 bools → `0x905c0` → `PostMessageW(HWND, 0x8471, …)` ou `KillTimer(HWND, 1)`; nomes dos campos JS revelados pelo ctor `0x91fc0`. **C311:** 36 = `CUDA_ERROR_CALL_REQUIRES_NEWER_DRIVER`; `cudaErrorMissingConfiguration` = 52/1. **C313:** `0xd7770` = CreatePreview (devolve sempre `0xffffdc70` por construção); o verdadeiro CopyPreviewFrame é `0xd74a0` (ring-buffer, só copia se a sequência mudou). Item 873: 2ª tentativa de descompilação de `0x1a1c90` falhou com erro novo (`Response buffer size exceeded`); estreitado por asm completo (caminho principal 444 sítios/359 nomes base + fallback 445 blocos/445 nomes literais; `call_once` `0x1b0d10`; regra por símbolo "falhou ou NULL → stub `0x19ff30`"; tabelas em JSON). Catálogo `0x130ad0` (`nvbcast_ar_gw` = "Face Gaze Warp Models", código `0x71`); scan `.trtpkg` (`0x10efb0`); zero `.trtpkg`/`nvARPose` no workspace. Setup do GazeWarp: stream → `UseCudaGraph=0` → Landmarks=68 → sensibilidade → look-away; erros nos dois últimos só logam. Setter `13cd00`: clamp −1→3, <2→2, >6→6, dirty=1. Flag `+0x10`: DESCONHECIDO (estreitado) — campo da base `NvMaxineNode`, limpo por todos os setters, nenhum leitor encontrado. **C309/C310/C312/C314:** offsets do OL-9 da R43 desviados de 8; sítios GetObject trocados (0x8e6e5 = seek, 0x8f125 = get-state); "flags +0x14/+0x18 no suspend" sem suporte; 446/361 = 444 resoluções versionadas + GetProcAddress inicial + sonda.
- **CHECKLIST:** 61 entradas novas [ ] + 4 por referência (L4: 9, L5: 20, L6: 7, LISTA: 13, OLHOS: 12); canónico 542 → 1073 linhas, md5 `718cf9cb…`; 3 cópias idênticas; linha 23 reescrita por C304 nesta síntese.
- **Correções C303–C314** (ver índice §4); itens 891–1001 (78 por inteiro, 33 parciais); 0 parciais antigos viraram por inteiro; triagem §0(f): 107 perguntas únicas (36 resolvidas, 10 estreitadas, 61 abertas); 47 perguntas novas (63)–(109).

  §10.63. Abertos para a 45: L7+L8 + listagem da R44 §6. Itens de teste live no FIM DA FILA (A16).

### 10.64 Quadragésima quinta rodada — L7 (a saída até à câmera virtual), L8 (o host é write-only: 13 verbos, zero leituras), LISTA (25 perguntas resolvidas + 20 estreitadas, censo RTTI do .node reproduzido), OLHOS (preview de media morreu no Core; "offset do olhar" é do Vignette; interior do efeito continua DESCONHECIDO), CHECKLIST (70 traduções CPU) (2026-12-07)

**Relatório:** `inspecao-broadcast/INSPECAO_BROADCAST_RODADA45.md`. Cinco frentes em paralelo — L7, L8, LISTA, OLHOS, CHECKLIST. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4 e #8 estreitados; #6 estreitado na fronteira.

- **L7 (itens 1002–1022) — a saída sai do grafo por um funil que não toca no quadro:** o quadro corrigido sai do grafo e entra no OutputBridge (funil `0x3cb80`, que não o modifica); de lá segue por uma ponte de memória partilhada com 3 slots e seqlock (2 MB, 60+ fps, ≤5 ms) até à câmera virtual DirectShow que o OBS lê; NVPrxy32/64 é um proxy do instalador (NVI2), sem papel na saída; o Pacer dita o ritmo de entrega; a pergunta (69) resolveu-se como negativo estrutural (não há uma bomba única — callback → fila do grafo → Pacer → PushFrame).
- **L8 (itens 1023–1040) — o host fala 13 verbos e zero leituras:** o vocabulário NvAR do Core é Create/Destroy/SetU32/SetS32/SetObject/SetString/SetCudaStream/SetF32Array/Run/Load/CudaStreamCreate/CudaStreamDestroy/GetVersion — não existe nenhuma função `NvAR_Get*`; o setup `1672a0` envia 9 parâmetros (6 fatais — Create, ModelDir, CUDAStream, Landmarks_Size=68, Load, 3× outputs — e 3 log-and-continue — UseCudaGraph=0, Sensitivity=3, LookAway); por quadro só entrega o quadro + as dimensões + a sensibilidade quando muda (dirty `+0x1ac`); os 3 buffers de saída (olhar 2 floats, cabeça 3 floats, direcção 12 B) são registados e **nunca lidos**; o modelo localiza-se por scan + `.trtpkg` + substring (primeiro match vence) e em falta o único recurso é o erro `0xffffe2ac`; o catálogo `0x130ad0` tem 5 entradas, todas com o código `0x71` (113) — código da família. **C316:** o gate do ModelDir é "string vazia", não "ainda não configurado". **C317:** só DOIS `0x166ce0` no setup; o `0xc` é o tamanho do `SetObject`. **C318:** o erro do `Landmarks_Size` ABORTA o setup. **C319:** o setter `0x13cd50` e o helper `0x16a1f0` são do VIGNETTE (vtable `0x180247950`), não do GazeWarp — o GazeWarp não tem parâmetros de "offset do olhar". A flag `nó+0x10` TEM consumidor — o Run do Vignette lê-na e põe-na a 1; para o nó GazeWarp continua sem leitor.
- **LISTA (itens 1041–1088) — 19 resolvidos, 14 estreitados, 6 abertos, 4 bloqueados, 2 desconhecidos, 3 A16:** a enumeração de câmaras é **MediaFoundation** (`MFEnumDeviceSources`, atributo VIDCAP), não DirectShow (**C328**); os presets 1–4 são todos 30 fps (1920×1080/1280×720/960×540/640×480); os bytes `+0x40..+0x4f` da chave 36 são zero; `0x19f290` e `0x160d20` mapeados por dentro; os 4 parâmetros do servidor são 0/5/100/250 (docs NIM 1.0.0 — com a ressalva do config; o código usa sensibilidade 2–6, não 2–5); `0x39f20` = ProcessMediaFile (11.149 B; **C321**); o launcher `nvngx_update.exe`, o `.nv_fatb` (kernels sm_52), o `EnableConfigEncryption` (filtro `.nvi`), o warm boot e o contrato exit-code == contagem de features (ambos os lados; −1000 = sem internet) resolvidos; a 5ª wstring é a chave de registo (morta); **NVI2.dll ESTÁ no payload** (7.281.776 B, SHA256 `041158e3…`); o censo RTTI do .node foi **reproduzido exactamente** (111 TDs, 233 COLs, 95 vtables — **C326:** o teste correcto é q == COL VA, não q−8); o censo dos stores `0x15` — 35/35 classificados (29 são presets QualityLevel 21 + Strength 0.5f); `0x64cc0` = handler de enableVSR (already-current / deferred / aplicar / restaurar nativo); as 10 escritas em `rbp+0x1c90` estão TODAS em `0x88c80` (**C327**); a VA do literal "APPID" é `0x100eca18`, não `0x100ec9d8` (**C325**); os nomes literais das chaves 60/81/74 estão confirmados ausentes dos binários examinados (G19 estreita-se).
- **OLHOS (itens 1089–1100) — a preview de media morreu no Core, não na UI; o host está mapeado até à porta do efeito fechado:** `0x166ce0` é `std::vector<int>::resize` (só dois resizes no setup; **C317**); o runner NvCV `0x134470` despacha por flag para os kernels `0x156xxx`/`0x157xxx` (operação exacta por descompilar); os handlers 0x1b/0x30/0x35/0x4c/0x4e/0x4f resolvidos (0x30 devolve o tipo de processador do efeito: 0 CPU, 1 GPU, 2 PINNED; 0x3f parcial); o handler 0x55 copia até 50 entradas de 24 B (struct de 1208 B; o que significam continua aberto); **C320:** `0x736f0` = CreatePipeline; **C321:** `0x39f20` = ProcessMediaFile; o CreatePreview é o caso 0x50 → `0x2aec0` → `0xd7770`, que devolve sempre `0xffffdc70` por construção — a janela nativa nunca é criada; **C323:** a tabela de métodos JS estava incompleta — são 30 métodos, não 26; a `PreviewVideoSession` tem uma máquina de estados legível (comandos tipados, chave de geração por seek, contador de geração, posição em 100 ns) e **C324:** `obj+0x1b0` (GetPreviewState +0x28) nunca é escrito — sempre 0, campo morto; `frameRevision` é `session+0x2d0`, escrito pelo CopyPreviewFrame via `0x90de0`; **C322:** as search strings do scan — studio_voice `"studio_voice"`, mic profiles `"studio_voice_mic_profiles_48k"`, só dereverb/denoiser/dereverb_denoiser usam string vazia; a tabela OTA `0x111240` é o Init áudio completo (com retry "com grafos → sem grafos → sair") — o ramo VFX não está aqui; **o interior do efeito (EnableLookAway) continua DESCONHECIDO após 5 ângulos** (item 1100) — só o `nvARPose.dll` ou o `.trtpkg` resolve (OTA — decisão do Tonny, A8).
- **CHECKLIST:** 70 entradas novas [ ] + 6 por referência (L7: 21, L8: 15, LISTA: 23, OLHOS: 11); canónico 1073 → 1795 linhas, md5 `1d68a3d7…`; 3 cópias idênticas; 22 itens LISTA sem tradução registados como tal; as linhas R44-L4-2 (DirectShow → MediaFoundation, C328) e R44-OL-11 (removido o "offset do olhar", C319) corrigidas nesta síntese.
- **Correções C315–C328** (ver índice §4); itens 1002–1100 (56 por inteiro, 43 parciais); 0 parciais antigos viraram por inteiro; triagem §0(f): 107 perguntas únicas (61 resolvidas, 30 estreitadas, 16 abertas); 25 perguntas resolvidas + 20 estreitadas nesta rodada. **C315:** o SHA256 real do `app.asar` é `24d74cb07d6d10c77b1c7554f353fad39fe4e948a79eef1536cf5e0322cc4b30` (109.414.492 B, ambas as cópias) — o `c0150079…` da R43/R44 não corresponde a nenhuma cópia no disco.

  §10.64. Abertos para a 46: as 16 perguntas abertas do §0(f) — (6), (7), (8), (12), (17), (18), (24), (25), (28), (31), (38), (45), (48), (72), (80), (83) — + estreitados por fechar ((63), (67), (68), (73), (75), (77), (78), (79), (89), (92), (102), (103), (107)) + interior do efeito (1100) + kernels NvCV + escritor do ring buffer + ramo VFX da OTA. Itens de teste live no FIM DA FILA (A16).
### 10.65 Quadragésima sexta rodada — TOGGLE (o botão liga/desliga mapeado dos dois lados), KERNELS (15 kernels NvCV classificados), GRAFO (duas filas, atraso de 1 quadro estrutural, ordem dos nós), RING (escritor `0xd7900`, anel de 1 slot), OTA (chave 65 existe; ramo VFX só desmonta; handler 0x55 = efeitos não suportados), OLHOS (terceiro Load; latch por nó; App Tracker 0x818 B; interior continua DESCONHECIDO), CHECKLIST (74 traduções CPU) (2026-12-07)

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

  §10.65. Abertos para a 47: as 5 perguntas abertas do §0(f) — (6), (8), (17), (31), (48) — + KE-1a + residuais da R46 por frente (ver relatório R46 §6) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).

### 10.66 Quadragésima sétima rodada — KE-1a resolvido como negativo, Q1 (media-type + `+0x1c8` + slot `+0x108`), Q3 (escritor de `nó+0x18` é o Setup), GRAFO (escritor de `handle+0x1a8`, chave `+0x1c` da árvore, OL-3), OTA ((92) HRESULT `0xe0e00000`), PERGUNTAS ((8)/60 `WarmLaunch`), RING (`0x159a0` é CopyFromSharedSurface; SHM são ficheiros em %LOCALAPPDATA%), OLHOS (IDs do tracker são PIDs; lado Core de (107) resolvido), CHECKLIST (31 traduções CPU) (2026-12-07)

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


### 10.67 Quadragésima oitava rodada — KE-5 fechado a 100% (PTX LZ4 + matriz host BT.601), Q2 (thunk `0x75b50` + 5.º qword + escritor dos arrays não existe), Q3 (tempo de vida do stream — destruição EXISTE, C400 revoga a R47), Q4 (qualidade sem consumidor, janela de latência, desc48 com leitor), OLHOS (OL-13 a 100% — barreira pré-Run), GRAFO (nome NAPI exacto `CoreCommApi`), OTA (campo +24 e 20/21 a 100%; `0xffffe2b1` ainda DESCONHECIDO), PERGUNTAS ((8)/74 esquema + (17) fórmula por PTX), RING (M3 = feedback VDC de 13 B; M1 = quadros; M4 = 2 listas de PIDs), CHECKLIST (33 traduções CPU) (2026-12-07)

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

  §10.66. Abertos para a 48:

  §10.67. Abertos para a 49: residuais da R48 por frente (ver relatório R48 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16). KE-5 90%→100% + residuais da R47 por frente (ver relatório R47 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).

### 10.68 Quadragésima nona rodada — Par 64 bits FECHADO a 100%, fábrica SourceReaderCallback, 4.º qword = 4 Bpp, Transfer/retarget/stream, qualityMode = relight, CheckMediaType, FrameConfig, ciclo App a ~90%, descodificador da config, CRC-32, SetFormat trocado, CHECKLIST (68 traduções CPU) (2026-12-07)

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

  §10.68. Abertos para a 50: residuais da R49 por frente (ver relatório R49 §15) + interior do efeito (1100). D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8). Itens de teste live no FIM DA FILA (A16).



## 12. Histórico de atualizações deste arquivo

- 2026-12-04 03:50: criação, a pedido do Tonny — arquivo individual do Broadcast
  para registrar tudo e consultar direto, sem ficar preso na memória.
  Conteúdo inicial: download, inspeção, pipeline 10 passos, pesos e trava RTX
  em apuração, metodologia Craft Anything, regras.
- 2026-12-04 04:00: mapeamento completo concluído, com prioridade corrigida
  pelo Tonny (fonte principal = o executável). Inspeção profunda do binário
  (§3.2–3.4): strings e PE de `NvBroadcastCore.dll`, OTA utility, MCP exe,
  câmera virtual, `.nvi`; cabeçalho JSON do `app.asar` (17.860 arquivos);
  configs lidas. Seções 5 (pesos), 6 (trava RTX) e 7 (DESCONHECIDOS)
  resolvidas: 2 resolvidos, 3 parcialmente, 3 continuam desconhecidos.
  Nova seção 10: o programa parte por parte, com origem marcada
  ([EXE] / [NET] / DESCONHECIDO).
- 2026-12-04 (segunda rodada): inventário PE completo (32 arquivos),
  radare2 5.5.0 instalado, desmontagem direcionada com `objdump` + caça
  de xrefs (função de setup do GazeWarp, fórmula de latência 110% do
  orçamento de quadro, `isTensorCoreGPU` por SetupDi/registro —
  **conclusão corrigida na 3ª rodada, run 4: é NvAPI**).
  Resultados: DESCONHECIDO nº 8 passa a parcialmente resolvido (mecanismo
  + fórmula conhecidos); nº 5 e nº 6 continuam desconhecidos, agora com o
  motivo (não existem no cliente — vivem no modelo por OTA); `nvbcast_vfx_rl`
  identificado como "Studio lighting models"; URL de download com negativo
  verificado (não está fixa no binário). Nova contagem: 2 resolvidos,
  4 parcialmente, 2 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA2.md`; nova seção §3.4.
- 2026-12-04 (terceira rodada): **Ghidra 12.2 instalado de verdade**
  (OpenJDK 25 — o 21 foi recusado; modo headless, heap 768 MB; script
  próprio `DecompileAddrs.java`), DIE 4.0.0 instalado, FLOSS com timeout
  (600 s, sem resultado) e capa sem regras (não rodou) — tudo registrado
  com erro exato. Descompilação do Core (`FUN_1801672a0` setup do GazeWarp
  com ordem exata: ModelDir → criar → CUDAStream → UseCudaGraph=0 →
  Landmarks_Size → EyeSizeSensitivity → EnableLookAway → carregar →
  OutputGazeVector → OutputHeadTranslation → OutputGazeDirection;
  `FUN_1801286a0` latência com janela deslizante e cooldown > 120 s
  confirmado) e do ThinClientExt (`isTensorCoreGPU` = `FUN_10004ff0`;
  hosts file `127.0.0.1 maxine-plugin-extensions.nvidia.com`;
  portão RTX+driver `FUN_1000c46c` com limiar inteiro **57261**).
  Arquivo completado com todas as áreas (§10.15–10.21: fundo virtual,
  áudio/voz, enquadramento, luz virtual, processamento de arquivos,
  telemetria, dispositivos/Stream Deck/S2S/LivePortrait) e §10.14 com as
  12 ferramentas MCP + enums. Contagem mantida: 2 resolvidos, 4
  parcialmente, 2 desconhecidos (5 e 6) — com provas mais fortes. Run 4 do
  Ghidra **concluída após o fechamento inicial e registrada em tempo
  real**: `isTensorCoreGPU()` usa **NvAPI** (não SetupDi — correção da
  2ª rodada), 0x20010/0x20050/351 **resolvidos** (arquitetura Turing+ e
  `tensorCores`), `FUN_1000c563` é epílogo de sucesso (não gatilho OTA);
  novos desconhecidos: 3 IDs NvAPI privados (0xad298d3f, 0x33c7358c,
  0x593e8644). Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA3.md` (§3.1b); nova
  seção §3.6.
- 2026-12-04 (quarta rodada): **os 2 desconhecidos restantes mudaram de
  status** — nº 5 (reflexo) RESOLVIDO como negativo documentado (sem
  tratamento dedicado; óculos = fator latente; reflexo forte degrada) e
  nº 6 (oclusão) PARCIALMENTE RESOLVIDO (não há limiar numérico — é a
  flag `DetectClosure`, padrão On no AR SDK, padrão 0 no NIM 1.0.0).
  **Contagem nova: 3 resolvidos (1, 5, 7), 5 parcialmente (2, 3, 4, 6,
  8), 0 desconhecidos** — primeira vez sem nenhum dos 8 totalmente
  desconhecido. `CheckConstraint` descompilado (Ghidra run 5a,
  `FUN_1000b520`): 6 constraints, incluindo a nova `RTXVoiceRemovalCheck`
  e o código de falha 7; init NvAPI + 4 thunks descompilados (hooks de
  tracing pré/pós em toda chamada NvAPI; `nvpowerapi.dll` e modo 1 são
  código morto neste build); **17 variantes de hash, 0 acertos — IDs
  NvAPI não são deriváveis do nome**; duas cópias do ThinClientExt
  provadas idênticas; `.rsrc` do instalador/`setup.exe`;
  `NvBroadcastContainer` (não existe no pacote); telemetria do gateway
  MCP lida por completo (não vaza caminhos de arquivo); divergência VAD
  (`.inf` 1.1.0.1 vs `.nvi` 1.0.1.42); capa com regras oficiais baixou
  (1.057 regras) mas travou (timeout 300 s). **Confirmação do Tonny
  (05:54): FOCO TOTAL 100% no executável** — nada de comprar/NPU;
  engenharia reversa completa primeiro, repositórios depois. **Reforço
  do Tonny (06:01): o desconhecido tem que ser descoberto — análise
  linha por linha, código por código, até 100% do executável.** Runs 6
  e 7 do Ghidra no Core **concluídas e registradas em tempo real**:
  run 6 (`FindGazeWarp`, EXIT=0, 290 s — 3 strings, 8 funções, RTTI da
  classe) e run 7 (`-noanalysis`, EXIT=0, 23 s, 0 ERROR — 7 funções,
  3.267 linhas, análise linha por linha no §3.11): `getOTAPaths` (mapa
  de 5 pacotes OTA; `vfx_rl` pedido por nome mas fora do manifesto),
  fábrica de efeitos, criação preguiçosa, Run por quadro do GazeWarp
  (mutex 5.000 ms; EyeSizeSensitivity só com reload do efeito),
  roteador de parâmetro, executor do pipeline; `FUN_180143190` sem papel
  confirmado — **resolvido na rodada 5 (montador da cadeia)**. Imports
  do Core: 0 NvAR — **SDK dinâmico via `nvARPose.dll`, não estático
  (correção da rodada 5)**; CUDA/TensorRT por `LoadLibrary`. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA4.md` (§3.10–3.13); novas
  seções §3.7.
- **Quinta rodada (2026-12-04, INSPECAO_BROADCAST_RODADA5.md):** as 6
  funções do `CheckConstraint` descompiladas (Ghidra run 5b) — código 7
  fechado ("arquitetura de GPU incompatível"); thunks NvAR identificados
  por `GetProcAddress` (`SetObject`/`SetS32`/`SetU32`/`Load`/`Run`) e o
  carregador de `nvARPose.dll` descompilado (correção: SDK dinâmico);
  `FUN_180143190` resolvido (montador da cadeia); cadeia do quadro
  fechada (`FUN_180126460` reconstrutor, `FUN_18013ce60` sync CUDA);
  inventário NvAR completo (15 parâmetros); **atalho DirectML na RX 580
  investigado** (ONNX Runtime docs + PyPI + ops do `warp.onnx`) — a
  testar no PC do Tonny, item da v0.4. Novas seções §3.8.
- **Sexta rodada (2026-12-04, INSPECAO_BROADCAST_RODADA6.md):** as 3
  variantes de "processar um quadro" **RESOLVIDAS** — são os 3 modos de
  reconcile do grafo de nós (`fresh` / `incremental` /
  `resolution-retarget`, `FUN_180146450` / `FUN_180149230` /
  `FUN_18014b770`), todos chamados só por `FUN_180126460` (correção da
  hipótese da rodada 5); `FUN_180144300` (destruir nós obsoletos) e
  `FUN_180144cd0` (busca no mapa) **RESOLVIDOS**; run 11 do Ghidra
  (`FUN_180144000`, `FUN_180120490`, `FUN_18014c1b0` — fps para o
  Face Track [registrado como proporção largura/altura — corrigido na
  rodada 12, ver §10.31], erro -12); **capa com backend
  `pefile` no ThinClientExt ENCERRADO** (o backend só cobre escopo de
  arquivo: 3 regras casaram; `vivisect` não termina); manifesto do
  `setup.exe` **RESOLVIDO** (5 GUIDs `supportedOS`; o requisito Win 10
  vive no `setup.cfg`); `NvBroadcastContainer` **RESOLVIDO** (entrada
  legada de desinstalação, sem binário); flags da OTA utility mapeadas
  por strings (teste offline **pende da decisão do Tonny**);
  **caminho completo da instalação mapeado passo a passo** (SFX → NVI2
  → portões → fases → OTA → lançamento) com o **pensamento do
  programador** registrado (§3.9, §10.22): portões sim/não com mensagem
  própria, ordem ambiente → SO/arquitetura → driver/GPU → pacote →
  migração → instalar, e "preparar → colocar → configurar → ligar".
  **REGRA BLOQUEADA do Tonny (06:29):** nada de RTX, nada de comprar
  hardware, nada pago, nada de cartão de crédito. Novas seções §3.9 e
  §10.22. Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Novos parciais: `skipotadownload` =
  true (efeito exato em runtime), ordem NVI2↔`CustomInstallPhase`,
  `FUN_180143cc0` / `FUN_1801453e0` / `FUN_18014d110` sem análise linha
  por linha.
- **Sétima rodada (2026-12-04, INSPECAO_BROADCAST_RODADA7.md):** ordem
  NVI2↔`CustomInstallPhase` **RESOLVIDA no essencial** —
  `FUN_1000c160` é um despachante por nome de ação
  (`SetInstallDirPermissions` / `RunTimeConfig` / `SetDNSEntryInHostFile`
  / `InstallOTADependencies`), chamado por
  `CInstallationCheckingBase::PerformExtensionsCallbackAction`
  (`FUN_100f1840`, pre-install check + install check + corredor
  genérico); caminho completo de 14 passos registrado com o `.nvi` como
  lista declarativa de fases. `skipotadownload`: padrão `true` no
  `NvMaxineModels.nvi` linha 17; ordem no código é
  construir-propriedade (`FUN_10030bf0` = construtor `CNVBoolProp`) →
  `isTensorCoreGPU()` → portão `FUN_1000c46c` (aborta antes de baixar) →
  epílogo → download. **Correção da run 14b: o epílogo chama
  `InstallOTADependencies` incondicionalmente — não há `if
  (skipotadownload)` no código lido; a afirmação anterior ("com `true`
  o instalador pula o OTA") foi retirada. Onde o valor do bool é lido
  continua DESCONHECIDO (rodada 8).**
  `InstallOTADependencies` (`FUN_10011b40`), `ProcessOTAFeatureDownload`
  (`FUN_1000f170`) e `ProcessOTAFeatureVerification` (`FUN_10010e50` →
  `FUN_10011027`) descompilados — verificação por eventos nomeados com
  `WaitForMultipleObjects(2, INFINITE)`. Ciclo de vida do nó
  **RESOLVIDO linha por linha**: init `FUN_1801453e0` e retarget
  `FUN_180149c80` (ramo pós-processo + principal; destroy/recreate só
  dos nós sensíveis à resolução; flag `+0x28` zerado no fim). Executor
  `FUN_18014d110` **RESOLVIDO linha por linha**: monta e valida a
  corrente (não executa efeitos); ordem fixa dos 7 tipos com o olhar em
  3º; `"AIGS mask is invalid"` nas 3 junções GreenScreen/Blur.
  Inventário completo das mensagens de erro do instalador (.nvi, NVI2,
  extensão, OTA, Core). OTA offline **só registrado, não executado** —
  aguarda decisão do Tonny. Incidente: a run 13 do Ghidra (Core) foi
  morta por restart do serviço e o JDK 25 sumiu (diretório de sistema
  efêmero) — **reinstalado via tarball do Adoptium em `~/.cache/jdk/`
  (sobrevive a restarts) e a run 13 refeita como 13c (EXIT=0, 485
  linhas, 8/8 funções)**: o "buffer temporário do grafo" é um
  `NvCVImage` (`NvCVImage_Alloc`/`Dealloc` por `GetProcAddress`);
  `FUN_180143cc0` (destroy do nó), `FUN_1801444e0`, `FUN_18014cad0`,
  `FUN_18013c9c0` (reset — **correção: a fase A do executor reseta os
  nós, não aplica presets**), `FUN_18013ca00`, `FUN_18019e4f0`
  (sincronização da stream CUDA com rastreio `"cudaStreamSynchronize"`).
  Novas seções §10.23–§10.26. Contagem
  dos 8 originais sem mudança: 3 resolvidos, 5 parcialmente,
  0 desconhecidos. Novos parciais: GUID de `IID_INVExtensionSite`,
  **onde o valor de `skipotadownload` é lido** (o `if` não está em
  `FUN_1000c160`/`FUN_1000c563`/`FUN_10011b40` — correção da run 14b),
  `FUN_18019f290`, `FUN_18011c650` (DLL do `NvCVImage`),
  `FUN_180154f60`. Fechados na run 14b: `FUN_1000c563` (epílogo chama
  `InstallOTADependencies` incondicionalmente), `FUN_10030bf0`
  (construtor `CNVBoolProp`, não leitor), `FUN_1000f3d8` (loop de espera
  do download — 21 eventos por feature, 0–100% em passos de 5%),
  `FUN_1002fd90` (concat de `CAutoString`), `FUN_100118b0`/`FUN_1000e6c0`
  (setter/getter das propriedades de progresso), `FUN_1000ec20`
  (`--getfeaturecount`, timeout 10 s).
- 2026-12-04 (rodada 8): `skipotadownload` RESOLVIDO (é buscado do
  mapa para um objeto na pilha que ninguém lê — propriedade morta;
  **correção: o construtor BUSCA o valor, não registra**);
  `IID_INVExtensionSite` `{7DE104B3-F612-43D5-99F6-89E4888AC024}` e
  `CLSID_UseNVExtensionSite` `{F9FF88F6-68E8-4EC9-87C7-E97CDB51F2F2}`
  RESOLVIDOS; `FUN_100f1840` + corredor `FUN_100f07a0` RESOLVIDOS
  linha por linha (fases initialization → Analyze → constraints →
  after constraints check; 3 callbacks + 3 IIDs das fases);
  roteador `FUN_180144d80` RESOLVIDO (3º arg = contexto opaco
  repassado; presets em offsets fixos do grafo; Relighting com 2
  roteações); `FUN_18019f290` (`cuStreamSynchronize_ptsz`),
  `FUN_18011c650`/`FUN_18011c6c0` (loader do `NVCVImage.dll`),
  `FUN_180154f60` (`NvAR_CudaStreamDestroy`), `FUN_18011a650`
  (carregador seguro de DLL com verificação de assinatura)
  RESOLVIDOS. Ghidra runs 15–20 (728 linhas no relatório).
  Incidentes: run 17 falhou por disco cheio (`/tmp` tmpfs 512 MB) e
  por caminho com `.` (`.cache`) recusado pelo Ghidra — **projetos
  Ghidra agora em `~/workspace/ghidra_proj_r<N>/`**. Correção de
  leitura: o alvo do carregador é `FUN_18011a650`, não `0x1801a650`.
  Nova seção §10.27. Contagem dos 8 originais sem mudança: 3
  resolvidos, 5 parcialmente, 0 desconhecidos. Novos itens p/ v0.4:
  padrão "validar antes de carregar + erro com o caminho", padrão
  "variável de ambiente → diretório padrão", padrão "contexto opaco
  repassado".
- 2026-12-04 (rodada 9): vtable do `NvMaxineGazeWarp` inteira
  RESOLVIDA (0x1802478c0, 15 slots — slot 2 = configurar, slot 1 =
  criar, slot 5 = liberar, slot 6 = Run, slots 3/4 = aplicar/ler
  configurações com clamp 2–6 e padrão 3 no código); **o 2º
  argumento do slot 2 (3º do roteador) é o CUDA stream (CUstream)**,
  guardado em nó+0x18; o ModelDir É a string do preset (correção da
  rodada 3); fábrica do nó `FUN_18013bbc0` RESOLVIDA (12 tipos por
  `strcmp`, GazeRedirection = 0x1b0 bytes, padrões 68 e 3 no
  construtor); verificação de assinatura RESOLVIDA (`WinVerifyTrust`
  + override por registro com o GUID
  `{41FCC608-4DEF-8496-9B7D-3EB4FFA675D6}`); `FUN_100ce720`
  RESOLVIDO linha por linha (DllManager, `IID_IClassFactory` provado
  byte a byte — correção: é do NVI2, não do Thin); 3ª interface —
  papel RESOLVIDO (`QueryInterface` em `CNVCustomPhase::InvokePhase`,
  caminho de build Jenkins/VS2022 registrado), nome continua sem
  nome; `FUN_1801a1b40`/`FUN_1801b11a0` RESOLVIDOS. Ghidra runs 21,
  22b, CoreR9b (EXIT=0, 2026-12-04 11:43 UTC — slots 9/10/14 e
  `FUN_180141e80` fechados: slot 9 = `NvCVImage_Dealloc` em +0x70,
  slot 10 = retorna 1, slot 14 = grava dword em +0x14; fábrica =
  "constrói tudo ou desfaz tudo"). Nova seção §10.28. Contagem dos 8 originais sem
  mudança: 3 resolvidos, 5 parcialmente, 0 desconhecidos. Abertos:
  quem liga o flag nó+0x140 (candidato `FUN_180169400`).
- 2026-12-04 (rodada 10): os 4 ângulos da rodada 9 RESOLVIDOS.
  (1) +0x140 NÃO é flag — é o size da `std::string` do preset
  (+0x130/+0x140/+0x148); correção da rodada 2: 0x180169400 é um
  trecho do Run (slot 6), não uma função de recarga. (2) Testador
  de build RESOLVIDO (`FUN_180117dd0`: `VerifyVersionInfoW` +
  fallback `CurrentBuildNumber` do registro, com cache); signingTime
  RESOLVIDO (`FUN_180116900`: OID 1.2.840.113549.1.9.5 +
  `CryptDecodeObjectEx`); pinning RESOLVIDO (`FUN_1801169c0`: 6
  chaves públicas RSA 2048 bits em DER, `memcmp`); override
  COMPLETO (`FUN_180118110`: chave por build — 17130 decide entre
  `nvlddmkm` e `Global` — + `RegEnumValueW` comparando o nome do
  GUID); tabela final dos limiares (6000/9200/14212/17130) com o
  que cada um destrava. (3) Os 10 GUIDs do NVI2 RESOLVIDOS (papel
  + classe RTTI de cada um; nomes das interfaces sem prova).
  (4) +0x14 RESOLVIDO (fps float, só FaceTrack) [registrado como
  aspect ratio — corrigido na rodada 12, ver §10.31] e slot 10
  RESOLVIDO (predicado "sensível à resolução"). radare2 5.5.0
  instalado (`/usr/bin/r2`). Ghidra runs 24–25 (projeto
  `ghidra_proj_r10/ghidra_proj24`). Nova seção §10.29. Contagem
  dos 8 originais sem mudança: 3 resolvidos, 5 parcialmente,
  0 desconhecidos. Abertos: quem preenche ctx+0x18/ctx+0x20;
  `FUN_1801164f0` / `FUN_18011a540` / `FUN_1801161a0`; resto do
  verificador; nomes das 10 interfaces.
- 2026-12-04 (décima primeira rodada — completada após parar no
  meio, sem relatório final): verificador `FUN_18011a920` agora
  100% interpretado (`FUN_180117ab0`: Win7+/diretórios de sistema;
  `FUN_1801185b0`: parser DER do OID Microsoft
  1.3.6.1.4.1.311.3.3.1); localizadores `FUN_1801164f0` (driver via
  D3DKMT, vendor 0x10de, campo +0x21c com condição == 0) e
  `FUN_18011a540` (GetSystemDirectoryW); `FUN_1801161a0` (SetupAPI,
  hardware IDs `PCI\VEN_10DE&CC_0300/0302`) e `FUN_180118800`
  (wrapper RegQueryValueExW); escritor de grafo+0x1a0/+0x1a8 achado
  (`FUN_180122460`, retarget — par guardado em 32 e 64 bits;
  falta o significado exato dos uints do pedido); nomes das
  interfaces: 8 confirmados por offset exato no `.tlb`, 3 parciais
  (diferença sistemática 0x64, base vs. numerada); GUID base comum
  `{5484B80A-784B-47E8-B6E8-F0A013C8EFC8}` ainda sem nome. Ghidra
  runs 26/26c (projeto `CoreR10`); scanner RTTI corrigido
  (atributos do ClassHierarchyDescriptor não têm que ser 0).
  Nova seção §10.30. Contagem dos 8 originais sem mudança: 3
  resolvidos, 5 parcialmente, 0 desconhecidos. Abertos: significado
  dos uints do pedido de retarget; nome do GUID base comum; base
  vs. numerada nos 3 parciais; campo +0x21c do D3DKMT.
  [Fechado na rodada 12 — ver §10.31: uints do pedido = fps num/den;
  GUID base = `LIBID_NVI2Lib`; Extension resolvida nos dois, MsiPhase
  e StdProp com base resolvida (GUID da tabela parcial); +0x21c
  continua sem papel confirmado, mas os tipos D3DKMT foram corrigidos
  (31=`PHYSICALADAPTERDEVICEIDS`, 48=`QUERYREGISTRY`).]
- 2026-12-04 (décima segunda rodada — INSPECAO_BROADCAST_RODADA12.md):
  pedido de retarget **RESOLVIDO** (`FUN_180076bc0` = construtor de
  cópia do struct 0x80 bytes; `FUN_180121d30` = cópia-atribuição que
  reusa a lista; `FUN_180122200` = fps como double em grafo+0x230);
  **correção da rodada 11: pedido+0x0c/+0x10 = fps num/den, não
  largura/altura; slot 14 do FaceTrack = fps, não aspect ratio**;
  3 call sites identificados por função (`FUN_18012b5b0`
  BackgroundSourceSwap, `FUN_18012cd70` entrada do retarget,
  `FUN_18012ec50` rebind da troca de fundo, com logs e erro
  `0xffffe2b1`); GUID base **RESOLVIDO** como `LIBID_NVI2Lib`
  (3 provas convergentes); `IID_INVExtension`,
  `IID_INVExtensionSite`, `IID_INVMsiPhase` e
  `IID_INVStandardPropertyAction` **RESOLVIDOS**; GUIDs da tabela
  `{6E9CBF32}` (provável `INVMsiPhase2`, não provado) e `{CFDE84A5}`
  (**NÃO é o StdProp**) continuam parciais; enigma `0x64`
  **RESOLVIDO** (interfaces adjacentes, não erro do scanner);
  D3DKMT **corrigido** (31=`PHYSICALADAPTERDEVICEIDS`,
  48=`QUERYREGISTRY`, buffer 28 bytes exato; "índice != 0" era
  hAdapter != 0); campo +0x21c e seletor = 2 continuam sem papel
  confirmado. Ghidra run 27 (projeto `CoreR10`, EXIT=0). Nova seção
  §10.31. Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parcialmente, 0 desconhecidos. Abertos: GUIDs restantes da DLL
  (DLL[0,1,2], DLL[40..63]); campos desconhecidos do pedido; layout
  de `D3DKMT_ADAPTERREGISTRYINFO`; quem lê grafo+0x230.
- 2026-12-04 (décima terceira rodada — INSPECAO_BROADCAST_RODADA13.md):
  **parse do `.tlb` refeito do zero** — o da rodada 12 estava desalinhado
  +8 bytes (nomes certos, campo "A" errado); formato correto pelo crate
  `msft-typelib` (docs.rs): 300 typeinfos, 275 GUIDs, 1186 nomes. **7 tis
  sem nome resolvidas; {6E9CBF32}=INVMsiPhase2 confirmado; ti 0x3fac=
  INVStandardPropertyAction; correção: INVExtension3 NÃO é DLL[11]
  (DLL[11]=INVPropertyValue); DLL[0..63] mapeado (só DLL[0,1,2] sem nome
  no .tlb); mapa `.data` com 64 slots (não 63); 59 coclasses →
  interfaces.** Ghidra run CoreR13 (projeto `ghidra_proj28`, EXIT=0,
  7 funções): **FUN_1801286a0 = "Process Next frame"** (média móvel,
  evento 25, **cooldown corrigido para 60 s** — não ">120 s" da rodada 3) **(C94 (40): a correcção estava errada — o cooldown é 120 s)**;
  **FUN_180122200 com exatamente 2 callers** (retorna o fps, não escreve
  +0x230 — correção da rodada 12); **FUN_18014c1b0 = reconcile FNV-1a**
  com 4 call sites; **slot 14 do FaceTrack recebe o fps float e o guarda
  em +0x14**; **orquestrador FUN_180126460 com os 3 modos nomeados**
  (retarget/incremental/full). D3DKMT: imports confirmados por strings
  em VA; **+0x21c = status que tem que ser 0 (provado)**; caminho do
  driver em +0x220 com prefixo `\SystemRoot\system32\` trocado pelo
  System32 real; **divergência +1 do enum do Learn documentada**
  (31 e 48 provados pela forma dos buffers). Nova seção §10.32.
  Contagem dos 8 originais sem mudança: 3 resolvidos, 5 parcialmente,
  0 desconhecidos. Abertos: DLL[0,1,2]; mapa[33] d0=3, d1=15; nomes dos
  campos do QUERYREGISTRY no `d3dkmthk.h` real; campos do pedido
  +0x14/+0x18/+0x1c/+0x20/+0x24/+0x28/+0x58/+0x60/+0x68/+0x6c/+0x6d/
  +0x70/+0x78; quem lê grafo+0x230; as 4 funções do meio que chamam
  Process Next frame; FUN_180132ec0.
- 2026-12-04 (décima quarta rodada — INSPECAO_BROADCAST_RODADA14.md):
  Ghidra run CoreR14 (projeto `ghidra_proj29`, EXIT=0, 2.146 linhas):
  **FUN_180132ec0 = `QueueManager::Push`** (ring buffer, cheia
  descarta o mais antigo ou espera até 300 ms, BGRA→BGR por push,
  retornos 0/5/0x14); **FUN_180126460 = orquestrador
  `NodeGraphRetention` inteiro** (portão: manager nulo → fresh,
  manager existe → incremental, retarget → `FUN_18014b770`; log com
  `mode=… requestedPresets=… elapsedMs=…`); **4 funções do meio
  resolvidas** (`FUN_18012d180` BG Start Streaming,
  `FUN_18012d360` FG Start Streaming com **catch-up do BG**,
  `FUN_18012df60` BG Stop Streaming com código −7505,
  `FUN_18012e750` BackgroundSourceSwap prepare com erros −41/−40/
  −7509/−7510); executor `FUN_18014d110` (7 estágios por hash FNV-1a,
  máscara AIGS), init `FUN_1801453e0` e retarget `FUN_180149c80` de
  um grafo. **Ângulo 2 parcial:** +0x848 do grafo = janela da média
  móvel do BG (escritores: retarget fps×5, construtores 15/0,
  cópia 16 bytes); leitores com base provada: `Process Next frame` e
  `FUN_180160ed0`; funções de thread sem prova de base ficam para a
  15. **Ângulo 3 FECHADO no essencial — correção da rodada 13: NÃO
  há divergência "+1"** (UAPI Linux + winapi-rs 0.3.7: 30/31/32/47/
  48/49; o Learn omitia `PHYSICALADAPTERCOUNT`=30); struct
  `D3DKMT_QUERYREGISTRY` não existe em header público. **Parciais
  2/3/4 na ordem de prioridade do Tonny:** inventário NvAR (15
  strings); `Temporal`=1 é da detecção de rosto, não do olhar;
  formato `.trtpkg` confirmado; pacote OTA `nvbcast_ar_gw_v0_8`;
  prova negativa reforçada (0 `closure`/`occlu`/`blink`/`confiden`,
  0 `normali`/`frontal`/`quaternion` no Core); tabela completa AR
  SDK 1.1.0 (Tabela 3-7) + NIM 1.1.0 (`DetectClosure` On vs 0;
  `EyeSizeSensitivity` 2–5 vs 2–6; limiares Low/High com semântica
  exata; arquitetura conceitual: encoder-decoder desembaraçado,
  fatores latentes + Ri, ~4M imagens, 25% sintéticas; pose usada 2
  vezes). Nova seção §10.33. Contagem dos 8 originais sem mudança:
  3 resolvidos, 5 parciais, 0 desconhecidos. Abertos para a 15:
  `FUN_180160ed0` + argumento da thread em `FUN_1800d5120`;
  `FUN_18012b5b0` e `FUN_18012ec50`; quem lê o +0x230 do grafo em
  si; nomes dos campos do meio do QUERYREGISTRY; DLL[0,1,2];
  mapa[33] d0=3, d1=15; campos do pedido; Run do GazeWarp
  (`FUN_180168a60`) e sample `GazeRedirect` (parcial 2); busca de
  limiar de fechamento no `nvARPose.dll` (parcial 3); gap exato da
  pose (parcial 4). OTA offline só com decisão do Tonny.

- 2026-12-04 (décima quinta rodada): Run do GazeWarp
  (`FUN_180168a60`) lido por inteiro — por quadro o cliente só
  alimenta imagem+largura+altura, nenhuma suavização no cliente;
  sample público `GazeRedirectionApp` do AR SDK clonado (MIT):
  interface completa (19 parâmetros, 10 saídas), limiar de
  confiança média dos landmarks **0,15**, fórmulas públicas
  quaternion→matriz e média de quaternions; loader do
  `nvARPose.dll` decodificado (ModelDir → `NV_AR_SDK_PATH` →
  `%ProgramFiles%\NVIDIA Corporation\NVIDIA AR SDK\`) e 3ª prova
  negativa do limiar de fechamento (0 ocorrências nos 9 binários);
  gap exato da pose em 5 itens; FaceTrack (`FUN_180160ed0`:
  recorte, escala 3/4–1/1 com cache FNV-1a, correção da rodada 14
  sobre o +0x848); argumento da thread provado em
  `FUN_1800d5120` (struct `{grafo, função}` + trampolim
  `FUN_1800bdd20`, primeiro erro em `grafo+0xb1c`, pipeline
  offline `[MDFLIO]`); `FUN_18012b5b0` (BackgroundSourceSwap,
  commit do primeiro quadro, erros −40/−7503/−7505) e
  `FUN_18012ec50` (rebind com replay da imagem parada). Nova seção
  §10.34. Contagem dos 8 originais sem mudança: 3 resolvidos, 5
  parciais, 0 desconhecidos. Parciais 2 e 4 no teto do executável
  (parcial-final). Abertos para a 16: identidade dos 9 workers do
  pipeline offline; produtora de fundo `0x18012b050` + trampolim
  `FUN_180016610` + `FUN_18012ade0`; divisor +0x850; `FUN_1800d6080`;
  quem escreve as flags de modo +0x148/+0x14c/+0x154. OTA offline
  só com decisão do Tonny.

- 2026-12-04 (décima sexta rodada): os 9 workers do pipeline
  offline `[MDFLIO]` com identidade provada pelo nome de thread no
  código (`processPCMAudio`, `decodeAudio` MFT, `processAudioFrames`,
  `encodeAudioPCM`, `encodeAudio` AAC, `decodeVideo` CUDA/NVDEC,
  `processVideoFrames`, `encodeVideo` CUDA/NVENC com rotação,
  `mux` com SinkWriter no arquivo de saída); produtora de fundo
  `0x18012b050` é um thunk de 9 bytes para o BG Start Streaming;
  trampolim `FUN_180016610` e move `FUN_18012ade0`; divisor do
  FaceTrack `(clamp(x,0,100)+100)×0,01` [1.0, 2.0] com limiares
  1.42/1.76/2.5 e força com padrão 0.5; sinal de parada
  `FUN_1800d6080` (flag `+0xb18` + 14 broadcasts); `Initialize`
  `FUN_1800c2880` + construtor `FUN_1800be390` com as flags de modo
  (`+0x148` passthrough/decode, `+0x14c` decode+re-encode,
  `+0x154` pela extensão, `+0x151` efeitos) e o mapa
  `.mp4`→0/`.m4a`/`.m4v`/`.wav`→1/`.mp3`→2; **correção da rodada
  15: `+0x0` = entrada, `+0x20` = saída**; erros −91xx e −10006.
  Nova seção §10.35. Contagem dos 8 originais sem mudança: 3
  resolvidos, 5 parciais, 0 desconhecidos. Abertos para a 17:
  nuance da classe 1 de saída; nomes dos codecs de áudio 0..3;
  `FUN_180023170`; `encodeVideo`/`decodeVideo` por inteiro;
  quem chama `FUN_1800bbce0`. OTA offline só com decisão do
  Tonny.
- 2026-12-04 (décima sétima rodada): File Processor mapeado de ponta
  a ponta — `mux` por inteiro (nuance da classe 1 fechada: o `mux`
  não distingue `.m4a`/`.m4v` de `.wav`, só testa `+0x154 == 1` →
  PCM); `encodeVideo` por inteiro (GUIDs NVENC H264/HEVC/AV1, preset
  P4 `{90A7B826-...}`, contra-rotação 360° − ângulo, sequence header
  AV1 reconstruído, duração = `+0x4c4×10^7/+0x4c0`); `decodeVideo`
  por inteiro (NVDEC, codec 0→4/1→8/2→0xb/outro→0xc); codecs de
  áudio 0=AAC/1=MP3/2=PCM/3=Opus/4=Float; `FUN_180023170` =
  destrutor de `std::vector` (0x2c0 por elemento); entrada exportada
  `NvMxnCltMediaFileIO_CreateHandle` (único chamador de
  `FUN_1800bbce0`); sonda `FUN_1800c1a10` com portões em ordem e
  lista de motivos (`+0xd8`); probe `FUN_1800c3bf0` +
  `extractStreamMetadata` (`FUN_1800dac30`) com layouts dos structs
  de vídeo/áudio e do bloco da fonte; classe de entrada
  `.mp4`→0/`.m4a`→1/`.mp3`→2/`.wav`→3 (sem `.m4v` na entrada);
  MP4 fragmentado detectado por `FUN_1800dc8a0`. Correções:
  `MF_MT_FRAME_RATE` = `{C459A2E8-...}` (não `{C6376A1E-...}`);
  2º argumento de `cfbd0` é `+0x88` (não `+0x154`); offsets do
  `Initialize` confirmados no assembly. Nova seção §10.36.
  Contagem dos 8 originais sem mudança: 3 resolvidos, 5 parciais,
  0 desconhecidos. Abertos para a 18: quem cria `+0x3e0`/`+0x490`;
  campos de encode `+0x4c0`/`+0x4c4`/`+0x498`/`+0x49c`/`+0x4b8`/
  `+0x4bc`/`+0x4b4`/`+0x4c8` e a ligação da rotação `+0x124` →
  `+0x4a0`; elemento de 0x2c0 do vetor; `FUN_1800dc8a0`; chave
  `{D7388766-...}`; helpers NVDEC/NVENC. OTA offline só com decisão
  do Tonny.
- 2026-12-04: rodada 18 concluída — demux (`FUN_1800c92f0`) e `run`
  (`FUN_1800d5120`) por inteiro; campos de encode rastreados (quem
  escreve é o demux, só em re-encode); andador de boxes do MP4
  (`FUN_1800dc8a0`); chave `{D7388766-...}` RESOLVIDA como
  `MF_MT_MINIMUM_DISPLAY_APERTURE`; helpers NVDEC/NVENC
  (`df770`, `dec20`, `df210`, `e8020`, `e3e40`, `e6cb0`, `e8800`);
  elemento de 0x2c0 bytes = bloco de parâmetros de um nó do grafo
  (`BackgroundSourceSwap` + `NodeGraphRetention`); `receiveVideoPacket`
  (`FUN_1800d4380`, backpressure 16 pacotes, erro −9112). Correções:
  `+0x4b8` = largura / `+0x4bc` = altura (a 17 tinha invertido);
  `+0x490` = `IMFMediaType` clonado (não objeto demuxer); escritas
  `+0x4b4`/`+0x4c0`/`+0x4c4` são do cleanup `FUN_1800d4550`, não do
  `d4380`. Nova seção §10.37. Contagem dos 8 originais sem mudança:
  3 resolvidos (1, 5 e 7), 5 parciais (2, 3, 4, 6 e 8),
  0 desconhecidos. Abertos para a 19: `FUN_18012f330` e
  `FUN_180129510`; quem escreve `+0x11f8`/`+0x11f0`/`+0x11f4` no
  `NvEncoder`; callbacks NVDEC e helpers de plano; `FUN_1800d4550`
  por inteiro; `FUN_18012b070` e `FUN_180115590`. OTA offline só com
  decisão do Tonny.
- 2026-12-04: rodada 19 concluída — reconciliação completa
  (`FUN_18012f330`) e incremental (`FUN_180129510`) por inteiro
  (retornos 0/2/status, hash FNV-1a, objeto 0xd0 bytes em `+0x8a0`);
  quem escreve `+0x11f8`/`+0x11f0`/`+0x11f4` no `NvEncoder`
  RESOLVIDO (construtor base `FUN_1800e3640`; encoder sempre ARGB,
  delay 3, NVENC API 13; `FUN_1800c4a10` = sonda
  `QuerySupportedVideoCodecs`); callbacks NVDEC por inteiro
  (thunks, `HandleVideoSequence`/`HandlePictureDecode`/
  `HandlePictureDisplay`/`GetOperatingPoint`, formatos de saída
  0–5 = NV12/P016/YUV444/YUV444_16Bit/NV16/P216, nº de planos
  de croma (1 para 420/422, 2 para 444) **[correção da rodada
  21 — o rótulo antigo "deinterlace Bob/Adaptive" estava
  errado; ver §3.3.2 do relatório da 21]**, despejo SEI, display
  imediato, espera de reconfiguração
  de 1000 ms); 5 helpers de plano do encoder por inteiro
  (NV16/P210 confirmados, U8 fora dos switches — divergência do
  sample); cleanup `FUN_1800d4550` por inteiro (retorna o antigo
  `+0xa18`, preserva config/metadados); `PushVideoFrame`
  (`FUN_18012b070`) por inteiro (2 camadas, reconstrução a partir
  dos retidos, log de descarte 1/1000) e nome da classe do grafo =
  `NodeGraphRetention`. Correções anotadas no trecho antigo (§10.37
  e §3.5.5 da 18): `+0x10` = `m_hEncoder` (tabela `m_nvenc` em
  `+0xa10`); `+0x58` = `nvEncGetEncodeCaps` (`capsToQuery` = 30),
  não `nvEncGetEncodePresetConfig`. Nova seção §10.38. Contagem dos
  8 originais sem mudança: 3 resolvidos (1, 5 e 7), 5 parciais
  (2, 3, 4, 6 e 8), 0 desconhecidos. Abertos para a 20:
  `FUN_1800dfa50`, alvo do 1º slot da vtable do `NvDecoder`,
  `FUN_1800e23b0`, `FUN_18012caa0`, `FUN_180128fb0`,
  `FUN_1800c4a10` (resto), `PushVideoFrameOffline`,
  `FUN_18012de20`/`FUN_18012df60`, objeto 0xd0 bytes em `+0x8a0`,
  enum `NV_ENC_CAPS` valor 30, tipos SEI 136/137/144/147. OTA
  offline só com decisão do Tonny.
- 2026-12-04 (vigésima rodada): Ghidra run CoreR20 (13 funções,
  1.529 linhas, projeto `ghidra_proj40`): handler SEI
  (`FUN_1800dfa50`, 2 slots por quadro × 32 quadros) e 1º slot da
  vtable do `NvDecoder` RESOLVIDO (`0x1800e0f60` =
  `HandleVideoSequence`, vtable de um único slot);
  `ReconfigureDecoder` (`FUN_1800e23b0`) por inteiro (portões de
  bit depth/croma/resolução, exceção VP9, retorno `+0x910`); push
  normal (`FUN_18012caa0`, sem cópia do quadro, descritor com
  contador global + timestamp QPC, erro novo −7381) e aplicar-no-nó
  (`FUN_180128fb0`, completa reconstrói a tabela do zero, eager
  load do frame-gen opcional); sonda `QuerySupportedVideoCodecs`
  por inteiro (H264-somente: GUID `{6BC82762-4E63-4CA4-AA85-
  1E50F321F6BF}`, `hevc=0, av1=0` sempre); pipeline offline por
  inteiro (`PushVideoFrameOffline`, roteador
  `HandleMediaIOVideoDataCallback`, `InitLocalProcessorOffline` —
  falha de vídeo fatal, falha de áudio só desvia); `12de20`/`12df60`
  por inteiro (liberar buffers retidos, segunda thread do grafo,
  mapa novo do bloco 0x2c0: ints +0x2a0/+0x2a4 do efeito 2);
  objeto 0xd0 bytes em `+0x8a0` RESOLVIDO como temporizador de
  ociosidade (30 s, `"Timeout. Idling camera effects down to save
  resources"`); `param_6` parcialmente resolvido (campo de 8 bytes
  do descritor, atravessa sem ser lido); enums conferidos no header
  do SDK 13 (`NV_ENC_CAPS` 30 = `ASYNC_ENCODE_SUPPORT`; SEI
  136/137/144/147). **Correção à 19 anotada no trecho antigo
  (§10.38 e §3.3.1 da 19): o 2 do parser não é `uReserved1[0]` —
  é o bit 1 do dword de flags no offset 20 do
  `CUVIDPARSERPARAMS`, e o flag `+0x90f` é sempre 0 nos dois call
  sites do construtor (espera de reconfiguração = código morto
  nesta build).** Nova seção §10.39. Contagem dos 8 originais sem
  mudança: 3 resolvidos (1, 5 e 7), 5 parciais (2, 3, 4, 6 e 8), 0
  desconhecidos. Abertos para a 21: `FUN_180115300`,
  `FUN_1800739e0`, `FUN_1800e5b30`, `FUN_1800df910`/`FUN_1800df960`,
  `FUN_18012e600`, `FUN_1800558f0`, `FUN_180016610`,
  `FUN_180122370`/`FUN_180122eb0`/`FUN_180128450`/`FUN_1801286a0`,
  `FUN_18007e120`/`FUN_18007d390`/`FUN_18007a670`,
  `FUN_1800739f0`, `FUN_180126460`/`FUN_180125970`/`FUN_180125550`;
  sentido do bit 1 do flags dword do parser; conteúdo de
  `raw_seqhdr_data[0..8]` para AV1; sentido exato do `param_6`;
  resto do mapa do bloco 0x2c0. OTA offline só com decisão do
  Tonny.
- 2026-12-04 (vigésima primeira rodada): Ghidra runs CoreR21 (15
  funções, 2.353 linhas, projeto `ghidra_proj41`) e CoreR21b (16
  funções, 2.582 linhas, projeto `ghidra_proj41b`): push offline
  (`FUN_180115300` = guarda-NULL + tail-jump para o
  `PushVideoFrame`) e ao vivo (`FUN_1800739e0` → `FUN_1800baae0`
  = `NvMxnCltMediaFileIO_ReceiveVideoPacket`); `param_6` =
  callback (sempre NULL nos chamadores observados) e `param_7` =
  input layer (0 = vídeo, 1 = fundo, outro = −40);
  `QueueManager::Push` (`FUN_180132ec0`, ring buffer: flag 0 =
  descarta-mais-antigo, flag 1 = espera até 300 ms, conversão
  BGRA→BGR); threads FG (`FUN_18012d360`, fila `+0x3b8`) e BG
  (`FUN_18012d180`, fila `+0x618`, sentinela/EOS);
  `FUN_18012e600` (idle-down = reconcile com lista vazia em modo
  override) e `FUN_180114280` (reinício do temporizador
  CONFIRMADO — cada quadro reinicia os 30 s);
  `FUN_1800e5b30` (wrapper do `nvEncGetEncodeCaps`, sonda pergunta
  `NV_ENC_CAPS_WIDTH_MAX` = 16 para o H264);
  `FUN_1800df910`/`FUN_1800df960` (fator de altura de croma / nº
  de planos de croma); grafo por inteiro (`FUN_180122eb0`
  desmonta, `FUN_180126460` inicializa — efeito desconhecido =
  erro fatal 2, modos fresh/incremental/resolution-retarget,
  `FUN_180125970` ativa o frame-gen com lazy load);
  `ProcessMediaFile` (`FUN_180039f20`, 11.236 bytes) por inteiro
  (portões de entrada, guarda de já-em-andamento, switch de ids
  de entrada — 5 = VSR com portão Ampere, 15 = strength +
  faceTracking, 20 = frame-gen com portão Ada —, passthrough do
  pipeline ao vivo, modelo + StartPipeline numa background
  thread); tensão 5 vs 21 (VSR) RESOLVIDA como duas numerações;
  invólucro `0x1800bc8e0` com papel resolvido e nome irresolvível
  (38 exports só por ordinal); mapas do `d4550` (7 mapas por
  swap-com-vazio, layout e destructors). **Correção à 20 anotada
  no trecho antigo (§10.39, §4.22, §7.22 e §3.2 da 20): o `+0x38`
  do decoder NÃO é "deinterlace" — é o nº de planos de croma
  (1 para 420/422, 2 para 444); o rótulo antigo era um palpite
  pelos valores 1/2 coincidirem com o enum
  `cudaVideoDeinterlaceMode`.** Nova seção §10.40. Contagem dos
  8 originais sem mudança: 3 resolvidos (1, 5 e 7), 5 parciais
  (2, 3, 4, 6 e 8), 0 desconhecidos. Abertos para a 22:
  `FUN_1800bca30`, `FUN_1800ba830`, `FUN_180123c50`,
  `FUN_1801286a0`, `FUN_180128420`, `FUN_18002a840` + mapa
  id→nome; call sites do `FUN_180114280`; 2º parâmetro fgx em
  `nó+0xe8`; chaves dos 5 mapas restantes; resto do mapa do
  bloco 0x2c0; sentido fino do `param_6`. OTA offline só com
  decisão do Tonny.
- 2026-12-04 (vigésima segunda rodada): Ghidra runs CoreR22 (9
  funções, 2.465 linhas, projeto `ghidra_proj42`) e CoreR22b (8
  funções, 1.183 linhas, projeto `ghidra_proj42b`): corpo ao vivo
  (`FUN_1800bca30` → `FUN_1800d4380` = `receiveVideoPacket`, com
  backpressure de 16 pacotes e erro −9112; `FUN_1800bd0d0` =
  busca de sessão por chave de 64 bits com hash FNV-1a) e
  StartPipeline (`FUN_1800ba830` =
  `NvMxnCltMediaFileIO_Initialize`, objeto de 0x130 bytes);
  **o tradutor `FUN_180123c50` e a tabela id→nome
  `FUN_18002a840` — os olhos são o id 8 (`CamEyecontact`), o
  efeito 15 é a vinheta (`CamVignette`)**; pop
  (`FUN_1801286a0` = "Process Next frame", com o medidor de
  latência de 110% com o código exato — limiar = orçamento ×
  1.1, evento 25, 1 vez por minuto — e o dequeue
  `FUN_1801322e0` com pacing de 95% do intervalo, clamp de
  50 ms e detecção de fora de ordem; `FUN_180144520` = rodar o
  grafo; `FUN_180122200` = fps como razão num/den); os 2 call
  sites do `FUN_180114280` são do áudio (thread `Run()`
  `FUN_1801092a0` e processador de quadro `FUN_18010b840`);
  frame-gen (`nó+0xe8` = `fgxModelType`, `FUN_180152f70` com 8
  parâmetros, sonda `FUN_18014dd90` cacheada); `FUN_1801209d0`
  = insert do `unordered_map` (nó 0x2d0, chave em `+0x10`);
  mapas do `d4550` (mapa `+0x148`/`+0x160` = efeitos de entrada,
  chave = id JSON); bloco 0x2c0 (`+0x2b8` = multiplier,
  `+0x2bc` = modelType do frame-gen). **Correções à 21
  anotadas nos trechos antigos (§10.40 e §3.5.1/§4 da 21): o
  efeito 15 é a vinheta, não os olhos (os olhos são o id 8);
  não existe mapa id→nome a popular (o nome vem do switch
  `2a840`); o case 5 do `123c50` é pulado, não fundido com o
  6.** Nova seção §10.41. Contagem dos 8 originais sem
  mudança: 3 resolvidos (1, 5 e 7), 5 parciais (2, 3, 4, 6 e
  8), 0 desconhecidos. Abertos para a 23: `FUN_1801478c0`,
  `FUN_1800d6080`, `FUN_1800bdec0`, `FUN_1800cc710`/
  `FUN_1800ccc40`; campos do descritor de superfície do
  frame-gen; identidade fina do id 7; quem preenche o mapa
  `+0x148`/`+0x160`; motivo da supressão da vinheta; id 12
  rejeitado ao vivo; sentido fino do `param_6`. OTA offline só
  com decisão do Tonny.
- 2026-12-04 (rodada 23): 5 runs Ghidra (CoreR23, CoreR23b,
  CoreR23c, CoreR23d, CoreR23e — 30 funções, 6.394 linhas de
  descompilado): **processador de nó `FUN_1801478c0`** (a
  virtual `subNó+0x30` é onde o nó 7 dos olhos executa);
  **bindings do pós-processo `FUN_180147700`**; **segundo
  chamador `FUN_180144a90` + commit `FUN_180134830`**
  (portão `handle+0x1d0`, 3 superfícies resolvíveis, < 256
  bindings → `1562f0` vazio / `155db0` não-vazio);
  **strip down `FUN_1800d6080`** (flag `+0xb18` + broadcast
  em 14 condvars); **push no ring `FUN_1800bdec0`** (com
  cópia) + grow `c62f0`/`c6110` + pop `d2a40`;
  **encodeAudioPCM `FUN_1800cc710` / encodeVideo
  `FUN_1800ccc40`** (codec por `+0x40`, GUIDs NVENC
  confirmados, preset P4, rotação, OBU AV1);
  **descritor do frame-gen = `NvCVImage`** ([3]=pixelFormat
  default 7 BGRA, [4]=componentType default 1 U8, byte
  `+0x17`=`planar` (**CORREÇÃO da 26:** a 25 lia
  `reserved`; o `reserved` é `+0x1a`–`+0x1b`); `125b70`
  singleton, `125b10` seletor `handle+0x38`/`+0xb8`,
  `125970` eager load, `12d360` "FG Start Streaming",
  `125670` executor do pós-processo — não o preenchedor —,
  `121fd0` reset do pipeline); **id 7 =
  renomeação para o nó 5** (case idêntico ao 6) e **default
  12 do `126460`**; **reconcile `128fb0` / update-params
  `129510` / retarget `122460`** (modos fresh/incremental/
  resolution-retarget com as strings exatas);
  **SetEffectCombinations `12f330` / despachante `130100`
  / InitLocalProcessorOffline `33a40` (nome confirmado) /
  `7e120` / `7d390` / BackgroundSourceSwap `12b5b0` /
  teardown `122eb0` / `125550`**; **mapa `+0x148` sem
  produtor após 5 runs**. **Correções à 22 anotadas nos
  trechos antigos (§10.41, §3.5.2/§3.1.3/§3.5.1 da 22):
  `+0xa20`/`+0xa48` são rings, não mapas; `bdec0` é push de
  ring com cópia; call site `12bb32` está no `12b5b0`, não
  no `PushVideoFrame`; nome `InitLocalProcessorOffline`
  confirmado.** Nova seção §10.42. Contagem dos 8 originais
  sem mudança: 3 resolvidos (1, 5 e 7), 5 parciais (2, 3, 4,
  6 e 8), 0 desconhecidos. Abertos para a 24: vtable
  `subNó+0x30`; `1562f0`/`155db0`; `146e10`; `125bf0`/
  `125690`/`134a10`; quem preenche o mapa `+0x148`
  (`20e70`, `1154a0`, `115520`, `76430`, `77b30`); 3 mapas
  restantes; papel fino do nó 12; 4º argumento do `1209d0`;
  quem chama o `144a90`. OTA offline só com decisão do
  Tonny.
- 2026-12-04 (vigésima quarta rodada): **destinos do commit
  `1562f0`/`155db0` (portões de formato, erro −9; struct
  `nó+0x110` = `{modo 2 ou 7, bindings}`) / check global
  `146e10` (nó PP existe e tem sub-nós) / despachante-mestre
  `134470` (flags `+0x18`, bindings `+0x1b0`, destinos
  `155770`/`155db0`/`155a00`/`1562f0`/`1560e0`) / verificador
  `146e30` (decide incremental vs fresh) / `125bf0`
  (contexto do nó PP) / `125690` (despachante do frame-gen:
  pipeline vs `NvMaxineFrameGeneration`) / `134a10`
  (post-process-transfer) / quem chama o `144a90`
  (`125670`, guarda + tail-jump) / construtor fresh `146450`
  / inicializador de nó `1453e0` (cadeia `+0x50`/`+0x58`,
  buffer temporário `+0x20`) / finalizador `14d110` (tabela
  id→nome: 6 Denoising, 12 Transfer, 7 GazeRedirection, 1
  FACE_TRACK, 19 RELIGHTING, 0 GreenScreen, 2 NPP_BLUR;
  elo gaze↔facetrack via `14cad0`; máscara AIGS via slots 11
  e 12) / inicializador de sub-nó `144d80` (slot 2 =
  initialize com o caminho do modelo; gaze → `manager+0x949`)
  / `1206f0` (insert de descritores) / resets `1444e0`/
  `13c9c0` (slot 13) / vtable do sub-nó mapeada (slots 2, 6,
  11, 12, 13)**; **nó 12 = "Transfer"**; **os 4 "mapas" são
  rings**; **não existe 4º argumento do `1209d0`** (FNV-1a,
  14 call sites); **produtor do `+0x148` sem identificação
  após varredura global** (novo suspeito: cluster `13b4a0`).
  **Correções à 23 anotadas nos trechos antigos (§10.42,
  §3.3.3, §4 itens 6 e 9 da 23): `125670` não contém o corpo
  do `144a90`; retorno do `125bf0` é usado; 4º argumento do
  `1209d0` não existe; os 4 "mapas" são rings.** Nova seção
  §10.43. Contagem dos 8 originais sem mudança: 3 resolvidos
  (1, 5 e 7), 5 parciais (2, 3, 4, 6 e 8), 0 desconhecidos.
  Abertos para a 25: factory `135e30`; destinos do commit
  `155770`/`155a00`/`1560e0` e kernels de cópia; construtores
  `149230`/`14b770`; preenchedor do descritor `handle+0x38`;
  produtor do `+0x148`; `13c720` e os caminhos de modelo no
  manager; slots restantes da vtable. OTA offline só com
  decisão do Tonny.
- 2026-12-04 (vigésima quinta rodada): 7 runs do Ghidra
  (CoreR25–CoreR25g, 30 funções descompiladas). **O
  `135e30` NÃO é o factory — CORREÇÃO à 24: é o
  inicializador das camadas de saída** (`NvMaxine_NUM_LAYERS`
  = 4; formatos 2 e 5 do `NvCVImage_PixelFormat`); **o
  factory de verdade é o `13bbc0`** (12 nomes, com
  `GazeRedirection` → GazeWarp 0x1b0, `EyeSizeSensitivity`
  padrão 3, 68 landmarks); **o `13b4a0` NÃO é o produtor do
  `+0x148` — é o destrutor do `NvMaxineBlur`**; stubs
  `11d600`/`11d8e0`/`11d6f0`/`11d440` = API `NvCVImage` por
  delay-load; `13c720` = setar parâmetro string do sub-nó;
  **RTTI: 13 classes `NvMaxine*` e vtables completas
  (slots 0–14)**; os 3 destinos do commit (`155770`/
  `155a00`/`1560e0`) e os kernels como lançadores CUDA (o
  código de pixel é SASS); construtores incremental
  (`149230`) e retarget (`14b770`/`149c80` — só os nós
  "resolution-sensitive" são reinicializados); frame-gen
  (`153020` enfileirador, `151410` interpolador com fator
  2–4, `125690` despachante, trabalhadora `153310`); **os
  slots do GazeWarp lidos linha por linha** (`166f00` slot
  1, `1672a0` slot 2 com `UseCudaGraph = 0`, `167230` slot
  5, **`168a60` slot 6 por quadro — CORREÇÃO à 24: o corpo
  ESTÁ neste DLL**, não fora; mudar a sensibilidade exige
  recarregar o modelo); snapshot do grafo (`13fc00`/
  `13d790`, slot 7 = clone do FaceTrack). Contagem dos 8
  originais sem mudança: 3 resolvidos (1, 5 e 7), 5
  parciais (2, 3, 4, 6 e 8), 0 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA25.md`;
  nova seção §10.44. Abertos para a 26: kernels CUDA
  restantes, nomes dos slots, produtor do `+0x148`,
  escritor dos caminhos de modelo, site do `handle+0x38`
  (`12d360`), enums `NvCVImage`, worker `153310`,
  landmarks para o GazeWarp. OTA offline só com decisão
  do Tonny.
- 2026-12-04 (vigésima sexta rodada): 5 runs do Ghidra
  (CoreR26, CoreR26b–e; 58 funções descompiladas). **Fatbin
  CUDA no DLL** (seções `.nv_fatb`/`.nvFatBi`, magic 5×) —
  o código de pixel dos kernels é SASS dentro do próprio
  DLL; **os 5 lançadores dos destinos do commit** e os 5
  helpers de lançamento (cadeia push → lançador → pop →
  `cudaLaunchKernel` → `cudaPeekAtLastError`, erro −1209);
  **enums `NvCVImage` confirmados no header público**
  (2 = A, 5 = BGR, 7 = BGRA; MemSpace 1 = GPU);
  **CORREÇÕES à 25:** `memSpace=1` é GPU (não CPU_PINNED),
  `+0x17` é `planar` (não `reserved`), os portões leem
  `numComponents`/`planar`/`gpuMem`/`pixelBytes`; **o
  objeto da sessão é o `mediafile_io::VIOPipeline`**
  (`bbce0` = make_shared, `be390` = construtor — o
  produtor ESTÁTICO do `+0x148`); **hipótese `7d800`
  refutada** — é o ResolutionRetarget ao vivo (3 caminhos,
  logs); **os nomes dos slots 1/3/4/7/8/9/10/11/12/13/14**
  (slot 3 do GazeWarp: EyeSizeSensitivity 2–6, `+0x1ac = 1`
  dispara o reload; slot 3 do Relighting carrega o HDRI);
  **o alimentador `12d360`** ("FG Start Streaming") monta
  o descritor por quadro; **o worker do frame-gen
  `153310`** (construtor + loop) e os helpers (`153ca0`,
  `150740`, `152800`, `14e590` — que liga o flag `+0x1c0`,
  `14df70`, `153760`/`1537f0`); **o buffer temporário do
  nó 7** (`14cad0`/`14d110`) — não há caminho de landmarks
  no cliente. Contagem dos 8 originais sem mudança: 3
  resolvidos (1, 5 e 7), 5 parciais (2, 3, 4, 6 e 8), 0
  desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA26.md`;
  nova seção §10.45. Abertos para a 27: slots 9 do Blur e
  do Upscaler, produtor dinâmico do `+0x148`, escritor dos
  caminhos de modelo, vtable do `VIOPipeline`, slots de
  kernel sem lançador, significado do slot 10, `14d110`,
  `153ab0`/`16610`, `1517c0`. OTA offline só com decisão
  do Tonny.
- 2026-12-04 (vigésima sétima rodada): 3 runs do Ghidra
  (CoreR27, CoreR27b–c; 16 funções descompiladas + a
  `92d0` lida no assembly). **Os 2 lançadores "sem dono"**
  (`157720` → `0x2c4d18`, 12 args, `compositeOverConstantGPU`;
  `157a80` → `0x2c4d20`, 9 args, `compositeOverZeroGPU`) —
  array de kernels completo (11/11)
  **[CORREÇÃO (rodada 28, §3.5): o array tem 15 slots
  (`0x2c4d00`–`0x2c4d70`), não 11 — e os lançadores SÃO
  chamados por `call` direto.]**; **o registrador
  `1567e0`** (15 kernels com os nomes mangled do fatbin) e
  **os modos 2/7 = Multiply/DarkenAlpha**; **o slot 10 =
  "resolution-sensitive"** (call sites `14a35a`/`14b095` no
  `149c80`, logs `"Initializing post-process node after
  output retarget"` / `"Reinitializing resolution-sensitive
  node after output retarget | preset="`) — só o GazeWarp
  retorna 1; **os slots 9 do Blur (`15bb40`) e do Upscaler
  (`15dc60`)** (Blur: 7 Deallocs + destrói o handle `+0x138`
  via `19d250`); **CORREÇÃO à 26: a vtable do `VIOPipeline`
  tem só 4 slots** (`_Destroy`, `_Delete`, deleting dtor,
  `_Get_deleter` = NULL — os "slots 4/7/13/16/20" eram os
  COLs das vtables vizinhas: `Concurrency::invalid_operation`
  e `Concurrency::details::_DefaultPPLTaskScheduler`); **o
  `14d110` por inteiro** (tabela id→nome de 7 entradas;
  fiação por máscara AIGS; `14cad0` para o nó 6 E o nó 7);
  **o snapshot `13fc00`** (clona o FaceTrack, insere chave
  1 no mapa `VIOPipeline+0x1d0`, retorna 7) **e o insert
  genérico `13d1a0`** (FNV-1a; 3 call sites, nenhum no mapa
  `+0x130` — o produtor do `+0x148` continua sem
  identificação; os leitores buscam a chave 5 = VSR);
  **o `CreateHandle` `ba210`** (único chamador do `bbce0`;
  cadeia de criação fechada — nenhum dos três seta
  `VIOPipeline+0x58`, então o escritor dos caminhos de
  modelo vive fora do DLL); **o `153ab0`** (limpeza da fila)
  **e o `1517c0`** (eager load do frame-gen, −7 sem
  dimensões). Contagem dos 8 originais sem mudança: 3
  resolvidos (1, 5 e 7), 5 parciais (2, 3, 4, 6 e 8), 0
  desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA27.md`;
  nova seção §10.46. Abertos para a 28: os gêmeos
  `140670`/`141280`, o `13d470`, o `156540`/`156660`, o
  `155730`, os kernels `157fa0`/`157e80`, o `13c9c0`/`146f0`,
  o `128fb0`. OTA offline só com decisão do Tonny.
- 2026-12-04 (vigésima oitava rodada): os gêmeos `140670`/`141280`
  (get-or-create de nó de camada, descartados como produtores do
  `+0x148`), o `13d470` (insert do `std::set`), a conversão de cor
  (`156540`/`156660`, o blur em espaço pré-multiplicado), o `155730`
  (inicializador estático C++ rodado pelo CRT no carregamento do DLL),
  os 15 kernels fechados (correções à 27: array com 15 slots, lançadores
  chamados por `call` direto, 4 sem chamador = código morto), o
  `13c9c0`/`146f0` (reset e append de vetor), o `128fb0`
  (`EffectCombinationUpdate`) por inteiro com o produtor do `+0x148`
  resolvido (o `76000`), e a CoreR28c (10 funções de apoio). Correção
  de registro: a 27 afirmou ter atualizado os mestres, mas as seções
  §10.46/§4.29/§7.29 não existiam — fechadas durante a 28. Contagem
  sem mudança: 3 resolvidos, 5 parciais, 0 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA28.md`; nova seção
  §10.47. Abertos para a 29: o `171f60`, o `143190` por inteiro e o id
  13, o `143cc0`, o `125970`/`134290`/`122eb0`, os slots 6 do Resize e
  do AIGS. OTA offline só com decisão do Tonny.
- 2026-12-04 (vigésima nona rodada): o `171f60` (blur separável em
  2 direções com intermediário transposto, 4 lançamentos por quadro,
  os 2 call sites são ramos alternativos pelo flag `+0x440`), o
  `143190` por inteiro (9 buscas FNV-1a verificadas, ordem fixa de
  criação, o id 13 é o segundo Transfer — item 30 resolvido), o
  `143cc0` por inteiro (desanexador: sync do stream, mutex, reset +
  slot 5 por sub-nó, destrói o stream) com correção à 28 (o 2º
  `13c9c0` é do `143f00`, não do `143cc0`), o `125970`/`134290`/
  `122eb0` (os dois fins do `128fb0`, idênticos aos da 21), os 4
  outros call sites do `76000` conferidos, e os slots 6 do Resize
  (`15a790`, ROI/letterbox/despacho por formato) e do AIGS
  (`159af0`, portões e bind once). A run CoreR29 já estava em
  andamento (agente-irmão) e foi reutilizada; o rascunho do
  relatório foi completado. Contagem sem mudança: 3 resolvidos, 5
  parciais, 0 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA29.md`; nova seção
  §10.48. Abertos para a 30: os inicializadores `171ed0`/`172510`;
  o `13f270` por inteiro; o `143f00` no Ghidra e o `13d560`; os
  flags `+0x440` e `+0x190`; as funções `121fd0`, `133d70`,
  `12df60`, `12fc90`; o `121000`. OTA offline só com decisão do
  Tonny.

- 2026-12-04 (trigésima rodada): os inicializadores `171ed0`/`172510`
  **com CORREÇÃO à 29:** cada um registra UM kernel só (`172370`
  fastBlur; `172810` vinheta DarkenAlpha `OptEllParaboloidSeg`) — os
  outros 5 lançadores são lazy-init na primeira chamada; o `13f270`
  por inteiro (destrutor do manager: set → holders → mapa →
  `shared_ptr` → set/mapa → 2 mutexes); o `143f00` no Ghidra (log
  `"[OFEFCT] <verbo> post-process node: <nome>"`, verbos
  `Clearing`/`Removed`/`Discarding`); o `13d560` (guarda de mutex com
  `WaitForSingleObject` 5.000 ms e exceção); os flags `+0x440` (Blur)
  e `+0x190` (AIGS) — seta o slot 12 via `14d110` (`dl = 1`), limpa
  o slot 13 via o reset `13c9c0`, sem limpeza por quadro; as 4
  funções chamadoras (`121fd0` reset do retarget, `133d70` destrutor
  do compositor, `12df60` BG Stop, `12fc90` Stop mestre FG+BG); o
  `121000` por inteiro (find FNV-1a do mapa_2). Contagem sem mudança:
  3 resolvidos, 5 parciais, 0 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA30.md`; nova seção
  §10.49. Abertos para a 31: os 4 call sites do slot 12 fora do
  `14d110`; os campos `+0x2a0`/`+0x2a4` do Blur; o `13f3f0`; o 3º
  argumento do `11e450("SrcImage0")`; o chamador do `133d70`; o
  `13cde0`; o registrador `ece10`. OTA offline só com decisão do
  Tonny.

- 2026-12-04 (trigésima primeira rodada): os 4 call sites do slot
  12 fora do `14d110` **com CORREÇÃO à 30** (só os 4 do `14d110`
  são o slot 12 dos efeitos; os outros 4 são offsets `0x60` de
  outras vtables — enumerador MF, fonte MF, captura VIDSRC — ou
  um campo de função no resampler de áudio; o `0dac30` lê a
  duração do arquivo via `IMFSourceReader::GetPresentationAttribute`
  com `MF_PD_DURATION`); os campos `+0x2a0`/`+0x2a4` do registro
  0x2c0 — registro genérico por tipo, Blur = fps num/den,
  SuperResolution = int sem nome + força do VSR (float, padrão
  0,5, validador `170ab0`); o `13f3f0` (logador de erro NvCV);
  Src ← `+0x50`, Dst ← `+0x58` do AIGS (correção ao endereço
  citado na 30); o `133d70` só via thunk `2277c0` no `atexit`
  (compositor singleton global); a cadeia `115280` → `115130` →
  `12fc90` (destruidor/destrutor da sessão, `terminate()` se as
  threads não pararam); o `13cde0` (slot 12 do Relighting, `xchg`
  atômico em `+0x260`); o registrador `ece10` (49 kernels YUV→RGB
  + 3 constantes). **Correção: o `1b39a4` é o guarda CRT
  `_Init_thread_header` (104 B), não o resolvedor** — anotada na
  §3.7 da 30 e na §3.7 da 31. Método novo: COLs RTTI guardam
  RVA32 (`COL+12` → TypeDescriptor, nome em `+16`) — verificado
  em GazeWarp, Relighting e SuperResolution (vtable `0x180247a78`).
  Relatório escrito por dois agentes em paralelo e fundido numa só
  versão consolidada. Contagem sem mudança: 3 resolvidos, 5
  parciais, 0 desconhecidos. Detalhe em
  `inspecao-broadcast/INSPECAO_BROADCAST_RODADA31.md`; nova seção
  §10.50. Abertos para a 32: o par do Blur (`13cc50`/`13ca80`); o
  int do SuperRes (`+0x188`); o `+0x58` do AIGS; as 4 chamadoras
  do `115280` e quem salta para o thunk `0x18021b4a0`; confirmar o
  IID `{279A808D...}` no `mfobjects.idl`; o stub `11e510`. OTA
  offline só com decisão do Tonny.

- **2026-12-04 — Rodada 32:** par do Blur `13cc50`/`13ca80`
  (força float com sentinela −1,0 → padrão 0,5, raio =
  força×14+1 em `+0x130`, força em `+0x134`); int do SuperRes
  `+0x188` = nível de qualidade do VSR (log no slot 6
  `16f5e0`); slots 1/2 do SuperRes; slot 11 do AIGS
  (`+0x188` = ponteiro da imagem em cache); `+0x58` do AIGS
  = Dst, `+0x50` = Src — quem escreve o `+0x58` continua
  aberto (não é o slot 2 nem o executor `1478c0`); 4
  chamadoras do `115280` (`76d80`, `774e0`, `7a790`,
  `7e120`) com os nomes de 2º nível abertos; tabela de 48
  thunks em `.rdata` (VA `0x1802867d5` **— C12: VA ESPÚRIO; o correcto é `0x1802865d5`**), não é CFG; stub
  `11e510` = `NvVFX_SetObject`; IID `{279A808D...}` =
  `IID_IMFMediaSource` (no `mfidl.idl`); `{6C990D33...}` =
  `MF_PD_DURATION` (confirmação independente da 31); par do
  AIGS `13cc40`/`13ca70` = byte "Mode" do GreenScreen; slot 2
  do AIGS `158620` por inteiro (criar → ModelDir → Mode →
  CudaGraph 0 → stream → Load → estado realocado).
  CORREÇÃO à §3.5 item 4 da 31: quarteto da entrada em
  `+0x298`/`+0x29c`/`+0x2a0`/`+0x2a4` (o `+0x280..+0x28c` é
  o destino no pipeline). Ghidra CoreR32 11/11 (2.217
  linhas) + CoreR32b 1/5 (4× "NO FUNCTION AT"). Contagem sem
  mudança: 3 resolvidos, 5 parciais, 0 desconhecidos.
  Detalhe em `inspecao-broadcast/INSPECAO_BROADCAST_RODADA32.md`;
  nova seção §10.51. Abertos para a 33: quem escreve o `+0x58`
  do AIGS; os nomes das 4 chamadoras do `115280`; a identidade
  da tabela de 48 registros em `.rdata`; a semântica do "Mode";
  os nomes dos stubs lazy. OTA offline só com decisão do Tonny.
- 2026-12-04 (trigésima terceira rodada): o ligador do grafo escreve o
  `+0x58` (item 59); os nomes do modo offline (itens 60–63); o "Mode"
  booleanizado (item 64); os 9 stubs lazy (itens 65–73); o Load Config
  existe (item 74); a correção do raio do Blur (item 75, C10). Correções
  C4–C10 à 32 aplicadas também nos trechos antigos (§10.51). P3 não
  confirmado no Core DLL. Nova seção §10.52. Sincronização dos mestres
  corrigida (as cópias de `inspecao-broadcast/` estavam na 31 — ver
  `CORRECAO_SINCRONIZACAO_MESTRES.md`).
- 2026-12-04 (trigésima quarta rodada): P3 FECHADO COMO ESPÚRIO (item 82, C12 — VA errado por 0x200); entradas de `76d80`/`77742`/`24290`/`33a40` (itens 83–85, C13–C14); mapa de Mode do frame-gen e `16ac60` = Relighting, não SuperRes (itens 76–77, C11); imports extra do stub Load (item 78); família lazy completa = 27 (item 79); contador 300 (item 80); descompilações `151410`/`12d360`/`144d80`/`141e80`/`142050`/`167230` (itens 86–91); varredura de verificação 6/6; correcções C15–C17. Nova seção §10.53. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-04 (trigésima quinta rodada): quem carrega o Core RESOLVIDO — addon `.node` `NvBroadcastBackendComm.node` (itens 92–97); thunk `0x21b5d0` resolvido como negativo (item 98); nome de `24290` DESCONHECIDO, objeto descrito (item 99); SuperRes slot 6 com só QualityLevel + Strength, default QualityLevel=21 (item 100); prefixo do log R34-7 resolvido com C18 (item 101); vtable do GazeWarp 15/15 e FaceTrack por inteiro (itens 102–119, C19–C20); landmarks fixos em 68; pose NÃO está no Core (#4 estreitado); separação `774e0`/`77742`/`779d5` feita; nota do JDK em `SETUP_GHIDRA.md` §5. Nova seção §10.54. Regra absoluta nova (Silvio, ~20:51): avisar o Silvio ao fim de CADA rodada. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-04 (trigésima sexta rodada): FaceTrack `+0x648` resolvido (item 120 — slot 1 do Upscale); chamadores dos slots 8/14 do FaceTrack e slot 7 sem chamador directo (itens 121–123, C24 refuta D4); FaceDetect completo — vtable `0x180247640`, slot 1, slot 2 com `Temporal` = 1, Run com binding do array de caixas (itens 124–126, C21–C23); byte `+0x1ad` = `EnableLookAway` (item 127); 12 tabelas de resolução (itens 128–129, C25–C27); `11c6c0` carregador do NvCVImage e `39f20` = ProcessMediaFile (itens 130–131); carregador fechado — prefixo isolado, caminho final `...\ui\NvBroadcastCore.dll` com discrepância `ui\` vs `nv\`, wrappers `0x5e370`/`0x4f4b0`, máquina de estados `0x57110` completa, tabelas do `.node` × RVAs negativo, DLLs não verificados fechados (itens 132–137, C29–C30); `0x5b170` refutado, mapa chave→tamanho do SetObject, app sem QualityLevel (itens 138–140, C28). Nova seção §10.55. Regra absoluta nova (Silvio, ~21:09): nunca perguntar se continua — criar rodadas até 100. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-04 (trigésima sétima rodada): fps 30/60 PROVADO (itens 141–144 — slot 14 selector de preset, chaves 30/60; cadeia JS → .node caso 7 → SetObject(36) → worker `0x5b170` → `33830` → `7d800` → `122460` → preset → slot 14); copy-ctor do FaceTrack `13d790` e cloner `13fc00`, `126460` = orquestrador de reconcile/rebind (itens 145–146); campo `+0x00` do struct de formato 0 no live, nome/semântica DESCONHECIDA (item 147); ctor `20f90` com defaults 21/0.5f (item 148); executor NÃO re-executa o slot 2 — v0.4 item 94 CONFIRMADO (item 151); writer de lookaway ≠ 0 e consumidor de `nó+0x10` DESCONHECIDOS (itens 150/152); discrepância `ui\` vs `nv\` RESOLVIDA (script NVI2 achata o layout — item 153, C31/C32); thunk `0x21b5d0` FECHADO como inalcançável a partir do Core (item 154); range do QualityLevel RESOLVIDO nos docs públicos (item 155); objecto central do MTC Core caracterizado, nome C++ DESCONHECIDO (item 156); struct do thread offline 0x170 B mapeada (item 157); `0xf66bc` = CRT `__acrt_GetModuleFileNameA` (item 158); mapa SetObject 19/19 e `eyeContact` = tipo 8 (itens 159–160, C33/C34); ModelDir até ao slot 2, chamador e origem do VALOR DESCONHECIDOS (item 161). Nova seção §10.56. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-04 (trigésima oitava rodada): `+0x00` = flag de origem (0 live / 1 fundo), builder `12b5b0` = BackgroundSourceSwap (itens 162–164, 172–173, C35–C36); singleton da superfície de entrada — `136910`/`1377c0`/`137460`/`1376b0` + elenco (itens 167–171, C37–C40); fps 30/1 verbatim da config da app, zero constantes 30000/1001 (item 174) **(C93 (40): ERRADO em parte — 30000 ocorre 5× como timeout/campo de struct, nunca como fps; 1001 ocorre 0×)**; `122200` com exactamente 2 chamadores (item 175); lookaway ≠ 0, consumidor de `nó+0x10`, chamador do FaceTrack slot 2 e origem do VALOR do ModelDir NÃO encontrados — DESCONHECIDOS (itens 165–166, 183–185, C41–C42); thunk fechado em 28 módulos do instalador (item 176); VSR slot 2 = init/load, slot 3 = setter que ESCREVE QualityLevel (itens 177–178, C44–C45); custom actions só permissões/config (item 179); singleton sem nome, `0x30e50`/`0x31180` não são singletons (item 180, C46); `+0x98` nomeado, `+0x18` = config combinada de media source (item 181, C47); payloads chave 74 nomeados, 60/81 parciais (item 182); packer do `.node` em `0x51ca0` (item 189, C43); Ghidra 8/9 resolvido por projeto fresco, só `0x9820` persiste (item 190); alvo `0x76d80` negativo mantém-se (item 191). Correções C35–C47. Nova seção §10.57. Diretrizes novas do operador (22:32 total consolidado no índice; 22:34 corrigir/confirmar/registrar tudo; 22:35 arquivo absoluto; 22:36 arrumar os MDs) registradas no PLANO §12. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-04/05 (trigésima nona rodada): origem do VALOR do ModelDir RESOLVIDA — sistema OTA (`0x130ad0`/`getOTAPaths` → static 15×260 B → blob no grafo → despacho `144d80` → slot 2 → `NvAR_SetString`, itens 208–210, C56–C57/C60); chamador do FaceTrack slot 2 ENCONTRADO — `0x144d80`, dispatcher por nome de efeito (item 203, C59/C62); cadeia do lookaway completa até ao NvAR, writer de lookaway ≠ 0 DESCONHECIDO (itens 196–199, C48–C49); `rsp+0x128` = campo `+0x38` do struct de formato, `076bc0` não é cópia de 256 B, chamadores do trampolim `0x115300` ENCONTRADOS (itens 192–195, C50); `0x16a070` = slot 2 do Vignette, mapa completo das 12 vtables, AIGS com 15 slots (itens 200–202, C51/C53–C54); chamador do VSR slot 3 DESCONHECIDO, `16390` é helper de stream, não walker (itens 205–206, C52); nome do singleton sem avenida RTTI, `0x16610` = trampolim de `_beginthreadex`, papéis de `076000`/`1206f0`/`1285a0`/`19e4f0` e campos do singleton (itens 211–221, C55/C61/C63–C67); `0x9820` era erro de endereço, não dessincronização (itens 222–224, C68–C70/C74–C75); G13 parcial (despacho + semântica; fórmula SASS DESCONHECIDA, itens 225–228), G7 e G9 FECHADOS (itens 229–231, C72), G14 parcial (itens 232–233, C71), G15 sem novidade, G20 parcial (itens 234–235); QualityLevel com 2ª confirmação independente e sem tabela no Core (itens 236–237); numeração 1–48 não reconstruível — G18 FECHADO como veredicto negativo (item 238); pendências de teste live registadas (item 239). Correções C48–C75. Nova seção §10.58. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-05 (quadragésima rodada): lookaway FECHADO como negativo (nenhum escritor de `blob+0x40 ≠ 0` em todo o Core, item 353, C76); chamador do VSR slot 3 ENCONTRADO — `0x14c1b0` (itens 247/358); `0xf1cef` é dispatcher de jump-table de 6 vias, sem loop (item 249, C77); contratos de `136910`/`121000`/`128380` e de `1206f0` resolvidos (itens 254/350, 255/357); `+0xd0` é o struct de formato; gateway MCP local mapeado (`127.0.0.1:18100–18109`); cooldown de latência é 120 s, não 60 s (C94, item 411); 51 frentes A–AY. Correções C76–C277. Nova seção §10.59 (acrescentada na síntese da R41 — a síntese da R40 nunca a tinha acrescentado). Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos.
- 2026-12-07 (quadragésima primeira rodada): olhos — invólucro fino em volta de efeito fechado (patch único 256×64, regenerado — não deslocado; itens 691–709); nenhum peso no instalador (CONFIRMADO, 0 modelos em 283 entradas, itens 710–723); OTA dispara 1× na primeira inicialização do Core, quem baixa é o utilitário na instalação (itens 724–738); offline usa o mesmo `setEffectCombinations` do live e falha seco sem os modelos (itens 739–752); housekeeping C76–C277 + A1–A11 fechado (261 verificações, 0 falhas); vtable FaceTrack adjudicada: 15 entradas (C283); C284 expõe o falso da síntese da R40 sobre as linhas "60 s". Correções C278–C284. Nova seção §10.60. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #4 estreitados, não resolvidos.
- 2026-12-07 (quadragésima segunda rodada): censo instalador-vs-instalado 265 = 117 + 144 + 4 órfãos (itens 754–766); 0 pesos no payload, conclusão formal (itens 767–773); handshake Verify resolvido, mic profiles + origem do `model_path`, slots OTA nunca tocados, static +0x04=−1 inicial (itens 774–792); olhos: mutex não loga (fail-open, C287), wrappers CUDA, ninguém lê as saídas fora do Core (itens 793–801); D2 53/53 linhas §4 reparadas; D4 `memSpace` 1/0/1/2 (C285); D5 worker caso 36 no singleton (C286); correcções C285–C290 (C291 não existe — o candidato era uma confirmação). Nova seção §10.61. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2 e #3 estreitados, não resolvidos.
- 2026-12-07 (quadragésima terceira rodada): por que 68 landmarks (literal `0x44` no ctor do GazeWarp, fábrica `13bbc0`; SDK aceita 68 ou 126, 68 = iBUG 300-W; itens 802–816, C301); por que QualityLevel 21 (STREAMING_MEDIUM, cravado a literal em 7 sítios com Strength 0.5f, ninguém decide em runtime; itens 817–837, C291–C294); listagem da R42 §6 — `skipotadownload` leitura morta, `FeatureVersionList.txt` só em `--offline`, `RunTimeConfig`/`SetInstallDirPermissions`, diff exacto das duas `MaxineThinClientExt.dll`, `DownloadUrl` fallback NVI2, ramo `else` morto, string morta em 2 idiomas (itens 838–846, C295–C300); triagem do §0(f) — memSpace confirmado pelo header público, CAE4↔CAO2 mesmo `std::deque<double>`, CSTMGR 3 estados, singleton irrecuperável (itens 847–870); olhos — provedor CUDA resolvido (só Driver API `cu*`, sonda de stub 0x22, CUDA ≥12.0), 26 nomes JS do `.node`, 7 sítios de GetObject, gateway 0 referências, D-OLHOS-2 fechado (sensibilidade 2–6, defeito 3), fade e matriz provados negativos no Core (itens 871–890, C302); checklist 22 entradas novas [ ] + 3 por referência (md5 `72ac3589…`). Correções C291–C302 (a C291 é a primeira da R43 — na R42 o número ainda não existia). Nova seção §10.62. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados, não resolvidos.
- 2026-12-07 (quadragésima quarta rodada): L4 — ninguém "decide" 30 vs 60 (a câmara decide, o Core quantiza para o preset mais próximo no slot 14; itens 891–904, C303); L5 — dois ligadores (linkGraph 1453e0, retargetGraph 149c80), ligação só no reconcile, cadeia linear + um só buffer temporário (itens 905–925); L6 — o lookaway É enviado (=1) pelo toggle, premissa da R40 invertida (itens 926–941, C304–C305); listagem da R43 §6 — C301 decidido (C306), item 873 estreitado por asm completo, 4 das 18 perguntas do §0(f) estreitadas (itens 942–986, C306–C308); olhos — struct GetPreviewState 64 B resolvida, stub 36 corrigido, `0xd7770` = CreatePreview (itens 987–1001, C309–C314); checklist 61 entradas novas [ ] + 4 por referência (md5 `718cf9cb…`). Correções C303–C314. Itens 891–1001 (78 por inteiro, 33 parciais). Nova seção §10.63. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3 e #4 estreitados, não resolvidos.
- 2026-12-07 (quadragésima quinta rodada): L7 — a saída sai do grafo por um funil `0x3cb80` que não toca no quadro, passa por uma ponte de memória partilhada com 3 slots e seqlock (2 MB, 60+ fps, ≤5 ms) e chega à câmera virtual DirectShow que o OBS lê (itens 1002–1022); L8 — o host fala 13 verbos NvAR e zero leituras, 9 parâmetros no setup (6 fatais, 3 log-and-continue), 3 buffers de saída registados e nunca lidos (itens 1023–1040, C316–C319); listagem da R44 §6 — 25 perguntas resolvidas + 20 estreitadas, enumeração MediaFoundation (C328), presets 1–4 todos 30 fps, censo RTTI do .node reproduzido exactamente, contrato exit-code do utilitário OTA mapeado dos dois lados, NVI2.dll no payload (itens 1041–1088, C320–C328); olhos — preview de media morreu no Core (`0xd7770` devolve sempre `0xffffdc70`), "offset do olhar" é do Vignette (C319), interior do efeito continua DESCONHECIDO após 5 ângulos (itens 1089–1100); checklist 70 entradas novas [ ] + 6 por referência (md5 `1d68a3d7…`). Correções C315–C328 (C315: o SHA256 real do `app.asar` é `24d74cb0…`). Itens 1002–1100 (56 por inteiro, 43 parciais). Nova seção §10.64. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4 e #8 estreitados; #6 estreitado na fronteira.
- 2026-12-07 (quadragésima sexta rodada): toggle mapeado dos dois lados (`.node` `0x51ca0` → chave 8 tipo 1 → `SetUint32(8, enabled)`; Core `0x60650` força lookaway a 1; `SetObject` caso 8 nunca enviado — R40-AU refutada); 15 kernels NvCV classificados (0 cópias, 2 conversões, 2 alfas, 2 blends, 9 composições); escritor do ring buffer `0xd7900` (anel de 1 slot); grafo com duas filas, atraso de 1 quadro no PIP estrutural, ordem dos nós por quadro; chave 65 existe (negativo da R45 refutado); ramo VFX só desmonta (`0xffffe2b1`); handler 0x55 = efeitos não suportados (tabela de 2 entradas); `nvARPose.dll` NÃO está no payload (3 vias); checklist 74 entradas novas [ ] + 3 por referência (md5 `26c84e68…`). Correções C329–C352 (C341 revoga a C324; C350 refuta o negativo da R45 sobre a chave 65). Itens 1101–1168 (38 por inteiro, 30 parciais). Nova seção §10.65. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira.
- 2026-12-07 (quadragésima sétima rodada): KE-1a resolvido como negativo (nenhum dos 4 kernels só-registados tem chamador); (63) extracção exacta do media-type e (12) ambiguidade de `+0x1c8` decidida; escritor de `nó+0x18` é o Setup de cada efeito; escritor de `handle+0x1a8` é o worker `0x1286a0` (NvCVImage* do quadro); chave `+0x1c` da árvore é a posição sequencial; (92) HRESULT da fase `exe` sem `onError` é `0xe0e00000` (85–90%); (8)/60 é `('WarmLaunch', warmBootUpTimeInMS, 'ms')`; (83)/(72)/(93)/(94) resolvidas; D-L8-1 e D-L7-1 resolvidas; `0x159a0` é CopyFromSharedSurface; os "SHM" são ficheiros em %LOCALAPPDATA%; checklist 31 entradas novas [ ] + 1 por referência (md5 `63b14f7d…`). Correções C353–C388 (C386: SHM são ficheiros; C379: veredicto R46 Q1-6 revogado para a chave 60). Itens 1169–1224 (42 por inteiro, 14 parciais). Nova seção §10.66. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira.
- 2026-12-07 (quadragésima oitava rodada): KE-5 fechado a 100% (PTX LZ4 + matriz host BT.601, alfa no byte 3); Q2 (thunk `0x75b50` = call_js_cb da tsfn, 5.º qword = ponteiro da imagem, escritor dos arrays NÃO EXISTE); Q3 (tempo de vida do stream fechado — destruição EXISTE, C400 revoga a R47; `0x142390` = pós-processamento); Q4 (qualidade sem consumidor vivo, 5 funções `0x21fxxx` = conclusão-por-erro, mutexes mortos, janela de latência, desc48 com leitor); OLHOS (OL-13 a 100% — barreira pré-Run; `0x12a6b0` std::try_lock; `0x7ce0` negociação de formato; `0x16160` accessor do singleton); GRAFO (nome NAPI exacto `CoreCommApi`; objIds 24/46/61; retargets); OTA (campo +24 e 20/21 a 100%; cauda do InvokeApp; `0xffffe2b1` ainda DESCONHECIDO — SELECTOR ~60%); PERGUNTAS ((8)/74 esquema resolvido, (17) fórmula por PTX; (8)/81 nomes DESCONHECIDOS); RING (M3 = feedback VDC de 13 B; M1 = quadros; M4 = 2 listas de PIDs; flip = sinal de biHeight); checklist 33 entradas novas [ ] + 1 por referência (md5 `6fae9954…`). Correções C389–C435 (C400: R47 errou o VA de `NvAR_CudaStreamDestroy`). Itens 1225–1323 (74 por inteiro, 25 parciais). Nova seção §10.67. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira.

- 2026-12-07 (quadragésima nona rodada): par 64 bits FECHADO a 100% (RGBA64 metades trocadas, BGRA64 R|B com perda; `matRgb2Yuv` sem escritor); Q1 fábrica `0x1f16e0` = SourceReaderCallback (RTTI directa) + Telemetry identificada, nomes C++ S/T/O DESCONHECIDOS (0 `.pdb`); Q2 4.º qword `+0x18` = constante 4 (Bpp), captura "PNG" não é PNG; Q3 builder só 9 tipos, `0x125550` tem 3 chamadores, retarget/rebind/stream fechados, R = fps, nó 21 = PVSR; Q4 `qualityMode` = booleano do relight (98%), invocador das 5 funções provado AUSENTE, `0x136910` = inicializador do compositor; OLHOS `0x7ce0` = CheckMediaType, DecideBufferSize, stub CFG, Output Bridge = Boost.Interprocess, tabela de 15 PATHS, hash = chave da config; GRAFO FrameConfig a 95%, 8 NAPI extra, tabela NAPI deslocada de um, máscara {24, 38, 61}, T1 pelo dispatcher `0x5d000`; OTA ciclo App a ~90%, `this+0x2c` resolvido, 46 = "no RTX GPU", `0xffffe2b1` ainda DESCONHECIDO (SELECTOR ~55–60%); PERGUNTAS descodificador da config resolvido (SUB-par/XOR-ímpar, chave = hash OL-20), 1294/1296 DESCONHECIDOS; RING `0xc1a10` validador, triple-buffer, checksum = CRC-32, locks M4, slot 3 = SetFormat trocado; §0(f) harmonizado; checklist 68 entradas novas [ ] + 1 por referência (md5 `e3a1e592…`). Correções C436–C474 (C454: `0x7ce0` é CheckMediaType; C468: descodificador Core `0x19baa0`; C470: checksum Core `0x214500`). Itens 1324–1406 (69 por inteiro, 14 parciais). Nova seção §10.68. Contagem dos 8 DESCONHECIDOS inalterada: 3 resolvidos, 5 parciais, 0 desconhecidos. #2, #3, #4, #6 e #8 estreitados na fronteira.