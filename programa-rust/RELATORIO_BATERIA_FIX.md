# RELATÓRIO — BATERIA COMPLETA PÓS-FIX DA DETEÇÃO (7 vídeos × 4 modos)

**Binário:** `target/release/contato_visual`, md5 `b9223acc50cbf6f5707aaee541da1e6b`,
36 237 208 B (o binário do fix da deteção — `RELATORIO_DETECCAO_FIX.md`).
**Bateria:** 2026-12-06 00:29–00:34:46 UTC, portão de silêncio aberto (load 0,15),
**28/28 corridas rc=0**, `--uma-passagem`, máquina quieta.
**Scripts/logs:** `rodar_bateria_fix.sh`, `medicao_bateria_fix/` (28 logs +
`corridas.log` + `portao.log` + `resumo_bateria.json`).

## Feito

1. **Bateria completa no binário novo** — 7 vídeos (v01–v07) × 4 modos
   (warp-puro, warp, geométrico, overlay), `--uma-passagem`, com o portão de
   silêncio/RAM da C1. Por vídeo/modo: deteção %, ms/quadro (média e p90),
   pico RSS. Comparado com a bateria C1 (`RELATORIO_CONSOLIDACAO_FASE3.md`)
   e com os limiares da Fase 1.
2. **Correção % por modo** — 3 ficheiros novos (`tests/correcao_bateria_warp.rs`,
   `tests/correcao_bateria_geometrico.rs`, `tests/correcao_bateria_overlay.rs`),
   um binário de teste por modo (a armadilha do ort: só o 1.º Corretor do
   processo fica com a sessão warp). Método: `corrigir` sobre os dumps da
   Fase 1 (nativos, reescalados para o quadro de trabalho 640×480), contato
   forçado (`definir_contato(true)`), denominador = quadros detetados.
   A sessão warp real foi provada antes da medição (o xadrez sai diferente
   do geométrico — padrão B10).
3. **Diagnóstico do overlay** — `tests/diagnostico_overlay.rs`: por vídeo,
   a fração de quadros em que `trava_geral` (o produto das 4 curvas em S)
   é zero, em que os olhos estão fechados pela métrica DELE, e em que a
   cabeça está além da trava — com as funções públicas do crate
   (`leitura_olhar`, `caindo_suave`) sobre os dumps da Fase 1.
4. **Bug do harness encontrado e corrigido a meio do trabalho** — a 1.ª
   medição da correção usava UM corretor para os 7 vídeos seguidos, sem
   `reiniciar()`: o `usual` (e os filtros) passavam de um vídeo para o
   outro. O overlay do v06 saiu 0,6% nessa corrida e **62,8%** com estado
   fresco por vídeo (o Python usa um Corretor novo por vídeo). Os números
   abaixo são todos da corrida com estado fresco. A lição fica no §Problemas.
5. **Testes completos** — `cargo test --release -- --test-threads=1` → **RC 0,
   56 passed, 0 failed, 1 ignored** (`exp_deteccao`, `#[ignore]` por desenho).
   52 do programa + 3 de correção + 1 de diagnóstico.

## Testado, com números

### Deteção % (igual nos 4 modos — é o mesmo detetor)

| Vídeo | Bateria fix | C1 | PoC Fase 1 / dump Python |
|---|---|---|---|
| v01 | **1,4%** (7/500) | ~1,0% | 0,8% (4/500) |
| v02 | **99,7%** (395/396) | 99,7% | 100,0% |
| v03 | **63,9%** (312/488) | 9,0% | 60,0% (293/488) |
| v04 | **99,6%** (276/277) | 99,6% | 100,0% |
| v05 | **99,8%** (499/500) | 81,2% | 100,0% |
| v06 | **99,8%** (494/495) | 99,4% | 100,0% |
| v07 | **99,8%** (499/500) | 27,6% | 100,0% |

O fix fecha o círculo: v03 +54,9 pp, v05 +18,6 pp, v07 +72,2 pp vs a C1.
Contra o dump Python (a referência correta, mesma métrica por quadro): v03
está +3,9 pp — não é deteção a mais, é o **hold**: o programa conta o quadro
como "com rosto" enquanto segura os landmarks (`main.rs:1151-1152`,
`self.pontos.is_some()`), e o v03 tem 19 quadros segurados em falhas curtas.
Os outros vídeos ficam a −0,2/−0,4 pp do PoC (1–2 quadros que o PoC apanhou
e o programa, a detetar de 2 em 2 quadros com `pular=1`, não).

### ms/quadro — média / p90

| Vídeo | warp-puro | warp | geométrico | overlay |
|---|---|---|---|---|
| v01 | 24,8 / 27,7 | 22,1 / 27,4 | 20,9 / 26,8 | 21,1 / 26,8 |
| v02 | 22,2 / 29,5 | 22,1 / 29,3 | 20,0 / 26,0 | 21,1 / 27,0 |
| v03 | 22,4 / 27,4 | 21,8 / 26,6 | 21,7 / 27,0 | 21,8 / 27,1 |
| v04 | 21,1 / 31,2 | 21,8 / 30,8 | 19,9 / 25,9 | 18,7 / 26,5 |
| v05 | 20,6 / 28,9 | 20,5 / 31,0 | 19,1 / 25,0 | 18,7 / 25,2 |
| v06 | 22,1 / **35,8** | 23,9 / **35,8** | 23,4 / 30,4 | 20,4 / 31,0 |
| v07 | 27,5 / 32,4 | 25,8 / 32,8 | 20,7 / 32,9 | 19,5 / 26,2 |

**Médias por modo:** warp-puro **23,0** (C1 23,3) / warp **22,6** (C1 22,6) /
geométrico **20,8** (C1 21,3) / overlay **20,2** (C1 21,3) ms.
**Acima de 33 ms nas médias: 0/7 em todos os modos** (igual à C1).
**p90 médio:** 30,4 / 30,5 / 27,7 / 27,1 (C1: 30,1 / 29,6 / 27,4 / 27,4).
**Acima de 33 ms no p90:** warp-puro 1/7 (v06 35,8), warp 1/7 (v06 35,8),
geométrico 0/7, overlay 0/7 (C1: 1/7, 0/7, 1/7, 0/7 — o v06 é o pior nos
dois, e o p90 varia alguns ms entre corridas nesta VM partilhada).
**0 trocas automáticas para o modo geométrico** em todas as corridas warp;
3 linhas "Lento" no total (v06 warp-puro, v07 warp, v07 geométrico — só
subiram o `pular` de 1 para 2).

### Pico RSS

**158,2–165,3 MiB** em todas as 28 corridas (limite da Fase 1: 1 GB).
Por modo: warp-puro 162,8–165,0 / warp 161,4–165,3 / geométrico 158,2–162,0 /
overlay 158,9–162,6 MiB.

### Correção % por modo (estado fresco, contato forçado, denominador = detetados)

| Vídeo | warp | geométrico | overlay | Python v1.2 warp | Python v1.2 overlay |
|---|---|---|---|---|---|
| v01 | — (0 det.) | — | — | 0,0% | 0,0% |
| v02 | **100,0%** (396/396) | **100,0%** | **100,0%** | 100,0% | 67,3% |
| v03 | **92,8%** (272/293) | **92,8%** | **0,0%** (0/293) | 0,0% | 0,0% |
| v04 | **94,6%** (262/277) | **94,6%** | **90,6%** (251/277) | 95,3% | 82,3% |
| v05 | **95,2%** (476/500) | **95,2%** | **96,8%** (484/500) | 90,6% | 67,2% |
| v06 | **100,0%** (495/495) | **100,0%** | **62,8%** (311/495) | 86,7% | 54,0% |
| v07 | **100,0%** (500/500) | **100,0%** | **2,6%** (13/500) | 0,0% | 0,0% |

**Método — ler com honestidade:** o Rust conta "o corretor aplicou o desenho
neste quadro" (`corrigiu_neste_quadro`) com o contato forçado ON; o Python
contava "força média > 0,05" com o ciclo aleatório de contato/pausa (o overlay
só desenha durante o contato, ~65% do tempo). Por isso o overlay do Rust sai
mais alto que o do Python nos vídeos bons (v02 100% vs 67,3%, v05 96,8% vs
67,2%) — é a diferença do método, não do programa. O warp é comparável nos
dois (a força > 0,05 implica desenho). O geométrico não foi medido no Python
v1.2 (não há referência). **O geométrico é idêntico ao warp em todos os
vídeos** — `corrigindo()` mede "aplicou", e os dois aplicam nos mesmos
quadros; a diferença entre eles está nos pixels, não em aplicar ou não.

**Plano B (o overlay de recurso, por olho, de 2×N):** warp/geométrico —
v03 **408**, v04 20, v06 **368**, v07 **974**, v02/v05 0. Ou seja, no v07
quase tudo o que o "warp" corrige é na verdade o plano B (o overlay a 0,7),
porque a força principal é zero (cabeça de lado). No v06, com estado fresco,
368/990 vão por plano B e o resto pelo warp real (antes do `reiniciar()`
eram 981/990 — a contaminação do `usual` é que punha tudo no plano B).
**Overlay em perfil: 0 em todo o lado** — o ramo nunca dispara, porque
`overlay_perfil=false` por defeito (`config.rs:260`, igual ao Python v1.2).

**Aviso "rosto pequeno" (B10 — só vale quando a correção NÃO foi aplicada):**
warp/geométrico v03 7,2%, v05 4,8%; overlay **v03 100,0%** (0 corrigidos +
olho pequeno em todos os quadros), v05 3,2%; resto 0%.

### Porque é que o overlay quase não aplica no v03/v06/v07 (diagnóstico)

Olhar **bruto** (sem o `usual`, sem o filtro — aproximação do mecanismo,
não o valor exato quadro a quadro):

| Vídeo | olhos fechados (métrica dele) | ambos abertos | trava_zero | cabeça travada | olhar mag. média | yaw cabeça médio |
|---|---|---|---|---|---|---|
| v02 | 0,0% | 100,0% | 0,0% | 0,0% | 14,5° | 7,9° |
| v03 | 9,2% | 27,6% | **100,0%** | **100,0%** | 75,4° | 52,0° |
| v04 | 8,3% | 88,8% | 4,3% | 0,0% | 9,8° | 4,6° |
| v05 | 4,4% | 85,4% | 0,0% | 0,0% | 9,7° | 4,6° |
| v06 | 0,0% | 99,2% | **92,3%** | 34,1% | 37,0° | 29,5° |
| v07 | 0,0% | 100,0% | **100,0%** | **97,0%** | 54,6° | 36,0° |

Mecanismo (lido no código, `correcao.rs:1971-1990, 2097-2140`): a força
(`trava_geral`) é o produto das 4 curvas em S — olhar > 30° ou cabeça
(pitch > 25° / yaw > 30°) põe-na a zero; com força zero o caminho principal
salta, e só há dois resgates: o **plano B** (só warp/geométrico) e o
**overlay em perfil** (só modo overlay, e só com `overlay_perfil=true` —
falso por defeito). No v03/v07 a cabeça está além da trava e o olhar muito
longe: a força é zero em 100% dos quadros; no v06 o olhar (37° de média,
quase todo horizontal) põe a força a zero em 92,3%. O warp/geométrico
são resgatados pelo plano B; o overlay não tem resgate equivalente — daí
0,0% / 62,8% / 2,6%. **Isto é o comportamento portado do Python** (mesmos
limites, mesmos ramos, `overlay_perfil: False` também no Python v1.2,
`contato_visual.py:349`) — não é uma divergência do Rust.

### Limiares da Fase 1 (veredito)

- **478 pontos por rosto:** mantido — o mesmo detetor, o mesmo modelo
  (a diferença de landmarks Rust vs Python continua 0,000 px, Fase 1).
- **Deteção igual ao Python:** v01 +0,6 pp, v02 −0,3, v04 −0,4, v05 −0,2,
  v06 −0,2, v07 −0,2 pp — dentro dos 2 pp; **v03 +3,9 pp, explicado pelo
  hold** (19 quadros segurados; ver §Deteção). Não é falha de deteção.
- **ms/quadro sem piorar:** médias iguais ou melhores que a C1 nos 4 modos;
  p90 dentro de ±1 ms da C1 em 3/4 modos (warp +0,9 ms).
- **Pico ≤ 1 GB:** 165,3 MiB no máximo.

## Não testado e motivo

- **Webcam, câmara virtual, .exe Windows, p90 com janela:** só no PC do
  Tony (E8) — não há câmara, ecrã nem Windows aqui (A16).
- **Correção % do v01:** não medível — o dump Rust do v01 só tem 60 quadros
  (a frente M1 está a regenerar os dumps; o do v02 só tem 5 e usou-se o
  gémeo Python) e nenhum tem rosto detetado. O programa deteta 1,4% no v01
  (7/500) — a correção aí é residual de qualquer forma.
- **Diferença de pixels warp vs geométrico:** o `corrigindo()` mede
  "aplicou", não "o que mudou". A distinção por pixels (`frac_mudou`) não
  foi medida nesta bateria.

## Problemas

1. **v06 p90 35,8 ms nos dois modos warp** (acima dos 33 ms; a C1 tinha
   34,4 / 32,4). As médias estão bem (22,1 / 23,9 ms). É o único vídeo
   acima de 33 no p90, nas duas baterias. Não é regressão do fix — é o
   vídeo mais pesado (óculos + pouca luz) com a contenção desta VM.
2. **O overlay não corrige em perfil (v03 0,0%, v07 2,6%)** e o aviso de
   "rosto pequeno" fica ligado em 100% dos quadros do v03 em modo overlay.
   Causa raiz: `overlay_perfil=false` por defeito + sem resgate equivalente
   ao plano B quando a força é zero e a cabeça NÃO está além da trava
   (caso v06 antes do fix do harness — agora 62,8%).
3. **O warp "corrige" em perfil via plano B (v03 92,8%, v07 100%)** — onde
   o Python marcava 0,0%. Causa: a métrica DELE (A43) diz que os olhos
   estão abertos no v03/v07 (só 9,2% / 0,0% de quadros com ambos fechados),
   por isso o plano B dispara; a métrica antiga do Python (rácio de
   abertura) dizia fechado e o plano B não disparava. É a consequência
   deliberada da troca de métrica (A43) — o programa agora desenha o
   overlay de recurso numa cabeça de lado. Ver §Decisão necessária.
4. **Bug do harness (corrigido):** sem `reiniciar()` entre vídeos, o `usual`
   passa de um vídeo para o outro e os números do v06/v07 saem errados
   (overlay v06 0,6% em vez de 62,8%; plano B 981 em vez de 368). Os
   ficheiros de teste já chamam `reiniciar()` no início de cada vídeo.
5. **B4 é sensível a paralelismo:** a 1.ª corrida completa de testes sem
   `--test-threads=1` falhou o `b4_alocacoes_por_quadro_medidas` (o contador
   de alocações é do processo inteiro e os testes em paralelo
   contaminam-no: 2388 alocações/quadro, líquido da janela2 −5,9 MB).
   Com `--test-threads=1` passa (56/56). **Lição: correr sempre
   `cargo test --release -- --test-threads=1`.**
6. **Dumps da Fase 1 em regeneração (M1):** o dump Rust do v01 tem 60
   quadros e o do v02 tem 5 — os testes usam o gémeo Python quando o Rust
   tem < 30 quadros. Não afeta a bateria (o binário lê os vídeos).

## Decisão necessária

1. **Plano B em perfil — fica como está?** O warp/geométrico agora corrige
   no v03 (92,8%) e no v07 (100%) através do overlay de recurso, onde o
   Python marcava 0%. É o desenho pretendido do plano B (olho aberto +
   íris válida → desenha a 0,7) com a métrica DELE, mas desenhar um olho a
   olhar para a câmara numa cabeça de lado era exatamente o que a decisão
   da v0.5 temia ("estaria errado"). Se for para travar, é o plano B que
   tem de respeitar a trava da cabeça — não o overlay em perfil.
2. **`overlay_perfil` continua desligado por defeito?** Ligá-lo (True) faria
   o overlay desenhar a 0,7 no v03/v07 como o plano B — o mesmo dilema do
   ponto 1, no modo overlay. A v1.0 deixou-o em False "para medir e, se
   ficar errado, voltar para False" — agora está medido: 0,0% / 2,6%.
3. **Nada mais a decidir nesta bateria** — o círculo fecha-se aqui: deteção
   restaurada nos 7 vídeos, médias < 33 ms nos 4 modos, RSS ~165 MiB,
   56/56 testes. O que falta é só o E8 (PC do Tony).
