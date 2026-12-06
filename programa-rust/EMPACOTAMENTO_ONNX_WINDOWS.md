# EMPACOTAMENTO DO ONNX RUNTIME PARA O WINDOWS — FRENTE M4 (Fase 3)

**Data:** 2026-12-05 · **Frente:** FASE 3–M4 · **Âmbito:** SÓ DOCUMENTAÇÃO — nenhum código nem `Cargo.toml` foi editado; `teste-02/` e `poc/` só leitura.
**Decisão do agente principal (base deste documento):** no Windows a DLL `libonnxruntime.dll` vai AO LADO do exe — o diretório da aplicação é o primeiro no caminho de busca de DLLs no Windows, por isso funciona sem `ORT_DYLIB_PATH` nem lançador.
**Programa:** `contato_visual` 1.2.0 (`Cargo.toml:19`), binário atual Linux `target/release/contato_visual` 36.185.784 B. O `.exe` Windows ainda não existe (nenhum build Windows feito aqui).

---

## Feito

### 1. Origem exata da biblioteca usada aqui (Linux)

| Item | Valor verificado |
|---|---|
| Crate `ort` | `=2.0.0-rc.15`, `default-features = false`, features `["load-dynamic", "ndarray", "std", "api-31"]` — `Cargo.toml:30`; `Cargo.lock:2933-2936` confirma versão + checksum `37c87aa7…32813c`, fonte `registry+https://github.com/rust-lang/crates.io-index` |
| Biblioteca em uso | `~/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0` — **34.824.680 B, md5 `7522c176bb6aee43bbb9b1f90a47fedb`** |
| Origem do `.so` | Extraído do **wheel oficial PyPI `onnxruntime` 1.32.0** (manylinux_2_28_x86_64, ~27,8 MB) — registado em `RUST_AVALIACAO.md:144-145` e `RELATORIO_PREPARACAO_FASE1.md:49-50`. `strings` no `.so` confirma `1.32.0` (`VERS_1.32.0`) |
| Como é carregado aqui | `ORT_DYLIB_PATH=$HOME/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0` (ver `poc/rodar_comparacao.sh:14`, `RELATORIO_COMPILACAO.md:119-120`) |

### 2. Divergência de versão `ort` vs runtime — registada, não escondida

- O `ort` 2.0.0-rc.15 foi desenhado para o **ONNX Runtime 1.31**: o próprio README do crate diz *"A safe Rust wrapper for ONNX Runtime 1.31"* (`RUST_AVALIACAO.md:131`) e o `dist.tsv` do `ort-sys` 2.0.0-rc.15 aponta todos os downloads padrão para `ms@1.31.0` (ex.: `x86_64-pc-windows-msvc → https://cdn.pyke.io/0/pyke:ort-rs/ms@1.31.0/x86_64-pc-windows-msvc.tar.lzma2`).
- O runtime realmente usado aqui é o **1.32.0** — um minor acima do esperado.
- **Por que funciona mesmo assim (lido no fonte do crate, `ort-2.0.0-rc.15/src/lib.rs`, módulo `load_dynamic::init`):** o `ort` lê a version string da DLL carregada (`OrtGetApiBase.GetVersionString`) e compara o minor com `MINOR_VERSION = 31` (`api-31`):
  - minor **< 31** → erro duro `BadVersion`: *"ort 2.0.0-rc.15 is not compatible with the ONNX Runtime binary found at `…`; expected version >= '1.31.x', but got '…'"* → pânico no arranque;
  - minor **> 31** (o nosso caso, 32) → só um aviso em log (*"may have compatibility issues"*) e continua;
  - minor **== 31** → silencioso.
  - Depois chama `GetApi(31)`; um runtime 1.32.0 suporta a API 31 (as APIs antigas mantêm-se).
- **Prova empírica de compatibilidade (não é teoria):** a Fase 1 correu com este par `ort` rc.15 + ORT 1.32.0 e passou — diferença de landmarks **0,000 px** média/máxima vs Python, deteção igual em todos os 7 vídeos (`poc/resultados/RELATORIO_FASE1.md`). As corridas de hoje (ver § Testado) voltaram a correr o warp com o 1.32.0 sem erro.
- **Consequência prática:** manter o **1.32.0** (é também o `onnxruntime` 1.32.0 que o Python v1.2 usa — mesmo runtime, mesmo modelo `warp.onnx`, mesmo opset 17). O **1.31.0** fica como fallback documentado: se o E8 encontrar um erro estranho do ORT, trocar a DLL pela 1.31.0 é o primeiro teste a fazer.

### 3. A `libonnxruntime.dll` OFICIAL para Windows — verificada ao vivo em 2026-12-05

Duas fontes oficiais, ambas com a **mesma versão 1.32.0** que o `ort` espera (≥ 1.31). Descarregadas e inspecionadas hoje (ficheiros em `/tmp`, não no projeto):

#### Fonte PRIMÁRIA (recomendada): wheel PyPI `onnxruntime` 1.32.0 para Windows

- Wheel: `onnxruntime-1.32.0-cp312-cp312-win_amd64.whl` — **16.698.767 B, sha256 `efe7456952c243a05a53d5b8732953625144642c2f3989094277f6217f0c0c40`**
  - URL: `https://files.pythonhosted.org/packages/a9/3e/27039badc39a1b01628b6b40b1ff1bf4a886e6dfb2f311c483606b7c86f7/onnxruntime-1.32.0-cp312-cp312-win_amd64.whl`
  - (Outros cp tags existem para o mesmo runtime — cp311, cp313, cp314 — o conteúdo `capi/` é o mesmo; o cp312 foi o verificado.)
- DLL dentro do wheel: `onnxruntime/capi/onnxruntime.dll` — **22.668.640 B, md5 `27bc910000fbf4b8ff49942531246f48`, sha256 `443c0065fcdba17618ddef05050308f4b471893c5c7da0337d6957c9073ad8a7`**
- Motivo da preferência: é a mesma família de build do `.so` Linux já provado aqui (o wheel é um build por plataforma da mesma release 1.32.0, 13 Nov 2026).

#### Fonte ALTERNATIVA: pacote NuGet `Microsoft.ML.OnnxRuntime` 1.32.0

- Pacote: `microsoft.ml.onnxruntime.1.32.0.nupkg` — **184.391.411 B, sha256 `a9150bc2992cbbb6722070da9910e1ffa989a8bfc67bdd5bb8e745ca755641db`**
  - URL: `https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/1.32.0/microsoft.ml.onnxruntime.1.32.0.nupkg` (a API NuGet confirma `1.32.0` na lista de versões)
- DLL dentro do pacote: `runtimes/win-x64/native/onnxruntime.dll` — **20.602.168 B, md5 `8815acf60193ad1806489b47ceada268`, sha256 `348c3d29d6995eee37e3451825eaddb7ea7400be3afda6ca2286b12bc775f042`**
- **Diferença observada:** a DLL do NuGet (20.602.168 B) é ~2 MB mais pequena que a do wheel (22.668.640 B) — mesma versão 1.32.0, configuração de build diferente. Não é erro: são artefactos oficiais distintos. Se a DLL do wheel falhar no E8, a do NuGet é a segunda tentativa — registar qual foi usada.

#### Fonte NÃO disponível agora: zip de release do GitHub

- O repositório `microsoft/onnxruntime` devolve **404** desde ~2026-11-18 (verificado hoje por `curl` à API e ao `raw.githubusercontent.com`, e por vários relatos web de 2026-11-18). A release `v1.32.0` existiu (notas citadas em newreleases.io e no bugzilla.mozilla.org 2094454), mas o zip `onnxruntime-win-x64-1.32.0.zip` **não pode ser obtido do GitHub neste momento**. Não contar com ele; PyPI e NuGet são as fontes.

#### O que a DLL precisa — e o que NÃO precisa

- Tabela de importações da DLL (verificada com `objdump -p` nas DUAS DLLs, wheel e NuGet — importações idênticas): só sistema (`KERNEL32.dll`, `ADVAPI32.dll`, `SETUPAPI.dll`, `dxgi.dll`, `dbghelp.dll`, `api-ms-win-core-path-l1-1-0.dll`) e **runtime MSVC** (`MSVCP140.dll`, `MSVCP140_1.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`, `api-ms-win-crt-*.dll`).
  - **Consequência:** no PC do Tony tem de existir o **Microsoft Visual C++ Redistributable 2015–2022 (x64)**. Sem ele, o `LoadLibrary` da `onnxruntime.dll` falha mesmo com a DLL ao lado do exe (ver § Erros). O próprio exe Rust (target MSVC) também precisa dele.
- `onnxruntime_providers_shared.dll` (21.816 B, presente no wheel e no NuGet): **NÃO é dependência de carregamento** da `onnxruntime.dll` — não aparece na tabela de importações nem em `strings` da DLL. É usada pelos bindings Python / providers externos; o nosso programa só carrega `onnxruntime.dll` via `ort`. **Não precisa de ser embalada.** (Se for incluída por engano, não faz mal — mas não é preciso.)
- `onnxruntime_providers_shared.lib` / `onnxruntime.lib` (NuGet): só para linkar em C/C++ — irrelevantes para nós (`load-dynamic` não linka nada).

### 4. Embalagem passo a passo

#### 4.1 Estrutura final de pastas no PC do Tony

```
C:\ContatoVisual\                (ou outra pasta à escolha — ver 4.3)
│   contato_visual.exe           <- build Windows do programa (ainda por fazer)
│   onnxruntime.dll              <- 22.668.640 B, wheel PyPI 1.32.0 (fonte primária)
│   config.json                  <- criado pelo programa na 1ª execução, se não existir
│
└───modelos\
        face_landmarker.task     <- 3.758.596 B, md5 b0e7274907a1644404fef66b28dd6d85
        warp.onnx                <- 2.531.703 B, md5 98aa1fed051f40dc632f24a12d863c0c
```

- `face_landmarker.task` e `warp.onnx` são os ficheiros de `teste-02/programa/modelos/` (medidos hoje). Os dois `.tflite` soltos nessa pasta (`blaze_face_short_range.tflite`, `blaze_face_full_range.tflite`) **NÃO** são precisos: o programa Rust só usa o bundle `face_landmarker.task` (que já os contém) — nenhuma referência a `blaze_*` existe em `src/` (`deteccao.rs:19-20`).
- `modelos/meu_modelo.onnx` é **opcional** (rede pessoal, `correcao.rs:742-749`): só se existir; não é enviado.
- Não vai mais nada do ONNX Runtime: nem `onnxruntime_providers_shared.dll`, nem `.lib`, nem Python, nem o wheel.

#### 4.2 Onde o programa procura cada coisa (lido no código)

| Ficheiro | Procura | Se não existir |
|---|---|---|
| `onnxruntime.dll` | `ORT_DYLIB_PATH` se definido, senão `onnxruntime.dll` (ver 4.4) | Pânico no arranque, código 101 (ver § Erros) |
| `modelos/face_landmarker.task` | Caminho relativo `modelos/face_landmarker.task` a partir do **diretório de trabalho atual**; fallback é um caminho absoluto Linux (`/home/hatch/workspace/.../teste-02/programa/modelos/face_landmarker.task`, `config.rs:303-314`) que não existe no Windows | Erro fatal: `nao consegui carregar o detector de rosto: modelo não encontrado: …` e o programa sai (`main.rs:1483-1486`, `Detector::novo`, `deteccao.rs:83-85`) |
| `modelos/warp.onnx` | Mesma regra (`config.rs:316-323`) | **Não fatal (B18):** aviso `AVISO (B18): o modelo do warp (modelos/warp.onnx) nao foi encontrado; o modo fica no geometrico` e o warp fica indisponível até o ficheiro aparecer (`main.rs:1471-1477, 678-688`) |
| `config.json` | Caminho relativo `config.json` (`config.rs:44`) | Criado com os padrões na 1ª execução |

#### 4.3 Aviso importante: os caminhos dos modelos são relativos ao diretório de trabalho, NÃO ao exe

- O código nunca usa `current_exe()` para os modelos (`grep` por `current_exe|exe_dir|set_current_dir` em `src/` = zero ocorrências). Tudo é relativo ao **CWD**.
- **Duplo clique no exe dentro da pasta no Explorer:** o CWD é a pasta do exe — funciona.
- **Atalho no ambiente de trabalho:** só funciona se o campo **"Iniciar em"** do atalho for a pasta do programa. Atalho com "Iniciar em" vazio ou errado → `modelo não encontrado` e o programa não arranca. O checklist E8 testa isto (item E8-9).
- Recomendação: distribuir a pasta inteira e, se houver atalho, criá-lo já com "Iniciar em" correto.

#### 4.4 Por que funciona sem `ORT_DYLIB_PATH` nem lançador — duas garantias independentes

**Garantia 1 — o próprio `ort` procura ao lado do exe.** Lido no fonte do crate (`ort-2.0.0-rc.15/src/lib.rs`, `load_dynamic::load_library`): quando o caminho é relativo (o nome simples `onnxruntime.dll`, que é o padrão quando `ORT_DYLIB_PATH` está vazio — `lib.rs:231-235`), o `ort` tenta primeiro `current_exe().parent().join("onnxruntime.dll")` e só usa o nome simples se esse ficheiro não existir. O próprio `ort-sys` diz o mesmo no seu `copy-dylibs`: *"we need to place the dlls next to the executable so they can be properly loaded by windows"* (`ort-sys-2.0.0-rc.15/build/dynamic_link.rs`).

**Garantia 2 — a ordem de busca de DLLs do Windows.** Mesmo que caísse no nome simples, o carregador do Windows (modo de busca segura, o padrão) procura, para aplicações não empacotadas, nesta ordem (Microsoft Learn, "Dynamic-link library search order", lido 2026-12-05):

1. redireção de DLL; 2. API sets; 3. redireção SxS (manifesto); 4. lista de módulos já carregados; 5. Known DLLs; 6. (Win 11 21H2+) grafo de dependências do pacote; **7. a pasta de onde a aplicação foi carregada (a pasta do exe)**; 8. pasta do sistema (`System32`); 9. pasta de sistema 16-bit; 10. pasta do Windows; **11. a pasta atual (CWD)**; 12. diretórios do `PATH`.

Ou seja: a pasta do exe (passo 7) é procurada **antes** de `System32`, da pasta do Windows, do CWD e do `PATH`. Uma `onnxruntime.dll` estranha noutro sítio do sistema não ganha à nossa — excepto num caso: passo 4, se um módulo com o mesmo nome já estivesse carregado no processo (não acontece: o nosso processo é o primeiro a carregá-la) ou redireção SxS/manifesto (não existe aqui).

**Conclusão:** `ORT_DYLIB_PATH` não deve ser definido no PC do Tony. Definir `ORT_DYLIB_PATH` para um caminho errado seria pior que não definir — o `ort` usaria esse caminho e ignoraria a DLL ao lado do exe.

#### 4.5 O que acontece se a DLL faltar (ou estiver errada)

- **DLL em falta** — pânico antes de qualquer quadro, processo termina com **código 101**. Mensagem exata medida no Linux (hoje, 2026-12-05 ~22:53 UTC, corrida sem `ORT_DYLIB_PATH` e sem `.so` ao lado do binário, ~0,5 s até ao pânico):
  ```
  thread 'main' panicked at .../ort-2.0.0-rc.15/src/lib.rs:236:58:
  Failed to load ONNX Runtime dylib: failed to load from `libonnxruntime.so`: dlopen failed
  ```
  No Windows o texto será o equivalente com `onnxruntime.dll` e o erro do carregador do Windows no lugar de `dlopen failed` (ex.: *The specified module could not be found. (os error 126)*) — **texto exato do Windows NÃO verificado aqui** (não há Windows), é o esperado pela leitura do código (`lib.rs:236` + `load_dynamic::init`).
- **DLL presente mas com versão < 1.31** (ex.: uma 1.30.0 qualquer) — pânico diferente, da verificação de versão: `ort 2.0.0-rc.15 is not compatible with the ONNX Runtime binary found at '…'; expected version >= '1.31.x', but got '…'` (lido no código; não provocado aqui).
- **DLL presente mas sem o VC++ Redistributable** — o `LoadLibrary` falha nas dependências (`MSVCP140.dll`/`VCRUNTIME140.dll` em falta) e o erro é o mesmo pânico genérico de cima (erro 126). À primeira vista é indistinguível de "DLL em falta" — o E8 tem de verificar o Redistributable primeiro (item E8-1).
- **DLL presente, versão 1.32.0** — arranca normalmente; o `ort` regista só um aviso de versão maior em log.

---

## Testado, com números

Tudo o que se segue foi medido ou lido hoje, 2026-12-05 (~22:50–22:55 UTC), neste servidor Linux. Nada disto é um teste Windows.

1. **Identidade do `.so` em uso:** `libonnxruntime.so.1.32.0`, 34.824.680 B, md5 `7522c176bb6aee43bbb9b1f90a47fedb`, `strings` confirma `1.32.0`.
2. **Wheel Windows descarregado da PyPI e listado:** `onnxruntime-1.32.0-cp312-cp312-win_amd64.whl`, 16.698.767 B, sha256 `efe74569…c0c40`; `onnxruntime/capi/onnxruntime.dll` 22.668.640 B (md5 `27bc9100…`, sha256 `443c0065…`); `onnxruntime_providers_shared.dll` 21.816 B presente no wheel.
3. **NuGet descarregado e listado:** `microsoft.ml.onnxruntime.1.32.0.nupkg`, 184.391.411 B, sha256 `a9150bc2…`; `runtimes/win-x64/native/onnxruntime.dll` 20.602.168 B (md5 `8815acf6…`, sha256 `348c3d29…`).
4. **Tabela de importações (`objdump -p`) das duas DLLs:** idênticas — só sistema + MSVC runtime; `onnxruntime_providers_shared.dll` NÃO é importada por nenhuma das duas.
5. **Versão esperada pelo `ort`:** `dist.tsv` do `ort-sys` 2.0.0-rc.15 = `ms@1.31.0` em todas as plataformas; código de `load_dynamic::init` lido (regra minor < 31 erro / > 31 aviso / GetApi(31)).
6. **Pânico sem a biblioteca (reproduzido hoje):** sem `ORT_DYLIB_PATH` e sem `.so` ao lado do binário → pânico `Failed to load ONNX Runtime dylib: failed to load from 'libonnxruntime.so': dlopen failed`, `lib.rs:236:58`, **código de saída 101, em ~0,5 s**. (O pânico da thread `interface`/winit que também aparece no log é o P0-3, problema Linux, sem relação com o ORT.)
7. **Mecanismo "ao lado do exe" PROVADO no Linux (o mesmo código que corre no Windows):** cópia do `.so` para `target/release/libonnxruntime.so` (ao lado do binário), **sem** `ORT_DYLIB_PATH` → o programa arrancou, entrou em modo warp (`Contato Visual 1.2.0 | fonte=arquivo … | modo warp`), correu 12 s até ao `timeout` (RC=124 = morto pelo timeout, não por erro), **0 pânicos do `ort`**. A cópia foi removida a seguir; a pasta ficou limpa (verificado com `ls` — nenhum `.so` ao lado do binário).
8. **Arranque COM a biblioteca (baseline Linux):** com `ORT_DYLIB_PATH`, o programa arranca, carrega o detetor e processa quadros em modo warp; até ao primeiro quadro processado ≈ **1–2 s** (o grosso é a inicialização MediaPipe/XNNPACK, não o carregamento do ORT — os avisos do MediaPipe ocupam ~0,1–0,3 s e o banner `Contato Visual 1.2.0` surge logo a seguir). Sem a biblioteca o processo morre em ~0,5 s (item 6). A corrida de 20 s (RC=124, timeout) processou quadros normalmente e trocou sozinha para geométrico aos 44 ms (comportamento de contingência do p90, sem janela neste servidor — não é um resultado de embalagem).
9. **Modelos medidos:** `face_landmarker.task` 3.758.596 B md5 `b0e7274907a1644404fef66b28dd6d85`; `warp.onnx` 2.531.703 B md5 `98aa1fed051f40dc632f24a12d863c0c`; caminhos relativos ao CWD confirmados em `config.rs:44,303-323` e `correcao.rs:742-749`; zero ocorrências de `current_exe` em `src/`.
10. **Ordem de busca de DLLs:** lida na documentação oficial Microsoft Learn ("Dynamic-link library search order", página lida 2026-12-05 22:52 UTC).
11. **GitHub 404 verificado:** `curl` à API de releases/tags e ao `raw.githubusercontent.com` para `v1.32.0` devolve 404 hoje; relatos web confirmam o repositório `microsoft/onnxruntime` fora do ar desde ~2026-11-18.

---

## Não testado e motivo

| O quê | Motivo |
|---|---|
| O par `.exe` Windows + `onnxruntime.dll` a correr junto | Não há Windows neste servidor; o `.exe` Windows ainda nem foi construído (o binário aqui é Linux x86_64) |
| Texto exato do pânico no Windows quando falta a DLL | Sem Windows; o texto Linux foi medido, o do Windows é o esperado pela leitura do código (`lib.rs:236`) |
| VC++ Redistributable no PC do Tony (instalado? qual versão?) | Só se verifica no PC dele (E8-1) |
| Se existe outra `onnxruntime.dll` no PC do Tony (System32/PATH) | Só se verifica lá; pela ordem de busca (passo 7 antes de 8/10/12) a nossa ganha, mas o E8 confirma qual foi carregada (E8-3) |
| Tempo de arranque no PC do Tony | Hardware diferente; a baseline Linux (1–2 s) é referência, não promessa |
| `ORT_API_VERSION` do cabeçalho C do ORT 1.32.0 | O cabeçalho está no GitHub (404) e não há outra fonte oficial consultada; a compatibilidade está provada empiricamente (Fase 1: 0,000 px) em vez de pelo cabeçalho |
| Tag cp exata do wheel Linux usado na Fase 1 (cp311 vs cp312) | Não ficou registada nos relatórios da Fase 1 (ambos os wheels têm ~27,8 MB); irrelevante — a identidade do `.so` está fixada pelo md5 |
| `onnxruntime_providers_shared.dll` desnecessária **em runtime no Windows** | Provado só ao nível da tabela de importações; a prova em runtime é o E8 correr sem ela (E8-6) |

---

## Problemas

- **P-M4-1 — Divergência de versão `ort` 1.31 vs runtime 1.32.0.** Aceite e provada (Fase 1: 0,000 px; corridas de hoje sem erro). Fallback documentado: DLL 1.31.0 (wheel `onnxruntime-1.31.0-cp312-cp312-win_amd64.whl` ou NuGet `Microsoft.ML.OnnxRuntime` 1.31.0) se o E8 encontrar erro do ORT.
- **P-M4-2 — GitHub do ONNX Runtime fora do ar (404 desde ~2026-11-18).** O zip de release `onnxruntime-win-x64-1.32.0.zip` não é fonte fiável agora. Fontes: PyPI (primária) e NuGet (alternativa), ambas verificadas hoje.
- **P-M4-3 — DLL do wheel ≠ DLL do NuGet em tamanho (22.668.640 B vs 20.602.168 B).** Mesma versão, builds diferentes. Primária = wheel; alternativa = NuGet; registar no E8 qual foi usada.
- **P-M4-4 — Dependência do VC++ Redistributable 2015–2022 (x64).** Sem ele, o erro parece "DLL em falta" (erro 126). Tem de ser verificado/instalado no E8 antes de qualquer outro diagnóstico.
- **P-M4-5 — Caminhos dos modelos relativos ao CWD, não ao exe.** Atalho com "Iniciar em" errado quebra o arranque (`modelo não encontrado`). Ver E8-9.
- **P-M4-6 — `onnxruntime_providers_shared.dll` não embalada por decisão fundamentada na tabela de importações.** Se o E8 revelar uma dependência em runtime, volta a ser incluída — registar no relatório do E8.

---

## Decisão necessária

- **D-M4-1 — Fonte da DLL (proposta, a confirmar no E8):** usar a DLL do **wheel PyPI 1.32.0** (22.668.640 B, sha256 `443c0065…`) como primária e a do **NuGet 1.32.0** como alternativa se a primeira falhar. Manter o **runtime 1.32.0** (não descer para 1.31.0 salvo erro no E8). A confirmação final é o próprio E8 correr com a DLL escolhida — não é preciso decidir nada antes disso.
- **D-M4-2 — Nada a decidir sobre licenças neste documento** (tema fechado por ordem do Silvio ~18:19 — projeto particular, só o código). Este documento regista apenas factos de ficheiros, versões, hashes e fontes.

---

## Checklist de verificação — E8 (PC do Tony)

Pré-condição: pasta `ContatoVisual` montada como no § 4.1, com a DLL do wheel (hash conferido) e os dois modelos (hashes conferidos). Nada de `ORT_DYLIB_PATH` definido.

| # | Verificação | Como | Critério de passagem |
|---|---|---|---|
| E8-1 | VC++ Redistributable 2015–2022 (x64) instalado | Painel de Controlo → Programas; se ausente, instalar o redistribuível oficial Microsoft (x64) antes de tudo | Instalado (registar versão) |
| E8-2 | `ORT_DYLIB_PATH` NÃO definido | `echo %ORT_DYLIB_PATH%` no cmd → vazio | Vazio; o arranque não pode depender dele |
| E8-3 | O exe arranca sem `ORT_DYLIB_PATH` e deteta | Duplo clique no exe na pasta; webcam ou vídeo; confirmar rosto detetado e olhos corrigidos | Arranca, janela única, deteção a funcionar |
| E8-4 | A DLL carregada é a embalada (e não outra do sistema) | PowerShell: `(Get-Process contato_visual).Modules \| Where-Object {$_.ModuleName -eq 'onnxruntime.dll'}` → caminho; ou Process Explorer → DLLs do processo; confirmar também versão 1.32.0 e tamanho 22.668.640 B (Propriedades → Detalhes) | Caminho = pasta do programa; versão 1.32.0; tamanho certo |
| E8-5 | Arranque não fica mais lento por causa do carregamento | Cronometrar do duplo clique até à primeira imagem com deteção (3 medições, registar cada uma) | Registar os 3 tempos; referência Linux 1–2 s até ao 1º quadro — no PC do Tony espera-se a mesma ordem de grandeza; se passar de ~5 s, registar como anomalia a investigar |
| E8-6 | Prova da falta da DLL | Renomear `onnxruntime.dll` → `onnxruntime.dll.bak`, correr o exe → deve morrer antes de qualquer quadro com o pânico `Failed to load ONNX Runtime dylib` (código 101); repor o nome e confirmar que volta a arrancar | Pânico observado sem a DLL; arranque normal com ela — prova que o programa usa a DLL embalada |
| E8-7 | Prova do fallback B18 | Renomear `modelos\warp.onnx`, correr → aviso B18 + modo geométrico (não fatal); repor e confirmar o warp | Aviso B18 observado; warp de volta com o ficheiro |
| E8-8 | Prova do modelo em falta | Renomear `modelos\face_landmarker.task`, correr → erro `nao consegui carregar o detector de rosto: modelo não encontrado` e saída; repor | Erro observado; arranque normal com o ficheiro |
| E8-9 | Prova do risco CWD | Criar atalho no ambiente de trabalho **sem** "Iniciar em" (ou com pasta errada) → deve falhar com `modelo não encontrado`; corrigir o "Iniciar em" para a pasta do programa → funciona | Falha sem "Iniciar em" e sucesso com ele — ou, se funcionar sem, registar (o comportamento do Windows pode variar) e manter o "Iniciar em" correto na mesma |
| E8-10 | ms/quadro com warp no PC do Tony | Medir com a janela aberta (o número da Fase 2, ~25 ms sem janela no Linux, não vale aqui) | Registar média/p90; alvo < 33 ms — o carregamento da DLL só afeta o arranque, não o ms/quadro |
| E8-11 | Sem `onnxruntime_providers_shared.dll` | Confirmar que a pasta NÃO tem esse ficheiro e o programa funciona na mesma (E8-3) | Funciona sem ela — fecha o P-M4-6 |
| E8-12 | Registar no relatório do E8 | Versão do Windows; VC++ Redist instalado (sim/não + versão); caminho da DLL carregada (E8-4); os 3 tempos de arranque (E8-5); ms/quadro (E8-10); qual DLL foi usada, wheel ou NuGet | Tudo registado com números |

---

## Fontes

- PyPI `onnxruntime` 1.32.0 (JSON com todos os wheels): `https://pypi.org/pypi/onnxruntime/1.32.0/json`
- Wheel Windows verificado: `https://files.pythonhosted.org/packages/a9/3e/27039badc39a1b01628b6b40b1ff1bf4a886e6dfb2f311c483606b7c86f7/onnxruntime-1.32.0-cp312-cp312-win_amd64.whl`
- NuGet `Microsoft.ML.OnnxRuntime` 1.32.0 (índice de versões + pacote): `https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/1.32.0/microsoft.ml.onnxruntime.1.32.0.nupkg`
- Microsoft Learn — "Dynamic-link library search order": `https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order` (lida 2026-12-05 22:52 UTC)
- Notas da release v1.32.0 (o repo GitHub está 404; notas espelhadas): `https://newreleases.io/project/github/microsoft/onnxruntime/release/v1.32.0` · `https://bugzilla.mozilla.org/show_bug.cgi?id=2094454`
- Fonte do crate `ort` 2.0.0-rc.15 em cache neste servidor: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ort-2.0.0-rc.15/src/lib.rs` (linhas 83–180 `load_dynamic`, 231–236 `setup_api`) e `ort-sys-2.0.0-rc.15/build/download/dist.tsv` (`ms@1.31.0`) + `build/dynamic_link.rs` (`copy-dylibs`)
- Documentos do projeto: `RUST_AVALIACAO.md` (§1.3, §8–9) · `poc/RELATORIO_PREPARACAO_FASE1.md` · `poc/resultados/RELATORIO_FASE1.md` · `contato-visual/RELATORIO_COMPILACAO.md` (linhas 174–177, 212–214) · `contato-visual/src/config.rs` (linhas 44, 303–323) · `contato-visual/src/correcao.rs` (linhas 742–749) · `contato-visual/src/deteccao.rs` (linhas 19–20, 83–85) · `contato-visual/src/main.rs` (linhas 1471–1486)
