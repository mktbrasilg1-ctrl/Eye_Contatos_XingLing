# csharp-parado/ — A TENTATIVA EM C# / UNITY (PARADA)

Isto **não é o programa**. Isto é a tentativa de reconstruir o
Contato Visual em **C# com Unity** — o caminho que foi
ordenado antes do Rust e ficou **parado por bloqueio de licença
do Unity neste servidor** (o Unity Editor não corre aqui sem a
licença; a instalação de 12,2 GiB ficou fora do repositório).

O programa atual é o Rust (`../programa-rust/`). Isto fica aqui
só como **referência**: o plano, a especificação, a avaliação
que escolheu o Rust e o PoC da Fase 1.

## Arquivos

| Arquivo / pasta | O que é |
|---|---|
| `PLANO_DESENVOLVIMENTO.md` | O plano de desenvolvimento (C# + Rust). |
| `ESPECIFICACAO_CSHARP.md` | A especificação do programa em C#. |
| `RUST_AVALIACAO.md` | A avaliação que escolheu o Rust em vez do C#. |
| `RELATORIO_E0.md` | Relatório E0 (preparação). |
| `INSTRUCOES_MIGRACAO_RUST.md` | A ordem de execução da migração para Rust. |
| `PESQUISA_MEDIAPIPE_UNITY.md` | Pesquisa do MediaPipe no Unity. |
| `ContatoVisual/` | O esqueleto Unity: `ProjectSettings/ProjectVersion.txt` + os 3 modelos MediaPipe TFLite em `Assets/StreamingAssets/mediapipe/` (`face_detection_short_range.tflite` 229.746 B, `face_landmark.tflite` 1.242.398 B, `iris_landmark.tflite` 2.640.568 B). As pastas `Assets/Scenes/` e `Assets/Scripts/` estão vazias. |
| `poc/` | O PoC da Fase 1 (Rust): `src/main.rs`, `Cargo.toml`/`Cargo.lock`, `RELATORIO_PREPARACAO_FASE1.md`, `resultados/` (relatório, JSONs e log da Fase 1 — **PASSOU**: 478 landmarks, 0,000 px vs Python) e os scripts de comparação. |

## O que ficou de fora (e por quê)

- **`instalacao/` (12,2 GiB)** — Unity Editor 7,1 GB + pacotes
  (`Unity-2022.3.62f1.tar.xz`, `MediaPipeUnityPlugin-all.zip`,
  `MediaPipeUnity.0.16.3.unitypackage`, UnityHub AppImage).
  Só os relatórios vão.
- **`poc/target/` (210 MB)** — artefactos de compilação do PoC.
- **`poc/.venv-python/` (629 MB)** — venv do PoC.
- **`poc/tmp/` (46 MB)** — artefactos de extração de wheel.
- **`poc/resultados/*.bin` (14 ficheiros, 18,6 MB)** — landmarks
  regeneráveis (vídeos + código do PoC).
- **`CAMERA_VIRTUAL_LICENCA.md` (20.468 B)** — tema fechado por
  ordem do Silvio; não entra.
