# Inspeção do NVIDIA Broadcast — Rodada 33

**Data:** 2026-12-04 (início 19:47 -03)
**Status: CONCLUÍDA** — 2026-12-04 ~20:05 (-03). Documentada em tempo real, edição por edição.
**Objetivo da rodada:** continuar de onde a rodada 32 parou, sem refazer o
que já foi feito. Ângulos (§5 da rodada 32, nesta ordem): (1) o escritor
do `+0x58` do AIGS (P1); (2) os nomes das 4 chamadoras de 2º nível do
`115280` — `24290`, `278c0`, `45ef0`, `33a40` (P2); (3) a tabela de
thunks em VA `0x1802867d5` (P3); (4) a semântica do "Mode" do
GreenScreen, byte `+0x1d8` (P4); (5) os nomes dos stubs lazy
`11e750`, `11e390`, `11e220`, `11e2d0`, `11e170`, `11dce0`, `11e690`,
`11dc30`, `11ded0` (P5). (6) Verificação do instalador baixado.
**Fonte principal: o executável.** Internet só como complemento.
**Regras mantidas:** FOCO 100% nos olhos (Eye Contact ao vivo, CPU,
Windows 10/11, PC do Tonny: Xeon E5-2630 v3, 16 GB RAM, AMD RX 580 8 GB,
sem RTX, sem NPU, meta <33 ms/quadro via OBS Virtual Camera) — MAS
nada que aparecer junto com o programa é descartado: tudo que for
encontrado no caminho (cor, áudio, fundo, enquadramento, luz,
SuperResolution, telemetria, arquivos, qualquer detalhe) é bônus e
fica registrado na seção "Bônus — achados laterais (fora dos olhos)"
(§3.10), mesmo que não resolva um item dos olhos. REGRA BLOQUEADA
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
2026-12-04 05:40). Regra mestre: loop de 100 rodadas — esta é a 33ª.
**NOTA DESTA RODADA (subagente, 2026-12-04):** esta rodada foi executada
neste servidor SEM os projetos Ghidra nem o cache `~/.cache/bc*` das
rodadas anteriores (não estão neste servidor — lacuna registrada em §1).
Por isso a rodada 33 usa `objdump` + `strings` + Python + Craft Anything
CLI v0.6.1 em modo Clean Room (padrão) como ferramentas principais, e
NÃO usa Ghidra. Nenhum conteúdo dos caches/projetos anteriores foi
inventado: tudo que esta rodada afirma foi relido neste servidor, no
instalador baixado e verificado (§0.1/§3.0).
**Documentação em tempo real:** este arquivo é atualizado edição por
edição.

## 0. Verificação de abertura — os mestres estão íntegros

**Conferência no início da rodada:** `BROADCAST_ANALISE.md` tinha 7.588
linhas, `MAPEAMENTO_COMPLETO.md` 3.896, `PLANO_MESTRE.md` 2.880, e a
rodada 32 tem 610 linhas. **Correção durante a rodada (housekeeping,
agente paralelo da rodada 33, ~19:56, documentada em
`inspecao-broadcast/CORRECAO_SINCRONIZACAO_MESTRES.md`):** as cópias
dos mestres em `inspecao-broadcast/` estavam paradas na rodada 31 e
as de `projeto-contato-visual/` já estavam na 32 (causa: commits
`fc7bd51`/`ba13f3e`/`f10b2e0` atualizaram só as cópias do projeto).
Corrigido copiando as cópias mais novas (projeto) por cima das
paradas — verificado agora: os 4 pares estão md5-idênticos
(`BROADCAST_ANALISE.md` 7.673 linhas, `MAPEAMENTO_COMPLETO.md`
3.974, `PLANO_MESTRE.md` 2.936, `PIPELINE_BROADCAST.md` 562).
Regra daqui em diante (registrada na correção): atualizar as duas
cópias e conferir o md5 antes de subir ao GitHub. Os mestres NÃO
foram editados por ESTA rodada de inspeção (ver §7: só a anotação do
que mudaria neles).

## 0.1 Verificação do instalador baixado [EXE] — RESOLVIDO

**Arquivo:** `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`
— 198.199.864 bytes (190M), SHA256
`c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`
(reconferido nesta rodada, igual ao registrado), `file`: PE32 executable
(GUI) Intel 80386, for MS Windows, 4 sections.
**O instalador NÃO é o programa:** é o `PackageLauncher.exe` da NVIDIA
(FileVersion 1.0.14.0, "NVIDIA Package Launcher", Copyright 2011–2024,
`OriginalFilename: PackageLauncher.exe`, `PrivateBuild: Feb 07, 2024`,
linker 14.29, timestamp 2024-02-07 13:50:50, PE32 32 bits, ImageBase
`0x400000`, entry `0x6b529`, Subsystem Windows GUI, DllCharacteristics
`0x8100` NX_COMPAT + TERMINAL_SERVICE_AWARE). Por dentro ele é um
**7-Zip SFX** ("SFX module version: 1.4.1", "7-Zip version: November 18,
2010", strings `7z SFX`, `Using self-extracting archive`): um payload
7z sólido de 197.152.712 bytes (método LZMA2:26 LZMA:20 BCJ2, 2 blocos),
offset 1.036.800 no arquivo.
**Inventário do payload (só nomes/tamanhos, `7z l -slt`,
`~/workspace/nvidia-broadcast/rodada33/installer_inventory.txt`,
2.898 linhas):** 286 entradas, 266 arquivos não vazios, ~734 MB
descompactados (931.057.975 bytes contando a entrada-contêiner `[0]`
de 197.152.712 — o total sem ela é 733.905.263). **Nenhum peso de
modelo no instalador:** nenhum arquivo `.trtpkg`/`.onnx`/`.pt`/
`.engine` — só `common_config.bin` (452 B) e `global_config.bin`
(24.576 B) em `NvMaxineClient/nv/`, mais `snapshot_blob.bin` /
`v8_context_snapshot.bin` do app Electron. Os modelos são OTA
(confirma o que as rodadas anteriores já diziam).
**O Core é o mesmo das rodadas anteriores:** `NvMaxineClient/nv/
NvBroadcastCore.dll`, 3.209.328 bytes, CRC 62A3E989, modificado
2026-10-06 20:08:09 — exatamente o tamanho do PLANO_MESTRE. Extraído
SÓ ele para análise (`7z x`, `rodada33/core/NvMaxineClient/nv/
NvBroadcastCore.dll`, SHA256
`f0963aecbd452f79c7787cc7ddee09e473cc9a6b4f432d9c1ce0cb9d0020908f`):
PE32+ DLL x86-64, 8 seções, ImageBase `0x180000000`, timestamp
2026-10-06 19:46:46, SizeOfImage `0x33c000`, DllCharacteristics
`0x160` (HIGH_ENTROPY_VA + DYNAMIC_BASE + NX_COMPAT — sem GUARD_CF),
diretório de Load Config PRESENTE (entrada `a`, RVA `0x266a50`,
0x138 bytes — ver §3.6, correção em aberto à §3.5 da 32).
**Nada instalado, nada rodado, nenhum peso extraído.**

## 1. Ferramentas testadas — funcionou / não funcionou / por quê

| Ferramenta | Resultado | Detalhe |
|---|---|---|
| Craft Anything CLI v0.6.1 (`craft-anything-cli`, `~/workspace/craft-anything-install/craft-anything-0.6.1-linux-x86_64/bin/`) | FUNCIONOU EM PARTE | `doctor` healthy:true (binary ok, objdump ok, MCP self-test ok, 30 tools; sem backend de IA; Ghidra/Java/Chromium opcionais ausentes). Em modo Clean Room (padrão, como pedido): `core-session-show` funciona (`clean_room: true`, `analysis_mode: clean-room`); `core-target-open` e `core-archive-show` no instalador são RECUSADOS pelo Clean Room ("This looks inside the original (its code, files or page source), which Clean room never does" — remediation: `--deep`). Ou seja: em Clean Room o Craft não inspeciona código/arquivo do original — a inspeção profunda desta rodada é feita com `objdump`/`strings`/Python, e o Craft fica registrado como ferramenta de sessão. NÃO foi usado `--deep` (o pedido era Clean Room; mudar o modo mudaria a garantia clean-room do rebuild — fica para decisão do Tonny). |
| `objdump` (binutils) | FUNCIONOU | `core_dis.txt` regenerado neste servidor (577.528 linhas, 577.520 instruções indexadas — EXATAMENTE o mesmo total do `~/.cache/bc11/core_dis.txt` da 32, o que confirma que o DLL é o mesmo build). Seções: `.text` VA `0x1000` (0x2277dc), `.rdata` `0x229000`, `.data` `0x2ac000`, `.pdata` `0x2dd000` (0xfb58, 5.362 funções), `.nv_fatb` `0x2ed000`, `.rsrc`, `.reloc`. Slices por função em `rodada33/slices/`. |
| Python 3.12 (script próprio, `struct`) | FUNCIONOU | Parse do `.pdata` (5.362 funções, tamanhos exatos), parse das seções PE, leitura de strings/GUIDs por VA no DLL, busca de bytes (RVA32) no arquivo inteiro. |
| `strings` + `7z` 23.01 | FUNCIONOU | `7z` instalado via apt nesta rodada (`p7zip-full`); inventário do instalador (§0.1) e extração só do `NvBroadcastCore.dll`. `strings` para as strings de erro dos stubs lazy (§3.5). |
| Ghidra 12.2 + JDK 25 | INSTALADO DURANTE A RODADA (agente paralelo de setup, ~20:02) | No início da rodada não havia Ghidra neste servidor (projetos `~/workspace/ghidra_proj_r32/` e cache `~/.cache/bc*` ausentes — lacuna registrada). Durante a rodada, o agente paralelo de setup instalou OpenJDK 25.0.5.1 + Ghidra 12.2 em `~/workspace/ghidra/ghidra_12.2_PUBLIC/` (1,4 GB), criou o projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33` (47 MB) e analisou o `NvBroadcastCore.dll` em modo headless em 4m02s (smoke test 4/4 MATCH com a 32: Blur `13cc50`/`13ca80`, AIGS `13cc40`/`13ca70`). Documentado em `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md`. Esta rodada de inspeção continuou usando `objdump`/assembly como fonte principal e só usou o Ghidra para conferir a correção do §3.8 — que foi **confirmada no assembly** antes de entrar no relatório, não copiada do descompilado. |

## 2. Metodologia desta rodada

1. Verificar o instalador primeiro (§0.1) e confirmar que o Core é o
   mesmo build das rodadas anteriores (mesmo tamanho, mesmo total de
   linhas do `objdump`, mesmos endereços).
2. Registrar cada achado neste arquivo imediatamente (tempo real).
3. Ler as funções-alvo no assembly do `objdump` (slices por função,
   com tamanhos exatos do `.pdata`), sem confiar em memória de
   descompilado anterior: quando o assembly contradiz a 32, a correção
   vai para §4.
4. Quando uma string/GUID é citada, ela é lida no DLL neste servidor
   (VA + bytes), não copiada de rodada anterior sem conferir.
5. Internet só como complemento (P4, via subagente de pesquisa, e
   checagem própria do documento principal); o executável decide.
6. Tudo que aparecer no caminho e não for dos olhos vai para §3.10
   (Bônus), com evidência e ponto de retorno — nada é descartado.

## 3. Achados novos (com evidência)

### 3.1 P1 — o escritor do `+0x58` do AIGS [EXE] — RESOLVIDO (item 59)

**Resposta curta:** o `+0x58` (Dst) é escrito pelo **ligador do grafo por
quadro**, em dois lugares — `1453e0` (0x1458b0) e `149c80` (0x14a349 e
0x14b06c/0x14b080) — a partir das entradas de ligação de 0x18 bytes
(`+0` = Src, `+8` = Dst, `+0x10` = byte de flag). O `+0x50` (Src) tem
ainda mais dois escritores de reserva (`147700` e `1478c0`). Nenhum dos
quatro candidatos da tarefa (`153020`, `151410`, `12d360`, `13c720`)
escreve `+0x50`/`+0x58` de um nó — verificado função por função abaixo.

**O ligador `1453e0` (4.198 B, `rodada33/slices/cand_1453e0.txt`):**
percorre o vetor de nós e a tabela de ligações (entradas de 0x18 bytes,
`r10` avança de 0x18 em 0x18; o nó é `(%r8,%rdi,8)`). Para cada nó
(`%rax`), se a entrada for válida (entrada `+8` ≠ 0, `+0x20` dela ≠ 0,
entrada `+0` ≠ 0):
- `0x14588c: movb $0x1,0x11(%rax)` — liga o nó (é o mesmo byte que o
  executor `1478c0` testa antes de chamar o slot 6);
- `0x145890: movb $0x0,0x13(%rax)` — zera o byte que o executor testa;
- `0x1458a7: mov %r13,0x50(%rax)` — **Src = entrada `+0`** (se o byte
  `+0x10` da entrada for 0 e a entrada `+0` for 0, mantém o valor
  anterior em `%r13`);
- `0x1458b0: mov %r13,0x58(%rax)` — **Dst = entrada `+8`**.
Depois chama `13d560` e o roteador `144d80` para o nó, e marca o nó
como feito. No caminho de erro (`0x1459a1`): `mov %r14,0x50(%rdx)` /
`mov %r14,0x58(%rdx)` com `%r14` = 0 — **Src = Dst = NULL**.
Chamadores do `1453e0` (4): `1467f7`, `146829`, `149672`, `1496af`
(`grep` em `core_dis.txt`).

**O Run de nível superior `149c80` (6.885 B, `slices/cand_149c80.txt`):**
é o Run por quadro do grafo — chama `1453e0` duas vezes (0x14bb67,
0x14bb98) e também liga os buffers ele mesmo:
- `0x14a340: mov %r13,0x50(%rbx)` e `0x14a349: mov %r13,0x58(%rbx)` —
  Src = entrada `+0`, Dst = entrada `+8`, logo depois de chamar o
  slot 9 (`*0x48`, "preparar/recriar") e o slot 4 (`13ca00`) do nó, e
  de copiar `+0x20` → `+0x28` e pôr `+0x11` = 1, `+0x13` = `%dil`;
- `0x14b05f: mov %r15,0x50(%rax)` e `0x14b06c: mov %r12,0x58(%rcx)`
  (ou `0x14b080: mov %rax,0x58(%rcx)` com `%rax` = `+0xa0(%r14)`) —
  **o encadeamento**: o Dst do nó atual (`0x14b073: mov 0x58(%rax),
  %r15`) vira a Src do próximo nó. É aqui que a cadeia Src→Dst entre
  efeitos é montada, quadro a quadro.

**Escritores de reserva do `+0x50` (só Src, nunca Dst):**
- `147700` (435 B, `slices/helper_147700.txt`, chamado SÓ de
  `1478c0:0x147cee`): resolve a Src do nó `i` — escreve `+0x50` em
  0x1477ce (da entrada seguinte `+8`), 0x14781a (da entrada), 0x147841
  (do argumento `r8` do executor, nó 0) e 0x147857 (da imagem
  encadeada `%r11`).
- `1478c0` (1.708 B, executor): `0x147d55: mov %r12,0x50(%rdi)` — só
  para o nó 0 (`%r15` == 0), só se o byte `+0x13` for 0 e `+0x50`
  estiver 0; `%r12` é o 3º argumento do executor (a Src de entrada).
  **Correção à rodada 32 §3.3:** a 32 disse que o executor "não
  escreve +0x50/+0x58 (zero ocorrências)" — errado para o `+0x50`:
  há exatamente uma escrita, em 0x147d55. Para o `+0x58` a 32 estava
  certa: o executor só LÊ `+0x58` (0x147e2f), nunca escreve.

**Os quatro candidatos da tarefa — por que NÃO são escritores:**
- `153020` (738 B): insere um registro de 0x28 bytes num mapa hash
  (`+0xb8` do `this`: capacidade `+0xc0`, máscara `+0xd0`, contador
  `+0xd8`; campos do registro `+0`/`+8`/`+0x10`/`+0x14`/`+0x18`/
  `+0x1c`/`+0x20`); chama `153ca0` (validação) e registra log
  `"[OFEFCT] "` (0x18022a7f8) + `"Frame-gen pipeline: queue full
  (worker behind), dropping oldest queued frame"` (0x180248e80) —
  é um **inseridor de mapa da fila do frame-gen**, não um ligador de
  nó. Nenhuma escrita em `+0x50`/`+0x58` de nó (só `0x50(%rsp)`,
  pilha).
- `151410` (930 B): o Run por quadro do **processador do frame-gen**:
  lê o descritor do quadro (`+0` largura, `+4` altura, `+0xc`,
  `+0x10`, `+0x14`, `+0x17`), guarda o tamanho em `this+0x1c4`…
  `+0x1d4`, o multiplicador (2–4) em `+0x1a8` e o outro parâmetro em
  `+0x1ac`, despacha os slots da vtable (`*0x28`, `*0x8`, `*0x10`,
  `*0x30`), chama `152800` e `150740`, e um callback `*%r13` por
  quadro gerado (timestamp em `+0x1b8`). Não escreve `+0x50`/`+0x58`
  de nó.
- `12d360` (1.698 B): o alimentador de quadros — chama `1286a0` (a
  janela deslizante, 2×, com o buffer em `+0x138`/`+0x1d8` do `this`),
  `128420`, `134470`, `1389b0`, `125670`, `129cf0`, `125b70`,
  `125bf0`, `134a10`, `12ae30`, `125b10`, `125690`, `133b20`. Só
  escreve `0x50(%rsp)` (pilha). Não escreve `+0x50`/`+0x58` de nó.
  Chamador dele: só `125948` (dentro de `125670`? — verificado: o
  `call 0x18012d360` está em 0x125948; e `153020` é chamado de
  `125753`).
- `13c720` (69 B): removedor de mapa — `rcx+0xf0` é um mapa, chama
  `138a00` (busca pela chave em `%rdx`) e, se achou, `007f00`
  (destruir o elemento). Chamado 3× de dentro do roteador `144d80`
  (0x144eaf, 0x1450a7, 0x1451cf). Não escreve `+0x50`/`+0x58`.

**Como o `+0x58` foi achado (método):** varredura de TODAS as
escritas `mov …,0x58(%reg)` no `core_dis.txt` (389 ocorrências, a
maioria `movq $0xf`/`$0x7` = campos de `std::string`, descartadas),
agrupadas por função via `.pdata`; nas funções da região
0x130000–0x180000 sobraram 12 candidatas, e só `1453e0` e `149c80`
escrevem `+0x50`/`+0x58` com a semântica Src/Dst confirmada pelos
bytes `+0x11`/`+0x13` que o executor testa. `147f70` (1.337 B) também
escreve `+0x50`/`+0x58`, mas é uma lista encadeada (`mov %rbx,
0x50(%rcx)` / `mov %rcx,0x58(%rdx)`, 0x148413/0x148428/0x14843c) —
  ponteiros próximo/anterior, não Src/Dst — chamado de `140a14` e
  `14161a`. Fica registrado para não confundir.

**O que isto muda para os olhos:** o Dst de cada nó (inclusive do
GazeWarp) é decidido por quadro pelo grafo, não pelo efeito — ou
seja, no nosso v0.4 o equivalente é o "ligador" que passa o buffer de
saída de um estágio como entrada do próximo. Ver §3.7 (itens v0.4).

### 3.2 P2 — os nomes das 4 chamadoras de 2º nível do `115280` [EXE] — RESOLVIDO EM PARTE (itens 60–63, com 2 correções à rodada 32)

**O que é o `115280` (60 B, `slices/destr_115280.txt`):** um
destruidor+liberação — `mov (%rcx),%rbx` (se ≠ 0: `call 115130`, o
destruidor; `mov $0x928,%edx; call 1b2e84`, o `free`; `movq $0,(%rdi)`).
Ou seja: destrói e libera um objeto de **0x928 bytes** (2.344 bytes).

**Chamadores diretos do `115280` (1º nível, 6 pontos de chamada,
4 funções — `grep "call 0x180115280"` em `core_dis.txt`):**
- `76d80` (46 B): libera o objeto apontado por `*this` (`mov (%rcx),
  %rbx` → `115280` → `free` com `edx` = 8). Zero chamadores diretos
  no DLL — provavelmente caminho COM/Release (ver abaixo).
- `77742` (659 B): destruidor de um objeto com contagem de referência
  — `lock xadd -1` em `+0x7d8`, e se chegar a 0 chama os slots 0 e 1
  da vtable (`* (%rax)` e `*0x8(%rax)`); destrói strings em `+0x770`/
  `+0x700`/`+0x6a8`/`+0x540`/`+0x4e8` (via `1bacd4`), libera dois
  objetos de 0x420 bytes em `+0x758`/`+0x750` (via `76f30`), e chama
  o `115280` duas vezes (0x7781a, 0x7792c). Zero chamadores diretos.
- `7a790` (58 B): libera o membro em `this+0x338` (`mov 0x338(%rcx),
  %rbx; movq $0,0x338(%rcx)` → `115280` → `free`). Chamadores: `278c0`
  (0x27972) e `45f50` (0x46347).
- `7e120` (1.879 B): **`initVideoProcessorOffline`** — o nome está
  provado pelas próprias strings de log que ele emite:
  `"initVideoProcessorOffline failed : "` (0x180234c60) e
  `"setEffectCombinations failed : "` (0x180234c88). Chama o `115280`
  duas vezes (0x7e283, 0x7e295), nos caminhos de falha. Chamador:
  `33a40` (0x33b44).

**2º nível (corrigido — os nomes provados pelas strings de log que
cada função emite, padrão "a função registra o próprio nome"):**
- `33a40` (2.682 B) = **`InitLocalProcessorOffline`** — item 60.
  Strings (lidas no DLL nesta rodada): `"InitLocalProcessorOffline:
  video processor initialized with "` + `" effect(s)"`,
  `"InitLocalProcessorOffline: no video effects requested, bypassing
  offline video processor (decoded frames will …"`,
  `"InitLocalProcessorOffline: source has no video stream, skipping
  video processor init"`, `"InitLocalProcessorOffline: audio
  processor initialized"`, `"InitLocalProcessorOffline:
  initAudioProcessorOffline failed: "` + `" -- audio will pass
  through unchanged"`, `"InitLocalProcessorOffline: cancel requested
  before StartPipeline -- rolling back"`, `"InitLocalProcessorOffline:
  starting pipeline"`, `"Offline mode init time: …ms (videoInit=…ms
  audioInit=…ms startPipeline=…ms"`, `"InitLocalProcessorOffline:
  pipeline started; wall-clock since ProcessMediaFile entry="`.
  Chama `7e120` (0x33b44), `278c0` 3× (rollback), `7a670`, `7d390`,
  `25080`, `23170`, `22260`. Zero chamadores diretos no DLL (entrada
  via vtable/COM, fora do DLL — ver nota abaixo).
- `278c0` (392 B) = **rollback do `InitLocalProcessorOffline`** —
  item 61. Strings: `"InitLocalProcessorOffline: "` (0x18022d2c8) e
  `"InitLocalProcessorOffline rollback complete -- in-progress flag
  cleared"` (0x18022d2f0). Zera o flag em `+0xf568` e os bytes
  `+0xf572`…`+0xf575` (4× `xchg %al`), chama `1e0bd0` (em
  `this+0x2d08`), `7a790`, `7a670`, `737a0`, `3e180`, `2bbb0`.
  Chamadores: `33a40` 3× (0x33bd3, 0x34099, 0x341cb).
- `45f50` (1.564 B) = **`StopProcessMediaFile`** — item 62. Strings:
  `"StopProcessMediaFile: in-progress flag set with no pipeline
  handle -- reclaiming it"`, `"StopProcessMediaFile called with no
  media file processing pipeline in progress -- no-op"`,
  `"StopProcessMediaFile: StopPipeline failed: "`,
  `"StopProcessMediaFile: run ended with status "`,
  `"StopProcessMediaFile: GetPipelineStats failed: "`,
  `"StopProcessMediaFile: DeletePipeline failed: "`,
  `"StopProcessMediaFile: live-pipeline passthrough released, pipeline
  no longer in progress"`. Chama `7a790` (0x46347), `7a670`,
  `737a0`, `3e180`, `42c00`, `43280`. Chamadores: `46bc5`, `5cdb8`.
- `24290` (2.225 B) = **NÃO é chamadora do `115280`** — item 63
  (correção). É um destruidor/limpeza do objeto principal: libera
  `+0x30a0` e `+0x2f10`, trava o mutex em `+0xf070`, percorre o array
  em `+0x3020` (passo 0x50, chama `6a980` 2× por entrada e libera o
  campo `+0x40`), 21× `1bacd4` (destruir string) e 19× `1b2e84`
  (free). Nenhuma string no corpo, nenhum chamador direto, nenhuma
  entrada em vtable (varredura de qwords no `.rdata`) — **nome
  DESCONHECIDO**; o que o resolveria seria o símbolo (o binário é
  stripped) ou a vtable do objeto principal, que não está neste DLL.
- `45ef0` (85 B) = **NÃO é chamadora do `115280`** — é um ajudante
  com trava: chama `2e520`, trava o mutex em `(%rax)+0x2ba8`
  (`1bad18`), chama `1e0bd0`, destrava (`1bad78`). Chamador único:
  `5ffbd`. **Nome DESCONHECIDO**; papel: acessador guardado por
  mutex (o que faz exatamente o `1e0bd0` ali dentro não foi
  verificado — fica como pendente fino, ver §5).

**Correções à rodada 32 (§3.0/§3.4):**
- C4 — `45ef0` NÃO tem 1.564 B: tem **85 B**. A função de 1.564 B é
  a vizinha **`45f50`** (0x45f50–0x4656c), e é ELA que chama o
  `7a790` em 0x46347. A 32 fundiu as duas funções adjacentes.
- C5 — o ponto de chamada 0x24a67 dentro de `24290` chama **`774e0`
  (610 B)**, não o `7a790`: o `774e0` é um ajudante de destruição de
  membro (libera o sub-objeto em `this+0x890`, 4 strings em
  `+0x28`/`+0x30`/`+0x38`/`+0x40` via `76db0`, e vetores em
  `+0x878`/`+0x860`). Logo o `24290` NÃO está na cadeia do `115280`.
- C6 — o ponto 0x33b44 dentro de `33a40` chama **`7e120`**, não o
  `7a790` — a cadeia do `33a40` passa pelo `initVideoProcessorOffline`.
- C7 — os chamadores de 1º nível do `115280` são 4 funções, não 1:
  além do `7a790`, há o `76d80`, o `77742` e o `7e120` (6 pontos de
  chamada no total). A 32 só tinha rastreado o ramo do `7a790`.

**Nota sobre "zero chamadores diretos":** `76d80`, `77742`, `33a40` e
`24290` não têm nenhum `call` direto no DLL, e nenhum deles aparece
como qword em nenhuma vtable do `.rdata` nem na tabela de exportação
(38 exportações, RVAs `115030`/`115080`/`1150b0`/`115270`/`1152c0`/
`6840`/…/`11db90`/`2ad6e4` — nomes `NvCVImage`, `NVMXNCLT_*`,
`NVAFXPLUGINAPI_*`). O mais provável é que sejam alcançados por
vtable de objetos COM cujas tabelas vivem em outro módulo (o
`NVIDIA Broadcast.exe` ou outro DLL) ou por ponteiro de função
guardado em `.data`. Sem o outro módulo, o ponto exato de entrada é
DESCONHECIDO — fica como pendente (§5, item R34-2).

### 3.3 P3 — a tabela de thunks em VA `0x1802867d5` [EXE] — NÃO CONFIRMADO (fica pendente)

**Resultado: a "tabela de thunks" NÃO foi encontrada neste DLL.**
Verificações feitas nesta rodada, todas negativas:
- **Nenhuma referência no código:** `grep` por `0x1802867d5` no
  `core_dis.txt` inteiro: zero ocorrências. Nem `lea`, nem `call`,
  nem `jmp` para esse VA — e nem para a faixa vizinha
  `0x180286000`–`0x180287fff` (zero ocorrências).
- **Nenhum RVA32:** busca dos bytes `d5 67 82 00` (o RVA32
  little-endian de `0x0002867d5`) no arquivo inteiro do DLL: zero
  ocorrências.
- **Nenhuma relocação:** das 3.316 entradas de relocação do `.reloc`
  (VA `0x33a000`, arquivo `0x30b400`), nenhuma cai na faixa
  `0x286000`–`0x288000`.
- **O conteúdo do VA não parece thunk:** o VA `0x1802867d5` cai no
  meio do `.rdata` (arquivo `0x2853d5`), numa região de dados densos
  e empacotados (padrões repetidos como `0f 34 07 00 0f 32 0b 70
  02 f1 1d 00 … 28 68 …`, valores de 16 bits como `0x2868`/`0x2869`/
  `0x2841`). Lidos como 48 qwords, os "registros" são lixo
  (`0x0500020521002867`, `0x110007d0c0000734`, …) — não são ponteiros
  para código (nenhum aponta para o `.text`) nem instruções `jmp`.
  Uma tabela de thunks teria ou ponteiros válidos para o `.text` ou
  `jmp` — não há nenhum dos dois aqui.
**Conclusão:** o endereço `0x1802867d5` da rodada 32 não tem
referenciador neste DLL. Hipóteses (não provadas): (a) o endereço
veio de outro módulo (o `NVIDIA Broadcast.exe`, o `NvBroadcastMCP.exe`
ou outro DLL) e não do Core; (b) leitura errada no Ghidra da 32
(um endereço de tabela de outro contexto). **Nome da estrutura:
DESCONHECIDO; a existência da tabela neste DLL: NÃO CONFIRMADA.**
O que resolveria: a fonte exata da 32 para esse VA (qual função o
referenciava), ou a mesma busca nos outros módulos do instalador
(`NvBroadcastMCP.exe`, `NVIDIA Broadcast.exe` — ver §5, item R34-3).

### 3.4 P4 — a semântica do "Mode" do GreenScreen, byte `+0x1d8` [EXE + DOC] — RESOLVIDO (item 64)

**Resposta: é um enum de 4 valores no SDK público, mas neste
call site do Broadcast só 0 e 1 chegam ao NvVFX — o byte `+0x1d8`
funciona como um liga/desliga Qualidade/Performance.**

**O documento público (conferido nesta rodada, [DOC]):**
`https://docs.nvidia.com/maxine/vfx/latest/API/Reference/TypeDefinitions.html`
(rastreado 2026-12-04 22:50 UTC), seção `NVVFX_MODE` "Mode":
> "For AI Green Screen, the values are as follows: 0: Quality mode
> with chairs segmented as the foreground; 1: Performance mode with
> chairs segmented as the foreground; 2: Quality mode with chairs
> segmented as the background; 3: Performance mode with chairs
> segmented as the background"
Ou seja: bit 0 = Qualidade (0) vs Performance (1); bit 1 = cadeira
segmentada como primeiro plano (0) vs fundo (1). O modo 0 é o padrão
("gives the highest quality result", página do filtro AI Green Screen
do mesmo guia). O mesmo documento confirma de passagem os seletores
que o slot 6 usa: `NVVFX_INPUT_IMAGE_0` "SrcImage0" e
`NVVFX_OUTPUT_IMAGE_0` "DstImage0" (o que fecha com §3.1: Src/Dst
são os dois únicos buffers do efeito), e o seletor
`NVVFX_FX_VIDEO_FRAME_GENERATION` "VideoFrameGeneration" (o frame-gen
do §3.1). Pesquisa complementar (subagente de pesquisa desta rodada):
o mesmo quadro 0–3 aparece nas versões 1.1.0 e 1.0.0 do guia, e o guia
v0.7.2 (jan/2023) listava só os modos 0/1 — os modos 2/3 (cadeira
como fundo) foram acrescentados depois.

**O executável (a fonte que decide, [EXE]):** no slot 2 do AIGS
(`158620`), a chamada é:
```
0x158c1d: xor %edi,%edi
0x158c1f: mov %edi,%r8d
0x158c22: cmp %dil,0x1d8(%rsi)      ; byte +0x1d8 do nó
0x158c29: setne %r8b                ; r8 = (byte != 0) ? 1 : 0
0x158c2d: lea "Mode" (0x180248ab8),%rdx
0x158c34: mov 0x180(%rsi),%rcx      ; handle NvVFX
0x158c3b: call 0x18011e750           ; stub lazy = NvVFX_SetU32
```
O `setne` **booleaniza** o byte: qualquer valor diferente de 0 vira
exatamente 1. Portanto, por este caminho, só existem **Mode 0
(Quality, cadeira no primeiro plano) e Mode 1 (Performance, cadeira
no primeiro plano)** — os modos 2/3 (cadeira como fundo) são
inalcançáveis a partir daqui. A mensagem de erro desse caminho é o
template em `.rdata` 0x1802494e8: `"Error setting the mode"` (copiado
em 0x158c63 e registrado via `13f3f0` com o nome `"GreenScreen"`,
0x180244b80). Não há checagem de faixa (`> 3` ou `> 1`) antes da
chamada — nada no código revela o domínio assumido pelo autor além
do `!= 0`.
**Os outros usos da mesma string "Mode" (0x180248ab8):** o literal é
compartilhado (string internada) por 3 efeitos — o AIGS (slot 2,
0x158c2d, acima), o **frame-gen** (função `14e590`, 6.472 B; chamadas
ao stub `11e750` em 0x14f1cc/0x14f3a6/0x14f590/0x14f98e/0x1504aa/
0x151e0e — vizinhas às strings `"InputWidth"`, `"InputHeight"`,
`"DstImage0"`, `"FrameMultiplier"`, `"SrcImage0"`, `"SrcImage1"`,
`"ShotChange"` da região 0x180248a48–0x180248ca8) e o **SuperRes**
(função `16ac60`, 5.695 B; `11e750` em 0x16b1ef/0x16bcb7/0x16be8e) —
mais um 12º chamador em 0x170026. Cada efeito tem o seu próprio
significado de "Mode" (no SuperRes é 0 = Quality, 1 = Performance,
sem eixo de cadeira, segundo o mesmo documento): **não generalizar
o significado do AIGS para os outros efeitos.** Quantos valores cada
um dos outros dois passa (booleanizado ou não) não foi verificado
nesta rodada — fica como pendente fino (§5, R34-4).
**Registro final do byte:** `+0x1d8` do nó AIGS = seletor de Mode do
GreenScreen, booleanizado no call site — **0 = Quality (cadeira em
primeiro plano, padrão), diferente de 0 = Performance (cadeira em
primeiro plano)**; valores 2/3 definidos pelo SDK mas inalcançáveis
neste build por este caminho.

### 3.5 P5 — os nomes dos stubs lazy [EXE] — RESOLVIDO (itens 65–73)

**Método (o mesmo da 32):** cada stub é um thunk de delay-load — na
primeira chamada ele resolve o ponteiro com `11cac0` (pega o handle
do módulo) + `GetProcAddress` (via IAT `0x1802291e8`) passando o nome
da função como string em `.rdata`, guarda o ponteiro num slot global
(0x1802c45xx) e dá `jmp *%rax` (tail-call). O nome está na instrução
`lea …(%rip),%rdx` no fim de cada stub — lido no DLL nesta rodada.
A tabela completa de nomes NvVFX/NvCVImage do DLL está em
`.rdata` 0x180244900–0x180244ac0 (20 nomes — ver §3.10, bônus B9).

| Stub | Nome provado | String (VA) | Chamadores | Papel confirmado |
|---|---|---|---|---|
| `11e750` | **NvVFX_SetU32** | 0x1802449a8 | 12 | o "Mode" do §3.4, e os demais U32 |
| `11e390` | **NvVFX_SetF32** | 0x1802449b8 | 8 | floats (ex.: Strength do Blur) |
| `11e220` | **NvVFX_Run** | 0x180244a20 | 8 | o Run de cada slot 6 |
| `11e2d0` | **NvVFX_SetCudaStream** | 0x1802449f8 | 7 | stream CUDA, no slot 2 |
| `11e170` | **NvVFX_Load** | 0x180244a30 | 9 | carrega o modelo, no slot 2 |
| `11dce0` | **NvVFX_CreateEffect** | 0x180244978 | 8 | cria o handle, nos slots 1 (ex.: AIGS `158283`, frame-gen `150b3f`, `14de46`, `15cf4f`, `162883`, `16a4cf`, `16a819`, `16e9e3`) |
| `11e690` | **NvVFX_SetString** | 0x1802449e8 | 4 | strings, nos slots 2 (ex.: AIGS `15896d` — o ModelDir) |
| `11dc30` | **NvVFX_AllocateState** | 0x180244a70 | 4 | aloca o estado (slot 9 do AIGS, `1597f0`) |
| `11ded0` | **NvVFX_DeallocateState** | 0x180244a88 | 5 | libera o estado (slot 5 do AIGS `1585a9`, slot 9 `1597ba`) |

**Confirmações da 32 (re-checadas):** `11e450` = **NvVFX_SetImage**
(string 0x1802449c8, 22 chamadores — o Src/Dst do slot 6) e `11e510`
= **NvVFX_SetObject** (string 0x1802449d8, 2 chamadores). Os dois
estavam certos.
**Variante:** o `11e170` (Load) é o único stub com um caminho extra —
depois de resolver o ponteiro ele chama mais duas importações
(`*0x180229280` com o endereço 0x1802c4030, e `*0x1802291a8`) antes
do tail-jump; o que essas duas fazem não foi verificado (provável
cheque/log de erro do Load — fica como pendente fino, §5 R34-5).
**P5 fechado:** nenhum stub lazy da lista ficou sem nome.

### 3.6 Load Config do Core — correção à rodada 32 §3.5 [EXE] — RESOLVIDO (item 74)

**Correção C8:** a rodada 32 §3.5 disse que não havia diretório de
load-config — **havia, sim**. Lido o PE nesta rodada (`objdump -p` +
parse próprio do cabeçalho): o diretório de Load Configuration
existe (entrada `a` dos data directories, RVA `0x266a50`, tamanho
**312 bytes = 0x138**). Conteúdo lido:
- `SecurityCookie` = `0x1802ad708` — é a fonte do cookie de pilha
  que aparece no prólogo de praticamente todas as funções (`mov
  0x…(%rip),%rax # 0x1802ad708; xor %rsp,%rax`).
- `GuardCFCheckFunctionPointer` = `0x180229e60`,
  `GuardCFDispatchFunctionPointer` = `0x180229e70`,
  `GuardXFGCheckFunctionPointer` = `0x180229e68`,
  `GuardXFGDispatchFunctionPointer` = `0x180229e78`,
  `GuardXFGTableDispatchFunctionPointer` = `0x180229e80`,
  `GuardFlags` = `0x100`, `VolatileMetadataPointer` = `0x18026f244`
  — todos não-zero (apontam para slots do IAT em `.rdata`).
- **Mas:** `GuardCFFunctionTable` = 0, `GuardCFFunctionCount` = 0,
  e o `DllCharacteristics` é `0x160` (HIGH_ENTROPY_VA + DYNAMIC_BASE
  + NX_COMPAT) — **o bit GUARD_CF (0x4000) NÃO está ligado**.
**Conclusão:** a conclusão da 32 continua valendo em substância
(CFG não aplicado a este DLL — sem tabela de funções e sem o bit no
cabeçalho), mas o motivo não é "não há load config": o load config
existe e traz os ponteiros de guarda (boilerplate do linker), só não
traz a tabela nem o bit que ligaria a proteção. As seções do DLL
(re-lidas): `.text` VA `0x1000` (0x2277dc), `.rdata` `0x229000`,
`.data` `0x2ac000`, `.pdata` `0x2dd000` (0xfb58, 5.362 funções),
`.nv_fatb` `0x2ed000` (0x3f3e0 — a seção de fatbin CUDA, ver §3.10),
`.nvFatBi` `0x32d000`, `.rsrc` `0x32e000`, `.reloc` `0x33a000`
(3.316 entradas).

### 3.7 Checagem de lacuna dos olhos + itens v0.4 [EXE + DOC]

**Os 10 passos do pipeline de Eye Contact (PIPELINE_BROADCAST.md)
não mudaram nesta rodada:** o que a 33 trouxe para os olhos foi a
mecânica do grafo (§3.1: quem liga Src/Dst por quadro) e a tabela
NvVFX completa (§3.5/§3.10 R33-B1) — o caminho do GazeWarp em si
(slot 2 `1672a0`, slot 6 `168a60`, slot 5 `167230`) não foi
re-dissecado aqui; o deep dive paralelo desta rodada
(`OLHOS_GAZEWARP_RODADA33.md`, agente paralelo) cobre isso com 15
parâmetros NvAR e 17 funções NvVFX, e conclui que os maiores buracos
são velocidade (warp p90 72–76 ms vs meta <33 ms), normalização pela
pose e o teto generativo-vs-warp. **Esta rodada não resolveu nenhum
dos 8 DESCONHECIDOS dos olhos diretamente** — ver §4.
**Novos itens v0.4 para o `projeto-contato-visual` (por ganho no Xeon
do Tonny, maior primeiro):**
- V0.4-1 (do §3.1): **um "ligador" explícito Src→Dst por quadro** —
  hoje o v0.3.1 passa o quadro direto ao warp; o Broadcast separa
  "ligar os buffers" (1453e0/149c80) de "rodar o efeito" (slot 6) e
  de "resolver a Src" (147700). No nosso código isso vira uma função
  `bind_frame(src, dst)` chamada antes do `run`, com a regra "Dst do
  estágio anterior = Src do próximo" — sem isso, encadear detecção →
  warp → pós fica implícito e frágil. Ganho: arquitetura, não ms.
- V0.4-2 (do §3.5): **usar a mesma ordem de chamadas do slot 2 do
  AIGS como checklist de inicialização** — criar efeito → ModelDir →
  parâmetros (Mode/Strength) → CudaStream → Load → estado; e o slot 9
  (AllocateState) separado do slot 2. No nosso caso: separar
  "carregar modelo" de "alocar estado por resolução" — hoje está tudo
  junto no `iniciar.bat`/init.
- V0.4-3 (do §3.4): **o "Mode" como booleano de qualidade** — o
  Broadcast só usa Quality/Performance (0/1) no GreenScreen; para o
  nosso warp, um toggle qualidade/performance (ex.: resolução interna
  do warp 2× vs 1×) com o mesmo padrão "0 = qualidade, ≠0 =
  performance" é o controle mais barato de latência no Xeon.
- V0.4-4 (do §3.10 R33-B5): **o frame-gen como referência de
  interpolação temporal** — não para copiar (é CUDA e é outro efeito),
  mas como prova de que o Broadcast gera quadros intermediários quando
  o pipeline atrasa; no nosso caso, se um quadro estourar os 33 ms,
  repetir o último quadro é melhor que travar — registrar a decisão
  no `PLANO_MESTRE`.
- V0.4-5 (do §3.2): **o modo offline como referência de teste** —
  `InitLocalProcessorOffline`/`StopProcessMediaFile` mostram que o
  Broadcast processa arquivo de mídia com o mesmo grafo do ao vivo;
  para nós, isso valida o plano de testar o v0.3.1 primeiro em vídeo
  gravado (sem webcam) antes do ao vivo.

### 3.8 Correção ao Blur `13cc50` — o raio no caminho do sentinela [EXE] — RESOLVIDO (item 75)

**Achado do agente de setup do Ghidra, confirmado nesta rodada no
assembly:** na função `13cc50` (106 B, `slices/blur_13cc50.txt`), o
raio em `+0x130` só é escrito no caminho **não-sentinela**:
```
0x13cc56: movss 0x4(%rdx),%xmm0      ; force = registro+4
0x13cc5e: ucomiss -1.0f (0x18023208c),%xmm0
0x13cc65: jp 0x13cc73 ; jne 0x13cc73 ; se force == -1.0, vai para o sentinela
0x13cc69: movss 0.5f (0x18023e34c),%xmm0   ; sentinela: force = 0.5
0x13cc71: jmp 0x13cca6                     ; PULA o cálculo do raio
0x13cc73: ...clamp 0..1 (1df29a/1df2a0, teto 1.0f em 0x180232038)
0x13cc8e: mulss 14.0f (0x180247af8),%xmm1
0x13cc96: addss 1.0f,%xmm1
0x13cc9e: movss %xmm1,0x130(%rbx)          ; raio = force*14+1 — SÓ AQUI
0x13cca6: movss %xmm0,0x134(%rbx)          ; force — sempre escrito
0x13ccb0: movb $0x0,0x10(%rbx)
```
Constantes conferidas no DLL: `-1.0f` em 0x18023208c, `0.5f` em
0x18023e34c, `14.0f` em 0x180247af8, `1.0f` em 0x180232038.
**Correção C10 à rodada 32:** a 32 disse "radius = force×14+1 at
+0x130" como se valesse sempre. Não vale: **no caminho do sentinela
(force = −1.0 → 0.5), o `+0x130` NÃO é reescrito — mantém o valor
anterior** (o raio fica "velho" enquanto a força vai para 0.5).
Na prática: desligar o Blur com o sentinela não zera nem recalcula
o raio — o próximo quadro com força válida recalcula. É um detalhe
de comportamento, não um erro do programa, mas muda a leitura do
estado do nó depois de um sentinela.

### 3.10 Bônus — achados laterais (fora dos olhos)

**Nota:** o inventário bônus completo desta rodada foi feito pelo
agente paralelo em `inspecao-broadcast/INVENTARIO_BONUS.md` (B1–B11,
~20 confirmados, 7 desconhecidos) — o que segue aqui são os achados
laterais que **esta** rodada encontrou no caminho (numerados R33-B*,
para não colidir com os B1–B11 de lá), cada um com evidência e onde
se encaixa. Nada foi descartado.
- **R33-B1 — a tabela completa da API NvVFX/NvCVImage usada pelo
  Core [EXE]:** `.rdata` 0x180244900–0x180244ac0 traz os 20 nomes que
  os stubs lazy resolvem: `NvCVImage_Create`, `NvCVImage_Destroy`,
  `NvCVImage_Transfer`, `NvCVImage_Composite`,
  `NvCVImage_TransferRect`, `NvVFX_CreateEffect`,
  `NvVFX_DestroyEffect`, `NvVFX_SetU32`, `NvVFX_SetF32`,
  `NvVFX_SetImage`, `NvVFX_SetObject`, `NvVFX_SetString`,
  `NvVFX_SetCudaStream`, `NvVFX_GetU32`, `NvVFX_Run`, `NvVFX_Load`,
  `NvVFX_CudaStreamCreate`, `NvVFX_CudaStreamDestroy`,
  `NvVFX_AllocateState`, `NvVFX_DeallocateState`,
  `NvVFX_SetStateObjectHandleArray`, `NvCV_GetErrorStringFromCode`.
  Encaixe: é a superfície inteira que o Core usa do Maxine — qualquer
  efeito novo passa por esses nomes. (Os 9 stubs da §3.5 + os 2 da 32
  cobrem 11 deles; os demais — `CreateEffect`/`DestroyEffect`/
  `GetU32`/`CudaStreamCreate`/`Destroy`/`SetStateObjectHandleArray`/
  `GetErrorStringFromCode`/`NvCVImage_*` — são resolvidos por outros
  stubs fora da lista P5; fica como pendente fino R34-6.)
- **R33-B2 — o frame-gen tem o seu próprio jogo de parâmetros
  [EXE]:** strings vizinhas em 0x180248a48–0x180248ca8:
  `"InputWidth"`, `"InputHeight"`, `"Mode"`, `"DstImage0"`,
  `"FrameMultiplier"`, `"SrcImage0"`, `"SrcImage1"`, `"ShotChange"`,
  com erros `"Error setting frame-gen input width"`, `"Error setting
  frame-gen input height"`, `"Error setting frame-gen mode"`,
  `"Error setting frame-gen output image"`, `"Error setting frame-gen
  multiplier"`, `"Error setting frame-gen input image 0/1"`,
  `"Error setting frame-gen shot-change flag"`, `"Frame-gen advance
  before init"`, `"Error advancing frame-gen history buffer"`,
  `"Frame-gen uploadCurrent before init / null input"`,
  `"Frame-gen CPU staging buffer pitch mismatch"`,
  `"Frame-gen initialized: "`. Encaixe: o frame-gen é um efeito com
  **duas** entradas (SrcImage0/SrcImage1 = quadro atual e anterior)
  e um multiplicador de quadros (2–4, ver `151410` §3.1) — é a
  interpolação temporal do Broadcast. E há uma fila com trabalhador:
  `"Frame-gen pipeline: queue full (worker behind), dropping oldest
  queued frame"` (0x180248e80).
- **R33-B3 — o ligador do grafo tem checagem de contagem [EXE]:**
  templates de erro em 0x180248000/0x180248088: `"Invalid output
  layer used for node graph allocation"` e `"Post-process graph
  binding count does not match node count"`. Encaixe: confirma o
  §3.1 — o grafo aloca por camada de saída e confere se o número de
  ligações bate com o número de nós; se não bater, é erro (não
  silêncio).
- **R33-B4 — OpenCV dentro do Core [EXE]:** o DLL importa de
  `opencv_world4100.dll` (75.382.384 bytes, duas cópias no
  instalador): `cv::imread`, `cv::flip`, `cv::resize`, `cv::cvtColor`,
  `cv::putText`, `cv::getTextSize`, `cv::Mat` (construtor,
  destruidor, `empty`, `total`) — e importa ainda de `nvcuvid.dll`
  (decodificação: `cuvidCreateDecoder`, `cuvidDecodePicture`,
  `cuvidMapVideoFrame64`, `cuvidGetDecodeStatus`, …) e de
  `nvEncodeAPI64.dll` (`NvEncodeAPICreateInstance`). Encaixe: o Core
  usa OpenCV para imagem e NVDEC/NVENC para o modo offline
  (arquivo de mídia, §3.2) — não é só CUDA.
- **R33-B5 — o nome de efeito "Vignette" [EXE]:** string
  `"NvMaxine_EFFECT_VIGNETTE"` em 0x180244b90, vizinha de
  `"GreenScreen"` (0x180244b80). Encaixe: há um efeito Vignette no
  catálogo interno (não é dos olhos; fica registrado).
- **R33-B6 — a skill de agente que vem no produto [EXE]:** a pasta
  `NvMaxineClient/skills/nvidia-broadcast/` tem 19 entradas,
  incluindo `SKILL.md` (41.930 bytes), `skill-card.md` (4.834),
  `BENCHMARK.md` (11.735), `config/skillspector-baseline.yaml`,
  `evals/evals.json`, `references/connection.md`, `references/
  effects.md` (5.161), `references/examples.md`, `references/
  file-processing.md`, `references/installation.md`, `references/
  mcp-tool-contract.md` (32.128), `references/troubleshooting.md`,
  `scripts/launch_broadcast.ps1` (997), `LICENSE`,
  `skill.oms.sig`. Encaixe: o Broadcast 2.3.0 já vem com uma skill
  para agentes (e um contrato MCP) — é o produto se expondo como
  ferramenta de agente, não só como app.
- **R33-B7 — MCP, telemetria e OTA no instalador [EXE]:**
  `NvMaxineClient/nv/NvBroadcastMCP.exe` (828.016 bytes),
  `NvMaxineClient/nv/NvTelemetry64.dll` (8.169.072 bytes) +
  `NvMaxineClient/nv/telemetry_config.json` (463 bytes),
  `NvMaxineModels/NvBroadcastInstallerOTAUtility.exe` (2.481.264) +
  `NvMaxineModels/FeatureVersionList.txt` (232) +
  `NvMaxineModels/MaxineThinClientExt.dll` (1.249.392, duas cópias).
  Encaixe: o MCP é o servidor que a skill (R33-B6) usa; a telemetria
  tem config própria (só nomes/tamanhos lidos — nada contactado);
  o OTA é quem baixa os modelos que não estão no instalador (§0.1).
- **R33-B8 — câmera virtual e VAD (áudio) [EXE]:**
  `NvMaxineVirtualCamera/x64/NvVirtualCameraFilter_x64.dll`
  (563.312) + `x86` (449.136) com `.nvi`, e `NvMaxineVAD/` com
  `nvrtxvad64v.sys` (62.696), `nvrtxvad32v.sys`,
  `nvrtxaudcap64v.dll` (179.312), `nvrtxaudcap32v.dll`,
  `nvrtxvad.inf`, `nvrtxvad.cat`. Encaixe: a câmera virtual é um
  filtro DirectShow/Media Foundation com driver; o VAD é um driver
  de captura de áudio (o "Voice Activity Detection" do ruído).
- **R33-B9 — a UI é Electron, em 56 idiomas [EXE]:**
  `NvMaxineClient/ui/NVIDIA Broadcast.exe` (210.908.272 bytes) +
  `NvMaxineClient/ui/resources/app.asar` (109.414.492 bytes) +
  56 entradas em `NvMaxineClient/ui/locales/`. Encaixe: a interface
  não é nativa — é web empacotada; o Core é o nativo.
- **R33-B10 — o instalador traz os redistribuíveis [EXE]:**
  `msvcrt/vc_redist.x64.exe` (15.074.240) e `vc_redist.x86.exe`
  (14.374.280), mais `setup.exe` (867.440) e `setup.cfg` no topo.
  Encaixe: o instalador instala o VC++ 2019 antes do resto.
- **R33-B11 — um contador com teto de 300 no processador do
  frame-gen [EXE]:** em `151410` (0x15151c): `lock incl
  0x1802c49f4` / `lock xadd 0x1802c49f8` / `cmp $0x12c` (300) —
  um contador global com teto de 300, no caminho de log
  (`"[OFEFCT] "` + string em 0x180248d90). Encaixe: parece um
  limitador de log/eventos do frame-gen (não provado — fica como
  pendente fino R34-7: o que esse contador conta).
- **R33-B12 — a seção `.nv_fatb` no Core [EXE]:** 0x3f3e0 bytes em
  VA `0x2ed000` (+ `.nvFatBi`, 0x78 bytes) — é o fatbin CUDA
  embutido (kernels pré-compilados para várias arquiteturas). Encaixe:
  parte do trabalho do Broadcast roda em kernels CUDA embutidos no
  próprio DLL — mais um motivo para o nosso caminho ser CPU puro
  (não há como reaproveitar esses kernels no Xeon).

## 4. DESCONHECIDOS após a rodada 33

**Contagem dos 8 DESCONHECIDOS originais: NÃO MUDOU — 3 resolvidos,
5 parciais, 0 desconhecidos.** A rodada 33 resolveu pendências da
inspeção (P1, P2, P4, P5), não os 8 DESCONHECIDOS dos olhos em si:
o que ela trouxe para os olhos foi a mecânica do grafo (§3.1) e a
tabela NvVFX (§3.5) — nenhum dos 8 (velocidade do warp, normalização
pela pose, teto generativo-vs-warp, etc., detalhados no deep dive
paralelo `OLHOS_GAZEWARP_RODADA33.md`) foi fechado aqui. O P3
(tabela de thunks) também não foi confirmado — continua pendente
(§5, R34-1).

Itens resolvidos nesta rodada (a partir do 59):
- **59 — P1: o escritor do `+0x58` do AIGS.** O ligador do grafo por
  quadro: `1453e0` (0x1458b0) e `149c80` (0x14a349, 0x14b06c/0x14b080),
  a partir das entradas de ligação de 0x18 bytes (Src `+0`, Dst `+8`).
  O `+0x50` tem ainda os escritores de reserva `147700` e `1478c0`
  (0x147d55). Os 4 candidatos da tarefa não escrevem.
- **60 — `33a40` = `InitLocalProcessorOffline`** (nome provado pelas
  strings de log).
- **61 — `278c0` = rollback do `InitLocalProcessorOffline`** (nome
  provado; zera os flags `+0xf568`/`+0xf572`–`+0xf575`).
- **62 — `45f50` = `StopProcessMediaFile`** (nome provado; 1.564 B —
  não confundir com o `45ef0`).
- **63 — `24290` NÃO é chamadora do `115280`** (o ponto 0x24a67 chama
  o `774e0`); é um destruidor/limpeza do objeto principal, nome
  DESCONHECIDO.
- **64 — P4: o "Mode" do GreenScreen.** Enum 0–3 no SDK (bit 0 =
  Qualidade/Performance, bit 1 = cadeira em primeiro plano/fundo),
  mas o call site do AIGS booleaniza (`setne` em 0x158c29): só 0 e 1
  chegam ao NvVFX.
- **65 — `11e750` = `NvVFX_SetU32`.**
- **66 — `11e390` = `NvVFX_SetF32`.**
- **67 — `11e220` = `NvVFX_Run`.**
- **68 — `11e2d0` = `NvVFX_SetCudaStream`.**
- **69 — `11e170` = `NvVFX_Load`.**
- **70 — `11dce0` = `NvVFX_CreateEffect`.**
- **71 — `11e690` = `NvVFX_SetString`.**
- **72 — `11dc30` = `NvVFX_AllocateState`.**
- **73 — `11ded0` = `NvVFX_DeallocateState`.**
- **74 — Load Config do Core existe (312 bytes)**, com SecurityCookie
  `0x1802ad708` e ponteiros GuardCF/XFG — mas CFG continua desligado
  (sem tabela de funções, sem o bit 0x4000).
- **75 — Blur `13cc50`: o raio `+0x130` só é escrito no caminho
  não-sentinela** — no caminho do sentinela (−1.0 → 0.5) o raio mantém
  o valor anterior (confirmado no assembly; achado do agente de setup
  do Ghidra).

Correções registradas nesta rodada (C4–C10; C1–C3 foram da 32):
- **C4** — `45ef0` tem **85 B**, não 1.564 B; a função de 1.564 B é a
  vizinha `45f50` (§3.2).
- **C5** — o ponto 0x24a67 (dentro de `24290`) chama o `774e0`, não o
  `7a790`; o `24290` não está na cadeia do `115280` (§3.2).
- **C6** — o ponto 0x33b44 (dentro de `33a40`) chama o `7e120`, não o
  `7a790` (§3.2).
- **C7** — o `115280` tem **4 chamadores diretos** (`76d80`, `77742`,
  `7a790`, `7e120`), 6 pontos de chamada — a 32 só rastreou o ramo do
  `7a790` (§3.2).
- **C8** — há diretório de Load Config no Core (RVA `0x266a50`,
  312 bytes); a conclusão "CFG desligado" continua valendo, mas pelo
  motivo certo (sem tabela, sem o bit) (§3.6).
- **C9** — a 32 §3.3 disse que o executor `1478c0` "não escreve
  `+0x50`/`+0x58` (zero ocorrências)": **errado para o `+0x50`** — há
  uma escrita em 0x147d55 (nó 0, byte `+0x13` = 0, `+0x50` = 0).
  Para o `+0x58` a 32 estava certa (só leitura, 0x147e2f) (§3.1).
- **C10** — a 32 disse "radius = force×14+1 at +0x130" como regra
  geral do Blur: **só vale no caminho não-sentinela**; no caminho do
  sentinela (−1.0 → 0.5) o `+0x130` não é reescrito (§3.8).

Pendentes (não travam a rodada — ver §5):
- P3 (tabela de thunks em 0x1802867d5): não confirmado — ver R34-1.
- P2 em parte: os ajudantes de 1º nível `76d80`/`77742` têm o papel
  descrito (liberar/destruir via `115280`) mas **nome DESCONHECIDO** —
  ver R34-2. O `45ef0` também ficou sem nome exato — ver R34-3.

## 5. O que falta para a rodada 34

1. **R34-1 (P3):** a fonte exata do VA `0x1802867d5` — rever de onde a
   32 tirou esse endereço (qual função o referenciava) e repetir a
   busca (lea / RVA32 / reloc) nos outros módulos do instalador
   (`NvBroadcastMCP.exe`, `NVIDIA Broadcast.exe`, `NvTelemetry64.dll`).
   Se nada referenciar, registrar como endereço espúrio e fechar o P3.
2. **R34-2 (P2, resto):** o ponto de entrada de `76d80`, `77742`,
   `33a40` e `24290` (zero chamadores diretos no DLL): procurar as
   vtables que os apontam fora do Core (no `NVIDIA Broadcast.exe` ou
   em outro DLL) ou os ponteiros de função em `.data` que os chamam.
3. **R34-3 (P2, fino):** o papel exato do `45ef0` (85 B) — o que o
   `1e0bd0` faz sob a trava do mutex em `+0x2ba8`, e quem é o chamador
   `5ffbd`.
4. **R34-4 (P4, fino):** que valores de "Mode" o frame-gen (`14e590`)
   e o SuperRes (`16ac60`) passam ao stub `11e750` — booleanizado
   como no AIGS ou 0–3 crus? (Ler os 6+3 call sites.)
5. **R34-5 (P5, fino):** as duas importações extras do stub `11e170`
   (Load): `*0x180229280` e `*0x1802291a8` — o que fazem.
6. **R34-6 (bônus R33-B1):** os outros nomes NvVFX/NvCVImage
   (`CreateEffect`, `DestroyEffect`, `GetU32`, `CudaStreamCreate`,
   `CudaStreamDestroy`, `SetStateObjectHandleArray`,
   `GetErrorStringFromCode`, `NvCVImage_*`) — quais stubs os resolvem.
7. **R34-7 (bônus R33-B11):** o contador com teto de 300 em `151410`
   (0x1802c49f4/0x1802c49f8) — o que ele conta.
8. **Casa:** sincronizar os mestres com os itens 59–74 e as correções
   C4–C10 (§7), nas duas cópias, conferindo o md5 (regra da correção
   de sincronização da rodada 33).
9. **Ferramenta:** o Ghidra 12.2 + JDK 25 já está instalado e o
   projeto `~/workspace/ghidra_proj_r33/` já analisou o DLL (ver §1)
   — a 34 pode usá-lo para descompilar `1453e0`/`149c80`/`77742`/
   `7e120` em C e confirmar os papéis descritos aqui em assembly, e
   para re-checar o P3 (R34-1) com a busca de referências do Ghidra.
10. **OTA offline só com decisão do Tonny:** NÃO executar sem ele pedir.

## 6. Arquivos e evidências

- Este relatório: `~/workspace/repos/Nvidia_Broadcast_XingLing/inspecao-broadcast/INSPECAO_BROADCAST_RODADA33.md`
- Evidências: `~/workspace/nvidia-broadcast/rodada33/` — `installer_inventory.txt` (2.898 linhas), `core_dis.txt` (577.528 linhas), `pdata_r33.json` (5.362 funções), `slices/` (41 funções-alvo, incluindo `blur_13cc50.txt`), `core/NvMaxineClient/nv/NvBroadcastCore.dll` (3.209.328 bytes, SHA256 `f0963aecbd452f79c7787cc7ddee09e473cc9a6b4f432d9c1ce0cb9d0020908f`), `archive_inventory.json` / `archive_inventory.err` (recusa Clean Room do Craft), `extract_core.log`.
- Ghidra (agente paralelo de setup): `~/workspace/ghidra/ghidra_12.2_PUBLIC/`, projeto `~/workspace/ghidra_proj_r33/ghidra_proj_r33` (47 MB), documentação `~/workspace/nvidia-broadcast/ghidra-setup/SETUP_GHIDRA.md`.
- Arquivos companheiros da rodada 33 (agentes paralelos, no mesmo repositório, não editados por esta rodada): `inspecao-broadcast/INVENTARIO_BONUS.md` (208 linhas, B1–B11), `inspecao-broadcast/OLHOS_GAZEWARP_RODADA33.md` (147 linhas, deep dive dos olhos, experimentos E1–E7), `inspecao-broadcast/ROTEIRO_FALTA.md` (158 linhas, lacunas G1–G22, plano das rodadas 34–40), `inspecao-broadcast/CORRECAO_SINCRONIZACAO_MESTRES.md` (a correção da divergência dos mestres, §0).
- Mestres: NÃO editados por esta rodada de inspeção (ver §7).
- Upload no GitHub: NÃO feito nesta rodada (ordem expressa da tarefa: não subir nada).

## 7. O que mudaria nos mestres (não editado nesta rodada)

- `BROADCAST_ANALISE.md` (§10.52, nova seção da rodada 33): itens
  59–75; correções C4–C10; o ligador do grafo `1453e0`/`149c80` como
  escritor do `+0x58`; os nomes `InitLocalProcessorOffline` /
  `StopProcessMediaFile` / `initVideoProcessorOffline`; a tabela dos
  9 stubs lazy (§3.5); o Load Config existente (§3.6); o P3 não
  confirmado.
- `MAPEAMENTO_COMPLETO.md` (§4.35): mapa do grafo por quadro
  (ligar → resolver Src → executar slot 6 → encadear Dst); a vtable
  do AIGS re-confirmada (slots relidos nesta rodada: 0=`13b440`,
  1=`158220`, 2=`158620`, 3=`13cc40`, 4=`13ca70`, 5=`158570`,
  6=`159af0`, 9=`159760`, 11=`13cb00`; Blur e GazeWarp idem §3.1);
  a tabela NvVFX completa (R33-B1).
- `PLANO_MESTRE.md` (§7.35): itens v0.4 V0.4-1–V0.4-5 (§3.7);
  contagem dos 8 DESCONHECIDOS inalterada (3/5/0); pendentes R34-1–R34-7.
- `PIPELINE_BROADCAST.md`: acrescentar o passo "ligar os buffers"
  (1453e0/149c80) antes do "rodar o efeito" no pipeline de 10 passos,
  e a nota do Mode booleanizado (0/1) no passo do GreenScreen.
