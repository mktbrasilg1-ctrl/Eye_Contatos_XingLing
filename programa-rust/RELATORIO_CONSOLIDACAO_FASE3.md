# RELATÓRIO DE CONSOLIDAÇÃO — FASE 3, FRENTE C1

- **Data:** 2026-12-05, ~23:18–23:54 UTC (edições + verificação + bateria).
- **Âmbito:** programa Rust em `contato-visual/` (Fase 3). Fecha o que as
  4 frentes deixaram pendente: fix B3, fix B4 (teste), decisão B10,
  flag `--sem-auto-geometrico`, reconstrução completa, re-medição no
  binário novo com a máquina quieta, hot spot do overlay.
- **Regras cumpridas:** nada tocado em `teste-02/` nem `poc/` (só
  leitura); licenças não reabertas (tema fechado); nenhum processo
  alheio encerrado; nada declarado como testado sem o ser.

## 0. Resumo

- `cargo test --release` (completo, 3 ficheiros): **RC 0 — 51/51**
  (buracos 26 + warp 1 + unidades 24).
- `cargo clippy --release --all-targets`: **RC 0** (só avisos de estilo,
  os mesmos pré-existentes).
- `cargo build --release`: **RC 0** — binário novo 36.235.304 B,
  md5 `72556a1c8891fbe51856ba2ac82e503c`.
- B3 aplicado e verificado: com o contato desligado, 5 s de parede
  avançam **0,00 s** na contagem (era 5,00 s); com o contato ligado
  continua a avançar 5,00 s.
- B4 (teste) corrigido: o método antigo media líquido absoluto e deu
  −5.681.287 B; o método novo (delta em regime estacionário) mede
  líquido **0 B** nas duas janelas, 656,7 alocações/quadro,
  1.224.394 B/quadro brutos — sem fuga.
- B10 decidido com números: deslocamento < 0,5 px conta como corrigido;
  o aviso geométrico no v05 cai de **48,2% (241/500) para 4,8% (24/500)**,
  igual ao warp.
- `--sem-auto-geometrico` adicionado (flag pequena e segura): o warp
  puro passa a ser mensurável.
- Hot spot do overlay: ao nível do `corrigir`, o overlay custa só
  ~0,9 ms/quadro a mais que o geométrico (1,26 vs 0,38 ms) — o desenho
  em camadas NÃO explica os ~10 ms da M1; ver §2.4.
- Bateria no binário novo, máquina quieta: **28/28 corridas RC 0**
  (7 vídeos × warp-puro / warp / geométrico / overlay, `--uma-passagem`,
  p90 por quadro verdadeiro + deteção % diretos). Médias: warp-puro
  23,3 ms, warp 22,6 ms, geométrico 21,3 ms, overlay 21,3 ms — **0/7
  acima de 33 ms nas médias em todos os modos** (CMP: ~25,0 ms; M1: 28,0/29,0/38,8).
  O overlay lento da M1 era contaminação, não custo real.
- ACHADO (bateria): a deteção do programa completo é menor que a da
  Fase 1 em v03 (10% vs 60%), v05 (81% vs 100%) e v07 (28% vs 100%);
  ver §3.4 — fica para a próxima investigação.
- B12: sem decisão (como ordenado) — fica pendente do Silvio (§6 item 1).
- Bateria: ver §3 (a 1.ª tentativa falhou por uma biblioteca do sistema
  logo após o reinício do serviço — transitório, ver §5 item 2).

## 1. Feito

### 1.1 Fix B3 — a contagem avançava com o contato desligado

- `src/contato.rs:515-525`: o decremento de `contagem_restante` em
  `MaquinaContato::atualizar` passa a só correr quando
  `estado != EstadoContato::Nao`. Ao religar, retoma de onde parou.
- Teste atualizado (`tests/buracos_fase3.rs:468`,
  `b3_contagem_com_contato_desligado_medicao`): o teste da M2 media a
  divergência (assert de ~5 s); agora mede o comportamento correto
  (~0 s com contato off) E que com o contato ligado (padrão Semi) os
  mesmos 5 s avançam 5,00 s. O salto continua resolvido (os outros
  dois testes B3 passam sem alteração).

### 1.2 Fix B4 — o teste, não o programa

- `tests/buracos_fase3.rs:509`, `b4_alocacoes_por_quadro_medidas`
  (reescrito): aquecimento alargado de 5 para 20 quadros; método por
  DELTA em regime estacionário — lê-se o contador antes (t0) e depois
  (t1) de cada janela de 30 quadros, sem o zerar; medem-se DUAS janelas
  seguidas e o assert de "sem fuga" cai na 2.ª (regime estacionário
  puro). A 1.ª janela só se regista (ainda pode apanhar o fim do
  aquecimento). `zerar_contador` removido (ficou sem uso).
- Nenhuma alocação eliminada do caminho quente — a decisão da Fase 2
  mantém-se: medir, não eliminar antes de medir. Os fixes de eliminação
  da M2 (§5 fix 2) continuam por decidir, à espera do p90 COM janela
  (E8) — ver §6 item 2.

### 1.3 Decisão B10 — deslocamento < 0,5 px conta como corrigido

- `src/correcao.rs:2347-2353` (doc de `girar_geometrico`) e
  `:2374-2382` (o ramo `< 0,5 px` passa de `return false` a
  `return true`): o olho já está no alvo dentro de meio pixel — "nada
  para mover" é uma correção aplicada, não falhada. Sem geometria
  (`caixa_olho_geometria` = `None`) continua a ser falha (`false`).
- Justificação com números (§2): no v05 geométrico o aviso cai de
  48,2% para 4,8%, EXATAMENTE o valor do warp (476/500 corrigidos nos
  dois modos). O aviso "rosto pequeno" existe para assinalar que a
  correção FALHOU; dispará-lo quando o olho já está no alvo é um falso
  positivo. O warp já contava esses quadros como corrigidos (aplica o
  modelo independentemente do deslocamento) — o geométrico era o único
  a penalizá-los. A regra do B10 (`aviso = bruto && !corrigiu`,
  `correcao.rs:2164`) não muda; só o que conta como "corrigiu".

### 1.4 Flag `--sem-auto-geometrico` (warp puro)

- Não existia nenhuma flag para desligar o `auto_geometrico`
  (verificado por grep antes da edição: não havia nenhuma flag — só as referências ao `auto_geometrico` em `main.rs`).
- `src/cli.rs:41` (campo `sem_auto_geometrico` em `Args`),
  `:59,73-74` (uso), `:192-197` (parser; não aceita valor).
- `src/main.rs:555` (campo no `Programa`), `:951` (portão em
  `ajustar_pular`: a troca só dispara com `!sem_auto_geometrico`),
  `:1504,1608` (passagem de `args` para o `Programa`),
  `:1563-1567` (banner: imprime "auto-geometrico desligado..." quando
  a flag está ligada, para o log provar o warp puro).
- Teste novo (`tests/unidades.rs:134`, `cli_sem_auto_geometrico`):
  flag ligada, padrão `false`, `--sem-auto-geometrico=x` é erro.
- Comportamento por omissão inalterado: sem a flag, a troca automática
  continua como antes (só para medição/diagnóstico).

### 1.5 B12 — sem decisão, como ordenado

- `src/ui.rs:950-955` NÃO tocado: a checkbox "Contato ligado (G)"
  continua a funcionar durante a contagem e pausa-a, como no Python.
  Ver §6 item 1 (decisão pendente do Silvio para o relatório final).

### 1.6 Reconstrução completa

- `cargo test --release -- --test-threads=1`: **RC 0** — 51/51
  (buracos_fase3 26, buracos_fase3_warp 1, unidades 24; 0 falhados).
  O `--test-threads=1` é obrigatório (o contador de alocações do B4 é
  do processo — cabeçalho de `tests/buracos_fase3.rs:8-10`).
- `cargo clippy --release --all-targets`: **RC 0** — 59 linhas de
  aviso, todas de estilo e pré-existentes (as mesmas 36 do lib + 2 do
  bin da CMP + testes); o único aviso novo meu (`bytes_livres` sem uso
  no teste B4) foi corrigido (`_bytes_livres`).
- `cargo build --release`: **RC 0** — `Finished` em 0,85 s
  (incremental); binário `target/release/contato_visual`, 36.235.304 B,
  md5 `72556a1c8891fbe51856ba2ac82e503c` (2026-12-05 23:25 UTC).
- Builds com `CARGO_BUILD_JOBS=1`; arranque com 227 MB disponíveis
  (portão de 500 MB não abriu — ver §5 item 3); a compilação
  incremental passou na mesma (55,91 s o `cargo test`, 9,37 s o clippy).
- Scripts novos (nesta pasta): `vigia_fase3_c1.sh` (test+clippy+build
  com portão de RAM), `rodar_bateria_c1.sh` (bateria com portão de
  silêncio), `resumir_bateria_c1.py` (tabela a partir dos logs).
- Log completo: `verificacao_fase3_c1.log`.

## 2. Testado, com números

### 2.1 B3 — contagem parada fica parada

- Com contato DESLIGADO, 5 s de parede avançam **0,00 s** na contagem
  (Python: ~0 s). Antes do fix: 5,00 s.
- Com contato LIGADO (Semi), os mesmos 5 s avançam **5,00 s**.
- Salto com `dt` grande continua travado a 0,1 s (`b3_dt_com_teto_na_maquina`,
  `b3_religar_com_dt_grande_nao_salta_no_corrigir` — passam).

### 2.2 B4 — alocações (método corrigido)

- 60 quadros overlay no v02, landmarks reais: **39.400 alocações
  (656,7/quadro), 73.463.616 B brutos (1.224.394 B/quadro), líquido
  janela1 0 B, janela2 0 B**. (M2, método antigo: 656,2/quadro,
  1.229.615 B/quadro, líquido −5.681.287 B — o bruto confirma-se; o
  líquido negativo era artefacto do método.)
- Sem fuga em regime estacionário: o líquido é exatamente 0 nas duas
  janelas. O B4 continua PARCIAL (há alocações no caminho quente), mas
  o número está agora medido com um método são.

### 2.3 B10 — geométrico v05 depois do fix

- `b10_rosto_pequeno_so_sem_correcao` (500 quadros, landmarks reais):
  bruto 500/500 (100,0%), **corrigidos 476/500 (95,2%), aviso 24/500
  (4,8%)**. Antes: corrigidos 259/500 (51,8%), aviso 241/500 (48,2%).
- O warp (sessão real, `b10_warp_sessao_real_e_rosto_pequeno_v05`)
  dá os mesmos 476/500 e 24/500 — os dois modos convergem. Invariante
  "aviso nunca dispara num quadro corrigido": 0 violações.

### 2.4 Hot spot do overlay (`b4_overlay_hotspot_tempo`)

- `corrigir` sobre os mesmos 30 quadros do v02 (melhor de 2
  repetições), sem detector nem ffmpeg — só o Corretor:
  - geométrico, contato on: **0,38 ms/quadro** (574 aloc/q)
  - overlay, contato off: **0,29 ms/quadro** (574 aloc/q)
  - overlay, contato on: **1,26 ms/quadro** (657 aloc/q)
  - desenho em camadas ≈ **0,98 ms/quadro** (1,26 − 0,29)
- O overlay desenha ~83 alocações/quadro a mais que o geométrico
  (657 vs 574) e custa ~0,9 ms/quadro a mais no `corrigir`. Ver §5 item 5.

### 2.5 `--sem-auto-geometrico` — prova de funcionamento

- Prova funcional (binário novo, v04, `--modo warp --uma-passagem
  --sem-auto-geometrico --max-quadros 60`): o banner imprime
  "auto-geometrico desligado (--sem-auto-geometrico): o modo warp nao
  troca sozinho.", o modo fica `warp` do início ao fim (nenhuma linha
  "troquei para o modo Geometric"), saída limpa com estatísticas
  finais, **RC 0**, 60 quadros, deteção 100,0% (60/60).
- Os 38,7 ms/quadro dessa corrida NÃO são um número de bateria: foi
  uma corrida curta (60 quadros, com aquecimento) e com o órfão a
  queimar CPU em paralelo (ver §5 item 1) — serve só como prova
  funcional da flag. A medição do warp puro é a da bateria (§5).

## 3. Bateria no binário novo — 28/28 RC 0, máquina quieta

- **Binário:** `target/release/contato_visual`, md5
  `72556a1c8891fbe51856ba2ac82e503c` (o mesmo antes e depois da bateria;
  verificado em `medicao_fase3_c1/binario.md5`).
- **Método:** `--uma-passagem` (o binário sai sozinho com as
  estatísticas finais: quadros, ms médio, **p90 por quadro verdadeiro**,
  deteção %); `--sem-auto-geometrico` só nas 7 corridas warp-puro.
  Uma corrida de cada vez, mais nada pesado em paralelo; carga (load1)
  registada antes de cada corrida (1,38–2,40 — o próprio binário +
  ffmpeg filho; nenhum outro processo pesado). RSS de pico = VmHWM.
  Logs: `medicao_fase3_c1/<video>_<modo>.log` (28) +
  `resumo_bateria.json`.
- **Portão de silêncio:** a bateria esperou 20 min por um processo
  órfão de outra frente (PID 31913, v01 em loop infinito, 88% CPU)
  e só arrancou depois de o serviço reiniciar (23:47 UTC) e o órfão
  desaparecer — ver §5 item 1. A 1.ª tentativa (23:48) falhou nas 28
  corridas por uma biblioteca do sistema transitória — ver §5 item 2;
  a 2.ª tentativa (23:49–23:54) correu limpa, 28/28 RC 0.

### 3.1 Tabela — ms/quadro médio e p90 por quadro (verdadeiro)

| Vídeo | warp-puro ms / p90 | warp ms / p90 | geométrico ms / p90 | overlay ms / p90 |
|---|---|---|---|---|
| v01 (500 q) | 18,8 / **56,9** † | 18,6 / 27,2 | 19,0 / 26,6 | 19,4 / 26,9 |
| v02 (396 q) | 22,6 / 28,4 | 20,8 / 28,2 | 19,6 / 26,0 | 19,7 / 26,0 |
| v03 (488 q) | 28,1 / 27,6 | 24,1 / 27,2 | 25,0 / 27,0 | 24,4 / 28,3 |
| v04 (277 q) | 22,0 / 30,0 | 21,2 / 29,2 | 18,5 / 26,6 | 19,3 / 25,7 |
| v05 (500 q) | 24,4 / 30,5 | 24,3 / 31,6 | 24,2 / 24,9 | 25,4 / 25,3 |
| v06 (495 q) | 23,7 / 34,4 | 25,1 / 32,4 | 19,1 / 27,7 | 21,8 / 31,9 |
| v07 (500 q) | 23,8 / 32,2 | 24,1 / 31,7 | 23,7 / 33,1 | 18,9 / 27,5 |
| **Média** | **23,3** | **22,6** | **21,3** | **21,3** |
| **Acima de 33 ms (média)** | **0/7** | **0/7** | **0/7** | **0/7** |
| **Acima de 33 ms (p90)** | 2/7 † | 0/7 | 1/7 (v07) | 0/7 |

† v01 warp-puro p90 56,9 é artefacto de arranque a frio: foi a 1.ª
corrida logo após o reinício do serviço (caches frias). Repetido a
seguir, com a máquina quente: **p90 27,6 ms** (média 20,1 ms, deteção
0,6%). Com a repetição, o warp-puro fica com **1/7 acima de 33 no p90
(só o v06, 34,4)** e p90 médio 30,1 ms. O p90 é a janela deslizante
`amostras_ms` (máx. 600 amostras, `main.rs:153,1225-1227`) — nos vídeos
de 500 quadros é a corrida inteira.

### 3.2 Tabela — deteção % e RSS de pico

| Vídeo | warp-puro det% / RSS | warp det% / RSS | geométrico det% / RSS | overlay det% / RSS |
|---|---|---|---|---|
| v01 | 1,0% / 159,7 MiB | 1,0% / 159,5 | 0,6% / 159,6 | 0,6% / 158,6 |
| v02 | 99,7% / 162,8 | 99,7% / 162,5 | 99,7% / 157,5 | 99,7% / 157,5 |
| v03 | 10,7% / 160,0 | 9,0% / 159,1 | 9,0% / 160,5 | 10,7% / 160,0 |
| v04 | 99,6% / 160,9 | 99,6% / 161,0 | 99,6% / 157,4 | 99,6% / 157,6 |
| v05 | 81,2% / 162,6 | 81,2% / 162,7 | 81,2% / 159,1 | 81,2% / 159,1 |
| v06 | 99,4% / 162,7 | 99,4% / 162,7 | 99,4% / 159,0 | 99,4% / 159,7 |
| v07 | 30,4% / 163,5 | 27,6% / 162,1 | 27,6% / 160,0 | 26,6% / 159,8 |

- RSS de pico: **157,4–163,5 MiB** em todas as 28 corridas (limite da
  Fase 1: 1 GB). Sem exceção.
- A deteção é consistente entre modos no mesmo vídeo (o detetor é o
  mesmo; o modo só muda a correção) — ver §3.4 para a comparação com
  a Fase 1.
- **Nenhuma troca automática de modo em nenhuma corrida warp:** 0
  linhas "troquei para o modo Geometric" nas 28 logs (10 linhas
  "Lento (28–41 ms)" no total, que só subiram o `pular` de 1 para 2).
  Com a máquina quieta, o `ms_medio` nunca chegou aos 40 ms que
  disparam a troca — os números warp da M1 (4/7 mistos) eram
  contaminação pela carga, não comportamento normal. Warp e warp-puro
  são o mesmo caminho aqui (médias 22,6 vs 23,3 ms — variância entre
  corridas).

### 3.3 Comparação com a CMP e com a M1

| | CMP (binário Fase 2, warp) | M1 (binário CMP, sob carga) | C1 (binário novo, quieta) |
|---|---|---|---|
| warp médio (7 vídeos) | ~25,0 ms | 28,0 ms | **22,6 ms** (puro: 23,3) |
| warp acima de 33 ms | 0/7 | 0/7 (média) / 3/7 (p90pass) | **0/7** (média e p90) |
| geométrico médio | — | 29,0 ms | **21,3 ms** |
| overlay médio | — | **38,8 ms** (6/7 acima de 33) | **21,3 ms** (0/7 acima) |
| p90 por quadro | não medido | proxy por passagem | **verdadeiro, direto** |
| deteção % | não medida | não observável | **medida (§3.2)** |

- O binário novo é **~2,4 ms mais rápido que a CMP no warp** (22,6 vs
  ~25,0) e **~5,4 ms mais rápido que a M1** — a diferença para a M1 é
  a carga paralela da altura (outra frente a recompilar o `target/`
  durante a bateria dela). A diferença para a CMP é variância entre
  corridas + método: a CMP media passagens em estado estacionário
  (50–75 s), aqui é uma passagem única com aquecimento incluído — e
  mesmo assim deu mais rápido, por isso não há regressão de débito.
- **Overlay:** 38,8 ms (M1) → 21,3 ms (C1). O modo mais lento da M1
  passa a empatado com o mais rápido. Consistente com o hot spot
  (§2.4: o `corrigir` do overlay só custa ~0,9 ms/quadro a mais) —
  o número da M1 era contaminação (carga paralela + v01/v03 com 1 só
  intervalo) e não custo real do overlay. Não há otimização a fazer
  por aqui.

### 3.4 ACHADO — a deteção do programa completo é menor que a da Fase 1

| Vídeo | Fase 1 (poc, deteção direta) | Programa completo (C1, 4 modos) |
|---|---|---|
| v01 | 0,8% (4/500) | 0,6–1,0% — **igual** |
| v02 | 100% | 99,7% — **igual** |
| v03 | 60,0% (293/488) | **9,0–10,7% — cai 50 pp** |
| v04 | 100% | 99,6% — **igual** |
| v05 | 100% | **81,2% — cai 19 pp** |
| v06 | 100% | 99,4% — **igual** |
| v07 | 100% | **26,6–30,4% — cai ~72 pp** |

- Verificado que é real e não artefacto da medição: (a) consistente
  nos 4 modos do mesmo vídeo; (b) zero erros "deteccao falhou" nas 28
  logs; (c) `detectar_reduzido` é `false` no `config.json` (a deteção
  corre a 640×480 inteiros, não reduzida); (d) o poc corre HOJE a
  100% no v07 e no v05 (M3) — o vídeo e o ambiente não mudaram; o
  que muda é o programa.
- O que difere entre o poc e o programa (lido no código, não
  adivinhado):
  1. **Resolução:** o poc deteta à resolução nativa (960×540; v07
     540×960); o programa trabalha a 640×480
     (`tamanho_resolucao(Nenhum)` → 640×480) e deteta aí.
  2. **Timestamps:** o poc usa tempo de vídeo (`quadro × 1000/fps`,
     passos de 40 ms); o programa usa o relógio de parede desde o
     arranque (`main.rs`, `ts_ms = inicio.elapsed()`) — ~20 ms por
     quadro, mais rápido que o tempo real — e deteta de 2 em 2 (ou 3
     em 3) quadros (`pular`), por isso entre duas deteções o vídeo
     avança ~80 ms mas o timestamp só ~44 ms. O `detect_for_video`
     usa os timestamps para o seguimento (tracking); com os passos
     errados o seguimento pode perder o rosto e obrigar a re-detetar
     do zero em cada tentativa.
  3. **Cadência:** o poc deteta em TODOS os quadros; o programa
     deteta de 2 em 2 quadros e segura os landmarks (`pular` + reuso)
     — mas o reuso não explica a queda (ele só segura o que já foi
     detetado; a taxa por tentativa é que é menor).
- O padrão bate certo com as duas hipóteses: a queda atinge os vídeos
  "difíceis" (v03 fone, v05 óculos, v07 lado/perfil) e poupa os
  frontais fáceis (v02/v04/v06 ~100% nos dois) — tanto a resolução
  menor como o seguimento com timestamps errados penalizam mais os
  casos difíceis.
- **Não foi resolvido aqui:** distinguir resolução de timestamps exige
  um experimento dedicado (correr o `Detector` a 960×540 com
  timestamps de vídeo vs o caminho do programa, em v07/v03) — fica
  como investigação para a próxima etapa (§6 item 6). O `detectados`
  conta quadros com landmarks disponíveis (`pontos.is_some()`,
  `main.rs:1127`), deteção OU reuso — por isso a cobertura efetiva
  com rosto na tela é a da tabela, não a da Fase 1.

## 4. Não testado e motivo

- **p90 COM janela (B4):** sem janela neste servidor (P0-3) — só E8.
- **Webcam ao vivo, câmera virtual, gravação, Windows, fecho pelo X,
  teclas, calibração, corte da contagem:** sem webcam/Windows/tela
  aqui — só E8.
- **B14–B17:** só E8 (testes de ausência de pré-requisitos passam).
- **B18 (arranque sem `warp.onnx`):** não exercitável aqui porque o
  `warp.onnx` existe; só o aviso da tecla M foi testado.
- **Causa exata da queda de deteção (§3.4):** exige experimento
  dedicado — registado como achado, não resolvido.

## 5. Problemas

1. **Portão de silêncio da bateria (resolvido pelo reinício):** um
   processo órfão de outra frente (PID 31913, `./target/release/
   contato_visual --video .../v01_videoconferencia.mp4`, sem
   `--uma-passagem` — loop infinito por desenho) correu 23:08–23:47
   UTC, 88% CPU, órfão (PPID 1, pai morto), com um filho ffmpeg a
   renascer a cada passagem. Não foi morto (não era meu — regra da
   transfusão: reportar processos pesados, não os encerrar). A bateria
   esperou ≈20 min no portão (23:27–23:47) e só arrancou depois de o
   serviço reiniciar às ~23:47 UTC e o órfão desaparecer. Se outra
   frente deixar um processo assim, a bateria volta a bloquear — quem
   o lançar devia matá-lo (ou correr com `--uma-passagem`).
2. **1.ª tentativa da bateria falhou nas 28 corridas (transitório):**
   logo após o reinício do serviço (23:48), o binário morreu no
   arranque com `failed to load libmediapipe ...: libGLESv2.so.2:
   cannot open shared object file` (RC 1, 0 s). A biblioteca EXISTE
   (`/usr/lib/x86_64-linux-gnu/libGLESv2.so.2`, symlink de 2024-04-08)
   e minutos depois o `ldconfig -p` já a listava e o binário corria
   normalmente — o arranque a frio pós-reinício apanhou o sistema
   antes de as bibliotecas estarem visíveis ao carregador. Nada a
   corrigir no programa; fica o registo de que corridas nos primeiros
   segundos após um reinício do serviço podem falhar assim.
3. **RAM no arranque da verificação:** 227 MB disponíveis (portão de
   500 MB não abriu); a compilação incremental passou na mesma com
   `CARGO_BUILD_JOBS=1` (55,91 s o teste completo). Não foi morto
   nenhum processo alheio nem se tocou em swap.
4. **Aviso novo meu no clippy** (`bytes_livres` sem uso no teste B4):
   corrigido (`_bytes_livres`); clippy RC 0 depois da correção.
5. **Overlay lento na M1 — FECHADO como contaminação:** na bateria
   limpa o overlay dá 21,3 ms de média (0/7 acima de 33), empatado
   com o geométrico — o 38,8 ms da M1 era carga paralela + amostras
   fracas. Ao nível do `corrigir` o overlay só custa ~0,9 ms/quadro
   a mais (§2.4). Não há otimização a fazer por aqui.
6. **`config.json` herdado:** antes da bateria tinha `"modo":
   "geometrico"` (guardado por uma corrida anterior que auto-trocou;
   md5 `c60d1b6b...`); depois da bateria tem `"modo": "overlay"`
   (última corrida, v07 overlay; md5 `9990ba3d...`). A bateria passa
   `--modo` explícito em todas as corridas, por isso não afeta os
   resultados.
7. **v01 warp-puro p90 56,9 ms (bateria) é artefacto de arranque a
   frio** — repetido com a máquina quente dá 27,6 ms (§3.1). O valor
   56,9 não entra nas conclusões.

## 6. Decisão necessária (para o relatório final)

1. **Silvio — B12:** a checkbox "Contato ligado (G)" continua a
   funcionar durante a contagem e pausa-a (como no Python). Manter
   (pausar a contagem ao desligar) ou bloquear a checkbox durante a
   contagem como o botão e a tecla E? Código: `src/ui.rs:950-955`.
2. **B4 — eliminações de alocações (M2 §5 fix 2):** continuam por
   decidir. Com o método corrigido, o número é 656,7 alocações/quadro
   e 1.224.394 B/quadro brutos, líquido 0. A decisão depende do p90
   COM janela (E8) — sem janela o binário já está a ~22,6 ms/quadro
   (warp). Não eliminar antes de medir.
3. **Overlay lento:** fechado — era contaminação (§5 item 5). Nada a
   decidir.
4. **`distanceBuffer`:** só o E8 fecha (M1 §6) — ou aceita-se já o
   nosso 60 px calibrado como equivalente final?
5. **Warp puro vs misto:** medidos os dois; sem troca automática em
   nenhuma corrida com a máquina quieta, warp e warp-puro são o mesmo
   caminho (22,6 vs 23,3 ms). Os números mistos da M1 ficam
   substituídos pelos desta bateria.
6. **NOVA — deteção menor que a Fase 1 (§3.4):** investigar a causa
   (resolução 640×480 vs 960×540 nativa? timestamps de parede vs
   tempo de vídeo + `pular`?) com um experimento dedicado em v07/v03,
   antes ou depois do E8? A deteção afeta o resultado final (olhos
   corrigidos) tanto como os ms/quadro — v07 a 28% em vez de 100%
   quer dizer que em 72% dos quadros não há correção nenhuma.

## 7. Lista exata das edições

| Ficheiro:linha | Edição |
|---|---|
| `src/contato.rs:515-525` | B3: decremento da contagem só com `estado != Nao` |
| `src/correcao.rs:2347-2353` | B10: doc de `girar_geometrico` (deslocamento < 0,5 px conta como corrigido) |
| `src/correcao.rs:2374-2382` | B10: ramo `< 0,5 px` passa de `return false` a `return true` |
| `src/cli.rs:41` | campo `sem_auto_geometrico` em `Args` |
| `src/cli.rs:59,73-74` | `--sem-auto-geometrico` no uso |
| `src/cli.rs:192-197` | parser da flag (não aceita valor) |
| `src/main.rs:555` | campo `sem_auto_geometrico` no `Programa` |
| `src/main.rs:951` | portão em `ajustar_pular` (`!sem_auto_geometrico`) |
| `src/main.rs:1504,1608` | passagem de `args` para o `Programa` |
| `src/main.rs:1563-1567` | banner: "auto-geometrico desligado..." quando a flag está ligada |
| `tests/buracos_fase3.rs:468-500` | B3: teste reescrito (contagem parada ~0 s + ligado avança 5 s) |
| `tests/buracos_fase3.rs:509-585` | B4: teste reescrito (delta em regime estacionário, 2 janelas) |
| `tests/buracos_fase3.rs:586-641` | B4: teste novo `b4_overlay_hotspot_tempo` (diagnóstico) |
| `tests/buracos_fase3.rs:97` | `zerar_contador` removido (sem uso após a reescrita do B4) |
| `tests/unidades.rs:134-141` | teste novo `cli_sem_auto_geometrico` |
| `vigia_fase3_c1.sh` (novo) | vigia test+clippy+build com portão de RAM |
| `rodar_bateria_c1.sh` (novo) | bateria 7×3 + warp puro com portão de silêncio |
| `resumir_bateria_c1.py` (novo) | tabela da bateria a partir dos logs |
| `verificacao_fase3_c1.log` | log completo de test/clippy/build |
| `medicao_fase3_c1/` (novo) | 28 logs da bateria + `corridas.log`, `portao.log`, `binario.md5`, `resumo_bateria.json` |
| `medicao_fase3_c1_bateria_stdout.log` | stdout da 2.ª tentativa da bateria (a 1.ª tentativa, falhada nas 28 corridas por `libGLESv2.so.2`, foi apagada pelo `rm -rf medicao_fase3_c1` antes do relançamento — o erro foi lido nos logs antes de apagar e está descrito no §5 item 2) |

Nada mais foi tocado: `teste-02/`, `poc/`, `tests/buracos_fase3_warp.rs`
intactos.
