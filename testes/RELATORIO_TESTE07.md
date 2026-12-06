# RELATÓRIO — teste-02 v0.7 (R-C4) + fechamento da R-C3

Data: 2026-12-05. Base: AICONTACT Rodada A3 (A60/A61/A62/A63).
Medido nos 7 vídeos, mesmas condições da v0.6 (passo 1, threads 1,
pular 1, max 300 quadros). Meta: < 33 ms/quadro. Nada piorou.

## 1. O que foi feito (2 itens [N] da lista de prioridades)

### 1.1 Fade de 0,5 s no overlay (A60/A62)

A rampa de entrada/saída do overlay agora é a curva dele, não mais
a rampa de 150 ms:

- Alfa linear, passo 0,2 a cada 0,1 s (5 passos, 0,5 s); sem clamp
  interno — o último passo vai a 1,2 (entrada) ou −0,2 (saída),
  como o dele; o uso corta em [0, 1]. Só o alfa muda, RGB
  preservado; o deslocamento da íris continua com a força cheia.
- Fechar o olho some na hora (`Immediately`, tipo 1) e guarda o
  tipo; perder o alinhamento (cabeça torta, pausa, oclusão, olhar
  longe) some devagar (`Gradually`, tipo 0); voltar a olhar aparece
  com o último tipo usado (`lastFadeType`).
- A rampa de 150 ms continua valendo para warp/geometric — o fade
  só vale no overlay (o plano B não usa fade, para não quebrar o
  que a v0.6 mediu).

Medido (modo overlay, 7 vídeos):

| Vídeo | fade máx | passos | some na hora | entrada (mediana) | entradas |
|---|---|---|---|---|---|
| v02 | 1,2 | 13 | 0× | 0,4 s | 1 (0 imediatas) |
| v04 | 1,2 | 41 | 0× | 0,03 s | 3 (2 imediatas) |
| v05 | 1,2 | 27 | 0× | 0,4 s | 2 (1 imediata) |
| v06 | 1,2 | 27 | 0× | 0,4 s | 2 (1 imediata) |
| v01/v03/v07 | 0,0 | 0–2 | 0× | — | 0 (overlay não desenha) |

- A entrada gradual medida é 0,4 s contra 0,5 s nominal dele — a
  diferença é a quantização em quadros (passo a cada 3 quadros a
  30 fps; o alfa chega a 1,0 no 5º passo). Mesma curva.
- A mediana do v04 é 0,03 s porque 2 das 3 entradas foram
  imediatas: depois de piscar, o último tipo era Immediately e o
  olho reaparece na hora — exatamente a máquina dele (A62). O
  contador "some na hora" ficou 0× porque as piscadas caíram
  durante a pausa (fade já estava em 0); o `lastFadeType` é
  guardado mesmo assim, como no dele.
- Em v03/v07 o fade fica em 0 (o overlay não desenha com a cabeça
  virada — mesmo limite do AICONTACT). Os passos [1, 1] / [1, 2]
  são o passo de −0,2 com o fade já em 0 (o sem-clamp dele).

### 1.2 Gravação da sessão (A61/A63)

Tecla R (a mesma dele) grava a SAÍDA — com o efeito, não a webcam
crua. A tecla R era "apagar calibração" e passou para a tecla X
(teclado, janela e texto de ajuda atualizados).

- Vídeo: FFmpeg se presente (rawvideo → H.264 CRF 18, o mesmo
  comando dele), senão `VideoWriter` do OpenCV.
- Áudio: faixa silenciosa 48 kHz estéreo — igual ao dele: a
  Rodada A4 (A64, concluída durante esta versão) provou que o
  .wav dele capta silêncio (zero `Microphone` no IL inteiro; só
  cliques curtos de UI). Nada a mudar: o nosso já grava silêncio.
- Pasta: `Vídeos/ContatoVisual/Gravacoes` (no Windows, a do
  usuário). Nome: `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios).
- Ao parar, junta vídeo + áudio num mp4 final com nome NOVO
  (como o dele); os intermediários são APAGADOS após o mux
  (correção C-A10 da Rodada A4: a A3 dizia que ficavam, mas o
  `VideoMergeThreadFunction` apaga os dois logo após juntar —
  só o mp4 final fica). Sem FFmpeg, o vídeo final é renomeado
  para o padrão (não há wav).
- Botão "Gravar / parar gravação (R)" na janela de controle.

Medido (v04, overlay, 120 quadros — rodada final):

| Método | enfileirar (média / p90 / máx) | escritos | descartados | final | streams | duração |
|---|---|---|---|---|---|---|
| FFmpeg | 0,22 / 0,09 / 17,57 ms | 120/120 | 0 | 1.706.661 B | h264 + aac | 4,0 s |
| OpenCV | 0,08 / 0,09 / 0,44 ms | 120/120 | 0 | 850.336 B | mpeg4 (só vídeo) | 4,0 s |

- Nome no padrão nos dois métodos; intermediários apagados nos
  dois (verificado: `intermediarios_ficam = False`); arquivo
  final verificado com ffprobe (o da sonda: h264 + aac, 1,0 s,
  30 quadros).
- A escrita roda numa thread própria com fila (máx 60 quadros):
  o loop de vídeo só enfileira e nunca trava esperando o
  codificador. Isso foi uma correção no caminho: escrevendo
  direto no pipe, o 1º quadro travava 256 ms e outros até 46 ms
  quando o FFmpeg não acompanhava — estouraria os 33 ms. Depois
  da thread: p90 0,09 ms nos dois métodos (o máx de 17,57 ms no
  FFmpeg foi 1 quadro em 120, dentro do orçamento). Se a fila
  encher, o quadro é descartado e contado (0 descartes medidos).

## 2. Antes/depois — nada piorou (comparação com a v0.6)

Corrigindo % IDÊNTICO à v0.6 nos 7 vídeos, nos 3 modos:

| Vídeo | warp v0.6 → v0.7 | overlay v0.6 → v0.7 | total v0.7 (todos os modos) |
|---|---|---|---|
| v01 | 0,0% → 0,0% | 0,0% → 0,0% | 7,3–9,3 ms |
| v02 | 100% → 100% | 67,3% → 67,3% | 10,1–11,4 ms |
| v03 | 0,0% → 0,0% | 0,0% → 0,0% | 8,4–9,5 ms |
| v04 | 95,3% → 95,3% | 82,3% → 82,3% | 9,9–11,6 ms |
| v05 | 90,6% → 90,6% | 67,2% → 67,2% | 8,8–10,6 ms |
| v06 | 86,0% → 86,0% | 53,3% → 53,3% | 13,0–14,4 ms |
| v07 | 0,0% → 0,0% | 0,0% → 0,0% | 7,3–10,9 ms |

- Plano B idêntico (v03 414×, v07 576×, v06 84×, v05 56×, v04 22×).
- Olho mudou (overlay): v02 1,5; v04 1,16; v05 1,02; v06 1,22 —
  mesma faixa da v0.6 (1,11–1,54). Luminância do olho quase
  inalterada (ex.: v04 86,88 → 86,77).
- Total por quadro subiu no máximo 0,8 ms num vídeo (v06 warp
  13,6 → 14,4 ms) — variação entre rodadas, não o fade (o caminho
  do warp não foi tocado). Tudo abaixo de 33 ms com folga.

## 3. Fechamento da R-C3 — ms/quadro COM a janela aberta

Medido com o programa de verdade (`testar_janela.py`, sob X
virtual, câmera = vídeo v04, 277 quadros, sem câmera virtual):

| Passada | média | p50 | p90 | máx |
|---|---|---|---|---|
| SEM janela | 12,48 ms | 8,59 ms | 32,27 ms | 45,92 ms |
| COM janela | 13,09 ms | 8,97 ms | 34,36 ms | 44,73 ms |
| **Custo da janela** | **+0,61 ms** | +0,38 ms | +2,09 ms | — |

- A janela custa +0,61 ms/quadro na média — como projetado
  (só leituras de dicionário com trava, uma vez por quadro).
- O p90 COM janela (34,36 ms) passa 1,4 ms da meta — mas SEM
  janela já é 32,27 ms: o p90 é dominado pelos quadros em que o
  detector roda (~14 ms p90) + correção + `imshow` sob X virtual,
  não pela janela. Tirar a janela não resolveria. Em uso ao vivo
  a 30 fps o ritmo é dado pela câmera; o processamento típico
  (p50) é 9 ms. Registrado como observação, não como bloqueio.
- R-C3 FECHADA. R-C4 (v0.7) CONCLUÍDA.

## 4. Bugs achados e corrigidos no caminho

1. **Medição da entrada do fade** (`_tempo_fade_entrada`): cada
   quadro com fade em 1,0 contava como uma "entrada" de 1 quadro
   — a mediana saía 0,04 s em vez de 0,5 s. Corrigido com máquina
   de estados (só conta outra entrada depois do fade voltar a 0).
2. **Nome final no caminho OpenCV**: o final ficava com o nome
   do intermediário (`-video.mp4`), fora do padrão. Agora é
   renomeado para `data-hora-XXXXX.mp4` (como o dele).
3. **Gravação travando o loop**: escrita direta no pipe do
   FFmpeg travava até 256 ms (1º quadro) e 46 ms (outros).
   Corrigido com thread + fila (máx 0,78 ms no loop).
4. **Descrição do `--help` e título da janela** ainda diziam
   "Contato Visual 0.6" — agora usam a versão.

## 5. O que ficou faltando

- **E7 — teste ao vivo no PC do Tony** (único item que falta
  para fechar v0.4, v0.5, v0.6 e v0.7; não executável aqui, A16).
- **A64 RESOLVIDO pela Rodada A4 durante esta versão**: o áudio
  dele é silêncio — o nosso (faixa silenciosa) já está igual.
  Nada a fazer na gravação.
- Tempo real em resolução 2–4 MP não medido aqui (sem webcam);
  640×480 continua o padrão por ser o mais leve no Xeon.
- R-C5 (v0.8): os 6 itens [N] da Rodada A4/A67 (cor da íris e
  lentes 1–4, tela dividida, modo arquivo de vídeo, mensagem de
  centro, botões de câmera na janela, expandir ao olhar para
  baixo) + o p90 fim a fim (observação da R-C3: quadros de
  detecção perto do limite — o `pular` automático pode segurar
  em 1 em vez de cair para 0).

## 6. Arquivos

- `programa/contato_visual.py` v0.7 (+ backup v0.6
  `contato_visual_v06.py`, `testar_teste02_v06.py`)
- `programa/janela_controle.py` (botão Gravar, apagar virou X)
- `testar_teste02.py` (v0.7: fade + gravação + comparação v0.6)
- `testar_janela.py` (R-C3: ms/quadro com/sem janela)
- `indicadores/resultados_teste07.json` + `resultados_janela.json`
- `indicadores/RELATORIO_TESTE07.md` (este) + `quadros_v07/`
  (108 PNGs antes/depois)
- Nada copiado de código/modelo/ativo proprietário dele ou do
  Maxine; nada de gasto, nada apagado, nada ao GitHub.
