# Relatório do teste-02 v1.1 (R-C8) — 2026-12-05

Versão 1.1 do nosso programa (base AICONTACT, sem pagamento). Os 5
itens [N] da v1.1 vindos do relatório v1.0 (§9) + o adendo urgente do
Silvio (2026-12-05 ~06:12, janela única igual à dele). Tudo medido nos
7 vídeos com o `.venv` pinado (mediapipe 0.10.32, Python 3.12.3);
nada piorou no que corrige; o que piorou no tempo foi investigado e
registrado com o motivo exato.

## §0 Resumo — decisões

| Item | Veredito |
|---|---|
| Janela única (adendo do Silvio) | **FEITO** — uma janela só, vídeo à esquerda, painel Settings à direita, na ordem dele. Print em `print_v11_unica.png`. Custo médio +0,75–1,04 ms/quadro; p90 fim a fim 39,97–47,93 ms nesta VM (era 30,2 ms em duas janelas) — acima da meta de 33 ms AQUI; ver §6 para o motivo e o que falta medir no PC do Tony. |
| Câmera virtual própria (E-V11-4) | **Pacote pronto** (`camera-virtual/`): patch CLSID+nome, build.bat, instalar/desinstalar.bat, Inno Setup, validar_camera.py. Licença MIT confirmada nos cabeçalhos. **v1.1 mantém OBS + pyvirtualcam** — a câmera própria só entra depois do teste ao vivo (E7). |
| Naturalidade v2 (E-V11-1) | **Adotado: olhar ×1,5, teto 0,35.** diff do overlay +3–6%; corrigindo igual; visual natural. Fator 2,0 e teto 0,50/0,70 REJEITADOS (olho âmbar assimétrico em close-up). |
| Detector de perfil (E-V11-2) | **Nada adotado.** O gargalo é o landmarker (FaceMesh), não o detector: o BlazeFace curto acha a caixa em 89,5–100% dos quadros de perfil, mas o landmarker no recorte devolve 0–22%. Haar custa 308–531 ms/quadro. Full-range bloqueado no mediapipe 0.10.32 (v1.2+). |
| Gravação 1920 (E-V11-3) | **`gravacao_1920` fica False por padrão.** No loop: p90 37,14 → 72,79 ms. Fim a fim com janela: p90 52,88 → 77,62 ms. |
| E7 — teste ao vivo (preparação) | **Pronto** (`teste_ao_vivo/`): roteiro, medir_e7.py (fase 2 atualizada para a janela única), rodar_e7.bat. O teste em si só o Tony executa no PC dele (A16). |

**Nada piorou:** corrigindo % idêntico à v1.0 em todos os vídeos e
modos; detecção idêntica (0,0 / 100 / 37,3 / 100 / 96,0 / 99,3 /
65,7%); overlay mais forte (diff v02 1,99→2,09; v04 2,15→2,22; v06
3,26→3,43); todos os modos 8,0–14,5 ms/quadro no harness (2ª
corrida). Testes unitários: v1.0 35/35, v1.1 33/33.

**NÃO FEITO (como mandado):** painel de debug `ModalButton`, IAP,
PayPal/conta/trial.

## §1 Câmera virtual própria no Windows (E-V11-4)

Pesquisa em `PESQUISA_CAMERA_VIRTUAL.md`; verificação só por leitura
do repositório oficial https://github.com/schellingb/UnityCapture
(commit `3ed54c3`, 2026-12-05).

- Licença do filtro **MIT** (cabeçalho de
  `Source/UnityCaptureFilter.cpp`, Copyright © 2018 Bernhard
  Schelling, baseado no UnityCam © 2016 MHD Yamen Saraiji); licença
  do plugin **zlib**. Não há arquivo LICENSE na raiz — a licença vive
  nos cabeçalhos; ao distribuir, manter os cabeçalhos e incluir o
  texto MIT.
- CLSIDs originais: filtro 64
  `{5c2cd55c-92ad-4999-8666-912bd3e70010}`, props 64 `{...0011}`,
  filtro 32 `{...0020}`, props 32 `{...0021}`. Nome original "Unity
  Video Capture". Memória compartilhada `UnityCapture_Mutx0/Want0/
  Sent0/Data0` (sufixo = nº da instância). `DllRegisterServer`
  aceita `/i:UnityCaptureName=NOME` — o nome muda no registro sem
  recompilar; o CLSID não. Até 4K, até 10 instâncias.
- **Nossos CLSIDs** (uuid4, 2026-12-05): filtro 64
  `{41538128-EE05-4B37-92FE-039C222837EE}`, props 64
  `{7D748EA2-FD0B-4AF9-84C3-E04655F0BA4B}`, filtro 32
  `{820EF618-58F2-438C-B3E0-F803311EBCB8}`, props 32
  `{52DC2DEC-AE6D-412C-AD14-EE5ADB2118B5}`. Nome: **"Contato Visual
  Virtual Camera"**.
- **Correção à pesquisa:** o §5 do `PESQUISA_CAMERA_VIRTUAL.md`
  dizia para não reutilizar os objetos de memória compartilhada de
  outro projeto. **Errado para o caminho via pyvirtualcam:** os nomes
  `UnityCapture_*` SÃO o protocolo — o backend unitycapture do
  pyvirtualcam abre esses objetos pelo nome; trocar quebraria a
  compatibilidade. O patch só muda CLSID + nome amigável.
- **Pacote pronto** em `camera-virtual/`: `README.md`,
  `PATCH_CONTATO_VISUAL.md` (patch exato: `CaptureSourceName` + 4
  GUIDs em `Source/UnityCaptureFilter.cpp`, nada mais), `build.bat`
  (MSBuild VS 2022, Release x64 + Win32, toolset v143), `instalar.bat`
  (copia para `C:\Program Files\ContatoVisual\`, regsvr32, UAC),
  `desinstalar.bat`, `ContatoVisualVirtualCamera.iss` (Inno Setup 6),
  `validar_camera.py` (abre a nossa câmera pelo nome com backend
  unitycapture, 60 quadros de gradiente animado).
- **Decisão mantida:** v1.1 continua com OBS + pyvirtualcam
  (`camera_virtual_backend = "auto"`); a câmera própria só entra
  DEPOIS do teste ao vivo (E7). Não mudar a câmera no mesmo passo
  do primeiro teste ao vivo.
- Aviso de segurança do sistema neste turno: o clone de verificação
  em `/tmp/unitycapture-verify` foi sinalizado — só leitura de texto
  é permitida; nada foi executado, compilado, copiado ou instalado
  a partir dele. O pacote referencia o repositório oficial (URL +
  commit) e NÃO inclui cópia do código-fonte dele.
- Arquivos: `indicadores/resultados_v11_camera_virtual.json`,
  `resultados_v11_janela_backend.json`.

## §2 Naturalidade v2 — olhar maior (E-V11-1)

`testar_v11.py --exp olhar`, 6 variantes (fator do olhar × teto) nos
4 vídeos frontais, 200 quadros. JSON
`resultados_v11_olhar.json` + `resultados_v11_olhar_quadros.json`.

| Variante | diff v02 / v04 / v06 | desloc_rel v02 (p90) | visual |
|---|---|---|---|
| A 1,0 / 0,35 (v1.0) | 2,97 / 2,61 / 4,11 | 0,042 (0,092) | natural |
| **B 1,5 / 0,35 (adotada)** | **3,16 / 2,72 / 4,36** | 0,064 (0,137) | natural |
| C 2,0 / 0,35 | 3,31 / 2,83 / 4,51 | 0,085 (0,183) | **estranho em close-up** |
| D 1,0 / 0,50 | 2,97 / 2,61 / 4,11 | 0,042 (0,092) | natural |
| E 1,5 / 0,50 | 3,16 / 2,72 / 4,36 | 0,064 (0,137) | natural |
| F 2,0 / 0,70 | 3,31 / 2,83 / 4,52 | 0,085 (0,183) | **estranho em close-up** |

- Corrigindo % idêntico em todas as variantes; ms igual.
- Checagem visual (quadros em `quadros_v11/olhar/`): F (2,0/0,70)
  em v02 quadro 181 — olho esquerdo com íris âmbar/laranja brilhante
  e glint forte, assimétrico em relação ao olho direito — "estranho"
  em close-up (em v02, C e F são idênticos: o teto 0,70 nunca prende
  lá; o artefato é do fator 2,0). B (1,5/0,35) em v02 (desloc 5,46
  px): natural, íris centralizadas, aro âmbar sutil como em A. F em
  v05 (0,515, rosto pequeno + óculos): parece natural — o rosto
  pequeno e a armação escondem a costura.
- **Decisão (adotada no PADRAO): `overlay_olhar_fator = 1.5`,
  `overlay_desloc_teto` fica 0.35.** B dá diff +6% (v02 2,97→3,16,
  v04 2,61→2,72, v06 4,11→4,36), corrigindo igual, ms igual, visual
  natural. **C/F (fator 2,0) REJEITADOS. Teto 0,50/0,70 REJEITADO**
  (sem ganho de diff em v05, borda cresce).
- **Naturalidade v2:** desloc_rel sozinho não prevê "estranho" — o
  limiar validado é ~0,20 rel em close-ups (v02: 0,219 estranho,
  0,16–0,18 natural) e >0,50 aceitável em rostos pequenos (v05); o
  teto 0,35 continua como teto validado.

## §3 Detector de perfil (E-V11-2)

`testar_v11.py --exp perfil` + fallback. JSON
`resultados_v11_perfil.json` +
`resultados_v11_perfil_fallback.json`.

- **Bundle vs avulso:** o `face_landmarker.task` contém
  `face_detector.tflite` (229.746 B, md5 `a3dd6ec3…`) — **byte-
  idêntico** ao BlazeFace short-range avulso. O detector do bundle É
  o BlazeFace short-range.
- **Espelho:** v01 0%, v03 20,5% (pior que 37,3%), v07 24,0% (pior
  que 65,7%). Sem viés de direção. Rejeitado.
- **Rotação ±20°/±30°:** v01 máx 7,0%, v03 máx 9,0%, v07 máx 17,0%
  — tudo pior que a base. Rejeitado.
- **Haar de perfil** (já vem no opencv-contrib-python): caixas v01
  0%, v03 61%, v07 10,5%; recorte→landmarker v03 28% (margem 2,0).
  **Mas ms_caixa 308–531 ms/quadro** — 12× o orçamento. Rejeitado.
- **BlazeFace curto** (mesmo modelo do bundle): caixas v01 89,5%,
  v03 100%, v07 81% (ms_caixa ~3 ms); recorte→landmarker: v01
  0–0,5%, v03 22% (margem 1,2), v07 2,5–12%.
- **BlazeFace full-range BLOQUEADO:** arquivo baixado
  (`programa/modelos/blaze_face_full_range.tflite`, 1.083.786 B,
  md5 `5de376fc…` — strings confirmam o modelo genuíno "Full Range
  Face Detection", CenterNet, 2020-12-14), mas o grafo FaceDetector
  do mediapipe 0.10.32 falha (`TensorsToDetectionsCalculator...
  RET_CHECK failure (raw_box_tensor->shape().dims[1])==(num_boxes_)`).
  Testá-lo exige mediapipe mais novo (fora do .venv pinado) ou
  pipeline TFLite direto — item para v1.2+.
- **Fallback RostoPerfil** (base → BlazeFace curto + recorte com
  margem → landmarker no recorte, 200 quadros): margem 1,2: v01 0%,
  v03 39,0% (base 37,3%), v07 67,0% (base 65,7%). Margem 2,0: v03
  33,5%, v07 70,5%, v01 41,0% — **os 41% são artefato**: o harness
  conta reuso de landmarks velhos (<0,25 s) como detecção; checagem
  direta: base 0/200, fallback 179× ok 1× em v01.
- **Veredito:** o gargalo é o **landmarker (FaceMesh), não o
  detector** — o BlazeFace curto acha a caixa em 89,5–100% dos
  quadros de perfil, mas o landmarker no recorte devolve landmarks
  em 0–22%. O fallback recupera 0–6,5% dos quadros e não move a
  detecção. **Nada adotado no programa; `RostoPerfil` fica só no
  script de experimento.** Itens para v1.2+: full-range com mediapipe
  novo/TFLite direto; ou aceitar o limite (igual ao AICONTACT —
  trava de cabeça, plano B cobre em warp/geometric).

## §4 Gravação 1920 antes de ligar por padrão (E-V11-3)

`testar_v11.py --exp gravacao` (loop manual, v04, 120 quadros) +
`--exp gravacao_fim_a_fim` (main() de verdade sob xvfb, 300 quadros,
4 passadas: 1920 off/on × sem/com janela). JSON
`resultados_v11_gravacao_loop.json` +
`resultados_v11_gravacao_fim_a_fim.json`.

Loop manual (ms_total / ms_gravar):

| | ms_total média / p90 | ms_gravar média / p90 | descartes | arquivo (120 q) |
|---|---|---|---|---|
| 640 | 16,68 / 37,14 | 0,13 / 0,15 | 0 | 1.846.608 B |
| 1920 | 30,15 / 72,79 | 5,62 / 8,81 | 0 | 4.865.447 B |

Fim a fim (p90, 275 quadros gravados):

| | sem janela | com janela |
|---|---|---|
| 1920 off (640) | 49,97 ms | 52,88 ms |
| 1920 on | 75,15 ms | **77,62 ms** |

- O custo não é só o resize no loop (~5,6 ms): a thread do encoder
  FFmpeg a 1920×990 compete com o detector pela CPU (nesta VM, 1,5
  CPU compartilhada) — o p90 fim a fim sobe ~25 ms.
- **Decisão: `gravacao_1920` fica False por padrão.** A gravação
  1920 continua como opção; ligar por padrão estouraria a meta mesmo
  sem janela (75,15 ms). O custo fim a fim no PC do Tony entra no
  E7 (pergunta 6 do roteiro, opcional, 2ª rodada).

## §5 E7 — preparação do teste ao vivo

Pasta `teste_ao_vivo/` (o teste em si só o Tony executa no PC dele,
A16):

- `ROTEIRO_E7.md`: preparação (copiar teste-02 + .venv; instalar OBS
  Virtual Camera ou a nossa; webcam livre; luz normal + trecho com
  luz fraca), teste em 2 fases de 60 s × 3 repetições, teste na
  reunião ("você está me vendo olhar para a câmera?"), 7 perguntas
  (1. p90 fim a fim com janela < 33 ms no Xeon? 2. o que domina os
  quadros de detecção? 3. detecção ao vivo parecida com a dos vídeos?
  4. overlay corrige ao vivo como nos vídeos? 5. 1280×720 aguenta?
  6. gravação 1920 pesa ao vivo? 7. a outra pessoa vê o contato? —
  a pergunta principal), o que mandar de volta (3 JSONs + resposta
  da pergunta 7 + qualquer coisa estranha), tabela de "se algo der
  errado".
- `medir_e7.py`: fase 1 loop direto (webcam → Rosto + Corretor
  overlay) + fase 2 `main()` de verdade com janela e câmera virtual.
  **Atualizada na v1.1 para a janela única:** a fase 2 não falsifica
  mais `cv2.waitKey`/`imshow` (não existem mais no loop) — o fim
  vem por `pedir("sair")` após `segundos`, e os intervalos vêm de
  `mostrar_previa_bgr`; rede de segurança com `waitKey` caso a
  janela não abra (cai para `--duas-janelas`). Teste seco aqui
  (v04 no lugar da webcam, 5 s): 122 quadros, p90 43,91 ms — o
  mesmo patamar da janela única nesta VM (§6).
- `rodar_e7.bat`: procura o Python do projeto (`.venv` ou PATH),
  roda `medir_e7.py --segundos 60`, pausa no fim.
- `teste_ao_vivo/resultados/` criada (vazia — os JSONs só existirão
  após o Tony rodar).

## §6 Janela única — uma janela só, igual à dele (adendo do Silvio)

**O problema (print do Silvio, 2026-12-05 ~06:09):** o nosso eram
DUAS janelas separadas — prévia OpenCV ("Contato Visual 1.1") +
painel tkinter cinza ("Contato") — enquanto o dele é UMA janela só:
vídeo à esquerda, painel Settings à direita. Ordem do Silvio:
ser iguais em tudo.

**O que mudou** (`programa/janela_controle.py`,
`programa/contato_visual.py`):

- A prévia vive DENTRO da janela (Label com PhotoImage, atualizado
  pela thread da janela a ~30 fps); a janela OpenCV não existe mais
  no modo padrão. O modo antigo continua atrás de
  `--duas-janelas` (e como fallback automático se o Tk não abrir).
- O loop de vídeo entrega cada quadro com
  `mostrar_previa_bgr(previa)` (só guarda a referência — sem copiar
  pixels, sem converter no caminho crítico) e lê as teclas com
  `ler_tecla()` (fila alimentada pelos atalhos da janela — sem
  `cv2.waitKey`). Teclas dentro de Entry/Spinbox são texto, não
  atalho (sem isso, digitar o nome da câmera ligaria e desligaria
  coisas).
- A conversão BGR→PhotoImage usa Pillow (ImageTk, já vem no .venv
  pinado); sem Pillow, cai para PPM via `tk.PhotoImage` (só stdlib +
  cv2). **Pulo adaptativo:** se uma conversão demorar > 8 ms, a
  janela pula as 2 próximas atualizações (a prévia congela um
  instante e volta sozinha) — para não pesar no loop quando a thread
  da janela está sem CPU/GIL.
- **Ordem do painel = a dele** (`LAYOUT_AICONTACT.md` §1.2): Fonte
  de vídeo → Cor da íris (lentes) → Brilho dos olhos (overlay) →
  Resolução → Tela dividida → Contorno do rosto → Contato (com a
  contagem 5:00 junto do botão de estado, como o countdownText dele)
  → Temporização → Calibração → Proteções → Câmera → Câmera virtual
  → Centro e olhar para baixo → Prévia e saída → Estado. O painel
  rola (são mais seções que cabem na altura); o vídeo fica fixo.
  Bug achado pelo print: um rótulo comprido alargava o painel para
  ~770 px e os controles sumiam para a direita — corrigido (a
  largura do painel interno acompanha a do canvas + `wraplength`).
- A splash (2,5 s) vai para o Label do vídeo da janela única, que
  nasce antes do detector carregar.
- Print da janela única: `print_v11_unica.png` (vídeo v02, warp,
  corrigindo 70%, contagem 04:53, contorno verde).
- Testes: `testar_janela_unica.py` (p90 fim a fim com a janela
  única) + seção 6 em `testar_v11_testes.py` (ordem das seções,
  prévia vira imagem, teclas, Entry, pulo adaptativo).

**Medição — p90 fim a fim (v04, 300 quadros, regime após 30):**

| Modo | média | p50 | p90 | conversão da prévia (média / p90) |
|---|---|---|---|---|
| Sem janela nenhuma | 19,04 | 20,37 | 30,85 | — |
| Duas janelas (COM painel) | 19,06 | 20,60 | **30,20** | — |
| Única, Pillow 33 ms | 20,08 | 18,25 | 47,93 | 2,94 / 4,26 |
| Única, Pillow 33 ms (2ª) | 19,64 | — | 46,52 | 4,04 / 15,33 |
| Única, PPM 33 ms | 21,78 | — | 48,75 | 7,38 / 12,59 |
| Única, Pillow 66 ms | 18,86 | — | 42,45 | 6,92 / 25,28 |
| Única, Pillow 33 ms + adaptativo | 19,62 | — | 44,57 | **2,75 / 4,14** |
| Única, Pillow 66 ms + adaptativo | 18,82 | — | **39,97** | 6,04 / 24,21 |
| Única, SEM prévia (100000 ms) | 17,86 | — | 35,96 | — |

- **Custo médio da janela única: +0,75–1,04 ms/quadro** (média em
  regime) — desprezível. O problema é a CAUDA: o p90 vai a
  39,97–47,93 ms (duas janelas: 30,20 ms).
- **Investigação (o que pesa, medido):** (1) PPM é PIOR que Pillow
  (conversão 7,38 vs 2,94 ms) — Pillow fica como caminho principal.
  (2) Acelerar a prévia para 66 ms ajuda um pouco (42,45), o pulo
  adaptativo deixa a conversão rápida e estável (p90 4,14 ms), mas
  o p90 do loop fica em 44,57 ms. (3) Mesmo SEM nenhuma atualização
  de prévia, a janela única dá p90 35,96 ms — a mera presença da
  thread Tk (+ _atualizar_rotulos) custa ~+5 ms na cauda. (4) O
  resto é a conversão + o redesenho X do Label competindo com o
  detector por esta VM de **1,5 CPU compartilhada** + Xvfb (render
  por software): a conversão em si é rápida (média 2,75 ms), mas a
  thread Tk fica sem GIL/CPU em rajadas (conversão p90 15–25 ms em
  algumas corridas) e isso cai em cima dos quadros de detecção
  (que já são os mais lentos, ~30 ms) — 30 + 15 ≈ 45 ms, que é o
  p90 medido.
- **Veredito:** a janela única FICA (ordem do Silvio — a interface
  tem que ser igual à dele; voltar para duas janelas não é opção).
  O p90 acima de 33 ms **nesta VM** é efeito da contenção medida
  acima, não do pipeline (o pipeline é o mesmo: corrigindo %
  idêntico, §7). O PC do Tony tem Xeon E5-2630 v3 (6 núcleos / 12
  threads) + render nativo do Windows (sem Xvfb) — a contenção que
  infla a cauda aqui tende a sumir lá. **O E7 tem que medir o p90
  com a janela única no PC dele e decidir** (pergunta 1 do roteiro
  E7). Se lá também estourar, o caminho é reduzir o trabalho da
  thread Tk (prévia menor para a tela, ex.: 480×360, ou atualização
  a 15 fps por padrão) — não voltar para duas janelas.
- Arquivos: `indicadores/resultados_janela_unica*.json` (7
  corridas), `resultados_janela_v11_duas.json`,
  `testar_janela_unica.py`, `print_v11_unica.png`.

## §7 Números v1.1 vs v1.0 (harness, 7 vídeos, 300 quadros)

`.venv` pinado, mediapipe 0.10.32. Corrigindo % e detecção idênticos
à v1.0 em todos os vídeos e modos (2 corridas do harness v1.1).

| Vídeo | det | warp corr / diff / ms | overlay corr / diff / ms |
|---|---|---|---|
| v01 | 0,0% | 0,0% / 0,00 / 10,2 (v1.0 9,9) | 0,0% / 0,00 / 10,2 (9,9) |
| v02 | 100% | 100% / 3,71 / 11,6 (12,6) | 67,3% / **2,09** (1,99) / 11,7 (11,9) |
| v03 | 37,3% | 0,0% / 3,59 (3,61) / 11,4 (10,7) | 0,0% / 2,90 / 10,0 (9,4) |
| v04 | 100% | 95,3% / 2,81 (2,80) / 13,0 (12,5) | 82,3% / **2,22** (2,15) / 12,0 (12,0) |
| v05 | 96,0% | 90,6% / 2,28 (2,27) / 11,4 (11,5) | 67,2% / **2,43** (2,40) / 10,3 (10,4) |
| v06 | 99,3% | 86,7% / 4,65 (4,63) / 14,5 (14,7) | 54,0% / **3,43** (3,26) / 14,4 (14,4) |
| v07 | 65,7% | 0,0% / 2,86 (2,82) / 13,0 (12,4) | 0,0% / 0,15 / 8,0 (7,8) |

- ms/quadro no harness: 8,0–14,5 ms (2ª corrida; 1ª corrida
  10,0–19,4 ms — a diferença é carga da máquina entre corridas, não
  o código: corrigindo/diff são idênticos nas duas, e o único
  trabalho novo por quadro no pipeline é uma multiplicação do fator
  do olhar).
- Gravação (harness, v04): FFmpeg 120/120, 0 descartes, gravar
  0,08 ms; FFmpeg 1920: 120/120, 0 descartes, gravar 4,22 ms
  (p90 4,09, max 49,59), final 1920×990 h264+aac.
- p90 fim a fim: duas janelas 30,20 ms (v1.0: 30,07 ms) — dentro da
  meta; janela única 39,97–47,93 ms nesta VM — ver §6.
- Testes unitários: `testar_v10_testes.py` 35/35;
  `testar_v11_testes.py` 33/33 (inclui a seção 6 da janela única).
  Bug de teste corrigido no caminho: o teste do padrão
  `overlay_olhar_fator` esperava 1.0 e a decisão E-V11-1 adotou 1.5.
- Código v1.1: `contato_visual.py` (VERSAO 1.1, `--help` mostra
  "Contato Visual 1.1", novas opções `--backend-camera` e
  `--duas-janelas`), `janela_controle.py` (janela única),
  `testar_teste02.py`, `testar_v10.py`, `testar_v10_testes.py`,
  `testar_v11.py`, `testar_v11_testes.py`, `testar_janela.py`,
  `testar_janela_unica.py`, `teste_ao_vivo/medir_e7.py` — py_compile
  OK. Arquivos: `resultados_teste11.json`, `quadros_v11/` (126 PNGs
  + `olhar/`), `resultados_janela*.json`, `resultados_v11_*.json`,
  `print_v11_unica.png`.

## §8 O que ficou para v1.2 (R-C9)

- **E7 — teste ao vivo no PC do Tony** (único item que fecha v0.4
  até v1.1; não executável aqui, A16): p90 fim a fim COM a janela
  única no Xeon (pergunta 1 — decide se o p90 de §6 é contenção
  desta VM ou problema real), ms a 1280×720, gravação 1920 ao vivo,
  câmera virtual (OBS e, depois, a nossa).
- **Detector de perfil:** testar o BlazeFace full-range com
  mediapipe mais novo (fora do .venv pinado) ou pipeline TFLite
  direto; ou aceitar o limite (igual ao AICONTACT).
- **Câmera virtual própria:** compilar/instalar/validar no PC do
  Tony DEPOIS do E7 (`camera-virtual/` pronto).
- **Gravação 1920 por padrão:** só depois do E7 medir o custo ao
  vivo (aqui fica False).
- **p90 da janela única:** se o E7 mostrar estouro também no PC do
  Tony, reduzir o trabalho da thread Tk (prévia menor ou 15 fps) —
  sem voltar para duas janelas.
- **NÃO FAZER (sempre):** painel de debug `ModalButton`, IAP,
  PayPal/conta/trial.
