# Inspeção do NVIDIA Broadcast — Rodada 34

**Data:** 2026-12-04 (início 20:05 -03)
**Status: CONCLUÍDA — 2026-12-04** — documentada em tempo real, edição por edição. (Cabeçalho corrigido na Rodada 41, housekeeping A6: o conteúdo e os mestres já a tratavam como concluída; só o rótulo estava errado.)
**Objetivo da rodada:** continuar de onde a rodada 33 parou, sem refazer o
que já foi feito. Ângulos (§5 da rodada 33, nesta ordem): (1) housekeeping
— aplicar a 33 aos mestres, nas duas cópias, com md5 verificado; (2) a
fonte do VA `0x1802867d5` da tabela de thunks (P3, R34-1); (3) os nomes
dos ajudantes de 1º nível `76d80`/`77742` e o ponto de entrada deles
(R34-2); (4) o nome exato do `45ef0` (R34-3); (5) os valores de "Mode"
do frame-gen e do SuperRes (R34-4); (6) as importações extras do stub
`11e170` (R34-5); (7) os outros nomes NvVFX/NvCVImage (R34-6); (8) o
contador com teto de 300 em `151410` (R34-7); (9) a varredura de
re-checagem das suposições antigas, pedaço por pedaço, contra a evidência
nova (ordem do operador: corrigir o que estiver errado, no trecho antigo
também); (10) continuar a extração — novas funções do GazeWarp/frame-gen
via Ghidra.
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
2026-12-04 05:40). Regra mestre: loop de 100 rodadas — esta é a 34ª.
**NOTA DESTA RODADA:** executada por três agentes de pesquisa em paralelo
(R34-1/R34-2, R34-4–R34-7, Ghidra + re-checagem) mais o housekeeping dos
mestres feito pelo agente da rodada. Nada instalado, nada rodado, nada
baixado por OTA, nada extraído além dos módulos do instalador já listados
abaixo (só para análise estrutural, como a 33 fez com o Core DLL).

## 0. Verificação de abertura — os mestres estão íntegros (e sincronizados)

**Conferência no início da rodada:** `BROADCAST_ANALISE.md` tinha 7.673
linhas, `MAPEAMENTO_COMPLETO.md` 3.974, `PLANO_MESTRE.md` 2.936,
`PIPELINE_BROADCAST.md` 562 — os 4 pares md5-idênticos nas duas pastas
(correção de sincronização da 33, `CORRECAO_SINCRONIZACAO_MESTRES.md`).
**Housekeeping desta rodada (§3.0):** a 33 foi aplicada aos mestres
(§10.52/§4.35/§7.35, correções C4–C10 nos trechos antigos, itens v0.4
82–86 no PLANO e 105–109 no MAPA, passo "ligar os buffers" no PIPELINE)
e o índice de itens resolvidos foi criado
(`INDICE_ITENS_RESOLVIDOS.md`). Após o housekeeping, os 4 pares
continuam md5-idênticos (ver §3.0).

## 0.1 Verificação do instalador e dos módulos extraídos [EXE]

**Instalador:** `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`
— 198.199.864 bytes, SHA256
`c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`
(igual ao registrado; não re-baixado).
**Módulos extraídos nesta rodada (só para análise estrutural, `7z x`
seletivo — nenhum peso de modelo, nada instalado, nada rodado):**
`~/workspace/nvidia-broadcast/rodada34/modules/` —
`NvMaxineClient/nv/NvBroadcastMCP.exe` (809 KB, SHA256
`e71e6c7677f58b1b4f5d4550fe21dd25e2ed4d5c616a019b6238b9c3a1fa5857`),
`NvMaxineClient/nv/NvTelemetry64.dll` (7,8 MB, SHA256
`bd03f1416a8836cf227ee246c9812f116e2996061b1a06fe1f67f9665cf2792a`),
`NvMaxineClient/MaxineThinClientExt.dll` e
`NvMaxineModels/MaxineThinClientExt.dll` (1,2 MB cada),
`NvMaxineClient/ui/NVIDIA Broadcast.exe` (202 MB, app Electron).
**Core reutilizado da 33:** `rodada33/core/NvMaxineClient/nv/
NvBroadcastCore.dll` (3.209.328 bytes, SHA256
`f0963aecbd452f79c7787cc7ddee09e473cc9a6b4f432d9c1ce0cb9d0020908f`),
com `rodada33/core_dis.txt` (577.528 linhas) e `pdata_r33.json`
(5.362 funções) — reutilizados, não reconstruídos.

## 1. Ferramentas testadas — funcionou / não funcionou / por quê

| Ferramenta | Resultado | Detalhe |
|---|---|---|
| `objdump` + `strings` + Python 3.12 | FUNCIONOU | Reutilizado o `core_dis.txt` da 33 (577.528 linhas) e o `pdata_r33.json` (5.362 funções); buscas por RVA32/relocações/strings nos módulos extraídos nesta rodada. |
| Ghidra 12.2 + JDK 25 | FUNCIONOU | Projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33` (Core já analisado na 33); descompilações novas desta rodada em `rodada34/ghidra/` (ver §3.3). Comandos de repetição em `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md` §6. |
| Craft Anything CLI v0.6.1 | NÃO USADO PARA INSPEÇÃO PROFUNDA | Em modo Clean Room (padrão) ele recusa `core-target-open`/`core-archive-show` ("This looks inside the original, which Clean room never does" — verificado na 33). A inspeção desta rodada é feita com `objdump`/`strings`/Python/Ghidra, como na 33. `--deep` não foi usado (decisão do Tonny). |
| `7z` 23.01 | FUNCIONOU | Extração seletiva dos 5 módulos acima, só nomes/tamanhos + análise estrutural. |

## 2. Metodologia desta rodada

1. Housekeeping primeiro (§3.0): aplicar a 33 aos mestres, nas duas cópias, com md5 verificado — antes de qualquer achado novo, para a 34 não herdar a divergência da 31/32.
2. Três frentes de pesquisa em paralelo (agentes separados, arquivos separados em `rodada34/`): (a) P3 + pontos de entrada; (b) pendências finas R34-4–R34-7; (c) Ghidra + re-checagem das suposições antigas.
3. Registrar cada achado neste arquivo imediatamente (tempo real).
4. Quando o assembly contradiz uma rodada anterior, a correção vai para §4 (C11 em diante) E para o trecho antigo nos mestres — como a 32 fez com C1–C3 e a 33 com C4–C10.
5. Internet só como complemento; o executável decide.
6. Tudo que aparecer no caminho e não for dos olhos vai para §3.10 (Bônus), com evidência e ponto de retorno — nada é descartado.

## 3. Achados novos (com evidência)

### 3.0 Housekeeping — a Rodada 33 aplicada aos mestres [DOC] — CONCLUÍDO

**O que foi feito (ordem do operador: corrigir o que estava errado, com
verificação):** script `/tmp/r34/apply_masters.py` (idempotente, com
assert de âncora única por edição e verificação md5 antes e depois).
**Antes:** `PLANO_MESTRE.md` 2.936 linhas, `BROADCAST_ANALISE.md`
7.673, `MAPEAMENTO_COMPLETO.md` 3.974, `PIPELINE_BROADCAST.md` 562 —
pares md5-idênticos. **Depois:** PLANO 2.960, ANALISE 7.708, MAPA
3.995, PIPELINE 594 — pares md5-idênticos (PLANO
`9a3c1cb24bcaea6eb97c8399e1cc1c7d`, ANALISE
`fa69f54220502a58cdbc1f70d5321ede`, MAPA
`67b6b13f45ac8f4516dfe35f7f8fce78`, PIPELINE
`14a354da2c042a67d7103263073cbd58`).
**Conteúdo aplicado:** §7.35 / §10.52 / §4.35 (itens 59–75, correções
C4–C10, P3 não confirmado, bônus R33-B1–B12, v0.4 V0.4-1–V0.4-5, correção
de sincronização); itens v0.4 82–86 no PLANO §7.3 e 105–109 no MAPA §5;
nota "ligar os buffers" no PIPELINE §1 (antes do "rodar o efeito") + nota
do "Mode" booleanizado; correções C4/C5/C9/C10 aplicadas NOS trechos
antigos (§7.34/§10.51/§4.34: tamanho da `45ef0`, ponto 0x24a67, escrita
do `+0x50` pelo executor, raio no sentinela); entrada no histórico da
ANALISE §12.
**Índice de itens resolvidos (novo arquivo):**
`inspecao-broadcast/INDICE_ITENS_RESOLVIDOS.md` — com um achado
honesto: **as rodadas 1–31 nunca numeraram os seus itens, e não existe
lista escrita dos itens 1–48 em lugar nenhum**; a 32 começou em 49 sem
documentar a base da contagem. O índice NÃO inventa a numeração 1–48:
lista as rodadas 1–32 por rodada (com a fonte exata) e transcreve os
itens 49–75 numerados das rodadas 32–33, mais as correções C1–C10.
Da 34 em diante, cada item ganha o número na hora (76+).

### 3.1 Pendências finas R34-4 a R34-7 [EXE] — RESOLVIDAS (itens 76–81)

Fonte: `~/workspace/nvidia-broadcast/rodada34/R34-4_5_6_7_fine_pendings.md`
(38 KB, agente paralelo, `objdump`/`strings`/Python, reutilizando
`rodada33/core_dis.txt`). Verificações próprias desta rodada: vtable do
Relighting em `0x1802479d0` relida no DLL ([`13b8a0`, `16a470`, `16ac60`,
`16e570`, `00fec0`] — slot 1 = `16a470`, slot 2 = `16ac60`, slot 5 =
`16e570`); vtable do SuperRes em `0x180247a78` relida ([`13b990`,
`16e930`, `16ee30`, `170c30`, `16ee10`, `16edb0`, `16f5e0`] — slot 1 =
`16e930`, slot 2 = `16ee30`); `SetDllDirectoryW`/`GetLastError`
confirmados como importações KERNEL32 (`objdump -p`).

#### R34-4 — os valores de "Mode" do frame-gen e do (falso) SuperRes — itens 76–78

**Frame-gen (item 76):** na função `14e590` (6.472 B), o call site
`0x14f590` do stub `11e750` passa um mapa de 3 vias do campo `+0x1ac`
do nó: `0→0, 2→2, qualquer outro→1`. Ou seja, os modos **0, 1 e 2**
chegam ao NvVFX; o modo 3 nunca chega. Os outros cinco sites de
`11e750` em `14e590` NÃO são "Mode": `InputWidth` (cru, `+0x1c4`),
`InputHeight` (cru, `+0x1c8`), `FrameMultiplier` (cru, `+0x1a8`),
`ShotChange` (constante **0**, em `14fee0:0x1504aa`) e `FrameIndex`
(cru, `+0x1b0`, em `151a70:0x151e0e`). O campo `+0x1ac` é limitado a
0–2 a montante (setter `1517c0:0x151820` e Run `151410:0x1515bf`,
`>2→1`).

**CORREÇÃO C11 à Rodada 33 (item 77):** a função `16ac60` (5.695 B)
**NÃO é o SuperRes — é o slot 2 do Studio Relighting.** Prova: o slot
1 do mesmo objeto é o `16a470`, que cria DOIS efeitos — `CreateEffect
("Relighting"` (string `0x18024a328`, handle em `+0x180`, em
0x16a4c1–0x16a4cf) e `CreateEffect("GreenScreen"` (`0x180244b80`,
handle em `+0x188`, em 0x16a80b–0x16a819); as strings de erro de
`16ac60` são todas de relighting/AIGS (`"Error Setting perf mode"`,
`"Error Setting VFX Mode"`, `"Error setting CUDA graph for aigs
relight:"`, `"Error Setting Model Dir for AIGS"`); a vtable do objeto
é a do Relighting (`0x1802479d0`, RTTI
`.?AVNvMaxineStudioRelighting@@`). **O verdadeiro SuperRes** tem
vtable própria (`0x180247a78`, slot 1 `16e930` cria `"VideoSuperRes"`,
**slot 2 = `16ee30`** (1.953 B), slot 3 `170c30`, slot 6 `16f5e0`) —
e o slot 2 `16ee30` **não faz nenhuma chamada a `SetU32`**: o
SuperRes **não tem "Mode"**. O controle de qualidade dele é
`"QualityLevel"` no slot 6 (`16f5e0:0x170026`), com o valor cru de
`+0x188`, copiado cru de `settings+0x2a0` pelo setter `170c30` (sem
clamp visível no DLL — a faixa a montante é DESCONHECIDA, precisa do
escritor de settings do lado do app).

**Relighting (item 78):** os 3 sites de `11e750` em `16ac60`: `0x16b1ef`
passa o `+0x264` cru no handle do Relighting, mas esse campo só é
escrito como booleano (`setne` no método-irmão `16e570:0x16e825`,
`(settings+1 != 0)`) — só **0/1** chegam; `0x16bcb7` passa a
**constante 2** no handle do GreenScreen interno — **o Mode 2 É
alcançável, só aqui**; `0x16be8e` é `CudaGraph` = 0, não "Mode".
**Conclusão geral do "Mode": o Mode 3 é inalcançável em qualquer lugar
do DLL** (AIGS: só 0/1; frame-gen: 0/1/2; Relighting: 0/1 no próprio
handle e 2 no GreenScreen interno; SuperRes: não tem Mode).

#### R34-5 — as duas importações extras do stub `11e170` (Load) — item 79

Resolvidas pelo diretório de importações/IAT: `*0x180229280` =
**KERNEL32 `SetDllDirectoryW`**, chamado em `0x11e1b8` com o buffer
global de diretório `0x1802c4030` (preenchido em runtime pelo loader
`11cb30`, que carrega o `NVVideoEffects.dll`, via cópia de 260 wchar
em `0x11cda5`) — ele aponta a busca de DLLs para o diretório do Maxine
antes do tail-jump para o `NvVFX_Load`. `*0x1802291a8` = **KERNEL32
`GetLastError`**, chamado em `0x11e1c2` **só se o `SetDllDirectoryW`
retornar 0 — e o seu valor de retorno é descartado**; o Load prossegue
de qualquer jeito, sem log nem desvio. Só o stub do Load tem esse
caminho extra. Bônus: o lado NvCVImage tem um loader gêmeo
`11c6c0`/`11c650` para o `NVCVImage.dll` (buffer `0x1802c4250`).

#### R34-6 — os outros nomes NvVFX/NvCVImage — item 80

**A tabela completa de 20 nomes está fechada: todos os 20 se resolvem
por um stub lazy próprio** (exatamente um `lea` de cada string de nome
no DLL inteiro; nenhum é importação direta — o IAT não contém nenhum
`NvVFX_*`/`NvCVImage_*`). Stubs novos encontrados: `NvCVImage_Create
11d600` (9 call sites), `Destroy 11d780` (19), `Transfer 11d9d0` (22),
`Composite 11d530` (1, de `16c6e0`), `TransferRect 11daa0` (1, de
`1153c0`), `NvVFX_DestroyEffect 11df80` (9), `GetU32 11e010` (2),
`CudaStreamCreate 11dd90` (4), `CudaStreamDestroy 11de30` (3),
`SetStateObjectHandleArray 11e5d0` (2), `NvCV_GetErrorStringFromCode
11db90` (8; tem uma tabela local de fallback em `11d0b0` se não
resolver). Os slots de ponteiro correm contíguos
`0x1802c44b8–0x1802c4608` (guarda = slot+8); os stubs NvVFX resolvem
via loader `11cac0` (`NVVideoEffects.dll`), os NvCVImage via `11c650`
(`NVCVImage.dll`). Os 9 stubs da 33 + os 2 da 32 foram re-verificados
com as listas completas de chamadores. **Bônus: existem mais 5 stubs
lazy fora da tabela de 20 nomes** — `NvCVImage_Alloc 11d440` (20
sites), `Realloc 11d8e0` (6), `Dealloc 11d6f0` (20), `InitView 11d810`
(5), `NvVFX_GetVersion 11e0d0` (1) — a família completa de stubs lazy
é de **27**.

#### R34-7 — o contador com teto de 300 em `151410` — item 81

Ele conta **as entradas no ramo de re-inicialização** (handle NULL,
multiplicador/modo mudado, flag de não-pronto, ou descritor de quadro
mudado) — **não todos os quadros**. Dois globais em `.data`
(zero-inicializados, por processo, partilhados por todas as instâncias
do frame-gen; só o `151410` os toca): `A` em `0x1802c49f4` (`lock
incl`, cresce sem limite, nunca é zerado) e `B` em `0x1802c49f8`
(`lock xadd +1`, menos 300 quando `>300`, ou seja, cicla 1–300). O log
(`"[OFEFCT] " + "Frame-gen loading model on the FRAME path (expected
at effect-enable)"`, `0x180248d90`) dispara **só quando B == 1 — uma
vez a cada 300 re-inicializações**. No teto nada para, zera ou
descarta: B volta para 1 e o ciclo recomeça; A continua crescendo.
Ressalva: o prefixo exato renderizado no log (como o total A é
formatado via `18fcb0`/tabela `0x18022a7f8`) não foi totalmente
decodificado — fica como pendente fino.

### 3.2 P3 — a tabela de thunks é um endereço espúrio, e os pontos de entrada do P2 [EXE] — RESOLVIDOS (itens 82–85)

Fonte: `~/workspace/nvidia-broadcast/rodada34/R34-1_P3_R34-2_entrypoints.md`
(146 linhas, agente paralelo, `objdump`/`strings`/Python nos 6 módulos).
Verificações próprias desta rodada: aritmética de VA↔arquivo conferida
byte a byte (abaixo); `je 0x180077742` em 0x776f3; `jmp 0x180076d80` em
0x21b5de; `lea → 0x180033a40` em 0x3c7de; referências a `0x2b2f70` e
`0x2269d0` (atexit do `24290`); thunks em `0x21b280` e `0x21b850`.

#### R34-1 — P3: o VA `0x1802867d5` é um erro de leitura — item 82, P3 FECHADO

**O endereço da Rodada 32 está errado por exatamente 0x200.** Aritmética
verificada nesta rodada (`.rdata` VA `0x229000`, rawptr `0x227c00`):
o início verdadeiro da primeira sequência de registros é o arquivo
`0x2851d5`, que mapeia para o VA **`0x1802865d5`** — não `0x1802867d5`.
O VA da 32 mapeia para o arquivo `0x2853d5` (byte `0x67`), que cai no
vão entre as sequências (não é limite de registro nenhum). A própria
32 já era internamente inconsistente: a sua faixa de arquivo (710
bytes) e a sua faixa de VA (198 bytes) não batem.

**Os registros existem — mas não são uma tabela de 48.** Lidos
byte a byte nesta rodada: são **45 registros em 3 sequências** (não
48 numa tabela só): 15 registros com RVAs `0x21b280`–`0x21b440`
(arquivo 0x2851d5), 11 com `0x21b480`–`0x21b5d0` (arquivo 0x285455) e
19 com `0x21b610`–`0x21b850` (arquivo 0x285261) — sempre passo 0x20,
sempre primeiro byte `0x2e` + RVA32. O `0x21b4a0` é o 37º registro na
ordem do arquivo (15 + 19 + o 3º da terceira sequência), o que fecha
com o "índice 36" da 32. Os thunks correspondentes existem no `.text`
(`0x21b280` e `0x21b850` confirmados no `core_dis.txt`).

**Mas não é uma tabela chamável:** as sequências vivem dentro do fluxo
`xdata` do `.rdata` — 102 unwind infos vivem em RVA `0x286000`–
`0x287000`, e os registros da segunda sequência aparecem verbatim
dentro dos dados de handler `__CxxFrameHandler4` da função `0x76f30`
(dados de handler começando em `0x28663e`). Os handlers são
`__CxxFrameHandler4` (importado de `VCRUNTIME140_1.dll`, 237 funções)
e o interno `0x1b3288` (241). O Load Config confirma que não é tabela
CFG (`GuardCFFunctionTable` = 0 — ver C8, já registrado na 33).
**Nada referencia o início da tabela em lugar nenhum:** zero
RVA32/qword/relocação/referência de código ao VA corrigido
`0x1802865d5` ou ao VA da 32 `0x1802867d5` no Core, e zero nos outros
5 módulos. Só o `NvTelemetry64.dll` partilha a base `0x180000000` do
Core — e mesmo lá o endereço cairia num endereço de `.text` sem tabela
e sem referências. Os poucos acertos de bytes no Telemetry/Electron
foram examinados e explicados como bytes de instrução sobrepostos.
**CORREÇÃO C12 à Rodada 32:** o VA correto do início da primeira
sequência é `0x1802865d5`, não `0x1802867d5`; e não há "tabela de 48
thunks" — há 45 registros de RVA em 3 sequências dentro dos dados de
unwind/handler do `.rdata`, sem nenhum referenciador. **P3 FECHADO
como endereço espúrio.**

#### R34-2 — os pontos de entrada de `76d80`/`77742`/`33a40`/`24290` — itens 83–85

A nota da 33 ("zero chamadores diretos") só cobria instruções `call` —
**CORREÇÃO C14 à 33:** as entradas existem por `jmp`/`je`/`lea`, e
foram achadas:

- **Item 83 — `76d80`: entrada parcialmente achada.** Alcançado pelo
  thunk ajustador `0x21b5d0` (`mov 0x30(%rdx),%rcx; add $0x338,%rcx;
  jmp 0x76d80` — o `jmp` em 0x21b5de, conferido). **CORREÇÃO C13 à 33:**
  o `0x21b5de` é o `jmp` dentro do thunk `0x21b5d0`, não um thunk em
  si (a 33 §3.2 o citou como "thunk `0x18021b5de`"). Quem chama o
  thunk continua DESCONHECIDO — zero referências em qualquer módulo;
  o mais provável é uma vtable COM num módulo não extraído.
- **Item 84 — `77742` e `24290`: entradas achadas.** `77742` é
  alcançado por `je` a partir de `0x774e0` em `0x776f3` (conferido;
  as duas são um par encadeado — o unwind info de `0x77742` encadeia
  para o de `0x774e0`). Cadeia: stub `0x2269d0` → `24290` → `774e0` →
  `77742` → `115280` (×2). `24290` é o destruidor do objeto global em
  `.data` `0x2b2f70`, invocado pelo stub `0x2269d0` (`lea rcx,
  [0x2b2f70]; jmp 0x24290` — referências conferidas), registrado via
  `atexit` a partir de 5 sites nas funções de guarda de inicialização
  estática thread-safe (`0x2e520`, `0x30e50`, `0x31180`). Roda na
  saída do processo/DLL. Nome continua DESCONHECIDO.
- **Item 85 — `33a40` (`InitLocalProcessorOffline`): entrada achada,
  cadeia completa.** Export `NVMXNCLT_SetObject` (`0x9ab0`) → `0x5b170`
  (despachante de efeitos) → `0x39f20` (`ProcessMediaFile`) → toma o
  endereço (`lea` em `0x3c7de`, conferido — a única referência no
  Core) → factory `0x12b50` guarda o ponteiro em `+0x168` de um objeto
  worker de 0x170 bytes → `_beginthreadex` arranca o thread proc
  `0x16640`, que chama por `call *%r12` em `0x167c9`.

**Pendente que fica (R35):** quem carrega o Core e chama as suas
exportações **não foi identificado** entre os 5 módulos extraídos —
nenhuma importação estática ou delay-import do `NvBroadcastCore.dll`,
nenhuma string com o nome do DLL ou dos seus exports (ASCII ou
UTF-16LE). O mais provável é um addon nativo Node (`.node`) dentro dos
recursos do app Electron, um caminho construído dinamicamente, ou outro
DLL do instalador ainda não extraído.

### 3.3 — Ghidra: descompilação de `1453e0` / `149c80` / `774e0` / `7e120` + funções novas do frame-gen/grafo + varredura de verificação (R34-3)

**Numeração:** o agente da Parte C numerou os seus itens 80–85 e as
suas correções C11–C13 — esses números já estavam usados na Parte A
(itens 80–81) e na Parte B (C11–C14). Renumerados aqui para **itens
86–91** e **correções C15–C17**; os conteúdos são os do agente,
verificados pelo coordenador da rodada contra `core_dis.txt` antes de
serem registados.

Ferramentas: Ghidra 12.2 headless (mesmo projeto R33, reutilizado — sem
projeto novo), `objdump`/`core_dis.txt`, `pdata_r33.json`.
Saídas do agente: `~/workspace/nvidia-broadcast/rodada34/R34-ghidra_crosscheck.md`
(608 linhas), `~/workspace/nvidia-broadcast/rodada34/ghidra/decompiled_r34.txt`
(9 funções), `decompiled_r34_b.txt` (`774e0` + `7e120`), `analyze_r34*.log`.
Nada empurrado ao GitHub, nada apagado.

#### 3.3.1 — `1453e0` (graph linker, 4.180 B): MATCH + achado novo

- Laço da tabela de ligações confirmado (entradas de 0x18 bytes,
  `+0x11=1`, `+0x13=0`, `+0x50`=Src, `+0x58`=Dst, "keep previous" =
  Dst da entrada anterior).
- **Achado novo — um segundo laço que a R33 não viu** (asm
  `0x146102`–`0x146184`, conferido em `core_dis.txt`): cadeia-padrão
  quando não há tabela de ligações — Src = Dst anterior (0 no
  primeiro), Dst = `graph+0x20` (nós não-últimos) / `graph+0xa0`
  (último nó, `mov 0xa0(%r15),%rax` em `0x146130`), depois de
  inicializar o buffer temporário (`11d6f0`/`11d440`).
- Strings novas: "Post-process graph binding is invalid while
  initializing", "...count does not match node count", "Error
  initializing node graph temporary buffer".

#### 3.3.2 — `149c80` (Run de topo, 6.855 B): MATCH + refinamento

- Os dois sítios de ligação confirmados exactamente (`0x14a340` /
  `0x14a349`, `0x14b05f`–`0x14b080`, incluindo o encadeamento em
  `0x14b073`).
- **Novo:** chamada ao slot 10 (`*0x50`) logo depois de cada ligação
  (`0x14a35a`, `0x14b095`), abrindo um caminho de retarget (slots 5+1,
  roteador) com as strings "Initializing/Reinitializing
  resolution-sensitive node after output retarget".

#### 3.3.3 — `774e0` + `77742`: MATCH, fundidas

- O Ghidra fundiu-as numa função de 1.324 B — conferido no assembly:
  **nenhuma das duas tem o seu próprio `ret`**; `774e0` cai em
  `77742`, que cai num epílogo partilhado em `0x779d5` (ret em
  `0x77a06`). Papéis confirmados (destrutor de membro + destrutor com
  contagem de referências, `115280` ×2 em `0x7781a`/`0x7792c`); o
  descompilador acrescenta 6 vectores (a R33 listou 2) e 7 membros com
  contagem de referências.

#### 3.3.4 — `7e120` (`initVideoProcessorOffline`, 1.875 B): MATCH

- Nome provado pelas duas strings de log na descompilação; `115280`
  ×2 em `0x7e283`/`0x7e295`; expande registos de 0xb0 para 0x2c0;
  chamador `0x33b44` confirmado. Só uma nuance de tamanho: o código
  real acaba em `0x7e876` (1.878 B) contra 1.879 da R33 — contagem de
  padding, não é correcção.

#### 3.3.5 — Funções novas descompiladas (itens 86–91)

- **Item 86 — `151410` (Run do frame-gen, 930 B).** Multiplicador
  limitado a 2–4, recarrega quando as dimensões mudam, **contador com
  tecto 300 confirmado** (`0x1802c49f8`, `lock xadd` em `0x151525` /
  `0x15153b`, conferido em `core_dis.txt`; volta a −299), log
  "Frame-gen loading model on the FRAME path…" só quando count==1,
  callback por frame com timestamps em nanossegundos.
- **Item 87 — `12d360` (alimentador FG, 1.695 B).** Laço "FG Start
  Streaming"; catch-up do BG com tecto de 100 tentativas ("BG pull
  stalled: …; abandoning catch-up for this FG frame"); etiquetas do
  profiler "post-process-transfer" / "post-process-execute".
- **Item 88 — `144d80` (roteador, 1.617 B).** Despacho por nome em 8
  efeitos com offsets de preset por efeito (GazeWarp →
  `graph+0x949`, sem `13c720`); Relighting regista-se duas vezes
  ("GreenScreen" / `+0x22d`, depois Relighting / `+0xf61`).
- **Item 89 — `141e80` (construtor de grafo, 449 B).** Aloca grafo de
  0x148 bytes, `140410` por entrada, config em `+0xa0`.
- **Item 90 — `142050` (alocador de grafo, 816 B).** Valida a camada
  de saída ("Invalid output layer used for node graph allocation"),
  chama `141e80` em `0x142329`.
- **Item 91 — `167230` (slot 5 do GazeWarp, 101 B).** Liberta o handle
  do efeito em `+0x150` via `155000`, repõe `+0x178→+0x180` /
  `+0x160→+0x168`, zera `+0x190` / `+0x198` / `+0x1a0`.

#### 3.3.6 — Varredura de verificação (cross-check): 6 de 6 VERIFICADAS

| # | Afirmação verificada | Resultado |
|---|---|---|
| (a) | Sentinela do raio do Blur (C10): `+0x130` só escrito no ramo `else` | VERIFICADO — descompilação do Ghidra e assembly |
| (b) | `45ef0`=85 B, `45f50`=1.564 B (`.pdata`), chamada a `7a790` em `0x46347` exacto | VERIFICADO |
| (c) | Executor `1478c0` escreve `+0x50` uma vez | VERIFICADO — exactamente uma escrita `+0x50` (`0x147d55`), zero escritas `+0x58`, uma leitura `+0x58` (`0x147e2f`) |
| (d) | Load Config existe (C8) | VERIFICADO, com offsets PE32+ correctos: RVA `0x266a50`, 312 B, `SecurityCookie 0x1802ad708`, `GuardCFFunctionTable/Count = 0`, `DllCharacteristics 0x160` (bit CFG desligado) |
| (e) | Vtable do AIGS `0x180247408` | VERIFICADO — os 9 slots conferem (0=`13b440`, 1=`158220`, 2=`158620`, 3=`13cc40`, 4=`13ca70`, 5=`158570`, 6=`159af0`, 9=`159760`, 11=`13cb00`) |
| (f) | Vtable do GazeWarp `0x1802478c0` | VERIFICADO — slot 2=`1672a0`, slot 6=`168a60`, slot 5=`167230`; bónus: slot 10 (`0x180031770`: `mov $0x1,%al; ret`) devolve 1, enquanto o slot 10 do AIGS (`0x180011030`: `xor %al,%al; ret`) devolve 0 |

#### 3.3.7 — Correcções encontradas pela varredura (C15–C17)

- **C15 (R33 §3.1): `149c80` NÃO chama `1453e0` em `0x14bb67` /
  `0x14bb98`.** Conferido: `call 0x1801453e0` só existe em 4 sítios —
  `0x1467f7` / `0x146829` (função `146450`) e `0x149672` / `0x1496af`
  (função `149230`); `call 0x180149c80` em `0x14bb67` / `0x14bb98`
  está na função seguinte `14b770` (2.615 B) e tem `149c80` como
  **alvo**, não como origem. `149c80` nunca chama `1453e0`.
- **C16 (R33 §3.1): `13c720` NÃO é um removedor do mapa — ATRIBUI o
  preset na entrada do mapa do nome do efeito.** Conferido no slice
  `P1_13c720.txt`: chama `138a00` (procura no mapa, `+0xf0`) e depois
  `007f00` (atribuição de string, `rdx`=preset).
- **C17 (rótulo do Ghidra, não erro da R33):** o Ghidra rotula
  `1bacd4` como `_Mtx_destroy_in_situ` em `77742`; o assembly mostra
  `call 0x1801bacd4` nos 9 sítios — a afirmação da R33 ("strings via
  `1bacd4`") mantém-se.

#### 3.3.8 — Incidentes da Parte C

- **JDK desapareceu a meio da tarefa:** `/usr/lib/jvm/` sumiu entre
  execuções (replay de os-intent da célula após reset do rootfs).
  Reinstalado o OpenJDK 25.0.5.1 a partir dos `.deb`s em cache; JDK
  headless configurado, Ghidra retomado. Vale uma nota em
  `SETUP_GHIDRA.md` (R35).
- **Erro de transcrição do próprio agente, apanhado em tarefa:** RVAs
  de 5 dígitos foram primeiro passados ao Ghidra como
  `1801774e0` (dígito extra, região errada `0x177xxx`). Apanhado ao
  conferir os tamanhos dos corpos contra `.pdata` + bytes brutos;
  repetido com os endereços correctos. Os ficheiros da região errada
  (`decompiled_r34_containers.txt`, `probe_r34.txt`) ficam em
  `ghidra/` marcados como não-evidência.
- A fusão `774e0`/`77742` ficou como analisada no projecto partilhado
  (documentada, não separada).

## 4 — Os 8 desconhecidos depois da Rodada 34

Contagem **inalterada: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6,
8), 0 desconhecidos**. Nada desta rodada tocou nos 8 — os parciais
continuam dentro do modelo OTA, que não está no instalador.

**Itens resolvidos nesta rodada (16): 76–91.**
- 76–81 (Parte B, §3.1): mapa de Mode do frame-gen, correcção C11
  (`16ac60` é Relighting, não SuperRes), Mode do Relighting (item
  78), imports extra do stub Load, família completa de lazy stubs
  (27), contador 300 de `151410`.
- 82–85 (Parte A, §3.2): P3 ESPÚRIO (fechado), entradas de `76d80` /
  `77742` / `24290` / `33a40`, correcções C12–C14.
- 86–91 (Parte C, §3.3): `151410`, `12d360`, `144d80`, `141e80`,
  `142050`, `167230` descompiladas; verificação 6/6.

**Correcções a rondas anteriores (7): C11–C17.**
- C11: `16ac60` é o slot 2 do Studio Relighting, não SuperRes; o
  verdadeiro slot 2 do SuperRes é `16ee30`, sem Mode; o controlo de
  qualidade é `"QualityLevel"` no slot 6 (`+0x188` bruto).
- C12: VA da R32 `0x1802867d5` errada por 0x200; início real da
  primeira série de registos é `0x1802865d5` (ficheiro `0x2851d5`).
- C13: `0x21b5de` é o `jmp` dentro do thunk `0x21b5d0`, não um thunk.
- C14: a nota "zero chamadores" da R33 só cobriu instruções `call` —
  há entradas via `jmp` / `je` / `lea`.
- C15: `149c80` não chama `1453e0` em `0x14bb67` / `0x14bb98`; essas
  chamadas estão em `14b770` e têm `149c80` como alvo.
- C16: `13c720` atribui o preset na entrada do mapa, não remove.
- C17: rótulo do Ghidra `_Mtx_destroy_in_situ` em `1bacd4` está errado
  (não é erro da R33).

**Pendentes que ficam:** quem carrega o Core e chama os seus exports
(ver §3.2); quem chama o thunk ajustador `0x21b5d0` (entrada de
`76d80`); o nome de `24290` (destrutor do objecto global em
`0x2b2f70`); a gama a montante de `"QualityLevel"` do SuperRes; o
prefixo de log de R34-7; nota do JDK em `SETUP_GHIDRA.md`.

## 5 — O que falta para a rodada 35

1. **Quem carrega o Core** (pendente maior da R34): procurar o
   carregador fora dos 5 módulos extraídos — addon nativo Node
   (`.node`) nos recursos do app Electron, caminho construído
   dinamicamente, ou outro DLL do instalador ainda não extraído.
   Extrair mais módulos do instalador se preciso.
2. **Entradas que faltam nomear:** quem chama o thunk `0x21b5d0`
   (`76d80`); o nome de `24290` (destrutor do objecto global).
3. **SuperRes:** gama a montante de `"QualityLevel"` (slot 6,
   `+0x188` bruto); confirmar se há mais controlos no slot 6.
4. **R34-7:** prefixo exacto da string de log do contador 300.
5. **Ghidra:** registar o incidente do JDK em `SETUP_GHIDRA.md` §5;
   separar `774e0`/`77742` no projecto se for preciso analisar os
   dois papéis em separado.
6. **Próximas funções (Roteiro R35–R40):** mapa de slots da vtable do
   GazeWarp (slots restantes), FaceTrack / landmarks / normalização
   de pose, end-to-end do frame ao vivo, inventário de bónus,
   sobras do instalador/OTA, consolidação + plano de teste real no PC
   do Tony.
7. **Upload:** as Rondas 33 e 34 continuam só locais — o upload ao
   GitHub e o aviso ao Tonny ficam a cargo do agente principal.

## 6 — Ficheiros / evidência

| Ficheiro | Conteúdo |
|---|---|
| `inspecao-broadcast/INSPECAO_BROADCAST_RODADA34.md` | Este relatório |
| `inspecao-broadcast/INDICE_ITENS_RESOLVIDOS.md` | Índice actualizado (itens 76–91, C11–C17) |
| `~/workspace/nvidia-broadcast/rodada34/R34-4_5_6_7_fine_pendings.md` | Parte B (38 KB) |
| `~/workspace/nvidia-broadcast/rodada34/R34-1_P3_R34-2_entrypoints.md` | Parte A (146 linhas) |
| `~/workspace/nvidia-broadcast/rodada34/R34-ghidra_crosscheck.md` | Parte C (608 linhas) |
| `~/workspace/nvidia-broadcast/rodada34/ghidra/decompiled_r34.txt` | 9 funções descompiladas |
| `~/workspace/nvidia-broadcast/rodada34/ghidra/decompiled_r34_b.txt` | `774e0` + `7e120` |
| `~/workspace/nvidia-broadcast/rodada34/ghidra/analyze_r34*.log` | Logs do Ghidra headless |
| `~/workspace/nvidia-broadcast/rodada34/ghidra/decompiled_r34_containers.txt`, `probe_r34.txt` | **Não-evidência** (região errada `0x177xxx`, erro de transcrição apanhado em tarefa) |
| `~/workspace/nvidia-broadcast/rodada33/core_dis.txt` | Desmontagem de referência (577.528 linhas) |
| `~/workspace/nvidia-broadcast/rodada33/pdata_r33.json` | 5.362 funções |
| `~/workspace/nvidia-broadcast/rodada34/modules/` | 5 módulos extraídos do instalador |
| `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md` | Setup do Ghidra (nota do JDK pendente, R35) |

## 7 — O que muda nos mestres (aplicado nesta rodada)

- **PLANO_MESTRE §10.53 / BROADCAST_ANALISE §4.36 / MAPEAMENTO_COMPLETO
  §7.36:** itens 76–91 e correcções C11–C17.
- **Correcções aplicadas também nas secções antigas:** C11 corrige a
  afirmação da R33 em §10.52 (Ângulo 4) (`16ac60` é Relighting,
  não SuperRes); §4.35/§7.35 não traziam essa afirmação. C12 corrige
  §10.51/§4.34/§7.34 (VA do P3) e §10.52/§4.35/§7.35 (P3 não
  confirmado); C13 corrige §10.51 Ângulo 4; C14 corrige §10.52
  Ângulo 2 e §3.2 da R33; C15–C16 corrigem §10.52/§4.35 (chamadas de
  `149c80`, papel de `13c720`); §7.35 não trazia essas afirmações.
- **PLANO_MESTRE §7.3 / MAPEAMENTO_COMPLETO §5:** itens v0.4 87–89 /
  110–112 (retarget do slot 10, cadeia-padrão do grafo, contador 300
  do frame-gen).
- Verificação md5 dos 4 pares após a aplicação (ver relatório do
  agente principal).
