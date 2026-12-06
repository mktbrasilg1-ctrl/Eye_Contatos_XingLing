# AUDITORIA DE PARIDADE v3 — nosso Contato Visual Rust × AICONTACT

Data: 2026-12-06. Ordem do Silvio (~02:35, rodada do coordenador):
refazer a auditoria de paridade dos 72 parâmetros para o programa RUST.
Correção do Silvio (~02:36): a verificação é NO EXECUTAR — os números de
comportamento (deteção %, correção %, ms/quadro, timing) vêm de EXECUÇÕES
do binário Rust; tudo o que só tem prova de código é marcado com
honestidade como "só código, não executado".

Método: os 72 parâmetros são os valores DELE (AICONTACT), verificados
contra o Rust diretamente — a referência principal são os mapas A1–A75
(`~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` … `A5.md` +
`INDICE_ITENS_AICONTACT.md`) e a tabela dele-vs-nosso
(`~/workspace/prototipo-teste/teste-02/indicadores/PARAMETROS_VERIFICADOS.md`).
O Python v1.2 é referência SECUNDÁRIA (congelado, nosso) — nada aqui foi
verificado só contra o Python. O código Rust foi lido de verdade:
`~/workspace/prototipo-teste/teste-03/contato-visual/src/*.rs`
(`config.rs`, `contato.rs`, `correcao.rs`, `overlay.rs`, `ui.rs`,
`main.rs`, `deteccao.rs`, `gravacao.rs`, `camera_virtual.rs`,
`webcam.rs`, `tipos.rs`, `cli.rs`) + o `config.json` ao lado do binário.
Nada foi modificado no código (só leitura; nenhum `cargo build/test`
corrido por esta frente). O AICONTACT.exe NÃO foi executado aqui
(Windows/Unity, não corre neste Linux; o uso dele passa pelo PayPal) —
o lado dele é verificado pelos mapas A1–A75 (75 itens, 0 desconhecidos).

Prova de execução usada (binário atual, md5
`a213c4e3274c8bccb0afd48dc6b19b49`, 36.239.008 B):
- `RELATORIO_BATERIA_FIX.md` — bateria 28/28 rc=0 (binário anterior
  b9223acc; deteção, ms, RSS, correção %, diagnóstico do overlay).
- `RELATORIO_DETECCAO_FIX.md` — fix da deteção (resolução nativa),
  experimento V0–V5 + antes/depois no binário real.
- `RELATORIO_OVERLAY_PERFIL_V06.md` — bateria completa pós-fix no
  binário atual a213c4e3: 28/28 rc=0, deteção idêntica, correção do
  overlay pós-`overlay_perfil=true`, p90 0/7 acima de 33 ms.
- Testes: `cargo test --release -- --test-threads=1` → RC 0,
  **56 passed, 0 failed, 3 ignored** (por desenho) no binário atual.

Legenda: **IGUAL** = mesmo valor/função que ele; **DIFERENTE** = valor ou
comportamento diferente (com o motivo); **FALTA** = ele tem, o nosso não
tem; **PIOR** = o nosso tem a função, mas measuravelmente pior na
implantação; **DESCONHECIDO** = não dá para confirmar com o pacote;
**N/A** = pagamento, campo morto, resto de exemplo ou fato de inspeção
sem contraparte no nosso.
Coluna **Prova**: **EXECUTADO** = número medido a correr (binário ou
teste, com a fonte); **SÓ CÓDIGO** = existe no código, sem medição de
execução nos relatórios citados — não declarado como testado.

## §0 Resumo — as três contagens

### 0.1 Os 72 parâmetros (mesmo universo da auditoria v1/v2, agora contra o Rust)

| Estado | v2 (Python v1.2) | v3 (Rust) | O que mudou |
|---|---:|---:|---|
| IGUAL | 52 | **57** | +5: os 8 DIFERENTE da v2 nasceram IGUAIS no Rust, menos a embalagem (×3) — olho aberto (A43), centragem −3 (A41), RGB das lentes (§5.1), resoluções 2/3/4 MP, gravação 1920×990, expandEyes aditivo (§5.2). Atalhos já eram IGUAL na v2. A câmera virtual continua IGUAL-função com a ressalva PIOR da v2. |
| DIFERENTE | 8 | **3** | Restam só os 3 da embalagem dos modelos (A32): 3 TFLite separados dele vs 1 bundle nosso — decisão documentada, não esquecida (o crate `mediapipe` só aceita o bundle). |
| FALTA | 0 | **0** | Nada falta. |
| PIOR (nota, dentro do IGUAL-função) | 1 (A23) | **1 (A23)** | Câmera virtual: função igual, depende do OBS instalado; a própria (UnityCapture) só pós-E7. |
| DESCONHECIDO | 1 | **1** | Centro do rosto (escala Unity→px do `distanceBuffer = 15`) segue aberto; só o E8 fecha. |
| NÃO APLICÁVEL | 11 | 11 | Pagamento, campos mortos, restos de exemplo |
| **Total** | **72** | **72** | |

### 0.2 Os 75 itens A1–A75, um por um (mesma convenção da v2 §2)

| Estado | v2 | v3 |
|---|---:|---:|
| IGUAL | 33 | **34** (A43 agora IGUAL — a métrica dele está implementada) |
| DIFERENTE | 3 (A32, A43, A44) | **2** (A32 embalagem, A44 centro — o limite existe, a equivalência 15↔px não) |
| FALTA | 0 | **0** |
| PIOR | 1 (A23) | **1** (A23) |
| N/A (pagamento / morto / exemplo / fato de inspeção) | 38 | **38** |
| **Total** | **75** | **75** |

### 0.3 Paridade A72 — 6 telas + 27 recursos (33 linhas)

| Estado | v2 (v1.2) | v3 (Rust) |
|---|---:|---:|
| IGUAL (tem, funciona) | 24 | **25** (R4 lentes agora IGUAL — RGB exatos + mecanismo por cima) |
| DIFERENTE | 1 (R4) | **0** |
| PIOR | 1 (R16 câmera virtual) | **1** (R16) |
| FORA / N/A / NÃO FAZER | 7 | **7** (4 telas de pagamento + logout/login + botão do site + debug) |
| Em andamento / faltando | 0 | **0** |

### 0.4 Prova de execução — quantos dos 72 têm número medido a correr

| Prova | Quantidade |
|---|---:|
| EXECUTADO (binário a213c4e3, bateria/testes — número citado na tabela) | **28** |
| EXECUTADO (indireto — a função corre dentro de uma medição maior, sem número isolado) | **4** |
| SÓ CÓDIGO (existe no código, sem execução nos relatórios citados) | **28** |
| N/A (não há o que executar — pagamento/morto/exemplo) | **11** |
| DESCONHECIDO | **1** |
| **Total** | **72** |

O que continua SÓ CÓDIGO e precisaria de execução: a gravação 1920×990
por padrão (nunca corrida no Rust — ver §6.1), as teclas reais na janela
(Esc/X/A/S/E/G/R/K/N — só a lógica de bloqueio foi testada, teste b12),
os sliders de brilho 0,5–1,5, os RGB das lentes na tela, o desligar dos
indicadores após 5 s, a abertura de webcam a 2560×1600, a câmera virtual
ao vivo. Tudo isso é E8 (PC do Tony) ou janela real — não há como medir
neste servidor sem fingir.

## §1 Tabela dos 72 parâmetros — um por um, contra o Rust

Evidência "nosso" = `src/*.rs` (CV = `contato-visual/src/`), salvo
indicação. "Valor dele" = o mapa A correspondente (A1–A75).

### Temporização e estados — 4/4 IGUAL (todos com teste executado)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Contato ligado | 5–10 s, aleatório (`Random.Range(5, 11)`) | `rng.inteiro(5, 10)` — `contato.rs:596-608`, `sortear_limite` | IGUAL | EXECUTADO — teste `maquina_semi_ciclo_contato_pausa` (56/56) |
| Pausa | 3–5 s, aleatório (`Random.Range(3, 6)`) | `rng.inteiro(3, 5)` — `contato.rs:604-606` | IGUAL | EXECUTADO — mesmo teste |
| Estados do contato | Semi=0, No=1, Full=2 | `EstadoContato::{Semi, Nao, Completo}` — `tipos.rs`; ciclo Semi → Completo → Não → Semi — `contato.rs:568-570` | IGUAL (a ordem do ciclo é nossa — a inspeção mapeou os 3 estados, não a ordem do botão dele) | EXECUTADO — teste `maquina_ciclar_estado_e_corte` (56/56) |
| Contagem regressiva | 300 s, visor MM:SS, no zero `CameraEyeContact(1)` = NoEyeContact | `contagem_segundos = 300.0` — `config.rs:269` / `config.json`; MM:SS — `contato.rs:558-560`; corte no zero, uma vez — `contato.rs:584-587`, `main.rs:943` | IGUAL (detalhe: dele esconde o botão durante a contagem; nosso desabilita botão + E + G — B12, decisão do Silvio ~21:05) | EXECUTADO — testes `maquina_contagem_5_00_comeca_no_primeiro_rosto_e_corta_no_zero` e `maquina_contagem_texto_e_mmss` (56/56) |

### Pupila — 4/4 IGUAL (só código — a respiração não foi medida quadro a quadro)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Escala da pupila | 0,5–1,2× (respira) | 0,5–1,2× (`EstadoPupila::novo`, escala 1,0, min 0,5, max 1,2) — `overlay.rs:244-270` | IGUAL | SÓ CÓDIGO — nenhum relatório citado mede a escala da pupila a correr |
| Passo da dilatação | 0,01 a cada 0,1 s | `escala += 0.01 * direcao`, `tempo >= 0.1` — `overlay.rs:280-290` | IGUAL | SÓ CÓDIGO |
| Limites aleatórios | min 0,5–1,0; max 1,0–1,2 | `uniforme(0.5, 1.0)` / `uniforme(1.0, 1.2)` — `correcao.rs:2000-2001` | IGUAL | SÓ CÓDIGO |
| `dilationSpeed` | 0,01 (cena) | 0,01 — o mesmo passo (`overlay.rs:285`) | IGUAL | SÓ CÓDIGO |

### Cabeça, ângulo e olho — 4 IGUAL, 1 DESCONHECIDO, 1 N/A

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Rolagem da cabeça | ±20° (volta ±18°, histerese 2°) | ±20° / ±18° — `ROLAGEM_TRAVA 20.0` / `ROLAGEM_VOLTA 18.0` — `contato.rs:99-102` | IGUAL | EXECUTADO (indireto) — diagnóstico da bateria: cabeça travada v03 100%, v07 97%, v06 34,1% dos quadros (`RELATORIO_BATERIA_FIX.md`) |
| Fórmula da rolagem | `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168 | `dx.atan2(dy)` em graus (mesma conta, y para baixo), `NARIZ=4`, `QUEIXO=168` — `contato.rs:228-239`, `lm` (`contato.rs:67-88`) | IGUAL (forma equivalente) | SÓ CÓDIGO |
| `straightFace` por olho | Ângulo < 10° → reto por olho e posição = íris real (`ScaleAndPosition`) | `CABECA_RETA_LIMITE 10.0` — `contato.rs:106`; com cabeça reta o deslocamento é (0, 0) — `contato.rs:435-437` | IGUAL | EXECUTADO — teste `centragem_cabeca_reta_e_zero` (56/56) |
| Centro do rosto | Landmark 195 vs centro, `distanceBuffer = 15` (unidades Unity) | 60 px a 640 (`centro_limite_px`, calibrado) + aviso "centralize o rosto" — `config.rs` / `config.json:60.0`; `distancia_centro` usa o landmark 195 — `contato.rs:381-389` | DESCONHECIDO (a escala exata Unity → px não está no pacote; ver §5.3 da v2 — só fecha com teste ao vivo, E8) | EXECUTADO (parcial) — o aviso em si é medido: teste `b9_centralize_o_rosto_taxa_nos_7_videos` + `b9_histerese_entra_acima_sai_abaixo_de_80` (56/56); a equivalência 15↔px continua sem prova |
| Olho aberto | Fecha > 90°, reabre < 85° (`Quaternion.Angle − 80`; landmarks 190/133/159; histerese 5°) | **A MÉTRICA DELE, implementada**: `abertura_olho_dele` (vetor 159−133 contra o "para cima"), `OLHO_FECHA_ACIMA 90.0` / `OLHO_REABRE_ABAIXO 85.0`, `classificar_olho_aberto` — `contato.rs:111-112, 243-290`. Era DIFERENTE no Python (razão 0,18/0,10); no Rust NASCEU IGUAL, por ordem (`config.rs:9-15`) | **IGUAL** | EXECUTADO — diagnóstico da bateria mediu olhos fechados pela métrica dele: v03 9,2%, v04 8,3%, v05 4,4%, v02/v06/v07 0,0% dos quadros; e o efeito dela: o plano B dispara em perfil (warp v03 92,8%, v07 100% — `RELATORIO_BATERIA_FIX.md` §Problemas 3). Ressalva honesta: a variante usada pelo `Corretor` é a **2D**; a 3D existe (`abertura_olho_dele_3d`, `contato.rs:269-282`) e a Fase 3 mede as duas — o mapa não diz qual o `Update()` dele usa |
| `threshold` / `straightFaceBuffer` | 0,075 / 2,25 — campos mortos, nunca lidos | Não tem (grep zero em `src/`) | N/A (morto nele) | — |

### Posição da íris — 4/4 IGUAL (centragem e expandEyes nasceram IGUAIS no Rust)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| `xAxisOffset` | Ângulo × 0,25 | `dx = -rolagem * fator` (fator 0,25) — `contato.rs:434-451`, `overlay_desloc_fator: 0.25` (`config.rs` / `config.json`) | IGUAL | EXECUTADO — teste `centragem_offset_menos_3` (56/56) |
| `yAxisOffset` | 8 (cima) / 9 (meio) / 11 (baixo) por terço da tela | 8/9/11 por terço — `contato.rs:438-446` | IGUAL | EXECUTADO — mesmo teste |
| Centragem dos offsets | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (centrados em 3) | `deslocamento_centrado = true` por defeito (`config.rs:267` / `config.json:true`); `(3.0 − rolagem × fator, −(terço − 3.0) × fator)` — `contato.rs:447-449`. Era DIFERENTE no Python (cru); no Rust NASCEU IGUAL | IGUAL | EXECUTADO — testes `centragem_offset_menos_3` e `centragem_crua_quando_desligada` (56/56). Ressalva: a escala Unity→px exata não está na inspeção — o código regista que a Fase 3 mede as duas leituras (terço−9 vs offset−3) (`contato.rs:420-433`) |
| `expandEyes` (olhar para baixo) | Íris no terço de baixo + contato → alarga o olho | Condição igual — `deve_expandir` (`contato.rs:404-405`); **mecanismo ADITIVO como o dele**: esclera +0,25 em x / +0,40 em y, delineador/máscara +2,0 no offset, íris NÃO muda — constantes `EXPANDIR_X/Y/OFFSET` (`contato.rs:412-415`), aplicadas em `overlay.rs:911-923, 963-967`. Era ×1,15 no Python; o 1,15 NÃO existe aqui | IGUAL (condição + mecanismo) | EXECUTADO (indireto) — a correção do overlay com o expandir no caminho foi medida na bateria pós-fix (v03 92,8%, v07 99,6%, v06 97,0%); o efeito aditivo isolado (quanto alarga em px) NÃO foi medido isoladamente nos relatórios citados |

### Máscara e camadas do olho — 4/4 IGUAL (RGB das lentes nasceu IGUAL)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Máscara de 9 pontos | 9 landmarks por pálpebra (listas A47) | `PALPEBRAS` — listas idênticas, ponto por ponto — `overlay.rs:102-115` | IGUAL | EXECUTADO (indireto) — a máscara é o caminho do overlay medido na bateria (correção overlay 90,6–100% nos 6 vídeos com rosto) |
| Camadas do olho | Esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 | Na ORDEM DELE (A12): esclera, íris, sombra, delineador, máscara, pupila, glint, lente — `overlay.rs:359-362`; sombra `overlay.rs:571-582`, delineador `overlay.rs:590`, pupila `overlay.rs:629-639`, glint `overlay.rs:649-654` | IGUAL (a íris superior/inferior dele é uma só camada desenhada no nosso — mesma função) | EXECUTADO (indireto) — as camadas desenham na bateria medida (correção overlay por vídeo, `RELATORIO_OVERLAY_PERFIL_V06.md`) |
| Lentes 1–4 (cores) | Marrom/verde/azul/cinza (4 anéis, `LENS_NUMBER` 1–4) | **RGB EXATOS DELE + MECANISMO DELE**: anel marrom #B46323 (180, 99, 36), verde #B0B88F (176, 185, 143), azul #B1C2D2 (177, 195, 211), cinza #9CACAF (156, 172, 176) — `overlay.rs:80-83`; a cor clara é desenhada POR CIMA da íris (mistura por peso, sem tocar no glint) — `overlay.rs:663-709`. Era DIFERENTE no Python (tint escuro multiplicativo); no Rust NASCEU IGUAL | IGUAL | SÓ CÓDIGO — nenhuma corrida citada varia a lente nem mede a cor na tela |
| `LENS_NUMBER` padrão | 1 (marrom) | `"marrom"` — `config.rs` (`cor_iris: Lente::Marrom`) / `config.json` | IGUAL | SÓ CÓDIGO |

### Fade — 4/4 IGUAL (todos com teste executado)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| `fadeSpeed` / passo | 0,2 a cada 0,1 s — 5 passos, 0,5 s total | 0,2 / 0,1 s — `atualizar_fade` (`overlay.rs:307-340`) | IGUAL | EXECUTADO — testes `fade_puro_cinco_passos_meio_segundo` e `fade_estado_sobe_e_desce_em_meio_segundo` (56/56) |
| Sem clamp | Fade-in vai a 1,2; fade-out a −0,2 no último passo | Vai a 1,2 / −0,2 — `overlay.rs:317-332` | IGUAL | EXECUTADO — mesmo teste |
| `lastFadeType` padrão | 0 = Gradually | `ultimo_tipo: TipoFade::Gradual` — `overlay.rs:199-204` | IGUAL | EXECUTADO — teste `fade_estado_sobe_e_desce_em_meio_segundo` |
| Fecha o olho / perde alinhamento | Fecha → some na hora (`Immediately`); perde alinhamento → some devagar (`Gradually`); voltar mantém o último tipo | Mesma máquina (`EstadoFade`, `ultimo_tipo`) — `overlay.rs:178-239` | IGUAL | EXECUTADO — teste `fade_olho_fechado_e_imediato_e_reabre_de_uma_vez` (56/56) |
| `increment[]` | 9 constantes, nunca lido | Não tem (grep zero em `src/`) | N/A (morto nele) | — |

### Brilho e luz — 6/6 IGUAL

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Sliders por camada | Manuais (íris/esclera/pupila) | 0,5–1,5 (`brilho_iris/pupila/esclera`) — `ui.rs:884-886` | IGUAL (a faixa) | SÓ CÓDIGO — a janela real não foi executada neste servidor |
| Brilhos padrão | Íris 0,5 / esclera 1,0 / pupila 0,5 (PlayerPrefs) | 0,5 / 1,0 / 0,5 — `config.rs` / `config.json` | IGUAL | SÓ CÓDIGO — os padrões são lidos em todas as corridas da bateria (o `config.json` é o ficheiro real usado), mas nenhum relatório os afirma isoladamente |
| `autoBrightness` | Só aviso de pouca luz: média (r+g+b)/3 < 0,5, só nos 5 s iniciais; não ajusta brilho | Só aviso, 5 s iniciais; fórmula simples (r+g+b)/3 — `luz_media` (`overlay.rs:344-356`); `aviso_luz_baixa = luz < 0.5` — `correcao.rs:1893`; fator_auto = 1,0 sempre | IGUAL | EXECUTADO — teste `b11_regra_dele_dispara_a_040_em_video_normal` (56/56): a 0,40–0,42 (v04) o aviso dispara, como manda a regra dele |
| Checagem de luz | 1× por segundo, enquanto `seconds < 5` | Reavalia 1×/s nos 5 s iniciais — `correcao.rs:1884-1890` (`tempo − t >= 1.0`); `avaliar_luz` em `main.rs:1002-1011` (1×/s, desliga aos 5 s) | IGUAL | EXECUTADO — teste b11 (acima); a janela de 5 s corre em todas as corridas da bateria |
| Indicadores após 5 s | `DisableLightIntensityIndicator()` + `DisableLowResolutionIndicator()` — os dois desligam | Os dois somem após 5 s — `correcao.rs:1742-1756` (luz e baixa resolução só se mostram com `tempo − t0 <= 5.0`) | IGUAL | SÓ CÓDIGO — o desligar após 5 s não foi afirmado isoladamente em nenhum relatório citado |
| Indicador de baixa resolução | `ChooseFilterQuality` liga `lowResolution` com "Low", desliga com "Medium"/"High" | Igual (`aviso_baixa_resolucao = resolucao == Baixa`, decidido nos 5 s iniciais) — `correcao.rs:1904-1911` | IGUAL | SÓ CÓDIGO |

### Filtros / resolução — 2/2 IGUAL (o 4 MP agora é de verdade)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Filtros | Low 2 MP / Medium 3 MP / High 4 MP | Baixa/média/alta — `tipos.rs` (`Resolucao`), `--resolucao baixa\|media\|alta\|padrao` — `cli.rs:64, 113-116` | IGUAL (os nomes) | EXECUTADO — teste `cli_modos_e_resolucoes` (56/56) |
| Resoluções | Low 2 MP, Medium 3 MP, High 4 MP (valores de `megaPixels` na cena) | Baixa 1920×1080 (2,07 MP), média 2048×1536 (3,15 MP), **alta 2560×1600 (4,10 MP — o 4 MP DELE, de verdade)**; padrão 640×480 — `webcam.rs:76-87`. Era DIFERENTE no Python (alta 2560×1440 = 3,69 MP); no Rust NASCEU IGUAL | IGUAL | SÓ CÓDIGO — sem webcam aqui não há abertura a 2560×1600 para medir; o padrão 640×480 continua a ser escolha nossa para o Xeon (1080p já passa de 33 ms em luz fraca, E-V10-4) |

### Gravação — 7/7 IGUAL (só o nome do arquivo tem teste; a gravação 1920×990 nunca correu no Rust)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Tecla de gravação | R (com a tela principal ativa) | R (tecla + botão na janela) — `ui.rs:648` (`Key::R → pedir_gravar`); `main.rs:768` ("Gravando (tecla R para parar)") | IGUAL | SÓ CÓDIGO — a tecla real na janela não foi premida neste servidor |
| O que grava | A tela do app 1920×990 @30, COM os olhos AR (não a webcam crua) | A saída COM o efeito, **1920×990 @30 POR PADRÃO** (`gravacao_1920 = true` — `config.rs:269` / `config.json:true`; `GRAVACAO_LARGURA 1920` / `GRAVACAO_ALTURA 990` / `GRAVACAO_FPS 30` — `gravacao.rs:60-63`). Era DIFERENTE no Python (padrão 640×480, opção 1920×990 desligada); no Rust NASCEU IGUAL | IGUAL | **SÓ CÓDIGO — ATENÇÃO**: nenhuma corrida citada grava em 1920×990 no Rust. No Python a gravação 1920 estourou o p90 (37,14 → 72,79 ms na v1.1); no Rust o p90 SEM gravação é 0/7 acima de 33 ms, mas COM gravação ligada não há número. Ver §6.1 — é a medição que falta antes de declarar isto fechado |
| Codec | H.264 CRF 18, preset ultrafast, tune zerolatency | FFmpeg libx264 CRF 18, ultrafast, zerolatency — `gravacao.rs:229-255` | IGUAL | SÓ CÓDIGO |
| Áudio | `.wav` f32le 48 kHz estéreo — capta o que o `AudioListener` ouve = silêncio (zero `Microphone` no IL) | Faixa silenciosa `anullsrc` 48 kHz estéreo (`pcm_f32le`) → aac no mux — `gravacao.rs:334-338, 387-391` | IGUAL (efeito) | SÓ CÓDIGO |
| Nome do arquivo | `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios) | Mesmo padrão — `nome_arquivo` (`gravacao.rs:703-714`), `aleatorio5` (`gravacao.rs:748`) | IGUAL (detalhe: o nosso usa UTC do relógio do sistema; o Python usava a hora local — o padrão é igual, o fuso difere) | EXECUTADO — teste `gravacao_nome_arquivo_padrao` (56/56) |
| Pasta | `%USERPROFILE%\Videos\AICONTACT\Recordings\` | `Videos/ContatoVisual/Gravacoes` — `gravacao.rs:58` | IGUAL (função; pasta nossa) | SÓ CÓDIGO |
| Mux final | `VideoMuxing` junta vídeo + áudio num mp4 final com nome novo; intermediários APAGADOS após o mux | Mux com nome novo; intermediários apagados — `gravacao.rs:379-420` | IGUAL | SÓ CÓDIGO |

### Modelos e grafos — 2 IGUAL, 3 DIFERENTE, 3 N/A

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| `face_landmark` | 1.212.479 B (TFLite) | Dentro de `face_landmarker.task` (3.758.596 B, bundle único) — `deteccao.rs:20`, `config.rs:caminho_modelo` | DIFERENTE (embalagem) | EXECUTADO — a deteção com o bundle foi medida nos 7 vídeos (v02 99,7%, v03 63,9%, v04 99,6%, v05 99,8%, v06 99,8%, v07 99,8%, v01 1,4%); a embalagem difere, o conteúdo funciona. Decisão documentada (`config.rs:24-30`): o crate `mediapipe` 0.1.0 (provado na Fase 1) SÓ aceita o bundle; separar exigiria reimplementar o grafo inteiro (rota tract, NÃO provada) |
| `iris_landmark` | 2.539.984 B (TFLite) | Dentro do mesmo bundle | DIFERENTE (embalagem; ver acima) | EXECUTADO — mesmo (a íris sai do mesmo bundle; correção medida) |
| `face_detection_short_range` | 222.634 B (TFLite) | Dentro do mesmo bundle (o detector de curto alcance dentro dele tem 229.746 B vs 222.634 B dele) | DIFERENTE (embalagem; ver acima) | EXECUTADO — deteção medida (acima) |
| Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa (`_preferableInferenceMode = 1`) | CPU — `deteccao.rs:50` (Face Landmarker, 1 rosto, modo VÍDEO, CPU) | IGUAL | EXECUTADO — toda a bateria corre em CPU |
| Landmarks | 468 (FaceMesh) + íris | Face Landmarker (478 pontos = 468 + íris) — `deteccao.rs:48` (`N_LANDMARKS 478`) | IGUAL | EXECUTADO — Fase 1: diferença Rust vs Python 0,000 px; deteção medida nos 7 vídeos |
| Timeout do grafo | 50.000 µs (`_timeoutMicrosec`) | Não exposto (API Landmarker) | N/A | — |
| `GpuManager` | Espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows | Não existe (só CPU) | N/A | — |
| `warp.onnx` | Não existe nele (técnica AR, não warp) | 2.531.703 B (nosso modo warp — técnica nossa, não dele) | N/A (nosso, não dele) | EXECUTADO — modo warp medido na bateria (média 17,3 ms, p90 0/7 acima de 33 ms) |

### Telas, câmera virtual e interface — 15 IGUAL, 6 N/A (câmera virtual IGUAL-função, PIOR na prática)

| Parâmetro | Valor dele | Valor nosso (evidência) | Estado | Prova |
|---|---|---|---|---|
| Câmera virtual | Filtro DirectShow "UnityCam" (RGB 24/32/ARGB; registro via `Register.bat` ausente) | OBS Virtual Camera (mesmo mecanismo do pyvirtualcam; `FPS_VIRTUAL 30.0` — `camera_virtual.rs`; backend `auto`→`obs`, nome "Contato Visual Virtual Camera"; a nossa UnityCapture só pós-E7, B15) | IGUAL (função; tecnologia diferente) — **PIOR na prática, como na v2**: depende do OBS instalado; a dele é embutida | NÃO TESTADO — só E8 (teste `b15_camera_virtual_ao_vivo_so_e8` regista-o; a câmera fica DESLIGADA por padrão neste servidor) |
| Splash | 2,5 s (GO 372, `SplashScreen`) | `SPLASH_DURACAO = 2500 ms` — `ui.rs:96`; `splash` — `ui.rs:437-444` | IGUAL | SÓ CÓDIGO — a janela não abre nas corridas `--uma-passagem` |
| Portão do pagamento | `DisplayNextScreen` 2,5 s; só a tela 5 liga o núcleo | Não tem portão (sem pagamento) | N/A (pagamento — fora por decisão do Silvio) | — |
| Tela principal | GO 427 (`MainScreenScreen`) | Janela única de controle + prévia embutida — `ui.rs`, `main.rs:1211` (um quadro: prévia + painel) | IGUAL (função) | SÓ CÓDIGO (janela) — estrutural: teste `b1_duas_janelas_e_erro_explicito`; o binário trabalha sem travar no vídeo (`b1_binario_trabalha_sem_travar_no_video`) |
| Painel Settings / painel de brilho | `ToggleSettingsPanel` / `ToggleBrightnessAdjuster` | Janela por seções (Fonte → Cor → Brilho → Resolução → Tela dividida → Contorno → Contato → Temporização → Calibração → Proteções → Câmera → Câmera virtual → Centro → Prévia → Estado) — `ui.rs` | IGUAL (função) | SÓ CÓDIGO |
| Tela dividida | `splitScreenToggle`, desligado por padrão (`isSplitScreen = 0`) | Tecla D/X + checkbox, desligado por padrão — `config.rs` (`tela_dividida: false`) / `config.json`; `compor_previa` — `main.rs:457-459` | IGUAL | SÓ CÓDIGO |
| Contorno do rosto | `faceOutlines` (4 GOs) + `faceOutlineToggle`, ligado por padrão | Oval de 36 pontos, traço verde fino, ligado por padrão — `CONTORNO_ROSTO` (`overlay.rs:117-122`), `desenhar_contorno` chamado em `main.rs:1223-1225`; `contorno_rosto: true` (`config.rs` / `config.json`) | IGUAL (função + padrão; a geometria exata dos 4 GOs dele não foi mapeada — só existência, interruptor e padrão) | EXECUTADO — o contorno é desenhado em todas as corridas da bateria; custo medido no diagnóstico do v06: **0,01 ms/quadro** (`RELATORIO_OVERLAY_PERFIL_V06.md`) |
| Botão de estado | `cameraEyeContactButton` (Semi/No/Full) | Botão único na janela + tecla E — `ui.rs:703-709`; checkbox G — `ui.rs:631-647` (bloqueado na contagem, B12) | IGUAL (os estados; a ordem do ciclo é nossa) | EXECUTADO — teste `b12_e_botao_e_g_bloqueados_na_contagem` + `maquina_ciclar_estado_e_corte` (56/56) |
| Fonte arquivo de vídeo | `Mode()`/`SetMode()` (webcam ou vídeo pré-gravado) | `--video` (`cli.rs:61`) ou rádio na janela (`ui.rs:836-839`); `trocar_fonte` — `main.rs:848` | IGUAL | EXECUTADO — a bateria inteira (28/28) corre com `--video` nos 7 vídeos |
| Botões de câmera | `WebCamTexture.devices` | Câmera 0–3 na janela (`ui.rs:233-234, 1101`) / `--camera N` (`cli.rs:62`) | IGUAL | SÓ CÓDIGO — sem webcam aqui (teste `b14_troca_de_camera_so_e8_sem_webcam_aqui`; b6 cobre os botões desabilitados em modo arquivo) |
| Mensagem de centro | "Face Center" / `faceNotInCentered` | "centralize o rosto" — `correcao.rs:1750-1752` | IGUAL (função; o limite é o item DESCONHECIDO) | EXECUTADO — teste `b9_centralize_o_rosto_taxa_nos_7_videos` (56/56) |
| `currentEyeContactState` padrão | 0 = SemiEyeContact | Temporizar ligado = Semi — `estado_contato: Semi` (`config.rs` / `config.json:"semi"`) | IGUAL | SÓ CÓDIGO |
| `isSplitScreen` padrão | 0 (desligado) | `tela_dividida = false` — `config.rs` / `config.json` | IGUAL | SÓ CÓDIGO |
| `mediaPipeSolution` | GO 592 nasce inativo; só o `SpawnLens` liga | Detector carrega na abertura (sem portão) — `Detector::novo` (`main.rs:1557`) | IGUAL (função; sem portão) | EXECUTADO — o detetor carrega e deteta em todas as corridas da bateria |
| Atalhos | Esc fecha; x tela dividida; a brilho; s configurações | Esc/Q fecha (`ui.rs:630`); X/D tela dividida (`ui.rs:695`); A/B brilho auto (`ui.rs:686`); S traz a janela para frente (`ui.rs:698-701`); E cicla o estado (`ui.rs:703-709`, bloqueada na contagem); G liga/desliga o contato (`ui.rs:631-647`, bloqueado na contagem); Q sair; R gravar; K apagar calibração; N contorno; C calibrar; V modo; I lente; T temporizar | IGUAL | SÓ CÓDIGO (a tecla real na janela) — a lógica de bloqueio E/G/botão na contagem foi executada no teste b12 (56/56) |
| `OnCameraChanged` | Para a solução, recria a fonte e dá `Play()` | Troca de fonte/câmera sem reiniciar o programa — `trocar_fonte` (`main.rs:848`), `pedir_troca_fonte` (`ui.rs`) | IGUAL (função) | SÓ CÓDIGO — sem webcam aqui (b14, só E8) |
| Debug `ModalButton` / Graph Config | 5 botões, painel de exemplo do MediaPipe (vivo no app) | Não tem | N/A (resto de exemplo — NÃO FAZER, A58/A63) | — |
| Botão "AICONTACT" (abre o site) | Abre `facestream.ai/aicontact` | Não tem site para abrir | N/A | — |
| Logout / login | Conta de usuário | Não tem conta | N/A (conta — fora) | — |
| Trial / PayPal / IAP / Termos | Trial local 13 dias; PayPal `api.paypal.com`; IAP ramo morto; Termos | Não tem (totalmente gratuito) | N/A (pagamento — fora por decisão do Silvio) | — |
| `appVersion` | 0 = PayPal (cena) | Não tem | N/A | — |
| `PreferenceManager` (8 chaves) | `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`, `LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` | `config.json` (nossas chaves — `config.rs` / `config.json` lido em todas as corridas) | IGUAL (função; chaves nossas — as 4 de licença não se aplicam) | EXECUTADO — o `config.json` real é lido pelo binário em todas as corridas da bateria (os padrões acima são os do ficheiro, não só os do código) |

## §2 Tabela A1–A75 — item a item, contra o Rust (resumo das mudanças vs v2)

A tabela completa item a item está na v2 (`AUDITORIA_PARIDADE_V2.md` §2);
aqui só o que MUDOU no Rust e a contagem final. Pagamento = fora por
decisão do Silvio (nunca entra no nosso).

| Item | O que mudou no Rust vs v2 | Estado v3 |
|---|---|---|
| A9 | Modelos locais: bundle `face_landmarker.task` + `warp.onnx` (o bundle contém os 3 modelos dele) | IGUAL (a embalagem difere — ver A32) |
| A12 | Overlay em camadas NA ORDEM DELE, incl. delineador e sombra | IGUAL |
| A16 | NÃO há verificação de hardware/GPU — a trava RTX é bloqueio, não necessidade técnica | IGUAL (não há trava; CPU puro — executado: bateria toda em CPU) |
| A23 | Câmera virtual OBS (mesmo mecanismo do Python); UnityCapture só pós-E7 (B15) | PIOR (função igual, depende do OBS instalado) |
| A32 | Modelos: 3 TFLite separados dele vs 1 bundle nosso | DIFERENTE (embalagem; decisão documentada — o crate só aceita o bundle) |
| A34 | CPU; rolagem ±20°/±18°; centro calibrado 60 px; olho pela métrica DELE (90°/85°) | IGUAL (o centro segue DESCONHECIDO na escala) |
| A37 | Dilatação 0,5–1,2, passo 0,01/0,1 s, limites aleatórios | IGUAL (só código) |
| A38 | `autoBrightness` = aviso de pouca luz (média < 0,5, só 5 s); não ajusta brilho | IGUAL (executado — teste b11) |
| A39 | `EyeContactTiming`: contato 5–10 s / pausa 3–5 s, aleatório | IGUAL (executado — teste de ciclo) |
| A40 | `CameraEyeContact`: Semi = ciclo, No = segue a íris, Full = trava na câmera | IGUAL (executado — teste de ciclo + b12) |
| A41 | Pipeline de render em camadas, incl. `straightFace` < 10° e offsets 0,25 / 8-9-11 | IGUAL (a centragem −3 agora É a dele — ver §1) |
| A42 | Ângulo de rolagem: landmarks 4/168, `Atan2 × 57,29578 + 90`, ±20°/±18°, `xAxisOffset = ângulo × 0,25` | IGUAL (forma equivalente) |
| A43 | Olho aberto: `Quaternion.Angle − 80`; fecha > 90°, reabre < 85° (landmarks 190/133/159) | **IGUAL (mudou da v2)** — a métrica dele está implementada (`contato.rs:243-290`); medida no diagnóstico da bateria (olhos fechados: v03 9,2%, v04 8,3%, v05 4,4%, resto 0,0%). Ressalva: variante 2D em uso; a 3D existe e a Fase 3 mede as duas |
| A44 | Centro do rosto: landmark 195 vs centro, `distanceBuffer = 15` | DIFERENTE (o limite existe, 60 px, mas a equivalência 15 unidades Unity ↔ px não está estabelecida — é o DESCONHECIDO) |
| A45 | `yAxisOffset` 8/9/11 por terço; `expandEyes` ao olhar para baixo com contato | IGUAL (condição + mecanismo ADITIVO dele, §5.2) |
| A46 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | IGUAL (alta agora 2560×1600 = 4,10 MP, de verdade) |
| A47 | Pontos de anotação: 9 por pálpebra por olho | IGUAL |
| A48 | Valores de cena: `dilationSpeed` 0,01, `fadeSpeed` 0,2, `threshold` 0,075 (morto), `straightFaceBuffer` 2,25 (morto) | IGUAL (mortos não existem) |
| A54 | Grafos CPU; timeout 50.000 µs | IGUAL (função; timeout não exposto) |
| A56 | `OnCameraChanged` reinicia o MediaPipe | IGUAL (função; troca sem reiniciar) |
| A60 | `FadeFilter`: rampa linear, passo 0,2/0,1 s, 0,5 s, sem clamp (1,2 / −0,2) | IGUAL (executado — testes de fade) |
| A61 | Gravação: tecla R; tela do app 1920×990 @30 COM os olhos AR; mp4 (CRF 18) + wav; pasta; nome data-hora + 5 aleatórios; mux final, intermediários apagados | IGUAL (a resolução padrão agora É 1920×990; **só código** — nunca corrida no Rust) |
| A62 | `increment[]` morto + `lastFadeType`: fechar some na hora, perder alinhamento some devagar, voltar mantém o último tipo | IGUAL |
| A64 | Áudio da gravação = SILÊNCIO | IGUAL (efeito — faixa `anullsrc`) |
| A68 | `PreferenceManager`: 8 chaves PlayerPrefs (4 de licença + `LENS_NUMBER` 1 + brilhos 0,5/1,0/0,5) | IGUAL (função; `config.json`; as 4 de licença N/A) |
| A73 | Contagem regressiva 5:00 (`countdownTime = 300.`, MM:SS, esconde o botão, no zero `CameraEyeContact(1)`) | IGUAL, COM o corte (executado — testes de contagem; botão+E+G bloqueados na contagem, B12) |
| A74 | Indicador de baixa resolução: liga com "Low", desliga com "Medium"/"High"; corrotina desliga os dois após 5 s | IGUAL (só código o desligar) |
| A75 | Contorno do rosto: `ToggleFilterOutline(bool)` + `faceOutlines` (4 GOs) + interruptor, ligado por padrão | IGUAL (executado — 0,01 ms/quadro no diagnóstico do v06) |

Restantes (A1–A8, A10–A11, A13–A15, A17–A22, A24–A31, A33, A35–A36,
A49–A53, A55, A57–A59, A63, A65–A67, A69–A72): sem mudança vs v2 —
IGUAL ou N/A como na v2 §2.

Contagem §2: IGUAL 34, DIFERENTE 2 (A32, A44), FALTA 0, PIOR 1 (A23),
N/A 38. Total 75.

## §3 Paridade A72 (v3) — 6 telas + 27 recursos

| # | Tela / recurso dele | Nosso Rust | Estado v3 |
|---|---|---|---|
| T1 | Splash — tela inicial, logo, 2,5 s (GO 372) | `SPLASH_DURACAO = 2500 ms` — `ui.rs:96` | IGUAL (só código) |
| T2 | Trial — 13 dias (GO 457) | — | FORA (pagamento) |
| T3 | PayPal — assinatura (GO 508) | — | FORA (pagamento) |
| T4 | IAP — loja (GO 557) | — | FORA (pagamento, ramo morto) |
| T5 | Termos — EULA/aceite (GO 157) | — | FORA (pagamento/portão) |
| T6 | Principal — a tela do programa (GO 427) | Janela única + prévia | IGUAL (só código a janela) |
| R1 | Fonte webcam ao vivo (padrão) | Webcam ao vivo (`Camera::abrir`, `webcam.rs:206`) | IGUAL (só código — sem webcam aqui) |
| R2 | Fonte arquivo de vídeo (`Mode()`/`SetMode()`) | `--video` / rádio na janela | IGUAL (executado — bateria inteira) |
| R3 | Botões de câmera (`WebCamTexture.devices`) | Câmera 0–3 na janela | IGUAL (só código) |
| R4 | Cor da íris / lentes 1–4 (`LENS_NUMBER`, 4 anéis) | Real/marrom/verde/azul/cinza; padrão marrom; **RGB exatos dele + cor por cima** | **IGUAL (mudou da v2)** — só código a cor na tela |
| R5 | Sliders de brilho por camada | 0,5–1,5 | IGUAL (só código) |
| R6 | Aviso de pouca luz (`autoBrightness`) | Só aviso, 5 s | IGUAL (executado — b11) |
| R7 | Tela dividida (`splitScreenToggle`) | Tecla D/X + checkbox | IGUAL (só código) |
| R8 | Contorno do rosto | Oval 36 pontos, ligado por padrão | IGUAL (executado — 0,01 ms/quadro) |
| R9 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | Baixa/média/alta (alta 2560×1600 = 4,10 MP) | IGUAL (só código a abertura) |
| R10 | Mensagem de centro (15) | "centralize o rosto" (limite 60 px) | IGUAL (executado — b9) |
| R11 | Expandir ao olhar para baixo (`expandEyes`) | Condição igual; mecanismo aditivo dele | IGUAL (executado indireto — correção overlay medida) |
| R12 | Estados Semi/No/Full | Botão único + tecla E (+ G) | IGUAL (executado — ciclo + b12) |
| R13 | Contagem regressiva 5:00 | Igual, com o corte | IGUAL (executado — testes de contagem) |
| R14 | Indicador de baixa resolução | Igual | IGUAL (só código) |
| R15 | Gravação (tecla R, FFmpeg, mp4 + wav, mux) | Igual (padrão 1920×990) | IGUAL (**só código** — nunca corrida no Rust) |
| R16 | Câmera virtual ("UnityCam", DirectShow) | OBS Virtual Camera | PIOR (depende do OBS; própria só pós-E7; não testada — só E8) |
| R17 | Temporização do contato (5–10 / 3–5 s) | Igual | IGUAL (executado — teste de ciclo) |
| R18 | Dilatação da pupila (0,5–1,2×) | Igual | IGUAL (só código) |
| R19 | Fade de 0,5 s (passo 0,2/0,1 s) | Igual | IGUAL (executado — testes de fade) |
| R20 | Ângulo ±20° + compensação | Igual | IGUAL (executado indireto — trava medida no diagnóstico) |
| R21 | Deslocamento da íris (×0,25; 8/9/11) | Igual | IGUAL (executado — testes de centragem) |
| R22 | Máscara de 9 pontos por pálpebra | Igual | IGUAL (executado indireto — overlay medido) |
| R23 | Painel de configurações | Janela por seções | IGUAL (só código) |
| R24 | Painel de brilho | Sliders na janela | IGUAL (só código) |
| R25 | Botão "AICONTACT" (abre o site) | Não tem site | N/A |
| R26 | Botão de logout / mensagem de login | Não tem conta | FORA (conta) |
| R27 | Painel de debug `ModalButton` / Graph Config | Não tem | NÃO FAZER |

Contagem §3: IGUAL 25, DIFERENTE 0, PIOR 1 (R16), FORA/N/A/NÃO FAZER 7
(T2–T5, R25–R27). Total 33.

## §4 Os 5 pontos do §5 do RELATORIO_TESTE09 — atualização v3 (com números executados)

### 4.1 p90 fim a fim no limite — MEDIDO, DENTRO (sem janela; com janela só E8)

- Dele: gravação 1920×990 **@30 fps** (log de sessão na máquina do
  desenvolvedor, A1 §5). Não há número de ms/quadro dele no pacote.
- Nosso Rust, binário a213c4e3, bateria completa 28/28 rc=0
  (`RELATORIO_OVERLAY_PERFIL_V06.md`): médias por modo warp-puro **17,2** /
  warp **17,3** / geométrico **15,3** / overlay **14,5** ms; p90 médio 24,2 /
  24,9 / 21,6 / 21,7 ms; **0/7 vídeos acima de 33 ms no p90 em TODOS os
  modos** (v06 warp: 19,3/29,8 — era 23,9/35,8 antes do fix do resize);
  deteção idêntica (1,4 / 99,7 / 63,9 / 99,6 / 99,8 / 99,8 / 99,8%);
  0 trocas automáticas para geométrico; 0 linhas "Lento"; RSS 160,1–166,0 MiB.
- O que falta: **só o E8 fecha** o p90 COM janela no PC do Tony (aqui o
  loop é sem janela; no Python a janela única custava cauda nesta VM).

### 4.2 Overlay mais sutil que o warp — FECHADO NA MEDIDA (pós-`overlay_perfil`)

- Dele: o overlay **É** o produto dele; o site admite que 80% não notam.
- Nosso Rust, correção % medida (`RELATORIO_OVERLAY_PERFIL_V06.md`,
  contato forçado, denominador = detetados): overlay v02 **100,0%**,
  v03 **92,8%** (272/293), v04 **90,6%**, v05 **96,8%**, v06 **97,0%**
  (480/495), v07 **99,6%** (498/500) — igual ao warp em v03 (92,8%) e a
  0,4 pp em v07. Antes do `overlay_perfil=true`: v03 0,0%, v07 2,6%,
  v06 62,8%. O aviso "rosto pequeno" em overlay no v03 caiu de 100,0%
  para 7,2% (regra B10).
- Ressalva de método (honesta, do próprio relatório): o Rust conta "o
  corretor aplicou o desenho neste quadro" com o contato forçado ON; o
  Python contava "força média > 0,05" com o ciclo aleatório (~65% do
  tempo em contato). Os números não são diretamente comparáveis ao
  Python; são comparáveis entre modos do Rust.

### 4.3 Detecção nos vídeos de perfil (v01/v03/v07) — MEDIDO, RESTAURADA

- Dele: mesmo limite — "sweet spot" no FAQ; rolagem ±20°/±18°; pipeline
  em 3 modelos separados, total 3.975.097 B.
- Nosso Rust, bateria a213c4e3: v01 **1,4%** (7/500), v03 **63,9%**
  (312/488), v07 **99,8%** (499/500). O fix da deteção (nativa, não
  640×480 esmagado) restaurou v03 +54,9 pp e v07 +72,2 pp vs a C1
  (`RELATORIO_DETECCAO_FIX.md`: V1 só-resolução 100,0% v07 / 62,1% v03 /
  100,0% v05; hipóteses timestamps e cadência REFUTADAS com números).
  Contra o dump Python: v03 +3,9 pp, explicado pelo hold (19 quadros
  segurados); resto −0,2/−0,4 pp, dentro dos 2 pp da Fase 1.
- O que falta: nada aqui — aceitar o limite, igual ao AICONTACT. O E7
  mede o comportamento real com webcam.

### 4.4 Overlay fraco em luz fraca (v06) — MEDIDO, 97,0%

- Dele: `autoBrightness` só avisa; resto é slider manual.
- Nosso Rust: overlay v06 **97,0%** de correção (480/495) pós-fix
  (era 62,8% na bateria anterior, 54,0% no Python v1.2); o claro
  automático em luz fraca continua a ser nosso (vai além dele —
  decisão registada, não fingida como igual). A regra dele de luz foi
  medida: a 0,40–0,42 (v04) o aviso dispara (teste b11).

### 4.5 Resolução real e câmera virtual — PIOR (só E8 fecha)

- Dele: filtros Low 2 MP / Medium 3 MP / High 4 MP rodando no produto;
  câmera virtual própria embutida (DirectShow "UnityCam").
- Nosso Rust: os valores de filtro agora SÃO os dele (alta 2560×1600 =
  4,10 MP, `webcam.rs:85-87`) — mas sem webcam aqui nenhuma abertura
  nestas resoluções foi medida. Câmera virtual própria: pacote pronto
  (`teste-02/camera-virtual/`), nada compilado aqui; backend `obs`
  por defeito, desligada neste servidor (B15). Hoje dependemos do OBS.
- O que falta: **só o E8 fecha** (compilar e validar no Windows do Tony;
  medir 720p/1080p ao vivo; trocar o backend).

## §5 O DESCONHECIDO restante — 1 aberto

### 5.1 Escala do `distanceBuffer = 15` (centro do rosto) — ABERTO

Motivo: o valor 15 está em unidades do mundo Unity (MB 2297, lido na
A2), e a conversão mundo → tela depende da câmera ortográfica / canvas
da cena — dado que não está no pacote. O nosso usa 60 px a 640
(`centro_limite_px`, calibrado nos vídeos; `config.json:60.0`). Nenhum
número foi inventado. O aviso em si É medido (teste
`b9_centralize_o_rosto_taxa_nos_7_videos`, 56/56), mas a equivalência
15↔px continua sem prova. **Só fecha com teste ao vivo** (medir, no app
dele rodando, a quantos pixels de deslocamento correspondem os 15 — ou
aceitar o nosso limite calibrado, que já funciona). É o único
DESCONHECIDO restante da auditoria.

Os outros 2 desconhecidos da v1 FECHARAM na v2 e NASCERAM IGUAIS no
Rust: RGB das lentes (§5.1 da v2 — anel marrom #B46323, verde #B0B88F,
azul #B1C2D2, cinza #9CACAF, agora em `overlay.rs:80-83` com o
mecanismo por cima) e fator do `expandEyes` (§5.2 da v2 — aditivo
+0,25/+0,40 na esclera, +2,0 no offset, agora em `contato.rs:412-415`
e `overlay.rs:911-923, 963-967`).

## §6 Lista priorizada — o que falta para chegar perto da qualidade dele

### Medir aqui (sem E8) — a medição que falta

1. **Gravação 1920×990 por padrão (§1)** — o parâmetro nasceu IGUAL,
   mas NUNCA correu no Rust. Medir: correr a bateria (ou 2 vídeos,
   v06 incluído) com a gravação ligada e registar p90/média/descartes.
   No Python a gravação 1920 estourou o p90 (72,79 ms na v1.1); se no
   Rust também estourar, o padrão volta a ser decisão do Silvio com
   número na mão — não se declara fechado sem medir.
2. **Lentes na tela** — variar a lente (marrom/verde/azul/cinza) numa
   corrida e confirmar que a cor desenhada é a do anel (amostragem RGB
   na saída, sem copiar nada dele — só os nossos pixels).
3. **Respiração da pupila e fade ao vivo no loop** — os testes de
   unidade passam, mas não há medição da escala da pupila nem do alfa
   do fade quadro a quadro numa corrida real.
4. **Desligar dos indicadores após 5 s** — afirmar numa corrida longa
   que os dois avisos somem (o código diz que sim; ninguém mediu).

### Só o E8 fecha (PC do Tony, ao vivo)

5. **p90 da janela única (§4.1)** — o número que vale é no Xeon
   E5-2630 v3 com Windows nativo, com a janela aberta.
6. **Câmera virtual própria (§4.5)** — compilar/instalar/validar/trocar
   o backend. Hoje dependemos do OBS; a dele é embutida.
7. **Resoluções de filtro ao vivo** — abrir a webcam a 1920×1080 /
   2048×1536 / 2560×1600 e medir ms/quadro (aqui só o código existe).
8. **Teclas reais na janela** — Esc/X/A/S/E/G/R/K/N premidas de verdade
   (a lógica está testada; o premir real, não).
9. **Escala do `distanceBuffer` (§5.1)** — único DESCONHECIDO restante.
10. **Validação final ao vivo** — claro automático com luz real, p90
    com 3 corridas, compatibilidade da câmera virtual, detecção em
    perfil com webcam de verdade.

### Decidido e fechado — não reabrir sem número novo

- Embalagem única `face_landmarker.task` (decisão documentada em
  `config.rs:24-30` e `deteccao.rs:80` — o crate só aceita o bundle);
  métrica do olho aberto DELE em 2D (a 3D existe; a Fase 3 mede as
  duas); centragem −3 (com a ressalva da escala Unity→px);
  `expandEyes` aditivo; overlay em perfil LIGADO por defeito
  (decisão do Silvio ~23:31 — v03 0,0% → 92,8%, v07 2,6% → 99,6%);
  plano B em perfil mantido (decisão do Silvio ~23:31); gravação 1920
  desligada por padrão NO PYTHON (no Rust nasceu ligada — ver item 1);
  filtro "Alta" 2560×1600; overlay em perfil no Python desligado
  (não se aplica — o Rust ligou-o por ordem).
- Pagamento (trial/PayPal/IAP/Termos/conta), debug `ModalButton` e
  botão do site: **fora para sempre**, por decisão do Silvio.

## §7 Método, limites e o que NÃO foi feito

- Lido de verdade: `src/*.rs` (linhas citadas na §1) e `config.json`
  (o ficheiro real usado pelo binário); relatórios A1–A5 e
  `PARAMETROS_VERIFICADOS.md`; `AUDITORIA_PARIDADE_V2.md` (v2);
  `RELATORIO_BATERIA_FIX.md`, `RELATORIO_DETECCAO_FIX.md`,
  `RELATORIO_OVERLAY_PERFIL_V06.md` (execução, binários b9223acc e
  a213c4e3).
- Não foi feito (fora do escopo, como ordenado): nenhuma edição no
  programa; nenhum `cargo build/test` corrido por esta frente (os
  resultados citados já existiam); nenhuma execução do binário Rust
  por esta frente (para não haver contenção com as outras frentes — o
  coordenador faz um spot-check independente); nenhuma tentativa de
  executar o AICONTACT.exe (Windows/Unity, não corre neste Linux);
  nenhuma cópia de código, imagem, texto ou asset dele; nada em
  `~/workspace/upload-organizado/`; nada de pagamento; nenhum número
  inventado (o §5.1 fica aberto com o motivo).
- Limite desta auditoria: ela compara o nosso Rust contra o pacote
  dele (build 2025-10-01, v1.0.1 B2). Se o programa dele mudar de
  versão, a paridade precisa ser refeita nos pontos afetados. Os
  números de desempenho do nosso são desta VM (1,5 CPU, sem janela)
  salvo indicação — o E8 é o juiz final. Os parâmetros marcados
  SÓ CÓDIGO existem no código e passam nos testes de unidade onde
  indicado, mas não têm número medido a correr — não foram declarados
  como testados.
