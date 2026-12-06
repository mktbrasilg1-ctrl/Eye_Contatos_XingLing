# PARIDADE V3 — BURACOS B1–B18 (RUST)

- **Frente:** B — auditoria de paridade v3 (ronda do coordenador, Silvio, 2026-12-06 ~02:35)
- **Data da auditoria:** 2026-12-06 ~02:37–02:50 (-03)
- **Âmbito:** programa Rust em `teste-03/contato-visual/` vs buracos B1–B18 do Python v1.2
  (`teste-02/indicadores/BURACOS_V12.md`); referências de execução: `RELATORIO_BURACOS_FASE3.md`
  (M2), `RELATORIO_CONSOLIDACAO_FASE3.md` (C1), `RELATORIO_CODIGO_FASE3.md` (M3),
  `RELATORIO_DETECCAO_FIX.md`, `RELATORIO_BATERIA_FIX.md`, `RELATORIO_OVERLAY_PERFIL_V06.md`.
- **Binário de referência:** `target/release/contato_visual`, md5
  `a213c4e3274c8bccb0afd48dc6b19b49` (36.239.008 B) — **verificado no disco nesta auditoria**.
- **Regra cumprida:** só leitura no código; nenhum `cargo build/test` corrido por esta frente
  (para não haver contenção com as outras frentes); nenhuma execução do binário por mim —
  os números de execução são os dos relatórios citados, sobre o mesmo binário/md5.
  Nada copiado dele (só parâmetros/comportamento); sem discussão de licenças (tema fechado);
  nada para o GitHub; nada movido/apagado/sobrescrito.

## 0. Correção do Silvio (~02:36) aplicada a esta auditoria

A verificação é **NO EXECUTAR**, não só a ler código (ordem do Silvio ~02:36, registada em
`MEMORY.md`). Por isso cada buraco traz a sua **classe de prova**:

| Classe | O que quer dizer |
|---|---|
| **E1 — execução comportamental** | Um teste ou o binário correu mesmo o caminho real, com dados reais (binário, `Corretor` real, dumps reais, `CameraVirtual::abrir` real, bateria no binário). |
| **E2 — execução estrutural** | O teste correu e passou (56/56), mas o que ele afirma é o texto do código (`include_str!`) — prova que o código diz aquilo, **não** que o comportamento acontece ao vivo. Marcado com honestidade como "só código". |
| **E8 — só no PC do Tony** | Precisa de webcam / Windows / janela real / câmera virtual ao vivo — não existe aqui. O teste correspondente só afirma a ausência dos pré-requisitos. |

**Referência principal = o programa DELE, pelos mapas A1–A75** (75 itens, 0 desconhecidos,
`~/workspace/icontact/INDICE_ITENS_AICONTACT.md`). O Python v1.2 é referência **secundária**
(congelado, nosso — os B1–B18 nasceram dele, mas a pergunta é se o Rust resolve o que o
programa dele faz). O `AICONTACT.exe` **não** foi executado aqui (Windows/Unity, não corre
neste Linux; o uso dele passa pelo PayPal) — o lado dele é verificado pelos mapas A1–A75.

## 1. Tabela completa dos 18 buracos

| Buraco | Estado | Classe de prova | Referência dele (A) | Evidência principal |
|---|---|---|---|---|
| B1 duas-janelas trava | **RESOLVIDO** | E1 | A2 (uma cena, janela única) | `cli.rs:9,198-200`; binário `--duas-janelas` sai código 2; v04 60 quadros sai código 0 |
| B2 teclas revertidas | **RESOLVIDO** | E1+E2 | A40 (Semi/No/Full), A61 (tecla R) | `b2_desejo_ui_unica_fonte_de_verdade` (fusão executada + 22 teclas mapeadas); tecla ao vivo só E8 |
| B3 contagem salta segundos | **RESOLVIDO** | E1 | A73 (contagem 300 s, zero → No) | `dt` teto 0,1 s (`main.rs:120`); fix C1: off → 0,00 s em 5 s de parede; 3 testes B3 passam |
| B4 p90 acima de 33 ms | **PARCIAL** | E1 (sem janela) | A16 (CPU, sem trava) | 656,7 aloc/quadro, 1.224.394 B/quadro brutos, líquido 0; bateria sem janela 0/7 > 33 ms no p90; **p90 COM janela só E8** |
| B5 troca de fonte falha/mente | **RESOLVIDO** | E1+E2 | A56 (`OnCameraChanged`) | binário com vídeo inválido sai rápido, código 1, 0 retentativas; rótulo = fonte real (E2); troca com webcam só E8 |
| B6 botão Câmera em modo arquivo | **RESOLVIDO** | E2 (só código) | A67 (botões de câmera [N] v0.8) | `ui.rs:1098` `add_enabled(!em_arquivo)`; teste só estrutural; clique real só E8 |
| B7 rótulos cobertos | **RESOLVIDO** | E2 (só código) | A72 (tela dividida) | `ui.rs:764-830` rótulos nos cantos com fundo escuro; teste só estrutural; confirmação visual só E8 |
| B8 perfil em branco | **RESOLVIDO** | E1 (unitária) | A46 (filtros Low/Med/High) | `perfil_de_config` executado nos 4 perfis, nunca vazio; padrão `nvidia-20-30` (`ui.rs:115-126`) |
| B9 "centralize o rosto" ~100% | **RESOLVIDO (histerese)** | E1 | A44 (`distanceBuffer = 15`) | histerese executada (entra > 60 px, sai < 48 px); v06 0/495 (0%); **limiar 60 px vs 15 dele = E8** |
| B10 "rosto pequeno" no v05 | **RESOLVIDO** | E1 | A43 (olho aberto 90°/85°) | regra `bruto && !corrigiu` (`correcao.rs:2164`); < 0,5 px conta como corrigido (`:2382`); warp v05 aviso 24/500 (4,8%); overlay v03 100% → 7,2% |
| B11 pouca luz em vídeo normal | **FECHADO POR DOCUMENTAÇÃO** | E1 | **A38** (regra dele) | regra idêntica à dele (média < 0,5, 5 s iniciais, só aviso); luminância medida: 6/7 vídeos < 0,5 |
| B12 tecla E / checkbox G na contagem | **RESOLVIDO** | E1+E2 | A73 (ele esconde o botão) | teste renomeado `b12_e_botao_e_g_bloqueados_na_contagem` (`tests/buracos_fase3.rs:1004`); G bloqueado por decisão do Silvio ~21:05; clique real só E8 |
| B13 mensagem câmera virtual | **RESOLVIDO** | E1 | A23 (UnityCam DirectShow) | `CameraVirtual::abrir` falha de verdade no Linux com `modprobe v4l2loopback` (`camera_virtual.rs:365`); câmera ao vivo só E8 (B15) |
| B14 troca de câmera 0–3 | **SÓ E8** | E8 | A56 | sem `/dev/video*` (verificado nesta auditoria); `Camera::listar()` vazio (`webcam.rs:297`) |
| B15 câmera virtual ao vivo | **SÓ E8** | E8 | A23/A24 (UnityCam → Zoom/Teams) | sem `/dev/video0`; teste só afirma a ausência |
| B16 fechar pelo X / diálogo | **SÓ E8** | E8 | A72 (telas) | sem DISPLAY/janela aqui; teste só afirma a ausência |
| B17 webcam/Windows/GPU | **SÓ E8** | E8 | A16 (sem verificação de GPU), A17 (Win 10/11) | Linux, sem webcam/GPU; teste só afirma a ausência |
| B18 tecla M sem modelo | **RESOLVIDO** | E1+E2 | — (modelo pessoal é nosso; dele: A9, modelos no pacote) | aviso "Meu modelo não encontrado…" (`ui.rs:673`); correção aplica sem o modelo (30 quadros v02); arranque sem `warp.onnx` não exercitável aqui |

### Contagens finais

| Estado | Buracos | Números |
|---|---|---|
| RESOLVIDO com execução comportamental (E1) | B1, B3, B8, B9, B10, B13 | 6 |
| RESOLVIDO com execução mista (E1+E2) | B2, B5, B12, B18 | 4 |
| RESOLVIDO com prova só estrutural (E2 — só código) | B6, B7 | 2 |
| FECHADO POR DOCUMENTAÇÃO (regra dele) | B11 | 1 |
| PARCIAL | B4 | 1 |
| SÓ E8 | B14, B15, B16, B17 | 4 |
| **Total** | | **18** |

**Total resolvido (qualquer prova de execução): 12. + 1 fechado por documentação = 13.
Parcial: 1. Só E8: 4. Aberto sem nada: 0.**

## 2. Por buraco — evidência de execução

### B1 — QUEBRA — `--duas-janelas` trava o programa → RESOLVIDO (E1)

- **O que o dele faz (A2):** uma só cena (`Main Scene.unity`), janela única — não existe modo
  de duas janelas no programa dele. O buraco era só nosso (modo legado do Python).
- **Execução:** `b1_duas_janelas_e_erro_explicito` (`tests/buracos_fase3.rs:208`) — o parser
  devolve erro e **o binário** com `--duas-janelas` sai com **código 2** e a mensagem
  `--duas-janelas nao existe (B1)`; `--help` diz o mesmo. `b1_binario_trabalha_sem_travar_no_video`
  (`:305`) — o binário correu o v04 com `--max-quadros 60` e saiu com **código 0**.
  `b1_detector_uma_thread_so_estrutural` (`:260`) — o detector é criado uma só vez dentro de
  `executar_loop`, corrido na thread única `"loop"` (`main.rs:1424,1515`); não há `Arc<Detector>`.
- **Código:** `src/cli.rs:9` ("NÃO EXISTE `--duas-janelas`"), `:198-200` (erro do parser).

### B2 — QUEBRA — teclas revertidas pela janela → RESOLVIDO (E1+E2)

- **O que o dele faz (A40, A61):** estados Semi/No/Full (`CameraEyeContact`); tecla R grava.
  O dele não tem o mecanismo Python de `aplicar_ui` a desfazer teclas — a pergunta é se a tecla
  fica, e no Rust fica.
- **Execução (E1, parte comportamental):** `b2_desejo_ui_unica_fonte_de_verdade`
  (`tests/buracos_fase3.rs:366`) executa a fusão do `DesejoUi`: modo Overlay e força 0,42
  sobrevivem ao `escrever_persistente`; pedidos `calibrar`/`gravar` não se perdem; o desejo
  inicial nasce do config. O loop lê o desejo **uma vez por quadro** (`main.rs:1136`
  `ler_desejo`, 2 ocorrências contadas no teste).
- **Execução (E2, parte estrutural):** o mesmo teste afirma por `include_str!` que `main.rs`
  não contém `tratar_teclas` nem `egui::Key`, que `tratar_teclas` vive só em `ui.rs:594`,
  e que as 22 teclas (G V I D X N E T B A H O L M C K S + − R Q Esc) estão mapeadas.
- **Honestidade:** a tecla premida numa janela real, ao vivo, **não** foi executada aqui
  (sem DISPLAY) — confirmação ao vivo só E8.

### B3 — DEGRADA — contagem 5:00 salta segundos ao religar → RESOLVIDO (E1)

- **O que o dele faz (A73):** `countdownTime = 300`, `CountdownCouroutine` mostra MM:SS,
  esconde o `cameraEyeContactButton`, e no zero chama `CameraEyeContact(1)` = No.
  Iniciada no `Setup` e no fim do `SpawnLens`. Diferença nossa (mantida, comportamento do
  Python): a nossa contagem **pausa** com o contato desligado; a dele corre desde o arranque.
- **Execução:** `dt` travado a 0,1 s nos 3 sítios (`main.rs:120` `DT_TETO_S`, `main.rs:1113`,
  `contato.rs:507`, `correcao.rs:1833`). `b3_dt_com_teto_na_maquina` (`:409`) e
  `b3_religar_com_dt_grande_nao_salta_no_corrigir` (`:447`): `dt = 5,0` e `dt = 90,0` avançam
  a contagem exatamente **0,1 s** cada. Fix C1 (`src/contato.rs:521-524`): o decremento só
  corre com `estado != EstadoContato::Nao` — `b3_contagem_com_contato_desligado_medicao`
  (`:468`) mede **0,00 s** em 5 s de parede com o contato desligado (era 5,00 s) e 5,00 s
  com o contato ligado. Os 3 testes passam na corrida 56/56.
- **Honestidade:** o corte dos 300 s em parede real não foi esperado (mesmo método do Python:
  verificado com contagem acelerada); confirmação ao vivo só E8.

### B4 — DEGRADA — p90 com a janela acima de 33 ms → PARCIAL (E1 sem janela; p90 COM janela só E8)

- **O que o dele faz (A16):** sem verificação de GPU, motor CPU — não há número de p90 dele
  para comparar; a meta < 33 ms/quadro é nossa.
- **Execução (alocações):** `b4_alocacoes_por_quadro_medidas` (`tests/buracos_fase3.rs:509`,
  método corrigido na C1 — delta em regime estacionário, 2 janelas): 60 quadros overlay no
  v02, landmarks reais — **39.400 alocações (656,7/quadro), 73.463.616 B brutos
  (1.224.394 B/quadro), líquido janela1 0 B, janela2 0 B** — sem fuga. Sítios quantificados:
  clone do quadro 640×480×3 = 921.600 B/quadro em cada `corrigir`; clone de `MapaFluxo`
  73.728 B (`correcao.rs:2283`, só com `meu_modelo.onnx`, que não existe); `VecDeque::new()`
  por chamada de morfologia (`correcao.rs:553`); `Vec`s de `cor_pele` (`correcao.rs:691`);
  ~10 `Vec` por olho por quadro em `overlay.rs`. `b4_overlay_hotspot_tempo` (`:586`):
  overlay custa só ~0,9 ms/quadro a mais que o geométrico no `corrigir` (1,26 vs 0,38 ms).
- **Execução (bateria no binário a213c4e3, 28/28 rc=0, `RELATORIO_OVERLAY_PERFIL_V06.md`):**
  médias warp-puro **17,2** / warp **17,3** / geométrico **15,3** / overlay **14,5** ms;
  p90 médios 24,2 / 24,9 / 21,6 / 21,7 ms; **0/7 acima de 33 ms no p90 em todos os modos**
  (v06 warp 23,9/35,8 → **19,3/29,8** após o resize separável — ver §4). RSS 160,1–166,0 MiB.
- **O que falta (PARCIAL):** nenhuma alocação do caminho quente foi eliminada — a decisão
  da Fase 2 mantém-se ("medir, não eliminar antes de medir") e depende do **p90 COM janela**,
  que só existe no E8 (sem janela neste servidor). O B4 continua parcial por isso.

### B5 — DEGRADA — troca de fonte que falha retenta a cada quadro (e a janela mente) → RESOLVIDO (E1+E2)

- **O que o dele faz (A56):** `OnCameraChanged` reinicia o MediaPipe — a troca de câmera é
  um evento, não um retry por quadro.
- **Execução (E1):** `b5_fonte_que_falha_nao_retenta_e_sai_limpo` (`tests/buracos_fase3.rs:692`)
  corre **o binário** com vídeo inexistente: tenta 1× (pedida) + 1× (webcam de reserva) e
  **sai rápido, código 1**, `"Nao consegui abrir nenhuma fonte de video"`, **0** ocorrências
  de `"nao consegui trocar a fonte"` (o Python registava 12× em ~12 quadros).
- **Execução (E2):** `b5_troca_so_a_pedido_e_rotulo_e_a_fonte_real_estrutural` (`:727`) afirma
  por `include_str!` que a troca só dispara por `pedidos.trocar_fonte` (`main.rs:784`),
  que a falha guarda o aviso e mantém a atual, e que o rótulo é a fonte real via
  `definir_fonte_real` (`main.rs:1271`).
- **Honestidade:** a troca com webcam real a falhar (o caso exato do Python) só E8 — aqui só
  há o caminho de arquivo inválido.

### B6 — DEGRADA — botão Câmera em modo arquivo reinicia o vídeo → RESOLVIDO (E2 — só código)

- **O que o dele faz (A67):** botões de câmera listados como [N] para a v0.8 — o dele tem
  botões de câmera; em modo arquivo eles não fazem sentido.
- **Código:** `src/ui.rs:1098` `.add_enabled(!em_arquivo, egui::Button::new(format!("Câmera {i}")))`
  e `src/main.rs:834` (o loop retorna antes de trocar quando a fonte pedida já é a atual).
- **Execução (E2 — só código, honestidade):** `b6_botoes_de_camera_desabilitados_em_modo_arquivo`
  (`tests/buracos_fase3.rs:749`) é **puramente estrutural** — só afirma que as strings acima
  existem em `ui.rs`/`main.rs`. O teste correu e passou na 56/56, mas **nenhum clique foi
  executado**, nem o botão desabilitado foi visto numa janela real. **Clique real só E8.**

### B7 — COSMÉTICO — rótulos "real"/"efeito" cobertos pelo texto de estado → RESOLVIDO (E2 — só código)

- **O que o dele faz (A72):** tela dividida é um recurso dele (paridade).
- **Código:** `src/ui.rs:764` `desenhar_previa` — rótulos `("real", LEFT_TOP)` /
  `("efeito", RIGHT_TOP)` com fundo escuro (`Color32::from_black_alpha(140)`,
  `p.rect_filled(fundo_rect, 2.0, fundo)`); o texto de estado vive na secção `Estado`
  do painel (`egui::CollapsingHeader::new("Estado")`), nunca por cima da prévia;
  `compor_previa` no `main.rs` não desenha texto.
- **Execução (E2 — só código, honestidade):** `b7_rotulos_real_efeito_sem_sobreposicao`
  (`tests/buracos_fase3.rs:766`) é **puramente estrutural** (`include_str!`). Não há
  captura de tela (sem DISPLAY) — a prova visual de que os rótulos aparecem e não são
  cobertos **só existe com a janela aberta, no E8**.

### B8 — COSMÉTICO — menu de perfil em branco na abertura → RESOLVIDO (E1 unitária)

- **O que o dele faz (A46):** filtros Low 2 MP / Medium 3 MP / High 4 MP; o nosso "perfil de
  alcance" mapeia os ângulos dele (A34/A42: ±20°/±18°).
- **Execução (E1):** `b8_perfil_ativo_na_abertura_nunca_em_branco`
  (`tests/buracos_fase3.rs:789`) **executa** `ui::perfil_de_config` para o config padrão
  (`"nvidia-20-30"`) e para cada um dos 4 `PERFIS` com os seus ângulos — nunca devolve
  vazio. Código: `src/ui.rs:115-126` (padrão `nvidia-20-30`).
- **Honestidade:** ver o menu aberto com o perfil ativo numa janela real só E8.

### B9 — COSMÉTICO — "centralize o rosto" ligado em ~100% dos quadros → RESOLVIDO, histerese (E1); limiar = E8

- **O que o dele faz (A44):** centro = landmark 195 vs centro do quadro, `distanceBuffer = 15`.
  **O nosso usa 60 px a 640** (`Config::default().centro_limite_px`, `correcao.rs:1842`) —
  valor calibrado nosso, não o 15 dele. A diferença de limiar é uma decisão pendente (C1 §6
  item 4: aceitar os 60 px como equivalente final, ou alinhar? Só o E8 fecha).
- **Execução (E1):** `b9_histerese_entra_acima_sai_abaixo_de_80` (`tests/buracos_fase3.rs:899`)
  executa o `Corretor` real: entra > 60 px, fica entre 48–60 px, sai < 48 px
  (`CENTRO_SAIDA_FRACAO = 0.8`, `correcao.rs:100,1845`); reentra só > 60 px.
  `b9_centralize_o_rosto_taxa_nos_7_videos` (`:858`) mede nos dumps da Fase 1 (modo
  geométrico): v01 4/4 100% (141 px médios); v02 396/396 100% (102 px); v03 270/293 92,2%
  (77 px); v04 277/277 100% (130 px); v05 500/500 100% (72 px); **v06 0/495 0,0% (19 px)**;
  v07 500/500 100% (114 px). O v06 (centrado) fica calado; os outros são vídeos
  enquadrados fora do centro — o aviso continua a disparar neles, como no Python.
- **Veredicto:** o fix era a histerese (não tremeluzir), não o limiar — resolvido. O limiar
  em si (60 vs 15 dele) fica para o E8.

### B10 — COSMÉTICO — "rosto pequeno" em 100% do v05 enquanto o warp corrige 100% → RESOLVIDO (E1)

- **O que o dele faz (A43):** olho aberto por `Quaternion.Angle − 80` (fecha > 90°, reabre
  < 85°) — a métrica dele de olho aberto; o aviso de "rosto pequeno" é a nossa proteção de
  distância (`olho_min_px` 18), portada com a regra "só vale quando a correção falha".
- **Execução (E1):** regra `rosto_pequeno = bruto && !corrigiu_neste_quadro`
  (`src/correcao.rs:2164`). `b10_rosto_pequeno_so_sem_correcao`
  (`tests/buracos_fase3.rs:932`, 500 quadros v05, landmarks reais): bruto 500/500 (100%),
  corrigidos **476/500 (95,2%)**, aviso **24/500 (4,8%)** — era 100% no Python. Invariante
  "o aviso nunca dispara num quadro corrigido": **0 violações**. `b10_warp_sessao_real_e_rosto_pequeno_v05`
  (`tests/buracos_fase3_warp.rs:137`, sessão warp real provada pelo xadrez de 1 px): os
  mesmos 476/500 e 24/500. Decisão C1 (`correcao.rs:2374-2382`): deslocamento < 0,5 px conta
  como corrigido (`return true`) — antes o geométrico marcava 241/500 (48,2%).
- **Execução (bateria pós-`overlay_perfil` ON):** aviso "rosto pequeno" em overlay no v03
  caiu de **100,0% para 7,2%** (igual ao warp, 7,2%) — porque agora se corrige em 92,8%
  dos quadros (ver §4).

### B11 — COSMÉTICO — aviso de pouca luz dispara em vídeo normal → FECHADO POR DOCUMENTAÇÃO (regra dele, A38)

- **O que o dele faz (A38, exato):** `autoBrightness` = **aviso de pouca luz**
  (média (r+g+b)/3 < 0,5, só nos 5 s iniciais); **não ajusta brilho**.
- **Execução (E1):** o Rust faz exatamente o mesmo: `luz_media` = média de (r+g+b)/3
  (`src/overlay.rs:343`), limiar 0,5 (`src/correcao.rs:1893`, reavaliado 1×/s nos 5 s
  iniciais). `b11_regra_dele_dispara_a_040_em_video_normal` (`tests/buracos_fase3.rs:977`)
  mede a luminância com ffmpeg (20 amostras, 160×90): v01 0,434, v02 0,410, v03 0,496,
  v04 0,399, v05 0,646, v06 0,192, v07 0,287 — **6 dos 7 vídeos normais abaixo de 0,5**,
  por isso o aviso dispara em vídeo interno normal, **como no programa dele**.
- **Veredicto:** não é buraco — é a regra dele, portada fielmente. Fechado por documentação.
  (E o `brilho_auto` continua só aviso, sem ajustar — decisão do Silvio ~03:39, "sempre
  seguir o dele".)

### B12 — COSMÉTICO — tecla E cicla o estado durante a contagem → RESOLVIDO (E1+E2; clique real só E8)

- **O que o dele faz (A73):** durante a contagem ele **esconde** o `cameraEyeContactButton`.
  O nosso desabilita o botão — e, por decisão do Silvio ~21:05 ("Se não é importante isso aí,
  retira"), agora bloqueia também o checkbox G e a tecla G. O nosso é mais estrito que o dele
  (dele: esconde o botão; nosso: botão + E + G + checkbox G bloqueados).
- **Execução (E1, lógica executada):** teste renomeado
  `b12_e_botao_e_g_bloqueados_na_contagem` (`tests/buracos_fase3.rs:1004`) — executa a
  `AppContatoVisual` real: sem contagem `em_contagem()` é falso; com 299,0 s restantes é
  verdadeiro; com 0,0 s é falso; com corte é falso. A contagem vem da `MaquinaContato` real
  (`main.rs: "app.atualizar_contagem(contagem, self.corte_aplicado);"`, `if self.maquina.contagem_ativa`).
- **Execução (E2, estrutural):** o mesmo teste afirma por `include_str!` que o botão usa
  `add_enabled(!contando, ...)` (`ui.rs:987`), o checkbox G usa
  `.add_enabled(!contando, egui::Checkbox::new(&mut ligado, "Contato ligado (G)"))`
  (`ui.rs:971`), as teclas E e G têm `if !self.em_contagem()` (`ui.rs:635` G, `:707` E),
  e que **nenhuma menção ao comportamento antigo** ("continua a funcionar") resta no código.
- **Código:** `src/ui.rs:535` `em_contagem()`, `:635` guarda da tecla G
  ("B12: bloqueada durante a contagem, como o checkbox — decisão do Silvio ~21:05"),
  `:707` guarda da tecla E, `:968-971` checkbox G, `:987` botão de estado.
- **Honestidade:** o teste passou na corrida 56/56, mas **o clique real no checkbox com a
  janela aberta não foi executado** (sem UI neste servidor —
  `RELATORIO_OVERLAY_PERFIL_V06.md` §Não testado: "O clique real no checkbox (não há UI
  nesta frente)"). Confirmação do clique ao vivo só E8.

### B13 — COSMÉTICO — mensagem da câmera virtual engana no Linux → RESOLVIDO (E1)

- **O que o dele faz (A23):** câmera virtual = filtro DirectShow "UnityCam" (Windows).
  No Linux não há equivalente — a mensagem tem de dizer o estado real da plataforma.
- **Execução (E1):** `b13_mensagem_da_camera_virtual_e_o_estado_real`
  (`tests/buracos_fase3.rs:1045`) **executa** `CameraVirtual::abrir` de verdade no Linux:
  falha com orientação `modprobe v4l2loopback` (`src/camera_virtual.rs:365`) e **nunca**
  "Instale o OBS Studio"; `mensagem_estado()` (`camera_virtual.rs:279`) de uma câmera
  desligada diz "indisponível … só a prévia" e nunca afirma que está ativa. Enviar numa
  desligada é no-op.
- **Honestidade:** a câmera virtual ao vivo (Zoom/Teams a receber quadros) é o B15 — só E8.

### B14 — NÃO TESTÁVEL AQUI — troca de câmera 0–3 com webcam de verdade → SÓ E8

- **O que o dele faz (A56):** `OnCameraChanged` reinicia o MediaPipe; `UnityWebcam.dll` /
  `VideoCaptureLib.dll` enumeram as câmeras.
- **Execução (ausência):** **verificado nesta auditoria:** `ls /dev/video*` → "No such file
  or directory". `Camera::listar()` vazio (`src/webcam.rs:297`). Teste
  `b14_troca_de_camera_so_e8_sem_webcam_aqui` (`tests/buracos_fase3.rs:1087`) afirma a
  ausência dos pré-requisitos e documenta o que o E8 tem de verificar: cada botão Câmera
  0–3 abre o dispositivo certo; se falhar, mantém a atual e avisa **uma vez**; o rótulo
  "Câmera atual" acompanha a câmera real.

### B15 — NÃO TESTÁVEL AQUI — câmera virtual ao vivo (OBS/UnityCapture) → SÓ E8

- **O que o dele faz (A23/A24):** UnityCam DirectShow → Zoom/Teams/Meet. O nosso usa OBS
  Virtual Camera (equivalente, per A-índice).
- **Execução (ausência):** sem `/dev/video0` (verificado nesta auditoria); o `pyvirtualcam`
  não tem para onde enviar. Teste `b15_camera_virtual_ao_vivo_so_e8`
  (`tests/buracos_fase3.rs:1104`) afirma a ausência. O E8 tem de verificar: o Zoom/Teams
  recebe os quadros com o efeito; trocar backend/nome na janela reabre a virtual sem travar.

### B16 — NÃO TESTÁVEL AQUI — fechar a janela pelo X e o diálogo "Abrir arquivo de vídeo..." → SÓ E8

- **O que o dele faz (A72):** 6 telas listadas; o diálogo de arquivo é nosso (modo arquivo
  de vídeo — recurso nosso, não dele).
- **Execução (ausência):** sem DISPLAY/janela aqui (o `run_native` cai para o caminho sem-UI,
  provado em 5 corridas na M3). Teste `b16_fechar_pelo_x_e_dialogo_so_e8`
  (`tests/buracos_fase3.rs:1112`) afirma a ausência. O E8 tem de verificar: fechar pelo X
  encerra sem travar; o diálogo abre o vídeo escolhido e troca a fonte. (O botão "Sair (Q)"
  e as teclas Q/Esc foram testadas no Python — saem em 0,05 s — e o X usa o mesmo
  `pedir("sair")` no Rust.)

### B17 — NÃO TESTÁVEL AQUI — tudo que precisa de webcam real / Windows / GPU → SÓ E8

- **O que o dele faz (A16, A17):** **não há verificação de hardware/GPU no código dele** —
  a trava RTX é bloqueio, não necessidade técnica; requisitos: Windows 64-bit, Win 11
  recomendado, webcam 720p+ — o PC do Tony atende tudo.
- **Execução (ausência):** Linux, sem webcam, sem GPU, sem Windows. Teste
  `b17_tudo_o_que_precisa_de_webcam_windows_gpu_so_e8` (`tests/buracos_fase3.rs:1126`)
  afirma a ausência. O E8 tem de verificar: latência e p90 reais no Xeon do Tony, gravação
  1920 por padrão, calibração com pessoa real, oclusão real, olhar para baixo + expandir,
  piscadas, e a confirmação no Windows de B1 (o travamento do `--duas-janelas` era
  Linux/Xvfb ou geral — no Rust o modo nem existe, por isso o B1 está resolvido por
  construção; o que o E8 confirma é o resto).

### B18 — COSMÉTICO — tecla M (meu modelo) sem retorno quando o modelo não existe → RESOLVIDO (E1+E2)

- **O que o dele faz:** nada equivalente — o "meu modelo" é nosso; **os modelos dele VÊM
  DENTRO do pacote** (A9: 3 MediaPipe TFLite, 3,7 MB). O buraco é só nosso (o Python calava).
- **Execução (E2):** `b18_tecla_m_avisa_quando_nao_ha_modelo`
  (`tests/buracos_fase3.rs:1140`) afirma que `modelos/meu_modelo.onnx` não existe (local
  nem fallback) e que `ui.rs` contém o aviso. Código: `src/ui.rs:673`
  `"Meu modelo não encontrado — a tecla M não muda nada (B18)."`; `src/main.rs` contém
  `"AVISO (B18): o modelo do warp (modelos/warp.onnx) nao foi"` (queda para o geométrico).
- **Execução (E1):** o mesmo teste executa o `Corretor` real em warp, 30 quadros do v02
  com landmarks reais — a correção **aplica** sem o modelo pessoal (sessão `None`, reserva
  geométrica).
- **Honestidade:** o caminho de arranque sem `warp.onnx` **não é exercitável aqui** porque
  o `warp.onnx` existe (fallback teste-02) — só o aviso da tecla M foi executado; apagar o
  modelo para testar a queda não foi feito (não se apaga).

## 3. Achados transversais que tocam os buracos (execução no binário a213c4e3)

### 3.1 Queda de deteção — RESOLVIDA (E1, `RELATORIO_DETECCAO_FIX.md`)

- Achado C1 §3.4: o programa completo detetava menos que a prova da Fase 1
  (v03 10% vs 60%, v05 81% vs 100%, v07 28% vs 100%).
- Experimento dedicado (`tests/exp_deteccao.rs`, 6 variantes, v07/v03/v05/v02):
  V1 (só a resolução nativa) restaura a deteção — v07 26,6% → 100,0%, v03 8,6% → 62,1%,
  v05 81,8% → 100,0%; V2 (só timestamps) idêntico ao V0 — hipótese refutada; V3 (só
  cadência) não ajuda — hipótese refutada. Causa: o resize 960×540 → 640×480 esmagava o
  rosto na horizontal (v07: largura ×1,19, altura ×0,5).
- Fix (`src/tipos.rs:27` `escalar_pontos`, `src/main.rs:934-938`): deteção no quadro
  **nativo**, landmarks escalados para o quadro de trabalho. Custo: ~0–1,5 ms/quadro.
- Antes/depois no binário real (warp): v07 27,6% → **99,8%** (499/500), v03 9,0% →
  **63,9%** (312/488), v05 81,2% → **99,8%** (499/500), v02 99,7% (igual).
- Bateria completa pós-fix (28/28): deteção **1,4 / 99,7 / 63,9 / 99,6 / 99,8 / 99,8 / 99,8%**
  (v03 +3,9 pp vs o dump Python — explicado pelo hold de 19 quadros, não é deteção a mais).

### 3.2 p90 do v06 — RESOLVIDO (E1, `RELATORIO_OVERLAY_PERFIL_V06.md`)

- Causa: o resize bilinear escalar f64 960×540 → 640×480 custava **~13,9 ms em todos os
  quadros (54% do total no v06 warp)**.
- Fix (`src/main.rs:379` `redimensionar_rgb`): resize bilinear **separável** (mesma conta
  por píxel, índices/pesos pré-calculados por coluna/linha): 13,67 → **7,57 ms**, saída
  **byte a byte igual (0 de 921.600 bytes diferem)**.
- Bateria completa no binário novo (28/28 rc=0): v06 warp **23,9/35,8 → 19,3/29,8 ms**;
  p90 0/7 acima de 33 ms em todos os modos; deteção idêntica; 0 trocas automáticas;
  0 linhas "Lento".

### 3.3 `overlay_perfil` ON por defeito — aplicado (E1, mesmo relatório)

- `src/config.rs:267` (`overlay_perfil: true`) + `config.json:59` (os dois tinham de mudar —
  `Config::carregar()` substitui o defeito pelo ficheiro inteiro). Portão mantido em
  `src/correcao.rs:2123`.
- Correção do overlay (teste `correcao_bateria_overlay`, estado fresco): v03 0,0% →
  **92,8% (272/293)**, v06 62,8% → **97,0% (480/495)**, v07 2,6% → **99,6% (498/500)** —
  igual ao warp; nenhum vídeo piorou. Plano B continua a agir de perfil (decisão do Silvio
  ~23:31 — nada se retira).

### 3.4 Correção % por modo (bateria, estado fresco, contato forçado)

| Vídeo | warp | geométrico | overlay | Python v1.2 warp | Python v1.2 overlay |
|---|---|---|---|---|---|
| v02 | 100,0% | 100,0% | 100,0% | 100,0% | 67,3% |
| v03 | 92,8% | 92,8% | 92,8% | 0,0% | 0,0% |
| v04 | 94,6% | 94,6% | 90,6% | 95,3% | 82,3% |
| v05 | 95,2% | 95,2% | 96,8% | 90,6% | 67,2% |
| v06 | 100,0% | 100,0% | 97,0% | 86,7% | 54,0% |
| v07 | 100,0% | 100,0% | 99,6% | 0,0% | 0,0% |

(O overlay do Rust sai mais alto que o do Python nos vídeos bons por diferença de método:
o Rust conta "aplicou neste quadro" com contato forçado; o Python contava "força > 0,05"
com o ciclo aleatório de contato/pausa. O warp é comparável nos dois.)

## 4. O pagamento — fora por desenho, não é falta

O nosso programa **não tem pagamento** — por desenho, não por buraco. O dele tem (A18:
trial 13 dias $0, $6/mês, $60 vitalício; A65: o portão é a troca de telas, só a tela 5
liga o núcleo; A70: o `SpawnLens` só começa após o portão). O nosso nasceu sem camada de
pagamento (nada para remover) e o mapa A65/A66 diz o que **não** construir. Nenhum dos
B1–B18 é sobre pagamento; nenhum item de paridade de pagamento está em falta no Rust.

## 5. Não testado e motivo (nesta auditoria)

- **O binário Rust por mim:** não corri o binário (ordem — contenção com as outras frentes);
  os números de execução são os dos relatórios citados, sobre o mesmo binário/md5
  (verificado no disco: `a213c4e3274c8bccb0afd48dc6b19b49`, 36.239.008 B). O coordenador faz
  um spot-check independente do binário.
- **`AICONTACT.exe`:** não executado aqui (Windows/Unity, não corre neste Linux; o uso dele
  passa pelo PayPal). O lado dele é verificado pelos mapas A1–A75 (75 itens, 0 desconhecidos).
- **Teclas/cliques ao vivo com janela real (B2, B6, B7, B8, B12):** sem DISPLAY/janela neste
  servidor — só E8. Os testes correspondentes passaram (56/56), mas B6/B7 são só estruturais.
- **p90 COM janela (B4):** sem janela aqui — só E8.
- **B14–B17:** só E8 (pré-requisitos ausentes, verificados: sem `/dev/video*`, sem DISPLAY,
  sem Windows/GPU).
- **Arranque sem `warp.onnx` (B18):** não exercitável sem apagar o modelo — não apagado.
- **Corte da contagem de 300 s em parede real (B3):** verificado com contagem acelerada,
  como no Python; o corte real de 5:00 só E8.

## 6. Problemas

1. **B6 e B7 só têm prova estrutural.** Os testes passaram, mas afirmam texto de código —
  nenhum comportamento foi executado. São os dois buracos com a prova mais fraca desta
  auditoria; a confirmação real é visual/ao vivo, só no E8.
2. **B4 continua parcial por decisão, não por falta de medição.** As alocações estão
  quantificadas (656,7/quadro, líquido 0) e a bateria sem janela passa tudo (0/7 > 33 ms
  no p90), mas as eliminações esperam pelo p90 COM janela do E8.
3. **B9 tem um limiar em aberto.** A histerese está resolvida e medida; o limiar em si
  (60 px nosso vs 15 dele, A44) não está decidido — ver §7 item 2.
4. **B12: o clique real no checkbox nunca foi executado.** A lógica da trava foi executada
  em teste e o código bloqueia os 4 caminhos (botão, checkbox G, tecla E, tecla G), mas
  ninguém clicou no checkbox com a janela aberta.

## 7. Decisão necessária

1. **B4 — eliminações de alocações (M2 §5 fix 2):** continuam por decidir, à espera do p90
   COM janela (E8). Sem janela o binário está a 14,5–17,3 ms/quadro. Não eliminar antes de
   medir.
2. **B9 — `distanceBuffer`:** aceitar já os nossos 60 px calibrados como equivalente final
   do 15 dele (A44), ou alinhar para o valor dele? Só o E8 fecha (medir com pessoa
   enquadrada normalmente no PC do Tony).
3. **E8 — confirmações ao vivo:** B6 (clique nos botões de câmera em modo arquivo),
   B7 (rótulos "real"/"efeito" visíveis na tela dividida), B12 (clique no checkbox G
   durante a contagem — deve estar bloqueado), B2 (teclas ao vivo), B14–B17 (tudo o que
   precisa de webcam/Windows/virtual camera/X).
4. **Nada mais a decidir nesta frente** — 12 resolvidos com prova de execução + 1 fechado
   por documentação + 1 parcial (B4, por decisão) + 4 só E8 = 18. O que falta é só o E8
   (PC do Tony).
