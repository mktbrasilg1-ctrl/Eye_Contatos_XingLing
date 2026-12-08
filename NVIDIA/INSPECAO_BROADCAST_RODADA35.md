# Inspeção do NVIDIA Broadcast — Rodada 35

**Data:** 2026-12-04 (início 20:35 -03, fim 20:59 -03)
**Status: CONCLUÍDA** — documentada em tempo real, edição por edição.
**Objetivo da rodada:** continuar de onde a rodada 34 parou, sem refazer o
que já foi feito. Ângulos (§5 da rodada 34, nesta ordem): (1) quem carrega
o Core e chama os seus exports (pendente maior da 34); (2) as entradas
que faltam nomear — quem chama o thunk `0x21b5d0` (`76d80`) e o nome de
`24290` (destrutor do objeto global); (3) SuperRes — gama a montante de
`"QualityLevel"` (slot 6, `+0x188` bruto) e mais controlos no slot 6;
(4) R34-7 — prefixo exato da string de log do contador 300; (5) Ghidra —
registar o incidente do JDK em `SETUP_GHIDRA.md` §5 e separar
`774e0`/`77742` no projeto se for preciso; (6) próximas funções (Roteiro
R35–R40) — mapa de slots da vtable do GazeWarp (slots restantes),
FaceTrack / landmarks / normalização de pose; (7) re-checagem e correção
das suposições antigas, pedaço por pedaço, contra a evidência nova (ordem
do operador: corrigir o que estiver errado, no trecho antigo também).
**Fonte principal: o executável.** Internet só como complemento.
**Regras mantidas:** FOCO 100% nos olhos (Eye Contact ao vivo, CPU,
Windows 10/11, PC do Tonny: Xeon E5-2630 v3, 16 GB RAM, AMD RX 580 8 GB,
sem RTX, sem NPU, meta <33 ms/quadro via OBS Virtual Camera) — MAS
nada que aparecer junto com o programa é descartado: tudo que for
encontrado no caminho é bônus e fica registrado, mesmo que não resolva
um item dos olhos. REGRA BLOQUEADA (2026-12-04 06:29, reforçada 06:38):
não perguntar/sugerir nada sobre hardware, nada pago, nada com cartão
de crédito — e nenhum cartão/widget de sugestão; nada instalado/rodado/
baixado por OTA; nada de burlar verificação de GPU; nada de extrair/
copiar pesos; nada de decifrar `.bin`. Pensamento do programador
(portão sim/não, caminho e ordem) é a base da base — registrar.
**REGRA ABSOLUTA DE AVISO (Tonny, 2026-12-04 17:37):** ao fim de CADA
rodada, avisar o Tonny IMEDIATAMENTE, na hora, com o que foi resolvido
e a contagem dos 8 DESCONHECIDOS. Nunca acumular duas ou mais rodadas
num só aviso, nunca pular uma rodada. A rodada só está completa quando
o Tonny foi avisado.
**REGRA ABSOLUTA DE AVISO AO SILVIO (Silvio, 2026-12-04 ~20:51):** ao
fim de CADA rodada, assim que ela termina, avisar o Silvio
IMEDIATAMENTE, na hora, com o que foi resolvido e a contagem dos 8
DESCONHECIDOS. Nunca acumular duas ou mais rodadas num só aviso, nunca
pular uma rodada. A rodada só está completa quando o Silvio foi avisado.
Esta regra vale além da regra de avisar o Tonny (2026-12-04 17:37,
mesmo teor) — os dois têm que ser avisados ao fim de cada rodada.
Registrada nos mestres (PLANO §12, nas duas cópias) junto com esta
rodada.
**REGRA ABSOLUTA DE SUBIR PARA O GITHUB (Tonny, 2026-12-04 17:55):**
toda vez que uma rodada terminar, subir também os arquivos atualizados
direto para o GitHub, no repositório tonnyrox/Nvidia_Broadcast_XingLing,
nas duas pastas (`projeto-contato-visual/` e `inspecao-broadcast/`), para
deixar tudo registrado lá e não perder nada. A rodada só está completa
quando os arquivos estão no GitHub e o Tonny foi avisado. O upload usa a
API do GitHub (bulk upload em
`~/workspace/custom-connectors/custom.github/bin/github_bulk_upload.py`);
nunca subir o .exe (198 MB, acima do limite) e nunca pesos copiados.
**REGRA DA PENDÊNCIA / QUEBRA-CABEÇA (Tonny, 2026-12-04 17:58):** item
pendente NÃO trava a rodada nem o upload para o GitHub. Registre a parte
do caminho que achou, deixe guardado e BEM CLARO o que ficou faltando e
onde tem que voltar — o trabalho é montar um quebra-cabeça, pedaço por
pedaço, e a próxima rodada continua de onde esta parou.
**Documentação em tempo real:** este arquivo é atualizado edição por
edição, para não perder nada se cair a energia (regra do Tonny,
2026-12-04 05:40). Regra mestre: loop de 100 rodadas — esta é a 35ª.
**NOTA DESTA RODADA:** executada por três agentes de pesquisa em paralelo
(R35-1 quem carrega o Core; R35-2/3/4 pendências finas + nota do JDK;
R35-6 GazeWarp/FaceTrack no Ghidra) mais a síntese e o housekeeping dos
mestres feitos pelo agente da rodada. Nada instalado, nada rodado, nada
baixado por OTA, nada extraído além dos módulos do instalador já listados
abaixo (só para análise estrutural, como a 33/34 fizeram). Os três
agentes propuseram numeração própria (92–95, 92–109) — a numeração final
desta rodada é a da tabela §3.0 (itens 92–119, correções C18–C20), sem
colisões.

## 0. Verificação de abertura — os mestres estão íntegros (e sincronizados)

**Conferência no início da rodada:** `BROADCAST_ANALISE.md` 7.729 linhas,
`MAPEAMENTO_COMPLETO.md` 4.016, `PLANO_MESTRE.md` 2.989 (2.960 ao fim da
34 + 7 linhas da regra de aviso ao Silvio, registrada nesta rodada),
`PIPELINE_BROADCAST.md` 594 — os 4 pares md5-idênticos nas duas pastas
(PLANO `5bc6b82c`, ANALISE `d46a1652`, MAPA `2834fdfd`, PIPELINE
`14a354da` — verificado no início desta rodada).
**Índice:** `INDICE_ITENS_RESOLVIDOS.md` — itens 76–91, C11–C17; próximos
números a partir de **92** (itens) e **C18** (correções).

## 0.1 Verificação do instalador e das evidências reutilizadas [EXE]

**Instalador:** `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`
— 198.199.864 bytes, SHA256
`c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`
(igual ao registrado; não re-baixado).
**Core reutilizado da 33:** `rodada33/core/NvMaxineClient/nv/
NvBroadcastCore.dll` (3.209.328 bytes, SHA256
`f0963aecbd452f79c7787cc7ddee09e473cc9a6b4f432d9c1ce0cb9d0020908f`),
com `rodada33/core_dis.txt` (577.528 linhas) e `pdata_r33.json`
(5.362 funções) — reutilizados, não reconstruídos.
**Módulos da 34:** `rodada34/modules/` — `NvBroadcastMCP.exe`,
`NvTelemetry64.dll`, `MaxineThinClientExt.dll` (×2), `NVIDIA Broadcast.exe`
(Electron, 202 MB).
**Ghidra:** projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33` (Core já
analisado); JDK 25.0.5.1 presente no início desta rodada (ver §1).

## 1. Ferramentas testadas — funcionou / não funcionou / por quê

| Ferramenta | Resultado | Detalhe |
|---|---|---|
| `objdump` + `strings` + Python 3.12 | FUNCIONOU | Reutilizado o `core_dis.txt` da 33 (577.528 linhas) e o `pdata_r33.json` (5.362 funções); buscas por strings/importações/RVA32 nos módulos; leitura direta da vtable do GazeWarp com `struct` (conferida com `od`). |
| Ghidra 12.2 + JDK 25 | FUNCIONOU | Projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33` reutilizado, sem re-análise; 38 descompilações novas nesta rodada em `rodada35/ghidra/` (ver §3.3); JDK presente desde o início, nenhuma reinstalação (ao contrário da 34). |
| Craft Anything CLI v0.6.1 | NÃO USADO PARA INSPEÇÃO PROFUNDA | Em modo Clean Room (padrão) ele recusa `core-target-open`/`core-archive-show` ("This looks inside the original, which Clean room never does" — verificado na 33). A inspeção desta rodada é feita com `objdump`/`strings`/Python/Ghidra, como na 33/34. `--deep` não foi usado (decisão do Tonny). |
| `7z` 23.01 | FUNCIONOU (com incidente) | Extração seletiva de módulos do instalador, só nomes/tamanhos + análise estrutural. **Incidente:** o `7z` tinha sumido do servidor (mesmo reset de rootfs que levou o JDK na 34); reinstalado via `apt --fix-broken install` + `p7zip-full` (7zip 23.01) — e o `apt --fix-broken` reinstalou de passagem o OpenJDK 25.0.5.1. |

## 2. Metodologia desta rodada

1. Housekeeping no fim (§3.0): aplicar a 35 aos mestres, nas duas cópias, com md5 verificado — depois dos achados, para a 35 não herdar divergência.
2. Três frentes de pesquisa em paralelo (agentes separados, arquivos separados em `rodada35/`): (a) quem carrega o Core; (b) pendências finas R35-2/3/4 + nota do JDK; (c) Ghidra — mapa de slots do GazeWarp e FaceTrack.
3. Registrar cada achado neste arquivo imediatamente (tempo real).
4. Quando o assembly contradiz uma rodada anterior, a correção vai para §4 (C18 em diante) E para o trecho antigo nos mestres — como a 32 fez com C1–C3, a 33 com C4–C10 e a 34 com C11–C17.
5. Internet só como complemento; o executável decide.
6. Tudo que aparecer no caminho e não for dos olhos vai para §3.10 (Bônus), com evidência e ponto de retorno — nada é descartado.

## 3. Achados novos (com evidência)

### 3.0 Housekeeping — a Rodada 35 aplicada aos mestres [DOC]

Aplicado no fim da rodada (ver §7): novas seções **§7.37 / §10.54 /
§4.37** nos mestres, nas DUAS cópias, com md5 verificado; correções
C18–C20 aplicadas também nos trechos antigos; itens v0.4 novos 90–93
(PLANO §7.3) e 113–116 (MAPA §5); índice atualizado (itens 92–119,
C18–C20; próximos números a partir de 120 e C21). A regra absoluta de
aviso ao Silvio (2026-12-04 ~20:51) foi registrada no PLANO §12, nas
duas cópias, junto com esta rodada (PLANO passa de 2.960 para 2.989
linhas antes da aplicação da 35).

### 3.1 Quem carrega o Core (R35-1) [EXE] — RESOLVIDO

Fonte: `~/workspace/nvidia-broadcast/rodada35/R35-1_loader.md` (relatório
completo, 25.275 bytes). **O pendente maior da 34 está resolvido: o
carregador é o addon nativo Node `NvBroadcastBackendComm.node`.** Verificado
independentemente pelo agente da rodada: o arquivo existe no caminho
declarado e as suas strings contêm `NvBroadcastCore.dll` e os nomes
`NVMXNCLT_*`.

**A cadeia completa (JS → .node → Core):**

```
Electron "NVIDIA Broadcast.exe"
  └─ app.asar → build/electron/main.js
       └─ var backend_comm = require(backend_node_path)      // backend_node_path = path.join(..., '//NvBroadcastBackendComm.node')
            └─ NvBroadcastBackendComm.node  (N-API, napi_register_module_v1)
                 └─ thread em 2º plano → loader 0x4e6f0  (MaxineCoreLoadAndInitializeCheck)
                      └─ monta caminho <dir-do-exe>\NvBroadcastCore.dll
                           └─ LoadLibraryExW (helper 0x4d2f0) → HMODULE guardado no singleton+0x18
                                └─ wrappers resolvem via GetProcAddress (IAT 0x180108078) e chamam:
                                   NVMXNCLT_InitializeMaxineThinClientCore (0x9820)
                                   NVMXNCLT_SetObject (0x9ab0)
                                   NVMXNCLT_GetObject (0x92f0)
                                   NVMXNCLT_GetUint64 (0x9760)
                                   NVMXNCLT_SetUint32 (0xa1f0)
                                   NVMXNCLT_SetCoreBackendMetadata (0x9960)
                                   NVMXNCLT_UninitializeMaxineThinClientCore (0xa380)
```

- **Item 92 — o carregador é o `.node`:** `NvMaxineClient/ui/
  NvBroadcastBackendComm.node`, 1.391.104 B, SHA256
  `78c8bb42b4e3b003fe8750f134cd4b0fafa6ea6af35bdc15bf3a4230089ea81d`,
  PE32+ x86-64, base `0x180000000`. Exporta `napi_register_module_v1`
  (addon N-API genuíno, carregável por `require()` do Electron). **Não
  importa o Core** (nem estático nem delay): importa só `KERNEL32.dll`,
  `ADVAPI32.dll`, `SHELL32.dll`, `SHLWAPI.dll`, `MFPlat.DLL`,
  `MFReadWrite.dll`, `ole32.dll`, `OLEAUT32.dll`, `USER32.dll`,
  `d3d11.dll`, `dxgi.dll`, `dbghelp.dll`. É por isso que a busca por
  strings nos 5 módulos da 34 não achou nada: o nome do DLL só existe
  dentro do `.node` — e o JS nunca nomeia o Core (zero ocorrências de
  `NvBroadcastCore` no `app.asar` inteiro, 109 MB).
- **Item 93 — o loader `0x4e6f0` e a thread em segundo plano:** o loader
  monta `<prefixo> + "NvBroadcastCore.dll"` (prefixo em singleton+0x8,
  nome em singleton+0x10), chama o helper `0x4d2f0` (único chamador do
  helper no binário inteiro; valida caminho absoluto, `GetFileAttributesW`,
  `CreateFileW` `GENERIC_READ`, depois `LoadLibraryExW` via IAT
  `0x1801080b0`) e grava o HMODULE em singleton+0x18 (`0x4e869`). O
  endereço do loader é tomado como ponteiro em `0x180068342` (`lea …
  # 0x18004e6f0`) e passado a `0x6eec0` (spawn de thread, dentro de
  `0x67fb0`) — não há `call` direto ao loader em lugar nenhum. O validador
  `0x4e0b0` retorna `-10` se o HMODULE (singleton+0x18) for NULL — é o
  portão "core carregado?".
- **Item 94 — os 7 wrappers `NVMXNCLT_*` (7 de 10):** todos resolvem o
  nome por `GetProcAddress` (IAT `0x180108078`, 85 call sites no binário)
  e chamam o ponteiro resolvido. Initialize `0x57110` (RVA 0x9820),
  SetObject `0x502e0` (0x9ab0), GetObject `0x50820` (0x92f0), GetUint64
  `0x504c0` (0x9760), SetUint32 `0x50630` (0xa1f0), SetCoreBackendMetadata
  `0x5e370` (0x9960), Uninitialize `0x4f4b0` (0xa380). **`GetUint32`
  (0x96a0), `SetString` (0xa130) e `SetUint64` (0xa2c0) NÃO aparecem no
  `.node`** — nem como string, nem como `lea`. Quem chama essas três —
  se alguém chama — continua DESCONHECIDO.
- **Item 95 — o Initialize e a máquina de estados:** o wrapper
  `0x57110` chama o `Initialize` do Core com a struct `{1, 1000, 1000}`
  (dword 1, qwords 0x3e8/0x3e8, em `0x57216`); sucesso → log
  `"Initialization of Maxine core successful."` e flag de inicializado = 1
  (`0x572c3`); falha → `"Initialization of Maxine core failed. Err : "`.
  O wrapper é referenciado como ponteiro numa tabela de ponteiros de
  função em `.rdata` (VA `0x18012a7c0`) — por isso não há `call` direto
  a ele. O SetObject é chamado de dentro do Initialize 6 vezes
  (`0x5743e`–`0x574d3`); GetObject tem 6 call sites, SetUint32 tem 6,
  GetUint64 tem 2. Os casos 0–13 da máquina de estados (switch em
  `0x70(%rcx)`) e os wrappers `0x5e370`/`0x4f4b0` até o `call *%rax`
  não foram dissecados — ficam para a 36.
- **Item 96 — o lado JS:** `app.asar` (109.414.492 B) tem header JSON no
  offset 0x10 (4.724.563 bytes, 17.860 arquivos). Em
  `build/electron/main.js` (191.173 B), `backend_comm` ocorre **115
  vezes**; `backend_node_path = path.join(...)` (dev: a partir de
  `app.getAppPath()`; instalado: a partir de `app.getPath(...)`) e
  `require(backend_node_path)`. O literal `'//NvBroadcastBackendComm.node'`
  está na tabela de strings do arquivo (offset 0x172c23a no asar). O JS
  chama métodos do `.node` com os nomes exatos que existem como strings
  no `.node`: `backend_comm['ReadMaxineConfig'](NVMXNCLT_GLOBAL_CONFIG_BINARY,
  'global_config.json')`, `backend_comm['getStringCorrespondingGUID'](...)`.
  O renderer (`build/static/js/main.9a096b52.js`, 6.632.460 B) contém os
  enums `NVMXNCLT_NOTIFICATION_TIMEOUT_SHORT` (=0x1388/5000),
  `NVMXNCLT_NOTIFICATION_TIMEOUT_LONG` (=0x2710/10000),
  `NVMXNCLT_EFFECT_EXECUTION_TYPE_LOCAL`.
- **Item 97 — bônus do carregador (ver §3.10 B1–B3):** o filtro de câmera
  virtual fala com o Core por **memória compartilhada**
  (`NvMxnCltShmConsumer` em `NvVirtualCameraFilter_x64.dll`); o `.node`
  também carrega `avatar_profile.dll` pelo mesmo mecanismo (singleton+0x20);
  o `.node` verifica assinatura do módulo que o carrega (`"Module loading
  backend_comm module is not signed."`).
- **O que continua DESCONHECIDO no carregador:** o prefixo exato do
  caminho (singleton+0x8 — o setter não foi isolado; o caminho provável é
  `<dir-do-exe>\nv\NvBroadcastCore.dll`, mas isso é inferência, não
  evidência); quem chama `GetUint32`/`SetString`/`SetUint64`; os wrappers
  `0x5e370`/`0x4f4b0` até o `call`; os casos 0–13 da máquina de estados;
  os segmentos exatos do `backend_node_path` (strings ofuscadas no JS);
  o thunk `0x21b5d0` continua sem chamador conhecido — o `.node` tem uma
  tabela de ponteiros de função em `.rdata` (arquivo 0x128da8–0x128e18)
  que pode conter o elo, mas ela só foi listada, não cruzada com os RVAs
  do Core (R36).
- **Módulos descartados nesta parte (re-verificados ou extraídos agora):**
  `NvBroadcastMCP.exe`, `NvTelemetry64.dll`, `MaxineThinClientExt.dll`
  (×2 — as duas cópias **diferem**, md5 `9a8e71d4…` vs `47c3b3a1…`),
  `NVIDIA Broadcast.exe` (não carrega o Core diretamente — carrega o
  `.node` via Electron), `psl.dll` (30.832 B, nem importa `LoadLibrary`),
  `NvVirtualCameraFilter_x64.dll` (563.312 B, memória compartilhada),
  `NvBroadcastInstallerOTAUtility.exe` (2.481.264 B, zero refs ao Core),
  `nvrtxaudcap64v.dll`, `libcurl.dll`, `setup.exe` (867.440 B). Não
  verificados (o carregador já foi encontrado; a direção da dependência
  é inversa — o Core importa `opencv_world4100.dll` e `libcurl.dll`, não
  o contrário): `opencv_world4100.dll` (×2), `libcrypto-3-x64.dll`,
  `libssl-3-x64.dll`, `NVI2/*.dll`, `MSVCRTExt.dll`, `d3dcompiler_47.dll`,
  `dxcompiler.dll`, `dxil.dll`, `ffmpeg.dll`, `libEGL.dll`,
  `libGLESv2.dll`, `vk_swiftshader.dll`, `NvMaxineVirtualCamera/x86/*`.

### 3.2 Pendências finas R35-2/3/4 + nota do JDK (R35-5) [EXE]

Fonte: `~/workspace/nvidia-broadcast/rodada35/R35-2_3_4_pendencias.md`
(464 linhas). Método: busca por bytes (qword/RVA32/reloc) nos 6 arquivos
(Core + MCP + Telemetry + 2× ThinClient + Electron); leitura direta do
`core_dis.txt` e do `objdump -d` por endereço; leitura de strings e
constantes por VA.

#### R35-2a — Quem chama o thunk `0x21b5d0` (entrada de `76d80`)

- **Item 98 — resolvido como NEGATIVO.** Nenhum chamador do thunk existe
  em nenhum dos 6 módulos extraídos, em nenhuma das formas procuradas.
  A hipótese da 34 (vtable COM num módulo não extraído ou construída em
  runtime) continua de pé — mas a forma **estática** dela está descartada:
  nenhuma tabela em nenhum módulo extraído guarda um endereço de thunk.
- Evidência: RVA32 `0x21b5d0` — 1 ocorrência no Core, no offset de arquivo
  `0x285497`, que **é o próprio registro xdata** (tag `0x2e` em `0x285496`
  + RVA32), último registro da 3ª corrida de registros EH de
  `__CxxFrameHandler4` (R34, P3); não é uma referência de código. qword
  `0x18021b5d0` — 0 ocorrências em todos os 6 arquivos. RVA32/qword de
  `0x21b5de` (o `jmp 0x76d80` dentro do thunk) — 0 ocorrências. `.reloc` —
  nenhuma entrada DIR64 apontando para a faixa `0x21b280`–`0x21b850` em
  nenhum dos 6 arquivos. Varredura de qwords na faixa do thunk — **0 em
  TODOS os seis arquivos**. Varredura de RVA32 na faixa: Core 74, MCP 0,
  Telemetry 42, ThinClient 1 cada, Electron 533 — classificados um por um:
  Core 19 na grade alinhada (`0x21b280 + 0x20·k`) são 18 registros xdata
  + 1 segundo registro EH (`0x21b600`, tag `0x36`, arquivo `0x295325`,
  `.rdata` VA `0x180296725`); Telemetry `0x21b2a0` (arquivo `0x5bc9bd` e
  `0x785e58`) é a própria tabela de RVAs de funções do Telemetry; Electron
  33 são coincidências de bytes de instrução (ex.: `e8 80 b2 21 00` =
  `call rel32 0x21b280`, alvo `0x11fb391`; `b8 21 00 00 00` =
  `mov eax, 0x21`); ThinClient `0x21b4e8` é `call rel32` x86-32.
- **Quem chama o thunk: DESCONHECIDO.** O que foi fechado é a busca
  estática nos módulos extraídos. Restam: vtable construída em runtime,
  vtable num módulo não extraído do instalador, ou chamador alcançável só
  pelo mecanismo EH. O que resolveria: o módulo do app que cria o objeto
  dono do `76d80` (não extraído), ou um trace em runtime (fora do escopo:
  inspeção sem executar). Pista nova da R35-1: cruzar as tabelas de
  ponteiros de função do `.node` com os RVAs do Core (R36).

#### R35-2b — Nome de `24290` (destrutor do objeto global em `.data 0x2b2f70`)

- **Item 99 — nome DESCONHECIDO; objeto descrito.** Não há vtable, RTTI
  ou string de nome de classe no binário para este objeto — o nome não pode
  ser provado a partir do DLL.
- Evidência: primeiros qwords em `.data 0x2b2f70` (arquivo `0x2b0d70`):
  **todos zero** (`+0x0` … `+0x78` = `0x0`) — objeto zero-inicializado na
  imagem, nenhum ponteiro de vtable, nenhum RTTI por perto. Construtor
  `0x1f0a0` (6.610 B) e base `0x20aa0` (431 B): **nenhuma escrita de
  vtable** em nenhum dos dois. O objeto **não é polimórfico** — por isso
  não há nome RTTI (`.?AV…`) a ele associado. Inventário RTTI do DLL (282
  nomes): há `NvMxnCltOutputBridge`, `NvMxnCltVideoVirtualDeviceOutputBridge`,
  `NvWorkerThread`, `NvAFXPipeline`, `NvAFXCapturePipeline`,
  `NvAFXRenderPipeline`, `NvMaxineNode`, `NvMaxineFrameGeneration`,
  `NvMaxineAIGS`, `NvMaxineBlur`, `NvMaxineGazeWarp`,
  `NvMaxineStudioRelighting`, `NvMaxineSuperResolution`, `NvDecoder`,
  `NvEncoder`, `AudioCapture(Windows)`, `AudioPlayback(Windows)`,
  `CameraSourceReader`, `LogStream@LogMessage@google`,
  `Logger@base@google` etc. — **nenhum nome óbvio de "sessão/core
  principal"** que case com este objeto.
- O que o objeto é: **tamanho ≥ 0x30a8 bytes** (o destrutor `24290`,
  2.225 B, libera `+0x30a0` via `1b2e84`, tamanho 0x38; o construtor
  inicializa membros até pelo menos `+0x2448`/`+0x2450`). Construtor
  `0x1f0a0`: chama `0x20aa0` em `this+8`; `0x20aa0` zero-inicializa
  `std::string`s e chama o helper `0x1b37a4` duas vezes (objeto+0x50 /
  +0x248, tamanho 0xa8, contagem 3 / 6). Strings/log no construtor:
  `"DisplayAdaptorNotiWindow"`, `"OPENCV_IO_ENABLE_OPENEXR=1"`,
  `"Error setting EXR env: "`, `"audio_no_effect"`, `".wav"`, `"_"`,
  `"global_config.bin"`, `"[CRMAIN] "`. Destrutor `24290`: libera mutex em
  `+0xf070`; arrays em `+0x3020`/`+0x3030`/`+0x3028`; subobjetos em
  `+0xfc10`/`+0xfc08`/`+0xfba8`/`+0xfb50`/`+0xfb28`/`+0xfa70`/`+0xfa58`/
  `+0xf9f0`/`+0xf9c8`/`+0xf968`/`+0xf918`/`+0xf900`/`+0xf8c0`/`+0xf880`/
  `+0xf7f8`/`+0xf7a8` (chamada virtual `*(%rax)` com edx=1 no membro
  `+0xf7a0` — um objeto COM-like possuído, não o próprio objeto)/
  `+0xf748`/`+0xf720`/`+0xf690`/`+0xf628`/`+0xf5d8`/`+0xf590`/`+0xf520`/
  `+0xf2c8`/`+0xf2b0`/`+0xf250`/`+0xf200`/`+0xf1b0`/`+0xf168`/`+0xf108`/
  `+0xf0c8`/`+0xf0c0`/`+0x3200`/`+0x3140`/`+0x30f8`/`+0x30a8`/`+0x3080`/
  `+0x3018`/`+0x2ff8`/`+0x2fd8`/`+0x2668` (`774e0` → cadeia `77742` →
  `115280`)/`+0x2638`/`+0x2450`/`+0xbc8`/`+0xb08`/`+0xa80`/`+0xa30`/
  `+0x9e0`/`+0x9b0`/`+0x958`/`+0x8d8`/`+0x8` (cauda `jmp 0x24f30`).
  Guards/atexit (padrão MSVC "magic static"): o mesmo guard `0x2c2bc8`,
  o mesmo objeto `0x2b2f70`, o mesmo construtor `0x1f0a0` e o mesmo stub
  atexit `0x2269d0` aparecem em 5 sítios: `0x2e57a` no acessor `0x2e520`;
  `0x31160` em `0x30e50`; `0x31529`, `0x3156e`, `0x315b7` em `0x31180`.
  O acessor `0x2e520` (124 B) tem **133 call sites** — é o singleton
  central do Core.
- **Interpretação (não provada):** singleton central do Core (sessão/
  engine principal), dono de pipelines, áudio, config global e notificação
  de display. O que resolveria o nome: símbolos (PDB) do DLL; ou o código
  do lado do app que chama o acessor `0x2e520` (133 sítios — o contexto de
  um chamador pode nomear o objeto).

#### R35-3 — SuperRes: QualityLevel upstream + controles do slot 6

- **Item 100 — controles do slot 6 enumerados; range upstream
  DESCONHECIDO.** Slot 6 `16f5e0` (5.317 B) tem exatamente **5 operações
  NvVFX** (nenhuma outra): `NvVFX_SetImage` `"SrcImage0"` (0x16fbbd);
  `NvVFX_SetImage` `"DstImage0"` (0x16fdbf); `NvVFX_SetU32`
  `"QualityLevel"` = nó+0x188 (0x170026); `NvVFX_SetF32` `"Strength"` =
  nó+0x18c (0x170278); `NvVFX_Run` (0x17045b). Chamadas auxiliares:
  `NvCVImage_Transfer` (`0x11d9d0`) em `0x16f924` (entrada → buffer
  nó+0x70); revalidação da força via `170ab0` em `0x1701fe` (antes do
  SetF32, escreve o valor validado de volta em nó+0x18c). **Não há**
  `SetString`, `SetCudaStream`, nem outro `SetU32`/`SetF32` no slot 6.
  **Conclusão: QualityLevel e Strength são os ÚNICOS controles de
  parâmetro do slot 6.**
- Slot 3 `170c30` (57 B): `mov 0x2a0(%rdx),%eax → mov %eax,0x188(%rcx)`
  (QualityLevel, **cópia crua, sem clamp**); `movss 0x2a4(%rdx),%xmm0 →
  call 170ab0 → movss %xmm0,0x18c(%rbx)` (Strength, via validador);
  `movb $0x1,0x1b0(%rbx)` (dirty=1). Slot 4 `16ee10` (26 B, getter
  espelho): `+0x188 → +0x2a0`, `+0x18c → +0x2a4`. **Nenhum chamador
  direto** de `170c30` (`call 0x180170c30`: 0; `lea 0x180170c30`: 0) — só
  via vtable (slot 3).
- Validador de Strength `170ab0` (0x170ab0–0x170c30) — RESOLVIDO: não-finito
  (NaN) → log id 0x17 (23) `"Invalid non-finite VSR strength; using
  default: "` + 0.5, retorna **0.5**; `< 0.0` → log id 0x1a (26)
  `"VSR strength below valid range; clamping to 0"`, retorna **0.0**;
  `> 1.0` → log id 0x1e (30) `"VSR strength above valid range; clamping
  to 1"`, retorna **1.0**; senão retorna o valor inalterado. Chamado do
  slot 3 (`0x170c4d`) e do slot 6 (`0x1701fe`). Ou seja: **Strength é
  clampada a [0, 1] com default 0.5 em NaN; QualityLevel não tem nenhuma
  validação no DLL.**
- Fábrica do nó SuperRes — **default de QualityLevel = 21 — RESOLVIDO:**
  fábrica em `0x13c129–0x13c1eb` (ramo da fábrica de efeitos, quando o
  nome == `"VideoSuperRes"`): `malloc 0x220`; vtable `0x180247a78`;
  **`movl $0x15,0x188(%rbx)` (`0x13c18e`) — QualityLevel default = 0x15
  = 21** (verificado independentemente pelo agente da rodada no
  `core_dis.txt`, linha 320561); **`movl $0x3f000000,0x18c(%rbx)`
  (`0x13c198`) — Strength default = 0.5f**; nó+0x190/0x1a0 = rdi;
  nó+0x1a8 = 0xf; nó+0x1b0 = 0 (dirty falso); nó+0x1e8 = 2; nó+0x1f0..0x21f
  zerados. Slot 0 `13b990` também grava a vtable `0x247a78` (segundo sítio
  de `lea 0x180247a78`: `0x13b99f` e `0x13c16b` — só esses dois no DLL) e
  chama o slot 5 `16edb0`. Slot 5 `16edb0` é **teardown**: trava nó+0x130,
  destrói o efeito em nó+0x180 via `0x11df80` se não-nulo, zera nó+0x180,
  destrava. Slot 1 `16e930` (create): cria o efeito NvVFX
  `"VideoSuperRes"` via `0x11dce0` em nó+0x180; **não inicializa
  +0x188/+0x18c** (ficam com o default da fábrica). Slot 2 `16ee30`
  (1.953 B): **nenhuma escrita em +0x188/+0x18c/+0x1b0** e nenhuma
  chamada SetU32 (confirmado, R34).
- Quem escreve `settings+0x2a0` (QualityLevel upstream) — **DESCONHECIDO:**
  nenhum escritor **provado**. Os escritores de `0x2a0(%reg)` encontrados
  são de outros structs/funções: `0x21373` (em `0x21060`), `0x3acc5` (em
  `0x39f20`, ProcessMediaFile), `0x5e0c8` (em `0x5dc80`), `0x60359` (em
  `0x5fdf0`), `0x60ba6` (em `0x60650`), `0x5f48a` (em `0x5f120`,
  constante **10**), `0x5fae2` (em `0x5f790`, constante **13**),
  `0x251ce`/`0x2521f` (em `0x251a0`). **Candidato NÃO PROVADO** — `0x5b170`
  (handler de SetObject, 7.644 B), em `0x5c32e–0x5c39b`: `memset(rbp+0x2b8,
  0, 0x1804)`; `movl $0x20, 0x2ac(%rbp)`; `mov $0x1,%ebx;
  mov %ebx,0x2a0(%rbp)` (**+0x2a0 = 1**); `mov 0x3050(%rsi),%eax →
  0x2a4(%rbp)`; `mov 0x3054(%rsi),%eax → 0x2a8(%rbp)`; `mov 0x3058(%rsi),
  %eax → 0x2b0(%rbp)`; `mov 0x305c(%rsi),%eax → 0x2b4(%rbp)`; depois
  `fec0(rcx=rsi+0xf0c0, rdx=rbp+0x2a0, r8=0x181c)` (cópia do bloco para o
  objeto de sessão). Os offsets coincidem com o layout do settings do
  slot 3 (+0x2a0 QualityLevel, +0x2a4 Strength), **mas** o contexto do
  ramo é recriação da imagem de saída temporária (log de erro `"Failed to
  recreate temporary output image"` em `0x18022f800`) e o vínculo com o
  settings do SuperRes **não foi estabelecido** — não dá para afirmar que
  este `+0x2a0` é o QualityLevel.
- **Range upstream: DESCONHECIDO.** Evidência que limita: default da
  fábrica = **21**; nenhuma validação/clamp no DLL (qualquer u32 passa do
  settings ao `SetU32`); o enum QualityLevel do SDK Maxine para VSR não
  está neste DLL. O que resolveria: o payload SetObject do lado do app
  (Electron / chamador de `NVMXNCLT_SetObject`), ou a documentação do SDK
  Maxine para `VideoSuperRes` / `"QualityLevel"`, ou um trace em runtime
  (fora do escopo).

#### R35-4 — R34-7: prefixo do log do contador 300

- **Item 101 — RESOLVIDO, com correção de enquadramento (C18). O contador
  total A NÃO é formatado: ele é guardado no registro de log mas nenhum
  código do DLL o lê ou o renderiza.**
- **CORREÇÃO C18 (ao enquadramento da R34-7):** a pergunta da Rodada 34
  ("como o total A é formatado via `18fcb0` / tabela `0x18022a7f8`") parte
  de uma premissa errada: **A não é formatado**. `0x18022a7f8` **não é uma
  tabela de formato para A**: é o argumento "file" compartilhado, passado
  como rdx por **todos** os sítios de chamada de `18fcb0` (9 verificados:
  `0x28795` id 0x1a3d, `0x2886d` id 0x1a44, `0x29535` id 0x1040,
  `0x32abe` id 0x158f, `0x3cc77` id 0x1b5b, `0x458e2` id 0x12c5,
  `0x729c8` id 0xdc, `0x109a70` id 0x4f8, `0x151579` id 0x13c — todos com
  o mesmo padrão rate-limiter `lock xadd` + `cmp $1`, pares de contadores
  diferentes). Em `191760` ele é tratado como "file": `0x196c90` faz
  `strrchr` por `'/'` e `'\\'` para o basename — e os bytes em `0x22a7f8`
  começam com `0x00` (primeiro qword = 0; seguem ponteiros de função e
  strings `"iostream"`, `" stream "`, `"error"`, `"bad loca"`, `"le name "`,
  `"false"`, `"true"`), ou seja o "file" é a **string vazia**. Ele também
  é guardado em registro+0x7658 e repassado ao escritor `0x1926e0`. Os
  fatos verificados da R34-7 (contadores, condição B==1, strings,
  endereços) não mudam.
- Evidência — A é guardado, nunca lido: `18fcb0` (81 B) guarda A em
  `[registro+0x75a8]` (`0x18fcf1`: `mov 0x60(%rsp),%rax;
  mov 0x8(%rbx),%rcx; mov %rax,0x75a8(%rcx)`). `191760` (2.060 B,
  construtor do registro de log): registro de 0x7668 B; stream em
  registro+0x7538 (buffer de 0x7530 = 30.000 bytes em registro+0x08); A
  em +0x75a8; nível em +0x7620; id em +0x7624; callback em +0x7628;
  string de file em +0x7650 (basename via `0x196c90`); ponteiro de tabela
  em +0x7658. Timestamp: `0x196c20` (tempo double) + `_localtime64_s` ou
  `_gmtime64_s` conforme flag `0x2d421c` (GLOG_log_utc_time, default 0 →
  hora local); parte fracionária = (tempo − segundos) × 1e6 (constante
  `0x180232068`). **Única escrita em registro+0x75a8 é `18fcb0`
  (`0x18fcf1`); único outro acesso é um zeramento em bloco de 16 bytes
  `movups %xmm0,0x75a8(%rbx)` em `0x841a8` dentro de `0x7fc60`
  (26.498 B).** Verificado por grep exaustivo de `0x75a8(` em
  `core_dis.txt` (2 ocorrências só). O escritor `0x1926e0` recebe (nível,
  tabela, facet, id, struct de tempo, ponteiro do stream, comprimento) —
  sem A. O callback `0x194110` lê +0x7620, +0x7624, +0x7638, +0x7640,
  +0x7650, +0x7658 — **nunca +0x75a8**.
- Evidência — o caminho vivo (sink registrado) e a linha exata: sink
  customizado `0xd150` (685 B) **É registrado no load do DLL**: o helper
  de init CRT `0x1b3630` (305 B) chama `0xa530` (243 B) com edx=edi e
  depois com edx=0; o ramo edx==1 de `0xa530` chama o init do logger
  `0xf4b0` (1.683 B), que chama `0x191f70` (rdx=`0xd150`, r8=0), gravando
  `0x2d4298`=`0xd150` (único chamador de `0x191f70` é `0xf502` dentro de
  `0xf4b0`). Logo o caminho vivo da linha R34-7 é o do sink: `191760`
  desvia em `0x191aff` (`0x2d4298 != 0` → `0x191d4e`), chama o sink com um
  array de argumentos (string do nível, file, &id, &tid, struct de tempo)
  e depois anexa `" "` (`0x180243d3c`). Sink `0xd150` constrói o prefixo
  (lê args[0]=string do nível, args[0x18]=&tid, args[0x20]=struct de
  tempo; **não usa file nem id**): `'W'` + setw(4)+ano + `"-"` +
  setw(2)+mês + `"-"` + setw(2)+dia + `" "` + setw(2)+hora + `":"` +
  setw(2)+minuto + `":"` + setw(2)+segundo + `"."` + setw(6)+microssegundos
  + `" "` + `"("` + setw(5)+tid (preenchido com espaço) + `") "` +
  setw(6)+nome do nível, escolhido pela 1ª letra da string do nível:
  'I'→`"[INFO]"`, 'W'→`"[WARN]"`, 'E'→`"[ERR]"`, senão `"[FATL]"`. Nível
  1 → `[WARN]`. Helpers de formatação identificados: `0x1ba138` =
  construtor do manipulador `std::setw`; `0x6470` (457 B) =
  `operator<<(ostream,int)`; `0xac40` (653 B) =
  `operator<<(ostream,char)`; `0x4610` (645 B) = append de string no
  stream; `0x196a80` = KERNEL32 `GetCurrentThreadId`; `0x196c90` (58 B) =
  basename via strrchr. Tabela de níveis em `0x18024e230`: ponteiros para
  `"INFO"`, `"WARNING"`, `"ERROR"`, `"FATAL"`; o 1º char é inserido →
  nível 1 = 'W'. Char de preenchimento '0' (0x30) antes dos campos de
  data/hora e ' ' (0x20) antes do thread id. Flags (estilo glog, via
  variável de ambiente; defaults em `0x2520`/`0x25d0`/`0x2580` via
  `getenv`): `0x2d4210` = GLOG_log_prefix (default 1 — prefixo inteiro
  pulado se 0); `0x2d421e` = GLOG_log_year_in_prefix (default 1 — ano
  pulado se 0); `0x2d421c` = GLOG_log_utc_time (default 0 → hora local).
  Sem diretório de delay-import (RVA 0).
- **Linha renderizada exata (defaults, sink registrado — caminho vivo
  esperado):**
  ```
  W2026-12-04 20:36:17.123456 ( 1234) [WARN] [OFEFCT] Frame-gen loading model on the FRAME path (expected at effect-enable)
  ```
  + `\n` (flush `190b30`/`190a80` anexa `\n` se o último char ainda não
  é `\n`; depois `190b30` chama o callback em registro+0x7628, i.e.
  `0x194110`, que chama o escritor `0x1926e0` (244 B), que despacha para
  os sinks registrados na lista em `0x1802c5330`, virtual +0x10). O thread
  id é preenchido com espaço até largura 5 (ex. tid 1234 → `" 1234"`).
  **Nem A, nem o id (316), nem o file aparecem na linha viva.** Formato
  fallback (sem sink registrado — `191760` constrói o próprio prefixo):
  ```
  W20261204 20:36:17.123456 1234:316] [OFEFCT] Frame-gen loading model on the FRAME path (expected at effect-enable)
  ```
  Ressalva: o caminho do sink é o esperado ao vivo, dada a cadeia de init
  (`0x1b3630` → `0xa530` edx==1 → `0xf4b0` → sink registrado); o dispatch
  de razão do DllMain (edi==1) não foi totalmente traçado, por isso o
  formato fallback também é dado.

#### R35-5 — Nota do JDK em `SETUP_GHIDRA.md` §5 — FEITA

Nova subseção **"Incidente na Rodada 34 — JDK sumiu no meio da tarefa"**
anexada em `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md`
§5, depois da subseção da nuance `13cc50`, sem reescrever conteúdo
existente: durante a Rodada 34 o JDK desapareceu no meio da tarefa
(`/usr/lib/jvm/` sumiu entre dois `exec`, reset do rootfs da célula); o
OpenJDK 25.0.5.1 foi reinstalado a partir dos `.deb` em cache e o Ghidra
retomou. Lição registrada: verificar `java -version` antes de cada rodada
com Ghidra e manter os `.deb` em cache.

### 3.3 GazeWarp — mapa de slots da vtable + FaceTrack / landmarks / pose (R35-6) [EXE]

Fonte: `~/workspace/nvidia-broadcast/rodada35/R35-3_gazewarp_facetrack.md`
(671 linhas). Ferramentas: Ghidra 12.2 headless (projeto R33, reutilizado
— sem re-análise), `objdump`/`core_dis.txt`, `pdata_r33.json`, `strings`,
python3. **38 descompilações** em 5 lotes (todas exit 0, heap 1024M; JDK
25 presente, nenhuma reinstalação). **Verificado independentemente pelo
agente da rodada:** leitura da vtable do GazeWarp com python `struct`
(file offset `0x2464c0`) — os 15 slots batem exatamente com a tabela
abaixo.

#### Item 102 — mapa completo da vtable do GazeWarp (15/15 slots) — RESOLVIDO

Leitura direta do DLL: seção `.rdata` (VA `0x229000`, file offset
`0x227c00`); vtable em RVA `0x2478c0` = file offset `0x2464c0`; 15 qwords.
Conferido byte a byte com `od -A x -t x8` e com os rótulos do
`core_dis.txt`. Nenhum slot fica por identificar: 6 já conhecidos das
rondas anteriores, 6 descompilados agora com Ghidra, 3 provados pelo
assembly (stubs de 3 bytes).

| Slot | Endereço | `.pdata` | Papel |
|---|---|---|---|
| 0 | `0x18013b790` | 180 B | Destrutor (scalar deleting destructor) — item 103 |
| 1 | `0x180166f00` | 804 B | Criar efeito se o handle for nulo (`NvAR_Create`) — item 104 |
| 2 | `0x1801672a0` | 6.066 B | Configurar (setup: ModelDir → CUDAStream → UseCudaGraph=0 → Landmarks 68 → EyeSizeSensitivity 3 → EnableLookAway → Load) — conhecido (R3/R33) |
| 3 | `0x18013cd00` | — | Setter `EyeSizeSensitivity` (clamp 2–6, padrão 3, sujo `+0x1ac`) — item 105 |
| 4 | `0x18013caa0` | — | Getter `EyeSizeSensitivity` (`+0x1a8 → reg+0x3c`) — item 105 |
| 5 | `0x180167230` | 101 B | Libertar handle do efeito (`+0x150` via `155000`, repõe `+0x160/+0x178`) — conhecido (R34 item 91) |
| 6 | `0x180168a60` | 5.536 B | Run por quadro (Src `+0x50`, Dst `+0x58`) — conhecido (R32/R33) |
| 7 | `0x18000fec0` | — | Stub: `xor %eax,%eax; ret` → devolve 0 |
| 8 | `0x18000fec0` | — | Stub: igual ao slot 7 |
| 9 | `0x180128680` | 20 B | `NvCVImage_Dealloc(nó+0x70)` — item 106 |
| 10 | `0x180031770` | — | `mov $0x1,%al; ret` → devolve **1** (só o GazeWarp) — confirmado (R34-f) |
| 11 | `0x18000fec0` | — | Stub: devolve 0 |
| 12 | `0x18000fec0` | — | Stub: devolve 0 |
| 13 | `0x18000ff20` | — | Stub: `ret` seco (devolve o `eax` do chamador) |
| 14 | `0x180129ce0` | — | Escreve um dword em `nó+0x14` — item 107 |

Notas de verificação: slot 10 re-confirmado — bytes em file offset
`0x30b70` (`.text`) = `b0 01 c3` (`mov $0x1,%al; ret`). O slot 10 do AIGS
(`0x180011030`) tem bytes `32 c0 c3` (`xor %al,%al; ret` → 0). A vtable
do AIGS (`0x180247408`) foi relida nesta parte e bate exatamente com a
R34-e (12 slots: `13b440, 158220, 158620, 13cc40, 13ca70, 158570, 159af0,
fec0, fec0, 159760, 11030, 13cb00`). **Slots partilhados entre nós:**
`9 = 128680`, `13 = ff20`, `14 = 129ce0` são os MESMOS endereços nas
vtables do GazeWarp, do Transfer (`0x1802477a0`) e do Upscale
(`0x180247640`); o slot 10 do Transfer/Upscale é `11030` (devolve 0), só
o GazeWarp usa `31770` (devolve 1). Os slots 7/8/11/12 apontam sempre
para o stub `fec0`. Conclusão: 9/13/14 são implementações da classe-base
(`NvMaxineNode`); 10 é o "nó sensível à resolução" (só o GazeWarp
responde 1 — decide a reinicialização após retarget, R34 §3.3.2). O
GazeWarp NÃO é o único a ter slots 3/4 próprios: Blur (`13cc50`/`13ca80`),
AIGS (`13cc40`/`13ca70`) e FaceTrack (`161990`/`160d00`) têm os seus. Os
slots 3/4 são o par setter/getter de cada efeito.

#### Item 103 — slot 0: destrutor `13b790` (180 B)

Ordem: vtable → slot 5 → membro `+0x160` → string do preset → base →
delete. `lea 0x1802478c0,%rax; mov %rax,(%rcx)` (repõe o ponteiro da
vtable); `call 0x180167230` (slot 5); `lea 0x160(%rbx),%rcx;
call 0x18013b180` — **CORREÇÃO C19: o descompilado do Ghidra escreve
`FUN_18013b180(param_1 + 0x2c)`, mas o assembly prova `nó+0x160`.**
O `13b180` liberta dois vectores. Preset: `mov 0x148(%rbx),%rdx;
cmp $0x10,%rdx` (capacidade < 16 = SSO, não liberta); depois size=0,
res=15, buf[0]=0. `call 0x18013b2d0` (base); `test $0x1,%dil; je …;
mov $0x1b0,%edx; call operator delete` — **o nó GazeWarp tem 0x1b0
bytes** (confirma a R9). Nada aqui toca em landmarks, pose ou no
caminho Run. Aviso geral (segundo caso do género, depois do C17 da R34):
os offsets inferidos pelo descompilador para chamadas com `lea` devem
ser conferidos no assembly.

#### Item 104 — slot 1: criar-efeito-se-nulo `166f00` + `154e10` = `NvAR_Create` lazy

O slot 1 é **idempotente** (cria uma só vez) e **não aloca o nó** — o nó
já existe (a fábrica `13bbc0` aloca 0x1b0 e inicializa-o). Assembly:
`lea 0x150(%rcx),%rdx; cmpq $0x0,(%rdx); je criar; xor %eax,%eax`
(handle já existe → return 0); `lea "GazeRedirection",%rcx;
call 0x180154e10` (`NvAR_Create("GazeRedirection", &handle)`); falha →
constrói `"Error creating Gaze Redirection effect"` e chama
`0x18013f3f0(status, 0, 0, mensagem)`; return status. O handle é guardado
em `+0x150` pelo próprio `154e10` (o slot 1 nunca escreve em `+0x150`
diretamente — verificado: nenhum `mov … 0x150(%rcx)` no corpo do slot 1).
**`154e10` (170 B) é o `NvAR_Create` lazy:** resolve `NvAR_Create` por
`GetProcAddress` no módulo `nvARPose` (via `1546d0`); se for nulo devolve
`-11` (`0xfffffff5`); senão faz tail-call a `NvAR_Create(nome, &handle)`.
Conclusão estrutural: **o objecto do efeito GazeWarp vive dentro do
`nvARPose.dll`; o Core só guarda o handle** (`+0x150`). O `Load`
(`NvAR_Load`) e o `Run` (`NvVFX_Run`) seguem o mesmo padrão lazy (R33 P5).

#### Item 105 — slots 3/4: setter/getter do `EyeSizeSensitivity`

Slot 3 `13cd00` (70 B, sem `.pdata`): lê o valor de `reg+0x3c`; se −1 →
3 (sentinela → padrão); se < 2 → 2; se > 6 → 6; escreve em `+0x1a8`;
marca `+0x1ac=1` (byte sujo → reload no próximo Run); **novo:** copia
também um byte de `reg+0x40` para `nó+0x1ad` (papel desse byte:
DESCONHECIDO — pode ser um segundo flag do par setter/getter; nada no
cliente o lê a não ser aqui) e zera `nó+0x10`. Confirma e completa o que
as rondas 9/10/26 já sabiam (clamp 2–6, padrão 3, `+0x1ac=1` dispara
reload). O assembly cru bate com o descompilado instrução a instrução.
Slot 4 `13caa0` (12 B): `*(param_2 + 0x3c) = *(param_1 + 0x1a8); return 0`
— o inverso do slot 3. Mesmo desenho dos getters do Blur (`13ca80`:
`+0x134 → reg+0x4`, 12 B) e do AIGS (`13ca70`: `+0x1d8 → reg+0x1`, 13 B)
da R33.

#### Item 106 — slot 9: `NvCVImage_Dealloc(nó+0x70)`; `11d6f0`/`11d440` identificados

Slot 9 `128680` (20 B): `FUN_18011d6f0(param_1 + 0x70); return 0` — o
slot 9 desaloca o buffer de imagem da classe-base em `nó+0x70`. É a mesma
função que o destrutor-base `13b2d0` chama para `+0x70` e `+0xb0`.
**CORREÇÃO C20 (R34 §3.3.1):** `11d6f0` **não** inicializa o buffer
temporário — é o **`NvCVImage_Dealloc`** (libertação;
`GetProcAddress(hModule,"NvCVImage_Dealloc")`). A inicialização é o
**`11d440` = `NvCVImage_Alloc`** (8 args). No grafo, a sequência é:
`11d440` (aloca) … `11d6f0` (liberta o anterior). O achado principal da
R34 (a cadeia-padrão do linker) não muda; só o nome/papel das duas
funções. Ajudantes descompilados nesta parte: `11c650` (108 B, getter lazy
do módulo NvCVImage, cache em `DAT_1802c4458`); `13b180` (169 B, liberta
dois vectores de uma struct de 0x30 bytes: os de `+0x160` e `+0x178` do nó
GazeWarp); `13b2d0` (219 B, destrutor da classe-base `NvMaxineNode`:
repõe `NvMaxineNode::vftable`, chama `13ca00`, `13af80(nó+0xf0)`,
`NvCVImage_Dealloc(nó+0xb0)`, `NvCVImage_Dealloc(nó+0x70)`, liberta
vectores em `+0x20` e `+0x38`); `13f3f0` (235 B, logger de erro:
`"[<tag>] | NvCV_Status=<código> (<NvCV_GetErrorStringFromCode>)"` via
`190050`); `139980` (169 B, construtor do sub-nó **FaceBoxDetection**,
`NvMaxineFaceDetect::vftable`, nome `"FaceBoxDetection"`;
`NvCVImage_Alloc` em `+0x138` e `+0x178`).

#### Item 107 — slot 14: escritor de `nó+0x14` (8 B); stubs partilhados

Slot 14 `129ce0` (8 B, sem `.pdata`): `*(param_1 + 0x14) = *param_2;
return 0`. Confirma a R33 ("slot 14 grava dword em `+0x14`"). O que é o
`+0x14` do nó (provavelmente um estado/flag genérico da classe-base)
continua DESCONHECIDO — nenhum outro sítio do cliente lê `+0x14` de um
nó GazeWarp de forma identificada. O FaceTrack tem o seu próprio slot 14
(`161920`), que faz muito mais do que isto (item 112).

#### A fábrica `13bbc0` — onde nascem os nós (2.412 B, descompilada)

Despacho por `strcmp` em 12 tipos, ordem fixa (confirma a R9). Os nomes
abaixo são os nomes RTTI do próprio binário, não invenção:

| Nome comparado | Tamanho | Classe (RTTI) | Construtor |
|---|---|---|---|
| `GreenScreen` | 0x1f0 | `NvMaxineAIGS` | inline (mutex `+0x130`, `NvCVImage_Alloc +0x198`) |
| `NvMaxine_FACE_TRACK` | **0x858** | `NvMaxineFaceTrack` | `139a30` (item 108) |
| `Upscale` (comparação de 8 bytes) | 0x288 | (ctor `13ae00`) | `13ae00` |
| `NvMaxine_NPP_RESIZE` | 0x178 | (ctor `13ada0`) | `13ada0` |
| `Transfer` | 0x2f0 | `NvMaxineTransfer` | inline; embute um Resize em `+0x178` |
| `NvMaxine_NPP_BLUR` | 0x480 | (ctor `1397b0`) | `1397b0` |
| `Denoising` | 0x220 | `NvMaxineDenoising` | inline (`+0x1c8 = 1.0f`, `[0x3f] = 3`) |
| `GazeRedirection` | **0x1b0** | `NvMaxineGazeWarp` | inline — ver item 115 |
| `NvMaxine_EFFECT_VIGNETTE` | 0x358 | `NvMaxineVignette` | inline (`+0x314 = 0.66f`, `+0x318 = 1.0f`) |
| `VideoSuperRes` | 0x220 | `NvMaxineSuperResolution` | inline (`+0x188 = 0x15`, `+0x18c = 0.5f`, `+0x1e8 = 2`) |
| `VideoFrameGeneration` | 0x2d8 | `NvMaxineFrameGeneration` | inline (`+0x1ac = 1`, `+0x1cc = 6`, `+0x1d0 = 1`) |
| `NvMaxine_EFFECT_STUDIO_RELIGHTING` | 0x358 | `NvMaxineStudioRelighting` | inline (`+0x264 = 1`) |

Ramo GazeWarp (inline, sem ctor separado) — confirmado no assembly
(`18013bfe9`–`18013c058`) e no descompilado: vtable `0x1802478c0`;
preset = `""` (SSO, `+0x130`/`+0x140`/`+0x148`); handle = 0 (`+0x150`);
**`movl $0x44,0x158(%rbx)` — Landmarks = 68** (item 115);
vectores/ponteiros a zero (`+0x160..0x188`); `EyeSizeSensitivity = 3`
(`+0x1a8`); dirty flags = 0 (`+0x1ac`).

#### Item 108 — vtable do FaceTrack `0x180247708` + nó 0x858 + construtor `139a30`

Encontrada pelo construtor: `lea 0x180247708,%rax; mov %rax,(%rdi)` a
`0x180139a77` (dentro de `139a30`). Leitura direta com python `struct`
(`.rdata`, file offset `0x246308`):

| Slot | Endereço | `.pdata` | Papel |
|---|---|---|---|
| 0 | `0x18013b680` | 263 B | Destrutor |
| 1 | `0x180160c50` | 92 B | Criar (fan-out: `+0x170` e `+0x4c8`) |
| 2 | `0x180160d30` | 242 B | Configurar (fan-out: `+0x170`, `+0x4c8`, `+0x350`) |
| 3 | `0x180161990` | 360 B | Setter: bucket de resolução + `Strength` |
| 4 | `0x180160d00` | — | Getter do slot 3 (21 B) |
| 5 | `0x180160cb0` | 68 B | Libertar (fan-out + `NvCVImage_Dealloc(+0x750)`) |
| 6 | `0x180160ed0` | 2.639 B | Run por quadro (detecção → centro → escala → upscale/resize) |
| 7 | `0x180160b40` | 266 B | Copiar bloco de resultados (saída) |
| 8 | `0x180160a20` | — | Copiar bloco de resultados (entrada) — 13 B, tail-call ao slot 7 |
| 9 | `0x180160e30` | 156 B | Reset do estado por quadro (próprio, não o `128680`) |
| 10 | `0x180011030` | — | Devolve 0 (o mesmo do AIGS) |
| 11 | `0x18000fec0` | — | Stub: devolve 0 |
| 12 | `0x18000fec0` | — | Stub: devolve 0 |
| 13 | `0x18000ff20` | — | Stub: `ret` seco |
| 14 | `0x180161920` | — | Escolher preset mais próximo (30/60) + escrever `+0x14` |

Diferenças para o GazeWarp: o FaceTrack implementa os slots 3, 4, 7, 8,
9 e 14 com funções próprias (o GazeWarp partilha 9/13/14 com a base e
tem 7/8 como stubs). Os slots 7/8 são o par de acesso ao bloco de
resultados do rastreio; o slot 14 não é o escritor simples de `+0x14` do
GazeWarp — é um selector de preset. Fonte:
`decompiled_r35_facetrack_slots.txt` (11/11 OK).
Construtor `139a30` (4.974 B): `FUN_180121610(nó,"NvMaxine_FACE_TRACK")`;
`*nó = NvMaxineFaceTrack::vftable`. Depois: **12 tabelas de resolução**
(5 grupos via `139050`/`139370` + 7 grupos via `139710`/`139670`), cada
uma com 20 dwords = 4 sub-entradas (índices 0–3) de (L, A, L', A'). Valores
observados (largura × altura): 320×180, 480×270, 640×360, 960×540,
720×405, 1280×720, 1024×768 (0x400×0x300), 1440×810, 1920×1080,
2560×1440, 2880×1620, 3840×2160 — e variantes com +2 px (642×360,
1281×720, 2562×1440, 1708×960…). A função `138d00` (836 B, chamada pelo
construtor a `0x18013abb8` e por `0x18013e93d`) compila estas tabelas numa
estrutura de consulta (o mapa por `(L,A,bucket)` que o Run usa).
**Sub-nós embutidos:** `139980(nó+0x170)` = FaceBoxDetection;
`13ada0(nó+0x350)` = Resize; `13ae00(nó+0x4c8)` = Upscale.
**Buffers:** `NvCVImage_Alloc(nó+0x750)`, `NvCVImage_Alloc(nó+0x790)`;
lista em `+0x138` (nós de 0x58 B); lista em `+0x7e8` (nós de 0x10 B — o
anel de amostras da suavização). **Constantes copiadas de `.rdata`:**
`+0x7d0..+0x7dc = (30, 25, 20, 30)` (de `0x1802476d0`),
`+0x7e0..+0x7e4 = (0.2f, 0.08f)` (de `0x1802476e0`); byte `+0x834 = 1`;
float `+0x850 = 1.0f`. São os valores por defeito do registo de preset
que o slot 14 pode trocar (item 112). O que o construtor NÃO faz: não
carrega nenhum DLL, não cria nenhum efeito NvAR, não define landmarks
nem pose. Tudo isso acontece nos slots / no `nvARPose.dll`.

#### Item 109 — slots 1, 2 e 5 do FaceTrack: fan-out para os 3 sub-nós

- **Slot 1 — `160c50` (92 B):** chama o slot 1 (`+8`) do sub-nó `+0x170`
  (FaceDetect) e depois do `+0x4c8` (Upscale); se algum falhar, regista
  via `13c630` e devolve o erro. (O Resize `+0x350` não é criado aqui.)
- **Slot 2 — `160d30` (242 B):** guarda `param_2` em `nó+0x18` e chama o
  slot 2 (`+0x10`, configurar) de `+0x170`, `+0x4c8` e `+0x350`, por esta
  ordem, cada um com uma cópia da configuração (`5a50`/`6280` gerem a
  cópia); falha → `13c630`. Ou seja, configurar o FaceTrack = configurar
  os 3 sub-nós.
- **Slot 5 — `160cb0` (68 B):** chama o slot 5 (`+0x28`, libertar) de
  `+0x170`, `+0x4c8` e `+0x350`, e `NvCVImage_Dealloc(nó+0x750)`.
- **Slot 0 — `13b680` (263 B):** destrutor — chama o slot 5, destrói a
  lista `+0x7e8` (`22530`), desaloca `+0x790`/`+0x750`, destrói o Upscale
  embutido (`+0x4c8`, via `15d2d0`), desaloca `+0x710`/`+0x690`/`+0x650`,
  destrói o mutex `+0x5f8`, destrutor-base `13b2d0`, destrói o Resize
  embutido (`+0x350`), `13b230(+0x170)`, `13af20(+0x130)`, destrutor-base,
  `free` se a apagar.

#### Item 110 — slots 3 e 4 do FaceTrack: bucket de resolução + Strength

**Slot 3 — `161990` (360 B).** Entrada `param_2`: float em `+4` (força)
e valor em `+8` (tamanho). Constantes lidas do binário: `100.0f`
(`0x180232078`), `0.01f` (`0x180232020`), limiares `1.42f` / `1.76f` /
`2.5f` (`0x180249a60`/`64`/`68`), `-1.0f` (`0x18023208c`), `0.5f`
(`0x18023e34c`), `1.0f`.

```c
v = *(param_2 + 8);  nó+0x84c = v;
f = (fminf(fmaxf(v, 0), 100.0f) + 100.0f) * 0.01f;   // f in [1.0, 2.0]
nó+0x850 = f;
bucket = (f < 1.42f) ? 0 : (f < 1.76f) ? 1 : (f < 2.5f) ? 2 : 3;
if (bucket != nó+0x848) { nó+0x848 = bucket; nó+0x700 = bucket; nó+0x4d8 = 0; }
s = *(param_2 + 4);  if (s == -1.0f) s = 0.5f;
s = fminf(fmaxf(s, 0), 1.0f);  nó+0x704 = s;
if (nó+0x648 != 0) 11e390(nó+0x648, "Strength", s);   // erro -> 13f3f0 + 13c630
```

Leituras: o **bucket (0–3)** é o índice que o Run usa para escolher a
escala de entrada do rastreador. **Nota:** com o clamp a 100, `f` nunca
passa de 2.0, por isso o bucket 3 (`f >= 2.5`) **não é alcançável por
este setter** — existe na tabela (o `160a30` trata-o: escala 1/3) mas só
seria atingível por outro caminho (ou nunca). Registado como curiosidade
verificada, não como erro. O **`Strength`** (0–1, padrão 0.5 no sentinela
−1) é passado por nome a um handle de efeito em `nó+0x648` via
`11e390(handle, "Strength", valor)`. Quem escreve `+0x648` (qual efeito
é esse) é DESCONHECIDO — nenhum sítio descompilado nesta parte o escreve;
é o próximo fio a puxar (R36). O `+0x850` é o factor de escala que o Run
usa (`L / +0x850`).
**Slot 4 — `160d00` (21 B):** getter inverso: `*(param_2+8) = nó+0x84c;
*(param_2+4) = nó+0x704; return 0;`.

#### Item 111 — slot 6 do FaceTrack: Run (detecção → centro → suavização → escala)

**Slot 6 — `160ed0` (2.639 B `.pdata`, 2.634 B Ghidra).** Ordem real por
quadro (o descompilado tem ~440 linhas; o essencial, sem o ruído das
strings):
1. **Guarda:** Src (`+0x50`) ou Dst (`+0x58`) nulos → regista `"Must set
   source and destination b[uffer]"`, tag `"[ERR] [NvMaxine_FACE_TRACK] "`,
   devolve `-15` (`0xfffffff1`) via `13f3f0`.
2. `nó+0x10 = 1` (primeira corrida); `nó+0x1c0 = Src`; `nó+0x1c8 = Dst`.
3. Corre o **FaceDetect** (`(+0x170)->slot 6`, offset `0x30`); falha →
   regista e devolve.
4. Lê a caixa com **`15f230(nó+0x170, &local)`** (35 B, sem `.pdata`):
   se o flag `+0x1d8` do FaceDetect estiver ligado, copia 4 floats de
   `*(+0x1d0)` e devolve 1 (são `x, y, w, h`); senão zera e devolve 0. O
   Run calcula o centro: `cx = x + w*0.5`, `cy = y + h*0.5` (com `0.5f`
   de `0x18023e34c`); sem rosto, usa o centro do quadro (`L*0.5`,
   `A*0.5`) se `+0x834` estiver ligado, senão a caixa anterior
   (`+0x838`/`+0x83c`).
5. **Escala do recorte** (só no caminho com rosto detectado ou com
   `+0x834` ligado; sem rosto e `+0x834=0`, o Run salta este passo e segue
   com a caixa anterior): `nó+0x840 = L / nó+0x850 + 0.5`;
   `nó+0x844 = A / nó+0x850 + 0.5`.
6. **`161b00` (1.105 B) — suavização temporal do centro:** calcula a
   distância normalizada do centro actual ao centro suavizado
   (`hypotf(|dx|/w, |dy|/h)`), guarda-a num anel de doubles (`+0x7e8`),
   tira média e desvio-padrão; se houver amostras suficientes (contagem
   `>= +0x7dc`) e (quadro `% +0x7d4 == 0` e distância `> +0x7e0 = 0.2f`)
   ou (desvio `>= +0x7e4 = 0.08f`), actualiza o centro suavizado com
   mistura exponencial `alfa = 1.0 / +0x7d8` (1/20 no preset 30, 1/40 no
   preset 60). Devolve o canto superior-esquerdo do recorte
   (`centro_suavizado − rect/2`). **Isto é suavização feita no Core, não
   no modelo** — e é o único "temporal" que o FaceTrack executa por si.
7. **Cache por `(L, A, bucket)`:** hashes FNV-1a (`0xcbf29ce484222325`,
   `0x100000001b3`) sobre as dimensões e o bucket (`+0x848`) consultam um
   mapa (`+0x138`/`+0x148`); em falta, **`160a30` (257 B)** calcula as
   dimensões de entrada por bucket — racionais com arredondamento para
   par quando indicado: bucket 0 → `3/4`, 1 → `2/3`, 2 → `1/2`, 3 → `1/3`,
   outro → `1/1` — e regista-as no mapa.
8. **Execução:** se as dimensões calculadas forem as correntes, corre o
   **Upscale** (`(+0x4c8)->slot 6`) directo (Src→Dst via `+0x518`/`+0x520`);
   senão aloca um temporário (`NvCVImage_Alloc` em `+0x750`), corre o
   Upscale sobre ele e faz `NvCVImage::copyFrom(Dst, temp, …, stream em
   +0x18)`. Se as dimensões de entrada diferirem, corre primeiro o
   **Resize** (`(+0x350)->slot 6`) e reavalia.
**O que o Run NÃO faz:** não corre nenhuma rede neuronal directamente,
não lê landmarks, não calcula pose. Ele orquestra detecção → centro →
escala → upscale/resize. A inferência (landmarks + pose) acontece dentro
do efeito NvAR que o FaceDetect alimenta.

#### Item 112 — slots 7, 8, 9 e 14 do FaceTrack: resultados, reset e preset

- **Slot 7 — `160b40` (266 B): copiar o bloco de resultados para fora.**
  Se `param_2`/`param_3` nulos → `-1`. Copia de `param_3` para `param_2`:
  qwords `+0x7d0`, `+0x7d8`, `+0x7e0`; a lista `+0x7e8` (via `160870`,
  432 B); qwords `+0x810`/`+0x818`/`+0x820`; dwords `+0x828`/`+0x82c`/
  `+0x830`. O `param_1` (nó) não é usado no corpo.
- **Slot 8 — `160a20` (13 B): copiar o bloco de resultados para dentro.**
  Bytes `48 8b 01 4c 8b c2 48 8b d1 48 ff 60 38`: `rax = *rcx; r8 = rdx;
  rdx = rcx; jmp *0x38(%rax)` — tail-call ao slot 7 do próprio objecto
  com `(este, este, arg)`. Ou seja: copia o bloco de `arg` para dentro
  deste nó. Par get/set do bloco de resultados (quem os chama — o executor
  `14d110` ou o Run do GazeWarp — fica por traçar na R36).
- **Slot 9 — `160e30` (156 B): reset por quadro.** `NvCVImage_Dealloc(+0x70)`;
  slot 9 (`+0x48`) de `+0x170`, `+0x4c8`, `+0x350`;
  `NvCVImage_Dealloc(+0x750/+0x790)`; limpa a lista `+0x7e8` (`10c8c0`);
  `+0x834 = 1`; zera `+0x810..+0x840` (centro suavizado, dimensões do
  recorte, contador).
- **Slot 14 — `161920` (112 B): escolher o preset mais próximo.** Entrada:
  um float (`*param_2`) → `nó+0x14`. Percorre a tabela em `0x180249a30`
  (2 entradas × 6 dwords) e escolhe a de menor `|entrada[0] − input|`
  (inicial `FLT_MAX` em `0x180249a6c`; `fabs` via máscara `0x7fffffff` em
  `0x18023d9e0`); copia o registo (6 dwords) para `nó+0x7d0..+0x7e8`:
  entrada 0: `(30, 25, 20, 30, 0.2f, 0.08f)` — os valores por defeito do
  construtor; entrada 1: `(60, 50, 40, 60, 0.2f, 0.08f)`. Campos (usos
  observados no `161b00` e no Run): `+0x7d0` = chave de comparação (30/60);
  `+0x7d4` = módulo de quadros (25/50); `+0x7d8` = divisor do alfa (20/40);
  `+0x7dc` = janela do anel (30/60); `+0x7e0` = limiar de distância (0.2);
  `+0x7e4` = limiar de desvio (0.08). O que o float de entrada representa
  (tamanho do rosto? escala?) é DESCONHECIDO — nenhum chamador do slot 14
  foi identificado nesta parte.

#### Item 113 — quem carrega o `nvARPose.dll`: `154740` + `1546d0` + `11a650`

**`154740` (1.729 B `.pdata`, 1.724 B Ghidra) — o carregador.** Lógica:
1. `130a30()` + `4cbc0()` dão um caminho de base; se for vazio: lê a
   variável de ambiente **`NV_AR_SDK_PATH`**; se for exactamente
   `"USE_APP_PATH"` (13 chars), salta o `SetDllDirectory` (carrega da
   pasta da aplicação); senão, lê `%ProgramFiles%`, forma
   `"%s\\NVIDIA Corporation\\NVIDIA AR SDK\\"` e chama
   `SetDllDirectoryW`. Falha → regista `"Setting the dll directory for
   nvAR has failed with the message "` + `GetLastError`; sucesso →
   `"Setting the dll directory for nvAR succeeded"`. Se o caminho de base
   existir, converte-o para wide (`mbstowcs_s`) e faz `SetDllDirectoryW`
   na mesma.
2. Guarda o directório em `DAT_1802c4a00` (global, `.data`);
   `PathAppendW(dir, L"\\nvARPose.dll")`.
3. `11a650(caminho, 0, 1)` — carrega; se for 0, regista `"An error occured
   while loading nvARPose dll: "` + `GetLastError` + `" Path = "` +
   caminho.
4. Regista `"nvAR LL done"`; devolve o `HMODULE`.
**`1546d0` (108 B) — getter lazy thread-safe** (padrão
`_Init_thread_header/footer`, flag `0x1802c4c10`, cache `0x1802c4c08`):
chama `154740` uma só vez e guarda o `HMODULE`. **Um único chamador
directo** (`154740` só é chamado a `0x180154718`, dentro de `1546d0`); o
`1546d0` tem **10 sítios de chamada** (`0x154e9e`, `0x154f38`, `0x154fd8`,
`0x155078`, `0x155118`, `0x1551d1`, `0x155268`, `0x155333`, `0x1553f5`,
`0x1554c5`) — todos na família de wrappers NvAR/NvVFX (`154e10` e
seguintes). Ou seja: o Core **não liga o `nvARPose.dll` estaticamente**;
cada wrapper resolve o seu entry point por `GetProcAddress` depois do
primeiro acesso.
**`11a650` — LoadLibrary verificado.** O `.pdata` divide-o em 4 entradas
(`11a650` 145 B, `11a6e1` 63 B, `11a720` 139 B, `11a7ab` 56 B — partes
"quentes/frias" da mesma função lógica). Comportamento, do assembly:
valida caminho absoluto (`\`, `/` ou `X:\`); `GetFileAttributesW` —
directório ou inexistente → `SetLastError(0x7e = 126,
ERROR_MOD_NOT_FOUND)`; `CreateFileW(caminho, GENERIC_READ,
FILE_SHARE_READ, NULL, OPEN_EXISTING, …)` — falha → `SetLastError(0x20)`;
se o 3.º argumento for != 0 (o `154740` passa 1): **verificação de
assinatura** via `11a920` (37 B); falha → `SetLastError(0x80092009)`;
`LoadLibraryExW(caminho, NULL, flags & ~0x1708)` (import em
`0x1802292c0`; com flags=0 é um `LoadLibraryW` normal); fecha o handle
do ficheiro; repõe o `LastError` anterior; devolve o `HMODULE` ou NULL.
Isto é relevante para o Tonny: o carregador verifica a assinatura digital
do DLL antes de o carregar — mais uma peça que não se deve contornar (não
se contorna nada aqui; só se documenta).

#### Item 114 — `Temporal` = 1 só no Upscale (slot 2, `15f260`); nunca no GazeWarp — P-O5 resolvido

A string `NvAR_Parameter_Config_Temporal` (`0x180249910`) tem **um único
xref** em todo o DLL: `0x18015f94c` (`lea`), dentro da função `15f260`
(3.108 B `.pdata`) — que é o **slot 2 do nó Upscale** (vtable
`0x180247640`, slot 2 = `15f260`, verificado por leitura directa da
vtable). O sítio: `mov $0x1,%r8d; lea 0x180249910,%rdx
("NvAR_Parameter_Config_Temporal"); mov 0x130(%rbx),%rcx (handle do
Upscale); call 0x180155670 (NvVFX_SetU32)`. Ou seja: **`Temporal = 1` é
definido pelo Upscale, não pelo GazeWarp.** O slot 2 do GazeWarp
(`1672a0`) nunca referencia `Temporal` (zero xrefs a partir dele). O
GazeWarp corre com o valor por defeito do SDK. A suavização temporal que
o FaceTrack faz por si é a do `161b00` (item 111) — caixa/centro, não
landmarks.

#### Item 115 — landmarks fixos em 68 (fábrica escreve `0x44` em `+0x158`)

**O `Landmarks_Size` é 68 desde a construção**; o slot 2 só o repassa
(`mov 0x158(%r14),%r8d` a `0x180167c42`, antes do `lea Landmarks_Size` a
`0x180167c49` + `call SetU32` a `0x180167c57`). O valor 126 nunca é
escrito em `+0x158` por nenhum código do cliente — verificado por
pesquisa de todas as escritas nesse campo (só a fábrica) e pelo facto de
a string `NvAR_Parameter_Config_Landmarks_Size` (`0x180249f90`) ter **um
único xref** (`0x180167c49`, dentro do slot 2). A mensagem de erro gémea
`"Error setting number of landmark points"` (`0x180249fb8`) também só é
referenciada no slot 2 (`0x180167c84`).

#### Item 116 — normalização pela pose NÃO está no Core (#4 estreitado, não resolvido)

Factos negativos verificados (pesquisa `strings -a -n 5` + xrefs):
`quaternion` (ASCII + UTF-16) — **0 ocorrências** no DLL;
`LandmarksConfidence` — **0 ocorrências** (só nas docs — confirma a R33);
`DetectClosure`, `Blink`, `Occlu`, `BatchSize` — **0 ocorrências**
(re-confirmado; igual à R33); parâmetros de saída
`NvAR_Parameter_Output_*` — só 5: `BoundingBoxes`, `GazeDirection`,
`OutputGazeVector`, `OutputHeadTranslation`, `Image` — **nenhum de
rotação/orientação**; parâmetros de configuração
`NvAR_Parameter_Config_*` — só 7: `ModelDir`, `CUDAStream`,
`UseCudaGraph`, `Landmarks_Size`, `EyeSizeSensitivity`, `EnableLookAway`,
`Temporal`; constantes de matriz de normalização — nenhuma encontrada.
Factos positivos: o cliente lê do efeito GazeWarp: `OutputGazeVector`
(2 floats), **`OutputHeadTranslation` (3 floats)**, `OutputGazeDirection`
(3 floats) — lidos no slot 2 (R3). A translação da cabeça é o único dado
de pose que o Core alguma vez recebe; **nenhuma rotação/quaternion entra
no Core**. Os landmarks (68 pontos) são produzidos **dentro do
`nvARPose.dll`**: o FaceDetect (`+0x170`) alimenta o efeito NvAR; o
`NvAR_Create`/`NvAR_Load`/`NvVFX_Run` correm dentro do DLL carregado por
`154740` (item 113). O Core só vê: a caixa do rosto (4 floats, via
`15f230`), o centro suavizado, a escala e a força. O bloco de resultados
do FaceTrack (slots 7/8: `+0x7d0..+0x834`) contém contadores, limiares,
centro suavizado e uma lista de nós de 0x10 bytes — **não contém nenhum
array de 68×2 floats**. Não há sítio no Core onde um array de landmarks
seja guardado ou lido.
**Conclusão: a normalização pela pose NÃO existe no Core.** Não há matriz,
ponto de referência nem quaternion no cliente. Tem de acontecer dentro do
efeito/modelo (dentro do `nvARPose.dll` ou do pacote OTA
`nvbcast_ar_gw_v0_8`). O desconhecido #4 fica estreitado a "vive no
modelo/efeito, não no cliente" — continua parcial, porque o *como* segue
por saber. Resolveria: ver o modelo correr (só com RTX — fora do âmbito)
ou documentação da NVIDIA (não existe). Para o nosso programa CPU isto
não muda nada: a receita pública Sugano/Zhang (`M = S·R`, referência =
ponto médio do olho) continua a ser o substituto (E3).

#### Item 117 — separação `774e0`/`77742`/`779d5` feita e verificada

O `.pdata` lista três funções separadas: `774e0` = 610 B, `77742` = 659 B,
`779d5` = 56 B — que somam 1.325 endereços (o corpo fundido do Ghidra
tinha 1.324 B, `0x774e0`–`0x77a0c`; a diferença de 1 é o byte de padding
`int3` a `0x77a0c`). A R34 §3.3.3 documentou a fusão (sem `ret` nas
fronteiras; `774e0` cai em `77742`, que cai no epílogo partilhado a
`0x779d5`, `ret` a `0x77a06`) e deixou-a por separar.
**Tentativa 1 — FALHOU** (`split_774e0_77742.txt`): o script
`SplitFuncsR35.java` removeu a função fundida e tentou `createFunction()`
com corpo nulo (computação por fluxo) para as três entradas, por ordem
inversa — as três falharam com `"Function body must contain the
entrypoint"`. A remoção **persistiu** (o headless fez `Save succeeded`):
o projecto ficou sem nenhuma função naquele intervalo. **Isto foi um
incidente, não perda de dados** — o código continua lá; só a definição
de função é que sumiu.
**Tentativa 2 — FUNCIONOU** (`split_774e0_77742_b.txt`, script
`SplitFuncsR35b.java`): `createFunction()` com **corpos explícitos**
tirados do `.pdata` (`AddressSet(start, start+size-1)`), nas três
entradas. Resultado: `CREATED 1800774e0 -> FUN_1800774e0 size=610`,
`CREATED 180077742 -> FUN_180077742 size=659`, `CREATED 1800779d5 ->
FUN_1800779d5 size=56`. **Verificação independente** (probe
`ProbeFuncsR34`, `probe_split_verify.txt`): três funções separadas no
projecto, tamanhos exactos do `.pdata`. Lição: para funções sem `ret` na
fronteira (fall-through), o `createFunction()` por fluxo falha sempre;
usar corpos explícitos do `.pdata`.
Conteúdo das três funções (descompiladas na tentativa 2): **`774e0`
(610 B):** destrutor de membros — liberta vectores em `+0x890` (4
sub-vectores via `76db0` em `+0x28/+0x30/+0x38/+0x40`) e `+0x878`, e
outros membros; cai em `77742`. **`77742` (659 B):** destrutor com
contagem de referências — liberta membros refcounted em `+0x7d8`,
`+0x330`, `+0x338` (via `115280` ×2, a `0x7781a`/`0x7792c`, como a R34),
destrói mutexes em `+0x700/+0x6a8/+0x540/+0x4e8`, chama `22260(+0x368)`,
`24e10(+0x770)`, `76f30` nos buffers `+0x758`/`+0x750`; cai em `779d5`.
(O Ghidra mostra `unaff_RBX` — o `this` vem por fall-through do `774e0`,
não por chamada; é esperado e não é erro.) **`779d5` (56 B):** ajudante
partilhado de release por contagem: `lock xadd [rbx+8], edi; se
(antigo==1) { vtable[0](rbx); lock xadd [rbx+0xc], edi; se (antigo==1)
vtable[1](rbx); }` — chama o destrutor (slot 0) e depois o deleter
(slot 1) quando as contagens chegam a 1. `edi` é o delta (normalmente −1,
posto por `mov $0xffffffff,%edi` a `0x180077747`).

#### Item 118 — `faceTracking` é uma definição do utilizador (`2e5a0`)

A string `"faceTracking"` (`0x18022bc60`) tem dois xrefs no
`core_dis.txt`: `0x18002f909` (`lea`, dentro de `2e5a0`, 5.360 B Ghidra /
5.367 B `.pdata`) — descompilado nesta parte (`decompiled_r35_b4.txt`):
o `2e5a0` lê uma struct de definições (`param_1`, flags em
`+0x2f8d`/`+0x2f8e`…) e constrói a lista de efeitos activos com os seus
parâmetros — `"CamEyecontact"`, `"strength"`, `"faceTracking"` (lido via
`4f0f0(config, "faceTracking", -1, 0x20)` e guardado via `26bb0`/`25a20`),
`"CamVignette"`, `"CamDenoise"`, `"CamAutoframe"`, `"CamRelighting"`,
`"CamBkgremoval"`/`"CamBkgreplace"`, `"CamSuperres"` + `"qualityLevel"`,
`"CamFrameGen"` + `"multiplier"`/`"model"`, `"MicEchocan"`,
`"MicStudiovoice"`, `"SpkrDenoise"`/`"SpkrEchocan"`, `"outputWidth"`/
`"outputHeight"`. Ou seja: **`faceTracking` é um toggle das definições
do Broadcast** (ao lado de `CamEyecontact`) que decide se o FaceTrack
corre. Chamadores do `2e5a0`: 10 sítios (`0x3ebb1`, `0x41508`, `0x439a8`,
`0x5d7a3`, `0x5dd9a`, `0x5e7db`, `0x5f233`, `0x5f8a3`, `0x5ff02`,
`0x60767`) — funções de carregar/aplicar definições. `0x18003a865`
(`movsd … # 0x18022bc60`, dentro de `39f20`, 11.236 B) — carrega os 8
bytes da string como constante double (comparação por blocos de 8 bytes,
não uso da string como texto). Não descompilado aqui; fica como pendência
menor (o `39f20` é grande e o uso é tangencial).

#### Item 119 — vtable `0x1802477a0` é do Transfer (não do FaceTrack)

A vtable em `0x1802477a0` foi primeiro hipotetizada como sendo a do
FaceTrack (os seus slots 2/5/6 estão na faixa `0x161xxx`–`0x162xxx`).
**Está errado — e o descompilado prova-o:** o slot 0 (`13ba50`, 134 B)
começa com `*param_1 = NvMaxineTransfer::vftable;` e destrói o Resize
embutido em `+0x178`. É a vtable do **Transfer** (nó 0x2f0, fábrica §3).
Os seus slots 2/5/6 (`161f80` 375 B / `161f60` 23 B / `162100` 1.097 B)
são o configurar/libertar/Run do Transfer: o slot 2 delega ao Resize
embutido (`(+0x178)->slot 2`); o slot 5 chama
`NvCVImage_Dealloc(+0x138)`; o slot 6 copia Src→Dst directo (`11d9d0`,
escala 1.0f) se as dimensões forem iguais, senão corre o Resize embutido
(`(+0x178)->slot 6`) — erro `"Error copying source to destination"`.
Registado aqui para não se repetir o erro: **a vtable do FaceTrack é
`0x180247708` (item 108), não `0x1802477a0`**.

#### Incidentes da Parte C (não são correções de conteúdo)

- **I1.** Na corrida B3, o endereço do `2e5a0` foi passado ao Ghidra como
  `18012e5a0` (dígito extra — o mesmo tipo de erro da R34 §3.3.8). O bloco
  do `2e5a0` em `decompiled_r35_helpers.txt` diz `NO FUNCTION AT
  18012e5a0` e **não é evidência**. O endereço correcto (`18002e5a0`) foi
  descompilado na corrida B4 (`decompiled_r35_b4.txt`, 5/5 OK).
  Verificado depois com probe: a função existe (`FUN_18002e5a0`, 5.360 B
  Ghidra / 5.367 B `.pdata`).
- **I2.** A tentativa 1 da separação removeu a função fundida `774e0` e
  falhou a recriar as três (item 117). Recuperado na tentativa 2 com
  corpos explícitos; estado final verificado por probe independente.
- **I3.** JDK presente desde o início — nenhuma reinstalação (ao contrário
  da R34).

#### O que continua por saber na Parte C (DESCONHECIDO)

- **D1.** O papel do byte `nó+0x1ad` do GazeWarp (copiado de `reg+0x40`
  pelo slot 3). Resolveria: encontrar quem lê `+0x1ad` ou quem escreve
  `reg+0x40` (o chamador do slot 3, no executor).
- **D2.** Quem escreve o handle em `FaceTrack+0x648` (o alvo do
  `"Strength"` no slot 3). Resolveria: pesquisa de escritas em `+0x648`
  nas funções do FaceTrack/FaceDetect, ou o descompilado do Run do
  FaceDetect (`(+0x170)->slot 6`).
- **D3.** O que o float de entrada do slot 14 do FaceTrack representa (a
  chave 30/60). Resolveria: encontrar os chamadores do slot 14 (vtable
  offset `0x70`) — provavelmente o executor ou o `2e5a0`-vizinho.
- **D4.** Quem chama os slots 7/8 do FaceTrack (o par get/set do bloco de
  resultados) e com que cadência. Resolveria: pesquisa de chamadas
  indirectas aos offsets `0x38`/`0x40` da vtable `0x180247708` a partir
  do executor `14d110` e do Run do GazeWarp.
- **D5.** O conteúdo exacto do `39f20` (11.236 B; o `movsd` com os bytes
  de `"faceTracking"` a `0x18003a865`) e do `11c6c0` (1.017 B; o carregador
  do módulo NvCVImage). Não descompilados por falta de tempo; o `39f20`
  é grande e tangencial, o `11c6c0` é o gémeo do `154740` para o NvCVImage.
- **D6 (mantido).** A matemática exacta da normalização pela pose (#4
  dos 8), os pesos (#2) e a arquitectura exacta da rede (#3): vivem no
  modelo/efeito, não no cliente — fora do alcance desta inspecção.
- **D7.** O significado dos 4 sub-registos de cada tabela de resolução do
  construtor do FaceTrack (4 pares `(L,A)` por grupo — p.ex.
  entrada/saída/modelo/recorte?). Resolveria: o descompilado do `138d00`
  (836 B, o compilador das tabelas) e do `160a30`-vizinho; parcialmente
  coberto (item 111) mas sem os nomes dos campos.

### 3.10 Bônus — achados laterais (fora dos olhos)

- **B1 — O filtro de câmera virtual fala com o Core por memória
  compartilhada.** `NvVirtualCameraFilter_x64.dll` (563.312 B) tem a classe
  `NvMxnCltShmConsumer` (`Init`, `Update num apps DLL loaded`, `Update num
  apps streaming active`, `Failed to update num apps DLL loaded`). É o
  segundo elo Core↔mundo exterior depois do `.node`. (Item 97.)
- **B2 — O `.node` também carrega `avatar_profile.dll`** (string logo após
  `NvBroadcastCore.dll`, singleton+0x20), com logs `Loading avatar profile
  ind: ` / `size: ` / `width: ` / `height: ` / `channels: `. Perfis de
  avatar são carregados pelo mesmo mecanismo de LoadLibrary. (Item 97.)
- **B3 — Assinatura.** `Module loading backend_comm module is not signed.`
  — o `.node` verifica assinatura do módulo que o carrega. O carregador do
  `nvARPose.dll` também verifica a assinatura digital do DLL antes de o
  carregar (`11a920`, item 113) — mais uma peça que não se deve contornar.
- **B4 — O Core é carregado numa thread em segundo plano** (`std::thread`,
  loader `0x4e6f0` como proc da thread) — o
  `MaxineCoreLoadAndInitializeCheck` não trava a UI do Electron durante o
  load/init. (Item 93.)
- **B5 — O instalador inclui um `skills/`** (`NvMaxineClient/skills/
  nvidia-broadcast/`, com `BENCHMARK.md`, `config/skillspector-baseline.yaml`,
  `evals/evals.json`, `references/connection.md`, `references/effects.md`,
  `scripts/launch_broadcast.ps1`) — material de skill do próprio Broadcast,
  fora do escopo desta parte.
- **B6 — As duas cópias de `MaxineThinClientExt.dll` diferem** (md5
  `9a8e71d4ebbef305ca6b957d5c93883b` em `NvMaxineClient/` vs
  `47c3b3a1f8f5b81337fab0fad7217243` em `NvMaxineModels/`) — builds
  distintos, não cópias.
- **B7 — `skills/` do produto e telemetria/OTA já registrados na 33** —
  nada de novo aqui; a lista de módulos não verificados da R35-1 (§3.1)
  fica como ponto de retorno se uma rodada futura quiser fechar a lista
  (`strings` + `objdump -p` em cada arquivo).

## 4. DESCONHECIDOS após a rodada 35

**Contagem INALTERADA: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8),
0 desconhecidos.** Nenhum dos 8 se resolve nesta rodada. O #4 fica
estreitado ("não está no Core; vive no `nvARPose.dll`/modelo", item 116),
mas o *como* continua por saber — não é uma resolução. Nada nesta parte
resolve os pesos (#2), a arquitectura exacta (#3), o limiar interno de
oclusão (#6) ou os ms no Xeon (#8).

### Itens resolvidos nesta rodada (92–119)

| Item | Assunto |
|---|---|
| 92 | O carregador do Core é `NvBroadcastBackendComm.node` (cadeia JS → `.node` → Core) |
| 93 | Loader `0x4e6f0` + thread em segundo plano + HMODULE em singleton+0x18 + validador `0x4e0b0` (−10) |
| 94 | 7 wrappers `NVMXNCLT_*` resolvidos por `GetProcAddress` + RVAs; `GetUint32`/`SetString`/`SetUint64` não estão no `.node` |
| 95 | Initialize com struct `{1, 1000, 1000}` + máquina de estados (casos 0–13) + logs |
| 96 | Lado JS: `main.js` `require(backend_node_path)`, 115 usos de `backend_comm`, zero `NvBroadcastCore` no asar |
| 97 | Bônus do carregador: câmera virtual por memória compartilhada + `avatar_profile.dll` |
| 98 | Chamador do thunk `0x21b5d0`: resolvido como NEGATIVO — nenhum nos 6 módulos; busca estática fechada |
| 99 | Nome de `24290`: DESCONHECIDO; objeto descrito (≥0x30a8 B, não polimórfico, magic-static, acessor `0x2e520` com 133 call sites) |
| 100 | SuperRes slot 6: só QualityLevel + Strength; validador Strength [0,1] NaN→0.5; default da fábrica QualityLevel=21, Strength=0.5; range upstream DESCONHECIDO |
| 101 | R34-7: prefixo do log resolvido (linha exata, caminho vivo + fallback) — com C18 |
| 102 | Mapa completo da vtable do GazeWarp (15/15 slots) |
| 103 | Slot 0: destrutor `13b790` (ordem vtable → slot 5 → `+0x160` → preset → base → delete) |
| 104 | Slot 1: criar-efeito-se-nulo `166f00` + `154e10` = `NvAR_Create` lazy |
| 105 | Slots 3/4: setter/getter `EyeSizeSensitivity` (clamp 2–6, padrão 3, sujo `+0x1ac`, byte `+0x1ad`) |
| 106 | Slot 9: `NvCVImage_Dealloc(nó+0x70)`; `11d6f0`/`11d440` identificados |
| 107 | Slot 14: escritor de `nó+0x14` (8 B); stubs partilhados `fec0`/`ff20`; slot 10 devolve 1 |
| 108 | Vtable do FaceTrack `0x180247708` + nó 0x858 + construtor `139a30` (12 tabelas de resolução, 3 sub-nós) |
| 109 | Slots 1/2/5 do FaceTrack: fan-out para FaceDetect/Resize/Upscale |
| 110 | Slots 3/4 do FaceTrack: bucket 0–3 + `Strength` (constantes 100/0.01/1.42/1.76/2.5) |
| 111 | Slot 6 do FaceTrack: Run (detecção → centro → suavização `161b00` → cache por bucket → upscale/resize) |
| 112 | Slots 7/8/9/14 do FaceTrack: bloco de resultados, reset, preset 30/60 |
| 113 | Carregador do `nvARPose.dll`: `154740` + `1546d0` + `11a650` (SetDllDirectory, `NV_AR_SDK_PATH`, verificação de assinatura) |
| 114 | `Temporal` = 1 só no Upscale (slot 2, `15f260`); nunca no GazeWarp — P-O5 resolvido |
| 115 | Landmarks fixos em 68 (fábrica escreve `0x44` em `+0x158`; sem caminho para 126) |
| 116 | Normalização pela pose NÃO está no Core (0 `quaternion`, sem saída de rotação) — #4 estreitado |
| 117 | Separação `774e0`/`77742`/`779d5` feita e verificada (610/659/56 B) |
| 118 | `faceTracking` é uma definição do utilizador (`2e5a0`); `11d440` = `NvCVImage_Alloc` |
| 119 | Vtable `0x1802477a0` é do Transfer (não do FaceTrack); padrão de slots partilhados 9/13/14 |

### Correções a rodadas anteriores (C18–C20)

- **C18 (à R34-7, enquadramento):** o contador A é guardado em
  registro+0x75a8 mas nunca formatado/renderizado por nenhum código do
  DLL; `0x18022a7f8` não é tabela de formato para A (é o argumento "file",
  string vazia após basename). Os fatos verificados da R34-7 (contadores,
  condição B==1, strings, endereços) não mudam. Aplicada também nos
  trechos antigos dos mestres (§7.36/§10.53/§4.36, item 81).
- **C19 (Ghidra, não erro de ronda):** no descompilado do destrutor
  `13b790`, o Ghidra escreve `FUN_18013b180(param_1 + 0x2c)`; o assembly
  prova `lea 0x160(%rbx),%rcx` — é `nó+0x160`. (Aviso geral: os offsets
  inferidos pelo descompilador para chamadas com `lea` devem ser
  conferidos no assembly; segundo caso do género, depois do C17 da R34.)
- **C20 (à R34 §3.3.1):** `11d6f0` **não** inicializa o buffer temporário
  — é o **`NvCVImage_Dealloc`** (libertação). A inicialização é o
  **`11d440` = `NvCVImage_Alloc`** (8 args). No grafo, a sequência é:
  `11d440` (aloca) … `11d6f0` (liberta o anterior). O achado principal da
  R34 (a cadeia-padrão do linker) não muda; só o nome/papel das duas
  funções.

## 5. O que falta para a rodada 36

1. **R36-1 — quem escreve `FaceTrack+0x648` e quem chama os slots 7/8/14
   do FaceTrack (D2–D4 da Parte C).** Alvos: descompilar o Run do
   FaceDetect (`(+0x170)->slot 6`, endereço por determinar a partir da
   vtable `NvMaxineFaceDetect`), pesquisar escritas em `+0x648` e chamadas
   indirectas aos offsets `0x38`/`0x40`/`0x70` da vtable `0x180247708`.
2. **R36-2 — descompilar `138d00` (o compilador das tabelas de resolução)
   e `11c6c0` (carregador do módulo NvCVImage) — D5/D7.** E o `39f20`
   (11.236 B) só se justificar — é grande e o uso de `"faceTracking"` lá
   dentro é uma comparação por blocos; baixa prioridade.
3. **R36-3 — confirmar o papel do byte `+0x1ad` do GazeWarp (D1).**
   Pesquisar quem lê `+0x1ad` e quem escreve `reg+0x40` no chamador do
   slot 3.
4. **R36-4 — fechar o carregador:** isolar o setter do prefixo de caminho
   (singleton+0x8 do `.node`) e confirmar o caminho final do Core
   (`...\nv\NvBroadcastCore.dll`?); dissecar os wrappers `0x5e370` e
   `0x4f4b0` até o `call *%rax` e a máquina de estados `0x57110` (casos
   0–13) — o mapa JS→Core; cruzar as tabelas de ponteiros de função do
   `.node` (`.rdata`, arquivo 0x128da8–0x128e18 e outras) com os RVAs do
   Core — pode fechar o chamador do thunk `0x21b5d0` (item 98); repetir o
   teste `strings` + `objdump -p` nos DLLs não verificados (§3.1) se a
   rodada quiser fechar a lista — em especial para
   `NVMXNCLT_GetUint32`/`SetString`/`SetUint64`.
5. **R36-5 — SuperRes upstream:** o payload SetObject do lado do app
   (Electron / chamador de `NVMXNCLT_SetObject`) para o range de
   `"QualityLevel"` (item 100); o candidato não provado em `0x5b170`
   (+0x2a0 = 1) precisa de vínculo com o settings do SuperRes.
6. **R36-6 — GazeWarp vtable: os slots 3/4 do Blur e do AIGS já são
   conhecidos; falta o slot 2 do FaceDetect e o Run do FaceDetect** — o
   último elo do caminho detecção → landmarks antes do efeito NvAR.
7. **Regra absoluta (Silvio, 2026-12-04 ~20:51):** ao fim de CADA rodada,
   avisar o Silvio IMEDIATAMENTE, na hora, com o que foi resolvido e a
   contagem dos 8 DESCONHECIDOS — além do aviso ao Tonny. A rodada só
   está completa quando os dois foram avisados. (Registrada no PLANO §12
   nesta rodada; vale a partir da 35.)

## 6. Arquivos e evidências

| Ficheiro | Conteúdo |
|---|---|
| `inspecao-broadcast/INSPECAO_BROADCAST_RODADA35.md` | Este relatório |
| `inspecao-broadcast/INDICE_ITENS_RESOLVIDOS.md` | Índice actualizado (itens 92–119, C18–C20; próximos a partir de 120 e C21) |
| `~/workspace/nvidia-broadcast/rodada35/R35-1_loader.md` | Parte A — quem carrega o Core (25.275 bytes) |
| `~/workspace/nvidia-broadcast/rodada35/R35-2_3_4_pendencias.md` | Parte B — pendências finas R35-2/3/4 + nota JDK (464 linhas) |
| `~/workspace/nvidia-broadcast/rodada35/R35-3_gazewarp_facetrack.md` | Parte C — GazeWarp/FaceTrack (671 linhas) |
| `~/workspace/nvidia-broadcast/rodada35/main.js` | `build/electron/main.js` extraído do asar (191.173 B; o `require` e os 115 usos de `backend_comm`) |
| `~/workspace/nvidia-broadcast/rodada35/asar_files.txt` | Lista dos 17.860 arquivos do asar (caminho, tamanho, offset) |
| `~/workspace/nvidia-broadcast/rodada35/node_slices.txt` | Fatias da desmontagem do `.node`: init `0x4d760`, helper `0x4d2f0`, loader `0x4e6f0`, wrappers SetObject/GetUint64/Initialize, spawn da thread |
| `~/workspace/nvidia-broadcast/rodada35/modules/` | `.node` (1.391.104 B), `app.asar` (109.414.492 B), `psl.dll`, `NvVirtualCameraFilter_x64.dll`, `NvBroadcastInstallerOTAUtility.exe`, `setup.exe`, `nvrtxaudcap64v.dll`, `libcurl.dll` |
| `~/workspace/nvidia-broadcast/rodada35/ghidra/` | `decompiled_r35_gazewarp.txt` (6 slots), `decompiled_r35_facetrack.txt` (fábrica, carregador, ctor FaceTrack, slots do Transfer), `decompiled_r35_facetrack_slots.txt` (11 slots), `decompiled_r35_helpers.txt`, `decompiled_r35_b4.txt`, `split_774e0_77742_b.txt` (+ tentativa 1 falhada), `SplitFuncsR35.java` / `SplitFuncsR35b.java`, probes, 9 logs `analyze_r35c*.log` |
| `~/workspace/nvidia-broadcast/rodada33/core_dis.txt` | Desmontagem de referência (577.528 linhas) |
| `~/workspace/nvidia-broadcast/rodada33/pdata_r33.json` | 5.362 funções |
| `~/workspace/nvidia-broadcast/rodada34/modules/` | 5 módulos extraídos do instalador (34) |
| `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md` | Setup do Ghidra — nota do JDK da 34 em §5 (R35-5) |
| `/tmp/r35_node_dis.txt` | Desmontagem completa do `.node` (282.736 linhas, 15.408.555 B; temporário — regenerável com `objdump -d NvBroadcastBackendComm.node`) |

## 7. O que muda nos mestres (aplicado nesta rodada)

- Novas seções **§7.37 / §10.54 / §4.37** (ver abaixo, nas duas cópias).
- Correções **C18–C20** aplicadas também nos trechos antigos
  (§7.36/§10.53/§4.36: C18 no item 81; resolução do "quem carrega o
  Core" apontada nos trechos que diziam DESCONHECIDO).
- Itens v0.4 novos: **90–93** em PLANO §7.3 e **113–116** em MAPA §5.
- Regra absoluta de aviso ao Silvio (2026-12-04 ~20:51) registrada no
  PLANO §12, nas duas cópias.
- Verificação md5 dos 4 pares ao fim da rodada (ver §3.0).
