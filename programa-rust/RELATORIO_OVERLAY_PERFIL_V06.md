# RESOLVER O QUE FICOU PENDENTE DA BATERIA — overlay_perfil ON + p90 do v06

Data: 2026-12-05 ~23:31–02:50. Ordem do Silvio (~23:31): "Tudo que estiver no
programa em si, você deve copiar tudo mesmo... o programa antigo tinha algumas
coisas que não foram resolvidas, tem que ser resolvidas... no programa original
tem isso, está funcionando, temos que ter no nosso também, só que com qualidade
e melhorado, então faça isso e até arrumar." Decisão do plano B resolvida por
esta ordem: o plano B CONTINUA a agir de perfil — nada se retira.

## Feito

### (1) `overlay_perfil` LIGADO por defeito

- `src/config.rs:260` — `overlay_perfil: false` → `true`, com comentário da
  decisão (plano B já é `true` por defeito, `config.rs:237`; consistência
  entre modos). O portão continua em `src/correcao.rs:2123`
  (`&& self.cfg.overlay_perfil`).
- **`config.json` também atualizado** (`"overlay_perfil": false` → `true`):
  o `Config::carregar()` (`config.rs:289-295`) substitui o defeito pelo
  ficheiro inteiro quando ele existe — sem esta mudança o binário
  continuaria com o comportamento antigo apesar do novo defeito.
  md5 do `config.json` antes: `9990ba3d43bc681600067f6c7a432431`.
- Nenhum teste afirmava o defeito antigo (verificado por grep em
  `tests/*.rs`): a única asserção do teste de overlay é v02 > 50%.

### (2) Diagnóstico do p90 do v06 + fix do resize

- Harness novo `tests/diagnostico_v06.rs` (`#[ignore]`): repete v06 (+ v02
  controlo) pelas peças reais — `FonteVideo`, `Detector` (nativo,
  cadência `pular=1`), `Corretor::corrigir`, `desenhar_contorno` — e mede
  cada fase por quadro.
- Causa encontrada: **o resize 960×540 → 640×480 (bilinear escalar f64)
  custava ~13,9 ms em TODOS os quadros — 54% do total no v06 warp.**
  Decomposição do v06 warp (médias): total 25,9 = resize 13,87 + deteção
  5,7 (amortizada; 10,5 nos quadros COM deteção) + correção 6,3 +
  contorno 0,01. Nos quadros COM deteção o total médio era 32,4 ms (vs
  19,4 no hold) — a deteção empurra o quadro para lá dos 33 ms; nos
  quadros lentos: det 12,0 + corr 10,9. O warp (ort) tem p90 11,6 ms vs
  5,7 do geométrico (reuso de mapa 255+258 por olho em 495 quadros).
- Fix aplicado — **resize bilinear separável** (`src/main.rs`,
  `redimensionar_rgb`): mesma conta por píxel, índices e pesos
  pré-calculados uma vez por coluna/linha. Medido em
  `tests/bench_resize.rs` (novo, `#[ignore]`), 20×, mediana, quadro
  real do v06: atual 13,67 ms → separável **7,57 ms** (vizinho mais
  próximo 1,36 ms, só referência — não adotado, muda a qualidade).
  **Saída byte a byte igual: 0 bytes a diferir em 921.600.**
  f32 medido também: 7,34 ms, 0 bytes a diferir — NADA a ganhar, não
  adotado (o gargalo não é a conta f64).
- Cópia do resize no harness de diagnóstico atualizada para a versão
  separável (para a medição refletir o programa); o `amostrar_bilinear_rgb`
  antigo foi removido de `main.rs` (só o resize o usava) e do harness.

## Testado, com números

### overlay_perfil — correção do overlay (teste `correcao_bateria_overlay`)

| Vídeo | Antes (bateria) | Depois (overlay_perfil=true) | warp (ref.) |
|---|---|---|---|
| v02 | 100,0% | 100,0% (396/396) | 100,0% |
| v03 | 0,0% | **92,8% (272/293)** — overlay_perfil 408× | 92,8% |
| v04 | 90,6% | 90,6% (251/277) | 94,6% |
| v05 | 96,8% | 96,8% (484/500) | 95,2% |
| v06 | 62,8% | **97,0% (480/495)** — overlay_perfil 338× | 100,0% |
| v07 | 2,6% | **99,6% (498/500)** — overlay_perfil 970× | 100,0% |

- O overlay agora corrige de perfil como o warp/geométrico (v03 igual ao
  warp; v07 a 0,4 pp). Nenhum vídeo piorou.
- Efeito colateral explicado (não é bug): o aviso "rosto pequeno" no v03
  em modo overlay caiu de 100,0% para 7,2% — a regra B10 é
  `rosto_pequeno = bruto && !corrigiu_neste_quadro` (`correcao.rs:2164`):
  como agora se corrige em 92,8% dos quadros, o aviso só vale nos 7,2%
  restantes (igual ao warp, 7,2%).

### v06 warp — binário real, antes/depois do fix do resize

| | média | p90 | deteção |
|---|---|---|---|
| Antes (bateria, binário b9223acc) | 23,9 ms | **35,8 ms** | 99,8% |
| Depois (binário a213c4e3) | **20,7 ms** | **30,5 ms** | 99,8% (494/495) |

- O p90 do v06 em modo warp voltou para baixo dos 33 ms.

### Testes + build

- `cargo test --release -- --test-threads=1`: **RC 0 — 56 passed, 0 failed,
  3 ignored** (`exp_deteccao`, `diagnostico_v06`, `bench_resize`, todos
  `#[ignore]` por desenho). Contagem igual à bateria (56/56).
- `cargo build --release`: **RC 0** — binário novo 36.239.008 B,
  md5 `a213c4e3274c8bccb0afd48dc6b19b49` (antes: 36.237.208 B,
  md5 `b9223acc50cbf6f5707aaee541da1e6b`).
- `cargo clippy --release --all-targets`: RC 0 (só o aviso pré-existente
  do manifesto, `virtualcam`).
- `todo!()` no código: zero (só o comentário conhecido em `main.rs`).

### Bateria completa pós-fix (28/28, binário a213c4e3) — antes/depois

Corridas: 7 vídeos × 4 modos, `--uma-passagem`, máquina quieta, 28/28 rc=0.
`medicao_bateria_fix/` (logs novos) vs `medicao_bateria_fix_antes/` (bateria
anterior, binário b9223acc). Atenção — armadilha encontrada e evitada: o
`rodar_bateria_fix.sh` NÃO regenera o `resumo_bateria.json`; o
`resumir_bateria_c1.py` sem argumento lê `medicao_fase3_c1` (a bateria C1
antiga). O resumo novo foi gerado com `python3 resumir_bateria_c1.py
medicao_bateria_fix`.

| Modo | Média antes → depois | p90 médio antes → depois | p90 > 33 ms antes → depois |
|---|---|---|---|
| warp-puro | 23,0 → **17,2** | 30,4 → **24,2** | 1/7 → **0/7** |
| warp | 22,6 → **17,3** | 30,5 → **24,9** | 1/7 → **0/7** |
| geométrico | 20,8 → **15,3** | 27,7 → **21,6** | 0/7 → 0/7 |
| overlay | 20,2 → **14,5** | 27,1 → **21,7** | 0/7 → 0/7 |

- **v06 warp: 23,9/35,8 → 19,3/29,8**; v06 warp-puro: 22,1/35,8 → 18,6/30,1.
  **Nenhum vídeo acima de 33 ms no p90 em nenhum modo.**
- Deteção **idêntica** nas 28 corridas (v01 1,4%, v02 99,7%, v03 63,9%,
  v04 99,6%, v05 99,8%, v06 99,8%, v07 99,8%) — o resize separável não
  muda nenhum píxel, confirmado no binário real.
- **0 trocas automáticas para geométrico; 0 linhas "Lento"** (antes: 3).
- Pico RSS 160,1–166,0 MiB (antes 158,2–165,3) — sem mudança.
- A queda das médias (~5,5 ms) corresponde ao ganho do resize (13,7 →
  7,4 ms); a variância entre corridas explica os ±1 ms restantes
  (spot check v06 warp antes da bateria: 20,7/30,5; na bateria: 19,3/29,8).

## Não testado e motivo

- Webcam ao vivo / Windows / p90 COM janela: sem equipamento aqui — só E8.
- O clique real no checkbox (não há UI nesta frente).

## Problemas

1. **Armadilha do `ort` (uma sessão por processo):** no harness de
   diagnóstico, só o PRIMEIRO `Corretor` criado consegue o ambiente
   `ort`; os seguintes caem para geométrico (B18) com o aviso "only one
   environment is allowed per process". O replay v06 warp é warp a sério
   (reuso_mapa=[255, 258]); o replay v02 "warp" é na verdade geométrico
   (corr 2,5 ms ≈ geométrico) — as fases resize/det dele continuam válidas
   (independentes do modo). É a mesma razão dos ficheiros de teste
   separados por modo na bateria.
2. `/usr/bin/time` não existe neste servidor (RC 127) — a medição usa as
   estatísticas finais do próprio binário, como a bateria.

## Decisão necessária

Nenhuma — as duas tarefas estavam decididas pela ordem do Silvio
(~23:31). Bateria completa no binário novo feita: 28/28 rc=0, nenhum p90
acima de 33 ms em nenhum modo, deteção idêntica, 0 trocas automáticas,
0 "Lento". O que falta é só o E8 (PC do Tony).
