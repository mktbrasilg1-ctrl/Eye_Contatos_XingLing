# PILHA / TECNOLOGIA — nosso Contato Visual v1.2 × AICONTACT v1.0.1

Data: 2026-12-05. Frente S da rodada de qualidade v1.3, ampliada pela
pergunta do Silvio (~15:58, "mesma tecnologia"): o nosso tem que estar
na MESMA tecnologia que o dele.

Isto é uma frente de **AVALIAÇÃO — só pesquisa e documentação, para a
decisão dele ser sobre fatos**. Não para as correções do Python (a frente
C continua os 8 DIFERENTE, a agenda e a verificação) e **nenhuma
reescrita em Unity foi começada**. Este arquivo único contém as três
partes: **(1)** a comparação da pilha lado a lado; **(2)** o que seria
preciso para o nosso virar Unity/C# (fatos e números, com fontes);
**(3)** a resposta "por que Python". (A versão anterior deste documento
era `PILHA_LADO_A_LADO.md` — o conteúdo dela foi dobrado para cá e o
arquivo antigo foi removido, para não haver dois arquivos divergentes.)

**Regra A8, respeitada:** o executável dele é um programa COMPILADO e
PROPRIETÁRIO (licença pessoal não comercial, A20). Não temos o
código-fonte dele e NADA foi copiado dele — código, DLLs, assets,
executável ou imagens. O que foi lido: os relatórios da inspeção
(`~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` … `A5.md` +
`INDICE_ITENS_AICONTACT.md`), a auditoria de parâmetros
(`PARAMETROS_VERIFICADOS.md`, 72 parâmetros) e a auditoria de paridade v2
(`AUDITORIA_PARIDADE_V2.md`, 52 IGUAL / 8 DIFERENTE / 0 FALTA /
1 DESCONHECIDO). Do nosso lado, só leitura de
`programa/contato_visual.py` (VERSAO = "1.2", linha 191, 3081 linhas),
`programa/janela_controle.py` (924 linhas), `programa/verificar.py`,
`programa/INSTALACAO.md`, `programa/requirements.txt` e
`camera-virtual/README.md`. Nada foi editado aqui — nem código, nem
LISTA/ROTEIRO/CHECKLIST, nem `~/workspace/upload-organizado/`.

---

# PARTE 1 — A PILHA LADO A LADO

**Como ler as classificações:** MESMA = mesmo valor/função/tecnologia;
DIVERGENTE COM MOTIVO = difere e há um motivo registrado (a divergência
fica, com o motivo); DIVERGENTE PARA ALINHAR = difere sem motivo que a
sustente — alinhar é o trabalho (com arquivo + linha e viabilidade).

**Estado do código lido:** `contato_visual.py` está intacto em v1.2
(mtime 2026-12-05 09:34). A frente C está neste momento aplicando os
8 DIFERENTE no código — nenhuma dessas mudanças estava no arquivo lido.
Onde elas alteram a comparação está anotado na §1.3, sem esperar por ela.

## §1.1 Tabela lado a lado, camada por camada

| # | Camada | Dele (AICONTACT v1.0.1, raiz) | Nosso (Contato Visual v1.2) | Classificação |
|---|---|---|---|---|
| 1 | Linguagem / runtime | Unity **2022.3.62f1, Mono** (não IL2CPP), C# — `Assembly-CSharp.dll` 393.216 B, uma cena (`Main Scene.unity`), `boot.config` com `gfx-enable-gfx-jobs=1` (A2, A3) | **Python 3.12 (64 bits)** + OpenCV — `contato_visual.py` (3081 linhas) + `janela_controle.py` (tkinter); 5 pacotes pinados em `requirements.txt` (mediapipe 0.10.32, onnxruntime 1.32.0, numpy 2.5.5, opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0) | **DIVERGENTE COM MOTIVO** |
| 2 | Biblioteca de visão | **MediaPipe** via plugin Unity: `Mediapipe.Runtime.dll` (1.846.784 B) + `mediapipe_c.dll` (12.825.600 B, o núcleo C++ do MediaPipe) (A3); soluções `FaceDetection` / `FaceMesh` / `IrisTracking` (A10) | **MediaPipe** via pacote Python **`mediapipe==0.10.32`** (pinado, `requirements.txt:6`); `mp.tasks.vision.FaceLandmarker` com `RunningMode.VIDEO`, `num_faces=1` (CV 576–620) | **MESMA** |
| 3 | Modelos | **3 TFLite separados, dentro do pacote** (A9, A32): `face_detection_short_range` **222.634 B**, `face_landmark` **1.212.479 B**, `iris_landmark` **2.539.984 B** — total **3.975.097 B**, em `StreamingAssets/mediapipe` (bundle UnityFS) | **1 bundle único** `face_landmarker.task` **3.758.596 B** (CV 594–596) + `warp.onnx` 2.531.703 B (nosso, não dele). O bundle contém os mesmos 3: o detector curto dentro dele é byte-idêntico ao público (229.746 B, verificado na v1.1) e um só modelo de landmarks mesh+íris | **DIVERGENTE PARA ALINHAR** |
| 4 | Técnica do contato ocular | **Só AR overlay**: desenha esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 alinhados aos landmarks da íris — não deforma pixel nenhum (A12). Nenhum modelo generativo, nenhum warp (A15) | **3 modos** (CV 254, `PADRAO["modo"]`): `warp` (padrão — ONNX, deforma os pixels do olho), `geometric` (move a íris por geometria, sem ONNX) e `overlay` (desenha as camadas como ele — `_desenhar_overlay`, CV 1716; delineador CV 1948, sombra CV 1963–1973, máscara de 9 pontos CV 482–493, idêntica à dele, A47). O overlay é também o plano B quando o warp não aplica (`overlay_plano_b`, CV 288) | **DIVERGENTE COM MOTIVO** |
| 5 | Câmera virtual | **DirectShow "UnityCam" embutida**: `UnityCamService.dll` (60.416 B, filtro de origem COM — `DllRegisterServer`, `UnityCam_Read/Write/Data`) + `UnityWebcam.dll` (envia a textura do Unity) (A23, A24). Não há instalador no pacote (A4); o app registra sozinho. Funciona sem instalar nada além do app | **pyvirtualcam 0.15.0 + OBS Virtual Camera** (dependência externa — o OBS precisa estar instalado; sem ele, só a prévia — CV 2069–2110, `abrir_virtual`). A nossa própria existe como pacote PRONTO em `camera-virtual/` (UnityCapture, MIT, CLSIDs próprios, nome "Contato Visual Virtual Camera") — **nada compilado/instalado aqui**; compilar, instalar e validar só depois do E7 (roteiro E7 §4). O mecanismo é da mesma classe: o UnityCam dele é o ancestral do UnityCapture que usamos | **DIVERGENTE COM MOTIVO** |
| 6 | Gravação | **Embutida, FFmpeg (RockVR)**: tela do app **1920×990 @30**, H.264 **CRF 18, preset ultrafast, tune zerolatency, vflip**, áudio `.wav` f32le 48 kHz estéreo — que capta **silêncio** (zero `Microphone` no IL, A64); nome `yyyy-MM-dd-HH-mm-ss-XXXXX`; pasta `%USERPROFILE%\Videos\AICONTACT\Recordings\`; mux final, intermediários apagados (A5, A25, A61) | **`GravadorSessao`** (CV 2182): mesmo comando FFmpeg (rawvideo bgr24 → libx264 **CRF 18, ultrafast, zerolatency**, 30 fps; `vflip` dele não se aplica — o OpenCV já está direito), faixa silenciosa `anullsrc` 48 kHz estéreo → aac, mesmo padrão de nome, pasta `Videos/ContatoVisual/Gravacoes`, mux com nome novo e intermediários apagados, escrita em thread com fila (nunca trava o loop). **Diferença: o padrão é a resolução de trabalho** (640×480); 1920×990 existe como opção (`gravacao_1920`, CV 355, padrão `False`; CV 2696–2698) | **DIVERGENTE PARA ALINHAR** (só o padrão) |
| 7 | Interface | **Unity, janela única** com painel Settings (`ToggleSettingsPanel` / `ToggleBrightnessAdjuster`) + 6 telas (splash 2,5 s GO 372, trial, PayPal, IAP, Termos, principal GO 427) (A65, A72); sliders de brilho por camada, escolha de cor, tela dividida, contorno do rosto | **tkinter, janela única** (v1.1): prévia à esquerda + painel de configurações à direita com rolagem, **15 seções** (`janela_controle.py` 469–812: Fonte, Cor da íris, Brilho, Resolução, Tela dividida, Contorno, Contato, Temporização, Calibração, Proteções, Câmera, Câmera virtual, Centro, Prévia, Estado). Mesmas funções (A72: 24 IGUAL / 1 DIFERENTE / 1 PIOR em 33 linhas); as 4 telas de pagamento não existem (fora por decisão do Silvio) | **MESMA** (função; o toolkit difere por consequência da camada 1) |
| 8 | Persistência / config | **`PlayerPrefs`, 8 chaves** (A68): `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS` (4 de licença — N/A aqui) + `LENS_NUMBER` (1 = marrom) + `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` (0,5 / 1,0 / 0,5) | **`config.json` + `PADRAO`** (CV 233, 242–402, `carregar_config` CV 508–519, `salvar_config` CV 521–523; arquivo criado só quando algo muda, padrões valem sozinhos). As 4 chaves funcionais dele estão aqui com os mesmos valores: lente padrão `"marrom"` (CV 300), brilhos 0,5 / 1,0 / 0,5 (CV 279–281) | **MESMA** (função; as 4 chaves de licença N/A) |
| 9 | Loop / temporização | **Corrotinas Unity**: `EyeContactTiming` — contato **5–10 s** / pausa **3–5 s**, aleatório (`Random.Range(5,11)` / `(3,6)`, A39); `PupilDilation` 0,01 a cada 0,1 s, 0,5–1,2× (A37); `FadeFilter` 0,2 a cada 0,1 s, 0,5 s, sem clamp (1,2 / −0,2, A60); `CountdownCoroutine` **300 s**, MM:SS, no zero `CameraEyeContact(1)` (A73); luz 1×/s só nos 5 s iniciais (A38) | **Loop principal com `time.monotonic()`**, 30 fps: `rng.randint(5, 10)` / `rng.randint(3, 5)` (CV 1105–1106); pupila `+= 0,01` a cada 0,1 s, 0,5–1,2× (CV 1285–1298); fade 0,2 / 0,1 s, 1,2 / −0,2 (CV 1184–1223); contagem `300.0` s, MM:SS, corte no zero (CV 320, 1072–1077, 1266–1276); luz reavaliada 1×/s nos 5 s iniciais (CV 1343). Estados Semi/No/Full idênticos (CV 431–438) | **MESMA** |

**Contagem das 9 camadas: MESMA 4 (2, 7, 8, 9) · DIVERGENTE COM MOTIVO 3
(1, 4, 5) · DIVERGENTE PARA ALINHAR 2 (3, 6 — a 6 só no padrão).**

## §1.2 A tecnologia do olhar é a mesma? — SIM, com evidência

A pergunta-chave da rodada — e a resposta é **sim, a tecnologia que faz o
contato ocular é a mesma nos dois programas: MediaPipe, modelos da mesma
família pública do Google, rodando em CPU, com os mesmos parâmetros**.

**Evidência 1 — a mesma família de modelos (A11, A32, A10).** Os 3 modelos
dele são os modelos públicos do MediaPipe: detecção de rosto de curto
alcance + 468 landmarks (FaceMesh) + íris. O nosso `face_landmarker.task`
é o bundle oficial do Google que contém exatamente esses três — o
detector curto dentro dele (229.746 B) é byte-idêntico ao modelo público
de curto alcance (verificado na v1.1; o dele tem 222.634 B — diferença de
versão/empacotamento do mesmo modelo, não outro modelo). A auditoria
v2 registra: "mesma família pública, tamanhos próximos — total dele
3.975.097 B" contra o nosso bundle de 3.758.596 B.

**Evidência 2 — procedência verificada dos nossos modelos
(`INSTALACAO.md` §5).** `face_landmarker.task`: 3.758.596 B, md5
`b0e7274907a1644404fef66b28dd6d85`, **baixado do link oficial do Google
(`storage.googleapis.com/mediapipe-models/...`) e comparado byte a
byte** em 2026-12-05. Nada veio do pacote dele, nada foi copiado de
programa proprietário. O `warp.onnx` (2.531.703 B) vem do projeto
Icontact (MIT) — é nosso, não dele (a técnica dele nem tem warp, A12/A15).

**Evidência 3 — o mesmo pipeline, um rosto, CPU (A10, A34).** Ele roda
`iris_tracking_cpu.pbtxt` no Windows; o grafo de GPU existe no pacote
mas nunca é usado (`_preferableInferenceMode = 1`). Nós rodamos CPU
puro, `num_faces=1` (CV 576–620) — o grafo dele também só trata um rosto
("Iris tracking currently only handles one [face]", A10). E **nenhum dos
dois tem verificação de GPU**: a varredura do `Assembly-CSharp.dll` não
achou nenhuma trava de hardware (A16) — é por isso que a P5 do roteiro
de foco foi respondida: a trava RTX do Broadcast é bloqueio, não
necessidade técnica.

**Evidência 4 — os parâmetros batem com a auditoria (52 IGUAL).** A
auditoria de paridade v2 (72 parâmetros) dá **52 IGUAL, 8 DIFERENTE,
0 FALTA, 1 DESCONHECIDO**. Os parâmetros do olhar estão todos no IGUAL:
contato 5–10 / pausa 3–5 s (A39), pupila 0,5–1,2× passo 0,01/0,1 s
(A37), rolagem ±20°/±18° com a mesma fórmula `Atan2 × 57,29578`
(A42), offsets ×0,25 e 8/9/11 por terço (A41/A45), máscara de 9 pontos
idêntica ponto por ponto (A47), fade 0,2/0,1 s sem clamp (A60), brilhos
padrão 0,5/1,0/0,5 (A68), `autoBrightness` só aviso nos 5 s iniciais
(A38), contagem 300 s (A73), splash 2,5 s (A72). O único DESCONHECIDO
restante é a escala do `distanceBuffer = 15` (centro do rosto, A44) —
só fecha com teste ao vivo.

**O que NÃO é a mesma tecnologia — e está certo que não seja.** O
`warp.onnx` (modo padrão nosso) e o modo geométrico são nossos, vindos
da linhagem Broadcast/Icontact — ele não tem warp (A15). O overlay, que
**é** a técnica dele, existe no nosso como terceiro modo e plano B
(CV 1716) — e é nesse modo que a comparação é 1:1 com ele. O resto da
pilha (Unity vs Python, DirectShow embutido vs OBS) difere por motivo
(§1.1, camadas 1, 4, 5) — nunca na detecção, que é o coração do olhar.

## §1.3 O que a frente C muda nesta tabela (lido em v1.2, sem esperar por ela)

A frente C está aplicando os 8 DIFERENTE da auditoria v2 (+ o mecanismo
do `expandEyes`, bônus). Nenhum deles estava no código lido. Quando ela
terminar, estas linhas da comparação mudam — aqui está onde cada um
morde, com o valor v1.2 lido e a ressalva medida que a auditoria já
registrou (a ordem do Silvio ~15:47 é aplicar os valores exatos dele e
medir; se algum piorar o medido, os números vão para o
`RELATORIO_TESTE13.md` + LISTA para ele decidir — não reverter
unilateralmente):

| Item da frente C | Onde está em v1.2 (lido) | O que muda na comparação | Ressalva medida (auditoria v2) |
|---|---|---|---|
| (1) Métrica do olho aberto (A43) | `abertura()` CV 674 + CV 1322–1329: razão, abre ≥ 0,18 / fecha ≤ 0,10 | Camada 4/§1.2: a métrica vira a dele (`Quaternion.Angle − 80`, fecha > 90° / reabre < 85°, landmarks 190/133/159) | E-V10-1: a métrica dele diz "fechado" em 8,7% (v04) / 11,6% (v03) dos quadros com o olho aberto — adotar faria o overlay sumir 9–12% do tempo sem motivo |
| (2) Centragem dos offsets em −3 (A41) | `deslocamento_centrado: False` CV 335–340 + CV 1810–1813 (cru) | Camada 4/§1.2: offsets passam a `(xAxisOffset − 3)` / `(yAxisOffset − 3)` | E-V10-7: centrado × cru sem diferença clara (corrigindo igual nos 4 vídeos); o −3 só existe no caminho de vídeo dele — o caminho ao vivo dele é cru, como o nosso |
| (3) RGB exato das lentes (§5.1) | `CORES_IRIS` CV 398–404: tints escuros (marrom RGB 101,67,50; verde 60,110,70; azul 60,100,160; cinza 130,130,135) | Camada 4/§1.2: RGB passam aos pastéis dele (marrom `#B46323`, verde `#B0B88F`, azul `#B1C2D2`, cinza `#9CACAF`) — e o mecanismo muda de tint multiplicativo para sprite claro por cima da íris | O tint atual foi validado visualmente (v1.0: olho natural, sem "olho morto"); clarear sem medir pode piorar a naturalidade |
| (4) Resoluções 2/3/4 MP (A46) | `RESOLUCOES` CV 412: alta (2560, 1440) = 3,69 MP, rótulo corrigido na v1.0 | Camada 1/§1.2: "Alta" vira 4 MP de verdade (2560×1600) | Um 4 MP de verdade não é resolução padrão de webcam; 1080p já passa de 33 ms em luz fraca (E-V10-4: v06 35,9 ms warp / 34,3 ms overlay) |
| (5) Gravação 1920×990 por padrão (A61) | `gravacao_1920: False` CV 355 + CV 2696–2698 | **Camada 6 vira MESMA** (o padrão passa a ser o dele) | v1.1: com 1920 ligada o p90 estourou 37,14 → 72,79 ms — o encoder compete com o detector pela CPU; só vira padrão de fato se o E7 medir p90 < 33 ms com ela ligada |
| (6–8) Modelos separados ×3 (A32) | `Rosto` CV 576–620 carrega o bundle único (CV 594–596) | **Camada 3 vira MESMA** (3 arquivos: 222.634 / 1.212.479 / 2.539.984 B) | v1.0: separar só reembalaria os mesmos bytes — o bundle já contém os 3; o ganho é de paridade formal, não de função |
| (bônus) `expandEyes` aditivo (§5.2) | `expandir_fator: 1.15` CV 309–312 + CV 1757–1770 (multiplica a máscara ×1,15 na vertical) | Camada 4/§1.2: mecanismo vira o dele — esclera +0,25 (x) / +0,40 (y) e delineador/máscara +2,0 de offset; a íris não muda de tamanho | A condição quase não acontece nos 7 vídeos (0% de íris no terço de baixo) — medir em vídeo sintético ou deixar para o E7 |

Depois da frente C, o placar da auditoria tenderia a **0 DIFERENTE** nos
parâmetros — restando só o DESCONHECIDO do centro (A44, escala
Unity→px) e as divergências COM MOTIVO das camadas 1, 4 e 5, que nenhum
dos 8 toca.

## §1.4 DIVERGENTE PARA ALINHAR — com arquivo + linha e viabilidade

Só há 2 camadas PARA ALINHAR (§1.1). Os itens de parâmetro da §1.3 entram
aqui como desdobramento da frente C — listados com a mesma forma, para
que nada fique sem arquivo e linha.

1. **Modelos em 3 arquivos separados (camada 3)** — `contato_visual.py`
   594–596 (carrega `face_landmarker.task`) e classe `Rosto` 576–620.
   Alinhar = trocar o bundle único pelos 3 TFLite públicos
   (`face_detection_short_range`, `face_landmark`, `iris_landmark`) e
   adaptar o `Rosto` para o pipeline em 3 etapas (detecção → landmarks
   → íris), como o grafo `iris_tracking_cpu` dele. **Dá para fazer
   aqui** (sem Windows, sem webcam — só código + os 3 arquivos
   públicos); a frente C está fazendo. Ganho: paridade formal; função
   idêntica (os bytes já são os mesmos).
2. **Gravação 1920×990 por padrão (camada 6)** — `contato_visual.py`
   355 (`"gravacao_1920": False`) e 2696–2698 (o `GravadorSessao` só
   recebe `(1920, 990)` se a chave for verdadeira). Alinhar = trocar o
   padrão para `True`. **Dá para fazer aqui** (uma linha); a frente C
   está fazendo. Ressalva: o custo medido (p90 37→73 ms na v1.1) não
   some com a troca de padrão — o E7 decide se fica ligado no PC do
   Tony.
3. **RGB das lentes (parâmetro, camada 4)** — `contato_visual.py`
   398–404 (`CORES_IRIS`). Alinhar = trocar os 4 tints escuros pelos
   pastéis dele e, se for o caso, o mecanismo (sprite claro por cima da
   íris em vez de tint multiplicativo). **Dá para fazer aqui**; a
   frente C está fazendo. Exige medir `diff_olho`/naturalidade depois
   (o tint atual foi validado visualmente na v1.0).
4. **Métrica do olho aberto (parâmetro, camada 4)** — `contato_visual.py`
   674 (`abertura()`) e 1322–1329 (histerese 0,18/0,10). Alinhar =
   implementar `Quaternion.Angle − 80` com os landmarks 190/133/159 e
   os limiares 90°/85°. **Dá para fazer aqui**; a frente C está fazendo.
   Exige medir antes/depois (E-V10-1 já mediu o erro dele: 9–12% de
   falsos "fechado").
5. **Centragem dos offsets em −3 (parâmetro, camada 4)** —
   `contato_visual.py` 335–340 (`deslocamento_centrado: False`) e
   1810–1813. Alinhar = aplicar `(xAxisOffset − 3)` / `(yAxisOffset − 3)`.
   **Dá para fazer aqui**; a frente C está fazendo. Medir antes/depois
   (E-V10-7 não achou diferença clara).
6. **`expandEyes` aditivo (parâmetro, camada 4)** — `contato_visual.py`
   309–312 (`expandir_fator: 1.15`) e 1757–1770 (condição) / 1698–1702
   (multiplica a máscara). Alinhar = alargar a esclera desenhada
   (+0,25/+0,40) e o offset do delineador/máscara (+2,0), sem tocar na
   íris. **Dá para fazer aqui**; a frente C está fazendo (bônus). A
   condição quase não ocorre nos 7 vídeos — a validação real é o E7.
7. **Resoluções 2/3/4 MP exatos (parâmetro, camada 1)** —
   `contato_visual.py` 412 (`RESOLUCOES`, alta 2560×1440 = 3,69 MP).
   Alinhar = "Alta" passar a 2560×1600 (4 MP). **Dá para fazer aqui**;
   a frente C está fazendo. Ressalva: 2560×1600 não é resolução padrão
   de webcam e 1080p já estoura 33 ms em luz fraca (E-V10-4).

**Não é PARA ALINHAR (e por quê):** a câmera virtual própria
(camada 5) tem o pacote pronto em `camera-virtual/` e o backend já
existe no código (`camera_virtual_backend`, CV 358–367; `abrir_virtual`,
CV 2069–2110) — mas compilar/instalar/validar só existe no Windows do
Tony, depois do E7. Não é divergência sem motivo: é divergência com
data marcada. O modo warp como padrão (camada 4) também não é PARA
ALINHAR: é uma decisão de produto (o warp corrige mais que o overlay —
v1.2: warp 87–100% vs overlay 54–82% corrigindo; auditoria §4.2) e o
overlay dele existe no nosso; trocar o padrão seria trocar o produto,
não alinhar a pilha.

## §1.5 Parágrafo final da Parte 1 — honesto

Somos iguais a ele onde importa: **a tecnologia do olhar é a mesma** —
MediaPipe, os mesmos modelos públicos do Google (o bundle oficial
byte-idêntico ao download do Google), um rosto, CPU puro, sem trava de
GPU — e **52 dos 72 parâmetros são idênticos**, incluindo todos os que
fazem o olho se mexer (temporização 5–10/3–5 s, pupila, rolagem,
offsets, máscara de 9 pontos, fade, brilhos, contagem de 300 s). A
gravação é o mesmo comando FFmpeg, a persistência guarda as mesmas 4
chaves funcionais, e a janela única tem as mesmas funções que a tela
principal dele. Divergimos por motivo em três camadas: **a linguagem**
(ele Unity/C#, nós Python — reescrever o programa inteiro em Unity não
existe nesta rodada: todo o código testado, medido e validado em 7
vídeos e 12 versões é Python, e a reescrita jogaria fora um ano de
medição para trocar o invólucro); **a técnica** (ele só tem overlay AR,
nós temos warp + geométrico + overlay — o overlay dele existe no nosso,
mas o nosso padrão é o warp, que corrige mais); e **a câmera virtual**
(a dele é embutida, a nossa hoje depende do OBS — a nossa própria está
pronta no papel e no código, só esperando o Windows do Tony para
compilar e validar). O que a reescrita em Unity mudaria de fato: o
invólucro — motor de render, toolkit de interface, registro da câmera
virtual e o empacotamento dos modelos — e nada no olhar: a detecção
continuaria sendo o mesmo MediaPipe com os mesmos modelos e os mesmos
parâmetros, porque é isso que o programa dele usa por baixo do Unity.
Ela não mudaria um milissegundo da detecção (o gargalo é o modelo, não
a linguagem), não mudaria a qualidade do contato (os parâmetros já são
os dele) e não fecharia nenhum dos itens que só o E7 fecha (p90 ao
vivo, câmera própria validada, escala do centro). Por isso ela não
existe nesta rodada: **o que se iguala é o comportamento, os parâmetros
e a tecnologia do olhar — e isso já está igual**. O que falta alinhar
são os 2 itens da §1.4 (modelos separados e gravação 1920 por padrão) —
ambos em aplicação pela frente C — e o resto é E7.

---

# PARTE 2 — O QUE SERIA PRECISO PARA O NOSSO VIRAR UNITY/C#

Fatos e números, sem inventar nada. Fontes da web pública citadas por
nome e URL; o que foi medido neste servidor está marcado como medido.
Nenhuma estimativa de horas é dada — ninguém fez este porte antes, e
hora inventada não é fato. O tamanho do trabalho está expresso no que
existe para reescrever (linhas, módulos) e no que tem referência no mapa
dele e no que não tem.

## §2.1 Instalar — Unity Editor na versão exata dele (2022.3.62f1)

A versão dele é **Unity 2022.3.62f1** (A2 — `globalgamemanagers` e
`UnityPlayer.dll` trazem a string `2022.3.62f1`). Para usar a mesma
versão, o caminho oficial é (docs Unity, "Install Unity using installer
files", docs.unity3d.com/2022.3/Documentation/Manual/install-unity-with-installers.html;
suporte Unity, "How do I download Unity?", support.unity.com):

1. Criar uma **Unity ID** (conta em login.unity.com) — obrigatória;
   sem conta não há download nem ativação de licença.
2. Baixar e instalar o **Unity Hub** (unity3d.com/get-unity/download) —
   o Hub gerencia as versões do Editor e os módulos.
3. No Hub: Installs → Install Editor → aba **Archive** → 2022.3.62f1
   (versões de arquivo não aparecem na lista principal; é preciso
   procurar no arquivo).
4. Na tela de módulos, marcar **Windows Build Support (Mono)** — o
   build dele é Mono (A2: existe `Assembly-CSharp.dll`, não é IL2CPP),
   então o módulo Mono é o correspondente; o módulo IL2CPP é outro
   backend, não o dele.
5. **Ativar a licença** no Hub (sem licença ativada o Editor não abre
   projeto).

**Tamanhos (ordens de grandeza, fontes públicas — variam por versão e
por módulos):** o Editor tem download de **cerca de 3–5 GB** (guia de
instalação no Ubuntu, oneuptime.com); instalado, o núcleo do Editor
ocupa **4–6 GB** e o módulo Windows Build Support (IL2CPP) cerca de
**400 MB** (docs.57studios.net); uma instalação típica com o módulo
Windows fica em torno de **~7 GB**, e um relato de instalação com
Editor + módulo Windows mediu **cerca de 10 GB** em disco
(vervecode.dev, Unity 7 alpha — outra versão, só como ordem de
grandeza). Ou seja: baixar alguns GB e reservar **~7–10 GB de disco**.

**Licença (página oficial de preços da Unity, unity.com, e suporte
Unity):** **Unity Personal é grátis** para quem tem receita e
financiamento (Total Finances) abaixo de **US$ 200.000 nos últimos
12 meses**; acima disso é obrigatório o Unity Pro — **US$ 210 por
assento por mês** (ou US$ 2.310 por assento por ano). A página de
preços diz que o Personal é "for gaming and entertainment applications
only" (só para jogos e entretenimento) e que o plano **Industry é
obrigatório para aplicações fora de jogos/entretenimento quando as
finanças passam de US$ 1.000.000**. O nosso programa é um utilitário
de vídeo para desktop, não um jogo — a US$ 0 de receita o Personal é
o plano aplicável, mas o enquadramento exato de um utilitário não-jogo
é uma questão dos termos da Unity, não decidida aqui. A Runtime Fee
(cobrança por instalação) foi **cancelada em 12 de setembro de 2024** —
não existe mais. Diferença prática do Personal na linha 2022 LTS: o
**splash "Made with Unity" não pode ser desativado** (o splash
opcional para o Personal só chegou no Unity 6) — o programa dele tem
splash próprio de 2,5 s (A72, GO 372); um build Personal em 2022.3
mostraria o splash da Unity antes do nosso.

**Requisitos do sistema do Editor 2022.3** (docs.unity3d.com/2022.3/
Documentation/Manual/system-requirements.html): no Linux, o Editor é
suportado **só no Ubuntu 20.04 e 18.04**; exige GPU com **OpenGL 3.2+
ou Vulkan** (Nvidia/AMD), ambiente GNOME sobre X11, driver oficial
Nvidia ou Mesa AMD; **8 GB de RAM recomendados** no mínimo.

## §2.2 O que existe NESTE servidor — medido em 2026-12-05

| Item | Medido aqui | Consequência |
|---|---|---|
| SO | **Ubuntu 24.04.5 LTS**, kernel 7.0.0-44-generic, x86_64 (`uname -a`, `/etc/os-release`) | **Fora da lista suportada** do Unity 2022.3 (só 20.04/18.04). Instalar seria por conta e risco, sem suporte. |
| RAM | **7,7 GiB** total; 7,0 GiB em uso; **740 MiB livres** (`free -h`) | **Abaixo dos 8 GB recomendados** — o Editor nem abre com folga; o PC já está com swap em uso (465 MiB). |
| CPU | 4 núcleos visíveis (`nproc`), célula com **1,5 CPU compartilhada** | Compilação e importação de projeto seriam lentas; o nosso harness já mede p90 estourado aqui por contenção. |
| Disco | **145 GB livres** em `/home` (`df -h`) | Espaço **não** é o problema: os ~7–10 GB do Editor cabem. |
| GPU | **Nenhuma**: sem `/dev/dri`; `lspci` nem existe | O Editor exige GPU OpenGL 3.2+/Vulkan — **não abre a interface** aqui. No máximo rodaria em batchmode, sem renderizar nada, sem garantia. |
| Webcam | **Nenhuma**: sem `/dev/video*` | Nenhum teste ao vivo é possível aqui (já é a regra A16). |
| Tela | `DISPLAY` vazio; só **Xvfb** (usado pelo nosso harness) | Sem monitor real; o Editor precisaria de X virtual, sem aceleração. |
| Ferramentas | **mono 6.8.0.105** presente; **gcc/g++** presentes; **NÃO há** Unity Hub, Unity Editor, dotnet SDK, msbuild/csc, Visual Studio, **Bazel, Docker, NuGet** (`which` — todos ausentes; nenhum arquivo `*unity*` no sistema fora do workspace) | Nem o Editor nem a cadeia de build do plugin MediaPipe existem aqui; tudo teria de ser instalado do zero. |

**Conclusão da §2.2:** dá para baixar o Hub e o Editor (espaço há),
mas este servidor **não é um ambiente de desenvolvimento Unity
viável**: SO fora do suportado, RAM abaixo do mínimo, sem GPU (o
Editor não abre a interface), sem webcam, sem nenhuma ferramenta da
cadeia (Bazel/Docker para o plugin, .NET para compilar C# fora do
Editor). O trabalho de Unity teria de acontecer no Windows do Tony —
ou numa máquina nova — e não aqui.

## §2.3 Reconstruir — escopo por área

O programa a reescrever tem **4.005 linhas** (`contato_visual.py`
3.081 + `janela_controle.py` 924) e **71 definições** (funções e
classes). Não existe conversor automático Python → C# que preserve
comportamento — é reescrita, não tradução. Por área:

| Área | Nosso hoje | Referência no mapa dele | O que teria de ser escrito do zero / risco |
|---|---|---|---|
| Detector (MediaPipe) | Classe `Rosto` (CV 576–620) + `mediapipe` 0.10.32 | **Existe**: grafos `iris_tracking_cpu.pbtxt` (A10), soluções `FaceDetection/FaceMesh/IrisTracking` (A10), modelos A32 | Instalar o **MediaPipeUnityPlugin** (homuler, Unity ≥ 2022.3): pacote pré-compilado (`MediaPipeUnityPlugin-all.zip`) ou compilar as bibliotecas nativas do zero — precisa **Python ≥ 3.9, Bazel (4.2.1 testado / 5.2.0), GCC ≥ 8, NuGet**; o build para Windows exige **Docker com containers Windows ou Windows 10 + MSVC**; modo GPU **não suportado** no Windows/macOS (wiki de instalação do plugin, github.com/homuler/MediaPipeUnityPlugin). O `mediapipe_c.dll` dele (12.825.600 B, A3) é a biblioteca nativa desse plugin — mas é **proprietária no pacote dele: não pode ser reutilizada**, tem de vir do plugin público. |
| Núcleo de correção (overlay) | `_desenhar_overlay` (CV 1716), `Corretor` (CV 920), 71 defs | **Existe, completo**: camadas A12, offsets A41/A42/A45, máscara A47, fade A60, pupila A37, `expandEyes` §5.2 | Reescrever a lógica em C# (MonoBehaviours + classes). A cena dele é binária (`level0`) — a lógica tem de ser recriada a partir do mapa, não copiada. Escopo médio, referência total. |
| Núcleo de correção (warp + geométrico) | `rodar_warp`/`deformar` (CV 879–902), `_girar_geometrico` (CV 1980), `warp.onnx` | **NÃO existe nele** (A15: nenhum warp, nenhum modelo generativo) | **O maior risco do porte.** O warp é nosso, sem referência no mapa dele. Em Unity, o `warp.onnx` precisaria de um runtime ONNX dentro do Unity (pacote ONNX Runtime via NuGet/plugin, ou Barracuda com importação ONNX — com limitações de operadores; o modelo usa opset 17 e saída de fluxo). Compatibilidade **não garantida** — teria de ser provada com teste antes de qualquer decisão. O geométrico é portável (só matemática + desenho), mas também sem referência nele. |
| Interface | `janela_controle.py` 924 linhas, **15 seções** | **Existe como referência**: layout mapeado em `LAYOUT_AICONTACT.md`, telas A72, painéis A72 | Recriar a cena Unity (Canvas uGUI) do zero a partir do mapa — a cena dele é dado binário, não fonte. Sliders, botões, prévia (RenderTexture), tela dividida, contorno. Escopo grande, referência total. |
| Câmera virtual | `abrir_virtual` (CV 2069–2110) + pyvirtualcam | **Existe como referência, não como peça**: UnityCam DirectShow (A23) — o DLL dele é proprietário, **não reutilizável** | Usar o **UnityCapture (MIT)**, já pesquisado e com patch pronto em `camera-virtual/` — mas em C# seria preciso escrever a interop com o plugin nativo (o pyvirtualcam não existe em C#). Compilar e registrar a DLL só no Windows, com admin. |
| Gravação | `GravadorSessao` (CV 2182, ~180 linhas: thread + fila + FFmpeg + mux) | **Existe**: comando FFmpeg exato no log do dev (A5/A61) | Reescrever em C# (`System.Diagnostics.Process` + threads + fila). Empacotar um FFmpeg público (o `ffmpeg.exe` dele é do RockVR, dentro do pacote proprietário — não reutilizável). Escopo médio. |
| Config / persistência | `config.json` + `PADRAO` (CV 242–402) | **Existe**: PlayerPrefs, 8 chaves (A68) | Trivial em Unity (`PlayerPrefs`) — as 4 chaves funcionais já têm os mesmos valores. |
| Temporização / loop | Loop `time.monotonic()` + `rng` (CV 1105–1106) | **Existe**: corrotinas `EyeContactTiming`, `PupilDilation`, `FadeFilter`, `CountdownCoroutine` (A39/A37/A60/A73) | Mapeia 1:1 para corrotinas Unity — é o padrão dele. Escopo pequeno. |
| Build / distribuição | `instalar.bat` + `requirements.txt` (5 pacotes) + `verificar.py` | **Não existe nem nele**: sem instalador no pacote (A4) | Criar o projeto Unity, cena, `StreamingAssets` com os 3 modelos, pipeline de build em batchmode com Windows Build Support (Mono) e uma forma de distribuir (zip ou instalador — a decidir; ele distribui por zip do Dropbox). |

**O que o Unity daria de volta (honesto):** um único `.exe` + pasta
`Data` em vez de Python + venv + `instalar.bat`; câmera virtual
embutida (sem depender do OBS — fecha o PIOR da auditoria, A23); a
mesma interface gráfica dele (uGUI) em vez de tkinter; e a distribuição
por zip, como ele faz. Nada disso muda o olhar — muda o invólucro.

## §2.4 O que dá para fazer NESTE servidor e o que NÃO dá

**Dá (neste servidor):**
- Baixar o Unity Hub e o Editor 2022.3.62f1 (espaço em disco há: 145 GB
  livres) e criar o projeto Unity com os scripts C# — escrever código
  não precisa de GPU.
- Em tese, **compilar o player Windows a partir do Editor Linux**:
  o Unity permite escolher o alvo Windows em qualquer Editor com o
  módulo Windows Build Support instalado (`BuildTarget.StandaloneWindows64`;
  docs Unity, "Publishing Builds": "you can build standalone
  applications for Windows, Mac and Linux... choosing the build target").
  Com o backend Mono (o dele), não é preciso Visual Studio para o
  build do player.

**NÃO dá (neste servidor):**
- Abrir o Editor com interface: sem GPU e sem DISPLAY real (só Xvfb,
  sem aceleração) — e o SO (Ubuntu 24.04) nem está na lista suportada.
- Rodar ou testar o `.exe` Windows gerado: não há Windows aqui.
- Testar com webcam: não há `/dev/video` (regra A16, como sempre).
- Medir p90/latência ou validar o comportamento ao vivo: impossível
  sem câmera, sem Windows e sem GPU.
- Validar a câmera virtual DirectShow: ela só existe e só se registra
  no Windows, com admin.
- Compilar o plugin MediaPipe para Windows: exige Docker com
  containers Windows ou uma máquina Windows com MSVC — nenhum dos dois
  existe aqui (nem Docker, nem Bazel, nem NuGet instalados).
- Compilar o plugin MediaPipe para Linux no Editor: exigiria Bazel +
  Docker, ausentes; e o resultado nem seria o alvo (o alvo é Windows).

**Ou seja:** neste servidor, no máximo se escreve código C# e se tenta
um build cego do player Windows. Todo teste real — abrir o programa,
ver a prévia, medir o p90, validar a câmera virtual, testar na reunião —
exigiria o PC do Tony (Windows 10/11) e recomeçaria do zero, sem o
harness Python que já existe.

## §2.5 O que se PERDE se recomeçar

| O que existe hoje (Python, v1.2) | Tamanho / medida | Perde-se? |
|---|---|---|
| Programa `contato_visual.py` + `janela_controle.py` | **4.005 linhas**, 71 defs/classes | **Sim** — reescrita total em C# |
| Harnesses de teste (`testar_v05.py` … `testar_v13_buracos.py`, `testar_v*_testes.py`) | **8.914 linhas** | **Sim** — o harness é Python + OpenCV; em Unity teria de ser refeito (testes de cena/PlayMode ou harness externo) |
| Relatórios de teste por versão | **8 relatórios** (`RELATORIO_TESTE05.md` … `TESTE12.md`) + JSONs de resultados | **Sim, como evidência** — as medições valem para o programa Python; o programa Unity teria de ser medido de novo, vídeo por vídeo |
| Testes unitários | v1.0 **35/35**, v1.1 **33/33**, v1.2 **26/26** passando | **Sim** — refeitos em C# (ou perdidos) |
| Medições nos 7 vídeos (v0.5–v1.2) | Corrigindo % por vídeo/modo, diff, ms/quadro, p90 (ex.: p90 janela única 36,84–46,76 ms nesta VM) | **Sim** — tudo a remediar no Unity |
| `INSTALACAO.md` (procedência verificada dos modelos) | face_landmarker.task byte-idêntico ao Google; warp.onnx Icontact MIT | **Não** — a procedência continua válida; o documento teria de ser reescrito para o instalador Unity |
| Pacote `camera-virtual/` (UnityCapture MIT, CLSIDs próprios, patch) | Pronto, não compilado | **Não** — a pesquisa e o patch servem ao Unity também (o filtro é o mesmo); só a chamada muda (interop C# em vez de pyvirtualcam) |
| Teste ao vivo E7 (`ROTEIRO_E7.md`, `medir_e7.py` 234 linhas, `rodar_e7.bat`) | Preparado para o Python | **Sim** — o roteiro e o medidor são Python; um E7 para Unity teria de ser escrito |
| História | v0.3.1 (Tony, 2026-12-04) → v1.2 (2026-12-05): **12 versões em 2 dias** de trabalho contínuo | **Sim** — cada decisão de parâmetro tem um experimento medido atrás (E-V10-x, E-V11-x, E-V12-x); recomeçar é refazer as decisões sem a memória das medições (o mapa sobrevive, as medições não) |
| O mapa (75 itens A1–A75, 72 parâmetros, CHECKLIST) | Documentação | **Não** — o mapa é tecnologia-agnóstico e continua sendo a referência; é o que torna o porte possível |
| Modelos públicos (face_landmarker.task, warp.onnx) | Arquivos + origem | **Não** — os mesmos arquivos serviriam (o warp.onnx, com a ressalva de runtime da §2.3) |

**Resumo da perda:** o código (4.005 linhas), os testes (8.914 linhas),
todas as medições e o E7 preparado. O que sobrevive é o mapa e os
modelos. E há um agravante: o modo warp e as proteções só nossas
(reflexo, oclusão, claro automático em luz fraca) **não têm
correspondente no mapa dele** — em Unity eles teriam de ser
re-derivados do Python, não copiados de uma referência.

---

# PARTE 3 — A RESPOSTA: POR QUE PYTHON?

A pergunta do Silvio (~15:58): por que usamos Python, se ele usa
Unity/C# — tendo a mesma base, não deveríamos seguir o mesmo caminho e
fazer igual? A resposta, frase por frase, com os fatos que sustentam
cada uma:

## §3.1 Porque o programa original do Tony já era Python

O ponto de partida não foi uma escolha nossa contra o Unity — foi uma
herança. O programa que continuamos, **projeto-contato-visual v0.3.1**,
já era Python quando o Tony o criou (repositório
`tonnyrox/Nvidia_Broadcast_XingLing`, commit `3f1e7f4`, "Adiciona
projeto Contato Visual v0.3.1" — `INSTALACAO.md` §6 registra que os
dois modelos já estavam no repositório desde esse commit). As versões
v0.4 até v1.2 foram construídas **sobre essa base**, versão por versão,
sem trocar de linguagem no meio — trocar a linguagem no meio do
trabalho seria jogar fora a base e recomeçar, e nada no mapa dele
pedia isso: o mapa dele descreve funções e parâmetros, não a
linguagem em que as funções foram escritas.

## §3.2 Porque Python roda o MediaPipe na CPU no PC do Tony, sem placa de vídeo

O requisito do projeto (PLANO_MESTRE) é: CPU, < 33 ms/quadro, no PC do
Tony (Xeon E5-2630 v3, 16 GB, RX 580, Windows 10/11), sem RTX e sem
NPU. O Python cumpre isso com **5 pacotes pinados** (`requirements.txt`:
mediapipe 0.10.32, onnxruntime 1.32.0, numpy 2.5.5,
opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0), instalados por um
`instalar.bat` e verificados por um `verificar.py` que prova o PC em
minutos — sem conta, sem licença, sem baixar um editor de gigabytes
(`INSTALACAO.md` §§1–4). O processador precisa ter AVX2 (os Xeon E5 v3
têm) e só isso: a placa de vídeo não é exigida. E funciona: o harness
mede o loop sem janela em **7,8–14,0 ms/quadro** em todos os modos
(auditoria v2 §4.1) — a detecção MediaPipe em CPU, em Python, já está
dentro do orçamento; o que estoura o p90 aqui é a janela (Tk + Xvfb
nesta VM de 1,5 CPU), não o Python nem o MediaPipe.

## §3.3 Porque o motor do contato ocular é o MESMO nos dois — a linguagem é só a embalagem

Este é o ponto central, e é o que a Parte 1 prova:

- **O mesmo núcleo C++ por baixo.** O programa dele chama o MediaPipe
  através do plugin Unity (`Mediapipe.Runtime.dll` + `mediapipe_c.dll`,
  A3); o nosso chama o MediaPipe através do pacote Python
  (`mediapipe==0.10.32`). Nos dois casos, o que executa a detecção é o
  **mesmo núcleo C++ do MediaPipe** — C# e Python são só as duas
  amarras (bindings) em volta dele. Os grafos executados são os grafos
  públicos do MediaPipe (`iris_tracking_cpu.pbtxt`, A10) e os modelos
  são os da mesma família pública do Google (A11, A32; §1.2).
- **Os mesmos parâmetros, medidos.** 52 dos 72 parâmetros são
  idênticos (§1.2, evidência 4) — temporização, pupila, rolagem,
  offsets, máscara, fade, brilhos, contagem. Se o motor fosse outro,
  os parâmetros não bateriam um por um.
- **A mesma ausência de trava.** Nenhum dos dois verifica GPU (A16) —
  o dele roda em "quase qualquer computador da última década" e o nosso
  roda no Xeon do Tony. A trava RTX era do Broadcast, não do contato
  ocular em si.

Ou seja: "mesma tecnologia" tem dois sentidos, e é preciso separá-los
para decidir. **(a) Mesmo motor do olhar — já é verdade**: MediaPipe,
mesmos modelos, mesmos parâmetros, CPU. **(b) Mesmo invólucro do
aplicativo — Unity/C# em vez de Python — ainda não é verdade**, e é
isso que a Parte 2 precifica: editor de ~3–5 GB para baixar e ~7–10 GB
em disco, conta Unity ID + licença Personal (grátis abaixo de
US$ 200 mil), reescrita de 4.005 linhas de programa + 8.914 linhas de
testes, todas as medições refeitas, e nenhum teste possível neste
servidor (sem Windows, sem GPU, sem webcam) — o trabalho real só
existiria no PC do Tony.

## §3.4 O que o Python nos custa — honesto, sem esconder

- **Câmera virtual dependente do OBS** (auditoria: PIOR, A23). É o
  único ponto em que o nosso é measuravelmente pior que o dele — e a
  correção já está preparada (pacote `camera-virtual/`, UnityCapture
  MIT), só esperando o E7. Em Unity, a câmera embutida viria junto com
  o porte.
- **Sem `.exe` único.** Distribuir o nosso é Python + venv +
  `instalar.bat`, não um zip com executável como ele faz. Funciona
  (INSTALACAO.md prova), mas é mais passo a passo.
- **Interface tkinter em vez de Unity.** A janela única tem as mesmas
  funções que a tela dele (24 IGUAL em 33 linhas, A72), mas não é o
  mesmo acabamento gráfico — o que a ordem de UI (~03:32) já mandou
  aproximar: "deixar o nosso layout perto do dele, porque é bonito".

Nada disso toca no olhar. E nada disso se resolve trocando de linguagem
sem pagar o preço da Parte 2.

## §3.5 A decisão — para o Silvio

Os fatos estão na mesa:

| Opção | O que se ganha | O que se paga | Quando fica pronto |
|---|---|---|---|
| **Continuar no Python** (recomendação desta avaliação) | O programa v1.2 verificado, as medições, o E7 preparado; frente C fecha os 8 DIFERENTE e a camada 3/6 vira MESMA; a câmera própria entra depois do E7 | Continuar com OBS até o E7; interface tkinter; distribuição por instalador | v1.3 nesta rodada; câmera própria pós-E7 |
| **Recomeçar em Unity/C#** | `.exe` único, câmera virtual embutida, mesma interface gráfica dele, mesma linguagem dele | Reescrever 4.005 linhas + 8.914 de testes; refazer todas as medições; instalar Editor (~7–10 GB) + conta + licença; provar o runtime ONNX do warp (sem referência no mapa); todo teste real só no PC do Tony | Não há data — o trabalho nem começou e não pode começar neste servidor |

A avaliação não começou nenhuma reescrita e não parou nenhuma correção
do Python. A decisão é do Silvio: **continuar no Python ou recomeçar
em Unity/C#** — e, se for recomeçar, o ponto de partida é o mapa
(75 itens, 72 parâmetros), que sobrevive à troca de linguagem, e o
primeiro passo provado teria de ser o runtime do `warp.onnx` dentro do
Unity (§2.3), antes de qualquer outra linha.
