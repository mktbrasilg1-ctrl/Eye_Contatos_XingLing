# Olhos / GazeWarp — deep dive (paralelo à Rodada 33)

**Data:** 2026-12-04
**Escopo:** só Eye Contact / GazeWarp. Foco nos olhos; os outros efeitos são bônus e ficam no inventário paralelo, não aqui.
**Status:** documento de trabalho, não é uma rodada — não edita o arquivo da Rodada 33, não vai ao GitHub por este agente.
**Fonte principal: o executável.** Internet só como complemento.
**Regras mantidas:** inspecionar SEM instalar/rodar; análise estrutural apenas; NÃO extrair, copiar, reutilizar ou reconstruir o modelo proprietário Maxine; NÃO burlar verificação de GPU; NÃO baixar nada por OTA; NÃO copiar código/ativos/texto do produto; NÃO sugerir RTX, NPU, hardware pago ou cartão de crédito. PC do Tonny: Xeon E5-2630 v3 (X99), 16 GB RAM, AMD RX 580 8 GB, Windows 10/11, sem RTX, sem NPU. Meta: < 33 ms/quadro, CPU, via OBS Virtual Camera.
**Método:** "checked, not guessed" — cada achado cita a evidência. O que não foi achado em fonte pública ou na inspeção está marcado **DESCONHECIDO**, com o que o resolveria.

## 0. O que foi verificado nesta sessão (evidência nova, 2026-12-04)

| Item | Verificação |
|---|---|
| Instalador | `~/workspace/nvidia-broadcast/NVIDIA_Broadcast_v2.3.0.71988672.exe`, 198.199.864 bytes, SHA256 `c59e4bcbdaee4b56d12447086ee761ca41244ae3e048d1d2a849abb8e106f684`, PE32 GUI 32-bit, `PackageLauncher.exe` v1.0.14.0, 7-Zip SFX. Reconfirmado por `sha256sum` + `file` nesta sessão. |
| Instalador por dentro (strings) | **0 ocorrências** de `GazeWarp`, `GazeRedirection`, `EyeContact`, `NvVFX`, `ModelDir`, `CudaGraph` no `.exe` — esperado: ele é só a casquinha SFX; o código vive no payload. Única ocorrência de `Gaze`: `ZgAzE` (ruído). |
| DLL do núcleo | `NvBroadcastCore.dll` (cópia já extraída pelo agente da Rodada 33 em `~/workspace/nvidia-broadcast/rodada33/core/NvMaxineClient/nv/NvBroadcastCore.dll`): 3.209.328 bytes, SHA256 `f0963aecbd452f79c7787cc7ddee09e473cc9a6b4f432d9c1ce0cb9d0020908f`, PE32+ x86-64, **13.936 strings** (`strings -a -n 5`, nesta sessão). |
| Craft Anything CLI | `craft-anything-cli --version` = 0.6.1. `core-target-open` no DLL **recusado em Clean Room**: "This looks inside the original (its code, files or page source), which Clean room never does" — Deep mode não foi ligado (a tarefa pedia Clean Room). Por isso a evidência binária aqui vem de `strings`/`objdump`, as mesmas ferramentas das rodadas anteriores. |
| Docs públicas | AR SDK (latest, `docs.nvidia.com/maxine/ar/latest/API/Architecture/properties.html`) e NIM 1.0.0 Advanced Usage (`docs.nvidia.com/nim/maxine/eye-contact/1.0.0/advanced-usage`, atualizado 2026-11-17, lido 2026-12-04 22:52 UTC) relidos e confrontados com o binário — ver §2. |

## 1. Os 10 passos do pipeline — o que o repo já sabe, o que o binário mostra, o que falta

Base: `inspecao-broadcast/PIPELINE_BROADCAST.md` (F1–F10). "Binário" = `NvBroadcastCore.dll` acima + descompilações/desmontagens das rodadas 3–32 (citadas com a rodada).

| Passo | O que o repo já sabe | Evidência no binário (esta sessão / rodadas) | O que falta |
|---|---|---|---|
| 1. Captura do quadro | Broadcast: webcam até 1080p30, RTX 2060+, driver 572.61+. Nosso: 640×480 DSHOW. | Nada de novo no binário: captura é Media Foundation / VIDSRC, fora do GazeWarp. | Nada. 640×480 é a decisão certa para CPU. |
| 2. Detecção do rosto | Maxine: 1 rosto, o maior no 1º quadro, depois rastreado (F3). Nosso: MediaPipe, 1 rosto, hold 0,25 s (detecção 56% → 82% em luz fraca). | Executor `FUN_18014d110`: ordem resize → **face track** → green screen/denoise → **gaze** → relight → blur (rodada 4). FaceTrack é nó separado do GazeWarp. | Nada. |
| 3. Landmarks 2D + confiança | Maxine: 68 ou 126 pontos 2D, cada um com confiança; é a confiança que decide oclusão (F1/F3). Nosso: MediaPipe 478 pontos 3D, sem confiança por ponto. | Parâmetro `NvAR_Parameter_Config_Landmarks_Size` presente no DLL (1 ocorrência). `LandmarksConfidence_Size` **não aparece** no DLL — só nas docs. Rodada 26: **não há caminho de landmarks no cliente** — os landmarks vivem no FaceTrack / dentro do efeito, não são passados pelo cliente. | **PARCIAL:** como os landmarks chegam ao GazeWarp dentro do efeito é DESCONHECIDO (não há fio visível no cliente). Para nós: nada a copiar — o MediaPipe já dá mais pontos. |
| 4. Pose 6DOF | Maxine: quaternion + translação (x, y, z) (F3/F4); dois usos: normalizar (passo 5) e entrar na rede (F2). Nosso: pitch/yaw dos pontos 3D; roll corrigido pelo eixo dos cantos; distância só via tamanho do olho (< 18 px a 640 = "rosto pequeno"). | Saídas lidas no setup do GazeWarp: `OutputGazeVector` (2 floats), **`OutputHeadTranslation` (3 floats)** — o cliente lê a translação da cabeça (rodada 3, `FUN_1801672a0`); `OutputGazeDirection` (3 floats, 12 bytes, zero). | **PARCIAL:** a pose exata (quaternion) é lida, mas como ela entra na rede é DESCONHECIDO (dentro do modelo). Para nós: medir distância pelo tamanho do olho (v0.4, média). |
| 5. Normalização pela pose | Blog (F1): "head pose is then used to normalize the face". **Como — DESCONHECIDO** (nenhuma fonte pública diz a matriz/ponto de referência). Nosso: cada olho normalizado pelos cantos (roll + escala); pose só entra como trava de força. | Nenhuma constante/matriz de normalização visível no cliente — a normalização acontece dentro do efeito/modelo. | **DESCONHECIDO (#4 dos 8):** matriz, ponto de referência e quanto compensa. Receita pública aplicável: Sugano/Zhang, `M = S·R`, referência = ponto médio do olho (MAPEAMENTO §1, item 4). Resolveria: um paper da NVIDIA (não existe) ou ver o modelo rodando (só com RTX — não vamos fazer). |
| 6. Recorte dos olhos | Maxine: **UM recorte, 256×64 px, os dois olhos juntos**, do quadro já normalizado (F1/F2). Nosso: **2 recortes, 96×64 por olho**, `FRACAO_CANTOS = 0,55` (~1,8× o olho), esquerdo espelhado; `warp.onnx` entrada `img [1,3,64,96]` + `turn [1,2]`, saídas `flow [1,2,64,96]` + `bright [1,1,64,96]`. | Nenhum "256" / "64" de recorte visível nas strings do cliente — o recorte é feito dentro do efeito. O nome interno confirma o desenho: classe `NvMaxineGazeWarp`, efeito `GazeRedirection`, string `"Face Gaze Warp Models"`. | Nada a mudar agora: trocar para 256×64 único quebraria o `warp.onnx`. Só faz sentido com um modelo generativo novo (fora da v0.4). |
| 7. Rede que corrige | Maxine: encoder-decoder **desembaraçado** (F1/F2): gira só o fator "olhar" e **REGENERA o patch inteiro**; treino ~4M imagens (25% sintéticas); latência < 5 ms com TensorRT. Nosso: warp (fluxo + brilho) — desloca pixels, não regenera; + modelo pessoal (U-Net) como retoque; Geometric como plano B. | Classe interna `NvMaxineGazeWarp` (RTTI `.?AVNvMaxineGazeWarp@@`, 1 ocorrência nas strings) + `"Face Gaze Warp Models"` — confirma que a arquitetura é um *warp* por dentro (MAPEAMENTO §1, item 3). Pesos: **0 arquivos `.onnx`/`.trt`/`.engine`/`.pt` entre os 283 do instalador**; pacote OTA `nvbcast_ar_gw_v0_8` no manifesto `FeatureVersionList.txt` (232 bytes); formato TensorRT, não ONNX (MAPEAMENTO §1, item 2). | **DESCONHECIDO (#2 e #3 dos 8):** pesos (tamanho DESCONHECIDO), arquitetura exata (camadas, parâmetros, embeddings, estado Ri). Análogo público mais próximo: STED-gaze (NeurIPS 2020, arXiv:2010.12307) — **não é a Maxine**. Resolveria: pesos por OTA após RTX (não vamos fazer) ou paper da NVIDIA (não existe). |
| 8. Controles | Ver §2 (tabela completa de parâmetros) e §3. | Ver §2. | Ver §3: oclusão (#6, parcial) e reflexo (#5, resolvido-negativo). |
| 9. Blending de volta | Maxine: transformação inversa da normalização (F1/F2); só a região dos olhos muda. Nosso: `_girar_olho()` aplica o fluxo nos pixels originais, máscara de borda suave (curva em S), soma brilho + resíduo do modelo pessoal + recoloca reflexo. | Run do GazeWarp (slot 6, `FUN_180168a60`): Src em nó `+0x50`, Dst em nó `+0x58` (rodada 32, item 53) — o efeito lê de um buffer e escreve em outro; o cliente só liga os dois. | Nada. O nosso blending já é o equivalente funcional para warp. |
| 10. Saída (câmera virtual) | Broadcast: câmera virtual própria (`NvVirtualCameraFilter_x64.dll`, ~563 KB). Nosso: OBS Virtual Camera via `pyvirtualcam`. | Nada de novo nesta sessão. | Nada — criar driver próprio seria meses + assinatura de driver no Windows. |

## 2. Parâmetros do Eye Contact — binário × AR SDK × NIM (conferido 2026-12-04)

### 2.1 O que o binário tem (strings do `NvBroadcastCore.dll`, nesta sessão)

**Parâmetros de configuração presentes (7):**

| Parâmetro (string exata no DLL) | O que é |
|---|---|
| `NvAR_Parameter_Config_ModelDir` | Diretório/preset do modelo — **o ModelDir É a string do preset** (rodada 9/10: `+0x140` é o size da `std::string` do preset; preset vazio pula o ModelDir) |
| `NvAR_Parameter_Config_Landmarks_Size` | 68 ou 126 landmarks |
| `NvAR_Parameter_Config_EyeSizeSensitivity` | Sensibilidade ao tamanho do olho |
| `NvAR_Parameter_Config_EnableLookAway` | Look away aleatório |
| `NvAR_Parameter_Config_Temporal` | Otimização temporal dos landmarks |
| `NvAR_Parameter_Config_UseCudaGraph` | CUDA Graphs |
| `NvAR_Parameter_Config_CUDAStream` | Stream CUDA |

**Entradas/saídas presentes (8):** `NvAR_Parameter_Input_Height`, `_Width`, `_Image`; `NvAR_Parameter_Output_BoundingBoxes`, `Output_GazeDirection`, `Output_OutputGazeVector`, `Output_OutputHeadTranslation`, `Output_Image`.

**Erros do GazeWarp presentes (strings exatas):** `Error creating Gaze Redirection effect`, `Error loading Gaze Redirection effect`, `Error re-loading Gaze Redirection effect`, `Error setting CUDA graph for gazewarp:`, `Error setting eye size sensitivity`, `Error setting output gaze direction`, `Error setting output gaze vector`. Outras strings: `CamEyecontact`, `enableEyecontact: Enable:`, `eye_contact`, `Face Gaze Warp Models`, `GazeRedirection`, classe `.?AVNvMaxineGazeWarp@@`.

**API NvVFX presente (17 funções):** `NvVFX_AllocateState`, `NvVFX_CreateEffect`, `NvVFX_CudaStreamCreate`, `NvVFX_CudaStreamDestroy`, `NvVFX_DeallocateState`, `NvVFX_DestroyEffect`, `NvVFX_GetU32`, `NvVFX_GetVersion`, `NvVFX_Load`, `NvVFX_Run`, `NvVFX_SetCudaStream`, `NvVFX_SetF32`, `NvVFX_SetImage`, `NvVFX_SetObject`, `NvVFX_SetStateObjectHandleArray`, `NvVFX_SetString`, `NvVFX_SetU32`.

**Negativos verificados nesta sessão (0 ocorrências no DLL):** `DetectClosure`, `Blink`, `Occlu`, `BatchSize`. Isso confirma o que as rodadas 2–4 já tinham achado: o cliente **nunca ajusta** piscada/oclusão por nome — vale o padrão do SDK. (Rodada 3: bateria `blink|glasses|reflect|iris|pupil|sclera|eyelid|wink`, ASCII + UTF-16, = 0 no cliente.)

### 2.2 Valores — AR SDK (latest) × NIM 1.0.0 × o que o cliente fixa

| Parâmetro | AR SDK (latest, docs) | NIM 1.0.0 (docs) | O que o cliente do Broadcast fixa (binário) |
|---|---|---|---|
| `EyeSizeSensitivity` | 2–5 | **2–6, padrão 3** | **Clamp 2–6, padrão 3** (slots 3/4 do GazeWarp; `+0x1ac = 1` dispara reload — rodadas 9/10/26). Divergência registrada: o AR SDK latest diz 2–5, o NIM e o cliente dizem 2–6. |
| `DetectClosure` | Padrão **On** | Padrão **0** (desligado) | Nunca ajusta (0 ocorrências) → no Broadcast vale o padrão do SDK: **ligado**. |
| `Temporal` | 1/0 | Padrão `0xffffffff` | Passado no setup (ordem da rodada 3 não o lista nominalmente; o parâmetro existe no DLL). |
| `UseCudaGraph` | Padrão False | — | **0, desligado explicitamente** no setup do GazeWarp (rodada 3, `FUN_1801672a0`). |
| `EnableLookAway` | Padrão false | Padrão 0 | Passado no setup; `LookAwayOffsetMax` 0–10, padrão 5; `LookAwayIntervalMin` 1–600, padrão 100; `LookAwayIntervalRange` 1–600, padrão 250 (docs; não verificados no binário). |
| `Landmarks_Size` | 68 ou 126 | — | **68** (padrão gravado no construtor da fábrica, rodada 9). |
| `BatchSize` | Máx. 1 | — | Não aparece no DLL; só nas docs. |
| `GazeRedirect` | Flag (estima só, ou estima + redireciona) | — | Efeito criado como `GazeRedirection` (redireciona). |
| Limiares de olhar | — | pitch/yaw low **20°**, high **30°** | Não há constantes 20/30 no cliente — os limiares vivem no modelo/SDK. |
| Limiares de cabeça | — | pitch low **15°** / high **25°**; yaw low **25°** / high **30°** | Idem — não estão no cliente. |
| `ModelDir` | — | Modelos do NGC na 1ª execução | Preset (string) → ModelDir, só se o preset não estiver vazio. |

### 2.3 O GazeWarp por dentro (o que as rodadas já provaram — resumo para os olhos)

- **Vtable:** `0x1802478c0`, **15 slots** (rodada 9). Slot 0 destrutor; **slot 1 criar** (`166f00`); **slot 2 configurar** (`FUN_1801672a0`); slots 3/4 aplicar/ler configurações; slot 5 liberar; **slot 6 Run por quadro** (`FUN_180168a60`, desmontado em `~/workspace/nvidia-broadcast/rodada33/core_dis.txt` — 2 ocorrências dos endereços `1801672a0`/`180168a60` confirmadas nesta sessão); slot 9 liberar imagem do nó; slot 10 retorna 1 ("nó sensível à resolução" — só o GazeWarp retorna 1, decide reinicialização após mudança de resolução); slot 14 grava dword em `+0x14`; slots 7/8/11/12/13 stubs (retornam 0).
- **Ordem exata do configurar (slot 2):** preset → criar efeito se nulo → `ModelDir` (só se preset não vazio) → `CUDAStream` → `UseCudaGraph` = 0 → `Landmarks_Size` = 68 → `EyeSizeSensitivity` = 3 → `EnableLookAway` → `NvAR_Load` → saídas (`OutputGazeVector`, `OutputHeadTranslation`, `GazeDirection`). Cada falha tem sua mensagem de erro própria.
- **Layout do nó:** **0x1b0 bytes**; fábrica `FUN_18013bbc0` despacha por `strcmp` (12 tipos, ordem fixa; `GazeRedirection` → GazeWarp 0x1b0, padrões 68 e 3 gravados no construtor); pós-criação `140410`.
- **Run por quadro (slot 6):** handle em `+0x150`, origem `+0x50`, destino `+0x58`, mutex global 5.000 ms; `EyeSizeSensitivity` em `+0x1a8` só é reaplicada com reload do efeito (byte sujo `+0x1ac` dispara reaplicação + `NvAR_Load`).
- **Trava RTX (para contexto, não é dos olhos):** `isTensorCoreGPU()` por NvAPI (Tensor Cores + arquitetura > 351 = Turing+), driver ≥ 57261; o `.nvi` pede `NvBroadcastSupportedGPUCheck` / `NvBroadcastMinDrvCheck` (nível critical). Não burlar.
- **Latência do Broadcast (mecanismo, rodadas 2–3):** limiar = (1000/fps) × 1,1 = **110% do orçamento de quadro (36,67 ms a 30 fps)**, evento 25 (`video-effects-quality-drop-lowend-GPU`), cooldown > 120 s confirmado. A latência real no PC do Tonny continua DESCONHECIDA.

## 3. Os 8 DESCONHECIDOS — o que é dos olhos e o que mudou

Contagem geral inalterada: **3 resolvidos (1, 5, 7), 5 parciais (2, 3, 4, 6, 8), 0 desconhecidos.**

| # | Item | Status | O que é dos olhos aqui |
|---|---|---|---|
| 1 | Código-fonte do Eye Contact | Resolvido (negativo: não existe aberto) | Fechado. Só samples que chamam o SDK. |
| 2 | Pesos do modelo | **Parcial** | Pacote OTA `nvbcast_ar_gw_v0_8`, TensorRT, via NGC/NIM. **Tamanho dos pesos: DESCONHECIDO.** |
| 3 | Arquitetura exata da rede | **Parcial** | Nome interno `NvMaxineGazeWarp` + `"Face Gaze Warp Models"` confirmam warp por dentro. Camadas/parâmetros/embeddings: **DESCONHECIDO**. Análogo público: STED-gaze — não é a Maxine. |
| 4 | Normalização pela pose | **Parcial** | Receita pública Sugano/Zhang (`M = S·R`). **Como a Maxine faz: DESCONHECIDO.** |
| 5 | Reflexo (brilho/óculos) | **Resolvido (negativo)** | Não há tratamento dedicado no cliente nem parâmetro no SDK/NIM; `specular` no binário é do relighting. Nosso método (tirar e recolocar, tecla H) não existe na NVIDIA — manter H. |
| 6 | Limiar de confiança p/ oclusão | **Parcial** | Controle é só a flag `DetectClosure` (On no AR SDK, 0 no NIM, nunca ajustada pelo cliente → ligada no Broadcast). **Número interno: DESCONHECIDO** (se existir, vive no modelo). |
| 7 | Eye Contact no File Processor | Resolvido (negativo: ausente) | Irrelevante para o Tonny (File Processor também exige RTX). |
| 8 | Latência/qualidade no PC do Tonny | **Parcial** | Mecanismo e fórmula do Broadcast decodificados. **Os ms reais no Xeon: DESCONHECIDO** — só o teste dele responde. |

## 4. Os 3 maiores buracos dos olhos (o que trava a nossa versão CPU)

### Buraco 1 — Velocidade: o warp sozinho já estoura a meta (desconhecido #8)
- Fato: correção warp **p90 72–76 ms**; Geometric **p90 3–10 ms**; detector de rosto p90 **70–85 ms** — tudo medido neste Linux de teste, com os 7 vídeos (`TESTE_VIDEOS.md`). Total por quadro em vídeo frontal: 50–85 ms. A meta é **< 33 ms no Xeon E5-2630**.
- Por que trava tudo: sem resolver a velocidade, nenhum outro acerto aparece ao vivo — o programa não chega a 30 fps. E os ms deste Linux **não valem** para o Xeon (o aviso do `TESTE_VIDEOS.md`: a 2ª rodada ficou mais lenta que a 1ª por carga da máquina, não por código).
- O que resolveria: o primeiro teste no PC do Tonny (instalar.bat → verificar.bat → iniciar.bat, anotar ms/quadro por etapa) + os experimentos E1/E2 da §5.

### Buraco 2 — Normalização pela pose: sabemos *que* existe, não *como* (desconhecido #4)
- Fato: o nosso recorte corrige roll (eixo dos cantos) e escala (distância dos cantos), mas **não compensa yaw/pitch da cabeça** antes do modelo. A NVIDIA normaliza o rosto inteiro pela pose antes de recortar. Com a cabeça virada, o `warp.onnx` recebe um olho "torto" e deforma.
- Por que é o 2º maior: é o passo 5 da NVIDIA que mais nos falta, e é o único buraco que pode ser atacado por experimento sem modelo novo — mas o `warp.onnx` **não foi treinado** com essa normalização, então pode piorar. É experimento com botão de voltar, não certeza.

### Buraco 3 — O modelo é generativo e o nosso é warp: o teto de qualidade é estrutural (desconhecidos #2 e #3)
- Fato: a Maxine **regenera** o patch inteiro (gira só o fator "olhar", redesenha olhos, luz, óculos e pose juntos). Nós **deslocamos pixels** que já existem. Quando o olhar precisa "aparecer" onde não havia pixel (olhar muito para o lado), não há o que deslocar — deforma. O patch único 256×64 dela existe porque a rede generativa precisa ver os dois olhos juntos (simetria, óculos, luz).
- Por que é o 3º e não o 1º: não dá para virar generativo sem treinar um modelo generativo novo (meses + dados). O caminho realista é deixar o warp rápido, alargar a faixa para 20°/30° (E2) e deixar o modelo pessoal fazer mais do trabalho de "regenerar". A oclusão (#6) entra aqui como buraco secundário: nossa heurística de cor de pele (> 0,65 por 4 quadros) pode desligar com armação grossa de óculos — a NVIDIA usa confiança de landmark, e o número interno dela é DESCONHECIDO.

## 5. Experimentos para a v0.4 — em ordem de ganho no Xeon

Ordem = maior ganho para olhos naturais ao vivo no Xeon, menor risco. Cada um com o que medir. Todos no `projeto-contato-visual/`, nenhum toca no Broadcast.

| # | Experimento | O que mudar | Como medir (mesmos 7 vídeos + teste no PC do Tonny) | Prioridade |
|---|---|---|---|---|
| E1 | Warp mais rápido (o gargalo) | (a) rodar o `warp.onnx` num recorte menor quando o olho é pequeno (ex. 64×48 em vez de 96×64, com `resize` de volta); (b) testar `--threads 4` no ONNX Runtime no Xeon (hoje o padrão é 2); (c) pular a inferência em quadros alternados e reutilizar o mapa de fluxo anterior | Warp p90 antes/depois nos 7 vídeos; alvo: warp p90 < 20 ms e total < 33 ms no Xeon. Se não chegar, o Geometric (3–10 ms) vira o modo padrão e o warp fica opcional. | **1 — alta** |
| E2 | Perfil "nvidia-20-30" | Novo perfil em `PERFIS`: olhar 20° total / 30° zero (pitch e yaw) e cabeça pitch 15°/25°, yaw 25°/30° — os números exatos do NIM. Hoje: `normal` (15, 30, 5, 12), `amplo` (15, 30, 10, 20), `nvidia` (15, 25, 15, 25). Separar pitch e yaw da cabeça em `trava_geral` (hoje é um único 20°/35°). | Mesmos 7 vídeos + teste no PC do Tonny com G ligando/desligando. Se deformar, voltar ao perfil normal. O medo de deformar a 15° veio de um teste com foto, não de vídeo. | **1 — alta** |
| E3 | Normalizar o recorte pela pose (experimento) | Em `recortar()`, girar a caixa do olho pelo yaw da cabeça (compensar 50% primeiro) antes de mandar ao modelo | Deformação com a cabeça virada, em vídeo. Se piorar, reverter — é parâmetro, não certeza. | **2 — alta (experimento)** |
| E4 | Oclusão com dois sinais | Só considerar o olho coberto se (a) fração de pele > 0,65 **e** (b) o diâmetro da íris ficar inválido/muito pequeno | Falsos desligamentos com óculos de armação grossa e sombra forte, nos 7 vídeos. Dois sinais erram menos que um. | **2 — média** |
| E5 | Parâmetro de tamanho mínimo do olho | Trocar o 18 px fixo por `olho_min_px` no `config.json` (ex. 14–24), equivalente ao `EyeSizeSensitivity` 2–6 da NVIDIA | Detecção × distância (rosto perto/longe) nos vídeos; o programa se adapta ao Tonny, não o contrário. | **3 — média** |
| E6 | Queda suave em curva S | Trocar a rampa linear de `caindo()` por curva em S (como `suavizar_subida`, que já existe) nos limiares de olhar/cabeça | Suavidade da transição ao olhar para o lado (subjetivo, em vídeo). | **3 — baixa** |
| E7 | Primeiro teste ao vivo no PC do Tonny | instalar.bat → verificar.bat → iniciar.bat, anotar ms/quadro por etapa, com webcam real | **É o único teste que resolve o buraco 1 de verdade.** Sem ele, todos os ms acima continuam sendo deste Linux. | **0 — pré-requisito** |

**Depois da v0.4 (não agora):** look away opcional (desligado por padrão — `EnableLookAway` + `LookAwayOffsetMax` 5°, intervalo 100/250); tecla para mostrar o olhar estimado (pitch/yaw) na tela; patch único 256×64 — só com um modelo generativo novo; treinar um modelo generativo próprio — trabalho de meses.

## 6. Pendências (não travam — onde voltar)

- P-O1. Como os landmarks chegam ao GazeWarp dentro do efeito (não há fio visível no cliente). Voltar: desmontagem do slot 6 (`168a60`) e do FaceTrack, com Ghidra (outro agente está instalando).
- P-O2. A matriz exata da normalização pela pose (#4). Voltar: experimento E3 + literatura Sugano/Zhang; não há fonte no binário.
- P-O3. O número interno de oclusão (#6), se existir. Voltar: só ver o modelo rodando (RTX) — fora do escopo; o E4 é o substituto prático.
- P-O4. Tamanho dos pesos do modelo Eye Contact (#2). Voltar: manifesto OTA / NGC — não baixar sem decisão do Tonny.
- P-O5. `Temporal` no setup do GazeWarp: o parâmetro existe no DLL, mas a ordem exata do slot 2 (rodada 3) não o lista nominalmente. Voltar: releitura do descompilado do `1672a0` com Ghidra.
- P-O6. Divergência `EyeSizeSensitivity` 2–5 (AR SDK latest) × 2–6 (NIM e cliente). Voltar: nenhuma ação — o cliente fixa 2–6, padrão 3; registrar a divergência.

## 7. Arquivos e evidências

- Este relatório: `inspecao-broadcast/OLHOS_GAZEWARP_RODADA33.md` (novo, local — não subido ao GitHub por este agente).
- Fontes no repo: `inspecao-broadcast/PIPELINE_BROADCAST.md` (10 passos, F1–F10), `inspecao-broadcast/MAPEAMENTO_COMPLETO.md` §1 (8 desconhecidos), §2 (trava RTX), §4.5 (rodada 3: setup GazeWarp), §4.6 (rodada 4: Run), §4.11 (rodada 9: vtable), §4.25/§4.26 (rodadas 25/26: slots e landmarks), `inspecao-broadcast/INSPECAO_BROADCAST_RODADA32.md` (itens 49–58), `projeto-contato-visual/contato_visual.py` (PERFIS, recorte, travas), `projeto-contato-visual/TESTE_VIDEOS.md` (ms p90).
- Evidência binária nova: `strings -a -n 5` no `NvBroadcastCore.dll` (13.936 strings; GazeWarp/Eye/NvAR/NvVFX listados na §2.1; negativos `DetectClosure`/`Blink`/`Occlu`/`BatchSize` = 0); `sha256sum` do instalador e do DLL; `objdump` (`~/workspace/nvidia-broadcast/rodada33/core_dis.txt`, 19.352.283 bytes — endereços `1801672a0`/`180168a60` confirmados); Craft Anything CLI 0.6.1 (`core-target-open` recusado em Clean Room).
- Fontes públicas (complemento): blog NVIDIA Eye Contact 2023-01-12 (https://developer.nvidia.com/blog/improve-human-connection-in-video-conferences-with-nvidia-maxine-eye-contact/), AR SDK Properties (https://docs.nvidia.com/maxine/ar/latest/API/Architecture/properties.html), AR SDK Using the AR Features (https://docs.nvidia.com/maxine/ar/latest/API/Architecture/using-ar-features.html), NIM Eye Contact Advanced Usage (https://docs.nvidia.com/nim/maxine/eye-contact/1.0.0/advanced-usage, atualizado 2026-11-17), STED-gaze (arXiv:2010.12307), ECC-Net (arXiv:1906.05378), DeepWarp (arXiv:1607.07215).
- Não tocado: `inspecao-broadcast/INSPECAO_BROADCAST_RODADA33.md` (agente da Rodada 33), nenhum arquivo do GitHub remoto, nenhum peso/modelo, nenhum download OTA.
