# REGRAS — NVIDIA Broadcast / contato visual

Arquivo especializado SOMENTE para regras. Toda regra do projeto vive aqui,
com o seu nível. Os mestres (PLANO_MESTRE, BROADCAST_ANALISE,
MAPEAMENTO_COMPLETO, PIPELINE_BROADCAST) citam este arquivo e não repetem
as regras — uma só fonte da verdade.

**Os subagentes estão sujeitos às mesmas regras absolutas.** Cada rodada
recebe este arquivo no briefing, e o coordenador da rodada é responsável
por fazê-las cumprir em todas as frentes.

---

## NÍVEL 1 — ABSOLUTAS (nunca quebrar; só o operador muda)

- **A1 — Nunca perguntar se continua.** Continuar as rodadas
  automaticamente, rodada após rodada, **sem limite — rodadas
  infinitas até descobrir tudo** (o limite de 400 rodadas caiu).
  Terminou uma, começa outra, até o mapeamento estar completo.
  (Silvio, 2026-12-04 ~21:09 e ~23:31; 2026-12-07 ~04:44.)
- **A2 — Avisar o Silvio ao fim de CADA rodada, na hora.** Assim que a
  rodada termina, informar imediatamente o que foi resolvido e a contagem
  dos 8 DESCONHECIDOS. Nunca acumular duas ou mais rodadas num só aviso,
  nunca pular uma rodada. A rodada só está completa quando o Silvio foi
  avisado. O mesmo vale para o Tonny (regra do PLANO_MESTRE, 17:37).
  (Silvio, 2026-12-04 ~20:51.)
- **A3 — Máximo de agentes em TODAS as rodadas.** Usar o máximo de
  agentes paralelos em cada rodada e o máximo do poder de processamento
  da máquina. Nada pode ficar ocioso. Acelerar sempre que for possível:
  mais agentes, mais frentes em paralelo, pesquisar, consultar,
  verificar, sem tempo parado. (Silvio, ~23:41.)
- **A4 — Nenhum agente parado.** Se um agente ou subagente terminou uma
  coisa, ele é chamado na hora para outra situação. Terminou uma tarefa,
  começa outra: verificar, consultar, informar, mapear, corrigir. Tudo
  pode ser feito ao mesmo tempo. (Silvio, ~23:43.)
  **Correção (Silvio, 2026-12-05 ~02:05):** o redirecionamento vale
  DENTRO do escopo definido da rodada. A rodada fecha quando seus
  alvos terminam e nunca gera trabalho novo infinito — achados novos
  vão para a listagem da próxima rodada, não estendem a rodada atual.
  Cada rodada já nasce com escopo fechado (número fixo de frentes).
- **A5 — Foco somente na extração do NVIDIA Broadcast.** Nada de
  cartões, conexões ou testes de outras coisas. Outras exigências ficam
  para depois, na fase de finalização. (Silvio, ~20:09.)
- **A6 — Objetivo: só contato visual ao vivo, CPU.** PC do Tony
  (Xeon E5-2630 v3, 16 GB RAM, AMD RX 580 8 GB, Windows 10/11, sem RTX,
  sem NPU), meta <33 ms/frame, via OBS Virtual Camera. Outros efeitos
  são referência/bônus apenas. Sem gastar nada, sem sugerir compra de
  hardware, software pago ou qualquer coisa que precise de cartão.
- **A7 — Inspecionar SEM instalar nem rodar o instalador.** Somente
  análise estrutural: tamanho, hash, PE, DLLs, strings, nomes e
  tamanhos de arquivos, metadados de modelo.
- **A8 — Não copiar o modelo proprietário.** Não extrair, copiar,
  reutilizar ou reconstruir o modelo Maxine; não quebrar licença ou
  proteção; não burlar a verificação de GPU; não baixar nada por OTA
  sem decisão do Tonny; não copiar código, assets ou texto; não ler
  fonte GPL/LGPL/AGPL.
- **A9 — Nunca apagar nada.** Não subir ao GitHub sem ordem do operador
  (upload adiado para a fase final); nunca subir o .exe nem pesos.
- **A10 — Corrigir o errado, confirmar o certo.** Nenhum buraco no
  sistema sem entender o porquê. Descobrir a metodologia completa:
  o pensamento do programador, o que fez, como fez, onde fez, como
  está fazendo, as tecnologias. Questionar tudo e verificar tudo com
  os sistemas de decodificação (Ghidra, objdump, strings, Python).
  (Silvio, ~22:34.)
- **A11 — Tudo que for achado é registrado na hora.** Se ao pesquisar
  uma coisa aparecer outra em outro local, mesmo aleatória, identificar
  e salvar imediatamente, com referência cruzada. Nada encontrado fica
  sem registro. (Silvio, ~22:34.)
- **A12 — Informação no arquivo absoluto.** Colocar as informações nos
  mestres; a cada rodada, passar as informações ao Silvio, verificar
  e seguir adiante. (Silvio, ~22:35.)
- **A13 — Tudo na listagem, tudo com rodada.** Ajustar e arrumar os MDs
  já cadastrados; todas as pendências e buracos entram no índice e no
  roteiro; nada fica fora da listagem, nada fica sem rodada para
  resolver. (Silvio, ~22:36.)
- **A14 — "Checked, not guessed".** Toda descoberta cita evidência
  (arquivo, endereço, string, saída de ferramenta, descompilação).
  O que não foi achado é DESCONHECIDO, com o que resolveria.
  Pendência não bloqueia a rodada. Documentar tudo, em todas as
  rodadas, não deixar nada para trás.
- **A15 — Subagentes sob as absolutas.** As regras A1–A14 valem para
  o agente principal e para todos os subagentes e coordenadores,
  em todas as frentes e em todas as rodadas.
- **A16 — Teste real do Broadcast: desconsiderar.** Tudo que depende
  de teste real do Broadcast fica desconsiderado: não temos os
  equipamentos e a máquina não suporta (sem placa de vídeo). Testar o
  Broadcast é impossível aqui. Esses itens vão para o fim da fila
  como não executáveis neste ambiente (ex.: latência real, fps por
  câmara real) — continuam listados, mas não são alvos de rodada.
  A prioridade é o mapeamento completo do sistema. Depois, com o
  mapa pronto, criamos a nossa própria versão — e aí sim testamos
  a nossa versão. (Silvio, 2026-12-04 ~23:47.)

---

## NÍVEL 2 — COMUNS (maleáveis; adaptar quando justificado e registrar a mudança)

- **C1 — Formato dos relatórios de rodada.** Seguir o padrão das
  rodadas 33–40 (cabeçalho, §0–§8); adaptar se a rodada pedir.
- **C2 — Mestres sincronizados.** Os 4 mestres vivem nas duas pastas
  (`inspecao-broadcast/` e `projeto-contato-visual/`), idênticos,
  verificados por md5 antes de qualquer upload.
- **C3 — Numeração.** Itens e correções seguem o índice
  (após a Rodada 39: próximos 241 / C76).
- **C4 — Evidências.** Em `~/workspace/nvidia-broadcast/rodadaNN/`;
  projetos Ghidra por rodada; reutilizar, não reconstruir.
- **C5 — Ambiente.** Se java/7z sumirem (reset do rootfs), reinstalar
  via apt e registrar no `SETUP_GHIDRA.md`.
- **C6 — Ghidra.** Projeto fresco resolve dessincronização (regra
  `SETUP_GHIDRA.md` §8). O caso `0x9820` era erro de endereço, não
  dessincronização; a classe genuína de dessincronização
  (`0x16390`, `0x16610`, `0x20c50`, `0x20d00`, `0x20e70`) se resolve
  por desmontagem manual.
- **C7 — Total consolidado.** No topo do índice, atualizado a cada
  rodada (após a 39: 240 itens, C1–C75, G: 10 fechados / 6 parciais /
  4 abertos / 2 limites permanentes).

---

## Histórico das regras

- 2026-12-04 17:37 — A2 (Tonny): aviso ao fim de cada rodada (PLANO_MESTRE).
- 2026-12-04 ~20:09 — A5: foco somente na extração.
- 2026-12-04 ~20:34 — Loop de 100 rodadas (ampliado por A1 em 23:31).
- 2026-12-04 ~20:51 — A2 (Silvio): aviso imediato ao fim de cada rodada.
- 2026-12-04 ~21:09 — A1: nunca perguntar se continua.
- 2026-12-04 ~22:32 — C7: total consolidado no índice.
- 2026-12-04 ~22:34 — A10, A11: corrigir/confirmar; registrar achados casuais.
- 2026-12-04 ~22:35 — A12: informação no arquivo absoluto.
- 2026-12-04 ~22:36 — A13: tudo na listagem, tudo com rodada.
- 2026-12-04 ~23:31 — A1: loop ampliado para 400 rodadas.
- 2026-12-04 ~23:41 — A3: máximo de agentes e de máquina em todas as rodadas.
- 2026-12-04 ~23:43 — A4: nenhum agente parado.
- 2026-12-04 ~23:44 — Criação deste arquivo (REGRAS.md), com níveis
  e a regra A15 (subagentes sob as absolutas).
- 2026-12-04 ~23:47 — A16: teste real do Broadcast desconsiderado
  (sem equipamento, sem GPU); vai para o fim da fila; prioridade é o
  mapeamento completo; a nossa própria versão será testada depois.
- 2026-12-05 ~02:05 — Correção da A4: redirecionamento só dentro do
  escopo da rodada; rodada fecha no fim dos alvos, sem expansão
  infinita (a Rodada 40 passou de 2 horas criando frentes novas).
- 2026-12-07 ~04:44 — A1: limite de 400 rodadas removido; rodadas
  infinitas até descobrir tudo (Broadcast retomado; Rodada 41 = F1–F3).
