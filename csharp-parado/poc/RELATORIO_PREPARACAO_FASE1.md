# RELATÓRIO — PREPARAÇÃO DA PROVA DE CONCEITO RUST (Fase 1)

**Data:** 2026-12-05 · **Frente:** FASE 1-PREP · **Decisão do Silvio (~16:39):** vamos de Rust.
**Documentos lidos inteiros:** `INSTRUCOES_MIGRACAO_RUST.md`, `RUST_AVALIACAO.md` (542 linhas),
`PLANO_DESENVOLVIMENTO.md`.
**Limites da Fase 1 (decisão por delegação, ~16:42 — trava LIBERADA):** 478 pontos por rosto;
diferença média ≤ 2 px e máxima ≤ 8 px vs Python; detecção igual ao Python por vídeo (± 2 pp);
ms/quadro não pior que o Python (loop sem janela 7,8–14,0 ms); pico de memória ≤ 1 GB, sem travar.
Se algum limite estourar, a prova FALHA — parar e apresentar.
**Fase 2 decidida (~16:41):** compilar/testar SÓ NO FINAL (ordem original das 16:28) — não muda
esta preparação.

---

## Feito

- **Projeto da prova criado** em `~/workspace/prototipo-teste/teste-03/poc/`:
  | Arquivo | O que é |
  |---|---|
  | `Cargo.toml` | Pacote `poc_fase1`; crate `mediapipe` **=0.1.0 fixada** (rota primária); `ort =2.0.0-rc.15` já com `load-dynamic` e SEM `download-binaries` (o download padrão do ort-sys está bloqueado aqui — cdn.pyke.io 403); `ndarray =0.16`; `opt-level = 2`. Sem dependências de UI/webcam/câmera virtual — a Fase 1 mede só o motor + o warp. |
  | `src/main.rs` (19.606 B) | Carrega o bundle, roda `detect_for_video` quadro a quadro nos 7 vídeos (decodificação via ffmpeg CLI em pipe, SEM carregar o vídeo inteiro na RAM), mede detecção %, ms/quadro (média/p50/p90, sem o 1º quadro de warmup), fps do loop, nº de landmarks; grava `landmarks_<video>.bin` (f32 LE, [quadro][478][x,y,z] em pixels, mesma conversão do Python `p.x*w, p.y*h, p.z*w`; quadro sem detecção = NaN); modo `--fumaca` (1 quadro do v02); fase B opcional `--com-warp` (warp.onnx via ort, 100 inferências, entrada zero → flow zero); pico de memória via `/proc/self/status` (VmHWM); JSON `resultados_fase1.json` escrito à mão (sem serde, para manter a árvore mínima). Mesmas opções do Python v1.2: `running_mode=VIDEO`, `num_faces=1`, delegate CPU, confianças padrão 0,5/0,5/0,5. Baseado no fonte do teste interrompido da avaliação (`~/.cache/rust-avaliacao/teste/`), adaptado para os 7 vídeos. |
  | `dump_landmarks_python.py` | Dump dos landmarks do Python v1.2 no MESMO formato binário (necessário: nenhum JSON do Python guarda landmarks por quadro). Mesmas opções, mesmos timestamps, mesma conversão para pixels. Não modifica nada do teste-02. |
  | `comparar.py` (só stdlib) | Lê os dois .bin + o JSON do Rust, calcula diferença média/máxima em px (só nos quadros em que AMBOS detectaram, x/y), compara detecção % e ms/quadro com os limites, e dá o veredito **PASSA/FALHA** em `veredito_fase1.json` (sai com código 1 se FALHA). |
  | `build.sh` | Build com os portões embutidos: recusa se o download/extração do Unity estiver rodando e recusa se RAM disponível < 500 MB. Variáveis: `CARGO_TARGET_DIR=poc/target`, `TMPDIR=poc/tmp` (disco grande), `CARGO_BUILD_JOBS=1`, `PATH` com `~/.cargo/bin`. |
  | `rodar_comparacao.sh` | Roda tudo na ordem quando os portões passarem: build → fumaça → comparação Rust (7 vídeos + warp, `ORT_DYLIB_PATH` apontado para a lib já extraída) → dump Python (recria o venv se preciso) → veredito. |
- **Licenças conferidas** (nos `Cargo.toml` das fontes em cache no `~/.cargo/registry`):
  | Crate | Versão | Licença |
  |---|---|---|
  | `mediapipe` | 0.1.0 | Apache-2.0 |
  | `ort` | 2.0.0-rc.15 | MIT OR Apache-2.0 |
  | `tract` (fallback) | 0.23.11 | MIT OR Apache-2.0 |
  | `nokhwa` | 0.10.11 | Apache-2.0 |
  | `egui` | 0.38.0 | MIT OR Apache-2.0 |
  | `slint` | 1.19.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
  | **`virtualcam`** | **1.0.0** | **AGPL-3.0 — confirmado. Só documentado, nada decidido (decisão do Silvio, pendente).** |
- **Fase 0 — ambiente re-medido** (antes de usar qualquer dado): Rust já instalado em
  `~/.rustup` + `~/.cargo` (disco grande, NÃO movido); `cargo`/`rustc` fora do PATH
  (usar `export PATH="$HOME/.cargo/bin:$PATH"`); toolchain stable 1.100.1;
  `CARGO_TARGET_DIR` e `TMPDIR` no disco grande (`/home/hatch`, btrfs, **140 GB livres**);
  `/tmp` é tmpfs de 512 MB (296 MB livres — NÃO usado para build).
- **Vídeos medidos com ffprobe** (não assumidos): v01 960×540 25 fps 500 quadros;
  v02 960×540 25 fps 396 quadros (15,84 s); v03 960×540 25 fps 488 quadros;
  **v04 960×540 30 fps 277 quadros** (não 25 fps — o código usa o fps real por vídeo
  para o timestamp); v05 960×540 25 fps 500 quadros; v06 960×540 25 fps 495 quadros;
  **v07 540×960 25 fps 500 quadros (VERTICAL — retrato, não 960×540)**. O código lê
  largura/altura/fps por vídeo via ffprobe — nada fixo em 960×540.
- **Modelo verificado:** `teste-02/programa/modelos/face_landmarker.task`, 3.758.596 B,
  md5 `b0e7274907a1644404fef66b28dd6d85` (igual ao oficial Google). Original NÃO copiado
  nem movido — o programa aponta o caminho dele. `libonnxruntime.so.1.32.0` presente:
  34.824.680 B em `~/.cache/rust-avaliacao/wheel/onnxruntime/capi/`. `ORT_DYLIB_PATH`
  é a variável que o `ort` load-dynamic lê (confirmado no fonte do crate).
- **API do crate `mediapipe` 0.1.0 conferida no fonte em cache:** `FaceLandmarkerResult.landmarks:
  Vec<Vec<NormalizedLandmark>>` (478 por rosto), `point.x()/y()/z()`, `to_pixels(size)`,
  `build_for_video()`, `detect_for_video(&img, Timestamp::from_millis(..))`,
  `Image::from_rgb(Size, &[u8])`; defaults do builder: detecção 0,5 / presença 0,5 /
  tracking IoU 0,5 (= padrões do MediaPipe/Python); loader com SHA-256 do wheel fixado
  (`db9a579d…`, linux-x86_64) e `MEDIAPIPE_LIB` como override.

## Testado, com números

- **Sintaxe do `src/main.rs`:** `rustc --edition 2021 --crate-type lib` (sem cargo, sem
  dependências — só para parsear): **0 erros de sintaxe**. Os 8 erros restantes são todos
  `E0432`/`E0433` (imports `mediapipe`/`ort` não resolvidos — esperado sem o cargo; só o
  build resolve). `rustfmt` NÃO está instalado (perfil minimal) — não foi usado.
- **`dump_landmarks_python.py` e `comparar.py`:** `ast.parse` OK (sintaxe válida).
- **RAM medida várias vezes durante a preparação (7,7 Gi totais, swap 1,0 Gi com ~487 Mi em uso):**
  132 Mi disponíveis (19:41) → 360 Mi (19:44) → 286 Mi → 375 Mi → **547 Mi (19:46)** →
  **757 Mi (19:47)** → 698 Mi (19:48). Flutua muito conforme os outros agentes terminam;
  nenhum valor é estável. O processo pesado no momento é o `hatch daemon` (RSS ~393 MB).
- **Download do Unity (frente E0) TERMINOU** durante esta preparação: `Unity-2022.3.62f1.tar.xz`
  com 4.150.243.344 B (tamanho parado por 45 s). A frente E0 passou para a EXTRAÇÃO:
  `xz -d` rodando a 95,8% de CPU (PID 22047, desde 19:45). NÃO houve interferência.
- **`/usr/bin/time` NÃO EXISTE neste servidor** (verificado com `ls`): o `-v` pedido nas
  instruções não pode ser usado. Substituto documentado e já implementado no código:
  pico de RSS (VmHWM) lido de `/proc/self/status` no fim da execução.
- **Nenhum Python com mediapipe existe mais neste servidor:** o `.venv` pinado da v1.3
  sumiu (não há `.venv` em teste-02; `.venv-v12-exp` NÃO tem mediapipe; busca por
  `pyvenv.cfg` em `~/workspace` e por diretório `mediapipe` no disco não achou nada).
  O dump Python vai precisar recriar o venv a partir de
  `teste-02/programa/requirements.txt` (mediapipe 0.10.32, onnxruntime 1.32.0, numpy
  2.5.5, opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0) — o `rodar_comparacao.sh`
  já faz isso automaticamente se não achar um Python com mediapipe.

## Não testado e motivo

- **Build (`cargo build --release`) — NÃO tentado.** Dois motivos, os dois registrados:
  1. A frente E0 estava baixando o Unity durante quase toda a preparação e agora está
     EXTRAindo (`xz -d` a ~96% de CPU) — regra: uma tarefa pesada por vez.
  2. RAM disponível instável (132–757 Mi no período); o rustc precisa de 1–2 GB por
     crate pesado e a máquina já faz swap. O `build.sh` só tenta com ≥ 500 MB
     disponíveis E sem outra tarefa pesada — os dois portões estão no script.
- **Teste de fumaça (1 quadro do v02) — NÃO rodado.** Depende do build.
- **Comparação dos 7 vídeos — NÃO rodada.** Depende do build + fumaça. A trava foi
  liberada (~16:42) e os limites estão combinados — o que falta é só o build passar.
- **Fallbacks `ort` e `tract` — NÃO avaliados na prática.** Só entram se o `mediapipe`
  0.1.0 falhar (ordem: `ort`, depois `tract`). O contorno `load-dynamic` do ort
  continua NÃO verificado (o build da avaliação foi interrompido antes de retomá-lo).

## Problemas

1. **RAM é o gargalo e oscila** (132–757 Mi disponíveis em ~7 minutos). Mesmo com o
   portão de 500 MB, um build `-j1` de `mediapipe` + `ort` + `ndarray` pode estourar
   a memória ou demorar muito em swap — é o risco conhecido da avaliação (§6).
2. **`/usr/bin/time` ausente** — a medição de pico de memória usa VmHWM interno
   (implementado), não o comando das instruções.
3. **Venv Python com mediapipe sumiu do servidor** — o dump Python precisa recriar o
   ambiente (download de ~5 pacotes) antes da comparação.
4. **v04 é 30 fps e v07 é vertical (540×960)** — qualquer harness que assuma 25 fps /
   960×540 para todos erra nesses dois; o código desta prova lê os valores reais.
5. **`rustfmt` não instalado** (perfil minimal do rustup) — sem formatação automática;
   irrelevante para o resultado.
6. **Nada foi apagado, movido ou sobrescrito** (Python, mapas, C#); nada de swap/zram
   (bloqueio de plataforma, não tentar de novo); nada de pagamento/conta; nenhum
   processo alheio encerrado — só informado (frente E0: download → extração do Unity).

## Decisão necessária

1. **Quando tentar o build:** os portões estão no `build.sh` (RAM ≥ 500 MB + nenhuma
   outra tarefa pesada). Assim que a extração do Unity terminar e a RAM estiver ≥ 500 MB,
   rodar `./rodar_comparacao.sh` — ele faz build → fumaça → comparação → dump Python →
   veredito. Se o build falhar por RAM, registrar comando + erro e aguardar liberação
   de memória (ou os recursos pedidos ao administrador: mais RAM / liberação de swap).
2. **Nada mais a decidir nesta frente.** Licença da câmera virtual (`virtualcam` AGPL-3.0
   vs fila OBS própria) continua pendente para o Silvio — só vale para as fases 2–4,
   não para a Fase 1.
3. **Prioridade registrada (~16:42):** arrumar a questão do CÓDIGO primeiro — a transfusão
   do programa que funciona para o Rust, com o código certo, resolvendo os 18 buracos
   B1–B18 na nova tecnologia. A Fase 1 é o portão disso: se PASSAR, a transfusão
   continua; se FALHAR, parar e apresentar.

---

*Preparação concluída 2026-12-05 ~19:48. Projeto pronto para o teste de comparação;
build, fumaça e comparação aguardam os portões de RAM/tarefa pesada. Nada foi
declarado como testado sem ter sido.*
