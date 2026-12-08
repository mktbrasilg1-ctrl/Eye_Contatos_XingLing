# ENTRADAS DO DESENHO — consolidação (Frente D1, só leitura)

**Data:** 2026-12-07 (noite)
**Âmbito:** só leitura e consolidação. Nada de código, nada de compilação, nada de protótipo. Não foi editado nada em `inspecao-broadcast/`, no índice/checklist do Broadcast, nem em `~/workspace/icontact/`.
**Projecto:** motor de REDESENHO dos olhos para o nosso programa de contacto visual (Rust) — Path A primeiro (transplante de íris), Path B depois (UNet de inpainting). Motor: CPU (Xeon E5-2630 v3, 16 GB RAM); RX 580 8 GB como acelerador opcional a medir. Orçamento: <33 ms/frame, ao vivo em reuniões, via OBS Virtual Camera.
**Regra de leitura:** só parâmetros e metodologia mapeados; nenhum texto proprietário copiado. Números com fonte (ficheiro/item); o que não foi medido está marcado como tal. Correcções ao enunciado da tarefa estão em §5.

---

## (a) Geometria do Broadcast — com números e fontes

### a.1 O patch

| Parâmetro | Valor | Fonte |
|---|---|---|
| Patch do modelo | **256×64 px, fixo, proporção 4:1**, dois olhos juntos, cortado do quadro **normalizado pela pose 6DOF** | R53-OLHOS.md OL-3 (85%); R45 item 1028 (inventário do fechado: "o patch único 256×64"); CHECKLIST_NOSSO.md R41-O6 (item 697) |
| Largura do patch | **W = 5w**, em que **w = largura de um olho = \|36−39\| = \|42−45\|** (índices iBUG) | R54-OLHOS.md OL-4 (item 1723, POR INTEIRO 85%) |
| Altura do patch | **H = 1,25w** (= W/4; olho ≈ 0,5w de altura, sobra ≈ 0,375w de margem vertical em cima/em baixo) | R54 OL-4 (item 1723) |
| w no patch normalizado | **w ≈ 51 px** (256/5) | R54 OL-4 (item 1723) |
| Centros dos olhos | **c_R / c_L = média dos landmarks 36–41 / 42–47**; distância entre centros **d ≈ 2w**; de canto externo 36 a canto externo 45 ≈ 4w, mais 0,5w de cada lado = 5w | R54 OL-4 (item 1723) |
| Landmarks | **68 landmarks, esquema público iBUG**; olhos: direito 36–41, esquerdo 42–47 | R45 item 1028; CHECKLIST R41-O7 (item 698); R53 §0: `Landmarks_Size` = 68 |
| Landmarks_Size no cliente | **68** (fixo no construtor da fábrica; AR SDK docs admitem 68 ou 126, o cliente fixa 68) | R33 §2.2 (tabela AR SDK × NIM × cliente); R53 OL (item 1675) |
| Pipeline completo (8 passos) | frame → detecção + 68 landmarks → pose 6DOF → normalização → corte do patch 256×64 → modelo regenera os olhos a olhar para a câmara → transformada inversa → composição com feather do halo(s) → nó `blend-layer` terminal mistura as camadas de todos os efeitos | R54 OL-4 (item 1723) |

**Discrepância registada (não resolvida):** a R54 OL-4 diz centros = média de 36–41 / 42–47 (6 pontos, incluindo cantos), mas o CHECKLIST R41-O7 (item 698) diz centros em média de **(37, 38, 40, 41) e (43, 44, 46, 47) — 4 pontos, sem cantos**. Para o desenho, usar a versão de 4 pontos (sem cantos) como hipótese de trabalho e confirmar em vídeo real; os cantos (36/39/42/45) definem w, não o centro.

### a.2 Sensibilidade / halo — a regra CPU (item 1723)

| Parâmetro | Valor | Fonte |
|---|---|---|
| `EyeSizeSensitivity` | **gama 2–6, padrão 3** (AR SDK latest diz 2–5; NIM e cliente dizem 2–6 — divergência registada) | R33 §2.2; R53 (item 1675, correcção OL-C-5: gama efectiva 2–6, não 2–5); R54 OL-2 (item 1721) |
| Setter (único ponto de entrada) | Vtable `NvMaxineGazeWarp` slot 3, fn `0x13cd00`: clamp **−1→3, <2→2, >6→6**; escreve `obj+0x1a8`, byte `obj+0x1ac = 1` (dirty → reload), copia `params+0x40` → `obj+0x1ad` (EnableLookAway); `obj+0x10 = 0`. Sítio de chamada virtual DESCONHECIDO (item 1721, 0%; exclusão 100%) | R54 OL-2 (item 1721); R53 (item 1675) |
| Passagem ao motor | `NvAR_SetU32(…, "EyeSizeSensitivity", …)` em `0x180167e7f–0x180167e94`, valor verbatim; única ocorrência de `EyeSize` no Core é o nome do parâmetro | R54 OL-3 (item 1722) |
| O que a sensibilidade muda | **NÃO muda os olhos dentro do patch — muda o HALO fora do rect do patch** (a região de blend). É um controlo de esconder a costura, NÃO de força | R54 OL-4 (item 1723); R53 OL-3; doc NIM: *"modifies the blending parameters to use a larger region around the eyes for blending"* |
| Regra do halo | **halo(s) = w × (0,25 + 0,25 × (s − 2))**, s 2–6 | R54 OL-4 (item 1723) |
| Halo por valor de s | s=2 → **0,25w**; s=3 (padrão) → **0,50w**; s=4 → 0,75w; s=5 → 1,00w; s=6 → **1,25w**. No patch normalizado (w≈51 px): ≈ 13 px / 26 px / 64 px | R54 OL-4 (item 1723) |
| Área tocada pela composição | (W + 2·halo) × (H + 2·halo): s=2 → **1,5×** a área do patch; s=3 → **2,2×**; s=4 → 2,9×; s=5 → 3,6×; s=6 → **4,5×** | R54 OL-4 (item 1723) |
| Exemplo concreto | Frame 640×480, w ≈ 60 px → patch 300×75 = 22 500 px; s=3 → composição toca 360×135 = 48 600 px ≈ **16% do frame**; s=6 → 450×225 ≈ **33% do frame** — sempre só mistura alfa por píxel, sem trabalho de modelo, dentro de <33 ms/frame em CPU | R54 OL-4 (item 1723) |
| Guia prático | Subir s quando o ângulo de olhar é grande (a costura vê-se mais porque o patch corrigido difere mais do original); baixar s quando a textura da pele tem de ficar intacta (s alto substitui mais pele pelo output do modelo e pode amaciá-la) | R54 OL-4 (item 1723) |

**Aviso de estatuto (importante):** a progressão **linear** do halo é **ESCOLHA NOSSA** — o mapeamento exacto da NVIDIA vive dentro do modelo fechado e não é publicado. O que o binário e os documentos provam é a estrutura (patch fixo + halo que cresce para fora + default 3 + gama 2–6). Item 1723: POR INTEIRO 85%.

### a.3 Blend — dois blends, não confundir (item 1722, 85%)

| Blend | Onde vive | Fonte |
|---|---|---|
| **Blend do patch** (transformada inversa + feather do patch 256×64) | **Dentro do modelo NvAR fechado** — nenhuma evidência no Core: zero strings `feather` / `iris` / `Iris` no Core inteiro; `0x1672a0` (Setup/Run do gaze, 6066 B) só define parâmetros NvAR e ponteiros de saída, sem geometria de patch, sem constante 256/64, sem código de blend, sem transformada inversa | R54 OL-3 (item 1722, PARCIAL 85%) |
| **Blend do grafo** (compositor terminal de camadas) | Fn `0x141280` constrói o nó `'blend-layer'` (chamada só de `0x180143c81`, última do construtor de grafo `0x143190`); 12 kernels `blendSingleLayerGPU_DarkenAlpha/Multiply` + `compositeBlendSingleLayer(OverZero)GPU_*` no `.nv_fatb` (VA `0x1802ed000`); zero kernels de gaze/olhos/warp | R54 OL-3 (item 1722) |

Correcção C618: a R53 apresentou as evidências de blend do Core como confirmação do blend do patch — refinado: o `blend-layer` do Core é o compositor terminal do grafo de efeitos, não o feather do patch. Tradução CPU: os efeitos produzem cada um a sua camada de saída e UM passo terminal de blend as compõe (modos DarkenAlpha/Multiply), na ordem camadas por efeito → um só blend final. E: o Core não faz geometria de olhos — a geometria (patch, halo, feather) vive no motor/regenerador, não no código que liga os parâmetros.

### a.4 Limiares de olhar e de cabeça + look-away

| Parâmetro | Valor | Fonte / estatuto |
|---|---|---|
| Limiares de olhar (gaze) | pitch/yaw **low 20°, high 30°** | R33 §2.2 (tabela NIM 1.0.0, docs) — **não há constantes 20/30 no cliente; os limiares vivem no modelo/SDK**. CHECKLIST R41-O8 (perfil `nvidia-20-30`, E2 [x]) |
| Limiares de cabeça | pitch **low 15° / high 25°**; yaw **low 25° / high 30°** | R33 §2.2 (NIM docs) — idem, não estão no cliente |
| Cone de trabalho | **~20° pitch/yaw** (blog técnico NVIDIA 2023-01-12, re-fetched R54 2026-12-07 20:29 UTC); fora do cone, a redirecção transita gradualmente para o olhar estimado e desliga-se; pestanejos e oclusões são detectados e preservam-se | R54 OL-4 (item 1723); REDESENHO_CPU_VERIFICACAO.md §3 |
| `EnableLookAway` | Parâmetro de **setup** (não de quadro): enviado **uma vez** no setup (`0x1672a0`, `NvAR_SetU32(…, "NvAR_Parameter_Config_EnableLookAway", node+0x1ad)`), nunca re-enviado a quente (o Run só re-envia o EyeSizeSensitivity quando dirty); enviado =1 sempre que o eye contact está ligado (R44, C304). **O que o efeito faz com ele lá dentro é DESCONHECIDO** (desconhecido nº 6) | R54 §0 (item 1100 / OL-12); R33 §2.2 |
| `LookAwayOffsetMax` / `IntervalMin` / `IntervalRange` | 0–10, padrão 5 / 1–600, padrão 100 / 1–600, padrão 250 | R33 §2.2 — **docs; não verificados no binário** |
| `DetectClosure` (detecção de pestanejo/fecho) | Padrão **On** no AR SDK; padrão **0** (desligado) no NIM; o Broadcast **nunca ajusta** (0 ocorrências) → no Broadcast vale o padrão do SDK: **ligado** | R33 §2.2 |
| Ordem exacta do setup do GazeWarp (slot 2, `0x1672a0`) | preset → criar efeito se nulo → `ModelDir` (só se preset não vazio) → `CUDAStream` → `UseCudaGraph` = 0 → `Landmarks_Size` = 68 → `EyeSizeSensitivity` = 3 → `EnableLookAway` → `NvAR_Load` → saídas (`OutputGazeVector`, `OutputHeadTranslation`, `GazeDirection`) | R33 §2.3; R45 item 1028 |
| Custo do modelo NVIDIA (referência, GPU) | **<5 ms por quadro em GPU via TensorRT**; treino em ~4M imagens, 25% sintéticas | Blog NVIDIA 2023-01-12, via REDESENHO_CPU_VERIFICACAO.md §3 |

### a.5 O que o host NÃO sabe (inventário do fechado — para o desenho não contar com isto)

Por eliminação (R45 item 1028, RESOLVIDO): (1) os 68 landmarks e os índices iBUG; (2) a pose 6DOF; (3) o patch único 256×64; (4) a regeneração pelo decoder; (5) o fade e os seus limiares; (6) a matriz de normalização; (7) o que o efeito faz com o `EnableLookAway`; (8) os pesos e a arquitectura (`nvbcast_ar_gw*.trtpkg`, OTA); (9) o que o `NvAR_Load` valida ou ignora por parâmetro. Tradução CPU (R45 item 1040): cada item é um módulo a reimplementar por nós — landmarks 68 + iBUG → MediaPipe FaceMesh 468 (já existe); pose 6DOF + normalização → `solvePnP`; patch 256×64 + regeneração → recorte + Path A (a maior parte do trabalho); fade + limiares → fade nosso com os mesmos limiares como ponto de partida; sensibilidade 2–6 → mesmo parâmetro/clamp/dirty; look-away → mesmo interruptor, parâmetro de Load.

---

## (b) Parâmetros dos olhos do AICONTACT — com números e fontes

O AICONTACT é a terceira técnica (nem warp nem generativo): **overlay AR** — desenha esclera + íris + pupila + glint + delineador, alinhados aos landmarks da íris, por cima do vídeo (A1 §A12). Detecção: MediaPipe FaceDetection + FaceMesh 468 + IrisTracking, sempre CPU no Windows (grafo `iris_tracking_cpu`; o de GPU existe mas nunca é usado — A2, C-A3/A34). Um rosto por vez. Sem modelo generativo, sem warp de fluxo óptico no pacote (A1).

### b.1 Modelos MediaPipe embarcados (A1 §A9, A2 §A32)

| Modelo | Tamanho | Fonte |
|---|---|---|
| `face_landmark` | 1.212.479 B | A2 §A32; INDICE A32 |
| `iris_landmark` | 2.539.984 B | A2 §A32; INDICE A32 |
| `face_detection_short_range` | 222.634 B | A2 §A32; INDICE A32 |
| Total / bundle | 3.975.097 B / `mediapipe` UnityFS 3.696.861 B | INDICE A32; A1 §A9 |
| Grafo no Windows | `iris_tracking_cpu.pbtxt` (3.720 caracteres); timeout **50.000 µs**; streams `FACE_LANDMARKS:face_landmarks`, `LEFT_EYE_IRIS_LANDMARKS`, `RIGHT_EYE_IRIS_LANDMARKS`, `face_landmarks_with_iris` | A1 §A10; A2 §§A52–A54; INDICE A54 |

### b.2 Landmarks da íris e geometria do olho AR

| Parâmetro | Valor | Fonte |
|---|---|---|
| Landmarks da íris (MediaPipe) | **5 por olho: centro + 4 pontos do contorno → centro e raio da íris**; contorno das pálpebras; cantos dos olhos (referência do centro do olho). Vector do olhar = centro da íris − centro do olho (em coordenadas normalizadas pela pose) | REDESENHO_CPU_PESQUISA.md §5/§7 (base do Path A). **Nota:** nas rondas A1–A5 o número "5 por olho" não aparece como contagem de landmarks da íris — o "5" que lá aparece são as 5 referências de posição/escala guardadas por `Iris.Setup` (A2 §A41). A contagem 5/olho vem do modelo MediaPipe Iris público, não da inspecção AICONTACT |
| Pilha de camadas do olho AR | `Iris Upper Layer`, `Iris Lower Layer`, `Iris Lower Layer Shadow`, `Iris Outer Layer`, `Eye Liner`, `Eye Masking Layer`, `Masking Layer Sprite`, `Glint`, `Glint [N]`, `Glint [Y]`, `Pupil`, `Lens 1–4` (cada uma com slider), `Color Mask`, `Mask Coordinates`, `Mask SoftnessX`, `Mask SoftnessY`, `Eye Layer Points`, `Expand AR Eyes` | A1 §A12 |
| Classes | `Iris` (íris + `irisOuterLayer` + `pupil` + `glint`), `Sclera`, `Glint`, `EyeMask` (máscara, `layerPrefab`), `EyeLiner` (delineador). Prefabs: `irisPrefab (2,928)`, `scleraPrefab (2,889)`, `glintPrefab (2,1167)`, `layerPrefab (2,1115)`, `eyeLinerPrefab (2,1125)` | A2 §A41 |
| Posição da íris (regra central) | Ponto médio das pálpebras `(initialPosition + finalPosition) / 2`, mais `right × (xAxisOffset − 3)` (esquerdo) / `right × (−(xAxisOffset − 3))` (direito), mais `up × (yAxisOffset − 3)`. **Offsets centrados em 3** | A2 §A41 (`Iris.ScaleAndPosition`, linhas 33632–33841); INDICE A41 |
| `xAxisOffset` | **= ângulo de rolagem × 0,25** (esquerda negativo, direita positivo) | A2 §A34/A42; INDICE A42 |
| `yAxisOffset` | **8 / 9 / 11 por terço da tela**: 11 (terço de baixo), 9 (meio), 8 (cima); tela dividida em `Screen.height / 3` | A2 §A45; INDICE A45 |
| Seguir vs. travar a íris | Webcam: se `isFollowingIris` → posição = `actualIrisPosition` (segue a íris real, olhar natural). Se NÃO segue (contato ligado) → ponto médio; e se `|angle| < 10°` (por olho, mais rígido que os ±20° do manager) → `straightFace = true` e posição = `actualIrisPosition`; senão valem os offsets `(xAxisOffset − 3)` / `(yAxisOffset − 3)` | A2 §A41 |
| `expandEyes` | **Booleano**: se a íris está no terço de baixo da tela **E** o contato está ligado → `expandEyes = true` (alarga o olho quando olha para baixo). GOs `lookingDownwardTracking` 602–605 | A2 §A45; A4 §A67 (item [N] v0.8); A5 §A72 (item 11 [N] v0.8) |

**Correcção ao enunciado da tarefa (§5):** o enunciado pedia "expandEyes (+0,25x/+0,40y)". **Esses factores não existem nas rondas A1–A5.** O `0,25` que existe é o factor do `xAxisOffset` (ângulo × 0,25) — outra coisa. Não foi encontrado nenhum factor de escala de expansão (nem +0,25x nem +0,40y) em A1–A5 nem no índice; o `expandEyes` mapeado é só o booleano + a condição de disparo. Ver §5.

### b.3 Pupila — respiração (A2 §A37, A48; INDICE A37)

| Parâmetro | Valor |
|---|---|
| Escala da pupila | **0,5× – 1,2×** (respira entre ~0,5× e ~1,2×) |
| Passo | `dilationSpeed` = **0,01** a cada **0,1 s** (`WaitForSeconds(0.1)`); cada passo muda 1% — ciclo 1,0→1,2 leva ~2 s; 1,0→0,5 leva ~5 s |
| Limites aleatórios | Fase "Increase": ao passar de `maxValue`, vira "Decrease" e sorteia `minValue = Random.Range(0,5; 1,0)`. Fase "Decrease": ao cair abaixo de `minValue`, vira "Increase" e sorteia `maxValue = Random.Range(1,0; 1,2)` |
| Arranque | Corrotina `PupilDilation` (`d__85`, linhas 37128–37355), iniciada no fim de `SpawnLens`; loop infinito; escala local das DUAS pupilas vira `Vector3(currentValue, currentValue)` |
| Estado no nosso programa | v0.6 [x] (A5 §A72, item 18) |

### b.4 Fade (A3 §A60, A62; INDICE A60/A62)

| Parâmetro | Valor |
|---|---|
| Curva | Rampa **LINEAR do alfa**, preserva RGB; `fadeSpeed` = **0,2**; passo a cada `WaitForSeconds(0,1)` — **5 passos × 0,1 s = 0,5 s no total** |
| Overshoot (sem clamp) | Fade-in passa de **1,2** no último passo; fade-out passa de **−0,2** |
| Onde existe | Mesma corrotina `FadeFilter` em 4 classes: `EyeLiner`, `Glint`, `Iris`, `Sclera` |
| `ToggleX(bool, FadeType)` | Mesmo estado → volta sem fazer nada; `Gradually (0)` → fade; `Immediately (1)` → alfa 0/1 na hora. `lastFadeType` na cena: 0 = Gradually |
| Regra de quando é o quê | **Fechar o olho some na hora** (`Immediately`); **perder o alinhamento some devagar** (`Gradually`); voltar a olhar mantém o último tipo. `increment[]` (9 constantes `[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]`) é campo **morto, nunca lido** |
| Estado no nosso programa | v0.7 [x] — fade de 0,5 s (A5 §A72, item 19). Nota: o nosso fade anterior era 150 ms; o dele é 0,5 s linear em passos de 0,1 s (A3 §A60) |

### b.5 Ângulos e limiares de cabeça / olho aberto (A2 §§A34/A42–A45; INDICE A34/A42–A45)

| Parâmetro | Valor |
|---|---|
| Ângulo de rolagem | `angle = Atan2(pos[4] − pos[168]).y, .x) × 57,29578 + 90`, a partir dos landmarks FaceMesh **4 e 168**; rosto reto = 0° (vector 168→4 aponta para baixo) |
| `faceDirection` / `straightFace` | `angle >= 20` → `"Right"`; `angle <= −20` → `"Left"`; senão `"Straight"`. Sai de reto quando `|angle| > 20°`; só volta a reto quando `|angle| <= 18°` (**histerese de 2°**) |
| Campo morto | `straightFaceBuffer` (cena: 2,25, Range 0–3) **nunca é lido**; `threshold` (0,075) **nunca é lido** (A2 §A48) |
| Centro do rosto | `Vector2.Distance(landmark 195, faceInCenter[0].position)` vs `distanceBuffer` = **15** (unidades Unity, 2D, não ângulo); acima de 15 → mostra `faceNotInCentered` + mensagem "Face Center". O giro de guinada (virar a cabeça para o lado) é pego por aqui (landmark 195, no nariz, sai do centro) |
| Olho aberto/fechado | Landmarks **190/133/159**, nos 4 objectos de `lookingDownwardTracking`: ângulo entre duas orientações (`Quaternion.Angle − 80`); acima de **90°** (`V_4 > 10`) → `eyesOpen = false`; abaixo de **85°** (`V_4 <= 5`) → `eyesOpen = true` (**histerese de 5°**) |
| Rígido por olho | `|angle| < 10°` → a íris volta a seguir a íris real (ver §b.2) |
| Limite de ângulo em graus (FAQ do site) | "Ponto ideal" de movimento; virar demais a cabeça "obviamente torna impossível fazer contato visual realista, e o efeito será arruinado"; webcam não pode ficar acima das sobrancelhas nem abaixo do queixo; não cobrir os olhos nem esfregar os olhos (o software procura os olhos que sumiram e gera glitches). **Nenhum limite numérico de ângulo foi encontrado nas strings** (A1) — os ±20°/±18° da A2 são o que há |
| Estado no nosso programa | v0.6 [x] — rolagem ±20° com compensação (A5 §A72, item 21/22) |

### b.6 Máscara da pálpebra — 9 pontos (A2 §A47; INDICE A47)

4 listas de 9 `AnnotationPoint` (cena, MB 2027), usadas para montar a máscara e o delineador:

| Lista | Índices FaceMesh |
|---|---|
| `leftEyeUpper` | 133, 173, 157, 158, 159, 160, 161, 246, 33 |
| `leftEyeLower` | 133, 155, 154, 153, 145, 144, 163, 7, 33 |
| `rightEyeUpper` | 263, 466, 388, 387, 386, 385, 384, 398, 362 |
| `rightEyeLower` | 263, 249, 390, 373, 374, 380, 381, 382, 362 |

Estado no nosso programa: v0.6 [x] — máscara de 9 pontos (A5 §A72, item 22).

### b.7 Cores das lentes e brilho (A1 §§A12–A13; A2 §§A38/A48; A4 §§A67–A68)

| Parâmetro | Valor |
|---|---|
| Cores de íris oferecidas (site) | **marrom, verde, azul, cinza** |
| Lentes | **Lens 1–4**, cada uma com slider; `LENS_NUMBER` (PlayerPrefs, padrão **1**); 4 `irisButtonRings`; `OnIrisButtonClick`. Métodos: `SetIrisColor`, `SetNewIrisColorAndBrightness`, `PickColorFromSlider`, `SpawnLens` |
| Brilho por camada (sliders manuais, PlayerPrefs) | `IRIS_COLOR_BRIGHTNESS` **0,5**; `SCLERA_COLOR_BRIGHTNESS` **1,0**; `PUPIL_COLOR_BRIGHTNESS` **0,5**. Métodos: `SetIrisBrightness`, `SetPupilBrightness`, `SetScleraBrightness`, `SetUnderLinerBrightness`; aplicados via `SpriteRenderer.set_color` |
| `autoBrightness` | **NÃO ajusta o brilho** (correcção C-A4 da A1): `lightIntensity` = média de (r+g+b)/3 sobre TODOS os pixels (0–1); só mostra o aviso `lowLightWarning` se `lightIntensity < 0,5` **e** o bool `"Toggle"` do Animator estiver ligado. A checagem só roda nos **primeiros 5 s** (`CalculateLightIntensityCoroutine`, 1 tick/s, `seconds < 5`). `lightIntensity` não é lido em nenhum outro lugar do código |
| Filtros Low/Medium/High | Selectores de resolução da webcam, não de efeito: Low **2 MP**, Medium **3 MP**, High **4 MP**; mesmos sprites (`scleraSprite (2,190)`, `lensSprite (2,193)`) |
| Estado no nosso programa | Brilho por camada [x] v0.5 (`brilho_iris/pupila/esclera` 0,5–1,5); cor da íris [N] v0.8 (A5 §A72, itens 4–5); o nosso hoje mantém a cor real |

### b.8 Temporização do contato e estados (A2 §§A39–A40; INDICE A39–A40)

| Parâmetro | Valor |
|---|---|
| `EyeContactTiming` (corrotina `d__87`, 1 tick/s, loop infinito) | Contato **ligado** (`isFollowingIris = false`, íris travada na câmara): dura `Random.Range(5, 11)` = **5–10 s**. Contato **desligado** (`isFollowingIris = true`, segue a íris real): dura `Random.Range(3, 6)` = **3–5 s**. Ciclo: ~5–10 s na câmara, 3–5 s natural, repetindo. (`Random.Range(int,int)` é [mín, máx), logo 5–10 e 3–5 exactos) |
| Estados (`CameraEyeContact`, enum `EyeContactStates`) | `SemiEyeContact = 0` (para e reinicia a temporização — ciclo liga/desliga); `NoEyeContact = 1` (para a temporização, `isFollowingIris = true` nos dois olhos — olhar natural sempre); `FullEyeContact = 2` (para a temporização, `isFollowingIris = false` — contato sempre) |
| Correcção | O teste-02 usava 4,0 s / 1,2 s como aproximação — os números reais dele são estes (C-A6, A2 §A39) |
| Contagem regressiva (A5 §A73) | `countdownTime = 300.` (5:00); no zero chama `CameraEyeContact(1)` = NoEyeContact. [N] v0.9, corte como opção desligada por padrão — fora do desenho do redesenho, registado só para não se perder |

---

## (c) Conclusões da pesquisa (Path A / Path B / GazeFlow / nenhum modelo pronto)

Fontes: `REDESENHO_CPU_PESQUISA.md` (2026-12-07) + `REDESENHO_CPU_VERIFICACAO.md` (2026-12-07, verificação independente por afirmação) + `ALTERNATIVAS_REDESENHO_RX580_CPU.md` (2026-12-07 noite, três frentes: provedores/RX 580, modelos, treino/datasets).

### c.1 Conclusão central — CONFIRMADA

**Não existe nenhum modelo generativo público, com pesos pré-treinados e licença permissiva (MIT/Apache/BSD), pronto a usar para redesenhar os olhos em CPU.** Todos os redirectores generativos conhecidos estão bloqueados por licença, por falta de pesos, ou por serem modelos de investigação orientados a GPU. O redesenho tem de ser CONSTRUÍDO, não descarregado. Veredicto da verificação: CONFIRMADO na formulação completa, com uma ressalva material — o levantamento original não incluía o GazeFlow (ver §c.4). Correcção metodológica: o WIRING-gaze.md (Reframe) foi FONTE dos veredictos do shortlist, não confirmação independente — a tabela do relatório reproduz quase literalmente a tabela do WIRING.

### c.2 O que o `warp.onnx` faz — NÃO é regenerativo (CONFIRMADO)

| Item | Valor medido / verificado |
|---|---|
| Ficheiro | `warp.onnx`, **2.531.703 B**, SHA256 `74bbd301288d2bd9c32f806ec32e6a10fee6e0b35c88c388739eb9c2d093c43a` (mesmo hash na cópia canónica em `projeto-contato-visual/modelos/warp.onnx`) |
| Estrutura (parse próprio, onnx 1.23.2) | ir_version 8, produtor pytorch 2.15.0, opset 17, **111 nós**, 24 initializers; entradas `img [1,3,64,96]` float + `turn [1,2]` float; saídas `flow [1,2,64,96]` + `bright [1,1,64,96]`; ops: 14 Conv, 11 Relu, 1 Tanh, 3 Resize. **Não existe nenhuma saída de imagem RGB — a rede não pode devolver uma imagem regenerada** |
| O que faz | Prevê um **campo de fluxo denso** (para onde cada píxel se move) + **correcção de brilho por píxel**, e o programa remapa os píxeis com esse fluxo. Arquitectura DeepWarp (Ganin et al., ECCV 2016, arXiv:1607.07215) |
| Consequência | É a melhor forma de **mover píxel** (fluxo aprendido + brilho, em vez de fluxo geométrico fixo), mas continua a mover píxel — **não sintetiza píxel novo**. Quando o olhar se desvia muito, não há esclera nova para revelar: o fluxo estica o que existe (artefacto "olho derretido"). É exactamente o problema que o Silvio apontou |
| **Custo medido (nosso, Fase 1 PoC, nesta VM, via `ort` CPU)** | Média **4,727 ms** por inferência a 64×96 (p50 1,483 ms). É o **tecto de custo de referência** para um modelo pequeno de patch |
| Proveniência | "Do projeto Icontact" é a procedência registada no cabeçalho do nosso `contato_visual.py` — a proveniência do ficheiro a partir do repo Icontact **NÃO foi confirmada ao nível do ficheiro** (o repo existe, github.com/berkayozdemr/icontact, Apache-2.0 + MIT, CPU-only, README: "Runs on the processor alone; no graphics card needed" — mas o `warp.onnx` não foi localizado dentro dele) |

### c.3 Path A — "Transplante de íris" (RECOMENDADO PRIMEIRO)

Na linha do GazeDirector (Wood et al., Eurographics 2017, arXiv:1704.08763 — ajuste de modelo 3D da região do olho; deforma as pálpebras com fluxo derivado do modelo + **renderiza globos oculares 3D sintetizados com a textura real da íris** e compõe-nos fotorealisticamente; não se encontrou implementação pública permissiva verificada — a implementação seria NOSSA):

1. Extrair o patch do olho normalizado pela pose (como o Broadcast: normalizar pela pose 6DOF antes de cortar).
2. Amostrar a textura da íris real (disco/elipse da íris, com o brilho especular incluído — o brilho viaja COM a íris, o que é correcto, ao contrário do warp, que o arrasta).
3. Renderizar a íris amostrada na posição de olhar-para-a-câmara, com a forma elíptica dada pelos landmarks.
4. Preencher a área desocupada com esclera amostrada do próprio olho (o overlay actual já faz isto).
5. Misturar com máscara suave (o fade de 0,5 s e o limiar progressivo por ângulo do olhar, já mapeados no Broadcast: redução além de 20°/30°).

- **Custo: nenhuma inferência nova** — só o MediaPipe que já corre + desenho. É o único caminho que cabe no orçamento de <33 ms/frame sem risco.
- **Base que já temos:** MediaPipe FaceMesh 468 + Iris (5 landmarks por olho: centro + 4 do contorno → centro e raio; contorno das pálpebras; cantos dos olhos). Daí sai o vector do olhar (centro da íris vs. centro do olho), o raio da íris e a abertura da pálpebra.
- **Limites honestos:** não sintetiza esclera que nunca foi vista nem muda a forma da pálpebra; em ângulos extremos continua limitado (oclusão). Só um modelo aprendido (Path B) sintetiza conteúdo novo.
- **Critério de sucesso (proposto):** comparação lado a lado nos 7 vídeos contra o modo warp — a íris visível é a real, sem distorção de esticamento; medir ms/frame (tem de ficar <33 ms) e % de correcção (tem de igualar ou superar o warp). **Nada disto foi medido ainda.**

### c.4 Path B — UNet pequena de inpainting no patch do olho (treinar a nossa)

- Formulação do GazeAnimation/TIP 2022 (Zhang et al., DOI 10.1109/TIP.2022.3191852 — inpainting: GCM + GAM + PAM), reduzida ao patch: entrada patch do olho **128×64×3 + olhar-alvo (2 floats) → patch regenerado 128×64×3**. Treino em dados emparelhados por construção — Columbia Gaze (56 sujeitos × 21 direcções de olhar) é o ideal; GazeCapture é o maior conjunto público.
- **Custo estimado (NÃO medido):** UNet de ~1M parâmetros a 128×64 ≈ 0,5–1,5 GFLOPs → **~5–15 ms no Xeon** (estimativa por escala a partir dos 4,7 ms medidos do `warp.onnx` a 64×96). Caberia no orçamento, **a confirmar com medição**. A estimativa não foi verificada em nenhuma fonte — plausível em ordem de grandeza, por medir.
- **Treino — o que seria preciso (ALTERNATIVAS §5.2):** não há GPU nesta máquina para treinar. **Distinção decisiva:** a UNet pequena **supervisionada** (sem GAN/discriminador/VGG) é muito mais leve. Cálculo explícito com hipóteses declaradas (**não medido**): Columbia 5.880 img × 100 épocas ≈ 0,88 PFLOP → **≈2,7 h ideais, ~0,5–1 dia com overhead** no Xeon; subconjunto GazeCapture 100k × 20 épocas → ~1–2 dias. GAN completo estilo ST-ED/GazeAnimation: 1 dia GPU → 10–30 dias CPU; 2 dias → 20–60 dias por corrida, ×3–5 corridas — desaconselhado como primeiro passo. Pico FP32 do Xeon E5-2630 v3 ≈ 307 GFLOPS (cálculo, não medido; **8 núcleos / 16 threads, 2,4/3,2 GHz, AVX2+FMA3** — correcção à premissa de 6C/12T; confirmar no PC do Tony).
- **Nuvem gratuita (Dez 2026, sem contas criadas):** Kaggle é a melhor — 2×T4, ~30 GPU-h/semana, sessões 12 h, mas só **20 GB de disco** (Columbia cabe; GazeCapture/ETH-XGaze não). Colab free: T4 sem quota publicada, 12 h, morre ao fechar o browser. Lightning: ~30 créditos (≈75 h T4).
- **Não existe um mínimo publicado** para UNet de inpainting de olho. Referências: He et al. 64×64 (qualidade aceite, preferência 91% vs DeepWarp); GazeFlow 64×32; GazeAnimation máscara 30×50/46×80 + CFM. O 128×64 do Path B está acima desses pontos — **o risco é qualidade/generalização (Columbia só tem 56 sujeitos), não resolução**.
- **Veredicto do Path B:** fazível, mas só na versão pequena supervisionada. Confiança ~75%.

### c.5 Datasets — nenhum é permissivo (ALTERNATIVAS §5.1)

| Dataset | Tamanho | Licença | Uso privado (só Tony)? |
|---|---|---|---|
| **Columbia Gaze** | 5.880 img, 56 subj, 21 olhares | "non-commercial use only" (CAVE, sem licença-padrão) | **Sim, com ressalva — o mais defensável** (não exige "research"). **Único com PARES** (mesmo sujeito, 21 olhares) — ideal para treino supervisionado pareado |
| **GazeCapture** | 2.445.504 frames, 1.474 subj, ~200 GB | LICENSE.md própria, research-only, non-transferable | Sim, com ressalva maior ("research use only" + só colegas da mesma instituição); **proíbe expressamente incluir "models trained on dataset" em aplicações comerciais** |
| **ETH-XGaze** | 1.083.492 img; 130 GB a 224px | CC BY-NC-SA 4.0 + termos adicionais | **Provavelmente não obtenível**: registo exige e-mail institucional, pedidos não-institucionais "rejected without further notice"; termos exigem "non-commercial academic purposes" e proíbem treinar redes para uso comercial e redistribuir o modelo |
| **CelebA / CelebGaze / CelebHQGaze** | — | Acordo MMLAB: non-commercial research only; proíbe explorar comercialmente imagens **e dados derivados** | Sim, com ressalva; CelebGaze é não-pareado e sem rótulo de ângulo (não serve o treino pareado do Path B). Código GazeAnimationV2 é Apache-2.0 — código ≠ dados |
| **MPIIGaze / MPIIFaceGaze / RT-GENE / Gaze360** | — | Todos CC BY-NC-SA 4.0 ou licença própria research-only (Gaze360: research/non-commercial, sem redistribuição) | Sim, com ressalva ("scientific purposes"); pouco úteis para o Path B (rosto inteiro / estimação, não redirecção pareada) |

**Correcção importante:** os textos dizem quase todos "research/scientific/academic purposes", não "personal use" — o uso privado do Tony é não-comercial mas cai numa **zona cinzenta literal**. Única fonte 100% limpa para publicar um dia seriam **dados próprios** (gravar Tony/voluntários com consentimento, protocolo tipo Columbia) — proposta, não facto. Pesos pré-treinados herdam a contaminação NC.

### c.6 GazeFlow — o quase-candidato (NÃO é o nº 1)

| Item | Valor |
|---|---|
| Repo | `CVI-SZU/GazeFlow`, "Gaze Redirection with Normalizing Flows" — redireccionamento por normalizing flow (encode/decode), generativo |
| Código / pesos | Código **MIT**; modelo pré-treinado ETH-XGaze no Google Drive + demo Colab; **licença dos pesos por declarar** (o MIT cobre o código); pesos treinados em ETH-XGaze (CC BY-NC-SA 4.0, não-comercial) |
| Por que não refuta a conclusão | **TensorFlow 2.3 + CUDA** (`CUDA_VISIBLE_DEVICES=0` em todos os comandos), **sem ONNX, sem caminho de inferência em CPU documentado**; demo a correr em Colab (GPU). Confirmação directa: repo lido directamente em 2026-12-07 — MIT confirmado; `evaluation.py` com `encode`/`decode`; ficheiro do Drive não testado a descarregar |
| O que exigiria | Portar TF 2.3 → ONNX, medir custo em CPU, esclarecer a licença dos pesos (pedido de clarificação escrita aos autores). **Avaliar DEPOIS do Caminho A** |
| Colisão de nomes — NÃO CONFUNDIR | Existe OUTRO "GazeFlow" — arXiv:2602.19966v1, CHI EA '26, "Personalized Ambient Soundscape Generation for Passive Strabismus Self-Monitoring" (Tsinghua) — monitorização de estrabismo por webcam + som ambiente; **NÃO é redireccionamento do olhar**, não serve para o nosso objectivo |

### c.7 Shortlist — veredictos que interessam ao desenho (resumo)

| Modelo / técnica | Veredicto |
|---|---|
| ST-ED (NeurIPS 2020, ETH+NVIDIA, arXiv:2010.12307) | **Referência de arquitectura apenas.** Rosto 128×128; dupla GPL/MIT com excepções NVIDIA (ficheiros com cabeçalho NVIDIA sob licença NVIDIA, não-comercial); licença dos pesos NÃO declarada; treino 1–2 dias numa GPU — **NÃO confirmado** (lidos paper e suplemento integral: nenhum publica tempo de treino; batch 20, 3 épocas, ~210k iterações, 128×128, DenseNet growth 32). Repo real: `zhengyuf/STED-gaze` (`zhengyuf/ST-ED` dá 404). **Tecnicamente exportável para ONNX (~70% plausível)** — e mesmo assim bloqueado pela licença. Não ler o código (A8) |
| GazeCorrection 2019 (arXiv:1906.00805) | Paper existe; repo redirecciona hoje para GazeAnimationV2 (Apache-2.0). TF 1.4 / Python 2.7 — inutilizável como está |
| GazeAnimation (ACM MM 2020) | Sem ficheiro LICENSE = sem concessão; pesos V1/V2 no Drive; Python 3.6 / tensorflow-gpu 1.9 — inutilizável |
| GazeAnimationV2 (TIP 2022) | **TEM LICENSE Apache-2.0**; pesos pré-treinados **não encontrados no README** (NÃO VERIFICADO) — inutilizável sem pesos |
| interpGaze (ACM MM 2020, arXiv:2010.04513) | Paper confirmado; "MIT + BaiduYun com palavra-passe" **NÃO VERIFICADO de forma independente** (única fonte: WIRING-gaze.md; repo não localizado; degradado para alegação <50%) — inutilizável |
| HzDmS/gaze_redirection | MIT confirmado; **sem pesos pré-treinados** (só treino) — inutilizável |
| DeepWarp (ECCV 2016, arXiv:1607.07215) | Ideia JÁ em mão via `warp.onnx`. Não se encontrou código/pesos públicos verificados. (ID correcto 1607.07215; o 1605.09361 aventado estava errado) |
| GazeDirector (Eurographics 2017, arXiv:1704.08763) | **Referência de TÉCNICA** — a ideia do transplante de íris (§c.3). Sem implementação pública permissiva verificada |
| GazeGaussian (ICCV 2025) | Excluído (GPU/CUDA, sem LICENSE, dados ETH-XGaze NC) |
| LivePortrait (arXiv:2407.03168) | Excluído como redirector (animador, não corrector; ~636 MB de pesos; InsightFace não-comercial; 12,8 ms/quadro numa RTX 4090) |
| CUDA-GHR (WACV 2023, arXiv:2106.10852) | Paper existe; a ligação ao patch 256×64 e à "linhagem Park et al." **NÃO está verificada** |
| Modelos novos 2025 (RTGaze, Roll Your Eyes, GazeCtrl, Eyes Direction LoRA) | Nenhum usável: RTGaze **61 ms/imagem numa RTX 3090** (já >33 ms), código ainda não publicado; GazeCtrl ControlNet **1.768 M params / 3,54 GB** + backbone Qwen, 16 passos de difusão, **24–27 GiB VRAM**, erro ~56° em held-out; difusão/3DGS — pesados demais |
| LaMa / MI-GAN (inpainting genérico) | LaMa ONNX 208 MB Apache-2.0, ~1,6 s/erase em CPU a 512²; MI-GAN 28,1 MB MIT, ~1 s/fill em CPU. **Preenchem a partir do contexto, não desenham íris a olhar para a câmara**; no máximo preenchimento da área vacada no Path A; velocidade a 128×64 não medida |
| Hugging Face (geral) | Nada utilizável encontrado (buscas feitas; busca não exaustiva): "gaze redirection" → `[]`; "gaze correction" → `[]`; "eye contact" → só 2 classificadores ASD de vídeo. **Nenhum redireccionador em ONNX no HF nem no ONNX Model Zoo** |
| NVIDIA Maxine Eye Contact | O alvo (regeneração por decoder); pesos OTA, proprietários; GPU RTX — excluído por definição |

**Correcções a não repetir:** o paper **"GazeGAN (CVPR 2022, Chen et al., NVIDIA)" NÃO EXISTE** — confirmado: no CVPR 2022 só há papers de estimação do olhar; única fonte é um blogue secundário (frameandfocal.com), sem ligação nem DOI. **Não citar.** O "GazeGAN" da literatura é outra coisa (Che et al., arXiv:1905.06803 — saliência, não correcção) e o TIP 2022 cita o seu próprio "GazeGAN [13]" (Zhang et al. 2019). NITEC / OpenVINO `gaze-estimation-adas-0002` (estimação, não redireccionamento): licença e custo CPU **NÃO VERIFICADOS** — saiu do shortlist até haver confirmação.

### c.8 RX 580 como acelerador opcional — o que muda e o que não muda

| Provedor | RX 580 (Win 10)? | Veredicto |
|---|---|---|
| **ONNX Runtime CPU (actual)** | N/A (Xeon AVX2) | **Viável — base actual, manter como referência/fallback (95%)** |
| **ONNX Runtime DirectML** | Sim, em princípio (DX12 FL 12_0, GCN ≥1ª gen) | **Viável com trabalho — candidato nº 1 a medir; ganho no patch incerto (~40%)** |
| **NCNN + Vulkan** | Sim, em princípio (Vulkan 1.3) | Viável com trabalho — 2º candidato; exige conversão pnnx + FFI C++/Rust |
| **MNN** | Sim, em princípio (Vulkan FP16=A, OpenCL) | Viável com trabalho — 3º candidato; exige conversão `.mnn`, sem binding Rust oficial |
| **OpenVINO CPU** | Não (plugin GPU só Intel); E5 v3 pré-Scalable, fora da lista validada | Viável com trabalho / incerto — ganho medido ≈0 vs ORT CPU |
| **tract (Rust)** | Não — sem GPU, confirmado pelos mantenedores | Viável só como alternativa CPU pura; ~85% testes ONNX, opset 9–18 |
| ROCm / HIP SDK | **Não** — Polaris sem suporte (cortada em v5.x / desde 4.5; HIP SDK reporta "no ROCm-capable device") | **Inviável (90%)** |
| CUDA / TensorRT | **Não** | **Inviável (100%)** |

- **RX 580 (Polaris/GCN 4):** DirectX 12 FL 12_0 (não 12_1/12_2 — chega para DirectML); Vulkan 1.3; OpenCL 2.1; FP32 ~6,2 TFLOPS; **FP16 ~6,175 TFLOPS — 1:1 com FP32, sem ganho 2×**; sem tensor cores / INT8 / BF16 / RT cores; PCIe 3.0 x16, 256 GB/s; driver legacy — último Adrenalin Win 10/11 indicado: **24.3.1**.
- **DirectML em concreto:** 1.15.2, opset 20 (excepto GridSample 5D e DeformConv); em **sustained engineering** (a Microsoft empurra projectos novos para WinML); disponível desde **Windows 10 1903** (confirmar o `winver` do Tony); em Rust, feature `directml` da crate `ort` + build DirectML do ONNX Runtime (não o build CPU 1.32.0 actual) — distribuir `onnxruntime.dll` + `DirectML.dll`; obrigatório `enable_mem_pattern=false`, `ORT_SEQUENTIAL`, 1 thread/Run por sessão. Operadores de UNet pequena (expectativa, não prova): Conv ~90%, Resize/upsample ~80%, Concat ~90%, Sigmoid/Tanh ~90%, ConvTranspose ~75%. **Só o profiling do ORT no nosso `.onnx` prova.**
- **Números públicos de latência (nenhum é o nosso patch/UNet nem a RX 580):** DirectML GTX 1650 Ti (YOLOX): 4,8–5,0 ms inferência vs CPU EP 8,8–9,3 ms; GTX 970 DirectML: 68–69 FPS vs CPU ~27 FPS (i5-6400). **Contra-exemplos (modelos pequenos):** DirectML RX 6600 (LSTM pequeno): **5,82×–59,93× mais lento que o CPU**; embedding 33M batch=1: DirectML 17,9 ms p50 vs CPU 18,9 ms — empatado. NCNN Vulkan GTX 1060 (NanoDet 320×320): 3,40 ms vs CPU i7-8700 10,32 ms. OpenVINO ≈ CPU: 67–73 vs 66–71 FPS.
- **Resposta honesta:** a placa tem potência bruta de sobra, mas **não há prova pública de que ganhe do CPU num patch tão pequeno, quadro a quadro** — e há prova do contrário em modelos pequenos. **O motor continua a ser o CPU até uma medição no PC do Tony provar o contrário.** A RX 580 é um acelerador opcional a medir, não a solução — e hoje nem há modelo para acelerar: o `warp.onnx` já corre a 4,727 ms em CPU.
- **Ordem de medição (quando houver modelo):** (1) DirectML via `ort` vs CPU; (2) NCNN+Vulkan se falhar; (3) OpenVINO/tract só como alternativas CPU, baixa prioridade; MNN só se 1 e 2 falharem. Critério: mediana + p90/p99 por quadro, com warm-up.

### c.9 Qualidade vs Broadcast — honestidade por alternativa

| Alternativa | Entrega a qualidade do Broadcast? |
|---|---|
| Path A (transplante de íris, código nosso) | **Não provado.** Redesenha com a íris real (não move píxel), mas não sintetiza conteúdo novo; em ângulo grande, olho fechado ou óculos pode ficar aquém. Só a medição e o teste vivo dizem |
| Path B (UNet 128×64 nossa, Columbia Gaze) | **Não provado.** É a única que sintetiza conteúdo novo; mas treinada em 56 sujeitos, a generalização é o risco; qualidade por medir |
| GazeFlow portado (TF 2.3 → ONNX) | **Não provado.** Modelo real e generativo, mas qualidade em CPU por medir; licença dos pesos por esclarecer; dados ETH-XGaze NC |
| ST-ED (pesos do Drive) | **Bloqueado por licença** — qualidade do paper não é usável aqui |
| DirectML / NCNN na RX 580 | **Não muda a qualidade** — só muda onde corre a inferência. Sem modelo, não há nada para acelerar |
| Modelos novos 2025 (difusão / 3DGS) | **Não** — pesados demais (gigabytes de VRAM, dezenas de ms em GPU RTX) para <33 ms/frame no PC do Tony |
| LaMa / MI-GAN (inpainting genérico) | **Não** — preenchem a partir do contexto; não desenham uma íris a olhar para a câmara |

**Nenhuma alternativa entrega, hoje, qualidade igual à do Broadcast com prova.** O que existe são caminhos para a construir (A e B) e um acelerador opcional para medir (DirectML).

### c.10 Números medidos nossos (para o orçamento de <33 ms/frame)

| Medição | Valor | Origem |
|---|---|---|
| `warp.onnx` 64×96, ort CPU, esta VM | Média **4,727 ms** (p50 1,483 ms) | Fase 1 PoC Rust, `teste-03/poc/resultados/RELATORIO_FASE1.md:42` |
| Detecção MediaPipe | **9,21–11,10 ms/quadro** | Fase 1 PoC (citado em REDESENHO_CPU_PESQUISA.md §9) |
| UNet 128×64 no Xeon | **5–15 ms — ESTIMATIVA por escala, NÃO medida** | REDESENHO_CPU_PESQUISA.md §5; ALTERNATIVAS §5.3 |
| Path A (transplante) | **Sem medição** — só MediaPipe (já medido acima) + desenho; custo do desenho por medir | — |

---

## (d) Perguntas abertas de desenho que os dados actuais NÃO respondem

Nenhuma destas tem resposta nos ficheiros lidos. São perguntas para o desenho (Fase 1), não para mais pesquisa de modelos.

### d.1 Amostragem da esclera e da íris (Path A)

1. **Como amostrar a esclera para preencher a área desocupada?** O overlay actual já amostra esclera, mas não está mapeado: de que região se amostra (anel à volta da íris? faixas laterais junto aos cantos? média de cor?), com que raio de amostragem, e como se evita amostrar vasos sanguíneos, sombra da pálpebra ou o glint? Nenhuma fonte lida descreve a amostragem da esclera.
2. **Como amostrar a íris sem levar a pálpebra junto?** Quando o olho está semi-aberto, o disco da íris está cortado pela pálpebra superior/inferior. O que se amostra — só a parte visível (elipse truncada)? E ao re-renderizar, como se recorta a íris amostrada pela nova abertura da pálpebra (máscara de 9 pontos do AICONTACT, §b.6)?
3. **Raio da íris instável?** O raio sai dos 5 landmarks da íris do MediaPipe (centro + 4 do contorno). A precisão do raio em vídeo real 640×480 não foi confirmada — se o raio tremer quadro a quadro, o transplante treme. Falta medir a estabilidade do raio nos 7 vídeos (pendência já listada em REDESENHO_CPU_PESQUISA.md §9).
4. **O brilho especular (glint) viaja com a íris — mas para onde?** A pesquisa diz que o glint incluído na amostra é correcto (ao contrário do warp, que o arrasta). Mas o glint real depende da posição da luz e da posição do olho: ao recentrar a íris, o glint recentrado fica no sítio fisicamente certo, ou devia ficar fixo (a luz não se moveu)? Nenhuma fonte responde.
5. **Cor da íris vs. lentes:** o Path A usa a íris REAL (a cor da pessoa). O AICONTACT permite trocar a cor (marrom/verde/azul/cinza, §b.7) — no nosso programa, a troca de cor é opção [N] v0.8. O transplante deve preservar a opção de lente (tint sobre a íris amostrada) ou a lente fica para depois do Path A? Decisão de desenho, não mapeada.
6. **Íris elíptica vs. circular:** a forma de renderização é a elipse dada pelos landmarks — mas que elipse, exactamente? A abertura da pálpebra deforma a elipse visível; a íris real é circular e a projecção dá a elipse. Qual a parametrização (raio horizontal/vertical, centro, rotação pela pose)? Não mapeada.

### d.2 Olho fechado, pestanejo, perfil, óculos

7. **Olho fechado / pestanejo:** quando o olho fecha, não há íris para amostrar nem para renderizar. O Broadcast tem `DetectClosure` (padrão On no AR SDK — §a.4) e preserva pestanejos; o AICONTACT tem o limiar olho aberto/fechado 90°/85° com histerese de 5° (§b.5) e o fade `Immediately` ao fechar (§b.4). Mas **o que o Path A faz no quadro em que o olho está fechado** — congela o último patch? some o transplante (fade-out imediato)? usa o limiar 90°/85° do AICONTACT ou outro? E com que latência se detecta o fecho (o limiar é por quadro, mas a íris some antes do ângulo passar 90°)? Não respondido.
8. **Perfil / ângulo grande:** fora do cone de ~20° (Broadcast) o efeito transita gradualmente e desliga-se; o nosso perfil `nvidia-20-30` (olhar 20°/30°, cabeça pitch 15°/25°, yaw 25°/30°) já existe. Mas **o que o Path A faz entre 20° e 30°** — reduz a opacidade do transplante linearmente? mistura transplante + original? E além de 30° — desliga de vez (como o Broadcast) ou mantém um transplante parcial? A forma da queda progressiva está por definir (CHECKLIST R41-O8: "falta a forma").
9. **Óculos:** o FAQ do AICONTACT diz que o reflexo de óculos é um limite; a heurística nossa de oclusão (cor de pele > 0,65 por 4 quadros) pode desligar com armação grossa (R33 §2.2, nota E2); a NVIDIA usa confiança de landmark e o número interno dela é DESCONHECIDO. **Como o Path A lida com armação a tapar parte da íris, reflexo da lente a tapar a íris, ou óculos escuros?** Amostra-se através do reflexo? Desliga-se? Nenhuma fonte responde.
10. **Um olho tapado / um olho visível:** o patch do Broadcast é único com os dois olhos juntos. Se um olho está tapado (mão, cabelo, armação) e o outro não, o transplante aplica-se só a um olho? O patch único obriga a tratar os dois juntos ou permite máscara por olho? Não respondido.
11. **Olho a olhar para baixo (`expandEyes`):** o AICONTACT alarga o olho ao olhar para baixo (§b.2) — mas sem factor de escala mapeado (ver §5). O Path A precisa de alargar a abertura ao olhar para baixo? Se sim, de quanto, e com que forma (só vertical? elipse maior?)? Não respondido.

### d.3 Composição, feather e estabilidade temporal

12. **Feather do halo:** a regra do halo (§a.2) dá a LARGURA da margem de blend, mas **não a curva do feather** (linear? gaussiana? suave em S? em quantos passos?). O AICONTACT usa fade temporal linear 0,2/0,1 s (§b.4), não feather espacial. A curva espacial do feather do patch não está em nenhuma fonte lida — é escolha de desenho a afinar em vídeo real.
13. **Estabilidade temporal:** o que impede o transplante de tremer quadro a quadro (raio da íris, centro, pose)? O Broadcast tem `Temporal` (1/0; padrão `0xffffffff` no NIM — R33 §2.2) e o AICONTACT tem a temporização liga/desliga 5–10 s / 3–5 s (§b.8). O Path A precisa de suavização temporal de quê (centro? raio? opacidade?) e com que constante de tempo? Não respondido.
14. **Transição olhar natural ↔ corrigido:** o AICONTACT alterna 5–10 s corrigido / 3–5 s natural (§b.8) com fade de 0,5 s (§b.4). O nosso programa, ao vivo em reunião, deve alternar também (olhar "vivo", não fixo) ou ficar sempre corrigido? Se alternar, com que tempos — os dele (5–10 / 3–5) ou outros? Decisão de desenho.
15. **Dois blends no nosso programa:** o Broadcast separa blend do patch (dentro do modelo) e blend terminal do grafo (§a.3). No Path A, o "blend do patch" é a nossa composição com feather do halo — mas **onde vive o blend terminal** no nosso programa Rust (que hoje não tem grafo de efeitos)? É preciso desenhar o passo terminal antes de o Path A entrar, ou o Path A compõe directo no frame? Não respondido.
16. **Normalização pela pose:** o patch é cortado do quadro normalizado pela pose 6DOF (§a.1). Que normalização, exactamente — `solvePnP` + rotação inversa completa (R45 item 1040), ou só correcção de rolagem (o AICONTACT só compensa rolagem, ângulo × 0,25, §b.2)? E a transformada inversa de volta ao frame — com que interpolação (bilinear?)? Não mapeado ao nível de implementação.

### d.4 Qualidade, medição e decisão

17. **Critério de "igual ao Broadcast":** o critério proposto (§c.3 — lado a lado nos 7 vídeos, ms/frame <33, % de correcção ≥ warp) é uma proposta, não uma medição. **Quem decide que o transplante "chegou ao igual" — comparação visual do Silvio? métrica numérica?** E qual a métrica de % de correcção do Path A (a mesma do warp? outra)? Não definido.
18. **Raio da íris e escala do patch em vídeo real:** w (largura do olho) em píxeis varia com a distância à câmara. O patch é 256×64 fixo no modelo, mas no nosso programa o patch é "fixo 4:1 escalado à face" (§a.2) — escalado a QUÊ, exactamente (w? distância inter-ocular d ≈ 2w? largura da face?)? E a que resolução se faz o transplante (patch nativo? 128×64 como o Path B? 256×64 como o Broadcast)? Não decidido.
19. **Custo real do Path A:** nenhuma inferência nova, mas o desenho (amostragem + renderização + feather) tem um custo por quadro que **não foi medido**. Cabe nos <33 ms com a detecção MediaPipe (9,21–11,10 ms) + warp (4,727 ms, se se mantiver) + transplante? Só a medição nos 7 vídeos diz.
20. **Decisões pendentes herdadas (não são do desenho, mas bloqueiam-no):** (1) manter o CPU como motor por defeito e a RX 580 como acelerador opcional a medir — sim ou não? (2) aceitar a zona cinzenta dos datasets e treinar só no Columbia Gaze, ou exigir dados próprios 100% limpos antes de treinar? (3) aceitar nuvem gratuita (criar conta Kaggle + verificação por telefone) ou manter tudo local em CPU? (4) âmbito do Path B: UNet supervisionada simples (recomendado) vs GAN completo? (5) publicação futura: modelo treinado nestes datasets não pode ser distribuído — treinar desde já só com dados próprios, ou aceitar ficar preso ao uso privado? (ALTERNATIVAS §9). (6) Decisão do Tonny sobre OTA (D-L2-1, A8) continua pendente — nada disto depende dela.

---

## §5. Correcções ao enunciado da tarefa (o que o enunciado pedia e as fontes não confirmam)

1. **expandEyes (+0,25x/+0,40y) — NÃO ENCONTRADO.** O enunciado pedia os factores de expansão "+0,25x/+0,40y". Em A1–A5 e no índice não existe nenhum factor de escala do `expandEyes`. O que existe: `expandEyes` é um **booleano** que fica `true` quando a íris está no terço de baixo da tela E o contato está ligado (A2 §A45). O `0,25` que existe nas fontes é o factor do `xAxisOffset` (ângulo de rolagem × 0,25 — A2 §A34/A42), que é outra coisa. Os factores +0,25x/+0,40y **não devem ser usados no desenho** até serem encontrados numa fonte (ou medidos). Motivo provável: confusão entre o 0,25 do `xAxisOffset` e uma escala de expansão que nunca foi mapeada.
2. **Centros dos olhos — duas versões em conflito.** R54 OL-4 (item 1723): média de 36–41 / 42–47. CHECKLIST R41-O7 (item 698): média de (37, 38, 40, 41) / (43, 44, 46, 47), sem cantos. Ambas citadas em §a.1; usar a de 4 pontos como hipótese de trabalho.
3. **"Landmarks da íris" do AICONTACT — 5 por olho.** A contagem "5 landmarks por olho (centro + 4 do contorno)" vem do modelo MediaPipe Iris público, via REDESENHO_CPU_PESQUISA.md §5/§7 — **não** das rondas A1–A5 (onde o "5" é o nº de referências de posição/escala de `Iris.Setup`). Citada como tal em §b.2.
4. **Limiares 20°/30° e de cabeça — docs NIM, não binário.** O enunciado pedia "limiares de olhar 20°/30° e de cabeça" como geometria do Broadcast. Os valores existem (R33 §2.2, docs NIM 1.0.0), mas **não há constantes 20/30 no cliente** — vivem no modelo/SDK. Citados como tal em §a.4.
5. **Regra do halo linear — escolha nossa, não medição NVIDIA.** O enunciado pedia a regra "halo(s) = w × (0,25 + 0,25 × (s−2))" — a fórmula está correcta como regra CPU (R54 item 1723), mas a progressão linear é escolha nossa; o mapeamento exacto da NVIDIA não é publicado. Assinalado em §a.2.

---

## Formato final

### Feito
- Pasta criada: `~/workspace/prototipo-teste/teste-03/redesenho-fase1/`; ficheiro escrito: `ENTRADAS_DESENHO.md` (este ficheiro).
- Lidos na íntegra: `REDESENHO_CPU_PESQUISA.md`, `REDESENHO_CPU_VERIFICACAO.md`, `ALTERNATIVAS_REDESENHO_RX580_CPU.md` (teste-03).
- Lidos e extraídos: `INSPECAO_AICONTACT_RODADA_A1.md`–`A5.md` + `INDICE_ITENS_AICONTACT.md` (parâmetros dos olhos: §§b.1–b.8).
- Lidos e extraídos: `INSPECAO_BROADCAST_RODADA54.md` §6 OL-4 (item 1723) e OL-3 (item 1722), `RODADA53.md` OL-3, `RODADA45.md` itens 1028/1040, `OLHOS_GAZEWARP_RODADA33.md` §2.2, `CHECKLIST_NOSSO.md` (R41-O5–O8, R53-OL-CL-4).
- Nada editado em `inspecao-broadcast/`, no índice/checklist do Broadcast, nem em `~/workspace/icontact/`. Nada compilado, nenhum código escrito.

### Não encontrado e motivo
- **Factores de expansão do `expandEyes` (+0,25x/+0,40y):** não existem em A1–A5 nem no índice; o `expandEyes` mapeado é só um booleano + condição de disparo (ver §5.1). Motivo: o 0,25 das fontes é o factor do `xAxisOffset`, não da expansão.
- **Curva do feather espacial do patch:** nenhuma fonte lida a dá (só a largura do halo). Motivo: vive dentro do modelo NvAR fechado (R54 item 1722).
- **O que o `EnableLookAway` faz lá dentro:** DESCONHECIDO (desconhecido nº 6 do Broadcast); só se sabe que é parâmetro de setup, enviado uma vez. Motivo: vive dentro do modelo/SDK fechado (ou do `.trtpkg` OTA — A8, decisão do Tonny pendente).
- **Sítio de chamada virtual do setter `0x13cd00`:** DESCONHECIDO (item 1721, 0%). Motivo: alcançado por caminho invisível à procura por padrões (lista de efeitos / `std::function` / helper de template); Ghidra bloqueado por RAM, trace em runtime bloqueado por A16.
- **Mapeamento exacto sensibilidade → halo da NVIDIA:** não publicado; a progressão linear é escolha nossa (item 1723, 85%). Motivo: vive dentro do modelo fechado.
- **Limiares 20°/30° no binário do cliente:** não existem como constantes; só nos docs NIM. Motivo: vivem no modelo/SDK.
- **Número interno de confiança de landmark da NVIDIA (oclusão/óculos):** DESCONHECIDO. Motivo: vive dentro do modelo.
- **Licença dos pesos do GazeFlow / ST-ED / GazeAnimationV2 (pesos):** por declarar / não encontrados no README. Motivo: os READMEs não os declaram.
- **Custo real da UNet 128×64 no Xeon e do Path A por quadro:** não medidos. Motivo: só pesquisa até aqui; medição exige a fase de protótipo (ordem do Silvio: só depois de a orientação fechar — fechou em 2026-12-07 ~21:33 — e o desenho estar consolidado, que é esta frente).

### Problemas
1. **Divergência nos centros dos olhos** (R54: média de 6 pontos; CHECKLIST R41-O7: média de 4, sem cantos) — por resolver no desenho (ver §a.1).
2. **Correcção ao enunciado** (§5.1): os factores +0,25x/+0,40y do `expandEyes` não existem nas fontes — se entrarem no desenho sem fonte, é invenção.
3. **Zona cinzenta jurídica em todos os datasets de olhar** (textos dizem "research", não "personal use") — decisão pendente (§d.4, item 20).
4. **Evidência contraditória para modelos pequenos em GPU** (DirectML RX 6600 5,82×–59,93× mais lento que CPU num LSTM pequeno) — nenhum número público cobre o caso exacto (patch pequeno, RX 580, <33 ms/frame); só a medição no PC do Tony resolve.
5. **DirectML em sustained engineering** (Microsoft empurra projectos novos para WinML); FP16 não ajuda na Polaris (1:1 com FP32).
6. **ETH-XGaze bloqueado sem e-mail institucional; GazeCapture/ETH-XGaze não cabem no disco gratuito** (Kaggle 20 GB).
7. **interpGaze degradado** (repo oficial não localizado; alegação <50%); **ST-ED: repo real é `zhengyuf/STED-gaze`, não `zhengyuf/ST-ED` (404)**; **tempo de treino ST-ED "1–2 dias" NÃO confirmado** no paper/suplemento.
8. **Nenhuma alternativa entrega, hoje, qualidade igual à do Broadcast com prova** (§c.9) — o desenho do Path A é o primeiro passo para a construir, não a prova de que chega lá.

### Fontes (ficheiros lidos)
- `~/workspace/prototipo-teste/teste-03/REDESENHO_CPU_PESQUISA.md` (22.123 B, 2026-12-07)
- `~/workspace/prototipo-teste/teste-03/REDESENHO_CPU_VERIFICACAO.md` (2026-12-07)
- `~/workspace/prototipo-teste/teste-03/ALTERNATIVAS_REDESENHO_RX580_CPU.md` (2026-12-07 noite)
- `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` (189 linhas) / `A2.md` (567) / `A3.md` (421) / `A4.md` (528) / `A5.md` (400) / `INDICE_ITENS_AICONTACT.md` (277)
- `~/workspace/repos/Nvidia_Broadcast_XingLing/inspecao-broadcast/INSPECAO_BROADCAST_RODADA54.md` (§6 OL-1–OL-4, itens 1709/1721/1722/1723), `INSPECAO_BROADCAST_RODADA53.md` (OL-3), `INSPECAO_BROADCAST_RODADA45.md` (itens 1028/1040), `OLHOS_GAZEWARP_RODADA33.md` (§2.2)
- `~/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/CHECKLIST_NOSSO.md` (R41-O5–O8, R53-OL-CL-4)
