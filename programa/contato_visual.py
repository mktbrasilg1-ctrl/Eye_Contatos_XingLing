"""Contato Visual 0.3: corrige o olhar da webcam em tempo real, usando so o processador.

Webcam -> pontos do rosto (MediaPipe) -> modelo que gira os olhos (warp.onnx)
-> camera virtual (OBS Virtual Camera) -> Zoom / Meet / Teams / WhatsApp.

Versao 0.3.1 (Windows 10/11, so processador, sem RTX, sem NPU):
- Segura o ultimo rosto por 0,25 s quando o detector perde o rosto por um
  instante (anti-tremeluzir; antes a forca caia a zero num unico quadro).
- Avisa na tela quando o rosto esta pequeno demais no quadro (olho com
  menos de 18 px a 640 de largura): a correcao fica invisivel se voce
  estiver longe da camera.
- Troca automatica para o modo Geometric (mais leve) se continuar lento
  mesmo pulando quadros: warp 50-62 ms/quadro e Geometric 35-47 ms no
  mesmo video no teste interno. So uma vez por sessao, sem salvar na
  config; tecla V volta ao warp a qualquer hora.

Versao 0.4 (experimentos E1-E6, medidos nos 7 videos em 2026-12-05;
detalhes em RELATORIO_FALTAS_NOSSO.md):
- E1: warp mais rapido — reutiliza o mapa de fluxo quando o giro quase
  nao muda (giro 2 graus), threads ONNX 1, detector pula 1 quadro por
  padrao. Total por quadro: 50-85 ms -> 15-20 ms; warp p90: 72-76 ms
  -> 10-18 ms (quadros seguidos, como ao vivo). E1a (recorte menor no
  modelo) e INVIAVEL: o warp.onnx tem entrada fixa 64x96.
- E2: perfil padrao "nvidia-20-30" (olhar 20/30 graus, cabeca pitch
  15/25, yaw 25/30) e trava da cabeca separada em pitch e yaw.
- E3: recorte do olho gira com o yaw da cabeca (compensa 50%).
- E4: oclusao com dois sinais (pele > 0,65 E iris invalida) — o sinal
  unico desligava a correcao em ate metade dos quadros de rosto normal.
- E5: olho_min_px no config (padrao 18; 14 erra no v01/v05, 24 erra no v04).
- E6: limiares de olhar/cabeca em curva em S (antes: rampa linear).
- E7 (teste ao vivo no PC do Tonny) pendente: nao executavel aqui.

Versao 1.0 (teste-02, base AICONTACT rodadas A1-A5, medido nos 7 videos
em 2026-12-05; detalhes em ../testes/RELATORIO_TESTE10.md):
- Segue o dele em tudo o que a auditoria de parametros achou DIFERENTE
  ou FALTANDO (PARAMETROS_VERIFICADOS.md, 72 parametros): brilhos
  padrao iris 0,5 / esclera 1,0 / pupila 0,5 (A68); lente padrao marrom,
  LENS_NUMBER 1 (A68); luz igual a dele — media simples (r+g+b)/3,
  reavalia 1x/s nos 5 s, aviso some depois dos 5 s (A38); regra
  straightFace |rolagem| < 10 graus (A41); delineador e sombra no
  overlay (A12); filtro "Alta" rotulado 3,7 MP (2560x1440 = 3,69 MP —
  o rotulo dizia 4 MP; A46); atalhos X tela dividida, A brilho, S
  configuracoes, Esc fecha (A44/A52); gravacao opcional em 1920x990
  (A61); embalagem dos modelos investigada (A32 — o bundle JA tem o
  detector curto alcance dentro; separar nao traz vantagem).
- Medido e NAO adotado (com numeros): metrica do olho aberto dele
  (Quaternion.Angle - 80 — falsa "fechado" 9-12% com o olho aberto);
  deteccao em dois passos (pior: v07 23% -> 0,3%, custo dobra);
  baixar a confianca do detector (nao ajuda no perfil).
- Experimentos da v1.0 (E-V10-7/E-V10-8 em testar_v10.py, resultado
  no RELATORIO_TESTE10.md): deslocamento cru sem centragem (A41) e
  fator da compensacao x 0,35 em vez de x 0,25 (§5.2 — o dele usa
  x 0,25) — adotar so se os numeros e as imagens antes/depois
  mostrarem melhora.
- Onde o dele ainda e melhor (RELATORIO_TESTE09.md §5): p90 fim a fim
  no limite (detectar a cada 3 quadros medido; 1280x720 dentro da meta,
  1920x1080 passa de 33 ms em luz fraca); overlay em perfil a 0,7
  (opcional, medir em v03/v07); claro automatico em luz fraca (o nosso
  vai alem dele — ele so avisa); metrica de naturalidade v1
  (deslocamento relativo + borda); pesquisa de camera virtual propria
  (PESQUISA_CAMERA_VIRTUAL.md — UnityCapture, para a v1.1).
- E7 (teste ao vivo no PC do Tony) continua pendente: nao executavel
  aqui (A16); e o unico item que fecha v0.4-v1.0.

Versao 0.9 (teste-02, base AICONTACT rodada A5, medido nos 7 videos
em 2026-12-05; detalhes em ../testes/RELATORIO_TESTE09.md):
- Tela de splash (A72): tela de abertura com o nome/logo por 2,5 s
  (como a dele, GO 372), enquanto o detector carrega. Sem portao
  depois — o nosso nao tem pagamento.
- Contorno do rosto (A75, `ToggleFilterOutline` dele): desenha o
  contorno do rosto na saida (previa e camera virtual), com
  interruptor na janela e tecla N; LIGADO por padrao, como no build
  PayPal dele. A cor e nossa (nao esta na inspecao): verde fino.
- Contagem regressiva 5:00 (A73, COM O CORTE, igual ao dele —
  decisao do Silvio 2026-12-05, corrigindo a A5): visor MM:SS na
  previa e na janela, esconde/desabilita o botao de estado do
  contato durante a contagem; no zero, `CameraEyeContact(1)` =
  NoEyeContact — o contato forcado desliga. Uma vez so; depois o
  usuario pode ligar de novo pelo botao.
- Indicador de baixa resolucao (A74, `lowResolution` dele): aviso
  "resolução baixa" quando o filtro escolhido e o Low (2 MP); so
  nos 5 s iniciais (depois a corrotina dele desliga os dois
  indicadores).
- Botao de estado do contato (A72/A40, `CameraEyeContact` dele):
  botao unico na janela (e tecla E) que troca Semi -> Full -> No
  -> Semi. Semi = temporizar ligado (faz e desfaz); No = contato
  desligado (olhar natural); Full = contato sempre (sem temporizar).
  A ordem do ciclo e nossa (nao esta na inspecao — so os 3 estados
  e o que cada um faz).
- Deteccao em quadro reduzido (candidato da v0.8): `Rosto` aceita
  `escala_deteccao` (0.5 = metade); medir antes de adotar — se
  piorar a precisao, reverte (ver RELATORIO_TESTE09.md).

Versao 0.7 (teste-02, base AICONTACT rodada A3, medido nos 7 videos
em 2026-12-05; detalhes em ../testes/RELATORIO_TESTE07.md):
- Fade das camadas do overlay (A60/A62): alfa linear, passo 0,2 a cada
  0,1 s (5 passos, 0,5 s, sem clamp interno — vai a 1,2 / -0,2 no
  ultimo passo, como o dele); fechar o olho some na hora
  (Immediately), perder o alinhamento some devagar (Gradually);
  voltar a olhar usa o ultimo tipo. So o alfa muda, RGB preservado.
  A rampa de 150 ms continua valendo para warp/geometric.
- Gravacao da sessao (A61/A63): tecla R grava a SAIDA (com o efeito,
  nao a webcam crua) em mp4 + audio, pasta Videos/ContatoVisual/
  Gravacoes, nome yyyy-MM-dd-HH-mm-ss-XXXXX (5 aleatorios); ao parar,
  junta video + audio num mp4 final com nome novo (intermediarios
  ficam, como no dele). FFmpeg se presente (H.264 CRF 18), senao
  VideoWriter do OpenCV. Audio: faixa silenciosa 48 kHz estereo —
  o que o audio dele capta e o desconhecido A64 (Rodada A4);
  microfone e trabalho futuro. Tecla R era "apagar calibracao" —
  passou para a tecla X.
- O painel de debug ModalButton dele (A58/A63) NAO foi feito: resto
  da cena de exemplo, sem funcao para o usuario.

Versao 0.6 (teste-02, base AICONTACT rodadas A1/A2, medido nos 7 videos
em 2026-12-05; detalhes em ../testes/RELATORIO_TESTE06.md):
- Temporizacao real do contato (A39, correcao C-A6): 5-10 s em contato /
  3-5 s de pausa, ALEATORIO (antes: 4,0/1,2 s fixos, aproximacao).
- Dilatacao da pupila (A37): a pupila "respira" 0,5-1,2x, passo 0,01 a
  cada 0,1 s, limites aleatorios (min 0,5-1,0, max 1,0-1,2).
- Angulo da cabeca (A34/A42): rolagem +-20 graus (volta a valer dentro
  de +-18, histerese 2 graus), dos landmarks 4/168 (Atan2); olho aberto
  com histerese (abre >= 0,18, fecha <= 0,10). A trava dura de rolagem
  foi testada e REVERTIDA (cortava 10,8 pp no v04; o dele compensa em
  vez de desligar) — a rolagem alimenta o deslocamento da iris e o
  aviso, nao zera a correcao.
- Deslocamento da iris (A41, ScaleAndPosition): xAxisOffset = angulo x
  0,25; yAxisOffset 8/9/11 por terco da tela.
- Mascara pelos 9 pontos da palpebra (A47): 9 landmarks FaceMesh por
  palpebra, em vez da elipse atual.
- brilho_auto (A38, correcao C-A4): NAO ajusta mais brilho — virou
  aviso de pouca luz (media (r+g+b)/3 < 0,5, so nos 5 s iniciais).
- Selecao de resolucao (A46): filtros Low 2 MP / Medium 3 MP / High
  4 MP da webcam (--resolucao baixa|media|alta).

Versao 0.5 (teste-02, base AICONTACT, medido nos 7 videos em 2026-12-05;
detalhes em ../testes/RELATORIO_TESTE02.md):
- Modo overlay (ideia do AICONTACT, Rodada A1): em vez de deformar os
  pixels (warp) ou mover a iris (geometric), DESENHA o olho em camadas
  (esclera, iris, pupila, glint) por cima do olho real, alinhadas aos
  landmarks da iris. As cores sao amostradas do proprio olho da pessoa
  (nada inventado, nada copiado do desenho deles). Tecla V, modo "overlay".
- Sliders de brilho por camada (v0.5): brilho_iris, brilho_pupila e
  brilho_esclera (0.5 a 1.5), mais brilho_auto (SO aviso de pouca luz —
  nao ajusta nada; fator_auto = 1.0 sempre, desde a v0.6, igual ao dele).
- Temporizar o contato (EyeContactTiming deles): faz e desfaz o contato
  em vez de olhar fixo — `tempo_contato` segundos olhando para a camera,
  `tempo_pausa` segundos de pausa, em ciclo. Tecla T liga/desliga.
- Overlay como plano B: quando o warp nao aplica (cabeca virada alem da
  trava), desenha o overlay com forca 0.7 em vez de deixar o olho como
  esta — com o mesmo limite do AICONTACT (virar demais arruina o efeito).
- Modo Geometric de reserva: move a iris por geometria (sem ONNX), tecla V.
- Protecao do reflexo especular portada do Icontact (highlight.rs, MIT/Apache-2.0):
  o brilho do reflexo e retirado antes do giro e recolocado depois, seguindo
  metade do movimento da iris. Tecla H liga/desliga.
- Guarda contra oclusao (mao/cabelo no olho): heuristica propria, NAO existe no
  Icontact (o gate.rs dele diz "NOT BUILT"). Tecla O liga/desliga.
- Otimizacoes para o Xeon E5-2630: padrao 640x480, pulo de quadros do detector
  (--pular / auto), threads ONNX configuraveis, tempo por etapa na tela.
- Robustez: log em contato-visual.log, erros claros se a webcam, a camera
  virtual ou um modelo falhar, e o programa nao trava por causa disso.

Origem do modelo warp.onnx e da logica de recorte, calibracao e travas:
projeto Icontact (https://github.com/berkayozdemr/icontact),
Copyright (c) 2026 Berkay Ozdemir and the Icontact contributors, MIT/Apache-2.0.
A ideia do modo Geometric (transplante geometrico da iris) vem da DESCRICAO
publica do Open-Broadcast (amanvicky/Open-Broadcast); nenhum codigo dele foi
copiado (o repositorio nao traz arquivo de licenca).
"""

import argparse
import json
import logging
import math
import queue
import random
import shutil
import string
import subprocess
import sys
import threading
import time
import traceback
from datetime import datetime
from pathlib import Path

import cv2
import mediapipe as mp
import numpy as np
import onnxruntime as ort

VERSAO = "1.2"

# Versao 0.8 (teste-02, base AICONTACT rodada A4/A67, medido nos 7 videos
# em 2026-12-05; detalhes em ../testes/RELATORIO_TESTE08.md):
# - Cor da iris / lentes 1-4 (A67): opcao de trocar a cor da iris no
#   overlay — real (padrao, mantem a cor e a textura da pessoa),
#   marrom/verde/azul/cinza (as 4 cores dele, `LENS_NUMBER` padrao 1,
#   4 `irisButtonRings`). A cor e aplicada preservando a luminancia
#   dos pixels movidos (a textura continua real, so o matiz muda).
#   Os valores RGB exatos dele nao estao na inspecao — os nossos sao
#   tons padrao de iris (documentado no relatorio). Tecla I troca.
# - Tela dividida (A67, `splitScreenToggle` dele, desligado por
#   padrao): a previa mostra metade real / metade com efeito, lado a
#   lado, so para ajustar olhando — a camera virtual continua
#   mandando o quadro inteiro com efeito. Tecla D liga/desliga.
# - Modo arquivo de video (A67, `Mode()`/`SetMode()` dele): `--video
#   ARQUIVO` abre um video pre-gravado e aplica o efeito nele ao
#   vivo (o video volta ao comeco quando acaba); a janela tem a
#   secao Fonte (webcam/arquivo) para trocar sem reiniciar.
# - Mensagem de centro (A67/A44): aviso "centralize o rosto" quando
#   o landmark 195 (ponta do nariz) sai do centro do quadro alem de
#   `centro_limite_px` (60 px num quadro de 640 — equivalente
#   calibrado do `distanceBuffer = 15` dele; a escala exata em
#   unidades do Unity nao esta no pacote, DESCONHECIDO).
# - Botoes de camera na janela (A67, `WebCamTexture.devices` dele):
#   botoes Camera 0-3 na janela; trocar so reabre se a camera
#   abrir — se falhar, fica na atual e avisa (sem travar).
# - Expandir ao olhar para baixo (A67/A45): iris no terco de baixo
#   da tela + contato ligado -> `expandEyes` (o olho desenhado
#   alarga 15% na vertical, ao redor do centro do olho). O fator
#   exato dele nao esta na inspecao — so a condicao foi mapeada;
#   o nosso usa 1,15, medido nos videos. Nos 7 videos a condicao
#   quase nao acontece (a iris fica no terco de cima); o mecanismo
#   foi provado com landmarks sinteticos (ver RELATORIO_TESTE08.md).
# - pular automatico (observacao da R-C3): o piso do `pular` subiu
#   de 0 para 1 — o detector nunca mais roda em todo quadro; o p90
#   fim a fim com a janela aberta foi medido de novo (ver
#   RELATORIO_TESTE08.md).
# - O nosso NAO tem pagamento (Silvio, 2026-12-05): mesma interface
#   e mesma funcao que o dele, sem camada de pagamento — nasceu sem
#   ela. Nao ha nada de trial, conta, IAP ou PayPal no nosso.
PASTA = Path(__file__).resolve().parent
ARQ_CONFIG = PASTA / "config.json"
ARQ_LOG = PASTA / "contato-visual.log"

# Pontos da malha do rosto: (canto esquerdo na imagem, canto direito, iris, cima, baixo)
OLHOS = ((33, 133, 468, 159, 145), (362, 263, 473, 386, 374))
LARG, ALT = 96, 64          # tamanho do recorte que o modelo enxerga
FRACAO_CANTOS = 0.55        # distancia entre os cantos / largura do recorte
GIRO_MAX = 30.0             # graus

PADRAO = {
    "forca": 0.7,            # 0 a 1
    "camera_acima": 10.0,    # sem calibrar: camera tantos graus acima da tela
    "calibrado": None,       # [cima, direita] medido com a tecla C
    # Ate "total" graus corrige 100%; a partir de "zero" graus nao corrige nada.
    # Perfil padrao 0.4 (E2): "nvidia-20-30" — numeros do NIM.
    "vertical_total": 20.0, "vertical_zero": 30.0,
    "lado_total": 20.0, "lado_zero": 30.0,
    # --- novidade da 0.4 (E2): trava da cabeca separada em pitch e yaw ---
    "cabeca_cima_total": 15.0, "cabeca_cima_zero": 25.0,
    "cabeca_lado_total": 25.0, "cabeca_lado_zero": 30.0,
    # --- novidades da 0.3 (config.json antigo continua valendo: faltando, usa isto) ---
    "modo": "warp",          # "warp" | "geometric" | "desligado"
    "proteger_reflexo": True,
    "oclusao": True,         # guarda contra mao/cabelo no olho (heuristica)
    "oclusao_limiar": 0.65,  # fracao de pele na caixa do olho para considerar coberto
    "oclusao_quadros": 4,    # quadros seguidos cobertos ate desligar
    # --- novidade da 0.4 (E4) ---
    "oclusao_dois_sinais": True,  # exigir tambem iris invalida/muito pequena
    "oclusao_iris_min": 0.20,  # iris/largura do olho abaixo disto = invalida
    # (olho aberto mede 0,38-0,58 nos 7 videos; olho fechado/coberto colapsa)
    "pular": 1,              # quadros sem rodar o detector (0 = todo quadro)
    "auto_pular": True,      # ajusta "pular" sozinho se ficar lento
    # --- novidade da 0.4 (E1c) ---
    "reusar_mapa": True,     # pula a inferencia do warp quando o giro
    # quase nao mudou e reutiliza o mapa de fluxo do quadro anterior
    "reusar_mapa_giro": 2.0,  # graus de mudanca no giro ate reutilizar
    # --- novidade da 0.4 (E3) ---
    "compensar_pose": True,  # girar a caixa do olho pelo yaw da cabeca
    "compensar_pose_fracao": 0.5,  # compensar 50% do yaw primeiro
    # --- novidade da 0.4 (E5) ---
    "olho_min_px": 18.0,  # olho abaixo disto (num quadro de 640) = rosto pequeno
    "reusar_mapa_forca": 0.05,  # mudanca na forca ate reutilizar
    # --- novidades da 0.5 (teste-02, base AICONTACT) ---
    # v1.0 (A68) — brilhos padrao iguais aos dele (PlayerPrefs):
    # iris 0,5 / esclera 1,0 / pupila 0,5 (antes: 1,0 / 1,0 / 1,0).
    # Medido nos 7 videos antes de adotar (ver RELATORIO_TESTE10.md).
    "brilho_iris": 0.5,     # slider de brilho da iris (0.5 a 1.5)
    "brilho_pupila": 0.5,   # slider de brilho da pupila (0.5 a 1.5)
    "brilho_esclera": 1.0,  # slider de brilho da esclera (0.5 a 1.5)
    "brilho_auto": True,    # so aviso de pouca luz (nao ajusta nada; fator_auto = 1.0 sempre)
    "temporizar_contato": True,  # faz e desfaz o contato (so no overlay)
    "tempo_contato": 4.0,   # segundos olhando para a camera (se aleatorio desligado)
    "tempo_pausa": 1.2,     # segundos de pausa entre contatos (se aleatorio desligado)
    "overlay_plano_b": True,  # desenha o overlay quando o warp nao aplica
    # --- novidades da 0.6 (teste-02, base AICONTACT A1/A2) ---
    "temporizar_aleatorio": True,  # A39: contato 5-10 s / pausa 3-5 s,
    # sorteados (Random.Range(5,11) e (3,6) dele); False usa tempo_contato/pausa
    "pupila_respira": True,  # A37: pupila 0,5-1,2x, passo 0,01/0,1 s
    "deslocamento_iris": True,  # A41: xAxisOffset = angulo x 0,25;
    # yAxisOffset 8/9/11 por terco da tela
    "mascara_9_pontos": True,  # A47: mascara pelos 9 landmarks da palpebra
    "resolucao": "",  # A46: "" = 640x480 padrao; "baixa"|"media"|"alta" =
    # filtros Low 2 MP / Medium 3 MP / High 3,7 MP da webcam
    # (v1.0: o rotulo dizia "4 MP"; 2560x1440 = 3,69 MP)
    # --- novidades da 0.8 (teste-02, base AICONTACT A4/A67) ---
    # v1.0 (A68) — lente padrao igual a dele: LENS_NUMBER 1 (marrom)
    # (antes: "real"). Medido nos 7 videos antes de adotar.
    "cor_iris": "marrom",  # A67: "real" (mantem a cor da pessoa) ou
    # "marrom"|"verde"|"azul"|"cinza" (as 4 lentes dele, LENS_NUMBER 1-4)
    "tela_dividida": False,  # A67: previa metade real / metade com efeito
    "mensagem_centro": True,  # A67/A44: avisa "centralize o rosto"
    "centro_limite_px": 60.0,  # A44: distancia do landmark 195 ao centro
    # do quadro (num quadro de 640 de largura) ate avisar. Equivalente
    # calibrado do distanceBuffer = 15 dele (a escala exata em unidades
    # do Unity nao esta no pacote); medido nos 7 videos: rosto centrado
    # (v06) fica abaixo em 99% dos quadros, rosto fora do centro em ~100%.
    "expandir_baixo": True,  # A67/A45: iris no terco de baixo + contato
    # ligado -> o olho desenhado alarga na vertical (expandEyes dele)
    "expandir_fator": 1.15,  # quanto alarga (o fator exato dele nao esta
    # na inspecao — so a condicao foi mapeada; 1,15 e calibracao nossa)
    "fonte": "webcam",  # A67: "webcam" ou "arquivo" (video pre-gravado)
    "arquivo_video": "",  # caminho do video quando fonte == "arquivo"
    "camera": 0,  # A67: indice da webcam (botoes na janela, como os dele)
    # --- novidades da 0.9 (teste-02, base AICONTACT A5/A72-A75) ---
    "contorno_rosto": True,  # A75: desenha o contorno do rosto na
    # saida (previa e camera virtual), ligado por padrao como no
    # build PayPal dele (interruptor na janela, tecla N).
    "contagem_segundos": 300.0,  # A73: contagem regressiva de 5:00
    # (countdownTime = 300 s dele); no zero o contato forcado
    # desliga (NoEyeContact) — vem junto, como o dele (decisao do
    # Silvio 2026-12-05, corrigindo a A5). Para testar o corte, o
    # teste usa 5 s (o programa usa 300 s).
    # --- candidato da 0.9 (observacao da v0.8, p90 no limite) ---
    "detectar_reduzido": False,  # detectar num quadro menor (metade)
    # para tirar o p90 fim a fim do limite; False = como sempre.
    # So vira True se o experimento medir igual precisao e menos
    # tempo (ver RELATORIO_TESTE09.md).
    "detectar_escala": 0.5,  # escala do quadro da deteccao (0.5 = metade)
    # --- novidades da 1.0 (teste-02, base AICONTACT A1-A5, R-C7) ---
    "regra_cabeca_reta": True,  # A41: com a cabeca reta (|rolagem|
    # < 10 graus) a posicao da iris desenhada e a iris real — a
    # compensacao dx/dy nao se aplica (ScaleAndPosition dele).
    "deslocamento_centrado": False,  # A41: False = cru (-terco x
    # fator), como o caminho AO VIVO dele (o -3 so existe no caminho
    # de video). E-V10-7 mediu centrado x cru: sem diferenca clara
    # (corrigindo igual nos 4 videos; diff v05 2,96 vs 2,84;
    # desloc_rel 0,057 vs 0,063 em v04) — fica o cru.
    # True = dy centrado no terco do meio (-(terco-9) x fator).
    "delineador": True,  # A12: linha do delineador na palpebra de
    # cima, como a camada EyeLiner dele.
    "sombra": True,  # A12: sombra suave sob a palpebra de cima,
    # como a camada de sombra dele.
    "overlay_desloc_fator": 0.25,  # §5 v0.9: fator da compensacao
    # da iris no overlay (0,25 = o dele, xAxisOffset = angulo x
    # 0,25; 0,35 = experimento — se deformar ou ficar estranho,
    # volta para 0,25). Vale para dx (rolagem) e dy (terco).
    "overlay_perfil": False,  # §5 v0.9: no modo overlay, com a cabeca
    # alem da trava, desenhar o overlay a 0,7 como o plano B (medir
    # em v03/v07; se ficar errado, volta para False).
    "claro_auto_luz_fraca": True,  # §5 v0.9: em luz fraca, o overlay
    # usa sozinho o brilho "claro" (o dele NAO faz — o nosso vai alem
    # dele aqui; decisao registrada no RELATORIO_TESTE10.md).
    "gravacao_1920": False,  # A61: gravar em 1920x990 como ele
    # (upscale com letterbox); False = na resolucao de trabalho.
    "camera_virtual_backend": "auto",  # v1.1: backend da camera
    # virtual ("auto" = tenta todos na ordem do pyvirtualcam; "obs";
    # "unitycapture" = a nossa, UnityCapture MIT — ver
    # ../camera-virtual/PESQUISA_CAMERA_VIRTUAL.md e a pasta
    # ../camera-virtual/). Padrao "auto": a v1.1 MANTEM OBS +
    # pyvirtualcam; a camera propria so entra depois do teste ao
    # vivo (E7) — nao trocar a camera no mesmo passo do teste.
    "camera_virtual_nome": None,  # v1.1: nome amigavel do dispositivo
    # virtual ("Contato Visual Virtual Camera" quando a nossa estiver
    # instalada; None = o primeiro disponivel do backend).
    "overlay_olhar_fator": 1.5,  # v1.1 (E-V11-1): multiplica o vetor
    # do OLHAR (alvo - centro da iris) no overlay, antes do teto.
    # 1.5 = ADOTADO na v1.1: diff_olho +6% (v02 2.97->3.16, v04
    # 2.61->2.72, v06 4.11->4.36), corrigindo % igual, ms igual, e o
    # visual continua natural (validacao humana em v02/v05). 2.0 =
    # REJEITADO: olho ambar assimetrico em close-up (v02, quadro 181).
    # 1.0 = v1.0.
    "overlay_desloc_teto": 0.35,  # v1.1 (E-V11-1): teto do
    # deslocamento TOTAL da iris no overlay (correcao + compensacao),
    # em larguras de olho; 0.35 = o teto validado na v1.0 (E-V10-6).
    # Subir para 0.50/0.70 so com o visual validado (E-V11-1).
    "deteccao_confianca": None,  # E-V10-5: confianca minima do
    # detector (None = padrao do MediaPipe, 0,5). Baixar nao ajudou
    # no perfil — fica None.
    # --- novidades da 1.2 (R-C9, contingencia do p90 da janela unica) ---
    # v1.1 mediu o p90 fim a fim com a janela unica em 39,97-47,93 ms
    # NESTA VM (duas janelas: 30,20 ms) — acima da meta de 33 ms aqui,
    # por contencao Tk+Xvfb em 1,5 CPU. O E7 decide no PC do Tony.
    # Se la tambem estourar, estas duas chaves aliviam a thread Tk
    # SEM voltar para duas janelas (ordem do Silvio): previa menor
    # (menos pixels para converter/mostrar) e/ou atualizacao a 15 fps.
    # Padrao = o da v1.1 (desligado). Ligar no config.json ou na
    # linha de comando (--previa-largura 480 --previa-intervalo-ms 66).
    "previa_largura": 640,  # largura da previa na janela (640 = v1.1)
    "previa_intervalo_ms": 33,  # intervalo da previa na tela (33 = ~30 fps)
}

# Cor da iris por lente (A67): as 4 cores dele, em BGR (o nosso desenha
# em BGR). Lente 1 = marrom (padrao dele, LENS_NUMBER = 1), 2 = verde,
# 3 = azul, 4 = cinza. Os valores RGB exatos dele nao estao na inspecao
# (so as cores foram mapeadas) — estes sao tons padrao de iris, nossos.
CORES_IRIS = {
    "marrom": (50, 67, 101),    # RGB (101, 67, 50)
    "verde": (70, 110, 60),     # RGB (60, 110, 70)
    "azul": (160, 100, 60),     # RGB (60, 100, 160)
    "cinza": (135, 130, 130),   # RGB (130, 130, 135)
}
LENTES = {"real": 0, "marrom": 1, "verde": 2, "azul": 3, "cinza": 4}
CORES_IRIS_ORDEM = ("real", "marrom", "verde", "azul", "cinza")

# Resolucao da webcam por filtro (A46): Low 2 MP, Medium 3 MP, High
# 3,7 MP (2560x1440 — o rotulo dizia "4 MP", corrigido na v1.0: um
# 4 MP de verdade (2560x1600) nao e resolucao padrao de webcam e o
# processamento a 1920x1080 ja passa de 33 ms em luz fraca, ver
# RELATORIO_TESTE10.md E-V10-4).
RESOLUCOES = {"baixa": (1920, 1080), "media": (2048, 1536), "alta": (2560, 1440)}

# Pontos FaceMesh do contorno do rosto (oval) — A75, `faceOutlines`
# dele (4 GOs; aqui, uma polilinha so com os 36 pontos do oval).
# Ordem ao redor do rosto, comecando na testa (10) e fechando no
# queixo (152) de volta. Indices validos do FaceMesh (0-477).
CONTORNO_ROSTO = (
    10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397,
    365, 379, 378, 400, 377, 152, 148, 176, 149, 150, 136, 172, 58,
    132, 93, 234, 127, 162, 21, 54, 103, 67, 109,
)

# Estados do contato (A40): Semi=0, No=1, Full=2 (`EyeContactStates`
# dele, `CameraEyeContact`). Semi = temporizar ligado (faz e desfaz
# o contato, EyeContactTiming); No = contato desligado (o olho segue
# a iris, olhar natural); Full = contato sempre (sem temporizar).
ESTADOS_CONTATO = ("Semi", "No", "Full")


def estado_contato_nome(ligado, temporizar):
    """Nome do estado do contato (A40) a partir de (ligado, temporizar)."""
    if not ligado:
        return "No"
    return "Semi" if temporizar else "Full"


def proximo_estado_contato(ligado, temporizar):
    """Proximo (ligado, temporizar) do botao unico de estado (A72/A40).

    Ciclo Semi -> Full -> No -> Semi. A ordem do ciclo e nossa: na
    inspecao so estao os 3 estados e o que cada um faz, nao a ordem
    em que o botao dele passa por eles.
    """
    if ligado and temporizar:
        return True, False    # Semi -> Full
    if ligado:
        return False, False  # Full -> No
    return True, True        # No -> Semi


# Tela de splash (A72): 2,5 s, como a dele (GO 372, SplashScreen).
SPLASH_SEGUNDOS = 2.5


def desenhar_splash(largura, altura):
    """Tela de abertura (v0.9, A72 — a splash dele, GO 372, 2,5 s).

    Fundo escuro, nome do programa e versao, "carregando o
    detector...". So aparece na abertura, enquanto o detector
    carrega; a camera virtual nao a ve (a previa ainda nao comecou).
    Devolve o quadro (BGR) pronto para o imshow.
    """
    quadro = np.zeros((altura, largura, 3), dtype=np.uint8)
    quadro[:] = (30, 30, 30)
    cx = largura // 2
    linhas = [
        ("Contato Visual", 1.1, (255, 255, 255), 2),
        (f"versao {VERSAO}", 0.6, (180, 180, 180), 1),
        ("carregando o detector...", 0.55, (150, 150, 150), 1),
    ]
    y = altura // 2 - 30
    for texto, escala, cor, esp in linhas:
        (tw, th), _ = cv2.getTextSize(texto, cv2.FONT_HERSHEY_SIMPLEX,
                                      escala, esp)
        cv2.putText(quadro, texto, (cx - tw // 2, y),
                    cv2.FONT_HERSHEY_SIMPLEX, escala, cor, esp, cv2.LINE_AA)
        y += th + 22
    return quadro


# Pontos FaceMesh do contorno dos olhos, 9 por palpebra (A47). O olho 0
# (cantos 33/133) usa as listas "leftEye"; o olho 1 (362/263), "rightEye".
PALPEBRAS = (
    ((133, 173, 157, 158, 159, 160, 161, 246, 33),    # olho 0, cima
     (133, 155, 154, 153, 145, 144, 163, 7, 33)),     # olho 0, baixo
    ((263, 466, 388, 387, 386, 385, 384, 398, 362),  # olho 1, cima
     (263, 249, 390, 373, 374, 380, 381, 382, 362)),  # olho 1, baixo
)

LOG = logging.getLogger("contato-visual")


def configurar_log():
    LOG.setLevel(logging.INFO)
    formato = logging.Formatter("%(asctime)s %(levelname)s %(message)s")
    try:
        arq = logging.FileHandler(ARQ_LOG, encoding="utf-8")
        arq.setFormatter(formato)
        LOG.addHandler(arq)
    except OSError as erro:
        print(f"Aviso: nao consegui criar o log ({erro})")
    tela = logging.StreamHandler(sys.stdout)
    tela.setFormatter(formato)
    LOG.addHandler(tela)


def carregar_config():
    cfg = dict(PADRAO)
    try:
        cfg.update(json.loads(ARQ_CONFIG.read_text(encoding="utf-8")))
    except FileNotFoundError:
        pass
    except (ValueError, OSError) as erro:
        print(f"Aviso: config.json ignorado ({erro})")
    if cfg.get("modo") not in ("warp", "geometric", "desligado"):
        cfg["modo"] = "warp"
    return cfg


def salvar_config(cfg):
    try:
        ARQ_CONFIG.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    except OSError as erro:
        LOG.warning("nao consegui salvar config.json: %s", erro)


def caindo(x, total, zero):
    return float(np.clip((zero - x) / (zero - total), 0.0, 1.0))


def caindo_suave(x, total, zero):
    """1 ate `total`, 0 a partir de `zero`, em curva em S entre os dois.

    Novidade 0.4 (E6): a rampa linear de `caindo()` fazia a correcao
    sumir de repente ao olhar para o lado; a curva em S (a mesma de
    `suavizar_subida`) deixa a transicao suave, como a rampa do
    proprio efeito deles.
    """
    t = np.clip((x - total) / (zero - total), 0.0, 1.0)
    return float(1.0 - t * t * (3.0 - 2.0 * t))


def subindo(x, zero, total):
    return float(np.clip((x - zero) / (total - zero), 0.0, 1.0))


def suavizar_subida(x, zero, total):
    """0 abaixo de `zero`, 1 acima de `total`, suave entre os dois."""
    t = np.clip((x - zero) / (total - zero), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


class OneEuro:
    """Filtro que segura o tremor quando parado e responde rapido quando mexe."""

    def __init__(self, corte_min=1.0, beta=0.2):
        self.corte_min, self.beta = corte_min, beta
        self.valor = None
        self.vel = 0.0

    def __call__(self, x, dt):
        if self.valor is None or not 0.0 < dt < 1.0:
            self.valor, self.vel = x, 0.0
            return x

        def parte(corte):
            r = 2 * math.pi * corte * dt
            return r / (r + 1)

        self.vel += parte(1.0) * ((x - self.valor) / dt - self.vel)
        self.valor += parte(self.corte_min + self.beta * abs(self.vel)) * (x - self.valor)
        return self.valor


class Rosto:
    """Pontos do rosto em pixels, usando o MediaPipe Face Landmarker."""

    def __init__(self, escala_deteccao=None, confianca_minima=None):
        # Novidade 0.9 (candidato da v0.8) — detectar num quadro
        # reduzido: `escala_deteccao` = 0.5 detecta na metade (320x240
        # num quadro de 640x480) e devolve os landmarks ja na escala
        # original (o modelo devolve coordenadas normalizadas, entao
        # multiplicar pela largura/altura original basta). None = o
        # quadro inteiro, como sempre. So vale adotar se o experimento
        # medir igual precisao e menos tempo (ver RELATORIO_TESTE09.md).
        # Novidade 1.0 (E-V10-5) — `confianca_minima`: confianca minima
        # de deteccao do rosto (padrao do MediaPipe: 0,5). Baixar para
        # 0,3/0,2 e o experimento para o perfil (v01/v03/v07), onde o
        # detector do bundle recusa rostos de lado — o dele usa o
        # detector curto alcance separado antes do FaceMesh.
        self.escala_deteccao = escala_deteccao
        self.confianca_minima = confianca_minima
        caminho = PASTA / "modelos" / "face_landmarker.task"
        if not caminho.exists():
            raise SystemExit("Falta modelos/face_landmarker.task. Baixe o projeto de novo.")
        opcoes = mp.tasks.vision.FaceLandmarkerOptions(
            # Lido como bytes para funcionar em pastas com acento no Windows.
            base_options=mp.tasks.BaseOptions(model_asset_buffer=caminho.read_bytes()),
            running_mode=mp.tasks.vision.RunningMode.VIDEO,
            num_faces=1,
        )
        if confianca_minima is not None:
            opcoes.min_face_detection_confidence = float(confianca_minima)
        try:
            self.detector = mp.tasks.vision.FaceLandmarker.create_from_options(opcoes)
        except Exception as erro:
            raise SystemExit(f"Nao consegui carregar o detector de rosto: {erro}")
        self.ultimo_ms = -1

    def achar(self, bgr, tempo):
        escala = self.escala_deteccao
        if escala and 0.0 < float(escala) < 1.0:
            pequeno = cv2.resize(
                bgr, (max(1, int(bgr.shape[1] * float(escala))),
                      max(1, int(bgr.shape[0] * float(escala)))))
            rgb = cv2.cvtColor(pequeno, cv2.COLOR_BGR2RGB)
        else:
            rgb = cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB)
        ms = max(int(tempo * 1000), self.ultimo_ms + 1)
        self.ultimo_ms = ms
        res = self.detector.detect_for_video(
            mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb), ms)
        if not res.face_landmarks:
            return None
        h, w = bgr.shape[:2]
        return np.array([(p.x * w, p.y * h, p.z * w) for p in res.face_landmarks[0]],
                        dtype=np.float32)


def angulos_cabeca(p):
    """(lado, cima) em graus. Zero = rosto de frente para a camera."""
    atraves = p[454] - p[234]
    atraves /= np.linalg.norm(atraves) + 1e-9
    baixo = p[152] - p[10]
    baixo -= atraves * float(np.dot(baixo, atraves))
    baixo /= np.linalg.norm(baixo) + 1e-9
    frente = -np.cross(atraves, baixo)
    lado = math.degrees(math.atan2(frente[0], -frente[2]))
    cima = math.degrees(math.asin(float(np.clip(-frente[1], -1, 1))))
    return lado, cima


def rolagem_cabeca(p):
    """Rolagem do rosto no plano da imagem, em graus. Zero = rosto reto.

    Novidade 0.6 (A34/A42): a mesma conta dele — angulo do vetor
    168->4 (glabela -> ponta do nariz), que aponta para baixo com o
    rosto reto. Em coordenadas de imagem (y para baixo), a rolagem e
    atan2(dx, dy): reto = 0; positivo = cabeca inclinada para a direita
    da imagem. Ele usa Atan2(.y, .x) + 90 no Unity (y para cima), que
    da o mesmo zero. Limites dele: reto ate +-20 graus, volta a valer
    dentro de +-18 (histerese de 2 graus).
    """
    dx = float(p[4, 0] - p[168, 0])
    dy = float(p[4, 1] - p[168, 1])
    if abs(dx) < 1e-6 and abs(dy) < 1e-6:
        return 0.0
    return float(math.degrees(math.atan2(dx, dy)))


def largura_olho(p):
    """Largura media de um olho em pixels (distancia entre os cantos).

    Teste em video (v0.3.1): no video v05 (rosto longe, olho com 12 px) a
    correcao ficou invisivel; nos videos v02 (29 px) e v04 (23 px) ela
    aparece. Abaixo de 18 px (num quadro de 640 de largura) o programa
    avisa que o rosto esta pequeno demais.
    """
    return float(np.mean([np.linalg.norm(p[b, :2] - p[a, :2])
                          for a, b, _, _, _ in OLHOS]))


def abertura(p, olho):
    a, b, _, cima, baixo = olho
    return float(np.linalg.norm(p[cima, :2] - p[b, :2])
                 / (np.linalg.norm(p[a, :2] - p[b, :2]) + 1e-6))


def diametro_iris(p, olho):
    """Diametro da iris em pixels (media das duas medidas do MediaPipe)."""
    _, _, i, _, _ = olho
    return float((np.linalg.norm(p[i + 1, :2] - p[i + 3, :2])
                  + np.linalg.norm(p[i + 2, :2] - p[i + 4, :2])) / 2)


def leitura_olhar(p):
    """Para onde os olhos apontam: [cima, direita] em graus (sem ponto zero)."""
    soma, n = np.zeros(2), 0
    for a, b, i, _, _ in OLHOS:
        diametro = diametro_iris(p, (a, b, i, 0, 0))
        raio = diametro * 12.0 / 11.7  # raio do globo ocular em pixels
        eixo = p[b, :2] - p[a, :2]
        comp = np.linalg.norm(eixo)
        if raio < 1 or comp < 1e-3:
            continue
        ao_longo = eixo / comp
        para_baixo = np.array([-ao_longo[1], ao_longo[0]])
        d = p[i, :2] - (p[a, :2] + p[b, :2]) / 2
        graus = lambda v: math.degrees(math.asin(float(np.clip(v / raio, -1, 1))))
        soma += (graus(-float(d @ para_baixo)), graus(float(d @ ao_longo)))
        n += 1
    if not n:
        return None
    lado, cima = angulos_cabeca(p)
    return soma / n + (cima, lado)


PERFIS = {          # vertical_total, vertical_zero, lado_total, lado_zero (graus)
    "normal": (15.0, 30.0, 5.0, 12.0),
    "amplo":  (15.0, 30.0, 10.0, 20.0),
    "nvidia": (15.0, 25.0, 15.0, 25.0),   # perto do cone de ~20 graus que a NVIDIA descreve
    # Novidade 0.4 (E2) — perfil com os numeros exatos do NIM: olhar 20
    # graus total / 30 graus zero (pitch e yaw). A cabeca usa
    # PERFIS_CABECA abaixo (pitch 15/25, yaw 25/30).
    "nvidia-20-30": (20.0, 30.0, 20.0, 30.0),
}
# Trava da cabeca por perfil: (cima_total, cima_zero, lado_total, lado_zero).
# Antes da E2 era um unico 20/35 para pitch e yaw misturados.
PERFIS_CABECA = {
    "normal": (20.0, 35.0, 20.0, 35.0),
    "amplo": (20.0, 35.0, 20.0, 35.0),
    "nvidia": (20.0, 35.0, 20.0, 35.0),
    "nvidia-20-30": (15.0, 25.0, 25.0, 30.0),
}
ARQ_MEU_MODELO = PASTA / "modelos" / "meu_modelo.onnx"


def borda(t):
    """1 no meio da caixa do olho, caindo suavemente a 0 na beirada."""
    x = np.clip((1 - np.abs(t - 0.5) * 2) / 0.3, 0, 1)
    return x * x * (3 - 2 * x)


def recortar(quadro, canto_a, canto_b, giro_caixa=0.0):
    """Recorta um olho alinhado pelos cantos.

    Devolve (recorte RGB 3x64x96 de 0 a 1, geometria da caixa) ou None.
    `giro_caixa` (E3, graus): gira a caixa do olho para compensar o
    yaw da cabeca antes de mandar ao modelo.
    """
    eixo = canto_b - canto_a
    dist = float(np.linalg.norm(eixo))
    if dist < 10:
        return None
    largura = dist / FRACAO_CANTOS
    altura = largura * ALT / LARG
    ex = eixo / dist
    ey = np.array([-ex[1], ex[0]])
    if giro_caixa:
        t = math.radians(giro_caixa)
        c, s = math.cos(t), math.sin(t)
        ex = np.array([c * ex[0] - s * ex[1], s * ex[0] + c * ex[1]])
        ey = np.array([c * ey[0] - s * ey[1], s * ey[0] + c * ey[1]])
    cruz, desce = ex * largura, ey * altura
    origem = (canto_a + canto_b) / 2 - (cruz + desce) / 2
    u = (np.arange(LARG * 2, dtype=np.float32) + 0.5) / (LARG * 2)
    v = (np.arange(ALT * 2, dtype=np.float32) + 0.5) / (ALT * 2)
    uu, vv = np.meshgrid(u, v)
    mx = origem[0] + uu * cruz[0] + vv * desce[0] - 0.5
    my = origem[1] + uu * cruz[1] + vv * desce[1] - 0.5
    grande = cv2.remap(quadro, mx.astype(np.float32), my.astype(np.float32),
                       cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
    pequeno = cv2.resize(grande, (LARG, ALT), interpolation=cv2.INTER_AREA)
    entrada = pequeno[:, :, ::-1].astype(np.float32).transpose(2, 0, 1) / 255.0
    return np.ascontiguousarray(entrada), (origem, cruz, desce, largura, altura)


def caixa_olho(quadro, canto_a, canto_b, giro_caixa=0.0):
    """Retangulo reto da imagem que contem a caixa (inclinada) do olho.

    Devolve (x0, y0, x1, y1, origem, cruz, desce, largura, altura) ou None.
    `giro_caixa` (E3, graus): mesmo giro de `recortar()`.
    """
    eixo = canto_b - canto_a
    dist = float(np.linalg.norm(eixo))
    if dist < 10:
        return None
    largura = dist / FRACAO_CANTOS
    altura = largura * ALT / LARG
    ex = eixo / dist
    ey = np.array([-ex[1], ex[0]])
    if giro_caixa:
        t = math.radians(giro_caixa)
        c, s = math.cos(t), math.sin(t)
        ex = np.array([c * ex[0] - s * ex[1], s * ex[0] + c * ex[1]])
        ey = np.array([c * ey[0] - s * ey[1], s * ey[0] + c * ey[1]])
    cruz, desce = ex * largura, ey * altura
    origem = (canto_a + canto_b) / 2 - (cruz + desce) / 2
    h, w = quadro.shape[:2]
    cantos = np.array([origem, origem + cruz, origem + desce, origem + cruz + desce])
    x0, y0 = np.maximum(np.floor(cantos.min(0)).astype(int) - 2, 0)
    x1 = min(int(math.ceil(cantos[:, 0].max())) + 2, w)
    y1 = min(int(math.ceil(cantos[:, 1].max())) + 2, h)
    if x1 - x0 < 8 or y1 - y0 < 8:
        return None
    return x0, y0, x1, y1, origem, cruz, desce, largura, altura


# ---------------------------------------------------------------------------
# Protecao do reflexo especular (portada do Icontact, highlight.rs, MIT/Apache-2.0)
#
# O modelo deforma a iris e o reflexo junto: com giro forte o brilho encolhe
# ou some, e o olho fica "morto". O reflexo de verdade fica na cupula
# transparente na frente da iris e, quando o olho gira, ele desliza so metade
# do caminho da iris, sem mudar de forma. Por isso:
#   1. `levantar_reflexo` acha o reflexo, tira ele da imagem (fica a iris
#      escura que estava por baixo) e guarda como uma camada de luz;
#   2. o olho sem reflexo e girado como sempre;
#   3. a camada volta por cima, deslocada de metade do movimento da iris.
# Um reflexo e um ponto brilhante mais estreito que 34% do diametro da iris.
# Qualquer coisa mais larga (branco do olho, palpebra) nao e reflexo.
# ---------------------------------------------------------------------------
REFLEXO_LARG_MAX = 0.34
REFLEXO_DISCO_CHEIO = 0.4   # dentro de 40% do diametro: conta tudo
REFLEXO_DISCO_ZERO = 0.5    # na borda da iris: nao conta
REFLEXO_LUZ_ZERO = 14.0     # quanto mais claro que o entorno precisa ser
REFLEXO_LUZ_CHEIA = 34.0
REFLEXO_SEGUE = 0.5         # o reflexo acompanha metade do movimento da iris


def levantar_reflexo(caixa_bgr, centro_iris, diametro):
    """Tira o reflexo de `caixa_bgr` (uint8, BGR) e devolve a camada de luz.

    `centro_iris`: (x, y) em pixels dentro da caixa. `diametro`: diametro da
    iris em pixels. Devolve (caixa_limpa_uint8, camada_float32, centro) ou
    None quando nao ha reflexo que valha a pena. A camada tem o tamanho da
    caixa e vale 0 fora do reflexo.
    """
    if not np.isfinite(diametro) or diametro < 6.0:
        return None  # pequeno demais na imagem para separar reflexo de ruido
    alcance = int(min(16, max(1, math.ceil((REFLEXO_LARG_MAX * diametro - 1.0) / 2.0))))
    metade = REFLEXO_DISCO_ZERO * diametro + alcance + 1.0
    h_caixa, w_caixa = caixa_bgr.shape[:2]
    cx, cy = float(centro_iris[0]), float(centro_iris[1])
    x0 = int(max(0, math.floor(cx - metade)))
    y0 = int(max(0, math.floor(cy - metade)))
    x1 = int(min(w_caixa, math.ceil(cx + metade)))
    y1 = int(min(h_caixa, math.ceil(cy + metade)))
    if x1 <= x0 + 2 or y1 <= y0 + 2:
        return None
    foto = caixa_bgr[y0:y1, x0:x1].astype(np.float32)
    # Abertura morfologica (minimo e depois maximo): apaga pontos brilhantes
    # estreitos e deixa o resto como estava.
    nucleo = np.ones((2 * alcance + 1, 2 * alcance + 1), np.uint8)
    sem_reflexo = cv2.dilate(
        cv2.erode(foto, nucleo, borderType=cv2.BORDER_REPLICATE),
        nucleo, borderType=cv2.BORDER_REPLICATE)
    extra = foto - sem_reflexo
    # Brilho como o olho pesa as cores (BGR: 0.114*B + 0.587*G + 0.299*R).
    luz = 0.114 * extra[:, :, 0] + 0.587 * extra[:, :, 1] + 0.299 * extra[:, :, 2]
    yy, xx = np.mgrid[0:y1 - y0, 0:x1 - x0].astype(np.float32)
    dist = np.hypot(xx + x0 + 0.5 - cx, yy + y0 + 0.5 - cy) / diametro
    peso = suavizar_subida(luz, REFLEXO_LUZ_ZERO, REFLEXO_LUZ_CHEIA) * (
        1.0 - suavizar_subida(dist, REFLEXO_DISCO_CHEIO, REFLEXO_DISCO_ZERO))
    camada_quadro = np.maximum(extra, 0.0) * peso[:, :, None]
    soma = float((luz * peso).sum())
    if soma < REFLEXO_LUZ_CHEIA:
        return None  # nem um pixel de reflexo
    limpa = np.clip(foto - camada_quadro, 0, 255).astype(np.uint8)
    caixa_limpa = caixa_bgr.copy()
    caixa_limpa[y0:y1, x0:x1] = limpa
    camada = np.zeros(caixa_bgr.shape, dtype=np.float32)
    camada[y0:y1, x0:x1] = camada_quadro
    peso_total = float(peso.sum())
    centro = (float((xx * peso).sum() / max(peso_total, 1e-9)) + x0 + 0.5,
              float((yy * peso).sum() / max(peso_total, 1e-9)) + y0 + 0.5)
    return caixa_limpa, camada, centro


def criar_sessao(caminho, threads):
    so = ort.SessionOptions()
    so.intra_op_num_threads = threads
    so.inter_op_num_threads = 1
    return ort.InferenceSession(Path(caminho).read_bytes(), so,
                                providers=["CPUExecutionProvider"])


def rodar_warp(sessao, entrada, giro):
    """Modelo base: diz de onde buscar cada pixel (mapa 64x96x3).

    Verificado em 2026-12-04 (warp.onnx): entradas img [1,3,64,96] float e
    turn [1,2] float; saidas flow [1,2,64,96] e bright [1,1,64,96]; 111 nos,
    opset 17, 24 initializers. Com entrada zero a saida e zero (giro zero nao
    muda nada), como o codigo espera.
    """
    fluxo, brilho = sessao.run(["flow", "bright"], {
        "img": entrada[None], "turn": np.array([giro], dtype=np.float32)})
    return np.stack([fluxo[0, 0], fluxo[0, 1], brilho.reshape(ALT, LARG)], axis=2)


def deformar(entrada, mapa):
    """Aplica o mapa no proprio recorte 64x96 (usado pela rede que redesenha)."""
    gx, gy = np.meshgrid(np.arange(LARG, dtype=np.float32), np.arange(ALT, dtype=np.float32))
    m = (borda((gx + 0.5) / LARG) * borda((gy + 0.5) / ALT)).astype(np.float32)
    x = (gx + m * mapa[:, :, 0] / 2 * LARG).astype(np.float32)
    y = (gy + m * mapa[:, :, 1] / 2 * ALT).astype(np.float32)
    img = cv2.remap(entrada.transpose(1, 2, 0), x, y, cv2.INTER_LINEAR,
                    borderMode=cv2.BORDER_REPLICATE)
    img = np.clip(img + (m * mapa[:, :, 2])[:, :, None], 0, 1)
    return np.ascontiguousarray(img.transpose(2, 0, 1), dtype=np.float32)


def cor_pele(p, quadro):
    """Cor media da bochecha (para a guarda de oclusao). Devolve BGR ou None."""
    try:
        amostras = []
        for idx in (234, 454):
            x, y = int(p[idx, 0]), int(p[idx, 1])
            pedaco = quadro[max(0, y - 3):y + 4, max(0, x - 3):x + 4]
            if pedaco.size:
                amostras.append(np.median(pedaco.reshape(-1, 3), axis=0))
        if amostras:
            return np.median(np.array(amostras), axis=0)
    except (IndexError, ValueError):
        pass
    return None


class Corretor:
    def __init__(self, cfg, threads=1, semente=None):
        # `semente`: so para o harness medir igual toda vez (o programa
        # ao vivo usa aleatorio de verdade, como o dele).
        self.cfg = cfg
        self.rng = random.Random(semente)
        caminho_warp = PASTA / "modelos" / "warp.onnx"
        if not caminho_warp.exists():
            raise SystemExit("Falta modelos/warp.onnx. Baixe o projeto de novo.")
        try:
            self.modelo = criar_sessao(caminho_warp, threads)
        except Exception as erro:
            raise SystemExit(f"modelos/warp.onnx nao abriu (corrompido?): {erro}\n"
                             "Baixe o projeto de novo ou apague a pasta modelos.")
        self.redesenho = None
        if ARQ_MEU_MODELO.exists():
            try:
                self.redesenho = criar_sessao(ARQ_MEU_MODELO, threads)
                LOG.info("modelo pessoal carregado: %s", ARQ_MEU_MODELO.name)
            except Exception as erro:
                LOG.warning("meu_modelo.onnx ignorado (corrompido?): %s", erro)
                print("Aviso: meu_modelo.onnx corrompido e ignorado; usando o modelo base.")
                self.redesenho = None
        self.usar_redesenho = True
        self.filtros = [OneEuro(), OneEuro()]
        self.modo = cfg.get("modo", "warp")
        self.auto_geometrico = False   # 0.3.1: True depois da troca automatica
        self.reiniciar()

    def reiniciar(self):
        self.usual = None
        self.n_usual = 0
        self.tempo = None
        self.forca_atual = [0.0, 0.0]
        self.mapas = [None, None]
        self.amostras = None
        self.estado = ""
        self.centro_iris_cal = None   # [ao_longo, para_baixo] em fracao da largura
        self.oclusao_cont = [0, 0]
        self.ocluido = [False, False]
        self._aviso_oclusao = 0.0
        # Novidade 0.3.1 — segura o ultimo rosto: quando o detector perde o
        # rosto por um instante (piscada, virada rapida), a correcao nao
        # apaga na hora; ela continua por ate 0,25 s com os ultimos pontos.
        # Teste em video: no v06 o detector ligava/desligava 40 vezes; nos
        # videos bons (v02/v04) as falhas duravam 0,2 s e a forca caia a
        # zero de repente. Passou de 0,25 s sem rosto, desliga como antes.
        self.ultimo_p = None
        self.tempo_ultimo_p = None
        self.vezes_hold = 0
        self.rosto_pequeno = False
        # Novidade 0.4 (E1c) — reutilizar o mapa de fluxo: giro e forca
        # do ultimo quadro em que o modelo rodou, por olho.
        self.ultimo_giro = [None, None]
        self.ultima_forca = [0.0, 0.0]
        self.vezes_reuso = [0, 0]
        # Novidade 0.5 — temporizar o contato (EyeContactTiming): faz e
        # desfaz o contato em vez de olhar fixo. So vale no modo overlay.
        self.tempo_estado = 0.0
        self.estado_contato = "contato"
        self.trocas_contato = 0
        self.tempo_em_contato = 0.0
        self.tempo_total = 0.0
        self.vezes_plano_b = 0
        # Novidade 0.6 (A39) — o limite do estado atual e sorteado na
        # entrada do estado (contato 5-10 s, pausa 3-5 s, como o dele).
        self.limite_contato = self._sortear_tempo_contato()
        # Novidade 0.6 (A37) — pupila respira 0,5-1,2x, passo 0,01/0,1 s.
        self.pupila_escala = [1.0, 1.0]
        self.pupila_dir = [1, 1]      # 1 = crescendo, -1 = diminuindo
        self.pupila_min = [0.5, 0.5]  # sorteados de novo a cada ciclo
        self.pupila_max = [1.2, 1.2]
        self.tempo_pupila = 0.0
        self.pupila_min_obs = [1.0, 1.0]
        self.pupila_max_obs = [1.0, 1.0]
        # Novidade 0.6 (A34) — rolagem da cabeca com histerese e olho
        # aberto com histerese (abre >= 0,18, fecha <= 0,10).
        self.rolagem = 0.0
        self.cabeca_reta = True
        self.olho_aberto = [True, True]
        self.trocas_olho = [0, 0]
        self.soma_desloc_x = 0.0
        self.soma_desloc_y = 0.0
        self.n_desloc = 0
        # Novidade 1.0 (E-V10-6) — ultimo deslocamento da iris por olho
        # (para a metrica de naturalidade v1: desloc relativo).
        self.desloc_ultimo = [None, None]
        # Novidade 1.0 (A41) — quadros em que a regra straightFace
        # zerou a compensacao (cabeca reta, |rolagem| < 10 graus).
        self.vezes_cabeca_reta = 0
        # Novidade 1.0 (§5) — quadros em que o claro automatico de luz
        # fraca ligou no overlay.
        self.vezes_claro_auto = 0
        # Novidade 1.0 (§5) — quadros em que o overlay desenhou em
        # perfil a 0,7 (cabeca alem da trava, modo overlay).
        self.vezes_overlay_perfil = 0
        # Novidade 0.6 (A38) — aviso de pouca luz (so nos 5 s iniciais).
        self.tempo_inicio = None
        self.aviso_luz_baixa = None
        # Novidade 1.0 (A38) — igual ao dele: a corrotina dele reavalia
        # 1x/s nos 5 s (CalculateLightIntensityCoroutine); a formula e
        # a media simples (r+g+b)/3 sobre todos os pixels; depois dos
        # 5 s, DisableLightIntensityIndicator apaga o aviso.
        self._tempo_ultima_luz = None
        self.luz_media = None
        self.luz_avaliacoes = 0
        # Novidade 0.7 (A60/A62) — fade das camadas do overlay, igual
        # ao dele: alfa linear, passo 0,2 a cada 0,1 s (5 passos, 0,5 s);
        # fechar o olho some na hora (Immediately, tipo 1), perder o
        # alinhamento some devagar (Gradually, tipo 0); voltar a olhar
        # usa o ultimo tipo. Sem clamp interno (vai a 1,2 / -0,2 no
        # ultimo passo, como o dele); o uso corta em [0, 1]. So o alfa
        # muda — o deslocamento da iris continua com a forca.
        self.fade = [0.0, 0.0]
        self.fade_tempo = [0.0, 0.0]
        self.ultimo_fade = [0, 0]   # 0 = Gradually, 1 = Immediately
        self.fade_passos = [0, 0]   # passos de 0,2 dados (medicao)
        self.fade_imediato = [0, 0]  # vezes que sumiu na hora (olho fechou)
        self.fade_max_obs = [0.0, 0.0]
        # Novidade 0.8 (A67/A44) — mensagem de centro: distancia do
        # landmark 195 (ponta do nariz) ao centro do quadro, em pixels.
        self.dist_centro = 0.0
        self.rosto_fora_centro = False
        self.vezes_fora_centro = 0
        self.soma_dist_centro = 0.0
        self.n_dist_centro = 0
        # Novidade 0.8 (A67/A45) — expandir ao olhar para baixo: iris no
        # terco de baixo da tela + contato ligado -> o olho desenhado
        # alarga na vertical (expandEyes dele). Conta por olho.
        self.expandir_ativo = [False, False]
        self.vezes_expandir = [0, 0]
        # Novidade 0.9 (A75) — contorno do rosto, ligado por padrao
        # (como no build PayPal dele). Conta os quadros desenhados.
        self.vezes_contorno = 0
        # Novidade 0.9 (A73) — contagem regressiva de 5:00, como a dele:
        # countdownTime = 300 s, visor MM:SS, esconde o botao de
        # contato durante a contagem; no zero, CameraEyeContact(1) =
        # NoEyeContact (o contato forcado desliga). Comeca junto com
        # o programa (Setup/SpawnLens dele) — aqui, com o primeiro
        # rosto (tempo_total). O corte vem junto, como o dele
        # (decisao do Silvio 2026-12-05, corrigindo a A5).
        self.contagem_total = float(self.cfg.get("contagem_segundos", 300.0))
        self.contagem_restante = self.contagem_total
        self.contagem_cortou = False
        self.tempo_corte = None
        # Novidade 0.9 (A74) — indicador de baixa resolucao, como o
        # lowResolution dele: ligado com o filtro "Low" (2 MP),
        # desligado com "Medium"/"High". So vale nos 5 s iniciais:
        # depois a corrotina dele desliga os dois indicadores (luz e
        # resolucao). None = ainda nao decidido (primeiros 5 s).
        self.aviso_baixa_resolucao = None

    def contagem_texto(self):
        """MM:SS da contagem, como o countdownText dele ("{0:00}:{1:00}")."""
        resto = max(0.0, self.contagem_restante)
        return f"{int(resto // 60):02d}:{int(resto % 60):02d}"

    def _desenhar_contorno(self, saida, p):
        """Contorno do rosto na saida (v0.9, A75 — `ToggleFilterOutline` dele).

        So desenha se ligado (padrao ligado, como no build PayPal
        dele; interruptor na janela, tecla N). Vai na SAIDA (previa
        e camera virtual), como as `faceOutlines` dele, que sao
        objetos da cena. A cor e nossa (nao esta na inspecao):
        verde fino. Custo sub-milissegundo (uma polilinha de 36
        pontos) — medido em testar_v09.py.
        """
        if not self.cfg.get("contorno_rosto", True):
            return
        pts = p[list(CONTORNO_ROSTO), :2].astype(np.int32).reshape(-1, 1, 2)
        cv2.polylines(saida, [pts], True, (0, 255, 0), 1, cv2.LINE_AA)
        self.vezes_contorno += 1

    def _sortear_tempo_contato(self):
        """Duracao do estado atual, como o dele (A39).

        Contato: Random.Range(5, 11) = 5-10 s; pausa: Random.Range(3, 6)
        = 3-5 s. Com temporizar_aleatorio desligado, usa os valores
        fixos do config (4,0/1,2 s da v0.5).
        """
        if not self.cfg.get("temporizar_aleatorio", True):
            return float(self.cfg.get(
                "tempo_contato" if self.estado_contato == "contato"
                else "tempo_pausa", 4.0))
        if self.estado_contato == "contato":
            return float(self.rng.randint(5, 10))
        return float(self.rng.randint(3, 5))

    # ----- calibracao -----
    def comecar_calibracao(self):
        self.amostras = []
        self.inicio_calib = time.monotonic()

    def _calibrar(self, leitura, olhos_abertos, p):
        passou = time.monotonic() - self.inicio_calib
        if passou > 0.7 and olhos_abertos:   # espera a pessoa olhar para a camera
            self.amostras.append(leitura)
        if passou < 2.5:
            self.estado = "CALIBRANDO: olhe para a CAMERA"
            return True
        if len(self.amostras) >= 10:
            self.cfg["calibrado"] = [float(v) for v in np.median(self.amostras, axis=0)]
            # Centro da iris quando olha para a lente (para o modo Geometric):
            # deslocamento da iris em relacao ao meio do olho, em (ao_longo, baixo).
            desloc = []
            for a, b, i, _, _ in OLHOS:
                eixo = p[b, :2] - p[a, :2]
                comp = float(np.linalg.norm(eixo)) or 1.0
                ao_longo = eixo / comp
                para_baixo = np.array([-ao_longo[1], ao_longo[0]])
                d = p[i, :2] - (p[a, :2] + p[b, :2]) / 2
                desloc.append((float(d @ ao_longo) / comp, float(d @ para_baixo) / comp))
            self.centro_iris_cal = [float(v) for v in np.median(desloc, axis=0)]
            self.cfg["centro_iris_cal"] = self.centro_iris_cal
            salvar_config(self.cfg)
            print("Calibrado e salvo.")
            LOG.info("calibracao salva: %s centro_iris=%s",
                     self.cfg["calibrado"], self.centro_iris_cal)
        else:
            print("Calibracao falhou (poucas leituras). Tente de novo.")
        self.amostras = None
        return False

    # ----- guarda de oclusao (heuristica propria, NAO existe no Icontact) -----
    def _olho_coberto(self, quadro, p, olho, i, giro_caixa=0.0):
        """True se a caixa do olho parece coberta por mao/cabelo.

        Heuristica: quando a mao cobre o olho, a maior parte da caixa fica da
        cor da pele da bochecha (a iris some). Exige varios quadros seguidos
        para nao desligar por engano. NAO TESTADA com mao real: pode falhar
        com oculos de armação grossa ou sombra forte. Tecla O desliga.
        """
        if not self.cfg.get("oclusao", True):
            return False
        caixa = caixa_olho(quadro, p[olho[0], :2], p[olho[1], :2], giro_caixa)
        pele = cor_pele(p, quadro)
        if caixa is None or pele is None:
            return self.ocluido[i]
        x0, y0, x1, y1 = caixa[:4]
        pedaco = quadro[y0:y1, x0:x1].astype(np.float32)
        perto = np.all(np.abs(pedaco - pele[None, None, :]) < 45, axis=2)
        fracao = float(perto.mean())
        # E4 — segundo sinal: a iris tem que estar invalida/muito pequena
        # tambem. Sozinha, a cor de pele desliga com armação grossa de
        # oculos ou sombra forte (falso positivo).
        coberto_agora = fracao > float(self.cfg.get("oclusao_limiar", 0.65))
        if coberto_agora and self.cfg.get("oclusao_dois_sinais", False):
            larg = float(np.linalg.norm(p[olho[1], :2] - p[olho[0], :2]))
            razao = diametro_iris(p, olho) / max(larg, 1e-6)
            iris_invalida = (not np.isfinite(razao)
                             or razao < float(self.cfg.get("oclusao_iris_min", 0.20)))
            coberto_agora = iris_invalida
        if coberto_agora:
            self.oclusao_cont[i] += 1
        else:
            self.oclusao_cont[i] = 0
        coberto = self.oclusao_cont[i] >= int(self.cfg.get("oclusao_quadros", 4))
        if coberto and not self.ocluido[i] and time.monotonic() - self._aviso_oclusao > 5:
            self._aviso_oclusao = time.monotonic()
            LOG.info("olho %d coberto (fracao de pele %.2f); correcao desligada",
                     i, fracao)
        self.ocluido[i] = coberto
        return coberto

    def _atualizar_fade(self, i, alvo, dt):
        """Fade do overlay de um olho (v0.7, A60/A62 — igual ao dele).

        So vale no modo overlay; a rampa de 150 ms de `forca_atual`
        continua valendo para warp/geometric. O fade so mexe no alfa
        das camadas desenhadas (aplicado em `_desenhar_overlay`).
        """
        # Olho fechou -> some na hora (Immediately) e guarda o tipo.
        if not self.olho_aberto[i]:
            if self.fade[i] > 0.0:
                self.fade_imediato[i] += 1
            self.fade[i] = 0.0
            self.ultimo_fade[i] = 1
            self.fade_tempo[i] = 0.0
            return
        # Alvo zero (pausa, oclusao, olhar longe) ou cabeca torta ->
        # some devagar (Gradually), passo -0,2 a cada 0,1 s. Sem clamp:
        # o ultimo passo vai a -0,2 antes de parar (como o dele).
        if alvo <= 0.005 or not self.cabeca_reta:
            self.ultimo_fade[i] = 0
            self.fade_tempo[i] += max(dt, 0.0)
            while self.fade_tempo[i] >= 0.1 and self.fade[i] >= 0.0:
                self.fade_tempo[i] -= 0.1
                self.fade[i] -= 0.2
                self.fade_passos[i] += 1
            return
        # Voltou a olhar -> aparece com o ultimo tipo usado.
        if self.ultimo_fade[i] == 1:
            self.fade[i] = 1.0
            self.fade_tempo[i] = 0.0
        else:
            self.fade_tempo[i] += max(dt, 0.0)
            while self.fade_tempo[i] >= 0.1 and self.fade[i] <= 1.0:
                self.fade_tempo[i] -= 0.1
                self.fade[i] += 0.2
                self.fade_passos[i] += 1
        self.fade_max_obs[i] = max(self.fade_max_obs[i], self.fade[i])

    # ----- um quadro -----
    def corrigir(self, quadro, p, tempo):
        """Devolve o quadro com os olhos corrigidos (nao altera o original)."""
        if p is None:
            # Segura o ultimo rosto por ate 0,25 s (anti-tremeluzir). Sem
            # isso a forca caia a zero num unico quadro sem deteccao.
            if (self.ultimo_p is not None and self.tempo_ultimo_p is not None
                    and tempo - self.tempo_ultimo_p <= 0.25):
                p = self.ultimo_p
                self.vezes_hold += 1
            else:
                self.forca_atual = [0.0, 0.0]
                self.mapas = [None, None]
                self.estado = "sem rosto"
                return quadro
        else:
            self.ultimo_p = p
            self.tempo_ultimo_p = tempo
        # Rosto pequeno demais no quadro: a correcao fica invisivel
        # (video v05: olho com 12 px, nada mudou nos pixels).
        # E5 — olho minimo configuravel (antes: 18 px fixo).
        self.rosto_pequeno = (largura_olho(p)
                              < float(self.cfg.get("olho_min_px", 18.0))
                              * (quadro.shape[1] / 640.0))

        dt = 1 / 30 if self.tempo is None else tempo - self.tempo
        self.tempo = tempo
        # v0.5 — temporizar o contato (EyeContactTiming): faz e desfaz o
        # contato em vez de olhar fixo. So vale no modo overlay (ou com
        # temporizar_contato ligado nos outros modos). A rampa de 150 ms
        # que ja existe suaviza a entrada e a saida do contato.
        # v0.6 (A39, C-A6) — os tempos sao os reais dele, aleatorios:
        # contato 5-10 s, pausa 3-5 s (antes: 4,0/1,2 s fixos).
        if self.cfg.get("temporizar_contato", True) and self.modo == "overlay":
            self.tempo_estado += max(dt, 0.0)
            if self.tempo_estado >= self.limite_contato:
                self.tempo_estado = 0.0
                self.estado_contato = ("pausa" if self.estado_contato == "contato"
                                       else "contato")
                self.trocas_contato += 1
                self.limite_contato = self._sortear_tempo_contato()
            if self.estado_contato == "contato":
                self.tempo_em_contato += max(dt, 0.0)
        self.tempo_total += max(dt, 0.0)
        # v0.9 (A73) — contagem regressiva: 300 s (ou
        # `contagem_segundos`) desde o primeiro rosto; no zero o
        # contato forcado desliga (o main aplica o corte, uma vez
        # so — ver main()). O visor e `contagem_texto()`.
        if not self.contagem_cortou:
            self.contagem_restante = max(
                0.0, self.contagem_total - self.tempo_total)
            if self.tempo_total >= self.contagem_total:
                self.contagem_cortou = True
                self.tempo_corte = float(self.tempo_total)
                LOG.info("contagem 5:00 zerou apos %.1f s: contato desligado",
                         self.tempo_total)
        # v0.6 (A37) — a pupila respira: 0,5-1,2x, passo 0,01 a cada 0,1 s,
        # limites aleatorios a cada ciclo (min 0,5-1,0, max 1,0-1,2).
        if self.cfg.get("pupila_respira", True) and self.modo == "overlay":
            self.tempo_pupila += max(dt, 0.0)
            while self.tempo_pupila >= 0.1:
                self.tempo_pupila -= 0.1
                for i in range(2):
                    self.pupila_escala[i] += 0.01 * self.pupila_dir[i]
                    if self.pupila_dir[i] > 0 and self.pupila_escala[i] >= self.pupila_max[i]:
                        self.pupila_escala[i] = self.pupila_max[i]
                        self.pupila_dir[i] = -1
                        self.pupila_min[i] = self.rng.uniform(0.5, 1.0)
                    elif self.pupila_dir[i] < 0 and self.pupila_escala[i] <= self.pupila_min[i]:
                        self.pupila_escala[i] = self.pupila_min[i]
                        self.pupila_dir[i] = 1
                        self.pupila_max[i] = self.rng.uniform(1.0, 1.2)
                    self.pupila_min_obs[i] = min(self.pupila_min_obs[i],
                                                 self.pupila_escala[i])
                    self.pupila_max_obs[i] = max(self.pupila_max_obs[i],
                                                 self.pupila_escala[i])
        abertos = [abertura(p, o) for o in OLHOS]
        # v0.8 (A67/A44) — mensagem de centro: distancia do landmark 195
        # (ponta do nariz) ao centro do quadro. O dele compara com
        # distanceBuffer = 15 (unidades do Unity); aqui o limite e em
        # pixels, escalado pela largura do quadro (60 px num quadro de
        # 640 — ver PADRAO). Nao trava nada: so avisa no estado.
        altura_q, largura_q = quadro.shape[:2]
        self.dist_centro = float(np.hypot(
            p[195, 0] - largura_q / 2.0, p[195, 1] - altura_q / 2.0))
        limite_centro = float(self.cfg.get("centro_limite_px", 60.0)) \
            * (largura_q / 640.0)
        fora_centro = self.dist_centro > limite_centro
        if fora_centro and not self.rosto_fora_centro:
            self.vezes_fora_centro += 1
        self.rosto_fora_centro = fora_centro
        self.soma_dist_centro += self.dist_centro
        self.n_dist_centro += 1
        # v0.6 (A34) — rolagem da cabeca (landmarks 4/168) com histerese:
        # sai de reto acima de 20 graus, so volta a reto dentro de 18.
        self.rolagem = rolagem_cabeca(p)
        if abs(self.rolagem) > 20.0:
            self.cabeca_reta = False
        elif abs(self.rolagem) <= 18.0:
            self.cabeca_reta = True
        # v0.6 (A43) — olho aberto com histerese: abre >= 0,18, fecha
        # <= 0,10; entre os dois, fica como estava (nao tremeluz).
        for i in range(2):
            if abertos[i] >= 0.18 and not self.olho_aberto[i]:
                self.olho_aberto[i] = True
                self.trocas_olho[i] += 1
            elif abertos[i] <= 0.10 and self.olho_aberto[i]:
                self.olho_aberto[i] = False
                self.trocas_olho[i] += 1
        # v1.0 (A38) — aviso de pouca luz igual ao dele: a corrotina
        # dele (CalculateLightIntensityCoroutine) reavalia 1x/s nos
        # 5 s iniciais e depois apaga o indicador; a formula e a media
        # simples (r+g+b)/3 sobre todos os pixels (a ponderada media
        # os mesmos valores nos 7 videos — E-V10-3 — mas a dele e a
        # simples, e e ela que fica). O aviso continua sendo so aviso:
        # nao ajusta brilho (o auto dele era so isso).
        if self.tempo_inicio is None:
            self.tempo_inicio = tempo
        if (self.cfg.get("brilho_auto", True)
                and tempo - self.tempo_inicio <= 5.0):
            if (self._tempo_ultima_luz is None
                    or tempo - self._tempo_ultima_luz >= 1.0):
                self._tempo_ultima_luz = tempo
                self.luz_media = float(
                    np.mean(quadro.astype(np.float32) / 255.0))
                self.aviso_luz_baixa = self.luz_media < 0.5
                self.luz_avaliacoes += 1
                if self.aviso_luz_baixa:
                    LOG.info("pouca luz no ambiente (lum %.2f); acenda mais luz",
                             self.luz_media)
        # v0.9 (A74) — indicador de baixa resolucao, como o
        # lowResolution dele: ligado com o filtro "Low" (2 MP),
        # desligado com "Medium"/"High". Decidido nos 5 s iniciais,
        # junto com o aviso de luz.
        if (self.aviso_baixa_resolucao is None
                and tempo - self.tempo_inicio <= 5.0):
            self.aviso_baixa_resolucao = \
                str(self.cfg.get("resolucao", "")) == "baixa"
        lado_cab, cima_cab = angulos_cabeca(p)
        cabeca = math.hypot(lado_cab, cima_cab)
        # v1.0 (§5) — cabeca alem da trava (o overlay nao aplica): o
        # limite e o "zero" da trava de cabeca (pitch 25 / yaw 30 no
        # perfil padrao). So nesse caso o overlay em perfil desenha.
        cabeca_travada = (
            abs(cima_cab) > float(self.cfg.get("cabeca_cima_zero", 25.0))
            or abs(lado_cab) > float(self.cfg.get("cabeca_lado_zero", 30.0)))
        leitura = leitura_olhar(p)
        if leitura is None:
            return quadro

        if self.amostras is not None and self._calibrar(leitura, min(abertos) >= 0.18, p):
            return quadro

        # "Lugar usual" = onde a pessoa mais olha (assumido como a tela).
        if min(abertos) >= 0.18 and cabeca <= 20:
            self.n_usual += 1
            parte = max(dt / 60.0, 1.0 / self.n_usual)
            self.usual = leitura.copy() if self.usual is None else \
                self.usual + (leitura - self.usual) * parte

        if self.cfg["calibrado"] is not None:
            olhar = leitura - np.array(self.cfg["calibrado"])
        else:
            usual = leitura if self.usual is None else self.usual
            olhar = leitura - usual - (self.cfg["camera_acima"], 0.0)
        olhar = [f(float(v), dt) for f, v in zip(self.filtros, olhar)]
        preciso = (-olhar[0], -olhar[1])     # giro necessario para encarar a camera

        c = self.cfg
        # E6 — curva em S nos limiares de olhar e cabeca (antes: rampa linear).
        trava_geral = (
            caindo_suave(math.hypot(*olhar), c["vertical_total"], c["vertical_zero"])
            * caindo_suave(abs(olhar[1]), c["lado_total"], c["lado_zero"])
            * caindo_suave(abs(cima_cab), c.get("cabeca_cima_total", 20.0),
                           c.get("cabeca_cima_zero", 35.0))
            * caindo_suave(abs(lado_cab), c.get("cabeca_lado_total", 20.0),
                           c.get("cabeca_lado_zero", 35.0))
            * float(np.clip(c["forca"], 0, 1)))
        # v0.6 (A34) — a trava de rolagem foi TESTADA e REVERTIDA: zerar
        # a correcao quando |rolagem| > 20 graus cortou 10,8 pontos de
        # "corrigindo" no v04 (95,3% -> 84,5%) sem nenhum beneficio — o
        # programa dele NAO desliga o efeito com a cabeca inclinada, ele
        # COMPENSA (deslocamento da iris, item 4) e so avisa. A rolagem
        # continua medida, com histerese, alimenta a compensacao e o
        # aviso "cabeca inclinada" no estado. Ver RELATORIO_TESTE06.md.

        # E3 — giro da caixa para compensar o yaw da cabeca (0 se desligado).
        giro_caixa = (-float(lado_cab) * float(c.get("compensar_pose_fracao", 0.5))
                      if c.get("compensar_pose", False) else 0.0)

        # Fonte dos pixels: sem o reflexo, para o giro nao deforma-lo.
        fonte = quadro
        destaques = [None, None]
        if c.get("proteger_reflexo", True):
            fonte = quadro.copy()
            for i, olho in enumerate(OLHOS):
                caixa = caixa_olho(quadro, p[olho[0], :2], p[olho[1], :2], giro_caixa)
                if caixa is None:
                    continue
                x0, y0, x1, y1 = caixa[:4]
                centro = (p[olho[2], 0] - x0, p[olho[2], 1] - y0)
                achado = levantar_reflexo(fonte[y0:y1, x0:x1].copy(), centro,
                                          diametro_iris(p, olho))
                if achado is not None:
                    limpa, camada, _centro = achado
                    fonte[y0:y1, x0:x1] = limpa
                    destaques[i] = (camada, (x0, y0))

        saida = quadro.copy()
        if self.modo == "desligado":
            self.forca_atual = [0.0, 0.0]
            self.mapas = [None, None]
            self.estado = "DESLIGADO (tecla V para trocar o modo)"
            # v0.9 (A75) — o contorno e da cena, nao do efeito: aparece
            # mesmo com o contato desligado (como o dele).
            self._desenhar_contorno(saida, p)
            return saida
        for i, olho in enumerate(OLHOS):
            coberto = self._olho_coberto(quadro, p, olho, i, giro_caixa)
            alvo = trava_geral * subindo(abertos[i], 0.10, 0.18)
            if coberto:
                alvo = 0.0
            # v0.5 — na pausa do contato, o alvo e zero: o olho volta ao
            # natural (a rampa de 150 ms abaixo suaviza a saida).
            if (self.modo == "overlay" and self.cfg.get("temporizar_contato", True)
                    and self.estado_contato == "pausa"):
                alvo = 0.0
            # v0.7 (A60/A62) — fade do overlay, igual ao dele. So no
            # overlay: a rampa de 150 ms continua para warp/geometric.
            if self.modo == "overlay":
                self._atualizar_fade(i, alvo, dt)
            passo = max(dt, 0.0) / 0.15      # liga/desliga suave em 150 ms
            self.forca_atual[i] += float(np.clip(alvo - self.forca_atual[i], -passo, passo))
            giro = [float(np.clip(v * self.forca_atual[i], -GIRO_MAX, GIRO_MAX))
                    for v in preciso]
            if self.forca_atual[i] < 0.005 or (self.modo != "overlay"
                                               and math.hypot(*giro) < 0.05):
                self.mapas[i] = None
                # v0.5 — plano B: o warp nao aplica (cabeca virada alem da
                # trava, forca zero), mas o olho esta aberto e a iris e
                # valida — desenha o overlay com forca 0.7 em vez de deixar
                # o olho como esta. Limite conhecido (o mesmo do AICONTACT):
                # virar demais a cabeca arruina o efeito.
                if (self.modo in ("warp", "geometric")
                        and self.cfg.get("overlay_plano_b", True)
                        and self.olho_aberto[i] and not coberto
                        and np.isfinite(diametro_iris(p, olho))
                        and diametro_iris(p, olho) > 0):
                    self._desenhar_overlay(saida, quadro, p, olho, i,
                                           giro_caixa, forca=0.7)
                    self.vezes_plano_b += 1
                # v1.0 (§5) — overlay em perfil a 0,7: no modo overlay,
                # com a cabeca alem da trava (e SO nesse caso — nao na
                # pausa, nao com o olho fechado, nao com oclusao, nao
                # olhando para longe), desenha o overlay a 0,7 como o
                # plano B. Medir em v03/v07; se ficar errado, volta
                # para False (o padrao). A decisao da v0.5 continua
                # valendo como criterio: desenhar um olho olhando para
                # a camera numa cabeca de lado estaria errado.
                elif (self.modo == "overlay"
                        and self.cfg.get("overlay_perfil", False)
                        and self.estado_contato == "contato"
                        and cabeca_travada
                        and self.olho_aberto[i] and not coberto
                        and np.isfinite(diametro_iris(p, olho))
                        and diametro_iris(p, olho) > 0):
                    self._desenhar_overlay(saida, quadro, p, olho, i,
                                           giro_caixa, forca=0.7)
                    self.vezes_overlay_perfil += 1
                continue
            if self.modo == "overlay":
                self._desenhar_overlay(saida, quadro, p, olho, i, giro_caixa,
                                       alfa_extra=float(np.clip(self.fade[i], 0, 1)))
            elif self.modo == "geometric":
                self._girar_geometrico(saida, quadro, p, olho, giro, i, giro_caixa)
            else:
                self._girar_olho(saida, fonte, p[olho[0], :2], p[olho[1], :2],
                                 giro, i, destaques[i], p[olho[2], :2], giro_caixa)

        media = sum(self.forca_atual) / 2
        if any(self.ocluido):
            self.estado = "mao/cabelo no olho: sem correcao"
        else:
            self.estado = (f"corrigindo {media * 100:3.0f}% [{self.modo}]" if media > 0.05
                           else "olhando longe/piscando: sem correcao")
        if self.rosto_pequeno:
            self.estado += " | rosto pequeno: chegue mais perto da camera"
        if not self.cabeca_reta:
            self.estado += f" | cabeca inclinada {self.rolagem:+.0f} graus"
        # v1.0 (A38) — o aviso de pouca luz some depois dos 5 s
        # iniciais (DisableLightIntensityIndicator dele); antes ficava
        # exibido sem limite. O valor medido (aviso_luz_baixa) fica
        # registrado; so a exibicao desliga.
        if (self.aviso_luz_baixa and self.tempo_inicio is not None
                and tempo - self.tempo_inicio <= 5.0):
            self.estado += " | pouca luz: acenda mais luz"
        # v0.8 (A67/A44) — mensagem de centro, como a "Face Center" dele.
        if self.cfg.get("mensagem_centro", True) and self.rosto_fora_centro:
            self.estado += " | centralize o rosto"
        # v0.9 (A74) — indicador de baixa resolucao: so nos 5 s
        # iniciais (depois a corrotina dele desliga os dois
        # indicadores — luz e resolucao).
        if (self.aviso_baixa_resolucao and self.tempo_inicio is not None
                and tempo - self.tempo_inicio <= 5.0):
            self.estado += " | resolução baixa"
        # v0.9 (A75) — contorno do rosto na saida (previa e camera
        # virtual), como as faceOutlines dele.
        self._desenhar_contorno(saida, p)
        return saida

    def _girar_olho(self, saida, quadro, canto_a, canto_b, giro, i,
                    destaque=None, centro_iris=None, giro_caixa=0.0):
        recorte = recortar(quadro, canto_a, canto_b, giro_caixa)
        if recorte is None:
            return
        entrada, (origem, cruz, desce, largura, altura) = recorte

        # Retangulo reto da imagem que contem a caixa (inclinada) do olho.
        caixa = caixa_olho(quadro, canto_a, canto_b, giro_caixa)
        if caixa is None:
            return
        x0, y0, x1, y1 = caixa[:4]
        if x1 - x0 < 8 or y1 - y0 < 8:
            return

        # Os modelos so conhecem um olho: o outro e mostrado espelhado.
        espelho = i == 1
        if espelho:
            entrada = np.ascontiguousarray(entrada[:, :, ::-1])
            giro = [giro[0], -giro[1]]

        def desespelhar(m):
            if not espelho:
                return m
            m = m[:, ::-1].copy()
            m[:, :, 0] *= -1
            return m

        # E1c — se o giro e a forca quase nao mudaram, o mapa anterior
        # ja e a resposta: pula a inferencia do modelo neste quadro.
        lim_giro = float(self.cfg.get("reusar_mapa_giro", 1.0))
        lim_forca = float(self.cfg.get("reusar_mapa_forca", 0.05))
        ultimo = self.ultimo_giro[i]
        if (self.cfg.get("reusar_mapa", False) and self.mapas[i] is not None
                and ultimo is not None
                and abs(giro[0] - ultimo[0]) < lim_giro
                and abs(giro[1] - ultimo[1]) < lim_giro
                and abs(self.forca_atual[i] - self.ultima_forca[i]) < lim_forca):
            mapa = self.mapas[i]
            self.vezes_reuso[i] += 1
        else:
            mapa = desespelhar(rodar_warp(self.modelo, entrada, giro))

            # Mistura com a resposta anterior para nao tremeluzir.
            anterior = self.mapas[i]
            if anterior is not None:
                mudou = float(np.abs(anterior[:, :, :2] - mapa[:, :, :2]).mean())
                parte = 0.25 + 0.75 * min(mudou / 0.004, 1.0)
                mapa = anterior + (mapa - anterior) * parte
            self.mapas[i] = mapa
            self.ultimo_giro[i] = list(giro)
            self.ultima_forca[i] = float(self.forca_atual[i])

        # Rede pessoal (se treinada): redesenha detalhes por cima do recorte movido.
        residuo = None
        if self.redesenho is not None and self.usar_redesenho:
            movida = deformar(entrada, desespelhar(mapa).astype(np.float32))
            residuo = self.redesenho.run(["residuo"], {
                "movido": movida[None], "original": entrada[None],
                "giro": np.array([giro], dtype=np.float32)})[0][0]
            residuo = residuo.transpose(1, 2, 0)[:, :, ::-1]      # RGB -> BGR
            if espelho:
                residuo = residuo[:, ::-1]
            residuo = np.ascontiguousarray(residuo, dtype=np.float32)

        # Aplica o mapa nos pixels originais da camera (mantem a nitidez).
        gx, gy = np.meshgrid(np.arange(x0, x1, dtype=np.float32) + 0.5,
                             np.arange(y0, y1, dtype=np.float32) + 0.5)
        dx, dy = gx - origem[0], gy - origem[1]
        pu = (dx * cruz[0] + dy * cruz[1]) / (largura ** 2)
        pv = (dx * desce[0] + dy * desce[1]) / (altura ** 2)

        mascara = borda(pu) * borda(pv)
        no_mapa = cv2.remap(mapa.astype(np.float32),
                            (pu * LARG - 0.5).astype(np.float32),
                            (pv * ALT - 0.5).astype(np.float32),
                            cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        a = mascara * no_mapa[:, :, 0] / 2
        d = mascara * no_mapa[:, :, 1] / 2
        de_x = gx + a * cruz[0] + d * desce[0] - 0.5
        de_y = gy + a * cruz[1] + d * desce[1] - 0.5
        luz = mascara * no_mapa[:, :, 2] * 255
        movido = cv2.remap(quadro, de_x.astype(np.float32), de_y.astype(np.float32),
                           cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        movido = movido.astype(np.float32) + luz[:, :, None]
        if residuo is not None:
            extra = cv2.remap(residuo, (pu * LARG - 0.5).astype(np.float32),
                              (pv * ALT - 0.5).astype(np.float32),
                              cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
            movido += extra * (mascara * 255)[:, :, None]
        # Reflexo de volta: deslocado de metade do movimento da iris.
        if destaque is not None and centro_iris is not None:
            camada, (bx, by) = destaque
            # Deslocamento da iris no recorte 96x64, amostrado no centro da iris.
            pu_iris = float(np.clip(
                ((centro_iris - origem) @ cruz) / (largura ** 2), 0, 1))
            pv_iris = float(np.clip(
                ((centro_iris - origem) @ desce) / (altura ** 2), 0, 1))
            ix = min(LARG - 1, max(0, int(pu_iris * LARG)))
            iy = min(ALT - 1, max(0, int(pv_iris * ALT)))
            mx = float(np.clip(mapa[iy, ix, 0], -1, 1))
            my = float(np.clip(mapa[iy, ix, 1], -1, 1))
            desloc = (mx / 2 * cruz + my / 2 * desce) * REFLEXO_SEGUE
            matriz = np.float32([[1, 0, desloc[0]], [0, 1, desloc[1]]])
            pedaco = camada[y0 - by:y1 - by, x0 - bx:x1 - bx]
            camada_movida = cv2.warpAffine(
                pedaco, matriz, (x1 - x0, y1 - y0),
                flags=cv2.INTER_LINEAR, borderMode=cv2.BORDER_CONSTANT, borderValue=0)
            movido = movido + camada_movida
        movido = np.clip(movido + 0.5, 0, 255)
        regiao = saida[y0:y1, x0:x1]
        regiao[mascara > 0] = movido[mascara > 0].astype(np.uint8)

    def _alvo_iris(self, p, olho, i):
        """Onde a iris deveria estar olhando para a camera (posicao alvo).

        Mesma conta do modo Geometric: centro calibrado da iris (onde ela
        estava quando a pessoa olhava para a lente) ou, sem calibrar, o
        meio do olho subido pela altura da camera. Devolve (alvo, raio, comp).
        """
        a, b, iris_idx, _, _ = olho
        canto_a, canto_b = p[a, :2], p[b, :2]
        eixo = canto_b - canto_a
        comp = float(np.linalg.norm(eixo)) or 1.0
        ao_longo = eixo / comp
        para_baixo = np.array([-ao_longo[1], ao_longo[0]])
        meio_olho = (canto_a + canto_b) / 2
        raio = diametro_iris(p, olho) * 12.0 / 11.7 / 2
        if self.centro_iris_cal is not None:
            alvo = meio_olho + ao_longo * (self.centro_iris_cal[0] * comp) \
                + para_baixo * (self.centro_iris_cal[1] * comp)
        else:
            alvo = meio_olho - para_baixo * (
                raio * math.sin(math.radians(self.cfg.get("camera_acima", 10.0))))
        return alvo, raio, comp

    def _mascara_olho(self, p, i, h_c, w_c, x0, y0, rx, ry,
                      meio, ao_longo, para_baixo, r_iris, expandir=1.0):
        """Mascara do olho: poligono dos 9 pontos da palpebra (v0.6, A47).

        As listas sao os landmarks FaceMesh do contorno dos olhos (9 por
        palpebra): cima + baixo invertida, sem repetir os cantos. A borda
        e suavizada com blur proporcional ao tamanho do olho. Se os
        pontos falharem (NaN, fora do recorte), cai para a elipse da
        v0.5, que e o mesmo formato com menos precisao.
        v0.8 (A67/A45) — `expandir`: quando a pessoa olha para baixo, o
        poligono alarga na vertical ao redor do centro do olho (o
        `expandEyes` dele); 1,0 = sem expandir.
        """
        def elipse():
            yy, xx = np.mgrid[0:h_c, 0:w_c].astype(np.float32)
            rel_x = (xx - meio[0]) * ao_longo[0] + (yy - meio[1]) * ao_longo[1]
            rel_y = (xx - meio[0]) * para_baixo[0] + (yy - meio[1]) * para_baixo[1]
            dist = np.sqrt((rel_x / max(rx, 1e-6)) ** 2
                           + (rel_y / max(ry, 1e-6)) ** 2)
            return 1.0 - suavizar_subida(dist, 0.75, 1.0)

        if not self.cfg.get("mascara_9_pontos", True):
            return elipse()
        try:
            cima, baixo = PALPEBRAS[i]
            pts = [p[idx, :2] - np.array([x0, y0], dtype=np.float32)
                   for idx in list(cima) + list(baixo[1:-1])[::-1]]
            pts = np.array(pts, dtype=np.float32)
            if not np.all(np.isfinite(pts)):
                return elipse()
            if expandir != 1.0:
                # v0.8 (A67/A45) — alarga o olho na vertical ao redor do
                # centro do olho (a palpebra de cima desce quando olha
                # para baixo; alargar devolve a abertura do olho).
                pts[:, 1] = meio[1] + (pts[:, 1] - meio[1]) * float(expandir)
            if (pts[:, 0] < -5).any() or (pts[:, 0] > w_c + 5).any() \
                    or (pts[:, 1] < -5).any() or (pts[:, 1] > h_c + 5).any():
                return elipse()
            mascara = np.zeros((h_c, w_c), dtype=np.float32)
            cv2.fillPoly(mascara, [pts.astype(np.int32)], 1.0)
            if float(mascara.max()) <= 0:
                return elipse()
            sigma = max(1.5, float(r_iris) * 0.2)
            mascara = cv2.GaussianBlur(mascara, (0, 0), sigma)
            return np.clip(mascara, 0.0, 1.0)
        except (IndexError, ValueError):
            return elipse()

    def _desenhar_overlay(self, saida, quadro, p, olho, i, giro_caixa=0.0,
                          forca=None, alfa_extra=1.0):
        """Modo overlay (v0.5, ideia do AICONTACT — so o caminho, nao o desenho).

        Em vez de deformar os pixels (warp) ou mover a iris (geometric),
        DESENHA o olho em camadas por cima do olho real, alinhadas aos
        landmarks da iris: esclera, iris (com aro), pupila e glint. A iris
        se move com os pixels originais dela (mantem textura e cor reais —
        um disco de cor plana ficava falso, "olho morto", verificado em
        video em 2026-12-05); o lugar de onde ela saiu vira esclera com a
        cor amostrada do branco do olho. Os sliders de brilho
        (brilho_iris/pupila/esclera) multiplicam cada camada; com
        brilho_auto, a base NAO e ajustada (so o aviso de pouca luz;
        fator_auto = 1.0 sempre, desde a v0.6, igual ao dele). A mistura
        usa uma mascara eliptica com borda suave, escalada pela forca do
        contato (some na pausa).
        """
        a, b, iris_idx, _, _ = olho
        # v1.0 (E-V10-6) — zera o deslocamento registrado antes de
        # desenhar: se o olho nao desenhar neste quadro (forca baixa,
        # caixa invalida), a metrica de naturalidade nao le o valor
        # velho do quadro anterior (o max 0,486 em v05 era isso).
        self.desloc_ultimo[i] = None
        caixa = caixa_olho(quadro, p[a, :2], p[b, :2], giro_caixa)
        if caixa is None:
            return
        x0, y0, x1, y1 = caixa[:4]
        if x1 - x0 < 8 or y1 - y0 < 8:
            return
        centro_iris = p[iris_idx, :2]
        alvo, _raio, comp = self._alvo_iris(p, olho, i)
        if forca is None:
            forca = float(np.clip(self.forca_atual[i], 0, 1))
        if forca < 0.05:
            return
        # v0.7 (A60) — o fade so mexe no alfa das camadas (como o
        # SpriteRenderer.color dele: RGB preservado); o deslocamento
        # da iris continua usando a forca cheia. Com alfa zero, nem
        # desenha (economiza o trabalho do recorte).
        if alfa_extra <= 0.0:
            return
        # v0.8 (A67/A45) — expandir ao olhar para baixo: a iris esta no
        # terco de baixo da tela E o contato esta ligado (chegou ate
        # aqui desenhando) -> expandEyes: o olho desenhado alarga na
        # vertical. O fator exato dele nao esta na inspecao — so a
        # condicao foi mapeada; o nosso usa expandir_fator (1,15).
        expandir = 1.0
        if (self.cfg.get("expandir_baixo", True)
                and centro_iris[1] > 2 * quadro.shape[0] / 3):
            expandir = float(self.cfg.get("expandir_fator", 1.15))
            if not self.expandir_ativo[i]:
                self.vezes_expandir[i] += 1
            self.expandir_ativo[i] = True
        else:
            self.expandir_ativo[i] = False
        # v1.1 (E-V11-1) — o vetor do OLHAR (alvo - centro da iris)
        # pode ser ampliado por `overlay_olhar_fator` (1.0 = v1.0) e
        # o teto passa a ser `overlay_desloc_teto` (0.35 = v1.0), em
        # larguras de olho. O teto vale para o deslocamento TOTAL
        # (correcao + compensacao), como na v1.0.
        fator_olhar = float(self.cfg.get("overlay_olhar_fator", 1.0))
        desloc = (alvo - centro_iris) * forca * fator_olhar
        maximo = float(self.cfg.get("overlay_desloc_teto", 0.35)) * comp
        norma = float(np.linalg.norm(desloc))
        if norma > maximo:
            desloc = desloc * (maximo / norma)
        # v0.6 (A41) — deslocamento da iris dele (ScaleAndPosition):
        # xAxisOffset = angulo (rolagem) x 0,25, compensando a rolagem;
        # yAxisOffset 8/9/11 por terco da tela (cima/meio/baixo). A
        # unidade dele e do Unity (centrada em 3); aqui 0,25 px por
        # grau/unidade — o "desloca um pouco" dele. Vale para os pixels
        # movidos e para o disco desenhado (os dois usam `desloc`).
        # v1.0 (A41) — regra straightFace: com a cabeca reta
        # (|rolagem| < 10 graus) a posicao e a iris real — a
        # compensacao dx/dy nao se aplica. E o -3: so existe no
        # caminho de video dele; no caminho AO VIVO (o nosso) os
        # offsets sao crus — por isso `deslocamento_centrado`
        # (True = centrado no terco do meio, como a v0.6; False =
        # cru, sem centragem; experimento E-V10-7).
        if self.cfg.get("deslocamento_iris", True):
            if (self.cfg.get("regra_cabeca_reta", True)
                    and abs(self.rolagem) < 10.0):
                dx, dy = 0.0, 0.0
                self.vezes_cabeca_reta += 1
            else:
                # v1.0 (§5) — fator da compensacao: 0,25 = o dele
                # (xAxisOffset = angulo x 0,25); 0,35 = experimento
                # para o overlay mexer mais (ele e mais sutil que o
                # warp). Vale para dx e dy.
                fator = float(self.cfg.get("overlay_desloc_fator", 0.25))
                dx = -self.rolagem * fator
                altura_quadro = quadro.shape[0]
                terco = (8 if centro_iris[1] < altura_quadro / 3 else
                         9 if centro_iris[1] < 2 * altura_quadro / 3 else 11)
                if self.cfg.get("deslocamento_centrado", False):
                    dy = -(terco - 9) * fator
                else:
                    dy = -terco * fator
            desloc = desloc + np.array([dx, dy])
            self.soma_desloc_x += abs(dx)
            self.soma_desloc_y += abs(dy)
            self.n_desloc += 1
            # v1.0 (E-V10-6) — o teto 0,35 vale para o deslocamento
            # TOTAL (correcao + compensacao): na v0.9 a compensacao
            # entrava depois do teto e o v05 chegava a 0,572 larguras
            # de olho (acima do teto). Agora o total respeita o teto.
            norma = float(np.linalg.norm(desloc))
            if norma > maximo:
                desloc = desloc * (maximo / norma)
        centro_desenho = centro_iris + desloc
        # Novidade 1.0 (E-V10-6) — guarda o deslocamento aplicado
        # (correcao do olhar + compensacao) para a metrica de
        # naturalidade v1 (deslocamento relativo a largura do olho).
        self.desloc_ultimo[i] = np.array(desloc, dtype=np.float32)

        recorte = quadro[y0:y1, x0:x1].astype(np.float32)
        h_c, w_c = recorte.shape[:2]
        cx, cy = centro_iris[0] - x0, centro_iris[1] - y0
        tx, ty = centro_desenho[0] - x0, centro_desenho[1] - y0
        # Eixos da elipse do olho (meio entre os cantos, altura das palpebras).
        eixo = p[b, :2] - p[a, :2]
        comp_eixo = float(np.linalg.norm(eixo)) or 1.0
        ao_longo = eixo / comp_eixo
        para_baixo = np.array([-ao_longo[1], ao_longo[0]])
        meio = (p[a, :2] + p[b, :2]) / 2 - np.array([x0, y0])
        rx = comp_eixo / 2.0
        r_iris = max(float(np.linalg.norm(
            p[iris_idx + 1, :2] - p[iris_idx + 3, :2])), 1.0) / 2.0
        ry = max(float(np.linalg.norm(p[olho[4], :2] - p[olho[3], :2])) / 2.0,
                 r_iris * 0.9)
        yy, xx = np.mgrid[0:h_c, 0:w_c].astype(np.float32)
        # v0.6 (A47) — mascara pelos 9 pontos da palpebra (em vez da
        # elipse): poligono dos landmarks do contorno do olho, com
        # borda suave. Cai para a elipse se os pontos falharem.
        # v0.8 (A67/A45) — `expandir` alarga o poligono na vertical
        # quando olha para baixo.
        mascara = self._mascara_olho(p, i, h_c, w_c, x0, y0, rx, ry,
                                     meio, ao_longo, para_baixo, r_iris,
                                     expandir=expandir)
        if float(mascara.max()) <= 0:
            return
        # --- amostrar a cor do branco do olho ---
        dist_iris = np.hypot(xx - cx, yy - cy)
        dentro_iris = dist_iris <= r_iris * 0.7
        if int(dentro_iris.sum()) < 5:
            return
        # Dentro do olho = dentro da mascara (poligono de 9 pontos na
        # v0.6, elipse na v0.5); fora da iris, para amostrar o branco.
        dentro_olho = mascara > 0.5
        fora_iris = dentro_olho & (dist_iris > r_iris * 1.3)
        if int(fora_iris.sum()) >= 5:
            cor_esclera = np.median(recorte[fora_iris], axis=0)
        else:
            cor_esclera = np.array([235.0, 235.0, 235.0], dtype=np.float32)
        # v0.6 (A38, C-A4) — brilho_auto NAO ajusta mais brilho: o auto
        # dele era so o aviso de pouca luz (ver corrigir()); os sliders
        # continuam manuais. O fator fica 1,0 sempre.
        fator_auto = 1.0
        b_iris = float(self.cfg.get("brilho_iris", 1.0)) * fator_auto
        b_pupila = float(self.cfg.get("brilho_pupila", 1.0)) * fator_auto
        b_esclera = float(self.cfg.get("brilho_esclera", 1.0)) * fator_auto
        # v1.0 (§5) — claro automatico em luz fraca: quando o aviso de
        # pouca luz esta ligado, o overlay usa sozinho o brilho "claro"
        # (iris 1,5 / esclera 0,7 / pupila 0,6 — o preset do harness).
        # O dele NAO faz isso (so avisa) — o nosso vai alem dele aqui;
        # decisao registrada no RELATORIO_TESTE10.md.
        claro_auto = bool(self.cfg.get("claro_auto_luz_fraca", True)
                          and self.aviso_luz_baixa)
        if claro_auto:
            b_iris, b_esclera, b_pupila = 1.5, 0.7, 0.6
            self.vezes_claro_auto += 1
        # --- desenhar as camadas ---
        # 1. O lugar de onde a iris saiu vira esclera (cor amostrada).
        peso_origem = 1.0 - suavizar_subida(
            dist_iris / max(r_iris, 1e-6), 0.8, 1.0)
        desenhado = recorte.copy()
        desenhado = (desenhado * (1 - peso_origem[:, :, None])
                     + np.clip(cor_esclera * b_esclera, 0, 255)
                     * peso_origem[:, :, None])
        # 2. A iris se move com os pixels originais dela (textura e cor
        # reais) para a posicao alvo.
        matriz = np.float32([[1, 0, desloc[0]], [0, 1, desloc[1]]])
        movido = cv2.warpAffine(recorte, matriz, (w_c, h_c),
                                flags=cv2.INTER_LINEAR,
                                borderMode=cv2.BORDER_REPLICATE)
        # v0.8 (A67) — cor da iris / lentes 1-4: quando a cor nao e
        # "real", os pixels movidos da iris sao recoloridos preservando
        # a luminancia (a textura continua real, so o matiz muda, como
        # uma lente de contato colorida). Os valores RGB exatos dele
        # nao estao na inspecao — os tons sao padrao de iris, nossos.
        cor = str(self.cfg.get("cor_iris", "real"))
        if cor in CORES_IRIS:
            alvo_bgr = np.array(CORES_IRIS[cor], dtype=np.float32)
            alvo_bgr = alvo_bgr / max(float(alvo_bgr.mean()), 1e-6)
            lum = (0.114 * movido[:, :, 0] + 0.587 * movido[:, :, 1]
                   + 0.299 * movido[:, :, 2])[:, :, None]
            movido = np.clip(lum * alvo_bgr[None, None, :], 0, 255)
        peso_disco = 1.0 - suavizar_subida(
            np.hypot(xx - tx, yy - ty) / max(r_iris, 1e-6), 0.8, 1.0)
        disco = peso_disco[:, :, None]
        desenhado = (desenhado * (1 - disco)
                     + np.clip(movido * b_iris, 0, 255) * disco)
        # 3. Aro: escurece levemente a borda do disco (contorno da iris).
        # (0.85, nao 0.7: em luz fraca a iris ja e escura e o aro nao pode
        # virar preto — verificado em video em 2026-12-05.)
        # v1.0 (§5) — em luz fraca (claro automatico), o aro escurece
        # mais (0,7): reforco de contorno para o olho nao sumir no escuro.
        fator_aro = 0.7 if claro_auto else 0.85
        dist_alvo = np.hypot(xx - tx, yy - ty)
        aro = (dist_alvo > r_iris * 0.85) & (dist_alvo <= r_iris)
        desenhado[aro] = np.clip(desenhado[aro] * fator_aro, 0, 255)
        # 4. Pupila: escurece o centro do disco da iris pelo slider — sem
        # pintar de preto chapado (a pupila real ja veio com os pixels
        # movidos; pintar chapado deixava o olho "morto", verificado em
        # video em 2026-12-05).
        # v0.6 (A37) — a pupila respira: o raio e 0,45 do raio da iris
        # vezes a escala atual (0,5-1,2x, passo 0,01/0,1 s).
        # v1.0 (§5) — em luz fraca, a pupila escurece mais (reforco).
        r_pupila = max(r_iris * 0.45 * float(self.pupila_escala[i]), 1.0)
        disco_pupila = dist_alvo <= r_pupila
        fator_pupila = ((0.30 + 0.70 * b_pupila) if claro_auto
                        else (0.45 + 0.55 * b_pupila))
        desenhado[disco_pupila] = np.clip(
            desenhado[disco_pupila] * fator_pupila, 0, 255)
        # 5. Glint: ponto brilhante no alto da iris desenhada.
        gx, gy = tx - r_iris * 0.3, ty - r_iris * 0.35
        disco_glint = np.hypot(xx - gx, yy - gy) <= max(r_iris * 0.14, 1.0)
        desenhado[disco_glint] = np.array([245.0, 245.0, 245.0], dtype=np.float32)
        # 6. Delineador (v1.0, A12 — camada EyeLiner dele): linha fina
        # e escura ao longo da palpebra de cima (os 9 pontos de cima
        # do PALPEBRAS), so dentro da mascara do olho, alfa baixo
        # (sutil, como o dele). A cor e nossa (nao esta na inspecao).
        if self.cfg.get("delineador", True):
            pts_cima = np.array(
                [p[idx, :2] - np.array([x0, y0], dtype=np.float32)
                 for idx in PALPEBRAS[i][0]], dtype=np.int32)
            espessura = max(1, int(round(r_iris * 0.12)))
            masc_linha = np.zeros((h_c, w_c), dtype=np.uint8)
            cv2.polylines(masc_linha, [pts_cima.reshape(-1, 1, 2)],
                          False, 255, espessura)
            masc_linha = cv2.GaussianBlur(
                masc_linha, (0, 0), max(r_iris * 0.15, 0.8)
            ).astype(np.float32) / 255.0
            peso_linha = np.clip(masc_linha * mascara, 0, 1) * 0.4
            cor_linha = np.array([30.0, 25.0, 20.0], dtype=np.float32)
            desenhado = (desenhado * (1 - peso_linha[:, :, None])
                         + cor_linha * peso_linha[:, :, None])
        # 7. Sombra (v1.0, A12 — camada de sombra dele): faixa escura
        # e suave sob a palpebra de cima, caindo ate o centro do olho
        # (a palpebra faz sombra sobre a esclera e a iris). So dentro
        # da mascara; alfa maximo 0,25.
        if self.cfg.get("sombra", True):
            peso_sombra = np.clip((meio[1] - yy) / max(ry, 1e-6), 0, 1)
            peso_sombra = peso_sombra * peso_sombra
            peso_sombra = np.clip(peso_sombra * mascara, 0, 1) * 0.25
            cor_sombra = np.array([40.0, 35.0, 30.0], dtype=np.float32)
            desenhado = (desenhado * (1 - peso_sombra[:, :, None])
                         + cor_sombra * peso_sombra[:, :, None])
        # --- misturar com a imagem real, com a forca do contato ---
        # v0.7 (A60) — o fade multiplica o alfa (forca x fade).
        alfa = (mascara * forca * alfa_extra)[:, :, None]
        saida[y0:y1, x0:x1] = np.clip(
            recorte * (1 - alfa) + desenhado * alfa, 0, 255).astype(np.uint8)

    def _girar_geometrico(self, saida, quadro, p, olho, giro, i, giro_caixa=0.0):
        """Modo Geometric (reserva, sem ONNX): move a iris como um disco rigido.

        Ideia (da descricao publica do Open-Broadcast; nenhum codigo dele foi
        copiado): em vez de deformar os pixels com uma rede, translada a regiao
        da iris ate o centro desejado. O centro desejado vem da calibracao
        (onde a iris estava quando voce olhava para a lente) ou, sem calibrar,
        do meio do olho corrigido pela altura da camera. NAO TESTADO com
        webcam real: o resultado pode parecer mais "colado" que o do warp.
        A rede pessoal NAO se aplica aqui (ela foi treinada sobre o warp).
        """
        a, b, iris_idx, _, _ = olho
        canto_a, canto_b = p[a, :2], p[b, :2]
        caixa = caixa_olho(quadro, canto_a, canto_b, giro_caixa)
        if caixa is None:
            return
        x0, y0, x1, y1, origem, cruz, desce, largura, altura = caixa
        eixo = canto_b - canto_a
        comp = float(np.linalg.norm(eixo)) or 1.0
        ao_longo = eixo / comp
        para_baixo = np.array([-ao_longo[1], ao_longo[0]])
        centro_iris = p[iris_idx, :2]
        meio_olho = (canto_a + canto_b) / 2
        raio = diametro_iris(p, olho) * 12.0 / 11.7 / 2
        if self.centro_iris_cal is not None:
            alvo = meio_olho + ao_longo * (self.centro_iris_cal[0] * comp) \
                + para_baixo * (self.centro_iris_cal[1] * comp)
        else:
            # Sem calibrar: meio do olho, subido pela altura da camera.
            alvo = meio_olho - para_baixo * (
                raio * math.sin(math.radians(self.cfg.get("camera_acima", 10.0))))
        desloc = alvo - centro_iris
        # A forca ja esta embutida no `giro`? Nao: aqui o deslocamento e
        # escalado pela forca atual do olho (0 a 1) e travado em 35% da largura.
        desloc = desloc * float(np.clip(self.forca_atual[i], 0, 1))
        maximo = 0.35 * comp
        norma = float(np.linalg.norm(desloc))
        if norma > maximo:
            desloc = desloc * (maximo / norma)
        if norma < 0.5:
            return
        # Campo de deslocamento: 100% perto da iris, 0 na borda da elipse.
        gx, gy = np.meshgrid(np.arange(x0, x1, dtype=np.float32),
                             np.arange(y0, y1, dtype=np.float32))
        rel = np.stack([gx - centro_iris[0], gy - centro_iris[1]], axis=2)
        ao = rel @ ao_longo
        ab = rel @ para_baixo
        raio_x, raio_y = raio * 1.9, raio * 1.6
        dist_elipse = np.sqrt((ao / raio_x) ** 2 + (ab / raio_y) ** 2)
        peso = 1.0 - suavizar_subida(dist_elipse, 0.7, 1.0)
        de_x = (gx - desloc[0] * peso).astype(np.float32) - np.float32(x0)
        de_y = (gy - desloc[1] * peso).astype(np.float32) - np.float32(y0)
        movido = cv2.remap(quadro[y0:y1, x0:x1], de_x, de_y,
                           cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        regiao = saida[y0:y1, x0:x1].astype(np.float32)
        peso3 = peso[:, :, None]
        saida[y0:y1, x0:x1] = np.clip(
            regiao * (1 - peso3) + movido.astype(np.float32) * peso3, 0, 255
        ).astype(np.uint8)


def nome_perfil(cfg):
    atual = tuple(cfg[k] for k in ("vertical_total", "vertical_zero", "lado_total", "lado_zero"))
    return next((n for n, v in PERFIS.items() if v == atual), "personalizado")


MODOS = ["warp", "geometric", "overlay", "desligado"]


def abrir_camera(indice, largura, altura):
    """Abre a webcam; se o MJPG falhar, tenta de novo sem ele."""
    for quatrocc in ("MJPG", None):
        backend = cv2.CAP_DSHOW if sys.platform == "win32" else cv2.CAP_ANY
        cam = cv2.VideoCapture(indice, backend)
        if quatrocc:
            cam.set(cv2.CAP_PROP_FOURCC, cv2.VideoWriter_fourcc(*quatrocc))
        cam.set(cv2.CAP_PROP_FRAME_WIDTH, largura)
        cam.set(cv2.CAP_PROP_FRAME_HEIGHT, altura)
        cam.set(cv2.CAP_PROP_FPS, 30)
        if cam.isOpened():
            ok, quadro = cam.read()
            if ok and quadro is not None:
                LOG.info("camera %d aberta (%s)", indice, quatrocc or "sem MJPG")
                return cam
        cam.release()
    raise SystemExit(f"Nao consegui abrir a camera {indice}. Feche outros programas "
                     "que usam a webcam ou tente: iniciar.bat --camera 1")


def abrir_virtual(largura, altura, backend="auto", nome=None):
    """Abre a camera virtual com o backend pedido (v1.1).

    `backend`: "auto" (None para o pyvirtualcam — tenta todos na
    ordem dele), "obs" ou "unitycapture" (a nossa, UnityCapture MIT
    — ver ../camera-virtual/). `nome`: nome amigavel do dispositivo
    ("Contato Visual Virtual Camera" quando a nossa estiver
    instalada; None/vazio = o primeiro disponivel do backend).
    Devolve a Camera ou None (sem travar o programa — a previa
    continua). No Linux, os backends do Windows nao existem e o
    pyvirtualcam levanta RuntimeError: cai no mesmo aviso de sempre.
    """
    try:
        import pyvirtualcam
        from pyvirtualcam import camera as _pvc_camera
        # Mensagem clara quando o backend nao existe nesta plataforma
        # (ex.: 'unitycapture'/'obs' no Linux — so existem no Windows).
        if (backend not in (None, "auto")
                and backend not in _pvc_camera.BACKENDS):
            raise RuntimeError(
                f"backend '{backend}' nao existe nesta plataforma "
                f"(disponiveis: {sorted(_pvc_camera.BACKENDS)})")
        v = pyvirtualcam.Camera(
            width=largura, height=altura, fps=30,
            fmt=pyvirtualcam.PixelFormat.BGR,
            backend=None if backend in (None, "auto") else backend,
            device=nome or None)
        print(f"Camera virtual ligada: {v.device} (backend {v.backend})")
        LOG.info("camera virtual ligada: %s (backend %s)",
                 v.device, v.backend)
        return v
    except Exception as erro:  # sem OBS instalado, por exemplo
        pedido = ("automatico" if backend in (None, "auto") else backend)
        print(f"AVISO: camera virtual indisponivel (backend {pedido}: "
              f"{erro}).\n"
              "Instale o OBS Studio e rode de novo. Por enquanto so a previa.")
        LOG.warning("camera virtual indisponivel (backend %s): %s",
                    pedido, erro)
        return None


def abrir_fonte(fonte, camera, arquivo, largura, altura):
    """Abre a fonte de video do programa (v0.8, A67 — `Mode()`/`SetMode()` dele).

    `fonte` = "webcam" (a camera, como sempre) ou "arquivo" (um video
    pre-gravado com o efeito, como a fonte de video dele). Devolve
    (captura, fonte_efetiva): se o arquivo nao abrir, devolve
    (None, "arquivo") — quem chama decide (o main mantem a fonte
    atual e avisa, sem travar). Nunca levanta SystemExit aqui: a
    troca de fonte nao pode derrubar o programa ao vivo.
    """
    if fonte == "arquivo":
        if not arquivo:
            LOG.warning("modo arquivo sem caminho de video")
            return None, "arquivo"
        cap = cv2.VideoCapture(str(arquivo))
        if cap.isOpened():
            LOG.info("fonte arquivo aberta: %s", arquivo)
            return cap, "arquivo"
        LOG.warning("arquivo de video nao abriu: %s", arquivo)
        return None, "arquivo"
    try:
        return abrir_camera(camera, largura, altura), "webcam"
    except SystemExit as erro:
        LOG.warning("camera %d nao abriu (%s)", camera, erro)
        return None, "webcam"


def ler_fonte(cap, fonte):
    """Le um quadro da fonte (v0.8, A67).

    No modo arquivo, quando o video acaba, volta ao comeco (loop,
    como um video tocando) em vez de encerrar o programa. Devolve
    (ok, quadro): ok False so se a fonte estiver quebrada de verdade.
    """
    ok, quadro = cap.read()
    if ok:
        return True, quadro
    if fonte == "arquivo":
        cap.set(cv2.CAP_PROP_POS_FRAMES, 0)
        ok, quadro = cap.read()
        if ok:
            return True, quadro
    return False, None


def compor_previa(quadro, saida, dividida):
    """Monta a previa que aparece na tela (v0.8, A67 — `splitScreenToggle` dele).

    Sem dividir: o quadro com efeito, espelhado, como sempre. Dividida:
    metade esquerda = o quadro original, metade direita = o quadro com
    efeito, espelhados, com uma linha no meio e os rotulos "real" e
    "efeito" — para ajustar os sliders olhando os dois lados, como o
    dele. So vale para a PREVIA: a camera virtual continua mandando o
    quadro inteiro com efeito (o dele faz o mesmo: a tela dividida e
    para ajustar, nao para transmitir).
    """
    if not dividida:
        return cv2.flip(saida, 1)
    orig = cv2.flip(quadro, 1)
    corr = cv2.flip(saida, 1)
    h, w = corr.shape[:2]
    meio = w // 2
    previa = corr.copy()
    previa[:, :meio] = orig[:, :meio]
    cv2.line(previa, (meio, 0), (meio, h), (255, 255, 255), 2)
    for texto, x in (("real", 8), ("efeito", meio + 8)):
        for cor, esp in (((0, 0, 0), 3), ((255, 255, 255), 1)):
            cv2.putText(previa, texto, (x, 22), cv2.FONT_HERSHEY_SIMPLEX,
                        0.55, cor, esp, cv2.LINE_AA)
    return previa


class GravadorSessao:
    """Grava a saida (COM o efeito) em video + audio, igual ao dele (A61).

    Tecla R liga/desliga (a mesma tecla dele). Video: FFmpeg (rawvideo
    -> H.264 CRF 18, o mesmo comando dele) se existir, senao o
    VideoWriter do OpenCV. Audio: faixa silenciosa 48 kHz estereo —
    igual ao dele: a Rodada A4 (A64) provou que o .wav dele capta
    silencio (zero Microphone no IL inteiro; so cliques curtos de
    UI). Ao parar, junta video + audio num
    mp4 final com nome NOVO (como o dele); os intermediarios sao
    APAGADOS apos o mux (correcao C-A10 da Rodada A4: a A3 dizia que
    ficavam, mas o VideoMergeThreadFunction apaga os dois logo apos
    juntar — so o mp4 final fica).
    Nome: yyyy-MM-dd-HH-mm-ss-XXXXX (5 aleatorios, como o dele).
    Pasta: Videos/ContatoVisual/Gravacoes (no Windows, a do usuario).
    A escrita roda numa thread propria com fila (max 60 quadros): o
    loop de video so enfileira (microssegundos) e nunca trava
    esperando o codificador — escrever direto no pipe travava ate
    46 ms quando o FFmpeg nao acompanhava (medido em 2026-12-05).
    Se a fila encher, o quadro e descartado e contado (nunca trava).
    """

    def __init__(self, pasta=None, tamanho_saida=None):
        if pasta is None:
            pasta = Path.home() / "Videos" / "ContatoVisual" / "Gravacoes"
        self.pasta = Path(pasta)
        # v1.0 (A61) — `tamanho_saida`: (1920, 990) grava no tamanho
        # da tela dele (upscale com letterbox, sem deformar); None =
        # na resolucao de trabalho (padrao — o upscale nao cria
        # detalhe, so um arquivo maior; ver RELATORIO_TESTE10.md).
        self.tamanho_saida = tamanho_saida
        self.largura_saida = None
        self.altura_saida = None
        self.ffmpeg = shutil.which("ffmpeg")
        self.proc = None
        self.escritor = None
        self.quadros = 0
        self.quadros_escritos = 0
        self.quadros_descartados = 0
        self.fps = 30
        self.ms_gravar = []
        self.tmp_video = None
        self.tmp_audio = None
        self.arquivo_final = None
        self.metodo = None  # "ffmpeg" ou "opencv"
        self.fila = None
        self._thread = None
        self._parar_fila = None
        self._erro = None

    @property
    def gravando(self):
        return self.proc is not None or self.escritor is not None

    @staticmethod
    def _aleatorio(n=5):
        return "".join(random.choice(string.ascii_uppercase + string.digits)
                       for _ in range(n))

    def _nome(self):
        return (datetime.now().strftime("%Y-%m-%d-%H-%M-%S") + "-"
                + self._aleatorio())

    def _ajustar_tamanho(self, quadro):
        """Redimensiona o quadro para o tamanho de saida, com letterbox.

        v1.0 (A61): 640x480 (4:3) em 1920x990 vira 1320x990 com barras
        pretas nas laterais — sem deformar a imagem. None = sem mudar.
        """
        if self.tamanho_saida is None:
            return quadro
        larg, alt = self.tamanho_saida
        h, w = quadro.shape[:2]
        if (w, h) == (larg, alt):
            return quadro
        escala = min(larg / w, alt / h)
        novo_w, novo_h = max(1, int(w * escala)), max(1, int(h * escala))
        red = cv2.resize(quadro, (novo_w, novo_h),
                         interpolation=cv2.INTER_LINEAR)
        saida = np.zeros((alt, larg, 3), dtype=np.uint8)
        y0 = (alt - novo_h) // 2
        x0 = (larg - novo_w) // 2
        saida[y0:y0 + novo_h, x0:x0 + novo_w] = red
        return saida

    def iniciar(self, largura, altura, fps=30):
        """Comeca a gravar. Devolve True se gravando, False se falhou."""
        if self.gravando:
            return True
        try:
            self.pasta.mkdir(parents=True, exist_ok=True)
        except Exception as erro:
            LOG.error("nao consegui criar a pasta de gravacao (%s)", erro)
            return False
        base = self._nome()
        self.tmp_video = self.pasta / (base + "-video.mp4")
        self.tmp_audio = self.pasta / (base + "-audio.wav")
        self.fps = int(fps) or 30
        self.quadros = 0
        self.ms_gravar = []
        self.arquivo_final = None
        # v1.0 (A61): o gravador escreve no tamanho de saida (1920x990
        # se pedido), nao no tamanho de trabalho.
        if self.tamanho_saida is not None:
            self.largura_saida, self.altura_saida = self.tamanho_saida
        else:
            self.largura_saida, self.altura_saida = int(largura), int(altura)
        largura, altura = self.largura_saida, self.altura_saida
        if self.ffmpeg:
            cmd = [self.ffmpeg, "-y", "-f", "rawvideo", "-pix_fmt", "bgr24",
                   "-s", f"{int(largura)}x{int(altura)}", "-r", str(self.fps),
                   "-i", "-", "-an", "-preset", "ultrafast",
                   "-pix_fmt", "yuv420p", "-vcodec", "libx264", "-crf", "18",
                   "-tune", "zerolatency", str(self.tmp_video)]
            try:
                self.proc = subprocess.Popen(
                    cmd, stdin=subprocess.PIPE,
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                self.metodo = "ffmpeg"
            except Exception as erro:
                LOG.warning("ffmpeg falhou (%s); usando VideoWriter", erro)
                self.proc = None
        if self.proc is None:
            self.escritor = cv2.VideoWriter(
                str(self.tmp_video),
                cv2.VideoWriter_fourcc(*"mp4v"), self.fps,
                (int(largura), int(altura)))
            if not self.escritor.isOpened():
                LOG.error("VideoWriter nao abriu %s", self.tmp_video)
                self.escritor = None
                return False
            self.metodo = "opencv"
        # Thread de escrita: o loop de video so enfileira.
        self.fila = queue.Queue(maxsize=60)
        self._parar_fila = threading.Event()
        self._erro = None
        self._thread = threading.Thread(target=self._escrever, daemon=True,
                                        name="gravador-sessao")
        self._thread.start()
        LOG.info("gravando (%s) em %s", self.metodo, self.tmp_video)
        return True

    def _escrever(self):
        """Thread: tira quadros da fila e escreve (FFmpeg ou VideoWriter)."""
        while True:
            try:
                item = self.fila.get(timeout=0.1)
            except queue.Empty:
                if self._parar_fila.is_set() and self.fila.empty():
                    return
                continue
            try:
                if self.proc is not None:
                    self.proc.stdin.write(item)
                elif self.escritor is not None:
                    self.escritor.write(item)
                self.quadros_escritos += 1
            except (BrokenPipeError, ValueError, cv2.error, OSError) as erro:
                self._erro = str(erro)
                LOG.error("gravacao falhou no quadro %d (%s)",
                          self.quadros_escritos, erro)
                return
            finally:
                self.fila.task_done()

    def gravar(self, quadro):
        """Enfileira um quadro da saida (COM o efeito). Mede o custo.

        Nunca trava o loop de video: se a fila estiver cheia, o
        quadro e descartado e contado.
        """
        if not self.gravando or self.fila is None:
            return
        t0 = time.monotonic()
        # v1.0 (A61): o resize para 1920x990 (se pedido) entra no
        # custo medido de gravar — o loop nunca trava por ele (a fila
        # continua com max 60 e descarta se encher).
        quadro = self._ajustar_tamanho(quadro)
        dados = quadro.tobytes() if self.proc is not None else quadro.copy()
        try:
            self.fila.put_nowait(dados)
            self.quadros += 1
        except queue.Full:
            self.quadros_descartados += 1
        self.ms_gravar.append((time.monotonic() - t0) * 1000)

    def _fechar_entrada(self):
        if self.proc is not None:
            try:
                self.proc.stdin.close()
                self.proc.wait(timeout=10)
            except Exception:  # noqa: BLE001 - encerrar mesmo com erro
                try:
                    self.proc.kill()
                except Exception:  # noqa: BLE001
                    pass
            self.proc = None
        if self.escritor is not None:
            try:
                self.escritor.release()
            except Exception:  # noqa: BLE001
                pass
            self.escritor = None

    def parar(self):
        """Para e junta video + audio num mp4 final. Devolve o caminho."""
        if not self.gravando and self.tmp_video is None:
            return None
        # Espera a thread esvaziar a fila antes de fechar a entrada.
        if self._parar_fila is not None:
            self._parar_fila.set()
        if self._thread is not None:
            self._thread.join(timeout=15)
            self._thread = None
        if self._erro:
            LOG.warning("gravacao teve erro de escrita: %s", self._erro)
        self._fechar_entrada()
        final = self.tmp_video
        if self.ffmpeg and self.tmp_video is not None and self.tmp_video.exists():
            duracao = max(self.quadros_escritos / max(self.fps, 1), 0.1)
            try:
                subprocess.run(
                    [self.ffmpeg, "-y", "-f", "lavfi", "-i",
                     "anullsrc=r=48000:cl=stereo", "-t", f"{duracao:.3f}",
                     "-c:a", "pcm_f32le", str(self.tmp_audio)],
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                    check=True, timeout=60)
                final = self.pasta / (self._nome() + ".mp4")
                subprocess.run(
                    [self.ffmpeg, "-y", "-i", str(self.tmp_video),
                     "-i", str(self.tmp_audio), "-c:v", "copy", "-c:a", "aac",
                     "-shortest", str(final)],
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                    check=True, timeout=120)
                # C-A10 (Rodada A4): os intermediarios SAO apagados
                # apos o mux; so o mp4 final fica na pasta.
                try:
                    self.tmp_video.unlink(missing_ok=True)
                    self.tmp_audio.unlink(missing_ok=True)
                except OSError:
                    pass
            except Exception as erro:
                LOG.warning("mux final falhou (%s); fica o video sem audio",
                            erro)
                final = self.tmp_video
        elif self.tmp_video is not None and self.tmp_video.exists():
            # Sem FFmpeg (VideoWriter): o final tambem ganha nome novo
            # no padrao data-hora + 5 aleatorios (como o dele).
            final = self.pasta / (self._nome() + ".mp4")
            try:
                self.tmp_video.rename(final)
            except Exception as erro:
                LOG.warning("nao renomeei o video final (%s)", erro)
                final = self.tmp_video
        self.arquivo_final = final
        LOG.info("gravacao parada: %s (%d escritos, %d descartados)",
                 final, self.quadros_escritos, self.quadros_descartados)
        return final

    def ms_media(self):
        return (float(sum(self.ms_gravar)) / len(self.ms_gravar)
                if self.ms_gravar else 0.0)

    def ms_p90(self):
        if not self.ms_gravar:
            return 0.0
        ordenado = sorted(self.ms_gravar)
        return float(ordenado[min(len(ordenado) - 1,
                                  int(0.9 * len(ordenado)))])


def aplicar_ui(janela, cfg, corretor, ms_medio):
    """Aplica o que a janela de controle pediu (uma vez por quadro).

    Devolve (ligado, mostrar_previa, sair, fonte, arquivo_video, camera).
    So le um dicionario com trava: custo de microssegundos, nao pesa
    no tempo por quadro. Salva o config no maximo 1x por segundo
    (slider arrastado).
    """
    desejo = janela.ler()
    mudou = False
    if desejo["modo"] in MODOS and desejo["modo"] != corretor.modo:
        corretor.modo = desejo["modo"]
        cfg["modo"] = desejo["modo"]
        mudou = True
    for chave in ("forca", "brilho_iris", "brilho_pupila", "brilho_esclera",
                  "brilho_auto", "temporizar_contato", "temporizar_aleatorio",
                  "tempo_contato", "tempo_pausa", "proteger_reflexo",
                  "oclusao", "resolucao",
                  # v0.8 (A67): cor da iris, tela dividida, mensagem de
                  # centro, expandir ao olhar para baixo, fonte de video
                  # e indice da camera (botoes na janela, como os dele).
                  "cor_iris", "tela_dividida", "mensagem_centro",
                  "expandir_baixo", "fonte", "arquivo_video", "camera",
                  # v0.9 (A75): contorno do rosto (interruptor na janela).
                  "contorno_rosto",
                  # v1.1: backend e nome da camera virtual (a janela
                  # troca e o main reabre a camera virtual).
                  "camera_virtual_backend", "camera_virtual_nome"):
        if cfg.get(chave) != desejo[chave]:
            cfg[chave] = desejo[chave]
            mudou = True
    perfil = desejo.get("perfil")
    if perfil and perfil in PERFIS and perfil != nome_perfil(cfg):
        (cfg["vertical_total"], cfg["vertical_zero"],
         cfg["lado_total"], cfg["lado_zero"]) = PERFIS[perfil]
        (cfg["cabeca_cima_total"], cfg["cabeca_cima_zero"],
         cfg["cabeca_lado_total"], cfg["cabeca_lado_zero"]) = \
            PERFIS_CABECA[perfil]
        mudou = True
    if janela.consumir("calibrar"):
        corretor.comecar_calibracao()
    if janela.consumir("apagar"):
        cfg["calibrado"] = None
        cfg.pop("centro_iris_cal", None)
        corretor.centro_iris_cal = None
        mudou = True
    if mudou:
        agora = time.monotonic()
        if agora - aplicar_ui.ultimo_save >= 1.0:
            salvar_config(cfg)
            aplicar_ui.ultimo_save = agora
        else:
            aplicar_ui.pendente = True
    elif getattr(aplicar_ui, "pendente", False):
        agora = time.monotonic()
        if agora - aplicar_ui.ultimo_save >= 1.0:
            salvar_config(cfg)
            aplicar_ui.ultimo_save = agora
            aplicar_ui.pendente = False
    janela.escrever_status(
        ms_medio, corretor.estado,
        getattr(corretor, "estado_contato", ""),
        getattr(corretor, "trocas_contato", 0),
        bool(cfg.get("calibrado")), corretor.modo,
        # v0.9 (A73) — a janela mostra o visor da contagem e
        # desabilita o botao de estado enquanto ela conta.
        contagem=getattr(corretor, "contagem_restante", None),
        contagem_cortou=getattr(corretor, "contagem_cortou", False))
    # v0.8 (A67) — a fonte e a camera voltam para o main decidir (a
    # troca reabre a captura; se falhar, o main mantem a atual).
    return (desejo["ligado"], desejo["mostrar_previa"], janela.consumir("sair"),
            str(desejo.get("fonte", "webcam")),
            str(desejo.get("arquivo_video", "")),
            int(desejo.get("camera", 0) or 0))


aplicar_ui.ultimo_save = 0.0
aplicar_ui.pendente = False


def main():
    configurar_log()
    ap = argparse.ArgumentParser(description=f"Contato Visual {VERSAO}")
    ap.add_argument("--camera", type=int, default=0)
    ap.add_argument("--video", default=None,
                    help="v0.8 (A67): modo arquivo de video — abre um video "
                    "pre-gravado e aplica o efeito nele ao vivo (volta ao "
                    "comeco quando acaba), em vez da webcam")
    ap.add_argument("--largura", type=int, default=640,
                    help="padrao 640 (mais leve no Xeon); use 1280 se sobrar folga")
    ap.add_argument("--altura", type=int, default=480)
    ap.add_argument("--resolucao", choices=["baixa", "media", "alta"],
                    default=None,
                    help="v0.6 (A46): filtro de resolucao da webcam — "
                    "baixa 2 MP (1920x1080), media 3 MP (2048x1536), "
                    "alta 3,7 MP (2560x1440). Sem ele, usa --largura/--altura.")
    ap.add_argument("--threads", type=int, default=1)
    ap.add_argument("--pular", type=int, default=1,
                    help="quadros sem rodar o detector de rosto (0 = todo quadro)")
    ap.add_argument("--sem-virtual", action="store_true", help="so a previa")
    ap.add_argument("--backend-camera", choices=["auto", "obs", "unitycapture"],
                    default=None,
                    help="v1.1: backend da camera virtual — auto (padrao), "
                    "obs ou unitycapture (a nossa, UnityCapture MIT). "
                    "Vale sobre o config.")
    ap.add_argument("--duas-janelas", action="store_true",
                    help="v1.1: modo antigo — previa OpenCV + painel "
                    "separado. O padrao e a janela unica (video dentro "
                    "da janela de controle, como a dele).")
    ap.add_argument("--previa-largura", type=int, default=None,
                    help="v1.2: largura da previa na janela unica "
                    "(padrao 640). Contingencia do p90: 480 alivia a "
                    "thread Tk se o E7 estourar no PC do Tony.")
    ap.add_argument("--previa-intervalo-ms", type=int, default=None,
                    help="v1.2: intervalo da previa na tela, em ms "
                    "(padrao 33 = ~30 fps; 66 = ~15 fps). Contingencia "
                    "do p90: 66 alivia a thread Tk se o E7 estourar.")
    args = ap.parse_args()

    cfg = carregar_config()
    # v1.1 — o backend da linha de comando vale sobre o config.
    if args.backend_camera:
        cfg["camera_virtual_backend"] = args.backend_camera
    # v1.2 — as contingencias da previa valem sobre o config.
    if args.previa_largura:
        cfg["previa_largura"] = int(args.previa_largura)
    if args.previa_intervalo_ms:
        cfg["previa_intervalo_ms"] = int(args.previa_intervalo_ms)
    # v0.8 (A67) — a fonte vem da linha de comando (--video) ou do config
    # (janela: secao Fonte). A camera da linha de comando vale sobre o
    # config; a janela pode trocar as duas depois, sem reiniciar.
    if args.video:
        cfg["fonte"] = "arquivo"
        cfg["arquivo_video"] = args.video
    if args.camera:
        cfg["camera"] = args.camera
    # v0.6 (A46) — resolucao pelo filtro (config ou --resolucao).
    escolha = args.resolucao or cfg.get("resolucao", "")
    if escolha in RESOLUCOES:
        args.largura, args.altura = RESOLUCOES[escolha]
        cfg["resolucao"] = escolha
    LOG.info("Contato Visual %s | camera=%d %dx%d threads=%d pular=%d fonte=%s",
             VERSAO, args.camera, args.largura, args.altura, args.threads,
             args.pular, cfg.get("fonte", "webcam"))
    try:
        # v0.9 (A72) — tela de splash: nome/logo por 2,5 s (como a dele,
        # GO 372), enquanto o detector carrega. Sem portao depois — o
        # nosso nao tem pagamento. A janela nasce aqui, antes do
        # detector, para a splash aparecer de verdade.
        janela = f"Contato Visual {VERSAO}"
        # v1.1 (janela unica) — o padrao e UMA janela so (video dentro
        # da janela de controle, como a dele); --duas-janelas volta
        # ao modo antigo (previa OpenCV + painel separado).
        duas_janelas = bool(args.duas_janelas)
        janela_controle = None
        janela_falhou = False
        t_splash = time.monotonic()
        if duas_janelas:
            cv2.namedWindow(janela, cv2.WINDOW_AUTOSIZE)
            cv2.imshow(janela, desenhar_splash(args.largura, args.altura))
            cv2.waitKey(1)  # pinta a tela (1 chamada so, para nao gastar o contador do teste da janela)
        else:
            try:
                from janela_controle import JanelaControle
                janela_controle = JanelaControle(cfg, list(PERFIS), MODOS,
                                                 titulo=janela)
                janela_controle.start()
                janela_controle.mostrar_previa_bgr(
                    desenhar_splash(args.largura, args.altura))
            except Exception as erro:
                LOG.warning("janela de controle nao abriu (%s); seguindo so com teclado",
                            erro)
                print("Aviso: a janela de controle nao abriu; use as teclas.")
                janela_controle = None
                janela_falhou = True
                duas_janelas = True  # cai para a previa OpenCV
        # v0.9 (candidato) — detectar num quadro reduzido, se o config
        # pedir (ver Rosto.escala_deteccao e RELATORIO_TESTE09.md).
        rosto = Rosto(escala_deteccao=(
            float(cfg.get("detectar_escala", 0.5))
            if cfg.get("detectar_reduzido", False) else None),
            confianca_minima=(
                float(cfg["deteccao_confianca"])
                if cfg.get("deteccao_confianca") is not None else None))
        corretor = Corretor(cfg, args.threads)
        if "centro_iris_cal" in cfg:
            corretor.centro_iris_cal = cfg["centro_iris_cal"]
        pular = int(cfg.get("pular", args.pular) if args.pular == 0 else args.pular)
        fonte_atual = str(cfg.get("fonte", "webcam"))
        arquivo_atual = str(cfg.get("arquivo_video", ""))
        camera_atual = int(cfg.get("camera", args.camera) or 0)
        cam, fonte_atual = abrir_fonte(fonte_atual, camera_atual,
                                       arquivo_atual, args.largura, args.altura)
        if cam is None:
            # v0.8 (A67) — a fonte pedida nao abriu (arquivo sumiu, camera
            # ocupada): volta para a webcam em vez de encerrar.
            if fonte_atual != "webcam":
                print("Aviso: a fonte pedida nao abriu; voltando para a webcam.")
                cam, fonte_atual = abrir_fonte("webcam", camera_atual, "",
                                               args.largura, args.altura)
            if cam is None:
                raise SystemExit("Nao consegui abrir nenhuma fonte de video.")
        ok, quadro = ler_fonte(cam, fonte_atual)
        if not ok:
            raise SystemExit("A fonte abriu mas nao entregou imagem.")
        # v0.8 (A67) — o arquivo de video pode ter outro tamanho; o
        # resto do programa espera o tamanho configurado (a webcam ja
        # entrega no tamanho pedido).
        if (fonte_atual == "arquivo"
                and (quadro.shape[1], quadro.shape[0])
                != (args.largura, args.altura)):
            quadro = cv2.resize(quadro, (args.largura, args.altura))
        h, w = quadro.shape[:2]
        # v1.1 — backend e nome da camera virtual vem do config (a
        # janela pode trocar depois; o loop reabre se mudar).
        backend_atual = str(cfg.get("camera_virtual_backend", "auto"))
        nome_atual = cfg.get("camera_virtual_nome")
        virtual = (None if args.sem_virtual else
                   abrir_virtual(w, h, backend_atual, nome_atual))

        previa_visivel = True
        # v1.1 — na janela unica ela ja nasceu antes do detector (com
        # a splash); aqui so nasce no modo --duas-janelas (o painel
        # separado de antes). Se a janela unica falhou, nao tenta de
        # novo: o programa segue so com a previa OpenCV.
        if janela_controle is None and not janela_falhou:
            try:
                from janela_controle import JanelaControle
                janela_controle = JanelaControle(cfg, list(PERFIS), MODOS,
                                                 titulo=janela)
                janela_controle.start()
            except Exception as erro:
                LOG.warning("janela de controle nao abriu (%s); seguindo so com teclado",
                            erro)
                print("Aviso: a janela de controle nao abriu; use as teclas.")
        print("Teclas (clique na janela antes): C calibrar | G liga/desliga | "
              "V modo warp/geometric/overlay/desligado | H reflexo | O oclusao | "
              "A/B brilho auto | T temporizar contato | "
              "+/- forca | L alcance | M meu modelo | R gravar/parar | "
              "K apagar calibracao | I cor da iris | X/D tela dividida | "
              "S configuracoes (janela) | E estado do contato (Semi/Full/No) | "
              "N contorno do rosto | Q sair (Esc tambem sai)")
        # v0.7 (A61) — gravacao da sessao (tecla R, como o dele).
        # v1.0 (A61) — gravacao_1920: gravar em 1920x990 como ele.
        gravador = GravadorSessao(
            tamanho_saida=(1920, 990) if cfg.get("gravacao_1920") else None)

        def alternar_gravacao():
            if gravador.gravando:
                final = gravador.parar()
                print(f"Gravacao parada: {final}")
            elif gravador.iniciar(w, h, 30):
                print(f"Gravando em {gravador.tmp_video} (tecla R para parar)")
            else:
                print("Nao consegui comecar a gravacao (ver contato-visual.log).")

        # v0.9 (A72) — completa os 2,5 s da splash (o detector ja
        # carregou no meio; a tela fica parada no logo). Sem waitKey
        # aqui (so sleep): o teste da janela conta as chamadas de
        # waitKey para encerrar o programa.
        while time.monotonic() - t_splash < SPLASH_SEGUNDOS:
            time.sleep(0.05)
        ligado, ms_medio, falhas = True, 0.0, 0
        corte_aplicado = False  # v0.9 (A73): o corte da contagem, uma vez so
        aviso_fonte = ""  # v0.8 (A67): ultimo erro ao trocar de fonte/camera
        pontos, quadro_n, desde_auto = None, 0, 0
        ms_rosto_medio, ms_corr_medio = 0.0, 0.0
        try:
            while True:
                ok, quadro = ler_fonte(cam, fonte_atual)
                if not ok:
                    falhas += 1
                    if falhas > 100:
                        print("A fonte parou de entregar imagem.")
                        LOG.error("fonte parou de entregar imagem apos 100 tentativas")
                        break
                    time.sleep(0.01)
                    continue
                falhas = 0
                # v0.8 (A67) — o arquivo de video pode ter outro tamanho.
                if (fonte_atual == "arquivo"
                        and (quadro.shape[1], quadro.shape[0])
                        != (args.largura, args.altura)):
                    quadro = cv2.resize(quadro, (args.largura, args.altura))
                quadro_n += 1
                inicio = time.monotonic()
                mostrar_previa = True
                if janela_controle is not None:
                    (ligado, mostrar_previa, sair, fonte_desejada,
                     arquivo_desejado, camera_desejada) = aplicar_ui(
                        janela_controle, cfg, corretor, ms_medio)
                    if sair:
                        break
                    if janela_controle.consumir("gravar"):
                        alternar_gravacao()
                    # v0.8 (A67) — trocar a fonte ou a camera sem
                    # reiniciar (botoes na janela, como os dele): so
                    # reabre se a nova abrir; se falhar, fica na atual
                    # e avisa (sem travar o programa ao vivo).
                    if (fonte_desejada != fonte_atual
                            or arquivo_desejado != arquivo_atual
                            or camera_desejada != camera_atual):
                        nova, fonte_nova = abrir_fonte(
                            fonte_desejada, camera_desejada,
                            arquivo_desejado, args.largura, args.altura)
                        if nova is not None:
                            cam.release()
                            cam, fonte_atual = nova, fonte_nova
                            arquivo_atual = arquivo_desejado
                            camera_atual = camera_desejada
                            pontos = None
                            aviso_fonte = ""
                            LOG.info("fonte trocada: %s (camera %d)",
                                     fonte_atual, camera_atual)
                        else:
                            aviso_fonte = (
                                "nao consegui trocar a fonte "
                                f"({fonte_desejada}); mantive a atual")
                            LOG.warning(aviso_fonte)
                    # v1.1 — trocar o backend ou o nome da camera
                    # virtual (janela ou --backend-camera): reabre a
                    # camera virtual; se a nova nao abrir, fica sem
                    # camera virtual (so a previa) e avisa, sem travar.
                    backend_desejado = str(cfg.get(
                        "camera_virtual_backend", "auto"))
                    nome_desejado = cfg.get("camera_virtual_nome")
                    if (backend_desejado != backend_atual
                            or (nome_desejado or None) != (nome_atual or None)):
                        if virtual is not None:
                            try:
                                virtual.close()
                            except Exception:  # noqa: BLE001
                                pass
                            virtual = None
                        if not args.sem_virtual:
                            virtual = abrir_virtual(
                                w, h, backend_desejado, nome_desejado)
                        backend_atual = backend_desejado
                        nome_atual = nome_desejado
                        if virtual is None:
                            aviso_fonte = ("camera virtual nao abriu com "
                                           f"o backend {backend_desejado}; "
                                           "so a previa")
                # v0.8 — pular = 0 significa "detectar em todo quadro"
                # (o comentario do PADRAO sempre disse isso, mas o modulo
                # `quadro_n % (pular + 1) == 1` com pular = 0 e
                # `quadro_n % 1 == 1`, que nunca acontece: na v0.7 o
                # detector parava depois do aquecimento e os landmarks
                # congelavam — o programa corrigia com a posicao antiga
                # do rosto. Medido no perfil: v0.7 chamou achar() 30x
                # em 200 quadros, todas no aquecimento; v0.8 (piso 1)
                # chama a cada 2 quadros, landmarks sempre frescos.)
                if (pular == 0 or quadro_n % (pular + 1) == 1
                        or pontos is None):
                    pontos = rosto.achar(quadro, inicio)
                ms_rosto = (time.monotonic() - inicio) * 1000
                t_corr = time.monotonic()
                if ligado or corretor.amostras is not None:
                    saida = corretor.corrigir(quadro, pontos, inicio)
                else:
                    saida, corretor.estado = quadro, "DESLIGADO"
                    corretor.forca_atual = [0.0, 0.0]
                ms_corr = (time.monotonic() - t_corr) * 1000
                # v0.9 (A73) — no zero da contagem, o contato forcado
                # desliga (NoEyeContact dele: CameraEyeContact(1)).
                # So uma vez; depois o usuario pode ligar de novo
                # pelo botao (o corte nao se repete). A janela tambem
                # e avisada, para o checkbox acompanhar.
                if corretor.contagem_cortou and not corte_aplicado:
                    corte_aplicado = True
                    ligado = False
                    if janela_controle is not None:
                        janela_controle.desligar_contato()
                    print("Contagem 5:00 zerou: contato desligado (como o dele).")
                    LOG.info("contagem 5:00 zerou: contato desligado")
                # v0.7 (A61) — grava a SAIDA (com o efeito). O custo entra
                # no ms total do quadro (medido em GravadorSessao).
                if gravador.gravando:
                    gravador.gravar(saida)
                ms = (time.monotonic() - inicio) * 1000
                ms_medio = ms if not ms_medio else ms_medio * 0.9 + ms * 0.1
                ms_rosto_medio = ms_rosto if not ms_rosto_medio else \
                    ms_rosto_medio * 0.9 + ms_rosto * 0.1
                ms_corr_medio = ms_corr if not ms_corr_medio else \
                    ms_corr_medio * 0.9 + ms_corr * 0.1

                # Ajuste automatico do pulo (so se a configuracao permitir).
                # v0.8 (observacao da R-C3) — o piso do pular subiu de 0
                # para 1: com pular = 0 o detector rodava em todo quadro
                # e o p90 fim a fim com a janela aberta passava de 33 ms
                # (34,36 ms medidos; sem janela ja era 32,27 ms). Com o
                # piso em 1, o detector roda no maximo em metade dos
                # quadros — o p90 volta para dentro da meta (medido de
                # novo no teste da janela, ver RELATORIO_TESTE08.md).
                if cfg.get("auto_pular", True) and quadro_n - desde_auto >= 60:
                    desde_auto = quadro_n
                    if ms_medio > 28 and pular < 2:
                        pular += 1
                        LOG.info("lento (%.0f ms): pular=%d", ms_medio, pular)
                        print(f"Lento ({ms_medio:.0f} ms): pulando {pular} quadro(s).")
                    elif ms_medio < 15 and pular > 1:
                        pular -= 1
                        LOG.info("rapido (%.0f ms): pular=%d", ms_medio, pular)
                    # Novidade 0.3.1: se continua lento mesmo pulando 2
                    # quadros, troca sozinho para o Geometric (mais leve).
                    # Teste em video: warp 50-62 ms/quadro e Geometric
                    # 35-47 ms no mesmo video, com correcao p90 de 65 ms
                    # (warp) contra 15 ms (geometric). So uma vez por
                    # sessao e sem salvar na config: na proxima vez o
                    # programa volta a abrir no warp. Tecla V volta manual.
                    if (ms_medio > 40 and pular >= 2 and corretor.modo == "warp"
                            and not corretor.auto_geometrico):
                        corretor.modo = "geometric"
                        corretor.auto_geometrico = True
                        LOG.info("lento (%.0f ms): modo automatico geometric", ms_medio)
                        print(f"Lento ({ms_medio:.0f} ms): troquei para o modo "
                              "Geometric (mais leve). Aperte V para voltar ao warp.")

                if virtual:
                    try:
                        virtual.send(saida)      # vai sem espelhar para a reuniao
                    except Exception as erro:
                        LOG.warning("camera virtual falhou (%s); seguindo so com a previa",
                                    erro)
                        print("Aviso: a camera virtual falhou; seguindo so com a previa.")
                        virtual = None

                # v0.8 (A67) — a previa e montada por compor_previa: sem
                # dividir, o quadro com efeito espelhado (como sempre);
                # dividida, metade real / metade com efeito. A camera
                # virtual continua mandando o quadro inteiro com efeito.
                previa = compor_previa(quadro, saida,
                                       bool(cfg.get("tela_dividida", False)))
                # v1.2 (R-C9) — largura da previa configuravel:
                # contingencia do p90 da janela unica (640 = v1.1).
                largura_previa = int(cfg.get("previa_largura", 640) or 640)
                if previa.shape[1] > largura_previa:
                    previa = cv2.resize(
                        previa, (largura_previa,
                                 int(h * largura_previa / w)))
                if corretor.redesenho is None:
                    modelo = "modelo base"
                else:
                    modelo = "MEU modelo" if corretor.usar_redesenho else "modelo base (M)"
                linhas = [corretor.estado,
                          f"{ms_medio:.0f} ms (rosto {ms_rosto_medio:.0f} + "
                          f"corrige {ms_corr_medio:.0f})  forca {cfg['forca'] * 100:.0f}%  "
                          f"alcance {nome_perfil(cfg)}",
                          f"{modelo}  modo {corretor.modo}  "
                          f"{'calibrado' if cfg['calibrado'] else 'SEM calibrar (C)'}"]
                if corretor.modo == "overlay":
                    linhas.append(
                        f"contato: {corretor.estado_contato} "
                        f"({corretor.trocas_contato} trocas)  brilho "
                        f"I{cfg.get('brilho_iris', 1.0):.1f} "
                        f"P{cfg.get('brilho_pupila', 1.0):.1f} "
                        f"E{cfg.get('brilho_esclera', 1.0):.1f} "
                        f"{'auto' if cfg.get('brilho_auto', True) else 'manual'}")
                if gravador.gravando:
                    linhas.append(f"GRAVANDO {gravador.tmp_video.name} "
                                   f"({gravador.quadros} quadros, R para parar)")
                # v0.9 (A73) — visor da contagem na previa (MM:SS, como
                # o countdownText dele).
                if corretor.contagem_cortou:
                    linhas.append("contagem 00:00 — contato desligado")
                else:
                    linhas.append(f"contagem {corretor.contagem_texto()}")
                if aviso_fonte:
                    linhas.append(aviso_fonte)
                for n, texto in enumerate(linhas):
                    for cor, esp in (((0, 0, 0), 3), ((255, 255, 255), 1)):
                        cv2.putText(previa, texto, (8, 22 + 22 * n),
                                    cv2.FONT_HERSHEY_SIMPLEX, 0.55, cor, esp, cv2.LINE_AA)
                if mostrar_previa or (janela_controle is not None
                                      and not duas_janelas):
                    if janela_controle is not None and not duas_janelas:
                        # v1.1 (janela unica) — a previa vai para o
                        # Label do video da janela (o checkbox
                        # "Mostrar prévia" esconde/mostra la dentro).
                        janela_controle.mostrar_previa_bgr(previa)
                    else:
                        if not previa_visivel:
                            cv2.namedWindow(janela, cv2.WINDOW_AUTOSIZE)
                            previa_visivel = True
                        cv2.imshow(janela, previa)
                elif previa_visivel:
                    cv2.destroyWindow(janela)
                    previa_visivel = False

                # v1.1 (janela unica) — as teclas chegam pela janela
                # (ler_tecla, 0xFF = nenhuma); sem ela, o waitKey de
                # antes. O resto do tratamento e o mesmo.
                if janela_controle is not None and not duas_janelas:
                    tecla = janela_controle.ler_tecla()
                else:
                    tecla = cv2.waitKey(1) & 0xFF
                if tecla in (ord("q"), 27):
                    break
                if tecla == ord("g"):
                    ligado = not ligado
                elif tecla == ord("c"):
                    corretor.comecar_calibracao()
                elif tecla == ord("r"):
                    alternar_gravacao()
                elif tecla == ord("k"):
                    # v1.0 (A44/A52) — apagar calibracao era o X; o X
                    # agora e a tela dividida, como o dele. Foi para o K.
                    cfg["calibrado"] = None
                    cfg.pop("centro_iris_cal", None)
                    corretor.centro_iris_cal = None
                    salvar_config(cfg)
                elif tecla in (ord("+"), ord("=")):
                    cfg["forca"] = min(1.0, round(cfg["forca"] + 0.05, 2))
                    salvar_config(cfg)
                elif tecla == ord("-"):
                    cfg["forca"] = max(0.0, round(cfg["forca"] - 0.05, 2))
                    salvar_config(cfg)
                elif tecla == ord("l"):
                    nomes = list(PERFIS)
                    atual = nome_perfil(cfg)
                    prox = nomes[(nomes.index(atual) + 1) % len(nomes)] if atual in nomes else nomes[0]
                    (cfg["vertical_total"], cfg["vertical_zero"],
                     cfg["lado_total"], cfg["lado_zero"]) = PERFIS[prox]
                    (cfg["cabeca_cima_total"], cfg["cabeca_cima_zero"],
                     cfg["cabeca_lado_total"], cfg["cabeca_lado_zero"]) = \
                        PERFIS_CABECA[prox]
                    salvar_config(cfg)
                elif tecla == ord("m"):
                    corretor.usar_redesenho = not corretor.usar_redesenho
                elif tecla == ord("v"):
                    prox = MODOS[(MODOS.index(corretor.modo) + 1) % len(MODOS)]
                    corretor.modo = prox
                    cfg["modo"] = prox
                    salvar_config(cfg)
                    LOG.info("modo trocado para %s", prox)
                elif tecla == ord("h"):
                    cfg["proteger_reflexo"] = not cfg.get("proteger_reflexo", True)
                    salvar_config(cfg)
                    print("Protecao do reflexo:",
                          "ligada" if cfg["proteger_reflexo"] else "desligada")
                elif tecla == ord("o"):
                    cfg["oclusao"] = not cfg.get("oclusao", True)
                    salvar_config(cfg)
                    print("Guarda de oclusao:",
                          "ligada" if cfg["oclusao"] else "desligada")
                elif tecla in (ord("b"), ord("a")):
                    # v1.0 (A44/A52) — o dele usa `a` para o ajuste de
                    # brilho; o `b` continua valendo (atalho antigo).
                    cfg["brilho_auto"] = not cfg.get("brilho_auto", True)
                    salvar_config(cfg)
                    print("Brilho automatico:",
                          "ligado" if cfg["brilho_auto"] else "desligado")
                elif tecla == ord("t"):
                    cfg["temporizar_contato"] = not cfg.get("temporizar_contato", True)
                    salvar_config(cfg)
                    print("Temporizar contato:",
                          "ligado" if cfg["temporizar_contato"] else "desligado")
                elif tecla == ord("i"):
                    # v0.8 (A67) — troca a cor da iris (lentes 1-4):
                    # real -> marrom -> verde -> azul -> cinza -> real.
                    atual = str(cfg.get("cor_iris", "real"))
                    prox = CORES_IRIS_ORDEM[
                        (CORES_IRIS_ORDEM.index(atual) + 1) % len(CORES_IRIS_ORDEM)
                        ] if atual in CORES_IRIS_ORDEM else "real"
                    cfg["cor_iris"] = prox
                    salvar_config(cfg)
                    print(f"Cor da iris: {prox} (lente {LENTES[prox]})")
                elif tecla in (ord("d"), ord("x")):
                    # v1.0 (A44/A52) — o dele usa `x` para a tela
                    # dividida (se a tela 5 estiver ativa); o `d`
                    # continua valendo (atalho antigo).
                    cfg["tela_dividida"] = not cfg.get("tela_dividida", False)
                    salvar_config(cfg)
                    print("Tela dividida:",
                          "ligada" if cfg["tela_dividida"] else "desligada")
                elif tecla == ord("s"):
                    # v1.0 (A44/A52) — o dele usa `s` para o painel de
                    # configuracoes; aqui a janela de controle JA e o
                    # painel — o `s` so a traz para frente.
                    if janela_controle is not None:
                        janela_controle.mostrar()
                elif tecla == ord("e"):
                    # v0.9 (A72/A40) — botao unico de estado do contato
                    # (Semi -> Full -> No). Com a janela aberta, quem
                    # manda e o botao da janela (como a tecla G); sem
                    # janela, aplica aqui mesmo.
                    if janela_controle is not None:
                        janela_controle.ciclar_estado()
                    else:
                        (ligado, cfg["temporizar_contato"]) = \
                            proximo_estado_contato(
                                ligado, cfg.get("temporizar_contato", True))
                        salvar_config(cfg)
                        print("Estado do contato:",
                              estado_contato_nome(
                                  ligado, cfg["temporizar_contato"]))
                elif tecla == ord("n"):
                    # v0.9 (A75) — liga/desliga o contorno do rosto.
                    cfg["contorno_rosto"] = not cfg.get("contorno_rosto", True)
                    salvar_config(cfg)
                    print("Contorno do rosto:",
                          "ligado" if cfg["contorno_rosto"] else "desligado")
                # v1.1 — no modo --duas-janelas, fechar a janela OpenCV
                # encerra (como antes); na janela unica, fechar a
                # janela ja pede "sair" pelo aplicar_ui — nao ha janela
                # OpenCV para consultar aqui.
                if (duas_janelas and previa_visivel
                        and cv2.getWindowProperty(janela, cv2.WND_PROP_VISIBLE) < 1):
                    break
        finally:
            if gravador.gravando:
                gravador.parar()
            cam.release()
            if virtual:
                virtual.close()
            cv2.destroyAllWindows()
    except SystemExit as erro:
        print(f"\nERRO: {erro}")
        LOG.error("encerrado: %s", erro)
        raise
    except Exception:
        LOG.error("erro inesperado:\n%s", traceback.format_exc())
        print("\nERRO inesperado (detalhes em contato-visual.log). "
              "Copie o log e envie para analise.")
        raise SystemExit(1)


if __name__ == "__main__":
    main()
