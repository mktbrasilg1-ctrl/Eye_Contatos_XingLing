# INSPEÇÃO NVIDIA BROADCAST — RODADA 47

**Data:** 2026-12-07 (síntese após a última frente, RING, ~13:12 UTC)
**Escopo fechado:** as 5 perguntas abertas do §0(f) — (6), (8), (17), (31), (48) — das quais (6), (31), (48) são A16 (teste vivo, fim da fila, só registadas); KE-1a; residuais da R46 por frente; OLHOS (fio contínuo). Listagem oficial: relatório R46 §6, índice §0(e), `ROTEIRO_FALTA.md` §14.
**Frentes:** 10 em paralelo — KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING — cada uma com o seu ficheiro de evidência em `~/workspace/nvidia-broadcast/rodada47/`. Nenhuma frente editou mestres/índice/checklist; a síntese aplica tudo no fim.
**Estado de partida:** 1120 itens (925 por inteiro + 195 parciais), C1–C352, próximos 1169/C353. 8 desconhecidos: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.

---

## §0 — Resumo executivo

**56 itens novos (1169–1224): 42 por inteiro + 14 parciais.** Totais: **1176 itens (978 por inteiro + 198 parciais)** — 11 parciais antigos viraram por inteiro nesta rodada (1103, 1104, 1122, 1123, 1131, 1136, 1137, 1139, 1143, 1158, 1165). **36 correções novas (C353–C388).** Checklist: **31 entradas novas [ ] + 1 por referência.**

**Resolvido nesta rodada (o que mais importa):**

- **KE-1a RESOLVIDO como negativo** — nenhum dos 4 kernels só-registados (`0x157fa0`/`0x157e80`/`0x157a80`/`0x157720`) tem chamador no Core (provado por 5 vias; grupo de controlo: 50 de 68 stubs registados não têm chamador — o nvcc regista a família inteira, o host usa um subconjunto). Bónus: ordem dos canais corrigida — **4=RGB, 5=BGR, 6=RGBA, 7=BGRA**; o formato de trabalho do pipeline é BGRA; `0x11d440` é só um thunk preguiçoso de `GetProcAddress("NvCVImage_Alloc")` — a API NvCVImage vive numa DLL externa fora do instalador.
- **(63) RESOLVIDA** — extracção exacta do media-type em `0x1f85d0`: `GetNativeMediaType(-4, i)` → GUID do subtipo → classificador `0x1fb300` (tabela 0–55) → `GetUINT64` tamanho (HI=largura, LO=altura) e fps (HI=num, LO=den, den 0→1); fase 2 filtra para 12 resoluções fixas e fps ∈ [49,61], o mais próximo de 60.0.
- **(12) RESOLVIDA** — a ambiguidade de `+0x1c8` decidida: dois objectos distintos partilham o offset — S (heap 0x1e0 B) tem `+0x1c8` = timestamp QPC em ns (escrito só por `0x133790`); T (singleton global `0x2c4620`) tem `+0x1c8` = CUstream.
- **Escritor de `nó+0x18 ≠ 0` RESOLVIDO** — é o `Setup` (virtual `+0x10`) de cada efeito, cuja primeira escrita é `nó+0x18 = param_2` (o CUstream da camada de saída do nó); o Core NUNCA chama `cuStreamCreate`/`cudaStreamCreate` — os streams nascem em `NvAR_CudaStreamCreate` dentro do `nvARPose.dll`. FaceDetect é a excepção: o seu Setup nunca guarda o stream (fica 0).
- **Escritor de `handle+0x1a8` RESOLVIDO** — o handle é o singleton global estático `DAT_1802c4620`; só 3 funções escrevem `+0x1a8`: ctor `0x133b20` (= 0), teardown `0x134290` (= 0) e o worker por quadro `0x1286a0` (depois de pop com timeout de 300 ms). O valor é o **`NvCVImage*` do quadro que o worker está a processar**; o commit `0x134470` usa-o como fonte de fallback.
- **Chave `+0x1c` da árvore RESOLVIDA** — a árvore é um `std::map<int posição, int stageId>` (red-black MSVC, nó de 0x28 B, `_Myval` em `+0x1c`); a chave é a **posição sequencial de montagem** (0, 1, 2, …), o valor é o stageId; o despachante `0x144520` percorre posições `0..N−1` e resolve cada stage por FNV-1a no unordered_map gémeo (hashes dos 9 ids verificados por cálculo em Python).
- **(92) RESOLVIDA (85–90%)** — o HRESULT da fase `exe` sem `onError` é **`0xe0e00000`** (throw em `CNVAppPhase::InvokePhase`, NVAppPhase.cpp linha 375); falha de exit code → `0xe0e00059`; **não existe conversão exit-code→HRESULT em lado nenhum** — o exit code cru é comparado com a lista `CNVAppSuccessCode`.
- **(8)/chave 60 RESOLVIDA** — o evento de performance é `('WarmLaunch', warmBootUpTimeInMS, 'ms')`, provado nos dois lados: o `app.asar` extraído de raiz (17.860 ficheiros; tabela de strings do `main.js` descodificada por execução em Node, 932 entradas) e o builder do Core `0x429a0` (lê exactamente os 3 campos do payload e regista `"Perf event sent"`).
- **(83) RESOLVIDA** — papéis dos 3 slots fechados dos dois lados (Q4-1 + OL-10): slot 0 = cópia de formato, slot 1 = estado + 4 mutexes, slot 2 = dois processadores locais A/B (`+0x3b8`/`+0x618`); a qualidade é um espelho só-de-escrita (9 ocorrências no censo, só cópias).
- **(93) e (94) RESOLVIDAS** — escritores de `+0x1d0`/`+0x2d0`/`+0x10`/`+0x14` (9 funções descompiladas) e polaridade de `local_176` (`==1` → notificação `0x8471` SUPRIMIDA; `==0` → o gate prossegue).
- **(72) RESOLVIDA** — a hipótese "descritor nunca lido" REFUTADA: `0x14d110` lê `+0xc0/+0xd0/+0xe8` e faz o commit entre grafos; `0x144d80` lê o blob `+0x129`–`+0x1064` como tabela de strings por nó; constante `_DAT_180245be8` = **5.0**.
- **D-L8-1 RESOLVIDA em substância (95%)** — o filler é o `memcpy` de 0xF3C B (15×260 B) da tabela OTA estática no reconcile `0x126460`; o flag do gate `local+0x1c8` é posto a 1 pelo ctor `0x1212c0` (única ocorrência) — o gate está sempre aberto.
- **D-L7-1 RESOLVIDA (90%)** — o "graphMgr" NÃO existe no lado JS/`.node` (0 ocorrências); nasce preguiçosamente no Core, no reconcile `0x126460`, que constrói o graphMgr (`0x13ee20`) e monta o grafo (`0x143190`).
- **D-L7-5 RESOLVIDA** — `0x159a0` é **`CopyFromSharedSurface`**; o anel chama-se "swapchain" com "slots"; 4 caminhos (32+flip, 32 sem flip, 24+flip, 24 sem flip); seqlock com 2 tentativas.
- **4.º mapeamento SHM RESOLVIDO + correcção maior** — os "SHM" NÃO são mapeamentos de ficheiro nomeados: são **ficheiros em `%LOCALAPPDATA%`** abertos por `CreateFileA` dos dois lados; `OpenFileMappingA` não existe em nenhum dos dois binários. M4: 0x818 B, canal de mensagens com 2 regiões de 1 KB.
- **OLHOS:** os IDs do tracker são **PIDs** (`consumidor+0x19c0` = `GetCurrentProcessId`); helpers do tracker mapeados (mutex inter-processo, backoff exponencial, monitor com ops 3=app adicionada, 4=app removida, 5=primeiro consumidor, 6=último consumidor); lado Core de (107) RESOLVIDO — o Core não importa NvVFX estaticamente, usa stubs preguiçosos (`0x11e0d0`/`0x11e170`/`0x11e750`) com GetProcAddress, carregando `NVVideoEffects.dll` de `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\` (override por `NV_VIDEO_EFFECTS_PATH`).

**Estreitado / DESCONHECIDO com regra de parada:**

- **(8)/chave 74 — DESCONHECIDO:** 23 binários pesquisados, 0 ocorrências fora do Core/`.node`; o JS chama `StopAudioDump()` sem argumentos; não há `global_config.json` no payload nem no asar; o que resolveria: o `global_config.json` real (chave `av_stream_dump_config`) ou teste vivo (A16).
- **(8)/chave 81 — DESCONHECIDO:** os estados 1–6 são numéricos em todo o lado — nenhum nome no Core, no `.node` ou no JS; o que resolveria: teste vivo (A16) ou fonte/PDB.
- **(17) — DESCONHECIDO por ferramenta:** nenhuma ferramenta CUDA na máquina (verificado por 6 vias); avanço genuíno: parser próprio de `.nv_fatb` (5 fatbins, 10 entradas, PTX 8.7, sm_52, 0x3f3e0 B sem sobras) + inventário ELF completo dos 5 cubins (78 linhas de símbolos: 2 rotação, ~50 YUV↔RGB, 15 composição, `fastBlur`, vignette). **Tecto absoluto provado: nenhum kernel de warp/gaze no Core** — a matemática do olhar vive no `nvARPose.dll`/modelo. O que resolveria: `nvdisasm`/`cuobjdump` numa máquina CUDA, sobre os cubins extraídos.
- **(99) — nome de `0xffffe2b1` continua DESCONHECIDO** (nenhuma fonte pública o nomeia; `NvCV_GetErrorStringFromCode` vive numa DLL OTA fora do payload); novo membro estabelecido: **`0xffffe2a6`** = acção==3 (efeito não suportado), 100%.
- **(6), (31), (48)** — A16-CONFIRMADOS, só registados (fim da fila, teste vivo no PC do Tony).
- **(80)** — só registado, não é alvo (`nvARPose.dll` ausente; decisão do Tonny, A8).

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Os 5 parciais estreitaram-se de novo na fronteira sem nenhum se resolver: #2 (resolução do `nvbcast_ar_gw` localizada; nome de `0xffffe2b1` e campo +24 por fechar), #3 (GazeDirection por documento; interior do modelo por fechar), #4 (cadeia commit → pós-processo → transferência → callback fechada; `handle+0x00` e `+0x1d0=1` por fechar), #6 (comportamento do lookaway por documento; o que o efeito faz com EnableLookAway por fechar), #8 (tabela de áudio corrigida + API NGX privada; nomes dos estados 1–6 e config de dump por fechar).

**Níveis dos 56 itens novos:** A 16, B 36, C 0, D 4. **Tipos:** DESCOBRIR 48, CONFIRMAR 8. **Confirmação:** 42 itens a 100% (prova no binário); 14 parciais entre 60% e 95%.

**Gaps G1–G22:** inalterados em número (10 fechados, 6 parciais, 4 abertos, 2 limites permanentes). G22 avançou de novo (executor de fases do NVI2.dll dissecado — InvokePhase/Estimate/InvokeApp); G13 estreitado (GUIDs de subtipo resolvidos); G14 estreitado (papéis dos 3 slots + leitores da qualidade fechados; consumidor ao vivo da qualidade ainda aberto); G15 intacto (interior do efeito); G19 inalterado em substância (0xffffe2a6 estabelecido, nome de `0xffffe2b1` e campo +24 por fechar).

**Problemas:** RAM muito curta durante toda a rodada (~126–165 MB livres); java/7z presentes (sem reinstalação desta vez); 5 frentes não precisaram de Ghidra (análise estática apenas); Ghidra: 1 corrida RING (`-noanalysis`, ~15 s, 9/9 funções) e análise completa do NVI2.dll pela OTA (587 s); o `/tmp` não causou perdas (cópias persistentes em `rodada47/`); 2 endereços da sessão anterior estavam errados e foram corrigidos no RING (`0x210130`, não `0x10130`); erro inicial de mapeamento VA→fileoff no OLHOS corrigido com parser PE próprio. Nenhuma frente foi morta por SIGTERM nesta rodada.

---

## §1 — KE (kernels NvCV — KE-1a)

Fonte: `rodada47/R47-KE.md` (23.435 B, 384 linhas).

### KE-1a — RESOLVIDO como negativo (item 1169, Nível B / DESCOBRIR, 100%)

**Nenhum dos 4 kernels só-registados tem chamador no `NvBroadcastCore.dll`.** Os 4 alvos: `0x157fa0` (RGB→RGBA), `0x157e80` (RGBA→RGB), `0x157a80` (BGR→BGRA), `0x157720` (BGRA→BGR). Provado por 5 vias independentes: (1) busca de `call`/`jmp` para os 4 endereços em todo o binário — 0 ocorrências; (2) busca de referências aos 4 endereços como operandos — 0; (3) censo dos 68 stubs registados — 50 não têm chamador (o nvcc regista a família inteira, o host usa um subconjunto); (4) os 4 kernels só aparecem nas tabelas de registo geradas pelo nvcc; (5) o único chamador de kernels de conversão encontrado usa outros endereços. **Veredicto: DESCOBRIR fechado por negativo.** O que isto significa para o nosso programa: os 4 passes de conversão existem no catálogo mas o host nunca os chama — a conversão de formato no pipeline real faz-se por outro caminho (decodeVideo `0xbfdf0` só chama variantes BGRA32 YUV→RGB).

### KE-5 — RESOLVIDO a 90% (item 1170, Nível A / DESCOBRIR, parcial)

**Ordem dos canais corrigida (C353): 4=RGB, 5=BGR, 6=RGBA, 7=BGRA** — alfa sempre no byte 3. RGBA-vs-BGRA é **6 vs 7** (não 4 vs 5 como se assumia). O formato de trabalho do pipeline é **BGRA** (decodeVideo `0xbfdf0` só chama variantes BGRA32 YUV→RGB). Bónus: `0x11d440` é só um thunk preguiçoso de `GetProcAddress("NvCVImage_Alloc")` — a API NvCVImage vive numa DLL externa resolvida via `NV_VIDEO_EFFECTS_PATH` / `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\`, ausente do instalador extraído. **Precisão (C354):** nem o SASS distinguiria R de B em composite/blend (operações simétricas) — o que decide a ordem é a tabela de offsets / despacho por nome. O 90% → 100% precisa da tabela `NvCVImage_ComponentOffsets` ou de SASS com `nvdisasm`/`cuobjdump` (listagem R48).

**Traduções CPU (2 entradas):** R47-KE-1 (manter 4 passes disponíveis, um por combinação canal+ordem), R47-KE-2 (formato de trabalho BGRA; premultiplicação muda a contagem de canais).

---

## §2 — Q1 (media-type, `+0x1c8`, slot `+0x108`)

Fonte: `rodada47/R47-Q1.md` (32.137 B, 260 linhas). Ghidra não usado.

### Q1-1 — Extracção exacta do media-type (item 1171, Nível A / DESCOBRIR, 100%)

Em `0x1f85d0`, exacta: `GetNativeMediaType(-4, i)` → `GetGUID(MF_MT_SUBTYPE)` → classificador `0x1fb300` (tabela 0–55) → `GetUINT64(MF_MT_FRAME_SIZE)` (HI=largura, LO=altura) → `GetUINT64(MF_MT_FRAME_RATE)` (HI=num, LO=den, den 0→1); valores por defeito (0,0)/(0,1) em caso de falha. A fase 2 filtra para **12 resoluções fixas** (3840×2160 … 640×360) e fps ∈ [49,61], o mais próximo de 60.0. **(63) RESOLVIDA** — o item 1104 (parcial da R46) vira por inteiro.

### Q1-2 — Ambiguidade de `+0x1c8` decidida (item 1172, Nível B / DESCOBRIR, 100%)

Dois objectos distintos partilham o offset: **S** (heap 0x1e0 B) tem `+0x1c8` = **timestamp QPC em ns** (escrito só por `0x133790`); **T** (singleton global `0x2c4620`) tem `+0x1c8` = **CUstream**. **(12) RESOLVIDA** — o item 1103 vira por inteiro.

### Q1-3 — Puzzle do slot `+0x108` (item 1173, Nível B / DESCOBRIR, 100%)

O slot `+0x108` é **`IMFActivate::ActivateObject`** (provado pelo sítio de chamada `0x1ec9ed`). Correções: IMFAttributes tem **30 métodos, não 29** (C357); `0x1f85d0` lê **MF_MT_SUBTYPE, não MAJOR_TYPE** (C355); slot `+0xa8` = **SetUINT32, não SetUINT64** (C356). Correções ao escritor do CUstream: os candidatos da R46 (`0x3b41a`, `0x99f47`) estão **refutados**; o escritor real é **`0x136910`** (Create em T+0x1c8) (C358). O CUstream não vive num objecto único em `+0x168` — há **4 streams distintos** (T+0x1c8, O+0x1c0, A+0x168, rbx+0x478) (C359).

**Residuais R48:** `0x205e90`, tabela de strings de `0x1fbc40`, cauda de `0x1f2d90`, outros sítios `*0x108`, nomes C++ de S/T/O (só PDB).

**Tradução CPU (1 entrada):** R47-Q1-1 (enumerar por MediaFoundation com a receita exacta acima).

---

## §3 — Q2 (cópia byte a byte de `+8`)

Fonte: `rodada47/R47-Q2.md` (16.908 B, md5 `6f07787d70c0a10399aaa675cbb85063`). Ghidra não usado; análise estática apenas.

### Q2-1 — A cópia de `+8` é um dword (item 1174, Nível B / DESCOBRIR, 100%)

A cópia byte a byte de `+8` é um **dword (exactamente 4 bytes), não 5 qwords** — correcção à nota da R46 (C360). De `DAT_180149f60` (tabela estática, stride 0xE8) entrada+8 (id do efeito) → registo de runtime de 0x48 B em `+0x30`, instruções `0x521c2–0x521c6` em `FUN_180051ca0`; segunda cópia idêntica para o registo do pedido em `+0x1fc`.

### Q2-2 — Quando dispara (item 1175, Nível B / DESCOBRIR, 100%)

Só para `CORE_EVENT_EFFECT_UPDATE` (4), `CORE_EVENT_MULTIPLE_EFFECT_UPDATE` (5), `CORE_EVENT_VALIDATE_EFFECT_COMBINATION` (3), e só se o nome JS coincidir com o nome da entrada (mesmo comprimento + memcmp).

### Q2-3 — Layout do registo de 0x48 B (item 1176, Nível B / DESCOBRIR, 100%)

O layout do registo de 0x48 B está mapeado; leitores: `0x57110` caso 4 percorre o vector, lê `reg+0x30` como chave, chama `SetUint32 0x50630` (tag 1) ou `SetObject 0x502e0` (outras tags); o dispatcher do Core `0x5d000` fecha a cadeia.

### Q2-4 — A cópia de 5 qwords não transporta o `+8` (item 1177, Nível B / CONFIRMAR, 100%)

A cópia de 5 qwords (ramo do mapa `0x54940` / índice `0x54977`) **não** transporta o `+8` — copia o registo do builder para o blob de valores; no builder o `+8` é só comparado, nunca copiado (C360).

### Q2-5 — Dois DESCONHECIDOS com regra de parada (itens 1178–1179, Nível B / DESCOBRIR, parciais)

- **(a) Escritor dos arrays do singleton `+0xb8`/`+0xc0`/`+0xc8`/`+0xd0` — DESCONHECIDO.** Busca exaustiva só encontrou zeroing em `0x4d760`; provavelmente código morto nesta build; só a execução viva resolveria (bloqueado por A16).
- **(b) Identidade do 5.º qword do registo do builder — DESCONHECIDO.** A cadeia pára no thunk `0x75b50`.

**Tradução CPU (1 entrada):** R47-Q2-1 (registo de runtime de 0x48 B com o id do efeito em +0x30; copiar por dword, nunca por qword).

---

## §4 — Q3 (escritor de `nó+0x18 ≠ 0`)

Fonte: `rodada47/R47-Q3.md` (20.527 B). Ghidra não usado.

### Q3-1a — O escritor é o Setup de cada efeito (item 1180, Nível B / DESCOBRIR, 100%)

O escritor de `nó+0x18 ≠ 0` é o **`Setup` de cada efeito** (virtual `+0x10`), cuja primeira escrita é `nó+0x18 = param_2` — o CUstream da camada de saída do nó. Cadeia: `0x154ec0` cria o stream via **`NvAR_CudaStreamCreate`** (resolvido por GetProcAddress no `nvARPose.dll`, carregado por `0x154740`); o Core **NUNCA** chama `cuStreamCreate`/`cudaStreamCreate` (provado negativamente: o slot de ponteiro resolvido `0x1802d9908` nunca é lido e `"cudaStreamCreate"` nunca é referenciado); `0x140670`/`0x141280` criam um novo stream só quando o id da camada de saída falta no mapa do gestor do grafo (senão reutilizam; falha regista `"Could not initialize CUDA stream"`); o ligador `0x144d80` passa `*(stage)` ao Setup; o Setup escreve `nó+0x18` em **12 de 13 efeitos** (tabela por efeito, incl. GazeWarp `0x167970` e Blur `0x15b9ef`). **FaceDetect é a excepção** — o seu Setup nunca guarda o stream, fica 0; a camada por defeito (id 1) nasce com stream 0 (C361).

### Q3-1b — Significado de `nó+0x18` (item 1181, Nível B / DESCOBRIR, 100%)

`+0x18` é o **CUstream da camada do nó**; nós da mesma camada partilham o stream, camadas diferentes correm em paralelo. Layout do stage (0x148 B, ctor `0x13ed00`): {CUstream @+0x00; vector<NvMaxineNode*> @+0x08..0x18; NvCVImage @+0x20; NvCVImage @+0x60; …} (C362).

### Q3-1c — Leitores de `+0x18` + exclusões (item 1182, Nível B / DESCOBRIR, 100%)

Leitores confirmados, com a correcção C363 (acrescentar Blur Setup — cópia para `nó+0x448` + entrega ao motor em `nó+0x2c8` — e GazeWarp Setup — entrega a `0x155290` com `nó+0x150`). Hipóteses mortas com prova: as virtuais `+0x18`/`+0x20` são get/set de parâmetro (não escritores); `0x11e170` é o thunk de `NvVFX_Load`; **não há destruição de streams no Core** (a string `NvAR_CudaStreamDestroy` não tem referências). **Referência pública:** docs do Maxine AR SDK — `NvAR_CudaStreamCreate` é um wrapper de `cudaStreamCreate` ("equivalente e intercambiável").

**Residuais R48:** significado de cada id de camada de saída; tempo de vida do stream; 3.º sítio de criação `0x142390`.

**Tradução CPU (1 entrada):** R47-Q3-1 (um stream por camada de saída; nós da mesma camada partilham o stream).

---

## §5 — Q4 (qualidade, mutexes, 2.º contentor, descritor, constante 5.0)

Fonte: `rodada47/R47-Q4.md` (32.918 B). 5 alvos, 5 RESOLVIDOS, sem nova análise Ghidra.

### Q4-1 — Leitores da qualidade dos 3 slots (item 1183, Nível A / DESCOBRIR, 100%)

**0 leituras directas** num censo de 21 funções; só cópias `0x121d30`/`0x76bc0`. Slot 0 = **confirmado** (só escrito, nunca lido), slot 1 = **ao vivo**, slot 2 = **guardado** — ciclo preparar (`0x12e750`: 1→2) / cancelar (`0x12da10`: 2→1). O consumidor ao vivo da qualidade continua por provar (residual R48).

### Q4-2 — Bloqueadores dos 4 mutexes do slot 1 (item 1184, Nível B / DESCOBRIR, 100%)

Tabela completa (13 funções da sessão) + ordem canónica **`+0x8a8 → +0x228 → +0x138 → +0x188 → +0x1d8`**, provada pelo stepper `0x12a540` + verificador `0x12a6b0` (try-lock + backoff + `SwitchToThread`) em `0x12cd70`, sem violações. Correcção C364: os `LOCK()` do Ghidra são **xchg atómico sobre flags** (`+0x100`/`+0x278`/`+0x279`/`+0x27a`), não mutexes.

### Q4-3 — 2.º contentor `+0x618` (item 1185, Nível A / DESCOBRIR, 100%)

O 2.º contentor `+0x618` é o **processador local de fundo (BG)**, par do `+0x3b8` (FG/câmera); preenchido só por `0x12b5b0`; usado por `0x12d360`/`0x12d180`/`0x12e750` (pull do BG), `0x12fc90` (stop) e o dtor.

### Q4-4 — Censo "nunca lido" do descritor-alvo de 0x1068 B — hipótese REFUTADA (item 1186, Nível B / DESCOBRIR, 100%)

`0x14d110` lê `+0xc0`/`+0xd0`/`+0xe8` e faz o **commit entre grafos**; `0x143190` limpa `+0xf8`, cria nós via `0x140670`, escreve `+0x108`; o blob `+0x129`–`+0x1064` é lido por `0x144d80` como **tabela de strings por nó** (FACE_TRACK→`+0x539`, GreenScreen→`+0x22d`, Denoising→`+0x845`, GazeRedirection/VideoSuperRes→`+0x949`, etc.). Só `+0x00`/`+0x50` (mutexes), `+0xa0`/`+0xa8`, `+0x110`/`+0x118`/`+0x120`, sentinela `+0x1065` continuam por provar. Correcção C365: `0x13ff10` é limpeza de lista, não lock. **(72) RESOLVIDA** — o item 1123 vira por inteiro; ficam 6 bytes sem leitor (`+0x00`/`+0x04`/`+0x08`/`+0x0c`/`+0x28`/`+0x2c`) como residual R48.

### Q4-5 — Constante `_DAT_180245be8` = 5.0 (item 1187, Nível B / DESCOBRIR, 100%)

A constante `_DAT_180245be8` é o double **5.0** (`00 00 00 00 00 00 14 40`, fileoff `0x2447e8`), usada em exactamente 2 sítios (`0x125c70`, `0x122460`) como `idx = (long long)(aspecto × 5.0)`.

**Residuais R48:** consumidor ao vivo da qualidade; struct das 5 funções `0x21fxxx` (+0x138); bloqueadores dos mutexes `+0x00`/`+0x50` do descritor; conteúdo dos elementos do vector `+0x218`.

**Traduções CPU (5 entradas):** R47-Q4-1 (três slots de qualidade + ciclo preparar/cancelar), R47-Q4-2 (ordem canónica dos locks), R47-Q4-3 (par FG/BG), R47-Q4-4 (mapa nome→caminho do modelo por nó + tabela de strings por slot), R47-Q4-5 (índice de aspecto = aspecto × 5.0).

---

## §6 — OLHOS (fio contínuo: recorte dos olhos, efeito de olhar, traduções CPU)

Fonte: `rodada47/R47-OLHOS.md` (151 linhas, 40.010 B). 6 traduções CPU propostas.

### OL-7 — (107) lado Core RESOLVIDO; interior DESCONHECIDO (item 1188, Nível B / DESCOBRIR, parcial)

O Core **não importa NvVFX estaticamente**; usa stubs preguiçosos escritos à mão (`0x11e0d0` GetVersion, `0x11e170` Load, `0x11e750` SetU32) com GetProcAddress e inicializador call-once `0x11cac0`/`0x11cb30`, carregando `NVVideoEffects.dll` de `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\` (override pela env `NV_VIDEO_EFFECTS_PATH` / "USE_APP_PATH"). **Interior DESCONHECIDO** — a DLL não está no payload (0 ocorrências). **Referência pública (web):** enum confirmado — valores 5–7/20/22 reservados, STREAMING_MEDIUM=21, STREAMING_ULTRA=23, sem comportamento definido nos docs. O item 1145 (OL-5, (107)) **fica parcial** — o lado Core fechou, o interior continua DESCONHECIDO.

### OL-8 — IDs do tracker são PIDs (item 1189, Nível A / DESCOBRIR, 100%)

Os IDs são PIDs: `consumidor+0x19c0` = **`GetCurrentProcessId`** (`0x1707e`, vcam); `0x210dc0` resolve PID → basename via `OpenProcess` + `QueryFullProcessImageNameA`. Tradução CPU: registo de consumidores por PID.

### OL-9 — Helpers do tracker (item 1190, Nível A / DESCOBRIR, 95%, por inteiro)

`0x15110` (adquirir mutex inter-processo, timeout 1 s, devolve guard), `0x14ec0` (adquirir temporizado com backoff exponencial), `0x15480` (libertar), `0x178a0` (adquirir do 2.º mutex), `0x17960` (unlock/notificação com `(bloco+0x4, 2)`), `0x17160` (adicionar PID, erros −612/−613), `0x1bdc0` (inserção ordenada, duplicado −13003), `0x1c180` (remoção, −13001/−13002), `0x17410`/`0x175a0` (sequência completa adicionar/remover), `0x210dc0` (PID→nome), `0x212b00` (notificação, sem callback −4065), ops do monitor **3=app adicionada, 4=app removida, 5=primeiro consumidor, 6=último consumidor**. Residual: caminho de falha de `0x178a0`.

### OL-10 — (83) papéis dos 3 slots (item 1191, Nível B / DESCOBRIR, 95%, por inteiro)

Slot 0 = cópia de formato, slot 1 = estado + 4 mutexes, slot 2 = dois processadores locais A/B (`+0x3b8`/`+0x618`); a qualidade é um espelho só-de-escrita (9 ocorrências no censo, só cópias; o consumidor ao vivo é a cadeia de presets); `0x12cd70` bloqueia os 4 mutexes via `0x12a540` (ordem fixa 0→3) e liberta-os **na MESMA ordem** (C367 — correcção a uma nota anterior); o 2.º contentor provado como processador B (usado por `0x12b5b0` BackgroundSourceSwap e `0x12ec50`, este último só quando `sessão+0x278 != 0`). **(83) RESOLVIDA** — o item 1122 vira por inteiro.

### OL-11 — (72) constante 5.0 + segundo escritor do desc48 (item 1192, Nível B / DESCOBRIR, 85%, por inteiro)

Constante `_DAT_180245be8` = **5.0**; **segundo escritor do desc48 descoberto** (`0x122460`, gémeo de `0x125c70`, rácio via helper `0x122200`, idioma unsigned double→u64 com 2^63) (C366); leitores confirmados; bytes sem leitor: `+0x00`/`+0x04`/`+0x08`/`+0x0c`/`+0x28`/`+0x2c` (residual R48, com Q4-4).

### OL-12 — D-L8-1 filler (item 1193, Nível A / DESCOBRIR, 95%, por inteiro)

O filler é o `memcpy` de 0xF3C B (15×260 B) da **tabela OTA estática** no reconcile `0x126460` (`target+0x128=1`, `target+0x129` = blob); o flag do gate `local+0x1c8` é posto a 1 pelo ctor `0x1212c0` (`0x1214ad`, única ocorrência na DLL) — **o gate está sempre aberto**; slots 1/4/7/8/14 = GreenScreen, FaceTrack/Vignette, Denoising, GazeWarp/VideoSuperRes, Relighting; cópia rasa segura por construção (tabela estática + free cru de 0x1068 B sem destructors). **D-L8-1 RESOLVIDA em substância** — o item 1143 vira por inteiro. Residuais: scan OTA → slots, 228 B por slot, natureza da inicialização estática.

### OL-13 — EF-4, helpers do fio dos olhos (item 1194, Nível B / DESCOBRIR, 60%, parcial)

`0x13ce60` sincroniza 3 vectores de 8 B antes do Run; `0x19d0d0`/`0x19e650` são setters por nó por despacho virtual (~5,5 KB cada), com gates `+0x21c`/`+0x24c`; a semântica completa precisa de Ghidra (residual R48).

### OL-14 — (80)/1100 facto registado (item 1195, Nível D / CONFIRMAR, parcial)

`nvARPose.dll` ausente (R46); DESCONHECIDO por regra de parada — facto registado, não atacado.

**Correções do OLHOS à R46:** desc48 tem DOIS escritores (C366); unlock em `0x12cd70` na mesma ordem do lock (C367); offsets das 5 strings do blob corrigidos (base target+0x129: `+0x22d`→slot 1, `+0x539`→slot 4, `+0x845`→slot 7, `+0x949`→slot 8, `+0xf61`→slot 14) (C368).

**Problemas do OLHOS:** erro inicial de mapeamento VA→fileoff contaminou as primeiras leituras de strings — corrigido com parser PE próprio; a função `0x118c08` (msasn1/cryptnet, media protegida) foi lida por engano e identificada como tal; o censo de offsets é ruidoso; residuais menores: caminho de falha de `0x178a0`, função `0x7ce0` na vcam (3.º leitor de `+0x19c0`) por identificar, interior de `0x12a6b0` por ler.

**Traduções CPU (6 entradas):** R47-OL-1 (validar a qualidade na entrada), R47-OL-2 (registo de consumidores por PID), R47-OL-3 (listas do tracker com mutex + reconciliação), R47-OL-4 (duplo buffer A/B + ordem fixa de locks), R47-OL-5 (proporção ×5.0 com um só ponto canónico de inicialização), R47-OL-6 (loader copia a tabela de modelos no arranque com flag de presente).

---

## §7 — GRAFO (escritor de `handle+0x1a8`, chave `+0x1c`, OL-3)

Fonte: `rodada47/R47-GRAFO.md` (39.005 B, 215 linhas, 12 itens GR-1–GR-12). Ghidra não foi preciso.

### Alvo 1 — Escritor de `handle+0x1a8` (itens 1196–1202, RESOLVIDO, 100% escritores/uso, 95% semântica do valor)

- **GR-1 (item 1196, Nível B / DESCOBRIR):** o handle é o **singleton global estático `DAT_1802c4620`** (acessor `0x125b70`); só 4 funções tomam o seu endereço, o que permite enumeração exaustiva dos escritores.
- **GR-2 (item 1197, Nível B / CONFIRMAR):** o ctor `0x133b20` põe `+0x1a8 = 0`.
- **GR-3 (item 1198, Nível B / CONFIRMAR):** o teardown `0x134290` ("CUDA stream clear") põe `+0x1a8 = 0` só quando `+0x1d0 != 0`.
- **GR-4 (item 1199, Nível A / DESCOBRIR):** o worker por quadro `0x1286a0` escreve `+0x1a8` (`0x128840: mov %rbx,0x1a8(%rax)`, depois de pop com timeout de 300 ms e `*(processador+0x108) != 1`).
- **GR-5 (item 1200, Nível A / DESCOBRIR, 95%):** o valor é o **`NvCVImage*` do quadro que o worker está a processar** (a imagem CPU persistente do QueueManager, provado pela cadeia pop `0x1322e0` + enqueue `0x12caa0`).
- **GR-6 (item 1201, Nível A / CONFIRMAR):** o commit `0x134470` usa-o como **fonte de fallback**.
- **GR-7 (item 1202, Nível B / CONFIRMAR):** todos os candidatos da R46 (`0x125970`, `0x129510`, `0x146450`, destinos do commit) eliminados por prova.
- **D-L7-1 (escritor de `handle+0x1a8`) RESOLVIDO** — o item 1158 vira por inteiro.

### Alvo 2 — Chave `+0x1c` da árvore (itens 1203–1206, RESOLVIDO, 100%)

- **GR-8 (item 1203, Nível B / DESCOBRIR):** a árvore é um **`std::map<int posição, int stageId>`** (red-black MSVC, nó de 0x28 B, `_Myval` em `+0x1c`) no graphMgr (`+0xf8` cabeça / `+0x100` `_Mysize`).
- **GR-9 (item 1204, Nível B / DESCOBRIR):** a **chave é a posição sequencial de montagem** (0, 1, 2, …), atribuída pelo contador corrente de montagem `0x143190` e inserida por `0x13d470` a partir de `0x140670`/`0x141280`; o valor é o stageId.
- **GR-10 (item 1205, Nível B / CONFIRMAR):** o despachante `0x144520` percorre posições `0..N−1` (N = `graphMgr+0x108`) e resolve cada stage por FNV-1a no unordered_map gémeo (hashes dos 9 ids verificados por cálculo em Python).
- **GR-11 (item 1206, Nível A / DESCOBRIR):** o ctor do graphMgr `0x13ee20` prova a propriedade e que **`+0x108` NÃO é `_Mysize`** (é um contador próprio).
- **Correções:** o finalizador `0x14d110` NÃO constrói a árvore (R46) (C369); o mapa "nome do efeito → caminho do modelo" está em **nó+0xf0, não graphMgr+0xf0** (R44-L5 — provado pelo prólogo de `0x144d80`: `rsi` = nó) (C370).

### Alvo 3 — OL-3, sítio de construção do graphMgr, lado .node/JS (item 1207, Nível A / DESCOBRIR, 90%, parcial)

**"graphMgr" não existe no lado JS/`.node`** (0 ocorrências em `node_dis.txt` e no JS; só nos nossos relatórios). O `.node` resolve 7 exports por GetProcAddress preguiçoso (85 chamadas via IAT `0x180108078`; nomes lidos directamente do `.node`: `"NVMXNCLT_SetObject"`, `"NVMXNCLT_InitializeMaxineThinClientCore"`). Cadeia: JS → métodos NAPI → função apply `0x5711a` (Initialize) + dreno da fila SetObject `0x573f0` → wrapper `0x502e0` (29 sítios; ex. objId 38, 16 B) → export `0x9ab0` → setter interno `0x5b170` (**só guarda a configuração — 0 chamadas a push/reconcile, provado por contagem**) → 1.º push → dreno `0x12f220` → `0x12f330` → `0x128fb0` → **reconcile `0x126460`, que constrói preguiçosamente o graphMgr (`0x13ee20`) e monta o grafo (`0x143190`)**. O 1 parcial: o nome exacto do método NAPI que alimenta a fila SetObject — precisa de Ghidra no init do `.node` + desofuscação do `main.js` (R48-3). **D-L7-1 (OL-3) RESOLVIDO em substância** — o item 1158 vira por inteiro (mesmo item que o alvo 1; as duas metades da pergunta fecham juntas).

**Problemas do GRAFO:** bug de intervalo na extracção de chamadas de `0x5b170` (0x5b170+7644 = 0x5cf4c, não 0x5cf4) devolveu 0 chamadas — detectado e corrigido; dois `sed` falharam com VA malformado e foram recuperados; a tabela de métodos do `.node` usa relocações, o que bloqueia a identificação directa do descritor NAPI sem Ghidra (R48-3).

**Residuais R48 (6):** R48-1 significado de `processador+0x108`; R48-2 escritores de `handle+0x00` e de `+0x1d0=1`; R48-3 nome exacto do método NAPI (parcial); R48-4 ramo especial dos objIds {24, 46, 61}; R48-5 papel de `0x12cd70`/`0x12ec50` como gatilhos de reconcile; R48-6 contagem inicial de buckets do unordered_map.

**Traduções CPU (8 entradas):** R47-GR-1 (handle global do quadro corrente), R47-GR-2 (teardown põe o ponteiro a 0 antes de libertar), R47-GR-3 (worker actualiza o ponteiro logo a seguir ao pop), R47-GR-4 (guardar o ponteiro da imagem CPU convertida), R47-GR-5 (fallback do commit), R47-GR-6 (mapa ordenado posição→stageId), R47-GR-7 (gestor nasce com mapas vazios e contador próprio), R47-GR-8 (construção preguiçosa no primeiro push/reconcile).

---

## §8 — OTA (HRESULT da fase `exe`, nome de `0xffffe2b1`, efeitos 20/21)

Fonte: `rodada47/R47-OTA.md` (277 linhas, 32.288 B). Ghidra: import + análise completa do NVI2.dll em 587 s (`Analysis succeeded`, `Save succeeded`); 2.ª passagem `-noanalysis` em 15 s; descompilações em `rodada47/ghidra/r47ota_invokephase.txt` (696 linhas) e `r47ota_invokephase2.txt` (342 linhas); evidência em `rodada47/ev/`.

### OT-2a — HRESULT da fase `exe` sem `onError` (itens 1208–1209, Nível B / DESCOBRIR, 85–90%, por inteiro)

Descompilação completa de InvokePhase (`0x1010f210`), Estimate (`0x1010ee50`), cabeça de InvokeApp (`0x10111410`), runner CreateProcessW (`0x102ee0a0`), helper GetExitCode (`0x102ef290`), mais `InvokePhaseOnInstallClose` (`0x1010f6c0`, novo) e init (`0x101129f0`). **(92) RESOLVIDA** — o item 1165 vira por inteiro.

- **Item 1208:** o HRESULT da fase `exe` sem `onError` é **`0xe0e00000`** (throw em `CNVAppPhase::InvokePhase`, NVAppPhase.cpp linha 375). Tabela HRESULT-por-ramo completa no relatório: falha de exit code → `0xe0e00059` (return de InvokeApp, não throw); falha de CreateProcessW → E_FAIL `0x80004005`; falha de GetExitCodeProcess → E_FAIL; falha/timeout do Wait → `0xe0e0001e`; handle 0 → `0xe0e00000`.
- **Item 1209:** **não existe conversão exit-code→HRESULT em lado nenhum** — o exit code cru é comparado com a lista `CNVAppSuccessCode` (C377). **Achado estrutural:** `onError` só é validado em InvokePhase, nunca consumido — a decisão fail/ignore vive no motor do instalador (COM, slot 14). Domínio completo do enum `CConfigOnErrorEnum` = {`failInstall`=0, `fail`=1, `ignore`=2} (C375 — correcção à R46, que só listava 1/2); `onError` ausente → defeito 0 → throw `0xe0e00000`. Correções: atribuição confirmada — `0x1010f210` é InvokePhase, `0x1010ee50` é Estimate (C371); `InvokePhaseOnInstallClose` (`0x1010f6c0`) mapeado — exige this+0x30==4 e onError==1; chama InvokeApp com (1,1,1) (C376).
- **Ressalva honesta (85–90%, não 100%):** a ligação "ausente→0" não aparece como imediato em `XmlAttribClassInfo`; o defeito 0 é inferido do serializador (omite o atributo quando 0) + zero-init; o ramo 0→`0xe0e00000` está provado a 100%; a identificação do enum de InvokePhase como `onError` é forte (~85%) mas não 100%: o parser da R46 lê-o via vtable+`0x34`, InvokePhase via vtable+`0x20`→`0x2c`. O ciclo do motor do instalador (chamador do slot 14 + decisão fail/ignore) não foi isolado — `mov 0x38(%reg)` tem 381 ocorrências, padrão demasiado genérico; precisaria de xrefs Ghidra sobre a vtable (R48). A cauda de InvokeApp não foi descompilada como uma só função (o Ghidra partiu-a por SEH); o fluxo foi estabelecido por asm directo.

### OT-4e — Nome de `0xffffe2b1` (itens 1210–1211, Nível B / DESCOBRIR)

- **Item 1210 (parcial):** **DESCONHECIDO** por regra de parada — nenhuma fonte pública nomeia `0xffffe2b1` (os docs Maxine listam nomes sem valores; `NvCV_GetErrorStringFromCode` vive numa DLL OTA fora do payload). Censo `0xffffe2xx`: `0xffffe250` ×24, `0xffffe2b1` ×18, `0xffffe2a8` ×18, `0xffffe2ae` ×12, `0xffffe2af` ×8, `0xffffe2b2` ×7, `0xffffe2a7` ×5, `0xffffe2ab` ×4, `0xffffe2ad` ×2, `0xffffe2aa` ×2, `0xffffe2a6` ×2, resto ×1.
- **Item 1211 (por inteiro):** novo membro estabelecido — **`0xffffe2a6`** = acção==3 (efeito não suportado), 100% (C374).

### OT-5d — Identidade dos efeitos 20/21 + campo +24 (itens 1212–1214, Nível B / DESCOBRIR)

- **Item 1212 (parcial):** identidade 20=VSR / 21=VFG indicada a ~90% (chaves 0x1000/0x2000 = flags do `.node`; FAQ oficial confirma os requisitos Ampere/Ada).
- **Item 1213 (por inteiro):** domínio `arch` a 100% ({Turing 0x160, Ampere 0x170, Ada 0x190, Blackwell 0x1b0}).
- **Item 1214 (parcial):** campo +24 DESCONHECIDO no nome; hipótese série GeForce (30/40) a 70–75%.
- **Correções:** trio = {action, tensorCores, arch} (ordem trocada na R46) (C372); "7, 14, 13" são chaves do mapa de fallback (effect ids), não contagens de trios (C373).

### EF-1/EF-2/(80) — Re-verificados (item 1215, Nível D / CONFIRMAR, parcial)

Zero `nvARPose.dll` no workspace e no instalador — re-verificado e registado sem re-ataque, como ordenado.

**Tradução CPU (1 entrada):** R47-OT-1 (distinguir falha tolerável de falha fatal no instalador; nunca converter exit code em HRESULT).

---

## §9 — PERGUNTAS ((6), (8), (17), (31), (48), (80))

Fonte: `rodada47/R47-PERGUNTAS.md` (557 linhas, 40.961 B; 38 ficheiros de evidência em `rodada47/evidence/`, incluindo os 5 PTX e os 5 cubins ELF extraídos, a tabela descodificada do `main.js` e o inventário de símbolos).

### (8)/chave 60 — RESOLVIDA (item 1216, Nível B / DESCOBRIR, 100%)

O evento de performance é **`('WarmLaunch', warmBootUpTimeInMS, 'ms')`**. Provado nos dois lados: o `app.asar` foi extraído de raiz (17.860 ficheiros; novo método: header JSON no byte 16) e a tabela de strings ofuscada do `main.js` foi descodificada por execução em Node (**932 entradas**, rotação verificada por 11 descodificações sensatas; `0x383` → `'WarmLaunch'`, única ocorrência de `SendPerfEvent` em todo o asar); o builder do Core `0x429a0` lê exactamente os 3 campos do payload (`s1 @+0x08`, `u32 @+0x10`, `s2 @+0x20`), constrói o evento `NvTelemetry::Maxine::ITelemetry` e regista `"Perf event sent"` (VA `0x1802301b0`, verificado). **Correcções:** fileoff da string `"Perf event sent"` é `0x22edb0`, não `0x22ed70` (R40-B B4) (C378); o veredicto da R46 Q1-6 está **revogado para a chave 60** — a busca da R46 no bundle JS cobriu só a tabela de strings descodificada (onde `SendPerfEvent`/`StopAudioDump` correctamente não estão — são literais directos no código) e não o texto do `main.js`, onde `SendPerfEvent` ocorre ×1; a tabela de 18.665 entradas da R46 é o bundle do renderer, não o `main.js` (932 entradas) (C379). **Armadilha evitada:** o `mov $0x3c,%edx` em `0x18005ac82` (`.node`) é o **tamanho** 60 B do payload tipo 12 (`videoSuperResolution`) para o `operator delete` com tamanho — **não** a chave 60. Registado para não propagar.

### (8)/chave 74 — DESCONHECIDO (item 1217, Nível D / DESCOBRIR, parcial)

23 binários pesquisados por `strings` + grep (20 variantes de padrão): 0 ocorrências fora do Core/`.node`; o JS chama `StopAudioDump()` sem argumentos; não há `global_config.json` no payload nem no asar; os headers públicos (guia do AFX SDK) não documentam `NvAFXPLUGIN_*`. Novo estreitamento: os dumps vão para uma pasta temporária com nomes gerados (`NvBroadcast_AudioDump_microphone_*`). O que resolveria: o `global_config.json` real (chave `av_stream_dump_config`) ou teste vivo (A16).

### (8)/chave 81 — DESCONHECIDO (item 1218, Nível D / DESCOBRIR, parcial)

Os estados 1–6 são numéricos em todo o lado — nenhum nome no Core, no `.node` ou no JS. Novo estreitamento: o objecto de estado do JS tem os campos `sessionId, event, ready, paused, ended, currentTime, duration, frameRevision, hasAudio, hasVideo, teardownFailed, error` (canal IPC `native-media-preview-state`), mas a origem do campo `event` não foi provada. O que resolveria: teste vivo (A16) ou fonte/PDB.

### (17) — DESCONHECIDO por ferramenta (item 1219, Nível D / DESCOBRIR, parcial)

Nenhuma ferramenta CUDA na máquina (verificado por 6 vias: `which`, `dpkg`, `pip`, `find /`, `/opt`, Ghidra sem processador SASS). Avanço genuíno: **parser próprio de `.nv_fatb`** (5 fatbins, 10 entradas, PTX 8.7, sm_52, offsets exactos, 0x3f3e0 B sem sobras) e **inventário ELF completo dos 5 cubins** (78 linhas de símbolos com tamanhos SASS: 2 rotação, ~50 YUV↔RGB, 15 composição, `fastBlur`, vignette). PTX extraído mas 38–60% entrelaçado com binário; `zlib`/`bz2`/`lzma` falham; as constantes `.nv.constant` estão a zeros (valores carregados em runtime). **Tecto absoluto provado: nenhum kernel de warp/gaze no Core** — a matemática do olhar vive no `nvARPose.dll`/modelo. O que resolveria: `nvdisasm`/`cuobjdump` numa máquina CUDA, sobre os cubins extraídos. O paper "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" não foi citado nem usado (não existe).

### (6), (31), (48) — A16-CONFIRMADOS, só registados

Fim da fila, teste vivo no PC do Tony. 0 novas análises, como ordenado.

### (80) — Só registado, não é alvo

Interior do efeito; depende do `nvARPose.dll` (decisão do Tonny, A8).

**Testado (números):** 23 binários por `strings` + grep (20 variantes): só o Core (13) e o `.node` (22) têm ocorrências; 0 em NVI2.dll, NVI2UI.dll, NVPrxy64.dll, NvInstallerUtil.dll, MaxineThinClientExt.dll, NvBroadcastMCP.exe, NvTelemetry64.dll, `NVIDIA Broadcast.exe`, libcurl, psl, utilitário OTA, nvrtxaudcap, filtros da câmera, opencv, ffmpeg, libcrypto/libssl, MSVCRTExt, instalador. Asar: header JSON 4.724.563 B, 17.860 ficheiros; contagens exactas — `SendPerfEvent` ×1, `StopAudioDump` ×1, `StartAudioDump` ×1, `SendClickEvent` ×3, `SendMcpEvent` ×1, `SendStreamDeckEvent` ×1, `NativeMediaPreview` ×83. Builder `0x429a0`: 597 B; log `"Perf event sent"` verificado (fileoff `0x22edb0`, VA `0x1802301b0`); logs da chave 74 verificados (VAs `0x180233178`/`0x180233198`). `.node`: 57 nomes de métodos (`0x126f00–0x1273b8`); refs `lea` — `StopAudioDump` 1× (`0x18005597f`), `SendPerfEvent` 0×, `"NativeMediaPreview | "` 1×. Fatbin: 5 fatbins / 10 entradas; 5 cubins ELF válidos; 78 linhas de símbolos; PTX 38–60% não-imprimível; constantes a zeros.

**Resumo PERGUNTAS:** 1 pergunta resolvida ((8)/60), 2 estreitadas a DESCONHECIDO com regra de parada ((8)/74, (8)/81), 1 bloqueada por ferramenta com inventário completo ((17)), 4 só registadas ((6), (31), (48), (80)). Níveis: B 1, D 3. Tipos: DESCOBRIR 3, CONFIRMAR 1. Correcções propostas: 2 (C378, C379).

**Traduções CPU (1 nova + 1 por referência):** R47-PQ-1 (evento de performance com contrato (nome, valor, unidade)); por referência R47-PQ-2 (lookaway: intervalo aleatório 1–600 s, padrão 250, offset 0–10, padrão 5 — já está no R46-EF-3 [ ] acima).

---

## §10 — RING (init/GUIDs, `0x159a0`, `local_176`, escritores, 4.º mapeamento)

Fonte: `rodada47/R47-RING.md` (34.527 B, md5 `2f914f2d21af0a05616306997766fe28`; evidência Ghidra `rodada47/ghidra/r47ring_core_dec1.txt`, 35.346 B). Ghidra: 1 corrida headless (`-noanalysis`, projecto já analisado), ~15 s, exit 0, **9/9 funções** descompiladas (`0xd65c0, 0xd6920, 0xd7030, 0xd7090, 0xd75e0, 0xd7770, 0xd95e0, 0xd97c0, 0xd9d30`). Os 5 itens do escopo fechado RESOLVIDOS.

### RI-1 — Init `0x78950` / GUIDs / override (item 1220, Nível A / DESCOBRIR, 95%, por inteiro)

Mutex **recursivo MSVC + latch `0x78940`** (não `call_once`) (C380); mapa de 16 apps com GUIDs ARGB32/RGB32/RGB24 e flags (C381 — os GUIDs da tabela estática estão a zero no ficheiro e são preenchidos no load a partir de .rdata). **Novo nesta rodada, a aritmética do override em `0xe780`:** o gate só vale para o OBS (`obs64`/`obs32`, byte `+4`=1); `esperado_h = (obj+0x58 − obj+0x50) × obj+0x1880`; se só o sinal de `biHeight` diferir → log `"Apps requested format does not honor height multiplier.Overriding flip_y."` e marca `+0x187c=1` (flip vertical forçado).

### RI-2 — `0x159a0` (item 1221, Nível A / DESCOBRIR, 100%)

É **`CopyFromSharedSurface`** (string de log); o anel chama-se **"swapchain" com "slots"** (C388). 4 caminhos: 32+flip (memcpy linha a linha com flip), 32 sem flip (um só memcpy), 24+flip e 24 sem flip (conversão 32→24 pixel a pixel, descarta o alfa, sem troca BGR↔RGB); formato fora de 32/24 → sem cópia, retorno 0. Seqlock com **2 tentativas**; retornos 0 / −3 / −0x26a / −0x25e. **D-L7-5 RESOLVIDA** — o item 1139 vira por inteiro. Nota: formato fora de 32/24 bpp devolve 0 sem copiar — quadro vazio/silencioso em vez de erro (comportamento do filtro, não problema do mapa).

### RI-3 — `local_176` (`0x8ed40`) (item 1222, Nível B / CONFIRMAR, 100%)

`local_176 = (wrapper+0x1c8 < struct+0x28)` em `0x8f140–0x8f149`. **Polaridade: `==1` → notificação `0x8471` SUPRIMIDA** (há uma mudança pendente); `==0` → o gate prossegue para `0x905c0`. Gate de 4 booleanos mapeado por inteiro. **(94) RESOLVIDA** — o item 1137 vira por inteiro.

### RI-4 — Escritores `+0x1d0`/`+0x2d0`/`+0x10`/`+0x14` (item 1223, Nível B / CONFIRMAR, 100%)

`+0x10`/`+0x14` = tamanho do nome, só ctor+dtor. `+0x1d0` = flag "dead" (ctor=0, dtor=1, `0xd7030`=1; o handler devolve −4 se dead) (C382 — `+0x1d0` TEM escritores não-ctor: dtor `0xd6920`, `0xd7030`). `+0x2d0` = tecto da posição `+0x1b8`, só o ctor escreve (=0; na prática desactivado). **(93) RESOLVIDA** — o item 1136 vira por inteiro. Correcção C383: `0x90de0` é `.node` (wrapper), não sessão Core.

### RI-5 — 4.º mapeamento SHM M4 (item 1224, Nível A / DESCOBRIR, por inteiro)

Criação em `0x211200` via wrapper **`0x210130`** (não `0x10130`) → `0x20d800` (C384, C385). **Correcção maior (C386): o "SHM" não é um mapeamento de ficheiro nomeado — é um ficheiro em `%LOCALAPPDATA%`** (`SHGetSpecialFolderPathW`, CSIDL 0x23) aberto por `CreateFileA` dos dois lados e mapeado por `CreateFileMappingA` — **`OpenFileMappingA` não existe em nenhum dos dois binários**. M4: 0x818 B, zeros na criação; canal de mensagens com 2 regiões de 1 KB, comprimentos em `+0x10`/`+0x414` (limite 256 B), locks interlocked + refcount. O consumidor abre-o em `0x163d0` com `GENERIC_READ|GENERIC_WRITE`; conf: `+0x18d4`=M1, `+0x18f8`=M3, `+0x191c`=M4; M2 (GUID fixo) não é publicado. Correcção C387: `0xd7770` NÃO escreve `sessão+0x10` — escreve `sessão+0x270..0x2f0`.

**Testado (números):** tabelas de importação verificadas por PE: vcam `CreateFileA` (`0x180058080`), `CreateFileMappingA` (`0x180058128`), `MapViewOfFileEx` (`0x1800580f8`), `SHGetSpecialFolderPathW` (`0x1800582e0`); Core `CreateFileA` (`0x1802290b8`), `CloseHandle` (`0x180229220`), etc. **0 ocorrências de `OpenFileMappingA`** nos dois binários.

**Problemas do RING:** RAM muito curta (~126 MB livres); o Ghidra só correu porque nenhuma outra instância estava activa e o projecto já estava analisado (`-noanalysis`, heap 512 MB). Dois endereços da sessão anterior estavam errados e foram corrigidos aqui: o wrapper M4 é `0x210130` (não `0x10130`) e o citado `0x10152` era `0x210152`.

**Residuais R48 (11):** R48-1…R48-11 — payload do M4; abertura do M3 pelo consumidor; escritores de `+0x1880`; consumidor de `+0x187c`; origem do tecto `+0x2d0`; entre outros (ver relatório). Prioridade sugerida: R48-10 (abertura do M3 pelo consumidor) e R48-9 (payload do M4) fecham o mapa do anel; R48-1/R48-2 (multiplicador `+0x1880` e flag `+0x187c`) servem mais o nosso programa (flip vertical por app).

**Traduções CPU (5 entradas):** R47-RI-1 (subtipo por app + flip), R47-RI-2 (4 caminhos de cópia da superfície partilhada), R47-RI-3 (seqlock com 2 tentativas), R47-RI-4 (gate de notificação), R47-RI-5 (memória partilhada por ficheiro em %LOCALAPPDATA%).

---

## §11 — Correções C353–C388 (36)

| # | Frente | Correcção |
|---|--------|-----------|
| C353 | KE | Pares são RGB↔RGBA / BGR↔BGRA; RGBA-vs-BGRA é 6 vs 7 (canal: 4=RGB, 5=BGR, 6=RGBA, 7=BGRA). |
| C354 | KE | Nem o SASS distinguiria R de B em composite/blend (operações simétricas); o que decide a ordem é a tabela de offsets / despacho por nome. |
| C355 | Q1 | `0x1f85d0` lê MF_MT_SUBTYPE, não MAJOR_TYPE. |
| C356 | Q1 | Slot `+0xa8` = SetUINT32, não SetUINT64. |
| C357 | Q1 | Slot `+0x108` = ActivateObject; IMFAttributes tem 30 métodos, não 29. |
| C358 | Q1 | Candidatos R46 ao escritor do CUstream (`0x3b41a`, `0x99f47`) refutados; escritor real é `0x136910` (Create em T+0x1c8). |
| C359 | Q1 | O CUstream não vive num objecto único em `+0x168` — há 4 streams distintos (T+0x1c8, O+0x1c0, A+0x168, rbx+0x478). |
| C360 | Q2 | A cópia de 5 qwords NÃO transporta o `+8` estático — o `+8` é copiado como dword em `0x521c2–0x521c6` (reg+0x30) e `0x522d2–0x522d6` (pedido+0x1fc); no builder `0x5c560` o `+8` é só comparado. |
| C361 | Q3 | Escritor de `nó+0x18 ≠ 0` é o Setup (virtual `+0x10`) de cada efeito. |
| C362 | Q3 | Layout do stage (0x148 B, ctor `0x13ed00`): {CUstream @+0x00; vector<NvMaxineNode*> @+0x08..0x18; NvCVImage @+0x20; NvCVImage @+0x60; …}. |
| C363 | Q3 | Leitores de `+0x18` — acrescentar Blur Setup (cópia para `nó+0x448` + entrega ao motor em `nó+0x2c8`) e GazeWarp Setup (entrega a `0x155290` com `nó+0x150`). |
| C364 | Q4 | Os LOCK()/UNLOCK() do Ghidra nas funções da sessão NÃO são mutexes — são xchg atómico sobre bytes de flag (`+0x100`/`+0x278`/`+0x279`/`+0x27a`). |
| C365 | Q4 | `0x13ff10` não é um lock — é a limpeza da lista em `+0xf8` (liberta nós, `+0x100` = 0). |
| C366 | OLHOS | desc48 tem DOIS escritores (`0x125c70` e `0x122460`), não só `0x125c70`. |
| C367 | OLHOS | Ordem de unlock em `0x12cd70` é a MESMA da de lock (0→3: `+0x228`, `+0x138`, `+0x188`, `+0x1d8`), não inversa. |
| C368 | OLHOS | Offsets das 5 strings do blob (base target+0x129): `+0x22d`→slot 1, `+0x539`→slot 4, `+0x845`→slot 7, `+0x949`→slot 8, `+0xf61`→slot 14. |
| C369 | GRAFO | O finalizador `0x14d110` NÃO constrói a árvore (zero referências a `+0xf8`/`+0x108`). |
| C370 | GRAFO | O mapa "nome do efeito → caminho do modelo" está em nó+0xf0, não graphMgr+0xf0 (R44-L5). |
| C371 | OTA | `0x1010f210` é InvokePhase, `0x1010ee50` é Estimate (atribuição confirmada). |
| C372 | OTA | Trio do filtro `0x90f60`: trio[1] = tensorCores mínimos, trio[2] = arch (ordem trocada na R46). |
| C373 | OTA | "7, 14, 13" são chaves do std::map de fallback (effect ids), não contagens de trios. |
| C374 | OTA | `0xffffe2a6` estabelecido — devolvido quando acção==3 (efeito não suportado). |
| C375 | OTA | `CConfigOnErrorEnum` tem 3 valores {failInstall=0, fail=1, ignore=2} — a R46 só listava 1/2. |
| C376 | OTA | `CNVAppPhase::InvokePhaseOnInstallClose` (`0x1010f6c0`) mapeado (exige this+0x30==4 e onError==1; chama InvokeApp com (1,1,1)). |
| C377 | OTA | `CNVAppSuccessCode` identificado como o objecto dos códigos de saída esperados. |
| C378 | PERGUNTAS | Fileoff da string "Perf event sent" é `0x22edb0`, não `0x22ed70` (R40-B B4). |
| C379 | PERGUNTAS | Veredicto da R46 Q1-6 revogado para a chave 60 — os literais estavam no asar (`SendPerfEvent` ×1 em `main.js`); mantém-se DESCONHECIDO para 74 e 81. A tabela de 18.665 entradas da R46 é do bundle do renderer, não do `main.js` (932 entradas). |
| C380 | RING | `0x78950` é mutex recursivo MSVC + latch `0x78940`, não `std::call_once`. |
| C381 | RING | GUIDs da tabela estática a zero no ficheiro, preenchidos no load a partir de .rdata (ARGB32/RGB32/RGB24). |
| C382 | RING | `+0x1d0` TEM escritores não-ctor (dtor `0xd6920`, `0xd7030`). |
| C383 | RING | `0x90de0` é `.node` (wrapper), não sessão Core. |
| C384 | RING | O 4.º mapeamento É criado em `0x211200` (via `0x210130` → `0x20d800`). |
| C385 | RING | O wrapper é `0x210130`, não `0x10130`. |
| C386 | RING | Os "SHM" são ficheiros em %LOCALAPPDATA% abertos por CreateFileA; não há `OpenFileMappingA` em nenhum dos dois binários. |
| C387 | RING | `0xd7770` NÃO escreve `sessão+0x10` — escreve `sessão+0x270..0x2f0`. |
| C388 | RING | `0x159a0` chama-se CopyFromSharedSurface; o anel chama-se "swapchain" com "slots". |

---

## §12 — Checklist (31 entradas novas [ ] + 1 por referência)

Secção "Traduções CPU (Rodada 47)" acrescentada ao `CHECKLIST_NOSSO.md` (canónico + 2 espelhos, md5 verificados — ver §16). Distribuição: KE 2, Q1 1, Q2 1, Q3 1, Q4 5, OLHOS 6, GRAFO 8, OTA 1, PERGUNTAS 1, RING 5; + 1 por referência (lookaway → R46-EF-3).

**Parciais antigos que viraram por inteiro (11):** 1103 ((12) — ambiguidade `+0x1c8`), 1104 ((63) — extracção media-type), 1122 ((83) — papéis dos 3 slots), 1123 ((72) — censo dos descritores), 1131 (KE-1a — kernels só-registados), 1136 ((93) — escritores `+0x1d0`/`+0x2d0`/`+0x10`/`+0x14`), 1137 ((94) — polaridade de `local_176`), 1139 (D-L7-5 — GUIDs + `0x159a0`), 1143 (D-L8-1 — filler), 1158 (D-L7-1 — escritor de `handle+0x1a8` + sítio de construção do graphMgr), 1165 ((92) — HRESULT da fase `exe`).

**Ficam parciais:** 1106 ((8) — chave 60 resolvida, 74/81 ainda DESCONHECIDO), 1111 ((17) — fatbin mapeado, ainda sem toolkit), 1145 ((107) — lado Core fechado, interior ainda DESCONHECIDO), 1166 ((103)), 1167 ((99) — `0xffffe2a6` estabelecido, nome de `0xffffe2b1` por fechar), 1125/1126/1127 (EF-1/EF-2/EF-3), 1101/1118/1124 (A16), 1170, 1178, 1179, 1188, 1194, 1195, 1207, 1210, 1212, 1214, 1215, 1217, 1218, 1219 (novos parciais desta rodada).

---

## §13 — Triagem do §0(f), 8 desconhecidos, gaps

**Triagem das 107 perguntas do §0(f) após a R47: 79 resolvidas, 25 estreitadas, 3 abertas.** Antes da R47: 72 resolvidas, 30 estreitadas, 5 abertas. Resolvidas nesta rodada (7, todas de estreitadas): (63), (12), (83), (92), (93), (94), (72). Estreitadas de abertas (2): (8) — chave 60 resolvida, 74/81 DESCONHECIDO com o que resolveria; (17) — fatbin mapeado + ELFs inventariados + tecto absoluto (nenhum kernel de warp/gaze no Core), bloqueada por ferramenta. **Abertas (3): (6), (31), (48) — todas A16 (teste vivo, fim da fila).**

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Detalhe do estreitamento desta rodada: #2 (resolução do `nvbcast_ar_gw` localizada; nome de `0xffffe2b1` e campo +24 por fechar); #3 (GazeDirection por documento; interior do modelo por fechar); #4 (cadeia commit → pós-processo → transferência → callback fechada; `handle+0x00` e `+0x1d0=1` por fechar); #6 (comportamento do lookaway por documento; o que o efeito faz com EnableLookAway por fechar); #8 (tabela de áudio corrigida + API NGX privada; nomes dos estados 1–6 e config de dump por fechar).

**Gaps G1–G22:** 10 fechados, 6 parciais, 4 abertos, 2 limites permanentes — inalterados em número. G22 avançou de novo (executor de fases do NVI2.dll dissecado); G13 estreitado (GUIDs de subtipo resolvidos); G14 estreitado (papéis dos 3 slots + leitores da qualidade fechados); G15 intacto (interior do efeito); G19 inalterado em substância (0xffffe2a6 estabelecido, nome de `0xffffe2b1` por fechar).

**Níveis (56 itens novos):** A 16, B 36, C 0, D 4. **Tipos:** DESCOBRIR 48, CONFIRMAR 8. **Confirmação:** 42 itens a 100% (prova no binário); 14 parciais entre 60% e 95% (1170 a 90%, 1178/1179 DESCONHECIDO, 1188 Core 100%/interior DESCONHECIDO, 1194 a 60%, 1195 DESCONHECIDO, 1207 a 90%, 1210 DESCONHECIDO, 1212 a ~90%, 1214 a 70–75%, 1215 re-verificado, 1217/1218 DESCONHECIDO, 1219 bloqueado por ferramenta).

---

## §14 — Problemas e limitações

1. **RAM muito curta durante toda a rodada** (~126–165 MB livres). java/7z presentes (sem reinstalação desta vez). Ghidra só correu em 2 frentes (RING: 1 corrida `-noanalysis`, ~15 s, 9/9 funções; OTA: análise completa do NVI2.dll, 587 s). As outras 5 frentes (Q1, Q2, Q3, Q4, PERGUNTAS) não precisaram de Ghidra — análise estática apenas. Nenhuma frente foi morta por SIGTERM nesta rodada.
2. **O `/tmp` não causou perdas** — todas as frentes guardaram cópias persistentes em `rodada47/` (lição da R46 aplicada).
3. **Dois endereços da sessão anterior estavam errados** e foram corrigidos no RING (wrapper M4 `0x210130`, não `0x10130`; `0x10152` era `0x210152`).
4. **Erro inicial de mapeamento VA→fileoff no OLHOS** contaminou as primeiras leituras de strings — corrigido com parser PE próprio; a função `0x118c08` (msasn1/cryptnet, media protegida) foi lida por engano e identificada como tal.
5. **A síntese herdou o §0 do índice desactualizado da R46** — as alíneas (a) e (b) ainda estavam no estado da R45 (1052 itens, C1–C328). Corrigido nesta síntese: (a) e (b) actualizadas para o estado R47 (1176 itens, C1–C388); (d), (e), (f) e (g) actualizadas em conformidade.
6. **Ressalva honesta OT-2a (85–90%, não 100%):** a ligação "onError ausente→0" é inferida do serializador + zero-init; o ramo 0→`0xe0e00000` está provado a 100%; a identificação do enum como `onError` é forte (~85%).
7. **Nada foi testado ao vivo** — A16: não há GPU, tela, webcam ou Windows nesta máquina; os itens de teste vivo (6), (31), (48) ficam no fim da fila.

---

## §15 — Próxima rodada (Rodada 48 — listagem fechada)

1. **KE:** KE-5 90%→100% via tabela `NvCVImage_ComponentOffsets` ou SASS (`nvdisasm`/`cuobjdump`).
2. **Q1:** `0x205e90`; tabela de strings de `0x1fbc40`; cauda de `0x1f2d90`; outros sítios `*0x108`; nomes C++ de S/T/O (só PDB).
3. **Q2:** escritor dos arrays do singleton `+0xb8`/`+0xc0`/`+0xc8`/`+0xd0`; identidade do 5.º qword do registo do builder (a cadeia pára no thunk `0x75b50`).
4. **Q3:** R48-a significado de cada id de camada de saída; R48-b tempo de vida do stream; R48-c 3.º sítio de criação `0x142390`.
5. **Q4:** consumidor ao vivo da qualidade; struct das 5 funções `0x21fxxx` (+0x138); bloqueadores dos mutexes `+0x00`/`+0x50` do descritor; conteúdo dos elementos do vector `+0x218`; 6 bytes sem leitor do desc48 (`+0x00`/`+0x04`/`+0x08`/`+0x0c`/`+0x28`/`+0x2c`).
6. **OLHOS:** OL-13 semântica completa via Ghidra (`0x13ce60`, `0x19d0d0`, `0x19e650`, gates `+0x21c`/`+0x24c`); caminho de falha de `0x178a0`; função `0x7ce0` na vcam (3.º leitor de `+0x19c0`); interior de `0x12a6b0`; D-L8-1 residuais (scan OTA → slots, 228 B por slot, natureza da inicialização estática).
7. **GRAFO:** R48-1 significado de `processador+0x108`; R48-2 escritores de `handle+0x00` e de `+0x1d0=1`; R48-3 nome exacto do método NAPI que alimenta a fila SetObject (Ghidra no init do `.node` + desofuscação do `main.js`); R48-4 ramo especial dos objIds {24, 46, 61}; R48-5 papel de `0x12cd70`/`0x12ec50` como gatilhos de reconcile; R48-6 contagem inicial de buckets do unordered_map.
8. **OTA:** ciclo do motor do instalador (chamador do slot 14 + decisão fail/ignore); cauda do InvokeApp; `0xffffe2b1` a 100% (nome exacto); campo +24 a 100%; identidade 20/21 a 100%.
9. **PERGUNTAS:** (8)/74 (`global_config.json` real — chave `av_stream_dump_config`); (8)/81 (nomes dos estados 1–6); (17) ainda bloqueado por ferramenta (`nvdisasm`/`cuobjdump` numa máquina CUDA).
10. **RING:** R48-1…R48-11 (payload do M4; abertura do M3 pelo consumidor; escritores de `+0x1880`; consumidor de `+0x187c`; origem do tecto `+0x2d0`); prioridade: R48-10 (abertura do M3) e R48-9 (payload do M4) fecham o mapa do anel; R48-1/R48-2 (multiplicador `+0x1880` e flag `+0x187c`) servem mais o nosso programa.
11. **A16 (fim da fila):** (6), (31), (48) — teste vivo no PC do Tony.
12. **(80) interior** — só `nvARPose.dll`/`.trtpkg` (decisão do Tonny, A8). **D-L2-1** — decisão do Tonny sobre OTA (A8); NÃO é alvo de rodada.

---

## §16 — Formato final

**Feito:** 10 frentes completas, cada uma com ficheiro de evidência em `rodada47/`; relatório da rodada escrito; 56 itens novos 1169–1224 (42 por inteiro + 14 parciais); 36 correções C353–C388; 11 parciais antigos viraram por inteiro; 31 entradas novas [ ] + 1 por referência no checklist (3 cópias sincronizadas); mestres sincronizados nas duas pastas e verificados por md5; índice actualizado (sequência 49–1224 completa, 0 em falta); totais consolidados no topo do índice actualizados.

**Testado, com números:** Ghidra RING 9/9 funções descompiladas (~15 s, exit 0); Ghidra OTA análise completa do NVI2.dll em 587 s (`Analysis succeeded`, `Save succeeded`); asar extraído de raiz — 17.860 ficheiros, header JSON 4.724.563 B; tabela de strings do `main.js` descodificada por execução em Node — 932 entradas, rotação verificada por 11 descodificações; 23 binários pesquisados por `strings` + grep (20 variantes) — só Core (13) e `.node` (22) com ocorrências; fatbin — 5 fatbins, 10 entradas, PTX 8.7, sm_52, 0x3f3e0 B sem sobras; 5 cubins ELF válidos, 78 linhas de símbolos; censo `0xffffe2xx` — `0xffffe250` ×24, `0xffffe2b1` ×18, `0xffffe2a8` ×18, resto por ordem decrescente; 0 ocorrências de `OpenFileMappingA` nos dois binários; hashes dos 9 ids FNV-1a verificados por cálculo em Python.

**Não testado e motivo:** nada ao vivo (A16 — sem GPU, tela, webcam ou Windows nesta máquina); (6), (31), (48) no fim da fila; (8)/74 e (8)/81 sem fonte/PDB/schema externo; (17) sem `nvdisasm`/`cuobjdump`; interior do efeito (1100) e (80) sem `nvARPose.dll`/`.trtpkg`; OT-2a a 85–90% (ligação "ausente→0" inferida, não provada a 100%); OL-13 a 60% (semântica completa precisa de Ghidra).

**Problemas:** RAM muito curta (~126–165 MB livres) durante toda a rodada; 2 endereços da sessão anterior errados e corrigidos no RING; erro inicial de mapeamento VA→fileoff no OLHOS corrigido com parser PE; §0 do índice desactualizado da R46 (corrigido nesta síntese).

**Decisão necessária:** nenhuma para fechar esta rodada. D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8) — NÃO é alvo de rodada. Nada ao GitHub nesta rodada (trabalho local apenas, A9).
