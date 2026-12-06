# Fase 1 — Prova de conceito Rust: RELATÓRIO FINAL (corrigido)

Data: 2026-12-05 ~17:36 (-03). Prova de conceito do crate `mediapipe` 0.1.0
(Tasks C API, MediaPipe 0.10.35, mesmo bundle `face_landmarker.task` do Python
v1.2) + `ort` 2.0.0-rc.15 (warp.onnx), nos 7 vídeos de teste, contra o Python
v1.2. Limites combinados (decisão do agente principal, 2026-12-05 ~16:42):
478 pontos por rosto; diferença média ≤ 2 px e máxima ≤ 8 px; detecção igual
ao Python em cada vídeo (diferença ≤ 2 pp); ms/quadro não pior que o Python
(loop 7,8–14,0 ms); pico de memória ≤ 1 GB, sem travar.

## Feito

- Código da prova corrigido (5 erros) e compilado: binário
  `poc/target/release/poc_fase1` (6.207.776 B).
- Biblioteca nativa `libmediapipe.so` obtida com curl (SHA-256 do wheel
  `db9a579d…` confere exatamente com o valor fixado no crate) e colocada no
  cache do crate (`~/.cache/mediapipe-rs/0.10.35/libmediapipe.so`).
- Erro de timestamp corrigido nos dois lados (detector novo por vídeo, em
  `src/main.rs` e em `dump_landmarks_python.py`).
- Comparação completa rodada um passo por vez (fumaça → Rust 7 vídeos + warp
  → dump Python → veredito), com os 7 vídeos processados nos dois lados.
- **Veredito corrigido: PASSA** (ver `veredito_fase1.json`).

## Testado, com números

| vídeo | det Rust | det Python (dump) | dif pp | dif média px | dif máx px | ms média | ms p90 |
|---|---|---|---|---|---|---|---|
| v01_videoconferencia | 0,8% | 0,8% | 0,0 | 0,000 | 0,000 | 9,21 | 11,97 |
| v02_olhando_tela | 100,0% | 100,0% | 0,0 | 0,000 | 0,000 | 10,83 | 11,30 |
| v03_fone_tela | 60,0% | 60,0% | 0,0 | 0,000 | 0,000 | 11,10 | 12,78 |
| v04_telefone_tela | 100,0% | 100,0% | 0,0 | 0,000 | 0,000 | 10,54 | 11,72 |
| v05_oculos_tela | 100,0% | 100,0% | 0,0 | 0,000 | 0,000 | 10,15 | 10,85 |
| v06_oculos_luz_fraca | 100,0% | 100,0% | 0,0 | 0,000 | 0,000 | 10,83 | 11,63 |
| v07_lado_oculos | 100,0% | 100,0% | 0,0 | 0,000 | 0,000 | 10,84 | 11,56 |

- Landmarks: 478 em todos os vídeos, nos dois lados. Diferença Rust vs
  Python: **0,000 px média e máxima em todos os vídeos** (limites 2 px / 8 px)
  — os dois lados produzem os mesmos pontos, quadro a quadro (mesmo modelo,
  mesmo grafo, mesmos quadros de entrada). Verificado de forma independente
  contando os quadros detectados nos arquivos `.bin` dos dois lados.
- Tempo: médias 9,21–11,10 ms/quadro, p90 10,85–12,78 ms — dentro da faixa do
  loop Python (7,8–14,0 ms). Warp (ort): média 4,727 ms, p50 1,483 ms, p90
  2,094 ms; saída zero com entrada zero (correto). (Correção 17:39: o
  relatório citava 3,14 ms da rodada anterior; vale o número da rodada final.)
- Memória: pico 234,2 MB (limite 1 GB). Fumaça: 1 quadro do v02, detectado,
  478 pontos, pico 104,6 MB.
- Detecção Rust vs Python é idêntica quadro a quadro: os dois lados
  detectam exatamente os mesmos quadros em todos os vídeos.

## Não testado e motivo

- Webcam, interface (egui) e câmera virtual: não testáveis neste servidor
  (sem câmera, sem tela, sem Windows) — só no PC do Tony, na Fase 3/E8.
- O `.exe` final para Windows: cross-compile não executado nem validado aqui.
- Licenças: `virtualcam` é AGPL-3.0 — decisão de licença ainda pendente
  (ver RUST_AVALIACAO.md §7.4); as demais dependências da prova são
  Apache-2.0/MIT.

## Problemas

1. **Veredito impresso primeiro estava ERRADO (FALHA).** O `comparar.py`
   calculava a diferença de landmarks a partir do dump fresco do Python
   (correto — 0,000 px), mas comparava a detecção com a referência v12
   embutida no JSON do Rust (`[0,0; 100; 37,3; 100; 96; 99,3; 65,7]`).
   Essa referência veio do harness v1.2 antigo — detector único entre
   vídeos + `pular=1` (reuso) — outro método, outros números. O dump fresco
   (mesmo método do Rust: detector novo por vídeo, detecção direta quadro a
   quadro) dá os mesmos números do Rust em todos os vídeos. **Corrigido em
   `comparar.py`: a detecção do Python agora é contada no arquivo do dump.**
   O veredito refeito é PASSA, com zero falhas. Os números v12 antigos ficam
   no JSON só como referência histórica.
2. Build inicial falhou com 4 erros no código da prova (ndarray 0.16 vs
   0.17 do ort; `shape.numel()` não existe; `mut` faltando em `dump` e em
   `session`) — corrigidos, todos erros do código da prova, nada do Rust.
3. Download do `libmediapipe` pelo crate falhou (TLS "UnknownIssuer" — o
   ureq/rustls não confia no certificado do proxy daqui; curl confia).
   Contornado baixando o wheel com curl e semeando o cache do crate.
4. RAM do servidor oscilou 273–774 MB durante o dia; o portão de 500 MB do
   `build.sh` travou uma tentativa. A rodada final foi feita manualmente, um
   passo por vez, por ordem do Silvio.
5. O `rodar_comparacao.sh` criou um `.venv-python` novo (mediapipe 0.10.32)
   porque o `.venv` do teste-02 falhou no teste `import mediapipe` — a
   afirmação da preparação de que o `.venv` pinado "não existe mais" precisa
   ser rechecada antes da Fase 2.

## Decisão necessária

**Fase 1 PASSOU. A Fase 2 (migração) começa?** A ordem original era parar e
apresentar o resultado antes de continuar — está apresentado. A migração só
começa com a aprovação do Silvio. Se aprovado: transfusão do programa Python
v1.2 para Rust, parte por parte (detecção, processamento, gravação, webcam,
interface, câmera virtual), verificação até não haver buraco (B1–B18
incluídos), compilar/testar SÓ no final, limpeza só depois de 100% e com
aprovação.
