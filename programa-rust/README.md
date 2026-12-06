# programa-rust/ — O PROGRAMA (RUST)

Isto aqui **é o programa**: o **Contato Visual em Rust** —
contato ocular ao vivo na CPU, Windows 10/11, sem pagamento,
sem assinatura, sem cartão. Ele pega a imagem da webcam, corrige
o olhar para a câmera e entrega a imagem corrigida numa câmera
virtual (OBS Virtual Camera), para usar no Zoom, Meet e Teams.

É a transfusão do Python v1.2 (congelado em `../programa/`)
para Rust: o mesmo programa, a mesma função, os mesmos
parâmetros — noutra tecnologia, mais rápido.

## Estado (2026-12-06)

| Fase | Estado |
|---|---|
| Fase 1 — prova de conceito | **PASSOU** (478 landmarks, 0,000 px vs Python, 9–11 ms/quadro) |
| Fase 2 — transfusão completa | **COMPLETA** |
| Fase 3 — verificação por execução | **COMPLETA** (56/56 testes, bateria 28/28) |

Números medidos no binário `target/release/contato_visual`
(md5 `a213c4e3274c8bccb0afd48dc6b19b49` — o binário **não** está
neste repositório; ver `evidencias/`):

- Médias por quadro: **14,5–17,3 ms** (overlay 14,5;
  geométrico 15,3; warp 17,3).
- p90: **0/7 vídeos acima de 33 ms** em todos os modos.
- RSS: **~166 MiB**.
- Deteção idêntica ao Python em todos os vídeos.
- B12: checkbox G bloqueado durante a contagem de 5:00.
- overlay_perfil ligado por padrão (correção do overlay em
  perfil: v03 0,0% → 92,8%, v07 2,6% → 99,6%).
- Fix do resize: 13,9 → 7,6 ms/quadro, saída byte-idêntica.

**Só falta o E8** — o teste ao vivo no PC do Tony (webcam de
verdade, Windows). Ver `../teste-ao-vivo/`.

## Arquivos

| Arquivo / pasta | O que é |
|---|---|
| `src/` (13 ficheiros) | O código: `main.rs`, `correcao.rs`, `ui.rs`, `overlay.rs`, `gravacao.rs`, `contato.rs`, `webcam.rs`, `deteccao.rs`, `camera_virtual.rs`, `config.rs`, `cli.rs`, `tipos.rs`, `lib.rs`. |
| `tests/` (10 ficheiros) | Os testes: 56/56 (3 ignorados por desenho), incluindo `bench_resize.rs` (prova do fix do resize) e `diagnostico_v06.rs`. |
| `Cargo.toml` / `Cargo.lock` | O crate: dependências pinadas (`ort`, `mediapipe` via PoC). |
| `CONTRATO.md` | O contrato da transfusão: o que o Rust tem de fazer (e como se verifica). |
| `EMPACOTAMENTO_ONNX_WINDOWS.md` | Como empacotar os modelos ONNX no Windows. |
| `RELATORIO_COMPILACAO.md`, `STATUS_FASE2.md`, `VERIFICACAO_FASE2.md`, `VERIFICACAO_FASE2_ADENDO_P1.md` | Relatórios da Fase 2. |
| `RELATORIO_BURACOS_FASE3.md`, `RELATORIO_CODIGO_FASE3.md`, `RELATORIO_MEDICAO_FASE3.md` | Relatórios da Fase 3. |
| `RELATORIO_BATERIA_FIX.md` **[EXECUÇÃO]** | Bateria 28/28 no binário md5 a213c4e3…; médias 14,5–17,3 ms; p90 0/7 acima de 33 ms. |
| `RELATORIO_DETECCAO_FIX.md` **[EXECUÇÃO]** | Fix da deteção, medido no binário. |
| `RELATORIO_OVERLAY_PERFIL_V06.md` **[EXECUÇÃO]** | overlay_perfil ON; correção overlay v03 0,0% → 92,8%, v07 2,6% → 99,6%, v06 62,8% → 97,0%. |
| `RELATORIO_CONSOLIDACAO_FASE3.md` **[EXECUÇÃO]** | Consolidação da Fase 3. |
| `PARIDADE_V3_*.md` (5 docs) | Auditoria de paridade V3 contra o AICONTACT (A1–A75), os buracos B1–B18, os parâmetros e as telas/serviços + o inventário desta árvore (`PARIDADE_V3_INVENTARIO_DOCS.md`). |
| `AUDITORIA_PARIDADE_V3_RUST.md` | A auditoria-síntese da paridade V3 (363 linhas — inclui o spot-check do coordenador executado, §7.1). |
| `*.py` / `*.sh` (8 scripts) | O harness da bateria/comparação (`rodar_bateria_fix.sh`, `medir_7_videos_3_modos.py`, etc.). |
| `evidencias/` (4 ficheiros) | Evidência JSON da execução: `resumo_bateria.json`, `binario.md5`, `resumo_medicao.json`, `resultados_calculo.json`. |

## Compilar e rodar (resumo)

1. Instalar o Rust (estável) no Windows.
2. `cargo build --release` dentro desta pasta.
3. Baixar os modelos para o sítio indicado em
   `EMPACOTAMENTO_ONNX_WINDOWS.md` — **os modelos não estão
   neste repositório** (regra A9: nada de pesos no GitHub).
4. Rodar `target/release/contato_visual` (`.exe` no Windows).

Testes: `cargo test` (56/56). Bateria nos 7 vídeos:
`rodar_bateria_fix.sh` (os vídeos não estão no repositório —
ver o `README.md` da raiz).

## Atenção

- **`target/` NÃO está neste repositório** (~1,8 GiB de
  artefactos de compilação, incluindo o binário). Regenera-se
  com `cargo build --release`. **Nenhum binário vai ao GitHub.**
- **`config.json` NÃO está aqui** (contém caminho absoluto
  local); os defaults vivem em `src/config.rs` (incl.
  `overlay_perfil: true`).
- Os logs brutos de medição (`medicao_*/`) não entram — a
  evidência são os 4 relatórios `[EXECUÇÃO]` + os JSONs em
  `evidencias/` + a auditoria.
