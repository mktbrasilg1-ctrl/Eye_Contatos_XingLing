# NVIDIA — Inspeção do NVIDIA Broadcast

Pasta com a inspeção COMPLETA e atual do NVIDIA Broadcast, como está em
2026-12-08 (Rodada 59 concluída). Conteúdo desta pasta é o que está
atualizado — a pasta antiga `inspecao-nvidia-broadcast/` é o snapshot de
2026-12-06 e fica como história, sem mexer.

## O que tem aqui

- **Relatórios das rondas R33–R59** (`INSPECAO_BROADCAST_RODADA33.md` …
  `INSPECAO_BROADCAST_RODADA59.md`): cada ronda com o que foi resolvido,
  correções, checklist e listagem da ronda seguinte.
- **Mestres**: `PLANO_MESTRE.md`, `BROADCAST_ANALISE.md`,
  `MAPEAMENTO_COMPLETO.md`, `PIPELINE_BROADCAST.md`,
  `ROTEIRO_FOCO_OFFLINE_LOGICA.md`, `REGRAS.md`, `ROTEIRO_FALTA.md`.
- **Índice**: `INDICE_ITENS_RESOLVIDOS.md` — 1882 itens (1591 por inteiro +
  291 parciais), correções C1–C769, 8 desconhecidos (3 resolvidos, 5
  parciais, 0 desconhecidos).
- **Checklist**: `CHECKLIST_NOSSO.md` — o que cada achado vira no nosso
  programa (traduções para CPU, <33 ms/frame).

## Método

Inspeção estrutural apenas, sem instalar nem rodar o Broadcast: download só
de fonte oficial, análise do instalador e dos binários. Nenhum modelo
proprietário copiado ou reconstruído, nenhuma licença ou verificação de GPU
burlada, nenhum executável, peso ou instalador nesta pasta. Só texto.

## Estado

Rodadas 41–59 completas; a inspeção continua em rondas infinitas até
descobrir tudo o que for descobrível. O foco é o recorte/região dos olhos e
como o efeito de olhar para a câmera é feito — para o nosso programa
redesenhar os olhos com o processador, sem placa RTX.
