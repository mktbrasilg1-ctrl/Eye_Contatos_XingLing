# MANIFESTO DE UPLOAD — mktbrasilg1-ctrl/Eye_Contatos_XingLing (árvore Rust)

**Repositório:** https://github.com/mktbrasilg1-ctrl/Eye_Contatos_XingLing
(branch `main`)
**Data da organização:** 2026-12-06
**Versão do programa:** Contato Visual em Rust (Fase 3 completa)

Esta é a árvore **Rust**. A árvore anterior (2026-12-05,
180 arquivos, 18.866.186 B, Python v1.2 como base) já está no
GitHub. Nesta árvore a base passa a ser o **Rust**
(`programa-rust/`); o Python v1.2 fica congelado como referência
(`programa/`); o C# fica parado (`csharp-parado/`). Ver o
`README.md` da raiz.

**NADA sobe ao GitHub nesta ronda — só preparação.** A árvore
está em `~/workspace/upload-organizado-rust/`, construída POR
CÓPIA (nunca `mv`): os originais não foram movidos, apagados
nem sobrescritos, e a árvore antiga (`upload-organizado/`) não
foi tocada.

## Atualização pós-fixes V3 (2026-12-06 ~10:00, -03)

A ronda de fixes V3 (rótulo A46, texto da câmara virtual,
flag `--gravar` + medição 1920) mudou 5 ficheiros depois da
árvore montada. A árvore foi atualizada por cópia, md5
conferidos contra o original em
`~/workspace/prototipo-teste/teste-03/contato-visual/`:

- `programa-rust/src/ui.rs` — `c702c770ded4b4fc410b41f7828bbf93`
- `programa-rust/src/camera_virtual.rs` — `116bdbd2917498936d874a6608c72b41`
- `programa-rust/src/cli.rs` — `8faeb01d94f9944b25e2549277b87512`
- `programa-rust/src/main.rs` — `7557bfb6fba66ad93a989d0addecfcee`
- `programa-rust/tests/unidades.rs` — `1c9a32d251cb3cbdae8aeda013346b95`
- `programa-rust/RELATORIO_FIXES_V3.md` (novo) — `c289f5e23e9fb2f1d24965c8fa609744`

Totais atualizados: 286 ficheiros / 25.469.801 B; snapshot 1
passou a 1.715.757 B (continua ≤ ~4,8 MB). Ressalva honesta:
as 4 evidências JSON em `programa-rust/evidencias/` continuam
referentes ao binário anterior (`a213c4e3…`, 36.239.008 B); o
binário novo (`165ca612…`, 36.239.096 B) está documentado no
`RELATORIO_FIXES_V3.md` — nada foi reescrito nas evidências.

## Total

| | Arquivos | Tamanho |
|---|---|---|
| **Total a subir** | **286** | **25.469.801 B (~24,3 MB)** |
| programa-rust/ | 58 | 1.282.603 B |
| programa/ | 13 | 243.000 B |
| csharp-parado/ | 24 | 4.420.646 B |
| docs/ | 16 | 316.672 B |
| inspecao-aicontact/ | 30 | 4.670.296 B |
| inspecao-nvidia-broadcast/ | 20 | 1.966.796 B |
| testes/ | 111 | 12.453.306 B |
| teste-ao-vivo/ | 4 | 27.873 B |
| camera-virtual/ | 8 | 58.098 B |
| raiz (README.md + este manifesto) | 2 | 29.358 B |

**Tudo UTF-8, nenhum binário** — exceto os 3 `.tflite` do
esqueleto Unity em `csharp-parado/` (ver abaixo). Verificado por
leitura de todos os arquivos (nenhum byte NUL fora dos
`.tflite`, nenhum arquivo fora do UTF-8).

Totais medidos por pasta com `find` + `du` em 2026-12-06. A
estimativa do inventário (`PARIDADE_V3_INVENTARIO_DOCS.md` §6.1)
dizia ~275 ficheiros / ~25,4 MB: o total em bytes confere; a
contagem real é 285 porque o inventário contou `programa-rust/`
com 46 ficheiros e são 56 (13 src + 10 tests + 15 na raiz +
8 scripts + 6 PARIDADE_V3/AUDITORIA + 4 evidências) + este
manifesto e os 2 READMEs novos de pasta.

## Os 3 arquivos grandes (sozinhos)

| Arquivo | Tamanho | Observação |
|---|---|---|
| `testes/experimentos-v12/litert_lb.json` | 4.754.320 B (~4,5 MB) | Dump do experimento full-range v1.2. Já subiu arquivo de 4,53 MB antes; este é 0,2 MB maior — se o snapshot falhar com 413, é o primeiro candidato a ficar de fora (é só um dump; as conclusões estão em `testes/RELATORIO_TESTE12.md`). |
| `testes/experimentos-v12/litert_full.json` | 4.749.388 B (~4,5 MB) | Idem ao anterior. |
| `inspecao-aicontact/evidencias/rodadaA2/Assembly-CSharp.il` | 4.439.061 B (~4,2 MB) | O código do AICONTACT em IL (90.506 linhas). Abaixo dos 4,53 MB que já subiram bem. |

## Plano de upload (8 snapshots)

O `push_files` aceita no máximo 16 MiB e 2000 arquivos por
snapshot, só texto UTF-8. Um snapshot único de 11,74 MB já
falhou com HTTP 413 — por isso, dividir assim (cada um ≤ ~4,8 MB):

| # | Conteúdo | Tamanho medido |
|---|---|---|
| 1 | Raiz (`README.md` + este manifesto) + `programa-rust/` + `docs/` + `camera-virtual/` + `teste-ao-vivo/` | 1.715.757 B (~1,64 MB) |
| 2 | `inspecao-nvidia-broadcast/` + `inspecao-aicontact/` sem o `.il` | 2.198.031 B (~2,10 MB) |
| 3 | `Assembly-CSharp.il` (sozinho) | 4.439.061 B (~4,23 MB) |
| 4 | `programa/` + `csharp-parado/` sem os `.tflite` | 550.934 B (~0,53 MB) |
| 5 | `ContatoVisual/` `.tflite` (3 ficheiros, sozinhos) | 4.112.712 B (~3,92 MB) |
| 6 | `testes/` sem `experimentos-v12/` | 2.937.667 B (~2,80 MB) |
| 7 | `litert_lb.json` (sozinho) | 4.754.320 B (~4,53 MB) |
| 8 | `litert_full.json` + `task_dump.json` + `README.md` | 4.761.319 B (~4,54 MB) |

## md5 conferidos (amostragem)

| Arquivo | md5 |
|---|---|
| `docs/LISTA_PRIORIDADES.md` | `20feb65488c63df74a267d8febe44115` |
| `docs/CHECKLIST_NOSSO.md` | `9b6528c85a4049bd2cd3e34a81d265b7` |
| `docs/ROTEIRO_CONSTRUCAO.md` | `6e1d9050bac216c0935d256a6332619a` |
| `programa-rust/Cargo.toml` | `cc734d4da213f7aaa4a4a37301f12ede` |
| `programa-rust/RELATORIO_BATERIA_FIX.md` | `94506b2c9f87ca8337956a6bc5e3e34e` |
| `programa-rust/RELATORIO_DETECCAO_FIX.md` | `f452d69fbe2bfe9890d55949f959011e` |
| `programa-rust/RELATORIO_OVERLAY_PERFIL_V06.md` | `3291f6deb04ab37a88e7cd6844204716` |
| `programa-rust/RELATORIO_CONSOLIDACAO_FASE3.md` | `5cef258f5d220baf3e5fa3f31b29019e` |
| `programa-rust/AUDITORIA_PARIDADE_V3_RUST.md` | `83c410b8f7cd75801b576797df9efb73` (363 linhas — versão emendada 2026-12-06 ~05:47, com o spot-check do coordenador executado; o briefing trazia a versão anterior, 357 linhas, md5 `23e5aa1e…`) |
| `programa-rust/PARIDADE_V3_INVENTARIO_DOCS.md` | igual à fonte (36.502 B) |
| `inspecao-aicontact/INSPECAO_AICONTACT_RODADA_A1.md` | `05b8856cb6ed08a987f02a3809158034` |
| `inspecao-aicontact/INSPECAO_AICONTACT_RODADA_A2.md` | `9270294086255c4ba107a36e9a153d78` |
| `inspecao-aicontact/INSPECAO_AICONTACT_RODADA_A3.md` | `19eeb19cb8746b1b1c5087ec3369636b` |
| `inspecao-aicontact/INSPECAO_AICONTACT_RODADA_A4.md` | `3dc6452c606d60762117dc754d65025f` |
| `inspecao-aicontact/INSPECAO_AICONTACT_RODADA_A5.md` | `bfe8d348fee083fd045e3ec553874eab` |
| `inspecao-aicontact/evidencias/rodadaA2/Assembly-CSharp.il` | `f79ad6220f2f81988c9e59ad913a4577` |
| `inspecao-nvidia-broadcast/INDICE_ITENS_RESOLVIDOS.md` | `26916d75b5eac96a4cb58b8500e15293` (177.219 B — o mestre; a cópia divergente de 32.020 B NÃO vai) |

Os 4 relatórios `[EXECUÇÃO]` e os 4 JSONs de
`programa-rust/evidencias/` referem-se ao binário
`target/release/contato_visual`, md5
`a213c4e3274c8bccb0afd48dc6b19b49` (36.239.008 B) — o binário
em si **não** vai ao GitHub.

## O que ficou de fora (e por quê)

| Item | Motivo |
|---|---|
| `programa-rust/target/` (~1,83 GiB) | Artefactos de compilação; regenera-se com `cargo build --release`. Inclui o binário atual (36.239.008 B) — **nenhum binário vai ao GitHub**. |
| `programa-rust/snapshot_fase3/contato_visual` (36.185.784 B) | Binário antigo da Fase 3 (anterior ao fix); é binário. |
| `programa-rust/medicao_*/` (logs brutos: `medicao_bateria_fix`, `medicao_bateria_fix_antes`, `medicao_fase3`, `medicao_fase3_c1`, `medicao_fix_deteccao`, `medicao_resize_fix`, `medicao_spotcheck_v3`) | Logs brutos de execução; a evidência vai nos 4 relatórios `[EXECUÇÃO]` + nos 4 JSONs de `programa-rust/evidencias/` + na auditoria (§7.1, spot-check). |
| `programa-rust/*.log` na raiz (22 ficheiros, 262.871 B) | Logs soltos de build/comparação; transitórios, já consolidados nos relatórios. |
| `programa-rust/config.json` (1.737 B) | Config de execução: contém **caminho absoluto local**; os defaults vivem em `src/config.rs`. |
| `programa-rust/__pycache__/`, `tmp_build/` | Bytecode gerado e artefacto temporário de sessão. |
| `programa/modelos/` (`face_landmarker.task`, `warp.onnx`) | Pesos — regra A9: nada de pesos no GitHub. Baixar pelos links da `programa/INSTALACAO.md` §5. |
| `quadros*/` (~800 MB de PNGs antes/depois) | Volume. Os números estão nos JSONs e relatórios em `testes/`. |
| Vídeos de teste (7 vídeos Pexels, 8.108.461 B) | Não precisam estar no repo; o teste de verdade é com a webcam (E8). Além disso, o upload por `push_files` só aceita texto UTF-8 — os `.mp4` nem são subíveis por esse caminho. Origem: `repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos/` (v01 1.072.096, v02 1.005.421, v03 1.416.353, v04 1.008.874, v05 1.089.647, v06 1.010.793, v07 1.505.277 B). |
| `csharp-parado/poc/resultados/*.bin` (14 ficheiros, 18.619.056 B) | Landmarks regeneráveis (vídeos + código do PoC). |
| `csharp-parado/poc/target/`, `poc/.venv-python/`, `poc/tmp/` | Artefactos de compilação, venv e extração de wheel do PoC. |
| `csharp-parado/instalacao/` (12,2 GiB) | Unity Editor + pacotes + instaladores da tentativa C#. Só os relatórios vão. |
| `csharp-parado/CAMERA_VIRTUAL_LICENCA.md` (20.468 B) | Tema fechado por ordem do Silvio — não entra. |
| `inspecao-aicontact/evidencias/rodadaA2/Mediapipe.Runtime.il` (20.040.039 B, ~20 MB) | Sozinho, maior que o limite de transporte (~4,5 MB já subiu bem; acima de ~10 MB não se tenta). As conclusões estão nos relatórios A2. Fica no servidor (`~/workspace/icontact/rodadaA2/`). |
| `.venv/`, `__pycache__/`, `*.log`, `config.json`, `*.deb` | Ambiente instalado e arquivos do PC de quem usa. |
| `.venv-v12-exp/` (314 MB), `.scratch-v12/debs/` | Ambiente e pacotes do experimento full-range da v1.2. Os dumps JSON do experimento vão em `testes/experimentos-v12/`. |
| Qualquer `.exe` | Nunca. |
| Instalador do Broadcast (198 MB) e zip do AICONTACT (117 MB / 270 MB extraído) | Só os relatórios da inspeção entram. |
| Rodadas 2–32 do Broadcast (33 ficheiros, 1.463.006 B) | Ficam no repositório original (`tonnyrox/Nvidia_Broadcast_XingLing`). Aqui só as rodadas 33–40 + mestres. |
| `teste-01` (v0.4, base Broadcast, congelado) | Fica no servidor (`~/workspace/prototipo-teste/teste-01/`). |
| `print_v11.png` / `print_v11_unica.png` | PNGs (binário). O conteúdo está descrito nos relatórios. |

## O que mudou em relação à árvore anterior (Python v1.2)

| Antes | Agora |
|---|---|
| `programa/` era **o programa** (v1.2) | `programa/` é **referência congelada**; o programa é `programa-rust/` (novo) |
| — (não tinha) | `programa-rust/` (novo — src, tests, Cargo, relatórios Fase 1–3 e fixes, 6 docs PARIDADE_V3/AUDITORIA, evidências) |
| — (não tinha) | `csharp-parado/` (novo — C# parado, só referência) |
| `docs/` (10 ficheiros, 132.965 B) | `docs/` (16 ficheiros, 315.927 B — LISTA/CHECKLIST/ROTEIRO nas versões atuais + 6 docs novos) |
| `testes/` (93 ficheiros, 11.744.493 B) | `testes/` (111 ficheiros, 12.453.145 B — + `RELATORIO_TESTE13.md`, 16 `resultados_v13*.json`, `testar_v13_buracos.py`) |
| `inspecao-aicontact/`, `inspecao-nvidia-broadcast/`, `teste-ao-vivo/`, `camera-virtual/` | Iguais |
| `README.md` da raiz (Python v1.2) | `README.md` novo (Rust como base) |

## Caminhos corrigidos na reorganização anterior (mantidos)

- Scripts de teste (`testes/testar_*.py`): `AQUI / "programa"` →
  `RAIZ / "programa"` (`RAIZ = <pasta testes>/..`); resultados
  agora na própria pasta `testes/`.
- `teste-ao-vivo/medir_e7.py`: `TESTE02` → `RAIZ`.
- `programa/contato_visual.py` e `janela_controle.py`: 8
  referências em comentários (`../indicadores/RELATORIO_*.md` →
  `../testes/…`; `../indicadores/LAYOUT_AICONTACT.md` →
  `../docs/…`; `../indicadores/PESQUISA_CAMERA_VIRTUAL.md` →
  `../camera-virtual/…`). Só comentários — o comportamento não
  mudou.
- `testes/versoes-anteriores/*.py`: **congelados, sem correção**
  (os caminhos internos apontam para a pasta antiga — ver o
  README de lá).

## Verificação final (2026-12-06)

- Contagem por pasta com `find` + soma de bytes com `du`:
  285 ficheiros, 25.457.923 B (ver tabela acima).
- md5 conferido por amostragem (tabela acima): LISTA,
  CHECKLIST, ROTEIRO, Cargo.toml, os 4 relatórios `[EXECUÇÃO]`,
  AUDITORIA (versão emendada, 363 linhas), rondas A1–A5,
  Assembly-CSharp.il, `INDICE_ITENS_RESOLVIDOS.md` (mestre).
- Nenhum binário/peso/vídeo/zip entrou: `find` por
  `.exe/.bin/.mp4/.zip/.png/.pyc/.log/.deb` devolve **0
  ficheiros**. Os únicos `.tflite` são os 3 do esqueleto Unity
  em `csharp-parado/ContatoVisual/` (os modelos MediaPipe do
  AICONTACT, 3.975.097 B no total — fazem parte do esqueleto,
  como no inventário §3.2).
- Fontes intactas: as cópias têm o mesmo md5 das fontes no
  momento da cópia (ver tabela); a única fonte que mudou depois
  foi `AUDITORIA_PARIDADE_V3_RUST.md` (emendada pelo coordenador
  às ~05:47, 357 → 363 linhas) — a staging foi recopiada e traz
  a versão nova, md5 `83c410b8…`.
- `__pycache__`, `*.log` e `config.json` não entraram na staging
  — a árvore está limpa.
- Nenhum caminho errado restante nos arquivos vivos
  (`INSTALACAO.md`, `ROTEIRO_E7.md`, `.bat`, scripts de teste,
  `camera-virtual/`). Os documentos históricos ainda citam os
  caminhos antigos — é o registro da época, com a nota de mapa
  no topo.
