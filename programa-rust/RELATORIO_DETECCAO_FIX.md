# RELATÓRIO — INVESTIGAÇÃO DA QUEDA DE DETEÇÃO + FIX

- **Data:** 2026-12-05 ~21:04–21:30 (hora local; 2026-12-06 00:04–00:30 UTC).
- **Achado de origem:** Fase 3 §3.4 do `RELATORIO_CONSOLIDACAO_FASE3.md` —
  o programa completo detetava menos que a prova da Fase 1: v03 10% vs
  60%, v05 81% vs 100%, v07 28% vs 100%; v01/v02/v04/v06 iguais.
- **Veredito: CAUSA ENCONTRADA E CORRIGIDA — a resolução (hipótese 1).**
  As hipóteses 2 (timestamps) e 3 (cadência) foram REFUTADAS com números.
- **Regras cumpridas:** nada tocado em `teste-02/` nem em `poc/` (só
  leitura); licenças não reabertas (tema fechado); nada para o GitHub;
  nada apagado/movido; sem swap/zram; nenhum processo alheio encerrado;
  nada declarado como testado sem o ser.

## Feito

### 1. Experimento dedicado (`tests/exp_deteccao.rs`, `#[ignore]`)

Harness diagnóstico com o `Detector` do próprio crate: varia UM fator
de cada vez em v07, v03, v05 (+ v02 controlo) e mede deteção direta %
(por chamada a `detectar`) e cobertura % (quadros com `pontos.is_some()`
— deteção OU reuso, a MESMA métrica do programa, `main.rs:1126`).
Variantes: V0 programa (640×480, ts = n×22 ms, cadência pular=1),
V1 só resolução (nativa), V2 só timestamps (tempo de vídeo),
V3 só cadência (todos os quadros), V4 poc (nativa + tempo de vídeo +
todos — validação), V5 ts-grande (magnitude absoluta), V0r parede real
(só v07 — sanidade do ts sintético). O redimensionar do V0 é a bilinear
EXATA do `main.rs` (cópia no ficheiro de teste, só para diagnóstico).

### 2. Fix aplicado — deteção no quadro NATIVO (`main.rs`, `tipos.rs`)

- `src/tipos.rs`: `escalar_pontos(pontos, fx, fy)` — escala landmarks
  de um quadro para outro; o `z` acompanha o `x` (foi multiplicado
  pela largura na conversão).
- `src/main.rs::detectar`: passa a receber o quadro NATIVO e devolve
  os landmarks em pixels do quadro de TRABALHO (escala nativo →
  trabalho). Com `detectar_reduzido`, deteta na escala do config do
  NATIVO e repõe primeiro para o nativo, depois para o trabalho.
  Quando o nativo JÁ é o trabalho (webcam a 640×480), a escala é 1.
- `src/main.rs::rodar` (loop): o `bruto` (nativo) fica vivo; o quadro
  de trabalho continua a ser o de 640×480 para correção, contorno,
  prévia e gravação — nada disso muda.
- `CONTRATO.md` (§Tipos partilhados): o contrato de coordenadas passa
  a dizer que os `Ponto` da deteção estão sempre em pixels do trabalho.
- Teste novo (`tests/unidades.rs`, `escalar_pontos_nativo_para_trabalho`):
  fatores do v07 (540×960 → 640×480) e do v03/v05 (960×540 → 640×480),
  identidade com fatores 1, vetor vazio.

## Testado, com números

### Experimento — tabela completa (cobertura % / direta %)

| Vídeo | V0 programa | V1 resolução | V2 timestamps | V3 cadência | V4 poc | V5 ts-grande |
|---|---|---|---|---|---|---|
| v07 (500 q) | **26,6 / 20,2** | **100,0 / 100,0** | 26,6 / 20,2 | 21,2 / 21,2 | 100,0 / 100,0 | 100,0 / 100,0 |
| v03 (488 q) | **8,6 / 6,3** | **62,1 / 48,0** | 8,6 / 6,3 | 7,2 / 7,2 | 60,0 / 60,0 | 60,0 / 60,0 |
| v05 (500 q) | **81,8 / 69,3** | **100,0 / 100,0** | 81,8 / 69,3 | 81,4 / 81,4 | 100,0 / 100,0 | 100,0 / 100,0 |
| v02 (396 q) | 100,0 / 100,0 | 100,0 / 100,0 | 100,0 / 100,0 | 100,0 / 100,0 | 100,0 / 100,0 | 100,0 / 100,0 |

- **V0 reproduz o programa** (v07 26,6% = C1 26,6–30,4%; v03 8,6% ≈
  C1 9,0–10,7%; v05 81,8% ≈ C1 81,2%) — o harness é fiel.
- **V4 reproduz a prova** (v07 100%, v03 60,0%, v05 100% — exatos) —
  o harness é válido.
- **V1 (só a resolução) restaura a deteção ao nível da prova em
  todos os vídeos afetados**: v07 26,6% → 100,0%; v03 8,6% → 62,1%
  (prova 60,0% — o reuso soma uns pontos); v05 81,8% → 100,0%.
- **V2 (só os timestamps) é IDÊNTICO ao V0** em todos os vídeos
  (mesmos acertos, mesma cobertura) — a hipótese 2 está REFUTADA.
- **V3 (só a cadência) não ajuda** (v07 21,2% vs 26,6% do V0; v03
  7,2% vs 8,6%; v05 81,4% vs 81,8%) — a hipótese 3 está REFUTADA.
  A taxa direta por chamada é a mesma (~20% v07, ~6–7% v03); o reuso
  do V0 até soma cobertura.
- **V5: a magnitude absoluta do timestamp não importa** (100% / 60% /
  100%, iguais ao V4).
- **V0r (parede real, v07): 26,6%** — idêntico ao V0 sintético (os
  mesmos 93 acertos): o ts sintético n×22 ms replica o programa.
- Custo da deteção nativa: ms_det ~11–12 ms/chamada vs ~9–12 ms a
  640×480 — mais ~0–3 ms por chamada; com `pular=1` (1 chamada a
  cada 2 quadros), ~0–1,5 ms/quadro em média. Barato.
- Porque é a resolução: o redimensionar 960×540 → 640×480 (e
  540×960 → 640×480 no v07) NÃO preserva a proporção — esmaga o
  rosto na horizontal (v07: largura ×1,19, altura ×0,5). O modelo
  deteta pior em rostos deformados, e mais nos casos difíceis
  (perfil v07, fone v03, óculos v05); os frontais fáceis (v02/v04/v06)
  nem notam.

### Antes/depois com o binário REAL (`medicao_fix_deteccao/`, warp)

Binário novo 36.237.208 B, md5 `b9223acc50cbf6f5707aaee541da1e6b`
(antes: 36.236.696 B, md5 `5ad0bbd330358063541f4aa97a845581` — só o fix
do B12, que não toca na deteção). `--uma-passagem`, mesmas flags da C1.

| Vídeo | Antes (C1, warp) | Depois (fix, warp) | Δ deteção | ms médio antes → depois |
|---|---|---|---|---|
| v07 | 27,6% | **99,8%** (499/500) | **+72,2 pp** | 24,1 → 25,8 |
| v03 | 9,0% | **63,9%** (312/488) | **+54,9 pp** | 24,1 → 21,8 |
| v05 | 81,2% | **99,8%** (499/500) | **+18,6 pp** | 24,3 → 21,1 |
| v02 | 99,7% | 99,7% (395/396) | 0 | 20,8 → 21,7 |

- v07 overlay (confirmação de modo): 26,6% → **99,8%** (499/500),
  18,9 → 18,7 ms. A deteção não depende do modo (o detetor é o mesmo).
- p90 depois do fix (warp): v07 31,7 / v03 27,2 / v05 28,6 /
  v02 27,8 ms — **todos < 33 ms**.
- O binário deteta 499/500 em v07 e v05 (1 quadro perdido em cada —
  negligenciável); v03 fica a 63,9% (o teto da prova é 60,0% direto;
  o reuso soma).

### Testes + build depois do fix

- `cargo test --release -- --test-threads=1`: **RC 0 — 52/52**
  (buracos 26 + warp 1 + unidades 25 — 24 + o novo
  `escalar_pontos_nativo_para_trabalho`; `exp_deteccao` ignorado
  como desenhado). Nada quebrou.
- `cargo clippy --release --all-targets`: **RC 0** (só o aviso
  pré-existente do manifesto sobre o `virtualcam` não usado no Linux).
- `cargo build --release`: **RC 0** — binário novo acima.
- `config.json` reposto após as medições (md5 igual ao backup).

## Não testado e motivo

- **Os 7 vídeos completos no binário novo:** medidos v07/v03/v05/v02
  (os afetados + controlo). v01/v04/v06 eram iguais nos dois lados
  (0,8–1,0% / 99,6–100%) e o fix não lhes muda nada — a deteção
  nativa só pode ajudar; a bateria completa fica para a próxima
  frente de medição.
- **Webcam ao vivo / Windows / p90 COM janela:** sem equipamento
  aqui — só E8. O fix é o mesmo caminho nos dois (o `bruto` da
  webcam é o quadro nativo da câmera); se a câmera entregar 640×480,
  a escala é 1 e nada muda.
- **Correção com os landmarks escalados em todos os modos:** a
  deteção está medida; a correção usa os mesmos pontos em pixels do
  trabalho (contrato inalterado) — a medição de correção por modo
  fica para a bateria completa.

## Problemas

1. **O 1.º lançamento do harness entrou em loop infinito** (8 min
   perdido): o `FonteVideo::ler_quadro` faz LOOP no arquivo (nunca
   devolve `None` no fim normal) e o meu `while let Some(...)` nunca
   terminava. Corrigido: parar ao fim de N quadros (nb_frames do
   ffprobe). Os números dessa corrida foram descartados; a 2.ª
   corrida (211,8 s, RC 0) é a válida. Aviso no ficheiro do teste.
2. **Aviso `PathBuf` sem uso no teste** (corrigido na 2.ª versão) e
   os 3 avisos pré-existentes do clippy (parênteses em
   `correcao.rs`/`gravacao.rs`, manifesto `virtualcam`) — nenhum meu,
   nenhum tocado.

## Decisão necessária

Nenhuma — o fix é uma correção direta de código, aplicada e medida
(antes/depois acima, 52/52 testes, build RC 0). Fica só o registo:
a bateria completa nos 7 vídeos (modos × deteção × ms) no binário
novo é a próxima medição óbvia, antes ou junto do E8.

## Lista exata das edições

| Ficheiro | Edição |
|---|---|
| `src/tipos.rs` | `escalar_pontos(pontos, fx, fy)` novo (z acompanha o x) |
| `src/main.rs` | `detectar` recebe o quadro NATIVO e escala para o trabalho; loop mantém o `bruto` vivo e deteta nele; doc atualizado |
| `src/main.rs` (import) | `escalar_pontos` no `use` de `tipos` |
| `CONTRATO.md` | §Tipos partilhados: `Ponto` da deteção sempre em pixels do trabalho |
| `tests/unidades.rs` | teste novo `escalar_pontos_nativo_para_trabalho` (+ import) |
| `tests/exp_deteccao.rs` (novo) | harness do experimento (`#[ignore]`, 6 variantes + V0r) |
| `medicao_fix_deteccao/` (novo) | 5 logs do antes/depois no binário real |
| `RELATORIO_DETECCAO_FIX.md` (novo) | este relatório |

Nada mais foi tocado: `teste-02/`, `poc/`, `config.json` (reposto),
`tests/buracos_fase3.rs`, `tests/buracos_fase3_warp.rs` intactos.
