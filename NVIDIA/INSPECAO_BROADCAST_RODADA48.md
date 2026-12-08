# INSPEÇÃO NVIDIA BROADCAST — RODADA 48

## §0 — Resumo executivo

**99 itens novos (1225–1323): 74 por inteiro + 25 parciais.** Totais: **1275 itens (1061 por inteiro + 214 parciais)** — 9 parciais antigos viraram por inteiro nesta rodada (1170, 1178, 1179, 1194, 1207, 1212, 1214, 1217, 1219). **47 correções novas (C389–C435).** Checklist: **33 entradas novas [ ] + 1 por referência.**

**Resolvido nesta rodada (o que mais importa):**

- **KE-5 FECHADO a 100%** — terceiro caminho: o PTX embutido é LZ4-block (5/5 descodificados, 68 `.entry` = 68 stubs; PTX 8.7, sm_52) e a função host `0xecb30` constrói a matriz YUV→RGB (BT.601 studio: R `[1.1643835, 0, 1.596027]`, B `[1.1643835, 2.017232, 0]`). Ordem dos canais confirmada: **4=RGB, 5=BGR, 6=RGBA, 7=BGRA**, alfa no byte 3. Tabela `NvCVImage_ComponentOffsets` confirmada **AUSENTE** (0 ocorrências).
- **Q2 fechado dos dois lados** — o thunk `0x75b50` é o `call_js_cb` da threadsafe function "Notification for in mem capture image" (cadeia completa Core → `0x5db50` caso 6 → `0x5d800` → tsfn → builder `0x5c560` → JS); o 5.º qword do registo do builder é o **ponteiro para os bytes da imagem capturada** (`event_data.rawImage`); o escritor dos arrays do singleton **NÃO EXISTE** neste binário (prova negativa exaustiva — arrays são perfis de avatar "baked", leitores mortos/defensivos).
- **Q3 — tempo de vida do stream REVOGADO e refeito** — a R47 errou o VA de `NvAR_CudaStreamDestroy` (`0x1802490f8`, não `0x180248af8` que é `"model"`): o Core **destrói** os streams dos stages no teardown `0x143cc0` (via thunk `0x154f60`, único chamador `0x143e62`), depois de drenar com `cudaStreamSynchronize` (`0x19e4f0`). Tabela dos 9 ids de camada de saída (0–22, 23 presets) + `0x142390` é o stage de pós-processamento criar/revincular.
- **Q4 — qualidade sem consumidor, provado** — censo exaustivo: 115 leituras de `+0x1c` no DLL, **0 de decisão** no aglomerado sessão/processador-local. A qualidade (21 = STREAMING_MEDIUM) é escrita por defeito por 3 construtores e nunca lida para decidir — campo **dormente no Core**. As 5 funções `0x21fxxx` são os caminhos de conclusão-por-erro do file preview worker (tag `[MDFLIO]`); os mutexes `+0x00`/`+0x50` do descritor **nunca são bloqueados** (554 locks + 6 trylocks + 687 unlocks, 0 no descritor); o vector `+0x218` é uma **janela circular de latências por quadro** (tamanho = fps×5, soma acumulada, evento 25 acima de `1000/fps × 1,1`, travão de 2 min); os 6 bytes do desc48 **têm todos leitor** (`0x131e40` — o "sem leitor" da R46 fica refutado).
- **OLHOS — OL-13 a 100%** — `0x13ce60` é a **barreira de sincronização pré-Run entre streams CUDA paralelos** (evento por stream, `cudaEventDisableTiming`, trace por API com gates `+0x21c`/`+0x24c` = `id×4`); `0x12a6b0`/`0x12a540` são `std::try_lock`/`std::lock` do MSVC para 4 mutexes; `0x7ce0` (vcam) é negociação de formato DirectShow (tabela 2D [resolução × formato], 12 resoluções, default 640×360@30fps); `0x178a0` falha por **throw C++**; `0x159a0`/`0x161f0` = triple-buffer com **seqlock por slot**; `0x16160` é o accessor lazy do **singleton consumidor** (GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715`), não um destructor.
- **GRAFO — o nome exacto é `CoreCommApi`** — cadeia completa JS → dispatcher `0x71af0` → `0x5bae0` → `0x51ca0` → vtable[3] `0x57110` (apply) → modo 4 → `0x502e0` → export `0x9ab0` → setter `0x5b170` (jump table 4…87 descodificada); `processador+0x108` é a **flag fonte de fundo** (0 FG / 1 BG, escritor do 1 é `0x12b5b0`); `handle+0x00` = vector 4×0x10 B; `+0x1d0=1` escrito por `0x136910`; objId 24 = no-op, 46 = sem handler (−2), 61 = log de crash; `0x12cd70`/`0x12ec50` são **retargets de resolução**, não gatilhos de reconcile.
- **OTA — campo +24 e 20/21 a 100%** — campo +24 é empacotado (`minimumGpuSeries | minimumTensorCores<<32`: 20 → (30, 0), 21 → (40, 0)); **id 20 = Video Super Resolution, id 21 = Video Frame Generation** (tabela nome↔id no Core + cross-match `.node` + jump table SetObject + FAQ). Cauda do InvokeApp fechada a 100% (espera + SuccessCodes + `0xe0e00059`); motor Env/Std isolado a 100% + decisão fail/ignore a 100%. **`0xffffe2b1` continua DESCONHECIDO** — candidato líder NVCV_ERR_SELECTOR ~60% (mapeamento ancorado em e2ac=MODEL, provado ~95%, que refuta o mapeamento descendente).
- **PERGUNTAS — (8)/74 e (17) resolvidas** — `av_stream_dump_config = {enabled, dump_directory}`, em `%ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\config\global_config.bin` (distribuído como `.bin`; `.json` é o nome lógico/override do instalador); valores por defeito ficam no `.bin` ofuscado (6 vias de cifra excluídas, regra de parada). **(17) fórmula por píxel RESOLVIDA via PTX** — o "over" é exactamente `dst + (src−dst)·A/255` (+0.5, truncar); YUV↔RGB é matmul 3×3 + offsets + clamp; rotação 180° é inversão de índices. Só os bytes SASS literais continuam a precisar do toolkit. (8)/81: mecanismo todo mapeado (builder `0x91fc0`+`0x92280`, 15 propriedades); **nomes dos estados 1–6 continuam DESCONHECIDOS** (nenhum literal em nenhum binário).
- **RING — o mapa do anel fecha** — M3 é um **canal de feedback VDC de 13 bytes** (não quadros); **M1 são os quadros**; M4 = duas listas de PIDs ≤256 (DLL-loaded slot 1, streaming-active slot 2) com tracker `0x17410`/`0x175a0` e ciclo de vida completo (add em `0xa010`/`0xd142`, remove em `0x6db0`/`0xd280`); o "multiplicador" `+0x1880` é o **sinal de flip (±1)** e a flag `+0x187c` é o **byte de flip** (OBS −1, resto +1); `FillBuffer` dest = `IMediaSample::GetPointer` (slot 3); sessão+`0x2d0` nunca é posto a não-zero (teto sempre 0, desactivado).

**Estreitado / DESCONHECIDO com regra de parada:**

- **(8) estreitada de novo** — chave 74: esquema resolvido; valores por defeito DESCONHECIDOS (`.bin` ofuscado); chave 81: mecanismo mapeado, nomes dos 6 estados DESCONHECIDOS.
- **(17) RESOLVIDA** — a fórmula por píxel está respondida sem o toolkit (PTX LZ4 descodificado e verificado); só os bytes SASS literais (e os coeficientes YUV, carregados em runtime) ficam bloqueados por ferramenta.
- **(99) — nome de `0xffffe2b1` continua DESCONHECIDO** (SELECTOR ~60%, UNIMPLEMENTED ~30%); censo `0xffffe2xx` completo (15 códigos) + resolver OTA com 40 entradas −39..0 + âncora e2ac=MODEL provada.
- **(6), (31), (48)** — A16-CONFIRMADOS, só registados (fim da fila, teste vivo no PC do Tony).
- **(80)** — só registado, não é alvo (`nvARPose.dll` ausente; decisão do Tonny, A8).

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Os 5 parciais estreitaram-se de novo na fronteira sem nenhum se resolver: #2 (campo +24 e 20/21 fechados; nome de `0xffffe2b1` e ciclo de topo App por fechar), #3 (fórmulas dos kernels por PTX; interior do modelo por fechar), #4 (`handle+0x00` e `+0x1d0=1` fechados, tempo de vida do stream fechado; internos do pós-processamento e Transfer PFG/PBG por fechar), #6 (inalterado em substância — o que o efeito faz com EnableLookAway por fechar), #8 (esquema da config de dump resolvido; nomes dos estados 1–6 e valores por defeito por fechar).

**Níveis dos 99 itens novos:** A 14, B 73, C 9, D 3. **Tipos:** DESCOBRIR 86, CONFIRMAR 13. **Confirmação:** 56 itens a 100% (prova no binário); 18 por inteiro entre 85% e 95%; 25 parciais entre 0% e 95%.

**Gaps G1–G22:** inalterados em número (10 fechados, 6 parciais, 4 abertos, 2 limites permanentes). G22 avançou de novo (cauda do InvokeApp fechada a 100%, motor Env/Std isolado, decisão fail/ignore); G13 estreitou-se (PTX descodificado + matriz host provada — o SASS continua bloqueado); G14 estreitou-se (consumidor ao vivo da qualidade fechado como negativo; 6 bytes do desc48 com leitor; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (campo +24 e 20/21 fechados; só o nome de `0xffffe2b1` por fechar); G15 intacto (interior do efeito).

**Problemas:** RAM muito curta durante toda a rodada (~126–185 MB livres); java/7z presentes (sem reinstalação desta vez); 4 frentes não precisaram de Ghidra (análise estática apenas: Q1, Q2, Q4, PERGUNTAS); Ghidra: OLHOS (vcam 7/9 + Core 7/8), GRAFO (Core + `.node`), OTA (NVI2.dll reutilizado, 4 passes), Q3 (4 lotes); o `/tmp` não causou perdas (cópias persistentes em `rodada48/`); 1 endereço da sessão anterior estava errado e foi corrigido no Q3 (VA de `NvAR_CudaStreamDestroy`); erro de mapeamento VA→fileoff no `.node` corrigido no PERGUNTAS (fileoff + 0x1A00). Nenhuma frente foi morta por SIGTERM nesta rodada.

---

## §1 — KE (KE-5 a 100% — itens 1225–1230)

### KE-5 — FECHADO a 100% (item 1225, Nível A / DESCOBRIR, 100%)

Terceiro caminho, depois de a tabela `NvCVImage_ComponentOffsets` e o SASS terem falhado: o PTX embutido é **LZ4-block** (sem magic) e a função host `0xecb30` constrói a matriz YUV→RGB. Provas:

- **Ordem dos canais (PTX):** `compositeGPU` trata +0/+1/+2 simetricamente, mas os kernels YUV→RGB distinguem R de B via `matYuv2Rgb`; os wrappers provam 6↔4 / 7↔5 com 4↔3 componentes (R47). **4=RGB, 5=BGR, 6=RGBA, 7=BGRA**, alfa sempre no byte 3.
- **Matriz host `0xecb30`:** Kr/Kb da tabela `0x18023fa14`–`0x18023fa40` (BT.601 0.299/0.114, BT.709 0.2126/0.0722, BT.2020 0.2627/0.0593 + 2 casos só com valores), escalas studio 1.1643835 (Y) / 1.1383928 (croma); linha 0 da matriz é R (`[1.1643835, 0, 1.596027]`), linha 2 é B (`[1.1643835, 2.017232, 0]`) — BT.601 studio verificado valor a valor; cópia para os globais host + `cudaMemcpyToSymbol` 3× no registrador `0xece10`.
- **Documento público:** dá a numeração do enum, a concordar com o binário em tudo o que é verificável.

*Tradução CPU:* formato de trabalho BGRA; matriz BT.601 studio; alfa do quadro descodificado a 0, posto depois.

### PTX embutido descomprimido (item 1226, Nível B / DESCOBRIR, 100%)

Descodificador LZ4-block próprio (`rodada48/ke5_ptx_lz4.py`), 5/5 OK: 1368→6272, 22424→279170, 7984→55057, 3040→8928, 1160→4244 B; printable 1.0000; PTX 8.7, sm_52; **68 `.entry` = 68 stubs**. Re-executado de forma independente pela frente PERGUNTAS com **SHA-256 idênticos** — reconciliação KE↔PERGUNTAS (§11).

*Tradução CPU:* método reutilizável para ler fórmulas por píxel sem SASS.

### Matriz YUV→RGB construída pelo host (item 1227, Nível B / DESCOBRIR, 100%)

Função `0xecb30` (ver KE-5 acima): Kr/Kb por standard + escalas studio + `cudaMemcpyToSymbol` 3×. Isto explica por que os `.nv.constant3` estão a zeros no cubin (R47): a matriz é carregada em runtime pelo host — o que a frente PERGUNTAS confirma do lado da fórmula (§9).

*Tradução CPU:* a nossa conversão YUV→RGB usa a mesma construção por Kr/Kb.

### Alfa no byte 3, provado no PTX (item 1228, Nível B / DESCOBRIR, 100%)

`setAlpha*` escrevem `[+3]`; `compositeGPU` escreve alfa em `+3`; YUV→RGB deixa byte 3 = 0.

*Tradução CPU:* alfa 0 à saída do descodificador, máscara→alfa no composite.

### `ComponentOffsets` ausente do pacote (item 1229, Nível B / DESCOBRIR, 100% — negativo)

0 ocorrências em todos os ficheiros extraídos, 0 em `core_dis.txt`, nem sequer na lista `GetProcAddress` do Core (9 nomes); nenhum ficheiro `*nvcv*` no instalador; `nvdisasm`/`cuobjdump`/`nvcc` ausentes (sem CUDA toolkit; nada instalado). O resolver seria o DLL NvCVImage instalado ou máquina com CUDA toolkit — já não preciso para KE-5.

### Par 16 bits RGBA64/BGRA64 (item 1230, Nível B / DESCOBRIR, parcial)

O empacotamento usa estratégias diferentes (`or`/`shl` vs `bfi.b64`) e não foi traçado até ao fim; o cálculo das linhas é o mesmo dos pares 8 bits. Resolveria: traçar os `bfi.b64`/`shl` do par 64 bits no PTX1 (sem SASS). Não bloqueia KE-5 (formatos 4–7 são de 8 bits/componente).

---

## §2 — Q1 (media-type, `0x205e90`, tabela de nomes, cauda — itens 1231–1237)

### Q1-1 — `0x205e90` devolve o índice do modo (item 1231, Nível B / DESCOBRIR, 100%)

`0x205e90` = slot `+0xe0`, devolve o **índice** do modo correspondente (w,h,fps, wildcard de fps), não a contagem (correcção à R47, **C392**). Logs `[VIDSRC]`.

*Tradução CPU:* nenhuma lógica a copiar — é lookup de modo por (w,h,fps) com wildcard; o nosso programa faz a mesma correspondência na enumeração de modos.

### Q1-2 — Tabela de nomes `0x1fbc40` (item 1232, Nível B / CONFIRMAR, 100%)

Classes 0–55 + default `"Base"`; classes 54/55 trocadas na R47 — 54 = HEVS/HEVC_ES, 55 = catch-all `"Other"` (**C393**).

*Tradução CPU:* nenhuma — é a tabela de nomes dos subtipos MF para logs; o nosso programa usa os mesmos nomes FOURCC.

### Q1-3 — Cauda de `0x1f2d90` (item 1233, Nível B / DESCOBRIR, 100%)

Sequência completa por subtipo, retry morto (só RGB32), três GetUINT32 (YUV_MATRIX / NOMINAL_RANGE / CHROMA_SITING), saídas S_OK/E_FAIL. Ordem de args de `0x1fd750` corrigida — sem parâmetro `&flag`; 6.º stack arg é `&den` (init 1) (**C394**). GUID `0x25dd48` → MF_MT_YUV_MATRIX, não MF_MT_VIDEO_PRIMARIES (**C395**).

*Tradução CPU:* o padrão "tenta RGB32, sem fallback para Base" é comportamento a conhecer (o nosso programa, ao negociar o media type, deve saber que o Broadcast só aceita RGB32 aqui); os três atributos de cor são os que o nosso pipeline também lê do media type para converter correctamente.

### Q1-4 — `0x1f1970`: default stride (item 1234, Nível B / DESCOBRIR, 100%)

Flag 0/1, `MFGetStrideForBitmapInfoHeader`, `SetUINT32(MF_MT_DEFAULT_STRIDE)`.

*Tradução CPU:* o nosso programa lê/calcula o default stride exactamente da mesma forma — é API MF standard, não lógica proprietária.

### Q1-5 — Catálogo dos 5 sítios `*0x108` (item 1235, Nível B / DESCOBRIR, 100%)

4× `IMFActivate::ActivateObject` + 1× callbacks de campo de `NvTelemetry::Maxine::Telemetry`. A R47 dizia que os outros sítios eram objectos diferentes — **corrigido** (**C396**): são `IMFActivate::ActivateObject`; só `0xef877` não é (Telemetry).

*Tradução CPU:* nenhuma lógica a copiar — é API COM standard do Media Foundation (MFTEnumEx + ActivateObject); o nosso programa usa o mesmo padrão.

### Q1-6 — Proveniência da fábrica `0x1f16e0` (item 1236, Nível B / DESCOBRIR, parcial ~70%)

Sítio `0x1ec9ed` + identidade dos callbacks `+0x68`/`+0x108` de Telemetry. Não valia queimar a rodada a re-atacar com Ghidra por RAM curta.

### Q1-7 — Nomes C++ de S/T/O (item 1237, Nível D / DESCOBRIR, parcial 0% — DESCONHECIDO, regra de parada)

Só o PDB `NvBroadcastCore.pdb` (GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`, age 1) os resolveria; não há `.pdb` no disco. Registo de modo 0x30 B por resolver junto.

---

## §3 — Q2 (thunk `0x75b50`, 5.º qword, escritor dos arrays — itens 1238–1242)

### Q2-1 — Thunk `0x75b50` atravessado (item 1238, Nível B / DESCOBRIR, 100%)

É o `call_js_cb` da threadsafe function `"Notification for in mem capture image"` (`napi_create_threadsafe_function` em `0x6e625`, IAT `0x14ca20`, handle em `0x15f1d0`). Cadeia completa: Core (`NVMXNCLT_SetCoreBackendMetadata(&0x5db50, 8)` via `GetProcAddress` sobre `singleton+0x18`) → `0x5db50` caso 6 → `0x5d800` → `napi_call_threadsafe_function` → thunk → builder `0x5c560` → `napi_call_function` → callback JS. Segunda tsfn `"General Notification"` (handle `0x15f1c8`, thunk `0x75b30` → builder `0x5ca90`).

### Q2-2 — 5.º qword do registo do builder (item 1239, Nível A / DESCOBRIR, 100%)

É o **ponteiro para os bytes da imagem capturada**; `memcpy(ArrayBuffer_data, payload+0x20, payload+0x00)` em `0x5c73c–0x5c746`; exposto ao JS como `event_data.rawImage` (ArrayBuffer), com `data_size`/`width`/`height` de +0x00/+0x08/+0x10.

*Tradução CPU:* o nosso registo de captura deve guardar `{tamanho, largura, altura, data_ptr, effect_id}` e expor os bytes como buffer, não como caminho.

### Q2-3 — Layout do payload 0x38 B (item 1240, Nível B / DESCOBRIR, 100%)

`{size, width, height, +0x18 ?, data_ptr, effect_id @+0x28}`; envelope `data` = `{payload_ptr @+0, effect_id @+8}` (mallocs `0x10`+`0x38` em `0x5d800`); dispatcher `0x5db50` casos 4/5/6/7/8; builder `0x5ca90` da General Notification (`data+4` = tipo, `data+8` = payload; props `event`/`type`/`severity`/`error_code`/`notification_message`).

### Q2-4 — 4.º qword do payload (`+0x18`) (item 1241, Nível B / DESCOBRIR, parcial)

Copiado em toda a cadeia (produtor → registo do mapa → sub-registo) mas nunca lido pelo builder nem convertido em propriedade JS; identidade **DESCONHECIDA** (candidato: stride/formato). Cópia 100%, identidade 0%.

### Q2-5 — Escritor dos arrays do singleton NÃO EXISTE (item 1242, Nível B / DESCOBRIR, 100% — negativo)

Arrays `+0xb8`/`+0xc0`/`+0xc8`/`+0xd0` (+ contagem `+0xd8`): 4 buscas exaustivas (RIP-relativo, 65 stores indirectos classificados, `lea` dos campos, `lea` da base) — nenhum escritor neste binário. Os arrays são perfis de avatar "baked" (leitores: `0x4e1c0` = método JS `'GetAllAvatar'`; ramo do índice de `0x51ca0` para nomes `baked-avatar-image?<int>`); ficam NULL desde o arranque — os leitores são código morto/defensivo.

*Tradução CPU:* não replicar o ramo do índice nem o `GetAllAvatar` sobre arrays baked — perfis embutidos sem escritor são peso morto.

**Correcções Q2:** **C397** — `FUN_180048d20` NÃO procura o nome, faz o parse (`strtol`, base 10) do sufixo depois de `'?'`; os `find` são `0x6b570` com as chaves `'baked-avatar-image'` e `'?'`. **C398** — a origem de `*param_4` do builder NÃO é JS, é a notificação do Core (tipo 6, captura PNG em memória); o envelope é construído por `0x5d800`. **C399** — o "segundo leitor" `0x4e1c0` é o método JS `'GetAllAvatar'`; o veredicto "escritor não existe" passa de busca por grep a prova exaustiva por 4 métodos.

---

## §4 — Q3 (ids de camada de saída, tempo de vida do stream, `0x142390` — itens 1243–1252)

### Q3-a — Significado de cada id de camada de saída (item 1243, Nível B / DESCOBRIR, 100%)

Cada id é um **preset de camada** (0–22, códigos de 3 letras em `0x1475c0`); cada camada construída é um stage com o seu próprio stream CUDA, com 1 ou 2 efeitos. Só **9 dos 23 presets** são construídos pelo builder `0x143190`; os outros 14 não têm nenhum caminho de criação de stage neste build. A Vignette (17) é a única **blend-layer** (criada por `0x141280`, não por `0x140670`).

| id | preset | Efeito(s) no stage | Criador |
|---|---|---|---|
| 0 | `MSK` | `GreenScreen` + `NvMaxine_NPP_RESIZE` | `0x140670` (output-layer) |
| 1 | `AF` | `NvMaxine_FACE_TRACK` | `0x140670` |
| 2 | `BLR` | `NvMaxine_NPP_BLUR` | `0x140670` |
| 6 | `DNO` | `Denoising` | `0x140670` |
| 7 | `EC` | `GazeRedirection` | `0x140670` |
| 12 | `PFG` | `Transfer` | `0x140670` |
| 13 | `PBG` | `Transfer` | `0x140670` |
| 17 | `VIG` | `NvMaxine_EFFECT_VIGNETTE` | `0x141280` (blend-layer) |
| 19 | `VKL` | `NvMaxine_EFFECT_STUDIO_RELIGHTING` | `0x140670` |

Enum completo `0x1475c0`: 0 `MSK`, 1 `AF`, 2 `BLR`, 3 `RSZ`, 4 `VSR`, 5 `ARF`, 6 `DNO`, 7 `EC`, 8 `FAV`, 9 `VFX`, 10 `ARX`, 11 `EXT`, 12 `PFG`, 13 `PBG`, 14 `RLG`, 15 `TRN`, 16 `OVL`, 17 `VIG`, 18 `LP`, 19 `VKL`, 20 `BP`, 21 `PVSR`, 22 `NONE`, default `UNK`. Guarda de criação: o id tem de estar no conjunto **desejado** (mapa local do reconcile) **e** o efeito na lista de efeitos pedida; dentro de `0x140670`/`0x141280`, segundo nível: se faltar no mapa vivo → cria stream + stage; se existir → revincula (`0x147f70`). Ordem de construção (6, 7, 1, 19, 0, 12, 13, 2, 17) não é a ordem de execução por quadro.

*Tradução CPU:* o nosso `Efeito`/`Stage` leva um id de preset (enum com estes códigos) + kind (`output-layer` | `blend-layer` | `post-process`); uma camada de saída = um stage com o seu stream; a Vignette é blend, não output; o conjunto de camadas vem da reconciliação (conjunto desejado + lista de efeitos), nunca de uma lista fixa; criar-se-faltar / revincular-se-existir.

### Q3-b — Tempo de vida do stream (item 1244, Nível B / DESCOBRIR, 100%)

O stream **nasce** na criação do stage (primeira reconciliação que pede a camada; stage por omissão id 1 nasce com stream 0), **sobrevive** a rebinds e reconciliações, e **morre** exactamente quando o seu stage é destruído — e a destruição EXISTE no Core.

**Correcção C400 (revoga a R47):** a R47 afirmou que a string `"NvAR_CudaStreamDestroy"` existe em `.rdata` mas nenhuma instrução a referencia (VA `0x180248af8`, 0 ocorrências). **Errado:** o VA `0x180248af8` é a string `"model"`; o VA correcto é **`0x1802490f8`**, referenciado em `0x180154fe2` (thunk `0x154f60`). A conclusão «Não há destruição do stream no Core» fica **revogada**. **C401:** `0x13f100` é o dtor do *struct* (liberta vectores e imagens, nunca toca no stream); o teardown com destruição do stream é **`0x143cc0`**, que os chamadores combinam como `0x143cc0(stage); 0x13f100(stage); free(stage)`. **C402:** a criação em `0x143190` é guardada pelo conjunto *desejado* + lista de efeitos; `0x140670`/`0x141280` criam-se-faltar e **revinculam-se-existir**. **C403:** só `0x140670` chama `0x142050`; `0x141280` valida inline e chama `0x141e80` directamente — é o criador de **blend-layer**, não uma variante de `0x140670`.

Cadeia de destruição: thunk `0x154f60` (148 B, resolve `"NvAR_CudaStreamDestroy"` por `GetProcAddress` a partir do loader `0x1546d0`/`0x154740`, nvARPose.dll; único chamador `0x143e62`); teardown `0x143cc0` (566 B): sincroniza o stream (`0x19e4f0` = `cudaStreamSynchronize`, provado em 3 elos — 25 sítios chamadores, sempre nos pontos «o stream vai mudar de mãos»), destrói os nós, chama `0x154f60(stream)`, põe `*stage = 0`, destrói as duas `NvCVImage`. Chamadores de `0x143cc0` (4 sítios): `0x125550` (teardown de lista de outro objecto, sem chamadores directos), `0x13f270` dtor do graph manager (2 sítios), poda `0x144300`→`0x144000`.

*Tradução CPU:* o nosso stage destrói o seu stream no teardown (depois de drenar), nunca o deixa viver até ao fim do grafo; antes de revincular, drenar o stream.

### Q3-c — `0x142390` é o stage de pós-processamento (item 1245, Nível B / DESCOBRIR, 100% mecânica / 90% leitura de resolução)

`0x142390`: validar (`0x14cf60`) → criar/revincular → `0x1484b0` (reconciliador do grafo de nós do pós-processamento). Comparador `0x146e30` devolve verdadeiro sse TUDO coincide (ponteiro da config, descritor `stage+0x128..0x13d`, modo, contagens, nós por nome); qualquer campo diferente → rebind. Contexto no reconcile `0x126460`: `0x127062` podar → `0x12717f` construir camadas → `0x127a63` `0x142390` → `0x127ea2` `0x14b770`. A leitura «mudança de resolução dispara-o» confirma-se na forma (o descritor em cache inclui `cached_size`) mas a prova é indirecta — 90% nessa leitura. O que é 100%: qualquer mudança de config passa por aqui; o stage nasce uma vez e revincula-se depois.

*Tradução CPU:* o nosso grafo leva um stage de pós-processamento separado (fora do mapa de camadas): criado uma vez com o seu contexto/stream, revinculado quando a config muda (comparação campo a campo do snapshot guardado), nunca recriado por mudar um parâmetro; antes de revincular, drenar o stream.

### Residuais Q3 (itens 1246–1252, parciais — listagem da R49)

- **1246 (R48-Q3-1, 60%):** significado dos 14 presets sem stage (`RSZ`, `VSR`, `ARF`, `FAV`, `VFX`, `ARX`, `EXT`, `RLG`, `TRN`, `OVL`, `LP`, `BP`, `PVSR`, `NONE`) e das expansões por provar (`MSK`, `AF`, `VKL`, `PFG`, `PBG`). Resolveria: encontrar quem (se alguém) os constrói fora de `0x143190`, ou a lista de efeitos do lado `.node`; o JS não tem estas strings.
- **1247 (R48-Q3-2, 70%):** o que distingue o Transfer-12 (`PFG`) do Transfer-13 (`PBG`) — hipótese: foreground / background. Resolveria: ler o `Setup` do Transfer (`0x161f80`) e os parâmetros das duas entradas da lista de efeitos.
- **1248 (R48-Q3-3, 50%):** quem chama `0x125550` (4.º caminho de teardown de `0x143cc0`; sem chamadores directos). Resolveria: procurar o endereço em vtables / `std::function` / registos de callback.
- **1249 (R48-Q3-4, 40%):** o papel de `0x14b770` (2.615 B, chamado uma única vez em `0x127ea2` no reconcile). Resolveria: descompilar `0x14b770`.
- **1250 (R48-Q3-5, 70%):** os internos de `0x1484b0` (reconciliador do grafo de nós do pós-processamento). Resolveria: leitura completa da secção já descompilada em `r48q3_decompiled4.txt`.
- **1251 (R48-Q3-6, 60%):** a semântica de rebind de `0x147f70` (1.337 B). Resolveria: descompilar `0x147f70`.
- **1252 (R48-Q3-7, 60%):** o ciclo de vida do stream NvVFX (`"NvVFX_CudaStreamDestroy"` em `0x14f1fa`, em `0x14e590`) — stream próprio do feature, separado dos streams de stage. Resolveria: ler `0x14e590` em torno de `0x14f1fa`.

Referências públicas Q3: Maxine AR SDK — `NvAR_CudaStreamCreate` / `NvAR_CudaStreamDestroy` (o par criar/destruir usado pelo Core); AR SDK Programming Guide §3.1.3 (criar o stream → entregá-lo ao feature); CUDA Runtime API `cudaStreamSynchronize` (o dreno `0x19e4f0`).

---

## §5 — Q4 (qualidade, 5 funções `0x21fxxx`, mutexes, vector `+0x218`, desc48 — itens 1253–1257)

### Q4-1 — Consumidor vivo da qualidade: NÃO EXISTE no Core (item 1253, Nível B / DESCOBRIR, parcial 95%)

Censo exaustivo no DLL: **115 sítios de leitura de `+0x1c`**, ZERO dentro do aglomerado sessão/processador-local excepto as duas funções de cópia (`0x76bc0`, `0x121d30`); nenhuma função do aglomerado lê a qualidade para a USAR (sem `cmp`/`test` sobre `+0x1c` de slot, nem sobre `proc.local+0x124`, nem sobre `+0x1c` de descritor de modo na pilha). A qualidade é escrita como defeito por **3 construtores** (sessão `0x114da0`, `0x20f90`, `0x579d0` — todos `movl $0x15,0x1c(%rcx)`, 21 + força 0.5f + sentinela −1 em `+0x68`) e propagada verbatim. Os `+0x1c` lidos em `0x8f610` são de um **elemento de preset próprio**, não da qualidade do formato (**C408**). Fora do Core: o `.node` expõe `qualityMode` e escreve 21 no payload VSR; o Maxine não nomeia a qualidade; `qualityMode` pode ser de **áudio** — pista, não prova. Parcial porque o uso de `qualityMode` no JS ofuscado não foi desofuscado.

*Tradução CPU:* eles escrevem o patamar por defeito e nunca o lêem no Core — o nosso programa não precisa de um campo de qualidade consumido pelo motor; se houver patamares, a escolha vive na UI/preset, não no caminho de quadro.

### Q4-2 — Struct das 5 funções `0x21fxxx` (item 1254, Nível B / DESCOBRIR, 100% por inteiro a 95%)

As 5 funções (`0x21f770`, `0x21f880`, `0x21f990`, `0x21fcb0`, `0x21fdb0`) são os **5 caminhos de conclusão-por-erro do file preview worker** (tag `[MDFLIO]`): constroem a mensagem de erro ("File preview worker ran out of memory: ", "…failed unexpectedly: ", "…failed with an unknown exception", "…allocation failed: ", "…could not start: "), libertam um objecto COM (excepto `0x21f990`), e marcam o trabalho partilhado como falhado (erro em `+0x1c0`: −21 / `0xffffdc6b` / `0xffffdc6b` / −21 / `0xffffdc6d`) sob o mutex `+0x138` da fila, **só se o quadro ainda for o corrente** (`+0x1a8`). O `+0x138` aqui **não é um mutex da sessão** — é o mutex do estado partilhado da fila de file preview (mapa: `+0x28` mutex, `+0x138` mutex, `+0x194` concluído, `+0x19c`/`+0x1a0` estado, `+0x1a8` quadro corrente, `+0x1c0` erro, `+0xa0` condvar). 95% e não 100% porque não há descompilação Ghidra destas 5 funções nem prova em runtime do caminho que as invoca (`std::function`/thread, sem chamador directo).

*Tradução CPU:* guardar o ponteiro do quadro corrente e só marcar falha se o quadro ainda for o corrente (guarda contra conclusão obsoleta) — aplica-se ao nosso worker de file preview / pipeline.

### Q4-3 — Mutexes `+0x00`/`+0x50` do descritor: NUNCA bloqueados (item 1255, Nível B / DESCOBRIR, 100%)

Censo no DLL inteiro: 554 `_Mtx_lock`, 6 `_Mtx_trylock`, 687 `_Mtx_unlock`; **ZERO nas 26 funções do descritor**. Só init no ctor (`0x13ee39`/`0x13ee48`, tipo 2) e destroy no dtor (`0x13f3b0`/`0x13f3b9`). O descritor só é tocado sob o mutex do processador local (`0x129510`/`0x1295e1`) ou na construção do grafo. **Mutexes mortos** — fecha o item aberto da R47 Q4-4 (**C406**).

*Tradução CPU:* lição de higiene — mutexes inicializados e nunca usados são peso morto; no nosso programa, cada mutex tem de ter um bloqueador provado.

### Q4-4 — Vector `+0x218`: janela circular de latências (item 1256, Nível A / DESCOBRIR, 100% por inteiro a 90%)

Os elementos são **doubles = latências por quadro em ms**; o vector é uma **janela deslizante com soma acumulada**: slot = `(+0x1b8 − 1) % +0x230`; `soma -= vec[slot]`; `soma += novo`; `+0x238 = soma`. Média = `soma / tamanho`, comparada com `1000/R × 1,1`; acima do limiar dispara o **evento 25** via callback `+0x240`, com travão de 2 minutos (`+0x248`) e log `"[OFEFCT] Sending high effect latency notification (VIDEO, event 25) | average frame latency = … ms exceeds threshold … | fps = …, window = … frames, frame = …"`. Tamanho após resize é **idx exactamente**, não idx+1 (**C404**). R = `(double)format+0x0c / (double)format+0x10` (`0x122200`) — **provavelmente o frame rate** (~85%): as etiquetas do log ("frame budget = 1000/R ms", "fps = R", "window = fps×5") só fazem sentido com R=fps; `0x131e40` usa divisão inteira com **defeito 30** (**C405**). Contraprova registada: `0x14c1b0` usa o mesmo rácio como aspecto no FaceTrack. O escritor de modo`+0x0c`/`+0x10` continua por identificar (R49).

*Tradução CPU:* o nosso programa mantém uma janela circular de latências por quadro (doubles, ms) com tamanho = fps×5 e soma acumulada incremental (média O(1)); compara a média com `1000/fps × 1,1`; acima do limiar, notifica (evento equivalente ao 25) com travão de 2 minutos. É exactamente o desenho deles — barato em CPU (uma subtracção e uma soma por quadro).

### Q4-5 — 6 bytes sem leitor do desc48: TODOS TÊM LEITOR (item 1257, Nível B / DESCOBRIR, 100%)

O veredicto "sem leitor" da R46 fica **refutado para os 6** (**C407**). Leitor: `0x131e40` (construtor de imagens do contexto, caminho Basic init `0x125f20`): `+0x00` (bloco + `cmpl $0x0`), `+0x04` (mov + guarda ==3), `+0x08`/`+0x0c` (w/h para `0x11d600`), `+0x28` (cópia em bloco de 16 B; valor 0 desde o ctor `0x1212c0`, nunca reescrito), `+0x2c` (flag → `ctx+0x1c0`); `+0x00` também lido por `0x1322e0`. O desc48 é o **descritor de imagem/vídeo consumido pelo construtor de imagens do contexto**, não só pelo `0x14c1b0`.

Observação lateral (não é item): lookup de nó tipo 21 no reconcile (`cmpl $0x15` em `0x126460`/`0x127e01`) — 21 aqui é um **id de tipo de nó** (tipos conhecidos: 0=resize, 1=FaceTrack, 2=Blur, 6=Denoising, 7=GazeRedirection, 0xc=Transfer, 0xd=?, 0x11=?, 0x13=Relighting). Que nó é o tipo 21 fica por identificar (alvo R49).

---

## §6 — OLHOS (fio contínuo: OL-13 a 100%, `0x7ce0`, `0x12a6b0`, D-L8-1 — itens 1258–1266)

### OL-13 — Semântica COMPLETA do sync pré-Run (item 1258, Nível A / DESCOBRIR, 100%)

`0x13ce60` (253 B, não 40 B — **C410**: o `.pdata` parte a função em 3 entradas, mas a descompilação prova que é UMA função; `0x13ce88` é endereço INTERIOR) = **barreira de sincronização pré-Run entre streams CUDA paralelos**: `A` = vector de streams em `nó+0x20..0x28`; `B` = vector de eventos em `nó+0x38..0x40` (cresce até ao tamanho de A com `push_back` de eventos construídos com flag 2 = `cudaEventDisableTiming`); `nó+0x18` é um **escalar** (a stream principal), não um vector (**C415**). Por cada `i`: `0x19d0d0(B[i], A[i])` = `cudaEventRecord`; `0x19e650(*(nó+0x18), B[i], 0)` = `cudaStreamWaitEvent`. `0x19d0d0` (377 B, não ~5,5 KB — **C409**) e `0x19e650` (400 B) são wrappers com trace opcional. **Gates `+0x21c`/`+0x24c` RESOLVIDOS (era 60% na R47):** flags de trace por API, num array de `int` em `ctx+0xa8` indexado por `id*4` (17×4=0x44 `cudaGetDevice`, 22×4=0x58 `cudaFree`, 135×4=0x21c `cudaEventRecord`, 147×4=0x24c `cudaStreamWaitEvent`). Referências públicas: docs NVIDIA CUDA Runtime API (eventos); sample `concurrentKernels` (mesmo padrão: eventos só de sincronização, sem timestamp).

*Tradução CPU:* R48-OLHOS-1 — estágios paralelos com barreira por eventos (contador atómico + condição por estágio; o estágio de saída espera por todos antes de compor) — nunca barreira global que serialize o pipeline. R48-OLHOS-2 — eventos de sincronização sem medição de tempo; profiling só por flag, como o gate por API deles.

### OL-14 — Interior de `0x12a6b0` / `0x12a540` (item 1259, Nível A / DESCOBRIR, 100%)

`0x12a6b0` (327 B) = **`std::try_lock` do MSVC STL, desenrolado para 4 mutexes**: loop com `_Mtx_trylock`; falha → desenrola (unlock dos já presos) e devolve o índice do mutex ocupado; sucesso → −1. `0x12a540` (364 B) = **`std::lock`** (a metade bloqueante): `_Mtx_lock` em `mutex[idx]`, depois `0x12a6b0`; se falhar, unlock + `SwitchToThread()` e devolve o índice. Códigos C11 `thrd_*` verificados no `_Mtx` partilhado: 0 = sucesso, 2 = timed out, 3 = busy. Referências públicas: cppreference `std::try_lock` / `std::lock`; glibc C11 `threads.h`.

*Tradução CPU:* R48-OLHOS-3 — lock múltiplo com ordem fixa + try-lock + desenrolar + yield (`SwitchToThread`); nunca bloquear em ordem variável. R48-OLHOS-4 — `try_lock` devolve o índice do lock ocupado (−1 = todos presos) para o chamador decidir o retry.

### OL-15 — Função `0x7ce0` (vcam): negociação de formato (item 1260, Nível A / DESCOBRIR, 95% por inteiro)

pdata `0x7ce0`–`0x7e5d` (381 B). RTTI: vtable em `0x1800596a0`, TypeDescriptor `CRTXVirtualCameraStream`, COL `thisOff=120`; `0x7ce0` é a entrada **índice 8** dessa vtable secundária de 23 entradas; `this` = objecto stream + 0x78. Semântica: `param_2 == NULL` → `0x80070057`; `0xa010(*(this+0x108)) != 0` → `0x80040206`; `N = (*(this+0x19c0) − *(this+0x19b8)) / 20` (magia `0x6666666666666667` + sar 3 — **/20, não /10 como a R47 assumiu, C411**); loop sobre a matriz `[resolução × formato]` com comparação `0x1fd70` (igualdade de `AM_MEDIA_TYPE`: GUIDs majortype/subtype/formattype + cbFormat/pbFormat; NÃO compara bFixedSizeSamples/bTemporalCompression/lSampleSize/pUnk); em match guarda w/h/bpp/tamanho/flag-24bpp; sem match → `0x80004005`. A nota da R47 "objecto/contexto não identificado" está RESOLVIDA: rbx É o sub-objecto stream+0x78, e `+0x19b8`/`+0x19c0` são begin/end da array de detalhes de formato, NÃO a base SHM/PID. Nome exacto da interface (85%): virtual de negociação/selecção de formato — `SetFormat` vs `CheckMediaType` NÃO pinado (falta o diff das vtables). Referência pública: Microsoft Learn `IAMStreamConfig::SetFormat` + `AM_MEDIA_TYPE`/`VIDEOINFOHEADER`.

*Tradução CPU:* R48-OLHOS-5 — tabela 2D [resolução × formato] de tipos de média pré-construídos; negociação por procura linear com comparação de GUIDs + formato; em match guardar só w/h/bpp/tamanho/flag-24bpp. R48-OLHOS-6 — a comparação de tipos ignora `bFixedSizeSamples`/`bTemporalCompression`/`lSampleSize`/`pUnk`.

### OL-16 — Caminho de falha de `0x178a0` + `0x17960` (item 1261, Nível A / DESCOBRIR, 95% por inteiro)

**`0x178a0` — falha RESOLVIDA (100%):** deadline = FILETIME → µs Unix + 1 s; `0x14ec0(lock, &deadline)`; falha → **THROW de excepção C++** (`_CxxThrowException`, noreturn) com `"Interprocess mutex timeout when locking. Possible deadlock: owner died without unlocking?"`; o `int3` a seguir é padding (**C413**). **`0x17960` — semântica completa:** `param_1 = bloco+0x4` (mutex B), `param_2 = 2` (código de notificação). Fast path (`bloco+0xc == 0`, nenhum monitor): liberta B e retorna 1. Slow path: espera com backoff (spin 32, `pause`/`SwitchToThread`/`Sleep` por QPC) até `bloco+0x8 == 0`, então `lock cmpxchg [bloco+0x8],2` e retorna — **sem libertar B** (handoff de propósito). Campos do bloco SHM: `+0x0` mutex A, `+0x4` mutex B, `+0x8` slot de notificação, `+0xc` contador de watchers. Lado do monitor no Core (`0x212dc0`): código 1 consumido por qualquer watcher, código 2 só pelo último watcher (broadcast); o monitor liberta B em nome do produtor. **Código 2 = "a lista mudou"** (chamadores `0x17410`/`0x175a0` com `edx = eax+2`); o produtor do código 1 NÃO foi identificado (**C414** fecha a nota da R47 sobre `+0x8`/`+0xc` e o valor 2).

*Tradução CPU:* R48-OLHOS-7 — registo de consumidores: mutex A para a lista + mutex B/slot de notificação/contador de watchers; broadcast só consumido pelo último watcher; timeout de 1 s com log de deadlock e limpeza de lock stale. R48-OLHOS-8 — códigos de notificação: 2 = "lista mudou", 1 = "poke".

### OL-17 — `0x159a0` + `0x161f0` + layout do frame header (item 1262, Nível A / DESCOBRIR, 95% por inteiro)

`0x159a0` (1.972 B) = `CopyFromSharedSurface(obj, width, height, bpp, size, dst, flip)`: validação (view_size == nº de slots × stride; `header+0x24 == width`, `+0x28 == height`, `+0x2c == 0x20`); loop de cópia (2 tentativas): `idx = *(header+0x18c0)` (0..2); `seq_before = *(header+0x18c8 + idx*4)`; cópia (32 bpp `memcpy` ou flip por linhas; 24 bpp conversão por pixel 32→24); break se `(seq_before & 1)==0 && seq_before == seq_after` — **seqlock por slot de triple-buffer**: o produtor incrementa para ímpar enquanto escreve e para par quando acaba. `0x161f0` (395 B) = leitor do header (sentinela `0xffdeadff` = não inicializado → −611; senão w/h/bpp/`+0x30`/`+0x34`/count + cópia de até 256 entradas de 24 B). Layout do header SHM (0x18d8 = 6.360 B): `+0x24` largura, `+0x28` altura, `+0x2c` bpp, `+0x30`/`+0x34` desconhecidos, `+0x38` array de até 256 entradas (termina em `+0x1838`), `+0x1838` nº de entradas, `+0x18c0` índice do frame corrente, `+0x18c8`/`+0x18cc`/`+0x18d0` contadores seqlock. Residuais: `+0x30`/`+0x34`/`+0x18c4`/`+0x18d4` e o uso da cópia-snapshot em `+0x88`.

*Tradução CPU:* R48-OLHOS-9 — caminho de frame com triple-buffer + seqlock por slot (par/ímpar, retry até 2×); nunca mutex no caminho de frame. R48-OLHOS-10 — header do frame partilhado: geometria + sentinel `0xffdeadff` + índice 0..2 + 3 contadores seqlock.

### OL-18 — `0x16160` é o accessor do singleton consumidor (item 1263, Nível B / DESCOBRIR, 100%)

**Correcção C412 (importante):** a leitura anterior de `0x16160` como "scalar deleting destructor" estava ERRADA. O `0x16160` real é um **accessor lazy de singleton (Meyers singleton, thread-safe)**: não recebe argumentos úteis e **devolve sempre `0x180075120`** — o endereço do objecto singleton global em `.data`. O singleton detém todo o estado SHM: `+0x0` flag válido; `+0x28` `std::string` = GUID `"9279cdca-3ce4-4cd3-a35a-78685ddff715"`; `+0x88` snapshot do header (0x18d8 B); `+0x1960` header vivo; `+0x1970` stride; `+0x1978` nº de slots (3); `+0x1980`/`+0x1988` vistas; `+0x1990` nome SHM; `+0x19b8` base do bloco SHM; `+0x19c0` PID próprio. Consequência: `0x7ce0` NÃO opera no singleton — opera no stream. São dois objectos distintos (a armadilha desta ronda).

*Tradução CPU:* R48-OLHOS-11 — consumidor de frame partilhado como singleton global lazy (guard thread-safe), com o nome do objecto partilhado como GUID fixo; stream DirectShow e consumidor SHM são objectos separados.

### OL-19 — Refresh de formatos `0xc330` + `0x10010` + 12 resoluções (item 1264, Nível A / DESCOBRIR, 90% por inteiro)

`0xc330` = refresh da lista de formatos a partir do header SHM: `0x161f0(singleton, …)`; em sucesso: default **640×360**, intervalo **333333** (100 ns = 33,333 ms = **30 fps**); `+0x19ec = 640 − crop_left`, `+0x19f0 = 360 − crop_top`, `+0x19f4 = 4` (32bpp), `+0x19fc = w×h×4`; `0x10010(rsi)` reconstrói as arrays de formatos; procura o par (w,h) na tabela de 12 resoluções e guarda o índice em `+0x1a20`. Tabela em `0x1800591d0`: 3840×2160, 2560×1440, 1920×1080, 1440×1080, 1280×960, 1280×720, 1024×768, 1024×576, 960×720, 960×540, 640×480, **640×360** (índice 11 = default). `0x10010` não descompilado em detalhe (residual menor).

*Tradução CPU:* R48-OLHOS-12 — oferecer exactamente estas 12 resoluções (mesma ordem, mesmo default 640×360@30fps, intervalo 333333 × 100 ns); o formato corrente é um índice na tabela. R48-OLHOS-13 — o refresh re-lê o header publicado e reconstrói as tabelas; nunca inventar um formato não anunciado.

### OL-20 — D-L8-1 residuais (item 1265, Nível B / DESCOBRIR, parcial 65%)

(a) Scan OTA → slots, correspondência parcial: `0x10efb0` (3.318 B) = scanner genérico de directório por `.trtpkg`; tem **5 chamadores, todos dentro de `0x111240`** — e `0x111240` (8.703 B) é o **inicializador dos efeitos de ÁUDIO**, não da tabela de modelos de vídeo (scans: `studio_voice`, `studio_voice_mic_profiles_48k`, `dereverb`, `dereverb_denoiser`, `denoiser`). A tabela de modelos de VÍDEO (slots 1/4/7/8/14) NÃO é preenchida por `0x111240` — o preenchimento passa por outro caminho (parser do manifest/blob 0xF3C), ainda não localizado. (b) Conteúdo dos 228 B por slot: **DESCONHECIDO** (fica para R49). A tabela em `0x1802ac400` (15×260 B) está a zeros no ficheiro excepto o slot 0; o getter `0x130a30` é um accessor lazy (Meyers singleton) **sem chamadores directos** no asm — chamado por ponteiro ou código morto. (c) Natureza da init estática: **RESOLVIDA (90%)** — o início de `.text` contém os dynamic initializers (`.CRT$XCU`); **5 thunks** constroem cada um um objecto de 0x50 B com o MESMO hash SHA-256 (`"8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd"`, 64 chars) — sugere chave/magic fixo, não hash de modelo (identidade exacta aberta, 70%); destructors registados via `0x1b31f4`/`0x1b31b8` (once-guard MSVC); `0x227990` = stub vazio (destructor no-op da tabela de modelos).

*Tradução CPU:* R48-OLHOS-14 — verificação de modelos por SHA-256 (64 hex) por slot, no load (não no frame). R48-OLHOS-15 — objectos globais com destructor registado no load (atexit); stub vazio aceitável para tabelas sem cleanup.

### OL-21 — `0xa010` (vcam): gate lazy de init (item 1266, Nível B / DESCOBRIR, 95% por inteiro)

`int FUN_18000a010(filter*)`: se `filter+0xb8 == 0`: Init do consumidor `0x163d0(singleton)`; se OK: `0x17410(singleton, 1)` (incrementa DLL-loaded); depois `0xc330(*(filter+0xb0))` (refresh de formatos); põe `filter+0xb8 = 1`, retorno 0; retorno 2 = init/check falhou. Ou seja: "ensure consumer initialized + regista este processo como DLL-loaded" — lazy, uma só vez por filtro. `0x7ce0` mapeia != 0 para `0x80040206`.

*Tradução CPU:* R48-OLHOS-16 — arranque da câmara virtual lazy e idempotente (flag "inicializado", uma só vez); o registo do processo como consumidor acontece no arranque, não no primeiro frame.

---

## §7 — GRAFO (porta de entrada JS→Core, objIds, retargets, mapa — itens 1267–1279)

### R48-1 — `processador+0x108` = flag fonte de fundo (item 1267, Nível A / DESCOBRIR, 95% por inteiro)

É o dword[0] de um struct `FrameConfig` de 0x80 B (copiado por `0x121d30`; ctor `0x20f90` põe 0). O único escritor do valor 1 é `0x12b5b0` (BackgroundSourceSwap): copia a config BG para a stack, põe `struct[0] = 1`, chama `0x122460` (retarget do BG) e grava de volta em `grafo+0x80`. O caminho FG nunca escreve em `struct+0x00` (sempre 0). Leitores: worker `0x1286a0` — se `!= 1`, actualiza `handle+0x1a8` com a imagem do frame; se `== 1`, NÃO actualiza e corre o dispatcher `0x144520` sob o mutex do handle; `0x122460` — se `== 0`, chama o retarget do compositor `0x137c10`; se `!= 0`, salta-o. **Flag isBackground: 0 = câmara/foreground, 1 = fundo.** Só o nome C++ do membro é interpretativo (95%).

### R48-2 — Layout do `FrameConfig` (item 1268, Nível B / DESCOBRIR, parcial 60%)

`[0]` flag fonte, `[1]` width, `[2]` height, `[3]` fps, `[4..6]` ints, `[7]` = 21, `[8]` = 0.5f, string em `+0x28`, mapa em `+0x30…+0x67`, dword `+0x68`, bytes `+0x6c/+0x6d`, callbacks `+0x70/+0x78`, qwords extra `+0x80/+0x88` (postas a 0 pelo ctor, NÃO copiadas por `0x121d30` — papel por determinar). Três cópias: `grafo+0x00` (FG), `grafo+0x80` (BG), `processador+0x108` (por processador). Correcção **C421**: o `FrameConfig` tem **0x80 B** de campos copiados (não "~0xf8 B").

### R48-3 — `handle+0x00` = vector 4×0x10 B (item 1269, Nível B / DESCOBRIR, 100%)

Único escritor é o ctor `0x133b20`: zera `+0x00…+0x30`; resize inlined de `std::vector` para 4 elementos de 0x10 B fixa `+0x00` (begin) / `+0x08` (end); `0x137990(param_1+0x18, 4, 0)` faz resize de um `vector<bool>` em `+0x18`. Correcção **C416** (a R47 GR-6): em commit `0x134470`, `*param_1` NÃO é um "ponteiro de objecto interno" — é o begin do vector em `handle+0x00`; as leituras são campos +8 dos elementos 0/1/2. A regra de fallback mantém-se.

### R48-4 — `+0x1d0 = 1` escrito por `0x136910` (item 1270, Nível B / DESCOBRIR, 100%)

`0x136910` (2881 B, activador do compositor/pós-processamento): se `+0x1d0 == 0 || +0x1c8 == 0`, cria o stream CUDA (`0x11dd90`), aloca os 4 descritores `+0x38/+0x78/+0xb8/+0xf8` via `0x11d440(…, w, h, 7)`, põe `*(param_1+0x1d0) = 1`. Chamadores (3 sítios): reconcile `0x126460` (2×) e retarget do compositor `0x137c10` (ramo inactivo).

### R48-5 — O nome exacto é `CoreCommApi` (item 1271, Nível A / DESCOBRIR, 100%)

Cadeia completa provada: JS `backend_comm.CoreCommApi(args)` → NAPI callback genérico `0x71af0` (dispatcher, chama a implementação guardada no contexto) → `0x5bae0` (implementação C++ de CoreCommApi; 3 chamadas a `0x51ca0`, uma por evento: `CORE_EVENT_EFFECT_UPDATE`, `CORE_EVENT_MULTIPLE_EFFECT_UPDATE`, `CORE_EVENT_VALIDATE_EFFECT_COMBINATION`) → `0x51ca0` (construtor do pedido; vtable `0x18012a7a8`; modo em `+0x70`) → despacho virtual vtable[3] = `0x57110` ("apply", 2853 B) → modo 4 = dreno da fila de registos SetObject → wrapper `0x502e0` → export `NVMXNCLT_SetObject` `0x9ab0` → setter `0x5b170`. Correcção **C418**: a função "apply" começa em `0x57110` (`.pdata`), não `0x5711a` — `0x5711a` é +0xa dentro dela. Isto fecha o item 1207 (OL-3, 90% → por inteiro). O qword `0x180057110` ocorre **exactamente 1 vez** em todo o ficheiro — no slot [3] da vtable; `0x57110` nunca é chamado por `call` nem referenciado por `lea`: só é alcançado por despacho virtual (por isso a identificação por relocações falhou na R47).

### R48-6 — Tabela nome → callback dos 51 métodos NAPI (item 1272, Nível B / DESCOBRIR, 100%)

Init `0x67fb0` (9263 B) regista cada método em 3 passos (`0x6eec0` cria função JS anónima com callback `0x71af0` e contexto = implementação → `napi_create_string_utf8` → `0x6ec10` `napi_set_property`). Inline: `SetLocale`, `VerifyNvidiaFileSignature`, `LoadMaxineThinClientDLL`, `InitializeMaxineThinClientCore`, `isCoreDLLLoaded`, **`CoreCommApi → 0x5bae0`**, `setupCallback`, `attachNoticationCallback`, `AuthenticateUser`, `IsUserAuthenticated`, `SignOut`, `GetLogFilenameBase`, `GetMinimumDriverVersion`, `GetCpuArchType`, `GetAllAvatar`, `getStringCorrespondingGUID`, `getEffectsGroupsData`, `getGPUPerfInfo`, `processMediaFile`, `stopProcessMediaFile`, `getProcessMediaFileProgress`, `getSupportedVideoCodecs`. Via tabela `.rdata`: 29 métodos de media preview / config / eventos (`inspectMediaFile` … `SendClickEvent`). Restam 5–6 nomes da tabela `.rdata` (57) sem par confirmado (`SendMcpEvent`, `SendStreamDeckEvent`, `SetTelemetryConsent`, `IsEULAAccepted`, `setEULAAccepted`, `StartAudioDump`, `StopAudioDump`, `CheckGatewayAccess`) — R49.

### R48-7 — Switch de modos do apply (item 1273, Nível B / DESCOBRIR, 95% por inteiro)

Modos de `*(req+0x70)` em `0x57110`: 0 = `InitializeMaxineThinClientCore`; 1 = `SetObject(24, …, 24)`; 2 = `GetObject(27, …, 0x18)`; 3 = `0x504c0`; **4 = dreno da fila SetObject** (itera o vector de registos em `req+0x1e0/+0x1e8`; tipo 1…13; `0x502e0` com tamanho fixo por tipo: omissão 12, tipo 3 → 64, tipos 4/7 → 88, tipo 5 → 40, tipo 6 → 3, tipos 10/11 → 8, tipo 12 → 60); 5 = batch `SetObject(59, array, 0x10)`; 6 = `GetObject(11, …)` + log "Currently selected Camera Index : "; 7 = `SetObject(36, struct-dispositivos, 80)`; 8 = `GetObject(13, …)`; 9 = `SetObject(37, struct-32B-com-GUID, 32)`; 10 = `GetObject(12, …)`; 0xb = `SetObject(uVar17, …, 0x20)`; 0xc/0xd = `0x50630(req, 25/26, …)`. Correcção **C420**: "0x57bff objId 24 size 32" estava errado — `0x57bff` é a cauda partilhada; objId/tamanho dependem do caminho (modo 1: 24/24; modo 9: 37/32).

### R48-8/9/10 — objIds 24, 46, 61 (itens 1274–1276, Nível B / DESCOBRIR, 100%)

Jump table do setter `0x5b170` descodificada (item 1277, 100%): objId 4…87, tabela de bytes em VA `0x18005cef8`, tabela de offsets em VA `0x18005ce70`; mapa completo 4…87 extraído (32 handlers + omissão `0x5cdeb`). **objId 24 → handler `0x5c602`:** chama `0xfec0` = stub de 3 bytes (`xor eax,eax; ret`) — **no-op que devolve sempre 0** (funcionalidade removida/não implementada; 10 sítios chamam o stub). **objId 46 → handler `0x5cdeb` (omissão):** devolve **−2** — não tem handler; o ramo especial do export deixa-o passar sem validação, mas o setter rejeita-o (allow-list legada; o setter é a autoridade). **objId 61 → handler `0x5c671`:** só loga `"Received Crash event from UI"` e devolve 0 (notificação de crash da UI, `SendCrashEvent → 0x66be0` no `.node`). A máscara do export `0x9ab0` salta o check de inicialização e a validação de tamanho para estes 3 — faz sentido para notificações fire-and-forget da UI.

### R48-12 — `0x12cd70`/`0x12ec50` são retargets de resolução (item 1278, Nível B / DESCOBRIR, 95% por inteiro)

NÃO são gatilhos de reconcile — são funções de **retarget de resolução** (FG e BG), chamadas do caminho de mudança de resolução (`0x7d800` → `0x115310` → `0x12cd70`). `0x12cd70` (993 B): bloqueia mutexes do grafo, chama `0x122460(grafo+0x3b8, …)` (retarget do FG); se BG replacement activo, chama `0x12ec50(grafo, 0)`; copia o struct para `grafo+0x00`. `0x12ec50` (1473 B): devolve 0 se `grafo+0x718 == 0`; copia a config FG; chama `0x122460(grafo+0x618, …)` (retarget do BG); se há still em cache, envolve-o e enfileira-o no processador BG via `0x122370`, correndo o worker BG `0x1286a0` uma vez. `0x137c10` (3465 B, compositor retarget): se handle inactivo delega a `0x136910`; senão sincroniza/destrói o stream, realoca os descritores no novo tamanho, põe **`+0x1a8 = 0` e `+0x1d4 = 0`**. Correcção **C417**: `0x137c10` é um **4.º escritor de `handle+0x1a8`** que a R47 não listou (ctor `0x133b20`, teardown `0x134290`, worker `0x1286a0`, `0x137c10`).

### R48-13 — unordered_map: 16 slots / 8 lógicos / mask 7 (item 1279, Nível C / CONFIRMAR, 100%)

Ctor `0x13ee20`: max_load_factor `+0x00 = 1.0f`; sentinel de 0x20 B; count `+0x10 = 0`; **mask `+0x30 = 7`, bucket count `+0x38 = 8`**; depois `0x4b230(&buckets, 16, head)` aloca 16 slots (128 B). Referência pública: layout MSVC STL `_Hash` (microsoft/STL) — só referência de estrutura; a prova é o asm.

Nota de método (GRAFO §10, para as próximas rondas): **formato de endereços no Ghidra: 9 dígitos hex SEMPRE** (VA = `0x180000000` + RVA; `0x5711a` → `"18005711a"`, não `"1805711a"`). O "NO FUNCTION AT 0x9ab0" foi erro de formato (**C419**). O `.node` tem `.pdata`: 2545 runtime functions.

---

## §8 — OTA (motor do instalador, cauda do InvokeApp, `0xffffe2b1`, +24, 20/21 — itens 1280–1291)

### Motor Env/Std isolado + decisão fail/ignore (itens 1280–1281, Nível B / DESCOBRIR, 100%)

`INVCommonPhaseImpl::InvokePhase` (Env `0x1017ede0`, Std `0x1024bd40` — diff normalizado: lógica idêntica, só diferem endereços de instanciação): cria objecto de fase novo por factory (CLSIDs env `{530FD20D-E274-463C-A28C-3B740CA161CA}`, std `{E540D17D-57AA-4DEF-AAD6-501AC0F1456E}`), aplica setters de slot (0x28/0x30/**0x38**/0x40/0x20/0x5c), itera acções com `0x10050850`/`0x1004c3f0`/`0x1017d9b0` e chama slot 0x30 por item. **Decisão fail/ignore (100%):** ABORT sse `(this+0x2c == 1)` OU `(this+0x2c == 0 AND onError == 1)`; senão ignora e continua; o abort lança o HRESULT falhado (NVCommonPhaseImpl.h:202). Correcção **C422**: a decisão vive no próprio `CommonPhaseImpl::InvokePhase`, não só no chamador; a chamada de slot 14 em `0x1017efc7` é um setter no objecto de fase interior novo (CNVEnvironmentPhase/CNVStandardPhase), não CNVAppPhase::InvokePhase. Semântica de `this+0x2c` — hipótese apenas (~70%): override de política de erro no domínio {0,1,2} de `CConfigOnErrorEnum`. O ciclo de topo das fases App continua aberto (item 1291, parcial): só existem DUAS instanciações de `INVCommonPhaseImpl` (Env/Std); as fases App usam o InvokePhase autónomo (`0x1010f210`, slots +0x38/+0x54/+0x58, sem `call` directo); o chamador pode viver no EXE do instalador ou ser um iterador polimórfico.

### Cauda do InvokeApp (itens 1282–1287, Nível B/C / DESCOBRIR/CONFIRMAR, 100%)

`InvokeApp` (`0x10111410`): arg2 no-wait, arg3 wShowWindow (6 = SW_MINIMIZE em InvokePhase, 1 = SW_SHOWNORMAL em OnInstallClose), arg4 allow-foreground. Dois caminhos de lançamento: proxy `0x102c8d70` (saída redireccionada) e directo `0x102ee0a0` (CreateProcessW, flags `0x0A000400|0x01000000?`, STARTUPINFO 0x81). **Cauda (100%):** espera do processo (timeout `this+0x98`, 0 = infinito; poll `0x102ef630` + slot 21 do elemento), exit code via `0x102ef290` (throw `0xe0e0001e` se ainda a correr, E_FAIL se GetExitCodeProcess falhar), comparação com a lista SuccessCodes (`this+0x9c`) por `get_SuccessValue`/`get_RebootNeeded`; match → S_OK; **lista vazia + exit 0 → S_OK** ("Executable assumed completed successfully"); senão **`0xe0e00059`** ("Executable failed"). Interface `INVAppSuccessCode` (IID `{E309D885-F1EF-4471-9386-778F5F94FBC5}`), classe `CNVAppSuccessCode`; `0x101138e0` = get-current do TypedEnum (VARIANT→BSTR via VariantChangeType + QI para o IID). IAT/CFG: `0x1042e414` SysStringLen, `0x1042e478` VariantChangeType, `0x1042e480` VariantClear, `0x1042e194` DeleteCriticalSection, `0x1042e5ec` `__guard_check_icall_fptr` → stub no-op `0x10002900`. Iterador: `0x10050850` begin (QI para IID `0x10458520`; falha → E_INVALIDARG), `0x1004c3f0` predicado "tem mais" (slot 3 do enumerador) — resolve o residual R47 (**C424**). Helpers NVProcess.cpp: `0x102ef290` get-exit-code, `0x102ef630` predicado "processo terminou".

### `0xffffe2b1` NÃO FECHADO (item 1288, Nível B / DESCOBRIR, parcial)

Censo completo `0xffffe2xx` no Core (15 códigos): `0xffffe250` ×24, `0xffffe2a4` ×1, `0xffffe2a5` ×1, `0xffffe2a6` ×2, `0xffffe2a7` ×5, `0xffffe2a8` ×18, `0xffffe2aa` ×2, `0xffffe2ab` ×4, `0xffffe2ac` ×1, `0xffffe2ad` ×2, `0xffffe2ae` ×12, `0xffffe2af` ×8, `0xffffe2b0` ×1, `0xffffe2b1` ×18, `0xffffe2b2` ×7. Resolver `NvCV_GetErrorStringFromCode` implementado no utilitário OTA (`0x1400163a0`, 40 entradas −39..0 + especiais) — trata um intervalo DIFERENTE e NÃO descodifica os 0xFFFFE2xx do Core. **Âncora e2ac = MODEL, PROVADA (~95%):** devolvido em `0x180111fd2` quando o ponteiro em +0x1f8 é NULL, no ramo que faz log de 'TRTpkg is missing from the ' — **C423** refuta o mapeamento sequencial-descendente dos docs (b1=UNIMPLEMENTED). O único mapeamento sequencial-dos-docs consistente com MODEL é o de offset (valor = 0xFFFFE2B6 − índice_docs), que prevê **b1 = SELECTOR** (confiança do mapeamento ~60–65%: 1 âncora provada + 3 bons encaixes + vários fracos, nenhuma refutação dura). Segundo candidato: NVCV_ERR_UNIMPLEMENTED ~30% (encaixe comportamental, sem mapeamento ancorado). **Veredicto: o nome exacto de b1 continua DESCONHECIDO.** Residual para 100%: header nvCV.h do Maxine SDK com valores explícitos, PDB do Core, ou o resolver da DLL Maxine do OTA (fora de âmbito por A8/D-L2-1). **C425** refina e2a6: o mecanismo é 100% (wrapper `0x180087b20` devolve e2a6 sse a acção de saída do filtro é 3); o gloss "efeito não suportado" é interpretação, não mecanismo.

### Campo +24 e identidade 20/21 (itens 1289–1290, Nível B / DESCOBRIR, 100%)

**Campo +24 = empacotado (`minimumGpuSeries | minimumTensorCores<<32`):** id 20 → (30, 0), id 21 → (40, 0). Produtor `0x180092bc0` copia o qword para a entrada do vector +0x10; o `.node` expõe como `gpuRequirement.{minimumGpuSeries, minimumTensorCores}` (+ `action`, `minimumGpuArchitecture`). **Id 20 = Video Super Resolution; id 21 = Video Frame Generation** — prova que faltava na R47: tabela nome↔id DENTRO do Core (`'videoSuperResolution' → id 0x14=20`, `'videoFrameGeneration' → id 0x15=21`, em `0x180086acc`/`0x180086b0f`) + flag/chave `.node`↔Core + jump table SetObject (65→`0x5b3bd` enableVSR, 66→`0x5b3d6` enableVFG) + FAQ oficial (Ampere ↔ RTX 3060, Ada ↔ RTX 40). Isto fecha os itens 1212 e 1214 (parciais → por inteiro).

### Ciclo de topo App (item 1291, Nível B / DESCOBRIR, parcial)

Estreitado — só 2 instanciações `INVCommonPhaseImpl` (Env/Std); App usa o InvokePhase autónomo (`0x1010f210`, slots +0x38/+0x54/+0x58; sem `call` directo); chamador ainda aberto (EXE ou iterador polimórfico entre as 65 funções de slot 0x38). Resolveria: filtrar as 65 funções por QI para o CLSID App ou xrefs Ghidra sobre os dados da vtable; ou inspeccionar o EXE do instalador. **C426** corrige qualquer leitura do único `call *0x38(%edx)` directo (`0x10306c2f`) como ciclo do motor: chama o slot 14 da vtable primária (`0x1003ae10`), não InvokePhase; é um helper de release de refcount.

---

## §9 — PERGUNTAS ((8)/74, (8)/81, (17) — itens 1292–1296)

### (8)/74 — esquema + onde vive + quem lê: RESOLVIDO (item 1292, Nível B / DESCOBRIR, 100%)

`av_stream_dump_config = {enabled, dump_directory}`. **O ficheiro distribuído é `.bin`, não `.json`:** no payload existem `global_config.bin` (24.576 B) e `common_config.bin` (452 B) — nenhum `global_config.json`. O `.json` é o nome lógico/runtime e o nome do override do instalador (**C429** matiza a R47 §1.2). Onde vive em runtime: `%ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\config\global_config.bin` (leitor do Core `0x2c9f0`: `SHGetSpecialFolderPathW` CSIDL_COMMON_APPDATA 0x23 + `PathAppendW`); dumps em `…\dumps\`. O `0x2c9f0` faz lookup da chave (21 chars) num `std::map<std::string, Value>` e lê DUAS sub-chaves: `"enabled"` (bool, via `0x13390`) e `"dump_directory"` (string, via `0x13160`); struct de saída 0x68 B `{bool enabled @+0x00, std::string dump_directory @+0x08, …}`; se `enabled` e `dump_directory` não-vazio, cria a pasta e loga `"[CRMAIN] Created audio dumping folder successfully."` / `"Failed to create dumping folder"` / `"Dumping folder already exists."`. Quem lê no Core: UM chamador, o init `0x1f0a0` (`call 0x18002c9f0` em `0x18001fd27`); o mesmo `0x1f0a0` chama `0x470c0` (registador de defaults, referencia `"global_config.json"` como ficheiro-fonte das chaves `perf_monitor_stats_threshold_*`). O instalador escreve o `.json`: `super_config_helper.json` mapeia `global_av_stream_dump_config_enabled` / `global_av_stream_dump_config_dump_directory` → ficheiro `global_config.json` → alvos `av_stream_dump_config.enabled` / `.dump_directory`. No `.node`: a API de config valida o nome do ficheiro (tem de ser exactamente `"common_config.bin"` ou `"global_config.bin"`); resolver `0x50a80` recebe os dois nomes; parser de gateway lê daí. Isto fecha o item 1217 (parcial → por inteiro, para o esquema).

*Tradução CPU:* o esquema `{enabled, dump_directory}` + pasta de dumps `%ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\dumps\` é copiável tal como está; os valores por defeito deles não nos fazem falta.

### (8)/74 — valores por defeito: DESCONHECIDOS (item 1293, Nível D / DESCOBRIR, parcial — regra de parada)

Vivem dentro do `global_config.bin` ofuscado (24.576 B; entropia 7,118; 37,3% printable; 212 bytes distintos). Caracterização completa: prefixo comum de 13 B com `common_config.bin` (mesmo keystream ou cabeçalho em claro); **123 blocos duplicados de 16 B em 1.536** (ex.: espaçamento exacto de 320 B — registos de 320 B no plaintext preservados por cifra que mantém igualdades); IC com período candidato 32 ou 64 B. **Excluído (tudo tentado e registado):** XOR de 1 byte; XOR repetido keylen 1–40 ASCII + 2–32 UTF-16LE (crib-dragging, 0 hits); ADD/SUB repetido keylen 32/64; LZ4-block; zlib/bz2/lzma; resíduos mod 64. O que resolveria: a rotina de descodificação no binário (Core `0x69f40`/`0x1ece0`/`0x19b020` ou `.node` `0x6c790`/`0x98e60`/`0x98d00`) ou a `global_config.json` real de uma instalação. **Regra de parada: não se volta a este alvo sem um dos dois.**

### (8)/81 — mecanismo mapeado; nomes DESCONHECIDOS (item 1294, Nível B / DESCOBRIR, parcial)

Builder do objecto de estado da preview no `.node` (`0x91fc0` + wrapper `0x92280`): layout completo do struct nativo (15 propriedades: `ready` +0x00, `paused` +0x01, `ended` +0x02, `hasAudio` +0x03, `hasVideo` +0x04, `muted` +0x05, `currentTime` +0x08 double, `duration` +0x10, `volume` +0x18, `playbackRate` +0x20, `frameRevision` +0x28 i64, `teardownFailed` +0x30, `error` +0x38 string, `event` +0x58 string; wrapper acrescenta `ok`, `pending`, `wasPlaying`, `frameDataUrl`, objecto aninhado sob `state`). Confirmado do lado JS (`describeNativePreviewState` lê exactamente estas propriedades). A notificação de mudança de estado é OUTRO enum: handler `NotificationEventFromCore` (caso 5) constrói `{state_type, previous, current, state_data}` com `state_type` ∈ {1,2,3} — **enum DIFERENTE do 1–6**. **Nomes dos estados 1–6: DESCONHECIDOS** — nenhum literal em nenhum binário os nomeia (`.node` por inteiro: 0 ocorrências de `playing|paused|seeking|seeked|stalled|buffering|suspended`; renderer: ocorrências são eventos DOM do `HTMLMediaElement`, não tabela de estados; Core: registo `std::map<int, StateObj>` sem nomes). **C427** corrige a R47 §1.3: o campo `event` TEM referências `lea` no `.node` (VA correcto `0x180127850`, não `0x180127f50`); os VAs das propriedades em R47 §1.3 são file offsets, não VAs (VAs verdadeiros = +0x1A00 — armadilha registada). O que resolveria: fonte/PDB ou teste vivo (A16). **Regra de parada aplicada.**

### (17) — fórmula por píxel RESOLVIDA via PTX (item 1295, Nível B / DESCOBRIR, 100%)

Os 5 payloads PTX do `.nv_fatb` NÃO estão "entremeados com binário" (R47 §1.9) — estão comprimidos em **LZ4-block**. A frente KE escreveu o descodificador; esta frente re-executou-o e obteve saídas **byte-idênticas (SHA-256 iguais)**: rotação 1.368→6.272 B (2 entries), YUV↔RGB 22.424→279.170 B (~50), composição 7.984→55.057 B (15), blur 3.040→8.928 B (1), vinheta 1.160→4.244 B (1); total 35.976→353.671 B, ~69 entries. **C428 refuta a R47 §1.9:** o `cuobjdump` NÃO é preciso para ler o PTX. Fórmulas lidas: **composição** — `out_c = dst_c + (src_c − dst_c) × A/255`, com `A` = byte alfa, arredondamento +0.5 e truncagem (`cvt.rzi`), constante 1/255; é o Porter-Duff "over" standard; **YUV→RGB** — `Y' = Y − yuvOffsets[0]` etc., matmul 3×3 `matYuv2Rgb` + clamp [0,255] (os VALORES numéricos da matriz continuam fora do binário — no cubin o `.nv.constant3` está a zeros e a matriz é carregada em runtime pelo host; ver item 1227); **rotação** — `dst[y·stride + x·4] = src[(H−1−y)·srcStride + (W−1−x)·4]` (180° por inversão de índices); **blur** — soma ponderada de vizinhos por cadeia de `fma`; **vinheta** — coordenadas normalizadas em dois segmentos elípticos, limiar 1.0. **Tecto absoluto mantido: NENHUM KERNEL DE WARP/GAZE/COPY/CONVERT no fatbin do Core** — a matemática do olhar vive no `nvARPose.dll`/modelo. Isto fecha o item 1219 (parcial → por inteiro, para a fórmula).

*Tradução CPU (por referência):* o "over" por píxel deles é EXACTAMENTE o nosso (`dst + (src−dst)·A/255`, +0.5, truncar); a conversão YUV↔RGB é matmul 3×3 + offsets + clamp; a rotação de 180° é inversão de índices. Nada de novo a implementar — a confirmação é que as nossas fórmulas são as mesmas que as deles.

### (17) — bytes SASS: DESCONHECIDO-por-ferramenta (item 1296, Nível D / DESCOBRIR, parcial)

Nenhuma ferramenta CUDA nesta máquina (re-verificado em 6 vias: `which`, `dpkg`, `pip`, `find /`, `ls /opt`, Ghidra sem processador CUDA/SASS). O que fica por ler é exactamente: os **bytes SASS literais** dos 5 cubins ELF; os **nomes dos atributos `.nv.info`** por kernel; os **valores numéricos da matriz YUV** (a zeros no cubin, carregados em runtime). Ângulo futuro registado (não tentado — fora do escopo): o `envydis` do projecto envytools (desmontador SASS open-source, cobertura Maxwell parcial). **O que a (17) perguntava — a fórmula por píxel — está respondido sem o toolkit.** O SASS guardaria só o custo exacto por píxel no GPU — irrelevante para o nosso orçamento de <33 ms na CPU.

---

## §10 — RING (anel produtor→consumidor: flip, M3, M4, TLS — itens 1297–1323)

Convenção de offsets (correcção de base, vale para toda a frente): o objecto que `0xe780` recebe em `rcx` é o **sub-objecto pin em `filtro+0x168`** (`rbp = rbx−0x168` em `0xe81e`). Todos os offsets "pin-relativos" somam `+0x168` para a base do filtro.

### R48-1 — Multiplicador `+0x1880` = sinal de flip (item 1297, Nível A / DESCOBRIR, 100%)

Não existe campo multiplicador separado. `pin+0x1880` = **`filtro+0x19e8`, o sinal de flip, dword ±1**. Único escritor: o construtor do filtro `0x6100` (−1 inicial; depois `ebx = ±1` conforme as flags de app, com lock do mutex global `0x78950`). **OBS fica com −1, apps `0x0100` (discord, teams, chrome, slack, msedge, firefox, twitchstudioagent) com +1, desconhecidas com +1.** Construtor de media types `0xe240`: `biHeight = h × filtro+0x19e8`. Referência pública: `VIDEOINFOHEADER.biHeight` — sinal negativo = imagem top-down (MSDN `BITMAPINFOHEADER`).

*Tradução CPU:* o flip vertical não é um parâmetro de geometria — é o **sinal de `biHeight`**, decidido uma vez por app (OBS −1, resto +1), e o override acontece quando a app negoceia com o sinal trocado (ver item 1298).

### R48-2 — Flag `+0x187c` = byte de flip (item 1298, Nível A / DESCOBRIR, 100%)

`pin+0x187c` = **`filtro+0x19e4`, o byte de flip** (0x00/0x01/0xFF). Escritores: ctor `0x61e5` (0) e `0x6309` (0x01/0xFF, mesma regra de app), mais `0xe780` em `0xe996` (=1, override). Leitores: `FillBuffer` em `0x90be` (passa-o como arg `flip` a `CopyFromSharedSurface`) e `0xef00` em `0xefc3`. O "flag sem leitor" da R47 dissolve-se. Gate de `0xe780` (só OBS): se `biHeight`/`biWidth` coincidem com o sinal → sai; se não → log `"invalid mt"`, `[filtro+0x1a02]=1` (flag que faz o `FillBuffer` abortar); re-verificação com valores absolutos: se só o sinal difere → log `"Apps requested format does not honor height multiplier.Overriding flip_y."`, `[filtro+0x19e4]=1` (override: vira o byte de flip de `0xff` para `1` quando o OBS negoceia com o sinal trocado).

### R48-3 — `0xe780` = slot 3 da vtable `0x59828` (item 1299, Nível B / CONFIRMAR, 95%)

Vtable em **`0x59828`** = `[0xe6d8, 0x7cb8, 0xe758, 0xe780, 0x9630, 0x9d50, 0x9e40, 0x619e8]` (8 entradas); **`0xe780` é o slot 3**. Nome COM do slot 3 não está no binário (parecido com `CheckMediaType`/`QueryAccept`, ~70% — assinatura (objecto, media type) + override de flip). Thunks próximos que ajustam `this` confirmam herança múltipla. **C433** corrige a R47: não é slot 0 de uma tabela em `0x59840`.

### R48-4 — Defaults do ctor `0x6100` + 12 resoluções (item 1300, Nível B / DESCOBRIR, 100%)

Defaults: `+0x1b4=0`, `+0x1bc=640`, `+0x1c0=360`, `+0x1c8=0x51615` (333333 = 10⁷/30, duração de quadro a 30 fps), `+0x19ec=640`, `+0x19f0=360`, `+0x19f4=4`, `+0x19fc=0xe1000` (921600), `+0x1a00=1`, `+0x1d8=0x41f00000` (30.0f fps), `+0x1b0=−1`, `+0x19e8=−1` inicial. Tabela de 12 resoluções em vcam `0x591d0` (mesma da OL-19). Caminho SetFormat (~`0xcb00`): crop → w/h/total; loop na tabela acha o índice (w,h) → `+0x1a20`. Ctor instala 7 vtables; `CRITICAL_SECTION` em `+0x188`; chama `0xe240` e `0x10010`.

### R48-5 — Construtor de media types `0xe240` (item 1301, Nível B / DESCOBRIR, 100%)

Constrói 12 objectos `CMediaType` (um por resolução) no vector `filtro+0x1a30`; cada um: `+0x30=0x28`, `+0x34=w`, **`+0x38 = h × filtro+0x19e8` (biHeight = h × sinal de flip!)**, `+0x3c=índice+1`, `+0x40=índice`, `+0x28=[rdi+0x1c8]` (duração), `+0x50=0`.

### R48-6 — Gate/override do OBS em `0xe780` (item 1302, Nível A / DESCOBRIR, 100%)

Ver item 1298 (gate completo com os dois logs `"invalid mt"` e `"Overriding flip_y."`).

### R48-7/8/9 — M3: abertura, ficheiro de 13 bytes, canal de feedback VDC (itens 1303–1305, Nível B / DESCOBRIR, 100%)

**M3 = canal de feedback VDC (Video Data Consumed), NÃO os quadros** — **C430** corrige a R47 §5.4 ("M3 (dados, w×h)"). Abertura pelo consumidor: `0x163d0` → `0x14b40` → `0x14090` (poll de `GetFileSizeEx` até tamanho > 0, timeout 30 s; poll do dword `vista[0]` até == 2 (pronto) ou == 3 (erro), timeout 30 s; desmapeia e remapeia). Lado produtor (Core `0x211200`): `0x20d800` cria o ficheiro M3; `0x20d660` → ficheiro M3 tem **13 bytes**; mapeia via `0x20d280`; `lock cmpxchg vista[0]` 0→1; `xchg vista[0]=2` (pronto). Layout M3: `+0x0` dword estado (0 fresco → 1 mapeado → 2 pronto; 3 = erro), `+0x8` dword contador de consumidos, `+0x4`/`+0xC` desconhecidos (zero). Consumidor `0x17280`: após CADA quadro do `FillBuffer` faz `lock incl [vista+0x8]`; log rate-limited (teto 300) `"Video Data about to be consumed"`. Monitor `0x212190`/`0x212270` (item 1313). Referências públicas: Win32 `CreateFileA`/`CreateFileMappingA`/`MapViewOfFileEx`/`GetFileSizeEx`/`SHGetSpecialFolderPathW` (CSIDL_LOCAL_APPDATA `0x23`).

### R48-10 — M1 = os quadros de vídeo (item 1306, Nível B / CONFIRMAR, 100%)

Prova: `CopyFromSharedSurface` `0x15a94–0x15b1b` exige `[conn+0x1980]`/`[conn+0x1988]` (desc M1) não-zero; vista=`[desc-mapa+0x0]`, tamanho=`[+0x8]`; valida `filtro+0x1978 × filtro+0x1970 == tamanho` e `w*h*4 <= tamanho`; cabeçalho=`[conn+0x1960]` (vista M2) com `+0x24==w`, `+0x28==h`.

### R48-11 — M2: origem por `memcpy` (item 1307, Nível B / DESCOBRIR, 100%)

Produtor: `memcpy` (dst=`[produtor+0x3198]` vista M2, src=`produtor+0x18c0`, len `0x18d8`) em `0x211a50`. M2+`0x0` = magic `0x7a28635c`; M2+`0x8` = `0x18d8`; M2+`0x18` = `0x1898`; M2+`0x10` = checksum (por `0x14500` sobre produtor+`0x88`, len `0x1898`); M2+`0x1840` = bytes por quadro (`([rbx+0xc]>>3) × [rbx+8] × [rbx+4]` = w×h×bpp/8); M2+`0x1848` = nº de slots; M2+`0x184c`/`0x1870`/`0x1894` = nomes codificados M1/M3/M4; M2+`0x18b8` = `0x14`. Chave de 23 chars `"8257aa14f57b434a6b2a98c"` em vcam `0x5af00` e Core `0x265fe0` (idêntica) — a MESMA chave do hash SHA-256 da OL-20 (prefixo). Validação M2 no consumidor (`0x163d0`): `memcpy(filtro+0x88, vista M2, 0x18d8)`; cópia+`0x18`==`0x1898`, cópia+`0x18b8`==`0x14`, cópia+`0x0`==magic; tamanho da vista M2 tem de ser exactamente `0x18d8`. **C431** corrige a R47: os nomes estão em **produtor+`0x310c`/`0x3130`/`0x3154`**, aparecem em **M2+`0x184c`/`0x1870`/`0x1894`** e são lidos pelo consumidor em **filtro+`0x18d4`/`0x18f8`/`0x191c`**.

### R48-12 — `FillBuffer` dest = `IMediaSample::GetPointer` (item 1308, Nível B / CONFIRMAR, 100%)

`FillBuffer` `0x8680`: em `0x902e`, `call *0x18(%rax)` — **vtable slot 3 de `IMediaSample` = `GetPointer(BYTE** ppBuffer)`**; `[rsp+0x58]` = buffer de dados da sample, passado como `dest` a `CopyFromSharedSurface` e a `0xf1c0`. Antes da cópia, a `CRITICAL_SECTION` do filtro em `+0x188` é tomada (`EnterCriticalSection`). Computação de tempo por QPC; gate `filtro+0x1a59`/`+0x1a5a`; após a cópia põe `[resultado de 0x137d0 +0x14]` = 1 (sucesso), 3 (falha da cópia), 2 (falha do gate).

### R48-13/14/15/16 — M4: payload, produtor, cabeçalho, ciclo de vida (itens 1309–1312, Nível B / DESCOBRIR, 90–100%)

**Payload do M4 = duas listas de PIDs** (DWORDs), até `0x100` = 256 entradas cada (0x400 B por região): slot 1 em `+0x14` (comprimento em `+0x10`), slot 2 em `+0x418` (comprimento em `+0x414`). Produtor: **`0x212dc0` = "VDC App Tracker function"** (logs `"VDC App Tracker function exited with status: "`, `"Null context passed to VDC App Tracker function"`; classe `"Video Consumption App Tracker "`); faz diff old-vs-new das 4 listas nomeadas (`"local streaming active list"`, `"shared streaming active list"`, `"local DLL loaded list"`, `"shared DLL loaded list"`); resolve PIDs para nomes (`GetModuleBaseNameA` + `OpenProcess`); cada valor > `0x100` é clampado a `0x100` com erro `0xfffffd9b` e log `"... count overloaded: "`. Consumidor — duas funções gémeas: **`0x17410` = lista DLL-loaded, slot 1** (se `sil!=0` → `0x17160` adicionar PID; senão, se `[vista+0x10]!=0` → `0x17360` remover PID); **`0x175a0` = lista streaming-active, slot 2** (mesma forma). `0x17160` (adicionar): len >= `0x100` → erro `0xfffffd9b` + `"Cannot add process id in list, max limit reached"`; `0x17360` (remover): lê `filtro+0x19c0` (PID próprio); se 0 → `"Invalid current pid"` + erro `0xfffffd9c`. **Ciclo de vida (100%):** add DLL em `0xa010` (media type aceite), remove em `0x6db0` (destructor do filtro); add streaming em `0xd142` (Run), remove em `0xd280` (Stop). **Cabeçalho M4 (0x18 B + 2 slots):** `+0x0` lock A, `+0x4` lock B, `+0x8` refcount/pendentes, `+0xc` em-curso (incrementado uma vez por chamada de `0x212dc0`, decrementado na saída). **C434** corrige a R47: o dword esperado em loop é **M4+`0x8`** (`[rbx+4]` com `rbx=vista+4`); M4+`0x4` é um lock, M4+`0x8` é o refcount, M4+`0xc` é o contador em-curso.

### R48-17 — `0x212190` = função VDC Monitor (item 1313, Nível B / CONFIRMAR, 100%)

Callback guardado pela fábrica `0x20d1f0` num objecto de 0x10 B. Logs: `"VDC Monitor function function exited with status: "`, `"Null context passed to VDC Monitor function"`. Worker `0x212270`: verifica `produtor+0x3228` (desc M3), chama `0x20ea50` (timestamp), põe `+0x3290=1`, deadline = agora + `[rsi+0x18a8]*1000`, lock em `+0x3230`, chama `0x20e0a0` — espera que o consumidor incremente o contador; estados 1/2/3 com logs `"Video data consumed -- sink is active"`, `"Sink is active, but video data not produced for a short duration -- try start streaming again..."`, `"Video data not consumed for a short duration"`, `"Video data consumed after short inactivity"`.

### R48-18 — Gate `0xd7770` (item 1314, Nível B / DESCOBRIR, 85% por inteiro)

`0xd7770` é uma função real (prólogo provado por desmontagem directa dos bytes — o `core_dis.txt` desincronizou na região `0xc110` e "engoliu" o prólogo de `0xc1a10`). Chama `0xc1a10` em `0xd786f` (valida `rcx==0` → erro `−0x29`, zera `[rcx+0x68]`). Gate: byte `+0x28c` tem de ser igual ao byte de entrada `sil`, senão erro `0xffffdc70`; `+0x2b4` tem de ser 0, 1 ou 2, senão erro `0xffffdc72`. Depois preenche a struct de saída (`+0x18=1`, `+0x1c = (sil != [rbx+0x28d])`, `+0x20=[rbx+0x290]`, `+0x24=[rbx+0x294]`, `+0x28=[rbx+0x2b0]`, `+0x30=[rbx+0x2d0]`). Falta para 100%: corpo completo de `0xc1a10` e o chamador de `0xd7770`.

### R48-19 — Sessão+`0x2d0`: nenhum escritor não-zero (item 1315, Nível C / CONFIRMAR, 85% por inteiro)

Nenhum escritor no Core põe sessão+`0x2d0` a um valor não-zero: o ctor `0xd65c0` escreve 0; o init em massa `0x21750–0x218f0` zera-o; a cópia em `0x213c4` só preserva o valor. Única leitura no Core: `0xd78d3` (copiado para a struct de saída de `0xd7770`). O `.node` `0x90de0` escreve o `+0x2d0` do wrapper `.node`, **não** o da sessão do Core — structs diferentes. **Conclusão: o teto está efectivamente sempre a 0 (desactivado) no Core.**

### R48-20 — Init `+0x2b4`: −1 → 1 (item 1316, Nível B / DESCOBRIR, 90% por inteiro)

Ctor `0xd65c0`: `+0x28c = si` (word), `+0x28e = sil` (byte), `+0x2b0 = esi`, **`+0x2b4 = −1`** (sentinela "por definir", inválido para o gate), `+0x2c8 = −1`, `+0x2d0 = 0`. A função em `0x12127d–0x1212a5` põe o estado válido: `+0x2a0=0x15` (21), `+0x2ac=0`, `+0x2a4=0.5f`, **`+0x2b0=2`, `+0x2b4=1`**.

### R48-21 — Struct TLS `0x137d0` (item 1317, Nível B / DESCOBRIR, 90% por inteiro)

**`0x137d0` NÃO é um acessor do M4 — é um acessor TLS** (**C435**): devolve ponteiro para uma struct thread-local em `0x789e0`, com inicialização lazy. Gate do `FillBuffer`: `[rax]` tem de ser 2 ou 1 e `[rax+0xc]` tem de ser 1, senão salta. O campo `+0xc`: **1 = streaming activo** (posto em `0xd131`, na transição Run de `0xd0b0`), **3 = parado** (posto em `0xd26f`). O `FillBuffer` consulta o estado de streaming **por thread**, não o M4. `0xd0b0` (Run/Active) também põe `filtro+0x1a58=0x0101`.

### Residuais RING (itens 1318–1323, parciais — listagem da R49)

- **1318 (R48-RING-22, 60%):** corpo completo de `0xc1a10` (só prólogo + validação de `rcx` + `[rcx+0x68]=0` provados). Resolveria: desmontar a partir dos bytes (`objdump -D -b binary` ou capstone, pois o `core_dis.txt` desincroniza ali).
- **1319 (R48-RING-23, 50%):** preenchedores das listas locais do produtor (array `produtor+0x36c8`, contagem `+0x32c0`). Resolveria: rastrear os escritores por grep de `0x36c8(`/`0x32c0(` no `core_dis.txt`.
- **1320 (R48-RING-24, 40%):** escritor de `produtor+0x31f8` (nº de slots do M1).
- **1321 (R48-RING-25, 40%):** algoritmo do checksum M2 (função `0x14500`, sobre produtor+`0x88`, len `0x1898`). Resolveria: desmontar `0x14500` (vcam).
- **1322 (R48-RING-26, 50%):** semântica exacta dos helpers de lock M4 `0x15110`/`0x15480`/`0x17960`. **Reconciliação OLHOS↔RING (§11):** o `0x17960` foi resolvido pela frente OLHOS (OL-16, item 1261, 95%) — fica só `0x15110`/`0x15480` por ler.
- **1323 (R48-RING-27, 70%):** nome COM do slot 3 (`0xe780`, ~70% CheckMediaType/QueryAccept). Resolveria: diff das vtables + identificar `0x200e0`.

---

## §11 — Correções C389–C435 (47)

| # | Frente | Correcção |
|---|--------|-----------|
| C389 | KE | "78 símbolos dos 5 cubins" → **73** (R47). |
| C390 | KE | KE-5 a 100% — bloqueado na R47 — **superado** (terceiro caminho: PTX LZ4 + matriz host). |
| C391 | KE | "Nem o SASS distinguiria R de B" — precisão: vale só para a família composite/blend; os kernels YUV→RGB distinguem R de B via `matYuv2Rgb`. |
| C392 | Q1 | `0x205e90` devolve o **ÍNDICE** do modo correspondente (0 se nenhum), não a contagem. |
| C393 | Q1 | Classes 54/55 trocadas na R47 → 54 = HEVS/HEVC_ES, 55 = catch-all `"Other"`. |
| C394 | Q1 | Ordem de args de `0x1fd750` → sem parâmetro `&flag`; 6.º stack arg é `&den` (init 1). |
| C395 | Q1 | GUID `0x25dd48` → MF_MT_YUV_MATRIX, não MF_MT_VIDEO_PRIMARIES. |
| C396 | Q1 | "Outros sítios `*0x108` são objectos diferentes, não IMFActivate" → são `IMFActivate::ActivateObject`; só `0xef877` não é (Telemetry). |
| C397 | Q2 | `FUN_180048d20` NÃO procura o nome — faz o parse (`strtol`, base 10) do sufixo depois de `'?'`; os `find` são `0x6b570` com as chaves `'baked-avatar-image'` e `'?'`. |
| C398 | Q2 | A origem de `*param_4` do builder NÃO é JS — é a notificação do Core (tipo 6, captura PNG em memória); o envelope é construído por `0x5d800`. |
| C399 | Q2 | O "segundo leitor" `0x4e1c0` é o método JS `'GetAllAvatar'`; o veredicto "escritor não existe" passa de busca por grep a prova exaustiva por 4 métodos. |
| C400 | Q3 | **REVOGADO** — a R47 errou o VA de `NvAR_CudaStreamDestroy` (`0x1802490f8`, não `0x180248af8` que é `"model"`); o Core **destrói** os streams dos stages (thunk `0x154f60`, teardown `0x143cc0`). |
| C401 | Q3 | `0x13f100` é o dtor do *struct*; o teardown com destruição do stream é **`0x143cc0`**. |
| C402 | Q3 | A criação em `0x143190` é guardada pelo conjunto *desejado* + lista de efeitos; `0x140670`/`0x141280` criam-se-faltar e **revinculam-se-existir**. |
| C403 | Q3 | Só `0x140670` chama `0x142050`; `0x141280` é o criador de **blend-layer**, não uma variante de `0x140670`. |
| C404 | Q4 | O tamanho após resize do vector `+0x218` é **idx exactamente**, não idx+1. |
| C405 | Q4 | R é **provavelmente o frame rate** (~85%), não índice de rácio de aspecto (16:9→8, 4:3→6, 1:1→5); contraprova: `0x14c1b0` usa o mesmo rácio como aspecto no FaceTrack. |
| C406 | Q4 | Item aberto da R47 Q4-4 ("mutexes do descritor por provar") fechado — **nunca bloqueados**. |
| C407 | Q4 | R46 Q4-5 ("6 bytes do desc48 sem leitor") **refutado para os 6** — todos têm leitor em `0x131e40`. |
| C408 | Q4 | R47 Q4-1 ("consumidor vivo da qualidade por provar") — **provada a ausência no Core**; os `+0x1c` lidos em `0x8f610` são de um elemento de preset próprio. |
| C409 | OLHOS | `0x19d0d0` e `0x19e650` NÃO têm ~5,5 KB cada (377 B e 400 B); o span da R47 cobre ~14 funções. |
| C410 | OLHOS | `0x13ce60` NÃO tem 40 B nem é "o helper seguinte é `0x13ce88`" — a função real é `0x13ce60`–`0x13cf57` = **253 B**; `0x13ce88` é endereço INTERIOR. |
| C411 | OLHOS | A divisão em `0x7ce0` é **/20**, não /10. |
| C412 | OLHOS | `0x16160` NÃO é um "scalar deleting destructor" — é o **accessor lazy do singleton consumidor** (devolve sempre `0x180075120`). |
| C413 | OLHOS | O caminho de falha de `0x178a0` NÃO termina num `call 0x1f1f2` sem retorno — termina num **throw de excepção C++**; o `int3` é padding. |
| C414 | OLHOS | `0x17960`: `+0x8` = slot de notificação, `+0xc` = contador de watchers, `2` = código "lista mudou"; B fica preso de propósito (handoff) e é o monitor quem o liberta. |
| C415 | OLHOS | OL-13 da R47 falava de "3 vectores de 8 B" — **são só 2 vectores**; `nó+0x18` é um escalar (a stream principal). Gates `+0x21c`/`+0x24c` a 100%. |
| C416 | GRAFO | Em commit `0x134470`, `*param_1` é o begin do vector em `handle+0x00` (não um "ponteiro de objecto interno"). |
| C417 | GRAFO | Lista R47 de escritores de `handle+0x1a8`: falta `0x137c10` (compositor retarget, põe `+0x1a8 = 0` e `+0x1d4 = 0`). |
| C418 | GRAFO | A função "apply" começa em `0x57110` (`.pdata` do `.node`); `0x5711a` é +0xa dentro dela. |
| C419 | GRAFO | O "NO FUNCTION AT 0x9ab0" no Ghidra foi erro de formato de endereço (`"18009ab0"` em vez de `"180009ab0"`). A função existe. |
| C420 | GRAFO | "0x57bff objId 24 size 32" estava errado — `0x57bff` é a cauda partilhada do switch de modos. |
| C421 | GRAFO | O `FrameConfig` tem **0x80 B** de campos copiados (não "~0xf8 B"). |
| C422 | OTA | A decisão fail/ignore vive no próprio `CommonPhaseImpl::InvokePhase`; a chamada de slot 14 em `0x1017efc7` é um setter no objecto de fase interior novo, não CNVAppPhase::InvokePhase. |
| C423 | OTA | **e2ac = MODEL**, provado; o mapeamento sequencial-descendente dos docs (b1=UNIMPLEMENTED) está refutado; o mapeamento consistente com MODEL prevê b1=SELECTOR. |
| C424 | OTA | Residual R47 sobre `0x1004c3f0` resolvido: é o predicado "tem mais" do iterador. |
| C425 | OTA | e2a6: o mecanismo é 100% (acção de saída do filtro == 3); o gloss "efeito não suportado" é interpretação, não mecanismo. |
| C426 | OTA | O único `call *0x38(%edx)` directo (`0x10306c2f`) NÃO é o ciclo do motor — é um helper de release de refcount. |
| C427 | PERGUNTAS | O campo `event` do objecto de estado **TEM** referências `lea` no `.node` (VA correcto `0x180127850`); os VAs das propriedades em R47 §1.3 são file offsets, não VAs (+0x1A00). |
| C428 | PERGUNTAS | "O PTX precisa do `cuobjdump` para separar texto de binário" — **REFUTADO**: os payloads PTX são **LZ4-block**, descodificados sem toolkit. |
| C429 | PERGUNTAS | "Não existe nenhum `global_config.json` no payload" — **MATIZAR**: o ficheiro distribuído é `global_config.bin`; `global_config.json` existe como nome lógico/runtime e override do instalador. |
| C430 | RING | R47 §5.4 "M3 (dados, w×h)" — **M1 são os quadros de vídeo; M3 é o canal de feedback VDC de 13 bytes.** |
| C431 | RING | R47 mistura de offsets — os nomes estão em **produtor+`0x310c`/`0x3130`/`0x3154`**, aparecem em **M2+`0x184c`/`0x1870`/`0x1894`**, lidos pelo consumidor em **filtro+`0x18d4`/`0x18f8`/`0x191c`**. |
| C432 | RING | R47 "height multiplier" `+0x1880` — **é o sinal de flip `filtro+0x19e8` (±1)**; não existe campo multiplicador separado. |
| C433 | RING | R47 slot da vtable — **`0xe780` é o slot 3 da tabela em `0x59828`**, não slot 0 de uma tabela em `0x59840`. |
| C434 | RING | R47 "M4+0x4 esperado em loop" — o dword esperado em loop é **M4+`0x8`**; M4+`0x4` é um lock, M4+`0x8` é o refcount, M4+`0xc` é o em-curso. |
| C435 | RING | **`0x137d0` não é um acessor do M4** — é um acessor TLS de uma struct por thread. |

### Reconciliações entre frentes (síntese)

1. **KE ↔ PERGUNTAS (descodificador LZ4):** a frente KE escreveu `ke5_ptx_lz4.py` e descodificou 5/5 (68 `.entry`); a frente PERGUNTAS re-executou-o sobre os payloads da R47 e obteve saídas **byte-idênticas (SHA-256 iguais)**. Contagem: KE 68 exacto; o "~69" da PERGUNTAS é a soma aproximada (fatbin 1 tem "~50" entries) — sem conflito de substância. Os tamanhos descodificados coincidem exactamente nas duas frentes (6272 / 279170 / 55057 / 8928 / 4244 B).
2. **Q3 ↔ Q4 (destruição do stream):** Q3 revoga a R47 e prova a destruição (thunk `0x154f60`, teardown `0x143cc0`); Q4 identifica `0x19e4f0` = `cudaStreamSynchronize` como o dreno que corre nesse mesmo teardown antes de destruir — complementar, sem conflito.
3. **GRAFO ↔ Q2 (`0x5b170` / apply):** GRAFO mapeia a direcção JS→Core (apply `0x57110` modo 4 → `0x502e0` → export `0x9ab0` → setter `0x5b170`); Q2 mapeia a direcção inversa Core→JS (notificação `0x5db50` → tsfn → builder `0x5c560` → JS). Direcções diferentes, sem conflito. Nota: o `0x57110` do GRAFO e o `0x5db50` do Q2 são funções distintas — não confundir.
4. **OLHOS ↔ RING (`0x17960`):** OLHOS OL-16 resolve `0x17960` (95%, item 1261); o item RING-26 (1318→1322) listava-o como aberto a 50% — fica estreitado: `0x17960` fechado, só `0x15110`/`0x15480` por ler.
5. **OLHOS ↔ RING (`0x7ce0` / `0xe780`):** funções e vtables distintas — OLHOS `0x7ce0` é o índice 8 da vtable secundária do stream (`0x1800596a0`, em stream+0x78); RING `0xe780` é o slot 3 da vtable do pin (`0x59828`, em filtro+0x168). Complementares, sem conflito.
6. **Q4 ↔ GRAFO (`0x136910`):** Q4-5 diz que `0x136910` não lê directamente os offsets da cópia desc48; GRAFO R48-2 diz que `0x136910` escreve `+0x1d0=1`. Complementar.
7. **KE ↔ PERGUNTAS (matriz YUV):** KE prova os valores da matriz (host `0xecb30`, BT.601); PERGUNTAS prova as fórmulas com a matriz como constantes carregadas em runtime (a zeros no cubin). Consistente: os valores vivem nos globais host e são copiados via `cudaMemcpyToSymbol` (item 1227).
8. **Q4 (R=fps) — ressalva registada:** a correcção **C405** leva a contraprova explícita (`0x14c1b0` usa o mesmo rácio como aspecto no FaceTrack); o escritor de modo`+0x0c`/`+0x10` continua por identificar (R49) — R fica a ~85%, não 100%.

---

## §12 — Checklist (33 entradas novas [ ] + 1 por referência)

Secção "Traduções CPU (Rodada 48)" acrescentada ao `CHECKLIST_NOSSO.md` (canónico + 2 espelhos, md5 verificados — ver §16). Distribuição: KE 4, Q1 3, Q2 1, Q3 3, Q4 4, OLHOS 16, GRAFO 0, OTA 0, PERGUNTAS 1, RING 1; + 1 por referência ((17) — as fórmulas confirmam as nossas).

**Parciais antigos que viraram por inteiro (9):** 1170 (KE-5 — PTX LZ4 + matriz host), 1178 (Q2-5a — escritor dos arrays não existe), 1179 (Q2-5b — 5.º qword = ponteiro da imagem), 1194 (OL-13 — barreira pré-Run a 100%), 1207 (OL-3 — nome exacto do método NAPI `CoreCommApi`), 1212 (OT-5d-a — 20=VSR / 21=VFG), 1214 (OT-5d-c — campo +24 empacotado), 1217 ((8)/74 — esquema da config de dump; valores por defeito ficam como novo parcial 1293), 1219 ((17) — fórmula por píxel via PTX; bytes SASS ficam como novo parcial 1296).

**Ficam parciais:** 1101, 1102, 1105, 1106 ((8) — chave 74 esquema resolvido, 81 nomes + valores por defeito ainda DESCONHECIDOS), 1107, 1111, 1112, 1114, 1115, 1116, 1117, 1118, 1124, 1125, 1126, 1127, 1145, 1166, 1167 ((99) — e2ac=MODEL provado, nome de `0xffffe2b1` por fechar), 1178→por inteiro, 1179→por inteiro, 1188 ((107) — interior ainda DESCONHECIDO), 1195 ((80)/1100), 1210 ((99) — nome de `0xffffe2b1` DESCONHECIDO, SELECTOR ~60%), 1215 (EF-1/EF-2/(80)), 1218 ((8)/81 — mecanismo mapeado, nomes DESCONHECIDOS), 1230, 1236, 1237, 1241, 1246, 1247, 1248, 1249, 1250, 1251, 1252, 1253, 1265, 1268, 1288, 1291, 1293, 1294, 1296, 1318, 1319, 1320, 1321, 1322, 1323 (novos parciais desta rodada).

---

## §13 — Triagem do §0(f), 8 desconhecidos, gaps

**Triagem das 107 perguntas do §0(f) após a R48: 80 resolvidas, 24 estreitadas, 3 abertas.** Antes da R48: 79 resolvidas, 25 estreitadas, 3 abertas. Resolvida nesta rodada (1, de estreitada): **(17)** — a fórmula por píxel está respondida sem o toolkit (PTX LZ4 descodificado e verificado; só os bytes SASS literais ficam bloqueados por ferramenta, como residual do item 1296). Estreitada de novo (1): **(8)** — chave 60 resolvida (R47), chave 74 esquema resolvido (R48, item 1292), chave 81 mecanismo mapeado (R48, item 1294) — nomes dos 6 estados e valores por defeito continuam DESCONHECIDOS. **Abertas (3): (6), (31), (48) — todas A16 (teste vivo, fim da fila).**

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Detalhe do estreitamento desta rodada: #2 (campo +24 e 20/21 fechados a 100%, itens 1289–1290; nome de `0xffffe2b1` por fechar, item 1288; ciclo de topo App por fechar, item 1291); #3 (fórmulas dos kernels por PTX, item 1295; interior do modelo por fechar); #4 (`handle+0x00` e `+0x1d0=1` fechados, itens 1269–1270; tempo de vida do stream fechado, item 1244; internos do pós-processamento e Transfer PFG/PBG por fechar, itens 1247/1250); #6 (inalterado em substância — o que o efeito faz com EnableLookAway por fechar); #8 (esquema da config de dump resolvido, item 1292; nomes dos estados 1–6 e valores por defeito por fechar, itens 1293–1294).

**Gaps G1–G22:** 10 fechados, 6 parciais, 4 abertos, 2 limites permanentes — inalterados em número. G22 avançou de novo (cauda do InvokeApp fechada a 100%, motor Env/Std isolado, decisão fail/ignore — itens 1280–1287; o ciclo de topo App continua aberto); G13 estreitou-se (PTX descodificado + matriz host provada — o SASS continua bloqueado); G14 estreitou-se (consumidor ao vivo da qualidade fechado como negativo; 6 bytes do desc48 com leitor; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (campo +24 e 20/21 fechados; só o nome de `0xffffe2b1` por fechar); G15 intacto (interior continua bloqueado).

**Níveis (99 itens novos):** A 14, B 73, C 9, D 3. **Tipos:** DESCOBRIR 86, CONFIRMAR 13. **Confirmação:** 56 itens a 100% (prova no binário); 18 por inteiro entre 85% e 95% (1254 a 95%, 1256 a 90%, 1260 a 95%, 1261 a 95%, 1262 a 95%, 1264 a 90%, 1266 a 95%, 1267 a 95%, 1273 a 95%, 1278 a 95%, 1309 a 95%, 1310 a 95%, 1311 a 90%, 1314 a 85%, 1315 a 85%, 1316 a 90%, 1317 a 90%, 1245 a 100%/90%); 25 parciais entre 0% e 95% (1230, 1236 a ~70%, 1237 DESCONHECIDO 0%, 1241, 1246–1252, 1253 a 95%, 1265 a 65%, 1268 a 60%, 1288, 1291, 1293 DESCONHECIDO, 1294, 1296, 1318–1323).

---

## §14 — Problemas e limitações

1. **RAM muito curta durante toda a rodada** (~126–185 MB livres). java/7z presentes (sem reinstalação desta vez). Ghidra só correu em 5 frentes (OLHOS: vcam 7/9 + Core 7/8; GRAFO: Core + `.node`; OTA: NVI2.dll reutilizado, 4 passes; Q3: 4 lotes). As outras 4 frentes (Q1, Q2, Q4, PERGUNTAS) não precisaram de Ghidra — análise estática apenas. Nenhuma frente foi morta por SIGTERM nesta rodada.
2. **O `/tmp` não causou perdas** — todas as frentes guardaram cópias persistentes em `rodada48/` (lição da R46 aplicada).
3. **Um endereço da sessão anterior estava errado** e foi corrigido no Q3 (VA de `NvAR_CudaStreamDestroy`: `0x1802490f8`, não `0x180248af8` que é `"model"` — **C400**).
4. **Erro de mapeamento VA→fileoff no `.node`** corrigido no PERGUNTAS (fileoff + 0x1A00, não fileoff como VA — **C427**); erro de formato de endereço no Ghidra corrigido no GRAFO (9 dígitos hex sempre — **C419**).
5. **A síntese verificou o §0 do índice contra o disco antes de actualizar** (directriz da R47): o cabeçalho dizia "Actualizado em: Rodada 46" embora o conteúdo já estivesse no estado R47 (1176 itens, C1–C388, triagem 79/25/3) — corrigido nesta síntese para Rodada 48.
6. **Ressalvas honestas:** R=fps a ~85% (item 1256, **C405** com contraprova); `0xffffe2b1` = SELECTOR a ~60% (item 1288, não 100%); OL-15 a 95% (nome exacto da interface não pinado); Q4-1 a 95% (lado JS/`.node` só sondado por strings); `this+0x2c` do CommonPhaseImpl a ~70% (hipótese de política de erro, escritor por encontrar).
7. **Nada foi testado ao vivo** — A16: não há GPU, tela, webcam ou Windows nesta máquina; os itens de teste vivo (6), (31), (48) ficam no fim da fila.

---

## §15 — Próxima rodada (Rodada 49 — listagem fechada)

1. **KE:** par 16 bits RGBA64/BGRA64 (item 1230 — traçar `bfi.b64`/`shl` no PTX1).
2. **Q1:** proveniência da fábrica `0x1f16e0` + identidade dos callbacks de Telemetry (item 1236); nomes C++ de S/T/O — só PDB (item 1237, bloqueado).
3. **Q2:** identidade do 4.º qword do payload `+0x18` (item 1241 — candidato stride/formato).
4. **Q3:** 14 presets sem stage + expansões (item 1246); Transfer-12 vs Transfer-13 (item 1247); chamador de `0x125550` (item 1248); papel de `0x14b770` (item 1249); internos de `0x1484b0` (item 1250); rebind de `0x147f70` (item 1251); ciclo de vida do stream NvVFX (item 1252); escritor de modo`+0x0c`/`+0x10` (o par que define R/fps — Q4 residual); identidade do nó tipo 21 (lookup `cmpl $0x15` no reconcile).
5. **Q4:** uso de `qualityMode` no JS do `app.asar` (desofuscar e seguir até ao SetObject/payload — item 1253 residual); invocador das 5 funções `0x21fxxx` (descompilação Ghidra + `std::function`/thread-entry); `0x136910` e a cópia desc48 que recebe (descompilação Ghidra).
6. **OLHOS:** nome exacto da interface de `0x7ce0` (diff das vtables + identificar `0x200e0`); conteúdo dos 228 B por slot da tabela de modelos + preenchimento dos slots de vídeo (item 1265 — localizar o parser do manifest/blob 0xF3C; confirmar a identidade do hash SHA-256 `8257aa14…`); produtor do código 1 de notificação (bloco+0x8); helpers de `0x10010` + campos `header+0x30`/`+0x34`/`+0x18c4`/`+0x18d4` + uso da snapshot em singleton `+0x88`; identidade do helper interno Core `0x1802162d0` (primitivo de espera do `_Mtx`).
7. **GRAFO:** campos `[4..6]` do `FrameConfig`, dword `+0x68`, qwords `+0x80/+0x88` (item 1268); nomes dos últimos métodos NAPI (8 lookups `0x497e0` extra em Init); handlers restantes do setter com nome (objIds 37, 59, 60, 64, 73–75, 77, 80–82, 86–87); mapeamento tipo-de-registo → objId no produtor (`0x51ca0`).
8. **OTA:** nome exacto de `0xffffe2b1` (item 1288 — header nvCV.h, PDB, ou resolver da DLL Maxine do OTA; fora de âmbito por A8/D-L2-1); ciclo de topo das fases App (item 1291 — filtrar as 65 funções de slot 0x38 por QI para o CLSID App ou xrefs Ghidra; ou EXE do instalador); escritor de `this+0x2c` no CommonPhaseImpl; nomes das propriedades de CNVAppPhase; valores internos 19/46 do tradutor `0x18012f56f`.
9. **PERGUNTAS:** valores por defeito de `av_stream_dump_config` (item 1293 — rotina de descodificação no Core/`.node` ou `global_config.json` real; regra de parada); nomes dos estados 1–6 (item 1294 — fonte/PDB ou teste vivo; regra de parada); bytes SASS literais (item 1296 — `nvdisasm`/`cuobjdump` numa máquina CUDA; ângulo `envydis` registado).
10. **RING:** corpo de `0xc1a10` (item 1318); preenchedores das listas locais do produtor (item 1319); escritor de `produtor+0x31f8` (item 1320); checksum M2 `0x14500` (item 1321); helpers de lock M4 `0x15110`/`0x15480` (item 1322); nome COM do slot 3 (item 1323).
11. **A16 (fim da fila):** (6), (31), (48) — teste vivo no PC do Tony.
12. **(80) interior** — só `nvARPose.dll`/`.trtpkg` (decisão do Tonny, A8). **D-L2-1** — decisão do Tonny sobre OTA (A8); NÃO é alvo de rodada.

---

## §16 — Formato final

**Feito:** 10 frentes completas, cada uma com ficheiro de evidência em `rodada48/`; relatório da rodada escrito; 99 itens novos 1225–1323 (74 por inteiro + 25 parciais); 47 correções C389–C435; 9 parciais antigos viraram por inteiro; 33 entradas novas [ ] + 1 por referência no checklist (3 cópias sincronizadas); mestres sincronizados nas duas pastas e verificados por md5; índice actualizado (sequência 49–1323 completa, 0 em falta); totais consolidados no topo do índice actualizados.

**Testado, com números:** Ghidra OLHOS vcam 7/9 funções OK + Core 7/8 (falhas: `0x1799b`/`0x179ce` fragmentos cold-split, `0x13ce88` endereço interior); Ghidra GRAFO Core + `.node` (5 funções, todas OK no lote 3); Ghidra OTA 4 passes `-noanalysis` (19–85 s cada); Ghidra Q3 4 lotes; PTX LZ4 5/5 descodificados (68 `.entry`), re-verificado pela PERGUNTAS com SHA-256 idênticos; censo `0xffffe2xx` completo (15 códigos, `0xffffe250` ×24, `0xffffe2b1` ×18, `0xffffe2a8` ×18); censo de locks 554 + 6 + 687 com 0 no descritor; censo de leituras `+0x1c`: 115 sítios, 0 de decisão no aglomerado; tabela de 12 resoluções lida do ficheiro (vcam `0x591d0`); GUID do singleton lido do ficheiro; `.bin` ofuscado caracterizado (entropia 7,118, 123 blocos duplicados, período 32/64); 0 ocorrências de `OpenFileMappingA` (re-confirmado); hashes SHA256 do instalador e do Core re-verificados nesta rodada.

**Não testado e motivo:** nada ao vivo (A16 — sem GPU, tela, webcam ou Windows nesta máquina); (6), (31), (48) no fim da fila; (8)/74 valores por defeito e (8)/81 nomes sem fonte/PDB/schema externo; (17) bytes SASS sem `nvdisasm`/`cuobjdump`; interior do efeito (1100) e (80) sem `nvARPose.dll`/`.trtpkg`; R=fps a ~85% (escritor de modo por identificar); `0xffffe2b1` = SELECTOR a ~60% (nome exacto por provar); OL-15 a 95% (nome da interface por pinar); Q4-1 a 95% (JS ofuscado por desofuscar).

**Problemas:** RAM muito curta (~126–185 MB livres) durante toda a rodada; 1 endereço da sessão anterior errado e corrigido no Q3 (VA de `NvAR_CudaStreamDestroy`); erro de mapeamento VA→fileoff no `.node` corrigido no PERGUNTAS; erro de formato de endereço no Ghidra corrigido no GRAFO; §0 do índice com cabeçalho desactualizado desde a R46 (corrigido nesta síntese).

**Decisão necessária:** nenhuma para fechar esta rodada. D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8) — NÃO é alvo de rodada. Nada ao GitHub nesta rodada (trabalho local apenas, A9).
