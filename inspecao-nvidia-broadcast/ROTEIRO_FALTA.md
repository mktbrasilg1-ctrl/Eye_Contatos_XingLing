# Roteiro do que falta — NVIDIA Broadcast 2.3.0, de cabo a rabo

**Data:** 2026-12-04
**Estado:** roteiro de lacunas, lido dos mestres e da Rodada 32. Não é um relatório de rodada — não resolve nada por si só; diz o que falta, em que ordem, e como fechar.
**Fonte principal:** o executável. Internet só como complemento.
**Regras mantidas:** foco nos olhos ao vivo, na CPU do Tonny; o resto é bônus e também é registrado, nunca descartado. Sem instalar/rodar, sem copiar o modelo Maxine, sem burlar a verificação de GPU, sem baixar nada por OTA, sem gastar nada. "Checked, not guessed" — o que não foi achado está marcado DESCONHECIDO, com o que resolveria.

## Fontes consultadas para este roteiro

- `inspecao-broadcast/PLANO_MESTRE.md` — §§1–12, §§7.1–7.33 (a cópia em `inspecao-broadcast/` para na Rodada 31; ver §0.1)
- `projeto-contato-visual/PLANO_MESTRE.md` — §§7.3 (prioridades v0.4, itens 1–81), §7.34 (Rodada 32), §8 (teste com vídeos), §10 (só o teste real prova)
- `inspecao-broadcast/BROADCAST_ANALISE.md` — §§1–10.50 (a cópia em `inspecao-broadcast/` para na Rodada 31)
- `projeto-contato-visual/BROADCAST_ANALISE.md` — §10.51 (Rodada 32)
- `inspecao-broadcast/MAPEAMENTO_COMPLETO.md` — §§1–4.33 (a cópia em `inspecao-broadcast/` para na Rodada 31)
- `projeto-contato-visual/MAPEAMENTO_COMPLETO.md` — §4.34 (Rodada 32)
- `inspecao-broadcast/PIPELINE_BROADCAST.md` — pipeline de 10 passos (F1–F10)
- `inspecao-broadcast/INSPECAO_BROADCAST_RODADA32.md` — §4 (desconhecidos após a 32), §5 (o que falta para a 33), §6 (arquivos/evidências)
- `inspecao-broadcast/README.md` — contagem dos 8 desconhecidos e regras

## 0. Como usar este roteiro

- Cada rodada nova começa lendo a §3 deste arquivo (a sua rodada) e a §5 da rodada anterior. Não reler os 32 relatórios.
- Um item só sai da lista de lacunas com evidência citada (arquivo, endereço, string, saída de ferramenta). Sem evidência, continua DESCONHECIDO.
- Pendência não trava rodada nem upload (regra do Tonny, 2026-12-04 17:58): registra-se a parte achada e onde voltar.
- A Rodada 33 já está em andamento em paralelo a este roteiro — as lacunas P1–P5 dela estão marcadas "EM ANDAMENTO (33)" na §2 e NÃO entram nas Rodadas 34–40, salvo o que sobrar dela.

### 0.1 Divergência encontrada na leitura — as duas cópias dos mestres não estão iguais

- As cópias em `inspecao-broadcast/` param na **Rodada 31**: `PLANO_MESTRE.md` termina na §7.33, `BROADCAST_ANALISE.md` na §10.50, `MAPEAMENTO_COMPLETO.md` na §4.33.
- As cópias em `projeto-contato-visual/` já têm a **Rodada 32**: `PLANO_MESTRE.md` §7.34, `BROADCAST_ANALISE.md` §10.51, `MAPEAMENTO_COMPLETO.md` §4.34 (e §7.3 com os itens v0.4 79–81).
- A Rodada 32 §6 diz que os mestres foram atualizados — foi verdade só para as cópias de `projeto-contato-visual/`. **Lacuna de processo (G17 na §2):** sincronizar as duas cópias na Rodada 34, antes de qualquer rodada nova escrever nos mestres, e decidir qual cópia é a canónica. Até lá, a cópia de `projeto-contato-visual/` é a mais atual.

## 1. O que já está entendido — por área

| Área | O que está entendido (com fonte) | Onde está |
|---|---|---|
| Olhos / GazeWarp — identidade | Efeito interno `GazeRedirection`, classe `NvMaxineGazeWarp`; é um warp por dentro. Setup `FUN_1801672a0` (ModelDir primeiro, `UseCudaGraph=0`, `OutputHeadTranslation`); Run por quadro descompilado (checa handle/origem/destino, seta src/dst + largura/altura, mutex 5.000 ms, só recarrega quando a sensibilidade muda). | PLANO_MESTRE §7.5, §7.17; MAPEAMENTO §4.5, §4.17; PIPELINE_BROADCAST §§1–10 |
| Olhos — parâmetros | `EyeSizeSensitivity` 2–6 (padrão 3; AR SDK diz 2–5, NIM diz 2–6 — divergência registrada); `DetectClosure` padrão On no AR SDK, 0 no NIM; limiares olhar 20°/30°, cabeça pitch 15°/25°, yaw 25°/30°; transição linear Low→High; `BatchSize` máx. 1; landmarks 68 ou 126; `EnableLookAway`, `UseCudaGraph`. | PIPELINE_BROADCAST (F3, F4, F5); MAPEAMENTO §5 itens 2, 14–16 |
| Olhos — pipeline 10 passos | Captura → detecção (1 rosto, o maior, depois rastreado) → landmarks 2D + confiança → pose 6DOF → normalização pela pose → recorte único 256×64 (dois olhos) → rede encoder-decoder desembaraçada que regenera o patch → controles (cone ~20°, queda suave, piscada/oclusão, look away, filtro temporal) → blending inverso → câmera virtual. Latência < 5 ms com TensorRT (fonte pública). | PIPELINE_BROADCAST §1 |
| Olhos — o que o nosso projeto já tem | v0.3.1: MediaPipe Face Landmarker + `warp.onnx` (fluxo + brilho) + modo Geometric; segura o rosto 0,25 s; aviso olho < 18 px; troca automática para Geometric se lento; testado em 7 vídeos (warp p90 72–76 ms, Geometric 3–10 ms neste servidor). Não testado ao vivo no Windows com webcam real. | PLANO_MESTRE §§4, 8, 10 |
| Blur | Par getter/setter `13cc50`/`13ca80` (slots 3/4): `registro+4` = força float 0–1, sentinela −1,0 → padrão 0,5, clamp; `nó+0x130` = força×14+1 (raio), `nó+0x134` = força, `nó+0x10 = 0`. Itens 49. Blur separável em 2 direções (`171f60`, rodada 29). | Rodada 32 §3.1, itens 49; PLANO §7.32 |
| SuperResolution / VSR | Slots 1/2 (`16e930`/`16ee30`): criar `"VideoSuperRes"`, configurar (stream → CudaStream → Load). Slot 6 (`16f5e0`): caminho sujo, `+0x188` = nível de qualidade do VSR, guardas −12 e "Must set source and destination buffers", `11e220` = Run. Itens 50–52. | Rodada 32 §§3.2–3.3, itens 50–52 |
| AIGS / GreenScreen | Vtable `0x180247408`; slots 3/4 (`13cc40`/`13ca70`): byte `registro+1` ↔ `nó+0x1d8` = parâmetro `"Mode"`. Slot 2 (`158620`) por inteiro: criar → ModelDir (preset) → Mode → CudaGraph 0 → stream → Load → estado de saída realocado. Slot 11 (`13cb00`): `nó+0x188` = ponteiro da imagem em cache; `+0x50` = Src, `+0x58` = Dst. Itens 53, 57, 58. | Rodada 32 §§3.8–3.9, itens 53, 57, 58 |
| Nó / grafo / pipeline | Ordem de execução por quadro: resize → face track → green screen/denoise → gaze → relight → blur (rodada 4); fiação fixa por tabela id→nome (Denoising → Transfer → GazeRedirection → FACE_TRACK → Relighting → GreenScreen → Blur; olhos = id 8; rodada 22/24); reconcile com 3 modos (fresh/incremental/retarget) e `NodeGraphRetention`; fila ring buffer; frame-gen (`153020`/`151410`, alimentador `12d360`); compositor singleton `0x1802c4620`, destruído na saída via `atexit`; `115280`/`115130` = destruidor/destrutor da sessão. | PLANO §§7.6–7.33; MAPEAMENTO §§4.6–4.34 |
| Áudio / voz | Efeitos: `noise_removal`, `room_echo_removal`, `studio_voice` (7 nomes no binário: default, bright, colored, flat, full, thin, warm), `speaker_noise_removal`, `speaker_echo_removal`; driver virtual `NvMaxineVAD` (USB falso `VID_0956&PID_9001`, "RTX-Audio Point"); arquitetura thin client → servidor por UDP Opus/SRTP. | BROADCAST_ANALISE §10.16 |
| Fundo virtual | `background_blur` / `background_replace` / `background_remove`; feature OTA `nvbcast_vfx_gs_v0_8`; classes `NvMaxineBlur`, `NvMaxineTransfer`. | BROADCAST_ANALISE §10.15 |
| Enquadramento | `auto_frame` com `zoomPercent` e `faceTracking`; classes `NvMaxineFaceDetect`, `NvMaxineFaceTrack`; feature `nvbcast_ar_fd_v0_8`. Limites de zoom/suavização DESCONHECIDOS. | BROADCAST_ANALISE §10.17 |
| Luz virtual | `virtual_key_light`; 5 HDRIs no instalador (`vkl_cool_01/02`, `vkl_mid`, `vkl_warm_01/02`, 2048×1024, md5 registrados); parâmetros `selectedHDRIFile`, `specular_strength`, `vertical_fov`, etc. `specular` no Core é daqui, não do olho. | BROADCAST_ANALISE §10.18; MAPEAMENTO §3.1 |
| Captura / câmera virtual | Media Foundation (`MFPlat.dll`/`MFReadWrite.dll`) + Direct3D (`d3d11.dll`); `NvVirtualCameraFilter_x64.dll` (563.312 bytes); formato interno `NvCVImage`. | BROADCAST_ANALISE §§10.1, 10.9, 10.10 |
| Instalador / PE | 7-Zip SFX, 283 arquivos / ~700 MB descompactados, 0 `.onnx`/`.trt`/`.pt`; `NvBroadcastCore.dll` (3.209.328 bytes, `.nv_fatb` 259.072 bytes, CUDA 716×, TensorRT 3×, `onnx` 0×); exports `NVMXNCLT_*`, `NVAFXPLUGIN_*`, `NvCVImage`; imports `nvcuvid.dll`, `nvEncodeAPI64.dll`, `opencv_world4100.dll` (só 11 funções), `libcurl.dll`, MF, D3D11, PDH, bcrypt. | MAPEAMENTO §§2.2, 4.1–4.3; INSPECAO_BROADCAST_PROFUNDA.md |
| Trava RTX | Dupla: técnica (CUDA/TensorRT/Tensor Cores, sem modo CPU documentado) + intencional em 5 camadas (instalador `.nvi` com `NvBroadcastSupportedGPUCheck`/`NvBroadcastMinDrvCheck`, driver ≥ 572.61, limiar inteiro **57261**; `isTensorCoreGPU` via NvAPI, `architecture_id > 351` = Turing+; validação OTA por GPU; download condicionado; "No Nvidia RTX GPU found" em execução). `CheckConstraint` (`FUN_1000b520`): 6 constraints, falha 7. Hosts file: `127.0.0.1 maxine-plugin-extensions.nvidia.com`. | MAPEAMENTO §2; PLANO §§7.5–7.7 |
| Telemetria / OTA | Manifesto `FeatureVersionList.txt`: 9 pacotes v0.8.0 (incl. `nvbcast_ar_gw_v0_8`, o do Eye Contact); OTA utility com flags `--filepath/--getfeaturecount/--install/--offline/--uninstall/--retries`; telemetria `NvTelemetry64.dll` + `telemetry_config.json`; única URL nvidia.com no Core é de telemetria. | MAPEAMENTO §3; BROADCAST_ANALISE §§10.13, 10.20 |
| UI / Skill / MCP | Electron/React (`app.asar`, 17.860 arquivos, `main.js` ofuscado); Skill oficial com 15 docs lidos; gateway MCP com 12 ferramentas; Stream Deck, S2S, LivePortrait (configs lidas, comportamento em execução DESCONHECIDO). | BROADCAST_ANALISE §§10.11, 10.14, 10.21 |
| File Processor | Entradas `.mp4`/`.m4a`/`.mp3`/`.wav`, 1–32 efeitos, efeitos de speaker rejeitados; descritores lidos (`bgEffect`, `autoFrame`, `relight`, `frameGen`, `multiplier`, `bnrStrength`, `recStrength`, …). **`eyeContact` NÃO está na lista** (resolvido, item 7 dos 8). | BROADCAST_ANALISE §10.19; MAPEAMENTO §1 item 7 |
| Os 8 desconhecidos originais | **3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** 1 = código-fonte do Eye Contact não existe como aberto (negativo verificado). 5 = reflexo: sem tratamento dedicado no cliente/SDK (negativo documentado, 4ª rodada). 7 = Eye Contact ausente do File Processor 2.3.0 (negativo verificado). | MAPEAMENTO §1; README.md; Rodada 32 §4 |

**Nota sobre os itens 1–48:** a numeração corrida 1–58 existe nos relatórios (49–58 na Rodada 32), mas não há um índice consolidado dos itens 1–48 por rodada nos mestres — só os resumos por rodada em PLANO_MESTRE §§7.5–7.34 e BROADCAST_ANALISE §§10.22–10.51. Isso é uma lacuna de documentação (G18): a Rodada 34 deve montar o índice 1–58 antes de numerar novos itens, para não duplicar números.

## 2. O que ainda falta — lacunas em ordem de prioridade

Prioridade A = valor para os olhos ao vivo na CPU do Tonny. Prioridade B = valor para entender o programa inteiro. Uma lacuna pode ter as duas.

| # | Lacuna | O que se sabe | O que falta | Como fechar (ferramenta/técnica) | Rodada |
|---|---|---|---|---|---|
| G1 | P1 — quem escreve o `+0x58` (Dst) do AIGS (e, por extensão, o `+0x50`/`+0x58` de cada nó) | Não é o slot 2 (`158620`) nem o executor `1478c0`. Candidatos: frame-gen `153020`/`151410`, alimentador `12d360`, roteador `144d80`, `13c720`. | O escritor. | Ghidra / Craft Anything CLI: descompilar os candidatos e procurar a escrita em `+0x50`/`+0x58`; se nenhum escrever, varrer os callers do slot 6 (`159af0`/`168a60`/`16f5e0`). | **FECHADO (33, item 59)** |
| G2 | P2 — nomes (classe::método) das 4 chamadoras de 2º nível do `115280` (`24290`, `278c0`, `45ef0`, `33a40`) | Chamadoras de 1º nível conhecidas: `76d80`, `774e0` (destrutor do objeto dono da sessão), `7a790`, `7e120`. O Ghidra não criou função nos 4 inícios do `pdata`. | Os 4 nomes/papéis. | Ghidra `createFunction` nos 4 inícios do `pdata` + descompilar; se recusar, `objdump -d --start-address/--stop-address` e identificar pelo que chamam. | **PARCIAL (33–37)** — 3 de 4 nomes (`33a40`/`278c0`/`45f50` resolvidos); `24290` nome aberto; `45ef0` corrigido (C4) |
| G3 | P3 — tabela de 48 registros em `.rdata` (VA `0x1802867d5`) | 48 registros de 5 bytes (`0x2e` + RVA32); zero referências de 8 bytes; não é tabela CFG. Candidatos: thunks de destruidor de `std::shared_ptr`/deleters, ou ajuste de vtable de herança múltipla. | Identidade da tabela e quem referencia o início dela. | Busca por RVA32 `0x0002867d5` no arquivo inteiro e nos vizinhos (objdump/strings/Python); confrontar com o thunk ajustador `0x18021b4a0`. | **FECHADO (34, item 82)** — espúrio |
| G4 | P4 — semântica do "Mode" (0/1 = quê) do GreenScreen | Byte `+0x1d8` é o parâmetro `"Mode"`, passado por nome via `11e750`. Não é `EnableLookAway` nem força. | O que 0 e 1 significam no efeito. | Docs públicas do AR SDK (efeito GreenScreen tem modo de segmentação) como complemento; confrontar com o byte. | **FECHADO (33, item 64)** |
| G5 | P5 — nomes dos stubs lazy `11e750`/`11e390`/`11e220`/`11e2d0`/`11e170`/`11dce0`/`11e690`/`11dc30`/`11ded0` | Candidatos: `NvVFX_SetU32`/`SetF32`/`Run`/`SetCudaStream`/`Load`/`CreateEffect`/`SetString`/getter e liberador de estado. Prova por string já feita para `11e450` (`NvVFX_SetImage`) e `11e510` (`NvVFX_SetObject`, item 54). | Prova por string para cada um dos 9. | Ler a string de erro vizinha no DLL + confirmar por `GetProcAddress` no descompilado, como foi feito para `11e450`/`11e510`. | **FECHADO (33, itens 65–73)** |
| G6 | Parcial 2 — pesos do modelo: tamanho DESCONHECIDO | Pesos NÃO estão no instalador (0 `.onnx`/`.trt`/`.engine`/`.pt`/`.weights` em 283 arquivos). Chegam por OTA: pacote `nvbcast_ar_gw_v0_8`. Formato TensorRT, não ONNX. Oferecidos em parte via NGC/NIM (conta + chave obrigatórias). | Tamanho dos pesos; licença de uso no nosso caso. | **Não fechável a partir do executável.** Só com os pesos por OTA após RTX (não vamos fazer) ou documentação pública que não existe. Registrar como limite permanente, não como pendência de rodada. | — (limite) |
| G7 | Parcial 3 — arquitetura exata da rede | Análogo público mais próximo: STED-gaze (encoder/decoder DenseNet, entrada 128×128, gargalo 2×2, embeddings, perdas λR=200, λF=20, λPL=5, λEC=2, λD=2, GAN PatchGAN, dataset GazeCapture); predecessor FAZE. Código do STED retornou 404 em 2026-12-04. | Camadas, tamanhos, pesos da Maxine. | **Não fechável a partir do executável** — vive dentro do modelo OTA. O que dá para fazer: confirmar/desmentir cada número do STED contra o que o cliente mostra (ex.: recorte 256×64 já confirmado por fonte pública, não pelo binário). | **FECHADO (39, itens 229–230)** — números do STED verificados contra o artigo; refutado como números do Maxine (remendo único 256×64, ~4M imagens, 25% sintéticas) |
| G8 | Parcial 4 — normalização exata pela pose | Receita pública aplicável: Sugano/Zhang, matriz `M = S·R`, referência = ponto médio do olho, roll cancelado; ETH-XGaze (focal 960 px / 600 mm / 224×224); STED (focal 500 mm / 600 mm / 128×128). | Ponto de referência, escala, matriz, ordem e índices de landmark exatos da Maxine. | **Não fechável a partir do executável.** Fechável do nosso lado: experimento de normalização pela pose na v0.4 (PLANO §7.3 itens 3 e 13) medido nos vídeos, com botão de voltar. | 36 + v0.4 — **ABERTO** |
| G9 | Parcial 6 — número interno de oclusão | Controle é a flag `DetectClosure` (padrão On no AR SDK, 0 no NIM); cliente nunca ajusta. EAR t=0,2 é piscada, não oclusão. | Número interno (se existir) dentro do modelo. | **Não fechável a partir do executável.** Fechável do nosso lado: guarda de oclusão com dois sinais (PLANO §7.3 item 4) + referência 0,15 de confiança média (item 12), medidos nos vídeos. | **FECHADO (39, item 231)** — flag `DetectClosure` on/off (default On AR SDK / 0 NIM), nunca ajustado pelo Broadcast; sem limiar numérico no executável |
| G10 | Parcial 8 — latência/qualidade exatas no PC do Tonny | Mecanismo decodificado do binário: limiar = 110% do orçamento de quadro (36,67 ms a 30 fps), evento 25, cooldown 60 s (corrigido na 13ª; antes constava "> 120 s"). Nosso lado: warp p90 72–76 ms vs Geometric 3–10 ms neste servidor. | ms/quadro reais no Xeon E5-2630 v3; se fica natural ao vivo; se a OBS Virtual Camera aparece no Win10/11. | **Só o primeiro teste no PC do Tonny prova** (PLANO §§9–10: instalar.bat → verificar.bat → iniciar.bat, anotar ms, chamada de teste no Zoom/Teams/Meet). Nenhuma rodada de inspeção fecha isto. | Teste real (fora das rodadas) — **ABERTO** |
| G11 | Mapa completo de slots da vtable do GazeWarp | Conhecidos: slot 1 (criar), slot 2 (configurar, `168a60`?), slot 3 (`13cd00`, setter com clamp + flag `+0x1ac`), slot 6 (Run), slot 7 (clone do FaceTrack), slot 9 (?), slot 10 ("resolution-sensitive", só o GazeWarp retorna 1), slot 12 (?), slot 14 (fps, rodada 13). | Quais slots faltam, o que cada um faz, e a lista fechada da vtable. | Ghidra / Craft Anything: ler a vtable do GazeWarp por inteiro (como foi feito para Blur `0x180247520` e AIGS `0x180247408`) e descompilar cada slot ainda sem nome. | **FECHADO (35, item 102)** |
| G12 | FaceTrack / detecção: 68 ou 126 landmarks de fato? Recorte exato em pixels? | Cliente escolhe o número (parâmetro); `nvARPose.dll` carregado pelo loader; FaceTrack com divisor e sinal de parada (rodada 16). | Qual dos dois o Broadcast 2.3.0 usa de fato; posição/fórmula exata do recorte 256×64; modelo/detector exato. | Descompilar o loader do `nvARPose.dll` + o FaceTrack (rodada 15) e procurar o número de landmarks passado; confrontar com AR SDK. O modelo em si não está no instalador. | **FECHADO (35–36, itens 115, 124–128)** |
| G13 | Blending exato do patch de volta | Kernels CUDA de compositing embutidos na OTA utility; modos nomeados Multiply (2) e DarkenAlpha (7). | Fórmula exata de blending do patch corrigido de volta no quadro. | Descompilar os kernels/compositing (`compositeOverZeroGPU`/`compositeOverConstantGPU`, rodada 27) + confrontar com o blending do nosso projeto (máscara suave por olho). | **PARCIAL (39, itens 225–228)** — despacho de blending no host + semântica documentada; fórmula SASS por píxel DESCONHECIDA; âmbito corrigido (compositor de fundo) |
| G14 | 3 IDs NvAPI privados sem identificação | `0xad298d3f`, `0x33c7358c`, `0x593e8644` — não estão na tabela pública `NVIDIA/nvapi` (`nvapi_interface.h`, MIT); dxvk-nvapi também os registra como "Unknown function ID". 17 variantes de hash tentadas, 0 acertos (rodada 4). | O que cada um faz. | Busca por novas fontes públicas (tabela nvapi atualizada, dxvk-nvapi); procurar os call sites no binário e inferir pelo contexto. Baixa prioridade — não afetam os olhos. | **PARCIAL (39, itens 232–233)** — papel refinado (`0x19a0c0`, VAs corrigidos); nomes DESCONHECIDOS |
| G15 | `nvbcast_vfx_rl` fora do manifesto | Pacote "Studio lighting models" nos binários, ausente do manifesto de 9 pacotes. 3 hipóteses: download sob demanda ao ligar a luz virtual; embutido no pacote base `nvbcast`; manifesto antigo v0.8.0. Os 5 HDRIs já vêm no pacote base (reforça embutido/sob demanda). | Motivo exato. | **Só com RTX rodando** (ligar a luz virtual e ver qual pacote o utilitário OTA pede). Sem RTX, fica como hipótese registrada. | **ABERTO** — sem novidade na 39 (item 234); 3 hipóteses inalteradas |
| G16 | Conteúdo dos `.bin` cifrados | DESCONHECIDO por decisão (não quebrar proteção). | — | **Não investigar.** Regra absoluta. Manter como DESCONHECIDO por decisão, não como pendência. | — (nunca) |
| G17 | Divergência das cópias dos mestres | Ver §0.1: `inspecao-broadcast/` para na 31, `projeto-contato-visual/` tem a 32. | Sincronização + decisão de cópia canónica. | Comparar as 6 cópias (3 arquivos × 2 pastas), copiar as §§7.34/10.51/4.34 para `inspecao-broadcast/`, registrar a decisão no PLANO_MESTRE. | **FECHADO (34)** |
| G18 | Índice dos itens resolvidos 1–48 | Itens 49–58 documentados na Rodada 32; 1–48 espalhados nos relatórios das rodadas 1–31 sem índice. | Índice 1–58 (rodada, endereço/função, resumo de 1 linha). | Ler as §§4/§§"Itens resolvidos" de cada relatório 1–31 e montar o índice; depois numerar novos itens a partir de 59. | **FECHADO (39, item 238)** — veredicto negativo: numeração 1–48 não reconstruível (235 subsecções R2–31, 205 marcadores RESOLVIDO, nenhuma granularidade dá 48); manter sem numeração |
| G19 | Telemetria: conteúdo dos payloads | Config, endpoints e limites conhecidos (`NvTelemetry64.dll`, `telemetry_config.json`, gateway MCP com limites de bytes). | O que é enviado por evento. | Ler os call sites de telemetria no Core + os `.js` do gateway; sem rodar o programa, o conteúdo exato pode ficar DESCONHECIDO. Bônus, baixa prioridade. | **PARCIAL (38)** — payloads chave 60/74/81 avançados (item 182); nomes literais abertos; alvo R39-7 |
| G20 | File Processor: limites de duração/tamanho; S2S/LivePortrait/VSR em execução | Descritores e efeitos lidos; `eyeContact` ausente (resolvido). Comportamento em execução de S2S/LivePortrait/VSR DESCONHECIDO (não dá para rodar sem RTX). | Limites; comportamento em execução. | Strings/configs no instalador + docs públicas; execução real só com RTX (não vamos fazer). Registrar como limite. | **PARCIAL (39, item 235)** — negativo reforçado: sem limites de duração/tamanho no instalador; execução real só com RTX |
| G21 | v0.4 não implementada nem testada no PC do Tonny | 81 itens de adaptação em PLANO_MESTRE §7.3 (projeto-contato-visual), em ordem: (1) warp mais rápido, (2) perfil "nvidia-20-30", (3) normalizar o recorte pela pose, (4) oclusão com dois sinais + `olho_min_px`, (5) aviso de latência 110%, (6) DirectML na RX 580 — atalho a testar primeiro, (7–81) desenho do grafo, filas, logs, encode, etc. | Implementação + primeiro teste ao vivo no Windows com webcam real (PLANO §§9–10). | Trabalho de código no `projeto-contato-visual/`, não de inspeção; o teste só o Tonny pode fazer. A inspeção alimenta a v0.4, não a substitui. | 40 + fora das rodadas — **ABERTO** |
| G22 | Cobertura do instalador: o que ainda não foi inventariado | 283 arquivos inventariados na inspeção profunda; `app.asar` lido só pelo cabeçalho JSON (104 MB, sem extrair); Skill lida por completo (15 docs). | Inventário fino do `app.asar` (só metadados/estrutura, sem copiar código) e das DLLs menores ainda sem ficha. | Craft Anything CLI (`core_archive_show`) + `7z l` + `strings` por DLL; registrar por arquivo. Bônus. | **PARCIAL (38)** — inventário fino avançado (17 módulos varridos p/ thunk, item 176; bundle do renderer extraído, item 174); inventário completo por arquivo ainda aberto |

## 3. Roteiro das Rodadas 34–40

Regra de cada rodada (do PLANO_MESTRE §12): documentar em tempo real; ao fim, avisar com o que foi resolvido + contagem dos 8 desconhecidos; subir para o GitHub (as duas pastas, nunca o `.exe`, nunca pesos); pendência não trava. A Rodada 33 está em andamento (P1–P5) e não se repete aqui.

### Rodada 34 — Fechar a casa: sincronizar os mestres e o índice 1–58
- **Objetivo:** deixar a base confiável antes de qualquer rodada nova.
- **Alvos concretos:** G17 (copiar §§7.34/10.51/4.34 para `inspecao-broadcast/`; decidir a cópia canónica e registrar); G18 (montar o índice dos itens 1–58 a partir dos relatórios 1–32).
- **Critério de sucesso:** as 6 cópias dos mestres têm as mesmas seções até a 32; o índice 1–58 existe e os próximos itens começam em 59; nada de novo inventado — só reorganização com citação de origem.
- **Ferramenta:** leitura/grep nos arquivos; sem Ghidra.

### Rodada 35 — Mapa completo de slots da vtable do GazeWarp (G11)
- **Objetivo:** fechar a lista de slots do efeito dos olhos, como já foi feito para Blur e AIGS.
- **Alvos concretos:** vtable do `NvMaxineGazeWarp` (ler por inteiro, como `0x180247520` do Blur e `0x180247408` do AIGS); descompilar cada slot ainda sem nome/função (em especial os slots 5, 8, 9, 12, 14 e o slot 2 `168a60` por inteiro, se ainda não estiver fechado); confirmar o par getter/setter do GazeWarp (`13cd00` e o seu par) com o mesmo rigor do par do Blur.
- **Critério de sucesso:** tabela slot → endereço → função, com evidência por slot; os slots sem prova ficam DESCONHECIDOS com o que falta.
- **Ferramenta:** Ghidra (quando estiver instalado) ou Craft Anything CLI; objdump para confirmar no assembly.

### Rodada 36 — FaceTrack, landmarks e a normalização pela pose (G7, G8, G12)
- **Objetivo:** fechar o que dá para fechar dos passos 2–5 do pipeline de 10 passos.
- **Alvos concretos:** loader do `nvARPose.dll` + FaceTrack (rodada 15); o número de landmarks passado pelo cliente (68 ou 126); a matriz de normalização (ponto de referência, escala, ordem, índices) — confrontar Sugano/Zhang e STED com o que o binário mostra; verificar cada número do STED contra o cliente.
- **Critério de sucesso:** para cada número, "confirmado no binário" / "só em fonte pública" / "DESCONHECIDO (vive no modelo OTA)"; experimento de normalização pela pose na v0.4 desenhado (PLANO §7.3 itens 3 e 13), não implementado aqui.
- **Ferramenta:** Ghidra / Craft Anything; docs AR SDK como complemento.

### Rodada 37 — O quadro ao vivo de ponta a ponta: Run, latência, blending, oclusão (G9, G13)
- **Objetivo:** fechar o caminho do quadro corrigido (passos 7–10) no lado do cliente.
- **Alvos concretos:** Run do GazeWarp por quadro (revisitar com o mapa de slots da 35); blending exato (`compositeOverZeroGPU`/`compositeOverConstantGPU`); guarda de oclusão com dois sinais (desenho para a v0.4, PLANO §7.3 item 4) + referência 0,15 de confiança média (item 12); pacing/latência (revisitar `FUN_1801286a0`, evento 25, cooldown 60 s).
- **Critério de sucesso:** o caminho quadro→olhos→saída descrito sem buracos no lado do cliente; o que vive no modelo fica marcado como tal; desenho da v0.4 para oclusão e blending registrado.
- **Ferramenta:** Ghidra / Craft Anything; vídeos de teste da v0.3.1 como referência de comportamento.

### Rodada 38 — Bônus: inventário fino + telemetria (G19, G22)

> **Actualizado na Rodada 38:** a Rodada 38 seguiu os alvos R38-1 a R38-16 da Rodada 37 §6 (não este plano); relatório `INSPECAO_BROADCAST_RODADA38.md`. G19 e G22 ficaram PARCIAIS (ver §6).
- **Objetivo:** registrar o que ainda não foi inventariado, sem tirar o foco dos olhos.
- **Alvos concretos:** inventário fino do `app.asar` (só metadados/estrutura) e das DLLs menores sem ficha; call sites de telemetria no Core + `.js` do gateway; limites de bytes por evento.
- **Critério de sucesso:** tabela arquivo → tamanho → papel, com o que continua DESCONHECIDO; nada de código copiado.
- **Ferramenta:** Craft Anything CLI (`core_archive_show`), `7z l`, `strings`, Python.

### Rodada 39 — Restos do instalador/OTA: `nvbcast_vfx_rl`, os 3 IDs NvAPI, File Processor (G14, G15, G20)

> **Actualizado na Rodada 38:** os alvos da 39 são R39-1 a R39-13 (ver §6) — além de G14/G15/G20, a 39 fecha as pendências da 38 (lookaway, `+0x10`, slot 2/ModelDir, VSR slot 3, singleton, payloads, Ghidra `0x9820`, G13/G7/G9, G18).
- **Objetivo:** fechar ou declarar limite em cada resto conhecido.
- **Alvos concretos:** 3 IDs NvAPI (`0xad298d3f`, `0x33c7358c`, `0x593e8644`) — buscar em tabelas públicas atualizadas e nos call sites; `nvbcast_vfx_rl` — consolidar as 3 hipóteses e declarar o que só uma máquina com RTX resolveria; limites do File Processor (duração/tamanho) nas strings/configs.
- **Critério de sucesso:** cada item marcado "resolvido" / "limite permanente (só com RTX)" / "DESCONHECIDO com o que resolveria"; nenhuma tentativa de burlar GPU ou baixar por OTA.
- **Ferramenta:** busca pública + objdump/strings; sem Ghidra se não for preciso.

### Rodada 40 — Consolidação + plano de teste real (G10, G21)
- **Objetivo:** fechar o ciclo de inspeção e passar o bastão para o teste no PC do Tonny.
- **Alvos concretos:** consolidar os 8 desconhecidos (3 resolvidos, 5 parciais — e dizer, para cada parcial, o que é limite permanente); revisar as 81 prioridades da v0.4 e marcar as 5 de maior ganho para os olhos ao vivo; escrever o roteiro do primeiro teste no PC do Tonny (PLANO §§9–10) com o que anotar (ms/quadro, teclas G/V/H/O, chamada no Zoom/Teams/Meet com OBS Virtual Camera).
- **Critério de sucesso:** documento de consolidação + checklist de teste; a inspeção fica em modo "manutenção" até o teste real trazer números.
- **Ferramenta:** leitura dos mestres; sem binário.

### Rodadas 41–100 — temas reservados (só se o teste real ou uma rodada anterior abrir um fio novo)
- 41–50: o que o teste real no PC do Tonny mostrar (latência real, DirectML na RX 580, óculos/luz fraca/oclusão na vida real).
- 51–60: aprofundar os efeitos bônus que o teste mostrar que valem a pena (fundo, áudio, enquadramento) — sempre como bônus, nunca tirando o foco dos olhos.
- 61–80: revisitar com ferramentas novas (Ghidra atualizado, Craft Anything novo) os slots/funções que ficaram DESCONHECIDOS por falta de ferramenta, não por falta de informação.
- 81–100: revisão final de cabo a rabo: re-verificar cada achado das rodadas 1–40 contra o executável e fechar ou corrigir; o loop só termina com 100% do executável entendido ou com cada resto declarado limite permanente.

## 4. Ferramentas e evidências — o que falta neste servidor

| Item | Estado neste servidor (verificado 2026-12-04) | O que bloqueia |
|---|---|---|
| Craft Anything CLI v0.6.1 | Instalado e verificado: `~/workspace/craft-anything-install/craft-anything-0.6.1-linux-x86_64/bin/craft-anything-cli`, `doctor` healthy, MCP com 30 ferramentas. | Nada — é a ferramenta principal aqui. |
| `objdump`, `strings`, `7z`, `python3` | Presentes (`/usr/bin/objdump`, `/usr/bin/strings`, `/usr/bin/7z`, `/usr/bin/python3`). | Nada. |
| Ghidra + Java | **Não instalados** (`java: command not found`; sem `ghidra`). Outro agente está a instalar o Ghidra. | Descompilação no estilo das rodadas 3–32 (funções `FUN_180...`, runs CoreRxx). Até lá, usar Craft Anything CLI + objdump. |
| Projetos Ghidra das rodadas anteriores (`~/workspace/ghidra_proj_r*`) | **Não existem neste servidor.** | Reutilizar descompilados antigos — as rodadas novas têm de descompilar de novo ou usar os `.txt` citados nos relatórios, se existirem no repo (não existem: só os `.md` estão no GitHub). |
| Cache de evidências (`~/.cache/bc*`: `decompiled_r*.txt`, `core_dis.txt`, `pdata_core.json`, scripts `DecompileAddrsR*.java`) | **Não existe neste servidor.** | Conferir achados antigos no assembly (ex.: `core_dis.txt` com 577.528 linhas, citado nas rodadas 11–32). A Rodada 33 já está a reconstruir parte disto em `~/workspace/nvidia-broadcast/rodada33/` (`core_dis.txt`, `pdata_r33.json`, slices por alvo) — reutilizar, não refazer. |
| Script de upload para o GitHub (`~/workspace/custom-connectors/custom.github/bin/github_bulk_upload.py`, citado no PLANO_MESTRE) | **Não existe neste servidor.** | O upload de cada rodada para o GitHub tem de ser feito por outro caminho (API do GitHub via conector, já com acesso de escrita confirmado na branch `teste-muse-acesso`). Não inventar o script. |
| Instalador v2.3.0 | Presente e verificado: `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`, 198.199.864 bytes, SHA256 `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`. | Nada. Nunca subir o `.exe` para o GitHub (198 MB, acima do limite). |

## 5. Regras absolutas (resumo — o texto completo está no PLANO_MESTRE §§6 e 12)

- Foco nos olhos ao vivo, na CPU do Tonny (Xeon E5-2630 v3, 16 GB, RX 580 8 GB, Win10/11, sem RTX, sem NPU, < 33 ms/quadro, OBS Virtual Camera). O resto é bônus e também é registrado.
- Não sugerir RTX, NPU, hardware, nada pago, nada com cartão de crédito.
- Inspecionar sem instalar/rodar; análise estrutural apenas. Não copiar o modelo Maxine, não burlar a verificação de GPU, não baixar nada por OTA, não decifrar `.bin`, não copiar código/ativos/texto do produto.
- Documentar em tempo real; avisar ao fim de cada rodada com o que foi resolvido + contagem dos 8 desconhecidos; subir cada rodada para o GitHub (as duas pastas, nunca o `.exe`, nunca pesos); pendência não trava.
- "Checked, not guessed": sem evidência, é DESCONHECIDO — com o que resolveria.

## 6. Atualização da Rodada 38 — estado G1–G22 e pendências para a 39 (R39-1 a R39-13)

**Actualizado em:** Rodada 38 (2026-12-04). A §2 acima passa a reflectir o estado actual (a coluna "Rodada" foi actualizada). A §1 é o instantâneo da criação do roteiro (lido dos mestres e da Rodada 32) — o estado actual está nos mestres, no índice e nos relatórios das rodadas.

**Estado G1–G22 após a 38:** **FECHADO (7):** G1, G3, G4, G5, G11, G12, G17. **PARCIAL (4):** G2 (3 de 4 nomes; `24290` nome aberto), G18 (índice criado, 1–48 sem numeração), G19 (payloads chave 60/74/81 avançados na 38, item 182; nomes literais abertos), G22 (inventário fino avançado na 38 — 17 módulos varridos para o thunk, item 176; bundle do renderer extraído, item 174; inventário completo por arquivo ainda aberto). **ABERTO (9):** G7, G8, G9, G10, G13, G14, G15, G20, G21. **LIMITE PERMANENTE / NUNCA (2):** G6 (tamanho dos pesos — não fechável do executável), G16 (conteúdo dos `.bin` — NÃO investigar, por decisão). **Trabalho aberto: 13** (9 abertos + 4 parciais).

**Pendências para a Rodada 39 (R39-1 a R39-13)** — detalhe em `INSPECAO_BROADCAST_RODADA38.md` §6; nada fica fora da listagem, nada fica sem rodada para resolver (diretriz de 22:36):

- **R39-1:** nome C++ do campo `+0x00` (item 163); writer de `sessão+0xc/+0x10`; objecto em `rsp+0x128` (gate do blob de presets); chamador do trampolim `0x115300`.
- **R39-2:** writer de lookaway ≠ 0 (item 165) — descompilar `13cd00` (retry com a regra do projecto fresco).
- **R39-3:** consumidor de GazeWarp `nó+0x10` (item 166) — identificar a vtable com `0x16a070` em slot 2.
- **R39-4:** chamador do FaceTrack slot 2 (item 183) — descompilar o init live `128fb0`/`12b5b0` por inteiro.
- **R39-5:** origem do VALOR do ModelDir (item 185) — `GetModuleFileName`; registo de presets como fonte.
- **R39-6:** chamador do VSR slot 3 (item 178) — descompilar o walker `16390`.
- **R39-7:** nome C++ do singleton `0x2b2f70` (item 180); nomes das strings de `+0x18`, do `shared_ptr` e de `+0xd0` (item 181); nomes literais das chaves 60/81/74 (item 182).
- **R39-8:** G13 (blending exacto), G7 (números STED — verificação), G9 (oclusão — verificação).
- **R39-9:** G14 (3 IDs NvAPI), G15 (`nvbcast_vfx_rl`), G20 (limites do File Processor).
- **R39-10:** papéis de `076000`, `04e1b0`, `1206f0`, `122370`, `1285a0`, `0x16610`, `19e4f0`; campos do singleton `+0x150`/`+0x158`, `+0x168`, `+0x1a8`, `+0x138`; bitset `+0x18`/`+0x30`; branch `1272a6` e bloco VSR de `126460`.
- **R39-11:** causa exacta do Ghidra em `0x9820` (item 190, GUI); 2ª confirmação independente do range do QualityLevel.
- **R39-12:** valor de fps por câmara real, G10 (latência real), G21 (v0.4 + primeiro teste live no PC do Tonny) — fora da inspecção, só o teste live resolve.
- **R39-13:** G18 — reconstruir a numeração 1–48 a partir dos relatórios das rodadas 1–31, se as fontes o permitirem.


## 7. Atualização da Rodada 39 — estado G1–G22 e pendências para a 40 (R40-1 a R40-14)

**Actualizado em:** Rodada 39 (2026-12-04/05). A §2 acima passa a reflectir o estado actual (a coluna "Rodada" foi actualizada). A §1 é o instantâneo da criação do roteiro (lido dos mestres e da Rodada 32) — o estado actual está nos mestres, no índice e nos relatórios das rodadas.

**Estado G1–G22 após a 39:** **FECHADO (10):** G1, G3, G4, G5, G7, G9, G11, G12, G17, G18. **PARCIAL (6):** G2 (3 de 4 nomes; `24290` nome aberto), G13 (despacho + semântica; fórmula SASS por píxel DESCONHECIDA), G14 (papel refinado; nomes DESCONHECIDOS), G19 (payloads chave 60/74/81 avançados na 38, item 182; nomes literais abertos), G20 (negativo reforçado na 39, item 235), G22 (inventário fino avançado na 38 — 17 módulos varridos para o thunk, item 176; bundle do renderer extraído, item 174; inventário completo por arquivo ainda aberto). **ABERTO (4):** G8, G10, G15, G21. **LIMITE PERMANENTE / NUNCA (2):** G6 (tamanho dos pesos — não fechável do executável), G16 (conteúdo dos `.bin` — NÃO investigar, por decisão). **Trabalho aberto: 10** (4 abertos + 6 parciais).

**Pendências para a Rodada 40 (R40-1 a R40-14)** — detalhe em `INSPECAO_BROADCAST_RODADA39.md` §6; nada fica fora da listagem, nada fica sem rodada para resolver (diretriz de 22:36):

- **R40-1:** writer de lookaway ≠ 0 (item 199) — origem de `param+0x40` alimentado ao slot 3 do GazeWarp `13cd00`; candidato `registo+0x58` = `blob+0x50` não provado; identidade da fn `0xc3bf0`.
- **R40-2:** consumidor de GazeWarp `nó+0x10` + writer de `+0x10 = 1` (item 202).
- **R40-3:** chamador do VSR slot 3 (`170c30`, item 206) — procurar além dos sítios `*0x18`; simetria com o despacho `144d80`.
- **R40-4:** `0xf1cef` (item 211) — retry de `createFunction` num projecto fresco + classe dos nós iterados.
- **R40-5:** descompilar `0x136910`, `0x121000`, `0x128380` (contratos do item 218).
- **R40-6:** semântica do mapa de `0x1206f0` + mapeamento de slot de `0x13c720` (item 216/207).
- **R40-7:** nomes — strings de `+0x18`, pointee do `shared_ptr` em `+0x70/+0x78`, identidade de `+0xd0`, dword `+0x18` de `+0x98`, nomes literais das chaves 60/81 e das 6 `string_view`s da chave 74 (itens 212/213).
- **R40-8:** nome C++ do singleton `0x2b2f70` (item 212); classe do objecto em `0x19e4f0` (item 215); descompilação completa de `0x1bb00c` + `0x1ba970`/`0x1b4388`.
- **R40-9:** writer de `sessão+0xc/+0x10` (item 195) — descompilar por inteiro o ctor da sessão; nome C++ do campo `+0x00` do struct de formato.
- **R40-10:** writers dos ponteiros de sub-nós do FaceTrack (`+0x170`/`+0x350`/`+0x4c8`); chamadores dos helpers `161f80`/`15b9c0`; writer do flag `+0x128` no struct de contexto de ligação do `149c80`; significados dos campos das tuplas de config dos sub-nós (item 220).
- **R40-11:** classe de dessincronização do Ghidra — `0x16390`, `0x16610`, `0x20c50`, `0x20d00`, `0x20e70`; corrigir o script `Disasm16390.java` (pacote correcto do `Disassembler` / import do `AddressSet`); registar em `SETUP_GHIDRA.md` §9 (feito nesta rodada — verificar se a correcção do script funciona).
- **R40-12:** fórmula SASS por píxel dos kernels de composite (`cuobjdump`/`nvdisasm` sobre os cubins ELF extraídos de `.nv_fatb` — precisa do CUDA toolkit; pendência de ferramenta); dword OTA `0x71` + static `+0x04` = −1 (descompilar `0x11c000` getOTAPaths); conteúdos/donos dos slots OTA 2, 3, 5, 6, 9–13 e das três globais `std::wstring` (item 221 I1).
- **R40-13:** valor de fps por câmara real; G10 (latência real); G21 (implementação v0.4 + primeiro teste live no PC do Tony) — fora da inspecção, só o teste live resolve.
- **R40-14:** housekeeping — aplicar C48–C75 nas secções antigas que corrigem (feito nesta rodada — verificar); actualizar `ROTEIRO_FALTA.md` (G7/G9/G18 fechados, G13/G14/G20 parciais); manter o "Total consolidado" actualizado no índice.
