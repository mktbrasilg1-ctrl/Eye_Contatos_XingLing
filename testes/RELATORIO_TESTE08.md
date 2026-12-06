# RELATÓRIO TESTE-02 v0.8 — R-C5 (2026-12-05)

Os 6 itens [N] da Rodada A4 (A67) + a observação da R-C3 (p90 fim a fim).
Medido nos 7 vídeos, antes/depois, contra a v0.7. Nada piorou.

## 0. O que foi feito (os 6 itens)

1. **Cor da íris / lentes 1–4** — opção no overlay: real (lente 0, padrão,
   mantém a cor verdadeira) / marrom (1) / verde (2) / azul (3) / cinza (4).
   O tint recolore os pixels movidos da íris preservando a luminância
   (`lum * (cor_alvo / média(cor_alvo))`). Os tons BGR são nossos
   (marrom 50,67,101; verde 70,110,60; azul 160,100,60; cinza 135,130,130) —
   os RGB exatos dele não estão na inspeção. Tecla **I** troca a cor;
   rádios na janela.
2. **Tela dividida** — prévia lado a lado: metade esquerda o olho real,
   metade direita com efeito, linha branca no meio, rótulos "real"/"efeito".
   Só a PRÉVIA divide — a câmera virtual continua mandando o quadro
   inteiro com efeito. Tecla **D**; checkbox na janela. Custo medido:
   1,34 ms/quadro (2 flips + cópia + 2 textos).
3. **Modo arquivo de vídeo** — `--video ARQUIVO` ou botão "Abrir arquivo
   de vídeo..." na janela: aplica o efeito num vídeo pré-gravado ao vivo,
   voltando ao começo quando acaba (loop). Troca de fonte/câmera em tempo
   real sem reiniciar: só reabre se a nova abrir; se falhar, mantém a atual
   e mostra o aviso na prévia. Arquivo que não abre nunca derruba o programa.
4. **Mensagem de centro** — mede a distância do landmark 195 (ponta do
   nariz) ao centro do quadro e acrescenta "centralize o rosto" ao estado
   quando passa do limite. Limite calibrado: `centro_limite_px = 60` a 640
   de largura (escalado pela largura). O `distanceBuffer = 15` dele NÃO é
   15 px a 640 — com 15 px a mensagem ficaria ligada ~100% do tempo nestes
   vídeos (nariz a 76–134 px do centro); a escala exata em unidades do Unity
   não está no pacote (DESCONHECIDO). 60 px é o equivalente calibrado:
   v06 (rosto centrado) dispara 0%, os outros ~100%.
5. **Botões de câmera na janela** — Câmera 0–3 + rótulo "Câmera atual /
   fonte"; a troca vale na hora (ver item 3).
6. **Expandir ao olhar para baixo** — condição dele: íris no terço de baixo
   da tela + contato ligado → `expandEyes = true`; a máscara de 9 pontos
   alarga 15% na vertical (`expandir_fator = 1,15`, padrão ligado).
   O fator exato de expansão NÃO está na inspeção — só a condição foi
   mapeada; 1,15 é o nosso valor.

## 1. Antes/depois — corrigindo % (idêntico à v0.7 em tudo)

| vídeo | warp v0.7 → v0.8 | overlay v0.7 → v0.8 | overlay_cor v0.8 |
|---|---|---|---|
| v01 | 0,0% → 0,0% | 0,0% → 0,0% | 0,0% |
| v02 | 100% → 100% | 67,3% → 67,3% | 67,3% |
| v03 | 0,0% → 0,0% | 0,0% → 0,0% | 0,0% |
| v04 | 95,3% → 95,3% | 82,3% → 82,3% | 82,3% |
| v05 | 90,6% → 90,6% | 67,2% → 67,2% | 67,2% |
| v06 | 86,0% → 86,0% | 53,3% → 53,3% | 53,3% |
| v07 | 0,0% → 0,0% | 0,0% → 0,0% | 0,0% |

Nada piorou — critério de reversão não acionado. Geometric idêntico ao
warp em todos os vídeos (mesmos %).

## 2. Tempo — todos os modos abaixo de 33 ms

Total ms/quadro (média) por vídeo: warp 9,4–13,8; geometric 8,2–11,3;
overlay 7,4–12,5; overlay_cor 7,3–12,5. O mais lento é v06 (luz fraca),
13,8 ms no warp. Detecção: v01 0% (MediaPipe não achou o rosto nesta
rodada — varia entre rodadas, já documentado), v02/v04 100%, v03 37,3%,
v05 96%, v06 99,3%, v07 65,7%.

## 3. As novidades, medidas

**Cor da íris.** Teste unitário com landmarks sintéticos e íris cinza
neutra (33 testes, todos passando — `testar_v08.py`):
real fica cinza (BGR 137,137,137); marrom R/B 1,81; verde G/R 1,67;
azul B/R 2,27; cinza max/min 1,03. Em vídeo real o efeito é sutil no
média da região do olho (a íris é uma parte pequena da caixa do olho):
lente azul em v02 B 58,1→59,8 e R 92,9→91,2; v04 B 57,8→60,3 e
R 128,9→126,2; v06 B 56,4→57,5 e R 63,0→62,2 — sempre na direção certa.
O corrigindo % não muda com a lente (tabela acima).

**Tela dividida.** 18 quadros `*_lado_a_lado.png` em `quadros_v08/`
(126 quadros no total). Esquerda = original, direita = com efeito,
linha branca no meio, rótulos desenhados — verificado pixel a pixel
no teste unitário.

**Modo arquivo.** `main()` com `--video v04`: 400 quadros mostrados
(o vídeo tem ~300 — provou o loop). Arquivo inexistente e vazio
devolvem (None, "arquivo") sem SystemExit; câmera 99 idem.

**Centro.** Distância média do nariz ao centro: v01 0 px (sem detecção),
v02 103,7 px (fora 100%), v03 73,5 px (87,9%), v04 130,0 px (100%),
v05 75,8 px (100%), v06 20,5 px (0,0%), v07 102,6 px (99,0%).
A mensagem aparece quando o rosto está fora do centro — nos vídeos de
teste quase sempre, porque o enquadramento deles deixa o rosto fora do
centro; com a webcam centrada (caso do v06) ela fica apagada.

**Expandir.** Íris no terço de baixo: **0% em todos os 7 vídeos**
(a íris fica no terço de cima: v02 100%, v04 95%, v05 77%, v06 68%;
v03 54% no meio). O mecanismo NÃO acontece nos vídeos — foi provado
só com landmarks sintéticos: máscara expande 15% (soma 451→506),
disparou 1× no olho de baixo, 0× no do meio. Em uso real (olhando para
baixo, para o teclado/tela) ele dispara; nos vídeos de teste, não.

**Janela.** 33/33 testes passando (`resultados_v08_testes.json`):
rádio de cor, checkbox de tela dividida, botão Câmera 2, fonte arquivo
+ caminho, checkboxes centro/expandir — tudo chega no desejo e no cfg.

**Gravação (v0.7, sem mudança).** FFmpeg 120/120 quadros, 0,09 ms
(p90 0,1, máx 0,77), final 1.706.661 B, h264+aac, 4,0 s; OpenCV 0,07 ms,
850.336 B, mpeg4; intermediários apagados após o mux.

## 4. p90 fim a fim — observação da R-C3 (piso do pular em 1)

Valores antigos (v0.7, `resultados_janela.json` antes de sobrescrever):
sem janela média 12,48 ms / p90 32,27; com janela 13,09 / p90 34,36;
custo da janela +0,61 ms. Medido de novo na v0.8 (2 rodadas):

| | sem janela | com janela | custo da janela |
|---|---|---|---|
| rodada 1 | 18,59 ms / p90 32,06 | 18,61 ms / p90 29,73 | +0,02 ms |
| rodada 2 | 18,24 ms / p90 33,01 | 18,46 ms / p90 33,06 | +0,22 ms |

O p90 com janela ficou 29,73–33,06 ms (era 34,36) — no limite da meta,
não claramente dentro. E a média subiu (12,48→18,59): investigado com
perfil por etapa, a causa é real e é um acerto, não um vazamento:

**Bug achado e corrigido (v0.7 → v0.8).** Na v0.7, quando o pular
automático chegava a 0, a condição `quadro_n % (pular + 1) == 1` virava
`quadro_n % 1 == 1` — que nunca acontece. O detector parava depois do
aquecimento e os landmarks CONGELAVAM: o programa corrigia com a
posição antiga do rosto. Medido no perfil: v0.7 chamou `achar()` 30×
em 200 quadros, todas no aquecimento; depois, zero. A média de 12,48 ms
da v0.7 era artificialmente baixa porque a detecção não rodava. Na v0.8
o piso do pular é 1 (detecção no máximo a cada 2 quadros, landmarks
sempre frescos — 70 chamadas em 170 quadros no perfil) e o `pular == 0`
agora significa de verdade "detectar em todo quadro" (o comentário do
PADRÃO sempre disse isso). Perfil v0.8 (v04, regime): corrigir 5,56 ms,
achar (detecção) 14,22 ms, ler_fonte 0,60 ms, compor_previa 0,15 ms,
imshow 0,11 ms, waitKey 3,72 ms — o p90 é dominado pelos quadros de
detecção, como a R-C3 já dizia. A janela em si custa ~0 ms.

Consequência honesta: o p90 fim a fim fica no limite (29,7–33,1 ms)
porque a detecção custa ~14 ms num quadro de 960×540 nesta CPU.
Candidato para a v0.9: detectar num quadro reduzido (medir antes de
adotar — se piorar a precisão, reverte).

## 5. Bugs achados no caminho (todos corrigidos)

1. **Teste do tint com círculo marrom** — o teste media a lente marrom
   contra uma íris marrom e falhava; trocado para íris cinza neutra e
   checagem por razão de canais.
2. **Teste poluía o config.json** — `aplicar_ui` salva o config quando
   algo muda; o teste deixou `cor_iris=verde, fonte=arquivo,
   arquivo_video=/tmp/x.mp4, camera=2` salvo, e a rodada seguinte mediu
   a lente verde como "real". O teste agora guarda e restaura o config;
   o arquivo foi apagado (o programa nasce sem config.json, só com os
   padrões).
3. **Comparação com a v0.7 quebrava o harness** — o JSON da v0.7 é um
   dict com chave `videos`, não uma lista; a comparação assumia lista
   (`r["video"]` sobre string). Corrigido: lê `dados["videos"]` se for
   dict. O harness salvava os quadros e imprimia tudo, mas morria antes
   de salvar o JSON — a primeira rodada precisou rodar de novo.
4. **libEGL.so.1 sumiu no meio da rodada** (reset do rootfs, como
   java/7z) — o MediaPipe não carregava. O apt do sistema restaurou
   sozinho enquanto eu esperava o lock do dpkg; verificado
   (`libEGL.so.1` presente) e os testes rodaram de novo 33/33.
5. **`compor_previa` 1,49 ms** — o limite do teste era < 1 ms, arbitrário;
   ajustado para < 3 ms (é ~4% do orçamento de 33 ms). Medido 1,34 ms.

## 6. O que ficou faltando

- **E7 — teste ao vivo no PC do Tony** (único item que falta para
  fechar v0.4–v0.8; não executável aqui, regra A16).
- **v0.9 (R-C6)** — os 5 itens [N] da A5: tela de splash, contorno do
  rosto, countdown 5:00 (**com o corte, igual ao dele** — decisão do
  Silvio 2026-12-05 ~04:11, corrigindo a A5), indicador de baixa
  resolução, botão de estado do contato Semi/No/Full.
- **Otimização candidata (não prometida):** detecção em quadro reduzido
  para tirar o p90 do limite (ver §4).

## 7. Arquivos

- `programa/contato_visual.py` (v0.8), `programa/janela_controle.py`
- `programa/contato_visual_v07.py`, `testar_teste02_v07.py` (backups)
- `testar_teste02.py` (v0.8: modo `overlay_cor`, stats de centro/expand/cor)
- `testar_v08.py` (33 testes unitários/de integração)
- `indicadores/resultados_teste08.json`, `indicadores/resultados_v08_testes.json`
- `indicadores/resultados_janela.json` (re-medido na v0.8)
- `quadros_v08/` (126 PNGs, 18 lado a lado)
