# RELATÓRIO DE MEDIÇÃO — FASE 3, FRENTE M1 (7 vídeos × 3 modos)

- **Data:** 2026-12-05, bateria 22:54:41–23:15:46 UTC (19:54–20:15 -03).
- **Binário medido:** snapshot `snapshot_fase3/contato_visual`, md5
  `19fdf42ee52bb0539d1f56981531f5cc`, 36.185.784 B — o binário da CMP
  (Fase 2, `cargo build --release` SUCESSO). O snapshot foi copiado às
  22:49 UTC e o md5 dele é **idêntico no início e no fim da bateria**;
  todas as 21 corridas usaram SEMPRE essa cópia, nunca o `target/`.
- **Ordem:** medir os 7 vídeos nos 3 modos (warp / geometrico / overlay),
  sem tocar no código; só leitura em `teste-02/` e `poc/`.
- **Método (igual à CMP):** modo arquivo faz loop infinito — débito medido
  contando as passagens completas pelo vídeo através dos processos
  `ffmpeg` filhos (cada passagem = 1 ffmpeg novo); o 1.º intervalo é
  descartado (passagem parcial); morte externa após 60 s fixos;
  `ORT_DYLIB_PATH` definido em runtime. Quadros por vídeo (ffprobe):
  v01 500, v02 396, v03 488, v04 277, v05 500, v06 495, v07 500.
  Vídeos 960×540 (v07 540×960, retrato). RAM antes de cada corrida:
  453–1731 MB disponíveis (o servidor oscilou durante a bateria).

## Feito

- Snapshot do binário CMP antes de medir (md5 verificado no início e
  no fim — inalterado).
- CLI lida em `src/main.rs`: `--video CAMINHO`, `--modo warp |
  geometrico | overlay | desligado` (o banner imprime `modo geometric`,
  em inglês — cosmético, ver §Problemas).
- Bateria completa: **21 corridas** (7 vídeos × 3 modos, 60 s cada),
  com pico de RSS (VmHWM), código de saída, linhas `Lento`, troca de
  modo e banner registados por corrida.
- p90 do loop sem janela medido como **p90 das médias por passagem**
  (proxy — ver §Não testado para o limite exato).
- Deteção: verificado que o binário **não** despeja landmarks nem
  contagens no stdout (achado — ver §Testado); referência Fase 1 usada
  para comparação.
- Duas leituras de centragem calculadas nos dumps Python da Fase 1
  (todos os quadros detetados) e guardadas em script.
- Métrica de olho aberto 2D vs 3D calculada nos mesmos dumps, com
  réplica exata do experimento v1.0 (`testar_v10.py`, E-V10-1).
- Escala do `distanceBuffer` documentada (estado + o que falta).
- Nada editado em `src/`, `teste-02/` ou `poc/` (só leitura).

## Testado, com números

### 1. Débito ponta a ponta — 7 vídeos × 3 modos (sem janela)

ms/quadro médio (média das passagens cheias); `p90pass` = p90 das
médias por passagem (proxy, não o p90 por quadro); `*` = o modo warp
trocou sozinho para geométrico a meio da corrida (`auto_geometrico`,
ver §Problemas).

| Vídeo | warp ms | warp p90pass | geometrico ms | geometrico p90pass | overlay ms | overlay p90pass |
|---|---|---|---|---|---|---|
| v01_videoconferencia (500 q) | 23,6 | 24,4 | 26,8 | 30,6 | **52,4** † | 52,4 † |
| v02_olhando_tela (396 q) | 29,8 | 35,0 | 22,7 | 28,5 | 33,7 | 33,8 |
| v03_fone_tela (488 q) | 30,9 * | 34,7 | 35,8 | 43,6 | **45,3** † | 45,3 † |
| v04_telefone_tela (277 q) | 24,1 | 27,7 | 21,8 | 27,9 | 33,0 | 35,1 |
| v05_oculos_tela (500 q) | 22,7 * | 23,4 | **40,0** | 42,2 | 32,7 | 32,8 |
| v06_oculos_luz_fraca (495 q) | 32,7 * | 33,3 | 21,9 | 22,6 | 36,8 | 37,4 |
| v07_lado_oculos (500 q) | 32,5 * | 37,5 | 33,8 | 41,1 | 38,0 | 39,2 |
| **Média dos 7** | **28,0** | — | **29,0** | — | **38,8** | — |
| **Acima de 33 ms (média)** | 0/7 | 3/7 (p90pass) | 3/7 | 3/7 (p90pass) | **6/7** | 6/7 (p90pass) |

† v01 e v03 em overlay têm **1 único intervalo cheio** (3 passagens em
60 s) — a média assenta numa só passagem; número fraco, ver §Problemas.

- Débito (q/s): warp 30,6–44,1; geometrico 25,0–45,9; overlay 19,1–30,6.
- Pico de RSS: **155,5–163,6 MiB** em todas as 21 corridas (limite da
  Fase 1: 1 GB). Sem exceção.
- Código de saída: **-9 em todas as 21** (morto externamente após 60 s;
  o modo arquivo não termina sozinho — loop infinito por desenho, como
  na CMP). Nenhuma corrida saiu sozinha, nenhum pânico do programa
  (só o pânico da thread da interface, P0-3, 1× por log — ver abaixo).
- `ORT_DYLIB_PATH` obrigatório confirmado: sem ele o binário entra em
  pânico no arranque (`dlopen failed`) — já documentado na CMP.
- **Sem aviso B18 em nenhuma corrida**: o `warp.onnx` é encontrado
  pelo caminho de fallback
  `teste-02/programa/modelos/warp.onnx` (2.531.703 B) — o modo warp
  corre o modelo a sério neste servidor, não cai para o geométrico
  no arranque. O banner confirma `modo warp` nas 7 corridas warp.
- Comparação com a CMP (modo warp, mesmo binário): v01 23,6 (CMP 23,9),
  v02 29,8 (23,9), v03 30,9* (27,0), v04 24,1 (24,7), v05 22,7* (23,7),
  v06 32,7* (26,6), v07 32,5* (25,3). Esta bateria mediu **mais lento
  em v02/v03/v06/v07 (+3,9 a +7,2 ms)** — variância entre corridas +
  carga paralela (outra frente recompilou o `target/` durante a
  bateria, ver §Problemas). O v01 warp medido na 1.ª tentativa
  (morta por SIGPIPE) deu 25,8 ms com troca de modo; na bateria deu
  23,6 ms sem troca — a mesma corrida varia vários ms.

### 2. B4 p90 (loop sem janela)

- p90 **por passagem** (proxy): warp 23,4–37,5 ms; geometrico
  22,6–43,6 ms; overlay 32,8–52,4 ms. Acima de 33 ms em 3/7 (warp),
  3/7 (geometrico) e 6/7 (overlay) das corridas.
- O p90 **por quadro verdadeiro não é observável neste binário**: o
  programa calcula-o (`amostras_ms` + `p90()` em `main.rs`) mas só o
  entrega à UI (`escrever_status`), e a thread da interface morre no
  arranque (P0-3) — nada chega ao stdout nem a ficheiro. O p90 por
  passagem é um limite inferior fraco: a cauda por quadro (detetor
  ~30 ms nos quadros de deteção) é maior que a média da passagem.
  O único sinal de cauda no stdout são as linhas `Lento`: 1–2 por
  corrida (ajuste do `pular` a 28–32 ms; trocas de modo a 41–60 ms).
- **O p90 COM janela continua por medir (só E8, PC do Tony)**,
  porque a thread da interface morre neste servidor (P0-3) e a
  prévia nunca é desenhada. Sem janela aqui, não há número.

### 3. Deteção por vídeo e modo — ACHADO: não observável neste binário

- O binário **não despeja landmarks nem contagens**: `detectados` e
  `quadro_n` existem no loop (`Medidas`, `main.rs`) mas só vão para
  a UI. Não há modo `--dump` nem estatísticas no stdout. **Nenhum
  número de deteção do programa completo foi inventado** — a coluna
  abaixo é a referência da Fase 1 (dumps frescos, detetor novo por
  vídeo, sem reuso), que é o que o detetor do programa devolve
  quadro a quadro antes do reuso:
- Referência Fase 1 (deteção direta, 478 pontos): v01 **0,8%** (4/500),
  v02 **100%**, v03 **60,0%** (293/488), v04 **100%**, v05 **100%**,
  v06 **100%**, v07 **100%**. Diferença Rust vs Python: 0,0 pp e
  0,000 px em todos os vídeos.
- Nota: o programa completo usa reuso (`pular=1` auto — deteta de 2
  em 2 quadros e segura o rosto 0,25 s), por isso a cobertura
  efetiva dele é maior que a taxa direta acima; sem estatísticas
  no stdout, essa cobertura não foi medida aqui.
- **O binário novo recompilado durante a bateria** (ver §Problemas)
  já imprime estatísticas finais com deteção % e p90 (frente M3,
  `--uma-passagem`) — mas **não foi medido nesta frente**; fica
  para a próxima bateria (ver §Decisão necessária).

### 4. As duas leituras de centragem (contrato vs Python v1.2)

Calculado nos dumps Python da Fase 1 (todos os quadros detetados,
por olho; `fator = 0,25`; rolagem = `atan2(p[4]−p[168])` em graus;
terço 8/9/11 pela altura da íris). Fórmulas:
- **Contrato** (Rust, `contato.rs:deslocamento_centrado`, padrão
  `deslocamento_centrado = true`): `|rolagem| < 10°` → (0, 0);
  senão `dx = 3 − rolagem×0,25`, `dy = −(terço−3)×0,25`.
- **Python v1.2 centrado** (`deslocamento_centrado = True`):
  `|rolagem| < 10°` → (0, 0); senão `dx = −rolagem×0,25`,
  `dy = −(terço−9)×0,25`.
- (O padrão real do Python v1.2 é o **cru** — `False`:
  `dy = −terço×0,25` — incluído como 3.ª coluna.)

| Vídeo | n det | cabeça reta | \|Δ\| contrato vs Python centrado (média / máx) | Δdx | Δdy | \|Δ\| vs Python cru (média / máx) |
|---|---|---|---|---|---|---|
| v01 | 4 † | 25,0% | 2,516 / 3,354 px | 2,250 / 3,0 | 1,125 / 1,5 | 2,319 / 3,092 px |
| v02 | 396 | 100,0% | 0,000 / 0,000 px | 0 / 0 | 0 / 0 | 0,000 / 0,000 px |
| v03 | 293 | 0,0% | 3,354 / 3,354 px | 3,0 / 3,0 | 1,5 / 1,5 | 3,092 / 3,092 px |
| v04 | 277 | 47,7% | 1,756 / 3,354 px | 1,570 / 3,0 | 0,785 / 1,5 | 1,619 / 3,092 px |
| v05 | 500 | 38,2% | 2,073 / 3,354 px | 1,854 / 3,0 | 0,927 / 1,5 | 1,911 / 3,092 px |
| v06 | 495 | 92,1% | 0,264 / 3,354 px | 0,236 / 3,0 | 0,118 / 1,5 | 0,244 / 3,092 px |
| v07 | 500 | 4,2% | 3,213 / 3,354 px | 2,874 / 3,0 | 1,437 / 1,5 | 2,962 / 3,092 px |

- A diferença é **constante quando a cabeça não está reta**:
  Δdx = +3,0 px e Δdy = +1,5 px sempre (o contrato centra em 3, o
  Python centrado centra em 9; `−(terço−3) − (−(terço−9)) = +6
  × 0,25 = 1,5`). O vetor máximo é 3,354 px em todos os vídeos.
  A média por vídeo só varia com a fração de quadros de cabeça
  reta (|rolagem| < 10°), onde as duas leituras são (0, 0) e Δ = 0.
- Consequência: o deslocamento aplicado pelo contrato é
  sistematicamente **3,0 px para a direita e 1,5 px para baixo**
  (no referencial do deslocamento) em relação ao Python centrado,
  em todos os quadros sem cabeça reta. Contra o Python cru (o
  padrão real da v1.2), a diferença máxima é 3,092 px.
- † v01: n = 4 quadros detetados — os números da linha são
  estatisticamente fracos.
- Script: `calcular_centragem_olho.py` (neste diretório).

### 5. Métrica de olho aberto 2D vs 3D

Réplica exata de `testar_v10.py` (E-V10-1) sobre os dumps frescos
(**vídeo completo**, todos os quadros detetados — a v1.0 só olhou os
primeiros 300 quadros, com reuso de 2 em 2 e resize 640×480).
- **Dele (A43):** `V_4 = Quaternion.Angle − 80` (ângulo entre
  `p[159]−p[133]` esq. / `p[386]−p[263]` dir. e o "para cima" (0,−1));
  fecha > 90° (`V_4 > 10`), reabre < 85° (`V_4 ≤ 5`); aqui, como na
  v1.0, classificação por quadro sem memória. Variante relativa
  (E-V10-1b): "para cima" perpendicular ao eixo do olho.
- **Nossa:** razão de abertura `|p[cima]−p[b]| / |p[a]−p[b]|`;
  abre ≥ 0,18, fecha ≤ 0,10. Fechado = qualquer um dos dois olhos.

| Vídeo | n det | V4 esq média (mín..máx) | V4 3D esq média | V4 rel esq média (máx) | razão esq média | fechado nosso | fechado dele | fechado dele (rel) | concorda |
|---|---|---|---|---|---|---|---|---|---|
| v01 † | 4 | −70,3 (−77,6..−62,0) | −38,7 | −15,6 (4,2) | 0,632 | 0,0% | 0,0% | 25,0% | 100,0% |
| v02 | 396 | −8,3 (−23,8..−1,4) | −7,9 | −5,4 (−0,3) | 0,650 | 0,0% | 0,0% | 0,0% | 100,0% |
| v03 | 293 | −4,9 (−24,6..22,0) | 0,7 | 1,9 (21,8) | 0,837 | 0,0% | **33,8%** | 53,6% | 66,2% |
| v04 | 277 | −6,2 (−36,6..34,9) | −5,5 | −4,7 (20,9) | 0,605 | 0,0% | **9,0%** | 8,7% | 91,0% |
| v05 | 500 | −10,2 (−30,8..15,7) | −10,0 | −0,9 (16,2) | 0,591 | 0,0% | **6,0%** | 16,6% | 94,0% |
| v06 | 495 | −23,6 (−32,9..11,3) | −17,6 | −6,6 (22,9) | 0,519 | 0,0% | 0,2% | 5,9% | 99,8% |
| v07 | 500 | −32,4 (−56,6..1,7) | −25,6 | −14,1 (4,8) | 0,571 | 0,0% | 0,0% | 0,0% | 100,0% |

- **A nossa razão diz "aberto" em 100% dos quadros detetados dos
  7 vídeos** (fechado nosso 0,0% em todos; `V4 nas piscadas` sem
  dados — não houve nenhuma piscada pela nossa métrica nos dumps).
  A métrica dele diz "fechado" com o olho aberto em **33,8% (v03),
  9,0% (v04) e 6,0% (v05)** dos quadros — desacordo total de
  33,8% / 9,0% / 6,0% nesses vídeos.
- **O achado da v1.0 confirma-se e agrava-se no vídeo completo:**
  a v1.0 mediu 8,7% (v04) / 11,6% (v03) nos primeiros 300 quadros.
  No vídeo completo, a v03 dá **33,8%** porque a 2.ª metade do
  vídeo (quadros 300–488) tem **52,4%** de "fechado" pela métrica
  dele (147 quadros detetados; 1.ª metade 15,1%, igual à v1.0).
  A v05 dá 6,0% no vídeo completo contra 0,0% na v1.0 (primeiros
  300 quadros: 5,7% aqui — a diferença restante é o reuso/resize
  da v1.0). A v04 bate certo: 9,0% aqui vs 8,7% na v1.0.
- A variante **relativa** (E-V10-1b) é **pior**, não melhor:
  "fechado" em 53,6% (v03), 16,6% (v05), 8,7% (v04) — a hipótese
  do pai ancorado no rosto não salva a métrica dele.
- V4 2D vs 3D: próximos (ex.: v03 esq. −4,9 vs 0,7; v06 −23,6 vs
  −17,6) — a profundidade não muda a conclusão.
- Decisão E-V10-1 **mantida com mais força**: adotar a métrica dele
  faria o overlay sumir sem motivo em 6–34% dos quadros (52% na
  2.ª metade da v03). A nossa razão continua melhor.
- † v01: n = 4 — fraco (a v1.0 tinha 0 quadros com rosto).

### 6. Escala do `distanceBuffer` — DESCONHECIDO (inalterado)

- **Dele:** `distanceBuffer = 15` (MB 2297 da cena, lido na A2),
  distância 2D `landmark 195 ↔ faceInCenter[0].position` em
  **unidades do mundo Unity**. Acima de 15 → `faceNotInCentered` +
  mensagem "Face Center"; abaixo → `faceInCenter`.
- **Nosso:** `centro_limite_px = 60 px` num quadro de 640
  (`config.rs:246`, `contato.rs:distancia_centro`), escalado pela
  largura do quadro; só avisa ("centralize o rosto"), não trava.
  Calibrado nos vídeos (v0.8): v06 centrado 0% fora; v02/v04/v05
  100%, v03 87,9%, v07 99% fora do centro.
- **O que falta para fechar:** a conversão mundo → tela depende da
  câmera ortográfica / canvas da cena — dado que **não está no
  pacote** Windows. Só fecha (a) resolvendo a escala mundo→tela da
  cena, ou (b) medindo o app dele a rodar (quantos px de
  deslocamento correspondem aos 15), ou (c) aceitando o nosso
  limite calibrado de 60 px, que já funciona. **Só o E8 fecha**
  (teste ao vivo no PC do Tony). Nenhum número foi inventado.
  (Auditoria v2 §5.3; AGENDA_V13 item D1.)

## Não testado e motivo

- **p90 por quadro verdadeiro:** o binário calcula-o mas só o entrega
  à UI; sem janela neste servidor, não há onde o ler. Medido só o
  proxy por passagem (§Testado 2).
- **p90 COM janela (B4):** sem janela neste servidor — a thread da
  interface morre no arranque (P0-3) e a prévia nunca é desenhada.
  Só E8 (PC do Tony) ou Xvfb com janela aberta.
- **Deteção do programa completo:** sem `--dump` nem estatísticas no
  stdout neste binário. Só a referência da Fase 1 (§Testado 3).
- **Detalhe por etapa** (ms de detetar/warp/overlay): sem
  instrumentação no programa; só o débito ponta a ponta.
- **Webcam ao vivo, câmera virtual, gravação, Windows, fecho pelo X,
  teclas, calibração, corte da contagem:** sem webcam/Windows/tela
  aqui; só E8.
- **Saída limpa / SIGINT:** este binário não tem handler SIGINT nem
  estatísticas finais (as corridas foram mortas com SIGKILL, rc −9).
  O código em disco já tem isso (frente M3) — mas não está neste
  binário.

## Problemas

1. **`auto_geometrico` contamina a medição do warp (4/7 corridas):**
   v03, v05, v06 e v07 trocaram sozinhos para geométrico a meio
   (`Lento (41/45/49/60 ms): troquei para o modo Geometric`). A
   condição é média > 40 ms com `pular ≥ 2`. Ou seja, os números
   "warp" dessas 4 corridas são **mistos** (warp no início,
   geométrico depois) — o warp puro não foi medido nelas. Na 1.ª
   tentativa (morta por SIGPIPE, ver 6) o v01 também trocou; na
   bateria não. O warp puro só existe enquanto nenhum quadro lento
   dispara a troca.
2. **Overlay é o modo mais lento (média 38,8 ms; 6/7 acima de 33 ms),
   não o mais leve:** v01 52,4 ms, v03 45,3 ms, v07 38,0 ms, v06
   36,8 ms. Esperava-se o overlay mais barato que o warp (sem ONNX);
   o desenho em camadas + máquina de contato + fade parecem custar
   mais que o warp nesta máquina — ou a carga paralela pesou mais
   nas corridas do fim (v01/v03 overlay têm só 1 intervalo cheio).
   Não dá para separar as duas causas com estes dados.
3. **Geométrico mais lento que o warp em v03 (35,8 vs 30,9*) e v05
   (40,0 vs 22,7*):** contra-intuitivo (o geométrico devia ser o
   fallback leve). A variância entre corridas é grande (v05
   geométrico: intervalos 18,87 s e 21,12 s) e a bateria correu com
   carga paralela — ver 4.
4. **Carga paralela durante a bateria:** outra frente recompilou o
   `target/` a meio da bateria — o binário `target/release/
   contato_visual` mudou de md5 `19fdf42e…` para `65390232…`
   (36.234.112 B, 23:00:40 UTC). O snapshot não foi afetado
   (md5 idêntico início/fim), mas a compilação a correr em paralelo
   rouba CPU e **inflaciona os ms desta bateria** em relação à CMP.
   Os números valem como medidos sob carga; não são comparáveis
   1:1 com a CMP.
5. **Amostras fracas em overlay:** v01 (3 passagens, 1 intervalo) e
   v03 (3 passagens, 1 intervalo) — as médias 52,4 e 45,3 ms
   assentam numa só passagem cada. Repetir com corridas mais
   longas antes de concluir sobre o overlay.
6. **Erro meu na 1.ª tentativa:** `python3 medir_7_videos_3_modos.py
   60 | head -1` — o `head` fechou o pipe e matou o script por
   SIGPIPE após 1 corrida (v01 warp 25,8 ms, com troca de modo).
   Relançado sem pipe; a bateria completa correu limpa (21/21).
   O número 25,8 ms dessa corrida morta não entra nas tabelas.
7. **P0-3 confirmado nas 21 corridas:** `thread 'interface' panicked
   (winit …/linux/mod.rs:725)` 1× em cada um dos 21 logs; o programa
   segue sem interface. No Windows continua por provar.
8. **Cosmético:** o banner imprime `modo geometric` (inglês) quando
   se passa `--modo geometrico`. O CLI aceita `geometrico`; só o
   nome impresso diverge.
9. **Fonte em disco mudou durante a frente:** outra frente (M3)
   editou `src/main.rs` e criou `src/cli.rs` (22:52–22:53 UTC) com
   `--uma-passagem`, `--max-quadros`, SIGINT e estatísticas finais.
   Isso **não** está no binário medido — as leituras de `src/` feitas
   depois das 22:52 UTC descrevem o código novo, não o binário.
   O relatório cita o fonte só onde foi verificado contra o
   comportamento do binário (banner, B18, troca de modo).

## Decisão necessária

1. **Repetir a bateria no binário novo** (md5 `65390232…`,
   recompilado 23:00:40 UTC durante esta frente): ele já tem
   `--uma-passagem` + estatísticas finais (ms médio, **p90 por
   quadro verdadeiro** e **deteção %**). Uma bateria de 1 passagem
   por vídeo/modo (~10 s cada) fecha as tarefas 2 e 3 com números
   diretos, sem medidor externo. Quem a faz — esta frente (novo
   snapshot) ou a M3?
2. **Warp puro vs misto:** aceitam-se os números warp desta bateria
   (4/7 mistos com geométrico) ou mede-se o warp com o
   `auto_geometrico` desligado (decisão de código/config — não há
   flag para isso neste binário)?
3. **Overlay lento (38,8 ms de média):** investigar a causa (desenho
   em camadas? máquina de contato? carga paralela?) ou aceitar e
   medir de novo na bateria do binário novo, com corridas mais
   longas em v01/v03?
4. **`distanceBuffer`:** só o E8 fecha — ou aceita-se já o nosso
   60 px calibrado como equivalente final?

## Ficheiros

- `contato-visual/RELATORIO_MEDICAO_FASE3.md` — este relatório.
- `contato-visual/snapshot_fase3/contato_visual` — binário medido
  (md5 `19fdf42ee52bb0539d1f56981531f5cc`, 36.185.784 B).
- `contato-visual/medir_7_videos_3_modos.py` — medidor (21 corridas,
  contagem de passagens ffmpeg, pico RSS, registo por corrida).
- `contato-visual/calcular_centragem_olho.py` — cálculo offline das
  tarefas 4 e 5 sobre os dumps da Fase 1.
- `contato-visual/medicao_fase3/resumo_medicao.json` — os 21
  resultados (tempos de passagem, intervalos, RSS, códigos).
- `contato-visual/medicao_fase3/resultados_calculo.json` — centragem
  e olho aberto por vídeo.
- `contato-visual/medicao_fase3/<video>_<modo>.log` — stdout completo
  das 21 corridas (21 ficheiros).
- Leitura apenas: `teste-03/poc/resultados/landmarks_*_python.bin`,
  `teste-02/indicadores/*`, `teste-02/programa/contato_visual.py`,
  `teste-02/testar_v10.py`.
