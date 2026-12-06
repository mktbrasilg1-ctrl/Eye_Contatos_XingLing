# Checklist — o que falta no nosso para ter o mesmo resultado que o deles

**Regra (Silvio, 2026-12-05 ~02:29):** à medida que a pesquisa
coleta respostas, requisitos e informações deles, esta lista é
atualizada — e o nosso é implementado em paralelo, com os mesmos
parâmetros. Sempre vai existir esta listagem do que está faltando
no nosso para chegar ao mesmo resultado que o deles.

Legenda: `[x]` feito · `[~]` em andamento · `[ ]` falta · `[?]` sem
resposta ainda (DESCONHECIDO no mapa deles).

## Parâmetros deles já coletados (usar no nosso)

- [x] Landmarks: 68 fixos (R35)
- [x] Pose: quaternion + translação 3D (R33 §OLHOS)
- [x] QualityLevel padrão: 21 STREAMING_MEDIUM (R37)
- [x] fps: presets 30/60 (R37)
- [x] GazeWarp: 15 parâmetros, slot 6 Run por quadro (R33)
- [x] Olhar: 20° total / 30° zero — perfil NIM (R33 §5 E2)
- [x] Olho mínimo: EyeSizeSensitivity 2–6 (R33 §5 E5)
- [x] UseCudaGraph: desligado no setup do GazeWarp (R33)
- [x] ModelDir: vem do sistema OTA, 6 registros (R39 item 208)
- [x] Lookaway: existe (EnableLookAway) mas nunca é enviado (R36)
- [?] Número interno de oclusão dele (DESCONHECIDO — dentro do modelo)
- [?] Fórmula por pixel do blend (DESCONHECIDO — precisa SASS)
- [?] Normalização exata da pose (DESCONHECIDO — dentro do modelo)

## O que falta no nosso (v0.3.1 → v0.4)

- [x] E1 — Warp mais rápido. Antes: warp p90 72–76 ms, total
  50–85 ms. Depois: warp p90 10–18 ms, total 15–20 ms (quadros
  seguidos, v02/v04/v05). Threads 1, reuso do mapa (giro 2°),
  detector pula 1 quadro. E1a (recorte menor) INVIÁVEL — o
  warp.onnx tem entrada fixa 64×96.
- [x] E2 — Perfil "nvidia-20-30": olhar 20°/30°, cabeça pitch
  15°/25°, yaw 25°/30°. Antes: corrigindo v04 85,7%, v05 51,5%.
  Depois: v04 92,9%, v05 77,8%, sem deformação (quadro v06 q2).
  Virou o padrão.
- [x] E3 — Normalizar o recorte pela pose: girar a caixa pelo yaw
  (50%). v06 olho 3,43 → 2,90 com força igual; v02/v04/v05 iguais.
  Ligado por padrão.
- [x] E4 — Oclusão com dois sinais: pele > 0,65 E íris inválida
  (< 0,20). Antes: o sinal único disparava em 40/80 quadros com
  rosto no v02 (rosto normal!). Depois: 0 disparos em v02/v04/v05/v06.
- [x] E5 — olho_min_px no config (14–24), em vez de 18 px fixo.
  14 erra (v01 para de avisar), 24 erra (v04 avisa errado).
  18 px confirmado como padrão.
- [x] E6 — Queda suave em curva em S (em vez de rampa linear).
  |Δforça| v04 0,0061 → 0,0040; v06 0,0184 → 0,0172 (p90 0,037 →
  0,0254). Força média igual.
- [ ] E7 — Primeiro teste ao vivo no PC do Tony (webcam real).
  Não executável aqui (sem Windows/webcam/GPU — regra A16).

## Comparativo de resultado (o que eles fazem perfeito)

- [x] Recorte do olho: perfeito neles; no nosso agora compensa a
  pose (E3) — v06 com menos deformação, sem perda de força.
- [x] Transição: perfeita neles; no nosso agora em curva em S (E6)
  — |Δforça| menor em v02/v04/v06, força média igual.
- [x] Tempo por quadro: < 33 ms neles; no nosso agora 15–20 ms
  (E1) neste Linux de teste — falta confirmar no Xeon (E7).

## O que faltava no nosso para a v0.6 (base AICONTACT, R-C2)

- [x] Temporização igual à dele (A39): contato 5–10 s / pausa 3–5 s,
  aleatório — tempo em contato medido 66,6–86,3% (esperado ~65%).
- [x] Pupila respirando (A37): escala 0,5–1,2× — observada 0,55–1,2×.
- [x] Ângulo da cabeça ±20° (A34): rolagem 4/168 com histerese
  (volta ±18°); olho aberto com histerese. Trava dura REVERTIDA
  (cortava 10,8 pp no v04; o dele compensa em vez de desligar).
- [x] Deslocamento da íris (A41): ângulo × 0,25, y 8/9/11 por terço
  — médio no overlay 1,3–2,7 px em x.
- [x] Máscara pelos 9 pontos da pálpebra (A47): mudança no olho
  inalterada (1,11–1,54 vs 0,97–1,62 na v0.5).
- [x] `brilho_auto` como aviso (A38): só avisa pouca luz, não
  clareia mais — custo medido: overlay em luz fraca sem ganho
  (v06 +1,18 → −0,07); decisão pendente: voltar o auto-ajuste
  como opção (`brilho_auto_ajusta`).
- [x] Seleção de resolução (A46): Low 2 MP / Medium 3 MP / High
  4 MP (`--resolucao`); padrão 640×480. Tempo em 2–4 MP não
  medido aqui (sem webcam).
- [x] Tempo por quadro v0.6: todos os modos 7,3–13,6 ms (< 33 ms);
  warp corrigindo idêntico à v0.5 nos 7 vídeos.
- [ ] E7 — teste ao vivo no PC do Tony (único que falta para
  fechar v0.4, v0.5 e v0.6; não executável aqui, regra A16).

## O que faltava no nosso para a v0.7 (base AICONTACT A3, R-C4)

- [x] Fade de 0,5 s no overlay (A60/A62): alfa linear, passo 0,2
  a cada 0,1 s (5 passos, sem clamp — 1,2/−0,2); olho fecha some
  na hora, alinhamento some devagar, volta usa o último tipo.
  Entrada gradual medida 0,4 s (0,5 s nominal); v04 com 2 de 3
  entradas imediatas após piscar (a máquina dele). A rampa de
  150 ms continua para warp/geometric.
- [x] Gravação da sessão (A61/A63): tecla R (a mesma dele;
  apagar calibração passou para X), saída com o efeito, FFmpeg
  (H.264 CRF 18) ou VideoWriter, pasta Vídeos, nome data-hora +
  5 aleatórios, vídeo + áudio silencioso, mux final, intermediários
  apagados (C-A10). Custo de enfileirar 0,08–0,22 ms (thread +
  fila, 120/120 escritos, 0 descartes). A64 (A4): o áudio dele
  é silêncio — o nosso já estava igual.
- [x] Janela de controle medida fim a fim (R-C3): +0,61 ms/quadro;
  com janela, média 13,09 ms, p90 34,36 ms (o p90 é dos quadros
  de detecção, não da janela — observação, não bloqueio).
- [ ] E7 — teste ao vivo no PC do Tony (único que falta para
  fechar v0.4, v0.5, v0.6, v0.7 e v0.8; não executável aqui, regra A16).
- [x] v0.8 (R-C5, A67, 2026-12-05): cor da íris / lentes 1–4 (tecla I,
  tint preservando luminância), tela dividida (tecla D, só a prévia,
  1,34 ms/quadro), modo arquivo de vídeo (`--video`, loop, troca sem
  reiniciar), mensagem de centro (limite calibrado 60 px), botões de
  câmera na janela (0–3), expandir ao olhar para baixo (máscara +15%;
  0% nos vídeos — provado por landmarks sintéticos). p90 fim a fim
  com janela 29,73–33,06 ms (era 34,36); bug da v0.7 corrigido
  (`pular = 0` congelava os landmarks). Nada piorou: corrigindo
  idêntico à v0.7; todos os modos 7,3–13,8 ms/quadro. NÃO FEITO:
  debug `ModalButton`, IAP, PayPal/conta/trial.
- [x] v0.9 (R-C6, A5, 2026-12-05): tela de splash (2,5 s), contorno
  do rosto (36 pontos, ligado por padrão, 0,034 ms), countdown
  5:00 com o corte (igual ao dele — corte aos 5,03 s no teste de
  5 s; visor MM:SS; botão desabilitado na contagem), indicador de
  baixa resolução (Low → True nos 5 s, some depois), botão de
  estado do contato Semi/No/Full (tecla E). Detecção em quadro
  reduzido tentada e NÃO adotada (precisão mantida, tempo só
  0,89–0,91×). Nada piorou: corrigindo idêntico à v0.8; p90 fim a
  fim com janela 32,13–35,63 ms (2 corridas). Paridade A72: 26
  de 33. Seção nova no relatório (§5): "ONDE O DELE AINDA É
  MELHOR QUE O NOSSO" — p90 no limite vs 30 fps dele, overlay
  mais sutil que o warp, detecção 0% em perfil, overlay fraco
  em luz fraca — cada ponto com o número dele, o nosso medido
  e o que falta (itens [N] da v1.0).
- [x] v1.0 (R-C7, §5 do RELATORIO_TESTE09.md + auditoria,
  2026-12-05): os 24 itens resolvidos — 13 da §5 + 11 da auditoria
  (ver RELATORIO_TESTE10.md). Adotados: brilhos 0,5/1,0/0,5, lente
  marrom, straightFace 10°, delineador+sombra, luz igual à dele,
  rótulo Alta 3,7 MP, gravação 1920 como opção, atalhos X/A/S/Esc,
  claro automático em luz fraca, reforço contorno/pupila. Medidos e
  não adotados: pular=2 (p90 não cai), íris ×0,35 (fica 0,25),
  centragem em 3 (fica o cru), métrica do olho aberto dele,
  detecção em dois passos, overlay em perfil (check visual),
  separar os modelos. Métrica de naturalidade v1 definida (teto
  0,35 confirmado). Nada piorou: corrigindo idêntico à v0.9;
  overlay mais forte (diff v02 1,50→1,99; v06 2,55→3,26); p90 com
  janela 30,07 ms. Testes 35/35. Falta só o E7 (PC do Tony).
- [x] v1.1 (R-C8): E7 (teste ao vivo no PC do Tony); câmera virtual
  própria no Windows (UnityCapture, MIT — pacote pronto em
  `camera-virtual/`); p90 no PC do Tony + o que domina os quadros
  de detecção (janela única 39,97–47,93 ms nesta VM — E7 decide);
  naturalidade v2 (olhar ×1,5 adotado, teto 0,35); detector de
  perfil (gargalo é o landmarker; full-range bloqueado no 0.10.32);
  gravação 1920 (fica False). Nada piorou; testes 35/35 e 33/33.
- [x] v1.2 (R-C9): E7 (teste ao vivo no PC do Tony); câmera virtual
  própria no PC do Tony (depois do E7); gravação 1920 por padrão
  (só depois do E7); detector de perfil full-range — REJEITADO
  (piora no perfil; aceitar o limite); p90 da janela única —
  contingência pronta (480/66, 320/66; nenhuma chega a 33 ms
  nesta VM); INSTALACAO.md (documentação de replicação pronta).
  Nada piorou: corrigindo idêntico à v1.1; testes 35/35, 33/33 e
  26/26. — **CONGELADO na R-C10 (2026-12-05 ~16:07):** v1.2 é a
  referência medida final do Python — não mexer mais. Verificação
  end-to-end da R-C10 achou 18 buracos B1–B18 (2 QUEBRA, 4 DEGRADA,
  8 COSMÉTICO, 4 NÃO TESTÁVEL AQUI) registrados em
  `BURACOS_V12.md`; a correção deles no Python não acontece — o
  programa novo em C# nasce sem eles (`RELATORIO_TESTE13.md` §2).
  O [ ] do E7 virou superado pelo redirecionamento (o teste ao vivo
  passa a ser do programa C#, etapa E8).
- [ ] v1.3 (R-C10): E7; câmera virtual própria (depois do E7);
  gravação 1920 (só depois do E7); harness: duas taxas de
  detecção; medir_e7.py: flags de prévia. — **REDIRECIONADO PARA O
  C# (R-C10, 2026-12-05 ~16:07):** não existe v1.3 do Python. Os 4
  itens viram "→ C#" (câmera própria, gravação 1920 por padrão,
  harness com duas taxas, flags do medir_e7.py) e o E7 do Python
  foi superado (o teste ao vivo passa a ser do C#). Ver
  `RELATORIO_TESTE13.md` §0–§8.

## O que migra para o programa novo em C# (R-C10, com fonte)

Decisão do Silvio (2026-12-05 ~16:07): refazer do começo, do zero,
em C# Unity, tudo igual ao dele — funções, layout, botões e posições
dos botões. Especificação completa em `RELATORIO_TESTE13.md` §4.

- [ ] **Os 52 parâmetros IGUAL** (fonte: `AUDITORIA_PARIDADE_V2.md`
  §1) — entram iguais no C# desde o começo: temporização 5–10/3–5 s,
  pupila 0,5–1,2× passo 0,01/0,1 s, rolagem ±20°/±18°, offsets
  ×0,25 e 8/9/11 por terço, máscara de 9 pontos, fade 0,2/0,1 s sem
  clamp, brilhos padrão 0,5/1,0/0,5, contagem 300 s com o corte,
  splash 2,5 s, lente padrão marrom.
- [ ] **Os 8 DIFERENTE com os valores exatos dele** (fonte:
  `AUDITORIA_PARIDADE_V2.md` §1 + §5.1/§5.2; `RELATORIO_TESTE13.md`
  §4.4) — métrica do olho aberto `Quaternion.Angle − 80`
  (190/133/159, fecha > 90° / reabre < 85°); offsets centrados
  `(xAxisOffset − 3)` / `(yAxisOffset − 3)`; RGB das lentes #B46323 /
  #B0B88F / #B1C2D2 / #9CACAF com sprite claro por cima da íris;
  resoluções Low 2 MP / Medium 3 MP / High 4 MP; gravação 1920×990
  @30 por padrão; 3 modelos separados (222.634 / 1.212.479 /
  2.539.984 B); `expandEyes` aditivo (+0,25/+0,40 na esclera, +2,0
  no delineador/máscara, íris sem mudar). Ressalvas medidas: 4 deles
  já tinham sido investigados na v1.0 e NÃO adotados com número —
  medir no C# e decidir com número.
- [ ] **Layout, botões e posições dos botões** (fonte:
  `LAYOUT_AICONTACT.md`) — janela única, vídeo à esquerda, painel
  Settings à direita na ordem do uso: fonte (2 ícones, webcam/vídeo)
  → cor do olho (4 botões em anel) → brilho por camada (3 sliders)
  → aviso de pouca luz (só aviso) → filtro de resolução → tela
  dividida (desligada por padrão) → contorno do rosto → mensagem de
  centro fora do painel.
- [ ] **Câmera virtual embutida** (fonte: `PILHA_TECNOLOGIA.md` §1.1
  camada 5; pacote pronto em `camera-virtual/`) — UnityCapture (MIT),
  CLSIDs próprios, nome "Contato Visual Virtual Camera"; compilar,
  instalar e validar no Windows do Tony, depois do primeiro teste ao
  vivo.
- [ ] **Gravação FFmpeg 1920×990 @30 por padrão** (fonte: A61;
  `RELATORIO_TESTE13.md` §4.1/§4.7) — CRF 18, ultrafast, zerolatency,
  vflip; áudio silencioso; nome data-hora + 5 aleatórios;
  intermediários apagados. Ressalva: p90 37→73 ms na v1.1 — só fica
  ligado de fato se o teste ao vivo medir p90 < 33 ms com ela ligada.
- [ ] **O que só o teste ao vivo fecha** (fonte:
  `RELATORIO_TESTE13.md` §6) — câmera virtual própria validada, p90
  final no Xeon do Tony, escala do `distanceBuffer = 15` (único
  DESCONHECIDO aberto), validação final ao vivo (calibração real,
  oclusão real, olhar para baixo + expandir, piscadas, perfil).
- [ ] **NÃO vai para o C#** (fonte: `RELATORIO_TESTE13.md` §5) —
  pagamento (trial/PayPal/IAP/Termos/conta), debug `ModalButton`,
  nada copiado dele (A8).

## Como atualizar esta lista

Cada item novo que a pesquisa coletar entra aqui com a fonte
(rodada e item). Cada item implementado no nosso ganha `[x]` com
o número medido antes/depois nos 7 vídeos. Item que piorar,
reverte e volta para `[ ]` com o motivo.
