# testes/ — TESTES DO PROGRAMA

Todos os scripts de teste, os resultados (JSON) e os relatórios
de cada versão do programa (v0.5–v1.2). Nada de script solto na
raiz do repositório.

## Como funciona o teste

O harness (`testar_teste02.py`) roda o programa nos **7 vídeos de
teste** (Pexels, 960×540, até 20 s cada) nos três modos (warp,
geométrico, overlay) e mede, por vídeo: detecção %, corrigindo %,
diferença no olho, ms/quadro. Os vídeos são sempre os mesmos —
é assim que uma versão prova que não piorou a anterior.

| Vídeo | Cena |
|---|---|
| v01 | videoconferência |
| v02 | olhando a tela |
| v03 | fone, olhando a tela |
| v04 | telefone, olhando a tela |
| v05 | óculos, olhando a tela |
| v06 | óculos, luz fraca |
| v07 | de lado, óculos |

**Os 7 vídeos NÃO estão neste repositório** (7,8 MB, licença
Pexels). Eles ficam no servidor. Para rodar o harness, apontar
os vídeos com `--videos <pasta>` — o caminho padrão é o da pasta
de trabalho original. Sem os vídeos, os scripts de unidade
(`testar_v*_testes.py`) rodam sozinhos.

## Arquivos

- **`testar_teste02.py`** — o harness principal (roda as 7
  versões de teste: `testar_teste02_v05.py` … `testar_v10.py`
  são as variantes por versão; `testar_v11.py`/`testar_v12.py`
  são os experimentos da v1.1/v1.2).
- **`testar_janela.py`, `testar_janela_unica.py`** — testes da
  janela de controle (duas janelas e janela única).
- **`testar_v08_testes.py` … `testar_v12_testes.py`** — testes de
  unidade de cada versão (v1.0: 35/35; v1.1: 33/33; v1.2: 26/26).
- **`resultados_*.json`** — os números de cada versão e de cada
  experimento (inclui `resultados_teste09_venv-pinado.json`, a
  prova de equivalência de ambiente).
- **`RELATORIO_TESTE02.md`, `RELATORIO_TESTE06.md` …
  `RELATORIO_TESTE13.md`** — o relatório de cada versão: o que
  foi feito, o que foi medido, o que piorou (nada), o que foi
  rejeitado (com motivo). O `RELATORIO_TESTE13.md` é o último da
  linha Python (16 `resultados_v13*.json` + `testar_v13_buracos.py`,
  os buracos da v1.3 que a Fase 3 do Rust fechou).
- **`versoes-anteriores/`** — o código das versões v0.5–v1.1,
  congelado, só para consulta (ver o README de lá).
- **`experimentos-v12/`** — os dumps do experimento full-range
  da v1.2 (ver o README de lá).

## Caminhos (árvore organizada)

Os scripts usam `RAIZ = <pasta testes> / ..` e leem o programa
em `RAIZ / "programa"` e os JSONs na própria pasta `testes/`.
Eles foram corrigidos na reorganização (2026-12-05) para a
árvore nova — rodar a partir daqui, não da pasta antiga.
