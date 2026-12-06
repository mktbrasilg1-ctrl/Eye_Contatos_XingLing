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
  completa do EnableLookAway e onde o valor morre.
- **L7 — Para onde vai a saída?** Do efeito até a câmera virtual
  (OBS): o caminho do quadro final e o que cada etapa faz com ele.
- **L8 — O que o programador deixou para o modelo decidir?** Separar
  o que é código (nosso alcance) do que é peso do modelo (fora do
  instalador) — e o que isso significa para a nossa versão.

## Plano das rodadas (foco total)

- **Rodada 41:** F1 + F2 + F3 (pesos no instalador, OTA, offline).
- **Rodada 42:** F4 + F5 (instalador vs instalado, conclusão offline).
- **Rodada 43:** L1 + L2 + L3 (a cadeia dos olhos e os números).
- **Rodada 44:** L4 + L5 + L6 (fps, ligador, lookaway).
- **Rodada 45:** L7 + L8 (saída e o que fica para o modelo).
- **Rodada 46 em diante:** o que sobrar das perguntas acima, sem
  sair do foco, até fechar cada uma com evidência ou veredicto
  DESCONHECIDO com o que resolveria.

Cada rodada: escopo fechado (regra A4 corrigida), relatório no
padrão, mestres nas duas cópias, índice atualizado, aviso ao Silvio
no fim (A2). Nada fora deste roteiro entra nas rodadas até ele
fechar — achados fora do foco vão para a listagem da próxima fase.
