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
- [x] Lookaway: existe (EnableLookAway) e É enviado (=1) pelo toggle quando o contacto ocular é ligado (R44, C304 — item 353 corrigido; antes dizia "nunca é enviado", R36)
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

## Traduções CPU do OLHOS §7 (Rodada 41 — itens 691–709)

Fonte: `INSPECAO_BROADCAST_RODADA41.md` §3.0, parágrafo "Para o
nosso programa (tradução CPU — OLHOS §7, 9 acções)" +
`R41-OLHOS.md` §7. Cada acção cita o item R41 correspondente.
O que já existia no checklist está marcado `[x]` com a
referência — não duplicado.

- [ ] R41-O1 — Run magro: nada de alocar/decidir por quadro;
  flag sujo + reaplicação de um só parâmetro (copiar o desenho
  `+0x1ac` dele). Fonte: R41 item 695 (Run `168a60`, reaplicação
  só se `+0x1ac != 0`) + item 701 (só a sensibilidade é reaplicada).
- [ ] R41-O2 — Expor pitch/yaw estimado como valor (o nosso
  `OutputGazeVector`) — hoje o nosso estima mas não expõe; expor
  permite travas e debug iguais às dele. Fonte: R41 item 694
  (registo de `OutputGazeVector`, 2 floats) + item 707 (ninguém
  no Core lê os vetores) + item 699 (o vetor é saída, não entrada).
- [ ] R41-O3 — Suavizar o centro do recorte com desvio-padrão
  como guarda (0.2 / 0.08) e escalar janela/alfa com o fps
  (30/60) — copiar os números do FaceTrack. Fonte: R41 item 693
  (suavização temporal do centro `161b00`, média + desvio-padrão,
  limiares 0.2 / 0.08, `alfa = 1/+0x7d8`).
- [ ] R41-O4 — Não parar sem rosto: fallback centro do quadro /
  caixa anterior. O `hold` do nosso já faz isto, segundo o
  R41-OLHOS §7 — falta confirmar que cobre o caso "sem rosto +
  `+0x834 = 0`" dele. Fonte: R41 item 692 (sem rosto
  `+0x1d8 = 0`, o FaceTrack usa o centro do quadro se `+0x834`
  ligado, ou a caixa anterior — o pipeline não para).
- [x] R41-O5 — Olho mínimo parametrizável (equivalente CPU do
  `EyeSizeSensitivity` 2–6, padrão 3) em vez de 18 px fixo.
  **JÁ EXISTE — E5 [x] acima** (`olho_min_px` no config, 14–24,
  18 px confirmado como padrão). Ressalva: o E5 parametriza em
  px (14–24); a equivalência com a escala 2–6 dele (que valor de
  sensibilidade corresponde a que limiar em px) não está mapeada.
  Fonte: R41 item 701 (clamp 2–6, padrão 3) + E5.
- [ ] R41-O6 — Patch único 4:1 com os dois olhos como alvo de
  arquitectura futura (só faz sentido com retoque generativo);
  já agora, cortar os dois olhos de uma região alinhada pela
  pose em vez de dois cortes independentes. Fonte: R41 item 697
  (patch único 256×64, dois olhos juntos, do quadro normalizado
  pela pose — não dois recortes, não um por olho).
- [ ] R41-O7 — Centros dos olhos como média de 4 pontos (sem
  cantos) e fixar os 12 índices MediaPipe equivalentes a 36–47.
  Fonte: R41 item 698 (olho direito 36–41, esquerdo 42–47;
  centros em média de (37, 38, 40, 41) e (43, 44, 46, 47) —
  esquema público iBUG, não verificado dentro do Core).
- [ ] R41-O8 — Desligamento suave além de 20°/30° (redução
  progressiva do efeito + desligar além dos limiares). Partes
  JÁ EXISTENTES: curva em S na queda — **E6 [x]**; os números
  20°/30° — **perfil `nvidia-20-30`, E2 [x]**. Falta a forma:
  a queda progressiva e o desligamento suave além dos limiares.
  Fonte: R41 item 700 (redução progressiva + desligar além dos
  limiares) + item 699 (limiares olhar 20°/30°, cabeça pitch
  15°/25°, yaw 25°/30°) + E6/E2.
- [ ] R41-O9 — Documentar parâmetros a quente vs. setup (o
  lookaway dele é setup-only e finge ser a quente — não repetir
  o erro). Fonte: R41 item 702 (`EnableLookAway` não é reaplicado
  no Run; mudança via slot 3 fica guardada sem efeito até novo
  setup) + item 701 (só a sensibilidade é reaplicada no Run).

## Traduções CPU do OLHOS §7 (Rodada 42 — itens 793–799)

Fonte: `INSPECAO_BROADCAST_RODADA42.md` §3.2, itens 793–799 +
`R42-OLHOS.md` (fecho dos 3 restos da R41: D-OLHOS-3/4/5). Estas 6
acções juntam-se às 9 do OLHOS §7 da R41 (secção anterior). O que
já existia no checklist está marcado por referência — não
duplicado.

- [ ] R42-O1 — Não copiar o fail-open silencioso do mutex. No
  nosso programa, se o equivalente (um lock por quadro) expirar:
  ou se salta o quadro com um contador visível, ou se corre com
  uma flag de "sem lock" que aparece no log e na UI — nunca
  correr desprotegido em silêncio. E um log que constrói a
  mensagem mas não a emite é pior que nenhum log: os nossos logs
  devem ser testados por existirem (um teste que provoca o
  timeout e verifica a linha no log). Fonte: R42 item 793 (Run
  `168a60`: `WaitForSingleObject(mutex, 5000)` falha → o
  stringstream com "Wait for mutex failed " + código é construído
  e destruído sem logar, o Run continua em `1696ea` como se nada
  fosse, `ReleaseMutex` incondicional mesmo sem deter o mutex) +
  correcção C287 à R41 (item 706: o caminho `11900`/`25bb0` não
  loga).
- [ ] R42-O2 — Distinguir `TIMEOUT`/`ABANDONED`/`FAILED` nos
  logs. Timeout = contenção; abandoned = o dono morreu (o estado
  pode estar corrupto); failed = bug. Fonte: R42 item 794 (a
  condição é `DVar6 != 0` — qualquer retorno diferente de
  `WAIT_OBJECT_0` entra no mesmo bloco; sem contador, sem
  `GetLastError`, sem ramificação por código).
- [ ] R42-O3 — Wrappers finos com rótulo de trace nas operações
  de sincronização. Embrulhar o nosso `join`/barreira entre
  threads (se as houver) no mesmo padrão — um wrapper fino com um
  rótulo de trace e um `if (tracing)` — para que o perfil de
  ms/frame mostre onde o tempo vai, sem pagar nada quando
  desligado. Fonte: R42 item 795 (`19d0d0` =
  `cudaEventRecord`, `19e650` = `cudaStreamWaitEvent`, `19ce30` =
  `cudaEventCreateWithFlags`; rótulo + código de evento +
  flag de trace; se desligado, chamam a API directamente).
- [ ] R42-O4 — Sincronização por eventos, não por mutex por
  quadro. Se um dia paralelizardes os dois olhos em threads, o
  padrão a copiar é "evento por produtor, espera única" — e não
  um mutex por quadro (que é o que o GazeWarp usa para o
  `NvAR_Run` e que já se viu que falha em aberto — R42-O1).
  Fonte: R42 item 796 (`13ce60`: garante um evento por stream de
  entrada e faz a stream do nó esperar por todos eles; 4
  chamadores, incl. o Run do GazeWarp `168a60` e o da vinheta
  `16a1f0`).
- [ ] R42-O5 — A vinheta segue o rosto. O nosso overlay/vinheta,
  se algum dia seguir o rosto, deve usar o mesmo centro que o
  resto do pipeline (a caixa do FaceDetect) e não o centro do
  quadro. Fonte: R42 item 797 (Run da `NvMaxineVignette`
  `16a1f0`: com `+0x310` ligado, corre o FaceDetect embutido em
  `+0x130`, lê a caixa do rosto e calcula o centro em
  `+0x320`/`+0x324` antes de chamar `1725a0(Src, Dst, cx, cy)`).
- [ ] R42-O6 — Expor o pitch/yaw estimado como valor de primeira
  classe (o nosso `OutputGazeVector`).
  **JÁ EXISTE — R41-O2 [ ] acima** (expor pitch/yaw estimado
  como valor; hoje o nosso estima mas não expõe). Ressalva: o
  item 799 prova por que o dele NÃO o faz — o único caminho do
  JS para dentro do Core (`NVMXNCLT_GetObject` via `.node`) só
  devolve estado/quadro do preview (IDs `0x53`/`0x54`); não
  existe nenhum ID que devolva 8 ou 12 bytes de floats, e o
  despacho nem sequer tem lugar para os vetores de olhar. A
  tradução é o *oposto* do dele neste ponto: ele esconde-os
  porque a UI dele não precisa deles; nós queremos debugar e
  afinar com eles. A R43-OLHOS (§8) reconfirma: 0 leitores dos 3
  vetores fora do Core (`.node`, `main.js`, gateway). Fonte: R42
  item 799 (`0x53` = `GetPreviewState`, 64 B; `0x54` =
  `CopyPreviewFrame`, 88 B; 15 IDs no total, mais nenhum) +
  R41-O2.

## Traduções CPU (Rodada 43 — L2, L3, LISTA-A, OLHOS)

Fonte: `R43-L2.md` §8 (6 acções), `R43-LISTA-L3.md` §4 (5 acções),
`R43-LISTA-A.md` (LA-1, LA-4), `R43-OLHOS.md` §6 (7 acções). A
LISTA-B não traz tradução CPU: LB-15 estreita a semântica interna
do `EyeSizeSensitivity` (ainda aberta dentro do modelo) e LB-3
confirma os valores numéricos do `memSpace` (0=CPU, 1=GPU,
2=PINNED — C285) — nenhuma das duas gera acção no nosso programa.
O que já existia no checklist está marcado por referência — não
duplicado.

**L2 — por que 68 landmarks (R43-L2.md §8):**

- [ ] R43-L2-1 — Número de landmarks como constante de
  construção, não de quadro. O número do nosso detector (468 do
  MediaPipe) deve ser uma constante fixada na construção do
  corrector — como o `0x44` dele — e enviada uma vez no setup,
  nunca recalculada por quadro. Hoje o nosso espalha o 468 pelo
  código; fixá-lo num só sítio (e num só nome) copia o desenho
  dele. Fonte: R43-L2 §8.1 (L2-1: literal `0x44` no ctor embutido
  da fábrica `13bbc0`; L2-3: setup envia o 68 por
  `NvAR_SetU32(Landmarks_Size, +0x158)`).
- [ ] R43-L2-2 — Índices dos olhos versionados com a constante de
  landmarks. Os valores dos índices já estão no **R41-O7 [ ]**
  (12 índices MediaPipe equivalentes a 36–47); falta a regra de
  versionamento: o mapeamento "MediaPipe ↔ iBUG 36–47" deve viver
  ao lado da constante do R43-L2-1, versionado com ela — se um
  dia mudarmos de detector (ex. 68 pontos nativos em vez de 468),
  os índices mudam juntos. O erro a não cometer é o que o dele
  evita por construção: índices de um esquema com contagem de
  outro. Fonte: R43-L2 §8.2 (L2-10/L2-13: o mapeamento 36–47 é
  uma propriedade do esquema, não do efeito) + R41-O7.
- [ ] R43-L2-3 — Porta de inicialização vs. afinação. Copiar a
  assimetria do setup dele: se o detector não devolver o número
  esperado de landmarks, **abortar a inicialização do efeito**
  (a nossa porta); se um ganho (brilho, sensibilidade) falhar,
  registar e continuar com o padrão. Hoje o nosso trata quase
  tudo como continuar; a porta deve existir para o estrutural.
  Fonte: R43-L2 §8.3 (L2-3: falha do `Landmarks_Size` aborta o
  setup — log + return, sem sensibilidade/lookaway/`Load`/saídas
  — ao contrário de `UseCudaGraph`/sensibilidade/lookaway, que
  são log-and-continue).
- [ ] R43-L2-5 — Subseleccionar cedo. Ele usa 68 e não 126 porque
  só precisa de pose + olhos. Nós usamos 468 e só precisamos de
  ~12: extrair os 12 pontos dos olhos (equivalentes a 36–47) uma
  vez por quadro e passar só esses ao warp, em vez de carregar
  os 468 pelo pipeline todo. Fonte: R43-L2 §8.5 (L2-8/L2-9: 126 =
  mais pontos — bochechas, olhos, linhas de riso — que o efeito
  não precisa).
- [ ] R43-L2-6 — Expor o número como configuração. O nosso
  `config.json` devia ter o equivalente ao `Landmarks_Size` dele
  (um `U32` "quantos pontos o detector devolve"), lido no setup
  e validado (68/126 no dele; 468 no nosso) — para que um dia, se
  trocarmos o modelo de landmarks, a mudança seja um número, não
  uma caça ao código. Fonte: R43-L2 §8.6 (L2-1/L2-2: o número
  nasce num só lugar e atravessa a fronteira host → efeito por
  `NvAR_SetU32`).
- Nota (L2-4, **sem acção**): 68×2 floats = 544 B (o dele, dentro
  do efeito) vs. os nossos 468×2 floats = 3.744 B — o nosso array
  é ~7× maior, mas continua desprezável (<4 KB); o custo real
  está no detector, não no array. "Não há nada a optimizar aqui"
  (R43-L2 §8.4) — registado aqui para não se perder; não é
  entrada do checklist.

**L3 — por que QualityLevel 21 (R43-LISTA-L3.md §4):**

- [ ] R43-L3-1 — Preset fixo equilibrado no passo de upscale. O
  nosso equivalente do 21 é um preset fixo "médio/equilibrado" —
  não expor um enum ao utilizador nesta fase; o 21 é um default
  de desenho, não uma preferência. Fonte: R43-LISTA-L3 §4.1
  (L3-1/L3-3/L3-4/L3-6: o 21 repete-se em todos os sítios que
  fabricam o parâmetro — fábrica, ctors, presets, conversor — e
  não há UI, config, preset ou mensagem do app para o mudar).
- [ ] R43-L3-2 — Validar o nível antes de aplicar (o Core não o
  faz). Validar o nível (válidos 0–4, 8–11, 12–15, 16–19, 21, 23;
  reservados 5–7, 20, 22) **antes** de aplicar — porque o nosso
  motor não tem um NvVFX a rejeitar o valor. Fonte:
  R43-LISTA-L3 §4.2 (L3-10: o setter `170c30` escreve `+0x188`
  sem validar; L3-19: com valor inválido, nada acontece no Core
  — o erro é do NvVFX) — reforço do item P-E2 da R40-E.
- [ ] R43-L3-3 — Dirty flag no parâmetro de qualidade. Aplicar o
  parâmetro de qualidade só quando muda (`+0x1b0`), não por
  quadro — o desenho do Core separa "guardar o parâmetro" (slot
  3, barato) de "aplicar ao efeito" (setup, caro). Mesmo padrão
  do **R41-O1 [ ]** (flag sujo + reaplicar só o que mudou), outro
  parâmetro e outro caminho — por isso é entrada própria, não
  duplicado. Fonte: R43-LISTA-L3 §4.3 (L3-9/L3-10).
- [ ] R43-L3-4 — Dois baldes de modo. Se alguma vez expusermos
  um toggle qualidade/performance, seguir o mapa dele: médios (2,
  21) → `"performance"`; ultras (4, 19, 23) → `"quality"`.
  Fonte: R43-LISTA-L3 §4.4 (L3-18: mapa `CamSuperres` e derivação
  de `"mode"`).
- [ ] R43-L3-5 — Notificação de carga: avisar, não baixar a
  qualidade sozinho. O desenho dele é "avisar o utilizador, não
  baixar a qualidade sozinho". No nosso, o equivalente é um aviso
  (não uma mudança automática de preset) quando o tempo/frame
  sobe. Fonte: R43-LISTA-L3 §4.5 (L3-16b: notificação
  "quality-drop-lowend-GPU").

**LISTA-A — F4+F5 (R43-LISTA-A.md):**

- [ ] R43-LA-1 — Uma flag de configuração só existe se algum
  `if` a testar. Uma leitura sem teste é um furo silencioso. No
  nosso programa, a flag equivalente (saltar verificação/download
  de modelos) tem de ter o teste explícito — e um teste que o
  prove. Fonte: R43-LISTA-A LA-1 (`skipotadownload=true`: o valor
  é lido e escrito de volta, mas nenhum `if` o testa; pô-lo a
  `false` dá comportamento **idêntico**; o download corre sempre
  que o gate RTX+driver passa).
- [ ] R43-LA-4 — Pasta de dados com permissões abertas +
  "arrancar com o Windows" persistido. O nosso programa precisa
  do mesmo par: (a) pasta de dados com permissões abertas para o
  utilizador/app sem elevação; (b) a preferência "arrancar com o
  Windows" persistida num `global_config.json` e aplicada no
  arranque — sem inventar chaves novas, usar
  `auto_launch_on_reboot`. Fonte: R43-LISTA-A LA-4
  (`RunTimeConfig` + `SetInstallDirPermissions`; a preferência é
  persistida duas vezes — no `global_config.json` do
  `%ProgramData%` e como argumento na 1ª execução).

**OLHOS (R43-OLHOS.md §6):**

- [ ] R43-OL-1 — Carregador com sonda + fallback. Resolver
  funções em runtime com tabela de versões e fallback explícito,
  em vez de falhar na ligação; e o nosso carregador de modelos
  pode usar a mesma ideia (sonda → fallback → stub que devolve
  erro legível, nunca crash). Fonte: R43-OLHOS §6.1 (OL-1…OL-4:
  o Core não importa `cudart`/`nvcuda.dll` estaticamente; abre o
  driver, recusa tudo abaixo de CUDA 12.0, resolve cada função
  `cu*` por nome com a versão em que nasceu; a sonda de string
  vazia distingue o driver real da stub library).
- [ ] R43-OL-2 — Separação estado / quadro / fotografia. Estado
  por polling lento (250 ms a tocar, 1000 ms parado); quadro por
  tick rápido só com superfície visível; captura como
  re-encodificação do último quadro em BMP base64 (sem novo
  pedido ao motor). Fonte: R43-OLHOS §6.2 (OL-8…OL-12: o
  `main.js` nunca pede o quadro directamente — pede o estado em
  polling e recebe a still pelo canal de suspend; pull barato +
  push raro).
- [ ] R43-OL-3 — Assimetria de erros no Run: parâmetro inválido
  não mata o quadro; efeito inconsistente sim. O Run magro +
  flag sujo já está no **R41-O1 [ ]** e a documentação a quente
  vs. setup no **R41-O9 [ ]**; falta só a assimetria — falhar o
  `Load` descarta o quadro (o efeito pode estar inconsistente),
  falhar o `SetU32` não (a sensibilidade antiga ainda é válida).
  Fonte: R43-OLHOS §6.3 (OL-15/OL-16: reload de sensibilidade
  preguiçoso — só quando o flag está sujo — e barato: reenvia 1
  int + `Load`, sem recriar o efeito).
- [ ] R43-OL-4 — Sensibilidade `-1` = defeito; lookaway só no
  setup. Copiar os números e o clamp (2–6, defeito 3) — a parte
  2–6/defeito 3 já existe no **E5 [x]** (via R41-O5); falta o
  `-1` = defeito. E o lookaway (se existir no nosso) só se aplica
  no setup, não a quente (documentado no **R41-O9 [ ]**). Fonte:
  R43-OLHOS §6.4 (OL-15: setter slot 3 `13cd00`, 70 B; `-1` =
  defeito; o lookaway ficou de fora do caminho a quente).
- [ ] R43-OL-5 — Não copiar o fail-open silencioso (C287, OL-20).
  **JÁ EXISTE — R42-O1 [ ] acima** (nesta mesma lista). A §6 do
  OLHOS é confirmação independente da R42: se o lock por quadro
  expirar, saltar o quadro com contador visível ou correr com
  flag "sem lock" no log e na UI — nunca correr desprotegido em
  silêncio; e um log que constrói a mensagem mas não a emite é
  pior que nenhum log. Fonte: R43-OLHOS §6.5 (OL-20) + R42 item
  793.
- [ ] R43-OL-6 — Definir e medir os NOSSOS limiares de fade e a
  matriz de normalização (os dele não estão expostos). O fade e
  a normalização são do efeito, não do host: no nosso programa
  (CPU, aberto) estes têm de ser NOSSOS — escolher os números e
  medi-los, porque não há números dele para copiar. Cruzar com o
  **R41-O8 [ ]** (a forma do desligamento suave além de 20°/30°)
  e com o `[?]` "Normalização exata da pose (DESCONHECIDO)" no
  topo desta lista. Fonte: R43-OLHOS §6.6 (OL-17: `20.0f`/`25.0f`
  têm 0 ocorrências no Core — o fade é dono do efeito; OL-18: a
  lista de parâmetros não tem nenhum ângulo nem matriz — a
  normalização acontece dentro do `nvARPose.dll`).
- [ ] R43-OL-7 — Índices iBUG como referência pública (olhos
  36–41/42–47, centros = média dos 4 cantos) como base do nosso
  recorte. **JÁ EXISTE — R41-O7 [ ] acima** (centros dos olhos
  como média de 4 pontos, sem cantos; fixar os 12 índices
  MediaPipe equivalentes a 36–47). Fonte: R43-OLHOS §6.7 (OL-19:
  o Core nunca vê um índice de landmark; o esquema público iBUG
  é a referência a usar) + R41 item 698.

## Como atualizar esta lista

Cada item novo que a pesquisa coletar entra aqui com a fonte
(rodada e item). Cada item implementado no nosso ganha `[x]` com
o número medido antes/depois nos 7 vídeos. Item que piorar,
reverte e volta para `[ ]` com o motivo.

## Traduções CPU (Rodada 44 — L4, L5, L6, LISTA, OLHOS)

Fonte: `R44-L4.md` (L4-1…L4-14), `R44-L5.md` (L5-1…L5-21),
`R44-L6.md` (L6-1…L6-16), `R44-LISTA.md` (LI-1…LI-45),
`R44-OLHOS.md` (OL-1…OL-15), em
`~/workspace/nvidia-broadcast/rodada44/`. Cada tradução marcada
"Tradução CPU" nas 5 frentes virou uma entrada `[ ]` — excepto as
que já existiam no checklist, marcadas "por referência" no fim de
cada grupo (não duplicadas), e as entradas parciais, que trazem
só o que falta e citam o item existente. As frentes não editam
mestres: as correcções C303 (L6) e C304/C305 (LISTA) são propostas
para o coordenador e estão registadas como notas, não aplicadas.

**L4 — por que presets de fps 30/60 (R44-L4.md):**

- [ ] R44-L4-1 — Não fixar 30/60 na UI; enumerar os modos reais
  da câmara e quantizar o fps para o preset de tracking mais
  próximo só dentro do motor, com a mesma regra de vizinho mais
  próximo e o mesmo desempate (fica o 30). Os 5 presets da UI
  dele são todos a 30 fps e servem só como constraints iniciais
  do preview (1920×1080@30 por omissão). Fonte: R44-L4.md L4-1
  (o fps do slot 14 é a taxa do modo da câmara escolhido, não
  um preset fixo; os parâmetros temporais do FaceTrack só existem
  em duas afinações).
- [ ] R44-L4-2 — Pedir à câmara a lista de modos
  (`MFEnumDeviceSources` com o atributo VIDCAP no
  MediaFoundation — o equivalente ao `resolutionList` dele), guardar
  `selectedResolution` com `{width, height, framerateNumerator,
  framerateDenominator}` + os dois flags, e validar o pedido
  guardado contra a lista actual por igualdade de fracções
  cruzadas (`num1*den2 == num2*den1`, evita 29.97 vs 30 falsos
  negativos). Se o fps real divergir, registar `frameRateMismatch`
  em vez de forçar. Fonte: R44-L4.md L4-2 (**C328, R45: a
  enumeração é MediaFoundation, não DirectShow — a linha dizia
  `IAMStreamConfig` / `GetStreamCaps`; corrigida na síntese**).
  **CORRECÇÃO (C329, R46): a enumeração é MF primeiro COM retry
  DirectShow (`0x1e9b40`, `ICreateDevEnum`) quando a MF falha —
  a C328 ("não DirectShow") estava incompleta.**
- [ ] R44-L4-3 — Um só ponto de entrada `dispatch_event(event,
  type, payload)` com a mesma tabela evento→caso dele; o caso 7
  é "seleccionar câmara". Fonte: R44-L4.md L4-3 (um único funil
  `CoreCommApi` + `CORE_EVENT_SELECT_DEVICE`).
- [ ] R44-L4-4 — A mesma struct de pedido — `{deviceUUID,
  friendlyName, deviceIndex, width, height, fpsNum, fpsDen,
  isVsr, isFrameGen}` — com os dois flags opcionais a zero por
  omissão. Fonte: R44-L4.md L4-4 (ctor `0x55d00`, caso 7).
- [ ] R44-L4-5 — Guardar o formato como `{inW, inH, fpsNum,
  fpsDen, outW, outH}` e só reconfigurar o grafo quando
  `fpsNum/fpsDen` (ou as dimensões) mudarem — comparar a fracção,
  não o float, para não reconfigurar por ruído de arredondamento.
  Fonte: R44-L4.md L4-7 (cadeia `33830 → … → 14c1b0`; o `7d800`
  só dispara o retarget quando as dimensões ou a razão de fps
  mudam).
- [ ] R44-L4-6 — O mesmo desenho no nosso grafo de efeitos: um
  dispatcher de nós que, pelo nome do nó, injecta o fps (float)
  por um método dedicado antes dos parâmetros genéricos; com
  guarda `den != 0`. Fonte: R44-L4.md L4-8 (dispatcher `14c1b0`:
  só o FaceTrack leva o fps pelo slot 14; os outros levam o blob
  pelos slots 3/4).
- [ ] R44-L4-7 — Copiar a tabela 30/60 do tracker e a regra
  verbatim: `[{30: (25, 20, 30, 0.2, 0.08)}, {60: (50, 40, 60,
  0.2, 0.08)}]`, vizinho mais próximo com `dist < melhor` estrito
  (empate → 30); os valores 25/50 (módulo), 20/40 (divisor) e
  0.2/0.08 são a afinação do tracker a calibrar no nosso motor.
  **PARCIAL — os números 0.2/0.08 e o 30/60 já estão no R41-O3
  [ ] acima** (suavizar com 0.2/0.08, escalar com o fps 30/60);
  falta só a tabela e a regra de vizinho mais próximo/empate.
  Fonte: R44-L4.md L4-9 (slot 14 `0x161920`, tabela de 2 entradas
  em `DAT_180249a30`).
- [ ] R44-L4-8 — A mesma ausência de validação de gama é
  aceitável se a fonte for a lista do hardware; mas como o nosso
  fps pode vir de ficheiro/vídeo (não só de câmara), vale a pena
  um guarda `den != 0` antes do cálculo — igual ao dele — e o
  mesmo vizinho mais próximo como único clamp (29.97 → 30;
  59.94 → 60; 45 → 30 por empate; denominador 0 → o slot nem
  corre). Fonte: R44-L4.md L4-10.
- [ ] R44-L4-9 — Guardar o padrão "normalizar o fps **antes** de
  casar com os modos nativos". O halving frame-gen dele
  (`fps_saída / 2`, só se par, flag limpa após a normalização)
  não se aplica — não há frame-gen na CPU. Fonte: R44-L4.md
  L4-12.
- Nota (L4-5, L4-6, L4-11, L4-13, **sem acção**): L4-5 (struct
  0x50 B, 16 bytes finais não escritos nem lidos — irrelevante
  para o fps), L4-6 (worker caso 36: lookup por UUID, VSR,
  validação), L4-11 (24/120 NÃO existem em nenhuma das três
  pontas) e L4-13 (o "slot 7" do briefing é o caso 7 do .node,
  não um vtable slot) não trazem tradução CPU própria — a
  tradução do L4-6 já está coberta pelos R44-L4-2…R44-L4-5
  acima. D-L4-1…D-L4-4 ficam como desconhecidos da R44 (a
  enumeração dos modos pelo Core, os rótulos dos presets 1–4,
  os 16 bytes `+0x40..+0x4f`, o wrapper `_0x11ec74`).

**L5 — por que o ligador de grafo (R44-L5.md):**

- [ ] R44-L5-1 — Duas operações distintas: `montar_grafo()`
  (primeira vez / efeito novo) e `reatribuir_saida()` (resolução
  ou formato de saída mudou). Não juntar as duas num "religar
  tudo sempre". Fonte: R44-L5.md L5-1 (`0x1453e0` linkGraph vs
  `0x149c80` retargetGraph).
- [ ] R44-L5-2 — O nosso `montar_grafo()` deve ter o mesmo par:
  (a) um vetor `inicializado[]` por nó, persistente entre
  religações — religar nunca reabre modelos; (b) validação de
  cada elo antes de o escrever (ponteiro nulo / buffer não
  alocado = erro, não segfault). Fonte: R44-L5.md L5-2 (binding
  explícito; a flag por nó torna o ligar idempotente e barato).
- [ ] R44-L5-3 — **Cadeia linear + um único buffer intermédio
  reutilizado**, em vez de um buffer por elo: um `frame_temp`
  alocado uma vez, cada efeito lê/escreve nele por turnos, o
  último escreve no quadro de saída. Isto elimina as cópias
  entre efeitos — a maior fonte de ms/quadro num pipeline em
  CPU. Fonte: R44-L5.md L5-3 (o meio da cadeia escreve todo no
  mesmo `config+0x20`; memória constante, zero cópias).
- [ ] R44-L5-4 — Guardar a saída como um descritor `{w, h,
  formato, tipo, layout, memSpace}` e alocar os buffers a
  partir dele. Comparar descritores (barato) antes de decidir
  realocar (caro). Fonte: R44-L5.md L5-4 (descritor em
  `config+0xa0`, não uma imagem alocada; `NvCVImage_Alloc`
  com os 8 argumentos mapeados).
- [ ] R44-L5-5 — O nosso `reatribuir_saida()` deve: (1) guardar
  o descritor de saída em cache; (2) comparar campo a campo (w,
  h, formato, tipo, layout, memSpace) — não realocar por
  "achismo"; (3) manter uma flag `retarget_pendente` que só
  limpa no sucesso, para a falha ser retentada e não esquecida.
  Fonte: R44-L5.md L5-5 (comparação com o cache em
  `config+0x128`; flag `+0x140`).
- [ ] R44-L5-6 — Cada efeito deve responder a "dependes da
  resolução?" (um booleano por efeito). Quem não depende, só
  recebe os novos ponteiros; quem depende (ex.: o
  redimensionamento, o FaceMesh com entrada de tamanho fixo) é
  destruído e recriado. Nunca recriar o grafo inteiro por uma
  mudança de resolução. Fonte: R44-L5.md L5-6 (virtual
  `vtable+0x50`; destroy + recreate só para os sensíveis).
- [ ] R44-L5-7 — Distinguir os dois caminhos de construção do
  grafo (explícito vs linear) também no retarget, porque cada
  um religa à sua maneira. **PARCIAL — a flag pendente que
  sobrevive ao erro já está no R44-L5-5 [ ] acima.** Fonte:
  R44-L5.md L5-7 (caminho 2 do retarget: refaz a cadeia linear;
  `+0x11` não é posto aqui — a habilitação vem do commit).
- [ ] R44-L5-8 — O nosso grafo deve ser: um `Vec<Efeito>` na
  ordem de execução + um mapa `id → índice` (hash) + o
  descritor de saída em cache. Não precisamos de ordenação
  topológica nem de um motor de grafo genérico — a cadeia linear
  é o desenho certo para efeitos de vídeo sequenciais. Fonte:
  R44-L5.md L5-8 (config do grafo; registo hash FNV-1a; lista
  intrusiva; sem ordem topológica).
- [ ] R44-L5-9 — O nosso `Efeito` deve ter a mesma forma:
  `entrada: *mut Frame`, `saida: *mut Frame`, `habilitado: bool`,
  `inicializado: bool`, e uma trait com `inicializar / resetar /
  sensivel_a_resolucao / aplicar_slot / commit`. O ligador
  trabalha só com a trait — nunca com o efeito concreto.
  Fonte: R44-L5.md L5-9 (nó CHN: `+0x50` in, `+0x58` out,
  flags `+0x11/+0x13`, vtable com ~11 métodos).
- [ ] R44-L5-10 — O nosso reconcile deve ter a mesma forma em
  três modos: `inicializar()` (tudo), `reconfigurar(
  nós_alterados)` (só os grafos afectados, por hash do id),
  `reatribuir()` (só a saída). E a mesma cauda em todos:
  `aplicar_slots()` → `ligar/religar()` → `commit()`. Fonte:
  R44-L5.md L5-10 (orquestradores `0x146450` / `0x149230` /
  `0x14b770`).
- [ ] R44-L5-11 — O mesmo log de resumo por reconcile (modo,
  efeitos pedidos/em falta, tamanho do mapa de efeitos, VSR,
  tempo). **PARCIAL — os três modos (`fresh / incremental /
  resolution-retarget`) já estão no R44-L5-10 [ ] acima.**
  Fonte: R44-L5.md L5-11 (`"NodeGraphRetention | reconcile
  done | mode=… elapsedMs=…"`).
- [ ] R44-L5-12 — Separar `aplicar_parametros()` (slots) de
  `ligar()` — e correr sempre os parâmetros primeiro. O aspect
  ratio do FaceTrack é um parâmetro geométrico à parte, não um
  slider genérico. E a guarda "nº de presets == nº de nós" deve
  existir no nosso código antes de qualquer loop por nó. Fonte:
  R44-L5.md L5-12 (dispatcher `0x14c1b0` corre antes do ligador).
- [ ] R44-L5-13 — (1) `reconcile()` só quando a estrutura muda;
  (2) `atualizar_parametros()` rápido, só slots, sem religar —
  e com o código de retorno "preciso de reconcile" quando o
  preset não existe; (3) por quadro, cada efeito lê
  `entrada/saida` já ligados e corre — **nunca** realocar,
  **nunca** religar por quadro; (4) o retarget de resolução com
  o atalho metadata-only (se W×H não mudou, só actualizar
  metadados). Fonte: R44-L5.md L5-13 (`0x129510` caminho rápido;
  `0x122460` metadata-only; `0x164300` corredor por quadro do
  Denoising).
- [ ] R44-L5-14 — O nosso `reconcile()` deve receber *o que
  mudou* (lista de efeitos alterados / nova resolução / só
  parâmetros) e escolher o caminho mais barato. E cada "pedido"
  deve ter uma flag que só o sucesso limpa — nunca descartar uma
  mudança porque uma tentativa falhou. **PARCIAL — os modos já
  estão no R44-L5-10 [ ] e a flag pendente no R44-L5-5 [ ].**
  Fonte: R44-L5.md L5-14 (quatro granularidades de mudança;
  dirty flags com dono e sítio de limpeza próprios).
- [ ] R44-L5-15 — Copiar a semântica de falha: (1) validar antes
  de escrever; (2) ao falhar a inicialização de um efeito, pôr
  os seus ponteiros a nulo e abortar o reconcile — nunca deixar
  um efeito a meio-ligado; (3) ao falhar um retarget, manter o
  pedido pendente e retentar; (4) nunca "saltar o nó e continuar"
  silenciosamente — o silêncio aqui é corrupção de quadro.
  Fonte: R44-L5.md L5-15 (fail-fast com unlink; códigos 0/−1/−6/
  −11/−12/2/0x14/4).
- [ ] R44-L5-16 — O nosso `reconcile()` precisa das duas camadas:
  (1) ligar cada cadeia de efeitos; (2) um passo de `commit()`
  que resolve as dependências cruzadas — a máscara do FaceTrack
  para o GreenScreen/relighting, o resize condicional à
  existência do FaceTrack, o blur a seguir ao nó anterior. Não
  tentar resolver isto dentro do ligador de cada cadeia. Fonte:
  R44-L5.md L5-16 (commit `0x14d110`: fiação inter-grafo).
- [ ] R44-L5-17 — O nosso último efeito da cadeia também não
  deve escrever directamente "para a saída": deve escrever para
  um `frame_destino` alocado a partir do descritor de saída, e
  a saída do nó é re-apontada para esse buffer no passo de
  commit. Separar "o que é a saída" (descritor) de "onde está a
  saída" (buffer alocado). Fonte: R44-L5.md L5-17 (`0x14cad0`
  materializa `config+0x60`, o "temporary destination buffer").
- [ ] R44-L5-18 — O nosso `inicializar_efeito()` deve ser um
  dispatch por nome para uma tabela `{nome → caminho do modelo}`
  — não um `switch` espalhado. E o `commit()` do nó (limpar
  máscara, esvaziar o vetor de estado, chamar o finalize do
  efeito) deve ser a mesma função usada no fim da ligação e no
  início da destruição. Fonte: R44-L5.md L5-18 (`0x144d80` por
  nome; `0x13c720` registo nome→caminho; `0x13c9c0` reset nos
  dois sentidos).
- [ ] R44-L5-19 — O nosso programa precisa do mesmo trio, em
  escala menor: (1) um mutex do `reconcile` (estrutura); (2) um
  mutex da `captura` à volta da inicialização de efeitos; (3)
  nunca esperar sem timeout — 5 s e falha com log, não deadlock.
  E: a inicialização de um efeito (abrir modelo) é a secção
  crítica mais longa — é ela que precisa do mutex da captura,
  não a ligação em si. **PARCIAL — o fail-open silencioso a NÃO
  copiar já está no R42-O1 [ ] acima.** Fonte: R44-L5.md L5-19
  (três mutexes; `NBXStreamCaptureMutex` global com nome;
  `0x13d560` timeout 5 s).
- [ ] R44-L5-20 — No nosso programa (CPU, sem CUDA) o
  equivalente ao `0x19e4f0` é: antes de realocar ou destruir
  buffers, **esperar que o quadro em curso termine**
  (join/barreira no fim do quadro) — nunca libertar o
  `frame_temp` ou o `frame_destino` a meio de um quadro. "Parar"
  é uma operação com sincronização, não com um flag. Fonte:
  R44-L5.md L5-20 (stop = sincronizar o stream CUDA, depois
  parar).
- Nota (L5-21, **sem acção nova**): o resumo operacional L5-21
  repete os L5-1…L5-20 acima — 11 pontos, todos já entradas
  desta secção. D-1…D-10 ficam como desconhecidos da R44 (nomes
  dos virtuais do CHN, pump genérico por quadro, interior de
  `0x19f290`/`0x160d20`, bytes não lidos do descritor, etc.).

**L6 — por que o lookaway existe mas nunca é enviado (R44-L6.md):**

- [ ] R44-L6-1 — Um só toggle. `contato visual ON ⟹ vaguear
  natural ON`. Não criar um toggle separado de lookaway na UI
  (o Broadcast não tem). **CORRECÇÃO (C304, R44 — APLICADA na
  síntese da R44 à linha do topo desta lista, que já diz "É
  enviado (=1) pelo toggle"; esta nota fica como registo
  histórico da proposta):** o lookaway **É** enviado — como 1 —
  sempre que o eye contact é ligado/desligado pelo caminho do
  toggle (`SetUint32` chave 8, `mov $0x1,%r8b`
  em `0x18005d17f`). O que
  a R40 provou (item 353) só vale para o caminho
  preset/reconcile. Nesta build, eye contact LIGADO ⟹ lookaway
  LIGADO; não existe nenhum controlo separado de lookaway na UI,
  no JS, no `.node` ou nos presets. Confirmado na R46 (Q4-1/EF-5/
  OT-1): o toggle `.node` envia 1 byte `enabled` por `SetUint32`
  chave 8; o Core força lookaway a 1 em `0x5d185` e regista
  `[CRMAIN] enableEyecontact: Enable: X Lookaway: Y` — o
  `SetObject` caso 8 nunca é alimentado pelo `.node` nesta build
  (Q4-2). Fonte: R44-L6.md L6-2/L6-15
  (veredicto: "latente-na-prática-sempre-1").
- [ ] R44-L6-2 — Registar o estado do olhar + vaguear numa só
  linha de log/telemetria (como o `[CRMAIN]
  enableEyecontact: Enable: … Lookaway: …`), para depurar
  "ligou mas não vagueia". Fonte: R44-L6.md L6-3 (applier
  `60650`; o valor do lookaway é observável por telemetria no
  relatório `CamEyecontact`).
- [ ] R44-L6-3 — O byte de lookaway vive no struct de settings
  global (cauda, `+0xe60`), não no sub-struct do efeito; só o
  ramo eye-contact o lê. Fonte: R44-L6.md L6-4 (dispatcher
  `88c80`: só o tipo 8 lê `change+0x114`).
- [ ] R44-L6-4 — O toggle NÃO deve tocar na sensibilidade
  (manter o valor corrente). **Não copiar o quirk dele:** o
  toggle do Broadcast escreve `blob+0x3c = 1` (→ sensibilidade
  2) e ignora o 3 que ele próprio pôs no change struct. **PARCIAL
  — o `-1` = defeito e o lookaway só no setup já estão no
  R43-OL-4 [ ] acima.** Fonte: R44-L6.md L6-6 (ramo 1 do
  `8f610`: `blob+0x40 = settings+0xe60`; `blob+0x3c = 1`).
- [ ] R44-L6-5 — Um só caminho de aplicação de presets (vector
  pendente → merge → reconcile) para todos os efeitos; updates
  adiados enquanto houver trabalho offline são enfileirados, não
  perdidos. Fonte: R44-L6.md L6-7 (`92b10` → `8f270` → `7b770`
  → `7ba20`; defer offline com flag `0x101` em `+0x28a`).
- [ ] R44-L6-6 — Enviar os parâmetros de Load todos, sempre,
  numa ordem fixa; um falhar aborta os restantes; o valor vale
  no Load, não no `Set`. Fonte: R44-L6.md L6-9 (setup `1672a0`:
  cadeia de `NvAR_SetU32` encadeada por sucesso; o lookaway é o
  6.º e penúltimo antes do `Load`).
- [ ] R44-L6-7 — Afinação separada, com padrões do NIM:
  `lookaway_max_offset` (1–10, padrão 5),
  `lookaway_interval_min` (1–600, padrão 100),
  `lookaway_interval_range` (1–600, padrão 250) — settings
  avançadas, não no painel principal. O on/off fica fundido ao
  toggle do eye contact (R44-L6-1). Fonte: R44-L6.md L6-14
  (`super_config_helper.json` → `video_client_config.json`;
  tabela NIM 1.0.0; o padrão do SDK para `enable_lookaway` é 0,
  mas o cliente envia sempre 1).
- Por referência (L6, **sem entrada nova**): L6-10 — distinguir
  parâmetros de Load (só valem na reconstrução) de parâmetros
  vivos (reaplicáveis por quadro com dirty flag); o lookaway é
  dos primeiros — **já existe no R41-O9 [ ] acima** (documentar
  parâmetros a quente vs. setup); a R44-L6 acrescenta a prova por
  censo (só 2 sítios no Core inteiro tocam em `nó+0x1ad`:
  escrita no slot 3 `0x13cd39`, leitura no setup `0x16805c`).
  Nota (L6-1, L6-5, L6-8, L6-11…L6-13, L6-15, **sem acção**):
  o mapa da cadeia (L6-1), os copiadores verbatim (L6-5), o
  setter slot 3 (L6-8), o emissor `SetObject` (L6-11), o lado
  `.node`/JS (L6-12, D-L6-1: remetente exacto DESCONHECIDO), a
  refutação dos "registros 0x2c0 do `.node`" (L6-13, C304) e o
  raciocínio do programador (L6-15) não trazem tradução própria
  além das entradas acima. D-L6-2…D-L6-5 ficam como
  desconhecidos da R44.

**LISTA — listagem da R43 §6 + §0(f) + herdados (R44-LISTA.md):**

- [ ] R44-LI-1 — O nosso descritor pode ter o mesmo desenho (1
  struct de ~0x58 B com flag/qualidade/força);
  copiar-e-comparar-antes-de-escrever evita recriar o grafo
  quando nada mudou — é a mesma dirty flag do VSR. Fonte:
  R44-LISTA.md LI-1 (`0x64cc0`: payload `+0x34` = qualityLevel
  guardado em `0x44(%rsp)`, comparado com `defs+0x2f50` antes
  de escrever; `+0x38` float = Strength).
- [ ] R44-LI-2 — O nosso blob de parâmetros deve ter o mesmo
  desenho: **cópia verbatim de 0x2b8 B** + cada efeito lê só os
  seus offsets + template default com sentinelas (`-1.0f`,
  QualityLevel 21, Strength 0.5f cravados). Copiar o preset por
  inteiro antes de o interpretar; o ramo calculado só deve
  existir se houver de facto dois presets com layouts diferentes.
  **Correcção (C304, proposta, não aplicada):** o blob é 0x2b8 B,
  não ~0xB8. Fonte: R44-LISTA.md LI-3 (`0x86ea0` cópia pura de
  struct 0x2e65 B) + LI-26 (slot-3 setter `0x13cd00` escreve
  sensibilidade de blob+0x3c e lookaway de blob+0x40; censo dos
  9 setters; nenhum lê blob+0x98/+0x9c).
- [ ] R44-LI-3 — No nosso, centralizar o defeito (uma constante)
  em vez de o espalhar por literais — o mapa mostra que o
  espalhamento (21 em N literais independentes: defs, slots de
  formato, tabelas de descritores, templates) é o que torna o
  comportamento difícil de mudar; nós queremos o defeito mudável
  num só sítio. Fonte: R44-LISTA.md LI-4 (censo: 82 stores de
  `0x15`; inicializador de defaults `0x1f4ca` qualityLevel=21,
  Strength=0.5f).
- [ ] R44-LI-4 — O nosso descritor de sessão deve levar o
  formato + qualidade juntos (não separados); a troca de sessão
  por célula é o desenho a copiar. Fonte: R44-LISTA.md LI-5
  (objecto de sessão 0x928 B; cada um dos 3 slots de formato tem
  o seu próprio qualityLevel=21 em `+0x1c`).
- [ ] R44-LI-5 — O nosso deve fazer o mesmo corte: o bool nasce
  na UI/descritor e só é consumido no motor (não na camada de
  transporte) — um só consumidor, muitos leitores de gate.
  Fonte: R44-LISTA.md LI-7 (o `.node` só escreve o bool
  `qualityMode` em desc+0x128; quem o consome é o Core via
  `defs+0x2f30`).
- [ ] R44-LI-6 — No nosso, separar as duas hierarquias com nomes
  distintos ("executar nó" vs "ler byte do stream") para não
  repetir a confusão de índices; o executor do grafo deve ser
  UMA função por tipo de corrida (setup vs frame), como
  `0x1478c0`/`0x151410`. Fonte: R44-LISTA.md LI-8 (o thunk
  `0x126b0` NÃO é o executor do VSR — é o slot 7 da vtable de
  `std::basic_streambuf`; correcção do erro anterior).
- [ ] R44-LI-7 — No nosso, a pose 6DOF sai do solvePnP (MediaPipe
  478 pontos). **PARCIAL — o resto da LI-10 já está no R43-L2-1
  [ ]** (número de pontos como constante de construção) **e no
  R41-O7 [ ]** (olhos 36–47); a lição é que o host só precisa de
  enviar o NÚMERO de pontos (68) e os olhos 36–47 — o resto é do
  modelo. Fonte: R44-LISTA.md LI-10 (D-L2-2 DESCONHECIDO: a
  ordem interna dos 68 e como viram pose 6DOF vivem dentro do
  efeito fechado).
- [ ] R44-LI-8 — No nosso, uma só tabela de features/mapas (não
  duplicada em dois binários); o campo "113" mostra que um número
  mágico por-feature sem nome é um débito — nomear o campo.
  Fonte: R44-LISTA.md LI-14 (a mesma tabela de features de áudio
  nos dois binários: registo 0 `nvbcast` dword 1, restantes
  dword 0x71=113).
- [ ] R44-LI-9 — A ideia do warm boot (correr os modelos uma vez
  para aquecer caches) aplica-se ao nosso warm-up CPU. Fonte:
  R44-LISTA.md LI-20 (`--wmb`; o quê exactamente aquece segue
  PARCIAL — as 3 funções não foram descompiladas).
- [ ] R44-LI-10 — No nosso, o "lançar ao arranque" deve ser um
  bool directo sem inversão escondida — e logado com o mesmo
  nome da propriedade. **PARCIAL — a persistência
  `auto_launch_on_reboot` + "arrancar com o Windows" já está no
  R43-LA-4 [ ] acima.** Fonte: R44-LISTA.md LI-21 (polaridade
  resolvida: sem inversão; true = lançar; `UpdateConfig`
  cria-se-faltar segue em aberto).
- [ ] R44-LI-11 — O loader em cascata (OTA → env → ProgramFiles)
  é o modelo para resolver o caminho dos nossos modelos MediaPipe.
  **PARCIAL — resolver funções em runtime com tabela de versões
  e fallback explícito já está no R43-OL-1 [ ] acima.** Fonte:
  R44-LISTA.md LI-25 (`0x154740` loader do nvARPose: getter OTA
  → env `NV_AR_SDK_PATH` → ProgramFiles; `SetDllDirectoryW`
  antes do load; falhar com log explícito).
- [ ] R44-LI-12 — No nosso, os efeitos devem ter nomes de registo
  legíveis (como "CamAsl") — o log que imprime `nome strength=
  mode= input=` é o desenho a copiar para o nosso log de bridge.
  Fonte: R44-LISTA.md LI-38 (`"CamAsl"` é uma chave de nome de
  efeito/nó usada em lookup, não um acrónimo num log).
- [ ] R44-LI-13 — O nosso instalador/empacotamento deve falhar
  explicitamente se um modelo faltar, nunca silenciosamente.
  Fonte: R44-LISTA.md LI-45 (o script NVI2 não prevê a falta —
  sem download, sem ignore, a fase falharia; o `onError="ignore"`
  só existe onde a falha é tolerável).
- Por referência (LISTA, **sem entrada nova**): LI-6 — validar a
  qualidade à entrada e recusar valores reservados
  explicitamente — **já existe no R43-L3-2 [ ] acima** (válidos
  0–4, 8–11, 12–15, 16–19, 21, 23; reservados 5–7, 20, 22); a
  R44-LISTA acrescenta a fonte pública (docs VFX: "Values 5-7, 20
  and 22 are reserved"; STREAMING_MEDIUM=21, STREAMING_ULTRA=23).
  LI-11 — validar o número de pontos à entrada e abortar o setup
  com erro explícito — **já existe no R43-L2-3 [ ] acima**.
  LI-12 — o número de pontos é uma constante do nosso modelo
  (478), não há "não definido" — **já existe no R43-L2-1 [ ] e
  no R43-L2-6 [ ] acima**.
- Sem tradução CPU (LISTA, **nada inventado**): LI-2 (chave 65
  sem remetente — negativo de mapa), LI-9 (`0x39f20` integral
  em aberto), LI-13 (secções do `NVPrxy32.dll`), LI-15
  (`--verbose` anunciado sem implementação), LI-16 (custom action
  morta `SetDNSEntryInHostFile`), LI-17 (lançador
  `nvngx_update.exe`), LI-18 (`.nv_fatb` do utilitário), LI-19
  (`support.dat` ausente), LI-22 (contrato exit-code), LI-23
  (métrica `0x20050`/351), LI-24 (`"APPID"` literal separado),
  LI-27 (5ª wstring), LI-28/LI-30/LI-42 (bloqueados por
  `nvngx.dll`/`nvARPose.dll`), LI-29 (censo RTTI — ferramenta),
  LI-31…LI-35, LI-37, LI-39, LI-40 (perguntas §0(f) em aberto),
  LI-36 (razão de `nvbcast_vfx_rl` — o QUÊ resolvido, sem acção),
  LI-41 (slot 10 stub), LI-43 (A16, fim da fila), LI-44 (C301 —
  correcção de documento, C303 proposta).

**OLHOS — fio contínuo dos olhos (R44-OLHOS.md):**

- [ ] R44-OL-1 — Um snapshot de estado de tamanho fixo (64 B),
  copiado sob mutex em 4 movimentos de 16 B, com a chave do
  chamador preservada verbatim, é o padrão certo para o nosso
  programa: a thread de captura actualiza o bloco, a thread de
  UI lê um snapshot atómico sem nunca tocar no estado vivo. E:
  copiar o bloco inteiro é mais barato e menos propenso a erros
  do que copiar campo a campo — os campos não lidos custam zero
  na prática. Fonte: R44-OLHOS.md OL-1 (struct GetPreviewState
  64 B; preenchedor `0xd76d0`; layout final RESOLVIDO).
- [ ] R44-OL-2 — Validar o contrato (id, buffer não-nulo, tamanho
  exacto) na fronteira da API, antes de tocar em estado
  partilhado, com códigos de erro distintos por causa — é
  exactamente o que o nosso `GetPreviewState` deve fazer. E:
  dispatch por id numérico (não por string) no caminho quente.
  Fonte: R44-OLHOS.md OL-2 (`NVMXNCLT_GetObject` `0x92f0`: -40/
  -41/-42; tabela de tamanhos: `0x53 → 0x40`, `0x54 → 0x58`).
- [ ] R44-OL-3 — Para o nosso programa: mapear sessão → estado
  por ponteiro opaco (o endereço do objecto de sessão) com hash
  sobre os bytes do valor — sem strings no caminho quente. E: um
  snapshot que devolve a chave intacta permite ao chamador
  correlacionar sem uma segunda consulta. Fonte: R44-OLHOS.md
  OL-3 (registo `0xbd300`: hash FNV-1a sobre o valor de 64 bits
  do ponteiro-chave `session+0x190`).
- [ ] R44-OL-4 — Três regras para o nosso programa: (1) nunca
  notificar a UI em cada poll — calcular um predicado booleano a
  partir do snapshot e só notificar quando ele muda para
  verdadeiro; (2) atravessar threads por mensagem (fila), nunca
  por chamada directa a controlos de UI; (3) se o emissor já
  está na thread da UI, cancelar o timer de poll em vez de se
  auto-notificar. Fonte: R44-OLHOS.md OL-4 (4 bools + condição
  composta; `PostMessageW` 0x8471 ou `KillTimer`; objecto JS de
  estado com 14 campos nomeados).
- [ ] R44-OL-5 — O handoff de quadro por ring-buffer com número
  de sequência é directamente aplicável ao nosso programa: o
  produtor (captura) escreve com sequência; o consumidor
  (preview/UI) só copia quando a sequência muda e só se o destino
  tem capacidade — com -41 (sem destino) e -42 (destino pequeno)
  como erros distintos. E a lição do CreatePreview: um caminho
  que falha sempre sem ninguém notar é pior que um caminho
  ausente — o nosso programa deve registar (log) cada falha de
  criação de preview, não engoli-la. Fonte: R44-OLHOS.md OL-5
  (CopyPreviewFrame `0x54` vivo por `0xd74a0`; CreatePreview
  morto-por-construção, retorna sempre `0xffffdc70`).
- [ ] R44-OL-6 — O `call_once` para a inicialização do motor: a
  inicialização pesada corre exactamente uma vez, thread-safe.
  **PARCIAL — o padrão "resolve cada símbolo; em falta → stub
  que devolve erro fixo; nunca crash" já está no R43-OL-1 [ ]
  acima.** Fonte: R44-OLHOS.md OL-6 (carregador CUDA `1a1c90`:
  444 sítios no caminho principal + fallback de 445 blocos;
  descompilação bloqueada por "Response buffer size exceeded";
  item 873 fechado por estreitamento).
- [ ] R44-OL-7 — No nosso programa: aplicar os parâmetros dos
  olhos numa ordem fixa (recurso → geometria → comportamento);
  um parâmetro de comportamento recusado regista-se e
  continua-se com o defeito — nunca se aborta o setup por uma
  preferência. **PARCIAL — a assimetria abortar-vs-continuar já
  está no R43-L2-3 [ ] acima.** Fonte: R44-OLHOS.md OL-8 (setup
  `1672a0`: stream → UseCudaGraph=0 → Landmarks_Size → sensibilidade
  → lookaway; erros dos dois últimos só registados, não abortam).
- [ ] R44-OL-8 — Os defaults dos nossos parâmetros (sensibilidade
  3, 68 landmarks equivalentes, look-away desligado) devem viver
  na construção do nosso nó de efeito, não no código que os
  aplica — a mesma separação fonte/consumidor. **PARCIAL — o
  número de landmarks como constante de construção já está no
  R43-L2-1 [ ] acima.** Fonte: R44-OLHOS.md OL-9 (fábrica
  `13bbc0`: `node+0x158 = 0x44`, `node+0x1a8 = 3`,
  `node+0x1ac/0x1ad = 0`).
- [ ] R44-OL-9 — Um nó de efeito com campos comuns inicializados
  no ctor da base (nome, flags, um float de defeito) é o desenho
  a copiar: os nossos nós devem nascer válidos, com defaults, sem
  precisarem de um `init()` separado para os campos comuns.
  Fonte: R44-OLHOS.md OL-10 (ctor da base `121610`: `+0x10 =
  0x100`, `+0x14 = 30.0f`, `+0xf0 = 1.0f`, `+0x120 = 7`,
  `+0x128 = 8`).
- [ ] R44-OL-10 — A lição é de higiene: um flag que todos os
  setters limpam mas ninguém lê é um cheiro — no nosso programa,
  cada flag escrita deve ter um leitor conhecido, ou deve ser
  removida. Não copiar este padrão às cegas. Fonte: R44-OLHOS.md
  OL-11 (flag `+0x10` do nó: DESCONHECIDO, estreitado; todos os
  setters limpam o byte baixo; nenhum leitor encontrado no
  caminho do GazeWarp).
- [ ] R44-OL-11 — Clampar no setter (nunca guardar valores
  inválidos), marcar dirty, e usar um sentinela (NaN) para "não
  especificado → defeito" — copiar este molde para o nosso
  setter de sensibilidade. **PARCIAL — a flag sujo já está no
  R41-O1 [ ] e o `-1` = defeito já está no R43-OL-4 [ ] acima;
  falta só o sentinela NaN para floats.** Fonte: R44-OLHOS.md
  OL-12 (setter `13cd00`; **C319, R45: o setter `13cd50` e o
  `0x16a1f0` são do Vignette, não do GazeWarp — o GazeWarp não
  tem parâmetros de "offset do olhar"; o "molde do segundo
  setter" foi removido desta linha na síntese da R45**).
- [ ] R44-OL-12 — Para o nosso programa: separar catálogo
  (nomes/descrições, embutido) de pesos (ficheiros,
  descarregáveis); localizar modelos por scan de directório com
  extensão fixa; erro distinto para "modelo em falta" vs "modelo
  corrompido" vs "modelo incompatível" (com códigos distintos).
  Fonte: R44-OLHOS.md OL-13 (catálogo: `nvbcast_ar_gw` — "Face
  Gaze Warp Models", código `0x71`; scan de directório +
  `.trtpkg`; falta → `0xffffe2ac`) + OL-7 (código de erro
  específico e documentado, não genérico).
- Nota (OL-14/OL-15, **sem acção nova**): OL-14 (D-OLHOS-6/7:
  índices iBUG dentro do modelo e pesos/arquitectura/oclusão/
  ms-no-Xeon — sem avanço atacável; o nome exacto do pacote é
  `nvbcast_ar_gw`) não traz tradução própria. OL-15 é o resumo
  de arquitectura — host fino (recursos + parâmetros +
  fronteiras) com motor de olhos separado — já coberto pelos
  R44-OL-1…R44-OL-12 acima. Correções C-R43-1…C-R43-6 (OL-9,
  GetObject, stub 36, CreatePreview, contagem do carregador) são
  para o coordenador, não geram entradas.

## Traduções CPU (Rodada 45 — L7, L8, LISTA, OLHOS)

Fonte: `R45-L7.md` (L7-1…L7-21), `R45-L8.md` (L8-1…L8-18),
`R45-LISTA.md` (LI-1…LI-48), `R45-OLHOS.md` (OL-1…OL-12), em
`~/workspace/nvidia-broadcast/rodada45/`. Cada tradução marcada
"Tradução CPU" nas 4 frentes virou uma entrada `[ ]` — excepto as
que já existiam no checklist, marcadas "por referência" no fim de
cada grupo (não duplicadas), e as entradas parciais, que trazem
só o que falta e citam o item existente. As frentes não editam
mestres: as correcções C-L8-A…D (L8), C-R44-a…f (OLHOS) e as
correcções da LISTA são propostas para o coordenador e estão
registadas como notas, não aplicadas — nenhuma linha existente
foi reescrita por esta frente.

**L7 — para onde vai a saída (R45-L7.md):**

- [ ] R45-L7-1 — No nosso programa não há proxy nenhum na
  saída — o instalador e o caminho de vídeo são dois mundos
  separados; não inventar um "proxy de saída". Fonte: R45-L7.md
  L7-1 (`NVPrxy64.dll`: uma só exportação, `ProxyW`; strings do
  instalador NVI2; zero referências no Core e no filtro).
- [ ] R45-L7-2 — A nossa saída segue o mesmo desenho: motor →
  memória partilhada → OBS Virtual Camera lê; nunca ligar o
  motor directamente ao DirectShow. Fonte: R45-L7.md L7-2 (zero
  ocorrências de `VirtualCamera`/`OBS`/`DirectShow`/`IBaseFilter`
  no Core; família completa de strings do produtor SHM).
- [ ] R45-L7-3 — No nosso programa, a saída também deve ter um
  `tipo` (vídeo) e um `destino` (câmara virtual / ficheiro /
  pré-visualização) como dois campos, com uma fábrica — a
  pré-visualização não é a câmara virtual. Fonte: R45-L7.md L7-3
  (fábrica `0x20bcf0`: `(tipo, subtipo)`; `(2,1)` → VideoVirtual
  Device; 6 classes de ponte, RTTI).
- [ ] R45-L7-4 — A nossa ponte também nasce na resolução máxima
  e desce por retarget; e tem um quadro em branco pré-alocado
  para o arranque — nunca empurrar um buffer por inicializar.
  Fonte: R45-L7.md L7-4 (`0x72600`: 3840×2160 por omissão;
  piscina de quadro em branco `(bpp>>3) * 3840×2160`, a zeros).
- [ ] R45-L7-5 — A nossa câmara virtual também só aceita uma
  tabela fechada de resoluções (a mesma lista de 12, de 640×360
  a 3840×2160) e só existe uma instância — validar na criação,
  não por quadro. Fonte: R45-L7.md L7-5 (`0x20c050`: tabela
  estática de 12 pares em `0x180264d40`; fora da tabela → -0x25d;
  `0x20a860`: no máximo UMA ponte de vídeo virtual, 2 de áudio).
- [ ] R45-L7-6 — Os nomes dos nossos mapeamentos também devem
  ser um fixo (rendez-vous) + aleatórios por processo; e o
  construtor limpa órfãos — nunca confiar que o SHM anterior
  morreu limpo. Fonte: R45-L7.md L7-6 (ctor `0x20f160`: GUID
  fixo `9279cdca-3ce4-4cd3-a35a-78685ddff715` + 3 nomes por
  BCrypt; 3 mutexes; anel de 3 slots; `"Removing Shared Memory
  at Construction"`).
- [ ] R45-L7-7 — O nosso produtor também deve publicar os nomes
  dos mapeamentos dentro do próprio conf (o consumidor lê o conf
  pelo nome fixo e descobre os outros nomes lá) — nunca hardcodar
  4 nomes fixos. **PARCIAL na frente — a derivação exacta dos
  nomes (template 23-hex + parte aleatória) fica aberta (D-L7-2);
  a tradução (publicar os nomes no conf) é fechada.** Fonte:
  R45-L7.md L7-7 (`0x211200`: 4 mapeamentos; conf 0x18d8 B com
  magia `0x7a28635c`; 3 nomes de 36 B publicados no conf em
  `+0x310c/+0x312c/+0x3154`).
- [ ] R45-L7-8 — A nossa validade também deve ser um flag no conf
  partilhado (produtor escreve, consumidor lê) — nunca um bool
  local ao produtor que o consumidor não vê. Fonte: R45-L7.md
  L7-8 (PushFrame `0x20c5a0`: validade `conf+0x18c4 == 1`;
  `SetValidity` `0x20b960`; `"Video source device is in use.
  Invalidating video output SHM data validity"`).
- [ ] R45-L7-9 — O nosso anel também deve ser de 3 slots com
  seqlock ímpar/par por slot e o índice corrente no conf — é
  isto (e não um mutex entre processos) que mantém o caminho por
  quadro barato. Fonte: R45-L7.md L7-9 (`0x213b80`: índice
  `(i+1) % 3`; seq ímpar = "a escrever", par = "pronto";
  `conf+0x18c0` = slot corrente).
- [ ] R45-L7-10 — O nosso conf também deve ter checksum e ser
  republicado inteiro quando a geometria muda; o consumidor
  valida o checksum antes de usar a geometria nova. Fonte:
  R45-L7.md L7-10 (`0x2139c0`: copia os 6 dwords de geometria,
  a lista de resoluções e o checksum; `memcpy(conf, +0x18c0,
  0x18d8)`).
- [ ] R45-L7-11 — O nosso funil também deve ter um só ponto de
  saída por quadro (`empurrar_quadro()`), com fail-open (grafo
  indisponível → quadro cru, nunca nada) e a composição PIP
  antes do empurrão — nunca dois empurrões por quadro. O
  fail-open tem de ser visível (log/contador), não silencioso —
  ver **R42-O1 [ ]**. Fonte: R45-L7.md L7-11 (handler `0x3d0d0`:
  oferta ao grafo `0x79e80` → fila `0x115300`; -4 = fail-open;
  PIP `0x398f0` "output-push"; funil `0x3cb80`).
- [ ] R45-L7-12 — O nosso empurrão também deve validar
  `(bpp/8)*w*h == tamanho` antes de escrever no SHM e empurrar
  o branco quando não bate; e ter as duas rotas (directa e
  ritmada) atrás de um só funil. Fonte: R45-L7.md L7-12
  (`0x72930`: valida o tamanho, senão `0x72830` empurra o branco;
  `0x20b800` → gestor `0x20add0` → vtable+0x10 PushFrame; modo
  `0x72d70`).
- [ ] R45-L7-13 — A nossa bomba também deve ser uma thread
  própria com período fixo, fila com descarte do mais antigo, e
  `timeBeginPeriod(1)` no Windows — a captura produz, o Pacer
  ritma, a ponte empurra. É isto que responde à pergunta (69):
  não há um "pump" único — há a fila do grafo + o Pacer + o
  PushFrame. Fonte: R45-L7.md L7-13 (Pacer `0x92f80/0x93880/
  0x93280/0x93bb0`: `period_ns = den*1e9/num`; tecto de fila 300
  ms; fila cheia → descarta o mais antigo; `timeBeginPeriod(1)`).
- [ ] R45-L7-14 — O nosso programa deve ter o passo explícito
  "descarregar o destino do grafo para o buffer de saída"
  documentado como um passo próprio, não escondido dentro do Run
  do grafo. **PARCIAL — o `frame_destino` em si já está no
  R44-L5-17 [ ] acima; falta só o passo explícito de descarga
  (o leitor dos pixels de `config+0x60` é DESCONHECIDO, D-L7-1).**
  Fonte: R45-L7.md L7-14 (só `0x14cad0`/`0x149c80`/`0x143cc0`
  tocam em `+0x60`; nenhum leitor de pixels identificado).
- [ ] R45-L7-15 — O nosso consumidor também deve validar tudo
  antes de copiar (bpp, slot 0..2, seqlock antes/depois,
  tamanho) e copiar linha a linha — nunca um `memcpy` único
  sobre um `stride` que não controlamos. Fonte: R45-L7.md L7-15
  (`CopyFromSharedSurface` `0x159a0`: `conf+0x2c == 0x20`
  (32 bpp); slot em `conf+0x18c0` 0..2; seqlock
  `conf+0x18c8 + slot*4` antes e depois; `memcpy` por linha
  `w*4` B).
- [ ] R45-L7-16 — A nossa câmara virtual também deve anunciar a
  lista de resoluções do conf e servir 32 bpp sem converter no
  consumidor; as conversões (BGRA↔RGBA, flip) vivem no motor,
  antes do SHM. **PARCIAL na frente — o `FillBuffer` exacto e a
  vtable do `RTXVirtualCameraStream` + media type anunciado
  ficam abertos (D-L7-5).** Fonte: R45-L7.md L7-16 (filtro
  DirectShow: só COM padrão; `RTXVirtualCameraStream`; strings
  `GetFrameRateList` / `"Ignoring out-of-range output frame rate
  from core: "`; conversão BGRA→RGBA `0x95210` a montante).
- [ ] R45-L7-17 — O nosso programa pode ter o mesmo contador
  "quantas aplicações estão a ler a câmara" no conf; não é
  preciso para o quadro sair, mas é preciso para a telemetria e
  para saber quando ninguém está a ver. **PARCIAL — o layout do
  bloco do tracker e o protocolo de registo ficam abertos
  (D-L7-4).** Fonte: R45-L7.md L7-17 (VDC App Tracker: 4.º
  mapeamento; thread `0x212ce0`; strings espelho no consumidor;
  `camVirtualDeviceConsumptionFPS`).
- [ ] R45-L7-18 — O nosso caminho quente também deve ter no
  máximo 2 cópias e zero conversões de formato por quadro — a
  conversão (se for precisa) faz-se uma vez, no motor, antes do
  SHM. Fonte: R45-L7.md L7-18 (síntese: 2 cópias — produtor→SHM,
  SHM→amostra — + a cópia do Pacer na rota ritmada; nenhuma
  conversão no caminho quente).
- [ ] R45-L7-19 — O nosso programa também deve ter os três
  andares separados (captura → grafo → saída ritmada) com filas
  entre eles — nunca um loop único que corre tudo por quadro.
  Fonte: R45-L7.md L7-19 (pergunta (69) RESOLVIDA como negativa
  estrutural: callback → fila do grafo → Pacer → PushFrame).
- [ ] R45-L7-20 — O nosso Denoising também deve ter o corredor
  por quadro com realocação preguiçosa da entrada do modelo só
  quando o descritor muda. **PARCIAL — a ordem exacta dos nós na
  cadeia por quadro e o chamador vtable do `0x164300` ficam
  abertos (D-L7-6).** Fonte: R45-L7.md L7-20 (`0x164300`:
  `NvVFX SetImage(SrcImage0/DstImage0)` + `Run` sob
  `NBXStreamCaptureMutex`; `0x1654b0` realoca por quadro quando o
  descritor muda).
- [ ] R45-L7-21 — A nossa mudança de resolução também deve ser
  só uma actualização de modo + um quadro em branco +
  republicação do conf — nunca recriar a ponte ou o SHM por uma
  mudança de resolução. Fonte: R45-L7.md L7-21 (modo SingleShm
  `0x72d70`: actualiza formato/largura/altura/fps + lista de
  resoluções; geometria mudou → `0x72830` empurra o branco e o
  conf republica-se no próximo quadro).

**L8 — o que o programador deixou para o modelo decidir (R45-L8.md):**

- [ ] R45-L8-1 — O nosso motor não precisa de um `Get*` — mas o
  nosso **efeito é nosso**, por isso o canal de leitura existe de
  borla: o nosso programa pode (e deve) expor os landmarks, o
  vector de olhar e a pose como dados legíveis, para depuração e
  para a UI. Não copiar o "write-only" — copiar só a separação
  (o motor fala com o efeito por parâmetros nomeados, não por
  campos internos). Fonte: R45-L8.md L8-1 (13 entry points NvAR,
  zero `Get*` — só `NvAR_GetVersion`; censo de chamadas por
  thunk: SetU32 6, SetS32 2, SetObject 5, SetString 2,
  SetCudaStream 2, SetF32Array 2, Load 3, Run 2).
- [ ] R45-L8-2 — No nosso `setup_efeito()`: a mesma tabela de
  severidade — criar, directório, stream, landmarks/geometria,
  Load e buffers de saída abortam com erro; sensibilidade e
  vaguear só se registam e continua-se com o defeito. E a ordem
  é fixa: recurso → modo → geometria → comportamento → Load →
  saídas. **PARCIAL — a ordem fixa e o "um falhar aborta os
  restantes" já estão no R44-L6-6 [ ] e a assimetria
  abortar-vs-continuar no R44-OL-7 [ ] acima; falta só a tabela
  exacta (quem é fatal e quem é log-and-continue) e a posição
  do Load e do registo das saídas.** Fonte: R45-L8.md L8-2
  (setup `1672a0`: 9 Sets + Load + 3 registos de saída, com a
  severidade de cada um, verificada instrução a instrução).
- [ ] R45-L8-3 — O nosso `processar_quadro()` tem a mesma forma:
  guardas (handle, buffers) → entregar imagem + dimensões →
  reaplicar só o que mudou (dirty) → correr → libertar. Um lock
  com timeout que falha regista-se e não pára o quadro. E a
  reaplicação falhada de um parâmetro vivo limpa o dirty na
  mesma (não se retenta no quadro seguinte — o valor antigo
  fica). **PARCIAL — o Run magro + dirty flag já está no R41-O1
  [ ] e o mutex de 5 s com timeout no R44-L5-19 [ ] acima; falta
  só a forma exacta (guardas com -1/-15, a sequência, o
  limpar-dirty-mesmo-ao-falhar).** Fonte: R45-L8.md L8-3 (Run
  `168a60`: guardas, `SetObject` Input/Output_Image, `SetS32`
  Input_Width/Height lidos do `NvCVImage`,
  `WaitForSingleObject(NBXStreamCaptureMutex, 5000)` best-effort,
  dirty só da sensibilidade, `NvAR_Run`).
- [ ] R45-L8-4 — O nosso efeito deve ter as mesmas três classes
  com a mesma fronteira: parâmetros de Load (directório,
  landmarks, vaguear — só valem na reconstrução), parâmetros de
  quadro (imagem + dimensões), e parâmetros vivos com dirty flag
  (sensibilidade — e só ela, até prova em contrário). O vaguear
  é de Load no nosso programa também. **PARCIAL — a documentação
  a quente vs. setup já está no R41-O9 [ ] e a distinção
  Load-vs-vivo no R44-L6-6 [ ] acima; falta só a taxonomia das
  três classes e o censo do que nunca é enviado em lado nenhum
  (região dos olhos, deslocamento, fade, matriz, pose, índices
  iBUG, limiar de detecção, oclusão/iluminação).** Fonte:
  R45-L8.md L8-4 (censo completo das 15 strings de parâmetros:
  cada uma com os seus sítios exactos).
- [ ] R45-L8-5 — No nosso programa, estes três valores **não são
  telemetria morta — são o produto**: o vector de olhar, a
  translação da cabeça e a direcção do olhar são dados que o
  nosso efeito calcula e o nosso motor lê (para depuração, para
  a UI, para decidir o fade). Registar um buffer de saída sem
  leitor é um bug de desenho a não copiar. No nosso programa,
  cada saída registada tem um leitor conhecido ou não existe.
  Tamanhos exactos: vector de olhar `float[2]`, translação da
  cabeça `float[3]`, direcção do olhar `float[3]` inline (12 B).
  Fonte: R45-L8.md L8-5 + L8-13 (3 buffers registados no setup e
  nunca lidos no Core; `0x166ce0` só 2 resizes: vectores
  `node+0x160 ← 2` e `node+0x178 ← 3`; `node+0x190..0x1a8` posto
  a zero à mão).
- [ ] R45-L8-6 — Cada item do inventário do fechado é um módulo
  que temos de **reimplementar nós próprios**: detecção +
  landmarks (MediaPipe, já no nosso), pose, recorte do patch,
  regeneração/deslocamento, fade, normalização, vaguear. Nada
  disto é "parametrizável" — é código nosso, não um número que se
  passe ao motor. **O fade e a normalização como nossos já estão
  no R43-OL-6 [ ] acima.** Fonte: R45-L8.md L8-6 (inventário por
  eliminação: 68 landmarks, pose 6DOF, patch 256×64, regeneração
  pelo decoder, fade, matriz de normalização, o que o look-away
  faz, pesos/arquitectura, o que o `Load` valida).
- [ ] R45-L8-7 — O nosso programa tem a mesma divisão em dois
  efeitos (detecção/caixa → correcção do olhar), mas com uma
  diferença: no nosso, a caixa e os landmarks vêm do mesmo
  MediaPipe — não precisamos de dois modelos separados para as
  duas metades. Fonte: R45-L8.md L8-7 (FaceTrack: setup
  `0x15f260`, Run `0x15fe90`; `Temporal = 1`; `Output_Bounding
  Boxes` 16 B; sem rosto, usa o centro do quadro ou a caixa
  anterior; `NvAR_Run` tem exactamente 2 chamadores no Core).
- [ ] R45-L8-8 — O nosso programa separa da mesma forma: um
  catálogo embutido (nomes + descrições dos nossos modelos
  MediaPipe) e os pesos como ficheiros (`.tflite`, já no nosso
  repo, re-descarregáveis do Google). O nosso catálogo não
  precisa do código 0x71 — precisa do nome do ficheiro e da
  versão. **PARCIAL — separar catálogo de pesos, com scan e
  erros distintos, já está no R44-OL-12 [ ] acima; falta só o
  conteúdo do catálogo (5 nomes/descrições) e que o 0x71 é o
  código da família, não um identificador por modelo.** Fonte:
  R45-L8.md L8-8 (catálogo `0x130ad0`: `nvbcast_vfx_gs`,
  `nvbcast_ar_fd`, `nvbcast_vfx_lld`, `nvbcast_ar_gw`,
  `nvbcast_vfx_rl` — todos código `0x71`).
- [ ] R45-L8-9 — Localizar os nossos modelos da mesma forma
  (scan do directório + extensão `.tflite` + substring do nome,
  primeiro match) — mas com uma melhoria que o original não tem:
  se houver mais do que um match, preferir o de versão mais
  recente em vez do primeiro da ordem do sistema de ficheiros.
  E filtrar por nome só quando o directório pode ter mais do que
  um candidato (ver **R45-OL-9 [ ]** abaixo). **PARCIAL — o scan
  com extensão fixa já está no R44-OL-12 [ ] acima; falta só a
  melhoria (versão mais recente) e a regra do filtro.** Fonte:
  R45-L8.md L8-9 + R45-OLHOS.md OL-9 (scan `0x10efb0`:
  extensão `.trtpkg` + substring, primeiro match; strings
  `studio_voice` / `studio_voice_mic_profiles_48k` / vazia).
- [ ] R45-L8-10 — O nosso programa deve ter o mesmo erro
  distinto para "modelo em falta" (com o directório onde
  procurou) — e, ao contrário do original, pode ter o que o
  original não tem: os nossos modelos são públicos e
  re-descarregáveis, por isso o erro pode vir acompanhado do
  comando exacto para os repor. **PARCIAL — o erro distinto para
  "modelo em falta" vs "corrompido" vs "incompatível" já está no
  R44-OL-12 [ ] e o falhar-explicitamente no R44-LI-13 [ ]
  acima; falta só o directório na mensagem e o comando de
  reposição.** Fonte: R45-L8.md L8-10 (actualizador `0x111240`:
  scan NULL → log `"TRTpkg is missing from the " + directório`
  + `return 0xffffe2ac`; sem retry, sem fallback).
- [ ] R45-L8-12 — No nosso programa, o directório do modelo
  vazio significa "usa o defeito" — não precisamos de uma flag
  separada. O nosso `setup_efeito()` deve saltar o envio do
  directório quando ele está vazio, exactamente como aqui.
  Fonte: R45-L8.md L8-12 (C-L8-A, proposta para o coordenador:
  o gate é o `_Mysize` da `std::string ModelDir`, não "ainda não
  configurado"; vazio → salta o `SetString`).
- [ ] R45-L8-13 — No nosso programa: o vector de olhar é
  `float[2]`, a translação da cabeça é `float[3]`, a direcção do
  olhar é `float[3]` inline — com estes tamanhos exactos.
  **PARCIAL — os tamanhos já estão no R45-L8-5 [ ] acima; fica
  só a lição metodológica: o descompilador funde chamadas
  adjacentes; o asm é a autoridade.** Fonte: R45-L8.md L8-13
  (C-L8-B, proposta para o coordenador: só 2 chamadas `0x166ce0`
  no setup; o `0xc` é o tamanho do `SetObject` seguinte).
- [ ] R45-L8-16 — O nosso programa deve ter um marcador por
  efeito com a mesma semântica ("parâmetros mudaram desde a
  última corrida") e um leitor conhecido — não um flag que só se
  escreve. No nosso caso, o dirty da sensibilidade (`+0x1ac`) já
  faz esse papel para o olhar; não precisamos de um segundo
  flag. **PARCIAL — a higiene "cada flag escrita tem de ter um
  leitor conhecido, ou deve ser removida" já está no R44-OL-11
  [ ] acima; falta só a semântica do latch e o leitor
  encontrado (o Run do Vignette). Conflito decidido na síntese
  (C319): a L8 vence — o leitor é o Run do Vignette — ver nota
  no fim do grupo L8.** Fonte: R45-L8.md L8-16
  + R45-OLHOS.md OL-11 (flag `+0x10`: setters limpam-na; o Run
  lê-na e põe-na a 1; byte `+0x11` = 1 constante desde o ctor).
- [ ] R45-L8-17 — O nosso `processar_quadro()` deve ser um
  corredor com a mesma disciplina: nenhuma decisão de
  parâmetros por quadro, só a reaplicação do que mudou (dirty)
  e a corrida. Se um parâmetro precisa de ser decidido por
  quadro, é porque pertence ao efeito, não ao motor.
  **PARCIAL — a forma do corredor já está no R45-L8-3 [ ]
  acima; falta só a regra "decisão por quadro = pertence ao
  efeito".** Fonte: R45-L8.md L8-17 (o Run nunca reaplica o
  look-away, nunca muda landmarks/`UseCudaGraph`/`ModelDir`/
  buffers de saída, nunca lê os 3 buffers; o único estado que o
  Run escreve no nó é o dirty da sensibilidade).
- [ ] R45-L8-18 — Esta tabela é a lista de trabalho da
  transfusion para o olhar: o que é "parametrizar" copia-se em
  dias; o que é "reimplementar" é o projecto. A maior fatia —
  patch, regeneração, fade, normalização, vaguear — é código
  nosso que não existe em lado nenhum do mapa do host, porque
  vive dentro do modelo. É aí que está o trabalho. Fonte:
  R45-L8.md L8-18 (tabela: pesos → `.tflite`; `NvAR_Create` →
  fábrica com defaults; setup → `setup_efeito()`; landmarks →
  MediaPipe 468; pose → `solvePnP` + normalização; patch →
  recorte + deslocamento/warp ou overlay; fade → nossos
  limiares; sensibilidade → mesmo parâmetro/clamp/dirty;
  look-away → mesmo interruptor, parâmetro de Load; buffers →
  mesmos 3, com leitores; Run → `processar_quadro()`; grafo →
  nosso grafo linear; catálogo/scan/erro → nossos modelos).
- Por referência (L8, **sem entrada nova**): L8-11 — a tabela
  host-vs-modelo é o mapa da transfusion — **já está no
  R45-L8-18 [ ] acima**. L8-14 — um número de landmarks recusado
  aborta o setup — **já existe no R43-L2-3 [ ] acima** (a R44
  OL-8 dizia "continua"; C-L8-C corrige: aborta — proposta para
  o coordenador, não aplicada aqui).
- Nota (L8-15, C-L8-D, **correcção APLICADA na síntese da R45
  — C319**): o setter `0x13cd50` e o helper `0x16a1f0`
  ("offset do olhar") pertencem ao **Vignette** (vtable
  `0x180247950`: `+0x18 = 0x13cd50`, `+0x30 = 0x16a1f0`; nó
  `0x358` B), não ao GazeWarp (vtable `0x1802478c0`:
  `+0x18 = 0x13cd00`, `+0x30 = 0x168a60`; nó `0x1b0` B). O
  GazeWarp não tem parâmetros de "offset do olhar" — o nosso
  efeito não precisa desse parâmetro. Consequência APLICADA na
  síntese: o R44-OL-11 [ ] acima foi corrigido — o "molde do
  segundo setter" foi removido; fica só o sentinela NaN para
  floats (C319).
- Nota (conflito L8-16 vs OL-11, **DECIDIDO na síntese da R45
  — C319, a L8 vence**): a frente OLHOS (OL-11) escreve "O Run
  do GazeWarp `0x16a1f0`" como o leitor da flag `+0x10`; a
  frente L8 (L8-15, por vtable) prova que `0x16a1f0` é o Run do
  **Vignette** e o Run do GazeWarp é `0x168a60` — que nunca toca
  em `+0x10`. O leitor da flag no nó GazeWarp continua sem
  prova; a OL-11 atribuía ao efeito errado. O R45-L8-16 [ ]
  acima usa a semântica do latch (que não depende do efeito).

**LISTA — listagem da R44 §6 + §0(f) (R45-LISTA.md):**

- [ ] R45-LI-7 — No nosso processador de ficheiros, copiar os 5
  limites: execução única, validação de caminhos, validação por
  efeito com defaults, portões de capacidade (no nosso: CPU/RAM
  em vez de geração de GPU), e o offload do carregamento de
  modelos para thread de fundo. Fonte: R45-LISTA.md LI-7
  (`0x39f20`: uma só execução concorrente; validação de
  caminhos; validação de parâmetros por efeito; portões VSR
  (Ampere+) / frame-gen (Ada+); offload para thread de fundo).
- [ ] R45-LI-15 — No nosso, enumerar câmaras por MediaFoundation
  (não DirectShow): `MFEnumDeviceSources` com o atributo VIDCAP,
  activar por `IMFActivate`, ler os media types nativos; marcar
  `" (Unsupported)"` o dispositivo cuja enumeração de modos
  falhe — é o desenho a copiar. **CORRECÇÃO APLICADA na síntese
  (C328): o R44-L4-2 [ ] acima foi corrigido para
  MediaFoundation; a LI-15 prova que o Core importa MF
  (`MFEnumDeviceSources`, `MFCreateSourceReaderFromMediaSource`,
  zero imports DirectShow).**
  Fonte: R45-LISTA.md LI-15 (thunk `0x21626f`; GUIDs VIDCAP
  lidos dos bytes; `0x1eb750` enumera, `0x207d00` abre por
  índice/nome). **CORRECÇÃO (C329, R46): MF primeiro, com retry
  DirectShow (`0x1e9b40`) quando a MF falha — "não DirectShow"
  estava incompleto.**
- [ ] R45-LI-16 — Os nossos presets de resolução usam os mesmos
  4 rótulos (e os mesmos 30 fps). **PARCIAL — os 5 presets da UI
  todos a 30 fps e o 1920×1080@30 por omissão já estão no
  R44-L4-1 [ ] acima; faltam só os 4 rótulos exactos.**
  Fonte: R45-LISTA.md LI-16 (bundle JS descodificado:
  `JS[0x2c4]` = `"1920x1080 @30fps"`, `JS[0x2a5f]` =
  `"1280x720 @30fps"`, `JS[0x8f4]` = `"960x540 @30fps"`,
  `JS[0xac9]` = `"640x480 @30fps"`).
- [ ] R45-LI-17 — A nossa struct da chave 36 leva os mesmos 16
  bytes finais a zero (padding inicializado, não campo).
  **PARCIAL — a struct do pedido já está no R44-L4-4 [ ]
  acima; faltam só os 16 bytes finais a zero.** Fonte:
  R45-LISTA.md LI-17 (caso 7 do `.node` `0x57110`: prólogo
  `xorps` + `movdqa` de 16 zeros em `+0x40..+0x4f` antes do
  dispatch; zero leituras de `+0x40+` no caso 36 do Core).
- [ ] R45-LI-18 — O nosso canal UI→Core usa o mesmo desenho: um
  wrapper fino `(evento, payload)` →
  `updateUIData(evento, 'camera', payload, true[, false])`, com
  o 5.º argumento `false` quando a câmara não está activa.
  Fonte: R45-LISTA.md LI-18 (`_0x11ec74` no bundle JS: wrapper
  local, não índice de tabela; `CoreCommApi.updateUIData`;
  condição "câmara activa/seleccionada"; 10 sítios de chamada).
- [ ] R45-LI-19 — Os nossos virtuais não implementados usam os
  mesmos defaults dos stubs dele: 0 / −1 / false. Fonte:
  R45-LISTA.md LI-19 (vtable do nó `0x180244b08`, 14 slots:
  `0xfec0` devolve 0 (7 slots), `0x11c10` devolve −1 (2 slots),
  `0x11030` devolve false (slot 10 do VSR); nomes C++ sem
  símbolos — só os comportamentos se traduzem).
- [ ] R45-LI-20 — O nosso nó terminal deve receber o par
  (descritor-alvo, descritor-48) como o Core faz, com alocação
  preguiçosa (0x1068 B + ctor) quando o ponteiro é nulo.
  Fonte: R45-LISTA.md LI-20 (`+0x58` é um ponteiro, lido com
  null-check; se nulo, aloca 0x1068 B + ctor `0x13ee20`; o nó
  terminal recebe `(+0x58, +0x60)` em `0x146450`/`0x149230`).
- [ ] R45-LI-21 — O nosso equivalente é "verifica o erro pendente
  registado; senão sincroniza o stream e regista o erro se
  houver" — com o registo global thread-safe (capacidade 0x40,
  índice −1 inicial). Fonte: R45-LISTA.md LI-21 (`0x19f290`:
  erro pendente se registado, senão `cuStreamSynchronize`;
  registo via `0x1b2660`/`0x1b2650`, `+0x80`).
- [ ] R45-LI-24 — O nosso log usa o mesmo formato com larguras
  fixas: módulo 7 chars com padding de espaços, nível 8 chars
  (`[ERR]` + 2 espaços + `[`), tag, `"] "`, mensagem,
  `" (" + erro + ")"`. Fonte: R45-LISTA.md LI-24 (bytes lidos
  do ficheiro: `"[ERR]  ["` 8 B, `"[NM]   "` 7 B, `"] "` 2 B;
  helper `0x13570`; tabela de níveis `"[INFO]"/"[WARN]"/
  "[ERR]"/"[FATL]"`).
- [ ] R45-LI-25 — O nosso push-frame tem o mesmo desenho: o frame
  de fundo vai por um caminho separado (com buffer em cache e
  re-push quando a reconfiguração falha) e a init "Full" do
  stream de fundo só corre nesse ramo. Fonte: R45-LISTA.md LI-25
  (PushFrame `0x12b070` → ctor de presets `0x12b5b0` → init Full
  do background stream `0x126390`; `param_7==1` = frame de fundo
  em cache).
- [ ] R45-LI-27 — O nosso loader lazy de funções do SDK segue o
  mesmo desenho (cache do ponteiro + init thread-safe + erro −11
  se o export faltar); o `SetDllDirectoryW` antes do load é o
  pormenor a copiar. **PARCIAL — o loader em cascata com
  `SetDllDirectoryW` antes do load já está no R44-LI-11 [ ] e
  a resolução em runtime com tabela de versões no R43-OL-1 [ ]
  acima; falta só o desenho lazy (cache + init thread-safe +
  −11).** Fonte: R45-LISTA.md LI-27 (`0x154f60` = loader lazy
  de `NvAR_CudaStreamDestroy`; `0x154740` loader da DLL nvAR).
- [ ] R45-LI-28 — O nosso toggle também não precisa de string
  "lookAway": o efeito é identificado por nome (`eye_contact`)
  e o estado por `enabled`; o lookaway é um byte do payload
  interno, não um parâmetro da UI. **PARCIAL — um só toggle, sem
  toggle separado de lookaway na UI, já está no R44-L6-1 [ ]
  acima; falta só o lado JS (registo `eyeContact` com publicId
  `eye_contact`, sem array `params`; nenhuma string `lookAway`
  no bundle).** Fonte: R45-LISTA.md LI-28 (bundle JS: registo
  do efeito; `getEffectUpdateEvent` → `CORE_EVENT_EFFECT_UPDATE`
  / `MULTIPLE_EFFECT_UPDATE`).
- [ ] R45-LI-29 — No nosso, o payload do toggle leva `[enable,
  lookaway]` com lookaway = 1 (o valor do caminho SetUint32, já
  provado); o 8 da leitura R40-AU não está confirmado nem
  refutado — e não muda o comportamento (≠ 0 = on).
  **PARCIAL — o toggle único e o lookaway=1 pelo caminho do
  toggle já estão no R44-L6-1 [ ] acima; falta só a forma do
  payload e o estado do 8.** Fonte: R45-LISTA.md LI-29 (Core
  `0x5b170` caso 8: `payload[0]` Enable, `payload[1]` lookaway;
  JS não envia lookaway — é constante do `.node`; caso 8 do
  `.node` é índice de microfone, não o toggle).
- [ ] R45-LI-30 — O nosso arranque também aplica o mapa completo
  de efeitos de uma vez (bulk), não efeito a efeito; o default
  de arranque fica explícito no nosso config (não encriptado).
  Fonte: R45-LISTA.md LI-30 (arranque usa o caminho bulk:
  `CORE_EVENT_MULTIPLE_EFFECT_UPDATE` → `.node` caso 4 →
  Core `0x8d200`; o default vive no `global_config.bin`
  encriptado — DESCONHECIDO).
- [ ] R45-LI-32 — O nosso setup segue o mesmo desenho: zeroing
  de região inteira antes de copiar os presets (48 B por bloco),
  e os presets por efeito são independentes (QualityLevel 21 +
  Strength 0.5 cada). Fonte: R45-LISTA.md LI-32 (as 10 escritas
  em `rbp+0x1c90` estão todas em `0x88c80`, não em `0x8d200`;
  5 zeroings + 5 cópias de 48 B; 9 blocos independentes de
  preset por efeito em `0x8f610`).
- [ ] R45-LI-34 — O nosso processador de ficheiros copia esta
  semântica: validação de caminhos, execução única, parse por
  efeito com defaults e logs de id, portões de capacidade (CPU
  no nosso caso), passthrough do pipeline live, e offload do
  carregamento de modelos para thread de fundo. **PARCIAL — os
  5 limites já estão no R45-LI-7 [ ] acima; faltam só os logs de
  id por efeito e o passthrough do pipeline live.** Fonte:
  R45-LISTA.md LI-34 (`0x39f20` = ProcessMediaFile, 11.236 B:
  logs por efeito com ids e parâmetros; `"engaging live-pipeline
  passthrough for the offline run"`).
- [ ] R45-LI-36 — O nosso compositor CPU tem de ter a lista de
  operações dos kernels dele: composite, set alpha, alpha mask,
  premultiply/straight, blend DarkenAlpha/Multiply, composite
  over, fast blur, vinheta. Fonte: R45-LISTA.md LI-36 (`.nv_fatb`
  do utilitário OTA: 17 kernels sm_52 de composição/blend de
  fundo; o warm boot corre o caminho de composição, não os
  modelos de IA).
- [ ] R45-LI-38 — O nosso "warm boot" é o equivalente CPU:
  pré-carregar os modelos MediaPipe + correr N frames de
  aquecimento pelo pipeline antes de abrir a câmara virtual, com
  timeout e contador de frames processados — o desenho (mutex +
  condition + contador + callback por frame) é o a copiar.
  **PARCIAL — a ideia do warm boot para o nosso warm-up CPU já
  está no R44-LI-9 [ ] acima; falta só o desenho concreto
  (pré-carregar + N frames + timeout de 60 s + contador).**
  Fonte: R45-LISTA.md LI-38 (warm boot NGX: load do runtime +
  features 7 e 0xd; frame-gen: espera N+1/N+2 frames, timeout
  60 s; contador por callback).
- [ ] R45-LI-39 — O nosso UpdateConfig também não cria o ficheiro
  no seu corpo: abrir-falhar = erro, não criação silenciosa.
  Fonte: R45-LISTA.md LI-39 (`UpdateConfig` `FUN_10008fd2`:
  ifstream abre OK → update + save; não abre → erro, sem
  criação).
- [ ] R45-LI-41 — O desenho "tabela de nomes de DLLs em .data +
  PathAppendW + load por versão" é o padrão de loader a copiar
  para os nossos modelos MediaPipe por versão. **PARCIAL — o
  loader em cascata já está no R44-LI-11 [ ] acima; falta só a
  tabela de nomes + load por versão.** Fonte: R45-LISTA.md LI-41
  (tabela `.data`: `nppig64_11/12.dll`, `nppidei64_11/12.dll` +
  chave de registo morta; loaders `0x170fc0`/`0x171470` por
  versão CUDA).
- [ ] R45-LI-43 — O nosso drain copia o mesmo desenho: os itens
  chegam da UI por nome, e a chave numérica vive num registo —
  nunca um literal no caminho de envio. Fonte: R45-LISTA.md
  LI-43 (drain-A, caso 4 do `.node` `0x57110`: a chave
  `item+0x30` é copiada do registo consultado por nome pelo
  parser `0x51ca0`, nunca escrita com literal).
- [ ] R45-LI-46 — O nosso preset default é QualityLevel 21 +
  Strength 0.5f em todos os blocos por efeito (o 21 é o
  STREAMING_MEDIUM do VFX); o 21 como comprimento de string é
  coincidência, não confundir. **PARCIAL — os valores 21 + 0.5f
  por bloco já estão no R45-LI-32 [ ] acima; falta só o censo
  (35/35 stores classificados) e o aviso do 21-comprimento.**
  Fonte: R45-LISTA.md LI-46 (censo: 82 ocorrências `0x15`, 35
  stores, 35/35 classificados: 29 preset + 5 comprimento-de-
  string + 1 tabela de constantes).
- [ ] R45-LI-47 — O nosso handler de enable/disable de efeito
  copia este desenho: comparar (enable, geometria, qualidade,
  força) com o cache; "already-current" / "deferred" / aplicar /
  restaurar modo nativo em falha — com os mesmos 4 estados de
  log. **PARCIAL — o copiar-e-comparar-antes-de-escrever já está
  no R44-LI-1 [ ] acima; faltam só os 4 estados e a semântica
  do handler.** Fonte: R45-LISTA.md LI-47 (`0x64cc0` = handler
  enableVSR: compara com o cache em `ctx+0xf020`; `"already-
  current"` / `"deferred"` / aplica via `0x88c80` / restaura o
  modo nativo em falha).
- Por referência (LISTA, **sem entrada nova**): LI-31 — os 4
  parâmetros do servidor (0/5/100/250) — **já existem no
  R44-L6-7 [ ] acima** (a LI-31 confirma-os nos docs NIM 1.0.0;
  o padrão do SDK para `enable_lookaway` é 0). LI-33 — o
  descritor de sessão leva formato + qualidade juntos —
  **já existe no R44-LI-4 [ ] acima**. LI-48 — validar a
  qualidade à entrada e recusar valores reservados
  explicitamente — **já existe no R43-L3-2 [ ] acima** (a LI-48
  acrescenta a fonte pública: "Values 5-7, 20 and 22 are
  reserved"; STREAMING_MEDIUM=21, STREAMING_ULTRA=23).
- Nota (LI-31, **para o coordenador**): os docs do AR SDK dão
  `EyeSizeSensitivity` 2–5, os do NIM 2–6 (defeito 3). O nosso
  E5 / R43-OL-4 usa 2–6 — nada foi alterado aqui; fica para a
  síntese decidir se o 2–5 do AR SDK muda alguma coisa.
- Sem tradução CPU (LISTA, **nada inventado**): LI-1 (fps por
  câmara real — A16, fim da fila), LI-2 (membros `+0x18` —
  ABERTO), LI-3 (nomes literais das chaves 60/81/74 —
  DESCONHECIDO, negativo confirmado), LI-4 (classe do objecto
  de `0x19e4f0` — ABERTO), LI-5 (fórmula SASS — BLOQUEADO, sem
  CUDA toolkit), LI-6 (nomes dos 3 IDs NvAPI — DESCONHECIDO,
  privado/NDA; 4.º ID resolvido: `0x150E828` =
  NvAPI_Initialize), LI-8 (qword `+8` da tabela effectId —
  ABERTO), LI-9 (consumidor de stats+0x38 — ABERTO), LI-10/LI-13
  (dword 113 no NGX — BLOQUEADO, falta `nvngx.dll`), LI-11
  (esquema iBUG dentro do efeito — A16), LI-12 (ModelDir default
  — BLOQUEADO, vive em `nvARPose.dll`/NvVFX), LI-14
  (comportamento ao vivo do `Verify_1+` — A16), LI-22 (acessor
  `0x160d20` descartado no commit — nada a copiar), LI-23 (bytes
  do descritor-alvo — ABERTO), LI-26 (vectores do nó — sem mapa),
  LI-37 (`EnableConfigEncryption` = filtro do `.nvi` — o nosso
  não tem camada de config encriptada), LI-42 (erro exacto do
  motor NVI2 — ESTREITADO, falta desmontar NVI2.dll), LI-44
  (consumidor de "APPID" — ESTREITADO; VA corrigida:
  `0x100eca18`, não `0x100ec9d8`), LI-45 (censo RTTI do `.node` —
  ferramenta de inspecção). LI-35 (launcher `nvngx_update.exe` —
  o desenho "um processo filho por feature, com pipe de saída"
  fica registado para um futuro worker externo, sem acção agora)
  e LI-40 (contrato exit-code = contagem, −1000 = sem rede —
  idem) são padrões guardados, não entradas.

**OLHOS — fio contínuo dos olhos (R45-OLHOS.md):**

- [ ] R45-OL-1 — No nosso programa, as três saídas correspondem
  a: vector de olhar (2 floats), translação da cabeça (3 floats)
  e direcção do olhar (3 floats) — três buffers de saída
  alocados **uma vez** no setup e reutilizados por quadro, nunca
  realocados. O erro de registo não pode abortar o arranque:
  logar e continuar é o comportamento certo. O sync por quadro
  é o equivalente ao nosso "esperar que a transferência CPU
  termine antes de ler o resultado". **PARCIAL — os 3 buffers e
  os tamanhos já estão no R45-L8-5 [ ] acima; faltam só o
  "alocar uma vez, nunca realocar", o registo log-and-continue e
  o sync por quadro.** Fonte: R45-OLHOS.md OL-1 (setup: só 2
  resizes `0x166ce0`; registos `SetF32Array`/`SetObject` depois
  do Load; teardown `0x167230`; sync `0x13ce60`).
- [ ] R45-OL-2 — O nosso equivalente é a fila de operações de
  imagem por quadro (resize, conversão, cópia para o buffer de
  saída) com validação do descritor antes de cada operação e um
  contador de operações — falhar cedo com código claro em vez
  de copiar lixo. Fonte: R45-OLHOS.md OL-2 (runner NvCV
  `0x134470`: entradas de 24 B, tipos 2/7, validação estrita do
  descritor, −9 em combinação má, −7 sem kernel; kernels
  `0x156xxx`/`0x157xxx` por identificar — PARCIAL).
- [ ] R45-OL-3 — Três padrões a copiar: (1) getter de capacidade
  por mapa com omissão segura e log quando a chave falta; (2)
  resolvedor máscara→capacidades por potências de 2; (3) getter
  de progresso com código de erro único (−9106) nos dois
  caminhos de falha — um só código para "não há progresso
  válido", em vez de códigos diferentes por caminho. Fonte:
  R45-OLHOS.md OL-3 (handlers 0x1b/0x30/0x35/0x3f/0x4c/0x4e/
  0x4f: tipo de processador por mapa com omissão 1 = GPU;
  resolvedor de máscara `0x74ce0`; progresso com −9106).
- [ ] R45-OL-4 — O padrão é "lista com tecto fixo (50) + count
  no fim, copiada de um vector interno para um buffer de saída
  posto a zero" — o nosso equivalente para expor uma lista
  (codecs, dispositivos, perfis) ao JS sem expor o vector
  interno. Fonte: R45-OLHOS.md OL-4 (handler 0x55: struct de
  1208 B = 50×24 B + count em +1200; vector construído por
  `0x92bc0`; semântica das entradas aberta — PARCIAL).
- [ ] R45-OL-5 — Duas lições. (1) O nosso equivalente da preview
  tem de ter o caminho de erro **testado**: se o backend falhar
  sempre, a UI tem de mostrar "preview indisponível" em vez de
  ficar à espera de um quadro que nunca chega. (2) Separar
  "criar a sessão" (Core) de "criar a janela" (.node): a janela
  só deve existir depois de a sessão existir — exactamente a
  ordem que o `0x86f00` segue. **PARCIAL — registar (log) cada
  falha de criação de preview, não engoli-la, já está no
  R44-OL-5 [ ] acima; faltam só o testar-o-caminho-de-erro e a
  ordem sessão-antes-de-janela.** Fonte: R45-OLHOS.md OL-5
  (cadeia UI → `createNativeMediaPreview` `0x92580` → `0x86f00`
  → SetObject 0x50 → `0x2aec0` → `0xba390` → `0xb9f60` →
  `0xbbe80` → `0xd7770` devolve sempre `0xffffdc70`; a janela
  `NvBroadcastNativeMediaPreview` nunca é criada).
- [ ] R45-OL-6 — O desenho a copiar é a máquina de estados com
  **chave de geração**: cada comando de seek/play carrega a
  geração actual (+0x1a8); se a geração não bater, o comando é
  recusado com −0x28 em vez de aplicado a uma sessão velha. E o
  contador de geração (+0x1c8) incrementa a cada seek — é o que
  torna a chave infalsificável. No nosso programa, isto é o
  "número de série do seek": nunca aplicar um seek atrasado
  depois de um seek novo. Fonte: R45-OLHOS.md OL-6
  (`PreviewVideoSession`: máquina de estados `0xd7090` (types
  4/5/6), seek `0xd9420` (`incq +0x1c8`), stop `0x95e0`;
  campo morto `obj+0x1b0` nunca escrito — só o zero do ctor).
- [ ] R45-OL-7 — Três campos por sessão, com três papéis
  distintos — sequência (monotónico, para "há quadro novo?"),
  limite (para "já chegámos ao fim?") e tempo corrente em
  segundos (para a UI). Nunca misturar os três: o erro clássico
  seria usar a sequência como tempo ou o tempo como sequência —
  aqui estão separados por construção, e o `frameRevision` é a
  sequência, não o tempo. Fonte: R45-OLHOS.md OL-7
  (`session+0x1c8` = struct+0x40, `session+0x1d0` =
  struct+0x48, `session+0x2b0` = struct+0x50 / 1e7; trigger em
  `0x8ed40`; semântica de `+0x258/+0x260` aberta — PARCIAL).
- [ ] R45-OL-8 — O nosso `frameRevision` deve ser um contador
  monotónico por quadro decodificado, guardado na sessão e
  comparado em cada entrega — nunca um timestamp (que pode
  repetir-se) e nunca um ponteiro. E o consumidor deve comparar
  antes de agir, como o `0x8cf80` faz. **PARCIAL — a separação
  sequência vs. tempo já está no R45-OL-7 [ ] acima; falta só o
  contador monotónico + comparação-antes-de-agir.** Fonte:
  R45-OLHOS.md OL-8 (`frameRevision` = `session+0x2d0`, escrito
  pelo CopyPreviewFrame via `0x90de0` com o valor de Core
  obj+0x250; consumidor `0x8cf80`).
- [ ] R45-OL-9 — Ao procurar um modelo num directório, filtrar
  por nome só quando o directório pode ter mais do que um
  candidato; quando há um só modelo por directório, "primeiro
  `.tflite`" é suficiente e mais robusto. E nunca confiar na
  ordem do directório quando há vários candidatos sem filtro.
  **PARCIAL — o scan + substring + primeiro match já está no
  R45-L8-9 [ ] acima; falta só a regra "filtrar só quando há
  ambiguidade".** Fonte: R45-OLHOS.md OL-9 (scan `0x10efb0`:
  `studio_voice` e `studio_voice_mic_profiles_48k` com nome;
  dereverb/denoiser/dereverb_denoiser com string vazia; C-R44-d
  corrige as search strings da R44).
- [ ] R45-OL-10 — O padrão de retry é copiar — "tentar com o
  caminho rápido; se falhar, tentar com o caminho lento; se
  falhar, sair com o código" — com log distinto em cada
  tentativa. E o modelo tem de ser resolvido **antes** do load,
  com erro claro (`TRTpkg is missing`) quando falta.
  **PARCIAL — o erro distinto "modelo em falta" já está no
  R44-OL-12 [ ] acima; falta só o padrão de retry com log por
  tentativa.** Fonte: R45-OLHOS.md OL-10 (Init áudio
  `0x111240`; wrapper de retry `0x113440`: com grafos CUDA →
  sem grafos → sair; lado VFX (`nvbcast_ar_gw`) NÃO está aqui —
  fica para a R46).
- [ ] R45-OL-11 — No nosso programa, um latch destes só vale a
  pena se alguém o ler: "parâmetros mudaram → re-aplicar no
  próximo quadro; já aplicados → saltar". Aqui o programador
  escreveu o latch e esqueceu (ou nunca precisou) o leitor —
  lição: não copiar a flag; copiar a **intenção** (invalidar o
  estado derivado quando os parâmetros mudam) e ligá-la a um
  leitor real, senão é código morto. **PARCIAL — o marcador por
  efeito com leitor conhecido já está no R45-L8-16 [ ] acima;
  fica só a formulação "só vale a pena se alguém o ler" e o
  veredicto negativo (nenhuma ramificação sobre a flag excepto
  o auto-teste do próprio Run).** Fonte: R45-OLHOS.md OL-11
  (flag `nó+0x10`: ctor `0x100`, setters limpam-na, o Run
  põe-na a 1; ver nota de conflito no fim do grupo L8).
- Por referência (OLHOS, **sem entrada nova**): OL-12 — o
  EnableLookAway é um parâmetro de **setup** (não de quadro) —
  **já existe no R43-OL-4 [ ] e no R41-O9 [ ] acima** (só se
  aplica no setup, não a quente). A OL-12 acrescenta que 5
  ângulos novos nesta ronda esgotaram o limite do host sem
  chegar lá dentro — continua DESCONHECIDO (D-L6-4).
- Nota (correcções C-R44-a…f, **para a síntese/coordenador, NÃO
  aplicadas**): C-R44-a — `0x736f0` é `CreatePipeline`, não
  CreatePreview; C-R44-b — `0x39f20` é `ProcessMediaFile`, não
  um orquestrador genérico; C-R44-c — só **dois** resizes
  `0x166ce0` no setup (ver R45-L8-5); C-R44-d — as search strings
  do scan (ver R45-L8-9 / R45-OL-9); C-R44-e — a tabela de
  métodos JS da R43 estava incompleta (`processMediaFile`,
  `stopProcessMediaFile`, `getProcessMediaFileProgress`,
  `getGPUPerfInfo`); C-R44-f — GetPreviewState +0x28 (obj+0x1b0)
  **nunca é escrito** (sempre 0) — o trigger reduz-se às flags
  +0x10/+0x14 e ao teste de posição.

## Traduções CPU (Rodada 46 — Q1, Q2, Q3, Q4, EFEITO, KERNELS, RING, OLHOS, GRAFO, OTA)

Fonte: `R46-Q1.md` (Q1-1…Q1-6), `R46-Q2.md` (Q2-1…Q2-6),
`R46-Q3.md` (Q3-1…Q3-6), `R46-Q4.md` (Q4-1…Q4-6),
`R46-EFEITO.md` (EF-1…EF-6), `R46-KERNELS.md` (KE-1…KE-4),
`R46-RING.md` (RI-1…RI-7), `R46-OLHOS.md` (OL-1…OL-6),
`R46-GRAFO.md` (GR-1…GR-17), `R46-OTA.md` (OT-1…OT-5), em
`~/workspace/nvidia-broadcast/rodada46/`. Cada tradução marcada
"Tradução CPU" nas 10 frentes virou uma entrada `[ ]` — excepto as
que já existiam no checklist, marcadas "por referência" no fim de
cada grupo (não duplicadas). Diferenças face à estimativa
pré-síntese (Q1 5, Q3 4, EFEITO 6, RING 9, GRAFO 13): Q1 tem 4
(Q1-1 e Q1-6 sem tradução — A16 e DESCONHECIDO); Q3 tem 5
(Q3-1…Q3-5); EFEITO tem 5 novas + 1 por referência (EF-4 funde-se
no KE-3); RING tem 10 (RI-1 em 3 blocos, RI-4 em 2); GRAFO tem 14
(a frente contou 13, excluindo GR-13 como sobreposição de GR-12 —
a síntese manteve GR-13 como entrada própria porque a acção é
distinta: nó de fiação explícito com flag, vs. passo de descarga
do GR-12); OTA tem 15 acções (OT-2a é lição de instalador, por
referência; OT-3 sem tradução directa). As frentes não editam
mestres: as correcções C-Q1-a…c, C-Q2-a/b, C-Q3-a/b/c, C-Q4-a/b,
C-OL-a, C324-revogada e as da OTA/GRAFO/RING são propostas para o
coordenador e estão registadas no relatório §5 (C329–C352).

**Q1 — perguntas abertas (R46-Q1.md):**

- [ ] R46-Q1-2 — O campo de áudio equivalente copia-se mas
  marca-se como write-only/vestigial — não gastar orçamento de
  quadro a lê-lo; o "has-audio" é o único bit que decide (criar
  processador de áudio ou não). Fonte: R46-Q1.md Q1-2 ((7) —
  `desc+0x34` copiado por `0x7d390` para `session+0x2e60` e nunca
  mais lido).
- [ ] R46-Q1-3 — O nosso equivalente do stream é um handle opaco
  com ciclo criar → sincronizar antes de destruir → destruir →
  pôr a null; o timestamp QPC em ns é o padrão a copiar para
  marcas temporais (freq 10 MHz → ticks×100). Fonte: R46-Q1.md
  Q1-3 ((12) — `param_1` de `0x19e4f0` é um CUstream).
- [ ] R46-Q1-4 — Enumerar por MF primeiro com fallback DShow
  (`ICreateDevEnum`); ler symbolic link para identificar o
  dispositivo; criar o reader com processamento avançado ligado;
  modos como registos de 0x68 B num vector; marcar
  `" (Unsupported)"` o dispositivo cuja enumeração de modos
  falhe; ao pedir uma resolução não suportada, cair uma vez para
  a lista suportada da câmara (retry único com flag). Fonte:
  R46-Q1.md Q1-4 ((63); **C329: MF primeiro E DShow como retry
  — corrige a C328**).
- [ ] R46-Q1-5 — O nosso log usa o mesmo desenho — registo por
  thread com timestamp + tid + ficheiro:linha, nível por tabela,
  tag de módulo após o `"] "`, e destrutor que liberta o registo;
  não copiar o formato `"[ERR] ["` da R45 para este caminho.
  Fonte: R46-Q1.md Q1-5 ((73)).

**Q2 — perguntas abertas (R46-Q2.md):**

- [ ] R46-Q2-1 — O nosso programa não chama NvAPI — a lição é
  arquitectural: as chamadas ao driver vivem SÓ no caminho de
  telemetria (PRFMON), nunca no caminho de quadro; e o padrão
  lazy-resolve + cache por wrapper é o que o nosso programa deve
  usar para DLLs opcionais (carregar uma vez, guardar o ponteiro,
  guardar com flag de inicializado). O par begin/end é
  instrumentação do driver — não é uma API a replicar. Fonte:
  R46-Q2.md Q2-1 ((18)).
- [ ] R46-Q2-2 — O nosso programa já tem despacho por efeito; a
  lição é o campo **tipo de pedido** (`+0x3c`: 1 = SetUint32,
  10 = SetObject) — uma etiqueta de tipo por efeito que decide o
  caminho do parser, exactamente o que o nosso `config.rs`/parser
  deve ter por parâmetro. E o aviso: a tabela de efeitos deve ser
  imutável depois de construída; qualquer reescrita de ID tem de
  ser um registo novo, não uma mutação da tabela (o `0x51140`
  reescreve backgroundblur para 0x21/tipo 10). Fonte: R46-Q2.md
  Q2-2 ((24)).
- [ ] R46-Q2-3 — Escrita sem leitor = telemetria morta. No nosso
  programa, o nome do processo só entra se tiver um leitor (UI de
  depuração ou log) — caso contrário é custo por quadro sem
  retorno. Não copiar o padrão "escrever sempre, ler nunca".
  Fonte: R46-Q2.md Q2-3 ((25) — resolvido como negativo na
  síntese).
- [ ] R46-Q2-4 — O padrão é read-modify-write de UMA chave num
  JSON de config, sem criar o ficheiro — exactamente o que o nosso
  programa deve fazer no seu `config.json`: ler o ficheiro
  inteiro, mudar uma chave, escrever o ficheiro inteiro; se o
  ficheiro não existir, o toggle falha (retorna 0) em vez de criar
  um ficheiro vazio. O toggle "ler actual → xor 1 → escrever" é o
  nosso liga/desliga de auto-launch. Fonte: R46-Q2.md Q2-4 ((89);
  C332/C333).
- [ ] R46-Q2-5 — Os kernels do próprio Core são SÓ composição
  (operador "over" de Porter-Duff, blend, alfa, blur, vinheta,
  YUV) — o nosso programa já possui a composição nesses mesmos
  termos, por píxel, na CPU. A fórmula por píxel do "over" é a
  standard (`out = src + dst·(1−srcA)`); não precisamos do SASS
  para a replicar. Fonte: R46-Q2.md Q2-5 ((17) — DESCONHECIDO,
  a fórmula SASS precisa do CUDA toolkit).
- [ ] R46-Q2-6 — O nosso grafo de nós deve manter a mesma forma —
  um `Run` virtual por efeito (slot 6), setter/getter por efeito
  (slots 3/4), commit comum (slot 13) — e **não copiar os slots
  mortos 11/12** (máscaras A/B nunca implementadas por nenhum
  efeito). O slot 10 só do GazeWarp ("sensível à resolução?") é o
  aviso: no nosso programa, só o efeito de olhar precisa de
  perguntar se a resolução mudou; os outros efeitos não. Fonte:
  R46-Q2.md Q2-6 ((67) — nomes DESCONHECIDOS, papéis mapeados).

**Q3 — perguntas abertas (R46-Q3.md):**

- [ ] R46-Q3-1 — O nosso `Efeito` leva os mesmos três campos
  explícitos — `stream` (0 = por omissão), `streams_a jusante:
  Vec<Stream>` (**emprestados**: o reset só esvazia, nunca
  liberta) e `eventos: Vec<Event>` (**detidos**: o detach destrói
  um a um, o dtor só liberta o armazenamento); a sincronização é
  por dependência e lazy (cria-se um evento por elo só quando o
  elo existe — aqui só o par Relighting→Blur, por causa da máscara
  que o Blur lê); o Run sincroniza **antes** de correr (como a
  Vignette). Fonte: R46-Q3.md Q3-1 ((75)).
- [ ] R46-Q3-2 — Uma só tabela de features/mapas (não duplicada
  em dois binários); o campo por-feature tem nome, não número
  mágico; a versão é uma string separada do registo (nunca um
  inteiro colado ao nome). Fonte: R46-Q3.md Q3-2 ((28) — C334).
- [ ] R46-Q3-3 — A resolução de caminho nunca esconde um
  download — no nosso, resolver o caminho do modelo e descarregar
  o modelo são dois passos explícitos e separados (como `GetPath`
  vs `Install` deles). Fonte: R46-Q3.md Q3-3 ((45)).
- [ ] R46-Q3-4 — O nosso default de `ModelDir` fica explícito no
  nosso config (não encriptado, não dependente de variável de
  ambiente indocumentada); a cadeia de fallback é documentada
  (config → directório da app → erro "modelo em falta", nunca
  variável de ambiente silenciosa). Fonte: R46-Q3.md Q3-4 ((38)).
- [ ] R46-Q3-5 — O nosso arranque também aplica o mapa completo
  de efeitos de uma vez (bulk), não efeito a efeito; o default de
  arranque fica explícito no nosso config (não encriptado) —
  "contacto ligado ao arrancar: sim/não" como valor legível.
  Fonte: R46-Q3.md Q3-5 ((79)).

**Q4 — toggle e descritores (R46-Q4.md):**

- [ ] R46-Q4-1 — O nosso toggle copia este caminho exactamente:
  método único de eventos (`CoreCommApi`-equivalente) com dispatch
  por nome de evento (`EFFECT_UPDATE` 1 chave vs
  `MULTIPLE_EFFECT_UPDATE` bulk); tabela de efeitos (nome → bit /
  chave / tipo) com o eye contact em chave 8, tipo "bool 1 byte";
  payload do toggle = 1 byte `enabled`; envio por `SetUint32(8,
  enabled)`; no Core, guardar o `enable` anterior e saltar se não
  muda, e forçar o vaguear a 1 ao ligar (com a linha de log
  `[CRMAIN] enableEyecontact: Enable: X Lookaway: Y`). Fonte:
  R46-Q4.md Q4-1 ((77); C337).
- [ ] R46-Q4-2 — O nosso dispatcher distingue os dois transportes
  como o original: `SetUint32(chave, valor)` para booleanos (o
  toggle do eye contact é chave 8, 1 byte) e `SetObject(chave,
  payload, tamanho)` para payloads estruturados; o nosso
  construtor de payload de 8 bytes (estúdio/voz) escreve
  `payload[1] = 0` explicitamente e nunca um id de efeito; o nosso
  `SetObject` caso 8, se existir como handler de compatibilidade,
  trata `payload[1]` como lookaway mas nunca é alimentado pelo
  nosso `.node`-equivalente. Fonte: R46-Q4.md Q4-2 ((78) — a
  leitura R40-AU refutada).
- [ ] R46-Q4-3 — O nosso motor separa como o original:
  `inicializar_grafo()` (ligar nós + commit, uma vez, com
  alocação preguiçosa do descritor de grafo) vs
  `processar_quadro()` (o quadro inteiro entra no efeito por
  quadro); o descritor de grafo leva lista de nós + tabela hash +
  flag de pós-processamento, nunca um buffer de píxeis; a ligação
  é agnóstica ao efeito (o mesmo `link` serve Denoise, GazeWarp e
  terminais). Fonte: R46-Q4.md Q4-3 ((68); C338).
- [ ] R46-Q4-4 — O nosso descritor de sessão não leva 3 formatos
  simétricos — leva **um** formato corrente (0x80 B: qualidade +
  força + contentor + sentinela −1) copiado por inteiro a cada
  mudança de modo, **mais** regiões separadas de estado (mutexes)
  e de processador local (contentores de presets); a troca de
  sessão é por célula (ponteiro substituído + antigo libertado),
  como o `0x7e120`. Fonte: R46-Q4.md Q4-4 ((83)).
- [ ] R46-Q4-5 — O nosso descritor de formato leva (largura,
  altura) uma só vez — não em 4 formas (u32 ×2 + u64 ×2) como o
  original; o aspect ratio calcula-se uma vez na inicialização do
  processador local (com o índice de tabela) e entrega-se ao
  FaceTrack por uma chamada; não copiamos o cabeçalho (0, 3) nem o
  byte `+0x28` sem escritor. Fonte: R46-Q4.md Q4-5 ((72)).

**EFEITO — fronteira host/efeito (R46-EFEITO.md):**

- [ ] R46-EF-1 — No nosso programa, a direcção do olhar é **dois
  pontos 3D, não dois ângulos**: o centro entre os olhos
  (cx,cy,cz) e o vector unitário do olhar (ux,uy,uz) — e serve
  para **visualização** (desenhar a seta do olhar na UI de
  depuração), não para o efeito em si. O nosso `GazeDirection`
  deve ter os dois pontos (24 B), com leitor na UI — e não os 12 B
  do original, que são metade do documentado e sem leitor. Os
  ângulos (pitch, yaw, em radianos) já vivem noutra saída, o
  `OutputGazeVector` (float[2]) — não confundir as duas. Fonte:
  R46-EFEITO.md EF-1 (D-L8-3 — PARCIAL; doc AR SDK 1.1.0).
- [ ] R46-EF-2 — O nosso `setup_efeito()` deve ter a mesma
  divisão em três validações: (1) cada `Set` valida o seu valor e
  pode falhar sozinho — com a mesma tabela de severidade
  (geometria fatal; preferências log-and-continue); (2) o `Load`
  valida a configuração inteira e é fatal; (3) o `Run` valida as
  entradas/saídas por quadro. E os nossos defeitos são os da
  tabela acima — em particular os limiares de fade 20/20/15/25 →
  30/30/25/30, que agora têm confirmação pública, e a
  sensibilidade 2–6 com defeito 3. O que o original deixa ao
  defeito (vaguear: offset ±5°, intervalo 100–350 quadros), nós
  deixamos também — mas **explícito no nosso código**, não
  escondido num SDK. Fonte: R46-EFEITO.md EF-2 (D-L8-6 —
  PARCIAL; docs AR SDK + NIM).
- [ ] R46-EF-3 — O nosso vaguear tem agora uma especificação
  copiável sem o modelo: **a cada 100–350 quadros (~3,3–11,7 s a
  30 fps), desviar o olhar por um período aleatório, seguindo o
  movimento relativo do olhar estimado somado de um offset
  aleatório de ±5°** — e só durante o período. É um temporizador
  + um desvio, não um modelo: implementa-se em poucas linhas no
  nosso efeito, com os três parâmetros (offset máx., intervalo
  mín., amplitude) expostos e com os mesmos defeitos (5, 100,
  250). A duração do período fica como parâmetro nosso a afinar
  (os docs não a quantificam). E tal como no original: o vaguear
  é um parâmetro de **setup**, não de quadro. Fonte:
  R46-EFEITO.md EF-3 ((80) — comportamento por docs; interior
  DESCONHECIDO).
- Por referência (EFEITO, **sem entrada nova**): EF-4 — o lugar
  da sincronização de listas entre as guardas e a entrega da
  imagem **já está no R46-KE-3 [ ] abaixo** (barreira entre
  estágios); o EF-4 fundiu-se no KE-3 na síntese (item 1133).
- [ ] R46-EF-5 — O nosso toggle tem a mesma forma — **dois bools
  no payload** (`[enable, lookaway]`), o segundo forçado a 1 no
  caminho principal, e uma linha de log com os dois valores
  (`[CRMAIN] enableEyecontact: Enable: X Lookaway: Y`). E o nosso
  dispatcher guarda o `enable` anterior e salta quando não muda —
  sem recriar o efeito por um toggle repetido. Fonte:
  R46-EFEITO.md EF-5 (toggle `0x60650` — RESOLVIDO).
- [ ] R46-EF-6 — No nosso programa, o `processar_quadro()`
  entrega igualmente **o quadro inteiro** ao efeito — sem recorte
  prévio no motor. O recorte dos olhos, a normalização e o patch
  vivem **dentro do nosso efeito** (como no original), não no
  motor. A diferença é que o nosso efeito é nosso: podemos expor
  a caixa e os landmarks como dados legíveis (o original não o
  faz — ver R45 L8-1). E o nosso efeito também não precisa da
  caixa do FaceTrack como entrada separada: se os landmarks
  vierem do MediaPipe, o recorte faz-se lá dentro. Fonte:
  R46-EFEITO.md EF-6 (RESOLVIDO — negativo).

**KERNELS — operações NvCV (R46-KERNELS.md):**

- [ ] R46-KE-1 — O nosso programa precisa das mesmas 5 operações,
  todas como **passes de quadro inteiro em CPU** (um kernel GPU =
  um pass CPU): (1) escrever alfa constante; (2) copiar máscara →
  alfa; (3)/(4) conversão pré-multiplicado ↔ straight (uma
  multiplicação/divisão por pixel — a divisão é o pass mais caro
  da família); (5) blend/composite (uma leitura de 2–3 imagens +
  uma escrita por pixel). Nenhum destes passes é uma cópia: a
  cópia pura (o nosso `memcpy` de quadro) é o equivalente do
  `NvCVImage_Transfer`, fora da família. Orçamento: cada pass
  lê/escreve o quadro inteiro (1920×1080×4 B ≈ 8 MB por imagem);
  um composite de 2 fontes ≈ 24 MB de tráfego por quadro — a
  ~20 GB/s de RAM efectiva, ≈ 1,2 ms por pass. O caminho normal
  do grafo faz **1 pass por quadro**; o caminho com blur de
  máscara de alfa faz **3 passes + o blur**. Fonte:
  R46-KERNELS.md KE-1 (item 1090 — RESOLVIDO).
- [ ] R46-KE-2 — O nosso equivalente é uma fila de operações de
  imagem por quadro com despacho por (tipo, aridade): tipo 2 →
  Multiply, tipo 7 → DarkenAlpha; sem entrada na fila →
  transferência directa (o nosso `memcpy`); cor zero → compor
  sobre preto transparente, cor não-zero → compor sobre cor
  constante. E o blur com máscara de alfa custa **3 passes**
  (converter → blur → converter) — no nosso orçamento de <33 ms,
  é o caminho mais caro do grafo a seguir ao próprio efeito. A
  validação do descritor antes de cada operação (formato,
  dimensões iguais) é o padrão a copiar: falhar cedo com código
  claro em vez de compor lixo. Fonte: R46-KERNELS.md KE-2
  (RESOLVIDO).
- [ ] R46-KE-3 — O equivalente no nosso programa é a **barreira
  entre estágios do pipeline**: antes de um nó correr, esperar
  que os produtores do quadro tenham terminado (um `join`/fence,
  não uma cópia). Em CPU o custo é o da espera em si — se o
  produtor já terminou, é ~grátis; se não terminou, é o stall do
  pipeline, não do sync. E a lição de desenho: os eventos são
  criados **uma vez** (o vector cresce até ao número de streams e
  fica) — nunca por quadro. No nosso programa, o equivalente
  (fences/eventos por estágio) também se aloca no setup e
  reutiliza-se por quadro. Fonte: R46-KERNELS.md KE-3 (D-L8-7 —
  RESOLVIDO; funde EF-4).
- [ ] R46-KE-4 — Não copiar a flag — copiar a **intenção** com um
  leitor real: no nosso programa, o marcador "parâmetros mudaram
  desde a última corrida" só existe se alguém o ler no início do
  `processar_quadro()`; senão é código morto, como aqui. O nosso
  dirty da sensibilidade (`+0x1ac`) já faz esse papel para o
  olhar; não precisamos de um segundo flag. Fonte:
  R46-KERNELS.md KE-4 (D-L8-4 — RESOLVIDO, negativo; funde
  OL-2).

**RING — anel da preview e nomes SHM (R46-RING.md):**

- [ ] R46-RI-1 — O anel da preview dele é de 1 slot com ASSIGN
  por quadro (aloca + copia + liberta o anterior a cada push). No
  nosso programa CPU isto é o modelo a NÃO copiar literalmente:
  alocar por quadro custa; usar 2 buffers alternados pré-alocados
  (ping-pong) com o mesmo contrato (1 slot válido, contador + PTS
  + geração) dá o mesmo comportamento sem o custo de alocação por
  quadro. O custo do caminho de saída dele é: 1 cópia NV12 por
  push + 1 cópia na leitura. Fonte: R46-RING.md RI-1 (1094/1095
  — RESOLVIDO).
- [ ] R46-RI-1b — A leitura é por revisão (o leitor passa a
  última revisão vista e só recebe o quadro se houver um novo). É
  o mesmo contrato que o nosso leitor de preview deve ter: sem
  polling cego, sem cópia quando nada mudou. Fonte: R46-RING.md
  RI-1 (`CopyPreviewFrame` `0xd74a0` re-verificado).
- [ ] R46-RI-1c — O ritmo de envio da preview é controlado pelo
  leitor (espera-até com alvo QPC + drenagem), não pelo
  descodificador. No nosso programa, o mesmo padrão serve: uma
  espera-até por quadro (não um sleep fixo) mantém o ritmo sem
  acumular atraso; e o ramo EOS ("repete o último quadro") é o
  comportamento correcto quando a fonte acaba — nunca deixar a
  preview vazia. Fonte: R46-RING.md RI-1 (condutor `0xd6a60` /
  abertura `0xd7bf0`).
- [ ] R46-RI-2 — Três campos, três papéis — contador (ordem),
  geração (validade: "este quadro pertence a esta reprodução?") e
  PTS (tempo). No nosso anel, manter os três separados: o contador
  detecta quadro novo, a geração invalida quadros de uma
  reprodução anterior (seek/replay), o PTS sincroniza. Misturar
  geração com tempo foi o erro que a R45 quase cometeu com +0x258.
  Fonte: R46-RING.md RI-2 (RESOLVIDO; C341/C343).
- [ ] R46-RI-3 — A separação de mutexes: o mutex +0x1d8 protege
  só o anel (dados do quadro), o mutex +0x138 protege só o estado
  (contador/PTS/flags) — nunca um só lock para tudo, senão o
  leitor bloqueia o push e vice-versa. E o campo +0x19c mostra o
  padrão "porta": um seek põe a flag a 1, o tipo 5 só avança se
  ela estiver a 1 — um guarda de sequência explícito, não um
  booleano implícito. Fonte: R46-RING.md RI-3 ((93) — PARCIAL).
- [ ] R46-RI-4 — A pausa dele não congela o relógio — escolhe
  entre o tempo guardado e um tempo fresco, com um limiar (dois
  contadores comparados). No nosso programa, a pausa deve fazer o
  mesmo: guardar o PTS de pausa e, ao retomar, decidir por
  comparação, não por "parar o relógio". Fonte: R46-RING.md RI-4
  ((94) — PARCIAL).
- [ ] R46-RI-4b — O aviso de "estado mudou" dele é por diferença
  (duas leituras consecutivas divergem → posta), não por polling
  de um booleano. No nosso programa, o equivalente é barato:
  guardar a última revisão enviada e só notificar a UI quando o
  contador muda — nada de timers a redesenhar a preview sem
  mudança. Fonte: R46-RING.md RI-4 (gatilho PostMessage
  `0x8ed40`/`0x905c5` — PARCIAL).
- [ ] R46-RI-5 — O esquema dele é "nome em bruto nunca viaja;
  viaja o nome ofuscado (ADD/XOR com chave cíclica) e o consumidor
  desfaz". Para o nosso programa, a lição não é copiar a
  ofuscação — é o contrato: (1) um nome bem conhecido e fixo
  (GUID) só para encontrar a conf; (2) os nomes dos dados
  derivados de aleatórios por sessão, publicados ofuscados na
  conf; (3) o consumidor nunca adivinha nomes, lê-os sempre da
  conf. Se fizermos SHM, é este o esqueleto — sem ele, dois
  processos nossos colidem no nome. Fonte: R46-RING.md RI-5
  (D-L7-2 — RESOLVIDO; C342).
- [ ] R46-RI-6 — Ele anuncia 12 resoluções × 3 formatos (36
  tipos) mas só entrega uma: o tipo é escolhido por negociação,
  não imposto. No nosso programa (OBS Virtual Camera), anunciar a
  lista completa de resoluções que suportamos e deixar a
  aplicação escolher é o comportamento certo — e o `biHeight` com
  sinal (top-down vs bottom-up) é um detalhe que decide se a
  imagem sai direita ou de cabeça para baixo: fixar o sinal a
  partir da fonte, nunca adivinhar. Fonte: R46-RING.md RI-6
  (D-L7-5 — PARCIAL).
- [ ] R46-RI-7 — A nossa fila de saída deve ter tecto de **300 ms
  de quadros** (`max(2, 300 ms / período)`), e quando cheia
  **descartar o mais antigo, nunca o mais recente**. A 30 fps são
  9 quadros; a 60, 18. Isto é o que impede o atraso acumulado em
  directo: mais vale perder um quadro antigo do que entregar tudo
  com 1 s de atraso. A fila de 3 slots da SHM dele é o anel de
  transporte; o Pacer é o ritmo — são dois mecanismos diferentes
  e ambos são precisos. Fonte: R46-RING.md RI-7 (Pacer —
  RESOLVIDO).

**OLHOS — setup, latch, vaguear, qualidade, tracker (R46-OLHOS.md):**

- [ ] R46-OL-1 — No nosso programa, o setup do detector
  (MediaPipe FaceDetection) deve ser fatal nos 4 pontos
  equivalentes — modelo, stream/câmara, modo temporal, Load — e
  NÃO registar buffers de saída no setup (os outputs vivem no Run,
  por quadro). Fonte: R46-OLHOS.md OL-1 (terceiro sítio Load —
  RESOLVIDO).
- [ ] R46-OL-2 — No nosso programa, o latch "parâmetros mudaram"
  deve viver **dentro de cada módulo** (detector, corrector,
  saída) e ser consumido pelo Run desse módulo — não um flag
  global. E: não herdar campos que o Run não lê; se um campo é
  só-escrito, é código morto e apaga-se. Fonte: R46-OLHOS.md
  OL-2 (D-L8-4 — RESOLVIDO; funde KE-4).
- [ ] R46-OL-3 — No nosso programa, o caminho do modelo **não
  pode depender de um preenchimento externo invisível**: o nosso
  loader deve ter um caminho por defeito explícito e registado no
  arranque (não uma string vazia que "alguém" há-de preencher), e
  o log deve dizer qual o caminho efectivo usado. Fonte:
  R46-OLHOS.md OL-3 (D-L8-1 — DESCONHECIDO).
- [ ] R46-OL-4 — No nosso programa, o vaguear precisa de 4
  parâmetros explícitos no host — activar (0/1), offset máximo em
  graus (defeito 5), intervalo mínimo em frames (defeito 100),
  alcance do intervalo (defeito 250, logo próximo vaguear em
  100–350 frames) — porque não temos modelo que os decida por
  nós. E o limiar de olhar `gaze_pitch_threshold_low` (10–35,
  defeito 20, doc NIM) vira o nosso limiar de contacto/fade.
  Fonte: R46-OLHOS.md OL-4 (D-L8-5 — RESOLVIDO; docs NIM + AR
  SDK).
- [ ] R46-OL-5 — No nosso programa, validar a qualidade **à
  entrada** e recusar explicitamente valores reservados (nunca os
  reencaminhar ao motor) — e, se o motor rejeitar um valor,
  registar, abortar a aplicação e manter a dirty flag para retry,
  exactamente como ele faz. Fonte: R46-OLHOS.md OL-5 ((107) —
  PARCIAL; doc VFX Fonte 4).
- [ ] R46-OL-6 — No nosso programa (OBS Virtual Camera), o
  equivalente é um registo de consumidores da câmara virtual: quem
  abriu, quem está a consumir, com tecto (256) e log de sobrecarga
  — e o nosso monitor deve reconciliar o espelho local com o
  partilhado, não confiar cegamente nos contadores. Fonte:
  R46-OLHOS.md OL-6 (D-L7-4 — RESOLVIDO).

**GRAFO — filas, worker, despachante, ordem (R46-GRAFO.md):**

- [ ] R46-GR-1 — No nosso programa, o evento "quadro pronto"
  também deve ser só um sinal (acordar a UI / contar quadros) —
  nunca o veículo dos píxeis; os píxeis viajam pelo callback de
  entrega com o buffer, e a telemetria (latência, carga) vive num
  tratador separado que retorna logo para tipos que não lhe dizem
  respeito. Fonte: R46-GRAFO.md GR-1 (C344).
- [ ] R46-GR-2 — O nosso portão de oferta também deve ser uma
  função mínima com um flag "não oferecer" testado primeiro —
  desligar o efeito não deve enfileirar nada nem acordar o worker.
  Fonte: R46-GRAFO.md GR-2.
- [ ] R46-GR-3 — O nosso programa também deve ter duas filas
  separadas — uma de comandos/mudanças de efeitos (drenada em
  síncrono antes de enfileirar o quadro) e uma de quadros
  (assíncrona, com o worker) — nunca uma fila única com dois tipos
  de item. Fonte: R46-GRAFO.md GR-3 (C345).
- [ ] R46-GR-4 — O nosso push também deve copiar o quadro para o
  slot da fila (nunca guardar o ponteiro do buffer da captura) e
  descartar o quadro que entra quando a fila está cheia ou o push
  expira — nunca bloquear a thread da captura à espera do worker.
  Fonte: R46-GRAFO.md GR-4.
- [ ] R46-GR-5 — O nosso worker também deve ser uma thread
  própria que só nasce no 1º quadro, com o loop FG a puxar o BG
  (fundo) até um alvo calculado pelos dois fps — e com um tecto de
  tentativas (100) após o qual desiste do catch-up desse quadro em
  vez de bloquear o FG. Fonte: R46-GRAFO.md GR-5.
- [ ] R46-GR-6 — No nosso programa, o PIP também deve compor com
  o último processado disponível (N−1) e nunca esperar pelo
  processamento dentro do callback da captura — 1 quadro de atraso
  constante (~33 ms) é o preço correcto; o que não se pode copiar
  é esperar pelo grafo no caminho da captura. Fonte: R46-GRAFO.md
  GR-6 (D-L7-3 — RESOLVIDO).
- [ ] R46-GR-7 — O nosso worker também deve ter pacing no pop
  (esperar ~95% do intervalo, com tecto) em vez de um loop
  apertado, e medir a média móvel da latência com limiar =
  orçamento × 1,1 e cooldown — o evento 25 deles é o nosso "aviso
  de lentidão" (não um erro). Fonte: R46-GRAFO.md GR-7.
- [ ] R46-GR-8 — O nosso despachante também deve separar ordem de
  execução (lista ordenada) de acesso por id (mapa) — nunca uma só
  lista percorrida por nome a cada quadro; e o despachante não deve
  saber o que cada nó faz, só a ordem e o id. Fonte:
  R46-GRAFO.md GR-8.
- [ ] R46-GR-9 — O nosso executor por nó também deve ter dois
  passos — resolver as entradas (fiar ponteiros por omissão,
  copiar só quando o binding o pede) e depois chamar o `Run`
  virtual do nó — nunca misturar a resolução de entradas dentro do
  `Run` de cada efeito. Fonte: R46-GRAFO.md GR-9.
- [ ] R46-GR-10 — O nosso `Run` por efeito também deve ser um
  virtual (ou um ponteiro de função por nó) chamado sempre pelo
  mesmo slot — nunca um `switch` por tipo de efeito no
  despachante; e o Denoising (ou a nossa redução de ruído) corre
  primeiro, antes da detecção e do olhar. Fonte: R46-GRAFO.md
  GR-10 (D-L7-6 — RESOLVIDO).
- [ ] R46-GR-11 — A nossa ordem por quadro deve ser a mesma —
  redução de ruído → olhar → seguimento da cara → luz → fundo →
  blur — com a fiação "saída do anterior = entrada do seguinte"
  por ponteiros, sem cópias entre nós. Fonte: R46-GRAFO.md GR-11
  (D-L7-6 — RESOLVIDO).
- [ ] R46-GR-12 — O nosso programa também deve ter o passo
  explícito "descarregar o destino do grafo para o buffer de
  saída" documentado como um passo próprio (commit → pós-processo
  → transferência → entrega), com portões de formato antes de cada
  cópia e um fallback que entrega o composto nativo quando o
  pós-processo falha — nunca esconder a descarga dentro do `Run`
  do grafo. Fonte: R46-GRAFO.md GR-12 (D-L7-1 — PARCIAL).
- [ ] R46-GR-13 — No nosso programa, a transferência entre
  estágios também deve ser um nó de fiação explícito
  (ligado/desligado por flag), e a descarga para CPU deve viver num
  passo próprio (GR-12) — nunca escondida dentro de um nó de
  transferência. Fonte: R46-GRAFO.md GR-13.
- [ ] R46-GR-14 — O nosso pós-processo também deve ter um fallback
  que entrega o composto nativo quando falha — nunca devolver erro
  para cima nem entregar um buffer por inicializar. Fonte:
  R46-GRAFO.md GR-14.

**OTA — registo, NVI2, APPID, VFX, handler 0x55 (R46-OTA.md):**

- [ ] R46-OT-1a — O nosso programa precisa do mesmo conceito —
  uma tabela única efeito→chave→tipo, e não um `if` por efeito
  espalhado pelo código. A chave 65 (VSR) e a chave 8 (eye
  contact) vivem na mesma tabela; o nosso `config.rs` devia
  espelhar esta tabela (efeito, chave, tipo de payload, flag).
  Fonte: R46-OTA.md OT-1a ((102) — RESOLVIDO; C350).
- [ ] R46-OT-1b — O nosso `setObject`-equivalente devia ter a
  mesma forma — um dispatcher por chave com jump table, e não uma
  cadeia de `if`s. A chave 65 (VSR) e a chave 8 (eye contact)
  chegam pelo mesmo caminho; o nosso toggle de eye contact devia
  passar pelo mesmo dispatcher que os outros efeitos. Fonte:
  R46-OTA.md OT-1b (C348/C349).
- [ ] R46-OT-1c — No nosso programa, o caminho "por nome" (lookup
  na tabela) e o caminho "por mapa" (cache de imagens) têm de ser
  separados como aqui: o mapa nunca inventa chaves — só repete
  chaves da tabela. Se o nosso mapa alguma vez produzir uma chave
  que não está na tabela, é bug. Fonte: R46-OTA.md OT-1c.
- [ ] R46-OT-1d — O nosso liga/desliga do eye contact copia este
  caminho: um toggle booleano de 1 byte pela chave 8, e não um
  objecto. O `overlay_perfil` / `G` do nosso programa devia ser
  este bool de 1 byte no dispatcher. Fonte: R46-OTA.md OT-1d
  ((77) confirmado para Q4).
- [ ] R46-OT-2b — Quando o nosso programa falhar a copiar/ler um
  ficheiro (ex.: modelo `.tflite` em falta), devolver o
  HRESULT/errno exacto do sistema em vez de um código genérico —
  o diagnóstico "ficheiro em falta vs. caminho em falta" (2 vs. 3)
  poupa horas de depuração no PC do Tony. Fonte: R46-OTA.md
  OT-2b ((92) — RESOLVIDO).
- Por referência (OTA, **sem entrada nova**): OT-2a — a lição de
  processo do instalador (distinguir "falha tolerável" de "falha
  fatal" no empacotamento) fica registada no relatório §3.9, não
  como entrada do programa; OT-3 — nenhuma tradução directa (é
  infra-estrutura COM do instalador/cliente).
- [ ] R46-OT-4a — O nosso programa devia ter a mesma disciplina
  de troca de efeito — antes de seleccionar um efeito novo,
  destruir o anterior e registar a falha da destruição sem a
  esconder; e o `Init()` devia devolver um código de status
  distinto por caminho (VFX vs. áudio), não um único código
  genérico. Fonte: R46-OTA.md OT-4a (1098 — PARCIAL).
- [ ] R46-OT-4b — O nosso handle de efeito devia ter o mesmo ciclo
  de vida explícito — slot inicializado a nulo, preenchido pela
  criação, destruído na troca; nunca reutilizar um handle sem o
  destruir primeiro. Fonte: R46-OTA.md OT-4b.
- [ ] R46-OT-4c — O nosso carregamento de modelo devia separar
  como aqui — uma tabela de modelos (nome→display) construída uma
  vez, uma função que resolve caminhos (getOTAPaths-equivalente) e
  o consumo por quadro noutro sítio; nunca resolver o caminho do
  modelo dentro do loop de troca de efeito. Fonte: R46-OTA.md
  OT-4c.
- [ ] R46-OT-4d — O nosso teardown devia ser simétrico ao setup —
  destruir por nome (lookup nome→função) e desinicializar o
  logger; e registar `"destroy effect success."` / a falha com o
  status, como aqui. Fonte: R46-OTA.md OT-4d (C351).
- [ ] R46-OT-4e — Usar no nosso programa uma família de códigos
  de erro com o mesmo desenho — um enum próprio, com um código por
  falha (modelo em falta ≠ destruição falhada ≠ efeito falhado), e
  nunca um único código genérico para tudo. Fonte: R46-OTA.md
  OT-4e (o nome exacto de `0xffffe2b1` é DESCONHECIDO).
- [ ] R46-OT-4f — O padrão "passthrough quando o efeito falha"
  (`0x10b840`) é exactamente o que o nosso programa faz com o
  plano B / overlay — nunca deixar o utilizador sem imagem quando
  o efeito falha; e o idle-timeout desligado durante o
  processamento é o equivalente ao nosso "não desligar a câmara a
  meio da reunião". Fonte: R46-OTA.md OT-4f.
- [ ] R46-OT-5a — O nosso programa devia ter a mesma lista —
  efeitos não suportados NESTE hardware, cada um com uma acção
  (ex.: desactivar, avisar, usar fallback CPU). No PC do Tony (sem
  RTX), a lista é o que decide o que mostramos como indisponível
  vs. o que fazemos em CPU. E o limite de 50 entradas + count no
  fim do buffer é um desenho a copiar para a nossa API de
  capacidades. Fonte: R46-OTA.md OT-5a (1092 — RESOLVIDO; C352).
- [ ] R46-OT-5b — A nossa verificação de capacidades devia ter a
  mesma forma — uma tabela (efeito → arch mínima, tensorCores
  mínimos, acção) + uma verificação por GPU, e não um `if` por
  efeito. No nosso caso CPU, a "arch" é o CPU (ex.: AVX2) e os
  "tensorCores" são os núcleos/threads — a mesma tabela, com
  outros números. Fonte: R46-OTA.md OT-5b.
- [ ] R46-OT-5c — A nossa tabela de capacidades devia ser
  igualmente pequena e explícita — 2 entradas chegam para o
  Broadcast; a nossa não precisa de ser maior. E os valores (arch
  368/400, campo 30/40) lembram que os números de uma tabela
  destas só fazem sentido com o enum que os define — documentar o
  enum junto à tabela. Fonte: R46-OTA.md OT-5c.
- [ ] R46-OT-5d — No nosso programa, separar como aqui — "codecs
  suportados" (h264/hevc/av1) é uma capacidade diferente de
  "efeitos suportados nesta GPU"; não misturar as duas listas numa
  só API. Fonte: R46-OTA.md OT-5d.

**Nível A já mapeado (R45) — por referência, sem entrada nova:**
os 3 buffers de saída registados e nunca lidos (R45 L8-5) **já
estão no R45-L8-18 [ ] acima** (no nosso programa estes valores
SÃO o produto — registar buffer sem leitor é um bug de desenho a
não copiar); os limiares de olhar (gaze_pitch_threshold_low →
limiar de contacto/fade) estão no R46-OL-4 [ ] acima; o lookaway
(intervalo aleatório, offset) está no R46-EF-3 [ ] acima.

## Traduções CPU (Rodada 47 — KE, Q1, Q2, Q3, Q4, OLHOS, GRAFO, OTA, PERGUNTAS, RING)

Fonte: `R47-KE.md` (KE-1a, KE-5), `R47-Q1.md` (Q1-1…Q1-3),
`R47-Q2.md` (Q2-1…Q2-5), `R47-Q3.md` (Q3-1a…Q3-1c),
`R47-Q4.md` (Q4-1…Q4-5), `R47-OLHOS.md` (OL-7…OL-14),
`R47-GRAFO.md` (GR-1…GR-12), `R47-OTA.md` (OT-2a, OT-4e, OT-5d, EF-1/EF-2),
`R47-PERGUNTAS.md` ((6), (8), (17), (31), (48), (80)),
`R47-RING.md` (RI-1…RI-5), em
`~/workspace/nvidia-broadcast/rodada47/`. Cada tradução marcada
"Tradução CPU" nas 10 frentes virou uma entrada `[ ]` — excepto as
que já existiam no checklist, marcadas "por referência" no fim de
cada grupo (não duplicadas). 31 entradas novas [ ] + 1 por
referência: KE 2, Q1 1, Q2 1, Q3 1, Q4 5, OLHOS 6, GRAFO 8, OTA 1,
PERGUNTAS 1, RING 5.

**KE — kernels e formato de trabalho (R47-KE.md):**

- [ ] R47-KE-1 — Manter 4 passes disponíveis (um por combinação de canal+ordem); o canal de saída (BGRA) é entrada da passagem de normalização. Fonte: R47-KE.md KE-1a (nenhum dos 4 kernels só-registados tem chamador — o host usa um subconjunto; os 4 passes existem no catálogo).
- [ ] R47-KE-2 — O formato de trabalho é BGRA; a premultiplicação muda a contagem de canais (3 vs 4) — tratar BGR e BGRA como caminhos separados (ordem: 4=RGB, 5=BGR, 6=RGBA, 7=BGRA; alfa sempre no byte 3). Fonte: R47-KE.md KE-5 (90%).

**Q1 — enumeração de câmeras (R47-Q1.md):**

- [ ] R47-Q1-1 — Enumerar por MediaFoundation: `GetNativeMediaType(-4, i)` → GUID do subtipo → tabela 0–55 → `GetUINT64` tamanho (HI=largura, LO=altura) e fps (HI=num, LO=den, den 0→1); filtrar para 12 resoluções fixas e fps 49–61, o mais próximo de 60. Fonte: R47-Q1.md Q1-1 ((63) RESOLVIDA).

**Q2 — registo de runtime dos efeitos (R47-Q2.md):**

- [ ] R47-Q2-1 — O registo de runtime dos efeitos tem 0x48 B com o id do efeito em +0x30; copiar por dword, nunca por qword — o +8 estático vive no dword do id. Fonte: R47-Q2.md Q2-1…Q2-4 (a cópia de 5 qwords NÃO transporta o +8).

**Q3 — streams por camada (R47-Q3.md):**

- [ ] R47-Q3-1 — Um stream por camada de saída: nós da mesma camada partilham o stream, camadas diferentes correm em paralelo; o Setup de cada efeito guarda o stream do seu nó (o FaceDetect é a excepção — fica 0). Fonte: R47-Q3.md Q3-1a…Q3-1c.

**Q4 — qualidade, mutexes, processadores (R47-Q4.md):**

- [ ] R47-Q4-1 — Três slots de qualidade: confirmar (só escrito, nunca lido), ao vivo, guardado — ciclo preparar (ao vivo→guardado) / cancelar (guardado→ao vivo); a qualidade viaja por cópia, nunca por leitura directa. Fonte: R47-Q4.md Q4-1.
- [ ] R47-Q4-2 — Ordem canónica dos locks: +0x8a8 → +0x228 → +0x138 → +0x188 → +0x1d8, com try-lock + backoff + `SwitchToThread`; nunca inverter a ordem. Fonte: R47-Q4.md Q4-2.
- [ ] R47-Q4-3 — Processador FG (câmera) + processador BG (fundo) como par: o BG só é preenchido por troca de fonte de fundo; o FG nunca toca no BG. Fonte: R47-Q4.md Q4-3.
- [ ] R47-Q4-4 — O descritor do grafo tem um mapa nome→caminho do modelo por nó e uma tabela de strings por slot; o commit entre grafos lê +0xc0/+0xd0/+0xe8. Fonte: R47-Q4.md Q4-4 ((72) RESOLVIDA — a hipótese "descritor nunca lido" está refutada).
- [ ] R47-Q4-5 — Índice de aspecto = (long long)(aspecto × 5.0): usar a mesma constante 5.0 para escolher o preset de proporção. Fonte: R47-Q4.md Q4-5.

**OLHOS — tracker, qualidade, loader (R47-OLHOS.md):**

- [ ] R47-OL-1 — Validar a qualidade na entrada (QualityLevel 21 = STREAMING_MEDIUM) antes de a guardar; o valor guardado nunca é lido de volta. Fonte: R47-OLHOS.md OL-7/OL-10 ((107) lado Core RESOLVIDO; (83) RESOLVIDA).
- [ ] R47-OL-2 — Registo de consumidores por PID: resolver PID → nome do processo (`OpenProcess` + `QueryFullProcessImageNameA`) para saber quem está a consumir a câmera. Fonte: R47-OLHOS.md OL-8.
- [ ] R47-OL-3 — Listas do tracker com mutex + reconciliação: adquirir com timeout de 1 s, backoff exponencial, libertar por ordem; monitor: 3=app adicionada, 4=app removida, 5=primeiro consumidor, 6=último consumidor. Fonte: R47-OLHOS.md OL-9 (95%).
- [ ] R47-OL-4 — Duplo buffer A/B com ordem fixa de locks (0→3) e desbloqueio na MESMA ordem; uma só qualidade ao vivo. Fonte: R47-OLHOS.md OL-10 (95%).
- [ ] R47-OL-5 — Proporção por ×5.0 com um só ponto canónico de inicialização; dois escritores do mesmo descritor são um erro a evitar (um só escritor por campo). Fonte: R47-OLHOS.md OL-11 (85%).
- [ ] R47-OL-6 — O loader copia a tabela de modelos no arranque (0xF3C B) com flag de presente por slot; cópia rasa é segura quando a tabela é estática. Fonte: R47-OLHOS.md OL-12 (D-L8-1 RESOLVIDA em substância, 95%).

**GRAFO — handle do quadro, árvore, construção preguiçosa (R47-GRAFO.md):**

- [ ] R47-GR-1 — Handle global do quadro corrente: um só ponteiro para a imagem CPU do quadro em processamento. Fonte: R47-GRAFO.md GR-1.
- [ ] R47-GR-2 — O teardown põe o ponteiro a 0 antes de libertar; nunca libertar com o ponteiro ainda apontado. Fonte: R47-GRAFO.md GR-3.
- [ ] R47-GR-3 — O worker actualiza o ponteiro logo a seguir ao pop (300 ms de timeout); o quadro só é processado depois de o ponteiro estar actualizado. Fonte: R47-GRAFO.md GR-4.
- [ ] R47-GR-4 — Guardar o ponteiro da imagem CPU convertida (não o handle): o commit usa-o como fonte de fallback. Fonte: R47-GRAFO.md GR-5/GR-6.
- [ ] R47-GR-5 — Fallback do commit: se a fonte principal falhar, usar a imagem do quadro corrente. Fonte: R47-GRAFO.md GR-6.
- [ ] R47-GR-6 — Mapa ordenado posição→stageId: a ordem de montagem é a posição sequencial (0, 1, 2, …), não o nome. Fonte: R47-GRAFO.md GR-8/GR-9.
- [ ] R47-GR-7 — O gestor do grafo nasce com mapas vazios e contador próprio (o contador NÃO é o tamanho do mapa). Fonte: R47-GRAFO.md GR-11.
- [ ] R47-GR-8 — Construção preguiçosa: o grafo só é montado no primeiro push/reconcile; o setup só guarda a configuração, não monta nada. Fonte: R47-GRAFO.md GR-12 (90%).

**OTA — falhas do instalador (R47-OTA.md):**

- [ ] R47-OT-1 — Distinguir falha tolerável de falha fatal no instalador: exit code fora da lista de sucesso → erro 0xe0e00059 (tolerável); falha de processo/handle → 0xe0e00000/0x80004005 (fatal); nunca converter exit code em HRESULT. Fonte: R47-OTA.md OT-2a ((92) RESOLVIDA, 85–90%).

**PERGUNTAS — telemetria e lookaway (R47-PERGUNTAS.md):**

- [ ] R47-PQ-1 — Evento de performance com contrato (nome, valor, unidade): `('WarmLaunch', warmBootUpTimeInMS, 'ms')` — copiar o contrato, não o nome. Fonte: R47-PERGUNTAS.md (8)/60 RESOLVIDA.
- (por referência) R47-PQ-2 — Lookaway: intervalo aleatório 1–600 s (padrão 250), offset 0–10 (padrão 5) — já está no R46-EF-3 [ ] acima.

**RING — anel, cópia, gate, SHM por ficheiro (R47-RING.md):**

- [ ] R47-RI-1 — Subtipo por app: ARGB32/RGB32/RGB24 por GUID; o OBS pode pedir flip vertical (biHeight com sinal trocado) — honrar o multiplicador de altura. Fonte: R47-RING.md RI-1 (95%).
- [ ] R47-RI-2 — Copiar da superfície partilhada em 4 caminhos (32+flip, 32 sem flip, 24+flip, 24 sem flip); 24 bpp descarta o alfa sem trocar BGR↔RGB; formato fora de 32/24 → sem cópia, retorno 0. Fonte: R47-RING.md RI-2 (`0x159a0` = CopyFromSharedSurface).
- [ ] R47-RI-3 — Seqlock com 2 tentativas na leitura do anel; falha de sequência → retorno −0x26a/−0x25e. Fonte: R47-RING.md RI-2.
- [ ] R47-RI-4 — Gate de notificação: suprimir a notificação quando há mudança pendente; só notificar quando o gate passa (4 booleanos). Fonte: R47-RING.md RI-3 ((94) RESOLVIDA).
- [ ] R47-RI-5 — Memória partilhada por ficheiro em %LOCALAPPDATA% (não mapeamento nomeado): nome fixo por GUID para M2, nomes publicados na configuração para M1/M3/M4; canal de mensagens com 2 regiões de 1 KB, comprimentos em +0x10/+0x414 (limite 256 B). Fonte: R47-RING.md RI-5.

**Traduções CPU (Rodada 48) — KE-5 a 100%, thunk do builder, tempo de vida do stream, janela de latência, OL-13 a 100%, CoreCommApi, campo +24 e 20/21, (8)/74 e (17), flip = sinal de biHeight (R48-*.md):**

**KE — formato BGRA, matriz BT.601, alfa no byte 3, LZ4 (R48-KE.md):**

- [ ] R48-KE-1 — Formato de trabalho BGRA (B=byte 0, G=byte 1, R=byte 2, A=byte 3); temporários straight do blur em RGB/BGR de 3 bytes; a conversão premult↔straight muda o nº de canais (4↔3). Fonte: R48-KE.md KE-1 (item 1225, 100%).
- [ ] R48-KE-2 — Conversão YUV→RGB com a matriz BT.601 studio (R `[1.1643835, 0, 1.596027]`, B `[1.1643835, 2.017232, 0]`), ou BT.709/BT.2020 conforme o espaço de cor do vídeo, com os mesmos Kr/Kb da tabela host. Fonte: R48-KE.md KE-3 (item 1227, 100%).
- [ ] R48-KE-3 — Alfa do quadro descodificado sai a 0 e tem de ser posto depois (máscara→alfa no composite), como o grafo deles faz; nunca 255. Fonte: R48-KE.md KE-4 (item 1228, 100%).
- [ ] R48-KE-4 — Método reutilizável para ler fórmulas por píxel sem SASS: entradas PTX do `.nv_fatb` são LZ4-block (descodificador próprio 5/5 OK; PTX 8.7, sm_52; 68 `.entry` = 68 stubs). Fonte: R48-KE.md KE-2 (item 1226, 100%).

**Q1 — modos, media-type, stride (R48-Q1.md):**

- [ ] R48-Q1-1 — Lookup de modo por (largura, altura, fps) com wildcard de fps: a função devolve o ÍNDICE do modo correspondente, não a contagem. Fonte: R48-Q1.md Q1-1 (item 1231, 100%).
- [ ] R48-Q1-2 — Ao negociar o media type, tentar RGB32 sem fallback para Base (o Broadcast só aceita RGB32 aqui); ler os três atributos de cor do media type (YUV_MATRIX, NOMINAL_RANGE, CHROMA_SITING) para converter correctamente. Fonte: R48-Q1.md Q1-3 (item 1233, 100%).
- [ ] R48-Q1-3 — Default stride por `MFGetStrideForBitmapInfoHeader`, guardado em `MF_MT_DEFAULT_STRIDE` e recalculado quando ausente. Fonte: R48-Q1.md Q1-4 (item 1234, 100%).

**Q2 — registo de captura (R48-Q2.md):**

- [ ] R48-Q2-1 — O registo de captura guarda `{tamanho, largura, altura, data_ptr, effect_id}` e expõe os bytes como ArrayBuffer (`rawImage`); o 5.º qword do registo é o ponteiro para os bytes da imagem. Fonte: R48-Q2.md Q2-2 (item 1239, 100%).

**Q3 — stages, stream, pós-processamento (R48-Q3.md):**

- [ ] R48-Q3-1 — Cada `Efeito`/`Stage` leva um id de preset (enum com os códigos de 3 letras) + kind (`output-layer` | `blend-layer` | `post-process`); uma camada de saída = um stage com o seu stream (partilhado pelos efeitos da camada); a Vignette é blend, não output; o conjunto de camadas a construir vem da reconciliação, nunca de uma lista fixa; criar-se-faltar / revincular-se-existir. Fonte: R48-Q3.md Q3-a (item 1243, 100%).
- [ ] R48-Q3-2 — Par criar/destruir simétrico: criar o stream (ou o contexto de execução CPU) na criação do stage, destruí-lo na destruição do stage — nunca por quadro; antes de destruir ou revincular, drenar (esperar o trabalho pendente terminar); zerar o handle depois de destruir; podar stages obsoletos a cada reconciliação; o stage por omissão usa o stream por omissão (0). Fonte: R48-Q3.md Q3-b (item 1244, 100%).
- [ ] R48-Q3-3 — Stage de pós-processamento separado (fora do mapa de camadas): criado uma vez com o seu contexto/stream, revinculado quando a config muda (comparação campo a campo do snapshot guardado), nunca recriado por mudar um parâmetro; antes de revincular, drenar o stream. Fonte: R48-Q3.md Q3-c (item 1245, 100%).

**Q4 — latência, erro, qualidade, mutexes (R48-Q4.md):**

- [ ] R48-Q4-1 — Monitor de latência: janela circular de latências por quadro (doubles, ms) com tamanho = fps×5 e soma acumulada incremental (média O(1)); comparar a média com `1000/fps × 1,1`; acima do limiar, notificar (evento equivalente ao 25) com travão de 2 minutos. Fonte: R48-Q4.md Q4-4 (item 1256, Nível A, 90%).
- [ ] R48-Q4-2 — Conclusão-por-erro do worker: guardar o ponteiro do quadro corrente e só marcar falha se o quadro ainda for o corrente (guarda contra conclusão obsoleta); nunca marcar erro de um quadro já substituído. Fonte: R48-Q4.md Q4-2 (item 1254, 100%).
- [ ] R48-Q4-3 — Qualidade dormente: eles escrevem o patamar (STREAMING_MEDIUM) por defeito e nunca o lêem no Core — o nosso programa não precisa de um campo de qualidade consumido pelo motor; se houver patamares, a escolha vive na UI/preset, não no caminho de quadro. Fonte: R48-Q4.md Q4-1 (item 1253, 95%).
- [ ] R48-Q4-4 — Mutexes mortos são peso morto: cada mutex tem de ter um bloqueador provado (censo como o desta frente); nunca inicializar um mutex que ninguém bloqueia. Fonte: R48-Q4.md Q4-3 (item 1255, 100%).

**OLHOS — barreira, locks, formato, triple-buffer, singleton, resoluções, verificação, arranque lazy (R48-OLHOS.md):**

- [ ] R48-OL-1 — Estágios paralelos com barreira por eventos (contador atómico + condição por estágio; o estágio de saída espera por todos antes de compor) — nunca barreira global que serialize o pipeline. Fonte: R48-OLHOS.md R48-OLHOS-1 (OL-13, item 1258, 100%).
- [ ] R48-OL-2 — Eventos de sincronização sem medição de tempo; profiling só por flag, como o gate por API deles. Fonte: R48-OLHOS.md R48-OLHOS-2 (OL-13, item 1258, 100%).
- [ ] R48-OL-3 — Lock múltiplo com ordem fixa + try-lock + desenrolar + yield (`SwitchToThread`); nunca bloquear em ordem variável. Fonte: R48-OLHOS.md R48-OLHOS-3 (OL-14, item 1259, 100%).
- [ ] R48-OL-4 — `try_lock` devolve o índice do lock ocupado (−1 = todos presos) para o chamador decidir o retry, em vez de um booleano cego. Fonte: R48-OLHOS.md R48-OLHOS-4 (OL-14, item 1259, 100%).
- [ ] R48-OL-5 — Tabela 2D [resolução × formato] de tipos de média pré-construídos; negociação por procura linear com comparação de GUIDs + formato; em match guardar só w/h/bpp/tamanho/flag-24bpp. Fonte: R48-OLHOS.md R48-OLHOS-5 (OL-15, item 1260, 95%).
- [ ] R48-OL-6 — A comparação de tipos ignora `bFixedSizeSamples`/`bTemporalCompression`/`lSampleSize`/`pUnk`, para aceitar variantes do mesmo formato. Fonte: R48-OLHOS.md R48-OLHOS-6 (OL-15, item 1260, 95%).
- [ ] R48-OL-7 — Registo de consumidores: mutex A para a lista + mutex B/slot de notificação/contador de watchers; broadcast só consumido pelo último watcher; timeout de 1 s + log de deadlock + limpeza de lock stale. Fonte: R48-OLHOS.md R48-OLHOS-7 (OL-16, item 1261, 95%).
- [ ] R48-OL-8 — Códigos de notificação: 2 = "lista mudou", 1 = "poke". Fonte: R48-OLHOS.md R48-OLHOS-8 (OL-16, item 1261, 95%).
- [ ] R48-OL-9 — Caminho de frame com triple-buffer + seqlock por slot (contador par/ímpar, retry até 2× se mudar durante a cópia); nunca mutex no caminho de frame. Fonte: R48-OLHOS.md R48-OLHOS-9 (OL-17, item 1262, 95%).
- [ ] R48-OL-10 — Header do frame partilhado: geometria + sentinel `0xffdeadff` para "não inicializado" + índice 0..2 + 3 contadores seqlock. Fonte: R48-OLHOS.md R48-OLHOS-10 (OL-17, item 1262, 95%).
- [ ] R48-OL-11 — Consumidor de frame partilhado como singleton global lazy (uma só instância por processo, inicialização thread-safe com guard), com o nome do objecto partilhado como GUID fixo; stream DirectShow e consumidor SHM são objectos separados. Fonte: R48-OLHOS.md R48-OLHOS-11 (OL-18, item 1263, 100%).
- [ ] R48-OL-12 — Oferecer exactamente as 12 resoluções (mesma ordem, mesmo default 640×360@30fps, intervalo 333333 × 100 ns); o formato corrente é um índice na tabela, não um par solto. Fonte: R48-OLHOS.md R48-OLHOS-12 (OL-19, item 1264, 90%).
- [ ] R48-OL-13 — Refresh de formatos re-lê o header publicado e reconstrói as tabelas; nunca inventar um formato que o produtor não anunciou. Fonte: R48-OLHOS.md R48-OLHOS-13 (OL-19, item 1264, 90%).
- [ ] R48-OL-14 — Verificação de modelos por hash SHA-256 (64 hex) guardado por slot, com o mesmo padrão (buffer por slot + comprimento 64 + capacidade 79); a verificação corre no load, não no caminho de frame. Fonte: R48-OLHOS.md R48-OLHOS-14 (OL-20, item 1265, 65%).
- [ ] R48-OL-15 — Inicializadores estáticos com registo de destructor no load (padrão atexit) para os objectos globais; um stub vazio é aceitável para tabelas sem cleanup. Fonte: R48-OLHOS.md R48-OLHOS-15 (OL-20, item 1265, 65%).
- [ ] R48-OL-16 — Arranque da câmara virtual lazy e idempotente (flag "inicializado", uma só vez; segunda chamada só loga e retorna OK); o registo do processo como consumidor acontece no arranque, não no primeiro frame. Fonte: R48-OLHOS.md R48-OLHOS-16 (OL-21, item 1266, 95%).

**PERGUNTAS — config de dump (R48-PERGUNTAS.md):**

- [ ] R48-PQ-1 — Config de dump de stream com o esquema `{enabled, dump_directory}` + pasta de dumps dedicada; os valores por defeito deles não nos fazem falta. Fonte: R48-PERGUNTAS.md (8)/74 (item 1292, 100%).
- (por referência) R48-PQ-2 — (17): o "over" por píxel deles é EXACTAMENTE o nosso (`dst + (src−dst)·A/255`, +0.5, truncar); YUV↔RGB é matmul 3×3 + offsets + clamp [0,255]; rotação de 180° é inversão de índices; blur e vinheta têm fórmulas copiáveis — nada de novo a implementar, a confirmação é que as nossas fórmulas são as mesmas que as deles. Fonte: R48-PERGUNTAS.md (17) (item 1295, 100%).

**RING — flip (R48-RING.md):**

- [ ] R48-RI-1 — `biHeight = altura × sinal de flip` (±1): o OBS pede −1, as apps 0x0100 pedem +1, desconhecidas +1; o gate/override do OBS em `0xe780` honra o flip pedido ("Overriding flip_y."). Fonte: R48-RING.md R48-1/R48-2/R48-6 (itens 1297–1298/1302, 100%).

**Traduções CPU (Rodada 49) — par 64 bits RGBA64/BGRA64, fábrica SourceReaderCallback, 4.º qword = 4 Bpp, Transfer/retarget/stream NvVFX, qualityMode = relight, CheckMediaType/DecideBufferSize, Output Bridge, tabela de paths, FrameConfig, ciclo App, descodificador da config, validador [MDFLIO]/CRC-32 (R49-*.md):**

**KE — par 64 bits RGBA64/BGRA64 (R49-KE.md):**

- [ ] R49-KE-1 — **[16-BITS] Empacotar RGBA/BGRA 16 bits na ordem certa: cada canal no seu `u16`, sem trocar as metades.** O nosso formato de trabalho é BGRA 8 bits, mas se algum dia houver um caminho 16 bits (por exemplo, entrada YUV 10/12 bits ou saída para um consumidor 16 bits), o pixel de 64 bits é 4×`u16` little-endian em ordem de memória `[B, G, R, A]` (BGRA) ou `[R, G, B, A]` (RGBA), com o alfa a 0 quando não há alfa — exactamente como o par 32 bits já faz (`[B, G, R, A=0]`). Erro que o Broadcast comete e que NÃO se repete: os escritores `YuvToRgbKernel<… RGBA64/BGRA64>` dele juntam as duas metades de 32 bits trocadas (`bfi.b64` com os operandos invertidos), de modo que o RGBA64 dele sai `[B, 0, R, G]` em vez de `[R, G, B, 0]`. Regra de implementação: montar primeiro a metade baixa (`B|G<<16` em BGRA, `R|G<<16` em RGBA) e a metade alta (`R` / `B` + alfa) como dois `u32` separados, e só depois juntar — e testar o empacotamento com um pixel de teste em que R, G e B sejam todos diferentes e não-nulos (por exemplo R=0x11, G=0x22, B=0x33), comparando os 8 bytes escritos com o esperado byte a byte. Fonte: PTX1 do Broadcast, execução simbólica R49-KE (`rodada49/r49_ke64_sym.py`); referência pública: NvCVImage Enumerations (`NVCV_RGBA` = Red, green, blue, alpha; `NVCV_BGRA` = Blue, green, red, alpha; a largura 16 bits vem de `NVCV_U16`). Fonte: R49-KE.md KE-1a (item 1324, 100%).
- [ ] R49-KE-2 — **[16-BITS] Nunca fazer OR de dois canais no mesmo slot: um canal por posição, sempre.** No caminho 16 bits do Broadcast, o escritor BGRA64 faz `or.b64` do B por cima dos bits onde o R já está (`G<<56 | (R|B)<<8` em 8 bits/componente; `G<<48 | (R|B)` em 16 bits), de modo que R e B se fundem num só byte e a cor original já não pode ser recuperada quando R ≠ B — o executor simbólico da R49-KE marca conflito nos 8 bits em todos os stores dos 6 kernels BGRA64. Regra para o nosso programa: o empacotamento de um pixel é sempre uma colocação de cada canal na sua posição disjunta (deslocamento + máscara, ou `prmt`/`bfi` com intervalos que não se sobrepõem), nunca um OR de dois valores que possam ocupar os mesmos bits; e o teste de empacotamento usa sempre R ≠ B (por exemplo R=0x11, B=0x33) para que uma colisão R|B seja visível no byte de saída. Fonte: PTX1 do Broadcast, execução simbólica R49-KE; referência pública: PTX ISA (`bfi` insere um campo de bits de `a` em `b`; `or` funde — não separa). Fonte: R49-KE.md KE-1b (item 1324, 100%).
- [ ] R49-KE-3 — **[16-BITS] Empacotar por metades nomeadas, não por OR final.** Quando um pixel de 64 bits for montado a partir de peças de 32 bits, dar nome às duas metades (`lo32`, `hi32`) e juntá-las com uma única inserção de campo (`lo32 | hi32<<32`), verificando que os intervalos de bits são disjuntos; nunca colar a última peça com um OR sobre um valor já montado — foi exactamente esse OR final que fundiu R e B no BGRA64 do Broadcast. Fonte: PTX1 do Broadcast, R49-KE (KE-1c). Fonte: R49-KE.md KE-1c (item 1324, 100%).
- [ ] R49-KE-4 — **[FORMATOS] Testar o round-trip escritor↔leitor para cada formato de pixel, com um pixel de teste assimétrico.** No Broadcast, o escritor BGRA64 e o leitor BGRA64 discordam em todas as posições de bits: o escritor emite `G<<56 | (R|B)<<8` e o leitor espera `[B, G, R, A]` com B nos bits 0..15, G nos 16..31 e R nos 32..47 — um round-trip YUV→RGB→YUV por BGRA64 não preserva a imagem. Regra para o nosso programa: para cada formato de pixel suportado (BGRA 8 bits hoje; 16 bits se vier a existir), o teste de formato escreve um pixel conhecido (R, G e B todos diferentes, por exemplo 0x11/0x22/0x33) pelo caminho de escrita, lê-o de volta pelo caminho de leitura e compara os três canais — o teste falha se qualquer canal mudar de posição, desaparecer ou fundir-se com outro. Um formato só se considera suportado quando o round-trip passa. Fonte: PTX1 do Broadcast, R49-KE (KE-1d); referência pública: NvCVImage Enumerations (`NVCV_BGRA` = Blue, green, red, alpha). Fonte: R49-KE.md KE-1d (item 1324, 100%).
- [ ] R49-KE-5 — **[16-BITS] Conversão 8↔16 bits: byte alto nos dois sentidos.** Se o nosso programa vier a aceitar YUV 16 bits (10/12 bits em contentor 16 bits) ou a emitir RGB 16 bits, a conversão é: 8→16 bits por `v<<8` (byte alto, byte baixo a 0 — a convenção do Broadcast) e 16→8 bits por `v>>8` (byte alto — como o caminho `ushort→BGRA32` dele faz correctamente). Não usar `v*257` nem o byte baixo sem uma decisão explícita registada, porque muda todos os valores de cor em 1/255. Fonte: PTX1 do Broadcast, R49-KE (KE-1e). Fonte: R49-KE.md KE-1e (item 1324, 100%).

**Q1 — fábrica SourceReaderCallback, sítios, telemetria (R49-Q1.md):**

- [ ] R49-Q1-1 — Enumerar as câmaras com o fluxo Media Foundation do Broadcast: `MFCreateAttributes` → `SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)` → `MFEnumDeviceSources(&array, &count)`; por dispositivo, ler `MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME` e `MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK` com `IMFActivate::GetAllocatedString` (o nome para mostrar ao utilizador, o symbolic link como identificador único); criar a media source com `IMFActivate::ActivateObject(IID_IMFMediaSource, &pSource)`; caminho alternativo quando já se conhece o symbolic link: `MFCreateSourceResolver` + `CreateObjectFromURL(symbolicLink, MF_RESOLUTION_MEDIASOURCE, NULL, &type, &pSource)`. O nosso programa usa exactamente estas APIs MF — é padrão Windows, não lógica proprietária — e guarda o symbolic link por dispositivo para re-seleccionar a mesma câmara entre sessões. Fonte: R49-Q1.md Q1-T1 (item 1327, 100%).
- [ ] R49-Q1-2 — Organizar a captura como o Broadcast: um objecto callback por fonte de vídeo que implementa `IMFSourceReaderCallback` (`OnReadSample` / `OnFlush` / `OnEvent`, com `OnFlush`/`OnEvent` a devolver `S_OK` quando não usados) e herda de uma base de estado que guarda a lista de modos (w, h, num, den) e o modo corrente; o callback recebe a `IMFMediaSource` activada e anexa-a pela base (`SourceReaderBase`); o índice do modo corrente é resolvido por correspondência (w, h, fps) na lista, com wildcard de fps. No nosso programa (CPU), a mesma separação: o callback assíncrono só recebe amostras e a base guarda modos/estado — nada de lógica de captura dentro do processamento de olhos. Dispositivos DirectShow (legado) usam um callback irmão (`ISampleGrabberCB` + mesma base); no Windows 10/11 só precisamos do caminho MF. Fonte: R49-Q1.md Q1-T2 (item 1328, 100%).
- [ ] R49-Q1-3 — O Broadcast carrega dinamicamente `NvTelemetry64.dll` (`LoadLibrary` + `GetProcAddress` de 25 exports: `InitializeTelemetryStandalone_2`, `UninitializeTelemetry`, `SubscribeForTelemetryNotifications` / `UnsubscribeFromTelemetryNotifications`, `NvTelemetrySendEvent(_2)`, `NvTelemetrySendAnonymousEvent(_2)`, `NvTelemetrySendFeedback_2..5`, actividades, consentimentos, `DeviceId`, `SetDistributedTracingState`), inicializa com (deviceId, configFilePath) e subscreve notificações com um callback de 6 eventos; no teardown faz `UnsubscribeFromTelemetryNotifications(handle)` e `UninitializeTelemetry()` e `FreeLibrary`. O NOSSO programa NÃO tem telemetria: nada de DLL externa, nada de envio de eventos, nada de subscrição, nada de `Telemetry_config.json` — o programa é local, sem rede, e qualquer diagnóstico futuro tem de ser local e opt-in. Esta entrada existe para registar o que NÃO se copia. Fonte: R49-Q1.md Q1-T3 (item 1329, 100%).
- [ ] R49-Q1-4 — Na configuração da source reader o Broadcast só aceita RGB32 (o array local de tentativas é `{RGB32, Base}` mas o limite compilado só usa `[0]` = RGB32; ver R48-Q1-3). O nosso programa, ao negociar o media type da câmara, deve pedir RGB32 em primeiro lugar e saber que o Broadcast não faz fallback para Base neste caminho — se a câmara não oferecer RGB32 nativo, é o conversor MF que trata a conversão, não um segundo modo. Fonte: R49-Q1.md Q1-T4 (item 1327, 100%).

**Q2 — 4.º qword = 4 Bpp (R49-Q2.md):**

- [ ] R49-Q2-1 — Captura em memória: o registo de captura deles é `{tamanho, largura, altura, bytes_por_pixel=4, ponteiro_para_bytes, id_do_efeito}` — o 4.º campo é a constante 4 (bytes por pixel = 4 canais RGBA, 8-bit) e NÃO é stride nem formato: o stride é `largura*4` e o buffer tem `largura*altura*4` bytes. O nosso registo de captura deve guardar `bytes_por_pixel = 4` como constante e calcular `stride = largura*4` e `tamanho = largura*altura*4` a partir dela — nunca guardar o stride como campo nem o derivar de um formato. Antes de entregar o quadro ao resto do programa, trocar os canais R↔B de cada pixel (BGRA→RGBA, in-place, como o `0x180095210` deles: por linha, `largura` pixels de 4 bytes, `buffer[0] ↔ buffer[2]`), porque o consumidor (canvas/JS) é RGBA e o pipeline trabalha em BGRA. Fonte: R49-Q2 (Core `NvBroadcastCore.dll`: escritores `0x180032c57` e `0x18003d7b1`; `0x180095210`; `0x180097e90`). Fonte: R49-Q2.md (item 1331, 100%).

**Q3 — presets, Transfer, retarget, stream, R = fps, nó 21 (R49-Q3.md):**

- [ ] R49-Q3-1 — o nosso enum de presets tem 23 entradas (0–22) com os códigos de 3 letras, mas o builder só constrói 9 — os outros 14 existem no enum como "pedidos sem construtor" e o reconcile ignora-os (nunca cria stage para eles); cada preset construído regista o seu nome de efeito provado (MSK = GreenScreen + NPP_RESIZE; AF = FACE_TRACK; BLR = NPP_BLUR; DNO = Denoising; EC = GazeRedirection; PFG = PBG = Transfer; VIG = EFFECT_VIGNETTE; VKL = EFFECT_STUDIO_RELIGHTING); a lookup de preset usa FNV-1a dos 4 bytes do id, igual à deles; o id 5 é tratado à parte como flag "vsrEnabled" no retarget de resolução. Fonte: R49-Q3.md Q3-1 (item 1337, 85%).
- [ ] R49-Q3-2 — o nosso nó Transfer é UM só efeito com UM só `Setup`, instanciado duas vezes (foreground id 12, background id 13): o `Setup` guarda o parâmetro recebido em `nó+0x18` e delega ao feature, propagando o `NvCV_Status` com a string de erro; o que distingue as duas instâncias é o id de tipo (guardado no stage) e a entrada de parâmetros da lista de efeitos vinculada a cada uma — nunca um segundo `Setup` nem um segundo nome de efeito; o `Setup` por omissão dos tipos sem implementação é um stub que retorna 0. Fonte: R49-Q3.md Q3-2 (item 1338, 85%).
- [ ] R49-Q3-3 — o nosso `EffectCombinationUpdate` destrói o cache de estado do node manager antes de reconstruir a combinação de efeitos: percorre a lista de stages, faz teardown de cada stage com o graph manager, liberta-o e põe o ponteiro a zero, depois liberta os nós da lista e repõe a cabeça; a destruição corre em três ramos — guarda de cache obsoleto (com log "Previous node manager state cache not cleared - destroying now"), caminho de zero efeitos (antes do stop-processing-and-clear) e sempre após o reconcile; se o reconcile falhar, salta o eager load do frame-gen com log. Fonte: R49-Q3.md Q3-3 (item 1339, 100%).
- [ ] R49-Q3-4 — o nosso retarget corre sob o mutex do processador-local e tem 4 passos por ordem — (1) retarget do Node Manager com o desc48 novo (o FaceTrack recebe o aspecto `desc+0x18 / desc+0x20` como float e cada nó recebe o seu `Setup` com o payload da entrada); (2) retarget de cada grafo retido (drenar o stream, reset/recriar/re-inicializar os nós de pós-processamento e os sensíveis à resolução, realocar o buffer temporário); (3) retarget dos buffers de pós-processamento com validação da máscara AIGS; (4) libertar o mutex; cada falha regista o seu erro com o nome do nó, sem abortar os passos seguintes. Fonte: R49-Q3.md Q3-4 (item 1340, 95%).
- [ ] R49-Q3-5 — o nosso reconciliador de pós-processamento faz diff por nome entre a lista desejada e a lista viva — conta duplicados por nome, cria os nós em falta pelo nome (com log "Added post-process node: <nome>"), destrói os nós vivos sem correspondência (com log "Removed" e erro "Could not destroy removed post-process node" se falhar), e só no fim substitui os vectores vivos pelos novos de uma vez; se uma criação falhar, descarta os nós já criados com "Discarding" e deixa o grafo vivo intacto; lista viva nula devolve -12. Fonte: R49-Q3.md Q3-5 (item 1341, 95%).
- [ ] R49-Q3-6 — o nosso rebind de stage compara um snapshot de 16 bytes guardado no stage com os 6 campos da nova config (4 inteiros + 2 bytes + byte de validade); se nada mudou, só actualiza o ponteiro da config e regista "Rebound" com o id do tipo e o kind; se mudou e há mais de 1 nó, realoca o buffer temporal do grafo (com erro "Error rebinding node graph temporary buffer" se falhar); em qualquer caso refaz as ligações entre nós (primeiro sem entrada, último a apontar para a config do stage, restantes para o contexto do grafo); a flag "sujo" do stage é pegajosa — uma vez suja, só a recriação a limpa; criar-se-faltar / revincular-se-existir, nunca recriar por mudar um parâmetro. Fonte: R49-Q3.md Q3-6 (item 1342, 95%).
- [ ] R49-Q3-7 — o nosso programa tem DOIS tipos de stream com ciclos de vida separados — o stream de stage (cria no nascimento do stage, destrói no teardown depois de drenar) e o stream de feature (cria no init do feature/worker, destrói na saída do worker ou no stop-processing-and-clear, também depois de drenar); nunca partilhar um stream entre stage e feature; o worker de frame-gen detém o seu próprio stream do arranque à saída; o processador-local detém um stream de feature próprio (`+0x1c0`) criado no Basic init e destruído no stop-processing-and-clear. Fonte: R49-Q3.md Q3-7 (item 1343, 95%).
- [ ] R49-Q3-8 — o nosso processador-local guarda o fps como racional (numerador e denominador em dois `u32`, inicializados a 0, com retorno 0,0 se algum for 0); o `ResolutionRetarget` é o único escritor — copia o racional do modo novo para os dois campos, recalcula a janela de latências como `(long)(fps × 5,0)`, redimensiona o vector da janela para esse tamanho e repõe soma e índice a zero, e refresca o fps inteiro do campo de modo; a divisão inteira do racional tem defeito 30 quando o quociente é 0; o aspecto do FaceTrack usa outro par de campos do descritor (`+0x18/+0x20`), nunca o racional do fps. Fonte: R49-Q3.md Q3-8 (item 1344, 90%).
- [ ] R49-Q3-9 — o nosso reconcile poda explicitamente os ids de nó sem construtor — se o conjunto desejado trouxer o id 21 (`PVSR`), o reconcile apaga a entrada do mapa (decrementa o tamanho, liberta a entrada de 0x2d0 B) em vez de lhe criar stage; o builder e o reconcile concordam: nenhum stage é criado para ids sem lookup no builder; registar o id 21 no enum como "pedido sem construtor, podado no reconcile". Fonte: R49-Q3.md Q3-9 (item 1345, 95%).

**Q4 — qualityMode = relight, 5 funções 0x21fxxx, compositor 0x136910 (R49-Q4.md):**

- [ ] R49-Q4-1 — Relight — modo de qualidade (booleano, defeito true): o Broadcast tem um parâmetro booleano "qualityMode" no efeito de vídeo relight (não é áudio nem a qualidade 21 do VSR), com defeito true no JS (getEffectDefaultValues, inputType "relight"); no caminho de ficheiro o JS copia-o verbatim para entry.relight só quando é booleano e o .node guarda-o numa struct nativa em +0x128, entregue via NVMXNCLT_SetObject. No nosso programa (CPU): expor um toggle "Qualidade do relight" (on/off, defeito ON) no painel do relight, ao lado de intensidade/força especular/ângulo; guardar o booleano no perfil; quando OFF, o relight usa o caminho barato (menos amostras / resolução interna menor do mapa de luz, sem mudar a interface); medir ms/frame nos dois estados nos 7 vídeos e registar a diferença; o efeito exacto do toggle dentro do motor Maxine é DESCONHECIDO (decisão interna da DLL NVVideoEffects.dll), por isso o nosso toggle documenta-se como "modo barato vs modo completo" e não como réplica exacta do custo dele. Fonte: R49-Q4 (Q4-1), app.asar main.9a096b52.js _0xe29aae + getEffectDefaultValues, .node parser 0x180005f3a0 struct+0x128. Fonte: R49-Q4.md Q4-1 (item 1346, 98%).
- [ ] R49-Q4-2 — File preview worker — conclusão-por-erro sob mutex, só se o quadro ainda for o corrente: o Broadcast tem 5 lambdas de erro do file preview worker ([MDFLIO], __LINE__ 279/283/287/293/297) que registam a mensagem ("ran out of memory" −21, "failed unexpectedly" 0xffffdc6b, "failed with an unknown exception" 0xffffdc6b, "allocation failed" −21, "could not start" 0xffffdc6d), libertam o COM (excepto "unknown exception") e, sob o mutex da fila (+0x138), só escrevem o erro (+0x1c0) e +0x194=1 se o quadro ainda for o corrente (+0x1a8); as 3 primeiras passam antes por um helper que zera +0x19c/+0x1a0, as 2 últimas (falha de alocação / arranque) não. No nosso programa (CPU): o worker de pré-visualização de ficheiro deve ter o mesmo contrato — erro registado com tag, COM/ponteiro libertado, e escrita do estado de erro SÓ sob mutex e SÓ se o quadro com erro ainda for o quadro corrente (evita escrever erro de um quadro já substituído); distinguir "falha de alocação/arranque" (sem estado prévio a zerar) de "falha a meio" (zera +0x19c/+0x1a0 antes). Fonte: R49-Q4 (Q4-2a), Core 0x21f770/880/990/cb0/db0, asm + Ghidra. Fonte: R49-Q4.md Q4-2 (item 1347, 100%).
- [ ] R49-Q4-3 — File preview worker — invocador das lambdas de erro (DESCONHECIDO no Broadcast): no Core não há nenhum call/jmp/lea para as 5 lambdas de erro [MDFLIO] nem ponteiros LE64 para elas; as RVAs só aparecem numa tabela ordenada de 1.642 RVAs em .rdata (índice de 0x21f770 = 1571) e na .pdata — a tabela não é a guarda CFG (GuardCFFunctionTable=0). Hipótese não provada: invocação via std::function/fila de tarefas. No nosso programa (CPU): NÃO copiar este padrão às cegas — o nosso worker de ficheiro deve ter o invocador de erro EXPLÍCITO e rastreável (chamada directa ou fila com registo do sítio que enfileirou), para que um erro de pré-visualização nunca fique sem chamador identificável; se um dia adoptarmos lambdas adiadas, guardar o sítio de construção junto da captura. Fonte: R49-Q4 (Q4-2b), Core 0x21f770/880/990/cb0/db0 + tabela RVA 0x18026f25c. Fonte: R49-Q4.md Q4-3 (item 1348, 100%).
- [ ] R49-Q4-4 — Compositor — inicialização preguiçosa dos 4 buffers de saída (BGRA w×h, preto opaco): o Broadcast inicializa o compositor/pós-processamento uma só vez (flag +0x1d0; se já inicializado ou com stream, retorna 0): cria o stream, aloca 4 imagens BGRA U8 chunky com a largura/altura do formato — saída composta GPU, saída composta CPU, saída de pós-processamento GPU e saída de pós-processamento CPU em memória pinned (para leitura rápida pela CPU) — e limpa a imagem composta GPU a preto opaco (0xFF000000 por pixel, pitch×altura dwords); qualquer falha de alocação regista "[ERR] [...]" e retorna 2, e só a falha do 4.º bloco desaloca o 3.º. No nosso programa (CPU): o compositor deve alocar os seus 4 buffers (composta, composta CPU, pós-processamento, pós-processamento CPU) UMA vez, de forma preguiçosa, no tamanho do quadro (w×h do formato activo), todos BGRA 8-bit; limpar a composta a preto opaco (0xFF000000) antes do primeiro uso; no nosso caso os 4 vivem em RAM (sem GPU), e o "pinned" traduz-se por um buffer alinhado/reutilizado sem realocação por quadro; falha de alocação regista e aborta a inicialização com código 2, sem desalocar os anteriores excepto o par GPU de pós-processamento. Fonte: R49-Q4 (Q4-3a), Core 0x136910, asm + Ghidra + NvCVImage API Guide (Alloc/Create). Fonte: R49-Q4.md Q4-4 (item 1349, 100%).
- [ ] R49-Q4-5 — Compositor — o inicializador recebe sempre uma CÓPIA do formato da sessão, nunca o original: no Broadcast os 3 sítios que chamam o inicializador do compositor (reconcile ×2 e retarget do compositor) copiam primeiro os 48 bytes do desc48 da sessão (sessão+0x188) para a pilha e passam o endereço da cópia; o inicializador só lê w/h da cópia (+0x8/+0xc) e nunca escreve nela. No nosso programa (CPU): a função que aloca os buffers do compositor deve receber uma cópia por valor do formato activo (largura/altura), nunca um ponteiro para o formato vivo da sessão — assim uma mudança de formato a meio da inicialização não corrompe as alocações; o reconcile e o retarget chamam-na com a cópia e com a condição "só se o formato ainda não foi aplicado". Fonte: R49-Q4 (Q4-3b), Core 0x136910, sítios 0x126525/0x127385/0x138891 (+0x122ae7 via F122 0x122460). Fonte: R49-Q4.md Q4-5 (item 1350, 100%).
- [ ] R49-Q4-6 — Formato da sessão — desc48 interno montado a partir do formato externo (marcadores 0 e 3, fps 30/1): no Broadcast o formato que chega de fora (w, h, fpsNumerador com defeito 30, fpsDenominador com defeito 1) é copiado para a sessão e remontado como desc48 interno de 48 bytes com dois dwords marcadores (0 e 3) à frente e o resto deslocado de 4 bytes (w em +0x08, h em +0x0c, fps em +0x10/+0x14); o aplicador do formato copia esse desc48 para um vector de elementos de 80 bytes, calcula fps (defeito 30), e cria uma imagem BGR U8 em CPU por elemento e uma imagem BGR U8 em GPU para a sessão (NvCVImage_Create, alinhamento 1). No nosso programa (CPU): manter DOIS formatos — o formato externo (o que a câmara/UI pede: w, h, fps 30/1 por defeito) e o formato interno da sessão (o externo + marcadores, com w/h/fps nas posições fixas); a montagem faz-se num só sítio (o aplicador de formato), que também reinicia a janela de latências e cria as imagens de trabalho BGR (em RAM, sem GPU); nunca deixar outro código escrever directamente no formato interno. Fonte: R49-Q4 (Q4-3c), Core F122 0x122460 + 0x121d30 + 0x131e40 + Create 0x11d600. Fonte: R49-Q4.md Q4-6 (item 1351, 90%).
- [ ] R49-Q4-7 — Dependências — nada de DLLs Maxine no nosso programa (CPU puro): o Broadcast não traz NvCVImage/NvVFX dentro do pacote — carrega em runtime NVVideoEffects.dll e NVCVImage.dll de %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\ (ou da env NV_VIDEO_EFFECTS_PATH) e nvcuda.dll para o CUDA driver API; as funções são resolvidas por nome (GetProcAddress) através de thunks de delay-load próprios. No nosso programa (CPU): NÃO depender de nenhuma DLL Maxine/NVIDIA — as operações equivalentes (alocar imagem BGRA, limpar a preto opaco, compor) fazem-se com as nossas próprias funções em RAM (alocação alinhada, memset por pixel); registar explicitamente que o nosso compositor não carrega DLLs externas em runtime, para o programa continuar a funcionar no PC do Tony sem nenhum runtime NVIDIA instalado. Fonte: R49-Q4 (Q4-3d), Core loaders 0x11c6c0/0x11cb30/0x1adda0 + tabela de nomes 0x180244890. Fonte: R49-Q4.md Q4-7 (item 1352, 100%).

**OLHOS — CheckMediaType, DecideBufferSize, CFG stub, Output Bridge, tabela de paths, hash = chave da config (R49-OLHOS.md):**

- [ ] R49-OL-1 — Negociação de formato DirectShow (CheckMediaType vs SetFormat): o pin de saída da câmara virtual valida o formato pedido em CheckMediaType (índice 8 da vtable CBaseOutputPin/CSourceStream): bloqueia a critical section do filtro, obtém o tipo corrente via GetMediaType(CMediaType*), compara AM_MEDIA_TYPE por igualdade e devolve E_FAIL (0x80004005) se não houver match, S_OK se houver. SetFormat é outro método (IAMStreamConfig, índice 3): recebe AM_MEDIA_TYPE*, valida, aplica via rotina interna que reconstrói o VIDEOINFOHEADER + CMediaType e compara w/h com o formato corrente. No nosso programa (CPU, <33 ms/frame): separar as duas coisas — (1) CheckMediaType: aceitar só o formato exacto que o nosso pipeline produz (mesmo subtype GUID, mesmo VIDEOINFOHEADER w/h/bpp/intervalo), rejeitar o resto com E_FAIL sem tocar no pipeline; (2) SetFormat: só aceitar quando parado (ou reconectar), reconstruir o VIDEOINFOHEADER (biSize=40, biWidth/biHeight do rect corrente, biBitCount da tabela de formatos, biSizeImage = ((bpp*w+31)>>3 & ~3) * |h|) e o CMediaType (majortype=MEDIATYPE_Video, subtype=GUID da tabela, formattype=FORMAT_VideoInfo, lSampleSize=biSizeImage, bFixedSizeSamples=(biSizeImage!=0)) antes de o expor como formato nº 0 em GetMediaType. Fonte: R49-OLHOS.md OL-1 (item 1353, 100%).
- [ ] R49-OL-2 — DecideBufferSize (alocador DirectShow): o pin decide o tamanho dos buffers em DecideBufferSize (CBaseOutputPin, virtual puro na base — o slot da base é o stub _purecall; só a derivada implementa): cBuffers=1, cbBuffer = tamanho do frame corrente (biSizeImage, vindo de *(this+0xb8)+0x44), e chama IMemAllocator::SetProperties; se SetProperties falhar, log "setting alloc prope failed"; se o alocador devolver cbBuffer menor que o pedido, log "allocator unsuitable" + E_FAIL. No nosso programa (CPU, <33 ms/frame): implementar DecideBufferSize com 1 buffer do tamanho exacto do frame (biSizeImage = stride 4-byte-aligned × |altura| × bpp/8), sem alocar por frame — reutilizar o mesmo buffer; rejeitar alocadores que devolvam menos que o pedido em vez de aceitar e corromper o frame; manter o custo desta decisão fora do caminho por-frame (só na conexão). Fonte: R49-OLHOS.md OL-2 (item 1354, 100%).
- [ ] R49-OL-3 — SetMediaType (guardar o tipo acordado): o pin guarda o media type acordado em SetMediaType (vtable índice 9, CBasePin, virtual): a implementação base copia o AM_MEDIA_TYPE para o membro CMediaType do stream (objecto+0xE0) via CMediaType::Set (deep copy); a derivada só acrescenta o lock da critical section do filtro à volta da chamada base. No nosso programa (CPU): guardar o tipo acordado numa cópia profunda (não guardar o ponteiro do chamador), sempre sob o mesmo lock que protege o formato corrente; o SetMediaType nunca aloca por frame nem toca no pipeline — só actualiza o estado que CheckMediaType/GetMediaType/DecideBufferSize lêem. Fonte: R49-OLHOS.md OL-3 (item 1355, 95%).
- [ ] R49-OL-4 — CMediaType::Set (cópia profunda do formato): guardar um media type é sempre deep copy — libertar o pbFormat antigo (CoTaskMemFree) e o pUnk antigo (Release), copiar os 0x58 B do cabeçalho AM_MEDIA_TYPE, alocar novo pbFormat (CoTaskMemAlloc; NULL → E_OUTOFMEMORY), memcpy do format block, AddRef do pUnk novo; this==pmt → S_OK imediato. No nosso programa (CPU): nunca guardar ponteiros de AM_MEDIA_TYPE alheios — copiar sempre; o pbFormat (VIDEOINFOHEADER, 88 B) vive junto ao CMediaType e é realocado só quando o tamanho muda (se o tamanho pedido for igual ao actual, devolver o buffer existente sem realocar); medir esta cópia fora do caminho por-frame (só em SetFormat/CheckMediaType). Fonte: R49-OLHOS.md OL-4 (item 1356, 95%).
- [ ] R49-OL-5 — Aplicador de formato (reconstruir VIDEOINFOHEADER + CMediaType): quando o formato muda (SetFormat), reconstruir tudo a partir do estado corrente num só sítio: VIDEOINFOHEADER de 88 B com rcSource/rcTarget a zeros, AvgTimePerFrame = intervalo corrente (100 ns; 333333 = 30 fps), BITMAPINFOHEADER com biSize=40, biWidth/biHeight do rect de crop corrente, biBitCount da entrada da tabela de formatos (WORD baixa do DWORD a +0x10 da entrada de 20 B), biPlanes=1, biSizeImage = ((bpp*w+31)>>3 & ~3) * |h|; CMediaType com majortype=MEDIATYPE_Video (73646976-0000-0010-8000-00aa00389b71), subtype=GUID da entrada da tabela (16 B), formattype=FORMAT_VideoInfo (05589f80-c356-11ce-bf01-00aa0055595a), lSampleSize=biSizeImage, bFixedSizeSamples=(biSizeImage!=0), bTemporalCompression=0. No nosso programa (CPU, <33 ms/frame): centralizar esta reconstrução numa única função "apply_format" chamada só em SetFormat (nunca por frame); a tabela de formatos é {GUID subtype, DWORD biBitCount} por entrada de 20 B; o rect de crop e o intervalo vivem no estado do stream, não na tabela. Fonte: R49-OLHOS.md OL-5 (item 1357, 100%).
- [ ] R49-OL-6 — Alocador do format buffer + tamanho DIB: o buffer do VIDEOINFOHEADER (88 B) é gerido por um alocador "só realoca se o tamanho mudar" (se size actual == pedido, devolver o existente; senão CoTaskMemAlloc novo, CoTaskMemFree do antigo; NULL → devolver o antigo se for maior, senão NULL); o tamanho da imagem é biSizeImage = ((bpp*largura+31)>>3 & ~3) * |altura| (stride alinhado a DWORD, sinal negativo se a altura for negativa = imagem bottom-up). No nosso programa (CPU): reutilizar o buffer do formato entre SetFormats com o mesmo tamanho; calcular o stride uma vez por formato (nunca por frame); tratar altura negativa (bottom-up) invertendo o sinal do tamanho, sem copiar o frame. Fonte: R49-OLHOS.md OL-6 (item 1358, 100%).
- [ ] R49-OL-7 — Control Flow Guard não é sincronização: o endereço 0x1802162d0 do Core não é um primitivo de espera — é o stub no-op (jmp *%rax) do __guard_dispatch_icall do Control Flow Guard (o loader preenche o ponteiro GuardCFDispatchFunctionPointer no load-config; como GuardCFFunctionTable=0 e as DllCharacteristics não têm GUARD_CF, o CFG não está activo para esta imagem e o stub fica como no-op). Todas as chamadas indirectas passam por ele por instrumentação do compilador, não por lógica do programa. No nosso programa (CPU): não confundir stubs de mitigação do compilador (CFG, guard checks) com primitivos de sincronização — ao inspeccionar um binário, resolver sempre o load-config (GuardCFCheck/GuardCFDispatch/GuardFlags) antes de atribuir significado a um thunk de 2 bytes; a sincronização real aqui é outra (spinlock interprocess com backoff, ver entrada do Output Bridge). Fonte: R49-OLHOS.md OL-7 (item 1359, 100%).
- [ ] R49-OL-8 — Notificação inter-processo por slot (código 1 vs código 2): o bloco SHM entre o Core e a câmara virtual tem um slot de notificação (bloco+0x8) com dois códigos — 1 = evento para UM watcher (consome-o o primeiro watcher que o vir) e 2 = broadcast "a lista mudou" (só o ÚLTIMO watcher o consome, para todos o verem); a vcam só produz o código 2 (via 0x17960, com backoff e cmpxchg quando o slot está ocupado); o produtor do código 1 não existe no Core nem na vcam (busca exaustiva: zero escritores de 1 no slot) — ou vive noutro processo (a aplicação) ou é vestigial. No nosso programa (CPU): desenhar a notificação entre processos com a mesma distinção — evento dirigido (um consumidor trata) vs broadcast (todos os consumidores têm de ver a mudança de lista) — e documentar QUEM produz cada código no mesmo sítio onde se documenta quem o consome; nunca deixar um código sem produtor identificado (se um código só existe no consumidor, marcá-lo como vestigial e não o usar). Fonte: R49-OLHOS.md OL-8 (item 1360, 100%).
- [ ] R49-OL-9 — Output Bridge inter-processo (Boost.Interprocess): o Core expõe a câmara virtual por um bloco SHM de 0x818 B com dois mutexes inter-processo (A em +0x0, B em +0x4 — spinlock com backoff: spin, yield, Sleep(1) com deadline QPC), um slot de notificação (+0x8: 0= nada, 1= evento para um watcher, 2= broadcast "lista mudou"), um contador de watchers (+0xc) e duas listas de PIDs (máx 256 cada): "DLL loaded" (contador +0x10, lista +0x14) e "streaming active" (contador +0x414, lista +0x418), com espelhos locais no objecto e diff por ciclo (eventos 1–6: PID entrou/saiu de cada lista, primeiro/último consumidor; callback registado pelo app, NULL → 0xfffff05f). Um thread "App Tracker" consome as notificações e reconcilia as listas; outro thread "VDC Monitor" vigia se há consumo de vídeo. No nosso programa (CPU, <33 ms/frame): se precisarmos de expor o nosso feed a outro processo (OBS Virtual Camera), usar o mesmo desenho — um bloco SHM pequeno com 2 mutexes + slot de notificação + listas de PIDs com cap — e NUNCA bloquear o caminho por-frame à espera de um watcher: o tracker corre num thread próprio com spin-wait + Sleep(1), e o produtor só escreve o slot com cmpxchg quando está a 0 (sem libertar o mutex B no handoff — ver entrada do notificador 0x17960). Fonte: R49-OLHOS.md OL-9 (item 1361, 100%).
- [ ] R49-OL-10 — Watchdog "há alguém a consumir o vídeo?" (VDC Monitor): o Core tem um thread watchdog com 3 estados (1= à espera de consumo, 2= consumo após inactividade curta, 3= consumo activo) que espera numa condition variable com deadlines (limiares em obj+0x18a8/0x18a8..0x18ac ×1000) e distingue "consumido", "não consumido há muito tempo" e "sink activo mas sem dados produzidos há pouco — tentar recomeçar o streaming"; usa uma janela de 300 eventos para só logar a primeira transição e timestamps "nunca" (0x7ffffffffffffffe) até ao primeiro frame. No nosso programa (CPU): ter um watchdog equivalente fora do caminho por-frame — um thread que espera com timeout (nunca busy-wait) e só muda de estado (parar/retomar o streaming, avisar o utilizador) quando o consumo pára por mais que o limiar; distinguir "ninguém a consumir" de "a consumir mas sem dados novos" (o segundo caso é o nosso: o pipeline produz, mas o consumidor não lê — aí recomeça-se o streaming em vez de se parar). Fonte: R49-OLHOS.md OL-10 (item 1362, 95%).
- [ ] R49-OL-11 — Tabela de paths de instalação (15×260 B, slot 0 = override): o Core guarda os paths de instalação numa tabela global de 15 slots de 260 B (ANSI, NUL-terminated) com cabeçalho de 8 B {0, −1}; o slot 0 é o path base — cada loader de DLL (NVCVImage.dll, NVVideoEffects.dll, nvARPose.dll, nppidei64_12.dll com fallback _11, nppig64_12.dll) lê o slot 0 e, se estiver vazio, usa a variável de ambiente (NV_VIDEO_EFFECTS_PATH / NV_AR_SDK_PATH, com o valor especial "USE_APP_PATH") ou o default %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\ (ou NVIDIA AR SDK\), faz SetDllDirectoryW, guarda o path num global de 0x104 WCHARs e carrega a DLL por PathAppendW + LoadLibrary; os slots 1–14 nunca são lidos individualmente — só copiados em bloco (0xF3C) para o objecto do grafo no reconcile. No nosso programa (CPU): não inventar uma "tabela de modelos" — o que o original tem é uma tabela de PATHS; replicar o mecanismo de localização: (1) um slot de override (variável de ambiente ou configuração) para o directório dos modelos/DLLs; (2) default sensato quando vazio; (3) SetDllDirectoryW (ou equivalente) antes de carregar; (4) um global com o path resolvido para os logs de erro ("An error occured while loading X dll. Error = … Path = …"); (5) os restantes slots ficam reservados e a zeros — não lhes atribuir semântica sem prova. Fonte: R49-OLHOS.md OL-11 (item 1363, 100%).
- [ ] R49-OL-12 — Snapshot da tabela de paths no grafo + categorias de modelos (Face Gaze Warp): no reconcile do grafo, a tabela de paths é copiada em bloco (0xF3C = 15×260 B) para dentro do objecto do grafo (offset +0x129) com uma flag "snapshot presente" em +0x128, mas só quando um flag do objecto (+0x1c8) está posto — o grafo trabalha sobre o snapshot, não sobre a tabela global; o objecto de sessão nasce com a sua cópia a zeros (ctor) e constrói as strings das categorias de modelos: "Green Screen Models" (nvbcast_vfx_gs), "Face Detection Models" (nvbcast_ar_fd), "Low Light Webcam Denoise Models" (nvbcast_vfx_lld), "Face Gaze Warp Models" (nvbcast_ar_gw — o efeito de olhar), "Studio lighting models" (nvbcast_vfx_rl). No nosso programa (CPU): copiar o mesmo desenho — (1) o grafo/effect-pipeline recebe um snapshot imutável da configuração (paths + categorias) no momento do reconcile, com flag de validade, em vez de ler um global mutável por frame; (2) as categorias de modelos são strings fixas ("Face Gaze Warp Models" para o nosso efeito); (3) a cópia em bloco é feita uma vez por reconcile (custo fora do caminho por-frame); (4) o nosso efeito de olhar chama-se internamente "gaze warp" como o deles, mas a implementação é nossa (redesenhar, não mover píxel — Path A "iris transplant" primeiro). Fonte: R49-OLHOS.md OL-12 (item 1364, 95%).
- [ ] R49-OL-13 — Hash fixo 8257aa14… (chave esperada, não hash por-modelo): o Core tem SEIS cópias estáticas idênticas de uma constante de 64 hex chars (formato SHA-256, "8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd"), cada uma um std::string (heap 0x50 B, size 64, capacidade 79) construído no arranque e libertado na saída; a 4ª cópia é usada pelo plugin de áudio (NvAFXPLUGIN_GetNextBestEndpoint) como agulha de busca nos nomes dos audio endpoints, e a 6ª é passada como valor esperado a um helper de verificação (com validação de dígitos hex); as outras não têm leitores no Core. Não é um hash calculado por modelo — é uma chave fixa. No nosso programa (CPU): se precisarmos de um identificador fixo (ex.: para validar um modelo/endpoint), usar uma constante explícita com um nome que diga o que é (ex.: kExpectedModelHash) e UM só exemplar — não seis cópias idênticas espalhadas; documentar no mesmo sítio quem a lê e para quê (aqui: matching de endpoints de áudio + verificação), e nunca deixar uma constante sem um leitor documentado. Fonte: R49-OLHOS.md OL-13 (item 1365, 100%).
- [ ] R49-OL-14 — Gate "frame válido" (header+0x18c4): no caminho de entrega de frames, antes de copiar o frame da memória partilhada, o consumidor verifica header+0x18c4 == 1 — só com o gate a 1 é que chama CopyFromSharedSurface; qualquer outro valor salta a cópia (e o frame anterior mantém-se). No nosso programa (CPU, <33 ms/frame): ter um gate explícito "frame válido" no header/frame partilhado (um inteiro, não um bool implícito) e verificá-lo ANTES de qualquer cópia — nunca copiar um slot cujo gate não esteja a 1; o produtor põe o gate a 1 só depois de o frame estar completo e o seqlock fechado, e o consumidor nunca escreve no gate (só o lê). Fonte: R49-OLHOS.md OL-14 (item 1366, 85%).
- [ ] R49-OL-15 — Par de frame-rate no header (header+0x30/+0x34): a seguir a largura/altura/bpp, o header traz dois inteiros (f4 em +0x30, f5 em +0x34) que o refresh converte para string e junta na linha "Querying stream output successful. Params: " com separadores 'x', '@', '/' — uma descrição "LARGURAxALTURA@A/B", ou seja o par de frame-rate (numerador/denominador, ex.: 30/1) do formato corrente; o mesmo par aparece nos dwords +8/+0xc de cada entrada de 24 B da lista de resoluções suportadas. No nosso programa (CPU): guardar a frame-rate SEMPRE como fracção (numerador/denominador, dois inteiros) e não como float — é o formato do DirectShow (Min/MaxFrameInterval) e evita erros de arredondamento ao converter para o intervalo em 100 ns (intervalo = denominador*10_000_000/numerador); logar o formato corrente como "LARGURAxALTURA@num/den" numa só linha quando o formato é (re)negociado. Fonte: R49-OLHOS.md OL-15 (item 1367, 70%).
- [ ] R49-OL-16 — Lista de resoluções suportadas (24 B por entrada) + snapshot do header: a lista de resoluções que o produtor anuncia tem entradas de 24 B — 4 dwords visíveis ("LARGURAxALTURA @ CxD") e 8 B finais opacos (nunca lidos nem logados pelo consumidor); o buffer leva 256 entradas (0x1800 B) e é zerado antes de cada leitura do header; se a contagem for 0, loga-se "Resolution list is null or count is zero."; no Init, o header inteiro (0x18d8 = 6.360 B) é copiado para um snapshot no singleton (+0x88), condicionado a uma verificação do tamanho. No nosso programa (CPU): anunciar as resoluções suportadas como entradas de tamanho fixo com os campos documentados e os restantes a zeros (nunca lixo); zerar o buffer da lista antes de cada refresh; guardar um snapshot do header no arranque e verificar o tamanho antes de copiar (se o tamanho não for o esperado, abortar em vez de copiar a mais); nunca ler para além do tamanho declarado do header — a cauda para além de 0x18d8 é território por mapear, não dados. Fonte: R49-OLHOS.md OL-16 (item 1368, 80%).
- [ ] R49-OL-17 — Leitor do header SHM (0x161f0): o consumidor lê o header da memória partilhada com um leitor dedicado que devolve largura (+0x24), altura (+0x28), bpp (+0x2c), dois inteiros de formato (+0x30/+0x34, o par de frame-rate), o array de até 256 resoluções suportadas (+0x38, 24 B cada), o nº de entradas (+0x1838), o índice do frame corrente (+0x18c0) e os contadores seqlock (+0x18c8/+0x18cc/+0x18d0), com a sentinela 0xffdeadff a validar o header; o buffer de entradas é zerado (0x1800 B) antes de cada leitura e a contagem é guardada no estado do stream (+0x19f8). No nosso programa (CPU): ter UM leitor de header com esta assinatura (largura, altura, bpp, frame-rate num/den, lista de resoluções, índice do frame, seqlock) e UMA sentinela de validade; zerar o buffer de destino antes de ler; guardar a contagem lida no estado do stream e usá-la como limite de todos os loops sobre a lista (nunca iterar para além da contagem devolvida). Fonte: R49-OLHOS.md OL-17 (item 1369, 100%).

**GRAFO — FrameConfig, NAPI, setter, tipo→objId (R49-GRAFO.md):**

- [ ] R49-GR-1 — Dois caminhos de aplicação (SetUint32 vs SetObject): no nosso programa, separar os efeitos "bool" (ligar/desligar, sem payload — eyeContact, backgroundblur, backgroundremove, videoDenoise, micNoiseRemoval, micEchoCancellation, speakerNoiseRemoval, speakerEchoCancellation) dos efeitos "struct" (com payload validado por tamanho — bgReplacement 64 B, AutoFocus 12 B, vignette 12 B, virtualDeskLight 88 B, studioVoice 8 B, VSR 60 B, VFG 12 B). Um efeito bool nunca deve passar pelo caminho de struct (o Broadcast rejeita-o com −40 no export e −2 no setter), e um efeito struct nunca deve passar pelo caminho bool. Implementar os dois dispatchers separados, com a mesma tabela de validação de tamanhos do export 0x9ab0 (8→3, 28→validador, 36→0x50, 47→12, 65→validador, 66→validador, 74→0x70, 59→0x10, 77→0). Fonte: R49-GRAFO.md §8 (item 1386, 100%).
- [ ] R49-GR-2 — Registo de efeito (malloc 0x48): no nosso programa, cada pedido de efeito deve ser um registo {tipo, máscara, nome, objId, payload, resultado=−3} drenado por uma fila única (o "apply modo 4"), com o resultado escrito de volta em cada registo (−3 = pendente, −1 = cancelado, 0 = OK, negativo = erro). O dreno bifurca por tipo: tipo 1 (bool) vai pelo caminho SetUint32; os restantes pelo caminho SetObject com o tamanho fixo por tipo (12 default, 64 tipo 3, 88 tipos 4/7, 40 tipo 5, 3 tipo 6, 8 tipos 10/11, 60 tipo 12). Fonte: R49-GRAFO.md §8 (item 1385, 100%).
- [ ] R49-GR-3 — Tabela de efeitos (15 entradas): no nosso programa, manter uma tabela estática de efeitos com {máscara (1 bit por efeito), objId, nome JS, tipo de registo (1…13), categoria (1=vídeo, 2=mic, 3=speaker)} — os 15 efeitos do Broadcast: backgroundblur 56/T1/0x4, bgReplacement 28/T3/0x8, backgroundremove 52/T1/0x200, AutoFocus 29/T2/0x40, videoDenoise 46/T1/0x100, videoSuperResolution 65/T12/0x1000, videoFrameGeneration 66/T13/0x2000, eyeContact 8/T1/0x2, vignette 47/T8/0x80, microphoneNoiseRemoval 4/T2/0x4000, microphoneEchoCancellation 5/T2/0x8000, speakerNoiseRemoval 6/T2/0x20000, speakerEchoCancellation 34/T2/0x40000, virtualDeskLight 51/T7/0x20, studioVoice 45/T11/0x10000. A máscara OR dos efeitos activos (função 0x51590) deve ser calculada a partir desta tabela e guardada no pedido. Fonte: R49-GRAFO.md §8 (item 1382, 100%).
- [ ] R49-GR-4 — Payloads por tipo: no nosso programa, usar os mesmos formatos de payload do Broadcast para os efeitos que partilhamos: T1 = 1 byte (enabled); T2 = 12 B (enabled + strength float + defaultStrength float); T8 = 12 B (enabled + strength + facetracking); T12 = 60 B (enabled + input_resolution {w,h,fpsNum,fpsDen,isVsr} + output_resolution {w,h,fpsNum,fpsDen,isVsr} + mode int (default 21) + strength float (default 0.5f)); T13 = 12 B (enabled + modelType). Os tipos 4/5/6/9/10 (translate, perf) não têm efeito na tabela do Broadcast — não os implementar; se um dia aparecerem, o switch do produtor já define o formato (T4 88 B, T5 40 B, T6 3 B, T9 12 B, T10 8 B). Fonte: R49-GRAFO.md §8 (item 1384, 100%).
- [ ] R49-GR-5 — Eye contact sem "actualizar em quente": no nosso programa, quando o eyeContact já está ligado e chega um pedido para o ligar com novos parâmetros, NÃO actualizar os parâmetros em quente — desligar o efeito e religá-lo (o Broadcast faz exactamente isto: log "Effect is already enabled | Considering request to update effect params | Turning off effect." + desligar via enableEyecontact(0) + ligar via enableEyecontact(enabled, lookaway)). O custo é um reload do efeito; o ganho é nunca ter estado intermédio. Fonte: R49-GRAFO.md §8 (item 1378, 100%).
- [ ] R49-GR-6 — Incompatibilidade bgReplacement vs eyeContact/bgBlur: no nosso programa, quando o bgReplacement (substituição de fundo por avatar) está activo, recusar ligar o eyeContact e o backgroundblur com erro −901 (o Broadcast fá-lo com a flag +0x2f6b). A regra é: bgReplacement exclui eyeContact e backgroundblur. Mostrar o erro na UI em vez de falhar em silêncio. Fonte: R49-GRAFO.md §8 (item 1379, 100%).
- [ ] R49-GR-7 — FrameConfig (0x90 B): no nosso programa, o struct de configuração de frame deve ter: [0] flag fonte (0=FG/câmara, 1=BG), [1] largura nativa, [2] altura nativa, [3] fps numerador, [4] fps denominador, [5] largura de saída, [6] altura de saída, [7] = 21, [8] = 0.5f, [9] mapa (vazio, 16 slots, mask 7 — vestigial, não usar), [10] dword = −1 (sentinela), [11] 2 bytes 0, [12] 2 qwords de callback (0), [13] 2 qwords extra (0, só copiadas pelo copy-assign). Três cópias: FG, BG e por processador. A cópia por valor deve recriar o mapa vazio (não copiar elementos) — só a cópia profunda preserva o mapa, e o mapa está sempre vazio na prática. Fonte: R49-GRAFO.md §8 (item 1370, 100%).
- [ ] R49-GR-8 — Preenchimento do FrameConfig (função 0x33830): no nosso programa, o FrameConfig deve ser construído fresco a cada reconfiguração a partir da sessão: largura/altura nativas da câmara (fallback para as capacidades da câmara se forem 0), fps numerador/denominador (fallback para as capacidades, denominador 1 se tudo for 0), largura/altura de saída seleccionadas, 21 e 0.5f fixos. A escolha da resolução nativa deve casar por aspecto (multiplicação cruzada, sem divisão) E por fps numerador/denominador exactos, com fallback se nenhum modo casar. Fonte: R49-GRAFO.md §8 (item 1372, 100%).
- [ ] R49-GR-9 — Batch (objId 59): no nosso programa, o apply em lote deve ser um array de elementos {máscara:8, objId:4, payload:8} aplicado ao grafo de uma só vez, seguido da sincronização das flags de estado da sessão a partir das máscaras (máscara 0x2→eyeContact, 0x4→bgBlur+strength, 0x8→bgReplacement, 0x20→VKL, 0x40→AutoFocus+strength (1.0f se ≤0), 0x80→vignette+strength+facetracking, 0x100→denoise+strength (1.0f se ligado, 0 se desligado), 0x200→bgRemove, 0x1000→VSR+geometrias, 0x8000→micEC). As máscaras 0x4000/0x2000/0x10000/0x20000/0x40000 aplicam-se ao grafo mas não sincronizam flag no batch. A máscara 0x10 é um vestígio sem efeito — não a usar. Fonte: R49-GRAFO.md §8 (item 1381, 100%).
- [ ] R49-GR-10 — Telemetria por efeito: no nosso programa, emitir um evento de telemetria por efeito aplicado, com os mesmos nomes do Broadcast: "CamEyecontact" (com "lookaway: "), "CamBkgblur", "CamBkgremoval", "CamDenoise", "CamVignette". Os eventos servem para medir quantas vezes cada efeito foi aplicado e com que parâmetros. Fonte: R49-GRAFO.md §8 (item 1389, 100%).
- [ ] R49-GR-11 — Códigos de erro: no nosso programa, usar os mesmos códigos de erro do Broadcast no caminho de aplicação: −2 = sem handler / objId sem caso, −3 = não inicializado, −40 = objId desconhecido, −41 = ponteiro nulo / tamanho inválido, −42 = tamanho de payload errado, −901 = conflito bgReplacement, −5003 = valor inválido (objId 26), −9005 = erro do 0x31770 (objId 38), −10004 = config de pré-visualização inválida, −10015 = erro do objId 58. Fonte: R49-GRAFO.md §8 (item 1380, 100%).
- [ ] R49-GR-12 — Métodos NAPI extra (telemetria/EULA/dump): no nosso programa, se um dia houver uma API JS, os métodos de telemetria e de estado devem ser separados dos métodos de efeito: SendMcpEvent, SendStreamDeckEvent, SetTelemetryConsent, IsEULAAccepted, setEULAAccepted, StartAudioDump, StopAudioDump, CheckGatewayAccess (os 8 do Broadcast) — todos registados nos exports, nenhum noutro objecto. O Start/Stop Audio dump escreve os caminhos dos ficheiros no payload (offset +8…+0x68) e devolve 0 ou −2. Fonte: R49-GRAFO.md §8 (item 1374, 100%).

**OTA — 0xffffe2b1, ciclo App, this+0x2c, CNVAppPhase, 19/46 (R49-OTA.md):**

- [ ] R49-OT-1 — [R49-OTA] Códigos de erro internos do motor: o nosso programa deve ter uma tabela de códigos de erro com NOMES e GLOSAS iguais às do `NvCV_Status` público da NVIDIA (SUCCESS, GENERAL, UNIMPLEMENTED, MEMORY, EFFECT, SELECTOR, BUFFER, PARAMETER, MISMATCH, PIXELFORMAT, MODEL, LIBRARY, INITIALIZATION, FILE, FEATURENOTFOUND, MISSINGINPUT, RESOLUTION, UNSUPPORTEDGPU, WRONGGPU, UNSUPPORTEDDRIVER, MODELDEPENDENCIES, PARSE, MODELSUBSTITUTION, READ, WRITE, PARAMREADONLY, TRT_ENQUEUE, TRT_BINDINGS, TRT_CONTEXT, TRT_INFER, TRT_ENGINE, NPP, CONFIG, TOOSMALL, TOOBIG, WRONGSIZE, OBJECTNOTFOUND, SINGULAR, NOTHINGRENDERED, OPENGL, DIRECT3D, CUDA_*), com a glosa de cada um (ex.: SELECTOR = "The specified selector is not valid for this effect filter.", MODEL = "An error occurred while the TRT model was being loaded.", FEATURENOTFOUND = "The requested feature was not found.", UNSUPPORTEDGPU = "The GPU is not supported.", WRONGGPU = "The current GPU is not the one selected."), e um código genérico de apanha-tudo para estados internos desconhecidos (o Broadcast usa `0xffffe2b1` como apanha-tudo; o nome exacto dele continua DESCONHECIDO — candidato SELECTOR ~55–60%). Nunca inventar valores numéricos: os valores do enum público não são publicados pela NVIDIA. Fonte: R49-OTA.md OT-1 (item 1392, 60%).
- [ ] R49-OT-2 — [R49-OTA] Ciclo de topo das fases: o nosso programa deve ter UM executor polimórfico de fases — uma função que percorre a lista de fases, obtém a fase corrente de um enumerador, chama o método de invocação (slot equivalente ao InvokePhase) sobre o objecto da fase SEM distinguir o tipo da fase (o despacho é pela vtable: cada tipo de fase — ambiente, standard, app — tem o seu InvokePhase), e a seguir actualiza o progresso (ProgressIndex devolvido pela fase → delta de progresso → actualização do marcador). Antes da invocação, um percorredor separado inspecciona cada fase (lê o seu tipo/estado por getters e, no caso das fases de aplicação, obtém a interface própria da fase para ler os seus campos de apresentação). Nunca um ciclo separado por tipo de fase. Fonte: R49-OTA.md OT-2 (item 1393, 90%).
- [ ] R49-OT-3 — [R49-OTA] Política de erro por fase (onError): o nosso programa deve ter, por fase/operação, uma política de erro com 3 valores — 0 = failInstall (valor por omissão; a instalação falha), 1 = fail (a fase falha), 2 = ignore (ignora o erro e continua) — aplicada pela regra: ABORT se (política == 1) OU (política == 0 E onError == 1); nos outros casos ignora e continua; o abort lança o código de erro que falhou. O valor por omissão é 0. A política é configurável por atributo (equivalente ao atributo XML `onError` com os valores "failInstall"/"fail"/"ignore") e propaga-se da fase exterior para as fases interiores. A decisão fail/ignore vive no próprio InvokePhase da fase. Fonte: R49-OTA.md OT-3 (item 1394, 100%).
- [ ] R49-OT-4 — [R49-OTA] Propriedades da fase de aplicação: a fase de aplicação do nosso programa deve ter (a) um campo de flags em bitmask com os bits nowait = 1 (não esperar que a aplicação termine), disassociate = 2 e noelevate = 4, com erro para qualquer flag desconhecida; (b) um campo de modo de espera com valor por omissão 3 = "não definido" (a serialização recusa 3) e valores válidos 0/1/2, cujo bit 0 decide se se espera pela aplicação; (c) os campos de texto de instalação/desinstalação, comentário, política onError e os restantes campos serializáveis (8 campos no total), incluindo um campo obrigatório não-nulo; (d) sub-elementos de texto de instalação e desinstalação expostos como propriedades. Os nomes exactos das propriedades na interface original continuam DESCONHECIDOS (só os offsets e as funções estão mapeados). Fonte: R49-OTA.md OT-4 (item 1395, 80%).
- [ ] R49-OT-5 — [R49-OTA] Inicialização básica do motor: a inicialização do nosso programa deve distinguir e registar estes estados — 0 = sucesso ("Basic initialization completed successfully"), 1 = já inicializado (não voltar a inicializar; "Basic initialization already completed - skipping"), 2 = falha de criação da stream de trabalho ("Basic initialization failed: Failed to create CUDA stream"), 46 = nenhuma GPU compatível encontrada (device id < 0; "No Nvidia RTX GPU found in active mode. Device ID: ") — e mapear cada estado interno para um código de erro público da tabela de erros (46 → código de FEATURENOTFOUND; o estado interno 19, de origem ainda desconhecida, mapeia para o código seguinte da tabela). A inicialização deve ser idempotente (a segunda chamada devolve "já inicializado" sem refazer o trabalho) e a falha de criação do contexto de alta prioridade deve só ser registada, sem abortar a inicialização. Fonte: R49-OTA.md OT-5 (item 1396, 100%).

**PERGUNTAS — descodificador da config (R49-PERGUNTAS.md):**

- [ ] R49-PQ-1 — Dump de A/V desligado por defeito, pasta vazia — o av_stream_dump_config deles é {"enabled": false, "dump_directory": ""} (global_config.json descodificado na R49: a cifra é SUB nos bytes pares / XOR nos ímpares com chave de 64 chars; o dump só cria a pasta %ProgramData%\NVIDIA Corporation\NVIDIA Broadcast\dumps\ quando enabled é verdadeiro E dump_directory não está vazio). O av_stats_dump_config irmão tem os mesmos valores ({"enabled": false, "dump_directory": ""}); a opção de UI enable_audio_dump_option é true (a opção existe, o dump nasce desligado). No nosso programa: dump de frames/áudio desligado por defeito e pasta de dumps vazia até o utilizador a definir; o formato de ficheiro de config deles é START_EFFECT / <ficheiro>.json / <JSON numa linha> / END_EFFECT por secção. Fonte: R49-PERGUNTAS.md PQ-1b-5 (item 1397, 100%).

**RING — validador [MDFLIO], listas locais, triple-buffer, CRC-32, locks M4, SetFormat/GetFormat (R49-RING.md):**

- [ ] R49-RI-1 — Validar ficheiro de origem antes de usar, como o validador [MDFLIO] do Broadcast (Core 0xc1a10): aceitar só extensões {.mp4, .m4a, .mp3, .wav}; exigir pelo menos um stream de vídeo ou de áudio; rejeitar codec de vídeo não suportado; rejeitar bit depth de vídeo > 8; rejeitar resolução abaixo de 360p (max(w,h) < 360) ou acima de 4096 por eixo (min(w,h) > 4096) ou com largura/altura ímpar; rejeitar codec de áudio não suportado. Acumular TODAS as razões de falha (até 6, sem duplicados) e reportá-las juntas no fim ("ficheiro não suportado devido a N razões") em vez de parar na primeira falha; devolver erro distinto para caminho vazio e para extensão fora do conjunto. (Fonte: R49-RING RG-1; Broadcast Core 0xc1a10, 95%.) Fonte: R49-RING.md RG-1 (item 1400, 95%).
- [ ] R49-RI-2 — Manter snapshots locais das listas de consumidores (DLL-loaded e streaming-active), como o tracker do produtor do Broadcast (Core 0x212dc0): copiar a lista partilhada para um array local de 256 PIDs (0x400 bytes) com a respectiva contagem, em cada ciclo do monitor; fazer diff entre o snapshot antigo e o novo e registar cada PID que entra ou sai (com resolução PID→nome do processo); clampar qualquer contagem > 256 a 256 com registo de "count overloaded". Lista A = consumidores com streaming activo; lista B = DLLs carregadas. (Fonte: R49-RING RG-2; Broadcast Core 0x212dc0, 95%.) Fonte: R49-RING.md RG-2 (item 1401, 95%).
- [ ] R49-RI-3 — Anel de quadros com 3 slots (triple-buffer) por omissão, como o produtor do Broadcast (Core 0x20f160: produtor+0x31f8 = 3): o cursor de escrita é round-robin — cursor = (cursor + 1) mod 3, offset do slot = cursor × bytes/quadro; o nº de slots é lido em cada publicação para calcular o tamanho do anel (slots × bytes/quadro) e é publicado no cabeçalho partilhado (M2+0x1848). Não usar 15 slots nem a tabela de potências-de-dois de 0x1f0a0 — essa tabela pertence a outro objecto, não ao produtor. (Fonte: R49-RING RG-3; Broadcast Core 0x20f160/0x211200/0x212dc0, 95%.) Fonte: R49-RING.md RG-3 (item 1402, 95%).
- [ ] R49-RI-4 — Integridade do cabeçalho partilhado com CRC-32/ISO-HDLC (zlib crc32: init 0xFFFFFFFF, xorout 0xFFFFFFFF, polinómio 0x04C11DB7), como o checksum M2 do Broadcast (Core 0x214500): calcular o CRC sobre o corpo montado do cabeçalho (0x1898 bytes a partir de produtor+0x18e0), guardar ~CRC32 no campo de checksum (M2+0x10) e republicar o cabeçalho depois de cada actualização (3 sítios: publicação, inicialização com sentinela 0xffdeadff, e tracker). Não copiar o "loop de bitmask" que precede cada chamada — rastreado iteração a iteração, é um no-op (a máscara fica sempre 0xFFFFFFFF). Correcção: a função de checksum é o Core 0x214500, não a vcam 0x14500. (Fonte: R49-RING RG-4; Broadcast Core 0x214500, 100%.) Fonte: R49-RING.md RG-4 (item 1403, 100%).
- [ ] R49-RI-5 — Mutex inter-processo com timeout de 1 segundo e guarda RAII, como os helpers M4 do Broadcast (vcam 0x15110/0x15480/0x14ec0): lock por spin com lock cmpxchg (0→1) e backoff progressivo (pause, depois SwitchToThread, depois Sleep); deadline = tempo actual (FILETIME→µs desde a época Unix) + 1 000 000 µs; em timeout, registar "Interprocess mutex timeout when locking. Possible deadlock: owner died without unlocking?" e abortar a operação (a NVIDIA lança excepção — no nosso caso, devolver erro e não ficar com a guarda); unlock só se a guarda marcou adquirido, com lock cmpxchg (1→0). Dois mutexes por canal partilhado: A (mutex+0x0) para mutação das listas, B (mutex+0x4) para notificação, com slot de notificação (+0x8: 0=vazio, 2=lista mudou) e contador de watchers (+0xc); o monitor limpa locks obsoletos (A==1 sem dono) e consome o código 2 só no último watcher. (Fonte: R49-RING RG-5; Broadcast vcam 0x15110/0x15480 + OLHOS OL-16, 95%.) Fonte: R49-RING.md RG-5 (item 1404, 95%).
- [ ] R49-RI-6 — O pin da nossa câmara virtual tem de expor IAMStreamConfig na ORDEM CORRECTA do SDK (GetFormat no slot 3, SetFormat no slot 4) — NÃO copiar a ordem trocada do Broadcast (vcam 0x59828: SetFormat no slot 3 = 0xe780, GetFormat no slot 4 = 0x9630; o mesmo em IKsPropertySet: Get no slot 4 = 0x92c0, Set = stub E_NOTIMPL no slot 3): SetFormat recebe AM_MEDIA_TYPE*, valida biCompression == 0 (BI_RGB) e biBitCount em {24, 32}, casa o subtype com a tabela de formatos suportados, guarda o índice do formato + tamanho do quadro + estado de flip, e devolve S_OK ou VFW_E_INVALIDMEDIATYPE (0x80040200); GetFormat recebe AM_MEDIA_TYPE**, devolve uma cópia fresca do formato corrente (CoTaskMemAlloc(88) + cópia) e S_OK, ou VFW_E_TYPE_NOT_ACCEPTED (0x80040206) se a validação falhar; GetNumberOfCapabilities devolve a contagem de formatos e 128 (sizeof(VIDEO_STREAM_CONFIG_CAPS)); GetStreamCaps enumera por índice. Copiar AM_MEDIA_TYPE como o 0x200e0: libertar o pbFormat antigo (CoTaskMemFree) e o pUnk antigo (Release), memcpy de 88 bytes, CoTaskMemAlloc + cópia do pbFormat, AddRef do pUnk. (Fonte: R49-RING RG-6; Broadcast vcam 0x59828/0xe780/0x9630/0x200e0, 90%.) Fonte: R49-RING.md RG-6 (item 1405, 90%).
- [ ] R49-RI-7 — (Diagnóstico) Na nossa DLL, manter a hierarquia de classes explícita e legível por RTTI (classe do pin com as suas interfaces DirectShow: IAMStreamConfig em +0x168, IKsPropertySet em +0x170, IAMVideoControl em +0x178, IQualityControl em +0x98, IPin em +0x90, CBaseOutputPin em +0x78) para que qualquer inspecção futura identifique o pin e as suas vtables sem adivinhar; e reutilizar os helpers de cópia de AM_MEDIA_TYPE (CoTaskMemAlloc(88) + memcpy + CoTaskMemAlloc/cópia do pbFormat + AddRef/Release do pUnk) em vez de copiar a struct à mão. Nota de método: nesta DLL do Broadcast a RTTI usa RVAs de 32 bits, não ponteiros de 64 bits — quem voltar a inspeccionar estas estruturas tem de ler DWORDs, não QWORDs. (Fonte: R49-RING RG-7; Broadcast vcam RTTI/vtables, 100%.) Fonte: R49-RING.md RG-7 (item 1406, 100%).

- (por referência) R49-PQ-2 — (17): a fórmula por píxel deles continua a ser EXACTAMENTE a nossa (`dst + (src−dst)·A/255`, +0.5, truncar); o descodificador da config (Core `0x19baa0` / `.node` `0x9b130`, chave de 64 chars) não muda nada no nosso programa — nada de novo a implementar, a confirmação é que as nossas fórmulas são as mesmas que as deles. Fonte: R49-PERGUNTAS.md PQ-3 (item 1399, parcial — DESCONHECIDO por ferramenta).

**Traduções CPU (Rodada 50) — kernels 64 bits código morto, DeviceInfo+0x04, notif+0x10 = sizeof, vsrEnabled = id 5, Transfer = mesmo nó, caminho vivo com relight próprio, invocador 0x21fxxx ausente, produtor do código 1 não existe, codec único SUB/XOR, FrameConfig sentinela −1, PerformSteps = entrada de topo, Base64 + codificador + nlohmann/json 3.11.2, classificador de extensão, REVERSÃO Get/Set (R50-*.md):**

**KE — kernels 64 bits código morto (R50-KE.md):**

- [ ] R50-KE-1 — Kernels 64 bits são código morto: só 3 launchers são chamados (todos `uchar BGRA32`); nenhum caminho host passa `NVCV_U16` + `NVCV_RGBA/BGRA`. No nosso programa, o caminho 16 bits não existe — trabalhar sempre em 8 bits BGRA32; não gastar tempo a suportar RGBA64/BGRA64. Fonte: R50-KE.md KE-1 (item 1407, 100%).
- [ ] R50-KE-2 — Lançamento: registo de 49 pares (launcher, nome) em `0xece10`; `__cudaPushCallConfiguration` → stub → `cudaLaunchKernel`; bloco (32,2,1), gridX=(w+63)/64. No nosso programa, o despachante por formato (420/422/444) segue o mesmo princípio — um selector por `+0x4c`, um launcher por formato, sem ramificação por frame. Fonte: R50-KE.md KE-2 (item 1408, 100%).
- [ ] R50-KE-3 — Matriz de conversão: FFmpeg `AVColorSpace` (709 defeito, FCC, 601, SMPTE 240M, 2020); studio-range 255/219 e 255/224; offsets {16, 128}. No nosso programa, usar a mesma matriz BT.601/BT.709 do FFmpeg no conversor YUV→RGB — não inventar coeficientes. Fonte: R50-KE.md KE-3 (item 1409, 100%).
- [ ] R50-KE-4 — Despachante `0xbfdf0`: só por `+0x4c` (420/422/444); kernels só para ficheiros de vídeo, nunca para a câmara ao vivo. No nosso programa, o caminho vivo e o caminho de ficheiro são distintos — não partilhar o despachante. Fonte: R50-KE.md KE-4 (item 1410, 100%).
- [ ] R50-KE-5 — `matRgb2Yuv` sem escritor no pacote: o host nunca escreve a matriz RGB→YUV; o leitor BGRA64 também é código morto. No nosso programa, não implementar o caminho inverso RGB→YUV por matriz global — se for preciso, calcular localmente. Fonte: R50-KE.md KE-5 (item 1411, negativo provado).

**Q1 — campo de tipo, SourceReaderBase (R50-Q1.md):**

- [ ] R50-Q1-1 — `DeviceInfo+0x04`: 1 = MF, 2 = DShow; switch em `0x207d00`. No nosso programa, distinguir a fonte (MF vs DShow) por um campo de tipo explícito, não por tentativa-erro. Fonte: R50-Q1.md Q1-1 (item 1413, 100%).
- [ ] R50-Q1-2 — Enumeração MF (`0x1eb750`): hash FNV-1a 64-bit do symbolic link para dedup. No nosso programa, usar o symbolic link (não o FriendlyName) como chave de identidade da câmara. Fonte: R50-Q1.md Q1-2 (item 1414, 100%).
- [ ] R50-Q1-3 — Enumeração DShow (`0x1e9b40`): dedup por symbolic link contra o tipo 1; sufixo `" (Unsupported)"` para duplicados. No nosso programa, quando a mesma câmara aparece nas duas APIs, mostrar uma só — marcar a duplicada como não suportada. Fonte: R50-Q1.md Q1-3 (item 1415, 100%).
- [ ] R50-Q1-4 — `CameraSourceReader : public IInputSource`, vtable `0x263fb0`, 0x1a0 B; lista embebida `+0x28` (counts, índice −100, vector, symlink seleccionado). No nosso programa, a lista de câmaras deve guardar o symbolic link seleccionado e o índice, não só o nome. Fonte: R50-Q1.md Q1-5 (item 1417, 100%).
- [ ] R50-Q1-5 — IAT ole32 + OLEAUT32 ordinais 8/9 (VariantInit/VariantClear); ordinal 417 sem nome e sem chamadas. Nada a implementar — registo de que o ordinal 417 é morto. Fonte: R50-Q1.md Q1-6 (item 1418, 100%).

**Q2 — notif+0x10, pré-despacho (R50-Q2.md):**

- [ ] R50-Q2-1 — `notif+0x10` = `sizeof` do payload tal como é passado a `CoreNotify` (struct inline → tamanho; ponteiro → 8; NULL → 0); tipo 6 → X = 8 = `sizeof(void*)`. No nosso programa, o envelope de notificação deve carregar o tamanho do payload — o consumidor não o lê, mas o protocolo exige-o. Fonte: R50-Q2.md Q2-1 (item 1421, 100%).
- [ ] R50-Q2-2 — Pré-despacho `0x1800408d0`: só actua nos tipos 17, 18, 25 (carga alta); o tipo 6 sai imediatamente sem tocar no payload. No nosso programa, o gancho de telemetria de carga alta deve filtrar por tipo antes de tocar no payload — nunca processar notificações de efeito no caminho de telemetria. Fonte: R50-Q2.md Q2-2 (item 1422, 95%).
- [ ] R50-Q2-3 — Registo de 0x30 B dos tipos 17/18/25: `{len, ptr}` mensagem, `message_size`, `status`, `message_type`, `message_duration`, `gpu_utilization` (double), `message_priority`; 7 propriedades JS. No nosso programa, a telemetria de carga alta usa o mesmo registo (mensagem, tamanho, estado, tipo, duração, utilização, prioridade). Fonte: R50-Q2.md Q2-3 (item 1423, 100%).

**Q3 — presets, Transfer, conversor, reconcile (R50-Q3.md):**

- [ ] R50-Q3-1 — `vsrEnabled` = id 5 (ARF) presente E activo; lido em 3 sítios independentes. No nosso programa, o flag VSR é um id de efeito como os outros — não um booleano à parte. Fonte: R50-Q3.md Q3-1 (item 1427, 100%).
- [ ] R50-Q3-2 — Bloco default-PVSR: frame-gen activo + mapa A vazio + ARF ausente → default sob a chave 12 (PFG), cauda `{21, 0.5f, 0, 0, 2, 1}`. No nosso programa, quando o mapa de efeitos está vazio e o frame-gen está activo, inserir o default PVSR sob a chave do PFG. Fonte: R50-Q3.md Q3-2 (item 1428, 100%).
- [ ] R50-Q3-3 — `0x1285a0` preenche o tamanho de saída VSR (+0x2a8/+0x2ac); defeito 3840×2160. No nosso programa, o tamanho de saída VSR por defeito é 3840×2160 quando o seleccionado é 0×0. Fonte: R50-Q3.md Q3-3 (item 1429, 100%).
- [ ] R50-Q3-4 — Conversor efeito→preset `0x123c50`: tabela completa (0→22, 1→0/2, 2→0/13+default, 3→0, 4→1, 5→nada, 6→6, 7→5, 8→7, 15→17, 18→19, 20→flags; resto → `"Invalid Effect in JSON"` código 6). No nosso programa, a tabela efeito→preset segue estes mapeamentos; efeitos sem preset devolvem o erro 6. Fonte: R50-Q3.md Q3-6 (item 1432, 100%).
- [ ] R50-Q3-5 — Builder `0x143190`: exactamente 9 ids com construtor; PFG e PBG criam o mesmo stage `"Transfer"`. No nosso programa, foreground e background são o mesmo stage — não duplicar o código de Transfer. Fonte: R50-Q3.md Q3-8 (item 1434, 100%).
- [ ] R50-Q3-6 — Transfer PFG/PBG: mesmo nó, payloads distintos; fg/bg vivem no payload `.node`/JS, não no Core; `foreground_intensity` é do RELIGHT. No nosso programa, os parâmetros fg/bg do Transfer viajam no payload da UI — o Core não os interpreta. Fonte: R50-Q3.md Q3-9 (item 1435, 100% nó / 60% parâmetros).
- [ ] R50-Q3-7 — `0x140670` (criador de stage): exige output-layer/config não-nulo, cria stream CUDA, cria o nó, faz rebind. No nosso programa, a criação de stage exige config válida antes de alocar recursos. Fonte: R50-Q3.md Q3-10 (item 1436, 100%).
- [ ] R50-Q3-8 — `0x14dd90` (probe de frame generation): carrega NvCV `"VideoFrameGeneration"`; sem RTX o BP nunca entra. No nosso programa, o probe de frame-gen falha sem RTX — não há este caminho. Fonte: R50-Q3.md Q3-11 (item 1437, 100%).
- [ ] R50-Q3-9 — Os 14 presets sem construtor têm destino provado; as expansões literais ficam DESCONHECIDAS. No nosso programa, registar os destinos dos 14 presets no mapa; as expansões literais ficam por mapear na R51. Fonte: R50-Q3.md Q3-18 (item 1444, 90%).

**Q4 — caminho vivo, invocador 0x21fxxx, F122, 0xffffe2b1 (R50-Q4.md):**

- [ ] R50-Q4-1b — O caminho vivo tem o seu PRÓPRIO bloco relight (6 chaves, struct 0x58 B, sem `qualityMode`). No nosso programa, o relight vivo lê só selectedHDRIFile, useHDRIasBG, specular_strength, vertical_fov, rotationAngle e intensity — não há `qualityMode` no caminho vivo. Fonte: R50-Q4.md Q4-1b (item 1448, 100%).
- [ ] R50-Q4-1c — Cadeia viva: dispatcher `0x18005bae0` → handler `0x180051ca0` → estado com vtable (slot +0x18 = apply `0x180057110`) → wrapper `SetObject` `0x1800502e0`. No nosso programa, o caminho vivo segue a mesma cadeia — dispatcher por evento, handler por kind, apply por vtable, SetObject por wrapper. Fonte: R50-Q4.md Q4-1c (item 1449, 98%).
- [ ] R50-Q4-1d — Tabela de registo: 37 métodos NAPI, cada um com o seu handler; dispatcher e parser de ficheiro são registos distintos, sem partilha de código. No nosso programa, registar os 37 métodos NAPI numa só tabela; não partilhar código entre o caminho vivo e o de ficheiro. Fonte: R50-Q4.md Q4-1d (item 1450, 100%).
- [ ] R50-Q4-2 — Invocador das 5 funções `0x21fxxx`: NEGATIVO PROVADO — não existe invocador; o load config dá GuardCFFunctionTable=0 / Count=0 / Flags=0x100. No nosso programa, as 5 lambdas são código morto — não as replicar; o CFG guard está desligado nesta build. Fonte: R50-Q4.md Q4-2 (item 1451, 100%).
- [ ] R50-Q4-3a — F122 (`0x122460`): 3 chamadores (`0x12b5b0`, `0x12cd70`, `0x12ec50`); preenchimento de w/h/fps com defeitos 30/1. No nosso programa, o aplicador de formato tem 3 chamadores — construir a partir de w/h explícitos, receber de fora, ou preencher a partir do objecto; fps por defeito 30/1. Fonte: R50-Q4.md Q4-3a (item 1452, 100%).
- [ ] R50-Q4-3b — Campo +0x00 do formato externo: valor 1, único escritor `0x12b5b0`, 9 sítios de teste (7× `== 0`, 2× `== 1`); nome semântico DESCONHECIDO. No nosso programa, o campo +0x00 é 1 quando o formato é construído a partir de w/h explícitos — registar o valor, o nome fica por fechar. Fonte: R50-Q4.md Q4-3b (item 1453, 100%).
- [ ] R50-Q4-4 — `0xffffe2b1` (−7503) é o erro de falha de aplicação de formato (F122); `0xffffe2af` é a falha do NvCVImage_Create; `0xffffe2a7` é outro código da mesma família. No nosso programa, usar estes códigos de erro no aplicador de formato. Fonte: R50-Q4.md Q4-4 (item 1454, 90%).

**OLHOS — código 1, wstring, f4/f5, snapshot, desvio +4 (R50-OLHOS.md):**

- [ ] R50-OL-1 — A wstring `0x1802ac0d0` é `L"NVIDIA Broadcast"`, inicializada no arranque; sem escritor pós-Init; usada como agulha em `NvAFXPLUGIN_GetNextBestEndpoint`. No nosso programa, o nome do produto é uma constante de arranque — nunca o reescrever em runtime. Fonte: R50-OLHOS.md OL-1 (item 1455, 100%).
- [ ] R50-OL-2 — Dez wstrings `L"NVIDIA Broadcast"` e seis cópias do hash; só a 6.ª cópia do hash é lida (como chave do descodificador). No nosso programa, as cópias redundantes do hash são mortas — guardar uma só cópia da chave. Fonte: R50-OLHOS.md OL-2 (item 1456, 100%).
- [ ] R50-OL-3 — Codec único: SUB-par/XOR-ímpar para descodificar (config JSON + nomes das SHMs), ADD-par/XOR-ímpar para codificar; um bit de direcção (flag 0 = codificar, 1 = descodificar). No nosso programa, o codec de config usa o mesmo esquema SUB/XOR com flag de direcção. Fonte: R50-OLHOS.md OL-5/OL-12/OL-16 (itens 1457/1462/1466, 100%).
- [ ] R50-OL-4 — f4 = numerador, f5 = denominador do fps; `AvgTimePerFrame = 10000000/(f4/f5)`; defeito 333333 se f5==0. No nosso programa, o fps viaja como fracção num/den — calcular `AvgTimePerFrame` assim, com o defeito 333333. Fonte: R50-OLHOS.md OL-6 (item 1458, 100%).
- [ ] R50-OL-5 — Tabela de 12 resoluções idêntica no Core e na vcam; o Core valida (w,h) contra ela; sem match → erro −0x25d. No nosso programa, validar a resolução contra a tabela de 12 antes de inicializar o output bridge. Fonte: R50-OLHOS.md OL-7/OL-24 (itens 1459/1473, 100%).
- [ ] R50-OL-6 — Header: magia `0x7a28635c`, tamanho `0x18d8`, CRC-32 em +0x10 (polinómio 0x04C11DB7) sobre header+0x20..+0x18b8; `header+0x18 = 0x1898`; `obj+0x3178 = 0x14`. No nosso programa, o header de SHM usa a mesma estrutura — magia, tamanho, CRC-32, gate. Fonte: R50-OLHOS.md OL-15/OL-17 (itens 1465/1467, 100%/95%).
- [ ] R50-OL-7 — A cauda do header são 3 nomes de SHM codificados (header+0x184c/+0x1870/+0x1894), descodificados no Init com a chave de 23 chars. No nosso programa, os nomes das SHMs viajam codificados no header — descodificá-los no Init, não os guardar em claro. Fonte: R50-OLHOS.md OL-10 (item 1461, 100%).
- [ ] R50-OL-8 — `CopyFromSharedSurface` (`0x159a0`): lê os frames da SHM#3 com seqlock por frame (par e igual, até 2 tentativas); `frameIndex = header+0x18c0` validado 0..2. No nosso programa, o consumidor de frames usa seqlock por frame com 2 tentativas — nunca ler um frame a meio da escrita. Fonte: R50-OLHOS.md OL-13 (item 1463, 100%).
- [ ] R50-OL-9 — Produtor do código 1 NÃO EXISTE: o notificador do Core tem 4 call sites (todos código 2), o da vcam tem 2 (ambos código 2); o ramo `slot==1` do monitor é vestigial. No nosso programa, não implementar o código 1 — o protocolo só usa o código 2. Fonte: R50-OLHOS.md OL-20 (item 1470, 100%).

**GRAFO — GR-23…GR-40 (R50-GRAFO.md):**

- [ ] R50-GR-1 — `FrameConfig+0x68` é um DWORD sentinela sempre −1, propagado de fc0 para fc1 em `0x12b5b0`; significado semântico DESCONHECIDO. No nosso programa, propagar o sentinela −1 na cópia do FrameConfig; o significado fica por fechar. Fonte: R50-GRAFO.md GR-23 (item 1479, 90%).
- [ ] R50-GR-2 — `+0x80/+0x88` são dead loads em `0x7d800` (valores em stack nunca lidos). Nada a implementar — restos de código. Fonte: R50-GRAFO.md GR-24 (item 1480, 100%).
- [ ] R50-GR-3 — O mapa está sempre vazio (`0x1a740` é range-INSERT, não find); os branches de "mapa não-vazio" são mortos. No nosso programa, não implementar o caminho de mapa não-vazio — o mapa está sempre vazio nesta build. Fonte: R50-GRAFO.md GR-25 (item 1481, 100%).
- [ ] R50-GR-4 — Mode 21 = `STREAMING_MEDIUM`; strength 0.5 ∈ [0,1]; modelType 0 Low / 1 Medium (defeito) / 2 High; multiplier 2 hardcoded. No nosso programa, usar estes valores por defeito no grafo. Fonte: R50-GRAFO.md GR-34 (item 1490, 95%).
- [ ] R50-GR-5 — `0x71af0` devolve valor NAPI; `0x71b50` é fire-and-forget (sempre `napi_ok`). No nosso programa, distinguir os métodos que devolvem valor dos fire-and-forget. Fonte: R50-GRAFO.md GR-26 (item 1482, 95%).
- [ ] R50-GR-6 — `0x577a0` = copy-ctor e `0x876c0` = copy-assign do descriptor (0x12c B). No nosso programa, o descriptor copia-se por copy-ctor/copy-assign — não por memcpy. Fonte: R50-GRAFO.md GR-27/GR-28 (itens 1483/1484, 95%).
- [ ] R50-GR-7 — `0x88c80` é o apply do grafo em duas fases (idle vs. in-flight); gates −47/−45/−40/−1/−7514/−901. No nosso programa, o apply do grafo tem duas fases — idle e in-flight — com gates distintos. Fonte: R50-GRAFO.md GR-36 (item 1492, 95%).
- [ ] R50-GR-8 — `0x8d060` é a tabela código→máscara (17 códigos). No nosso programa, mapear cada código de erro do grafo para a sua máscara de bits. Fonte: R50-GRAFO.md GR-37 (item 1493, 90%).
- [ ] R50-GR-9 — O grafo tem DUAS filas (combinações + frames); o atraso de 1 frame no PIP é estrutural e intencional. No nosso programa, manter as duas filas separadas; o atraso de 1 frame é intencional, não um bug. Fonte: R50-GRAFO.md GR-40 (item 1496, 100%).

**OTA — 0xffffe2b1, PerformSteps, CNVAppPhase, TLS 19 (R50-OTA.md):**

- [ ] R50-OTA-1 — `0xffffe2b1` NÃO é `NvCV_Status` (docs públicos: `NVCV_SUCCESS = 0`); o nome exacto continua DESCONHECIDO. No nosso programa, não mapear `0xffffe2b1` para o enum NvCV_Status — é um código interno do Core. Fonte: R50-OTA.md OTA-1 (item 1497, 85%).
- [ ] R50-OTA-2 — `0x10165650` é `CNVDiskSpaceConstraint::InvokeCheck`, NÃO `PerformSteps`; `0x101622a0` é um helper de avaliação de constraints. No nosso programa, o executor de topo não é nenhuma destas duas funções — é `PerformSteps`. Fonte: R50-OTA.md OTA-2/OTA-3 (itens 1498/1499, 100%/85%).
- [ ] R50-OTA-3 — `PerformSteps` (`INVInstallManager2 +0x2c`) é a entrada COM de topo, chamada pelo `setup.exe`; cadeia SFX completa provada. No nosso programa, a entrada de topo do instalador é `PerformSteps` — não o `InvokeCheck` nem o helper. Fonte: R50-OTA.md OTA-5 (item 1501, 90%).
- [ ] R50-OTA-4 — CNVAppPhase: lista IDL completa (TYPELIB `NVI2Lib`, 300 typeinfos; CLSID `{4054f488-ce92-4a62-9c65-710aa58d617e}`; `NVAppFlags` NOWAIT=1, DISASSOCIATE=2, NOELEVATE=4). No nosso programa, registar a lista IDL completa da fase App. Fonte: R50-OTA.md OTA-7 (item 1503, 100%).
- [ ] R50-OTA-5 — TLS 19: o acessor é o thunk de `NvVFX_CudaStreamCreate`; códigos de retorno do basic-init {0, 1, 2, 46}; a hipótese "19 via o acessor" está REFUTADA. No nosso programa, o TLS 19 não vem do acessor — os 19 reais são o índice de formato `Y216` e um valor de estado `+0x10`. Fonte: R50-OTA.md OTA-9/OTA-10/OTA-11 (itens 1505/1506/1507, 100%/100%/85%).

**PERGUNTAS — PQ-L1/L2/L3 (R50-PERGUNTAS.md):**

- [ ] R50-PQ-1 — A segunda chave global é o alfabeto Base64 (tabela do codificador `.node` `0x81c60`); snapshots → `data:image/bmp;base64,…`; o `std::string` global é morto; no Core não há maquinaria Base64. No nosso programa, os snapshots vão para a UI como data-URI Base64 BMP — o Core não tem Base64. Fonte: R50-PERGUNTAS.md PQ-1 (item 1508, 100%).
- [ ] R50-PQ-2 — `0x9bcb0` é o CODIFICADOR (ADD-par/XOR-ímpar), não um descodificador; serializa o DOM e grava o `.bin` (round-trip byte a byte); sem gémeo no Core. No nosso programa, o codificador da config vive só no `.node` — o Core só descodifica. Fonte: R50-PERGUNTAS.md PQ-2 (item 1509, 100%).
- [ ] R50-PQ-3 — O carimbo é o nlohmann/json 3.11.2; `Value` `0x6c790` é o construtor de `json_value(value_t)` (0..9); 2 gémeos no Core. No nosso programa, a config é JSON nlohmann 3.11.2 — o construtor de valor é `json_value(value_t)`. Fonte: R50-PERGUNTAS.md PQ-3 (item 1510, 100%).

**RING — probe, metadados, GUIDs, reversão Get/Set (R50-RING.md):**

- [ ] R50-RG-1 — `0xdb810` é o classificador de extensão (.mp4→0, .m4a→1, .mp3→2, .wav→3), NÃO o probe; o probe real é `0xc3bf0`. No nosso programa, classificar a extensão antes de sondar o ficheiro — o probe só corre depois da classificação. Fonte: R50-RING.md RG-1 (item 1511, 100%).
- [ ] R50-RG-2 — `0xdac30` = `extractStreamMetadata` (structs vídeo 40 B / áudio 20 B, todos os GUIDs MF identificados). No nosso programa, extrair os metadados do stream com as structs de 40 B (vídeo) e 20 B (áudio). Fonte: R50-RING.md RG-3 (item 1513, 100%).
- [ ] R50-RG-3 — `0xdc8a0` = andador de caixas MP4 (detector de fragmentado); `0xdcb60` = leitor de cabeçalho de caixa. No nosso programa, andar as caixas MP4 para detectar ficheiros fragmentados antes de ler o cabeçalho. Fonte: R50-RING.md RG-4 (item 1514, 60%).
- [ ] R50-RG-5 — `0xda6b0` = formatador HRESULT (mensagem + código). No nosso programa, formatar os HRESULTs com mensagem e código no log de erros. Fonte: R50-RING.md RG-5 (item 1515, 100%).
- [ ] R50-RG-8 — Cadeia `NVMXNCLT_GetObject` → `0x592b0` → `0x2fce0`/`0x2dab0` (opcodes 0x1b/0x30). No nosso programa, a cadeia de obtenção de objecto segue estes opcodes. Fonte: R50-RING.md RG-8 (item 1518, 100%).
- [ ] R50-RG-9 — `0x88470` + `0x88370`: resolução de tipo de processador em dois níveis (defeito 1). No nosso programa, resolver o tipo de processador em dois níveis, com defeito 1. Fonte: R50-RING.md RG-9 (item 1519, 100% estrutura / 85% interpretação).
- [ ] R50-RG-14 — `0xdc8a0`/`0xdcb60` no caminho de abertura MP4: o andador e o leitor de cabeçalho correm antes da extracção de metadados. No nosso programa, abrir MP4 por esta ordem — classificar, andar as caixas, ler o cabeçalho, extrair metadados. Fonte: R50-RING.md RG-15 (item 1525, 95%).
- [ ] R50-RG-15 — Spin global `0x78898` = `dwNumberOfProcessors` em cache (limiar 32/0, escada de backoff, timeout em µs, tecto de 5 min). No nosso programa, o spin de espera usa o número de processadores em cache, com backoff e tecto de 5 min. Fonte: R50-RING.md RG-10 (item 1520, 100%).
- [ ] R50-RG-17 — GUIDs: `0x5bd20` = AMPROPSETID_Pin, `0x5bd30` = PIN_CATEGORY_CAPTURE. No nosso programa, usar estes GUIDs DirectShow para o pin e a categoria de captura. Fonte: R50-RING.md RG-11/RG-12 (itens 1521/1522, 95%/85%).
- [ ] R50-RG-19 — NÃO há troca Get/Set — as vtables IAMStreamConfig e IAMVideoControl estão CORRECTAS (Set-antes-de-Get: SetFormat slot 3, GetFormat slot 4); CORRIGE a R49-RI-6, que fica SUPERADA. No nosso programa, seguir a ordem oficial Set-antes-de-Get — não copiar a ordem "trocada" da R49. Fonte: R50-RING.md RG-19 (item 1529, 100%).

**Traduções CPU (Rodada 51) — enum +0x4c NVDEC, blocklist + Mode48, tipo 14 + associated_effects, 14 expansões literais + EC→5, apply por thunk + relight 51, 8 B opacos + seqlock, interiores + packing, PerformSteps + CLSID-alias, imageBase64 + json_value, código 1 negativo + 15 efeitos (R51-*.md):**

**KE — enum `+0x4c` (R51-KE.md):**

- [ ] R51-KE-1 — [FORMATOS] O formato de saída do descodificador é um enum próprio (superfície), não o formato de croma nem o pixel format — e o kernel escolhe-se por ele. No Broadcast, o campo `+0x4c` do descodificador é o `cudaVideoSurfaceFormat` (NVDEC): 0=NV12 (420 8 bits), 1=P016 (420 16 bits), 2=YUV444 (444 8 bits), 3=YUV444_16Bit (444 16 bits), 4=NV16 (422 8 bits), 5=P216 (422 16 bits). Ele deriva-se de (croma, bit depth) — 420→{0,1}, 444→{2,3}, 422→{4,5}, 8 bits→par, >8 bits→ímpar — é validado contra a máscara de formatos suportados pelo descodificador e é copiado para o `OutputFormat` da criação do descodificador. Regra para o nosso programa: o nosso descritor de quadro tem um campo de formato de superfície com estes 6 valores (nunca confundir com o croma nem com o pixel format) e a escolha do kernel YUV→RGB faz-se por esse campo; um formato de 16 bits tem de ter um caminho próprio (não pode cair no kernel de 8 bits do formato vizinho). Fonte: R51-KE (KE-1), `0xe0f60` + `0xbfdf0`; referência pública: NVDEC Video Decoder API Programming Guide 13.1 (`CUVIDDECODECREATEINFO.OutputFormat`, `nOutputFormatMask`) e OpenCV `cudacodec::SurfaceFormat`. Fonte: R51-KE.md KE-1 (item 1531, 100%).
- [ ] R51-KE-2 — [ARQUITECTURA] Derivar o formato de saída de (croma, profundidade de bits) e validá-lo contra as capacidades — nunca confiar no formato pedido. No Broadcast, o `HandleVideoSequence` calcula o formato de superfície de saída a partir do croma e do bit depth do fluxo (420→NV12/P016, 444→YUV444/YUV444_16Bit, 422→NV16/P216; 8 bits→8-bit, >8 bits→16-bit) e depois verifica o bit desse formato na máscara de formatos suportados pelo descodificador, caindo para o primeiro formato suportado (0, 1, 2, 3, 4, 5) se o pedido não for suportado; só depois cria o descodificador com esse `OutputFormat`. Regra para o nosso programa: a escolha do formato de saída faz-se num só sítio, a partir de (croma, bit depth), e há sempre uma validação contra o que o descodificador suporta, com fallback ordenado — e um teste com um ficheiro 10 bits tem de provar que o formato escolhido é o de 16 bits e não o de 8 bits. Fonte: R51-KE (KE-2), `0xe0f60`. Fonte: R51-KE.md KE-2 (item 1532, 100%).
- [ ] R51-KE-3 — [FORMATOS] A altura de croma e o nº de planos derivam do formato de superfície — nunca os escrever à mão por formato. No Broadcast, dois membros do descodificador calculam-se do formato de saída por tabelas: altura de croma = altura/2 para 420 e altura para 422/444; nº de planos de croma = 1 para semi-planar (NV12, P016, NV16, P216) e 2 para planar (YUV444, YUV444_16Bit). Regra para o nosso programa: a nossa struct de quadro deriva `chromaHeight` e `numChromaPlanes` do formato por uma tabela única (420→h/2,1; 422→h,1; 444→h,2) e há um teste que verifica os dois valores para cada um dos 6 formatos. Fonte: R51-KE (KE-3), tabelas de saltos em `0x1800e2364`/`0x1800e237c`. Fonte: R51-KE.md KE-3 (item 1533, 100%).
- [ ] R51-KE-4 — [ARQUITECTURA] Um descodificador, quatro enums separados: codec, croma, superfície de saída e desentrelaçamento — nunca misturar os quatro. No Broadcast, o descodificador guarda `m_eCodec` (0=MPEG-1 … 4=H.264, 8=HEVC, 11=AV1), `m_eChromaFormat` (0=mono, 1=420, 2=422, 3=444), `m_eOutputFormat` (0=NV12 … 5=P216, ver KE-1) e o modo de desentrelaçamento (0=Weave, 1=Bob, 2=Adaptive) em membros distintos, mais `m_nBPP` (1 ou 2) e a altura/nº de planos de croma derivados. Regra para o nosso programa: a nossa struct de descodificador tem quatro campos separados com estes nomes e valores, e nenhum código lê o campo errado — um teste verifica que um ficheiro HEVC 10-bit 422 fica com codec=HEVC, croma=422, saída=P216, BPP=2. Fonte: R51-KE (KE-4), `0xdec20` + `0xe0f60` + tabelas em `0x1802ac220`/`0x1802ac340`. Fonte: R51-KE.md KE-4 (item 1534, 100%).
- [ ] R51-KE-5 — [FORMATOS] Um `switch` que só distingue dois valores não é um despacho por formato — os valores que caem no `default` têm de lá estar por decisão, não por omissão. No Broadcast, o despachante YUV→RGB só testa `NV12` (0→420) e `YUV444` (2→444); os formatos de 16 bits P016 (1) e YUV444_16Bit (3) caem no ramo 422, com a geometria errada — um defeito latente para ficheiros 10/12-bit, nunca apanhado porque o caminho de 16 bits é código morto. Regra para o nosso programa: o nosso despacho por formato tem um braço explícito para cada um dos 6 valores (sem `default` silencioso) e há um teste por valor — um ficheiro 10-bit 420 tem de sair com as cores certas, não com a geometria 422. Fonte: R51-KE (KE-5), `0xbfdf0` + KE-1. Fonte: R51-KE.md KE-5 (item 1535, 90%).

**Q1 — DeviceInfo, modos, vtables (R51-Q1.md):**

- [ ] R51-Q1-1 — A vtable de `CameraSourceReader` (`0x263fb0`) termina em `+0x98` (20 slots); não há slots para além de `+0x98` — o qword em `+0xa0` é dado de string ASCII ("Invalid…"), não um ponteiro. A vtable gémea `SourceReaderBase` (`0x262148`) tem 30 slots (`+0x00`–`+0xe0`), com Attach MF em `+0x28` (`0x1fc830`), enumerador de modos MF em `+0x48` (`0x1f85d0`), SetFormat em `+0x60` (`0x207250`), `0x207170` em `+0xb0`, SetFPS em `+0xb8` (`0x207280`) e `0x205e90` em `+0xe0`. Fonte: R51-Q1.md Q1-1/Q1-2 (itens 1537/1538, 100%).
- [ ] R51-Q1-2 — `DeviceInfo+0x01/+0x08` são a consulta à blocklist de friendly names: o registo tem um `std::map<std::wstring, bool>` em `+0x00`, semeado no ctor do manager `0x1e2aa0` com 4 nomes (todos TRUE): `"xsplit vcam"`, `"htc vive"`, `"camera (nvidia broadcast)"`, `"camera (nvidia maxine)"`; a consulta é case-insensitive (lowercase via `towlower`); `+0x01` = 1 sse o nome está na blocklist, `+0x08` = o bool mapeado (0 se não encontrado). Fonte: R51-Q1.md Q1-3 (item 1539, 100%).
- [ ] R51-Q1-3 — Os dois leitores tratam a blocklist de forma assimétrica: **DShow bloqueia** — se `+0x08 != 0`, salta o `incl list+0x04` e destrói o elemento (`0x1e9b40`, `0x1eab53–0x1eab78` → `0x1eb4a7`), o dispositivo nunca entra na lista; **MF só regista** — faz log (linha `0x3f4`) e continua até ao Attach e ao append (`0x1eb750`, `0x1ebf91–0x1eca30`), deixando a flag marcada no elemento para uso posterior. Fonte: R51-Q1.md Q1-4/Q1-5 (itens 1540/1541, 100%).
- [ ] R51-Q1-4 — O set em registo `+0x10` é o registo "already in queue" de symbolic links, com hash **FNV-1a 64-bit** (basis `0xcbf29ce484222325`, prime `0x100000001b3`); no MF, se o link já lá está, o log ganha `" Already in queue"` e o booleano vai como 5.º argumento do Attach MF; no DShow esse argumento é hardcoded 1; após append com sucesso o link é inserido; `0x1ee480` limpa e reconstrói o set a partir dos dispositivos enumerados. Fonte: R51-Q1.md Q1-6 (item 1542, 100%).
- [ ] R51-Q1-5 — Layout completo do modo de 48 B (`Mode48`): `+0x00` largura (DWORD), `+0x04` altura (DWORD), `+0x08` fpsNum (DWORD), `+0x0c` fpsDen (DWORD), `+0x10` byte (sempre 0 nos dois enumeradores; papel desconhecido; `+0x11..+0x17` padding), `+0x18` `std::vector<int>` com o código de formato do modo (exactamente 1 código por modo; o dtor `0x25510` só destrói este vector). O loop de match em `CreateDevice` (`0x207d00`) compara só os 4 DWORDs; com 0 modos, `CreateDevice` falha com -200/-201. Fonte: R51-Q1.md Q1-7/Q1-18 (itens 1543/1554, 100% para o layout).
- [ ] R51-Q1-6 — Filler DShow dos modos (método `0x201030`, slot `+0x48` da vtable `0x263118`, chamado no fim do Attach DShow): `IAMStreamConfig::GetNumberOfCapabilities` + `GetStreamCaps(i, &pmt, &scc)`; `biWidth`/`biHeight` do `VIDEOINFOHEADER` (`pbFormat`) → largura/altura; `fpsNum = roundf(10000000.0f / AvgTimePerFrame)`, `fpsDen = 1`; o subtipo passa por `0x1fb300` e **só os códigos {14, 1, 3, 16, 9} são aceites** (tabela em `0x263c50` + 9); os outros subtipos são saltados. Fonte: R51-Q1.md Q1-8 (item 1544, 100%).
- [ ] R51-Q1-7 — Filler MF dos modos (método `0x1f85d0`, slot `+0x48` da vtable `0x262148`, chamado no Attach MF): `IMFSourceReader::GetNativeMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM = -4, i, &pMediaType)`; `GetGUID(MF_MT_SUBTYPE)` → `0x1fb300`; `GetUINT64(MF_MT_FRAME_SIZE)` → largura = HI32, altura = LO32; `GetUINT64(MF_MT_FRAME_RATE)` → fpsNum = HI32, fpsDen = LO32 (forçado a 1 se 0); **sem filtro de subtipo** — todos os tipos nativos viram modos. GUIDs confirmados: `MF_MT_SUBTYPE {F7E34C9A-42E8-4714-B74B-CB29D72C35E5}`, `MF_MT_FRAME_SIZE {1652C33D-D6B2-4012-B834-72030849A37D}`, `MF_MT_FRAME_RATE {C459A2E8-3D2C-4E44-B132-FEE5156C7BB0}`. Fonte: R51-Q1.md Q1-9 (item 1545, 100%).
- [ ] R51-Q1-8 — `0x1fb300` mapeia o GUID de subtipo (MF ou DShow) para um código inteiro 0–0x17, comparando contra pares de constantes (GUID MF forma FOURCC `XXXXXXXX-0000-0010-8000-00AA00389B71` + GUID DShow `MEDIASUBTYPE_*`): 0 = `{00000000-…}`, 1 = `{00000016-…}`/`{773C9AC0-…}`, 2 = `{00000015-…}`/RGB24, 3 = `{00000014-…}`, 4 = `{00000018-…}`, 5 = `{00000017-…}`, 6 = `{00000029-…}`/"AI44", 7 = "AI44"/"AYUV", 8 = "AYUV"/"YUY2", 9 = "YUY2"/…, até 0x17. A tabela código→nome de formato não está fechada. Fonte: R51-Q1.md Q1-10 (item 1546, 95%).
- [ ] R51-Q1-9 — O byte em modo `+0x10` é sempre 0 nos dois enumeradores (DShow: fonte `rbp+0x120`, zerado em `0x2012a0`; MF: fonte `rbp+0x190`, zerado em `0x1f87a8`; nunca posto a 1 em nenhum dos dois) e não é lido no match de `CreateDevice` nem escrito após o match. Papel desconhecido — hipótese por testar na R52: flag de "modo corrente/preferido" posta por outro caminho, ou campo morto. Fonte: R51-Q1.md Q1-7 (item 1543, 85% para o layout / papel em aberto).
- [ ] R51-Q1-10 — Sub-objectos da lista (`CameraSourceReader+0x28`, 0xc0 B): `+0x50` = modo pedido (4 DWORDs w/h/fpsNum/fpsDen + byte `+0x60` + `vector<8 B>` em `+0x68`; os 4 DWORDs só são escritos via slot `+0xb0`/`0x207170` e nunca inicializados nos ctores); `+0x80` = índice do modo casado; `+0x88` = array `IMFActivate**` (sem AddRef, `CoTaskMemFree`, usado para `ActivateObject(IID_IMFMediaSource)`); `+0x90` = vector de ponteiros COM (provado pelo loop de `Release` em `0x207d00`, `0x209ca9–0x209cf7`; interface exacta por identificar); `+0xa8` = árvore/mapa **sempre vazia** (o único insert de mapa no DLL, `0x1e1d30`, só tem os 4 call sites das sementes da blocklist). Fonte: R51-Q1.md Q1-11/Q1-12/Q1-13 (itens 1547/1548/1549, 100% excepto a interface de `+0x90` a 95%).
- [ ] R51-Q1-11 — O vector em lista `+0x68` tem elementos de 8 B copiados por memcpy (helper `0x1e3b80`, `sar $0x3`, sem dtor de elemento); o tipo exacto do elemento não foi provado — o candidato é o span (begin/end) da struct de formato de 0x2c B que `0x207170` copia (campos de 8 B em `+0x18/+0x20`). Por resolver na R52: localizar o push_back a lista+0x68. Fonte: R51-Q1.md Q1-14 (item 1550, 70%).
- [ ] R51-Q1-12 — As factories de callback devolvem `obj+0x08` (a interface `SourceReaderBase`), não `obj+0x00`: MF `0x1f16e0` → vtables `0x262110`/`0x262148`; DShow `0x1ff200` → `0x2630e8`/`0x263118`; as vtables intermédias (`0x262020`, `0x2630b8` — esta com 5 slots `_purecall`) são substituídas antes do return. Attach MF = `0x1fc830` (slot `+0x28` de `0x262148`); Attach DShow = `0x203380` (slot `+0x18` de `0x263118`), que constrói FilterGraph + CaptureGraphBuilder2 (CLSID_FilterGraph `{E436EBB3-524F-11CE-9F53-0020AF0BA770}`, CLSID_CaptureGraphBuilder2 `{BF87B6E1-8C27-11D0-B3F0-00AA003761C5}`), faz QI para `IID_IMediaFilter` e chama o enumerador de modos; se o vector de modos ficar vazio, o Attach falha. Nomes dos métodos de `SourceReaderBase` (item 1330): DESCONHECIDO — só o PDB `NvBroadcastCore.pdb` (GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`, age 1) resolve; 0 PDB no payload (R50, re-confirmado). Fonte: R51-Q1.md Q1-15/Q1-16/Q1-17 (itens 1551/1552/1553, 100% excepto os nomes a 0%).

**Q2 — notificações, telemetria, tipo 4 (R51-Q2.md):**

- [ ] R51-Q2-1 — Notificação de GPU recomendada (tipo 14): quando um efeito precisa de avisar a UI de uma acção recomendada de GPU, enviar uma notificação de tipo 14 com um payload de 0x10 B cujo 1.º dword é 0 (outro), 1 (código 0x14) ou 2 (código 0x15); registar o callback de notificação no objecto de efeito (campo dedicado, aqui `+0x7d50`) no arranque do efeito; se o callback for nulo, registar `"Skipping recommended GPU notification because callback is null"` e não enviar nada; a linha de log é `"Action required : <valor>"`. Fonte: R51-Q2 (Core `NvBroadcastCore.dll`: `0x180088820`, `0x180087b20`, `0x180087be6`, `0x1800891f3`, `0x18008973f`). Fonte: R51-Q2.md Q2-1 (item 1555, 100%).
- [ ] R51-Q2-2 — Fila de tarefas de telemetria (enfileirar-ou-executar-já): uma hash table de tarefas por thread, com um flag "a aceitar": com o flag a 0, cada tarefa postada executa imediatamente na thread que postou (invocar e depois destruir); com o flag a 1 (thread de telemetria a inicializar), as tarefas enfileiram; a thread rouba a tabela sob lock (swap-out, que limpa o flag), descarta as tarefas postadas demasiado cedo (só regista a contagem: `"Discarding <N> event(s) queued before telemetry init ended"`) e, no fim da inicialização, drena-a invocando cada tarefa com o objecto de telemetria corrente e destruindo-a (`"Draining <N> event(s) queued during telemetry init"`), pondo depois o flag "telemetria pronta" a 1; um flag de paragem separado aborta o dreno a meio. Fonte: R51-Q2 (Core `0x18003db10`, `0x18002a520`, `0x180022600`, `0x1800347e0`, `0x1800344c0`, `0x180046760`; vtable `std::function`: `+0x10` Invoke, `+0x20` Delete_this). Fonte: R51-Q2.md Q2-2 (item 1556, 95%).
- [ ] R51-Q2-3 — Notificação de tipo 4 com efeitos associados: o bit array do payload (`payload+0x10`, bits 1..24) converte-se num array JS de nomes de efeitos sob a propriedade `associated_effects`, com a tabela fixa bit → nome (2=`eyeContact`, 4=`backgroundblur`, 8=`bgReplacement`, 32=`virtualDeskLight`, 64=`AutoFocus`, 128=`vignette`, 256=`videoDenoise`, 512=`backgroundremove`, 4096=`videoSuperResolution`, 8192=`videoFrameGeneration`, 16384=`microphoneNoiseRemoval`, 32768=`microphoneEchoCancellation`, 65536=`studioVoice`, 131072=`speakerNoiseRemoval`, 262144=`speakerEchoCancellation`); bits sem nome são ignorados; as outras propriedades são `event`, `type`, `severity`, `error_code`, `notification_message`. Fonte: R51-Q2 (`.node` builder `0x18005ca90`, tabela em `0x180149f60`). Fonte: R51-Q2.md Q2-3 (item 1557, 100%).
- [ ] R51-Q2-4 — Id de sítio de log: cada ponto de criação de uma sessão de log/telemetria leva um id numérico constante por sítio (aqui `0x1d8e` = 7566), guardado na sessão e escrito na linha de log como `": <id>"`, e entregue ao sink de telemetria como campo numérico; o id não afecta o comportamento — é só etiqueta. Fonte: R51-Q2 (Core `0x18018fc10`, `0x180191760` (`+0x7624`), `0x180191d37`, `0x18019430a`). Fonte: R51-Q2.md Q2-4 (item 1558, 90%).

**Q3 — presets, conversor, reconcile (R51-Q3.md):**

- [ ] R51-Q3-1 — Registo nome→id do Core (16 efeitos, `0x18007fce0`): `spk_bnr=0, spk_rec=1, mic_bnr=3, mic_rec=4, eye_contact=8, bg_blur=9, bg_replace=12, auto_frame=15, video_denoise=18, vignette=17, relighting=13, bg_remove=11, studio_voice=7, virtualDeskLight=14, videoSuperResolution=20, videoFrameGeneration=21` (+ mapa `{cloud=1, local=0}`); é um registo de UI/telemetria, NÃO a numeração de entrada do conversor (só `eye_contact=8` sobrevive: `8→7 EC`). Fonte: R51-Q3.md Q3-1 (item 1561, 100%).
- [ ] R51-Q3-2 — Enum id→código de 3 letras verificado a 100% (`0x1801475c0`, tabela `0x1801476a0`, 23 entradas): `0=MSK, 1=AF, 2=BLR, 3=RSZ, 4=VSR, 5=ARF, 6=DNO, 7=EC, 8=FAV, 9=VFX, 10=ARX, 11=EXT, 12=PFG, 13=PBG, 14=RLG, 15=TRN, 16=OVL, 17=VIG, 18=LP, 19=VKL, 20=BP, 21=PVSR, 22=NONE`, default=`UNK`; confirma R48/R49 sem correcção. Fonte: R51-Q3.md Q3-2 (item 1562, 100%).
- [ ] R51-Q3-3 — Tabela de saltos do conversor `0x180124b98` re-verificada (21 entradas): `0→0x180123da9, 1→0x18012423a, 2→0x180123f9a, 3→0x180123edc, 4→0x18012418a, 5→0x18012473c, 6→0x180124389, 7→0x18012464c, 8→0x18012443c, 9–14→default, 15→0x1801244ec, 16,17→default, 18→0x18012459c, 19→default, 20→0x1801246f9`; confirma R50 Q3-6. Fonte: R51-Q3.md Q3-3 (item 1563, 100%).
- [ ] R51-Q3-4 — Tabela nome→GUID do .node (14 nomes JS camelCase, só na função `0x18001d2d8–0x18001d844`): `backgroundblur`, `bgReplacement`, `backgroundremove`, `AutoFocus`, `videoDenoise`, `videoSuperResolution`, `videoFrameGeneration`, `eyeContact`, `vignette`, `microphoneNoiseRemoval`, `microphoneEchoCancellation`, `speakerNoiseRemoval`, `speakerEchoCancellation`, `virtualDeskLight`; ex. `backgroundremove→"4fb8b89b-a05b-4409-8b43-690385c54bdf"`; NÃO há tabela nome→id numérico no .node. Fonte: R51-Q3.md Q3-4 (item 1564, 100%).
- [ ] R51-Q3-5 — Contradição EC→5 RESOLVIDA (90%): o eye contact vivo entra como id 8 (FAV) → conversor → preset 7 (EC) → stage `GazeRedirection`; o caso 7 do conversor (`7→5 ARF`) é código morto ao vivo (o dispatch rejeita o preset 5, return 2); a causa é a colisão entre a numeração de ids de efeito e a de presets; residual: tabela numérica do JS (`main.js` ofuscado) fecharia a 100%. Fonte: R51-Q3.md Q3-5 (item 1565, 90%).
- [ ] R51-Q3-6 — Falha do reconcile (status 2) não é crash: `0x128fb0` (EffectCombinationUpdate) loga `"Skipping frame-gen eager load because node graph initialization failed | status="` e devolve o status; `0x130100` ramifica entre full reconcile (`0x12f330`, se processor-idle) e update só de parâmetros (`0x129510`); chamadores mapeados (`0x128fb0`←`0x12f98f`; `0x129510`←`0x1302e2`; `0x130100`←`0x1155c1`; reconcile←`0x122b58`/`0x1263bb`/`0x129303`). Fonte: R51-Q3.md Q3-6 (item 1566, 100%).
- [ ] R51-Q3-7 — Origem do preset 21 no mapa A RESOLVIDA (100%): `0x121df0` no caminho VSR do reconcile insere a chave 21 no mapa A (`0x120220`, payload 0x2b8 B) e popula o mapa B (chave 5/ARF → presetId 21); o sync de `0x129510` também põe 21 no mapa A via mapa B; o alias `0x129d00` copia depois mapa A 21 → mapa C 5 (FNV(21)=`0x2ceadadb521d2e30`). Fonte: R51-Q3.md Q3-7 (item 1567, 100%).
- [ ] R51-Q3-8 — Mapa B = tabela efeito→preset do pós-processo, populada por `0x121df0` (chaves 5/3/15 = ARF/RSZ/TRN; valores+0x04 = presetIds 21/0/17) via `0x11ff60`; consumida pelo sync de `0x129510`. Fonte: R51-Q3.md Q3-8 (item 1568, 100%).
- [ ] R51-Q3-9 — Helpers emplace `0x120220` (mapa A) e `0x11ff60` (mapa B): FNV-1a do int da chave, nó+0x10 = id, devolvem `{nó*, inserted?}`; `0x11ff60` zera valor+0x04 no insert; o chamador preenche o payload em `(*nó + 0x18)`. Fonte: R51-Q3.md Q3-9 (item 1569, 100%).
- [ ] R51-Q3-10 — Campo `0x100` dos registos desejados VSR RESOLVIDO (90%): `d2` empacota dois args de `NvCVImage_Create` — byte 0 = `layout` (0 = `NVCV_INTERLEAVED`) e byte 1 = `memSpace` (1 = `NVCV_CPU_PINNED`); `d0` = formato (5 = `NVCV_BGR`, 2 = `NVCV_A`), `d1` = tipo (1 = `NVCV_U8`), `d3` = alinhamento (1). Ref. pública: NVIDIA NvCVImage API Guide. Fonte: R51-Q3.md Q3-10 (item 1570, 90%).
- [ ] R51-Q3-11 — `0x11d600` é o stub lazy-load de `NvCVImage_Create` (Maxine SDK): ponteiro em `0x1802c44b8`, nome resolvido por `GetProcAddress` (`"NvCVImage_Create"` em `0x180244900`); reencaminha 8 args `(w, h, formato, tipo, layout, memSpace, alinhamento, &out)`; vizinhos importados: `NvCVImage_Destroy`, `NvCVImage_Transfer`, `NvCVImage_Composite`, `NvCVImage_TransferRect`. Fonte: R51-Q3.md Q3-11 (item 1571, 100%).
- [ ] R51-Q3-12 — Registos desejados: `{5,1,0x100,1}` sempre = saída VSR em BGR; `{2,1,0x100,1}` se RSZ (máscara GreenScreen, alfa) e se TRN (máscara Vignette, alfa); `0x134a90` só é chamado pelo reconcile (`0x180127709`). Fonte: R51-Q3.md Q3-12 (item 1572, 90%).
- [ ] R51-Q3-13 — Expansões literais resolvidas (14): MSK=MaSK, AF=AutoFocus, BLR=BLuR, RSZ=ReSiZe, VSR=Video Super Resolution, ARF=Auto ReFrame, DNO=DeNOise, EC=Eye Contact, RLG=ReLiGhting, VIG=VIgnette, LP=Live Portrait, VKL=Virtual Key Light (80%), PVSR=Post Video Super Resolution, NONE=none — cada uma com a fonte (nome JS/.node, stage do builder ou config). Fonte: R51-Q3.md Q3-13 (item 1573, 80–100% por código).
- [ ] R51-Q3-14 — Expansões literais DESCONHECIDAS (9): FAV, VFX, ARX, EXT, PFG, PBG, TRN, OVL, BP — sem fonte no binário/.node/configs; candidatos registados como não provados ("Post ForeGround/BackGround" para PFG/PBG, "Transition" para TRN, "Overlay" para OVL); resolvedor: tabela numérica do JS (`main.js`) ou `NvMaxineTransfer`/`NVVideoEffects.dll`. Fonte: R51-Q3.md Q3-14 (item 1574, parcial).
- [ ] R51-Q3-15 — Cauda `2`/`1` do default PVSR: DESCONHECIDO o significado positivo; provado que NÃO são W/H do ARF na entrada default (a entrada é PFG/Transfer, chave 12; a leitura W/H é gated a id 5 em `0x1285a0` e ao log da entrada ARF); valores hardcoded no reconcile; o `0.5f` é uma constante genérica (`0x18023e34c`, 10+ usos); resolvedor: struct do `NvMaxineTransfer` (`NVVideoEffects.dll`) ou parser do .node. Fonte: R51-Q3.md Q3-15 (item 1575, parcial).
- [ ] R51-Q3-16 — Campos fg/bg do Transfer: DESCONHECIDO — não há campos fg/bg no Core nem no .node ("foreground" não ocorre no .node; só strings de UI de background); o Core passa o payload de 0x2b8 B opaco; resolvedor: parser do .node (entradas 12/13) ou `NvMaxineTransfer` (`NVVideoEffects.dll`, fora do pacote). Fonte: R51-Q3.md Q3-16 (item 1576, parcial).
- [ ] R51-Q3-17 — `0x134a90` (ensure post-process output size): compara os registos desejados com os guardados usando só os dois bytes de d2 (guardado +0x17/+0x18); `d3` é int completo; sem correspondência, aloca via `NvCVImage_Create` (`0x11d600`). Fonte: R51-Q3.md Q3-17 (item 1577, 100%).
- [ ] R51-Q3-18 — `0x1484b0` (reconciliador de pós-processo): percorre o vector de config (entradas de 0x28 B), chama `0x13cad0`/`0x140410`/`0x143f00` (`"Removed"`/`"Discarding"`); não usa d2/d3 na porção lida. Fonte: R51-Q3.md Q3-18 (item 1578, 85%).
- [ ] R51-Q3-19 — `0x121df0` (construtor de entradas de config de pós-processo): registo de 0x28 B (nome + presetId em +0x24) e as inserções nos mapas B (chave = byte5) e A (chave = presetId); chamado 3× só pelo reconcile (`0x1801278fc`, `0x180127943`, `0x1801279cb`). Fonte: R51-Q3.md Q3-19 (item 1579, 100%).
- [ ] R51-Q3-20 — Achado lateral: dois inicializadores estáticos constroem mapas globais de ÁUDIO (`0x1802c3470` `map<string,int>` com `"denoised"`/`"deverbed"` e valores 1920/3840; `0x1802c3480` `map<string,string>` com `"noise_removal"`/`"room_echo_removal"`/`"noise_removal_room_echo_removal"`/`"dereverb_denoiser"`/`"studio_voice_low_latency"`) — não são de câmara. Fonte: R51-Q3.md Q3-20 (item 1580, 90%).
- [ ] R51-Q3-21 — Lição para o nosso programa: usar UMA só numeração interna; o eye contact entra como id 8 (ou directo como preset 7) e nunca se emite o id 7 para o conversor; o caso 7 é código morto (Q3-22, nível A). Fonte: R51-Q3.md Q3-22 (item 1582, 90%).
- [ ] R51-Q3-22 — Preset 4 (VSR) passa o dispatch (bit 4 de `0x810d2`) mas NÃO tem construtor no builder `0x143190` (só 9 ids: 0,1,2,6,7,12,13,17,19) — residual aberto, fora do escopo fechado desta rodada (vai para a R52). Fonte: R51-Q3.md Q3-13 (item 1573, residual).

**Q4 — apply, relight, NAPI (R51-Q4.md):**

- [ ] R51-Q4-1 — Caminho vivo — o "apply" corre numa fila de trabalho assíncrono, por despacho virtual em dois thunks: no Broadcast o dispatcher não chama o apply directamente: cria um trabalho assíncrono (napi_create_async_work, em 0x18004b830) com um callback "execute" (0x18004bf30) e um callback "complete" (0x18004bf50), enfileira-o (napi_queue_async_work, via o helper 0x18004bc50, 7 sítios no dispatcher 0x18005bae0), e a threadpool do Node corre o execute — que salta para o slot +0x08 da vtable do objecto-estado (thunk 0x18004bf40: mov (%rcx),%rax; jmp *0x18(%rax)), que por sua vez salta para o slot +0x18, o apply (0x180057110); o complete salta para o slot +0x10 (0x18004bf70) e resolve a promise. No nosso programa (CPU): o apply também corre fora do caminho síncrono — numa fila de trabalho própria (execute + complete), com o estado a carregar uma tabela virtual cujos slots são: +0x08 = "despachar para o apply", +0x10 = "concluir/resolver", +0x18 = o apply em si; nunca chamar o apply directamente a partir do dispatcher; o dispatcher só cria e enfileira o trabalho. Fonte: R51-Q4 (Q4-1), .node 0x18004b830/0x18004bc50/0x18004bf30/0x18004bf40/0x18004bf50 + vtable 0x18012a7a8. Fonte: R51-Q4.md Q4-1 (item 1583, 100%).
- [ ] R51-Q4-2 — Registo de efeitos — tabela estática nome → kind → effectId (relight = 51, eyeContact = 8): no Broadcast os efeitos vivem numa tabela estática de 15 registos em .data (0x180149f60, 0xe8 B cada: +0x00 bitmask único, +0x08 effectId, +0x10 nome, +0x3c kind), apontada pelo singleton+0xf8 com contagem 15 em singleton+0x100; o handler procura o efeito pelo nome e copia o kind para entry+0x00 e o effectId para entry+0x30, e o apply chama SetObject(entry+0x30, dados, flags-por-kind) — o relight é 'virtualDeskLight', kind 7, effectId 51 (struct 0x58 B, flags 0x58); o eyeContact é kind 1, effectId 8. No nosso programa (CPU): manter UMA tabela estática de efeitos com os mesmos 4 campos (bitmask, effectId, nome, kind) e os mesmos ids — relight 51, eyeContact 8, resto conforme a tabela; o handler procura por nome e o apply envia pelo effectId, nunca pelo nome; nunca inventar ids novos para efeitos que já existem na tabela. Fonte: R51-Q4 (Q4-2), .node registo 0x180149f60 + handler 0x180051ca0 + apply 0x180057110. Fonte: R51-Q4.md Q4-2 (item 1584, 100%).
- [ ] R51-Q4-3 — Formato externo — campo +0x00: 1 = formato já aplicado na sessão (nome semântico DESCONHECIDO): no Broadcast o primeiro dword do formato externo só é escrito num sítio — 0x12b5b0 força-o a 1 quando constrói o formato a partir de w/h explícitos — e é testado em 9 sítios; o estreitamento da R51: em 0x1286a0, com o campo a 1 o código SALTA uma escrita de (re)aplicação (0x18012883b–0x180128840) e FAZ um cheque extra num sub-objecto em +0x280 (0x18012886b–0x18012887c), e com o campo a 0 acontece o inverso; no F122, 0 faz o retarget e ≠0 salta-o. No nosso programa (CPU): o campo chama-se provisoriamente "formatApplied" (0 = sem formato aplicado, 1 = formato já aplicado); com 1, o aplicador salta a re-aplicação e verifica o sub-objecto dependente do formato; com 0, aplica e salta essa verificação; o nome exacto continua DESCONHECIDO (nenhuma string/enum/RTTI no binário o nomeia — só o PDB ou um trace runtime o dariam). Fonte: R51-Q4 (Q4-3), Core 0x1286a0 + F122 0x122460 + reconcile 0x126460 + RTTI (269 ?AV, nenhum do formato). Fonte: R51-Q4.md Q4-3 (item 1585, parcial).
- [ ] R51-Q4-4 — Fronteira com o hospedeiro — tabela única de funções resolvidas por delay-load: no Broadcast o .node não importa as 56 funções napi_* pela tabela normal de importação (que só tem 12 DLLs de sistema) — importa-as por delay-import de node.exe, com a IAT em .data (0x18014c9b0–0x18014cb68, 56 slots) a apontar inicialmente para thunks de delay-load resolvidos na primeira chamada; os exports do .node são só napi_register_module_v1 e node_api_module_get_api_version_v1. No nosso programa (CPU): a fronteira com o hospedeiro (OBS/câmara virtual) segue o mesmo padrão — UMA tabela única de ponteiros para as funções do hospedeiro, resolvida por delay-load na primeira chamada (nunca chamadas directas espalhadas pelo código nem importação estática do hospedeiro); a tabela é o único sítio que conhece a API do hospedeiro. Fonte: R51-Q4 (Q4-5), .node delay-import node.exe, IAT 0x18014c9b0, 56 slots. Fonte: R51-Q4.md Q4-5 (item 1587, 100%).

**OLHOS — fio contínuo (R51-OLHOS.md):**

- [ ] R51-OL-1 — Não carregar nenhuma lista de entradas de resolução no descritor/header: a lista de 12 entradas de 24 B do original está sempre vazia (o count em header+0x1838 é sempre 0 porque o construtor do descritor faz memset a zero de toda a região) e é código morto — o nosso programa usa UMA resolução negociada (a da câmara) e nenhum count. O fps é num/den no header (+0x30/+0x34), nunca nas entradas. O consumidor lê o count em header+0x1838 e só copia entradas se `count != 0 && count < 257` (tecto defensivo do original, mesmo que o produtor seja nosso) — com count 0 não se copia nada. Custo: zero — é só não implementar a lista. Fonte: R51-OLHOS.md OL-1/OL-2/OL-3 (itens 1588/1589/1590, 95%/95%/100%).
- [ ] R51-OL-2 — O consumidor (câmara virtual) só copia um frame quando header+0x18c4 == 1 (flag 'frame pronto'); se for 0, salta a cópia mas marca o consumo na mesma (ver R51-OL-4). Antes de copiar, lê header+0x18c8 (seqlock): se for ÍMPAR, um escritor está a meio — não copiar, voltar a tentar; se for PAR, copiar os dados e voltar a ler header+0x18c8; se mudou entre as duas leituras, descartar o que se leu e recomeçar. Só usar o frame quando as duas leituras forem iguais e pares. Nunca agir sobre os dados a meio da leitura (o seqlock não dá exclusão mútua — um leitor pode ver dados rasgados e só o teste final o detecta). Em C/Rust: dois loads do contador (AtomicU32 com ordering Acquire) à volta da cópia, sem mutex no caminho quente. Custo: dois loads + uma comparação por frame. Fonte: R51-OLHOS.md OL-8/OL-9 (itens 1595/1596, 90%/90%).
- [ ] R51-OL-3 — O produtor publica cada frame nesta ordem exacta: (1) seq = fetch_add atómico no contador de sequência; (2) header+0x18c8 = 2*seq+1 (ÍMPAR = escrita em curso); (3) escrever os dados do frame (memcpy); (4) header+0x18c8 = 2*seq (PAR = escrita completa); (5) header+0x18c0 = frameIndex (0..2, rotação triple-buffer); (6) header+0x18c4 = 1 (flag 'frame pronto'). Nunca expor um header a meio: montar tudo em memória local e só no fim publicar por esta ordem (o consumidor do outro lado só lê depois da flag). Um só escritor de cada vez (serializar com um lock/mutex do lado do produtor). Custo: um fetch_add atómico + três stores por frame. Fonte: R51-OLHOS.md OL-9/OL-8 (itens 1596/1595, 90%/90%).
- [ ] R51-OL-4 — Ter um pequeno SHM de controlo de leitura-escrita (separado do header e dos frames, só de leitura) onde o consumidor faz UM `lock incl` (fetch_add atómico) num contador em [controlo+8] em cada invocação de processamento de frame — com cópia bem-sucedida OU sem ela (porta fechada / sem header). O produtor lê esse contador para saber que o consumidor está vivo e a acompanhar; sem ele, um consumidor bloqueado é indistinguível de um consumidor sem frames novos. Não usar syscalls nem locks no caminho quente: só um incremento atómico por frame. Logs deste contador com throttle (1 em 300, como no original) para não inundar o log a 60 Hz. Fonte: R51-OLHOS.md OL-10 (item 1597, 85%).
- [ ] R51-OL-5 — Usar ficheiros temporários mapeados em memória (estilo Boost `file_mapping` + `mapped_region`), não secções pagefile-backed: o produtor cria o ficheiro temporário (`FILE_ATTRIBUTE_TEMPORARY`, partilha leitura+escrita+apagar) e o consumidor abre-o pelo caminho com `CreateFileA` (GENERIC_READ, share 7) e mapeia-o. O consumidor NÃO deve falhar se o ficheiro ainda não existir ou estiver bloqueado: (1) em `ERROR_SHARING_VIOLATION`, retry 3× com `Sleep(250 ms)`; (2) depois, loop de mapeamento com timeout total de 300 s (`Sleep` + `SwitchToThread` entre tentativas, com `GetTickCount`/`QueryPerformanceCounter` para o deadline), verificando o tamanho com `GetFileSizeEx`/`NtQuerySection` quando o tamanho pedido é 0. Mapear o header e os frames só de leitura; só o SHM de controlo (R51-OL-4) é de leitura-escrita. Em Rust: `memmap2` / `memmap2::Mmap` com a mesma lógica de retry; em C: `CreateFileMapping`/`MapViewOfFile` sobre o handle do ficheiro. Custo: zero no caminho quente (o retry só existe no arranque). Fonte: R51-OLHOS.md OL-6/OL-5/OL-4 (itens 1593/1592/1591, 90%/90%/85%).
- [ ] R51-OL-6 — Não gastar CPU a verificar o CRC-32 do header (+0x10) no caminho quente: o original escreve-o mas a vcam nunca o verifica (não há nenhuma constante CRC-32, tabela ou chamada na DLL da vcam) — a consistência é garantida pelo seqlock (R51-OL-2) e pela flag de pronto, não pelo CRC. Se o nosso produtor escrever o campo CRC-32 por compatibilidade, o nosso consumidor não o lê a cada frame; no máximo valida-o uma vez no arranque (snapshot) ou nunca. Custo: zero — é só não o verificar. Fonte: R51-OLHOS.md OL-7 (item 1594, 95%).
- [ ] R51-OL-7 — As definições partilhadas entre threads (modo, brilho, flags) devem ser campos simples protegidos por um lock/mutex na leitura E na escrita — o padrão do acessor COM do original (`get_Flags`/`put_Flags`: lock, ler/escrever o campo, unlock). Não expor propriedades por thunks COM/Dispatch no nosso programa; um `Mutex<T>` (Rust) ou `std::mutex` + campo (C++) chega. O valor por omissão das flags do original é 3 (NOWAIT|DISASSOCIATE) — no nosso caso, o equivalente é: as operações de frame não esperam (no-wait) e não bloqueiam o chamador. Fonte: R51-OLHOS.md OL-11 (item 1598, 100%).

**GRAFO — interiores, packing, lista de load (R51-GRAFO.md):**

- [ ] R51-GR-1 — Tabela de conflitos de combinação (19 regras em bits, 3 = válido): No nosso programa, a validação de uma combinação de efeitos usa um vector com os bits dos efeitos activos (valores 2..0x1000000) e devolve válido/inválido segundo 19 regras: (1) algum bit em [0x4000,0x10000] com algum bit em [0x400000,0x1000000]; (2) algum bit em [0x80000,0x200000] com algum bit em [0x2,0x2000]; (3) 0x20 com 0x10 (VKL com código 13); (4) 0x4 com 0x8 (bgBlur com bgReplacement); (5) 0x10 com 0x8; (6) 0x10 com 0x200; (7) 0x10 com 0x4; (8) 0x200000 com algum bit em [0x2,0x2000]; (9) 0x200000 com algum bit em [0x4000,0x10000]; (10) studioVoice (0x10000) com micNR (0x4000); (11) studioVoice com micEC (0x8000); (12) 0x4 com 0x200 (bgBlur com bgRemove); (13) 0x8 com 0x200 (bgReplacement com bgRemove); (14) 0x8 com 0x200 e 0x4; (15) 0x400 com 0x4; (16) 0x400 com 0x8; (17) 0x400 com 0x10; (18) 0x400 com 0x20; (19) 0x400 com 0x2 (eyeContact). Combinação inválida devolve −901; as regras com 0x200 e 0x200000 são inalcançáveis pela via in-flight (esses bits nunca entram na máscara) e só existem na API pública. Fonte: R51-GRAFO.md GR-3 (item 1601, 95%).
- [ ] R51-GR-2 — Reconstrução da lista de load (limpar + reempilhar structs de 0x2c0 B): No nosso programa, a cada apply a lista de load é reconstruída do zero: limpa-se o vector (end=begin) e empilha-se um struct de 0x2c0 B por efeito activo, com o código de load em +0x00, enabled em +0x08, strength em +0x0c (default −1.0), um bloco de floats default em +0x10..+0x3f (−1.0, −1.0, −1.0, 0.1, 0.1, 0.01, 0.2, 0.2, 0.5, 0.5), mode em +0x2a8 (default 21), strength em +0x2ac (default 0.5), multiplier em +0x2b4 (default 2) e modelType em +0x2b8 (default 1). O mapa slot→código de load é: slot 0→1, slot 2→8 (eyeContact), slot 3→4, slot 4→2, slot 5→3, slot 6→0x12, slot 7→0xf, slot 8→6, slot 10→5 (lista separada), slot 11→0x14; os slots 1, 9 e 12 nunca são carregados. O relight (0x12) exige input HDR ou falha com erro próprio; cada push é feito sob o mutex do gestor. Fonte: R51-GRAFO.md GR-4 (item 1602, 90%).
- [ ] R51-GR-3 — Gate "Action required" (tabela estática VSR/VFG + mapa de triples + desconhecido passa): No nosso programa, antes de aplicar um efeito com requisito de hardware verifica-se: (1) se o código está na tabela estática (VSR: acção 3, arquitectura mínima Ampere 0x170; VFG: acção 3, arquitectura mínima Ada 0x190), o efeito só passa se a arquitectura e os tensor cores forem suficientes, senão acção requerida; (2) se o código está no mapa (studioVoice, VKL e código 0xd partilham os mesmos triples {acção 0, minTC 184, arch 400}, {0, 272, 368}, {0, 0, 432}), o efeito passa se algum triple tiver a arquitectura exacta e tensor cores suficientes; (3) se o código não está em nenhuma das duas, passa com log (o "sem tensor GPU" não bloqueia efeitos desconhecidos). A arquitectura é um código de família (0x160 Turing, 0x170 Ampere, 0x190 Ada, 0x1B0 Blackwell). Fonte: R51-GRAFO.md GR-6 (item 1604, 95%).
- [ ] R51-GR-4 — Descriptor de efeito: constantes +0x08=3 e +0x128=−1, e chave de dedup: No nosso programa, o descriptor de efeito de 0x12c B leva duas constantes: +0x08 = 3 (qword, escrita por todos os handlers, nunca lida — tag/versão da struct) e +0x128 = −1 (dword, escrita por eyeContact, VSR e VFG — sentinela "não definido"). A chave de dedup da combinação tem 0x18 B — 8 bytes de flags (enabled de 3 descriptors, um byte de flag em desc3+0xf5, um byte do cabeçalho), 3 floats (desc0+0xe4, desc1+0xe8, desc1+0xec) e o dword desc3+0x128 — e qualquer alteração a estes campos invalida a combinação em cache. Fonte: R51-GRAFO.md GR-8/GR-9/GR-11 (itens 1606/1607/1609, 85%/95%/95%).
- [ ] R51-GR-5 — FrameConfig: 0x90 B completo, 0x80 B embutido, cauda zero descartada: No nosso programa, o FrameConfig tem 0x90 B nos temporários de stack (o ctor escreve +0x80/+0x88 a zero, +0x68 = −1, +0x1c = 21, +0x20 = 0.5) mas é embutido na sessão/nó a stride de 0x80 B (dois configs em +0x00 e +0x80); as cópias (copy-ctor e deep-copy) copiam só +0x00..+0x78 e nunca a cauda +0x80/+0x88, que é zero morto — a sobreposição aparente entre a cauda do primeiro config e a cabeça do segundo é benigna porque a cauda nunca é lida com significado. O sentinela +0x68 (−1) propaga-se de fc0 para fc1. Fonte: R51-GRAFO.md GR-10 (item 1608, 100%).
- [ ] R51-GR-6 — Máscara de validação in-flight (tabela própria, 27 chamadas, bit do pedido corrente): No nosso programa, a máscara de validação in-flight é uma tabela própria código→bit, distinta da máscara de efeitos activos: eyeContact 0x2, bgBlur 0x4, bgReplacement 0x8, código 13 0x10, VKL 0x20, AutoFocus 0x40, código 10 0x400, micNR 0x4000, micEC 0x8000, studioVoice 0x10000, spkNR 0x20000, spkEC 0x40000, código 6 0x400000, código 16 0x80000, código 22 0x100000; bgRemove, vignette, denoise, VSR e VFG têm bit 0 nesta máscara, e os códigos 2, 5, 11, 17, 18, 19, 20 e 21 também. A máscara constrói-se com 27 chamadas (26 slots correntes + o descriptor do pedido, cujo bit é set se activar e clear se desactivar) e valida-se com o validador de combinações (válido devolve 0, inválido devolve −901). Fonte: R51-GRAFO.md GR-1 (item 1599, 100%).

**OTA — PerformSteps, CLSID, `0xffffe2b1` (R51-OTA.md):**

- [ ] R51-OT-1 — PerformSteps — implementação em 0x101a8de0 (vtable CComObject<CNVInstallManager2> 0x1047f27c, slot +0x2c): no Broadcast a implementação COM de PerformSteps(steps, pPackageRoot) está em 0x101a8de0, confirmada por RTTI (".?AV?$CComObject@VCNVInstallManager2@@@ATL@@") e pela cadeia mapa-de-objectos [69] (CLSID {5750e387-77b4-4ef6-ab37-9c3720ceeaf5}) → criador 0x101addf0 → ctor 0x101aec80 (movl $0x1047f27c). No nosso programa (CPU): o runner de topo é uma função fina e estável com a mesma assinatura (passos, raiz) que delega no trabalhador interno, sem lógica própria. Fonte: R51-OTA (OT-1), NVI2.dll vtable 0x1047f27c + RTTI + ctor 0x101aec80. Fonte: R51-OTA.md OT-1 (item 1614, 100%).
- [ ] R51-OT-2 — PerformSteps — reencaminhador para (this+0x24)->vtable[0x130] (trabalhador real por identificar): no Broadcast o corpo de PerformSteps (0x101a8de0, 0x26 B) só faz this+0x24 e chama o slot 0x130 da vtable desse sub-objecto; this+0x24 nasce a NULL no ctor e é preenchido depois. No nosso programa (CPU): manter a mesma separação — a entrada de topo não executa, o trabalhador interno executa — e registar quem preenche o ponteiro do trabalhador antes de o chamar. Fonte: R51-OTA (OT-2), NVI2.dll 0x101a8de0 + ctor 0x101aec80. Fonte: R51-OTA.md OT-2 (item 1615, 95%).
- [ ] R51-OT-3 — CLSID do setup.exe — GUID-alias {f49035c3-f8c6-40ed-aa31-abd9a31ef0cf} remapeado para NVInstallManager2: no Broadcast o setup.exe passa a DllGetClassObject o alias {f49035c3-f8c6-40ed-aa31-abd9a31ef0cf} (16 B em 0x440d5c) e o wrapper exportado DllGetClassObject @ 0x101aca10 da NVI2.dll substitui-o pelo CLSID real {5750e387-77b4-4ef6-ab37-9c3720ceeaf5} antes do lookup no mapa de objectos (entrada [69]); o alias-irmão {b657e3e6-e0c8-41b2-8aac-4f546b1ed086} mapeia para o NVInstallManager v1 {a9c8f210-55eb-4849-8807-ec49c5389a79}. Não há ofuscação/XOR. No nosso programa (CPU): IDs públicos estáveis nos ficheiros de config, remapeados para a implementação interna numa só tabela. Fonte: R51-OTA (OT-3/OT-4), NVI2.dll 0x101aca10 + tabela 0x1043dca0/0x1043dcb0 + mapa de objectos. Fonte: R51-OTA.md OT-3 (item 1616, 100%).
- [ ] R51-OT-4 — Código 0xffffe2b1 (−7503) — nome exacto DESCONHECIDO (erro genérico interno do Core): no Broadcast 0xffffe2b1 é devolvido em pelo menos 5 caminhos distintos (init do processador, resamplers de áudio, refcount/release, F122 falha de formato ×2 com obj+0x2b4=e2b1 e obj+0x2b0=3); não é NvCV_Status (docs públicos: NVCV_SUCCESS = 0, 50+ nomes sem valores) e não há tabela de nomes no binário (64 imediatos da família 0xFFFFE2xx todos em .text, zero em .rdata; zero strings ERR_*/e2b1/7503). Resolveria: header/fonte interno da NVIDIA ou observação em runtime no Windows (A16). No nosso programa (CPU): nunca reutilizar estes códigos sem nome — o nosso enum tem valores pequenos e função código→string própria. Fonte: R51-OTA (OT-5), Core + docs Maxine AR 1.1.0 / VFX. Fonte: R51-OTA.md OT-5 (item 1618, parcial).
- [ ] R51-OT-5 — Mapa de objectos ATL da NVI2.dll — 80 entradas, coclasses e criadores: no Broadcast o mapa de objectos é um array de 80 ponteiros (0x105a1a48–0x105a1b88) para entradas de 0x20 B; entradas criáveis têm pfnGetClassObject 0x1004f2c0 e criador próprio (ex.: NVAppPhase {4054f488…} → 0x1004c5f0; NVInstallManager {a9c8f210…} → 0x101add70; NVInstallManager2 {5750e387…} → 0x101addf0); entradas com getCO=0 são só registo e o lookup salta-as; nenhuma entrada contém os GUIDs-alias. No nosso programa (CPU): uma só tabela de registo de componentes (ID → fábrica), com entradas inertes marcadas como tal em vez de apagadas. Fonte: R51-OTA (OT-6), NVI2.dll 0x105a1a48–0x105a1b88. Fonte: R51-OTA.md OT-6 (item 1619, 95%).

**PERGUNTAS — `imageBase64`, `json_value`, dataflow (R51-PERGUNTAS.md):**

- [ ] R51-PQ-1 — imageBase64 -> bytes inline (payload tipo 3), como o .node deles — quando a UI envia uma imagem como "imageBase64" (fundo gerado por IA, isAIGeneratedImage=true), o .node 0x180051ca0 (ctor do work item GenAI, vtable 0x18012a7a8) lê a chave, descodifica com o wrapper 0x18004dd00 (binary_from_base64 + transform_width 8/6, R50) e copia os bytes (memcpy + NUL, tamanho em u32) para um payload de 0x40 B: +0x0 enabled (bool), +0x8 tipo (1=caminho em ficheiro, 2=baked-avatar-image?N, 3=bytes inline), +0x10 buffer, +0x18 tamanho, +0x38 flag = imageFilePath contém "frame-select-option?". O payload vai para o slot +0x38 do struct de opção de 0x48 B. No Core NÃO há leitor da string imageBase64 (0 strings base64 no Core) — o Core só recebe os bytes já descodificados, via SetObject chave 0x1c -> bgReplacement 0x5fdf0 (R40-AX11). No nosso programa: aceitar imageBase64, descodificar para bytes e tratá-los como fundo inline tipo 3, com os tipos 1 e 2 no mesmo struct; o "new image id" é logado como "[UIBKND] new image id : <id>". Fonte: R51-PERGUNTAS.md PQ-1 (item 1621, 100%).
- [ ] R51-PQ-2 — Dois construtores JSON, como os deles (nlohmann/json 3.11.2) — o Core tem DOIS construtores com o carimbo "961c151d… 3.11.2": 0x180021b40 = json_value(value_t) nu (união em +0, NÃO guarda a tag; 23 sítios — 14 null, 5 com o tipo lido em runtime pelo parser, 1 object, 3 discarded) e 0x18007f870 = basic_json(value_t) (tag em +0, união em +8; 3 sítios, todos null, dois dentro do descodificador de config 0x18019baa0). NÃO é json vs ordered_json: os dois constroem o mesmo object_t (std::map, mesmo helper 0x1800183d0) e os tamanhos por tipo são iguais (object->map, array 0x18, string 0x20, boolean 0, números 0, binary 0x28). O .node só tem o construtor completo (0x18006c790, tag em +0, união em +8; o caso objecto embute o alloc do map 0x10 + head node 0x50). O ramo default dos três é "object=nullptr; if (t==null) lança other_error 500 com o carimbo" — o lançamento é código morto (null tem case próprio; discarded=9 volta sem lançar). No nosso programa: distinguir "construir só o valor" (união) de "construir o valor etiquetado" (tipo+valor); o parser constrói pelo tipo lido; discarded constrói-se sem erro; não reproduzir o lançamento 500. CORRIGE a R50-PQ-3, que fica SUPERADA. Fonte: R51-PERGUNTAS.md PQ-2 (item 1622, 100%).
- [ ] R51-PQ-3 — Só um iterador dataflow do Boost, como os deles — o único iterador dataflow do Boost instanciado é o descodificador Base64 (binary_from_base64 + transform_width 8/6, passo .node 0x180075e30, wrapper 0x18004dd00, tabela reversa 0x18012a150; R50). A excepção dataflow_exception (.node 0x18004c0f0, vtable 0x18012a6c0) só é construída com o código 1 ("attempt to decode a value not in base64 char set", 1 só chamador 0x180075fa7, 1 só throw 0x180075fb0); os códigos 0 (codificador base64_from_binary), 2 (xml_escape), 3 (comparação de iteradores) e 4 (multibyte) do what() 0x18004c110 são valores mortos — não há iterador xml_escape (0 strings "&amp;"/"&lt;"/etc.), nem mb_from_wchar (MultiByteToWideChar/WideCharToMultiByte são só imports kernel32), nem codificador Boost (o codificador 0x180081c60 é manual). No Core não há iteradores nenhuns (0 strings dataflow/base64). No nosso programa: só precisamos do descodificador Base64 com a mesma excepção de char inválido; não implementar xml_escape nem multibyte por causa desta frente. Fonte: R51-PERGUNTAS.md PQ-3 (item 1623, 100%).

**RING — código 1, 15 efeitos, r13, IAMStreamConfig (R51-RING.md):**

- [ ] R51-RG-1 — Registo de efeitos: 16 nomes, 22 IDs, local=0 / cloud=1, default 1 = cloud; tabela de 15 sem relighting; 6 IDs órfãos. O Core mantém um registo de efeitos no global `0x2c2ce0`, construído pela função `0x86470` (4 mapas): nome→índice (16 entradas), ID→índice (22 entradas), string de tipo→int (`"local"`→0, `"cloud"`→1) e índice→tipo de processador (começa vazio; preenchido a partir da config). Nomes e índices: spk_bnr→0, spk_rec→1, mic_bnr→3, mic_rec→4, eye_contact→8, bg_blur→9, bg_replace→12, auto_frame→15, video_denoise→18, vignette→17, relighting→13, bg_remove→11, studio_voice→7, virtualDeskLight→14, videoSuperResolution→20, videoFrameGeneration→21. IDs e índices: 0x20000→0, 0x40000→1, 0x4000→3, 0x8000→4, 0x400000→6, 0x2→8, 0x4→9, 0x400→10, 0x8→12, 0x40→15, 0x80000→16, 0x100000→22, 0x1000000→23, 0x200000→24, 0x100→18, 0x80→17, 0x10→13, 0x200→11, 0x10000→7, 0x20→14, 0x1000→20, 0x2000→21. Nome→ID: spk_bnr 0x20000, spk_rec 0x40000, mic_bnr 0x4000, mic_rec 0x8000, eye_contact 0x2, bg_blur 0x4, bg_replace 0x8, auto_frame 0x40, video_denoise 0x100, vignette 0x80, relighting 0x10, bg_remove 0x200, studio_voice 0x10000, virtualDeskLight 0x20, videoSuperResolution 0x1000, videoFrameGeneration 0x2000. Tipo de processador: 0 = local, 1 = cloud (função `0x88c80` segue o tratamento local quando `0x88370` devolve 0; a config enviada tem todos os efeitos `"local"`; o default 1 em `0x88470` é o fallback cloud para efeitos não declarados, e `0x88370` devolve 1 quando o mapa está vazio). O `.node` confirma do lado JS: a função `0x51140` lê `effect_processor_type` → `bg_blur` no `global_config.json` e compara com a string `"local"` para seguir o caminho local. A tabela de 15 valores no ctor do singleton `0x1f0a0` é todos os efeitos nomeados excepto relighting (0x10) — o motivo da ausência é aberto. Seis IDs órfãos sem nome (0x400000, 0x400, 0x80000, 0x100000, 0x1000000, 0x200000; índices 6, 10, 16, 22, 23, 24) caem no caso default/erro `0x8a297` do switch em `0x88c80`; as suas identidades são DESCONHECIDAS (candidatos apenas: ASL/3DVC/FGX/MicSV, da tabela de códigos curtos em `.rdata` 0x23518c — mapeamento NÃO afirmado). Desalinhamento config vs Core: a config tem `asl_effect` e não tem `videoFrameGeneration`; o Core tem `videoFrameGeneration` e não tem `asl_effect`. O caminho exacto de preenchimento do mapa índice→tipo (+0x8) a partir da config não foi traçado. Fonte: R51-RING.md RG-5/RG-6/RG-7/RG-8/RG-13 (item 1630, 100%).
- [ ] R51-RG-2 — O código de notificação 1 não tem produtor em nenhum binário disponível localmente (negativo provado). O código de notificação 1 do ring M4 não tem produtor em nenhum binário disponível localmente — negativo provado na R51. Core: só há 2 sítios `lock cmpxchg [reg+4]` em todo o `.text` (`0x212f00`, `0x212f28`, ambos no tracker `0x212dc0`, ambos CONSUMOS); os 43 sítios `movl $1,0x8(%reg)` foram todos verificados e nenhum está numa função que referencie a vista M4 (offset `0x3ac8`) — os 5 mais próximos do produtor são inicialização de objectos COM na fábrica `0x20bcf0` (refcount 1); dos 3682 sítios `mov reg->[reg+8]`, os 15 candidatos em funções do produtor foram todos explicados (fábrica + publish, que ZERA o cabeçalho M4). O publish `0x211200` só guarda o ponteiro da vista (`mov %rbx,0x3ac8(%rsi)` em `0x211f9b`) e zera o cabeçalho (edi=0 em M4+0/+4/+8/+0xc/+0x10, memset 0x400 em +0x14). O tracker `0x212dc0` consome os códigos 1 e 2 (limpa o slot com cmpxchg; o código 2 só é limpo pelo último watcher) e nunca produz o código 1. A vcam só notifica o código 2, e só no caminho de sucesso (os dois chamadores de `0x17960` só chamam quando o retorno é 0; a hipótese "return −1 → código 1" está morta). O `.node` extraído não tem código SHM (só 9 exports do Core via GetProcAddress, sem importar `NvBroadcastCore.dll`); o exe tem 0 ocorrências do GUID; no `app.asar` a única ocorrência de "poke" está dentro de "spoken-lang" (falso positivo). O que resolveria a identidade do produtor: um caminho de opcode `SetObject` no Core, ou um trace em runtime (A16 — impossível aqui). Fonte: R51-RING.md RG-1/RG-2/RG-3/RG-4 (item 1626, 100%).
- [ ] R51-RG-3 — O GUID de abertura do ring é um literal anónimo hardcoded, o ponto de encontro entre produtor e consumidor. O GUID usado para abrir o ring/SHM é `9279cdca-3ce4-4cd3-a35a-78685ddff715`: literal fixo no Core em `0x180265cd8`, referenciado uma única vez em `0x20f4ae` no ctor `0x20f160` via `std::string::assign` (36 chars) para o objecto produtor +0x28, e o mesmo do lado da vcam (singleton+0x28). Não tem nome simbólico em nenhum binário: 0 ocorrências do GUID no `.node` extraído, no `app.asar` e no `NVIDIA Broadcast.exe`, e nenhum nome adjacente no `.rdata` do Core em volta de `0x265cd8` — é um literal hardcoded anónimo, o ponto de encontro bem conhecido. Os outros 3 nomes SHM são GUIDs por sessão gerados pelo produtor, codificados com o codec SUB/XOR e transportados na cauda do cabeçalho (+0x184c/+0x1870/+0x1894), descodificados pelo Init da vcam `0x163d0`. Fonte: R51-RING.md RG-9 (item 1634, 95%).
- [ ] R51-RG-4 — Ordem IAMStreamConfig: SetFormat(3)/GetFormat(4) a 95% — falta só o texto literal de strmif.h. A ordem IAMStreamConfig é SetFormat no slot 3 e GetFormat no slot 4, a 95% (item 1527; era 90% na R50). Prova funcional no binário a 100%: o slot 3 comporta-se como SetFormat (recebe `AM_MEDIA_TYPE*`, valida, muda o estado do pin) e o slot 4 como GetFormat (recebe `AM_MEDIA_TYPE**`, devolve uma cópia nova, S_OK), em x64 e x86 — as assinaturas diferem, por isso a atribuição é forçada. Corroboração documental: a página MSDN "IAMStreamConfig Interface" (ms784115) confirma a interface (a lista de métodos não renderizou no fetch); um capítulo Pearson/Microsoft Press declara uma classe que a implementa na ordem SetFormat, GetFormat, GetNumberOfCapabilities, GetStreamCaps; o sample CKCamStream implementa-os nessa ordem; a página Learn de IAMVideoControl lista SetMode antes de GetMode (interface irmã, mesmo header, mesma convenção). Falta 5%: o texto literal da declaração em strmif.h/strmif.idl (Windows SDK numa máquina Windows). Não foram lidas fontes LGPL (Wine strmif.idl, mingw strmif.h, DirectShowLib — A8). Os bindings Go listam os métodos por ordem alfabética — inúteis. Pergunta lateral para a R52 (não correcção): se a ordem do SDK para IKsPropertySet for Get(3)/Set(4)/QuerySupported(5) como afirmado na R49, a vcam ESTÁ trocada só para IKsPropertySet (stub no slot 3, Get no slot 4) — inofensivo porque o Set é um stub E_NOTIMPL; falta o texto de ks.h para decidir. Fonte: R51-RING.md RG-11/RG-12 (item 1636, 95%).
- [ ] R51-RG-5 — Correcção R50 RG-13: o escritor das quatro escritas é o ctor `0x20f160` (r13=0); `0x20e0e7` é um timed wait. CORRECÇÃO à R50 RG-13 (que atribuía as escritas à função `0x20e0e7`): as quatro escritas `[r15+0x31f0]=r13`, `[r15+0x31f8]=3`, `[r15+0x31fc]=-1`, `[r15+0x3200]=r13d` e o `memset 0x3110` via `0x1df114` estão TODAS no ctor do produtor `0x20f160` (`0x20f1ff`–`0x20f23f`), e r13 lá é 0 (`xor %r13d,%r13d` em `0x20f1a1`) — logo `[r15+0x31f0]=0` e `[r15+0x3200]=0`. Não há segundo escritor: o único `movl $3,0x31f8` do Core é o do ctor. A função real em `0x20e0e7`–`0x20e4d7` (limites por `.pdata`) é um timed wait (deadline FILETIME→µs, backoff pause/Sleep, Release de refcount via `[r13]` em `0x20e2b9`); r13 é um parâmetro live-in (holder de objecto com refcount), sem chamadores E8 nem referências lea — aparece só como RVA numa tabela de dados em `.rdata` (~0x2a66e8) cujo consumidor não foi encontrado em `.text`, por isso o valor de r13 do lado do chamador fica DESCONHECIDO (resolver: encontrar o consumidor da tabela, ou trace em runtime, A16). Fonte: R51-RING.md RG-10/RG-C-1 (item 1635, 90% para a correcção, parcial).


**Traduções CPU (Rodada 52) — valor 5 P216, layouts NVDEC sem desvio, Mode48+0x10, vector IMoniker, tabela código→nome, produtores HighLoad dentro do Core, _Move, __LINE__, duas numerações, cauda fgxMultiplier, kind 10, campos 2000/5000, ficheiro temporário, EyeSizeSensitivity 2–5, consumidor das listas, CNVInstaller + GUIDs, picker livePortrait, ASL, IKsPropertySet (R52-*.md):**

**KE — valor 5 / layouts / reconfiguração (R52-KE.md):**

- [ ] R52-KE-1 — [FORMATOS] A tabela de formatos de superfície está completa e fechada: 0=NV12, 1=P016, 2=YUV444, 3=YUV444_16Bit, 4=NV16, 5=P216 — o 5 é o P216, 422 de 16 bits semi-planar. No Broadcast, o valor 5 do `cudaVideoSurfaceFormat` é o `P216`: está escrito com o valor explícito `=5` no header do Video Codec SDK 13.x (13.0 e 13.1), e o binário confirma a semântica (422, mais de 8 bits, semi-planar, 1 plano de croma, altura de croma cheia). Os headers 12.x e anteriores nem sequer definem NV16/P216 — o enum tinha só 4 valores até ao 12.2. Regra para o nosso programa: a nossa tabela de formatos de superfície tem exactamente estes 6 valores com estes nomes e números, e o P216 tem o seu próprio caminho de 16 bits 422 (nunca cai no kernel NV16 de 8 bits nem no wrapper 422 genérico) (`0xe0f60` + header SDK 13.0 `dynlink_cuviddec.h` linhas 93–102). Fonte: R52-KE.md KE-1 (item 1639, 100%).
- [ ] R52-KE-2 — [ARQUITECTURA] Os layouts NVDEC são os dos headers públicos — reproduzir os offsets do `nvcuvid.h` 13.x, sem ajuste por build. No Broadcast, as structs `CUVIDDECODECAPS` (88 B) e `CUVIDDECODECREATEINFO` (112 B) têm exactamente os offsets do header público do Video Codec SDK 13.x: `display_area` a `+0x2c`, `OutputFormat` a `+0x34`, `DeinterlaceMode` a `+0x38`, `vidLock` a `+0x48`; na CAPS, `bIsSupported` a `+0x18` (depois de `reserved1[3]`), a máscara de formatos a `+0x1a`, `nMaxWidth` a `+0x1c`, `nMaxHeight` a `+0x20`, `nMaxMBCount` a `+0x24` — provado campo a campo no `HandleVideoSequence` (`0xe0f60`) e pelos dois `memset` (88 e 112 B). Não há nenhum desvio de layout nesta build (a ideia de desvio vinha de comparar com o header 7.0, obsoleto, que tinha `Reserved1[4]`). Regra para o nosso programa: as nossas structs de capacidades e de criação do descodificador usam estes offsets e tamanhos tal como estão no header — nada de "desvios" locais — e um teste verifica `sizeof` 88/112 e os offsets de `OutputFormat`, da máscara e de `display_area` (`0xe0f60` + headers SDK 10.0–13.1). Fonte: R52-KE.md KE-2 (item 1640, 100%).
- [ ] R52-KE-3 — [ARQUITECTURA] Reconfigurar o descodificador usa uma terceira struct própria (`CUVIDRECONFIGUREDECODERINFO`, 128 B) — nunca reutilizar a struct de criação. No Broadcast, quando o formato muda sem mudar de codec/croma/dimensões codificadas, a função `0xe23b0` constrói um `CUVIDRECONFIGUREDECODERINFO` e chama `cuvidReconfigureDecoder`: `ulWidth` / `ulHeight` com as dimensões codificadas, `ulTargetWidth` / `ulTargetHeight` com as dimensões correntes (de display quando há crop), `ulNumDecodeSurfaces`, `display_area` a `+0x44` (depois de 12 dwords reservados) e `target_rect` a zero. Regra para o nosso programa: a nossa reconfiguração tem a sua própria struct com estes campos e offsets — um `createinfo` passado ao reconfigurador poria a largura no sítio do número de superfícies e a área de display no sítio do `vidLock` (`0xe23b0` + header SDK 13.0). Fonte: R52-KE.md KE-3 (item 1641, 100%).

**Q1 — Mode48, monikers, tabela código→nome, Attach (R52-Q1.md):**

- [ ] R52-Q1-1 — O byte Mode48+0x10 é sempre 0 e nunca é lido por nenhum caminho da DLL (escrito a 0 nos enumeradores MF `0x1f85d0` e DShow `0x201030`; o match loop de `0x207d00` compara só +0x00..+0x0c; `0x205e90` lê só os DWORDs): papel semântico DESCONHECIDO; hipótese: campo morto/reservado. O que resolveria: o PDB ou um chamador que o ponha a 1. Fonte: R52-Q1.md Q1-1 (item 1642, 90%).
- [ ] R52-Q1-2 — `lista+0x90` é `std::vector<IMoniker*>` (monikers DShow dos dispositivos, paralelos ao vector de dispositivos, indexados pelo índice do dispositivo): provado pelo consumidor `0x20a060` (`BindToObject` com IID_IBaseFilter), pelo push em CreateDevice `0x20902f–0x209059`, pela origem em `IEnumMoniker::Next` (`0x208457`/`0x2091d7`, categoria `CLSID_VideoInputDeviceCategory`) e pelo release loop `0x209ca9–0x209cf7`. O dtor da lista `0x23b40` liberta o buffer SEM Release (os monikers vazam no dtor). Fonte: R52-Q1.md Q1-2 (item 1643, 100%).
- [ ] R52-Q1-3 — `lista+0x68` é um `std::vector` de elementos de 8 B, trivialmente copiáveis por `memcpy` (`0x1e3b80`, `sar $0x3`), nunca preenchido nem lido por nenhum caminho da DLL (zerado no ctor, copiado, libertado sem dtors): tipo semântico do elemento DESCONHECIDO; o que resolveria: o PDB ou um chamador fora da DLL que o preencha. Fonte: R52-Q1.md Q1-3 (item 1644, 85%).
- [ ] R52-Q1-4 — Tabela código→nome de `0x1fb300` completa (códigos 0–0x37: 0 `Base`, 1 `RGB32`, 2 `ARGB32`, 3 `RGB24`, 4 `RGB555`, 5 `RGB565`, 6 `RGB8`, 7 `AI44`, 8 `AYUV`, 9 `YUY2`, 0x0a `YVYU`, 0x0b `YVU9`, 0x0c `UYVY`, 0x0d `NV11`, 0x0e `NV12`, 0x0f `YV12`, 0x10 `I420`, 0x11 `IYUV`, 0x12 `Y210`, 0x13 `Y216`, 0x14 `Y410`, 0x15 `Y416`, 0x16 `Y41P`, 0x17 `Y41T`, 0x18 `Y42T`, 0x19 `P210`, 0x1a `P216`, 0x1b `P010`, 0x1c `P016`, 0x1d `v210`, 0x1e `v216`, 0x1f `v410`, 0x20 `MP43`, 0x21 `MP4S`, 0x22 `M4S2`, 0x23 `MP4V`, 0x24 `WMV1`, 0x25 `WMV2`, 0x26 `WMV3`, 0x27 `WVC1`, 0x28 `MSS1`, 0x29 `MSS2`, 0x2a `MPG1`, 0x2b `DVSL`, 0x2c `DVSD`, 0x2d `DVHD`, 0x2e `DV25`, 0x2f `DV50`, 0x30 `DVH1`, 0x31 `DVC`, 0x32 `H264`, 0x33 `MJPG`, 0x34 `420O`, 0x35 `HEVC`, 0x36 `HEVC_ES` (GUID `{53564548-0000-0010-8000-00AA00389B71}`, FOURCC `'HEVS'`), 0x37 `Other` (subtipo desconhecido); função switch em `0x1fbc40`, jump table em `0x1801fc050`; GUIDs MF/DShow dos códigos 1–6 corrigidos (ver Q1-C-6); códigos 7–0x36 seguem a regra FOURCC `{FOURCC-0000-0010-8000-00AA00389B71}` (Microsoft Learn, "Video Subtype GUIDs" / "Media Type Identifiers"). Fonte: R52-Q1.md Q1-4 (item 1645, 100%).
- [ ] R52-Q1-5 — Nomes dos métodos de `SourceReaderBase` (item 1330): DESCONHECIDO — só o PDB (`NvBroadcastCore.pdb`, CodeView GUID `{62815B39-099A-4325-A9F2-D76832BBEC34}`) os resolveria; 0 PDB no payload, 38 exports sem nenhum desses nomes. As vtables (`0x262148` MF, `0x263118` DShow, 30 slots cada) estão mapeadas por endereço, sem nomes. Fonte: R52-Q1.md Q1-5 (item 1646, 0%).
- [ ] R52-Q1-6 — O 5.º argumento de Attach MF (`0x1fc830`, lido em `rbp+0x7f`) e Attach DShow (`0x203380`, lido em `rsp+0x100`) é o bool "already in queue", passado como 3.º argumento ao enumerador de modos (`0x1f85d0` / `0x201030`) quando o 4.º argumento (enumerar modos) != 0; no enumerador, o seu único uso vivo é saltar o log `"Enumerating all modes for the device"` (MF `0x1f872c`, DShow `0x20114f`); as 11 passagens a `0x0bac0` recebem-no como argumento morto. Em CreateDevice, `DeviceInfo+0x01` = (symbolic link achado na árvore `lista+0xa8`) (`0x2087e4: setne`); se 1, o moniker NÃO é empurrado para `lista+0x90` (`0x2088dc: jne 0x20905f`). `DeviceInfo+0x08` ("mapped") é escrita no enumerador MF (`0x1ebf8b`) e o seu uso posterior fora dos enumeradores é DESCONHECIDO (residual). Fonte: R52-Q1.md Q1-6 (item 1647, 95%).

**Q2 — HighLoad, std::function, __LINE__, telemetria (R52-Q2.md):**

- [ ] R52-Q2-1 — Mapear o `HighLoadMsg` de 0x30 B (message_len+ptr +0x00/+0x08, message_size +0x10, status +0x14, message_type +0x18, message_duration +0x1c, percent `double*` +0x20, message_priority +0x28) e traduzi-lo para o nosso programa CPU: o produtor constrói a mensagem com o nome do evento e a duração (1000 ms áudio / 10000 ms vídeo+GPU) e a pré-despacho traduz o tipo para o nome HighLoad (`HighLoadNotifGpuComputeImmediate/Sustained`, `HighLoadNotifGpuMemoryImmediate/Sustained`, `HighLoadNotifVideoEffectLatency`, `HighLoadNotifAudioEffectLatency`) com o valor arredondado (`*(double*)percent + 0.5`) e a unidade `"percent"`/`"none"`. Fonte: R52-Q2.md Q2-1 (item 1648, 95%).
- [ ] R52-Q2-2 — Implementar no nosso programa a máquina de estados de carga da GPU como no Core: aviso imediato quando load > 0.9 ou memória > 0.97 (percent = rácio × 100.0, duration 10000 ms, priority 0); aviso sustained com latch (só dispara uma vez enquanto load > 0.9; quando volta a ≤ 0.9 envia o "back to normal" — o equivalente ao tipo 22); sem "clear" para memória; nomes de mensagem `"Warning: GPU load very high. Consider disabling some effects or closing some apps."` e `"Warning: GPU memory usage very high. Consider disabling some effects or closing some apps."`. Fonte: R52-Q2.md Q2-1 (item 1648, 95%).
- [ ] R52-Q2-3 — Implementar no nosso programa os produtores de latência de efeito como no Core: vídeo — quando a latência média de frame excede o limiar (budget + W%), notificação tipo 25 com o nome `"video-effects-quality-drop-lowend-GPU"`, priority 1 (Sustained), duration 10000 ms; áudio — quando a latência excede 2000.0 / 50.0 numa janela de 30 s, tipo 23 com `"audio-effects-quality-drop-feature-disable"` (priority 0, duration 1000 ms) e "Switching audio to passthrough mode", tipo 24 ao re-activar (`"Switching audio from passthrough to feature effect"`) e tipo 25 com `"audio-video-effects-performance-drop"` (priority 1). Fonte: R52-Q2.md Q2-1 (item 1648, 95%).
- [ ] R52-Q2-4 — Implementar no nosso programa o dispatcher de eventos genéricos como no Core: jump table por tipo; tipos 19/20/21 rejeitados com erro −4066 (`0xfffff05e`) e log `"Unknown generic core event notification requested to be sent"`; sem callback registado, erro −4065 (`0xfffff05f`); pré-despacho só para os tipos 17/18/25; os outros tipos passam directos ao callback registado. Fonte: R52-Q2.md Q2-1 (item 1648, 95%).
- [ ] R52-Q2-5 — Registar no mapa que o slot `+0x08` da vtable de `std::function` (MSVC STL) é `_Move` — `Impl* (Impl*, void*)`, move-constrói o callable para o buffer de destino e devolve o novo impl; o stub `0x18000fec0` (devolve 0) é o `_Move` dos lambdas sem estado; quando `+0x08 == +0x00`, `_Copy` e `_Move` são o mesmo endereço (funções idênticas fundidas pelo linker). Tabela completa: `+0x00` `_Copy`, `+0x08` `_Move`, `+0x10` `_Do_call`, `+0x18` `_Target_type`, `+0x20` `_Delete_this`, `+0x28` `_Get`. Referência: DeepWiki "Host STL Interoperability" + microsoft/STL `stl/inc/functional`. Fonte: R52-Q2.md Q2-3 (item 1650, 95%).
- [ ] R52-Q2-6 — Registar no mapa que o id de sítio de log do Core é `__LINE__` (85%): intervalo 20–8093, 815 distintos em 1008 sítios, densidade 10%; o mesmo id aparece com mensagens diferentes em 137 de 142 duplicados (mesma linha, ficheiros diferentes); a mesma mensagem `"Telemetry initialization aborted"` tem os ids 711, 765, 773, 783, 791, 799 nos 6 checkpoints da thread de telemetria (passo 8 exacto). Mecanismo: imediato em `r8d` → ctor interno `0x180191760` guarda-o em `+0x7624` do objecto de log por-thread (nível em `+0x7620`, descritor em `+0x7658`) e é emitido como `": <decimal>"`; `__FILE__` não é passado (o descritor `0x18022a7f8` é a interface do logger, não um nome de ficheiro); variante fc10 força nível 0, fc60 preserva o nível do chamador. Fonte: R52-Q2.md Q2-4 (item 1651, 85%).
- [ ] R52-Q2-7 — Implementar no nosso programa o arranque da telemetria como no Core: thread de inicialização linear em 8 checkpoints (roubo da fila em cada um, com descarte de eventos enfileirados antes do fim do init: `"Discarding <N> event(s) queued before telemetry init ended"`); dreno real após o 7.º checkpoint — invocar cada callback enfileirado (`_Do_call`) e destruí-lo (`_Delete_this`), log `"Draining <N> event(s) queued during telemetry init"`, e só depois pôr `ready = 1` (o `xchg` em `0x18003687a`); o 8.º roubo é uma varredura final que descarta retardatários; se `stop` for posto durante o dreno, `ready` NÃO passa a 1. Fonte: R52-Q2.md Q2-5 (item 1652, 90%).
- [ ] R52-Q2-8 — Registar no mapa as fases da thread de telemetria entre checkpoints: (B) identidade — `GetModuleFileNameW` + paths-irmãos `NvTelemetry64.dll` / `telemetry_config.json` + `"NVIDIA Broadcast 2.3"`; (C) endpoints — `Update Telemetry Endpoint` via `https://localized-config-api.gx.nvidia.com/v1?product=Maxine&project=Localized-Config-Maxine`; (D) arranque da thread da sessão de speaker (`0x180032380`, `"Spkr Session Start called"`, `"Audio-Buffer-Speaker-Local"`); (E) relatório de crash da sessão anterior (`"Previous session crashed | time: … | exception: … | module: … | offset: … | app version: …"`); (F) evento de system-info (`"System info event sent | activeGPU: … | gpuCount: … | driver: … | os: …"`, `RtlGetVersion`); (G) sem trabalho próprio; lançador `0x1800344c0` (limpa stop, `_beginthreadex` via trampolim `0x180016610`) e paragem `0x180046760` (stop = 1). Fonte: R52-Q2.md Q2-5 (item 1652, 90%).
- [ ] R52-Q2-9 — Manter o candidato a produtor do tipo 26 (sítio `0x1800790ef` em `0x180078f80`, `(26,0,0,0)` via `+0x2f0(%r14)`, gatilho `0x18010b840` → `0xffffe2b2`, log `"Audio effect failed."`) como HIPÓTESE a 30% (baixou de 40%): nenhum store do wrapper em `+0x2f0` existe no Core; o escritor, se existir, vive nas DLLs de efeito ou num caminho de cópia sem origem no Core. O tipo 26 é real no `.node` (ramo próprio no builder `0x18005ca90`, que não lê o payload). Fonte: R52-Q2.md Q2-2 (item 1649, 30%).
- [ ] R52-Q2-10 — Registar como DESCONHECIDO (com o que resolveria): o significado de `message_type` 1 vs 3 no `HighLoadMsg` (só o remetente genérico `0x18017ef80` os produz; o `.node` não distingue os valores) — resolve-se com trace em runtime (A16) ou com o consumidor a distinguir os valores; e a tensão do campo `+0x20` (Core passa `double*`, `.node` lê double directo) — resolve-se seguindo o callback tsfn do `.node` ou com trace em runtime. Fonte: R52-Q2.md Q2-1 (item 1648, 95%).

**Q3 — duas numerações, expansões, cauda, preset 4 (R52-Q3.md):**

- [ ] R52-Q3-1 — Duas numerações provadas por três tabelas independentes no Core: (a) preset ids 0–22 → códigos (`0x1475c0`, tabela `0x1801476a0`): MSK/AF/BLR/RSZ/VSR/ARF/DNO/EC/FAV/VFX/ARX/EXT/PFG/PBG/RLG/TRN/OVL/VIG/LP/VKL/BP/PVSR/NONE; (b) preset ids → nomes de log (`0x128460`, tabela `0x180128540`, 23 entradas): iguais excepto 5=AR (não ARF) e 6=VDN (não DNO); (c) efeito ids 0–20 → nomes de exibição (switch do formatador `0x124c40`, tabela `0x180124f54`, 21 entradas): 0=None, 1=BGBlur, 2=BGRep, 3=BGRem, 4=AF, 5=VSR, 6=VDN, 7=AR, 8=EC, 9=FAV, 10=VFX, 11=ARX, 12=RLG, 13=TRN, 14=OVL, 15=VIG, 16=EXT, 17=LP, 18=VKL, 19=BP, 20=FGX, default=UNK. O conversor recebe effect ids e produz preset ids. Fonte: R52-Q3.md Q3-1 (itens 1653–1663, 0%).
- [ ] R52-Q3-2 — Tabela corrigida efeito→preset do conversor `0x123c50` (outputs confirmados nos imediatos; só os rótulos de entrada mudam face à R50): 0 None→22, 1 BGBlur→0/2, 2 BGRep→0/13, 3 BGRem→0, 4 AF→1, 5 VSR→(nada, pós-processo), 6 VDN→6, 7 AR→5, 8 EC→7, 15 VIG→17, 18 VKL→19, 20 FGX→só flags frame-gen; default (9,10,11,12,13,14,16,17,19)→`"Invalid Effect in JSON"` + return 6. Presets produzíveis: {0,1,2,5,6,7,13,17,19,22} + 21 via `0x121df0` + 12 via entrada default. Fonte: R52-Q3.md Q3-1j (item 1662, 100%).
- [ ] R52-Q3-3 — Expansões DESCONHECIDAS (9) reenquadradas: FAV (efeito 9 / preset 8), VFX (10/9), ARX (11/10), EXT (16/11), TRN (13/15), OVL (14/16), BP (19/20) são efeitos definidos no switch de exibição mas REJEITADOS pelo conversor e presets nunca produzidos — efeitos desactivados/não implementados na v2.3.0; o binário só imprime o código, sem expansão literal em lado nenhum (Core/.node/JS/configs verificados). PFG (preset 12) e PBG (preset 13) são os únicos vivos: ambos criam o stage `["Transfer"]` no builder; candidato não provado "Post ForeGround/BackGround". Fonte: R52-Q3.md Q3-1a..Q3-1i (itens 1653–1661, 0%).
- [ ] R52-Q3-4 — `bVar6` ("VSR-activo") corrigido: `mode==0` E efeito 5 (VSR) presente+activo E efeito 3 (BGRem) presente+activo E efeito 15 (VIG) presente no mapa C (lookups FNV(5) em `0x123ca7`, FNV(3) em `0x123cf7`, `0x128380(mapa C, 0xf)` em `0x123d65`) — os três efeitos das três entradas de pós-processo de `0x121df0`. (A R50 dizia ARF/RSZ/TRN — rótulos errados, números certos.) Fonte: R52-Q3.md Q3-1j (item 1662, 100%).
- [ ] R52-Q3-5 — Mapa B corrigido: chaves são EFFECT ids — 5=VSR, 3=BGRem, 15=VIG (a R51 dizia ARF/RSZ/TRN); valores presetIds 21/0/17 inalterados. O sync `0x129510` converte via `0x1285a0` e o alias `0x129d00` copia mapa A 21 → mapa C 5 (efeito VSR). Fonte: R52-Q3.md Q3-1j (item 1662, 100%).
- [ ] R52-Q3-6 — Contradição EC→5 reenquadrada (item 1433): o eye contact vivo é o efeito 8, que SE CHAMA `EC` (switch `0x124c40`, caso 8) e vai directo a preset 7 (EC) → `GazeRedirection`; não há "FAV" no caminho vivo (FAV é o código do preset 8, nunca produzido). Novo residual: o efeito 7 (AR) → preset 5 (ARF) → dispatch rejeita (return 2); como o Auto Frame funciona ao vivo é questão aberta (o preset 5 é a chave do mapa B do pós-processo VSR). Fonte: R52-Q3.md Q3-C-3 (item 1433, 100%).
- [ ] R52-Q3-7 — Cauda `2`/`1` do default PVSR, "2" RESOLVIDO: payload+`0x2b0` = `fgxMultiplier` — o caso 20 (FGX) do conversor copia entrada+`0x2c8` (= payload+`0x2b0`) para proc+`0xe4` (`0x180124724`), o reconcile lê proc+`0xe4` para `r12d` (`0x18012803b`) e imprime-o como `' fgxMultiplier='` (`0x1802451c8`, `0x1801281bc`); o "2" da entrada default é o literal `mov $0x2,%r12d` em `0x1801265c4`. O "1" (payload+`0x2b4` → proc+`0xe8`) segue DESCONHECIDO: proc+`0xe8` nunca é lido no Core; candidato não provado: 1 frame interpolado (2×). Fonte: R52-Q3.md Q3-3 (item 1665, parcial).
- [ ] R52-Q3-8 — Entrada default PFG (chave 12) só é criada no caminho frame-gen + VSR: conversor OK E proc+`0xe1 != 0` E proc+`0x70 == 0` E mapa C contém o efeito 5 (VSR, lookup FNV(5) em `0x1801265eb`); cauda {+`0x2a0`=21, +`0x2a4`=0.5f, +`0x2a8..0x2af`=0, +`0x2b0`=2, +`0x2b4`=1} escrita em `0x1801266b4–0x1801266dc`, chave 12 em `0x1801266e6`. Fonte: R52-Q3.md Q3-3 (item 1665, parcial).
- [ ] R52-Q3-9 — `0x1285a0` re-verificado: copia 0x2b8 B do payload e, só se o id de efeito for 5 (VSR), preenche payload+`0x2a8`=W e +`0x2ac`=H (defaults 3840×2160); a entrada default (chave 12) nunca recebe W/H — 2/1 NÃO são W/H (negativo da R51 confirmado, rótulo corrigido de ARF para VSR). Fonte: R52-Q3.md Q3-3 (item 1665, parcial).
- [ ] R52-Q3-10 — Campos fg/bg do Transfer (item 1338): DESCONHECIDO — inventário de "foreground" no Core completo: `'foreground_intensity: '` (log do relight, `0x180232bda`); `' foregroundInitialized='` (obj+`0x4b8`) e `' foregroundStreaming='` (obj+`0x100`) no state dump do BackgroundSourceSwap (função `0x18012e750–0x18012ec49`, com `' backgroundInitialized='` em obj+`0x718`) — fontes de vídeo, não parâmetros do Transfer; `'post-process-transfer'` (`0x180245db8`). O Setup `0x161f80` passa o payload opaco ao slot virtual `+0x10`. `NVVideoEffects.dll` confirmado AUSENTE do instalador (resolvedor eliminado); resolvedor restante: métodos virtuais do `NvMaxineTransfer` ou parser .node/JS das entradas 12/13. Fonte: R52-Q3.md Q3-2 (item 1664, parcial).
- [ ] R52-Q3-11 — Preset 4 (VSR) sem construtor no builder: RESOLVIDO — o preset 4 nunca é produzido: o conversor só produz {0,1,2,5,6,7,13,17,19,22} (9 stores `movl` + 3 `mov %r13d`=0, sem `$0x4`); FNV-1a(4)=`0xcd3ac65e44f721b1` tem 0 ocorrências em todo o Core; o builder `0x143190` só faz finds para 9 ids (0,1,2,6,7,12,13,17,19) e descarta o 4 em silêncio com return 0; `0x121df0` só insere 21/0/17 e a entrada default só a chave 12. O VSR realiza-se pelo pós-processo (efeito 5 → nada no conversor; `"VideoSuperRes"` preset 21 via `0x121df0`; `0x134a90`; `0x1484b0`). O bit 4 do dispatch (`0x810d2`, `0x18012694b`) é morto/defensivo. Lição para o nosso programa: VSR é pós-processo, não stage do grafo. Fonte: R52-Q3.md Q3-4 (item 1666, 100%).
- [ ] R52-Q3-12 — Pool de códigos `0x180244c30–0x180244c98`: além dos códigos, `'VideoFrameGeneration'` (`0x180244c30`, nome JS do frame generation, 4 xrefs), `'None'` (`0x180244c48`, efeito 0) vs `'NONE'` (`0x180244c90`, preset 22), e `'AR'` (`0x180244c50`, grafia curta de ARF no logger `0x128460` e no switch de efeitos). Fonte: R52-Q3.md Q3-1j (item 1662, 100%).
- [ ] R52-Q3-13 — Buscas negativas fechadas: `main.js` (`foreground` 1× log Electron, `overlay` 1× flag Chromium, `transition` 19× media-preview, resto 0×); `renderer_main.js` (`foreground` 275× tokens de tema, `overlay` 51× `overlayClassName`, `Favorite` 4× ícones Fluent UI, códigos 0×); `super_config_helper.json` = tradutor de pré-config do instalador, sem efeitos; `global_config` `effect_processor_type` = 16 efeitos nomeados, nenhum dos 9; `NVVideoEffects.dll` ausente do instalador. Fonte: R52-Q3.md Q3-1k (item 1663, 100%).

**Q4 — nome de +0x00, kinds (R52-Q4.md):**

- [ ] R52-Q4-1 — Formato externo — campo +0x00: o detector de mudança ignora-o; só o caminho explícito o põe a 1 (nome DESCONHECIDO): no Broadcast o detector de mudança 0x7d800 compara w/h (formato+0x04/+0x08), fps (+0x0c/+0x10) e +0x14/+0x18 com o formato em cache, mas NUNCA o +0x00 — o campo não faz parte da identidade do formato; o formato do caminho externo chega por cópia verbatim (0x20e70, 9 dwords + vector) a partir do objecto (0x72470, obj+0xa78) sem nenhum sítio que lhe ponha 1; só o caminho explícito 0x12b5b0 força +0x00=1; o logger 0x1472c0 regista "new_format vs cached_format" em 7 sítios dos ligadores. No nosso programa (CPU): o detector de mudança do formato compara w/h/fps/+0x14/+0x18 e ignora o campo +0x00; só o caminho de configuração explícita põe o campo a 1; o campo chama-se provisoriamente "formatApplied" (0 = por configurar / vindo do dispositivo, 1 = configurado pelo caminho explícito); o nome exacto continua DESCONHECIDO (nenhuma string/enum/RTTI no binário o nomeia — só o PDB o daria, e não existe aqui) (Core 0x7d800 + 0x20e70 + 0x33830 + 0x1472c0 + RTTI (269 ?AV, nenhum do formato)). Fonte: R52-Q4.md Q4-1 (item 1667, 85%).
- [ ] R52-Q4-2 — Blur local — quando o processador é "local", o backgroundblur muda de kind e de effectId (56→33, struct perfMode de 8 B): no Broadcast o registo de efeitos é reescrito uma vez no arranque (0x180051140, chamado da inicialização 0x180067fb0): lê-se o global_config (global_config.json/bin), e se effect_processor_type.bg_blur == "local", o registo 'backgroundblur' (o único com bitmask 0x4) passa de kind 1 / effectId 56 para kind 10 / effectId 33; a partir daí o handler lê perfMode ("perf-mode") e strength e constrói uma struct de 8 B (enabled + perfMode + strength float), e o apply chama SetObject(33, dados, 8) em vez de SetObject(56, dados, ...) — o nome e o bitmask não mudam. No nosso programa (CPU): o backgroundblur tem DOIS modos seleccionados pela configuração do processador — modo normal (effectId 56, struct do kind 1) e modo local (effectId 33, struct perfMode/strength de 8 B); a selecção faz-se UMA vez no arranque, por reescrita do registo de efeitos (nunca por if espalhado no handler); o registo é a única fonte de verdade dos kinds (.node 0x180051140 + registo 0x180149f60 + handler caso 10 + apply caso 10). Fonte: R52-Q4.md Q4-4 (item 1670, 100%).
- [ ] R52-Q4-3 — Kinds sem registo são código morto — o registo é a única fonte de verdade: no Broadcast o handler tem casos para kinds 4 (avatar), 5 (tradução), 6 (checkbox) e 9 (denoiseMode) que NUNCA correm neste build: o registo tem só 15 efeitos com kinds {1,2,3,7,8,11,12,13}, o switch do handler é chaveado só no kind do registo, e não existe nenhum outro escritor de kinds no .node (o único é o patcher do kind 10) — a UI até conhece os nomes (avatar, translation, denoiseMode, perfMode, checkbox no JS), mas sem registo não há entrada. No nosso programa (CPU): NUNCA criar um caso de handler para um kind sem registo na tabela de efeitos; um efeito novo entra primeiro como registo (nome, bitmask, effectId, kind) e só depois como caso do handler; se um caso ficar sem registo, é código morto e remove-se ou marca-se como tal — nunca se lhe inventa um caminho de entrada (.node handler 0x180051ca0 + registo 0x180149f60 + busca exaustiva de escritores de kind). Fonte: R52-Q4.md Q4-4 (item 1670, 100%).

**OLHOS — fio contínuo (R52-OLHOS.md):**

- [ ] R52-OL-1 — O consumidor, ao mapear o ficheiro partilhado, NÃO falha no primeiro arranque: (1) fase 1 — esperar que o ficheiro exista com tamanho != 0, com deadline TOTAL de 300 s medido desde a entrada na função (não por tentativa); (2) fase 2 — depois de mapear, esperar que o estado em [mapeado+0] seja 2 (pronto) ou 3 (erro), com o SEU próprio deadline TOTAL de 300 s medido desde o início da fase 2 (pior caso ≈ 600 s). Dentro de cada fase, o backoff por tentativa é: <8 iterações spin puro, 8..31 `pause`/yield, ≥32 quantum temporizado (QueryPerformanceCounter + SwitchToThread/Sleep(0)) e depois Sleep(1 ms). Em falha de GetFileSizeEx ou estado 3, lançar erro (código 19 no original). Custo: zero no caminho quente (o retry só existe no arranque). Fonte: R52-OLHOS.md OL-3 (item 1673, 95%).
- [ ] R52-OL-2 — O primeiro dword do ficheiro mapeado é uma máquina de estados: 0 = vazio, 1 = reivindicado (o produtor faz `lock cmpxchg` 0→1 para reclamar o ficheiro em exclusividade — se falhar, é erro, não retry), 2 = pronto, 3 = erro. O produtor, depois de reclamar, escreve 0 em [mapeado+8] (o contador de frames consumidos, a zeros no arranque; incrementado pelo consumidor uma vez por frame) e só depois põe o estado a 2. O consumidor faz polling do estado até 2 (sucesso) ou 3 (erro), com os deadlines de R52-OL-1. Nunca ler o conteúdo antes do estado 2. Custo: um `lock cmpxchg` + dois `xchg` por arranque, zero por frame. Fonte: R52-OLHOS.md OL-2/OL-3 (itens 1672–1673, 95%; emenda R53 — OL-1: [mapeado+8] = contador de frames, 0 no handshake).
- [ ] R52-OL-3 — A flag de pronto do header tem TRÊS estados, não dois: 0 = ainda não pronto, 1 = frame pronto (o consumidor só copia quando == 1), 2 = envenenado/morto. Na destruição do produtor ou em falha de inicialização, o produtor envenena o header: escreve um marcador inválido na resolução (o original usa 0xffdeadff em largura e altura) E põe a flag a 2 — para o consumidor nunca continuar a servir o último frame bom como se fosse actual. O setter da flag é sempre com lock do lado do produtor e espelha o valor para o header partilhado. Custo: zero por frame. Fonte: R52-OLHOS.md OL-3 (item 1673, 90%).
- [ ] R52-OL-4 — O ficheiro partilhado (header + frames) vive num directório FIXO e partilhado por todos os utilizadores — no original, `C:\ProgramData\NVIDIA Corporation\NVIDIA Broadcast\temp\` (CSIDL_COMMON_APPDATA + `NVIDIA Corporation\NVIDIA Broadcast\temp\`) — e NÃO no directório temporário do utilizador (GetTempPathA) nem numa lista de tentativas: produtor e consumidor têm de concordar no caminho sem se falarem, por isso o caminho é determinístico (directório fixo + nome de 36 chars). O nome é um UUIDv4 fresco gerado a cada arranque no ctor do bridge (`BCryptGenRandom`); a ofuscação (codec SUB-par/XOR-ímpar com chave literal) vive só no header partilhado, não na geração do nome. O ficheiro abre-se com `CreateFileA` (acesso GENERIC_READ ou GENERIC_READ|GENERIC_WRITE, partilha 7, OPEN_ALWAYS ou CREATE_NEW, `FILE_ATTRIBUTE_TEMPORARY`, retry 3× com Sleep(250 ms) em ERROR_SHARING_VIOLATION) e o tamanho é garantido por extensão com zeros. Em Rust: o mesmo com `std::fs::OpenOptions` + `memmap2`, directório equivalente em `%PROGRAMDATA%`. Custo: zero no caminho quente. Fonte: R52-OLHOS.md OL-2 (item 1672, 95%; emenda R53 — C588/OL-C-1: nome = UUIDv4 fresco, ofuscação só no header).
- [ ] R52-OL-5 — O header partilhado começa com um prólogo de 0x40 B: +0x00 magic (o original usa 0x7a28635c), +0x08 tamanho total do header (0x18d8 no original), +0x10 CRC-32 (tabela, calculado sobre os bytes a partir de +0x40), +0x18 comprimento coberto pelo CRC (0x1898 no original). O produtor escreve o prólogo antes de publicar o primeiro frame; o consumidor rejeita o mapeamento se o tamanho mapeado não for exactamente o esperado (o original falha com erro quando != 0x18d8). O CRC NÃO é verificado a cada frame (R51-OL-6) — serve para validar o header no arranque/diagnóstico. Custo: um CRC por arranque. Fonte: R52-OLHOS.md OL-2 (item 1672, 95%).
- [ ] R52-OL-6 — O tamanho da região dos olhos NÃO é uma geometria fixa nem calculada: é um parâmetro inteiro de 2 a 6 (default 3) (como o `EyeSizeSensitivity` do original — 2 usa uma região menor, 6 usa uma região maior), configurável pelo utilizador e passado ao algoritmo de redirecção. O vector de olhar é um float[2] = (pitch, yaw) em radianos, que o CHAMADOR aloca e o algoritmo preenche (padrão de buffer de saída fornecido pelo chamador, como o `OutputGazeVector` do original). O nosso programa deve expor a sensibilidade do tamanho dos olhos como um controlo 2–6 na janela de controlo (mesmo espírito do original) e guardar o vector (pitch, yaw) por frame para depuração/ajuste. Custo: zero por frame (um inteiro de config + dois floats). Fonte: R52-OLHOS.md OL-5 (item 1675, 90%; emenda R53 — C592/OL-C-5: gama 2–6, default 3).
- [ ] R52-OL-7 — Nunca incluir no header/descritor um campo que só é escrito e nunca lido (o original tem dois: os 2000/5000 do descritor, copiados verbatim para o header e ignorados por toda a gente, e a lista de 12 entradas sempre vazia da R51). Cada campo do nosso header tem de ter um leitor identificado (produtor ou consumidor) e um teste que o lê; campos reservados para o futuro escrevem-se como zero e documentam-se como reservados, não com valores mágicos por escrever. Custo: zero — é só não os criar. Fonte: R52-OLHOS.md OL-1 (item 1671, 90%).

**GRAFO — consumidor das listas, cursor, nomes (R52-GRAFO.md):**

- [ ] R52-GR-1 — Consumidor das listas de load (merge → guardar/adiar → aplicar código 2 → grafo): no nosso programa, a aplicação de efeitos segue a cadeia: (1) reconstruir as listas de load a partir dos descriptors (lista A com os efeitos normais, lista B só com o VSR); (2) fundir A + lista do meio (sempre vazia) + B num só array de structs de 0x2c0 B, sob mutex; (3) se não houver update adiado, aplicar já; senão guardar o array fundido como lista corrente/adiada e aplicar depois no "resume" com flags a zero; (4) na aplicação, procurar primeiro o bgReplacement (código de load 2) e tratá-lo pelo caminho próprio de troca de fundo, e só depois o resto da lista; se não houver código 2, devolver −40; se o ponteiro do grafo for nulo, devolver 0xffffe2b1. Os códigos de load usam a numeração do grafo (2=bgReplacement, 5=VSR, 0x14=VFG, 0x12=relight, 0xf=auto_frame, 8=eyeContact, 1=spkEC, 3=micNR, 4=micEC), distinta da numeração dos descriptors. Fonte: R52-GRAFO.md GR-1 (item 1676, 95%).
- [ ] R52-GR-2 — Construção do vector de bits do validador (cursor end, limite cap, insert só quando cheio): no nosso programa, o vector de bits para o validador de combinações constrói-se percorrendo os bits 2, 4, …, 0x1000000 (códigos 1..24) e empilhando os bits set da máscara por ordem crescente: mantém-se o fim do vector como cursor de escrita e a capacidade como limite; quando o fim chega à capacidade, insere-se (com realocação); senão escreve-se directamente no cursor e avança-se o fim. Depois copia-se o vector, valida-se a cópia e liberta-se o original; a cópia é destruída dentro do validador. Fonte: R52-GRAFO.md GR-2 (item 1677, 100%).
- [ ] R52-GR-3 — Gate de GPU: campo de série mínima só para exibição (30/40), nunca lido pelo gate: no nosso programa, cada entrada da tabela de requisitos de hardware tem código, máscara, acção, arquitectura mínima e um valor de série mínima (30 para o VSR/Ampere, 40 para o VFG/Ada); o gate só usa código, máscara, acção e arquitectura mínima — o valor de série nunca entra na decisão. Quando um efeito não é recomendado, regista-se um registo de não-suportado com máscara, acção, arquitectura mínima, valor de série e tensor cores mínimos, e exporta-se a lista (máximo 50 registos + contagem) para a UI mostrar "Action required". Fonte: R52-GRAFO.md GR-3 (item 1678, 85%).
- [ ] R52-GR-4 — Nomes dos efeitos: 13=relighting ("RLG"), 10="ASL", 6/16/22 sem nome; duas tabelas de registo: no nosso programa, a tabela de efeitos tem: código 13 = relighting (nome curto "RLG"), código 10 = "ASL" (só o nome curto é conhecido; o nome completo não existe no binário), códigos 6, 16 e 22 sem nome (máscaras 0x400000, 0x80000 e 0x100000; participam nas regras de conflito dos grupos G4/G5; não inventar nomes para eles), código 15 = auto_frame (o nome "AutoFocus" é só da camada de UI), códigos 23 e 24 com máscaras 0x1000000 e 0x200000. Há duas tabelas de registo: máscara→código (22 entradas) e código→nome JS (16 entradas); a máscara de efeitos activos rejeita os códigos 2, 5, 6, 16 e 19 com "Effect not mapped" e −45, mas a validação in-flight aceita 6, 16 e 22. Fonte: R52-GRAFO.md GR-4 (item 1679, 100%/90%/95%).
- [ ] R52-GR-5 — Arranque: limpar a lista A, registar 3 listeners, expor a contagem de loads: no nosso programa, no arranque do gestor: limpa-se a lista de load A (fim=início), guardam-se os ponteiros de contexto e do mapa, e registam-se 3 listeners de mudança de estado (índices 1, 2 e 3, um por lista); a contagem de loads (lista A + lista B) expõe-se como um getter sob mutex. A inicialização do gestor regista o mesmo trio de listeners. Fonte: R52-GRAFO.md GR-6 (item 1681, 90%).

**OTA — CNVInstaller, GUIDs, 0xffffe2b1 (R52-OTA.md):**

- [ ] R52-OT-1 — Classe do sub-objecto +0x24 de CNVInstallManager2 = CNVInstaller (vtable 0x10483630, RTTI CComObject<CNVInstaller>); escritor único = FinalConstruct 0x101dbf20 (escrita em 0x101dbf8d); vtable[0x130] = 0x1025ec00 = implementação real de PerformSteps. Fonte: R52-OTA.md OT-1 (item 1682, 100%/100%/95%).
- [ ] R52-OT-2 — Mapa completo dos 14 métodos forwarders de INVInstallManager2 para os slots 0x120–0x150 do worker (ShutdownReboot 0x124 … Installer GET +0x50 devolve +0x24); prova cruzada: slot 0x124 chama InitiateSystemShutdownW e empurra 'CNVInstaller::ShutdownReboot'. Fonte: R52-OTA.md OT-1 (item 1682, 95%).
- [ ] R52-OT-3 — Cadeia v1 manager → v2 manager → worker CNVInstaller (FinalConstruct v1 0x101d8360 cria o v2 em +0x24 via o criador 0x101ae510); worker com 93 slots (0x00–0x170) e mapa QI com 24 entradas. Fonte: R52-OTA.md OT-1 (item 1682, 100%).
- [ ] R52-OT-4 — 0x1043dc90 = {b2fe1952-0186-46c3-baec-a80aa35ac5b8} = GUID do produto NVIDIA Broadcast — chave Uninstall {GUID}_NVIDIABroadcast + tarefa agendada NvBroadcast_{GUID}; 6 sítios em NVI2.dll usam o helper 0x102ebd60 (UuidToStringW + " {%s}"). Fonte: R52-OTA.md OT-2 (item 1683, 100%).
- [ ] R52-OT-5 — 0x1043dcc0 = {f9ff88f6-68e8-4ec9-87c7-e97cdb51f2f2} = CLSID_UseNVExtensionSite; em NVI2UI.dll → CNVUISite {4a439feb-f6fb-437a-a73c-12df77744c9e}; em MaxineThinClientExt.dll → CMaxineThinClientExtSite {a55bfb3d-66cd-4f4c-bdd3-357bf6b947e3}; em NVI2.dll resolve via o resolvedor 0x100ce720 (framework de extensões, não mapa ATL). Fonte: R52-OTA.md OT-2 (item 1683, 100%).
- [ ] R52-OT-6 — OT-2 (sub-ponto aberto): a classe concreta que NVI2.dll devolve para o dcc0 via 0x100ce720 é DESCONHECIDA a partir do binário; resolver por mapa de extensões em runtime ou observação no Windows (A16). Fonte: R52-OTA.md OT-2 (item 1683, sub-ponto DESCONHECIDO — vai para a R53).
- [ ] R52-OT-7 — 0xffffe2b1 (−7503) = erro genérico interno do Core, nome exacto DESCONHECIDO; 18 ocorrências só em NvBroadcastCore.dll, zero no resto do payload; resolvedor = NvCV_GetErrorStringFromCode(−7503) em runtime no Windows (A16) — export confirmado no Core. Fonte: R52-OTA.md OT-3 (item 1684, nome 0% / caracterização 100%).

**PERGUNTAS — +0x38, basic_json null, create<object_t> (R52-PERGUNTAS.md):**

- [ ] R52-PQ-1 — Pseudo-opção "frame-select-option?0" só no picker do livePortrait, como os deles — a UI JS (main.9a096b52.js, offset 4097332) concatena à lista state.images a pseudo-entrada {'imageBase64':'no_data','imageName':'frame-select-option?0','imagePath':'frame-select-option?0','isImageBaked':false} só quando props.abbrevVersion existe, props.inputType==='image', a config do efeito _0x2e33f8[property] existe com showWebcamFrameSelect verdadeiro, props.property==='livePortrait' e props.showWebcamFrameSelect verdadeiro. O tile renderiza com a classe 'frame-select-option-container bg-none p-0 m-0' + div 'frame-select-option' (offset 4046733) e, na máquina de estados (case 0x1b, offset 4115251), imageFilePath==='frame-select-option?0' (tal como includes('baked-avatar-image?')) salta a verificação de existência do ficheiro e vai directo para aplicar (0x2c). No lado nativo a flag +0x38 do payload (imageFilePath contém "frame-select-option?", .node 0x180054d47) NÃO tem consumidor: o worker .node 0x180057110 entrega o payload com tamanho 0x40 (caso tipo 3, jump table 0x18057c70), o dispatcher SetObject do Core 0x18005b170 (chave 0x1c -> caso 0x18005b344) copia só +0x0..+0x37 e zera o +0x38, e o bgReplacement 0x18005fdf0 nunca lê o +0x38 (só enabled +0x0, tipo +0x8, e validação tipo 2 em +0x10/+0x18/+0x20/+0x30). No nosso programa: implementar a pseudo-opção só na UI do livePortrait com a mesma condição, e NÃO implementar leitura nenhuma da flag no Core — é um marcador morto do lado nativo. Fonte: R52-PERGUNTAS.md PQ-1 (item 1685, 100%).
- [ ] R52-PQ-2 — Descodificador de config binária com null por troca, como o deles — o Core 0x18019baa0 (2.937 B; único chamador 0x18019b020, chamado de 0x18001f0a0/0x18002c9f0/0x180091840) abre o ficheiro de config (erros "No json directory provided" / "No key provided" / "Could not open file: "), desencripta o conteúdo com a chave de 64 chars hex '8257aa14f57b434a6b2a98c36a59a572972fac7ab77cc154e02b481519da07fd' (global 0x1802ad680, construída no arranque pelo init estático 0x180003f80 a partir de .rdata 0x18022a6b0, liberta no atexit 0x1802283c0): índices pares subtraem a chave (mod 256), índices ímpares fazem XOR, chave cíclica. Depois itera as chaves (0x18019b250) à procura de "START_EFFECT" (12 B, 0x180250308); aí constrói os dois basic_json null — o temporário via 0x18019b530 (0x18007f870 em 0x18019b57a) e o do nó do mapa via 0x18019aaf0 (insert-or-find FNV-1a, nó 0x40 B, 0x18007f870 em 0x18019abd3 com o null em nó+0x30) — e TROCA os dois valores (tag + união) e destrói o valor antigo com 0x18004e7c0. Função irmã 0x18019aec0: get-or-create por FNV-1a + atribuição ao slot (0x18001d690, nó+0x30). No nosso programa: desencriptar assim, procurar a marca de início de efeito, e instalar o valor por troca com o slot (o null é o valor inicial do slot novo, não o valor final). Ponto aberto: o caminho da troca devolve FALSE e o chamador lança "Failed to decode config binaryies" com FALSE (ver R52-PERGUNTAS §1.2.5) — a polaridade do retorno não está resolvida. Fonte: R52-PERGUNTAS.md PQ-2 (item 1686, 90%).
- [ ] R52-PQ-3 — create<object_t> igual nos dois lados (helper vs embutido) — o Core tem o helper 0x1800183d0 (80 B: malloc(0x10) do map + malloc(0x50) do head node, _Left=_Parent=_Right=self, movw $0x101 em +0x18 do head node, _Myhead=head) com exactamente 2 chamadores (os casos objecto dos dois construtores JSON 0x180021b40 e 0x18007f870); o .node NÃO tem helper e embute a mesma sequência em linha em pelo menos 8 sítios (0x18001d950, 0x18004d88e, 0x18006acde, 0x18006c80b dentro do basic_json 0x18006c790, 0x18006dff2, 0x18007a311, 0x180092722, 0x18009546f — todos com malloc(0x10)+malloc(0x50)+movw $0x101,0x18(%rax)). O objecto é o mesmo (std::map, não ordered_map). No nosso programa: um só construtor de object_t (map + head node com auto-ligações e 0x0101), chamado pelos dois construtores JSON; embutir ou factorizar dá o mesmo objecto. Fonte: R52-PERGUNTAS.md PQ-3 (item 1687, 100%).
- [ ] R52-PQ-4 — Tabela SetObject do Core descodificada — o dispatcher 0x18005b170 (7.644 B) despacha a chave (4..87) por duas tabelas (bytes 0x18005cef8 + dwords 0x18005ce70): 35 casos distintos + default 0x18005cdeb (chave inválida). Chave 0x1c -> caso 0x18005b344 -> bgReplacement 0x18005fdf0 (único chamador); outros casos: 0x4->0x18005b1db, 0x5->0x18005b1f5, 0x6->0x18005b20f, 0x8->0x18005b25c, 0x18->0x18005c602, 0x21->0x18005b243, 0x22->0x18005b229, 0x23->0x18005c4c8, 0x24->0x18005b524, 0x25->0x18005c565, 0x26->0x18005c612, 0x28->0x18005b408, 0x2d->0x18005b3ef, 0x2f->0x18005b3a4, 0x32->0x18005c632, 0x33->0x18005b496, 0x3b->0x18005c64f, 0x3c->0x18005c65f, 0x3d->0x18005c671, 0x40->0x18005c6c5, 0x41->0x18005b3bd, 0x42->0x18005b3d6, 0x49->0x18005c882, 0x4a->0x18005ca59, 0x4b->0x18005cd9c, 0x4d->0x18005cdb5, 0x50->0x18005cdbf, 0x51->0x18005cdcc, 0x52->0x18005cdd9, 0x56->0x18005c854, 0x57->0x18005c86b. No nosso programa: um dispatcher por chave com a mesma tabela; mapear os restantes 34 casos quando for a vez deles. Fonte: R52-PERGUNTAS.md PQ-CL-4 (lateral, frente PERGUNTAS, itens 1685–1687).
- [ ] R52-PQ-5 — Mapa de config por FNV-1a, como o deles — o Core usa um unordered_map com hash FNV-1a de 64 bits (offset basis 0xcbf29ce484222325, prime 0x100000001b3) para os slots de config por chave: 0x18019aaf0 (761 B) é o insert-or-find (nó 0x40 B: string da chave em +0x10, basic_json em +0x30; devolve {nó*, inserido?}) e 0x18019aec0 (346 B) é o get-or-create + atribuição ao slot via 0x18001d690 (nó+0x30). Chamadores do 0x18019aec0: 0x18002c9f0, 0x1800470c0, 0x180091840. No nosso programa: usar o mesmo esquema (FNV-1a + nó com chave + json) para o mapa de config por efeito. Fonte: R52-PERGUNTAS.md PQ-CL-5 (lateral, frente PERGUNTAS, itens 1685–1687).

**RING — órfãos, relighting, mapa +0x8, r13, GUID, IKsPropertySet, MP4 (R52-RING.md):**

- [ ] R52-RG-1 — ID de efeito Core 0x400 (índice 10) é ASL — código curto "ASL" no switch do logger 0x908d0 (string em 0x2351b8) e chave de config "asl_effect" em effect_processor_type; expansão do acrónimo NÃO provada. Fonte: R52-RING.md RG-1 (item 1688, 100%).
- [ ] R52-RG-2 — "MicSV" (ID 0x10000) é o código curto de studio_voice (índice 7), não um órfão — corrige a lista de candidatos da R51 RG-7. Fonte: R52-RING.md RG-1 (item 1688, 100%).
- [ ] R52-RG-3 — "3DVC" (ID 0x800) é 3dvcMagicMirror (par GUID→nome afa6900a-dd99-45ab-9616-2a0d856ee092 no .node, VA 0x126860/0x1266e0) e NÃO é um dos 6 órfãos (0x800 fora do mapa de 22 IDs). Fonte: R52-RING.md RG-1 (item 1688, 100%).
- [ ] R52-RG-4 — IDs órfãos 0x400000 (idx 6), 0x80000 (idx 16), 0x100000 (idx 22), 0x1000000 (idx 23), 0x200000 (idx 24) continuam DESCONHECIDOS — zero ocorrências em Core, .node, configs, asar, NvBroadcastMCP.exe, MaxineThinClientExt.dll, psl.dll, NvTelemetry64.dll; só fonte/PDB, config do servidor ou trace em runtime os resolvem. Fonte: R52-RING.md RG-1 (item 1688, DESCONHECIDO).
- [ ] R52-RG-5 — RG-1 (lateral, Q3): logger 0x124c40 mapeia ÍNDICE 0..20 → código (None/BGBlur/BGRep/BGRem/AF/VSR/VDN/AR/EC/FAV/VFX/ARX/RLG/TRN/OVL/VIG/EXT/LP/VKL/BP/FGX, >20→UNK) — enum diferente do espaço de índices do Core (provável tipo de nó do grafo); expansões de FAV/VFX/ARX/TRN/OVL/EXT/LP/BP/AR por provar. Fonte: R52-RING.md RG-1 lateral (item 1688).
- [ ] R52-RG-6 — Relighting (0x10) está fora da tabela de 15 porque a tabela de 15 é exactamente o conjunto do registo de 15 do .node (bitmasks); o relighting não tem registo de 15 (sem bitmask/effectId/kind) mas TEM entrada nome→GUID no .node ("relighting" → d0b5d3d1-bf12-4a0a-bedb-8ef9b248b5ec, inicializador 0x1c590–0x1d900); o virtualDeskLight (0x20, effectId 51, kind 7) é o relight da UI. Fonte: R52-RING.md RG-2 (item 1689, 100%).
- [ ] R52-RG-7 — Mapa +0x8 (índice→tipo de processador) é preenchido por 0x91840(rcx=registo), corrido uma vez na construção do singleton (chamado do reset 0x7fce0 em 0x86453), iterando effect_processor_type: nome desconhecido entra no mapa+0x28 com índice 0; tipo desconhecido entra no mapa+0x38 com 0; inserção no mapa+0x8 salta chaves já presentes. Fonte: R52-RING.md RG-3 (item 1690, 100%).
- [ ] R52-RG-8 — r13 na espera 0x20e0e7 = endereço de um slot de stack no frame de 0x212270 (espera OPBRDG; sites 0x2123ff slot [rsp+0x50] e 0x212736 slot [rsp+0x68]), contendo ([[produtor+0x3228]] + 8); [produtor+0x3228] é um bloco de 40 B {H,H,H,0x80000000,−1} alocado no publish 0x211200, onde H é o endereço do slot holder do produtor (criador r14+0x1858); [H+8] é um contador de 32 bits decrementado atomicamente à entrada da espera. Fonte: R52-RING.md RG-4 (item 1691, 100%).
- [ ] R52-RG-9 — Nomes de tipo C++ do slot holder (r14+0x1858) e do bloco de 40 B ficam DESCONHECIDOS — só fonte/PDB. Fonte: R52-RING.md RG-4 (item 1691, DESCONHECIDO — vai para a R53).
- [ ] R52-RG-10 — GUID 9279cdca-3ce4-4cd3-a35a-78685ddff715 fica DESCONHECIDO — forma string 1× no `.rdata` do Core (0x265cd8) e 1× no `.rdata` do vcam (0x5ade8); forma binária LE 0× em todo o lado; 0 ocorrências na web pública; só fonte/PDB o resolve. Fonte: R52-RING.md RG-5 (item 1692, DESCONHECIDO; emenda R53 — C593: o GUID ESTÁ nos dois binários).
- [ ] R52-RG-11 — Vtable IKsPropertySet do vcam (.rdata 0x59868) é Set(3) / Get(4) / QuerySupported(5) — slot 3 stub E_NOTIMPL (0xd0a0), slot 4 Get (0x92c0, AMPROPSETID_Pin + AMPROPERTY_PIN_CATEGORY=0 → PIN_CATEGORY_CAPTURE), slot 5 QuerySupported (0xe700, *pTypeSupport = KSPROPERTY_SUPPORT_GET); QI 0xe630 mapeia IID_IKsPropertySet (31efac30-515c-11d0-a9aa-00aa0061be93) ao subobjecto +0x170. Fonte: R52-RING.md RG-6 (item 1693, 100%).
- [ ] R52-RG-12 — Texto literal de ksproxy.h/ks.h com a ordem de declaração NÃO recuperado nesta ronda (Microsoft Learn lista alfabeticamente; Wine/mingw excluídos por A8; sem SDK na máquina). Fonte: R52-RING.md RG-6 (item 1693 — vai para a R53).
- [ ] R52-RG-13 — Item 1514 FECHADO a 100% — interior do andador MP4 0xdc8a0: 1024 cabeçalhos no máximo (contador partilhado topo+filhos); moov → varre filhos à procura de mvex; mvex + moof posterior → 2; moov presente (com/sem mvex, truncado ou esgotado) sem moof → 1; sem moov/ilegível/tamanho ≤ 0/cabeçalho inválido/limite excedido → 0; leitor 0xdcb60 (BE, largesize, size==0 até ao fim, validações, byte ok); chamador 0xc3bf0 guarda [r8+0x1e] = (resultado == 2) e trata 0 como erro. Fonte: R52-RING.md RG-7 (item 1694, 100%).

**Traduções CPU (Rodada 53) — condições de disparo de 0xe23b0, flag VSR nativa, message_type 2 + limiar, modelType, toolchain volátil, contador de frames + UUIDv4, prova da cópia + minimumGpuSeries, delegação à DLL de extensão, trampolim GetProcAddress + dispatcher 33 casos, órfãos + GUID + IKsPropertySet (R53-*.md):**


**KE — reconfiguração / retornos / crescimento de superfícies / flags (R53-KE.md):**

- [ ] R53-KE-1 — [ARQUITECTURA] NVDEC — ReconfigureDecoder (0xe23b0) dispara apenas quando o descodificador já existe: HandleVideoSequence (0xe0f60) cria o descodificador no primeiro cabeçalho de sequência (decoder+0x2c/+0x30/+0x34 == 0) e reconfigura em todos os seguintes; o ramo não compara o formato novo com o antigo — testa apenas o estado de primeira configuração. Fonte: R53-KE.md KE-1 (item 1695, 100%).
- [ ] R53-KE-2 — [ARQUITECTURA] NVDEC — ReconfigureDecoder rejeita com excepção NVDECException (código 801) a mudança de bit depth, a mudança de formato de croma e a largura/altura codificada acima do máximo (maxWidth/maxHeight); VP9 acima do máximo é ignorado silenciosamente (retorna 1) em vez de lançar. Fonte: R53-KE.md KE-1 (item 1695, 100%).
- [ ] R53-KE-3 — [ARQUITECTURA] NVDEC — "mesmo codec" NÃO é verificado no binário: nem 0xe0f60 nem 0xe23b0 comparam o codec novo com o guardado (decoder+0x44); é uma pré-condição do chamador e da documentação do cabeçalho 13.0 ("for same codec"). cuvidDestroyDecoder tem um único sítio de chamada em todo o Core, no destrutor — não existe destruir-antes-de-recriar neste caminho. Fonte: R53-KE.md KE-1 (item 1695, 100%).
- [ ] R53-KE-4 — [ARQUITECTURA] NVDEC — retorno de ReconfigureDecoder (0xe23b0): 1 = tratado localmente sem chamar o driver (nada a fazer / só área de display / VP9 acima do máximo ignorado); numDecodeSurfaces = reconfiguração no driver com sucesso; 0 = reconfiguração no driver falhou; excepção NVDECException (801) = mudança não suportada ou falha de contexto. Fonte: R53-KE.md KE-2 (item 1695, 100%).
- [ ] R53-KE-5 — [FORMATOS] NVDEC — retorno do callback de sequência (HandleVideoSequence 0xe0f60): 0 = falha; 1 = sucesso sem alterar ulMaxNumDecodeSurfaces do parser; >1 = sucesso e o driver substitui ulMaxNumDecodeSurfaces por esse valor (min_num_decode_surfaces, byte +0x0f de CUVIDEOFORMAT). Fonte: R53-KE.md KE-2 (item 1695, 100%).
- [ ] R53-KE-6 — [ARQUITECTURA] NVDEC — crescimento de superfícies a pedido: HandlePictureDecode (0xdfcc0) compara CurrPicIdx (CUVIDPICPARAMS+0x08) com numDecodeSurfaces e, se faltar superfície, chama ReconfigureDecoder (0xe23b0) com o formato guardado até 1000 vezes com Sleep(1) entre tentativas; corresponde ao §4.5 do Guia de Programação NVDEC 13.1 (bMemoryOptimize, alocar o mínimo e crescer a pedido). Fonte: R53-KE.md KE-3 (item 1696, 100%).
- [ ] R53-KE-7 — [ARQUITECTURA] NVDEC — registo do callback de sequência: o construtor cria o parser com pfnSequenceCallback = trampolim 0xe23a0 (despacho virtual, vtable slot 0 = HandleVideoSequence 0xe0f60); não existe chamada directa a 0xe0f60 em todo o Core. pfnDecodePicture = 0xe00c0 (HandlePictureDecode 0xdfcc0); pfnDisplayPicture = 0xe0f40 (ou NULL); pfnGetOperatingPoint = 0xdfc30; pfnGetSEIMsg = 0xe0f50 (ou NULL). Fonte: R53-KE.md KE-4 (item 1697, 100%).
- [ ] R53-KE-8 — [ARQUITECTURA] NVDEC — CUVIDPARSERPARAMS flags bit 1 = bMemoryOptimize, posto a 1 quando o construtor recebe um número explícito de superfícies (decoder+0x910 != 0, guardado em decoder+0x90f); bit 0 (bAnnexb) é sempre 0 nesta build. É o interruptor do crescimento de superfícies a pedido do §4.5 do Guia 13.1. Fonte: R53-KE.md KE-4 (item 1697, 100%/95%).
- [ ] R53-KE-9 — [ARQUITECTURA] NVDEC — flags 0x8f8/0x8f9 do objecto NvDecoder são vestigiais nesta build: nunca são postas a 1 em todo o Core (só limpas no construtor e em 0xe2592); o ramo VP9 acima do máximo reduz-se, na prática, à verificação do codec, e a verificação de 0x8f9 em 0xe246c é código morto. A flag 0x8fa ("forçar reconfiguração") é viva. Fonte: R53-KE.md KE-5 (item 1698, 100%).
- [ ] R53-KE-10 — [ARQUITECTURA] NVDEC — criação do descodificador usa ulNumDecodeSurfaces = min(numDecodeSurfaces pedido no construtor, min_num_decode_surfaces do formato) — o mínimo, não o máximo (0xe15d0–0xe15e0); é a implementação da recomendação do Guia 13.1 §4.4, combinada com o crescimento a pedido em HandlePictureDecode. Fonte: R53-KE.md KE-6 (item 1699, 100%).
- [ ] R53-KE-11 (síntese) — [FORMATOS] Os nomes dos campos de AV1 em formato+0x40/+0x44 ficam DESCONHECIDOS — só o header interno ou o PDB os nomeia. No Broadcast, os dois campos são lidos no caminho AV1 (em `0xe1607–0xe1638`: se codec==11 e formato+0x3c≠0, maxWidth/maxHeight := dwords em +0x40/+0x44) mas os nomes não estão em nenhum header público nem no binário. Regra para o nosso programa: os nossos campos AV1 correspondentes ficam documentados por offset até o nome ser resolvido; não inventar nomes. Fonte: R53-KE.md KE-6 (item 1700, DESCONHECIDO — vai para a R54).

**Q1 — Mode48+0x10, `lista+0x68`, `DeviceInfo+0x08` (R53-Q1.md):**

- [ ] R53-Q1-1 — Mode48+0x10 = flag "resolução nativa" (VSR). 100%. O byte é lido semanticamente num único sítio: `0x204cc0` em `0x204ed8` (`cmpb $0x0,0x10(%rbx)`). Byte==0 → aplica o modo pedido tal como está (`0x204fcc` copia os 4 DWORDs para a struct de selecção). Byte!=0 → substitui w/h pelo primeiro modo enumerado do dispositivo (`0x204fa2–0x204fc9`), mantendo fpsN/fpsD; se a lista de modos estiver vazia, loga e não substitui. Strings `.rdata`: `0x263ca0` ("VSR resolution selected but resolution list is empty; cannot substitute native mode", linha 0x138) e `0x263d00` ("Setting native resolution as VSR resolution is not supported by the camera device.", linha 0x13b). Produtor do valor 1: `0x71580` (`cmpl $0x0,0x38(%rsi); setne`, `0x719ea–0x719ee`), via thunk `0x45650` a partir de `0x5b170` (2 sítios: `0x5b926`, `0x5ba1e`); cadeia `0x5b170 → 0x45650 → 0x71580 → 0x1e1220 → 0x1eeee0 → 0x204cc0`. Enumeradores escrevem sempre 0. Restantes ocorrências são cópias verbatim (`0x1e3370`, `0x1e3b80`, `0x1e1278`, `0x1f14ce`). FECHA o item 1642 (90%) e REVOGA a hipótese "campo morto/reservado". Residual (R54): origem última do campo `+0x38` da struct pedida em `0x5b170`. Fonte: R53-Q1.md Q1-1 (item 1642, 100%).
- [ ] R53-Q1-2 — Vector `lista+0x68`: negativo confirmado, tipo por fechar. 90%. Varredura dos deslocamentos `0x68/0x70/0x78` e `0x90/0x98/0xa0` no conjunto S (104 funções): as únicas ocorrências sobre a lista são o dtor `0x23b40` (destrói o vector do Mode48 pedido, sem ler elementos) e as cópias via `0x1e3b80`/`0x6ff84` (`memcpy`, verbatim). O helper de push `0x0e7ee0` tem 18 chamadores, nenhum com base `lista+0x68` (re-verificado). O vector está sempre vazio (enumeradores e `0x71580` zeram-no). Elemento de 8 B, trivialmente copiável, nunca construído — o TIPO do elemento continua DESCONHECIDO (o análogo mais próximo é o vector de formatos do Mode48, {código, 0}). Limite: intersecção por triplo de vector fora de S não feita; só o PDB fecha. ESTREITA o item 1644 (85% → 90%): a metade "nunca preenchido/lido" está confirmada; a metade "tipo do elemento" fica por fechar. Fonte: R53-Q1.md Q1-2 (item 1644, 90% — vai para a R54).
- [ ] R53-Q1-3 — `DeviceInfo+0x08` ("mapped") = valor booleano da blocklist; lido só dentro dos enumeradores. 100%. `+0x08` é o valor bool do mapa de blocklist para o nome amigável em minúsculas; `+0x01` é (nome encontrado na blocklist) — MF `0x1eb750` (`0x1ebf72/0x1ebf84/0x1ebf8b`, travessia da árvore `0x1ebcc2–0x1ebe12`, chave = nome em minúsculas via `towlower`, valor em nó+0x40) e DShow `0x1e9b40` (`0x1ea1c8/0x1ea1d5/0x1ea1d9`). A procura "already in queue" (FNV-1a do symbolic link, `0x1ebe48–0x1ebe97`, 5.º arg do Attach em `0x1eca1b`) é separada. Leituras de `+0x08`: só log/contador/salto dentro dos enumeradores (MF `0x1ebf91`, `0x1ec52a`; DShow `0x1eab53`, `0x1eac7a`); fora deles, só cópia verbatim em `0x1e32b0` (`0x1e32d9`) e `0x1e2850` (`0x1e2879`). O destruidor `0x4d920` nunca o lê. CORRECÇÃO à R52: o rótulo de `+0x01` como "symbolic link achado na árvore" vale para o CreateDevice (`0x2087e4`), não para os enumeradores — o campo tem dois escritores. FECHA o residual do item 1647 (95% → 100%). Fonte: R53-Q1.md Q1-3 (item 1647, 100%).
- [ ] R53-Q1-4 (síntese) — [ARQUITECTURA] `DeviceInfo+0x04` é a etiqueta do enumerador de origem do dispositivo. No Broadcast, cada enumerador escreve um DWORD distinto em `DeviceInfo+0x04` (MF escreve 1, DShow escreve 2 quando o dispositivo é fresco), permitindo distinguir a origem do dispositivo; a varredura de dedup do DShow compara `== 1` ("já foi enumerado pelo MF?"). Regra para o nosso programa: o nosso descritor de dispositivo guarda a etiqueta do enumerador de origem. Fonte: R53-Q1.md Q1-L1 (item 1701, 90% — vai para a R54).
- [ ] R53-Q1-5 (síntese) — [ARQUITECTURA] O byte `lista+0x28` fica DESCONHECIDO — só o PDB ou um escritor com valor não-zero o resolve. No Broadcast, o byte é copiado por três funções de cópia de lista, nunca escrito a 1 nem testado com semântica provada. Regra para o nosso programa: um byte copiado sem semântica provada fica documentado por offset; não inventar o papel. Fonte: R53-Q1.md Q1-L2 (item 1702, DESCONHECIDO — vai para a R54).
- [ ] R53-Q1-6 (síntese) — [ARQUITECTURA] Os contadores das listas são campos dedicados (`+0x00` e `+0x04`, não confundir com DeviceInfo+0x04), não derivados do tamanho do vector; a struct de selecção de modo tem 0x58 B e a struct de selecção vive em `*(manager+0x50)`. No Broadcast, cada lista mantém o seu contador actualizado em cada inserção/remoção, e a selecção do utilizador viaja numa struct com dispositivo, modo e flags. Regra para o nosso programa: as nossas listas mantêm contadores dedicados e a selecção viaja numa struct explícita. Fonte: R53-Q1.md Q1-L3/L4 (item 1703, 100%).
- [ ] R53-Q1-7 (síntese) — [ARQUITECTURA] Thunks sem `.pdata` (região 0x218000–0x226000) são forwarding puro (2–3 instruções: `mov`/`lea` + `jmp` para o helper; nenhum teste de campo); `0x1f11b0` é insert/emplace de `vector<Mode48>` (chamado pelos dois enumeradores de modos; cópia inline do Mode48 + crescimento do vector); `0x1f1560` é helper de limpeza COM (byte em +0x10 = "já libertado", limpo após `Release` via slot +0x20) — não é Mode48; `0x1f17fb` (factory `0x1f16e0`) não é `lista+0x68` (o objecto construído, 0x1a0 B, vtable `0x262020` em +0x08, tem +0x90 como campo byte próprio). No Broadcast, a inserção na lista usa o `push_back` do vector com realocação quando cheio. Regra para o nosso programa: a nossa inserção de dispositivos usa `push_back` com realocação; thunks de forwarding não carregam lógica. Fonte: R53-Q1.md Q1-L5..L8 (item 1704, 100%).

**Q2 — `message_type`, tensão `+0x20`, fórmula do limiar (R53-Q2.md):**

- [ ] R53-Q2-1a — O remetente genérico de alta carga do Core, `0x18017ef80`, mapeia o selector (r9d) para `message_type` (msg+0x18) assim: selector==2 → 3 (`0x18017f031–0x18017f036`); selector==1 → 2; qualquer outro valor → 1 (`0x18017f040–0x18017f04a`: `cmp $0x1,%esi; sete %al; inc %eax`). Prova: `rodada52/evidence/q2_core_17ef80.txt`, linhas 41–49. Consequência: `message_type` é um campo derivado do selector, não um valor independente. Fonte: R53-Q2.md Q2-1 (item 1648, 100%).
- [ ] R53-Q2-1b — Censo completo: existem exactamente 5 call sites de `0x18017ef80` em todo o Core (grep em `q2_core_dis.txt`: `0x180176994`, `0x180176ba2`, `0x18017bdba`, `0x18017bfd5`, `0x18017c192`), e em todos o selector vale 1 — logo `message_type` é sempre 2 nos tipos GPU 17, 18 e 22. Immediate (`0x180176780`) passa `esi+1` com `esi`=0; sustained (`0x18017bb80`) passa `esi`=1. Prioridade: 0 no immediate, 1 no sustained. Os produtores vídeo (`0x1801286a0`, `movl $0x2,0x50(%rsp)` em `0x180128b27`) e áudio (`0x180107f30`, `movl $0x2,0x60(%rsp)` em `0x1801082e2`/`0x1801084bd`/`0x18010875d`) escrevem 2 literalmente. Nenhum produtor de 1 ou 3 existe neste binário. Fonte: R53-Q2.md Q2-1 (item 1648, 100%).
- [ ] R53-Q2-1c — Nenhum consumidor observável distingue `message_type` 1 de 3: o pré-despacho do Core `0x1800408d0` nunca lê `payload+0x18`; o construtor JS do `.node` publica `message_type` mas despacha pelo tipo do evento; `main.js` tem 0 ocorrências de `message_type`/`utilization`; a flag `'enable_gpu_utilization_indicator'` só existe como string na tabela do preload ofuscado, sem sítio de leitura identificável no bundle descodificado. O significado semântico de 1 vs 3 é DESCONHECIDO; resolveria um trace de runtime (bloqueado por A16) ou outro consumidor que leia o campo. Fonte: R53-Q2.md Q2-1 (item 1648, 90%).
- [ ] R53-Q2-2a — RESOLVIDO — o campo `+0x20` de `HighLoadMsg` é `double*` no fio do Core (NULL no áudio/vídeo, `&percent` no GPU) e double directo no objecto JS, e não há contradição: o callback do `.node` (`0x18005db50`) converte-o no caminho dos tipos {17,18,25} — gate em `0x18005e11c`, desreferencia em `0x18005e1a7` (`r14 = payload+0x20; test; je 0.0; movsd (%r14),%xmm0`) e guarda o valor em `copy+0x20` (`0x18005e1b1`); o construtor (`0x18005ca90`) lê-no como double directo no fall-through {17,18,25} (`movsd 0x20(%rdi),%xmm2` em `0x18005d611` → propriedade `'gpu_utilization'`, string em `0x180127c70`). `gpu_utilization` no JS é o percentual real. Fonte: R53-Q2.md Q2-2 (item 1648, 100%).
- [ ] R53-Q2-2b — No caminho dos tipos {15,23,24} o callback do `.node` (gate em `0x18005e0a3`) faz `malloc(0x30)` (`0x1800cea28` = malloc puro, sem zeroing — chama `0x1800d8550`) e copia só `+0x10/+0x14/+0x18/+0x1c` + string, deixando `copy+0x20` e `copy+0x28` por inicializar (lixo de heap, na prática 0). É invisível: o ramo {15,23,24} do construtor (`0x18005d3ea–0x18005d401`) publica `status`/`message`/`message_size`/`message_type`/`message_duration`/`event_data` e nunca lê `+0x20`/`+0x28` — logo os tipos 15/23/24 não têm `gpu_utilization` nem `message_priority` no JS. O objecto base de todos os eventos é `{type, event_data: {}}` (criado em `0x18005cb2d`/`0x18005cb67`). Fonte: R53-Q2.md Q2-2 (item 1648, 100%).
- [ ] R53-Q2-2c — Os tipos 16, 22 e 26 chegam ao JS sem leitura de payload: o callback envia `data+0x08 = NULL` para eles e o dispatch do construtor (`0x18005d4f8`, `0x18005d506–0x18005d509`) desvia-os directamente ao epílogo comum `0x18005cf4e` (`napi_get_named_property` de `'event'`, slot `0x18014cac8`, + invocação do callback JS + `free` das cópias). Não há desreferência de NULL. Slots NAPI verificados no delay-import do `.node` (INT `0x1801467b0`, 56 entradas): `0x18014c9f8`=`napi_call_threadsafe_function`, `0x18014ca00`=`napi_call_function`, `0x18014ca18`=`napi_delete_reference`, `0x18014ca20`=`napi_create_threadsafe_function`, `0x18014cac8`=`napi_get_named_property`. Fonte: R53-Q2.md Q2-2 (item 1648, 100%).
- [ ] R53-Q2-3a — Fórmula do limiar de latência de vídeo, função `0x1801286a0` ("Process Next frame"): `budget_ms = 1000.0 / fps`, `threshold_ms = budget_ms × 1.1`, dispara se `avg_ms > threshold_ms`. `fps = obj+0x198 / obj+0x19c` (`0x180122200`, 0 se qualquer um for 0). `avg` = soma/contagem do `std::vector<double>` em `obj+0x218` (soma em `obj+0x238`), onde cada amostra é a média (divisão inteira) do contador de performance `"Video-Frame-Local"` (`0x1801799c0`). A amostra é a duração do frame em ms inteiros (início/fim via `0x180176760`→`0x18017ac70`, ticks de 100 ns → µs → ms). Constantes no `.rdata`: `1000.0` em `0x180232058`, `1.1` em `0x180245be0`. Log (id 0x5d9): `Sending high effect latency notification (VIDEO, event 25) | average frame latency = <avg> ms exceeds threshold <threshold> ms (frame budget <1000/fps> ms + <10>%) | fps = <fps> | window = <count> frames, frame = <frame#>`. Ex.: a 30 fps o limiar é 36.67 ms; a 60 fps, 18.33 ms. Fonte: R53-Q2.md Q2-3 (item 1648, 100%).
- [ ] R53-Q2-3b — Não há histerese/latch no lado vídeo (ao contrário do lado GPU, 0.9/0.97 com Immediate/Sustained): o limiar é único e a única memória entre disparos é o timestamp do último envio em `obj+0x248` — cooldown de **120 s**: `(agora_ns − obj+0x248) / 60.000.000.000 >= 2` (`0xdf8475800`, `0x180128a7d–0x180128a9d`); `obj+0x248` é actualizado logo após o envio (`0x180128b5e`). É debounce temporal, não histerese de limiar. Gates por ordem: QueueManager NULL → log 0x587, ret 0x22; `0x1801322e0` != 0 → log 0x5e6, ret o código dele; NodeManager NULL → log 0x5a3 (+0x5a7), ret 0x10; `0x180144520` != 0 → log 0x5a7 `'Error running node graph'`, ret 0x10; frame# > 0; soma != 0; contagem > 0; fps > 0. A mensagem tipo 25 leva nome `"video-effects-quality-drop-lowend-GPU"`, size 37, status 0, message_type 2, duration 10000, percent NULL, priority 1, enviada por `*(rsi+0x240)(25, NULL, &msg, 0x30)` (`0x180128b5c`). Fonte: R53-Q2.md Q2-3 (item 1648, 100%).
- [ ] R53-Q2-3c — CORRECÇÃO à R52 — o `edx=300` de `0x1801322e0` NÃO é uma janela de 300 frames: é um timeout de **300 ms** do pop da fila. `0x1801322e0` (707 linhas) é o pop com pacing: espera na condition variable até `agora+300 ms`, intervalo de pacing `(1000/N) × 0.95 × 1e6 ns` (N = `obj+0x1bc` ou 30; `0.05` em `0x180247000`, `1e6` em `0x180232068`), espera clampada a **50 ms** (log `'Queue pop pacing wait clamped'`, `0x180246e90`). Retornos: 0 ok, 5 wait/timeout, 20 fetch falhou, 3 argumento inválido. Único chamador: `0x180128776`. Fonte: R53-Q2.md Q2-3 (item 1648, 100%).
- [ ] R53-Q2-3d — DESCONHECIDO — as capacidades dos dois anéis (o "W" em número de frames): a capacidade do `std::vector<double>` em `obj+0x230` (layout provado pelo código de actualização em `0x18012897f–0x1801289e2`; o valor, por achar onde o vector é dimensionado no init do efeito) e a capacidade do anel do contador de performance (`+0x30`, criado em `0x18017ac70`/`0x180177dd0`/`0x180178ee0`). O `window` do log é o fill corrente, não a capacidade. Vai para a R54. Fonte: R53-Q2.md Q2-3 (item 1705, 70% — vai para a R54).

**Q3 — Auto Frame vivo; `modelType`; Transfer; expansões (R53-Q3.md):**

- [ ] R53-Q3-1 — Caminho vivo do Auto Frame (efeito 4 AF → preset 1 → stage `["NvMaxine_FACE_TRACK"]`) e morte do preset 5 (AR/ARF): o dispatch do reconcile `0x126460` rejeita o preset 5 (bitmask `0x810d2` sem o bit 5; `"Effect not yet implemented"`, `0x180244f78`, return 2; os 3 chamadores tratam return != 0 como erro grave: `0x122b58`, `0x129303`, `0x12f98f`); o pós-processo `0x121df0` tem só 3 entradas (VideoSuperRes 21, GreenScreen 0, Vignette 17), nenhuma AR; o conversor caso 4 escreve preset 1 (`0x18012418a`); o builder cria FACE_TRACK para o preset 1 (string `0x180247780`); o `.node` regista `AutoFocus` (effectId 29, kind 2) mas o `SetObject` do Core rejeita o 29 (return −40); `autoFrame` só existe no parser de ficheiros de media do `.node` (`0x5f3a0`); o `.node` não constrói o vector de entradas 0x2c0. Residuais R54: ligação `.node AutoFocus` → efeito 4 por provar; consumidor da saída FACE_TRACK (crop) por encontrar. Fonte: R53-Q3.md Q3-1 (100% negativo + caminho vivo; nome AF = AutoFocus/Auto Frame a 90% pela R51).
- [ ] R53-Q3-2 — O "1" da cauda RESOLVIDO: proc+0xe8 = `modelType` do frame generation (0 = small/performance, 1 = medium/balanced = default, 2 = large/quality). Leitores provados: `0x125690` (`0x125710` e `0x125909`, com proc+0xe4) e `0x125970` (`0x125ac3`, com proc+0xe4); o setter `0x152f70` guarda-o em feature+0x110 com clamp (>2 → 1) ao lado do multiplier em +0x10c (clamp [2,4]); defaults 1 no ctor do proc (`0x1213c1`), no ctor da feature (`0x1257df`) e na cauda da entrada default (+0x2b4=1); JS `renderer_main.js` tabela `_0x15f2b6` (modelType 0/1/2, labels frame-gen-model-small/medium/large) e `fromInternal` {multiplier, model}; `.node` string `modelType` (fileoff `0x1257c0`); `SetObject` caso 66 exige struct de 12 B (validador `0x4ae0`, size == 0xc). O candidato da R52 ("1 frame interpolado") está refutado. Residuais R54: 3.º dword da struct de 12 B; consumidor de feature+0x110 (slots `0x1527c0`/`0x150f90`/`0x11030`/`0x129ce0`/`0xff20` por varrer); significado de feature+0x1b0=1; identidade do struct copiado por `0x563c0`/`0x577a0`/`0x5d470`/`0x874a0`/`0x876c0`. Fonte: R53-Q3.md Q3-2 (100%).
- [ ] R53-Q3-3 — Leitores extra do `fgxMultiplier` e defaults do ctor do proc (correcção/ampliação do item 1665): proc+0xe4 é lido também em `0x125690` (`0x125716`, `0x12590f`) e `0x125970` (`0x125aca`), para além do `0x18012803b` da R52 (o grep `0xe4(%r15)` da R52 era específico do registo); o ctor do proc `0x1212c0` escreve os defaults +0xe4=2 e +0xe8=1 (`0x1213b7`, `0x1213c1`); o caso 20 do conversor activa ainda proc+0xe2=1 e proc+0xe1=enabled (`0x124701–0x12471e`). Fonte: R53-Q3.md Q3-2 (100%).
- [ ] R53-Q3-4 — Vtable e Setup do `NvMaxineTransfer` (item 1338, mecanismo): vtable `0x1802477a0` (COL `0x18026b518` → TD `".?AVNvMaxineTransfer@@"`, `0x1802b1988`), 4 slots: dtor `0x13ba50`, stub, Setup `0x161f80`, stub; o Setup guarda `rdx` em this+0x18 e chama o slot +0x10 do objecto embutido em this+0x178 com `(rdx, &string-vazia)`; o 3.º argumento (string) é destruído sem leitura; o Setup não tem chamadores directos no Core (só via vtable). O objecto embutido em +0x178 é um `NvMaxineResize` ("NvMaxine_NPP_RESIZE", `0x180247500`, vtable `0x180247488`, COL → TD `".?AVNvMaxineResize@@"`), cujo método #2 é `0x15a670`; o Transfer (0x2f0 B) é criado pela fábrica `0x13bbc0` (ramo "Transfer", `0x13bd8a`). O método `0x15a670` faz parse (`0x19d390`/`0x19d4d0`) e guarda campos em Resize+0x140..+0x164 (e `rdx` em +0x18/+0x140). Fonte: R53-Q3.md Q3-3 (100% mecanismo).
- [ ] R53-Q3-5 — Origem dos valores fg/bg do Transfer (item 1338, valores): PFG (preset 12, stage index 1) e PBG (preset 13, stage index 2) distinguem-se só pelo índice no builder (`0x143a19`/`0x143abc`, mesmo nome "Transfer", `0x180247818`); a fábrica `0x140670` é genérica e `0x142050` é o seu helper de erro "Invalid output layer used for node graph allocation" (não específico do Transfer); o PBG nasce do efeito 2 (BGRep) via conversor (`0x1240d9`) e o `.node` envia os parâmetros do background numa struct de 64 B (`SetObject` caso 28, validador `0x4c00`, size == 0x40; JS: `bgEffect`, `bgFilePath`); o PFG nasce só da entrada default (corpo = template, sem parâmetros); o `.node` não tem efeito "Transfer" no registo. Os valores fg/bg em si (conteúdo do `rdx` do Setup) continuam DESCONHECIDOS — o último salto (chamador do Setup + parsers `0x19d390`/`0x19d4d0`) fica para a R54. Fonte: R53-Q3.md Q3-3 (60%: mecanismo 100%, valores 0%).
- [ ] R53-Q3-6 — Cauda {21, 0.5f, 0, 0, 2, 1} é template constante do conversor (precisão ao item 1665): o conversor escreve o mesmo bloco de 6 dwords nos casos None→22 (`0x123e08`) e BGRep→13 (`0x1240a9`), com `r13d`=0 (`xor %r13d,%r13d`, `0x123d86`); o bloco em `rbp+0x250` é copiado para entrada+0x2a0 (cópia de 0x2b8 B para `rbp+0x318`); os dois últimos dwords são os defaults multiplier=2 / model=1 (ver R53-Q3-2); os dois primeiros (21 e 0.5f) continuam DESCONHECIDOS. Fonte: R53-Q3.md Q3-3 (100% template; 0% para 21/0.5f).
- [ ] R53-Q3-7 — Expansões literais das 9: NEGATIVO EXAUSTIVO (0% como literal). Zero ocorrências de cada código como palavra inteira em `MaxineThinClientExt.dll`, `.node`, `renderer_main.js`, `pq1_global_config.bin.dec` (novo nesta ronda) e, pela R52, no Core (só nas tabelas `0x1475c0`/`0x128460`), `main.js`, `global_config` e `super_config_helper.json`; a documentação pública do Maxine VFX SDK (System/Programming/User Guides) lista os filtros reais (AI Green Screen, Background Blur, Upscale, Webcam Denoising, Video Relighting, Video Super Resolution, Video Frame Generation, TrueHDR, Artifact Reduction) sem usar estes códigos nem mapear código→efeito. Precisões novas: TRN ≠ Transfer (o stage "Transfer", `0x180247818`, é dos presets 12/13); PFG/PBG = `P` + `FG`/`BG` com FG/BG confirmados por função (stages 1/2 do Transfer) e `P` a 0% (candidato "Post" não provado). O que resolveria: PDB/símbolos do Core ou registo interno de efeitos da NVIDIA. Fonte: R53-Q3.md Q3-4 (0%).
- [ ] R53-Q3-8 (síntese) — [ARQUITECTURA] O 3.º dword da struct de 12 B do SetObject (caso 66) e o consumidor de feature+0x110 ficam DESCONHECIDOS. No Broadcast, a struct de 12 B tem um terceiro dword sem leitor provado (os dois primeiros são tipo e valor) e o campo feature+0x110 (onde o setter `0x152f70` guarda o `modelType` com clamp >2 → 1) não tem consumidor identificado (slots `0x1527c0`/`0x150f90`/`0x11030`/`0x129ce0`/`0xff20` por varrer). Regra para o nosso programa: os campos sem leitor provado ficam documentados por offset; não inventar o papel. Fonte: R53-Q3.md Q3-2 (item 1706, DESCONHECIDO — vai para a R54).
- [ ] R53-Q3-9 (síntese) — [ARQUITECTURA] O chamador do Setup do Transfer, os parsers `0x19d390`/`0x19d4d0` e os campos 21/0.5f da cauda ficam DESCONHECIDOS. No Broadcast, o Setup do Transfer (`0x161f80`) é chamado mas o chamador não está provado; os dois parsers existem mas o seu papel no caminho do Transfer não está fechado; a identidade do struct copiado por `0x563c0`/`0x577a0`/`0x5d470`/`0x874a0`/`0x876c0` também fica por provar. Regra para o nosso programa: o chamador do setup e os parsers ficam documentados por endereço até serem resolvidos. Fonte: R53-Q3.md Q3-3/Q3-5 (item 1707, DESCONHECIDO — vai para a R54).

**Q4 — cabeçalho volátil; 56 `lock`; +0x00 (R53-Q4.md):**

- [ ] R53-Q4-1 — Cabeçalho volátil — campo 2 é a versão da toolchain MSVC que gerou os metadados (90%; nome exacto do campo DESCONHECIDO): nos 8 PEs do instalador, linker 14.29 → `0x80028002` (Core, `.node`, NvVirtualCameraFilter_x64.dll) e linker 14.44 → `0x80038003` (psl.dll, libcurl.dll, setup.exe x86) — correlação 6/6; o campo decompõe-se em duas metades USHORT idênticas (`0x8002`/`0x8002` vs `0x8003`/`0x8003`, i.e. `0x8000 | N`, N=2→3) — dois USHORTs de versão (um por tabela) ou um ULONG versão com flag 0x8000, por decidir. O OTA utility (linker 14.29) NÃO tem metadados (ponteiro = 0) e o nvrtxaudcap64v.dll (linker 14.28, pré-VS2019 16.10) também não — a presença é por-binário/link, não só versão do linker. O struct `IMAGE_VOLATILE_METADATA` NÃO está na especificação PE pública (MS Learn "PE Format" não menciona `VolatileMetadataPointer`; `windows-sys`/docs.rs não o define; LLVM COFF.h não contém "Volatile") e `winnt.h` não existe neste disco — o nome exacto do campo só o `winnt.h` do SDK que compilou as DLLs (ou o PDB) daria. No nosso programa (CPU): nada a aplicar directamente — os metadados voláteis são artefacto do MSVC para ARM64; serve o mapa e a leitura da toolchain de build (VS2019 16.11, MSVC 19.29.30154). Fonte: R53-Q4 (Q4-1), `q53_volscan.py`, Core 0x26f244; MS Learn `/volatileMetadata`; HN 45381571.
- [ ] R53-Q4-2 — 56 `lock` fora da tabela volátil — causa-raiz por-unidade-de-compilação suportada por 4 impressões independentes (85%; prova definitiva só com `.obj`/flags/PDB): (1) partição perfeita, 0 excepções — 682 `lock` dentro dos intervalos, todos na tabela de acessos (1642 entradas: lock 682, movzbl 339, mov 349, movb 31, xchg 236, movl 4, movq 1); 56 fora, 0 na tabela; gap4 esperaria ~238 entradas à densidade dos intervalos, observado 0; (2) npad — `movzbl` seguido de NOP de 1 byte: 304/339 (89,7%) na tabela, 10/2648 (0,4%) fora da tabela mas dentro dos intervalos, 0/273 (0%) nos gaps (padrão `movzbl 0xfxxx(%reg),%eax; nop; test %al,%al`); (3) alinhamento de início de função mod 16 == 0: dentro 3569/4500 (79%), fora 313/862 (36%), resíduos fora em múltiplos de 4 (86%); (4) densidade de NOP: dentro 2,86%, fora 0,57% (5× menor); NOPs multi-byte dentro 0,25%, fora 0,082%. Gaps identificados: gap3 = carregador preguiçoso `0x19a220` (Sleep(100) retry ×10, 10 slots, `lock incl/decl` em `0x2d5454`); gap4 = STL `shared_ptr` (`0x1bb8e8` `_Decref` inlined, `0x1b0a20` init preguiçoso, control blocks estáticos `0x2ad760`/`0x2ad820`); gap7 = excepções + `0x2245b8`, que chama o gap4. Por distinguir: (a) CU sem `/volatileMetadata` vs (b) `Interlocked*` sobre `LONG` não-`volatile` — o binário não distingue; gap3 (código próprio NVIDIA) aponta para (a). Fonte: R53-Q4 (Q4-2), `q53_locks2.py` / `q53_npad.py`, `core_dis.txt` (577.520 insns); MS Learn `/volatileMetadata`; HN 45381571.
- [ ] R53-Q4-3 — Formato externo — campo +0x00: 1 = formato configurado pelo caminho explícito (semântica 90%; nome exacto DESCONHECIDO, 0%): no Broadcast o primeiro dword do formato externo só é escrito num sítio — `0x12b5b0` (BackgroundSourceSwap) força-o a 1 ao construir o formato a partir de w/h/fps explícitos (fps default 30/1) — e é testado em 14 sítios (correcção à R52, que contou 9: faltavam 5 de forma registada — 0x123edc/0x123f9a/0x12423a, 0x144556 com r13d=0, 0x144720). O estreitamento da R53: a cópia `0x121d30` transfere +0x00 às cegas para sessão+0x108 e o apply `0x122460` ("resolution retarget") testa o flag do formato ENTRANTE — com 0 executa o passo extra de configuração (`0x137c10` com o struct derivado em +0x188) e com 1 salta-o; nos restantes sítios, 0 = primeira configuração (init do singleton TLS `0x125b70` via 0x136910/0x137460, attach 0x125b70→0x134290, merges em +0x130, reset de +0x1a8) e 1 = caminho estável (lock do mutex +0x280 do singleton + `0x144520`). "Válido" está REFUTADO (os ramos 0 configuram, não rejeitam) e "já aplicado" ENFRAQUECIDO (o flag é posto antes da aplicação e testado durante ela). O logger `0x1472c0` nunca lê +0x00 (só +0x04/+0x08/+0x0c/+0x10) e o detector `0x7d800` ignora-o. Cadeia do produtor: `0x36d50` (sem chamadores directos) → `0x33830` → `0x72470` (despacha +0xa78+0x58 para `0x1e0c70`) → `0x20e70` (cópia verbatim, nunca escreve +0x00). No nosso programa (CPU): o campo chama-se provisoriamente "formatSet" (0 = sem formato configurado, 1 = formato configurado pelo caminho explícito) — rever o provisório "formatApplied" da R51; com 1, o aplicador salta a configuração extra e vai ao caminho estável; com 0, configura primeiro. O nome exacto continua DESCONHECIDO (nenhuma string/enum/RTTI no binário o nomeia — só o PDB o daria). Fonte: R53-Q4 (Q4-3), Core 0x12b5b0, 0x121d30, 0x122460, 0x1286a0, 0x1472c0, 0x125b70, 0x72470, 0x144520.
- [ ] R53-Q4-4 (síntese) — [ARQUITECTURA] A decomposição do campo 2 do cabeçalho volátil fica com um residual de 7% (`movzbl`) e o Rich prodid por descodificar. No Broadcast, o campo 2 decompõe-se em versão da toolchain (linker 14.29 → `0x80028002`, 14.44 → `0x80038003`); ficam 35 `movzbl` na tabela sem NOP a seguir (25 `test`, 5 `mov`, 2 `lea`, 2 `jmp`, 1 `xor` — residual 7% por caracterizar) e o Rich prodid (identificador de produto no header Rich do PE) por descodificar. Regra para o nosso programa: o residual fica documentado por instrução até ser resolvido. Fonte: R53-Q4.md Q4-1 (item 1708, 93% — vai para a R54).

**OLHOS — fio contínuo (R53-OLHOS.md):**

- [ ] R53-OL-CL-1 — O bilhete do handshake é 0; o contador de frames consumidos vive em [mapeado+8] e é a vcam que o faz andar. Texto completo: "No handshake do ficheiro partilhado, o produtor escreve 0 em [mapeado+8] (o 'bilhete' do terceiro SHM, o de controlo): o valor é o contador de frames consumidos, inicializado a 0 no arranque. O consumidor incrementa-o atomicamente (um `lock incl` / incremento atómico) uma vez por frame processado, só quando o mapeamento está presente. O nosso programa usa o mesmo desenho: [mapeado+8] = contador de frames consumidos, a zeros no arranque, incrementado pelo consumidor por frame — e usa-o como heartbeat/vivacidade (se parar de avançar, o consumidor está preso), nunca como dado. O tamanho do bloco de controlo é 12 bytes (3 dwords: [0] estado, [4] reservado, [8] contador). Custo: zero no caminho quente (um incremento atómico por frame)." Fonte: R53-OLHOS.md OL-1 (item 1672, 100%).
- [ ] R53-OL-CL-2 — Nomes dos mapeamentos: três UUIDv4 aleatórios por arranque + um GUID fixo; no header só vão ofuscados. Texto completo: "Os nomes dos ficheiros partilhados NÃO são fixos nem guardados codificados no programa: a cada arranque, o produtor gera três UUIDv4 aleatórios (16 bytes aleatórios + bits de versão 4 e variante RFC 4122, formato 8-4-4-4-12, 36 chars) para os três mapeamentos, e usa um GUID fixo para o segundo mapeamento (o ponto de encontro estável). Os nomes vão para o header partilhado OFUSCADOS com um codec reversível simples (posições pares: somar o byte da chave mod 256; posições ímpares: XOR com o byte da chave; chave literal); o consumidor descodifica-os com a operação inversa antes de abrir os ficheiros. Os mapeamentos em si abrem-se sempre com os nomes EM CLARO. Nunca enviar nomes fixos em claro no binário nem no header. Custo: uma vez por arranque (três UUIDs + três ofuscações de 36 bytes)." Fonte: R53-OLHOS.md OL-1 (item 1672, 100%).
- [ ] R53-OL-CL-3 — Defaults pinados: sensibilidade 3 (gama 2–6, clamp), landmarks 68 (nunca 126). Texto completo: "Defaults do efeito de olhar, pinados no binário do original: `EyeSizeSensitivity` = 3, gama aceite 2–6 com clamp (−1 = 'não definido' → 3; <2 → 2; >6 → 6); `Landmarks_Size` = 68, fixo (o SDK também permite 126, mas este build nunca o usa — não existe nenhum caminho com 126). O nosso programa usa os mesmos valores: sensibilidade por defeito 3, controlo 2–6 com o mesmo clamp (incluindo o −1→3 para 'não definido'), landmarks 68. O valor vivo da sensibilidade vem da tabela de config (UI/ficheiro `.node`) e é aplicado por um setter que aperta o valor — nunca por escrita directa no campo. Custo: zero por frame." Fonte: R53-OLHOS.md OL-2 (item 1675, 100%).
- [ ] R53-OL-CL-4 — Regra do recorte: patch FIXO 256×64 normalizado à escala do rosto; a sensibilidade alarga a MARGEM DE BLEND, não o patch. Texto completo: "O recorte dos olhos tem DUAS partes separadas, como no original: (1) o PATCH — uma janela FIXA de proporção 4:1 (256×64 no original), cortada do rosto normalizado pela pose (landmarks 2D + pose 6DOF da cabeça) e dimensionada à escala do rosto medida nos landmarks, nunca em píxeis absolutos; a sensibilidade NÃO muda o tamanho do patch. (2) a MARGEM DE BLEND — a área à volta dos olhos sobre a qual o patch corrigido é misturado de volta no frame; é ESTA que cresce com a sensibilidade (documentação NIM: 'modifies the blending parameters to use a larger region around the eyes for blending'). Regra CPU concreta: margem(s) = largura_de_um_olho × (0,25 + 0,25 × (s − 2)), para s de 2 a 6 — ou seja 0,25 larguras de olho em s=2 … 1,25 em s=6, 0,50 por defeito em s=3 — com feather (pena) nessa margem ao compor o patch de volta. ATENÇÃO: a progressão linear é ESCOLHA NOSSA (o mapeamento exacto da NVIDIA vive dentro do modelo fechado e não é publicado); a estrutura (patch fixo + blend que cresce + default 3 + gama 2–6) é o que o binário e os documentos provam. Afinar o passo por olho em vídeo real quando a fase de protótipo abrir. Custo: zero por frame (um inteiro de config + um raio de feather)." Fonte: R53-OLHOS.md OL-3 (85%).
- [ ] R53-OL-CL-5 — Vector de olhar float[2] (pitch, yaw) em radianos + cone de trabalho de ~20° com transição gradual. Texto completo: "O vector de olhar é um float[2] = (pitch, yaw) em radianos, que o CHAMADOR aloca e o algoritmo preenche por frame (padrão de buffer de saída fornecido pelo chamador, como o `OutputGazeVector` do original) — guardá-lo por frame para depuração/ajuste. A redirecção só actua dentro de um cone de trabalho de ~20° de pitch/yaw do olhar e da pose da cabeça; fora dele, o efeito transita gradualmente para o olhar estimado e desliga-se (não há corte brusco). Defaults do original (documentação NIM; o Core não os liga, correm nos defaults do SDK): thresholds de olhar baixo/alto 20°/30° (pitch e yaw), pose da cabeça pitch 15°/25°, yaw 25°/30°. O nosso programa usa o mesmo cone e os mesmos defaults, e expõe o `enable_lookaway` (default desligado; quando ligado, desvio máximo 5°, intervalo mínimo 100 frames, gama 250) como opção. Custo: zero por frame (dois floats + comparações de ângulo)." Fonte: R53-OLHOS.md OL-3 (85%).
- [ ] R53-OL-CL-6 — Só ligar os parâmetros que o SDK precisa; o resto fica nos defaults do SDK. Texto completo: "O original só liga ao modelo os parâmetros: directório dos modelos, stream CUDA, temporal, use-CUDA-graph, tamanho dos landmarks, sensibilidade do tamanho dos olhos, look-away (+ os buffers de saída: vector de olhar, direcção do olhar, translação da cabeça). NÃO liga o flag de redirecção nem nenhum threshold de olhar/pose — esses correm nos defaults do SDK (as strings desses parâmetros nem existem no binário do Core). O nosso programa segue o mesmo princípio de minimalismo: só expor e ligar os parâmetros que o algoritmo precisa; tudo o resto fica nos defaults documentados, sem inventar valores. Custo: zero — é só não os ligar." Fonte: R53-OLHOS.md OL-2, OL-3.
- [ ] R53-OL-CL-7 (síntese) — [OLHOS] O conteúdo de [mapeado+4] e o propósito do contador rolante de 300 frames do vcam ficam DESCONHECIDOS. No Broadcast, [mapeado+4] é lido sem semântica provada (nunca é escrito pelo handshake `0x20d660`) e o vcam mantém um contador rolante com tecto 300 (`0x12c`, `0x180078cc8`) sem propósito provado — a forma (incremento + subtracção de 300 ao passar o tecto) é certa; o propósito (estatística? janela de 10 s a 30 fps?) é inferido. Regra para o nosso programa: os dois campos ficam documentados por offset até serem resolvidos. Fonte: R53-OLHOS.md OL-1 (item 1709, DESCONHECIDO — vai para a R54).

**GRAFO — prova da cópia; load 6; `minimumGpuSeries`; holder/bloco (R53-GRAFO.md):**

- [ ] R53-GR-1 — VSR (código 20) → desc10 e VFG (código 21) → desc11, PROVADO a 100% por dois caminhos independentes (caso C de `0x88c80` + segundo chamador de `0x8f610` em `0x8eb8c`): tabela completa código→destino — arrayB[código] em `r14+0x7d60+código*0x268` via `0x876c0` e grupo desc[pos] (A: 0→0, 1→1; B: 3→0, 4→1, 7→3; C: 8→2, 9→0, 11→5, 12→4, 13→6, 14→6, 15→3, 17→7, 18→8, 20→10, 21→11); código 10 (ASL) só regista a máscara 0x400, sem store; códigos 2, 5, 6, 16, 19 rejeitados por `0x8d060` (−45), nunca guardados. **Correcção:** o store por código usa `0x876c0` em `0x88c80`; `0x577a0` é a primitiva de cópia (handlers stack→temp, `0x86ea0`/`0x7fc50` array→array). Fecha o residual de 15% do item 1676. Fonte: R53-GRAFO.md GR-1 (item 1676, 100%).
- [ ] R53-GR-2 — load 6 do slot desc8 = video_denoise (descriptor código 18), CONFIRMADO a 100%: handler do código 18 escreve strength em desc+0xdc (`0x66508`, offset lido pelo load 6 em `0x8f610`); caso C de `0x88c80` copia arrayB slot 18 → desc8 (`0x8a08f`) e entrante 18 → desc8 (`0x8a1a7`); segundo chamador de `0x8f610` (`0x8eb8c`) constrói desc8 de um descriptor código 18 com +0xdc = 1.0f (`0x8d814`, `0x8d82d`). Fonte: R53-GRAFO.md GR-2 (item 1676, 100%).
- [ ] R53-GR-3 — consumidor do qword +0x18 (30/40) ENCONTRADO — é o `.node` `NvBroadcastBackendComm.node`, método JS `getGPUPerfInfo` (função `0x57cb0`): cadeia completa — Core `0x92bc0` (registos 0x18 B em mgr+0x7d20) → `0x886e0` (exporta ≤50 + count em +0x4b0) → thunk `0x593a1` → dispatcher `0x592b0` (método 0x55 → `0x593a1`, jump table descodificada) → export `NVMXNCLT_GetObject` (RVA 0x92f0, caso 0x55 em `0x9465`, size == 0x4b8) → `.node` `0x50820` (`GetProcAddress(hCore, "NVMXNCLT_GetObject")`, sem import estático) → `getGPUPerfInfo` lê count em +0x4b0, cap 50, e por registo expõe registo+0x10 como propriedade JS **`"minimumGpuSeries"`** (string `0x180127708`, em `0x59126`; vizinhas: +0x08 `"action"`, +0x0c `"minimumGpuArchitecture"`, +0x14 `"minimumTensorCores"`), array anexado como `"unsupportedReasons"` (`0x635c4`). **Semântica "série RTX mínima" CONFIRMADA a 100% pelo nome da propriedade**; mapeamento 30→RTX 30 / 40→RTX 40 a 95% (nomenclatura pública NVIDIA); texto exacto da UI no `main.js` ofuscado por rastrear (resolver: `main.js` desofuscado ou inspecção em runtime). Fecha o item 1678. Fonte: R53-GRAFO.md GR-3 (item 1678, 100%/95%).
- [ ] R53-GR-4 — holder da RG-4 é um membro de 0x20 B de `NvMxnCltVideoVirtualDeviceOutputBridge` (offset +0x1858), PROVADO a 100%: RTTI `.?AVNvMxnCltVideoVirtualDeviceOutputBridge@@` (`0x2aeae0`, COL `0x26e5d0`) → vtable `0x264ea8` ([0]=`0x20bf70` dtor, [1]=`0x20c050` Initialize, [2]=`0x20c5a0` Push Frame); ctor `0x20bf40` instala a vtable e zera +0x1858..+0x1878; Initialize contém o criador `0x20c100`; layout {+0x00 produtor*, +0x08 u32, +0x10 u64 timestamp ns, +0x18 u64 timestamp ns}, flag em +0x1850. **Nome de tipo C++ do membro: DESCONHECIDO** (tipos de membro não têm RTTI; só fonte/PDB). Fonte: R53-GRAFO.md GR-4 (item 1691, 100% mecanismo / DESCONHECIDO nomes).
- [ ] R53-GR-5 — produtor é o "Output Bridge Shared Memory Producer" (nome funcional, 100%): publish `0x211200` é o Initialize dele (strings `0x265eb8`/`0x265ef0`/`0x265f30`/`0x265fa8`/`0x265ff8`); objecto de 0x3b30 B, ctor `0x20f160`, **sem vtable** (struct plana). **Nome exacto de classe C++: DESCONHECIDO** (só PDB/fonte); `.?AVNvMxnCltOutputBridge@@` existe mas não tem vtable neste DLL. Fonte: R53-GRAFO.md GR-4 (item 1691, 100% mecanismo / DESCONHECIDO nomes).
- [ ] R53-GR-6 — bloco de 40 B é um descritor de vista de file-mapping Win32 (Boost.Interprocess), mecanismo PROVADO a 100%: layout {+0x00 view ptr, +0x08 size, +0x10 offset, +0x18 acesso DWORD, +0x20 HANDLE}; criado por `0x20d280` (`CreateFileMappingA` + `MapViewOfFileEx` + `DuplicateHandle` + `GetSystemInfo`); falhas lançam `boost::interprocess::interprocess_exception` (ThrowInfo `0x2a7270`); troca atómica com spinlock em `0x20d660` (único chamador `0x211dfb`), que liberta os antigos via `UnmapViewOfFile` + `CloseHandle`. **CORRECÇÃO à R52:** [B+0] pós-troca é o ponteiro da vista (não H); o contador da espera está em [view+8] (spinlock em [view+0]); o init {H,H,H,0x80000000,−1} é placeholder (limpeza no-op). **Nome exacto de struct C++: DESCONHECIDO** (só PDB/fonte). Fonte: R53-GRAFO.md GR-4 (item 1691, 100% mecanismo / DESCONHECIDO nomes).

**OTA — delegação à DLL de extensão; resolvedor no nvvfx (R53-OTA.md):**

- [ ] R53-OT-1 — classe concreta para o dcc0 via `0x100ce720` — NÃO há uma única classe do lado NVI2; a NVI2 delega à DLL de extensão carregada. `CNVExtension::InternalLoad` (`0x10187c20`) chama `0x100ce720` com o manager em `+0x40` (um `CComDllManager` simples, vtable `0x1043ce78`, construído por `0x100add10`); `0x100ce720` faz `Load` (`0x102f0120`) → `LoadLibraryW` do caminho do contexto (`+0x1c`, string com refcount, cópia por `0x100067e0`) → `ResolveExports` (`0x102f0290`) → `GetProcAddress("DllGetClassObject")` guardado em `+0x2c` → `DllGetClassObject({f9ff88f6-68e8-4ec9-87c7-e97cdb51f2f2}, IID_IClassFactory, &factory)` → `factory->CreateInstance(NULL, IID_INVExtensionSite {7de104b3-f612-4354-99f6-89e4888ac024} @0x1043b2d0, &CNVExtension+0xcc)`. A classe instanciada é a da DLL de extensão: `CNVUISite` `{4a439feb-f6fb-437a-a73c-12df77744c9e}` quando a extensão é NVI2UI.dll, `CMaxineThinClientExtSite` `{a55bfb3d-66cd-4f4c-bdd3-357bf6b947e3}` quando é MaxineThinClientExt.dll (stubs `DllGetClassObject` de cada DLL, prova R52). O caminho da DLL vem do BSTR em `CNVExtension+0x3c` (construído em `0x100ad830`, validado como caminho absoluto Windows por `0x102dd930`: `\\`, `/` ou `X:\\`). Em aberto (R54): a instrução exata que copia o caminho para o contexto do manager (`+0x1c`). Fonte: R53-OTA.md OT-1 (item 1683, 100%).
- [ ] R53-OT-2 — `0x100067e0` é o helper de cópia da string larga com refcount da NVI2 (layout `+0x00` ponteiro, `+0x04` comprimento em wchars, `+0x0c` refcount, `+0x10` dados). Convenção: o chamador passa `(buffer − 0x10)` e soma `0x10` ao resultado (10+ pontos: `0x100ce650`, `0x1000299d`, `0x102efbea`, `0x102f03f1`, `0x102f0045`, `0x10187ea1`, `0x101880a6`, `0x1009c94f`); AddRef por `lock incl` em `+0xc` quando partilhado, senão alocação por `vtable[0]` e cópia de `2 + 2*len` bytes. Consequência: `CComDllManager+0x1c` é o ponteiro de buffer do caminho da DLL de extensão (provado por `LoadLibraryW` em slot 0 e pelo teste de comprimento `*(buffer−0xc)` em Load). Correção: `0x100067e0` (8 dígitos) não é `0x10067d70 + 0x70`; `0x10067d70` é `std::basic_string<wchar_t>::assign`, função distinta. Nome exato da classe não recuperado (sem RTTI) — 90%. Fonte: R53-OTA.md OT-1b (item 1683, 90%).
- [ ] R53-OT-3 — nome de `0xffffe2b1` (−7503) continua DESCONHECIDO, 0% (item 1392). Negativo re-verificado 2026-12-07 com duas buscas públicas novas (`"0xffffe2b1"` e `NvCV_Status "-7503"`): nenhuma fonte pública nomeia o código; os docs Maxine VFX/AR de Return Codes listam os nomes `NVCV_ERR_*` sem valores numéricos (só `NVCV_SUCCESS = 0` é explícito). Caracterização 100% inalterada (erro genérico interno do Core, 18 ocorrências, família `0xFFFFE2xx` só no Core). Novo (OT-2b): a tabela de nomes não está no Core — o resolvedor vive na DLL nvvfx, carregada em runtime (ver R53-OT-4). O que resolveria: (1) a DLL nvvfx de uma instalação Windows viva + (2) chamada em runtime a `NvCV_GetErrorStringFromCode(−7503)` no Windows (A16, fim da fila). Fonte: R53-OTA.md OT-2a (itens 1392/1684, 0%/100%).
- [ ] R53-OT-4 — o resolvedor `NvCV_GetErrorStringFromCode` vive na DLL nvvfx, não no Core (estreita 1618 e 1684). O export do Core (`NvBroadcastCore.dll` RVA `0x11db90`, VA `0x18011db90`) é um thunk sem tabela: salta indiretamente pelo slot `0x1802c4608` (conteúdo no ficheiro `0x0e30000000001000f`, não é ponteiro válido — preenchido em runtime; únicas referências: leitura em `0x18011dbbb`, escrita em `0x18011dbe2` a partir de `0x18011cac0`). A inicialização `0x18011cb30` lê a variável `NV_VIDEO_EFFECTS_PATH` (UTF-16, `0x1802446e8`), põe o diretório de DLL da nvvfx (`"Setting the dll directory for nvvfx …"`, `0x180243270`/`0x1802432b8`), carrega a DLL nvvfx (`"An error occured while loading nvvfx dll"`, `0x1802433f0`; `"nvvfx LL done."`, `0x180243428`) e resolve `"NvCV_GetErrorStringFromCode"` por `GetProcAddress` (nome em `0x180244ac0`). Fallback no Core: `"NvCV error string unavailable"` (`0x180243250`). A DLL nvvfx não existe no payload extraído (`rodada46/extract/` sem `*nvvfx*`) — é obtida em runtime (OTA). Falta para 100%: o nome exato do ficheiro da DLL nvvfx e o caminho construído (a construção do caminho em `0x18011cb30` não foi totalmente traçada). Fonte: R53-OTA.md OT-2b (itens 1618/1392/1684, 90%).
- [ ] R53-OT-5 (síntese) — [ARQUITECTURA] A instrução exacta que copia o caminho para DllManager+0x1c fica por isolar (70%). No Broadcast, o caminho da DLL é copiado para DllManager+0x1c pelo helper `0x100067e0`, mas a instrução exacta não está provada — há várias instruções candidatas no caminho e a exacta não foi isolada. Regra para o nosso programa: o nosso caminho de DLL vai para o mesmo offset do gestor; a instrução exacta fica documentada como por isolar. Fonte: R53-OTA.md OT-1.7 (item 1710, 70% — vai para a R54).
- [ ] R53-OT-6 (síntese) — [ARQUITECTURA] O nome exacto do ficheiro DLL nvvfx e a construção do caminho ficam por provar (90%). No Broadcast, o resolvedor está no nvvfx mas o nome exacto do ficheiro (há várias variantes `nvvfx*.dll`) e o caminho construído em `0x18011cb30` não estão provados. Regra para o nosso programa: o nome do ficheiro e o caminho ficam documentados como por provar. Fonte: R53-OTA.md OT-2b (item 1711, 90% — vai para a R54).

**PERGUNTAS — PQ-L10..L14 (R53-PERGUNTAS.md):**

- [ ] PQ-CL-6 — Polaridade do retorno do descodificador de config, como o deles — o Core 0x18019baa0 devolve FALSE (0) só com args dir/chave vazios (0x18019bb1b, erro genuíno; aí o chamador 0x18019b020 lança "Failed to decode config binaryies" em 0x18019b174 via _CxxThrowException) e devolve TRUE (1) em 0x18019c5ae com ficheiro que não abre (0x18019bbaf, tolerado, o chamador prossegue via 0x1801bad78) e com iterador esgotado (flags & 0x6, 0x18019c4af). O xor %al,%al de 0x18019c43b está num bloco morto: o caminho da troca (0x18019c1b6-0x18019c201) volta sempre ao início da iteração da chave (0x18019c030) e nenhum salto atinge 0x18019c27c/0x18019c2dd. Não há catches no Core: 0 funclets em 5.362 entradas .pdata, 0 FuncInfos genuínos, só 4 handlers de unwind (0x1801b320c x245, 0x1801b3288 x938, 0x1801df102 x323, 0x1801df132 x4). Flags do iterador 0x18019b250: (edi | (4 se +0x48==0)) & 0x17, bit 0x2 = EOF, bit 0x4 = sem posição corrente; com flags & 0x14 lança std::ios_base::failure ("ios_base::badbit/failbit/eofbit set", 0x18022a918/0x18022a930/0x18022a948). No nosso programa: FALSE só com args vazios, TRUE com ficheiro em falta / fim de iteração; o chamador só lança excepção com FALSE. Fonte: R53-PERGUNTAS.md PQ-L10 (item 1686, 100%).
- [ ] PQ-CL-7 — Construtor de valor JSON a partir de string (null + lexer + parse), como o deles — o Core 0x18019b530 (338 B; único chamador 0x18019b020 em 0x18019c1b6) constrói um basic_json a partir de uma string: null inicial via 0x18007f870 (value_t 0), ctor do lexer nlohmann 0x18001b120 (418 B, sobre o intervalo {begin,end} em out+0x48, token em +0x40 via skip_bom 0x1800539a0, ponto decimal em +0xd8, flag em +0xe0, EOF -1 em +0x5c, tabela em +0xb8 = 0x18022a7f8) e driver do parse 0x180052c50 (1.522 B: estado SAX DOM via 0x18001df10 com discarded(9), recursive-descent 0x18001b2d0, erro 101 "syntax error while parsing value" via 0x180050a30 + parse_error::create 0x180017cf0; se allow_exceptions (lexer+0xe0) != 0 lança via 0x180021da0 + _CxxThrowException, senão out := discarded(9) por swap + destroy 0x18004e7c0; EOF limpo com out==discarded -> out := null(0)). O skip_bom 0x1800539a0 (167 B) verifica EF/BB/BF e dá erro "invalid BOM; must be 0xEF 0xBB 0xBF if given" (0x180230cf8) com token 14 (parse_error). Segunda instância embutida do mesmo corpo no Core 0x180049570 (0x18049cbb-0x18049da3, com 0x18001b120 em 0x18049d93 e 0x180052c50 em 0x18049da3). Censos: 0x18001b120 e 0x180052c50 têm exactamente 2 chamadores cada. No nosso programa: parse de JSON a partir de string com null inicial + lexer {begin,end} com skip_bom + parser com erro 101 e modo allow_exceptions (lançar vs devolver discarded). Fonte: R53-PERGUNTAS.md PQ-L11 (item 1712, 90%).
- [ ] PQ-CL-8 — SetObject via GetProcAddress + validador por chave, como o deles — o .node 0x1800502e0 (476 B) NÃO é um método de interface/COM: é um trampolim que resolve "NVMXNCLT_SetObject" (.node VA 0x180126d38) por KERNEL32.dll!GetProcAddress (slot IAT 0x180108078, hint 696) a partir do handle do Core em obj+0x18, e o chama como int export(key:u32, value:ptr, size:u32). Antes, o predicado 0x18004e0b0 devolve 0 se o Core está carregado e inicializado, -10 se o handle é NULL, -3 se não inicializado; chaves 0x18/0x26/0x3d (máscara 0x2000004001000000) vão directas ao GetProcAddress; GetProcAddress NULL -> log "Unable to get func pointer for set object" + -4; sucesso -> log "set object call successful." + 0. Lado Core, o export NVMXNCLT_SetObject 0x180009ab0 (ordinal 16, 1.657 B) valida por chave e despacha para o dispatcher 0x18005b170 (única chamada, 0x1800a105): tamanhos 0x1e->0x28, 9/10->0x58, 0x28/0x33->0x58, 0x24->0x50, 0x23/0x25->0x20, 0x32->0x8, 0x3b->0x10, 0x3c->0x28, 0x2f->0xc, 0x8->0x3, 0x21->0x8, 0x4a->0x70, {4,5,6,0x1d,0x22}->0xc (máscara 0x420000070); validadores 0x1c/0xe/7/0x27->0x18004c00, 0x40->0x180049c0, 0x56->0x18004e40, 0x57->0x18004c00, 0x2d/0x52->0x18005080, 0x41->0x18004d20, 0x42->0x18004ae0, 0x49/0x4b/0x50->0x180048a0, 0x51->0x18004f60; chave 0x4d despacha com (NULL, 0); chaves {24,38,61} saltam a validação; erros -3/-40/-41/-42/-21/-18. No nosso programa: resolver o export por GetProcAddress, validar por chave no export, despachar; sem vtable/COM. Fonte: R53-PERGUNTAS.md PQ-L12 (item 1713, 100%).
- [ ] PQ-CL-9 — showWebcamFrameSelect só nos dois livePortrait e só se a config o trouxer, como o deles — a UI JS (main.9a096b52.js, offset 3692082) popula _0x2e33f8[efeito] a partir de window['AppApi']['getEffectVisibilityFromGlobalConfig']() (preload -> ipc -> main.js getEffectVisibilityFromGlobalConfig -> backend_comm['ReadMaxineConfig'](NVMXNCLT_GLOBAL_CONFIG_BINARY, 'global_config.json') -> parsed['MaxineClientEffect'], com getStringCorrespondingGUID a juntar GUID -> nome da propriedade); o campo-fonte da flag é 'show_webcam_frame_select_option' e o mapa de resultado só inclui sub-chaves da whitelist CONFIGURABLE_SETTINGS_STRING_LIST. Só 2 efeitos a podem ter, via o tradutor maxine_client_installer_preconfig_translator (124 entradas, super_config_helper.json no global_config.bin): cc3c559e-e39b-46db-aaa4-b68b11b9b2be (keywords lp_show_filebrowser / lp_show_camera_snaps / lp_show_prebaked_avatar / lp_show_videoframe_select / lp_show_webcam_frame_select -> livePortrait) e 25106f80-ad3c-41b8-b0cb-21f4ebf753f6 (speech_lp_* -> speech livePortrait). Nenhum dos dois está no MaxineClientEffect da config expedida e nenhum dos 17 efeitos expedidos tem a flag (só show_filebrowser em 486780ef-5db9-4b3d-8c2f-716a998ef121 e ec4d68d1-c50d-43aa-b60c-6baeac21e2a2, e badges em 5 efeitos) -> com a config expedida a flag é undefined para todos os efeitos e o picker do livePortrait (pseudo-entrada imagePath='frame-select-option?0', R52 PQ-1) está dormente. Os nomes por GUID só se resolvem em runtime (a string 'livePortrait' não existe no .node nem no Core). No nosso programa: a flag só existe para os dois efeitos livePortrait e só se a config a trouxer; sem ela, não mostrar o tile "escolher frame da câmara". Fonte: R53-PERGUNTAS.md PQ-L13 (item 1714, 95%).
- [ ] PQ-CL-10 — Dispatcher SetObject com 33 casos + default, como o deles — o Core 0x18005b170 (7.644 B) despacha a chave (4..87) por duas tabelas (bytes 0x18005cef8 + dwords 0x18005ce70): 33 casos + default 0x18005cdeb (devolve -2). Casos: 4->0x18005b1db (0x180061990, effect+0x2f64), 5->0x18005b1f5 (0x180061ff0, +0x2f65), 6->0x18005b20f (0x180064060, +0x2f69), 0x22->0x18005b229 (0x180064690, +0x2f6a) — os 4 setters {bool +0x0, float +0x4} (0xc); 0x21->0x18005b243 (0x18005e6c0); 8->0x18005b25c (0x180060650, toggle eyeContact com dança desliga-volta-a-ligar se effect+0x2f6c, logs 0xd15/0xd19); 0x1c->0x18005b344 (0x18005fdf0, bgReplacement, +0x38 zerado); 0x1d->0x18005b38b (0x18005dc80); 0x2f->0x18005b3a4 (0x180066930); 0x41->0x18005b3bd (0x180064cc0); 0x42->0x18005b3d6 (0x180060ea0); 0x2d->0x18005b3ef (0x180062650); 0x28->0x18005b408 (0x180062ef0, struct 0x58 B); 0x33->0x18005b496 (0x180067320, struct 0x58 B); 0x24->0x18005b524 (escolher efeito por nome: tabela em effect+0x3020, count +0x3038, stride 0x50, aplica via 0x180045650, rebuild 0x18000be30/0x180010bc0/0x1800122c0/0x18005d620, erros -202/-201); 0x23->0x18005c4c8 (0x180041a20 + 0x18006e4d0, string em +0x8); 0x25->0x18005c565 (0x180043810 + 0x18006e940); 0x18->0x18005c602 (0x18000fec0, fast-path); 0x26->0x18005c612 (0x180031770, 0 se OK, -9069 se falhar, fast-path); 0x32->0x18005c632 (0x180072490, effect+0xa78); 0x3b->0x18005c64f (0x18005a7b0); 0x3c->0x18005c65f (0x1800429a0, devolve sempre 0); 0x3d->0x18005c671 (só log 0x1005, devolve 0, fast-path); 0x40->0x18005c6c5 (0x18003f9d0, 3 strings); 0x56->0x18005c854 (0x180040f10); 0x57->0x18005c86b (0x180043ec0); 0x49->0x18005c882 (0x180045b90 + 0x180045c20, 0 se um true, -2 se ambos false); 0x4a->0x18005ca59 (0x180045d60 + 0x180045df0, struct 0x70 B in/out, 0 se um true, -2 se ambos false); 0x4b->0x18005cd9c (0x180039f20, null -> -41); 0x4d->0x18005cdb5 (0x180045f50, sem valor); 0x50->0x18005cdbf (0x18002aec0); 0x51->0x18005cdcc (0x18002a820); 0x52->0x18005cdd9 (0x18002b280, null -> -41). O dispatcher não lê o tamanho (r9d) — o export é o único validador. No nosso programa: um dispatcher por chave com a mesma tabela e os mesmos retornos; os casos 4/5/6/0x22/8 são setters sobre flags de enable consecutivas (effect+0x2f64-0x2f6c). Fonte: R53-PERGUNTAS.md PQ-L14 (item 1715, 95%).

**RING — órfãos; GUID; ks.h (R53-RING.md):**

- [ ] R53-RG-1 — IDs órfãos `0x400000` (idx 6), `0x80000` (idx 16), `0x100000` (idx 22), `0x1000000` (idx 23), `0x200000` (idx 24) continuam **DESCONHECIDOS** — negativo agora estrutural: o pool de literais de nomes do builder `0x86470` (`.rdata` 0x235070–0x23516d) contém exactamente os 16 nomes + `local`/`cloud`, contíguos, sem lugar para um 17.º nome, e o loop de nomes corre exactamente 16 entradas; `effect_processor_type` tem exactamente 16 chaves; o asar só conhece os 15 nomes do registo + `relighting` + `livePortrait`/`speechLivePortrait` (sem ligação aos IDs do Core); só fonte/PDB ou config do servidor os resolvem. Fonte: R53-RING.md RG-1 (itens 1632/1688, 100% negativo / DESCONHECIDO identidades).
- [ ] R53-RG-2 — Conversor índice→ID `0x88290` (jump table em RVA `0x88308`, 23 entradas, default `0x88305` = devolve 0) e construtor de máscara do BatchEffectUpdate `0x87ec0` (26 slots desenrolados idx 0..25, stride 0x268, único chamador `0x8a467` em `0x88c80`): os órfãos `0x400000` (thunk 0x882c9), `0x80000` (0x882f9) e `0x100000` (0x882ff) têm caso no conversor e podem entrar na máscara de batch; os órfãos `0x1000000` e `0x200000` estão fora do alcance do conversor (idx 23/24 → 0) e nunca entram na máscara por este caminho; o conversor também devolve 0 para bg_remove, vignette, video_denoise, videoSuperResolution e videoFrameGeneration (que TÊM nome) — é um switch parcial, não autoritativo sobre que efeitos existem. Fonte: R53-RING.md RG-1 (itens 1632/1688, 100%).
- [ ] R53-RG-3 — Os 32 hits de imediatos em `MaxineThinClientExt.dll` são uma palavra de flags de 17 bits (bits 8–24 contíguos) num destructor da extensão do instalador (32-bit), NÃO IDs de efeitos: o bit 23 (`0x800000`) está lá mas ausente de todas as tabelas de efeitos do Core — discriminador que prova ser outro espaço de bits. Fonte: R53-RING.md RG-1 (pista excluída).
- [ ] R53-RG-4 — GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` fica **DESCONHECIDO** — re-confirmado e alargado: forma string 1× no Core (`.rdata` 0x265cd8, vizinhos só strings de log do Output Bridge, sem nome) e 1× no vcam (`.rdata` 0x5ade8, usado pelo accessor do singleton `0x16160` via `string::assign` para singleton+0x28, vizinhos só strings de log do consumidor SHM, sem nome); forma binária LE 0× em TODOS os binários (o GUID só existe como texto ASCII); 0× no `.node`, exe, MCP, psl, telemetry, MaxineThinClientExt e instalador; 0 resultados relevantes na web (pesquisa repetida 2026-12-07); só fonte/PDB o resolve. Fonte: R53-RING.md RG-2 (item 1692, 100% negativo / DESCONHECIDO).
- [ ] R53-RG-5 — Ordem IKsPropertySet **Set(3)/Get(4)/QuerySupported(5)** agora triplamente confirmada por fontes publicadas: vtable do vcam (R52, 100%), exemplo da Microsoft "Pin Requirements for Capture Filters" e declaração do sample VidCap no cap. 25 "DirectShow Capture" (Pearson, pp. 25-16–25-18: `STDMETHODIMP Set…; STDMETHODIMP Get…; STDMETHODIMP QuerySupported…`); as implementações do capítulo confirmam o Get/QuerySupported do vcam linha a linha. Fonte: R53-RING.md RG-3 (item 1693, 100% ordem).
- [ ] R53-RG-6 — Texto literal de `ksproxy.h`/`ks.h` com a declaração **NÃO recuperado** — o Learn lista os métodos alfabeticamente, a Microsoft não publica o header como fonte navegável, e as cópias em projectos abertos são GPL/LGPL/AGPL (excluídas por A8, não abertas); falta ler `ksproxy.h` de um Windows SDK instalado numa máquina Windows. Fonte: R53-RING.md RG-3 (item 1693, 0% literal — vai para a R54).
- [ ] R54-KE-1 — [FORMATOS] NVDEC — campos AV1 de CUVIDEOFORMAT em +0x40/+0x44 são as dimensões máximas de frame do cabeçalho de sequência AV1: HandleVideoSequence (0xe0f60) lê-os só quando codec==11 (AV1) e seqhdr_data_length (+0x3c) > 0 e as dimensões codificadas cabem no máximo actual (0xe1607–0xe1638), e adopta-os como maxWidth/maxHeight (decoder+0x8f0/+0x8f4); a cópia guardada do formato é só 64 B (0xe1555–0xe1573), por isso estes dois campos não são guardados e só vivem no struct do parser. Os NOMES exactos no header público (cuviddec.h 13.x) continuam DESCONHECIDOS — o ficheiro não foi alcançável nesta rodada. Fonte: R54-KE.md KE-1 (item 1700, semântica 100%, nomes 0%).
- [ ] R54-KE-2 — [FORMATOS] Até o nome ser resolvido, os nossos campos AV1 correspondentes ficam documentados por offset (+0x40/+0x44) e por semântica; não inventar nomes de header (max_display_width / max_frame_width são hipóteses não confirmadas). Fonte: R54-KE.md KE-1 (item 1700).
- [ ] R54-KE-3 — [ARQUITECTURA] 801 = CUDA_ERROR_NOT_SUPPORTED (CUresult do CUDA Driver API, cuda.h): os 7 throws "not supported" do NvDecoder levam o código fixo 801 — 4 em HandleVideoSequence (linhas 230/244/257/300: codec, resolução, MBCount, formato de saída) e 3 em ReconfigureDecoder (linhas 397/402/413: bit depth, chroma, dimensões acima do máximo); o código fica em excepção+0x38 (helper 0xe2c10, 0xe2d48). A afirmação da R53 de que "não é um CUresult" está errada. Fonte: R54-KE.md KE-2 (100%).
- [ ] R54-KE-4 — [ARQUITECTURA] Os outros throws NVDECException levam o CUresult vivo da chamada falhada (em registo, não imediato): ex. código 3 = CUDA_ERROR_NOT_INITIALIZED para "Decoder not initialized." (linhas 563/607/608), e os sítios das linhas 225/386/387/499/501/851 (cuCtxPopCurrent, cuvidCreateDecoder, cuvidCtxLockCreate, etc.). No nosso programa, o código da excepção de decode é o CUresult da chamada que falhou. Fonte: R54-KE.md KE-2 (100%).
- [ ] R54-KE-5 — [ARQUITECTURA] A camada MDFLIO traduz NVDECException: código 801 → -9114 (0xFFFFDC66), outros códigos → -7600 (0xFFFFE250) — sítios 0xc0650 (3 catch stubs de decodeVideo: init/decode/flush) e 0x21fbe0 (funclet de catch do file preview, 'File preview NVDEC failed: '); -7600 é o erro genérico da camada. Os nomes simbólicos de -9114/-7600 não estão no binário. Fonte: R54-KE.md KE-2 (100% no binário; nomes DESCONHECIDOS).
- [ ] R54-KE-6 — [ARQUITECTURA] decoder+0x8f8 = m_bReconfigExternal da amostra NvDecoder: a condição em 0xe2578 (0x8f8!=0 && dimensões codificadas mudaram) é a forma exacta do `if (m_bReconfigExternal && bDecodeResChange)` da amostra, que guarda a cópia do formato (0xe2592) e limpa a flag; na linhagem da amostra seria posto a 1 por setReconfigParams(cropRect, resizeDim) — pedido externo ao fluxo do parser. O corpo do setter não foi visto directamente, por isso a identidade é ~90%. Fonte: R54-KE.md KE-3.
- [ ] R54-KE-7 — [ARQUITECTURA] Nesta build 0x8f8/0x8f9 NUNCA são postos a 1: únicos escritores no Core são a limpeza no construtor (0xdec67 xor %edi,%edi + 0xded73 mov %di,0x8f8) e a limpeza em 0xe2592; a vtable do NvDecoder tem um só slot (HandleVideoSequence, 0x18023da48 slot 0); MaxineThinClientExt.dll e NvBroadcastBackendComm.node não contêm NvDecoder (verificado por strings após extracção com 7za). O ramo VP9 de 0xe2881 reduz-se na prática a codec==VP9. Fonte: R54-KE.md KE-3 (100%).
- [ ] R54-KE-8 — [ARQUITECTURA] decoder+0x8f9 é uma flag "forçar reconfiguração completa" sem nome identificado: 0xe246c compara-a com bDecodeResChange e 0xe2585 dispara a cópia do formato guardado quando é !=0; o nome e o setter ficam DESCONHECIDOS. A flag 0x8fa ("superfícies mudaram") é viva e distinta (posta em 0xe2759 e por 0xdfcc0; limpa em 0xe2834). Fonte: R54-KE.md KE-3.
- [ ] R54-KE-9 — [ARQUITECTURA] Comportamento em tempo real DESCONHECIDO (A16): nada executado; só um trace em runtime no Windows com GPU resolve o efeito vivo das políticas (dimensões máximas AV1, flags de reconfiguração, throws 801 e a tradução -9114/-7600). Fonte: R54-KE.md KE-4.
- [ ] R54-Q1-1: origem de +0x38 da struct pedida em 0x5b170 — PARCIAL (90%): no caso 0x24 o dword baixo de +0x38 é sempre 0 nos três caminhos (match: elegibilidade exige modo+0x10 == 0 em 0x5b695 e movsd em 0x5b6ea; sem match: converge para 0x5b85c com -0x68 zerado via jmp em 0x5b854; payload directo: ramo 0x5ba11 só quando payload+0x38 == 0 em 0x5b61c) — logo Mode48+0x10 é sempre 0 por este caminho; a tabela de modos effect+0x3020/+0x3038 é construída por 0x68530 a partir da enumeração 0x701b0 (effect+0xa78); residual R55: o produtor último de modo+0x10 dentro de 0x701b0 e a construção do payload 0x50 B do caso 0x24 no .node/JS.
- [ ] R54-Q1-2: semântica do byte lista+0x28 — DESCONHECIDO (0%): o byte é inicializado a 0 nos dois ctores da lista (reader 0x2074f0 em 0x207545; manager 0x1f0a0 em 0x1f22a, lista em manager+0xb08), nunca é escrito a valor não-zero nem testado com semântica em nenhuma função do Core (varredura DLL-wide q1_disp28_all.txt, 218 linhas); só é copiado verbatim nas três cópias de lista (0x1e3a10 em 0x1e3a57, 0x1e2850 em 0x1e2921, 0x6ff84 em 0x6ffb7); as restantes ocorrências de byte-0x28 são slots de stack, cluster JSON (0x1b0a0), timer/callback, string-reset (0x236d0/0x241a0/0x24e10/0x250f0), NvDecoder (0xe00d0), payload do caso 0x4b (0x39f20), struct grande 0x16640 e excepção 0x20f7e0 — nenhuma é a lista; só o PDB/header nomearia o campo.
- [ ] R54-Q1-3: tipo do elemento de lista+0x68 (item 1644) — PARCIAL: tipo continua DESCONHECIDO (0%); o negativo "nunca preenchido nem lido" passa a DLL-wide ~100% (triplo (0x68,0x70,0x78) varrido nas 5.362 funções .pdata fora de S, q1_triple_out.txt; pares (0x68+0x70) varridos, 47 funções, as 3 da área da câmara contabilizadas: 0x1f0a0 zera o vector da lista, 0x1e300 zera begin/end de outro objecto com vtable 0x22ebf8, 0x1e24d4 é um loop de cópia); falsos positivos por colisão de offset excluídos com prova — 0x1e640 trata +0x68 como wstring (copy-assign 0x5a50, 569 chamadores), 0x1b120 é o lexer JSON, 0x16640 é struct grande, 0x1e2d44 passa o inteiro 104 (r14=0); só o PDB/header nomearia o tipo.
- [ ] R54-Q1-4: etiqueta DeviceInfo+0x04 por enumerador (item 1701) — POR INTEIRO (100%): 1 = MF, 2 = DShow, provado pelas APIs públicas — MF: MFCreateAttributes em 0x1eb7da, IMFAttributes::SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE {C60AC5FE-252A-478F-A0EF-BC8FA5F7CAD3}, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID {8AC3587A-4AE7-42D8-99E0-0A6013EEF90F}) em 0x1eb7fc com os GUIDs em 0x23ac80/0x23acb0, MFEnumDeviceSources em 0x1eb818 e 0x1edb35, escrita da tag 1 em 0x1ec9ca (r13d=1 nos dois ramos 0x1ec993/0x1ec9af); DShow: CoCreateInstance(CLSID_SystemDeviceEnum {62BE5D10-60EB-11D0-BD3B-00A0C911CE86}, IID_ICreateDevEnum {29840822-5B84-11D0-BD3B-00A0C911CE86}) em 0x1e9bbd com os GUIDs em 0x266910/0x266950, ICreateDevEnum::CreateClassEnumerator(CLSID_VideoInputDeviceCategory {860BB310-5D01-11D0-BD3B-00A0C911CE86}) em 0x1e9ddb com o GUID em 0x266920, escrita da tag 2 em 0x1eab7e; dedup compara == 1 em 0x1eac70; copiado por 0x1e2850 (0x1e2873) e 0x1e32b0 (0x1e32d3); não há terceiro escritor; 0x207d00 lê a tag em 0x2093a4 e despacha 1 → factory MF 0x1f16e0, 2 → factory DShow 0x1ff200.
- [ ] R54-Q1-5: alcançabilidade do thunk 0x6ff84 (item 1704) — POR INTEIRO (100%): alcançável SOMENTE por fall-through a partir de 0x6ff50 (que termina em 0x6ff81 sem ret nem jmp e tem 5 chamadores: 0x70349 em 0x701b0, 0x714a9 em 0x71350, 0x71a79 em 0x71580, 0x71f6b e 0x72028 em 0x71e70); zero referências directas (nenhum call/jmp/ponteiro LE64/LE32, não exportado), zero entradas a meio da função e zero referências a 0x6ff84/0x70023 (varredura q1_pair54.py); 0x6ff84 cai/salta para 0x70023 (je 0x70008c em 0x700021), formando a cadeia de cópia 0x6ff50 → 0x6ff84 → 0x70023.
- [ ] R54-Q2-1: Capacidade do anel de vídeo (std::vector<double> em obj+0x218): obj+0x230 = (int64)(fps × 5.0) — 150 slots a 30 fps, 300 a 60 fps, 149 a 29,97 fps (truncado); provado em 0x180122460 (0x18012266d–0x1801226ac) e no segundo escritor em 0x180125d85–0x180125df0; aplicar o mesmo no nosso programa (janela de 5 s de durações de frame, média sobre o anel, limiar = 1000/fps × 1,1).
- [ ] R54-Q2-1: Layout corrigido do vector de vídeo: begin +0x218, end +0x220, fim-da-capacidade +0x228; +0x230 é um campo size_t separado (capacidade do anel em elementos), não o fim da capacidade — a R53 fundia +0x228/+0x230.
- [ ] R54-Q2-1: Capacidade do anel do contador de performance (+0x30): 20 amostras (0x14), array de 20 × i64 = 160 B (malloc 0xa0); provado nos dois sítios de criação (0x1801794ab–0x180179510 e 0x18017af26–0x18017af81); aplicar 20 amostras no nosso contador equivalente.
- [ ] R54-Q2-1: Distinguir capacidade do anel de capacidade do heap: o resize pode alocar mais que o count, mas o módulo do anel usa obj+0x230 (0x180128999–0x1801289dc); no nosso programa, guardar o tamanho do anel separado da capacidade do vector, como ele faz.
- [ ] R54-Q2-2: Tipos 4, 11 e 15 NÃO têm produtor dentro do NvBroadcastCore.dll — censo exaustivo dos 14 sítios de chamada do dispatcher 0x18003fc60 só produz {1,2,3,5,6,7,8,9,14,16}; procurar os produtores fora do Core (NvBroadcast.exe / DLLs de efeitos) ou por trace em runtime (A16).
- [ ] R54-Q2-2: Tipo 6 tem produtor no Core: função 0x18003d0d0, caminho 0x18003d752, envia tipo 6 (r14d=6) pelo dispatcher em 0x18003d8c9 com payload em obj+0x30a0 preenchido em 0x18003d79a–0x18003d800.
- [ ] R54-Q2-2: Dois canais indiretos por resolver: o wrapper 0x18003fdf0 (tipo = 1.º argumento ecx; endereço tomado em 0x180033444, 0x180033663, 0x1800339e0, 0x1800378df e entregue como callback a outros componentes) e a cadeia 0x18003d0d0 → 0x180032a20 (tipo = 5.º argumento); os chamadores vivem fora do grafo de chamadas diretas do Core.
- [ ] R54-Q2-2: Censo negativo: mov $0x38,%r9d (tamanho do payload do tipo 4) = 0 ocorrências no Core; mov $0x18,%r9d (tipo 11) = 1 ocorrência excluída (0x1801ba730, teste de bitmask); mov $0x30,%r9d (HighLoad) = 5, todos tipos 23/24/25 — nenhum envio HighLoad de tipo 15 existe no Core.
- [ ] R54-Q2-2: A cadeia de flags r14d ∈ {0..6} em 0x18003d0d0 (0x18003d1bc–0x18003d22f) NÃO alimenta o dispatcher — alimenta o índice de array em 0x18003d4c5 e a chamada a 0x1800398f0; não inferir produtores de tipos a partir dela.
- [ ] R54-Q2-3: Leitura da flag enable_gpu_utilization_indicator: preload.js, função getGPUUtilizationIndicatorEnabled() (offset ~26012, índice 0x116 do descodificador) → ipcRenderer.invoke('get-value-from-json-file','global_config.json',['enable_gpu_utilization_indicator','value']); o main process responde em main.js ~80511 via getValueFromConfigFile.
- [ ] R54-Q2-3: Escrita da flag: preload.js, função toggleGPUUtilizationIndicator(enabled) (offset ~25322) → ipcRenderer.invoke('set-value-to-json-file','global_config.json',['enable_gpu_utilization_indicator','value'], enabled); ambas expostas em window.AppApi (contextBridge.exposeInMainWorld('AppApi', …), preload.js ~13353).
- [ ] R54-Q2-3: A flag controla o estado showGPUUtilizationIndicator do renderer (main.9a096b52.js, default false em 2671311, setter setShowGPUUtilizationIndicator em 2672527, checkbox em 4279747) — ou seja, mostrar/esconder o indicador de utilização da GPU na UI; os dados do indicador vêm de getGpuPerfInfo → IPC 'get-gpu-perf-info' → gpu_utilization do Core (mensagem tipo 2).
- [ ] R54-Q2-3: Por resolver (R55): o renderer distribuído (6.632.460 B) nunca chama getGPUUtilizationIndicatorEnabled/toggleGPUUtilizationIndicator por nome literal (0 ocorrências) — confirmar pela descodificação da tabela de strings do renderer se a checkbox (onChange em 4279747, método ofuscado índice 0x15dc) chega a invocar o toggle do preload, ou se só muda o estado local.
- [ ] R54-Q2-3: No nosso programa, o equivalente é uma definição persistida (ficheiro de config, chave enable_gpu_utilization_indicator.value) lida ao arranque e escrita pelo toggle das definições, separada do canal de dados de performance — como ele faz (config JSON vs IPC get-gpu-perf-info).
- [ ] R54-Q2-4: Significado semântico de message_type 1 vs 3: DESCONHECIDO — nenhum consumidor no binário ou no JS distingue os valores; só o sender genérico 0x18017ef80 os pode emitir (selector 2 → 3, 1 → 2, resto → 1, em 0x18017f031–0x18017f04a) e na prática só emite 2 (5 sítios, todos selector 1); vídeo e áudio escrevem 2 diretamente.
- [ ] R54-Q2-4: O .node publica message_type como propriedade JS (string no offset 126230 do .node, referência em 0x18005cb0c) mas nunca ramifica sobre o valor; 0 ocorrências de 'message_type' em main.js, preload.js e no bundle do renderer; o pré-despacho do Core 0x1800408d0 nunca lê payload+0x18.
- [ ] R54-Q2-4: Resolver por trace em runtime (A16 — observar uma sessão viva e ver se 1/3 alguma vez aparecem e o que a UI faz com eles) ou por documentação pública do esquema de notificações Maxine (nenhuma encontrada até agora).
- [ ] R54-Q3-1: DESCONHECIDO (0%) — a ligação .node AutoFocus (effectId 29) → efeito 4 (AF, preset 1, stage NvMaxine_FACE_TRACK) não foi provada nem refutada: o .node regista AutoFocus com id 29, o Core rejeita 29 no SetObject, o setEffectCombinations (0x12f330) varre ids 2 e 0x14, e a única comparação com 0x1d no Core (0x1e4fcd) é um teste de capacidade de std::string; falta localizar o handler IPC que converte a combinação do .node nas entradas de 0x2c0.
- [ ] R54-Q3-2: DESCONHECIDO (0%) — o consumidor da saída do stage NvMaxine_FACE_TRACK não foi localizado: a string do stage (0x180247780) só aparece nos construtores/builders (0x139a6a, 0x13bca1, 0x13d7cb, 0x13f9a3, 0x13fa63, 0x13fd13, 0x14360f, 0x144de1); falta identificar quem lê a posição/crop da cara e o aplica (candidato: o pipeline do efeito 4 / preset 1, a partir da vtable do FaceTrack e do ctor 0x139a30).
- [ ] R54-Q3-3: PARCIAL (55%) — o Transfer é construído pelo ctor 0x13ba50 e pela factory em 0x13bdcc (vtable NvMaxineTransfer 0x1802477a0; Resize NvMaxine_NPP_RESIZE 0x180247488 embutido em +0x178); o rdx do Setup (0x161f80) é o blob de parâmetros de entrada do stage, passado ao método #2 do Resize (0x15a670) e consumido pelos parsers 0x19d390/0x19d4d0, que dele extraem o índice do dispositivo CUDA e as cudaDeviceProp para +0x140..+0x164; falta o call site do runner do grafo que invoca o Setup via vtable slot +0x10 e o layout campo-a-campo do blob rdx.
- [ ] R54-Q3-4: POR INTEIRO (95%) — 0x19d390 resolve o dispositivo CUDA corrente → índice na tabela (string «cudaGetDevice» em 0x1802507a0; conversor 0x19e9e0 chama cuCtxGetDevice via o slot .data 0x1802d9c08, preenchido por GetProcAddress, e depois 0x1a1a10 + out[0]=[ptr+0x48]); 0x19d4d0 obtém a cudaDeviceProp (0x30C B) para um índice (string «cudaGetDeviceProperties_v2» em 0x180250698; conversor 0x19ead0 via 0x1a19f0 + 0x1aeac0, cópia de 0x30C B de [ptr+0x50]); fingerprint 6/6 dos campos (+0x128 sharedMemPerBlock, +0x140 maxThreadsPerBlock, +0x168 major, +0x16c minor, +0x184 multiProcessorCount, +0x270 maxThreadsPerMultiProcessor) verificado contra a referência pública cudaDeviceProp; os parsers são genéricos (4 chamadores: 0x15a670, 0x15b9c0, 0x16a070, 0x16f19f). Aberto: o significado das constantes de tamanho da família (ex.: 17 para cudaGetDevice, 440 para cudaGetDeviceProperties_v2) — não são comprimentos de string.
- [ ] R54-Q3-4b: CORRECÇÃO em texto (sem número C) — a string de 0x19d390 é «cudaGetDevice» (0x1802507a0), não «cudaSetValidDevices» como registado na R53; verificação directa por objdump -s em 0x180250790–0x1802507d0 e leitura em Python (0x180250790=«cudaSetDevice», 0x1802507a0=«cudaGetDevice», 0x1802507b0=«cudaSetValidDevices…»).
- [ ] R54-Q3-5: PARCIAL (55%) — o campo 21 (entry+0x2a0, proc+0x124, singleton+0x2f50) é um código de modo/qualidade cujo default é «performance»: o dispatch em 0x2f2c1–0x2f2e1 mapeia {2, 21}→«performance» (0x18022bb00) e {4, 19, 23}→«quality» (0x18022bb10), serializado com as chaves «qualityLevel»/«mode» no contexto «CamSuperres»; o campo 0.5f (entry+0x2a4, proc+0x128, singleton+0x2f54) é um float do mesmo struct de parâmetros (copiado em 0x3399d/0x339a7 para o struct entregue a 0x7d800; comparado em 0x64da0 e atribuído em 0x65e8a), mas o seu papel semântico (razão/mistura/limiar) não foi provado; falta a tabela completa do enum e um leitor aritmético do 0.5f.
- [ ] R54-Q3-6: POR INTEIRO (100%) — o 3.º dword do payload de 12 B do SetObject(66) é o modelType: o case 66 do dispatcher (0x9ee9) valida size==0xc via 0x4ae0 e entrega o payload ao apply 0x5b170 (jump-table por id−4: id 66 → byte 23 → 0x5b3d6), que o passa inteiro a 0x60ea0; aí dword[0] é lido como byte enabled (0x60ed6), dword[1] é o multiplier com clamp [2,4] (0x60ef8–0x60f10) e dword[2] é o modelType com clamp >2→1 (0x60f14–0x60f21), ambos guardados no singleton (+0x2f5c/+0x2f60, 0x610e3/0x610ea) — os mesmos clamps do setter 0x152f70 e do item 1575 (modelType 0/1/2).
- [ ] R54-Q3-6b: PARCIAL (corroboração .node) — o .node tem um caminho de flush de 12 B (função 0x57110, jump-table 0x180057c70: kinds 2/8/9/13 → 12 B; wrapper SetObject 0x502e0 com GetProcAddress de «NVMXNCLT_SetObject» em 0x180050388); falta observar directamente no produtor qual o kind da entrada frame-gen e a ordem de escrita dos 3 dwords.
- [ ] R54-Q3-7: POR INTEIRO (90%) — nenhum dos 15 slots da vtable FrameGen (0x180244bb8) lê feature+0x110 nem +0x10c (varredura completa; slots +0x18 0x1527c0 e +0x20 0x150f90 sincronizam o multiplier feature+0x1a8 ↔ entrada+0x2b0; +0x48 0x128680 é um thunk de ajuste de this; +0x50 0x11030 devolve FALSE; +0x68 0xff20 é stub); o caminho vivo usa o Bloco B (+0x1a8/+0x1ac, escritos por 0x151410 a partir de proc+0xe4/+0xe8) e feature+0x1b0 é o índice do sub-frame 0..multiplier−1 (escrito em 0x1516c0, lido em 0x151df9 com a string «FrameIndex» 0x180248850); o Bloco A é escrito por 0x152f70 (que põe +0x108 como booleano derivado, +0x10c=multiplier, +0x110=modelType) e só +0x108 é lido in-Core (0x1286a0, 0x128832/0x128862); o consumidor de +0x110 está fora do Core, na biblioteca Maxine.
- [ ] R54-Q3-7b: CORRECÇÃO em texto (sem número C) — o slot +0x48 0x128680 é um thunk de ajuste de this (add $0x70,%rcx; call 0x11d6f0), não um leitor do Bloco A; as leituras de +0x108 em 0x128832/0x128862 pertencem à função de vídeo 0x1286a0 (0x1286a0–0x128fa1).
- [ ] R54-Q3-8: PARCIAL (50%) — as cinco funções são copy-constructors/operadores de atribuição DISTINTOS, não um só struct: 0x563c0 copia até +0xe8 com ~9 strings SSO (1 chamador, 0x5a736); 0x577a0 copia +0x04..+0x70, ~0x80 B (8+ chamadores em 0x5d900–0x5f400); 0x5d470 copia doubles em +0x8/+0x10 e byte/dword em +0xe8/+0xec (zero chamadores directos); 0x874a0 copia +0x04..+0x60 (chamadores 0x8790d, 0x87920, 0x8cf6c); 0x876c0 copia até +0x128, ~0x130 B (8 chamadores em 0x7f800–0x89500); falta a identidade de classe de cada um — seguir os chamadores até à alocação/vtable do destino.
- [ ] R54-Q4-1: Rich prodid descodificado em 13 de 14 prodids distintos (93%) nos 8 PEs (123 entradas): 147 = IMP/VS2008 SP1 (build 30729, duas tabelas concordam), 151 = Resource900, 255–265 = RES/EXP/IMP/LNK/ASM/C/C++/CIL/CI+/LTC/LT+; builds fixados — 23026 VS2015, 24210 VS2015 UPD3, 27412 pré-16.8, 29804 16.8, 29913/29924/30795 16.9, 30034 16.10 (ressalva 19.28 = 16.9), 30154 16.11, 30143/30146/30147/30148 16.11; não fixados: 25019, 33136, 33140, 34918, 35207, 35215 (era apenas).
- [ ] R54-Q4-1: Prodid 253 (0x00FD) DESCONHECIDO — ausente das tabelas públicas comp_id.txt e bininfo/RichPE KNOWN_PRODUCT_IDS; builds 28518 (14.29) / 35207 (psl 14.44); 5 PEs, 11 usos; o que o resolveria é uma tabela que inclua 0x00FD ou o .obj que gerou o registo.
- [ ] R54-Q4-1: Residual movzbl 7% caracterizado por inteiro ao nível do sítio: 35 listados (25 test / 5 mov / 2 lea / 2 jmp / 1 xor); 304/339 com NOP 0x90 verificado cru; 0/1642 entradas apontam para NOP (leitura do MS Learn refutada para o Core); npad não é alinhamento (mod 16 uniforme), não depende do consumidor, não é por função/CU (4 funções mistas); correlação por variável — campo +0x28 11/11 sem npad, 4 flags globais RIP-relativas 12/12 sem npad, +0xf700 0/46, +0xb18 misto 2/47; 2 thunks fn-NONE de 19 bytes.
- [ ] R54-Q4-1: CORRECÇÃO — contagens npad fora da tabela da R53 erradas: só 1 dos 10 é NOP de 1 byte (0x180e89a7); os outros 9 são nopl/nopw de alinhamento (todos cargas de stack, todos a alinhar a 16 bytes); denominadores correctos 3365 dentro-dos-intervalos e 326 nos gaps (R53: 2648/273); taxa correcta 1/3691 (0,03%); contagens dentro da tabela reproduzem-se exactamente.
- [ ] R54-Q4-1: Regra de emissão do npad pelo compilador (por que os 35 não o levam) NÃO provada a partir do binário — resolveria com .obj (.voltbl por TU), PDB, ou doc MSVC sobre a condição de emissão do npad.
- [ ] R54-Q4-1: npad não é exclusivo do movzbl — na tabela: mov 50/349 (44 cargas, 6 stores), movb 1/31, lock/xchg/movl/movq 0; fora da tabela: mov 80/171362 (0,05%), movb 5/4632 (0,1%).
- [ ] R54-Q4-2: Nome exacto do campo 2 do cabeçalho volátil DESCONHECIDO — nenhuma fonte pública (PE Format spec, winnt.h, LLVM COFF.h, goblin, windows-sys, AsmResolver, PPEE, pesquisa "IMAGE_VOLATILE_METADATA") define a struct nem nomeia os campos; o nome IMAGE_VOLATILE_METADATA não é afirmado; resolveria com winnt.h do SDK, PDB, ou doc Microsoft.
- [ ] R54-Q4-2: Decomposição 2× USHORT favorecida (metades idênticas 0x8002/0x8002 e 0x8003/0x8003, 0x8000|N, N=2 v142/VS2019 → 3 v143/VS2022; flag ULONG no bit baixo implausível) — inferência a ~70%, não provada; nenhuma fonte confirma a divisão.
- [ ] R54-Q4-2: Layout do cabeçalho provado pela aritmética — Size 0x18, AccessTableSize 0x19a8 = 1642×4, InfoTableSize 0x50 = 10×8 (setup.exe 0x98 = 38×4, 0x58 = 11×8); load config Core RVA 0x266a50 Size 312, VolatileMetadataPointer a +0x100 = VA 0x18026f244; correlação toolchain 6/6 (14.29→0x80028002, 14.44→0x80038003).
- [ ] R54-Q4-2: Nenhum código do Core lê o cabeçalho volátil — pesquisa exaustiva só encontra 2 coincidências de dígitos (0x18003e4a7 alvo 0x1802ad708; endereço 0x180226f24); o VA como qword ocorre 1×, no próprio campo do load config; metadado só para loader/emulador.
- [ ] R54-Q4-3: Troço gap4 (R53) [0x19ce30,0x1df4c0), STL shared_ptr, 27 locks — mecanismo (b): blocos de controlo estáticos 0x1802ad760/0x1802ad820 = {ptr,1,1} verificados; xadd em +0x8/+0xc = shareds/refs do layout público do STL (std::atomic<unsigned long>, não volatile); cmpxchg = promoção weak→shared; /volatileMetadata não regista não-volatile independentemente da flag.
- [ ] R54-Q4-3: Troço gap7 (R53) [0x224240,0x224f60), 9 locks — mecanismo (b): mesmos blocos de controlo do gap4 (0x1802ad768/0x1802ad828 = uses dos blocos 0x2ad760/0x2ad820), mesmos xadd +0x8/+0xc; refcounts std::atomic do STL.
- [ ] R54-Q4-3: Troço gap3 (R53) [0x199fa8,0x19aaf0), lazy loader, 20 locks — DESCONHECIDO (a vs b): todos sobre o global 0x1802d5454 (dword 0), incl 10 / decl 10 em 20 thunks (1 lock cada); forma sugere InterlockedIncrement/Decrement sobre LONG simples (b) mas (a) não excluída; resolveria com .obj (.voltbl da TU), flags, ou PDB.
- [ ] R54-Q4-3: Testes estruturais — T1: 0 funções .pdata atravessam fronteira gap↔intervalo (consistente com per-CU, não prova (a)); T2: 0 globais de gap bloqueados por lock dentro da tabela (93 globais in-table, sem sobreposição); 0/1642 entradas fora dos intervalos; nenhum .obj/.pdb no disco.
- [ ] R54-Q4-4: Nome exacto de +0x00 DESCONHECIDO — 17 nomes candidatos procurados em ASCII e UTF-16LE nos 8 PEs, 0 acertos; os acertos de "configured"/"applied" são palavras genéricas de logs; as 50 strings com "ormat" no Core são mensagens de log/erro; nenhum nome inventado (candidatos R51 não adoptados).
- [ ] R54-Q4-4: BackgroundSourceSwap ocorre no OTA utility ×7 (prefixos de log "BackgroundSourceSwap | committed first frame | generation=" etc.) e em mais nenhum PE além do Core (×21); pesquisa web pelo identificador sem qualquer fonte pública.
- [ ] R54-Q4-4: Directórios de debug dos 8 PEs — CodeView RSDS em 6/8 (Core NvBroadcastCore.pdb GUID 62815b39-099a-4325-a9f2-d76832bbec34 age 1; .node, vcam nomes simples; setup/OTA/vad caminhos Jenkins/build internos); psl/libcurl sem CodeView; PDBs internos da NVIDIA, não no Microsoft symbol server, nada descarregado (A8).
- [ ] R54-Q4-4: O que resolveria o nome é o NvBroadcastCore.pdb (GUID 62815b39-099a-4325-a9f2-d76832bbec34, age 1) do symbol store interno da NVIDIA, ou o .obj da TU de BackgroundSourceSwap; semântica mantém-se nos 90% da R53 ("formato configurado pelo caminho explícito").
- [ ] R54-OL-1a: Throttle de log por contador rolante (idioma LOG_EVERY_N do glog), nunca log por frame. Texto completo: "Se o nosso programa registar contadores por frame (frames consumidos, frames descartados, latência), nunca escrever uma linha por frame: usar um par de contadores por sítio de log (total sempre a subir + rolante 0..N−1) e só emitir quando o rolante volta a 1, com o contador TOTAL como carga útil da linha. N=300 (como no original) dá ~1 linha/10 s a 30 fps como efeito secundário — o mecanismo é por contagem, não por tempo, e não usa relógio, thread nem alocação no caminho por frame. Cada sítio de log tem o seu próprio par de contadores (o original tem 8 pares no vcam), com a sua linha e severidade (INFO 0, WARNING 1, ERROR 2). Custo: zero por frame (dois incrementos atómicos + uma comparação)." Fonte: R54-OLHOS.md OL-1a (100%).
- [ ] R54-OL-1b: Bloco de controlo SHM: um dword reservado a zeros em +4, só +8 é vivo. Texto completo: "No bloco de controlo de memória partilhada entre produtor e consumidor, manter o layout do original: +0 = estado do handshake (0→1→2, com cmpxchg/xchg atómicos), +4 = dword RESERVADO, sempre 0, nunca lido nem escrito no caminho quente (no original nenhum código em nenhuma das duas DLLs lhe toca), +8 = contador vivo de frames consumidos (incrementado pelo consumidor uma vez por frame; o produtor pode drená-lo até zero com spin-decrement por cmpxchg, estilo countdown-latch, no teardown/espera). Não reutilizar o +4 para outra coisa sem mudar a versão do protocolo — é território reservado, não campo livre. O que o resolveria no original (nome semântico do +4) só existe em PDB/fonte, que não temos." Fonte: R54-OLHOS.md OL-1b (85% para 'reservado, sempre 0'; nome DESCONHECIDO).
- [ ] R54-OL-2: O setter da sensibilidade é UM ponto de entrada com clamp, chamado a partir do dispatch de config — nunca escrita directa no campo. Texto completo: "No original, o valor vivo da sensibilidade chega ao efeito por DOIS caminhos separados: (1) a struct de config de 0x90 B, construída a partir da tabela do manager (int em +0x3c, float em +0x40) e copiada para os params do manager; (2) o setter virtual (slot 3 da vtable do gaze, 0x13cd00) que aperta o valor [2,6] com −1→3 e o escreve no objecto — mas o sítio exacto dessa chamada virtual NÃO foi encontrado no binário (procura exaustiva: 132 sítios call *0x18, 16 funções com o gaze por lea 0x2668, 32 callees directos e tail-jumps verificados, nenhum é o setter; o ponteiro do gaze é guardado e recarregado por uma lista/closure antes da chamada). No nosso programa: aplicar a sensibilidade por UM setter único com o mesmo clamp (−1→3, <2→2, >6→6) chamado a partir do dispatch de config (UI/ficheiro), e NUNCA escrever directamente no campo do objecto — o campo só muda dentro do setter. O sítio exacto no original fica DESCONHECIDO até descompilação Ghidra (bloqueada por RAM) ou trace em runtime no Windows (A16). Custo: zero por frame (um inteiro de config + uma chamada por mudança)." Fonte: R54-OLHOS.md OL-2 (sítio DESCONHECIDO, 0%; exclusão 100%).
- [ ] R54-OL-3a: DOIS blends, não confundir — o do patch (dentro do modelo) e o do grafo (UM nó terminal que mistura as camadas de saída de todos os efeitos). Texto completo: "O nosso programa tem DOIS blends separados, como no original: (1) o BLEND DO PATCH — o patch de olhos corrigido é composto de volta no frame com transformada inversa (da pose normalizada para o frame original) e feather; este blend vive DENTRO do motor do olhar (no original, dentro do modelo NvAR fechado — o Core não tem nenhum código nem kernel para ele: zero kernels Gaze/Eye/Warp no fatbin, zero 'feather'/'iris' no Core, e a função Setup/Run 0x1672a0 só define parâmetros NvAR). (2) o BLEND DO GRAFO — UM nó terminal 'blend-layer' que mistura as camadas de saída de TODOS os efeitos (no original: Denoising, FACE_TRACK, GazeRedirection, Relighting, GreenScreen, Resize, Transfer, Blur, Vignette, cada um com o seu 'output-layer', e um só 'blend-layer' no fim, construído pela função 0x143190; kernels GPU blendSingleLayerGPU_DarkenAlpha/Multiply e compositeBlendSingleLayer(OverZero)GPU_* no .nv_fatb). No nosso programa: os efeitos produzem cada um a sua camada de saída e UM passo terminal de blend as compõe (modos DarkenAlpha/Multiply como no original), na ordem: camadas por efeito → um só blend final. Custo: um passo de composite por frame sobre as camadas activas." Fonte: R54-OLHOS.md OL-3 (85%).
- [ ] R54-OL-3b: O Core não faz geometria de olhos — a sensibilidade é passada verbatim como U32 ao motor. Texto completo: "A função Setup/Run do gaze (0x1672a0) só define parâmetros NvAR (ModelDir, CUDAStream, UseCudaGraph, Landmarks_Size=68, EyeSizeSensitivity via NvAR_SetU32 em 0x180167e7f–0x180167e94, EnableLookAway) e ponteiros de saída (OutputGazeVector, OutputHeadTranslation, GazeDirection); não há nenhuma constante 256/64, nenhum rect de patch, nenhum código de blend dentro dela. No nosso programa, manter a mesma fronteira: o valor de config (2–6, default 3) viaja verbatim do setter (com clamp) para o motor do olhar, e NENHUMA geometria vive na canalização — a geometria (patch, halo, feather) vive no motor/regenerador, não no código que liga os parâmetros. Custo: zero por frame." Fonte: R54-OLHOS.md OL-3 (100% para a canalização).
- [ ] R54-OL-4a: Geometria do recorte: a sensibilidade NÃO muda os olhos dentro do patch — muda o HALO para fora do rect do patch. Texto completo: "O recorte dos olhos tem o patch e o halo como duas coisas separadas: (1) o PATCH — janela FIXA de proporção 4:1 (256×64 no original), cortada do rosto normalizado pela pose; os olhos ocupam os MESMOS píxeis do patch em todos os valores de sensibilidade s. Construção do rect a partir dos 68 landmarks: w = largura de um olho = |36−39| = |42−45|; centros c_R/c_L = média de 36–41 / 42–47; distância entre centros d ≈ 2w; largura do patch W = 5w (de canto externo 36 a canto externo 45 ≈ 4w, mais 0,5w de cada lado); altura H = W/4 = 1,25w (olho ≈ 0,5w de altura, sobra ≈ 0,375w de margem vertical em cima/em baixo); em píxeis do patch normalizado, w ≈ 51 px. (2) o HALO — a faixa à volta do rect do patch, PARA FORA dele, com a alfa a cair de 1 para 0 ao longo do halo: halo(s) = w × (0,25 + 0,25 × (s − 2)), s de 2 a 6 — 0,25w em s=2 … 1,25w em s=6, 0,50w por defeito em s=3 (≈ 13 px / 26 px / 64 px no patch normalizado). A progressão linear é ESCOLHA NOSSA (o mapeamento exacto da NVIDIA vive dentro do modelo fechado); a estrutura (patch fixo + halo que cresce para fora + default 3 + gama 2–6) é o que o binário e os documentos provam. Afinar o passo por olho em vídeo real quando a fase de protótipo abrir. Custo: zero por frame para o patch; o halo é só mistura de píxeis (ver R54-OL-4b)." Fonte: R54-OLHOS.md OL-4 (85%).
- [ ] R54-OL-4b: Custo do halo por valor de s + guia prático (subir s com ângulo de olhar grande). Texto completo: "Área tocada pelo passo de composição do patch = (W + 2·halo) × (H + 2·halo), com W = 5w e H = 1,25w (w = largura de um olho): s=2 → 1,5× a área do patch; s=3 (default) → 2,2×; s=4 → 2,9×; s=5 → 3,6×; s=6 → 4,5×. Exemplo: frame 640×480 com w ≈ 60 px → patch 300×75 = 22 500 px; em s=3 a composição toca 360×135 = 48 600 px ≈ 16% do frame; em s=6, 450×225 ≈ 33% do frame — sempre só mistura alfa por píxel, sem trabalho de modelo, dentro do orçamento de <33 ms/frame em CPU. Guia prático: a sensibilidade é um controlo de esconder a costura, NÃO de força — subir s quando o ângulo de olhar é grande (a costura vê-se mais porque o patch corrigido difere mais do original), baixar s quando a textura da pele tem de ficar intacta (s alto substitui mais pele pelo output do modelo e pode amaciá-la). Custo: um passo de blend alfa por frame sobre a área indicada." Fonte: R54-OLHOS.md OL-4 (85%; os números são aritmética sobre a regra, não medição NVIDIA).
- [ ] R54-GR-1: **texto exacto da UI para `minimumGpuSeries` ENCONTRADO a 100% — "Requires a {{series}}-series GPU or newer."** (renderer bundle `main.9a096b52.js`, 6.632.460 B): locale `'en'` (`_0x114629`, byte 2961647) e `'en-GB'`/`'enuk'` (`_0x51f25f`, byte 2983104); renderizado: "Requires a 30-series GPU or newer." / "Requires a 40-series GPU or newer.". Consumidor único (bytes 4162082–4162400): effect-input lê `desc['gpuRequirement']['minimumGpuSeries']` (literal, byte 4162265) e, se o efeito não é acessível, chama `t('effect-requires-gpu-series', {'series': valor})` (arg 0x1c68, único uso no bundle); senão `t('effect-not-supported')` = "Effect not supported on this GPU"; o texto é o `tooltipMessage` do controlo desactivado (byte 4164566). **Correcções à R53:** (1) a UI mostra o número nu ("30-series"), sem "RTX" — `"RTX"` ocorre 0× em todo o bundle; (2) o texto NÃO vive no electron `main.js` (191.173 B, tabela `a23_0x572a` re-decodificada em Node, 932 entradas, zero ocorrências das chaves — só o canal IPC `'get-gpu-perf-info'`), vive no renderer bundle. Fecha o residual de 5% do item 1678 (100%).
- [ ] R54-GR-2: **nome exacto de tipo C++ do holder-membro (0x20 B em +0x1858 de `NvMxnCltVideoVirtualDeviceOutputBridge`): DESCONHECIDO — só fonte/PDB.** Busca exaustiva: 293 nomes RTTI únicos no Core (267 `.?AV` + 26 `.?AU`, lista em `R54-GRAFO-rtti.txt`) + 111 no `.node`; varrimento por `bridge/producer/holder/slot/mapped/region/shared/filemap/descriptor/view/fps/timestamp/qpc` devolve só as 5 classes bridge, a base `NvMxnCltOutputBridge` e control blocks `shared_ptr` — nenhum tipo de holder. Tipos de membro não têm RTTI no MSVC. Resolver: PDB `NvBroadcastCore.pdb` (CodeView GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1) ou fonte.
- [ ] R54-GR-3: **nome exacto de tipo C++ da struct do bloco de 40 B (descritor de vista de file-mapping): DESCONHECIDO — só fonte/PDB.** Mesma busca exaustiva (293 + 111 nomes RTTI, zero nomes de vista/descritor/região); strings `mapped_region`/`file_mapping`/`shared_memory_object`/`SharedMemoryProducer`: 0 ocorrências no Core — o bloco não é `boost::interprocess::mapped_region` (16 B vs 40 B) nem nenhum tipo Boost nomeado; struct plana sem vtable, sem RTTI. Só 4 caminhos `.cpp` existem no DLL (mediafile_io ×3, telemetry ×1), nenhum do bridge. Resolver: PDB `NvBroadcastCore.pdb` (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1) ou fonte.
- [ ] R54-OTA-1: instrução exacta que copia o caminho para DllManager+0x1c — FECHADO a 100% (item 1710): `0x10004f0f: mov %eax,(%ebx)` (bytes `89 03`), no copy-assign de string `0x10004eb0`, com `ebx = &DllManager+0x1c`. Cadeia provada no binário: `CNVExtension::InternalLoad` (`0x10187c20`) valida o caminho resolvido (`0x102dd930` em `0x101881e8`), normaliza-o (`0x10072ff0` em `0x10188314` → `0x102da550`, `'/'` → `'\\'`) para a string em `+0x18` do struct local `-0x108(%ebp)`, e chama o setter `0x100ea3d0` em `0x1018832a` (`lea -0xf0(%ebp)` = caminho; `add $0x40,%ecx` em `0x10188327` = `&CNVExtension+0x40`); `0x100ea3d0` faz `EnterCriticalSection(&manager+0x4)`, recusa se `manager+0x20` (HMODULE) já estiver posto (E_FAIL `0x80004005`), e chama `0x10004eb0` em `0x100ea421` com `ecx = &manager+0x1c` (`lea 0x1c(%esi),%ecx` em `0x100ea41e`); `0x10004eb0` partilha a fonte por `0x100067e0` e escreve o novo ponteiro de buffer em `0x10004f0f`. O ramo de cópia profunda (`0x100061a0`) copia caracteres no buffer existente e não escreve ponteiro nenhum. Candidatos da R53 refutados: `0x10016e92` é cópia de elementos de vector de 0x78 B (CNVExtension tem 0xd8 B); `0x100392ab` é o ctor de outra classe (membros `+0x80..+0x9c`, sem ctor de manager). O ctor `0x100ce600` tem a sua própria escrita (`0x100ce65b: mov %eax,(%esi)`, bytes `89 06`), mas só serve managers de pilha (único chamador `0x100ce82c`, alias-v1). No nosso programa (CPU): o caminho da DLL vai para o mesmo offset do gestor, instalado por um setter com a mesma guarda (só antes do Load) e a mesma cópia com refcount. Fonte: R54-OTA.md OTA-1.
- [ ] R54-OTA-2: nome exacto do ficheiro DLL nvvfx + construção do caminho em `0x18011cb30` — ficheiro FECHADO a 100%, construção a 95% (item 1711). O ficheiro é **`NVVideoEffects.dll`** (UTF-16 `"\\NVVideoEffects.dll"` em `0x1802447b8`; `lea` em `0x18011cdb1`, `PathAppendW` em `0x18011cdbc`, IAT `0x1802295c8`). Construção em `0x18011cb30` (função `0x18011cb30–0x18011d08a`): dois buffers de 0x104 wchars zerados por `memset`; Caso 1 — string narrow estática (`0x1802ac400` via `0x180130a30`, `+0x8` via `0x18004cbc0`) convertida por `mbstowcs_s` e passada a `SetDllDirectoryW` (IAT `0x180229280`); Caso 2 — `GetEnvironmentVariableW("NV_VIDEO_EFFECTS_PATH", A, 0x104)`; se `A == "USE_APP_PATH"` (13 wchars) salta para a cauda com `B` vazio (caminho construído = apenas `"\\NVVideoEffects.dll"`, consequência em runtime por determinar); senão `GetEnvironmentVariableW("ProgramFiles", A, 0x104)` + `swprintf(B, 0x104, "%s\\NVIDIA Corporation\\NVIDIA Video Effects\\", A)` + `SetDllDirectoryW(B)`; cauda comum: `wcscpy_s(0x1802c4030, 0x104, B)` (cache do directório) + `PathAppendW(B, "\\NVVideoEffects.dll")` + carregador `0x18011a650(B, 0, 1)` (valida caminho absoluto, `GetFileAttributesW`, `CreateFileW` legível, `LoadLibraryExW(path, NULL, 0)`), devolve o HMODULE para o slot `0x1802c4608`. Carregador gémeo em `0x18011c700` para `"\\NVCVImage.dll"` (`0x180244838`, cache `0x1802c4250`), mesma lógica. O instalador (265 ficheiros, `7za l`) NÃO contém `NVVideoEffects.dll`, `NVCVImage.dll` nem `nvAR` — as DLLs vêm por OTA em runtime. Em aberto: (1) o que preenche a string estática `0x1802ac400+0x8` em runtime (sem outra referência no Core); (2) o desfecho em runtime do ramo `USE_APP_PATH`. CORRECÇÃO à R53: as VAs das strings ASCII de log estavam 0x1400 abaixo — valores correctos `0x180244670`/`0x1802446b8`/`0x180244650`/`0x1802447f0`/`0x180244828` (eram fileoffs, não VAs; as strings são ASCII, não UTF-16). No nosso programa (CPU): o resolvedor de erros vive no módulo de efeitos (`NVVideoEffects.dll`), carregado pelo mesmo esquema (directório → `SetDllDirectoryW` → caminho completo → `LoadLibraryExW`); o Core expõe só o thunk. Fonte: R54-OTA.md OTA-2.
- [ ] R54-OTA-3: nome de `0xffffe2b1` (−7503) continua DESCONHECIDO, 0% (item 1392). Negativo re-verificado 2026-12-07 com duas buscas públicas novas (`"0xffffe2b1" OR "FFFFE2B1"` e `NvCV_Status enum values NVCV_ERR_ nvCV.h`): nenhuma fonte pública nomeia o código; os docs Maxine VFX/AR de Return Codes listam ~40 nomes `NVCV_ERR_*` sem valores numéricos (só `NVCV_SUCCESS = 0` é explícito) e nenhum header público com valores foi encontrado. O enum público não pode produzir −7503 por numeração sequencial (1–40), por isso nenhum nome pode ser inferido — adivinhar `NVCV_ERR_GENERAL` pela descrição seria invenção. Caracterização 100% inalterada (erro genérico interno do Core, 18 ocorrências, família `0xFFFFE2xx` só no Core). Novo (R54-OTA-2): o resolvedor vive em `NVVideoEffects.dll`, e provou-se que essa DLL não está no instalador (`7za l`, 265 ficheiros, 0 ocorrências) nem no payload extraído — só existe numa instalação Windows viva, obtida por OTA. O que resolveria: (1) a DLL `NVVideoEffects.dll` de uma instalação Windows viva + (2) chamada em runtime a `NvCV_GetErrorStringFromCode(−7503)` no Windows (A16, fim da fila), ou o header interno. Fonte: R54-OTA.md OTA-3 (itens 1392/1684, 0%/100%).
- [ ] R54-PQ-L15: fast-path {24, 38, 61} é a máscara 0x2000004001000000 testada antes do gate de inicializado nos dois lados (Core 0x9ab0 em 0x9ad8–0x9aeb; .node 0x502e0 em 0x5030f–0x50322); chave 24 é stub no-op (0xfec0, xor eax,eax; ret) emitido pelo worker 0x57110 op 1; chave 38 devolve sempre TRUE (0x31770, mov $0x1,%al; ret) com o ramo −9069 morto; chave 61 é só log "Received Crash event from UI" (código 0x1005); as três saltam a validação porque os callees são inertes; nomes nominais de 24/38 por determinar (PARCIAL 85%).
- [ ] R54-PQ-L16: parâmetro nomeado por callee do dispatcher nos 33 casos + default: 4 MicDenoise, 5 MicEchocan, 6 SpkrDenoise, 0x22 SpkrEchocan (bool enable + float strength, flags effect+0x2f64/0x2f65/0x2f69/0x2f6a); 8 CamEyecontact {enable +0, lookaway +1}; 0x21 CamBkgblur {enable +0, perf_mode +1, strength +4}; 0x1c CamBkgreplace (struct 0x38 B); 0x1d CamAutoframe {enable +0, strength +4, default 1.0}; 0x2f CamVignette {enable +0, strength +4, faceTracking +8}; 0x41 CamVSR {enable +0, input +4, output +8, mode +0x1c, strength +0x34}; 0x42 CamFrameGen {enable +0, multiplier +4, modelType +8}; 0x2d MicStudiovoice {micProfile +0}; 0x28 CamRelighting e 0x33 CamVirtualdesklight (struct 0x58 B: bg-mode, env map, src image, rotation angle, vertical fov, specular strength, foreground_intensity, unknowns); 0x24 Set Camera Device (UUID da câmara); 0x23 Selecting Mic e 0x25 Selecting Speaker (nome/UUID); 0x32 Invoke Camera Property Pages (string); 0x3b Batch VSR output bridge commit; 0x3c Perf event (2 strings); 0x40 Click, 0x56 GpuPerfInfo, 0x57 StreamDeckEvent (telemetria, ver próxima entrada); 0x49 Start audio dump e 0x4a Stop audio dump; 0x4b ProcessMediaFile; 0x4d StopProcessMediaFile; 0x50 CreatePreview, 0x51 ControlPreview, 0x52 DestroyPreview; 24/38/61 fast-path (ver PQ-L15); helper de apply 0x5a640(effect, timestamp, params, name) e helper de telemetria 0x41b30 (POR INTEIRO 95%).
- [ ] R54-PQ-L16-TELEM: chaves 0x23/0x25/0x40/0x56/0x57 constroem std::function<void(ITelemetry*)> e passam-nas a 0x41b30; vtable ITelemetry em 0x18023fa90: slot 14 → Click (0xf4ae0), slot 25 → MicSelectionChanged micName (0xfb4f0), slot 27 → SpeakerSelectionChanged speakerName (0xff620), slot 29 → GpuPerfInfo gpuVramConsumption/Average/gpuLoad/gpuPowerConsumption/gpuPstate/cpuLoad/cpuRamConsumption (0xf8520), slot 45 → StreamDeckEvent EventType/ReturnValue/DeviceType (0x101380); lambdas RTTI: 0x23 lambda_3e1c1875a497ff188fc62ec097fe91f3, 0x25 lambda_8048141068be211add3a5ebc8b62cedf, 0x40 lambda_f09a7c17e79d0833f450fb091a24d181 (3 strings, só a 1.ª é encaminhada ao slot 14 com "undefined"), 0x56 lambda_b586377c21ba113ab2ada4e65fa4cff0, 0x57 lambda_96e43a61d9e158adfb8ae6397dd69e98.
- [ ] R54-PQ-L17: 0x52c50 é void nlohmann::detail::parser<BasicJsonType, InputAdapterType>::parse(const bool strict, BasicJsonType& result) — provado pelo prólogo (this/strict/result), pelos dois ramos (callback via 0x1df10+0x1b2d0; dom via 0x52f25+0x1c230) e pelo erro 101; ambos os chamadores passam strict=true (0x19b60d, 0x49da3); sax_parse/accept excluídos (devolvem bool / recebem SAX*); refs https://json.nlohmann.me/api/basic_json/sax_parse/ e blames GitLab ETSI/Kratos do json.hpp; lateral: Core usa nlohmann/json v3.11.2 (RTTI json_abi_v3_11_2@nlohmann) (POR INTEIRO 100%).
- [ ] R54-PQ-L18: 0x49570 é UpdateTelemetryEndpoint — busca os endpoints de telemetria em https://localized-config-api.gx.nvidia.com/v1?product=Maxine&project=Localized-Config-Maxine via curl, faz parse do JSON (cópia embutida de 0x19b530 em 0x49cbb) e aplica eventsUrl/feedbacksUrl/feedbackAttachmentsUrl; logs "Telemetry endpoints set successfully"/"could not be set" e "Missing eventsUrl"/"Missing feedbacksUrl"/"Mising feedbackAttachmentsUrl" [sic]; único chamador 0x35433 na função de inicialização da telemetria (logs "Telemetry initialization aborted" e "Requested telemetry consent ... never reached the SDK"); devolve void (POR INTEIRO 100%).
- [ ] R54-PQ-L19-MAPA: existe um mapa estático GUID→string no .node (std::map em BSS 0x15ece8, 51 pares, construído por 0x1c590 via ctor por intervalo 0x6aca0, exposto como getStringCorrespondingGUID com callback 0x5eb90 e lookup 0x70730, fallback "INVALID_GUID" em 0x127f88); os dois GUIDs livePortrait estão no mapa mas mapeiam para outros GUIDs (cc3c559e→f1eab136, 25106f80→9ae8d013), nunca para "livePortrait" (a string não existe no .node nem no Core); os 51 pares foram reconstruídos na íntegra (29 GUID→GUID + 22 GUID→nome, com os pares 48/50 por determinar); quem chama o construtor 0x1c590 é DESCONHECIDO (sem chamada directa; o qword só ocorre na tabela CFG em file 0x1072c0) (POR INTEIRO 90%).
- [ ] R54-PQ-L19-CATCH: o .node TEM excepções C++ — varrimento do .pdata (2.560 entradas): 852 funções com handler EH/UH em 6 handlers distintos (0xcf7f8×336, 0xd0948×304, 0xcf77c×131, 0xd193c×79, 0xfeb40×1, 0xfebc8×1), 1.384 sem handler, 309 chained, 15 unwind inválidos; todas as funções dos GUIDs têm handler (0x1c590, 0x5eb90, 0x67fb0, 0x502e0, 0x57110, 0x4e0b0 → 0xcf7f8 flags 0x3; 0x6aca0 → 0xd0948 flags 0x2; só 0x70730 não tem); FuncInfo genuíno com magic 0x19930522 na função 0xdf4d0 (handler 0xfebc8); sem import de __CxxFrameHandler3/__C_specific_handler (CRT ligado estaticamente); ao contrário do Core (0 funclets, R53); o catch do host (Electron/Node) não foi inspeccionado (POR INTEIRO 100% no .node; host por determinar).
- [ ] R54-RG-1: IDs órfãos `0x400000` (idx 6), `0x80000` (idx 16), `0x100000` (idx 22), `0x1000000` (idx 23), `0x200000` (idx 24) continuam **DESCONHECIDOS** — negativo agora estrutural em três tabelas fechadas: pool de literais de nomes do Core (16, R53), mapa GUID→nome do `.node` (22 anexos, 17 nomes de efeitos, nenhum órfão — inicializador `0x1c590`, 4.455 `std::string::assign`, 999 strings distintas), e `references/effects.md` distribuído no instalador (15 effectIds públicos, nenhum órfão); RTTI do Core (27 nomes, 14 classes `NvMaxine*`) sem classe para órfãos; listagem do instalador (224 ficheiros) com 0 `.pdb`; só fonte/PDB ou config do servidor os resolvem.
- [ ] R54-RG-1: Mapa GUID→nome do `.node` descodificado por inteiro (inicializador `0x1c590` + ctors `0x18006dbb0`/`0x18006dc50`/`0x18006dcc0`): `eaf973f3`→`backgroundblur`, `bc2fd7f2`→`eyeContact`, `a37a2b9f`→`bgReplacement`, `601b8a96`→`backgroundremove`, `4fb8b89b`→`AutoFocus`, `ff4f5c62`→`vignette`, `90993c60`→`microphoneNoiseRemoval`, `d98d7c4f`→`microphoneEchoCancellation`, `4c33fc94`→`speakerNoiseRemoval`, `f1c8e600`→`speakerEchoCancellation`, `75648769`→`relighting`, `d0b5d3d1`→`studioVoice`, `259613e0`→`videoDenoise`, `33f77443`→`virtualDeskLight`, `a1b2c3d4`→`videoSuperResolution`, `b2c3d4e5`→`videoFrameGeneration`, `afa6900a`→`3dvcMagicMirror`, `6a4332da`→`badges`, `29827972`→`VideoPage`, `a6fe63e7`→`AudioPage`, `b0d234da`→`AboutPage`, `35e111f7`→`show_filebrowser`; 58 pares GUID→GUID reproduzem as entradas chave→valor da config distribuída; a semântica do aninhamento para além dos pares conferidos com a config NÃO está estabelecida.
- [ ] R54-RG-1: Slot `0x800` ganha o nome longo `3dvcMagicMirror` — literal único `.node` `.rdata` RVA `0x126860`, construído em par com o GUID `afa6900a-dd99-45ab-9616-2a0d856ee092` no ctor `0x18006dc50` (chamado 1× em `0x1d866`); o GUID não está na config distribuída nem no asar (chave do lado do servidor/código); 0x800 NÃO é um dos 5 órfãos — o inventário de nomes fica: 16 do registo + ASL (0x400) + 3DVC/MagicMirror (0x800) = 18 slots com nome, 5 órfãos sem nome.
- [ ] R54-RG-1: `videoSuperResolution` e `videoFrameGeneration` mapeiam para GUIDs PLACEHOLDER — `a1b2c3d4-e5f6-7890-abcd-ef1234567890` e `b2c3d4e5-f6a7-8901-bcde-f23456789012`, via os 3 únicos sítios de chamada do ctor de par `0x18006dbb0` (`0x1d83e`, `0x1d859`, `0x1d881`, todos em `0x1c590`); os mesmos GUIDs são os valores em `MaxineClientEffect/7d49b8cd-…` e `/c3d4e5f6-…` da config distribuída (ambos com `badges: [beta]`); os GUIDs reais, se existirem, só vêm do servidor em runtime (A16).
- [ ] R54-RG-1: Varrimento de imediatos exactos em 4 binários novos — `NvBroadcastInstallerOTAUtility.exe` 17 hits, `setup.exe` 25 hits, vcam x86 2 hits, `nvrtxaudcap64v.dll` 1 hit — todos classificados como não-efeitos: bit quiet-NaN IEEE-754 (`or $0x400000` ×12 no OTAUtility após `cmp $0x7f800000`/`$0x7fc00000`), constantes de tamanho (1 MB/16 MB/512 KB/2 MB) e palavras de flags do instalador; nenhum ID de efeito, nenhum nome associado.
- [ ] R54-RG-1: `super_config_helper.json` (35.065 B, 124 entradas) e config global descodificada re-lidas — `MaxineClientEffect` com 17 entradas GUID→`{value: GUID}`, `effect_processor_type` com as 16 chaves conhecidas todas `"local"`, `maxine_effect_capping` 10/10/20; nenhuma palavra-chave nem entrada para os órfãos; os 24 prefixos GUID da config aparecem 1× cada no `.node` e 0× no Core e no vcam x64 (o mapa GUID→nome vive só no `.node`).
- [ ] R54-RG-2: GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` fica **DESCONHECIDO** — negativo alargado: o literal existe agora num 3.º binário, a vcam x86 (`.rdata` RVA `0x47268`, ficheiro `0x45a68`, vizinhos só strings de log do consumidor SHM, incluindo a chave `'8257aa14f57b434a6b2a98c'`, sem nome simbólico); forma binária LE 0× em todos os binários; 0× na árvore `skills/`, nas configs descodificadas, em `NvBroadcastInstallerOTAUtility.exe` e `setup.exe`; 3.ª pesquisa web (2026-12-07) com 0 resultados relevantes; só fonte/PDB o resolve.
- [ ] R54-RG-3: Ordem IKsPropertySet **Set(3)/Get(4)/QuerySupported(5)** mantém-se a 100% (vtable do vcam R52 + exemplo Microsoft + declaração do sample VidCap no cap. 25 Pearson, pp. 25-16–25-18); texto literal de `ksproxy.h`/`ks.h` **NÃO recuperado** — 3 pesquisas + 2 páginas abertas nesta ronda (Learn + índice DirectShow do windows-rs, onde `IKsPropertySet` não consta — vive no módulo `KernelStreaming`, cuja página do trait não foi alcançada por não haver URL verbatim e nenhuma ter sido adivinhada); a Microsoft não publica o header como fonte navegável e as cópias em projectos abertos são GPL/LGPL/AGPL (excluídas por A8); falta ler `ksproxy.h` de um Windows SDK instalado numa máquina Windows.
- [ ] R54-SINT-1 (síntese) — [ARQUITECTURA] O dispatcher SetObject está completo: 33 casos + default, todos com o parâmetro nomeado (efeito + campos do payload) — PQ-L15 (fast-path {24,38,61} inertes) + PQ-L16 (tabela de casos); as chaves 0x23/0x25/0x40/0x56/0x57 são callbacks de telemetria, não parâmetros de efeito. No nosso programa, o nosso dispatcher tem os 33 casos nomeados e o fast-path inerte separado dos casos de efeito. Fonte: síntese R54 (PQ-L15 + PQ-L16, itens 1724/1715).
- [ ] R54-SINT-2 (síntese) — [ARQUITECTURA] O mapa GUID→nome do `.node` (51 pares: 29 GUID→GUID + 22 GUID→nome) é a tabela canónica de nomes do lado `.node` — `getStringCorrespondingGUID` com fallback `"INVALID_GUID"`; os dois GUIDs livePortrait mapeiam para outros GUIDs, nunca para `'livePortrait'`; os GUIDs de VSR/VFG são placeholders (`a1b2c3d4-…`, `b2c3d4e5-…`). No nosso programa, o nosso mapa GUID→nome tem o mesmo fallback para GUIDs desconhecidos e os placeholders marcados como tal. Fonte: síntese R54 (PQ-L19 + RG-1, itens 1726/1632).
- [ ] R55-KE-1 — [FORMATOS] NVDEC — nomes dos campos AV1 de CUVIDEOFORMAT em +0x40/+0x44 continuam DESCONHECIDOS: o repo FFmpeg/nv-codec-headers existe (master, commit f2053071, SDK 13.1.15, dir include/ffnvcodec) mas a árvore dá 404 e a API 403; o espelho nvdec.rs continua nos 64 B; a terminologia da especificação AV1 (max_frame_width/max_frame_height, confirmada pelo Chromium/libgav1) corrobora a semântica mas não é o nome do campo no header C. Semântica 100% (R54). Fonte: R55-KE.md KE-1 (item 1700).
- [ ] R55-KE-2 — [ARQUITECTURA] −9114 e −7600 são de enums diferentes (nomes ainda DESCONHECIDOS): −9114 pertence ao bloco denso 0xFFFFDC62–0xFFFFDC73 (−9122..−9105, 17 valores distintos, 86 ocorrências, grosso na região MDFLIO/descodificador) — terceiro produtor em 0xd6e8b (fn 0xd6a60), com o vizinho −9109 (0xDC6B) no mesmo campo de erro; −7600 pertence à família interna 0xFFFFE2xx do Core (24 ocorrências, quase todas retornos por omissão), a mesma de 0xffffe2b1. O tradutor 0xc0650 faz a ponte 801 → −9114, resto → −7600. Fonte: R55-KE.md KE-2.
- [ ] R55-KE-3 — [ARQUITECTURA] Comportamento em tempo real continua DESCONHECIDO (A16): nada executado; só um trace em runtime no Windows com GPU resolve o efeito vivo das políticas (dimensões máximas AV1, throws 801 e a tradução −9114/−7600, códigos −9109/−9114 em 0xd6a60). Fonte: R55-KE.md KE-3 (item 1716).
- [ ] R55-Q1-1a: produtor último de modo+0x10 — POR INTEIRO (100%): a tabela final (effect+0x3020, entradas de 0x50 B) é construída por 0x68530 a partir do vector de 0x701b0 (entradas de 0x60 B, modos de 16 B {w,h,X,Y}); o loop de conversão em 0x689a0–0x68a63 copia os 4 dwords e escreve 0 constante em modo+0x10 e modo+0x14 (0x68a29/0x68a3b, rbx=0); nenhum outro escritor da tabela existe (ctor zero, cleanup NULL, 0x68530); o teste de elegibilidade do dispatcher (modo+0x10 == 0) passa sempre — o campo é um slot a zero sintetizado na conversão, sem produtor a montante.
- [ ] R55-Q1-1b: CORRECÇÃO à R54-Q1-1 — a contagem em 0x68530 é (fim−início)/0x60 (magia 0x2aaaaaaaaaaaaaab com sar $0x4 = divisão por 96), não /0x50; as entradas devolvidas por 0x701b0 são de 0x60 B ({dword, wstring, wstring, vector<modo16>}), não de 0x50 B; as entradas da tabela final são de 0x50 B (alloc count×0x50, dest stride index×0x50), com o array de modos em +0x40 e a contagem em +0x48 — esses dois últimos pontos da R54 mantêm-se.
- [ ] R55-Q1-1c: construção do payload 0x50 B do caso 0x24 — PARCIAL (95%): o .node constrói-o no worker 0x57110, kind 7 da jump-table 0x180057c38 → bloco 0x5788a; layout: +0x00 dword (entrada+0xe4), +0x04 zero, +0x08 {size,ptr} string da entrada+0x108, +0x18 {size,ptr} string do cliente+0xe8, +0x28 {w,h,X,Y} do cliente+0x128, +0x38 double do cliente+0x138, +0x40 16 B a zero; envio por 0x502e0 com key 0x24 e size 0x50; no Core, o match é por nome (tamanhos em +0x18, memcmp dos ptrs em +0x20, VCRUNTIME140.dll:memcmp via thunk 0x1df11a) e o double +0x38 == 0.0 escolhe o ramo directo; os nomes semânticos de entrada+0xe4 / cliente+0xe8/+0x128/+0x138 e o porquê da divisão de +0x30 por 2 ficam por resolver.
- [ ] R55-Q1-1d: CORRECÇÃO à leitura inicial desta rodada — os 16 B em payload+0x08/+0x18 NÃO são GUIDs binários nem texto truncado: são os pares {size, ptr} devolvidos pelo helper 0x456a0 (detach de std::string, que repõe a origem a vazia); 0x3fd60 é só a cópia de std::string.
- [ ] R55-Q1-2: semântica do byte lista+0x28 — DESCONHECIDO (0%): negativo novo — a string "[AUDAPI] " (assinatura da lista) ocorre 0× fora do Core em todos os módulos extraídos; o tipo-lista vive só no Core; só o PDB/header nomearia o campo.
- [ ] R55-Q1-3: tipo do elemento de lista+0x68 — DESCONHECIDO (0%): dtor 0x23b40 relido (liberta +0x90 e +0x68, destrói mapa +0xa8 e wstring +0x30) — confirma a estrutura, não o tipo; só o PDB/header o nomearia.
- [ ] R55-Q1-4: reconciliação dos thunks jmp 0x23b40 com manager+0xb08 (C610) — POR INTEIRO (100%): os 5 thunks (0x2251b0, 0x225377, 0x225467, 0x225767, 0x22579b) têm 0 referências no ficheiro (qword LE64) e 0 na desassemblagem (só o próprio rótulo) — estão mortos nesta build; a inferência "manager+0x88" da R53 está refutada (o rdx de 0x2251b0 não é o manager); a família prova só que o tipo-lista é membro de várias classes em offsets diferentes; manager+0xb08 mantém-se (ctor 0x1f0a0). C610 FECHADA.
- [ ] R55-Q2-1: "Item 1559 estreitado: os tipos 4/11/15 existem no protocolo (ramos de consumo no .node com layouts de payload conhecidos — tipo 4: 0x38 B {severity, error_code, 2 strings}; tipo 11: 0x18 B {severity, string}; tipo 15: 0x20 B {message, message_size, status, message_type, message_duration}) mas nenhum produtor existe no Core nem no instalador (sem DLLs de efeito; só OTA). No nosso programa, o dispatcher de notificações deve validar o domínio 1–26 excepto 19/20/21 (erro 0xfffff05e no Core) e o consumidor deve tolerar tipos sem produtor local."
- [ ] R55-Q2-2a: "Canal indirecto do wrapper 0x3fdf0 mapeado: guardado em obj+0xbc48 por 0x88820, consumido por 0x7a7d0 (camada de efeito Maxine) e registado em mais 3 sítios (0x7d800, 0x175b90, struct em 0x33663); o tipo é o 1.º argumento e é decidido pelo consumidor, não pelo registo. No nosso programa, registar um callback não fixa o tipo — o tipo viaja como argumento do callback."
- [ ] R55-Q2-2b: "Cadeia 0x3d0d0→0x32a20 mapeada: triplo {+0xfbf0,+0xfbf8,+0xfc00} seleccionado por 3 booleanos (setter 0x45790, sem .pdata); +0xfbf0 = 0x32a20 ou 0x3d0d0; a cauda de 0x3d0d0 reencaminha para +0xfbf0 preservando o 5.º argumento (tipo); o trampolim 0x4aa40 (manager+0xad8) é invocado de fora do Core; +0xf572 escolhe entre 0x72930 e o triplo. No nosso programa, uma cadeia de notificações deve preservar o tipo ao reencaminhar."
- [ ] R55-Q2-3: "Item 1717 FECHADO: a checkbox do indicador GPU não chama o toggle do preload — handleGPUIndicatorToggle só faz log + localStorage['SHOW_GPU_INDICATOR'] + setShowGPUUtilizationIndicator (Redux) + telemetria; o restauro no arranque lê o localStorage; toggleGPUUtilizationIndicator/getGPUUtilizationIndicatorEnabled são código morto nesta build. No nosso programa, um toggle de UI deve persistir no mesmo sítio onde é lido no arranque — nunca assumir que a função exposta é a usada."
- [ ] R55-Q2-4: "message_type 1 vs 3 (item 1648) continua DESCONHECIDO: nenhum consumidor JS do campo foi encontrado (renderer/main.js/preload), e nenhum sítio do Core produz o payload de mensagem com valores atribuíveis (os envios de 0x20 B são de tipo 7 e 8). Só runtime no Windows resolve — A16."
- [ ] R55-Q2-5a: "Payload de tipo 5 verificado Core ↔ .node: 16 B {state_type (3 em 0x38940, 2 em 0x38ba0), 1, previous, current}; o .node aceita state_type 1/2/3. No nosso programa, uma notificação de mudança de estado leva {state_type, previous, current} e o consumidor valida o state_type."
- [ ] R55-Q2-5b: "Payload de tipo 14 verificado Core ↔ .node: 16 B, dois sítios em 0x39f20 — VSR (erro 0xffffe2a4, 'requires an Ampere or newer GPU') e Frame Generation (erro 0xffffe2a5, 'requires Ada or newer'); o .node lê {type, effect} nos primeiros 8 B. No nosso programa, uma falha por GPU insuficiente notifica {type, effect} com o código de erro correspondente."
- [ ] R55-Q3-1: AutoFocus (effectId 29 no `.node`) → efeito 4: continua DESCONHECIDO; todas as ocorrências de 29 no `.node` provadas não ser effectIds; o caminho de aplicação drena uma fila pré-construída (`0x12f220` → `0x12f330`), por isso a tradução 29→4 é a montante — no sítio que enche a fila ou no construtor `.node` `0x51ca0`. Resolver: seguir os chamadores de `0x12f220` (`0x115557`, `0x12b34f`, `0x12e67b`) ou ler `0x51ca0`.
- [ ] R55-Q3-2: Saída do FACE_TRACK: o Run (`0x160ed0`) suaviza/grampeia o rect (x/y/w/h em +0x838..+0x844, factor +0x850, contador +0x828) e `0x161b00` guarda os floats normalizados num unordered_map em obj+0x7e8 — esse mapa é o ponto de passagem. O consumidor (leitor do mapa / próximo stage do preset 1) continua por identificar. Resolver: seguir os leitores de FaceTrack+0x7e8.
- [ ] R55-Q3-3: Setup do Transfer = slot +0x10 da vtable (`0x161f80`); o blob rdx é opaco e passado por ponteiro (guardado em Transfer+0x18 e Resize+0x18/+0x140), entregue como 5.º argumento ao trampolim de log `0x11d9d0` no Run do Resize; os parsers `0x19d390`/`0x19d4d0` resolvem o dispositivo CUDA por fora e não lêem o blob. O runner que chama o Setup e o layout dos campos do blob continuam por localizar (514 `call *0x10(%r…)` no Core). Resolver: PDB/cabeçalho, ou o produtor do blob a montante do Setup.
- [ ] R55-Q3-4: Constantes de tamanho dos parsers: a constante (ex.: 17 para `cudaGetDevice`) é guardada como qword em descritor+0x17 E passada como 3.º argumento (ecx) ao método virtual +0x8 do loader em [singleton+0x98] — é um campo do descritor, consumido pelo registo/resolução do loader, não pela chamada CUDA. NÃO é o comprimento da string (13 vs 17; 27 vs 440). O significado (índice / versão / id / tamanho de bloco) continua aberto. Resolver: a vtable em [singleton+0x98] e o uso do ecx no método +0x8.
- [ ] R55-Q3-5: Tabela do enum do campo 21 POR INTEIRO: o campo é o `QualityLevel` do VSR do SDK Maxine (BICUBIC=0, LOW=1, MEDIUM=2, HIGH=3, ULTRA=4, DENOISE 8–11, DEBLUR 12–15, HIGHBITRATE 16–19, STREAMING_MEDIUM=21, STREAMING_ULTRA=23; reservados 5–7, 20, 22) — confirmado por um segundo sítio de dispatch (`0x3b379`) com o mesmo mapeamento {2,21}→"performance" / {4,19,23}→"quality"; o valor por omissão 21 é STREAMING_MEDIUM (modo streaming/webcam). O 0.5f é a strength do VSR ([0.0, 1.0], omissão 0.5 no Broadcast): nunca usado em aritmética no Core (só 4 referências — init, cópia, operator==, operator=), consumido pelo efeito Maxine. Referência: NVIDIA Maxine VFX Python Bindings, `nvvfx.VideoSuperRes` (docs.nvidia.com/maxine/vfx-python/latest/api.html).
- [ ] R55-Q3-6: Identidade das 5 funções de cópia: estrutura estreitada — `0x874a0`/`0x876c0` são copy-ctors de elementos de stride 0x268 B com sub-structs em +0x8 e +0x138 (0x60 B no caso de `0x874a0`, via `0x878f0`; 0x130 B no caso de `0x876c0`, via o loop `0x7f800`); `0x577a0` é chamado em pares a partir de 0x5d900–0x5f400; `0x5d470` não tem chamadores (morto); `0x563c0` é um helper de clonagem de parâmetros (chamador único `0x5a736`). Os nomes das classes continuam por provar — só PDB/cabeçalho.
- [ ] R55-Q4-1a: Prodid 253 (0x00FD) continua DESCONHECIDO como nome — 0 ocorrências no `comp_id.txt` actual (4722 linhas) e ausente de RichPE `KNOWN_PRODUCT_IDS` (salta 252→255) e da bininfo; estreitado ao bloco da família 1400 (253–259) imediatamente antes de CVTPGD (254); inferência estrutural (não facto): AliasObj1400 ou Resource1400, ~60%, por analogia com as famílias 900/1000/1100/1200. CORRECÇÃO à R54: 254 = CVTPGD **está** atestado em `comp_id.txt` (`00fe0000`/`00fe0001 [---] CVTPGD`) — a R54 errou ao dizer que 254 estava ausente dessa tabela. Resolver: tabela com 0x00FD ou o `.obj`.
- [ ] R55-Q4-1b: Regra de emissão do npad estreitada até ao limite do binário: alinhamento do endereço do acesso EXCLUÍDO (mod 16/8/4 uniforme nos dois grupos); discriminador é a variável — +0x28 0/11 com npad (só `movzbl`), 4 globais de guarda 0/12, 1 global (0x2c49f0) 2/2, +0xb18 misto 45/4 na mesma função (2 `movzbl` + 2 `xchg` sem npad); npad segue cargas `volatile` e nunca RMW atómicos (`lock` 0/682, `xchg` 0/236); referência pública MS Learn `/volatile` (propagação à struct; perda de efeito por tamanho). O discriminador final (declaração `volatile` na fonte) só se resolve com `.obj` (`.voltbl`), PDB ou doc MSVC.
- [ ] R55-Q4-2: Nome exacto do campo 2 do cabeçalho volátil DESCONHECIDO — nova negativa: o `COFF.h` actual do LLVM (main, 1676 linhas) tem 0 ocorrências de "Volatile"; nenhuma fonte pública define a struct; decomposição 2× USHORT mantida a ~70%; resolveria com winnt.h do SDK, PDB (`NvBroadcastCore.pdb`, GUID `62815b39-099a-4325-a9f2-d76832bbec34`, age 1) ou doc Microsoft.
- [ ] R55-Q4-3: Troço gap3 (R53) [0x199fa8,0x19aaf0), lazy loader, 20 locks — mecanismo (b) FECHADO: 10 pares (incl 40 B + decl 18 B) à volta de 10 workers de 135 B (ex.: `0x19a220`: `Sleep(100)` até 10×, flag em `0x2d54b8+índice`, ponteiro em `0x2d5498+índice*8`, inicializador `0x199fd0`); o contador `0x1802d5454` só é referenciado pelas 20 instruções `lock incl`/`lock decl` (0 cargas/stores simples em todo o Core); os 8 chamadores estão todos em intervalos com metadado; `InterlockedIncrement`/`Decrement` (RMW atómico) nunca é registado pelo `/volatileMetadata`, independentemente das flags da TU — (a) excluída para estes locks. Os 56 locks ficam todos explicados: gap4 (27) + gap7 (9) + gap3 (20) = (b).
- [ ] R55-Q4-4: Nome exacto de +0x00 DESCONHECIDO — nova negativa: a struct não é a `NvCVImage` pública do SDK Maxine (que não tem flag inicial nem fps); pesquisa R54 de 17 candidatos nos 8 PEs mantém-se com 0 acertos; resolver: `NvBroadcastCore.pdb` (GUID `62815b39-099a-4325-a9f2-d76832bbec34`, age 1) ou o `.obj` da TU de `BackgroundSourceSwap`; nenhum nome inventado.
- [ ] R55-OL-1: O bloco de controlo SHM é o canal 3 do "Output Bridge Shared Memory" — o campo +4 continua sem nome. Texto completo: "O bloco de controlo de memória partilhada entre produtor e consumidor é o canal 3 do 'Output Bridge Shared Memory' (strings provadas nas duas DLLs: Produtores 1/2/3 no Core, Consumidores 1/2/3 no vcam, cada um com verificação de tamanho e nullptr; o canal 3 é o controlo, de 12 B — os canais 1/2 são dados, com dtsz/vdtsz). Layout: +0 = estado do handshake (0→1→2, cmpxchg/xchg), +4 = dword RESERVADO, sempre 0, nunca lido nem escrito (nome semântico DESCONHECIDO — nenhuma string o nomeia e nenhum código lhe toca), +8 = contador vivo de frames consumidos (incrementado pelo consumidor uma vez por frame; o produtor pode drená-lo até zero com spin-decrement por cmpxchg, estilo countdown-latch). Não reutilizar o +4 para outra coisa sem mudar a versão do protocolo. O que o resolveria (nome do +4) só existe em PDB/fonte, que não temos." Fonte: R55-OLHOS.md OL-1 (componente 100%; 'reservado, sempre 0' 85%; nome DESCONHECIDO).
- [ ] R55-OL-2: O setter da sensibilidade continua sem sítio de chamada no binário — exclusão sistemática nova. Texto completo: "No original, o setter virtual da sensibilidade (slot 3 da vtable do gaze, 0x13cd00, com clamp −1→3, <2→2, >6→6) continua sem sítio de chamada identificável: nesta ronda os 132 sítios call *0x18 do Core foram revistos com a origem de rcx (this) e rdx (params) nas 40 instruções anteriores — 0 sítios recebem o objecto por lea 0x2668 (gaze no manager) ou os params por lea 0x1a8; o objecto chega como argumento de função (35×) ou campo de outra struct, nunca por lea directo. A cadeia setter → Run está provada pelo consumo (o Run 0x1672a0 lê obj+0x1ad EnableLookAway em 0x16805c). No nosso programa: aplicar a sensibilidade por UM setter único com o mesmo clamp chamado a partir do dispatch de config (UI/ficheiro), e NUNCA escrever directamente no campo do objecto. O sítio exacto no original fica DESCONHECIDO até descompilação Ghidra (bloqueada por RAM) ou trace em runtime no Windows (A16). Custo: zero por frame." Fonte: R55-OLHOS.md OL-2 (sítio DESCONHECIDO, 0%; exclusão 100% pelo método novo).
- [ ] R55-OL-4: O halo é POR PATCH (um só, à volta do rect com os dois olhos) — não há halo por olho no original; o refinamento em vídeo real fica bloqueado. Texto completo: "No original há UM patch 256×64 com os dois olhos juntos e UM halo à volta do rect desse patch — não há halo por olho (um só parâmetro eye_size_sensitivity 2–6, uma só região 'around the eyes'; separar os olhos em dois patches quebraria a geometria fixa 4:1 do tensor e perderia a informação de distância/simetria entre os olhos que a rede usa). Regra: halo(s) = w × (0,25 + 0,25 × (s − 2)) para fora dos quatro lados do rect do patch (W = 5w, H = 1,25w), alfa de 1 para 0 ao longo do halo; 0,25w em s=2 … 1,25w em s=6, 0,50w por defeito em s=3 (progressão linear é ESCOLHA NOSSA). No nosso programa: um patch, um halo — mesmo que o Path A ('iris transplant') redesenhe cada olho separadamente dentro do patch, o feather final é o do patch inteiro, não um por olho. O refinamento empírico (medir em vídeo real quanto da costura se vê junto a cada olho, em cada ângulo e cada s) está BLOQUEADO: sem vídeo real/GPU aqui (A16) e sem protótipo por ordem do Silvio — fica para quando a fase de protótipo abrir, com esta regra como ponto de partida." Fonte: R55-OLHOS.md OL-4 (estrutural 85%; empírico 0%, bloqueado).
- [ ] R55-GRAFO-1: "Item 1691: nomes C++ do holder (+0x1858, 0x20 B) e do bloco (40 B) continuam DESCONHECIDOS — exaustão estendida na R55 a todos os 9 PEs locais (≈ 4 500 nomes RTTI, varrimento de nomes mangled: só `Concurrency::ExceptionHolder`, irrelevante) sem acertos; o bloco é o par Producer/Consumer 3 do 'Output Bridge Shared Memory' (OLHOS R55), mas isso nomeia o componente, não o tipo C++; resolver só com NvBroadcastCore.pdb (GUID 395b8162-9a09-2543-a9f2-d76832bbec34, idade 1, verificado no disco) ou fonte."
- [ ] R55-OTA-1: "Item 1711 (residual): a string estática 0x1802ac400+0x8 é um gancho vestigial — inicializador vazio (ret $0x0 em 0x180227990, provado nos bytes), zero escritores no Core, SetCoreBackendMetadata transporta o callback de log do .node (0x18005db50, prefixo '[UIBKND] ', struct de 24 B, size 8), não um caminho; o loader testa o primeiro byte (0x18011cba1) e salta sempre o Caso 1 — o caminho vivo é sempre a variável de ambiente (Caso 2)."
- [ ] R55-OTA-2: "Item 1711 (USE_APP_PATH): o ramo constrói o caminho relativo-à-raiz '\\\\NVVideoEffects.dll' (B vazio, PathAppendW em 0x18011cdbc) e passa-o ao loader 0x18011a650 — apesar do nome, NÃO carrega a partir do directório da app; só teria sucesso com a DLL na raiz do drive corrente; o desfecho em runtime (NULL? GetLastError?) é A16, fim da fila."
- [ ] R55-OTA-3: "Item 1392: nome de 0xffffe2b1 continua DESCONHECIDO — doc pública Return Codes (VFX 1.0.0, lida 2026-12-07) lista 49 nomes NVCV_ERR_* sem valores numéricos (só NVCV_SUCCESS = 0); o header nvVideoEffects.h só existe no pacote do SDK (NGC, OTA bloqueada por A8); resolver só com NVVideoEffects.dll + NvCV_GetErrorStringFromCode(-7503) em runtime no Windows (A16)."
- [ ] R55-PQ-L20: quem chama o construtor do mapa 0x1c590 — POR INTEIRO (100%): ninguém no código o chama directamente (0 chamadores; a única ocorrência LE64 de 0x18001c590 está na tabela Guard CF); o chamador é o CRT — DllMain 0xcf608 (PROCESS_ATTACH) → 0xcf41c → 0xcf46c → _initterm 0xeb158 sobre o array 0x108660–0x108dc0 (236 entradas, 235 não-nulas), que contém as 59 construtoras de mapas, incluindo 0x1c590 no índice 204; o mapa é construído no carregamento da DLL, antes de qualquer chamada N-API; não há secção .CRT — a tabela .CRT$XCU está fundida em .rdata.
- [ ] R55-PQ-L21a: strings 2–3 do Click — POR INTEIRO (100%): str1 = itemType, str2 = requestedState, str3 = additionalData (chaves 0x2401e0/0x2401f0/0x240200, lidas de r15 +0x0/+0x20/+0x40 em 0xf4ae0 e enviadas como parâmetros JSON); a identidade é userId="undefined", externalUserId="", idpId="" (lambda 0x28ec0); CORRECÇÃO à R54 — não são capturas mortas.
- [ ] R55-PQ-L21b: campo +0x20 do VSR — POR INTEIRO (100%): é a output height; tabela corrigida do payload VSR: +0x0 enable, +0x4 input width, +0x8 input height, +0x1c output width, +0x20 output height, +0x34 mode (campo 21), +0x38 strength float; CORRECÇÃO à tabela VSR da R54 (+0x34 não é strength; +0x20 não é "native").
- [ ] R55-PQ-L21c: offset do bg-mode — POR INTEIRO (100%): +0x4 no setter de relighting 0x62ef0 (dword: 0 = src image, 1 = env map, senão unknowns); +0x0 é o byte enable.
- [ ] R55-PQ-L22: pares 48/50 do mapa — POR INTEIRO (100%): par 48 = afa6900a-dd99-45ab-9616-2a0d856ee092 → 3dvcMagicMirror (0x6dc50, chave 0x1266e0 len 36, valor 0x126860 len 15); par 50 = 6a4332da-1b8b-481d-aa1a-97e69b8d0df7 → badges (0x6dcc0, chave 0x1268b8 len 36, valor 0x1268b0 len 6); os 51 pares estão agora todos determinados.
- [ ] R55-PQ-L23a: sentido dos 29 pares GUID→GUID — POR INTEIRO (100%): resolução em dois níveis, provada no consumidor main.js — getEffectVisibilityFromGlobalConfig (e a gémea getPageVisibilityFromGlobalConfig): nível 1 getStringCorrespondingGUID(chave alias) → GUID canónico (pares 0–28), que tem de ser igual a entry['value']; nível 2 getStringCorrespondingGUID(entry['value']) → NOME (pares 29–50), usado como chave de EffectVisibility; os 9 canónicos sem nome (incl. os dois livePortrait f1eab136/9ae8d013) devolvem 'INVALID_GUID' no nível 2 e a entrada é descartada com o log 'Main | Invalid guid entry found | GUID : '; o renderer não usa o mapa (usa 'livePortrait' literal).
- [ ] R55-PQ-L23b: identidade CRT do handler 0xcf7f8 — POR INTEIRO (95%): é o __GSHandlerCheckEH (handler combinado /GS + C++ EH): verifica o cookie GS primeiro (0xcf79c → 0xcea00 = __security_check_cookie, global 0x1492f0, falha → __report_gsfailure 0xceb9c) e encadeia condicionalmente para 0xd0948 = __CxxFrameHandler3 (provas: 0xE06D7363 em 0xd0a3d e magic 0x19930522 em 0xd0a4e); a família B (0xfebc8, HandlerData 0x10fe40 = FuncInfo directo com magic 0x19930522) é o __CxxFrameHandler3 puro; censo re-verificado: 0xcf7f8×336, 0xd0948×304, 0xcf77c×131, 0xd193c×79, 0xfeb40×1, 0xfebc8×1, 1384 sem handler, 309 chained, 15 inválidos; residual: a codificação de HandlerData[0] (0x13a2c928…) por descodificar.
- [ ] R55-PQ-L24: nomes nominais das chaves 24/38 — DESCONHECIDO (0%): ângulo JS esgotado — SetObject 0× em main.js e no renderer; InvokeCameraSetting recebe só HWND (diálogo da câmara); set-global-toggle é só tray; nenhum método JS/.node nomeia o parâmetro; o dispatcher não tem caso nomeado para 24/38 (stubs inertes 0xfec0 / 0x31770); só as resolveria uma UI antiga com o nome ou um símbolo/PDB.
- [ ] R55-PQ-L25: catch do host Electron/Node — POR INTEIRO (90%): o .node usa N-API cru (0 RTTI/strings Napi::; 56 funções N-API em delay-load de node.exe, incl. napi_throw 0x14cae8, napi_is_exception_pending 0x14ca30, napi_get_and_clear_last_exception 0x14cb08, napi_fatal_error — mas não napi_fatal_exception); gestão manual de excepções JS no idioma NAPI_CALL da doc do Node (ex.: fn 0x4ab30: is_exception_pending 0x4ab7f → get_and_clear_last_exception 0x4ab9b); os callbacks N-API têm 0 funclets chained (0x5eb90, 0x502e0, 0x57110, 0x5ca90, 0x67fb0, 0x6eec0, 0x4e0b0) — sem catch, uma excepção C++ escapa do .node; sem o wrapper node-addon-api não há conversão C++→JS; o main não tem process.on('uncaughtException') (0×) — só trata o crash do renderer (render-process-gone + '--render-crash-relaunch'); o desfecho exacto em runtime (abort) é A16.
- [ ] R55-RG-1a: Mapas do registo do Core (`0x86470`, 2.475 B) descodificados por inteiro: mapa bitmask→índice em +0x18 (22 entradas), mapa nome→índice em +0x28 (16 nomes com índices exactos: `spk_bnr` 0, `spk_rec` 1, `mic_bnr` 3, `mic_rec` 4, `studio_voice` 7, `eye_contact` 8, `bg_blur` 9, `bg_remove` 11, `bg_replace` 12, `relighting` 13, `virtualDeskLight` 14, `auto_frame` 15, `vignette` 17, `video_denoise` 18, `videoSuperResolution` 20, `videoFrameGeneration` 21), mapa `cloud`→1/`local`→0 em +0x38; os 6 índices sem nome no Core são {6, 10, 16, 22, 23, 24} e o índice 10 (0x400) tem o código `ASL` no logger — os 5 órfãos (0x400000 idx 6, 0x80000 idx 16, 0x100000 idx 22, 0x1000000 idx 23, 0x200000 idx 24) continuam DESCONHECIDOS; o bit 0x800 (3DVC) não está neste mapa — vive só no espaço do logger.
- [ ] R55-RG-1b: Tabela de códigos curtos do logger `0x908d0` (970 B) descodificada por inteiro — 18 códigos (`EC`, `BGBlur`, `BGRep`, `RLG`, `VKL`, `AF`, `VIG`, `VDN`, `BGRem`, `ASL`, `3DVC`, `VSR`, `FGX`, `MicBNR`, `MicREC`, `MicSV`, `SpkBNR`, `SpkREC`) + default `UNK` (0x2351f4); a função rende a lista `[CÓDIGO:CÓDIGO:...]` dos efeitos activos; os 5 órfãos caem todos no default `UNK` — nem código curto têm (4.ª tabela fechada sem nomes para eles).
- [ ] R55-RG-1c: Conversor índice→bitmask `0x88290` descodificado por inteiro (jump table 0x88308, 23 entradas, índices 0–22, 15 casos não-nulos) e DISCORDA do mapa do registo em 7 índices {11, 17, 18, 20, 21, 23, 24} — o mapa dá-lhes bitmask (0x200 bg_remove, 0x80 vignette, 0x100 video_denoise, 0x1000 VSR, 0x2000 VFG, 0x1000000, 0x200000) mas o conversor devolve 0; o único chamador é `0x87ec0` (966 B), que constrói a máscara de efeitos activos a partir de 26 blocos de parâmetros de 0x268 B (byte de enable em bloco+0x8, OR acumulado; bloco especial final set-ou-clear por override) e tem um único chamador (`0x8a467`); por este caminho, bg_remove/vignette/video_denoise/VSR/VFG e os órfãos 23/24 contribuem 0 para a máscara, enquanto os órfãos 6/16/22 contribuem; o espaço de índices é 0–25, com buracos {2, 5, 19, 25} sem bitmask nem nome.
- [ ] R55-RG-1d: Varrimento de imediatos exactos em 5 binários novos — `NvBroadcastMCP.exe` 18 hits, `NvTelemetry64.dll` 271 hits, `psl.dll` 0 hits, `MaxineThinClientExt.dll` (PE32) 32 hits, `libcurl.dll` 69 hits — todos classificados como não-efeitos (bit quiet-NaN IEEE-754 no MCP, has-bits protobuf/telemetria, despacho por palavra de flags no thin client, flags internas do libcurl); `opencv_world4100.dll` só por censo de bytes (constantes/dados de terceiros); nomes de efeitos 0× nos 6 binários (o único acerto no opencv é o falso positivo `maxInertiaRatio`); censo de imediatos cobre agora 17 binários.
- [ ] R55-RG-2: GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` fica **DESCONHECIDO** — negativo agora completo no pacote: 0× (string e LE) nos 6 binários novos (MCP, telemetry, psl, thinclient, libcurl, opencv); o literal existe em exactamente 3 binários (Core, vcam x64, vcam x86), 1× cada, LE 0× em todos; accessor da vcam x86 mapeado — construtor do consumidor SHM em `0x10012830`, GUID copiado por valor (36 chars) para o membro string em +0x1c (via `std::string::assign` `0x10020764` ou cópia inline `movups`); 4.ª pesquisa web (2026-12-07) com 0 resultados relevantes; só fonte/PDB o resolve.
- [ ] R55-RG-3: Ordem IKsPropertySet **Set(3)/Get(4)/QuerySupported(5)** mantém-se a 100% e ganha uma 4.ª confirmação publicada — o trait windows-rs `IKsPropertySet_Impl` (windows 0.39.0, `src/Windows/Win32/Media/KernelStreaming/impl.rs`, L483–491: Set → Get → QuerySupported; `IKsPropertySet_Vtbl::new`, L499–561: `base__` + Set + Get + QuerySupported), alcançado por pesquisa de verificação (2026-12-07 ~22:26 UTC) que devolveu as URLs verbatim (docs.rs + windows-docs-rs) — CORRIGE a afirmação da primeira versão deste ficheiro de que a rota windows-rs estava "esgotada pelo lado da pesquisa" (valia só para as 3 pesquisas anteriores; a rota estava alcançável); o windows-rs é Rust gerado a partir dos metadados Win32, não o texto literal de `ksproxy.h` — o texto literal de `ksproxy.h`/`ks.h` **NÃO foi recuperado** e continua a precisar de um Windows SDK instalado numa máquina Windows.
- [ ] R55-SINT-1 (síntese) — [ARQUITECTURA] O mapa GUID→nome do `.node` está agora COMPLETO (51/51 pares) e a resolução é em dois níveis (PQ-L22 + PQ-L23a): nível 1 alias→canónico (pares 0–28, tem de ser igual a entry['value']), nível 2 canónico→nome (pares 29–50, chave de EffectVisibility); os 9 canónicos sem nome (incl. os dois livePortrait) são descartados com o log 'Main | Invalid guid entry found | GUID: '; o mapa é construído no carregamento da DLL pelo CRT (_initterm, PQ-L20). No nosso programa, a nossa tabela de nomes resolve em dois níveis com o mesmo descarte de entradas sem nome. Fonte: síntese R55 (PQ-L20 + PQ-L22 + PQ-L23a, itens 1741/1745/1746).
- [ ] R55-SINT-2 (síntese) — [ARQUITECTURA] O protocolo de notificações Core↔.node está agora caracterizado dos dois lados (Q2-1 + Q2-5): o dispatcher 0x3fc60 valida o domínio 1–26 excepto 19/20/21 (erro 0xfffff05e) e a struct é {0x1000, tipo, ptr payload, tamanho}; o consumidor .node tem duas cadeias de dispatch (0x5ca90 e 0x5dbfc, esta sobre cópia heap, incluindo o tipo 6); os payloads de tipo 4 (0x38 B), 5 (16 B {state_type, 1, previous, current}), 11 (0x18 B), 14 (16 B {type, effect}) e 15/17/18/19 (≥0x20 B) estão mapeados a partir do consumidor; os produtores de 4/11/15 vivem fora do Core (OTA). No nosso programa, o nosso dispatcher valida o domínio e o consumidor tolera tipos sem produtor local. Fonte: síntese R55 (Q2-1 + Q2-5, itens 1730/1731/1732/1734/1735).
- [ ] R55-Q2-V2-1: "CORRECÇÃO (C638): o grupo genérico do .node não é {15,17,18,19} — são dois grupos por máscara: grupo A {15,23,24} (0x5d3ea, tipo−15, excepto 16) e grupo B {17,18,25} (0x5d4f8, tipo−17, excepto 26); o tipo 19 não tem ramo de consumo. No nosso programa, o consumidor de mensagens genéricas deve agrupar {15,23,24} e {17,18,25} com o mesmo layout ≥0x20 B, e o tipo 19 cai no epílogo sem processar payload."
- [ ] R55-Q2-V2-2: "CORRECÇÃO (C639): o payload de tipo 14 é {u32 slotA, u32 ebx|2, u64 r14} — slotA em +0x0, ebx (VSR) ou 2 (FG) em +0x4, qword r14 em +0x8, não lido pelo .node; o .node lê [0]→type (= slotA) e [1]→effect (= ebx/2). No nosso programa, uma falha de processamento de ficheiro leva {type, effect, contexto} com o contexto fora do que o consumidor lê."
- [ ] R55-Q2-V2-3: "Perna dos executáveis do instalador fechada: NVIDIA Broadcast.exe (210.908.272 B) só importa 14 DLLs de sistema e nunca nomeia NvBroadcastCore (0×) nem NvBroadcastBackendComm — chega ao Core só via o .node em runtime; NvBroadcastMCP.exe só importa DLLs de sistema; NvBroadcastInstallerOTAUtility.exe não importa o Core (referencia '\\NVVideoEffects.dll' e importa NvAFX_*). No nosso programa, o executável da UI não liga o Core directamente — o acesso passa sempre pela camada de binding."
- [ ] R55-Q2-V2-4: "CORRECÇÃO (C640/C641): o instalador tem 265 ficheiros (+ 18 pastas), não 311 entradas; e o censo dos envios de 0x20 B é movq $0x20,0x20(%rsp) (argumento de stack, 2 sítios: tipos 7 e 8), não mov $0x20,%r9d (0 ocorrências). No nosso programa, citar a forma exacta da instrução ao registar um censo de tamanhos."
- [ ] R55-Q2-V2-5: "Validação state_type ∈ {1,2,3} existe nas duas cadeias do .node (cadeia 1: 0x5d052–0x5d061, log linha 0x8d0; cadeia 2: 0x5de58–0x5de69, log linha 0x9a2); o Core só envia 2 e 3. No nosso programa, o consumidor de mudança de estado valida o state_type nas duas vias de entrega."
- [ ] R55-Q2-V2-6: "Setter do triplo {+0xfbf0,+0xfbf8,+0xfc00} (0x45790) tem um segundo sítio de chamada: a própria cadeia 0x3d0d0 chama-o em 0x3d93c antes do teste de +0xf572 — a cadeia re-instala o triplo a cada passagem. No nosso programa, uma cadeia de notificações que se reconfigura deve re-instalar os seus callbacks antes de despachar."
- [ ] R55-Q2-V2-7: "message_type 1 vs 3 (item 1648) continua DESCONHECIDO: confirmado o mapeamento do sender 0x17ef80 (selector 2→3, 1→2, resto→1, payload 0x30 B via obj+0x60 sem passar pelo dispatcher) e 0 ocorrências de 'message_type' em main.js, preload.js e no bundle do renderer; o .node lê message_type nos grupos {15,23,24} e {17,18,25} mas nenhum sítio do Core produz esses payloads com 1 ou 3 atribuível. Só runtime no Windows resolve — A16."
- [ ] R55-Q3-V1: Cadeia a montante do `setEffectCombinations` mapeada: `0x79f80`/`0x7b770` → `0x7ba20` (BackgroundSourceSwap, 0x115c B — exige entrada id 2 `CamBkgreplace`, devolve −40 sem ela e `0xffffe2b1` com o live background loader (obj+0x228) a NULL) → `0x115590`→`0x130100` ou `0x115520`→`0x12f220`→`0x12f330`. Efeito interno 4 = `CamAutoframe` (switch `0x2a840`); a chave JS do `.node` é `"AutoFocus"` (string `0x180125db0`, tabela de chaves de efeitos). A tradução 29→4 continua por provar — resolver: os chamadores de `0x79f80`/`0x7b770` ou os `push_back` no vector de flush do `.node` [obj+0x1e0].
- [ ] R55-Q3-V2: Saída do FACE_TRACK refinada: `0x161b00` insere o delta normalizado no mapa em +0x7e8, calcula média e desvio-padrão sobre a janela (limiares +0x7e4/+0x7e0, contador +0x828, divisor +0x7d4) e actualiza o centro suavizado (+0x810/+0x814, anterior +0x818/+0x81c, crua +0x820/+0x824), devolvendo o canto superior-esquerdo suavizado (`smooth − 0.5×rect`, constante 0.5f em `0x18023e34c`); o Run (`0x160ed0`, `0x16107d–0x16110e`) grampeia-o ao frame e escreve-o no rect +0x838/+0x83c. O leitor do rect a jusante continua por identificar. Resolver: seguir os leitores de FaceTrack+0x838/+0x810 fora do FaceTrack.
- [ ] R55-Q3-V3: `0x130100` é a entrada de "set combinations": com `streaming` (obj+0x100) e `basicInitialized` (obj+0x4b8) a 1, actualiza os parâmetros no retentor NodeGraphRetention (obj+0x3b8) via `0x129510` e atribui o vector pendente (obj+0x888) via `0x12ade0`; senão (ou se a actualização falha) faz reconcile total via `0x12f330`. `0x12f330` tem 4 passagens (sonda VFG → cópia + byte +0x39 da entrada id 2 para obj+0x3a8 → notificação temporizada → detecção de id 2/id 20 com o byte +0x49); a sonda `0x14dd90` verifica `'VideoFrameGeneration'` via `0x11dce0` com latch em `0x1802c49f0` e rejeita com `0xffffe2b2` se indisponível; nenhum `cmp $0x4` no reconcile. O runner do Setup e o layout do blob continuam por localizar.
- [ ] R55-Q3-V4: Constantes dos parsers: confirmado no extracto R54 que `0x19d390` lê o loader em [singleton+0x98] e chama o virtual +0x8 com a constante (17) em ecx; o significado (índice/versão/id/tamanho de bloco) continua aberto. Resolver: a vtable em [singleton+0x98] e o uso do ecx no método +0x8, ou o escritor de singleton+0x98.
- [ ] R55-Q3-V5: Enum do campo 21 re-confirmado por busca web independente (docs NVIDIA Maxine VFX Python Bindings + VFX SDK User Guide — `QualityLevel` 0–23 com reservas 5–7/20/22; `VideoFrameGeneration.Mode` 0/1/2; `Strength` float [0.0, 1.0], selector `NVVFX_STRENGTH`, default do SDK 1.0 vs 0.5 no Broadcast) e setter `0x64cc0` fatiado (campos +0x2f3c/+0x2f40/+0x2f44/+0x2f48 e +0x2f54 comparado em `0x64da0`, escrito em `0x65e8a`). 0.5f = strength do VSR mantém-se a 90% (nenhum leitor aritmético no Core).
- [ ] R55-Q3-V6: Identidade das cópias estreitada a 70%: o elemento de 0x268 B copiado por `0x876c0`/`0x7f800` é o bloco de parâmetros de efeito — verificado de forma independente em `0x87ec0` (26 blocos de stride 0x268, enable em bloco+0x8, 27 chamadas ao conversor `0x88290`, `0x577a0` a copiar o override); a família `0x874a0`/`0x878f0` tem a mesma forma {byte, sub@+0x8, sub@+0x138} com sub-structs de 0x60 B (0x198 B; 4 chamadores de `0x878f0` em 0x8c7ec/0x8ca09/0x8cc04/0x8cdff). Os nomes das classes continuam por provar — só PDB/cabeçalho.
- [ ] R55-Q4-1a-V2: Prodid 253 (0x00FD) RESOLVIDO — **AliasObj1400**: atestado no `comp_id.txt` actual (richprint master, 10.077 linhas, L10041: `00fd [AOb] VS2015+ (14.0+) # prodidAliasObj1400`); bloco coerente — os vizinhos `00ff`–`010e` coincidem exactamente com a RichPE (255–270); a marca `[AOb]` é a do cabeçalho do ficheiro; confirma a inferência estrutural da R55-Q4 (~60% → ~90%). Ressalva: RichPE `KNOWN_PRODUCT_IDS` actual continua sem 253 (salta 252→255) — uma só tabela, por isso ~90% e não 100% (o binário nunca prova um nome). CORRECÇÃO à primeira passagem: a negativa "0 ocorrências de `00fd`" valia só para a cópia de 4.722 linhas lida então; o master actual atesta-o. C633 (254 = CVTPGD) mantém-se. Item 1708: prodids 14/14 descodificados.
- [ ] R55-Q4-1b-V2: Regra de emissão do npad estreitada até ao limite do binário (75%): alinhamento do endereço do acesso EXCLUÍDO (mod 16/8/4 uniforme nos dois grupos); discriminador é a variável — +0x28 0/11 com npad (só `movzbl`), 4 globais de guarda 0/12, 1 global (0x2c49f0) 2/2, +0xb18 misto 45/4 na mesma função (2 `movzbl` + 2 `xchg` sem npad); npad segue cargas `volatile` e nunca RMW atómicos (`lock` 0/682, `xchg` 0/236); referência pública MS Learn `/volatile` (propagação à struct; perda de efeito por tamanho). Re-verificado: `q55_npad.py` reproduz 339/304/35 exactamente nos dois `core_dis.txt` (rodada33 e rodada51); H2 (comprimento da instrução) continua não testável — sem coluna de bytes brutos. O discriminador final (declaração `volatile` na fonte) só se resolve com `.obj` (`.voltbl`), PDB ou doc MSVC.
- [ ] R55-Q4-2-V2: Nome exacto do campo 2 do cabeçalho volátil DESCONHECIDO — nova negativa: o `COFF.h` actual do LLVM (`BinaryFormat`, main) tem 0 ocorrências de "Volatile" (re-verificado 2026-12-07 via doxygen); nenhuma fonte pública define a struct; decomposição 2× USHORT mantida a ~70%; resolveria com winnt.h do SDK, PDB (`NvBroadcastCore.pdb`, GUID `62815b39-099a-4325-a9f2-d76832bbec34`, age 1) ou doc Microsoft. CORRECÇÃO de citação: o ficheiro tem 877 linhas (doxygen), não 1676.
- [ ] R55-Q4-3-V2: Troço gap3 (R53) [0x199fa8,0x19aaf0), lazy loader, 20 locks — mecanismo (b) FECHADO: 10 trios (incl + worker + decl) à volta de 10 workers (ex.: `0x19a220`: `Sleep(100)` até 10×, flag em `0x2d54b8+índice`, ponteiro em `0x2d5498+índice*8`, inicializador `0x199fd0`); o contador `0x1802d5454` só é referenciado pelas 20 instruções `lock incl`/`lock decl` (0 cargas/stores simples em todo o Core); 10/10 incl-thunks com chamadores directos (21 call sites, 8 funções, todas em intervalos com metadado — intervalos re-lidos do DLL); os decl-thunks chegam-se por `jne`, não por `call`; `InterlockedIncrement`/`Decrement` (RMW atómico) nunca é registado pelo `/volatileMetadata`, independentemente das flags da TU — (a) excluída para estes locks. Os 56 locks ficam todos explicados: gap4 (27) + gap7 (9) + gap3 (20) = (b). CORRECÇÃO de estrutura: só 9 trios são (40-B + 135-B + 18-B); o 10.º (`0x19a860`/`0x19a899`/`0x19a930`) é (57-B + 151-B + 29-B) — `.pdata` confirma.
- [ ] R55-Q4-4-V2: Nome exacto de +0x00 DESCONHECIDO — nova negativa: a struct não é a `NvCVImage` pública do SDK Maxine (que não tem flag inicial nem fps — assinaturas `NvCVImage_Init`/`NvCVImage_Alloc` re-confirmadas no guia NVIDIA 2026-12-07); pesquisa R54 de 17 candidatos nos 8 PEs mantém-se com 0 acertos; resolver: `NvBroadcastCore.pdb` (GUID `62815b39-099a-4325-a9f2-d76832bbec34`, age 1) ou o `.obj` da TU de `BackgroundSourceSwap`; nenhum nome inventado.
- [ ] R55-OL-1-CORR: Os canais SHM têm tamanhos fixos diferentes — o canal 3 é 2072 B (dados de vídeo), não o bloco de controlo de 12 B. Texto completo: "Os canais de memória partilhada 'Output Bridge Shared Memory' têm tamanhos fixos verificados nos dois lados: canal 2 = 6360 B (0x18d8), canal 3 = 2072 B (0x818) — o consumidor verifica um descritor {view, size} (view nula → erro −608 com 'Consumer N nullptr'; tamanho diferente → erro −606 com 'Consumer N size mismatch'; vcam 0x16518–0x165f3 para o canal 2 e 0x16f9c–0x17078 para o canal 3) e o produtor garante os mesmos tamanhos com o helper 0x2154d0 (Core 0x2114a9: 0x18d8 em bridge+0x3218; 0x211f0d: 0x818 em bridge+0x3298). O bloco de controlo de 12 B (+0 estado, +4 reservado, +8 contador) é uma mapping SEPARADA (tamanho 12 passado ao handshake 0x20d660 em 0x211def, objecto em bridge+0x3228) e o seu número de canal continua DESCONHECIDO — a atribuição anterior ao canal 3 estava errada (o 'Consumer 3' é a mapping de dados de vídeo de 2072 B). Hipótese não provada: canal 1, por eliminação e pela ausência simétrica de strings de size-check no Produtor/Consumidor 1. No nosso programa: cada canal SHM tem o seu tamanho fixo verificado nos dois lados (produtor garante, consumidor rejeita com erro próprio se diferir); o canal de controlo (12 B) não tem verificação de tamanho — só o contador em +0x8 é lido." Fonte: R55-OLHOS.md segunda passagem (tamanhos 100%; canal do controlo DESCONHECIDO).
- [ ] R55-OL-2-CORR: O setter da sensibilidade começa em 0x13cd00 (0x46 B, sem entrada pdata) — 0x13ccc0 é outra função. Texto completo: "O ponto de entrada do setter virtual da sensibilidade (slot 3 da vtable do gaze, valor lido directamente de .rdata em 0x1802478c0+0x18) é 0x13cd00, e o seu corpo tem 0x46 B (0x13cd00–0x13cd45, ret em 0x13cd45): lê params+0x3c com clamp −1→3, <2→2, >6→6, escreve obj+0x1a8, byte obj+0x1ac = 1, copia params+0x40 → obj+0x1ad (EnableLookAway) e obj+0x10 = 0. A função em 0x13ccc0 (58 B no pdata, ret em 0x13ccf9) é OUTRA função — um helper de parâmetro float (lê params+0x4, chama 0x1668f0, erro via 0x13c630). O setter não tem entrada pdata (nenhuma entrada cobre 0x13cd00; a seguinte é 0x13cdf0). No nosso programa: nada muda — o setter único com clamp mantém-se; só o endereço de referência é 0x13cd00, não 0x13ccc0." Fonte: R55-OLHOS.md segunda passagem (100%).
- [ ] R55-OL-5: Família de setters irmãos do setter da sensibilidade — três floats com sentinela −1,0 e defaults 0,66/1,0/0,75. Texto completo: "Imediatamente a seguir ao setter da sensibilidade (0x13cd00) há mais três setters-folha sem chamadores directos no Core (0 ocorrências de call para 0x13cd50, 0x13cdc0 e 0x13ccc0): (1) 0x13cd50 escreve três floats de params+0x2c/+0x30/+0x34 em obj+0x314/+0x318/+0x31c, cada um com sentinela −1,0f (comparado com o float em 0x18023208c; NaN também dispara o default) e defaults 0,66 (0x180247af0), 1,0 (0x180232038) e 0,75 (0x180247af4), mais o byte params+0x38 → obj+0x310 e obj+0x10 = 0; (2) 0x13cdc0 escreve um byte de argumento em obj+0x190; (3) 0x13ccc0 é um helper de parâmetro float (params+0x4 via 0x1668f0, erro via 0x13c630 com a string em 0x18022a7f8). Nenhuma das três está na vtable do NvMaxineGazeWarp (7 slots, 0x1802478c0–0x1802478f7) — a interface e o nome semântico dos três floats ficam por identificar (R56: procurar referências por ponteiro e correlacionar com os nomes de parâmetros do .node/JS e com a struct de 0x90 B de 0x33830). No nosso programa: parâmetros opcionais usam a mesma sentinela −1,0 com default (0,66/1,0/0,75 para estes três) em vez de um flag 'definido' separado." Fonte: R55-OLHOS.md segunda passagem OL-5 (bytes 100%; semântica ~60%).
- [ ] R55-GR-1: **CORRECÇÃO da contagem RTTI: 1 371 nomes verdadeiros nos 9 PEs, não ≈ 4 500 — e os nomes do holder/bloco continuam DESCONHECIDOS (item 1691, 0%).** A contagem anterior usou o regex frouxo `\.?A[UVW]` (sem o `?` literal), que casa o substring `AV` em qualquer sítio: reproduz-se exactamente (vcam 343, psl 8, libcurl 493, setup 49, nvrtx 61, telemetry 3 094, thinclient 367), mas `libcurl.dll` (biblioteca C) e `psl.dll` (30.832 B) têm ZERO TypeDescriptors reais. Com o padrão correcto (`\.\?A[UVW]`, corte no primeiro `@@`, únicos): Core 289 (263 `.?AV` + 26 `.?AU`), `.node` 111, vcam 119, psl 0, libcurl 0, setup 42, nvrtx 4, telemetry 463, thinclient 343 — total 1 371 (lista em `R55-GRAFO-rtti-true.txt`, diagnóstico dos três métodos em `R55-GRAFO-rtti-diag.txt`). Varrimento por `bridge/holder/slot/mapped/region/shared/filemap/descriptor/view/fps/timestamp/qpc/outputbridge/producer` sobre os nomes verdadeiros: só as 5 classes bridge + base + control blocks `shared_ptr` no Core, só protobuf/`shared_from_this`/`ExceptionHolder` na telemetria, 1 `base_from_member<shared_ptr<…>>` no thinclient, 0 nos restantes — zero nomes de holder, slot, vista, descritor ou produtor. Correcção menor à R54: os "293 únicos" do Core são a contagem bruta; únicos são 289 (2 nomes repetidos 3× cada). Resolver só com PDB/fonte.
- [ ] R55-GR-2: **Nomes mangled de função no Core: só `Concurrency::ExceptionHolder`, irrelevante — o holder não tem método próprio (item 1691, 0%).** Varrimento de todas as strings ASCII ≥ 6 do Core por `@@` + palavra: `Holder` 1 acerto (`.?AV?$_Ref_count_obj2@U_ExceptionHolder@details@Concurrency@@@std@@`, control block de `Concurrency::task`); `Slot`/`View`/`Descriptor`/`descriptor`/`SharedMemory`/`FileMapping`/`MappedRegion`/`holder`/`slot` 0 acertos. Um método do holder carregaria o nome da classe no mangling; não há nenhum — o holder é um agregado plano acedido só por offset (ctor `0x20bf40` apenas o zera, GR-4). Resolver só com PDB/fonte.
- [ ] R55-GR-3: **CodeView do Core re-verificado no disco: PDB `NvBroadcastCore.pdb`, GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1 (item 1691, 100% a referência, 0% os nomes).** Directório de debug RVA `0x2669f0`, 3 entradas; entrada 0 Type 2 (CodeView), assinatura `RSDS`, GUID e age idênticos aos da R54. Novo: GUID do PDB do `.node` — `7f94d76c6e1c6f41a41389111e92e578`, age 1, PDB `NvBroadcastBackendComm.pdb` — que não resolve o bridge (o `.node` não tem código do bridge). O PDB do Core é o único sítio onde os nomes existem; não está no instalador (GR-8) nem em nenhum PE local.
- [ ] R55-GR-4: **Holder provado por inteiro como mecanismo (100%): membro de 0x20 B em +0x1858 de `NvMxnCltVideoVirtualDeviceOutputBridge` — vtable, ctor, cadeia de construção e layout re-verificados nesta ronda (item 1691).** RTTI `0x2aead0`, COL `0x26e5d0` → vtable `0x264ea8` lida do ficheiro ([0]=`0x20bf70` dtor, [1]=`0x20c050` Initialize, [2]=`0x20c5a0` Push Frame); endereço da vtable ocorre 0× como qword no ficheiro (só `lea` no ctor). Ctor `0x20bf40` (48 B, sem entrada `.pdata`): instala a vtable e zera +0x1858/+0x1860/+0x1868/+0x1870; UM sítio de chamada E8 (`0x20be16`, em `0x20bcf0..0x20bf12`, chamado uma vez de `0x20a9f7` em `0x20a860..0x20accc`). Initialize `0x20c050..0x20c2c2` contém o criador `0x20c100` (0 chamadores E8, 0 qwords): alloc `0x3b30`, `call 0x20f160` (único chamador `0x20c1d8`), `call 0x211200` (único chamador `0x20c231`), flag `movb $1,0x1850(%r14)`. Push Frame chama `0x20c2d0` (único chamador `0x20c67c`) e `0x212130` (único chamador `0x20c688`). `0x20c2d0` lê/escreve holder+0x08/+0x10/+0x18 com `imul $0x96` (×150), `cmp $0x989680` (10 MHz) e `imul $0x3b9aca00` (×1e9) — matemática QPC/FPS. Layout: +0x00 produtor*, +0x08 u32, +0x10 u64 ts ns, +0x18 u64 ts ns. **Nome de tipo C++ do membro: DESCONHECIDO** (só fonte/PDB).
- [ ] R55-GR-5: **Bloco de 40 B e produtor provados como mecanismo (100%): descritor de vista de file-mapping em [prod+0x3228]; nome de tipo C++ DESCONHECIDO (item 1691).** Produtor 0x3b30 B, ctor `0x20f160..0x20f73d` (1 501 B): 4 `std::string` (+0x08/+0x28/+0x48/+0x68), mutexes +0x31a0/+0x3230, SEM instalação de vtable em todo o intervalo — struct plana, sem RTTI; nome funcional `"Output Bridge Shared Memory Producer"` (14× no Core; `"Entered … Initialize"` RVA `0x265eb8` = fileoff `0x264ab8`, o que reconcilia as citações RVA da R53 com leituras por offset). Bloco 40 B: layout +0x00 view ptr | +0x08 size | +0x10 offset | +0x18 acesso DWORD | +0x1c pad | +0x20 HANDLE; criador `0x20d280..0x20d5b0` (4 chamadores E8: `0x20d6bb`, `0x21141e`, `0x2114e7`, `0x211f4e`) com IAT verificada por nome (`CreateFileMappingA` `0x229488`, `GetSystemInfo` `0x229320`, `MapViewOfFileEx` `0x2290f0`, `CloseHandle` `0x229220`, `GetCurrentProcess` `0x2291c0`, `DuplicateHandle` `0x229098`); troca `0x20d660..0x20d7f3` (único chamador `0x211dfb`, `lock cmpxchg` em `0x20d6d2`, `UnmapViewOfFile`/`CloseHandle` em `0x20d773`/`0x20d789`); publish `0x211200..0x212122` com placeholder `{H,H,H,0x80000000,-1}` (`mov $0xffffffffffffffff,%r14` em `0x211d46`, `movl $0x80000000,…` em `0x211d3f`/`0x211d56`/`0x211dab`). Strings `mapped_region`/`file_mapping`/`shared_memory_object`/`SharedMemoryProducer`: 0 no Core; nenhum nome RTTI contém `Producer`. **Nome de tipo C++ do bloco: DESCONHECIDO** (só fonte/PDB).
- [ ] R55-GR-6: **Os dois sítios de chamada do timed wait `0x20e0a0` estão na MESMA função `0x212270..0x212a4c` (novo, item 1691).** Chamadas em `0x2123ff` e `0x212736`; `0x212270` (2 012 B) lê o bloco de 40 B em `[prod+0x3228]` três vezes (`0x2123b3`/`0x2126eb`/`0x212928`) e passa-o à espera; único chamador E8 de `0x212270` é `0x2121ad` em `0x212190..0x212264`; `0x212190` tem ZERO chamadores E8 e não está entre os 38 exports do Core — só alcançável por ponteiro/vtable de fora da DLL. Libertação do refcount re-verificada (`mov 0x0(%r13),%rdx` em `0x20e2b9`, `lock cmpxchg` em `0x20e2d3`); contador em `[view+8]` por spin (`lock cmpxchg` em `0x20e123`); IAT da espera verificada por nome (`GetSystemTimeAsFileTime`, `QueryPerformanceFrequency`, `QueryPerformanceCounter`, `SwitchToThread`, `Sleep`, `GetTickCount`). `0x212130` (92 B) é um teste de "produtor pronto" (mutex +0x31a0, `[prod+0x3198+0x18c4]==1`), chamado só do Push Frame (`0x20c688`) — não é a espera. Papel exacto de `0x212270` por estabelecer (residual R56).
- [ ] R55-GR-7: **ESCLARECIMENTO: o bloco de 40 B do item 1691 NÃO é o bloco de controlo de 12 B do OLHOS R55 (OL-1) — o par Producer/Consumer 3 nomeia o CANAL, não o tipo C++ de nenhuma das structs.** O bloco de 40 B (`[prod+0x3228]`) é o descritor LOCAL da vista de file-mapping {view ptr, size, offset, acesso, HANDLE} (GR-5); o bloco de 12 B vive DENTRO da vista mapeada (`[view+0]` estado, `[view+4]` reservado, `[view+8]` contador) e é o cabeçalho de controlo do canal 3 do "Output Bridge Shared Memory" (vcam: `"Shared Memory Consumer 3 nullptr"` fileoff `0x5a1b0`, `"… size mismatch"` `0x5a1d8`; Core: Produtores 1/2/3 com verificação de tamanho/`nullptr`). Os nomes de tipo C++ das DUAS structs continuam DESCONHECIDOS (só fonte/PDB).
- [ ] R55-GR-8: **Instalador com 0 PDB (re-verificado) e segunda cópia do Core byte-idêntica (item 1691).** `7za l` do instalador (198.199.864 B, SHA256 `c59e4bcb…f684`): 265 ficheiros, 18 pastas, 0 `.pdb` — o PDB não está no pacote. Segunda cópia do Core (`rodada33/core/…/NvBroadcastCore.dll`) com o mesmo SHA256 `f0963aec…0908f` — nenhuma informação adicional. Resolver só com `NvBroadcastCore.pdb` externo (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1) ou fonte.
- [ ] R55-OT-4-V2: "Item 1392: nome de 0xffffe2b1 continua DESCONHECIDO (0%), mas agora com prova por exaustão — o header público nvCVStatus.h (NVIDIA-Maxine/Maxine-VFX-SDK, MIT, lido 2026-12-07) define o enum NvCV_Status completo com valores (52 nomes de erro + NVCV_SUCCESS = 0: -1..-39, -98, -99, -100, -101, -102, -112, -127, -135, -309, -800, -819, -901, -1099) e -7503 (0xffffe2b1) NÃO consta; NVCV_ERR_GENERAL é -1, não -7503; resolver só com NVVideoEffects.dll + NvCV_GetErrorStringFromCode(-7503) em runtime no Windows (A16)."
- [ ] R55-OT-5: CORRECÇÕES (C645/C646): o header `nvVideoEffects.h` existe no GitHub público (repo MIT NVIDIA-Maxine/Maxine-VFX-SDK — `nvvfx/include/nvVideoEffects.h` + `nvCVStatus.h`, lidos por inteiro 2026-12-07) — cai a afirmação 'header só no pacote do SDK (NGC, OTA bloqueada por A8)'; o doc Return Codes lista 50 nomes `NVCV_ERR_*`, não 49 (o header tem 52 — a doc omite `CONVERGENCE` −39 e `CUDA_BASE` −100); por exaustão, −7503 (`0xffffe2b1`) não é nenhum `NvCV_Status` público. No nosso programa: os códigos de erro do SDK ficam documentados por valor numérico; o nome de `0xffffe2b1` continua DESCONHECIDO (item 1392, só runtime no Windows — A16). Fonte: R55-OTA.md segunda passagem (C645/C646).
- [ ] R55-KE-1-V2: "[FORMATOS] NVDEC — nomes dos campos AV1 de CUVIDEOFORMAT em +0x40/+0x44 continuam DESCONHECIDOS: o ficheiro certo é dynlink_nvcuvid.h (espelho FFmpeg) / nvcuvid.h (SDK 13.1), NÃO cuviddec.h — o repo FFmpeg/nv-codec-headers (master, commit f2053071, SDK 13.1.15) não tem nenhum cuviddec.h (só 5 headers: dynlink_cuda.h, dynlink_cuviddec.h, dynlink_loader.h, dynlink_nvcuvid.h, nvEncodeAPI.h) e o raw de cuviddec.h dá 404 por nome errado; a CUVIDEOFORMAT antiga acaba em seqhdr_data_length (+0x3c, 64 B, espelho nvdec.rs). Semântica 100% (R54, re-verificada em 0xe1607–0xe1638). Fonte: R55-KE.md KE-1 (item 1700)."
- [ ] R55-KE-2-V2: "[ARQUITECTURA] −9114 e −7600 são de enums diferentes (nomes ainda DESCONHECIDOS): −9114 pertence ao enum contíguo 0xFFFFDC62–0xFFFFDC73 da camada mediafile_io (86 ocorrências / 17 valores; terceiro produtor em 0xd6e8b, fn 0xd6a60, vizinho −9109 com 8 produtores no mesmo campo de erro; tag [MDFLIO] e fontes mediafile_io\\NvDecoder.cpp na DLL; tradutor 0xc0650 re-verificado: cmp $0x321 -> -9114, resto -> -7600); −7600 pertence à família interna 0xFFFFE2xx do Core (106 linhas / 15 valores; 24 ocorrências de 0xffffe250); o resolvedor NvCV_GetErrorStringFromCode é um stub de re-exportação para NVVideoEffects.dll e só cobre códigos NvCV, não estes. Fonte: R55-KE.md KE-2."
- [ ] R55-KE-3-V2: "[ARQUITECTURA] Comportamento em tempo real continua DESCONHECIDO (A16): nada executado; a reconfiguração desce para o driver (cuvidReconfigureDecoder, import [24] de nvcuvid.dll) e o Core não tem Sleep/Wait nem constante de tempo na região do descodificador 0xe0000–0xe3000 — só um trace em runtime no Windows com GPU mede a latência (AV1, throws 801, códigos −9109/−9114 em 0xd6a60). Fonte: R55-KE.md KE-3 (item 1716)."
- [ ] R55-SINT-3 (síntese, 2.ª passagem) — [ARQUITECTURA] A 2.ª passagem de verificação (C638–C654) corrige 17 afirmações da 1.ª síntese — no nosso programa, aplicar as correcções: grupos genéricos do `.node` A {15,23,24} + B {17,18,25}; payload de tipo 14 {u32 slotA, u32 ebx|2, u64 r14}; instalador com 265 ficheiros; prodid 253 = AliasObj1400; canal 3 SHM = 2072 B de dados de vídeo (o controlo de 12 B é uma mapping separada); setter da sensibilidade em `0x13cd00`; efeito 4 = CamAutoframe; header `nvVideoEffects.h` público; contagem RTTI 1 371 nomes. Fonte: síntese R55, 2.ª passagem (C638–C654).
- [ ] R56-KE-1 — "[FORMATOS] NVDEC — nomes dos campos AV1 de CUVIDEOFORMATEX em +0x40/+0x44 RESOLVIDOS a 100% (item 1700 fecha): são CUVIDAV1SEQHDR.max_width e CUVIDAV1SEQHDR.max_height (membro av1 da união de CUVIDEOFORMATEX, a seguir aos 64 B de CUVIDEOFORMAT que terminam em seqhdr_data_length, +0x3c) — lidos directamente em dynlink_nvcuvid.h 13.1.15 (FFmpeg/nv-codec-headers, commit f2053071, raw.githubusercontent, crawled 2026-12-07 22:48 UTC); offsets e semântica provados no binário (HandleVideoSequence 0xe1607–0xe1638, codec==11, seqhdr_data_length>0); o Core não importa cuvidGetSourceVideoFormat — o ponteiro estendido chega pelo PFNVIDSEQUENCECALLBACK do parser (cuvidCreateVideoParser, import 3). Correcção: NÃO são max_frame_width/max_frame_height nem max_display_width (nomes do bitstream/Chromium, não do header C). Fonte: R56-KE.md KE-1."
- [ ] R56-KE-2 — "[ARQUITECTURA] Nomes simbólicos de −9114 e −7600 continuam DESCONHECIDOS (0%, itens 1727/1728): censos re-verificados nas duas cópias de core_dis.txt (dc66 3 sítios: 0xc06a7, 0xd6e8b, 0x21fbf7; dc6b 8 sítios; 0xffffe2 106 linhas; 0xffffe250 24); prova do negativo completa — zero formas decimais (-9114/9114/-7600/7600) e zero nomes de enum nas strings da DLL (só NvBroadcastCore.pdb, 1×, CodeView GUID 395b8162-9a09-2543-a9f2-d76832bbec34) e zero ficheiros .pdb na listagem do instalador (311 linhas). Só o PDB do Core ou o fonte mediafile_io os resolve. Fonte: R56-KE.md KE-2."
- [ ] R56-KE-3 — "[ARQUITECTURA] Comportamento em tempo real continua DESCONHECIDO (A16, item 1716): nada executado; caminho vivo re-verificado na tabela de imports — parser do driver (cuvidCreateVideoParser import 3, cuvidParseVideoData import 22) entrega o CUVIDEOFORMATEX ao callback de sequência; reconfiguração desce para o driver (cuvidReconfigureDecoder, import [24] de nvcuvid.dll); latência só mensurável em trace runtime no Windows com GPU (AV1 com av1.max_width/max_height, throws 801, códigos −9109/−9114 em 0xd6a60). Fonte: R56-KE.md KE-3."
- [ ] R56-Q1-1 — Nomes semânticos do request kind-7 (item 1729): `+0xe4` = deviceIndex (int, omissão = kind), `+0xe8` = deviceUUID, `+0x108` = friendlyName, `+0x128` = selectedResolution {width, height, framerateNumerator, framerateDenominator}, `+0x138` = {isVsrResolution, isFrameGenResolution}; payload 0x50 B chave 0x24 a 100%.
- [ ] R56-Q1-1 — Porquê `payload+0x30` / 2 (item 1729): `payload+0x30` = framerateNumerator; com isFrameGenResolution != 0 o Core divide-o por 2 (guarda: só se par) para voltar ao frame rate base da câmara antes da procura de modo; a flag é limpa a seguir; isVsrResolution decide directo-vs-procura.
- [ ] R56-Q1-2 — Byte `lista+0x28` (item 1702): DESCONHECIDO (0% semântica), negativo re-confirmado DLL-wide — 2 ctors escrevem 0, 3 cópias verbatim, 0 escritores não-zero, 0 testes; vias reader-base (disp 0x50, fila 0x92f80/0x93280 excluída por proveniência) e manager-base (disp 0xb30, 0 sítios) também negativas.
- [ ] R56-Q1-3 — Elemento de `lista+0x68` (item 1644): DESCONHECIDO (0% tipo); afirmável a 100%: elemento de 8 B, trivialmente copiável/destrutível/movível, nunca preenchido (18/18 `push_back` 0x0e7ee0 excluídos), nunca lido; sem RTTI (0 vector/map nos 293 nomes do Core).
- [ ] R56-Q1-4 — Revisão do layout da lista: `+0x10` = vector V_main de elementos 0x68 B; `+0x28` = byte autónomo; `+0x30` = wstring VAZIA (não "[AUDAPI] "); `+0x50` = sub-struct {4 dwords, byte +0x60, vector<8B> +0x68}; `+0x90` = vector V2 de 8 B (única escrita conhecida: `push_back` em `0x207d00`).
- [ ] R56-Q2-1: "CORRECÇÃO (R56-Q2-CORR-A): o wrapper 0x3fdf0 não é 'guardado em obj+0xbc48, consumido por 0x7a7d0' — é guardado em sub-objecto+0xbc48 (manager+0xEE48) pelo setter 0x88820 (único chamador 0x33444); as leituras de +0xbc48 em 0x8de7f/0x8e01a/0x8f20a/0x8f411/0x90dc0 são outro campo (ponteiro de objecto: 0x7a7d0 desreferencia-o como objecto, 0x7e880 é um getter de byte); 0xee48(%r) = 0 ocorrências — nenhum código do Core lê a casa do wrapper. No nosso programa, não confundir um offset de campo entre structs diferentes: a casa de um callback e a casa de um ponteiro de objecto podem partilhar o offset sem ser o mesmo campo."
- [ ] R56-Q2-2: "ebx (effect) no caminho VSR = 1 e no FG = 2 (FECHADO, 100%): ebx=1 no setup do loop (0x3a219), reposto a 1 em cada retorno (0x3bb15, único salto para 0x3a330), caso VSR só pela tabela de saltos (0 saltos directos para 0x3b147), payload em 0x3bb7f; FG com a constante 2 em 0x3bcaf. No nosso programa, uma falha de processamento de ficheiro leva effect=1 para VSR e effect=2 para Frame Generation."
- [ ] R56-Q2-3: "0x90f60 é a verificação de restrições de GPU (selector → slot + mínimos): registo global de 0x20 B (slot +0x10, minArch +0x14, minTensor +0x1c, nome +0x8) com o log 'GPU constraint check | effect=… arch=… tensorCores=… recommended=…'; detector 0x87d60 com cache (be18) e be19 = tensor>0 && arch>=0x160; colector 0x92bc0 ('Initial GPU support check') que regista os efeitos não suportados em obj+0x7d20. No nosso programa, a porta CPU precisa do mesmo desenho: verificação por efeito com cache, registo populado em runtime e colector inicial — e a notificação de falha só dispara se o registo estiver populado."
- [ ] R56-Q2-4: "O registo global de restrições (0x2c2d28/0x2c2d30) nunca é preenchido a partir do Core (só init/libertação/leituras) — o slotA concreto dos selectores 20/21 é estado de runtime. No nosso programa, o slot de um efeito vem do registo populado em runtime, nunca de uma constante no binário."
- [ ] R56-Q2-5: "Mapa local de 0x90f60: chaves {7, 14, 13} com as tabelas {0xb8, 0x190, 0, 0x110, 0x170, 0, 0, 0x1b0, ?}; os selectores 20/21 não são chaves — em falha no registo, *out fica 0 e a função devolve VERDADEIRO (sem notificação de tipo 14). No nosso programa, uma verificação sem entrada no mapa local não é uma falha: devolve o valor por omissão e segue."
- [ ] R56-Q2-6: "Tabela de saltos de 0x39f20 (20 entradas em 0x18003cab4): caso 5 = VSR (0x3b147), caso 20 = FG (0x3b547); 1–3 → 0x3a425, 4 → 0x3a8c9, 12/18 → 0x3ab38, 15 → 0x3a714, restantes → 0x3b7b2 (omissão). No nosso programa, o processamento de ficheiros despacha por um switch sobre o tipo de operação com uma tabela fechada de 20 casos."
- [ ] R56-Q2-7: "Interior do caso VSR: mapa {'outputWidth','outputHeight','qualityLevel','mode'} com mode='performance' se qualityLevel ∈ {2, 21} e 'quality' se ∈ {4, 19, 23}; defaults qualityLevel=21 (STREAMING_MEDIUM), 0.5f, 0x868=2; qualityLevel por omissão 23 quando o byte +0xc é 0. No nosso programa, os parâmetros de VSR de um ficheiro seguem a mesma tabela de mode e os mesmos defaults."
- [ ] R56-Q2-8: "message_type 1 vs 3 (item 1648) estreitado a prova: os 5 sítios do sender 0x17ef80 emitem todos selector 1 → message_type 2 (esi=0 na fn 0x176780, esi=1 na fn 0x17bb80, nunca reescritos); 1 exigiria selector ∉ {1,2} e 3 exigiria selector == 2 — nenhum ocorre no Core. No nosso programa, o campo message_type de uma notificação HighLoad é sempre 2 no que o Core produz; 1 e 3 são ramos mortos do sender."
- [ ] R56-Q2-9: "Produtor de state_type=1 (item 1734) continua DESCONHECIDO mas com o censo fechado: os 14 sítios do dispatcher emitem {1,2,7,8,16,16,9,3,edi,5,5,14,14,r14d,ebp} — os únicos sítios de tipo 5 põem state_type 3 (0x38940) e 2 (0x38ba0); só os canais indirectos (0x32a20/0x3d0d0/0x3fdf0, tipo + payload opacos) o poderiam emitir, sem evidência de que o façam. No nosso programa, o consumidor aceita state_type 1/2/3 mas o emissor só produz 2 e 3."
- [ ] R56-Q2-10: "Wrapper 0x3fdf0: o argumento passado a 0x7d800 é morto (copiado para r13 em 0x7d835 e para 0x38(%rsp), nunca lido antes de r13 ser reescrito em 0x7dc88); a cadeia 0x3d0d0 tem 0 chamadores directos no Core; o trampolim 0x4aa40 não tem leitor no Core. No nosso programa, um parâmetro de callback nunca lido é vestigial e regista-se como tal em vez de se lhe atribuir um papel."
- [ ] R56-Q3-1 — `.node` traduz `AutoFocus` por FLAG (64) → id interno 4 (`CamAutoframe`); o id estático 29 é dado morto; via `.node` = grupo 1 (slot 1 → `0x8f150` → `0x7a7d0`); via preset = grupo 2 (entrada 15 → slot 3 → `0x8f610` → id 4). Confirmação 90%.
- [ ] R56-Q3-2 — Saída FACE_TRACK consumida dentro do próprio `Run` (`0x160ed0`) pelos sub-estágios `NvMaxine_NPP_RESIZE` (Run `0x15a790`, crop da cara) e `Upscale` (Run `0x15dcb0`); classes provadas por RTTI (`NvMaxineFaceTrack`/`NvMaxineFaceDetect`/`NvMaxineResize`/`NvMaxineUpscaler`/`NvMaxineTransfer`); nenhum leitor externo do rect +0x838/+0x810. Confirmação 95%.
- [ ] R56-Q3-3 — Blob rdx = handle opaco CUDA (nunca desreferenciado): Transfer Setup (`0x161f80`) guarda-o em +0x18 e passa-o ao Resize Setup (`0x15a670`), que resolve `cudaDeviceProp` e copia 7 campos para o Resize (+0x148/+0x14c/+0x150/+0x154/+0x158/+0x160/+0x164) e o ponteiro para +0x18/+0x140; erros -1002/-1003/-1999. Chamador do Setup do Transfer (runner) NÃO isolado entre os 514 `call *0x10(%rax)` — vai para a R57. Confirmação 70%.
- [ ] R56-Q3-4 — Constantes da família de parsers = IDs de função na tabela de despacho do loader CUDA (ex.: `cudaGetDevice` = 17, `cudaEventCreateWithFlags/Record/Destroy` = 134/135/136 consecutivos); descritor {nome, callback `0x1b0960`, id em +0x17, flag 1}, id passado em ecx ao método +0x8 de [singleton+0x98]; a tabela é construída em runtime (`0x1a0230`) — a enumeração exacta só existe na PDB. Confirmação 85%.
- [ ] R56-Q3-5 — As 5 cópias são copy-ctors de structs planas sem vtable/RTTI: `0x563c0` (struct de strings, +0xe8), `0x577a0` (slot de modo 0x130 B), `0x5d470` (morta, zero chamadores), `0x874a0` (sub-bloco 0x130 B), `0x876c0` (bloco de parâmetros 0x268 B; `0x878f0` = {byte, sub@+8, sub@+138}); nomes de classe-fonte só na PDB — DESCONHECIDO. Confirmação 70% (estrutural 100%).
- [ ] R56-Q3-6 — `0xffffe2b2` = -7502, nome DESCONHECIDO com prova do negativo: produtor `0x12f330`/`0x12f400` (probe VFG falhou); família privada -7502/-7503/-7514; fora do alcance do `NvCV_Status` público (~50 valores a partir de 0); `0x11db90` = resolvedor lazy de `NvCV_GetErrorStringFromCode`. Só a PDB/fonte do Broadcast o nomearia.
- [ ] R56-Q4-1 — prodid 253 mantém-se ~90% como AliasObj1400 (C642): `comp_id.txt` master (dishather, 10.077 linhas, relido 2026-12-07 22:56 UTC) confirma L10041 `00fd [AOb] VS2015+ (14.0+) # prodidAliasObj1400`; negativa nova: os builds exactos `00fd6f66` (28518, Core) e `00fd8987` (35207, psl) têm 0 ocorrências no master; RichPE `KNOWN_PRODUCT_IDS` continua por re-verificar (sem URL verbatim nesta ronda).
- [ ] R56-Q4-2 — regra do npad 75% → 80%: H2 (comprimento do movzbl) EXCLUÍDA — len 4 divide-se 23 com / 16 sem npad (0 indecodificáveis, bytes crus); H6 (alinhamento da instrução seguinte) EXCLUÍDA — mod 16/8 uniformes; Q1 re-verificado (1642 entradas apontam para o acesso, 0 para NOP); Q6 corrigido (movzbl fora da tabela seguido de nop 1/3691, mov 80/171362, movb 5/4632); correlação carga/store quantificada (cargas 348/503 com npad vs stores 7/221) sem ser o discriminador; discriminador final continua a ser a declaração `volatile` na fonte (só `.obj`/PDB/doc MSVC).
- [ ] R56-Q4-3 — campo 2 do cabeçalho volátil = `min_version`/`max_version` (2× uint16_t, LIEF): Core 14.29 → min=max=`0x8002`; psl/libcurl/setup 14.44 → min=max=`0x8003`; correlação campo 2 ↔ linker 7/7; vad (14.28, VS2019 16.9) sem metadado porque o `/volatileMetadata` só passou a ON por defeito no 16.10; leitura "versão da toolchain" 90% → ~95%; nomes exactos no winnt.h continuam sem leitura directa; bit `0x8000` em aberto.
- [ ] R56-Q4-3b — CORRECÇÃO (R55): o cabeçalho volátil do Core está em RVA `0x26f244` (VA `0x18026f244` no load config), não em `0x270c04` — `0x270c04` é a tabela de info; cabeçalho de 24 B `[0x18, 0x80028002, 0x26f25c, 0x19a8, 0x270c04, 0x50]`.
- [ ] R56-Q4-4 — +0x00 RESOLVIDO como `valid` (~95%): logger `0x1472c0` imprime `" | cached_valid: "` (`0x247cc0`) sobre `movzbl (%r15)` = +0x00 como byte, e `" | new_valid: "` (`0x247c38`) sobre o formato novo; mapa da cabeça da struct: +0x00 valid (bool), +0x04/+0x08 size (w×h), +0x0c format, +0x10 type, +0x14 planar (byte), +0x15 gpu_mem (byte); +0x16..+0x20 por fechar.
- [ ] R56-Q4-4b — CORRECÇÃO (R53-Q4-3 / itens 1453/1585): +0x0c/+0x10 NÃO são fps_num/fps_den — são format/type (defaults 30/1); a leitura "fps = 30/1" fica refutada pelas etiquetas do logger `0x1472c0`; corroborado pelo guia NvCVImage (type=1 é `NVCV_U8`; `NVCV_PLANAR`=1); o formato 30 não foi identificado a um nome (o guia não publica os valores do `NvCVImage_PixelFormat`).
- [ ] R56-Q4-4c — +0x14/+0x15 lidos como BYTES matam a hipótese DXGI_MODE_DESC para +0x14 (Format seria enum DWORD); Core não importa `dxgi.dll` (só `d3d11.dll`).
- [ ] R56-OL-1: O bloco de controlo de 12 B continua sem nome e sem número de canal — hipótese canal 1 a ~60%. Texto completo: "O bloco de controlo de memória partilhada (12 B: +0 estado, +4 reservado, +8 contador) continua sem nome semântico (0%) e sem número de canal (0%): a ponte cria os 4 canais na função 0x211200 (único chamador 0x20c231), cada um com o seu nome numa std::string membro da ponte (+0x8 frame, +0x28 6360 B, +0x48 controlo, +0x68 2072 B) — mas os valores dos nomes são montados em runtime e nenhum literal existe no binário. Tabela: frame (0x20d800 em 0x2113bd, objecto ponte+0x3208, tamanho calculado w×h×bpp/8); canal 2 = 6360 B (0x20d800 em 0x21148f, ponte+0x3218, garantia 0x2154d0 com 0x18d8) — 'Producer 2' PROVADO do lado do produtor ('Producer 2 size mismatch' em 0x21154f, a seguir ao teste cmp 0x18d8 em 0x21150d; 'Producer 2 invalid out ptr' no catch em 0x211cdd); controlo 12 B (0x20d800 em 0x211d92, ponte+0x3228, handshake 0x20d660 em 0x211dfb com r8d=12, sem garantia de tamanho e sem descritor 0x20d280); canal 3 = 2072 B (criador DIFERENTE 0x210130 em 0x211ef4, ponte+0x3298, garantia 0x2154d0 com 0x818). Não existe 'Producer 3' no Core (contagem strings: Producer 1 ×1, Producer 2 ×3, sem número ×7, Producer 3 ×0); o Consumidor 1 do vcam não tem verificação de tamanho/nullptr (só 'Initialize Exception' em 0x55fc6 e 'Resource Invalidated' em 0x16340). Hipótese: o controlo é o canal 1, ~60% (eliminação + ausência de size-check no Consumidor 1 + inexistência de Produtor 3); alternativa ~40%: o Produtor 1 é o canal de frame e o controlo é um canal SEM número. O que o resolveria (nome do +4 e número do canal) só existe em PDB/fonte, que não temos. No nosso programa: cada canal SHM tem o seu tamanho fixo verificado nos dois lados (produtor garante, consumidor rejeita com erro próprio se diferir); o canal de controlo (12 B) não tem verificação de tamanho — só o contador em +0x8 é lido; e os canais de dados e o de controlo usam mecanismos de criação diferentes (garantia de tamanho vs handshake)." Fonte: R56-OLHOS.md OL-1 (tabela de criação e Produtor 2 = 6360 B 100%; nome e número do canal DESCONHECIDOS).
- [ ] R56-OL-2: O sítio da chamada virtual do setter continua DESCONHECIDO — limite confirmado por intersecção por função (0 sobreposições). Texto completo: "No original, o setter virtual da sensibilidade (slot 3 da vtable do gaze, 0x13cd00, com clamp −1→3, <2→2, >6→6) continua sem sítio de chamada identificável: nesta ronda, além da exclusão da R55 (132 sítios call *0x18 revistos com a origem de rcx/rdx nas 40 instruções anteriores — 0 com lea 0x2668/lea 0x1a8), fez-se a intersecção POR FUNÇÃO sobre as 577 520 instruções do Core — 132 sítios call *0x18 em 72 funções, 58 sítios call *0x30 (slot 6) em 42 funções, 20 sítios lea 0x1a8 (params) em 13 funções, 24 sítios lea 0x2668 (objecto do gaze) em 16 funções — e TODAS as intersecções são VAZIAS: nenhuma função contém ao mesmo tempo uma chamada virtual de slot 3/6 e um lea do objecto ou dos params. E os 24 sítios lea 0x2668 passam o objecto do gaze como this a chamadas DIRECTAS a membros concretos (0x76840, 0x774e0, 0x79e80, 0x79ea0, 0x7e890, 0x7e8d0, 0x78f80, 0x7d800, 0x7e120, 0x7d390, 0x7a670, 0x88820, …), 0 chamadas indirectas nas 80 instruções seguintes — o manager usa o tipo concreto, nunca a vtable. A chamada virtual só pode vir do código genérico de efeitos (lista de INvMaxineEffect*), que recebe o efeito e os params como argumentos ou os carrega de um contentor. No nosso programa: aplicar a sensibilidade por UM setter único com o mesmo clamp chamado a partir do dispatch de config (UI/ficheiro), e NUNCA escrever directamente no campo do objecto. O sítio exacto no original fica DESCONHECIDO até descompilação Ghidra (bloqueada por RAM) ou trace em runtime no Windows (A16). Custo: zero por frame." Fonte: R56-OLHOS.md OL-2 (sítio DESCONHECIDO, 0%; limite 100% por dois métodos independentes).
- [ ] R56-OL-3a: Os setters 'irmãos' pertencem a outros efeitos — a interface é uma vtable de params comum (slot 3 = SetParam, slot 4 = GetParam) sobre uma struct partilhada. Texto completo: "Os três setters vizinhos do setter da sensibilidade NÃO são do gaze — são os SetParams (slot 3 da vtable) de outros efeitos, provados por RTTI + slots lidos de .rdata no registo de 11 descritores de 0x80 B em 0x180247400–0x180247a00 (cada um: RTTI locator + vtable de 7 slots + tabela 2 de 8 slots + nome inline): 0x13cd50 é o slot 3 de NvMaxineVignette (RTTI .?AVNvMaxineVignette@@, vtable 0x180247950; três floats params+0x2c/+0x30/+0x34 → obj+0x314/+0x318/+0x31c com sentinela −1,0f e defaults exactos 0,6625 / 1,0 / 0,75, mais o byte params+0x38 → obj+0x310); 0x13ccc0 é o slot 3 de NvMaxineDenoising (vtable 0x180247830; float params+0x4 validado por 0x1668f0, erro via logger 0x13c630); 0x13cdc0 é o slot 5 da tabela 2 de NvMaxineAIGS (byte de argumento → obj+0x190). Os outros SetParams: AIGS 0x13cc40 (byte params+0x1 → obj+0x1d8), Blur 0x13cc50 (float params+0x4, sentinela −1,0 → default 0,5, clamp [0,1] por fminf/fmaxf, obj+0x134 = v e obj+0x130 = v×14,0+1,0), FaceTrack 0x161990 (float params+0x8 → obj+0x84c), Relighting 0x16e570 (lê params+0x160). A struct de params partilhada tem 720 B (0x2d0, alocados em 0x20e70 em 0x20edb) — o valor '0x90 B' da R54 referia-se à struct de entrada em stack de 0x33830. A tabela 2 é uma segunda interface de recurso: [3] é um predicado falso (0x11030) para os 10 efeitos e verdadeiro (0x31770) SÓ para o gaze; [7] escreve um dword em obj+0x14 (0x129ce0); [4]/[5]/[6] são setter-de-ponteiro / setter-de-bool / reset, só para AIGS, Blur e Relighting. No nosso programa: UM setter por grupo de parâmetros, todos sobre a mesma struct de config partilhada; parâmetros opcionais usam a sentinela −1,0 com default (0,6625/1,0/0,75 para a vinheta; 0,5 para o blur); o Blur guarda o valor cru e um derivado (v×14+1); o getter da vinheta NÃO devolve o byte +0x38 (assimetria a copiar com cuidado)." Fonte: R56-OLHOS.md OL-3 (atribuição por classe e corpos 100%; semântica dos floats da vinheta ~60%).
- [ ] R56-OL-3b: A cadeia setter → NvAR está provada com os nomes dos parâmetros — setup incondicional + lazy dirty-apply. Texto completo: "No original, o valor da sensibilidade escrito pelo setter (obj+0x1a8, com o byte dirty obj+0x1ac = 1) chega ao NvAR por NvAR_SetU32 com o nome exacto 'NvAR_Parameter_Config_EyeSizeSensitivity' (string em 0x180249fe0), por dois caminhos: (1) setup, fn 0x1672a0 slot 2 — aplica sempre (0x167e7f: mov 0x1a8(%r14),%r8d; 0x167e86: lea do nome; 0x167e8d: mov 0x150(%r14),%rcx = handle NvAR; 0x167e94: call 0x155670), tal como EnableLookAway (0x16805c–0x168072, nome em 0x18024a038) e Landmarks_Size (0x167c49) e ModelDir (0x15f2ad, 0x167647) e Temporal (0x15f94c); (2) lazy, fn 0x168a60 slot 6 — só aplica se obj+0x1ac ≠ 0 (0x1696f6: cmpb $0x0,0x1ac(%rdi); 0x169703–0x169718: mesmo SetU32). O wrapper 0x155670 (191 B, 6 chamadores) resolve NvAR_SetU32 por GetProcAddress (IAT 0x1802291e8 = KERNEL32.dll:GetProcAddress; nome 'NvAR_SetU32' em 0x180249050; ponteiro em cache em 0x1802c4c48; erro −11 = 0xfffffff5 se a DLL não estiver carregada) — a DLL NvAR é carregada sob demanda, não por import directo. O nome de contexto nos logs de erro é 'GazeRedirection' (0x180247938, o nome do descritor no registo). No nosso programa: separar a escrita do parâmetro (setter barato, só marca dirty) da aplicação (apply que empurra para o motor só quando o grafo pede / quando dirty); e resolver as funções do motor por nome, com erro próprio se o motor não estiver carregado. Custo: zero por frame no caminho do setter; um SetU32 por parâmetro sujo no apply." Fonte: R56-OLHOS.md OL-3 (cadeia 100%).
- [ ] R56-OL-4: A rede redesenha o olhar (encoder-decoder generativo) e só depois mistura o patch — terceira fonte pública (NGC). Texto completo: "A página NGC do modelo Eye Contact descreve o mecanismo assim: 'The Maxine eye contact model estimates the gaze direction in an eye patch around the eyes and synthesizes a redirected gaze with a disentangled encoder-decoder network, then blends the corrected eye patch back into the original frame.' — ou seja, o olhar é SINTETIZADO (redesenhado, não deformado) por uma rede encoder-decoder e o patch corrigido é depois misturado (blend) no frame original. Isto corrobora de fonte oficial a ordem REDESENHAR do Silvio e o modelo dos DOIS blends (o do patch, dentro do modelo, e o do grafo, compositor terminal). No nosso programa: o Path A ('iris transplant') continua a ser a nossa aproximação CPU do redesenho — amostrar a textura real da íris do frame e re-renderizá-la centrada — porque nenhuma rede generativa pública com pesos e licença permissiva existe pronta a usar em CPU (R46/R53, mantido); o feather final continua a ser o do patch inteiro (um patch, um halo — R55-OL-4). E a gama efectiva é 2–6, default 3 (binário + NIM actuais); a gama 2–5 do guia do AR SDK v0.8.2 (Dez 2023) está suplantada." Fonte: R56-OLHOS.md OL-4 (blend 85%; redesenho generativo corroborado por 3 fontes públicas).
- [ ] R56-OL-5: O halo é POR PATCH — o refinamento em vídeo real fica para a fase de protótipo, com a lista de medições. Texto completo: "No original há UM patch 256×64 com os dois olhos juntos e UM halo à volta do rect desse patch — não há halo por olho (um só parâmetro eye_size_sensitivity 2–6, uma só região 'around the eyes'; a NGC confirma que o que se mistura é 'the corrected eye patch' inteiro). Regra: halo(s) = w × (0,25 + 0,25 × (s − 2)) para fora dos quatro lados do rect do patch (W = 5w, H = 1,25w), alfa de 1 para 0 ao longo do halo; 0,25w em s=2 … 1,25w em s=6, 0,50w por defeito em s=3 (progressão linear é ESCOLHA NOSSA). O refinamento empírico está BLOQUEADO (A16 + ordem de não compilar) e fica para a fase de protótipo, com esta lista de medições: (1) visibilidade da costura por ângulo de olhar (0°–30°, passos de 5°) junto a cada olho, para cada s; (2) se a progressão linear do halo esconde a costura em todos os ângulos ou é preciso um passo não-linear; (3) assimetria da costura por olho (o olho do lado do olhar mostra mais a costura?); (4) custo em ms/frame do feather do patch inteiro vs. por olho, dentro do orçamento <33 ms/frame. No nosso programa: um patch, um halo — mesmo que o Path A ('iris transplant') redesenhe cada olho separadamente dentro do patch, o feather final é o do patch inteiro, não um por olho." Fonte: R56-OLHOS.md OL-5 (estrutural 85%; empírico 0%, bloqueado).
- [ ] R56-OL-3-CORR1: O 1.º default da vinheta é 0,6625 (não 0,66). Texto completo: "O primeiro default dos três floats do setter da vinheta (0x13cd50, slot 3 de NvMaxineVignette) é 0,6625 — o float em 0x180247af0 é 0x3f29999a = 0,6625000238418579 — e não 0,66 como registado na R55. Os outros dois defaults mantêm-se: 1,0 (0x180232038) e 0,75 (0x180247af4 = 0x3f400000). No nosso programa: usar 0,6625 como default do 1.º parâmetro da vinheta." Fonte: R56-OLHOS.md Correcção 1 (100%).
- [ ] R56-OL-3-CORR2: Os setters 'irmãos' são de outros efeitos, não do gaze. Texto completo: "Os três setters vizinhos do setter da sensibilidade (0x13cd00) pertencem a outros efeitos — provado pelo registo de 11 descritores em 0x180247400–0x180247a00 com os RTTI resolvidos: 0x13cd50 é o slot 3 (SetParam) de NvMaxineVignette (RTTI .?AVNvMaxineVignette@@, vtable 0x180247950); 0x13ccc0 é o slot 3 de NvMaxineDenoising (vtable 0x180247830); 0x13cdc0 é o slot 5 da tabela 2 de NvMaxineAIGS (byte → obj+0x190 do objecto AIGS). A R55 agrupou-os como 'família do setter da sensibilidade' pela proximidade de endereços (0x13c9xx–0x13cdxx) e pela forma (folhas sem chamadores directos); a família real é a dos SetParams da interface comum (slot 3 de cada efeito), um por efeito, sobre a mesma struct de params partilhada. No nosso programa: nada muda na regra (um setter por grupo de parâmetros, com clamp/sentinela) — só a atribuição: os três floats com defaults 0,6625/1,0/0,75 são da vinheta, o float validado é do denoising, o bool em +0x190 é do AIGS." Fonte: R56-OLHOS.md Correcção 2 (100%).
- [ ] R56-OL-3-CORR3: A struct de params partilhada tem 720 B, não 0x90 B. Texto completo: "A struct de params partilhada pelos SetParams (slot 3) de todos os efeitos tem 720 B (0x2d0, alocados por operator new em 0x20e70, 0x20edb) — e não 0x90 B como registado na R54: o campo mais alto usado por um SetParam é +0x160 (Relighting, 0x16e570), o que por si só já excede 0x90 B. O valor '0x90 B' referia-se à struct de entrada em stack de 0x33830 (campos em rsp+0x24–0x40), não à struct partilhada. Mapa dos campos provados: +0x1 byte (AIGS), +0x4 float (Blur e Denoising), +0x8 float (FaceTrack), +0x2c/+0x30/+0x34 floats e +0x38 byte (Vignette), +0x3c int e +0x40 byte (gaze), +0x160 byte (Relighting). No nosso programa: a struct de config partilhada tem de comportar todos os efeitos (720 B no original) — um só objecto de config, com um campo por efeito, passado por ponteiro a cada setter." Fonte: R56-OLHOS.md Correcção 3 (85%).
- [ ] R56-OL-3-CORR4: O Blur deriva um campo v×14+1 (default 0,5). Texto completo: "O SetParam do Blur (0x13cc50, slot 3 de NvMaxineBlur) faz: se params+0x4 == −1,0 (sentinela), usa o default 0,5 (float em 0x18023e34c); senão aperta v a [0,1] por fminf/fmaxf (thunks 0x1df29a/0x1df2a0 → api-ms-win-crt-math-l1-1-0.dll); guarda obj+0x134 = v (valor cru) e obj+0x130 = v × 14,0 + 1,0 (multiplicador 14,0 em 0x180247af8 = 0x41600000; +1,0 de 0x180232038) — ou seja, um campo derivado na gama 1,0…15,0, provavelmente um raio/tamanho (nome semântico por confirmar). O 0,75 que a R55 associou a este sítio é o 0x180247af4, o 3.º default da vinheta. No nosso programa: o blur guarda o valor cru e um derivado (v×14+1); o default do blur é 0,5." Fonte: R56-OLHOS.md Correcção 4 (constantes 100%; semântica do derivado 90%).
- [ ] R56-GR-1: **Censo completo do pacote: 36 PEs, 16 807 nomes RTTI, 570 acertos por palavra-chave — zero nomes de holder/bloco (item 1691, 0%).** A R55 varreu 9 PEs; o instalador tem 36 PEs por cabeçalho `MZ` (27 novos: `opencv_world4100.dll` 3 943 nomes, `NVIDIA Broadcast.exe` 1 859, `NVI2.dll` 1 851, `NVI2UI.dll` 629, `vk_swiftshader.dll` 557, `NvInstallerUtil.dll` 463, `NVPrxy32/64.dll` 270 cada, `MSVCRTExt.dll` 264, `dxil.dll` 229, `dxcompiler.dll` 190, `NvBroadcastMCP.exe` 101, `NvBroadcastInstallerOTAUtility.exe` 110, `ffmpeg.dll` 78, `libEGL.dll` 72, `libGLESv2.dll` 110, `d3dcompiler_47.dll` 11, `vc_redist` 10 cada, `nvrtxaudcap32v.dll` 4, `.sys`/`libcrypto`/`libssl` 0). Com o padrão correcto (`\.\?A[UVW]`, corte no primeiro `@@`, únicos): total por ficheiro 16 807 (inclui 2 pares duplicados contados 2×; 34 PEs distintos). Varrimento de 14 palavras-chave: 570 acertos — todos falsos positivos (OpenCV `Holder`/`MetadataHolder`/`View`, Perfetto `ProducerImpl`, protobuf `DescriptorProto`, UI do instalador `CPlaceholderCtrlClass`, `ExceptionHolder`, `shared_ptr`); `outputbridge` só no Core; `producer` fora do Core só no Perfetto do Electron. Varrimento literal nos 265 ficheiros: `NvBroadcastCore.pdb` 1 ficheiro/1× (o próprio CodeView), GUID em texto 0×, GUID binário 1×, `Output Bridge Shared Memory Producer` 1 ficheiro/14×, `SharedMemoryProducer` 0×, `VDC Monitor` 1 ficheiro/3×, `OutputBridge` 1 ficheiro/11×. Lista em `r56_allpe_kw14.txt`. Resolver só com PDB/fonte.
- [ ] R56-GR-2: **Rota web fechada: GUID sem índice público e servidor de símbolos da NVIDIA não distribui PDBs (item 1691, 0%).** Busca por `"NvBroadcastCore.pdb"`: o NVIDIA Driver Symbol Server (`driver-symbols.nvidia.com`) só hospeda binários de drivers — o documento da NVIDIA diz "no PDBs will be distributed on this server" (confirmado pelo bug 1552269 da Mozilla) e cobre drivers, não a aplicação Broadcast. Busca pelo GUID `395b8162-9a09-2543-a9f2-d76832bbec34` (com/sem hífens): zero resultados relevantes. Busca por `"Output Bridge Shared Memory Producer"` / `"Shared Memory Consumer VDC Sem"`: zero acertos literais (só docs genéricos NvSci do Drive OS, outra pilha). Os nomes só existem no `NvBroadcastCore.pdb` (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1) ou na fonte.
- [ ] R56-GR-3: **Papel exacto de `0x212270` FECHADO: é o ciclo do VDC Monitor — Video Data Consumption (item 1691, ~90%).** `0x212270..0x212a4c` (2 012 B) vigia se o consumidor está a consumir os frames do produtor, numa thread própria: publish (`0x211e51`, único `lea` de `0x212190`) → helper `0x20d1f0` → `_beginthreadex` (thunk `0x1df1f8`, IAT `0x229970` verificada por nome) com stub `0x16610` → wrapper `0x212190` (único chamador E8 de `0x212270`) → monitor; o objecto thread (16 B `{HANDLE, id}`) fica em prod+0x3288 e nunca tem join no Core. Strings de log (prefixo `[OPBRDG] `): L396 `Waiting for video data consumption`, L412 `Video data consumed -- sink is active` (1×/300), L424 `Sink is active, but video data not produced for a short duration -- try start streaming again`, L430 `Video data not consumed for a short duration`, L450 `Video data consumed after short inactivity -- sink is active` (1×/300), L455 `Video data not consumed for a long duration`, L401/437/458 `Failed to wait for video data not consumption, break...`, wrapper L375 `VDC Monitor function function exited with status: ` (sic) e L377 `Null context passed to VDC Monitor function`. Máquina de estados em prod+0x3290 (setter `0x2138e0`, 58 B; únicos escritores: ctor = 0, entrada do monitor = 1, setter só de dentro do monitor): 1 = bloqueio à espera do primeiro consumo → 3; 3 = streaming, espera temporizada, ao expirar → 2 + reap de consumidores mortos (`0x213e80`); 2 = inactividade curta, ao consumir → 3, ao expirar → 1. Retorna −609 (`0xfffffd9f`) se o bloco de 40 B é nulo à entrada, 0 quando a flag de paragem `[prod+0x3280]` é posta. Residual: confirmação em runtime (A16) e os nomes semânticos dos campos de timeout +0x18a8/+0x18ac.
- [ ] R56-GR-4: **Semântica da espera do monitor provada (100% estática): `0x20e0a0` devolve `true` = consumiu / `false` = expirou; `0x20dc80` é a aquisição bloqueante (item 1691).** `0x20e0a0(&slot, &deadline)`: `*rcx` = `[bloco]+8` = endereço do contador `[view+8]`; deadline `INT64_MAX` → aquisição bloqueante + `true`; senão tenta `lock cmpxchg` (decremento atómico, 0x20e123) → `true` se conseguir; senão ciclo até ao deadline (conversão FILETIME com `0x19db1ded53e8000`, backoff `pause` → `SwitchToThread` → `Sleep(0/1)`, QPC para o spin) → `false` (`xor %al,%al`, 0x20e4d7). `0x20dc80`: gira a decrementar o contador com o mesmo backoff, sem deadline (usado pelo estado 1 e pela via rápida da espera). `0x20ea50` = `time_point + dias` com saturação (× `0x141dd76000` = 1 dia em ns — tick de 1 ns). `0x2147a0` = `now` do relógio de sistema (`GetSystemTimeAsFileTime` + conversão civil). IAT verificada por nome (427 importações em `r56_iat.txt`).
- [ ] R56-GR-5: **Os timeouts do monitor são ZERO e a recuperação L424 está morta nesta build (item 1691, ~85%).** `[prod+0x18a8]` e `[prod+0x18ac]` são zerados pelo ctor (`memset(prod+0x88, 0, 0x3110)`, 0x20f1f6; `memset` IAT `0x2296f0` verificada por nome) e nunca mais escritos em código do bridge: +0x18ac tem 0 escritores em todo o Core; +0x18a8 só em 3 funções da região do gestor (`0x7fce0`/`0x88c80`/`0x8d200`), excluídas pelo censo de marcadores (0× `0x3290(`/`0x18ac(`/`0x3b20(`; `0x8817d` é o enable do bloco 21 em `0x87ec0`). Consequência: os deadlines dos estados 2/3 colapsam para `now` (timeout 0 µs) — a espera é uma única tentativa não-bloqueante de consumo por iteração (polling apertado, sem `Sleep` no caminho de expiração). `[prod+0x3b28]` (última actualização de Conf) nunca sai do sentinela distante (`INT64_MAX−1 + −2 dias`, posto pelo ctor em 0x20f316–0x20f361) porque o seu único escritor, `0x21391a` (`Updating Output Bridge Conf`), não tem nenhuma referência no Core (0 E8, 0 `lea`, 0 qwords) — código morto; logo o ramo L424 (`try start streaming again`) nunca dispara. Em contraste, `[prod+0x3b20]` (último frame produzido) É actualizado pelo `UpdateData` `0x213b80` a cada Push Frame (único chamador 0x20c793).
- [ ] R56-GR-6: **Saída do monitor: o destrutor põe a flag de paragem e acorda a espera (item 1691, 100% estática).** O destrutor do produtor é `0x2102a0` (`Entered Destructor of Output Bridge Shared Memory Producer`, L565; 3 chamadores E8: `0x20bff6` no dtor do bridge, `0x20c1fd`/`0x20c20f` nos erros do Initialize). Ele põe a flag de paragem com `xchg %al,0x3280(%rdi)` (al = 1, em 0x210420; a outra flag `+0x3294` em 0x210323) e a seguir faz `lock incl 0x8(%rax)` sobre `[prod+0x3228]` (0x210426–0x210435) — incrementa `[view+8]` uma vez para acordar o monitor bloqueado, que observa a flag e sai com 0. A thread nunca tem join no Core (prod+0x3288: só ctor = 0 e store no publish). Publish cria 3 descritores de 40 B; o monitor usa só `[prod+0x3228]`; `[prod+0x32a0]`/`[prod+0x32a8]` são desmontados pelo destrutor.
- [ ] R56-GR-7: **Consumidor confirma o VDC: "VDC Sem" + "VDC App Tracker" com os dois contadores no vcam (item 1691, 100% strings / ~90% objecto).** O vcam (x64 e x86, strings idênticas) tem `Shared Memory Consumer VDC Sem Initialize Exception: ` (fileoff `0x5a178`) e as strings do app tracker (`Video data consumption app tracker current process id: ` `0x5a200`, `... updating num DLL loaded: ` `0x5a2e8`, `... updating num apps streaming active: ` `0x5a390`, e os dois `... already zero` `0x5a330`/`0x5a3e0`), mais `Shared Memory Consumer 1/2/3` e `Shared Memory Mapped Region Size Mismatch!` / `... Address Null`. Do lado do produtor, o tracker é o objecto em `[prod+0x3ac8]`: o reaproveitador `0x213e80` (só chamado do monitor, 0x21261b) valida as duas listas de PIDs — streaming active (+0x414/+0x418) e DLL loaded (+0x10/+0x14) — com `OpenProcess` (IAT `0x229318`) + `GetExitCodeProcess` (IAT `0x229090`), removendo os mortos (`PID no longer valid: `, exit ≠ `0x103` STILL_ACTIVE); devolve 0 ou −613 (`0xfffffd9b`). O sítio de incremento de `[view+8]` no vcam fica por rastrear (R57).
- [ ] R56-GR-8: **Inventário do pacote (100%): 36 PEs, 0 PDB, duplicados com `.text` idêntico, 21 CodeViews RSDS (item 1691).** Extracção completa do instalador (265 ficheiros, 701 MB): 0 `.pdb`/`.map`/`.dbg`. CodeView: 23 PEs com directório de debug, 13 sem, 21 com RSDS (inventário em `r56_codeview.json`); Core re-verificado na cópia extraída (`NvBroadcastCore.pdb`, GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1; SHA256 do Core `f0963aec…0908f`, byte-idêntico à referência); nenhum PE referencia `NvBroadcastCore.pdb` além do próprio Core. Duplicados (`MaxineThinClientExt.dll`, `opencv_world4100.dll`) com `.text` byte-idêntico (SHA256 `.text` `7b424871b0e97e0c` / `45e402a22d37494c`) — diferenças só de cabeçalho/cauda (562 B / 5 751 B), nenhuma informação nova.
- [ ] R56-OT-1: "Item 1740 (USE_APP_PATH): o ramo é INALCANÇÁVEL na configuração enviada — nada no pacote define NV_VIDEO_EFFECTS_PATH (0 ocorrências ASCII/UTF-16LE em 17 ficheiros extraídos + 4 extraídos nesta sessão: launch_broadcast.ps1 só lança o exe com --launch-hidden; .nvi, app.asar, .node, .json/.yaml: 0); só corre se o utilizador definir a variável manualmente. Com a variável definida e o sistema de ficheiros normal, o desfecho é determinístico: loader 0x11a650 rejeita '\\NVVideoEffects.dll' em GetFileAttributesW com erro 126 (ERROR_MOD_NOT_FOUND, 0x11a7ab), 0x11cb30 constrói a mensagem '[OFEFCT] An error occured while loading nvvfx dll. Error = 126. Path = \\NVVideoEffects.dll' + 'nvvfx LL done.' e devolve NULL."
- [ ] R56-OT-2: "Item 1740 (propagação do NULL): o inicializador 0x11cac0 guarda o HMODULE no slot 0x1802c4238 (correcção: R55 dizia 0x2c4608); 18 wrappers preguiçosos (0x11db90–0x11e7f3) resolvem NvCV_GetErrorStringFromCode + 17 NvVFX_* (AllocateState, CreateEffect, CudaStreamCreate/Destroy, DeallocateState, DestroyEffect, GetU32, GetVersion, Load, Run, SetCudaStream, SetF32, SetImage, SetObject, SetStateObjectHandleArray, SetString, SetU32); 17 devolvem -11 (NVCV_ERR_LIBRARY) com o ponteiro em cache NULL; só o wrapper de GetErrorString salta para a tabela local 0x11d0b0. O cache do directório 0x2c4030 só é consumido pelo wrapper de NvVFX_Load (0x11e1b1, SetDllDirectoryW antes da chamada)."
- [ ] R56-OT-3: "Item 1740 (caso patológico): se C:\\NVVideoEffects.dll existisse, o loader faria verificação de assinatura Authenticode (0x11a920: crypt32.dll + CryptQueryObject/CertFindCertificateInStore/CryptMsgGetParam/CertGetNameStringA, caminho alternativo para CERT_E_CHAINING 0x800B010A) e o logger 0x118110 decidiria prosseguir (devolve 1, regista '*** Signature override detected...') ou abortar (devolve 0, NULL) — só observável em runtime no Windows (A16)."
- [ ] R56-OT-4: "Item 1392: nome de 0xffffe2b1 continua DESCONHECIDO (0%), mas a tabela LOCAL de NvCV_GetErrorStringFromCode (0x11d0b0) está agora esgotada: 40 códigos -39..0 com strings (excepto -2, sem string), especiais -40, -1002, -1700, -1719, -1801 (codificação CUDA -1000-cudaError), omisso 'NvCV error string unavailable' (0x244650); -7503 cai no formatador COM 0x19d7e0(6503), cujo resultado só o runtime decide; resolver só com NVVideoEffects.dll + NvCV_GetErrorStringFromCode(-7503) em runtime no Windows (A16)."
- [ ] R56-OT-5: "Item 1392 (exclusão do .exe): os 14 padrões b1 e2 ff ff em 'NVIDIA Broadcast.exe' são falsos positivos — 13 são deslocamentos rel32 de call/jmp/lea no .text do Chromium e 1 é uma entrada (-7503) de uma jump table de switch no .rdata (corrida monótona -7037..-8507, 100+ entradas); 0 ocorrências no .node; as 18 ocorrências reais são todas no Core. CORRECÇÕES C-OTA-1..C-OTA-4: (1) o va2off da R55 lia VAs para lá do rawsz do .data (0x7000, fim 0x2b3000) como bytes da secção seguinte — os valores de guard/HMODULE da R55 são inválidos, o conteúdo inicial real é 0; (2) o slot do HMODULE é 0x2c4238, não 0x2c4608; (3) NvCV_GetErrorStringFromCode é um wrapper local (ordinal 37, RVA 0x11db90 em .text), não um forwarder PE; (4) são 18 call sites de 0x11cac0, não 19."
- [ ] R56-PQ-1 — HandlerData[0] do `__GSHandlerCheckEH` é o cabeçalho do FuncInfo EH4 empacotado: `(FuncInfo_RVA << 8) | flags_byte`; low byte `0x28` em 582/640; `(HD[0]>>8)` = HD+9 (388/640) ou bloco partilhado (95%).
- [ ] R56-PQ-2 — Dword em HD−4 é o cookie-offset GS | flags (bit 0 dispatch, bit 1 unwind, bit 2 aligned), verificado 5/5 contra prólogos (`0x1c590` `0xCF2`, `0x1030` `0x932`, `0x5eb90` `0xB2`, `0x502e0` `0x72`, `0xdf4d0` `0x8a`) (100%).
- [ ] R56-PQ-3 — Paradoxo: handlers `0xcf7f8`/`0xcf77c`/`0xd0948` calculam endereços inválidos a partir do HandlerData medido (`[HD+4]`=`0x13addc00` ≠ cookie `0xCF0`; `[HandlerData]`=`0x13aaf928` > SizeOfImage; DOS header lido como cookie-offset) — explicação pendente (mismatch compilador/CRT ou handlers latentes).
- [ ] R56-PQ-4 — Correcção: `0xfebc8` é uma 2.ª variante de `__GSHandlerCheckEH` (chain para `0xd08c0`); `0xd08c0` é o verdadeiro `__CxxFrameHandler3` (formato antigo); checks `0xE06D7363`/`0x19930520` estão em `0xd0a30`, não em `0xd0948`.
- [ ] R56-PQ-5 — Handler `0xd193c` (79 fns): tabela de entradas de 16 B (IP range + filter/handler RVA), HandlerData = inteiros pequenos (1/2/4); nome exacto por atribuir (R57).
- [ ] R56-PQ-6 — Nomes das chaves 24/38: DESCONHECIDO — sem UI antiga e sem PDB no instalador (0× `.pdb`, 265 ficheiros); `main.js` ofuscado (0 linhas); dispatcher sem caso nomeado; op-1 do worker envia payload de 24 B sem nome.
- [ ] R56-PQ-7 — Excepção C++ a escapar do `.node` termina o processo main do Electron e não é reportada pelo crashpad (N-API cru sem wrapper, 0 catch nos callbacks, sem `napi_fatal_exception`, sem `uncaughtException`, sem `crashReporter.start()`, sem `crashpad_handler.exe`) (95%; residual A16: mecanismo exacto de terminação ao nível do SO).
- [ ] R56-PQ-8 — Instalador: 265 ficheiros; `"NVIDIA Broadcast.exe"` 210.908.272 B; `app.asar` 109.414.492 B; `crashpad_handler.exe` 0, `.pdb` 0, `electron.exe`/`node.exe` 0.
- [ ] R56-RG-1a: Identidades comportamentais dos 5 órfãos (sem nomes): trio {6, 16, 24} interactivo — o `bt 0x1010040` (bits {6,16,24}) no caminho disable e os casos enable (6 exige 16 ou 24; 16 exige 6; 24 exige 6) sintetizam um override de índice 23 (byte original, +4 = 0x17, +8 = 1, strings do bloco 6, parâmetros do bloco 16 ou 24, 24 sobrepõe-se ao 16) reescrito em `*r15`; índice 22 é membro do grupo 4 do validador mas não participa no trio; índice 23 é um efeito DERIVADO (o conversor devolve 0 para 23; o bit 0x1000000 nunca entra na máscara por `0x87ec0`). Dois refcounts com mutex no objecto de parâmetros: {lock `0xbc68`, contador `0xbc5c`} para o índice 6 (`0x90d20` inc / `0x90830` dec, 65 B cada) e {lock `0xbd60`, contador `0xbd0c`} para 16/24 (`0x90d70` inc / `0x90880` dec, 65 B cada); o caso 23 manipula ambos (enable chama `0x90d70` e incrementa `0xbc5c`; disable chama `0x90880` e decrementa `0xbc5c`). Os NOMES continuam DESCONHECIDOS — só fonte/PDB ou config do servidor resolvem.
- [ ] R56-RG-1b: Switch pós-máscara de `0x88c80` (`0x8aaaf`, jump table `0x8d01c` / byte table `0x8d03c`, índices 0–24, descodificada por inteiro): 0/1/2 → `0x8aad9`; 3/4/5/7 → `0x8b147`; 6 → `0x8b5e9` (próprio, handlers de refcount `0x90d20`/`0x90830`); 8/9/10/12/13/14/15 → `0x8b630`; 11/17/18/19/20/21 → `0x8ce93` (erro, `r13d = -40`) — exactamente os efeitos nomeados sem conversor (bg_remove, vignette, video_denoise, VSR, VFG) + buraco 19; 16/24 → `0x8c3a6` (partilhado, handlers `0x90d70`/`0x90880`); 22 → `0x8c3ed` (próprio, sem refcount); 23 → `0x8c3fc` (próprio, manipula os dois contadores). Head switch de `0x88c80` (`0x8cff4`/`0x8d004`, índices 0–21): 0/1/2 → `0x88d25`; 3/4/5/7 → `0x89165`; 6/10/16/19 → `0x8a297` (retorno directo); 8/9/11/12/13/14/15/17/18/20/21 → `0x89689`.
- [ ] R56-RG-2: GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` continua **DESCONHECIDO** — 6.ª pesquisa web (2026-12-07 ~22:55 UTC) com 0 resultados relevantes (mesmo ruído NCBI CDD/DataONE/EGA); censo no pacote completo desde a R55 (literal 1× em exactamente 3 binários, LE 0× em todos); só fonte/PDB resolve.
- [ ] R56-RG-3: Texto literal de `ksproxy.h`/`ks.h` continua **NÃO recuperado** — 2 pesquisas novas nesta ronda (repo Microsoft no GitHub; texto do header) sem via legítima (só ReactOS/GPL, excluído por A8, não aberto, e páginas Learn com as assinaturas); a ordem **Set(3)/Get(4)/QuerySupported(5)** mantém-se a 100% (vtable do vcam + 4 fontes publicadas, inalterado); só um Windows SDK instalado numa máquina Windows resolve o literal.
- [ ] R56-RG-4a: Override de `0x8a467` → `0x87ec0` (item 1753, POR INTEIRO): `rdx` = cópia (copy-ctor `0x577a0`, 556 B) da struct de update `*r15` (2.º argumento de `0x88c80`) para `rbp+0x1c70`; struct ≥ 0x12c B — byte +0 (enable), int +4 (índice 0–25), ints +8/+0xc, 0x60 B +0x10…+0x70, duas `std::string` +0x70/+0x90, 0x20 B +0xb0…+0xd0, double +0xd0, dwords +0xd8…+0xec, bytes +0xf0…+0xf6, dword +0xf8, 16 B +0xfc, double +0x10c, bytes +0x114…+0x117, dwords +0x118…+0x128; `0x87ec0` tem 1 único chamador (`0x8a467`, verificado por grep) e consome o override (limpa as duas strings por `0x23c40`, 169 B, 71 call sites — limpa +0x70 E +0x90); devolve 0 se o validador devolver 3, senão −901 (`0xfffffc7b`).
- [ ] R56-RG-4b: `0x74ba0` (574 B) com a máscara (item 1753, POR INTEIRO): constrói `std::vector<qword>` com os bits isolados postos da máscara (bits 1…24, 0x2…0x1000000; bit 0 e bit 25 fora), copia-o e chama `0x74030(singleton, cópia)`, devolvendo 1 ou 3; exactamente 2 chamadores (`0x8823d` em `0x87ec0`; `0x59613` em `0x595e0`). `0x595e0` (70 B): exige `edx == 0x20` (senão −2) e `r8 != 0` (senão −41), valida `*r8` e escreve o veredicto (1 ou 3) por cima da máscara, devolve 0; chamado só pelo export `NVMXNCLT_GetUint64` (`0x9760`, ordinal 13, 0 chamadas directas no Core), que devolve −3 com log `"[CRMAIN] Status: "` se `[0x2e520()+4] == 0`.
- [ ] R56-RG-4c: Validador `0x74030` (1.673 B, POR INTEIRO): recebe (singleton de `0x73ec0`, vector de bits), consome o vector, devolve 3 (aceite) ou 1 (rejeitado) — `ebx` só é escrito com 1 e 3, nunca 2; tabela exacta: mic+grupo5 → 1; grupo4+vídeo → 1; VKL+RLG → 1; BGBlur+BGRep → 1; RLG+BGRep → 1; BGRem sozinho → 1; BGBlur sozinho → 1; órfão24+vídeo → 1; órfão24+mic → 1; mic+MicSV+(MicBNR ou MicREC) → 1; BGBlur+BGRem → 1; BGRep+BGRem → 1; BGRep+BGRem+BGBlur → 1; ASL+{BGBlur,BGRep,RLG,VKL,EC} → 1; senão → 3. Helpers: `0x747d0` contains (25 calls, todos aqui), `0x746b0` contains-grupo (4 calls, todos aqui) com 5 grupos — 1 vídeo [0x2,0x2000], 2 mic [0x4000,0x10000], 3 spk [0x20000,0x40000], 4 órfãos{16,22,24} [0x80000,0x200000], 5 órfãos{6,23} [0x400000,0x1000000]. Segundo chamador directo do validador: `0x748b0` (0x2e1 B) — faz push do bit candidato, valida 3× e trata 3/2 como aceites (devolve 3) e 1 como rejeitado (retira o bit); o teste `== 2` é morto nesta build (o validador nunca devolve 2), o que prova o contrato tri-estado 1/2/3.
- [ ] R56-RG-4d: `0x88c80` (17.365 B) é o aplicador de mudanças de efeito — 36 sítios de chamada em 18 funções (2 por função: aplicar + retry com o byte +0 limpo se falhar); gate `0x88370` (map global `0x2c2ce0`, índice): == 1 → caminho de validação (`0x87ec0`, log condicional `"Effect change already in flight for effect type: "`); == 0 → caminho normal (structs locais de 0x130 B + `0x8f610`, cópia para o segundo array `r14+0x7d60+índice*0x268`). A semântica exacta do bool do gate (setter não localizado) fica para a R57.
- [ ] R57-KE-1 — "[ARQUITECTURA] −7600 é um retorno de falha genérico da camada OFEFCT/CUDA-init, usado em pelo menos dois binários do instalador (item 1728 estreitado, nome continua DESCONHECIDO 0%): Core 24 sítios + utilitário OTA 9 mov $0xffffe250 reais (0x1400131e9 e 0x1400fd94a e gémeos), no caminho de probe/init CUDA com as strings '[OFEFCT] ', 'Error in CUDA init. Error = ', 'Error to get the devices with comupte capability greater than or equal to 2. Error Code = ' (sic); PDB do OTA em maxine-clients/maxine-thin-client/.../installer_ota_utility; família vizinha nova 0xFFFFD1xx (−11937/−11936) na mesma função. Fonte: R57-KE.md KE-1."
- [ ] R57-KE-2 — "[ARQUITECTURA] Shell Electron NÃO produz nem nomeia −9114/−7600 (itens 1727/1728, negativo estendido ao UI, 100%): os 8/15/16 acertos de padrão de bytes em NVIDIA Broadcast.exe (210 908 272 B) são todos caudas de deslocamentos rel32 de call/jmp (prefixo e8/e9); MDFLIO 0× no exe; as ocorrências decimais '9114'/'7600' em app.asar e no exe são todas dentro de hashes hex SHA-256; NvBroadcastMCP.exe tem 0 imediatos reais. Fonte: R57-KE.md KE-2."
- [ ] R57-KE-3 — "[ARQUITECTURA] Nomes simbólicos de −9114/−7600 continuam DESCONHECIDOS (0%, itens 1727/1728): rota web fechada (2 pesquisas novas — Video Codec SDK NvDecoder.cpp público devolve CUresult/driver, não o enum 0xFFFFDCxx; '-9114' sem resultados); só resolve o PDB do Core (GUID 395b8162-9a09-2543-a9f2-d76832bbec34, não distribuído), o PDB do utilitário OTA ou o fonte mediafile_io / local_processor/ota. Fonte: R57-KE.md KE-3."
- [ ] R57-KE-4 — "[ARQUITECTURA] Tempo real da reconfiguração continua DESCONHECIDO (A16, item 1716, estreitado — só runtime): censo QPC por slots IAT verdadeiros (parse do directório de imports; GetProcAddress 0x1802291e8 validado) — QueryPerformanceCounter 12 chamadas directas, QueryPerformanceFrequency 6, GetTickCount 10, Sleep 16, WaitForSingleObject 8, WaitForSingleObjectEx 2, SleepConditionVariableSRW 2, GetSystemTimeAsFileTime 7; ZERO referências a qualquer das 8 na região do descodificador 0xe0000–0xe3000 (HandleVideoSequence 0xe0f60, reconfigurar 0xe23b0); rdtsc 0 no Core inteiro; QPC só nos caminhos SHM/VDC (fns 0x20dcb2, 0x214ebe, 0x1b4xxx). A latência vive dentro do driver e não é instrumentada no Core. Fonte: R57-KE.md KE-4."
- [ ] R57-KE-5 — "[FORMATOS] Fecho AV1 confirmado sem resíduo (item 1700, 100%): dynlink_nvcuvid.h 13.1.15 commit f2053071 relido (crawled 2026-12-07 23:42 UTC), CUVIDAV1SEQHDR L555–L563 e CUVIDEOFORMATEX L578–L592 idênticos à R56; não há 2.º leitor de formato+0x40/+0x44 — os outros 0x44(%rsi) são áudio (fn 0x184d50, AudioCaptureWindows) e um par (buffer, comprimento) (fn 0x204cc0). Fonte: R57-KE.md KE-5."
- [ ] R57-Q1-1 — Corrigir R56: 0x45650 é função própria de 15 B (0x45650–0x4565e), não está dentro de 0x45530 (que termina em ret em 0x45648).
- [ ] R57-Q1-2 — 0x45650 limpa o byte baixo de manager+0xaf4 e faz tail-call para 0x71580 (Set Camera Device); tem 2 call sites no caso 0x24 (0x5b926 procura, 0x5ba1e directo); o quad em r8 é morto — o modo viaja no payload +0x28..+0x37.
- [ ] R57-Q1-3 — 0x71580 é "Set Camera Device": locks, -200 se payload+0x58 nulo, stop-streaming se byte +0x88, early return 0 se payload+0x00 == -100, comparação do UUID com a sentinela "0000-0000-0000-0000-0000", escrita do índice resolvido (obj+0x98) em payload+0x00.
- [ ] R57-Q1-4 — Manager é singleton (0x2e520 → global 0x2b2f70, ctor 0x1f0a0); 0x5b170 é o dispatcher IPC (único caller 0xa105 em 0x9ab0); sub-objecto +0xa78 com 0x90 B.
- [ ] R57-Q1-5 — r9 = lista em 0x207d00 CONFIRMADO: vtable do reader 0x263fb0 slot 2 (+0x10) = 0x207d00; caller 0x2042f0 (0x204aa9–0x204ae3) passa r9=rsi (lista) e chama *0x10(%rax).
- [ ] R57-Q1-6 — Elemento de V_main (0x68 B) = CameraDeviceEntry: byte +0x00 (flag de validade), wstring +0x10 (friendlyName), wstring +0x30 (deviceUUID), vector<CameraMode> +0x50; +0x04..+0x0f desconhecidos.
- [ ] R57-Q1-7 — CameraMode (48 B) = {width, height, framerateNumerator, framerateDenominator} + 8 B desconhecidos (+0x10..+0x17) + vector<8B> +0x18 (conteúdo desconhecido).
- [ ] R57-Q1-8 — S (lista+0x50) é uma cópia de um CameraMode: os 4 dwords são o quad do modo seleccionado; escrito por 0x1e3b80 a partir de um modo (0x1ee480: primeiro modo, depois o modo pedido; 0x207d00: S da lista do reader).
- [ ] R57-Q1-9 — Não há escritor de imediatos para S: os valores do quad nascem na enumeração (0x1e9b40) e chegam a S por cópia; 0x7fce0 e 0x1b120 excluídos como escritores.
- [ ] R57-Q1-10 — Mapa lista+0xa8 = std::map<std::wstring, bool> (par 0x28 B, nó 0x48 B).
- [ ] R57-Q1-11 — Mapa contém 4 nomes de câmaras virtuais, todos → true: "xsplit vcam", "htc vive", "camera (nvidia broadcast)", "camera (nvidia maxine)" (preenchido por 0x1e2aa0, lazy-init 0x1df640, no objecto 0x378 B +0x00).
- [ ] R57-Q1-12 — 0x1eb750 copia a árvore de exclusão para lista+0xa8 (3 call sites); 0x1ee0f0 preenche a lista embebida do objecto 0x378 B (+0x88); outras listas recebem-na por copy-ctor/copy-assign.
- [ ] R57-Q1-13 — Mapa é o conjunto de exclusão da enumeração (0x1e9b40 recebe a árvore), mas NÃO há lookup no Core (comparador 0x1e3c30 só é chamado dentro de _Insert) — consumo não provado.
- [ ] R57-Q1-14 — Produtor JS de selectedResolution localizado: rodada40/supportdat/main.9a096b52.js (= renderer_main.js, 6 632 460 B); selectedResolution sai de resolutionList via matching, da persistência e de frameGenDisabledResolutionByCamera; forma {width, height, framerateNumerator, framerateDenominator, isVsrResolution, isFrameGenResolution}; default 1920x1080@30; deviceIndex tem 0 ocorrências em JS.
- [ ] R57-Q1-15 — CORRECÇÃO: o caminho de log do .node põe +0xe4 = 0 (esi=0 após xor em 0x55d8f), NÃO 12; o caminho de match põe +0xe4 = primeiro dword do elemento casado (0xe8 B); o nome do kind 12 fica DESCONHECIDO.
- [ ] R57-Q1-16 — Item 1702 (byte lista+0x28): DESCONHECIDO, 0% — nunca testado num caminho provado da lista; o que resolveria: PDB NvBroadcastCore.pdb (GUID 395b8162-9a09-2543-a9f2-d76832bbec34, age 1).
- [ ] R57-Q1-17 — Item 1644 (elemento de lista+0x68): DESCONHECIDO, 0% — nunca preenchido nem lido; os lea 0x68 são a string de outra struct; o que resolveria: PDB NvBroadcastCore.pdb.
- [ ] R57-Q1-18 — 0x1ee480 é a selecção de dispositivo: casa por UUID (+0x30), exige flag != 0 e modos não-vazios, copia o modo para S, copia a lista para a lista embebida (r13+0x88) e escreve o índice em r13+0x14c.
- [ ] R57-Q1-19 — 0x2042f0 é a procura de modo via reader (2 callers: 0x1eee0c, 0x204c89); não está numa vtable.
- [ ] R57-Q1-20 — Layout da lista consolidado (0xbc B) com S reinterpretado como CameraMode e 3 instâncias (reader+0x28, manager+0xb08, objecto 0x378 B +0x88) + listas na stack.
- [ ] R57-Q2-1 — Confirmar `0x21`/`0x22` como `CU_DEVICE_ATTRIBUTE_PCI_BUS_ID` (33) / `PCI_DEVICE_ID` (34) em `cuDeviceGetAttribute` (`0x104910` → string `cuDeviceGetAttribute` em `0x180241390`; `0x1063d0` lê os dois atributos e casa com a enumeração NvAPI). Fonte: binário + `cuda.h` público. 100%.
- [ ] R57-Q2-2 — Não existe tabela estática de GPUs no Core: `0x19a380` e família são wrappers NvAPI de 40 B (ID de 32 bits via `nvapi_QueryInterface`); `0xE5AC921F = NvAPI_EnumPhysicalGPUs`, `0x0150E828 = NvAPI_Initialize` (2 fontes públicas); a "tabela" é a enumeração viva casada por PCI IDs. 100%.
- [ ] R57-Q2-3 — `arch` é `NV_GPU_ARCH_INFO.architecture` (código de chipset `(arquitectura<<4)|implementação`); limiar `arch >= 0x160` = Turing ou mais recente. Fonte: binário (`0x87d60`, `be19 = tensor>0 && arch>=0x160`) + patches LKML nova-core + notas R520. ~90%.
- [ ] R57-Q2-4 — Entrada do registo global de `0x90f60` (0x20 B): `{chave+0, ?+4, nome+8, slot+0x10, minArch+0x14, minSeries+0x18, minTensor+0x1c}`; `+0x18 = minimumGpuSeries` (via descritor do `.node` + cópia do colector). 95%.
- [ ] R57-Q2-6 — O registo global NÃO é preenchido pelo Core (0 `lea` de `0x2c2d28`; só init/leitura/dtor); os valores de restrição vivem nos descritores do `.node`/backend (`minimumGpuArchitecture`, `minimumGpuSeries`, `minimumTensorCores`, fn `0x57cb0`); a chamada exacta de inserção é DESCONHECIDA (candidatos: DLL de efeito via exportação; `.node` via `NVMXNCLT_SetObject`). 95% / DESCONHECIDO.
- [ ] R57-Q2-7 — A struct de callbacks do setup `0x333f0` (0x80 B) é copiada por `0x77be0` para `gaze+0x290`; `0x7d180` valida o Audio OTA para o índice GPU (`0x113950`, resultado em cache no byte global `0x2c3468`) e devolve 0 / `0xffffe2a7`; `0x25080` liberta o shared_ptr da cópia de stack. 100%.
- [ ] R57-Q2-8 — `message_type`: selector 1→2, 2→3, resto→1 (sender `0x17ef80`, `0x17f031–0x17f04a`); o Core só emite 2 (5 sítios, selector 1); o `.node` repassa-o ao JS sem ramificar; a semântica de 1 vs 3 é DESCONHECIDA (vive na UI/JS, ausente localmente). 100% / DESCONHECIDO.
- [ ] R57-Q2-10 — Handler de notificações do `.node` (fn `0x5ca90`, 3440 B) mapeado: eventos 4, 5, 7, 8, 9, 11, 14, 15, 17, 18, 23, 24, 25 + genérico; chaves JS por evento registadas (ex.: 4 → `type/severity/error_code/notification_message/notification_user_message`; 14 → `type/effect`; 15/17/18/25 → `message/message_size/status/message_type/message_duration[/gpu_utilization/message_priority]`). 100%.
- [ ] R57-Q2-11 — `state_type = 1` é válido no `.node` (evento 5 aceita {1,2,3}; resto → log `'Received invalid state change notification'`); campos `state_type/previous/current` sob `'state_data'`; o Core só produz 2 e 3 — o produtor de 1 é DESCONHECIDO. 100% / DESCONHECIDO.
- [ ] R57-Q2-12 — Tipo 4 de notificação PRODUZIDO NO CORE: fn `0x3d0d0`, sítio `0x3d8c9`, `r14d ∈ {1..6,edx}`; 4 quando os bytes `rdi+0x308a–0x308d == 0` e `rdi+0x308e != 0`. 100%.
- [ ] R57-Q2-13 — Censo do dispatcher fechado (14 sítios, todos resolvidos: {2,7,8,16,16,9,3,6,5,5,14,14,r14d∈{1..6,edx},ebp}); tipos 11 e 15 SEM produtor no Core — rotas restantes: wrapper `0x3fdf0` (chamadores externos) e `edx` de `0x3d0d0`. DESCONHECIDO (produtores). 100% / DESCONHECIDO.
- [ ] R57-Q2-14 — slotA 20/21 = `registo[20/21].slot (+0x10)`; registo vazio → check devolve VERDADEIRO com `*out=0` e NÃO há notificação; notificação tipo 14 só com registo-preenchido + `be18==0`, payload `{slot (JS 'type'), efeito (JS 'effect': ebx/VSR, 2/FG)}`, retorno `0xffffe2a4` (VSR) / `0xffffe2a5` (FG); o valor concreto do slot é runtime — DESCONHECIDO estaticamente. 100% / DESCONHECIDO.
- [ ] R57-Q2-15 — IDs NvAPI `0xD8265D24` (arch-info, 16 B, ver `0x20010`), `0x1BE0B8E5` (PCI bus ID), `0x2A0A350F` (PCI device ID), `0xAFD1B02C` (GPU info, 80 B, ver `0x20050`) identificados pelo comportamento; nomes por resolver via `nvapi_interface.h` (SDK open-source NVAPI). 85%.
- [ ] R57-Q2-16 — Wrapper `0x3fdf0` = passthrough do dispatcher (`ecx`=tipo); instalado em manager+0xEE48 (setter `0x88820`) e em `gaze+0x290+0x60`; chamadores externos (DLLs de efeito) podem emitir qualquer tipo por ele. 100%.
- [ ] item 1708 (npad): elevar a regra do npad para ~90% — o discriminador é a declaração volatile na fonte (por acesso / por variável); H7 excluído (alinhamento do acesso: todos os resíduos nos dois grupos), H8 correlação apenas (test a seguir ao npad 276 vs 32), H9 excluído (4 funções mistas: 0xd29d0, 0xd6322, 0x114720, 0x114830), H10 confirmado por variável (5 globais, 14 sítios rip, zero mistos: 0x2c49f0 com npad; 0x2cca30, 0x2d4260, 0x2ccb88, 0x2d5328 sem), H11 correlação apenas (99,4% vs 80,8%), H12 npad segue também stores voláteis (7 sítios listados em R57-Q4-7); residual: confirmação ao nível da fonte, só por .obj/PDB/documento MSVC.
- [ ] item 1708 (RichPE): converter a re-verificação KNOWN_PRODUCT_IDS de alvo fechado em nota permanente — sem fonte pública verbatim após 3 rondas (R55–R57); prodid 253 = AliasObj1400 atestado ~90% em comp_id.txt (dishather, L10041); cópia gmh5225 da mesma linhagem por verificar para 00fd.
- [ ] itens 1453/1585 (formato externo): +0x16/+0x17 = reserved[2]/padding (~85% — ctor 0x13ed00 salta-os; criação e comparação copiam-nos de 2 bytes de stack nunca escritos; logger/comparação nunca os lêem); +0x18 = pitch escalar e +0x1c..+0x23 = pixels (void*) (~80% — posição a seguir a reserved[2], NvCVImage_Init com um só pitch + um só pixels, amostras do guia usam im.pitch/im.pixels como escalares; hipótese pitch[4] refutada); +0x24..+0x27 = padding de alinhamento antes do mapa em +0x28 (~70%).
- [ ] itens 1453/1585 (formato 30): nome continua DESCONHECIDO (0%) — guia público lista 12 nomes de NvCVImage_PixelFormat sem valores; numeração sequencial daria máximo 11; valor por omissão 30 confirmado no binário (writer 0x12b95e–0x12b97f, tipo por omissão 1 = NVCV_U8); hipótese R58: 30 pode pertencer a outro enum (privado do Core ou da lista de modos da câmara).
- [ ] item 1668 (winnt.h): nomes exactos dos membros de IMAGE_VOLATILE_METADATA continuam a 0% (4 rondas sem resultado; crate Rust object, baseado em winnt.h 10.0.28000.0, não define a struct — nova evidência negativa); min_version/max_version via LIEF mantêm-se a melhor atestação (~95%); bit 0x8000 continua em aberto.
- [ ] R57-OL-1: A validade NÃO vive no bloco de controlo de 12 B — vive no rodapé da vista de 6360 B (+0x18c4), e os campos +0/+4 do bloco de controlo não têm nenhum acesso. Texto completo: "O bloco de controlo de memória partilhada (12 B) continua sem nome semântico do campo +4 (0%) e sem número de canal (0%) — hipótese canal 1 a ~60% (inalterada). O que muda é a semântica: a 'validade dos dados' NÃO está no bloco de 12 B — está no offset +0x18c4 (6340) da vista de 6360 B (canal 2): o produtor escreve-a por 0x212c30 (chamado pela API SetVideoOutputShmDataValidity via 0x20b960 → 0x20af90 → 0x20c7c0, e pelo caminho Push 0x20c5a0 na primeira frame validada, com o log 'Video data not validated, setting validity to validated'), lê-a pelo predicado 0x212130 ([X+0x18c4] == 1, com X = [prod+0x3198] = base da vista de 6360 B, guardada em 0x211579), e o consumidor (vcam) lê-a em 0x90b0 (cmpl $0x1,0x18c4(%rax), rax = vista do consumidor 2). O produtor guarda ainda uma sombra tri-estado em +0x3184 (0 = por validar, 1 = validado em 0x211a3b, 2 = a destruir em 0x2104e9) e um cabeçalho do canal 2 em +0x18c0 (magic 0x7a28635c) / +0x18c8 (tamanho 6360). O bloco de 12 B é o canal do contador VDC: só o +8 é usado — incrementado pelo produtor (destruidor 0x210426; setter da validade 0x20b061) e pelo consumidor (vcam 0x17280, 'Video Data about to be consumed', 1×/300, 0 chamadores directos — callback do framework), e lido pelo monitor VDC. Os dwords [vista+0] e [vista+4] do bloco de 12 B NÃO têm nenhum acesso no Core nem no vcam (enumeração completa: 13 usos de ponte+0x3228 no Core + 2 de obj+0x19a0 no vcam — todos null-check, load/store do ponteiro ou incremento de +8); a leitura '+0 = estado' da R54/R56 fica retirada. No nosso programa: separar a validade (no rodapé do canal de dados, com sombra local tri-estado no produtor) do canal de controlo (só o contador de consumo, incrementado pelos dois lados); e não inventar leitores para campos de controlo que ninguém lê — campos sem leitor ficam a zero e documentados como reserva." Fonte: R57-OLHOS.md OL-1 (validade 100% nos dois lados; +0/+4 sem acessos 100% enumerado; nome e canal DESCONHECIDOS).
- [ ] R57-OL-2: O sítio da chamada virtual do setter continua DESCONHECIDO — mas o espaço de busca está agora caracterizado (fábrica por nome + origem dos registos + discriminador multi-slot). Texto completo: "No original, o setter virtual da sensibilidade (slot 3 da vtable do gaze, 0x13cd00, com clamp −1→3, <2→2, >6→6) continua sem sítio de chamada identificável. O que esta ronda fecha: (1) o caminho de CRIAÇÃO está mapeado — a fábrica 0x13bbc0 (2412 B) cria os 12 efeitos por strcmp do nome ('GazeRedirection' → GazeWarp, 0x1b0 B, vtable 0x1802478c0), chamada só por create-node 0x140410 (593 B, que chama o slot 1 do efeito acabado de criar), cujos chamadores 0x141e80/0x1484b0 NÃO contêm call *0x18 nem *0x30 — o setter não passa pela criação; (2) a origem dos registos nos 132 sítios call *0x18: o vptr vem de memória em 130/132, o this (rcx) vem de memória em 91/132 (incl. o padrão em cadeia mov 0x40(%rcx),%rcx — campo de holder), o 2.º argumento (rdx) é struct na stack em 40, ponteiro de memória em 15, e INTEIRO de 32 bits em 58 — ou seja, 58 sítios chamam um slot 3 de outra assinatura, e o subconjunto com forma de SetParam é de ~55 sítios; (3) o discriminador multi-slot: 46 das 72 funções chamam ≥3 slots (0x6920/0x7610 são maquinaria STL codecvt, com operações SSO de std::string — não dispatch de efeitos) e só 18 funções chamam SÓ *0x18, entre elas o dispatcher do vector global 0x1802c5330 (0x194aa0, slot 3 com o 2.º argumento repassado; gémeo 0x1926e0, slot 2) — cujo conteúdo (o gaze lá está?) depende do sítio de preenchimento, por localizar — e a função COM 0x1f1de0 (sítio 0x1f21de: this por dupla indirecção + params na stack, a forma mais parecida com SetParam). No nosso programa: aplicar a sensibilidade por UM setter único com o mesmo clamp chamado a partir do dispatch de config (UI/ficheiro), e NUNCA escrever directamente no campo do objecto; e não confundir o dispatch de efeitos com maquinaria STL/COM que usa os mesmos números de slot. O sítio exacto no original fica DESCONHECIDO até descompilação Ghidra (bloqueada por RAM) ou trace em runtime no Windows (A16)." Fonte: R57-OLHOS.md OL-2 (sítio DESCONHECIDO, 0%; caracterização 100%).
- [ ] R57-OL-3a: Os defaults de todos os efeitos estão provados na fábrica por nome — e o ctor do Blur discorda da fórmula do setter (10,0 vs 8,0). Texto completo: "A fábrica de efeitos por nome 0x13bbc0 (2412 B) inicializa os defaults inline, confirmando os setters num segundo sítio independente: gaze obj+0x158 = 0x44 (68 landmarks), obj+0x1a8 = 3 (EyeSizeSensitivity), obj+0x1ac/+0x1ad = 0; vinheta obj+0x310 = 0, obj+0x314 = 0,6625, obj+0x318 = 1,0, obj+0x31c = 0,75; denoising obj+0x1c8 = 1,0f; VideoSuperRes obj+0x188 = 0x15 (21), obj+0x18c = 0,5f; Relighting obj+0x260 = 0, obj+0x264 = 1; VideoFrameGeneration obj+0x1a8 = 2, obj+0x1ac = 1, obj+0x1b0 = 1, obj+0x1cc = 6, obj+0x1d0 = 1. DISCREPÂNCIA NOVA no Blur: o ctor 0x1397b0 põe obj+0x130 = 10,0f e obj+0x134 = 0,5f, mas a fórmula do setter (obj+0x130 = v×14,0+1,0, multiplicador 14,0 em 0x180247af8) dá 8,0 no default v = 0,5 — o default do ctor está provavelmente desactualizado e o setter reescreve-o na primeira configuração. O campo derivado pertence a um bloco de 6 campos (+0x12c…+0x13d) recalculado em conjunto por 0x15a790 (movss para +0x130/+0x134/+0x138/+0x13c) e comparado em conjunto por 0x146e30. No nosso programa: os defaults vivem no construtor/fábrica E no setter, com o setter como fonte que vale quando discordam (o nosso default do Blur tem de satisfazer v×14+1 no default, ou seja, 8,0 e não 10,0); o Blur guarda o valor cru e o derivado, e os derivados recalculam-se em grupo quando um input muda." Fonte: R57-OLHOS.md OL-3 (defaults da fábrica 100%; discrepância do Blur 100% nos valores; nome semântico do derivado por confirmar).
- [ ] R57-OL-3b: Os nomes dos três floats da vinheta continuam por identificar — sem referência pública e sem consumidor no binário. Texto completo: "Os três floats do setter da vinheta (0x13cd50, slot 3 de NvMaxineVignette: params+0x2c/+0x30/+0x34 → obj+0x314/+0x318/+0x31c, defaults 0,6625 / 1,0 / 0,75, sentinela −1,0f, mais o byte params+0x38 → obj+0x310) continuam sem nomes semânticos (~60%, hipótese apenas): o AR SDK não tem o efeito Vignette (é interno do Broadcast, sem nome de grafo no descritor), nenhuma página pública (NGC/Maxine) lista parâmetros de vinheta, e a UI extraída não tem nenhuma ocorrência de 'vignette'. No binário, os dois leitores candidatos dos campos foram excluídos: 0x10c2bc (fn 0x10bb90) trata 'mic_profile_id' (objecto de áudio); 0x1a173f/0x1a178f (fn 0x1a0bcb) são um loop de query de atributos CUDA (cuDeviceGetAttribute em cache em 0x1802d98e8, resolvido por nome em 0x1a1c90 com cuDeviceTotalMem/cuDeviceGetP2PAttribute/cuDriverGetVersion/cuDeviceGetByPCIBusId/cuDeviceGetPCIBusId/cuDeviceGetUuid) — os +0x314/+0x31c são campos da struct de capacidades do dispositivo. O getter 0x13cab0 continua a não devolver o byte +0x38. No nosso programa: usar os valores 0,6625/1,0/0,75 como defaults sem nome, com o byte +0x310 a 0; e registar os três floats como 'vinheta_f1/f2/f3 (nomes por confirmar)' até haver PDB/fonte." Fonte: R57-OLHOS.md OL-3 (nomes ~60%; exclusões 100%).
- [ ] R57-OL-4: O blend mantém 85% — NIM re-verificado na íntegra; os defaults de lookaway_interval são 3/8 na página actual, não 100/250. Texto completo: "A página NIM 'Advanced Usage' do Eye Contact foi relida na íntegra (rastreadada 2026-12-07 23:44 UTC, actualizada 2026-11-17): eye_size_sensitivity 2–6, default 3, 'modifies the blending parameters to use a larger region around the eyes for blending'; thresholds: gaze pitch/yaw low 20 high 30, head pitch low 15 high 25, head yaw low 25 high 30 (todos 10–35); temporal default 0xffffffff; detect_closure default 0; enable_lookaway default 0; lookaway_max_offset 1–10 default 5. DISCREPÂNCIA: lookaway_interval_min/range têm defaults 3 e 8 na página actual, e não 100/250 como registado na R56 — os valores 100/250 são de uma versão anterior do documento. O mapeamento exacto sensibilidade→região continua dentro do modelo fechado (nvbcast_ar_gw_v0_8 0.8.0, OTA, fora do payload) e não está no binário; o blend fica a 85%. No nosso programa: nada muda — gama 2–6, default 3, patch fixo 256×64 + região de blend linear na sensibilidade (regra CPU da R53); e usar os thresholds do NIM actual (gaze 20/30, head pitch 15/25, head yaw 25/30) como referência quando os nossos thresholds forem calibrados." Fonte: R57-OLHOS.md OL-4 (blend 85%; NIM relido).
- [ ] R57-OL-5: O halo é POR PATCH — o refinamento em vídeo real fica para a fase de protótipo, com a lista de medições e critérios de passa/falha. Texto completo: "No original há UM patch 256×64 com os dois olhos juntos e UM halo à volta do rect desse patch — não há halo por olho (um só parâmetro eye_size_sensitivity 2–6, uma só região 'around the eyes'; a NGC confirma que o que se mistura é 'the corrected eye patch' inteiro). Regra: halo(s) = w × (0,25 + 0,25 × (s − 2)) para fora dos quatro lados do rect do patch (W = 5w, H = 1,25w), alfa de 1 para 0 ao longo do halo; 0,25w em s=2 … 1,25w em s=6, 0,50w por defeito em s=3 (progressão linear é ESCOLHA NOSSA). O refinamento empírico está BLOQUEADO (A16 + ordem de não compilar) e fica para a fase de protótipo, com esta lista de medições e critérios: (1) visibilidade da costura por ângulo de olhar (0°–30°, passos de 5°) junto a cada olho, para cada s — passa se invisível até 30° para todos os s; (2) se a progressão linear do halo esconde a costura em todos os ângulos ou é preciso um passo não-linear; (3) assimetria da costura por olho (o olho do lado do olhar mostra mais a costura?) — passa se a diferença for nula ou desprezável; (4) custo em ms/frame do feather do patch inteiro vs. por olho, dentro do orçamento <33 ms/frame — passa se o feather do patch inteiro ficar abaixo de 2 ms/frame em 720p no CPU do Tony. No nosso programa: um patch, um halo — mesmo que o Path A ('iris transplant') redesenhe cada olho separadamente dentro do patch, o feather final é o do patch inteiro, não um por olho." Fonte: R57-OLHOS.md OL-5 (estrutural 85%; empírico 0%, bloqueado).
- [ ] R57-OL-1-CORR: A validade dos dados vive na vista de 6360 B (+0x18c4), não no bloco de controlo de 12 B. Texto completo: "Correcção à leitura da R54/R56: o flag de validade dos dados NÃO está no bloco de controlo de 12 B — está no offset +0x18c4 (6340) da vista de 6360 B (canal 2): o produtor escreve-o por 0x212c30 (via API SetVideoOutputShmDataValidity e via Push na primeira frame validada), com sombra tri-estado em +0x3184 (0/1/2), e o consumidor lê-o em 0x90b0 do vcam (cmpl $0x1,0x18c4(%rax)). O bloco de 12 B é só o canal do contador VDC (+8, incrementado pelos dois lados); os seus campos +0/+4 não têm nenhum acesso no Core nem no vcam. No nosso programa: a validade vai no rodapé do canal de dados (com sombra local no produtor), não no canal de controlo." Fonte: R57-OLHOS.md Correcção 1 (100%).
- [ ] R57-OL-2-CORR: Os 132 sítios call *0x18 não são todos candidatos ao setter — a população é heterogénea. Texto completo: "Correcção ao enquadramento da R54/R55: os 132 sítios call *0x18 (slot 3) pertencem a muitas interfaces diferentes, não só à dos efeitos — 46 das 72 funções chamam ≥3 slots distintos (ex.: 0x6920/0x7610, maquinaria STL codecvt com strings SSO), e 58 sítios passam um inteiro de 32 bits como 2.º argumento (outra assinatura). O subconjunto com forma de SetParam (2.º argumento = ponteiro para struct) é de ~55 sítios, em 18 funções que só chamam *0x18 — entre elas o dispatcher do vector global 0x1802c5330 (0x194aa0, slot 3) e a função COM 0x1f1de0 (sítio 0x1f21de). No nosso programa: nada muda (um setter único); a lição é para a investigação — não confundir slots com o mesmo número em interfaces diferentes." Fonte: R57-OLHOS.md Correcção 2 (100%).
- [ ] R57-OL-4-CORR: Os defaults actuais de lookaway_interval_min/range são 3/8 (não 100/250). Texto completo: "A página NIM 'Advanced Usage' actual (2026-11-17) dá lookaway_interval_min = 3 e lookaway_interval_range = 8 (gama 1–600 para ambos); os valores 100/250 registados na R56 são de uma versão anterior do documento. Os outros defaults mantêm-se: lookaway_max_offset 1–10 default 5, enable_lookaway default 0, gaze pitch/yaw 20/30, head pitch 15/25, head yaw 25/30. No nosso programa: usar 3/8 como referência actual quando os parâmetros de lookaway forem calibrados." Fonte: R57-OLHOS.md Correcção 3 (100% a página actual).
- [ ] R57-GR-1: **Sítio de incremento de `[view+8]` no vcam FECHADO: função `0x180017280` (x64) / `0x10014900` (x86) (item 1691, 100% estática).** x64: `mov 0x19a0(%rcx),%rax; mov (%rax),%rax; lock incl 0x8(%rax)` (0x17299–0x172ac) + log `Video Data about to be consumed` (RVA `0x5b260`, linha 367, limite 1×/300). Cadeia provada: abridor `0x13890` (`CreateFileMappingA` 0x13944 + `MapViewOfFileEx` 0x139f0, IAT por nome; guarda a vista em [descritor+0], 0x13a02) → `0x14090` (lê [view+0] em 0x1431f; transfere o descritor de 0x28 B para `this` em 0x145de–0x14634) → ctor `0x14b40` → inicializador `0x163d0` (aloca 0x28 B em 0x16e5b; guarda o descritor em singleton+0x19a0, 0x16edf) → `0x17280` desreferencia duas vezes e incrementa [view+8]. Chamadores: só 2, ambos na entrega de frames `0x8680` (0x9107 após cópia bem-sucedida via `0x159a0`; 0x9126 no ramo `else`) — corre em cada iteração de entrega. x86 gémeo exacto em `0x10014900` (`this+0x1968`, `add $0x8`, `lock incl`, mesma linha 367, mesma string, fileoff `0x45ebc`). Fecha o ciclo VDC: produtor decrementa na espera `0x20e0a0`; consumidor incrementa ao entregar. IAT verificada por nome (232 importações).
- [ ] R57-GR-2: **Excluídos os outros sítios `lock … +8` do vcam: `0x10530`/`0x11260` são helpers de refcount, não o contador VDC (item 1691, 100% a exclusão).** Censo de todos os `lock` do vcam x64: só 3 sítios operam sobre `[reg+8]`. `0x180010530` (`lock addl $-1,0x8(%rcx)`, 11 B) DECREMENTA e devolve `this` quando chega a 0 (padrão `Release`); `0x180011260` (`lock incl 0x8(%rcx)`, 5 B) é o par de incremento — ambas folhas sem chamadores E8 nem `lea` em `.text`, ocorrendo 44× cada como qwords no `.rdata` sempre como par adjacente no início de tabelas; dois COLs amostrados resolvem-se para `std::ctype<char>` e `std::num_put<…>` (helpers `_Incref`/`_Decref` de `std::locale::facet`, `_Myrefs` em +8 — identidade exacta a ~70%). Nenhum toca uma vista mapeada ou tem log. Os restantes `lock` são contadores globais de log, `cmpxchg` sobre outros objectos e `xadd`/`incl` sobre `+0x10`/`+0x1c` de objectos heap. O único incremento do contador VDC é `0x172ac` (R57-GR-1).
- [ ] R57-GR-3: **Função chamadora `0x8680` identificada: entrega de frames do stream — `RTXVirtualCameraStream::FillBuffer`, slot 2 da vtable (~90% o nome; 100% função/vtable/comportamento).** O endereço ocorre 1× como qword (fileoff `0x58868`, VA `0x180059668`) na vtable primária de `RTXVirtualCameraStream` (COL `0x180061290`, 6 dwords, assinatura 1; TypeDescriptor RVA `0x772e0` → `.?AVRTXVirtualCameraStream@@`; hierarquia de 18 bases: `CSourceStream`/`CAMThread` mdisp 0, `CBaseOutputPin` 120, `CBaseObject` 128, `IPin` 144, `IQualityControl` 152, `IAMStreamConfig` 360, `IKsPropertySet` 368, `IAMVideoControl` 376; vtable de 8 slots, `0x8680` no slot 2; ctor `0x6db0` guarda as vtables em `+0`/`+0x78`/`+0x90`/`+0x98`/`+0x168`/`+0x170`/`+0x178`, exactamente os mdisp). `0x8680–0x92b6` (3 126 B) processa um frame por chamada e devolve `S_OK` (`xor %eax,%eax`, 0x9264): amostra em `rdx` (nula → `E_POINTER 0x80004003`, 0x900e), QPC para a duração do frame (`0x989680`/`0x3b9aca00`), cópia via `0x159a0`, estado `+0x14` = 1/2/3 (0x9115/0x913d/0x9158), sinal de consumo via `0x17280`. Residual: o mapeamento exacto slot→nome para esta build do strmbase (PDB do vcam ou header do SDK).
- [ ] R57-GR-4: **Nomes semânticos de +0x18a8/+0x18ac: semântica FECHADA (curto/longo, µs), nomes exactos DESCONHECIDOS (0%).** Exaustão no Core inteiro: `0x18a8(` 9 linhas + `0x18ac(` 1 linha; os 6 "escritores" são inicializações em massa de OUTROS objectos (`0x80b56`/`0x80b6f` em `0x7fce0` — membro `std::string` em +0x18a8; `0x89dc4`/`0x8bcfa` em `0x88c80` e `0x8e78e`/`0x8e7a7` em `0x8d200` — `movups`/strings em stack) — nenhum setter, nenhum escritor no código do bridge; os campos ficam a 0 desde o `memset` do ctor. Leitores: só o monitor `0x212270` (0x21235e/0x2124cc lêem +0x18a8; 0x212690/0x212696 lêem +0x18ac/+0x18a8). Fórmulas: estado 3 deadline = `now + [0x18a8]×1000` ns; estado 2 = `now + ([0x18ac]−[0x18a8])×1000` ns; frescura = `[0x3b20] + [0x18a8]×1000` e `[0x3b28] + 1 000 000` ns. Vocabulário novo: handler `0x31780` (`OB Sink Activity Notification`, 0 chamadores E8) — evento `+8` tipo, `+0xc` sub-estado {1 = longo, 2 = curto, 3 = activo}; strings `OB Sink is now Inactive for a short duration. Stop streaming...` (linha 5962) / `... long duration. Stop streaming, if applicable...` (linha 5969) / `kOBSAStateActive:OB Sink is now Active. Start streaming...` (linha 5949). Logo +0x18a8 = timeout de inactividade curta (µs) e +0x18ac = timeout de inactividade longa (µs) (~90% a semântica; 0% os nomes exactos). `data_consumed_duration: ` é logging de áudio, não VDC. Resolver: PDB/fonte.
- [ ] R57-GR-5: **Nomes exactos de tipo C++ do holder e do bloco DESCONHECIDOS (0%) — regra de parada: só `NvBroadcastCore.pdb` ou a fonte resolve (item 1691).** Rotas novas desta ronda, todas a zero: 4 buscas web (`NvMxnCltVideoVirtualDeviceOutputBridge`; `NvMxnCltOutputBridge` github; `SharedMemoryProducer`/`OutputBridgeSharedMemory`; string de log exacta) — 0 acertos relevantes; RTTI do Core re-listado (13 acertos: 5 classes `NvMxnClt*OutputBridge` + base + 5 `_Ref_count_obj2` + `PreviewVideoSession` + `ExceptionHolder`) — holder/bloco ausentes porque o MSVC só emite TypeDescriptor para classes polimórficas e ambos são structs planas (holder 0x20 B em prod+0x1858; bloco 40 B); `.node` 0 acertos (111 nomes), vcam x64/x86 0 acertos (119 nomes cada); única string `.pdb` no Core é `NvBroadcastCore.pdb`; CodeView novo: vcam x64 `NvVirtualCameraFilter_x64.pdb` GUID `a4903741-3c0d-734b-9a58-2e7213b462ab` age 1, vcam x86 sem debug, `.node` `NvBroadcastBackendComm.pdb` GUID `7f94d76c-6e1c-6f41-a413-89111e92e578` age 1; Core re-confirmado GUID `395b8162-9a09-2543-a9f2-d76832bbec34` age 1. Com a R56 (36 PEs, 16 807 nomes, 21 RSDS, 265 ficheiros, rota web do servidor de símbolos), todas as vias legítimas estão esgotadas.
- [ ] R57-OT-1: "Item 1776/1392: o formatador 0x19d7e0 devolve SEMPRE o resultado da tabela estática de 0x19ec60 nos 4 caminhos de saída (objecto NULL, verificação falhada, contador zero, caminho principal — %rdi callee-saved carrega o resultado até ao epílogo); a tabela tem 134 entradas (count 134 em 0x256720, base 0x256730 via ponteiro em 0x2ad6e8, .rdata const), é a tabela de erros do CUDA runtime (nomes cudaSuccess/cudaError*, 0..915 + 999 + 10000; 700=cudaErrorIllegalAddress, 719=cudaErrorLaunchFailure, 801=cudaErrorNotSupported, 10000=cudaErrorApiFailureBase — valores conferem com o enum público cudaError_t); 6503 NÃO está nela → devolve 'unrecognized error code' (0x252f78). As strings 'cudaGetErrorString' (0x250668) / 'cudaGetLastError' (0x250620) mostram que o objecto é um helper do cudart, não um formatador COM genérico."
- [ ] R57-OT-2: "Item 1776 (ramo DLL-ausente FECHADO a 100%): NvCV_GetErrorStringFromCode(-7503) devolve deterministicamente 'NvCV error string unavailable' — cadeia: 0x11d0b0 calcula índice 6503 (-1000-(-7503)), 0x19d7e0(6503) devolve 'unrecognized error code' (tabela CUDA, OT-1), strcmp (IAT 0x229b80, api-ms-win-crt-string-l1-1-0.dll:strcmp) em 0x11d122 compara com 'unrecognized error code' (0x244638) e salta para 0x11d389, que devolve 'NvCV error string unavailable' (0x244650). CORRECÇÃO C-OTA-5: a R56-OTA OT-2a ('não é decidível estaticamente') está ERRADA — é decidível. O ramo DLL-presente continua A16 (só runtime no Windows com a NVVideoEffects.dll)."
- [ ] R57-OT-3: "Item 1392: os 18 sítios de 0xffffe2b1 mapeados para funções por .pdata (5362 funções): 6 em 0x7xxxx (incl. 0x7ba20, produtor C654), 4 em 0x11xxxx (0x111240; trampolins 0x115380/0x1155f0; 0x115500 sem entrada .pdata, resolvido por desmontagem), 8 em 0x12xxxx (BackgroundSourceSwap 0x12b5b0 ×4, 0x12cd70, 0x12e2c0, 0x12ec50, 0x12f330 SetEffectCombinations); todos são sítios de 'devolver/escrever o código genérico de falha' (retorno em eax/ebx/r14d ou escrita em campo de struct +0x2b4/+0x4), vários após teste de ponteiro NULL (0x113186, 0x115500, 0x78bab); nenhum com string de nome. O cluster de 8 em 0x12xxxx não constava da lista de produtores da R56-OTA, mas as funções já estavam caracterizadas (itens 172/260/745)."
- [ ] R57-OT-4: "Item 1740: censo de variáveis de ambiente do Core — exactamente 4 lidas: NV_VIDEO_EFFECTS_PATH (2 sites, loader nvvfx), NV_AR_SDK_PATH (1 site, loader gémeo nvAR 0x154a50), ProgramFiles (4 sites), CUDA_ENABLE_MODULE_LAZY_LOADING (1 site, via wrapper GetEnvironmentVariableA 0x1b0bb0, chamador único 0x1adf02); getenv: 0 sites. USE_APP_PATH ocorre exactamente 1× no Core (UTF-16LE em 0x244718), referenciado de 3 sítios (0x11c77d, 0x11cd24, 0x154a71) sempre como VALOR comparado (loops de 13 wchars), nunca como nome de variável. Nenhuma outra variável pode accionar o ramo."
- [ ] R57-OT-5: "Item 1740 (caso patológico): o flag de override de assinatura 0x2c3ebc tem exactamente 3 referências no Core — leitura em 0x11814a, ÚNICA escrita em 0x118541 (dentro de 0x118110, derivada da comparação da cadeia de certificados: cmp $0x103, chamada via 0x2c3df0, setne), leitura em 0x118597; nenhum outro escritor (config/env/registo). O ponteiro do verificador alternativo 0x2c3dc8 tem o mesmo perfil (escrita só em 0x11ab50, dentro de 0x11a920). No caso patológico o desfecho depende SÓ da cadeia de certificados do ficheiro em runtime."
- [ ] R57-OT-6: "Item 1392 (o que resolveria): directório de debug do Core — CodeView RSDS, GUID 395b81629a092543a9f2d76832bbec34, age 1, PDB 'NvBroadcastCore.pdb'; 0 ficheiros .pdb em todos os extractos, GUID ausente do pacote, NVVideoEffects.dll ausente do disco (0 ficheiros), único script do instalador continua a ser launch_broadcast.ps1. (O GUID 6281… da R56-Q4 é o PDB de outro binário.)"
- [ ] R57-OT-7: "Veredictos de fecho por limite documentado: item 1392 nome DESCONHECIDO (0%) com rotas estáticas ESGOTADAS (enum público R55, tabela local R56, tabela CUDA OT-1, 18 sítios OT-3, PDB ausente OT-6) — só resolve com o PDB (GUID 395b8162…, age 1) ou com NVVideoEffects.dll + NvCV_GetErrorStringFromCode(-7503) em runtime no Windows (A16); item 1776 parcial com ramo local FECHADO a 100% ('NvCV error string unavailable') e ramo DLL-presente A16; item 1740 com mecanismo + inputs estáticos a 100% e desfecho em runtime reduzido a 2 factos observáveis (existe C:\\NVVideoEffects.dll? resultado da verificação de assinatura + override?)."
- [ ] R57-OT-8: "Perguntas novas para a R58: (a) identidade exacta do objecto de 0x1a1b40 / função 0x1b0960 em 0x19d7e0 (gémeo 0x19d940 / 'cudaGetLastError') — hipótese ~60% singleton de delay-load do cudart; (b) colisão de nomes no índice — BackgroundSourceSwap atribuído a 0x7ba20 (C654) e a 0x12b5b0 (item 172, 5347 B por .pdata) — reconciliar."
- [ ] R57-PQ-1 (item 1778): paradoxo dos handlers RESOLVIDO — `DispatcherContext.HandlerData` é o endereço do campo HandlerData RVA dentro do UNWIND_INFO (`&handler + 1`, Wine `RtlVirtualUnwind2` L4179), não `ImageBase + RVA`; decoder 640/640 sãos, 0 casos de frame GS alinhado em 468 funções; handlers são o CRT padrão do MSVC, nem mismatched nem latentes.
- [ ] R57-PQ-2 (item 1779): handler `0xd193c` = `__C_specific_handler` (scope table Count + registos 16 B, filtro com EXCEPTION_POINTERS, `RtlUnwindEx` via IAT `0x180108470`, caso C++ via `__DestructExceptionObject`); censo das 79 scope tables: counts {1:66, 2:10, 4:2, 3:1}, finally em 76 entradas, 0 más.
- [ ] R57-PQ-3: decoder `0xcfe6c` (cauda `0xcff47–0xcff8d`) e worker `0xd3ad4` lidos na íntegra; esquema de int comprimido (tabelas `0x18010d910`/`0x18010d920`) = forma optimizada do `decode_uint` do Wine; worker valida via `0xd4eb4`/`0xd1c88`, type-matching via `0xd087c`, catch via `0xd4720`/`0xd2c14`, terminate via `0xd5348`; nomes dos sub-helpers NÃO atribuídos.
- [ ] R57-PQ-4a: rota das chaves = `NVMXNCLT_SetObject` (export do Core, RVA 0x9ab0, ord 16; 38 exports todos nomeados); máscara fast-path bits 24/38/61 testada no `.node` (`0x50314`) e no Core (`0x9add`); mapa chave→caso completo (chaves 4..87, 34 casos); chave 24 → caso 4 → stub `0xfec0` (sempre 0); chave 38 → caso 12 → stub `0x31770` (sempre TRUE) → 0, ramo −9069 morto; chave 61 → caso 20 → log `0x1005` "Received Crash event from UI".
- [ ] R57-PQ-4b (item 1750, ABERTO): nomes nominais das chaves 24/38 continuam DESCONHECIDOS (0%) — rotas esgotadas: 0× PDB/símbolo, `main.js` ofuscado, renderer sem mapeamento, strings sem nomes de chaves, web/GitHub sem uso das chaves internas, só a versão 2.3.0 local; resolveria um PDB/header da API `NVMXNCLT_*` ou a UI antiga — vai para a R58.
- [ ] R57-PQ-5 (item 1748): excepção C++ que escapa do `.node` → `terminate()` (FindHandler, sem handler) → `abort()` do CRT estático do `.node` (`0xd5348`) → `int 0x29` FAST_FAIL_FATAL_APP_EXIT (código 7; flag `_CALL_REPORTFAULT` = 0x2 em `0x149330`) → morte pelo kernel, sem Crashpad (VEH só trata heap corruption; SIGABRT nunca é levantado nesta instância do CRT; UEF contornado pelo fastfail); exit code `0xC0000409` no ramo primário ou 3 no fallback `_exit(3)`; sem evento JS `uncaughtException`, sem minidump, sem telemetria; residual live (A16): exit code exacto + WER.
- [ ] R57-PQ-6: identificações CRT de apoio — `0xd0a30`=`__DestructExceptionObject`, `0xd08c0`=`__CxxFrameHandler3`, `0xd0948`=`__CxxFrameHandler4`, `0xcfab4`=`__fastfail`, `0xd5348`=`abort()`, `0xceb68`=`__report_gsfailure`; `.node` estaticamente ligado ao CRT (12 DLLs importadas, 0 CRT DLLs).
- [ ] R57-PQ-7: processo main = Electron 39.8.9 / Chrome 142.0.7444.265 (string no exe).
- [ ] R57-RG-1: Nome semântico do validador `0x74030` RESOLVIDO como o predicado da **"Effect compatibility matrix"** (item 1753, residual): a string `"Initializing Effect compatibility matrix"` está em `.rdata` na VA `0x180234478` (1 única referência no Core, `lea` em `0x73f89`); o inicializador `0x73f30` (0x73f30–0x7400c, 0xdc B) loga-a e enche o vector em `[singleton+0x10]` com os 24 bits 0x2…0x1000000; único chamador `0x2098a`, após o accessor do singleton `0x73ec0` (objecto em `0x1802c2ca8`, 4 call sites). O validador devolve 3 = compatível / 1 = incompatível (provado pelos dois consumidores: `0x87ec0` traduz 3→0 senão −901; `0x748b0` aceita 3 e 2, rejeita 1). Referências públicas: FAQ NVIDIA ("Not all effects can be combined"); `effects.md` do instalador ("The server advertises the exact incompatible groups (by public id) in its `instructions`"); a regra 8 (MicSV+MicBNR/MicREC) corresponde ao exemplo público "Studio Voice cannot be combined with microphone background noise reduction". Residual DESCONHECIDO: o nome do valor 2 (morto nesta build) e o nome exacto do método em fonte — só PDB/fonte.
- [ ] R57-RG-2: Corpo completo de `0x748b0` após retirar o bit (item 1753, residual — FECHA): `0x748b0(singleton, vector, bit, &set)` — vector vazio → 3; push do bit; valida 3× com cópias (==3 → 3; ==2 → 3; !=1 → 1; ==1 → rejeição); na rejeição retira o bit, remove o PRIMEIRO elemento (memmove), recursão (r12d), reinsere-o na frente, remove o ÚLTIMO elemento, recursão (r14d), re-anexa-o; se algum resultado != 3 → 1; se ambos == 3 → constrói vector novo = vector + bit e regista-o no set por `0x73bc0` (insert de `std::set<std::vector<qword>>`, nó 0x38 B, 1 único chamador `0x74b0e`), destrói o temporário e devolve 1. É uma busca recursiva de subconjuntos incompatíveis por aparagem das pontas com memoização. O chamador `0x74ce0` (0x74ce0–0x74fa2, 1 único chamador `0x59331`) enumera, para uma máscara, as combinações incompatíveis registadas e escreve as máscaras-OR em out[] com a contagem em out+8. Os 3 calls idênticos ao validador são redundantes em efeito (validador determinístico — nenhuma escrita no singleton); o teste `!= 1` do 3.º call é inalcançável. No nosso programa: validação por tabela de conflitos + busca do subconjunto mínimo incompatível com memoização, não força bruta à máscara inteira.
- [ ] R57-RG-3a: Setter do bool do gate `0x88370` NÃO EXISTE no Core (item 1753, residual — FECHA como negativo provado): `0x88370` lido por inteiro — mapa vazio → 1; chave presente → bool guardado; chave ausente → insere com bool 0 e devolve 0. Só 2 call sites (`0x885f7` em `0x88470`; `0x88cd4` em `0x88c80`) e só 6 referências ao global `0x2c2ce0` no Core inteiro, todas contabilizadas (builder `0x86470`, resolvedor `0x88470`, loader `0x91840`, leitura em `0x88c80`, destruição estática). O builder inicializa o mapa do gate (registo+8) só com o nó-cabeça — 0 inserts; os 3 inserts do loader vão para os mapas +0x28/+0x38. Nenhum `mov $0x1,0x20(%reg)` fora da stack escreve num nó do gate (o único, `0x5a419`, é outro struct). Consequência: o bool NUNCA é 1 — o ramo de validação de `0x88c80` só é alcançável na PRIMEIRA consulta ao gate do processo; o log "Effect change already in flight" descreve a intenção, não o comportamento efectivo. Correcção à R56: o gate é um latch de primeira consulta, não uma flag que alterna.
- [ ] R57-RG-3b: Lista de 15 efeitos do processor-type descodificada por inteiro (NOVO): array em `[obj+0x31f0]`, count 15 em `[obj+0x31f8]`: {0x2 EC, 0x4 BGBlur, 0x4000 MicBNR, 0x8000 MicREC, 0x20000 SpkBNR, 0x40000 SpkREC, 0x8 BGRep, 0x200 BGRem, 0x40 AF, 0x10000 MicSV, 0x80 VIG, 0x100 VDN, 0x1000 VSR, 0x2000 FGX, 0x20 VKL} — o 15.º é VKL (`r13 = 0x20` em `0x2080b`). É este array que `0x2dab0` entrega a `0x88470`, que por sua vez consulta o gate para cada índice e popula o mapa do gate (tudo a 0) como efeito lateral. Faltam RLG (0x10), ASL (0x400), 3DVC (0x800) e os 5 órfãos — nenhum tem processor-type resolvido por esta via.
- [ ] R57-RG-4: Nomes dos 5 órfãos continuam DESCONHECIDOS (itens 1632/1688), com estreitamento novo pela matriz de compatibilidade: grupo 4 {16,22,24} é incompatível com QUALQUER efeito de vídeo (regras G-C, 6, 7); grupo 5 {6,23} é incompatível com QUALQUER efeito de mic (regra G-A). Vias novas tentadas: `effects.md` (15 effectIds públicos + "The server advertises the exact incompatible groups (by public id) in its `instructions`"); FAQ NVIDIA ("Not all effects can be combined"); pesquisa MCP/incompatibilidades (skill pública, FAQ, release notes 2.3.0 — nada para além dos 15 públicos); `.node` (só 2 strings "compat", sem nomes); lista de 15 do processor-type (órfãos ausentes). Só fonte/PDB ou as `instructions` do servidor MCP ao vivo (app no Windows com GPU — A16) resolvem.
- [ ] R57-RG-5: GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` continua DESCONHECIDO (item 1692) — 7.ª pesquisa web (2026-12-07 ~23:46 UTC), 0 resultados relevantes (mesmo ruído NCBI CDD/DataONE/EGA/IOP/BU). Exclusão nova: o IID de `IKsPropertySet` é `31EFAC30-515C-11d0-A9AA-00aa0061be93` — não é o GUID mistério. Só fonte/PDB resolve.
- [ ] R57-RG-6: Texto literal de `ksproxy.h` RECUPERADO (item 1693 — FECHA): pacote NuGet oficial `Microsoft.Windows.SDK.CPP` 10.0.26100.9457 (nuget.org; 160 635 998 B, SHA256 `1c8b332abba402808880ddba4d70e663f834ded44cf4771a2c191e9485e7cdcd`); extraídos só `c/Include/10.0.26100.0/shared/ksproxy.h` (23 649 B, 872 linhas) e `ks.h` (182 024 B, 6 600 linhas). `DECLARE_INTERFACE_(IKsPropertySet, IUnknown)` (L732–775): **Set, Get, QuerySupported** — nesta ordem (slots 3/4/5); Set 6 args, Get 7 args (+`BytesReturned`), QuerySupported 3 args (+`TypeSupport`); IID `31EFAC30-515C-11d0-A9AA-00aa0061be93`; `KSPROPERTY_SUPPORT_GET 1` / `KSPROPERTY_SUPPORT_SET 2`. `ks.h` NÃO declara `IKsPropertySet` (0 ocorrências) — a declaração vive só em `ksproxy.h`. A vcam não está trocada. 5.ª confirmação da ordem (binário + exemplo MS + VidCap Pearson + windows-rs + literal do SDK).
- [ ] R58-KE-1 — "[ARQUITECTURA] CORRECÇÃO aos decimais da R57: a família 0xFFFFD1xx é −12002/−12001/−12000 (não −11938/−11937/−11936 — erro de 64 na conversão da R57; hexadecimais certos): −12002 = nenhuma GPU NVIDIA encontrada (NvAPI_EnumPhysicalGPUs 0xE5AC921F devolveu NVAPI_NVIDIA_DEVICE_NOT_FOUND = −6, enum público; Core 0x18002e41d + cmps em 0x180030eae/0x1800311d6 testados pelos chamadores), −12001 = falha genérica da enumeração/probe (Core 0x18002e46b + 0x180106469/0x180106827/0x180106890/0x1801068dc; OTA 0x140013149/0x140013507/0x140013570/0x1400135bc), −12000 = 'nenhuma GPU NVIDIA' nos ramos de índice/ciclo/fetch-da-versão (Core 0x180106487/0x1801067bd/0x18004a9d6; OTA 0x140013167/0x14001349d); a função de probe é a MESMA nos dois binários (Core 0x1801063d0 = OTA 0x1400130b0, ambas 1399 B, mesmos 6 sítios, mesmos saltos, mesmas 11 strings incl. 'comupte'/'indiex'); mínimo de driver exigido 572.61 (0xdfad, fn 0x18004a840); nomes simbólicos continuam DESCONHECIDOS (0%). Fonte: R58-KE.md KE-1."
- [ ] R58-KE-2 — "[ARQUITECTURA] dxcompiler/d3dcompiler_47/NVI2 NÃO produzem −9114/−9109/−7600/−12002/−12001/−12000 (100%): objdump -d integral dos 3 DLLs, 0 imediatos reais nos 6 padrões, sobre 26 acertos de padrão de bytes (dxcompiler 21, d3dcompiler 2, NVI2 3) — todos coincidências; fora do Core+OTA, todos os restantes acertos 0xFFFFD1xx do instalador são rel32 de call/jmp/Jcc, limites de instrução ou dados (.rdata do exe: dois dwords −12000 numa tabela de constantes de codec). Fonte: R58-KE.md KE-2."
- [ ] R58-KE-3 — "[ARQUITECTURA] Nomes de −9114/−7600 continuam DESCONHECIDOS (0%, itens 1727/1728): tabela CUDA do OTA (134 entradas) não contém 9114/7600/7502/7503 nem 11938/11937/11936; decimais '11938'/'11937'/'11936' 0× em texto nos 34 PEs; web fechada para os valores corrigidos ('-12001' OR '-12002' OR '-12000', 0 relevantes); páginas públicas de Return Codes da Maxine listam os nomes NVCV_ERR_* sem valores numéricos (só NVCV_SUCCESS = 0); só resolve o PDB do Core (GUID 395b8162-9a09-2543-a9f2-d76832bbec34), o PDB do utilitário OTA ou o fonte mediafile_io / local_processor/ota — agora para 3 enums (0xFFFFDCxx, 0xFFFFE2xx, 0xFFFFD11E–0xFFFFD120). Fonte: R58-KE.md KE-3."
- [ ] R58-KE-4 — "[ARQUITECTURA] Tempo real da reconfiguração continua DESCONHECIDO (A16, item 1716, estreitado — só runtime): censo alargado a 10 imports de tempo/espera por parse do directório de imports (r58_ke4.py) — QPC 12, QPF 6, GetTickCount 10, Sleep 16, WFSO 8, WFSOEx 2, SCVSRW 2, GSTFT 7 (recontagem independente reproduz a R57), FileTimeToSystemTime 2 e SleepConditionVariableCS 2 (novos); GetTickCount64/timeGetTime/QueryUnbiasedInterruptTime/GetSystemTimePreciseAsFileTime NÃO importadas; rdtsc/rdtscp 0; ZERO referências a qualquer das 10 nas 13 funções da região do descodificador 0xe0000–0xe3000; o único Sleep do caminho é o retry Sleep(1) × 1000 do chamador picture-decode (fn 0x1800dfcc0, 0x1800dfd79: cresce decoder+0x910 de 1 em 1, chama o reconfigurador 0xe23b0, pior caso ~1000 ms + 1000 reconfigurações); nvcuvid.dll não vem no instalador. Fonte: R58-KE.md KE-4."
- [ ] R58-Q1-1 — 0x1e9b40 é o enumerador de dispositivos de vídeo DirectShow: CoCreateInstance(CLSID_SystemDeviceEnum) → ICreateDevEnum::CreateClassEnumerator(CLSID_VideoInputDeviceCategory) → IEnumMoniker::Next → IMoniker::BindToStorage(IPropertyBag) → Read("FriendlyName") → GetDisplayName (deviceUUID) → BindToObject(IBaseFilter) → enumeração de modos. 2 callers: 0x1ed933 (r9b=0, completa) e 0x1edbfa (r9b=1, só nomes). Retorno 0 ou -200.
- [ ] R58-Q1-2 — O lookup do mapa de exclusão (0x1ea02b–0x1ea0c0) é um teste de SUBSTRING: nome lowercased (towlower) + std::wstring::find (0x9d280) em scan linear sobre a árvore std::map; NÃO é std::map::find e não usa o comparador. entry+0x01 = achado (0/1), entry+0x08 = bool do mapa.
- [ ] R58-Q1-3 — Comparador 0x1e3c30 = std::less<wstring>; único caller 0x1e1e3f dentro de _Insert; sem .pdata própria. O lookup de exclusão não o usa.
- [ ] R58-Q1-4 — Exclusão (achado && bool==1): log "[VIDSRC] Unsupported device (<count>) <nome>" (file:line 828, nível 1); flags |= 4; friendlyName += " (Unsupported)"; entry+0x00 = 0; dispositivo NÃO contado, NÃO passa por BindToObject/modos, NÃO entra em V_main.
- [ ] R58-Q1-5 — Dedup em V_main (0x1ea866–0x1eab53, stride 0x68): casa por friendlyName ou nome+" (Unsupported)"; se o elemento casado tem +0x04 == 1, o bool do mapa decide.
- [ ] R58-Q1-6 — CameraDeviceEntry (0x68 B) refinado: +0x00 validade (0/1), +0x01 achado-no-mapa, +0x04 dword (2 = com modos; 1 = origem desconhecida), +0x08 bool de exclusão, +0x10 friendlyName, +0x30 deviceUUID (display name), +0x50 vector<CameraMode>.
- [ ] R58-Q1-7 — Enumeração de modos: 0x1ff200 cria helper 0x168 B com duas vtables; o out-pointer é helper+0x08, logo o método chamado é o slot 3 da vtable interna 0x263118 = 0x203380 (não 0x1ff770). 0x203380 cria FilterGraph (CLSID_FilterGraph/IID_IFilterGraph) e CaptureGraphBuilder2 (CLSID_CaptureGraphBuilder2/IID_ICaptureGraphBuilder2), QueryInterface IID_IGraphBuilder; erro "Failed to get video interfaces! err :".
- [ ] R58-Q1-8 — Helpers de 0x1e9b40: 0x55d30 = std::to_string(int); 0xbac0 = concat de wstrings; 0x9e1d0 = formatador wide→narrow para o log; 0x1e300 = ctor do stream de log (vtable 0x22ebf8, dtor 0x23630); 0x13570 = append de literal C; 0x1e13c0 = find em wstring; 0x16390 = emissor do log.
- [ ] R58-Q1-9 — Strings provadas: " (Unsupported)" (0x261758), "Failed to bind with Filter Object err:" (0x261778), "Enumerating modes for DShow device (" (0x2617a0), ":err:" (0x2617c8), "Failed to activate device (" (0x2617d0), "Failed to BindToStorage" (0x2617f0), "Failed to create the Instances of CLSID_SystemDeviceEnum" (0x261690), "Unsupported device (" (0x261740), "Failed to get video interfaces! err :" (0x2634d8).
- [ ] R58-Q1-10 — 0x4d760 É o construtor lazy-init do singleton .node (0x18015f1e0): inicializa os nomes das DLLs (NvBroadcastCore.dll, avatar_profile.dll), "uiData"/"completeState", o std::map em +0xe8 e a lista de efeitos em +0xf8 = 0x180149f60 (tabela estática em .data) com count +0x100 = 15. Nenhuma escrita em +0xf8/+0x100 fora do init.
- [ ] R58-Q1-11 — Tabela de efeitos (15 × 0xe8 B): +0x00 bitmask, +0x08 kind, +0x10 nome, +0x18 título, +0x20 descrição, +0x38 (a,b), +0x48 ("" exceto "Natural Gaze" no eyeContact), +0x98 (high dword 0x32 vídeo / 1 áudio). Kinds: 56 backgroundblur, 28 bgReplacement, 52 backgroundremove, 29 AutoFocus, 46 videoDenoise, 65 videoSuperResolution, 66 videoFrameGeneration, 8 eyeContact, 47 vignette, 4 microphoneNoiseRemoval, 5 microphoneEchoCancellation, 6 speakerNoiseRemoval, 34 speakerEchoCancellation, 51 virtualDeskLight, 45 studioVoice.
- [ ] R58-Q1-12 — "Kind 12" = CORE_EVENT_CAPTURE_IMAGE: é o caso 12 do switch em 0x55d00 (r8d=12), não um kind da tabela (a tabela não tem kind 12). Enum r8d de 0x55d00: 2=GET_SUBSCRIBED_EFFECT, 6=DETECT_DEVICE/camera, 7=SELECT_DEVICE/camera, 8=DETECT_DEVICE/microphone, 9=SELECT_DEVICE/microphone, 10=DETECT_DEVICE/speaker, 11=SELECT_DEVICE/speaker, 12=CAPTURE_IMAGE, 18=text_prompt.
- [ ] R58-Q1-13 — Switch de 0x55d00 — o que cada caso escreve em +0xe4: 7 → 7; 9/11 → deviceIndex (int, da propriedade JS "deviceIndex"); 12 → kind do efeito casado na tabela (ou 0 no caminho de log ">1 efeitos", file:line 0x45f); 13 → conversão N-API int32 via 0x49510 (sem caller conhecido — provavelmente morto/legado); 2/6/8/10/18 → default, sem escrita.
- [ ] R58-Q1-14 — 0x4d760 tem 163 call sites em 52 funções distintas no .node; 6 funções leem a lista de efeitos após chamá-lo: 0x51590, 0x51ca0, 0x55d00, 0x57cb0, 0x5c560, 0x5ca90.
- [ ] R58-Q1-15 — CORRECÇÃO (sem número C): IAT 0x229d68 é ole32.dll:CoCreateInstance — a enumeração é DirectShow/COM, NÃO SetupAPI (R57).
- [ ] R58-Q1-16 — CORRECÇÃO (sem número C): lista+0xb8 = count de dispositivos enumerados (epílogo de 0x1e9b40, 0x1eb67d), não "tamanho do mapa" (R57-Q1-10).
- [ ] R58-Q1-17 — CORRECÇÃO (sem número C): o kind do match loop é elemento+0x08, não +0x00 (+0x00 é o bitmask) (R57-Q1-15).
- [ ] R58-Q1-18 — CORRECÇÃO (sem número C): "kind 12" é o caso 12 = CORE_EVENT_CAPTURE_IMAGE, não um kind da tabela de efeitos.
- [ ] R58-Q2-1 — NvAPI — 10 wrappers de QueryInterface no Core (não 5): `0x19a380` NvAPI_EnumPhysicalGPUs (`0xE5AC921F`, 6 call-sites), `0x19a450` NvAPI_GPU_GetArchInfo (`0xD8265D24`, 2), `0x19a520` NvAPI_GPU_GetBusId (`0x1BE0B8E5`, 1), `0x19a5f0` NvAPI_GPU_GetBusSlotId (`0x2A0A350F`, 1 — CORRECÇÃO: a R57 chamava-lhe 'PCI device ID'; o nome oficial é GetBusSlotId, a semântica do valor mantém-se por `CU_DEVICE_ATTRIBUTE_PCI_DEVICE_ID` = 'PCI device (also known as slot) identifier'), `0x19a6c0` NvAPI_GPU_GetFullName (`0xCEEE8E9F`, 3), `0x19a790` NvAPI_GPU_GetGPUInfo (`0xAFD1B02C`, 2), `0x19a860` NvAPI_GPU_GetPCIIdentifiers (`0x2DDFB66E`, 1; wrapper de 240 B, encaminha 5 args), `0x19a950` NvAPI_GPU_GetSerialNumber (`0x14B83A5F`, 2 — só na tabela NVFC, ~70%), `0x19aa20` NvAPI_SYS_GetDriverAndBranchVersion (`0x2926AAAD`, 2), `0x19a2b0` ID `0x019185BE` DESCONHECIDO (1 call-site `0x17da9c`; struct com versão `0x20034` = v2/52 B, byte em +0x24 que põe `[obj+0x210]=1`; ausente do header oficial e da NVFC; 3 pesquisas web sem identificação). Prova: imediato `mov $0x…,%ecx` 3× no corpo de cada wrapper + tabela oficial NVIDIA/nvapi `nvapi_interface.h` commit `d08488fc` (MIT) lida na íntegra. 100% para os 4 IDs-alvo e o censo; 70% GetSerialNumber; 0% `0x019185BE`.
- [ ] R58-Q2-2 — Registo de restrições de GPU — campo `+0x4`: os únicos dois dwords do blob de 0x40 B nunca escritos pelo inicializador estático `0x1250` (`rsp+0x24`, `rsp+0x44`) e nunca lidos por `0x90f60` nem pelo colector `0x92bc0`. Melhor explicação (85–90%): padding de alinhamento entre a chave int (`+0x0`) e o descritor de 8 B alinhado em `+0x08` — entrada = `struct { int key; Descriptor desc; }`; alternativa: campo int32 reservado/não inicializado. 100% que nunca é escrito nem lido. CORRECÇÃO à R57-Q2-4: o campo `+0x08` (`0x1000` VSR / `0x2000` FG) é NUMÉRICO, não um nome (char*): censo dos 100 call-sites do helper de log `0x266a0` — 63 memory-load, 16 register, 21 aritmética, ZERO `lea` e ZERO imediato; o log imprime `effect=4096`/`effect=8192`; é um código/flags do efeito (bit 12 VSR, bit 13 FG), nome semântico exacto DESCONHECIDO.
- [ ] R58-Q2-3 — Notificação `state_type=1` (item 1734): o Core NÃO a pode produzir — os dois únicos produtores Core usam imediatos hardcoded: fn `0x38940` (`movl $0x3,0x17(%rbp)` em `0x38a68`) e fn `0x38ba0` (`movl $0x2,0x1f(%rbp)` em `0x38cc8`); censo do dispatcher completo (14 sítios, só 2 com tipo 5). Layout do payload: `{state_type+0x0, ?+0x4=1, previous+0x8, current+0xc}`. Única rota: o wrapper `0x3fdf0` chamado por código externo (DLL de efeito) com `payload[0]=1`; o `.node` valida {1,2,3} mas não pode injectar notificações no dispatcher do Core. Produtor DESCONHECIDO com regra de parada — resolve a DLL de efeito (OTA, D-L2-1) ou runtime (A16). 100% que o Core não produz 1.
- [ ] R58-Q2-4 — Notificações tipos 11/15 (item 1559): produtores DESCONHECIDOS com regra de parada — rotas internas esgotadas. O wrapper `0x3fdf0` é guardado em manager+`0xEE48` (setter `0x33444` → `0x88820`, que guarda o 6.º arg de stack em `+0xbc48`); usos internos do ponteiro guardado: `0x8de7f`/`0x8e01a`/`0x8f20a` → fn `0x7a7d0` (40 indirectas, todas `call *(%rax)`/`call *0x8(%rax)` = releases de vtable, não invocações), `0x8f411` → fn `0x7b770` (ZERO indirectas), thunk `0x90dc0` → `0x7e880` (getter de byte-flag, irrelevante). Rota `0x3d0d0`: ZERO chamadores directos; endereço tomado em `0x338b8`/`0x457a5`/`0x457ce` como uma de três alternativas guardadas em obj+`0xfbf0`/`+0xfbf8`/`+0xfc00`, nunca chamadas internamente. O edx selector vem de fora do Core. Resolve a DLL de efeito (OTA, D-L2-1) ou runtime (A16). 100% que nenhuma rota interna produz 11/15.
- [ ] R58-Q2-5 — `message_type` 1 vs 3 (item 1648): semântica continua DESCONHECIDA, estreitada (~40%). Grep exaustivo: 'message_type' em NENHUM ficheiro JS/texto de qualquer extract (rodada54/extract, rodada56/extracted, rodada35/modules, rodada51/extracted); só matches binários (.node, NVIDIA Broadcast.exe — IPC interno do Chromium/Electron, excluído — NvInstallerUtil.dll, NvTelemetry64.dll, opencv_world4100.dll, libGLESv2.dll). Nenhum código do Core guarda message_type=3; os três sítios `movl $0x1,0x18(...)` verificados e excluídos como structs alheias (`0xd78a3` config/estado, `0xe420f` flag, `0x18fdc7` sink spdlog). O mapeamento do sender (1→2, 2→3, resto→1) continua a ser a única lógica produtora; o Core só passa selector 1 → tipo 2. Resolve observação do UI em runtime (A16) ou a fonte do UI.
- [ ] R58-Q2-6 — slotA dos selectores 20/21 (item 1757): RESOLVIDO = 3 (100%). Ambas as entradas estáticas do registo têm slot (`+0x10`) = 3; o caminho de acerto de `0x90f60` põe `*out` = 3 antes do check `be18`; a notificação tipo 14 leva {slotA=3, efeito: 1 VSR / 2 FG}; o `action`=3 do descritor `.node` concorda; o JS recebe `{type: 3, effect: 1|2}`. O registo acerta sempre para 20/21, por isso o caminho local de falha nunca corre para eles. Fecha o DESCONHECIDO (runtime) da R57-Q2-14 estaticamente. Nenhum JS contém 'minimumGpuSeries' — a tabela de efeitos não está nos extracts JS.
- [ ] R58-Q2-7 — Registo de restrições de GPU — filler (item 1766): RESOLVIDO 100% — o registo É preenchido pelo Core, pelo seu inicializador estático fn `0x1250` (197 B): operator new(0x40) via `0x1b2e48` (malloc, IAT `0x229830`) + `memmove(dst, src, 0x40)` via thunk `0x1df10e` (IAT `0x2296f8`, VCRUNTIME140 memmove) + store do end em `0x12f6` (`[0x2c2d30]`=rax+0x40 — o store que a R57 não viu) + atexit do dtor `0x26df0` (via `_crt_atexit` IAT `0x2299e8` / `_register_onexit_function` IAT `0x2299d8`). Duas entradas hardcoded: chave 20 (VSR): `+0x08`=`0x1000`, slot 3, minArch `0x170` (Ampere), minSeries 30; chave 21 (FG): `+0x08`=`0x2000`, slot 3, minArch `0x190` (Ada), minSeries 40; minTensor 0 em ambas; `+0x04` nunca escrito. Validação cruzada: bate com os logs 'requires Ampere or newer' / 'requires Ada or newer'. Nenhum outro escritor existe (só 5 referências a `0x2c2d28` em todo o Core) e nenhum dos 38 exports devolve o registo. CORRECÇÃO: refuta a R57-Q2-6 ('NÃO é o Core'). Micro-questão aberta: o dtor `0x26df0` itera elementos de 16 B, não as entradas de 0x20 B — provavelmente helper de outro vector; o registo é 'leaked' de propósito.
- [ ] R58-Q2-8 — Wrapper `0x19a5f0` — constante re-verificada por leitura directa do corpo (100%): `0x2A0A350F` aparece 3× como `mov $0x2a0a350f,%ecx` em `0x19a635`, `0x19a66c`, `0x19a691`. CORRECÇÃO: o wrapper real é `0x19a5f0..0x19a6b0` (ret em `0x19a6b0`, 193 B = 0xC1), não 40 B — a entrada .pdata de 40 B é só o fragmento do prólogo (pdata 40+135+18). Nome oficial: NvAPI_GPU_GetBusSlotId (`nvapi_interface.h`, commit d08488fc).
- [ ] R58-Q3-1 — **R58-Q3-T1a (CORRECÇÃO):** MicEchocan, não AutoFocus/CamAutoframe, é o nome do handler `0x61ff0` / SetObject índice 5 / entrada id 4 — a string em RVA 0x22bb28 lida do ficheiro é 'MicEchocan'; AutoFocus (JS, bit 64) = CamAutoframe (Core) = SetObject índice 29 → handler `0x5dc80` → entrada id 15 → bit 0x40. O rótulo da R57-Q3-3 sobre id 4 / `0x61ff0` / índice 5 está errado.
- [ ] R58-Q3-2 — **R58-Q3-T1a:** Nenhum call site do `.node` selecciona o índice 5 ou 29: o índice é data-driven (campo +0x30 da entrada em fila); ambos exigem tamanho 12 e passam pelo mesmo site 0x5745d (kinds 2/8/9/13 de `0x57110`), com ebx=entrada+0x30, r14d=12, rbp=entrada+0x38, rcx=singleton `0x4d760()`.
- [ ] R58-Q3-3 — **R58-Q3-T1a:** Wrapper `.node` `0x502e0`: (rcx=obj, edx=index, r8=struct, r9d=size); guarda `0x4e0b0` (−10 hModule nulo, −3 byte obj+0 zero); fast-path máscara {24,38,61} → `GetProcAddress('NVMXNCLT_SetObject')`; chamador `0x57110` (worker, switch exterior kind 0..0xd em obj+0x70, drenagem do vector obj+0x1e0, switch interior por kind com tamanhos fixos 3/8/12/40/60/64/88; kind 5 exterior = batch via SetObject(59,16)).
- [ ] R58-Q3-4 — **R58-Q3-T1a:** Core `0x9ab0` (NVMXNCLT_SetObject): validação de tamanho por índice (máscara {4,5,6,29,34}→12; 30→40; 9/10→88; 40/51→88; 34→12; 47→12; 8→3; 33→8; 36→80; 35→32; 37→32; 50→8; 59→16; 60→40; 74→112; validadores 7/39, 28, 14, 64, 86, 87, 45, 65, 66, 75, 77, 80, 81, 82); dispatcher `0x5b170` (index−4): 5→`0x61ff0`, 6→`0x64060`, 29→`0x5dc80`, 34→`0x64690`.
- [ ] R58-Q3-5 — **R58-Q3-T1a:** Os 3 call sites restantes de `0x502e0` são data-driven (mesmo idioma `lea`): 0x66428 (index=rdi+0x56, size=rdi+0x60), 0x667bf (index=rdi+0x57, size=rdi+0x40), 0x8c172 (index=rsi+0x51, size=rsi+0x28).
- [ ] R58-Q3-6 — **R58-Q3-T1b:** Handler `0x64060` (SpkrDenoise, SetObject índice 6): slot+0x4 = 0 constante — edi é zerado à entrada (0x640a2) e preservado pelas 4 chamadas intermédias (`0x1bad18`, `0x1baae4`, `0x1b4e88`, `0x1b4e6c`, `0x2e5a0`) e pela ABI (callee-saved); a hipótese 'edi variável' da R57 está errada; é a entrada id 0. Irmãos: `0x61ff0` MicEchocan id 4 modo 1; `0x64690` SpkrEchocan id 1 modo 2, slot+0x4=1.
- [ ] R58-Q3-7 — **R58-Q3-T1b:** slot+0x8 (2 em SpkrDenoise/SpkrEchocan): copiado fielmente por `0x577a0`/`0x876c0` para a struct passada a `0x88c80` (rdx), mas nunca lido por `0x88c80` (lê +0x0/+0x4 e despacha por id) nem pelos copy helpers — consumidor DESCONHECIDO; correlação +0x8=1↔ids 3,4,7, =2↔ids 0,1, =3↔maioria é incidental (o id determina ambos).
- [ ] R58-Q3-8 — **R58-Q3-T1c (CORRECÇÃO):** O bit 0x800 (2048) NÃO aparece em nenhuma lista/tabela do `.node`: é apenas uma das 24 posições varridas pelo builder `0x5ca90` (rcx=2, duplica até >0x1000000) e ignorada por não ter entrada na tabela associated_effects (15 entradas, sem 0x400/0x800/16); sem mapa no Core `0x8d060`; não é FLAG de combinações. A frase da R57-Q3-9 '0x800 aparece na lista do `.node`' é imprecisa (e inclui erradamente o 16).
- [ ] R58-Q3-9 — **R58-Q3-T2a:** O blob é o CUstream criado por NvAR_CudaStreamCreate: `0x141280` chama o stub de delay-load `0x154ec0` (&0x48(%rsp)) — string 'NvAR_CudaStreamCreate' em 0x2490e0, IAT 0x2291e8; o stream vai como r8 para `0x141e80` → rdx para o ctor `0x13ed00` (`mov %rdx,(%rcx)`) → graph+0x0. Referência pública: NVIDIA AR SDK, NvAR_CudaStreamCreate(CUstream*) = wrapper de cudaStreamCreate().
- [ ] R58-Q3-10 — **R58-Q3-T2a:** `0x125b70` devolve rax = 0x1802c4620 (objecto global fixo, acessor lazy singleton por TLS, gs:0x58, índice 0x2daed8, byte +0xa000, contador 0x2c48f0). `0x126460` (rcx=pipeline, dl=flag): temporização QPC/QPF (freq 10.000.000), config copy + `0x136910`/`0x1377c0` se r15+0x108==0, check `0x123c50`, constrói descritores de stage 0x18 B (nomes incl. 'GreenScreen') e chama `0x142390` ('Invalid post-processing graph config'); `0x1484b0` reconcilia a config contra o vector de stages em +0xb0.
- [ ] R58-Q3-11 — **R58-Q3-T2a:** Layout do grafo: +0x0=CUstream, +0x8/+0x10/+0x18=vector#1 de stages (preenchido por `0x141e80` via `0x140410` CreateAndInitStage por descritor), +0x20/+0x60=sub-objectos via `0x11d440`, +0xa8/+0xb0=vector#2 (vazio na construção; escritor DESCONHECIDO).
- [ ] R58-Q3-12 — **R58-Q3-T2b:** A classe dona de `0x15b9c0` NÃO pode ser nomeada neste DLL: nenhuma vtable o referencia (bytes.find −1), nenhuma relocação o aponta (censo 3297 DIR64), nenhuma chamada directa; o mesmo para `0x15a670` e `0x161f80` — as 3 funções são código morto/inalcançável aqui; os TypeDescriptors NvMaxineResize (0x2b18b8) e NvMaxineTransfer (0x2b1988) existem mas nenhum COL os referencia; a implementação provável está em NVVideoEffects.dll (ausente do payload, OTA).
- [ ] R58-Q3-13 — **R58-Q3-T2b:** `0x15a670` (0x11f B) e `0x15b9c0` (0x174 B) são DUAS classes distintas da família Resize (mesmo par de parsers `0x19d390`/`0x19d4d0` e helper de erro `0x15a5b0`, códigos −1005/−2009/−1006), não dois Setups da mesma: blob em +0x18 e +0x140 / campos +0x148..+0x164 num, blob em +0x18 e +0x448 / campos +0x450..+0x46c + trampolim `0x11dd90` (&this+0x478) no outro.
- [ ] R58-Q3-14 — **R58-Q3-T2b:** Sub-objecto em +0x2c8 de `0x15b9c0`: stage embutido; o seu Setup (vtable+0x10) é chamado com (rcx=&this+0x2c8, rdx=blob de +0x18, r8=&string vazia SSO) — herda os parâmetros parseados pelo pai; a classe do embutido é DESCONHECIDA (vtable escrita pelo ctor ausente). Criação de stages: `0x140410` via registo de fábricas `0x13bbc0` (nome) + factory vtable+0x8.
- [ ] R58-Q3-15 — **R58-Q3-T2b:** `0x144d80` não é o runner dos Setups (faz strcmp de nomes e é chamado por `0x1453e0`, que não tem chamadas indirectas); o ponto exacto da invocação dos Setups via vtable+0x10 continua por localizar — rever a cadeia 0x149c80→0x14b770→0x144d80 na R59.
- [ ] R58-Q4-1a — Sessão é NvCVImage 0x928 B, ctor `0x114da0`: o objeto do writer é a classe NvCVImage (0x928 B, sem vtable); ctor zero-inicia formato/tipo (+0x0c/+0x10 = 0) e fixa pitch 0 (+0x18), modo 21 (+0x1c) e força 0.5f (+0x20), repetidos nas três instâncias do struct-formato (+0x00, +0x80, +0x310); wrapper `0x1150f0` aloca e constrói; holders em `0x76840` (sessão em outer+0x40) e `0x7e120`. (NÍVEL A, DESCOBRIR, 90–95%.)
- [ ] R58-Q4-1b — CORREÇÃO PROPOSTA a R57-Q4-3 (sem nº C): fmt+0x1c..+0x23 NÃO é `pixels` (void*): +0x1c = QualityLevel/modo 21 (STREAMING_MEDIUM) e +0x20 = strength 0.5f, escritos pelos ctors `0x20f90`, `0x579d0`, `0x114da0` (item 155/C293) e pelo sub-ctor `0x1212c0` no seu próprio +0x1c/+0x20; o struct-formato não tem `pixels` nesse offset. `pitch` (+0x18 = 0) e padding (+0x24..+0x27) mantêm-se. (NÍVEL A, DESCOBRIR, 95%.)
- [ ] R58-Q4-1c — Wrapper `0x12b070` escreve sessão+0x8f8/+0x8fc/+0x900: +0x8f8 = height (arg4/r9d), +0x8fc = width (stack arg9), +0x900 = arg3 (r8d, significado aberto); segundo leitor fn `0x12ec50` confirma +0x8f8 = height, +0x8fc = width e os defaults formato 30 / tipo 1. (NÍVEL A, DESCOBRIR, 90%.)
- [ ] R58-Q4-1d — Censo Alloc: 98 sítios, 0 visam sessão+0x80: `NvCVImage_Alloc` (thunk `0x11d440`) tem 98 sítios de chamada; nenhum usa `lea 0x80(%rXX)`; pitch/pixels do formato atual não vêm de Alloc para este objeto. (NÍVEL B, CONFIRMAR, 95%.)
- [ ] R58-Q4-1e — RESÍDUO: escritores não-zero de sessão+0x0c/+0x10 não encontrados: os campos ficam 0 e os defaults 30/1 aplicam-se; 47 candidatos varridos, todos falsos positivos (stack, outros structs, GUIDs, floats). (NÍVEL B, DESCONHECIDO — o que resolveria: um caminho de escrita via o holder/JS ou uma enumeração ao vivo.)
- [ ] R58-Q4-2a — Modo 48 B: +0x08 = framerateNumerator, +0x0c = framerateDenominator: construídos em fn `0x1f85d0` a partir de MF_MT_FRAME_SIZE (width/height) e MF_MT_FRAME_RATE (HI32=numerator → +0x08, LO32=denominator 0→1 → +0x0c); GUIDs confirmados byte a byte no .rdata (SUBTYPE `0x25dc68`, FRAME_SIZE `0x25dcf8`, FRAME_RATE `0x25dd08`); fps = num/den calculado em `0x1f8abc`–`0x1f8ad4`. Anomalia: no caminho de falha do frame-size (`0x1f892c`), +0x08 recebe o Data1 do GUID (FOURCC). (NÍVEL A, DESCOBRIR, 95% caminho normal.)
- [ ] R58-Q4-2b — +0x14..+0x16 = padding (7 bytes +0x11..+0x17): nunca escritos pelo construtor nem lidos com significado (comparador lê só +0x00..+0x0c; cópia lê +0x17/+0x18); padding natural entre o byte `type` (+0x10) e o vector alinhado a 8 B (+0x18); hipótese isVsr/isFrameGen refutada para o C++ (são campos JS). (NÍVEL B, DESCOBRIR, 85%.)
- [ ] R58-Q4-2c — CORREÇÃO PROPOSTA a R57-Q4-1 (sem nº C): fonte+0x0c é o denominador do frame rate, não "formato"; fonte+0x17/+0x18 são byte de padding / low byte do begin do vector, não "planar"/"gpu_mem"; o check fonte+0x20 != 0 é vector.end != 0. (NÍVEL B, DESCOBRIR, 90%.)
- [ ] R58-Q4-2d — RESÍDUO: semântica dos elementos do vector em modo+0x18 (8 B) e type do caminho DShow: o vector é preenchido do intervalo do loop exterior; os elementos podem ser pares {num,den} ou {FOURCC,type}; o que resolveria: trace da enumeração MF/DShow ao vivo ou a identificação do helper `0x1df10e`/da origem do intervalo. (NÍVEL C, DESCONHECIDO.)
- [ ] R58-Q4-3a — Formato 30 NÃO pertence ao enum dos modos da câmara: o CameraMode (48 B) não tem campo de formato; a sua chave é (width, height, framerateNumerator, framerateDenominator) e o formato de píxel é o FOURCC do GUID MF_MT_SUBTYPE, não guardado no modo. O 30 é default do struct-formato da sessão/cache. (NÍVEL B, CONFIRMAR, 90%.)
- [ ] R58-Q4-3b — RESÍDUO: conflito +0x0c (denominador vs formato): a cópia `0x147f70` põe o denominador do modo em formato+0x0c, mas o writer trata sessão+0x0c como formato (default 30) e passa-o ao efeito (F122); hipóteses H1 (structs diferentes com o mesmo prefixo de layout) vs H2 (fonte não é o modo). (NÍVEL B, DESCONHECIDO — o que resolveria: um escritor do formato em cache ou o uso a jusante de F122.)
- [ ] R58-Q4-4a — npad confirmado ao nível da fonte (item 1708): a doc pública Microsoft `/volatileMetadata` afirma que o MSVC emite macros `npad` (NOPs) junto a acessos `volatile` para criar um endereço associado a uma barreira de memória, registado nos metadados voláteis; ligado por omissão em x86/x64 desde o VS 2019 16.10. Isto confirma o mecanismo por detrás do discriminador npad ~90% de R57 (H10 por variável, H12 após stores). Resíduo: a regra exata de emissão por acesso (a doc diz "you may see"); resolver-se-ia com o fonte do MSVC ou um experimento controlado. (NÍVEL B, CONFIRMAR, 95%.)
- [ ] R58-Q4-5a — Layout de IMAGE_VOLATILE_METADATA resolvido via LIEF (item 1668): 16 B: +0x00 Size (u32), +0x04 MinVersion (u16), +0x06 MaxVersion (u16), +0x08 VolatileAccessTable (u32/RVA), +0x0c VolatileInfoRange (u32/RVA); seguidos da tabela de acessos (RVAs u32) e dos info ranges ({start,size} u32). mingw-w64, Wine, PE spec e LLVM COFF.h verificados e NÃO têm o struct — só o winnt.h da Microsoft (Windows SDK) o tem. Nomes dos membros a 90% (identificadores exatos do winnt.h por confirmar com uma cópia verbatim do SDK); layout a 95%. Bit 0x8000 em min/max_version continua aberto. (NÍVEL C, CONFIRMAR, 90%.)
- [ ] R58-Q4-6a — Nome do formato 30: DESCONHECIDO (itens 1453/1585): o guia NvCVImage 1.0.1 (Sep 2026) lista 12 nomes de `NvCVImage_PixelFormat` sem valores; o header `nvCVImage.h` não está nos repos públicos (MAXINE-AR-SDK 404; AR-SDK-Samples 1.613 entradas e VFX-SDK-Samples 837 entradas sem o ficheiro); o binário não tem strings de nomes de formato; o único `cmp $0x1e` num validador (fn `0x9ab0`, aceita 30 com 9/10) tem o enum por identificar (sem chamadores). O que resolveria: `nvCVImage.h` do pacote SDK (NGC) ou o switch sobre o formato em `NvCVImage_ComponentOffsets`/ctor. (NÍVEL B, DESCONHECIDO, 0% nome.)
- [ ] R58-OL-1 — O vector global `0x1802c5330` é a lista `log_sinks` do glog (`std::vector<LogSink*>*`), NÃO o gaze. Prova: nenhuma escrita em `[0x1802c5330]` em todo o `.text` do Core (12 linhas mencionam `2c533`, só leituras); busca por padrão de bytes pelo qword `0x1802c5330` na imagem do ficheiro da DLL: 0 ocorrências; os 38 exports do Core não incluem nenhum registo de log sink; o censo do `log_mutex` (`0x1802ccb60`) mostra só init (`0x1ee0`), os dois dispatchers (`0x1926e0`, `0x194aa0`) e o destructor CRT (`0x227d10`) — não existe `AddLogSink`/`RemoveLogSink`. Os dispatchers: `0x1926e0` (244 B) itera o vector para trás e chama o slot 2 (`*0x10`) = `LogSink::send` depreciado (7 args, `std::tm*`); `0x194aa0` (196 B) itera para trás e chama o slot 3 (`*0x18`) = `LogSink::WaitTillSent`. `[obj+0x7628]` = `send_method_` (ponteiro para função-membro), `[obj+0x7630]` = `sink_` (`LogSink*`); `0x1944c0` = `LogMessage::SendToSink`, `0x194540` = `SendToSinkAndLog`; `0x194110` = `LogMessage::Flush` (0 chamadores directos); `0x190b30` = helper de flush; `0x1962b0` = `GetLogger` (cria o LogFileObject por severidade, vtable `0x18024ede0` = [dtor `0x190330`, Write `0x194b70`, Flush `0x190a90`, LogSize `0x1925b0`], i.e. `base::Logger`); o array de 4 ponteiros em `0x1802c5310` guarda os LogFileObjects por severidade. A lista fica vazia/NULL durante toda a vida do processo. Referência pública: glog `logging.h` (build 2023), `https://storage.googleapis.com/oss-fuzz-coverage/glog/reports/20230907/linux/src/glog/build/glog/logging.h.html`. Confirmação 100%. Tradução CPU: o gaze vive na struct de params do efeito, não num global; logging fora do caminho quente (lista vazia custa zero por frame).
- [ ] R58-OL-2 — Os chamadores de `0x1f1de0`/`0x194aa0` NÃO levam ao setter do gaze. `0x194aa0` só é chamado por `0x190b30` (`0x190c3a`) e `0x194110` (`0x19449c`) — código de Flush do glog; o objecto é a `LogMessage` (0x7668 B) e os 'params' são severidade + campos da mensagem de log. `0x1f1de0` (1120 B) é um helper de inversão de array / inversor de scanlines, não um SetParam: buffer temporário global `[0x1802dc250]`/`[0x1802dc258]`, laço `0x1f2100–0x1f2158` de troca por 3 memcpys (elemento `i` com `n-1-i`, `r12d = r13d>>1`, tamanho = esi, contagem = r13d, base = `[r9]`), HRESULTs `E_POINTER`/`E_INVALIDARG`/`E_OUTOFMEMORY`. A chamada em `0x1f21de` é um getter com um out-param de um qword (`&[rsp+0x20]`), NÃO uma struct de params (correcção à R57 OL-2). Único chamador: `0x1f2510` (`0x1f28e4`, 1360 B, 0 chamadores directos), domínio VIDSRC (`'[VIDSRC] '`, `'Creating temp scanline buffer for inverting negative stride data with size ('`, etc.): chama `0x1f1de0` com (tamanho do elemento = `[rdi+0x60]` = stride da linha, contagem = `[rdi+0x1c]` = n.º de linhas) — flip vertical para frames de stride negativo. GUID achado no caminho VIDSRC: `7dc9d5f9-9ed9-44ec-9bbf-0600bb589fbb` (bytes em `0x180261ce0`, passado como riid ao QueryInterface em `0x1f2510`) — identificar a interface COM fica para a R59. Confirmação 100% na exclusão. Tradução CPU: stride negativo trata-se por troca de ponteiros de linha (O(1)) antes do pipeline de olhos.
- [ ] R58-OL-3 — Nomes dos floats da vinheta: `strength` (number, 0–1, default 0.6625) e `faceTracking` (boolean, 'Keep the vignette centered on your face') — nomes confirmados no esquema de params do bundle da UI (`app.asar`: params `[{'name':'strength','type':'number','min':0,'max':1,'description':'Vignette strength, 0-1.'},{'name':…,'type':'boolean','description':'Keep the vignette centered on your face.'}]`; `toInternal`: strength = 100 × externo; `fromInternal`: strength = interno/100; chave literal `'faceTracking'` no `fromInternal`; CSS `'vignette-slider'` + `'checkbox-container-vignette'`; `.node`: `'Vignette'` + `'Darkens the corners of the frame'`). Defaults atribuídos aos offsets pela factory `0x13bbc0` (ramo Vignette, `0x13c079`/`0x13c0a7`): obj+0x310 = faceTracking = FALSE (0); obj+0x314 = 0.6625f; obj+0x318 = 1.0f; obj+0x31c = 0.75f (objecto 0x358 B; o ctor `0x13bb60` não põe os defaults). Atribuição: +0x310 = faceTracking ~90% (único booleano do esquema); +0x314 = strength ~75% (primeiro float = primeiro param do esquema; default 0.6625 tem forma de força); +0x318 (1.0) e +0x31c (0.75) = DESCONHECIDO (candidatos: raio/eixos da elipse e declive do falloff, da semântica do kernel). Kernel CUDA: `simpleVignette_DarkenAlpha_OptEllParaboloidSeg_kernel(unsigned char*, int, int, int, float, int, int, int, int, int, float)` (nome mangled em `0x18024ae44`; sem referência no `.text` — lançado via fatbin). O Setup (`0x16a070`) e o slot 6 (`0x16a1f0`) não lêem estes campos. Confirmação global ~85%. Tradução CPU: LUT de alfa pré-computada por frame/redimensionamento + `strength × LUT` por frame (~1–2 ms a 1080p); com faceTracking, o centro segue a caixa da face (recomputar só quando a face se move além de um limiar).
- [ ] R58-OL-4 — Campo derivado do Blur `obj+0x130` = `blurRadius` (derivado, `strength*14+1`, 1..15) — o meio-largura do kernel gaussiano; `obj+0x134` = `strength` (cru, 0..1). Prova: setter do Blur `0x13cc50` (106 B): v = params+4; se v == -1.0f (sentinela, const `0x18023208c`) usa 0.5f (`0x18023e34c`); senão clamp a [0,1] e derivado = v*14.0f+1.0f (`0x180247af8`/`0x180232038`) → +0x130, cru v → +0x134, dirty +0x10=0. Ctor `0x1397b0`: +0x130=10.0f (valor obsoleto, como a R57 notou), +0x134=0.5f. Consumidor (slot 6 do Blur `0x15bbd0`, `0x15cbfe`): `round(raio)+0.5 → int → r12d = 2*round(raio)+1` = tamanho de kernel ímpar ∈ [3,31], depois `0x13ce60`/`0x156660` (filtro NPP); slot 5 (`0x15b450`, `0x15bc67`) alimenta `0x15b4d0` com o raio e guarda o resultado em +0x138 (buffer do kernel). O Setup `0x15b9c0` não lê +0x130. `0x15a790` é o slot 6 da vtable do **Resize** (única ref qword em `0x1802474b8`); o seu bloco +0x130 é (scaleX, offsetX, scaleY, offsetY) — o ramo de tamanhos iguais escreve (1.0, 0.0, 1.0, 0.0) — e o sub-objecto Resize dentro do Blur vive em Blur+0x2c8, logo os campos de escala do Resize ficam em Blur+0x3f8…+0x404. Correcção à R57 OL-3: o 'bloco de 6 campos' confundia dois objectos. `0x146e30` é chamado do graph-builder `0x126460` (`0x127a4b`, rdx = `&stack[0x420]`), não provado comparar um objecto Blur/Resize. Confirmação ~90%. Tradução CPU: reutilizar `radius = strength*14+1` → kernel ímpar 2n+1 ∈ [3,31]; gaussiano separável ou box-blur (3 passagens), ~2–4 ms a 1080p no Xeon, dentro dos 33 ms/frame.
- [ ] R58-OL-5 — Item 1709: nome de [mapeado+4] DESCONHECIDO (0%) — nenhuma string de nome de mapeamento SHM no Core (só `NvBroadcastClientCore`, `NvBroadcastLogsZip`, `NvBroadcastCore.pdb`, `NvBroadcastCore.dll`); as strings da família SHM (`'Output Bridge VDC Sem remove Exception'`, `'VDC App Tracker…'`, `'VDC Monitor…'`, `'Output Bridge Shared Memory 1/2 Producer…'`) só confirmam que o bloco de controlo pertence à maquinaria Output Bridge / VDC; o nome é construído em runtime e +0/+4 não têm acessos (R57). Canal do bloco de controlo: hipótese 'canal 1' a ~60%, inalterada. Só o PDB ou um trace em runtime no Windows (A16) resolve. Nível D.
- [ ] R58-OL-6 — Item 1721: sítio de chamada virtual do setter do gaze `0x13cd00` DESCONHECIDO (0%). Os dois rumos da R57 foram excluídos: o dispatcher do vector global é glog `LogSink` (R58-OL-1); a função COM `0x1f1de0` é o flip de scanlines VIDSRC (R58-OL-2). RAM 151–184 MB livres < 500 MB do Ghidra; Ghidra não tentado (java fora do PATH); nenhum censo objdump repetido. Só o dataflow do Ghidra, um trace em runtime no Windows (A16) ou o PDB resolve. Nível D.
- [ ] R58-GR-1: **Mapeamento exacto slot→nome da vtable primária de `RTXVirtualCameraStream` FECHADO a 100% — `0x8680` = `CSourceStream::FillBuffer` (item 1827).** Vtable primária VA `0x180059658` (fileoff `0x58858`), 8 slots, enquadrada pelos COLs em vtable[−1] (`0x180061290`, assinatura 1, offset 0) e vtable[8] (`0x180061948`, offset 120): slot 0 `0x22e90` = `ThreadProc` (ciclo GetRequest `0x231a0`/Reply `0x23270`, cmds 0–4, chama slots 3/4/6; enum `Command` em `source.h` L241); slot 1 `0x7bb0` = destrutor escalar de eliminação (chama o dtor real `0x6db0` + `operator delete(this, 0x1ad0)` — `sizeof = 0x1ad0` = 6864 B); slot 2 `0x8680` = `FillBuffer` (um frame/chamada, `S_OK`, amostra nula → `E_POINTER`; chamado pelo ciclo via `call *0x10`, 0x22a60); slot 3 `0xd0b0` = `OnThreadCreate` (string literal `"On Thread Create"`, RVA `0x5a5a0`, linha 1417; arranque do consumidor); slot 4 `0xd200` = `OnThreadDestroy` (string `"On Thread Destroy"`, RVA `0x5a638`, linha 1460; paragem do consumidor); slot 5 `0x9e30` = `OnThreadStartPlay` (base — stub `xor eax,eax; ret`, `source.h` L222 `{return NOERROR;}`; chamado na entrada do ciclo, 0x229ce); slot 6 `0x229c0` = `DoBufferProcessingLoop` (ciclo GetDeliveryBuffer → FillBuffer → Deliver → Release, com `CheckRequest`/`Reply`; `Sleep(1)` se `GetDeliveryBuffer` falhar); slot 7 `0x9be0` = `GetMediaType(CMediaType*)` (base — stub `mov $0x8000ffff,%eax; ret`, `source.h` L292 `{return E_UNEXPECTED;}`). Ordem confirmada pelos headers públicos: `wxutil.h` declara `ThreadProc` (L306) antes de `~CAMThread` (L313); `source.h` declara dtor (L181), `FillBuffer` (L209), `OnThreadCreate` (L218), `OnThreadDestroy` (L220), `OnThreadStartPlay` (L222), `ThreadProc` (L263), `DoBufferProcessingLoop` (L266), `GetMediaType(CMediaType*)` (L292). x86 gémeo independente com os mesmos 8 slots na mesma ordem (`0x1001ed70`/`0x10007040`/`0x100079c0`/`0x1000bb00`/`0x1000bc70`/`0x10009140`/`0x1001e970`/`0x10008ee0`; strings `"On Thread Create"`/`"On Thread Destroy"` referenciadas dos slots 3/4; stubs `S_OK`/`E_UNEXPECTED` nos slots 5/7; `sizeof` x86 `0x19e8` = 6632 B).
- [ ] R58-GR-2: **CORRECÇÃO à R57-GR-3: `0x6db0` é o destrutor real (`~RTXVirtualCameraStream`), não o ctor — o ctor é `0x6100–0x64a5`.** Provas: `call 0x180006db0` ocorre 1× em todo o `.text` (em `0x7bbf`, dentro do destrutor escalar de eliminação, slot 1 da vtable); o corpo de `0x6db0–0x7111` (769 B) destrói — `RegCloseKey` (IAT `0x180058030`) sobre `this+0x1a50`/`+0x1a60` (log de erro linhas 528/534), `operator delete` sobre `this+0x1aa8`, desalocação de vector em `+0x1ab8/+0x1ac0/+0x1ac8`, destrutores de membros em `+0x1a88`/`+0x1a68`/`+0x1a30`/`+0x1a08`, `DeleteCriticalSection` (IAT `0x1800581a0`) em `+0x188`, e `call 0x22490` (destrutor da base) no fim; o ctor real `0x6100–0x64a5` (933 B) é a única outra função que carrega a vtable primária (`lea 0x180059658`, 0x613b), guarda as mesmas 7 vtables e chama ctores de bases/membros. As escritas de vtable em `0x6db0` são a reposição do vptr do dtor MSVC, não inicialização de ctor. Dados novos: `sizeof(RTXVirtualCameraStream)` = `0x1ad0` (6864 B) x64 / `0x19e8` (6632 B) x86; 2 chaves de registo em `+0x1a50`/`+0x1a60`; `CRITICAL_SECTION` em `+0x188`.
- [ ] R58-GR-3: **`CAMThread` desta build = o público (`wxutil.h` Win7Samples), 120 B — a anomalia do mdisp 120 resolve-se.** Layout público: vptr `+0`, `m_EventSend` `+0x8`, `m_EventComplete` `+0x10`, `m_dwParam` `+0x18`, `m_dwReturnVal` `+0x1c`, `m_hThread` `+0x20`, `m_AccessLock` `+0x28` (40 B), `m_WorkerLock` `+0x50` (40 B) — `sizeof = 0x78` = 120, exactamente o mdisp do `CBaseOutputPin` (RTTI + ctor/dtor); a 32 bits dá 72, exactamente o offset do COL x86. Métodos confirmados: `0x231a0` = `GetRequest` (`WaitForSingleObject([this+8], INFINITE)`, IAT `0x180058230`; devolve `[this+0x18]`); `0x230e0` = `CheckRequest` (`WaitForSingleObject([this+8], 0)`; se assinalado, `*pParam = [this+0x18]`, devolve 1, senão 0); `0x23270` = `Reply` (`[this+0x1c] = param`; `ResetEvent([this+8])`, IAT `0x180058150`; `SetEvent([this+0x10])`, IAT `0x180058148`).
- [ ] R58-GR-4: **Nome novo do lado do consumidor: `NvMxnCltShmConsumer` — o setter `0x175a0` actualiza "num apps streaming active" (100% o nome; ~90% a semântica).** Strings de log: `"NvMxnCltShmConsumer Update num apps streaming active succeeded"` (RVA `0x5a5b8`, linhas 1444/1481) e `"NvMxnCltShmConsumer Failed to update num apps streaming active"` (RVA `0x5a5f8`, linhas 1447/1483). Chamado com o singleton do consumidor (`call 0x16160`) e `dl = 1` em `OnThreadCreate` (`0xd0b0`, 0x13f–0x142) e `dl = 0` em `OnThreadDestroy` (`0xd200`, 0x27b–0x280); o retorno decide o ramo de sucesso/erro e o byte `this+0x1a5a` do stream (1 = activo). Residual: o leitor deste contador do lado do produtor (presumivelmente o monitor `0x212270` do Core) — fora do escopo desta ronda.
- [ ] R58-GR-5: **Vtable secundária (`CBaseOutputPin`, VA `0x1800596a0`): slots 16/17 confirmados — `0x210c0` = `GetDeliveryBuffer`, `0x20e60` = `Deliver` (100% os 2 slots).** Slot 16: `mov 0xd8(%rcx),%rcx` (`m_pAllocator`); nulo → `E_NOINTERFACE 0x80004002`; senão tail-jmp `*0x38` (slot 7 = `IMemAllocator::GetBuffer`); chamado pelo ciclo como `call *0x80` (0x22a17). Slot 17: `mov 0xe0(%rcx),%rcx` (`m_pInputPin`); nulo → `VFW_E_NOT_CONNECTED 0x80040209`; senão tail-jmp `*0x30` (slot 6 = `IMemInputPin::Receive`); chamado pelo ciclo como `call *0x88` (0x22a77). Ambos são thunks-folha sem entrada `.pdata`. A vtable secundária tem 23 slots (0–22) e NÃO foi mapeada na íntegra — residual fora do escopo desta ronda.
- [ ] R58-OT-1 — O objecto de `0x1a1b40` é o singleton do carregador preguiçoso do driver CUDA da cudart estática (não é código da Broadcast/Maxine).** `0x1a1b40` = getter preguiçoso (init único por spinlock em `0x1b0d10`, estado em `0x2d9210`, objecto em `[0x2d9208]`, 0xd0 B, ctor `0x19f890`, dtor atexit `0x1ae950`); `0x19fec0` = máquina de estados em 3 passos: (1) `0x1adda0` `LoadLibraryExA("nvcuda.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32)` → obj+0x78 e `0x1a1c90` resolve `cuGetProcAddress_v2`; (2) `0x1adb60` `cuGetExportTable(&obj+0xa0, uuid 815AD842-F623-47CB-8298-F6E78A3AECDC)` + validação de tabela (vcall 0x10 ≥ 487, vcall 0x30 ≥ 14); (3) `0x1adf70` `cuGetExportTable(uuid 552008D4-E6BD-4B70-8D34-BA123C66E1F2)` + chamadas às versões 12.8.0/12.8.1/12.8.2 com `_time64`. `0x1b0960` = `cuGetExportTable` local com cache estática de 3 UUIDs (`0x2565e0`: A2C646B6-0B11-4A29-890A-2E89AD00ABD0→`0x259ef8`, A23055FF-DE83-455B-A44D-9276CAEFBBBD→`0x259ed8`, 21DECD10-AAB3-4C31-B4E3-D5B587CD3679→`0x259ee8`); falha → tail-jump ao `cuGetExportTable` real (`*0x2da608`); erro de validade → 999 (0x3e7); NULL → 1. `0x19d7e0` = wrapper `cudaGetErrorString` (ID 12, descritor 0x78 B, callback `0x1b0960`, resultado da tabela `0x19ec60`); `0x19d940` = wrapper `cudaGetLastError` (ID 10; trabalho em `0x19eca0`: TLS + limpar). Censo: 42 funções chamam `0x1a1b40`; 13 wrappers nomeados no cluster `0x19ce30–0x19e7e0` com IDs (10 `cudaGetLastError`, 11 `cudaPeekAtLastError`, 12 `cudaGetErrorString`, 17 `cudaGetDevice`, 20 `cudaMalloc`, 22 `cudaFree`, 51 `cudaMemsetAsync`, 131 `cudaStreamSynchronize`, 134 `cudaEventCreateWithFlags`, 135 `cudaEventRecord`, 136 `cudaEventDestroy`, 147 `cudaStreamWaitEvent`, 440 `cudaGetDeviceProperties_v2`). **NÍVEL A · DESCOBRIR/CONFIRMAR · 90%** (residual: nome interno exacto da classe C++ e semântica dos IDs — só PDB/fonte da cudart; sonda de nome vazio em `0x1a1c90` com semântica desconhecida). Refs: fórum NVIDIA "cudaGetExportTable a total hack"; Blender `util_cuda.h`; docs CUDA Driver API 11.7.1 `cuGetProcAddress`.
- [ ] R58-OT-2 — `BackgroundSourceSwap` NÃO é uma colisão: é o tag de log partilhado por uma família de 5 funções que implementam a troca da fonte de fundo.** Censo completo: 21 strings `'BackgroundSourceSwap | …'` em `.rdata`, cada uma referenciada exactamente uma vez por `lea`, a partir de exactamente uma função — `0x7ba20` (4444 B, 8 strings) = entrada/orquestrador da troca: procura a entrada id 2 (`CamBkgreplace`) no vector de 0x2c0 B, verifica o live background loader em this+0x228 (NULL → −7503), chama o loader por ponteiro e depois prepare/cancel via thunks; chamadores `0x79f80` e `0x7b770` (funções envolventes); `0x12b5b0` (5347 B, 6 strings) = escritor por frame, chamado 2× a partir de PushVideoFrame `0x12b070` (`0x12b233`, `0x12b406`); `0x12e750` (1273 B, 4 strings) = prepare, só via thunk `0x115500` a partir de `0x7ba20`; `0x12da10` (1032 B, 2 strings) = cancel/restore, só via thunk `0x115380` a partir de `0x7c1f1` (dentro de `0x7ba20`); `0x221cd0` (220 B, 1 string) = staging do primeiro frame, sem referência directa encontrada. Item 172 e C654 (item 1762) estão correctos em substância — C654 re-verificado ao pormenor: único `mov $0xffffe2b1` em `0x7ba20` é `0x7bbac`, alcançado também pelo caminho `0x7c70e` (loader NULL) → `0x7bb97`. As duas funções não se chamam; prólogos, tamanhos, assinaturas e chamadores diferentes. **NÍVEL B · DESCOBRIR/CONFIRMAR · 100%** (veredicto; 90% para a completude da família — alcançabilidade de `0x221cd0` em aberto, possível via vtable/ponteiro). Sem referência pública (tag interno do binário).
- [ ] R58-OT-3 — Nome de `0xffffe2b1` (item 1392, −7503): DESCONHECIDO (0%).** Verificação de rota nova nesta rodada (2026-12-08): `NVVideoEffects.dll` continua ausente em todo o `~/workspace` (0 ficheiros); `NvBroadcastCore.pdb` continua ausente (só PDBs da Unity e `vcruntime140.amd64.pdb`, do runtime C++, irrelevante); busca web por `"-7503"`/`NvCV_ERR` não traz nada de novo — o guia público de Return Codes da AR SDK lista `NVCV_ERR_*` sem valores numéricos e o VFX SDK (NGC/GitHub) não publica tabela de códigos. Prova de esgotamento (R57, re-confirmada): enum público sem números; tabela local `0x11d0b0` sem −7503; tabela CUDA `0x19ec60` (134 entradas) não cobre −7503; 18 sítios mapeados na R57 + 5 confirmados nesta rodada (`0x7bbac`; `0x12bc2d`, `0x12bc9c`, `0x12c62b`, `0x12c69f`) usam-no como erro genérico sem lhe dar nome. **NÍVEL D · CONFIRMAR · 0%**. Resolve-se com: `NvBroadcastCore.pdb` (GUID `395b81629a092543a9f2d76832bbec34`, age 1) ou `NVVideoEffects.dll` + runtime no Windows (A16).
- [ ] R58-OT-4 — `NvCV_GetErrorStringFromCode(−7503)` em runtime com `NVVideoEffects.dll` (item 1776): residual A16.** Ramo local FECHADO a 100% (R57/C696): sem a DLL, o fallback devolve `'NvCV error string unavailable'`. Ramo com a DLL: **0%** — `NVVideoEffects.dll` ausente neste ambiente (0 ficheiros em `~/workspace`, verificado 2026-12-08; não vem no instalador; só por OTA, decisão D-L2-1 pendente, A8). A string real que a DLL devolve para −7503 só se obtém num Windows com a DLL + GPU, chamando a função em runtime. **NÍVEL D · CONFIRMAR · 100% local / 0% runtime**. Não tentada execução (A16 + A7).
- [ ] R58-OT-5 — Desfecho em runtime do ramo `USE_APP_PATH` (item 1740): residual A16.** Mecanismo estático e entradas 100% (R56/R57/C697): `USE_APP_PATH` é só um valor comparado; override com 3 referências. Desfecho em runtime: **0%** — reduz-se a dois factos observáveis só na máquina-alvo: (a) existe `C:\NVVideoEffects.dll`? (b) resultado da verificação Authenticode + override (flag `0x2c3ebc`, único escritor `0x118541` a partir da cadeia de certificados). Não verificável neste servidor (sem Windows/GPU; A16). **NÍVEL D · CONFIRMAR · 100% estático / 0% runtime**. Não tentada execução (A16 + A7).
- [ ] R58-PQ-0 — Verificação dos limites das 5 funções-alvo (100%). Parser `.pdata` próprio (`r58pq_pdata.py`, 2545 entradas): `0xd1f34`→`0xd201b` (231 B); `0xd4720`→`0xd4a06` (742 B); `0xd0028`→`0xd005a` (50 B); `0xd087c`→`0xd088e` (18 B); `0xd2c14`→`0xd310f` (1275 B); worker `0xd3ad4`→`0xd3d68` (660 B). Re-extracção `objdump --start-address/--stop-address` (`r58pq_f_*.txt`) reproduz exactamente as contagens dos dumps `rodada58/node/f_*.txt` (74/200/20/12/328/182). Consequência: dumps R57 truncados (`r57pq_f_d4720.txt` 84 linhas, `r57pq_f_d2c14.txt` 83 linhas) e dump do worker a sangrar para lá de `0xd3d68` (função seguinte `0xd3d68–0xd3e42`, rótulo `0xd3de4`); `0xd3de4`/`0xd4eb4` não são inícios de função. Correcção proposta: re-ler as descrições R57-PQ-3 contra os dumps R58 (em particular "type-matching via `0xd087c`" é errado — ver R58-PQ-1d).
- [ ] R58-PQ-1a — **`0xd1f34` = `__FrameHandler4::StateFromIp` (90%, B/DESCOBRIR).** 3 args (FuncInfo, dispatch, TargetIp) → int (estado ou −1); assinatura exacta do nome decorado no PDB 14.22 (`?StateFromIp@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@_K@Z` + `?__StateFromIp@@...` em `ucrtbase.pdb`); descodificação v4 de inteiros comprimidos (tabelas `0x18010d910`/`0x18010d920`, `FH4::IPtoStateMap4`); chamado 1× pelo worker (LONGJUMP). Equivalente Wine `ip_to_state4`. Residual: nome do método FH4 não literal no PDB da DLL 14.22 (código próprio FH3; só tipos FH4) + `.node` ligado 14.29. Apoio: `0xd1ec4` = `__FrameHandler4::StateFromControlPc` (90%, thunk IP=[dispatch]=ControlPc); `0xd1ecc` = `__FrameHandler3::StateFromIp` (~85%, varredura linear v3).
- [ ] R58-PQ-1b — **`0xd4720` = `__FrameHandler4::FrameUnwindToState` (90%, B/DESCOBRIR).** 4 args (frame, dispatch, FuncInfo, last_level) → void; assinatura exacta (`?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z` + `?__FrameUnwindToState@@...`); unwind do estado actual (via StateFromControlPc) até last_level, handlers/destrutores via `0xd5250`/`0xd5300` (flag `0x103`), ScopeIndex = estado+2; chamado 2× pelo worker (LONGJUMP + CONSOLIDATE) e via `0xd0028`. Equivalente Wine `cxx_local_unwind4`. Apoio: `0xd4c18` = descodificação de entrada do mapa de unwind (tipo = 2 bits baixos; `FH4::UnwindMapEntry4`); `0xd4cd4`/`0xd4da4` = cursores; `0xd5250`/`0xd5300` = trampolins de invocação.
- [ ] R58-PQ-1c — **`0xd0028` = `__FrameHandler4::FrameUnwindToEmptyState` (85%, B/DESCOBRIR).** 50 B, 3 args (frame, dispatch, FuncInfo) → void; assinatura exacta (`?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z` + `?__FrameUnwindToEmptyState@@...`); se descr flags & 1 (IS_CATCH), frame = *(frame + descr->frame offset); chama `FrameUnwindToState(..., −1)`. Chamado 1× pelo worker (plain-unwind). Residual: ajuste IS_CATCH não confirmado como parte desta função na fonte MSVC; qualificador FH4 + 14.22/14.29.
- [ ] R58-PQ-1d — **`0xd087c` = getter TLS+0x68, nome DESCONHECIDO (0% nome / 95% comportamento, B/DESCOBRIR).** 18 B: `call 0xd1c88` (TLS, aborta se NULL); `mov 0x68(%rax),%rax; ret`. 23 chamadores. Quarteto TLS: `0xd0868` getter +0x60 (34×); `0xd08a8` setter +0x68 (2× — throw `0xd2824` e `0xd2c14` `0xd2d56`, ambos com rcx = ExceptionInformation[3]); `0xd0890` setter +0x60 (2×, dentro de `0xd4720` após invocar handler). TLS+0x68 = "objecto da excepção corrente" por thread. Nenhum nome MSVC nos PDBs 14.22 para estes acessores; `__current_exception` tem forma diferente (devolve o endereço, `lea`, não o valor). Resolução: PDB GSI do CRT 14.29 ou fonte CRT (`trnsctrl.cpp`/`ehdata.h`). Correcção proposta: R57-PQ-3 "type-matching via `0xd087c`" ERRADO — o type-match é `0xd3758`.
- [ ] R58-PQ-1e — **`0xd2c14` = `FindHandler<__FrameHandler4>` (90%, B/DESCOBRIR).** Prólogo com estrutura de bytes idêntica a `ucrtbase!FindHandler<__FrameHandler4>` (Raymond Chen, Old New Thing 2021-10-20: 8 pushes, `lea rbp,[rsp-88h]`, `sub rsp,188h`, cookie [rbp+70h]); chamado 1× pelo worker como fase de procura; corpo com validação C++ (`0xE06D7363`, magic `0x19930520–22`), iteração de tryblocks (`0xd028c`), ciclo TypeMatch (`0xd3758`), construção do objecto catch (`0xd2678`), noexcept e delegação estrangeira (`0xd3328`). Tamanho 1275 B. Caveat: prólogo sozinho não prova — força = prólogo + papel + callees + tamanho. Apoio: `0xd3758` = `__TypeMatch` (~85%); `0xd3328` = `FindHandlerForForeignException<__FrameHandler4>` (~85%); `0xd028c` ≈ `CatchTryBlock` (não fixado); `0xd2678` = família `__BuildCatchObject` (qual exactamente não fixado); `0xd3de4` = inicializador de cursor FuncInfo4/tryblock (nome não fixado).
- [ ] R58-PQ-2 — **Chaves 24/38 (item 1750) — nomes DESCONHECIDOS (0%, B/DESCOBRIR, regra de parada).** Rota/comportamento 100% re-verificados: chave 24 → caso 4 → `0x5c602` → stub `0xfec0` (`xor eax,eax; ret`, sempre 0); chave 38 → caso 12 → `0x5c612` → stub `0x31770` (`mov al,1; ret`, sempre TRUE → 0; ramo −9069 morto); dispatcher Core `0x5b170` (tabelas `0x5cef8`/`0x5ce70` lidas directamente; mapa 4..87/34 casos confirmado). Envio `.node`: chave 24 só em `0x57bff` (op 1 do dispatcher `0x57110`, valor rbx+0x1c8); chave 38 só em `0x5ba08` (tarefa `0x5b960`, valor struct 16 B, lançada do fluxo "IsUserAuthenticated" `0x67fb0` — contexto, não nome). Vizinhos todos handlers reais; 24/38 são as únicas chaves encaminhadas com stubs de 2 B — hipótese legacy/removido ~60% (nomes não inferíveis dos vizinhos, A14). Negativos: configs sem números de chave; web sem uso público da API interna; strings sem ligação nome↔chave. Resolução: PDB do Core (`NvBroadcastCore.pdb`, interno NVIDIA), enum das chaves na UI antiga (1.x/2.0/2.1/2.2) ou header `NVMXNCLT_*`.
- [ ] R58-RG-1: Nomes dos 5 órfãos continuam DESCONHECIDOS (itens 1632/1688; bits 0x80000, 0x100000, 0x200000, 0x400000, 0x1000000; índices 6, 16, 22, 23, 24), com 6 vias novas esgotadas: (a) varredura completa da árvore JS da app — decimais dos órfãos 0×, hex só falsos positivos das lanes do React (0x400000 = SyncLane etc.), strings de efeito só os nomes conhecidos, GUID 0×; (b) `effectService.js` lido por inteiro — o descritor e os grupos de incompatibilidade chegam em runtime por `applyDescriptor`/`applyIncompatibilityGroups` (renderer → main por `sendGatewayEffectDescriptor`/`sendGatewayIncompatibilityGroups` no `preload.js`), não estão em ficheiros locais; `effects.md` confirma que a lista autoritativa é a que a app a correr reporta; (c) RTTI do Core — 267 nomes `.?AV` distintos, 0 com "Effect"/"Compat"/"Matrix"; (d) hipótese relighting FECHADA — 'relighting' é um modo de `background_replace` e o nome descritivo de VKL (bit 0x20), não um órfão; (e) guia público nvidiareview (2026-12-08) cataloga só os 15 efeitos públicos; (f) bit 0x800000 morto — 0 imediatos exactos `$0x800000` no Core (135 ocorrências da substring são constantes maiores). O estreitamento ~90% da R57 (grupo 4 {16,22,24} exclui o vídeo inteiro; grupo 5 {6,23} exclui o mic inteiro) mantém-se. Só fonte/PDB ou as `instructions` do servidor ao vivo (A16) resolvem.
- [ ] R58-RG-2: GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` continua DESCONHECIDO (item 1692) — 8.ª pesquisa web (2026-12-08), 0 resultados relevantes (mesmo ruído NCBI CDD/DataONE/EGA/IOP/BU). Negativos novos: (a) NÃO é um GUID da Microsoft — `ksmedia.h` (395 025 B, SDK 10.0.26100.0, extraído do pacote NuGet oficial já descarregado na R57) tem 0 ocorrências, tal como `ks.h` e `ksproxy.h`; não é `KSPROPSETID_*`/`KSNODETYPE_*`/`KSCATEGORY_*` — é um GUID próprio da NVIDIA; (b) censo de bytes em 53 PEs da árvore extraída — exactamente 3 binários contêm o GUID, forma string 1× cada, 0× UTF-16, 0× LE binário (vcam x64, vcam x86, Core); os outros 50 PEs têm 0×. Só fonte/PDB resolve.
- [ ] R58-RG-3: Nome do valor 2 + nome exacto do método em fonte continuam DESCONHECIDOS (item 1753, residual) — mas a cadeia da matriz está mapeada de ponta a ponta em ficheiros locais (NOVO): Core `0x74030` → `0x74ce0` → `.node` (loga `"compat : "`, 2 strings) → renderer `compatibilityList`/`getCompatibilityList` (2 ocorrências no bundle; o consumidor itera a lista como array de grupos de `{effect, rótulo}`) → `preload.js` (`sendGatewayIncompatibilityGroups`, `sendGatewayEffectDescriptor`, `getEffectsGroupsData`) → gateway `effectService.js` (`applyIncompatibilityGroups`, `getCatalog`, `setEffects` com `skipped[]`/`conflictsWith`) → MCP `instructions` (`gatewayServer.js` L126–129; `effects.tools.js` L177). Negativos novos: pool de strings do Core tem 1 só string de compat da app; RTTI 0 nomes com "Compat"/"Matrix"; bundle tem 0× `"partially compatible"`/`"mutually exclusive"`/`"cannot be combined"` — a UI não tem rótulo para um terceiro estado e o contrato JS não tem lugar para o valor 2; a frase "Effect compatibility matrix" não existe em público (0 páginas). `getCompatibilityList` é um nome do lado JS, NÃO o nome do método C++ — não registar como tal. No nosso programa: a compatibilidade é uma lista de grupos incompatíveis (por id público), não um tri-estado na UI. Só PDB/fonte resolve os nomes.
- [ ] R59-KE-1 — "[ARQUITECTURA] A UI só conhece −12000 da família 0xFFFFD1xx (tabela de erros do app.asar, 30 locales): 'Application error / Unable to find {{NVIDIA}} GPU on the machine.' (100% o papel); −12001/−12002 não existem na tabela (0× em qualquer estilo de aspas) — são internos da probe e nunca chegam ao utilizador; os nomes simbólicos dos três continuam DESCONHECIDOS (0%, item 1835). Fonte: R59-KE.md KE-1."
- [ ] R59-KE-2 — "[ARQUITECTURA] Novo membro da família 0xFFFFE2xx: −7513 (0xFFFFE2A7), 5 produtores no Core (fns 0x18003e480/0x18007d180/0x18007d800/0x18012e2c0/0x18012f330) e mensagem na UI ('{{NVIDIA}} {{productName}} needs to be updated to work with your new hardware configuration.', 100%); −9114/−7600 continuam sem nome simbólico (0%) e nunca chegam à UI (0× na tabela); censo de padrões de bytes ffffe2xx no Core: 16 valores distintos. Fonte: R59-KE.md KE-2."
- [ ] R59-KE-3 — "[ARQUITECTURA] Censo CodeView completo dos 34 PEs (100%): PDB do Core NvBroadcastCore.pdb GUID canónico 62815B39-099A-4325-A9F2-D76832BBEC34 (idade 1); PDB do OTA em core\\libs\\local_processor\\ota\\installer_ota_utility; nenhum PDB distribuído no instalador; servidores públicos de símbolos da NVIDIA não distribuem PDBs (só binários) e o servidor CUDA é só Linux/libcuda/libcudart com símbolos ofuscados — a via PDB continua a exigir os PDBs não distribuídos ou o fonte mediafile_io/local_processor (repo interno maxine-thin-client, sem cópia pública). Fonte: R59-KE.md KE-3."
- [ ] R59-KE-4 — "[ARQUITECTURA] Negativos fechados a 100%: '12002'/'12001' 0× como texto nos 34 PEs ('12000' só asserções de sample-rate Opus; '9114'/'7600' só modelos de impressora); nenhum nome de enum de erro embutido em nenhum PE (só tokens genéricos _COM_ERROR/LIBRARY_ERROR/CUDA_ERROR); NVVideoEffects.dll não vem no instalador; o skill pack do instalador documenta só códigos MCP (−32602/−32603/−33102/−33103/−33201); NvCVStatus.h sem cópia pública acessível (repo GitHub documentado dá 404). Fonte: R59-KE.md KE-4."
- [ ] R59-KE-5 — "[ARQUITECTURA] Tempo real continua DESCONHECIDO (A16, item 1716): censo dinâmico — resolver delay-load 0x1801be260 (950 B) resolve 38 APIs kernel32 por GetProcAddress (incl. GetTickCount64 slot 0x1802dbf58 e GetSystemTimePreciseAsFileTime slot 0x1802dbf70); só 2 slots são consumidos fora do resolver (bf70 1× via thunk 0x1801be618 com fallback para GetSystemTimeAsFileTime, chamado de 0x1801b4f91; bfa8 3×, SleepConditionVariableSRW); GetTickCount64 resolvido e nunca consumido (morto); ZERO instrumentação de tempo na região do descodificador 0xe0000–0xe3000; só trace em runtime no Windows com GPU (ETW/Nsight Systems sobre cuvidReconfigureDecoder) mede a latência. Fonte: R59-KE.md KE-5."
- [ ] Corrigir a R58 §2: 0x57800 e 0x57b00 não são funções; são offsets +0x6f0/+0x9f0 dentro de 0x57110 (casos 7/12/13 do switch sobre obj+0x70)
- [ ] Registar 0x57110 como dispatcher de 14 casos (jump table 0x57c38) com o mapa caso→endereço acima
- [ ] Registar os 3 leitores de +0xe4 em 0x57110: caso 7 (payload SetObject 36), caso 12 (SetUint32 25 = kind do efeito), caso 13 (SetUint32 26 = int32 do JS)
- [ ] Registar que os casos 9/11 (SELECT_DEVICE mic/speaker) não leem +0xe4
- [ ] Registar 0x502e0/0x50630/0x50820/0x504c0 como wrappers NVMXNCLT_SetObject/SetUint32/GetObject/GetUint64 resolvidos por GetProcAddress a cada chamada
- [ ] Registar o gate 0x4e0b0 (-10 sem módulo, -3 não inicializado, 0 pronto) e as máscaras de códigos sempre permitidos {24,38,61} SetObject / {24,38,62} SetUint32
- [ ] Investigar na R60 a semântica dos códigos 38, 61 e 62 (sempre permitidos, sem caller conhecido em 0x57110)
- [ ] Registar o mapa completo dos casos 0-6 de 0x57110 (init / GetObject 27 / GetUint64 32 / sub-dispatch de 13 / SetObject 43 / GetObject 11 + log de câmara)
- [ ] Registar a jump table aninhada 0x57c70 do caso 4 com o mapa sub-caso→tamanho SetObject acima
- [ ] Corrigir o enquadramento da R58: o "Loading" de 0x5c3dd não é fallback após 0x55d00; é o retorno síncrono placeholder da cauda comum de 0x5bae0, com o resultado real por napi_queue_async_work (0x4bc50)
- [ ] Registar 0x5bae0(out_pair, info): sucesso devolve {env, "Loading"}; falha devolve {0, 0} após 0x4ab30/0x4b070
- [ ] Registar 0x5bae0 como dispatcher de eventos JS: lê event/type/effectData de argv[0] e despacha por memcmp com o comprimento verificado antes
- [ ] Registar os literais de evento 0x127870/0x127890/0x1278b8/0x1278e0/0x127908/0x127930/0x127960/0x127968 e os r8d de 0x55d00 por ramo (6/9/11/12)
- [ ] Registar 0x14cb00 = node.exe:napi_get_value_int32 (delay-load IAT, não IAT regular) e fechar o caso 13 da R58
- [ ] Registar a delay-load IAT do .node: 56 entradas de node.exe, IAT 0x14c9b0, INT 0x1467b0
- [ ] Registar no item 1842: nenhum escritor de +0x04==1 existe nesta build do Core; o ramo do dedup é inalcançável com +0x04 em {0,2}; origem continua DESCONHECIDA (resolver: PDB/fonte ou outra build)
- [ ] Registar a semântica fechada do teste: +0x04==1 só suprime o count++ do duplicado; a re-enumeração é saltada em ambos os casos (r9b=1)
- [ ] Registar o mapa completo da entrada da tabela de efeitos (0xe8 B) com os nomes JS: effect_category (+0x38), effect_input_type (+0x3c), effect_defaultImageOptions (+0x58/+0x98), effect_defaultInputValue (+0x9c), effect_subscribed (+0xa0), studioVoiceMicProfiles (+0xa8/+0xe0), enable_secure_avatar_loading (+0x50), effect_is_description_avail_on_hover (+0x28)
- [ ] Registar +0xa4 = 1 só nos 3 efeitos de fundo como DESCONHECIDO (resolver: leitor no JS da UI ou outro uso no .node)
- [ ] Investigar na R60 o significado UI exacto de cada effect_input_type (1,2,3,7,8,11,12,13) no JS da aplicação
- [ ] Registar +0x98 = effect_defaultImageOptions_size (count do array +0x58) e +0x9c = effect_defaultInputValue (50 vídeo / 1 áudio)
- [ ] Registar 0x1ff770 = ISampleGrabberCB::SampleCB (slot 3 da vtable externa 0x2630e8); único caller é o SampleGrabber em runtime via SetCallback em 0x203380
- [ ] Registar 0x11050 = ISampleGrabberCB::BufferCB, retorna S_FALSE (1)
- [ ] Registar o fluxo de 0x1ff770 (SampleCB): GetTime, relógio acumulado em helper+0xc0, timestamp ns em +0x88, formatos 1/3/9/14/16, RGB24→RGBA inline com flip em +0x160, callback +0xe8(buf,size,w,h)
- [ ] Ler na R60 os conversores 0x203920/0x2030d0/0x203e30 por dentro (formatos 14/16/9)
- [ ] Registar que 0x203380 monta o grafo DirectShow + SampleGrabber e delega: r9b!=0 → slot 9 (0x201030, enumerar); r9b==0 → slot 8 (0x2000c0 → 0x2001a0, aplicar)
- [ ] Registar a atribuição correcta dos logs: SetFiltergraph → 0x263500; QI ISampleGrabber → 0x263530
- [ ] Registar CameraMode (0x30 B): +0x00 width (biWidth), +0x04 height (biHeight), +0x08 fps int(1e7/AvgTimePerFrame), +0x0c=1, +0x10=0, +0x18 vector<qword> com (capsIndex<<32)|subtypeCode
- [ ] Registar a whitelist de subtipos {1,3,9,14,16} via 0x1fb300 + tabela 0x263c50 (5.º código 9 escrito como imediato)
- [ ] Registar que 0x201030 não chama SetFormat; só enumera, filtra, pontua e anexa o modo seleccionado a entry+0x50
- [ ] Registar a whitelist de 12 resoluções (0x263e10) e as bandas de fps 14-31 (alvo 30) / 49-61 (alvo 60), com fallback alto→baixo
- [ ] Verificar na síntese o gate table[0]=3840x2160 no loop de scoring de 0x201030 (índice constante 0; confirmar se é preferência 4K ou artefacto)
- [ ] Registar as vtables completas do helper (interna 0x263118: 29 slots; externa 0x2630e8: 35 slots; interna[N]=externa[N+6]) e corrigir o mapa de 12 slots da R58
- [ ] Registar slot 23 = SetRequestedMode (+0x08/+0x10/+0x14/+0x18/+0x1c), slot 12 = SetFormatConfig (formato +0xe0/callback +0xe8 externos), slot 25 = match de modo, slot 27 = stub 0xfec0, slot 28 = selector 0x205e90
- [ ] Identificar na R60 os callers do slot 22 (0x207170)
- [ ] Registar 0x2001a0 como o worker que aplica o modo: índice via slot 28, re-find do AM_MEDIA_TYPE pelo capsIndex guardado no modo, SetFormat, AddFilter, flip=1 se biCompression 0 ou 3
- [ ] Ler 0x2001a0 por inteiro na R60 para fechar o fluxo de aplicação (ordem AddFilter vs SetFormat, tratamento de erros)
- [ ] Registar o mapa de campos do helper (base interna) acima como referência para as próximas rondas
- [ ] Fechar na R60 os campos +0xcc (externo; escrito pelo slot 12), +0x7c/+0x84 (internos; 0x203be0 põe +0x7c=100) e o papel do slot 22
- [ ] R59-Q2-1 — `0x019185BE` (item 1851) continua DESCONHECIDO: wrapper `0x19a2b0` (193 B, ID 3×, 2 args, 1 call-site `0x17da9c` em fn `0x17d900`); struct versionada `0x20034` = V2, 52 B; campo +`0x24` é um enum de estado de sono da GPU provado no binário (0 → log `"GPU is in GOLD state -sleep"` e `[obj+0x210]=2`; 1 → `[obj+0x210]=1` e segue para NVML; 2 → log `"GPU is in GC6 state -deep sleep"` e `[obj+0x210]=3`; >2 → log `"GPU is in unknown state --new state defined by architecture"`); excluídas por tamanho/versão: NV_BOARD_INFO (20 B, V1), NV_GPU_INFO_V2 (80 B, `0x20050` nos dois call-sites de GetGPUInfo, layout confirmado no documento R580), NV_GPU_ARCH_INFO_V2 (16 B), NV_GPU_DYNAMIC_PSTATES_INFO_EX (72 B, V1), NV_GPU_PERF_PSTATES_INFO_V2/V2-20, THERMAL/CLOCK/COOLER/VOLTAGE (todas maiores), NV_GPU_ECC_STATUS_INFO (16 B, V1). 0 identificações na web (4 pesquisas). O que resolveria: `nvapi.h` de release mais recente com struct V2 de 52 B e enum em +0x24, ou a tabela QueryInterface da `nvapi64.dll`, ou os PDBs públicos da NVIDIA. DESCONHECIDO (identidade) / 100% (constrangimento).
- [ ] R59-Q2-2 — `0x14B83A5F` = NvAPI_GPU_GetSerialNumber sobe de ~70% para ~90% (item 1851): wrapper `0x19a950` (193 B, ID 3×, 2 args, 2 call-sites `0x2de04`/`0x2e284`); os dois chamadores copiam só os primeiros 8 bytes do buffer de saída como qword (`0x2de9d`, `0x2e306`) e não põem version dword (buffer simples, não struct versionada); prova interna nova — a string `"Failed to get serial number of gpu device index: "` (`0x18022e580`) é referenciada nos dois caminhos de falha (`0x2de4b`, `0x2e2c7`); ccminer independente confirma a assinatura `(handle, NvAPI_ShortString)` e um serial de 5 bytes binários (explica a cópia de 8 bytes); NVFC re-verificado na fonte (interface `014B83A5F`, mesma assinatura). Fonte primária NEGATIVA: 0 ocorrências de "SerialNumber" nos docs NVAPI R580 e de "GetSerialNumber" em `nvapi_interface.h` oficial — função indocumentada, 100% impossível pela via oficial. ~90%.
- [ ] R59-Q2-3 — Dtor do registo (R58-Q2-7) RESOLVIDO a 100%: o dtor registado via atexit é `0x226df0` (init `0x1250` em `0x12ef`: `lea ... # 0x180226df0` + `call 0x1b31f4` atexit) e NÃO `0x26df0` (a R58 perdeu o "2"); o dtor `0x226df0` (101 B) liberta o registo no exit (`(cap-begin) & ~0x1f` confirma entradas de 0x20 B; operator delete → IAT `0x229850` = free; zera begin/end/cap em `0x2c2d28/30/38`) — o registo NÃO é "leaked de propósito", refutando a R58-Q2-7 e a nota do item 1766; `0x26df0` é um helper STL/JSON morto (0 chamadores, endereço nunca tomado; elementos de 16 B = valores `basic_json`, string nlohmann type_error.305 em `0x180230560`). 100%.
- [ ] R59-Q2-4 — Produtor de `state_type=1` (item 1734) continua DESCONHECIDO: validade {1,2,3} no `.node` confirmada (R57); o Core só produz 2 e 3; novo — 0 ocorrências literais de `state_data`/`state_type` no JS local (main.js, preload.js, bundle do renderer, `app.asar` bruto); mas o JS do Electron está ofuscado com string-array, por isso a ausência literal não prova não-consumo — desofuscação fica para a R60; rotas de resolução mantidas: wrapper `0x3fdf0` via DLL de efeito (D-L2-1) ou runtime (A16). DESCONHECIDO.
- [ ] R59-Q2-5 — Produtores dos tipos 11/15 (item 1559) continuam DESCONHECIDOS: payloads no `.node` conhecidos (11 = type/severity/notification_message; 15 = message/message_size/status/message_type/message_duration); novo — o trio obj+`0xfbf0`/`+0xfbf8`/`+0xfc00` (endereço de `0x3d0d0`) é montado a partir de 5 funções (`0x36d50` 32 B, `0x3e180` 335 B, `0x58030` 927 B, `0x5b170` 7644 B, `0x5d000` 1111 B — esta última chama os dois setters); nenhuma função do trio é exportada (38 exports, 0 com RVA em `0x30000–0x60000`); `NVVideoEffects.dll` ausente do instalador — produtores, se existirem, vivem fora dele (OTA, D-L2-1). DESCONHECIDO.
- [ ] R59-Q2-6 — Semântica de `message_type` 1 vs 3 (item 1648) continua DESCONHECIDA (A16): mapeamento 100% (selector 1→2, 2→3, resto→1; spot-check R59 do call-site `0x176994`: `r9d=esi+1=1`, `r8d=0x2710`, logo emite 2); o Core só emite 2; novo — `message_type` tem 0 ocorrências literais no JS local (bundle, main/preload, `app.asar` bruto) e `notification_message` só 1 (string i18n, não acesso a propriedade), enquanto `event_data` aparece 7× no bundle; caveat: o JS do Electron está ofuscado (ausência literal não prova não-consumo; desofuscação = R60). O que resolveria: runtime no Windows com GPU + DLL de efeito (D-L2-1) a produzir 1 ou 3 e observação do que reage — podendo nada reagir nesta versão — ou documentação/código da NVIDIA. DESCONHECIDO.
- [ ] Item 1859 FECHADO: produtor das entradas em fila é 0x51ca0 (ctor+processador, chamado de CoreCommApi/0x5bae0), que aloca entradas de 0x48 B, preenche +0x30 com o índice do pedido JS e faz push_back via 0x6aa90 em &worker+0x1e0; +0x30=5/29 são índices de efeito (5→MicEchocan, 29→CamAutoframe)
- [ ] Worker do .node: vtable 0x12a7a8 (8 slots, slot 3 = 0x57110 dreno, slot 4 = 0x57cb0 leitor), ctors 0x51b20/0x51ca0, dtor 0x56f10, fila vector<Entry*> em +0x1e0; criadores JS InitializeMaxineThinClientCore (kind 0) e AuthenticateUser (kind 1)
- [ ] Entrada da fila (0x48 B): +0x0 kind (fonte+0x3c), +0x8 (fonte+0x0), +0x10 string (fonte+0x10), +0x30 índice (fonte+0x8), +0x38 ponteiro da struct, +0x40 resultado (−3 inicial, escrito pelo dreno)
- [ ] 0x6aa90 = std::vector<Entry*>::push_back (fast path: end vs capacity, *end = entrada, end += 8; cheio → 0x6fef0)
- [ ] 0x55d00 é irmão de 0x51ca0 (mesma assinatura), chamado de CoreCommApi (9×) e de GetGenAIImage — papel exacto por confirmar
- [ ] Item 1818 FECHADO: slot+0x8 = tag de família/domínio do efeito — 1 = áudio de microfone, 2 = áudio de speaker, 3 = vídeo/outro; escrito como imediato constante por cada handler SetObject
- [ ] Tabela de grupos do Core (RVA 0x8d004 + jump table 0x8cff4): grupo 0 (0x88d25) ids 0,1,2; grupo 1 (0x89165) ids 3,4,5,7; grupo 2 (0x89689) ids 8,9,11,12,13,14,15,17,18,20,21; grupo 3 (0x8a297) ids 6,10,16,19; dispatch em 0x88c80 é por id (+0x4), não por +0x8
- [ ] Nenhum consumidor byte-a-byte de slot+0x8 existe em NvBroadcastCore.dll — a tag é redundante (o id já determina a família); o nome simbólico continua desconhecido (precisa do PDB)
- [ ] Cadeia vizinha consumida: 0x8f150 empacota a frame struct (0x4c8 B) em 0x1c B → 0x7a7d0 → 0x114b30 (obj+0x2ac..0x2c7) → 0x10bb90, que usa "legacy_intensity_ratio" / "intensity_ratio" e o índice 0..6 de força BNR/REC (strings 0x242408/0x242428/0x242448, "mic_profile_id" 0x2424a0)
- [ ] C712 CORRIGIDA: 0x144d80 É o dispatcher de Setup por estágio — invoca Setup via vtable+0x10 (call *%r15, 6 sítios; default literal call *0x10(%rax) em 0x145372); a R58 errou por só contar chamadas literais
- [ ] 0x13cad0 devolve 1 quando as strings são IGUAIS (não é strcmp standard) — jne = match em 0x144d80
- [ ] Cadeia do runner: 0x126460 → 0x14b770 → 0x149c80 → 0x144d80 → Setup (vtable+0x10); segundo caminho 0x1453e0 → 0x144d80 → Setup; 0x144d80 tem exactamente 4 call sites (0x149c80 ×2, 0x1453e0 ×2)
- [ ] 8 nomes de estágio no dispatch de 0x144d80: NvMaxine_FACE_TRACK, FaceBoxDetection, GreenScreen, GazeRedirection, Denoising, NvMaxine_EFFECT_STUDIO_RELIGHTING, NvMaxine_EFFECT_VIGNETTE, VideoSuperRes — com a fonte de config de cada um (config+0x539 / +0x949 / +0x845 / 0x13c720)
- [ ] 0x140410 (CreateAndInitStage) e 0x141e80 (ctor do grafo) NÃO chamam Setup — só criam estágios via factory vtable+0x8
- [ ] Item 1707 FECHADO em genérico: o chamador de qualquer Setup de estágio (incl. Transfer 0x161f80) é 0x144d80, pelo caminho default (nome sem match → Setup com string vazia)
- [ ] Item 1707 ABERTO em concreto: nenhum estágio Transfer/Resize é criado ou despachado nesta DLL (nomes ausentes da cadeia de 0x144d80; 0x161f80 continua morto per C711) — a instanciação concreta só existiria noutra DLL (ex. NVVideoEffects.dll, OTA-bloqueada)
- [ ] Item 1865 AINDA DESCONHECIDO: nenhum store de vtable em +0x2c8 existe nesta DLL (só init SSO de string em 0x76929 e store de dados em 0x13b4cb); o que resolveria: PDB ou NVVideoEffects.dll (OTA-bloqueado, A8)
- [ ] Trampolim 0x11dd90 = NvVFX_CudaStreamCreate (string RVA 0x244a40, slot IAT 0x2291e8), chamado de 0x15b9c0 com rcx=&this+0x478
- [ ] T2a(a) FECHADO: 0x142050 faz gate em [8.º arg da stack +0x8] e passa r8 (CUstream) sem alteração a 0x141e80; no else devolve −1 com "Invalid output layer used for node graph allocation" / "Could not initialize CUDA stream for post-processing nod…"
- [ ] 0x140670 (único chamador de 0x142050, em 0x140f62) passa os seus próprios args sem alteração — r8 vem do seu 0x48(%rsp)
- [ ] T2a(b) AINDA DESCONHECIDO: escritor do vector#2 do grafo (+0xa8/+0xb0) — excluídos 0x141e80, 0x13ed00 e 0x1484b0 (prova negativa); leitores confirmados 0x1453e0 e 0x149c80; o que resolveria: seguir os stores directos em +0xa8 no cluster 0x2392b/0x23ffb/0x24bab, 0x1b20f, 0x217a1, ou o PDB
- [ ] Item 1720 [BLOQUEADO] mantido: nomes de classe das 5 funções de cópia (0x563c0/0x577a0/0x5d470/0x874a0/0x876c0) inalcançáveis sem o PDB NvBroadcastCore.pdb (GUID 395b81629a092543a9f2d76832bbec34, age 1, não distribuído)
- [ ] Item 1761 [BLOQUEADO] mantido: nome simbólico de −7502 (0xffffe2b2) desconhecido; o que resolveria: PDB ou NVVideoEffects.dll (ausente do payload; OTA bloqueada por A8, D-L2-1 pendente do Tonny)
- [ ] CameraMode 48 B: +0x00 width, +0x04 height, +0x08 fps numerator, +0x0c fps denominator (0→1), +0x10 type=0, +0x18 vector<uint64> com 1 elemento (R59-Q4-1, 100%)
- [ ] MF_MT_FRAME_SIZE = {1652c33d-d6b2-4012-b834-72030849a37d} e MF_MT_FRAME_RATE = {c459a2e8-3d2c-4e44-b132-fee5156c7bb0} lidos do binário (R59-Q4-1, 100%)
- [ ] Vector em modo+0x18: exactamente 1 uint64 = código de subtipo 0–55 (R59-Q4-2, 100%)
- [ ] Selector 0x201030 exige exactamente 1 elemento no vector; 4 caminhos de erro (0x50b/0x519/0x523/0x531) (R59-Q4-2, 100%)
- [ ] Classificador 0x1fb300 devolve 0–55; default 54 se GUID = HEVS, 55 caso contrário (R59-Q4-3, 100%)
- [ ] Códigos 1–6 RGB com gémeas DShow MEDIASUBTYPE_* (e436eb7a–7e, 773c9ac0) (R59-Q4-3, 100%)
- [ ] Códigos 25–53: P210/P216/P010/P016, v210/v216/v410, MP43/MP4S/M4S2/MP4V, WMV1–3, WVC1, MSS1/2, MPG1, DVSL/DVSD/DVHD/DV25/DV50/DVH1/DVC, H264, MJPG, 420O, HEVC (R59-Q4-3, 100%)
- [ ] Tabela de nomes 0x1fbc40: códigos 0–55 nomeados; default >55 = "Base" (R59-Q4-4, 100%)
- [ ] Nomes RGB/YUV confirmados por Microsoft Learn (MEDIASUBTYPE_RGB32 e436eb7e etc.) (R59-Q4-4, 100%)
- [ ] DShow aceita códigos {1 RGB32, 3 RGB24, 9 YUY2, 14 NV12, 16 I420}; resto = "Unsupported input pixel format for DSHOW device" (R59-Q4-5, 90%)
- [ ] Nenhum código do caminho DShow escreve modo+0x10; único escritor é o builder MF (0) (R59-Q4-5, 90%)
- [ ] Modo+0x0c = denominador MF_MT_FRAME_RATE; cabeça da sessão+0x0c = pixelFormat NvCVImage (30); structs diferentes, sem conflito (R59-Q4-6, 100%)
- [ ] 0x147f70 copia o denominador para o campo "format" do descritor e passa-o a NvCVImage_Alloc como pixel format (R59-Q4-6, 100%)
- [ ] Se denominador-como-formato é bug latente ou intencional: DESCONHECIDO, só teste vivo resolve (A16) (R59-Q4-6, 0%)
- [ ] Descritor de rebind 24 B: valid/size/format/type/planar/gpu_mem; "format" = denominador do modo (R59-Q4-7, 95%)
- [ ] Rótulos "new_*"/"cached_*" do log Rebound lidos do blob 0x247b80–0x247cc3 (R59-Q4-7, 100%)
- [ ] NvCVImage_Alloc/Dealloc via wrappers hand-rolled 0x11d440/0x11d6f0 + loader GetProcAddress; NVCVImage.dll fora do instalador (R59-Q4-8, 100%)
- [ ] Loader usa NV_VIDEO_EFFECTS_PATH / USE_APP_PATH, senão %ProgramFiles%\NVIDIA Corporation\NVIDIA Video Effects\NVCVImage.dll (R59-Q4-8, 100%)
- [ ] Escritor não-zero de sessão+0x0c/+0x10: DESCONHECIDO; 12 stores de 30 e o único arg r9d=30 verificados, nenhum é a sessão (R59-Q4-9, 0%)
- [ ] Formato 30: nome DESCONHECIDO; válido no validador 0x9ab0, arg3 exigido = 40, grupo {30,60,81} (R59-Q4-10, 0% nome / 100% validade)
- [ ] Conjunto aceite do validador: 37 formatos {4,5,6,7,8,9,14,24,28,30,33,34,35,36,37,38,39,40,45,47,50,51,59,60,61,64,65,66,73,74,75,77,80,81,82,86,87} (R59-Q4-10, 100%)
- [ ] npad: loads→nop depois (movzbl 91%), stores→nop antes (movb 74%); atómicos 0%; guardas de init ~0% (R59-Q4-11, 90% regra observada)
- [ ] Resíduo byte-vs-largo e selectividade por TU/flag: aberto; resolver = fonte MSVC ou compilação controlada (R59-Q4-11, 0%)
- [ ] Header de metadados voláteis tem 24 B (2 campos de tamanho em disco), versão 0x8002, localizado via LoadConfiguration.VolatileMetadataPointer (R59-Q4-12, 98%)
- [ ] Bit 0x8000 da versão: DESCONHECIDO (R59-Q4-12, 0%)
- [ ] R59-OLHOS-1: O GUID 7dc9d5f9-9ed9-44ec-9bbf-0600bb589fbb do caminho VIDSRC é o IID_IMF2DBuffer (interface COM do buffer 2-D do Media Foundation) a ~95%: bytes verificados no .rdata do Core em 0x180261ce0; passado como riid ao QueryInterface (slot 0) em 0x1f28c4 dentro de 0x1f2510; o inversor 0x1f1de0 usa-o com semântica Lock2D (scanline0 + stride com sinal, flip de stride negativo); os mesmos bytes aparecem no opencv_world4100.dll e no NVIDIA Broadcast.exe (captura MF do Chromium/OpenCV). Falta 100% por (a) nenhuma página pública encontrada imprimir o valor literal do IID e (b) o puzzle do slot 3 (o inversor chama *0x18, mas Lock2D é o slot 8 e o slot 3 é IMFMediaBuffer::Lock) — resolver por dataflow do Ghidra (RAM), trace em runtime (A16) ou PDB. No nosso programa: na ingestão de frames do Media Foundation, fazer QI para IMF2DBuffer e tratar stride negativo antes do pipeline dos olhos. Fonte: R59-OLHOS-1.
- [ ] R59-OLHOS-2: O caminho VIDSRC tem uma tabela de 10 resoluções suportadas em .rdata 0x180261c80 (pares dword largura×altura): (1920,1080), (1440,1080), (1280,960), (1280,720), (1024,768), (1024,576), (960,720), (960,540), (640,480), (640,360) — imediatamente antes do GUID_NULL (0x261cd0) e do GUID IMF2DBuffer (0x261ce0). No nosso programa: aceitar/negociar o mesmo leque de resoluções de entrada (1080p a 360p) em vez de assumir um único tamanho de frame. Fonte: R59-OLHOS-2.
- [ ] R59-OLHOS-3: O leitor VIDSRC 0x1f2510 faz seek com IMFSourceReader::SetCurrentPosition(GUID_NULL, &var) (slot 8, em 0x1f25c5) e drena com ReadSample (slot 9, stream -4, em 0x1f2645); ao fim do stream (r9d==2) regista "End of stream reached", faz "Seeking back to start point for playback" e drena uma amostra para re-sincronizar. No nosso programa: na ingestão por ficheiro, ao fim do stream fazer seek ao início + drenar uma amostra antes de retomar. Fonte: R59-OLHOS-3.
- [ ] R59-OLHOS-4: O inversor 0x1f1de0 trata stride negativo no caminho VIDSRC: obtém (scanline0, stride com sinal) por QI para IMF2DBuffer; se stride < 0, nega-o, recua o ponteiro base (count-1)x|stride| e vira as linhas in-place com 3 memcpys por par (buffer temporário de uma scanline em 0x1802dc250, realocado só quando o tamanho muda); se stride >= 0, retorna sem tocar. Fallback (sem IMF2DBuffer): Lock(&ptr, NULL, NULL) + stride por omissão do chamador, sem flip in-place. No nosso programa: na ingestão, tratar stride negativo exactamente assim ANTES do pipeline dos olhos (detecção/recorte), com buffer temporário reutilizado — nunca assumir stride positivo nem copiar o frame inteiro. Fonte: R59-OLHOS-4.
- [ ] R59-OLHOS-5: A vinheta +0x314 é a força (strength) a ~95%: o setter 0x13cd50 mapeia params+0x2c -> +0x314 (sentinela -1.0 -> default 0.6625f); o .node escreve a propriedade JS 'strength' no 1.º float do bloco de 16 B da vinheta (new(0x10) em 0x61501, store em 0x617eb), que o Core mapeia para +0x314; a UI só expõe strength (0-1) + faceTracking, com toInternal strength x100. Escala exacta no Core (0-1 vs 0-100) fica a ~70% para 0-1 (default 0.6625) — verificar se o .node divide por 100. No nosso programa: força da vinheta como float com default 0.6625 e sentinela -1.0 para "não especificado". Fonte: R59-OLHOS-5.
- [ ] R59-OLHOS-6: A vinheta +0x318 (default 1.0) é um parâmetro interno de falloff/raio do centro claro (nome candidato radius/size, ~70%): é o ÚNICO float da vinheta lido pelo caminho de computação (movss em 0x16a384, único em todo o .text) e alimenta o lançador do kernel com duas fórmulas exactas — f1 = 1.0 - 0.45*A ([rsp+0x30]) e f2 = 1.2 - 0.6*A ([rsp+0x38]), com 1.0f em [rsp+0x28]; A=1 -> f1=0.55, f2=0.6; A=0 -> f1=1.0, f2=1.2 (sem escurecimento); A=2 -> f1=0.1, f2=0.0. O .node nunca o escreve (slots +8/+0xc do bloco ficam em sentinela -1.0 -> defaults), por isso no produto é efectivamente constante 1.0; o setter não faz clamping. No nosso programa: o raio/tamanho da vinheta (default 1.0) alimenta o kernel com f1 = 1 - 0.45*A e f2 = 1.2 - 0.6*A. Fonte: R59-OLHOS-6.
- [ ] R59-OLHOS-7: A vinheta +0x31c (default 0.75) é um parâmetro vestigial/morto a ~85%: nenhum movss de leitura em todo o .text (só escritas do setter 0x13cda4 e da fábrica 0x13c0e8); as únicas leituras são o getter 0x13cac2 (cópia crua para params+0x34), um lea no loop de atributos CUDA 0x1a0bcb e a cópia em bloco 0x21474; o .node nunca o escreve (sentinela -1.0 -> default) e o struct do kernel (+0x328..+0x358) não o inclui — não chega ao kernel por nenhum caminho. No nosso programa: não criar um terceiro parâmetro de vinheta sem efeito; se for preciso compatibilidade, guardá-lo como campo morto documentado (default 0.75). Em aberto (R60): +0x314 (strength) também nunca é lido como float pelo caminho de computação — onde entra a força no kernel. Fonte: R59-OLHOS-7.
- [ ] R59-OLHOS-8: A vinheta com faceTracking centra-se no CENTRO DA FACE a ~90%: na actualização por-frame (0x16a1f0/0x16a26c/0x16a305), se +0x310 (faceTracking) != 0, o slot 6 do sub-objecto em +0x130 devolve a face box {x,y,w,h} (0x15f230) e o código calcula this+0x320 = x + w*0.5 - largura_frame/2 e this+0x324 = y + h*0.5 - altura_frame/2 (centro da face menos centro da frame), passados ao lançador do kernel. No nosso programa: o centro de qualquer efeito centrado na pessoa (vinheta, e por analogia o recorte/região dos olhos) é centro_da_face - centro_da_frame, recalculado por-frame; sem face, manter o último centro. Fonte: R59-OLHOS-8.
- [ ] R59-OLHOS-9: A vinheta +0x328..+0x34c é um bloco descritor copiado no Setup 0x16a070 (ponteiro de imagem de this+0x18 para +0x328, mais campos dword/qword de structs preenchidas por 0x19d390/0x19d4d0), não parâmetros da elipse; o slot 6 passa-o como struct ao lançador do kernel. No nosso programa: resolver o descritor de imagem uma vez no setup e passá-lo por-frame como bloco. Fonte: R59-OLHOS-9.
- [ ] R59-OLHOS-10: O bloco de controlo de 12 B pertence ao PRODUTOR 2 (canal 2) a ~85-90%: é criado no Bloco C da função 0x211200 pelo handshake 0x20d660 com tamanho r14+13 onde r14 = -1 (mov em 0x211d46; lea 0xd(%r14) em 0x211def -> 12 bytes); o descritor de 40 B ({0,0,0,0x80000000,-1}) fica em prod+0x3228 (0x211e26); o handshake reivindica [vista+0]=1 por lock cmpxchg (0x20d6d2). O nome do mapeamento é construído em runtime por 0x19cd50 a partir de uma constante binária de 23 B (0x180265fe0) + campos string do produtor (prod+8/+0x48/+0x68). O nome de [mapeado+4] continua DESCONHECIDO (0%): o dword a +4 da vista de 12 B não tem nenhum acesso no Core nem no vcam — só PDB ou trace em runtime (A16) o resolve. No nosso programa: o bloco de controlo (12 B: flag +0, reserva +4, contador +8) pertence ao mesmo produtor que o canal de dados de 6360 B. Fonte: R59-OLHOS-10.
- [ ] R59-OLHOS-11: O sítio de chamada virtual do setter 0x13cd00 (item 1721) continua DESCONHECIDO (0%): três rotas novas excluídas — (a) nenhuma das 38 funções exportadas do Core contém um call *0x18 (132 sítios reconciliados: 130 com (%rax) + 2 com (%r10)/(%rdx)); (b) 0x20e70 não é o alocador de params de 720 B, é um helper de tempo (284 B, só chamado de 0x339d7/0x33b32, aritmética de ticks de 100 ns); (c) as strings EyeSizeSensitivity / NvAR_Parameter_Config_EyeSizeSensitivity só aparecem nas funções grandes de configuração 0x1672a0 e 0x168a60, sem nenhum call *0x18 dentro. Resolver: dataflow do Ghidra (RAM), trace em runtime (A16) ou PDB. Fonte: R59-OLHOS-11.
- [ ] R59-OLHOS-12: Correcção à R58 — a função de actualização por-frame da vinheta (0x16a1f0 slot 6 + 0x16a26c + 0x16a305, uma só função lógica partida pelo pdata; 0x16a305 é alcançada por je em 0x16a2bc e volta ao epílogo partilhado em 0x16a2dc) LÊ +0x310 (faceTracking, cmpb em 0x16a284), +0x318 (movss em 0x16a384), +0x320/+0x324 e +0x328/+0x338/+0x348 (movups em 0x16a38c/0x16a397/0x16a3c3). A afirmação da R58 de que o slot 6 não lê estes campos vale só para o Setup 0x16a070 e para o prólogo do slot 6. Fonte: R59-OLHOS-12.
- [ ] R59-OLHOS-13: O lançador do kernel da vinheta 0x1725a0 não tem 74 B como diz o pdata — o código continua para além de 0x1725ea (saltos para 0x1727cd, chamadas a 0x19f460/0x19e3c0/0x172810/0x177210); lê args de stack 9 e 11 para além dos 8 que o slot 6 prepara. Os limites exactos e o mapeamento launcher->kernel (11 params do simpleVignette) ficam por fechar (R60). Fonte: R59-OLHOS-13.
- [ ] R59-OLHOS-14: O .node constrói o bloco de 16 B da vinheta com new(0x10) em 0x61501, sentinelas -1.0f em +0/+8/+0xc, 'strength' -> +0 (movss em 0x617eb) e 'faceTracking' -> byte em +4 (mov em 0x61a9e), anexado a um vector de params para o Core; o JS faz toInternal strength x100 e fromInternal /100. Confirma o circuito UI->Core da vinheta. Fonte: R59-OLHOS-14.
- [ ] R59-GRAFO-1: **Vtable secundária (`CBaseOutputPin`) FECHADA a 100% — 23/23 slots nomeados (x64 + gémeo x86 na mesma ordem).** VA `0x1800596a0` (fileoff `0x58858`+`0x48`), COL slot 23 `0x180061970` (offset 144): 0 `NonDelegatingQueryInterface` (`0x216b0`), 1 `NonDelegatingAddRef` (`0x21610`), 2 `NonDelegatingRelease` (`0x21710`), 3 destrutor escalar (`0x79d0`), 4 `GetMediaTypeVersion` (`0x210e0`), 5 `Active` (`0x22730`), 6 `Inactive` (`0x22cc0`), 7 `Run` base (`0x21f40`), 8 `CheckMediaType` (`0x7ce0`), 9 `SetMediaType` (`0xebc0`), 10 `CheckConnect` (`0x209d0`), 11 `BreakConnect` (`0x20970`), 12 `CompleteConnect` (`0x20bb0`), 13 `GetMediaType(int, CMediaType*)` (`0x9bf0`), 14 `DecideAllocator` (`0x20d40`), 15 `DecideBufferSize` (`0x8300`), 16 `GetDeliveryBuffer` (`0x210c0`, R58), 17 `Deliver` (`0x20e60`, R58), 18 `InitAllocator` (`0x211c0`), 19 `DeliverEndOfStream` (`0x20ec0`), 20 `DeliverBeginFlush` (`0x20e80`), 21 `DeliverEndFlush` (`0x20ea0`), 22 `DeliverNewSegment` (`0x20ee0`). Ordem provada pelos headers públicos (`amfilter.h`/`source.h`) + comportamento de cada função + chamadas virtuais cruzadas + gémeo x86. Residual do item 1879 fechado.
- [ ] R59-GRAFO-1b: **Teoria da ordem da vtable provada e teoria "IPin na primária" refutada.** A vtable primária do pin é `CUnknown` (0–3) + novos virtuais `CBasePin` (4–13) + novos virtuais `CBaseOutputPin` (14–22) = 23 slots; os métodos `IPin` vivem na vtable secundária em pin+0x18 e os `IQualityControl` na vtable em pin+0x20 — nenhum deles está na primária.
- [ ] R59-GRAFO-2: **pin+0xe8 / stream+0x160 = `CSourceStream::m_pFilter` (`CSource*`) — 100%.** `source.h` L187 + ctor `0x22370` (`mov %rsi,0x160(%r15)`, `rsi` = `pms`); usado pelos slots 5/6/9/13/15 para `m_State` (+0x28), `m_pLock` (+0x50) e `m_cStateLock` (+0x88) do filtro; `CSource::m_iPins` +0x78, `m_paStreams` +0x80, `m_cStateLock` +0x88 (`source.h` L130–137).
- [ ] R59-GRAFO-2b: **`CMediaType` = 0x58 B; `m_tStart` pin+0xc0, `m_tStop` +0xc8, `m_dRate` +0xd0 — 100%.** Provas: slot 15 lê `m_mt.pbFormat` em pin+0xb8 (= 0x68+0x50); `0x200e0` copia 0x58 B com `cbFormat` +0x48 / `pbFormat` +0x50; `NewSegment` escreve `m_dRate` em pin+0xd0. Corrige o layout de trabalho da R57/R58 (C-GRAFO-1).
- [ ] R59-GRAFO-2c: **Sub-vtables `IPin` (18 slots) e `IQualityControl` (5 slots) mapeadas por inteiro** — QI `0xe630` (GUIDs `IAMVideoCompression`/`IAMStreamConfig`/`IAMStreamControl` → stream+0x168/+0x170/+0x178), `Connect` `0x7e60` → `0x20bd0` (~95%), `Notify`/`QueryInternalConnections` = stub `E_NOTIMPL` (`0xd0a0`), `EndOfStream`/`BeginFlush`/`EndFlush` = stub `E_UNEXPECTED` (`0x20960`), `NewSegment` `0x21350` (regista `m_dRate` em pin+0xd0); `0x21620` = `CBaseFilter::NonDelegatingQueryInterface`, referenciado pela vtable do filtro (fileoff `0x58758`).
- [ ] R59-GRAFO-3: **`DecideAllocator` (slot 14) lido na íntegra e prova os slots 15 e 18 por índice — 100%.** `GetAllocatorRequirements` (slot 5 `IMemInputPin`) → `cbAlign==0 ? 1` → `GetAllocator` (slot 3) → `DecideBufferSize` (`call *0x78` = slot 15) → `NotifyAllocator` (slot 4); falha → `InitAllocator` (`call *0x90` = slot 18) + repetição; igual a `amfilter.cpp` L4634–4753.
- [ ] R59-GRAFO-3b: **`DecideBufferSize` (slot 15) lido na íntegra — 100%.** `cBuffers=1`, `cbBuffer=biSizeImage` (`m_mt.pbFormat+0x44`), `IMemAllocator::SetProperties` (slot 3); `actual.cbBuffer` menor → `E_FAIL 0x80004005`; args NULL → `E_POINTER 0x80004003`.
- [ ] R59-GRAFO-3c: **`CMediaType::Set` (`0x200e0`) = cópia de 0x58 B com gestão de `pbFormat` — 100%.** Usado pelos slots 8/9/13 via `0x1fd50`/`0x21f50`/`0x201c0`; `CoTaskMemFree`/`CoTaskMemAlloc`; falha → `E_OUTOFMEMORY`.
- [ ] R59-GRAFO-3d: **Tabelas de tipos (slots 8/13): vectores em stream+0x1a08 e +0x1a30, entradas de 0x58 B, flag em +0x1a28 — 95%.** Ctor põe tudo a 0; o flag é posto a 0 pelo ctor e nunca mais escrito na DLL (grep exaustivo) — o ramo `m_mt` do `GetMediaType(int, CMediaType*)` está morto nesta build.
- [ ] R59-GRAFO-4: **`CAMThread::Request` (`0x23070`) e `CAMThread::Create` (`0x23130`) identificados — 95%.** `Request`: `EnterCriticalSection(this+0x28)`, `m_dwParam=cmd`, `SetEvent(m_EventSend)`, `WaitForSingleObject(m_EventComplete, INFINITE)`, devolve `m_dwReturnVal`; `Create`: `CreateThread(NULL,0,0x231d0,this,0,&m_hThread)` se `m_hThread==0`; completam o conjunto R58 (`GetRequest 0x231a0` / `CheckRequest 0x230e0` / `Reply 0x23270`).
- [ ] R59-GRAFO-4b: **GUIDs DirectShow corrigidos pelo binário + Wine IDL** — `IID_IPin 56A86891`, `IID_IQualityControl 56A868A5`, `IID_IMediaSample 56A8689A`, `IID_IMemAllocator 56A8689C`, `IID_IMemInputPin 56A8689D`, `IID_IBaseFilter 56A86895`, `IID_IMediaFilter 56A86899`, `CLSID_MemoryAllocator 1E651CC0-B199-11D0-8212-00C04FC32C45`.
- [ ] R59-GRAFO-5: **Nomes exactos de +0x18a8/+0x18ac: DESCONHECIDOS (0%) — regra de parada.** Vias esgotadas: strings do Core (13 `timeout` / 13 `idle` / 7 `inactiv` — só AFX e vocabulário do monitor, sem nomes); RTTI do Core (267 classes; 0 com `Timeout`/`Idle`/`Activity`/`Monitor`; 6 com `Bridge`); `.node` (1 `timeout`, 0 `sink`/`bridge`/`activity`); `app.asar` ofuscado (sem chaves); 4 JSONs (0 chaves); handler `0x31780` (0 referências aos campos); varrimento total do `.text` do Core (10 refs a `+0x18a8`/`+0x18ac`, só 4 do monitor, 0 escritores no objecto do monitor; ctor `0x20f160` com 0 refs). **Só `NvBroadcastCore.pdb` (GUID `395b8162-9a09-2543-a9f2-d76832bbec34`, age 1, re-confirmado no directório de depuração) ou o fonte os resolveria.**
- [ ] R59-GRAFO-5b: **Semântica ~90% (mantida, com prova nova): +0x18a8 = timeout de inactividade curta (µs), +0x18ac = timeout de inactividade longa (µs); valores 0, nunca escritos, lidos só pelo VDC Monitor (`0x212270`: `0x21235e`/`0x2124cc` e `0x212690`/`0x212696`); fórmulas estado 3 = `now+[0x18a8]×1000 ns`, estado 2 = `now+([0x18ac]−[0x18a8])×1000 ns`; vocabulário "short inactivity" / "short/long duration" / "video data not consumed" nas strings do monitor.** Mapa envolvente: ctor Output Bridge `0x20f160`, criador do fio `0x211200` (handle em +0x3288, flag em +0x3228), wrapper `0x212190`, handler `0x31780` via thunk `0x398d0`; memória partilhada GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715`.
- [ ] R59-OTA-1 — Nome interno exacto da classe do singleton do carregador preguiçoso da cudart (item 1880): DESCONHECIDO (0%). NOVO (prova): a classe é não-polimórfica — o ctor `0x19f890` nunca escreve vptr em obj+0x00 (zera-o em `0x19f89f`), o init `0x1a08c0` também não, o dtor `0x19f9f0` não repõe vptr; logo NÃO existe RTTI dela no binário. Censo: 0 qwords no ficheiro inteiro a apontar para ctor/dtor/init/getter (`0x19f890`/`0x19f9f0`/`0x1a08c0`/`0x1a1b40`); 267 nomes `.?AV`, só 1 com cuda (`.?AVNvEncoderCuda@@`, classe Maxine); 0 caminhos de fonte cudart; 0 ocorrências de `12.8`/`cudart64`/`CUDART_VERSION`. ROTA NOVA FECHADA: servidores de símbolos da NVIDIA — Driver Symbol Server só distribui binários, sem PDBs; CUDA Toolkit Symbol Server é só Linux (`.sym` de `libcudart.so`) com nomes OFUSCADOS — nenhum dá o nome da classe no Windows. Negativo: `cuda::CudaDriver` é do Ocelot, não da cudart da NVIDIA. Resolve-se com: `cudart_static.lib` do CUDA Toolkit 12.8.x (tabela de símbolos COFF) ou fonte da cudart (proprietária). NÍVEL B · DESCOBRIR/CONFIRMAR · 0%. Identidade do objecto mantém-se a 90% (item 1880).
- [ ] R59-OTA-2 — `0x221cd0` (staging do 1.º frame) É alcançável, SÓ via EH (item 1884). Censo exaustivo do valor no ficheiro: exactamente 3 dwords — (a) VolatileAccessTable em `0x270b4c` (pos. 1596/1642; tabela de sítios voláteis, não é chamada); (b) dentro dos dados do handler `__CxxFrameHandler4` de `0x12b5b0` em `0x294f2f` (blob `0x294e84..0x294f94`); (c) a sua própria entrada `.pdata` em `0x2ec03c`. Zero qwords, zero imediatos `$0x221cd0`, 1 só linha em `core_dis.txt` (o seu rótulo); não exportada (38 exports); 0 chamadas indirectas nas 5 funções da família excepto os 7 `call *%r10` de `0x7ba20`, todos com `r10=[this+0x228]` (loader). Papel IPToState excluído (`0x221cd0` fora de `0x12b5b0..0x12ca93`); corpo corrobora: mesmo struct de estado que `0x12b5b0`, escreve −21 em `+0x2b4` (onde `0x12b5b0` escreve −7503), log `'failed to stage first image frame | generation='`, devolve 0; prólogo em forma de funclet. Handler de `0x12b5b0` é a função local `0x1b3288→0x1b322c`; handler de `0x221cd0` é o thunk `0x1df102` → `VCRUNTIME140_1.dll!__CxxFrameHandler4` (DLL usa FH4 em exclusivo: magic `0x19930520` 1× em `.text` por coincidência, `0x19930521/22` 0×). VolatileAccessTable confirmada estruturalmente (`IMAGE_VOLATILE_METADATA` em `0x26f244`, 1642 entradas, 10 intervalos a cobrir `.text`, 0 fora). NÍVEL B · DESCOBRIR/CONFIRMAR · 85% (100% a referência; o tipo exacto de funclet — catch vs. unwind — fica para a R60 com descodificação FH4 do blob).
- [ ] R59-OTA-3 — Nome de `0xffffe2b1` (item 1392, −7503): DESCONHECIDO (0%). Re-confirmação de esgotamento nesta rodada (2026-12-08): `NVVideoEffects.dll` continua ausente em todo o `~/workspace` (0 ficheiros); `NvBroadcastCore.pdb` continua ausente (só PDBs da Unity e `vcruntime140.amd64.pdb`/`ucrtbase.pdb`, do CRT); busca web por `"-7503"`/`NvCV_ERR` não traz nada de novo — os guias públicos de Return Codes (VFX 1.0.0 e AR 1.1.0) listam `NVCV_ERR_*` sem valores numéricos e o doc VFX diz que outros erros CUDA não são listados (só `NvCV_GetErrorStringFromCode()` os converte). Prova de esgotamento (R57, mantida): enum público sem números; tabela local `0x11d0b0` sem −7503; tabela CUDA `0x19ec60` (134 entradas) não cobre −7503. NÍVEL D · CONFIRMAR · 0%. Resolve-se com: `NvBroadcastCore.pdb` (GUID `395b81629a092543a9f2d76832bbec34`, age 1) ou `NVVideoEffects.dll` + runtime no Windows (A16).
- [ ] R59-OTA-4 — `NvCV_GetErrorStringFromCode(−7503)` em runtime com `NVVideoEffects.dll` (item 1776): residual A16. Ramo local FECHADO a 100% (R57/C696): sem a DLL, o fallback devolve `'NvCV error string unavailable'`. Ramo com a DLL: 0% — `NVVideoEffects.dll` ausente neste ambiente (0 ficheiros em `~/workspace`, re-verificado 2026-12-08; não vem no instalador; só por OTA, decisão D-L2-1 pendente, A8). A string real que a DLL devolve para −7503 só se obtém num Windows com a DLL + GPU, chamando a função em runtime. NÍVEL D · CONFIRMAR · 100% local / 0% runtime. Não tentada execução (A16 + A7).
- [ ] R59-OTA-5 — Desfecho em runtime do ramo `USE_APP_PATH` (item 1740): residual A16. Mecanismo estático e entradas 100% (R56/R57/C697), censo re-verificado nesta rodada: `USE_APP_PATH` UTF-16LE ×1, `NV_VIDEO_EFFECTS_PATH` UTF-16LE ×1, `NV_AR_SDK_PATH` UTF-16LE ×1, `CUDA_ENABLE_MODULE_LAZY_LOADING` ASCII ×1 (exactamente as 4 variáveis da R57); `NVVideoEffects.dll` UTF-16LE ×1. Desfecho em runtime: 0% — reduz-se a dois factos observáveis só na máquina-alvo: (a) existe `C:\NVVideoEffects.dll`? (b) resultado da verificação Authenticode + override (flag `0x2c3ebc`, único escritor `0x118541` a partir da cadeia de certificados). Não verificável neste servidor (sem Windows/GPU; A16). NÍVEL D · CONFIRMAR · 100% estático / 0% runtime. Não tentada execução (A16 + A7).
- [ ] `0xd087c` é `_GetThrowImageBase` (getter TLS+0x68, 18 B) — nome fechado, item 1888
- [ ] Quarteto TLS nomeado: `0xd0868` `_GetImageBase` (+0x60), `0xd087c` `_GetThrowImageBase` (+0x68), `0xd0890` `_SetImageBase`, `0xd08a8` `_SetThrowImageBase`
- [ ] TLS+0x68 é a throw image base (relocação dos RVAs do ThrowInfo), não o objecto de excepção corrente
- [ ] `__current_exception` é o endereço de TLS+0x20 (não `0xd087c`); `__current_exception_context` é &TLS+0x28
- [ ] `0xd2678` é `CatchIt<__FrameHandler4>` (209 B, byte-idêntico ao `CatchIt<__FrameHandler3>` do PDB 14.22)
- [ ] `0xd24e0` ≈ `BuildCatchObjectInternal` (193 B vs 194 B no PDB, chamado só quando pConv != 0)
- [ ] `0xd04f8` é `__FrameHandler3::UnwindNestedFrames` (template STATUS_LONGJUMP em RVA `0x10d930`, chama `RtlUnwindEx`)
- [ ] `0xd0128` não é `__AdjustPointer`; papel GetEstablisherFrame ~65%, nome exacto por provar
- [ ] `0xd3de4` é o leitor de tryblock do cursor FH4 (4 ints comprimidos + 1 dword → campos `+0x0/+0x18/+0x1c/+0x20/+0x24`)
- [ ] `0xd3d68` é a init do cursor FH4 (struct 0x50 B, ImageBase em `+0x40`)
- [ ] `0xd4354` é o descodificador de entrada de unwind do cursor FH4
- [ ] Nome MSVC de `0xd3de4` DESCONHECIDO — resolveria: PDB do CRT 14.29 (GSI) ou fonte do CRT
- [ ] Nomes das chaves 24/38 DESCONHECIDOS (0%) — esgotamento das vias locais confirmado nesta rodada
- [ ] Gateway MCP usa effect IDs (strings), não chaves numéricas — não nomeia 24/38
- [ ] Nenhum enum `NVMXNCLT_*` no JS tem valores 24/38 — só timeouts de notificação e tipos de execução de efeito
- [ ] Dispatcher `0x57110` é o método virtual #3 da vtable em RVA 0x12a7a8; op guardada em `+0x70` do objecto
- [ ] Resolveria: PDB interno do Core, enum da UI antiga, ou desofuscação da tabela de strings do `main.js`
- [ ] R59-RG-1: Nomes dos 5 órfãos continuam DESCONHECIDOS (0% provados; itens 1632/1688; bits 0x80000, 0x100000, 0x200000, 0x400000, 0x1000000; índices 6, 16, 22, 23, 24) — mas há 3 NOMES NOVOS de efeitos/serviços na app, candidatos por eliminação (~40% o conjunto): `livePortrait` (tabela do bundle idx 0x3a7d, 6×; `cameraEffects['livePortrait']` com `enabled`; `liveportrait_server_uri` → `liveportrait_client_config.json`; GUID de servidor `cc3c559e-e39b-46db-aaa4-b68b11b9b2be`, idx 3 do ciclo de 58 pares GUID do `.node`), `speechLivePortrait` (idx 0x4300, 5–6×; `cameraEffects['speechLivePortrait']`; GUID `25106f80-ad3c-41b8-b0cb-21f4ebf753f6`, idx 27 do ciclo) e `S2S` (idx 0x2d39, 11×; `microphoneData['S2S']['enabled']`; `MicrophoneEffects.S2S` com `inputlang`/`outputlang`/`voice` = FontVoice; GUID `0259e29d-7f1c-4fdd-b309-d7acb8e4d564`, idx 23 do ciclo) — os três ligados em bloco pelo `mai-toggle` e com tratamento especial no modal de incompatíveis (rótulo genérico, fora do descritor do Core); 0× no Core (strings/RTTI), o que é coerente com serem órfãos (o Core só conhece índices); referências públicas: NGC "Speech Live Portrait Server" (anima um retrato com áudio; micro-serviço cloud GPU) e notas CES 2023 (Live Portrait em early access). Hipótese de atribuição (~10–20% cada, NÃO prova): 6 = S2S (mic, grupo 5), 16/24 = livePortrait + 1 desconhecido (vídeo, grupo 4), 23 = speechLivePortrait (derivado: strings do 6 + parâmetros do 16/24, valida no grupo 5); 22 e o segundo de 16/24 sem candidato. Excluídos: `faceTracking` (parâmetro de `vignette`), `FontVoice` (opção de voz do S2S), `comprehensionEffects`/`maiEffects` (só tabela, sem uso), `Speaker Focus` (speaker-side; nenhum órfão é speaker-side). Se confirmados, são serviços de nuvem Maxine — fora do âmbito do nosso programa CPU. Só fonte/PDB ou as `instructions` ao vivo (A16) resolvem; rota nova por tentar: a função do `.node` que constrói os 26 blocos a partir do estado JS.
- [ ] R59-RG-2: Nome simbólico do GUID `9279cdca-3ce4-4cd3-a35a-78685ddff715` continua DESCONHECIDO (0%; item 1692) — mas o PAPEL está estabelecido a ~90–95%: é o nome (string, 36 caracteres) do objecto de memória partilhada 1 do Output Bridge (Boost.Interprocess): no Core é membro string em `obj+0x28`, atribuído no ctor `0x20f160` (`std::string::assign`, `0x20f4ae`), validado a comprimento 36 no producer Initialize `0x211200` (`cmpq $0x24,0x38(%rsi)` em `0x2112dd`, senão "Invalid Output Bridge Shared Memory Producer params 1" e −40) e passado como nome ao helper de criação da SHM (`0x20d800`, `0x211460`); no vcam x64 é o membro `+0x28` do objecto estático em `0x180075120`, inicializado por `0x16160` (10+ sítios de chamada no consumidor SHM) e rodeado por strings de consumidor SHM + `boost::interprocess_exception`; há um SEGUNDO nome de SHM, `8257aa14f57b434a6b2a98c` (24 hex, prefixo de um SHA-256 de 64 hex), usado pelo Producer 2 / Consumer 2 (Core 2×, vcam x64/x86 1× cada). Negativos novos: 10 headers do SDK oficial com 0 ocorrências (ks.h, ksproxy.h, ksmedia.h, uuids.h, ksuuids.h, mfapi.h, mfidl.h, evr.h, dshow.h, Mferror.h) — não é GUID da Microsoft nem de COM/KS; 9.ª pesquisa web, 0 resultados relevantes. Só fonte/PDB dá o nome simbólico da variável. No nosso programa: a ponte Core↔vcam usa objectos SHM com NOME (um por canal + semáforo/App Tracker), criados pelo produtor e abertos pelo consumidor pelo mesmo nome.
- [ ] R59-RG-3: Nome do valor 2 + nome exacto do método em fonte continuam DESCONHECIDOS (0%; item 1753, residual) — cadeia a 100% mantida (Core `0x74030` → `0x74ce0` → `.node` → renderer → preload → gateway → MCP `instructions`). Negativos novos: (a) o Core NÃO exporta nada de compatibilidade/validação (38 exportações: só `NVMXNCLT_*` genéricos + `NvCVImage` + `NvAFXPLUGIN_*Effect*` de endpoints; `0x74030`/`0x74ce0` internos); (b) os `__FILE__` do Core são só 4 ficheiros NVIDIA (`mediafile_io` NvDecoder/NvEncoder/NvEncoderCuda + telemetry) + gflags/glog — nenhum ficheiro da matriz; no `.node`/MCP/vcam, 0 ficheiros NVIDIA. Os nomes JS (`getCompatibilityList`, `checkEffectCompatibility`, `validatePersistedEffectCombination`, `CORE_EVENT_VALIDATE_EFFECT_COMBINATION`) não são o nome do método C++ — não registar como tal. Regra de parada para os nomes: só PDB/fonte (não está no instalador; OTA vedada por A8). No nosso programa: compatibilidade por listas de grupos incompatíveis, não por tri-estado na UI.
