# RELATÓRIO DE CÓDIGO — FASE 3, FRENTE M3

- **Data:** 2026-12-05, 22:54–23:10 UTC (19:54–20:10 -03)
- **Âmbito:** crate `contato_visual` em `teste-03/contato-visual/`
  (pacote `contato_visual`, binário `target/release/contato_visual`,
  36.234.112 B, 2026-12-05 23:00 UTC). `teste-02/` e `poc/` não foram
  tocados. `tests/buracos_fase3.rs` e `tests/buracos_fase3_warp.rs`
  (da outra frente) NÃO foram tocados — só lidos para perceber o
  falhanço do `cargo test` completo (ver §Problemas).
- **Ordem:** as 5 tarefas da frente M3 (P0-3, `--max-quadros` /
  `--uma-passagem`, `quadros()` + SIGINT, testes reais, verificação).

## Feito

### 1. Fallback do `run_native` (P0-3, DECIDIDO) — `src/main.rs`

- O `run_native` passou para o `main` (thread principal) e o loop
  principal passou para a thread `"loop"` — o fallback documentado
  no cabeçalho do `main.rs`. O `main` faz `catch_unwind` à volta do
  `run_native`: sem DISPLAY no Linux ele tanto devolve `Err` como
  entra em pânico, e nos dois casos o programa imprime o aviso e
  segue sem interface (antes, na thread `"interface"`, o pânico
  matava só a thread e o aviso nunca chegava a imprimir).
- Quando o loop termina (Q/Esc, `--max-quadros`, `--uma-passagem`,
  SIGINT, fonte morta), põe `sair` no desejo partilhado e a UI
  fecha a janela sozinha no próximo quadro — o `ui()` já fecha
  quando `sair` está marcado, e `escrever_desejo` só escreve os
  persistentes, por isso nada o apaga. Quando a janela fecha
  primeiro, o `main` põe `sair` e espera pelo loop (`join`).
- O detector e a câmera são criados DENTRO da thread do loop: a
  câmera vive na thread que a abriu (B1) e o detector é chamado de
  uma thread só — nada deles atravessa threads. Só o `cfg`, o desejo
  e a App partilhada atravessam (todos `Send` — a App já era
  partilhada com a thread da UI).
- Correção encontrada pela compilação: `Box<dyn Error>` não é
  `Send` e não pode sair da thread do loop pelo `JoinHandle`
  (E0277). O `executar_loop` devolve `Result<(), String>` (os erros
  passam por `.map_err(|e| e.to_string())`) e o `main` converte de
  volta. Erro meu inicial, corrigido antes de qualquer corrida.

### 2. Flag `--max-quadros N` / `--uma-passagem` (DECIDIDO)

- `src/cli.rs` (NOVO, 226 linhas): o parser da CLI saiu do
  `main.rs` para a biblioteca, para os testes de integração o
  poderem chamar — `analisar_args_de` é puro (devolve `ParseArgs`
  em vez de sair); o `main.rs` traduz em saída do processo
  (código 2 no erro, 0 no `--help`, como antes). Novas flags:
  `--max-quadros N` (N > 0; processa N quadros e sai com código 0)
  e `--uma-passagem` (uma passagem completa pelo vídeo e sai; só
  em modo arquivo — em webcam nunca dispara e o programa segue até
  Q/Esc). `--help`/banner atualizado com as duas flags.
- `src/deteccao.rs`: contador `passagens` no `FonteVideo` (sobe a
  cada reabertura com sucesso — i.e., passagem completa). O loop
  quebra quando ele sobe: o quadro lido já é da passagem seguinte
  e descarta-se sem processar, para a contagem ser exatamente uma
  passagem. `--max-quadros` quebra no fim do quadro N.
- Em modo arquivo sem nenhuma das flags, o comportamento é o de
  antes (loop infinito).

### 3. `quadros()` no gravador + handler SIGINT

- `src/gravacao.rs`: `GravadorSessao::quadros()` (enfileirados na
  sessão atual; depois de `parar()` fica o total da última sessão),
  mais `quadros_escritos()` e `quadros_descartados()` para as
  estatísticas finais (impedimento M6 fechado).
- `src/main.rs`: handler SIGINT com `libc::signal` (sem crate novo
  de sinais — o `libc` 0.2.191 já estava no `Cargo.lock` e na cache
  do registo; passou a dependência direta no `Cargo.toml`). O
  handler só marca uma flag atómica; o loop lê-a uma vez por quadro
  e sai pelo caminho normal (`rodar` → `encerrar`: para o gravador,
  salva o config, imprime as estatísticas finais) em vez de morrer
  sem estatísticas (impedimento M8 fechado).
- `src/main.rs`: `imprimir_estatisticas_finais()` — quadros
  processados, ms/quadro médio e p90, deteção % e quadros gravados.
  Imprime-se em TODA a saída limpa (Q/Esc, `--max-quadros`,
  `--uma-passagem`, SIGINT, fonte morta).

### 4. Testes REAIS — `tests/unidades.rs` (NOVO, 428 linhas, 23 testes)

O crate tinha 0 testes. Cobertura: parser da CLI (todos os flags,
formas `--flag=valor`, `--max-quadros` 0/ausente/inválido,
`--uma-passagem=x`, `--duas-janelas` = erro B1, desconhecidos,
`--help`); máquina de contato (ciclo Semi 4,0 s / pausa 1,2 s com
valores fixos — 39 quadros em contato, 40.º vira a pausa, 52.º
volta; Não sempre desligado, Completo sempre ligado; teto de `dt`
0,1 s — B3; contagem 5:00 começa no primeiro rosto e corta no
zero; `contagem_texto`/`contagem_mmss`; `ciclar_estado`;
`desligar_forcado`); fórmula de centragem `(offset − 3)` (cabeça
reta → (0, 0); rolagem 20° + terço do meio → (−2,0, −1,5); terços
8/11 → dy −1,25/−2,0; rolagem −20° → dx +8,0; cru sem o −3 quando
desligado); fade 0,5 s (5 passos de 0,2: 1,0→0,0 e 0,0→1,0 em
0,5 s; o 6.º passo vai a −0,2/1,2 sem clamp; Imediato → 0,0 já;
acumulação de `dt` entre quadros; olho fechado → Imediato e
reabre de uma vez); padrão do nome de ficheiro da gravação
(`AAAA-MM-DD-HH-MM-SS-XXXXX`, mês/dia/hora válidos, sufixo
A–Z0–9, dois nomes não colidem); `quadros()` = 0 sem gravar e
`gravar` sem `iniciar` não conta. **23/23 passam.**

### 5. Lista exata das edições

| Ficheiro:linha | Edição |
|---|---|
| `Cargo.toml:50-53` | `libc = "0.2"` (dependência direta; já estava no lock/cache) |
| `src/lib.rs:10` | `pub mod cli;` |
| `src/cli.rs` (novo, 226 linhas) | parser da CLI movido do `main.rs` + `--max-quadros` / `--uma-passagem` + uso atualizado |
| `src/deteccao.rs:249,280,296-297,319` | campo `passagens`, init 0, getter `passagens()`, incremento no `reiniciar()` com sucesso |
| `src/gravacao.rs:170,176,181` | `quadros()`, `quadros_escritos()`, `quadros_descartados()` |
| `src/main.rs:97,184,187-204` | `use cli::{analisar_args, Args}`; `AtomicBool` + `ao_sigint` + `instalar_sigint` + `sigint_pedido` |
| `src/main.rs:252` | `FonteAberta::passagens()` (0 na webcam) |
| `src/main.rs:534-540` | campos `max_quadros`, `uma_passagem`, `passagens_iniciais` no `Programa` |
| `src/main.rs:1039,1044-1048,1065` | referência da passagem; cheque SIGINT no topo do loop; quebra `--uma-passagem` |
| `src/main.rs:1300-1306` | quebra `--max-quadros` no fim do quadro |
| `src/main.rs:1325,1334-1361` | `imprimir_estatisticas_finais()` chamada no `encerrar()` |
| `src/main.rs:1379-1480` | `main()` reestruturado: `run_native` no `main` com `catch_unwind`, loop na thread `"loop"`, `join` com propagação do erro |
| `src/main.rs:1489-1626` | `executar_loop()` (corpo do antigo `main`, `Result<(), String>`) + `sair` no fim |
| `src/main.rs:1-40` (cabeçalho) | arquitetura atualizada (P0-3 aplicado) |
| `tests/unidades.rs` (novo, 428 linhas) | 23 testes (ver §Feito 4) |
| `vigia_fase3_m3.sh` (novo) | vigia de RAM (portão ≥ 500 MB) + test + clippy + build + vídeo |
| `verificacao_fase3.log` | log completo das 3 rondas do vigia |

Removido do `main.rs`: o bloco inteiro do parser da CLI (agora em
`cli.rs`) e os imports `Resolucao` / `FromStr` (ficaram sem uso).
Nada mais foi tocado: `teste-02/`, `poc/`, `tests/buracos_fase3*.rs`
intactos (verificados por `ls` — só `unidades.rs` é meu).

## Testado, com números

### `cargo test --release --test unidades` — RC 0

**23 passed; 0 failed** (0,00 s), corrido à parte depois da
correção do fade (ver §Problemas 3) — o `cargo test` completo não
o cobre porque para no alvo `buracos_fase3` (ver §Problemas 1).

### `cargo clippy --release --all-targets` — RC 0

Última ronda do vigia (23:06 UTC). Avisos só de estilo: os mesmos
36 do lib + 2 do bin da CMP (os 2 do bin são pré-existentes —
`type_complexity` e `needless_range_loop` — nenhum é meu; o meu
`function_casts_as_integer` no cast do handler SIGINT foi corrigido
para `as *const () as sighandler_t`).

### `cargo build --release` — RC 0

Última ronda do vigia: `Finished release [optimized] in 15,02 s`
(incremental). Binário `target/release/contato_visual`,
36.234.112 B, 2026-12-05 23:00 UTC.

### `cargo test --release` (completo) — RC 101, ver §Problemas 1

### Vídeos (modo arquivo, `ORT_DYLIB_PATH` definido)

| Corrida | RC | Quadros | ms/quadro médio | p90 | Deteção |
|---|---|---|---|---|---|
| v01 `--uma-passagem` | **0** | 500 (passagem exata) | 30,0 | 66,7 | 1,0% (5/500) |
| v05 `--uma-passagem` (geometric, herdado do config) | **0** | 500 | 44,3 | 64,7 | 81,6% (408/500) |
| v05 `--uma-passagem --modo warp` | **0** | 500 | 41,2 | 64,5 | 81,6% (408/500) |
| v01 `--max-quadros 50` | **0** | 50 (exatos) | 41,7 | 66,3 | 0,0% (0/50) |
| v01 SIGINT aos ~8 s (`timeout -s INT`) | **0** | 84 | 75,6 | 98,6 | 0,0% (0/84) |

- As 3 corridas `--uma-passagem`/`--max-quadros` saíram SOZINHAS
  com código 0 e imprimiram `--- Estatisticas finais ---` +
  `Encerrado.` — o loop infinito está domado para corridas
  automatizadas. O aviso do P0-3 imprimiu nas 5 corridas:
  `Aviso: a janela de controle nao abriu (winit EventLoopError:
  ... neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is
  set.); o programa segue sem interface — sem previa na tela e sem
  teclas.` — e o programa seguiu sem interface, sem pânico.
- SIGINT: 1.ª tentativa falhou por erro MEU no teste (o `kill`
  foi ao PID da subshell, não ao do binário — o programa nunca
  recebeu o sinal). Repetido com o PID certo: `Interrompido
  (SIGINT); a encerrar...` + estatísticas + `Encerrado.`, RC 0
  (`timeout -s INT --preserve-status 8`).
- ms/quadro: as médias 30,0–44,3 e os p90 64,5–66,7 estão ACIMA
  dos 23,7–23,9 ms da CMP — medidos com `load average` 5,06 numa
  máquina de 4 CPUs, com outra frente a correr um vídeo em
  paralelo (82,7% CPU, `snapshot_fase3/contato_visual --video
  v07`, visto no `ps` às 23:08 UTC). Warp e geométrico deram
  praticamente o mesmo (41,2 vs 44,3 ms), por isso o modo não
  explica a diferença; a carga paralela sim. A CMP media passagens
  em estado estacionário (50–75 s); aqui é uma passagem única com
  aquecimento incluído. O p90 com janela continua por medir (E8).

### Deteção do v01 ≈ 0% — verificado, NÃO é regressão minha

O 1,0% do v01 pareceu um bug da minha reestruturação — investiguei
com uma probe temporária (apagada depois: `tests/probe_deteccao.rs`
+ `examples/probe.rs`): 0/60 em 4 condições (nativo 960x540 e
640x480 × timestamps de vídeo e de parede), frames reais
(brilho médio 111,6, quadro 0 com md5 idêntico ao do ffmpeg
direto), 0 erros do detector — e o MESMO resultado com o crate
`mediapipe` chamado diretamente, sem o wrapper `Detector`.
A prova decisiva: o binário da Fase 1 (`poc/target/release/
poc_fase1`, intocado) corre HOJE no v01 sozinho e dá
`detecao=0/60 (0.0%, Python 0.0%)` — **o Python de referência
também deteta 0,0% no v01** — enquanto no v05/v06/v07 dá 60/60
(100%). O v01 é um vídeo em que o rosto (quase) não é detetado
por ninguém; o programa completo detetou 5/500 (1,0%) e o meu
`--max-quadros 50` 0/50 nos primeiros 50 quadros. Nada a corrigir
no meu código; fica o facto registado (ver §Decisão necessária 2).

## Não testado e motivo

- **`cargo test --release` completo (RC 0):** bloqueado pelo teste
  `b4_alocacoes_por_quadro_medidas` da outra frente (ver
  §Problemas 1). Os meus 23 testes passam isolados; o `clippy
  --all-targets` e o `build` passam.
- **p90 com janela (B4):** sem janela neste servidor (o P0-3
  continua a falhar sem DISPLAY, por desenho) — só E8 / Tony-PC.
- **Fallback do `run_native` no Windows:** o `run_native` no
  `main` é o caminho certo no Windows (o winit aceita-o lá), mas
  só o E8 prova que a janela abre e que o loop na thread corre bem
  com a câmera nokhwa. No Linux sem DISPLAY, o caminho sem-UI
  está provado (5 corridas).
- **SIGINT com a janela aberta (Windows):** o loop põe `sair` e a
  UI fecha-se no próximo quadro (mecanismo existente, não alterado)
  — não testável sem janela aqui.
- **Gravação com `--max-quadros`/`--uma-passagem`:** o `quadros()`
  do gravador só foi testado sem gravar (0); uma corrida com `R`
  + `--uma-passagem` não foi feita (o `parar()` no `encerrar()`
  já existia e não foi tocado).
- **Webcam ao vivo:** sem `/dev/video` aqui; só E8.

## Problemas

1. **`cargo test --release` completo RC 101 — NÃO é meu:**
   `tests/buracos_fase3.rs:545` (`b4_alocacoes_por_quadro_medidas`,
   outra frente): `líquido por sessão demasiado alto: -5681287 B`
   — o teste mede alocações líquidas por sessão e o valor deu
   NEGATIVO (−5,68 MB libertados a mais do que alocados na janela
   de medição), o que rebenta o assert dele. 24 dos 25 testes
   desse ficheiro passam. O `cargo test` para no primeiro alvo
   com falha, por isso `buracos_fase3_warp` e `unidades` nem
   chegaram a correr nessa invocação. NÃO toquei no ficheiro
   (ordem) — é da frente dos buracos. Numa ronda anterior do vigia
   o mesmo `cargo test` falhava a COMPILAR esse ficheiro (2 erros:
   `corr.dist_centro` privado e `CameraVirtual` sem `Debug`) — a
   outra frente já os corrigiu sozinha entretanto
   (`estatisticas().dist_centro`, `match` em vez de `expect_err`).
2. **Vigário 1.ª ronda — `cargo: command not found` (RC 127):**
   o vigia corria com `nohup` e PATH mínimo, sem `~/.cargo/bin`.
   Corrigido no script (`export PATH="$HOME/.cargo/bin:$PATH"`) e
   relançado; a ronda também correu o vídeo com o binário VELHO
   (`--uma-passagem` desconhecido, RC 2) porque o build nunca
   tinha corrido.
3. **Teste do fade errado (meu):** `atualizar_fade(1.0, 0.0, 0.6,
   Gradual)` NÃO dá −0,2 — `0,6 / 0,1` é 5,999… em vírgula
   flutuante e o `floor` dá 5 passos, não 6. A implementação está
   certa (fiel ao Python, que acumula passos de 0,1 s); a
   expectativa do teste é que estava errada. Corrigido para
   0,65 s (6 passos) com o motivo em comentário. 22/23 passavam;
   agora 23/23.
4. **E0277 `Box<dyn Error>` não é `Send` (meu):** o `executar_loop`
   a devolver `Result<(), Box<dyn Error>>` não compilava numa
   thread (ver §Feito 1). Corrigido para `Result<(), String>`.
5. **Aviso novo do `cargo build` (meu, corrigido):** cast direto
   de função para inteiro no handler SIGINT — agora
   `as *const () as sighandler_t` (sugestão do compilador).
6. **Modo herdado do `config.json`:** a corrida v05 sem `--modo`
   arrancou em `geometric` — a corrida v01 anterior tinha
   auto-trocado para geométrico (`Lento (42 ms)`) e o `encerrar()`
   salvou o `config.json` com esse modo. Comportamento desenhado
   (o config persiste), não bug — mas quem lê o banner do v05 sem
   saber isto pensa que o warp falhou. Com `--modo warp` o v05
   deu 41,2 ms (idem ao geométrico).
7. **RAM:** o vigia esperou janelas ≥ 500 MB (disponível oscilou
   229–1756 MB; 1.ª ronda arrancou com 1145 MB, 2.ª com 1333 MB,
   3.ª com 1342 MB). `CARGO_BUILD_JOBS=1`, `--offline`
   (o `libc` novo resolveu da cache, sem rede). Nenhum processo
   alheio encerrado; o runtime reiniciou a meio da 1.ª ronda do
   vigia da CMP, não desta.

## Decisão necessária

1. **`cargo test --release` completo:** fica com RC 101 por causa
   do `b4_alocacoes_por_quadro_medidas` da frente dos buracos
   (líquido negativo −5,68 MB). Aceita-se o RC 101 com os meus 23
   testes a passar isolados + clippy/build RC 0, ou a frente dos
   buracos corrige o assert/medidor dela primeiro? Não mexo no
   ficheiro dela sem ordem.
2. **v01 com deteção ≈ 0%:** o Python de referência deteta 0,0%
   no v01 e o nosso programa 1,0% (5/500). É o vídeo que é — ou há
   alguma coisa no v01 (pessoa de lado? rosto pequeno?) que devia
   entrar na lista de pendências? O `dist_centro`/`rosto_pequeno`
   da P1 não foi chamado a isto; fica registado.
3. **ms/quadro de passagem única acima de 33 ms sob carga
   paralela (30,0–44,3 ms, p90 64,5–66,7):** re-medir com a
   máquina quieta antes de concluir alguma coisa sobre o B4, ou
   aceita-se que a passagem única com aquecimento não é comparável
   com a média em estado estacionário da CMP (23,7–23,9 ms)?
4. **Embalagem do ONNX Runtime (da CMP, por decidir):** continua
   por decidir — o binário precisa de `ORT_DYLIB_PATH` em runtime;
   sem ele entra em pânico no arranque. Nada feito aqui.
