# PARIDADE V3 — INVENTÁRIO PARA A ETAPA 2 (DOCUMENTAÇÃO + ORGANIZAÇÃO)

- **Frente:** D — inventário (ronda do coordenador, Silvio, 2026-12-06 ~02:35)
- **Data do inventário:** 2026-12-06 ~02:37–02:57 (-03)
- **Âmbito:** só LEITURA. Nada foi copiado, movido, apagado ou sobrescrito. A cópia é a Etapa 2, do coordenador. A árvore nova será `~/workspace/upload-organizado-rust/`, construída POR CÓPIA a partir deste inventário.
- **Binário de referência:** `prototipo-teste/teste-03/contato-visual/target/release/contato_visual`, 36.239.008 B, md5 `a213c4e3274c8bccb0afd48dc6b19b49` — **verificado no disco nesta frente**.
- **Estado do programa (contexto):** Fase 1 PASSOU, Fase 2 COMPLETA, Fase 3 COMPLETA; fix da deteção; B12 bloqueado; overlay_perfil ligado; fix do resize; bateria 28/28; 56/56 testes; médias 14,5–17,3 ms; p90 0/7 acima de 33 ms; RSS ~166 MiB. O nosso programa NÃO TEM pagamento — fora por desenho.
- **Regras cumpridas:** nada copiado dele (AICONTACT); sem discussão de licenças (tema fechado); nada para o GitHub nesta ronda; nada declarado como testado que não foi (os números de execução citados são os dos relatórios, sobre o binário com o md5 acima).

## 0. Correção do Silvio (~02:36) aplicada a este inventário

A verificação é **NO EXECUTAR**. Por isso os relatórios de execução do binário atual estão marcados com **[EXECUÇÃO]** em §1 e **têm de ir na árvore nova como evidência**:

| Relatório | Tamanho | md5 | Prova que traz |
|---|---|---|---|
| `RELATORIO_BATERIA_FIX.md` | 13.313 B | `94506b2c9f87ca8337956a6bc5e3e34e` | Bateria 28/28 rc=0 no binário md5 a213c4e3…; médias 14,5–17,3 ms; p90 0/7 acima de 33 ms |
| `RELATORIO_DETECCAO_FIX.md` | 9.157 B | `f452d69fbe2bfe9890d55949f959011e` | Fix da deteção, medido no binário |
| `RELATORIO_OVERLAY_PERFIL_V06.md` | 7.700 B | `3291f6deb04ab37a88e7cd6844204716` | overlay_perfil ON; correção overlay v03 0,0% → 92,8%, v07 2,6% → 99,6%, v06 62,8% → 97,0% |
| `RELATORIO_CONSOLIDACAO_FASE3.md` | 25.251 B | `5cef258f5d220baf3e5fa3f31b29019e` | Consolidação da Fase 3 |

A referência **PRINCIPAL** da verificação é o programa DELE (AICONTACT), através dos mapas A1–A75 (75 itens, `~/workspace/icontact/INDICE_ITENS_AICONTACT.md`); o Python v1.2 é referência **SECUNDÁRIA**. Não se tentou executar o `AICONTACT.exe` aqui (Windows/Unity, não corre neste Linux; o uso dele passa pelo PayPal) — o lado dele é verificado pelos mapas A1–A75. Os 4 relatórios acima + os JSONs de evidência em §1.3 são a prova de execução do NOSSO lado.

---

## 1. Programa Rust — `~/workspace/prototipo-teste/teste-03/contato-visual/`

Total da pasta no disco: **1.963.742.381 B (~1,83 GiB)** — quase tudo é `target/` (ver §1.4). O que vai para o GitHub é **~1,20 MB**.

### 1.1 VAI — fonte (núcleo: 988.014 B)

**`src/` — 13 ficheiros, 416.661 B:**

| Ficheiro | Bytes | Estado |
|---|---|---|
| `src/main.rs` | 71.261 | atual (Dec 6 02:39) |
| `src/correcao.rs` | 103.967 | atual |
| `src/ui.rs` | 55.989 | atual (Dec 6 00:07; B12 bloqueado aqui) |
| `src/overlay.rs` | 47.300 | atual |
| `src/gravacao.rs` | 31.729 | atual |
| `src/contato.rs` | 25.600 | atual (Dec 6 00:07) |
| `src/webcam.rs` | 18.341 | atual |
| `src/deteccao.rs` | 16.934 | atual |
| `src/camera_virtual.rs` | 16.252 | atual |
| `src/config.rs` | 14.383 | atual (Dec 6 02:33; overlay_perfil=true no default) |
| `src/cli.rs` | 9.923 | atual |
| `src/tipos.rs` | 4.374 | atual (Dec 6 00:22) |
| `src/lib.rs` | 608 | atual |

**`tests/` — 10 ficheiros, 142.007 B** (56/56 testes, 3 ignorados por desenho):

| Ficheiro | Bytes | Estado |
|---|---|---|
| `tests/buracos_fase3.rs` | 53.147 | atual |
| `tests/unidades.rs` | 18.577 | atual |
| `tests/exp_deteccao.rs` | 12.300 | atual |
| `tests/diagnostico_v06.rs` | 10.780 | atual (Dec 6 02:39) |
| `tests/bench_resize.rs` | 10.657 | atual (Dec 6 02:39; prova do fix do resize) |
| `tests/buracos_fase3_warp.rs` | 8.895 | atual |
| `tests/correcao_bateria_warp.rs` | 8.214 | atual |
| `tests/correcao_bateria_geometrico.rs` | 6.716 | atual |
| `tests/correcao_bateria_overlay.rs` | 6.631 | atual |
| `tests/diagnostico_overlay.rs` | 6.090 | atual |

**Raiz do crate — 335.352 B:**

| Ficheiro | Bytes | md5 | Estado |
|---|---|---|---|
| `Cargo.toml` | 2.903 | `cc734d4da213f7aaa4a4a37301f12ede` | atual |
| `Cargo.lock` | 139.297 | `2ef938d357be52c0ee0a19c120e9c55d` | atual |
| `CONTRATO.md` | 7.431 | `c6e0fdc4ff0cec2f6ef00991e876899c` | atual |
| `EMPACOTAMENTO_ONNX_WINDOWS.md` | 25.739 | `df0b68b3d5f6ecef3be8a809585b40eb` | atual |
| `RELATORIO_COMPILACAO.md` | 15.434 | `35ae2a0b9ecbd1a0837e055c9be2cadd` | atual |
| `STATUS_FASE2.md` | 15.367 | `0de243d8c5496ac724b19f300f303c8f` | atual |
| `VERIFICACAO_FASE2.md` | 39.830 | `c363e6e794522d8e1856e384ebb222c4` | atual |
| `VERIFICACAO_FASE2_ADENDO_P1.md` | 37.999 | `ff219f66223df1511a83240e7b2a855c` | atual |
| `RELATORIO_BURACOS_FASE3.md` | 16.990 | `3690a94e32cf0419a2d09200cb8f2bf1` | atual |
| `RELATORIO_CODIGO_FASE3.md` | 16.590 | `bf7aa1e6703f9b4d71502f6311c60c65` | atual |
| `RELATORIO_MEDICAO_FASE3.md` | 20.231 | `4b0a011012f0dffdffb94c7147d7e85a` | atual |
| `RELATORIO_BATERIA_FIX.md` **[EXECUÇÃO]** | 13.313 | `94506b2c9f87ca8337956a6bc5e3e34e` | atual |
| `RELATORIO_DETECCAO_FIX.md` **[EXECUÇÃO]** | 9.157 | `f452d69fbe2bfe9890d55949f959011e` | atual |
| `RELATORIO_OVERLAY_PERFIL_V06.md` **[EXECUÇÃO]** | 7.700 | `3291f6deb04ab37a88e7cd6844204716` | atual |
| `RELATORIO_CONSOLIDACAO_FASE3.md` **[EXECUÇÃO]** | 25.251 | `5cef258f5d220baf3e5fa3f31b29019e` | atual |

**Scripts de apoio — 8 ficheiros, 36.114 B** (vão; são o harness da bateria/comparação):

| Ficheiro | Bytes |
|---|---|
| `calcular_centragem_olho.py` | 9.471 |
| `medir_7_videos_3_modos.py` | 7.059 |
| `rodar_bateria_fix.sh` | 3.903 |
| `rodar_bateria_c1.sh` | 3.899 |
| `rodar_7_videos_cmp.py` | 3.558 |
| `resumir_bateria_c1.py` | 3.554 |
| `medir_debito.py` | 3.476 |
| `rodar_7_videos_cmp.sh` | 1.194 |

### 1.2 VAI — auditoria de paridade V3 (outras frentes da mesma ronda, 145.887 B)

Estes 4 documentos foram escritos pelas frentes irmãs durante este inventário (Dec 6 02:39–02:41 -03) e fazem parte da árvore nova, em `programa-rust/`:

| Ficheiro | Bytes | md5 |
|---|---|---|
| `PARIDADE_V3_BURACOS_B1_B18.md` | 32.383 | `45e80a815b3c3fc24e696d62a516d0f8` |
| `PARIDADE_V3_ITENS_A1_A75.md` | 32.632 | `addf7dee4898267f6e34e4753ff5285a` |
| `PARIDADE_V3_PARAMETROS.md` | 46.600 | `33359a8b2955bcd3c115baecdbd988cd` |
| `PARIDADE_V3_TELAS_SERVICOS.md` | 34.272 | `be487d5e2124fe90e6391e3e56896593` |
| `PARIDADE_V3_INVENTARIO_DOCS.md` (este ficheiro) | — | — |

### 1.3 VAI — evidência JSON da execução (69.756 B)

Só estes 4 ficheiros das pastas `medicao_*` vão — são o suporte legível-por-máquina dos 4 relatórios **[EXECUÇÃO]**:

| Ficheiro | Bytes | Conteúdo |
|---|---|---|
| `medicao_bateria_fix/resumo_bateria.json` | 6.759 | Resumo da bateria 28/28 (binário md5 a213c4e3…) |
| `medicao_bateria_fix/binario.md5` | 64 | `a213c4e3274c8bccb0afd48dc6b19b49  target/release/contato_visual` |
| `medicao_fase3/resumo_medicao.json` | 56.449 | Resumo da medição Fase 3 |
| `medicao_fase3/resultados_calculo.json` | 6.484 | Resultados do cálculo Fase 3 |

**Subtotal `programa-rust/` (sem este inventário): 1.203.657 B (~1,15 MB).**

### 1.4 FICA FORA — com justificação

| Item | Tamanho | Justificação |
|---|---|---|
| `target/` | 1.925.876.348 B (~1,83 GiB) | Artefactos de compilação; regenera-se com `cargo build --release`. Inclui o binário atual `target/release/contato_visual` (36.239.008 B, md5 a213c4e3274c8bccb0afd48dc6b19b49) — **nenhum binário vai para o GitHub** (regra da árvore antiga, mantida). |
| `snapshot_fase3/contato_visual` | 36.185.784 B | Binário antigo da Fase 3 (anterior ao fix); substituído pelo binário atual; é binário. |
| `medicao_bateria_fix/` (restante) | 91.268 B no total; ficam fora ~84.445 B | 28 logs por vídeo/modo + `corridas.log` + `portao.log` — logs brutos de execução; a evidência vai nos relatórios + §1.3. |
| `medicao_bateria_fix_antes/` | 87.242 B | Bateria ANTES do fix (comparação histórica); os números antes/depois já estão no `RELATORIO_BATERIA_FIX.md`. |
| `medicao_fase3/` (restante) | 120.484 B no total; ficam fora ~57.551 B | 21 logs por vídeo/modo da Fase 3; resumo vai em §1.3. |
| `medicao_fase3_c1/` | 87.247 B | Repetição C1 da bateria Fase 3; duplicado do `medicao_fase3/` (mesma estrutura, 28 logs + resumos). |
| `medicao_fix_deteccao/` | 13.298 B | 5 logs do fix da deteção; conteúdo consolidado no `RELATORIO_DETECCAO_FIX.md`. |
| `medicao_resize_fix/` (restante) | 7.149 B no total; ficam fora ~0 B de logs? — ver nota | `bateria.log` (4.402) + `v06_warp.log` (2.747): logs do fix do resize; o resultado (13,67 → 7,57 ms, saída byte-idêntica) está no relatório da bateria e no teste `bench_resize.rs`. Nota: por serem só 2 ficheiros pequenos, o coordenador pode optar por incluí-los; por defeito ficam FORA, como os outros logs. |
| `*.log` na raiz | 22 ficheiros, 262.871 B | Logs soltos de build/comparação (`build_cmp.log` 98.456, `verificacao_fase3.log` 39.968, `medicao_bateria_fix_*.log`, `apt_libclang.log`, `rustup_clippy.log`, `rodar_7_videos_cmp.log`, `medir_v01.log`, `verificacao_fase3_c1.log`); transitórios, já consolidados nos relatórios. |
| `__pycache__/` | 12.761 B | Bytecode Python gerado (`medir_7_videos_3_modos.cpython-312.pyc`). |
| `tmp_build/` | 1.794 B | Artefacto temporário de sessão (`.ses` + `buracos_fase3_run/`). |
| `config.json` | 1.737 B | Config de execução: contém **caminho absoluto local** (`arquivo_video: /home/hatch/workspace/repos/.../v07_lado_oculos.mp4`) e estado de execução; os defaults vivem em `src/config.rs` (incl. `overlay_perfil: true`). Não vai. |

---

## 2. Mapas de inspeção

### 2.1 AICONTACT — `~/workspace/icontact/` (total no disco 429.219.977 B; vão **4.670.296 B**)

**VÃO — rondas A1–A5 + índice (160.330 B), md5 idênticos nas 3 cópias (`icontact/`, `teste-02/indicadores/`, `upload-organizado/inspecao-aicontact/`):**

| Ficheiro | Bytes | md5 |
|---|---|---|
| `INSPECAO_AICONTACT_RODADA_A1.md` | 27.123 | `05b8856cb6ed08a987f02a3809158034` |
| `INSPECAO_AICONTACT_RODADA_A2.md` | 31.171 | `9270294086255c4ba107a36e9a153d78` |
| `INSPECAO_AICONTACT_RODADA_A3.md` | 22.317 | `19eeb19cb8746b1b1c5087ec3369636b` |
| `INSPECAO_AICONTACT_RODADA_A4.md` | 30.131 | `3dc6452c606d60762117dc754d65025f` |
| `INSPECAO_AICONTACT_RODADA_A5.md` | 25.019 | `bfe8d348fee083fd045e3ec553874eab` |
| `INDICE_ITENS_AICONTACT.md` | 24.569 | `7a28029cab15ee4dc1f17b7ff41e9654` |

O índice cobre os itens **A1–A75** (75 itens — é a referência principal da verificação, correção ~02:36). As rondas A1–A5 são os relatórios; os 75 itens são o mapa.

**VÃO — evidências A2–A5 (4.506.541 B, sem o `.il` grande):**

| Ficheiro | Bytes | md5 |
|---|---|---|
| `rodadaA2/Assembly-CSharp.il` | 4.439.061 | `f79ad6220f2f81988c9e59ad913a4577` |
| `rodadaA2/CENA_LEVEL0_NOTAS.md` | 4.838 | — |
| `rodadaA2/iris_tracking_cpu.pbtxt` | 3.720 | — |
| `rodadaA2/iris_tracking_gpu.pbtxt` | 5.053 | — |
| `rodadaA2/iris_tracking_opengles.pbtxt` | 4.764 | — |
| `rodadaA2/unityfs_parse.py` | 2.708 | — |
| `rodadaA2/unityfs_parse2.py` | 2.634 | — |
| `rodadaA3/*.py` + `map_mbs_out.txt` (7 ficheiros) | 25.953 | — |
| `rodadaA4/*.py` (5 ficheiros) | 5.509 | — |
| `rodadaA5/*.py` (4 ficheiros) | 12.301 | — |

**FICAM FORA:**

| Item | Tamanho | Justificação |
|---|---|---|
| `rodadaA2/Mediapipe.Runtime.il` | **20.040.039 B** (md5 `df26539409e447996256bfe9b55cef0b`) | **NÃO cabe** — 20 MB excede o limite prático de snapshot (16 MiB por snapshot, chunks ≤ ~4,6 MB); é o `.il` do runtime MediaPipe, não do código dele. Confirmado: 20.040.039 B. |
| `Windows-AICONTACT-PayPal-1.zip` | 121.826.640 B (md5 `b1009e2f4edbaf7d598db9fa31f509df`) | Instalador DELE (zip do programa + PayPal); nada copiado dele; fora por tamanho e por natureza. |
| `extraido/` (todo) | 282.686.427 B | Programa DELE extraído (`AICONTACT.exe` 666.624 B, `UnityPlayer.dll` 31.100.784 B, `Managed/*.dll` 37.630.848 B, `StreamingAssets/mediapipe` 3.696.861 B com os 3 `.tflite` dele, `ffmpeg.exe` 36.226.560 B, `sharedassets0.*` 81,4 MB + 48,7 MB, etc.). Nada disto vai — só os `.il` de evidência e os scripts acima. A pasta `extraido/Windows/` está vazia (0 B). |

### 2.2 Broadcast — `~/workspace/repos/Nvidia_Broadcast_XingLing/inspecao-broadcast/` (total 3.427.924 B; vão **1.966.796 B** — igual à árvore antiga)

**VÃO — rondas 33–40 (504.764 B):**

| Ficheiro | Bytes | md5 |
|---|---|---|
| `INSPECAO_BROADCAST_RODADA33.md` | 54.260 | `978d9db7e33397b7483f4f5d012e2eca` |
| `INSPECAO_BROADCAST_RODADA34.md` | 34.631 | `879fa18aa594516762279ce9644ecbfe` |
| `INSPECAO_BROADCAST_RODADA35.md` | 82.482 | `76070480d00ac9461cc9f2e9e16ff1f7` |
| `INSPECAO_BROADCAST_RODADA36.md` | 40.775 | `9d89206875a1413390e27dc7e1bd1423` |
| `INSPECAO_BROADCAST_RODADA37.md` | 88.546 | `9d7cd7a7e8cbe6ed276f891ee971ad08` |
| `INSPECAO_BROADCAST_RODADA38.md` | 67.295 | `2009a53afd797aa153e53a4b73a0943e` |
| `INSPECAO_BROADCAST_RODADA39.md` | 122.458 | `51b6368a3f4260da849511e6efa9d8b4` |
| `INSPECAO_BROADCAST_RODADA40.md` | 14.317 | `314f11335af761d9a9f4fadb36e022ec` |

**VÃO — mestres (12 ficheiros, 1.462.032 B):**

| Ficheiro | Bytes | md5 |
|---|---|---|
| `BROADCAST_ANALISE.md` | 569.041 | `17149827a6a86ca151a664716dc3c367` |
| `INDICE_ITENS_RESOLVIDOS.md` | 177.219 | `26916d75b5eac96a4cb58b8500e15293` |
| `MAPEAMENTO_COMPLETO.md` | 294.026 | `0d0beb56a23c7ddc7555dd41f5af9d84` |
| `PLANO_MESTRE.md` | 260.459 | `fc288aa5519def25403e3d88e2337af0` |
| `PIPELINE_BROADCAST.md` | 47.568 | `18deaecc9cad200a1ffda613eaa64dc3` |
| `ROTEIRO_FALTA.md` | 39.775 | `b332277546f3ee8d8f81ec3544d6a0c9` |
| `INVENTARIO_BONUS.md` | 25.184 | `aa736898c511c6c41066d76269b03ac1` |
| `OLHOS_GAZEWARP_RODADA33.md` | 24.865 | `b02e38f935e8a1909b318589f2563868` |
| `ROTEIRO_FOCO_OFFLINE_LOGICA.md` | 9.135 | `223f965c959dd9ece33b4396771bf6f1` |
| `REGRAS.md` | 8.085 | `6aed1e736b487adfbb823127578d097a` |
| `CORRECAO_SINCRONIZACAO_MESTRES.md` | 3.681 | `b4e9dc207a0091e20c768f9bbe210048` |
| `README.md` | 1.116 | `592edc5c8d7327ad5ab29d2c3f9fbeb7` |

**FICAM FORA (por defeito — decisão do coordenador, ver §7):**

| Item | Tamanho | Justificação |
|---|---|---|
| Rondas 2–32 + `INSPECAO_BROADCAST.md` + `INSPECAO_BROADCAST_PROFUNDA.md` | **1.463.006 B** (33 ficheiros) | Só existem no local; a árvore antiga (e o GitHub atual) só tem as rondas 33–40 + mestres. Não entram por defeito — o coordenador decide se a árvore nova passa a incluir o histórico completo. |
| `projeto-contato-visual/INDICE_ITENS_RESOLVIDOS.md` (cópia divergente) | 32.020 B, md5 `61c1df3d3f6b5f83fbab93d87c76a26e` | **DUPLICADO DIVERGENTE**: o mestre em `inspecao-broadcast/` tem 177.219 B (md5 `26916d75…`); esta cópia é mais antiga/menor. Usar só o mestre. Os outros 6 mestres duplicados em `projeto-contato-visual/` (`BROADCAST_ANALISE.md`, `MAPEAMENTO_COMPLETO.md`, `PIPELINE_BROADCAST.md`, `PLANO_MESTRE.md`, `REGRAS.md`, `ROTEIRO_FOCO_OFFLINE_LOGICA.md`) são byte-idênticos aos de `inspecao-broadcast/` — não são ficheiros separados, são a mesma cópia. |

---

## 3. Python v1.2 congelado + C# parado

### 3.1 Python v1.2 — `~/workspace/prototipo-teste/teste-02/programa/` (vão as cópias ADAPTADAS da árvore antiga, 242.629 B)

Atenção: há DUAS cópias do `contato_visual.py` v1.2 e elas **diferem só nos caminhos dos comentários** (27 B):

| Cópia | Bytes | md5 | Diferença |
|---|---|---|---|
| `teste-02/programa/contato_visual.py` (= `contato_visual_v12.py`, md5 idêntico) | 157.033 | `cbe50a719f2560a84458a65372fb8d56` | Comentários apontam `../indicadores/RELATORIO_TESTE*.md` |
| `upload-organizado/programa/contato_visual.py` (já no GitHub) | 157.006 | `96873a5c94aab199e1558fba3fc41db7` | Comentários apontam `../testes/RELATORIO_TESTE*.md` |

Regra: **usar as cópias de `upload-organizado/`** (já adaptadas aos caminhos da árvore organizada e já no GitHub). O mesmo vale para `INSTALACAO.md` (teste-02: 13.642 B, md5 `3901c233…` vs upload: 14.877 B, md5 `245cdcef…`), `ROTEIRO_E7.md` / `medir_e7.py` / `rodar_e7.bat` e `camera-virtual/ContatoVisualVirtualCamera.iss` + `README.md` — em todos os casos a cópia do upload é a adaptada. Nada de novo no Python v1.2 desde a árvore antiga: **congelado**.

**`programa/` (13 ficheiros, 242.629 B — igual à árvore antiga):** `contato_visual.py` 157.006, `janela_controle.py` 41.554, `verificar.py` 5.572, `INSTALACAO.md` 14.877, `COMO_LIGAR_JANELA.md` 6.253, `iniciar.bat` 203, `instalar.bat` 819, `verificar.bat` 173, `requirements.txt` 473, `README.md` 2.151, `licencas/Apache-2.0.txt` 11.358, `licencas/Icontact-MIT.txt` 1.102, `licencas/ORIGEM.txt` 1.088.

**FICAM FORA do Python:**

| Item | Tamanho | Justificação |
|---|---|---|
| `programa/modelos/` (`face_landmarker.task` 3.758.596 + `warp.onnx` 2.531.703 + `blaze_face_*.tflite` 1.083.786 + 229.746) | 7.603.831 B | **Pesos — regra A9: nada de pesos no GitHub.** Download pelos links de `INSTALACAO.md` §5. (O mesmo vale para `repos/.../projeto-contato-visual/modelos/` e `v0.3.1/modelos/`, duplicados: 2× 3.758.596 + 2× 2.531.703 = 12.580.598 B.) |
| `teste-02/programa/contato_visual_v05.py` … `v11.py` + `janela_controle_v09..v11.py` | — | Versões anteriores congeladas; já estão em `testes/versoes-anteriores/` (ver §5). `contato_visual_v12.py` é byte-idêntico ao `contato_visual.py` — duplicado, não vai duas vezes. |
| `teste-02/programa/__pycache__/` | 172 B (pasta) | Bytecode gerado. |
| `teste-02/quadros*` (13 pastas) | **~800 MB** (`quadros` 61.017.855 + `quadros_v06` 61.024.136 + `quadros_v07` 61.016.274 + `quadros_v08` 73.178.394 + `quadros_v09` 73.989.617 + `quadros_v09_pinned` 73.991.436 + `quadros_v10` 73.989.898 + `quadros_v10_ab_perfil_off` 24.500.925 + `quadros_v10_ab_perfil_on` 24.502.296 + `quadros_v10_pular2` 73.991.674 + `quadros_v11` 98.294.833 + `quadros_v12` 79.785.113 + `quadros_v13` 29.140.876) | PNGs de teste por quadro; fora, como na árvore antiga (os resultados numéricos vão em JSON). |
| `teste-02/.venv-v12-exp/` | 321.572.896 B | venv de experiências. |
| `teste-02/.scratch-v12/` | 9.747.121 B | Rascunho (o manifesto antigo já excluía os `.deb`; o resto são JSONs já noutro sítio). |
| `teste-02/__pycache__/` | 331.890 B | Bytecode gerado. |
| `teste-02/print_v11.png` + `print_v11_unica.png` | 332.116 + 253.378 B | Screenshots; fora, como na árvore antiga. |
| `repos/.../projeto-contato-visual/.venv/` + `teste_video/venv/` | ~1,45 GB (o `projeto-contato-visual/` local tem 1.519.398.283 B no total) | venvs dentro da cópia local do repo — **não estão no GitHub** e não vão. Sem venvs, o `projeto-contato-visual/` tem 162 ficheiros, 62.275.009 B. |
| `repos/.../projeto-contato-visual/teste_video/videos/*.mp4` (7 vídeos) | 8.108.461 B (v01 1.072.096, v02 1.005.421, v03 1.416.353, v04 1.008.874, v05 1.089.647, v06 1.010.793, v07 1.505.277) | Corpus de teste — ver **decisão §7.4** (por defeito FORA, como na árvore antiga; são o corpus da bateria Rust). |
| `repos/.../projeto-contato-visual/teste_video/quadros/` | ~21 MB (PNGs lado-a-lado) | Como os `quadros*` — fora. |
| `repos/.../projeto-contato-visual/__pycache__/` + `teste_video/__pycache__/` + `contato-visual.log` (0 B) | ~126 KB | Bytecode + log vazio. |

**Indicadores (`teste-02/indicadores/`, 1.965.261 B no total):** vão para `docs/` ou `testes/` conforme §4/§5 — ver o detalhe aí. Os JSONs de resultados v10–v12 já estão na árvore antiga; os **novos** são os 16 `resultados_v13*.json` (627.483 B) + `RELATORIO_TESTE13.md` (41.918 B) + `testar_v13_buracos.py` (39.251 B, na raiz de teste-02).

### 3.2 C# parado — `~/workspace/prototipo-teste/teste-03/` (vai como referência: **4.438.870 B**)

| Item | Tamanho | Estado |
|---|---|---|
| `PLANO_DESENVOLVIMENTO.md` | 50.549 B | atual — referência (plano C# + Rust) |
| `ESPECIFICACAO_CSHARP.md` | 71.968 B | atual — referência |
| `RUST_AVALIACAO.md` | 41.991 B | atual — avaliação que escolheu o Rust |
| `RELATORIO_E0.md` | 17.997 B | atual |
| `INSTRUCOES_MIGRACAO_RUST.md` | 3.799 B | atual — ordem de execução da migração |
| `PESQUISA_MEDIAPIPE_UNITY.md` | 26.978 B | atual |
| `CAMERA_VIRTUAL_LICENCA.md` | 20.468 B | **EXISTE mas NÃO incluído no total** — tema fechado por ordem do Silvio; inclusão = decisão do coordenador (§7.5) |
| `ContatoVisual/` (esqueleto) | 4.112.797 B | `Assets/StreamingAssets/mediapipe/face_detection_short_range.tflite` 229.746 + `face_landmark.tflite` 1.242.398 + `iris_landmark.tflite` 2.640.568 + `ProjectSettings/ProjectVersion.txt` 85. Pastas `Assets/Scenes/` e `Assets/Scripts/` vazias. |
| `poc/` (selecionado) | 92.323 B | `src/main.rs` 20.057 (md5 `dc2d4440…`), `Cargo.toml` 1.514, `Cargo.lock` 20.696, `RELATORIO_PREPARACAO_FASE1.md` 11.080, `resultados/RELATORIO_FASE1.md` 5.588 (md5 `150f0378…`), `resultados/resultados_fase1.json` 2.520, `resultados/veredito_fase1.json` 2.383, `resultados/log_fase1.txt` 10.297, scripts `aguardar_e_rodar.sh` 3.720, `build.sh` 1.148, `comparar.py` 6.919, `dump_landmarks_python.py` 4.809, `rodar_comparacao.sh` 1.592. |

**FICAM FORA do teste-03:**

| Item | Tamanho | Justificação |
|---|---|---|
| `instalacao/` (tudo) | **13.139.815.152 B (~12,2 GiB)** | Unity Editor 7,1 GB (extraído) + `Unity-2022.3.62f1.tar.xz` 4.150.243.344 B + `MediaPipeUnityPlugin-all.zip` 524.073.269 B (524 MB) + `MediaPipeUnity.0.16.3.unitypackage` 289.085.202 B + `UnityHub-3.22.6-x86_64.AppImage` 203.315.704 B + `squashfs-root/` 228,9 MB. **Só os relatórios vão** (os 7 `.md` acima). Nota: os 3 `.tflite` de `instalacao/` são os mesmos que já vão via `ContatoVisual/Assets/StreamingAssets/mediapipe/` (tamanhos idênticos). |
| `poc/target/` | 210.035.996 B | Artefactos de compilação do PoC. |
| `poc/.venv-python/` | 629.171.032 B | venv do PoC. |
| `poc/tmp/` | 46.287.285 B | `mediapipe-0.10.35-*.whl` 12.400.490 + `wheel_extract/.../libmediapipe.so` 33.886.744 — artefactos de extração. |
| `poc/resultados/*.bin` (14 ficheiros) | **18.619.056 B** | 7 `.bin` Python (~2,87 MB cada: v01/v05/v07 2.868.000, v06 2.839.320, v03 2.799.168, v02 2.271.456, v04 1.588.872) + 7 `.bin` Rust (28.680 cada). Regeneráveis (vídeos + código do PoC). Ver **decisão §7.3**. |
| `teste-03/tmp/` | 0 B | Pasta vazia. |

---

## 4. Docs atuais vs desatualizados (comparação por md5)

| Documento | Cópia ATUAL (vai) | Cópia DESATUALIZADA / divergente (não vai) |
|---|---|---|
| `LISTA_PRIORIDADES.md` | `teste-02/LISTA_PRIORIDADES.md` = repo `projeto-contato-visual/` — **49.048 B, md5 `20feb65488c63df74a267d8febe44115`**, Dec 5 19:12 | `upload-organizado/docs/` — 44.106 B, md5 `f06073b3ff51fe934b7e299c7ca5597a` (o próprio manifesto antigo regista `f06073b3…` como conferido na altura — ficou para trás) |
| `CHECKLIST_NOSSO.md` | `teste-02/CHECKLIST_NOSSO.md` = repo — **13.350 B, md5 `9b6528c85a4049bd2cd3e34a81d265b7`**, Dec 5 19:12 | `upload-organizado/docs/` — 9.517 B, md5 `524fc34de2b007a3a27117a7676431ef` |
| `ROTEIRO_CONSTRUCAO.md` | `teste-02/indicadores/` — **21.244 B, md5 `6e1d9050bac216c0935d256a6332619a`**, Dec 5 19:12 | `upload-organizado/docs/` — 18.994 B, md5 `6f7787f71c7b13040fe608aa6b89baff`; **ausente** no repo `projeto-contato-visual/` |
| `COMPARATIVO_NOSSO_VS_DELES.md` | `upload-organizado/docs/` = repo — **3.635 B, md5 `4daa6d304efd3a83c3114d7e80b428c3`** | **Ausente** em `teste-02/indicadores/` — não há cópia mais recente; vai a cópia do upload/repo |
| `PARAMETROS_VERIFICADOS.md` | 17.297 B, md5 `bd175c973c72083fe377c053079b9721` — **idêntico** indicadores = upload | — |
| `LAYOUT_AICONTACT.md` | 5.379 B, md5 `96dc98387eb8164ece651fa80dab128b` — **idêntico** indicadores = upload | — |
| `CERTIFICACAO_INSTALACAO.md` | 13.723 B, md5 `c20fb464d653b202c3a4e8fc6b53a183` — **idêntico** indicadores = upload | — |
| `EQUIVALENCIA_AMBIENTE.md` | 3.895 B, md5 `a3396c0c26120fec78a1e77289d9c426` — **idêntico** indicadores = upload | — |
| `PESQUISA_CAMERA_VIRTUAL.md` | indicadores 32.457 B (md5 `5df86377…`) vs upload `camera-virtual/` 32.519 B (md5 `a9857e62…`) — **diferem** (a do upload foi adaptada aos caminhos da árvore); usar a do upload | — |
| `INDICE_ITENS_AICONTACT.md` | 24.569 B, md5 `7a28029cab15ee4dc1f17b7ff41e9654` — **idêntico** nos 3 sítios | — |
| Rondas A1–A5 | md5 idênticos nos 3 sítios (ver §2.1) | — |
| `README.md` (teste-02) | `teste-02/README.md` 13.775 B — README do teste-02 | `upload-organizado/README.md` 15.032 B — é outro ficheiro (README do repo organizado v1.2); **a árvore nova precisa de um README novo** (Rust como base) — a escrever pelo coordenador |
| `README_TESTE02.md` | `upload-organizado/docs/README_TESTE02.md` 14.330 B | **Fonte não encontrada** em teste-02 (não existe lá); é um doc só de staging — confirmar a origem antes de reutilizar |
| `MANIFESTO_UPLOAD.md` (árvore antiga) | `upload-organizado/MANIFESTO_UPLOAD.md` 8.372 B — **é o modelo** | `teste-02/MANIFESTO_UPLOAD.md` 2.714 B — manifesto antigo pré-repo (121 ficheiros, 11,69 MB, de antes de o repo existir); histórico, não usar como modelo |

**Novos docs que entram em `docs/` (não estavam na árvore antiga):** `PILHA_TECNOLOGIA.md` 43.443 (indicadores), `AUDITORIA_PARIDADE_V2.md` 51.213 (indicadores — a V3 é esta ronda), `BURACOS_V12.md` 25.037 (indicadores), `AGENDA_V13.md` 25.761 (indicadores), `RELATORIO_FALTAS_NOSSO.md` 16.769 (só no repo `projeto-contato-visual/`), `RELATORIO_MONTAGEM_TESTE.md` 9.714 (só no repo).

**Subtotal `docs/` (16 ficheiros): 315.927 B** = LISTA_PRIORIDADES 49.048 + CHECKLIST_NOSSO 13.350 + ROTEIRO_CONSTRUCAO 21.244 + COMPARATIVO 3.635 + PARAMETROS_VERIFICADOS 17.297 + LAYOUT_AICONTACT 5.379 + CERTIFICACAO_INSTALACAO 13.723 + EQUIVALENCIA_AMBIENTE 3.895 + README_TESTE02.md 14.330 + docs/README.md 2.089 + PILHA_TECNOLOGIA 43.443 + AUDITORIA_PARIDADE_V2 51.213 + BURACOS_V12 25.037 + AGENDA_V13 25.761 + RELATORIO_FALTAS_NOSSO 16.769 + RELATORIO_MONTAGEM_TESTE 9.714.

---

## 5. A árvore antiga `~/workspace/upload-organizado/` como MODELO

**Estrutura (180 ficheiros, 18.866.186 B, 8 snapshots, já no GitHub):**

| Pasta | Ficheiros | Bytes | README da pasta |
|---|---|---|---|
| raiz (`README.md` + `MANIFESTO_UPLOAD.md`) | 2 | 23.404 | `README.md` 15.032 (repo v1.2) |
| `programa/` | 13 | 242.629 | `README.md` 2.151 |
| `docs/` | 10 | 132.965 | `README.md` 2.089 |
| `inspecao-aicontact/` | 30 | 4.670.296 | `README.md` 3.425 |
| `inspecao-nvidia-broadcast/` | 20 | 1.966.796 | `README.md` 2.994 |
| `testes/` | 93 | 11.744.493 | `README.md` 2.464 |
| `teste-ao-vivo/` | 4 | 27.505 | `README.md` 1.371 |
| `camera-virtual/` | 8 | 58.098 | `README.md` 9.018 |

Regras do modelo (do `MANIFESTO_UPLOAD.md`): só texto UTF-8, nenhum binário; nada de pesos (A9); `push_files` máx. 16 MiB / 2000 ficheiros por snapshot, mas um snapshot único de 11,74 MB já falhou com HTTP 413 — por isso chunks ≤ ~4,6 MB; os 3 ficheiros grandes vão sozinhos.

**O que muda na árvore nova:**

1. **Base muda de Python para Rust:** `programa/` (Python v1.2, congelado) passa a referência e nasce `programa-rust/` com o programa atual (src, tests, Cargo, relatórios Fase 1–3 e fixes, 4 docs PARIDADE_V3 + este inventário).
2. **C# como parado:** nasce `csharp-parado/` (7 `.md` + esqueleto `ContatoVisual/` + PoC selecionado); `instalacao/` (12,2 GiB) fica fora.
3. **Novos relatórios de execução:** os 4 **[EXECUÇÃO]** (§0) + `RELATORIO_BURACOS_FASE3.md`, `RELATORIO_CODIGO_FASE3.md`, `RELATORIO_MEDICAO_FASE3.md`, `RELATORIO_COMPILACAO.md`, `STATUS_FASE2.md`, `VERIFICACAO_FASE2.md`, `VERIFICACAO_FASE2_ADENDO_P1.md`, `EMPACOTAMENTO_ONNX_WINDOWS.md`, `CONTRATO.md` e os JSONs de evidência (§1.3).
4. **`docs/` atualizada:** LISTA_PRIORIDADES / CHECKLIST / ROTEIRO_CONSTRUCAO nas versões atuais (as da árvore antiga estão desatualizadas — §4) + 6 docs novos.
5. **`testes/` cresce:** + `RELATORIO_TESTE13.md` 41.918 + 16 `resultados_v13*.json` 627.483 + `testar_v13_buracos.py` 39.251 = **+708.652 B** (total 12.453.145 B, 111 ficheiros). `testes/versoes-anteriores/` e `testes/experimentos-v12/` iguais.
6. **`inspecao-aicontact/` e `inspecao-nvidia-broadcast/` iguais** (conteúdo já no GitHub; nada de novo desde a árvore antiga).
7. **`programa/`, `teste-ao-vivo/`, `camera-virtual/` iguais** (cópias adaptadas já no GitHub).
8. **README da raiz novo** (o programa agora é Rust; Python v1.2 é referência congelada; C# parado) + **MANIFESTO novo** — a escrever pelo coordenador.

---

## 6. Estrutura proposta da árvore nova + estimativa total

```
upload-organizado-rust/
├── README.md                      (NOVO, a escrever — Rust como base)
├── MANIFESTO_UPLOAD.md            (NOVO, a escrever — modelo: o da árvore antiga)
├── programa-rust/                 (NOVO — §1)
│   ├── src/  tests/  Cargo.toml  Cargo.lock  CONTRATO.md
│   ├── EMPACOTAMENTO_ONNX_WINDOWS.md
│   ├── RELATORIO_*.md  STATUS_FASE2.md  VERIFICACAO_FASE2*.md
│   ├── PARIDADE_V3_*.md (5 docs, incl. este inventário)
│   ├── *.py / *.sh (8 scripts)
│   └── evidencias/                (4 JSONs/md5 de §1.3 — nome da pasta a decidir)
├── programa/                      (Python v1.2 congelado, igual à árvore antiga)
├── csharp-parado/                 (NOVO — §3.2)
│   ├── *.md (7)  ContatoVisual/ (esqueleto)  poc/ (selecionado)
├── docs/                          (atualizada — §4)
├── inspecao-aicontact/            (igual à árvore antiga)
├── inspecao-nvidia-broadcast/     (igual à árvore antiga)
├── testes/                        (+708.652 B — §5.5)
├── teste-ao-vivo/                 (igual à árvore antiga)
└── camera-virtual/                (igual à árvore antiga)
```

### 6.1 Estimativa de tamanho total

| Pasta | Ficheiros | Bytes |
|---|---|---|
| `programa-rust/` (sem este inventário) | 46 | 1.203.657 |
| `programa-rust/` — este inventário | 1 | ~36,5 KB |
| `inspecao-aicontact/` | 30 | 4.670.296 |
| `inspecao-nvidia-broadcast/` | 20 | 1.966.796 |
| `docs/` | 16 | 315.927 |
| `programa/` | 13 | 242.629 |
| `testes/` | 111 | 12.453.145 |
| `teste-ao-vivo/` | 4 | 27.505 |
| `camera-virtual/` | 8 | 58.098 |
| `csharp-parado/` | 24 | 4.438.870 |
| raiz (`README.md` + `MANIFESTO_UPLOAD.md`, novos) | 2 | ~23.000 (estimativa; a escrever) |
| **TOTAL ESTIMADO** | **~275** | **~25.436.000 B (~24,3 MiB / ~25,4 MB)** |

Árvore antiga: 180 ficheiros, 18.866.186 B. Árvore nova: ~275 ficheiros, ~25,4 MB (+6,6 MB: +4,4 MB do C# parado, +1,2 MB do Rust, +0,7 MB de testes, +0,2 MB de docs).

### 6.2 Ficheiros GRANDES (> 4 MB) — snapshot próprio

Só **3 ficheiros** no conjunto a incluir passam os 4 MB (todos já subiram bem na árvore antiga, no mesmo formato):

| Ficheiro | Bytes | Snapshot |
|---|---|---|
| `testes/experimentos-v12/litert_lb.json` | 4.754.320 (~4,5 MB) | sozinho |
| `testes/experimentos-v12/litert_full.json` | 4.749.388 (~4,5 MB) | sozinho (ou + `task_dump.json` 10.837 + `README.md` 1.094) |
| `inspecao-aicontact/evidencias/rodadaA2/Assembly-CSharp.il` | 4.439.061 (~4,2 MB) | sozinho |

Nota: os dois `litert_*.json` têm 4,75 MB — acima do chunk prático de ~4,6 MB e acima dos 4,53 MB que já subiram bem antes. O manifesto antigo já os marcava como primeiros candidatos a ficar de fora se um snapshot falhar com 413 (são dumps; as conclusões estão em `testes/RELATORIO_TESTE12.md`). O maior ficheiro a seguir é `csharp-parado/ContatoVisual/Assets/StreamingAssets/mediapipe/iris_landmark.tflite` com 2.640.568 B (< 4 MB).

### 6.3 Plano de snapshots sugerido (8 snapshots, cada um ≤ ~4,8 MB)

| # | Conteúdo | Tamanho aprox. |
|---|---|---|
| 1 | Raiz + `programa-rust/` + `docs/` + `camera-virtual/` + `teste-ao-vivo/` | ~1,55 MB |
| 2 | `inspecao-nvidia-broadcast/` + `inspecao-aicontact/` sem o `.il` | ~2,20 MB |
| 3 | `Assembly-CSharp.il` (sozinho) | ~4,44 MB |
| 4 | `programa/` + `csharp-parado/` sem os `.tflite` | ~0,57 MB |
| 5 | `ContatoVisual/` `.tflite` (3 ficheiros, sozinhos) | ~4,11 MB |
| 6 | `testes/` sem `experimentos-v12/` | ~2,94 MB |
| 7 | `litert_lb.json` (sozinho) | ~4,75 MB |
| 8 | `litert_full.json` + `task_dump.json` + `README.md` | ~4,76 MB |

---

## 7. Decisões necessárias (do coordenador / do Silvio)

| # | Decisão | Dados para decidir |
|---|---|---|
| 7.1 | **Rondas Broadcast 2–32 entram?** Por defeito NÃO (só 33–40 + mestres, como a árvore antiga). | 33 ficheiros, 1.463.006 B, só no local — não estão no GitHub atual. Se entrarem, vão num snapshot próprio (~1,4 MB). |
| 7.2 | **`INDICE_ITENS_RESOLVIDOS.md` divergente**: usar só o mestre de `inspecao-broadcast/` (177.219 B)? | A cópia em `projeto-contato-visual/` (32.020 B) é mais antiga; os outros 6 mestres duplicados são byte-idênticos. |
| 7.3 | **`.bin` do PoC entram?** Por defeito NÃO (regeneráveis). | 14 ficheiros, 18.619.056 B; cada `.bin` Python tem ~2,87 MB (caberia num chunk); os Rust têm 28.680 B cada. |
| 7.4 | **7 vídeos de teste entram?** Por defeito NÃO (como na árvore antiga). | 8.108.461 B no total, maior 1.505.277 B (v07); são o corpus da bateria Rust e do PoC — sem eles, a bateria não é reproduzível a partir do repo. |
| 7.5 | **`CAMERA_VIRTUAL_LICENCA.md` entra?** Por defeito NÃO incluído no total. | 20.468 B em `teste-03/`; tema fechado por ordem do Silvio (não discutir licenças). |
| 7.6 | **Logs do fix do resize entram?** Por defeito NÃO. | `medicao_resize_fix/bateria.log` 4.402 + `v06_warp.log` 2.747 — só 2 ficheiros pequenos; o resultado já está no relatório e no teste `bench_resize.rs`. |
| 7.7 | **Pasta das evidências JSON (§1.3):** `programa-rust/evidencias/` ou junto aos relatórios? | 4 ficheiros, 69.756 B. |
| 7.8 | **README da raiz novo + MANIFESTO novo:** quem escreve e com que título/estrutura? | Modelo: `upload-organizado/README.md` + `MANIFESTO_UPLOAD.md`. O programa-base agora é Rust. |

## 8. Problemas encontrados durante o inventário

1. **Divergência de docs (§4):** a árvore antiga tem `LISTA_PRIORIDADES.md`, `CHECKLIST_NOSSO.md` e `ROTEIRO_CONSTRUCAO.md` desatualizados — a Etapa 2 tem de usar as cópias atuais de teste-02, não copiar a árvore antiga às cegas.
2. **Cópia divergente do índice Broadcast (§2.2):** `projeto-contato-visual/INDICE_ITENS_RESOLVIDOS.md` (32.020 B) ≠ mestre (177.219 B) — risco de subir a cópia errada.
3. **Duas cópias do Python v1.2 (§3.1):** diferem nos caminhos dos comentários; a cópia certa para a árvore nova é a de `upload-organizado/` (já adaptada).
4. **`README_TESTE02.md` sem fonte conhecida (§4):** só existe em `upload-organizado/docs/`; não foi encontrado em teste-02.
5. **Venvs dentro da cópia local do repo (§3.1):** `projeto-contato-visual/` local tem ~1,45 GB de venvs que não estão no GitHub — não confundir o tamanho local com o do repo.
6. **Nada disto bloqueia a Etapa 2** — são decisões de escolha de cópia, listadas em §7.

## 9. Não testado (e porquê)

- **Nada foi executado.** Nenhum `cargo build/test`, nenhuma execução do binário, nenhuma compilação — esta frente é só leitura, por ordem do briefing. Os números de execução citados (28/28, 56/56, ms/frame, p90, RSS, md5 do binário) são os dos relatórios das frentes de execução, sobre o binário com md5 `a213c4e3274c8bccb0afd48dc6b19b49`, verificado no disco (o md5 confere).
- **O `AICONTACT.exe` não foi executado** (Windows/Unity, não corre neste Linux; passa pelo PayPal) — o lado dele é verificado pelos mapas A1–A75 (§0).
- **Tamanhos e md5 foram todos medidos por leitura direta** (`ls`/`stat`/`du`/`md5sum`) nesta frente, em 2026-12-06 ~02:37–02:57 (-03). Totais com "~" são somas das componentes medidas; a única estimativa é o README + MANIFESTO novos da raiz (~23.000 B). O tamanho deste próprio ficheiro está na tabela de §6.1.

---

*Fim do inventário — Frente D. Entregável: este ficheiro.*
