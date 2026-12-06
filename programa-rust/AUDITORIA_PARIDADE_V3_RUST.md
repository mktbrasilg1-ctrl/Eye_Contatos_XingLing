# AUDITORIA DE PARIDADE V3 — RUST × AICONTACT

**Data:** 2026-12-06. **Ordem:** Silvio, 2026-12-06 ~02:35 (verificação primeiro, documentação/organização depois).
**Correção do Silvio (~02:36):** a verificação é **NO EXECUTAR** — correr o binário e medir o comportamento real
(deteção %, correção %, ms/quadro nos 7 vídeos) contra o programa DELE; o Python v1.2 é referência
SECUNDÁRIA. O executável dele (Windows/Unity) NÃO corre neste servidor Linux — o lado dele é verificado
pelos mapas A1–A75 (75 itens, 0 desconhecidos), a inspeção completa desse executável. Não se tentou
executar o `AICONTACT.exe` aqui, nem contornar nada.

**Binário de referência:** `~/workspace/prototipo-teste/teste-03/contato-visual/target/release/contato_visual`,
36.239.008 B, md5 `a213c4e3274c8bccb0afd48dc6b19b49` (verificado no disco pelo coordenador).
**Método:** 5 frentes em paralelo (P parâmetros, A itens A1–A75, S telas+serviços, B buracos B1–B18,
D inventário), cada uma com relatório próprio em `contato-visual/PARIDADE_V3_*.md`; esta auditoria é a
síntese do coordenador, com reconciliação das divergências entre frentes. Nada foi modificado no código
nesta ronda — a verificação identifica os gaps; os fixes vêm depois, por ordem do Silvio.

**O nosso programa NÃO TEM pagamento** — sem trial, PayPal, subscrição, IAP, Termos, conta. Totalmente
gratuito, liberado. Isso é FORA por desenho, não é falta. Nada copiado dele (código/DLLs/imagens/textos/
assets — só parâmetros e comportamento, nas nossas palavras/números). Sem discussão de licenças (tema
fechado pelo Silvio ~18:19 — não reaberto aqui).

## Legenda

| Classificação | Significado |
|---|---|
| IGUAL | Mesmo valor/função que ele |
| DIFERENTE | Função existe, mas valor, comportamento, tecnologia ou embalagem diferente (motivo registado) |
| PIOR | Função existe, mas measuravelmente pior na implantação |
| FALTA | Ele tem, o nosso não tem (aplicável e devia existir) |
| N/A | Não aplicável por desenho (pagamento, conta, site, debug, inventário do pacote dele) |
| DESCONHECIDO | Não dá para confirmar com o pacote (só teste ao vivo fecha) |

| Prova | Significado |
|---|---|
| EXECUTADO | Número medido a correr o binário ou os testes (fonte citada) |
| SÓ CÓDIGO | Existe no código, sem medição de execução — não declarado como testado |
| E8 | Só fecha no PC do Tony (webcam / Windows / janela real / câmera virtual ao vivo) |

**Prova de execução usada (binário atual a213c4e3):** `RELATORIO_OVERLAY_PERFIL_V06.md` (bateria 28/28),
`RELATORIO_DETECCAO_FIX.md`, `RELATORIO_CONSOLIDACAO_FASE3.md`, `RELATORIO_BATERIA_FIX.md` (binário
anterior b9223acc — usado só como histórico/comparação, NÃO como prova do binário atual),
`cargo test --release -- --test-threads=1` → RC 0, **56 passed, 0 failed, 3 ignored**.

## §0 Resumo — o veredito em números

| Universo | IGUAL | DIFERENTE | FALTA | PIOR | N/A | DESCONHECIDO | Total |
|---|---|---|---|---|---|---|---|
| 72 parâmetros | **57** | **3** | **0** | 1 (A23, dentro do IGUAL-função) | 11 | **1** | 72 |
| 75 itens A1–A75 | **31** (4 execução + 27 só código) | **11** | **0** | 1 (A23) | 33 | 0 | 75 |
| A72 — 6 telas + 27 recursos | **25** | **0** | **0** | **1** (R16) | 7 | 0 | 33 |
| Buracos B1–B18 | **12 resolvidos** + 1 fechado por doc | — | — | — | — | — | 18 |

**Nada em falta.** Nenhum item aplicável do dele está ausente no Rust: FALTA = 0 nos três universos.
Os 11 DIFERENTE dos itens são todos documentados (embalagem, tecnologia, rótulo, pasta, chaves — §2.2).
Os 3 DIFERENTE dos parâmetros são só a embalagem dos modelos (A32 ×3).

**Números do binário atual (execução, não código):** bateria **28/28 rc=0**; deteção
**1,4 / 99,7 / 63,9 / 99,6 / 99,8 / 99,8 / 99,8%**; médias warp-puro **17,2** / warp **17,3** /
geométrico **15,3** / overlay **14,5 ms**; p90 médios 24,2 / 24,9 / 21,6 / 21,7 ms —
**0/7 acima de 33 ms no p90 em TODOS os modos**; RSS 160,1–166,0 MiB; 0 trocas automáticas para
geométrico; 0 linhas "Lento"; testes 56/56; clippy RC 0; build RC 0.

**A ressalva honesta principal:** só **4 dos 42 itens aplicáveis (9,5%)** têm prova de execução direta
no binário; **27 "IGUAL" são só código** — presença de função, não comportamento medido. Nos parâmetros,
**28 EXECUTADO diretos + 4 indiretos / 28 SÓ CÓDIGO / 11 N/A / 1 DESCONHECIDO**. O que é só código está
marcado como tal em cada frente e nesta auditoria; nada disso é declarado como testado.

## §1 Os 72 parâmetros (frente P — `PARIDADE_V3_PARAMETROS.md`)

**Contagens:** IGUAL **57** / DIFERENTE **3** / FALTA **0** / DESCONHECIDO **1** / N/A **11**.
Python v1.2 (v2): 52 / 8 / 0 / 1 / 11. **+5 IGUAL.**

**Dos 8 DIFERENTE da v2, 5 nasceram IGUAIS no Rust** (com o valor exato dele):
1. **Métrica do olho aberto (A43):** fecha > 90°, reabre < 85°, landmarks 190/133/159 — `contato.rs:243-290`.
   Medido no diagnóstico: olhos fechados v03 9,2%, v04 8,3%, v05 4,4%, resto 0,0%. Ressalva: a variante
   em uso no `Corretor` é a **2D**; a 3D existe (`abertura_olho_dele_3d`) e a Fase 3 mede as duas — o mapa
   não diz qual o `Update()` dele usa.
2. **Centragem −3 (A41):** `(xAxisOffset − 3)` / `(yAxisOffset − 3)` — `deslocamento_centrado = true`,
   `contato.rs:447-449`. Testes executados (`centragem_offset_menos_3`).
3. **RGB exatos das lentes (§5.1):** marrom #B46323, verde #B0B88F, azul #B1C2D2, cinza #9CACAF +
   mecanismo dele (cor clara POR CIMA da íris) — `overlay.rs:80-83, 663-709`. Só código (cor na tela
   nunca medida).
4. **Resoluções 2/3/4 MP (A46):** Baixa 1920×1080 (2,07 MP), Média 2048×1536 (3,15 MP),
   **Alta 2560×1600 (4,10 MP — o 4 MP dele, de verdade)** — `webcam.rs:76-87`. Só código (sem webcam
   aqui). **Ver §5.1 — o rótulo da UI diz outra coisa (gap A46).**
5. **Gravação 1920×990 @30 POR PADRÃO (A61):** `gravacao_1920 = true` — `gravacao.rs:60-63`.
   **Só código — nunca corrida no Rust (ver §5.2, a medição que falta).**
6. **expandEyes aditivo (§5.2):** esclera +0,25 em x / +0,40 em y, delineador/máscara +2,0, íris NÃO
   muda — `contato.rs:412-415`, `overlay.rs:911-923, 963-967`. (O ×1,15 do Python não existe aqui.)

**Restam DIFERENTE só os 3 da embalagem dos modelos (A32):** 3 TFLite separados dele
(`face_landmark` 1.212.479 B, `iris_landmark` 2.539.984 B, `face_detection_short_range` 222.634 B)
vs **1 bundle nosso** (`face_landmarker.task`, 3.758.596 B). Decisão documentada
(`config.rs:24-30`): o crate `mediapipe` 0.1.0 (provado na Fase 1) SÓ aceita o bundle; separar
exigiria reimplementar o grafo inteiro (rota tract, NÃO provada). A deteção com o bundle foi medida:
99,7–99,8% nos frontais, v03 63,9%, v07 99,8% — a embalagem difere, o conteúdo funciona.

**DESCONHECIDO — 1, o mesmo da v1/v2:** a escala do `distanceBuffer = 15` (centro do rosto, landmark
195 vs centro). O nosso usa **60 px a 640** (calibrado). A equivalência 15 unidades Unity ↔ px não está
no pacote — **só o E8 fecha**. O aviso em si É medido (teste b9, 56/56).

**PIOR — 1 (A23, função igual):** câmera virtual depende do OBS instalado; a própria (UnityCapture)
só pós-E7, não implementada em Rust (ver §5.3).

**Prova por parâmetro:** EXECUTADO 28 diretos + 4 indiretos / SÓ CÓDIGO 28 / N/A 11 / DESCONHECIDO 1.
Só código e a precisar de execução: gravação 1920×990, teclas reais na janela, sliders de brilho,
RGB das lentes na tela, desligar dos indicadores após 5 s, abertura de webcam a 2560×1600, câmera
virtual ao vivo, p90 com janela — tudo E8 ou janela real.

## §2 Os 75 itens A1–A75 (frente A — `PARIDADE_V3_ITENS_A1_A75.md`)

**Contagens:** IGUAL **31** (4 com execução + 27 só código) / DIFERENTE **11** / FALTA **0** /
NÃO APLICÁVEL **33**. Aplicáveis: 42.

**IGUAL com execução (4):** A10 (pipeline FaceDetection + FaceMesh 468 + IrisTracking, CPU, 1 rosto —
deteção medida nos 7 vídeos), A11 (mesma família MediaPipe, 478 pontos, diferença 0,000 px na Fase 1),
A12 (olhos desenhados em camadas na ordem dele — correção overlay medida: v03 92,8%, v07 99,6%,
v06 97,0%), A16 (zero verificação de GPU — tudo medido nesta máquina SEM GPU).

**IGUAL só código (27):** A4, A13, A14, A17, A22, A25, A31, A37, A38, A39, A40, A41, A42, A43, A45,
A47, A48, A49, A53, A56, A60, A62, A64, A72, A73, A74, A75. Função presente no código, sem medição de
execução nos relatórios citados — não é prova de comportamento.

### §2.2 Os 11 DIFERENTE (todos documentados, nenhum é falta)

| Item | Diferença | Estado / decisão |
|---|---|---|
| A9 / A32 | 3 TFLite separados dele vs 1 bundle nosso | DIFERENTE (embalagem) — decisão documentada, §1 |
| A15 | Ele: só AR overlay. Nós: warp + geométrico + overlay | DIFERENTE por desenho — superset deliberado; o warp/geométrico são técnica nossa |
| A23 / A24 | Ele: DirectShow "UnityCam". Nós: OBS; UnityCapture devolve erro (não implementado) | DIFERENTE — ver §5.3 (OBS é o backend oficial por agora; UnityCapture fica pós-E7) |
| A34 / A44 | Centro: 15 unidades Unity dele vs 60 px calibrado nosso | DIFERENTE — escala desconhecida, só E8 fecha (§1) |
| A46 | Rótulo da UI "Alta — 3,7 MP (2560x1440)" vs pedido real 2560×1600 = 4,10 MP; padrão nosso 640×480 (não o Low dele) | DIFERENTE — ver §5.1 (o rótulo está errado; o valor pedido está certo) |
| A54 | Ele: grafos CPU/GPU/OpenGLES + timeout 50.000 µs. Nós: um só grafo, só CPU | DIFERENTE por desenho (CPU-only) |
| A61 | Pasta de gravação `Vídeos/ContatoVisual/Gravacoes` vs `Videos\AICONTACT\Recordings` | DIFERENTE (cosmético — pasta nossa, programa nosso) |
| A68 | `config.json` (ficheiro, chaves nossas) vs PlayerPrefs (8 chaves, 4 de licença) | DIFERENTE (formato; as 4 de licença N/A por desenho) |

**Nota de convenção (reconciliação P × A):** a v2 contava DIFERENTE = 3 (A32, A43, A44) e tratava
embalagem/tecnologia/pasta como IGUAL-com-ressalva. A v3 marca a ressalva como DIFERENTE — por isso
o salto de 3 para 11. Os factos não mudaram; mudou a honestidade da etiqueta. A43 saiu de DIFERENTE
(métrica dele implementada) e A44 continua DIFERENTE (escala do centro).

**NÃO APLICÁVEL (33):** pagamento/trial/PayPal/IAP/Termos (A8, A18, A33, A36, A50, A51, A57, A59,
A65, A66, A69, A70), conta/servidor (A19, A52), site/debug/exemplo (A55, A58), legal/inventário
(A1–A3, A5–A7, A20, A21, A26–A30, A35, A63, A67, A71). Fora por desenho — o nosso é gratuito.

## §3 Telas + serviços — paridade A72 (frente S — `PARIDADE_V3_TELAS_SERVICOS.md`)

**Contagens (33 linhas):** IGUAL **25** / DIFERENTE **0** / PIOR **1** (R16 câmera virtual) /
FORA-N/A **7** / FALTA **0**. Vs v2 (Python): só muda R4 (lentes) DIFERENTE → IGUAL. Nada regrediu.

**Prova de execução nas 26 linhas presentes:** E-BIN **7** (modo ficheiro 28/28, contorno 0,01 ms/quadro,
trava de cabeça v03 100% / v07 97%, rosto-pequeno, deteção, correção, ms/p90/RSS), E-TESTE **5**
(ciclo Semi, contagem 5:00 com corte, temporização 5–10/3–5, fade 5 passos/0,5 s, nome de gravação),
E-PARC **7**, SÓ CÓDIGO **7+** (janela, splash, painéis, botões, atalhos, split screen, webcam,
câmeras 0–3, filtros, câmera virtual, calibração). **12 das 26 linhas têm prova direta; o resto é
parcial ou só código — quase tudo por falta de DISPLAY/webcam/Windows aqui (só E8 fecha).**

**Serviços verificados (15 grupos):** contato ao vivo (Semi/No/Full, timing, pupila, fade, ângulo,
deslocamento, máscara, olho aberto pela métrica dele, correção %, deteção %, ms/quadro, RSS) —
IGUAL; lentes/cores — IGUAL; brilho por camada — IGUAL; timing + contagem — IGUAL (E-TESTE);
gravação — IGUAL por código, **SÓ CÓDIGO a gravar de facto (0 mp4 gerados — ver §5.2)**; câmera
virtual — **PIOR** (OBS; UnityCapture não implementado; nunca executada aqui); split screen —
IGUAL, SÓ CÓDIGO; contorno — IGUAL, E-BIN (0,01 ms/quadro); baixa resolução — IGUAL, SÓ CÓDIGO;
centro — IGUAL, E-PARC (escala DESCONHECIDA); calibração — IGUAL, SÓ CÓDIGO; proteções (pouca luz,
rosto pequeno) — IGUAL (rosto pequeno E-BIN: v03 100% → 7,2%); câmaras 0–3 / resolução / modo
ficheiro — IGUAL (ficheiro E-BIN, resto SÓ CÓDIGO); atalhos (24 teclas) — IGUAL, SÓ CÓDIGO;
splash 2,5 s — IGUAL, SÓ CÓDIGO; perfis — EXTRA nosso (ele não tem); estado da janela — números
E-BIN, desenho SÓ CÓDIGO.

### §3.1 Onde o Rust é MELHOR que ele (e que o Python)

1. **Deteção nativa** — v07 26,6% → 100%, v03 8,6% → 62,1%, v05 81,8% → 100% (hipóteses timestamps
   e cadência refutadas com números).
2. **Resize separável** — 13,67 → 7,57 ms, saída byte-idêntica; v06 warp p90 35,8 → 29,8 ms.
3. **Lentes: RGB exatos + mecanismo dele** — corrige o DIFERENTE da v2.
4. **Gravação 1920×990 POR PADRÃO** — igual a ele (Python tinha-a desligada; p90 72,79 ms na v1.1).
5. **Alta 4,10 MP de verdade** (2560×1600) — o Python rotulava "3,7 MP".
6. **Centragem −3 adotada** (o Python usava o cru).
7. **Olho aberto pela métrica DELE** (90°/85°) em vez da razão do Python.
8. **Overlay de perfil ON + plano B** — overlay corrige de perfil como o warp (v03 0% → 92,8%,
   v07 2,6% → 99,6%, v06 62,8% → 97,0%); ele não tem plano B.
9. **Sem telemetria, sem conta, sem pagamento** — totalmente gratuito, liberado (por desenho).
10. **Modelos num bundle único** — mesma família, menos ficheiros.
11. **4 modos** (warp-puro / warp / geométrico / overlay) — ele só tem o AR overlay.

### §3.2 Onde o Rust é PIOR (ou está em dívida)

1. **Câmara virtual depende do OBS** (R16, PIOR) — a dele é embutida; a nossa própria não está
   implementada em Rust.
2. **Gravação nunca executada** — função completa, 0 mp4 gerados, 0 mux medidos.
3. **Janela nunca aberta** — splash, painéis, botões, atalhos, split screen: tudo SÓ CÓDIGO;
   p90 COM janela não medido (B4).
4. **Webcam ao vivo nunca executada** — fonte, câmaras 0–3, filtros: SÓ CÓDIGO.
5. **Contagem 5:00 / ciclo Semi nunca medidos no binário** — só E-TESTE com valores acelerados.
6. **Plano B em perfil** desenha olho a olhar para a câmara numa cabeça de lado (v03 92,8%, v07
   100% via plano B) — **DECIDIDO pelo Silvio ~23:31: fica como está, nada se retira** (as frentes
   S e A marcaram-no "em aberto" por não terem a decisão no briefing — corrigido aqui).
7. **v01 deteção 1,4%** — vídeo sem rosto frontal; correção não medível (limite do vídeo).
8. **Centro do rosto: escala Unity→px DESCONHECIDA** (60 px vs 15 dele) — só E8 fecha.

## §4 Buracos B1–B18 (frente B — `PARIDADE_V3_BURACOS_B1_B18.md`)

**Contagens (18):** RESOLVIDO com execução comportamental **6** (B1, B3, B8, B9, B10, B13);
RESOLVIDO com execução mista **4** (B2, B5, B12, B18); RESOLVIDO com prova só estrutural **2**
(B6, B7); FECHADO POR DOCUMENTAÇÃO **1** (B11); PARCIAL **1** (B4); SÓ E8 **4** (B14–B17).
**Aberto sem nada: 0.**

| Buraco | Estado | Prova | Evidência |
|---|---|---|---|
| B1 duas-janelas trava | RESOLVIDO | E1 | `--duas-janelas` sai código 2; v04 60 quadros sai código 0 |
| B2 teclas revertidas | RESOLVIDO | E1+E2 | fusão `DesejoUi` executada; tecla ao vivo só E8 |
| B3 contagem salta segundos | RESOLVIDO | E1 | `dt` teto 0,1 s; off → 0,00 s em 5 s de parede (era 5,00 s) |
| B4 p90 acima de 33 ms | PARCIAL | E1 (sem janela) | 656,7 aloc/quadro, 1.224.394 B/quadro, líquido 0 B; bateria 0/7 > 33 ms no p90; **p90 COM janela só E8** |
| B5 troca de fonte falha/mente | RESOLVIDO | E1+E2 | vídeo inválido: sai rápido, código 1, 0 retentativas; rótulo = fonte real |
| B6 botão Câmera em modo arquivo | RESOLVIDO | E2 (só código) | `add_enabled(!em_arquivo)`; clique real só E8 |
| B7 rótulos cobertos | RESOLVIDO | E2 (só código) | rótulos nos cantos com fundo escuro; confirmação visual só E8 |
| B8 perfil em branco | RESOLVIDO | E1 | `perfil_de_config` executado nos 4 perfis, nunca vazio |
| B9 "centralize o rosto" ~100% | RESOLVIDO (histerese) | E1 | entra > 60 px, sai < 48 px; v06 0/495 (0%); **limiar 60 vs 15 = E8** |
| B10 "rosto pequeno" no v05 | RESOLVIDO | E1 | warp v05 aviso 24/500 (4,8%, era 100%); overlay v03 100% → 7,2% |
| B11 pouca luz em vídeo normal | FECHADO POR DOC | E1 | regra idêntica à dele (A38); 6/7 vídeos < 0,5 — não é buraco |
| B12 E/G na contagem | RESOLVIDO | E1+E2 | teste `b12_e_botao_e_g_bloqueados_na_contagem` (56/56); **clique real só E8** |
| B13 mensagem câmera virtual | RESOLVIDO | E1 | `CameraVirtual::abrir` falha de verdade com `modprobe v4l2loopback` |
| B14 troca de câmera 0–3 | SÓ E8 | E8 | sem `/dev/video*` (verificado) |
| B15 câmera virtual ao vivo | SÓ E8 | E8 | sem `/dev/video0` |
| B16 fechar pelo X / diálogo | SÓ E8 | E8 | sem DISPLAY/janela aqui |
| B17 webcam/Windows/GPU | SÓ E8 | E8 | Linux, sem webcam/GPU/Windows |
| B18 tecla M sem modelo | RESOLVIDO | E1+E2 | aviso "Meu modelo não encontrado…"; correção aplica sem o modelo (30 quadros v02) |

**Achados pós-Fase 3 já resolvidos e medidos:** queda de deteção (resolução nativa — v07 27,6% →
99,8%, v03 9,0% → 63,9%, v05 81,2% → 99,8%); p90 do v06 (resize separável — warp 23,9/35,8 →
19,3/29,8 ms); `overlay_perfil` ON (v03 0,0% → 92,8%, v06 62,8% → 97,0%, v07 2,6% → 99,6%).

**B12 confirmado:** botão (`ui.rs:987`), checkbox G (`ui.rs:971`, `add_enabled(!contando, ...)`),
tecla G (`ui.rs:635`) e tecla E (`ui.rs:707`) bloqueados na contagem — decisão do Silvio ~21:05
("Se não é importante isso aí, retira"). O nosso é mais estrito que o dele (ele esconde o botão).

## §5 Gaps — o que falta (lista priorizada, com decisão do coordenador)

### §5.1 A46 — rótulo da UI vs resolução pedida [GAP DE CÓDIGO, fix numa ronda depois]

Verificado no disco pelo coordenador: `ui.rs:907` e `ui.rs:928` dizem
"Alta — 3,7 MP (2560x1440)" (o rótulo herdado do Python, quando a Alta era 2560×1440 = 3,69 MP),
mas `webcam.rs:85-87` pede **2560×1600 = 4,10 MP** (o 4 MP dele, de verdade). **O valor pedido está
certo; o rótulo está errado** (em dois sítios). Decisão: corrigir o rótulo para "Alta — 4,1 MP
(2560x1600)" numa ronda de fixes — **não nesta ronda** (a verificação identifica os gaps; os fixes
vêm depois, por ordem do Silvio). O padrão 640×480 (em vez do Low dele) mantém-se por desenho
(escolha nossa para o Xeon; 1080p já passa de 33 ms em luz fraca, E-V10-4).

### §5.2 Gravação 1920×990 por padrão — NUNCA EXECUTADA [A MEDIÇÃO QUE FALTA]

A função está completa em código (FFmpeg CRF 18, 1920×990 @30, áudio silencioso, mux + apagar
intermédios) e o parâmetro nasceu IGUAL, mas **0 mp4 gerados, 0 mux medidos, 0 números de p90 com
a gravação ligada**. No Python a gravação 1920 estourou o p90 (37,14 → 72,79 ms na v1.1). É o maior
buraco de prova desta auditoria (frentes P e S). Decisão: medir aqui — correr o binário com a
gravação ligada (v06 + v02, modo ficheiro) e registar p90/média/descartes + mp4 gerado — antes de
declarar o parâmetro fechado. **Verificado pelo coordenador: NÃO existe forma de ligar a gravação
sem janela** — não há flag de CLI (`cli.rs` não tem `--gravar`; só `--video`); a gravação só
arranca pela tecla R (`ui.rs:648`) ou pelo botão (`ui.rs:1170`). Por isso a medição precisa de uma
ronda de fixes (uma flag `--gravar`, por exemplo) ou de uma corrida sob Xvfb com injeção de tecla,
com a máquina quieta. **Pendente por isso** — se estourar o p90, o padrão volta a ser decisão do
Silvio com número na mão.

### §5.3 A23/A24 — câmera virtual: OBS oficial por agora, UnityCapture pós-E7 [DECIDIDO]

Verificado no disco: `camera_virtual.rs:143-155` — pedir `unitycapture` devolve erro direto (o crate
`virtualcam` 1.0.0 não tem esse backend; o caminho é FFI para a DLL do pacote
`teste-02/camera-virtual/` e não está implementado). Decisão do coordenador (técnica, não de
licença — o tema licenças está fechado e não se reabre): **o OBS é o backend oficial por agora**
(é o que funciona, mesmo mecanismo do Python); a nossa própria (UnityCapture) fica pós-E7, como
planeado desde a v1.1 (compilar/validar no Windows do Tony). Nota: a mensagem de erro em
`camera_virtual.rs` invoca uma "decisão de licença pendente do Silvio" — texto desatualizado (a
decisão está FECHADA desde ~18:19); a corrigir junto com o §5.1, sem reabrir o tema.

### §5.4 Cobertura de execução — 27 "IGUAL só código" [HONESTO, PARTE E8]

Os comportamentos de tempo (timing 5–10/3–5 s, respiração da pupila, fade 0,5 s, contagem 5:00 ao
vivo, sliders, splash, tela dividida, contorno em uso real) nunca foram medidos a correr no binário.
Os testes de unidade (56/56) provam a lógica; a bateria (28/28) prova o loop headless. O resto só
fecha com janela/webcam/Windows ao vivo (E8) ou com corridas longas dedicadas. Decisão: segue-se
com prova de código + testes + spot-check do coordenador para o que é mensurável aqui (§5.2); o
resto é E8 — não se finge teste.

### §5.5 O resto dos gaps (só E8 fecha)

| Gap | Estado |
|---|---|
| Escala do `distanceBuffer` (15 vs 60 px) — único DESCONHECIDO | Só E8 (teste ao vivo) |
| B4 — eliminações de alocações (656,7/quadro, líquido 0) | Esperar pelo p90 COM janela (E8); sem janela 0/7 > 33 ms |
| B6/B7 — prova só estrutural (clique/rótulos nunca vistos) | Confirmação visual só E8 |
| B14–B17 — webcam, câmera virtual ao vivo, fechar pelo X, Windows | Só E8 |
| p90 COM janela (janela única no Xeon) | Só E8 |
| Métrica do olho aberto 2D vs 3D (o mapa não diz qual o `Update()` dele usa) | Fase 3 mede as duas; 2D em uso |
| Nome de arquivo da gravação usa UTC (Python usava hora local) | Detalhe registado, não é DIFERENTE |
| v01 deteção 1,4% (vídeo sem rosto frontal) | Limite do vídeo, não do programa |

## §6 Decidido e fechado — não reabrir sem número novo

- **Plano B em perfil MANTIDO** (decisão do Silvio ~23:31 — "nada se retira"): warp/geométrico
  corrigem em perfil via plano B (v03 92,8%, v07 100%). As frentes S e A marcaram-no "em aberto"
  por não terem a decisão no briefing — **está decidido, fica como está**.
- **`overlay_perfil` ON por defeito** (decisão do Silvio ~23:31): v03 0,0% → 92,8%, v07 2,6% →
  99,6%, v06 62,8% → 97,0%.
- **B12 bloqueado** (decisão do Silvio ~21:05): botão + checkbox G + teclas E/G bloqueados na
  contagem 5:00.
- **Embalagem única `face_landmarker.task`** (decisão documentada — o crate só aceita o bundle).
- **Centragem −3, métrica do olho aberto dele (2D), expandEyes aditivo, brilho_auto só aviso.**
- **Pagamento (trial/PayPal/IAP/Termos/conta), debug `ModalButton` e botão do site: FORA para
  sempre**, por decisão do Silvio. O nosso é totalmente gratuito, liberado.
- **Broadcast: 8 desconhecidos INALTERADOS** (3 resolvidos, 5 parciais, 0 desconhecidos) — fora do
  âmbito desta ronda (inspeção pausada desde ~03:00 de 2026-12-05).

## §7 Método, limites e o que NÃO foi feito

- **Lido de verdade:** `src/*.rs` (13 ficheiros, 9.999+ linhas) + `config.json` + testes, pelas 5
  frentes; relatórios A1–A5, `PARAMETROS_VERIFICADOS.md`, `AUDITORIA_PARIDADE_V2.md`,
  `LAYOUT_AICONTACT.md`, `BURACOS_V12.md`, `RELATORIO_TESTE12.md`, `RELATORIO_TESTE13.md`.
- **Executado (prova):** baterias 28/28 no binário atual (OVL-V06) e anterior (BAT-FIX),
  experimento de deteção (DET-FIX), testes 56/56, clippy RC 0, build RC 0 — tudo sobre o binário
  md5 `a213c4e3274c8bccb0afd48dc6b19b49`, verificado no disco por 3 frentes e pelo coordenador.
- **Não executado:** o `AICONTACT.exe` (Windows/Unity + PayPal — impossível aqui); a janela
  (sem DISPLAY); a webcam (sem `/dev/video*`); a câmera virtual ao vivo (sem Windows/OBS);
  a gravação real (§5.2, pendente); o p90 com janela (E8).
- **§7.1 Spot-check do coordenador — EXECUTADO (deteção confirmada; p90 contaminado):** primeiro o
  binário nem arrancou o detector — `libGLESv2.so.2`/`libEGL.so.1` ausentes após um reset do
  rootfs (o mesmo que já tinha levado o `java`/`7z` e o `libEGL.so.1` na v0.8); o replay de apt
  do próprio sistema restaurou as libs sozinho (estão em `/lib/x86_64-linux-gnu/` desde ~02:44).
  Spot-check no binário md5 `a213c4e3…`, `--uma-passagem`, logs em `medicao_spotcheck_v3/`:
  **v07 warp rc=0** — 500 quadros, média **21,6 ms**, p90 **49,3 ms**, deteção **99,8% (499/500)**;
  **v03 overlay rc=0** — 488 quadros, média **15,3 ms**, p90 **20,4 ms**, deteção **63,9%
  (312/488)**. **Deteção confirmada exata** (igual à bateria: 99,8% / 63,9%). **O p90 do v07
  (49,3 ms) está CONTAMINADO** — o replay de apt do sistema corria em paralelo (load 0,79–1,44;
  1× "Lento (31 ms)" no log) — a bateria usou máquina quieta (load 0,15) e mediu v07 warp
  ~25,8 ms de média / p90 ~24,9 ms; **os números da bateria mantêm-se como referência** e o
  p90 do spot-check não os substitui. A medição da gravação (§5.2) continua pendente (sem
  forma de a ligar sem janela).
- **§7.2 Não foi feito (fora do escopo, como ordenado):** nenhuma edição no programa (o gap A46
  e o texto da mensagem de erro da câmera virtual ficam para uma ronda de fixes); nenhum
  `cargo build/test` corrido pelas frentes (os resultados citados já existiam); nenhuma cópia de
  código, imagem, texto ou asset dele; nada em `~/workspace/upload-organizado/`; nada de
  pagamento; nenhum número inventado.
- **Limite desta auditoria:** ela compara o nosso Rust contra o pacote dele (build 2025-10-01,
  v1.0.1 B2). Se o programa dele mudar de versão, a paridade precisa ser refeita nos pontos
  afetados. Os números de desempenho do nosso são desta VM (sem janela) salvo indicação — o E8
  é o juiz final.

## §8 Fontes

- Frentes desta ronda (em `contato-visual/`): `PARIDADE_V3_PARAMETROS.md` (481 linhas),
  `PARIDADE_V3_ITENS_A1_A75.md`, `PARIDADE_V3_TELAS_SERVICOS.md`, `PARIDADE_V3_BURACOS_B1_B18.md`,
  `PARIDADE_V3_INVENTARIO_DOCS.md` (438 linhas — base da Etapa 2).
- Execução: `RELATORIO_OVERLAY_PERFIL_V06.md`, `RELATORIO_BATERIA_FIX.md`,
  `RELATORIO_DETECCAO_FIX.md`, `RELATORIO_CONSOLIDACAO_FASE3.md`, `RELATORIO_BURACOS_FASE3.md`,
  `RELATORIO_CODIGO_FASE3.md`, `RELATORIO_MEDICAO_FASE3.md`, `EMPACOTAMENTO_ONNX_WINDOWS.md`.
- Mapas dele: `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1..A5.md`,
  `INDICE_ITENS_AICONTACT.md` (75 itens, 0 desconhecidos).
- Python (secundário): `teste-02/indicadores/AUDITORIA_PARIDADE_V2.md`,
  `PARAMETROS_VERIFICADOS.md`, `LAYOUT_AICONTACT.md`, `RELATORIO_TESTE12.md`,
  `RELATORIO_TESTE13.md`, `BURACOS_V12.md`, `AGENDA_V13.md`.

---

*Fim da auditoria — Etapa 1. Próximo: Etapa 2 (documentação + organização para o GitHub,
`~/workspace/upload-organizado-rust/`, por cópia, sem subir nada).*
