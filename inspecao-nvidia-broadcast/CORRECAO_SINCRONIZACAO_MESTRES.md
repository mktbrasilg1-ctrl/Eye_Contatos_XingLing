# Correção — Sincronização dos mestres (Rodada 33, housekeeping)

**Data:** 2026-12-04
**Status:** CORRIGIDO e verificado — não é uma rodada de inspeção, é a correção de uma inconsistência encontrada pelo roteiro do que falta.

## 1. O que estava errado

Os 3 mestres existem em duas cópias no repositório — `inspecao-broadcast/` e
`projeto-contato-visual/` — e as cópias divergiram. As cópias de
`inspecao-broadcast/` estavam paradas na Rodada 31, e as de
`projeto-contato-visual/` já estavam na Rodada 32:

| Arquivo | inspecao-broadcast/ (antes) | projeto-contato-visual/ (antes) |
|---|---|---|
| `PLANO_MESTRE.md` | 2.880 linhas, até §7.33 | 2.936 linhas, até §7.34 |
| `BROADCAST_ANALISE.md` | 7.588 linhas, até §10.50 | 7.673 linhas, até §10.51 |
| `MAPEAMENTO_COMPLETO.md` | 3.896 linhas, até §4.33 | 3.974 linhas, até §4.34 |
| `PIPELINE_BROADCAST.md` | 562 linhas | 562 linhas, idêntico |

## 2. Causa — verificada no git

A divergência começou na Rodada 31 e se repetiu na 32. Os commits que
atualizaram os mestres mexeram SÓ nas cópias de `projeto-contato-visual/`:

- `fc7bd51` (Rodada 31): atualizou os 3 mestres só em `projeto-contato-visual/`.
- `ba13f3e` (Rodada 31, corrigir contagem 928 → 931): só em `projeto-contato-visual/`.
- `f10b2e0` (Rodada 32): atualizou os 3 mestres só em `projeto-contato-visual/`.

A cópia de `inspecao-broadcast/PLANO_MESTRE.md` foi atualizada pela última vez
no commit `265414b` (primeira versão da 31). Ou seja: a regra absoluta de
subir para o GitHub "nas duas pastas" foi cumprida para os relatórios de
rodada, mas NÃO para os mestres — os mestres só foram para uma pasta.

Diferenças que estavam perdidas na cópia da inspeção (tudo já existia na cópia
do projeto): itens 76–81 do §7.3, §7.34, §10.51, §4.34, itens 99–104 do
mapeamento, a correção da contagem do relatório da 31 (890 → 931 linhas) e a
consolidação do relatório da 31 (sem duas §§3.1). Nada de conteúdo único
existia na cópia antiga da inspeção — as linhas que só existiam lá eram as
versões antigas, já substituídas, dos mesmos trechos (ver `git diff` antes da
correção; o histórico antigo continua no git, commit `265414b`).

## 3. O que foi feito

Copiadas as versões mais novas (de `projeto-contato-visual/`, Rodada 32) por
cima das cópias antigas de `inspecao-broadcast/`, nos 3 arquivos. Nenhum
conteúdo novo foi inventado, nada foi apagado do histórico (o git guarda a
versão antiga).

Verificação após a cópia (md5sum idêntico nas duas pastas):

- `PLANO_MESTRE.md`: `e9e5a0047841c88915f44a5f0af45b98`, 2.936 linhas
- `BROADCAST_ANALISE.md`: `196fc63b13312aa4ce2c64115fa8f107`, 7.673 linhas
- `MAPEAMENTO_COMPLETO.md`: `8e14f70f9a40cd22e22b28d9bfa724cb`, 3.974 linhas
- `PIPELINE_BROADCAST.md`: `2cbfb9d2c287c901fa20d53a959076f3`, 562 linhas (já era idêntico)

## 4. Regra daqui para frente (para não voltar a divergir)

- Os mestres são UM documento em DUAS cópias. Toda rodada que mexer num
  mestre atualiza as DUAS cópias com o mesmo conteúdo.
- Antes de subir para o GitHub, conferir com `md5sum` que as 4 duplas são
  idênticas (`PLANO_MESTRE.md`, `BROADCAST_ANALISE.md`,
  `MAPEAMENTO_COMPLETO.md`, `PIPELINE_BROADCAST.md`).
- Se uma cópia tiver conteúdo que a outra não tem, NÃO copiar por cima sem
  verificar: primeiro fazer o `diff` e confirmar que o que só existe na cópia
  velha é versão antiga de um trecho já revisado (como foi aqui), e registrar
  isso neste arquivo.
- A Rodada 34 deve dobrar esta correção para dentro dos mestres (nova seção
  de housekeeping) quando for atualizá-los com os achados da 33.
