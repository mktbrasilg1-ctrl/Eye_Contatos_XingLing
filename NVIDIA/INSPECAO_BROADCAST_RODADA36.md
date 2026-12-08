# Inspeção do NVIDIA Broadcast — Rodada 36

**Data:** 2026-12-04 (início 21:10 -03)
**Status: CONCLUÍDA** — documentada em tempo real, edição por edição.
**Objetivo da rodada:** continuar de onde a rodada 35 parou, sem refazer o
que já foi feito. Ângulos (§5 da rodada 35, nesta ordem): (1) quem escreve o
`FaceTrack+0x648` e quem chama os slots 7/8/14 do FaceTrack; (2) descompilar
o `138d00` (tabelas de resolução) e o `11c6c0` (carregador do NvCVImage);
(3) o papel do byte `+0x1ad` do GazeWarp; (4) fechar o carregador (setter do
prefixo singleton+0x8, wrappers `0x5e370`/`0x4f4b0`, máquina de estados
`0x57110`, tabelas de ponteiros do `.node` × RVAs do Core, DLLs não
verificados); (5) o payload SetObject do lado do app para o range de
`"QualityLevel"` do SuperRes; (6) o slot 2 e o Run do FaceDetect.
**Fonte principal: o executável.** Internet só como complemento.
**Regras mantidas:** FOCO TOTAL 100% no executável; REGRA BLOQUEADA
(2026-12-04 06:29, reforçada 06:38): não perguntar/sugerir nada sobre
hardware, nada pago, nada com cartão de crédito — e nenhum cartão/widget
de sugestão; nada instalado/rodado/baixado por OTA; nada de burlar
verificação de GPU; nada de extrair/copiar pesos; nada de decifrar
`.bin`. Pensamento do programador (portão sim/não, caminho e ordem) é a
base da base — registrar.
**REGRA ABSOLUTA DE AVISO (Tonny, 2026-12-04 17:37):** ao fim de CADA
rodada, avisar o Tonny IMEDIATAMENTE, na hora, com o que foi resolvido
e a contagem dos 8 DESCONHECIDOS. Nunca acumular duas ou mais rodadas
num só aviso, nunca pular uma rodada. A rodada só está completa quando
o Tonny foi avisado.
**REGRA ABSOLUTA DE AVISO AO SILVIO (Silvio, 2026-12-04 ~20:51):** ao
fim de CADA rodada, avisar o Silvio IMEDIATAMENTE, na hora, com o que
foi resolvido e a contagem dos 8 DESCONHECIDOS. Nunca acumular duas ou
mais rodadas num só aviso, nunca pular uma rodada. A rodada só está
completa quando o Silvio foi avisado.
**REGRA ABSOLUTA DE NÃO PERGUNTAR SE CONTINUA (Silvio, 2026-12-04
~21:09):** NUNCA perguntar ao usuário se deve continuar — continuar
criando rodadas, rodada após rodada, até 100 rodadas. O usuário só é
informado ao fim de cada rodada (regra de aviso acima).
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
2026-12-04 05:40). Regra mestre: loop de 100 rodadas — esta é a 36ª.

## 0. Verificação de abertura — os mestres estão íntegros

**Conferência no início da rodada:** `BROADCAST_ANALISE.md` tem 7.673
linhas (a cópia da 35, §10.54), `MAPEAMENTO_COMPLETO.md` tem 3.974
linhas (§4.37), `PLANO_MESTRE.md` tem 3.016 linhas (§7.37) e a rodada 35
tem 1.258 linhas. Os 4 pares de mestres conferem por md5 entre as duas
pastas (PLANO `d7cf5034`, ANALISE `aa21a66d`, MAPA `7b23efc8`, PIPELINE
`f3209a55`) — a sincronização corrigida na 33 continua valendo.
**Índice:** `INDICE_ITENS_RESOLVIDOS.md` com itens 1–119 e C1–C20;
próximos números a partir de 120/C21.

## 1. Ferramentas testadas — funcionou / não funcionou / por quê

| Ferramenta | Resultado | Detalhe |
|---|---|---|
| Ghidra 12.2 + JDK 25.0.5.1 | FUNCIONOU | Duas cópias próprias do projeto (`ghidra_proj_r36a`, `ghidra_proj_r36b`), uma por parte, para não haver escrita concorrente no projeto partilhado `ghidra_proj_r33`. Parte A: 10/10 descompilações OK (2 corridas, exit 0). Parte B: 9/9 OK (3 lotes, exit 0). Tamanhos Ghidra vs `.pdata` dentro do padding (0–3 B; `39f20`: 11.149 vs 11.236 = padding + `__chkstk`/`__security_check_cookie`). |
| `objdump` (`~/workspace/nvidia-broadcast/rodada33/core_dis.txt`, 577.528 linhas) | FUNCIONOU | Reutilizado: verificação independente de cada offset/`lea`/string, varredura de escritas em `+0x648`, chamadas indirectas `*0x38/*0x40/*0x70`, `call 0x180138d00` (só 2 sítios). |
| `strings` (`-a` e `-e l`) + python3 (`struct`, parser PE próprio) | FUNCIONOU | Leitura directa de vtables e strings no ficheiro; extracção dos immediates do construtor `139a30`; varredura binária do `.node` por VAs/RVAs do Core; cálculo de jump tables a partir dos bytes. |
| `7z` | FUNCIONOU | Extracção selectiva dos DLLs/EXEs/SYS do instalador ainda não verificados (Parte C). Presente desde o início — nenhuma reinstalação nesta rodada. |
| Craft Anything CLI v0.6.1 (Clean Room) | NÃO FUNCIONOU (limitação conhecida) | `core-target-open` recusado em Clean Room (`feature_missing/clean_room`, verificado de novo pela Parte C no Core DLL). Deep mode não activado. A evidência binária veio de `objdump`/`strings`/python3/Ghidra, como nas rondas anteriores. |
| JDK 25 / 7z | PRESENTES | Nenhum desaparecimento nesta rodada (ao contrário da 34 e da 35) — nenhum reset de rootfs durante a 36. |

## 2. Metodologia desta rodada

1. Três frentes em paralelo, cada uma com o seu ficheiro de evidência
   (`R36-A_facetrack_facedetect.md`, `R36-B_decompiles_1ad.md`,
   `R36-C_loader_superres.md` em `~/workspace/nvidia-broadcast/rodada36/`),
   para não haver escrita concorrente no relatório nem nos mestres.
2. Reutilizar o que já está descompilado (rodadas 16–35) antes de
   descompilar de novo; verificar cada endereço novo no assembly do
   `objdump` quando o Ghidra desloca offsets ou funde funções.
3. Quando o descompilado do Ghidra divide mal um campo, ler o assembly
   (lição C18: os nomes `local_N` não são offsets `%rbp` directos neste
   binário — o construtor `139a30` faz `lea -0x990(%rsp),%rbp`).
4. Quando uma parte propõe uma correcção, a coordenação renumera
   (C21–C30) e verifica o número do item corrigido — a Parte A citou o
   item 104 para o `Temporal`, mas o item 104 da 35 é o slot 1 do
   GazeWarp; o item do `Temporal` é o **114** (relatório da 35, linha
   909; índice, linha 155). A substância da correcção está certa; só o
   número do item estava errado.
5. Ao corrigir uma conclusão de rodada anterior, anotar a correção
   NO TRECHO ANTIGO e na nova seção.

## 3. Achados novos (com evidência)

### 3.1 Parte A — FaceTrack: quem escreve `+0x648`, quem chama os slots 7/8/14, e o FaceDetect [DLL] — RESOLVIDO (itens 120–126)

**A vtable do FaceDetect — e a correcção C21.** Lida directamente do DLL
(python `struct`, `.rdata` VA `0x229000` → offset `0x227c00`):

| Vtable | Slot 0 | Slot 1 | Slot 2 | Slot 5 | Slot 6 | Slot 9 | Slot 10 | Slot 14 |
|---|---|---|---|---|---|---|---|---|
| `0x180247640` (**FaceDetect**) | `13b640` | `15ee30` | `15f260` | `15f1f0` | `15fe90` | `128680` | `11030` | `129ce0` |
| `0x1802475b8` (**Upscale**) | `13bae0` | `15cef0` | `15d350` | `15d2d0` | `15dcb0` | `15dc60` | `11030` | `129ce0` |
| `0x180247708` (FaceTrack, R35) | `13b680` | `160c50` | `160d30` | `160cb0` | `160ed0` | `160e30` | `11030` | `161920` |

Slots 3/4/7/8/11/12 das vtables FaceDetect e Upscale = stub `fec0`
(devolve 0); slot 13 = `ff20`. A vtable do FaceTrack (`0x180247708`)
foi relida e bate exactamente com a R35 (§4.1). **C21:** a R35 rotulou
`0x180247640` como "Upscale" (§5.3/§4.1) — é a do **FaceDetect**:
o ctor `139980` escreve-a com o nome `"FaceBoxDetection"`
(`0x1802476b8`), o destrutor `13b230` repõe-na, o copy-ctor `13d790`
constrói-a inline. A vtable real do Upscale é **`0x1802475b8`**
(ctor `13ae00`, nome `"Upscale"` `0x180247630`).

**Item 120 — quem escreve `FaceTrack+0x648` (D2 da R35): RESOLVIDO.**
É o handle do efeito NvVFX `"Upscale"`: `FaceTrack+0x648` =
sub-nó Upscale (`+0x4c8`) + `0x180`. O único escritor é o **slot 1 do
Upscale (`15cef0`)**, via `11dce0` = wrapper lazy de
`NvVFX_CreateEffect("Upscale", &handle)` (assembly + Ghidra de acordo).
O construtor do Upscale (`13ae00`) zera o campo; nenhuma função própria
do FaceTrack o escreve (verificado por pesquisa exaustiva de `0x648(` —
as outras 9 ocorrências são ctors/zero-inits de outros objectos, cada
uma descartada). O slot 3 do FaceTrack (`161990`) lê esse handle e
aplica-lhe o `Strength` do utilizador via `NvVFX_SetF32` (`11e390`).
Cadeia completa: fábrica `13bbc0` → ctor FaceTrack `139a30` (constrói
o Upscale embutido em `+0x4c8` via `13ae00`, handle a zero) → slot 1 do
FaceTrack (`160c50`) faz fan-out e chama o slot 1 do Upscale
(`15cef0`) → `NvVFX_CreateEffect("Upscale", &FaceTrack+0x648)` → slot
3 do FaceTrack aplica o `Strength`. **Nuance (não é correcção):** o
`"Strength"` do Upscale tem dois escritores — o slot 2 do Upscale
(`15d350`, a partir do seu `+0x23c` = 0.5f) e o slot 3 do FaceTrack
(valor do utilizador 0–1, sentinela −1 → 0.5); ordem provável
(configurar e depois o setter): o valor do FaceTrack vence.

**Item 121 — quem chama o slot 8 do FaceTrack (D3): RESOLVIDO.**
Um único chamador, `13f850` (740 B Ghidra), que encontra o nó
FaceTrack pelo nome em dois grafos e copia o bloco de resultados do
grafo A para o grafo B (`call *0x40(%rax)` a `0x18013fa96`). O `13f850`
é chamado só de `0x180127f7f`, dentro de `126460` (conversão de
unidades de tempo + sincronização entre grafos), chamado por sua vez
pelo `ResolutionRetarget` (`122460`) e por `128fb0`. Conclusão: o bloco
de resultados do FaceTrack é transportado entre grafos durante o
retarget de resolução / reconstrução do grafo — não a cada quadro.

**Item 122 — quem chama o slot 14 do FaceTrack (D3): RESOLVIDO.**
O `14c1b0` (2.327 B, "apply post-process parameter preset"), com float
= `(double)struct[+0x18] / (double)struct[+0x20]` de um bloco de preset
de 48 bytes; logo a seguir ao slot 14, chama os slots 3 e 4 do
FaceTrack com os parâmetros do preset. O `14c1b0` tem 4 chamadores
(`129510`, `146450`, `149230`, `14b770`). O `129510` é chamado de
`1302e2` (em `130100`), que copia um vector de registos de 0x2c0 bytes
e o passa como lista de presets. O significado exacto do float fica
como hipótese forte (taxa de quadros ≈30/60 fps — a tabela do slot 14
tem chaves 30/60; os parâmetros 30/60 escalam com fps) — **não provado**;
resolveria identificar os escritores de `grafo+0x1a0/+0x1a8`.

**Item 123 — slot 7 do FaceTrack: sem chamador directo.**
O slot 8 (`160a20`, 13 B) é um tail-call ao slot 7 do próprio objecto
(`jmp *0x38(%rax)`) — o slot 7 só corre através do slot 8. Nenhuma
função que referencia `"NvMaxine_FACE_TRACK"` chama `*0x38`. O executor
`14d110` e o Run do GazeWarp (`168a60`) foram varridos na íntegra:
**zero** chamadas `*0x38/*0x40/*0x70` em ambos — **C24:** a hipótese D4
da R35 ("executor ou Run do GazeWarp") está **refutada**.

**Item 124 — FaceDetect, slot 1 (`15ee30`, 941 B): criar o efeito.**
`154e10("FaceBoxDetection", param_1 + 0x130)` = `NvAR_Create` lazy; o
handle fica em `FaceDetect+0x130` (zero no ctor). Falha: `"Error
creating FaceDetection effect"` via `13f3f0`.

**Item 125 — FaceDetect, slot 2 (`15f260`, 3.087 B): configurar.**
Ordem real: ModelDir (não vazio) → `NvAR_SetString` (`1555b0`) →
`NvAR_SetCudaStream` (`155290`) → **`NvAR_SetU32("NvAR_Parameter_Config_Temporal",
1)`** (`155670`) → `NvAR_Load` (`155140`). Erros via `13f3f0` (tag
`"FaceBoxDetection"`): `"Error setting model directory"`, `"Error
setting CUDA stream"`, **`"Error setting face tracking mode"`** (no
passo do `Temporal` — o `Temporal` É o "face tracking mode" na
nomenclatura da NVIDIA), `"Error loading FaceDetection effect"`.
**C22:** o `Temporal = 1` é definido aqui, pelo FaceDetect — não pelo
Upscale. O item 114 da R35 ("Temporal = 1 só no Upscale; nunca no
GazeWarp") passa a: **"Temporal = 1 só no FaceDetect; nunca no GazeWarp
nem no Upscale"**. A segunda metade (nunca no GazeWarp) mantém-se. O
slot 2 real do Upscale (`15d350`) define `CudaStream`
(`NvVFX_SetCudaStream`), `Strength` a partir do seu próprio `+0x23c`
(0.5f por defeito) e `Load` (`NvVFX_Load`) — nunca toca no `Temporal`.

**Item 126 — FaceDetect, Run (`15fe90`, 2.505 B): o último elo antes do
efeito NvAR.** Guardas: Src (`+0x50`) ou Dst (`+0x58`) nulos → `"Must
set source and destination b[uffer]"`, retorno −15. `155420(handle,
"NvAR_Parameter_Input_Image", Src, 0x40)` = `NvAR_SetObject` (64 B,
NvCVImage). Na primeira corrida: `15ec40(nó+0x1b8, 1, &tmp)` garante 1
caixa no vector; `*(nó+0x1d0) = *(nó+0x1b8)` (ptr do array de caixas);
`*(nó+0x1d9) = (char)((*(nó+0x1c0) - *(nó+0x1b8)) >> 4)` (contagem);
`*(nó+0x1d8) = 0` (flag "rosto encontrado"); `155420(handle,
"NvAR_Parameter_Output_BoundingBoxes", &nó+0x1d0, 0x10)`. Depois
`1551f0(handle)` = `NvAR_Run`. O leitor da caixa `15f230` (35 B)
confirmado instrução a instrução como a R35 §4.5: flag `+0x1d8`, 4
floats de `*(+0x1d0)` (x, y, w, h), return 1/0. O que o FaceDetect NÃO
faz: não define landmarks, pose, limiar de detecção ou tamanho de
rosto; a única saída ligada é o array de caixas — os landmarks (68) e
a pose vivem dentro do efeito `nvARPose.dll`.

**C23:** o wrapper `155670` resolve `"NvAR_SetU32"` (string a
`0x18015571d`), não `NvVFX_SetU32` como a R35 §5.3 escreveu. (Coerente:
o FaceDetect é um efeito NvAR, criado por `NvAR_Create`.)

### 3.2 Parte B — as tabelas de resolução (`138d00`), o carregador do NvCVImage (`11c6c0`) e o byte `+0x1ad` do GazeWarp [DLL] — RESOLVIDO (itens 127–131)

**Item 127 — o byte `+0x1ad` do GazeWarp é o `EnableLookAway` (D1 da
R35): RESOLVIDO.** No slot 2 (setup, `1672a0`) a `0x18016805c`:
`movzbl 0x1ad(%r14)` → `NvVFX_SetU32(handle,
"NvAR_Parameter_Config_EnableLookAway", byte)`, imediatamente a seguir
ao `EyeSizeSensitivity`; erro: `"Error setting look away"`
(`0x18024a060`). O setter (slot 3, `13cd00`) copia `reg+0x40 →
nó+0x1ad`. A sequência no slot 2 é, portanto: `ModelDir → CUDAStream →
UseCudaGraph=0 → Landmarks_Size=68 → EyeSizeSensitivity (de +0x1a8) →
EnableLookAway (de +0x1ad) → Load` (R35 §2.2/§3 alargada com este
passo). **Assimetria verificada:** o reload por quadro no Run
(`1696f6`, testa o dirty flag `+0x1ac`) reaplica **só** o
`EyeSizeSensitivity` e depois chama `NvAR_Load` (`155140`) — o
`EnableLookAway` nunca é reaplicado no Run; o novo valor de lookaway
só chega ao efeito quando o **slot 2** voltar a correr (setup / rebuild
do grafo). Quem escreve `reg+0x40` (a origem do valor) continua por
identificar — estreitado: não existe nenhuma chave `"lookAway"` no DLL
(só `NvAR_Parameter_Config_EnableLookAway`, `"Lookaway:"` e
`"lookaway: "`); o valor chega no bloco de parâmetros por nó
(`reg+0x3c` = EyeSizeSensitivity int, `reg+0x40` = EnableLookAway byte)
que o código do grafo aplica via vtable slot 3 (`call *0x18(%rax)`:
130 sítios em 72 funções — genérico demais para `grep`).

**Item 128 — as 12 tabelas de resolução (D7 da R35): RESOLVIDO.**
São um `unordered_map<(L,A), unordered_map<bucket, (inW,inH,backW,backH)>>`
no membro `+0x138` do nó FaceTrack. Chaves exactas (12): 640×360,
640×480, 960×540, 960×720, 1024×576, 1024×768, 1280×720, 1280×960,
1920×1080, 1440×1080, 2560×1440, 3840×2160. Valores por chave, 4
buckets × `(inW, inH, backW, backH)` — exemplos: 640×360 →
b0 (480,270,640,360), b1 (428,240,642,360), b2 (320,180,640,360), b3
(214,120,642,360); 1920×1080 → b0 (1440,810,1920,1080), b1
(1280,720,1920,1080), b2 (960,540,1920,1080), b3 (640,360,1920,1080)
(tabela completa em `R36-B_decompiles_1ad.md` §2.5). Semântica provada
contra o `160a30`: `(inW, inH)` = `(L,A) × razão`, razão por bucket:
b0 = 3/4, b1 = 2/3, b2 = 1/2, b3 = 1/3; arredondamento `ceil`, e nos
buckets 0/1, se o `ceil` for ímpar, soma-se 1 (arredondamento para
par); `(backW, backH)` = `(inW×den/num, inH×den/num)` (divisão inteira)
— isto explica todos os valores "+2 px" (642, 1281, 2562, 1026, 1708):
**não são resoluções separadas, são `backW`**. **C25:** a R35 §4.2
misturava chaves e valores (320×180, 480×270, 720×405, 1440×810,
2880×1620 são `(inW,inH)`, não chaves); faltava a chave **1024×576**;
a semântica é (entrada do rastreador, projecção de volta). O Run usa a
tabela assim: chave externa `(cropW, cropH)` escalada por `+0x850`;
se `(cropW,cropH) == (inW,inH)` → salta o Resize; depois, se
`(backW,backH) == (cropW,cropH)` → Upscale directo Src→Dst, senão
Upscale para temporário (`+0x750`) + `NvCVImage::copyFrom`.

**Item 129 — o `138d00` (836 B) é um insert-em-massa, não um
"compilador" de tabelas: RESOLVIDO.** Assinatura:
`insert_range(map, first, last)` — percorre registos de 0x48 bytes;
chave de 8 bytes = par `(L, A)`; hash FNV-1a 64-bit (base
`0xcbf29ce484222325`, primo `0x100000001b3`); nó de 0x58 bytes; rehash
com `max_load_factor` 1.0f. **Não calcula nenhum valor de resolução**
— os valores já vêm prontos nos registos (immediates do construtor).
**C26:** a R35 §4.2 ("a função `138d00` compila estas tabelas") está
imprecisa — o cálculo (racionais + arredondamento) vive no `160a30`
(257 B, razões exactas b0 3/4, b1 2/3, b2 1/2, b3 1/3, outro 1/1) e só
corre como fallback em runtime. Ajudantes: `139050` (insert do mapa
interno, registos de 5 dwords `(bucket, inW, inH, backW, backH)`),
`139370` (insert por cópia), `139710` (constrói mapa vazio + insere),
`139670` (copia mapa interno). **C27:** a R35 §4.5 passo 7 ("em falta,
`160a30` calcula … e regista-as no mapa") está imprecisa — verificado
no descompilado do Run `160ed0` que **nenhum** dos dois caminhos de
miss insere o resultado no mapa: o mapa é construído uma só vez pelo
construtor (12 chaves) e nunca é estendido em runtime; um tamanho fora
das 12 chaves recalcula a cada quadro pelo fallback racional. Segundo
chamador do `138d00`: `0x18013e93d`, dentro de `13d790` (5.477 B) —
tabela byte-idêntica (0 diferenças em 456 dwords); o papel exacto do
`13d790` (construtor de cópia/segundo construtor do FaceTrack?) não
está provado — fica para a 37.

**Item 130 — o `11c6c0` (1.017 B) carrega o `NVCVImage.dll`: RESOLVIDO.**
Gémeo do `154740` (carregador do `nvARPose.dll`, R35 §6), com 6
diferenças: variável de ambiente `NV_VIDEO_EFFECTS_PATH` (em vez de
`NV_AR_SDK_PATH`); directório `%ProgramFiles%\NVIDIA Corporation\
NVIDIA Video Effects\` (em vez de `NVIDIA AR SDK`); DLL
`NVCVImage.dll`; global do directório `DAT_1802c4250`; string de erro
`"An error occured while loading NVCVImage dll . Error = "`; **nenhum**
log de sucesso (não existe `"NVCVImage LL done"` — só `"nvAR LL done"`).
Lógica: caminho de base (`130a30`/`4cbc0`) → senão `NV_VIDEO_EFFECTS_PATH`
(`"USE_APP_PATH"` salta o `SetDllDirectoryW`) → senão `%ProgramFiles%`
+ `NVIDIA Video Effects` → guarda em `DAT_1802c4250` → `PathAppendW`
+ `11a650` (carregador com verificação de assinatura, o mesmo do
`154740`). Único chamador directo: o getter lazy `11c650` (cache
`DAT_1802c4458`), que tem 9 sítios de chamada — a família de wrappers
NvCVImage (`11d440` Alloc, `11d6f0` Dealloc, etc.). Ou seja: **tudo o
que toca em `NvCVImage` passa por este carregador lazy** — sem ele não
há alocação de imagem, nem Resize, nem Upscale, nem o próprio FaceTrack.

**Item 131 — o `39f20` (11.236 B) é o `ProcessMediaFile`: RESOLVIDO
(parcial).** Processamento offline de um ficheiro (caminhos de
entrada/saída, `"ProcessMediaFile: null input or output file path"`,
`"ProcessMediaFile: bg effect id="`, `"perfMode="`). O uso de
`"faceTracking"` lá dentro é a construção da chave para ler a definição
(a string é copiada byte a byte para um buffer de stack — o `movsd` a
`0x18003a865` carrega os primeiros 8 bytes `"faceTrac"` como constante
double), o mesmo padrão do `2e5a0` (R35 §5.1) no caminho offline.
Tangencial ao objectivo live/CPU — não precisa de mais análise. Bónus:
`155140` (173 B) é o wrapper lazy do **`NvAR_Load`** (resolve por
`GetProcAddress` no módulo `nvARPose`, cache `DAT_1802c4cb8`, nulo →
−11) — é ele que o Run do GazeWarp chama no caminho de reload.

**Verificações sem correcção (cross-checks da Parte B):** R35 §2.7
(`11c650` lazy getter, cache `DAT_1802c4458`) confirmado e completado;
R35 §4.5 passo 7 (racionais + arredondamento para par) confirmado
exactamente pelo `160a30`; R35 §4.2 (chamadores do `138d00`: `13abb8`
e `13e93d`) confirmado; R35 §5.1 (`39f20`, uso de `"faceTracking"` por
blocos) completado; R35 §2.2 ("o Load segue o mesmo padrão lazy")
confirmado com endereço — o wrapper é o `155140`.

### 3.3 Parte C — fechar o carregador e o SuperRes upstream [NODE/DLL/JS] — RESOLVIDO (itens 132–140)

**Item 132 — o setter do prefixo (singleton+0x8) ESTÁ isolado:
RESOLVIDO.** Singleton do `.node` em `0x18015f1e0`: `+0x8` = ponteiro
do prefixo, `+0x10` = `"NvBroadcastCore.dll"`, `+0x18` = HMODULE,
`+0x20` = `"avatar_profile.dll"`. Init estático `0x4d760` zera `+0x8`.
**Único setter:** `0x6a1ef` na função `0x67fb0–0x6a3f6` (`call 0x4d450`
→ rbx; `mov %rbx,0x8(%rax)`). O `0x4d450` tem **um único call site**
em todo o binário. **C29:** a R35 §4.1 dizia que o setter não estava
isolado — está. E a string `"Unable to find path of executable which
loaded backend_comm"` é logada no head de `0x67fb0` quando
`K32GetModuleFileNameExA` retorna 0, não na computação do prefixo.
O `0x4d450` calcula o directório do EXE que carregou o `.node`
(`GetModuleFileNameW(NULL)` → varredura reversa até o último `\`) —
ou seja: **prefixo = directório do processo que carregou o `.node`**.

**Item 133 — caminho final do Core: `...\ui\NvBroadcastCore.dll` —
RESOLVIDO, com DISCREPÂNCIA.** O loader `0x4e6f0` concatena prefixo +
`"NvBroadcastCore.dll"` e chama o helper `0x4d2f0` (`LoadLibraryExW`),
**sem fallback**. O exe é `NvMaxineClient/ui/NVIDIA Broadcast.exe`
(inventário, linha 2779) — portanto o caminho calculado é
`...\NvMaxineClient\ui\NvBroadcastCore.dll`. **DISCREPÂNCIA (pendente
P1):** o payload do instalador contém `NvBroadcastCore.dll` **somente**
em `NvMaxineClient/nv/NvBroadcastCore.dll` (inventário, linha 2669);
não há cópia em `ui/`. Ou o instalador copia o Core para `ui/` na
instalação (script NVI2, não visível na listagem do payload) ou o load
falharia. Não verificável sem instalar (fora de escopo). **C30:** o
caminho final inferido pela R35 §4.1 (`...\nv\NvBroadcastCore.dll`)
está **errado** como derivação do `.node` — o prefixo é o directório
do exe (`ui\`).

**Item 134 — wrappers `0x5e370` e `0x4f4b0` dissecados até o
`call *%rax`: RESOLVIDO.** `0x5e370` SetCoreBackendMetadata resolve
`"NVMXNCLT_SetCoreBackendMetadata"` por `GetProcAddress`; NULL → log
`"Unable to get func pointer for NVMXNCLT_SetCoreBackendMetadata"`,
retorna −4.0; chama com `rcx=&slot` contendo o ponteiro para `0x5db50`
(0x813 B, sem referências a strings), `rdx=8` → **`SetCoreBackendMetadata(&callback_ptr,
8)`** — regista um callback, não uma struct de dados. `0x4f4b0`
Uninitialize resolve `"NVMXNCLT_UninitializeMaxineThinClientCore"`;
chama com `rcx=&int local(1)`, `rdx=4` → **`Uninitialize(&one, 4)`**.

**Item 135 — máquina de estados `0x57110` (JS→Core): MAPA COMPLETO.**
Switch em `this+0x70`, 14 casos (0–13) + switch interno de drain
(códigos 1–13): 0 = Initialize (struct `{1, 1000, 1000}`, size 0x28);
1 = `SetObject(0x18, this+0x1c8, 0x18)`; 2 = `GetObject(0x1b, …)`;
3 = `GetUint64` (o wrapper `0x504c0` ignora o próprio edx e fixa a
chave em **0x20** → `GetUint64(chave 32 → this+0x208)`); 4 = Drain A
(um a um, guarda `this+0x210 != 0` → `"Refusing unsupported effect
combination"`); 5 = Drain B (lote, `SetObject(0x3b, array, 0x10)`);
6 = `GetObject(0xb, …)` + `"Currently selected Camera Index: "`;
7 = `SetObject(0x24, struct, 0x50)` — **é o remetente do payload da
chave 36** (ver item 139); 8 = `GetObject(0xd, …)` + microfone; 9 =
`SetObject(0x23, struct, 0x20)`; 10 = `GetObject(0xc, …)` + colunas;
11 = `SetObject(0x25, struct, 0x20)`; 12 = `SetUint32(0x19, …)`; 13 =
`SetUint32(0x1a, …)`. Switch interno (chave=item+0x30,
dados=item+0x38): código 1 → `SetUint32`; 2/8/9/13 → `SetObject(…, 0xc)`;
3 → `SetObject(…, 0x40)`; 4/7 → `SetObject(…, 0x58)`; 5 → `SetObject(…,
0x28)`; 6 → `SetObject(…, 3)`; 10/11 → `SetObject(…, 8)`; 12 →
`SetObject(…, 0x3c)`; desconhecido → −45. Wrapper `SetObject`
(`0x502e0`): bitmask de bypass `0x2000004001000000` (bits 24, 38, 61
saltam o validador "core carregado?"); 29 call sites de SetObject no
`.node` (8 no switch interno + 1 + 4 via tail + 16 directas — o mapa
chave→remetente das directas não está fechado).

**Item 136 — tabelas de ponteiros do `.node` × RVAs do Core:
NEGATIVO.** A tabela `.rdata` (arquivo 0x128da8–0x128e18) tem 14
entradas, **todas internas ao `.node`**; busca binária no arquivo
inteiro por VAs do Core (8 bytes LE) e RVAs (4 bytes LE) — **ZERO**
ocorrências; varredura por qwords fora da imagem do `.node` — zero
ponteiros externos. O chamador do thunk `0x21b5d0` (item 98 da R35)
**NÃO está no `.node`** estaticamente — o `.node` alcança o Core
somente pelos 7 exports `NVMXNCLT_*` por nome. (Cuidado: a função
`0x57cb0–0x5b4f8` do `.node` contém por coincidência o endereço
0x5b170 — não é o worker do SetObject do Core.)

**Item 137 — `NVMXNCLT_GetUint32` / `SetString` / `SetUint64`: NINGUÉM
no instalador os chama — FECHADO.** Repetido o teste `strings -a` +
`strings -e l` + `objdump -p` em **todos** os PEs do inventário (36
entradas, 286 linhas): os 18 DLLs restantes da lista não verificada da
R35 §3.1 (NVI2, libcrypto, libssl, opencv, d3dcompiler, dxcompiler,
dxil, ffmpeg, libEGL, libGLESv2, vk_swiftshader, câmera x86, MSVCRTExt)
+ complemento (VAD 32/64, câmera x64, vc_redist, setup.exe, o próprio
instalador) — **todos 0/0**. Somando com a lista verificada da R35:
**nenhum módulo do payload chama os três exports, nem referencia
`NvBroadcastCore` além do `.node`**. Bónus: as duas cópias de
`opencv_world4100.dll` são builds distintos (md5 `032b6ac6…` vs
`f2b45927…`) — mesmo padrão das duas `MaxineThinClientExt.dll` da R35.

**Item 138 — candidato `0x5b170` (+0x2a0 = 1) REFUTADO como SuperRes
QualityLevel.** O bloco fica **dentro do case da chave 36** do worker
`0x5b170` (0x5b524–0x5c4c3; payload de 80 bytes) — um handler de
**configuração de vídeo/frame de saída**, não de efeito: trava
sessão+0xf020/+0xf070, lê sessão+0x3020 (ponteiro de frame), o payload
`rdi+0x30` é dividido por 2 quando par, campos logados como números; o
ramo é o de **"recriar imagem temporária de saída"** (log `"Failed to
recreate temporary output image"`, `0x18022f800`). A struct local em
`rbp+0x2a0` recebe `+0x2a0=1`, `+0x2ac=0x20`, `+0x2a4..0x2b4` =
sessão+0x3050..0x305c — e o código depois calcula
`(sessão+0x3058)/(sessão+0x305c ou 1)` e passa sessão+0x3050/+0x3054
como **inteiros** (dimensões), não um float Strength em [0,1]. Portanto
`+0x2a0=1` é um campo de uma struct transitória de descritor de imagem
(provavelmente contagem=1), **não** o QualityLevel do SuperRes.

**Item 139 — mapa chave→tamanho do SetObject do Core (`0x9ab0`) +
dispatch do worker `0x5b170`: COMPLETO.** Chaves 24/38/61 vão **direto**
ao worker (sem checagem de init); demais chaves passam pela checagem e
pela validação de tamanho (chave desconhecida → −40; tamanho errado →
−41/−42). Exemplos: chaves 4/5/6/33/34 → 12 B; 8 → 3 B; 9/10/0x28/0x33
→ 0x58; 0x1e/0x3c → 0x28; 0x21/0x32 → 8 B; 0x23/0x25 → 0x20; 0x24 →
0x50; 0x3b → 0x10; 0x4d → 0; 0x70 → 0x70. Cruzamento `.node` ↔ Core:
todos compatíveis (case 1 (24, 24) → directo ao worker; case 5 (0x3b,
0x10); case 7 (0x24, 0x50); case 9 (0x23, 0x20); case 11 (0x25, 0x20)).
Worker `0x5b170`: dispatch por `add $-4,%edx; cmp $0x53` (chaves 4–87),
jump table com 34 entradas (36→0x5b524, 24→0x5c602, 38→0x5c612,
61→0x5c671, etc.; demais → 0x5cdeb default/erro). Único chamador de
`0x5b170` no Core: `0xa105` em `0x9ab0`. **Remetente do payload da
chave 36 identificado:** o case 7 da máquina de estados (`0x5788a`)
monta a struct de 0x50 bytes e chama `SetObject(0x24, struct, 0x50)`.

**Item 140 — o app NÃO envia QualityLevel — o upstream não existe no
app.** `"QualityLevel"` = **0 ocorrências** no renderer JS
(`main.9a096b52.js`, 6.632.460 B), no `main.js` e no `.node`;
`"qualityMode"` é um **booleano** (padrão `!0x1` = false) dentro de um
objeto de defaults de relight (`'rotationAngle':-0x5a,
'vertical_fov':0x3c, 'specular_strength':0x0, 'intensity':0x1,
'temperature':0x32, 'qualityMode':!0x1`). `"videoSuperResolution"`
aparece 11 vezes só como chave de estado de `cameraEffects`, nunca com
valor numérico. **Conclusão:** o único QualityLevel em toda a cadeia é
o **default de fábrica 21** do Core (item 100 da R35). O range upstream
permanece **DESCONHECIDO** — o app nunca envia um valor; o valor pode
ser apenas interno ao Core (default 21, nunca sobrescrito pelo app
nesta versão).

**C28:** a leitura da R35 §3 do candidato `0x5b170` — "cópia do bloco
para o objeto de sessão" via `fec0` — está errada. **`0xfec0` é um stub
de 3 bytes** (`33 c0 c3` = `xor %eax,%eax; ret`, confirmado nos bytes
brutos do arquivo em offset `.text`), não memcpy. O Core importa o
`memcpy` real separadamente (IAT hint 60). A chamada em `0x5c39b` (e
as demais em 0x332b3/0x3d99b, que também só passam rcx) **não copia
nada** nesta build. Isto também invalida a leitura de que o bloco de
0x181c bytes seria copiado para `*(sessão+0xf0c0)`.

### 3.4 Verificações cruzadas entre as partes e o que muda no nosso projeto (v0.4)

- **Sugestões de pendências já executadas nesta rodada:** a Parte A
  (§9 do seu ficheiro) sugeria descompilar `138d00`, `11c6c0`,
  `39f20` e o byte `+0x1ad` como R37 — a Parte B já os executou nesta
  mesma rodada (itens 127–131). Não voltar a eles.
- **Não há conflito de evidência** entre as três partes: os endereços
  cruzados (`15f260`, `155670`, `155140`, `11c650`, `0x5b170`,
  `0x57110`) batem nos três ficheiros.
- **Itens para a v0.4 (novos, no PLANO §7.3 itens 94–97 e no MAPA §5
  itens 117–120):** 94) **toggle de lookaway só vale na reconstrução
  do grafo** — o `EnableLookAway` nunca é reaplicado no Run (o dirty
  flag só reaplica o `EyeSizeSensitivity`); no nosso, mudanças de
  parâmetro que não passam pelo reload por quadro têm que esperar a
  reconstrução. 95) **detecção com `Temporal = 1`** — a detecção de
  rosto roda com suavização temporal ligada (`NvAR_Parameter_Config_Temporal`
  = 1, erro `"Error setting face tracking mode"`); no nosso, o
  detector de rosto deve manter o modo temporal ligado (o FaceDetect
  do Broadcast é o único que o define). 96) **buckets de resolução
  como lookup, não como cálculo** — 12 tamanhos exactos × 4 buckets
  (3/4, 2/3, 1/2, 1/3), com `ceil` e arredondamento para par nos
  buckets 0/1, e um fallback racional para tamanhos fora da tabela; no
  nosso, pré-computar a tabela de resoluções no init e usar o fallback
  só fora dela. 97) **o carregador tem de resolver o caminho do modelo
  a partir do directório do exe, COM fallback** — o `.node` do
  Broadcast não tem fallback (prefixo = directório do exe, sem
  alternativa) e depende de o instalador copiar o Core para `ui/`;
  no nosso, resolver o caminho do modelo a partir do exe **com**
  fallback para o directório de instalação, para não reproduzir essa
  fragilidade.

## 4. Contagem dos 8 DESCONHECIDOS depois da rodada 36

**Os 8 DESCONHECIDOS: INALTERADOS — 3 resolvidos, 5 parciais, 0
desconhecidos.** As três partes concordam: nenhum dos 8 foi fechado
nesta rodada, e nenhum item novo abriu um 9º desconhecido.

| # | Estado | Efeito da rodada 36 |
|---|---|---|
| 1 | RESOLVIDO | Sem mudança |
| 2 | PARCIAL | Sem mudança |
| 3 | PARCIAL | Sem mudança |
| 4 | PARCIAL | **Estreitado:** a pose não está no Core (R35); agora também está provado que os landmarks (68) e a pose vivem dentro do efeito `nvARPose.dll` — o FaceDetect só entrega o array de caixas. O #4 continua parcial porque a normalização pela pose dentro do modelo continua sem evidência. |
| 5 | RESOLVIDO | Sem mudança |
| 6 | PARCIAL | Sem mudança |
| 7 | RESOLVIDO | Sem mudança |
| 8 | PARCIAL | Sem mudança (só o teste ao vivo no PC do Tonny resolve) |

## 5. Correções a rodadas anteriores (C21–C30)

| # | O que estava errado | Correção (com evidência) |
|---|---|---|
| C21 | R35 §5.3/§4.1 rotulou a vtable `0x180247640` como "Upscale". | É a vtable do **FaceDetect** (ctor `139980`, nome `"FaceBoxDetection"`). A vtable real do Upscale é `0x1802475b8` (ctor `13ae00`, nome `"Upscale"`). |
| C22 | R35 item **114** ("Temporal = 1 só no Upscale (slot 2, `15f260`); nunca no GazeWarp"). | `Temporal = 1` é definido pelo slot 2 do **FaceDetect** (`15f260`), via `NvAR_SetU32` (`155670`). O item 114 passa a: "Temporal = 1 só no FaceDetect; nunca no GazeWarp nem no Upscale". (A Parte A citou o item 104 por engano — 104 é o slot 1 do GazeWarp; o item do `Temporal` é o 114.) Anotado no PLANO §7.37, MAPA §4.37 e no índice (item 114). |
| C23 | R35 §5.3: o wrapper `155670` resolve `NvVFX_SetU32`. | Resolve **`NvAR_SetU32`** (string a `0x18015571d`). |
| C24 | R35 hipótese D4: os slots 7/8/14 do FaceTrack seriam chamados pelo executor (`14d110`) ou pelo Run do GazeWarp (`168a60`). | **Refutada:** varredura integral dos dois — zero chamadas `*0x38/*0x40/*0x70`. O slot 8 tem um único chamador (`13f850`); o slot 14 tem um único chamador (`14c1b0`); o slot 7 só corre via tail-call do slot 8. |
| C25 | R35 §4.2: descrição das tabelas de resolução misturava chaves e valores; faltava a chave 1024×576; os valores "+2 px" (642/1281/…) não eram explicados. | 20 dwords = 4 sub-entradas de 5 dwords `(bucket, inW, inH, backW, backH)`; 320×180, 480×270, 720×405, 1440×810, 2880×1620 são `(inW,inH)`, não chaves; a 12ª chave é **1024×576**; os "+2 px" são `backW` (projecção de volta). |
| C26 | R35 §4.2: "a função `138d00` compila estas tabelas". | O `138d00` só **insere** registos pré-computados (immediates do construtor); o cálculo (racionais + arredondamento) vive no `160a30` e só corre como fallback em runtime. |
| C27 | R35 §4.5 passo 7: "em falta, `160a30` calcula … e regista-as no mapa". | **Nenhum** caminho de miss no Run insere no mapa: o mapa é construído uma só vez pelo construtor (12 chaves) e nunca é estendido em runtime. |
| C28 | R35 §3 (candidato `0x5b170`): `0xfec0` seria memcpy, copiando um bloco de 0x181c bytes para `*(sessão+0xf0c0)`. | **`0xfec0` é um stub de 3 bytes** (`33 c0 c3`, `xor %eax,%eax; ret`); não copia nada. O Core importa o `memcpy` real separadamente. |
| C29 | R35 §4.1: o setter do prefixo (singleton+0x8) não estava isolado. | **Está isolado:** único setter em `0x6a1ef` (função `0x67fb0`), via o `0x4d450` (directório do exe), com um único call site. A string `"Unable to find path…"` é do head de `0x67fb0` (falha de `K32GetModuleFileNameExA`), não do setter. |
| C30 | R35 §4.1 inferiu o caminho final `...\nv\NvBroadcastCore.dll`. | **Errado** como derivação do `.node`: o prefixo é o directório do exe → `...\ui\NvBroadcastCore.dll`. O instalador só tem o Core em `nv\` — discrepância aberta (pendente P1). |

## 6. O que falta para a rodada 37

- **R37-1:** os escritores de `grafo+0x1a0/+0x1a8` (os campos do float
  do slot 14) — confirmar ou refutar a hipótese fps 30/60.
- **R37-2:** descompilar o copy-ctor `13d790` (5.477 B) e o seu
  chamador `13fc00`; o papel exacto e o nome de `126460`; o byte
  `+0x108` do grafo.
- **R37-3:** o escritor de `reg+0x40` (origem do `EnableLookAway`) —
  caminho do executor (`14d110`/`1478c0`) ou marshalling do addon;
  e se o executor volta a correr o slot 2 depois de uma mudança de
  parâmetro (decide se um toggle de lookaway em runtime alguma vez
  vale sem rebuild).
- **R37-4:** a discrepância `ui\` vs `nv\` do caminho do Core —
  procurar no script/config NVI2 uma cópia de `NvBroadcastCore.dll`
  para `ui/`.
- **R37-5:** o chamador do thunk `0x21b5d0` — procurar dentro do Core
  via vtables/COM (ponteiros de função em `.data`).
- **R37-6:** o range de `QualityLevel` do SuperRes — docs públicos do
  Maxine SDK; se não houver, registar como limite permanente do app
  (default 21).
- **R37-7:** o nome de `24290` (ainda desconhecido); o tipo da struct
  do argumento da thread do loader; o helper `0xf66bc`; o mapa
  chave→remetente para as 16 call sites directas de SetObject; a
  origem do ModelDir do slot 2 do FaceDetect.

## 7. Arquivos e evidências desta rodada

| Arquivo | Descrição |
|---|---|
| `inspecao-broadcast/INSPECAO_BROADCAST_RODADA36.md` (este) | Relatório da rodada — itens 120–140, correcções C21–C30, pendentes R37-1 a R37-7. |
| `~/workspace/nvidia-broadcast/rodada36/R36-A_facetrack_facedetect.md` (29.286 B, 462 linhas) | Parte A — FaceTrack `+0x648`, slots 7/8/14, FaceDetect (vtable, slots 1/2, Run, leitor de caixa). |
| `~/workspace/nvidia-broadcast/rodada36/R36-B_decompiles_1ad.md` (407 linhas) | Parte B — `+0x1ad` = EnableLookAway, 12 tabelas de resolução, `138d00`/`11c6c0`/`39f20`, `155140`. |
| `~/workspace/nvidia-broadcast/rodada36/R36-C_loader_superres.md` (27.621 B, 239 linhas) | Parte C — prefixo do loader, wrappers `0x5e370`/`0x4f4b0`, máquina de estados `0x57110`, tabelas × RVAs, DLLs fechados, `0x5b170` refutado, mapa chave→tamanho, app sem QualityLevel. |
| `~/workspace/nvidia-broadcast/rodada36/ghidra/` | Saídas Ghidra: `decompiled_r36a_facedetect.txt`, `decompiled_r36a_upscale_callers.txt`, `decompiled_r36b_batch1/2/3.txt` + 5 logs de análise. |
| Projetos Ghidra | `~/workspace/ghidra_proj_r36a` e `~/workspace/ghidra_proj_r36b` (cópias próprias; o projecto partilhado `ghidra_proj_r33` não foi tocado). |
| `inspecao-broadcast/INDICE_ITENS_RESOLVIDOS.md` | Actualizado: itens 120–140, correcções C21–C30 (item 114 anotado com C22), próximos números a partir de 141/C31. |
| Mestres (as 4, nas duas pastas) | `PLANO_MESTRE.md` §7.38, `BROADCAST_ANALISE.md` §10.55, `MAPEAMENTO_COMPLETO.md` §4.38, `PIPELINE_BROADCAST.md` (nota da rodada 36); C21–C30 aplicadas nos trechos antigos que corrigem (§7.37/§4.37 e item 114 do índice); regra absoluta nova (Silvio, ~21:09 — nunca perguntar se continua) registada no PLANO §12; itens v0.4 94–97 (PLANO §7.3) e 117–120 (MAPA §5). Todos os pares md5-idênticos. |

## 8. Resumo da rodada

- **Itens resolvidos:** 120–140 (21 itens) — FaceTrack `+0x648`
  (Upscale), chamadores dos slots 8/14 do FaceTrack, slot 7 sem
  chamador directo, FaceDetect completo (vtable, slot 1, slot 2 com
  `Temporal = 1`, Run com binding do array de caixas), `+0x1ad` =
  `EnableLookAway`, 12 tabelas de resolução, `138d00` insert-em-massa,
  `11c6c0` carregador do NvCVImage, `39f20` = ProcessMediaFile,
  prefixo do loader isolado, caminho final `ui\` com discrepância,
  wrappers `0x5e370`/`0x4f4b0`, máquina de estados `0x57110` completa,
  tabelas do `.node` × RVAs negativo, DLLs não verificados fechados,
  `0x5b170` refutado, mapa chave→tamanho do SetObject, app sem
  QualityLevel.
- **Correcções:** C21–C30 (vtable do FaceDetect, `Temporal` é do
  FaceDetect, `155670` é `NvAR_SetU32`, D4 refutada, tabelas de
  resolução, `138d00` não compila, mapa nunca estendido em runtime,
  `0xfec0` é stub, prefixo isolado, caminho final `ui\`).
- **8 DESCONHECIDOS: INALTERADOS — 3 resolvidos, 5 parciais, 0
  desconhecidos.**
- **Pendentes para a 37:** R37-1 a R37-7 (§6).
- **GitHub:** nada desta rodada foi subido ainda (rodadas 33–36
  locais; HEAD continua `4fb6620`) — o upload fica a cargo do
  agente principal, por decisão do Silvio (~20:09: foco só na
  extracção, outros requisitos depois).
