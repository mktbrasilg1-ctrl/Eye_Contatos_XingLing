# Notas — leitura byte a byte do level0 (Rodada A2)

## Método

O UnityPy 1.25.4 **não consegue** fazer `read()` / `read_typetree()`
dos `MonoBehaviour` do `level0` (erro: "Expected to read N bytes,
but only read 32 bytes"). Os dados brutos estão no arquivo — o
problema é o leitor do UnityPy, não o arquivo.

Método usado (Python + UnityPy só para a tabela de objetos):

1. `env = UnityPy.load(level0)` → `f.objects[pathID]` dá
   `byte_start` e `byte_size` de cada objeto.
2. Ler os bytes brutos de `level0` nesse intervalo e parsear à mão
   na ordem de declaração dos campos (IL do `Assembly-CSharp.dll`):
   - `PPtr` = fileID int32 + pathID int64 (12 B).
   - `string` = int32 comprimento + bytes (alinhado a 4).
   - Listas/arrays = int32 contagem + elementos.
   - `bool` = 1 byte; `int32`/`float32` = 4 B; alinhamento a 4
     antes de campos de 4 B.
   - Cabeçalho do MonoBehaviour: `m_GameObject` (PPtr) +
     `m_Enabled` (4 B) + `m_Script` (PPtr) + `m_Name` (string).
3. Campos `private` sem `[SerializeField]` NÃO são serializados
   (ex.: `toggle`, `countdownTime`, `displayGlint` no
   `MainScreenHandler`; `value/minValue/maxValue/currentValue`,
   `openEyesLastState`, `straightFaceLastState`, `layerGenerated`,
   `increment` no `AICONTACTManager`). Atenção: o
   `[SerializeField]` pode vir DEPOIS de um `[Header]` multi-linha
   no IL (`faceOutlineToggle` tem os dois) — conferir sempre o
   bloco inteiro do campo.
4. Classes `[Serializable]` (ex.: `BrightnessSlider`, `Filter`,
   `AnnotationPoint`) são serializadas INLINE (não são PPtr).

## Valores lidos

### Bootstrap — MB 2443, GO 592 'Solution', 48 B

Campos em ordem: `_defaultImageSource`, `_preferableInferenceMode`,
`_assetLoaderType`, `_enableGlog` → **0, 1, 1, 1**.
Ou seja: fonte = WebCamSource (0), inferência = **CPU (1)**,
loader = AssetBundle (1), Glog ligado.

### IrisTrackingSolution (GraphRunner) — MB 2472, GO 592, 76 B

`_cpuConfig = (file 2, 136)`, `_gpuConfig = (file 2, 137)`,
`_openGlEsConfig = (file 2, 135)`, `_timeoutMicrosec = 50000`.
No `sharedassets0.assets`: 135 = `iris_tracking_opengles`,
136 = `iris_tracking_cpu`, 137 = `iris_tracking_gpu`
(conferido via UnityPy `read_typetree()`).

### MainScreenHandler — MB 2297, 656 B

- `faceInCenter = [(0,238), (0,447)]`,
  `faceNotInCentered = [(0,488), (0,120)]`
- **`distanceBuffer = 15`**
- `irisColor = scleraColor = pupilColor = (0,0,0,0)` (padrão)
- `autoBrightness = 0` (falso na cena)
- `faceCenterMessage = (0,237)` (GO 'Face Center Message')
- `sliderSprites` = 4 sprites (file 2: 241, 423, 485, 174);
  `irisButtonRings` = 4 GOs (501, 453, 330, 470)
- Atenção: `BrightnessSlider` é classe serializável INLINE com
  5 PPtrs (`slider, text, sliderBackground, lockedSlider,
  sliderHandle`) — não confundir com PPtr único.

### AICONTACTManager — MB 2027, GO 174 'AICONTACT Manager', 2112 B

- `appVersion = 0` (PayPal), `camera = (0,327)`,
  `_canvas = (0,1153)`, `_image = (0,2137)`
- `faceOutlineToggle = (0,2232)`,
  `faceOutlines = [(0,2095), (0,2316), (0,2357), (0,1977)]`,
  `splitScreenToggle = (0,2372)`, `isSplitScreen = 0`
- `mediaPipeSolution = (0,592)`,
  `faceLandmarkListAnnotation = (0,2444)`,
  `leftIrisLandmarkListAnnotation = (0,2454)`,
  `rightIrisLandmarkListAnnotation = (0,2476)`
- `currentFilter = ""`,
  `filters = [Low 2 MP, Medium 3 MP, High 4 MP]` (mesmos sprites
  `(2,190)` / `(2,193)`)
- `irisPrefab = (2,928)`, `scleraPrefab = (2,889)`,
  `glintPrefab = (2,1167)`; `left/rightEyeIris/Sclera/Glint`
  nulos na cena (nascem em runtime)
- **`dilationSpeed = 0,01`**, `eyesOpen = 0`, `straightFace = 0`,
  `angle = 0,0`, `faceDirection = ""`
- `lastFadeType = 0` (Gradually), **`fadeSpeed = 0,2`**,
  `currentEyeContactState = 0` (SemiEyeContact),
  **`straightFaceBuffer = 2,25`** (Range 0–3)
- `layerPrefab = (2,1115)`, `eyeLinerPrefab = (2,1125)`
- Listas de anotação (9 índices cada):
  - `leftEyeUpper`: 133, 173, 157, 158, 159, 160, 161, 246, 33
  - `leftEyeLower`: 133, 155, 154, 153, 145, 144, 163, 7, 33
  - `rightEyeUpper`: 263, 466, 388, 387, 386, 385, 384, 398, 362
  - `rightEyeLower`: 263, 249, 390, 373, 374, 380, 381, 382, 362
- **`threshold = 0,075`**,
  `lookingDownwardTracking = [(0,603), (0,604), (0,605), (0,602)]`,
  `expandEyes = 0`
- Fim do parse no offset 2109 de 2112 (3 B de alinhamento final).

## GameObjects úteis (level0)

- 592 `'Solution'` — comps: 2470, 2472, 2475, 2443, 2448, 2459,
  2442, 1736
- 174 `'AICONTACT Manager'` — comps: 610, 2027, 2028
- 583 `'Graph Config Button'` — comps: 1720, 1137, 2467, 2466, 2493
- 572 `'FaceLandmarkList Annotation'`, 575 `'Left IrisLandmarkList
  Annotation'`, 579 `'FaceRect Annotation'`, 587 `'FaceDetections
  Annotation'`, 589 `'Right IrisLandmarkList Annotation'`,
  590 `'FaceLandmarksWithIris Annotation'`
