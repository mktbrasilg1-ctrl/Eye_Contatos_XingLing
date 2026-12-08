# RELATÓRIO — FASE 2: IMPLEMENTAÇÃO DO PATH A (TRANSPLANTE DE ÍRIS)

Data: 2026-12-08 (sessão ~00:30–01:20 -03). Base: desenho da Fase 1
(`RELATORIO_REDESENHO_FASE1.md`, D-01–D-14) + mapa de código
(`redesenho-fase1/MAPA_CODIGO_RUST.md`, E1–E6, L1–L9). Programa:
`teste-03/contato-visual/`.

Binário novo: `target/release/contato_visual` — **36.244.048 B,
md5 `b96a56a94a87248421ab3ccf024ff932`** (baseline: 36.239.096 B,
md5 `165ca6126df241d13b9c3b935169d8ae`).

## Feito

- **Novo `src/transplante.rs` (~1400 linhas incl. testes)**, registado em
  `lib.rs`. Por olho e por frame: centro + raio da íris a partir dos 5
  landmarks (468–477); amostragem da textura REAL da íris; re-renderização
  centrada a olhar para a câmera; área vacada = esclera amostrada (mediana)
  + difusão leve nossa tipo Telea (3 passos); recorte pela máscara da
  pálpebra de 9 pontos; feather smoothstep na largura do halo
  `w × (0,25 + 0,25 × (s−2))`, s 2–6, padrão 3; gating conservador G1–G7
  (passa o original, nunca congela olho aberto antigo); glint separado antes
  de amostrar (3 canais ≥ 235 → cor robusta τ_iris) e redesenhado sintético;
  One Euro só sobre centro + raio (1,0 Hz / 0,007 / 1,0); herda pupila
  0,5–1,2×, fade 0,5 s, lentes e temporizador Semi.
- **D-01 opção C (L2):** `corrigir` virou wrapper que delega em
  `corrigir_com_fonte_nativa(quadro, p, tempo, nativo: Option<(&Quadro, &[Ponto])>)`
  (assinatura de 3 args preservada). O transplante extrai o crop em
  coordenadas nativas e amostra daí; composição no quadro de trabalho.
  Fallback para o trabalho quando o nativo falta. Fonte por config
  `transplante_fonte`, defeito `"nativo"`.
- **Integração E1–E6:** `Modo::TransplanteIris` (serde `"transplante_iris"`);
  5 campos novos de config (`transplante_fonte`, `transplante_sensibilidade`,
  `transplante_one_euro`, `transplante_cor_match`, `transplante_doador=false`
  v2) com cópia em `Corretor::atualizar_config`; ramo novo no dispatch de
  `corrigir`; rádio `"Transplante de íris (V)"` na secção "Contato" + tecla V
  a 5 elementos; CLI `--modo transplante`/`transplante_iris`; contadores
  `vezes_transplante`, `vezes_transplante_gate` e, nesta fase,
  `vezes_transplante_gate_motivos: [u64; 7]` (G1/G2/G3/G4/G5oc/G5re/G7) em
  `Estatisticas`; `pontos_nativos` guardados em `main.rs` antes de escalar.
- **Bateria nova `tests/correcao_bateria_transplante.rs`:** espelho da do
  overlay, mas com a fonte nativa D-01 (gradiente na resolução do dump +
  landmarks nativos). Imprime por vídeo detetados/corrigindo%/aviso/
  transplante/gate/motivos.
- **Resíduo inerte intocado:** `inferir_redesenho`/`meu_modelo.onnx` não
  foram tocados; o nome "redesenho" não foi reutilizado.
- **Dois bugs encontrados pela bateria e corrigidos nesta fase:**
  - **F2-1 — piso de força 0,05:** `desenhar_transplante` recusava
    `forca < 0,05` como `NaoAplicavel` (sem contar), 10× acima do
    `FORCA_MINIMA` (0,005) do dispatch. O modo ficava mudo nos vídeos em
    que o olhar anda perto do centro (v03/v07: 0% aplicado, 0 gates).
    Removido; o `alfa` também deixou de ser gate (é fator de mistura na
    composição, como no overlay).
  - **F2-2 — sem equivalente do `overlay_perfil`:** a `trava_geral` zera a
    força quando a cabeça vira, e o overlay corrige nesses quadros com o
    fallback a 0,7 (v03: 408, v06: 338, v07: 970 desenhos) — o transplante
    não tinha nada e ficava a 0%. Adicionado o mesmo ramo para o
    transplante (força 0,7, alfa 1,0, mesmas condições, mesmo flag
    `overlay_perfil`); o gate G1–G7 continua a correr lá dentro. G4 é
    sobre o OLHAR, não sobre a cabeça, por isso não disparava aqui.

## Testado, com números

Comandos (sempre `CARGO_BUILD_JOBS=1`, `ORT_DYLIB_PATH` para o
`libonnxruntime.so.1.32.0`):

| Verificação | Resultado |
|---|---|
| `cargo check --release --all-targets` | RC 0 (só avisos pré-existentes) |
| `cargo clippy --release --all-targets` | **RC 0, 0 avisos nas regiões novas/alteradas** |
| `cargo test --release -- --test-threads=1` | **69 passed, 0 failed**, 3 ignored (pré-existentes) |
| `cargo build --release` | RC 0 — 36.244.048 B, md5 `b96a56a94a87248421ab3ccf024ff932` |
| Teste de fumo (v02, 30 quadros) | RC 0, deteção 100%, **18,2 ms/quadro médio, p90 24,3 ms** |

Testes: 57 antigos + 12 novos = **69** (10 unitários em `transplante.rs`,
1 bateria, 1 em `unidades.rs` — `config_transplante_padroes_e_modo_serde`).
Os 3 ignored são os de sempre (`bench_resize`, `diagnostico_v06`,
`exp_deteccao`).

**Bateria do transplante (primeira medição, 7 vídeos, dumps da Fase 1):**

| vídeo | detetados | corrigindo% | aplicados | gates | motivos G1/G2/G3/G4/G5oc/G5re/G7 |
|---|---|---|---|---|---|
| v01 | 0/60 | 0% | 0 | 0 | — |
| v02 | 396/396 | **100%** | 792 | 0 | — |
| v03 | 293/488 | 0% | 0 | 408 | G7 408 |
| v04 | 277/277 | 0% | 0 | 498 | G7 482, G1 16 |
| v05 | 500/500 | 0% | 0 | 935 | G7 921, G1 14 |
| v06 | 495/495 | **73,3%** | 363 | 595 | G2 589, G3 5, G1 1 |
| v07 | 500/500 | **6,8%** | 34 | 962 | G2 955, G3 7 |

Referência nos mesmos dumps (overlay): v02 100%, v03 92,8%, v04 90,6%,
v05 96,8%, v06 97,0%, v07 99,6% — quase tudo via `overlay_perfil` (0,7).

**Porque é que os gates disparam (diagnóstico medido nos dumps, não
adivinhado):** raio mediano da íris em trabalho — v02 7,1 px, v03 2,7 px,
v04 5,5 px, v05 2,7 px, v06 15,3 px, v07 9,8 px; largura mediana do rosto
em trabalho — v02 151 px, v03 81 px, v04 118 px, v05 55 px, v06 388 px,
v07 416 px. Ou seja: **G7** (raio < 6 px) dispara porque v03/v05 têm o
rosto mesmo pequeno (55–81 px) e v04 fica a 0,5 px do piso; **G2**
(desacordo dos diâmetros > 25%) dispara em v07 (mediana 63% — em perfil
a íris é uma elipse, não um disco) e v06 (mediana 28% — pouca luz +
óculos). O gate está a fazer o que o desenho manda (D-05, conservador);
os limiares é que não foram calibrados para estes vídeos — isso é da
Fase 3, não foi afinado às cegas aqui.

Notas de leitura: v01 tem só 60 quadros no dump e 0 deteções em TODAS as
baterias (limitação pré-existente do dump). A coluna `aviso` é
`rosto_pequeno_bruto && !corrigiu` — os 100% de v03/v05 são consequência
dos 0% corrigidos, não a causa.

## Não testado e motivo

- **Teste vivo no PC do Tony (E8):** continua devido — não há Windows/
  webcam neste servidor. O fumo acima é Linux, sem janela (winit sem
  DISPLAY) e sem câmera virtual (só Windows/v4l2loopback).
- **Lado-a-lado visual vs warp/overlay:** a bateria mede aplicação/gate,
  não qualidade da imagem. É da Fase 3 (critério A6).
- **ms/frame só do transplante, pico de memória, varrimento do halo
  (s=2..6), cor-match on/off, fonte nativa vs trabalho:** não medidos —
  são da Fase 3 (ver abaixo).
- **`cargo check` no perfil dev:** falha no build script do
  `v4l2-sys-mit` (bindgen precisa de `libclang`, que não existe neste
  servidor). O perfil release — o que interessa — usa os artefactos em
  cache e está limpo. Não é bloqueio.
- **Sliders/checkboxes próprios do transplante na UI:** não foram
  adicionados (só rádio + tecla V); os 5 campos editam-se via
  `config.json`. Seguimento da Fase 3.

## Problemas

- **Ambiente do servidor:** o detetor MediaPipe não carregava —
  `libGLESv2.so.2` e `libEGL.so.1` em falta. Tentativa com symlinks para
  as libs do Chromium (`/opt/meta-chromium`) falhou (stub sem símbolos:
  `undefined symbol: glBindBuffer`); resolvido com
  `apt-get install -y libegl1 libgles2` (Mesa). Os symlinks de `/tmp/gles`
  foram removidos. Isto é ambiente, não código — o programa no Windows
  não precisa disto.
- **Avisos do clippy/check:** os ~90 avisos restantes são todos
  pré-existentes em código não tocado (parênteses em `correcao.rs`/
  `gravacao.rs`, `too_many_arguments`, `needless_range_loop` nas outras
  baterias, `virtualcam` não usada, doc Lazy em `config.rs`/`contato.rs`).
  Zero avisos novos do transplante.
- **Dois bugs encontrados e corrigidos nesta fase:** F2-1 (piso 0,05) e
  F2-2 (perfil sem fallback) — ver "Feito". Sem eles, v03/v06/v07 saíam
  piores do que aqui está.

## Decisão necessária

1. **G7 (raio < 6 px em trabalho) vs rostos pequenos:** v03/v05 têm o
   rosto a 55–81 px e a íris a 2,7 px — o transplante deve trabalhar a
   essa distância (baixar o piso e/ou medir o raio no nativo, 1,5× maior)
   ou passar o original é o comportamento certo? v04 (5,5 px) fica a
   0,5 px do piso.
2. **G2 em perfil:** em v07 a íris é elipse (desacordo mediano 63%) e o
   modelo atual trata-a como disco. A Fase 3 adota um modelo elíptico
   (rx ≠ ry a partir dos dois diâmetros) ou relaxa o G2 quando a cabeça
   está travada? Sem isto, o transplante em perfil fica a ~7%.
3. **Flag de perfil:** o fallback de perfil do transplante reutiliza o
   `overlay_perfil` (um só comportamento). Quer flag própria
   (`transplante_perfil`) ou fica assim?
4. **Limiar A2:** o piso de 30% no v02 era estrutural e passou (100%).
   A Fase 3 fixa o alvo real de correção% por vídeo — o overlay faz
   90–100% nos mesmos dumps; o transplante hoje faz 100% (v02), 73%
   (v06), 7% (v07), 0% (v03–v05).

## O que a Fase 3 tem de medir (critérios A1–A10 do desenho)

Deteção% ≤ 2 pp vs warp; correção% por vídeo (com os alvos da decisão 4);
ms/frame média e p90 < 33 ms e custo isolado do transplante ≤ 5 ms/quadro;
pico de memória ≤ 1 GB; lado-a-lado visual vs warp (A6); taxa de gate por
motivo G1–G7 (já com contadores); fonte nativa vs trabalho; cor-match
on/off; halo s=2..6; `pular` 0 vs 1; e o teste vivo E8 no PC do Tony.
