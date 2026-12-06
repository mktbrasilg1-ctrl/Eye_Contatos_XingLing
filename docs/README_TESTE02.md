> **NOTA — REORGANIZAÇÃO (2026-12-05):** este documento é o registro
> histórico do trabalho feito na pasta de trabalho `teste-02`
> (2026-12-05). Os caminhos citados abaixo (`teste-02/`,
> `indicadores/`, `teste_ao_vivo/`) são os da época. Na árvore
> organizada deste repositório eles correspondem a:
> `teste-02/` → raiz do repositório; `indicadores/` → `docs/`
> (documentos) e `testes/` (relatórios e JSONs);
> `teste_ao_vivo/` → `teste-ao-vivo/`. O conteúdo NÃO foi
> reescrito — só o mapa mudou. Ver o `README.md` da raiz.
>
# Protótipo teste — teste 02 (em cima do eye contact / AICONTACT)

Novo programa a ser criado em cima da técnica do AICONTACT
(FaceStream), que está sendo melhor que o Broadcast para o nosso
caso: funciona em CPU, sem placa de vídeo, e os modelos vêm dentro
do pacote.

- `teste-01/` — base do Broadcast: o nosso v0.4 (warp ONNX +
  Geometric), já testado e melhorado. **Pausado por agora.**
- `teste-02/` — base do eye contact: novo programa em cima da
  técnica dele. **É o foco agora.** Qualquer coisa, volta depois
  no Broadcast.

## A técnica dele (Rodada A1)

Overlay AR: MediaPipe FaceDetection + FaceMesh (468 landmarks) +
IrisTracking; os olhos são desenhados em camadas (esclera, íris,
sombra, delineador, máscara, pupila, glint, lentes) alinhadas aos
landmarks da íris. Sem verificação de GPU no código — a trava RTX
é bloqueio, não necessidade técnica.

## O que tem aqui

- `programa/` — o novo programa, a ser criado pela frente de
  construção (v0.5): overlay AR como plano B, sliders de brilho
  por camada, temporização do contato.
- `indicadores/` — a inspeção A1 do AICONTACT e os indicadores
  da v0.5, à medida que forem medidos.

## Resultado (2026-12-05)

O programa v0.5 foi construído e medido nos 7 vídeos — detalhes em
`indicadores/RELATORIO_TESTE02.md` e `indicadores/resultados_teste02.json`:

- Overlay AR funciona: total 9.3–18.6 ms/quadro (meta < 33 ms).
- Sliders de brilho medidos (variante claro clareia o olho em todos
  os frontais); contato temporizado (79.6–86.6% do tempo em contato);
  plano B desenha onde o warp não aplica (v03 414x, v07 586x).
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v0.6 — os 7 itens dele (Rodada R-C2, 2026-12-05)

Detalhes em `indicadores/RELATORIO_TESTE06.md` e
`indicadores/resultados_teste06.json` (quadros em `quadros_v06/`):

- Temporização real dele: contato 5–10 s / pausa 3–5 s, aleatório
  (tempo em contato 66,6–86,3%); pupila respirando 0,55–1,2×;
  rolagem ±20° (volta ±18°) medida nos 7 vídeos; deslocamento da
  íris (ângulo × 0,25); máscara pelos 9 pontos da pálpebra;
  `brilho_auto` agora só avisa pouca luz; seleção de resolução
  Low 2 MP / Medium 3 MP / High 4 MP (`--resolucao`).
- Warp corrigindo **idêntico à v0.5 em todos os 7 vídeos**;
  todos os modos 7,3–13,6 ms/quadro (meta < 33 ms).
- Uma coisa foi testada e revertida: a trava dura de rolagem
  cortava 10,8 pontos no v04 — o dele compensa em vez de desligar.
- Custo honesto: sem o auto-ajuste de brilho, o overlay em luz
  fraca (v06) não clareia mais sozinho — o aviso dispara, os
  sliders manuais continuam funcionando.
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v0.7 — gravação + fade (Rodada R-C4, 2026-12-05)

Detalhes em `indicadores/RELATORIO_TESTE07.md` e
`indicadores/resultados_teste07.json` (quadros em `quadros_v07/`):

- Fade do overlay igual ao dele: alfa linear, passo 0,2 a cada
  0,1 s (5 passos, 0,5 s); fechar o olho some na hora, perder o
  alinhamento some devagar, voltar usa o último tipo. Entrada
  gradual medida 0,4 s (0,5 s nominal; diferença é quantização
  em quadros); no v04, 2 de 3 entradas foram imediatas após
  piscar — a máquina dele.
- Gravação da sessão: tecla R (a mesma dele; apagar calibração
  passou para X) grava a saída com o efeito — FFmpeg (H.264 CRF
  18) ou VideoWriter, pasta Vídeos, nome data-hora + 5 aleatórios,
  vídeo + áudio silencioso (a Rodada A4 provou que o dele capta
  silêncio), mux final com nome novo, intermediários apagados.
  Custo: enfileirar 0,08–0,22 ms (thread + fila, 120/120
  escritos, 0 descartes); final verificado com ffprobe.
- Nada piorou: corrigindo idêntico à v0.6 nos 7 vídeos; todos os
  modos 7,3–14,4 ms/quadro (meta < 33 ms).
- R-C3 fechada: a janela de controle custa +0,61 ms/quadro
  (fim a fim, com janela: média 13,09 ms, p90 34,36 ms — o p90
  é dominado pelos quadros de detecção, não pela janela).
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v0.8 — os 6 itens da A4 + p90 (Rodada R-C5, 2026-12-05)

Detalhes em `indicadores/RELATORIO_TESTE08.md` e
`indicadores/resultados_teste08.json` (quadros em `quadros_v08/`,
testes em `indicadores/resultados_v08_testes.json` — 33/33 passando):

- Cor da íris / lentes 1–4: real (padrão) / marrom / verde / azul /
  cinza — tecla I ou rádios na janela. O tint preserva a luminância;
  em vídeo real o efeito é sutil na média da caixa do olho, e o
  corrigindo % não muda com a lente.
- Tela dividida: prévia real | efeito (linha branca, rótulos) — tecla
  D. Só a prévia divide; a câmera virtual manda o quadro inteiro com
  efeito. Custo 1,34 ms/quadro.
- Modo arquivo de vídeo: `--video ARQUIVO` ou botão na janela — aplica
  o efeito ao vivo num vídeo pré-gravado (volta ao começo quando
  acaba); troca de fonte/câmera sem reiniciar e sem derrubar o
  programa se a nova não abrir.
- Mensagem de centro: "centralize o rosto" quando o nariz sai do
  centro (limite calibrado 60 px a 640 — o `distanceBuffer = 15`
  dele não é 15 px a 640). v06 (centrado) 0% fora; os outros 88–100%.
- Botões de câmera na janela: Câmera 0–3 + fonte atual.
- Expandir ao olhar para baixo: íris no terço de baixo + contato →
  máscara alarga 15%. Íris no terço de baixo: 0% nos 7 vídeos —
  provado por landmarks sintéticos; em uso real dispara.
- p90 fim a fim: piso do `pular` em 1; com janela 29,73–33,06 ms
  (era 34,36). Bug achado no caminho: na v0.7, `pular = 0` fazia o
  detector parar após o aquecimento e os landmarks congelavam —
  corrigido. A média subiu (12,48→18,59 ms) porque a detecção agora
  roda de verdade; o p90 fica no limite porque a detecção custa
  ~14 ms por quadro de 960×540 nesta CPU.
- Nada piorou: corrigindo idêntico à v0.7 nos 7 vídeos; todos os
  modos 7,3–13,8 ms/quadro (meta < 33 ms).
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v0.9 — os 5 itens da A5 + detecção reduzida (Rodada R-C6, 2026-12-05)

Detalhes em `indicadores/RELATORIO_TESTE09.md` e
`indicadores/resultados_teste09.json` (quadros em `quadros_v09/`,
testes em `indicadores/resultados_v09_testes.json` — 48/49 passando):

- Tela inicial / splash (2,5 s, como a dele — GO 372); contorno
  do rosto ligado por padrão (oval de 36 pontos, 0,034 ms); contagem
  regressiva 5:00 **com o corte, igual ao dele** (visor MM:SS,
  botão desabilitado durante a contagem, no zero o contato forçado
  desliga — decisão do Silvio); indicador de baixa resolução
  (liga com Low, desliga com Medium/High, some após 5 s); botão de
  estado do contato Semi/No/Full (tecla E, ciclo Semi → Full → No).
- Detecção em quadro reduzido: **tentada e não adotada** — precisão
  mantida (72,0% → 71,2%, erro 1,75 px), mas tempo só 0,89–0,91×
  (precisa < 0,8×); o resize come o ganho.
- Nada piorou: corrigindo idêntico à v0.8 nos 7 vídeos; todos os
  modos 7,3–13,4 ms/quadro. p90 fim a fim com janela 32,13–35,63 ms
  em 2 corridas (v0.8: 29,73–33,06) — no limite, varia entre
  corridas; não é regressão da v0.9.
- Paridade (A72): 26 de 33 itens — os 7 restantes são os que ficam
  fora (pagamento, login, site, debug).
- **Onde o dele ainda é melhor que o nosso** (§5 do relatório,
  adendo do Silvio): p90 no limite contra os 30 fps lisos dele;
  overlay mais sutil que o warp (v02 diff 1,50 vs 3,59); detecção
  0% em perfil (v01 0,0%, v03 37,3%, v07 65,7%, corrigindo 0% nos
  três); overlay fraco em luz fraca (v06 +1,16). Para cada ponto,
  o número dele, o nosso medido e o que falta — tudo na lista da
  v1.0 (R-C7).
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v1.0 — os 24 itens da §5 do v0.9 + auditoria (Rodada R-C7, 2026-12-05)

Detalhes em `indicadores/RELATORIO_TESTE10.md` e
`indicadores/resultados_teste10.json` (quadros em `quadros_v10/`,
experimentos em `indicadores/resultados_v10_*.json`, testes em
`indicadores/resultados_v10_testes.json` — 35/35 passando):

- **Auditoria (11 itens):** brilhos padrão 0,5/1,0/0,5 e lente
  marrom (A68); straightFace 10° (A41); delineador + sombra (A12);
  luz igual à dele (A38 — fórmula simples, 1×/s, aviso some após
  5 s); rótulo "Alta — 3,7 MP" (A46); gravação 1920×990 como opção
  (A61); atalhos X/A/S/Esc (A44/A52). Não adotados: métrica do olho
  aberto dele (E-V10-1 — diz "fechado" com o olho aberto), centragem
  em 3 (E-V10-7 — sem diferença, fica o cru do ao vivo dele),
  separar os modelos (A32 — o bundle já tem o detector dele).
- **§5 do v0.9 (13 itens):** pular=2 medido e não adotado (p90 não
  cai, custa 2,5 pp); resize barato (LINEAR 0,125 ms); íris ×0,35
  não adotado (fica o 0,25 dele); métrica de naturalidade v1
  (desloc_rel + borda, teto 0,35 confirmado); claro no máximo medido
  (sem mudança de código); detecção em dois passos não adotada;
  overlay em perfil não adotado (check visual: glint flutuando no
  olho de perfil); claro automático em luz fraca (além dele);
  720p em tempo real OK, 1080p estoura em luz fraca (v06 35,9 ms);
  câmera virtual própria pesquisada (UnityCapture, MIT — vai para
  a v1.1).
- **Nada piorou:** corrigindo idêntico à v0.9 em todos os vídeos e
  modos; overlay mais forte (diff v02 1,50→1,99; v04 1,16→2,15;
  v06 2,55→3,26); todos os modos 7,8–14,7 ms/quadro; p90 fim a fim
  com janela **30,07 ms** (sem janela 31,40 ms) — dentro da meta.
- Falta só o teste ao vivo no PC do Tony (E7, não executável aqui).

## v1.1 (R-C8, CONCLUÍDA 2026-12-05)

- **Janela única, igual à dele (adendo do Silvio):** o print mostrou
  DUAS janelas (prévia OpenCV + painel tkinter) e o dele é UMA só —
  agora é uma janela só: vídeo à esquerda, painel Settings à direita,
  na ordem dele (Fonte → Cor → Brilho → Resolução → Tela dividida →
  Contorno → Contato com a contagem 5:00 → Temporização → Calibração
  → Proteções → Câmera → Câmera virtual → Centro → Prévia → Estado).
  Print em `print_v11_unica.png`. Custo médio +0,75–1,04 ms/quadro;
  p90 fim a fim 39,97–47,93 ms nesta VM (duas janelas: 30,20 ms) —
  investigado: contenção da thread Tk + Xvfb nesta VM de 1,5 CPU; o
  E7 decide no PC do Tony. Modo antigo atrás de `--duas-janelas`.
- **Câmera virtual própria:** pacote pronto em `camera-virtual/`
  (patch CLSID+nome, build.bat, instalar/desinstalar.bat, Inno Setup,
  validar_camera.py; licença MIT). v1.1 mantém OBS + pyvirtualcam; a
  câmera própria vem depois do E7.
- **Naturalidade v2:** olhar ×1,5 adotado (teto 0,35); diff do
  overlay +3–6% (v02 2,09; v04 2,22; v06 3,43); fator 2,0 e teto
  0,50/0,70 rejeitados (olho âmbar assimétrico em close-up).
- **Detector de perfil:** investigado, nada adotado — o gargalo é o
  landmarker, não o detector; full-range bloqueado no mediapipe
  0.10.32 (v1.2+).
- **Gravação 1920:** `gravacao_1920` fica False por padrão (fim a
  fim com janela: p90 52,88 → 77,62 ms).
- **E7:** preparação pronta em `teste_ao_vivo/` (roteiro,
  medir_e7.py, rodar_e7.bat); o teste em si só o Tony executa.
- **Nada piorou:** corrigindo idêntico à v1.0 em todos os vídeos e
  modos; detecção idêntica; todos os modos 8,0–14,5 ms/quadro no
  harness; testes 35/35 (v1.0) e 33/33 (v1.1).
- Relatório: `indicadores/RELATORIO_TESTE11.md`.

## v1.2 (R-C9, CONCLUÍDA 2026-12-05)

- **Detector de perfil full-range (E-V12-1): REJEITADO** — piora no
  perfil (caixas v07 0% vs 81% do curto; landmarks no recorte v03
  8–13,5% vs 25–38,5% do curto). Os dois caminhos funcionam
  (mediapipe 1.3.0 aceita o full-range; TFLite direto via
  ai_edge_litert, IoU 0,88) — o problema é o modelo. Aceitar o
  limite, igual ao AICONTACT (trava de cabeça, plano B cobre).
  Correções metodológicas: a "detecção %" do harness é cobertura
  com reuso (taxa direta: v03 8,0%, v07 28,5%); o braço VIDEO
  subconta landmarks no recorte (o IMAGE é a medida direta).
- **p90 da janela única — contingência (E-V12-2):**
  `previa_largura` + `previa_intervalo_ms` no config e nas flags
  `--previa-largura`/`--previa-intervalo-ms`; medido (v04):
  base 640/33 p90 46,76 ms; 480/33 38,24; 640/66 39,86; 480/66
  37,57; 320/66 36,84 ms — economia de ~7–10 ms, nenhuma variante
  chega a 33 ms nesta VM; padrão continua 640/33. Se o E7
  estourar lá também: primeiro 480/66, depois 320/66 — sem voltar
  para duas janelas.
- **E7 documentado:** `teste_ao_vivo/ROTEIRO_E7.md` 47 → 173
  linhas (§2.1 gravação 1920, §3 contingência do p90, §4 câmera
  própria pós-E7). Limite: `medir_e7.py` não repassa flags de
  prévia — contingência no E7 pelo `config.json`.
- **INSTALACAO.md (adendo do Silvio):** documento completo em
  `programa/INSTALACAO.md` + cópia idêntica no repositório;
  `face_landmarker.task` byte-idêntico ao download oficial do
  Google (md5 conferido); `warp.onnx` do Icontact (MIT); modelos
  já estão no repositório desde o commit original — o upload não
  acrescenta peso nenhum; `verificar.py` resgatado e testado.
- **Nada piorou:** corrigindo idêntico à v1.1 em todos os vídeos e
  modos; detecção idêntica; todos os modos 7,8–14,0 ms/quadro no
  harness; testes 35/35 (v1.0), 33/33 (v1.1) e 26/26 (v1.2).
- Relatório: `indicadores/RELATORIO_TESTE12.md`.

## Metodologia

A mesma do Broadcast: inspecionar tudo (quais tecnologias usa,
qual caminho ele fez, o que ele fez), seguir a listagem de
prioridades, e usar os resultados dos dois para criar o nosso
melhorado. Nada copiado do modelo dele; nada de burlar licença;
nada de gasto.
