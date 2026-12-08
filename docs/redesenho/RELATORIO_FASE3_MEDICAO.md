# RELATÓRIO — FASE 3: MEDIÇÃO DO PATH A (TRANSPLANTE DE ÍRIS)

Data: 2026-12-08 (sessão ~00:30–03:00 -03). Base: desenho da Fase 1
(`RELATORIO_REDESENHO_FASE1.md`, D-01–D-14) + implementação da Fase 2
(`redesenho-fase1/RELATORIO_FASE2_IMPLEMENTACAO.md`). Programa:
`teste-03/contato-visual/`.

Binário medido (lote de 28 corridas): `target/release/contato_visual` —
**36.245.536 B, md5 `ea83a1791766bf3b768e9558fad27035`** (Fase 2:
36.244.048 B, `b96a56a9…`; a diferença são os campos novos de config +
o harness de medição). Binário de verificação calibrada:
**md5 `16032d82104c6cc1a5c8ae86d7350fb5`** (só mudam os padrões dos
limiares). Binário final (só comentários de documentação depois):
**36.245.448 B, md5 `d9ec9c8292e9b22d8fe7fb072d962f0f`**. Os três
binários são comportamentalmente idênticos a menos dos limiares
calibrados; o final difere do da verificação só em comentários.

## Feito

- **Bateria completa nos 7 vídeos × 4 modos** (dumps da Fase 1 +
  quadro gradiente 640×480): detecção %, correção %, taxa de gate por
  motivo G1–G7 e custo isolado do `corrigir` (média/p50/p90 por
  quadro detetado) — o harness ganhou timing (`resumo_ms`) nas 4
  baterias e a do transplante ganhou variantes por variáveis de
  ambiente (`F3_RAIO_MIN_PX`, `F3_DESACORDO_MAX`, `F3_FONTE`,
  `F3_COR_MATCH`, `F3_SENSIBILIDADE`, `F3_LISTAR`).
- **Diagnóstico novo `tests/diagnostico_transplante_gates.rs`:**
  distribuição (p10/p25/p50/p75/p90) do raio da íris e do desacordo
  dos diâmetros por vídeo + frações que passam cada limiar candidato.
- **Calibração dos gates por medição, só a nível de config:** os dois
  limiares saíram das constantes para a `Config`
  (`transplante_raio_min_px`, `transplante_diam_desacordo_max`,
  copiados em `Corretor::atualizar_config`, lidos pelo gate via
  `LimiaresGate::de_config`); padrões calibrados **G7 6,0 → 4,0 px** e
  **G2 0,25 → 0,40**. Matriz A/B completa: raio 5,0/4,0/3,0/2,0;
  desacordo 0,40/0,60; combinados (4,0/0,40), (3,0/0,60), (2,0/0,60),
  (5,0/0,40); fonte nativo vs trabalho; cor-match on/off; halo s=2/6.
- **Corridas do binário real nos 7 vídeos × 4 modos**
  (`medir_7_videos_4_modos_fase3.py`, `--uma-passagem`,
  `--sem-auto-geometrico`): ms/quadro médio (EMA) e p90 do próprio
  binário, deteção %, média por relógio de parede, pico RSS (VmHWM).
  Mais 7 corridas de verificação do transplante calibrado.
- **Lado-a-lado visual:** 20 gravações do binário (`--gravar`,
  640×480, 0 quadros descartados) + 2 com lente Real + 23 montagens
  (quadro inteiro + recorte dos olhos 2×): original | transplante |
  warp | overlay, e os A/B (TA vs TB, nativo vs trabalho, cor-match,
  Marrom vs Real). Ver §5.
- **Re-verificação final:** `cargo test --release` **71 passed,
  0 failed**, 3 ignored (pré-existentes); `cargo clippy --release
  --all-targets` **RC 0, zero avisos novos**; `cargo build --release`
  **RC 0**.
- Nada mexido em `inspecao-broadcast/` nem no índice/checklist do
  Broadcast. Python v1.2 em `teste-02/` intocado. Nada ao GitHub.
  Nada apagado (as 7 gravações da primeira tentativa, inutilizáveis,
  ficam na pasta de gravações — ver Problemas).

## Testado, com números

### 1. Bateria — correção % por vídeo e por modo (dumps; denominador = quadros COM deteção)

| vídeo | detetados | warp | geométrico | overlay | transplante F2 (6,0/0,25) | transplante calibrado (4,0/0,40) |
|---|---|---|---|---|---|---|
| v01 | 0/60 | 0% | 0% | 0% | 0% | 0% |
| v02 | 396/396 | 100% | 100% | 100% | 100% | **100%** |
| v03 | 293/488 | 92,8% | 92,8% | 92,8% | 0% | **0%** |
| v04 | 277/277 | 94,6% | 94,6% | 90,6% | 0% | **77,3%** |
| v05 | 500/500 | 95,2% | 95,2% | 96,8% | 0% | **0%** |
| v06 | 495/495 | 100% | 100% | 97,0% | 73,3% | **89,7%** |
| v07 | 500/500 | 100% | 100% | 99,6% | 6,8% | **12,4%** |

A v01 tem 0 deteções em TODAS as baterias (dump curto, pré-existente).
O warp/geométrico/overlay reproduzem os números da Fase 2 (v04 warp
94,6% vs overlay 90,6% — o plano B conta de forma diferente; resto
idêntico). **A2 (correcção ≥ warp) NÃO passa**: v03 0 vs 92,8; v05 0
vs 95,2; v07 12,4 vs 100; v04 77,3 vs 94,6; v06 89,7 vs 100. Só o v02
empata (100 = 100). Os tectos estão no §3.

### 2. Bateria — custo isolado do `corrigir` (ms/quadro detetado; média / p50 / p90)

O timer mede o `corrigir` inteiro (dispatch + fade + cópia do quadro +
o ramo do modo), igual nos 4 modos — é o custo comparável; o ramo
isolado (D3 L8) continua por construir, ver Não testado.

| vídeo | warp | geométrico | overlay | transplante calibrado (4,0/0,40) |
|---|---|---|---|---|
| v02 | 4,52 / 2,61 / 4,36 | 0,47 / 0,36 / 0,40 | 1,44 / 0,95 / 1,36 | **1,97 / 1,40 / 1,72** |
| v03 | 0,15 / 0,10 / 0,25 | 0,24 / 0,11 / 0,25 | 0,16 / 0,12 / 0,25 | **0,10 / 0,09 / 0,15** |
| v04 | 5,01 / 2,39 / 8,21 | 0,36 / 0,26 / 0,30 | 0,90 / 0,65 / 0,86 | **1,04 / 0,91 / 1,22** |
| v05 | 3,80 / 2,07 / 7,69 | 0,09 / 0,08 / 0,15 | 0,28 / 0,23 / 0,33 | **0,13 / 0,08 / 0,11** |
| v06 | 7,63 / 4,64 / 11,03 | 3,26 / 1,48 / 4,74 | 6,40 / 4,93 / 6,22 | **7,33 / 5,73 / 7,48** |
| v07 | 7,81 / 5,46 / 9,76 | 7,05 / 5,39 / 7,62 | 8,18 / 6,10 / 13,28 | **0,92 / 0,40 / 1,32** |

Os números do transplante calibrado são da corrida combinada
(4,0/0,40) em `baterias_ab.log`. Uma segunda corrida com os mesmos
padrões já aplicados por defeito deu v06 **5,73 ms de média** (p50
5,90) — a média do `corrigir` varia ~±1 ms entre corridas nesta VM;
a mediana (v06: 5,73 / 5,90) é o número mais estável.

Leitura: o v06 é o vídeo caro em TODOS os modos (rosto com 388 px de
largura → caixas dos olhos grandes; o custo é a área da caixa, não o
algoritmo). O transplante calibrado no v06 (média 7,33 ms, p50 5,73)
fica **abaixo** do warp (7,63) e acima do overlay (6,40) no mesmo
vídeo; no v02 acrescenta +0,53 ms ao overlay (1,97 vs 1,44). A
diferença transplante-vs-overlay é ~0,5–0,9 ms no v02/v06 — dentro
do ruído entre corridas (na segunda corrida o transplante ficou
0,67 ms ABAIXO do overlay no v06). **A4 (≤ 5 ms) é parcial**: o
`corrigir` inteiro no v06 passa de 5 ms no transplante (7,33 de média
/ 5,73 de mediana) — mas também passa no overlay (6,40) e no warp
(7,63); o custo é partilhado por todos os modos. O p90 da correção
fica ≤ 13,3 ms em todos os modos e vídeos.

### 3. Calibração dos gates — antes/depois (bateria do transplante)

**Diagnóstico (geometria pura, por olho, quadro de trabalho):**

| vídeo | raio da íris px (p10/p50/p90) | desacordo diâmetros (p10/p50/p90) | diam_fracao fora de 0,25–0,55 |
|---|---|---|---|
| v02 | 6,8 / 7,1 / 7,4 | 0,07 / 0,14 / 0,20 | 0% |
| v03 | 1,9 / 2,7 / 3,4 | 0,34 / 0,54 / 0,78 | 52,0% |
| v04 | 4,9 / 5,5 / 5,6 | 0,04 / 0,08 / 0,14 | 0% |
| v05 | 2,3 / 2,7 / 3,4 | 0,14 / 0,21 / 0,30 | 0% |
| v06 | 14,0 / 15,3 / 18,3 | 0,21 / 0,28 / 0,37 | 50,0% |
| v07 | 7,9 / 9,8 / 12,0 | 0,36 / 0,63 / 0,76 | 4,8% |

**Matriz A/B — correção % (só mudam v03–v07; v02 fica sempre 100%):**

| variante (raio / desacordo) | v03 | v04 | v05 | v06 | v07 |
|---|---|---|---|---|---|
| 6,0 / 0,25 (Fase 2) | 0% | 0% | 0% | 73,3% | 6,8% |
| 5,0 / 0,25 | 0% | 74,0% | 0% | 73,3% | 6,8% |
| 4,0 / 0,25 | 0% | 77,3% | 0% | 73,3% | 6,8% |
| 3,0 / 0,25 | 0% | 77,3% | 18,2% | 73,3% | 6,8% |
| 2,0 / 0,25 | 0% | 77,3% | 83,4% | 73,3% | 6,8% |
| 6,0 / 0,40 | 0% | 0% | 0% | 89,7% | 12,4% |
| 6,0 / 0,60 | 0% | 0% | 0% | 90,7% | 56,8% |
| **4,0 / 0,40 (calibrado)** | **0%** | **77,3%** | **0%** | **89,7%** | **12,4%** |
| 3,0 / 0,60 | 31,1% | 77,3% | 18,8% | 90,7% | 56,8% |
| 2,0 / 0,60 | 35,2% | 77,3% | 85,0% | 90,7% | 56,8% |

**Porque se fixou 4,0 / 0,40 (e não os extremos):**

- **G7 = 4,0:** o v04 salta 0% → 77,3% e o G7 desaparece (0 gates;
  a 5,0 ainda ficam 19 gates G7). Abaixo de 4,0 o ganho é só no v05
  (18,2% a 3,0; 83,4% a 2,0) — mas a íris do v05 tem 2,7 px de raio
  e o transplante a essa escala é um disco de ~3 px **invisível** no
  lado-a-lado (§5): número sem benefício visual. O v03 fica 0% em
  todos os pisos de raio — o muro dele é o G2, não o G7.
- **G2 = 0,40:** o v06 salta 73,3% → 89,7% (o desacordo mediano dele
  é 28% — pouca luz + óculos). A 0,60 o v06 só ganha +1,0 pp
  (90,7%) — o resto do G2 dele NÃO é desacordo, é o `diam_fracao`
  (50% dos olhos fora de 0,25–0,55) — e o v07 saltaria para 56,8%,
  onde o lado-a-lado mostra o disco circular a flutuar sobre os
  óculos em perfil (§5). Relaxar para 0,60 compra sobretudo
  artefacto de perfil.
- **Tectos que estes dois limiares NÃO removem** (medidos, não
  adivinhados): v04 fica em 77,3% por **G3** (87 gates de salto do
  centro — o One Euro dispara quando o piso baixa e os olhos passam
  a chegar ao filtro) + G1 (16); v03 fica em 0% a 35,2% no máximo
  por **G2-outros** (`diam_fracao` 52% fora) + G7 residual; v06 fica
  em 90,7% por **G2-outros** (`diam_fracao` 50% fora — 502 gates G2
  restam a 0,60); v07 fica em 56,8% no máximo por G2 (627 gates
  restam a 0,60). Estes três (`diam_fracao`, G3, modelo elíptico)
  são calibração/algoritmo de outra fase — ver Decisão necessária.

**Taxa de gate por motivo — calibrado (4,0/0,40), por vídeo (olhos):**

| vídeo | aplicados | gates | G1 | G2 | G3 | G4 | G5oc | G5re | G7 |
|---|---|---|---|---|---|---|---|---|---|
| v02 | 792 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| v03 | 0 | 408 | 0 | 0 | 0 | 0 | 0 | 0 | 408 |
| v04 | 393 | 105 | 16 | 2 | 87 | 0 | 0 | 0 | 0 |
| v05 | 0 | 935 | 14 | 0 | 0 | 0 | 0 | 0 | 921 |
| v06 | 444 | 514 | 1 | 507 | 6 | 0 | 0 | 0 | 0 |
| v07 | 73 | 923 | 0 | 910 | 13 | 0 | 0 | 0 | 0 |

(A9: taxa registada. G4 nunca dispara nestes vídeos; G5 nunca
dispara — nenhum vídeo tem oclusão/reflexo que o gate apanhe.)

### 4. A/B `transplante_fonte` nativo vs trabalho — DECIDIDO: nativo

| vídeo | correção % nativo | correção % trabalho | corr_ms média nativo | corr_ms média trabalho |
|---|---|---|---|---|
| v02 | 100% | 100% | 2,01 | 2,03 |
| v03–v05 | 0% | 0% | 0,09–0,23 | 0,08–0,26 |
| v06 | 73,3% | 73,3% | 6,43 | 6,16 |
| v07 | 6,8% | 6,8% | 0,59 | 0,60 |

(A/B corrido com os padrões antigos 6,0/0,25; os gates não dependem
da fonte.) **Empate em tudo**: correção % idêntica, custo idêntico
dentro do ruído (±0,3 ms), e o lado-a-lado (§5) não distingue as duas
fontes nem a 15 px de raio. **Decisão: mantém-se `nativo` por defeito
(D-01)** — o detalhe extra não custa nada medido e pode contar a
resoluções maiores / rostos mais perto; o `trabalho` fica como
fallback. Nada a mudar no código (o padrão já era `nativo`).

**Outros A/B (mesma bateria):** cor-match off — correção % idêntica,
custo v02 1,88 vs 2,01 ms e v06 6,12 vs 6,43 ms (dentro do ruído),
visual idêntico (§5); **mantém-se ligado**. Halo s=2 vs s=3 vs s=6 —
correção % idêntica; custo v06 6,28 / 6,43 / 6,87 ms e v02 ~2,0 ms em
todos; sem costura visível a s=3 no lado-a-lado; **mantém-se s=3**.
O gatilho do Poisson (§3(f) do desenho) NÃO disparou.

### 5. Binário real — ms/frame total, deteção %, memória (28 corridas + 7 de verificação)

Protocolo: `--uma-passagem --sem-auto-geometrico`, uma passagem
completa por corrida, sem `config.json` (padrões do código). O
`ms/quadro medio` é a EMA 0,9/0,1 do binário; o p90 é sobre
`amostras_ms` (máx. 600); `relógio` é a média por relógio de parede
(duração/quadros). RSS é o pico VmHWM.

**Lote de 28 (binário `ea83a179…`, padrões antigos 6,0/0,25):**

| vídeo | modo | ms médio | p90 | deteção % | ms relógio | pico RSS |
|---|---|---|---|---|---|---|
| v01 | warp/geo/over/transp | 22,1 / 25,5 / 19,8 / 21,1 | 51,8 / 52,3 / 52,2 / 51,6 | 1,6% em todos | 31,8 / 31,2 / 30,2 / 30,2 | 165 / 161 / 159 / 162 MiB |
| v02 | warp/geo/over/transp | 20,9 / 19,4 / 18,2 / 19,8 | 53,8 / 49,9 / 50,5 / 51,4 | 99,7% em todos | 29,8 / 25,4 / 27,9 / 27,3 | 165 / 162 / 162 / 160 MiB |
| v03 | warp/geo/over/transp | 22,9 / 22,1 / 20,9 / 18,9 | 52,1 / 51,9 / 52,5 / 51,8 | 65,6 / 63,9 / 65,6 / 65,6% | 27,3 / 28,9 / 27,3 / 26,8 | 162 / 162 / 160 / 162 MiB |
| v04 | warp/geo/over/transp | 24,9 / 20,3 / 22,1 / 18,7 | 54,3 / 53,3 / 53,4 / 51,6 | 99,6% em todos | 31,9 / 29,1 / 29,1 / 27,1 | 163 / 161 / 158 / 159 MiB |
| v05 | warp/geo/over/transp | 19,7 / 20,0 / 20,8 / 17,4 | 53,3 / 50,9 / 49,7 / 50,5 | 99,8% em todos | 28,1 / 25,7 / 26,2 / 24,7 | 165 / 162 / 162 / 162 MiB |
| v06 | warp/geo/over/transp | 27,0 / 27,6 / 25,2 / 16,9 | 56,1 / 54,4 / 54,2 / 52,6 | 99,8% em todos | 32,0 / 29,4 / 28,5 / 27,9 | 165 / 162 / 162 / 162 MiB |
| v07 | warp/geo/over/transp | 26,0 / 18,9 / 24,7 / 28,1 | 57,0 / 57,3 / 54,7 / 52,2 | 99,8% em todos | 32,2 / 33,2 / 28,1 / 26,9 | 165 / 163 / 162 / 162 MiB |

**Verificação calibrada (binário `16032d82…`, padrões novos 4,0/0,40,
só transplante):** v01 45,2 / 49,1 / 1,6% / 32,8 / 160 MiB (ver
Problemas — corrida contaminada por carga concorrente); v02 15,0 /
28,5 / 99,7% / 23,4 / 161 MiB; v03 16,4 / 29,2 / 63,9% / 23,7 /
163 MiB; v04 22,5 / 65,7 / 99,6% / 32,9 / 160 MiB; v05 14,6 / 53,3 /
99,8% / 26,8 / 162 MiB; v06 33,4 / 38,6 / 99,8% / 25,0 / 162 MiB;
v07 14,7 / 33,7 / 99,8% / 22,3 / 163 MiB.

Leitura:

- **A1 (deteção ≤ 2 pp vs warp): PASSA.** A deteção é o mesmo
  MediaPipe em todos os modos; o maior desvio é 1,7 pp (v03:
  geométrico 63,9% vs warp 65,6% — ruído de `pular`/hold). O
  transplante vs warp difere 0,0 pp em todos os vídeos excepto v03
  na verificação (63,9 vs 65,6 — o mesmo ruído).
- **A3 (média < 33 ms e p90 < 33 ms): média PASSA, p90 NÃO PASSA —
  em nenhum modo.** A média (EMA) fica 14,6–28,1 ms no lote de 28
  (v06 calibrado: 33,4 ms — marginal, com `Lento` a disparar 2× e o
  `pular` a subir). O p90 total fica 49,7–57,3 ms em TODOS os modos
  — e **50,3 ms em modo `desligado`** (prova de controlo, v02) e
  50,8 ms com `pular=0` (deteção em todos os quadros): o p90 é
  dominado por um passo do loop alheio ao modo (redimensionar /
  deteção — picos periódicos de ~50 ms em ~10% dos quadros), não
  pelo custo da correção. O p90 da correção isolada (bateria, §2) é
  ≤ 13,3 ms em todos os modos e vídeos. O A3 como está escrito não é
  cumprido por nenhum modo nesta VM — os números que contam são os
  do PC do Tony (E8). O p90 varia muito entre corridas (28,5–65,7
  no transplante calibrado) — é sensível à carga da máquina.
- **A5 (pico ≤ 1 GB): PASSA com folga** — pico RSS 158–165 MiB em
  todas as 35 corridas, todos os modos (o transplante não acrescenta
  modelo nenhum).
- `auto_pular` disparou (`Lento`) em 1–2 corridas por modo/vídeo;
  nenhuma corrida trocou para geométrico (`--sem-auto-geometrico`
  estava ligado; `troca_geo=False` em todas).
- v01: deteção real 1,6% (8 de 500 quadros) — o vídeo é uma
  videoconferência com o rosto longe/pequeno; a bateria dá 0/60 pelo
  dump curto. Não é falha do transplante: é 1,6% em todos os modos.

### 6. Lado-a-lado visual (quadros; o juízo final é do teste vivo E8)

Pasta: `redesenho-fase1/medicao_fase3/quadros/` (montagens
`_inteiro.png` 2560×480 e `_olhos.png` recorte 2×). Ordem das colunas
**sempre: original | transplante | warp | overlay**, salvo indicação.
Gravações (mp4 640×480, 0 descartados): `redesenho-fase1/medicao_fase3/gravacoes.json`
+ 2 com lente Real. Quadros: v02 f100/f200, v04 f100/f150, v05
f10/f100/f200, v06 f100/f200, v07 f65/f100/f200.

O que se vê, sem exagerar:

1. **A lente Marrom (padrão) é o defeito visual dominante.** Com
   `cor_iris=Marrom` (padrão do programa), o transplante E o overlay
   desenham íris **laranja/âmbar, planas, de disco perfeito**
   (`v02_olhando_tela_f100_orig_TA_warp_overlay_olhos.png`,
   `v02_olhando_tela_f200_orig_TA_warp_overlay_olhos.png`,
   `v06_oculos_luz_fraca_f200_orig_TA_warp_overlay_olhos.png`) —
   o warp, sem tint, mantém a cor natural. Com `cor_iris=Real` o
   transplante mostra a **textura real da íris, cinzenta-azulada,
   a olhar para a câmara** (`v02_olhando_tela_f100_orig_TA-marrom_TA-real_olhos.png`,
   `v06_oculos_luz_fraca_f100_orig_TA-marrom_TA-real_olhos.png`) —
   no v02 é o melhor dos quatro modos nesse quadro. A cor-match
   on/off não se distingue
   (`v02_olhando_tela_f100_orig_TA_Tcoroff_olhos.png` — as duas
   colunas TA são idênticas). **O laranja não vem da cor-match nem
   da fonte — vem da lente.** Ver Decisão necessária 1.
2. **v06 f100 — olho semi-fechado:** o original mostra o olho a
   olhar para baixo, quase fechado, atrás dos óculos; o transplante
   (TA e TA-real) desenha o disco **a flutuar sobre a pálpebra**
   (`v06_oculos_luz_fraca_f100_orig_TA_warp_overlay_olhos.png`,
   `v06_oculos_luz_fraca_f100_orig_TA-marrom_TA-real_olhos.png`) —
   o gate G1 (olho aberto, métrica 90°/85°) deixa passar um olho
   que à vista está quase fechado, e o `expandir_baixo`
   (expandEyes) alarga a máscara onde a pálpebra está fechada
   (Q11 do desenho — a medição diz que o alargamento prejudica
   aqui). O warp no mesmo quadro não tem este problema (move
   píxeis, não desenha disco). Ver Decisão necessária 4.
3. **v07 perfil — o disco flutua sobre os óculos.** Em perfil o
   transplante desenha **dois discos laranja**: um pequeno no bordo
   do rosto e outro **sobre a lente dos óculos** — o olho afastado,
   tapado, tem landmarks e o gate deixa-o passar
   (`v07_lado_oculos_f100_orig_TA_TB_olhos.png`,
   `v07_lado_oculos_f65_orig_TA_warp_overlay_olhos.png`). A 0,40
   isto aparece em 12,4% dos quadros; a 0,60 apareceria em 56,8%.
   É o argumento visual contra o 0,60 — e a prova de que falta o
   modelo elíptico + deteção de olho tapado. Ver Decisão 2.
4. **v04/v05 — rostos pequenos: o efeito é subtil ou invisível.**
   No v04 (rosto 118 px) os 4 modos parecem iguais a f100/f150 —
   o disco tem ~5 px de raio e move-se poucos píxeis. No v05 (rosto
   55 px) TA, TB e original são indistinguíveis a f10/f100/f200 —
   o disco de ~3 px não se vê. É por isto que o piso 2,0/3,0 não
   foi adoptado: o ganho de correção % não se traduz em imagem.
5. **Fonte nativo vs trabalho: indistinguível.**
   (`v02_olhando_tela_f100_orig_TA-nat_Ttrab_olhos.png`,
   `v06_oculos_luz_fraca_f100_orig_TA-nat_Ttrab_olhos.png` — as
   duas colunas TA são idênticas, mesmo a 15 px de raio.) O desenho
   D-01 previa que o nativo distinguisse o transplante do overlay;
   à resolução de trabalho 640×480 não distingue — ver §4.
6. **Sem costura visível a s=3** nos quadros inspeccionados
   (TA-real v02 f100: a fronteira íris/esclera não mostra rebordo);
   sem glint duplicado visível (o glint sintético é um ponto
   discreto); sem tremor avaliável em quadros fixos (o vídeo
   corrido mostra-se no E8). O contorno verde do rosto aparece em
   todas as gravações (é o `contorno_rosto` do programa, não um
   artefacto do transplante).

### 7. Critérios A1–A10 do desenho (§7)

| # | Critério | Veredicto |
|---|---|---|
| A1 | Deteção ≤ 2 pp vs warp | **PASSA** (máx. 1,7 pp, ruído) |
| A2 | Correcção ≥ warp | **NÃO PASSA** (v03 0, v05 0, v07 12,4 vs 92,8/95,2/100) |
| A3 | ms média < 33 e p90 < 33 (total) | **PARCIAL** — média passa (14,6–28,1; v06 cal. 33,4 marginal); p90 não passa em nenhum modo (49,7–57,3), incluindo desligado |
| A4 | Custo do transplante ≤ 5 ms | **PARCIAL** — corrigir inteiro v06 7,33 ms de média / 5,73 de mediana (outra corrida 5,73 de média — variância); overlay 6,40 e warp 7,63 no mesmo vídeo; ramo acrescenta ~0,5–0,9 ms ao overlay, dentro do ruído entre corridas |
| A5 | Memória ≤ 1 GB | **PASSA** (158–165 MiB) |
| A6 | Testes unitários da geometria | **PASSA** (71 testes; halo s=2..6, teto 0,35×, máscara 9 pts, clamp, gates) |
| A7 | test + clippy + build limpos | **PASSA** (71/71; clippy RC 0 sem avisos novos; build RC 0) |
| A8 | Lado-a-lado vs warp | **FEITO** — 23 montagens; juízo final do Silvio + E8 |
| A9 | Taxa de gate registada | **FEITO** (§3, tabela por motivo) |
| A10 | Teste vivo E8 | **CONTINUA DEVIDO** |

### 8. Perguntas do desenho (§8) — o que esta fase fechou

- **Q3/M1 (estabilidade do raio):** o raio é estável por vídeo
  (v02 p10–p90 6,8–7,4 px; v06 14,0–18,3 px) — o One Euro não foi
  afinado porque o raio não treme nestes vídeos; o G3 (salto do
  centro) é que aparece no v04 (87 gates).
- **Q6/M7 (íris elíptica):** confirmado que é preciso — v07
  desacordo mediano 63%; o disco circular flutua sobre os óculos.
  Modelo elíptico NÃO implementado (fora desta fase) — ver Decisão 2.
- **Q11 (expandEyes):** a medição mostra que o alargamento
  prejudica o transplante no olho semi-fechado (v06 f100) — ver
  Decisão 4.
- **Q4 (glint):** sem evidência de problema nos quadros (glint
  sintético discreto, sem duplicado visível); a física do glint
  continua por validar com luz lateral no E8.
- **Q1/Q2 (esclera/íris cortada):** sem artefactos visíveis de
  esclera nos quadros inspeccionados; o caso do olho semi-aberto é
  o do v06 f100 (disco sobre a pálpebra — é o problema do gate,
  não da amostragem).
- **Q12 (feather):** smoothstep a s=3 sem costura visível; Poisson
  continua adiado (gatilho não disparou).
- **Q18 (escala/resolução):** amostragem nativa vs trabalho
  indistinguível a 640×480; a resolução óptima de renderização
  (96×64 vs 128×64) continua por medir — a 640×480 não se distingue.
- **Q19 (custo):** respondido no §2/§5 — a correção cabe no
  orçamento; o p90 total é dominado por outro passo do loop.
- **M5 (constantes One Euro):** por afinar — não houve tremor que
  o justificasse nestes vídeos; ficam os valores canónicos.
- **M8 (`pular` 0 vs 1):** sonda feita — v02 transplante com
  `pular=0`: média 19,2 ms, p90 50,8 ms (vs 15,0/28,5 com pular=1
  na verificação e 19,8/51,4 no lote): o p90 NÃO é a cadência da
  deteção (refutado); comparação sistemática 0 vs 1 continua por
  fazer.

## Não testado e motivo

- **Teste vivo no PC do Tony (E8):** continua devido — não há
  Windows/webcam neste servidor. Todos os números desta fase são
  desta VM (Linux, 4 vCPU, ~8 GB RAM) e os do Tony são os decisivos.
  O lado-a-lado aqui produzido é o material para o juízo visual;
  o juízo final é do Silvio no E8.
- **Modelo elíptico da íris (rx ≠ ry):** NÃO implementado — fora
  do âmbito desta fase por ordem da tarefa; registado como
  recomendação com números (§3, Decisão 2).
- **Timer próprio do ramo do transplante (D3 L8):** não construído
  — a bateria mede o `corrigir` inteiro; o custo do ramo é estimado
  pelo delta vs overlay (≤ 0,6 ms). Se o A4 exigir o número isolado,
  é trabalho de instrumentação, não de medição.
- **`cargo check` no perfil dev:** não re-corrido nesta fase; a
  falha por falta de `libclang` (build script do `v4l2-sys-mit`)
  registada na Fase 2 mantém-se como conhecida; o perfil release —
  o que interessa — está limpo.
- **Poisson, MI-GAN/LaMa, quadro dador, DirectML:** gatilhos não
  dispararam / fora de âmbito (ver §6 e §8 do desenho).
- **Sliders/checkboxes próprios do transplante na UI:** não
  adicionados (só rádio + tecla V, da Fase 2); os 7 campos (incl.
  os 2 novos) editam-se via `config.json`.
- **v01 ao vivo:** a deteção real é 1,6% — o vídeo não serve para
  medir correção em nenhum modo; o dump continua curto (60 quadros).

## Problemas

1. **A primeira tentativa de gravações (1920) descartou quadros.**
   Com `gravacao_1920=true` (1920×990) o encoder não acompanha o
   loop (~15 ms/quadro): a fila de 60 enche e o gravador descarta —
   v02: 148 escritos / 247 descartados; v06: 196/298. O mp4 fica
   incompleto e o índice do quadro perde-se. As 7 gravações dessa
   tentativa (`2026-12-08-01-45-41-PVLNX.mp4`,
   `01-46-03-E8U55`, `01-46-30-U3BA1`, `01-47-00-2VF05`,
   `01-47-27-5FZU2`, `01-47-53-8XX8J`, `01-48-20-9YHN4`, em
   `~/Videos/ContatoVisual/Gravacoes/`) são **inutilizáveis** para
   lado-a-lado e não foram usadas. Resolvido com
   `gravacao_1920=false` (640×480): 0 descartados em todas as 22
   gravações usadas (395/395, 494/494, 499/499 escritos).
2. **A corrida de verificação do v01 foi contaminada.** A primeira
   corrida calibrada (v01: ms 45,2) correu enquanto eu corria
   `clippy` em paralelo — carga concorrente na VM. O valor não é
   comparável com o lote de 28; o `ms relógio` (32,8) é o número
   menos sensível. Registado, não escondido.
3. **O p90 total é ruidoso entre corridas** (transplante calibrado:
   28,5–65,7 ms no mesmo vídeo/modo em dias diferentes; lote de 28:
   49,7–57,3). É sensível à carga da máquina; a média por relógio
   é o número estável (22,3–32,9). Não se deve ler o p90 de uma só
   corrida como propriedade do modo.
4. **O binário final tem md5 diferente do da verificação**
   (`d9ec9c82…` vs `16032d82…`) por duas edições só de comentários
   de documentação depois das corridas; o comportamento é idêntico.
   A diferença de md5 entre rebuilds só de comentários fica
   registada como ruído de build, não como mudança de código.
5. **Avisos do clippy:** 85 no total, todos pré-existentes nas
   categorias da Fase 2 (parênteses em `correcao.rs`, `too_many_arguments`,
   `needless_range_loop` nas baterias antigas, `virtualcam` não usada,
   doc Lazy em `config.rs`/`contato.rs`). Zero avisos novos: os dois
   que as minhas mudanças introduziram (`doc_lazy_continuation` nos
   comentários dos limiares; `needless_range_loop` no diagnóstico)
   foram corrigidos.
6. **Ambiente:** `libGLESv2.so.2`/`libEGL.so.1` (Mesa) continuam
   presentes — não foi preciso reinstalar nesta fase. `cargo` não
   está no PATH do shell (`~/.cargo/bin` tem de ser adicionado).

## Decisão necessária (do Silvio)

1. **Lente no transplante — a decisão visual nº 1.** Com
   `cor_iris=Marrom` (padrão) o transplante desenha íris laranja
   planas e o objetivo do Path A (textura REAL) perde-se; com
   `Real` o transplante é natural e é o melhor modo no v02 f100.
   Opções: (a) **o transplante usa a íris real por defeito** (a
   lente só se aplica por escolha explícita do utilizador) —
   recomendação desta medição; (b) manter a paridade total (lente
   sempre, laranja como o overlay); (c) reduzir o peso do tint no
   transplante. Prova: `v02_olhando_tela_f100_orig_TA-marrom_TA-real_olhos.png`
   e `v06_oculos_luz_fraca_f100_orig_TA-marrom_TA-real_olhos.png`.
2. **Modelo elíptico da íris (v07/perfil).** Manter G2 = 0,40
   (recomendado) ou autorizar o modelo elíptico (rx ≠ ry a partir
   dos dois diâmetros) como trabalho próprio? Números: desacordo
   mediano no v07 63%; a 0,60 a correção sobe para 56,8% mas o disco
   flutua sobre os óculos; a 0,40 fica 12,4%. Sem elipse, o teto do
   v07 é ~57% com artefacto — com elipse, por medir.
3. **Piso G7 abaixo de 4,0 (v05).** Manter 4,0 (recomendado) ou
   baixar para 2,0/3,0? Números: 83,4% a 2,0 no v05, mas o disco de
   ~3 px é invisível no lado-a-lado. O ganho é número sem imagem.
4. **Olho semi-fechado + `expandEyes` (v06 f100).** O gate G1 deixa
   passar um olho quase fechado e o disco flutua sobre a pálpebra.
   Opções: (a) endurecer o G1 para o transplante; (b) desligar o
   `expandir_baixo` no modo transplante (Q11); (c) aceitar como
   está (o temporizador Semi alterna e o E8 decide). Prova:
   `v06_oculos_luz_fraca_f100_orig_TA-marrom_TA-real_olhos.png`.
5. **Paredes seguintes (não desta fase):** `diam_fracao` 0,25–0,55
   bloqueia 50% dos olhos no v06 e 52% no v03 — calibrar a faixa
   ou rever a medida? G3 (salto do centro) bloqueia 87 olhos no
   v04 — calibrar `SALTO_CENTRO_MAX_FRACAO` (0,25)? Flag de perfil
   própria `transplante_perfil` (Fase 2, item 3 — continua aberta)?
6. **A2 continua por fechar.** O transplante calibrado fica
   0%/0%/12,4% no v03/v05/v07 contra 92,8%/95,2%/100% do warp. O
   alvo de correção % por vídeo continua por fixar pelo Silvio —
   com os números desta fase, o teto sem modelo elíptico e sem
   revisão do `diam_fracao`/G3 é v03 ~35%, v05 ~85% (invisível),
   v07 ~57% (com artefacto).

## Ficheiros desta fase

- Relatório (este): `teste-03/redesenho-fase1/RELATORIO_FASE3_MEDICAO.md`
- Código (só config + harness): `contato-visual/src/config.rs`
  (2 campos novos), `contato-visual/src/transplante.rs`
  (`LimiaresGate`, padrões 4,0/0,40, teste novo),
  `contato-visual/src/correcao.rs` (cópia em `atualizar_config`),
  `contato-visual/tests/correcao_bateria_*.rs` (timing + variantes
  por env), `contato-visual/tests/diagnostico_transplante_gates.rs`
  (novo), `contato-visual/tests/unidades.rs` (padrões novos).
- Medição: `contato-visual/medir_7_videos_4_modos_fase3.py`,
  `contato-visual/gravar_lado_a_lado_fase3.py`,
  `contato-visual/montar_lado_a_lado_fase3.py`,
  `redesenho-fase1/medicao_fase3/baterias_ab.log`,
  `redesenho-fase1/medicao_fase3/baterias_outros_modos.log`,
  `redesenho-fase1/medicao_fase3/resumo_binario.json`,
  `redesenho-fase1/medicao_fase3/resumo_binario_transplante.json`,
  `redesenho-fase1/medicao_fase3/binario_runs.log`,
  `redesenho-fase1/medicao_fase3/binario_runs_cal.log`,
  `redesenho-fase1/medicao_fase3/gravacoes.json`,
  `redesenho-fase1/medicao_fase3/quadros/` (46 PNGs + `montagens.json`).
- Gravações: `~/Videos/ContatoVisual/Gravacoes/` — 22 mp4 usados
  (ver `gravacoes.json`) + 7 da primeira tentativa (inutilizáveis,
  § Problemas 1).

## Fontes

- Desenho: `teste-03/RELATORIO_REDESENHO_FASE1.md` (§7 A1–A10, §8).
- Implementação: `teste-03/redesenho-fase1/RELATORIO_FASE2_IMPLEMENTACAO.md`.
- Dumps: `teste-03/poc/resultados/landmarks_v0{1..7}_*.bin` (+ gémeos Python).
- Vídeos: `repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos/v0{1..7}_*.mp4`.
- Medição anterior (M1, 2026-12-05): `contato-visual/medicao_fase3/resumo_medicao.json`
  (warp/geométrico/overlay com o binário pré-Fase 2 — os números desta
  fase re-medem tudo com o binário atual e não reutilizam os de M1).
