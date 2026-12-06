# Relatório do teste-02 v1.2 (R-C9) — 2026-12-05

Versão 1.2 do nosso programa (base AICONTACT, sem pagamento). Os 5
itens [N] da v1.2 vindos do relatório v1.1 (§8) + o adendo do Silvio
(2026-12-05 ~06:37, documentação de instalação/replicação para o
GitHub). Tudo medido nos 7 vídeos com o `.venv` pinado (mediapipe
0.10.32, Python 3.12.3); nada piorou no que corrige.

## §0 Resumo — decisões

| Item | Veredito |
|---|---|
| Detector de perfil full-range (E-V12-1) | **REJEITADO** — o full-range piora no perfil (v07: 0% de caixas contra 81% do curto; v03: 8–13,5% de landmarks no recorte contra 25–38,5% do curto). Aceitar o limite, igual ao AICONTACT (trava de cabeça, plano B cobre em warp/geometric). |
| p90 da janela única — contingência (E-V12-2) | **FEITO e medido** — `previa_largura` + `previa_intervalo_ms` no config e na linha de comando. Economia de ~7–10 ms no p90, mas **nenhuma variante chega a 33 ms nesta VM** (melhor: 320/66 com 36,84 ms). Padrão continua 640/33 (desligado). O E7 decide no PC do Tony. |
| Câmera virtual própria (E7, docs) | **Roteiro atualizado** (`teste_ao_vivo/ROTEIRO_E7.md` §4): passo a passo de compilar/instalar/validar/trocar o backend — só depois do E7. Nada compilado aqui. |
| Gravação 1920 por padrão | **Decisão registrada** no roteiro (§2.1): fica `False` por padrão; só vira padrão se o E7 medir p90 < 33 ms com ela ligada. |
| E7 — teste ao vivo (preparação) | **Roteiro atualizado** (47 → 173 linhas): contingência do p90 (§3), decisão da gravação 1920 (§2.1), câmera própria pós-E7 (§4). Limite achado: o `medir_e7.py` não repassa flags de prévia — no E7 a contingência é ligada pelo `config.json` (item para v1.3: dar as flags ao `medir_e7.py`). O teste em si só o Tony executa no PC dele (A16). |
| INSTALACAO.md (adendo do Silvio) | **FEITO** — documento completo em `programa/INSTALACAO.md` + cópia idêntica no repositório. Procedência de cada modelo verificada (face_landmarker.task byte-idêntico ao download oficial; warp.onnx do Icontact, MIT). `verificar.py` resgatado e testado com a v1.2. |

**Nada piorou:** corrigindo % idêntico à v1.1 em todos os vídeos e
modos; detecção idêntica (0,0 / 100 / 37,3 / 100 / 96,0 / 99,3 /
65,7%); todos os modos 7,8–14,0 ms/quadro no harness (v1.1:
8,0–14,5 ms). Testes unitários: v1.0 35/35, v1.1 33/33 (o teste
de versão foi atualizado para 1.2 — ver §5), v1.2 26/26.

**NÃO FEITO (como mandado):** painel de debug `ModalButton`, IAP,
PayPal/conta/trial. Nada ao GitHub nesta rodada — o upload fica
com o Muse depois que a v1.2 terminar (ordem do Silvio, ~06:35).

## §1 Detector de perfil full-range (E-V12-1) — REJEITADO

`testar_v12.py` (novo; `testar_v11.py` intacto). JSON
`resultados_v12_perfil.json` +
`resultados_v12_perfil_fullrange.json`; quadros em
`quadros_v12/perfil/` (16 PNGs). 200 quadros por vídeo, passo 1.

### Os dois caminhos funcionam — o problema é o modelo

- **Caminho 1 — mediapipe 1.3.0:** a task `FaceDetector` aceita o
  full-range (o 0.10.32 falhava, como na v1.1). Obstáculo de
  ambiente: o `libmediapipe.so` do 1.3.0 liga contra
  `libEGL.so.1`/`libGLESv2.so.2`, que não existiam neste host (o
  do 0.10.32 não liga). As duas primeiras execuções funcionaram e
  depois passaram a falhar com `OSError: libEGL.so.1` — o ambiente
  é inconsistente entre execuções (resets do rootfs, como o java/7z
  nas rodadas do Broadcast). Resolvido instalando os pacotes
  `libegl1` + `libgles2` (+ `libegl-mesa0`, `libglvnd0`) via `.deb`
  do archive.ubuntu.com. Nada instalado no `.venv` pinado. O
  `.venv` pinado (0.10.32) não precisa dessas bibliotecas.
- **Caminho 2 — TFLite direto:** `tflite-runtime` não tem wheel
  para este Python/plataforma; usado o **`ai_edge_litert` 2.4.1**
  (sucessor oficial, mesmo interpretador) num venv separado
  (`.venv-v12-exp`, 314 MB — artefato de experimento, não vai ao
  GitHub). Decodificação CenterNet feita na mão e **validada
  contra a task**: grade única de âncoras 48×48, letterbox
  192×144 + pad, `centro = âncora + reg×0,005`,
  `tamanho = reg×0,005`, sigmoide ≥ 0,5, NMS IoU 0,3. Acordo em
  16 quadros de checagem: **IoU médio 0,88 (mín 0,81), diff de
  score média 0,035**. A especificação do decodificador está em
  `resultados_v12_perfil_fullrange.json`.

### Números — caixas e landmarks no recorte (braço IMAGE, direto)

| Vídeo | Caixa full (task 1.3.0) | Caixa curto | Caixa full (LiteRT) | Landmarks no recorte, margens 1,2/1,5/2,0 |
|---|---|---|---|---|
| v01 | 68,0% | 89,5% | 75,5% | full 0/0/0% — curto 0/0/0,5% |
| v03 | 100% | 100% | 100% | **full 8,0/13,5/6,5% — curto 25,0/38,5/5,5%** |
| v07 | **0,0%** | 81,0% | **0,0%** | full 0% (sem caixa) — curto 0,5/5,5/14,0% |
| v02 (controle) | 100% | 100% | 100% | 100% em tudo |

ms/caixa: full 5,4–5,8 ms; curto 2,5–3,0 ms; LiteRT 4,4–4,7 ms.
Prova visual: `quadros_v12/perfil/` — v07 q050: só a caixa azul
do curto num perfil nítido (o full-range não acha nada); v03
q000: as 3 caixas quase coincidentes.

**Veredito: REJEITAR o full-range.** Ele acha menos caixas que
o curto (v07 0% vs 81%; v01 68% vs 89,5%) e a caixa dele devolve
menos landmarks que a caixa curto (v03: 8–13,5% vs 25–38,5%).
Os dois caminhos concordam — o problema é o **modelo**, não a
plumbing. O gargalo continua sendo o landmarker, como na v1.1.
**Aceitar o limite (igual ao AICONTACT: trava de cabeça, plano B
cobre em warp/geometric).** Nada adotado no programa;
`testar_v12.py` fica como experimento.

### Duas correções metodológicas (importantes — ler com cuidado)

1. **A detecção-base do harness (v03 37,3%, v07 65,7%) NÃO é a
   taxa direta por quadro.** O harness roda com `pular=1` — cada
   detecção real cobre 2 quadros na contagem, porque o harness
   conta o reuso (segurar o rosto por 0,25 s) como detecção.
   Verificado no `.venv` pinado, 200 quadros: v03 `pular=0` →
   **8,0%**, `pular=1` → 31,0%; v07 `pular=0` → **28,5%**,
   `pular=1` → 67,0% (perto dos 37,3%/65,7% da v1.1 — a diferença
   residual é 200 vs 300 quadros). A taxa direta por quadro
   (braço IMAGE: v03 11,5%, v07 38,0%) é **idêntica** no
   mediapipe 0.10.32 e 1.3.0 — não há regressão de versão.
   **O que isso muda e o que não muda:** a "detecção %" do
   harness é a **cobertura com reuso** — os quadros em que o
   programa tem landmarks para trabalhar (e corrige). O
   **corrigindo % não muda** — é medido nos mesmos quadros em
   que o programa corrige de fato. O que muda é a leitura da
   capacidade bruta do detector: sem reuso, o detector acerta
   ~8–11,5% em v03 e ~28,5–38% em v07. Os dois números passam a
   ser registrados com o nome certo (ver §6, item para v1.3).
2. **O braço VIDEO subconta landmarks no recorte** (o tracker
   carrega estado entre recortes de geometria diferente). Prova:
   no controle v02 (frontal, 100% em tudo), margem 2,0, o VIDEO
   cai para **1,0%/24,0%** enquanto o IMAGE dá 100%. O braço
   IMAGE (detect novo por recorte, sem tracking/reuso) é a medida
   direta e vale como primária — e os números da v1.1 para o
   recorte (0–22%) já eram uma subcontagem (direto: curto v03
   25–38,5%).

## §2 p90 da janela única — contingência (E-V12-2)

**O que mudou** (`programa/contato_visual.py`,
`programa/janela_controle.py`, `testar_janela_unica.py`):

- Config novo no `PADRAO`: `previa_largura: 640` e
  `previa_intervalo_ms: 33` — **iguais aos da v1.1 (contingência
  desligada por padrão)**. Flags novas: `--previa-largura` e
  `--previa-intervalo-ms` (valem sobre o config, como o
  `--backend-camera`).
- O loop reduz a prévia para a largura do config antes de
  entregar à janela (`cv2.resize` — 640 → 480 → 360×270, etc.).
  A janela lê o intervalo do cfg no `__init__`
  (`self._previa_intervalo_ms`) e usa nos dois `after()`; a
  constante do módulo continua como padrão.
- `testar_janela_unica.py`: `rodar_unica()` agora recebe
  `previa_largura` e passa as duas flags pela linha de comando
  (não remenda mais o módulo); o JSON registra
  `previa_largura` + `previa_intervalo_ms`; CLI ganha
  `--largura-previa`.

**Medição — p90 fim a fim (v04, 300 quadros, regime após 30,
`.venv` pinado, Pillow):**

| Variante | média | p50 | p90 | conversão da prévia (média / p90) |
|---|---|---|---|---|
| Sem janela nenhuma | 19,25 | — | 31,32 | — |
| Única 640/33 (base v1.2) | 20,30 | — | **46,76** | 2,46 / 3,05 |
| Única 480/33 | 18,74 | 17,97 | **38,24** | 1,84 / 2,85 |
| Única 640/66 | 18,60 | 18,37 | **39,86** | 5,21 / 23,26 (n=48, ruidoso) |
| Única 480/66 | 18,24 | 17,86 | **37,57** | 2,64 / 2,73 |
| Única 320/66 | 17,43 | 16,91 | **36,84** | 1,47 / 2,29 |

- **Economia: ~7–10 ms no p90** (46,76 → 36,84–39,86 ms).
  A prévia menor ajuda mais que o intervalo maior (480/33 já
  tira 8,52 ms; 640/66 tira 6,90 ms; juntas, 9,19 ms).
- **Nenhuma variante chega a 33 ms nesta VM.** A média cai
  pouco (20,30 → 17,43 ms) e o p90 fica em 36,84–39,86 ms — o
  resto do estouro é a cauda do detector (~30 ms nos quadros de
  detecção) + a presença da thread Tk (~+5 ms na cauda mesmo sem
  prévia, medido na v1.1). A conversão em si é barata (1,47–2,64
  ms de média nas variantes pequenas); o p90 23,26 ms da
  conversão em 640/66 é ruído de amostra pequena (n=48).
- **Veredito:** contingência **pronta e documentada, desligada
  por padrão**. No E7, se o p90 estourar no PC do Tony: tentar
  primeiro 480/66, depois 320/66 (ver ROTEIRO_E7.md §3). A
  pergunta que o E7 decide continua sendo se o p90 com a janela
  única no Xeon (6 núcleos/12 threads, Windows nativo, sem
  Xvfb) fica dentro dos 33 ms — aqui, nem com a contingência
  máxima fecha, porque a contenção é desta VM.

## §3 E7 — documentação (câmera virtual, gravação 1920, contingência)

`teste_ao_vivo/ROTEIRO_E7.md` (47 → 173 linhas) +
1 linha de referência cruzada em `camera-virtual/README.md`:

- **§2.1 — gravação 1920 por padrão (decisão registrada):**
  `gravacao_1920` fica `False` por padrão (v1.1: loop p90
  37,14 → 72,79 ms; fim a fim com janela 52,88 → 77,62 ms;
  ~+25 ms no p90 — o encoder FFmpeg a 1920×990 compete com o
  detector). Só vira padrão se o E7 medir p90 < 33 ms com ela
  ligada; como ligar (`programa\config.json`,
  `"gravacao_1920": true`) e voltar para `false`.
- **§3 — contingência do p90 da janela única:** tabela com os 5
  números da v1.2 (§2), aviso de que nenhuma variante chega a
  33 ms aqui, regra de decisão (primeiro 480/66, depois 320/66,
  **nunca voltar para duas janelas**), como ligar/desligar
  (config.json no E7; linha de comando fora dele).
- **§4 — depois do E7: instalar a nossa câmera virtual:** aviso
  "SÓ DEPOIS do E7"; o que é (filtro DirectShow UnityCapture,
  CLSID/nome próprios, MIT, sem pagamento); Passo 1 compilar
  (`build.bat`, VS 2022 + C++ + Win10 SDK, clone no commit
  `3ed54c3…`, saídas renomeadas para
  `ContatoVisualCam64/32.dll`); Passo 2 instalar (`instalar.bat`
  como admin, `C:\Program Files\ContatoVisual\`, `regsvr32`);
  Passo 3 validar (`validar_camera.py`, 60 quadros); Passo 4
  trocar o backend (janela, config ou `--backend-camera
  unitycapture`); limitação conhecida (apps UWP não veem
  DirectShow); como voltar para o OBS; medir de novo depois da
  troca (repetir E7/fase 2 e comparar o p90 com o OBS).
- Coerência: cabeçalho aponta para a §4; §5 ("O que mandar de
  volta") ganhou o item 4 (variante da contingência usada + JSON
  da repetição com a câmera própria); §6 ("Se algo der errado")
  ganhou a linha da contingência e a referência à §4.
- **Limite achado:** o `medir_e7.py` (fase 2) fixa `sys.argv`
  e **não repassa flags de prévia** — por isso a §3.3 manda o
  Tony editar o `config.json` para medir a contingência no E7.
  Item para v1.3: dar as flags `--previa-largura` /
  `--previa-intervalo-ms` ao `medir_e7.py` (ver §6).

## §4 INSTALACAO.md — documentação de instalação/replicação

Adendo do Silvio (2026-12-05 ~06:37): subir tudo ao GitHub sem
perder conteúdo, com documentação completa para replicar.
`programa/INSTALACAO.md` + cópia idêntica em
`projeto-contato-visual/INSTALACAO.md` (md5
`9f734be23a6b6227271371699a9c9f0e` nas duas).

- Passo a passo no PC do Tony: Python 3.12 64 bits
  (https://www.python.org/downloads/release/python-31210/),
  OBS Studio (https://obsproject.com), extrair, `instalar.bat`
  → `verificar.bat` → `iniciar.bat`; teclas; opções de linha de
  comando; o que o `verificar.bat` checa (tabela).
- **Procedência de cada modelo, verificada:**
  `face_landmarker.task` — Google MediaPipe, Apache-2.0, download
  oficial
  `https://storage.googleapis.com/mediapipe-models/face_landmarker/face_landmarker/float16/1/face_landmarker.task`
  — **baixado do link oficial e comparado por md5 em 2026-12-05:
  byte-idêntico** ao nosso (3.758.596 B,
  `b0e7274907a1644404fef66b28dd6d85`). `warp.onnx` — projeto
  Icontact (https://github.com/berkayozdemr/icontact), MIT
  (cópia em `licencas\Icontact-MIT.txt`; `ORIGEM.txt` registra
  "MIT ou Apache-2.0"); 2.531.703 B, `98aa1fed…`; entradas
  `img [1,3,64,96]` + `turn [1,2]`, saídas `flow` + `bright`,
  opset 17. `blaze_face_*.tflite` — só experimentos. Modelo
  pessoal — opcional, em `dados\`, nunca vai ao GitHub.
- **Regra A9:** os dois modelos já estão no repositório desde o
  commit original do Tony (`3f1e7f4`) — rastreados no git e
  byte-idênticos aos do teste-02. O upload da v1.2 **não
  acrescenta peso nenhum**. Lista do que vai e do que NÃO vai
  (`.venv/`, `__pycache__/`, `contato-visual.log`, `config.json`,
  `dados/`, vídeos de teste, `.exe`, peso novo).
- **Gap achado e corrigido:** o `verificar.bat` do teste-02
  chamava um `verificar.py` **que não existia** na pasta.
  Copiado do projeto original, rótulo atualizado para 1.2 e
  rodado com o `.venv` pinado: tudo OK, exceto a webcam (FALHOU
  — esperado, não existe webcam neste servidor) e o aviso da
  câmera virtual (sem `/dev/video` aqui); `pip check` sem
  conflito. No PC do Tony, com webcam e OBS, o resultado tem
  que ser "tudo certo".
- **Pontos a decidir (§8 do documento):** (a) o caminho exato
  do `warp.onnx` dentro do repositório Icontact não foi
  verificado aqui (a consulta à API do GitHub foi recusada em
  2026-12-05 e não foi repetida) — confirmar o caminho antes,
  se um dia precisar baixar do zero; (b) modelos no repositório:
  já estão — nenhuma decisão pendente; (c) `verificar.py`:
  copiado e testado; (d) licença do Icontact: manter os dois
  textos no pacote.

## §5 Números v1.2 vs v1.1 (harness, 7 vídeos, 300 quadros)

`.venv` pinado, mediapipe 0.10.32, Python 3.12.3 (registrado no
JSON: `ambiente`). Corrigindo % e detecção idênticos à v1.1 em
todos os vídeos e modos.

| Vídeo | det | warp corr / ms | overlay corr / ms |
|---|---|---|---|
| v01 | 0,0% | 0,0% / 9,8 (v1.1 10,2) | 0,0% / 9,8 (10,2) |
| v02 | 100% | 100% / 12,6 (11,6) | 67,3% / 11,6 (11,7) |
| v03 | 37,3% | 0,0% / 11,0 (11,4) | 0,0% / 9,5 (10,0) |
| v04 | 100% | 95,3% / 13,5 (13,0) | 82,3% / 12,3 (12,0) |
| v05 | 96,0% | 90,6% / 11,0 (11,4) | 67,2% / 9,9 (10,3) |
| v06 | 99,3% | 86,7% / 13,6 (14,5) | 54,0% / 14,0 (14,4) |
| v07 | 65,7% | 0,0% / 12,5 (13,0) | 0,0% / 7,8 (8,0) |

- ms/quadro no harness: 7,8–14,0 ms (v1.1: 8,0–14,5 ms) — mesma
  faixa; as diferenças são carga da máquina entre corridas, não
  o código (corrigindo/diff idênticos).
- Gravação (harness, v04): FFmpeg 120/120, 0 descartes, gravar
  0,46 ms; FFmpeg 1920: 120/120, 0 descartes, gravar 4,96 ms
  (p90 4,1, max 55,64), final 1920×990 h264+aac.
- Testes unitários: `testar_v10_testes.py` 35/35;
  `testar_v11_testes.py` 33/33; `testar_v12_testes.py` 26/26.
  Manutenção de teste: o teste de versão do v1.1 esperava
  "1.1" e a versão andou para 1.2 — atualizado para 1.2 (mesmo
  padrão da v1.1, que corrigiu o teste do `overlay_olhar_fator`
  quando a decisão mudou). Nenhum comportamento mudou por isso.
- Código v1.2: `contato_visual.py` (VERSAO 1.2, `--help` mostra
  "Contato Visual 1.2", flags `--previa-largura` e
  `--previa-intervalo-ms`; backup `contato_visual_v11.py`),
  `janela_controle.py` (intervalo da prévia lido do cfg; backup
  `janela_controle_v11.py`), `testar_janela_unica.py` (flags
  pela linha de comando), `testar_v12.py` (experimento do
  perfil), `testar_v12_testes.py`, `verificar.py` (resgatado),
  `programa/INSTALACAO.md` — py_compile OK. Arquivos:
  `resultados_teste12.json`, `resultados_v12_testes.json`,
  `resultados_v12_perfil*.json`, `resultados_janela_v12_*.json`
  (5 corridas), `quadros_v12/` (126 PNGs + `perfil/`).

## §6 O que ficou para v1.3 (R-C10)

- **E7 — teste ao vivo no PC do Tony** (único item que fecha
  v0.4 até v1.2; não executável aqui, A16): p90 fim a fim COM a
  janela única no Xeon (pergunta 1 — decide se o p90 do §2 é
  contenção desta VM ou problema real; se estourar lá também,
  a contingência 480/66 e depois 320/66 já está pronta), ms a
  1280×720, gravação 1920 ao vivo, câmera virtual (OBS e,
  depois, a nossa).
- **Câmera virtual própria:** compilar/instalar/validar no PC
  do Tony DEPOIS do E7 (`camera-virtual/` pronto, roteiro §4).
- **Gravação 1920 por padrão:** só depois do E7 medir o custo
  ao vivo (aqui fica False).
- **Detector de perfil:** FECHADO — full-range rejeitado (§1);
  aceitar o limite (igual ao AICONTACT). Não vai para v1.3.
- **[N] v1.3 — harness: registrar as duas taxas de detecção:**
  a cobertura com reuso (a "detecção %" de hoje, que o programa
  de fato entrega) e a taxa direta por quadro (sem reuso), para
  não confundir as duas leituras (correção §1.1).
- **[N] v1.3 — `medir_e7.py`: flags `--previa-largura` e
  `--previa-intervalo-ms`** (hoje ele fixa o `sys.argv` e a
  contingência no E7 só entra pelo `config.json`).
- **NÃO FAZER (sempre):** painel de debug `ModalButton`, IAP,
  PayPal/conta/trial.

## §7 Arquivos desta rodada

- `indicadores/RELATORIO_TESTE12.md` (este) +
  `resultados_teste12.json` + `resultados_v12_testes.json` +
  `resultados_v12_perfil.json` +
  `resultados_v12_perfil_fullrange.json` +
  `resultados_janela_v12_base.json` +
  `resultados_janela_v12_480_33.json` +
  `resultados_janela_v12_640_66.json` +
  `resultados_janela_v12_480_66.json` +
  `resultados_janela_v12_320_66.json`
- `quadros_v12/` (126 PNGs + `perfil/` 16 PNGs)
- `testar_v12.py`, `testar_v12_testes.py`, `testar_janela_unica.py`
- `programa/INSTALACAO.md`, `programa/verificar.py`
- `.venv-v12-exp/` (venv do experimento LiteRT, 314 MB) e
  `.scratch-v12/` (dumps + `.deb`s) — artefatos de experimento,
  **não vão ao GitHub** (ver `INSTALACAO.md` §6).
