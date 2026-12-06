# RELATÓRIO DE PASSAGEM — Rodada de qualidade v1.3 (R-C10)

**Data:** 2026-12-05 ~16:09 · **Rodada:** R-C10 (qualidade v1.3) · **Estado: CONCLUÍDA COMO REDIRECIONAMENTO — não como v1.3 entregue.**

**Este não é o relatório de uma versão.** Não existe v1.3 do Python.
A rodada virou especificação: por decisão do Silvio (2026-12-05
~16:07), o nosso vai para a MESMA tecnologia dele — C# Unity — e o
programa novo será outra rodada, com outro coordenador (teste-03,
`PLANO_DESENVOLVIMENTO.md`). O que esta rodada entrega é o fechamento
limpo do Python v1.2 (congelado como referência medida) + a
especificação completa que o programa novo em C# vai seguir.

**Nada de GitHub nesta rodada. Nada copiado dele (A8). Nada de
pagamento. Nenhum arquivo de código foi editado por esta frente.**

## §0 Resumo

| Frente | Entrega | Números |
|---|---|---|
| V — verificação end-to-end | `indicadores/BURACOS_V12.md` + driver `testar_v13_buracos.py` | **18 buracos B1–B18**: 2 QUEBRA, 4 DEGRADA, 8 COSMÉTICO, 4 NÃO TESTÁVEL AQUI |
| P — paridade v2 | `indicadores/AUDITORIA_PARIDADE_V2.md` | 72 params: **52 IGUAL / 8 DIFERENTE / 0 FALTA / 1 DESCONHECIDO / 11 N/A**; A1–A75: 33 IGUAL / 3 DIFERENTE / 0 FALTA / 1 PIOR / 38 N/A; A72: 24 IGUAL / 1 DIFERENTE / 1 PIOR / 7 fora |
| A — agenda | `indicadores/AGENDA_V13.md` | 21 linhas abertas = **16 itens únicos**: 4 FAZÍVEL AQUI, 3 SÓ E7, 2 FECHADO COM MOTIVO, 7 PAUSADO |
| S — pilha/tecnologia | `indicadores/PILHA_TECNOLOGIA.md` | 9 camadas: 4 MESMA, 3 DIVERGENTE COM MOTIVO, 2 PARA ALINHAR; decisão do Silvio: recomeçar em Unity/C# |
| D — fechamento (esta frente) | Este relatório + LISTA/ROTEIRO/CHECKLIST atualizados | Python v1.2 **CONGELADO** (diff zero, md5 conferido); especificação C# na §4 |

**O que mudou no meio da rodada (ordem do Silvio, ~15:47 → ~16:07):**
às ~15:47 ele mandou corrigir os 8 DIFERENTE no Python ("no diferente,
está diferente, está errado") e às ~15:55/~15:58 mandou usar a mesma
tecnologia dele — a frente C começou a correção e a frente S avaliou o
porte. Às ~16:07 ele decidiu: **refazer o programa do começo, do zero,
em C# Unity, com tudo igual ao dele** (funções, layout, botões e
posições dos botões, informações — só o nosso código será um pouco
diferente, para não ser 100% o código dele). A frente C foi **parada
antes de terminar e NÃO alterou o código** (ver §7): o Python fica em
v1.2, congelado, como referência medida — e os 8 DIFERENTE, em vez de
corrigidos no Python, viram a base da especificação do C# (§4), onde
entram iguais desde o começo.

**Ressalvas honestas que a decisão não apaga (medidas, não opiniões):**
4 dos 8 DIFERENTE já tinham sido investigados na v1.0 e NÃO adotados
com número (a métrica do olho aberto dele erra 9–12% dos quadros com o
olho aberto; 1080p já passa de 33 ms em luz fraca; a gravação 1920
estourou o p90 de 37→73 ms; separar os modelos só reembalaria os
mesmos bytes). A ordem é aplicar os valores exatos dele no C# desde o
começo — e medir lá; se algum piorar o medido, os números vão para o
relatório da rodada do C# para o Silvio decidir, sem reverter
unilateralmente. O mesmo vale para os buracos B1–B18: eles são defeitos
do Python congelado, não do C# — mas o C# tem que nascer sem eles
(§2, última linha de cada buraco, diz o que o novo programa precisa
garantir).

## §1 O que foi verificado (frentes V/P/A/S)

### Frente V — verificação end-to-end do v1.2 (`BURACOS_V12.md`)

- Programa rodado **de verdade** (`main()`), janela única aberta, sob
  Xvfb, `.venv` pinado (Python 3.12.3, mediapipe 0.10.32, cv2 5.1.0,
  pyvirtualcam 0.15.0).
- **~30 controles** da janela testados (checkboxes, rádios, sliders,
  menus, spins, botões, rótulos); **22 teclas** de atalho (G V I D X N
  E T B A H O L M C K S + − R Q Esc); **7 vídeos × 3 modos = 21
  segmentos** (~120 quadros cada); **11 cenários + 1 avulso (Esc)**.
- Evidência: **16 JSONs** `indicadores/resultados_v13_*.json` +
  **74 PNGs** em `quadros_v13/` + 2 gravações de teste
  (`~/Videos/ContatoVisual/Gravacoes/2026-12-05-18-06-36-L8W9B.mp4`
  e `...-18-11-07-YVK9R.mp4`).
- Números (§2 do BURACOS_V12.md): corrigindo warp v02/v04/v05 100%,
  v06 65,3% (fatia escura), v03/v07 0%; overlay 100% nos frontais
  (janela curta — a temporização 5–10/3–5 s não cabe em ~120 quadros;
  os números do harness de 300 quadros continuam valendo); **p90 com
  a janela aberta acima de 33 ms em 4 de 7 vídeos** (v02 37–46 ms,
  v04 37–44 ms, v05 32–44 ms, v06 38–43 ms) — mesmo quadro da v1.2.
- O que funciona (não mexer sem motivo — §4 do BURACOS_V12.md):
  janela única abre e mostra o estado; todos os controles chegam ao
  `cfg`; calibração (botão e tecla C, `[-5,01, -3,26]`); gravação
  (botão e R, 120/120 quadros, 0 descartes); contagem 5:00 com corte
  (teste acelerado, 8 s); fonte arquivo com loop; proteções no estado;
  teclas C, K, L, M, E, R, S, Q, Esc funcionam.

### Frente P — auditoria de paridade v2 (`AUDITORIA_PARIDADE_V2.md`, 599 linhas)

- Método: os 75 itens A1–A75 + os 72 parâmetros da auditoria v1
  conferidos contra o código v1.2 lido de verdade
  (`contato_visual.py`, 3081 linhas; `janela_controle.py`, 924 linhas).
  Nada editado no programa; nada de pagamento; nada copiado dele.
- **72 parâmetros: 52 IGUAL / 8 DIFERENTE / 0 FALTA / 1 DESCONHECIDO
  / 11 N/A.** Os 8 DIFERENTE: olho aberto, centragem −3, RGB das
  lentes, resoluções, gravação padrão, embalagem dos modelos (×3).
- **A1–A75: 33 IGUAL / 3 DIFERENTE (A32 embalagem, A43 olho aberto,
  A44 centro) / 0 FALTA / 1 PIOR (A23 câmera virtual depende do OBS)
  / 38 N/A.** Nada regrediu em relação à v1.
- **Paridade A72 (6 telas + 27 recursos): 24 IGUAL + 1 DIFERENTE
  (lentes RGB) + 1 PIOR (OBS) = 26 presentes, 7 fora** (4 telas de
  pagamento + logout/login + botão do site + debug).
- **2 DESCONHECIDOS FECHADOS nesta auditoria (§5.1 e §5.2):** RGB
  exato das 4 lentes (anel marrom `#B46323`, verde `#B0B88F`, azul
  `#B1C2D2`, cinza `#9CACAF` — amostragem em memória de
  `sharedassets0.assets`, nenhuma imagem salva) e o `expandEyes`
  (não é multiplicador: **aditivo** — esclera +0,25 x / +0,40 y,
  delineador/máscara +2,0 de offset; a íris não muda de tamanho).
- **1 DESCONHECIDO ABERTO (§5.3):** escala do `distanceBuffer = 15`
  (unidades Unity → px) — só fecha com teste ao vivo.

### Frente A — agenda (`AGENDA_V13.md`)

- **21 linhas abertas na LISTA = 16 itens únicos** (o E7 aparece em
  6 linhas e é um item só): **4 FAZÍVEL AQUI** (atualizar a linha do
  v06 em `TESTE_VIDEOS.md`; harness com `Rosto()` novo por vídeo;
  harness: duas taxas de detecção; `medir_e7.py`: flags de prévia),
  **3 SÓ E7** (E7; câmera própria; gravação 1920), **2 FECHADO COM
  MOTIVO** (linhas obsoletas `[N] E1–E6` e `[N] v1.0 — Auditoria` —
  baixadas nesta frente D, ver §8), **7 PAUSADO** (pesquisa no
  Broadcast, ordem do Silvio 2026-12-05 ~03:00).
- §2 detalha os dois [N] da v1.3 (harness: duas taxas — cobertura com
  reuso vs taxa direta; `medir_e7.py`: flags `--previa-largura` /
  `--previa-intervalo-ms`).
- §3: balanço do §5 do RELATORIO_TESTE09.md — **12 de 13 fechados
  aqui**, 1 aberto (só E7: as 3 corridas no PC do Tony).
- §4: preparação do E7 — roteiro, `medir_e7.py`, `rodar_e7.bat`,
  pacote `camera-virtual/` e INSTALACAO.md prontos; **11 itens de
  preparação faltando** (§4.2: flags de prévia, `--largura/--altura`,
  ligar `gravacao_1920` na fase 2, JSON sem registrar a configuração,
  fase 2 sem detecção/corrigindo, `rodar_e7.bat` sem `--camera`,
  `.venv` fora de `teste-02/`, sem `config.json`, OBS não instalado
  aqui, roteiro desatualizado em 3 pontos, câmera própria toda por
  fazer no PC do Tony).

### Frente S — pilha/tecnologia (`PILHA_TECNOLOGIA.md`)

- **9 camadas lado a lado: 4 MESMA** (MediaPipe, interface em função,
  persistência em função, loop/temporização), **3 DIVERGENTE COM
  MOTIVO** (linguagem Python vs Unity/C#, técnica warp+geométrico+overlay
  vs só overlay, câmera virtual OBS vs embutida), **2 PARA ALINHAR**
  (modelos separados ×3; gravação 1920 por padrão).
- **A tecnologia do olhar é a mesma:** MediaPipe, mesmos modelos
  públicos do Google (bundle byte-idêntico ao download oficial),
  um rosto, CPU puro, sem trava de GPU — 52 dos 72 parâmetros
  idênticos.
- **O que o porte exigiria (fatos, sem estimativa de horas):**
  Unity **2022.3.62f1** (Mono) + Unity ID + Hub + módulo Windows
  Build Support (Mono) + licença Personal (grátis abaixo de
  US$ 200 mil/12 meses); Editor ~3–5 GB de download, ~7–10 GB em
  disco; MediaPipeUnityPlugin (homuler) — compilar o plugin para
  Windows exige Docker com containers Windows ou Windows + MSVC;
  reescrever **4.005 linhas** de programa + **8.914 linhas** de
  testes; refazer todas as medições; o maior risco é o `warp.onnx`
  (sem referência no mapa dele — runtime ONNX dentro do Unity não
  garantido, a provar antes de qualquer decisão).
- **Este servidor não é ambiente Unity viável:** Ubuntu 24.04.5
  (fora da lista suportada 20.04/18.04), 7,7 GiB de RAM (abaixo dos
  8 GB recomendados), sem GPU, sem webcam, sem Unity Hub/Editor/
  dotnet/Bazel/Docker/NuGet. O trabalho de Unity só existe no
  Windows do Tony — ou numa máquina nova.
- **O que se perde recomeçando:** o código, os testes, todas as
  medições e o E7 preparado. **O que sobrevive:** o mapa (75 itens,
  72 parâmetros), os modelos e o pacote `camera-virtual/`.

## §2 A lista de buracos do Python B1–B18 (com severidade e evidência)

Detalhe completo em `indicadores/BURACOS_V12.md` (§3). Resumo:

| # | Severidade | Buraco | Evidência (resumo) |
|---|---|---|---|
| B1 | **QUEBRA** | `--duas-janelas` trava o programa (deadlock do detector) | `timeout 30` → exit 124; thread parada em `detect_for_video` esperando um futuro; sem a janela Tk o modo antigo funciona (OK em 6,2 s). Caveat: observado sob Xvfb/Linux; confirmar no Windows (E7). |
| B2 | **QUEBRA** | Teclas de atalho revertidas pela janela no modo padrão | G V I D X N T B A H O + − mudam o `cfg` e a janela desfaz no quadro seguinte (`aplicar_ui`); a tecla imprime a confirmação mas o efeito dura 1 quadro. Funcionam: C K L M E R S Q Esc. |
| B3 | **DEGRADA** | Contagem 5:00 salta segundos inteiros ao religar o contato | 299,019 → off 5 s → on → **293,910** (salto de 5,11 s num quadro); `dt` sem teto em `corrigir()`; junto saltam `tempo_estado` e a respiração da pupila. |
| B4 | **DEGRADA** | p90 com a janela única acima de 33 ms em 4 de 7 vídeos | v02 37–46 ms, v04 37–44 ms, v05 32–44 ms, v06 38–43 ms; contingência existe mas vem desligada por padrão. |
| B5 | **DEGRADA** | Troca de fonte que falha tenta reabrir a câmera a cada quadro (e a janela mente sobre a fonte) | 12× em ~12 quadros `WARNING camera 1 nao abriu`; rótulo diz `fonte: webcam` mas a prévia continua o arquivo. |
| B6 | **DEGRADA** | Botão Câmera 1 em modo arquivo reinicia o vídeo do começo | `fonte trocada: arquivo (camera 1)` — reabre o arquivo do quadro 0; a câmera é irrelevante em modo arquivo. |
| B7 | COSMÉTICO | Rótulos "real"/"efeito" da tela dividida cobertos pelo texto de estado | Linha branca existe (97,5% das linhas), mas os rótulos em (8,22)/(328,22) somem sob as linhas de estado. |
| B8 | COSMÉTICO | Menu de perfil em branco na abertura (não mostra o perfil ativo) | `StringVar(value="")`; `rotulos.perfil_var == ""` em todos os snaps, embora o perfil ativo seja `nvidia-20-30`. |
| B9 | COSMÉTICO | Aviso "centralize o rosto" ligado em ~100% dos quadros de 5/7 vídeos | Distância do landmark 195 ao centro 73–142 px vs limite 60 px → `fora_centro_pct = 100%` em v02/v04/v05/v07; v06 (centrado) 0%. |
| B10 | COSMÉTICO | "rosto pequeno" em 100% do v05 enquanto o warp corrige 100% | 122/122 quadros com o aviso e corrigindo 100%, força 0,70 — o aviso dispara enquanto a correção funciona. |
| B11 | COSMÉTICO | Aviso de pouca luz dispara em vídeo normal (v04, luz 0,40–0,42) | Limiar 0,5; luz média simples fica abaixo em cena interna comum; só v06 (0,205) é escuridão de verdade. |
| B12 | COSMÉTICO | Tecla E cicla o estado durante a contagem mesmo com o botão desabilitado | Botão `state=disabled` na contagem, mas E mudou Semi→Full e o rótulo; checkboxes nunca são desabilitados. |
| B13 | COSMÉTICO | Mensagem da câmera virtual engana no Linux | Manda instalar o OBS; no Linux a correção é `modprobe v4l2loopback`, que o próprio erro cita. |
| B14 | NÃO TESTÁVEL AQUI | Troca de câmera 0–3 com webcam de verdade | Sem `/dev/video0`; E7 tem que verificar cada botão, falha única e rótulo. |
| B15 | NÃO TESTÁVEL AQUI | Câmera virtual ao vivo (OBS/UnityCapture) | Sem `v4l2loopback`; E7 (Windows + OBS): Zoom/Teams recebe os quadros; troca de backend reabre sem travar. |
| B16 | NÃO TESTÁVEL AQUI | Fechar a janela pelo X e o diálogo "Abrir arquivo de vídeo..." | Sem gerenciador de janelas sob Xvfb; Q/Esc testados (saem em 0,05 s). |
| B17 | NÃO TESTÁVEL AQUI | Tudo que precisa de webcam real / Windows / GPU (E7) | A16: latência/p90 reais no Xeon, gravação 1920, calibração com pessoa real, oclusão real, piscadas, confirmação de B1 no Windows. |
| B18 | COSMÉTICO | Tecla M (meu modelo) não dá nenhum retorno quando o modelo não existe | `usar_redesenho` alterna, `redesenho` é None, nada é impresso — o usuário aperta M e nada acontece. |

**O que o programa novo em C# precisa garantir desde o começo (lição
dos buracos, não correção do Python):** B1 — um só modo de janela,
sem o modo antigo de duas janelas; B2 — tecla e controle da janela
escrevem no MESMO estado (nunca um desfaz o outro); B3 — `dt` com
teto (ex.: 1/30 s) para a contagem nunca saltar; B4 — medir o p90 com
a janela aberta desde a primeira versão e ligar a contingência quando
estourar; B5/B6 — falha de fonte tenta uma vez e a janela mostra a
fonte REAL; B7/B8 — rótulos e perfil ativo sempre visíveis; B9/B10/B11
— avisos com limiares que distingam problema real de cena normal;
B12 — a trava da contagem vale para botão, tecla E e checkboxes;
B13 — orientação por plataforma; B18 — todo comando dá retorno
visível, mesmo quando não há nada para fazer.

## §3 A pilha comparada (resumo da `PILHA_TECNOLOGIA.md`)

| # | Camada | Dele (AICONTACT v1.0.1) | Nosso Python v1.2 (congelado) | Para o C# |
|---|---|---|---|---|
| 1 | Linguagem / runtime | Unity **2022.3.62f1, Mono**, C# | Python 3.12 + OpenCV, tkinter | **Unity 2022.3.62f1, Mono, C#** — a decisão do Silvio |
| 2 | Biblioteca de visão | MediaPipe via plugin Unity (`Mediapipe.Runtime.dll` + `mediapipe_c.dll`) | MediaPipe Python 0.10.32 | **MediaPipe Unity Plugin** (homuler) — o `mediapipe_c.dll` dele é proprietário, não reutilizável; vem do plugin público |
| 3 | Modelos | 3 TFLite separados, 3.975.097 B | 1 bundle `face_landmarker.task`, 3.758.596 B | **3 separados** (§4.8) |
| 4 | Técnica do contato | Só AR overlay | warp (padrão) + geometric + overlay | Overlay dele como base (§4.2); warp/geométrico sem referência no mapa — o runtime ONNX é o maior risco do porte, a provar antes |
| 5 | Câmera virtual | DirectShow "UnityCam" embutida | pyvirtualcam + OBS (dependência externa) | **Embutida** — UnityCapture (MIT), pacote pronto em `camera-virtual/`, interop C# a escrever |
| 6 | Gravação | FFmpeg embutido, 1920×990 @30 | FFmpeg, padrão 640×480; 1920 como opção | **1920×990 @30 por padrão** (§4.7) |
| 7 | Interface | Unity, janela única, painel Settings | tkinter, janela única, 15 seções | **Unity uGUI, janela única** — layout dele (§4.1) |
| 8 | Persistência | PlayerPrefs, 8 chaves | `config.json` + `PADRAO` | **PlayerPrefs** — as 4 chaves funcionais com os mesmos valores (§4.9) |
| 9 | Loop / temporização | Corrotinas Unity | Loop `time.monotonic()` | **Corrotinas Unity** — mapeia 1:1 (§4.3) |

**A tecnologia do olhar é a mesma nos dois** — MediaPipe, mesmos
modelos públicos do Google, um rosto, CPU puro, sem trava de GPU — e
**52 dos 72 parâmetros são idênticos**. O porte muda o invólucro
(motor de render, toolkit de interface, registro da câmera virtual,
empacotamento dos modelos), não o olhar. Ele não muda um milissegundo
da detecção (o gargalo é o modelo, não a linguagem) e não fecha nenhum
item que só o teste ao vivo fecha.

## §4 A ESPECIFICAÇÃO COMPLETA que o programa novo em C# vai seguir

Fontes (nada inventado — cada valor cita a origem): `LAYOUT_AICONTACT.md`
(layout e telas), `PARAMETROS_VERIFICADOS.md` + `AUDITORIA_PARIDADE_V2.md`
(72 parâmetros), `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` …
`A5.md` (75 itens A1–A75), `BURACOS_V12.md` (o que não repetir),
`PILHA_TECNOLOGIA.md` (o que o porte exige).

Regra geral (Silvio, 2026-12-05): **tudo igual ao dele — funções,
layout, botões e posições dos botões, informações — só o nosso código
será um pouco diferente, para não ser 100% o código dele.** Nada
copiado dele (A8): o programa novo é escrito do zero a partir deste
mapa, com tecnologias abertas sob suas licenças.

### §4.1 Funções — o que o programa faz (A1–A75, 33 IGUAL no Python)

- **Contato ocular por AR overlay** (A12): desenhar esclera, íris
  superior/inferior, sombra, delineador, máscara, pupila, glint e
  lentes 1–4 alinhados aos landmarks da íris — sem deformar pixel
  nenhum. Um rosto só (`num_faces = 1`; "Iris tracking currently only
  handles one [face]", A10). CPU puro; **nenhuma verificação de GPU**
  (A16 — a trava RTX do Broadcast é bloqueio, não necessidade técnica).
- **Detecção:** MediaPipe `FaceDetection` + `FaceMesh` (468 landmarks)
  + `IrisTracking`, grafo `iris_tracking_cpu.pbtxt` (A10); o grafo de
  GPU existe no pacote mas nunca é usado (`_preferableInferenceMode = 1`).
- **Modos de contato:** Semi / No / Full (Semi=0, No=1, Full=2),
  estado inicial Semi (A39/A40/A73).
- **Temporização do contato** (A39): contato **5–10 s** aleatório
  (`Random.Range(5, 11)`), pausa **3–5 s** aleatório
  (`Random.Range(3, 6)`).
- **Pupila** (A37): escala **0,5–1,2×** (respira), passo **0,01 a cada
  0,1 s** (`dilationSpeed = 0,01`), limites aleatórios min 0,5–1,0 /
  max 1,0–1,2.
- **Fade** (A60): alfa linear, passo **0,2 a cada 0,1 s** — 5 passos,
  0,5 s total, RGB preservado, **sem clamp** (vai a 1,2 / −0,2 no
  último passo); fechar o olho some na hora (`Immediately`), perder o
  alinhamento some devagar (`Gradually`), voltar usa o último tipo.
- **Contagem regressiva 5:00** (A73): `countdownTime = 300`, visor
  MM:SS, **com o corte** — no zero chama `CameraEyeContact(1)` =
  NoEyeContact; o botão de estado some durante a contagem (o nosso
  Python desabilitava — no C# é igual ao dele: some).
- **Splash 2,5 s** (A72, GO 372) na abertura.
- **Fonte:** webcam ao vivo (padrão) ou vídeo pré-gravado com o efeito
  aplicado (A72).
- **Câmera virtual embutida** (A23/A24): filtro DirectShow de origem
  (COM, `DllRegisterServer`) — no pacote dele "UnityCam"; no nosso,
  **UnityCapture (MIT)** com CLSIDs próprios e nome "Contato Visual
  Virtual Camera" (pacote pronto em `camera-virtual/`). O app registra
  sozinho; não há instalador no pacote (A4). No Zoom/Teams/Meet o
  usuário escolhe a câmera virtual como câmera.
- **Gravação** (A5/A61/A64): tecla R com a tela principal ativa;
  grava a tela do app **1920×990 @30, COM os olhos AR** (não a webcam
  crua); vídeo `.mp4` H.264 **CRF 18, preset ultrafast, tune
  zerolatency, vflip** + áudio `.wav` f32le 48 kHz estéreo que capta
  **silêncio** (zero `Microphone` no IL — os únicos sons são cliques
  curtos de UI); nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios,
  diferentes para vídeo e áudio); destino
  `%USERPROFILE%\Videos\AICONTACT\Recordings\` (no nosso:
  `Vídeos\ContatoVisual\Gravacoes`); ao parar, mux junta os dois num
  mp4 final com nome novo e os **intermediários são apagados**
  (C-A10).
- **Calibração:** ajustar a luz do ambiente e a posição da câmera
  (nem acima das sobrancelhas, nem abaixo do queixo) — prompts de
  setup e calibração na primeira vez (LAYOUT §1).
- **Proteções nossas que não têm correspondente nele** (vêm do Python,
  não do mapa dele — re-derivar do Python, não copiar de referência):
  proteção de reflexo, guarda de oclusão (dois sinais), claro
  automático em luz fraca, perfil de alcance (nvidia-20-30 etc.),
  força do contato. O warp e o modo geométrico também são nossos
  (A15: ele não tem warp nem modelo generativo) — ver §4.2.

### §4.2 Layout, botões e posições dos botões (`LAYOUT_AICONTACT.md`)

**Uma única janela.** À esquerda, o vídeo ao vivo com os olhos AR.
À direita, o **painel Settings**, na ordem do uso (o fluxo do usuário
é o próprio fluxo da interface):

1. **Abrir e seguir os prompts de setup e calibração** (primeira vez):
   luz do ambiente + posição da câmera.
2. **Painel Settings, na ordem:**
   - **Fonte:** dois ícones no lado direito do painel — **webcam**
     (padrão, selecionado) e **vídeo** (abre um vídeo pré-gravado e
     aplica o efeito nos olhos da pessoa do vídeo).
   - **Cor do olho:** **4 botões em anel** (`irisButtonRings`, 4 GOs
     na cena) — marrom, verde, azul, cinza; cada botão tem um anel
     que marca o selecionado.
   - **Brilho por camada:** **3 sliders manuais** — íris, esclera e
     pupila (`BrightnessSlider`: slider, texto, fundo, trava e alça;
     valores salvos no PlayerPrefs). O usuário ajusta cada um olhando
     a **visão em tela dividida** (split-screen): de um lado o olho
     real, do outro o olho AR, até os dois combinarem.
   - **Aviso de pouca luz:** o `autoBrightness` NÃO ajusta brilho —
     é só um aviso quando a luz média fica abaixo de **0,5 nos
     primeiros 5 segundos** (A38).
   - **Filtro de resolução:** Low 2 MP / Medium 3 MP / High 4 MP
     (§4.6).
   - **Alternar tela dividida:** `splitScreenToggle` (**desligado por
     padrão**, `isSplitScreen = 0`).
   - **Contorno do rosto:** `faceOutlineToggle` + 4 contornos
     (A75; ligado por padrão no build PayPal).
3. **Fora do painel:** mensagem "Face Center Message" quando o rosto
   não está no centro (`faceCenterMessage`, GO 237;
   `distanceBuffer = 15` — §4.10).
4. **Na chamada:** o usuário abre Zoom/Teams/Meet e escolhe a câmera
   virtual como câmera.
5. **Telas de assinatura** (separadas, não são o uso): PayPal, trial
   grátis, compra no app, painel de erro de validação — **FORA** (§5).

Detalhes da cena que confirmam a organização: `_canvas` (GO 1153) e
`_image` (GO 2137) no `AICONTACTManager` (GO 174); `dilationSpeed =
0,01`, `fadeSpeed = 0,2`, estado inicial `SemiEyeContact`;
`Graph Config Button` (GO 583) existe na cena mas não tem handler —
resto sem função (A58) — **não entra**.

**O que é bonito e intuitivo nele (levar para o C#):** um painel só,
à direita, na ordem do uso (fonte → cor do olho → brilho por camada →
resto); cada ajuste tem um controle visível (cor = 4 botões com anel;
brilho = 3 sliders com nome e valor; fonte = 2 ícones); a tela
dividida serve para calibrar (o ajuste é visual, não numérico); o
aviso de pouca luz é só um aviso; o essencial fica fora do painel (o
vídeo ocupa a janela; o painel é só ajuste). **Regra do layout: o
vídeo fica grande e os controles ficam ao lado, um por linha, cada um
com nome e valor visível. Nada escondido em menu, nada que exija
lembrar tecla.**

**O que o Python tinha a mais e o C# mantém como função (sem
correspondente exato nele):** perfil de alcance, força do contato,
proteger reflexo, guarda de oclusão, mostrar/ocultar prévia, sair —
posicionados no mesmo painel, na mesma ordem de uso, sem quebrar a
ordem dele.

### §4.3 Parâmetros — os 52 IGUAL (o que já estava certo no Python e entra igual no C#)

Todos os parâmetros do olhar, medidos na auditoria v2
(`AUDITORIA_PARIDADE_V2.md` §1): temporização 5–10/3–5 s; pupila
0,5–1,2× passo 0,01/0,1 s; rolagem ±20° (volta ±18°, histerese 2°),
fórmula `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168;
`straightFace` por olho (ângulo < 10° → reto, posição = íris real);
`xAxisOffset` = ângulo × 0,25; `yAxisOffset` 8 (cima) / 9 (meio) / 11
(baixo) por terço da tela; máscara de 9 pontos por pálpebra (listas
A47, ponto por ponto); camadas do olho (esclera, íris sup/inf, sombra,
delineador, máscara, pupila, glint, lentes 1–4); fade 0,2/0,1 s sem
clamp; brilhos padrão 0,5/1,0/0,5; `autoBrightness` só aviso nos 5 s
iniciais; contagem 300 s; splash 2,5 s; lente padrão 1 (marrom);
atalhos (X tela dividida, A brilho auto, S trazer a janela, Esc
fechar); gravação FFmpeg (CRF 18, ultrafast, zerolatency, nome
data-hora + 5 aleatórios, intermediários apagados).

### §4.4 Os 8 DIFERENTE — com os valores exatos dele (entram iguais desde o começo no C#)

No Python eles continuam DIFERENTE (a auditoria v2 não muda — §8).
No C# eles são a base, não correção:

| # | Item | Valor exato dele | Valor do Python v1.2 (congelado) | Ressalva medida (não apagar) |
|---|---|---|---|---|
| 1 | **Métrica do olho aberto** (A43) | `Quaternion.Angle − 80`; landmarks **190/133/159**; fecha **> 90°**, reabre **< 85°** (histerese 5°) | Razão: abre ≥ 0,18 / fecha ≤ 0,10 | E-V10-1: a métrica dele diz "fechado" em **8,7% (v04) / 11,6% (v03)** dos quadros com o olho aberto, e "aberto" durante piscadas reais — adotar faria o overlay sumir 9–12% do tempo sem motivo. Medir no C# e decidir com número. |
| 2 | **Centragem dos offsets** (A41) | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (centrados em 3) | Cru (`deslocamento_centrado = False`) | E-V10-7: centrado × cru sem diferença clara; o −3 só existe no caminho de vídeo dele — o caminho AO VIVO dele é cru, como o nosso. Medir no C#. |
| 3 | **RGB das lentes** (A13/A67, §5.1) | Anel marrom **#B46323**, verde **#B0B88F**, azul **#B1C2D2**, cinza **#9CACAF** (médias do anel, 500×500 px) | Tints escuros (marrom RGB 101,67,50; verde 60,110,70; azul 60,100,160; cinza 130,130,135) | **Mecanismo diferente:** ele desenha o sprite pastel claro **por cima da íris**; nós multiplicávamos o tint preservando a luminância. No C# é o mecanismo dele (sprite claro por cima). Ressalva: a cor efetiva ainda passa por `PickColorFromSlider` e pelo slider de brilho — o RGB da textura é a cor-base, não a cor final em cada quadro. |
| 4 | **Resoluções** (A46) | Low **2 MP** / Medium **3 MP** / High **4 MP** | Alta 2560×1440 = 3,69 MP (rótulo corrigido na v1.0) | Um 4 MP de verdade (2560×1600) não é resolução padrão de webcam; 1080p já passa de 33 ms em luz fraca (E-V10-4: v06 35,9 ms warp / 34,3 ms overlay). |
| 5 | **Gravação por padrão** (A61) | **1920×990 @30 por padrão** | `gravacao_1920: False` (opção) | v1.1: com 1920 ligada o p90 estourou **37,14 → 72,79 ms** (loop) e 52,88 → 77,62 ms (fim a fim com janela) — o encoder compete com o detector pela CPU. Só fica ligado de fato se o teste ao vivo medir p90 < 33 ms com ela ligada. |
| 6 | **Modelo 1 — detecção** (A32) | `face_detection_short_range`, **222.634 B** | Dentro do bundle único | Separar só reembalaria os mesmos bytes — o bundle já contém os 3; o ganho é de paridade formal, não de função. |
| 7 | **Modelo 2 — landmarks** (A32) | `face_landmark`, **1.212.479 B** | Dentro do bundle único | Idem. |
| 8 | **Modelo 3 — íris** (A32) | `iris_landmark`, **2.539.984 B** | Dentro do bundle único | Idem. Total dele: **3.975.097 B** em `StreamingAssets/mediapipe`. |

**Bônus — `expandEyes` (A45, §5.2, DESCONHECIDO fechado):** não é um
multiplicador. O dele é **aditivo, em unidades do Unity**: esclera
**+0,25 (x) / +0,40 (y)** e delineador/máscara **+2,0 de offset**,
somados a uma escala-base medida **ao vivo**, a cada quadro, a partir
dos landmarks; a **íris não muda de tamanho** com o expandir. Condição:
íris no terço de baixo da tela (`y < altura/3`, com `yAxisOffset = 11`)
**e** contato ligado (`isFollowingIris = false` → `expandEyes = true`).
O nosso Python multiplicava a máscara por 1,15 na vertical — mecanismo
diferente. No C# é o aditivo dele. Ressalva: o efeito relativo varia
com o tamanho do olho da pessoa e não se reduz a um × fixo sem uma
medição ao vivo; a condição quase não acontece nos 7 vídeos (0% de
íris no terço de baixo) — a validação real é o teste ao vivo.

### §4.5 Os 2 DESCONHECIDOS fechados (viram especificação)

- **RGB das lentes** (§4.4 item 3, auditoria §5.1) — fechado por
  amostragem em memória das 4 texturas `Lens 1..4` (pathIDs 35/71/68/77,
  500×500 px, DXT5); mapeamento número → cor confirmado no IL
  (`SetNewIrisColorAndBrightness`, linhas 44099–44117).
- **`expandEyes`** (§4.4 bônus, auditoria §5.2) — fechado por leitura
  do IL (`Iris::Update` ~33560–33630; `Sclera::ScaleAndPosition`
  41308–41415; `EyeLiner`/`EyeMask::ScaleAndPosition` 31767/32290;
  `Iris::ScaleAndPosition` 33633–33838, sem ramo de `expandEyes`).

### §4.6 Resoluções e filtros (detalhe)

Low 2 MP / Medium 3 MP / High 4 MP (A46); indicador de baixa
resolução (A74): `ChooseFilterQuality` liga `lowResolution` com o
filtro "Low" e desliga com "Medium"/"High"; a corrotina de luz desliga
os dois indicadores após os 5 s. Resolução de trabalho padrão do
Python era 640×480 — no C# o padrão segue o dele (o filtro é o dele;
a resolução de trabalho é decisão do programa novo, a medir).

### §4.7 Gravação (detalhe)

Ver §4.1. O padrão é 1920×990 @30 (item 5 da §4.4), com a ressalva do
p90 medida. Nome, pasta, mux e apagamento dos intermediários como na
§4.1.

### §4.8 Modelos (detalhe)

3 TFLite separados em `StreamingAssets/mediapipe` (bundle UnityFS):
`face_detection_short_range` 222.634 B, `face_landmark` 1.212.479 B,
`iris_landmark` 2.539.984 B — total 3.975.097 B (A9, A32). São os
modelos públicos do MediaPipe — nada vem do pacote dele. O nosso
`face_landmarker.task` (3.758.596 B, md5 `b0e7274907a1644404fef66b28dd6d85`,
byte-idêntico ao download oficial do Google) contém os mesmos 3 — a
procedência continua válida (`INSTALACAO.md` §5).

### §4.9 Persistência (detalhe)

PlayerPrefs, 8 chaves (A68). As 4 funcionais, com os mesmos valores:
`LENS_NUMBER` = 1 (marrom), `IRIS_COLOR_BRIGHTNESS` = 0,5,
`SCLERA_COLOR_BRIGHTNESS` = 1,0, `PUPIL_COLOR_BRIGHTNESS` = 0,5.
As 4 de licença (`CREDENTIALS`, `TRIAL_STARTING_DATE`,
`SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`) **não existem** no
nosso — ver §5.

### §4.10 O que continua DESCONHECIDO (só o teste ao vivo fecha)

- **Escala do `distanceBuffer = 15`** (A44, auditoria §5.3): o valor
  15 está em unidades do mundo Unity e a conversão mundo → tela
  depende da câmera ortográfica / canvas da cena — dado que não está
  no pacote. O Python usa 60 px a 640 (calibrado nos vídeos: v06
  centrado 0% fora; v02/v04/v05 100%, v03 87,9%, v07 99%). Nenhum
  número foi inventado. **Só fecha medindo o app dele rodando** (ou
  aceitando o nosso limite calibrado, que já funciona).
- **p90 ao vivo no PC do Tony** (Xeon E5-2630 v3, Windows nativo) —
  o número que vale; nesta VM o p90 com janela única fica em
  36,84–46,76 ms e nenhuma variante de contingência chega a 33 ms.

## §5 O que NÃO vai para o C# (pagamento: fora por decisão; debug: fora; nada copiado — A8)

- **Pagamento — fora por decisão do Silvio (2026-12-05 ~03:59–04:12):
  o nosso é gratuito, sem camada de pagamento, e nasceu sem ela.**
  Não entram: trial de 13 dias (`TRIAL_STARTING_DATE`, A36), assinatura
  PayPal (`SUBSCRIPTION_ID`, `api.paypal.com/v1/billing/subscriptions/{id}`,
  A33/A57), compra no app / IAP (A59 — ramo morto nele mesmo),
  Termos/assinatura (`TERMS_AND_CONDITIONS_STATUS`, A68), conta/servidor
  (`DatabaseManager`, `snapcamera-be.invo.zone`, A33), login/restaurar,
  telas de assinatura (splash → trial → PayPal → IAP → Termos → principal;
  só a principal existe no nosso), botão do site, logout/login. O ponto
  do pagamento (A65) é uma troca de telas — `SplashScreenHandler.DisplayNextScreen`
  (2,5 s) decide a tela; só a tela principal (5) liga o núcleo — e o
  núcleo nunca lê estado de licença. O nosso não tem portão: abre
  direto na tela principal. **O pagamento ser posterior não torna o
  código dele livre** (EULA: pessoal, não comercial) — o livre são as
  tecnologias abertas (MediaPipe etc., cada uma sob sua licença) e os
  parâmetros mapeados. Nenhuma credencial foi lida ou registrada
  (A57: `clientId`/`clientSecretKey` presentes na cena, valores NUNCA
  lidos).
- **Debug `ModalButton` — fora** (A58): 5 botões de debug da cena de
  exemplo do MediaPipe (`ModalButton.OpenAndPause()`); resto de
  exemplo, não copiar. `Graph Config Button` (GO 583) também não tem
  handler — não entra.
- **Nada copiado dele (A8):** nem código, nem DLLs (`Assembly-CSharp.dll`,
  `mediapipe_c.dll`, `UnityCamService.dll`, `UnityWebcam.dll`,
  `ffmpeg.exe` do RockVR), nem assets, nem imagens, nem textos, nem o
  executável. O que foi lido: os relatórios de inspeção A1–A5, a
  auditoria de parâmetros e a auditoria de paridade v2 — e é a partir
  desse mapa que o C# é escrito do zero, com código nosso. O
  `warp.onnx` (2.531.703 B) vem do projeto Icontact (MIT) — é nosso,
  não dele (a técnica dele nem tem warp, A15).
- **Campos mortos e restos de exemplo — fora:** `threshold` /
  `straightFaceBuffer` (0,075 / 2,25, nunca lidos), `increment[]`
  (9 constantes, nunca lido), `freeTrialOver` (escrito, nunca lido),
  classes `Testing*` (350 entradas), LeanTween/LeanAudio (terceiro).

## §6 O que só o E7/teste ao vivo fecha (câmera virtual própria, p90 final, escala do distanceBuffer)

**O E7 do Python foi superado pelo redirecionamento** (ver §8): o teste
ao vivo passa a ser do programa C# quando ele existir (etapa E8 do
plano de desenvolvimento, `PLANO_DESENVOLVIMENTO.md`). O que só o
teste ao vivo fecha — agora no C#, não no Python:

1. **Câmera virtual própria** — compilar/instalar/validar no Windows
   do Tony (UnityCapture, MIT; pacote pronto em `camera-virtual/`:
   README, PATCH_CONTATO_VISUAL.md, build.bat, instalar/desinstalar.bat,
   ContatoVisualVirtualCamera.iss, validar_camera.py; CLSIDs próprios;
   nome "Contato Visual Virtual Camera"). No C# a chamada muda (interop
   C# em vez de pyvirtualcam). Depois do primeiro teste ao vivo, não
   no mesmo passo (roteiro E7 §4). Fecha o PIOR da auditoria (A23).
2. **p90 final** — 3 corridas no PC do Tony (Xeon E5-2630 v3, Windows
   nativo), com a janela única aberta; ms a 1280×720; gravação 1920 ao
   vivo (só vira padrão de fato se o p90 ficar < 33 ms com ela ligada);
   compatibilidade da câmera virtual; claro automático com luz real;
   a pergunta 7 do roteiro (a outra pessoa vê o contato?).
3. **Escala do `distanceBuffer`** (§4.10) — medir, no app dele rodando,
   a quantos pixels correspondem os 15 — ou aceitar o nosso limite
   calibrado (60 px a 640).
4. **Validação final ao vivo** — calibração com pessoa real olhando
   para a câmera, oclusão com mão/cabelo de verdade, olhar para baixo
   + expandir, piscadas, detecção em perfil com webcam de verdade.
5. **Confirmação no Windows de B1** (o travamento do `--duas-janelas`
   é Linux/Xvfb ou geral?) — moot no C# (um só modo de janela), mas
   registrada aqui para não se perder a pergunta.

A preparação do E7 feita nesta rodada (roteiro E7, `medir_e7.py`,
`rodar_e7.bat`, pacote `camera-virtual/`, INSTALACAO.md) **não se
perde**: o roteiro e o pacote servem ao C# com adaptação (o medidor é
Python e terá de ser reescrito para o Unity — ver `PILHA_TECNOLOGIA.md`
§2.5). As 11 lacunas de preparação da AGENDA §4.2 ficam registradas
para a rodada do C# resolver na sua forma (flags de prévia,
`--largura/--altura`, ligar `gravacao_1920`, JSON com a configuração
em vigor, detecção/corrigindo na fase 2, `--camera` no `.bat`, `.venv`
dentro da pasta, `config.json`, OBS no PC do Tony, roteiro
desatualizado em 3 pontos).

## §7 O estado do congelamento Python v1.2 (como verificado)

**Re-verificado por esta frente (D) em 2026-12-05 ~16:09, depois da
parada da frente C — nenhuma divergência encontrada, nada precisou ser
restaurado.**

| Item | Verificado | Resultado |
|---|---|---|
| `programa/contato_visual.py` vs `contato_visual_v12.py` | `diff` + md5 | **diff ZERO**; md5 `cbe50a719f2560a84458a65372fb8d56` nos dois |
| `programa/janela_controle.py` vs `janela_controle_v12.py` | `diff` + md5 | **diff ZERO**; md5 `65295edc0909732a3893f74ec5d437c4` nos dois |
| mtimes dos arquivos vivos | `stat` | `contato_visual.py` **09:34**, `janela_controle.py` **09:34** — antes da rodada (~14:51); backups v12 **18:30** (criados pela frente C) |
| `VERSAO` | `grep` | **"1.2"** (`contato_visual.py`, linha 191) |
| `CORRECAO_V13.md` | `ls` | **Não existe** — a frente C não deixou relatório de correção |
| `resultados_teste13.json` | `ls` | **Não existe** — nenhuma medição antes/depois foi feita |
| `programa/config.json` | `ls` | **Não existe** (nunca existiu — a contingência via config exigiria criá-lo) |
| `programa/contato-visual.log` | `ls` + remoção | Existia (74.463 B, 18:58, gerado pelas corridas da frente C) — **removido por esta frente**, como se faz com logs gerados em verificação; nada mais foi apagado |
| Backups v12 | `ls` | Só restaram os dois backups v12 (**idênticos aos arquivos vivos** — servem como referência do congelamento) |
| `~/workspace/upload-organizado/` | — | **Não tocado** por nenhuma frente desta rodada |
| GitHub | — | **Nada enviado** nesta rodada |

**O que isso significa:** a frente C foi parada antes de terminar e
**não alterou uma linha de código**. O Python v1.2 está congelado como
referência medida — **não mexer mais**. Os buracos B1–B18 ficam
registrados como defeitos do Python congelado (§2); a correção deles
no Python não acontece — o programa novo em C# nasce sem eles (§2,
último parágrafo). Os números da v1.2 continuam valendo como
referência: corrigindo idêntico à v1.1 nos 7 vídeos e modos; todos os
modos 7,8–14,0 ms/quadro (harness); testes unitários 26/26 (v1.2);
p90 com janela única 36,84–46,76 ms nesta VM.

## §8 Próximos passos (programa novo em C# é outra rodada, outro coordenador)

1. **Programa novo em C# (teste-03)** — outra rodada, outro
   coordenador (criado ~16:08, por ordem do Silvio ~16:07–16:09).
   Primeiro entregável: `PLANO_DESENVOLVIMENTO.md` (E0 ambiente /
   Unity 2022.3.62f1 + MediaPipe Unity Plugin; E1 pipeline central;
   E2 lógica de contato com os valores exatos dele, incluindo os 8
   DIFERENTE iguais desde o começo; E3 overlay em camadas com o RGB
   exato das lentes; E4 UI de janela única, layout/botões/posições
   dele, splash 2,5 s, contagem 5:00 COM o corte; E5 câmera virtual
   DirectShow via UnityCapture MIT; E6 gravação FFmpeg 1920×990 @30;
   E7 verificação nos 7 vídeos, < 33 ms; E8 qualificação = teste ao
   vivo no PC do Tony; E9 docs + upload organizado no GitHub).
   Execução autorizada, sem perguntas ao usuário; avisar o Silvio
   quando estiver 100%.
2. **Regras da nova rodada (as mesmas desta):** sem pagamento; sem
   copiar código/DLLs/assets dele (código nosso); tecnologias abertas
   sob suas licenças; sem burlar verificações; honestidade sobre o que
   este servidor Linux não consegue construir/testar (build Windows +
   teste ao vivo vão para o E8).
3. **Documentos atualizados por esta frente (D):**
   - `LISTA_PRIORIDADES.md` (e cópia idêntica no clone — md5 conferido
     no fim): Python v1.2 CONGELADO como referência medida; os 4 [N]
     da v1.3 Python viraram "→ C#" (não [x]); o E7 do Python registrado
     como superado pelo redirecionamento (o teste ao vivo passa a ser
     do programa C# — a linha não foi apagada); as 2 linhas obsoletas
     baixadas ([N] E1–E6 e [N] v1.0 — Auditoria, AGENDA §6); os 8
     DIFERENTE registrados como base da especificação C# (não como [x]).
   - `indicadores/ROTEIRO_CONSTRUCAO.md`: R-C10 CONCLUÍDA como
     redirecionamento (não como v1.3 entregue) — o que foi feito
     (V/P/A/S + especificação), o que foi parado (correção Python) e
     o porquê, e o próximo passo (programa novo em C#, outra rodada).
   - `CHECKLIST_NOSSO.md` (e cópia idêntica no clone — md5 conferido
     no fim): v1.2 congelado + o que migra para o C# (itens com fonte).
   - **`AUDITORIA_PARIDADE_V2.md` NÃO foi alterada** — ela é o registro
     medido do v1.2 contra ele; os 8 DIFERENTE continuam DIFERENTE no
     Python (é a especificação do C# que os resolve desde o começo).
4. **Fica aberto (documentação, sem código):** atualizar a linha do
   v06 em `TESTE_VIDEOS.md` (cópia do clone) e o harness com `Rosto()`
   novo por vídeo (AGENDA §1, itens 9 e 11 — FAZÍVEL AQUI, mas fora do
   congelamento: são do Python, e o Python não mexe mais; se alguém
   for fazer, é documentação e harness, nunca o programa).
5. **O que o Silvio precisa saber (aviso de fim de rodada):** a rodada
   v1.3 virou especificação por decisão dele (~16:07); o Python v1.2
   está congelado com 18 buracos documentados (2 que quebram, 4 que
   degradam) e paridade 52 IGUAL / 8 DIFERENTE / 0 FALTA; a
   especificação completa do C# está na §4 deste relatório; o programa
   novo é outra rodada, já com coordenador e plano autorizado.
