# ROTEIRO DE FOCO — Offline vs OTA + lógica do programador

**Foco total a partir da Rodada 41.** Todos os outros processos param;
as rodadas passam a tratar SOMENTE desta parte. O mapeamento e a
estrutura já estão feitos — agora é entender de onde vem cada coisa,
por que ela existe, e a lógica do programador: o que ele fez, o que
está fazendo, onde vai chegar. Sem isso, rodar em círculo não leva
a lugar nenhum.

Regras que regem este roteiro: REGRAS.md (A1–A16), em especial A10
(corrigir o errado, confirmar o certo, nenhum buraco sem entender
o porquê), A11 (tudo achado é registrado na hora) e A16 (teste real
do Broadcast desconsiderado — fim da fila).

## Premissa (Silvio, desde o início)

O mapeamento do programa existe justamente para isso, e o índice
existe justamente para isso: entender o que está funcionando, aonde
pertence cada coisa e aonde está chegando. Sem objetividade, sem
entender o que o programador passou e o que ele está fazendo, está
errado. A lógica do programador — o que ele fez, aonde está indo,
qual o objetivo dele — é a parte que temos que focar. Sem essa parte
do entendimento, está errado.

A perspectiva do programador se descobre pelo caminho de instalação:
sim ou não, sim ou não, sim ou não, em cada etapa. Ali já se encontra
o direcionamento, o que ele vai fazer, por etapa que ele faz, e as
regras. Cada porta sim/não do caminho é uma decisão dele — e o mapa
do programa é o registro dessas decisões.

## A lógica de perguntas (Silvio, 2026-12-05 ~02:22)

O fator principal é sempre achar a lógica do programador: o que ele
fez no início — criou o programa básico e adaptou a informação, do
ponto A ao ponto B, com a lógica dele, sem regras imediatas. As
perguntas fundamentais são as que ele mesmo estaria fazendo para
implementar. Cada pergunta é respondida sim ou não de acordo com o
código que ele fez, pelo caminho que ele passou:

- **P1 — Como ele fez os olhos?** Como essa parte está funcionando,
  passo a passo, do quadro da câmera até o quadro corrigido?
- **P2 — Por que ele ligou os efeitos em grafo?** O que cada nó
  recebe, o que entrega, e o que acontece se um elo falha?
- **P3 — Por que ele escolheu 68 landmarks, QualityLevel 21,
  fps 30/60?** O que cada número resolve no caminho dele?
- **P4 — Por que o lookaway existe mas nunca é enviado?** Onde o
  valor morre e por que ele deixou o caminho pronto?
- **P5 — Por que ele exigiu placa de vídeo para instalar?** Essa é
  a regra que ele quis forçar. Localizar a verificação de GPU no
  código (onde, qual API, o que acontece se falha) e provar se é
  necessidade técnica ou bloqueio: outros programas fazem o mesmo
  sem placa — se funciona sem, ele bloqueou para blindar o sistema
  e não ter concorrente. Entender a regra que ele colocou é
  entender a intenção dele.
- **P6 — O que ele deixou para o modelo decidir e o que ele deixou
  no código?** Onde termina o programador e começa o peso.

Cada resposta cita a evidência no código. Pergunta sem resposta
vira DESCONHECIDO com o que resolveria — nunca chute.

## Três motores, um objetivo — e o método vai-e-volta
(Silvio, 2026-12-05 ~02:24)

Nós já temos um programa hoje, e ele funciona — entre aspas. Não é
tão bom porque a gente ainda não entende a lógica do programador
dele. O método é o vai-e-volta: o dele funciona, mas funciona como?
Você vai no nosso, volta no dele, tira a dúvida — "preciso fazer
isso aqui, não, tem configuração, tem que arrumar aqui" — e melhora
o nosso. O nosso está bem, mas tem que melhorar a qualidade.

O objetivo é o mesmo nos três casos; só o motor muda:

- **O motor dele é a placa de vídeo (GPU).**
- **O motor do Windows é o NPU.**
- **Nós não temos nenhum dos dois — o nosso motor é o processador
  (CPU), diretamente.**

Por isso cada achado do mapa dele tem que ser traduzido para o
motor CPU: o que ele faz com a GPU, como fica no nosso processador,
o que muda no tempo por quadro (<33 ms) e na qualidade. A comparação
é essa — mesma lógica, motor diferente.

## O objetivo final (Silvio, 2026-12-05 ~02:25)

O que precisamos fazer para o nosso ficar tão bom quanto o deles,
mas sem utilizar o NPU e nem a placa de vídeo exclusiva deles.
Esse é o caminho, e agora estamos caminhando para o lado certo.

Nota sobre o hardware do Tony: a placa existe, sim — AMD RX 580
de 8 GB — mas não é a placa exclusiva deles (RTX). Se dá para usar
a RX 580 no NOSSO programa, é outra história, a ser avaliada quando
chegar a hora da nossa versão; ela não roda o Broadcast, que exige
RTX. O motor do nosso é o processador.

## O canal das duas vertentes (Silvio, 2026-12-05 ~02:31)

O checklist é o canal onde as duas vertentes trabalham juntas.
O nosso já funciona, entre aspas, mas não está tão bem — as
melhorias dele são informadas pelo Broadcast, e para isso
precisamos coletar as informações dele.

Mas não dá para pegar informação uma por uma, porque está tendo
muita informação vazia, sem objetivo. A ordem é esta:

1. **Arrumar o nosso usando o que já tem** — os parâmetros já
   coletados (240 itens, a tabela do comparativo, o checklist).
2. **Se faltar o que já tem, voltar ao Broadcast** — a pesquisa
   volta lá para buscar exatamente o que falta, e só aquilo.
3. **Cada item novo da pesquisa entra no checklist** com a fonte
   e vira implementação no nosso.

Nenhuma coleta sem objetivo: cada pergunta da pesquisa tem que
servir a um item do checklist ou a uma melhoria do nosso.

## Parte 1 — De onde vem cada coisa (offline vs OTA)

Pergunta central do operador (2026-12-05 ~02:15): se o Broadcast
funciona offline, tudo que ele precisa tem que estar dentro do
computador da pessoa. Não existem duas coisas num cenário offline.

- **F1 — Os pesos estão no instalador?** Re-varrer as 283 entradas
  do payload atrás de qualquer arquivo de modelo/peso (onnx, bin,
  engine, trt, nvmodel, plan, pesos embutidos em DLLs, blobs).
  Confirmar ou refutar o achado do inventário bônus (nenhum modelo
  no instalador), com a lista completa do que foi procurado e onde.
- **F2 — Quando e para onde o OTA baixa?** Rastrear o getOTAPaths
  (item 208) e os 6 registros OTA: quais modelos, para onde baixam,
  quando baixam (primeira execução? primeiro uso do efeito?).
- **F3 — O que o modo offline precisa no disco?** NvAR_Load /
  ModelDir: o que acontece se os arquivos do modelo não estiverem
  no disco — falha? baixa? usa outro caminho? ProcessMediaFile /
  InitLocalProcessorOffline funcionam sem nada baixado?
- **F4 — Instalador vs instalado.** Separar com precisão: o que vem
  no .exe e o que fica no disco depois de rodar + OTA. O que é
  estrutura/código local e o que é peso baixado — e quando cada um
  chega.
- **F5 — Se algum peso existir no payload:** caminho, tamanho, hash
  e a qual efeito pertence. Se não existir nenhum: provar a ausência
  com a varredura completa, não afirmar sem a lista.

## Parte 2 — A lógica do programador (olhos, do início ao fim)

O programa sempre foi focado nos olhos. Para cada decisão abaixo,
responder: o que ele fez, como fez, por que fez assim, onde vai chegar.

- **L1 — Por que FaceDetect → FaceTrack → GazeWarp → nvARPose?**
  Qual o papel de cada elo e o que cada um entrega ao próximo.
- **L2 — Por que 68 landmarks?** De onde vem o número e o que
  depende dele no resto do caminho.
- **L3 — Por que QualityLevel 21 (STREAMING_MEDIUM) como padrão?**
  Quem decide, quem pode mudar, o que muda no resultado.
- **L4 — Por que presets de fps 30/60?** A cadeia app → .node →
  SetObject(36) → slot 14 e o que cada elo faz com o valor.
- **L5 — Por que o ligador de grafo (1453e0/149c80)?** Como os nós
  se ligam por quadro e o que acontece quando um elo muda.
- **L6 — Por que o lookaway existe mas nunca é enviado?** A cadeia
  completa do EnableLookAway e onde o valor morre. (Respondida na R44: ele É enviado — ver item 926, C304.)
- **L7 — Para onde vai a saída?** Do efeito até a câmera virtual
  (OBS): o caminho do quadro final e o que cada etapa faz com ele.
- **L8 — O que o programador deixou para o modelo decidir?** Separar
  o que é código (nosso alcance) do que é peso do modelo (fora do
  instalador) — e o que isso significa para a nossa versão.

## Plano das rodadas (foco total)

- **Rodada 41:** F1 + F2 + F3 (pesos no instalador, OTA, offline) + **OLHOS — foco principal** (L1 adiantado + o recorte/região dos olhos, P1: como ele faz o efeito de olhar para um lado e mudar os olhos, passo a passo, do quadro da câmera até o quadro corrigido) — **COMPLETA (2026-12-07):** olhos = invólucro fino em volta de efeito fechado, patch único 256×64 regenerado (itens 691–709); nenhum peso no instalador, CONFIRMADO (710–723); OTA dispara 1× na primeira inicialização do Core, quem baixa é o utilitário na instalação (724–738); offline sem carregador próprio, falha seco sem os modelos (739–752); housekeeping C76–C277 + A1–A11 fechado; C278–C284. 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); #2 e #4 estreitados.
- **Rodada 42:** F4 + F5 (instalador vs instalado, conclusão offline) + listagem da R41 §6 (F2 11 alvos, F3 4, F1 4, OLHOS D-OLHOS-3/4/5, housekeeping D2/D4/D5; follow-up: 9 traduções CPU para o `CHECKLIST_NOSSO.md`) — **COMPLETA (2026-12-07):** censo instalador-vs-instalado 265 = 117 + 144 + 4 órfãos (itens 754–766); 0 pesos no payload, conclusão formal (767–773); listagem da R41 §6 fechada — handshake Verify resolvido, mic profiles + origem do `model_path`, slots OTA nunca tocados, static +0x04=−1 inicial (774–792); olhos: mutex não loga (fail-open), wrappers CUDA, ninguém lê as saídas fora do Core (793–801); D2 53/53 linhas §4 reparadas (0 restantes); D4 `memSpace` 1/0/1/2 (C285); D5 worker caso 36 no singleton (C286); C287–C290; checklist com as 9 traduções CPU (md5 `5f61b271…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); #2 e #3 estreitados.
- **Rodada 43:** L2 + L3 (a cadeia dos olhos e os números — L1 foi feito na R41) + listagem da R42 §6 (F4+F5 9 alvos, §6 7+1, OLHOS R43-1/2/3, D2 H-D2-2, D4+D5 P-AS9 + nome do singleton) — **COMPLETA (2026-12-07):** L2 — 68 nasce num só literal `0x44` no ctor do GazeWarp, fábrica `13bbc0` (itens 802–816, C301); L3 — 21 = `STREAMING_MEDIUM`, cravado a literal em 7 sítios com Strength 0.5f, ninguém decide em runtime (817–837, C291–C294); listagem da R42 §6 — `skipotadownload` leitura morta, `FeatureVersionList.txt` só em `--offline`, `RunTimeConfig`/`SetInstallDirPermissions`, diff exacto das duas `MaxineThinClientExt.dll`, `DownloadUrl` fallback NVI2, ramo `else` morto, string morta em 2 idiomas (838–846, C295–C300); triagem do §0(f) — memSpace confirmado pelo header público, CAE4↔CAO2 mesmo `std::deque<double>`, CSTMGR 3 estados, singleton irrecuperável (847–870); olhos — provedor CUDA resolvido (só Driver API `cu*`, sonda de stub 0x22, CUDA ≥12.0), 26 nomes JS do `.node`, 7 sítios de GetObject, gateway 0 referências, D-OLHOS-2 fechado, fade e matriz provados negativos no Core (871–890, C302); checklist 22 entradas novas [ ] + 3 por referência (md5 `72ac3589…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); #2, #3 e #4 estreitados.
- **Rodada 44:** L4 + L5 + L6 (fps, ligador, lookaway) + listagem da R43 §6 (R44-L3-a…i, D-L2-1…4, LA-1…12, LB-1…6, OLHOS restos: D-OLHOS-6 parcial, D-OLHOS-7, campos da struct GetPreviewState, flag +0x10 do nó GazeWarp) — **COMPLETA (2026-12-07):** L4 — ninguém decide 30 vs 60 (itens 891–904, C303); L5 — dois ligadores, ligação só no reconcile (905–925); L6 — o lookaway É enviado pelo toggle, premissa da R40 invertida (926–941, C304–C305); listagem da R43 §6 — C301 decidido (C306), item 873 estreitado, 4 das 18 perguntas do §0(f) estreitadas (942–986, C306–C308); olhos — GetPreviewState 64 B resolvida, stub 36 corrigido, `0xd7770` = CreatePreview (987–1001, C309–C314); checklist 61 entradas novas [ ] + 4 por referência (md5 `718cf9cb…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); #2, #3 e #4 estreitados.
- **Rodada 45:** L7 + L8 (saída e o que fica para o modelo) + listagem da R44 §6 (61 perguntas abertas do §0(f) + resto: censo RTTI do .node, handlers GetObject, consumidor da flag nó+0x10, pump genérico por quadro, interiores de `0x19f290`/`0x160d20`/`0x154f60`/`0x39f20`/`0x64cc0`, erro exacto do motor NVI2, tabela OTA `0x111240`, parâmetros `0x166ce0`, runner NvCV `0x134470`) — **COMPLETA (2026-12-07):** L7 — a saída sai do grafo por um funil `0x3cb80` que não toca no quadro, ponte SHM de 3 slots e seqlock até à câmera virtual DirectShow (itens 1002–1022); L8 — o host fala 13 verbos NvAR e zero leituras, 9 parâmetros no setup (6 fatais, 3 log-and-continue), 3 buffers de saída registados e nunca lidos (1023–1040, C316–C319); listagem da R44 §6 — 25 perguntas resolvidas + 20 estreitadas, enumeração MediaFoundation (C328), censo RTTI do .node reproduzido exactamente, contrato exit-code do utilitário OTA, NVI2.dll no payload (1041–1088, C320–C328); olhos — preview de media morreu no Core, "offset do olhar" é do Vignette, interior do efeito continua DESCONHECIDO após 5 ângulos (1089–1100); checklist 70 entradas novas [ ] + 6 por referência (md5 `1d68a3d7…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); #2, #3, #4 e #8 estreitados; #6 estreitado na fronteira.
- **Rodada 46:** as 16 perguntas abertas do §0(f) — (6), (7), (8), (12), (17), (18), (24), (25), (28), (31), (38), (45), (48), (72), (80), (83) — + estreitados por fechar ((63), (67), (68), (73), (75), (77), (78), (79), (89), (92), (102), (103), (107)) + interior do efeito (1100) + kernels NvCV + escritor do ring buffer + ramo VFX da tabela OTA + terceiro sítio Load (setup do FaceTrack) — **COMPLETA (2026-12-07):** toggle mapeado dos dois lados (`.node` `0x51ca0` → chave 8 tipo 1 → `SetUint32(8, enabled)`; Core `0x60650` força lookaway a 1; `SetObject` caso 8 nunca enviado — R40-AU refutada) (itens 1119–1120, 1128); 15 kernels NvCV classificados — 0 cópias, 2 conversões, 2 alfas, 2 blends, 9 composições (1130–1133); grafo com duas filas, atraso de 1 quadro no PIP estrutural, ordem dos nós por quadro (1147–1163); escritor do ring buffer `0xd7900`, anel de 1 slot (1134–1140); chave 65 existe, negativo da R45 refutado (1164); ramo VFX só desmonta (1167); handler 0x55 = efeitos não suportados (1168); `nvARPose.dll` NÃO está no payload (3 vias); interior do efeito continua DESCONHECIDO; checklist 74 entradas novas [ ] + 3 por referência (md5 `26c84e68…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); 11 perguntas do §0(f) resolvidas + 9 estreitadas; 5 ficam abertas.
- **Rodada 47:** as 5 perguntas abertas do §0(f) — (6), (8), (17), (31), (48) — + KE-1a + residuais da R46 por frente (ver relatório R46 §6) + OLHOS — **COMPLETA (2026-12-07):** KE-1a resolvido como negativo (nenhum dos 4 kernels só-registados tem chamador — itens 1169–1170, C353–C354); (63) extracção exacta do media-type e (12) ambiguidade de `+0x1c8` decidida (1171–1173, C355–C359); cópia de `+8` é um dword (1174–1177, C360); escritor de `nó+0x18` é o Setup de cada efeito (1180–1182, C361–C363); qualidade/mutexes/2.º contentor/descritor/constante 5.0 — 5 alvos, 5 resolvidos (1183–1187, C364–C365); olhos — IDs do tracker são PIDs, lado Core de (107) resolvido, (83) e D-L8-1 resolvidas (1188–1195, C366–C368); grafo — escritor de `handle+0x1a8` é o worker `0x1286a0`, chave `+0x1c` é a posição sequencial, OL-3 resolvido a 90% (1196–1207, C369–C370); OTA — (92) HRESULT `0xe0e00000` (85–90%), `0xffffe2a6` estabelecido, nome de `0xffffe2b1` DESCONHECIDO (1208–1215, C371–C377); perguntas — (8)/60 é `('WarmLaunch', warmBootUpTimeInMS, 'ms')`, (8)/74 e (8)/81 DESCONHECIDO, (17) bloqueada por ferramenta com inventário completo (1216–1219, C378–C379); ring — `0x159a0` é CopyFromSharedSurface, polaridade de `local_176`, escritores de `+0x1d0`/`+0x2d0`/`+0x10`/`+0x14`, SHM são ficheiros em %LOCALAPPDATA% (1220–1224, C380–C388); checklist 31 entradas novas [ ] + 1 por referência (md5 `63b14f7d…`). 8 DESCONHECIDOS inalterados (3 resolvidos, 5 parciais, 0 desconhecidos); 7 perguntas do §0(f) resolvidas + 2 estreitadas de abertas; 3 ficam abertas ((6), (31), (48) — todas A16).
- **Rodada 48 em diante:** o que sobrar das perguntas acima, sem
  sair do foco, até fechar cada uma com evidência ou veredicto
  DESCONHECIDO com o que resolveria.

Cada rodada: escopo fechado (regra A4 corrigida), relatório no
padrão, mestres nas duas cópias, índice atualizado, aviso ao Silvio
no fim (A2). Nada fora deste roteiro entra nas rodadas até ele
fechar — achados fora do foco vão para a listagem da próxima fase.
