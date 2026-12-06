# Inventário Bônus — NVIDIA Broadcast 2.3.0

**Data:** 2026-12-04
**Status:** varredura paralela à Rodada 33 (não é uma rodada; não edita o arquivo da Rodada 33)
**Escopo:** tudo que aparece junto com o programa e NÃO é o foco principal (olhos) — para nada ser descartado. Áreas: inventário do instalador, áudio/voz, efeitos de vídeo que não são os olhos, câmera/captura, telemetria/config, tecnologias.
**Fonte principal: o instalador baixado.** Nada instalado, nada rodado, nada baixado por OTA, nada extraído, nada copiado.
**Regras mantidas:** FOCO nos olhos continua; o resto é bônus e fica registrado aqui. Sem copiar modelo Maxine, sem burlar verificação de GPU, sem quebrar licença/proteção, sem sugerir RTX/NPU/hardware pago/cartão de crédito. "Checked, not guessed" — cada achado cita a evidência; o que não foi achado é DESCONHECIDO, com o que resolveria.

## 0. O que já estava documentado (para não refazer)

Os mestres já cobrem, com prova, quase tudo desta varredura. Conferido antes de começar (`MAPEAMENTO_COMPLETO.md`, `BROADCAST_ANALISE.md`, `PIPELINE_BROADCAST.md`, `PLANO_MESTRE.md`, rodadas 1–32):

- Instalador = auto-extrator 7-Zip SFX, 283 entradas, 733.905.263 bytes descompactados; extrai para `%temp%\NVIDIAMaxineClient` e roda `setup.exe`; 14 passos de instalação mapeados.
- Pesos do modelo NÃO estão no instalador (0 arquivos `.onnx`/`.trt`/`.engine`/`.pt`/`.weights`); chegam por OTA, manifesto `FeatureVersionList.txt` (232 bytes, 9 pacotes v0.8.0, incluindo `nvbcast_ar_gw_v0_8`).
- Efeitos no File Processor (`NvBroadcastBackendComm.node`): `bgEffect`, `bgFilePath`, `autoFrame`, `zoomPercent`, `faceTracking`, `relight`, `hdriFilePath`, `verticalFov`, `specularStrength`, `qualityMode`, `outputWidth`, `outputHeight`, `frameGen`, `multiplier`, `studioVoiceMicProfile`, `bnrStrength`, `recStrength` — `eyeContact` ausente da lista.
- Ordem do pipeline: denoise → olhar (GazeRedirection) → fundo → luz → blur (variações por função, ver mestres).
- Áudio: VAD com driver próprio (`BroadcastVoice.Driver`, divergência `.inf` 1.1.0.1 vs `.nvi` 1.0.1.42), 7 perfis Studio Voice no binário vs 4 no enum anunciado, thin client → servidor Maxine por UDP (Opus/SRTP), LivePortrait, MAI/S2S, Auth OAuth2.
- Câmera virtual: `NvVirtualCameraFilter_x64.dll` / `_x86.dll`, classes `RTXVirtualCamera` / `RTXVirtualCameraStream`, sem verificação de GPU.
- Telemetria: `NvTelemetry64.dll`, URL de config localizada `localized-config-api.gx.nvidia.com`, hosts file `127.0.0.1 maxine-plugin-extensions.nvidia.com`.
- Tecnologias: CUDA 12.8.1 + TensorRT 10.9.0.34 + Tensor Cores, OpenCV 4.10, Electron/Chromium, FFmpeg, libcrypto/libssl/libcurl, NvVFX, Media Foundation.
- Skill/MCP: pasta `skills/nvidia-broadcast/` com Skill + MCP, `NvBroadcastMCP.exe`, `NvBroadcastBackendComm.node`.

**Limite desta varredura:** o conteúdo interno (DLLs, `.asar`, Skill) NÃO foi reaberto aqui — isso exigiria extrair o payload ou usar o Craft Anything em modo Deep, e esta varredura foi feita em Clean Room. O que está em "já documentado" abaixo é, portanto, **confirmado por fonte (mestres) e, onde indicado, re-verificado por listagem nova** — não re-verificado binário a binário. A re-verificação profunda fica para as rodadas.

## 1. Inventário do instalador [EXE] — re-verificado com listagem nova

Fonte: `7z l` do instalador + `objdump -x` + `strings` + SHA256, 2026-12-04. Arquivo: `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`.

| Item | Valor verificado | Status |
|---|---|---|
| Tamanho | 198.199.864 bytes (190 MiB) | Confirmado |
| SHA256 | `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684` | Confirmado |
| Tipo | PE32 (GUI), Intel 80386, 32 bits, 4 seções | Confirmado |
| Entradas no 7z interno | **283 entradas = 265 arquivos + 18 diretórios** | **NOVO (correção): os mestres dizem "283 arquivos"; o correto é 283 entradas, 265 arquivos** |
| Total descompactado | 733.905.263 bytes (~700 MiB) | Confirmado |
| Payload 7z | offset 1.036.800, tamanho 197.152.712, headers 3.955, tail 3 | **NOVO (detalhe)** |
| Compressão | **LZMA2:26 / LZMA:20 / BCJ2, Solid +, 2 blocos** | **NOVO** |
| Launcher | **PE32 "NVIDIA Package Launcher", FileVersion 1.0.14.0, InternalName `PackageLauncher`, OriginalFilename `PackageLauncher.exe`, PrivateBuild Feb 07, 2024, Copyright © 2011-2024 NVIDIA Corporation** | **NOVO (nome do launcher; a versão 1.0.14 já aparecia sem o nome)** |
| Launcher — PDB | **`C:\dvs\p4\build\sw\dev\cm\pfw\dev_a\cm\SFX\Output\Win32\7zSfxMod.pdb`** (CodeView, 0x5d bytes) — confirma módulo **7zSfxMod**, build no Perforce da NVIDIA (`dvs\p4`) | **NOVO** |
| Launcher — PE | ImageBase 0x400000, entry point 0x46b529, linker 14.29 (VS2019), timestamp 2024-02-07 13:50:50, checksum 0x0bd0a5af, NX_COMPAT + TERMINAL_SERVICE_AWARE; seções `.text` 0x9ccdd, `.rdata` 0x2781e, `.data` 0x7c00, `.rsrc` 0x309b8 | **NOVO (detalhe)** |
| Launcher — imports | Só 9 DLLs do Windows: COMCTL32, SHLWAPI, KERNEL32, USER32, GDI32, ADVAPI32, SHELL32, ole32, OLEAUT32 — **nenhuma DLL NVIDIA/CUDA** no launcher | **NOVO (detalhe)** |
| Launcher — assinatura | Tabela de certificado 10.352 bytes, revisão 0x0200, tipo 2 (PKCS#7, Authenticode); certificados DigiCert nas strings | Confirmado (mestres já citavam Authenticode/DigiCert) |
| Launcher — strings | **0 ocorrências úteis de EyeContact, Gaze, Denoise, CUDA, Tensor, ONNX, OpenCV, Electron, Chromium, MediaPipe, Opus, SRTP, GreenScreen, SuperRes, Relight, AutoFrame, FaceTrack** (UTF-16: 787 linhas, só versão/certificado/registro `Software\NVIDIA Corporation\Logging`; ASCII: 2.438.047 linhas, quase tudo ruído do payload comprimido, inutilizável). Todo o conteúdo real vive no payload comprimido, não no launcher | **NOVO (negativo verificado)** |

### 1.1 Contagem por pasta (listagem nova)

| Pasta | Entradas | Observação |
|---|---|---|
| `NVI2/` | 129 | Instalador NVIDIA: telas, fontes, imagens, 31 idiomas |
| `NvMaxineClient/` | 126 | Cliente: `nv/`, `ui/`, `skills/` |
| `NvMaxineVAD/` | 8 | Driver de áudio virtual |
| `NvMaxineModels/` | 6 | Modelos (manifesto + OTA utility + OpenCV duplicado) |
| `NvMaxineVirtualCamera/` | 6 | Câmera virtual x64/x86 |
| `msvcrt/` | 5 | Runtime C++ Microsoft |
| Raiz | 3 | `EULA.txt`, `setup.cfg`, `setup.exe` |

### 1.2 Contagem por extensão (265 arquivos)

`.pak` 58, `.png` 56, `.strings` 31, `.forms` 28, `.dll` 27, `.md` 11, `.ttf` 8, `.txt` 6, `.exe` 6, `.nvi` 5, `.hdr` 5, `.bin` 4, `.json` 4, `.cfg` 2, `.sys` 2, e 1 de cada: `.db`, `.pdf`, `.yaml`, `.ps1`, `.sig`, `.dat`, `.html`, `.node`, `.asar`, `.cat`, `.inf`.

### 1.3 Maiores arquivos (tamanhos exatos, listagem nova)

| Arquivo | Bytes | Status |
|---|---|---|
| `NvMaxineClient/ui/NVIDIA Broadcast.exe` | 210.908.272 | Nome já documentado; **tamanho exato NOVO** |
| `NvMaxineClient/ui/resources/app.asar` | 109.414.492 | Confirmado |
| `NvMaxineClient/nv/opencv_world4100.dll` | 75.382.384 | Confirmado |
| `NvMaxineModels/opencv_world4100.dll` | 75.382.384 | Confirmado — **mesmo tamanho nas duas pastas (duplicado/compartilhado, como os mestres já diziam)** |
| `NvMaxineClient/ui/dxcompiler.dll` | 26.080.880 | **NOVO (não estava nos mestres)** — compilador de shaders DirectX, parte da pilha Electron/Chromium |
| `NvMaxineClient/ui/LICENSES.chromium.html` | 15.104.326 | **NOVO** — licenças de terceiros do Chromium |
| `msvcrt/vc_redist.x64.exe` | 15.074.240 | Confirmado (mestres: ~15 MB) — **tamanho exato NOVO** |
| `msvcrt/vc_redist.x86.exe` | 14.374.280 | Confirmado (mestres: ~14 MB) — **tamanho exato NOVO** |
| `NvMaxineClient/ui/icudtl.dat` | 10.467.680 | Confirmado |
| `NvMaxineClient/ui/libGLESv2.dll` | 8.410.736 | Confirmado |
| 5× `NvMaxineClient/nv/vkl_*.hdr` (`cool_01`, `cool_02`, `mid`, `warm_01`, `warm_02`) | 8.388.673 cada | Confirmado (relighting / luz virtual) |
| `NvMaxineClient/nv/NvTelemetry64.dll` | 8.169.072 | Confirmado |
| `NVI2/NVI2.dll` | 7.281.776 | Confirmado |
| `NvMaxineClient/nv/libcrypto-3-x64.dll` | 7.257.200 | Confirmado |
| `NvMaxineClient/ui/resources.pak` | 6.302.010 | Confirmado |
| `NvMaxineClient/ui/vk_swiftshader.dll` | 5.650.544 | Confirmado |
| `NvMaxineClient/ui/d3dcompiler_47.dll` | 4.741.232 | Confirmado |
| `NvMaxineClient/nv/NvBroadcastCore.dll` | 3.209.328 | Confirmado |
| `NvMaxineModels/NvBroadcastInstallerOTAUtility.exe` | 2.481.264 | Confirmado |
| `NvMaxineClient/THIRD_PARTY_LICENSES.md` | 2.224.782 | Confirmado |
| `NvMaxineClient/ui/ffmpeg.dll` | 1.646.704 | Confirmado |

### 1.4 Itens pequenos que não estavam nos mestres

| Arquivo | Bytes | O que é (só pelo nome/tamanho) |
|---|---|---|
| `NvMaxineClient/EULA.pdf` | 92.187 | **NOVO** — EULA em PDF, além do `EULA.txt` (16.703, que aparece 2 vezes: raiz + `NvMaxineClient/`) |
| 8× `NVI2/NVIDIASans_*.ttf` (`Bd`, `BdIt`, `It`, `Lt`, `LtIt`, `Md`, `MdIt`, `Rg`) | ~169–175 KB cada | **NOVO** — fontes do instalador NVI2 |
| `NvMaxineClient/buildinfo.txt` | 11 | Nome já documentado; **tamanho exato NOVO** (11 bytes — só um marcador/versão curta) |
| `NvMaxineClient/nv/common_config.bin` | 452 | Nome já documentado; tamanho exato registrado aqui |
| `NvMaxineClient/nv/global_config.bin` | 24.576 | Nome já documentado; tamanho exato registrado aqui |
| `NvMaxineClient/nv/super_config_helper.json` | 35.065 | Nome já documentado; tamanho exato registrado aqui |
| `NvMaxineClient/nv/telemetry_config.json` | 463 | Nome já documentado; tamanho exato registrado aqui |

### 1.5 Localização / idiomas (contagens novas)

- **58 arquivos `.pak` no total:** 55 de locale em `NvMaxineClient/ui/locales/` (inclui `pt-BR.pak`, 636.891 bytes) + `resources.pak` + `chrome_100_percent.pak` + `chrome_200_percent.pak`. Os mestres citavam os locales sem contar.
- **NVI2 em 31 idiomas:** 31 arquivos `.ui.strings` + 28 `.ui.forms`, LCIDs `0000` (neutro) + `0401, 0404, 0405, 0406, 0407, 0408, 0409, 040a, 040b, 040c, 040d, 040e, 0410, 0411, 0412, 0413, 0414, 0415, 0416, 0419, 041b, 041d, 041e, 041f, 0422, 0424, 0804, 0809, 080a, 0816`.
- **Nenhum arquivo de modelo:** 0 arquivos `.onnx`/`.trt`/`.engine`/`.pt`/`.weights` entre os 265. Os 4 `.bin` são só: `common_config.bin`, `global_config.bin` (configs) e `snapshot_blob.bin` (403.834) + `v8_context_snapshot.bin` (776.865) (snapshots V8 do Electron).

## 2. Áudio / voz [DOC] — já documentado, re-verificado por listagem

| Item | Evidência nesta varredura | Status |
|---|---|---|
| Pasta `NvMaxineVAD/` — 7 arquivos | `nvmaxinevad.nvi` (9.757), `nvrtxvad.cat` (11.767), `nvrtxvad.inf` (8.489), `nvrtxaudcap32v.dll` (156.272), `nvrtxaudcap64v.dll` (179.312), `nvrtxvad32v.sys` (54.504), `nvrtxvad64v.sys` (62.696) | Confirmado — driver de áudio virtual 32 + 64 bits |
| Divergência de versão VAD | Já documentada nos mestres (`.inf` 1.1.0.1 vs `.nvi` 1.0.1.42) | Já documentado, não re-verificado aqui (conteúdo não lido nesta varredura) |
| Denoiser / remoção de ruído, Studio Voice | Classes `NvMaxineDenoising` e perfis Studio Voice (7 no binário vs 4 no enum) já documentados nos mestres; parâmetros `studioVoiceMicProfile`, `bnrStrength`, `recStrength` na lista do File Processor | Já documentado |
| Resampler de áudio | Citado nos mestres (campo de função / resampler) | Já documentado |
| Thin client de áudio (Opus/SRTP) | Já documentado nos mestres | Já documentado |
| Strings "VAD" no launcher | 6 ocorrências ASCII são ruído do payload comprimido (sequências aleatórias de 3 letras); 1 ocorrência UTF-16 é só parte de outra string — **nenhuma evidência de VAD no launcher** | **NOVO (negativo verificado)** |

**DESCONHECIDO (áudio):** parâmetros internos do denoiser (limiares, modelo), latência de áudio no PC do Tonny, e o que exatamente muda entre os 7 perfis Studio Voice. O que resolveria: inspeção do `NvBroadcastCore.dll` / OTA (não fazer sem decisão) ou teste com RTX (fora do escopo).

## 3. Efeitos de vídeo que não são os olhos [DOC] — já documentado

| Efeito | O que os mestres já provaram | Status |
|---|---|---|
| Fundo virtual / GreenScreen (AIGS) | Classe `NvMaxineAIGS`, parâmetro `"Mode"` (byte `+0x1d8`), ModelDir = preset, CudaGraph desligado; `sample-background.png` (690.863) no pacote | Já documentado; semântica do "Mode" é pendência P4 da Rodada 32/33 |
| Blur | Par `13cc50`/`13ca80` resolvido na Rodada 32 (força float 0–1, sentinela −1,0 → padrão 0,5, raio = força×14+1) | Já documentado |
| Auto-framing / enquadramento | `autoFrame`, `zoomPercent`, `faceTracking` na lista do File Processor; FaceTrack antes do gaze em parte do pipeline | Já documentado |
| Luz / relighting | Classe `NvMaxineStudioRelighting`, 5 arquivos `.hdr` `vkl_*` (8.388.673 cada), `specularStrength`, `hdriFilePath`; "specular" é do relighting, não do olho | Já documentado |
| SuperResolution | Classe `NvMaxineSuperResolution`, vtable `0x180247a78`, slots 1/2/6 descompilados na Rodada 32, nível de qualidade em `+0x188` | Já documentado |
| Frame Generation | Classe `NvMaxineFrameGeneration`, `frameGen`, `multiplier` | Já documentado |
| Vignette, Upscaler, Resize, Transfer | Classes `NvMaxineVignette`, `NvMaxineUpscaler`, `NvMaxineResize`, `NvMaxineTransfer` no OTA utility | Já documentado |

**Bônus novo aqui:** os tamanhos exatos dos 5 `.hdr` e do `sample-background.png` / `maxine-camera-output-unavailable.png` (1.554.279) estão na §1.3/§1.4.

## 4. Câmera / captura / câmera virtual / Media Foundation / streaming [DOC]

| Item | Evidência | Status |
|---|---|---|
| Câmera virtual | `NvMaxineVirtualCamera/x64/NvVirtualCameraFilter_x64.dll` (563.312), `x86/NvVirtualCameraFilter_x86.dll` (449.136), `NvMaxineVirtualCamera.nvi` (10.760); classes `RTXVirtualCamera` / `RTXVirtualCameraStream`; sem verificação de GPU | Confirmado |
| Media Foundation | IID `{279A808D...}` = `IID_IMFMediaSource` (Rodada 32), GUID `{6C990D33...}` = `MF_PD_DURATION`; `MF_MT_MAJOR_TYPE`/`MF_MT_SUBTYPE` no DLL | Já documentado |
| Streaming / thin client | Servidor Maxine por UDP (Opus/SRTP), LivePortrait, MAI/S2S, Auth OAuth2; `NvBroadcastMCP.exe` (828.016) ponte stdio → HTTP do gateway | Já documentado |
| File Processor | Efeitos listados na §0; extensão de saída derivada da entrada; efeitos de speaker rejeitados | Já documentado |
| Configs de câmera | `common_config.bin` (452), `global_config.bin` (24.576), `super_config_helper.json` (35.065) — nomes e tamanhos registrados na §1.4 | Conteúdo **DESCONHECIDO** nesta varredura (não lido; mestres citam os nomes) — o que resolveria: ler os arquivos de uma cópia extraída, em rodada futura |

## 5. Tecnologias / bibliotecas / SDKs visíveis [DOC]

Só o que é verificável no binário ou em docs públicas. **Nesta varredura, re-verificado só por nome/tamanho na listagem; os detalhes internos vêm dos mestres.**

| Tecnologia | Evidência | Status |
|---|---|---|
| NvVFX / Maxine AR SDK | `NvBroadcastCore.dll`, classes `NvMaxine*`, `NvAFX_*`, parâmetros `NvAR_Parameter_*` | Já documentado |
| CUDA + TensorRT | CUDA 716× / TensorRT 3× nas strings do Core; CUDA 12.8.1, TensorRT 10.9.0.34 (mestres) — **0 ocorrências no launcher** (ver §1) | Já documentado (Core, não launcher) |
| OpenCV 4.10 | `opencv_world4100.dll` 75.382.384 em 2 pastas; só 11 funções usadas (`imread`, `flip`, …) segundo os mestres | Já documentado |
| Electron / Chromium | `app.asar` 109.414.492, `ffmpeg.dll`, `dxcompiler.dll` (**novo**, §1.3), `LICENSES.chromium.html` (**novo**, §1.3), `libGLESv2.dll`, `libEGL.dll`, `vk_swiftshader.dll`, `d3dcompiler_47.dll`, `dxil.dll`, `icudtl.dat`, 58 `.pak`, snapshots V8 | Já documentado, com 2 itens novos |
| FFmpeg | `ui/ffmpeg.dll` 1.646.704 | Já documentado |
| OpenSSL / cURL | `libcrypto-3-x64.dll` 7.257.200, `libssl-3-x64.dll` 1.321.584, `libcurl.dll` 724.080 | Já documentado |
| Media Foundation / Direct3D | Imports do Core (mf, d3d11, etc., segundo os mestres) | Já documentado |
| MediaPipe / ONNX | **0 ocorrências** — nem no instalador (0 arquivos `.onnx`), nem nas strings do launcher; o nosso projeto usa MediaPipe + ONNX, o Broadcast não | Confirmado (negativo) |
| SQLite 3 | Estático na UI, segundo os mestres | Já documentado |
| MCP (Model Context Protocol) | `NvBroadcastMCP.exe`, Skill com `mcp-tool-contract.md`, `skill-card.md`, `skill.oms.sig`, `launch_broadcast.ps1` (997 bytes), `BENCHMARK.md`, `evals/evals.json` | Já documentado |

## 6. Telemetria / config / hosts / OTA (só strings e nomes — nada contactado)

| Item | Evidência | Status |
|---|---|---|
| Telemetria | `NvTelemetry64.dll` 8.169.072, `telemetry_config.json` 463 bytes | Já documentado |
| Hosts file | `127.0.0.1 maxine-plugin-extensions.nvidia.com` escrito pelo instalador (mestres, `SetDNSEntryInHostFile`) | Já documentado |
| OTA | `ota.nvidia.com` (metadados), `ota-downloads.nvidia.com` (downloads), NGC/NIM `nvcr.io/nim/nvidia/maxine-eye-contact:1.5.1` (mestres) — **nenhuma URL nvidia.com nas strings do launcher** | Já documentado; **nada foi contactado nem baixado nesta varredura** |
| Skill / MCP / gateway | URLs `activation.gfe.nvidia.com` (destino "maxine") e config localizada (mestres) | Já documentado |
| EULA / licenças | `EULA.txt` 16.703 (×2), `EULA.pdf` 92.187 (**novo**), `THIRD_PARTY_LICENSES.md` 2.224.782, `ThirdPartyLicenses.txt` 82.727, `LICENSES.chromium.html` 15.104.326 (**novo**), `LICENSE.electron.txt` | Confirmado, com 2 itens novos |

## 7. Resumo — novo / confirmado / desconhecido

| # | Achado | Tipo |
|---|---|---|
| B1 | Launcher é o 7z SFX module: PDB `.../7zSfxMod.pdb` | NOVO |
| B2 | Compressão LZMA2:26 / LZMA:20 / BCJ2, Solid+, 2 blocos, payload offset 1.036.800 | NOVO |
| B3 | `dxcompiler.dll` 26.080.880 na UI | NOVO |
| B4 | `LICENSES.chromium.html` 15.104.326 | NOVO |
| B5 | `EULA.pdf` 92.187 | NOVO |
| B6 | Fontes `NVIDIASans_*` (8 .ttf) no NVI2 | NOVO |
| B7 | 283 entradas = 265 arquivos + 18 diretórios (correção aos mestres) | NOVO (correção) |
| B8 | Launcher PE: só 9 DLLs do Windows, entry 0x46b529, checksum 0x0bd0a5af, seções, CodeView, cert PKCS#7 10.352 bytes | NOVO (detalhe) |
| B9 | Launcher sem nenhuma string útil de EyeContact/Gaze/Denoise/CUDA/Tensor/ONNX/OpenCV/Electron/Chromium/MediaPipe/Opus/SRTP | NOVO (negativo) |
| B10 | Contagens: 58 `.pak` (55 locales + 3), NVI2 em 31 idiomas (31 `.ui.strings` / 28 `.ui.forms`) | NOVO (contagem) |
| B11 | Tamanhos exatos: `NVIDIA Broadcast.exe` 210.908.272, `vc_redist` 15.074.240 / 14.374.280, `buildinfo.txt` 11 bytes, configs (§1.4) | NOVO (detalhe) |
| C1–C20 | Todo o resto das §§1–6: inventário, áudio/VAD, efeitos, câmera virtual, MF, streaming, telemetria, tecnologias | CONFIRMADO (já documentado nos mestres; re-verificado por listagem nova onde indicado) |
| D1 | Tamanho dos pesos do modelo Eye Contact | DESCONHECIDO (mestres) |
| D2 | URL exata de download dos modelos por OTA | DESCONHECIDO (mestres) |
| D3 | Arquitetura exata da rede Maxine (camadas, tamanhos) | DESCONHECIDO (mestres — dentro do modelo por OTA) |
| D4 | Como a Maxine normaliza exatamente pela pose | DESCONHECIDO (mestres) |
| D5 | Conteúdo de `common_config.bin`, `global_config.bin`, `super_config_helper.json`, `telemetry_config.json` | DESCONHECIDO nesta varredura (nomes/tamanhos só) |
| D6 | Parâmetros internos do denoiser / diferenças entre os 7 perfis Studio Voice | DESCONHECIDO (mestres) |
| D7 | Latência real no PC do Tonny (Xeon E5-2630 v3, RX 580, 16 GB) | DESCONHECIDO — só o teste no Windows dele resolve |

**Contagem desta varredura: 11 novos (B1–B11), ~20 confirmados, 7 desconhecidos (D1–D7, todos já conhecidos dos mestres).**

## 8. O que investigar a seguir (não trava nada — quebra-cabeça)

1. **Conteúdo dos configs (§1.4 / D5):** ler `common_config.bin`, `global_config.bin`, `super_config_helper.json` e `telemetry_config.json` de uma cópia extraída — em rodada futura, com as ferramentas da rodada (não nesta varredura, que não extraiu nada).
2. **Corrigir os mestres (B7):** trocar "283 arquivos" por "283 entradas (265 arquivos + 18 diretórios)" em `MAPEAMENTO_COMPLETO.md` / `BROADCAST_ANALISE.md` — correção pequena, na próxima rodada que tocar nesses arquivos.
3. **Incorporar B1–B6, B8–B11 nos mestres:** PDB do SFX, compressão LZMA2/BCJ2, `dxcompiler.dll`, `LICENSES.chromium.html`, `EULA.pdf`, fontes NVIDIASans, contagens de locales/idiomas e tamanhos exatos — na próxima atualização dos mestres.
4. **Craft Anything em Clean Room não abre o alvo:** `core-archive-show` e `core-target-open` recusam sem Deep mode (`feature_missing`). Nesta varredura usei `7z l` + `objdump` + `strings` (o mesmo método dos mestres). Se um dia quiserem o Craft para inventariar o `.asar` / Skill, é preciso decidir explicitamente o modo Deep — não feito aqui.
5. **Nada desta varredura muda o foco:** os olhos continuam o objetivo; o resto fica guardado aqui como bônus, para usar quando fizer sentido no nosso sistema em CPU.

## 9. Arquivos e evidências

- Este inventário: `inspecao-broadcast/INVENTARIO_BONUS.md` (no clone local `~/workspace/repos/Nvidia_Broadcast_XingLing/`, **não subido ao GitHub**).
- Fonte: `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe` (SHA256 conferido, §1).
- Evidências de trabalho (neste servidor, não no repo): `/tmp/bonus/7z_list.txt` (listagem completa do 7z, 283 entradas), `/tmp/bonus/pe_headers.txt` (`objdump -x`), `/tmp/bonus/strings_ascii.txt` (2.438.047 linhas — quase tudo ruído do payload comprimido), `/tmp/bonus/strings_utf16.txt` (787 linhas).
- Ferramentas testadas: `7z l` FUNCIONOU (inventário completo por nome/tamanho); `objdump -x/-h/-s` FUNCIONOU (PE, seções, imports, Debug/CodeView); `strings` FUNCIONOU EM PARTE (UTF-16 útil, ASCII inutilizável por ser payload comprimido); `craft-anything-cli core-archive-show` / `core-target-open` RECUSARAM em Clean Room (`feature_missing` — exigem Deep mode, não usado); `craft-anything-cli capabilities` FUNCIONOU (323 ferramentas, modo clean-room, só `objdump` disponível como engine).

## 10. Atualização da Rodada 38 (2026-12-04)

- **Inventário fino avançado (G22, PARCIAL):** 17 módulos novos extraídos do instalador para `~/workspace/nvidia-broadcast/rodada38/modules/` (NVI2 ×4, `opencv_world4100.dll`, `libcrypto`/`libssl`, VAD x86, filtro da câmera virtual x86, `MSVCRTExt.dll`, 7 DLLs Electron em `ui/`) e varridos por qword/dword para o thunk `0x21b5d0` — zero referências (item 176 da Rodada 38). O bundle do renderer (`build/static/js/main.9a096b52.js`, 6.632.460 B) foi extraído do `app.asar` e varrido — zero `lookAway` (item 165). O inventário completo por arquivo (tabela arquivo → tamanho → papel) continua aberto (alvo da Rodada 39, ver `ROTEIRO_FALTA.md` §6).
- **Telemetria (G19, PARCIAL):** os payloads `SendPerfEvent` avançaram — chave 74 nomeada (`stopAudioDump`/`stopLocalAudioDump`), chave 60 com papéis caracterizados, chave 81 com origens e enum de estado 1–6 (item 182 da Rodada 38). Os nomes literais continuam DESCONHECIDOS (alvo R39-7).
- **Custom actions (B-novo, item 179 da Rodada 38):** `MaxineThinClientExt.dll` (1.249.392 B, 32-bit, PDB `C:\b\6\s\Win_Clnt\MaxineThinClientSetup\Release\MaxineThinClientExt.pdb`) — `SetInstallDirPermissions` aplica SDDL `D:(A;CI;GA;;;WD)` ao directório de instalação; `RunTimeConfig` é só config; o DLL não tem import `CopyFile` — nenhuma custom action copia ficheiros fora do `.nvi`.
- **Nada desta actualização muda o foco:** os olhos continuam o objetivo; o resto fica guardado aqui como bônus.


## 11. Atualização da Rodada 39 (2026-12-04/05)

- **Exportações do Core (item 224 da Rodada 39):** o DLL `NvBroadcastCore.dll` tem **38 exports** (`NumberOfFunctions = 38`, `NumberOfNames = 38` no cabeçalho do directório de exportações do PE, verificado directamente pelo coordenador) — não 26 como a Parte B contou por engano (C74). Além da família `NVMXNCLT_*` (10 na janela 0x9600–0x9ab0), exporta `NvOptimusEnablement` (RVA `0x2ad6e4`, em `.data` — o DWORD de enablement Optimus, exportado como dados), `NvOptimusEnablementCuda` e `NVMXNCLT_FreeMemory` (nome mangled C++).
- **PTX no fatbin (item 227):** o `.nv_fatb` (secção VA `0x2ed000`, vsize `0x3f3e0`) contém PTX **8.7 / sm_52** (`.version 8.7`, `.target sm_52`, `.address_size 64`) — compilado para Maxwell, coerente com o alvo de GPU modesta do Broadcast 2.3.0. Os `.entry` dos kernels de composite não estão em texto simples (só cubins ELF); sem `cuobjdump`/`nvdisasm` neste servidor.
- **Allowlist de extensões no `main.js` (item 235):** o processo principal (ofuscado, `rodada35/main.js`) também tem a allowlist de extensões (`['mp4', …]`) com `Response status 0x194` (404) se o ficheiro não existe e `0x1f4` (500) em erro de carregamento — confirma a allowlist em duas camadas (main + renderer).
- **Nada desta actualização muda o foco:** os olhos continuam o objetivo; o resto fica guardado aqui como bônus.
