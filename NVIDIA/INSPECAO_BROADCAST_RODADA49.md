# INSPEÇÃO NVIDIA BROADCAST — RODADA 49

## §0 — Resumo executivo

**83 itens novos (1324–1406): 69 por inteiro + 14 parciais.** Totais: **1358 itens (1149 por inteiro + 209 parciais)** — 19 parciais antigos viraram por inteiro nesta rodada (1230, 1236, 1241, 1248, 1249, 1250, 1251, 1252, 1253, 1265, 1268, 1291, 1293, 1318, 1319, 1320, 1321, 1322, 1323). **39 correções novas (C436–C474).** Checklist: **68 entradas novas [ ] + 1 por referência.**

**Resolvido nesta rodada (o que mais importa):**

- **KE-1 FECHADO a 100%** — o par 64 bits RGBA64/BGRA64 não segue o layout correcto: RGBA64 sai com as metades trocadas (`[B, 0, R, G]`, sem perda) e BGRA64 funde R e B num OR (`[R|B, 0, 0, G]`, perda irreversível), em uchar e ushort, nas três famílias; o único leitor BGRA64 espera o layout correcto — o round-trip não preserva a imagem. O global host `matRgb2Yuv` não tem escritor no pacote (1 ocorrência, uma leitura).
- **Q1 fechado dos dois lados** — a fábrica `0x1f16e0` cria `SourceReaderCallback` (416 B, RTTI lida directamente: `class SourceReaderCallback: public IMFSourceReaderCallback, public SourceReaderBase`; vtable primária com 6 slots, secundária com 29); os 3 sítios mapeados + fábrica-irmã `0x1ff200` (`SourceReaderCallbackForDShowDevices`); os callbacks de Telemetry `+0x68`/`+0x108` identificados a 100% (`UninitializeTelemetry` / `UnsubscribeFromTelemetryNotifications`; `NvTelemetry64.dll` exporta 25/25). Os nomes C++ de S/T/O continuam DESCONHECIDOS (0% — busca exaustiva: 755 `.pdb` no disco, 0 do Broadcast).
- **Q2 — o 4.º qword é a constante 4** — bytes por pixel (4 canais RGBA) do buffer de captura; dois escritores byte-idênticos (`0x180032a20`, `0x18003d0d0`), busca exaustiva sem terceiro escritor; três provas de que o buffer é RGBA cru (`width*height*4`); a "captura PNG em memória" **não é PNG** (C442).
- **Q3 — 7 de 9 fechados** — o builder `0x143190` só conhece 9 tipos (FNV-1a 9/9 exactos); `0x125550` tem 3 chamadores directos (todos em `EffectCombinationUpdate 0x128fb0`); `0x14b770` é o retarget, `0x1484b0` o reconciliador de pós-processamento, `0x147f70` o rebind por snapshot de 16 B; o ciclo de vida do stream NvVFX está completo (dois streams de feature, thunks `0x11dd90`/`0x11de30`); o escritor de modo é o `ResolutionRetarget 0x122460` (janela = R × 5.0; R é o fps, 90%); o **nó tipo 21 = `PVSR`**, podado no reconcile.
- **Q4 — `qualityMode` é um booleano do relight (98%)** — não áudio, não a qualidade 21 do VSR; defeito `true`, guardado na struct nativa em `+0x128` via `NVMXNCLT_SetObject`; as 5 funções `0x21fxxx` têm o comportamento fechado a 100% e o invocador provado AUSENTE (negativo); `0x136910` é o inicializador do compositor (4× `NvCVImage_Alloc` BGRA/U8, limpa a preto opaco) e recebe cópias desc48 da sessão+`0x188`; F122 (`0x122460`) monta o desc48 do formato externo (fps 30/1 por defeito).
- **OLHOS — `0x7ce0` = `CheckMediaType` (não SetFormat)** — diff das vtables + RTTI (TypeDescriptor com RVAs de 32 bits, correcção −0x600); slot 15 = DecideBufferSize (base = stub `_purecall`); slot 9 = SetMediaType (95%); `0x200e0` = `CMediaType::Set`; `0x10010` = aplicador de formato (88 B VIDEOINFOHEADER + CMediaType); `0x1802162d0` é o stub no-op do Control Flow Guard, não um primitivo de espera; Output Bridge = Boost.Interprocess (mapa completo, 100%); a "tabela de modelos" é uma **tabela de 15 PATHS ANSI de 260 B**; o hash `8257aa14…` é a **chave do descodificador da config** (reconciliação OLHOS↔PERGUNTAS — identidade a 100%).
- **GRAFO — 4/4 alvos resolvidos** — layout do `FrameConfig` a 95% (mapa começa em `+0x28` = `max_load_factor`; `[3]`/`[4]` = fps num/den; `[5]`/`[6]` = w/h de saída; o mapa está sempre vazio); 8 métodos NAPI extra resolvidos; jump table do setter re-decodificada (idêntica à R48) com o eyeContact inline e a flag `+0x2f6b` (bgReplacement) a bloquear eyeContact e bgBlur com −901; tabela estática de 15 efeitos (tipo→objId); a tabela NAPI da R48 estava deslocada de um a partir de `generateAudioWaveform` (11 pares errados — C460); a máscara do export `0x9ab0` é {24, 38, 61}, não {24, 46, 61} (C461); os registos T1 nunca chegam ao setter — vão pelo dispatcher `0x5d000` (C462).
- **OTA — ciclo de topo App resolvido a ~90%** — novo App IID `{089538BF-27F0-4930-9A77-F74B63EE76D3}`, executor de topo `0x101622a0`; o escritor de `this+0x2c` resolvido ao nível setter/propagação (enum↔string 1→"fail" / 2→"ignore" provado); o valor 46 do tradutor resolvido a 100% ("no RTX GPU"); **o nome de `0xffffe2b1` continua DESCONHECIDO** — SELECTOR desce para ~55–60% (dois contra-indícios novos: e2a6 e e2ad).
- **PERGUNTAS — 1293 RESOLVIDO a 100%** — o descodificador é o Core `0x19baa0` / `.node` `0x9b130` (2.937 B cada, mesma função compilada duas vezes): byte par → SUB, byte ímpar → XOR, chave de 64 chars `8257aa14…da07fd` (o mesmo hash do OL-20); `global_config.bin` e `common_config.bin` descodificam a **100,0% printable** com round-trip byte a byte; `av_stream_dump_config = {"dump_directory": "", "enabled": false}` (dump desligado por defeito). 1294 (nomes dos estados) e 1296 (bytes SASS, `envydis` indisponível) ficam DESCONHECIDOS por regra de parada.
- **RING — 6/6 alvos resolvidos** — `0xc1a10` é o validador de ficheiro de origem `[MDFLIO]` (6 razões de falha acumuladas); as listas locais são preenchidas pelo tracker `0x212dc0` por `movups` de 0x400 B do M4; o escritor de `produtor+0x31f8` é o ctor (`movl $0x3` — triple-buffer por defeito); o checksum M2 é **CRC-32/ISO-HDLC** (polinómio literal `0x04C11DB7`; a função é o Core `0x214500`, não a vcam `0x14500` — C470); os locks M4 têm timeout de 1 s com throw em timeout; o **slot 3 é `SetFormat` e o slot 4 é `GetFormat` — trocados face ao SDK** (hipótese da R48 refutada — C473).

**Estreitado / DESCONHECIDO com regra de parada:**

- **(8) estreitada de novo** — valores por defeito da config de dump resolvidos (item 1293); nomes dos 6 estados continuam DESCONHECIDOS (item 1294); bytes SASS continuam bloqueados por ferramenta (item 1296).
- **(17) já resolvida na R48** — a fórmula por píxel está respondida sem o toolkit; só os bytes SASS literais ficam bloqueados por ferramenta.
- **(99) — nome de `0xffffe2b1` continua DESCONHECIDO** (SELECTOR ~55–60%, com contra-indícios novos); censo de `0xffffe2xx` mantido; resolver OTA com 40 entradas −39..0.
- **(6), (31), (48)** — A16-CONFIRMADOS, só registados (fim da fila, teste vivo no PC do Tony).
- **(80)** — só registado, não é alvo (`nvARPose.dll` ausente; decisão do Tonny, A8).

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Os 5 parciais estreitaram-se de novo na fronteira sem nenhum se resolver: #2 (ciclo de topo App a ~90%, itens 1393–1394; 46 resolvido a 100%, item 1396; nome de `0xffffe2b1` por fechar, item 1392), #3 (descodificador da config resolvido, item 1397; interior do modelo por fechar), #4 (retarget/stream/compositor fechados, itens 1340–1344/1349–1352; Transfer PFG/PBG e expansões dos 14 presets por fechar, itens 1337–1338), #6 (inalterado em substância — o que o efeito faz com EnableLookAway por fechar) e #8 (valores por defeito resolvidos, item 1397; nomes dos estados 1–6 e bytes SASS por fechar, itens 1398–1399).

**Níveis dos 83 itens novos:** A 27, B 49, C 4, D 3. **Tipos:** DESCOBRIR 77, CONFIRMAR 6. **Confirmação:** 46 itens a 100% (prova no binário, incluindo o negativo do invocador das 5 funções `0x21fxxx`); 23 por inteiro entre 85% e 98%; 14 parciais entre 0% e 90%.

**Gaps G1–G22:** inalterados em número (10 fechados, 6 parciais, 4 abertos, 2 limites permanentes). G22 avançou de novo (ciclo de topo App a ~90% — executor `0x101622a0`, novo App IID; o nome do executor e o driver no payload SFX continuam abertos); G13 estreitou-se (hash/chave da config resolvido — o SASS continua bloqueado); G14 estreitou-se (consumidor ao vivo da qualidade fechado como booleano do relight; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (46 resolvido a 100%; só o nome de `0xffffe2b1` por fechar, SELECTOR ~55–60%); G15 intacto (interior do efeito).

**Problemas:** RAM muito curta durante toda a rodada (~126–335 MB livres); 1 lote Ghidra falhou com `LockException` no projecto partilhado (Q1 — resolvido com cópia própria do projecto); `0x1800a00b7` não é início de função para o Ghidra (OLHOS — contornado por asm directo); 2 tentativas falhadas de Ghidra no Q4 (flags `-Xmx` e directório de projecto); o `/tmp` não causou perdas (cópias persistentes em `rodada49/`); o §0(f) do índice foi harmonizado nesta síntese (a linha resumo "61/30/16" era da R45 — actualizada para 80/24/3 sem reescrever o histórico das triagens).

---

## §1 — KE (par 64 bits RGBA64/BGRA64 FECHADO — itens 1324–1326)

### KE-1 — Par 64 bits RGBA64/BGRA64 FECHADO a 100% (item 1324, Nível A / DESCOBRIR, 100%)

O item 1230 (parcial na R48) fecha-se: os 12 escritores `YuvToRgb` 64 bits do PTX1 **não seguem o layout correcto**. Provas (executor simbólico próprio `rodada49/r49_ke64_sym.py`, 12/12 escritores simulados):

- **Escritores RGBA64 (6 kernels): metades trocadas, sem perda** — uchar: `u64 = G<<56 | R<<40 | B<<8` → `u16 [B<<8, 0, R<<8, G<<8]`; o correcto seria `[R, G, B, 0]`. As metades de 32 bits saem trocadas, mas nenhum canal se perde.
- **Escritores BGRA64 (6 kernels): R e B colidem num OR, perda irreversível** — uchar: `G<<56 | (R|B)<<8` → `[(R|B)<<8, 0, 0, G<<8]`. Quando R ≠ B, a cor original já não pode ser recuperada.
- **Leitor BGRA64 único espera o layout CORRECTO** — o único `RgbToYuv` BGRA64 lê `[B, G, R, A]`; é incompatível com os escritores. O round-trip YUV→RGB→YUV por BGRA64 não preserva a imagem (90% de confiança na leitura do leitor).
- **Escala:** uchar com clamp 0–255 vai para o byte alto (`v<<8`); ushort com clamp 0–65535 usa os 16 bits. O cálculo das linhas é o mesmo dos pares 8 bits.
- **Documento público:** RGBA64 = `NVCV_RGBA` + `NVCV_U16` (NvCVImage Enumerations, lido 2026-12-07 14:40 UTC).

*Tradução CPU:* empacotar 16 bits por metades nomeadas e disjuntas; nunca OR de dois canais no mesmo slot; testar o round-trip escritor↔leitor por formato com pixel assimétrico; conversão 8↔16 bits pelo byte alto.

### KE-2 — `matRgb2Yuv` sem escritor no pacote (item 1325, Nível B / DESCOBRIR, 100% — negativo)

O global host `matRgb2Yuv` (`0x1802c3100`) tem **1 ocorrência no Core — uma leitura** (`cudaMemcpyToSymbol` em `0xeda5d`) e **0 escritas**. A secção `.nv.constant3` está a zeros. Isto limita o KE-1d a 90% e corrige a frase da R48 sobre a cópia por `memcpy` (**C436**). Resolveria: trace em runtime (A16) ou o DLL NvCVImage externo.

*Tradução CPU:* nenhuma directa — é um facto do lado deles; regista-se que a matriz inversa não é construída no pacote.

### KE-3 — Lançamento dos kernels 64 bits por traçar (item 1326, Nível B / DESCOBRIR, parcial — DESCONHECIDO)

Não se sabe se algum caminho host passa `NVCV_U16` + `NVCV_RGBA/BGRA` aos wrappers YUV — a selecção de lançamento não foi traçada. Resolveria: traçar os argumentos de formato dos wrappers YUV no `core_dis.txt` (estático, sem SASS).

---

## §2 — Q1 (fábrica `0x1f16e0`, callbacks de Telemetry, PDB — itens 1327–1330)

### Q1-1 — A fábrica `0x1f16e0` cria `SourceReaderCallback` (item 1327, Nível B / DESCOBRIR, 100%)

O item 1236 (parcial ~70% na R48) fecha-se por tripla prova:

- **Ghidra nomeia as vtables escritas** — a fábrica (`0x1f16e0`, 416 B) devolve `obj+8`, S_OK; `E_POINTER` se o out for NULL, `E_OUTOFMEMORY` se a alocação falhar; logs `[VIDSRC]`.
- **RTTI lida directamente** — hierarquia completa: `class SourceReaderCallback: public IMFSourceReaderCallback, public SourceReaderBase` (5 bases no CHD `0x26dfe0`); vtable primária `0x262110` com **6 slots** (QI/AddRef/Release/OnReadSample/OnFlush/OnEvent; os dois últimos são stubs → S_OK) e secundária `0x262148` com **29 slots**, o último `+0xe0` = `0x205e90`.
- **Correcção:** a vtable `0x262110` tem 6 slots, não 30, e a secundária 29, não 30 (**C439** — o "espelhamento" era contiguidade em `.rdata`; `+0x30` é o COL da vtable seguinte).

*Tradução CPU:* enumerar câmaras com o fluxo Media Foundation standard; um objecto callback por fonte, com a base de estado separada.

### Q1-2 — Os 3 sítios da fábrica + a fábrica-irmã DShow (item 1328, Nível B / DESCOBRIR, 100%)

Três sítios mapeados (thunks resolvidos por IAT): (A) `0x1eb750` — enumeração MF completa; (B) `0x1e0de0` — caminho alternativo por symbolic link; (C) `0x207d00` — switch por tipo: tipo 1 → fábrica `0x1f16e0`, tipo 2 → fábrica-irmã `0x1ff200` = `SourceReaderCallbackForDShowDevices`. **Correcção:** o objecto de `ActivateObject` em `0x1ec9ed` **não** é a saída da fábrica — é o `IMFActivate*` enumerado (**C440**).

*Tradução CPU:* caminho alternativo por symbolic link (`MFCreateSourceResolver` + `CreateObjectFromURL`); dispositivos DirectShow usam um callback irmão.

### Q1-3 — Callbacks de Telemetry `+0x68` / `+0x108` IDENTIFICADOS (item 1329, Nível B / DESCOBRIR, 100%)

`+0x68` = `UninitializeTelemetry`, `+0x108` = `UnsubscribeFromTelemetryNotifications` (resolvidos por `GetProcAddress` em `0xf0cf0`); tabela completa de 25 exports resolvida; **`NvTelemetry64.dll` (extraído, 8.169.072 B) exporta 25/25**. Ghidra confirmou ctor (`0xef0e0`), resolver (`0xf0cf0`), dtor (`0xef850`), deleting-dtor (`0xef950`); o teardown chama `m_unsubscribe` e depois sempre `m_uninitialize()`, e depois `FreeLibrary(+0x28)`. Caminho de fonte citado no binário: `C:\builds\maxine-clients\maxine-thin-client\core\libs\telemetry\src\nv_maxine_client_telemetry.cpp`.

*Tradução CPU:* o nosso programa NÃO tem telemetria — nada de DLL externa, nada de envio de eventos; esta entrada existe para registar o que NÃO se copia.

### Q1-4 — Nomes C++ de S/T/O + registo de modo 0x30 B: DESCONHECIDOS (item 1330, Nível D / DESCOBRIR, parcial 0% — DESCONHECIDO, regra de parada)

Busca exaustiva refeita: **755 `.pdb` no disco, 0 do Broadcast** (os 7 com "Nv" no nome são da Unity). CodeView re-verificado: `NvBroadcastCore.pdb`, GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`, age 1 — o ficheiro que resolveria os nomes e o registo de modo de 0x30 B, e que não existe em lado nenhum. O item 1237 fica parcial. O campo de tipo em `0x207d00` (~85%) e os nomes dos métodos de `SourceReaderBase` (só PDB) vão para a listagem da R50.

*Tradução CPU:* negociação do modo — só RGB32, sem fallback neste caminho (comportamento a conhecer).

---

## §3 — Q2 (4.º qword do payload `+0x18` = constante 4 — itens 1331–1336)

### Q2-1 — O produtor, lado Core (item 1331, Nível B / DESCOBRIR, 100% valor / 95% identidade)

O item 1241 fecha-se. Cadeia do produtor: `NVMXNCLT_SetCoreBackendMetadata` (`0x180009960`) → setter `0x180045530` → `CoreNotify 0x18003fc60`; o callback é guardado em `singleton+0xf6f8`. Dois escritores byte-idênticos do payload `+0x18`: `0x180032a20` e `0x18003d0d0` (`mov $0x4,%ecx; mov %rcx,0x18(%rax)`). Busca exaustiva dos 35 `mov $0x4,%ecx` no Core: **não há terceiro escritor**.

### Q2-2 — Os dois escritores de `payload+0x18`: a constante 4 (item 1332, Nível B / DESCOBRIR, 100%)

O payload é `malloc(0x38)` guardado em `singleton+0x30a0`; os dois handlers escrevem a constante 4 em `+0x18`. A selecção entre os dois handlers é por ponteiro em `+0xfbf0`.

### Q2-3 — O que o 4 significa: bytes por pixel do buffer RGBA (item 1333, Nível B / DESCOBRIR, 100%)

Três provas independentes de que o buffer é píxeis crus de 4 bytes: `0x180095210` troca R↔B in-place com stride `width*4`; `0x180097e90` valida `size ≥ width*height*4` e faz `memcpy` de `width*height*4`; `0x18003d0d0` calcula `width*height*4`. Eliminados: stride (varia com a largura), formato NvCVImage (4=RGB, 3 Bpp), JPG/PNG (o buffer é píxeis crus). **Correcção:** a captura "PNG em memória" **não é PNG** — é RGBA cru de `width*height*4` bytes (**C442**; a string `"image type: JPG/PNG, size: "` pertence a um formatador de log genérico).

*Tradução CPU:* o registo de captura guarda `bytes_por_pixel = 4` como constante e calcula `stride = largura*4` e `tamanho = largura*altura*4` a partir dela; trocar R↔B in-place antes de entregar o quadro (BGRA→RGBA).

### Q2-4 — Nenhum caminho indirecto lê `+0x18` (item 1334, Nível B / DESCOBRIR, 100%)

Verificação pedida no briefing: os builders `0x18005c560`/`0x18005ca90` copiam sem ler; o sub-registo `0x180051ca0` copia sem ler; no JS (`app.asar`): `'stride'` 0 ocorrências, `'bytesPerPixel'` 0 ocorrências. **Correcção:** a cadeia do produtor continua para dentro do Core (**C443** — callback em `singleton+0xf6f8`, despacho `CoreNotify 0x18003fc60`).

### Q2-5 — Achados laterais (item 1335, Nível B / DESCOBRIR, parcial 90%)

`notif+0x10` = 8 para o tipo 6 — a semântica fica aberta (90%). Evidência em `rodada49/evidence/` (prefixo `q2_`), incluindo a desmontagem completa do Core (577.528 linhas). Ghidra não foi usado (objdump/grep/Python apenas — RAM curta).

### Q2-6 — O que falta para os 100% da identidade (item 1336, Nível B / DESCOBRIR, 95%)

O valor 4 está a 100%; a identidade "bytes por pixel" a 95% — o residual é a confirmação do consumidor final no JS (que não lê o campo). A pré-despacho `0x1800408d0` fica para a R50.

---

## §4 — Q3 (presets, Transfer, `0x125550`, retarget, stream, R = fps, nó 21 — itens 1337–1345)

### Q3-1 — Os 14 presets sem stage (item 1337, Nível B / DESCOBRIR, parcial 85%)

O builder `0x143190` só conhece **9 tipos** — 9 constantes FNV-1a verificadas por cálculo, 9/9 exactas; não há lookup para os outros 14; as expansões dos 9 construídos estão provadas por strings lidas por VA; busca negativa: nenhum dos 14 códigos está no `.node` nem no JS, excepto `EXT` ×6 como palavra. Nova pista: o id 5 é procurado no `ResolutionRetarget` e registado como `"vsrEnabled="`. As expansões dos 14 ficam para a R50.

*Tradução CPU:* o nosso enum de presets tem 23 entradas (0–22), mas o builder só constrói 9 — os outros 14 existem como "pedidos sem construtor" e o reconcile ignora-os; a lookup usa FNV-1a dos 4 bytes do id.

### Q3-2 — Transfer-12 (PFG) vs Transfer-13 (PBG) (item 1338, Nível B / DESCOBRIR, parcial 85% mecanismo / 70% semântica)

Mesmo nome `"Transfer"`, mesmo `Setup` `0x161f80`; a distinção é só pelo id de tipo 0xc vs 0xd + a entrada da lista de efeitos vinculada. Foreground/background **não provado** — `"foreground_intensity"` existe com zero referências no código. A prova (entradas 12/13 da lista de efeitos) fica para a R50.

*Tradução CPU:* o nosso nó Transfer é UM só efeito com UM só `Setup`, instanciado duas vezes (foreground id 12, background id 13).

### Q3-3 — Quem chama `0x125550` (item 1339, Nível A / DESCOBRIR, 100%)

O item 1248 fecha-se: `0x125550` tem **3 chamadores directos**, todos no `EffectCombinationUpdate 0x128fb0` (`0x12919e` guarda de cache obsoleto, `0x12930e` caminho de 0 efeitos, `0x129389` após o reconcile). **Correcção:** a R48 dizia que não tinha chamadores — refutado (**C444**).

*Tradução CPU:* o nosso `EffectCombinationUpdate` destrói o cache de estado do node manager antes de reconstruir a combinação (3 ramos: guarda de cache obsoleto, zero efeitos, sempre após o reconcile).

### Q3-4 — O papel de `0x14b770` (item 1340, Nível B / DESCOBRIR, 95%)

`0x14b770` (2.600 B) é o **retarget** do reconcile: corre sob o mutex do processador-local em 4 passos — retarget do Node Manager com o desc48 novo; retarget de cada grafo retido (drenar stream, reset/recriar nós, realocar buffer temporário); retarget dos buffers de pós-processamento com validação da máscara AIGS; libertar o mutex. **Correcção:** o tamanho real é 2.600 B, não 2.615 B (**C449**).

*Tradução CPU:* o nosso retarget corre sob o mutex do processador-local nos mesmos 4 passos por ordem, sem abortar os passos seguintes numa falha.

### Q3-5 — Internos de `0x1484b0` (item 1341, Nível B / DESCOBRIR, 95%)

`0x1484b0` é o reconciliador de pós-processamento: diff por nome entre a lista desejada e a lista viva — conta duplicados por nome, cria os nós em falta pelo nome (log `"Added post-process node: <nome>"`), destrói os nós vivos sem correspondência (log `"Removed"`), e só no fim substitui os vectores vivos pelos novos de uma vez; se uma criação falhar, descarta os nós já criados com `"Discarding"` e deixa o grafo vivo intacto; lista viva nula devolve −12.

*Tradução CPU:* o nosso reconciliador de pós-processamento faz diff por nome com a mesma semântica de falha (descartar o criado, manter o vivo intacto).

### Q3-6 — Semântica de rebind de `0x147f70` (item 1342, Nível B / DESCOBRIR, 95%)

`0x147f70` (1.332 B) é o **rebind por snapshot de 16 B**: compara o snapshot guardado no stage com os 6 campos da nova config (4 inteiros + 2 bytes + byte de validade); se nada mudou, só actualiza o ponteiro da config e regista `"Rebound"`; se mudou e há mais de 1 nó, realoca o buffer temporal do grafo; em qualquer caso refaz as ligações entre nós. A flag "sujo" do stage é pegajosa — só a recriação a limpa. **Correcção:** o tamanho real é 1.332 B, não 1.337 B (**C449**).

*Tradução CPU:* criar-se-faltar / revincular-se-existir, nunca recriar por mudar um parâmetro.

### Q3-7 — Ciclo de vida do stream NvVFX (item 1343, Nível A / DESCOBRIR, 95%)

O item 1252 fecha-se: o ciclo de vida está completo — thunks `0x11dd90` (Create) / `0x11de30` (Destroy); stream #1 do processador-local `+0x1c0`, stream #2 do worker de frame-gen `+0x168`; `0x14e590` é o init de `NvMaxineFrameGeneration`. **Correcção:** `"NvVFX_CudaStreamDestroy"` **não** está em `0x14f1fa` — isso é a string `"Error setting frame-gen input width"`; a string está em `0x180244a58`, thunk `0x11de30` (**C445**).

*Tradução CPU:* dois tipos de stream com ciclos de vida separados — stream de stage (nasce no nascimento do stage, morre no teardown depois de drenar) e stream de feature (nasce no init do feature/worker, morre na saída do worker ou no stop-processing-and-clear, também depois de drenar); nunca partilhar um stream entre stage e feature.

### Q3-8 — O escritor de modo `+0x0c`/`+0x10` = R/fps (item 1344, Nível A / DESCOBRIR, 100% cadeia / 90% "R é fps")

O item 1256 fecha-se: o `ResolutionRetarget 0x122460` copia o racional do modo para `+0x198/+0x19c`, a janela é R × 5.0 (double 5.0 lido do ficheiro), e redimensiona o vector. **Correcções:** R = `*(u32)(obj+0x198) / *(u32)(obj+0x19c)` em `0x122200` (45 B), não `format+0x0c/+0x10` (**C446**); a divisão inteira com defeito 30 usa `desc48+0x10/+0x14` em `0x131e40` (**C447**); `0x1212c0` é o ctor do processador-local, não do desc48 (**C448**); o aspecto do FaceTrack usa `desc48+0x18/+0x20`, um par diferente do fps — resolve a tensão fps-vs-aspecto a favor de fps (**C450**).

*Tradução CPU:* o processador-local guarda o fps como racional (numerador e denominador em dois `u32`); o `ResolutionRetarget` é o único escritor; a divisão inteira tem defeito 30 quando o quociente é 0.

### Q3-9 — Identidade do nó tipo 21 (item 1345, Nível B / DESCOBRIR, 95%)

O nó tipo 21 = **`PVSR`**: o reconcile apaga o tipo 21 do mapa (`cmpl $0x15`, hash FNV-1a(21) exacto, `erase` + libertação de 0x2d0 B). Conhecido mas sem stage — podado na reconciliação. 7 lotes Ghidra `-noanalysis`, 18 funções, todos OK, 12–39 s cada, sem SIGTERM.

*Tradução CPU:* o nosso reconcile poda explicitamente os ids de nó sem construtor — se o conjunto desejado trouxer o id 21 (`PVSR`), apaga a entrada do mapa em vez de lhe criar stage.

---

## §5 — Q4 (`qualityMode`, 5 funções `0x21fxxx`, `0x136910` — itens 1346–1352)

### Q4-1 — `qualityMode` é um booleano do RELIGHT (vídeo), defeito `true` (item 1346, Nível B / DESCOBRIR, 98%)

O item 1253 fecha-se: `qualityMode` é um **booleano do efeito de vídeo relight, defeito `true`** — não áudio e não a qualidade 21 do VSR. Provas: no `app.asar`, `_0xe29aae` copia-o verbatim para `entry.relight` só se for booleano; `getEffectDefaultValues` dá `qualityMode:true` (com `rotationAngle:-90`, `vertical_fov:60`, `intensity:1`); no `.node`, o parser `0x180005f3a0` guarda-o na struct nativa em **+0x128**, via `NVMXNCLT_SetObject` no caminho `processMediaFile`; o caminho ao vivo está mapeado (`setEffectsByType` → `CoreApi.communicate` → `maxine-core-comm` → `CoreCommApi`). Residual de 2%: se o caminho ao vivo reutiliza o mesmo parser — traçar `0x1800051ca0` na R50.

*Tradução CPU:* expor um toggle "Qualidade do relight" (on/off, defeito ON) no painel do relight; quando OFF, o relight usa o caminho barato; medir ms/frame nos dois estados nos 7 vídeos.

### Q4-2a — Comportamento exacto dos 5 caminhos de conclusão-por-erro (item 1347, Nível A / DESCOBRIR, 100%)

As 5 funções `0x21fxxx`: asm + Ghidra concordam — molde `[MDFLIO]`, `__LINE__` 279/283/287/293/297, erros −21 / `0xffffdc6b` / `0xffffdc6b` / −21 / `0xffffdc6d`, escrita de `+0x1c0`/`+0x194` sob o mutex `+0x138` só se o quadro ainda for o corrente. **Correcção:** o helper `0x1800d93b0` corre em 3 das 5, não em 5 de 5 (**C453**).

*Tradução CPU:* caminhos de conclusão-por-erro do worker de ficheiro: só concluir se o quadro ainda for o corrente, sob mutex, com o erro exacto por caminho.

### Q4-2b — Invocador das 5 funções: DESCONHECIDO (item 1348, Nível A / DESCOBRIR, 100% — negativo)

Prova negativa em 3 vias: zero chamadas/LE64; RVAs só numa tabela ordenada de 1.642 entradas (índice 1571); não é o CFG guard. O invocador é DESCONHECIDO com o que o resolveria (tabela de 1.642 entradas por inspeccionar / ponto de entrada do worker).

*Tradução CPU:* o dispatcher do worker de ficheiro é uma tabela ordenada — registar o padrão (tabela + índice) para o nosso dispatcher de tarefas.

### Q4-3a — O que `0x136910` faz com a cópia desc48 (item 1349, Nível A / DESCOBRIR, 100%)

`0x136910` é o **inicializador do compositor**: guarda `+0x1d0`/`+0x1c8`, `NvVFX_CudaStreamCreate`, 4× `NvCVImage_Alloc` BGRA/U8 (memSpace 1/0/1/2 — 2 = `NVCV_CPU_PINNED` por eliminação, 90%), limpa a preto opaco via `cuMemsetD32Async` (0xff000000), devolve 0/2. **Correcção:** `0x136910` lê directamente desc48+0x8 (w) e +0xc (h) — a R48 só tinha o +0x1c (**C451**).

*Tradução CPU:* o inicializador do compositor aloca 4 imagens staging (BGRA/U8, memSpace 1/0/1/2) e limpa a preto opaco antes do primeiro quadro.

### Q4-3b — Que cópia desc48 o `0x136910` recebe (item 1350, Nível A / DESCOBRIR, 100%)

Os 3 sítios de chamada passam **cópias de 48 B do desc48 canónico da sessão+0x188** (reconcile ×2, retarget via F122 `0x122460`). **Correcção:** `0x131e40` é o aplicador do formato, não um "leitor do desc48" (**C452**).

*Tradução CPU:* o desc48 canónico vive na sessão (+0x188) e é passado por valor de 48 B a quem o precisa — nunca por ponteiro partilhado.

### Q4-3c — De onde vêm w/h: o desc48 da sessão é MONTADO por F122 (item 1351, Nível A / DESCOBRIR, 90%)

F122 (`0x122460`) monta o desc48 a partir do formato externo (marcadores 0 e 3, w/h deslocados 4 B, fps 30/1 por defeito); `0x131e40` é o aplicador do formato (Create BGR CPU por elemento + GPU).

*Tradução CPU:* o descritor da sessão é montado a partir do formato externo (w/h, fps 30/1 por defeito) e aplicado por elemento — nunca inventar um descritor.

### Q4-3d — Quem fornece `NvCVImage_Alloc` / `NvVFX_CudaStreamCreate` / `cuMemsetD32Async` (item 1352, Nível A / DESCOBRIR, 100%)

Provedores identificados: `NVVideoEffects.dll` + `NVCVImage.dll` em `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\` (+ `nvcuda.dll`) — nenhum está no pacote. Referências públicas: NvCVImage API Guide (assinaturas de `Alloc`/`Create`, `U8`=1, `CHUNKY`=0). Ghidra 6/6 funções OK; duas tentativas falhadas registadas (tratamento errado de `-Xmx768M`, directório de projecto errado).

*Tradução CPU:* as DLLs de efeitos são carregadas em runtime fora do pacote — o nosso programa não depende de DLLs externas para o caminho de quadro.

---

## §6 — OLHOS (fio contínuo: `0x7ce0`, DecideBufferSize, CFG stub, Output Bridge, tabela de paths, hash — itens 1353–1369)

### OL-1 — `0x7ce0` = `CRTXVirtualCameraStream::CheckMediaType` (item 1353, Nível A / DESCOBRIR, 100%)

O item 1260 fecha-se: `0x7ce0` é `CheckMediaType`, **não** SetFormat. Provas: diff das vtables (overrides nos índices 3/8/9/13/15) + RTTI descodificada (TD `.?AVRTXVirtualCameraStream@@`, COL thisOff=120; avanço: as referências de TypeDescriptor são RVAs de 32 bits com correcção −0x600) + comportamento de base[8] (`0x22900` = lock + GetMediaType + igualdade + E_FAIL/S_OK, exactamente o strmbase). SetFormat é outra função: `0xe780` (IAMStreamConfig vtable índice 3). **Correcção:** revoga a R48 OL-15 (**C454**).

*Tradução CPU:* separar CheckMediaType (validar o formato pedido, E_FAIL sem tocar no pipeline) de SetFormat (aplicar, só quando parado ou reconectar).

### OL-2 — Slot 15 da vtable = DecideBufferSize (item 1354, Nível A / DESCOBRIR, 100%)

Derivada `0x8300`; a base é um stub `_purecall` — IAT `0x180058398` = VCRUNTIME140!_purecall. DecideBufferSize é PURA em CBaseOutputPin (confirmado em documento público).

*Tradução CPU:* DecideBufferSize é um método virtual puro na base — a nossa classe derivada tem de o implementar; a base nunca o chama.

### OL-3 — Slot 9 da vtable = SetMediaType (item 1355, Nível B / DESCOBRIR, 95%)

Derivada `0xebc0` = wrapper com lock sobre a base `0x21f50`.

*Tradução CPU:* SetMediaType com lock sobre a base — o wrapper bloqueia, a base copia.

### OL-4 — `0x200e0` = CMediaType::Set (item 1356, Nível B / DESCOBRIR, 95%)

Cópia profunda de AM_MEDIA_TYPE; `0x201c0` = alias por tail-jump; `0x1fd50` = wrapper. Reconcilia com o RING (item 1406). Micro-detalhe aberto: offsets cbFormat/pbFormat de CMediaType observados em +0x48/+0x50 vs o standard +0x44/+0x48 (desvio de +4, registado para a R50).

*Tradução CPU:* copiar AM_MEDIA_TYPE como o `0x200e0` — libertar o pbFormat antigo e o pUnk antigo, memcpy de 88 B, CoTaskMemAlloc + cópia do pbFormat, AddRef do pUnk.

### OL-5 — `0x10010` = aplicador de formato (item 1357, Nível B / DESCOBRIR, 100%)

Reconstrói o VIDEOINFOHEADER de 88 B + CMediaType a partir do estado corrente; GUIDs confirmados por leitura do ficheiro: MEDIATYPE_Video `73646976-…`, FORMAT_VideoInfo `05589f80-…`.

*Tradução CPU:* o aplicador de formato reconstrói o VIDEOINFOHEADER (biSize=40, biWidth/biHeight do rect corrente, biBitCount da tabela, biSizeImage = ((bpp*w+31)>>3 & ~3) * |h|) e o CMediaType antes de o expor como formato nº 0.

### OL-6 — Helpers de `0x10010` (item 1358, Nível C / CONFIRMAR, 100%)

`0x1fdf0` = alocador do format buffer; `0x1fb20` = tamanho DIB (`((bpp*w+31)>>3 & ~3) * |h|`); o resto são setters triviais.

*Tradução CPU:* o tamanho DIB é `((bpp*w+31)>>3 & ~3) * |h|` — a mesma fórmula do nosso cálculo de tamanho de quadro.

### OL-7 — `0x1802162d0` é o stub no-op do Control Flow Guard (item 1359, Nível A / DESCOBRIR, 100%)

`jmp *%rax`; load-config: GuardCFDispatchFunctionPointer → `0x180229e70` → `0x1802162d0`; GuardCFFunctionTable=0, GuardFlags=0x100, sem GUARD_CF — **não** é um primitivo de espera do `_Mtx`. Corrige a nota da R48 OL-14 (**C455**). O lock com spinlock é `0x20dea0` (ver OL-9).

*Tradução CPU:* não confundir o stub de dispatch do CFG com um primitivo de sincronização — o stub é um `jmp` indirecto, não um wait.

### OL-8 — Produtor do código 1 de notificação: NÃO ENCONTRADO (item 1360, Nível A / DESCOBRIR, parcial — DESCONHECIDO)

Busca negativa exaustiva: na vcam, `0x17960` tem só 2 chamadores, ambos com código 2; os únicos 2 `movl $1,[+8]` na vcam são ctors de std::string; no Core, 0 ocorrências; o único cmpxchg para +0x8 é um refcount. Resolver: inspeccionar o `NvBroadcast.exe` (fora desta frente) ou runtime (A16). O item 1261 já era por inteiro na R48; o produtor do código 1 fica como novo parcial. Reconciliado com o RING (item 1404).

*Tradução CPU:* códigos de notificação — 2 = "lista mudou", 1 = "poke" (o produtor do "poke" continua DESCONHECIDO no Broadcast).

### OL-9 — Output Bridge = Boost.Interprocess (item 1361, Nível A / DESCOBRIR, 100%)

Mapa completo, 100%: ctor `0x20f160`, start `0x211200`, bloco SHM de 0x818 B com novo layout (+0x10 contador DLL-loaded, +0x14 lista de 256 PIDs, +0x414 contador streaming-active, +0x418 lista de 256 PIDs), App Tracker `0x212dc0` (consome códigos 1/2, faz diff das listas, eventos 1–6 via callback `0x212b00`), VDC Monitor `0x212270` (watchdog de consumo, estados 1/2/3), primitivas `0x20dea0` (interprocess_mutex::lock com backoff), `0x2101c0` (scoped-lock release), `0x215660` (spin_wait), `0x20d280`/`0x20d800` (mapped_region / shared_memory_object).

*Tradução CPU:* registo de consumidores com mutex A para a lista + mutex B/slot de notificação/contador de watchers; broadcast só consumido pelo último watcher; timeout de 1 s + log de deadlock + limpeza de lock stale.

### OL-10 — VDC Monitor `0x212270` (item 1362, Nível B / DESCOBRIR, 95%)

Watchdog "há alguém a consumir o vídeo?" (máquina de estados 1/2/3).

*Tradução CPU:* watchdog de consumo com máquina de estados — detectar quando ninguém consome o vídeo e registar.

### OL-11 — A "tabela de modelos" é uma TABELA DE 15 PATHS ANSI (item 1363, Nível A / DESCOBRIR, 100%)

Tabela em `0x1802ac400`: 15 PATHS ANSI de 260 B cada, cabeçalho de 8 B {0, −1}; o "slot 0 com −1" da R48 era o cabeçalho; "228 B" estava errado (**C456**). O slot 0 é o path base, lido pelos 5 carregadores de DLL (NVCVImage, NVVideoEffects, nvARPose, nppidei64_12/_11, nppig64_12) via variáveis de ambiente NV_VIDEO_EFFECTS_PATH / NV_AR_SDK_PATH ou `%ProgramFiles%\NVIDIA Corporation\…`, com "USE_APP_PATH" e SetDllDirectoryW. Os slots 1–14 nunca são lidos individualmente — só copiados em bloco (0xF3C) pelo reconcile `0x126460` (flag +0x128, gate +0x1c8).

*Tradução CPU:* os paths dos modelos vivem numa tabela de 15 entradas de 260 B com o path base no slot 0; os carregadores resolvem por variável de ambiente ou `%ProgramFiles%`.

### OL-12 — Reconcile copia a tabela de paths; ctor constrói as categorias (item 1364, Nível A / DESCOBRIR, 95%)

O ctor `0x130ad0` constrói as categorias, incluindo **"Face Gaze Warp Models"** (`nvbcast_ar_gw`).

*Tradução CPU:* as categorias de modelos são construídas no ctor do grafo, com a categoria "Face Gaze Warp Models" a apontar para o modelo de olhar.

### OL-13 — SHA-256 `8257aa14…`: identidade RESOLVIDA por reconciliação (item 1365, Nível B / DESCOBRIR, 100%)

Estrutura a 100% e a leitura "nunca lido" da R48 revogada (**C457**): SEIS cópias estáticas idênticas; a 4ª é lida por `NvAFXPLUGIN_GetNextBestEndpoint` (exportado, áudio) como agulha de busca nos nomes dos endpoints; a 6ª é o valor esperado de um helper de verificação (com validação de dígitos hex). A identidade exacta — 70% nesta frente — resolve-se pela **reconciliação com as PERGUNTAS (§9, item 1397)**: a 6ª cópia (`0x1802ad680`, init `0x3f80`) é a **chave do descodificador da config** (`0x19baa0`). É uma chave fixa, não um hash por modelo. O item 1265 vira por inteiro.

*Tradução CPU:* verificação de modelos por hash SHA-256 (64 hex) guardado por slot, com o mesmo padrão (buffer por slot + comprimento 64 + capacidade 79); a verificação corre no load, não no caminho de quadro — e uma constante fixa tem UM só exemplar com um nome que diga o que é.

### OL-14 — `header+0x18c4 == 1` é o gate "frame válido" (item 1366, Nível A / DESCOBRIR, 85%)

Provado em `0x1800090b0`. **Correcção (refina a R48 OL-17 — C458):** `header+0x18c4 == 1` é o gate do caminho de cópia; `header+0x30`/`+0x34` são o par de frame-rate (item 1367); as entradas da lista de resoluções têm 24 B (item 1368).

*Tradução CPU:* header do frame partilhado com geometria + sentinel `0xffdeadff` para "não inicializado" + índice 0..2 + 3 contadores seqlock + gate "frame válido".

### OL-15 — `header+0x30`/`+0x34` (f4/f5) são o par de frame-rate (item 1367, Nível B / DESCOBRIR, parcial 70%)

Linha "Params: WxH@num/den"; a ordem num/den não está pinada (residual da R50).

*Tradução CPU:* o par de frame-rate do formato corrente é numerador/denominador — guardar os dois, nunca só o inteiro.

### OL-16 — Entradas de resolução 24 B + snapshot + cauda (item 1368, Nível B / DESCOBRIR, parcial 80%)

Entradas de 24 B (4 dwords logados "AxB @ CxD" + 8 B opacos); o snapshot em singleton+0x88 é copiado no Init, mas não há leitores pós-Init localizados; a cauda `+0x18d4` (0x25 B) é copiada no Init para um objecto novo, conteúdo por identificar. Residuais da R50.

*Tradução CPU:* as entradas de resolução suportada têm 24 B (4 dwords + 8 B opacos) — registar o formato exacto, não adivinhar os 8 B.

### OL-17 — Out-params de `0x161f0` no refresh `0xc330` (item 1369, Nível C / CONFIRMAR, 100%)

Confirmação do mapa da R48: width/height/bpp/f4/f5/entradas/contagem.

*Tradução CPU:* o refresh de formatos re-lê o header publicado e reconstrói as tabelas; nunca inventar um formato que o produtor não anunciou.

Ghidra OLHOS: **35/36 descompilações OK** (core1 5/5, core2 6/6, core3 5/5, core4 6/6, core5 1/2, vcam1 12/12). Greps: 31 `cmpxchg` no Core; 0 `movl $1,[+8]` no Core; 7 sítios de chamada do getter da tabela; 962 referências ao slot CFG (0 escritas). Problemas: `0x1800a00b7` não é início de função para o Ghidra (divergência pdata/Ghidra) — contornado por asm directo + descompilação de `0x1800a1260`; o primeiro script IAT da vcam falhou no offset do directório de importação (PE32+: opt+112) — corrigido. Referências públicas verificadas por `browser.search` (Microsoft Learn, AJA, LLVM CFGuard, PPEE, Boost.Interprocess).

---

## §7 — GRAFO (FrameConfig, NAPI, setter, tipo→objId — itens 1370–1391)

### GR-1 — Layout do `FrameConfig` RESOLVIDO (item 1370, Nível B / DESCOBRIR, 95%)

O item 1268 vira por inteiro. O mapa começa em `+0x28`, não `+0x30`; `+0x28` é o `max_load_factor` (1.0f) do `unordered_map`, não uma string (**C459**); `[3]` = numerador do fps (`+0x0c`), `[4]` = denominador (`+0x10`), `[5]`/`[6]` = largura/altura de saída (`+0x14`/`+0x18`) (**C463**); `+0x68` = −1; `+0x80/+0x88` só copiados pelo copy-assign `0x20e70`; o `FrameConfig` tem 0x90 B no total; as cópias `0x121d30`/`0x76bc0` copiam 0x80 B (**C464**). `0x121d30` faz deep-copy do mapa; o copy-ctor e o copy-assign recriam-no vazio — o mapa está sempre vazio na prática.

*Tradução CPU:* o struct de configuração de frame tem 0x90 B com [0] flag fonte, [1]/[2] w/h nativos, [3]/[4] fps num/den, [5]/[6] w/h de saída, [7] = 21, [8] = 0.5f, [9] mapa vestigial vazio, [10] = −1, [11] 2 bytes 0, [12]/[13] callbacks a 0; três cópias (FG, BG, por processador); a cópia por valor recria o mapa vazio.

### GR-2 — As três funções de cópia (item 1371, Nível B / DESCOBRIR, 100%)

`0x121d30` (deep-copy), `0x76bc0` (cópia de 0x80 B), `0x20e70` (copy-assign, único que copia `+0x80/+0x88`).

*Tradução CPU:* três cópias com semânticas diferentes — a cópia profunda preserva o mapa, as outras recriam-no vazio.

### GR-3 — `0x33830` preenche [4..6] (item 1372, Nível B / DESCOBRIR, 100%)

O `FrameConfig` é construído fresco a cada reconfiguração a partir da sessão: w/h nativos da câmara (fallback para as capacidades se forem 0), fps num/den (fallback para as capacidades, denominador 1 se tudo for 0), w/h de saída seleccionadas, 21 e 0.5f fixos. A escolha da resolução nativa casa por aspecto (multiplicação cruzada, sem divisão) E por fps num/den exactos, com fallback se nenhum modo casar.

*Tradução CPU:* o FrameConfig é construído fresco a cada reconfiguração a partir da sessão, com casamento por aspecto e por fps exactos.

### GR-4 — `+0x68`, `+0x80/+0x88` e o mapa: DESCONHECIDO (item 1373, Nível B / DESCOBRIR, parcial)

Só o ctor escreve −1 em `+0x68` e 0 em `+0x80/+0x88`; nenhum insert no mapa foi localizado. Resolveria: os símbolos/PDB do Core, ou um chamador que escreva nestes campos com a base provada como `FrameConfig*`.

*Tradução CPU:* o nosso `FrameConfig` pode ter estes campos a 0/−1 sem uso — não bloqueia nada.

### GR-5 — 8 métodos NAPI extra resolvidos (item 1374, Nível B / DESCOBRIR, 100%)

`SendMcpEvent`→`0x661e0`, `SendStreamDeckEvent`→`0x66630`, `SetTelemetryConsent`→`0x66920`, `IsEULAAccepted`→`0x67860`, `setEULAAccepted`→`0x679c0`, `StartAudioDump`→`0x66a40`, `StopAudioDump`→`0x66be0`, `CheckGatewayAccess`→`0x653b0`. A hipótese do "outro objecto" está refutada.

*Tradução CPU:* os métodos de telemetria e de estado (telemetria/EULA/dump) são separados dos métodos de efeito, todos registados nos exports.

### GR-6 — A tabela NAPI da R48 está deslocada de um (item 1375, Nível B / CONFIRMAR, 100%)

11 pares a partir de `generateAudioWaveform` estão deslocados de um (nome N com callback N+1) — **C460** com os 12 valores correctos.

*Tradução CPU:* (confirmação) a tabela de métodos é registada por pares nome→callback exactos — um deslocamento de um corrompe 11 métodos.

### GR-7 — Jump table do setter re-decodificada (item 1376, Nível B / CONFIRMAR, 100%)

Re-decodificação independente — idêntica à R48: 32 handlers + default.

*Tradução CPU:* (confirmação) a jump table do setter tem 32 handlers + default — a nossa tabela de dispatch usa a mesma forma.

### GR-8 — Handlers do setter mapeados (item 1377, Nível B / DESCOBRIR, 100%)

ObjId 8 = eyeContact (único handler inline); objId 36 = SetCameraDevice / VSR (o handler maior); handlers "tipo 1" (bool) com padrão comum; objId 59 = batch (`0x5a7b0`, 2194 B); objId 65 (VSR) e 66 (VFG).

*Tradução CPU:* o apply em lote é um array de elementos {máscara:8, objId:4, payload:8} aplicado ao grafo de uma só vez, seguido da sincronização das flags de estado da sessão.

### GR-9 — Eye contact sem "actualizar em quente" (item 1378, Nível A / DESCOBRIR, 100%)

Quando o eyeContact já está ligado e chega um pedido para o ligar com novos parâmetros, o Broadcast **não** actualiza em quente — desliga e religa (log `"Effect is already enabled | Considering request to update effect params | Turning off effect."` + `enableEyecontact(0)` + `enableEyecontact(enabled, lookaway)`).

*Tradução CPU:* nunca actualizar os parâmetros do eyeContact em quente — desligar e religar; o custo é um reload, o ganho é nunca ter estado intermédio.

### GR-10 — Flag `+0x2f6b` (bgReplacement) bloqueia eyeContact e bgBlur (item 1379, Nível A / DESCOBRIR, 100%)

Com o bgReplacement activo, ligar o eyeContact ou o backgroundblur devolve −901.

*Tradução CPU:* bgReplacement exclui eyeContact e backgroundblur — recusar com erro −901 e mostrar o erro na UI.

### GR-11 — Padrão comum + códigos internos (item 1380, Nível B / DESCOBRIR, 100%)

Códigos de erro do caminho de aplicação: −2 = sem handler / objId sem caso, −3 = não inicializado, −40 = objId desconhecido, −41 = ponteiro nulo / tamanho inválido, −42 = tamanho de payload errado, −901 = conflito bgReplacement, −5003 = valor inválido (objId 26), −9005 = erro do `0x31770` (objId 38), −10004 = config de pré-visualização inválida, −10015 = erro do objId 58.

*Tradução CPU:* usar os mesmos códigos de erro do Broadcast no caminho de aplicação.

### GR-12 — Batch objId 59 (item 1381, Nível B / DESCOBRIR, 100%)

O batch (`0x5a7b0`, 2194 B) aplica o array de uma só vez e sincroniza as flags de estado da sessão a partir das máscaras (0x2→eyeContact, 0x4→bgBlur+strength, 0x8→bgReplacement, 0x20→VKL, 0x40→AutoFocus+strength, 0x80→vignette+strength+facetracking, 0x100→denoise+strength, 0x200→bgRemove, 0x1000→VSR+geometrias, 0x8000→micEC). As máscaras 0x4000/0x2000/0x10000/0x20000/0x40000 aplicam-se ao grafo mas não sincronizam flag no batch. A máscara 0x10 é um vestígio sem efeito.

*Tradução CPU:* (ver GR-8) o batch sincroniza as flags de estado a partir das máscaras; a máscara 0x10 não se usa.

### GR-13 — Tabela estática de 15 efeitos (item 1382, Nível A / DESCOBRIR, 100%)

Tabela no `.node`, VA `0x180149f60`, 15 entradas × 0xE8 B: {máscara, objId, nome JS, tipo de registo (1…13), categoria (1=vídeo, 2=mic, 3=speaker)}.

*Tradução CPU:* manter uma tabela estática de efeitos com {máscara, objId, nome JS, tipo de registo, categoria} — os 15 efeitos do Broadcast com os seus valores exactos.

### GR-14 — Tipo→objId no produtor (item 1383, Nível A / DESCOBRIR, 100%)

T1→56/52/46/8, T2→29/4/5/6/34, T3→28, T7→51, T8→47, T11→45, T12→65, T13→66; tipos 4/5/6/9/10 mortos; T12 com 60 B, `mode` defeito 21 e `strength` defeito 0.5f.

*Tradução CPU:* os payloads por tipo são os mesmos do Broadcast (T1 = 1 byte; T2 = 12 B; T8 = 12 B; T12 = 60 B com mode 21 e strength 0.5f; T13 = 12 B); os tipos 4/5/6/9/10 não se implementam.

### GR-15 — Payloads por tipo (item 1384, Nível B / DESCOBRIR, 95%)

T1 = 1 byte (enabled); T2 = 12 B (enabled + strength + defaultStrength); T8 = 12 B (enabled + strength + facetracking); T12 = 60 B (enabled + input_resolution {w,h,fpsNum,fpsDen,isVsr} + output_resolution {w,h,fpsNum,fpsDen,isVsr} + mode int (defeito 21) + strength float (defeito 0.5f)); T13 = 12 B (enabled + modelType).

*Tradução CPU:* (ver GR-14) usar os mesmos formatos de payload do Broadcast para os efeitos partilhados.

### GR-16 — Dreno modo 4 (item 1385, Nível B / DESCOBRIR, 100%)

O dreno (`0x57110`) bifurca por tipo: tipo 1 (bool) vai pelo caminho SetUint32; os restantes pelo caminho SetObject com o tamanho fixo por tipo (12 default, 64 tipo 3, 88 tipos 4/7, 40 tipo 5, 3 tipo 6, 8 tipos 10/11, 60 tipo 12). O registo é um malloc 0x48 {tipo, máscara, nome, objId, payload, resultado=−3} drenado por uma fila única, com o resultado escrito de volta (−3 = pendente, −1 = cancelado, 0 = OK, negativo = erro).

*Tradução CPU:* cada pedido de efeito é um registo {tipo, máscara, nome, objId, payload, resultado=−3} drenado por uma fila única, com bifurcação T1/resto.

### GR-17 — Dispatcher `0x5d000` (item 1386, Nível B / DESCOBRIR, 100%)

Dois caminhos de aplicação: os registos T1 (bool) vão por `NVMXNCLT_SetUint32` → dispatcher `0x5d000`; os restantes por `NVMXNCLT_SetObject` → setter `0x5b170`. **Correcção:** "tipo 1 → `0x50630`" é incompleto — `0x50630` chama `NVMXNCLT_SetUint32`, não SetObject; os registos T1 nunca chegam ao setter (**C462**).

*Tradução CPU:* separar os efeitos "bool" (sem payload) dos efeitos "struct" (com payload validado por tamanho); um efeito bool nunca passa pelo caminho de struct (o Broadcast rejeita-o com −40 no export e −2 no setter).

### GR-18 — Máscara do export `0x9ab0` (item 1387, Nível A / DESCOBRIR, 100%)

A máscara é {24, 38, 61} (`0x2000004001000000`), não {24, 46, 61} (**C461** — o bit lido como 46 é o 38). Consequência: SetObject(46/52/56) devolve −40 (objId desconhecido); 38 É especial (salta init + validação de tamanho) e tem handler no setter.

*Tradução CPU:* (ver GR-17) a tabela de validação de tamanhos do export `0x9ab0` (8→3, 28→validador, 36→0x50, 47→12, 65→validador, 66→validador, 74→0x70, 59→0x10, 77→0).

### GR-19 — Export `0xa1f0` (item 1388, Nível B / DESCOBRIR, 100%)

Export complementar do caminho de aplicação (validação de tamanhos por objId).

*Tradução CPU:* (ver GR-18) a validação de tamanhos vive no export, não no setter.

### GR-20 — Telemetrias por efeito (item 1389, Nível C / DESCOBRIR, 100%)

Eventos por efeito aplicado, com os nomes do Broadcast: `"CamEyecontact"` (com `"lookaway: "`), `"CamBkgblur"`, `"CamBkgremoval"`, `"CamDenoise"`, `"CamVignette"`.

*Tradução CPU:* emitir um evento de telemetria por efeito aplicado, com os mesmos nomes do Broadcast — para medir quantas vezes cada efeito foi aplicado e com que parâmetros.

### GR-21 — Mapa de flags da sessão (item 1390, Nível B / DESCOBRIR, 100%)

O mapa de flags da sessão é sincronizado a partir das máscaras no batch (ver GR-12).

*Tradução CPU:* (ver GR-12) as flags de estado da sessão sincronizam-se a partir das máscaras do batch.

### GR-22 — Funções dos handlers (item 1391, Nível B / DESCOBRIR, 100%)

Funções dos handlers do setter por objId (nomes internos por endereço, quando localizados).

*Tradução CPU:* (ver GR-8) cada handler do setter tem a sua função por objId.

Ficam DESCONHECIDOS: o papel de `FrameConfig+0x68` (só o ctor escreve −1), de `+0x80/+0x88` (sempre 0), o conteúdo do mapa (nenhum insert localizado); o significado de `mode` 21 / `strength` 0.5f e de `modelType` (VFG); a diferença funcional entre os dispatchers `0x71af0`/`0x71b50`; o interior de `0x577a0`/`0x88c80` (apply do grafo — fora de âmbito, candidato a alvo da R50 para o GRAFO). 7 lotes Ghidra, 28 funções descompiladas, nenhum lote morreu por RAM.

---

## §8 — OTA (nome de `0xffffe2b1`, ciclo App, `this+0x2c`, CNVAppPhase, 19/46 — itens 1392–1396)

### OT-1 — Nome exacto de `0xffffe2b1` (item 1392, Nível B / DESCOBRIR, parcial — SELECTOR ~55–60%)

O item 1288 fica parcial. Nova contra-evidência: e2a6=RESOLUTION não encaixa no wrapper de notificação de GPU; e2ad=PIXELFORMAT não encaixa na falha de destruição de efeito; e2aa/e2ab rebaixados (devolvidos em caminhos de **sucesso** do BackgroundSourceSwap — **C467**). O `nvCV.h` com valores explícitos foi procurado na web e no GitHub e não foi encontrado; nenhum `.pdb` no disco (o único directório de debug é o `7zSfxMod.pdb` do EXE, no servidor de build); uma pista de fórum (código 104) foi descartada e registada. SELECTOR desce de ~60–65% para ~55–60%.

*Tradução CPU:* o nosso programa tem uma tabela de códigos de erro com NOMES e GLOSAS iguais às do `NvCV_Status` público da NVIDIA, e um código genérico de apanha-tudo para estados internos desconhecidos (o Broadcast usa `0xffffe2b1` como apanha-tudo; o nome exacto continua DESCONHECIDO). Nunca inventar valores numéricos.

### OT-2 — Ciclo de topo das fases App (item 1393, Nível B / DESCOBRIR, 90%)

O item 1291 vira por inteiro. Novo App IID `{089538BF-27F0-4930-9A77-F74B63EE76D3}`; executor de topo `0x101622a0`; o ciclo é polimórfico — nenhum QI para App antes de InvokePhase; o único QI para o App IID chama o slot 0x0c, não InvokePhase; o EXE inspeccionado é um stub 7z SFX que importa `CoCreateInstance` mas nunca o chama directamente em `.text` — o driver real vive no payload extraído (residual da R50). Evidência nova em `rodada49/ev/` (`exe_dis.txt` 224.145 linhas, `topcycle_1015df10.txt`, `cycle_101622a0*.txt`, `flagparser_full.txt`, `appphase_1010d700.txt`).

*Tradução CPU:* a inicialização do nosso programa distingue e regista os estados (0 = sucesso, 1 = já inicializado, 2 = falha de criação da stream) — idempotente, sem refazer o trabalho na segunda chamada.

### OT-3 — Escritor de `this+0x2c` no CommonPhaseImpl (item 1394, Nível B / DESCOBRIR, 100%)

Resolvido ao nível setter/propagação: setter `0x10037aa0` slot +0x38; defeito 0; enum↔string 1→"fail" / 2→"ignore" provado pelo CreateXml; 0→"failInstall" ~85%. **Correcção:** o GUID em VA `0x1047a074` é um **IID** (`{530FD20D-E274-463C-A28C-3B740CA161CA}`), não um CLSID (**C465** — a factory é directa + QI por IID, não criação por CLSID).

*Tradução CPU:* a decisão de erro do motor (fail/ignore/failInstall) é um enum com defeito 0, propagado por setter — o nosso programa usa o mesmo desenho (enum, não bitfield).

### OT-4 — Nomes das propriedades de CNVAppPhase (item 1395, Nível B / DESCOBRIR, parcial)

Flags `+0xd8`: nowait=1, disassociate=2, noelevate=4; `+0x78` é um **enum** com defeito 3 = "undefined" (o CreateXml recusa 3 com `E_INVALIDARG`); 8 campos serializados. **Correcção:** `this+0x78` é um enum, não um bitfield (**C466**). Os nomes IDL por offset continuam DESCONHECIDOS — precisam de parse do TYPELIB (R50).

*Tradução CPU:* as propriedades de fase são um enum com defeito "undefined" (recusado na serialização) — o nosso programa usa o mesmo desenho.

### OT-5 — Valores internos 19/46 do tradutor (item 1396, Nível B / DESCOBRIR, parcial)

**46 resolvido a 100%** ("no RTX GPU", device id < 0); 1 = já inicializado, 2 = falha de criação da stream CUDA, 0 = sucesso (todos provados); **19 continua DESCONHECIDO** (só chega via TLS `0x18011dd90`, escritor por identificar, possivelmente ramo defensivo).

*Tradução CPU:* (ver OT-2) mapear cada estado interno para um código de erro público da tabela (46 → FEATURENOTFOUND; o estado 19 mapeia para o código seguinte da tabela).

Nenhuma mudança na contagem dos 8 desconhecidos por esta frente.

---

## §9 — PERGUNTAS (1293 / 1294 / 1296 — itens 1397–1399)

### PQ-1 — 1293 RESOLVIDO: o descodificador, a chave e os valores por defeito (item 1397, Nível B / DESCOBRIR, 100%)

O descodificador é o Core `0x19baa0` / `.node` `0x9b130` (2.937 B cada, a mesma função compilada duas vezes), descompilado no Ghidra nos dois binários. Algoritmo: por byte `i`, `k = key[i mod 64]`; `i` par → `plain = (cipher − k) & 0xFF` (SUB); `i` ímpar → `plain = cipher XOR k`. Isto explica todas as medições da R48 (XOR puro e ADD/SUB puro falhavam porque a cifra é mista; o pico de IC em 64 é o comprimento da chave; os blocos duplicados a cada 320 B são 5×64; o prefixo comum de 13 B é `START_EFFECT\n` em claro). A chave (64 chars, literal `.rdata` byte-idêntico nos dois binários): `8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd` — **o mesmo hash SHA-256 do OL-20**. Verificado: `global_config.bin` (24.576 B) e `common_config.bin` (452 B) descodificam a **100,0% printable**, round-trip `encode(decode(raw)) == raw` byte a byte. Formato: `START_EFFECT / <ficheiro>.json / <JSON numa linha> / END_EFFECT`. Valores por defeito: `av_stream_dump_config = {"dump_directory": "", "enabled": false}` (dump desligado, pasta vazia); o irmão `av_stats_dump_config` igual; `enable_audio_dump_option` = `true`. Bónus: o `defaults_config.json` mostra o `eyeContact` desligado por defeito. **Correcções:** o descodificador é o que os 6 candidatos da R48 chamam (**C468**); a cifra mista explica as medições da R48 (**C469**). Armadilha evitada e registada: o `std::string` global da chave está em `.data` e vale zero em repouso — ler os 32 B de `DAT_1802ad680`/`DAT_180149000` directamente dá zeros; a chave só existe depois do inicializador estático copiar o literal `.rdata` para o heap.

*Tradução CPU:* dump de A/V desligado por defeito, pasta vazia — o `av_stream_dump_config` deles é `{"enabled": false, "dump_directory": ""}`; o dump só cria a pasta quando enabled é verdadeiro E dump_directory não está vazio.

### PQ-2 — 1294: nomes dos estados 1–6 — DESCONHECIDOS (item 1398, Nível D / DESCOBRIR, parcial — DESCONHECIDO, regra de parada)

5 ângulos novos tentados, todos zero: 16 grafias no renderer, `main.js`, todo o asar, 92 strings "state" no Core, RTTI do Core — só 3 enums MAI (Listening/Processing/Playback). O item 1294 fica parcial.

*Tradução CPU:* nenhuma; os nossos estados de preview são nossos.

### PQ-3 — 1296: `envydis` — indisponível sem compilação (item 1399, Nível D / DESCOBRIR, parcial — DESCONHECIDO por ferramenta)

`envydis` não está instalado, não há pacote apt, não há binário pré-construído, o upstream é MIT com 0 releases — só fonte; compilar está vedado pela ordem do Silvio e a toolchain está incompleta (`flex`/`bison` ausentes, RAM ~175–335 MB); a fonte não foi lida. O item 1296 fica parcial. Pistas para a R50: PQ-L1 (segunda chave global = alfabeto Base64, papel desconhecido), PQ-L2 (segunda variante do descodificador no `.node`, `0x9bcb0`), PQ-L3 (carimbo de versão `"961c151d… 3.11.2"` no construtor de `Value` `0x6c790`). 4 lotes Ghidra OK.

*Tradução CPU (por referência):* a (17) continua respondida sem o toolkit (item 1295, 100%) — nada de novo a implementar.

---

## §10 — RING (anel produtor→consumidor — itens 1400–1406)

### RG-1 — Corpo completo do validador de ficheiro de origem Core `0xc1a10` (item 1400, Nível A / DESCOBRIR, 95%)

O item 1318 fecha-se. `[MDFLIO]` validador de ficheiro de origem, desmontado a partir dos bytes (`c1a10_full.txt`, 516 linhas); struct com path, probe, has-video/audio, w/h, bit depth, codecs; 6 razões de falha acumuladas (extensões {.mp4,.m4a,.mp3,.wav}; sem streams; codec de vídeo; bit depth > 8; resolução < 360p / > 4096 por eixo / ímpar; codec de áudio); helper `0xc7420` com dedup (máx. 6); devolve `0xffffdc64` se houver razões, 0 se válido; chamadores `0xd786f` (em `0xd7770`) e `0xc2ef4`.

*Tradução CPU:* validar o ficheiro de origem antes de usar, como o validador `[MDFLIO]` — aceitar só as 4 extensões, exigir pelo menos um stream, rejeitar bit depth > 8 e resoluções fora de 360p–4096 ou ímpares; acumular TODAS as razões (até 6, sem duplicados) e reportá-las juntas.

### RG-2 — Preenchedores das listas locais do produtor (item 1401, Nível B / DESCOBRIR, 95%)

O item 1319 fecha-se. O ctor `0x20f160` (objecto de 0x3b30 B) zera a lista A (`+0x36c8`, 256 dwords) e a lista B (`+0x32c4`); o tracker `0x212dc0` preenche-as por `movups` de 0x400 B do M4 — A = snapshot do slot 2 (streaming-active), B = snapshot do slot 1 (DLL-loaded) — com diff, log por PID (helper `0x212b00`, códigos 1–6), clamp a 256 (`0x210cd0`). **Correcção:** as escritas `0x36c8` em `0x81cfa` e `0x31f8` em `0x81a28` pertencem à função de reset `0x7fce0` e caem noutro objecto — falsos positivos de grep por offset (**C474**).

*Tradução CPU:* manter snapshots locais das listas de consumidores (DLL-loaded e streaming-active), copiar a lista partilhada para um array local de 256 PIDs com a contagem, em cada ciclo do monitor; fazer diff e registar cada PID que entra ou sai; clampar contagens > 256 a 256.

### RG-3 — Escritor de `produtor+0x31f8` (item 1402, Nível A / DESCOBRIR, 95%)

O item 1320 fecha-se. O escritor é o ctor (`movl $0x3` — **triple-buffer por defeito**); cursor round-robin mod 3 no tracker.

*Tradução CPU:* anel de quadros com 3 slots (triple-buffer) por omissão — cursor = (cursor + 1) mod 3; não usar 15 slots nem a tabela de potências-de-dois de `0x1f0a0` (outro objecto).

### RG-4 — Algoritmo do checksum M2 (item 1403, Nível A / DESCOBRIR, 100%)

O item 1321 fecha-se. O checksum M2 é **CRC-32/ISO-HDLC (zlib `crc32`)**: polinómio literal `0x04C11DB7`, tabela lazy, init `0xFFFFFFFF`, `~CRC32` → `produtor+0x18d0`, dados em `+0x18e0` com len `0x1898`, 3 chamadores. **Correcções:** a função é o Core `0x214500`, não a vcam `0x14500` (essa é metade de `0x14090`, cauda do abridor M3) (**C470**); o ponteiro de dados é `+0x18e0`, não `+0x88` (**C472**).

*Tradução CPU:* integridade do cabeçalho partilhado com CRC-32/ISO-HDLC (init 0xFFFFFFFF, xorout 0xFFFFFFFF, polinómio 0x04C11DB7) sobre o corpo montado (0x1898 B a partir de `+0x18e0`), guardar `~CRC32` no campo de checksum e republicar o cabeçalho depois de cada actualização; não copiar o "loop de bitmask" que precede cada chamada — é um no-op.

### RG-5 — Semântica exacta dos helpers de lock M4 (item 1404, Nível A / DESCOBRIR, 95%)

O item 1322 fecha-se. `0x15110` = lock inter-processo com timeout de 1 s + guarda RAII, **lança excepção em timeout** (`_CxxThrowException`, "Interprocess mutex timeout when locking. Possible deadlock: owner died without unlocking?"); `0x14ec0` = spin-acquire; `0x15480` = unlock; só dois pares de sítios (`0x17410`/`0x175a0`, mutex = M4+`0x0`); `0x178a0` é o irmão para o mutex B (M4+`0x4`). Reconciliado com o OLHOS OL-16 (`0x17960`, código 2 = "lista mudou"; código 1 = "poke" continua DESCONHECIDO).

*Tradução CPU:* mutex inter-processo com timeout de 1 s e guarda RAII — lock por spin com cmpxchg (0→1) e backoff progressivo; em timeout, registar a mensagem de deadlock e abortar a operação; dois mutexes por canal (A para mutação, B para notificação).

### RG-6 — Nome COM do slot 3 (`0xe780`) (item 1405, Nível A / DESCOBRIR, 90%)

O item 1323 fecha-se. A RTTI prova que `0x59828` é a vtable de **`IAMStreamConfig`** (classe `RTXVirtualCameraStream`, 18 bases, mdisp 360 = `0x168`) e que tem **7 entradas, não 8** (o 8.º qword é o COL da tabela seguinte — **C471**); os slots 5/6 estão provados (`GetNumberOfCapabilities`); **a hipótese da R48 está refutada: `0xe780` (slot 3) implementa `SetFormat` e `0x9630` (slot 4) implementa `GetFormat` — trocados face ao SDK** (**C473**) — padrão também confirmado em `IKsPropertySet` (Get no slot 4, Set = stub E_NOTIMPL no slot 3), mas não em `IAMVideoControl` (slot 3 = `GetCaps` stub, correcto); o mecanismo da troca é DESCONHECIDO (headers próprios vs bug de build); o efeito prático provável é degradação silenciosa, não crash.

*Tradução CPU:* o pin da nossa câmara virtual tem de expor IAMStreamConfig na ORDEM CORRECTA do SDK (GetFormat no slot 3, SetFormat no slot 4) — NÃO copiar a ordem trocada do Broadcast.

### RG-7 — Transversal: estrutura RTTI/COL, helpers de cópia, marcador `[VCAMDS]` (item 1406, Nível B / DESCOBRIR, 100%)

A RTTI nesta DLL usa **RVAs de 32 bits** (não VAs de 64 bits): Complete Object Locator (24 B) = signature(4), offset(4), cdOffset(4), pTypeDescriptor RVA(4), pClassHierarchyDescriptor RVA(4), pSelf RVA(4). Tabelas de vtable re-lidas em bytes: `0x597f8` (IQualityControl, 5 entradas), `0x59828` (IAMStreamConfig, 7), `0x59868` (IKsPropertySet, 6), `0x598a0` (IAMVideoControl, 9) — contíguas em `.rdata`, separadas pelo ponteiro COL no slot −1 de cada uma. Helpers de cópia: `0x200e0` = cópia de `AM_MEDIA_TYPE`; `0x1fd50` = `CMediaType::operator=`; `0x1ff20` = "alocar + copiar o media type corrente". Marcador em `0x598e8`: qword `0x5d53444d4143565b` = ASCII `"[VCAMDS]"`.

*Tradução CPU:* (diagnóstico) na nossa DLL, manter a hierarquia de classes explícita e legível por RTTI para que qualquer inspecção futura identifique o pin e as suas vtables sem adivinhar; reutilizar os helpers de cópia de AM_MEDIA_TYPE em vez de copiar a struct à mão.

8 desconhecidos inalterados por esta frente (3 resolvidos, 5 parciais, 0 desconhecidos).

---

## §11 — Correções C436–C474 (39)

| # | Frente | Correcção |
|---|--------|-----------|
| C436 | KE | A 2.ª `memcpy` de `0xecb30` vai para `yuvOffsets` (`0x1802c3128`), não para `matRgb2Yuv` (`0x1802c3100`) — `matRgb2Yuv` não é destino de nenhuma `memcpy` no Core. |
| C437 | KE | "or/shl vs bfi.b64" impreciso — os dois lados usam shl/and/or E bfi.b64; a diferença é a ordem da combinação (RGBA64 junta R+G numa metade e faz um `bfi` final; BGRA64 faz `bfi` de R+G e cola B com `or.b64`). |
| C438 | KE | Os corpos completos dos dois kernels uchar 64 bits já estavam extraídos na R48 (`ke5_tmp_RGBA64.txt` / `ke5_tmp_BGRA64.txt`); a R48 deixou o par "por traçar" apesar de o material já lá estar. |
| C439 | Q1 | A vtable `0x262110` tem 6 slots, não 30 (primária `IMFSourceReaderCallback`); `+0x30` é o COL da vtable seguinte; a secundária `0x262148` tem 29 slots, não 30; o "espelhamento a partir de `+0x38`" era contiguidade em `.rdata`. |
| C440 | Q1 | O objecto de `ActivateObject` em `0x1ec9ed` NÃO é a saída da fábrica — é o `IMFActivate*` enumerado (`array[i]` de `MFEnumDeviceSources`); a saída da fábrica está em `0x70(%rsp)`. |
| C441 | Q2 | `+0x18` NÃO é "stride/formato (não provado)" — é a constante 4, bytes por pixel (4 canais RGBA); stride e formato NvCVImage estão eliminados. |
| C442 | Q2 | A captura "PNG em memória" NÃO é PNG — o buffer é RGBA cru de `largura*altura*4` bytes; a string `"image type: JPG/PNG, size: "` pertence a um formatador de log genérico. |
| C443 | Q2 | A cadeia do produtor continua para dentro do Core — o callback é guardado em `singleton+0xf6f8` por `NVMXNCLT_SetCoreBackendMetadata` (`0x180009960` → `0x180045530`) e o despacho é `CoreNotify 0x18003fc60`. |
| C444 | Q3 | `0x125550` TEM chamadores directos (refuta a R48 Q3-b): 3 call sites, todos no `EffectCombinationUpdate 0x128fb0` (`0x12919e`, `0x12930e`, `0x129389`). |
| C445 | Q3 | `"NvVFX_CudaStreamDestroy"` NÃO está em `0x14f1fa` — isso é `"Error setting frame-gen input width"`; a string está em `0x180244a58`, thunk `0x11de30`. |
| C446 | Q3 | R NÃO é `(double)format+0x0c / (double)format+0x10` — `0x122200` (45 B) lê `*(u32)(obj+0x198) / *(u32)(obj+0x19c)`, com retorno 0,0 se algum for 0. |
| C447 | Q3 | A divisão inteira com defeito 30 usa `desc48+0x10/+0x14` em `0x131e40`, não `+0x0c/+0x10`. |
| C448 | Q3 | `0x1212c0` é o ctor do processador-local, não do desc48 (inicializa mutex `+0x00`, qualidade `+0x124=21` + força `+0x128=0,5f` + sentinela `+0x170=-1`, janela de latências, R `+0x198/+0x19c=0`, stream `+0x1c0=0`). |
| C449 | Q3 | Tamanhos reais: `0x14b770` = 2.600 B (a R48 dizia 2.615 B); `0x147f70` = 1.332 B (a R48 dizia 1.337 B). |
| C450 | Q3 | O aspecto do FaceTrack usa `desc48+0x18/+0x20`, um par diferente do fps — resolve a tensão fps-vs-aspecto a favor de fps para R. |
| C451 | Q4 | `0x136910` LÊ directamente desc48+0x8 (w) e +0xc (h) — a R48 Q4-5 só tinha o +0x1c; continua verdade que NÃO lê +0x1c nem nenhum outro offset da cópia. |
| C452 | Q4 | `0x131e40` NÃO é um "leitor do desc48" — é o **aplicador do formato da sessão** (copia os 48 B para elementos de um vector de 80 B, calcula fps, lê a flag em +0x2c, chama `NvCVImage_Create` por elemento). |
| C453 | Q4 | O helper `0x1800d93b0` corre SÓ em `0x21f770`, `0x21f880` e `0x21f990` (1× cada); `0x21fcb0` e `0x21fdb0` NÃO o chamam — vão directo ao mutex `+0x138`. |
| C454 | OLHOS | `0x7ce0` é `CRTXVirtualCameraStream::CheckMediaType`, NÃO SetFormat (revoga a R48 OL-15); SetFormat é `0xe780` (IAMStreamConfig vtable índice 3). |
| C455 | OLHOS | `0x1802162d0` NÃO é o primitivo de espera do `_Mtx` (revoga a nota da R48 OL-14) — é o stub no-op (`jmp *%rax`) do `__guard_dispatch_icall` do Control Flow Guard. |
| C456 | OLHOS | A tabela em `0x1802ac400` NÃO é uma tabela de descritores de modelo e o slot NÃO tem 228 B (revoga a R48 OL-20) — é uma tabela de 15 PATHS ANSI de 260 B cada, com cabeçalho de 8 B {0, −1}; o "parser do manifest/blob 0xF3C" não existe — 0xF3C é só o tamanho da cópia em bloco. |
| C457 | OLHOS | Os slots do hash SHA-256 SÃO lidos (revoga a R48 OL-20, "hash nunca lido") — a 4ª cópia é lida por `NvAFXPLUGIN_GetNextBestEndpoint` como agulha de busca nos nomes dos audio endpoints, e a 6ª cópia é passada como valor esperado ao helper `0x18019baa0`. |
| C458 | OLHOS | Refina a R48 OL-17: `header+0x18c4 == 1` é o gate "frame válido" do caminho de cópia; `header+0x30`/`+0x34` são o par de frame-rate (70%); as entradas da lista de resoluções têm 24 B. |
| C459 | GRAFO | NÃO há "string em `+0x28`" no `FrameConfig` — `+0x28` é o `max_load_factor` (1.0f) do `unordered_map`, que começa em `+0x28` (não `+0x30`); os helpers em `0x121d30` são a deep-copy do mapa, não cópia de string. Também cai "+0x2c = 1.0f" — é `+0x28`. |
| C460 | GRAFO | A tabela NAPI da R48 §3.5 está deslocada de um a partir de `generateAudioWaveform` — 11 pares errados; valores correctos: `generateAudioWaveform → 0x6f020`, `SetVideoPreviewConfiguration → 0x64540`, `GetGenAIImage → 0x64750`, `ReadMaxineConfig → 0x64a20`, `WriteMaxineConfig → 0x64c40`, `InvokeCameraSetting → 0x648e0`, `TogglePerfStatPreview → 0x64980`, `UnInitialize → 0x4f4b0`, `ForcefullTermination → 0x656e0`, `SendPerfEvent → 0x658d0`, `SendCrashEvent → 0x65b00`, `SendClickEvent → 0x65c20`. |
| C461 | GRAFO | A máscara do export `0x9ab0` é {24, 38, 61} (`0x2000004001000000`), não {24, 46, 61} — o bit lido como 46 é o 38; SetObject(46/52/56) devolve −40; 38 É especial e tem handler no setter. |
| C462 | GRAFO | "Tipo 1 → `0x50630`" é incompleto — `0x50630` chama `NVMXNCLT_SetUint32`, não SetObject; os registos T1 nunca chegam ao setter `0x5b170` — vão para o dispatcher `0x5d000`. |
| C463 | GRAFO | `[3]` não é "fps" — é o numerador (`+0x0c`); `[4]` é o denominador (`+0x10`); `[5]`/`[6]` são largura/altura de saída (`+0x14`/`+0x18`). |
| C464 | GRAFO | O `FrameConfig` tem 0x90 B no total; as cópias `0x121d30`/`0x76bc0` copiam 0x80 B (`+0x00…+0x7f`); só o copy-assign `0x20e70` copia `+0x80/+0x88` — e o mapa é recriado vazio pelo copy-ctor e pelo copy-assign (só o `0x121d30` faz deep-copy). |
| C465 | OTA | O GUID em VA `0x1047a074` é um **IID** (`{530FD20D-E274-463C-A28C-3B740CA161CA}`), não um CLSID — a factory é directa + QI por IID, não criação por CLSID. |
| C466 | OTA | `this+0x78` é um **enum** com valor por omissão **3 = não definido** (o CreateXml recusa 3 com `E_INVALIDARG`), não um bitfield; o bit 0 desse enum alimenta o argumento no-wait do InvokeApp. |
| C467 | OTA | e2aa/e2ab rebaixados de "bom" para FRACO — são devolvidos em caminhos de **sucesso** (estado corrente) da máquina `0x18012e750`; o mapeamento por offset mantém-se como melhor hipótese, mas com 2 contra-indícios (e2a6, e2ad) e 2 encaixes rebaixados. |
| C468 | PERGUNTAS | Nenhum dos 6 endereços da R48 §1.2 é a rotina de descodificação — os 6 são o caminho de load; a rotina é o **chamado** do loader: Core **`0x19baa0`** (2.937 B) / `.node` **`0x9b130`** (2.937 B), com a chave de 64 chars no literal `.rdata`. O veredicto "valores por defeito DESCONHECIDOS" da R48 **cai**. |
| C469 | PERGUNTAS | As 6 vias de cifra excluídas na R48 ficam explicadas pela cifra mista SUB-par/XOR-ímpar com chave de 64 chars: o IC com pico em 64 é o comprimento da chave; o espaçamento de 320 B dos blocos duplicados é `5 × 64`; o prefixo comum de 13 B é o cabeçalho em claro `START_EFFECT\n`. |
| C470 | RING | A função de checksum é o Core `0x214500`, não a vcam `0x14500` — a vcam `0x14500` é meio de função dentro de `0x14090` (cauda do abridor M3); a função real tem exactamente 3 callers (`0x210538`, `0x2119fe`, `0x213afe`). |
| C471 | RING | A vtable `0x59828` tem 7 entradas, não 8 — `[0xe6d8, 0x7cb8, 0xe758, 0xe780, 0x9630, 0x9d50, 0x9e40]`; o 8.º qword é o ponteiro COL da tabela seguinte (`0x59868`). O mesmo padrão vale para as outras tabelas: `0x597f8` tem 5 (não 6), `0x59868` tem 6 (não 7). |
| C472 | RING | O ponteiro de dados do checksum é `produtor+0x18e0`, não `+0x88` — o CRC cobre o corpo montado do M2 em `+0x18e0..+0x3178` (0x1898 B), depois do `memcpy` a partir de `+0x88`. |
| C473 | RING | A hipótese do item 1323 ("`0xe780` ~70% CheckMediaType/QueryAccept") está **refutada** — `0xe780` é `IAMStreamConfig::SetFormat` no slot 3 e `0x9630` (slot 4) é `GetFormat`; as duas estão trocadas face ao SDK. |
| C474 | RING | Falsos positivos de grep por offset: as escritas `0x36c8` em `0x81cfa` e `0x31f8` em `0x81a28` pertencem à função de reset `0x7fce0` e caem noutro objecto; a escrita `0x31f8` em `0x20891` pertence à função `0x1f0a0` (outro objecto, tabela de 15 potências-de-dois), não ao produtor. |
## §12 — Checklist (68 entradas novas [ ] + 1 por referência)

Secção "Traduções CPU (Rodada 49)" acrescentada ao `CHECKLIST_NOSSO.md` (canónico + 2 espelhos, md5 verificados — ver §16). Distribuição: KE 5, Q1 4, Q2 1, Q3 9, Q4 7, OLHOS 17, GRAFO 12, OTA 5, PERGUNTAS 1, RING 7; + 1 por referência (PQ-3 — (17) confirmada sem o toolkit).
**Traduções CPU (Rodada 49) — par 64 bits RGBA64/BGRA64, fábrica SourceReaderCallback, 4.º qword = 4 Bpp, Transfer/retarget/stream NvVFX, qualityMode = relight, CheckMediaType/DecideBufferSize, Output Bridge, tabela de paths, FrameConfig, ciclo App, descodificador da config, validador [MDFLIO]/CRC-32 (R49-*.md):**

**KE — par 64 bits RGBA64/BGRA64 (R49-KE.md):**

- [ ] R49-KE-1 — **[16-BITS] Empacotar RGBA/BGRA 16 bits na ordem certa: cada canal no seu `u16`, sem trocar as metades.** O nosso formato de trabalho é BGRA 8 bits, mas se algum dia houver um caminho 16 bits (por exemplo, entrada YUV 10/12 bits ou saída para um consumidor 16 bits), o pixel de 64 bits é 4×`u16` little-endian em ordem de memória `[B, G, R, A]` (BGRA) ou `[R, G, B, A]` (RGBA), com o alfa a 0 quando não há alfa — exactamente como o par 32 bits já faz (`[B, G, R, A=0]`). Erro que o Broadcast comete e que NÃO se repete: os escritores `YuvToRgbKernel<… RGBA64/BGRA64>` dele juntam as duas metades de 32 bits trocadas (`bfi.b64` com os operandos invertidos), de modo que o RGBA64 dele sai `[B, 0, R, G]` em vez de `[R, G, B, 0]`. Regra de implementação: montar primeiro a metade baixa (`B|G<<16` em BGRA, `R|G<<16` em RGBA) e a metade alta (`R` / `B` + alfa) como dois `u32` separados, e só depois juntar — e testar o empacotamento com um pixel de teste em que R, G e B sejam todos diferentes e não-nulos (por exemplo R=0x11, G=0x22, B=0x33), comparando os 8 bytes escritos com o esperado byte a byte. Fonte: PTX1 do Broadcast, execução simbólica R49-KE (`rodada49/r49_ke64_sym.py`); referência pública: NvCVImage Enumerations (`NVCV_RGBA` = Red, green, blue, alpha; `NVCV_BGRA` = Blue, green, red, alpha; a largura 16 bits vem de `NVCV_U16`). Fonte: R49-KE.md KE-1a (item 1324, 100%).
- [ ] R49-KE-2 — **[16-BITS] Nunca fazer OR de dois canais no mesmo slot: um canal por posição, sempre.** No caminho 16 bits do Broadcast, o escritor BGRA64 faz `or.b64` do B por cima dos bits onde o R já está (`G<<56 | (R|B)<<8` em 8 bits/componente; `G<<48 | (R|B)` em 16 bits), de modo que R e B se fundem num só byte e a cor original já não pode ser recuperada quando R ≠ B — o executor simbólico da R49-KE marca conflito nos 8 bits em todos os stores dos 6 kernels BGRA64. Regra para o nosso programa: o empacotamento de um pixel é sempre uma colocação de cada canal na sua posição disjunta (deslocamento + máscara, ou `prmt`/`bfi` com intervalos que não se sobrepõem), nunca um OR de dois valores que possam ocupar os mesmos bits; e o teste de empacotamento usa sempre R ≠ B (por exemplo R=0x11, B=0x33) para que uma colisão R|B seja visível no byte de saída. Fonte: PTX1 do Broadcast, execução simbólica R49-KE; referência pública: PTX ISA (`bfi` insere um campo de bits de `a` em `b`; `or` funde — não separa). Fonte: R49-KE.md KE-1b (item 1324, 100%).
- [ ] R49-KE-3 — **[16-BITS] Empacotar por metades nomeadas, não por OR final.** Quando um pixel de 64 bits for montado a partir de peças de 32 bits, dar nome às duas metades (`lo32`, `hi32`) e juntá-las com uma única inserção de campo (`lo32 | hi32<<32`), verificando que os intervalos de bits são disjuntos; nunca colar a última peça com um OR sobre um valor já montado — foi exactamente esse OR final que fundiu R e B no BGRA64 do Broadcast. Fonte: PTX1 do Broadcast, R49-KE (KE-1c). Fonte: R49-KE.md KE-1c (item 1324, 100%).
- [ ] R49-KE-4 — **[FORMATOS] Testar o round-trip escritor↔leitor para cada formato de pixel, com um pixel de teste assimétrico.** No Broadcast, o escritor BGRA64 e o leitor BGRA64 discordam em todas as posições de bits: o escritor emite `G<<56 | (R|B)<<8` e o leitor espera `[B, G, R, A]` com B nos bits 0..15, G nos 16..31 e R nos 32..47 — um round-trip YUV→RGB→YUV por BGRA64 não preserva a imagem. Regra para o nosso programa: para cada formato de pixel suportado (BGRA 8 bits hoje; 16 bits se vier a existir), o teste de formato escreve um pixel conhecido (R, G e B todos diferentes, por exemplo 0x11/0x22/0x33) pelo caminho de escrita, lê-o de volta pelo caminho de leitura e compara os três canais — o teste falha se qualquer canal mudar de posição, desaparecer ou fundir-se com outro. Um formato só se considera suportado quando o round-trip passa. Fonte: PTX1 do Broadcast, R49-KE (KE-1d); referência pública: NvCVImage Enumerations (`NVCV_BGRA` = Blue, green, red, alpha). Fonte: R49-KE.md KE-1d (item 1324, 100%).
- [ ] R49-KE-5 — **[16-BITS] Conversão 8↔16 bits: byte alto nos dois sentidos.** Se o nosso programa vier a aceitar YUV 16 bits (10/12 bits em contentor 16 bits) ou a emitir RGB 16 bits, a conversão é: 8→16 bits por `v<<8` (byte alto, byte baixo a 0 — a convenção do Broadcast) e 16→8 bits por `v>>8` (byte alto — como o caminho `ushort→BGRA32` dele faz correctamente). Não usar `v*257` nem o byte baixo sem uma decisão explícita registada, porque muda todos os valores de cor em 1/255. Fonte: PTX1 do Broadcast, R49-KE (KE-1e). Fonte: R49-KE.md KE-1e (item 1324, 100%).

**Q1 — fábrica SourceReaderCallback, sítios, telemetria (R49-Q1.md):**

- [ ] R49-Q1-1 — Enumerar as câmaras com o fluxo Media Foundation do Broadcast: `MFCreateAttributes` → `SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)` → `MFEnumDeviceSources(&array, &count)`; por dispositivo, ler `MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME` e `MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK` com `IMFActivate::GetAllocatedString` (o nome para mostrar ao utilizador, o symbolic link como identificador único); criar a media source com `IMFActivate::ActivateObject(IID_IMFMediaSource, &pSource)`; caminho alternativo quando já se conhece o symbolic link: `MFCreateSourceResolver` + `CreateObjectFromURL(symbolicLink, MF_RESOLUTION_MEDIASOURCE, NULL, &type, &pSource)`. O nosso programa usa exactamente estas APIs MF — é padrão Windows, não lógica proprietária — e guarda o symbolic link por dispositivo para re-seleccionar a mesma câmara entre sessões. Fonte: R49-Q1.md Q1-T1 (item 1327, 100%).
- [ ] R49-Q1-2 — Organizar a captura como o Broadcast: um objecto callback por fonte de vídeo que implementa `IMFSourceReaderCallback` (`OnReadSample` / `OnFlush` / `OnEvent`, com `OnFlush`/`OnEvent` a devolver `S_OK` quando não usados) e herda de uma base de estado que guarda a lista de modos (w, h, num, den) e o modo corrente; o callback recebe a `IMFMediaSource` activada e anexa-a pela base (`SourceReaderBase`); o índice do modo corrente é resolvido por correspondência (w, h, fps) na lista, com wildcard de fps. No nosso programa (CPU), a mesma separação: o callback assíncrono só recebe amostras e a base guarda modos/estado — nada de lógica de captura dentro do processamento de olhos. Dispositivos DirectShow (legado) usam um callback irmão (`ISampleGrabberCB` + mesma base); no Windows 10/11 só precisamos do caminho MF. Fonte: R49-Q1.md Q1-T2 (item 1328, 100%).
- [ ] R49-Q1-3 — O Broadcast carrega dinamicamente `NvTelemetry64.dll` (`LoadLibrary` + `GetProcAddress` de 25 exports: `InitializeTelemetryStandalone_2`, `UninitializeTelemetry`, `SubscribeForTelemetryNotifications` / `UnsubscribeFromTelemetryNotifications`, `NvTelemetrySendEvent(_2)`, `NvTelemetrySendAnonymousEvent(_2)`, `NvTelemetrySendFeedback_2..5`, actividades, consentimentos, `DeviceId`, `SetDistributedTracingState`), inicializa com (deviceId, configFilePath) e subscreve notificações com um callback de 6 eventos; no teardown faz `UnsubscribeFromTelemetryNotifications(handle)` e `UninitializeTelemetry()` e `FreeLibrary`. O NOSSO programa NÃO tem telemetria: nada de DLL externa, nada de envio de eventos, nada de subscrição, nada de `Telemetry_config.json` — o programa é local, sem rede, e qualquer diagnóstico futuro tem de ser local e opt-in. Esta entrada existe para registar o que NÃO se copia. Fonte: R49-Q1.md Q1-T3 (item 1329, 100%).
- [ ] R49-Q1-4 — Na configuração da source reader o Broadcast só aceita RGB32 (o array local de tentativas é `{RGB32, Base}` mas o limite compilado só usa `[0]` = RGB32; ver R48-Q1-3). O nosso programa, ao negociar o media type da câmara, deve pedir RGB32 em primeiro lugar e saber que o Broadcast não faz fallback para Base neste caminho — se a câmara não oferecer RGB32 nativo, é o conversor MF que trata a conversão, não um segundo modo. Fonte: R49-Q1.md Q1-T4 (item 1327, 100%).

**Q2 — 4.º qword = 4 Bpp (R49-Q2.md):**

- [ ] R49-Q2-1 — Captura em memória: o registo de captura deles é `{tamanho, largura, altura, bytes_por_pixel=4, ponteiro_para_bytes, id_do_efeito}` — o 4.º campo é a constante 4 (bytes por pixel = 4 canais RGBA, 8-bit) e NÃO é stride nem formato: o stride é `largura*4` e o buffer tem `largura*altura*4` bytes. O nosso registo de captura deve guardar `bytes_por_pixel = 4` como constante e calcular `stride = largura*4` e `tamanho = largura*altura*4` a partir dela — nunca guardar o stride como campo nem o derivar de um formato. Antes de entregar o quadro ao resto do programa, trocar os canais R↔B de cada pixel (BGRA→RGBA, in-place, como o `0x180095210` deles: por linha, `largura` pixels de 4 bytes, `buffer[0] ↔ buffer[2]`), porque o consumidor (canvas/JS) é RGBA e o pipeline trabalha em BGRA. Fonte: R49-Q2 (Core `NvBroadcastCore.dll`: escritores `0x180032c57` e `0x18003d7b1`; `0x180095210`; `0x180097e90`). Fonte: R49-Q2.md (item 1331, 100%).

**Q3 — presets, Transfer, retarget, stream, R = fps, nó 21 (R49-Q3.md):**

- [ ] R49-Q3-1 — o nosso enum de presets tem 23 entradas (0–22) com os códigos de 3 letras, mas o builder só constrói 9 — os outros 14 existem no enum como "pedidos sem construtor" e o reconcile ignora-os (nunca cria stage para eles); cada preset construído regista o seu nome de efeito provado (MSK = GreenScreen + NPP_RESIZE; AF = FACE_TRACK; BLR = NPP_BLUR; DNO = Denoising; EC = GazeRedirection; PFG = PBG = Transfer; VIG = EFFECT_VIGNETTE; VKL = EFFECT_STUDIO_RELIGHTING); a lookup de preset usa FNV-1a dos 4 bytes do id, igual à deles; o id 5 é tratado à parte como flag "vsrEnabled" no retarget de resolução. Fonte: R49-Q3.md Q3-1 (item 1337, 85%).
- [ ] R49-Q3-2 — o nosso nó Transfer é UM só efeito com UM só `Setup`, instanciado duas vezes (foreground id 12, background id 13): o `Setup` guarda o parâmetro recebido em `nó+0x18` e delega ao feature, propagando o `NvCV_Status` com a string de erro; o que distingue as duas instâncias é o id de tipo (guardado no stage) e a entrada de parâmetros da lista de efeitos vinculada a cada uma — nunca um segundo `Setup` nem um segundo nome de efeito; o `Setup` por omissão dos tipos sem implementação é um stub que retorna 0. Fonte: R49-Q3.md Q3-2 (item 1338, 85%).
- [ ] R49-Q3-3 — o nosso `EffectCombinationUpdate` destrói o cache de estado do node manager antes de reconstruir a combinação de efeitos: percorre a lista de stages, faz teardown de cada stage com o graph manager, liberta-o e põe o ponteiro a zero, depois liberta os nós da lista e repõe a cabeça; a destruição corre em três ramos — guarda de cache obsoleto (com log "Previous node manager state cache not cleared - destroying now"), caminho de zero efeitos (antes do stop-processing-and-clear) e sempre após o reconcile; se o reconcile falhar, salta o eager load do frame-gen com log. Fonte: R49-Q3.md Q3-3 (item 1339, 100%).
- [ ] R49-Q3-4 — o nosso retarget corre sob o mutex do processador-local e tem 4 passos por ordem — (1) retarget do Node Manager com o desc48 novo (o FaceTrack recebe o aspecto `desc+0x18 / desc+0x20` como float e cada nó recebe o seu `Setup` com o payload da entrada); (2) retarget de cada grafo retido (drenar o stream, reset/recriar/re-inicializar os nós de pós-processamento e os sensíveis à resolução, realocar o buffer temporário); (3) retarget dos buffers de pós-processamento com validação da máscara AIGS; (4) libertar o mutex; cada falha regista o seu erro com o nome do nó, sem abortar os passos seguintes. Fonte: R49-Q3.md Q3-4 (item 1340, 95%).
- [ ] R49-Q3-5 — o nosso reconciliador de pós-processamento faz diff por nome entre a lista desejada e a lista viva — conta duplicados por nome, cria os nós em falta pelo nome (com log "Added post-process node: <nome>"), destrói os nós vivos sem correspondência (com log "Removed" e erro "Could not destroy removed post-process node" se falhar), e só no fim substitui os vectores vivos pelos novos de uma vez; se uma criação falhar, descarta os nós já criados com "Discarding" e deixa o grafo vivo intacto; lista viva nula devolve -12. Fonte: R49-Q3.md Q3-5 (item 1341, 95%).
- [ ] R49-Q3-6 — o nosso rebind de stage compara um snapshot de 16 bytes guardado no stage com os 6 campos da nova config (4 inteiros + 2 bytes + byte de validade); se nada mudou, só actualiza o ponteiro da config e regista "Rebound" com o id do tipo e o kind; se mudou e há mais de 1 nó, realoca o buffer temporal do grafo (com erro "Error rebinding node graph temporary buffer" se falhar); em qualquer caso refaz as ligações entre nós (primeiro sem entrada, último a apontar para a config do stage, restantes para o contexto do grafo); a flag "sujo" do stage é pegajosa — uma vez suja, só a recriação a limpa; criar-se-faltar / revincular-se-existir, nunca recriar por mudar um parâmetro. Fonte: R49-Q3.md Q3-6 (item 1342, 95%).
- [ ] R49-Q3-7 — o nosso programa tem DOIS tipos de stream com ciclos de vida separados — o stream de stage (cria no nascimento do stage, destrói no teardown depois de drenar) e o stream de feature (cria no init do feature/worker, destrói na saída do worker ou no stop-processing-and-clear, também depois de drenar); nunca partilhar um stream entre stage e feature; o worker de frame-gen detém o seu próprio stream do arranque à saída; o processador-local detém um stream de feature próprio (`+0x1c0`) criado no Basic init e destruído no stop-processing-and-clear. Fonte: R49-Q3.md Q3-7 (item 1343, 95%).
- [ ] R49-Q3-8 — o nosso processador-local guarda o fps como racional (numerador e denominador em dois `u32`, inicializados a 0, com retorno 0,0 se algum for 0); o `ResolutionRetarget` é o único escritor — copia o racional do modo novo para os dois campos, recalcula a janela de latências como `(long)(fps × 5,0)`, redimensiona o vector da janela para esse tamanho e repõe soma e índice a zero, e refresca o fps inteiro do campo de modo; a divisão inteira do racional tem defeito 30 quando o quociente é 0; o aspecto do FaceTrack usa outro par de campos do descritor (`+0x18/+0x20`), nunca o racional do fps. Fonte: R49-Q3.md Q3-8 (item 1344, 90%).
- [ ] R49-Q3-9 — o nosso reconcile poda explicitamente os ids de nó sem construtor — se o conjunto desejado trouxer o id 21 (`PVSR`), o reconcile apaga a entrada do mapa (decrementa o tamanho, liberta a entrada de 0x2d0 B) em vez de lhe criar stage; o builder e o reconcile concordam: nenhum stage é criado para ids sem lookup no builder; registar o id 21 no enum como "pedido sem construtor, podado no reconcile". Fonte: R49-Q3.md Q3-9 (item 1345, 95%).

**Q4 — qualityMode = relight, 5 funções 0x21fxxx, compositor 0x136910 (R49-Q4.md):**

- [ ] R49-Q4-1 — Relight — modo de qualidade (booleano, defeito true): o Broadcast tem um parâmetro booleano "qualityMode" no efeito de vídeo relight (não é áudio nem a qualidade 21 do VSR), com defeito true no JS (getEffectDefaultValues, inputType "relight"); no caminho de ficheiro o JS copia-o verbatim para entry.relight só quando é booleano e o .node guarda-o numa struct nativa em +0x128, entregue via NVMXNCLT_SetObject. No nosso programa (CPU): expor um toggle "Qualidade do relight" (on/off, defeito ON) no painel do relight, ao lado de intensidade/força especular/ângulo; guardar o booleano no perfil; quando OFF, o relight usa o caminho barato (menos amostras / resolução interna menor do mapa de luz, sem mudar a interface); medir ms/frame nos dois estados nos 7 vídeos e registar a diferença; o efeito exacto do toggle dentro do motor Maxine é DESCONHECIDO (decisão interna da DLL NVVideoEffects.dll), por isso o nosso toggle documenta-se como "modo barato vs modo completo" e não como réplica exacta do custo dele. Fonte: R49-Q4 (Q4-1), app.asar main.9a096b52.js _0xe29aae + getEffectDefaultValues, .node parser 0x180005f3a0 struct+0x128. Fonte: R49-Q4.md Q4-1 (item 1346, 98%).
- [ ] R49-Q4-2 — File preview worker — conclusão-por-erro sob mutex, só se o quadro ainda for o corrente: o Broadcast tem 5 lambdas de erro do file preview worker ([MDFLIO], __LINE__ 279/283/287/293/297) que registam a mensagem ("ran out of memory" −21, "failed unexpectedly" 0xffffdc6b, "failed with an unknown exception" 0xffffdc6b, "allocation failed" −21, "could not start" 0xffffdc6d), libertam o COM (excepto "unknown exception") e, sob o mutex da fila (+0x138), só escrevem o erro (+0x1c0) e +0x194=1 se o quadro ainda for o corrente (+0x1a8); as 3 primeiras passam antes por um helper que zera +0x19c/+0x1a0, as 2 últimas (falha de alocação / arranque) não. No nosso programa (CPU): o worker de pré-visualização de ficheiro deve ter o mesmo contrato — erro registado com tag, COM/ponteiro libertado, e escrita do estado de erro SÓ sob mutex e SÓ se o quadro com erro ainda for o quadro corrente (evita escrever erro de um quadro já substituído); distinguir "falha de alocação/arranque" (sem estado prévio a zerar) de "falha a meio" (zera +0x19c/+0x1a0 antes). Fonte: R49-Q4 (Q4-2a), Core 0x21f770/880/990/cb0/db0, asm + Ghidra. Fonte: R49-Q4.md Q4-2 (item 1347, 100%).
- [ ] R49-Q4-3 — File preview worker — invocador das lambdas de erro (DESCONHECIDO no Broadcast): no Core não há nenhum call/jmp/lea para as 5 lambdas de erro [MDFLIO] nem ponteiros LE64 para elas; as RVAs só aparecem numa tabela ordenada de 1.642 RVAs em .rdata (índice de 0x21f770 = 1571) e na .pdata — a tabela não é a guarda CFG (GuardCFFunctionTable=0). Hipótese não provada: invocação via std::function/fila de tarefas. No nosso programa (CPU): NÃO copiar este padrão às cegas — o nosso worker de ficheiro deve ter o invocador de erro EXPLÍCITO e rastreável (chamada directa ou fila com registo do sítio que enfileirou), para que um erro de pré-visualização nunca fique sem chamador identificável; se um dia adoptarmos lambdas adiadas, guardar o sítio de construção junto da captura. Fonte: R49-Q4 (Q4-2b), Core 0x21f770/880/990/cb0/db0 + tabela RVA 0x18026f25c. Fonte: R49-Q4.md Q4-3 (item 1348, 100%).
- [ ] R49-Q4-4 — Compositor — inicialização preguiçosa dos 4 buffers de saída (BGRA w×h, preto opaco): o Broadcast inicializa o compositor/pós-processamento uma só vez (flag +0x1d0; se já inicializado ou com stream, retorna 0): cria o stream, aloca 4 imagens BGRA U8 chunky com a largura/altura do formato — saída composta GPU, saída composta CPU, saída de pós-processamento GPU e saída de pós-processamento CPU em memória pinned (para leitura rápida pela CPU) — e limpa a imagem composta GPU a preto opaco (0xFF000000 por pixel, pitch×altura dwords); qualquer falha de alocação regista "[ERR] [...]" e retorna 2, e só a falha do 4.º bloco desaloca o 3.º. No nosso programa (CPU): o compositor deve alocar os seus 4 buffers (composta, composta CPU, pós-processamento, pós-processamento CPU) UMA vez, de forma preguiçosa, no tamanho do quadro (w×h do formato activo), todos BGRA 8-bit; limpar a composta a preto opaco (0xFF000000) antes do primeiro uso; no nosso caso os 4 vivem em RAM (sem GPU), e o "pinned" traduz-se por um buffer alinhado/reutilizado sem realocação por quadro; falha de alocação regista e aborta a inicialização com código 2, sem desalocar os anteriores excepto o par GPU de pós-processamento. Fonte: R49-Q4 (Q4-3a), Core 0x136910, asm + Ghidra + NvCVImage API Guide (Alloc/Create). Fonte: R49-Q4.md Q4-4 (item 1349, 100%).
- [ ] R49-Q4-5 — Compositor — o inicializador recebe sempre uma CÓPIA do formato da sessão, nunca o original: no Broadcast os 3 sítios que chamam o inicializador do compositor (reconcile ×2 e retarget do compositor) copiam primeiro os 48 bytes do desc48 da sessão (sessão+0x188) para a pilha e passam o endereço da cópia; o inicializador só lê w/h da cópia (+0x8/+0xc) e nunca escreve nela. No nosso programa (CPU): a função que aloca os buffers do compositor deve receber uma cópia por valor do formato activo (largura/altura), nunca um ponteiro para o formato vivo da sessão — assim uma mudança de formato a meio da inicialização não corrompe as alocações; o reconcile e o retarget chamam-na com a cópia e com a condição "só se o formato ainda não foi aplicado". Fonte: R49-Q4 (Q4-3b), Core 0x136910, sítios 0x126525/0x127385/0x138891 (+0x122ae7 via F122 0x122460). Fonte: R49-Q4.md Q4-5 (item 1350, 100%).
- [ ] R49-Q4-6 — Formato da sessão — desc48 interno montado a partir do formato externo (marcadores 0 e 3, fps 30/1): no Broadcast o formato que chega de fora (w, h, fpsNumerador com defeito 30, fpsDenominador com defeito 1) é copiado para a sessão e remontado como desc48 interno de 48 bytes com dois dwords marcadores (0 e 3) à frente e o resto deslocado de 4 bytes (w em +0x08, h em +0x0c, fps em +0x10/+0x14); o aplicador do formato copia esse desc48 para um vector de elementos de 80 bytes, calcula fps (defeito 30), e cria uma imagem BGR U8 em CPU por elemento e uma imagem BGR U8 em GPU para a sessão (NvCVImage_Create, alinhamento 1). No nosso programa (CPU): manter DOIS formatos — o formato externo (o que a câmara/UI pede: w, h, fps 30/1 por defeito) e o formato interno da sessão (o externo + marcadores, com w/h/fps nas posições fixas); a montagem faz-se num só sítio (o aplicador de formato), que também reinicia a janela de latências e cria as imagens de trabalho BGR (em RAM, sem GPU); nunca deixar outro código escrever directamente no formato interno. Fonte: R49-Q4 (Q4-3c), Core F122 0x122460 + 0x121d30 + 0x131e40 + Create 0x11d600. Fonte: R49-Q4.md Q4-6 (item 1351, 90%).
- [ ] R49-Q4-7 — Dependências — nada de DLLs Maxine no nosso programa (CPU puro): o Broadcast não traz NvCVImage/NvVFX dentro do pacote — carrega em runtime NVVideoEffects.dll e NVCVImage.dll de %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\ (ou da env NV_VIDEO_EFFECTS_PATH) e nvcuda.dll para o CUDA driver API; as funções são resolvidas por nome (GetProcAddress) através de thunks de delay-load próprios. No nosso programa (CPU): NÃO depender de nenhuma DLL Maxine/NVIDIA — as operações equivalentes (alocar imagem BGRA, limpar a preto opaco, compor) fazem-se com as nossas próprias funções em RAM (alocação alinhada, memset por pixel); registar explicitamente que o nosso compositor não carrega DLLs externas em runtime, para o programa continuar a funcionar no PC do Tony sem nenhum runtime NVIDIA instalado. Fonte: R49-Q4 (Q4-3d), Core loaders 0x11c6c0/0x11cb30/0x1adda0 + tabela de nomes 0x180244890. Fonte: R49-Q4.md Q4-7 (item 1352, 100%).

**OLHOS — CheckMediaType, DecideBufferSize, CFG stub, Output Bridge, tabela de paths, hash = chave da config (R49-OLHOS.md):**

- [ ] R49-OL-1 — Negociação de formato DirectShow (CheckMediaType vs SetFormat): o pin de saída da câmara virtual valida o formato pedido em CheckMediaType (índice 8 da vtable CBaseOutputPin/CSourceStream): bloqueia a critical section do filtro, obtém o tipo corrente via GetMediaType(CMediaType*), compara AM_MEDIA_TYPE por igualdade e devolve E_FAIL (0x80004005) se não houver match, S_OK se houver. SetFormat é outro método (IAMStreamConfig, índice 3): recebe AM_MEDIA_TYPE*, valida, aplica via rotina interna que reconstrói o VIDEOINFOHEADER + CMediaType e compara w/h com o formato corrente. No nosso programa (CPU, <33 ms/frame): separar as duas coisas — (1) CheckMediaType: aceitar só o formato exacto que o nosso pipeline produz (mesmo subtype GUID, mesmo VIDEOINFOHEADER w/h/bpp/intervalo), rejeitar o resto com E_FAIL sem tocar no pipeline; (2) SetFormat: só aceitar quando parado (ou reconectar), reconstruir o VIDEOINFOHEADER (biSize=40, biWidth/biHeight do rect corrente, biBitCount da tabela de formatos, biSizeImage = ((bpp*w+31)>>3 & ~3) * |h|) e o CMediaType (majortype=MEDIATYPE_Video, subtype=GUID da tabela, formattype=FORMAT_VideoInfo, lSampleSize=biSizeImage, bFixedSizeSamples=(biSizeImage!=0)) antes de o expor como formato nº 0 em GetMediaType. Fonte: R49-OLHOS.md OL-1 (item 1353, 100%).
- [ ] R49-OL-2 — DecideBufferSize (alocador DirectShow): o pin decide o tamanho dos buffers em DecideBufferSize (CBaseOutputPin, virtual puro na base — o slot da base é o stub _purecall; só a derivada implementa): cBuffers=1, cbBuffer = tamanho do frame corrente (biSizeImage, vindo de *(this+0xb8)+0x44), e chama IMemAllocator::SetProperties; se SetProperties falhar, log "setting alloc prope failed"; se o alocador devolver cbBuffer menor que o pedido, log "allocator unsuitable" + E_FAIL. No nosso programa (CPU, <33 ms/frame): implementar DecideBufferSize com 1 buffer do tamanho exacto do frame (biSizeImage = stride 4-byte-aligned × |altura| × bpp/8), sem alocar por frame — reutilizar o mesmo buffer; rejeitar alocadores que devolvam menos que o pedido em vez de aceitar e corromper o frame; manter o custo desta decisão fora do caminho por-frame (só na conexão). Fonte: R49-OLHOS.md OL-2 (item 1354, 100%).
- [ ] R49-OL-3 — SetMediaType (guardar o tipo acordado): o pin guarda o media type acordado em SetMediaType (vtable índice 9, CBasePin, virtual): a implementação base copia o AM_MEDIA_TYPE para o membro CMediaType do stream (objecto+0xE0) via CMediaType::Set (deep copy); a derivada só acrescenta o lock da critical section do filtro à volta da chamada base. No nosso programa (CPU): guardar o tipo acordado numa cópia profunda (não guardar o ponteiro do chamador), sempre sob o mesmo lock que protege o formato corrente; o SetMediaType nunca aloca por frame nem toca no pipeline — só actualiza o estado que CheckMediaType/GetMediaType/DecideBufferSize lêem. Fonte: R49-OLHOS.md OL-3 (item 1355, 95%).
- [ ] R49-OL-4 — CMediaType::Set (cópia profunda do formato): guardar um media type é sempre deep copy — libertar o pbFormat antigo (CoTaskMemFree) e o pUnk antigo (Release), copiar os 0x58 B do cabeçalho AM_MEDIA_TYPE, alocar novo pbFormat (CoTaskMemAlloc; NULL → E_OUTOFMEMORY), memcpy do format block, AddRef do pUnk novo; this==pmt → S_OK imediato. No nosso programa (CPU): nunca guardar ponteiros de AM_MEDIA_TYPE alheios — copiar sempre; o pbFormat (VIDEOINFOHEADER, 88 B) vive junto ao CMediaType e é realocado só quando o tamanho muda (se o tamanho pedido for igual ao actual, devolver o buffer existente sem realocar); medir esta cópia fora do caminho por-frame (só em SetFormat/CheckMediaType). Fonte: R49-OLHOS.md OL-4 (item 1356, 95%).
- [ ] R49-OL-5 — Aplicador de formato (reconstruir VIDEOINFOHEADER + CMediaType): quando o formato muda (SetFormat), reconstruir tudo a partir do estado corrente num só sítio: VIDEOINFOHEADER de 88 B com rcSource/rcTarget a zeros, AvgTimePerFrame = intervalo corrente (100 ns; 333333 = 30 fps), BITMAPINFOHEADER com biSize=40, biWidth/biHeight do rect de crop corrente, biBitCount da entrada da tabela de formatos (WORD baixa do DWORD a +0x10 da entrada de 20 B), biPlanes=1, biSizeImage = ((bpp*w+31)>>3 & ~3) * |h|; CMediaType com majortype=MEDIATYPE_Video (73646976-0000-0010-8000-00aa00389b71), subtype=GUID da entrada da tabela (16 B), formattype=FORMAT_VideoInfo (05589f80-c356-11ce-bf01-00aa0055595a), lSampleSize=biSizeImage, bFixedSizeSamples=(biSizeImage!=0), bTemporalCompression=0. No nosso programa (CPU, <33 ms/frame): centralizar esta reconstrução numa única função "apply_format" chamada só em SetFormat (nunca por frame); a tabela de formatos é {GUID subtype, DWORD biBitCount} por entrada de 20 B; o rect de crop e o intervalo vivem no estado do stream, não na tabela. Fonte: R49-OLHOS.md OL-5 (item 1357, 100%).
- [ ] R49-OL-6 — Alocador do format buffer + tamanho DIB: o buffer do VIDEOINFOHEADER (88 B) é gerido por um alocador "só realoca se o tamanho mudar" (se size actual == pedido, devolver o existente; senão CoTaskMemAlloc novo, CoTaskMemFree do antigo; NULL → devolver o antigo se for maior, senão NULL); o tamanho da imagem é biSizeImage = ((bpp*largura+31)>>3 & ~3) * |altura| (stride alinhado a DWORD, sinal negativo se a altura for negativa = imagem bottom-up). No nosso programa (CPU): reutilizar o buffer do formato entre SetFormats com o mesmo tamanho; calcular o stride uma vez por formato (nunca por frame); tratar altura negativa (bottom-up) invertendo o sinal do tamanho, sem copiar o frame. Fonte: R49-OLHOS.md OL-6 (item 1358, 100%).
- [ ] R49-OL-7 — Control Flow Guard não é sincronização: o endereço 0x1802162d0 do Core não é um primitivo de espera — é o stub no-op (jmp *%rax) do __guard_dispatch_icall do Control Flow Guard (o loader preenche o ponteiro GuardCFDispatchFunctionPointer no load-config; como GuardCFFunctionTable=0 e as DllCharacteristics não têm GUARD_CF, o CFG não está activo para esta imagem e o stub fica como no-op). Todas as chamadas indirectas passam por ele por instrumentação do compilador, não por lógica do programa. No nosso programa (CPU): não confundir stubs de mitigação do compilador (CFG, guard checks) com primitivos de sincronização — ao inspeccionar um binário, resolver sempre o load-config (GuardCFCheck/GuardCFDispatch/GuardFlags) antes de atribuir significado a um thunk de 2 bytes; a sincronização real aqui é outra (spinlock interprocess com backoff, ver entrada do Output Bridge). Fonte: R49-OLHOS.md OL-7 (item 1359, 100%).
- [ ] R49-OL-8 — Notificação inter-processo por slot (código 1 vs código 2): o bloco SHM entre o Core e a câmara virtual tem um slot de notificação (bloco+0x8) com dois códigos — 1 = evento para UM watcher (consome-o o primeiro watcher que o vir) e 2 = broadcast "a lista mudou" (só o ÚLTIMO watcher o consome, para todos o verem); a vcam só produz o código 2 (via 0x17960, com backoff e cmpxchg quando o slot está ocupado); o produtor do código 1 não existe no Core nem na vcam (busca exaustiva: zero escritores de 1 no slot) — ou vive noutro processo (a aplicação) ou é vestigial. No nosso programa (CPU): desenhar a notificação entre processos com a mesma distinção — evento dirigido (um consumidor trata) vs broadcast (todos os consumidores têm de ver a mudança de lista) — e documentar QUEM produz cada código no mesmo sítio onde se documenta quem o consome; nunca deixar um código sem produtor identificado (se um código só existe no consumidor, marcá-lo como vestigial e não o usar). Fonte: R49-OLHOS.md OL-8 (item 1360, 100%).
- [ ] R49-OL-9 — Output Bridge inter-processo (Boost.Interprocess): o Core expõe a câmara virtual por um bloco SHM de 0x818 B com dois mutexes inter-processo (A em +0x0, B em +0x4 — spinlock com backoff: spin, yield, Sleep(1) com deadline QPC), um slot de notificação (+0x8: 0= nada, 1= evento para um watcher, 2= broadcast "lista mudou"), um contador de watchers (+0xc) e duas listas de PIDs (máx 256 cada): "DLL loaded" (contador +0x10, lista +0x14) e "streaming active" (contador +0x414, lista +0x418), com espelhos locais no objecto e diff por ciclo (eventos 1–6: PID entrou/saiu de cada lista, primeiro/último consumidor; callback registado pelo app, NULL → 0xfffff05f). Um thread "App Tracker" consome as notificações e reconcilia as listas; outro thread "VDC Monitor" vigia se há consumo de vídeo. No nosso programa (CPU, <33 ms/frame): se precisarmos de expor o nosso feed a outro processo (OBS Virtual Camera), usar o mesmo desenho — um bloco SHM pequeno com 2 mutexes + slot de notificação + listas de PIDs com cap — e NUNCA bloquear o caminho por-frame à espera de um watcher: o tracker corre num thread próprio com spin-wait + Sleep(1), e o produtor só escreve o slot com cmpxchg quando está a 0 (sem libertar o mutex B no handoff — ver entrada do notificador 0x17960). Fonte: R49-OLHOS.md OL-9 (item 1361, 100%).
- [ ] R49-OL-10 — Watchdog "há alguém a consumir o vídeo?" (VDC Monitor): o Core tem um thread watchdog com 3 estados (1= à espera de consumo, 2= consumo após inactividade curta, 3= consumo activo) que espera numa condition variable com deadlines (limiares em obj+0x18a8/0x18a8..0x18ac ×1000) e distingue "consumido", "não consumido há muito tempo" e "sink activo mas sem dados produzidos há pouco — tentar recomeçar o streaming"; usa uma janela de 300 eventos para só logar a primeira transição e timestamps "nunca" (0x7ffffffffffffffe) até ao primeiro frame. No nosso programa (CPU): ter um watchdog equivalente fora do caminho por-frame — um thread que espera com timeout (nunca busy-wait) e só muda de estado (parar/retomar o streaming, avisar o utilizador) quando o consumo pára por mais que o limiar; distinguir "ninguém a consumir" de "a consumir mas sem dados novos" (o segundo caso é o nosso: o pipeline produz, mas o consumidor não lê — aí recomeça-se o streaming em vez de se parar). Fonte: R49-OLHOS.md OL-10 (item 1362, 95%).
- [ ] R49-OL-11 — Tabela de paths de instalação (15×260 B, slot 0 = override): o Core guarda os paths de instalação numa tabela global de 15 slots de 260 B (ANSI, NUL-terminated) com cabeçalho de 8 B {0, −1}; o slot 0 é o path base — cada loader de DLL (NVCVImage.dll, NVVideoEffects.dll, nvARPose.dll, nppidei64_12.dll com fallback _11, nppig64_12.dll) lê o slot 0 e, se estiver vazio, usa a variável de ambiente (NV_VIDEO_EFFECTS_PATH / NV_AR_SDK_PATH, com o valor especial "USE_APP_PATH") ou o default %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\ (ou NVIDIA AR SDK\), faz SetDllDirectoryW, guarda o path num global de 0x104 WCHARs e carrega a DLL por PathAppendW + LoadLibrary; os slots 1–14 nunca são lidos individualmente — só copiados em bloco (0xF3C) para o objecto do grafo no reconcile. No nosso programa (CPU): não inventar uma "tabela de modelos" — o que o original tem é uma tabela de PATHS; replicar o mecanismo de localização: (1) um slot de override (variável de ambiente ou configuração) para o directório dos modelos/DLLs; (2) default sensato quando vazio; (3) SetDllDirectoryW (ou equivalente) antes de carregar; (4) um global com o path resolvido para os logs de erro ("An error occured while loading X dll. Error = … Path = …"); (5) os restantes slots ficam reservados e a zeros — não lhes atribuir semântica sem prova. Fonte: R49-OLHOS.md OL-11 (item 1363, 100%).
- [ ] R49-OL-12 — Snapshot da tabela de paths no grafo + categorias de modelos (Face Gaze Warp): no reconcile do grafo, a tabela de paths é copiada em bloco (0xF3C = 15×260 B) para dentro do objecto do grafo (offset +0x129) com uma flag "snapshot presente" em +0x128, mas só quando um flag do objecto (+0x1c8) está posto — o grafo trabalha sobre o snapshot, não sobre a tabela global; o objecto de sessão nasce com a sua cópia a zeros (ctor) e constrói as strings das categorias de modelos: "Green Screen Models" (nvbcast_vfx_gs), "Face Detection Models" (nvbcast_ar_fd), "Low Light Webcam Denoise Models" (nvbcast_vfx_lld), "Face Gaze Warp Models" (nvbcast_ar_gw — o efeito de olhar), "Studio lighting models" (nvbcast_vfx_rl). No nosso programa (CPU): copiar o mesmo desenho — (1) o grafo/effect-pipeline recebe um snapshot imutável da configuração (paths + categorias) no momento do reconcile, com flag de validade, em vez de ler um global mutável por frame; (2) as categorias de modelos são strings fixas ("Face Gaze Warp Models" para o nosso efeito); (3) a cópia em bloco é feita uma vez por reconcile (custo fora do caminho por-frame); (4) o nosso efeito de olhar chama-se internamente "gaze warp" como o deles, mas a implementação é nossa (redesenhar, não mover píxel — Path A "iris transplant" primeiro). Fonte: R49-OLHOS.md OL-12 (item 1364, 95%).
- [ ] R49-OL-13 — Hash fixo 8257aa14… (chave esperada, não hash por-modelo): o Core tem SEIS cópias estáticas idênticas de uma constante de 64 hex chars (formato SHA-256, "8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd"), cada uma um std::string (heap 0x50 B, size 64, capacidade 79) construído no arranque e libertado na saída; a 4ª cópia é usada pelo plugin de áudio (NvAFXPLUGIN_GetNextBestEndpoint) como agulha de busca nos nomes dos audio endpoints, e a 6ª é passada como valor esperado a um helper de verificação (com validação de dígitos hex); as outras não têm leitores no Core. Não é um hash calculado por modelo — é uma chave fixa. No nosso programa (CPU): se precisarmos de um identificador fixo (ex.: para validar um modelo/endpoint), usar uma constante explícita com um nome que diga o que é (ex.: kExpectedModelHash) e UM só exemplar — não seis cópias idênticas espalhadas; documentar no mesmo sítio quem a lê e para quê (aqui: matching de endpoints de áudio + verificação), e nunca deixar uma constante sem um leitor documentado. Fonte: R49-OLHOS.md OL-13 (item 1365, 100%).
- [ ] R49-OL-14 — Gate "frame válido" (header+0x18c4): no caminho de entrega de frames, antes de copiar o frame da memória partilhada, o consumidor verifica header+0x18c4 == 1 — só com o gate a 1 é que chama CopyFromSharedSurface; qualquer outro valor salta a cópia (e o frame anterior mantém-se). No nosso programa (CPU, <33 ms/frame): ter um gate explícito "frame válido" no header/frame partilhado (um inteiro, não um bool implícito) e verificá-lo ANTES de qualquer cópia — nunca copiar um slot cujo gate não esteja a 1; o produtor põe o gate a 1 só depois de o frame estar completo e o seqlock fechado, e o consumidor nunca escreve no gate (só o lê). Fonte: R49-OLHOS.md OL-14 (item 1366, 85%).
- [ ] R49-OL-15 — Par de frame-rate no header (header+0x30/+0x34): a seguir a largura/altura/bpp, o header traz dois inteiros (f4 em +0x30, f5 em +0x34) que o refresh converte para string e junta na linha "Querying stream output successful. Params: " com separadores 'x', '@', '/' — uma descrição "LARGURAxALTURA@A/B", ou seja o par de frame-rate (numerador/denominador, ex.: 30/1) do formato corrente; o mesmo par aparece nos dwords +8/+0xc de cada entrada de 24 B da lista de resoluções suportadas. No nosso programa (CPU): guardar a frame-rate SEMPRE como fracção (numerador/denominador, dois inteiros) e não como float — é o formato do DirectShow (Min/MaxFrameInterval) e evita erros de arredondamento ao converter para o intervalo em 100 ns (intervalo = denominador*10_000_000/numerador); logar o formato corrente como "LARGURAxALTURA@num/den" numa só linha quando o formato é (re)negociado. Fonte: R49-OLHOS.md OL-15 (item 1367, 70%).
- [ ] R49-OL-16 — Lista de resoluções suportadas (24 B por entrada) + snapshot do header: a lista de resoluções que o produtor anuncia tem entradas de 24 B — 4 dwords visíveis ("LARGURAxALTURA @ CxD") e 8 B finais opacos (nunca lidos nem logados pelo consumidor); o buffer leva 256 entradas (0x1800 B) e é zerado antes de cada leitura do header; se a contagem for 0, loga-se "Resolution list is null or count is zero."; no Init, o header inteiro (0x18d8 = 6.360 B) é copiado para um snapshot no singleton (+0x88), condicionado a uma verificação do tamanho. No nosso programa (CPU): anunciar as resoluções suportadas como entradas de tamanho fixo com os campos documentados e os restantes a zeros (nunca lixo); zerar o buffer da lista antes de cada refresh; guardar um snapshot do header no arranque e verificar o tamanho antes de copiar (se o tamanho não for o esperado, abortar em vez de copiar a mais); nunca ler para além do tamanho declarado do header — a cauda para além de 0x18d8 é território por mapear, não dados. Fonte: R49-OLHOS.md OL-16 (item 1368, 80%).
- [ ] R49-OL-17 — Leitor do header SHM (0x161f0): o consumidor lê o header da memória partilhada com um leitor dedicado que devolve largura (+0x24), altura (+0x28), bpp (+0x2c), dois inteiros de formato (+0x30/+0x34, o par de frame-rate), o array de até 256 resoluções suportadas (+0x38, 24 B cada), o nº de entradas (+0x1838), o índice do frame corrente (+0x18c0) e os contadores seqlock (+0x18c8/+0x18cc/+0x18d0), com a sentinela 0xffdeadff a validar o header; o buffer de entradas é zerado (0x1800 B) antes de cada leitura e a contagem é guardada no estado do stream (+0x19f8). No nosso programa (CPU): ter UM leitor de header com esta assinatura (largura, altura, bpp, frame-rate num/den, lista de resoluções, índice do frame, seqlock) e UMA sentinela de validade; zerar o buffer de destino antes de ler; guardar a contagem lida no estado do stream e usá-la como limite de todos os loops sobre a lista (nunca iterar para além da contagem devolvida). Fonte: R49-OLHOS.md OL-17 (item 1369, 100%).

**GRAFO — FrameConfig, NAPI, setter, tipo→objId (R49-GRAFO.md):**

- [ ] R49-GR-1 — Dois caminhos de aplicação (SetUint32 vs SetObject): no nosso programa, separar os efeitos "bool" (ligar/desligar, sem payload — eyeContact, backgroundblur, backgroundremove, videoDenoise, micNoiseRemoval, micEchoCancellation, speakerNoiseRemoval, speakerEchoCancellation) dos efeitos "struct" (com payload validado por tamanho — bgReplacement 64 B, AutoFocus 12 B, vignette 12 B, virtualDeskLight 88 B, studioVoice 8 B, VSR 60 B, VFG 12 B). Um efeito bool nunca deve passar pelo caminho de struct (o Broadcast rejeita-o com −40 no export e −2 no setter), e um efeito struct nunca deve passar pelo caminho bool. Implementar os dois dispatchers separados, com a mesma tabela de validação de tamanhos do export 0x9ab0 (8→3, 28→validador, 36→0x50, 47→12, 65→validador, 66→validador, 74→0x70, 59→0x10, 77→0). Fonte: R49-GRAFO.md §8 (item 1386, 100%).
- [ ] R49-GR-2 — Registo de efeito (malloc 0x48): no nosso programa, cada pedido de efeito deve ser um registo {tipo, máscara, nome, objId, payload, resultado=−3} drenado por uma fila única (o "apply modo 4"), com o resultado escrito de volta em cada registo (−3 = pendente, −1 = cancelado, 0 = OK, negativo = erro). O dreno bifurca por tipo: tipo 1 (bool) vai pelo caminho SetUint32; os restantes pelo caminho SetObject com o tamanho fixo por tipo (12 default, 64 tipo 3, 88 tipos 4/7, 40 tipo 5, 3 tipo 6, 8 tipos 10/11, 60 tipo 12). Fonte: R49-GRAFO.md §8 (item 1385, 100%).
- [ ] R49-GR-3 — Tabela de efeitos (15 entradas): no nosso programa, manter uma tabela estática de efeitos com {máscara (1 bit por efeito), objId, nome JS, tipo de registo (1…13), categoria (1=vídeo, 2=mic, 3=speaker)} — os 15 efeitos do Broadcast: backgroundblur 56/T1/0x4, bgReplacement 28/T3/0x8, backgroundremove 52/T1/0x200, AutoFocus 29/T2/0x40, videoDenoise 46/T1/0x100, videoSuperResolution 65/T12/0x1000, videoFrameGeneration 66/T13/0x2000, eyeContact 8/T1/0x2, vignette 47/T8/0x80, microphoneNoiseRemoval 4/T2/0x4000, microphoneEchoCancellation 5/T2/0x8000, speakerNoiseRemoval 6/T2/0x20000, speakerEchoCancellation 34/T2/0x40000, virtualDeskLight 51/T7/0x20, studioVoice 45/T11/0x10000. A máscara OR dos efeitos activos (função 0x51590) deve ser calculada a partir desta tabela e guardada no pedido. Fonte: R49-GRAFO.md §8 (item 1382, 100%).
- [ ] R49-GR-4 — Payloads por tipo: no nosso programa, usar os mesmos formatos de payload do Broadcast para os efeitos que partilhamos: T1 = 1 byte (enabled); T2 = 12 B (enabled + strength float + defaultStrength float); T8 = 12 B (enabled + strength + facetracking); T12 = 60 B (enabled + input_resolution {w,h,fpsNum,fpsDen,isVsr} + output_resolution {w,h,fpsNum,fpsDen,isVsr} + mode int (default 21) + strength float (default 0.5f)); T13 = 12 B (enabled + modelType). Os tipos 4/5/6/9/10 (translate, perf) não têm efeito na tabela do Broadcast — não os implementar; se um dia aparecerem, o switch do produtor já define o formato (T4 88 B, T5 40 B, T6 3 B, T9 12 B, T10 8 B). Fonte: R49-GRAFO.md §8 (item 1384, 100%).
- [ ] R49-GR-5 — Eye contact sem "actualizar em quente": no nosso programa, quando o eyeContact já está ligado e chega um pedido para o ligar com novos parâmetros, NÃO actualizar os parâmetros em quente — desligar o efeito e religá-lo (o Broadcast faz exactamente isto: log "Effect is already enabled | Considering request to update effect params | Turning off effect." + desligar via enableEyecontact(0) + ligar via enableEyecontact(enabled, lookaway)). O custo é um reload do efeito; o ganho é nunca ter estado intermédio. Fonte: R49-GRAFO.md §8 (item 1378, 100%).
- [ ] R49-GR-6 — Incompatibilidade bgReplacement vs eyeContact/bgBlur: no nosso programa, quando o bgReplacement (substituição de fundo por avatar) está activo, recusar ligar o eyeContact e o backgroundblur com erro −901 (o Broadcast fá-lo com a flag +0x2f6b). A regra é: bgReplacement exclui eyeContact e backgroundblur. Mostrar o erro na UI em vez de falhar em silêncio. Fonte: R49-GRAFO.md §8 (item 1379, 100%).
- [ ] R49-GR-7 — FrameConfig (0x90 B): no nosso programa, o struct de configuração de frame deve ter: [0] flag fonte (0=FG/câmara, 1=BG), [1] largura nativa, [2] altura nativa, [3] fps numerador, [4] fps denominador, [5] largura de saída, [6] altura de saída, [7] = 21, [8] = 0.5f, [9] mapa (vazio, 16 slots, mask 7 — vestigial, não usar), [10] dword = −1 (sentinela), [11] 2 bytes 0, [12] 2 qwords de callback (0), [13] 2 qwords extra (0, só copiadas pelo copy-assign). Três cópias: FG, BG e por processador. A cópia por valor deve recriar o mapa vazio (não copiar elementos) — só a cópia profunda preserva o mapa, e o mapa está sempre vazio na prática. Fonte: R49-GRAFO.md §8 (item 1370, 100%).
- [ ] R49-GR-8 — Preenchimento do FrameConfig (função 0x33830): no nosso programa, o FrameConfig deve ser construído fresco a cada reconfiguração a partir da sessão: largura/altura nativas da câmara (fallback para as capacidades da câmara se forem 0), fps numerador/denominador (fallback para as capacidades, denominador 1 se tudo for 0), largura/altura de saída seleccionadas, 21 e 0.5f fixos. A escolha da resolução nativa deve casar por aspecto (multiplicação cruzada, sem divisão) E por fps numerador/denominador exactos, com fallback se nenhum modo casar. Fonte: R49-GRAFO.md §8 (item 1372, 100%).
- [ ] R49-GR-9 — Batch (objId 59): no nosso programa, o apply em lote deve ser um array de elementos {máscara:8, objId:4, payload:8} aplicado ao grafo de uma só vez, seguido da sincronização das flags de estado da sessão a partir das máscaras (máscara 0x2→eyeContact, 0x4→bgBlur+strength, 0x8→bgReplacement, 0x20→VKL, 0x40→AutoFocus+strength (1.0f se ≤0), 0x80→vignette+strength+facetracking, 0x100→denoise+strength (1.0f se ligado, 0 se desligado), 0x200→bgRemove, 0x1000→VSR+geometrias, 0x8000→micEC). As máscaras 0x4000/0x2000/0x10000/0x20000/0x40000 aplicam-se ao grafo mas não sincronizam flag no batch. A máscara 0x10 é um vestígio sem efeito — não a usar. Fonte: R49-GRAFO.md §8 (item 1381, 100%).
- [ ] R49-GR-10 — Telemetria por efeito: no nosso programa, emitir um evento de telemetria por efeito aplicado, com os mesmos nomes do Broadcast: "CamEyecontact" (com "lookaway: "), "CamBkgblur", "CamBkgremoval", "CamDenoise", "CamVignette". Os eventos servem para medir quantas vezes cada efeito foi aplicado e com que parâmetros. Fonte: R49-GRAFO.md §8 (item 1389, 100%).
- [ ] R49-GR-11 — Códigos de erro: no nosso programa, usar os mesmos códigos de erro do Broadcast no caminho de aplicação: −2 = sem handler / objId sem caso, −3 = não inicializado, −40 = objId desconhecido, −41 = ponteiro nulo / tamanho inválido, −42 = tamanho de payload errado, −901 = conflito bgReplacement, −5003 = valor inválido (objId 26), −9005 = erro do 0x31770 (objId 38), −10004 = config de pré-visualização inválida, −10015 = erro do objId 58. Fonte: R49-GRAFO.md §8 (item 1380, 100%).
- [ ] R49-GR-12 — Métodos NAPI extra (telemetria/EULA/dump): no nosso programa, se um dia houver uma API JS, os métodos de telemetria e de estado devem ser separados dos métodos de efeito: SendMcpEvent, SendStreamDeckEvent, SetTelemetryConsent, IsEULAAccepted, setEULAAccepted, StartAudioDump, StopAudioDump, CheckGatewayAccess (os 8 do Broadcast) — todos registados nos exports, nenhum noutro objecto. O Start/Stop Audio dump escreve os caminhos dos ficheiros no payload (offset +8…+0x68) e devolve 0 ou −2. Fonte: R49-GRAFO.md §8 (item 1374, 100%).

**OTA — 0xffffe2b1, ciclo App, this+0x2c, CNVAppPhase, 19/46 (R49-OTA.md):**

- [ ] R49-OT-1 — [R49-OTA] Códigos de erro internos do motor: o nosso programa deve ter uma tabela de códigos de erro com NOMES e GLOSAS iguais às do `NvCV_Status` público da NVIDIA (SUCCESS, GENERAL, UNIMPLEMENTED, MEMORY, EFFECT, SELECTOR, BUFFER, PARAMETER, MISMATCH, PIXELFORMAT, MODEL, LIBRARY, INITIALIZATION, FILE, FEATURENOTFOUND, MISSINGINPUT, RESOLUTION, UNSUPPORTEDGPU, WRONGGPU, UNSUPPORTEDDRIVER, MODELDEPENDENCIES, PARSE, MODELSUBSTITUTION, READ, WRITE, PARAMREADONLY, TRT_ENQUEUE, TRT_BINDINGS, TRT_CONTEXT, TRT_INFER, TRT_ENGINE, NPP, CONFIG, TOOSMALL, TOOBIG, WRONGSIZE, OBJECTNOTFOUND, SINGULAR, NOTHINGRENDERED, OPENGL, DIRECT3D, CUDA_*), com a glosa de cada um (ex.: SELECTOR = "The specified selector is not valid for this effect filter.", MODEL = "An error occurred while the TRT model was being loaded.", FEATURENOTFOUND = "The requested feature was not found.", UNSUPPORTEDGPU = "The GPU is not supported.", WRONGGPU = "The current GPU is not the one selected."), e um código genérico de apanha-tudo para estados internos desconhecidos (o Broadcast usa `0xffffe2b1` como apanha-tudo; o nome exacto dele continua DESCONHECIDO — candidato SELECTOR ~55–60%). Nunca inventar valores numéricos: os valores do enum público não são publicados pela NVIDIA. Fonte: R49-OTA.md OT-1 (item 1392, 60%).
- [ ] R49-OT-2 — [R49-OTA] Ciclo de topo das fases: o nosso programa deve ter UM executor polimórfico de fases — uma função que percorre a lista de fases, obtém a fase corrente de um enumerador, chama o método de invocação (slot equivalente ao InvokePhase) sobre o objecto da fase SEM distinguir o tipo da fase (o despacho é pela vtable: cada tipo de fase — ambiente, standard, app — tem o seu InvokePhase), e a seguir actualiza o progresso (ProgressIndex devolvido pela fase → delta de progresso → actualização do marcador). Antes da invocação, um percorredor separado inspecciona cada fase (lê o seu tipo/estado por getters e, no caso das fases de aplicação, obtém a interface própria da fase para ler os seus campos de apresentação). Nunca um ciclo separado por tipo de fase. Fonte: R49-OTA.md OT-2 (item 1393, 90%).
- [ ] R49-OT-3 — [R49-OTA] Política de erro por fase (onError): o nosso programa deve ter, por fase/operação, uma política de erro com 3 valores — 0 = failInstall (valor por omissão; a instalação falha), 1 = fail (a fase falha), 2 = ignore (ignora o erro e continua) — aplicada pela regra: ABORT se (política == 1) OU (política == 0 E onError == 1); nos outros casos ignora e continua; o abort lança o código de erro que falhou. O valor por omissão é 0. A política é configurável por atributo (equivalente ao atributo XML `onError` com os valores "failInstall"/"fail"/"ignore") e propaga-se da fase exterior para as fases interiores. A decisão fail/ignore vive no próprio InvokePhase da fase. Fonte: R49-OTA.md OT-3 (item 1394, 100%).
- [ ] R49-OT-4 — [R49-OTA] Propriedades da fase de aplicação: a fase de aplicação do nosso programa deve ter (a) um campo de flags em bitmask com os bits nowait = 1 (não esperar que a aplicação termine), disassociate = 2 e noelevate = 4, com erro para qualquer flag desconhecida; (b) um campo de modo de espera com valor por omissão 3 = "não definido" (a serialização recusa 3) e valores válidos 0/1/2, cujo bit 0 decide se se espera pela aplicação; (c) os campos de texto de instalação/desinstalação, comentário, política onError e os restantes campos serializáveis (8 campos no total), incluindo um campo obrigatório não-nulo; (d) sub-elementos de texto de instalação e desinstalação expostos como propriedades. Os nomes exactos das propriedades na interface original continuam DESCONHECIDOS (só os offsets e as funções estão mapeados). Fonte: R49-OTA.md OT-4 (item 1395, 80%).
- [ ] R49-OT-5 — [R49-OTA] Inicialização básica do motor: a inicialização do nosso programa deve distinguir e registar estes estados — 0 = sucesso ("Basic initialization completed successfully"), 1 = já inicializado (não voltar a inicializar; "Basic initialization already completed - skipping"), 2 = falha de criação da stream de trabalho ("Basic initialization failed: Failed to create CUDA stream"), 46 = nenhuma GPU compatível encontrada (device id < 0; "No Nvidia RTX GPU found in active mode. Device ID: ") — e mapear cada estado interno para um código de erro público da tabela de erros (46 → código de FEATURENOTFOUND; o estado interno 19, de origem ainda desconhecida, mapeia para o código seguinte da tabela). A inicialização deve ser idempotente (a segunda chamada devolve "já inicializado" sem refazer o trabalho) e a falha de criação do contexto de alta prioridade deve só ser registada, sem abortar a inicialização. Fonte: R49-OTA.md OT-5 (item 1396, 100%).

**PERGUNTAS — descodificador da config (R49-PERGUNTAS.md):**

- [ ] R49-PQ-1 — Dump de A/V desligado por defeito, pasta vazia — o av_stream_dump_config deles é {"enabled": false, "dump_directory": ""} (global_config.json descodificado na R49: a cifra é SUB nos bytes pares / XOR nos ímpares com chave de 64 chars; o dump só cria a pasta %ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\dumps\ quando enabled é verdadeiro E dump_directory não está vazio). O av_stats_dump_config irmão tem os mesmos valores ({"enabled": false, "dump_directory": ""}); a opção de UI enable_audio_dump_option é true (a opção existe, o dump nasce desligado). No nosso programa: dump de frames/áudio desligado por defeito e pasta de dumps vazia até o utilizador a definir; o formato de ficheiro de config deles é START_EFFECT / <ficheiro>.json / <JSON numa linha> / END_EFFECT por secção. Fonte: R49-PERGUNTAS.md PQ-1b-5 (item 1397, 100%).

**RING — validador [MDFLIO], listas locais, triple-buffer, CRC-32, locks M4, SetFormat/GetFormat (R49-RING.md):**

- [ ] R49-RI-1 — Validar ficheiro de origem antes de usar, como o validador [MDFLIO] do Broadcast (Core 0xc1a10): aceitar só extensões {.mp4, .m4a, .mp3, .wav}; exigir pelo menos um stream de vídeo ou de áudio; rejeitar codec de vídeo não suportado; rejeitar bit depth de vídeo > 8; rejeitar resolução abaixo de 360p (max(w,h) < 360) ou acima de 4096 por eixo (min(w,h) > 4096) ou com largura/altura ímpar; rejeitar codec de áudio não suportado. Acumular TODAS as razões de falha (até 6, sem duplicados) e reportá-las juntas no fim ("ficheiro não suportado devido a N razões") em vez de parar na primeira falha; devolver erro distinto para caminho vazio e para extensão fora do conjunto. (Fonte: R49-RING RG-1; Broadcast Core 0xc1a10, 95%.) Fonte: R49-RING.md RG-1 (item 1400, 95%).
- [ ] R49-RI-2 — Manter snapshots locais das listas de consumidores (DLL-loaded e streaming-active), como o tracker do produtor do Broadcast (Core 0x212dc0): copiar a lista partilhada para um array local de 256 PIDs (0x400 bytes) com a respectiva contagem, em cada ciclo do monitor; fazer diff entre o snapshot antigo e o novo e registar cada PID que entra ou sai (com resolução PID→nome do processo); clampar qualquer contagem > 256 a 256 com registo de "count overloaded". Lista A = consumidores com streaming activo; lista B = DLLs carregadas. (Fonte: R49-RING RG-2; Broadcast Core 0x212dc0, 95%.) Fonte: R49-RING.md RG-2 (item 1401, 95%).
- [ ] R49-RI-3 — Anel de quadros com 3 slots (triple-buffer) por omissão, como o produtor do Broadcast (Core 0x20f160: produtor+0x31f8 = 3): o cursor de escrita é round-robin — cursor = (cursor + 1) mod 3, offset do slot = cursor × bytes/quadro; o nº de slots é lido em cada publicação para calcular o tamanho do anel (slots × bytes/quadro) e é publicado no cabeçalho partilhado (M2+0x1848). Não usar 15 slots nem a tabela de potências-de-dois de 0x1f0a0 — essa tabela pertence a outro objecto, não ao produtor. (Fonte: R49-RING RG-3; Broadcast Core 0x20f160/0x211200/0x212dc0, 95%.) Fonte: R49-RING.md RG-3 (item 1402, 95%).
- [ ] R49-RI-4 — Integridade do cabeçalho partilhado com CRC-32/ISO-HDLC (zlib crc32: init 0xFFFFFFFF, xorout 0xFFFFFFFF, polinómio 0x04C11DB7), como o checksum M2 do Broadcast (Core 0x214500): calcular o CRC sobre o corpo montado do cabeçalho (0x1898 bytes a partir de produtor+0x18e0), guardar ~CRC32 no campo de checksum (M2+0x10) e republicar o cabeçalho depois de cada actualização (3 sítios: publicação, inicialização com sentinela 0xffdeadff, e tracker). Não copiar o "loop de bitmask" que precede cada chamada — rastreado iteração a iteração, é um no-op (a máscara fica sempre 0xFFFFFFFF). Correcção: a função de checksum é o Core 0x214500, não a vcam 0x14500. (Fonte: R49-RING RG-4; Broadcast Core 0x214500, 100%.) Fonte: R49-RING.md RG-4 (item 1403, 100%).
- [ ] R49-RI-5 — Mutex inter-processo com timeout de 1 segundo e guarda RAII, como os helpers M4 do Broadcast (vcam 0x15110/0x15480/0x14ec0): lock por spin com lock cmpxchg (0→1) e backoff progressivo (pause, depois SwitchToThread, depois Sleep); deadline = tempo actual (FILETIME→µs desde a época Unix) + 1 000 000 µs; em timeout, registar "Interprocess mutex timeout when locking. Possible deadlock: owner died without unlocking?" e abortar a operação (a NVIDIA lança excepção — no nosso caso, devolver erro e não ficar com a guarda); unlock só se a guarda marcou adquirido, com lock cmpxchg (1→0). Dois mutexes por canal partilhado: A (mutex+0x0) para mutação das listas, B (mutex+0x4) para notificação, com slot de notificação (+0x8: 0=vazio, 2=lista mudou) e contador de watchers (+0xc); o monitor limpa locks obsoletos (A==1 sem dono) e consome o código 2 só no último watcher. (Fonte: R49-RING RG-5; Broadcast vcam 0x15110/0x15480 + OLHOS OL-16, 95%.) Fonte: R49-RING.md RG-5 (item 1404, 95%).
- [ ] R49-RI-6 — O pin da nossa câmara virtual tem de expor IAMStreamConfig na ORDEM CORRECTA do SDK (GetFormat no slot 3, SetFormat no slot 4) — NÃO copiar a ordem trocada do Broadcast (vcam 0x59828: SetFormat no slot 3 = 0xe780, GetFormat no slot 4 = 0x9630; o mesmo em IKsPropertySet: Get no slot 4 = 0x92c0, Set = stub E_NOTIMPL no slot 3): SetFormat recebe AM_MEDIA_TYPE*, valida biCompression == 0 (BI_RGB) e biBitCount em {24, 32}, casa o subtype com a tabela de formatos suportados, guarda o índice do formato + tamanho do quadro + estado de flip, e devolve S_OK ou VFW_E_INVALIDMEDIATYPE (0x80040200); GetFormat recebe AM_MEDIA_TYPE**, devolve uma cópia fresca do formato corrente (CoTaskMemAlloc(88) + cópia) e S_OK, ou VFW_E_TYPE_NOT_ACCEPTED (0x80040206) se a validação falhar; GetNumberOfCapabilities devolve a contagem de formatos e 128 (sizeof(VIDEO_STREAM_CONFIG_CAPS)); GetStreamCaps enumera por índice. Copiar AM_MEDIA_TYPE como o 0x200e0: libertar o pbFormat antigo (CoTaskMemFree) e o pUnk antigo (Release), memcpy de 88 bytes, CoTaskMemAlloc + cópia do pbFormat, AddRef do pUnk. (Fonte: R49-RING RG-6; Broadcast vcam 0x59828/0xe780/0x9630/0x200e0, 90%.) Fonte: R49-RING.md RG-6 (item 1405, 90%).
- [ ] R49-RI-7 — (Diagnóstico) Na nossa DLL, manter a hierarquia de classes explícita e legível por RTTI (classe do pin com as suas interfaces DirectShow: IAMStreamConfig em +0x168, IKsPropertySet em +0x170, IAMVideoControl em +0x178, IQualityControl em +0x98, IPin em +0x90, CBaseOutputPin em +0x78) para que qualquer inspecção futura identifique o pin e as suas vtables sem adivinhar; e reutilizar os helpers de cópia de AM_MEDIA_TYPE (CoTaskMemAlloc(88) + memcpy + CoTaskMemAlloc/cópia do pbFormat + AddRef/Release do pUnk) em vez de copiar a struct à mão. Nota de método: nesta DLL do Broadcast a RTTI usa RVAs de 32 bits, não ponteiros de 64 bits — quem voltar a inspeccionar estas estruturas tem de ler DWORDs, não QWORDs. (Fonte: R49-RING RG-7; Broadcast vcam RTTI/vtables, 100%.) Fonte: R49-RING.md RG-7 (item 1406, 100%).

- (por referência) R49-PQ-2 — (17): a fórmula por píxel deles continua a ser EXACTAMENTE a nossa (`dst + (src−dst)·A/255`, +0.5, truncar); o descodificador da config (Core `0x19baa0` / `.node` `0x9b130`, chave de 64 chars) não muda nada no nosso programa — nada de novo a implementar, a confirmação é que as nossas fórmulas são as mesmas que as deles. Fonte: R49-PERGUNTAS.md PQ-3 (item 1399, parcial — DESCONHECIDO por ferramenta).
**Parciais antigos que viraram por inteiro (19):** 1230 (KE-1 — par 64 bits RGBA64/BGRA64 a 100%), 1236 (Q1-1 — fábrica `0x1f16e0` = SourceReaderCallback), 1241 (Q2-1 — 4.º qword `+0x18` = 4 Bpp), 1248 (Q3-3 — chamador de `0x125550`), 1249 (Q3-4 — papel de `0x14b770`), 1250 (Q3-5 — internos de `0x1484b0`), 1251 (Q3-6 — rebind de `0x147f70`), 1252 (Q3-7 — ciclo de vida do stream NvVFX), 1253 (Q4-1 — qualityMode = booleano do relight, 98%), 1265 (OL-11/OL-13 — tabela de paths + hash = chave da config, via PERGUNTAS), 1268 (GR-1 — layout do FrameConfig; campos `+0x68`/`+0x80/+0x88` ficam como novo parcial 1373), 1291 (OT-2 — ciclo de topo App, ~90%), 1293 (PQ-1 — descodificador da config + valores por defeito), 1318 (RG-1 — corpo de `0xc1a10`), 1319 (RG-2 — preenchedores das listas locais), 1320 (RG-3 — escritor de `produtor+0x31f8` = 3), 1321 (RG-4 — checksum M2 = CRC-32), 1322 (RG-5 — helpers de lock M4), 1323 (RG-6 — slot 3 = SetFormat, trocado com GetFormat).

**Já por inteiro na R48, com residuais fechados nesta rodada:** 1256 (escritor de modo = R/fps, `ResolutionRetarget 0x122460` — item 1344), 1260 (nome exacto `0x7ce0` = CheckMediaType — item 1353).

**Ficam parciais:** 1101, 1102, 1105, 1106, 1107, 1111, 1112, 1114, 1115, 1116, 1117, 1118, 1124, 1125, 1126, 1127, 1145, 1166, 1167 ((99) — SELECTOR ~55–60%, nome de `0xffffe2b1` por fechar), 1188 ((107) — interior ainda DESCONHECIDO), 1195 ((80)/1100), 1210 ((99) — nome de `0xffffe2b1` DESCONHECIDO), 1215 (EF-1/EF-2/(80)), 1218 ((8)/81 — mecanismo mapeado, nomes DESCONHECIDOS), 1237 (nomes C++ S/T/O — só PDB; re-verificado na R49, item 1330), 1246 (expansões dos 14 presets sem stage), 1247 (Transfer PFG/PBG — foreground/background por provar), 1288 (`0xffffe2b1` — SELECTOR ~55–60%), 1294 (nomes dos estados 1–6 — DESCONHECIDO), 1296 (bytes SASS — DESCONHECIDO por ferramenta), 1326, 1330, 1335, 1337, 1338, 1360, 1367, 1368, 1373, 1392, 1395, 1396, 1398, 1399 (novos parciais desta rodada).

---
## §13 — Triagem do §0(f), 8 desconhecidos, gaps

**Triagem das 107 perguntas do §0(f) após a R49: 80 resolvidas, 24 estreitadas, 3 abertas — inalterada.** Antes da R49: 80 resolvidas, 24 estreitadas, 3 abertas. Nenhuma pergunta mudou de estado nesta rodada. Estreitada de novo (1): **(8)** — chave 74: valores por defeito resolvidos (item 1397); chave 81: nomes dos 6 estados continuam DESCONHECIDOS (item 1398); bytes SASS continuam bloqueados por ferramenta (item 1399). **Abertas (3): (6), (31), (48) — todas A16 (teste vivo, fim da fila).**

**Housekeeping do §0(f) (aviso da R48):** a linha resumo "107 perguntas únicas: **61 resolvidas** (36 anteriores + 25 da R45), **30 estreitadas**, **16 abertas** (61+30+16=107)" era da R45 e estava desactualizada desde então — foi harmonizada nesta síntese para "**80 resolvidas**, **24 estreitadas**, **3 abertas** (80+24+3=107)", sem reescrever o histórico das triagens por rodada (as linhas de triagem por rodada mantêm-se onde vivem, como registo histórico).

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Detalhe do estreitamento desta rodada: #2 (ciclo de topo App a ~90%, itens 1393–1394; valor 46 resolvido a 100%, item 1396; nome de `0xffffe2b1` por fechar, item 1392, SELECTOR ~55–60%); #3 (descodificador da config resolvido, item 1397 — a chave é o hash do OL-20; interior do modelo por fechar); #4 (retarget, stream e compositor fechados, itens 1340–1344/1349–1352; Transfer PFG/PBG e expansões dos 14 presets por fechar, itens 1337–1338); #6 (inalterado em substância — o que o efeito faz com EnableLookAway por fechar); #8 (valores por defeito da config de dump resolvidos, item 1397; nomes dos estados 1–6 e bytes SASS por fechar, itens 1398–1399).

**Gaps G1–G22:** 10 fechados, 6 parciais, 4 abertos, 2 limites permanentes — inalterados em número. G22 avançou de novo (ciclo de topo App a ~90% — executor `0x101622a0`, novo App IID `{089538BF-…}`; o nome do executor e o driver no payload SFX continuam abertos); G13 estreitou-se (hash/chave da config resolvido — o SASS continua bloqueado); G14 estreitou-se (consumidor ao vivo da qualidade fechado como booleano do relight; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (46 resolvido a 100%; só o nome de `0xffffe2b1` por fechar, SELECTOR ~55–60%); G15 intacto (interior continua bloqueado).

**Reconciliações entre frentes aplicadas nesta síntese (4):**

- **OLHOS↔RING:** `0x200e0` = CMediaType::Set / `CopyMediaType` (as duas frentes concordam, cada uma com evidência própria); `0xe780` = SetFormat no slot 3, `0x9630` = GetFormat no slot 4 — trocados face ao SDK, refutando a hipótese da R48-3 (~70% CheckMediaType/QueryAccept); `0x7ce0` = CheckMediaType (não SetFormat) — refuta a R48 OL-15; a vtable `0x59828` tem 7 entradas, não 8; `0x17960`/código 1 "poke" — produtor continua DESCONHECIDO (busca exaustiva do OLHOS + confirmação do RING).
- **KE↔PERGUNTAS:** a chave do descodificador `8257aa14…` É o hash SHA-256 do OL-20/OL-13 — a "chave/magia" é a chave da cifra da config. A 6.ª cópia estática (init `0x3f80` → `DAT_1802ad680`) é a chave do descodificador; a identidade do OL-13 (70%) fica respondida pelas PERGUNTAS: é a chave de descodificação da config. A cópia 4 (lida por `NvAFXPLUGIN_GetNextBestEndpoint` como agulha nos nomes dos endpoints) e a cópia 6 (passada ao descodificador `0x19baa0`) são a mesma constante usada em dois papéis.
- **Q3↔Q4:** a destruição do stream EXISTE (thunks `0x11dd90`/`0x11de30`, revogando a leitura da R47); o escritor de R=fps é o `ResolutionRetarget 0x122460` (janela = R × 5.0, double 5.0 lido do ficheiro); a cópia desc48 vem da sessão+0x188; `0x136910` é o inicializador do compositor; F122 (`0x122460`) monta o desc48 do formato externo (marcadores 0 e 3, w/h deslocados 4 B, fps 30/1 por defeito); `0x131e40` é o aplicador do formato, não um "leitor do desc48".
- **GRAFO↔Q2:** dois caminhos de aplicação — T1 bool por `NVMXNCLT_SetUint32` → dispatcher `0x5d000`; o resto por `NVMXNCLT_SetObject` → setter `0x5b170`; a máscara do export `0x9ab0` é {24, 38, 61} (não {24, 46, 61}); SetObject(46/52/56) → −40.

**Níveis (83 itens novos):** A 27, B 49, C 4, D 3. **Tipos:** DESCOBRIR 77, CONFIRMAR 6. **Confirmação:** 46 itens a 100% (prova no binário); 23 por inteiro entre 85% e 98% (1331 a 95%, 1336 a 95%, 1340 a 95%, 1341 a 95%, 1342 a 95%, 1343 a 95%, 1344 a 100%/90%, 1345 a 95%, 1346 a 98%, 1351 a 90%, 1355 a 95%, 1356 a 95%, 1362 a 95%, 1364 a 95%, 1366 a 85%, 1370 a 95%, 1384 a 95%, 1393 a 90%, 1400 a 95%, 1401 a 95%, 1402 a 95%, 1404 a 95%, 1405 a 90%); 14 parciais entre 0% e 90% (1326, 1330 DESCONHECIDO 0%, 1335 a 90%, 1337 a 85%, 1338 a 85%/70%, 1360 DESCONHECIDO, 1367 a 70%, 1368 a 80%, 1373 DESCONHECIDO, 1392 SELECTOR ~55–60%, 1395, 1396, 1398 DESCONHECIDO, 1399 DESCONHECIDO por ferramenta).

---

## §14 — Problemas e limitações

1. **RAM muito curta durante toda a rodada** (~126–335 MB livres). java/7z presentes (sem reinstalação desta vez). Ghidra correu em 6 frentes (KE: executor simbólico + PTX; Q3: 7 lotes `-noanalysis`, 18 funções, todos OK; Q4: 6/6 funções OK; OLHOS: 35/36 descompilações OK; GRAFO: 7 lotes, 28 funções; OTA: NVI2.dll reutilizado; PERGUNTAS: 4 lotes OK; RING: desmontagem por bytes). Q1 e Q2 não precisaram de Ghidra — análise estática apenas. Nenhuma frente foi morta por SIGTERM nesta rodada.
2. **1 lote Ghidra falhou com `LockException` no projecto partilhado** (Q1 — outra frente R49 a usá-lo ao mesmo tempo) — resolvido com cópia própria do projecto (47 MB) em `rodada49/ghidra/ghidra_proj_r48core_copy`; o projecto original ficou intacto.
3. **`0x1800a00b7` não é início de função para o Ghidra** (divergência pdata/Ghidra — OLHOS) — contornado por asm directo + descompilação de `0x1800a1260`; o primeiro script IAT da vcam falhou no offset do directório de importação (PE32+: opt+112) — corrigido.
4. **2 tentativas falhadas de Ghidra no Q4** (tratamento errado de `-Xmx768M`, directório de projecto errado) — registadas, sem perda.
5. **O `/tmp` não causou perdas** — todas as frentes guardaram cópias persistentes em `rodada49/` (lição da R46 aplicada).
6. **A síntese verificou o §0 do índice contra o disco antes de actualizar** (directriz da R47/R48): o §0(f) mantinha a linha resumo da R45 ("61/30/16") embora a triagem corrente já fosse 80/24/3 — harmonizada nesta síntese.
7. **Ressalvas honestas:** R = fps a 90% "R é fps" (item 1344, cadeia a 100%); `0xffffe2b1` = SELECTOR a ~55–60% (item 1392, desceu com contra-indícios novos); OL-15 (f4/f5) a 70% (ordem num/den por pinar); OL-16 a 80% (8 B opacos + cauda `+0x18d4` por identificar); `qualityMode` a 98% (reutilização do parser no caminho ao vivo por confirmar); OT-2 (ciclo App) a ~90% (nome do executor e driver no payload SFX por fechar); Q2-5 (`notif+0x10` = 8) a 90% (semântica por fechar); GR-4 (`+0x68`/`+0x80/+0x88`/mapa) DESCONHECIDO.
8. **Nada foi testado ao vivo** — A16: não há GPU, tela, webcam ou Windows nesta máquina; os itens de teste vivo (6), (31), (48) ficam no fim da fila.

---

## §15 — Próxima rodada (Rodada 50 — listagem fechada)

1. **KE:** escritor do global host `matRgb2Yuv` `0x1802c3100` (item 1325 — só há uma leitura; trace em runtime A16 ou DLL NvCVImage externo); lançamento dos kernels 64 bits (item 1326 — traçar os argumentos de formato dos wrappers YUV no `core_dis.txt`).
2. **Q1:** campo de tipo em `0x207d00` (~85%); nomes dos métodos de `SourceReaderBase` (só PDB — item 1330).
3. **Q2:** semântica de `notif+0x10` = 8 para o tipo 6 (item 1335); interior da pré-despacho `0x1800408d0`.
4. **Q3:** expansões dos 14 presets sem stage (item 1337 — os 14 códigos no enum sem construtor); foreground/background do Transfer PFG/PBG (item 1338 — entradas 12/13 da lista de efeitos, parâmetros de cada uma); id 5 como flag `"vsrEnabled="` no retarget.
5. **Q4:** reutilização do parser no caminho ao vivo (traçar `0x1800051ca0` — residual de 2% do item 1346); invocador das 5 funções `0x21fxxx` (item 1348 — tabela ordenada de 1.642 entradas, índice 1571); chamadores de F122 (`0x122460`) + campo +0x00 do formato externo.
6. **OLHOS:** produtor do código 1 de notificação (item 1360 — inspeccionar o `NvBroadcast.exe`); escritor da wstring `0x1802ac0d0` + detalhe do `0x19baa0`; ordem num/den de f4/f5 (item 1367); leitores pós-Init do snapshot em singleton+0x88 + cauda `+0x18d4` + 8 B opacos (item 1368); desvio de +4 nos offsets cbFormat/pbFormat de CMediaType (item 1356).
7. **GRAFO:** papel de `FrameConfig+0x68` / `+0x80/+0x88` / conteúdo do mapa (item 1373); significado de `mode` 21 / `strength` 0.5f / `modelType` (VFG); diferença funcional entre os dispatchers `0x71af0` e `0x71b50`; interior de `0x577a0`/`0x88c80` (apply do grafo).
8. **OTA:** nome exacto de `0xffffe2b1` (item 1392 — valores de `nvCV.h` / resolver Maxine; fora de âmbito por A8/D-L2-1); nome do executor de topo App + driver no payload SFX (item 1393); nomes IDL das propriedades de CNVAppPhase (item 1395 — parse do TYPELIB); escritor do estado TLS 19 (item 1396).
9. **PERGUNTAS:** PQ-L1 (segunda chave global = alfabeto Base64, papel desconhecido); PQ-L2 (segunda variante do descodificador no `.node`, `0x9bcb0`); PQ-L3 (carimbo de versão `"961c151d… 3.11.2"` no construtor de `Value` `0x6c790`).
10. **RING:** helpers `0xdb810`/`0xc3bf0`/`0xcfbd0`; tabela de 15 potências-de-dois em `0x1f0a0`; global de spin `0x78898`; produtor do código 1; GUIDs de propriedade `0x5bd20`/`0x5bd30`; mecanismo da troca Get/Set.
11. **A16 (fim da fila):** (6), (31), (48) — teste vivo no PC do Tony.
12. **(80) interior** — só `nvARPose.dll`/`.trtpkg` (decisão do Tonny, A8). **D-L2-1** — decisão do Tonny sobre OTA (A8); NÃO é alvo de rodada.

---

## §16 — Formato final

**Feito:** 10 frentes completas, cada uma com ficheiro de evidência em `rodada49/`; relatório da rodada escrito; 83 itens novos 1324–1406 (69 por inteiro + 14 parciais); 39 correções C436–C474; 19 parciais antigos viraram por inteiro; 68 entradas novas [ ] + 1 por referência no checklist (3 cópias sincronizadas); mestres sincronizados nas duas pastas e verificados por md5; índice actualizado (sequência 49–1406 completa, 0 em falta; §0(f) harmonizado — linha resumo da R45 actualizada para 80/24/3); totais consolidados no topo do índice actualizados; ROTEIRO_FALTA.md §17 acrescentado (listagem da Rodada 50).

**Testado, com números:** executor simbólico KE 12/12 escritores simulados; Ghidra Q3 7 lotes `-noanalysis` (18 funções, 12–39 s cada); Ghidra Q4 6/6 funções OK; Ghidra OLHOS 35/36 descompilações OK; Ghidra GRAFO 7 lotes, 28 funções; Ghidra PERGUNTAS 4 lotes OK; descodificador da config verificado — `global_config.bin` (24.576 B) e `common_config.bin` (452 B) a 100,0% printable, round-trip byte a byte; `NvTelemetry64.dll` exporta 25/25; busca exaustiva dos 35 `mov $0x4,%ecx` (sem terceiro escritor); busca exaustiva de 755 `.pdb` (0 do Broadcast); censo de 31 `cmpxchg` no Core (0 `movl $1,[+8]`); 9 constantes FNV-1a 9/9 exactas; 962 referências ao slot CFG (0 escritas); hashes SHA256 do instalador e do Core re-verificados nesta rodada.

**Não testado e motivo:** nada ao vivo (A16 — sem GPU, tela, webcam ou Windows nesta máquina); (6), (31), (48) no fim da fila; nomes C++ S/T/O sem PDB (item 1330); bytes SASS sem `nvdisasm`/`cuobjdump`/`envydis` (item 1399); interior do efeito (1100) e (80) sem `nvARPose.dll`/`.trtpkg`; nome de `0xffffe2b1` a ~55–60% (item 1392); R = fps a 90% (item 1344); OL-15 a 70%, OL-16 a 80%; produtor do código 1 por encontrar (item 1360); `qualityMode` a 98% (caminho ao vivo por confirmar).

**Problemas:** RAM muito curta (~126–335 MB livres) durante toda a rodada; 1 lote Ghidra falhou com `LockException` no projecto partilhado (Q1 — resolvido com cópia própria); `0x1800a00b7` não é início de função para o Ghidra (OLHOS — contornado); 2 tentativas falhadas de Ghidra no Q4; §0(f) do índice com linha resumo desactualizada desde a R45 (harmonizada nesta síntese).

**Decisão necessária:** nenhuma para fechar esta rodada. D-L2-1 continua a precisar da decisão do Tonny sobre OTA (A8) — NÃO é alvo de rodada. Nada ao GitHub nesta rodada (trabalho local apenas, A9).
