# AUDITORIA DOS PARÂMETROS DELE — verificados um por um

Data: 2026-12-05. Ordem do Silvio (~04:39): olhar os parâmetros que
ele usou, verificar cada um, investigar.

Método: todos os parâmetros mapeados nas rodadas A1–A5 (relatórios
`~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` … `A5.md` e
índice §2) foram conferidos contra a evidência (IL
`rodadaA2/Assembly-CSharp.il`, cena `level0` via
`rodadaA2/CENA_LEVEL0_NOTAS.md`, relatórios A1–A5) e contra o que o
NOSSO usa hoje (leitura de `programa/contato_visual.py` v0.9 e
`programa/janela_controle.py` — só leitura, nada editado; a v0.9
está em andamento).

Verificações próprias nesta auditoria (além das rodadas): `ldc.r4
300.` no IL (linha 44834, `countdownTime`); `57.29578` 5× no IL
(fórmula do ângulo, A42); `dilationSpeed = 0,01` e `fadeSpeed =
0,2` em `CENA_LEVEL0_NOTAS.md` (MB 2027); listas `PALPEBRAS`
idênticas às listas A47; `face_landmarker.task` 3.758.596 B e
`warp.onnx` 2.531.703 B medidos no disco.

## Resumo da contagem

| Estado | Quantidade |
|---|---|
| IGUAL | 46 |
| DIFERENTE | 12 |
| FALTA | 2 |
| DESCONHECIDO (sem evidência suficiente) | 1 |
| NÃO APLICÁVEL | 11 |
| **Total de parâmetros verificados** | **72** |

Mais 2 linhas IGUAL trazem um DIFERENTE secundário (fórmula da
luz e filtro "Alta") e 2 trazem um DESCONHECIDO secundário (fator
do `expandEyes` e RGB exatos das lentes) — todos cobertos abaixo
e nos [N] v1.0.

Os 12 DIFERENTE + 2 FALTA (mais os 2 DIFERENTE secundários)
entraram na `LISTA_PRIORIDADES.md` como itens [N] v1.0 (próxima
versão após a v0.9), com a referência A. Os 3 DESCONHECIDO (1
primário + 2 secundários) já estavam registrados na lista
(escala do centro, RGB das lentes, fator do expandEyes) — aqui
está o que resolveria cada um.

## Tabela — uma linha por parâmetro

Legenda: **IGUAL** = mesmo valor e mesma função no nosso;
**DIFERENTE** = valor ou comportamento diferente;
**FALTA** = ele tem, o nosso não tem;
**DESCONHECIDO** = não dá para confirmar com o pacote;
**NÃO APLICÁVEL** = pagamento, campo morto ou resto de exemplo.

### Temporização e estados

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Contato ligado | 5–10 s, aleatório (`Random.Range(5, 11)`) | A39; IL `d__87` (EyeContactTiming) | `rng.randint(5, 10)` (`_sortear_tempo_contato`) | IGUAL |
| Pausa | 3–5 s, aleatório (`Random.Range(3, 6)`) | A39; IL `d__87` | `rng.randint(3, 5)` | IGUAL |
| Estados do contato | Semi=0, No=1, Full=2 (`EyeContactStates`) | A40; IL `CameraEyeContact` | `ESTADOS_CONTATO = ("Semi", "No", "Full")`; ciclo Semi → Full → No → Semi | IGUAL (a ordem do ciclo é nossa — não está na inspeção, só os 3 estados) |
| Contagem regressiva | 300 s (`countdownTime = 300.`), visor MM:SS, no zero `CameraEyeContact(1)` = NoEyeContact | A73; IL 44835 `ldc.r4 300.`; `CountdownCouroutine` | `contagem_segundos = 300.0`, visor MM:SS, corte no zero (uma vez; usuário pode ligar de novo) | IGUAL (detalhe: dele esconde o botão durante a contagem; nosso desabilita) |

### Pupila

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Escala da pupila | 0,5–1,2× (respira) | A37; IL `d__85` (PupilDilation) | 0,5–1,2× (`pupila_escala`, `pupila_min/max`) | IGUAL |
| Passo da dilatação | 0,01 a cada 0,1 s | A37; `WaitForSeconds(0.1)` | `+= 0.01` a cada 0,1 s | IGUAL |
| Limites aleatórios | min sorteado 0,5–1,0; max 1,0–1,2 | A37 | `uniform(0.5, 1.0)` / `uniform(1.0, 1.2)` | IGUAL |
| `dilationSpeed` | 0,01 (cena) | A48; MB 2027 (`CENA_LEVEL0_NOTAS.md`) | 0,01 | IGUAL |

### Cabeça, ângulo e olho

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Rolagem da cabeça | ±20° (volta a valer dentro de ±18°, histerese 2°) | A34/A42; `AICONTACTManager.Update()` | ±20° / ±18° (`rolagem_cabeca`, linhas 1185–1190) | IGUAL |
| Fórmula da rolagem | `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168 | A42; `57.29578` 5× no IL | `atan2(dx, dy)` em graus (mesma conta, y para baixo) | IGUAL (forma equivalente) |
| `straightFace` por olho | Ângulo < 10° → reto por olho e posição = íris real (`ScaleAndPosition`) | A41 | Não tem — o nosso não aplica a regra de 10° por olho | FALTA |
| Centro do rosto | Landmark 195 vs centro, `distanceBuffer = 15` (unidades do Unity) | A44; MB 2297 (valor lido: 15) | 60 px a 640 (`centro_limite_px`, equivalente calibrado) | DESCONHECIDO (a escala exata Unity → px não está no pacote; resolveria a escala mundo→tela da cena — câmera ortográfica / canvas — ou teste ao vivo) |
| Olho aberto | Fecha > 90°, reabre < 85° (`Quaternion.Angle − 80`; landmarks 190/133/159; histerese 5°) | A43 | Abertura por razão: abre ≥ 0,18, fecha ≤ 0,10 | DIFERENTE (métrica diferente; a equivalência entre 90°/85° e 0,18/0,10 não foi estabelecida) |
| `threshold` / `straightFaceBuffer` | 0,075 / 2,25 — campos mortos, nunca lidos | A48 | Não tem | NÃO APLICÁVEL (morto nele) |

### Posição da íris

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| `xAxisOffset` | Ângulo × 0,25 | A41/A42 | `dx = -rolagem * 0.25` | IGUAL (sinal conforme a convenção de coordenadas) |
| `yAxisOffset` | 8 (cima) / 9 (meio) / 11 (baixo) por terço da tela | A45; `Iris.Update()` | 8/9/11 por terço; `dy = -(terco - 9) * 0.25` | IGUAL (os valores; a escala 0,25 px/unidade é nossa) |
| Centragem dos offsets | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (centrados em 3) | A41 (`ScaleAndPosition`) | `(terco − 9)` no y; sem −3 no x | DIFERENTE (a estrutura do −3 não tem equivalente no nosso; as unidades diferem — Unity vs px — e a conversão exata não está no pacote) |
| `expandEyes` (olhar para baixo) | Íris no terço de baixo + contato → alarga o olho | A45 | Condição igual; fator 1,15 (calibração nossa) | IGUAL (condição); DESCONHECIDO (o fator exato dele — resolveria ler o fator no IL de `Iris.ScaleAndPosition`/`Update`) |

### Máscara e camadas do olho

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Máscara de 9 pontos | 9 landmarks por pálpebra (listas A47) | A47; MB 2027 | `PALPEBRAS` — listas idênticas, ponto por ponto | IGUAL |
| Camadas do olho | Esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 | A12 | Esclera, íris, pupila, glint (o nosso move os pixels reais) | FALTA (delineador `EyeLiner` e sombra não existem no nosso overlay) |
| Lentes 1–4 (cores) | Marrom/verde/azul/cinza (4 anéis, `LENS_NUMBER` 1–4) | A13/A67 | Real/marrom/verde/azul/cinza (tint preservando a luminância) | IGUAL (função); DESCONHECIDO (os RGB exatos dele — resolveria amostrar os sprites `lensSprite`/`scleraSprite` em `sharedassets0.assets`) |
| `LENS_NUMBER` padrão | 1 (marrom) | A68 (PlayerPrefs) | "real" (mantém a cor da pessoa) | DIFERENTE (padrão) |

### Fade

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| `fadeSpeed` / passo | 0,2 a cada 0,1 s — 5 passos, 0,5 s total | A60/A48; MB 2027; IL dos 4 `MoveNext` | 0,2 / 0,1 s (`_atualizar_fade`) | IGUAL |
| Sem clamp | Fade-in vai a 1,2; fade-out a −0,2 no último passo | A60 | Vai a 1,2 / −0,2 | IGUAL |
| `lastFadeType` padrão | 0 = Gradually | A48/A62 | `ultimo_fade = 0` (Gradually) | IGUAL |
| Fecha o olho / perde alinhamento | Fecha → some na hora (`Immediately`); perde alinhamento → some devagar (`Gradually`); voltar mantém o último tipo | A62 | Mesma máquina (`ultimo_fade`) | IGUAL |
| `increment[]` | 9 constantes `[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]`, nunca lido | A62 | Não tem | NÃO APLICÁVEL (morto nele) |

### Brilho e luz

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Sliders por camada | Manuais (íris/esclera/pupila) | A13/A38 (`BrightnessSlider`, PlayerPrefs) | 0,5–1,5 (`brilho_iris/pupila/esclera`) | IGUAL (a faixa) |
| Brilhos padrão | Íris 0,5 / esclera 1,0 / pupila 0,5 (PlayerPrefs) | A68 | 1,0 / 1,0 / 1,0 | DIFERENTE (íris e pupila: nosso 1,0 vs dele 0,5) |
| `autoBrightness` | Só aviso de pouca luz: média (r+g+b)/3 < 0,5, só nos 5 s iniciais; não ajusta brilho | A38; `CheckLightIntensity` / `CalculateLightIntensityCoroutine` | Só aviso, 5 s iniciais (`fator_auto = 1.0` sempre) | IGUAL (função); DIFERENTE (fórmula: nossa luminância ponderada 0.114B+0.587G+0.299R vs média simples dele) |
| Checagem de luz | 1× por segundo, enquanto `seconds < 5` | A38 | Decide 1× nos 5 s (`aviso_luz_baixa is None`) | DIFERENTE (frequência) |
| Indicadores após 5 s | `DisableLightIntensityIndicator()` + `DisableLowResolutionIndicator()` — os dois desligam | A38/A74 | Baixa resolução: desliga após 5 s (igual); pouca luz: fica exibido sem limite de tempo | DIFERENTE (a exibição do aviso de luz) |
| Indicador de baixa resolução | `ChooseFilterQuality` liga `lowResolution` com "Low", desliga com "Medium"/"High" | A74 | Igual (`aviso_baixa_resolucao`, filtro "baixa") | IGUAL |

### Filtros / resolução

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Filtros | Low 2 MP / Medium 3 MP / High 4 MP | A46 (cena, `filters`) | Baixa/média/alta (`RESOLUCOES`) | IGUAL (os nomes); DIFERENTE (nossa "Alta" = 2560×1440 = 3,69 MP, não 4 MP — o rótulo diz 4 MP) |
| Resoluções | Low 2 MP, Medium 3 MP, High 4 MP (valores de `megaPixels` na cena) | A46 | Baixa 1920×1080 (2,07 MP), média 2048×1536 (3,15 MP), alta 2560×1440 (3,69 MP); padrão 640×480 (nossa escolha para o Xeon) | DIFERENTE (ver linha acima; o padrão 640×480 é escolha nossa, não dele) |

### Gravação

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Tecla de gravação | R (com a tela principal ativa) | A61 | R (tecla + botão na janela) | IGUAL |
| O que grava | A tela do app 1920×990 @30, COM os olhos AR (não a webcam crua) | A61; log do dev (`VideoCaptureLib_Log.txt`) | A saída COM o efeito, na resolução de trabalho (640×480 padrão) @30 | DIFERENTE (resolução: 1920×990 dele vs resolução de trabalho nossa) |
| Codec | H.264 CRF 18, preset ultrafast, tune zerolatency | A61/A1 (comando FFmpeg exato no log) | FFmpeg libx264 CRF 18, ultrafast, zerolatency | IGUAL (`vflip` dele não se aplica — o OpenCV já está direito) |
| Áudio | `.wav` f32le 48 kHz estéreo — capta o que o `AudioListener` ouve = silêncio (zero `Microphone` no IL) | A61/A64 | Faixa silenciosa `anullsrc` 48 kHz estéreo (`pcm_f32le`) → aac no mux | IGUAL (efeito) |
| Nome do arquivo | `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios) | A61 | Mesmo padrão | IGUAL |
| Pasta | `%USERPROFILE%\Videos\AICONTACT\Recordings\` | A61 | `Videos/ContatoVisual/Gravacoes` | IGUAL (função; pasta nossa) |
| Mux final | `VideoMuxing` junta vídeo + áudio num mp4 final com nome novo; intermediários APAGADOS após o mux | A61/C-A10 (IL 53440, 56214, 58515) | Mux com nome novo; intermediários apagados | IGUAL |

### Modelos e grafos

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| `face_landmark` | 1.212.479 B (TFLite) | A32 (UnityFS) | Dentro de `face_landmarker.task` (3.758.596 B, bundle único) | DIFERENTE (embalagem: 3 arquivos separados vs 1 bundle; mesma família pública, tamanhos próximos — total dele 3.975.097 B) |
| `iris_landmark` | 2.539.984 B (TFLite) | A32 | Dentro do mesmo bundle | DIFERENTE (embalagem) |
| `face_detection_short_range` | 222.634 B (TFLite) | A32 | Dentro do mesmo bundle | DIFERENTE (embalagem) |
| Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa (`_preferableInferenceMode = 1`) | A34; MB 2443 | CPU | IGUAL |
| Landmarks | 468 (FaceMesh) + íris | A10 | Face Landmarker (468 + íris) | IGUAL |
| Timeout do grafo | 50.000 µs (`_timeoutMicrosec`) | A54 | Não exposto (API Landmarker) | NÃO APLICÁVEL |
| `GpuManager` | Espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows | A53 | Não existe (só CPU) | NÃO APLICÁVEL |
| `warp.onnx` | Não existe nele (técnica AR, não warp) | A12 | 2.531.703 B (nosso modo warp — técnica nossa, não dele) | NÃO APLICÁVEL (nosso, não dele) |

### Telas, câmera virtual e interface

| Parâmetro | Valor dele | Evidência | Valor nosso | Estado |
|---|---|---|---|---|
| Câmera virtual | Filtro DirectShow "UnityCam" (RGB 24/32/ARGB; registro via `Register.bat` ausente) | A23/A31/A49 | OBS Virtual Camera | IGUAL (função; tecnologia diferente) |
| Splash | 2,5 s (GO 372, `SplashScreen`) | A65/A72; `Invoke("DisplayNextScreen", 2.5)` | `SPLASH_SEGUNDOS = 2.5` | IGUAL |
| Portão do pagamento | `DisplayNextScreen` 2,5 s; só a tela 5 liga o núcleo | A65/A70 | Não tem portão (sem pagamento) | NÃO APLICÁVEL (pagamento — fora por decisão do Silvio) |
| Tela principal | GO 427 (`MainScreenScreen`) | A65/A70/A72 | Janela de controle + prévia | IGUAL (função) |
| Painel Settings / painel de brilho | `ToggleSettingsPanel` / `ToggleBrightnessAdjuster` | A72 | Janela por seções (contato, brilho, cor, temporização...) | IGUAL (função) |
| Tela dividida | `splitScreenToggle`, desligado por padrão (`isSplitScreen = 0`) | A67/A72; MB 2027 | Tecla D + checkbox, desligado por padrão | IGUAL |
| Contorno do rosto | `faceOutlines` (4 GOs) + `faceOutlineToggle`, ligado por padrão | A75; MB 2027 | Oval de 36 pontos, traço verde fino, ligado por padrão | IGUAL (função + padrão; a geometria exata dos 4 GOs dele não foi mapeada — só existência, interruptor e padrão) |
| Botão de estado | `cameraEyeContactButton` (Semi/No/Full) | A40/A72 | Botão único na janela (tecla E) | IGUAL (os estados; a ordem do ciclo é nossa) |
| Fonte arquivo de vídeo | `Mode()`/`SetMode()` (webcam ou vídeo pré-gravado) | A67 | `--video` ou botão na janela | IGUAL |
| Botões de câmera | `WebCamTexture.devices` | A67 | Câmera 0–3 na janela | IGUAL |
| Mensagem de centro | "Face Center" / `faceNotInCentered` | A44/A67 | "centralize o rosto" | IGUAL (função; o limite é o item DESCONHECIDO acima) |
| `currentEyeContactState` padrão | 0 = SemiEyeContact | A48 | Temporizar ligado = Semi | IGUAL |
| `isSplitScreen` padrão | 0 (desligado) | A48 | `tela_dividida = False` | IGUAL |
| `mediaPipeSolution` | GO 592 nasce inativo; só o `SpawnLens` liga | A65 | Detector carrega na abertura (sem portão) | IGUAL (função; sem portão) |
| Atalhos | Esc fecha; x tela dividida; a brilho; s configurações | A44/A52 | Q sair; D tela dividida; B aviso de luz; E estado | DIFERENTE (atalhos; função equivalente) |
| `OnCameraChanged` | Para a solução, recria a fonte e dá `Play()` | A56 | Troca de fonte/câmera sem reiniciar o programa | IGUAL (função) |
| Debug `ModalButton` / Graph Config | 5 botões, painel de exemplo do MediaPipe (vivo no app) | A58 | Não tem | NÃO APLICÁVEL (resto de exemplo — NÃO FAZER, A58/A63) |
| Botão "AICONTACT" (abre o site) | Abre `facestream.ai/aicontact` | A72 | Não tem site para abrir | NÃO APLICÁVEL |
| Logout / login | Conta de usuário | A72 | Não tem conta | NÃO APLICÁVEL (conta — fora) |
| Trial / PayPal / IAP / Termos | Trial local 13 dias; PayPal `api.paypal.com`; IAP ramo morto; Termos | A18/A33/A36/A59 | Não tem (totalmente gratuito) | NÃO APLICÁVEL (pagamento — fora por decisão do Silvio) |
| `appVersion` | 0 = PayPal (cena) | A48 | Não tem | NÃO APLICÁVEL |
| `PreferenceManager` (8 chaves) | `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`, `LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` | A68 | `config.json` (nossas chaves) | IGUAL (função; chaves nossas — as 4 de licença não se aplicam) |

## Observações achadas no caminho (não são parâmetros)

1. **Comentários desatualizados no nosso código:** o `PADRAO` diz
   `"brilho_auto": True, # ajusta a base dos sliders a luz
   ambiente` e o cabeçalho da v0.5 diz o mesmo — mas desde a v0.6
   o `brilho_auto` NÃO ajusta brilho (é só o aviso; `fator_auto =
   1.0` sempre). O comportamento está certo; só o comentário
   está velho. Corrigir o comentário quando alguém mexer no
   arquivo (não é item de versão).
2. **A contagem começa no primeiro rosto** (`tempo_total`), não
   na abertura do programa — o dele começa no `Setup` e no fim
   do `SpawnLens` (quando as camadas nascem, ou seja, com o
   primeiro rosto). Equivalente na prática.
3. **O `desloc` do nosso overlay** já inclui a correção para a
   câmera (`desloc = (alvo - centro_iris) * forca`, limitado a
   0,35 × largura do olho); o deslocamento dele (0,25/terços) é
   só a compensação fina por cima. Os dois somam — é por isso
   que os valores medidos na v0.6 (1,36–2,68 px) são maiores
   que 0,25 px.

## O que entrou na lista de prioridades ([N] v1.0)

Ver `LISTA_PRIORIDADES.md` (seção "Auditoria de parâmetros"):
brilhos padrão, lente padrão, métrica do olho aberto, regra de
10° por olho, centragem dos offsets em 3, delineador e sombra,
fórmula/frequência/exibição da luz, filtro "Alta" de 4 MP,
gravação em 1920×990, atalhos, embalagem dos modelos.
