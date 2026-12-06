# AUDITORIA DE PARIDADE v2 — nosso Contato Visual v1.2 × AICONTACT

Data: 2026-12-05. Ordem do Silvio (~14:51, rodada de qualidade v1.3):
auditar cada tela, função e parâmetro do AICONTACT contra o nosso v1.2.

Método: os 75 itens A1–A75 (`~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md`
… `A5.md` + `INDICE_ITENS_AICONTACT.md`), os 72 parâmetros da auditoria v1
(`PARAMETROS_VERIFICADOS.md`, v0.9) e os 5 pontos do §5 do
`RELATORIO_TESTE09.md` foram conferidos contra o nosso código **lido de
verdade** — `programa/contato_visual.py` (VERSAO = "1.2", linha 191, 3081
linhas) e `programa/janela_controle.py` (924 linhas). Nada foi editado no
programa (a correção é outra frente); nada de pagamento foi tocado; o
AICONTACT não foi testado ao vivo (A16); nada foi copiado dele (código,
imagens, textos ou assets) — as amostragens da §5 foram feitas em memória,
só números, sem salvar nenhuma imagem.

Legenda: **IGUAL** = mesmo valor/função; **DIFERENTE** = valor ou
comportamento diferente (com o motivo); **FALTA** = ele tem, o nosso não
tem; **PIOR** = o nosso tem a função, mas measuravelmente pior;
**DESCONHECIDO** = não dá para confirmar com o pacote; **N/A** = pagamento,
campo morto, resto de exemplo ou fato de inspeção sem contraparte no nosso.

## §0 Resumo — as três contagens

### 0.1 Os 72 parâmetros (mesmo universo da auditoria v1, agora contra a v1.2)

| Estado | v1 (v0.9) | v2 (v1.2) | O que mudou |
|---|---:|---:|---|
| IGUAL | 46 | **52** | +2 FALTA resolvidas (straightFace, delineador/sombra) + 5 DIFERENTE resolvidas na v1.0 (brilhos padrão, lente padrão, checagem da luz, indicadores da luz, atalhos) − 1 IGUAL que virou DIFERENTE (RGB das lentes, desconhecido resolvido) |
| DIFERENTE | 12 | **8** | 5 resolvidas; 1 nova (RGB das lentes); restam: olho aberto, centragem −3, RGB das lentes, resoluções, gravação padrão, embalagem dos modelos (×3) |
| FALTA | 2 | **0** | straightFace por olho e delineador/sombra — implementadas e medidas na v1.0 |
| DESCONHECIDO | 1 (+2 secundários) | **1** | Centro do rosto (escala Unity→px do `distanceBuffer = 15`) segue aberto; os 2 secundários FECHARAM nesta auditoria (RGB das lentes e fator do expandEyes — ver §5) |
| NÃO APLICÁVEL | 11 | 11 | Pagamento, campos mortos, restos de exemplo |
| **Total** | **72** | **72** | |

### 0.2 Os 75 itens A1–A75, um por um

| Estado | Quantidade |
|---|---:|
| IGUAL | **33** |
| DIFERENTE | **3** (A32 embalagem dos modelos, A43 métrica do olho aberto, A44 limite do centro) |
| FALTA | **0** |
| PIOR | **1** (A23 câmera virtual — funciona, mas depende do OBS instalado) |
| N/A (pagamento / morto / exemplo / fato de inspeção) | **38** |
| **Total** | **75** |

### 0.3 Paridade A72 — 6 telas + 27 recursos (33 linhas)

| Estado | A5 (v0.7) | v0.9 | v2 (v1.2) |
|---|---:|---:|---:|
| IGUAL (tem, funciona) | 15 | 26 | **24** |
| DIFERENTE | — | — | **1** (lentes: função igual, RGB exatos diferentes) |
| PIOR | — | — | **1** (câmera virtual depende do OBS) |
| FORA / N/A / NÃO FAZER | 7 | 7 | **7** (4 telas de pagamento + logout/login + botão do site + debug) |
| Em andamento / faltando | 11 | 0 | **0** |

Atenção à leitura: na v0.9 a contagem era "26 de 33 com a função presente"
(24 IGUAL + 2 contadas como presentes com ressalva). Na v2 a mesma
realidade está discriminada: 24 IGUAL + 1 DIFERENTE + 1 PIOR = 26 linhas
com a função presente, 7 fora. **Nada regrediu** — a v2 só separa o que
antes estava agregado.

## §1 Tabela dos 72 parâmetros — um por um, contra a v1.2

Evidência "nosso" = `programa/contato_visual.py` (CV) ou
`programa/janela_controle.py` (JC), salvo indicação.

### Temporização e estados — 4/4 IGUAL

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Contato ligado | 5–10 s, aleatório (`Random.Range(5, 11)`) | `rng.randint(5, 10)` — CV 1105, `_sortear_tempo_contato` | IGUAL |
| Pausa | 3–5 s, aleatório (`Random.Range(3, 6)`) | `rng.randint(3, 5)` — CV 1106 | IGUAL |
| Estados do contato | Semi=0, No=1, Full=2 | `ESTADOS_CONTATO = ("Semi", "No", "Full")`; ciclo Semi → Full → No → Semi; botão único na janela (tecla E) — CV 431–438, 3038–3050 | IGUAL (a ordem do ciclo é nossa — a inspeção mapeou os 3 estados, não a ordem do botão dele) |
| Contagem regressiva | 300 s, visor MM:SS, no zero `CameraEyeContact(1)` = NoEyeContact | `contagem_segundos = 300.0` — CV 320; `contagem_texto()` MM:SS — CV 1072–1077; corte no zero, uma vez — CV 1266–1276 | IGUAL (detalhe: dele esconde o botão durante a contagem; nosso desabilita) |

### Pupila — 4/4 IGUAL

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Escala da pupila | 0,5–1,2× (respira) | 0,5–1,2× (`pupila_min/max`, `pupila_escala`) — CV 1286–1294 | IGUAL |
| Passo da dilatação | 0,01 a cada 0,1 s | `+= 0,01` a cada 0,1 s | IGUAL |
| Limites aleatórios | min 0,5–1,0; max 1,0–1,2 | `uniform(0.5, 1.0)` — CV 1289; `uniform(1.0, 1.2)` — CV 1294 | IGUAL |
| `dilationSpeed` | 0,01 (cena) | 0,01 | IGUAL |

### Cabeça, ângulo e olho — 3 IGUAL, 1 DIFERENTE, 1 DESCONHECIDO

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Rolagem da cabeça | ±20° (volta ±18°, histerese 2°) | ±20° / ±18° — CV 1316–1321 | IGUAL |
| Fórmula da rolagem | `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168 | `atan2(dx, dy)` em graus (mesma conta, y para baixo) — CV 644–660, `rolagem_cabeca` | IGUAL (forma equivalente) |
| `straightFace` por olho | Ângulo < 10° → reto por olho e posição = íris real (`ScaleAndPosition`) | **IMPLEMENTADO na v1.0 e confirmado no código**: `regra_cabeca_reta: True` — CV 332–333; `if regra_cabeca_reta and abs(rolagem) < 10.0: dx, dy = 0, 0` — CV 1796–1800, com contador `vezes_cabeca_reta`. Medido na v1.0: v02 396×, v04 326×, v05 206×, v06 312× (em 600 chamadas) | **IGUAL** (era FALTA na v1) |
| Centro do rosto | Landmark 195 vs centro, `distanceBuffer = 15` (unidades Unity) | 60 px a 640 (`centro_limite_px`, calibrado) + aviso "centralize o rosto" — CV 303, 1519–1520 | DESCONHECIDO (a escala exata Unity → px não está no pacote; ver §5.3 — só fecha com teste ao vivo) |
| Olho aberto | Fecha > 90°, reabre < 85° (`Quaternion.Angle − 80`; landmarks 190/133/159; histerese 5°) | Abertura por razão: abre ≥ 0,18, fecha ≤ 0,10 — CV 674 (`abertura`), 1322–1329 | DIFERENTE (métrica diferente; investigado na v1.0, E-V10-1, e NÃO adotado: a métrica dele diz "fechado" em 8,7% (v04) / 11,6% (v03) dos quadros com o olho aberto, e "aberto" durante piscadas reais — adotar faria o overlay sumir 9–12% do tempo sem motivo. Decisão mantida) |
| `threshold` / `straightFaceBuffer` | 0,075 / 2,25 — campos mortos, nunca lidos | Não tem | N/A (morto nele) |

### Posição da íris — 3 IGUAL (1 com secundário DIFERENTE)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| `xAxisOffset` | Ângulo × 0,25 | `dx = -rolagem * fator` (fator 0,25) — CV 1808–1809 | IGUAL |
| `yAxisOffset` | 8 (cima) / 9 (meio) / 11 (baixo) por terço da tela | 8/9/11 por terço — CV 1808–1810 | IGUAL |
| Centragem dos offsets | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (centrados em 3) | `deslocamento_centrado = False` (cru) — CV 335–340, 1810–1813 | DIFERENTE (investigado na v1.0, E-V10-7, e NÃO adotado: centrado × cru sem diferença clara; fica o cru, como o caminho AO VIVO dele — o −3 só existe no caminho de vídeo dele. Decisão mantida) |
| `expandEyes` (olhar para baixo) | Íris no terço de baixo + contato → alarga o olho | Condição igual — CV 1757–1770; fator 1,15 (`expandir_fator`, CV 309–312) | IGUAL (condição); **o fator exato FECHOU nesta auditoria — ver §5.2: o dele NÃO é um multiplicador; é aditivo (+0,25 / +0,40 na escala da esclera, +2,0 no offset do delineador/máscara). O nosso ×1,15 é mecanismo diferente → secundário DIFERENTE** |

### Máscara e camadas do olho — 3 IGUAL, 1 DIFERENTE

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Máscara de 9 pontos | 9 landmarks por pálpebra (listas A47) | `PALPEBRAS` — listas idênticas, ponto por ponto — CV 482–493 | IGUAL |
| Camadas do olho | Esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 | Esclera, íris, pupila, glint + **delineador e sombra implementados na v1.0 e confirmados no código**: `delineador: True` / `sombra: True` — CV 341–344; desenho do delineador — CV 1948; sombra (faixa sob a pálpebra, alfa máx 0,25) — CV 1963–1973. Medido na v1.0: cada camada sozinha muda o olho (testes 35/35); custo junto com o resto +1–2 ms/quadro no overlay | **IGUAL** (era FALTA na v1; a íris superior/inferior dele é uma só camada desenhada no nosso — mesma função) |
| Lentes 1–4 (cores) | Marrom/verde/azul/cinza (4 anéis, `LENS_NUMBER` 1–4) | Real/marrom/verde/azul/cinza (tint preservando a luminância) — CV 395–404; ordem de troca real → marrom → verde → azul → cinza — CV 3012–3017 | **DIFERENTE (era IGUAL com RGB DESCONHECIDO na v1; o RGB FECHOU — ver §5.1: os RGB exatos dele são pastéis claros (anel marrom #B46323, verde #B0B88F, azul #B1C2D2, cinza #9CACAF); os nossos são tints escuros (marrom RGB 101,67,50; verde 60,110,70; azul 60,100,160; cinza 130,130,135). Função igual, valores diferentes — mecanismo diferente: ele desenha o sprite por cima da íris, nós multiplicamos o tint preservando a luminância)** |
| `LENS_NUMBER` padrão | 1 (marrom) | `"marrom"` — CV 300 | IGUAL (era DIFERENTE na v1; corrigido na v1.0) |

### Fade — 4/4 IGUAL

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| `fadeSpeed` / passo | 0,2 a cada 0,1 s — 5 passos, 0,5 s total | 0,2 / 0,1 s — CV 1184–1223 (`_atualizar_fade`) | IGUAL |
| Sem clamp | Fade-in vai a 1,2; fade-out a −0,2 no último passo | Vai a 1,2 / −0,2 (loops `while fade <= 1.0` / `>= 0.0` com passo 0,2) — CV 1203–1220 | IGUAL |
| `lastFadeType` padrão | 0 = Gradually | `ultimo_fade = [0, 0]` — CV 1035 | IGUAL |
| Fecha o olho / perde alinhamento | Fecha → some na hora (`Immediately`); perde alinhamento → some devagar (`Gradually`); voltar mantém o último tipo | Mesma máquina (`ultimo_fade`) — CV 1189–1216 | IGUAL |
| `increment[]` | 9 constantes, nunca lido | Não tem | N/A (morto nele) |

### Brilho e luz — 6/6 IGUAL

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Sliders por camada | Manuais (íris/esclera/pupila) | 0,5–1,5 (`brilho_iris/pupila/esclera`) — CV 279–281 | IGUAL (a faixa) |
| Brilhos padrão | Íris 0,5 / esclera 1,0 / pupila 0,5 (PlayerPrefs) | 0,5 / 1,0 / 0,5 — CV 279–281 | IGUAL (era DIFERENTE na v1; corrigido na v1.0; medido: corrigindo % idêntico à v0.9, overlay diff subiu) |
| `autoBrightness` | Só aviso de pouca luz: média (r+g+b)/3 < 0,5, só nos 5 s iniciais; não ajusta brilho | Só aviso, 5 s iniciais (`fator_auto = 1.0` sempre) — CV 282; fórmula simples (r+g+b)/3 — CV 1331–1347 | IGUAL (era IGUAL-função + DIFERENTE-fórmula na v1; fórmula corrigida na v1.0, E-V10-3: difere ≤ 0,006 da ponderada) |
| Checagem de luz | 1× por segundo, enquanto `seconds < 5` | Reavalia 1×/s nos 5 s iniciais — CV 1343 (`tempo - _tempo_ultima_luz >= 1.0`) | IGUAL (era DIFERENTE na v1; corrigido na v1.0) |
| Indicadores após 5 s | `DisableLightIntensityIndicator()` + `DisableLowResolutionIndicator()` — os dois desligam | Os dois somem após 5 s — CV 1511–1515 (luz) e 1524 (baixa resolução) | IGUAL (era DIFERENTE na v1; corrigido na v1.0) |
| Indicador de baixa resolução | `ChooseFilterQuality` liga `lowResolution` com "Low", desliga com "Medium"/"High" | Igual (`aviso_baixa_resolucao`, filtro "baixa") — CV 1070, 1356–1358 | IGUAL |

### Filtros / resolução — 1 IGUAL, 1 DIFERENTE

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Filtros | Low 2 MP / Medium 3 MP / High 4 MP | Baixa/média/alta (`RESOLUCOES`) — CV 412; rótulo "Alta — 3,7 MP (2560x1440)" — JC 71–75 | IGUAL (os nomes; o rótulo foi corrigido na v1.0 — era DIFERENTE secundário na v1) |
| Resoluções | Low 2 MP, Medium 3 MP, High 4 MP (valores de `megaPixels` na cena) | Baixa 1920×1080 (2,07 MP), média 2048×1536 (3,15 MP), alta 2560×1440 (3,69 MP); padrão 640×480 | DIFERENTE (um 4 MP de verdade, 2560×1600, não é resolução padrão de webcam; e 1080p já passa de 33 ms em luz fraca — E-V10-4: v06 35,9 ms warp / 34,3 ms overlay. Decisão mantida; o padrão 640×480 é escolha nossa para o Xeon) |

### Gravação — 6 IGUAL, 1 DIFERENTE

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Tecla de gravação | R (com a tela principal ativa) | R (tecla + botão na janela) — CV 2955 | IGUAL |
| O que grava | A tela do app 1920×990 @30, COM os olhos AR (não a webcam crua) | A saída COM o efeito, na resolução de trabalho (640×480 padrão) @30; **opção 1920×990 existe** (`gravacao_1920`, padrão False — CV 355; `GravadorSessao(tamanho_saida=(1920, 990))` — CV 2204–2212, 2283–2286) | DIFERENTE (o padrão difere; a opção existe e foi medida na v1.0: ffmpeg_1920 120/120, 0 descartes, 4,12 ms/quadro. Fica False porque o loop com 1920 estourou o p90 na v1.1: 37,14 → 72,79 ms — o encoder compete com o detector pela CPU. Só vira padrão se o E7 medir p90 < 33 ms com ela ligada) |
| Codec | H.264 CRF 18, preset ultrafast, tune zerolatency | FFmpeg libx264 CRF 18, ultrafast, zerolatency | IGUAL |
| Áudio | `.wav` f32le 48 kHz estéreo — capta o que o `AudioListener` ouve = silêncio (zero `Microphone` no IL) | Faixa silenciosa `anullsrc` 48 kHz estéreo (`pcm_f32le`) → aac no mux | IGUAL (efeito) |
| Nome do arquivo | `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios) | Mesmo padrão | IGUAL |
| Pasta | `%USERPROFILE%\Videos\AICONTACT\Recordings\` | `Videos/ContatoVisual/Gravacoes` | IGUAL (função; pasta nossa) |
| Mux final | `VideoMuxing` junta vídeo + áudio num mp4 final com nome novo; intermediários APAGADOS após o mux | Mux com nome novo; intermediários apagados | IGUAL |

### Modelos e grafos — 2 IGUAL, 3 DIFERENTE, 3 N/A

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| `face_landmark` | 1.212.479 B (TFLite) | Dentro de `face_landmarker.task` (3.758.596 B, bundle único) | DIFERENTE (embalagem; investigado na v1.0 e NÃO adotado: a task já contém o detector de curto alcance dele, 229.746 B vs 222.634 B dele, e um só modelo de landmarks mesh+íris; separar só reembalaria os mesmos bytes. Decisão mantida) |
| `iris_landmark` | 2.539.984 B (TFLite) | Dentro do mesmo bundle | DIFERENTE (embalagem; ver acima) |
| `face_detection_short_range` | 222.634 B (TFLite) | Dentro do mesmo bundle | DIFERENTE (embalagem; ver acima) |
| Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa (`_preferableInferenceMode = 1`) | CPU | IGUAL |
| Landmarks | 468 (FaceMesh) + íris | Face Landmarker (468 + íris) | IGUAL |
| Timeout do grafo | 50.000 µs (`_timeoutMicrosec`) | Não exposto (API Landmarker) | N/A |
| `GpuManager` | Espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows | Não existe (só CPU) | N/A |
| `warp.onnx` | Não existe nele (técnica AR, não warp) | 2.531.703 B (nosso modo warp — técnica nossa, não dele) | N/A (nosso, não dele) |

### Telas, câmera virtual e interface — 16 IGUAL, 6 N/A

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado |
|---|---|---|---|
| Câmera virtual | Filtro DirectShow "UnityCam" (RGB 24/32/ARGB; registro via `Register.bat` ausente) | OBS Virtual Camera (pyvirtualcam; backend próprio UnityCapture pronto em `teste-02/camera-virtual/`, nada compilado — só pós-E7) | IGUAL (função; tecnologia diferente) — mas ver §4.5: na prática é PIOR (depende do OBS instalado; a dele é embutida) |
| Splash | 2,5 s (GO 372, `SplashScreen`) | `SPLASH_SEGUNDOS = 2.5` — CV 453; `desenhar_splash` — CV 456 | IGUAL |
| Portão do pagamento | `DisplayNextScreen` 2,5 s; só a tela 5 liga o núcleo | Não tem portão (sem pagamento) | N/A (pagamento — fora por decisão do Silvio) |
| Tela principal | GO 427 (`MainScreenScreen`) | Janela única de controle + prévia embutida (`janela_controle.py`, v1.1) | IGUAL (função) |
| Painel Settings / painel de brilho | `ToggleSettingsPanel` / `ToggleBrightnessAdjuster` | Janela por seções (Fonte → Cor → Brilho → Resolução → Tela dividida → Contorno → Contato → Temporização → Calibração → Proteções → Câmera → Câmera virtual → Centro → Prévia → Estado) — JC 462 e seções | IGUAL (função) |
| Tela dividida | `splitScreenToggle`, desligado por padrão (`isSplitScreen = 0`) | Tecla D/X + checkbox, desligado por padrão — CV 302, 3020–3025 | IGUAL |
| Contorno do rosto | `faceOutlines` (4 GOs) + `faceOutlineToggle`, ligado por padrão | Oval de 36 pontos, traço verde fino, ligado por padrão — CV 317, 414 (`CONTORNO_ROSTO`), 1077–1091 | IGUAL (função + padrão; a geometria exata dos 4 GOs dele não foi mapeada — só existência, interruptor e padrão) |
| Botão de estado | `cameraEyeContactButton` (Semi/No/Full) | Botão único na janela (tecla E) — CV 3038–3050 | IGUAL (os estados; a ordem do ciclo é nossa) |
| Fonte arquivo de vídeo | `Mode()`/`SetMode()` (webcam ou vídeo pré-gravado) | `--video` (CV 2537) ou campo na janela (JC 485) | IGUAL |
| Botões de câmera | `WebCamTexture.devices` | Câmera 0–3 na janela (JC 133–136) / `--camera` | IGUAL |
| Mensagem de centro | "Face Center" / `faceNotInCentered` | "centralize o rosto" — CV 1519–1520 | IGUAL (função; o limite é o item DESCONHECIDO da §5.3) |
| `currentEyeContactState` padrão | 0 = SemiEyeContact | Temporizar ligado = Semi | IGUAL |
| `isSplitScreen` padrão | 0 (desligado) | `tela_dividida = False` — CV 302 | IGUAL |
| `mediaPipeSolution` | GO 592 nasce inativo; só o `SpawnLens` liga | Detector carrega na abertura (sem portão) | IGUAL (função; sem portão) |
| Atalhos | Esc fecha; x tela dividida; a brilho; s configurações | Esc fecha (JC 333–334, código 27); X tela dividida (D continua) — CV 3020; A brilho auto (B continua); S traz a janela para frente (JC `mostrar()`) — CV 3033–3037; Q sair continua; apagar calibração X → K | IGUAL (era DIFERENTE na v1; resolvido na v1.0) |
| `OnCameraChanged` | Para a solução, recria a fonte e dá `Play()` | Troca de fonte/câmera sem reiniciar o programa | IGUAL (função) |
| Debug `ModalButton` / Graph Config | 5 botões, painel de exemplo do MediaPipe (vivo no app) | Não tem | N/A (resto de exemplo — NÃO FAZER, A58/A63) |
| Botão "AICONTACT" (abre o site) | Abre `facestream.ai/aicontact` | Não tem site para abrir | N/A |
| Logout / login | Conta de usuário | Não tem conta | N/A (conta — fora) |
| Trial / PayPal / IAP / Termos | Trial local 13 dias; PayPal `api.paypal.com`; IAP ramo morto; Termos | Não tem (totalmente gratuito) | N/A (pagamento — fora por decisão do Silvio) |
| `appVersion` | 0 = PayPal (cena) | Não tem | N/A |
| `PreferenceManager` (8 chaves) | `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`, `LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` | `config.json` (nossas chaves — CV 508–521) | IGUAL (função; chaves nossas — as 4 de licença não se aplicam) |

## §2 Tabela A1–A75 — item a item, contra a v1.2

"FATO" na coluna de evidência = item de inspeção sem contraparte no
nosso (o estado é N/A e a nota diz por quê). Pagamento = fora por
decisão do Silvio (nunca entra no nosso).

| Item | O que ele tem / o que foi resolvido | Nosso v1.2 | Estado |
|---|---|---|---|
| A1 | Zip externo com um zip interno (121.807.754 B) | — | N/A (fato do pacote) |
| A2 | Pacote extraído: 197 arquivos, 270 MB, Unity 2022.3.62f1, Mono, v1.0.1, uma cena | Nosso é Python + OpenCV + MediaPipe (não Unity) | N/A (fato do pacote) |
| A3 | Arquivos principais e hashes (exe, DLLs, ffmpeg, mediapipe) | — | N/A (fato do pacote) |
| A4 | NÃO há instalador da câmera virtual no pacote (parcial) | Também não temos instalador embutido (OBS externo; pacote próprio só documentado) | N/A (fato; a consequência prática está no A23) |
| A5 | Log de desenvolvimento com o comando FFmpeg da gravação (1920×990 @30, H.264 CRF 18) | Mesmo comando (libx264 CRF 18, ultrafast, zerolatency) — §1 Gravação | IGUAL |
| A6 | NÃO há `third-party-notices.txt` no pacote Windows | Não se aplica (nossas licenças estão em `programa/INSTALACAO.md` e nos arquivos) | N/A (fato) |
| A7 | Firebase configurado no pacote (projeto `aicontact-a5219`) | Não tem (resto nele, sem DLLs nem chamadas — C-A2) | N/A (resto nele) |
| A8 | Unity IAP 4.11.0 + Unity Services Core 1.14.0 | Não tem | N/A (pagamento/morto) |
| A9 | Os modelos VÊM DENTRO do pacote (3,7 MB) | Modelos locais (`face_landmarker.task` + `warp.onnx`, documentados em `INSTALACAO.md`) | IGUAL (a embalagem difere — ver A32) |
| A10 | Pipeline FaceDetection + FaceMesh (468) + IrisTracking, um rosto por vez | Face Landmarker (468 + íris), um rosto por vez | IGUAL |
| A11 | A mesma família de modelos do nosso programa | Mesma família pública | IGUAL |
| A12 | Olhos DESENHADOS em camadas (esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4) | Overlay em camadas incl. delineador e sombra (v1.0) — §1 Máscara | IGUAL |
| A13 | Parâmetros dos olhos: cor da íris, brilho por camada, dilatação, temporização, `autoBrightness` | Todos presentes — §1 | IGUAL |
| A14 | Limites de movimento da cabeça ("ponto ideal" no FAQ) | ±20°/±18°, centro 15, olho 90°/85° (A34/A42) | IGUAL |
| A15 | O que a técnica AR Eyes NÃO faz | — (comparativo, não recurso) | N/A (fato) |
| A16 | NÃO há verificação de hardware/GPU — a trava RTX é bloqueio, não necessidade técnica (responde a P5) | Não há trava; CPU puro | IGUAL |
| A17 | Requisitos: Windows 64-bit, Win 11 recomendado, webcam 720p+ | Windows 10/11, webcam; o PC do Tony atende | IGUAL |
| A18 | Licença por assinatura PayPal, trial 13 dias $0, $6/mês, $60 vitalício | Não tem (gratuito) | N/A (pagamento — FORA) |
| A19 | Conta de usuário com servidor próprio | Não tem conta | N/A (pagamento/conta — FORA) |
| A20 | EULA: licença pessoal, não comercial | Licença dele, não nossa | N/A |
| A21 | Telemetria só do Unity Cloud; nenhum endpoint de envio de vídeo | Não tem telemetria | N/A (o nosso não coleta nada — melhor, sem dado a comparar) |
| A22 | Sem mecanismo de auto-atualização | Também não tem | IGUAL |
| A23 | Câmera virtual DirectShow "UnityCam" (RGB 24/32/ARGB) | OBS Virtual Camera via pyvirtualcam — funciona, mas exige o OBS instalado; a nossa própria (UnityCapture, MIT) está pesquisada (v1.0) e com pacote pronto (v1.1), sem compilar — só pós-E7 | PIOR (função igual, implantação pior: dependência externa) |
| A24 | Caminho do quadro: webcam → MediaPipe → render Unity com olhos AR → DirectShow → Zoom/Teams/Meet | webcam/vídeo → MediaPipe → correção → OBS Virtual Camera → apps | IGUAL |
| A25 | Gravação embutida com FFmpeg | Gravação embutida com FFmpeg | IGUAL |
| A26 | Tabela comparativa (Broadcast / AICONTACT / nosso v0.4) | — (comparativo, não recurso) | N/A (fato) |
| A27 | O que o AICONTACT responde que o Broadcast não respondia | — | N/A (fato) |
| A28 | O que do AICONTACT serve para o nosso | — | N/A (fato) |
| A29 | O que o AICONTACT NÃO resolve para nós | — | N/A (fato) |
| A30 | O Broadcast continua valendo | — | N/A (fato) |
| A31 | "FaceStream Virtual Camera" NÃO EXISTE no pacote; a câmera é "UnityCam" em tudo | Nosso nome é "Contato Visual Virtual Camera" (pacote próprio, pós-E7) | N/A (fato; nome dele é marketing) |
| A32 | Modelos: `face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B (total 3.975.097 B) | Um bundle `face_landmarker.task` 3.758.596 B | DIFERENTE (embalagem; mesma família, tamanhos próximos; separar reembalaria os mesmos bytes — decisão v1.0 mantida) |
| A33 | Backend `https://snapcamera-be.invo.zone/api/user/`; PayPal `api.paypal.com`; expiração local | Não tem (sem conta, sem servidor) | N/A (pagamento/conta — FORA) |
| A34 | Grafo de GPU nunca usado no Windows (CPU, `_preferableInferenceMode = 1`); rolagem ±20°/±18°; centro 15; olho 90°/85° | CPU; rolagem ±20°/±18°; centro calibrado 60 px; olho por razão 0,18/0,10 | IGUAL (o centro e o olho têm os DIFERENTE/DESCONHECIDO da §1) |
| A35 | `third-party-notices.txt`: entregável manual do publicador, Unity não gera no build | Não se aplica | N/A (fato) |
| A36 | Trial contado localmente (`TRIAL_STARTING_DATE`, 13 − dias) | Não tem trial | N/A (pagamento — FORA) |
| A37 | Dilatação da pupila: 0,5–1,2, passo 0,01/0,1 s, limites aleatórios | Igual — §1 Pupila | IGUAL |
| A38 | `autoBrightness` = aviso de pouca luz (média < 0,5, só 5 s); não ajusta brilho | Igual (fórmula, frequência e desligamento corrigidos na v1.0) — §1 Brilho | IGUAL |
| A39 | `EyeContactTiming`: contato 5–10 s / pausa 3–5 s, aleatório | Igual — CV 1105–1106 | IGUAL |
| A40 | `CameraEyeContact`: Semi = ciclo, No = segue a íris, Full = trava na câmera | Igual (botão único + tecla E) | IGUAL |
| A41 | Pipeline de render em camadas (`Iris.ScaleAndPosition`, offsets, `ToggleIris`/`FadeFilter`) | Igual, incl. `straightFace` < 10° (v1.0) e offsets 0,25 / 8-9-11 | IGUAL (detalhe: a centragem −3 é DIFERENTE por decisão — E-V10-7, ver §1) |
| A42 | Ângulo de rolagem: landmarks 4/168, `Atan2 × 57,29578 + 90`, ±20°/±18°, `xAxisOffset = ângulo × 0,25` | Igual (forma equivalente) — CV 644–660 | IGUAL |
| A43 | Olho aberto: `Quaternion.Angle − 80`; fecha > 90°, reabre < 85° (landmarks 190/133/159) | Razão 0,18/0,10 — CV 1322–1329 | DIFERENTE (decisão E-V10-1 mantida — a métrica dele erra 9–12% dos quadros abertos) |
| A44 | Centro do rosto: landmark 195 vs centro, `distanceBuffer = 15` | Limite 60 px a 640 + aviso "centralize o rosto" | DIFERENTE (o limite existe, mas a equivalência 15 unidades Unity ↔ px não está estabelecida — é o DESCONHECIDO da §5.3) |
| A45 | `yAxisOffset` 8/9/11 por terço; `expandEyes` ao olhar para baixo com contato | Igual (condição); fator: ver §5.2 | IGUAL (o fator é DIFERENTE como mecanismo — §5.2) |
| A46 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | Baixa/média/alta; rótulo "Alta — 3,7 MP" corrigido na v1.0 | IGUAL (o valor 4 MP é DIFERENTE por decisão — ver §1 Filtros) |
| A47 | Pontos de anotação: 9 por pálpebra por olho (índices FaceMesh) | `PALPEBRAS` idênticas — CV 482–493 | IGUAL |
| A48 | Valores de cena: `dilationSpeed` 0,01, `fadeSpeed` 0,2, `threshold` 0,075 (morto), `straightFaceBuffer` 2,25 (morto) | 0,01 / 0,2 presentes; mortos não existem | IGUAL |
| A49 | `Register.bat` ausente — registro da câmera morto neste zip | Nosso instalador próprio é só roteiro (pós-E7) | N/A (fato; consequência no A23) |
| A50 | Validação PayPal: código 14 caracteres, `api.paypal.com`, Basic auth com segredo embutido | Não tem | N/A (pagamento — FORA) |
| A51 | Expiração sempre local: 30 dias e `next_billing_time` | Não tem | N/A (pagamento — FORA) |
| A52 | Endpoints do `DatabaseManager` + JSON `Response`/`UserData` | Não tem | N/A (conta — FORA) |
| A53 | `GpuManager.Initialize`: espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows | Não existe (só CPU) | N/A (morto nele) |
| A54 | Grafos `iris_tracking_cpu/gpu/opengles` em `sharedassets0.assets`; timeout 50.000 µs | CPU; timeout não exposto na API Landmarker | IGUAL |
| A55 | `'Graph Config Button'` (GO 583) TEM handler → `ModalButton.OpenAndPause()` | Não tem (painel de debug) | N/A (NÃO FAZER — resto de exemplo) |
| A56 | `UnityWebcam.dll`/`VideoCaptureLib.dll`; `OnCameraChanged` reinicia o MediaPipe | Troca de fonte/câmera sem reiniciar | IGUAL (função) |
| A57 | `clientId`/`clientSecretKey` serializados na cena (GO 508), nunca lidos/registrados | Não tem | N/A (pagamento — FORA; valores nunca lidos, nem aqui) |
| A58 | 5 botões `ModalButton` (painel de debug da cena de exemplo do MediaPipe) | Não tem | N/A (NÃO FAZER) |
| A59 | IAP no Windows é ramo morto (`appVersion` só na cena: 0 = PayPal) | Não tem | N/A (pagamento — FORA) |
| A60 | `FadeFilter` em 4 classes: rampa linear, passo 0,2/0,1 s, 0,5 s, sem clamp (1,2 / −0,2) | Igual — CV 1184–1223 | IGUAL |
| A61 | Gravação: tecla R; tela do app 1920×990 @30 COM os olhos AR; mp4 (CRF 18) + wav; `%USERPROFILE%\Videos\AICONTACT\Recordings\`; nome data-hora + 5 aleatórios; mux final, intermediários apagados | Igual (função, codec, áudio silencioso, nome, pasta equivalente, mux); resolução padrão difere (opção 1920×990 existe) | IGUAL (a resolução padrão é DIFERENTE — ver §1 Gravação) |
| A62 | `increment[]` morto + `lastFadeType`: fechar some na hora, perder alinhamento some devagar, voltar mantém o último tipo | `ultimo_fade` igual; `increment[]` não existe | IGUAL |
| A63 | Comparativo A3 → nosso (gravação, fade, ModalButton NÃO FAZER, `brilho_auto` aviso) | Gravação e fade feitos (v0.7); resto respeitado | N/A (fato; itens executados) |
| A64 | Áudio da gravação = SILÊNCIO (zero `Microphone` no IL) | Faixa silenciosa `anullsrc` | IGUAL (efeito) |
| A65 | **O PONTO DO PAGAMENTO**: portão = troca de telas; só a tela 5 liga o núcleo; o núcleo nunca lê licença | Não tem portão (nasceu sem pagamento) | N/A (pagamento — FORA por decisão; só registrado que existe lá e não aqui) |
| A66 | Núcleo vs camada (350 classes; núcleo = manager, telas, camadas, MediaPipe, UnityCam, gravação) | Nosso núcleo mapeia 1:1 (correção, janela, overlay, detector, câmera, gravação); sem camada de pagamento | N/A (fato/classificação) |
| A67 | Comparativo A4 → nosso: 6 itens [N] v0.8 (cor da íris, tela dividida, vídeo, centro, câmeras, expandir) | Os 6 feitos na v0.8 | N/A (fato; itens executados) |
| A68 | `PreferenceManager`: 8 chaves PlayerPrefs (4 de licença + `LENS_NUMBER` 1 + brilhos 0,5/1,0/0,5) | `config.json` com as nossas chaves; brilhos padrão e lente padrão iguais aos dele | IGUAL (função; as 4 de licença N/A) |
| A69 | 5 esquisitices do portão (`freeTrialOver` morto, retry grava `"True"`, nome invertido, etc.) | Não tem portão | N/A (pagamento — FORA) |
| A70 | Ordem de `Start`: `UIManager.Start` antes de `MainScreenHandler.Start`; `SpawnLens` só após o portão | Não tem portão — liga direto | N/A (fato do portão dele) |
| A71 | Conferência final (69 itens, C-A11–C-A15) | — | N/A (fato) |
| A72 | Paridade: 6 telas + 27 recursos (15 prontos, 6 em andamento, 5 faltando, 7 fora) | Atualizado nesta auditoria v2 — ver §3 | N/A (fato; esta auditoria é a atualização) |
| A73 | Contagem regressiva 5:00 (`countdownTime = 300.`, MM:SS, esconde o botão, no zero `CameraEyeContact(1)`) | Igual, COM o corte (decisão do Silvio ~04:11) — CV 320, 1072–1077, 1266–1276 | IGUAL |
| A74 | Indicador de baixa resolução: liga com "Low", desliga com "Medium"/"High"; corrotina desliga os dois após 5 s | Igual — CV 1070, 1356–1358, 1524 | IGUAL |
| A75 | Contorno do rosto: `ToggleFilterOutline(bool)` + `faceOutlines` (4 GOs) + interruptor, ligado por padrão | Oval 36 pontos, verde fino, ligado por padrão, tecla N + checkbox — CV 317, 1077–1091 | IGUAL |

Contagem §2: IGUAL 33, DIFERENTE 3 (A32, A43, A44), FALTA 0, PIOR 1 (A23),
N/A 38. Total 75.

## §3 Paridade A72 (v2) — 6 telas + 27 recursos

| # | Tela / recurso dele | Nosso v1.2 | Estado v2 |
|---|---|---|---|
| T1 | Splash — tela inicial, logo, 2,5 s (GO 372) | `SPLASH_SEGUNDOS = 2.5` — CV 453 | IGUAL |
| T2 | Trial — 13 dias (GO 457) | — | FORA (pagamento) |
| T3 | PayPal — assinatura (GO 508) | — | FORA (pagamento) |
| T4 | IAP — loja (GO 557) | — | FORA (pagamento, ramo morto) |
| T5 | Termos — EULA/aceite (GO 157) | — | FORA (pagamento/portão) |
| T6 | Principal — a tela do programa (GO 427) | Janela única + prévia (v1.1) | IGUAL |
| R1 | Fonte webcam ao vivo (padrão) | Webcam ao vivo | IGUAL |
| R2 | Fonte arquivo de vídeo (`Mode()`/`SetMode()`) | `--video` / campo na janela | IGUAL |
| R3 | Botões de câmera (`WebCamTexture.devices`) | Câmera 0–3 na janela | IGUAL |
| R4 | Cor da íris / lentes 1–4 (`LENS_NUMBER`, 4 anéis) | Real/marrom/verde/azul/cinza; padrão marrom | DIFERENTE (função igual; RGB exatos diferentes — §5.1) |
| R5 | Sliders de brilho por camada | 0,5–1,5 | IGUAL |
| R6 | Aviso de pouca luz (`autoBrightness`) | Só aviso, 5 s | IGUAL |
| R7 | Tela dividida (`splitScreenToggle`) | Tecla D/X + checkbox | IGUAL |
| R8 | Contorno do rosto | Oval 36 pontos, ligado por padrão | IGUAL |
| R9 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | Baixa/média/alta (rótulo Alta 3,7 MP) | IGUAL |
| R10 | Mensagem de centro (15) | "centralize o rosto" (limite 60 px) | IGUAL |
| R11 | Expandir ao olhar para baixo (`expandEyes`) | Condição igual; fator 1,15 | IGUAL (fator DIFERENTE como mecanismo — §5.2) |
| R12 | Estados Semi/No/Full | Botão único + tecla E | IGUAL |
| R13 | Contagem regressiva 5:00 | Igual, com o corte | IGUAL |
| R14 | Indicador de baixa resolução | Igual | IGUAL |
| R15 | Gravação (tecla R, FFmpeg, mp4 + wav, mux) | Igual (padrão 640×480; opção 1920×990) | IGUAL |
| R16 | Câmera virtual ("UnityCam", DirectShow) | OBS Virtual Camera | PIOR (depende do OBS; própria só pós-E7) |
| R17 | Temporização do contato (5–10 / 3–5 s) | Igual | IGUAL |
| R18 | Dilatação da pupila (0,5–1,2×) | Igual | IGUAL |
| R19 | Fade de 0,5 s (passo 0,2/0,1 s) | Igual | IGUAL |
| R20 | Ângulo ±20° + compensação | Igual | IGUAL |
| R21 | Deslocamento da íris (×0,25; 8/9/11) | Igual | IGUAL |
| R22 | Máscara de 9 pontos por pálpebra | Igual | IGUAL |
| R23 | Painel de configurações | Janela por seções | IGUAL |
| R24 | Painel de brilho | Sliders na janela | IGUAL |
| R25 | Botão "AICONTACT" (abre o site) | Não tem site | N/A |
| R26 | Botão de logout / mensagem de login | Não tem conta | FORA (conta) |
| R27 | Painel de debug `ModalButton` / Graph Config | Não tem | NÃO FAZER |

Contagem §3: IGUAL 24 (T1, T6, R1–R3, R5–R15, R17–R24), DIFERENTE 1 (R4),
PIOR 1 (R16), FORA/N/A/NÃO FAZER 7 (T2–T5, R25–R27). Total 33.

## §4 Os 5 pontos do §5 do RELATORIO_TESTE09 — atualização v1.0–v1.2

### 4.1 p90 fim a fim no limite — PIOR (ainda)

- Dele: gravação 1920×990 **@30 fps** (log de sessão na máquina do
  desenvolvedor, A1 §5). Não há número de ms/quadro dele no pacote.
- Nosso v1.2 (`testar_janela_unica.py`, X virtual, v04, 300 quadros,
  RELATORIO_TESTE12 §2): janela única base 640/33 → **p90 46,76 ms**
  (média 20,30 ms); contingência 480/33 → 38,24 ms; 640/66 → 39,86 ms;
  480/66 → 37,57 ms; **320/66 → 36,84 ms** (melhor variante — economia
  de ~7–10 ms, mas **nenhuma chega a 33 ms nesta VM**). Com duas janelas
  (v1.1) o p90 era 30,20 ms — a janela única custa cauda nesta VM de
  1,5 CPU (thread Tk + Xvfb). No harness sem janela, todos os modos
  7,8–14,0 ms/quadro. O p90 é dominado pela detecção (~14 ms/quadro a
  960×540), não pelas novidades.
- O que falta: **só o E7 fecha** (3 corridas no PC do Tony, 6 núcleos,
  Windows nativo). Contingência pronta (`previa_largura` /
  `previa_intervalo_ms` no config e na linha de comando; regra: primeiro
  480/66, depois 320/66; nunca voltar a duas janelas). Item v1.3: dar as
  flags ao `medir_e7.py` (hoje a contingência no E7 só entra pelo
  `config.json`).

### 4.2 Overlay mais sutil que o warp — DIFERENTE (melhorou, não fechou)

- Dele: o overlay **É** o produto dele; o site admite que 80% não notam.
- Nosso: v1.0 adotou `overlay_olhar_fator = 1,5` (teto 0,35, E-V11-1 na
  v1.1 — naturalidade v2: diff +3–6% sem deformar; fator 2,0 e teto
  0,50/0,70 REJEITADOS por olho âmbar assimétrico em close-up, v02
  q181). Números v1.2 (corrigindo % idêntico à v1.1): warp
  100/0/95,3/90,6/86,7/0% (v02/v03/v04/v05/v06/v07/v01) vs overlay
  67,3/82,3/67,2/54,0% (v02/v04/v05/v06); v06 overlay diff 2,55 (v0.9)
  → 3,26 (v1.0). Rejeitados com medida: íris ×0,35 (E-V10-8 — não muda
  corrigindo nem diff) e overlay em perfil a 0,7 (E-V10-9 — glint
  flutuando sobre olho de lado).
- O que falta: nada adotável aqui sem perder naturalidade — o teto 0,35
  é o limite validado. O gap restante é de técnica (warp deforma, overlay
  não), não de parâmetro. Métrica de naturalidade v1 existe
  (desloc_rel + borda; v1.0: max ≤ 0,35 em todos os vídeos).

### 4.3 Detecção 0% nos vídeos de perfil (v01/v03/v07) — IGUAL no limite, DIFERENTE no número

- Dele: mesmo limite — "sweet spot" no FAQ; rolagem ±20°/±18°; pipeline
  em 3 modelos separados (detecção → landmarks → íris), total 3.975.097 B.
- Nosso v1.2: detecção (cobertura com reuso, pular=1) v01 0,0%, v03
  37,3%, v07 65,7%; taxa direta por quadro (sem reuso, correção E-V12-1)
  v03 8,0%, v07 28,5%; corrigindo **0% nos três** (cabeça 52–58° em
  v03/v07, além da trava). Full-range REJEITADO na v1.2 (E-V12-1): v07
  0% de caixas contra 81% do curto; v03 landmarks no recorte 8,0/13,5/6,5%
  contra 25,0/38,5/5,5% do curto — o problema é o MODELO, não a plumbing
  (dois caminhos validados: mediapipe 1.3.0 e LiteRT direto, IoU médio
  0,88). Plano B cobre em warp/geometric (v03 414×, v07 576×); overlay
  em perfil continua desligado por decisão (E-V10-9).
- O que falta: nada aqui — aceitar o limite, igual ao AICONTACT. O E7
  mede o comportamento real com webcam (o vídeo de perfil é pior caso;
  ao vivo a pessoa olha para a câmera).

### 4.4 Overlay fraco em luz fraca (v06) — IGUAL, e vamos além dele

- Dele: `autoBrightness` só avisa; resto é slider manual. Não há número
  de luminância dele em luz fraca no pacote.
- Nosso v1.0: **claro automático ADOTADO** (vai além dele — registrado
  como diferença de decisão, não fingido como igual) + reforço de
  contorno/pupila em luz fraca (aro ×0,7, pupila 0,30+0,70×b). v06:
  overlay diff 2,55 (v0.9) → 3,26 (v1.0), lum +1,16 → +1,6; claro no
  máximo (tudo 1,5): diff 3,44 / lum +2,40, mas piora a borda em v04/v05
  — sem mudança de código (slider manual + claro automático).
- O que falta: nada — item fechado; o E7 valida com luz real.

### 4.5 Resolução real e câmera virtual — PIOR

- Dele: filtros Low 2 MP / Medium 3 MP / High 4 MP rodando no produto;
  câmera virtual própria embutida (DirectShow "UnityCam") — funciona sem
  instalar nada além do app.
- Nosso v1.0–v1.2: ms a 1280×720 e 1920×1080 medidos (E-V10-4) — detecção
  p90 plana (~13–14 ms); 720p dentro da meta (13,7–21,9 ms); 1080p
  estoura em luz fraca (v06 35,9 ms warp / 34,3 ms overlay). Câmera
  virtual própria: pesquisa feita (v1.0, `PESQUISA_CAMERA_VIRTUAL.md` —
  UnityCapture, MIT), pacote pronto (v1.1, `teste-02/camera-virtual/`,
  CLSIDs próprios, nome "Contato Visual Virtual Camera"), **nada
  compilado aqui**; compilar/instalar/validar/trocar o backend só depois
  do E7 (roteiro E7 §4). Hoje dependemos do OBS instalado.
- O que falta: **só o E7 fecha** (compilar e validar no Windows do Tony;
  medir 720p/1080p ao vivo).

## §5 Os 3 DESCONHECIDOS da auditoria v1 — 2 fechados, 1 aberto

### 5.1 RGB exato das 4 lentes — FECHADO

Método (só leitura, sem copiar imagens): `UnityPy 1.25.4` (instalado via
pip para esta tarefa) lendo `sharedassets0.assets` em
`~/workspace/icontact/extraido/AI Contact/AICONTACT_Data/`; as 4
texturas `Lens 1..4` (pathIDs 35/71/68/77, 500×500 px, formato DXT5)
foram decodificadas **em memória** e amostradas por estatística — nenhum
arquivo de imagem foi salvo, exportado ou copiado. Métrica principal:
média e mediana RGB dos pixels opacos no **anel** (faixa radial
0,30–0,48 da meia-largura — fora do centro escuro, dentro do anel da
lente). Correção de método registrada: a primeira amostragem indexou
`env.objects` como dicionário por pathID quando é uma lista — os
números saíram de texturas erradas (ex.: "Lens 1" 112×115 amarela) e
foram descartados; a segunda amostragem indexou por `path_id` conferido
e bateu com os tamanhos do typetree (500×500 nas 4).

| Lente (`LENS_NUMBER`) | Cor (A13/A67) | Anel — média RGB | Anel — mediana RGB | Centro (pupila) | Opacos |
|---|---|---|---|---|---|
| 1 | marrom | (180,2; 99,2; 35,8) `#B46323` | (181, 97, 35) `#B56123` | (27, 28, 27) opaco | 69,9% |
| 2 | verde | (176,2; 185,0; 143,2) `#B0B88F` | (173, 185, 145) `#ADB991` | (27, 28, 27) opaco | 69,9% |
| 3 | azul | (177,2; 194,9; 210,5) `#B1C2D2` | (178, 195, 211) `#B2C3D3` | (27, 28, 27) opaco | 70,5% |
| 4 | cinza | (156,4; 172,3; 175,8) `#9CACAF` | (156, 171, 175) `#9CABAF` | (27, 28, 27) opaco | 69,9% |

Para referência, a média sobre **todos** os pixels opacos (inclui o
centro escuro e a borda suave): L1 (130,2; 71,3; 26,2) `#82471A`; L2
(126,7; 134,9; 105,4) `#7E8669`; L3 (124,2; 140,8; 155,8) `#7C8C9B`;
L4 (112,6; 125,4; 128,4) `#707D80`. O número que representa a cor da
lente é o do **anel** (o centro é a pupila pintada de escuro, não a cor
da lente).

Mapeamento número → cor confirmado no IL: `SetNewIrisColorAndBrightness
(lensNumber)` (IL, linhas 44099–44117) usa `sliderSprites[lensNumber−1]`
e `irisButtonRings[lensNumber−1]`; a lista `sliderSprites` no level0
(MB 2297) está na ordem 1, 2, 3, 4 — e as cores amostradas seguem a
ordem marrom/verde/azul/cinza da A13/A67.

Ressalvas: (1) a cor efetiva na tela dele ainda passa por
`PickColorFromSlider` (amostra o gradiente do slider na posição do
usuário) e pelo slider de brilho — o RGB da textura é a cor-base, não a
cor final em cada quadro; (2) o nosso mecanismo é diferente (tint
multiplicativo escuro preservando a luminância, CV 395–404, contra o
sprite pastel claro desenhado por cima da íris) — por isso a linha
"Lentes 1–4" da §1 passa de IGUAL-função para **DIFERENTE nos valores**.
Nada disso foi copiado para o nosso programa: os números ficam
registrados aqui como referência.

### 5.2 Fator exato do `expandEyes` — FECHADO (com a ressalva de que não é um multiplicador)

Método: leitura do IL em `~/workspace/icontact/rodadaA2/Assembly-CSharp.il`
(linhas citadas abaixo são do arquivo `.il`).

**O que o código dele faz, passo a passo:**

1. A bandeira é ligada em `Iris::Update` (IL ~33560–33630): se a íris
   está no terço de baixo da tela (`y < altura/3`, com `yAxisOffset =
   11`) **e** não está seguindo a íris (`isFollowingIris = false`),
   `AICONTACTManager.expandEyes = true`; senão `false` (IL_00fe–0118).
2. O efeito está em `Sclera::ScaleAndPosition` (IL, linhas 41308–41415):
   a escala-base da esclera é a distância ao vivo entre os marcadores
   do olho (`Distance(xInitialPosition, xFinalPosition)` em x e
   `Distance(yInitialPosition, yFinalPosition)` em y — IL_00a0–00f1) e,
   **se `expandEyes` for verdadeiro, soma +0,25 em x e +0,40 em y**:
   `ldc.r4 0.25` (IL_010b, linha 41398) e `ldc.r4 0.40000000596046448`
   (IL_011b, linha 41405).
3. O mesmo +2,0 aparece em `EyeLiner::ScaleAndPosition` e
   `EyeMask::ScaleAndPosition`: se `expandEyes`, `updatedOffset =
   offset + 2.0` (IL_0032–0050, linhas 31767 e 32290).
4. A escala da **íris** (`Iris::ScaleAndPosition`, IL 33633–33838) é
   `Distance(scalingInitialValue, scalingFinalValue) + scalingFactor`
   (IL_0255–0291) — **sem nenhum ramo de `expandEyes`**: a íris não
   muda de tamanho com o expandir; o que alarga é a esclera (e o offset
   do delineador/máscara). O `scalingFactor` é campo público da cena /
   prefab, sem constante no IL.

**Conclusão: não existe um "fator multiplicador" do `expandEyes` no
código dele.** O efeito exato é **aditivo, em unidades do Unity**:
esclera +0,25 (largura) / +0,40 (altura) e delineador/máscara +2,0 de
offset — somados a uma escala-base que é medida **ao vivo**, a cada
quadro, a partir dos landmarks (os Transforms de `Setup` vêm das
anotações `PointAnnotation` dos olhos em `SpawnLens`, IL 38260/38295).
Por isso o efeito relativo varia com o tamanho do olho da pessoa e não
se reduz a um × fixo sem uma medição ao vivo. Tentativa de recuperar a
escala-base no prefab: os GameObjects `Iris`/`Sclera` existem em
`sharedassets0.assets` (pathIDs 272/274), mas os marcadores
(xInitial/yInitial etc.) não têm nomes próprios e os PPtrs que os ligam
vivem no MonoBehaviour — que o UnityPy não consegue ler (mesma limitação
da A2 no level0); sem eles, não dá para dizer qual Transform é qual, e
a conversão para multiplicador ficaria inventada. **Não inventada.**

**Comparação com o nosso:** condição igual (íris no terço de baixo +
contato — CV 1757–1770); mecanismo diferente — nós multiplicamos o
polígono da máscara por 1,15 na vertical (CV 309–312, 1698–1702). O 1,15
continua sendo calibração nossa, agora com o número dele conhecido ao
lado: +0,40 aditivo na altura da esclera. Se um dia alguém quiser
alinhar os dois, o caminho é medir a escala-base ao vivo dele (não
adotar 1,40 às cegas).

### 5.3 Escala do `distanceBuffer = 15` (centro do rosto) — ABERTO

Motivo: o valor 15 está em unidades do mundo Unity (MB 2297, lido na
A2), e a conversão mundo → tela depende da câmera ortográfica / canvas
da cena — dado que não está no pacote. O nosso usa 60 px a 640
(`centro_limite_px`, calibrado nos vídeos). Nenhum número foi inventado.
**Só fecha com teste ao vivo** (medir, no app dele rodando, a quantos
pixels de deslocamento correspondem os 15 — ou aceitar o nosso limite
calibrado, que já funciona: o aviso "centralize o rosto" dispara nos
vídeos). Registrado como o único DESCONHECIDO restante da auditoria.

## §6 Lista priorizada — o que falta para chegar perto da qualidade dele

Ordem por impacto no que o Silvio precisa (o programa funcional, sem
ele não resolve o que precisa). "Aqui" = dá para corrigir nesta VM, sem
Windows/webcam; "E7" = só no PC do Tony, ao vivo.

### Dá para corrigir aqui (v1.3, sem E7)

1. **RGB das lentes (§5.1) — alinhar ou justificar.** Os valores dele
   agora são conhecidos (anel marrom `#B46323`, verde `#B0B88F`, azul
   `#B1C2D2`, cinza `#9CACAF`). O nosso tint escuro preserva a
   luminância; o sprite claro dele cobre a íris. Decisão a tomar na
   v1.3: manter o tint (justificar: o nosso move pixels reais, não
   desenha sprite — o tint escuro é o que funciona sobre a íris real)
   ou clarear os tints na direção dele e medir `diff_olho`/naturalidade.
   Não adotar sem medir — o tint atual foi validado visualmente (v1.0:
   olho natural, sem "olho morto").
2. **`expandEyes` (§5.2) — alinhar o mecanismo ou justificar.** O dele
   é aditivo na esclera (+0,25/+0,40) + offset +2,0; o nosso é ×1,15
   na máscara. Candidato v1.3: aplicar o expandir também na esclera
   desenhada (alargar o branco do olho junto com a íris), medir nos
   vídeos sintéticos (a condição quase não acontece nos 7 vídeos: 0%
   de íris no terço de baixo) e manter ou reverter.
3. **Harness: registrar as duas taxas de detecção** (cobertura com reuso
   e taxa direta por quadro) — item [N] v1.3 já na lista (correção
   E-V12-1 §1.1). Sem isso, os números de perfil continuam ambíguos.
4. **`medir_e7.py`: flags `--previa-largura` / `--previa-intervalo-ms`**
   — item [N] v1.3 já na lista (hoje a contingência do p90 no E7 só
   entra pelo `config.json`).
5. **Documentação da paridade**: esta auditoria + atualizar
   `LISTA_PRIORIDADES.md` (v1.3 [x] quando a frente de correção
   resolver) e `CHECKLIST_NOSSO.md`. Nada de código aqui.

### Só o E7 fecha (PC do Tony, ao vivo)

6. **p90 da janela única (§4.1)** — o maior gap: 36,84–46,76 ms nesta VM
   vs 30 fps dele. Contingência pronta; o número que vale é no Xeon
   E5-2630 v3 com Windows nativo.
7. **Câmera virtual própria (§4.5)** — compilar/instalar/validar/trocar
   o backend (roteiro E7 §4). Hoje dependemos do OBS; a dele é embutida.
8. **Gravação 1920×990 por padrão (§1)** — só vira padrão se o E7 medir
   p90 < 33 ms com ela ligada (aqui o loop estourou para 72,79 ms).
9. **Escala do `distanceBuffer` (§5.3)** — único DESCONHECIDO restante;
   só fecha medindo o app dele rodando (ou aceitando o nosso 60 px).
10. **Validação final ao vivo** — claro automático com luz real, p90
    com 3 corridas, compatibilidade da câmera virtual, detecção em
    perfil com webcam de verdade.

### Decidido e fechado — não reabrir sem número novo

- Olho aberto por razão 0,18/0,10 (E-V10-1); centragem crua sem −3
  (E-V10-7); embalagem única `face_landmarker.task` (v1.0); filtro
  "Alta" 3,7 MP com rótulo corrigido (v1.0); overlay em perfil
  desligado (E-V10-9); íris ×0,35 rejeitado (E-V10-8); `pular=2`
  rejeitado (v1.0); full-range rejeitado (E-V12-1); gravação 1920
  desligada por padrão (v1.1). Cada um tem experimento com número no
  relatório da sua versão — reabrir só com experimento novo.
- Pagamento (trial/PayPal/IAP/Termos/conta), debug `ModalButton` e
  botão do site: **fora para sempre**, por decisão do Silvio.

## §7 Método, limites e o que NÃO foi feito

- Lido de verdade: `contato_visual.py` v1.2 (linhas citadas na §1) e
  `janela_controle.py`; relatórios A1–A5 e `PARAMETROS_VERIFICADOS.md`
  (v1); `RELATORIO_TESTE09.md` §5 e `RELATORIO_TESTE12.md` (§0–§2);
  `LISTA_PRIORIDADES.md` (v1.0–v1.3). O IL foi lido nos trechos citados
  (`Iris::Update`, `Iris::ScaleAndPosition`, `Sclera::ScaleAndPosition`,
  `EyeLiner`/`EyeMask::ScaleAndPosition`, `SetNewIrisColorAndBrightness`,
  `SpawnLens`).
- Amostragem das lentes: UnityPy 1.25.4 instalado via pip para esta
  tarefa; leitura em memória, sem salvar/exportar/copiar nenhuma imagem
  dele; scripts efêmeros em `/tmp` (`amostrar_lentes_rgb2.py`,
  `buscar_prefab_esclera.py`).
- Não foi feito (fora do escopo, como ordenado): nenhuma edição no
  programa; nenhum teste ao vivo do AICONTACT; nenhuma cópia de código,
  imagem, texto ou asset dele; nada em `~/workspace/upload-organizado/`;
  nada de pagamento; nenhum número inventado (o §5.3 fica aberto com o
  motivo).
- Limite desta auditoria: ela compara o nosso v1.2 contra o pacote
  dele (build 2025-10-01, v1.0.1 B2). Se o programa dele mudar de versão,
  a paridade precisa ser refeita nos pontos afetados. Os números de
  desempenho do nosso são desta VM (1,5 CPU, X virtual) salvo indicação
  — o E7 é o juiz final.
