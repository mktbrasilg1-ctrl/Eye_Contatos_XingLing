# inspecao-nvidia-broadcast/ — INSPEÇÃO DO NVIDIA BROADCAST v2.3.0

**Isto NÃO é o programa.** Isto é a inspeção (engenharia reversa
estrutural) do **NVIDIA Broadcast v2.3.0** — o outro programa de
referência. Ele informou o nosso no começo (o `teste-01`, base
Broadcast, v0.4), mas **o trabalho com ele está PAUSADO desde
2026-12-05 ~03:00, por ordem do Silvio**: o foco passou para o
AICONTACT, que funciona sem placa de vídeo. Os resultados do
Broadcast estão guardados aqui, separados, para não se misturar
com o programa.

## O que está aqui

| Arquivo | O que é |
|---|---|
| `INDICE_ITENS_RESOLVIDOS.md` | Índice consolidado de todos os itens resolvidos. |
| `INSPECAO_BROADCAST_RODADA33.md` … `INSPECAO_BROADCAST_RODADA40.md` | Rodadas 33 a 40 da inspeção (itens 59–690). |
| `PLANO_MESTRE.md` | O plano mestre da inspeção. |
| `BROADCAST_ANALISE.md` | A análise do Broadcast. |
| `MAPEAMENTO_COMPLETO.md` | O mapeamento completo. |
| `PIPELINE_BROADCAST.md` | O pipeline do Broadcast. |
| `REGRAS.md` | As regras absolutas do projeto (A1–A16, C1–C7). |
| `ROTEIRO_FOCO_OFFLINE_LOGICA.md` | O roteiro focado (F1–F5 offline vs OTA, L1–L8 lógica do programador) — a Rodada 41 começaria por ele, se o Broadcast voltar. |
| `INVENTARIO_BONUS.md` | Inventário bônus: 283 entradas do instalador (265 arquivos + 18 pastas). |
| `OLHOS_GAZEWARP_RODADA33.md` | O mapeamento do Eye Contact / gaze warp (rodada 33). |
| `ROTEIRO_FALTA.md` | O roteiro do que falta. |
| `CORRECAO_SINCRONIZACAO_MESTRES.md` | Correção de sincronização dos mestres. |

## Resultado

**8 desconhecidos originais: 3 resolvidos, 5 parciais, 0 sem
resposta.** Os 5 parciais vivem dentro do modelo OTA (que não
está no instalador e não é baixado sem decisão do Tony). O
instalador **não traz nenhum modelo** — os pesos chegam por OTA.
As rodadas 33–40 resolveram os itens 59–690, com as correções
C4–C277.

## Regras da inspeção (valem para tudo aqui)

- Inspeção **sem instalar e sem rodar** — só análise estrutural
  (o servidor é Linux, sem GPU Nvidia).
- **Nada de copiar modelo proprietário, nada de quebrar licença
  ou proteção, nada de contornar a checagem de GPU, nada de
  baixar por OTA sem decisão do Tony, nada de subir `.exe` ou
  pesos.**
- Tudo que foi encontrado foi registrado com evidência; o que
  não foi achado ficou como DESCONHECIDO, com o que resolveria.

## O que ficou de fora (e por quê)

- **As rodadas 1–32** ficam no repositório original
  (`tonnyrox/Nvidia_Broadcast_XingLing`, pasta
  `inspecao-broadcast/`). Aqui só entram as rodadas 33–40, que
  são as que o trabalho atual produziu.
- **O instalador do Broadcast** (`NVIDIA_Broadcast_v2.3.0.71988672.exe`,
  198 MB) e os projetos do Ghidra — não entram no repositório.
  Só os relatórios.
- **O `teste-01`** (nosso programa v0.4, base Broadcast, congelado)
  não está aqui — fica no servidor, em
  `~/workspace/prototipo-teste/teste-01/`.
