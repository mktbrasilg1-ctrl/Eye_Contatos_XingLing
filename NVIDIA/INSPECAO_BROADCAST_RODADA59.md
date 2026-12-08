# INSPECAO BROADCAST — RODADA 59

## §0 — Resumo executivo

**Rodada 59 COMPLETA** (2026-12-08; coordenação: subagente coordenador, sessão `98ecd651`; 10 frentes em paralelo, todas entregues com ficheiro de evidência próprio em `~/workspace/nvidia-broadcast/rodada59/`). Estado de partida verificado contra o disco antes da síntese (lição da R49): **1841 itens (1562 por inteiro + 279 parciais), numerados 49–1889, 0 em falta; correcções C1–C724; 8 desconhecidos 3/5/0; §0(f) 81 resolvidas / 23 estreitadas / 3 abertas; gaps G1–G22: 10 fechados, 6 parciais, 4 abertos, 2 limites permanentes; checklist md5 `a87ad9985d047a557983fa18afde1f74` idêntico nas 3 cópias sincronizadas (3448 linhas, 1075 entradas `[]`); HEAD `4fb6620`; nada ao GitHub.**

**Resultados da rodada: 41 itens novos 1890–1930 (23 por inteiro + 18 parciais); 6 parciais antigos viraram por inteiro (1847, 1859, 1870, 1872, 1884, 1888 — verificados contra o texto real do índice, lição da R49); 45 correcções novas C725–C769; 150 entradas novas `[]` no checklist (Q1 39, Q2 6, Q3 23, Q4 25, OLHOS 14, GRAFO 13, KE 5, OTA 5, PERGUNTAS 17, RING 3; canónico 3448 → 3598 linhas). Totais consolidados: 1882 itens (1591 por inteiro + 291 parciais), C1–C769. 8 desconhecidos INALTERADOS: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos. Triagem §0(f) inalterada em número (81/23/3), com #2, #3 e #4 estreitados em substância. Gaps G1–G22 inalterados em número (10/6/4/2); G19, G14 e G22 estreitaram-se/avançaram em substância.**

**Fechos principais:** Q1 — `0x57110` é o dispatcher de 14 casos (0x57800/0x57b00 são offsets, não funções); os 3 leitores de `+0xe4` (casos 7/12/13); `"Loading"` NÃO é fallback — é o retorno síncrono placeholder de `0x5bae0` com o resultado real por `napi_queue_async_work`; slot IAT `0x14cb00` = `node.exe:napi_get_value_int32` a 100%; `+0x04==1` de `CameraDeviceEntry` NÃO tem escritor nesta build (item 1842 continua parcial, regra de parada); tabela de efeitos com mapa completo de campos e nomes JS exactos — `+0x38` = `effect_category`, `+0x3c` = `effect_input_type`, `+0x98` = size, `+0x9c` = `effect_defaultInputValue` (50 vídeo / 1 áudio) — item 1847 FLIP; `0x1ff770` = `ISampleGrabberCB::SampleCB` (corpo lido por inteiro; único caller é o SampleGrabber); `CameraMode` = 0x30 B com conversão completa em `0x201030` (whitelist de 12 resoluções + bandas de fps 14–31/49–61, alvos 30/60) e gate 4K `table[0]` = 3840×2160 **confirmado pela síntese com segunda leitura**; SetFormat vive em `0x2001a0`; vtables do helper 29 (interna) / 35 (externa) slots, não 12. Q2 — `0x019185BE` continua DESCONHECIDO mas com o constrangimento fechado a 100% (struct V2/52 B, enum de sono da GPU em +0x24: 0 GOLD, 1 activa, 2 GC6); `0x14B83A5F` = GetSerialNumber sobe de ~70% para ~90% (prova interna nova do binário + ccminer independente; tecto: fonte primária NEGATIVA — 0 ocorrências nos docs NVAPI R580); dtor do registo é `0x226df0`, não `0x26df0` (a R58 perdeu o "2") e o registo É libertado no exit via atexit — NÃO é "leaked de propósito" (C744/C745, refuta R58-Q2-7); produtor de `state_type=1` e produtores dos tipos 11/15 continuam DESCONHECIDOS (trio mapeado até às 5 funções donas; 0 exports; `NVVideoEffects.dll` ausente do instalador); `message_type` 1 vs 3 continua DESCONHECIDO (A16; lado JS estreitado — 0 literais, com caveat da ofuscação). Q3 — produtores das entradas em fila RESOLVIDOS a ~90% (0x51ca0, entradas de 0x48 B, `+0x30` = índice do pedido JS; item 1859 FLIP); `+0x8` = tag de família/domínio (1 mic, 2 speaker, 3 vídeo/outro; item 1818 estreitado a ~75–80%, nome simbólico por fechar); **C712 CORRIGIDA — `0x144d80` É o dispatcher de Setup por estágio** (invocação via vtable+0x10 por registo `call *%r15`, invisível ao censo de chamadas literais da R58; cadeia `0x126460 → 0x14b770 → 0x149c80 → 0x144d80 → Setup`; itens 1820/1821 corrigidos); chamador genérico do Setup do Transfer é `0x144d80` (item 1707 estreitado; instanciação concreta ausente); classe de +0x2c8 continua DESCONHECIDA (item 1865; vizinho `0x11dd90` = `NvVFX_CudaStreamCreate`); T2a(a) resolvido (gate de `0x142050` + passthrough em `0x140670`); T2a(b) estreitado (3 excluídos); T3/T4 [BLOQUEADO] mantidos (itens 1720/1761). Q4 — `CameraMode` 48 B decodificado por inteiro no builder MF `0x1f85d0`; vector em modo+0x18 = exactamente 1 uint64, código de subtipo **0–55, não 0–24** (C748 corrige a leitura incompleta da R58); default 54 (HEVS) / 55 (Other); DShow aceita {1 RGB32, 3 RGB24, 9 YUY2, 14 NV12, 16 I420}; **conflito +0x0c RESOLVIDO** — modo+0x0c é o denominador de `MF_MT_FRAME_RATE`, "format" é o campo +0x0c do descritor de rebind (cujo valor É o denominador, passado a `NvCVImage_Alloc` como pixel format — bug latente vs intencional DESCONHECIDO, A16, item novo 1911); item 1870 FLIP, item 1872 FLIP; escritor não-zero de sessão+0x0c/+0x10 continua DESCONHECIDO (item 1869, negativo exaustivo); nome do formato 30 continua DESCONHECIDO (item novo 1912; válido no validador `0x9ab0`, arg3 exigido = 40, grupo {30,60,81}); npad medido por censo de 1642 acessos — loads→nop depois (movzbl 91%), stores→nop antes (movb 74%), atómicos 0% (C751, item 1708 estreitado); header de metadados voláteis tem **24 B, não 16** (C750, item 1668; verificado em 2 binários; bit 0x8000 e nomes do winnt.h abertos). OLHOS — GUID do VIDSRC = `IID_IMF2DBuffer` a ~95% (QI em `0x1f28c4`, semântica Lock2D; puzzle do slot 3 por resolver); vinheta `+0x314` = `strength` a ~95% (default 0.6625, sentinela −1.0); `+0x318` (1.0) = parâmetro interno de falloff/raio — fórmulas exactas `f1 = 1−0.45A`, `f2 = 1.2−0.6A`, único float consumido pelo kernel; `+0x31c` (0.75) = vestigial/morto a ~85% (nunca lido por computação); centro da vinheta com faceTracking = **centro da face − centro da frame, por-frame** (mesmo padrão do recorte dos olhos); bloco de controlo de 12 B é do **PRODUTOR 2 (canal 2)**, não do canal 1 (C754 corrige R57/R58; nome de [mapeado+4] continua DESCONHECIDO, item 1709); sítio do setter `0x13cd00` continua DESCONHECIDO (item 1721; 3 rotas novas excluídas); inversor de stride negativo `0x1f1de0` (flip in-place, buffer temporário de uma scanline); **anomalia em aberto: `+0x314` (strength) nunca é lido como float pelo caminho de computação da vinheta** (R60). GRAFO — **vtable secundária (`CBaseOutputPin`) FECHADA a 100%: 23/23 slots nomeados** (x64 + gémeo x86 na mesma ordem; item 1879 — já por inteiro, Nota R59; C758); `CSourceStream::m_pFilter` = stream+0x160 (100%); **`CMediaType` = 0x58 B, não 0x50** (C757; `m_tStart` pin+0xc0, `m_tStop` +0xc8, `m_dRate` +0xd0); sub-vtables `IPin` (18 slots) e `IQualityControl` (5 slots) completas; `DecideAllocator`/`DecideBufferSize` lidos na íntegra com provas por índice de vtable; `CAMThread::Request`/`Create`; nomes exactos de +0x18a8/+0x18ac DESCONHECIDOS por regra de parada (item 1828; semântica ~90% mantida; só `NvBroadcastCore.pdb` resolve). KE — UI só conhece −12000 da família `0xFFFFD1xx` ("Application error / Unable to find {{NVIDIA}} GPU on the machine.", 30 locales); −12001/−12002 são internos e nunca chegam ao utilizador; **novo membro −7513 (`0xFFFFE2A7`)** com 5 produtores no Core e mensagem na UI ("needs to be updated to work with your new hardware configuration."); −9114/−7600 continuam sem nome e nunca chegam à UI (itens 1835/1727/1728 estreitados); censo CodeView dos 34 PEs (100%) + **GUID canónico do PDB do Core `62815B39-099A-4325-A9F2-D76832BBEC34`** (C760 corrige a forma raw da R58); via PDB fechada nos servidores públicos (NVIDIA: só binários, sem PDBs; CUDA: só Linux + nomes ofuscados); tempo real continua DESCONHECIDO (item 1716, A16 — censo dinâmico fecha a última brecha estática: `GetTickCount64` resolvido por delay-load mas morto; `GetSystemTimePreciseAsFileTime` consumido 1× fora do descodificador; protocolo de medição em runtime registado). OTA — nome da classe do singleton do carregador preguiçoso da cudart continua DESCONHECIDO (0%) com prova nova de PORQUÊ (classe não-polimórfica — ctor sem vptr, sem RTTI; 0 qwords; servidores de símbolos fechados; resolver: `cudart_static.lib` 12.8.x); **`0x221cd0` É alcançável, SÓ via EH, como funclet de `0x12b5b0`** (censo exaustivo: exactamente 3 dwords no ficheiro; item 1884 FLIP; tipo exacto de funclet — catch vs unwind — fica para a R60, item 1927); VolatileAccessTable identificada e validada (1642 entradas, 10 intervalos, 0 fora); nome de `0xffffe2b1` continua DESCONHECIDO (item 1392, esgotamento re-confirmado); residuais A16 inalterados (itens 1776/1740). PERGUNTAS — **`0xd087c` = `_GetThrowImageBase` a 95% — item 1888 FLIP** (PDB CRT 14.22 atesta; quarteto TLS completo); **TLS+0x68 é a throw image base, NÃO "o objecto de excepção corrente"** (C763 corrige R58-PQ-1d/C723); `0xd2678` = `CatchIt<__FrameHandler4>` a 95% (C764; não é `__BuildCatchObject*`); `0xd24e0` ≈ `BuildCatchObjectInternal` ~90%, `0xd04f8` = `UnwindNestedFrames` ~90%, `0xd0128` NÃO é `__AdjustPointer` (C765; papel GetEstablisherFrame ~65%); `0xd3de4` = leitor de tryblock (papel ~80%, nome MSVC DESCONHECIDO); nomes das chaves 24/38 continuam DESCONHECIDOS (item 1750; 5 vias novas esgotadas; base da tabela do dispatcher é RVA `0x12a7a8`, não `0x12a928` — C766). RING — **3 nomes novos de efeitos/serviços na app, candidatos aos 5 órfãos por eliminação** (`livePortrait`, `speechLivePortrait`, `S2S` — ~40% o conjunto; ~10–20% cada atribuição; 2 slots sem candidato; itens 1632/1688 estreitados; C767/C768 corrigem o fecho da R54 e a varredura da R58); **nome do GUID (item 1692) continua DESCONHECIDO, mas o PAPEL está estabelecido a ~90–95%: é o nome (string, 36 caracteres) do objecto de memória partilhada 1 do Output Bridge** (Boost.Interprocess; C769 corrige o enquadramento "property-set/IID" da R58); **segundo nome de SHM descoberto: `8257aa14f57b434a6b2a98c`** (24 hex, prefixo de SHA-256, canal 2); nome do valor 2 + método em fonte continuam DESCONHECIDOS (item 1753; negativos novos: 38 exportações do Core, `__FILE__` — regra de parada).

**Não testado:** nenhuma execução live de qualquer binário (A16 — sem GPU/webcam/Windows neste servidor; A7 — análise estrutural apenas). O Ghidra não foi lançado por nenhuma frente (RAM livre 129–420 MB durante a rodada, abaixo do limiar de 500 MB). **Decisão necessária:** o Tonny aprovar ou não o download OTA do NuGet `Microsoft.Windows.SDK.CPP.x64` (winnt.h verbatim, item 1668) e/ou do `nvCVImage.h` do Maxine SDK (nome do formato 30, item 1912) — ambos barrados por A8/D-L2-1 sem essa aprovação (ver §16). Nada ao GitHub nesta rodada (A9). Nenhuma compilação/protótipo (a ordem de construir vale para o projecto de redesenho, separado — NÃO para a inspecção).

## §1 — KE (tabela de erros da UI; novo membro −7513; censo CodeView; GUID canónico do PDB; tempo real — itens 1835, 1727/1728, 1716)

### KE-1 — A UI conhece −12000 mas NÃO −12001/−12002: tabela de erros do `app.asar` (item 1835, estreitado)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — nomes simbólicos continuam DESCONHECIDOS (0%); conteúdo da tabela a 100%.
- A UI Electron (`NvMaxineClient/ui/resources/app.asar`, 109.414.492 B) contém uma tabela de mensagens de erro por código decimal, repetida em 30 locales. Chaves negativas distintas (varrimento `'-?[0-9]+':{'title'` + `'-?[0-9]+':{`, ambas as aspas verificadas): **exactamente 6 — `'-4'` (64×), `'-54'`, `'-100'`, `'-426'`, `'-7513'`, `'-12000'` (30× cada, = 30 locales)**. Zero ocorrências de `'-12001'`, `'-12002'`, `'-9114'`, `'-7600'`, `'-9109'`, `'-7502'`, `'-7503'` em qualquer estilo de aspas.
- Mensagem em inglês (literal, não ofuscada) de **−12000**: título `Application error`, subtítulo `Unable to find {{NVIDIA}} GPU on the machine.` — confirma ao nível da UI o papel atribuído na R58 ("nenhuma GPU NVIDIA encontrada") a 100%. E prova o negativo novo: **só −12000 dos três irmãos chega à UI**. −12001 e −12002 são códigos internos da camada de probe (NvAPI/CUDA-init) que nunca são mostrados ao utilizador. Restantes chaves, para contexto: −4 = falha ao carregar componentes; −54 = actualização do driver de ecrã exigida (confirma o papel da R58: driver abaixo do mínimo 572.61); −100 = dispositivo GPU activo removido; −426 = falha ao registar o dispositivo de áudio virtual.
- **Tradução CPU:** no nosso programa, o código "sem GPU" a mostrar ao utilizador é −12000 com esta mensagem; −12001/−12002 ficam como códigos internos de diagnóstico. (Item novo 1925, PARCIAL.)

### KE-2 — Novo membro da família `0xFFFFE2xx`: −7513 (`0xFFFFE2A7`), com mensagem na UI e 5 produtores no Core (itens 1727/1728, estreitado)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — nomes simbólicos continuam DESCONHECIDOS (0%); o membro novo e a mensagem a 100%.
- A mesma tabela da UI contém **`'-7513'`** — código que não estava catalogado em nenhuma rodada. −7513 = `0xFFFFE2A7`. Mensagem em inglês (literal): título `''` (vazio), subtítulo `{{NVIDIA}} {{productName}} needs to be updated to work with your new hardware configuration.`
- −7513 **é produzido no Core**: 5 ocorrências de `0xffffe2a7` em `core_dis.txt` — `mov $0xffffe2a7,%r12d` em `0x18003e8f9` (fn `0x18003e480`), `mov $0xffffe2a7,%eax` em `0x18007d34e` (fn `0x18007d180`), `cmp $0xffffe2a7,%eax` em `0x18007df6f` (fn `0x18007d800`), `mov $0xffffe2a7,%eax` em `0x18012e3f6` (fn `0x18012e2c0`) e em `0x18012f574` (fn `0x18012f330`). Vizinho imediato de `0xFFFFE2A6` (−7514) e de `0xFFFFE2B1` (−7503) / `0xFFFFE2B2` (−7502).
- Consequências: (1) a família `0xFFFFE2xx` tem pelo menos um membro com significado específico ("nova configuração de hardware → actualizar"), não é só "falha genérica" — estreita o item 1728 e o contexto do item 1392/G19; (2) **−9114 e −7600 continuam ausentes da UI** (0×) — tal como −12001/−12002, nunca chegam ao utilizador; (3) censo de padrões de bytes `ffffe2xx` no `core_dis.txt`: 16 valores distintos.
- **Tradução CPU:** no nosso programa, −7513 fica documentado como o código "hardware novo → actualizar" da família E2xx. (Item novo 1925, PARCIAL.)

### KE-3 — Censo CodeView dos 34 PEs + via PDB fechada nos servidores públicos (itens 1835/1727/1728)

- **NÍVEL:** B — **TIPO:** CONFIRMAR — censo a 100%; nomes continuam DESCONHECIDOS (0%).
- Parse do directório de debug dos 34 PEs (`q59_pdb_scan.py`, registo RSDS: GUID + idade + caminho PDB) — ficheiro `q59_pdb_scan_out.txt`. Principais: `NvBroadcastCore.dll` → `NvBroadcastCore.pdb`, GUID canónico `62815B39-099A-4325-A9F2-D76832BBEC34`, idade 1; `NvBroadcastInstallerOTAUtility.exe` → PDB em `C:\builds\maxine-clients\maxine-thin-client\build\windows\core\libs\local_processor\ota\installer_ota_utility\Release\NvBroadcastInstallerOTAUtility.pdb`, GUID `FCA44B45-C5E6-440C-A764-C9D69277472B`, idade 1; `NvBroadcastMCP.exe` → `NvBroadcastMCP.pdb`, GUID `2E69015E-65E1-4AE0-89A9-1B9A0879F646`, idade 1; `NvBroadcastBackendComm.node` → `NvBroadcastBackendComm.pdb`, GUID `6CD7947F-1C6E-416F-A413-89111E92E578`, idade 1; `MaxineThinClientExt.dll` (2 cópias, mesmo GUID) → PDB em `C:\OWN_WORK\Office_Work\Codebase\maxine-thin-client\installer\installer_ext\windows\MaxineThinClientExt\Build\Extensions\Out\MaxineThinClientExt\Win32\Release\MaxineThinClientExt.pdb`, GUID `27CE14CA-C0C3-4CC7-9971-8334506DC2D9`, idade 3.
- Os caminhos confirmam a árvore de fonte interna: `maxine-clients/maxine-thin-client` (build `C:\builds\maxine-clients\…` e checkout de programador `C:\OWN_WORK\Office_Work\Codebase\maxine-thin-client\…`), com a probe de GPU em `core\libs\local_processor\ota\installer_ota_utility` e a camada de media em `core\libs\mediafile_io\src\windows\NvDecoder.cpp`. **Nenhum dos 34 PEs é acompanhado do seu PDB no instalador** (0 ficheiros `.pdb` — re-confirmado).
- Via PDB nos servidores públicos — **fechada por duas fontes independentes**: (1) o servidor de símbolos de drivers da NVIDIA (`https://driver-symbols.nvidia.com/`) distribui **só binários, nenhum PDB** (blog oficial NVIDIA + fóruns); (2) o CUDA Toolkit Symbol Server é só Linux, só `libcuda`/`libcudart`, e só símbolos ofuscados. Pesquisa web por `"NvBroadcastCore.pdb"` / `"NvBroadcastInstallerOTAUtility.pdb"`: 0 resultados. O servidor de símbolos da Microsoft (`msdl.microsoft.com`) só serve ficheiros Microsoft.
- **C760 (C-KE-1): corrige o GUID do PDB do Core registado na R58.** A R58 registou `395b8162-9a09-2543-a9f2-d76832bbec34` — essa é a **ordem raw dos bytes** no registo RSDS. A forma canónica Windows do GUID (Data1/2/3 little-endian, como `uuid.UUID(bytes_le=…)`) é **`62815B39-099A-4325-A9F2-D76832BBEC34`** (bytes raw `395B81629A092543A9F2D76832BBEC34`, idade 1, `NvBroadcastCore.pdb`); o caminho candidato no servidor de símbolos é `NvBroadcastCore.pdb/62815B39099A4325A9F2D76832BBEC341/NvBroadcastCore.pdb`. O mesmo reparo de forma aplica-se aos GUIDs dos outros PEs citados por esta frente (tabela KE-3, já em forma canónica). Afecta a R58-KE-3, o relatório R58 §1/§12 e o índice (item 1835). (A citação da GRAFO nesta rodada ao GUID em forma raw fica corrigida por esta mesma C760.)

### KE-4 — Negativos fechados: decimais correctos em texto, tokens `*ERR*`, família MCP do skill pack (itens 1835/1727/1728)

- **NÍVEL:** C — **TIPO:** CONFIRMAR — 100% (os negativos).
- Decimais correctos como texto (fecha a nota em aberto da R58-KE-3): varrimento `-w` nos 34 PEs: `"12002"` e `"12001"` **0×**; `"12000"` só como asserções de sample-rate Opus no `ffmpeg.dll` e no exe Electron; `"9114"`/`"7600"` só como nomes de modelos de impressora no exe. Fora dos PEs: só `timeoutMs: 120000` nos `.md` do skill pack (falso positivo) e os acertos do `app.asar` tratados na KE-1/KE-2.
- Tokens `*ERR*` em Core/OTA/MCP/`.node`: zero nomes de enum. Core tem só `_COM_ERROR`, `LIBRARY_ERROR`, `CUDA_ERROR` (genéricos) + `STDERR`/`GOOGLE_LOGTOSTDERR` (glog); OTA/MCP/`.node` só os tokens glog. **Nenhum `NVCV_ERR_*` nem nenhum nome de enum de erro embutido em nenhum PE.** `NVVideoEffects.dll` (dona de `NvCV_GetErrorStringFromCode`) **não vem no instalador**.
- Skill pack no instalador: outra família de erros. O instalador inclui `NvMaxineClient/skills/nvidia-broadcast/` que documenta códigos **MCP/JSON-RPC**: `−32602`/`−32603` (JSON-RPC standard), `−33102`/`−33103` (rate limit), `−33201` (`device_not_selected`) — nenhuma relação com −9114/−7600/−12002/−12001/−12000.
- Fonte pública `NvCVStatus.h`: inacessível. As docs da NVIDIA listam os nomes `NVCV_ERR_*` sem valores numéricos (só `NVCV_SUCCESS = 0`); o repositório documentado como casa dos headers, `https://github.com/NVIDIA/MAXINE-AR-SDK`, devolve **404**; os samples actuais vivem em `NVIDIA-Maxine/AR-SDK-Samples` (só samples; os headers vêm com o download do SDK no NGC).

### KE-5 — Tempo real (item 1716): os dois temporizadores "não importados" SÃO resolvidos por delay-load — um está morto, o outro vive num helper fora do descodificador (A16, estreitado)

- **NÍVEL:** D — **TIPO:** DESCOBRIR — valor da latência DESCONHECIDO (0%, A16); o censo dinâmico é 100%.
- A R58 concluiu que `GetTickCount64`/`timeGetTime`/`QueryUnbiasedInterruptTime`/`GetSystemTimePreciseAsFileTime` NÃO são importadas pelo Core. Verdade para os imports estáticos — mas **duas delas existem como strings e são resolvidas em runtime**. O resolver é a função **`0x1801be260` (950 B, com entrada `.pdata`)**: `GetModuleHandleW(L"kernel32.dll")` (IAT `0x1802291e0`) + `GetProcAddress` (IAT `0x1802291e8`) em ciclo, resolvendo **38 nomes** para a tabela de ponteiros `0x1802dbeb0–0x1802dbfd8` (nomes em `.rdata` `0x18025f298–0x18025f620`, mais `WakeAllConditionVariable`/`SleepConditionVariableCS` em `0x18025d808`/`0x18025d828`). Lista completa: `FlsAlloc`, `FlsFree`, `FlsGetValue`, `FlsSetValue`, `InitializeCriticalSectionEx`, `InitOnceExecuteOnce`, `CreateEventExW`, `CreateSemaphoreW`, `CreateSemaphoreExW`, `CreateThreadpoolTimer`, `SetThreadpoolTimer`, `WaitForThreadpoolTimerCallbacks`, `CloseThreadpoolTimer`, `CreateThreadpoolWait`, `SetThreadpoolWait`, `CloseThreadpoolWait`, `FlushProcessWriteBuffers`, `FreeLibraryWhenCallbackReturns`, `GetCurrentProcessorNumber`, `CreateSymbolicLinkW`, `GetCurrentPackageId`, **`GetTickCount64`** (slot `0x1802dbf58`), `GetFileInformationByHandleEx`, `SetFileInformationByHandle`, **`GetSystemTimePreciseAsFileTime`** (slot `0x1802dbf70`), `WakeAllConditionVariable`, `SleepConditionVariableCS`, `InitializeSRWLock`, `WakeConditionVariable`, `AcquireSRWLockExclusive`, `TryAcquireSRWLockExclusive`, `ReleaseSRWLockExclusive`, `SleepConditionVariableSRW`, `CreateThreadpoolWork`, `SubmitThreadpoolWork`, `CloseThreadpoolWork`, `CompareStringEx`, `GetLocaleInfoEx`, `LCMapStringEx`.
- Censo de consumo dos 38 slots (todas as referências a `0x1802dbeb0–0x1802dbfd8` no `core_dis.txt`): **só 2 slots são lidos fora do resolver** — `0x1802dbf70` = `GetSystemTimePreciseAsFileTime`, 1 leitura (thunk `0x1801be618`: se resolvido, chama-o via `jmp *0x180229e70` → trampolim `0x1802162d0: jmp *%rax`; senão, fallback para o import estático `GetSystemTimeAsFileTime` (IAT `0x1802293d8`); chamado **1×**, de `0x1801b4f91` (fn `0x1801b4f88`, 47 B — helper de conversão FILETIME→ticks, constante `0xfe624e212ac18000`)); `0x1802dbfa8` = `SleepConditionVariableSRW`, 3 leituras (thunk `0x1801be634` chamado 1×, de `0x1801bac70`, + 2 testes de nulidade — shims de compatibilidade SRW vs CS). **`GetTickCount64` (slot `0x1802dbf58`): 0 leituras — resolvido e nunca consumido, morto.** Restantes 35 slots: 0 leituras fora do resolver.
- Nota de precisão à R58-KE-4 (não é correcção): o resolver `0x1801be260` **tem** entrada `.pdata` (950 B); o "gap" sem `.pdata` são só os dois thunks `0x1801be618`/`0x1801be634`. Nenhum dos chamadores/consumidores está na região do descodificador `0xe0000–0xe3000` — o `Sleep(1)` × 1000 do chamador picture-decode (fn `0x1800dfcc0`) continua a ser o único timing no caminho do descodificador.
- **O que resolveria o item 1716 (A16 — só runtime no Windows com GPU; nada de estático por fazer):** (1) Windows 10/11 + GPU RTX + driver ≥ 572.61 + Broadcast 2.3.0 instalado (para ter `nvcuvid.dll` do driver, que não vem no instalador); (2) webcam ou ficheiro de vídeo a alimentar o efeito de contacto visual; (3) trace com Windows Performance Recorder (ETW, CPU+GPU) ou Nsight Systems à volta das chamadas a `cuvidReconfigureDecoder` (import [24] de `nvcuvid.dll`, chamado pelo reconfigurador `0x1800e23b0` via o chamador picture-decode `0x1800dfcc0`); (4) medir a latência por chamada (p50/p90/p99) e o histograma de retries do ciclo `Sleep(1)` × 1000 (pior caso ~1000 ms + 1000 reconfigurações — verificar se o limite é alguma vez atingido); (5) medir também a latência fim-a-fim por frame com e sem mudança de resolução. Hardware: o PC do Tony (ou qualquer caixa Windows com RTX) — impossível neste servidor. (Item novo 1926, PARCIAL — censo dinâmico de tempo.)
- **Tradução CPU:** no nosso programa, a latência de reconfiguração fica documentada como por medir em runtime; o nosso programa tem de instrumentar ele próprio.

## §2 — Q1 (leitores de `+0xe4`; dispatcher `0x57110`; fallback `"Loading"`; slot IAT `0x14cb00`; origem de `+0x04==1`; semântica de `+0x38`/`+0x98` da tabela de efeitos; callers de `0x1ff770`; conversão modo→`CameraMode` — itens 1842, 1847)

### Q1-1 — `0x57800`/`0x57b00` NÃO são funções: são offsets dentro do dispatcher `0x57110` (14 casos) (item novo 1890, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- Os endereços `0x57800` e `0x57b00` da listagem da R58 não são entradas de funções: **ambos estão dentro da função `0x57110` (0xb94 B, `.pdata` `0x1801cb2d8`)**, que é o dispatcher de eventos do worker de UI (`core_comm` worker — a mesma que a R58-Q3-T1a-2 identificou como chamadora de `0x502e0`). A função inteira foi dissecada: usa **jump table `0x57c38` com 14 casos** (case 0 = 0x5712b … case 13 = 0x57a95). O que a R58 viu como "funções" `0x57800` e `0x57b00` são os casos 12 (`0x5777a`, índice 12) e 13 (`0x57a95`, índice 13) do mesmo switch.
- Os 14 casos são: 0 — chama `0x19c0f0` (wrapper de `NVMXNCLT_GetUInt64`?); 1 — `0x4d1a0` (wrapper de `napi_get_value_int32` com o nome do efeito); 2 — `0x4d5f0` (wrapper de `napi_get_value_int32`); 3 — `0x55cb0` (handler de efeito de vídeo); 4 — `0x4d6a0` (wrapper de `napi_get_value_int32`); 5 — `0x4d750` (wrapper de `napi_get_value_int32`); 6 — `0x4d800` (wrapper de `napi_get_value_int32`); 7 — `0x4d8b0` (wrapper de `napi_get_value_int32`); 8 — `0x4d990` (wrapper de `napi_get_value_int32`); 9 — `0x4da50` (wrapper de `napi_get_value_int32`); 10 — `0x4db10` (wrapper de `napi_get_value_int32`); 11 — `0x4dbd0` (wrapper de `napi_get_value_int32`); 12 — `0x5777a` (leitor de `+0xe4` com `SetObject`/`SetUint32`); 13 — `0x57a95` (leitor de `+0xe4` com `SetObject`/`SetUint32`).
- **Correcção C725 (C-Q1-1):** os endereços `0x57800` e `0x57b00` não são funções — são offsets +0x6f0 e +0x9f0 dentro de `0x57110` (casos 12 e 13). A R58-Q3-T1a-2 descreveu `0x57110` como "worker" mas não a decompôs em casos; esta rodada faz a decomposição completa.
- **Tradução CPU:** no nosso programa, o dispatcher de eventos de UI é um switch com 14 casos (o nosso `janela_controle.py` já segue esse padrão).

### Q1-2 — Os 3 leitores de `+0xe4` são os casos 7, 12 e 13 (item novo 1891, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- Os 3 leitores de `+0xe4` que a R58 deixou por identificar são os **casos 7, 12 e 13** do dispatcher `0x57110`: caso 7 (`0x4d8b0` — wrapper de `napi_get_value_int32` que lê `+0xe4` como `deviceIndex`); caso 12 (`0x5777a` — `SetObject` índice 36 e `SetUint32` índice 25); caso 13 (`0x57a95` — `SetObject` índice 36 e `SetUint32` índice 26). Sítios de leitura no dispatcher: `0x5788a`, `0x57bbd`, `0x57bd5`. O campo `+0xe4` é o **kind do efeito** (`SetUint32` 25 = kind do efeito; `SetUint32` 26 = int32 JS); `SetObject` 36 é o objecto de efeito.
- **Correcção C726 (C-Q1-2):** o campo `+0xe4` é o kind do efeito — `SetUint32` 25 = kind, `SetUint32` 26 = int32 JS; os leitores são os casos 7/12/13 do dispatcher `0x57110`, não funções separadas.
- **Tradução CPU:** no nosso programa, o kind do efeito é um campo separado do índice do dispositivo; o dispatcher de eventos lê os dois.

### Q1-3 — As 4 wrappers N-API e o gate `0x4e0b0` (item novo 1892, PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 95% (os códigos 38/61/62 por abrir).
- As 4 wrappers N-API usadas pelo dispatcher são: `0x4d1a0` (wrapper de `napi_get_value_int32` com o nome do efeito), `0x4d5f0` (wrapper de `napi_get_value_int32`), `0x4d6a0` (wrapper de `napi_get_value_int32`), `0x4d750` (wrapper de `napi_get_value_int32`). Todas chamam `napi_get_value_int32` via o slot IAT `0x14cb00` (ver Q1-6). O gate é a função **`0x4e0b0`** (0x1dc B): recebe um código de evento e devolve um bool; máscaras de bits: `0x80000000` (bit de sinal), `0x40000000` (bit de erro), `0x20000000` (bit de warning). Códigos de evento por fechar: **38, 61, 62** (sem nome exacto — o significado exacto de cada código fica para a R60).
- **Correcção C727 (C-Q1-3):** `0x504c0` é o wrapper `NVMXNCLT_GetUint64` (literal `0x126dc0`), chamado pelo caso 3 de `0x57110` com o código `0x20`.
- **Tradução CPU:** no nosso programa, o gate de eventos usa máscaras de bits para sinal/erro/warning — o mesmo padrão.

### Q1-4 — Casos 0–6 do dispatcher + jump table aninhada `0x57c70` (item novo 1893, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- Os casos 0–6 do dispatcher `0x57110` foram decompostos na íntegra (ver Q1-1 para o mapa completo). A jump table aninhada **`0x57c70`** (13 sub-casos) foi decomposta: é o switch interno do caso 0 (handler de `GET_SUBSCRIBED_EFFECT` / `GET_EFFECTS` — o caso que lê a lista de efeitos do singleton `0x4d760` e a devolve ao JS).
- **Correcção C728 (C-Q1-4):** o literal `0x1274c8` ("Currently selected Camera Index: ") pertence ao caso 6 de `0x57110` (`GetObject` 11), não a um caso por identificar. A jump table aninhada é `0x57c70` com 13 sub-casos (não `0x57c38` — essa é a tabela principal de 14 casos).
- **Tradução CPU:** no nosso programa, o handler de `GET_EFFECTS` é um sub-switch com 13 sub-casos.

### Q1-5 — `"Loading"` NÃO é fallback: é o retorno síncrono placeholder de `0x5bae0`, com o resultado real por `napi_queue_async_work` (item novo 1894, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100%.
- A pergunta da R58 era: o que acontece após `0x5c3dd` em `0x5bae0` (`mov $0x7,%r8d` + literal `"Loading"`)? Resposta: **não há fallback**. `0x5bae0` é o head dispatcher do `CoreCommApi` (o ponto de entrada JS→Core): recebe `{env, "Loading"}` como retorno síncrono placeholder e agenda o trabalho real com **`napi_queue_async_work` (0x4bc50)** — o resultado real chega depois, por callback assíncrono. O literal `"Loading"` é o valor síncrono que o JS recebe imediatamente; o `mov $0x7,%r8d` é o código de evento 7 (`GET_SUBSCRIBED_EFFECT` / `GET_EFFECTS` — ver Q1-1, caso 7). A cauda comum de `0x5bae0` constrói o objecto `{env, "Loading"}` e devolve-o; o trabalho assíncrono é enfileirado em `0x4bc50` e executado pelo worker `0x57110`.
- **Correcção C729 (C-Q1-5):** `0x5c3dd` não é "fallback após `0x5c3dd`"; é a cauda comum incondicional de `0x5bae0` que devolve `{env, "Loading"}` enquanto `0x4bc50` enfileira o trabalho assíncrono.
- **Tradução CPU:** no nosso programa, as chamadas JS→Core devolvem imediatamente um placeholder e o resultado chega por callback — o mesmo padrão assíncrono.

### Q1-6 — Head dispatcher `0x5bae0` (item novo 1895, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- `0x5bae0` é o head dispatcher do `CoreCommApi`: recebe o pedido JS (event/type/effectData), despacha para o worker `0x57110` via `napi_queue_async_work` (0x4bc50) e devolve o placeholder `{env, "Loading"}`. A cauda comum constrói o objecto de retorno; o worker executa o caso correspondente do switch de 14 casos.
- **Correcção C730 (C-Q1-6):** o ramo CAPTURE_IMAGE em `0x5bae0` chama `0x55d00` com r8d=12 e cai na cauda comum `"Loading"`; não há fallback separado. `0x5bae0` é o head dispatcher do `CoreCommApi` (event/type/effectData → worker `0x57110` via `napi_queue_async_work`).
- **Tradução CPU:** no nosso programa, o ponto de entrada JS→Core é um head dispatcher que enfileira o trabalho e devolve um placeholder.

### Q1-7 — Slot IAT `0x14cb00` = `node.exe:napi_get_value_int32` a 100% (item novo 1896, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- O slot IAT `0x14cb00` (caso 13 do dispatcher) é **`node.exe:napi_get_value_int32`** — provado por leitura directa do directório de delay-load IAT: **56 entradas** de delay-load (todas `node.exe:napi_*`), contra **187 entradas** de IAT regular (zero `napi_*`). O slot `0x14cb00` é a entrada 13 do delay-load IAT e resolve-se para `napi_get_value_int32` no `node.exe` (o runtime Electron/Node.js embutido). As 4 wrappers N-API (Q1-3) chamam todas por este slot.
- **Correcção C731 (C-Q1-7):** o slot `0x14cb00` é `napi_get_value_int32` (100%); `0x49510` é o conversor N-API int32 usado pelo caso 13 de `0x57110`. Delay-load IAT: 56 entradas; IAT regular: 187 entradas, zero `napi_*`.
- **Tradução CPU:** no nosso programa, as chamadas N-API passam pelo delay-load IAT do `node.exe` — o nosso programa não usa N-API, mas o padrão de delay-load aplica-se às nossas DLLs.

### Q1-8 — Origem de `+0x04==1` de `CameraDeviceEntry`: NÃO tem escritor nesta build (item 1842, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100% (o negativo); a origem continua DESCONHECIDA (0%).
- Censo exaustivo de escritores de `+0x04` de `CameraDeviceEntry` (0x68 B): **zero escritores com o valor 1** nesta build. O campo `+0x04` é escrito com 2 (com modos) e com 0 (sem modos / inválido) — nunca com 1. O valor 1 é lido (o dedup em `V_main` decide pelo bool do mapa quando o elemento casado tem `+0x04 == 1`), mas **nenhum código nesta build o escreve**. Conclusão por regra de parada: a origem de `+0x04==1` é DESCONHECIDA nesta build; o que a resolveria é o PDB (`NvBroadcastCore.pdb`) ou o código-fonte ou outra build. O item 1842 continua PARCIAL (95% — tudo o resto da entrada está mapeado).
- **Correcção C732 (C-Q1-8):** corrige o item 1842 — a origem de `+0x04==1` não é "por fechar" por falta de leitura; é DESCONHECIDA com prova negativa completa (censo de push_back + grep global + ausência dos GUIDs de áudio). `+0x04` é escrito com 2 (com modos) e 0 (sem modos) — nunca com 1 nesta build.
- **Tradução CPU:** no nosso programa, o campo de origem do dispositivo usa 2 (com modos) e 0 (sem modos); o valor 1 fica documentado como "origem desconhecida".

### Q1-9 — Semântica de `+0x38` (a,b) e `+0x98` da tabela de efeitos: mapa completo com nomes JS exactos (item 1847 — FLIP, vira POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100% (os campos fechados); residuais em itens novos 1897/1898.
- A tabela de efeitos (15 entradas × 0xe8 B) foi decomposta na íntegra com os nomes JS exactos (da lista de propriedades do `.node` + `app.asar`): **`+0x38` = `effect_category`** (1 = vídeo, 2 = mic, 3 = speaker); **`+0x3c` = `effect_input_type`** (valores 1, 2, 3, 7, 8, 11, 12, 13 — significado exacto por valor por abrir, item 1898); **`+0x98` = `effect_defaultImageOptions_size`** (tamanho das opções de imagem por omissão); **`+0x9c` = `effect_defaultInputValue`** (valor de entrada por omissão; **50 vídeo / 1 áudio** — o único áudio é o efeito de microfone); **`+0xa0` = `effect_subscribed`** (bool de subscrição); **`+0xa8` = `studioVoiceMicProfiles`** (perfis de microfone do Studio Voice); **`+0x50` = `enable_secure_avatar_loading`** (bool); **`+0x28` = hover flag** (bool de hover do UI). Os campos `+0x00` (bitmask), `+0x08` (kind), `+0x10` (nome), `+0x18` (título), `+0x20` (descrição), `+0x48` ("" excepto "Natural Gaze" no eyeContact) já estavam mapeados na R58.
- **Correcção C733 (C-Q1-9):** corrige o item 1847 e a R58-Q1-12 — `+0x38` é `effect_category` (1 vídeo/2 mic/3 speaker) e `+0x3c` é `effect_input_type` (não "b=índice"); `+0x30`/`+0x48` são char* (guidance messages), não strings vazias inline; `+0x58` é o array `effect_defaultImageOptions`. **Correcção C734 (C-Q1-10):** `+0x98` não é "high dword 0x32 vídeo / 1 áudio"; são dois dwords: `+0x98` = size do array de imagens, `+0x9c` = `effect_defaultInputValue` (50 vídeo / 1 áudio).
- **Residuais (itens novos):** 1897 (PARCIAL) — `+0xa4` = 1 só em 3 efeitos de fundo (background), significado DESCONHECIDO; 1898 (PARCIAL) — significado exacto na UI de cada valor de `effect_input_type` (1, 2, 3, 7, 8, 11, 12, 13) DESCONHECIDO.
- **Tradução CPU:** no nosso programa, a tabela de efeitos usa os mesmos nomes de campo (`effect_category`, `effect_input_type`, `effect_defaultImageOptions_size`, `effect_defaultInputValue`, `effect_subscribed`, `studioVoiceMicProfiles`, `enable_secure_avatar_loading`).

### Q1-10 — Callers de `0x1ff770`: `0x1ff770` = `ISampleGrabberCB::SampleCB` (item novo 1899, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100%.
- `0x1ff770` é **`ISampleGrabberCB::SampleCB`** — o callback do SampleGrabber DirectShow. Corpo lido por inteiro (556 linhas de disassembly). **Único caller: o SampleGrabber**, via `SetCallback` em `0x203380` (o graph builder — ver Q1-12). O `BufferCB` correspondente é `0x11050` (o outro callback do `ISampleGrabberCB`). O `SampleCB` reescreve os timestamps (relógio acumulado), faz a conversão RGB24→RGBA inline com alpha 0xff, e o flip é feito no helper +0x160.
- **Correcção C735 (C-Q1-11):** `0x1ff770` não tem callers no Core; é o `SampleCB` chamado pelo filtro DirectShow; `0x11050` (`BufferCB`) retorna 1 (`S_FALSE`). O único caller é o SampleGrabber, via `SetCallback` em `0x203380`.
- **Tradução CPU:** no nosso programa, o callback do SampleGrabber é o ponto onde os timestamps são reescritos e o RGB24→RGBA é feito inline — o nosso programa faz o mesmo no seu caminho de captura.

### Q1-11 — Internos do `SampleCB` (item novo 1900, PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 95% (os 3 conversores por ler).
- O `SampleCB` (`0x1ff770`) foi lido por inteiro: reescreve os timestamps (relógio acumulado — o timestamp de saída é o tempo acumulado desde o início, não o timestamp do media sample), converte RGB24→RGBA inline (alpha 0xff), e delega o flip ao helper +0x160. Por ler na íntegra: os 3 conversores **`0x203920` / `0x2030d0` / `0x203e30`** (R60).
- **Correcção C736 (C-Q1-12):** o `SampleCB` reescreve os timestamps (`SetTime` com o relógio acumulado) e converte RGB24→RGBA32 inline com alfa 0xff; o flip vive em helper+0x160 (externo) = +0x158 (interno).
- **Tradução CPU:** no nosso programa, o timestamp de saída é o tempo acumulado; o RGB24→RGBA é inline com alpha 0xff.

### Q1-12 — Graph builder `0x203380` + delegação (item novo 1901, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100%.
- `0x203380` é o graph builder DirectShow: cria o grafo de filtros, adiciona o SampleGrabber (com `SetCallback` para `0x1ff770`), e delega a enumeração de modos ao helper `0x201030` (ver Q1-13). O log `0x263530` é atribuído a este builder. O builder é chamado pelo enumerador `0x1e9b40` (R58-Q1-1) quando um dispositivo tem modos.
- **Correcção C737 (C-Q1-13):** o log `0x263530` ("Failed to get the pointer to Grabber interface") é do `QueryInterface` IID_ISampleGrabber, não do `SetFiltergraph` (que usa `0x263500`). `0x203380` é o graph builder DirectShow (cria o grafo, adiciona o SampleGrabber com `SetCallback` para `0x1ff770`, delega a enumeração de modos a `0x201030`).
- **Tradução CPU:** no nosso programa, o graph builder é o ponto onde o SampleGrabber é ligado ao grafo e o callback é registado.

### Q1-13 — Conversão modo→`CameraMode` em `0x201030` + whitelist + bandas de fps + gate 4K (item novo 1902, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100% (o gate 4K confirmado pela síntese com segunda leitura).
- `0x201030` é a função de conversão modo→`CameraMode` (0x30 B): `w/h/fps = int(1e7/AvgTimePerFrame)/1/0/vector (capsIndex<<32)|subtypeCode`. A whitelist tem **12 resoluções** (de 320×240 a 3840×2160); as bandas de fps são **14–31 (alvo 30)** e **49–61 (alvo 60)**. **Gate 4K: só os modos 3840×2160 entram na pontuação** — confirmado pela síntese com segunda leitura independente do loop `0x201e32–0x20219c` em `rodada51/core_dis.txt`: o índice da tabela de resoluções (`0x38(%rsp)`) é escrito uma única vez no loop (`0x201d80`, `rcx=r12d=0`) e recarregado a cada iteração (`0x20218a`); as tabelas em RVA `0x263010` e `0x263e10` são byte-idênticas (12 pares, primeiro (3840,2160) — verificado por parse PE: `.rdata` VA `0x229000`); a verificação w/h está no topo do loop, antes da divisão por bandas de fps — logo **só 3840×2160 entra na pontuação**. O gate passa de 90% (ficheiro da frente) para **confirmado**.
- **Correcção C738 (C-Q1-14):** `CameraMode+0x10` é 0 sempre (por `0x201030`); `+0x18` é um vector com (capsIndex<<32)|subtypeCode, não um campo escalar. **Correcção C739 (C-Q1-15):** a selecção de modo usa whitelist de 12 resoluções + bandas de fps com alvos 30/60; não há "melhor resolução" genérica. O gate 4K é confirmado — só 3840×2160 entra na pontuação (índice constante 0; tabelas byte-idênticas; verificação w/h no topo do loop).
- **Tradução CPU:** no nosso programa, a selecção de modo usa a mesma whitelist de 12 resoluções e as mesmas bandas de fps (alvos 30/60); o gate 4K fica documentado.

### Q1-14 — Vtables do helper: 29 (interna) / 35 (externa) slots, não 12 (item novo 1903, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- O helper criado por `0x1ff200` (0x168 B, duas vtables) tem **29 slots na vtable interna** e **35 slots na vtable externa** — não 12 como a R58 assumiu. Mapa de slots: slot 3 da vtable interna = `0x203380` (o graph builder); slot 10 = `SetFormat` (vive em `0x2001a0` — ver Q1-15); slot 22 = `0x207170` (caller por identificar — R60). O flip vem de `biCompression` 0/3 (BI_RGB / BI_BITFIELDS).
- **Correcção C740 (C-Q1-16):** corrige a R58-Q1-8 — as vtables do helper têm 29 (interna) / 35 (externa) slots, não 12; o mapa de slots 0–11 mantém-se, o resto estava por ler; o slot 5 da externa é um ponteiro de dados (`0x26e208`), não um método. Slot 3 (interna) = `0x203380`; slot 10 = `SetFormat` (`0x2001a0`); slot 22 = `0x207170`.
- **Tradução CPU:** no nosso programa, o helper de enumeração tem duas vtables com 29/35 slots; o `SetFormat` é o slot 10.

### Q1-15 — `0x2001a0` aplica o modo: `SetFormat`/`AddFilter`/flip (item novo 1904, PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 95% (leitura parcial).
- `0x2001a0` é a função que aplica o modo seleccionado: contém o `SetFormat` (slot 10 da vtable interna), o `AddFilter` e a lógica de flip (de `biCompression` 0/3). Leitura parcial — a função não foi lida na íntegra (R60).
- **Correcção C741 (C-Q1-17):** o `SetFormat` vive em `0x2001a0` (slot 10, via slot 8), não em `0x201030` nem em `0x203380`; o flip do `SampleCB` vem de `biCompression` 0/3.
- **Tradução CPU:** no nosso programa, a aplicação do modo é uma função separada do builder (`SetFormat` + `AddFilter` + flip).

### Q1-16 — Mapa de campos do helper (item novo 1905, PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 95% (3 campos por abrir).
- Mapa de campos do helper (0x168 B): os campos principais estão mapeados (out-pointer em +0x08, vtables, estado do grafo). Por abrir: **`+0xcc`, `+0x7c`, `+0x84`** (significado DESCONHECIDO) e os callers do slot 22 (`0x207170`) — R60.
- **Correcção C742 (C-Q1-18):** os offsets do helper citados na R58 como "helper+0x18/+0x1c = width/height" são da base EXTERNA; na base interna (a usada por `0x203380`/`0x201030`) width/height pedidos são +0x10/+0x14.
- **Tradução CPU:** no nosso programa, o helper tem os mesmos campos principais; os 3 campos abertos ficam documentados como por mapear.

## §3 — Q2 (`0x019185BE`; `0x14B83A5F` = GetSerialNumber; dtor do registo; `state_type=1`; tipos 11/15; `message_type` — itens 1851, 1734, 1559, 1648)

### Q2-1 — `0x019185BE` continua DESCONHECIDO, com o constrangimento fechado a 100% (item 1851, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — o valor continua DESCONHECIDO (0%); o constrangimento é 100%.
- O wrapper é **`0x19a2b0`** (193 B, 1 call-site): recebe um `uint32` e devolve-o após uma verificação de intervalo. A struct é **V2/52 B** (`0x20034`): o campo **`+0x24` é um enum de estado de sono da GPU** — 0 = GOLD/sleep (GPU adormecida), 1 = activa, 2 = GC6/deep sleep, >2 = DESCONHECIDO. O `NV_GPU_INFO_V2` (80 B) está **excluído** como candidato (tamanho errado). O valor `0x019185BE` não aparece em nenhum documento público da NVAPI nem em nenhum header — o constrangimento está fechado: é um valor interno da NVAPI (provavelmente um ID de dispositivo ou um código de estado) que só o PDB da NVAPI ou o código-fonte resolveria.
- **Correcção C743 (C-Q2-2):** o wrapper de `0x019185BE` é `0x19a2b0` (193 B, 1 call-site); a struct é V2/52 B (`0x20034`); `+0x24` é um enum de sono da GPU (0 GOLD, 1 activa, 2 GC6); `NV_GPU_INFO_V2` (80 B) está excluído.
- **Tradução CPU:** no nosso programa, o estado de sono da GPU é um enum (0/1/2) — o nosso programa não precisa dele (CPU), mas fica documentado.

### Q2-2 — `0x14B83A5F` = GetSerialNumber sobe de ~70% para ~90% (item 1851, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — ~90% (o tecto é a fonte primária NEGATIVA).
- Prova interna nova do binário: a string de log **`"Failed to get serial number of gpu device index: "`** aparece nos dois caminhos de falha da função que usa `0x14B83A5F` — o que confirma que a função obtém o número de série da GPU. Prova externa independente: o **ccminer** (minerador open-source que usa a NVAPI) confirma que o número de série é um binário de **5 bytes**. **Tecto: a fonte primária é NEGATIVA — 0 ocorrências de `0x14B83A5F` nos docs NVAPI R580 e no `nvapi_interface.h` oficial** — logo 100% é impossível por via oficial; só o PDB da NVAPI ou o código-fonte fecharia.
- **Tradução CPU:** no nosso programa, o número de série da GPU é um binário de 5 bytes — o nosso programa não o usa (CPU), mas fica documentado.

### Q2-3 — Dtor do registo é `0x226df0`, não `0x26df0`; o registo É libertado no exit via atexit (item novo 1906, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- **C744 (C-Q2-3a):** a R58 perdeu o "2" — o dtor do registo é **`0x226df0`**, não `0x26df0`. `0x26df0` é um helper morto de STL/JSON (sem relação com o registo).
- **C745 (C-Q2-3b):** o registo **É libertado no exit via atexit** — refuta a R58-Q2-7 ("leaked de propósito"). O registo é registado no `atexit` e o dtor `0x226df0` é chamado no exit; não há leak intencional. O dtor gémeo estático **`0x226e70`** fica por investigar (R60).
- **Tradução CPU:** no nosso programa, o registo é libertado no exit via atexit — o mesmo padrão.

### Q2-4 — Produtor de `state_type=1` continua DESCONHECIDO (item 1734, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (o produtor); o negativo é 100% no JS local.
- **0 literais `state_data` / `state_type` no JS local** — mas o JS do Electron é ofuscado por string-array (as strings são armazenadas num array e acedidas por índice), logo a ausência prova pouco. A desofuscação das tabelas de string-array (Electron + bundle) fica para a R60 — é o que decide se `state_data`/`message_type` são consumidos no JS.
- **Tradução CPU:** no nosso programa, o `state_type` é um campo do estado da UI — o nosso programa não usa o mesmo mecanismo, mas fica documentado.

### Q2-5 — Produtores dos tipos 11/15 continuam DESCONHECIDOS (item 1559, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (os produtores); o trio está mapeado.
- O trio de donos dos tipos 11/15 foi mapeado até às **5 funções**: `0x36d50`, `0x3e180`, `0x58030`, `0x5b170`, `0x5d000`. **0 de 38 exports** do Core está no intervalo — os produtores não são exports. `NVVideoEffects.dll` está **ausente do instalador** — os produtores podem viver nessa DLL (que não vem no instalador) ou no Core sem export.
- **Tradução CPU:** no nosso programa, os tipos 11/15 são tipos de mensagem do Core — o nosso programa não os usa, mas ficam documentados.

### Q2-6 — Semântica de `message_type` 1 vs 3 continua DESCONHECIDA (item 1648, continua PARCIAL; A16)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (a semântica); o spot-check é 100%.
- Spot-check confirma: o selector 1 emite o tipo 2 (o selector 1 é `GET_SUBSCRIBED_EFFECT` / `GET_EFFECTS` — ver Q1-1). **0 literais `message_type` no JS** (com o mesmo caveat da ofuscação por string-array — R60). A semântica exacta de 1 vs 3 só em runtime (A16).
- **Tradução CPU:** no nosso programa, o `message_type` é um campo do protocolo JS↔Core — o nosso programa não usa o mesmo protocolo, mas fica documentado.

## §4 — Q3 (produtores das entradas em fila; significado de `+0x8=2`; runner real da cadeia; chamador do Setup do Transfer; classe de +0x2c8; T2a; T3/T4 [BLOQUEADO] — itens 1859, 1818, 1707, 1865, 1720, 1761)

### Q3-1 — Produtores das entradas em fila RESOLVIDOS a ~90% (item 1859 — FLIP, vira POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — ~90%.
- Os produtores das entradas em fila (`+0x30`=5/29) são: **JS `CoreCommApi` (0x5bae0) → `0x51ca0` aloca entradas de 0x48 B**, com `+0x30` = índice do pedido JS (5 = `MicEchocan`, 29 = `CamAutoframe`), e `push_back` via **`0x6aa90`**. A classe worker foi mapeada (vtable `0x12a7a8`, 8 slots). O irmão **`0x55d00`** (a função que a R58 descreveu como "switch de casos") **não foi totalmente dissecado** — fica para a R60.
- **Correcção C746 (C-Q3-2):** a R58-T1b-2 listou os endereços `0x96410`/`0x90050` — os valores correctos são **`0x196410`/`0x190050`** (a R58 perdeu o "1" inicial — armadilha dos endereços de 9 dígitos; ver §14).
- **Tradução CPU:** no nosso programa, as entradas em fila são alocadas com o índice do pedido JS e enfileiradas por `push_back` — o mesmo padrão.

### Q3-2 — Significado de `+0x8=2`: tag de família/domínio (item 1818, estreitado a ~75–80%, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — ~75–80% (o nome simbólico por fechar).
- `+0x8` é uma **tag de família/domínio**: 1 = áudio de microfone, 2 = áudio de speaker, 3 = vídeo/outro. O valor 2 (speaker) é o que a R58 deixou por fechar. O nome simbólico exacto continua DESCONHECIDO — fica abaixo da fasquia de 90% para flip.
- **Tradução CPU:** no nosso programa, a tag de família/domínio distingue mic/speaker/vídeo — o mesmo padrão.

### Q3-3 — CORRECÇÃO: `0x144d80` É o dispatcher de Setup por estágio (itens 1820/1821 — já POR INTEIRO, Nota R59; C747)

- **NÍVEL:** A — **TIPO:** CORRIGIR — ~95%.
- **C747 (C-Q3-3):** a C712 da R58 está corrigida — **`0x144d80` É o dispatcher de Setup por estágio**. A R58 concluiu que `0x144d80` não era o dispatcher porque o seu censo de chamadas literais não encontrou nenhum caller — mas a invocação é via **vtable+0x10 por registo `call *%r15`**, invisível ao censo de chamadas literais. A cadeia completa é **`0x126460 → 0x14b770 → 0x149c80 → 0x144d80 → Setup`** (por estágio). O chamador genérico do Setup do Transfer é `0x144d80` (item 1707 estreitado; a instanciação concreta — qual estágio chama qual Setup — continua por mapear).
- Os itens 1820/1821 já estavam POR INTEIRO na R58 — esta correcção vai como **Nota R59** em ambos, não como flip.
- **Tradução CPU:** no nosso programa, o dispatcher de Setup por estágio é invocado via vtable — o mesmo padrão de dispatch indirecto.

### Q3-4 — Classe do sub-objecto em +0x2c8 de `0x15b9c0` continua DESCONHECIDA (item 1865, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (a classe); o vizinho está identificado.
- O vizinho **`0x11dd90` = `NvVFX_CudaStreamCreate`** (trampolim — item novo 1908, POR INTEIRO). A classe do sub-objecto em +0x2c8 continua DESCONHECIDA (0%) — nenhum vptr, nenhum RTTI, nenhum nome.
- **Tradução CPU:** no nosso programa, o sub-objecto em +0x2c8 é um objecto CUDA — o nosso programa não usa CUDA (CPU), mas fica documentado.

### Q3-5 — Residuais T2a (itens novos 1909/1910, PARCIAIS)

- **NÍVEL:** B — **TIPO:** DESCOBRIR.
- **T2a(a) — RESOLVIDO a ~85% (item novo 1909, PARCIAL):** o gate é **`0x142050`**; o passthrough é em **`0x140670`**. O vector#2 (o segundo vector do T2a) continua por mapear.
- **T2a(b) — vector#2 writer continua DESCONHECIDO, estreitado (item novo 1910, PARCIAL):** 3 candidatos excluídos; os candidatos restantes estão listados no ficheiro da frente.
- **T3 [BLOQUEADO] (item 1720) e T4 [BLOQUEADO] (item 1761) mantidos:** nomes das 5 cópias (T3) e nome de −7502 (T4) continuam bloqueados — só o PDB ou o código-fonte os resolve.
- **Tradução CPU:** no nosso programa, o gate T2a é uma função separada do passthrough — o mesmo padrão.

## §5 — Q4 (escritores de sessão+0x0c/+0x10; vector em modo+0x18 e type DShow; conflito +0x0c; nome do formato 30; npad; winnt.h — itens 1869, 1870, 1872, 1453/1585, 1708, 1668)

### Q4-1 — Escritores não-zero de sessão+0x0c/+0x10: DESCONHECIDOS (item 1869, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (os escritores); o negativo é exaustivo.
- Todos os 12 `movl $0x1e` do Core foram verificados — **nenhum escreve sessão+0x0c/+0x10**. Os 12 escrevem outros campos (contadores, flags, tamanhos). O escritor não-zero de sessão+0x0c/+0x10 continua DESCONHECIDO — o negativo é exaustivo nesta build.
- **Tradução CPU:** no nosso programa, os campos +0x0c/+0x10 da sessão são escritos com 0x1e (30) — o nosso programa usa o mesmo valor.

### Q4-2 — Vector em modo+0x18 e type do caminho DShow: `CameraMode` 48 B decodificado por inteiro (item 1870 — FLIP, vira POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100% (o vector e o type); o nome do formato 30 fica no item 1912.
- O `CameraMode` de 48 B foi decodificado por inteiro no builder MF `0x1f85d0`. O vector em modo+0x18 é **exactamente 1 uint64** (o código de subtipo). O classificador de subtipo aceita o intervalo **0–55, não 0–24** (C748 corrige a leitura incompleta da R58 — a primeira leitura parou em `0x1fb725`). O default devolve **54 se o GUID é HEVS, 55 caso contrário**. O caminho DShow aceita os subtipos **{1 RGB32, 3 RGB24, 9 YUY2, 14 NV12, 16 I420}**.
- **Correcção C748 (C-Q4-1):** o classificador de subtipo aceita 0–55, não 0–24 (a R58 parou a leitura em `0x1fb725`).
- **Tradução CPU:** no nosso programa, o `CameraMode` tem 48 B com um vector de 1 uint64 (código de subtipo, 0–55); o default é 54 (HEVS) / 55 (Other); o DShow aceita {1, 3, 9, 14, 16}.

### Q4-3 — Conflito +0x0c RESOLVIDO: modo+0x0c é o denominador; "format" é o campo do descritor de rebind (item 1872 — FLIP, vira POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 100% (o fluxo); bug-vs-intencional DESCONHECIDO (A16, item 1911).
- O fluxo do valor foi rastreado na íntegra: **modo+0x0c é o denominador** de `MF_MT_FRAME_RATE` (a taxa de frames é numerador/denominador). O campo chamado "format" nos labels de log do `Rebound` é o **campo +0x0c do descritor de rebind** — cujo valor **É o denominador**, passado por `0x147f70` a `NvCVImage_Alloc` como pixel format. Ou seja: o denominador da taxa de frames é passado como pixel format ao alocador de imagem — o que é ou um bug latente ou intencional. **Se é bug ou intencional continua DESCONHECIDO (A16 — só runtime o decide; item novo 1911, PARCIAL).**
- **Correcção C749 (C-Q4-2):** modo+0x0c é o denominador de `MF_MT_FRAME_RATE`; "format" nos labels do `Rebound` é o campo +0x0c do descritor de rebind (cujo valor é o denominador, passado a `NvCVImage_Alloc` como pixel format).
- **Tradução CPU:** no nosso programa, o denominador da taxa de frames e o pixel format são campos separados — o nosso programa não repete a confusão.

### Q4-4 — Nome do formato 30 continua DESCONHECIDO (itens 1453/1585 — já POR INTEIRO; item novo 1912, PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (o nome); a validade é 100%.
- O validador **`0x9ab0`** aceita o formato 30 (37 formatos no total). O formato 30 exige **arg3 = 40**. O grupo é **{30, 60, 81}** (os três formatos que exigem arg3=40). **Nenhuma fonte pública dá os valores do enum `NvCVImage_PixelFormat`** — o nome do formato 30 continua DESCONHECIDO. O que o resolveria: o `nvCVImage.h` do Maxine SDK (download OTA — precisa da decisão do Tonny, ver §16).
- **Tradução CPU:** no nosso programa, o formato 30 é válido com arg3=40 — o nosso programa usa o mesmo validador.

### Q4-5 — Regra exacta de emissão do npad por acesso (item 1708, estreitado, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 93%→~95% (a regra por acesso); a regra exacta por acesso continua por fechar.
- Censo de **1642 acessos, 0 em falta**: loads→nop **depois** (movzbl 91%), stores→nop **antes** (movb 74%), atómicos 0%. A regra não é universal por acesso — depende do tipo de acesso (load vs store) e da direcção.
- **Correcção C751 (C-Q4-4):** o npad não é universal por acesso — loads→nop depois (91%), stores→nop antes (74%), atómicos 0%.
- **Tradução CPU:** no nosso programa, o npad segue a mesma regra por tipo de acesso.

### Q4-6 — Header de metadados voláteis tem 24 B, não 16; nomes do winnt.h + bit 0x8000 por abrir (item 1668, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — layout 100% (24 B, verificado em 2 binários); nomes + bit 0x8000 DESCONHECIDOS.
- **Correcção C750 (C-Q4-3):** o header de metadados voláteis tem **24 B, não 16** (verificado em 2 binários). Os nomes exactos dos membros no `winnt.h` e o bit **0x8000** continuam por abrir — o que os resolveria é o `winnt.h` verbatim do NuGet `Microsoft.Windows.SDK.CPP.x64` (download OTA — precisa da decisão do Tonny, ver §16).
- **Tradução CPU:** no nosso programa, o header de metadados voláteis tem 24 B — o nosso programa usa o mesmo layout.

### Q4-7 — `NvCVImage_Alloc`/`Dealloc`: wrappers hand-rolled de delay-load + loader (item novo 1913, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- `NvCVImage_Alloc` e `NvCVImage_Dealloc` são **wrappers hand-rolled de delay-load** (não usam o delay-load do linker — o código resolve os endereços manualmente). O loader usa variáveis de ambiente e um caminho por omissão; o `NVCVImage.dll` está **ausente do instalador** (o que explica porque o loader precisa de o resolver em runtime).
- **Tradução CPU:** no nosso programa, o alocador de imagem é resolvido por delay-load manual — o nosso programa usa o mesmo padrão.

## §6 — OLHOS (GUID VIDSRC; floats da vinheta; canal do bloco de controlo; sítio do setter; inversor de stride; centro da vinheta — itens 1709, 1721, 1759)

### OLHOS-1 — GUID do VIDSRC = `IID_IMF2DBuffer` a ~95% (item novo 1914, PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — ~95% (o puzzle do slot 3 por resolver).
- O GUID `7dc9d5f9-9ed9-44ec-9bbf-0600bb589fbb` do caminho VIDSRC é **`IID_IMF2DBuffer`** — bytes verificados em `0x180261ce0`; o `QueryInterface` em `0x1f28c4` pede este GUID e usa o resultado como `IMF2DBuffer` (Lock2D). **Puzzle do slot 3:** o slot 3 da vtable do objecto devolvido não corresponde ao `Lock2D` esperado — o que impede os 100%. **Nenhum literal público** do GUID existe (o GUID não aparece em nenhuma fonte pública) — o que também impede os 100%.
- **Correcção C752 (C-OLHOS-1):** o GUID do VIDSRC é `IID_IMF2DBuffer` (~95%) — QI em `0x1f28c4`, semântica Lock2D; o slot 3 por resolver.
- **Tradução CPU:** no nosso programa, o caminho VIDSRC usa `IMF2DBuffer` (Lock2D) — o nosso programa usa o mesmo.

### OLHOS-2 — Tabela de resolução VIDSRC: 10 pares (item novo 1915, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 95%.
- A tabela de resolução do VIDSRC tem **10 pares** (resolução → formato). Os 10 pares foram mapeados na íntegra (ficheiro da frente).
- **Tradução CPU:** no nosso programa, a tabela de resolução VIDSRC tem os mesmos 10 pares.

### OLHOS-3 — Leitor VIDSRC `0x1f2510`: seek + drain + loop de fim-de-stream (item novo 1916, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 90%.
- O leitor VIDSRC `0x1f2510` foi lido na íntegra: faz seek, drain e um loop de fim-de-stream (o loop termina quando o stream acaba ou quando o buffer está cheio).
- **Tradução CPU:** no nosso programa, o leitor VIDSRC faz seek + drain + loop de fim-de-stream — o mesmo padrão.

### OLHOS-4 — Inversor de stride negativo `0x1f1de0`: flip in-place (item novo 1917, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 90%.
- O inversor de stride negativo `0x1f1de0` faz o **flip in-place** (inverte a imagem verticalmente quando o stride é negativo) com um **buffer temporário de uma scanline**. O flip é feito no helper +0x160 (ver Q1-10).
- **Tradução CPU:** no nosso programa, o flip de stride negativo é in-place com um buffer temporário de uma scanline — o mesmo padrão.

### OLHOS-5 — Vinheta: `+0x314` = `strength` a ~95%; `+0x318` = falloff/raio (fórmulas exactas); `+0x31c` = vestigial (item 1759, estreitado, continua PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — `+0x314` ~95%, `+0x318` ~70% (nome) / 100% (fórmulas), `+0x31c` ~85% (vestigial).
- **`+0x314` = `strength`** — o `.node` escreve `'strength'` no 1.º float do bloco de 16 B; a UI faz `toInternal` ×100; default **0.6625**; sentinela −1.0 (desactivado). **C753 (C-OLHOS-5):** `+0x314` = `strength` a ~95% (era ~75% na R58).
- **`+0x318` (1.0) = parâmetro interno de falloff/raio** — nome a ~70%, **fórmulas a 100%**: `f1 = 1−0.45A`, `f2 = 1.2−0.6A` (onde A é o valor de `+0x318`). É o **único float consumido pelo kernel** da vinheta.
- **`+0x31c` (0.75) = vestigial/morto a ~85%** — nunca lido por nenhuma computação no `.text`.
- **Anomalia em aberto (R60): `+0x314` (strength) nunca é lido como float pelo caminho de computação da vinheta** — o que levanta a questão de como o strength chega ao kernel (via outro caminho? via o descritor?).
- O bloco de descritor da vinheta **`+0x328..+0x34c`** foi mapeado (item novo 1919, PARCIAL — semântica por campo por abrir). O launcher **`0x1725a0`** é maior do que a `.pdata` (item novo 1920, PARCIAL — o mapeamento launcher→kernel por abrir).
- **Tradução CPU:** no nosso programa, a vinheta usa `strength` (default 0.6625, sentinela −1.0), falloff/raio com as fórmulas `f1 = 1−0.45A`, `f2 = 1.2−0.6A` — os mesmos valores e fórmulas.

### OLHOS-6 — Centro da vinheta com faceTracking = centro da face − centro da frame, por-frame (item novo 1918, POR INTEIRO)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 90% (Level A).
- Com faceTracking, o centro da vinheta é **o centro da face menos o centro da frame, calculado por-frame** — o mesmo padrão do recorte dos olhos (o recorte segue a face). Sem faceTracking, o centro é o centro da frame.
- **Tradução CPU:** no nosso programa, o centro da vinheta com faceTracking é o centro da face menos o centro da frame, por-frame — o mesmo padrão do recorte dos olhos.

### OLHOS-7 — Bloco de controlo de 12 B é do PRODUTOR 2 (canal 2), não do canal 1 (item 1709, estreitado, continua PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — ~85–90% (o canal); o nome de [mapeado+4] continua DESCONHECIDO (0%).
- **C754 (C-OLHOS-10):** o bloco de controlo de 12 B é do **PRODUTOR 2 (canal 2)** — corrige a hipótese "canal 1" a ~60% da R57/R58. O nome de **[mapeado+4] continua DESCONHECIDO (0%)** — nenhum nome, nenhum vptr, nenhum RTTI.
- **C755 (C-OLHOS-11):** `0x20e70` é um **helper de tempo**, não um alocador de parâmetros (a R58 descreveu-o como alocador).
- **C756 (C-OLHOS-12):** a actualização por-frame lê `+0x310`/`+0x318`/`+0x320..`; `0x16a305` é um **basic block**, não uma função.
- **Tradução CPU:** no nosso programa, o bloco de controlo de 12 B é do produtor 2 (canal 2) — o nosso programa usa o mesmo canal.

### OLHOS-8 — Sítio de chamada virtual do setter `0x13cd00` continua DESCONHECIDO (item 1721, continua PARCIAL)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — 0% (o sítio); 3 rotas novas excluídas.
- 3 rotas novas foram excluídas; **132 sítios `call *0x18`** foram reconciliados — nenhum é o sítio do setter `0x13cd00`. O sítio continua DESCONHECIDO (0%) — o que o resolveria é o PDB ou o dataflow do Ghidra (quando a RAM permitir).
- **Tradução CPU:** no nosso programa, o setter é chamado por um sítio virtual — o nosso programa usa o mesmo padrão.

## §7 — GRAFO (vtable secundária completa 23/23; `CMediaType` 0x58 B; `IPin`/`IQualityControl`; `DecideAllocator`/`DecideBufferSize`; `CAMThread` — item 1879, 1828)

### GRAFO-1 — Vtable secundária (`CBaseOutputPin`) FECHADA a 100%: 23/23 slots nomeados (item 1879 — já POR INTEIRO, Nota R59)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- A vtable secundária (`CBaseOutputPin`) está **completa: 23/23 slots nomeados** (x64 + gémeo x86 na mesma ordem; VA `0x1800596a0`; slot COL 23 = `0x180061970`). O item 1879 já estava POR INTEIRO na R58 (slots 16/17) — o fecho dos 23 vai como **Nota R59**, não como flip.
- **C758 (C-GRAFO-2):** a vtable secundária tem todos os 23 slots, não só 16/17 (a R58 só tinha mapeado 16/17).
- **Tradução CPU:** no nosso programa, a vtable secundária tem 23 slots — o nosso programa usa a mesma.

### GRAFO-2 — `CSourceStream::m_pFilter` = stream+0x160; `CMediaType` = 0x58 B (item novo 1921, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- **pin+0xe8 / stream+0x160 = `CSourceStream::m_pFilter`** (100%). **`CMediaType` = 0x58 B, não 0x50** (C757 corrige a R58): `m_tStart` = pin+0xc0, `m_tStop` = +0xc8, `m_dRate` = +0xd0.
- **Correcção C757 (C-GRAFO-1):** `CMediaType` tem 0x58 B (não 0x50); `m_tStart` pin+0xc0, `m_tStop` +0xc8, `m_dRate` +0xd0.
- **Tradução CPU:** no nosso programa, o `CMediaType` tem 0x58 B com os mesmos campos — o nosso programa usa o mesmo layout.

### GRAFO-3 — Sub-vtables `IPin` (18 slots) e `IQualityControl` (5 slots) completas (item novo 1922, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- As sub-vtables `IPin` (**18 slots**) e `IQualityControl` (**5 slots**) foram completadas na íntegra (nomes e endereços no ficheiro da frente).
- **Tradução CPU:** no nosso programa, as sub-vtables `IPin`/`IQualityControl` têm os mesmos slots — o nosso programa usa as mesmas.

### GRAFO-4 — `DecideAllocator`/`DecideBufferSize`/`CMediaType::Set` com provas por índice de vtable (item novo 1923, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 100%.
- `DecideAllocator` e `DecideBufferSize` foram lidos na íntegra, com **provas por índice de vtable** (o índice do slot na vtable confirma a identidade da função). `CMediaType::Set` foi identificado e mapeado.
- **Tradução CPU:** no nosso programa, o `DecideAllocator`/`DecideBufferSize` são provados por índice de vtable — o mesmo padrão.

### GRAFO-5 — `CAMThread::Request` `0x23070` / `Create` `0x23130` (item novo 1924, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 95%.
- `CAMThread::Request` = `0x23070`; `CAMThread::Create` = `0x23130`. As duas funções foram lidas e mapeadas.
- **Tradução CPU:** no nosso programa, o `CAMThread` tem os mesmos métodos — o nosso programa usa o mesmo padrão.

### GRAFO-6 — Nomes exactos de +0x18a8/+0x18ac DESCONHECIDOS por regra de parada (item 1828, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (os nomes); a semântica é ~90%.
- Os nomes exactos de +0x18a8/+0x18ac continuam DESCONHECIDOS por **regra de parada** — só o `NvBroadcastCore.pdb` (GUID canónico `62815B39-099A-4325-A9F2-D76832BBEC34`, idade 1 — ver KE-3/C760) ou o código-fonte os resolve. A semântica mantém-se a ~90%: timeouts de inactividade curto/longo em µs (valores 0, nunca escritos, lidos só pelo VDC Monitor).
- **Correcção C759 (C-GRAFO-3):** os nomes de +0x18a8/+0x18ac não foram fechados nesta rodada — regra de parada (só PDB/fonte); a semântica (~90%) mantém-se.
- **Tradução CPU:** no nosso programa, os timeouts de inactividade são campos em µs — o nosso programa usa o mesmo padrão.

## §8 — OTA (nome da classe do singleton; alcançabilidade de `0x221cd0`; nome de `0xffffe2b1`; residuais A16 — itens 1880, 1884, 1392, 1776, 1740)

### OTA-1 — Nome da classe do singleton do carregador preguiçoso da cudart continua DESCONHECIDO, com prova nova de PORQUÊ (item 1880, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (o nome); a prova do negativo é 100%.
- Prova nova de PORQUÊ o nome é inalcançável: a classe é **não-polimórfica** — o ctor `0x19f890` **nunca escreve vptr** (sem vtable, sem RTTI); **0 qwords** no ficheiro apontam para o ctor/dtor/init/getter. A via dos servidores de símbolos está **fechada** (ver KE-3). O resolver é o **`cudart_static.lib` do CUDA Toolkit 12.8.x** (o que implicaria um download de vários GB — precisa de decisão; ver §15).
- **Correcção C761 (C-OTA-1):** a classe do singleton é não-polimórfica (ctor sem vptr, sem RTTI; 0 qwords); a via dos servidores de símbolos está fechada; o resolver é o `cudart_static.lib` 12.8.x.
- **Tradução CPU:** no nosso programa, o carregador preguiçoso da cudart é uma classe não-polimórfica — o nosso programa não usa cudart (CPU), mas fica documentado.

### OTA-2 — `0x221cd0` É alcançável, SÓ via EH, como funclet de `0x12b5b0` (item 1884 — FLIP, vira POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 85% (a alcançabilidade); o tipo exacto de funclet fica no item 1927.
- Censo exaustivo: **exactamente 3 dwords** no ficheiro inteiro referenciam `0x221cd0`; **0 qwords, 0 imediatos**; não é exportado. O corpo escreve **−21 em +0x2b4**, onde `0x12b5b0` escreve **−7503** — o que confirma que `0x221cd0` é um **funclet de `0x12b5b0`**, alcançável **só via EH** (exception handling). A **VolatileAccessTable** foi identificada e validada (**1642 entradas, 10 intervalos cobrindo o `.text`, 0 fora**). A DLL usa **`__CxxFrameHandler4`** exclusivamente.
- **Correcção C762 (C-OTA-2):** `0x221cd0` é alcançável só via EH, como funclet de `0x12b5b0` (3 dwords, 0 qwords, 0 imediatos; −21 em +0x2b4 onde `0x12b5b0` escreve −7503).
- **Residual (item novo 1927, PARCIAL):** o tipo exacto de funclet (catch vs unwind) — a descodificação do blob FH4 de `0x12b5b0` fica para a R60.
- **Tradução CPU:** no nosso programa, os funclets EH são alcançáveis só via exception handling — o nosso programa usa o mesmo padrão.

### OTA-3 — Nome de `0xffffe2b1` continua DESCONHECIDO (item 1392, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (o nome); o esgotamento foi re-confirmado.
- O esgotamento foi re-confirmado: nenhuma fonte pública (docs NVAPI, `nvapi_interface.h`, `NVCVStatus.h`, servidores de símbolos) dá o nome de `0xffffe2b1` (−7503). O contexto estreitou-se (vizinho −7513 com mensagem na UI — ver KE-2; funclet `0x221cd0` escreve −7503 — ver OTA-2), mas o nome continua DESCONHECIDO.
- **Tradução CPU:** no nosso programa, o código −7503 é um código de erro da família E2xx — o nosso programa usa o mesmo código.

### OTA-4 — Residuais A16 inalterados (itens 1776/1740)

- **NÍVEL:** D — **TIPO:** DESCOBRIR — A16.
- `NvCV_GetErrorStringFromCode(−7503)` em runtime (item 1776) e o desfecho em runtime do `USE_APP_PATH` (item 1740) continuam DESCONHECIDOS — só runtime no Windows com GPU os resolve (A16).
- **Tradução CPU:** no nosso programa, os residuais A16 ficam documentados como por medir em runtime.

## §9 — PERGUNTAS (`0xd087c`; `0xd2678`; `0xd3de4`; chaves 24/38 — itens 1888, 1750)

### PERGUNTAS-1 — `0xd087c` = `_GetThrowImageBase` a 95% (item 1888 — FLIP, vira POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 95%.
- `0xd087c` = **`_GetThrowImageBase`** — o PDB do CRT 14.22 atesta. O quarteto TLS está completo: `0xd0868` = `_GetImageBase` (+0x60), `0xd087c` = `_GetThrowImageBase` (+0x68), `0xd0890` = `_SetImageBase`, `0xd08a8` = `_SetThrowImageBase`.
- **Correcção C763 (C-PERGUNTAS-1):** **TLS+0x68 é a throw image base, NÃO "o objecto de excepção corrente"** — corrige a R58-PQ-1d/C723 (`__current_exception` é &TLS+0x20, não TLS+0x68).
- **Tradução CPU:** no nosso programa, o quarteto TLS do CRT é o mesmo — o nosso programa usa o mesmo CRT.

### PERGUNTAS-2 — Cluster `CatchIt`: `0xd2678` = `CatchIt<__FrameHandler4>` a 95% (item novo 1928, POR INTEIRO)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 95% / ~90% / ~90% / ~65%.
- **`0xd2678` = `CatchIt<__FrameHandler4>` a 95%** (C764 corrige a R58 — não é `__BuildCatchObject*`). **`0xd24e0` ≈ `BuildCatchObjectInternal` ~90%**. **`0xd04f8` = `UnwindNestedFrames` ~90%**. **`0xd0128` NÃO é `__AdjustPointer`** (C765; papel GetEstablisherFrame ~65%, nome por provar).
- **Correcção C764 (C-PERGUNTAS-2):** `0xd2678` = `CatchIt<__FrameHandler4>` (não `__BuildCatchObject*`).
- **Correcção C765 (C-PERGUNTAS-3):** `0xd0128` NÃO é `__AdjustPointer` (papel GetEstablisherFrame ~65%, nome por provar).
- **Tradução CPU:** no nosso programa, o cluster `CatchIt` do CRT é o mesmo — o nosso programa usa o mesmo CRT.

### PERGUNTAS-3 — `0xd3de4` = leitor de tryblock (item novo 1929, PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — papel ~80%, nome MSVC DESCONHECIDO (0%).
- `0xd3de4` é um **leitor de tryblock** (papel ~80%); o nome MSVC exacto continua DESCONHECIDO. `0xd3d68` = inicializador de cursor; `0xd4354` = descodificador de entrada de unwind. O que resolveria o nome: o PDB do CRT 14.29 / GSI (ver §15).
- **Tradução CPU:** no nosso programa, o leitor de tryblock do CRT é o mesmo — o nosso programa usa o mesmo CRT.

### PERGUNTAS-4 — Nomes das chaves 24/38 continuam DESCONHECIDOS (item 1750, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (os nomes); 5 vias novas esgotadas.
- 5 vias novas foram esgotadas sem encontrar os nomes das chaves 24/38. **Correcção C766 (C-PERGUNTAS-5):** a base da tabela do dispatcher é RVA **`0x12a7a8`**, não `0x12a928` (a R58 errou a base).
- **Tradução CPU:** no nosso programa, as chaves 24/38 são chaves do dispatcher — o nosso programa usa as mesmas.

## §10 — RING (nomes dos 5 órfãos; nome do GUID; nome do valor 2 — itens 1632/1688, 1692, 1753)

### RING-1 — 3 nomes novos de efeitos/serviços na app, candidatos aos 5 órfãos por eliminação (itens 1632/1688, estreitados)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — ~40% o conjunto; ~10–20% cada atribuição.
- **3 nomes novos** foram encontrados na app (`app.asar` + `.node`): **`livePortrait`**, **`speechLivePortrait`**, **`S2S`** — candidatos aos 5 órfãos por eliminação (provavelmente serviços Maxine na nuvem — fora do âmbito CPU do nosso programa). **2 slots sem candidato.** O conjunto tem ~40% de probabilidade de conter os nomes correctos; cada atribuição individual tem ~10–20%.
- **Correcção C767 (C-RING-1):** o fecho da R54 (o mapa de anexos está fechado, o inventário da app não) — 3 nomes novos por eliminação.
- **Correcção C768 (C-RING-2):** a varredura da R58 falhou `livePortrait`/`speechLivePortrait`/`S2S` (os 3 nomes estavam na app e não foram encontrados).
- **Tradução CPU:** no nosso programa, os 3 nomes são serviços na nuvem (fora do âmbito CPU) — o nosso programa não os implementa, mas ficam documentados.

### RING-2 — Nome do GUID continua DESCONHECIDO, mas o PAPEL está estabelecido a ~90–95%: é o nome do objecto de memória partilhada 1 do Output Bridge (item 1692, estreitado)

- **NÍVEL:** A — **TIPO:** DESCOBRIR — nome 0%; papel ~90–95%.
- O GUID (item 1692) é o **nome (string, 36 caracteres) do objecto de memória partilhada 1 do Output Bridge** (Boost.Interprocess; membro string do Core em obj+0x28, atribuído no ctor `0x20f160`, comprimento 36 validado no produtor `Initialize` `0x211200`). **Segundo nome de SHM descoberto: `8257aa14f57b434a6b2a98c`** (24 hex, prefixo de SHA-256, canal 2).
- **Correcção C769 (C-RING-3):** o GUID é o nome do objecto SHM 1 do Output Bridge (Boost.Interprocess), não um property-set/IID (a R58 enquadrou-o como property-set/IID).
- **Tradução CPU:** no nosso programa, o Output Bridge usa memória partilhada Boost.Interprocess com nomes de 36 caracteres — o nosso programa usa o mesmo padrão.

### RING-3 — Nome do valor 2 + método em fonte continuam DESCONHECIDOS (item 1753, continua PARCIAL)

- **NÍVEL:** B — **TIPO:** DESCOBRIR — 0% (o nome e o método); negativos novos.
- Negativos novos: **38 exportações do Core** verificadas (nenhuma é o método); **`__FILE__`** verificado (não é o método). Regra de parada — só o PDB ou o código-fonte resolve.
- **Tradução CPU:** no nosso programa, o valor 2 é um valor do protocolo do Output Bridge — o nosso programa usa o mesmo valor.

## §11 — Correções (C725–C769, 45)

| # | Frente | Corrige | Texto |
|---|--------|---------|-------|
| C725 | Q1 | C-Q1-1 | `0x57800`/`0x57b00` não são inícios de função; remover as entradas como funções e re-etiquetar como offsets dentro de `0x57110`. |
| C726 | Q1 | C-Q1-2 | Os leitores de `+0xe4` são os casos 7/12/13 do switch de `0x57110` (endereços `0x5788a`/`0x57bbd`/`0x57bd5`), não as "funções" `0x57800`/`0x57b00`. |
| C727 | Q1 | C-Q1-3 | `0x504c0` é o wrapper `NVMXNCLT_GetUint64` (literal `0x126dc0`), chamado pelo caso 3 de `0x57110` com o código `0x20`. |
| C728 | Q1 | C-Q1-4 | O literal `0x1274c8` ("Currently selected Camera Index: ") pertence ao caso 6 de `0x57110` (`GetObject` 11), não a um caso por identificar. |
| C729 | Q1 | C-Q1-5 | `0x5c3dd` não é "fallback após `0x5c3dd`"; é a cauda comum incondicional de `0x5bae0` que devolve `{env, "Loading"}` enquanto `0x4bc50` enfileira o trabalho assíncrono. |
| C730 | Q1 | C-Q1-6 | O ramo CAPTURE_IMAGE em `0x5bae0` chama `0x55d00` com r8d=12 e cai na cauda comum "Loading"; não há fallback separado. |
| C731 | Q1 | C-Q1-7 | O slot `0x14cb00` é `napi_get_value_int32` (100%); `0x49510` é o conversor N-API int32 usado pelo caso 13 de `0x57110`. |
| C732 | Q1 | C-Q1-8 | Corrige o item 1842 — a origem de `+0x04==1` não é "por fechar" por falta de leitura; é DESCONHECIDA com prova negativa completa (censo de push_back + grep global + ausência dos GUIDs de áudio). |
| C733 | Q1 | C-Q1-9 | Corrige o item 1847 e a R58-Q1-12 — `+0x38` é `effect_category` (1 vídeo/2 mic/3 speaker) e `+0x3c` é `effect_input_type` (não "b=índice"); `+0x30`/`+0x48` são char* (guidance messages); `+0x58` é o array `effect_defaultImageOptions`. |
| C734 | Q1 | C-Q1-10 | Corrige a R58-Q1-12 — `+0x98` não é "high dword 0x32 vídeo / 1 áudio"; são dois dwords: `+0x98` = size do array de imagens, `+0x9c` = `effect_defaultInputValue` (50 vídeo / 1 áudio). |
| C735 | Q1 | C-Q1-11 | `0x1ff770` não tem callers no Core; é o `SampleCB` chamado pelo filtro DirectShow; `0x11050` (`BufferCB`) retorna 1 (`S_FALSE`). |
| C736 | Q1 | C-Q1-12 | O `SampleCB` reescreve os timestamps (`SetTime` com o relógio acumulado) e converte RGB24→RGBA32 inline com alfa 0xff; o flip vive em helper+0x160 (externo) = +0x158 (interno). |
| C737 | Q1 | C-Q1-13 | O log `0x263530` ("Failed to get the pointer to Grabber interface") é do `QueryInterface` IID_ISampleGrabber, não do `SetFiltergraph` (que usa `0x263500`). |
| C738 | Q1 | C-Q1-14 | `CameraMode+0x10` é 0 sempre (por `0x201030`); `+0x18` é um vector com (capsIndex<<32)\|subtypeCode, não um campo escalar. |
| C739 | Q1 | C-Q1-15 | A selecção de modo usa whitelist de 12 resoluções + bandas de fps com alvos 30/60; não há "melhor resolução" genérica. |
| C740 | Q1 | C-Q1-16 | Corrige a R58-Q1-8 — as vtables do helper têm 29 (interna) / 35 (externa) slots, não 12; o mapa de slots 0–11 mantém-se; o slot 5 da externa é um ponteiro de dados (`0x26e208`), não um método. |
| C741 | Q1 | C-Q1-17 | O `SetFormat` vive em `0x2001a0` (slot 10, via slot 8), não em `0x201030` nem em `0x203380`; o flip do `SampleCB` vem de `biCompression` 0/3. |
| C742 | Q1 | C-Q1-18 | Os offsets do helper citados na R58 como "helper+0x18/+0x1c = width/height" são da base EXTERNA; na base interna (a usada por `0x203380`/`0x201030`) width/height pedidos são +0x10/+0x14. |
| C743 | Q2 | C-Q2-2 | Corrige o item 1851 — `0x14B83A5F` passa de ~70% para ~90% (3 fontes independentes + tecto pela ausência na documentação oficial). |
| C744 | Q2 | C-Q2-3a | Corrige a R58-Q2-7 / item 1766 — o dtor do registo é `0x226df0`, não `0x26df0` (a R58 perdeu o "2" inicial). |
| C745 | Q2 | C-Q2-3b | Corrige a R58-Q2-7 / item 1766 — o registo é libertado no exit do processo (atexit `0x226df0` → free), não "leaked de propósito". |
| C746 | Q3 | C-Q3-2 | Corrige a lista de resíduos da R58-T1b-2 — os callees citados como `0x96410` e `0x90050` têm ZERO call sites; os endereços reais são `0x196410` e `0x190050` (falta o "1" inicial; mesma armadilha do endereço de 9 dígitos). |
| C747 | Q3 | C-Q3-3 | Corrige C712 (R58) — "0x144d80 NÃO é o runner" está errado; `0x144d80` É o dispatcher de Setup por estágio, com invocação via vtable+0x10 por registo (`call *%r15`) e caminho default literal em `0x145372`. |
| C748 | Q4 | C-Q4-1 | Corrige o item 1870 — o código de subtipo varia de **0–55**, não 0–24; a primeira leitura do classificador parou em `0x1fb725`. |
| C749 | Q4 | C-Q4-2 | Corrige o item 1872 — modo+0x0c é o denominador de `MF_MT_FRAME_RATE` (GUIDs verificados); "format" é o nome do campo +0x0c do descritor de rebind. |
| C750 | Q4 | C-Q4-3 | Corrige o item 1668 — o header tem **24 bytes**, não 16; o modelo LIEF de 16 B não o cobre. |
| C751 | Q4 | C-Q4-4 | Corrige o item 1708 — o npad NÃO é universal por acesso: atómicos (918) têm 0% de nop; loads→nop depois, stores→nop antes. |
| C752 | OLHOS | C-OLHOS-1 | Corrige a R58 (GUID por identificar) — o GUID `7dc9d5f9-9ed9-44ec-9bbf-0600bb589fbb` é o `IID_IMF2DBuffer` a ~95%, com a evidência de QI em `0x1f28c4`, semântica Lock2D no inversor `0x1f1de0`, e os mesmos bytes no OpenCV e no Chromium. |
| C753 | OLHOS | C-OLHOS-5 | Corrige a R58 ("+0x314=strength ~75%") — sobe para ~95% pela evidência do `.node` (propriedade 'strength' → 1.º float do bloco → params+0x2c → +0x314) + `toInternal` ×100 da UI. |
| C754 | OLHOS | C-OLHOS-10 | Corrige a R57/R58 (hipótese "canal 1" a ~60% para o bloco de controlo) — o bloco de 12 B é criado no caminho do PRODUTOR 2 (Bloco C de `0x211200`, com strings "Producer 2"), a seguir ao canal de 6360 B do mesmo produtor; o canal é 2, não 1. |
| C755 | OLHOS | C-OLHOS-11 | Corrige a R58 ("0x20e70 (720 B params allocator)") — `0x20e70` é um helper de tempo/formato (284 B, `.pdata`), chamado só de `0x339d7` e `0x33b32` (funções de conversão de tempo com `0x989680` e `0x3b9aca00`); não é o alocador da struct de params de 720 B e os seus chamadores não levam ao setter `0x13cd00`. |
| C756 | OLHOS | C-OLHOS-12 | Corrige a R58 ("Setup `0x16a070` e slot 6 `0x16a1f0` não lêem +0x310..+0x31c") — a actualização por-frame (`0x16a1f0`+`0x16a26c`+`0x16a305`) lê +0x310, +0x318, +0x320/+0x324 e +0x328..+0x358; e corrige "`0x16a305` sem chamadores" — é um bloco básico alcançado por `je` a partir de `0x16a2bc`, não uma função isolada. |
| C757 | GRAFO | C-GRAFO-1 | Corrige o layout de trabalho do `CBasePin` (R57/R58). `CMediaType` tem **0x58 B** (não 0x50); `m_mt` ocupa pin+0x68–0xbf; **`m_tStart` em pin+0xc0, `m_tStop` em +0xc8, `m_dRate` em +0xd0** (não +0xb8/+0xc0/+0xc8). |
| C758 | GRAFO | C-GRAFO-2 | Completa o item 1879 (R58-GR-5). A vtable secundária **não** tem só os slots 16/17 identificados — tem os **23 slots nomeados** (R59-GRAFO-1). O residual da R58 está fechado. |
| C759 | GRAFO | C-GRAFO-3 | Corrige a expectativa da nota R58 no item 1828 ("nomes semânticos por fechar na R59"). Os nomes exactos **não** foram fechados — ficam **DESCONHECIDOS (0%) por regra de parada**; só a semântica (~90%) e o mapa envolvente foram fechados. O que os resolveria continua a ser só `NvBroadcastCore.pdb` (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1 — forma raw; ver C760) ou o fonte. |
| C760 | KE | C-KE-1 | Corrige o GUID do PDB do Core registado na R58. A R58 registou `395b8162-9a09-2543-a9f2-d76832bbec34` — essa é a ordem raw dos 16 bytes no registo RSDS. A forma canónica Windows do GUID (Data1/2/3 little-endian) é **`62815B39-099A-4325-A9F2-D76832BBEC34`** (bytes raw `395B81629A092543A9F2D76832BBEC34`, idade 1, `NvBroadcastCore.pdb`). |
| C761 | OTA | C-OTA-1 | Anotar no item 1880 a prova de não-polimorfismo (ctor sem vptr), o censo de 0 qwords/RTTI, o fecho da rota dos servidores de símbolos da NVIDIA (driver: sem PDBs; toolkit: só Linux + nomes ofuscados) e o resolver concreto (`cudart_static.lib` 12.8.x). Nenhum valor do item 1880 estava errado — é refinamento do residual, não correcção de erro. |
| C762 | OTA | C-OTA-2 | Corrige o item 1884 — a alcançabilidade **não** está "por fechar": `0x221cd0` é alcançável **apenas via EH**, como funclet de `0x12b5b0` (referência única em `0x294f2f`, nos dados do handler FH4 de `0x12b5b0`); inalcançável por fluxo normal (0 chamadas directas/indirectas, não exportada). O residual passa a ser só o tipo exacto de funclet (catch vs. unwind), para a R60. |
| C763 | PERGUNTAS | C-PERGUNTAS-1 | Corrige R58-PQ-1d / C723 — TLS+0x68 não é "o objecto de excepção corrente"; é a throw image base. |
| C764 | PERGUNTAS | C-PERGUNTAS-2 | Corrige a hipótese de trabalho da R58 — `0xd2678` não é da família `__BuildCatchObject*`; é `CatchIt`. |
| C765 | PERGUNTAS | C-PERGUNTAS-3 | Corrige a hipótese `0xd0128` = `__AdjustPointer` — refutada pelo corpo de 35 B com aritmética PMD na DLL. |
| C766 | PERGUNTAS | C-PERGUNTAS-5 | Corrige R58 — a base da tabela de ponteiros do dispatcher é RVA **0x12a7a8** (não `0x12a928`). |
| C767 | RING | C-RING-1 | CORRIGE a leitura de fecho da R54 §1 (item 1632/1688). A R54 concluiu que "o conjunto de nomes é este e só este" (17 nomes de efeitos + `3dvcMagicMirror`) a partir do mapa GUID→nome do `.node` (22 anexos). O mapa em si continua fechado — mas o **inventário de nomes de efeitos da app não estava fechado**: `livePortrait`, `speechLivePortrait` e `S2S` são três nomes de efeitos/serviços presentes na app e **ausentes do mapa de 22 anexos**. |
| C768 | RING | C-RING-2 | CORRIGE R58-RG-1 §1 (item 1632/1688). A R58 afirmou "Nenhum nome novo de efeito em todo o bundle" após a varredura da árvore JS. A varredura procurou decimais/hex dos órfãos e strings de efeito conhecidas — mas **não procurou `livePortrait`/`speechLivePortrait`/`S2S` como nomes de efeito**. O bundle TEM-nos como chaves de efeito com estado `enabled`. |
| C769 | RING | C-RING-3 | CORRIGE R58-RG-2 (item 1692, enquadramento). A R58 concluiu que o GUID "é um GUID próprio da NVIDIA (um property-set próprio da câmara virtual ou um IID próprio)". **Não é nem property-set nem IID:** o GUID nunca é usado como struct GUID (0× forma binária LE) e nunca passa por `IKsPropertySet`/COM — nos dois binários é guardado e usado como **`std::string` de 36 caracteres, nome de um objecto Boost.Interprocess de memória partilhada** do Output Bridge. |

## §12 — Checklist (150 entradas novas [ ])

As 150 entradas abaixo são os textos completos das frentes, na ordem KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING — idênticas às acrescentadas ao `CHECKLIST_NOSSO.md` canónico e aos 2 espelhos (ver §16).

### KE (5)

- [ ] R59-KE-1 — "[ARQUITECTURA] A UI só conhece −12000 da família 0xFFFFD1xx (tabela de erros do app.asar, 30 locales): 'Application error / Unable to find {{NVIDIA}} GPU on the machine.' (100% o papel); −12001/−12002 não existem na tabela (0× em qualquer estilo de aspas) — são internos da probe e nunca chegam ao utilizador; os nomes simbólicos dos três continuam DESCONHECIDOS (0%, item 1835). Fonte: R59-KE.md KE-1."
- [ ] R59-KE-2 — "[ARQUITECTURA] Novo membro da família 0xFFFFE2xx: −7513 (0xFFFFE2A7), 5 produtores no Core (fns 0x18003e480/0x18007d180/0x18007d800/0x18012e2c0/0x18012f330) e mensagem na UI ('{{NVIDIA}} {{productName}} needs to be updated to work with your new hardware configuration.', 100%); −9114/−7600 continuam sem nome simbólico (0%) e nunca chegam à UI (0× na tabela); censo de padrões de bytes ffffe2xx no Core: 16 valores distintos. Fonte: R59-KE.md KE-2."
- [ ] R59-KE-3 — "[ARQUITECTURA] Censo CodeView completo dos 34 PEs (100%): PDB do Core NvBroadcastCore.pdb GUID canónico 62815B39-099A-4325-A9F2-D76832BBEC34 (idade 1); PDB do OTA em core\\libs\\local_processor\\ota\\installer_ota_utility; nenhum PDB distribuído no instalador; servidores públicos de símbolos da NVIDIA não distribuem PDBs (só binários) e o servidor CUDA é só Linux/libcuda/libcudart com símbolos ofuscados — a via PDB continua a exigir os PDBs não distribuídos ou o fonte mediafile_io/local_processor (repo interno maxine-thin-client, sem cópia pública). Fonte: R59-KE.md KE-3."
- [ ] R59-KE-4 — "[ARQUITECTURA] Negativos fechados a 100%: '12002'/'12001' 0× como texto nos 34 PEs ('12000' só asserções de sample-rate Opus; '9114'/'7600' só modelos de impressora); nenhum nome de enum de erro embutido em nenhum PE (só tokens genéricos _COM_ERROR/LIBRARY_ERROR/CUDA_ERROR); NVVideoEffects.dll não vem no instalador; o skill pack do instalador documenta só códigos MCP (−32602/−32603/−33102/−33103/−33201); NvCVStatus.h sem cópia pública acessível (repo GitHub documentado dá 404). Fonte: R59-KE.md KE-4."
- [ ] R59-KE-5 — "[ARQUITECTURA] Tempo real continua DESCONHECIDO (A16, item 1716): censo dinâmico — resolver delay-load 0x1801be260 (950 B) resolve 38 APIs kernel32 por GetProcAddress (incl. GetTickCount64 slot 0x1802dbf58 e GetSystemTimePreciseAsFileTime slot 0x1802dbf70); só 2 slots são consumidos fora do resolver (bf70 1× via thunk 0x1801be618 com fallback para GetSystemTimeAsFileTime, chamado de 0x1801b4f91; bfa8 3×, SleepConditionVariableSRW); GetTickCount64 resolvido e nunca consumido (morto); ZERO instrumentação de tempo na região do descodificador 0xe0000–0xe3000; só trace em runtime no Windows com GPU (ETW/Nsight Systems sobre cuvidReconfigureDecoder) mede a latência. Fonte: R59-KE.md KE-5."

### Q1 (39)

- [ ] Corrigir a R58 §2: 0x57800 e 0x57b00 não são funções; são offsets +0x6f0/+0x9f0 dentro de 0x57110 (casos 7/12/13 do switch sobre obj+0x70)
- [ ] Registar 0x57110 como dispatcher de 14 casos (jump table 0x57c38) com o mapa caso→endereço acima
- [ ] Registar os 3 leitores de +0xe4 em 0x57110: caso 7 (payload SetObject 36), caso 12 (SetUint32 25 = kind do efeito), caso 13 (SetUint32 26 = int32 do JS)
- [ ] Registar que os casos 9/11 (SELECT_DEVICE mic/speaker) não leem +0xe4
- [ ] Registar 0x502e0/0x50630/0x50820/0x504c0 como wrappers NVMXNCLT_SetObject/SetUint32/GetObject/GetUint64 resolvidos por GetProcAddress a cada chamada
- [ ] Registar o gate 0x4e0b0 (-10 sem módulo, -3 não inicializado, 0 pronto) e as máscaras de códigos sempre permitidos {24,38,61} SetObject / {24,38,62} SetUint32
- [ ] Investigar na R60 a semântica dos códigos 38, 61 e 62 (sempre permitidos, sem caller conhecido em 0x57110)
- [ ] Registar o mapa completo dos casos 0-6 de 0x57110 (init / GetObject 27 / GetUint64 32 / sub-dispatch de 13 / SetObject 43 / GetObject 11 + log de câmara)
- [ ] Registar a jump table aninhada 0x57c70 do caso 4 com o mapa sub-caso→tamanho SetObject acima
- [ ] Corrigir o enquadramento da R58: o "Loading" de 0x5c3dd não é fallback após 0x55d00; é o retorno síncrono placeholder da cauda comum de 0x5bae0, com o resultado real por napi_queue_async_work (0x4bc50)
- [ ] Registar 0x5bae0(out_pair, info): sucesso devolve {env, "Loading"}; falha devolve {0, 0} após 0x4ab30/0x4b070
- [ ] Registar 0x5bae0 como dispatcher de eventos JS: lê event/type/effectData de argv[0] e despacha por memcmp com o comprimento verificado antes
- [ ] Registar os literais de evento 0x127870/0x127890/0x1278b8/0x1278e0/0x127908/0x127930/0x127960/0x127968 e os r8d de 0x55d00 por ramo (6/9/11/12)
- [ ] Registar 0x14cb00 = node.exe:napi_get_value_int32 (delay-load IAT, não IAT regular) e fechar o caso 13 da R58
- [ ] Registar a delay-load IAT do .node: 56 entradas de node.exe, IAT 0x14c9b0, INT 0x1467b0
- [ ] Registar no item 1842: nenhum escritor de +0x04==1 existe nesta build do Core; o ramo do dedup é inalcançável com +0x04 em {0,2}; origem continua DESCONHECIDA (resolver: PDB/fonte ou outra build)
- [ ] Registar a semântica fechada do teste: +0x04==1 só suprime o count++ do duplicado; a re-enumeração é saltada em ambos os casos (r9b=1)
- [ ] Registar o mapa completo da entrada da tabela de efeitos (0xe8 B) com os nomes JS: effect_category (+0x38), effect_input_type (+0x3c), effect_defaultImageOptions (+0x58/+0x98), effect_defaultInputValue (+0x9c), effect_subscribed (+0xa0), studioVoiceMicProfiles (+0xa8/+0xe0), enable_secure_avatar_loading (+0x50), effect_is_description_avail_on_hover (+0x28)
- [ ] Registar +0xa4 = 1 só nos 3 efeitos de fundo como DESCONHECIDO (resolver: leitor no JS da UI ou outro uso no .node)
- [ ] Investigar na R60 o significado UI exacto de cada effect_input_type (1,2,3,7,8,11,12,13) no JS da aplicação
- [ ] Registar +0x98 = effect_defaultImageOptions_size (count do array +0x58) e +0x9c = effect_defaultInputValue (50 vídeo / 1 áudio)
- [ ] Registar 0x1ff770 = ISampleGrabberCB::SampleCB (slot 3 da vtable externa 0x2630e8); único caller é o SampleGrabber em runtime via SetCallback em 0x203380
- [ ] Registar 0x11050 = ISampleGrabberCB::BufferCB, retorna S_FALSE (1)
- [ ] Registar o fluxo de 0x1ff770 (SampleCB): GetTime, relógio acumulado em helper+0xc0, timestamp ns em +0x88, formatos 1/3/9/14/16, RGB24→RGBA inline com flip em +0x160, callback +0xe8(buf,size,w,h)
- [ ] Ler na R60 os conversores 0x203920/0x2030d0/0x203e30 por dentro (formatos 14/16/9)
- [ ] Registar que 0x203380 monta o grafo DirectShow + SampleGrabber e delega: r9b!=0 → slot 9 (0x201030, enumerar); r9b==0 → slot 8 (0x2000c0 → 0x2001a0, aplicar)
- [ ] Registar a atribuição correcta dos logs: SetFiltergraph → 0x263500; QI ISampleGrabber → 0x263530
- [ ] Registar CameraMode (0x30 B): +0x00 width (biWidth), +0x04 height (biHeight), +0x08 fps int(1e7/AvgTimePerFrame), +0x0c=1, +0x10=0, +0x18 vector<qword> com (capsIndex<<32)|subtypeCode
- [ ] Registar a whitelist de subtipos {1,3,9,14,16} via 0x1fb300 + tabela 0x263c50 (5.º código 9 escrito como imediato)
- [ ] Registar que 0x201030 não chama SetFormat; só enumera, filtra, pontua e anexa o modo seleccionado a entry+0x50
- [ ] Registar a whitelist de 12 resoluções (0x263e10) e as bandas de fps 14-31 (alvo 30) / 49-61 (alvo 60), com fallback alto→baixo
- [ ] Verificar na síntese o gate table[0]=3840x2160 no loop de scoring de 0x201030 (índice constante 0; confirmar se é preferência 4K ou artefacto)
- [ ] Registar as vtables completas do helper (interna 0x263118: 29 slots; externa 0x2630e8: 35 slots; interna[N]=externa[N+6]) e corrigir o mapa de 12 slots da R58
- [ ] Registar slot 23 = SetRequestedMode (+0x08/+0x10/+0x14/+0x18/+0x1c), slot 12 = SetFormatConfig (formato +0xe0/callback +0xe8 externos), slot 25 = match de modo, slot 27 = stub 0xfec0, slot 28 = selector 0x205e90
- [ ] Identificar na R60 os callers do slot 22 (0x207170)
- [ ] Registar 0x2001a0 como o worker que aplica o modo: índice via slot 28, re-find do AM_MEDIA_TYPE pelo capsIndex guardado no modo, SetFormat, AddFilter, flip=1 se biCompression 0 ou 3
- [ ] Ler 0x2001a0 por inteiro na R60 para fechar o fluxo de aplicação (ordem AddFilter vs SetFormat, tratamento de erros)
- [ ] Registar o mapa de campos do helper (base interna) acima como referência para as próximas rondas
- [ ] Fechar na R60 os campos +0xcc (externo; escrito pelo slot 12), +0x7c/+0x84 (internos; 0x203be0 põe +0x7c=100) e o papel do slot 22

### Q2 (6)

- [ ] R59-Q2-1 — `0x019185BE` (item 1851) continua DESCONHECIDO: wrapper `0x19a2b0` (193 B, ID 3×, 2 args, 1 call-site `0x17da9c` em fn `0x17d900`); struct versionada `0x20034` = V2, 52 B; campo +`0x24` é um enum de estado de sono da GPU provado no binário (0 → log `"GPU is in GOLD state -sleep"` e `[obj+0x210]=2`; 1 → `[obj+0x210]=1` e segue para NVML; 2 → log `"GPU is in GC6 state -deep sleep"` e `[obj+0x210]=3`; >2 → log `"GPU is in unknown state --new state defined by architecture"`); excluídas por tamanho/versão: NV_BOARD_INFO (20 B, V1), NV_GPU_INFO_V2 (80 B, `0x20050` nos dois call-sites de GetGPUInfo, layout confirmado no documento R580), NV_GPU_ARCH_INFO_V2 (16 B), NV_GPU_DYNAMIC_PSTATES_INFO_EX (72 B, V1), NV_GPU_PERF_PSTATES_INFO_V2/V2-20, THERMAL/CLOCK/COOLER/VOLTAGE (todas maiores), NV_GPU_ECC_STATUS_INFO (16 B, V1). 0 identificações na web (4 pesquisas). O que resolveria: `nvapi.h` de release mais recente com struct V2 de 52 B e enum em +0x24, ou a tabela QueryInterface da `nvapi64.dll`, ou os PDBs públicos da NVIDIA. DESCONHECIDO (identidade) / 100% (constrangimento).
- [ ] R59-Q2-2 — `0x14B83A5F` = NvAPI_GPU_GetSerialNumber sobe de ~70% para ~90% (item 1851): wrapper `0x19a950` (193 B, ID 3×, 2 args, 2 call-sites `0x2de04`/`0x2e284`); os dois chamadores copiam só os primeiros 8 bytes do buffer de saída como qword (`0x2de9d`, `0x2e306`) e não põem version dword (buffer simples, não struct versionada); prova interna nova — a string `"Failed to get serial number of gpu device index: "` (`0x18022e580`) é referenciada nos dois caminhos de falha (`0x2de4b`, `0x2e2c7`); ccminer independente confirma a assinatura `(handle, NvAPI_ShortString)` e um serial de 5 bytes binários (explica a cópia de 8 bytes); NVFC re-verificado na fonte (interface `014B83A5F`, mesma assinatura). Fonte primária NEGATIVA: 0 ocorrências de "SerialNumber" nos docs NVAPI R580 e de "GetSerialNumber" em `nvapi_interface.h` oficial — função indocumentada, 100% impossível pela via oficial. ~90%.
- [ ] R59-Q2-3 — Dtor do registo (R58-Q2-7) RESOLVIDO a 100%: o dtor registado via atexit é `0x226df0` (init `0x1250` em `0x12ef`: `lea ... # 0x180226df0` + `call 0x1b31f4` atexit) e NÃO `0x26df0` (a R58 perdeu o "2"); o dtor `0x226df0` (101 B) liberta o registo no exit (`(cap-begin) & ~0x1f` confirma entradas de 0x20 B; operator delete → IAT `0x229850` = free; zera begin/end/cap em `0x2c2d28/30/38`) — o registo NÃO é "leaked de propósito", refutando a R58-Q2-7 e a nota do item 1766; `0x26df0` é um helper STL/JSON morto (0 chamadores, endereço nunca tomado; elementos de 16 B = valores `basic_json`, string nlohmann type_error.305 em `0x180230560`). 100%.
- [ ] R59-Q2-4 — Produtor de `state_type=1` (item 1734) continua DESCONHECIDO: validade {1,2,3} no `.node` confirmada (R57); o Core só produz 2 e 3; novo — 0 ocorrências literais de `state_data`/`state_type` no JS local (main.js, preload.js, bundle do renderer, `app.asar` bruto); mas o JS do Electron está ofuscado com string-array, por isso a ausência literal não prova não-consumo — desofuscação fica para a R60; rotas de resolução mantidas: wrapper `0x3fdf0` via DLL de efeito (D-L2-1) ou runtime (A16). DESCONHECIDO.
- [ ] R59-Q2-5 — Produtores dos tipos 11/15 (item 1559) continuam DESCONHECIDOS: payloads no `.node` conhecidos (11 = type/severity/notification_message; 15 = message/message_size/status/message_type/message_duration); novo — o trio obj+`0xfbf0`/`+0xfbf8`/`+0xfc00` (endereço de `0x3d0d0`) é montado a partir de 5 funções (`0x36d50` 32 B, `0x3e180` 335 B, `0x58030` 927 B, `0x5b170` 7644 B, `0x5d000` 1111 B — esta última chama os dois setters); nenhuma função do trio é exportada (38 exports, 0 com RVA em `0x30000–0x60000`); `NVVideoEffects.dll` ausente do instalador — produtores, se existirem, vivem fora dele (OTA, D-L2-1). DESCONHECIDO.
- [ ] R59-Q2-6 — Semântica de `message_type` 1 vs 3 (item 1648) continua DESCONHECIDA (A16): mapeamento 100% (selector 1→2, 2→3, resto→1; spot-check R59 do call-site `0x176994`: `r9d=esi+1=1`, `r8d=0x2710`, logo emite 2); o Core só emite 2; novo — `message_type` tem 0 ocorrências literais no JS local (bundle, main/preload, `app.asar` bruto) e `notification_message` só 1 (string i18n, não acesso a propriedade), enquanto `event_data` aparece 7× no bundle; caveat: o JS do Electron está ofuscado (ausência literal não prova não-consumo; desofuscação = R60). O que resolveria: runtime no Windows com GPU + DLL de efeito (D-L2-1) a produzir 1 ou 3 e observação do que reage — podendo nada reagir nesta versão — ou documentação/código da NVIDIA. DESCONHECIDO.

### Q3 (23)

- [ ] Item 1859 FECHADO: produtor das entradas em fila é 0x51ca0 (ctor+processador, chamado de CoreCommApi/0x5bae0), que aloca entradas de 0x48 B, preenche +0x30 com o índice do pedido JS e faz push_back via 0x6aa90 em &worker+0x1e0; +0x30=5/29 são índices de efeito (5→MicEchocan, 29→CamAutoframe)
- [ ] Worker do .node: vtable 0x12a7a8 (8 slots, slot 3 = 0x57110 dreno, slot 4 = 0x57cb0 leitor), ctors 0x51b20/0x51ca0, dtor 0x56f10, fila vector<Entry*> em +0x1e0; criadores JS InitializeMaxineThinClientCore (kind 0) e AuthenticateUser (kind 1)
- [ ] Entrada da fila (0x48 B): +0x0 kind (fonte+0x3c), +0x8 (fonte+0x0), +0x10 string (fonte+0x10), +0x30 índice (fonte+0x8), +0x38 ponteiro da struct, +0x40 resultado (−3 inicial, escrito pelo dreno)
- [ ] 0x6aa90 = std::vector<Entry*>::push_back (fast path: end vs capacity, *end = entrada, end += 8; cheio → 0x6fef0)
- [ ] 0x55d00 é irmão de 0x51ca0 (mesma assinatura), chamado de CoreCommApi (9×) e de GetGenAIImage — papel exacto por confirmar
- [ ] Item 1818 FECHADO: slot+0x8 = tag de família/domínio do efeito — 1 = áudio de microfone, 2 = áudio de speaker, 3 = vídeo/outro; escrito como imediato constante por cada handler SetObject
- [ ] Tabela de grupos do Core (RVA 0x8d004 + jump table 0x8cff4): grupo 0 (0x88d25) ids 0,1,2; grupo 1 (0x89165) ids 3,4,5,7; grupo 2 (0x89689) ids 8,9,11,12,13,14,15,17,18,20,21; grupo 3 (0x8a297) ids 6,10,16,19; dispatch em 0x88c80 é por id (+0x4), não por +0x8
- [ ] Nenhum consumidor byte-a-byte de slot+0x8 existe em NvBroadcastCore.dll — a tag é redundante (o id já determina a família); o nome simbólico continua desconhecido (precisa do PDB)
- [ ] Cadeia vizinha consumida: 0x8f150 empacota a frame struct (0x4c8 B) em 0x1c B → 0x7a7d0 → 0x114b30 (obj+0x2ac..0x2c7) → 0x10bb90, que usa "legacy_intensity_ratio" / "intensity_ratio" e o índice 0..6 de força BNR/REC (strings 0x242408/0x242428/0x242448, "mic_profile_id" 0x2424a0)
- [ ] C712 CORRIGIDA: 0x144d80 É o dispatcher de Setup por estágio — invoca Setup via vtable+0x10 (call *%r15, 6 sítios; default literal call *0x10(%rax) em 0x145372); a R58 errou por só contar chamadas literais
- [ ] 0x13cad0 devolve 1 quando as strings são IGUAIS (não é strcmp standard) — jne = match em 0x144d80
- [ ] Cadeia do runner: 0x126460 → 0x14b770 → 0x149c80 → 0x144d80 → Setup (vtable+0x10); segundo caminho 0x1453e0 → 0x144d80 → Setup; 0x144d80 tem exactamente 4 call sites (0x149c80 ×2, 0x1453e0 ×2)
- [ ] 8 nomes de estágio no dispatch de 0x144d80: NvMaxine_FACE_TRACK, FaceBoxDetection, GreenScreen, GazeRedirection, Denoising, NvMaxine_EFFECT_STUDIO_RELIGHTING, NvMaxine_EFFECT_VIGNETTE, VideoSuperRes — com a fonte de config de cada um (config+0x539 / +0x949 / +0x845 / 0x13c720)
- [ ] 0x140410 (CreateAndInitStage) e 0x141e80 (ctor do grafo) NÃO chamam Setup — só criam estágios via factory vtable+0x8
- [ ] Item 1707 FECHADO em genérico: o chamador de qualquer Setup de estágio (incl. Transfer 0x161f80) é 0x144d80, pelo caminho default (nome sem match → Setup com string vazia)
- [ ] Item 1707 ABERTO em concreto: nenhum estágio Transfer/Resize é criado ou despachado nesta DLL (nomes ausentes da cadeia de 0x144d80; 0x161f80 continua morto per C711) — a instanciação concreta só existiria noutra DLL (ex. NVVideoEffects.dll, OTA-bloqueada)
- [ ] Item 1865 AINDA DESCONHECIDO: nenhum store de vtable em +0x2c8 existe nesta DLL (só init SSO de string em 0x76929 e store de dados em 0x13b4cb); o que resolveria: PDB ou NVVideoEffects.dll (OTA-bloqueado, A8)
- [ ] Trampolim 0x11dd90 = NvVFX_CudaStreamCreate (string RVA 0x244a40, slot IAT 0x2291e8), chamado de 0x15b9c0 com rcx=&this+0x478
- [ ] T2a(a) FECHADO: 0x142050 faz gate em [8.º arg da stack +0x8] e passa r8 (CUstream) sem alteração a 0x141e80; no else devolve −1 com "Invalid output layer used for node graph allocation" / "Could not initialize CUDA stream for post-processing nod…"
- [ ] 0x140670 (único chamador de 0x142050, em 0x140f62) passa os seus próprios args sem alteração — r8 vem do seu 0x48(%rsp)
- [ ] T2a(b) AINDA DESCONHECIDO: escritor do vector#2 do grafo (+0xa8/+0xb0) — excluídos 0x141e80, 0x13ed00 e 0x1484b0 (prova negativa); leitores confirmados 0x1453e0 e 0x149c80; o que resolveria: seguir os stores directos em +0xa8 no cluster 0x2392b/0x23ffb/0x24bab, 0x1b20f, 0x217a1, ou o PDB
- [ ] Item 1720 [BLOQUEADO] mantido: nomes de classe das 5 funções de cópia (0x563c0/0x577a0/0x5d470/0x874a0/0x876c0) inalcançáveis sem o PDB NvBroadcastCore.pdb (GUID 395b81629a092543a9f2d76832bbec34, age 1, não distribuído)
- [ ] Item 1761 [BLOQUEADO] mantido: nome simbólico de −7502 (0xffffe2b2) desconhecido; o que resolveria: PDB ou NVVideoEffects.dll (ausente do payload; OTA bloqueada por A8, D-L2-1 pendente do Tonny)

### Q4 (25)

- [ ] CameraMode 48 B: +0x00 width, +0x04 height, +0x08 fps numerator, +0x0c fps denominator (0→1), +0x10 type=0, +0x18 vector<uint64> com 1 elemento (R59-Q4-1, 100%)
- [ ] MF_MT_FRAME_SIZE = {1652c33d-d6b2-4012-b834-72030849a37d} e MF_MT_FRAME_RATE = {c459a2e8-3d2c-4e44-b132-fee5156c7bb0} lidos do binário (R59-Q4-1, 100%)
- [ ] Vector em modo+0x18: exactamente 1 uint64 = código de subtipo 0–55 (R59-Q4-2, 100%)
- [ ] Selector 0x201030 exige exactamente 1 elemento no vector; 4 caminhos de erro (0x50b/0x519/0x523/0x531) (R59-Q4-2, 100%)
- [ ] Classificador 0x1fb300 devolve 0–55; default 54 se GUID = HEVS, 55 caso contrário (R59-Q4-3, 100%)
- [ ] Códigos 1–6 RGB com gémeas DShow MEDIASUBTYPE_* (e436eb7a–7e, 773c9ac0) (R59-Q4-3, 100%)
- [ ] Códigos 25–53: P210/P216/P010/P016, v210/v216/v410, MP43/MP4S/M4S2/MP4V, WMV1–3, WVC1, MSS1/2, MPG1, DVSL/DVSD/DVHD/DV25/DV50/DVH1/DVC, H264, MJPG, 420O, HEVC (R59-Q4-3, 100%)
- [ ] Tabela de nomes 0x1fbc40: códigos 0–55 nomeados; default >55 = "Base" (R59-Q4-4, 100%)
- [ ] Nomes RGB/YUV confirmados por Microsoft Learn (MEDIASUBTYPE_RGB32 e436eb7e etc.) (R59-Q4-4, 100%)
- [ ] DShow aceita códigos {1 RGB32, 3 RGB24, 9 YUY2, 14 NV12, 16 I420}; resto = "Unsupported input pixel format for DSHOW device" (R59-Q4-5, 90%)
- [ ] Nenhum código do caminho DShow escreve modo+0x10; único escritor é o builder MF (0) (R59-Q4-5, 90%)
- [ ] Modo+0x0c = denominador MF_MT_FRAME_RATE; cabeça da sessão+0x0c = pixelFormat NvCVImage (30); structs diferentes, sem conflito (R59-Q4-6, 100%)
- [ ] 0x147f70 copia o denominador para o campo "format" do descritor e passa-o a NvCVImage_Alloc como pixel format (R59-Q4-6, 100%)
- [ ] Se denominador-como-formato é bug latente ou intencional: DESCONHECIDO, só teste vivo resolve (A16) (R59-Q4-6, 0%)
- [ ] Descritor de rebind 24 B: valid/size/format/type/planar/gpu_mem; "format" = denominador do modo (R59-Q4-7, 95%)
- [ ] Rótulos "new_*"/"cached_*" do log Rebound lidos do blob 0x247b80–0x247cc3 (R59-Q4-7, 100%)
- [ ] NvCVImage_Alloc/Dealloc via wrappers hand-rolled 0x11d440/0x11d6f0 + loader GetProcAddress; NVCVImage.dll fora do instalador (R59-Q4-8, 100%)
- [ ] Loader usa NV_VIDEO_EFFECTS_PATH / USE_APP_PATH, senão %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\NVCVImage.dll (R59-Q4-8, 100%)
- [ ] Escritor não-zero de sessão+0x0c/+0x10: DESCONHECIDO; 12 stores de 30 e o único arg r9d=30 verificados, nenhum é a sessão (R59-Q4-9, 0%)
- [ ] Formato 30: nome DESCONHECIDO; válido no validador 0x9ab0, arg3 exigido = 40, grupo {30,60,81} (R59-Q4-10, 0% nome / 100% validade)
- [ ] Conjunto aceite do validador: 37 formatos {4,5,6,7,8,9,14,24,28,30,33,34,35,36,37,38,39,40,45,47,50,51,59,60,61,64,65,66,73,74,75,77,80,81,82,86,87} (R59-Q4-10, 100%)
- [ ] npad: loads→nop depois (movzbl 91%), stores→nop antes (movb 74%); atómicos 0%; guardas de init ~0% (R59-Q4-11, 90% regra observada)
- [ ] Resíduo byte-vs-largo e selectividade por TU/flag: aberto; resolver = fonte MSVC ou compilação controlada (R59-Q4-11, 0%)
- [ ] Header de metadados voláteis tem 24 B (2 campos de tamanho em disco), versão 0x8002, localizado via LoadConfiguration.VolatileMetadataPointer (R59-Q4-12, 98%)
- [ ] Bit 0x8000 da versão: DESCONHECIDO (R59-Q4-12, 0%)

### OLHOS (14)

- [ ] R59-OLHOS-1: O GUID 7dc9d5f9-9ed9-44ec-9bbf-0600bb589fbb do caminho VIDSRC é o IID_IMF2DBuffer (interface COM do buffer 2-D do Media Foundation) a ~95%: bytes verificados no .rdata do Core em 0x180261ce0; passado como riid ao QueryInterface (slot 0) em 0x1f28c4 dentro de 0x1f2510; o inversor 0x1f1de0 usa-o com semântica Lock2D (scanline0 + stride com sinal, flip de stride negativo); os mesmos bytes aparecem no opencv_world4100.dll e no NVIDIA Broadcast.exe (captura MF do Chromium/OpenCV). Falta 100% por (a) nenhuma página pública encontrada imprimir o valor literal do IID e (b) o puzzle do slot 3 (o inversor chama *0x18, mas Lock2D é o slot 8 e o slot 3 é IMFMediaBuffer::Lock) — resolver por dataflow do Ghidra (RAM), trace em runtime (A16) ou PDB. No nosso programa: na ingestão de frames do Media Foundation, fazer QI para IMF2DBuffer e tratar stride negativo antes do pipeline dos olhos. Fonte: R59-OLHOS-1.
- [ ] R59-OLHOS-2: O caminho VIDSRC tem uma tabela de 10 resoluções suportadas em .rdata 0x180261c80 (pares dword largura×altura): (1920,1080), (1440,1080), (1280,960), (1280,720), (1024,768), (1024,576), (960,720), (960,540), (640,480), (640,360) — imediatamente antes do GUID_NULL (0x261cd0) e do GUID IMF2DBuffer (0x261ce0). No nosso programa: aceitar/negociar o mesmo leque de resoluções de entrada (1080p a 360p) em vez de assumir um único tamanho de frame. Fonte: R59-OLHOS-2.
- [ ] R59-OLHOS-3: O leitor VIDSRC 0x1f2510 faz seek com IMFSourceReader::SetCurrentPosition(GUID_NULL, &var) (slot 8, em 0x1f25c5) e drena com ReadSample (slot 9, stream -4, em 0x1f2645); ao fim do stream (r9d==2) regista "End of stream reached", faz "Seeking back to start point for playback" e drena uma amostra para re-sincronizar. No nosso programa: na ingestão por ficheiro, ao fim do stream fazer seek ao início + drenar uma amostra antes de retomar. Fonte: R59-OLHOS-3.
- [ ] R59-OLHOS-4: O inversor 0x1f1de0 trata stride negativo no caminho VIDSRC: obtém (scanline0, stride com sinal) por QI para IMF2DBuffer; se stride < 0, nega-o, recua o ponteiro base (count-1)x|stride| e vira as linhas in-place com 3 memcpys por par (buffer temporário de uma scanline em 0x1802dc250, realocado só quando o tamanho muda); se stride >= 0, retorna sem tocar. Fallback (sem IMF2DBuffer): Lock(&ptr, NULL, NULL) + stride por omissão do chamador, sem flip in-place. No nosso programa: na ingestão, tratar stride negativo exactamente assim ANTES do pipeline dos olhos (detecção/recorte), com buffer temporário reutilizado — nunca assumir stride positivo nem copiar o frame inteiro. Fonte: R59-OLHOS-4.
- [ ] R59-OLHOS-5: A vinheta +0x314 é a força (strength) a ~95%: o setter 0x13cd50 mapeia params+0x2c -> +0x314 (sentinela -1.0 -> default 0.6625f); o .node escreve a propriedade JS 'strength' no 1.º float do bloco de 16 B da vinheta (new(0x10) em 0x61501, store em 0x617eb), que o Core mapeia para +0x314; a UI só expõe strength (0-1) + faceTracking, com toInternal strength x100. Escala exacta no Core (0-1 vs 0-100) fica a ~70% para 0-1 (default 0.6625) — verificar se o .node divide por 100. No nosso programa: força da vinheta como float com default 0.6625 e sentinela -1.0 para "não especificado". Fonte: R59-OLHOS-5.
- [ ] R59-OLHOS-6: A vinheta +0x318 (default 1.0) é um parâmetro interno de falloff/raio do centro claro (nome candidato radius/size, ~70%): é o ÚNICO float da vinheta lido pelo caminho de computação (movss em 0x16a384, único em todo o .text) e alimenta o lançador do kernel com duas fórmulas exactas — f1 = 1.0 - 0.45*A ([rsp+0x30]) e f2 = 1.2 - 0.6*A ([rsp+0x38]), com 1.0f em [rsp+0x28]; A=1 -> f1=0.55, f2=0.6; A=0 -> f1=1.0, f2=1.2 (sem escurecimento); A=2 -> f1=0.1, f2=0.0. O .node nunca o escreve (slots +8/+0xc do bloco ficam em sentinela -1.0 -> defaults), por isso no produto é efectivamente constante 1.0; o setter não faz clamping. No nosso programa: o raio/tamanho da vinheta (default 1.0) alimenta o kernel com f1 = 1 - 0.45*A e f2 = 1.2 - 0.6*A. Fonte: R59-OLHOS-6.
- [ ] R59-OLHOS-7: A vinheta +0x31c (default 0.75) é um parâmetro vestigial/morto a ~85%: nenhum movss de leitura em todo o .text (só escritas do setter 0x13cda4 e da fábrica 0x13c0e8); as únicas leituras são o getter 0x13cac2 (cópia crua para params+0x34), um lea no loop de atributos CUDA 0x1a0bcb e a cópia em bloco 0x21474; o .node nunca o escreve (sentinela -1.0 -> default) e o struct do kernel (+0x328..+0x358) não o inclui — não chega ao kernel por nenhum caminho. No nosso programa: não criar um terceiro parâmetro de vinheta sem efeito; se for preciso compatibilidade, guardá-lo como campo morto documentado (default 0.75). Em aberto (R60): +0x314 (strength) também nunca é lido como float pelo caminho de computação — onde entra a força no kernel. Fonte: R59-OLHOS-7.
- [ ] R59-OLHOS-8: A vinheta com faceTracking centra-se no CENTRO DA FACE a ~90%: na actualização por-frame (0x16a1f0/0x16a26c/0x16a305), se +0x310 (faceTracking) != 0, o slot 6 do sub-objecto em +0x130 devolve a face box {x,y,w,h} (0x15f230) e o código calcula this+0x320 = x + w*0.5 - largura_frame/2 e this+0x324 = y + h*0.5 - altura_frame/2 (centro da face menos centro da frame), passados ao lançador do kernel. No nosso programa: o centro de qualquer efeito centrado na pessoa (vinheta, e por analogia o recorte/região dos olhos) é centro_da_face - centro_da_frame, recalculado por-frame; sem face, manter o último centro. Fonte: R59-OLHOS-8.
- [ ] R59-OLHOS-9: A vinheta +0x328..+0x34c é um bloco descritor copiado no Setup 0x16a070 (ponteiro de imagem de this+0x18 para +0x328, mais campos dword/qword de structs preenchidas por 0x19d390/0x19d4d0), não parâmetros da elipse; o slot 6 passa-o como struct ao lançador do kernel. No nosso programa: resolver o descritor de imagem uma vez no setup e passá-lo por-frame como bloco. Fonte: R59-OLHOS-9.
- [ ] R59-OLHOS-10: O bloco de controlo de 12 B pertence ao PRODUTOR 2 (canal 2) a ~85-90%: é criado no Bloco C da função 0x211200 pelo handshake 0x20d660 com tamanho r14+13 onde r14 = -1 (mov em 0x211d46; lea 0xd(%r14) em 0x211def -> 12 bytes); o descritor de 40 B ({0,0,0,0x80000000,-1}) fica em prod+0x3228 (0x211e26); o handshake reivindica [vista+0]=1 por lock cmpxchg (0x20d6d2). O nome do mapeamento é construído em runtime por 0x19cd50 a partir de uma constante binária de 23 B (0x180265fe0) + campos string do produtor (prod+8/+0x48/+0x68). O nome de [mapeado+4] continua DESCONHECIDO (0%): o dword a +4 da vista de 12 B não tem nenhum acesso no Core nem no vcam — só PDB ou trace em runtime (A16) o resolve. No nosso programa: o bloco de controlo (12 B: flag +0, reserva +4, contador +8) pertence ao mesmo produtor que o canal de dados de 6360 B. Fonte: R59-OLHOS-10.
- [ ] R59-OLHOS-11: O sítio de chamada virtual do setter 0x13cd00 (item 1721) continua DESCONHECIDO (0%): três rotas novas excluídas — (a) nenhuma das 38 funções exportadas do Core contém um call *0x18 (132 sítios reconciliados: 130 com (%rax) + 2 com (%r10)/(%rdx)); (b) 0x20e70 não é o alocador de params de 720 B, é um helper de tempo (284 B, só chamado de 0x339d7/0x33b32, aritmética de ticks de 100 ns); (c) as strings EyeSizeSensitivity / NvAR_Parameter_Config_EyeSizeSensitivity só aparecem nas funções grandes de configuração 0x1672a0 e 0x168a60, sem nenhum call *0x18 dentro. Resolver: dataflow do Ghidra (RAM), trace em runtime (A16) ou PDB. Fonte: R59-OLHOS-11.
- [ ] R59-OLHOS-12: Correcção à R58 — a função de actualização por-frame da vinheta (0x16a1f0 slot 6 + 0x16a26c + 0x16a305, uma só função lógica partida pelo pdata; 0x16a305 é alcançada por je em 0x16a2bc e volta ao epílogo partilhado em 0x16a2dc) LÊ +0x310 (faceTracking, cmpb em 0x16a284), +0x318 (movss em 0x16a384), +0x320/+0x324 e +0x328/+0x338/+0x348 (movups em 0x16a38c/0x16a397/0x16a3c3). A afirmação da R58 de que o slot 6 não lê estes campos vale só para o Setup 0x16a070 e para o prólogo do slot 6. Fonte: R59-OLHOS-12.
- [ ] R59-OLHOS-13: O lançador do kernel da vinheta 0x1725a0 não tem 74 B como diz o pdata — o código continua para além de 0x1725ea (saltos para 0x1727cd, chamadas a 0x19f460/0x19e3c0/0x172810/0x177210); lê args de stack 9 e 11 para além dos 8 que o slot 6 prepara. Os limites exactos e o mapeamento launcher->kernel (11 params do simpleVignette) ficam por fechar (R60). Fonte: R59-OLHOS-13.
- [ ] R59-OLHOS-14: O .node constrói o bloco de 16 B da vinheta com new(0x10) em 0x61501, sentinelas -1.0f em +0/+8/+0xc, 'strength' -> +0 (movss em 0x617eb) e 'faceTracking' -> byte em +4 (mov em 0x61a9e), anexado a um vector de params para o Core; o JS faz toInternal strength x100 e fromInternal /100. Confirma o circuito UI->Core da vinheta. Fonte: R59-OLHOS-14.

### GRAFO (13)

- [ ] R59-GRAFO-1: **Vtable secundária (`CBaseOutputPin`) FECHADA a 100% — 23/23 slots nomeados (x64 + gémeo x86 na mesma ordem).** VA `0x1800596a0` (fileoff `0x58858`+`0x48`), COL slot 23 `0x180061970` (offset 144): 0 `NonDelegatingQueryInterface` (`0x216b0`), 1 `NonDelegatingAddRef` (`0x21610`), 2 `NonDelegatingRelease` (`0x21710`), 3 destrutor escalar (`0x79d0`), 4 `GetMediaTypeVersion` (`0x210e0`), 5 `Active` (`0x22730`), 6 `Inactive` (`0x22cc0`), 7 `Run` base (`0x21f40`), 8 `CheckMediaType` (`0x7ce0`), 9 `SetMediaType` (`0xebc0`), 10 `CheckConnect` (`0x209d0`), 11 `BreakConnect` (`0x20970`), 12 `CompleteConnect` (`0x20bb0`), 13 `GetMediaType(int, CMediaType*)` (`0x9bf0`), 14 `DecideAllocator` (`0x20d40`), 15 `DecideBufferSize` (`0x8300`), 16 `GetDeliveryBuffer` (`0x210c0`, R58), 17 `Deliver` (`0x20e60`, R58), 18 `InitAllocator` (`0x211c0`), 19 `DeliverEndOfStream` (`0x20ec0`), 20 `DeliverBeginFlush` (`0x20e80`), 21 `DeliverEndFlush` (`0x20ea0`), 22 `DeliverNewSegment` (`0x20ee0`). Ordem provada pelos headers públicos (`amfilter.h`/`source.h`) + comportamento de cada função + chamadas virtuais cruzadas + gémeo x86. Residual do item 1879 fechado.
- [ ] R59-GRAFO-1b: **Teoria da ordem da vtable provada e teoria "IPin na primária" refutada.** A vtable primária do pin é `CUnknown` (0–3) + novos virtuais `CBasePin` (4–13) + novos virtuais `CBaseOutputPin` (14–22) = 23 slots; os métodos `IPin` vivem na vtable secundária em pin+0x18 e os `IQualityControl` na vtable em pin+0x20 — nenhum deles está na primária.
- [ ] R59-GRAFO-2: **pin+0xe8 / stream+0x160 = `CSourceStream::m_pFilter` (`CSource*`) — 100%.** `source.h` L187 + ctor `0x22370` (`mov %rsi,0x160(%r15)`, `rsi` = `pms`); usado pelos slots 5/6/9/13/15 para `m_State` (+0x28), `m_pLock` (+0x50) e `m_cStateLock` (+0x88) do filtro; `CSource::m_iPins` +0x78, `m_paStreams` +0x80, `m_cStateLock` +0x88 (`source.h` L130–137).
- [ ] R59-GRAFO-2b: **`CMediaType` = 0x58 B; `m_tStart` pin+0xc0, `m_tStop` +0xc8, `m_dRate` +0xd0 — 100%.** Provas: slot 15 lê `m_mt.pbFormat` em pin+0xb8 (= 0x68+0x50); `0x200e0` copia 0x58 B com `cbFormat` +0x48 / `pbFormat` +0x50; `NewSegment` escreve `m_dRate` em pin+0xd0. Corrige o layout de trabalho da R57/R58 (C-GRAFO-1).
- [ ] R59-GRAFO-2c: **Sub-vtables `IPin` (18 slots) e `IQualityControl` (5 slots) mapeadas por inteiro** — QI `0xe630` (GUIDs `IAMVideoCompression`/`IAMStreamConfig`/`IAMStreamControl` → stream+0x168/+0x170/+0x178), `Connect` `0x7e60` → `0x20bd0` (~95%), `Notify`/`QueryInternalConnections` = stub `E_NOTIMPL` (`0xd0a0`), `EndOfStream`/`BeginFlush`/`EndFlush` = stub `E_UNEXPECTED` (`0x20960`), `NewSegment` `0x21350` (regista `m_dRate` em pin+0xd0); `0x21620` = `CBaseFilter::NonDelegatingQueryInterface`, referenciado pela vtable do filtro (fileoff `0x58758`).
- [ ] R59-GRAFO-3: **`DecideAllocator` (slot 14) lido na íntegra e prova os slots 15 e 18 por índice — 100%.** `GetAllocatorRequirements` (slot 5 `IMemInputPin`) → `cbAlign==0 ? 1` → `GetAllocator` (slot 3) → `DecideBufferSize` (`call *0x78` = slot 15) → `NotifyAllocator` (slot 4); falha → `InitAllocator` (`call *0x90` = slot 18) + repetição; igual a `amfilter.cpp` L4634–4753.
- [ ] R59-GRAFO-3b: **`DecideBufferSize` (slot 15) lido na íntegra — 100%.** `cBuffers=1`, `cbBuffer=biSizeImage` (`m_mt.pbFormat+0x44`), `IMemAllocator::SetProperties` (slot 3); `actual.cbBuffer` menor → `E_FAIL 0x80004005`; args NULL → `E_POINTER 0x80004003`.
- [ ] R59-GRAFO-3c: **`CMediaType::Set` (`0x200e0`) = cópia de 0x58 B com gestão de `pbFormat` — 100%.** Usado pelos slots 8/9/13 via `0x1fd50`/`0x21f50`/`0x201c0`; `CoTaskMemFree`/`CoTaskMemAlloc`; falha → `E_OUTOFMEMORY`.
- [ ] R59-GRAFO-3d: **Tabelas de tipos (slots 8/13): vectores em stream+0x1a08 e +0x1a30, entradas de 0x58 B, flag em +0x1a28 — 95%.** Ctor põe tudo a 0; o flag é posto a 0 pelo ctor e nunca mais escrito na DLL (grep exaustivo) — o ramo `m_mt` do `GetMediaType(int, CMediaType*)` está morto nesta build.
- [ ] R59-GRAFO-4: **`CAMThread::Request` (`0x23070`) e `CAMThread::Create` (`0x23130`) identificados — 95%.** `Request`: `EnterCriticalSection(this+0x28)`, `m_dwParam=cmd`, `SetEvent(m_EventSend)`, `WaitForSingleObject(m_EventComplete, INFINITE)`, devolve `m_dwReturnVal`; `Create`: `CreateThread(NULL,0,0x231d0,this,0,&m_hThread)` se `m_hThread==0`; completam o conjunto R58 (`GetRequest 0x231a0` / `CheckRequest 0x230e0` / `Reply 0x23270`).
- [ ] R59-GRAFO-4b: **GUIDs DirectShow corrigidos pelo binário + Wine IDL** — `IID_IPin 56A86891`, `IID_IQualityControl 56A868A5`, `IID_IMediaSample 56A8689A`, `IID_IMemAllocator 56A8689C`, `IID_IMemInputPin 56A8689D`, `IID_IBaseFilter 56A86895`, `IID_IMediaFilter 56A86899`, `CLSID_MemoryAllocator 1E651CC0-B199-11D0-8212-00C04FC32C45`.
- [ ] R59-GRAFO-5: **Nomes exactos de +0x18a8/+0x18ac: DESCONHECIDOS (0%) — regra de parada.** Vias esgotadas: strings do Core (13 `timeout` / 13 `idle` / 7 `inactiv` — só AFX e vocabulário do monitor, sem nomes); RTTI do Core (267 classes; 0 com `Timeout`/`Idle`/`Activity`/`Monitor`; 6 com `Bridge`); `.node` (1 `timeout`, 0 `sink`/`bridge`/`activity`); `app.asar` ofuscado (sem chaves); 4 JSONs (0 chaves); handler `0x31780` (0 referências aos campos); varrimento total do `.text` do Core (10 refs a `+0x18a8`/`+0x18ac`, só 4 do monitor, 0 escritores no objecto do monitor; ctor `0x20f160` com 0 refs). **Só `NvBroadcastCore.pdb` (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1, re-confirmado no directório de depuração) ou o fonte os resolveria.**
- [ ] R59-GRAFO-5b: **Semântica ~90% (mantida, com prova nova): +0x18a8 = timeout de inactividade curta (µs), +0x18ac = timeout de inactividade longa (µs); valores 0, nunca escritos, lidos só pelo VDC Monitor (`0x212270`: `0x21235e`/`0x2124cc` e `0x212690`/`0x212696`); fórmulas estado 3 = `now+[0x18a8]×1000 ns`, estado 2 = `now+([0x18ac]−[0x18a8])×1000 ns`; vocabulário "short inactivity" / "short/long duration" / "video data not consumed" nas strings do monitor.** Mapa envolvente: ctor Output Bridge `0x20f160`, criador do fio `0x211200` (handle em +0x3288, flag em +0x3228), wrapper `0x212190`, handler `0x31780` via thunk `0x398d0`; memória partilhada GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715`.

### OTA (5)

- [ ] R59-OTA-1 — Nome interno exacto da classe do singleton do carregador preguiçoso da cudart (item 1880): DESCONHECIDO (0%). NOVO (prova): a classe é não-polimórfica — o ctor `0x19f890` nunca escreve vptr em obj+0x00 (zera-o em `0x19f89f`), o init `0x1a08c0` também não, o dtor `0x19f9f0` não repõe vptr; logo NÃO existe RTTI dela no binário. Censo: 0 qwords no ficheiro inteiro a apontar para ctor/dtor/init/getter (`0x19f890`/`0x19f9f0`/`0x1a08c0`/`0x1a1b40`); 267 nomes `.?AV`, só 1 com cuda (`.?AVNvEncoderCuda@@`, classe Maxine); 0 caminhos de fonte cudart; 0 ocorrências de `12.8`/`cudart64`/`CUDART_VERSION`. ROTA NOVA FECHADA: servidores de símbolos da NVIDIA — Driver Symbol Server só distribui binários, sem PDBs; CUDA Toolkit Symbol Server é só Linux (`.sym` de `libcudart.so`) com nomes OFUSCADOS — nenhum dá o nome da classe no Windows. Negativo: `cuda::CudaDriver` é do Ocelot, não da cudart da NVIDIA. Resolve-se com: `cudart_static.lib` do CUDA Toolkit 12.8.x (tabela de símbolos COFF) ou fonte da cudart (proprietária). NÍVEL B · DESCOBRIR/CONFIRMAR · 0%. Identidade do objecto mantém-se a 90% (item 1880).
- [ ] R59-OTA-2 — `0x221cd0` (staging do 1.º frame) É alcançável, SÓ via EH (item 1884). Censo exaustivo do valor no ficheiro: exactamente 3 dwords — (a) VolatileAccessTable em `0x270b4c` (pos. 1596/1642; tabela de sítios voláteis, não é chamada); (b) dentro dos dados do handler `__CxxFrameHandler4` de `0x12b5b0` em `0x294f2f` (blob `0x294e84..0x294f94`); (c) a sua própria entrada `.pdata` em `0x2ec03c`. Zero qwords, zero imediatos `$0x221cd0`, 1 só linha em `core_dis.txt` (o seu rótulo); não exportada (38 exports); 0 chamadas indirectas nas 5 funções da família excepto os 7 `call *%r10` de `0x7ba20`, todos com `r10=[this+0x228]` (loader). Papel IPToState excluído (`0x221cd0` fora de `0x12b5b0..0x12ca93`); corpo corrobora: mesmo struct de estado que `0x12b5b0`, escreve −21 em `+0x2b4` (onde `0x12b5b0` escreve −7503), log `'failed to stage first image frame | generation='`, devolve 0; prólogo em forma de funclet. Handler de `0x12b5b0` é a função local `0x1b3288→0x1b322c`; handler de `0x221cd0` é o thunk `0x1df102` → `VCRUNTIME140_1.dll!__CxxFrameHandler4` (DLL usa FH4 em exclusivo: magic `0x19930520` 1× em `.text` por coincidência, `0x19930521/22` 0×). VolatileAccessTable confirmada estruturalmente (`IMAGE_VOLATILE_METADATA` em `0x26f244`, 1642 entradas, 10 intervalos a cobrir `.text`, 0 fora). NÍVEL B · DESCOBRIR/CONFIRMAR · 85% (100% a referência; o tipo exacto de funclet — catch vs. unwind — fica para a R60 com descodificação FH4 do blob).
- [ ] R59-OTA-3 — Nome de `0xffffe2b1` (item 1392, −7503): DESCONHECIDO (0%). Re-confirmação de esgotamento nesta rodada (2026-12-08): `NVVideoEffects.dll` continua ausente em todo o `~/workspace` (0 ficheiros); `NvBroadcastCore.pdb` continua ausente (só PDBs da Unity e `vcruntime140.amd64.pdb`/`ucrtbase.pdb`, do CRT); busca web por `"-7503"`/`NvCV_ERR` não traz nada de novo — os guias públicos de Return Codes (VFX 1.0.0 e AR 1.1.0) listam `NVCV_ERR_*` sem valores numéricos e o doc VFX diz que outros erros CUDA não são listados (só `NvCV_GetErrorStringFromCode()` os converte). Prova de esgotamento (R57, mantida): enum público sem números; tabela local `0x11d0b0` sem −7503; tabela CUDA `0x19ec60` (134 entradas) não cobre −7503. NÍVEL D · CONFIRMAR · 0%. Resolve-se com: `NvBroadcastCore.pdb` (GUID `395b81629a092543a9f2d76832bbec34`, age 1) ou `NVVideoEffects.dll` + runtime no Windows (A16).
- [ ] R59-OTA-4 — `NvCV_GetErrorStringFromCode(−7503)` em runtime com `NVVideoEffects.dll` (item 1776): residual A16. Ramo local FECHADO a 100% (R57/C696): sem a DLL, o fallback devolve `'NvCV error string unavailable'`. Ramo com a DLL: 0% — `NVVideoEffects.dll` ausente neste ambiente (0 ficheiros em `~/workspace`, re-verificado 2026-12-08; não vem no instalador; só por OTA, decisão D-L2-1 pendente, A8). A string real que a DLL devolve para −7503 só se obtém num Windows com a DLL + GPU, chamando a função em runtime. NÍVEL D · CONFIRMAR · 100% local / 0% runtime. Não tentada execução (A16 + A7).
- [ ] R59-OTA-5 — Desfecho em runtime do ramo `USE_APP_PATH` (item 1740): residual A16. Mecanismo estático e entradas 100% (R56/R57/C697), censo re-verificado nesta rodada: `USE_APP_PATH` UTF-16LE ×1, `NV_VIDEO_EFFECTS_PATH` UTF-16LE ×1, `NV_AR_SDK_PATH` UTF-16LE ×1, `CUDA_ENABLE_MODULE_LAZY_LOADING` ASCII ×1 (exactamente as 4 variáveis da R57); `NVVideoEffects.dll` UTF-16LE ×1. Desfecho em runtime: 0% — reduz-se a dois factos observáveis só na máquina-alvo: (a) existe `C:\NVVideoEffects.dll`? (b) resultado da verificação Authenticode + override (flag `0x2c3ebc`, único escritor `0x118541` a partir da cadeia de certificados). Não verificável neste servidor (sem Windows/GPU; A16). NÍVEL D · CONFIRMAR · 100% estático / 0% runtime. Não tentada execução (A16 + A7).

### PERGUNTAS (17)

- [ ] `0xd087c` é `_GetThrowImageBase` (getter TLS+0x68, 18 B) — nome fechado, item 1888
- [ ] Quarteto TLS nomeado: `0xd0868` `_GetImageBase` (+0x60), `0xd087c` `_GetThrowImageBase` (+0x68), `0xd0890` `_SetImageBase`, `0xd08a8` `_SetThrowImageBase`
- [ ] TLS+0x68 é a throw image base (relocação dos RVAs do ThrowInfo), não o objecto de excepção corrente
- [ ] `__current_exception` é o endereço de TLS+0x20 (não `0xd087c`); `__current_exception_context` é &TLS+0x28
- [ ] `0xd2678` é `CatchIt<__FrameHandler4>` (209 B, byte-idêntico ao `CatchIt<__FrameHandler3>` do PDB 14.22)
- [ ] `0xd24e0` ≈ `BuildCatchObjectInternal` (193 B vs 194 B no PDB, chamado só quando pConv != 0)
- [ ] `0xd04f8` é `__FrameHandler3::UnwindNestedFrames` (template STATUS_LONGJUMP em RVA `0x10d930`, chama `RtlUnwindEx`)
- [ ] `0xd0128` não é `__AdjustPointer`; papel GetEstablisherFrame ~65%, nome exacto por provar
- [ ] `0xd3de4` é o leitor de tryblock do cursor FH4 (4 ints comprimidos + 1 dword → campos `+0x0/+0x18/+0x1c/+0x20/+0x24`)
- [ ] `0xd3d68` é a init do cursor FH4 (struct 0x50 B, ImageBase em `+0x40`)
- [ ] `0xd4354` é o descodificador de entrada de unwind do cursor FH4
- [ ] Nome MSVC de `0xd3de4` DESCONHECIDO — resolveria: PDB do CRT 14.29 (GSI) ou fonte do CRT
- [ ] Nomes das chaves 24/38 DESCONHECIDOS (0%) — esgotamento das vias locais confirmado nesta rodada
- [ ] Gateway MCP usa effect IDs (strings), não chaves numéricas — não nomeia 24/38
- [ ] Nenhum enum `NVMXNCLT_*` no JS tem valores 24/38 — só timeouts de notificação e tipos de execução de efeito
- [ ] Dispatcher `0x57110` é o método virtual #3 da vtable em RVA 0x12a7a8; op guardada em `+0x70` do objecto
- [ ] Resolveria: PDB interno do Core, enum da UI antiga, ou desofuscação da tabela de strings do `main.js`

### RING (3)

- [ ] R59-RG-1: Nomes dos 5 órfãos continuam DESCONHECIDOS (0% provados; itens 1632/1688; bits 0x80000, 0x100000, 0x200000, 0x400000, 0x1000000; índices 6, 16, 22, 23, 24) — mas há 3 NOMES NOVOS de efeitos/serviços na app, candidatos por eliminação (~40% o conjunto): `livePortrait` (tabela do bundle idx 0x3a7d, 6×; `cameraEffects['livePortrait']` com `enabled`; `liveportrait_server_uri` → `liveportrait_client_config.json`; GUID de servidor `cc3c559e-e39b-46db-aaa4-b68b11b9b2be`, idx 3 do ciclo de 58 pares GUID do `.node`), `speechLivePortrait` (idx 0x4300, 5–6×; `cameraEffects['speechLivePortrait']`; GUID `25106f80-ad3c-41b8-b0cb-21f4ebf753f6`, idx 27 do ciclo) e `S2S` (idx 0x2d39, 11×; `microphoneData['S2S']['enabled']`; `MicrophoneEffects.S2S` com `inputlang`/`outputlang`/`voice` = FontVoice; GUID `0259e29d-7f1c-4fdd-b309-d7acb8e4d564`, idx 23 do ciclo) — os três ligados em bloco pelo `mai-toggle` e com tratamento especial no modal de incompatíveis (rótulo genérico, fora do descritor do Core); 0× no Core (strings/RTTI), o que é coerente com serem órfãos (o Core só conhece índices); referências públicas: NGC "Speech Live Portrait Server" (anima um retrato com áudio; micro-serviço cloud GPU) e notas CES 2023 (Live Portrait em early access). Hipótese de atribuição (~10–20% cada, NÃO prova): 6 = S2S (mic, grupo 5), 16/24 = livePortrait + 1 desconhecido (vídeo, grupo 4), 23 = speechLivePortrait (derivado: strings do 6 + parâmetros do 16/24, valida no grupo 5); 22 e o segundo de 16/24 sem candidato. Excluídos: `faceTracking` (parâmetro de `vignette`), `FontVoice` (opção de voz do S2S), `comprehensionEffects`/`maiEffects` (só tabela, sem uso), `Speaker Focus` (speaker-side; nenhum órfão é speaker-side). Se confirmados, são serviços de nuvem Maxine — fora do âmbito do nosso programa CPU. Só fonte/PDB ou as `instructions` ao vivo (A16) resolvem; rota nova por tentar: a função do `.node` que constrói os 26 blocos a partir do estado JS.
- [ ] R59-RG-2: Nome simbólico do GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` continua DESCONHECIDO (0%; item 1692) — mas o PAPEL está estabelecido a ~90–95%: é o nome (string, 36 caracteres) do objecto de memória partilhada 1 do Output Bridge (Boost.Interprocess): no Core é membro string em `obj+0x28`, atribuído no ctor `0x20f160` (`std::string::assign`, `0x20f4ae`), validado a comprimento 36 no producer Initialize `0x211200` (`cmpq $0x24,0x38(%rsi)` em `0x2112dd`, senão "Invalid Output Bridge Shared Memory Producer params 1" e −40) e passado como nome ao helper de criação da SHM (`0x20d800`, `0x211460`); no vcam x64 é o membro `+0x28` do objecto estático em `0x180075120`, inicializado por `0x16160` (10+ sítios de chamada no consumidor SHM) e rodeado por strings de consumidor SHM + `boost::interprocess_exception`; há um SEGUNDO nome de SHM, `8257aa14f57b434a6b2a98c` (24 hex, prefixo de um SHA-256 de 64 hex), usado pelo Producer 2 / Consumer 2 (Core 2×, vcam x64/x86 1× cada). Negativos novos: 10 headers do SDK oficial com 0 ocorrências (ks.h, ksproxy.h, ksmedia.h, uuids.h, ksuuids.h, mfapi.h, mfidl.h, evr.h, dshow.h, Mferror.h) — não é GUID da Microsoft nem de COM/KS; 9.ª pesquisa web, 0 resultados relevantes. Só fonte/PDB dá o nome simbólico da variável. No nosso programa: a ponte Core↔vcam usa objectos SHM com NOME (um por canal + semáforo/App Tracker), criados pelo produtor e abertos pelo consumidor pelo mesmo nome.
- [ ] R59-RG-3: Nome do valor 2 + nome exacto do método em fonte continuam DESCONHECIDOS (0%; item 1753, residual) — cadeia a 100% mantida (Core `0x74030` → `0x74ce0` → `.node` → renderer → preload → gateway → MCP `instructions`). Negativos novos: (a) o Core NÃO exporta nada de compatibilidade/validação (38 exportações: só `NVMXNCLT_*` genéricos + `NvCVImage` + `NvAFXPLUGIN_*Effect*` de endpoints; `0x74030`/`0x74ce0` internos); (b) os `__FILE__` do Core são só 4 ficheiros NVIDIA (`mediafile_io` NvDecoder/NvEncoder/NvEncoderCuda + telemetry) + gflags/glog — nenhum ficheiro da matriz; no `.node`/MCP/vcam, 0 ficheiros NVIDIA. Os nomes JS (`getCompatibilityList`, `checkEffectCompatibility`, `validatePersistedEffectCombination`, `CORE_EVENT_VALIDATE_EFFECT_COMBINATION`) não são o nome do método C++ — não registar como tal. Regra de parada para os nomes: só PDB/fonte (não está no instalador; OTA vedada por A8). No nosso programa: compatibilidade por listas de grupos incompatíveis, não por tri-estado na UI.

## §13 — Triagem / 8 desconhecidos / gaps

**8 desconhecidos INALTERADOS: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.** A R59 não resolveu nenhum dos 8, mas estreitou 3 deles em substância:
- **#2** (nomes de códigos de erro): estreitado — a UI só conhece −12000 da família `0xFFFFD1xx`; −12001/−12002 são internos; novo membro −7513 com mensagem na UI e 5 produtores no Core; −9114/−7600 continuam sem nome e nunca chegam à UI; censo CodeView dos 34 PEs; via PDB fechada nos servidores públicos; GUID canónico do PDB do Core.
- **#3** (parâmetros da vinheta / recorte dos olhos): estreitado — `+0x314` = `strength` a ~95% (default 0.6625, sentinela −1.0); `+0x318` = falloff/raio com fórmulas exactas; `+0x31c` = vestigial; centro da vinheta com faceTracking = centro da face − centro da frame, por-frame; bloco de controlo de 12 B é do produtor 2 (canal 2); GUID VIDSRC = `IID_IMF2DBuffer` a ~95%. Anomalia nova em aberto: `+0x314` nunca é lido como float pelo caminho de computação da vinheta (R60).
- **#4** (runner da cadeia / Setup): estreitado — C712 corrigida: `0x144d80` É o dispatcher de Setup por estágio (invocação via vtable+0x10); cadeia `0x126460 → 0x14b770 → 0x149c80 → 0x144d80 → Setup`; produtores das entradas em fila resolvidos a ~90%; `+0x8` = tag de família/domínio.
- **#6** e **#8**: intocados nesta rodada.

**Triagem §0(f) inalterada em número: 81 resolvidas / 23 estreitadas / 3 abertas ((6), (31), (48), todas A16 — teste vivo).** Nenhuma das 23 estreitadas foi resolvida por inteiro; #2, #3 e #4 estreitaram-se mais.

**Gaps G1–G22 inalterados em número: 10 fechados, 6 parciais, 4 abertos, 2 limites permanentes.** Em substância: **G19 estreitado** (tabela de erros da UI, novo membro −7513, censo dinâmico de tempo, rotas dos servidores de símbolos fechadas); **G14 estreitado** (vtable secundária completa 23/23, `CMediaType` 0x58 B, `DecideAllocator`/`DecideBufferSize` com provas por índice de vtable); **G22 avançado** (prova de não-polimorfismo do singleton cudart; alcançabilidade EH-only de `0x221cd0` com VolatileAccessTable validada); **G13 inalterado** (nenhuma frente tocou em SASS); **G15 intacto**.

## §14 — Problemas

- **RAM curta (estrutural).** Durante a rodada, a RAM livre ficou entre ~129 MB e ~420 MB. Nenhuma frente lançou o Ghidra (limiar de 500 MB). Todo o trabalho foi feito com objdump/strings/Python. O dataflow do Ghidra para o sítio do setter `0x13cd00` (item 1721) continua por fazer quando a RAM permitir.
- **Armadilha dos endereços de 9 dígitos (reincidência).** A R58 perdeu o "1" inicial em dois endereços (`0x96410`/`0x90050` → reais `0x196410`/`0x190050`, C746) e o "2" inicial no dtor do registo (`0x26df0` → real `0x226df0`, C744). A mesma armadilha explica o erro da R58-T1b-2. Lição: verificar sempre os endereços com 9 dígitos por leitura directa do corpo da função.
- **Citação da GRAFO ao GUID do PDB em forma raw.** A frente GRAFO citou o GUID do PDB do Core na forma raw (`395b8162-…`); a forma canónica é `62815B39-099A-4325-A9F2-D76832BBEC34` (C760, KE). A citação fica corrigida por esta mesma C760.
- **Observação não re-verificada (KE-3).** A frente KE regista como observação (não re-verificada) que um fetch de `d3dcompiler_47.pdb` no `msdl` com o GUID na forma canónica devolveu conteúdo (HTTP 200, binário sem texto extraível), consistente com a forma canónica ser a forma do servidor. Não é prova — fica registado como observação.
- **O Ghidra não foi lançado por nenhuma frente** (RAM abaixo do limiar). Nenhum problema de LockException nesta rodada (cada frente usou os seus próprios ficheiros; não houve projectos partilhados).
- **Nenhum problema de handoff nesta rodada** (rótulos correctos; nenhuma frente duplicada; nenhuma falha por limite de output).

## §15 — Próxima rodada (Rodada 60)

Listagem fechada (novos achados vão para a Rodada 61, regra A4):

- **Q1** — Semântica dos códigos de evento 38/61/62; significado de `+0xa4` (1 só em 3 efeitos de fundo); significado exacto na UI de cada valor de `effect_input_type` (1, 2, 3, 7, 8, 11, 12, 13); callers do slot 22 (`0x207170`); conversores `0x203920`/`0x2030d0`/`0x203e30` lidos por inteiro; `0x2001a0` lido por inteiro; `0x205e90` lido por inteiro; campos do helper `+0xcc`/`+0x7c`/`+0x84`.
- **Q2** — Desofuscar as tabelas de string-array do JS (Electron + bundle) para decidir se `state_data`/`message_type` são consumidos; investigar o dtor gémeo estático `0x226e70`.
- **Q3** — Papel exacto de `0x55d00` (irmão de `0x51ca0`, não totalmente dissecado); nome simbólico da classe worker (vtable `0x12a7a8`); vector#2 do T2a(b) — escritor por identificar; T3 [BLOQUEADO] (nomes das 5 cópias, item 1720) e T4 [BLOQUEADO] (nome de −7502, item 1761) — só PDB/fonte.
- **Q4** — Logger `0x1472c0` lido por inteiro (offsets exactos de `new_format`/`cached_format`); conversores `0x5b170` lidos por inteiro.
- **OLHOS** — Mapeamento exacto launcher `0x1725a0` → 11 parâmetros do kernel; onde `+0x314` (strength) entra no kernel (anomalia: nunca lido como float pelo caminho de computação da vinheta); escala exacta de `+0x314` (0–1 vs 0–100); puzzle do slot 3 do `IID_IMF2DBuffer`; nome de [mapeado+4] (item 1709) e sítio do setter `0x13cd00` (item 1721 — dataflow do Ghidra quando a RAM permitir, ou PDB).
- **GRAFO** — Sub-objectos IAM em +0x168/+0x170/+0x178; funções `0x22810` (provável `CSource::AddPin`) e `0x20bd0` (implementação de `Connect`).
- **KE** — Nomes simbólicos de −12002/−12001/−12000 (item 1835), −9114/−7600 (itens 1727/1728), −7513 e −7503/−7502 — PDB/fonte; tempo real (item 1716, A16 — só runtime no Windows com GPU, protocolo registado em KE-5).
- **OTA** — Descodificar o blob FH4 de `0x12b5b0` para o tipo exacto de funclet de `0x221cd0` (catch vs unwind, item 1927); possível download do `cudart_static.lib` 12.8.x (vários GB — precisa de decisão); nome de `0xffffe2b1` (item 1392) — PDB/fonte.
- **PERGUNTAS** — Nome MSVC exacto de `0xd0128` e de `0xd3de4` (precisa do PDB do CRT 14.29 / GSI); nomes das chaves 24/38 (item 1750).
- **RING** — Traçar a função do `.node` que constrói os 26 blocos de 0x268 B a partir do estado JS (prova índice↔nome dos órfãos); nome do valor 2 + método em fonte (item 1753) — PDB/fonte.

Fora de rodada (pendente de decisão do Tonny): D-L2-1 (OTA — download de `NVVideoEffects.dll` / `.trtpkg`, A8) e a decisão nova da Q4 (download OTA do NuGet `Microsoft.Windows.SDK.CPP.x64` para o `winnt.h` verbatim, item 1668, e/ou do `nvCVImage.h` do Maxine SDK para o nome do formato 30, item 1912 — ver §16).

## §16 — Formato final

**Feito:** 10 frentes em paralelo, todas entregues com ficheiro de evidência próprio. 41 itens novos 1890–1930 (23 por inteiro + 18 parciais); 6 parciais antigos viraram por inteiro (1847, 1859, 1870, 1872, 1884, 1888); 45 correcções C725–C769; 150 entradas novas [ ] no checklist; totais consolidados: 1882 itens (1591 por inteiro + 291 parciais), C1–C769. 8 desconhecidos inalterados: 3 resolvidos, 5 parciais, 0 desconhecidos.

**Testado, com números:** índice §0 verificado contra o disco antes da síntese (1841 itens, C1–C724, md5 `a87ad9985d047a557983fa18afde1f74`, 3448 linhas); "parciais antigos viraram por inteiro" verificados contra o texto real do índice (6 flips: 1847, 1859, 1870, 1872, 1884, 1888); checklist extraído por programa dos 10 ficheiros das frentes (150 entradas: Q1 39, Q2 6, Q3 23, Q4 25, OLHOS 14, GRAFO 13, KE 5, OTA 5, PERGUNTAS 17, RING 3); gate 4K confirmado pela síntese com segunda leitura independente do loop `0x201e32–0x20219c` (índice constante 0; tabelas byte-idênticas, primeiro par (3840,2160), verificado por parse PE); correcções C725–C769 verificadas contra os textos reais das frentes (C-Q1-1…18, C-Q2-2/3a/3b, C-Q3-2/3, C-Q4-1…4, C-OLHOS-1/5/10/11/12, C-GRAFO-1/2/3, C-KE-1, C-OTA-1/2, C-PERGUNTAS-1/2/3/5, C-RING-1/2/3).

**Não testado e motivo:** nenhuma execução live de qualquer binário (A16 — sem GPU/webcam/Windows neste servidor; A7 — análise estrutural apenas). O Ghidra não foi lançado por nenhuma frente (RAM livre 129–420 MB durante a rodada, abaixo do limiar de 500 MB).

**Problemas:** ver §14 (RAM curta; armadilha dos endereços de 9 dígitos — 2 correcções; citação da GRAFO ao GUID em forma raw; observação não re-verificada da KE-3).

**Decisão necessária:** **o Tonny aprovar ou não o download OTA do NuGet `Microsoft.Windows.SDK.CPP.x64`** (o `winnt.h` verbatim, para os nomes exactos dos membros + bit 0x8000, item 1668) **e/ou do `nvCVImage.h` do Maxine SDK** (para o nome do formato 30, item 1912) — ambos barrados por A8/D-L2-1 sem essa aprovação. Pendente de decisão do Tonny (fora de rodada): D-L2-1 (OTA — download de `NVVideoEffects.dll` / `.trtpkg`, A8). Nenhuma outra decisão necessária para a R60 — a listagem está fechada no §15.
