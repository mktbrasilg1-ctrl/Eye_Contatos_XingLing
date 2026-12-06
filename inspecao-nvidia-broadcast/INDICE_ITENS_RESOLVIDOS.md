# Índice de itens resolvidos — NVIDIA Broadcast v2.3.0

**Criado:** Rodada 34 (2026-12-04), housekeeping.
**Regra:** a partir da Rodada 34, todo item resolvido ganha o seu número **na
hora**, neste índice e na seção da rodada nos mestres. Números novos começam
em **76**.

## 0. Total consolidado (actualizado a cada rodada — desde a Rodada 38)

**Actualizado em:** Rodada 40 (2026-12-05). Esta secção é actualizada a cada rodada, junto com o resto do índice (diretriz do operador, 2026-12-04 ~22:32).

- **Meta do loop: 400 rodadas no total** (estendida por Silvio em 2026-12-04 ~23:31: de 100 para 400 — mais 300 rodadas além das 100 já planejadas; ir pegando e jogando nelas tudo o que for aparecendo, rodada após rodada, sem parar e sem perguntar). Rodada actual: 40 (COMPLETA); faltam 360.
- **Regra geral absoluta de máximo paralelismo (Silvio, 2026-12-04 ~23:41 — vale para TODAS as rodadas):** usar o MÁXIMO de agentes paralelos em cada rodada e o MÁXIMO do poder de processamento da máquina — nada pode ficar ocioso. Acelerar sempre que for possível: mais agentes, mais frentes em paralelo, pesquisar, consultar, verificar, sem tempo parado. Da Rodada 41 em diante, cada rodada já nasce com o máximo de frentes paralelas que a máquina aguentar. (Aplicada já na Rodada 40: 5 frentes em vez de 3.)
- **Regra geral absoluta de nenhum agente ocioso (Silvio, 2026-12-04 ~23:43 — vale para TODAS as rodadas):** nenhum agente ou subagente pode ficar ocioso. Se um agente terminou uma coisa, ele é chamado na hora para outra situação — sempre há coisa para fazer. Terminou uma tarefa, começa outra: verificar, consultar, informar, mapear, corrigir. Tudo pode ser feito ao mesmo tempo, e o tempo ganho é o que agiliza o trabalho. Quando uma frente terminar antes das outras, ela é redirecionada na hora para o próximo alvo pendente, nunca fica aguardando.
- **Arquivo de regras REGRAS.md (Silvio, 2026-12-04 ~23:44):** arquivo especializado SOMENTE para regras, nas duas pastas, idênticas (md5 `6aed1e736b487adfbb823127578d097a`) — NÍVEL 1 ABSOLUTAS (A1–A16, nunca quebrar) e NÍVEL 2 COMUNS (C1–C7, maleáveis). A4 corrigida em 2026-12-05 ~02:05 (a rodada fecha quando os seus alvos terminam; redirecionar agente ocioso vale DENTRO do escopo da rodada); A16 acrescentada em 2026-12-04 ~23:47 (teste real desconsiderado). Os mestres citam este arquivo em vez de repetir as regras; cada briefing de rodada inclui REGRAS.md; os subagentes estão sujeitos às mesmas regras absolutas (A15).
- **A16 — Teste real do Broadcast: desconsiderado (Silvio, 2026-12-04 ~23:47; REGRAS.md md5 `8ecd8a8d`):** tudo que depende de teste real do Broadcast vai para o FIM DA FILA como não executável neste ambiente (sem equipamento, sem GPU) — continua listado, mas NÃO é alvo de rodada. Afetados: R40-13 (fps por câmara real, G10 latência real, G21 v0.4 + primeiro teste live) e os itens de teste live em geral. A prioridade é o mapeamento completo; depois, com o mapa pronto, criamos a nossa própria versão — e aí sim testamos a nossa versão. As correções da auditoria paralela (AUDITORIA_VERIFICACAO.md, A1–A11) entram no lote de housekeeping pós-roteiro, não na 40 nem na 41 (mudança de foco total, 2026-12-05 ~02:17).

- **(a) Itens resolvidos:** **690 no total (1–690)**. Numerados **49–690 = 642**, dos quais **583 por inteiro** e **59 parciais**; 1–48 resolvidos nas rodadas 1–31 sem numeração atribuída (ver §1). Nesta rodada: +450 (241–690). Saíram da lista de parciais nesta rodada: 150, 152, 165, 166, 199, 202, 206, 211, 218, 220 (resolvidos).
- **(b) Correções:** **C1–C277 (277)**. Nesta rodada: +202 (C76–C277). Próxima correcção: C278.
- **(c) Achados bónus:** **B1–B11** (`INVENTARIO_BONUS.md`) — ~20 confirmados, 7 desconhecidos (estado registado no inventário).
- **(d) Buracos do roteiro (G1–G22, `ROTEIRO_FALTA.md`):** **10 fechados** (G1, G3, G4, G5, G7, G9, G11, G12, G17, G18), **6 parciais** (G2, G13, G14, G19, G20, G22), **4 abertos** (G8, G10, G15, G21), **2 limites permanentes** (G6 — tamanho dos pesos, não fechável do executável; G16 — conteúdo dos `.bin`, NÃO investigar por decisão). **Trabalho aberto: 10** (4 abertos + 6 parciais).
- **(e) Pendências da próxima rodada (Rodada 41, roteiro de foco F1–F3):** `ROTEIRO_FOCO_OFFLINE_LOGICA.md`, Parte 1 (offline vs OTA): F1 re-varrer o payload do instalador INTEIRO (283 entradas) por qualquer modelo/peso (onnx, bin, engine, trt, nvmodel, plan, caffemodel, pesos embutidos em DLLs, blobs) — confirmar ou refutar o achado do inventário bónus; F2 rastrear o getOTAPaths (item 208) e os 6 registos OTA (quais modelos, para onde baixam, QUANDO baixam, o que o modo offline precisa no disco); F3 NvAR_Load/ModelDir se os ficheiros do modelo faltarem + instalador vs instalado. Método: seguir o caminho de instalação passo a passo com as portas sim/não; lógica de perguntas P1–P6 (P5: localizar a verificação de GPU no código — onde, qual API, o que acontece se falha — SEM burlar, A8 vale); método vai-e-volta + tradução de cada achado para o motor CPU (<33 ms/quadro); canal das duas vertentes: cada item novo da pesquisa entra no `CHECKLIST_NOSSO.md` com a fonte e vira implementação no nosso; nenhuma colecta sem objectivo. Nova metodologia (Silvio, 2026-12-05 ~02:34): **2+2** — metade dos agentes na nossa criação, metade na pesquisa do Broadcast; lista de prioridades em `projeto-contato-visual/LISTA_PRIORIDADES.md`. Itens de teste live (R40-13: fps por câmara real, G10 latência real, G21 v0.4) no FIM DA FILA (A16). R42: F4–F5; R43: L1–L3; R44: L4–L6; R45: L7–L8. Detalhe em `ROTEIRO_FOCO_OFFLINE_LOGICA.md` e `INSPECAO_BROADCAST_RODADA40.md` §6.
- **(f) Itens parciais e os 8 desconhecidos:** 59 itens numerados parciais — 18 antigos (147, 156, 163, 174, 180, 181, 182, 186, 195, 212, 213, 215, 216, 217, 227, 233, 234, 235) e 41 novos da R40 (255, 263, 264, 265, 266, 267, 269, 270, 271, 272, 273, 274, 280, 282, 284, 288, 289, 314, 338, 357, 383, 384, 388, 393, 396, 421, 422, 509, 511, 516, 551, 554, 578, 580, 588, 590, 592, 633, 648, 658, 688; inclui 9 veredictos de verificação sobre afirmações anteriores — G14, I3, I4, I8, I13, I16, K11, K12 e D16 — na maioria de nível de citação, registados para o lote pós-roteiro). 23 perguntas únicas em aberto: (1) nome C++ de `+0x00` (writer encontrado na R40, B12); (2) writer de `sessão+0xc/+0x10`; (5) nome C++ do singleton `0x2b2f70`; (6) fps por câmara real (fim de fila, A16); (7) membros `+0x18` e dword `+0x18` de `+0x98` (`+0xd0` resolvido na R40 — é o struct de formato); (8) nomes literais das chaves 60/81/74; (9) descompilação completa do init live (inicializador `0x114da0` encontrado, não descompilável — B23); (12) classe do objecto de `19e4f0`; (14) tipo dos elementos de `+0x150/+0x158` do singleton + leitores de bits individuais; (17) fórmula SASS por píxel; (18) nomes dos 3 IDs NvAPI; (19) razão de `nvbcast_vfx_rl`; (20) limites do File Processor; (21) nome da classe da sessão (AP3); (22) expansão de 'CamAsl' (AH2); (23) nome do estado nº 1 do CSTMGR + valores dos estados 2/4 (AN2); (24) qword `+8` da tabela effectId (AN4); (25) consumidor de stats+0x38 (AQ1); (26) nome C++ do slot 10 (AV9); (27) static OTA `+0x04` = −1, sem leitor nem escritor (C5); (28) significado do dword OTA `0x71` dentro do NGX (C4); (29) nome da classe da vtable `0x12a7a8` (X1); (30) conteúdos/donos dos slots OTA 2/3/5/6/9–13 e das 15 `std::wstring`. Resolvidas na R40: (3) writer de lookaway ≠ 0 — RESOLVIDO como negativo (nenhum escritor em todo o Core); (4) consumidor de GazeWarp `nó+0x10` — RESOLVIDO como negativo (não existe leitor no GazeWarp; `+0x10` é flag byte 'inicializado/carregado' por efeito); (10) chamador do VSR slot 3 — RESOLVIDO (`0x14c1b0`); (11) `0xf1cef` — RESOLVIDO (dispatcher de jump-table de 6 vias, sem loop); (13) contrato de `1206f0` — RESOLVIDO (insert provado; semântica parcialmente fixada — itens 255/357); (15) contratos de `136910`/`121000`/`128380` — RESOLVIDO; (16) tuplas de config dos sub-nós do FaceTrack — RESOLVIDO (B18). **8 DESCONHECIDOS: 3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos** — inalterados desde a Rodada 32; o #4 foi estreitado na 39 (a cadeia do ModelDir está fechada de ponta a ponta; a pose em si continua dentro do `nvARPose.dll`/modelo) e na 40 (a cadeia de disparo da OTA foi resolvida até ao export 0x9820, item 582).
- **(g) Estimativa do total mapeado:** **~675 pontos mapeados (limite inferior)** = 642 itens numerados + 11 bónus + 10 buracos abertos/parciais do roteiro + ~12 alvos novos da Rodada 41 (F1–F3 e perguntas P1–P6) que não estavam em nenhuma lista anterior, com as sobreposições já descontadas. **Ressalva honesta: o total final não pode ser conhecido ainda** — cada rodada descobre coisas novas (a 40 sozinha acrescentou 450 itens + 202 correções, vários fora de qualquer lista anterior, ex. o dispatcher `0x14c1b0`, o gateway MCP em `127.0.0.1:18100–18109`, a skill de 15 ficheiros do instalador, a tabela de telemetria de 46 entradas). O número acima é um piso, não um tecto.

## 1. O buraco que este índice fecha (e o que ele NÃO inventa)

As rodadas 1–31 **nunca numeraram os seus itens resolvidos**. Não existe, em
nenhum arquivo do repositório, uma lista escrita dos itens 1–48. A Rodada 32
começou a sua lista em **49** (`INSPECAO_BROADCAST_RODADA32.md` §4, itens
49–58) e a 33 continuou em **59** (itens 59–75) — mas a base dessa contagem
(48 itens antes da 32) não está documentada em lugar nenhum, e este índice
**não inventa** uma numeração 1–48: seria adivinhação, e a regra é
"checked, not guessed".

O que este índice faz, então:

- **§2:** os achados das rodadas 1–32 **por rodada**, com a fonte exata
  (`PLANO_MESTRE.md` §7.1–§7.34, `BROADCAST_ANALISE.md` §10.1–§10.51,
  `MAPEAMENTO_COMPLETO.md` §4.1–§4.34). É o mapa para achar qualquer achado
  antigo sem reler tudo — mas **sem** atribuir números 1–48 a eles.
- **§3:** os itens **49–191, numerados**, transcritos das rodadas 32 a 38
  (a única numeração que existe por escrito).
- **§4:** as correções C1–C17, com onde cada uma foi aplicada.

Se um dia alguém reconstruir a numeração 1–48 a partir dos relatórios das
rodadas 1–31, ela deve ser registrada aqui, com a fonte de cada item — não
por palpite.

## 2. Rodadas 1–32 por rodada (sem numeração atribuída)

Fonte: os títulos e os resumos das seções de cada rodada em
`PLANO_MESTRE.md` §7. Detalhe completo em
`inspecao-broadcast/INSPECAO_BROADCAST_RODADA<N>.md`.

| Rodada | Principais achados (resumo do título da seção no PLANO) |
|---|---|
| 1 | Inspeção do instalador (relatório completo em `INSPECAO_BROADCAST.md`) |
| 2 | Pipeline do Broadcast / Maxine — 10 passos (`PIPELINE_BROADCAST.md`); mapeamento completo concluído 04:00 |
| 3 | Ghidra + todas as áreas; setup do GazeWarp (`FUN_1801672a0`: ModelDir primeiro, UseCudaGraph=0); latência (janela deslizante, cooldown > 120 s); `isTensorCoreGPU` e o portão RTX+driver (limiar 57261); hosts file |
| 4 | `CheckConstraint` (6 constraints, código de falha 7); init NvAPI + thunks; fim dos 2 desconhecidos restantes (nº 5 resolvido como negativo, nº 6 parcial — `DetectClosure`); contagem nova: 3 resolvidos, 5 parciais, 0 desconhecidos |
| 5 | `CheckConstraint` fechado, thunks NvAR, cadeia do quadro, atalhos CPU |
| 6 | Os 3 modos de reconcile, capa encerrado, caminho da instalação, pensamento do programador |
| 7 | Ordem NVI2↔CustomInstallPhase, skipotadownload, ciclo de vida do nó, executor, inventário de mensagens |
| 8 | skipotadownload, GUIDs, PerformExtensionsCallbackAction, roteador, carregadores |
| 9 | A vtable do `NvMaxineGazeWarp`, a fábrica do nó, a verificação de assinatura e a 3ª interface |
| 10 | Preset é string, fps, slot 10, testador de build, pinning e os 10 GUIDs |
| 11 | Verificador fechado, localizadores, escritor do fps, nomes das interfaces |
| 12 | Pedido de retarget fechado (fps), GUID base = LIBID_NVI2Lib, D3DKMT corrigido |
| 13 | .tlb re-parseado, executor de quadros, reconcile com 3 modos, slot 14, D3DKMT empírico |
| 14 | Fila, orquestrador, loops FG/BG, D3DKMT fechado, parciais 2/3/4 na ordem do Tonny |
| 15 | Run do GazeWarp, sample público, loader do `nvARPose.dll`, FaceTrack, threads e troca de fundo |
| 16 | 9 workers do pipeline offline, produtora de fundo, divisor do FaceTrack, sinal de parada, Initialize e flags de modo |
| 17 | Mux, encodeVideo/decodeVideo, codecs de áudio, entrada do File Processor, sonda e probe |
| 18 | Demux, campos de encode, `run`, andador de boxes, chave de aperture, helpers NVDEC/NVENC, `BackgroundSourceSwap` e `NodeGraphRetention` |
| 19 | Reconciliação completa e incremental por dentro, quem escreve os campos do `NvEncoder`, callbacks NVDEC por inteiro, helpers de plano, cleanup e PushVideoFrame |
| 20 | Handler SEI, reconfiguração do decoder, push normal, aplicar-no-nó, sonda H264-somente, pipeline offline, parar/notificar, objeto de ociosidade e enums conferidos |
| 21 | Push offline/ao vivo e `param_6`/`param_7`, fila ring buffer, threads FG/BG, sonda por GUID, croma, grafo de nós por inteiro e `ProcessMediaFile` |
| 22 | O tradutor de ids e a tabela id→nome (os olhos são o id 8), o corpo ao vivo por inteiro, o pop com pacing e latência, o áudio e o frame-gen |
| 23 | O processador de nó, o strip down, os rings de pacotes, o descritor do frame-gen, o id 7, o default 12, o reconcile e o commit |
| 24 | Os destinos do commit, o check global, o construtor fresh, o inicializador de nó, o finalizador, o inicializador de sub-nó e a vtable do sub-nó |
| 25 | O inicializador de camadas de saída, os 3 destinos do commit, os construtores incremental/retarget, o frame-gen, o factory de efeitos, os slots do GazeWarp e o snapshot |
| 26 | O fatbin CUDA, os lançadores, os enums NvCVImage, o VIOPipeline, os nomes dos slots, o alimentador de quadros, o worker do frame-gen e o buffer temporário do nó 7 |
| 27 | Os 2 lançadores restantes, o registrador de kernels (modos 2/7 = Multiply/DarkenAlpha), o slot 10 ("resolution-sensitive"), os slots 9 do Blur/Upscaler, a vtable da sessão corrigida, o `14d110` por inteiro, o snapshot e o insert genérico |
| 28 | Os gêmeos get-or-create, o insert do mapa, a conversão de cor, o inicializador CRT, os 15 kernels fechados e o `EffectCombinationUpdate` por inteiro |
| 29 | O blur separável, o criador de camadas por inteiro com o id 13 resolvido, o desanexador, os dois fins do `EffectCombinationUpdate` e os slots 6 do Resize e do AIGS |
| 30 | Os inicializadores (correção à 29), o destrutor do manager, o `143f00` no Ghidra, o guarda de mutex, os flags `+0x440`/`+0x190`, os 4 chamadores do teardown e o find do mapa_2 |
| 31 | Os 4 call sites do slot 12 (correção), os campos `+0x2a0`/`+0x2a4`, o logador `13f3f0`, Src/Dst do AIGS, o destrutor via `atexit`, o slot 12 do Relighting e o registrador YUV→RGB |
| 32 | O par do Blur, o int do SuperRes, o slot 2 do AIGS por inteiro, as 4 chamadoras do `115280`, o stub `NvVFX_SetObject` e os dois GUIDs — itens **49–58** (§3 abaixo) |
| 33 | O escritor do `+0x58` do AIGS (ligador do grafo), os nomes do modo offline, o "Mode" do GreenScreen, os 9 stubs lazy, o Load Config e a correção do raio do Blur — itens **59–75** (§3 abaixo) |
| 34 | P3 fechado como espúrio, entradas de `76d80`/`77742`/`24290`/`33a40`, mapa de Mode do frame-gen, família lazy de 27 stubs, contador 300, descompilações do Ghidra — itens **76–91** (§3 abaixo) |
| 35 | Quem carrega o Core (addon `.node`), thunk `0x21b5d0` resolvido como negativo, nome de `24290` descrito, SuperRes slot 6 + default QualityLevel=21, prefixo do log R34-7, vtable do GazeWarp 15/15, FaceTrack por inteiro, landmarks fixos em 68, pose fora do Core — itens **92–119** (§3 abaixo) |
| 36 | FaceTrack `+0x648` (slot 1 do Upscale), chamadores dos slots 7/8/14, FaceDetect completo (vtable `0x180247640`, slot 2 com `Temporal` = 1, Run), byte `+0x1ad` = `EnableLookAway`, 12 tabelas de resolução, `11c6c0`/`39f20`, carregador fechado (prefixo isolado, caminho `...\ui\` com discrepância), máquina de estados `0x57110`, app sem QualityLevel — itens **120–140** (§3 abaixo) |
| 37 | fps 30/60 PROVADO (slot 14), copy-ctor do FaceTrack, reconcile do grafo, executor não re-executa o slot 2, discrepância `ui\` vs `nv\` RESOLVIDA, thunk inalcançável, QualityLevel, MTC Core, mapa SetObject 19/19, `eyeContact` = tipo 8, ModelDir até ao slot 2 — itens **141–161** (§3 abaixo) |
| 38 | `+0x00` = flag de origem, singleton da superfície de entrada, BackgroundSourceSwap, fps 30/1 verbatim, getter de fps (2 chamadores), thunk fechado em 28 módulos, VSR slots 2/3 (slot 3 escreve QualityLevel), custom actions, Ghidra 8/9 por projeto fresco — itens **162–191** (§3 abaixo) |
| 39 | Origem do VALOR do ModelDir RESOLVIDA (sistema OTA, `0x130ad0`/getOTAPaths, blob 15×260 B), chamador do FaceTrack slot 2 ENCONTRADO (`0x144d80`), `0x9820` era erro de endereço, 12 vtables de nós com 15 slots cada, QualityLevel 2ª confirmação, G7/G9/G18 fechados, G13/G14/G20 parciais — itens **192–240** (§3 abaixo) |
| 40 | Lookaway FECHADO como negativo (nenhum escritor de `blob+0x40 ≠ 0` em todo o Core), chamador do VSR slot 3 ENCONTRADO (`0x14c1b0`), contratos de `136910`/`121000`/`128380`/`1206f0` resolvidos, `0xf1cef` é dispatcher de jump-table de 6 vias, `+0xd0` é o struct de formato, gateway MCP local mapeado (`127.0.0.1:18100–18109`), cooldown de latência é 120 s (não 60 s, C94), 51 frentes A–AY — itens **241–690** (§3 abaixo), correcções **C76–C277** (§4 abaixo) |

## 3. Itens numerados 49–690 (transcritos das rodadas 32 a 40)

### Rodada 32 (49–58) — fonte: `INSPECAO_BROADCAST_RODADA32.md` §4

- **49.** Par do Blur `13cc50`/`13ca80`: `registro+4` = força (float 0–1, sentinela −1,0 → padrão 0,5, clamp), `nó+0x130` = força×14+1 (raio), `nó+0x134` = força, `nó+0x10 = 0`. *(Corrigido na 33, C10: o raio só é escrito no caminho não-sentinela.)*
- **50.** Int do SuperRes em `+0x188` = nível de qualidade do VSR (string de log no slot 6).
- **51.** Slot 6 do SuperRes `16f5e0`: caminho sujo, guardas −12 e "Must set source and destination buffers", `11e220` = Run.
- **52.** Slots 1/2 do SuperRes `16e930`/`16ee30`: criar "VideoSuperRes", configurar (stream → CudaStream → Load).
- **53.** Slot 11 do AIGS `13cb00`: `nó+0x188` = ponteiro da imagem em cache; `+0x50` = Src, `+0x58` = Dst do AIGS.
- **54.** Stub `11e510` = `NvVFX_SetObject` (string `0x1802449d8` + GetProcAddress).
- **55.** IID `{279A808D...}` = `IID_IMFMediaSource` (no `mfidl.idl`, não no `mfobjects.idl`).
- **56.** GUID `{6C990D33...}` = `MF_PD_DURATION` — o `0dac30` lê a duração do arquivo.
- **57.** Par do AIGS `13cc40`/`13ca70`: `registro+1` (byte) ↔ `nó+0x1d8` (byte) = parâmetro "Mode" do GreenScreen.
- **58.** Slot 2 do AIGS `158620` por inteiro: criar → ModelDir (preset) → Mode → CudaGraph 0 → stream → Load → estado de saída realocado.

### Rodada 33 (59–75) — fonte: `INSPECAO_BROADCAST_RODADA33.md` §4

- **59.** P1: o escritor do `+0x58` do AIGS — o ligador do grafo `1453e0` (0x1458b0) e `149c80` (0x14a349, 0x14b06c/0x14b080), entradas de ligação de 0x18 bytes. O `+0x50` tem os escritores de reserva `147700` e `1478c0` (0x147d55).
- **60.** `33a40` = `InitLocalProcessorOffline` (nome provado pelas strings de log).
- **61.** `278c0` = rollback do `InitLocalProcessorOffline` (zera `+0xf568`/`+0xf572`–`+0xf575`).
- **62.** `45f50` = `StopProcessMediaFile` (1.564 B).
- **63.** `24290` NÃO é chamadora do `115280` (o ponto 0x24a67 chama o `774e0`); destruidor/limpeza do objeto principal, nome DESCONHECIDO.
- **64.** P4: o "Mode" do GreenScreen — enum 0–3 no SDK, mas o call site booleaniza (`setne`): só 0 e 1 chegam ao NvVFX.
- **65.** `11e750` = `NvVFX_SetU32`.
- **66.** `11e390` = `NvVFX_SetF32`.
- **67.** `11e220` = `NvVFX_Run`.
- **68.** `11e2d0` = `NvVFX_SetCudaStream`.
- **69.** `11e170` = `NvVFX_Load`.
- **70.** `11dce0` = `NvVFX_CreateEffect`.
- **71.** `11e690` = `NvVFX_SetString`.
- **72.** `11dc30` = `NvVFX_AllocateState`.
- **73.** `11ded0` = `NvVFX_DeallocateState`.
- **74.** Load Config do Core existe (312 bytes, RVA `0x266a50`); CFG continua desligado (sem tabela, sem o bit 0x4000).
- **75.** Blur `13cc50`: o raio `+0x130` só é escrito no caminho não-sentinela — no caminho do sentinela (−1,0 → 0,5) o raio mantém o valor anterior.

### Rodada 34 (76–91) — fonte: `INSPECAO_BROADCAST_RODADA34.md` §§3.1–3.3

- **76.** Mapa de Mode do frame-gen: 0→0, 2→2, senão→1 — modos 0, 1, 2 chegam ao NvVFX, 3 nunca.
- **77.** `16ac60` é o slot 2 do Studio Relighting (vtable `0x1802479d0`), não do SuperRes (C11); o verdadeiro slot 2 do SuperRes é `16ee30`, sem SetU32 e sem Mode; o controlo de qualidade é `"QualityLevel"` no slot 6 (`+0x188` bruto, faixa a montante DESCONHECIDA).
- **78.** Mode do Relighting: os 3 sites de `11e750` em `16ac60` — `0x16b1ef` passa `+0x264` cru (só escrito como booleano, 0/1); `0x16bcb7` passa a constante 2 no handle do GreenScreen interno (o Mode 2 só é alcançável aqui); `0x16be8e` é `CudaGraph` = 0. **Mode 3 inalcançável em todo o DLL.**
- **79.** Stub `11e170` (`NvVFX_Load`) importa ainda `SetDllDirectoryW` (repõe a busca de DLLs no directório Maxine) e `GetLastError` (só se `SetDllDirectoryW` devolver 0, valor descartado).
- **80.** Família lazy completa: os 20 nomes NvVFX/NvCVImage resolvem-se pelo seu próprio stub; mais 5 stubs lazy fora da tabela — total **27**.
- **81.** Contador com teto de 300 em `151410`: conta entradas no ramo de re-inicialização; o log só dispara quando o contador B==1, uma vez por cada 300 re-inits; nada pára ou repõe no tecto.
- **82.** P3 FECHADO COMO ESPÚRIO: o VA `0x1802867d5` da 32 estava errado por 0x200 — o início real é `0x1802865d5`; são 45 registos em 3 séries dentro do fluxo xdata do `__CxxFrameHandler4`, não uma tabela de thunks; nada referencia nenhum dos dois VAs em nenhum dos 6 módulos.
- **83.** `76d80` entra via thunk ajustador `0x21b5d0` (quem chama o thunk continua DESCONHECIDO).
- **84.** `77742` entra via `je` de `774e0` em 0x776f3 (cadeia: stub `0x2269d0` → `24290` → `774e0` → `77742` → `115280` ×2); `24290` = destrutor do objecto global em `.data` `0x2b2f70`, via stub `atexit` `0x2269d0`, roda na saída — nome DESCONHECIDO.
- **85.** `33a40` (`InitLocalProcessorOffline`): cadeia completa — export `NVMXNCLT_SetObject` (`0x9ab0`) → `0x5b170` → `0x39f20` (`ProcessMediaFile`) → `lea` em 0x3c7de → factory `0x12b50` (`+0x168` de um worker de 0x170 B) → `_beginthreadex` → thread proc `0x16640` (`call *%r12` em 0x167c9).
- **86.** `151410` (Run do frame-gen, 930 B): multiplicador 2–4, recarrega se as dimensões mudam, contador 300 em `0x1802c49f8`, callback por quadro com timestamps em ns.
- **87.** `12d360` (alimentador FG, 1.695 B): laço "FG Start Streaming", catch-up do BG com teto de 100 tentativas, etiquetas do profiler "post-process-transfer"/"post-process-execute".
- **88.** `144d80` (roteador, 1.617 B): despacho por nome em 8 efeitos, GazeWarp → `graph+0x949`, Relighting regista-se 2× ("GreenScreen"/`+0x22d`, depois Relighting/`+0xf61`).
- **89.** `141e80` (construtor de grafo, 449 B): aloca grafo de 0x148 B, `140410` por entrada, config em `+0xa0`.
- **90.** `142050` (alocador de grafo, 816 B): valida a camada de saída, chama `141e80` em 0x142329.
- **91.** `167230` (slot 5 do GazeWarp, 101 B): liberta o handle `+0x150` via `155000`, repõe `+0x178→+0x180` / `+0x160→+0x168`, zera `+0x190`/`+0x198`/`+0x1a0`.


### Rodada 35 (92–119) — fonte: `INSPECAO_BROADCAST_RODADA35.md` §§3.1–3.3

- **92.** O carregador do Core é o addon nativo Node `NvBroadcastBackendComm.node` (1.391.104 B, SHA256 `78c8bb42…ea81d`), carregado pelo `main.js` do `app.asar` via `require(backend_node_path)`; zero `NvBroadcastCore` no asar (109 MB).
- **93.** Loader `0x4e6f0` + thread em segundo plano + HMODULE em singleton+0x18 + validador `0x4e0b0` (−10 se NULL); helper `0x4d2f0` = `LoadLibraryExW`.
- **94.** 7 wrappers `NVMXNCLT_*` por `GetProcAddress` (Initialize 0x9820, SetObject 0x9ab0, GetObject 0x92f0, GetUint64 0x9760, SetUint32 0xa1f0, SetCoreBackendMetadata 0x9960, Uninitialize 0xa380); `GetUint32`/`SetString`/`SetUint64` não estão no `.node`.
- **95.** Initialize com struct `{1, 1000, 1000}` + máquina de estados (casos 0–13) + logs de sucesso/falha.
- **96.** Lado JS: `main.js` `require(backend_node_path)`, 115 usos de `backend_comm`, literal `'//NvBroadcastBackendComm.node'` na tabela de strings.
- **97.** Bônus do carregador: câmera virtual por memória compartilhada (`NvMxnCltShmConsumer`); `.node` também carrega `avatar_profile.dll`.
- **98.** Chamador do thunk `0x21b5d0`: resolvido como NEGATIVO — 0 referências estáticas nos 6 módulos; busca estática fechada; identidade DESCONHECIDA (runtime / módulo não extraído).
- **99.** Nome de `24290`: DESCONHECIDO; objeto descrito (≥0x30a8 B, não polimórfico, magic-static, acessor `0x2e520` com 133 call sites).
- **100.** SuperRes slot 6: só QualityLevel + Strength; validador Strength [0,1] NaN→0.5 (`170ab0`); default da fábrica QualityLevel=21, Strength=0.5f; range upstream DESCONHECIDO.
- **101.** R34-7: prefixo do log resolvido (linha exata, caminho vivo + fallback) — com C18 (contador A nunca formatado).
- **102.** Mapa completo da vtable do GazeWarp (15/15 slots, `0x1802478c0`).
- **103.** Slot 0: destrutor `13b790` (ordem vtable → slot 5 → `+0x160` → preset → base → delete); C19.
- **104.** Slot 1: criar-efeito-se-nulo `166f00` + `154e10` = `NvAR_Create` lazy (efeito vive no `nvARPose.dll`).
- **105.** Slots 3/4: setter/getter `EyeSizeSensitivity` (clamp 2–6, padrão 3, sujo `+0x1ac`, byte `+0x1ad` de papel DESCONHECIDO).
- **106.** Slot 9: `NvCVImage_Dealloc(nó+0x70)`; `11d6f0`/`11d440` identificados (C20).
- **107.** Slot 14: escritor de `nó+0x14` (8 B); stubs partilhados `fec0`/`ff20`; slot 10 devolve 1.
- **108.** Vtable do FaceTrack `0x180247708` + nó 0x858 + construtor `139a30` (12 tabelas de resolução, 3 sub-nós).
- **109.** Slots 1/2/5 do FaceTrack: fan-out para FaceDetect/Resize/Upscale.
- **110.** Slots 3/4 do FaceTrack: bucket 0–3 + `Strength` (constantes 100/0.01/1.42/1.76/2.5).
- **111.** Slot 6 do FaceTrack: Run (detecção → centro → suavização `161b00` → cache por bucket → upscale/resize).
- **112.** Slots 7/8/9/14 do FaceTrack: bloco de resultados, reset, preset 30/60.
- **113.** Carregador do `nvARPose.dll`: `154740` + `1546d0` + `11a650` (SetDllDirectory, `NV_AR_SDK_PATH`, verificação de assinatura).
- **114.** `Temporal` = 1 só no Upscale (slot 2, `15f260`); nunca no GazeWarp — P-O5 resolvido. **[CORRIGIDO por C22 (36):** `Temporal` = 1 é do **FaceDetect**, não do Upscale — o item passa a "Temporal = 1 só no FaceDetect; nunca no GazeWarp nem no Upscale".**
- **115.** Landmarks fixos em 68 (fábrica escreve `0x44` em `+0x158`; sem caminho para 126).
- **116.** Normalização pela pose NÃO está no Core (0 `quaternion`, sem saída de rotação) — #4 estreitado.
- **117.** Separação `774e0`/`77742`/`779d5` feita e verificada (610/659/56 B).
- **118.** `faceTracking` é uma definição do utilizador (`2e5a0` constrói a lista de efeitos activos).
- **119.** Vtable `0x1802477a0` é do Transfer (não do FaceTrack).

### Rodada 36 (120–140) — fonte: `INSPECAO_BROADCAST_RODADA36.md` §§3.1–3.3

- **120.** FaceTrack+0x648: handle do efeito NvVFX `"Upscale"`; único escritor é o slot 1 do Upscale (`15cef0`) via `NvVFX_CreateEffect("Upscale", &handle)`; slot 3 do FaceTrack aplica-lhe o `Strength`.
- **121.** Slot 8 do FaceTrack: único chamador `13f850` (copia o bloco de resultados do grafo A para o grafo B; chamado só de `126460`, chamado pelo `ResolutionRetarget` `122460` e por `128fb0`).
- **122.** Slot 14 do FaceTrack: único chamador `14c1b0` ("apply post-process parameter preset", float = `(double)struct[+0x18] / (double)struct[+0x20]`, 4 chamadores); hipótese fps 30/60 não provada.
- **123.** Slot 7 do FaceTrack: sem chamador directo; só corre via tail-call do slot 8 (`160a20: jmp *0x38`); D4 da 35 refutada (C24).
- **124.** FaceDetect slot 1 (`15ee30`): `NvAR_Create("FaceBoxDetection", +0x130)`.
- **125.** FaceDetect slot 2 (`15f260`): ModelDir → `NvAR_SetString` → `NvAR_SetCudaStream` → `NvAR_SetU32("NvAR_Parameter_Config_Temporal", 1)` → `NvAR_Load`; erro `"Error setting face tracking mode"` (C22).
- **126.** FaceDetect Run (`15fe90`): `NvAR_SetObject` Input_Image, binding de primeira corrida do array de caixas (`+0x1d0`/`+0x1d8`/`+0x1d9`), `NvAR_Run`; leitor `15f230` confirmado como a 35.
- **127.** Byte `+0x1ad` do GazeWarp = `EnableLookAway` (slot 2 `1672a0`, erro `"Error setting look away"`); o Run só reaplica o `EyeSizeSensitivity` — lookaway só vale no rebuild.
- **128.** 12 tabelas de resolução: `unordered_map<(L,A), unordered_map<bucket, (inW,inH,backW,backH)>>` em FaceTrack `+0x138`; razões 3/4, 2/3, 1/2, 1/3; `ceil` + arredondamento para par; `backW` explica os "+2 px" (C25).
- **129.** `138d00` (836 B) é insert-em-massa FNV-1a (não calcula nada — C26); o cálculo é do `160a30` (fallback); o mapa nunca é estendido em runtime (C27); segundo chamador `0x18013e93d` em `13d790` (tabela byte-idêntica).
- **130.** `11c6c0` (1.017 B) carrega o `NVCVImage.dll` (env `NV_VIDEO_EFFECTS_PATH`, `%ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\`, sem log de sucesso); getter lazy `11c650`, 9 sítios de chamada.
- **131.** `39f20` (11.236 B) = `ProcessMediaFile` offline; `"faceTracking"` é a construção da chave para ler a definição; bónus: `155140` = wrapper lazy do `NvAR_Load`.
- **132.** Setter do prefixo (singleton+0x8) isolado: único setter em `0x6a1ef` via `0x4d450` (directório do exe), um único call site (C29).
- **133.** Caminho final do Core: `...\ui\NvBroadcastCore.dll` (C30); DISCREPÂNCIA: o instalador só tem o Core em `NvMaxineClient/nv/` — sem cópia em `ui/` (pendente P1).
- **134.** Wrappers `0x5e370` (regista o callback `0x5db50` com `(&callback, 8)`) e `0x4f4b0` (Uninitialize com `(&one, 4)`) dissecados até o `call *%rax`.
- **135.** Máquina de estados `0x57110`: 14 casos (0–13) + switch interno de drain (códigos 1–13) — mapa completo; case 7 = remetente do payload da chave 36.
- **136.** Tabelas de ponteiros do `.node` × RVAs do Core: NEGATIVO — 14 entradas todas internas ao `.node`, zero VAs/RVAs do Core; chamador do thunk `0x21b5d0` não está no `.node`.
- **137.** DLLs não verificados FECHADOS: nenhum módulo do payload chama `NVMXNCLT_GetUint32`/`SetString`/`SetUint64` nem referencia `NvBroadcastCore` além do `.node` (36 entradas testadas).
- **138.** Candidato `0x5b170` REFUTADO como SuperRes QualityLevel — é o worker do SetObject (handler da chave 36, configuração de vídeo/frame de saída); `0xfec0` é stub de 3 bytes, não memcpy (C28).
- **139.** Mapa chave→tamanho do SetObject do Core (`0x9ab0`) completo + dispatch do worker `0x5b170` (chaves 4–87, 34 entradas); remetente da chave 36 = case 7 da máquina de estados.
- **140.** O app NÃO envia QualityLevel (0 ocorrências no renderer JS, `main.js` e `.node`); `qualityMode` é booleano (padrão false); único QualityLevel na cadeia é o default de fábrica 21 (item 100).

### Rodada 37 (141–161) — fonte: `INSPECAO_BROADCAST_RODADA37.md` §§3.1–3.3

- **141.** Hipótese fps 30/60 (item 122 da R36) PROVADA: o float do slot 14 é o fps (num/den do formato de entrada); o slot 14 (`161920`) é um selector de preset por vizinho mais próximo com chaves 30 e 60 (29,97 → 30; 59,94 → 60).
- **142.** Writers de `grafo+0x1a0/+0x1a8`: `122460` (ResolutionRetarget) e `125c70` (init do processador local), ambos copiando em qword `grafo+0x114/+0x118` (fps num/den) para o bloco de preset em `grafo+0x188`.
- **143.** Layout do struct de formato de vídeo (0x80 B, `grafo+0x108`): inW/inH `+0x10c/+0x110`, fps num/den `+0x114/+0x118`, outW/outH `+0x11c/+0x120`, `+0x1c` = 21 (QualityLevel), `+0x20` = 0.5f (Strength); `122200` é o getter de fps; `grafo+0x230` = contagem de quadros de 5 s (`fps * 5.0`).
- **144.** Origem a montante do fps: app JS → .node (caso 7) → SetObject(36, 0x50 B) → worker `0x5b170` caso 36 (`movups` em `0x5bc94` → `sessão+0x3058/+0x305c`) → `33830` → `20e70` → `7d800` (reconfiguração live) → `115310` → `12cd70` → `122460` → `121d30` → preset → `14c1b0` → slot 14.
- **145.** `13d790` É o copy constructor do FaceTrack (reconstrói tabelas de resolução e sub-nós do zero, zera handles, delega a cópia de estado a `160b40`); `13fc00` é o cloner (único chamador `0x1801291b3` em `128fb0`).
- **146.** `126460` É o orquestrador de reconcile/rebind do grafo (três modos: fresh/incremental/resolution-retarget; sincronização inter-grafos via `13f850`; nome candidato `NodeGraphRetention::reconcile`).
- **147.** `grafo+0x108` = campo `+0x00` do struct de formato; é 0 no caminho live (ctor `20f90` zera, `33830` nunca escreve, `076bc0` preserva) — nome/semântica exacta DESCONHECIDA (parcial).
- **148.** Ctor do struct de formato `20f90`: defaults `+0x1c = 21` (QualityLevel) e `+0x20 = 0.5f` (Strength) — confirma o default de fábrica do SuperRes (R35 item 100).
- **149.** Setter do slot 3 é `13cd00` (`13ccc0` é um wrapper diferente, chama `1668f0`); `reg+0x3c` (clamp [2,6], sentinela −1 → 3) → `nó+0x1a8` (EyeSizeSensitivity); `reg+0x40` (byte) → `nó+0x1ad` (EnableLookAway); limpa `nó+0x10`.
- **150.** Writer de `reg+0x40` (EnableLookAway): nenhum writer directo único no Core; o valor viaja como `registo+0x58` nos registos de preset de 0x2c0 bytes, default 0 (off) — writer de um valor não-zero DESCONHECIDO (empacotamento no .node addon).
- **151.** O executor NÃO re-executa o slot 2 após mudança de parâmetro: `14d110` só chama slots 11/12, `1478c0` só o slot 6 (Run), o Run do GazeWarp reaplica só o `EyeSizeSensitivity`; o slot 2 só re-executa num reconcile completo — **v0.4 item 94 CONFIRMADO**.
- **152.** Consumidor do flag `nó+0x10` do GazeWarp (limpo pelo setter `13cd00`): DESCONHECIDO (suspeita: gating no setup genérico).
- **153.** Discrepância `ui\` vs `nv\` RESOLVIDA: o script NVI2 (`NvMaxineClient.nvi`, linhas 121/122/193) achata `ui\` e `nv\` em `%ProgramFiles%\NVIDIA Corporation\NVIDIA Broadcast`; exe, Core e `.node` ficam lado a lado; não há `ui\` instalado.
- **154.** Thunk `0x21b5d0` FECHADO como inalcançável a partir do Core: zero referências estáticas (qword, `lea`, `.pdata`, `.data`, COM); 140 thunks irmãos também sem referências; alvo `0x76d80` = libertar o objecto via `115280` e depois `free` do holder.
- **155.** Range do `QualityLevel` RESOLVIDO (docs públicos VFX SDK): valores válidos 0–4, 8–11, 12–15, 16–19, 21, 23 (reservados 5–7, 20, 22); default de fábrica 21 = `STREAMING_MEDIUM`, confirmado no Core (factory `0x13c18e`, setup `0x16f5e0` → `NvVFX_SetU32("QualityLevel", 21)`); único escritor do campo `+0x188` é o default de fábrica; sem validação/clamp no setup.
- **156.** Objecto central do MTC Core (`0x2b2f70`, dtor `0x24290`): papel totalmente caracterizado (init real `0x36d70`, threads `0x2b450`/`0x36cd0`/`0x377d0`/`0x36d50`, telemetria `0x344c0`/`0x347e0`, fallback OTA `0x3e480`, melhor GPU `0x2d9a0`, 33 MB em `+0x2f10`) — nome C++ DESCONHECIDO (pista não provada: `NvMxnClt_CoreMain`).
- **157.** Struct de 0x170 B do argumento do thread offline: cadeia `NVMXNCLT_SetObject → 0x5b170 → 0x39f20 → factory 0x12b50 → _beginthreadex → 0x16640 → 0x33a40` (InitLocalProcessorOffline); layout completo; trampolim `0x16610`; é o thread offline de arquivo de mídia, não o loader live.
- **158.** `0xf66bc` = `__acrt_GetModuleFileNameA` (CRT VS2019), chamado por `_configure_narrow_argv` (`0xea47c`) — não é código do app nem do loader.
- **159.** Mapa chave→remetente das 19 SetObject directas do `.node` fechado 19/19 (JS: `IsUserAuthenticated`→38, `processMediaFile`→75, `stopProcessMediaFile`→77, `InvokeCameraSetting`→50, `SendPerfEvent`→60, `SendCrashEvent`→61, `SendClickEvent`→64, `SendMcpEvent`→86, `SendStreamDeckEvent`→87, `StartAudioDump`→73, `StopAudioDump`→74; internas NativeMediaPreview: 80, 81×6, 82).
- **160.** Tabela effectId→tipo do `.node`: **`eyeContact` = tipo 8** (15 entradas em `.rdata 0x149f60`).
- **161.** Origem do ModelDir: cadeia até ao slot 2 fechada (FaceDetect/GazeWarp slot 2 recebem o ModelDir como `param_3` → `NvAR_SetString("NvAR_Parameter_Config_ModelDir", …)`; FaceTrack slot 2 faz fan-out com cópias para FaceDetect/Upscale/Resize) — chamador do FaceTrack slot 2 e origem do VALOR DESCONHECIDOS (parcial). *(38: os 514 sites `call *0x10(%reg)` foram triados por função — chamador não encontrado; varredura JSON completa sem chave ModelDir; ver itens 183–185.)*
### Rodada 38 (162–191) — fonte: `INSPECAO_BROADCAST_RODADA38.md` §3

- **162.** Builder de `+0x00 = 1` ENCONTRADO: `12b5b0` (BackgroundSourceSwap), dois sítios (`12b90c` struct na pilha, `12c3f1` directo em `sessão+0x80`).
- **163.** `+0x00` = flag booleano de origem (0 = câmara live, 1 = fonte de fundo); 7 consumidores censados; nome C++ exacto DESCONHECIDO (parcial).
- **164.** Os outros 8 call sites de `121d30` só copiam/preservam `+0x00`; `sessão+0x310` = cópia guardada de `sessão+0x80`; `121d30` copia `+0x6c` e `+0x6d`, não o gap `+0x24` (C36).
- **165.** Writer de lookaway ≠ 0 NÃO encontrado — DESCONHECIDO (zero `lookAway` em Core/`.node`/JS; registo construído a zero; lookaway = 0 em todos os efeitos).
- **166.** Consumidor de GazeWarp `nó+0x10` NÃO encontrado — DESCONHECIDO (C41: os 514 sítios não são wrappers de setup de nó).
- **167.** `136910` = registador das superfícies do preset (4× `NvCVImage_Alloc` BGRA/U8, fill preto opaco); 3 chamadores (C37).
- **168.** `1377c0` = limpeza do bitset (único chamador `126460`); significado dos bits DESCONHECIDO.
- **169.** `137460` = registador tudo-ou-nada de surface specs de 20 B (só kind 7/VIGNETTE na prática, C38); bitmask de tipos = bits 1, 4, 6, 7, 12, 19 (C40).
- **170.** `1376b0` = limpeza do vector de entradas de 24 B ("double Dealloc" não é bug).
- **171.** Elenco de apoio do singleton: `125b70`/`133b20`/`137880`/`1389b0`/`134290`/`137c10`/`1223a0`/thunks lazy/`19e4f0`; layout consolidado; `+0x58` = `imagem1+0x20` (C39); enums NvCVImage (BGRA=7, U8=1, CPU pinned=1, GPU=2 — por ordem de declaração).
- **172.** `12b5b0` = BackgroundSourceSwap (5.347 B), de PushVideoFrame `12b070` via trampolim `0x115300`; fluxo completo, thread `0x16610`, estados 2/3, blob de presets 0x2b8 B.
- **173.** Origens restantes do struct de formato: tabela de escritores de `sessão+0x80`; fps de `sessão+0x288/+0x28c` senão `+0xc/+0x10` (30/1); writer de `+0xc/+0x10` a montante DESCONHECIDO.
- **174.** fps RESOLVIDO (transporte + omissão): `selectedResolution.framerateNumerator/Denominator` verbatim, omissão 30/1, zero constantes 30000/1001; valor por câmara só por captura live (parcial).
- **175.** `122200` (getter de fps) tem exactamente 2 chamadores directos (`122460`, `1286a0`).
- **176.** Thunk `0x21b5d0` fora do Core: zero referências em 28 módulos do instalador — fechado dentro e fora do Core.
- **177.** VSR slot 2 (`0x16ee30`) = init/load (stream `+0x18`, ModelDir `+0x190`, `NvVFX_Load`; não escreve `+0x188`).
- **178.** VSR slot 3 (`0x170c30`) = parameter setter E ESCREVE `+0x188` (QualityLevel) e `+0x18c` (Strength, clamp [0,1]) — C44/C45; chamador entre 132 sites não isolado.
- **179.** Custom actions `SetInstallDirPermissions`/`RunTimeConfig` = só permissões/config; DLL sem import `CopyFile`.
- **180.** Nome C++ do singleton `0x2b2f70` continua DESCONHECIDO (parcial); C46: `0x30e50`/`0x31180` não são singletons (handlers de adaptador de display); dtor sem join de `+0xf708`.
- **181.** `+0x98` nomeado (`bnr`/`rec`/`studio_voice`/…); C47: `+0x18` = config combinada de media source; strings de `+0x18`, `shared_ptr` e `+0xd0` sem nome (parcial); `0x7d390` = `initAudioProcessorOffline`.
- **182.** Chave 74 nomeada (`stopAudioDump`/`stopLocalAudioDump`); chave 60 papéis caracterizados, nomes literais DESCONHECIDOS; chave 81 origens + enum 1–6, nomes literais DESCONHECIDOS (parcial).
- **183.** Chamador do FaceTrack slot 2 NÃO encontrado — DESCONHECIDO (514 sites triados por função).
- **184.** Varredura JSON completa: `0x2c9f0` só lê `av_stream_dump_config`; `0x19aec0`/`0x91840` só thresholds e `effect_processor_type` — nenhuma chave ModelDir.
- **185.** Origem do VALOR do ModelDir NÃO encontrada — DESCONHECIDO (excluída de .node, 19 SetObject, `global_config.*`, worker `0x5b170`, máquina de estados).
- **186.** Não há equivalente live do loop de callback offline `0x7e120` tipo 2; init live por descompilar por inteiro (parcial).
- **187.** `151410`/`1517c0` chamam o slot 2 do próprio nó frame-gen com a string em `+0x188`; `0x16a070` é ele próprio um slot 2 de pai.
- **188.** `0x91840` descompilado: lê só `effect_processor_type`.
- **189.** Packer do `.node` começa em `0x51ca0` (não `0x51c40` — C43); struct de efeito de 0x58 B; sem `lookAway`.
- **190.** Ghidra: 8/9 resolvido por projecto fresco; só `0x9820` persiste (parcial); regra nova em `SETUP_GHIDRA.md` §8.
- **191.** Alvo `0x76d80`: negativo mantém-se (nenhum chamador directo além do thunk; nenhuma vtable noutro módulo).


### Rodada 39 (192–240) — fonte: `INSPECAO_BROADCAST_RODADA39.md` §3

- **192.** `rsp+0x128` em `12b5b0` = campo `+0x38` do contentor embutido do struct de formato; gate do blob constante-verdadeiro no caminho principal (C50).
- **193.** `076bc0` NÃO é cópia de 256 B — 9 dwords `+0x00..+0x20`, contentor em `+0x28`, campos até `+0x78` (C50).
- **194.** Chamadores do trampolim `0x115300` ENCONTRADOS: `0x79e80`/`0x79ea0` via accessor do singleton `0x2e520` → `0x1802b2f70`.
- **195.** Nome C++ de `+0x00` e writer de `sessão+0xc/+0x10` — DESCONHECIDOS (parcial); só o ctor da sessão ou um trace em runtime os dariam.
- **196.** `13cd00` = slot 3 do GazeWarp (setter de EyeSizeSensitivity), NÃO writer de `registo+0x58` (C48).
- **197.** `0x132dc0` não é limite de instrução; `1322e0` = pop do QueueManager (C49).
- **198.** Header do registo mapeado: registos de efeito têm 0x2c0 B; `+0x00` = dword do tipo de efeito; `+0x08..+0x2c0` = blob de parâmetros.
- **199.** Cadeia do lookaway completa até ao NvAR (`param+0x40` → slot 3 `13cd00` → `nó+0x1ad` → slot 2 `1672a0` → `EnableLookAway`); writer de lookaway ≠ 0 continua DESCONHECIDO (parcial).
- **200.** `0x16a070` = slot 2 do Vignette; mapa completo das 12 vtables de nós na `.rdata` (15 slots cada, RTTI); AIGS tem 15 slots, não 12 (C51, C54).
- **201.** `16a070` (slot 2 do Vignette), `13cd50` (slot 3 do Vignette), `13cdc0` (slot 12 do AIGS) descompilados.
- **202.** Consumidor de GazeWarp `nó+0x10` continua DESCONHECIDO (parcial); `15e5e0` é fantasma de dessincronização do objdump (C53).
- **203.** Chamador do FaceTrack slot 2 ENCONTRADO: `0x144d80`, dispatcher de slot 2 por nome de efeito, chamado pelo linker `149c80` em 4 sítios; ModelDir copiado em todos os níveis.
- **204.** Chamadas de slot 2 dentro dos nós: FaceTrack `160d30` (3 sub-nós), helpers `161f80`/`15b9c0`; chamadas de slot 2 são indirectas por registo (grep `call *0x10(%reg)` encontra zero em código de grafo).
- **205.** `16390` = helper de inserção de stream `std::basic_ostream`, NÃO walker (C52); `Disasm16390.java` falha a compilar.
- **206.** 132 sítios `call *0x18` triados — chamador do VSR slot 3 continua DESCONHECIDO (parcial).
- **207.** Achados incidentais (diretriz 22:34): `076000` = lookup/insert de unordered_map; accessor `0x2e520` → `0x1802b2f70`; fallback `0x3cb80`; `13c720` = setter de string de nó.
- **208.** Origem do VALOR do ModelDir RESOLVIDA: sistema OTA — `0x130ad0`/`getOTAPaths` → static 15×260 B (`0x1802ac400`) → blob no grafo (`126460`) → `144d80` → slot 2 → `NvAR_SetString`.
- **209.** Quatro carregadores de DLL partilham o slot 0 do static como directório base do SDK (nvAR/NVCVImage/nppidei/nppig; env vars, registo `RBXInstallLocation`, `%ProgramFiles%`).
- **210.** Censo `GetModuleFileName`: avenida REFUTADA para o ModelDir (5 sítios do Core + 4 do `.node`, nenhum constrói caminho de modelo) (C57, C60).
- **211.** Censo de chamadores de slot 2 corrigido: `0x10a960`/`0x10ae00`/`0x10dc70` são walks de buckets de mapa (C67); `0xf1cef` por resolver (parcial).
- **212.** Nome do singleton: avenida RTTI FECHADA — singleton não-polimórfico, sem nome no binário; `NvMxnClt_CoreMain` não existe no RTTI (C58) (parcial).
- **213.** Copy/move ctors dos sub-structs do struct de 0x170 B (`0x20c50`/`0x20d00`/`0x20e70`) resolvidos por desmontagem manual; Ghidra falha neles mesmo em projecto fresco (C64) (parcial).
- **214.** Thread proc `0x16610` = trampolim genérico de `_beginthreadex` (C61).
- **215.** `0x19e4f0` = release refcounted com sync de stream CUDA quando o tracing está activo; classe do objecto DESCONHECIDA (parcial).
- **216.** Papéis restantes: `076000` = insert de unordered_map (C55); `04e1b0` = crescimento de vector; `1206f0` = insert de mapa (contrato DESCONHECIDO); `122370` = submit do queue-manager; `1285a0` = cópia de registo 0x2b8 B + fixup VSR (C63); `134220`/`11d780`/`1055e0`/`137990`/`139050`/`13c720`/`13cad0` (parcial).
- **217.** Campos do singleton: `+0x138/+0x140` vector de `NvCVImage*`; `+0x150/+0x158` segundo intervalo (tipo DESCONHECIDO); `+0x168` 5.ª imagem; `+0x30` = contagem de bits do bitset (C66) (parcial).
- **218.** Reconcile `0x126460`: branch `0x1272a6` RESOLVIDO (guarda de 3 vias + lookup `0x121000` + pertença `0x128380`); bloco VSR caracterizado; contratos de `0x136910`/`0x121000`/`0x128380` por descompilar (parcial).
- **219.** `0x151410` = FrameGeneration::ProcessFrame (multiplier clamp [2,4], contador 300, ModelDir em `+0x188`); `0x1220d0` = destrutor do FrameGeneration (C65).
- **220.** (Re)inicializadores do grafo `0x1453e0`/`0x149c80`, duplicação do FaceTrack `0x13fc00`, ctor/copy-ctor do FaceTrack; significados dos campos das tuplas por resolver (parcial).
- **221.** Achados incidentais (B): 3 globais `std::wstring`, exports (38 — ver C74), etc.
- **222.** Causa do Ghidra em `0x9820` RESOLVIDA: erro de endereço (`18009820` em vez de `180009820`); analisador já tinha criado as funções (C68–C70).
- **223.** `NVMXNCLT_InitializeMaxineThinClientCore` descompilado: valida `param_1 != 0`, exige `param_2 == 0x28` (40 B), delega a `0x36d70`.
- **224.** Janela de exportações 0x9600–0x9ab0 mapeada (10 exports NVMXNCLT); DLL tem 38 exports no total (C74).
- **225.** G13: despacho de blending no host mapeado — registrador `1567e0` (15 kernels), despachador `0x134470`, OverZero/OverConstant `1562f0`, modos 2=Multiply / 7=DarkenAlpha.
- **226.** G13: semântica documentada do operador "over" (NvCVImage API Guide): src-over-bg/constante, fonte não pré-multiplicada, alfa do destino intocado.
- **227.** G13: fórmula exacta por píxel continua DESCONHECIDA — vive no SASS; PTX 8.7/sm_52 existe no fatbin mas sem `.entry` dos kernels de composite; sem `cuobjdump`/`nvdisasm` no servidor (parcial).
- **228.** G13: âmbito corrigido — kernels de composite são o compositor de fundo, NÃO o blend do remendo ocular.
- **229.** G7: números do STED verificados contra o artigo (DenseNet, 128×128, 5 blocos, growth 32, bottleneck 2×2, embeddings 1024/16×2/16×3, λR=200 λF=20 λPL=5 λEC=2 λD=2, PatchGAN 70×70/14×14, GazeCapture 1.474 participantes).
- **230.** G7: números do STED NÃO são os do modelo Maxine — remendo único 256×64, ~4M imagens, 25% sintéticas (C72).
- **231.** G9: desenho de oclusão verificado — flag `DetectClosure` on/off (default On AR SDK / 0 NIM), nunca ajustado pelo Broadcast; sem limiar numérico no executável.
- **232.** G14: papel dos 3 IDs NvAPI refinado — resolvidos em `0x19a0c0` via `nvapi_QueryInterface` (globais `0x2d5468`/`0x2d5488`/`0x2d5490`; `ebx==0` → Initialize / `ebx==1` → mistério(1)); VAs corrigidos (C71).
- **233.** G14: nomes dos 3 IDs continuam DESCONHECIDOS (parcial); não estão no header público MIT.
- **234.** G15: `nvbcast_vfx_rl` consolidado, sem razão exacta; 3 hipóteses inalteradas (parcial).
- **235.** G20: negativo reforçado — sem limites de duração/tamanho no instalador; "file too large" é entrada genérica do CRT; sem `NvVFX.dll` no servidor (parcial).
- **236.** QualityLevel: 2ª confirmação independente — VFX Python Bindings IntEnum + VFX SDK 1.3.0 PDF §8 (mesma tabela; reservados 5–7, 20, 22; default 21 = STREAMING_MEDIUM).
- **237.** QualityLevel: NÃO há tabela de valores/switch no Core — valor carregado em bruto de `+0x188` e passado a `NvVFX_SetU32`; só o retorno é verificado.
- **238.** R39-13: numeração 1–48 NÃO reconstruível (235 subsecções R2–31, 205 marcadores RESOLVIDO, nenhuma granularidade dá 48); manter sem numeração (G18 FECHADO como veredicto negativo).
- **239.** R39-12: pendências de teste live registadas (fps por câmara, G10 latência real, G21 v0.4) — nada instalado nem corrido.
- **240.** Achados incidentais (C): 38 exports (incl. `NvOptimusEnablement`), casos de falha do STED, PTX 8.7/sm_52, caminho de erro do QualityLevel, allowlist de extensões no `main.js`.



### Rodada 40 (241–690) — fonte: `INSPECAO_BROADCAST_RODADA40.md` §3

- **241.** Base do parâmetro do slot 3 PROVADA: blob do entry em +0x18; lookaway = blob+0x40 *(A1, R40-A_lookaway_slot3_f1cef.md)*
- **242.** Caminho 12b5b0: blob+0x40 = 0, provado *(A2, R40-A_lookaway_slot3_f1cef.md)*
- **243.** Nó novo no mapa grafo+0x60 nasce com lookaway 0 *(A3, R40-A_lookaway_slot3_f1cef.md)*
- **244.** Cadeia completa dos registros: nenhum código do Core escreve blob+0x40 *(A4, R40-A_lookaway_slot3_f1cef.md)*
- **245.** 0xc3bf0 RESOLVIDO: probe MDFLIO + init de struct de mídia *(A5, R40-A_lookaway_slot3_f1cef.md)*
- **246.** nó+0x10 é flag byte "inicializado/carregado" por efeito; GazeWarp: SEM leitor e SEM escritor de =1 *(A6, R40-A_lookaway_slot3_f1cef.md)*
- **247.** Dispatcher de slot 3 ENCONTRADO: 0x14c1b0 *(A7, R40-A_lookaway_slot3_f1cef.md)*
- **248.** 129510 caracterizado: "Setting effect parameters for N effects" *(A8, R40-A_lookaway_slot3_f1cef.md)*
- **249.** 0xf1cef: dispatcher de jump-table de 6 vias, SEM loop; sem caller estático *(A9, R40-A_lookaway_slot3_f1cef.md)*
- **250.** 0x136910 RESOLVIDO: alocador de superfícies de pós-processamento do singleton *(A10, R40-A_lookaway_slot3_f1cef.md)*
- **251.** 0x121000 RESOLVIDO: map FIND do preset-map (grafo+0x130) *(A11, R40-A_lookaway_slot3_f1cef.md)*
- **252.** 0x128380 RESOLVIDO: map CONTAINS *(A12, R40-A_lookaway_slot3_f1cef.md)*
- **253.** Funções "escondidas" no gap .pdata 0x13ca62–0x13cb1f *(A13, R40-A_lookaway_slot3_f1cef.md)*
- **254.** 0x1206f0 RESOLVIDO: `unordered_map<int,24B>::insert` *(A14, R40-A_lookaway_slot3_f1cef.md)*
- **255.** Semântica do mapa 1206f0 (parcialmente fixada) *(A15, R40-A_lookaway_slot3_f1cef.md)*
- **256.** 0x13c720 RESOLVIDO: setter de string que escreve DIRETO (não chama slot 4) *(A16, R40-A_lookaway_slot3_f1cef.md)*
- **257.** 0x120220 RESOLVIDO: `unordered_map<int, registro-0x2c0>::emplace` (grafo+0x60) *(A17, R40-A_lookaway_slot3_f1cef.md)*
- **258.** 0x121df0 RESOLVIDO: helper "registrar nó" (vector 40 B + mapas) *(A18, R40-A_lookaway_slot3_f1cef.md)*
- **259.** 0x130100 RESOLVIDO: "NodeGraphRetention / update params" *(A19, R40-A_lookaway_slot3_f1cef.md)*
- **260.** 0x12f330 RESOLVIDO: "SetEffectCombinations" (entry do reconcile) *(A20, R40-A_lookaway_slot3_f1cef.md)*
- **261.** Achados incidentais (regra A11): 144bf0: find por tipo de efeito no node-manager, com fallback; 128460: tabela switch int→const-dword*; 122460: orquestrador que dispara o reconcile; 123b90: helper de limpeza de mapa/lista; 115590: wrapper fino de 130100; node: string "eyeContact" e lookup de ID; 136910: terceiro caller em fn 0x137c10; 11fce0 / 11ff60: variantes de map find *(A, bundle de incidentais, R40-A_lookaway_slot3_f1cef.md)*
- **262.** O struct +0xd0 É o struct de formato (0x90 B) — RESOLVIDO *(B1, R40-B_names_singleton_session.md)*
- **263.** Strings de +0x18/+0x38 e shared_ptr de +0x70/+0x78 do media-source: VAZIOS em todo o caminho offline — RESOLVIDO (parcial: conteúdo/nome DESCONHECIDO) *(B2, R40-B_names_singleton_session.md)*
- **264.** Audio-config (+0x98) e desc+0x34: cadeia completa — RESOLVIDO (nome do dword DESCONHECIDO) *(B3, R40-B_names_singleton_session.md)*
- **265.** Chave 60 (SendPerfEvent): builder do Core descompilado; nomes literais DESCONHECIDOS (parcial) *(B4, R40-B_names_singleton_session.md)*
- **266.** Chave 74 (StopAudioDump): 6 string_views mapeadas às fontes; conteúdos DESCONHECIDOS (parcial) *(B5, R40-B_names_singleton_session.md)*
- **267.** Chave 81 (NativeMediaPreview progress): nomes dos estados 1–6 DESCONHECIDOS (parcial, sem mudança) *(B6, R40-B_names_singleton_session.md)*
- **268.** 0x1bb00c = `_Cnd_do_broadcast_at_thread_exit` (CRT) — RESOLVIDO *(B7, R40-B_names_singleton_session.md)*
- **269.** 0x1ba970 = `GetCurrentThreadId`; 0x1b4388 = `EnterCriticalSection` — RESOLVIDO (parcial: 0x1b4394 candidato) *(B8, R40-B_names_singleton_session.md)*
- **270.** Classe do objeto de 0x19e4f0: DESCONHECIDO (parcial) *(B9, R40-B_names_singleton_session.md)*
- **271.** Nome C++ do singleton (0x2b2f70): DESCONHECIDO (parcial, sem mudança) *(B10, R40-B_names_singleton_session.md)*
- **272.** A "sessão" é o objeto de 0x928 B apontado por singleton+0x26a8; o processador é o objeto embutido em singleton+0x2668 — RESOLVIDO (parcial: ctor do objeto 0x928 B, ver B23) *(B11, R40-B_names_singleton_session.md)*
- **273.** Formato +0x00 (background-origin flag): WRITER ENCONTRADO — RESOLVIDO (nome C++ DESCONHECIDO) *(B12, R40-B_names_singleton_session.md)*
- **274.** Sessão+0xc/+0x10 (fps num/den): leitores confirmados com fallback 30/1; WRITER DESCONHECIDO (parcial) *(B13, R40-B_names_singleton_session.md)*
- **275.** 0x2c9f0 é um loader de config, não fábrica de sessão — RESOLVIDO (incidental, R40-9) *(B14, R40-B_names_singleton_session.md)*
- **276.** Sub-nós FaceTrack: construídos EM PLACE pelo ctor 139a30 — RESOLVIDO *(B15, R40-B_names_singleton_session.md)*
- **277.** Chamadores de 161f80/15b9c0: RESOLVIDO (via slot 2 da vtable) *(B16, R40-B_names_singleton_session.md)*
- **278.** Flag +0x128 no contexto de ligação de 149c80: escrita pelo PRÓPRIO 149c80 — RESOLVIDO *(B17, R40-B_names_singleton_session.md)*
- **279.** Tuplas de config dos sub-nós FaceTrack: significados RESOLVIDOS *(B18, R40-B_names_singleton_session.md)*
- **280.** Extras do ctor FaceTrack: tabela de defaults verificada no DLL — RESOLVIDO (parcial: significado não provado) *(B19, R40-B_names_singleton_session.md)*
- **281.** 0x21060/0x21590 NÃO são writers de sub-nós FaceTrack — RESOLVIDO (incidental) *(B20, R40-B_names_singleton_session.md)*
- **282.** 0x1ba954: helper de fecho de handle; 0x1b4354: dispatch CRT — RESOLVIDO (parcial, incidental) *(B21, R40-B_names_singleton_session.md)*
- **283.** 0x16820 é um segundo thread proc mínimo que chama 0x1bb00c — REGISTRADO (incidental) *(B22, R40-B_names_singleton_session.md)*
- **284.** Inicializador da sessão em 0x14da0: NÃO DESCOMPILÁVEL (parcial, DESCONHECIDO) *(B23, R40-B_names_singleton_session.md)*
- **285.** R40-11: `Disasm16390.java` CORRIGIDO e VERIFICADO — os 5 endereços da classe de dessincronização descompilam *(C1, R40-C_ghidra_sass_housekeeping.md)*
- **286.** R40-11 (auto-correcção desta parte): as minhas primeiras sondas a `0x11c000`/`0x10cdb0` repetiram o erro de endereço da R38 — ao contrário *(C2, R40-C_ghidra_sass_housekeeping.md)*
- **287.** R40-12: `0x11c000` (getOTAPaths, wrapper) e `0x11b760` (executor NGX) DESCOMPILADOS *(C3, R40-C_ghidra_sass_housekeeping.md)*
- **288.** R40-12: dword OTA `0x71` — cadeia no lado do Core FECHADA; significado dentro do NGX, DESCONHECIDO *(C4, R40-C_ghidra_sass_housekeeping.md)*
- **289.** R40-12: static `+0x04` = −1 — NENHUM leitor nem escritor em `.text`; DESCONHECIDO *(C5, R40-C_ghidra_sass_housekeeping.md)*
- **290.** R40-12: slots OTA 2, 3, 5, 6, 9–13 — SEMPRE VAZIOS (spares sem escritor); só 6 slots são escritos *(C6, R40-C_ghidra_sass_housekeeping.md)*
- **291.** R40-12: fórmula SASS por píxel — PENDÊNCIA DE FERRAMENTA (sem CUDA neste servidor) *(C7, R40-C_ghidra_sass_housekeeping.md)*
- **292.** R40-12: as globais `std::wstring` são QUINZE, não três — todas inicializadas a `L"NVIDIA Broadcast"` *(C8, R40-C_ghidra_sass_housekeeping.md)*
- **293.** R40-12 (incidental, regra A11): tabela de 10 ponteiros `wchar_t*` em `0x1802ad348` *(C9, R40-C_ghidra_sass_housekeeping.md)*
- **294.** R40-12 (incidental, regra A11): IAT corrigida por leitura directa dos thunks — 3 identificações erradas desfeitas *(C10, R40-C_ghidra_sass_housekeeping.md)*
- **295.** R40-12 (incidental, regra A11): o par `0x11c180`/`0x11c1cf` lê valores NGX do registo *(C11, R40-C_ghidra_sass_housekeeping.md)*
- **296.** R40-13: pendências live VERIFICADAS contra o PLANO e RECLASSIFICADAS como FIM DE FILA (A16) *(C12, R40-C_ghidra_sass_housekeeping.md)*
- **297.** R40-14: housekeeping — C48–C75 VERIFICADOS (spot-check), roteiro e total confirmados, 2 discrepâncias *(C13, R40-C_ghidra_sass_housekeeping.md)*
- **298.** Conformidade REGRAS.md (A1–A16, C1–C7): NENHUMA divergência *(C14, R40-C_ghidra_sass_housekeeping.md)*
- **299.** Cross-check das Rodadas 33–38 (o que a R39 não tocou) *(D1, R40-D_crosscheck_incidental.md)*
- **300.** Varredura incidental: termos oculares (Core + `.node` + `main.js`) *(D2, R40-D_crosscheck_incidental.md)*
- **301.** Censo de funções (`.pdata`) *(D3, R40-D_crosscheck_incidental.md)*
- **302.** Varredura de logs frame/latência/fps/fila + mecanismo do aviso *(D4, R40-D_crosscheck_incidental.md)*
- **303.** R35 item 94 (7 wrappers `NVMXNCLT_*`; `GetUint32`/`SetString`/`SetUint64` ausentes no `.node`): CONFIRMADO.** `strings` no `.node`: exactamente 7 nomes (`GetObject`, `GetUint64`, `InitializeMaxineThinClientCore`, `SetCoreBackendMetadata`, `SetObject`, `SetUint32`, `UninitializeMaxineThinClientCore`) + 2 strings de erro; `GetUint32`/`SetString`/`SetUint64` = 0 ocorrências. IAT `GetProcAddress` (`0x *(D5, R40-D_crosscheck_incidental.md)*
- **304.** R35 item 115 (Landmarks = 68): CONFIRMADO, com a cadeia completa.** `movl $0x44,0x158(%rbx)` existe em `0x13c01a`, dentro da factory `0x13bbc0` (2.412 B) — é a inicialização do campo, não o slot 2. O slot 2 do GazeWarp (`1672a0`) consome-o: `0x167c42: mov 0x158(%r14),%r8d` → `lea "NvAR_Parameter_Config_Landmarks_Size"` (VA `0x180249f90`) em `0x167c49` → `call 0x155670` (NvAR_SetU32). Em falha, a s *(D6, R40-D_crosscheck_incidental.md)*
- **305.** R36 item 135 (máquina de estados `0x57110`, 14 casos 0–13): CONFIRMADO.** `node_dis.txt`: `movslq 0x70(%rcx),%rax; cmp $0xd,%eax; ja 0x180057c0a` + jump table em `0x57c38` (14 int32, lidos do `.node`): casos `0x57179`, `0x57be8`, `0x572d4`, `0x572f9`, `0x5731d`, `0x57535`, `0x57759`, `0x5788a`, `0x5790d`, `0x579fc`, `0x57a61`, `0x57b59`, `0x57bb8`, `0x57bd0`. Caso 0 = Initialize com struct `{1, 10 *(D7, R40-D_crosscheck_incidental.md)*
- **306.** R36 item 129/C26 (`138d00`: só 2 sítios; chamador `0x13e93d` em `13d790`): CONFIRMADO.** `grep "call 0x180138d00"` = exactamente 2: `0x13abb8` (fn `0x139a30`, ctor do FaceTrack, 4.974 B) e `0x13e93d` (fn `0x13d790`, copy ctor do FaceTrack, 5.477 B). *(D8, R40-D_crosscheck_incidental.md)*
- **307.** R36 item 140 (o app NÃO envia QualityLevel): CONFIRMADO, com caveat.** `"QualityLevel"` = 0 ocorrências em `strings` do `.node`, 0 em `main.js` (191.173 B), 0 em `node_dis.txt`. **Caveat:** o bundle do renderer (`main.9a096b52.js`, 6.632.460 B) **não está extraído neste servidor** (R39 item 235) — a afirmação vale para os ficheiros presentes; o bundle continua por verificar quando estiver disponív *(D9, R40-D_crosscheck_incidental.md)*
- **308.** R37 item 141 (slot 14 `161920`, tabela de presets 30/60; `14c1b0` divide doubles): CONFIRMADO.** Tabela em `.rdata` RVA `0x249a30` (fileoff `0x248630`): entrada 0 = `(30, 25, 20, 30, 0.2f, 0.08f)`; entrada 1 = `(60, 50, 40, 60, 0.2f, 0.08f)` — exactamente como a R37. `lea …,%rdx # 0x180249a30` em `0x161933` (dentro de `161920`). `14c1b0`: `cvtsi2sd` ×4 + `divsd %xmm1,%xmm0` em `0x14c38d` (fps = nu *(D10, R40-D_crosscheck_incidental.md)*
- **309.** R37 item 150 (nenhuma chave `"lookAway"` no DLL): CONFIRMADO, com nuance.** `"lookAway"` exacto = 0 ocorrências em `strings` do Core. Nuance: existem rótulos de log em minúsculas na função `0x60650` (ver D18): `"lookaway: "` (VA `0x1802326f8`) e `" Lookaway:"` (VA `0x1802326c8`) — não são chaves de parâmetro, são campos de uma linha de log `[CRMAIN]`. *(D11, R40-D_crosscheck_incidental.md)*
- **310.** R37 item 159 (19 SetObject directas; 29 chamadas a `0x502e0` no total): CONFIRMADO.** `grep -c "call 0x1800502e0"` em `node_dis.txt` = **29**. Dentro da máquina de estados (`0x57110–0x57ca4`): 8 no switch interno (`0x5743e–0x5750e`) + 1 no case 5 (`0x576e1`) + 1 na tail partilhada (`0x57bff`) = 10. Fora: **19** — exactamente como a R37 (e a correcção C33: não 16). *(D12, R40-D_crosscheck_incidental.md)*
- **311.** R38 item 175 (`122200` tem exactamente 2 chamadores): CONFIRMADO.** `grep -c "call 0x180122200"` = 2 (`0x122670` em `122460`; `0x128a14` em `1286a0`); `grep -c "122200"` em `core_dis.txt` = 3 linhas (rótulo + 2 chamadas); zero `lea 122200`. *(D13, R40-D_crosscheck_incidental.md)*
- **312.** R38 itens 162–164 (`+0x00 = 1` escrito por `12b5b0` em dois sítios): CONFIRMADO.** `0x12b90c: mov %r12d,0xf0(%rsp)` (struct na pilha, caminho principal) e `0x12c3f1: mov %r12d,0x80(%r14)` (directo em `sessão+0x80`, caminho alternativo) — ambas presentes em `core_dis.txt`. *(D14, R40-D_crosscheck_incidental.md)*
- **313.** R38 itens 163/167 (7 consumidores de `grafo+0x108`; `136910` tem 3 chamadores; string `NvCVImage_Alloc`): CONFIRMADO.** Os 7 sítios existem como rótulos (`122ab2`, `12306e`, `123d37`, `1264e4`, `126ee5`, `1272a6`, `127344`). `call 0x180136910` = 3 (`0x126525`, `0x127385`, `0x138891`). `"NvCVImage_Alloc"` está em VA `0x1802448c0` (fileoff `0x2434c0`). *(D15, R40-D_crosscheck_incidental.md)*
- **314.** R37 (thunk `0x21b5d0` inalcançável; 140 adjustor thunks): PARCIAL — conclusão confirmada, contagem não reproduzida (ver CD2).** Inalcançável: **CONFIRMADO** — `"21b5d0"` ocorre 1× em `core_dis.txt` (o próprio rótulo `0x18021b5d0: mov 0x30(%rdx),%rcx`); zero `call`/`lea`; `0x21b550` e `0x21b5d0` **não** são funções `.pdata` (os thunks vivem nos intervalos entre funções). Dword `0x0021b5d0` em RVA ` *(D16, R40-D_crosscheck_incidental.md)*
- **315.** R38 item 174 (fps 30/1; "no 30000/1001 anywhere"): CONFIRMADO na substância, com precisão a corrigir (ver CD3).** Imediato exacto `$0x3e9` (1001) = **0 ocorrências** em `core_dis.txt`. Mas `$0x7530` (30000) ocorre **5×** — sempre como timeout de 30000 ms / campo de struct, nunca como fps: `0x2aff` (fn `0x2af0`), `0x2b3f` (fn `0x2b30`), `0x12fae2` (fn `0x12f330`, `movq $0x7530,0xc0(%rbx)`), `0x1918 *(D17, R40-D_crosscheck_incidental.md)*
- **316.** `"lookaway: "` (VA `0x1802326f8`) e `" Lookaway:"` (VA `0x1802326c8`) — não são chaves de parâmetro, são campos de uma linha de log `[CRMAIN]`. *(D18, R40-D_crosscheck_incidental.md)*
- **317.** Quantas funções do Core foram referenciadas nas rondas 33–39 vs. quantas nunca foram; as 20 maiores nunca referenciadas.** Método (chave exacta): uma função `.pdata` conta como referenciada se o seu endereço inicial aparece num documento das rondas 33–39. Dois corpora: *(D19, R40-D_crosscheck_incidental.md)*
- **318.** , cooldown) está provado ao nível do byte lido directamente do DLL (`movabs`/`cmp` — ver D20). O projecto `ghidra_proj_r40d` fica pronto para rondas futuras. *(D20, R40-D_crosscheck_incidental.md)*
- **319.** Exportação `NvOptimusEnablement` não existe (incidental; contra a R39 item 240(1) — para adjudicação do coordenador).** Parse do directório de exportações do PE (`NumberOfFunctions = 38`, `NumberOfNames = 38`) + confirmação independente por `objdump -p`: o DLL exporta **só** `NvOptimusEnablementCuda` (ordinal 38, RVA `0x2ad6e4`, em `.data`). **Não existe** nenhuma exportação chamada `NvOptimusEnab *(D21, R40-D_crosscheck_incidental.md)*
- **320.** 18 confirmados por inteiro, 2 parciais, 2 refutações); correções propostas CD1–CD5. *(D22, R40-D_crosscheck_incidental.md)*
- **321.** NENHUM dos 17 módulos importa `NvBroadcastCore.dll`; SÓ o filtro da câmara virtual referencia o Core — e por memória partilhada, não por import *(E1, R40-E_installer_ota_v04.md)*
- **322.** `MaxineThinClientExt.dll` contém as 3 custom actions do `.nvi` (incidental, fora dos 17 — ver §8) *(E2, R40-E_installer_ota_v04.md)*
- **323.** R37 item 153 VERIFICADO ao nível da linha: 121 / 122 / 193 exactos; o achatamento `ui\` + `nv\` confirmado *(E3, R40-E_installer_ota_v04.md)*
- **324.** Catálogo completo das fases de `NvMaxineClient.nvi` (com linhas) *(E4, R40-E_installer_ota_v04.md)*
- **325.** A skill de agente + MCP já eram conhecidas da R3 — o `.nvi` só confirma a via de instalação *(E5, R40-E_installer_ota_v04.md)*
- **326.** Discrepância payload-vs-script: `dxcompiler.dll` + `dxil.dll` NÃO são instalados por nenhum `.nvi` *(E6, R40-E_installer_ota_v04.md)*
- **327.** `NvMaxineModels/NvMaxineModels.nvi` (196 linhas, 18.811 B) — o pacote OTA *(E7, R40-E_installer_ota_v04.md)*
- **328.** `NvMaxineVAD/nvmaxinevad.nvi` (178 linhas, 9.757 B) — o driver de voz *(E8, R40-E_installer_ota_v04.md)*
- **329.** `NvMaxineVirtualCamera/NvMaxineVirtualCamera.nvi` (160 linhas, 10.760 B) — a câmara virtual *(E9, R40-E_installer_ota_v04.md)*
- **330.** `msvcrt/MSVCRuntime_2019.nvi` (285 linhas, 23.794 B) — o runtime C++ *(E10, R40-E_installer_ota_v04.md)*
- **331.** No `main.js` NÃO há chaves de parâmetros oculares: só `eyeContact` como toggle checkbox *(E11, R40-E_installer_ota_v04.md)*
- **332.** `.node`: `eyeContact` = tipo 8 confirmado na tabela; `qualityMode` → bool no descritor; `faceTracking` lido 3×; zero chaves de lookaway/oclusão *(E12, R40-E_installer_ota_v04.md)*
- **333.** Achados incidentais (regra A11): `NvMaxineClientProgramdataPath` é definição morta no Client mas viva no VC** (E4/E9): `${C; `opencv_world4100.dll` copiado 2× para o mesmo destino** (E7/E4): Client `copyNvCoreFiles`; O shutdown gracioso foi substituído por `taskkill`** (E4): as fases `-shutdown` (linhas 90; A 2.3.0 remove a arquitectura MessageBus** (E9): 71 `deleteFile` no VC `.nvi` apagam `Mess; `main.js` tem norma *(E, bundle de incidentais, R40-E_installer_ota_v04.md)*
- **334.** `support.dat` não está no payload (265 ficheiros, 0 ocorrências), nem no stub, nem em nenhum DLL do instalador — e é um de TRÊS includes pendurados *(F1, R40-F_supportdat_exe.md)*
- **335.** O que o `support.dat` definiria está embutido no `NVI2.dll` (tabela de defeitos, UTF-16) *(F2, R40-F_supportdat_exe.md)*
- **336.** Entradas no payload confirmadas; ZERO referências em qualquer `.nvi`, manifesto ou `setup.cfg` *(F3, R40-F_supportdat_exe.md)*
- **337.** O exe Electron CARREGA-OS por LoadLibrary (Dawn) — e tem fallback FXC *(F4, R40-F_supportdat_exe.md)*
- **338.** `super_config_helper.json`: o tradutor de preconfig — prova o caminho exacto do default do eyeContact (P4, parcial) *(F5, R40-F_supportdat_exe.md)*
- **339.** `setup.cfg`: o config de topo do instalador (41.081 B, lido por inteiro) *(F6, R40-F_supportdat_exe.md)*
- **340.** `FeatureVersionList.txt`: as 9 features OTA, todas 0.8.0 *(F7, R40-F_supportdat_exe.md)*
- **341.** app.asar desempacotado: renderer bundle extraído; o renderer NÃO tem o default (P4) *(F8, R40-F_supportdat_exe.md)*
- **342.** Configs encriptadas + telemetria (extraídas, não desencriptadas) *(F9, R40-F_supportdat_exe.md)*
- **343.** Achados incidentais (regra A11): `setup.exe` é de 2026-06-26, o payload de 2026-10-06:** `objdump -p` no `setup.exe`: PE32,; Resto de caminho de build no `NVI2.dll`:** `C:\JenkinsLocalR…\installer_core_vs2017\NVI2\P; O stub SFX é 7-Zip genérico de 2010:** "7-Zip version: November 18, 2010" — o launcher `Pa; `theme.cfg` não tem nada de olhos/config:** `grep -i dxcompiler/dxil/support` = 0 (11.522 ; `super_config_helpe *(F, bundle de incidentais, R40-F_supportdat_exe.md)*
- **344.** Verificação da Part A (R40-1 a R40-6) *(G1, R40-G_verify_AE.md)*
- **345.** (A7) 144d80 despacha SÓ slot 2 — CONFIRMADO *(G2, R40-G_verify_AE.md)*
- **346.** (A7) Censo `call *0x18`: 132 sítios, 72 funções, só 2 no range do grafo — CONFIRMADO *(G3, R40-G_verify_AE.md)*
- **347.** (A5) 0xc3bf0 é probe MDFLIO + init de struct de mídia — CONFIRMADO *(G4, R40-G_verify_AE.md)*
- **348.** (A10) 0x136910 aloca 4 superfícies de pós-processamento do singleton — CONFIRMADO *(G5, R40-G_verify_AE.md)*
- **349.** (A11/A12) 0x121000 = map FIND, 0x128380 = map CONTAINS, ambos sem `.pdata` — CONFIRMADO *(G6, R40-G_verify_AE.md)*
- **350.** (A14) 0x1206f0 = `unordered_map<int,24B>::insert`, caller único 0x126a71 — CONFIRMADO *(G7, R40-G_verify_AE.md)*
- **351.** (A16) 0x13c720 escreve DIRETO (não chama slot 4) — CONFIRMADO *(G8, R40-G_verify_AE.md)*
- **352.** (A1/CA1) lookaway = blob+0x40 (não +0x50) — CONFIRMADO *(G9, R40-G_verify_AE.md)*
- **353.** (A2/A3/A4) Cadeia do lookaway: nenhum escritor != 0 no Core — CONFIRMADO, com 1 refutação de contagem (ver CG2) *(G10, R40-G_verify_AE.md)*
- **354.** (A6) nó+0x10: escritores/leitor e GazeWarp sem acesso — CONFIRMADO (spot-check) *(G11, R40-G_verify_AE.md)*
- **355.** (A9/CA2) 0xf1cef: jump-table de 6 vias, sem loop, sem caller estático — CONFIRMADO *(G12, R40-G_verify_AE.md)*
- **356.** (A13/A17–A20) Funções no gap `.pdata` e helpers do grafo — CONFIRMADO *(G13, R40-G_verify_AE.md)*
- **357.** (A15) Semântica do mapa 1206f0 — PARCIAL *(G14, R40-G_verify_AE.md)*
- **358.** (CA3) Caller do VSR slot 3 = 14c1b0, não 144d80/149c80 — CONFIRMADO *(G15, R40-G_verify_AE.md)*
- **359.** (E1) Censo dos 17 módulos — CONFIRMADO *(G16, R40-G_verify_AE.md)*
- **360.** (E3) `.nvi` linhas 121/122/193 + achatamento ui\+nv\ — CONFIRMADO *(G17, R40-G_verify_AE.md)*
- **361.** (E11) `main.js`: 932 strings, zero chaves oculares, só `eyeContact` 1× — CONFIRMADO *(G18, R40-G_verify_AE.md)*
- **362.** (E12) `.node`: chaves eye-contact — CONFIRMADO *(G19, R40-G_verify_AE.md)*
- **363.** (E4/E6/E7–E10) Restantes afirmações E verificadas por amostragem — CONFIRMADO *(G20, R40-G_verify_AE.md)*
- **364.** Achados incidentais (regra A11): Os 60 builders de registo do `.node` espelham os 60 `lea` da string gaze; Convenção de tamanhos `.pdata` vs Ghidra (ver nota no topo) *(G, bundle de incidentais, R40-G_verify_AE.md)*
- **365.** C49 — APPLIED (`132dc0` não é limite de instrução; `1322e0` é o pop do QueueManager) *(H1, R40-H_verify_corrections.md)*
- **366.** C50 — APPLIED (`076bc0` NÃO é cópia de 256 B; `rsp+0x128` é o campo `+0x38` do struct de formato) *(H2, R40-H_verify_corrections.md)*
- **367.** C53 — APPLIED (`15e5e0` é fantasma de dessincronização do objdump; slot 2 real do GazeWarp é `1672a0`) *(H3, R40-H_verify_corrections.md)*
- **368.** C54 — PARTIALLY APPLIED (`0x16a070` é o slot 2 do Vignette, vtable `0x247950`) *(H4, R40-H_verify_corrections.md)*
- **369.** C55 — APPLIED (`076000` é insert de `unordered_map`, não merge/aplicação de presets) *(H5, R40-H_verify_corrections.md)*
- **370.** C56 — APPLIED (o blob de presets 0x2b8 B NÃO é a fonte do ModelDir) *(H6, R40-H_verify_corrections.md)*
- **371.** C57 — APPLIED (avenida `GetModuleFileName` refutada) *(H7, R40-H_verify_corrections.md)*
- **372.** C58 — PARTIALLY APPLIED (`NvMxnClt_CoreMain` não provado E improvável por meios estáticos) *(H8, R40-H_verify_corrections.md)*
- **373.** C60 — APPLIED (referências cruzadas de strings devem usar VAs correctos, não offsets crus de ficheiro) *(H9, R40-H_verify_corrections.md)*
- **374.** C62 — APPLIED (`param_1` de `0x144d80` é o objecto de grafo/sessão; `+0x128` posto pela cópia do blob de `0x126460`) *(H10, R40-H_verify_corrections.md)*
- **375.** C63 — APPLIED (`param_3` de `0x1285a0` é o registo de presets de ORIGEM; não toca no bitset) *(H11, R40-H_verify_corrections.md)*
- **376.** C66 — PARTIALLY APPLIED (`+0x30` do singleton é a contagem de bits do bitset, não um "index") *(H12, R40-H_verify_corrections.md)*
- **377.** C67 — APPLIED (`0x10a960`/`0x10ae00`/`0x10dc70` são walks de buckets de unordered_map, não chamadores de slot 2) *(H13, R40-H_verify_corrections.md)*
- **378.** C71 — APPLIED (VAs dos IDs NvAPI corrigidos + sítio exacto de resolução `0x19a0c0`) *(H14, R40-H_verify_corrections.md)*
- **379.** C72 — APPLIED (entrada 128×128 do STED NÃO é a entrada do Maxine — remendo único 256×64, ~4M imagens, 25% sintéticas) *(H15, R40-H_verify_corrections.md)*
- **380.** C73 — APPLIED (`r39c_decompiled_9820_neighbors.txt` é espúrio — corrida com endereços errados) *(H16, R40-H_verify_corrections.md)*
- **381.** C1 CONFIRMADO: `Disasm16390.java` corrigido; os 5 endereços descompilam OK *(I1, R40-I_verify_C.md)*
- **382.** C2 CONFIRMADO: as sondas erradas repetiram o erro da R38 ao contrário; 4 ficheiros espúrios *(I2, R40-I_verify_C.md)*
- **383.** C3 PARCIAL: `0x11c000`/`0x11b760` confirmados no essencial; 2 imprecisões → CI2 *(I3, R40-I_verify_C.md)*
- **384.** C4 PARCIAL: cadeia do `0x71` fechada no lado do Core; a lista de sítios está incompleta → CI1 *(I4, R40-I_verify_C.md)*
- **385.** C5 CONFIRMADO: static `+0x04` = −1, sem leitor/escritor directo em `.text` *(I5, R40-I_verify_C.md)*
- **386.** C6 CONFIRMADO: slots OTA 2, 3, 5, 6, 9–13 sempre vazios *(I6, R40-I_verify_C.md)*
- **387.** C7 CONFIRMADO: fórmula SASS pendente de ferramenta *(I7, R40-I_verify_C.md)*
- **388.** C8 PARCIAL: são 15 wstrings, não 3 — mas os consumidores do grupo A são 8 funções, não 7 → CI3 *(I8, R40-I_verify_C.md)*
- **389.** C9 CONFIRMADO: tabela de 10 ponteiros `0x1802ad348` *(I9, R40-I_verify_C.md)*
- **390.** C10 CONFIRMADO: IAT corrigida por leitura directa dos thunks; `0x10cdb0` é heap walker *(I10, R40-I_verify_C.md)*
- **391.** C11 CONFIRMADO: o par `0x11c180`/`0x11c1cf` lê valores NGX do registo *(I11, R40-I_verify_C.md)*
- **392.** C12 CONFIRMADO: R40-13 reclassificada FIM DE FILA (A16) *(I12, R40-I_verify_C.md)*
- **393.** C13 PARCIAL (trivial): housekeeping verificada; 1 citação de linha errada por 1 → CI5 *(I13, R40-I_verify_C.md)*
- **394.** C14 CONFIRMADO: conformidade REGRAS.md, nenhuma divergência *(I14, R40-I_verify_C.md)*
- **395.** CC1 CONFIRMADO: §7.3 tem 97 itens, não 81 *(I15, R40-I_verify_C.md)*
- **396.** CC2 PARCIAL: linha 263 certa; a segunda linha é 1665, não 1664 → CI4 *(I16, R40-I_verify_C.md)*
- **397.** CC3 CONFIRMADO: R39-B item 221 I1 "três wstrings" → quinze *(I17, R40-I_verify_C.md)*
- **398.** CC4/CC5 CONFIRMADO: auto-correcções fiéis *(I18, R40-I_verify_C.md)*
- **399.** CC6 CONFIRMADO (trivial): índice total (g) "~225" vs 227 *(I19, R40-I_verify_C.md)*
- **400.** Incidental (A11), NOVO: helper `0x4cbc0` devolve ponteiro+8 — é o elo que faltava em C5 *(I20, R40-I_verify_C.md)*
- **401.** As 5 maiores descompiladas: papéis, strings, chamadores, conexões *(J1, R40-J_largest_unexamined.md)*
- **402.** `0x1f85d0` (10.277 B): caracterização completa — enumeração MF de modos da câmara *(J2, R40-J_largest_unexamined.md)*
- **403.** Classificação live / offline / infraestrutura e efeito na Rodada 40 *(J3, R40-J_largest_unexamined.md)*
- **404.** A hierarquia de classes por trás das 5 funções (nomes C++ via RTTI — NOVO) *(J4, R40-J_largest_unexamined.md)*
- **405.** O mapa de códigos de subtipo (`1fb300`) e os 5 subtipos aceites pelo DShow *(J5, R40-J_largest_unexamined.md)*
- **406.** `0x205e90` (slot 28, partilhado MF+DShow): escolher o modo suportado/alvo — NOVO *(J6, R40-J_largest_unexamined.md)*
- **407.** `0x1f1970` (1.130 B): preparação do media type + fallback decodable — NOVO *(J7, R40-J_largest_unexamined.md)*
- **408.** `0x194b70` (5.139 B): criação do ficheiro de log do glog — NOVO *(J8, R40-J_largest_unexamined.md)*
- **409.** Nota de método: o padrão de grep quebrado e o que ele implica *(J9, R40-J_largest_unexamined.md)*
- **410.** Achados incidentais (regra A11 — salvos na hora) *(J10, R40-J_largest_unexamined.md)*
- **411.** CD4 vs CC2: o cooldown do evento 25 é 120 s (CD4 CONFIRMADO; CC2 REFUTADO no valor) *(K1, R40-K_verify_D.md)*
- **412.** CD1: família lazy = 64 stubs, Alloc 98/37, Dealloc 148/61 (CONFIRMADO por inteiro) *(K2, R40-K_verify_D.md)*
- **413.** D1: smoke test R33, vtables AIGS/Blur (CONFIRMADO) *(K3, R40-K_verify_D.md)*
- **414.** D2/D3/D8/D13/D14/D15: cross-checks R33/R36/R38 (CONFIRMADOS) *(K4, R40-K_verify_D.md)*
- **415.** D5/D6/D7/D9/D10/D11/D12: wrappers, landmarks, máquina de estados, QualityLevel, presets, lookAway, SetObject (CONFIRMADOS, com 1 ressalva menor em D5) *(K5, R40-K_verify_D.md)*
- **416.** CD2: thunks adjustor, 202 não 140 (CONFIRMADO) *(K6, R40-K_verify_D.md)*
- **417.** CD3: `$0x7530` 5×, `$0x3e9` 0× (CONFIRMADO) *(K7, R40-K_verify_D.md)*
- **418.** CD5/D21: `NvOptimusEnablement` não é exportado (CONFIRMADO) *(K8, R40-K_verify_D.md)*
- **419.** D19: censo de funções (REFUTADO — contagens não reproduzíveis; 2 de 3 entradas conferidas estão erradas) *(K9, R40-K_verify_D.md)*
- **420.** D20: mecanismo do aviso de latência, 110% e evento 25 (CONFIRMADO) *(K10, R40-K_verify_D.md)*
- **421.** D18: censo de termos oculares (PARCIAL — lado Core confirmado; contagens do `.node` refutadas) *(K11, R40-K_verify_D.md)*
- **422.** D22: PLANO linha 263 certa; linhas do "60 s" erradas (PARCIAL — a lista de linhas precisa de correcção) *(K12, R40-K_verify_D.md)*
- **423.** F1: `support.dat` não existe no instalador — CONFIRMADO *(L1, R40-L_verify_F.md)*
- **424.** F1: tabela de defeitos no `NVI2.dll` + `NvidiaProgramFiles` exacto — CONFIRMADO *(L2, R40-L_verify_F.md)*
- **425.** F2: sweep de 19 chaves nas camadas externas — CONFIRMADO *(L3, R40-L_verify_F.md)*
- **426.** F3: entradas dxcompiler/dxil no payload; zero refs em `.nvi`/manifesto/`setup.cfg` — CONFIRMADO *(L4, R40-L_verify_F.md)*
- **427.** F3: comparação payload-vs-`copyFile` — 3 órfãos verdadeiros — CONFIRMADO *(L5, R40-L_verify_F.md)*
- **428.** F3/F4: o exe Electron não importa as DLLs; carrega-as por LoadLibrary (Dawn) — CONFIRMADO, com correcções de offset (CL4, CL7) *(L6, R40-L_verify_F.md)*
- **429.** F5: `super_config_helper.json`, 124 itens, caminho exacto do default do eyeContact — CONFIRMADO *(L7, R40-L_verify_F.md)*
- **430.** F6: `setup.cfg` lido por inteiro — CONFIRMADO *(L8, R40-L_verify_F.md)*
- **431.** F7: `FeatureVersionList.txt`, 9 features OTA, todas 0.8.0 — CONFIRMADO *(L9, R40-L_verify_F.md)*
- **432.** F8: app.asar desempacotado; renderer sem o default — CONFIRMADO em substância, contagens PARCIAIS (ver CL5) *(L10, R40-L_verify_F.md)*
- **433.** F9: configs encriptadas + telemetria — CONFIRMADO *(L11, R40-L_verify_F.md)*
- **434.** Achados incidentais I1–I5 da Part F — CONFIRMADOS *(L12, R40-L_verify_F.md)*
- **435.** CF1: Client `.nvi` tem 111 `copyFile`, não 112 — CONFIRMADO *(L13, R40-L_verify_F.md)*
- **436.** CF2: desvio de frame de 1 byte no `main.js` da R35 — CONFIRMADO em substância, equação ao contrário (ver CL6) *(L14, R40-L_verify_F.md)*
- **437.** Incidental LI1 (regra A11): o instalador empacota E INSTALA uma skill de agente `nvidia-broadcast` — novo achado, não mencionado pela Part F *(L15, R40-L_verify_F.md)*
- **438.** Incidental LI2 (regra A11): `skillspector-baseline.yaml` é um 4.º órfão do payload — novo achado *(L16, R40-L_verify_F.md)*
- **439.** C49 — CONFIRMADO (APPLIED) *(M1, R40-M_verify_H.md)*
- **440.** C50 — CONFIRMADO (APPLIED) *(M2, R40-M_verify_H.md)*
- **441.** C53 — CONFIRMADO (APPLIED) *(M3, R40-M_verify_H.md)*
- **442.** C54 — CONFIRMADO (PARTIALLY APPLIED) *(M4, R40-M_verify_H.md)*
- **443.** C55 — CONFIRMADO (APPLIED) *(M5, R40-M_verify_H.md)*
- **444.** C56 — CONFIRMADO (APPLIED) *(M6, R40-M_verify_H.md)*
- **445.** C57 — CONFIRMADO (APPLIED) *(M7, R40-M_verify_H.md)*
- **446.** C58 — CONFIRMADO (PARTIALLY APPLIED) *(M8, R40-M_verify_H.md)*
- **447.** C60 — CONFIRMADO (APPLIED) *(M9, R40-M_verify_H.md)*
- **448.** C62 — CONFIRMADO (APPLIED) *(M10, R40-M_verify_H.md)*
- **449.** C63 — CONFIRMADO (APPLIED) *(M11, R40-M_verify_H.md)*
- **450.** C66 — CONFIRMADO (PARTIALLY APPLIED) *(M12, R40-M_verify_H.md)*
- **451.** C67 — CONFIRMADO (APPLIED) *(M13, R40-M_verify_H.md)*
- **452.** C71 — CONFIRMADO (APPLIED) *(M14, R40-M_verify_H.md)*
- **453.** C72 — CONFIRMADO (APPLIED) *(M15, R40-M_verify_H.md)*
- **454.** C73 — CONFIRMADO (APPLIED) *(M16, R40-M_verify_H.md)*
- **455.** Descompilação de UM stub (0x180001030) *(N1, R40-N_node_stubs.md)*
- **456.** Mapa dos blocos repetidos 0xF10 *(N2, R40-N_node_stubs.md)*
- **457.** Veredicto sobre P1 (escritor de blob+0x40 != 0) *(N3, R40-N_node_stubs.md)*
- **458.** Achados incidentais (regra A11) — ver R40-N_node_stubs.md *(N, bundle de incidentais, R40-N_node_stubs.md)*
- **459.** Rebuild do censo D19 com AMBAS as formas de chave *(O1, R40-O_census_french.md)*
- **460.** Tabela corrigida dos "nunca referenciadas" (top 20 por tamanho) *(O2, R40-O_census_french.md)*
- **461.** `lea` das strings francesas do `.node` (P-K3 / CK5) *(O3, R40-O_census_french.md)*
- **462.** Achados incidentais (regra A11): Três funções gémeas só com a string `0123456789-`:**; `0x173fc0` (7.110 B) é telemetria de GPU:**; A fn `0x1e880` do `.node` é uma duplicata exacta da fn; O `.node` tem blocos de locale para além do francês:** *(O, bundle de incidentais, R40-O_census_french.md)*
- **463.** Catálogo da skill: 15 ficheiros no payload, 14 instalados, 1 órfão — CONFIRMADO (LI1/LI2) *(P1, R40-P_installer_skill.md)*
- **464.** O que o `SKILL.md` revela da arquitectura (lido por inteiro, 41.930 B) *(P2, R40-P_installer_skill.md)*
- **465.** Cruzamento com o mapa das rondas 33–40 *(P3, R40-P_installer_skill.md)*
- **466.** O órfão `skillspector-baseline.yaml` (LI2) — CONFIRMADO e explicado *(P4, R40-P_installer_skill.md)*
- **467.** O binário do gateway `NvBroadcastMCP.exe` NÃO é órfão — está instalado *(P5, R40-P_installer_skill.md)*
- **468.** O renderer conhece o gateway (cruzamento com o bundle da Part F) *(P6, R40-P_installer_skill.md)*
- **469.** Superfícies novas que o mapa ainda não tinha *(P7, R40-P_installer_skill.md)*
- **470.** Achados incidentais (regra A11) *(P8, R40-P_installer_skill.md)*
- **471.** Quem serve o gateway: o processo principal Electron (main.js → nbx-gateway.js) — RESOLVIDO (P-P1 FECHADO) *(Q1, R40-Q_gateway_binary.md)*
- **472.** Quem escreve `gateway.json`: o processo principal, em `writeGatewayConfig()` no arranque do listener — RESOLVIDO (P-P3 FECHADO) *(Q2, R40-Q_gateway_binary.md)*
- **473.** "Settings > AI Agent Resources": vive no renderer bundle, chave i18n `mcp` — RESOLVIDO (P-P2 FECHADO, com correcção CQ2) *(Q3, R40-Q_gateway_binary.md)*
- **474.** Onde vivem os 10 tools: só no JS do processo principal; set_effects/state passam pelo renderer — RESOLVIDO *(Q4, R40-Q_gateway_binary.md)*
- **475.** O `NvBroadcastMCP.exe` em detalhe (ponte stdio) — RESOLVIDO *(Q5, R40-Q_gateway_binary.md)*
- **476.** Censo do gateway no asar (para o mapa) *(Q6, R40-Q_gateway_binary.md)*
- **477.** Achados incidentais (regra A11) *(Q7, R40-Q_gateway_binary.md)*
- **478.** Próximos alvos D19 descompilados (Blur / Resize / "present") *(R1, R40-R_next_d19.md)*
- **479.** `0x1f1970` (só stride), `0x205e90` (selector slot 28), registo de modo de 48 B *(R2, R40-R_next_d19.md)*
- **480.** Sítios de chamada virtual dos slots 9/10 da vtable B (P-J1) *(R3, R40-R_next_d19.md)*
- **481.** Logger glog: vtables, RTTI e criador (P-J7 RESOLVIDO) *(R4, R40-R_next_d19.md)*
- **482.** `0x1f2510` (OnReadSample MF) e `0x1ff770` (SampleCB DShow) *(R5, R40-R_next_d19.md)*
- **483.** Achado incidental de método (regra A11) *(R6, R40-R_next_d19.md)*
- **484.** Resumo quantitativo desta parte *(R7, R40-R_next_d19.md)*
- **485.** Consumidores do mapa UUID (global 0x15ece8) *(S1, R40-S_uuid_consumers.md)*
- **486.** Semântica das colunas UUID-A / UUID-B *(S2, R40-S_uuid_consumers.md)*
- **487.** Os 10 UUID-Bs sem chave *(S3, R40-S_uuid_consumers.md)*
- **488.** show_filebrowser *(S4, R40-S_uuid_consumers.md)*
- **489.** Consumidores dos 59 mapas de tradução *(S5, R40-S_uuid_consumers.md)*
- **490.** Achados incidentais (regra A11) — ver R40-S_uuid_consumers.md *(S, bundle de incidentais, R40-S_uuid_consumers.md)*
- **491.** Censo de `Mcp*` no Core e no `.node` — RESOLVIDO *(T1, R40-T_mcp_core.md)*
- **492.** `.node` `SendMcpEvent` / `CheckGatewayAccess` decompilados — RESOLVIDO *(T2, R40-T_mcp_core.md)*
- **493.** O Core à volta de `0x180240758` / `0x180241098` — RESOLVIDO *(T3, R40-T_mcp_core.md)*
- **494.** Q-P2: a rota/tab da página AI Agent Resources — RESOLVIDO (estrutural) *(T4, R40-T_mcp_core.md)*
- **495.** Achados incidentais (regra A11) *(T5, R40-T_mcp_core.md)*
- **496.** 0x1a1c90 (48.844 B): o resolvedor versionado da API do driver CUDA — RESOLVIDO *(U1, R40-U_largest_new1.md)*
- **497.** Triplete O-I1: 0x1cb080 / 0x1c9ae0 / 0x1d9974 — RESOLVIDO (triplicação confirmada e explicada) *(U2, R40-U_largest_new1.md)*
- **498.** 0x173fc0 (7.110 B): o formatador de estatísticas do monitor de performance — RESOLVIDO *(U3, R40-U_largest_new1.md)*
- **499.** Verificação do estatuto "nunca referenciado" + tamanhos *(U4, R40-U_largest_new1.md)*
- **500.** Inicializador da sessão: 0x14da0 NÃO EXISTE como função; o real é 0x114da0, descompilado OK no projeto fresco — RESOLVIDO *(V1, R40-V_session_init.md)*
- **501.** Writer de sessão+0xc/+0x10 (fps da sessão): ENCONTRADO — dois writers (vídeo e áudio) — RESOLVIDO *(V2, R40-V_session_init.md)*
- **502.** Consumidor do mapa FaceTrack +0x130: o slot 6 (Run) 0x160ed0 — RESOLVIDO *(V3, R40-V_session_init.md)*
- **503.** Achados incidentais (regra A11) *(V4, R40-V_session_init.md)*
- **504.** A tabela completa lida dos bytes do DLL — RESOLVIDO *(W1, R40-W_telemetry_table.md)*
- **505.** Os 15 pares não-Mcp: nome do evento, parâmetros, vivo vs morto — RESOLVIDO *(W2, R40-W_telemetry_table.md)*
- **506.** O método virtual exacto de `ITelemetry` que a lambda Mcp chama — RESOLVIDO (T-P1 FECHADO) *(W3, R40-W_telemetry_table.md)*
- **507.** O acessor da tabela — RESOLVIDO (T-P4 FECHADO) *(W4, R40-W_telemetry_table.md)*
- **508.** Achados incidentais (regra A11) *(W5, R40-W_telemetry_table.md)*
- **509.** Classe da vtable 0x12a7a8 (P-S4: nome DESCONHECIDO, classe caracterizada) *(X1, R40-X_vtable_groups.md)*
- **510.** Quem preenche a tabela de grupos 0x14ad30 (P-S1 RESOLVIDO) *(X2, R40-X_vtable_groups.md)*
- **511.** Thunk 0x101fc7 (P-S5: dono DESCONHECIDO, identidade do thunk resolvida) *(X3, R40-X_vtable_groups.md)*
- **512.** Onde EnumSystemLocalesW / GetUserDefaultLCID são usados (P-S7 RESOLVIDO) *(X4, R40-X_vtable_groups.md)*
- **513.** Os 5 UUID-Bs sem chave restantes (P-S3: nenhuma identificação nova fora; 2 identificadas dentro do .node — ver CX3) *(X5, R40-X_vtable_groups.md)*
- **514.** Achados incidentais (regra A11) — ver R40-X_vtable_groups.md *(X, bundle de incidentais, R40-X_vtable_groups.md)*
- **515.** `0x15dcb0` = Upscale node Run, slot 6 da vtable do efeito Upscale — CONFIRMADO E CARACTERIZADO *(Y1, R40-Y_upscale_run.md)*
- **516.** `0x1d3c80` e `0x1d3224`: gémeas idênticas de um motor regex/locale — PARCIAL (infraestrutura) *(Y2, R40-Y_upscale_run.md)*
- **517.** Slot 28 (`0x205e90`): chamador ENCONTRADO — 3 sítios reais (RESOLVIDO) *(Y3, R40-Y_upscale_run.md)*
- **518.** `0xe7ee0` (vector do registo de modo `+0x18`): RESOLVIDO *(Y4, R40-Y_upscale_run.md)*
- **519.** Achados incidentais (regra A11): para a confirmação independente dos modos de escala.; O idioma de thunk lazy de NvVFX é partilhado.** `0x11e220` (NvVFX_Run) e `0x11e450` (NvVFX; `0x13f3f0` com mensagem NULL.** O caminho de mismatch de dimensões do Upscale Run chama o  *(Y, bundle de incidentais, R40-Y_upscale_run.md)*
- **520.** O gate 0x122460 ("Resolution retarget") em corpo completo — RESOLVIDO *(Z1, R40-Z_gate_level.md)*
- **521.** Writer não-zero do nível FaceTrack (nó+0x848): o slot 3, 0x161990 — RESOLVIDO *(Z2, R40-Z_gate_level.md)*
- **522.** Papéis de 0x12e510, 0x12a540 e 0x29050 — RESOLVIDO (3 sub-itens) *(Z3, R40-Z_gate_level.md)*
- **523.** Identidade do param_1 de 33830: o singleton — RESOLVIDO *(Z4, R40-Z_gate_level.md)*
- **524.** Setter do modo de escala (`node+0x238`): NÃO EXISTE — RESOLVIDO (e o defeito latente é inalcançável por qualquer caminho verificado) *(AA1, R40-AA_upscale_params.md)*
- **525.** `0x139050` (consumidor das tabelas de escala): RESOLVIDO — é o range-insert do `unordered_map`, e as tabelas alimentam 12 mapas por resolução *(AA2, R40-AA_upscale_params.md)*
- **526.** Consumidor de `node+0x23c` (0.5f): RESOLVIDO — é o parâmetro NvVFX `"Strength"`, aplicado no Load (slot 2) *(AA3, R40-AA_upscale_params.md)*
- **527.** `0x13f3f0` com mensagem NULL: RESOLVIDO — sem crash; segmento de mensagem vazio, log emitido na mesma *(AA4, R40-AA_upscale_params.md)*
- **528.** Achados incidentais (regra A11): Família lazy NvVFX sobe para 7 thunks.** `NvVFX_SetF32` (`0x11e390`), `NvVFX_SetCudaStream; O copy ctor FaceTrack delega a cópia da fonte a `0x160b40`.** `0x160b40` (266 B, exactamen; `0x13f3f0` tem 250 call sites no DLL** (`grep -c "call 0x18013f3f0"` = 250) — é o logger d; 12 resoluções suportadas, até 3840×2160.** A tabela AA2.5 inclui 4K (3840×2160, N7) — o te; `0x138d00` tem exac *(AA, bundle de incidentais, R40-AA_upscale_params.md)*
- **529.** Quem invoca o slot 3 FaceTrack (0x161990) e de onde vem o valor +0x08 — RESOLVIDO (lado Core; construtor do registro no .node pendente) *(AB1, R40-AB_slot3_invoker.md)*
- **530.** Nome semântico do parâmetro +0x08 do slot 3: zoomPercent (Auto Frame zoom) — RESOLVIDO (por convergência) *(AB2, R40-AB_slot3_invoker.md)*
- **531.** Chave 5 no mapa +0x130 do gate + significado de +0x230/+0x218/1239d0 — RESOLVIDO *(AB3, R40-AB_slot3_invoker.md)*
- **532.** Alvo exacto de 1baeb8: notify_one da condition variable (WakeConditionVariable) — RESOLVIDO *(AB4, R40-AB_slot3_invoker.md)*
- **533.** 0x175ed0: o desenhador do overlay PRFMON no frame — RESOLVIDO *(AC1, R40-AC_prfmon.md)*
- **534.** 0x1773b0 e 0x17c520: formatador e getter — RESOLVIDO *(AC2, R40-AC_prfmon.md)*
- **535.** O ciclo PRFMON completo *(AC3, R40-AC_prfmon.md)*
- **536.** P-U2: o virtual do slot 11 (+0x58) do triplete money_get — RESOLVIDO *(AC4, R40-AC_prfmon.md)*
- **537.** Chamador do remetente de Crash (W-P7) — RESOLVIDO *(AD1, R40-AD_crash_senders.md)*
- **538.** O que dispara os remetentes directos (W-P6) — RESOLVIDO *(AD2, R40-AD_crash_senders.md)*
- **539.** W-P4: `FUN_18003db10` e as flags `ctx+0xf700` / `ctx+0xf798` — RESOLVIDO *(AD3, R40-AD_crash_senders.md)*
- **540.** Achados incidentais (regra A11) *(AD4, R40-AD_crash_senders.md)*
- **541.** Vtable FaceTrack: slots 2, 3 e 5 identificados — RESOLVIDO (com a tabela completa de 12 slots) *(AE1, R40-AE_facetrack_slots.md)*
- **542.** Lookup do mapa +0x130 em runtime: reconciliação AA × V — RESOLVIDO (V confirmado, AA refutado) *(AE2, R40-AE_facetrack_slots.md)*
- **543.** `0x160b40` em corpo completo — RESOLVIDO (confirma V3.5, com 2 refinamentos) *(AE3, R40-AE_facetrack_slots.md)*
- **544.** Identidades de `0x190050` e `0x196410` — RESOLVIDO: é o Google glog, estaticamente ligado *(AE4, R40-AE_facetrack_slots.md)*
- **545.** Achados incidentais (regra A11): Interface de nó de 12 slots, uniforme em 5 classes.** FaceTrack (`0x180247708`), Upscaler ; Classe base `NvMaxineNode` (`0x121610`, 430 B).** Instala `NvMaxineNode::vftable`; nome do; `0x160d20`: acessor `&nó+0x838`.** 11 B (`lea 0x838(%rcx),%rax; ret`), logo a seguir ao sl; `0x13cad0` é igualdade (1/0), não `strcmp`.** 45 B, sem `.pdata`. Devolve 1 se as strings ; `0x196420`: acessor *(AE, bundle de incidentais, R40-AE_facetrack_slots.md)*
- **546.** Retry 0x4ad20 / 0x4af20 com Disasm16390-first (P-X6 RESOLVIDO) *(AF1, R40-AF_errorval.md)*
- **547.** Identidade do UUID 4bda9e7e-4913-4dbc-95de-891cbf66598e (P-X5 RESOLVIDO) *(AF2, R40-AF_errorval.md)*
- **548.** Slots 1 e 7 da vtable 0x12a7a8 (P-X4 RESOLVIDO) *(AF3, R40-AF_errorval.md)*
- **549.** Achados incidentais (regra A11): é esperada, porque o despacho é dinâmico via `vtable[0]`.; (ver AF2.4):** a regra YARA do relatório GLASSWORM para esta string marcaria o addon legít; `napi_delete_async_work` tem 2 args:** o dtor base chama `napi_delete_async_work(env=+0x08 *(AF, bundle de incidentais, R40-AF_errorval.md)*
- **550.** 0x134a90, o applier da cadeia de pós-processo — RESOLVIDO (mecânica completa; consumidor das imagens fica pendente) *(AG1, R40-AG_postprocess.md)*
- **551.** Semântica das chaves de grafo+0x60 em 123c50 — RESOLVIDO (tabela corrigida; nomes de nós só parcialmente) *(AG2, R40-AG_postprocess.md)*
- **552.** O lado do wait do watchdog (558f0/16820/16610/do_wait) — RESOLVIDO *(AG3, R40-AG_postprocess.md)*
- **553.** Casos não-efeito de `FUN_18005d000` (AD-P2) — RESOLVIDO (8/8 casos) *(AH1, R40-AH_setuint32.md)*
- **554.** Expansão de "CamAsl" (AD-P1) — DESCONHECIDO (com a cadeia completa) *(AH2, R40-AH_setuint32.md)*
- **555.** Escritores `xchg` de `ctx+0xf700` (AD-P3) — RESOLVIDO (2/2) *(AH3, R40-AH_setuint32.md)*
- **556.** Achados incidentais (regra A11) *(AH4, R40-AH_setuint32.md)*
- **557.** Identidade do objecto-grafo e do objecto de `0x144d80` — RESOLVIDO (com correcção de enquadramento, CAI2/CAI3) *(AI1, R40-AI_graph_modeldir.md)*
- **558.** Escritor de node-manager+0x539 (ModelDir do FaceTrack) — RESOLVIDO *(AI2, R40-AI_graph_modeldir.md)*
- **559.** Tipo STL exacto do contentor `+0x7e8` (FaceTrack) — RESOLVIDO: `std::deque` (MSVC) *(AI3, R40-AI_graph_modeldir.md)*
- **560.** Campo `+0x00` do struct de parâmetros do slot 3 — RESOLVIDO: flag de efeito activo *(AI4, R40-AI_graph_modeldir.md)*
- **561.** Achados incidentais (regra A11): A sessão tem DOIS grafos (double buffer A/B).** Fábrica `0x1150f0` (`malloc(0x928)` +; O singleton global é `DAT_1802c4620` (acessor `0x125b70`, 16 chamadores).**; Entrada de init OTA `0x122230` + cadeia indirecta.** `0x122230` (316 B) loga; Helpers do node-manager/grafo.** `0x144cd0` (172 B) = find no mapa do node-manager;; `.pdata` fragmentado (classe de `0x1239d0`).** `0x98fc0`: `. *(AI, bundle de incidentais, R40-AI_graph_modeldir.md)*
- **562.** A vtable 0x12a8e0 lida dos bytes do .node *(AJ1, R40-AJ_third_asyncworker.md)*
- **563.** Os 4 slots próprios descompilados *(AJ2, R40-AJ_third_asyncworker.md)*
- **564.** Identidade da classe: o worker de `generateAudioWaveform` *(AJ3, R40-AJ_third_asyncworker.md)*
- **565.** Achados incidentais (regra A11): , não a esta vtable.; Finalizador `0x7a810` é stub só-jump (4.ª instância da classe AF3.3):** `mov %rdx,%rcx; mo; Taxonomia de erro espelhada no renderer:** `renderer_main.js` tem o mapa `{'FileUnavailabl; Mapa delay-load completo (56 thunks, `node.exe`):** `r40aj_iat.py` despeja a tabela inteir; `0x49420` = `Number::New(env, double)`:** o decompile rende as suas chamadas no `OnOK` co *(AJ, bundle de incidentais, R40-AJ_third_asyncworker.md)*
- **566.** Escritor de stats+0x60 (callback de notificação) — RESOLVIDO *(AK1, R40-AK_prfmon_residuals.md)*
- **567.** Papel de 0x31770 (4º callback alternativo) — RESOLVIDO *(AK2, R40-AK_prfmon_residuals.md)*
- **568.** Destino final do payload de telemetria offline de 0x403a0 — RESOLVIDO *(AK3, R40-AK_prfmon_residuals.md)*
- **569.** Pontos de entrada de 0x2a64d e 0x377d0 — RESOLVIDO (ambos) *(AK4, R40-AK_prfmon_residuals.md)*
- **570.** O switch 0x81350 (mapa código → string, provado nos bytes) *(AL1, R40-AL_dim_validation.md)*
- **571.** Os 4 callers *(AL2, R40-AL_dim_validation.md)*
- **572.** Subsistema dono: NativeMediaPreview — RESOLVIDO *(AL3, R40-AL_dim_validation.md)*
- **573.** Achados incidentais (regra A11): `0x81760` = formatador de `D3D_FEATURE_LEVEL`** (`0xa000→"10.0"`, `0xa100→"10.1"`, `0xb000; `0x6b1d0` = escritor de u64 no `ostringstream`** (não double): usado para `sourceBytes`, `; Códigos de retorno do `GetObject` op `0x54`: -41 (`0xffffffd7`) / -42 (`0xffffffd6`)** = s; `0x81330`/`0x81310` (sem `.pdata`)** são os manipuladores de formato hex/dec do `ostringst; WndProc `0x91e50` r *(AL, bundle de incidentais, R40-AL_dim_validation.md)*
- **574.** 0x143190, a criação do grafo — RESOLVIDO *(AM1, R40-AM_graph_nodes.md)*
- **575.** Identidades dos nós das chaves — RESOLVIDO (9 de 9) *(AM2, R40-AM_graph_nodes.md)*
- **576.** Quem consome as imagens da cadeia por frame — RESOLVIDO (4 de 5 imagens; o vector +0x138 fica pendente) *(AM3, R40-AM_graph_nodes.md)*
- **577.** `FUN_1800b8f60` em pleno + o registo CSTMGR — RESOLVIDO *(AN1, R40-AN_cstmgr.md)*
- **578.** Nome do estado nº 1 + significados de 2/4 — NOME DESCONHECIDO; VALORES 2/4 DESCONHECIDOS (com a cadeia completa) *(AN2, R40-AN_cstmgr.md)*
- **579.** Chamadores da chave `SetUint32 0x1a` — RESOLVIDO (chamador `.node` encontrado; ponto de entrada JS por identificar) *(AN3, R40-AN_cstmgr.md)*
- **580.** AH-P3: o qword `+8` da tabela effectId — DESCONHECIDO (estreitado: sem consumidor no `.node`) *(AN4, R40-AN_cstmgr.md)*
- **581.** Achados incidentais (regra A11): `FUN_18003fc60` aceita os tipos 1–0x1a excepto 0x13/0x14/0x15** (§1.5): a lista completa d; `FUN_18007fce0` (26.498 B) é um sub-ctor, não o MTC:** chamado do ctor `1f0a0` (`0x18001f6; `FUN_180052a50` é o conversor QPC→ns** (§2.3) e `FUN_1800379b0` é um gate temporal de 300/; A tabela de métodos JS do `.node`** (§3.2): 17 nomes (`generateAudioWaveform`, `SetVideoPr; O caso 4 de `57110` *(AN, bundle de incidentais, R40-AN_cstmgr.md)*
- **582.** Cabeça da cadeia de init OTA — RESOLVIDO (com correcção de enquadramento, CAO1) *(AO1, R40-AO_ota_head.md)*
- **583.** Os elos do meio — RESOLVIDO *(AO2, R40-AO_ota_head.md)*
- **584.** Tipo apontado do deque em `+0x7e8` — RESOLVIDO: `std::deque<double>` (CAO2) *(AO3, R40-AO_ota_head.md)*
- **585.** Achados incidentais (regra A11): `0x12b070` (1.301 B) é a implementação do push-frame.** Atrás do thunk guardado; `0x115280` (60 B) é o destruidor da sessão.** `s = *slot; if (s) { 115130(s);; Chamadores de `0x33830` (reconfigure vivo) e os seus papéis.** 5 call sites:; Duas pegas de sessão no sub-objecto do processador de vídeo (`+0x2668`).**; `0x7d800` (2.312 B) é a reconfiguração do processador de vídeo vivo.**; ` *(AO, bundle de incidentais, R40-AO_ota_head.md)*
- **586.** Escritor de presenter+0x40 (P-AL1) — RESOLVIDO *(AP1, R40-AP_preview_session.md)*
- **587.** O que distingue −41 de −42 (P-AL3) — RESOLVIDO *(AP2, R40-AP_preview_session.md)*
- **588.** Nome C++ da classe da sessão (P-AL2) — continua DESCONHECIDO *(AP3, R40-AP_preview_session.md)*
- **589.** Achados incidentais (regra A11): Ctor/dtor da sessão identificados: `0x86a20` (ctor, 802 B) e `0x86d50` (dtor, 419 B).** O ; `0x83110` é o entry do present (não o trabalhador):** terminal-check `+0x110` → `0x86640` ; Tabela completa de ops/tamanhos do `GetObject`** (AP2.1) e do `SetObject` (família de 8 va; Lookup do frame-source por FNV-1a (`0xbd300`, 578 B):** hash `0xcbf29ce484222325` / primo ; ; o sentido de `+0x *(AP, bundle de incidentais, R40-AP_preview_session.md)*
- **590.** Consumidor de stats+0x38 (basename do processo) — RESÍDUO: DESCONHECIDO (sem consumidor no Core) *(AQ1, R40-AQ_basename_tables.md)*
- **591.** Tabelas .rdata que contêm 0x180031770 — RESOLVIDO (as duas tabelas identificadas) *(AQ2, R40-AQ_basename_tables.md)*
- **592.** O que a app faz com a notificação depois de session+0xf6f8 — RESOLVIDO (lado `.node`; o destino final no JS fica parcial) *(AQ3, R40-AQ_basename_tables.md)*
- **593.** QUE ponto 2D o suavizador segue — RESOLVIDO: o CENTRO da primeira face-box NvAR, em píxeis do frame de entrada *(AR1, R40-AR_smoother_point.md)*
- **594.** O call site do suavizador no Run — RESOLVIDO (0x16107d, args pinados) *(AR2, R40-AR_smoother_point.md)*
- **595.** De onde vem a face-box: `0x15f230` + FaceDetect `+0x1d0/+0x1d8/+0x1d9` — RESOLVIDO *(AR3, R40-AR_smoother_point.md)*
- **596.** Mapa dos campos vizinhos do suavizador `+0x7d0..+0x850` — RESOLVIDO (excepto `+0x7d0`) *(AR4, R40-AR_smoother_point.md)*
- **597.** Os três ramos do Run em torno do suavizador — RESOLVIDO *(AR5, R40-AR_smoother_point.md)*
- **598.** Verificação cruzada das descompilações reutilizadas — RESOLVIDO *(AR6, R40-AR_smoother_point.md)*
- **599.** Achados incidentais (regra A11): Segundo consumidor da face-box: centro relativo ao centro do frame (bloco em `0x16a305`, f; Dois outros nós reencaminham o ponteiro da face-box como parâmetro `"State"` do NvVFX.**; `0x15ec40` é `std::vector<16B>::resize`; `0x162be0` é o destruidor do bloco da box.**; `0x16a305` não é uma entrada de função: é um bloco no meio de função.**; O ctor main `0x139a30` constrói a tabela de c *(AR, bundle de incidentais, R40-AR_smoother_point.md)*
- **600.** `137c10` descompilado na íntegra: o compositor NÃO é o filler de `+0x138` *(AS1, R40-AS_compositor_138.md)*
- **601.** `136910`, o alocador inicial (2.864 B), chamadores `0x126525`/`0x127385` em `126460`, `0x138891` em `137c10`.** Só aloca `+0x38`, `+0x78`, `+0xb8`, `+0xf8` via `11d440(img, w=*(dims+8), h=*(dims+0xc), 7, …)`; preenche `+0x38` com `0xff000000`; põe `+0x1d0=1`; retorno 0 ou 2 com `"Error allocating GPU/CPU post-processing output image"`. **Não toca `+0x138`, `+0x168`, nem o objecto layer.** Confirma *(AS2, R40-AS_compositor_138.md)*
- **602.** Tabela de alocação das 4 imagens staging (correcção de AM — ver CAS1).** Assinatura confirmada pela documentação NVIDIA (NvCVImage API Guide, docs.nvidia.com): `NvCVImage_Alloc(im, width, height, format, type, layout, memSpace, alignment)`. Enums: `NVCV_U8`=1; layout `NVCV_CHUNKY`/`NVCV_INTERLEAVED`=0, `NVCV_PLANAR`=1; pixel formats UNKNOWN=0, Y=1, A=2, YA=3, RGB=4, BGR=5, RGBA=6, BGRA=7; memSpace *(AS3, R40-AS_compositor_138.md)*
- **603.** `134a90`: o PRODUTOR/preenchedor de `postProc+0x138` (alvo primário, parte 1) *(AS4, R40-AS_compositor_138.md)*
- **604.** Limpeza/destruição de `+0x138`.** `134220` (97 B, chamadores `0x1343a2` em `134290` e `0x13831c` em `137c10`) itera o vector e chama `11d780` (`NvCVImage_Destroy`) em cada entrada não-nula, depois repõe end=begin. `134290` (476 B, chamadores `0x12307f` em `122eb0`, `0x129381` em `128fb0`, `0x133d7d` em `133d70`) é o teardown: apaga o stream CUDA, desaloca as 4 imagens staging + scratch, limpa `+0x *(AS5, R40-AS_compositor_138.md)*
- **605.** Proveniência das imagens do objecto layer: `142390` + config de `126460` (alvo primário, parte 2) *(AS6, R40-AS_compositor_138.md)*
- **606.** A config é construída por `126460` na sua pilha em `rbp+0x420`** (zero-inicializada em `0x12785f–0x1278a4`: `+0x00=0x15` (21, chave → layer+0x144), `+0x08=rdx` (blob ptr), `+0x10/+0x18` lista 0x28 vazia, `+0x28=r14d` flag, imagens NULL, layers vazia; `&config` guardado em `rbp+0x3e0`). *(AS7, R40-AS_compositor_138.md)*
- **607.** Validador `14cf60` (422 B).** Config válida sse blob ptr (`+0x08`) não-nulo com `*(blob+0x20)!=0`; cada entrada 0x28 tem `+0x00!=0`, imagem `+0x10` não-nula com pixels, imagem `+0x08` se não-nula com pixels, byte flag `+0x18` (entrada 0 tem de ser 0; as outras, se set, exigem imagem `+0x08`); flag `+0x28` é 0 ou 1 (senão -1); se flag==1, as três imagens (`+0x30/+0x38/+0x40`) têm de ser não-nulas c *(AS8, R40-AS_compositor_138.md)*
- **608.** Argumentos de pilha verificados em asm na 1.ª chamada `11d440` de `136910` (`0x136968–0x136991`): `rsp+0x20=1` (type), `rsp+0x28=0` (layout), `rsp+0x30=1` (memSpace), `rsp+0x38=1` (alignment); `r9d=7` (format), `r8d`=altura, `edx`=largura. Mesmo padrão em `137c10` e `134a90`. *(AS9, R40-AS_compositor_138.md)*
- **609.** `1484b0`, reconciliador de nós do pós-processo (3.432 B, chamado só por `142390`).** Exige layer não-nulo senão -12; redimensiona o vector flags `layer+0xd8` para a contagem de nós (`13fb40`); casa nós existentes do layer com entradas 0x28 da config **por NOME** via `13cad0(node+0x08, entry+0x00)`; por cada entrada da config sem nó existente, cria-o via `140410(graph, name, &newNode)` (factory `13 *(AS10, R40-AS_compositor_138.md)*
- **610.** Caminho por frame reconfirmado + layouts consolidados *(AS11, R40-AS_compositor_138.md)*
- **611.** `1478c0` (runner por grafo, 1.702 B) e `147700` (binder por nó, 435 B, único chamador `0x147cee` em `1478c0`).** *(AS12, R40-AS_compositor_138.md)*
- **612.** Layout do post-processor (consolidado).** `+0x00`: vector<entradas 0x10> (4 slots, cada `{?, NvCVImage*}` em `+0x08`); `+0x18`: bitset (dados `+0x18`, contagem `+0x30`, 4 bits); `+0x38`: NvCVImage; `+0x78`: NvCVImage; `+0xb8`: NvCVImage; `+0xf8`: NvCVImage; `+0x138`: vector<NvCVImage*> (intermédias); `+0x150`: vector<descritores de cadeia 0x10>; `+0x168`: NvCVImage scratch (0x40); `+0x1a8`: qword  *(AS13, R40-AS_compositor_138.md)*
- **613.** `146e10()`: o predicado (alvo secundário) *(AS14, R40-AS_compositor_138.md)*
- **614.** `144d80`: dispatcher de slot 2 — mapa completo + correcção a R39 B1.4 *(AS15, R40-AS_compositor_138.md)*
- **615.** Prova asm da correcção Vignette (ver CAS3).** Em `144d80`: nome em `0x180244b90` testado em `0x145297` (`call 13cad0`, `test %al,%al; je 0x1452d5` se diferente) e, em match, `lea 0x539(%r14),%rdx` em `0x1452a7`; nome em `0x180245088` testado em `0x1452e0` (`je 0x145353` se diferente) e, em match, `lea 0x949(%r14),%rdx` em `0x1452f0`. Leitura das strings no ficheiro (PE VA→offset): `0x180244b90` =  *(AS16, R40-AS_compositor_138.md)*
- **616.** Quem pede os nomes da factory; `1206f0`/`123300`; `grafo+0x200` (alvo secundário) *(AS17, R40-AS_compositor_138.md)*
- **617.** `1206f0` (724 B, único chamador `126460` em `0x126a71`) é só `unordered_map::insert/emplace`** (FNV-1a sobre os primeiros 4 B do registo, nós de 0x28 B, chave = primeiro dword do registo; `"unordered_map/set too long"` em overflow). É o inserter que `126460` usa para construir o mapa local de presets — não o produtor da lista. *(AS18, R40-AS_compositor_138.md)*
- **618.** `grafo+0x200`: RESOLVIDO como leitura errada (ver CAS4).** Não existe campo `+0x200`. `144000` faz `decq 0xc8(%rdi)` em `0x1441dd` (asm verificado); `13ee20` escreve `*(param_1+200)=0` onde o `200` do Ghidra é **decimal** = `0xC8`. Grafo `+0xC8` é a contagem de elementos do unordered_map (`_Mysize`, cabeça da lista em `+0xc0`): inicializada a 0 no ctor, decrementada no erase de nó em `144000` (dep *(AS19, R40-AS_compositor_138.md)*
- **619.** `11d600`:** wrapper lazy (233 B, 8 params) usado por `134a90` para alocar cada imagem intermédia; o nome da função NvCV embrulhada **não** foi confirmado na saída lida (P-AS6). Hipótese principal (não provada): `NvCVImage_Create(w, h, format, type, layout, memSpace, alignment, out)` — os 8 params batem, e o descritor de cadeia `{+0x00 formato dword, +0x04 1, +0x08 word 0x0100, +0x0c 1}` lê-se como *(AS20, R40-AS_compositor_138.md)*
- **620.** `13cad0`:** helper tipo strcmp que devolve **1 em igualdade** (não 0) — provado por descompilação; a cadeia de `if (cVar4=='\0')` em `144d80` desce enquanto NÃO há match. Referência cruzada: usado também por `1484b0` para casar nós por nome. *(AS21, R40-AS_compositor_138.md)*
- **621.** `13c720`:** setter directo de parâmetro string de nó (escreve na tabela em `+0xf0`, entrada `+0x30`) — resolve R39-B D11 (não é chamada de slot 4). *(AS22, R40-AS_compositor_138.md)*
- **622.** `133300` (962 B):** helper de destroy de vector (lê `+0x130/+0x138` begin/end de outro struct) — não é o vector do postProc; chamado por `122460` em `0x122a36` antes de `137c10` (cópia de lista de presets). *(AS23, R40-AS_compositor_138.md)*
- **623.** Strings de erro como nomes de papel:** `"Failed to ensure post-process output size for VSR"` (`0x180245050`) nomeia `134a90` como *ensure post-process output size*; `"Resolution retarget failed during compositor retarget with status "` (`0x180245730`) e `"... during queue retarget with status "` (`0x1802456f0`) existem nas redondezas de `137c10` — dois caminhos de retarget (compositor vs queue) po *(AS24, R40-AS_compositor_138.md)*
- **624.** Achados incidentais (regra A11) — ver R40-AS_compositor_138.md *(AS, bundle de incidentais, R40-AS_compositor_138.md)*
- **625.** The `.node` N-API method table is 57 methods, not 17 *(AT1, R40-AT_op0d_js.md)*
- **626.** CoreCommApi (5bae0, 2,683 B) is the JS event dispatcher — 7 events, no MAI_PTT_STATE *(AT2, R40-AT_op0d_js.md)*
- **627.** Op 0xc RESOLVED: `CORE_EVENT_CAPTURE_IMAGE` → key 0x19 *(AT3, R40-AT_op0d_js.md)*
- **628.** Op 0xd has NO constructor: dead code in this build (AN-P3 refined, not just unidentified) *(AT4, R40-AT_op0d_js.md)*
- **629.** EffectId table +8 qword = the Core key (AN-P4 / AH-P3 RESOLVED) *(AT5, R40-AT_op0d_js.md)*
- **630.** Core SetUint32 dispatcher 5d000 (1,136 B) — full case list *(AT6, R40-AT_op0d_js.md)*
- **631.** Core SetObject dispatcher 5b170 (7,648 B) — full case list *(AT7, R40-AT_op0d_js.md)*
- **632.** The enable-byte map (batch applier 5a7b0, 2,194 B) — table flag bit → ctx byte *(AT8, R40-AT_op0d_js.md)*
- **633.** AN-P5 verdict: the 0x2f73–0x2f7f block is constant/dead in this build; the gated effect's NAME is DESCONHECIDO *(AT9, R40-AT_op0d_js.md)*
- **634.** JS side: values 2/4 ORIGIN FOUND — the MAI PTT state enum (AN-P2 RESOLVED) *(AT10, R40-AT_op0d_js.md)*
- **635.** Full chain: updatePTTState → updateUIData → CoreApi → main.js → CoreCommApi (and the drop) *(AT11, R40-AT_op0d_js.md)*
- **636.** UI trigger: `updatePTT` setter + thin wrapper *(AT12, R40-AT_op0d_js.md)*
- **637.** 5c560: capture-image completion helper; 648e0 / 6f020 / 75a60 *(AT13, R40-AT_op0d_js.md)*
- **638.** Incidental: op 0x12 (`GetGenAIImage`) has no worker/complete case *(AT14, R40-AT_op0d_js.md)*
- **639.** O worker: identidade, despacho e chamador *(AU1, R40-AU_worker_5b170.md)*
- **640.** Tabela dos 33 casos *(AU2, R40-AU_worker_5b170.md)*
- **641.** Caso `0x24` SetCameraDevice (o maior caso; confirmação de AH) *(AU3, R40-AU_worker_5b170.md)*
- **642.** Caso `0x3b`: o aplicador de lote de definições (`0x5a7b0`, NOVO) *(AU4, R40-AU_worker_5b170.md)*
- **643.** Casos `0x50/0x51/0x52`: o ciclo de vida do preview (NOVO) *(AU5, R40-AU_worker_5b170.md)*
- **644.** Caso `0x26`: o stub constante *(AU6, R40-AU_worker_5b170.md)*
- **645.** Caso `0x32`: páginas de propriedades da câmara *(AU7, R40-AU_worker_5b170.md)*
- **646.** Campos do ctx tocados pelo worker (mapa consolidado) *(AU8, R40-AU_worker_5b170.md)*
- **647.** P-AP3 RESOLVIDO: presenter+`0xa0` é a rotação em graus *(AU9, R40-AU_worker_5b170.md)*
- **648.** P-AP2 (parcial): o objecto fonte do frame — 4 métodos, 3 caminhos, nome ainda DESCONHECIDO *(AU10, R40-AU_worker_5b170.md)*
- **649.** Achados incidentais (regra A11): O wrapper `.node` do `SetObject` é `0x502e0`.** `(ctx, chave, buf, tamanho)` → `GetProcAdd; Funções genuínas sem `.pdata`.** `0x2aec0`, `0x2a820`, `0x2b280` (casos `0x50/0x51/0x52`),; `0x91060` é a abertura MF do ficheiro de media.** (`r40au_decompiled.txt`.) Cria atributos; Registo `.pdata` sobreposto no worker.** `"0x5b30": 480` dentro de `"0x5b170": 7644` (ver ; Audio dump (casos ` *(AU, bundle de incidentais, R40-AU_worker_5b170.md)*
- **650.** Esqueleto de 15 slots verificado em TODAS as vtables de nós — RESOLVIDO *(AV1, R40-AV_slot10_factory.md)*
- **651.** Slots 12, 13, 14: o trio que faltava — RESOLVIDO *(AV2, R40-AV_slot10_factory.md)*
- **652.** Slot 11 por classe — RESOLVIDO *(AV3, R40-AV_slot10_factory.md)*
- **653.** A fábrica 0x13bbc0 — RESOLVIDO (não é ctor nem dtor) *(AV4, R40-AV_slot10_factory.md)*
- **654.** Ctor base 0x121610 (NvMaxineNode::NvMaxineNode) — RESOLVIDO *(AV5, R40-AV_slot10_factory.md)*
- **655.** Wrapper 0x140410 (fábrica + Create) e chamadores — RESOLVIDO *(AV6, R40-AV_slot10_factory.md)*
- **656.** 0x14d110: o reconciliador da máscara AIGS (chamador dos slots 11/12) — RESOLVIDO *(AV7, R40-AV_slot10_factory.md)*
- **657.** Helper de reset 0x13c9c0 + 0x13ca00 — RESOLVIDO (incidental, fecha o slot 13) *(AV8, R40-AV_slot10_factory.md)*
- **658.** Nome C++ do slot 10: nova pista de vocabulário, nome segue DESCONHECIDO *(AV9, R40-AV_slot10_factory.md)*
- **659.** Handler JS exacto depois da threadsafe function — RESOLVIDO (P-AQ3) *(AV10, R40-AV_slot10_factory.md)*
- **660.** Payload type 6 (PNG capture) — RESOLVIDO (detalhe que faltava na AQ3) *(AV11, R40-AV_slot10_factory.md)*
- **661.** Mapa completo dos tipos de notificação (`.node` 0x5db50 + 0x5ca90) — RESOLVIDO (incidental, fecha a AQ3) *(AV12, R40-AV_slot10_factory.md)*
- **662.** Caminho inverso: `CoreCommApi` 0x5bae0 (renderer→Core) — RESOLVIDO (incidental) *(AV13, R40-AV_slot10_factory.md)*
- **663.** The `0x16a1f0`-cluster node is NvMaxineVignette *(AW1, R40-AW_facebox_nodes.md)*
- **664.** The real eye-contact node is NvMaxineGazeWarp (vtable `0x1802478c0`, `0x1b0` bytes) — does NOT read the face box *(AW2, R40-AW_facebox_nodes.md)*
- **665.** The `0x162ce0` / `0x1654b0` node is NvMaxineDenoising (vtable `0x180247830`) *(AW3, R40-AW_facebox_nodes.md)*
- **666.** The "Transfer" node is NvMaxineTransfer (vtable `0x1802477a0`) *(AW4, R40-AW_facebox_nodes.md)*
- **667.** Supported-resolutions vectors (static initializers) — Denoising matching table *(AW5, R40-AW_facebox_nodes.md)*
- **668.** Base ctor NvMaxineNode (`0x121610`, 430 B) *(AW6, R40-AW_facebox_nodes.md)*
- **669.** P-AR4: the FaceTrack default crop table, COMPLETE (12 outer entries × 4 levels = 48 records) *(AW7, R40-AW_facebox_nodes.md)*
- **670.** P-AR2: sweep of all `+0x7d0` accesses (19 hits) — RESOLVED *(AW8, R40-AW_facebox_nodes.md)*
- **671.** Verdict up front: op 0x12 is a dead end end-to-end, like op 0xd — but it is *reachable* from JS, unlike 0xd *(AX1, R40-AX_genai_op12.md)*
- **672.** 64750 (`GetGenAIImage`, 397 B): signature and sync return *(AX2, R40-AX_genai_op12.md)*
- **673.** (b) What 55d00 builds for op 0x12: a bare work item, no payload copied *(AX3, R40-AX_genai_op12.md)*
- **674.** (c1) Worker 57110: op 0x12 jumps straight to the epilogue *(AX4, R40-AX_genai_op12.md)*
- **675.** (c2) Complete 57cb0: op 0x12 returns without invoking the JS callback *(AX5, R40-AX_genai_op12.md)*
- **676.** (d) What GetGenAIImage is supposed to do (intended design, reconstructed from the surviving JS + .node) *(AX6, R40-AX_genai_op12.md)*
- **677.** main.js handler: `ipcMain.handle('get-ai-generated-image', …)` → `backend_comm.GetGenAIImage` *(AX7, R40-AX_genai_op12.md)*
- **678.** Preload bridge: `window.AppApi.GetAIGeneratedImage(textPrompt)` *(AX8, R40-AX_genai_op12.md)*
- **679.** Renderer: the UI exists, the call does not *(AX9, R40-AX_genai_op12.md)*
- **680.** The GenAI modal renders empty and cannot be closed *(AX10, R40-AX_genai_op12.md)*
- **681.** The .node side DOES know how to consume an AI-generated background (51ca0, type 3) — the missing piece is only the generation itself *(AX11, R40-AX_genai_op12.md)*
- **682.** Incidental: 51ca0's `GetGenAIImage` substring test exists in the binary but NOT in Ghidra's decompilation *(AX12, R40-AX_genai_op12.md)*
- **683.** Incidental: gateway/MCP does not touch GenAI (asar extraction method note) *(AX13, R40-AX_genai_op12.md)*
- **684.** SECONDARY (P-AT8): 75a60 retried with Disasm16390-first — still fails; CAT6 is corrected, not confirmed *(AX14, R40-AX_genai_op12.md)*
- **685.** P-AU1 RESOLVIDO: a cadeia completa até ao preenchimento *(AY1, R40-AY_createpreview_fill.md)*
- **686.** O registry e os dispatchers (corrige AU10.1) *(AY2, R40-AY_createpreview_fill.md)*
- **687.** P-AU4 RESOLVIDO: `ctx+0xf2e0` é o índice do GPU *(AY3, R40-AY_createpreview_fill.md)*
- **688.** P-AU5 (parcial): o caso `0x26` não tem emissor visível *(AY4, R40-AY_createpreview_fill.md)*
- **689.** O nome C++ do objecto fonte do frame: REVELADO (avanço de P-AU2/P-AP2) *(AY5, R40-AY_createpreview_fill.md)*
- **690.** Achados incidentais (regra A11): Kernels CUDA de rotação.** Símbolos Itanium no DLL: `_ZN12mediafile_io48_GLOBAL__N__5d1223; `mediafile_io::IOPipeline`.** RTTI `.?AV?$_Ref_count_obj2@VIOPipeline@mediafile_io@@@std@@; Listeners de mudança de estado.** `0x88820` (`r40ay_decompiled3.txt:281`) regista 3 listen; Suporte de efeitos por GPU.** `0x92bc0` (`r40ay_decompiled3.txt:389`) guarda o índice do G; MP4 fragmentado.**  *(AY, bundle de incidentais, R40-AY_createpreview_fill.md)*

## 4. Correções C1–C277

- **C1 (32):** o quarteto da ENTRADA está em `+0x298`/`+0x29c`/`+0x2a0`/`+0x2a4`; o `+0x280..+0x28c` é o DESTINO no pipeline. Aplicada na §3.5 item 4 da 31.
- **C2 (32):** não é correção — a 31 consolidada já identificava `{6C990D33...}` como `MF_PD_DURATION`; a 32 confirma de forma independente.
- **C3 (32):** o IID `{279A808D...}` vive no `mfidl.idl`, não no `mfobjects.idl`.
- **C4 (33):** `45ef0` tem 85 B, não 1.564 B; a função de 1.564 B é a vizinha `45f50`.
- **C5 (33):** o ponto 0x24a67 (dentro de `24290`) chama o `774e0`, não o `7a790`.
- **C6 (33):** o ponto 0x33b44 (dentro de `33a40`) chama o `7e120`, não o `7a790`.
- **C7 (33):** o `115280` tem 4 chamadores diretos (`76d80`, `77742`, `7a790`, `7e120`), 6 pontos de chamada.
- **C8 (33):** há diretório de Load Config no Core (RVA `0x266a50`, 312 bytes); CFG desligado pelo motivo certo (sem tabela, sem o bit).
- **C9 (33):** o executor `1478c0` ESCREVE o `+0x50` uma vez (0x147d55); para o `+0x58` a 32 estava certa (só leitura).
- **C10 (33):** o raio do Blur (`+0x130` = força×14+1) só é escrito no caminho não-sentinela.
- **C11 (34):** `16ac60` é o slot 2 do Studio Relighting, não do SuperRes; o verdadeiro slot 2 do SuperRes é `16ee30`, sem Mode; o controlo de qualidade é `"QualityLevel"` no slot 6.
- **C12 (34):** o VA `0x1802867d5` da 32 estava errado por 0x200; o início real da primeira série é `0x1802865d5`; P3 ESPÚRIO — os registos são dados xdata do `__CxxFrameHandler4`, não uma tabela de thunks.
- **C13 (34):** `0x21b5de` é o `jmp` dentro do thunk `0x21b5d0`, não um thunk.
- **C14 (34):** a nota "zero chamadores" da 33 só cobriu instruções `call` — há entradas via `jmp`/`je`/`lea`.
- **C15 (34):** o `149c80` NÃO chama o `1453e0` em 0x14bb67/0x14bb98; essas chamadas estão em `14b770` e têm o `149c80` como alvo; os 4 sítios reais do `1453e0` são 0x1467f7/0x146829 (em `146450`) e 0x149672/0x1496af (em `149230`).
- **C16 (34):** o `13c720` atribui o preset na entrada do mapa do nome do efeito, não remove do mapa.
- **C17 (34):** o rótulo do Ghidra `_Mtx_destroy_in_situ` em `1bacd4` está errado (não é erro da 33).
- **C18 (35):** o contador A do log (R34-7) é guardado em registro+0x75a8 mas nunca formatado; `0x18022a7f8` não é tabela de formato (é o argumento "file", string vazia).
- **C19 (35):** no descompilado do destrutor `13b790`, o Ghidra escreve `param_1 + 0x2c`; o assembly prova `nó+0x160` (não é erro de ronda).
- **C20 (35):** `11d6f0` = `NvCVImage_Dealloc` (libertação), `11d440` = `NvCVImage_Alloc`; a 34 §3.3.1 conflacionou os dois.
- **C21 (36):** a vtable `0x180247640` é do FaceDetect, não do Upscale (a 35 §5.3/§4.1 rotulou-a como "Upscale"); a vtable real do Upscale é `0x1802475b8`.
- **C22 (36):** `Temporal` = 1 é definido pelo slot 2 do **FaceDetect** (`15f260`), não do Upscale — o item 114 passa a "Temporal = 1 só no FaceDetect; nunca no GazeWarp nem no Upscale".
- **C23 (36):** o wrapper `155670` resolve `NvAR_SetU32`, não `NvVFX_SetU32` (a 35 §5.3 escreveu o nome errado).
- **C24 (36):** hipótese D4 da 35 refutada — o executor `14d110` e o Run do GazeWarp `168a60` não chamam os slots 7/8/14 do FaceTrack (zero chamadas `*0x38/*0x40/*0x70`).
- **C25 (36):** a 35 §4.2 misturava chaves e valores nas tabelas de resolução; faltava a chave 1024×576; os valores "+2 px" são `backW` (projecção de volta).
- **C26 (36):** o `138d00` não "compila" as tabelas — só insere registos pré-computados; o cálculo vive no `160a30` (fallback em runtime).
- **C27 (36):** a 35 §4.5 passo 7 estava imprecisa — nenhum caminho de miss no Run insere no mapa; o mapa nunca é estendido em runtime.
- **C28 (36):** o `0xfec0` é um stub de 3 bytes (`33 c0 c3`), não memcpy — a leitura da 35 §3 (cópia de 0x181c bytes para `*(sessão+0xf0c0)`) está errada; o candidato `0x5b170` é o worker do SetObject, não SuperRes.
- **C29 (36):** o setter do prefixo (singleton+0x8) ESTÁ isolado (`0x6a1ef`, via `0x4d450`) — a 35 §4.1 dizia que não estava; a string `"Unable to find path…"` é do head de `0x67fb0`.
- **C30 (36):** o caminho final inferido pela 35 §4.1 (`...\nv\NvBroadcastCore.dll`) está errado como derivação do `.node` — o prefixo é o directório do exe → `...\ui\NvBroadcastCore.dll`.

- **C31 (37):** R36 item 133 / §5 / R36-C P1 — "ou o instalador copia o Core para `ui/` ou o load falharia" está errado nas duas pernas: o `.nvi` (linha 122) copia `nv\NvBroadcastCore.dll` → `${InstallLocation}\NvBroadcastCore.dll` e o exe vai para o mesmo directório; não há cópia para `ui/` e o load não falha (layout instalado plano).
- **C32 (37):** R36 §3.4 item 97 (v0.4, PLANO §7.3 / MAPA §5) — a premissa "o instalador copia o Core para `ui/`" está errada: o instalador achata `ui\` e `nv\` em `${InstallLocation}`; a recomendação (resolver a partir do exe COM fallback) mantém-se.
- **C33 (37):** R36 item 135 (§3.3) e R36-C §F7 — "29 = 8 + 1 + 4 via tail + 16 directas" está errado: correcto é **29 = 8 + 1 + 1 (tail compartilhada `0x57bff`) + 19 directas**; os 4 cases chamam a tail `0x57bfc`, não `0x502e0`; tamanhos incluem `0x00` e `0x60`.
- **C34 (37):** R36-C §F7 — "chaves majoritariamente carregadas de campos de struct, não imediatos" está errado: as 19 chaves das directas são **imediatos** nas instruções `call`.
- **C35 (38):** existe um builder que escreve `+0x00 != 0` — `12b5b0` escreve 1 em dois sítios; `+0x00` é um flag de origem (0 = câmara live, 1 = fonte de fundo); o candidato da 37 ("ainda não vinculado") está refutado.
- **C36 (38):** `121d30` copia os bytes `+0x6c` **E** `+0x6d`, e não copia o dword de gap `+0x24`.
- **C37 (38):** `136910` tem **3 chamadores**, não 2 — o terceiro é `138891` (em `137c10`).
- **C38 (38):** o array de entrada de `137460` recebe só elementos kind 7 (VIGNETTE) na prática (auto-correcção da Parte A).
- **C39 (38):** `singleton+0x58` é `imagem1+0x20` (ponteiro do buffer de píxeis) (auto-correcção da Parte A).
- **C40 (38):** o bitmask de tipos em `126460` tem os bits **1, 4, 6, 7, 12, 19** (auto-correcção da Parte A).
- **C41 (38):** "os 514 sites são quase todos da biblioteca genérica de grafos de nós" está ERRADO — `0xc7510` é descodificador de áudio do Media Foundation.
- **C42 (38):** a premissa da R38-3 está invalidada por C41 (consequência, não erro de rodada).
- **C43 (38):** o packer do `.node` começa em **`0x51ca0`**, não em `0x51c40`.
- **C44 (38):** "o único writer de QualityLevel é o factory `0x13c18e`" está ERRADO — o VSR slot 3 (`0x170c30`) escreve `+0x188`; o default 21 pode ser sobreposto em runtime.
- **C45 (38):** "nenhuma escrita em `+0x188` está numa função de slot de vtable" está ERRADO — o slot 3 é o writer e o slot 4 (`0x16ee10`) é o getter.
- **C46 (38):** `0x30e50`/`0x31180` **não são** outros singletons magic-static — são handlers de chegada/remoção de adaptador de display.
- **C47 (38):** `+0x18` = "video source config" é um rótulo **ENGANADOR** — `+0x18` é uma config combinada de media source.



- **C48 (39):** `13cd00` NÃO é writer de `registo+0x58` — é o slot 3 do GazeWarp (setter de EyeSizeSensitivity).
- **C49 (39):** `0x132dc0` não é limite de instrução; `1322e0` é o pop do QueueManager.
- **C50 (39):** `076bc0` NÃO é cópia de 256 B; `rsp+0x128` é o campo `+0x38` do contentor embutido do struct de formato (gate constante-verdadeiro).
- **C51 (39):** a vtable do AIGS tem **15 slots**, não 12.
- **C52 (39):** `16390` NÃO é walker — é helper de inserção de stream `std::basic_ostream`.
- **C53 (39):** `15e5e0` não aparece em `core_dis.txt` — fantasma de dessincronização do objdump; slot 2 real do GazeWarp é `1672a0`.
- **C54 (39):** a vtable com `0x16a070` em slot 2 é **`NvMaxineVignette`**, não um nó pai do GazeWarp.
- **C55 (39):** `076000` NÃO é "merge/aplicação de presets" — é insert de `std::unordered_map` (FNV-1a).
- **C56 (39):** o blob de presets de 0x2b8 B NÃO é a fonte do valor do ModelDir — a fonte é o blob OTA de 15×260 B.
- **C57 (39):** avenida `GetModuleFileName` refutada — nenhum sítio constrói caminho de modelo.
- **C58 (39):** `NvMxnClt_CoreMain` não provado e improvável por meios estáticos — singleton não-polimórfico, sem nome RTTI.
- **C59 (39):** o slot 2 do FaceTrack NÃO guarda ModelDir — reencaminha para os 3 sub-nós (`+0x170`/`+0x4c8`/`+0x350`).
- **C60 (39):** referências cruzadas de strings devem usar VAs correctos, não offsets crus (`.rdata` VA `0x229000` ↔ fileoff `0x227c00`).
- **C61 (39):** `0x16610` NÃO é proc de thread específico — é o trampolim genérico de `_beginthreadex`.
- **C62 (39):** `param_1` de `0x144d80` é o objecto de grafo/sessão; o seu flag `+0x128` é posto pela cópia do blob de `0x126460`.
- **C63 (39):** `param_3` de `0x1285a0` é o registo de presets de ORIGEM (memcpy 0x2b8) — não toca no bitset do singleton.
- **C64 (39):** `0x20c50`/`0x20d00`/`0x20e70` (e `0x16610`) SÃO funções `.pdata` válidas; o Ghidra falha nelas mesmo em projecto fresco.
- **C65 (39):** `0x1220d0` é o **destrutor** do FrameGeneration, não um construtor.
- **C66 (39):** `+0x30` do singleton é a contagem de bits do bitset, não um "index" genérico.
- **C67 (39):** `0x10a960`/`0x10ae00`/`0x10dc70` NÃO são chamadores de slot 2 — são walks de buckets de unordered_map.
- **C68 (39):** causa do Ghidra em `0x9820` NÃO é limitação do Ghidra — é endereço mal digitado (`18009820` em vez de `180009820`).
- **C69 (39):** nome da exportação 0x9820 — **`NVMXNCLT_InitializeMaxineThinClientCore`**, não "NVMXNCLT_Initialize".
- **C70 (39):** conclusões da sonda R38 sobre `0x9820` substituídas pelos itens 222–223.
- **C71 (39):** VAs dos IDs NvAPI corrigidos + sítio exacto de resolução — `0x19a0c0` via `nvapi_QueryInterface`.
- **C72 (39):** entrada 128×128 do STED NÃO é a entrada do modelo Maxine — remendo único 256×64, ~4M imagens, 25% sintéticas.
- **C73 (39):** `r39c_decompiled_9820_neighbors.txt` é espúrio (endereços errados) — auto-correcção da Parte C.
- **C74 (39, coordenador):** o DLL tem **38 exports**, não 26 (item 221 I4 errado).
- **C75 (39, coordenador):** `0x9820` era erro de endereço, não dessincronização — enquadramento de CB10 errado; classe de dessincronização genuína mantém-se para `0x16390`/`0x16610`/`0x20c50`/`0x20d00`/`0x20e70`.

- **C76 (A, CA1):** R39: candidato registro+0x58 = blob+0x50 como fonte do lookaway — OFFSET ERRADO
- **C77 (A, CA2):** R39 item 211: "0xf1cef itera uma lista / loop de slot 2 com 2 args" — NÃO ITERA
- **C78 (A, CA3):** R39 item 206: hipótese do caller de VSR slot 3 ("144d80-style dispatch ou linker 149c80") — REFINADA
- **C79 (B, CB1):** R39-B: "não existe call direto para 0x20c50/0x20d00/0x20e70" — REFUTADO
- **C80 (B, CB2):** R38-C §6.1–6.2 — "O worker `0x5b170` e o builder `0x429a0` são do `.node`" está errado: ambos são do **Core** (jump-tables em `0x18005ce70`/`0x18005cef8` verificadas nos bytes do DLL do Core; `node_dis.txt` tem ZERO ocorrências de `0x5b170`).
- **C81 (B, CB3):** R39 item 195 (premissa) — não existe "objeto (sessão) em `singleton+0x26a8`, criado pelo seu ctor": `+0x26a8` é o **slot de ponteiro** (`+0x40` do objeto processador em `+0x2668`); a sessão é o objeto heap de **0x928 B** apontado por ele, alocado por `1150f0` (B11).
- **C82 (B, CB4):** refuta R39-B B13 / item 220 — "sub-nós FaceTrack criados noutro lugar (graph builder), não pelo ctor": são **embutidos e construídos em place pelo ctor `139a30`** (B15).
- **C83 (B, CB5):** corrige R39 item 203 / C62 e R39-B B1.3 — dois campos distintos: o flag do **grafo** é posto por `126460`; o descritor de 24 B do **contexto de ligação** é escrito pelo próprio `149c80` (B17).
- **C84 (B, CB6):** R38-C §6.3 — "Os dois dwords da chave 74 são bools; o `.node` envia ambos = 1" está errado: os dwords são **índices de pipeline (0/1)** (B5): `6ef80` testa `*(objeto+0x04) < 2` e indexa o array de configs em `singleton+0x8b0 + índice*0x40`; `7eb60` só age se `== 1`.
- **C85 (C, CC1):** Item 239 (R39): "81 itens v0.4 no PLANO §7.3" está errado — são 97
- **C86 (C, CC2):** PLANO_MESTRE linhas 263 e 1664 (ambas as cópias): "cooldown > 120 s confirmado" sobrevive — contradiz a correcção da R13
- **C87 (C, CC3):** R39-B item 221 I1: "três globais `std::wstring`" está errado — são quinze
- **C88 (C, CC4):** Auto-correcção desta parte (não de ronda anterior): a minha leitura inicial do IAT e de `0x10cdb0` estava errada
- **C89 (C, CC5):** Auto-correcção desta parte (não de ronda anterior): as minhas sondas a `0x11c000`/`0x10cdb0` usaram endereços com um zero a mais
- **C90 (C, CC6):** Índice, Total consolidado (g): "≈225 pontos mapeados" — aritmética aproximada
- **C91 (D, CD1):** ** Contagens directas em `core_dis.txt` (método: `grep -c "call 0x180<stub>"`): os 14 outros números da R34 estão **exactos** (`11d600`=9, `11d780`=19, `11d9d0`=22, `11d530`=1, `11daa0`=1, `11df80`=9, `11e010`=2, `11dd90`=4, `11de30`=3, `11e5d0`=2, `11db90`=8, `11d8e0`=6, `11d810`=5, `11e0d0`=1). Mas `11d440` (NvCVImage_Alloc) = **98 sítios em 37 funções** (não 20) e `11d6f0` (NvCVImage_Dealloc) =
- **C92 (D, CD2):** ** Inalcançável: **CONFIRMADO** — `"21b5d0"` ocorre 1× em `core_dis.txt` (o próprio rótulo `0x18021b5d0: mov 0x30(%rdx),%rcx`); zero `call`/`lea`; `0x21b550` e `0x21b5d0` **não** são funções `.pdata` (os thunks vivem nos intervalos entre funções). Dword `0x0021b5d0` em RVA `0x286897` (fileoff `0x285497`): **CONFIRMADO** por leitura directa dos bytes — cai dentro de unwind-info/xdata. Contagem: o r
- **C93 (D, CD3):** ** Imediato exacto `$0x3e9` (1001) = **0 ocorrências** em `core_dis.txt`. Mas `$0x7530` (30000) ocorre **5×** — sempre como timeout de 30000 ms / campo de struct, nunca como fps: `0x2aff` (fn `0x2af0`), `0x2b3f` (fn `0x2b30`), `0x12fae2` (fn `0x12f330`, `movq $0x7530,0xc0(%rbx)`), `0x191864`/`0x19189e` (fn `0x191760`). A conclusão (fps é 30/1, não 30000/1001) mantém-se; o parêntese "nowhere" é imp
- **C94 (D, CD4):** ** Strings de log (Core, distintas, `strings -a`):
- **C95 (D, CD5):** R39 item 240(1) (para adjudicação do coordenador; fora do âmbito R33–R38 do D1):** o DLL **não** exporta `NvOptimusEnablement`; exporta só `NvOptimusEnablementCuda` (ordinal 38, RVA `0x2ad6e4`). Ver D21.
- **C96 (F, CF1):** CF2 a rodadas anteriores (ver §9).
- **C97 (F, CF2):** a rodadas anteriores (ver §9).
- **C98 (G, CG1):** Part A, A7: tamanho de 0x14c1b0 — 2.333 B (`.pdata`) vs 2.327 B (Ghidra b2)
- **C99 (G, CG2):** Part A, A4: builders de registo 0x2c0 no `.node` — 19 sítios → 60 sítios
- **C100 (G, CG3):** Part E, E11: offset do literal `eyeContact` no `main.js` — 153.765 → 153769
- **C101 (H, CH1):** Índice §3 item 187 ainda afirma o erro de C54 sem nota
- **C102 (H, CH2):** C58 não aplicado em PLANO 3057, ANALISE 6845, MAPA 4069 e índice item 156
- **C103 (H, CH3):** C66 não aplicado em ANALISE 6858
- **C104 (H, CH4):** Padrão A10 noutras linhas: os bullets antigos anotados in-place lideram com a afirmação refutada
- **C105 (I, CI1):** C4: lista de sítios `$0x71` em `0x130ad0` incompleta (5 → 8)
- **C106 (I, CI2):** C3: `+0x28` é o vector de registos (não a string do 1º registo); o 2º caminho tem 5 registos, não 6
- **C107 (I, CI3):** C8: consumidores do grupo A são 8 funções, não 7 — falta `0xae300`
- **C108 (I, CI4):** CC2: segunda linha obsoleta é 1665, não 1664
- **C109 (I, CI5):** C13: lista C48–C75 no PLANO está na linha 3106, não 3105
- **C110 (K, CK1):** D22/CD4 (lista de linhas do PLANO):** (a) acrescentar a
- **C111 (K, CK2):** D19 (censo de funções):** (a) as contagens 3.916/1.446
- **C112 (K, CK3):** ** VAs confirmados
- **C113 (K, CK4):** para a contagem de strings de erro.)
- **C114 (K, CK5):** ** `"Suppression du bruit"` existe
- **C115 (L, CL1):** Part F, F1: include DynamicBillboard é a linha 3 do `setup.cfg`, não a linha 2
- **C116 (L, CL2):** Part F, F1: censo ".dat/.bin" inclui dois `.cfg`
- **C117 (L, CL3):** Part F, F3: ficheiros `ui/`+`nv/` são 93, não 94
- **C118 (L, CL4):** Part F, F3/F4: três offsets de strings no exe Electron estão deslocados para a string vizinha do mesmo bloco
- **C119 (L, CL5):** Part F, F8: contagens de literais no renderer — 5 de 11 erradas
- **C120 (L, CL6):** Part F, CF2: a equação do desvio de frame está ao contrário
- **C121 (L, CL7):** Part F, F4: lista de imports do exe omite WINTRUST.dll
- **C122 (L, CL8):** Part F, F3: formulação do teste de wildcards
- **C123 (M, CM1):** Citação de linha errada na nota (c) de H10
- **C124 (M, CM2):** Citação de linha errada em H15 (ficheiro OLHOS_GAZEWARP_RODADA33.md)
- **C125 (N, CN1):** R40-A A4 (+ P1): ".node constrói os registros 0x2c0 (19/60 sítios `movdqa`)" — INTERPRETAÇÃO REFUTADA
- **C126 (N, CN2):** R40-G GI1: "60 builders espelham os 60 lea… mesmos 60 stubs gerados (um por efeito/preset)" — REFUTADO
- **C127 (N, CN3):** R40-K CK3: "~30 blocos repetidos de 0xF10 — construtores de metadados de efeitos" — REFINADO
- **C128 (N, CN4):** R40-A I6: "função de lookup de ID em 0x39730: `dfccc("eyeContact")` + `dd910(rax, 0, 10)`" — STRING ERRADA
- **C129 (N, CN5):** R40-K CK5: atribuição das traduções francesas à fn 0x1f40 — CONFIRMADO (não é correção, é fecho)
- **C130 (N, CN6):** R40-K P-K6: qual UUID pertence ao `eyeContact` — RESOLVIDO (ver I-N1)
- **C131 (O, CO1):** , CO2).** Método B:
- **C132 (O, CO2):** ** Método B:
- **C133 (O, CO3):** , CO4).**
- **C134 (O, CO4):** D19 coluna de pistas (strings):** (a) `NvMaxine_NPP_RESIZE`
- **C135 (O, CO5):** ** A Part D estava certa em que
- **C136 (O, CO6):** K9/K11 (números ingénuos de hex nu da Part K):** os
- **C137 (Q, CQ1):** CQ3 a afirmações da Part P** (ver §9).
- **C138 (Q, CQ2):** `main.js` tem `'AI Agent'` 0×; o rótulo vive no renderer, chave i18n `mcp`.
- **C139 (Q, CQ3):** a afirmações da Part P** (ver §9).
- **C140 (R, CR1):** (lista de strings de J7 refutada).
- **C141 (R, CR2):** D19: `0x15d350` NÃO é o Run do Upscale.** É o slot 2 da vtable do efeito Upscale (`0x2475b8`+`0x10`); o Run do Upscale é `0x15dcb0` (slot 6). Confirma "slot 2 real do Upscale" da R36 e refuta "Run do Upscale (candidato)" do D19.
- **C142 (R, CR3):** D19: `0x1fc830` NÃO é present/D3D.** É o slot 5 da vtable B (MF): cria o IMFSourceReader a partir da media source (CreatePresentationDescriptor + MFCreateAttributes + MFCreateSourceReaderFromMediaSource), e chama o enumerate slot 9. A etiqueta "present/D3D" do D19 está errada.
- **C143 (R, CR4):** `0x18fee0` instala L2 em `+0xf` (`0x18feef`) e depois L1 em `+0x155` (`0x190035`) — padrão de dtor (vtable derivada primeiro, base no fim). `0x190330`: `call 0x18fee0; test $0x1,%bl; je; mov $0xd0,%edx; call operator delete (0x1b2e84)` — deleting dtor, tamanho de delete `0xd0` (208). `0x190450` (L1 slot 0): instala L1 (`0x190456`) e operator delete tamanho `0x8` se flag — deleting dtor de Logger. 
- **C144 (R, CR5):** J P-J1: o candidato `0x208491` está refutado E identificado.** Não é slot 9 do callback: é `IMoniker::BindToStorage(NULL, NULL, IID_IPropertyBag, &pPropBag)` na enumeração DShow de dispositivos (cadeia completa em R3.4). O mesmo idioma vale para `0x1e9f26` (fn `1e9b40`) e `0x1e5c1c` (fn `1e57b0`). A refutação de J é reforçada pela identificação positiva (e pelo facto de IID_IPropertyBag ter o mesm
- **C145 (R, CR6):** J P-J1 (premissa parcial): slot 9 TEM sítio de chamada (MF).** A premissa "nenhum sítio encontrado" fica parcialmente resolvida: o sítio real é `0x1fd00a` em `1fc830` (slot 5 MF), com a string `"enum src reader modes failed:"`. Continua por encontrar o sítio DShow (`201030`) e o de slot 10.
- **C146 (R, CR7):** D19 (reforço de K/CK2): `0x15bbd0` estava referenciada e agora está caracterizada.** Não é "nunca referenciada": é o Run do Blur (slot 6 da vtable `0x180247520`, única referência qword em VA `0x180247550`), descompilada nesta parte (R1.1).
- **C147 (S, CS1):** P-N6 FECHADO (R40-N, N2.2/P-N6):** a Parte N deixou
- **C148 (S, CS2):** P-N3 FECHADO (R40-N, I-N1):** a Parte N deixou "a
- **C149 (S, CS3):** P-N1 FECHADO (R40-N):** "consumidores dos 59 globais
- **C150 (S, CS4):** P-N2 RESOLVIDO (R40-N):** "propósito dos dois
- **C151 (S, CS5):** Refinamento de I-N1 (R40-N):** os "10 UUID-Bs sem
- **C152 (T, CT1):** CT… a afirmações da Part Q** (ver §9).
- **C153 (T, CT2):** Part Q §4.3 (atribuição dos `lea` no `.node`):** os `lea` que a Part Q atribuiu a `SendMcpEvent`/`CheckGatewayAccess`/`mcpMetadata` referenciam **outras strings**: `0x180055638` → `"facetracking"` (não `SendMcpEvent`), `0x1800559bd`/`0x180060b6f`/`0x180060b84`/`0x180060ba8` → `"rotationAngle"` (não `CheckGatewayAccess`), `0x18004e668` → `". Skipping file..."` (não `mcpMetadata`) — porque os endere
- **C154 (T, CT3):** , §9): os `lea` que a Part Q atribuiu a estes nomes referenciam na verdade **outras strings** (`facetracking`, `rotationAngle`, `. Skipping file...`); as referências reais são outras (1 `lea` cada, ver T1/T2). No Core as VAs correctas **são** referenciadas pelo código (ver T3) — a conclusão da Part Q sobrevive aí; no `.node` a atribuição tem de ser refeita do zero.
- **C155 (T, CT4):** Part P §7.2 / Part Q §3 ("Settings > AI Agent Resources" é uma página de Settings):** **impreciso.** A página AI Agent Resources é uma **página de topo da app** — 7.ª e última entrada do registo de páginas do renderer (`_0x246d1a`, `main.9a096b52.js` ~3497671), ao lado de Devices, VIDEO, AUDIO, MAIPage, FilePage e DiagnosticPage — e não uma sub-tab de Settings. A frase "Settings > AI Agent Resourc
- **C156 (T, CT5):** Part Q §4.4 (hipótese `SendMcpEvent → NVMXNCLT_SetCoreBackendMetadata`):** **refutada.** O `.node` não chama `NVMXNCLT_SetCoreBackendMetadata` para o `SendMcpEvent` — chama **`NVMXNCLT_SetObject(0x56, buf96, 0x60)`** via `FUN_1800502e0` (`r40t_decompiled_node2.txt` + `r40t_decompiled_node3.txt`), e o Core despacha o índice `0x56` por `FUN_180004e40` → worker `FUN_18005b170` `case 0x56` → `FUN_1800
- **C157 (U, CU1):** O-I1 (hipótese "GUID/hex" REFUTADA; "mesmo helper triplicado" CONFIRMADA):** a Parte O propôs o triplete como "candidatas a instanciações de template do mesmo helper (formatação GUID/hex?)". A parte "GUID/hex" está **refutada**: as três funções são o núcleo de parsing de **campo monetário** (`std::money_get::do_get` → helper de extracção), provado pelas vtables `money_get` (U2a), pelo tipo `moneyp
- **C158 (U, CU2):** O2a #1 (papel do `0x1a1c90` REFINADO, contagens CONFIRMADAS):** a Parte O descreve `0x1a1c90` como "CUDA stream capture" (495 strings, `cuStreamGetCaptureInfo` ×7). As contagens confirmam-se exactamente (495 nomes, ×7), mas o papel é mais largo: é o **resolvedor versionado da API do driver CUDA** (495 símbolos `cu*` em 34 versões CUDA, 2000–12080), não uma função de stream capture — os nomes de ca
- **C159 (U, CU3):** D19/O1 (conceito "nunca referenciada" QUALIFICADO; números INTACTOS):** o censo D19/O mede **cobertura das rondas** (citações em documentos), não alcançabilidade no binário. As 5 funções desta parte têm todas chamadores directos no Core (U4b: 1–2 cada), ao contrário das 5 da Parte J (0 directos). Os números do censo (858/4.504 adjudicado) **não mudam** — muda só a leitura: "nunca referenciada" ≠ "
- **C160 (U, CU4):** Método RTTI (CORRECÇÃO de método, não de conteúdo):** o layout do Complete Object Locator neste DLL **não** é o clássico (`sig=0`, ponteiros de 64 bits). O layout real é `sig=1, offset=0, cdOffset=0, pTD_RVA (DWORD), pCHD_RVA (DWORD), self_RVA (DWORD)` (provado no caso `LogFileObject`, U2e); a leitura "QWORD" devolve 0 COLs. Quem repetir RTTI neste DLL deve usar RVAs de 32 bits. Isto não corrige n
- **C161 (V, CV1):** o `call` em 0x115110 aponta para 0x114da0, não 0x14da0 — B23 refutado
- **C162 (V, CV2):** B1 "33830 … a partir da sessão (+0x2f08…)" — objecto errado
- **C163 (W, CW1):** CW5 a afirmações da Part T** (ver §9).
- **C164 (W, CW2):** ** a T dizia "Nenhum `lea` directo para a base da tabela" — correcto para a base parcial `0x18023fb80`, mas há 3 `lea` para a base real `0x18023fa90`, todos no constructor/destructor da classe dona.
- **C165 (W, CW3):** Part T §3.3 passo 8 ("presumivelmente via o par (0xf94a0, 0xf9600)"):** **confirmado e precisado.** A lambda Mcp invoca exactamente o **slot 43 (não-anónimo, `0x1800f9600`)** através de `FUN_1800283b0`, com `(telemetry, strings6, &user_struct, anon=0)`; o slot 42 (anónimo) nunca é invocado. O "Residual DESCONHECIDO" da T sobre o corpo do `operator()` fica resolvido (`FUN_18004c390`, 12 B, tail-jum
- **C166 (W, CW4):** Part T §3.2 ("Os outros 7 pares são, presumivelmente, os outros eventos Send*Event (Perf, Crash, Click, StreamDeck, …)"):** **confirmado em parte e precisado.** Os 15 pares não-Mcp são Click, EffectChanged, VirtualDeviceSelected, Perf, CameraSelectionChanged, MicSelectionChanged, SpeakerSelectionChanged, GpuPerfInfo, CamPerfInfo, MicPerfInfo, SpkrPerfInfo, ProcessMediaFileSessionInfo, GetMediaFile
- **C167 (W, CW5):** a afirmações da Part T** (ver §9).
- **C168 (X, CX1):** Parte S, S5.8 / P-S1:** S reportou "apenas uma escrita encontrada (`0x1c4b0` → 1 em `0x14ad78`)" e "quem preenche a tabela é DESCONHECIDO". Refutado como incompleto: o grep de S cobriu só `0x14ad30`/`0x14ad50`/`0x14ad78` e perdeu os assigns de string em `0x14ad38`/`0x14ad58`/`0x14ad80`/`0x14ada0`/`0x14ad90`/`0x14adb0` na mesma função. `0x1c4b0` preenche a tabela inteira (as duas strings do slot 0,
- **C169 (X, CX2):** e destrutor
- **C170 (X, CX3):** identifica afa6900a = 3dvcMagicMirror e 6a4332da = badges. 8 unknowns: inalterados (3 resolvidos, 5 parciais, 0 unknown).**
- **C171 (X, CX4):** R40-N N2.3 (refinamento, incluído em CX1):** N chamou `0x1c4b0` apenas de "assign de string vazia `0x11b50b`". O contrato completo é: duas strings vazias (slot 0) + group id 1 + duas strings do slot 1 + registro do destrutor atexit.
- **C172 (Y, CY1):** R §3/§5 (P-J8 / slot 28): o chamador do slot 28 NÃO é DESCONHECIDO — há 3 chamadores reais.** A R afirmava "Slot 28 (`205e90`): chamador ainda DESCONHECIDO (zero chamadas directas)" e que a procura exaustiva por pré-carregamento só encontrara falsos positivos. A procura por `call *0xe0(%reg)` — padrão que a R não executou — encontra 3 sítios reais: `0x1f4b30` em `0x1f4a50`, `0x2001fd` em `0x2001a0
- **C173 (Y, CY2):** J6 (R40-J §3.6): "`0x205e90` é chamado só virtualmente por `0x1f4a50`" — INCOMPLETO.** Também é chamado por `0x2001a0` (gémea DShow do apply-mode, `0x2001fd`) e por `0x1f2d90` (função do fallback decodable, `0x1f2df1`). A afirmação de J6 vale só para o caminho nativo MF; o selector serve os três caminhos de aplicação de modo.
- **C174 (Z, CZ1):** … (o coordenador renumera para C76+).
- **C175 (AA, CAA1):** Y1.5 / Y-I3: "o logger recebe um ponteiro de mensagem nulo" — IMPRECISO.** O call site do mismatch (`0x15eb6c`) passa `rdx = lea 0x18022a7f8` — um ponteiro **válido e não-NULL** para um byte 0 em `.rdata` (C-string vazia), não um ponteiro NULL. Adicionalmente, `0x13f3f0` tem uma guarda explícita de NULL (ternário para `&PTR_18022a7f8`) que a Y não registou. O comportamento com NULL, agora verifica
- **C176 (AA, CAA2):** Y §7 (Y1-resto): "descompilar slot 5 `0x15d2d0` e slot 2 `0x15d350` e procurar o setter do modo de escala" — FECHADO, sem setter.** Slot 5 é teardown/unload e slot 2 é Load (AA1.2/AA3.1); nenhum escreve em `+0x238`.
- **C177 (AA, CAA3):** Y-I1: "o ctor FaceTrack `0x13d790`" — REFINADO, e "as tabelas são passadas a `0x139050` (rcx=struct, rdx=tabela 1, r8=tabela 2)" — REFINADO.** `0x13d790` é o **copy ctor** (2 params, fonte em rdx, 1 chamador `0x13fd48`); o **ctor primário é `0x139a30`** (1 param, 1 chamador `0x13bccb`). Cada chamada a `0x139050` recebe **uma** tabela (begin/end); as duas tabelas na stack do copy ctor são templates
- **C178 (AA, CAA4):** Y1.3: "a alcançabilidade [do defeito latente] depende de um escritor fora de {0..3} que não foi encontrado" — RESOLVIDO como inalcançável.** O censo exaustivo das 17 escritas em `+0x238` (AA1.3) prova que não existe tal escritor no DLL: o modo é sempre 0 e o ramo `else` de `0x15dcb0` é código morto na prática. (Ressalva: escrita directa de memória fora do DLL não pode ser excluída por análise está
- **C179 (AC, CAC1):** , ver §6)
- **C180 (AC, CAC2):** , ver §6):** o valor de `0x17c480` (WorkingSet MB) alimenta a métrica **nº 2 ("CPU-Mem:")**, não a 1ª; a 1ª métrica ("CPU-Usage:") vem de `0x17c520` = `*(stats+0x18)`.
- **C181 (AC, CAC3):** (ver §6):** o `param_4` NÃO é `vector<double>` (como diz a U3a): é `vector<string>` de valores formatados; os doubles crus vão para o `param_2` (vector local `local_920/930`).
- **C182 (AC, CAC4):** U3c/P-U3 (origem dos contadores):** os valores NÃO vêm directamente de "contadores ETW/PDH" lidos em `0x173fc0`: `0x173fc0` só lê **campos em cache** do System Stats através dos getters `0x17c4xx`/`0x17c5xx`. As fontes reais são: PDH (só CPU-Usage, `0x17d5b0`), NVML dinâmico (todas as métricas GPU/App-GPU, `0x17d900`), `K32GetProcessMemoryInfo` (CPU-Mem, `0x17c480`, live), `GetSystemPowerStatus` (
- **C183 (AC, CAC5):** U2/P-U2 (slot 11 RESOLVIDO):** o virtual do slot 11 (+0x58) chamado pelo triplete `money_get` é **`std::moneypunct<Elem,Intl>::do_neg_format()`** (não `ctype::do_widen` nem `numpunct`); o `do_widen` é o do **slot 7 (+0x38)** sobre o facet `ctype`, provado pelos corpos de `0x1d5270` e `0x91a0` e pelas vtables RTTI.
- **C184 (AC, CAC6):** e compara com o nome NVML em `stats+0x10c` (posto por `0x17cac0`). Em match: guarda o handle em `stats+0x218` e loga `"Found matching GPU: <nome>"` + `"GPU found with nvapi"`; sem match: `"GPU not found with nvapi"` (e `stats+0x218` fica como estava).
- **C185 (AC, CAC7):** , ver §6)
- **C186 (AC, CAC8):** , ver §6):** o Core **não importa `nvapi64.dll`** (33 DLLs importadas, lista verificada por parsing do directório de imports), mas a thread NVML `0x17d900` usa NvAPI **dinamicamente** (via `0x19a0c0` + `nvapi_QueryInterface`, cf. R39 item 232) para a enumeração/matching da GPU e para o CoProc power-state (`+0x210`). GPU metrics vêm de **NVML + NvAPI dinâmico**, não de PDH.
- **C187 (AC, CAC9):** , ver §6).
- **C188 (AD, CAD1):** CAD4** (ver §9).
- **C189 (AD, CAD2):** ** se `*(telemetry+0x98) != 0` → `*(+0x98)(json, ficheiros)` (com `param_7` como flag de callback); senão se `*(telemetry+0x90) != 0` → `*(+0x90)(json, ficheiros)` (com out-param `&local_188`); senão → `*(+0xa8)(json, ficheiros, n2, n1)`. A escolha é pela **disponibilidade dos ponteiros** no objecto `Telemetry`, não pelos argumentos do chamador; `param_6 != 0` sem `+0x90`, ou `param_7 != 0` sem `+
- **C190 (AD, CAD3):** a varredura da W só procurava `%r10`). A chamada é `call *%rdi` em `0x180042605`, com `rcx = %rsi` (o `ITelemetry*`), `rdx = lea 0x60(%rbp)` (a string da versão), `r8 = lea 0x48(%rsp)` (vector de ficheiros nº 1, vazio), `r9 = lea -0x70(%rbp)` (vector de ficheiros nº 2, com o `crash_summary.json`), 5.º arg = retorno de `FUN_180039600` (a user struct por defeito `"undefined"`), 6.º = 0, 7.º = 0 (sem
- **C191 (AD, CAD4):** ** (ver §9).
- **C192 (AE, CAE1):** destrói o `ios_base` em `buffer+0x75c0` (`std::ios_base::vftable` + `_Ios_base_dtor`), destrói streambuf/ostream via `0x190130`, liberta o buffer heap OU marca o buffer TLS como reutilizável (`TLS+0x1000 = 1`) /
- **C193 (AE, CAE2):** / R40-AA AA4-resto / §7 / "identidades de `0x190050` (sink do log, 202 B) e `0x196410` … pendentes" / **RESOLVIDO: ambas são maquinaria do Google glog** (nomes RTTI `google::LogMessage::LogStream`, `google::base_logging::LogStreamBuf`, `google::_anon_…::LogFileObject`; literal `"WARNING: Logging before InitGoogleLogging()"` em `0x18024efc0`): `0x196410` = acessor do stream (`*(registo+8)+0x7538`);
- **C194 (AE, CAE3):** ** O intervalo do Run em `core_dis.txt` (`0x160ed0–0x16181d`, 649 linhas) tem de facto **0 ocorrências de `0x130(`** — mas tem a constante FNV-1a 64-bit `0xcbf29ce484222325` em `0x161155` e os acessos ao mapa nos seus offsets de campo (`0x148(`, `0x160(`, `0x138(`, 1 cada). A razão: o compilador nunca forma o endereço `nó+0x130`; acede directamente aos campos do mapa em `+0x138` (fim/sentinela = m
- **C195 (AE, CAE4):** / R40-V V3.5 / "o mapa(?) em `+0x7e8` (via `160870`)" / **Não é um mapa.** `0x160870` é uma cópia por intervalo indexada (array heap `+0x08`, capacidade/máscara `+0x10`, offset `+0x18`, contagem `+0x20`; sem hash nem comparação de chaves) e `0x10c8c0` é a sua limpeza/destruição. Tipo STL exacto DESCONHECIDO (candidatos: `std::deque` / contentor `vector<bool>`-like; resolveria: descompilar `0x98fc0
- **C196 (AE, CAE5):** / R40-V V3.1 / (lista de slots 0–7; "Nenhum dos 7 slots acede a `+0x130`") / **Refinamento: a vtable tem 12 slots** — 8=`0x160a20` (wrapper copy-state), 9=`0x160e30` (reset), 10=`0x11030` (stub return-0), 11=`0x0fec0` (stub return-0). A conclusão estende-se: **nenhum dos 12 slots** acede a `+0x130` (o acesso é inline no slot 6). /
- **C197 (AE, CAE6):** / R40-AA AA-I2 / "`0x160b40` … recebe `(this, this, source)`" / **Refinado: `param_1` (this) não é usado** no corpo — só `param_2` (dest) e `param_3` (src). O copy ctor passa `(this, this, source)` mas só os args 2/3 importam. O resto de AA-I2 mantém-se (não toca em `+0x238`; aqui provado também para `+0x130`/`+0x848`). /
- **C198 (AF, CAF1):** O retry Disasm16390-first foi executado como controlo e reproduz a falha nos dois endereços (ver AF1.2); as funções verdadeiras descompilaram OK no mesmo lote.
- **C199 (AF, CAF2):** R40-X, X1.1/X1.2: o slot 6 (`0x4bc30`) NÃO é o vector deleting destructor — é `AsyncWorker::Destroy()` (`delete this`).** Prova: corpo de 17 B sem loop nem leitura do contador; `edx` é sobrescrito com 1; tail-call ao scalar deleting dtor via `vtable[0]`. Consequência: a vtable base tem 8 slots = os 8 virtuais declarados de `AsyncWorker`, sem slot de vector deleting dtor.
- **C200 (AF, CAF3):** R40-X, X1.4 (refinamento):** o dtor base `0x4bb60` chama `napi_delete_async_work(env, work)` com **2 args** (`rcx = +0x08`, `rdx = +0x10`), guardado por `+0x10 != 0`. X escreveu "chama `napi_delete_async_work(param_1[1])` se `[2]!=0`" — a leitura de 1-arg veio da assinatura incompleta do Ghidra; a forma correcta é a de 2 args. (O layout de membros daí derivado mantém-se.)
- **C201 (AG, CAG1):** … (o coordenador renumera para C76+).
- **C202 (AG, CAG2):** / R40-AB AB1.5 (tabela, linha 2) / "0, depois 0xd (13) — duas chamadas" / **Uma emissão, if/else:** se live → chave 0; senão (background-source) → chave 0xd com blob de defaults. Não há segunda chamada incondicional (o caso 1 é que tem duas: 0 condicional + 2 sempre). /
- **C203 (AG, CAG3):** / R40-AB AB1.5 (tabela, linha 3) / "3 → 0" (incondicional) / **3 → 0 só se `!bVar6`** (live E VSR activo E GreenScreen activo suprimem a chave; ver §AG2.3). /
- **C204 (AG, CAG4):** / R40-AB AB1.5 (tabela, linha 0xf) / "0xf → 0x11 (17)" (incondicional) / **0xf → 17 só se `!bVar9`** (live E VSR E GreenScreen E vignette suprimem a chave; ver §AG2.3). /
- **C205 (AH, CAH1):** CAH4** (ver §6).
- **C206 (AH, CAH2):** (§6):** a AD dizia que, com `f718 != 0`, o init aborta "sem `f700 = 1`". Isso só vale para as falhas detectadas nos **quatro gates anteriores** (antes de `49570`, do lançamento da thread de sessão, do Crash `41d10` e do SystemInfo `44260` — esses saltam directos para o epílogo `0x180036bf4`, sem tocar em `f700`). **Uma falha detectada durante o drain não impede `f700 = 1`.**
- **C207 (AH, CAH3):** R37 item 160 (tabela effectId→tipo do `.node`):** **impreciso num ponto.** A coluna "tipo" da R37 é a **saída do `switch` de `processMediaFile`** (`0x5f3a0`, verificado nesta parte, §2.2), **não** um campo das entradas da tabela. O qword em `+8` de cada entrada contém outros inteiros pequenos (`0x38`, `0x1c`, `0x34`, `0x1d`, `0x2e`, `0x41`, `0x42`, `0x8`, `0x2f`, `0x4`, `0x5`, `0x6`, `0x22`, `0x33
- **C208 (AH, CAH4):** ** (ver §6).
- **C209 (AI, CAI1):** / R40-AE AE1.7 / "o escritor de grafo+0x539 … não existe no DLL — só há 2 ocorrências de `0x539(` em `core_dis.txt`" / **REFUTADO: o escritor existe** — é o `memcpy` em `0x126460` (`0x12714b–0x12715f`) que copia o blob OTA inteiro (0xf3c) para `node-manager+0x129`. O grep da AE falhou porque a escrita usa a base `+0x129` com comprimento `0xf3c` e nunca forma o endereço `+0x539`. (Mantém-se: nenhum
- **C210 (AI, CAI2):** / R39 B1.3 / "copia o blob 0xf3c inteiro do static para cada novo objecto de grafo em `+0x129`" / **CORRIGIDO: o destino NÃO é o grafo — é o node-manager** (`*(grafo+0x58)`), no seu `+0x129`. Prova: `rbx = *(grafo+0x58)` (asm `0x12711e`, com `r13 = &grafo+0x58` desde `0x126fc1`); o flag `+0x128` e o array `+0x129` pertencem ao node-manager (ctor `0x13ee20` escreve `+0x128 = 0` e `+0x1065`); `grafo
- **C211 (AI, CAI3):** / R39 B1.4 / R40-AE AE1.7 / "`param_1` de `0x144d80` é o objecto-grafo" (R39: "todos passam o objecto de grafo como `param_1`"; AE: "objecto-grafo (`param_1`)") / **CORRIGIDO: `param_1` de `0x144d80` é o node-manager** (`*(grafo+0x58)`), provado pela cadeia `0x126460 → {0x14b770, 0x149230, 0x146450} → {0x149c80, 0x1453e0} → 0x144d80` (AI1.3, com `rcx` verificado em asm em cada salto). O grafo é o 
- **C212 (AI, CAI4):** / R40-AE AE3.2 / "o contentor `+0x7e8` … candidatos: `std::deque` / contentor `vector<bool>`-like" (pendente, "resolveria: descompilar `0x98fc0`") / **RESOLVIDO: é `std::deque` (MSVC).** `0x98fc0` é o `_Growmap` (duplicação, mínimo 8, cópia com rotação em torno de `+0x18>>1`, blocos de 2 elementos de 8 B); `0x10c8c0` é o `_Tidy`. `vector<bool>` excluído. O tipo apontado fica DESCONHECIDO. /
- **C213 (AI, CAI5):** / R39 item 234 (G15) / "`nvbcast_ar_gw` → 'Face Gaze Warp Models' → campo `+0x724`" e "`nvbcast_vfx_rl` → 'Studio lighting models' → campo `+0x828`" / **CORRIGIDO: `ar_gw` → `+0x828` (slot 8), `rl` → `+0xe40` (slot 14).** `+0x724` é o slot 7 (LowLight/`lld`). Prova: a construção dos vectores paralelos em `0x130ad0` (o ponteiro `+0x724` é anexado no bloco do "Low Light Webcam Denoise Models", `+0x8
- **C214 (AK, CAK1):** Chamadores: `0x279d6` (em `0x278c0`) e `0x4632f` (em `0x45f50`).
- **C215 (AK, CAK2):** (§6): `0x403a0` só corre no ramo de **re-begin** (sessão já activa, `+0xf9e8 != 0`): pára a thread de tick (`0x45e80`), limpa `+0xf9e8`, chama `0x403a0` (descarrega a janela anterior como telemetria), limpa `+0xfb10`. No begin fresco (`+0xf9e8 == 0`) só faz snapshot-e-reset (`0x173b10`). No fim, em ambos os ramos: `+0xf9e9 = 1`, `+0xf9e8 = 1`, `0x45cb0` (arranca a thread de tick), log `"BeginOffli
- **C216 (AK, CAK3):** AC §3f (sentido da flag do loop de 50 ms INVERTIDO):** o loop de `0x2a620`/`0x2a64d` continua enquanto `*(ctx+0xf9d0) == 0`, não `!= 0`. Provas: desmontagem em `0x2a7c2` (`movzbl 0xf9d0(%rbp),%eax; test %al,%al; je 0x18002a6a0` — volta ao topo só quando a flag é 0) e descompilação de `0x2a620` (`while (*(param_1 + 0xf9d0) == 0)`); `0x45cb0` (arranque) põe a flag a 0 e `0x45e80` (paragem) põe-na a 
- **C217 (AK, CAK4):** AC §5 P-AC1 residual #4 (ligação stats+0x38 → nome da sessão ETW REFUTADA):** o nome da sessão ETW é a string fixa **`"maxine_profiling_session"`** (25 chars), passada por `0x175b90` ao ctor do tracer `0x1785b0` juntamente com o GUID `{0x881737d3, 0x4a9fe6da, 0xb3269aa6, 0x5a85f454}` (`r40ak_decompiled.txt` linhas 1047–1180; `r40ak_decompiled2.txt` linhas 666–801: o ctor copia o GUID para `tracer+
- **C218 (AK, CAK5):** AC §3f/§0 (0x2a64d como "função de 433 B" — PRECISADO):** `0x2a64d` não é uma função — é um rótulo interior da função da thread `0x2a620` (498 B), cujo `.pdata` está partido em dois registos (`0x2a620` 45 B + `0x2a64d` 433 B). É por isso que o Ghidra recusa `createFunction` em `0x2a64d` ("Function body must contain the entrypoint") — a classe §9 aqui é "segundo registo de um par partido", não um e
- **C219 (AL, CAL1):** R37-C, entrada 12 (`0x87533` / `0x86f00`): estrutura do op `0x50` corrigida.** R37-C descreveu o argumento como "path do arquivo (string_view) + handle da janela/bounds". O descompilado + asm mostram que a struct de 0x38 B é `{ponteiro do path, …, largura, altura, stride, duração100ns}` — **não contém HWND nem bounds**; HWND/bounds vivem no objecto da sessão (`+0x18`, `+0x48/+0x4c/+0x50/+0x54`) e 
- **C220 (AL, CAL2):** AJ I-AJ1, refinamento sem refutação:** AJ registou as 4 strings + "6 casos até `0x12a9f0`" e "4 callers em código de imagem/preview, subsistema por identificar". Confirmado o mapa completo de 10 códigos + default, e o subsistema agora identificado (NativeMediaPreview). Precisão: o call site `0x8649f` **não** é um validador — é o serializador `0x862b0` que rende um código guardado; só `0x876be`/`0x
- **C221 (AM, CAM1):** … (o coordenador renumera para C76+).
- **C222 (AM, CAM2):** / R40-AG AG2.4 ("resolveria: 143190 + 143b58/143999/1438ec") / `143b58`/`143999`/`1438ec` como funções de "criação do grafo" / **Não são funções**: são rótulos internos de `143190` (ausentes do `.pdata`; `core_dis.txt` linhas 328111/328154/328265), cada um o `lea` de um nome de nó. A criação do grafo é só `143190` (2.859 B). /
- **C223 (AM, CAM3):** copia um vector de
- **C224 (AM, CAM4):** / R40-AG §5 (AG1 parcial: "quem consome as imagens … `+0xb8`/`+0xf8`/`+0x138`") / "consumidor por frame NÃO está em `134a90`" (correcto, mas incompleto) / **Refinado**: `+0xb8` e `+0xf8` SÃO consumidos por frame — por `NvCVImage_Transfer` em `134a10` (GPU→CPU) e pela entrega em `12d360` — e `+0x38`/`+0x78` pelo Transfer/fallback (`134940`/`12ae30`). Só o **vector `+0x138`** continua sem consumidor
- **C225 (AM, CAM5):** / R38 ("input-surface singleton (136910/1377c0/137460/1376b0)") / `136910` como (só) input-surface / **Refinado**: `136910` (2.864 B) é o **alocador inicial das 4 staging images do pós-processador** (`+0x38` CPU, `+0x78` CPU, `+0xb8` GPU, `+0xf8` pinned; formato 7/U8; preenche `+0x38` com `0xff000000`), chamado de `126460` com o global (`0x126525`/`0x127385`) e de `137c10` (`0x138891`); `1377c0` (
- **C226 (AN, CAN1):** CAN5** (ver §6).
- **C227 (AN, CAN2):** AH §7 AH-P2 ("o conteúdo do registo do CSTMGR (`b9db0`/`b9c10`) resolveria [o nome do estado 1]"):** **refutado.** O registo foi lido por dentro (§1.1): é um `std::map<int, StateObj>` sem nomes — o objecto de estado (0x68 B) não tem campo de nome e nenhuma string do binário nomeia os estados 1/2/3. O nome não existe no código distribuído; só fonte/símbolos externos o resolveriam.
- **C228 (AN, CAN3):** AH §7 AH-P4 ("chamadores JS/`.node` das chaves `SetUint32` `0x36`/`0x1a`/`0x19` — nenhum encontrado nesta build"):** **refutado quanto ao `.node` para `0x19`/`0x1a`.** O `.node` **chama** as chaves `0x19` (worker `57110` caso `0xc`) e `0x1a` (caso `0xd`), com o valor em `work+0xe4`. Mantém-se por identificar o **método JS** que enfileira a op `0xd` (e a origem dos valores 2/4). Sobre `0x36`: conti
- **C229 (AN, CAN4):** AH §2.2 / CAH3 (o qword `+8` da tabela effectId):** **reforço.** Não só o "tipo" é a saída do switch (CAH3) — o qword `+8` **não é lido por nenhum dos dois percursos da tabela em `5f3a0`** nem pelos outros dois acessos à tabela no `.node` (`4d760`, `51140`). O campo é, pelo código examinado, um campo sem consumidor.
- **C230 (AN, CAN5):** ** (ver §6).
- **C231 (AO, CAO1):** e do contentor (CAO2).
- **C232 (AO, CAO2):** / R40-AI AI3 / AI3.1 / "o contentor em `+0x7e8` é um `std::deque<T*>` (MSVC), com elementos de 8 B. O tipo apontado `T` fica DESCONHECIDO — o que o resolveria: achar os `push_back` em `+0x7e8`" / **REFUTADO: não é um deque de ponteiros — é `std::deque<double>`.** O único push no deque `+0x7e8` (`0x161bcd`, em `0x161b00`) guarda `(double)fVar10` (um `hypotf` de deltas 2D normalizados) por valor no 
- **C233 (AO, CAO3):** / R40-AI AI1.1 (frase) / "A sessão é `malloc(0x928)` + ctor `0x114da0` (654 B), via a fábrica `0x1150f0` (`mov $0x928,%ecx; call malloc; call 114da0; *out = sessão`)" / **PRECISADO: a fábrica devolve o endereço do slot, não a sessão.** `0x1150f0(out)`: `rax = malloc(0x928)`; `114da0(rax)`; `*out = rax`; `return out` (`mov %rbx,%rax` em `0x115119`). Quem usa o valor de retorno como sessão lê mal — 
- **C234 (AP, CAP1):** Tem exactamente **3 escritas**: o reset a 0 no prólogo do init do presenter `0x82910`, o código de validação do init no caminho de erro de `0x82910`, e — a escrita que produz códigos em cada frame — a validação de upload NV12 no presenter `0x83750`, que escreve o código **incondicionalmente em cada `present`**. Os códigos −41/−42 do `GetObject` são a convenção partilhada **nulo vs tamanho errado**
- **C235 (AP, CAP2):** , inicializa 2 mutexes em `+0x208`/`+0x258` (`_Mtx_init_in_situ`), põe `+0x2a8` a `0x100`, `+0x2b0`/`+0x2b8` a `1.0` (`0x3ff0000000000000`), e a string de estado `"created"` em `+0x300`. O dtor destrói o presenter em `+0x78` (`0x91620`), os mutexes (`0xabfd0` em `+0x208`/`+0x258`), o objecto em `+0x2a8` (`0x91850`), e as strings em `+0x198`/`+0x1b0`, com o `std::wstring` do path (`+0x28`, `_Myres`
- **C236 (AP, CAP3):** AL2.3, refinamento do meta struct do `GetObject` op `0x54`.** `+0x20` = flag "copiado" (u32, 0/1) e **+0x24 = width** (AL tinha `+0x20 {?, largura}` — o `?` é a flag); **+0x30 = (há dados ? 1 : 0)**, um booleano "frame presente", não um enum de pixel format (o pump lê-o como formato==1); **+0x18 = última sequence vista** (o Core só copia se a sequence diferir). O resto da tabela de AL2.3 (+0x00 ha
- **C237 (AQ, CAQ1):** O que cada um faz com ela: ambos constroem um facet `codecvt` — ver §2c, "Instaladores da vtable codecvt".
- **C238 (AQ, CAQ2):** AC §162 (precisão do mecanismo de escrita de stats+0x38):** o basename NÃO é escrito directamente por `0x17c8a0` em `stats+0x38`: `0x17c8a0` devolve a string para um local (`local_2a8`) e é `0x17cac0` que a copia para `stats+0x38` com o copy-assign `0x25a60` (`r40ac_decompiled2.txt` linha 481). O facto ("o resultado fica em stats+0x38") mantém-se; só o mecanismo fica precisado.
- **C239 (AQ, CAQ3):** AE1.1 ("vtable FaceTrack tem 12 slots" — INCOMPLETO):** a vtable FaceTrack tem **15 entradas** (slots 0–14), não 12: COL em `0x247700`, entradas `0x247708–0x247778`, e a seguir começa a string `"NvMaxine_FACE_TRACK\0"` em `0x247780`. Slots 12–14 = `0xfec0`, `0xff20`, `0x161920`. O mesmo esqueleto de 15 entradas vale para os outros 6 nós da corrida `0x247700–0x247a80` e para os sub-nós FaceDetect (
- **C240 (AQ, CAQ4):** AK1b (ordem dos campos da struct de notificação `local_a8` — PRECISADA):** a AK listou `{0x1000, size, type, notif_data}`, mas a ordem em memória, provada pelas stores em `0x3fc60` (`movl $0x1000,0x20(%rsp); mov %ebx,0x24(%rsp); mov %rbp,0x28(%rsp); mov <size>,0x30(%rsp)`) e confirmada pelo consumidor `.node` (`0x5db50` lê `+0x4` como type e `+0x8` como ponteiro de dados), é **`{+0x00: u32 0x1000,
- **C241 (AR, CAR1):** / R40-AE AE-I3 / "`0x160d20`: acessor `&nó+0x838`. Devolve o endereço do campo da face-box em `+0x838` (largura, cf. Run `0x1612xx`)" / **O campo `+0x838` não é a face-box nem uma largura: é a origem do crop (x).** O Run escreve `+0x838/+0x83c` com a saída do suavizador clampada (AR2.2); a face-box vive no FaceDetect (`+0x1d0`, AR3) e nunca em `+0x838`. O acessor `0x160d20` (`lea 0x838(%rcx),%rax;
- **C242 (AR, CAR2):** `+0x840/+0x844` são o TAMANHO do crop,
- **C243 (AS, CAS1):** ** Assinatura confirmada pela documentação NVIDIA (NvCVImage API Guide, docs.nvidia.com): `NvCVImage_Alloc(im, width, height, format, type, layout, memSpace, alignment)`. Enums: `NVCV_U8`=1; layout `NVCV_CHUNKY`/`NVCV_INTERLEAVED`=0, `NVCV_PLANAR`=1; pixel formats UNKNOWN=0, Y=1, A=2, YA=3, RGB=4, BGR=5, RGBA=6, BGRA=7; memSpace: NVCV_CPU / NVCV_GPU (=NVCV_CUDA) / NVCV_CPU_PINNED (a documentação l
- **C244 (AS, CAS2):** AM §5 "`144d80` chamado pelo linker `149c80` em 4 sítios": só 2 dos 4 sítios estão em `149c80` (`0x14a413`, `0x14b144`); os outros 2 estão em `1453e0` (`0x145922`, `0x146156`).** (R39 B1.4 já listava ambos os chamadores.)
- **C245 (AS, CAS3):** ** Em `144d80`: nome em `0x180244b90` testado em `0x145297` (`call 13cad0`, `test %al,%al; je 0x1452d5` se diferente) e, em match, `lea 0x539(%r14),%rdx` em `0x1452a7`; nome em `0x180245088` testado em `0x1452e0` (`je 0x145353` se diferente) e, em match, `lea 0x949(%r14),%rdx` em `0x1452f0`. Leitura das strings no ficheiro (PE VA→offset): `0x180244b90` = `"NvMaxine_EFFECT_VIGNETTE"`, `0x180245088`
- **C246 (AS, CAS4):** ** Não existe campo `+0x200`. `144000` faz `decq 0xc8(%rdi)` em `0x1441dd` (asm verificado); `13ee20` escreve `*(param_1+200)=0` onde o `200` do Ghidra é **decimal** = `0xC8`. Grafo `+0xC8` é a contagem de elementos do unordered_map (`_Mysize`, cabeça da lista em `+0xc0`): inicializada a 0 no ctor, decrementada no erase de nó em `144000` (depois de `143cc0` destroy + `free` do objecto 0x148 e eras
- **C247 (AS, CAS5):** Descrição de AM de `125670`:** correcta em substância (único chamador `12d360`, tail-jump para `144a90`), mas a descompilação Ghidra rotulada `125670` em `r40as_decompiled3.txt` é o corpo de `144a90` alcançado pelo tail jump; `125670` em si são 24 B de asm.
- **C248 (AS, CAS6):** AM §AM1.6 grafoObj `+0x00` "(key<<32/index)": válido só para os node-graphs.** Para o objecto LAYER, `+0x00` guarda o stream CUDA (`142390` passa o stream como argumento id de `13ed00`). `+0x00` é uma união: stream (layer) vs id (node-graphs).
- **C249 (AS, CAS7):** Pergunta aberta de AM §3.4 ("`137c10` escreve imagens do layer? alguma imagem aponta para `+0x138`?"):** respondida. `137c10` **não** toca nas imagens do layer (só realoca as 4 staging e limpa `+0x138`/`+0x150`); a ligação `+0x138`→layer é feita pela config de `126460` (imgA/imgB) + `142390`, não por `137c10`. `134220` confirmado como o clearer de `+0x138`; `137880` clarificado (limpa o vector `+0
- **C250 (AT, CAT1):** AN IT-AN4/§3.2 (and the task briefing):** the `.node` N-API table has **57 methods, not 17**. AN's 17 are the tail of the table (from `SetVideoPreviewConfiguration` through `setEULAAccepted`); the string table at `0x180128c38` contains those 17 names inline, which is why the count looked like 17. Full map in AT1.
- **C251 (AT, CAT2):** AN-P3:** no JS method enqueues op 0xd — **the premise is refined, not just unanswered**. Op 0xd is dead code in this build (AT4): no ctor call site passes 0xd, and 57cb0 has no 0xd case. The JS emitter that would carry the values is `updatePTTState` → `CORE_EVENT_MAI_PTT_STATE`, but 5bae0 drops that event (AT2/AT11). The remaining question is why the case exists (P-AT1).
- **C252 (AT, CAT3):** AN-P4 / AH-P3: RESOLVED.** The `.node` effectId table +8 qword **is** read — it is the **Core key** (SetUint32 key for type-1 effects, SetObject key otherwise); +0 is the subscribed-effects bitmask bit; +0x3c is the request type. Full table + proof chain in AT5.
- **C253 (AT, CAT4):** AN-P2: RESOLVED.** Values 2 and 4 of CSTMGR state 1 are the **MAI PTT state enum**: 2 = `StartRecordingRequested`, 4 = `StopRecordingRequested` (enum 0=Invalid, 1=Idle, 2=StartRecordingRequested, 3=ListeningInProgress, 4=StopRecordingRequested, 5=StoppedListening, 6=FailedToListen; renderer_main.js @3517400). Full chain in AT10–AT12.
- **C254 (AT, CAT5):** AN §3.2 ("renderer_main.js / preload_extracted.js have zero setUint32/Cstmgr references"):** refined — the bridge is not a literal `setUint32`/`Cstmgr` string but **`window.CoreApi.communicate` → `ipcRenderer.invoke('maxine-core-comm')` → main.js → `backend_comm.CoreCommApi`** (AT11). The earlier grep missed it because `CoreApi`/`communicate`/`maxine-core-comm` are string-table entries in the obfu
- **C255 (AT, CAT6):** Ghidra desync (SETUP_GHIDRA.md §9):** `.node` function **75a60** (560 B per `.pdata`) cannot be created by Ghidra — `createFunction failed: Function body must contain the entrypoint` (AT13). Its callee 5c560 decompiled fine; the caller stays unread.
- **C256 (AU, CAU1):** , nem o HRESULT de `0x91060` (hipótese examinada e refutada, AU9.4). 8 unknowns: inalterados (3 resolvidos, 5 parciais, 0 unknown).
- **C257 (AU, CAU2):** ** o corpo Ghidra mede **7.412 B** (`size=7412` no cabeçalho do descompilado — é o número que AP e o briefing citam), mas o registo primário do `.pdata` (`pdata_r33.json`, `"0x5b170": 7644`) mede **7.644 B** (0x5b170–0x5cf4c) — o número que a Part T citou. Os dois estão certos sob medidas diferentes; o `.pdata` é a medida autoritativa da função. Há ainda um registo `.pdata` sobreposto `"0x5b30": 4
- **C258 (AV, CAV1):** O nome do tipo lê-se em `COL+12` (tdRVA) → TypeDescriptor → nome em `td+16` (o TypeDescriptor é `{pVFTable, spare, name[]}`).
- **C259 (AV, CAV2):** , mais a vtable base `NvMaxineNode` em `0x180244b08` e a `NvMaxineFrameGeneration` em `0x180244bb8` — **todas com exactamente 15 entradas** (slots 0–14). Slot 10 = `0x11030` (return-0/false) em todas **excepto** GazeWarp (`0x31770`, return-1/true). Slot 9 = `0x128680` em todas excepto FaceTrack (`0x160e30`), Denoising (`0x164260`) e StudioRelighting (`0x16c2a0`). Slot 13 = `0xff20` em todas except
- **C260 (AV, CAV3):** AQ §3/AQ3b ("type 6 — cópia de 16+8 B via xmm0/xmm1; detalhe por mapear" — RESOLVIDO/PRECISADO):** os 16+8 B são a passagem da struct de notificação (0x18 B) para `0x5d800`, não a cópia do payload. O payload type 6 tem **0x38 B** (`{data_size, width, height, +0x18 ?, raw_ptr, effect_id}`), é deep-copiado por `0x5d800`, logado (size/width/height) e entregue por um **segundo** threadsafe function (`
- **C261 (AV, CAV4):** O `0x1b2e48` é o `operator new`; `0x11d440` é o ctor de `std::string` vazia; `0x1bace8` é o `_Mtx_init_in_situ` (mutex, 2º argumento 2 = tipo recursivo — o Ghidra nomeia-o assim e o slot 11 do Relighting bloqueia/desbloqueia o mutex em +0x2a8). Assimetria registada: o GazeWarp **não** tem mutex em +0x130 — tem aí uma string SSO vazia e o campo `+0x158=0x44` (68); o Transfer também não tem mutex em
- **C262 (AW, CAW1):** AR-I1 / AM: the `0x16a1f0`-cluster node is NvMaxineVignette, NOT GazeRedirection
- **C263 (AW, CAW2):** AR-I2: NvVFX parameter `"State"` is the Denoising temporal state buffer, NOT a face-box pointer
- **C264 (AW, CAW3):** AR-I3: `0x162be0` is Denoising resource cleanup, NOT a detection-block destructor
- **C265 (AW, CAW4):** AR-I2 call attribution: the two `0x1654b0` calls are in Run `0x164300`, NOT in Load `0x162ce0`
- **C266 (AW, CAW5):** AE "12-slot interface": FaceTrack's vtable has 15 slots (0–14)
- **C267 (AW, CAW6):** Vignette `+0x314` default is 0.6625f, not 0.65f
- **C268 (AW, CAW7):** AR-I5: the crop table has 12 outer entries, not 7; the example record is the (640,360) entry
- **C269 (AW, CAW8):** `0x139710`'s param_2 is a (begin,end) pointer pair (a record range), not a single key pointer
- **C270 (AX, CAX1):** AT13 / CAT6 (75a60): CORRECTED, not confirmed.** `0x180075a60` is **not** a function: no `.pdata` entry starts there; it is an interior basic-block entry 0x4d bytes into the 243-byte `.pdata` function `0x180075a13`–`0x180075b06`. The "560 B" size is wrong (no nearby `.pdata` entry is 560 B). The actual caller of 5c560 is the 29-byte thunk `0x180075b50` (decompiled OK in this part), address-taken i
- **C271 (AX, CAX2):** AT14 / P-AT6 (op 0x12): RESOLVED.** Op 0x12 is dead end-to-end: no 55d00 branch (AX3), worker jumps to epilogue (AX4), complete returns without invoking the callback (AX5), and the renderer never invokes it (AX9–AX10). The intended result path (main.js Promise `{status, image_data}`) never settles. It is dead in two independent places (UI + native), unlike op 0xd which is dead only at the enqueue 
- **C272 (AX, CAX3):** AT's 51ca0 decompilation (`r40at_decompiled_node.txt`): INCOMPLETE.** The `find("GetGenAIImage")` block at `0x180054d47` (three incoming jumps, sets request+0x38) exists in `node_dis.txt` but is absent from Ghidra's decompilation of 51ca0. Any reasoning from the decomp alone misses the +0x38 flag (AX12). The disassembly is authoritative here.
- **C273 (AX, CAX4):** AT11 (main.js string counts): EXTENDED.** main.js also carries the `'get-ai-generated-image'` channel (`0x4f8`) and the two literal GenAI log lines (`"Main / Received request for GenAI image / "` and `"Main / received callback for GenAI from backend_comm / status : "`); `'GetGenAIImage'`×1 (`0x2cf`) confirmed. The `maxine-core-comm` handler and the GenAI handler sit adjacent in main.js.
- **C274 (AY, CAY1):** AU10.1/AU5, correcção de arquitectura: o registry `0xbd300` é indexado pelo handle (u64), não pelo nome do método; CreatePreview/DestroyPreview não o usam; a string `"CreatePreview"` é morta. Prova: `0xbd300` faz FNV-1a sobre os 8 bytes da chave u64; os únicos chamadores passam o handle; `0xb9f60` guarda a string e nunca a lê.
- **C275 (AY, CAY2):** AU9.3, refinamento do layout do struct 0x50: `+0x18` não é uma só flag — é `u32 1` (constante) em `+0x18` + `hasAudio` (u32) em `+0x1c`.** Prova: asm de `0xd7770` (`core_dis.txt:220699`, `movl $0x1,0x18(%rdi)` + `mov %esi,0x1c(%rdi)`); o `.node` só testa a metade alta (`local_218._4_4_`, `r40al_decompiled.txt:440,616`). A metade baixa (`= 1`) não é lida em `Initialize` — semântica DESCONHECIDA (ma
- **C276 (AY, CAY3):** AU10.1, "impl não identificado" resolvido: CreatePreview = `0xbbe80`, DestroyPreview = `0xbc410` (directos, não via registry).** Prova: `r40ay_decompiled2.txt:1,133`. O snapshot (`0xbc780` → `0xd76d0`) e Control/Copy continuam a usar o lookup por handle, como AU descreveu.
- **C277 (AY, CAY4):** só ficheiros **.mp4 + H.264** passam o gate de vídeo do probe. Um .mp4 HEVC/AV1 falha com a razão 2 — e o teste `codec ∈ {0,1,2}` de `0xd7770` (AY1.4) é inalcançável por esta via (código defensivo/morto para 1 e 2, ou válido por outro chamador de `0xd7770` — mas o único `call 0xd7770` no DLL é o de `0xbbe80`, `core_dis.txt:191879`).


## 5. Próximos números

- **691 em diante:** Rodada 41. Registrar aqui, na seção da rodada nos mestres e no relatório da rodada, na hora em que cada item for resolvido.
- **C278 em diante:** próximas correções.
