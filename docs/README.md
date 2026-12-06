# docs/ — DOCUMENTOS DO PROJETO

Os documentos que governam o programa: o que falta fazer, o que
já foi feito, como ele se compara aos dois programas inspecionados
e o roteiro de construção. Tudo em pt-BR.

| Arquivo | O que é |
|---|---|
| `LISTA_PRIORIDADES.md` | A lista de trabalho: itens `[x]` (feitos, com números), `[N]` (próxima versão, v1.3) e `[R]` (rejeitados, com motivo). É o documento que diz o que falta. |
| `CHECKLIST_NOSSO.md` | O checklist das duas frentes: o que falta no nosso para chegar ao mesmo resultado que o deles, item por item, com a origem de cada parâmetro. |
| `COMPARATIVO_NOSSO_VS_DELES.md` | Nosso programa lado a lado com AICONTACT e NVIDIA Broadcast. |
| `LAYOUT_AICONTACT.md` | O layout do AICONTACT mapeado (janela única, vídeo à esquerda, painel Settings à direita) — a base da nossa janela. |
| `ROTEIRO_CONSTRUCAO.md` | O roteiro das rodadas de construção (R-C1 a R-C10): criar → testar → verificar qualidade → próxima versão. |
| `PARAMETROS_VERIFICADOS.md` | Auditoria de 72 parâmetros: nosso valor contra o valor dele, com evidência (IL, level0, cena). 46 iguais, 12 diferentes, 2 faltando, 1 desconhecido. |
| `CERTIFICACAO_INSTALACAO.md` | Certificação da instalação: 32 itens verificados (26 OK, 5 divergentes resolvidos, 1 não verificável — o E7). |
| `EQUIVALENCIA_AMBIENTE.md` | Prova de que os números das v0.5–v0.9 valem: a v0.9 re-rodada com o `.venv` pinado (mediapipe 0.10.32) dá os mesmos resultados que com o mediapipe 1.3.0. |
| `README_TESTE02.md` | O README original da pasta de trabalho `teste-02` — registro histórico (ver a nota no topo dele). |
| `PILHA_TECNOLOGIA.md` | A pilha de tecnologia do programa (Python → Rust): o que usa cada camada e porquê. |
| `AUDITORIA_PARIDADE_V2.md` | Auditoria de paridade V2 (Python v1.2 contra o AICONTACT) — a V3, em Rust, está em `../programa-rust/AUDITORIA_PARIDADE_V3_RUST.md`. |
| `BURACOS_V12.md` | Os 18 buracos B1–B18 do Python v1.2 — a lista que a Fase 3 do Rust fechou (ver `../programa-rust/RELATORIO_BURACOS_FASE3.md`). |
| `AGENDA_V13.md` | A agenda da v1.3 (Python) — o que ficou por fazer nessa linha, antes da transfusão para Rust. |
| `RELATORIO_FALTAS_NOSSO.md` | O que falta no nosso programa para chegar ao mesmo resultado que o deles. |
| `RELATORIO_MONTAGEM_TESTE.md` | Relatório da montagem do ambiente de teste. |

**Nota:** os caminhos citados dentro de `LISTA_PRIORIDADES.md`,
`ROTEIRO_CONSTRUCAO.md` e `README_TESTE02.md` (`teste-02/`,
`indicadores/`, `teste_ao_vivo/`) são os da pasta de trabalho
original (2026-12-05). Na árvore organizada deste repositório:
`teste-02/` → raiz; `indicadores/` → `docs/` e `testes/`;
`teste_ao_vivo/` → `teste-ao-vivo/`. O conteúdo não foi
reescrito — só o mapa mudou (ver o `README.md` da raiz).
