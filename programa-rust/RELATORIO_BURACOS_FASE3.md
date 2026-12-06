# RELATÓRIO — FASE 3, FRENTE M2: FECHAR B1–B18 COM TESTE CADA UM

- **Data:** 2026-12-05 ~23:15 UTC (verificação concluída ~23:10)
- **Âmbito:** programa Rust em `contato-visual/` (Fase 2 fechada ~19:46); buracos B1–B18 definidos em `teste-02/indicadores/BURACOS_V12.md` (Python v1.2)
- **Regra da frente cumprida:** NENHUM `src/*.rs` editado por mim — os fixes de código vão para a frente de consolidação na lista do §5. Testes só em ficheiros novos meus: `tests/buracos_fase3.rs` (1 067 linhas, 25 testes) e `tests/buracos_fase3_warp.rs` (238 linhas, 1 teste). `tests/unidades.rs` (outra frente) não foi tocado. Só leitura em `teste-02/` e `poc/`.
- **Como correr:** `cargo test --release --test buracos_fase3 -- --test-threads=1` e `cargo test --release --test buracos_fase3_warp -- --test-threads=1` (builds com `CARGO_BUILD_JOBS=1`; o contador de alocações do B4 é do processo — `--test-threads=1` é obrigatório).

## 0. Feito

- 26 testes escritos e **26/26 A PASSAR** na última corrida completa (~23:10): 25 no ficheiro principal (14,1 s) + 1 no ficheiro warp (3,7 s).
- Cada buraco B1–B18 verificado por leitura do código + teste (ou, para B14–B17, por prova da ausência dos pré-requisitos) — ver §2.
- 3 divergências reais encontradas e registadas com fix (§5): B3 (a contagem avança com o contato desligado), B4 (alocações quantificadas), B10-modo-geométrico (limiar de 0,5 px dispara o aviso em 48,2% do v05 — não é o bug do B10, é um seguimento).
- 1 ressalva para decisão do Silvio (B12: a checkbox G continua a funcionar durante a contagem).

## 1. Testado, com números

### Resumo por buraco

| Buraco | Estado final | Evidência principal | Teste |
|---|---|---|---|
| B1 duas-janelas trava | **RESOLVIDO** | `src/cli.rs:9,68,184-190`; `src/main.rs:1424,1489,1515` | `b1_duas_janelas_e_erro_e_detector_uma_thread` |
| B2 teclas revertidas | **RESOLVIDO** | `src/ui.rs:548,594`; `src/main.rs:1097` | `b2_desejo_ui_unica_fonte_e_teclas_so_na_ui` |
| B3 contagem salta segundos | **RESOLVIDO o salto / DIVERGÊNCIA** | `src/main.rs:120,1077`; `src/contato.rs:506-516`; `src/correcao.rs:1833` | `b3_dt_grande_avanca_so_0_1s`; `b3_contagem_com_contato_desligado_medicao` |
| B4 p90 acima de 33 ms | **PARCIAL** (quantificado; decisão pela medição M1) | `src/correcao.rs:2283,553,691`; `src/overlay.rs` | `b4_alocacoes_por_quadro_overlay` |
| B5 troca de fonte falha/mente | **RESOLVIDO** | `src/main.rs:833-834,1271` | `b5_fonte_que_falha_nao_retenta_e_rotulo_e_real` |
| B6 botão Câmara em modo arquivo | **RESOLVIDO** | `src/ui.rs:1075`; `src/main.rs:834` | `b6_botoes_camera_desabilitados_em_arquivo` |
| B7 rótulos cobertos | **RESOLVIDO** | `src/ui.rs:desenhar_previa` (cantos + fundo escuro) | `b7_rotulos_real_efeito_nao_cobertos_pelo_estado` |
| B8 perfil em branco | **RESOLVIDO** | `src/ui.rs:111` | `b8_perfil_ativo_na_abertura_nunca_vazio` |
| B9 "centralize o rosto" ~100% | **RESOLVIDO** | `src/correcao.rs:100,1842,1845` | `b9_histerese_centro` + `b9_taxas_nos_7_videos` |
| B10 "rosto pequeno" no v05 | **RESOLVIDO** | `src/correcao.rs:2164,1641,1651` | `b10_rosto_pequeno_so_sem_correcao` + `b10_warp_sessao_real_e_rosto_pequeno_v05` (ficheiro warp) |
| B11 pouca luz em vídeo normal | **FECHADO POR DOCUMENTAÇÃO** (regra dele) | `src/overlay.rs:343`; `src/correcao.rs:1893` | `b11_limiar_luz_0_5_e_medicao_videos` |
| B12 tecla E durante a contagem | **RESOLVIDO com ressalva** | `src/ui.rs:535,695,970`; `src/ui.rs:950-955` (ressalva) | `b12_e_e_botao_bloqueados_durante_contagem` |
| B13 mensagem câmara virtual | **RESOLVIDO** | `src/camera_virtual.rs:279` | `b13_mensagem_camera_virtual_linux_diz_estado_real` |
| B14 troca de câmara 0–3 | **SÓ E8** | `src/webcam.rs:297` (`listar()` vazio aqui) | `b14_so_e8_sem_webcam` |
| B15 câmara virtual ao vivo | **SÓ E8** | sem `/dev/video0` | `b15_so_e8_sem_video0` |
| B16 fechar pelo X / diálogo | **SÓ E8** | sem DISPLAY/janela aqui | `b16_so_e8_sem_janela` |
| B17 webcam/Windows/GPU | **SÓ E8** | Linux, sem webcam/GPU | `b17_so_e8` |
| B18 tecla M sem modelo | **RESOLVIDO** | `src/ui.rs:661`; `src/correcao.rs:1613` | `b18_tecla_m_avisa_sem_modelo` |

### Números

- **B1:** `--duas-janelas` → erro explícito, saída código 2. O detector é criado uma só vez dentro de `executar_loop` (`main.rs:1515`), corrido na thread única `"loop"` (`main.rs:1424`); não há `Arc<Detector>` no código. Binário correu o v04 com `--max-quadros 60` e saiu com código 0 ("Limite de 60 quadro(s) atingido", "Encerrado").
- **B2:** `DesejoUi` é a única fonte de verdade (`ui.rs:548` `ler_desejo`); as 22 teclas (G V I D X N E T B A H O L M C K S + − R Q Esc) só existem em `tratar_teclas` (`ui.rs:594`); `main.rs` não tem tratamento de teclas; o loop lê o desejo uma vez por quadro (`main.rs:1097`).
- **B3:** `dt` travado a 0,1 s nos 3 sítios (`main.rs:120` `DT_TETO_S`, `main.rs:1077`, `contato.rs:507`, `correcao.rs:1833`). Teste: `dt = 5,0` e `dt = 90,0` avançam a contagem exatamente 0,1 s cada. **Divergência medida:** com o contato DESLIGADO, 5 s de parede avançam 5,00 s na contagem (Python: ~0 s — lá o visor congelava, 299,019 → 299,011). Ver §5 fix 1.
- **B4:** 30 quadros overlay no v02, landmarks reais: **19 686 alocações (656,2/quadro), 36 888 440 B brutos (1 229 615 B/quadro), líquido 23 532 B** (sem fuga). Sítios quantificados: clone do quadro 640×480×3 = 921 600 B/quadro em cada `corrigir`; clone de `MapaFluxo` 73 728 B (3×64×96 f32, CAIXA 96×64) em `correcao.rs:2283` — **só quando existe sessão do modelo pessoal** (`sessao_redesenho.is_some()`); `meu_modelo.onnx` não existe em lado nenhum, por isso esse caminho nunca corre aqui; `VecDeque::new()` por chamada de morfologia (`correcao.rs:553`); `Vec`s de `cor_pele` (`correcao.rs:691`); ~10 `Vec` por olho por quadro em `overlay.rs`. Sem janela o binário corre os 7 vídeos a ~25,0 ms/quadro, todos < 33 ms (`RELATORIO_COMPILACAO.md`) — a decisão de eliminar alocações depende do p90 **com janela** da frente M1.
- **B5:** caminho de vídeo inválido → o binário sai rápido, código 1, "Nao consegui abrir nenhuma fonte de video", sem retentar; a troca de fonte só acontece em `pedidos.trocar_fonte` e `trocar_fonte` retorna logo se a fonte pedida já for a real (`main.rs:833-834`); o rótulo é a fonte real via `definir_fonte_real` (`main.rs:1271`).
- **B6:** botões de câmara com `add_enabled(!em_arquivo)` (`ui.rs:1075`); em modo arquivo o loop retorna antes de trocar (`main.rs:834`).
- **B7:** rótulos "real"/"efeito" desenhados nos cantos da prévia com fundo escuro (`desenhar_previa`); o texto de estado vive na secção Estado do painel, nunca por cima da prévia.
- **B8:** `perfil_de_config` nunca devolve vazio, predefinição `nvidia-20-30` (`ui.rs:111`); os 4 `PERFIS` são reconhecidos pelos ângulos.
- **B9:** histerese verificada por teste unitário (entra > 60 px, fica entre 48–60 px, sai < 48 px; landmark 195, limite 60 px a 640; `CENTRO_SAIDA_FRACAO` em `correcao.rs:100,1845`; `dist_centro` em `correcao.rs:1842`). Taxas medidas (modo geométrico, dumps Fase 1 reescalados para 640×480): v01 4/4 100%, dist média 141 px; v02 396/396 100%, 102 px; v03 270/293 92,2%, 77 px; v04 277/277 100%, 130 px; v05 500/500 100%, 72 px; v06 0/495 0,0%, 19 px; v07 500/500 100%, 114 px. Coincide com o BURACOS: o v06 (centrado) fica a 0% — os outros são vídeos fora do centro, por isso o aviso continua a disparar; o fix era a histerese, não o limiar.
- **B10:** regra `rosto_pequeno = bruto && !corrigiu_neste_quadro` (`correcao.rs:2164`). Invariante "o aviso nunca dispara num quadro corrigido": **0 violações nos dois modos**. Warp com sessão real no v05 (500 quadros): bruto 500/500 (100%), corrigidos 476/500 (95,2%), aviso 24/500 (**4,8%** — era 100% no Python). Geométrico no v05: bruto 500/500, corrigidos 259/500 (51,8%), aviso 241/500 (48,2%) — ver §3 (limiar de 0,5 px). A sessão warp real foi provada: num xadrez de 1 px a saída warp difere da saída geométrica (sem a sessão, as duas seriam byte-idênticas).
- **B11:** `luz_media` = média de (r+g+b)/3 (`overlay.rs:343`), limiar 0,5 (`correcao.rs:1893`). Luminância medida com ffmpeg (20 amostras, 160×90): v01 0,434, v02 0,410, v03 0,496, v04 0,399, v05 0,646, v06 0,192, v07 0,287 — 6 dos 7 vídeos normais abaixo de 0,5, por isso o aviso dispara em vídeo normal de interior, como no programa dele.
- **B12:** `em_contagem()` (`ui.rs:535`) trava o botão de estado (`ui.rs:970` `add_enabled(!contando)`) e a tecla E (`ui.rs:695` `if !self.em_contagem()`); a contagem vem da `MaquinaContato` real. **Ressalva:** a checkbox "Contato ligado (G)" (`ui.rs:950-955`) continua a funcionar durante a contagem (pausa-a, como no Python) — decisão do Silvio (§4).
- **B13:** no Linux, `CameraVirtual::abrir` falha com orientação que menciona `modprobe v4l2loopback`, NÃO "Instale o OBS Studio"; `mensagem_estado()` (`camera_virtual.rs:279`) de uma câmara desativada diz "indisponível … só a prévia" e nunca afirma que está ativa.
- **B18:** `meu_modelo.onnx` ausente cá e no caminho de reserva do teste-02; a tecla M põe o aviso "Meu modelo não encontrado — a tecla M não muda nada (B18)" (`ui.rs:661`); no arranque, se `warp.onnx` faltar, o programa recua para o geométrico com aviso B18 — esse caminho não é exercitável neste servidor porque `warp.onnx` existe aqui.

## 2. Não testado e motivo

- **B14, B15, B16, B17 — SÓ E8 (teste no PC do Tony).** Neste servidor: sem `/dev/video0`, `Camera::listar()` vazio (`src/webcam.rs:297`), Linux (não Windows), sem DISPLAY, sem webcam, sem GPU. Os testes `b14_so_e8_sem_webcam`, `b15_so_e8_sem_video0`, `b16_so_e8_sem_janela`, `b17_so_e8` afirmam a ausência dos pré-requisitos e documentam onde testar (E8: Windows 10/11, webcam real, câmaras 0–3, câmara virtual ao vivo, fechar pelo X e o diálogo "Abrir arquivo").
- **B18 (caminho de arranque sem `warp.onnx`)** — não exercitável aqui porque `warp.onnx` existe; só o aviso da tecla M foi testado ao vivo.
- **B4 (p90 com janela)** — a medição com janela é da frente M1; aqui só a contagem de alocações (§1).
- **B9 v01 na corrida final** — o dump Rust do v01 ficou com 5 quadros sem detecção (a frente M1 regenerou os dumps — ver §3) e o gémeo Python do v01 tem 0 detecções; a taxa 4/4 (100%, dist 141 px) é do dump Rust de 500 quadros medido antes da regeneração.

## 3. Problemas

1. **A frente M1 regenera os dumps de landmarks da Fase 1 em paralelo** (60 quadros ~23:01, 5 quadros ~23:05 — `poc/resultados/landmarks_v0*.bin`). Os testes foram adaptados: o nº de quadros deriva do tamanho do ficheiro e, se o dump Rust tiver < 30 quadros, usa-se o gémeo `*_python.bin` (full-length, estável; valores idênticos — Fase 1: diferença 0,000 px entre os dois dumps). Os loops de índice fixo foram trocados por iteração sobre o vetor, para não haver pânico se o dump encolher a meio da corrida.
2. **ORT: só um ambiente por processo.** `ort::init()` só corre no primeiro `Corretor::novo` de cada processo ("only one environment is allowed per process"); os seguintes caem para o geométrico. Por isso a medição B10 com sessão warp real vive num ficheiro de testes separado (`tests/buracos_fase3_warp.rs` — processo próprio).
3. **A frente de consolidação/M3 continua a editar o código em paralelo** (o `main.rs` foi reestruturado durante esta frente: `src/cli.rs` novo, loop na thread `"loop"`, `--max-quadros`/`--uma-passagem`, SIGINT). As linhas citadas neste relatório são do estado do código às ~23:10 de 2026-12-05; antes de citar uma linha exata, voltar a fazer grep.
4. **B10 no modo geométrico: o aviso é 48,2% no v05 (241/500), contra 4,8% no warp.** Causa: `girar_geometrico` devolve `false` quando o deslocamento é < 0,5 px ("abaixo de 0,5 px não há nada para mover", `correcao.rs:2374-2376`), por isso `corrigiu_neste_quadro` fica falso e a regra `bruto && !corrigiu` dispara o aviso — mesmo o olho já estando praticamente no alvo. A regra do B10 está implementada exatamente como especificada; o que está em causa é se "correção < 0,5 px" devia contar como corrigido. Ver §5 fix 4.
5. **O gradiente suave não distinguia um warp pequeno da identidade** (a interpolação bilinear de uma rampa arredonda para o mesmo u8). A prova da sessão warp usa um xadrez de 1 px, onde qualquer warp, mesmo sub-pixel, muda pixels.
6. Ficheiro `tmp_build/buracos_fase3_run/config.json` (1 743 B) criado pelas corridas do binário durante os testes — é o `config.json` que o programa grava ao sair; fica dentro de `tmp_build/`, fora da raiz do crate.

## 4. Decisão necessária

1. **Silvio — B12:** a checkbox "Contato ligado (G)" continua a funcionar durante a contagem e pausa-a (comportamento igual ao Python). Manter assim (pausar a contagem ao desligar) ou bloquear a checkbox durante a contagem como o botão e a tecla E? Código: `src/ui.rs:950-955`.
2. **M1 — B4:** com os números do §1 (656,2 alocações/quadro; 1 229 615 B/quadro brutos; líquido 23 532 B) e o p90 **com janela** que a frente M1 está a medir, decidir se as eliminações do §5 fix 2 entram nesta fase ou ficam para depois. Sem janela o binário já está a ~25,0 ms/quadro em todos os vídeos (< 33 ms).
3. **Consolidação — B10 geométrico:** ver §5 fix 4 — decidir se deslocamento < 0,5 px conta como corrigido (aviso geométrico no v05 cai de 48,2% para ~5%) ou se se mantém a regra estrita.

## 5. Fixes de código para a frente de consolidação

1. **B3 — a contagem avança com o contato desligado.** `src/contato.rs:515-516`: o decremento de `self.contagem_restante` corre sempre que `contagem_ativa`, sem olhar para `self.estado`. Mudar para só decrementar quando `self.estado != EstadoContato::Nao` (ou quando o contato está ligado). Verificação: o teste `b3_contagem_com_contato_desligado_medicao` hoje documenta o comportamento atual (5,00 s em 5 s de parede) e tem de passar a medir ~0 s depois do fix.
2. **B4 — eliminações de alocações (só depois da decisão M1, §4 item 2).** `src/correcao.rs:2283`: o clone de `MapaFluxo` (73 728 B) na chamada do modelo pessoal — reutilizar um buffer em vez de clonar por quadro (só corre com `meu_modelo.onnx`, que não existe aqui). `src/correcao.rs:553`: `VecDeque::new()` por chamada de morfologia — reutilizar. `src/correcao.rs:691`: `cor_pele` devolve `Vec`s por bochecha — usar arrays na pilha. `src/overlay.rs`: ~10 `Vec` por olho por quadro — reutilizar. `src/correcao.rs` (`corrigir`): o clone do quadro inteiro (921 600 B/quadro) — trabalhar in-place ou com duplo buffer.
3. **B12 — decisão do Silvio (§4 item 1).** `src/ui.rs:950-955`: se ele decidir bloquear, envolver a checkbox "Contato ligado (G)" em `add_enabled(!em_contagem())` como o botão de estado (`ui.rs:970`).
4. **B10 geométrico — pergunta (§4 item 3).** `src/correcao.rs:2374-2376` (`girar_geometrico`): quando o deslocamento é < 0,5 px, hoje devolve `false`. Se a decisão for contar como corrigido, devolver `true` nesse caso (o olho já está no alvo — nada para mover é uma correção aplicada, não falhada) ou pôr um `corrigiu_neste_quadro = true` separado para esse ramo. Sem isto, o aviso "rosto pequeno" continua a 48,2% no v05 em modo geométrico, embora a regra do B10 esteja certa.

## 6. Antes / depois (quando mensurável)

| Buraco | Antes (Python v1.2 / BURACOS) | Depois (Rust, medido) |
|---|---|---|
| B1 | `--duas-janelas` trava ~5 s, thread presa em `detect_for_video` | erro explícito, saída 2; detector numa thread só; v04 60 quadros sai limpo (código 0) |
| B3 | contagem 5:00 salta 5,11 s num quadro ao religar | `dt` travado a 0,1 s: `dt = 5,0` e `90,0` avançam 0,1 s cada |
| B4 | p90 com janela acima de 33 ms em 4/7 vídeos (v02 37–46, v04 37–44, v05 32–44, v06 38–43 ms) | sem janela ~25,0 ms/quadro em todos; alocações quantificadas: 656,2/quadro, 1 229 615 B/quadro brutos, líquido 23 532 B |
| B9 | aviso ligado em ~100% dos quadros | histerese no código; v06 0/495 (0,0%) — centrado fica calado; os outros vídeos fora do centro continuam a avisar (100% v02/v04/v05/v07, 92,2% v03) |
| B10 | "rosto pequeno" em 100% do v05 enquanto o warp corrige 100% | warp: aviso 24/500 (**4,8%**), corrigidos 476/500 (95,2%); geométrico: aviso 241/500 (48,2%) — limiar de 0,5 px (§3 item 4) |
| B11 | aviso dispara a 0,40–0,42 no v04 | regra dele confirmada (média RGB, limiar 0,5); 6/7 vídeos abaixo de 0,5 |
| B12 | tecla E cicla o estado durante a contagem | botão e tecla E bloqueados; checkbox G ainda funciona (ressalva, §4) |
| B13 | mensagem engana ("Instale o OBS Studio") | mensagem Linux real (`modprobe v4l2loopback`); nunca afirma câmara ativa |
| B18 | tecla M sem retorno quando o modelo não existe | aviso explícito "Meu modelo não encontrado — a tecla M não muda nada (B18)" |
