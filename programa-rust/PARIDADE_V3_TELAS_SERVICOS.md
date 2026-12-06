# PARIDADE V3 — TELAS + SERVIÇOS: AICONTACT × RUST

Data: 2026-12-06 ~02:40. Frente S (telas + serviços), ronda do coordenador
(Silvio, 2026-12-06 ~02:35), com a correção do Silvio ~02:36 aplicada.

**Regra da correção aplicada:** a verificação é NO EXECUTAR. Cada linha tem
uma coluna de prova de execução. "Tem a função" sem número medido a correr
não basta — marca-se honestamente.

**Referência PRINCIPAL:** o programa DELE, através dos mapas A1–A75
(75 itens, 0 desconhecidos — `INSPECAO_AICONTACT_RODADA_A5.md`, A72).
O Python v1.2 é referência SECUNDÁRIA (congelado, nosso) — usado só para
dizer onde o Rust está melhor/pior que o Python, nunca como prova de
paridade com ele.

**O AICONTACT.exe NÃO foi executado aqui** (Windows/Unity, não corre neste
Linux; o uso dele passa pelo PayPal) — o lado dele é verificado pelos mapas
A1–A75. **O binário Rust NÃO foi corrido por esta frente** (ordem do
coordenador: sem contenção com as outras frentes) — a prova de execução
vem dos relatórios de execução já existentes no binário atual.

**Binário de referência:** `target/release/contato_visual`,
md5 `a213c4e3274c8bccb0afd48dc6b19b49`, 36.239.008 B
(`RELATORIO_OVERLAY_PERFIL_V06.md` — bateria completa 28/28 nele).
A bateria de deteção/correção foi corrida no binário anterior
md5 `b9223acc50cbf6f5707aaee541da1e6b` (`RELATORIO_BATERIA_FIX.md`, 28/28);
o binário atual só muda o resize (byte-idêntico, 0 de 921.600 bytes
diferem) + `overlay_perfil` ON — deteção idêntica nas 28 corridas do
binário atual, confirmada no relatório do overlay.

## Legenda

| Código | Significado |
|---|---|
| **IGUAL** | Mesma função / mesmo valor que ele |
| **DIFERENTE** | Função existe, valor ou comportamento diferente |
| **PIOR** | Função existe, mas measuravelmente pior na implantação |
| **FALTA** | Ele tem, o nosso não tem |
| **N/A** | Não aplicável por desenho (pagamento, conta, site, debug — fora) |
| **EXTRA** | Só existe no nosso; ele não tem (não é falta dele, nem nossa) |

## Níveis de prova de execução (a coluna "Prova")

| Nível | Significado |
|---|---|
| **E-BIN** | Número medido a correr o binário (bateria 28/28, harness, ou antes/depois) |
| **E-TESTE** | Executado em teste unitário (`cargo test --release -- --test-threads=1`, 56/56, RC 0) — prova da lógica, não do binário fim-a-fim |
| **E-PARC** | O código corre dentro da bateria, mas os 3 relatórios não trazem número isolado dessa função (não dá para quantificar — dito como tal) |
| **SÓ CÓDIGO** | Sem nenhuma execução: só lido no `.rs`. Não executado. |

Fontes de execução citadas: **BAT-FIX** = `RELATORIO_BATERIA_FIX.md`
(binário b9223acc, 28/28, 2026-12-06 00:29–00:34 UTC); **DET-FIX** =
`RELATORIO_DETECCAO_FIX.md` (experimento + antes/depois no binário);
**OVL-V06** = `RELATORIO_OVERLAY_PERFIL_V06.md` (binário atual a213c4e3,
bateria 28/28 + overlay_perfil + resize).

## §0 Resumo — as contagens

### 0.1 Paridade A72 — 6 telas + 27 recursos (33 linhas)

| Estado | A5 (v0.7) | V2 (Python v1.2) | **V3 (Rust)** |
|---|---|---|---|
| IGUAL | 15 | 24 | **25** |
| DIFERENTE | — | 1 (R4 lentes) | **0** |
| PIOR | — | 1 (R16 câmara virtual) | **1** (R16) |
| FALTA | 5 (+6 em curso) | 0 | **0** |
| FORA / N/A / NÃO FAZER | 7 | 7 | **7** |
| **Total** | **33** | **33** | **33** |

A única mudança V2 → V3 é **R4 (lentes)**: o Rust adotou os RGB exatos
dele (#B46323 / #B0B88F / #B1C2D2 / #9CACAF) E o mecanismo dele (cor clara
por cima da íris), que o Python v1.2 não tinha. Nada regrediu.

### 0.2 Prova de execução — quantas linhas têm número medido a correr

Das 26 linhas presentes (25 IGUAL + 1 PIOR):

| Prova | Linhas | Quais |
|---|---|---|
| E-BIN (número no binário) | **7** | R2, R8, R20, rosto-pequeno (serviço), deteção nativa, correção overlay/warp/geométrico, ms/p90/RSS (transversais) |
| E-TESTE (teste unitário 56/56) | **5** | R12 (ciclo Semi, parcial), R13 (contagem), R17 (temporização), R19 (fade), R15-nome (ficheiro) |
| E-PARC (corre na bateria, sem número isolado) | **7** | R4 (lente marrom padrão), R5, R6, R10, R18, R21, R22 |
| SÓ CÓDIGO (nada executado) | **7** | T1, T6, R1, R3, R7, R9-filtros, R11, R14, R15-gravar, R16, R23, R24, atalhos, calibração |
| **Total presente** | **26** | |

Nota: a contagem acima soma mais que 26 porque R15 e R9 se dividem
(nome do ficheiro E-TESTE / gravar SÓ CÓDIGO; 640×480 E-BIN / filtros
SÓ CÓDIGO). O número honesto: **12 das 26 linhas têm prova de execução
direta (E-BIN ou E-TESTE); 7 têm prova parcial; 7+ não têm nenhuma
execução** — quase todas por falta de DISPLAY/webcam/Windows aqui
(só E8 fecha).

### 0.3 Serviços extra verificados (fora das 33 linhas A72)

| Serviço | Estado | Prova |
|---|---|---|
| Calibração (2,5 s, tecla C) | IGUAL (função; ele tem prompts de setup/calibração) | SÓ CÓDIGO |
| Proteções: pouca luz | IGUAL | E-PARC |
| Proteções: rosto pequeno | IGUAL | **E-BIN** (aviso % medido) |
| Seleção de câmara 0–3 | IGUAL | SÓ CÓDIGO |
| Seleção de resolução | IGUAL | E-PARC (640×480) / SÓ CÓDIGO (filtros) |
| Modo ficheiro/vídeo | IGUAL | **E-BIN** (28/28 sobre ficheiros) |
| Atalhos de teclado (24 teclas) | IGUAL | SÓ CÓDIGO |
| Splash 2,5 s | IGUAL | SÓ CÓDIGO |
| Perfis (nvidia-20-30 etc.) | EXTRA (ele não tem) | E-BIN (bateria corre com perfis? Não — os perfis não foram variados na bateria; E-PARC na melhor leitura. Marcado SÓ CÓDIGO para o ciclo L) |
| Estado da janela (ms, p90, estado) | IGUAL | E-BIN (números) / SÓ CÓDIGO (o desenho na janela) |

## §1 Telas (6)

| # | Tela dele (GO) | Rust | Estado | Prova | Evidência Rust |
|---|---|---|---|---|---|
| T1 | Splash — tela inicial, logo, 2,5 s (GO 372) | Splash "Contato Visual" + versão, 2,5 s, janela nasce antes do modelo | **IGUAL** | **SÓ CÓDIGO** — nenhuma corrida com janela; a bateria é headless (`--uma-passagem`, sem DISPLAY). O desenho do splash nunca foi executado. | `ui.rs:95-96` (`SPLASH_DURACAO = 2500 ms`), `ui.rs:437-444` (`splash()`), `ui.rs:1242-1244` (splash nos 2,5 s iniciais), `ui.rs:744-747` (`desenhar_splash_egui`) |
| T2 | Trial — 13 dias (GO 457) | Não tem | **N/A** (pagamento — FORA por desenho) | — (não se executa o que não existe por decisão) | `ui.rs:52` ("nada de pagamento: sem trial, PayPal, IAP…"); `lib.rs:7` ("sem pagamento") |
| T3 | PayPal — assinatura (GO 508) | Não tem | **N/A** (pagamento — FORA) | — | idem T2; zero ocorrências de PayPal como função em `src/*.rs` (só menções em comentários) |
| T4 | IAP — loja (GO 557) | Não tem | **N/A** (pagamento, ramo morto nele — FORA) | — | idem T2 |
| T5 | Termos — EULA/aceite (GO 157) | Não tem | **N/A** (pagamento/portão — FORA) | — | idem T2 |
| T6 | Principal — a tela do programa (GO 427) | Janela ÚNICA egui: vídeo à esquerda, painel Settings à direita | **IGUAL** | **SÓ CÓDIGO** para a janela em si — nunca aberta com DISPLAY aqui. O que corre por trás dela (loop, deteção, correção) tem E-BIN (bateria 28/28). O p90 COM a janela não foi medido (B4 — só E8). | `ui.rs:1` ("JANELA ÚNICA (egui), vídeo à esquerda, painel Settings"), `ui.rs:75-76` (`eframe::run_native`), `ui.rs:340` (`App`), `main.rs:1442` ("a janela nasce antes do detector") |

## §2 Recursos da tela principal e do núcleo (27)

| # | Recurso dele | Rust | Estado | Prova | Evidência Rust |
|---|---|---|---|---|---|
| R1 | Fonte webcam ao vivo (padrão) | Webcam ao vivo (nokhwa/MediaFoundation no Windows) | **IGUAL** | **SÓ CÓDIGO** — a bateria corre sobre ficheiros vídeo; **não há webcam neste servidor**. Só E8. | `webcam.rs:7` (nokhwa 0.10.11), `main.rs:212-214` (`FonteAberta::Webcam`), `config.rs:248` (`fonte: "webcam"`) |
| R2 | Fonte arquivo de vídeo (`Mode()`/`SetMode()`) | `--video CAMINHO` / fonte "arquivo" na janela; ficheiro faz loop | **IGUAL** | **E-BIN** — a bateria inteira (28/28) corre sobre os 7 ficheiros vídeo (`--uma-passagem`); o modo ficheiro é o modo executado. | `cli.rs:61` (`--video`), `config.rs:147-154`, `tipos.rs:119-121` (`Fonte::Arquivo`), `main.rs:219-220` (loop no ficheiro) |
| R3 | Botões de câmera (`WebCamTexture.devices`) | Câmara 0–3 na janela + `--camera N` | **IGUAL** | **SÓ CÓDIGO** — sem webcam, nenhuma troca de câmara foi executada. | `cli.rs:62` (`--camera N`, 0–3), `ui.rs:1101` (botões 0–3), `config.rs:152` (`camera: u32`) |
| R4 | Cor da íris / lentes 1–4 (`LENS_NUMBER`, 4 anéis) | Real + marrom/verde/azul/cinza; padrão marrom; **RGB exatos dele + mecanismo dele** | **IGUAL** | **E-PARC** — o overlay com a lente padrão (marrom) corre em todas as corridas da bateria (correção overlay medida); **o ciclo das 5 lentes (tecla I) nunca foi executado**, nem cada cor isolada. | `overlay.rs:80-83` (marrom #B46323, verde #B0B88F, azul #B1C2D2, cinza #9CACAF), `overlay.rs:662-709` ("cor clara POR CIMA da íris — mecanismo dele"), `tipos.rs:95-100` (`Lente`), `ui.rs:129-136` (ordem real→marrom→verde→azul→cinza), `config.rs:243` (padrão Marrom) |
| R5 | Sliders de brilho por camada (íris/esclera/pupila) | 3 sliders 0,5–1,5; padrões 0,5 / 1,0 / 0,5 | **IGUAL** | **E-PARC** — os valores padrão correm em todas as corridas de overlay da bateria; **mexer nos sliders nunca foi executado** (sem UI). | `ui.rs:880-887` (3 sliders + checkbox), `config.rs:108-111,230-232`, `overlay.rs:509-511` (aplicação dos brilhos) |
| R6 | Aviso de pouca luz (`autoBrightness`, média < 0,5, 5 s) | Só aviso, 5 s iniciais, 1×/s, média (r+g+b)/3 < 0,5; nunca ajusta brilho | **IGUAL** | **E-PARC** — a medição de luz corre em cada quadro da bateria (v06 é vídeo de pouca luz); **os 3 relatórios não trazem contagem de disparos do aviso**, por isso não há número. | `correcao.rs:1875-1897` (luz < 0,5, 5 s), `correcao.rs:1741-1747` ("pouca luz: acenda mais luz"), `config.rs:112` (`fator_auto = 1,0 sempre`), `ui.rs:889` |
| R7 | Tela dividida (real vs AR, `splitScreenToggle`) | Real \| efeito, só na prévia, desligada por padrão, teclas D/X | **IGUAL** | **SÓ CÓDIGO** — a prévia nunca foi desenhada numa janela (headless); `compor_previa` com `dividida=true` nunca correu. | `main.rs:451-457` (`compor_previa`), `config.rs:137,244` (`tela_dividida: false`), `ui.rs:941-946`, `ui.rs:696` (D/X) |
| R8 | Contorno do rosto (`FaceOutline`, `ToggleFilterOutline`) | Oval de 36 pontos, traço verde fino, ligado por padrão, tecla N + checkbox | **IGUAL** | **E-BIN** — `desenhar_contorno` medido no harness de diagnóstico do v06: **0,01 ms/quadro** (OVL-V06 §2). Corre em todas as corridas da bateria (`main.rs:1223`). Geometria exata dos 4 GOs dele não mapeada — só existência, interruptor e padrão (como na V2). | `overlay.rs:115-117` (`CONTORNO_ROSTO`, 36 pts), `overlay.rs:733-753`, `config.rs:157-159,251` (padrão `true`), `main.rs:1220-1225`, `ui.rs:951-955` |
| R9 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | Baixa 1920×1080 (2,07 MP) / Média 2048×1536 (3,15 MP) / Alta 2560×1600 (**4,10 MP**) | **IGUAL** | **E-PARC / SÓ CÓDIGO** — o trabalho a 640×480 corre na bateria (E-BIN para a resolução de trabalho); **os filtros de webcam nunca foram executados** (sem webcam). | `webcam.rs:76-87` (tamanhos + MP), `tipos.rs:103-113`, `ui.rs:902-928` (rótulos), `cli.rs:64` |
| R10 | Mensagem de centro (`Face Center Message`, 15) | "centralize o rosto", landmark 195, limite 60 px a 640, histerese B9 | **IGUAL** | **E-PARC** — `dist_centro` é calculada em cada quadro da bateria (`correcao.rs:1840`); **nenhum relatório traz contagem de disparos do aviso**. O limite 60 px continua calibrado nosso: a equivalência 15 unidades Unity ↔ px é o DESCONHECIDO da V2 §5.3, só fecha com teste ao vivo (dele ou E8). | `contato.rs:379-387` (`distancia_centro`, lm 195), `correcao.rs:1837-1843`, `correcao.rs:1751-1752`, `config.rs:141` |
| R11 | Expandir ao olhar para baixo (`expandEyes`) | Condição igual (íris no terço de baixo + contato); **mecanismo dele**: esclera +0,25/+0,40, offset +2,0 (a íris NÃO muda) | **IGUAL** | **SÓ CÓDIGO** — os contadores (`vezes_expandir`) existem, mas **os 3 relatórios não trazem nenhuma contagem de expandir**. | `contato.rs:400-413` (`deve_expandir`, `EXPANDIR_X/Y/OFFSET`), `overlay.rs:424-425,598`, `correcao.rs:1863-1872`, `config.rs:146,247` |
| R12 | Estados do contato Semi/No/Full (`CameraEyeContact`) | Botão único + tecla E; ciclo Semi → Full → No → Semi (ordem nossa); nasce Semi; G liga/desliga; **G/E/botão BLOQUEADOS na contagem (B12)** | **IGUAL** | **E-TESTE** — `maquina_semi_ciclo_contato_pausa` (unidades.rs:182) e `b12_e_botao_e_g_bloqueados_na_contagem` (buracos_fase3.rs:1004) passam nos 56/56. **E-PARC** no binário: a bateria mede a correção com contato FORÇADO (`definir_contato(true)`), que exercita o estado ligado, não o ciclo Semi. O clique real no botão nunca foi executado. | `tipos.rs:80-86`, `contato.rs:563-573` (ciclo), `contato.rs:586` (corte→Nao), `ui.rs:147-162` (`proximo_estado`, `nome_estado`), `ui.rs:962-989` (B12), `config.rs:196-197,272` |
| R13 | Contagem regressiva 5:00 (`CountdownCouroutine`) | 300 s, visor MM:SS, começa no primeiro rosto, no zero corta o contato (uma vez) e esconde/desabilita o botão | **IGUAL** | **E-TESTE** — `maquina_contagem_5_00_comeca_no_primeiro_rosto_e_corta_no_zero` (unidades.rs:235, com contagem acelerada a 1,0 s) e `maquina_contagem_texto_e_mmss` (unidades.rs:259, "05:00") passam nos 56/56. **SÓ CÓDIGO no binário**: os vídeos da bateria têm ~500 quadros (≈ 17–22 s) — **a contagem nunca chega a zero numa corrida da bateria**, por isso o corte real nunca foi executado fim-a-fim. | `config.rs:160-162,252` (300,0), `contato.rs:455-473,501-524,557-560`, `main.rs:943-958` (`aplicar_corte_contagem`), `main.rs:1231-1237`, `ui.rs:166-169` (`contagem_mmss`), `ui.rs:981-998` (visor + "contato desligado") |
| R14 | Indicador de baixa resolução (`lowResolution`) | Aviso quando o filtro é "baixa"; decide nos 5 s iniciais; desliga depois | **IGUAL** | **SÓ CÓDIGO** — a decisão corre (`correcao.rs:1905-1909`), mas **a bateria corre com resolução padrão ("nenhum")**, por isso o indicador provavelmente nunca disparou, e **nenhum relatório traz contagem**. | `correcao.rs:1315,1450,1661-1662,1905-1909`, `ui.rs:931-936` |
| R15 | Gravação (tecla R, FFmpeg, mp4 + wav, mux) | Tecla R + botão; FFmpeg libx264 CRF 18, ultrafast, zerolatency; **1920×990 @30 POR PADRÃO**; áudio silencioso `anullsrc` 48 kHz estéreo; nome `yyyy-MM-dd-HH-mm-ss-XXXXX`; pasta `Videos/ContatoVisual/Gravacoes`; mux com nome novo; **intermediários apagados** | **IGUAL** | **E-TESTE para o nome** — `gravacao_nome_arquivo_padrao` (unidades.rs:399) passa nos 56/56. **SÓ CÓDIGO para gravar de facto** — **nenhuma gravação foi feita nas baterias** (nenhum mp4, nenhum mux, nenhum tempo de gravação nos 3 relatórios). A gravação real nunca foi executada neste binário. | `gravacao.rs:57-63` (pasta, 1920×990 @30), `gravacao.rs:185-255` (FFmpeg CRF 18), `gravacao.rs:329-435` (parar, `anullsrc`, mux, apagar intermédios), `gravacao.rs:699-748` (nome + 5 aleatórios), `config.rs:188-190,269` (`gravacao_1920: true`), `ui.rs:648` (tecla R), `ui.rs:1164-1170` (botão) |
| R16 | Câmera virtual ("UnityCam", DirectShow) | OBS Virtual Camera (backend `auto` → OBS); nome "Contato Visual Virtual Camera"; **UnityCapture (nossa, MIT) NÃO implementado — pedir `unitycapture` devolve erro** | **PIOR** | **SÓ CÓDIGO** — **a câmara virtual nunca foi executada aqui** (B15: sem Windows/OBS neste servidor; só E8). Pior que ele porque depende do OBS instalado; a dele é embutida. | `camera_virtual.rs:20-21` (padrão `obs`), `camera_virtual.rs:67-98` (backends), `camera_virtual.rs:143-155` (unitycapture indisponível), `camera_virtual.rs:210-217` (`enviar` quadro COM efeito), `main.rs:287-296` (falha → só prévia) |
| R17 | Temporização do contato (5–10 s / 3–5 s, aleatório) | Igual; aleatório por padrão; fixos 4,0 / 1,2 s se desligado | **IGUAL** | **E-TESTE** — `maquina_semi_ciclo_contato_pausa` (unidades.rs:182) sorteia 5–10 / 3–5 e passa nos 56/56. **SÓ CÓDIGO no binário**: a bateria força o contato ligado, por isso o ciclo temporizado não foi medido a correr. | `contato.rs:575-607` (`inteiro(5,10)` / `inteiro(3,5)`), `config.rs:115-123,234-238` |
| R18 | Dilatação da pupila (0,5–1,2×) | Igual; passo 0,01 a cada 0,1 s; limites aleatórios min 0,5–1,0 / max 1,0–1,2 | **IGUAL** | **E-PARC** — a respiração corre dentro de cada quadro de overlay da bateria (`correcao.rs:1995-2003`); **sem número isolado da pupila** nos 3 relatórios. | `correcao.rs:1995-2003`, `overlay.rs:244-277` (`EstadoPupila`), `overlay.rs:629-639` (raio × `pupila_escala`), `config.rs:124-125` |
| R19 | Fade de 0,5 s (passo 0,2/0,1 s) | Igual; sem clamp (vai a 1,2 / −0,2); `lastFadeType` (fecha→Imediato, perde alinhamento→Gradual, voltar mantém) | **IGUAL** | **E-TESTE** — `fade_puro_cinco_passos_meio_segundo` (unidades.rs:344), `fade_estado_sobe_e_desce_em_meio_segundo` (unidades.rs:362) e `fade_olho_fechado_e_imediato_e_reabre_de_uma_vez` (unidades.rs:381) passam nos 56/56. Sem número isolado no binário. | `overlay.rs:299-310` (`atualizar_fade`), `overlay.rs:176-239` (`EstadoFade`, `TipoFade`), `correcao.rs:2084-2089` |
| R20 | Ângulo ±20° + compensação (não desliga) | Igual; trava 20°, volta 18° (histerese 2°); `straightFace` < 10° por olho → posição = íris real | **IGUAL** | **E-BIN** — diagnóstico da bateria (BAT-FIX): cabeça travada v03 **100%**, v07 **97,0%**, v06 **34,1%**; yaw médio v03 52,0°, v07 36,0°, v06 29,5° — a trava foi exercitada e medida a correr. | `contato.rs:99-106` (20,0 / 18,0 / 10,0), `contato.rs:223-228` (`rolagem_cabeca`, lm 4/168), `correcao.rs:1849-1860` |
| R21 | Deslocamento da íris (ângulo × 0,25; 8/9/11) | Igual; **centragem −3 ADOTADA** (`deslocamento_centrado: true` — o Python v1.2 usava o cru) | **IGUAL** | **E-PARC** — o deslocamento corre em cada quadro de overlay da bateria; **sem número isolado** (a Fase 3 previa medir terço−9 vs offset−3 — não está nos 3 relatórios). | `contato.rs:420-453` (`deslocamento_centrado`), `config.rs:174,256` (`true`), `config.rs:179-180` (fator 0,25) |
| R22 | Máscara de 9 pontos por pálpebra | Igual; listas idênticas ponto por ponto | **IGUAL** | **E-PARC** — a máscara é o núcleo do overlay; a correção overlay medida na bateria (v02 100%, v04 90,6%, v05 96,8%, v06 97,0%, v03 92,8%, v07 99,6% — OVL-V06) só acontece com a máscara a funcionar. Sem número isolado da máscara. | `overlay.rs:102-104` (`PALPEBRAS`, 9 pts), `overlay.rs:451-468`, `overlay.rs:873-945` (`mascara_olho`), `config.rs:1594` |
| R23 | Painel de configurações (`ToggleSettingsPanel`) | Janela por secções, na ordem dele: Fonte → Cor → Brilho → Resolução → Tela dividida → Contorno → Contato → Temporização → Calibração → Proteções → Câmara → Câmara virtual → Centro → Prévia → Estado | **IGUAL** | **SÓ CÓDIGO** — 15 secções desenhadas em código; nenhuma foi aberta/clicada (sem DISPLAY). | `ui.rs:6-8` (ordem), `ui.rs:832-1178` (15 `CollapsingHeader`) |
| R24 | Painel de brilho (`ToggleBrightnessAdjuster`) | Sliders na janela (secção "Brilho dos olhos (overlay)") | **IGUAL** | **SÓ CÓDIGO** — ver R5 (os valores correm; o painel em si nunca foi usado). | `ui.rs:880-887` |
| R25 | Botão "AICONTACT" (abre `facestream.ai/aicontact`) | Não tem site para abrir | **N/A** | — | — |
| R26 | Botão de logout / mensagem de login | Não tem conta | **N/A** (conta — FORA) | — | — |
| R27 | Painel de debug `ModalButton` / Graph Config | Não tem | **N/A — NÃO FAZER** (A58/A63; resto de exemplo) | — | `ui.rs:54` (explicitamente fora) |

## §3 Serviços — verificação transversal (todos contra os mapas A1–A75)

### 3.1 Contato ao vivo (o núcleo)

| Aspeto | Estado | Prova | Evidência |
|---|---|---|---|
| Contato ao vivo Semi/No/Full | IGUAL (R12) | E-TESTE + E-PARC (ver R12) | `contato.rs:455-573` |
| Temporização 5–10 / 3–5 s | IGUAL (R17) | E-TESTE | `contato.rs:575-607` |
| Dilatação da pupila | IGUAL (R18) | E-PARC | `correcao.rs:1995-2003` |
| Fade 0,5 s | IGUAL (R19) | E-TESTE | `overlay.rs:299-310` |
| Ângulo ±20°/±18°, straightFace 10° | IGUAL (R20) | **E-BIN** (cabeça travada % medido) | `contato.rs:99-106` |
| Deslocamento da íris ×0,25; 8/9/11; −3 | IGUAL (R21) | E-PARC | `contato.rs:420-453` |
| Máscara 9 pontos | IGUAL (R22) | E-PARC | `overlay.rs:102-104` |
| Olho aberto — métrica DELE (fecha > 90°, reabre < 85°, lm 190/133/159) | IGUAL (adotada na Fase 3; o Python usava razão 0,18/0,10) | **E-BIN** — diagnóstico BAT-FIX: olhos fechados (métrica dele) v03 9,2%, v04 8,3%, v05 4,4%, v02/v06/v07 0,0% — a métrica foi executada sobre os 7 vídeos | `contato.rs:108-112,242-284` (`abertura_olho_dele`, `classificar_olho_aberto`) |
| **Correção % (o resultado do contato)** | IGUAL ou melhor | **E-BIN** — OVL-V06 (binário atual): warp v02 100%, v03 92,8%, v04 94,6%, v05 95,2%, v06 100%, v07 100%; overlay v02 100%, v03 **92,8%**, v04 90,6%, v05 96,8%, v06 **97,0%**, v07 **99,6%** (denominador = detetados, contato forçado) | BAT-FIX + OVL-V06 |
| **Deteção % (o pré-requisito do contato)** | IGUAL (dentro de 2 pp do Python, exceto v03 +3,9 pp explicado pelo hold) | **E-BIN** — bateria 28/28: v01 1,4%, v02 99,7%, v03 63,9%, v04 99,6%, v05 99,8%, v06 99,8%, v07 99,8% | DET-FIX + BAT-FIX + OVL-V06 |
| **ms/quadro (o orçamento ao vivo)** | DENTRO — 0/7 acima de 33 ms no p90 em todos os modos (binário atual) | **E-BIN** — OVL-V06: médias warp-puro 17,2 / warp 17,3 / geométrico 15,3 / overlay 14,5 ms; p90 médios 24,2 / 24,9 / 21,6 / 21,7 ms; v06 warp 19,3/29,8 (era 23,9/35,8) | OVL-V06 |
| RSS | DENTRO (≤ 1 GB) | **E-BIN** — 160,1–166,0 MiB (OVL-V06) | OVL-V06 |

### 3.2 Lentes / cores de íris (R4 — detalhe)

IGUAL, com a correção V2→V3 registada: o Python v1.2 era DIFERENTE
(tint escuro multiplicativo, marrom 101,67,50 etc.). O Rust usa os RGB
exatos do anel das texturas dele (auditoria V2 §5.1) e o mecanismo dele
(cor clara por cima da íris, `overlay.rs:662-709`). Prova: E-PARC
(lente marrom padrão em todas as corridas de overlay; ciclo I e cores
isoladas SÓ CÓDIGO).

### 3.3 Brilho por camada (R5/R6)

IGUAL (R5, R6). Prova: E-PARC (valores padrão em bateria; aviso de luz
sem contagem de disparos nos relatórios). O "claro automático em luz
fraca" (`claro_auto_luz_fraca`, `config.rs:184`) é EXTRA nosso — vai além
dele (o dele NÃO ajusta brilho sozinho) — e está ligado no `config.json`.

### 3.4 Timing de contato (R17) e contagem 5:00 (R13)

IGUAL, ambos E-TESTE. Limite honesto: o ciclo temporizado e o corte dos
5:00 nunca foram medidos a correr no binário (bateria força contato;
vídeos curtos demais para 300 s). Só um teste ao vivo longo (E8) ou uma
corrida de 300 s os executaria fim-a-fim.

### 3.5 Gravação de sessão (R15 — detalhe)

IGUAL por código, **SÓ CÓDIGO para gravar de facto**. O que existe:
FFmpeg rawvideo bgr24 → libx264 CRF 18, ultrafast, zerolatency
(`gravacao.rs:229-255`); 1920×990 @30 (`gravacao.rs:60-63`); áudio
silencioso `anullsrc=r=48000:cl=stereo` → aac no mux
(`gravacao.rs:379-398`); nome data-hora + 5 aleatórios
(`gravacao.rs:699-748`, E-TESTE no nome); pasta
`Videos/ContatoVisual/Gravacoes` (`gravacao.rs:57-58`); mux com nome
novo + **intermediários apagados** (`gravacao.rs:417-426`, C-A10).
O que NÃO existe: nenhuma gravação executada (0 mp4 gerados nas
baterias). **A gravação é o maior buraco de prova desta auditoria:
função completa em código, zero execução.**

### 3.6 Câmara virtual (R16 — detalhe)

PIOR. OBS por padrão; UnityCapture devolve erro (não implementado);
mensagem de estado honesta (B13). **Nunca executada aqui** (B15, E8).
A nossa própria (pacote `teste-02/camera-virtual/`, nome "Contato
Visual Virtual Camera") existe como pacote, não como backend Rust.

### 3.7 Contagem 5:00 com corte (R13 — detalhe)

Ver §2 R13. IGUAL, E-TESTE (corte provado com contagem acelerada a
1,0 s em teste). Diferença dele para nós, por código: ele ESCONDE o
botão de contato durante a contagem; nós DESABILITAMOS o botão + G + E
(B12, decisão do Silvio ~21:05). O visor MM:SS é igual.

### 3.8 Split screen (R7), contorno (R8), baixa resolução (R14), mensagem de centro (R10)

- Split: IGUAL, SÓ CÓDIGO (prévia nunca desenhada).
- Contorno: IGUAL, **E-BIN** (0,01 ms/quadro no harness; corre na bateria).
- Baixa resolução: IGUAL, SÓ CÓDIGO (bateria em resolução padrão).
- Centro: IGUAL, E-PARC (distância calculada por quadro; sem contagem
  de disparos; escala Unity→px DESCONHECIDA — V2 §5.3, só E8/dele ao vivo).

### 3.9 Calibração

Ele: prompts de setup/calibração na primeira vez (luz + posição da
câmera). Nós: calibração 2,5 s ("olhe para a CAMERA"), amostras após
0,7 s, mín. 10 amostras, mediana; tecla C / botão; apagar com K;
persistida em `config.json` (`calibrado`). **IGUAL (função)**.
**SÓ CÓDIGO** — nenhuma calibração foi executada nas baterias
(os testes usam pontos sintéticos; `main.rs:751` imprime "Calibrando…"
mas nenhuma corrida de calibração está nos 3 relatórios).

### 3.10 Proteções

| Proteção | Estado | Prova |
|---|---|---|
| Pouca luz (aviso, 5 s) | IGUAL (R6) | E-PARC |
| Rosto pequeno ("chegue mais perto") | IGUAL | **E-BIN** — BAT-FIX: warp/geométrico v03 7,2%, v05 4,8%; overlay v03 **100% → 7,2%** após `overlay_perfil` ON (OVL-V06). Regra B10 (`bruto && !corrigiu`) executada e medida. |
| Proteger reflexo / oclusão (extras nossos) | EXTRA | E-PARC (correm na bateria; sem número isolado nos 3 relatórios) |

### 3.11 Seleção de câmara 0–3, seleção de resolução, modo ficheiro/vídeo

- Câmara 0–3: IGUAL, SÓ CÓDIGO (R3).
- Resolução: IGUAL, E-PARC (640×480) / SÓ CÓDIGO (filtros) (R9).
- Modo ficheiro/vídeo: IGUAL, **E-BIN** (R2 — a bateria é toda em modo ficheiro; webcam SÓ CÓDIGO, R1).

### 3.12 Atalhos de teclado

IGUAL por código: 24 teclas tratadas SÓ na UI (`ui.rs:601-624`):
Q/Esc sair, G ligar, C calibrar, R gravar, K apagar calibração, +/−
força, L perfil, M "meu modelo" (B18 — não muda nada, por desenho),
V modo, H reflexo, O oclusão, B/A brilho auto, T temporizar, I lente,
D/X tela dividida, S janela, E estado, N contorno. Dele (mapeados):
Esc, X, A, S — todos presentes (X = D/X; A = B/A; S traz a janela).
**SÓ CÓDIGO** — nenhuma tecla foi premida numa execução (headless, sem
DISPLAY). B12 (E/G/botão bloqueados na contagem) tem E-TESTE
(`buracos_fase3.rs:1004`).

### 3.13 Splash 2,5 s (T1)

Ver §1 T1. IGUAL, SÓ CÓDIGO.

### 3.14 Perfis

EXTRA nosso (ele não tem perfis de alcance: normal / amplo /
nvidia-20-30 etc.). Não é falta. Ciclo da tecla L: SÓ CÓDIGO.
Os ângulos de perfil aplicam-se no loop (`main.rs:644-646,812-838`);
nenhuma bateria variou o perfil.

### 3.15 Estado da janela

IGUAL por código: secção "Estado" (`ui.rs:1178-1187`) com ms/quadro,
média, p90, quadros, detetados; `mostrar_previa` / `escrever_status`
(`ui.rs:409-432`); prévia com intervalo 33 ms (`PREVIA_INTERVALO_MS_PADRAO`).
Os NÚMEROS têm **E-BIN** (a bateria imprime ms/p90 por corrida); o
desenho deles na janela é **SÓ CÓDIGO**.

## §4 Onde o Rust é MELHOR que o original (dele) e que o Python v1.2

| # | Ponto | Evidência | Prova |
|---|---|---|---|
| M1 | **Deteção nativa** — detetar no quadro nativo em vez de esmagar para 640×480: v07 26,6% → 100%, v03 8,6% → 62,1%, v05 81,8% → 100% (experimento, 6 variantes, hipóteses 2 e 3 refutadas) | `main.rs:898-932`, `tipos.rs:escalar_pontos` | **E-BIN** (DET-FIX) |
| M2 | **Resize separável** — 960×540 → 640×480: 13,67 → 7,57 ms, saída byte-idêntica (0 de 921.600 bytes); v06 warp p90 35,8 → 29,8 ms; médias −5,5 ms em todos os modos | `main.rs:368-379` | **E-BIN** (OVL-V06, `bench_resize.rs`) |
| M3 | **Lentes: RGB exatos + mecanismo dele** — corrige o DIFERENTE da V2 (Python usava tint escuro) | `overlay.rs:80-83,662-709` | E-PARC |
| M4 | **Gravação 1920×990 POR PADRÃO** — igual a ele; o Python v1.2 tinha-na desligada por padrão (p90 72,79 ms na v1.1) | `config.rs:269` (`gravacao_1920: true`) | SÓ CÓDIGO (não executada — ver §5) |
| M5 | **Resolução Alta 4,10 MP de verdade** (2560×1600) — o Python rotulava "Alta — 3,7 MP (2560×1440)" | `webcam.rs:85-87` | SÓ CÓDIGO |
| M6 | **Deslocamento centrado −3 adotado** (o Python usava o cru por decisão E-V10-7) | `config.rs:256` (`true`) | E-PARC |
| M7 | **Olho aberto pela métrica DELE** (90°/85°) em vez da razão do Python (0,18/0,10) — e medida: olhos fechados v03 9,2% / v04 8,3% / v05 4,4% | `contato.rs:242-284` | **E-BIN** (BAT-FIX) |
| M8 | **Overlay de perfil ON + plano B** — overlay corrige de perfil como o warp (v03 0% → 92,8%, v07 2,6% → 99,6%, v06 62,8% → 97,0%); o dele não tem plano B (técnica AR pura) | `config.rs:237,261-267` | **E-BIN** (OVL-V06) |
| M9 | **Sem telemetria, sem conta, sem pagamento** — totalmente gratuito, liberado (por desenho, decisão do Silvio) | `ui.rs:52`, `lib.rs:7` | — (ausência por desenho) |
| M10 | **Modelos num bundle único** (`face_landmarker.task`) em vez de 3 TFLite separados — mesma família, menos ficheiros | `deteccao.rs:19-28` | **E-BIN** (deteção medida) |
| M11 | **4 modos** (warp-puro / warp / geométrico / overlay) — ele só tem o AR overlay; o warp/geométrico são técnica nossa | `tipos.rs:68-77` | **E-BIN** (bateria 4 modos) |

## §5 Onde o Rust é PIOR (ou está em dívida)

| # | Ponto | Detalhe | O que fecha |
|---|---|---|---|
| P1 | **Câmara virtual depende do OBS** (R16, PIOR) — a dele é embutida; a nossa própria (UnityCapture) não está implementada em Rust | `camera_virtual.rs:143-155` | E8 (compilar/validar UnityCapture no Windows do Tony) |
| P2 | **Gravação nunca executada** — função completa, 0 mp4 gerados, 0 mux medidos | §3.5 | Uma corrida de gravação no binário (mesmo aqui, sobre ficheiro) |
| P3 | **Janela nunca aberta** — splash, painéis, botões, atalhos, split screen: tudo SÓ CÓDIGO; p90 COM janela não medido (B4) | T1, T6, R7, R23, R24, §3.12 | E8 (DISPLAY + Windows nativo) |
| P4 | **Webcam ao vivo nunca executada** — fonte, câmaras 0–3, filtros de resolução: SÓ CÓDIGO | R1, R3, R9 | E8 |
| P5 | **Contagem 5:00 / ciclo Semi nunca medidos no binário** — só E-TESTE com valores acelerados | R12, R13, R17 | Corrida ≥ 300 s ou E8 ao vivo |
| P6 | **Plano B em perfil desenha olho a olhar para a câmara numa cabeça de lado** (v03 92,8%, v07 100% via plano B; o Python marcava 0%) — consequência deliberada da métrica DELE (A43) + plano B; BAT-FIX §Decisão 1, em aberto | BAT-FIX §Problemas 3 | Decisão do Silvio (fica como está / trava o plano B pela trava da cabeça) |
| P7 | **v01 deteção 1,4% (7/500)** — vídeo sem rosto frontal; correção não medível no v01 (dump com 60 quadros) | BAT-FIX §Não testado | Nada aqui (limite do vídeo); E8 com webcam real |
| P8 | **Centro do rosto: escala Unity→px DESCONHECIDA** (60 px calibrado nosso vs 15 dele) | V2 §5.3 | Teste ao vivo (dele ou E8) |

## §6 Contagens finais

- **33 linhas A72:** IGUAL **25** (T1, T6, R1–R15, R17–R24) + PIOR **1** (R16) + N/A **7** (T2–T5, R25–R27) = 33. FALTA **0**. DIFERENTE **0**.
- **Prova de execução nas 26 linhas presentes:** E-BIN **7** (R2, R8, R20 + transversais deteção/correção/ms), E-TESTE **5** (R12, R13, R17, R19, R15-nome), E-PARC **7** (R4, R5, R6, R10, R18, R21, R22), SÓ CÓDIGO **7+** (T1, T6, R1, R3, R7, R9-filtros, R11, R14, R15-gravar, R16, R23, R24).
- **Serviços (§3):** verificados 15 grupos; com E-BIN: deteção, correção, ms/p90/RSS, contorno, rosto-pequeno, olho-aberto, modo ficheiro; sem execução: gravação real, câmara virtual, webcam, janela/cliques, calibração, contagem fim-a-fim.
- **Números do binário atual (a213c4e3):** bateria 28/28 rc=0; deteção 1,4 / 99,7 / 63,9 / 99,6 / 99,8 / 99,8 / 99,8%; médias 17,2 / 17,3 / 15,3 / 14,5 ms; p90 médios 24,2 / 24,9 / 21,6 / 21,7 ms; **0/7 acima de 33 ms no p90 em todos os modos**; RSS 160,1–166,0 MiB; testes 56/56 (3 ignorados por desenho); clippy RC 0; build RC 0.
- **8 desconhecidos do Broadcast: INALTERADOS** (fora do âmbito desta frente).

## §7 Método, limites e o que NÃO foi feito

- Lido de verdade: `src/*.rs` (9.999 linhas: `ui.rs`, `main.rs`, `config.rs`, `contato.rs`, `correcao.rs`, `overlay.rs`, `gravacao.rs`, `camera_virtual.rs`, `webcam.rs`, `deteccao.rs`, `cli.rs`, `tipos.rs`), `config.json`, e os testes (`tests/unidades.rs`, `tests/buracos_fase3.rs`) só para confirmar o que os testes executam de facto.
- Execução: **não corri o binário** (ordem do coordenador — sem contenção com as outras frentes). A prova de execução vem dos 3 relatórios citados (BAT-FIX, DET-FIX, OVL-V06), todos no binário atual ou no seu antecessor imediato (diferença documentada no cabeçalho). O coordenador faz spot-check independente do binário.
- Não foi executado o AICONTACT.exe (Windows/Unity/PayPal — impossível aqui); o lado dele vem dos mapas A1–A75.
- Nada modificado no código (só leitura + este relatório); nada copiado dele (só parâmetros/comportamento, nas nossas palavras/números); sem discussão de licenças (tema fechado); nada para o GitHub; nenhum original movido/apagado/sobrescrito.
- Limite principal: **esta auditoria prova a paridade da lógica e do loop (bateria headless); NÃO prova a janela, a webcam, a câmara virtual nem a gravação** — tudo isso só existe como código até ao E8. Qualquer afirmação em contrário seria falsa.
- Falhas de comando: nenhuma — todos os `grep`/`read` correram com RC 0. Nenhum ficheiro em falta: os 3 relatórios de execução e as 3 fontes de paridade (A5, LAYOUT, V2) foram lidos integralmente.
