# RONDA DE FIXES — gaps da verificação de paridade V3

Data: 2026-12-06 ~03:00–06:00 (-03). Binário novo: `target/release/contato_visual`,
36.239.096 B, md5 `165ca6126df241d13b9c3b935169d8ae` (antes: 36.239.008 B,
`a213c4e3274c8bccb0afd48dc6b19b49`).

## Feito

### (1) Rótulo A46 — `src/ui.rs:907` e `src/ui.rs:928`

Os dois sítios diziam "Alta — 3,7 MP (2560x1440)"; o valor pedido é
2560×1600 = 4,10 MP (`src/webcam.rs:78`, `tamanho_resolucao`). O valor
estava certo, o rótulo estava errado. Corrigido nos dois sítios para
"Alta — 4,1 MP (2560x1600)". Verificado por grep: 0 ocorrências de
"3,7 MP" / "2560x1440" em `src/` e `tests/`; o rótulo novo está nos
2 sítios. (O texto de ajuda do `--resolucao` em `cli.rs` diz "alta
(4 MP)" — arredondado, como o dele, e está certo.)

### (2) Texto da mensagem de erro da câmara virtual — `src/camera_virtual.rs`

A mensagem de erro do backend `unitycapture` invocava uma "decisão de
licença pendente do Silvio". Texto desatualizado — o tema está fechado,
não se reabre, não se discute, não se impõe escolha. Corrigido só o
texto (nada no comportamento, nada no código):

- Mensagem de erro (`abrir`, ~:143): "backend 'unitycapture'
  indisponível: o crate virtualcam 1.0.0 não tem backend UnityCapture
  (só auto/mediafoundation/obs/v4l2); o caminho UnityCapture é FFI para
  a DLL do pacote teste-02/camera-virtual/ e ainda não está
  implementado — o backend por agora é o OBS."
- Cabeçalho do módulo (~:10): a secção "LICENÇA — DECISÃO PENDENTE DO
  SILVIO" passou a "ESTADO ATUAL (2026-12-06)" — só factos técnicos
  (FFI não implementado, OBS é o backend por agora, câmara desligada
  por padrão neste servidor, backend trocável sem tocar no resto,
  opções documentadas em `teste-03/CAMERA_VIRTUAL_LICENCA.md`). A
  discussão de licenças saiu do cabeçalho; a história fica no documento
  (marcado FECHADO).
- Item 2 dos "DOIS FACTOS" (~:29) e o comentário do `abrir_plataforma`
  (~:317): retirada a moldura "enquanto a decisão está pendente" —
  "`Auto` resolve aqui para `Obs`".
- Verificado por grep: 0 ocorrências de "decisão de licença",
  "DECISÃO PENDENTE" ou "enquanto a decisão" em `camera_virtual.rs`.
  As outras ocorrências de "pendente" no crate (`quadro_pendente`,
  `save_pendente`, `calibracao_pendente`) são nomes de campos e não
  têm nada a ver — ficam.

### (3) Flag `--gravar` + medição da gravação 1920×990

- `src/cli.rs`: campo novo `Args.gravar: bool`, braço `--gravar` (sem
  valor, como `--uma-passagem`; `--gravar=x` é erro), texto no `--help`.
- `src/main.rs` (`executar_loop`): com `--gravar`, o pedido entra no
  desejo partilhado (`d.gravar = Some(true)`) antes do loop — o
  primeiro quadro consome-o exactamente como a tecla R
  (`aplicar_desejo`, mesma mensagem "Gravando (tecla R para parar).",
  mesmo `definir_gravando` para a janela). O `encerrar` pára a
  gravação (mux) e imprime as estatísticas finais. Nada de novo no
  caminho de gravação — só o arranque pela linha de comando.
- `tests/unidades.rs`: teste novo `cli_gravar` (flag liga, padrão
  `false`, `--gravar=x` é erro); `cli_todos_os_flags` e
  `cli_padroes_sem_argumentos` atualizados para a flag nova.

## Testado, com números

- `cargo test --release -- --test-threads=1`: **RC 0 — 57 passed,
  0 failed, 3 ignored** (`exp_deteccao`, `diagnostico_v06`,
  `bench_resize`, por desenho). Era 56; +1 é o `cli_gravar` novo.
  (26 buracos + 1 warp + 26 unidades + 1 correcao_warp +
  1 correcao_geometrico + 1 correcao_overlay + 1 diagnostico_overlay.)
- `cargo clippy --release --all-targets`: **RC 0** (36 avisos na lib +
  1 no manifesto, só estilo, pré-existentes — nenhum nas minhas
  edições; os 2 avisos em ficheiros que toquei são antigos:
  `camera_virtual.rs:269` expressão inalcançável noutro ramo,
  `ui.rs:106` tipo complexo do `PERFIS`).
- `cargo build --release`: **RC 0** — binário novo 36.239.096 B, md5
  `165ca6126df241d13b9c3b935169d8ae`. Zero `todo!()` no código.
- `--help` mostra a flag `--gravar` com o texto novo.

### Medição da gravação 1920×990 — bateria 14/14 rc=0

Mesmo binário, modo warp, `--uma-passagem`, máquina quieta (load 0,33),
alternado por vídeo: SEM gravar, depois COM `--gravar`. `gravacao_1920
= true` por defeito (config) — a saída é 1920×990 nos dois sentidos.

| Vídeo | médio sem → com | p90 sem → com | detecção | enf / escr / desc |
|---|---|---|---|---|
| v01 | 14,8 → 26,5 | 21,1 → **60,6** | 1,4% → 1,6% | 204 / 204 / 295 |
| v02 | 16,3 → 24,6 | 22,4 → **61,3** | 99,7% → 99,7% | 162 / 162 / 233 |
| v03 | 15,8 → 18,8 | 20,5 → **60,2** | 63,9% → 65,6% | 178 / 178 / 309 |
| v04 | 16,1 → 24,2 | 24,9 → **64,2** | 99,6% → 99,6% | 127 / 127 / 149 |
| v05 | 14,5 → 23,8 | 25,5 → **59,2** | 99,8% → 99,8% | 182 / 182 / 317 |
| v06 | 17,7 → 24,9 | 29,9 → **66,4** | 99,8% → 99,8% | 203 / 203 / 291 |
| v07 | 21,4 → 34,4 | 26,4 → **65,5** | 99,8% → 99,8% | 205 / 205 / 294 |

- Médias: sem 16,7 ms → com 25,3 ms (+8,6). **p90 médio: sem 24,4 ms
  → com 62,5 ms (+38,1). Acima de 33 ms no p90: sem 0/7 → com 7/7.**
  A média do v07 (34,4 ms) também passa dos 33 ms. É o mesmo padrão
  do Python v1.1 (p90 37,14 → 72,79 ms com a gravação 1920 ligada).
- Mecanismo (lido no código, não adivinhado): o custo por quadro no
  loop é só clonar + enfileirar (~0,2 ms, como no Python v0.7); o
  peso está na thread de escrita (resize 640×480 → 1920×990 +
  RGB→BGR em 1,9 M px/quadro) + libx264 ultrafast CRF 18 a 1920×990,
  a disputar CPU com o loop nesta VM de 1,5 CPU partilhada — por isso
  o p90 do loop estica. 1–2 linhas "Lento" por corrida com gravação
  (0 sem); o auto-pular subiu para 2.
- Quadros descartados: 149–317 por vídeo (**54–63% dos quadros**).
  Tudo o que é enfileirado é escrito (enf = escr em todo o lado); o
  descarte é a fila cheia (máx. 60): o loop produz mais depressa do
  que a escrita a 1920×990 consegue acompanhar em modo arquivo.
  Em uso ao vivo (webcam a 30 fps, ritmado pela câmara) o escritor
  tem 33 ms por quadro — o perfil é outro; só o E8 mede isso.
- mp4 finais (7/7): 1920×990, h264 + aac, 4,2–6,8 s, 5,5–9,3 MB;
  quadros no mp4 = escritos (±1 na contagem do ffprobe). Durações
  curtas porque faltam os quadros descartados (a fonte tem 9–20 s).
  Intermediários apagados após o mux em 7/7 (C-A10) — 0 ficheiros
  `*-video.mp4` / `*-audio.wav` restantes.
- Mux medido: o fecho (drenar + áudio + mux) é de ~5–9 s por vídeo
  (parede com − sem, menos o tempo de loop). Medido à parte, o mux
  em si é rápido: gerar o áudio silencioso 0,06 s e o mux
  (`-c:v copy`) 0,10 s (v02, 5,2 s) — o grosso do fecho é a thread
  de escrita a drenar a fila, não o mux.
- Parede total: com gravação ~2× sem (ex.: v01 22,6 s vs 10,3 s).
- Deteção: igual dentro de 2 pp em todo o lado (v03 +1,7 pp e v01
  +0,2 pp são variação entre corridas — o `landmarker` depende dos
  intervalos de tempo de parede, que mudam com o loop mais lento;
  a gravação não toca na deteção).

### Decisão sobre o defeito: `gravacao_1920` fica `true`

A gravação 1920×990 **estoura o p90 aqui** (7/7, p90 ~60 ms) — mas a
medição é em modo arquivo, nesta VM de 1,5 CPU partilhada, com o loop
a correr o mais depressa que consegue. Não é o uso ao vivo: na
reunião a câmara ritma a 30 fps e no PC do Tony (Xeon de 6 núcleos)
a escrita tem núcleos próprios. Os números **não apoiam mudar o
defeito** — mudar seria divergir dele (ele grava 1920×990 @30 por
padrão, A61) com base num pior caso que não é o uso real. O defeito
fica como está; o custo ao vivo com gravação é pergunta para o E8
(PC do Tony), registada aqui. Nada foi mudado em `config.rs` nem em
`config.json`.

## Não testado e motivo

- Webcam ao vivo / Windows / p90 COM janela — só E8 (PC do Tony).
- O clique real no rótulo "Alta — 4,1 MP" e no checkbox — sem DISPLAY
  aqui (o rótulo é texto da UI, verificado por leitura do código).
- A mensagem de erro do `unitycapture` ao vivo — o backend só existe
  no Windows; o texto foi verificado por leitura do código.

## Problemas

1. `bc` não existe neste servidor (RC 127) — os tempos de parede
   foram medidos com `date +%s%N` em vez disso.
2. A primeira corrida de `cargo test` cortou o resumo por binário
   (`tail -40` só mostrou o último); voltei a correr com o log
   completo em `/tmp/teste_fixes_v3.log` — 57/57, RC 0.
3. Os 8 mp4 gerados nesta ronda (1 smoke + 7 bateria) foram apagados
   depois de medidos; os 2 mp4 antigos de 05-12 na pasta de
   gravações ficaram intactos.

## Decisão necessária

Nenhuma. Os três gaps da V3 estão fechados. O que falta é só o E8
(PC do Tony) — incluindo o custo ao vivo da gravação 1920×990.

## Ficheiros

- `rodar_bateria_gravar.sh` — script da bateria (14 corridas).
- `medicao_gravar_fix/` — 14 logs (`sem_gravar/` + `com_gravar/`) +
  `corridas.log` (parede por corrida).
- `/tmp/smoke_gravar_v02.log` — fumo inicial (v02, 156 escritos,
  p90 62,0 — confirmado pela bateria, não foi caso isolado).
- `/tmp/teste_fixes_v3.log`, `/tmp/clippy_fixes_v3.log`,
  `/tmp/build_fixes_v3.log` — logs de teste/clippy/build.

Edições: `src/ui.rs` (rótulo ×2), `src/camera_virtual.rs` (mensagem
+ cabeçalho + 2 comentários), `src/cli.rs` (flag `--gravar`),
`src/main.rs` (injeção do pedido), `tests/unidades.rs` (teste novo +
2 atualizados). Nada tocado em `teste-02/` nem em `poc/` (só leitura);
nada para o GitHub; sem swap/zram; sem discussão de licenças.
