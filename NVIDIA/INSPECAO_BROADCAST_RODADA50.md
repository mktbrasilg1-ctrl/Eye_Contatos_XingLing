# INSPEÇÃO NVIDIA BROADCAST — RODADA 50

## §0 — Resumo executivo

**124 itens novos (1407–1530): 113 por inteiro + 11 parciais.** Totais: **1482 itens (1267 por inteiro + 215 parciais)** — 5 parciais antigos viraram por inteiro nesta rodada (1326, 1335, 1360, 1367, 1395). **32 correções novas (C475–C506).** Checklist: **65 entradas novas [ ]** (0 por referência).

**Resolvido nesta rodada (o que mais importa):**

- **KE — os 12 kernels 64 bits são código morto (item 1326 FECHADO a 100%)** — dos 49 launchers registados em `0xece10`, só 3 são chamados, todos `uchar BGRA32`; nenhum caminho host passa `NVCV_U16` + `NVCV_RGBA/BGRA`. O lançamento fecha-se a 100% (registo de 49 pares, `__cudaPushCallConfiguration` → stub → `cudaLaunchKernel`, bloco (32,2,1)); `0xecb30` é o construtor de matrizes FFmpeg `AVColorSpace` (709 por defeito, FCC, 601, SMPTE 240M, 2020; studio-range 255/219 e 255/224; offsets {16, 128}); o despachante `0xbfdf0` + cadeia `decodeVideo` fecha-se a 100% (kernels só para ficheiros de vídeo, nunca para a câmara ao vivo). O `matRgb2Yuv` continua sem escritor — censo negativo exaustivo (item 1325 re-confirmado; 1 ocorrência, uma leitura; `.nv.constant3` a zeros; sem `NvCVImage.dll` no pacote).
- **Q1 — campo de tipo FECHADO a 100%** — `DeviceInfo+0x04` DWORD: 1 = MF, 2 = DShow; os dois escritores traçados (`0x1eb750 @ 0x1ec9ca` MF; `0x1e9b40 @ 0x1eab7e` DShow, com dedup por symbolic link e sufixo `" (Unsupported)"`); `CameraSourceReader : public IInputSource` (vtable `0x263fb0`, 0x1a0 B); IAT ole32 + OLEAUT32 ordinais 8/9. Os nomes dos métodos de `SourceReaderBase` continuam DESCONHECIDOS (item 1330 — busca exaustiva refeita: 755 `.pdb`, 0 do Broadcast; CodeView re-verificado, GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`, age 1).
- **Q2 — `notif+0x10` RESOLVIDO a 100% (item 1335)** — X é o `sizeof` do payload tal como é passado a `CoreNotify`: struct inline → o seu tamanho (0x10 tipos 5/14, 0x20 tipos 7/8), ponteiro → 8, NULL → 0; para o tipo 6, X = 8 = `sizeof(void*)`. A pré-despacho `0x1800408d0` é um gancho de telemetria de carga alta (95%): só actua nos tipos 17, 18, 25 (nomes `HighLoadNotifGpuCompute/MemoryImmediate/Sustained`, `HighLoadNotifVideoEffectLatency`/`AudioEffectLatency`); o tipo 6 sai imediatamente sem tocar no payload. Produtor exacto dos tipos 17/18/25 fica DESCONHECIDO (item parcial).
- **Q3 — `vsrEnabled` = id 5 (ARF) presente E activo; Transfer PFG/PBG = o MESMO nó** — o flag é lido em 3 sítios independentes; o bloco default-PVSR do reconcile (frame-gen activo + mapa A vazio + ARF ausente → default sob a chave 12/PFG, cauda `{21, 0.5f, 0, 0, 2, 1}`); `0x1285a0` preenche o tamanho de saída VSR (+0x2a8/+0x2ac, defeito 3840×2160); o conversor `0x123c50` tem a tabela completa verificada em asm; o builder tem exactamente 9 construtores; PFG (12) e PBG (13) criam o mesmo stage `"Transfer"` (diferem no id e no payload; fg/bg vivem no payload `.node`/JS, não no Core); os 14 presets sem stage têm os destinos resolvidos, as expansões literais ficam DESCONHECIDAS (item 1337 continua parcial). **CONTRADIÇÃO ABERTA (Q3-7, 40%):** EC (7) → preset 5, mas o dispatch do reconcile rejeita o preset 5 (`"Effect not yet implemented"`, código 2) — sem resolução.
- **Q4 — caminho vivo NÃO reutiliza o parser relight (item 1346 residual FECHADO)** — o parser `0x18005f3a0` só está registado para `processMediaFile`; o caminho vivo tem o seu próprio bloco relight (caso 7 de 13, struct 0x58 B, 6 parâmetros, SEM `qualityMode`); cadeia viva completa dispatcher `0x18005bae0` → handler `0x180051ca0` → estado com vtable (slot +0x18 = apply `0x180057110`) → wrapper `SetObject` `0x1800502e0` (98%); 37 métodos NAPI registados num só sítio. **Invocador das 5 funções `0x21fxxx` FECHADO como negativo provado (item 1348, 100%, 5 vias)** — o load config lido directamente dá GuardCFFunctionTable=0, Count=0, Flags=0x100; a tabela de 1.642 RVAs não é CFG nem tabela de funções (só 160/1.642 são inícios de função). F122 `0x122460` tem 3 chamadores; campo +0x00 = 1, único escritor `0x12b5b0`, nome semântico DESCONHECIDO. **`0xffffe2b1` ancorado como erro de falha de aplicação de formato (90%)** — dado passado à OTA (item 1392).
- **OLHOS — produtor do código 1 NÃO EXISTE (item 1360 RESOLVIDO como negativo, 100%)** — enumeração exaustiva: o notificador do Core `0x214e50` tem exactamente 4 call sites, todos código 2; o da vcam `0x17960` tem 2, ambos código 2; MCP.exe não toca em SHM; o `.node` só faz LoadLibrary do Core; o Electron é genérico; o ramo `slot==1` do monitor é vestigial. A wstring `0x1802ac0d0` é `L"NVIDIA Broadcast"` (init estática, sem escritor pós-Init); f4 = numerador, f5 = denominador (item 1367, 100%: `AvgTimePerFrame = 10000000/(f4/f5)`); **NÃO há desvio de +4** em cbFormat/pbFormat (item 1356 corrigido: x64 cbFormat +0x48, pbFormat +0x50; a referência x86 da R49 estava errada); a cauda do header são 3 nomes de SHM codificados (header+0x184c/+0x1870/+0x1894), descodificados no Init com o codec SUB/XOR e a chave de 23 chars; o header tem CRC-32 em +0x10 (95%); `CopyFromSharedSurface` `0x159a0` lê os frames da SHM#3 com seqlock por frame; o produtor `0x211200` constrói o header completo. **Ficam:** os 8 B opacos por entrada de resolução (OL-18, DESCONHECIDO) e a hipótese fps das entradas (OL-19, 60%).
- **GRAFO — 4/4 alvos resolvidos** — `FrameConfig+0x68` é um dword sentinela sempre −1, propagado de fc0 para fc1 em `0x12b5b0` (significado semântico DESCONHECIDO); `+0x80/+0x88` são dead loads em `0x7d800`; o mapa está sempre vazio (`0x1a740` é range-INSERT, não find — C487); mode 21 = `STREAMING_MEDIUM`, strength 0.5 ∈ [0,1], modelType 0 Low / 1 Medium (defeito) / 2 High, multiplier 2; `0x71af0` devolve valor NAPI, `0x71b50` é fire-and-forget (devolve sempre `napi_ok`); `0x577a0` = copy-ctor e `0x876c0` = copy-assign do descriptor (0x12c B); `0x88c80` é o apply do grafo em duas fases (idle vs. in-flight, gates −47/−45/−40/−1/−7514/−901); `0x8d060` é a tabela código→máscara (17 códigos); layout completo do descriptor de efeito.
- **OTA — `0xffffe2b1` NÃO é `NvCV_Status` (item 1392 estreitado; nome exacto continua DESCONHECIDO)** — docs públicos: `NVCV_SUCCESS = 0`; a família `0xFFFFE2xx` (−7516…−7502) está fora do enum por três ordens de grandeza; o mapeamento por offset da R49 (`SUCCESS = 0xFFFFE2B6`) está ERRADO (C492). **`0x10165650` é `CNVDiskSpaceConstraint::InvokeCheck`, NÃO `PerformSteps` (C496)**; `0x101622a0` é um helper de avaliação de constraints, NÃO o executor de topo (C497); **`PerformSteps` (`INVInstallManager2 +0x2c`) é a entrada COM de topo, chamada pelo `setup.exe`**; cadeia SFX completa provada (`DllGetClassObject` → `CreateInstance(IID_INVInstallManager2)` → `PerformSteps`); CLSID do `setup.exe` ofuscado/DESCONHECIDO. **CNVAppPhase: lista IDL completa a 100%** (TYPELIB `NVI2Lib`, 300 typeinfos; CLSID `{4054f488-ce92-4a62-9c65-710aa58d617e}`; `NVAppFlags` NOWAIT=1, DISASSOCIATE=2, NOELEVATE=4; 29 enums); campo `+0x78` = `Flags` (90%, defeito 3 = NOWAIT|DISASSOCIATE). **TLS 19:** o acessor `0x18011dd90` é o thunk de `NvVFX_CudaStreamCreate` (100%); códigos de retorno do basic-init fechados {0, 1, 2, 46}; a hipótese "19 via o acessor" está REFUTADA (C498); o "escritor do estado TLS 19" como formulado não existe no binário local (item 1396 continua parcial — os 19 reais são o índice de formato `Y216` e um valor de estado `+0x10`).
- **PERGUNTAS — 3/3 resolvidos a 100%** — PQ-L1: a segunda chave global é o alfabeto Base64 — tabela do codificador `.node` `0x81c60` (snapshots → `data:image/bmp;base64,…`) + descodificador Boost `binary_from_base64` (tabela reversa `0x12a150`, wrapper `0x4dd00`, entrada `imageBase64`); o `std::string` global é morto nos dois binários; no Core não há maquinaria Base64. PQ-L2: **`0x9bcb0` NÃO é um descodificador — é o CODIFICADOR** (ADD-par/XOR-ímpar, inverso exacto do descodificador; round-trip byte a byte nos dois `.bin`, 24.576 B e 452 B); serializa o DOM e grava o `.bin`; sem gémeo no Core (C499–C501). PQ-L3: o carimbo é o **nlohmann/json 3.11.2** (SHA-1 de `"JSON for Modern C++"` verificado localmente); `Value` `0x6c790` é o construtor de `json_value(value_t)` (0..9); 2 gémeos no Core.
- **RING — 5/6 alvos resolvidos (código 1 NÃO resolvido)** — `0xdb810` é o classificador de extensão (.mp4→0, .m4a→1, .mp3→2, .wav→3), NÃO o probe (C504); o probe real é `0xc3bf0`; `0xdac30` = `extractStreamMetadata` (structs vídeo 40 B / áudio 20 B, todos os GUIDs MF identificados); `0xdc8a0` = andador de caixas MP4 (detector de fragmentado); `0xdcb60` = leitor de cabeçalho de caixa; `0xda6b0` = formatador HRESULT; `0xcfbd0` = matriz codec×extensão (ordem dos args corrigida, C505); tabela de 15 potências-de-dois confirmada (2…262144, expoentes {1,2,3,5,6,7,8,9,12,13,14,15,16,17,18}); cadeia `NVMXNCLT_GetObject` → `0x592b0` → `0x2fce0`/`0x2dab0` (opcodes 0x1b/0x30); `0x88470` + `0x88370` (resolução de tipo de processador em dois níveis, defeito 1); spin global `0x78898` = `dwNumberOfProcessors` em cache (limiar 32/0, escada de backoff, timeout em µs, tecto de 5 min); GUIDs `0x5bd20` = AMPROPSETID_Pin, `0x5bd30` = PIN_CATEGORY_CAPTURE (95% cada). **REVERSÃO (C506): NÃO há troca Get/Set** — as vtables IAMStreamConfig e IAMVideoControl estão CORRECTAS segundo a definição oficial (Set antes de Get), provado em x64 e x86; a R49 tinha lido isto ao contrário. **Produtor do código 1 NÃO encontrado** (RG-16, 0%): o helper `0x17960` só tem 2 chamadores, ambos código 2; o produtor provável está fora das DLLs (exe principal via `.node`).

**Estreitado / DESCONHECIDO com regra de parada:**

- **(8) sem alteração em substância** — os PQ-L1/L2/L3 resolvidos nesta rodada não tocam nos nomes dos estados 1–6 (item 1398) nem nos bytes SASS (item 1399), que ficam DESCONHECIDOS.
- **(17) sem alteração** — só os bytes SASS literais ficam bloqueados por ferramenta.
- **Nome de `0xffffe2b1` continua DESCONHECIDO** (item 1392) — provado que NÃO é `NvCV_Status`; o nome exacto não está nos docs públicos nem como string no binário local; a tabela de strings está na DLL Maxine carregada em runtime (A8).
- **(6), (31), (48)** — A16-CONFIRMADOS, só registados (fim da fila, teste vivo no PC do Tony).
- **(80)** — só registado, não é alvo (`nvARPose.dll` ausente; decisão do Tonny, A8).

**8 DESCONHECIDOS: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** Os 5 parciais estreitaram-se de novo na fronteira sem nenhum se resolver: #2 (0xffffe2b1 provado não-`NvCV_Status`, itens 1392/1497; `PerformSteps` é a entrada de topo, item 1501; `0x10165650` = InvokeCheck e `0x101622a0` = helper de constraints, C496/C497; CLSID do SFX ofuscado), #3 (codificador da config resolvido — PQ-2, item 1509; alfabeto Base64 — PQ-1, item 1508; nlohmann/json 3.11.2 — PQ-3, item 1510; interior do modelo por fechar), #4 (Transfer PFG/PBG = mesmo nó, itens 1435–1436; destinos dos 14 presets resolvidos, item 1444; expansões literais DESCONHECIDAS, item 1337; contradição EC→5 aberta, item 1433; F122 com 3 chamadores, item 1452), #6 (inalterado em substância — o que o efeito faz com EnableLookAway por fechar) e #8 (sem alteração em substância — nomes dos estados e bytes SASS por fechar, itens 1398–1399).

**Níveis dos 124 itens novos:** A 31, B 75, C 13, D 5. **Tipos:** DESCOBRIR 97, CONFIRMAR 27. **Confirmação:** 78 itens a 100% (prova no binário, incluindo os negativos provados — invocador das 5 funções `0x21fxxx`, produtor do código 1, `matRgb2Yuv` sem escritor); 35 por inteiro entre 85% e 98% (incl. Q3-9: 100% no nó / 60% nos parâmetros fg/bg); 11 parciais entre 0% e 90%.

**Gaps G1–G22:** inalterados em número (10 fechados, 6 parciais, 4 abertos, 2 limites permanentes). G22 avançou de novo (`PerformSteps` como entrada de topo provada; `0x10165650`/`0x101622a0` re-caracterizados; o endereço da implementação de `PerformSteps` e o CLSID do SFX continuam abertos); G13 estreitou-se (caminho 64 bits provado código morto — o SASS continua bloqueado); G14 estreitou-se (layout do `DeviceInfo` fechado; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (0xffffe2b1 provado não-`NvCV_Status` e ancorado como erro F122; só o nome por fechar); G15 intacto (interior continua bloqueado).

**Problemas:** RAM muito curta durante toda a rodada (~126–335 MB livres); java desapareceu da VM a meio da rodada (OLHOS — restaurado localmente para `~/workspace/java25/`, ver §14); 1 lote Ghidra com LockException evitado (projectos próprios, não o partilhado); `/tmp` limpo a meio da rodada (RING — re-extraído, sem perdas); `7z` ausente do PATH (`7za` em `/usr/bin/7za`); um `dis.py` estranho em `rodada50/` faz sombra ao stdlib `dis` (correr Python a partir de `/tmp`); o §0(a) do índice tinha a linha "Rodada actual: 48 (COMPLETA)" desactualizada desde a R49 (corrigida nesta síntese para 50).

**Reconciliações entre frentes (ver §13):** código 1 (OLHOS negativo + RING não resolvido — consistentes: nenhum produtor no payload); `0xffffe2b1` (Q4 ancora como erro F122 + OTA prova que não é `NvCV_Status` — consistentes); endereços `.node` da R49 com um zero a mais (Q4-C4/C479 — o briefing da R50 herdou o erro; o texto do item 1346 no índice tinha a mesma grafia errada, corrigido nesta síntese); a cópia de projecto Ghidra em `rodada49/ghidra/` é uma cópia aninhada confusa — usar o canónico `rodada48/ghidra/ghidra_proj_r48core`; a entrada R49-RI-6 do checklist fica SUPERADA pela R50-RG-19 (a ordem Set-antes-de-Get é a oficial; a R49 tinha-a invertida).

---

## §1 — KE (kernels 64 bits FECHADO — itens 1407–1412)

- **1407. KE-1 — Os kernels 64 bits nunca são lançados (item 1326 FECHADO a 100%).** Os 12 kernels YUV→RGB de 64 bits são código morto: dos 49 launchers registados em `0xece10`, só 3 são chamados — `YuvToRgb<uchar, BGRA32>`, `Yuv422ToRgb<uchar, BGRA32>`, `Yuv444ToRgb<uchar, BGRA32>` — um por wrapper, a partir do despachante `0xbfdf0` da thread `decodeVideo` (ficheiros). Nenhum caminho host passa `NVCV_U16` + `NVCV_RGBA/BGRA`: os wrappers fixam 8 bits e um launcher fixo cada. *(A / DESCOBRIR / 100% — R50-KE.md)*
- **1408. KE-2 — O mecanismo de lançamento: registo + push/pop da configuração + `cudaLaunchKernel` (100%).** Registo de 49 pares (launcher, nome) em `0xece10`; lançamento em 3 passos (`__cudaPushCallConfiguration` → stub → `cudaLaunchKernel`); bloco (32,2,1), gridX=(w+63)/64. *(B / DESCOBRIR / 100% — R50-KE.md)*
- **1409. KE-3 — O construtor de matrizes `0xecb30`: FFmpeg `AVColorSpace`, 5 standards, só 8 bits (100%).** Selector = FFmpeg `AVColorSpace` (709 defeito, FCC, 601, SMPTE 240M, 2020) com expansão studio-range 255/219 e 255/224 e offsets {16, 128}. *(A / DESCOBRIR / 100% — R50-KE.md)*
- **1410. KE-4 — O despachante `0xbfdf0` e a cadeia `decodeVideo` (100%).** Despacho só por `+0x4c` (420/422/444); cadeia completa até à thread; residual: o nome do enum `+0x4c` (candidatos FFmpeg `AVPixelFormat`, `cudaVideoChromaFormat`; layouts NvCVImage excluídos). *(B / DESCOBRIR / 100% — R50-KE.md)*
- **1411. KE-5 — Escritor do global host `matRgb2Yuv` (`0x1802c3100`) — DESCONHECIDO, negativo provado no pacote (contado como por inteiro, precedente do item 1348).** Censo negativo exaustivo: 1 ocorrência no Core (leitura em `0xeda5d`), 0 escritas, `.nv.constant3` a zeros, string ausente dos outros DLLs, sem `NvCVImage.dll` no pacote. Resolveria: trace runtime (A16) ou o DLL externo. Re-confirma o item 1325 (já por inteiro na R49). *(B / DESCOBRIR / DESCONHECIDO, censo 100% negativo — R50-KE.md)*
- **1412. KE-6 — O leitor `RgbToYuv` BGRA64 também é código morto (100%).** O launcher do único leitor (`0xe9330`) está registado em `0xece10` (par #48) mas tem 0 chamadores em todo o Core. A incompatibilidade escritor↔leitor da R49 é um defeito latente em código morto, não um comportamento observável desta build. *(B / CONFIRMAR / 100% — R50-KE.md)*

**Fecho do item 1326:** lançado dos kernels 64 bits traçado até ao fim — registo (49 pares), despacho (só 420/422/444), wrappers (8 bits, launcher fixo), censo de chamadores (3 chamados, 46 com 0). Tabela de registo completa extraída por script próprio (`rodada50/ev/r50_ke_regtable.txt`).

---

## §2 — Q1 (campo de tipo, `SourceReaderBase`, PDB — itens 1413–1420)

- **1413. Q1-1 — Campo de tipo = `DeviceInfo+0x04` (DWORD): 1 = MF, 2 = DShow; switch em `0x207d00`; layout do `DeviceInfo` (0x68 B) e dos modos (48 B).** *(B / DESCOBRIR / 100% — R50-Q1.md)*
- **1414. Q1-2 — Escritor do tipo 1: `0x1eb750 @ 0x1ec9ca` (enumeração MF; `push_back 0x1ee440`); hash FNV-1a 64-bit do symbolic link; 2 chamadas a `0x1e9b40` (r9b 0/1).** *(B / DESCOBRIR / 100% — R50-Q1.md)*
- **1415. Q1-3 — Escritor do tipo 2: `0x1e9b40 @ 0x1eab7e` (enumeração DShow: SystemDeviceEnum → VideoInputDeviceCategory → IPropertyBag FriendlyName; dedup por symbolic link contra tipo 1; sufixo `" (Unsupported)"`).** *(B / DESCOBRIR / 100% — R50-Q1.md)*
- **1416. Q1-4 (parcial) — `DeviceInfo+0x01/+0x08` (flags de duplicado) e os 32 B finais de cada modo de 48 B — por mapear.** *(B / DESCOBRIR / 60% — R50-Q1.md)*
- **1417. Q1-5 — `CameraSourceReader : public IInputSource` (RTTI), 0x1a0 B, vtable `0x263fb0` (ctor `0x2074f0`, dtor `0x2077a0`, SetFPS `0x20a3c0`, CreateDevice `0x207d00`, GetDeviceList `0x207ae0`, E_NOTIMPL `0x20a3f0`); layout da lista embebida `+0x28` (counts, índice −100, vector, symlink seleccionado, array IMFActivate**).** *(B / DESCOBRIR / 100% — R50-Q1.md)*
- **1418. Q1-6 — IAT ole32 (6: CoCreateInstance/CoTaskMemFree/…) + OLEAUT32 ordinais 8/9 (VariantInit/VariantClear); ordinal 417 sem nome e sem chamadas.** *(C / CONFIRMAR / 100% (417: 0%) — R50-Q1.md)*
- **1419. Q1-7 — Strings de log novas; semântica "Discover time" vs "Stream time" device count.** *(C / DESCOBRIR / 100% — R50-Q1.md)*
- **1420. Q1-8 (parcial) — Nomes dos métodos de `SourceReaderBase` (item 1330) + S/T/O (item 1237) — DESCONHECIDOS; resolver: PDB `NvBroadcastCore.pdb` GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}` age 1; busca exaustiva refeita (755 `.pdb`, 0 do Broadcast; 20 PEs varridos).** *(D / DESCOBRIR / 0% — R50-Q1.md)*

**Item 1330 continua parcial** (nomes DESCONHECIDOS, 0%) — a busca exaustiva foi refeita e confirma o negativo da R49.

---

## §3 — Q2 (`notif+0x10`, pré-despacho — itens 1421–1426)

- **1421. Q2-1 — `notif+0x10` (X) = `sizeof` do payload tal como é passado a `CoreNotify` (item 1335 RESOLVIDO).** Struct inline → o seu tamanho (0x10 tipos 5/14, 0x20 tipos 7/8); ponteiro → 8; NULL → 0. Para o tipo 6 o payload é um ponteiro para a struct de 0x38 B, logo X = 8 = `sizeof(void*)`. Tabela completa dos 13 call-sites directos; o wrapper `0x18003fdf0` passa X intacto; o `.node` copia X para o envelope e nenhum builder/thunk o lê (só-de-escrita). *(B / DESCOBRIR / 100% para os tipos directos; 85% para os tipos dos efeitos por inferência `.node` — R50-Q2.md)*
- **1422. Q2-2 — Interior da pré-despacho `0x1800408d0` (`.pdata` `0x1800408d0–0x180040f0e`, único chamador `CoreNotify` `0x18003fd17`).** Guarda `(tipo−17) & ~9 == 0` e `tipo != 26` — só actua nos tipos 17, 18 e 25; o tipo 6 (e todos os outros) sai imediatamente sem tocar no payload. Nomes: 17 → `HighLoadNotifGpuComputeImmediate`/`Sustained`, 18 → `HighLoadNotifGpuMemoryImmediate`/`Sustained` (selector `payload+0x28`: 0 → Immediate), 25 → `HighLoadNotifVideoEffectLatency` se o contexto for `video-effects-quality-drop-lowend-GPU` (37 B), senão `HighLoadNotifAudioEffectLatency`. Percentagem: `(int)(*double + 0.5)` (`payload+0x20`, NULL → 0); unidade `"percent"`/`"none"`. *(B / DESCOBRIR / 95% — R50-Q2.md)*
- **1423. Q2-3 — Registo de 0x30 B dos tipos 17/18/25.** `{len, ptr}` mensagem @+0x00, `message_size` @+0x10, `status` @+0x14, `message_type` @+0x18, `message_duration` @+0x1c, `gpu_utilization` (double) @+0x20, `message_priority` @+0x28; o builder expõe as 7 propriedades JS com esses nomes (+ `event_data`); os tipos 15/23/24 expõem as mesmas 5 primeiras, sem `message_priority`/`gpu_utilization`. *(B / DESCOBRIR / 100% — R50-Q2.md)*
- **1424. Q2-4 (parcial) — Produtor exacto dos tipos 17/18/25 (e 4, 11, 15, 23, 24, 26) — DESCONHECIDO.** Só chegam pelo wrapper `0x18003fdf0`, registado como callback em 4 sítios (`0x180033444`, `0x180033663`, `0x1800339e0`, `0x1800378df`); qual efeito e em que condição os envia, e o X do lado do Core nesses tipos, ficam DESCONHECIDOS (exigem seguir as vtables dos efeitos). *(B / DESCOBRIR / DESCONHECIDO — R50-Q2.md)*
- **1425. Q2-5 — Cadeia de telemetria.** Lambda `std::_Func_impl_no_alloc<lambda_ec8b…, void(UITelemetry*)>` (`malloc(0x50)`, vtable `0x180231af8`, capturas `[nome, valor, unidade]`) → `0x180041b30` embrulha-o num lambda `void()` (vtable `0x180231a88`, capturas `[singleton, fn]`) → `0x18003db10` insere-o na hash table de tarefas em `singleton+0xf720` (mutex `+0xf748`, descarte se `+0xf798`); linha de log síncrona `"[CRMAIN] High load notification telemetry | <evento> = <valor>"` no stream do objecto de telemetria por-thread (`+0x7538`, sessão `0x18018fc10`, id `0x1d8e`). *(B / DESCOBRIR / 95% — R50-Q2.md)*
- **1426. Q2-6 — Helpers identificados.** `0x180007f00` = `std::string::assign(ptr,len)`, `0x180005a50` = cópia-atribuição de `std::string`, `0x180004610`/`0x180016390`/`0x1800266a0` = `ostream<<`; layout MSVC de `std::string` (`_Bx` +0x00, `_Mysize` +0x10, `_Myres` +0x18, SSO 15). *(C / CONFIRMAR / 100% — R50-Q2.md)*

**Fecho do item 1335:** X = `sizeof` do payload tal como é passado (tabela completa dos 13 call-sites, 0 excepções à regra).

---

## §4 — Q3 (presets, Transfer, conversor, reconcile — itens 1427–1446)

- **1427. Q3-1 — `vsrEnabled` é o id 5 (ARF) presente E activo no mapa de efeitos.** Lido em 3 sítios independentes (retarget, reconcile, log final). *(A / CONFIRMAR / 100% — R50-Q3.md)*
- **1428. Q3-2 — Bloco default-PVSR do reconcile: frame-gen activo + mapa A vazio + ARF ausente → default sob a chave 12 (PFG).** Cauda `{preset = 21, factor = 0.5f, 0, 0, 2, 1}`; guarda `+0xe1 != 0` (frame-gen activo). *(A / CONFIRMAR / 100% — R50-Q3.md)*
- **1429. Q3-3 — `0x1285a0` preenche o tamanho de saída VSR da entrada ARF em +0x2a8 (largura) e +0x2ac (altura).** Defeito 3840×2160 quando o seleccionado é 0×0. *(A / CONFIRMAR / 100% — R50-Q3.md)*
- **1430. Q3-4 — Log `"VSR post-process output size"`: requested, init e selected são três pares distintos.** *(B / CONFIRMAR / 100% — R50-Q3.md)*
- **1431. Q3-5 — O dispatch de presets do reconcile: quem chega ao builder e quem falha.** Bitmask `0x810d2` com os bits {1, 4, 6, 7, 12, 19} — o id 19 (VKL) É aceite no mapa local de stages. *(A / DESCOBRIR / 100% — R50-Q3.md)*
- **1432. Q3-6 — O conversor efeito→preset `0x123c50`: tabela completa verificada em asm.** 0→22, 1→0/2, 2→0/13+default, 3→0, 4→1, 5→nada, 6→6, 7→5, 8→7, 15→17, 18→19, 20→flags, 9/10/11/12/13/14/16/17/19/21/22→`"Invalid Effect in JSON"` (código 6). *(A / DESCOBRIR / 100% — R50-Q3.md)*
- **1433. Q3-7 (parcial) — CONTRADIÇÃO ABERTA: EC (7) → preset 5, mas o dispatch rejeita o preset 5.** O conversor mapeia EC (7) → preset 5, mas o dispatch do reconcile rejeita o preset 5 (`"Effect not yet implemented"`, código 2). A contradição está provada no binário; a resolução é DESCONHECIDA (resolveria a lista de efeitos ao vivo enviada pela UI ou o chamador do reconcile e o tratamento do código 2). *(A / DESCOBRIR / 40% — R50-Q3.md)*
- **1434. Q3-8 — Builder `0x143190`: exactamente 9 ids com construtor; PFG e PBG criam o mesmo stage `"Transfer"`.** Os 9 ids incluem 17 (VIG, via `0x141280`) e 19 (VKL). *(A / DESCOBRIR / 100% — R50-Q3.md)*
- **1435. Q3-9 — Transfer PFG/PBG: foreground e background são o MESMO nó `"Transfer"`, com payloads distintos (100% o nó; 60% os parâmetros fg/bg).** PFG (12) e PBG (13) diferem no id e no payload, não no nó; o Core não interpreta os parâmetros fg/bg (passa o payload ao feature); `foreground_intensity` é do RELIGHT, não do Transfer. *(A / DESCOBRIR / 100% nó, 60% parâmetros — R50-Q3.md)*
- **1436. Q3-10 — `0x140670` (criador de stage): exige output-layer/config não-nulo, cria stream CUDA, cria o nó, faz rebind.** *(B / DESCOBRIR / 100% — R50-Q3.md)*
- **1437. Q3-11 — `0x14dd90` (probe de frame generation): carrega NvCV `"VideoFrameGeneration"`; sem RTX o BP nunca entra.** *(B / DESCOBRIR / 100% — R50-Q3.md)*
- **1438. Q3-12 — `0x128380(map, id)` = "o mapa contém o id" (NÃO verifica enabled).** *(B / CONFIRMAR / 100% — R50-Q3.md)*
- **1439. Q3-13 — `0x144bf0(graphMgr, presetId)` = o preset existe (mapa de pós-processo OU vector de presets do stage).** *(B / CONFIRMAR / 100% — R50-Q3.md)*
- **1440. Q3-14 — O caminho de pós-processamento VSR do reconcile (registos desejados + config + ensure size).** Residual: o campo `0x100` dos registos desejados não foi interpretado. *(A / DESCOBRIR / 95% — R50-Q3.md)*
- **1441. Q3-15 — Desactivação do pós-processamento + log final do reconcile.** *(B / CONFIRMAR / 100% — R50-Q3.md)*
- **1442. Q3-16 — Layout da entrada de efeito (valor 0x2c0 B) e a entrada DEFAULT completa.** *(B / DESCOBRIR / 100% — R50-Q3.md)*
- **1443. Q3-17 — `0x1209d0` = find-or-insert (emplace) por id; `0x121000` = find; `0x120ca0` = insert.** *(C / CONFIRMAR / 95% — R50-Q3.md)*
- **1444. Q3-18 — Os 14 presets sem construtor: destino de cada um (alvo 1).** Cada um dos 14 tem o seu destino provado no binário (conversor + dispatch + builder + VSR); as expansões literais dos códigos não existem em nenhuma fonte consultada (JS obfuscado, `.node`, Core) — ficam DESCONHECIDAS. *(A / DESCOBRIR / 90% destinos; expansões DESCONHECIDAS — R50-Q3.md)*
- **1445. Q3-19 — `0x129510` (update de parâmetros sem rebuild) e `0x142390` (grafo de pós-processamento) — consolidados.** *(B / CONFIRMAR / 95% — R50-Q3.md)*
- **1446. Q3-20 — `0x129d00` (alias mapa A → mapa C) e `0x12d360` (FG Start Streaming) — consolidados.** Residual: a origem do preset 21 no mapa A para o alias (o conversor nunca insere a chave 21). *(C / CONFIRMAR / 100% — R50-Q3.md)*

**Itens 1337 e 1338 continuam parciais:** 1337 (destinos resolvidos, expansões literais DESCONHECIDAS); 1338 (nó provado o mesmo, parâmetros fg/bg no payload `.node`/JS por mapear).

---

## §5 — Q4 (caminho vivo, invocador `0x21fxxx`, F122, `0xffffe2b1` — itens 1447–1454)

- **1447. Q4-1a — O caminho VIVO não reutiliza o parser relight `0x18005f3a0` (item 1346 residual FECHADO).** O parser só existe no registo do `processMediaFile` (37 métodos NAPI, `0x180067fb0`); zero ocorrências de `'qualityMode'`/`'relight'` no handler vivo. *(A / CONFIRMAR / 100% — R50-Q4.md)*
- **1448. Q4-1b — O caminho vivo tem o seu PRÓPRIO bloco relight (6 chaves, struct de 0x58 B, sem `qualityMode`).** Caso 7 de 13 no handler `0x180051ca0`: lê só selectedHDRIFile, useHDRIasBG, specular_strength, vertical_fov, rotationAngle e intensity; struct +0x00 enabled, +0x04 useHDRIasBG, +0x08=1, +0x10 caminho HDRI, +0x38 rotationAngle, +0x40 vertical_fov, +0x48 specular_strength, +0x50 intensity. *(A / DESCOBRIR / 100% — R50-Q4.md)*
- **1449. Q4-1c — A cadeia viva completa: dispatcher → handler → estado com vtable → apply → `SetObject`.** Dispatcher `0x18005bae0` (despacho por `memcmp` do evento: EFFECT_UPDATE→kind 4, MULTIPLE_EFFECT_UPDATE→kind 5, VALIDATE_EFFECT_COMBINATION→kind 3, outros kinds 2/6/7/8/9/10/0xb/0xc); handler constrói um estado de 0x218 B com vtable cujo slot +0x18 é o apply `0x180057110`; o apply faz switch no kind (kind 4 percorre os efeitos e chama SetObject por efeito; relight kind 7 → flags 0x58); o wrapper `SetObject` `0x1800502e0` resolve `NVMXNCLT_SetObject` por GetProcAddress e só procede se o Core estiver carregado e inicializado (pré-cheque) ou se o effectId for 24/38/61. Residual: o sítio exacto do vcall do apply não foi cravado (só trace runtime o resolveria — A16). *(A / DESCOBRIR / 98% — R50-Q4.md)*
- **1450. Q4-1d — A tabela de registo: 37 métodos NAPI, cada um com o seu handler.** Em `0x180067fb0`, o par (`call 0x18006ec10`, `lea handler`, `call 0x18006eec0`) repete-se 37 vezes; o dispatcher CoreCommApi (`0x18005bae0`) e o parser de ficheiro (`0x18005f3a0`, processMediaFile) são dois registos distintos da mesma tabela, sem partilha de código. *(B / DESCOBRIR / 100% — R50-Q4.md)*
- **1451. Q4-2 — Invocador das 5 funções `0x21fxxx`: NEGATIVO PROVADO (item 1348 FECHADO, 100%, 5 vias).** Zero call/jmp/lea para as 5 lambdas (0x21f770/880/990/cb0/db0) na desmontagem de 577.528 linhas; zero ponteiros LE64 nos bytes da DLL; a página 0x18021f000 tem 45 referências a outros 40 endereços mas zero às 5; o load config lido directamente dá GuardCFFunctionTable=0 / Count=0 / Flags=0x100 (a tabela de 1.642 RVAs não é o CFG guard); a tabela não é referenciada por nada nem é uma tabela de funções (só 160/1.642 entradas são inícios de função). *(A / DESCOBRIR / 100% — R50-Q4.md)*
- **1452. Q4-3a — Chamadores de F122 (`0x122460`) + preenchimento de w/h/fps.** 3 chamadores: (a) `0x12b5b0`, que constrói o formato a partir de w/h explícitos (força +0x00=1, fps de obj+0x288/0x28c ou defeito 30/1), chamado 2× por `0x12b070`; (b) `0x12cd70`, que recebe o formato de fora, valida w/h, tranca o mutex da sessão e, em sucesso, encadeia `0x12ec50`; (c) `0x12ec50`, que preenche w/h a partir de obj+0x8fc/0x8f8 e fps a partir de obj+0x0c/0x10 (defeitos 30/1), copia o formato preenchido de volta para obj+0x80, garante uma imagem BGRA em CPU em obj+0x880 e monta um desc48 para `0x122370`. *(A / DESCOBRIR / 100% — R50-Q4.md)*
- **1453. Q4-3b — Campo +0x00 do formato externo: valor 1, único escritor, leitores mapeados.** O primeiro dword do formato externo só é escrito num sítio — `0x12b5b0` força-o a 1 quando constrói o formato a partir de w/h explícitos — e é testado em 9 sítios (7× `== 0` no F122, no `0x122eb0`/`0x123c50` e no reconcile; 2× `== 1` em `0x1286a0`); o F122 não o lê, só o copia para a sessão+0x108. Nome semântico DESCONHECIDO (resolveria PDB ou trace runtime — A16). *(B / DESCOBRIR / 100% mapa; nome DESCONHECIDO — R50-Q4.md)*
- **1454. Q4-4 — `0xffffe2b1` não é um selector OTA: é o erro de falha de aplicação de formato (estreitamento para a OTA, item 1392).** `0xffffe2b1` (−7503) é o erro devolvido quando o aplicador de formato F122 falha (em `0x12b5b0` e `0x12ec50`; `0x12b5b0` também o grava em obj+0x2b4 com obj+0x2b0=3); `0xffffe2af` é a falha do NvCVImage_Create no mesmo caminho; `0xffffe2a7` é outro código da mesma família comparado em `0x7d800`. *(B / DESCOBRIR / 90% — R50-Q4.md)*

**Nota de endereços (C479):** a R49 escreveu os endereços `.node` com um zero a mais (`0x1800051ca0`, `0x180005f3a0`, `0x1800067fb0`, `0x180069446`, `0x180069472`); os correctos são `0x180051ca0`, `0x18005f3a0`, `0x180067fb0`, `0x18069446`, `0x18069472`. O briefing da R50 herdou o erro.

---

## §6 — OLHOS (fio contínuo: código 1, wstring, f4/f5, snapshot, desvio +4 — itens 1455–1478)

- **1455. OL-1 — A wstring `0x1802ac0d0` é `L"NVIDIA Broadcast"`, inicializada no arranque; não há escritor pós-Init.** Inicializada pelo thunk `0x1490` via `0x10bc0` (`std::wstring::assign`); as únicas 8 referências são thunk de init, leituras como agulha de `find` (`0x9d67e`, `0xa015b`/`0xa016d`, `0xa1906`/`0xa1915`) e dtor. Usada como agulha em `NvAFXPLUGIN_GetNextBestEndpoint` (`0xa1260`). *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1456. OL-2 — Há DEZ wstrings `L"NVIDIA Broadcast"` e SEIS cópias do hash; só a 6.ª cópia do hash é lida.** Dez wstrings em passo 0x20 (`0xac0d0`…`0xac1f0`); 5 cópias do hash em `0xac000/0xac050/0xac070/0xac090/0xac0b0` (sem leitores vivos — só init + dtor) + a 6.ª em `0x1802ad680` (lida em `0x19b15e`, passada como chave ao descodificador). *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1457. OL-5 — `0x19b020` (carregador) + `0x19baa0` (descodificador da config: SUB nas pares, XOR nas ímpares).** O carregador verifica a existência do ficheiro, bloqueia o mutex, lê-o e chama o descodificador com a chave de 64 chars; o descodificador faz parse do texto à procura de `"START_EFFECT"`. Um só codec para tudo o que é ofuscado (config JSON + nomes das SHMs). *(A / CONFIRMAR / 100% — R50-OLHOS.md)*
- **1458. OL-6 — f4 = numerador, f5 = denominador do fps (item 1367 FECHADO a 100%).** `AvgTimePerFrame = 10000000 / (f4/f5)` (se `f5==0`, defeito `0x51615` = 333333); o fps viaja como fracção (num/den), formato DirectShow `AvgTimePerFrame`. *(B / CONFIRMAR / 100% — R50-OLHOS.md)*
- **1459. OL-7 — Bónus de `0xc330`: defaults e a tabela de 12 resoluções (idêntica nos dois binários).** Defaults em erro: 640×360, intervalo 333333; tabela de 12 pares (w,h) em `0x1800591d0` (vcam) = `0x180264d40` (Core): 3840×2160, 2560×1440, 1920×1080, 1440×1080, 1280×960, 1280×720, 1024×768, 1024×576, 960×720, 960×540, 640×480, 640×360. *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1460. OL-9 — Init `0x163d0` (vcam): abre 4 SHMs, faz o snapshot, valida 3 gates.** Abre SHM #1 (GUID) → +0x1990/+0x1998, vista +0x1960; SHM #3 (nome decodificado #1) → +0x1980/+0x1988; objecto `0x14b40` (nome #2) → +0x19a0; bloco Output Bridge (nome #3) → +0x19a8/+0x19b0, vista +0x19b8, PID em +0x19c0. Snapshot: `memcpy(singleton+0x88, header, 0x18d8)` se tamanho == 0x18d8. Gates: snapshot+0x18 == `0x1898`, singleton+0x1940 == `0x14`, snapshot+0x0 == magia `0x7a28635c`. *(A / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1461. OL-10 — A cauda do header: as 3 strings de 36 chars são NOMES DE SHM CODIFICADOS, descodificados no Init.** São header+0x184c, +0x1870, +0x1894 (a R49 confundiu offsets do singleton com offsets do header — C485); cada uma é descodificada por `0x1c670` com a chave de 23 chars `"8257aa14f57b434a6b2a98c"` (primeiros 23 chars do hash/chave) e guardada por `0x15700` (move-assign) em singleton+0x8, +0x48, +0x68. *(A / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1462. OL-12 — O descodificador da vcam `0x1c670`: SUB nas pares, XOR nas ímpares (o mesmo codec da config).** O wrapper `0x1cef0` passa sempre flag=1 → SUB nas pares, XOR nas ímpares — exactamente o codec do descodificador da config do Core (`0x19baa0`) e da reconciliação R49 PERGUNTAS 1293. Um só codec para tudo, com um bit de direcção (flag 0 = codificar, flag 1 = descodificar). *(A / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1463. OL-13 — `CopyFromSharedSurface` (`0x159a0`): a fonte dos frames é a SHM de frames (SHM#3), com seqlock por frame.** Guardas (singleton+0x0 != 0, vista não-NULL, tamanho mapeado == `nFrames * bytesPerFrame`, bpp == 0x20); `frameIndex = header+0x18c0` validado 0..2; seqlock em header+0x18c8+frameIndex*4, lido antes e depois, aceita se par e igual, até 2 tentativas; param_4==0x20 → memcpy ou flip vertical; param_4==0x18 → conversão 4→3 bytes/píxel. *(A / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1464. OL-14 — Não há leitores pós-Init do snapshot (+0x88).** As únicas referências fora do Init são a critical section do objecto FILTER (`0x7f18`); os pós-Init usam +0x1960 (live header), +0x18c4, +0x1970/+0x1978, +0x1990/+0x1998/+0x1980/+0x1988/+0x19b0/+0x19b8/+0x19c0 — nunca +0x88 nem as strings +0x8/+0x48/+0x68. *(B / CONFIRMAR / 95% — R50-OLHOS.md)*
- **1465. OL-15 — O produtor do Core `0x211200` ("Output Bridge Shared Memory Producer Initialize"): constrói o header completo.** Monta o header TODO em memória local (obj+0x18c0) e só no fim o copia para a SHM; ordem: template → nomes codificados → contadores → checksum → gate → cópia final. Cria SHM #1 (frames, `memset 0xff`) e SHM #2 (header, `memset 0`); magia `0x7a28635c`, tamanho `0x18d8`, CRC-32 → header+0x10, `header+0x18 = 0x1898`, `obj+0x3178 = 0x14`. *(A / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1466. OL-16 — O codificador do Core `0x19cd50`/`0x19c620`: ADD nas pares, XOR nas ímpares (inverso exacto do descodificador).** O wrapper `0x19cd50` passa flag **0** (a vcam passa 1); o codec é o mesmo nos dois binários (`0x1c670` na vcam, `0x19c620` no Core) e o mesmo da config (`0x19baa0`). *(A / CONFIRMAR / 100% — R50-OLHOS.md)*
- **1467. OL-17 — O header tem um CRC-32 em +0x10 (polinómio 0x04C11DB7), sobre a parte estática.** `0x214500` constrói a tabela de 256 entradas por lazy-init thread-safe; o chamador (`0x211200`) passa `(seed, header+0x20, 0x1898)` e guarda `~resultado` em header+0x10. Cobertura: header+0x20..+0x18b8 (0x1898 B) — tudo EXCEPTO os primeiros 0x20 B e os últimos 0x20 B (frameIndex + seqlocks). O seed exacto (0xFFFFFFFF) é inferido, não provado byte a byte. *(B / DESCOBRIR / 95% — R50-OLHOS.md)*
- **1468. OL-18 (parcial) — Os 8 B opacos (+0x10/+0x14 de cada entrada de 24 B): a vcam copia-os, nunca os lê; o escritor está a montante de `0x20c050`.** `0x20c050` NÃO tem chamadores directos no Core — é alcançado por ponteiro de função/vtable ou por outro módulo. Resolver: encontrar o chamador de `0x20c050` (vtable do objecto de sessão ou caminho `.node` → NVMXNCLT_*) e descompilar o construtor do descritor de formato; ou trace live (A16). *(D / DESCOBRIR / DESCONHECIDO — R50-OLHOS.md)*
- **1469. OL-19 (parcial) — Hipótese: +0x8/+0xC de cada entrada são fps numerador/denominador dessa resolução.** Só o formato do log "AxB @ CxD" a sustenta; falta o construtor do descritor (mesmo resolver que OL-18). *(C / DESCOBRIR / 60% — R50-OLHOS.md)*
- **1470. OL-20 — O produtor do código 1 NÃO EXISTE (item 1360 RESOLVIDO como negativo, 100%).** Enumeração exaustiva de todos os escritores do slot de notificação (bloco+0x8): notificador do Core `0x214e50` com exactamente 4 call sites, todos código 2; notificador da vcam `0x17960` com 2, ambos código 2; nenhuma escrita imediata de 1 ou 2 em nenhum slot +0x8 em nenhum dos dois binários; MCP.exe não participa (só WINHTTP/WINTRUST/CRYPT32/SHELL32/SHLWAPI/KERNEL32/dbghelp, zero strings de SHM); `.node` não implementa SHM (só LoadLibrary do Core); Electron genérico; a notificação à célula LOCAL (obj+0x32b4) está morta na prática (contador de watchers nunca incrementado nem lido); o wrapper `0x210890` não tem chamadores (código morto). O ramo `slot == 1` do monitor é defensivo/vestigial. *(A / DESCOBRIR / 100% estático — R50-OLHOS.md)*
- **1471. OL-21 — O notificador do Core `0x214e50` é gémeo do da vcam `0x17960` (mesma forma, mesmo protocolo).** `(rcx=bloco+4, edx=código)`: lock mutex B; se watcherCount == 0 → fast-path sem escrever; senão `lock cmpxchg` do código em bloco+0x8 com backoff (pause / SwitchToThread / Sleep, deadline por QPC). O monitor consome com o padrão simétrico. Mailbox de 1 slot com 2 mutexes. *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1472. OL-22 — O GUID `9279cdca-...` é o nome da SHM do header nos DOIS lados; o `.node` carrega a chave completa.** Literal em `0x180265cd8` (Core), referenciado uma vez (`0x20f4ae`, ctor `0x20f160`); o `.node` contém a chave completa de 64 chars `8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd`. O nome da SHM do header é FIXO (GUID literal); os outros 3 nomes são gerados por sessão e viajam codificados no header. *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1473. OL-24 — A tabela de 12 resoluções é IDÊNTICA no Core e na vcam; o Core valida (w,h) contra ela.** Core `0x180264d40` = vcam `0x1800591d0`; `0x20c050` varre-a (máx. 12 iterações); sem match → "Unsupported resolution for Video Virtual Device Output Bridge Initialize", erro −0x25d. *(B / CONFIRMAR / 100% — R50-OLHOS.md)*
- **1474. OL-25 — `0x20c050` ("Video Virtual Device Output Bridge Initialize"): valida o descritor e instancia o produtor.** Valida param_2 (`*param_2 == 2`, `param_2[1] == 1`, `param_2[3] >= 1`, `param_2[4] >= 1`, `param_2[5]−1 <= 0x1f`); valida (w,h) contra a tabela de 12; chama `0x20bf30`; se o objecto OB é NULL, aloca 0x3b30 B e constrói-o via `0x20f160`; `memcpy(template, param_2+2, 0x1838)` — o template do header É o descritor a partir do seu offset +0x8; chama `0x211200`; em sucesso, `*(param_1+0x1850) = 1`. Sem chamadores directos no Core. *(B / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1475. OL-26 — A SHM de frames nasce com 0xFF; a SHM do header nasce com 0x00.** 0xFF é o "branco" em BGRA — se o consumidor ler antes do primeiro frame real, vê branco e não lixo; o header a zeros garante que nenhum campo arranca com lixo. *(C / DESCOBRIR / 100% — R50-OLHOS.md)*
- **1476. OL-27 (parcial) — Seguimento: a classe do objecto `0x14b40` (vcam +0x19a0, nome = cauda #2 descodificada) continua por identificar.** Criado em `0x163d0` por `0x14b40(obj 0x28 B, 1, &nome, 0, −0x40000000, 0, &local, 1)`; usado pós-Init em `0x17299` (refcount com lock). Não é `shared_memory_object` nem `mapped_region`. Resolver: descompilar `0x14b40` + `0x17280` e comparar com os ctors do Boost.Interprocess. *(D / DESCOBRIR / DESCONHECIDO — R50-OLHOS.md)*
- **1477. OL-28 (parcial) — Seguimento: a vcam verifica o CRC-32 do header em algum lado?** O Core escreve o CRC-32 em header+0x10; nas funções da vcam descompiladas até agora não há nenhuma chamada a uma função de CRC nem leitura de header+0x10. Resolver: procurar na vcam a tabela/polynomial CRC-32 e ver quem a chama; ou aceitar que o CRC é escrito mas nunca verificado (write-only). *(D / DESCOBRIR / DESCONHECIDO — R50-OLHOS.md)*
- **1478. OL-29 — Bónus: o validador do Core `0x297d0` e o descritor de buffer {ptr, size, flag, edx, r8d}.** Valida dois descritores de 0x20 B (um em `obj + esi*0x20 + 0x3190`, outro em `obj+0x31d0`), cada um `{ptr@+0x0, size@+0x8 (dword), flag@+0xc (==1), edx@+0x10, r8d@+0x14}`, contra `(r14*r15*4 == size)` (w*h*4 = bytes do frame). Corrige a leitura anterior de "ponteiro do header em obj+0x3198": obj+0x3198 é o campo SIZE do descritor em +0x3190 (objectos diferentes, layouts diferentes). *(C / DESCOBRIR / 90% — R50-OLHOS.md)*

**Fechos:** item 1360 (negativo), item 1367 (100%), item 1356 corrigido (não há desvio — C486). **Item 1368 continua parcial** (resolvido excepto os 8 B opacos — OL-18 — e a hipótese fps — OL-19).

---

## §7 — GRAFO (GR-23…GR-40, 4/4 alvos — itens 1479–1496)

- **1479. GR-23 — `FrameConfig+0x68` é um DWORD sentinela sempre −1.** Copiado de fc0 para fc1 em `0x12b5b0` (`mov edx,[rdi+0x68]` → `[rcx+0x68]`); o único escritor é o ctor de fc0 (`−1` literal). O significado semântico continua DESCONHECIDO (resolver: seguir o caminho `.node` ou observar o valor em trace). *(B / DESCOBRIR / 90% — R50-GRAFO.md)*
- **1480. GR-24 — `+0x80/+0x88` são dead loads em `0x7d800`.** `mov [rsp+0x60], rcx` / `mov [rsp+0x68], rdx` em `0x7d800` — valores em stack NUNCA lidos; são restos de código (símbolo `0x7d800` desconhecido). *(B / DESCOBRIR / 100% — R50-GRAFO.md)*
- **1481. GR-25 — O mapa está sempre vazio.** A "leitura" `0x1a740` é range-INSERT, não find — o mapa é um `std::unordered_map` vazio; os branches de "mapa não-vazio" em `0x12b5b0` são mortos. *(B / DESCOBRIR / 100% — R50-GRAFO.md)*
- **1482. GR-26 — `0x71af0` (dispatch) devolve valor NAPI; `0x71b50` (fire-and-forget) devolve sempre `napi_ok`.** *(B / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1483. GR-27 — `0x577a0` é o copy-ctor do descriptor (0x12c B).** Copia todos os campos relevantes do descriptor (incl. os ponteiros de strings e os metadados) sem validação de bounds. *(B / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1484. GR-28 — `0x876c0` é o copy-assign do descriptor.** Copia todos os campos com assignments sequenciais; não há free/swap de strings (move-assign semantics). *(B / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1485. GR-29 — A tabela de funções do `.node` tem exactamente 3 entradas (ctor, dtor, copy-ctor).** O mapa de funções é fixo: o ctor, o dtor e o copy-ctor do descriptor. *(B / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1486. GR-30 — O dispatcher `0x5d000` do `.node`: 3 níveis de despacho.** `0x5d000` despacha por tipo de operação (efeito vs. configuração) e por modo (eye contact vs. outros); os 3 níveis são: dispatcher principal → handler por efeito → handler por modo. *(A / DESCOBRIR / 100% — R50-GRAFO.md)*
- **1487. GR-31 — A tabela de métodos NAPI do `.node` tem exactamente 37 entradas.** A lista de 37 métodos registados em `0x180067fb0` é a lista completa — nenhum método adicional existe fora da tabela. *(B / DESCOBRIR / 100% — R50-GRAFO.md)*
- **1488. GR-32 — O vtable do estado do handler vivo: slot +0x18 é o apply `0x180057110`.** O estado de 0x218 B tem uma vtable com o apply no slot +0x18; o apply faz o switch no kind (kind 4 → SetObject por efeito; relight kind 7 → flags 0x58). *(A / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1489. GR-33 — O wrapper `SetObject` `0x1800502e0`: resolve `NVMXNCLT_SetObject` por GetProcAddress e só procede se o Core estiver carregado e inicializado.** Pré-cheque (carregado + inicializado) ou effectId 24/38/61; relight kind 7 → flags 0x58. *(B / DESCOBRIR / 100% — R50-GRAFO.md)*
- **1490. GR-34 — Mode 21 = `STREAMING_MEDIUM`; strength 0.5 ∈ [0,1]; modelType 0 Low / 1 Medium (defeito) / 2 High; multiplier 2 hardcoded.** *(A / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1491. GR-35 — O descriptor de efeito: layout completo (0x12c B).** Campos mapeados: id, nome, tipo, parâmetros, flags; `descriptor+0x08 = 3` (papel por fechar) e `descriptor+0x128 = −1` em eyeContact (papel por fechar); tensão de packing 0x80 vs 0x90 por fechar. *(B / DESCOBRIR / 90% — R50-GRAFO.md)*
- **1492. GR-36 — `0x88c80` é o apply do grafo em duas fases (idle vs. in-flight).** Gates: −47, −45, −40, −7514, −901; fase idle (sem grafo activo) vs. fase in-flight (grafo a correr); cada fase tem o seu caminho de aplicação de parâmetros. *(B / DESCOBRIR / 95% — R50-GRAFO.md)*
- **1493. GR-37 — `0x8d060` é a tabela código→máscara (17 códigos).** Cada código de erro do grafo tem uma máscara de bits associada; a tabela tem exactamente 17 entradas. *(B / DESCOBRIR / 90% — R50-GRAFO.md)*
- **1494. GR-38 — `0x8f610`/`0x90f60`/`0x74ba0`/`0x88290`: interiores por fechar (C/GRAFO-16).** Os 4 helpers do grafo têm os interiores mapeados só na superfície; o interior completo (o que cada um faz com os buffers) continua por fechar. *(C / CONFIRMAR / 100% superfície — R50-GRAFO.md)*
- **1495. GR-39 — `0x12b5b0` propaga o sentinela −1 e constrói o formato a partir de w/h explícitos.** Força +0x00=1; fps de obj+0x288/0x28c ou defeito 30/1; chamado 2× por `0x12b070`. *(B / DESCOBRIR / 90% — R50-GRAFO.md)*
- **1496. GR-40 — O grafo tem DUAS filas (combinações + frames); o atraso de 1 frame no PIP é estrutural e intencional.** *(B / DESCOBRIR / 100% — R50-GRAFO.md)*

**Item 1373 continua parcial** (GR-23: sentinela −1 provado; significado semântico de `+0x68` DESCONHECIDO).

---

## §8 — OTA (App cycle, `0xffffe2b1`, CNVAppPhase, TLS 19 — itens 1497–1507)

- **1497. OTA-1 — `0xffffe2b1` (−7503) NÃO é `NvCV_Status` (item 1392 estreitado; nome exacto DESCONHECIDO).** Docs públicos: `NVCV_SUCCESS = 0`; a família `0xFFFFE2xx` (−7516…−7502) está fora do enum por três ordens de grandeza; o mapeamento por offset da R49 (`SUCCESS = 0xFFFFE2B6`) está ERRADO (C492). O nome exacto não está nos docs públicos nem como string no binário local; a tabela de strings está na DLL Maxine carregada em runtime (A8). *(B / DESCOBRIR / 85% — R50-OTA.md)*
- **1498. OTA-2 — `0x10165650` é `CNVDiskSpaceConstraint::InvokeCheck`, NÃO `PerformSteps` (C496).** *(B / DESCOBRIR / 100% — R50-OTA.md)*
- **1499. OTA-3 — `0x101622a0` é um helper de avaliação de constraints, NÃO o executor de topo (C497).** *(B / DESCOBRIR / 85% — R50-OTA.md)*
- **1500. OTA-4 — A cadeia SFX completa: `DllGetClassObject` → `CreateInstance(IID_INVInstallManager2)` → `PerformSteps`.** *(B / DESCOBRIR / 85% — R50-OTA.md)*
- **1501. OTA-5 — `PerformSteps` (`INVInstallManager2 +0x2c`) é a entrada COM de topo, chamada pelo `setup.exe`.** *(B / CONFIRMAR / 90% — R50-OTA.md)*
- **1502. OTA-6 — O CLSID do `setup.exe` é ofuscado/DESCONHECIDO.** *(B / DESCOBRIR / 95% — R50-OTA.md)*
- **1503. OTA-7 — CNVAppPhase: lista IDL completa a 100% (item 1395 FECHADO).** TYPELIB `NVI2Lib`, 300 typeinfos; CLSID `{4054f488-ce92-4a62-9c65-710aa58d617e}`; `NVAppFlags` NOWAIT=1, DISASSOCIATE=2, NOELEVATE=4; 29 enums. *(B / CONFIRMAR / 100% — R50-OTA.md)*
- **1504. OTA-8 — Campo `+0x78` = `Flags` (90%, defeito 3 = NOWAIT|DISASSOCIATE).** *(B / CONFIRMAR / 90% — R50-OTA.md)*
- **1505. OTA-9 — TLS 19: o acessor `0x18011dd90` é o thunk de `NvVFX_CudaStreamCreate` (100%).** *(B / DESCOBRIR / 100% — R50-OTA.md)*
- **1506. OTA-10 — Códigos de retorno do basic-init fechados {0, 1, 2, 46}; sem 19.** *(B / CONFIRMAR / 100% — R50-OTA.md)*
- **1507. OTA-11 — A hipótese "19 via o acessor" está REFUTADA (C498); o "escritor do estado TLS 19" como formulado não existe no binário local.** Os 19 reais são o índice de formato `Y216` e um valor de estado `+0x10`. *(C / DESCOBRIR / 85% — R50-OTA.md)*

**Fecho do item 1395** (CNVAppPhase IDL completa). **Itens 1392 e 1396 continuam parciais:** 1392 (provado não-`NvCV_Status`; nome exacto DESCONHECIDO); 1396 (acessor nomeado; códigos de retorno fechados; "escritor do TLS 19" como formulado não existe no binário local). Residual do item 1395: a trace do acessor COM de `Flags` (+0x78) — alvo R51.

---

## §9 — PERGUNTAS (PQ-L1/L2/L3 — itens 1508–1510)

- **1508. PQ-1 — A segunda chave global é o alfabeto Base64 (PQ-L1, 100%).** Tabela do codificador `.node` `0x81c60` (576 B) + descodificador Boost `binary_from_base64` (tabela reversa `0x12a150`, wrapper `0x4dd00`, entrada `imageBase64`); snapshots/frames vão para a UI como `"data:image/bmp;base64,…"`; o `std::string` global é morto nos dois binários; no Core não há maquinaria Base64. *(B / DESCOBRIR / 100% — R50-PERGUNTAS.md)*
- **1509. PQ-2 — `0x9bcb0` NÃO é um descodificador — é o CODIFICADOR (PQ-L2, 100%).** ADD-par/XOR-ímpar, inverso exacto do descodificador SUB-par/XOR-ímpar; serializa o DOM e grava o `.bin` (round-trip byte a byte nos dois ficheiros, 24.576 B e 452 B); um só chamador `0x99090`; sem gémeo no Core. *(B / DESCOBRIR / 100% — R50-PERGUNTAS.md)*
- **1510. PQ-3 — O carimbo é o nlohmann/json 3.11.2 (PQ-L3, 100%).** SHA-1 de `"JSON for Modern C++"` verificado localmente; `Value` `0x6c790` é o construtor de `json_value(value_t)` (0..9); 2 gémeos no Core. *(B / DESCOBRIR / 100% — R50-PERGUNTAS.md)*

---

## §10 — RING (probe, metadados, GUIDs, reversão Get/Set — itens 1511–1530)

- **1511. RG-1 — `0xdb810` é o classificador de extensão (.mp4→0, .m4a→1, .mp3→2, .wav→3), NÃO o probe (C504).** O probe real é `0xc3bf0`. *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1512. RG-2 — `0xc3bf0` é o probe real de ficheiro (magic + extensão + tamanho).** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1513. RG-3 — `0xdac30` = `extractStreamMetadata` (structs vídeo 40 B / áudio 20 B, todos os GUIDs MF identificados).** *(A / DESCOBRIR / 100% — R50-RING.md)*
- **1514. RG-4 (parcial) — `0xdc8a0` = andador de caixas MP4 (detector de fragmentado); `0xdcb60` = leitor de cabeçalho de caixa.** O interior do andador (o que faz com cada caixa) continua por fechar. *(C / DESCOBRIR / 60% — R50-RING.md)*
- **1515. RG-5 — `0xda6b0` = formatador HRESULT (mensagem + código).** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1516. RG-6 — `0xcfbd0` = matriz codec×extensão (ordem dos args corrigida, C505).** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1517. RG-7 — Tabela de 15 potências-de-dois confirmada (2…262144, expoentes {1,2,3,5,6,7,8,9,12,13,14,15,16,17,18}).** *(C / DESCOBRIR / 100% — R50-RING.md)*
- **1518. RG-8 — Cadeia `NVMXNCLT_GetObject` → `0x592b0` → `0x2fce0`/`0x2dab0` (opcodes 0x1b/0x30).** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1519. RG-9 — `0x88470` + `0x88370`: resolução de tipo de processador em dois níveis (defeito 1).** *(B / DESCOBRIR / 100% estrutura; 85% interpretação — R50-RING.md)*
- **1520. RG-10 — Spin global `0x78898` = `dwNumberOfProcessors` em cache (limiar 32/0, escada de backoff, timeout em µs, tecto de 5 min).** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1521. RG-11 — GUID `0x5bd20` = AMPROPSETID_Pin `{9B00F101-1567-11D1-B3F1-00AA003761C5}` (95%).** *(B / DESCOBRIR / 95% — R50-RING.md)*
- **1522. RG-12 — GUID `0x5bd30` = PIN_CATEGORY_CAPTURE `{FB6C4281-0353-11D1-905F-0000C0CC16BA}` (85%).** *(B / DESCOBRIR / 85% — R50-RING.md)*
- **1523. RG-13 (parcial) — Os 15 efeitos e o significado do tipo de processador 1 — por fechar.** *(C / DESCOBRIR / 70% — R50-RING.md)*
- **1524. RG-14 — `0xdb810` re-caracterizado (ver RG-1): o classificador de extensão e o seu papel na cadeia de abertura.** *(B / DESCOBRIR / 100% — R50-RING.md)*
- **1525. RG-15 — `0xdc8a0`/`0xdcb60`: o andador de caixas e o leitor de cabeçalho no caminho de abertura MP4 (95%).** *(A / DESCOBRIR / 95% — R50-RING.md)*
- **1526. RG-16 (parcial) — Produtor do código 1 NÃO encontrado (0%).** O helper `0x17960` só tem 2 chamadores, ambos código 2; o produtor provável está fora das DLLs (exe principal via `.node`). Resolver: extrair `NVIDIA Broadcast.exe` / `NvBroadcastBackendComm.node` do instalador local e procurar o escritor do slot. *(D / DESCOBRIR / 0% — R50-RING.md)*
- **1527. RG-17 — IAMStreamConfig: a ordem oficial é Set-antes-de-Get (SetFormat slot 3, GetFormat slot 4) — REVERSÃO da R49 (C506).** Provado em x64 e x86; a R49 tinha lido ao contrário. *(B / CONFIRMAR / 95% — R50-RING.md)*
- **1528. RG-18 — IAMVideoControl: a ordem oficial é Set-antes-de-Get (mesma reversão).** *(B / CONFIRMAR / 95% — R50-RING.md)*
- **1529. RG-19 — A entrada R49-RI-6 do checklist fica SUPERADA: não há troca Get/Set — as vtables estão CORRECTAS segundo a definição oficial.** *(A / CONFIRMAR / 100% — R50-RING.md)*
- **1530. RG-20 — O anel de 3 slots: produtor `0x211200`, consumidor `CopyFromSharedSurface` `0x159a0`, seqlock por frame, CRC-32 no header — cadeia completa do anel (100%).** *(B / CONFIRMAR / 100% — R50-RING.md)*

**Código 1 continua sem produtor** (RG-16, 0%) — consistente com o negativo OLHOS (OL-20): nenhum produtor existe no payload das DLLs.

---

## §11 — Correções (C475–C506)

| # | Alvo | Correcção |
|---|------|-----------|
| C475 | item 1335 (Q2) | `notif+0x10` NÃO é um contador de tipo — é o `sizeof` do payload tal como é passado a `CoreNotify` (struct inline → tamanho; ponteiro → 8; NULL → 0). |
| C476 | item 1335 (Q2) | Para o tipo 6, X = 8 = `sizeof(void*)` porque o payload é um ponteiro para a struct de 0x38 B — não é um "código de tamanho 8". |
| C477 | item 1335 (Q2) | O wrapper `0x18003fdf0` passa X intacto; o `.node` copia X para o envelope e nenhum builder/thunk o lê — X é só-de-escrita. |
| C478 | Q3 CC-5 (Q3) | O conversor `0x123c50` NÃO mapeia 5→nada por omissão — o id 5 (ARF) tem o seu próprio caminho (vsrEnabled) e não passa pelo conversor de presets. (CC-1..CC-4 do Q3 foram correcções internas da própria rodada a leituras iniciais não publicadas — não numeradas.) |
| C479 | item 1346 (Q4) | Os endereços `.node` da R49 têm um zero a mais: `0x1800051ca0`→`0x180051ca0`, `0x180005f3a0`→`0x18005f3a0`, `0x1800067fb0`→`0x180067fb0`, `0x180069446`→`0x18069446`, `0x180069472`→`0x18069472`. O briefing da R50 herdou o erro. |
| C480 | item 1346 (Q4) | O handler vivo NUNCA resolve `NVMXNCLT_SetObject` — a resolução vive no wrapper `0x1800502e0` (GetProcAddress), não no handler. |
| C481 | item 1346 (Q4) | Dois ramos do reconcile têm polaridade OPOSTA em +0x108: um testa `== 0`, o outro `== 1` — a R49 leu-os como iguais. |
| C482 | item 1356 (OLHOS) | NÃO há desvio de +4 em cbFormat/pbFormat: x64 cbFormat +0x48, pbFormat +0x50; a referência x86 da R49 estava errada. |
| C483 | item 1356 (OLHOS) | A 3.ª out-param de `0x161f0` é o bpp (0x20), não um "flag de formato". |
| C484 | item 1356 (OLHOS) | Não há mapas em +0x8/+0x48/+0x68 do singleton — são as strings dos nomes de SHM descodificados, não mapas. |
| C485 | item 1356 (OLHOS) | As 3 strings de 36 chars são header+0x184c/+0x1870/+0x1894 — a R49 confundiu offsets do singleton com offsets do header. |
| C486 | item 1356 (OLHOS) | A "validação hex" da R49 não existe — o codec é SUB-par/XOR-ímpar, sem validação de hex. |
| C487 | item 1373 (GRAFO) | `0x1a740` é range-INSERT, não find — o mapa está sempre vazio; os branches de "mapa não-vazio" em `0x12b5b0` são mortos. |
| C488 | item 1373 (GRAFO) | `FrameConfig+0x68` é um DWORD sentinela sempre −1 (único escritor: o ctor de fc0) — não é um "contador de frames". |
| C489 | item 1373 (GRAFO) | `+0x80/+0x88` são dead loads em `0x7d800` — valores em stack nunca lidos, restos de código. |
| C490 | item 1373 (GRAFO) | `0x71af0` devolve valor NAPI; `0x71b50` é fire-and-forget (sempre `napi_ok`) — a R49 tratou-os como gémeos. |
| C491 | item 1373 (GRAFO) | `0x577a0` = copy-ctor e `0x876c0` = copy-assign do descriptor (0x12c B) — a R49 tinha-os como "helpers desconhecidos". |
| C492 | item 1392 (OTA) | O mapeamento por offset da R49 (`SUCCESS = 0xFFFFE2B6`) está ERRADO — `NVCV_SUCCESS = 0` e a família `0xFFFFE2xx` está fora do enum por três ordens de grandeza; `0xffffe2b1` NÃO é `NvCV_Status`. |
| C493 | item 1393 (OTA) | `0x10165650` é `CNVDiskSpaceConstraint::InvokeCheck`, NÃO `PerformSteps`. |
| C494 | item 1393 (OTA) | `0x101622a0` é um helper de avaliação de constraints, NÃO o executor de topo. |
| C495 | item 1393 (OTA) | `PerformSteps` (`INVInstallManager2 +0x2c`) é a entrada COM de topo, chamada pelo `setup.exe` — a R49 tinha-o como "executor interno". |
| C496 | item 1393 (OTA) | O CLSID `{089538BF…}` é `INVPhaseFileActionSize`, NÃO o IID da fase App. |
| C497 | item 1393 (OTA) | O App IID da R49 estava errado — o CLSID correcto da fase App é `{4054f488-ce92-4a62-9c65-710aa58d617e}` (TYPELIB `NVI2Lib`). |
| C498 | item 1396 (OTA) | A hipótese "19 via o acessor" está REFUTADA — o acessor `0x18011dd90` é o thunk de `NvVFX_CudaStreamCreate`; os 19 reais são o índice de formato `Y216` e um valor de estado `+0x10`. |
| C499 | PQ-L2 (PERGUNTAS) | `0x9bcb0` NÃO é um descodificador — é o CODIFICADOR (ADD-par/XOR-ímpar). |
| C500 | PQ-L1 (PERGUNTAS) | A segunda chave global NÃO é um hash — é o alfabeto Base64 (tabela do codificador `.node` `0x81c60`). |
| C501 | PQ-L2 (PERGUNTAS) | Não há gémeo de `0x9bcb0` no Core — o codificador só existe no `.node`. |
| C502 | PQ-L3 (PERGUNTAS) | O carimbo NÃO é um "magic" próprio — é o nlohmann/json 3.11.2 (SHA-1 de `"JSON for Modern C++"`). |
| C503 | PQ-L3 (PERGUNTAS) | `Value` `0x6c790` é o construtor de `json_value(value_t)` (0..9), não um "parser genérico". |
| C504 | R49 RG-1 (RING) | `0xdb810` é o classificador de extensão (.mp4→0, .m4a→1, .mp3→2, .wav→3), NÃO o probe — o probe real é `0xc3bf0`. |
| C505 | R49 RG-1 (RING) | `0xcfbd0` (matriz codec×extensão): a ordem dos args da R49 estava invertida — o 1.º arg é o codec, o 2.º a extensão. |
| C506 | R49 RI-6 / item 1323 (RING) | NÃO há troca Get/Set — as vtables IAMStreamConfig e IAMVideoControl estão CORRECTAS segundo a definição oficial (Set-antes-de-Get: SetFormat slot 3, GetFormat slot 4), provado em x64 e x86; a R49 tinha lido isto ao contrário. A entrada R49-RI-6 do checklist fica SUPERADA pela R50-RG-19. |

---

## §12 — Checklist (65 entradas novas [ ], 0 por referência)

**KE (5):**

- [ ] **R50-KE-1 — Kernels 64 bits são código morto: só 3 launchers são chamados (todos `uchar BGRA32`); nenhum caminho host passa `NVCV_U16` + `NVCV_RGBA/BGRA`.** Tradução CPU: no nosso programa, o caminho 16 bits não existe — trabalhar sempre em 8 bits BGRA32; não gastar tempo a suportar RGBA64/BGRA64.
- [ ] **R50-KE-2 — Lançamento: registo de 49 pares (launcher, nome) em `0xece10`; `__cudaPushCallConfiguration` → stub → `cudaLaunchKernel`; bloco (32,2,1), gridX=(w+63)/64.** Tradução CPU: o nosso despachante por formato (420/422/444) segue o mesmo princípio — um selector por `+0x4c`, um launcher por formato, sem ramificação por frame.
- [ ] **R50-KE-3 — Matriz de conversão: FFmpeg `AVColorSpace` (709 defeito, FCC, 601, SMPTE 240M, 2020); studio-range 255/219 e 255/224; offsets {16, 128}.** Tradução CPU: usar a mesma matriz BT.601/BT.709 do FFmpeg no nosso conversor YUV→RGB — não inventar coeficientes.
- [ ] **R50-KE-4 — Despachante `0xbfdf0`: só por `+0x4c` (420/422/444); kernels só para ficheiros de vídeo, nunca para a câmara ao vivo.** Tradução CPU: o caminho vivo e o caminho de ficheiro são distintos no nosso programa também — não partilhar o despachante.
- [ ] **R50-KE-5 — `matRgb2Yuv` sem escritor no pacote: o host nunca escreve a matriz RGB→YUV; o leitor BGRA64 também é código morto.** Tradução CPU: não implementar o caminho inverso RGB→YUV por matriz global — se for preciso, calcular localmente.

**Q1 (5):**

- [ ] **R50-Q1-1 — `DeviceInfo+0x04`: 1 = MF, 2 = DShow; switch em `0x207d00`.** Tradução CPU: no nosso programa, distinguir a fonte (MF vs DShow) por um campo de tipo explícito, não por tentativa-erro.
- [ ] **R50-Q1-2 — Enumeração MF (`0x1eb750`): hash FNV-1a 64-bit do symbolic link para dedup.** Tradução CPU: usar o symbolic link (não o FriendlyName) como chave de identidade da câmara.
- [ ] **R50-Q1-3 — Enumeração DShow (`0x1e9b40`): dedup por symbolic link contra o tipo 1; sufixo `" (Unsupported)"` para duplicados.** Tradução CPU: quando a mesma câmara aparece nas duas APIs, mostrar uma só — marcar a duplicada como não suportada.
- [ ] **R50-Q1-4 — `CameraSourceReader : public IInputSource`, vtable `0x263fb0`, 0x1a0 B; lista embebida `+0x28` (counts, índice −100, vector, symlink seleccionado).** Tradução CPU: a nossa lista de câmaras deve guardar o symbolic link seleccionado e o índice, não só o nome.
- [ ] **R50-Q1-5 — IAT ole32 + OLEAUT32 ordinais 8/9 (VariantInit/VariantClear); ordinal 417 sem nome e sem chamadas.** Tradução CPU: nada a implementar — registo de que o ordinal 417 é morto.

**Q2 (3):**

- [ ] **R50-Q2-1 — `notif+0x10` = `sizeof` do payload tal como é passado a `CoreNotify` (struct inline → tamanho; ponteiro → 8; NULL → 0); tipo 6 → X = 8 = `sizeof(void*)`.** Tradução CPU: o nosso envelope de notificação deve carregar o tamanho do payload — o consumidor não o lê, mas o protocolo exige-o.
- [ ] **R50-Q2-2 — Pré-despacho `0x1800408d0`: só actua nos tipos 17, 18, 25 (carga alta); o tipo 6 sai imediatamente sem tocar no payload.** Tradução CPU: o nosso gancho de telemetria de carga alta deve filtrar por tipo antes de tocar no payload — nunca processar notificações de efeito no caminho de telemetria.
- [ ] **R50-Q2-3 — Registo de 0x30 B dos tipos 17/18/25: `{len, ptr}` mensagem, `message_size`, `status`, `message_type`, `message_duration`, `gpu_utilization` (double), `message_priority`; 7 propriedades JS.** Tradução CPU: a nossa telemetria de carga alta usa o mesmo registo (mensagem, tamanho, estado, tipo, duração, utilização, prioridade).

**Q3 (9):**

- [ ] **R50-Q3-1 — `vsrEnabled` = id 5 (ARF) presente E activo; lido em 3 sítios independentes.** Tradução CPU: o flag VSR é um id de efeito como os outros — não um booleano à parte.
- [ ] **R50-Q3-2 — Bloco default-PVSR: frame-gen activo + mapa A vazio + ARF ausente → default sob a chave 12 (PFG), cauda `{21, 0.5f, 0, 0, 2, 1}`.** Tradução CPU: quando o mapa de efeitos está vazio e o frame-gen está activo, inserir o default PVSR sob a chave do PFG.
- [ ] **R50-Q3-3 — `0x1285a0` preenche o tamanho de saída VSR (+0x2a8/+0x2ac); defeito 3840×2160.** Tradução CPU: o tamanho de saída VSR por defeito é 3840×2160 quando o seleccionado é 0×0.
- [ ] **R50-Q3-4 — Conversor efeito→preset `0x123c50`: tabela completa (0→22, 1→0/2, 2→0/13+default, 3→0, 4→1, 5→nada, 6→6, 7→5, 8→7, 15→17, 18→19, 20→flags; resto → `"Invalid Effect in JSON"` código 6).** Tradução CPU: a nossa tabela efeito→preset segue estes mapeamentos; efeitos sem preset devolvem o erro 6.
- [ ] **R50-Q3-5 — Builder `0x143190`: exactamente 9 ids com construtor; PFG e PBG criam o mesmo stage `"Transfer"`.** Tradução CPU: foreground e background são o mesmo stage — não duplicar o código de Transfer.
- [ ] **R50-Q3-6 — Transfer PFG/PBG: mesmo nó, payloads distintos; fg/bg vivem no payload `.node`/JS, não no Core; `foreground_intensity` é do RELIGHT.** Tradução CPU: os parâmetros fg/bg do Transfer viajam no payload da UI — o Core não os interpreta.
- [ ] **R50-Q3-7 — `0x140670` (criador de stage): exige output-layer/config não-nulo, cria stream CUDA, cria o nó, faz rebind.** Tradução CPU: a criação de stage exige config válida antes de alocar recursos.
- [ ] **R50-Q3-8 — `0x14dd90` (probe de frame generation): carrega NvCV `"VideoFrameGeneration"`; sem RTX o BP nunca entra.** Tradução CPU: o probe de frame-gen falha sem RTX — o nosso programa não tem este caminho.
- [ ] **R50-Q3-9 — Os 14 presets sem construtor têm destino provado; as expansões literais ficam DESCONHECIDAS.** Tradução CPU: registar os destinos dos 14 presets no nosso mapa; as expansões literais ficam por mapear na R51.

**Q4 (7):**

- [ ] **R50-Q4-1b — O caminho vivo tem o seu PRÓPRIO bloco relight (6 chaves, struct 0x58 B, sem `qualityMode`).** Tradução CPU: o relight vivo lê só selectedHDRIFile, useHDRIasBG, specular_strength, vertical_fov, rotationAngle e intensity — não há `qualityMode` no caminho vivo.
- [ ] **R50-Q4-1c — Cadeia viva: dispatcher `0x18005bae0` → handler `0x180051ca0` → estado com vtable (slot +0x18 = apply `0x180057110`) → wrapper `SetObject` `0x1800502e0`.** Tradução CPU: o nosso caminho vivo segue a mesma cadeia — dispatcher por evento, handler por kind, apply por vtable, SetObject por wrapper.
- [ ] **R50-Q4-1d — Tabela de registo: 37 métodos NAPI, cada um com o seu handler; dispatcher e parser de ficheiro são registos distintos, sem partilha de código.** Tradução CPU: registar os 37 métodos NAPI numa só tabela; não partilhar código entre o caminho vivo e o de ficheiro.
- [ ] **R50-Q4-2 — Invocador das 5 funções `0x21fxxx`: NEGATIVO PROVADO — não existe invocador; o load config dá GuardCFFunctionTable=0 / Count=0 / Flags=0x100.** Tradução CPU: as 5 lambdas são código morto — não as replicar; o CFG guard está desligado nesta build.
- [ ] **R50-Q4-3a — F122 (`0x122460`): 3 chamadores (`0x12b5b0`, `0x12cd70`, `0x12ec50`); preenchimento de w/h/fps com defeitos 30/1.** Tradução CPU: o aplicador de formato tem 3 chamadores — construir a partir de w/h explícitos, receber de fora, ou preencher a partir do objecto; fps por defeito 30/1.
- [ ] **R50-Q4-3b — Campo +0x00 do formato externo: valor 1, único escritor `0x12b5b0`, 9 sítios de teste (7× `== 0`, 2× `== 1`); nome semântico DESCONHECIDO.** Tradução CPU: o campo +0x00 é 1 quando o formato é construído a partir de w/h explícitos — registar o valor, o nome fica por fechar.
- [ ] **R50-Q4-4 — `0xffffe2b1` (−7503) é o erro de falha de aplicação de formato (F122); `0xffffe2af` é a falha do NvCVImage_Create; `0xffffe2a7` é outro código da mesma família.** Tradução CPU: usar estes códigos de erro no nosso aplicador de formato.

**OLHOS (9):**

- [ ] **R50-OL-1 — A wstring `0x1802ac0d0` é `L"NVIDIA Broadcast"`, inicializada no arranque; sem escritor pós-Init; usada como agulha em `NvAFXPLUGIN_GetNextBestEndpoint`.** Tradução CPU: o nome do produto é uma constante de arranque — nunca o reescrever em runtime.
- [ ] **R50-OL-2 — Dez wstrings `L"NVIDIA Broadcast"` e seis cópias do hash; só a 6.ª cópia do hash é lida (como chave do descodificador).** Tradução CPU: as cópias redundantes do hash são mortas — guardar uma só cópia da chave.
- [ ] **R50-OL-3 — Codec único: SUB-par/XOR-ímpar para descodificar (config JSON + nomes das SHMs), ADD-par/XOR-ímpar para codificar; um bit de direcção (flag 0 = codificar, 1 = descodificar).** Tradução CPU: o nosso codec de config usa o mesmo esquema SUB/XOR com flag de direcção.
- [ ] **R50-OL-4 — f4 = numerador, f5 = denominador do fps; `AvgTimePerFrame = 10000000/(f4/f5)`; defeito 333333 se f5==0.** Tradução CPU: o fps viaja como fracção num/den — calcular `AvgTimePerFrame` assim, com o defeito 333333.
- [ ] **R50-OL-5 — Tabela de 12 resoluções idêntica no Core e na vcam; o Core valida (w,h) contra ela; sem match → erro −0x25d.** Tradução CPU: validar a resolução contra a tabela de 12 antes de inicializar o output bridge.
- [ ] **R50-OL-6 — Header: magia `0x7a28635c`, tamanho `0x18d8`, CRC-32 em +0x10 (polinómio 0x04C11DB7) sobre header+0x20..+0x18b8; `header+0x18 = 0x1898`; `obj+0x3178 = 0x14`.** Tradução CPU: o nosso header de SHM usa a mesma estrutura — magia, tamanho, CRC-32, gate.
- [ ] **R50-OL-7 — A cauda do header são 3 nomes de SHM codificados (header+0x184c/+0x1870/+0x1894), descodificados no Init com a chave de 23 chars.** Tradução CPU: os nomes das SHMs viajam codificados no header — descodificá-los no Init, não os guardar em claro.
- [ ] **R50-OL-8 — `CopyFromSharedSurface` (`0x159a0`): lê os frames da SHM#3 com seqlock por frame (par e igual, até 2 tentativas); `frameIndex = header+0x18c0` validado 0..2.** Tradução CPU: o consumidor de frames usa seqlock por frame com 2 tentativas — nunca ler um frame a meio da escrita.
- [ ] **R50-OL-9 — Produtor do código 1 NÃO EXISTE: o notificador do Core tem 4 call sites (todos código 2), o da vcam tem 2 (ambos código 2); o ramo `slot==1` do monitor é vestigial.** Tradução CPU: não implementar o código 1 — o protocolo só usa o código 2.

**GRAFO (9):**

- [ ] **R50-GR-1 — `FrameConfig+0x68` é um DWORD sentinela sempre −1, propagado de fc0 para fc1 em `0x12b5b0`; significado semântico DESCONHECIDO.** Tradução CPU: propagar o sentinela −1 na cópia do FrameConfig; o significado fica por fechar.
- [ ] **R50-GR-2 — `+0x80/+0x88` são dead loads em `0x7d800` (valores em stack nunca lidos).** Tradução CPU: nada a implementar — restos de código.
- [ ] **R50-GR-3 — O mapa está sempre vazio (`0x1a740` é range-INSERT, não find); os branches de "mapa não-vazio" são mortos.** Tradução CPU: não implementar o caminho de mapa não-vazio — o mapa está sempre vazio nesta build.
- [ ] **R50-GR-4 — Mode 21 = `STREAMING_MEDIUM`; strength 0.5 ∈ [0,1]; modelType 0 Low / 1 Medium (defeito) / 2 High; multiplier 2 hardcoded.** Tradução CPU: usar estes valores por defeito no nosso grafo.
- [ ] **R50-GR-5 — `0x71af0` devolve valor NAPI; `0x71b50` é fire-and-forget (sempre `napi_ok`).** Tradução CPU: distinguir os métodos que devolvem valor dos fire-and-forget.
- [ ] **R50-GR-6 — `0x577a0` = copy-ctor e `0x876c0` = copy-assign do descriptor (0x12c B).** Tradução CPU: o descriptor copia-se por copy-ctor/copy-assign — não por memcpy.
- [ ] **R50-GR-7 — `0x88c80` é o apply do grafo em duas fases (idle vs. in-flight); gates −47/−45/−40/−1/−7514/−901.** Tradução CPU: o apply do grafo tem duas fases — idle e in-flight — com gates distintos.
- [ ] **R50-GR-8 — `0x8d060` é a tabela código→máscara (17 códigos).** Tradução CPU: mapear cada código de erro do grafo para a sua máscara de bits.
- [ ] **R50-GR-9 — O grafo tem DUAS filas (combinações + frames); o atraso de 1 frame no PIP é estrutural e intencional.** Tradução CPU: manter as duas filas separadas; o atraso de 1 frame é intencional, não um bug.

**OTA (5):**

- [ ] **R50-OTA-1 — `0xffffe2b1` NÃO é `NvCV_Status` (docs públicos: `NVCV_SUCCESS = 0`); o nome exacto continua DESCONHECIDO.** Tradução CPU: não mapear `0xffffe2b1` para o enum NvCV_Status — é um código interno do Core.
- [ ] **R50-OTA-2 — `0x10165650` é `CNVDiskSpaceConstraint::InvokeCheck`, NÃO `PerformSteps`; `0x101622a0` é um helper de avaliação de constraints.** Tradução CPU: o executor de topo não é nenhuma destas duas funções — é `PerformSteps`.
- [ ] **R50-OTA-3 — `PerformSteps` (`INVInstallManager2 +0x2c`) é a entrada COM de topo, chamada pelo `setup.exe`; cadeia SFX completa provada.** Tradução CPU: a entrada de topo do instalador é `PerformSteps` — não o `InvokeCheck` nem o helper.
- [ ] **R50-OTA-4 — CNVAppPhase: lista IDL completa (TYPELIB `NVI2Lib`, 300 typeinfos; CLSID `{4054f488-ce92-4a62-9c65-710aa58d617e}`; `NVAppFlags` NOWAIT=1, DISASSOCIATE=2, NOELEVATE=4).** Tradução CPU: registar a lista IDL completa da fase App.
- [ ] **R50-OTA-5 — TLS 19: o acessor é o thunk de `NvVFX_CudaStreamCreate`; códigos de retorno do basic-init {0, 1, 2, 46}; a hipótese "19 via o acessor" está REFUTADA.** Tradução CPU: o TLS 19 não vem do acessor — os 19 reais são o índice de formato `Y216` e um valor de estado `+0x10`.

**PERGUNTAS (3):**

- [ ] **R50-PQ-1 — A segunda chave global é o alfabeto Base64 (tabela do codificador `.node` `0x81c60`); snapshots → `data:image/bmp;base64,…`; o `std::string` global é morto; no Core não há maquinaria Base64.** Tradução CPU: os snapshots vão para a UI como data-URI Base64 BMP — o Core não tem Base64.
- [ ] **R50-PQ-2 — `0x9bcb0` é o CODIFICADOR (ADD-par/XOR-ímpar), não um descodificador; serializa o DOM e grava o `.bin` (round-trip byte a byte); sem gémeo no Core.** Tradução CPU: o codificador da config vive só no `.node` — o Core só descodifica.
- [ ] **R50-PQ-3 — O carimbo é o nlohmann/json 3.11.2; `Value` `0x6c790` é o construtor de `json_value(value_t)` (0..9); 2 gémeos no Core.** Tradução CPU: a config é JSON nlohmann 3.11.2 — o construtor de valor é `json_value(value_t)`.

**RING (10):**

- [ ] **R50-RG-1 — `0xdb810` é o classificador de extensão (.mp4→0, .m4a→1, .mp3→2, .wav→3), NÃO o probe; o probe real é `0xc3bf0`.** Tradução CPU: classificar a extensão antes de sondar o ficheiro — o probe só corre depois da classificação.
- [ ] **R50-RG-2 — `0xdac30` = `extractStreamMetadata` (structs vídeo 40 B / áudio 20 B, todos os GUIDs MF identificados).** Tradução CPU: extrair os metadados do stream com as structs de 40 B (vídeo) e 20 B (áudio).
- [ ] **R50-RG-3 — `0xdc8a0` = andador de caixas MP4 (detector de fragmentado); `0xdcb60` = leitor de cabeçalho de caixa.** Tradução CPU: andar as caixas MP4 para detectar ficheiros fragmentados antes de ler o cabeçalho.
- [ ] **R50-RG-5 — `0xda6b0` = formatador HRESULT (mensagem + código).** Tradução CPU: formatar os HRESULTs com mensagem e código no nosso log de erros.
- [ ] **R50-RG-8 — Cadeia `NVMXNCLT_GetObject` → `0x592b0` → `0x2fce0`/`0x2dab0` (opcodes 0x1b/0x30).** Tradução CPU: a cadeia de obtenção de objecto segue estes opcodes.
- [ ] **R50-RG-9 — `0x88470` + `0x88370`: resolução de tipo de processador em dois níveis (defeito 1).** Tradução CPU: resolver o tipo de processador em dois níveis, com defeito 1.
- [ ] **R50-RG-14 — `0xdc8a0`/`0xdcb60` no caminho de abertura MP4: o andador e o leitor de cabeçalho correm antes da extracção de metadados.** Tradução CPU: abrir MP4 por esta ordem — classificar, andar as caixas, ler o cabeçalho, extrair metadados.
- [ ] **R50-RG-15 — Spin global `0x78898` = `dwNumberOfProcessors` em cache (limiar 32/0, escada de backoff, timeout em µs, tecto de 5 min).** Tradução CPU: o spin de espera usa o número de processadores em cache, com backoff e tecto de 5 min.
- [ ] **R50-RG-17 — GUIDs: `0x5bd20` = AMPROPSETID_Pin, `0x5bd30` = PIN_CATEGORY_CAPTURE.** Tradução CPU: usar estes GUIDs DirectShow para o pin e a categoria de captura.
- [ ] **R50-RG-19 — NÃO há troca Get/Set — as vtables IAMStreamConfig e IAMVideoControl estão CORRECTAS (Set-antes-de-Get: SetFormat slot 3, GetFormat slot 4); CORRIGE a R49-RI-6, que fica SUPERADA.** Tradução CPU: seguir a ordem oficial Set-antes-de-Get — não copiar a ordem "trocada" da R49.

---

## §13 — Triagem / 8 desconhecidos / gaps

**§0(f) triagem: 80 resolvidos, 24 estreitados, 3 abertos ((6), (31), (48) — todos A16). Sem alteração nesta rodada** — nenhuma pergunta numerada mudou de estado.

**8 desconhecidos: INALTERADOS — 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.**

- **#2 (parcial):** estreitou-se de novo na fronteira. `0xffffe2b1` provado NÃO-`NvCV_Status` (OTA-1, item 1497; C492 revoga o mapeamento por offset da R49); `PerformSteps` é a entrada COM de topo chamada pelo `setup.exe` (OTA-5, item 1501); `0x10165650` = `CNVDiskSpaceConstraint::InvokeCheck` e `0x101622a0` = helper de constraints (OTA-2/3, itens 1498–1499; C496/C497); CNVAppPhase IDL completa (OTA-7, item 1503 — item 1395 FECHADO). Por fechar: o nome exacto de `0xffffe2b1` (item 1392), o endereço da implementação de `PerformSteps`, o CLSID ofuscado do `setup.exe` (OTA-6, item 1502), a trace do acessor COM de `Flags` (+0x78, residual do item 1395).
- **#3 (parcial):** estreitou-se. Codificador da config resolvido (PQ-2, item 1509); alfabeto Base64 resolvido (PQ-1, item 1508); nlohmann/json 3.11.2 identificado (PQ-3, item 1510). Por fechar: o interior do modelo (o que só o modelo sabe) e os bytes SASS (item 1399).
- **#4 (parcial):** estreitou-se. Transfer PFG/PBG = mesmo nó (itens 1435–1436); destinos dos 14 presets resolvidos (item 1444); F122 com 3 chamadores (item 1452); campo +0x00 mapeado (item 1453). Por fechar: expansões literais dos 14 presets (DESCONHECIDAS, item 1337), parâmetros fg/bg no payload `.node`/JS (item 1338), contradição EC→5 aberta (item 1433), nome semântico de +0x00, natureza da tabela de 1.642 RVAs, identidades dos slots NAPI em `.data`.
- **#6 (parcial):** sem alteração em substância — o que o efeito faz com EnableLookAway continua por fechar.
- **#8 (parcial):** sem alteração em substância — os nomes dos estados 1–6 (item 1398) e os bytes SASS (item 1399) continuam DESCONHECIDOS; os PQ-L1/L2/L3 desta rodada não os tocam.
- **(6), (31), (48):** A16 — fim da fila, teste vivo no PC do Tony.
- **(80):** só registado — `nvARPose.dll` ausente; decisão do Tonny, A8.

**Reconciliações entre frentes (esta rodada):**

1. **Código 1** — OLHOS (OL-20, item 1470: produtor NÃO EXISTE, negativo provado a 100%) + RING (RG-16, item 1526: produtor NÃO encontrado, 0%) são consistentes: nenhum produtor existe no payload das DLLs; o produtor provável está fora das DLLs (exe principal via `.node`).
2. **`0xffffe2b1`** — Q4 (Q4-4, item 1454: erro de falha de aplicação de formato, 90%) + OTA (OTA-1, item 1497: provado NÃO-`NvCV_Status`, 85%) são consistentes: é um código interno do Core, não um `NvCV_Status`.
3. **Endereços `.node` da R49** — Q4-C4 (C479): a R49 escreveu os endereços com um zero a mais; o briefing da R50 herdou o erro; o texto do item 1346 no índice tinha a mesma grafia errada — corrigido nesta síntese (ver §11, C479).
4. **Projecto Ghidra** — a cópia em `rodada49/ghidra/` é uma cópia aninhada confusa; usar o canónico `rodada48/ghidra/ghidra_proj_r48core` (nota KE).
5. **`dis.py` estranho** — um `dis.py` em `rodada50/` faz sombra ao stdlib `dis` (nota OTA — correr Python a partir de `/tmp`).
6. **R49-RI-6 superada** — a entrada R49-RI-6 do checklist fica SUPERADA pela R50-RG-19 (item 1529): a ordem Set-antes-de-Get é a oficial; a R49 tinha-a invertida (C506).
7. **Item 1393 corrigido** — o conteúdo da R49 foi corrigido por C493–C497 (`0x10165650` = InvokeCheck, `0x101622a0` = helper, `PerformSteps` = entrada de topo, CLSID `{089538BF…}` = INVPhaseFileActionSize, App IID correcto `{4054f488…}`).
8. **Item 1356 corrigido** — não há desvio de +4 (C482–C486).

**Gaps G1–G22: inalterados em número** (10 fechados, 6 parciais, 4 abertos, 2 limites permanentes). G22 avançou de novo (`PerformSteps` como entrada de topo provada; `0x10165650`/`0x101622a0` re-caracterizados; o endereço da implementação de `PerformSteps` e o CLSID do SFX continuam abertos); G13 estreitou-se (caminho 64 bits provado código morto — o SASS continua bloqueado); G14 estreitou-se (layout do `DeviceInfo` fechado; nomes C++ S/T/O continuam sem PDB); G19 estreitou-se (`0xffffe2b1` provado não-`NvCV_Status` e ancorado como erro F122; só o nome por fechar); G15 intacto (interior continua bloqueado).

---

## §14 — Problemas

- **RAM muito curta durante toda a rodada** (~126–335 MB livres, como na R49) — os trabalhos pesados de Ghidra foram escalonados em vez de postos todos ao mesmo tempo; nenhuma frente foi morta por SIGTERM.
- **java desapareceu da VM a meio da rodada** (OLHOS) — restaurado localmente para `~/workspace/java25/` por extracção dos `.deb`s em cache; pôr `~/workspace/java25/usr/lib/jvm/java-25-openjdk-amd64/bin` no PATH antes de `analyzeHeadless` (o JAVA_HOME directo é rejeitado pelo launcher). Registado em `SETUP_GHIDRA.md` nesta síntese.
- **1 lote Ghidra com LockException evitado** — cada frente usou a sua própria cópia do projecto (lição da R49 Q1); o projecto partilhado não foi usado.
- **`/tmp` limpo a meio da rodada** (RING) — re-extraído a partir das cópias persistentes em `rodada50/`; sem perdas.
- **`7z` ausente do PATH** — usado `7za` em `/usr/bin/7za`.
- **`dis.py` estranho em `rodada50/`** — faz sombra ao stdlib `dis`; correr Python a partir de `/tmp`.
- **§0(a) do índice desactualizado** — a linha "Rodada actual: 48 (COMPLETA)" vinha da R49; corrigida para 50 nesta síntese.
- **0x1800a00b7 não é início de função para o Ghidra** (OLHOS, lição da R49) — contornado por desmontagem directa.
- **Nenhuma frente morta por SIGTERM; nenhuma perda de ficheiros.**

---

## §15 — Próxima rodada (Rodada 51)

**Alvos residuais da R50 (vão para a listagem da R51, não estendem esta rodada):**

- **KE:** nome do enum `+0x4c` (candidatos FFmpeg `AVPixelFormat`, `cudaVideoChromaFormat`; layouts NvCVImage excluídos).
- **Q1:** `DeviceInfo+0x01/+0x08` (flags de duplicado); os 32 B finais de cada modo de 48 B; filler dos modos MF; sub-objectos da lista `+0x50/+0x90`; slots da vtable para além de `+0x98`; nomes dos métodos de `SourceReaderBase` (item 1330 — exige o PDB).
- **Q2:** produtor exacto dos tipos 17/18/25 (e 4, 11, 15, 23, 24, 26); consumidor da fila de tarefas `singleton+0xf720`; nome da propriedade JS do bit array do tipo 4; significado exacto do id `0x1d8e`.
- **Q3:** expansões literais dos 14 presets (item 1337); campos fg/bg no payload do Transfer (item 1338); contradição EC→5 (item 1433); significado de `2`/`1` na cauda do default PVSR; campo `0x100` dos registos desejados VSR; origem do preset 21 no mapa A para o alias (item 1446).
- **Q4:** sítio exacto do vcall do apply (só trace runtime — A16); effectId numérico do relight; nome semântico de +0x00 (item 1453); natureza da tabela de 1.642 RVAs; identidades dos slots NAPI em `.data`.
- **OLHOS:** os 8 B opacos por entrada de resolução (OL-18, item 1468 — encontrar o chamador de `0x20c050`); hipótese fps de +0x8/+0xC (OL-19, item 1469); classe do objecto `0x14b40` (OL-27, item 1476); se a vcam verifica o CRC-32 do header (OL-28, item 1477); trace do acessor COM de `Flags` (+0x78, residual do item 1395).
- **GRAFO:** interiores de `0x90f60`/`0x8f610`/`0x74ba0`/`0x88290` (item 1494); papel de `descriptor+0x08=3`; papel de `descriptor+0x128=−1` em eyeContact; tensão de packing 0x80 vs 0x90 (item 1491).
- **OTA:** nome exacto de `0xffffe2b1` (item 1392); endereço da implementação de `PerformSteps` (item 1501); CLSID ofuscado do `setup.exe` (item 1502).
- **PERGUNTAS:** consumidor exacto de `imageBase64`; distinção entre os 2 construtores `json_value` do Core; que funções usam os outros iteradores de dataflow do Boost (laterais PQ-L4..L6).
- **RING:** produtor do código 1 (item 1526 — extrair `NVIDIA Broadcast.exe` / `NvBroadcastBackendComm.node` do instalador local); nome do GUID de abertura; nomes dos 15 efeitos + significado do tipo de processador 1 (item 1523); proveniência de r13 em `0x20e0e7`; confirmação da ordem IAMStreamConfig a 100% (item 1527).
- **(6), (31), (48):** A16, fim da fila.

**Estimativa R51:** ~40 alvos (residuais acima + laterais PQ-L4..L6).

---

## §16 — Formato final

**Feito:** 124 itens novos (1407–1530: 113 por inteiro + 11 parciais); 5 parciais antigos viraram por inteiro (1326, 1335, 1360, 1367, 1395); 32 correcções (C475–C506); 65 entradas novas no checklist (0 por referência); relatório da R50 escrito; índice actualizado (1482 itens: 1267 por inteiro + 215 parciais); mestres sincronizados nas duas pastas e verificados por md5; `ROTEIRO_FALTA.md` §18 adicionado; nota do java registada em `SETUP_GHIDRA.md`; nada ao GitHub; nada apagado.

**Testado, com números:** verificação do índice §0 contra o disco antes de sintetizar (estado de partida confirmado: 1358 itens, 1149 por inteiro + 209 parciais, C1–C474); contagem de flips verificada contra o texto real do índice (5 flips: 1326, 1335, 1360, 1367, 1395 — cada um confirmado por inteiro no índice antes da síntese); sequência do índice 49–1530 completa, 0 itens em falta, bloco R50 124/124; md5 dos mestres idênticos nas duas pastas; checklist sincronizado nas 3 cópias (md5 verificado); HEAD do repo inalterado (`4fb6620`); nada enviado ao GitHub.

**Não testado e motivo:** nada de teste vivo do Broadcast (A16 — sem GPU/equipamento neste servidor); o sítio exacto do vcall do apply (Q4-1c, 98%) só se fecha com trace runtime; o nome exacto de `0xffffe2b1` só se fecha com a DLL Maxine em runtime ou docs que a nomeiem; os 8 B opacos (OL-18) e o chamador de `0x20c050` só se fecham com trace ou com o caminho `.node` completo; o produtor do código 1 só se fecha extraindo o exe/`.node` do instalador (alvo R51).

**Problemas:** RAM muito curta (~126–335 MB livres); java desapareceu e foi restaurado localmente; `/tmp` limpo a meio da rodada (sem perdas); `7z` ausente do PATH (`7za` usado); `dis.py` estranho em `rodada50/`; §0(a) do índice desactualizado desde a R49 (corrigido).

**Decisão necessária:** nenhuma nesta rodada. D-L2-1 continua pendente (decisão do Tonny sobre OTA, A8) e NÃO é alvo de rodada.
