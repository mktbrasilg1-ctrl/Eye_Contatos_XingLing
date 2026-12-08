# MAPA DO CÓDIGO RUST — onde encaixa o transplante de íris (Path A)

> Frente D3 — só leitura. Nada editado, nada compilado, nada corrido.
> Base lida: `~/workspace/prototipo-teste/teste-03/contato-visual/`
> (`src/*.rs`, `Cargo.toml`, `config.json` local). Data da leitura: 2026-12-07.
> Convenção: `ficheiro.rs:linha` = início da definição citada. O código aqui é
> nosso (transfusão Rust do Python v1.2); nomes de funções/linhas podem citar-se.

## 0. Mapa geral dos ficheiros

| Ficheiro | Linhas | Papel para o Path A |
|---|---|---|
| `src/lib.rs` | 19 | Regista os módulos (`pub mod …`); um novo `transplante.rs` tem de entrar aqui |
| `src/tipos.rs` | 137 | `Ponto`, `Quadro`, `Rosto`, `Modo`, `Lente`, `Medidas` — o contrato |
| `src/deteccao.rs` | 403 | Detector Face Landmarker (478 pontos) + fonte de vídeo por ficheiro (ffmpeg) |
| `src/contato.rs` | 609 | Índices dos olhos/íris, `diametro_iris`, `alvo`, `expandEyes`, máquina de contato |
| `src/correcao.rs` | 2560 | `Corretor::corrigir` — o dispatch dos modos; warp + geométrico + chamada ao overlay |
| `src/overlay.rs` | 1198 | `desenhar_overlay` — o desenho por camadas que o transplante mais reutiliza |
| `src/config.rs` | 331 | `Config` + `Default` + `carregar/salvar` + caminhos dos modelos |
| `src/main.rs` | 1684 | Loop principal: ler → detetar → corrigir → contorno → gravar → virtual → prévia; mede ms/frame |
| `src/ui.rs` | 1269 | Janela egui única: `DesejoUi`, tecla V, rádios do modo, secções |
| `src/cli.rs` | 254 | `--modo warp\|geometrico\|overlay\|desligado` |
| `src/webcam.rs` | 414 | Abertura da webcam; resolução de trabalho (640×480 por defeito) |
| `src/gravacao.rs` / `src/camera_virtual.rs` | 774 / 366 | Fora do caminho do Path A (gravar/saída já recebem o quadro corrigido) |
| `Cargo.toml` | 56 | Dependências (ver §5) |

---

## 1. Fluxo dos landmarks

### 1.1 Quantos pontos, de onde vêm

- **478 pontos por cara: 468 do mesh + 10 da íris.** `src/deteccao.rs:47-48`
  (`pub const N_LANDMARKS: usize = 478`), confirmado em `src/tipos.rs` e em
  `src/contato.rs:66-69`.
- **Modelo/crate:** `mediapipe = "=0.1.0"` (`Cargo.toml`), via
  `mediapipe::FaceLandmarker` — `src/deteccao.rs:83-111` (`Detector::novo`):
  `ModelSource::path(modelo)`, `.delegate(Delegate::Cpu)`,
  `.num_faces(1)`, confidências deteção/presença/tracking todas `0.5`
  (`Confidence::HALF` / `IouThreshold::HALF`), `.build_for_video()`.
- **Ficheiro do modelo:** o bundle `face_landmarker.task` (3.758.596 B).
  `src/config.rs:313-322` (`Config::caminho_modelo`): procura
  `modelos/face_landmarker.task` ao lado do programa e, se não existir, cai para
  `/home/hatch/workspace/prototipo-teste/teste-02/programa/modelos/face_landmarker.task`.
  **Não existe `modelos/` em `contato-visual/`** — neste servidor o bundle vem
  do teste-02. O bundle contém o detetor de curto alcance + mesh + íris
  (`src/deteccao.rs:24-30`); os 3 TFLite separados **não** podem ser carregados
  por este crate (rota tract não provada — decisão registada, não reabrir aqui).
- **Conversão para pixels:** `src/deteccao.rs:113-165` (`Detector::detectar`):
  `(p.x * largura, p.y * altura, p.z * largura)` — o `z` é profundidade relativa
  × largura, como no Python. Tipo devolvido: `Rosto = Option<Vec<Ponto>>`
  (`src/tipos.rs`, `Ponto { x, y, z: f32 }`).
- **Regras de uso:** detector novo por vídeo; timestamps em ms sempre crescentes
  (`max(ts, ultimo_ms + 1)`, `src/deteccao.rs:55-70, 140-146`); detector pertence
  a **uma só thread** (o loop principal) — regra B1 (`src/deteccao.rs:19-23`).

### 1.2 Os landmarks da íris 468–477 estão disponíveis? — SIM, mas sem nomes próprios

- Estão no vetor: `detectar` devolve **os 478 pontos todos**, sem filtrar; os
  índices 468–477 chegam ao `Corretor`/`overlay` dentro do `&[Ponto]`.
- **Só os centros têm nome.** A única tabela de olhos é, duplicada em dois
  ficheiros:
  - `src/contato.rs:93-94` e `src/overlay.rs:99-100`:
    `pub const OLHOS: [(usize, usize, usize, usize, usize); 2] =
    [(33, 133, 468, 159, 145), (362, 263, 473, 386, 374)]`
    — tuplo `(canto_a, canto_b, centro_íris, pálpebra_cima, pálpebra_baixo)`.
    Ou seja: **olho 0 (esquerdo): centro 468; olho 1 (direito): centro 473**.
  - `src/contato.rs:71-90` (`pub mod lm`) tem constantes para cantos (33/133/
    263/362), pálpebras (159/145/386/374), olho-aberto (190/133/159), centro do
    rosto (195), nariz (4), queixo (168) — **nenhuma constante para 469–477**.
- **Os 4 pontos do contorno da íris só são usados por offset `+1 … +4`:**
  - `src/contato.rs:305-323` (`diametro_iris(p, olho)`): com `i` = 468 ou 473,
    `d1 = |p[i+1] − p[i+3]|`, `d2 = |p[i+2] − p[i+4]|`, diâmetro = média(d1, d2).
    Isto é: esq. 469−471 e 470−472; dir. 474−476 e 475−477 (dois diâmetros).
  - Cópia idêntica em `src/overlay.rs:833-841` (função privada `diametro_iris`).
  - `src/overlay.rs:438-441` (`desenhar_overlay`): `r_iris` usa só
    `|p[iris_idx+1] − p[iris_idx+3]| / 2`.
- **Conclusão:** centro (`p[468]`/`p[473]`) e raio (`diametro_iris / 2`) já são
  calculáveis em qualquer ponto do pipeline; **não existe** nenhuma estrutura
  `Iris { centro, raio, pontos: [Ponto; 5] }`, nenhuma função que devolva os 5
  pontos de um olho, e nenhuma constante com os nomes 469–477. O código nunca
  distingue a direção de cada ponto do contorno (só os usa aos pares para os
  dois diâmetros) — ver lacuna L1 no §6.

### 1.3 Deteção no quadro nativo ou redimensionado? — NATIVO (relevante para amostrar a íris)

- `src/main.rs:911-941` (`Programa::detectar`): **a deteção corre sempre no
  quadro nativo** (`bruto`), por decisão medida na Fase 3 (detetar a 640×480
  derrubava a deteção: v07 26,6% → 100% na nativa; v03 8,6% → 62,1%;
  v05 81,8% → 100% — comentário em `src/main.rs:900-910`).
- Depois os pontos são escalados para o quadro de **trabalho** com
  `escalar_pontos` (`src/tipos.rs`, `fx = larg_trab / larg_nativa`,
  `fy = alt_trab / alt_nativa`).
- **Exceção opt-in:** `config.detectar_reduzido` (por defeito `false`,
  `src/config.rs:202-203` + `detectar_escala = 0.5`) deteta na metade do nativo
  e repõe a escala (`× 1/escala`) antes de escalar para o trabalho.
- **Tamanho de trabalho:** `src/main.rs:1537` + `src/webcam.rs:70,80-87`
  (`tamanho_resolucao`): por defeito `Resolucao::Nenhum` → **640×480**
  (Baixa 1920×1080, Média 2048×1536, Alta 2560×1600). O quadro de trabalho é
  normalizado em `src/main.rs:1122-1126` (`redimensionar_rgb`, bilinear).
- **Cadência:** `pular` (por defeito 1, `src/config.rs`) → deteção a cada
  `pular + 1` quadros (`src/main.rs:1147-1165`); sem rosto anterior deteta sempre.
  Entre deteções os pontos anteriores são reutilizados; o `Corretor` segura o
  último rosto por 0,25 s (`SEGURAR_ROSTO_S`, `src/correcao.rs:1781+`).
- **Implicação para o Path A (crítica):** o `corrigir` só recebe o quadro de
  **trabalho** (640×480) — `src/main.rs:1196`:
  `self.corretor.corrigir(&quadro, self.pontos.as_deref(), tempo_s)`.
  O quadro **nativo** (`bruto`) existe no loop (`src/main.rs:1106-1126`) mas
  **não é passado ao corretor**. Amostrar a textura real da íris a 640×480 é
  possível sem mudar a assinatura; amostrá-la na resolução nativa (mais pixels
  de íris, melhor transplante) exige passar o `bruto` (ou um recorte nativo) ao
  `corrigir` — ver lacuna L2 no §6.

### 1.4 Quem consome os landmarks antes da correção

- `src/main.rs:1169-1189`: máquina de contato (`MaquinaContato::atualizar`,
  `src/contato.rs:467+`) com `olhos_abertos` da métrica DELE
  (`abertura_olho_dele`, `src/contato.rs:247-266`, landmarks 190/133/159,
  fecha > 90° / reabre < 85°).
- `src/correcao.rs:1781+` (`Corretor::corrigir`): exige `p.len() >= 478`,
  calcula `largura_olho`, `distancia_centro` (landmark 195), `rolagem_cabeca`
  (4/168), `leitura_olhar` (`src/contato.rs:329-376`, devolve
  `LeituraOlhar { olhar, cabeca, olhos_abertos, diametro_iris, largura_olho }`).

---

## 2. Os 3 modos de correção atuais

### 2.1 Onde o modo vive e como é escolhido

- **Enum:** `src/tipos.rs:68-78`
  ```rust
  pub enum Modo { Warp, #[serde(alias = "geometric")] Geometrico, Overlay, Desligado }
  ```
  (`serde(rename_all = "snake_case")` — em `config.json` grava-se
  `"warp" | "geometrico" | "overlay" | "desligado"`; o `config.json` local
  atual tem `"modo": "warp"`.)
- **Config:** `Config.modo` (`src/config.rs:77`, defeito `Modo::Warp`,
  `src/config.rs:215`); `Config::carregar` (`src/config.rs:289-301`) repõe
  `Warp` se o modo lido for inválido — **qualquer variante nova tem de ser
  aceite aqui, senão volta a Warp em silêncio**.
- **Ciclo de tecla V:** `src/ui.rs:140-145` (`MODOS_ORDEM: [Warp, Geometrico,
  Overlay, Desligado]`) + `src/ui.rs:677-682` (`Key::V` avança no ciclo).
- **Rádios na janela:** `src/ui.rs:1002-1006`, secção **"Contato"**
  (`CollapsingHeader`, `src/ui.rs:958-1030`, `default_open(true)`):
  `Warp (modelo) (V)` / `Geométrico (leve) (V)` / `Overlay (olhos AR) (V)` /
  `Desligado (V)` — ligados a `DesejoUi.modo` (`src/ui.rs:193-194`).
- **CLI:** `src/cli.rs:107-114` (`modo_de_texto`: `warp | geometric |
  geometrico | overlay | desligado | off`) e ajuda em `src/cli.rs:69`.
- **Aplicação do desejo:** `src/main.rs:606-625` (`aplicar_desejo`): se o modo
  pedido for Warp e `warp_existe == false`, força Geometrico (B18) e repõe o
  desejo na UI; senão `self.cfg.modo = desejo.modo`. Arranque:
  `src/main.rs:1553-1560` (mesma regra).
- **Nomes para exibição:** `src/main.rs:514-520` (`nome_modo`) e
  `src/ui.rs:1193-1198` (texto do Estado) — ambos `match` exaustivos sobre
  `Modo`; `src/correcao.rs:1724-1730` (`estado_texto`) também.

### 2.2 Dispatch — o ponto único de entrada

`src/correcao.rs:1781` — `Corretor::corrigir(&mut self, quadro: &Quadro,
p: Option<&[Ponto]>, tempo: f64) -> Quadro` (devolve um quadro novo, não altera
o original). Por olho (`for i in 0..2`, `src/correcao.rs:2060+`):

1. Calcula `alvo` (força-alvo) a partir de olho aberto / oclusão / temporizador;
   rampa de força de 150 ms (`RAMPA_FORCA_S`, `src/correcao.rs:1990+`,
   `forca_atual[i]`).
2. Se `forca < 0,005` ou (warp/geométrico e `giro < 0,05`): **não aplica** —
   e é aqui que dispara o **plano B** (`src/correcao.rs:2105-2135`):
   - modo Warp/Geométrico + `cfg.overlay_plano_b` + olho aberto + íris válida
     → `desenhar_overlay_olho(..., 0.7, 1.0)`; conta `vezes_plano_b`;
   - modo Overlay + `cfg.overlay_perfil` + cabeça travada → overlay a 0,7;
     conta `vezes_overlay_perfil`.
3. Senão, o `match` (`src/correcao.rs:2136-2155`):
   ```rust
   match modo {
       Modo::Overlay     => { desenhar_overlay_olho(..., f, alfa_fade); true }
       Modo::Geometrico  => self.girar_geometrico(...)
       Modo::Warp        => self.girar_olho(...).unwrap_or_else(girar_geometrico) // B18
       Modo::Desligado   => false, // inalcançável — Desligado sai antes, :2051
   }
   ```
   `Modo::Desligado` tem saída antecipada em `src/correcao.rs:2051-2058`
   (devolve o quadro como está, `forca_atual = [0,0]`).
4. O contorno do rosto (36 pontos, A75) **não** é desenhado aqui: é o loop que o
   desenha depois de `corrigir` (`src/main.rs:1223-1228`,
   `overlay::desenhar_contorno`, `src/overlay.rs:739-760`).

### 2.3 Warp — `girar_olho` + `warp.onnx`

- Entrada: `src/correcao.rs:2172-2352` (`fn girar_olho`). Geometria:
  `caixa_olho_geometria` (`src/correcao.rs:404-470`, `GeometriaOlho` em
  `:388-398`: `x0,y0,x1,y1, origem, cruz, desce, largura, altura` — caixa
  96×64, `FRACAO_CANTOS = 0.55`, margem ±2 px, rejeita se < 8 px ou eixo < 10 px).
- Recorte: `recortar_entrada` (`src/correcao.rs:472-509`): amostra bilinear a
  192×128 e reduz por média 2×2 → `[1,3,64,96]` RGB 0–1 (NCHW). O olho direito
  é espelhado (`espelhar_entrada`, `:511-524`).
- Inferência: `inferir_warp` (`src/correcao.rs:772-810`): entradas `img [1,3,64,96]`
  e `turn [1,2]`; saídas `flow [1,2,64,96]` + `bright [1,1,64,96]` →
  `MapaFluxo` 64×96×3 (canais flow_x, flow_y, bright), `src/correcao.rs:114-190`.
- Aplicação: `aplicar_mapa` (`src/correcao.rs:851-940`): remap com máscara
  `borda(pu) × borda(pv)`, fluxo a metade, brilho × 255, mais resíduo opcional
  e camada de reflexo (`levantar_reflexo`, `:1072-1188` — retira o glint antes
  de deformar e repõe-no depois, a seguir metade do movimento da íris).
- Otimizações: `reusar_mapa` (`cfg.reusar_mapa_giro = 2,0°`,
  `reusar_mapa_forca = 0,05`) salta a inferência; mistura 25–100% com o mapa
  anterior anti-tremeluzir; buffers reutilizados (B4 — nada alocado no caminho
  quente; campos `entrada_warp`, `buf_mapa`, `mapas[2]` em `Corretor`,
  `src/correcao.rs:1219-1360`).
- Falha → geométrico (B18): sem `warp.onnx` ou sem ONNX Runtime, `sessao_warp
  = None` (`Corretor::novo`, `src/correcao.rs:1360-1420`) e o warp cai para o
  geométrico, com aviso uma só vez.
- **Atenção — nome parecido, coisa diferente:** existe já uma função
  `inferir_redesenho` (`src/correcao.rs:812-849`) e uma sessão
  `sessao_redesenho` (`meu_modelo.onnx`, entradas `movido/original/giro`,
  saída `residuo [1,3,64,96]`) — é a **rede pessoal residual por cima do warp**,
  não o transplante de íris. E, na prática, está inerte: `meu_modelo.onnx`
  **não existe** em `contato-visual/modelos/` (a pasta nem existe) nem em
  `teste-02/programa/modelos/` (só `face_landmarker.task`, `warp.onnx` e os
  dois `blaze_face_*.tflite`). `usar_redesenho` nasce `true`
  (`src/correcao.rs:1621-1627`, `definir_usar_redesenho`), mas sem o ficheiro
  a sessão fica `None`.

### 2.4 Geométrico — `girar_geometrico` + `aplicar_geometrico`

- `src/correcao.rs:2354-2400` (`girar_geometrico`) → `src/correcao.rs:948-1006`
  (`aplicar_geometrico`): move a íris como um **disco rígido**.
- Deslocamento: `(alvo − centro_iris) × forca`, travado a `0,35 × largura_olho`
  (`DESLOC_TETO` equivalente); se < 0,5 px conta como aplicado (B10).
- Peso por pixel: elipse `raio_x = raio × 1,9`, `raio_y = raio × 1,6`,
  `peso = 1 − suavizar_subida(dist, 0,7, 1,0)`; amostra atrás do deslocamento
  (`amostrar_u8_caixa`, `:366-403`, borda da caixa replicada).
- Alvo comum aos 3 modos: `alvo_iris` (`src/correcao.rs:1015-1063`): centro
  calibrado (`centro_iris_cal`) ou, sem calibrar, meio do olho subido por
  `camera_acima` (10°); devolve `(alvo, raio, comp)` com
  `raio = diametro_iris × 12,0/11,7 / 2`.
- A rede pessoal **não** se aplica aqui (treinada sobre o warp).

### 2.5 Overlay — delega para `overlay.rs`

- `src/correcao.rs:2401-2430` (`desenhar_overlay_olho`): monta o
  `ContextoOverlay` (rolagem, `giro_caixa`, `pupila_escala`,
  `centro_iris_cal`, `aviso_luz_baixa`, `desloc_centrado` — este último é a
  **fonte única** da centragem, calculado em `contato::deslocamento_centrado`)
  e chama `overlay::desenhar_overlay` (`src/overlay.rs:369`). Detalhe no §3.
- O overlay é também o **plano B** do warp/geométrico (§2.2 passo 2) e o modo
  de perfil (§2.2). A respiração da pupila só corre no modo Overlay
  (`src/correcao.rs:1997-2009`); o temporizador Semi/pausa só tem efeito no
  Overlay (`src/correcao.rs:2078-2086` e `src/contato.rs:463+`).

---

## 3. O que o overlay já faz (reutilizável pelo transplante)

### 3.1 Assinatura e contexto

- `src/overlay.rs:369-386`:
  `pub fn desenhar_overlay(saida: &mut Quadro, quadro: &Quadro, p: &[Ponto],
  olho: usize, forca: f64, alfa: f64, cfg: &Config, ctx: &ContextoOverlay)`.
  Pré-condições: `olho ≤ 1`, `p.len() >= 478`, mesmas dimensões; sai logo se
  `forca < 0,05` ou `alfa <= 0`.
- `ContextoOverlay` (`src/overlay.rs:144-186`): `rolagem`, `giro_caixa`,
  `pupila_escala`, `centro_iris_cal`, `aviso_luz_baixa`, `desloc_centrado`.
- Estado entre quadros **fora** do overlay, guardado no `Corretor`
  (`fade: [EstadoFade; 2]`, `pupila: [EstadoPupila; 2]`,
  `src/correcao.rs:1219+`).

### 3.2 Ordem das camadas (a dele, A12)

Cabeçalho `src/overlay.rs:20-24`: **esclera, íris, sombra, delineador,
máscara, pupila, glint, lentes**. No código (`desenhar_overlay`):

| # | Camada | Linhas | O que faz |
|---|---|---|---|
| 0 | Recorte + geometria | 389–471 | `caixa_olho` (`:782-830`, retângulo 96×64, `FRACAO_CANTOS 0,55`, +2 px), `ler_recorte_f32` (`:1171-1185`), `r_iris` (`:438-441`, `\|p[i+1]−p[i+3]\|/2`), `ry` a partir das pálpebras, `centro_desenho = centro + desloc`, `mascara_olho` (`:879-950`) |
| 0b | Cor da esclera | 488–509 | Mediana dos pixels com `mascara > 0,5` e `dist_orig > 1,3 × r_iris`; fallback `[235,235,235]`; exige ≥ 5 pixels, senão sai (`dentro_iris < 5`, `:475-490`) |
| 1 | **Esclera** | 522–536 | Onde a íris saiu vira esclera: `peso = 1 − suavizar_subida(dist_orig/r_iris, 0,8, 1,0)` × cor amostrada × `brilho_esclera` |
| 2 | **Íris (pixels movidos)** | 537–575 | `amostrar_bilinear` do recorte em `(x−dx, y−dy)` (warpAffine BORDER_REPLICATE), peso de disco suave 0,8–1,0 r, × `brilho_iris`. **Isto é mover pixels — o que o Path A substitui por redesenhar.** Aro (nosso): escurece a borda do disco 0,85–1,0 r por ×0,85 (×0,7 em `claro_auto`) |
| 3 | **Sombra** | 580–597 | Faixa escura sob a pálpebra de cima, RGB `(30,35,40)`, peso ≤ 0,25 × máscara; só se `cfg.sombra` |
| 4 | **Delineador** | 598–626 | Polilinha dos 9 pontos da pálpebra de cima (`PALPEBRAS[olho][0]`), espessura `round(r_iris×0,12) ≥ 1`, blur `max(r_iris×0,15, 0,8)`, cor RGB `(20,25,30)`, peso 0,4 × máscara; só se `cfg.delineador` |
| 5 | **Máscara (composição)** | — / 717–734 | Não desenha nada por si: o alfa final é `mascara × forca × fade` (clamp 0–1); `saida = recorte×(1−a) + desenhado×a` |
| 6 | **Pupila** | 628–640 | Disco `r_pupila = r_iris × 0,45 × pupila_escala` (mín. 1 px), escurece por fator `0,45 + 0,55×brilho_pupila` (ou `0,30 + 0,70×` em `claro_auto`) |
| 7 | **Glint** | 642–658 | Ponto brilhante `(245,245,245)` em `(tx − 0,3r, ty − 0,35r)`, raio `max(r_iris×0,14, 1)` |
| 8 | **Lente** | 669–715 | Cor clara **por cima** da íris, só no anel 0,30–1,00 r (perfil: 0 até 0,30 r, sobe a 0,85 a 0,45 r, plano até 0,85 r, desce a 0 a 1,00 r), pesada pelo disco desenhado, sem tocar no glint; cor × `brilho_iris` |

Nota: pupila/glint/lente são desenhadas **dentro** do buffer `desenhado` antes
da composição final — portanto, na prática, também passam pelo alfa
`mascara × forca × fade`.

### 3.3 Valores que o transplante herda tal e qual

- **Deslocamento da íris desenhada:** `src/overlay.rs:400-423`:
  `desloc = (alvo − centro) × forca × FATOR_OLHAR (1,5)` (`:126`), somado ao
  `desloc_centrado` se `cfg.deslocamento_iris`, limitado a
  `DESLOC_TETO (0,35) × comp` (`:131`). O alvo vem de `alvo_iris`
  (`src/overlay.rs:846-877`, duplicado do de `correcao.rs:1015`).
- **Lentes:** `src/overlay.rs:80-94` — Marrom `(180,99,36) #B46323`, Verde
  `(176,185,143) #B0B88F`, Azul `(177,195,211) #B1C2D2`, Cinza
  `(156,172,176) #9CACAF`; `Lente::Real` = sem cor (`rgb_lente` devolve `None`).
  Enum `Lente` em `src/tipos.rs`; ordem do ciclo da tecla I em
  `src/ui.rs:131-138`; rádios em `src/ui.rs:873-877`.
- **Brilhos (dele):** íris 0,5 / esclera 1,0 / pupila 0,5
  (`src/config.rs:230-232`); `claro_auto_luz_fraca` põe íris 1,5 / esclera 0,7 /
  pupila 0,6 (`src/overlay.rs:510-520`). `brilho_auto` é **só aviso**
  (`luz_media < 0,5`, `src/overlay.rs:343-360`).
- **Fade 0,5 s (dele):** `EstadoFade` (`src/overlay.rs:190-245`) +
  `atualizar_fade` (`:307-341`): passo 0,2 a cada 0,1 s (5 passos), **sem clamp**
  (vai a 1,2 / −0,2); olho fecha → `Imediato` (alfa = 0 já); perde alinhamento
  → `Gradual`. O chamador passa `alfa.clamp(0,1)` ao desenhar.
- **Pupila respira:** `EstadoPupila` (`src/overlay.rs:248-304`): 0,5–1,2×,
  passo 0,01 a cada 0,1 s, limites sorteados por ciclo; só ativa com
  `cfg.pupila_respira && modo == overlay` (`src/correcao.rs:1997-2009`).
- **Máscara do olho:** `mascara_olho` (`src/overlay.rs:879-950`): polígono dos
  9+9 pontos das pálpebras (`PALPEBRAS`, `:104-115`), com fallback para elipse
  (`elipse_mascara`, `:952-984`); blur gaussiano `sigma = max(1,5, r_iris×0,2)`.
  `cfg.mascara_9_pontos = false` usa só a elipse.
- **expandEyes (aditivo, dele):** `src/contato.rs:411-413` —
  `EXPANDIR_X = 0,25`, `EXPANDIR_Y = 0,40`, `EXPANDIR_OFFSET = 2,0 px`;
  **a íris não muda de tamanho**; a esclera/máscara/delineador alargam.
  Ativo quando a íris está no terço de baixo do quadro e `cfg.expandir_baixo`
  (`src/overlay.rs:425`, `src/correcao.rs:1866-1869`,
  `src/contato.rs:392-405` `deve_expandir`).
- **Caixa do olho:** `96×64` (`CAIXA_LARG/CAIXA_ALT`, `src/overlay.rs:136-138`,
  os mesmos `LARG/ALT` de `correcao.rs:67-68`).
- **Utilitários de amostragem prontos:** `amostrar_bilinear`
  (`src/overlay.rs:1150-1169`, borda replicada), `ler_recorte_f32` (`:1171`),
  `mediana` (`:1187`), `suavizar_subida` / `limitar_vetor` (`:764-780`),
  `amostrar_u8` (`src/correcao.rs:264-291`, bilinear com clamp),
  `levantar_reflexo` (`src/correcao.rs:1072-1188`, separa o glint real antes
  de deformar — o transplante precisa de o preservar ou recriar, não de o
  borrar junto com a íris).

---

## 4. Pontos de extensão exatos para o Path A

Ordem sugerida (do contrato para a UI — cada ponto é um sítio que tem de mudar,
não uma sugestão vaga):

### E1. `src/tipos.rs:68-78` — nova variante do enum
```rust
pub enum Modo { Warp, Geometrico, Overlay, TransplanteIris, Desligado }
```
Nomear a variante (ex.: `TransplanteIris`, serde `"transplante_iris"` — ou o
nome que a Fase 1 fixar) e manter o `#[serde(alias = "geometric")]` do
Geométrico. **Todos os `match` exaustivos sobre `Modo` têm de a aceitar** —
são estes, verificados por grep:

| Sítio | Linhas | O que lá está |
|---|---|---|
| `src/correcao.rs` `estado_texto` | 1724–1730 | nome do modo no texto de estado |
| `src/correcao.rs` `corrigir` (dispatch) | 2136–2155 | **o ramo novo: `Modo::TransplanteIris => self.girar_transplante(...)` ou `desenhar_transplante_olho(...)`** |
| `src/main.rs` `nome_modo` | 514–520 | nome para o status |
| `src/ui.rs` texto do Estado | 1193–1198 | nome para a UI |
| `src/config.rs` `Config::carregar` | 289–301 | validação — **adicionar a variante, senão um `config.json` com o modo novo volta a Warp** |
| `src/cli.rs` `modo_de_texto` + ajuda | 107–114, 69 | aceitar o nome na linha de comando |

### E2. `src/config.rs` — flags do transplante (se houver parâmetros próprios)
- `Config.modo` já existe (`:77`); se o transplante tiver parâmetros (ex.:
  raio de amostragem, mistura esclera/íris, limiar de reflexo), acrescentar
  campos ao `struct Config` (`:49-190`), ao `Default` (`:196-276`) e à cópia
  campo-a-campo em `Corretor::atualizar_config` (`src/correcao.rs:1559-1610`)
  — **um campo novo no Config que não seja copiado ali nunca chega ao
  `Corretor` quando muda na UI**. (Os campos de fonte/câmara/gravação não são
  copiados de propósito; os do transplante seriam.)
- `Config::salvar`/`carregar` (`:289-311`) são genéricos (serde `#[serde(default)]`
  em tudo) — campos novos são retrocompatíveis por defeito.

### E3. `src/correcao.rs` — o ramo novo no `Corretor`
- **Dispatch:** `corrigir`, `src/correcao.rs:2136-2155` — o sítio onde o modo
  novo entra no loop por olho, com acesso a `forca_atual[i]`, `fade[i]`,
  `pupila[i]`, `giro_caixa`, `centro_iris_cal`, `alvo_iris` e `olho_coberto`.
- **Função nova** (espelho de `girar_geometrico` `:2354-2400` /
  `desenhar_overlay_olho` `:2401-2430`): ex.
  `fn desenhar_transplante_olho(&mut self, saida, quadro, p, i, forca, alfa,
  giro_caixa) -> bool`, a devolver `true` quando aplicou (para
  `corrigiu_neste_quadro` e para o aviso B10 de rosto pequeno não disparar
  em falso, como o geométrico já faz).
- **Decisões a registar na Fase 1** (não estão no código):
  - O temporizador Semi/pausa e a respiração da pupila, hoje **só no Overlay**
    (`:1997-2009`, `:2078-2086`), aplicam-se ao transplante?
  - O **plano B** (`:2105-2135`) continua a desenhar overlay quando o
    transplante não aplica, ou o transplante passa a ser o plano B do
    warp/geométrico? Hoje o plano B chama `desenhar_overlay_olho` por nome.
  - O `auto_geometrico` (`src/main.rs:979-995`: ms médio > 40 ms com Warp
    → Geometrico, uma vez por sessão) deve incluir/excluir o transplante?
  - `Estatisticas` (`src/correcao.rs:1189-1218`, lida por `estatisticas()`,
    `:1666-1708`): acrescentar `vezes_transplante: u64` (espelho de
    `vezes_plano_b` / `vezes_overlay_perfil`) para a Fase 3 medir.
- **Onde pôr o desenho:** duas opções, ambas com precedente no código —
  (a) **novo ficheiro `src/transplante.rs`** (recomendado: o overlay vive
  separado do corretor pelo mesmo motivo), com `pub fn desenhar_transplante`
  de assinatura gémea de `overlay::desenhar_overlay`, e registo em
  `src/lib.rs:9-19`; (b) dentro de `src/overlay.rs`, como segunda função
  pública. Não pôr o desenho inline em `corrigir` — o ficheiro já tem 2560
  linhas e o desenho do overlay foi separado de propósito
  (`src/correcao.rs:27-29`).

### E4. `src/ui.rs` — janela de controle
- **Rádio novo** na secção "Contato" (`src/ui.rs:1002-1006`), a seguir ao
  Overlay: `ui.radio_value(&mut desejo.modo, Modo::TransplanteIris,
  "Transplante de íris (V)")` — o rótulo exato é decisão de UI.
- **Tecla V:** `MODOS_ORDEM` (`src/ui.rs:140-145`, `[Warp, Geometrico,
  Overlay, Desligado]`) tem de passar a 5 elementos; o ciclo em
  `src/ui.rs:677-682` é genérico (`(i + 1) % len`) e não precisa de mudar.
- `DesejoUi.modo` (`src/ui.rs:193-194`), `da_config` (`:258-297`) e
  `escrever_persistente` (`:299-330`) já transportam `Modo` — **não precisam
  de mudar** para um modo novo sem parâmetros. Sliders/checkboxes próprios do
  transplante (se os houver) iriam para uma secção nova ou para "Cor da íris
  (lentes)" (`:869-878`) / "Brilho dos olhos (overlay)" (`:880-896`).
- Secções existentes (para referência): Fonte de vídeo `:831`, Cor da íris
  `:869`, Brilho `:880`, Resolução `:897`, Tela dividida `:941`, Contorno
  `:951`, Contato `:958`, Temporização `:1031`, Calibração `:1061`,
  Proteções `:1080`, Câmera `:1088`, Câmera virtual `:1117`, Centro e olhar
  para baixo `:1148`, Prévia e saída `:1159`, Estado `:1177`.

### E5. `src/main.rs` + `src/cli.rs` — o resto do caminho
- `src/main.rs:606-625` (`aplicar_desejo`): o modo novo passa por aqui sem
  código novo, **salvo** se precisar de uma guarda tipo B18 (ex.: sem
  pré-requisito, cair para outro modo com aviso).
- `src/main.rs:1028-1030` (`texto_status` usa `nome_modo`) e
  `src/main.rs:1600-1611` (linha de arranque) — nomes, ver E1.
- `src/cli.rs:69,107-114` — aceitar o modo novo em `--modo`.
- **Testes:** espelhar o padrão existente — `tests/correcao_bateria_warp.rs`,
  `tests/correcao_bateria_geometrico.rs`, `tests/correcao_bateria_overlay.rs`
  (baterias por modo) + `tests/unidades.rs`. Um `tests/correcao_bateria_transplante.rs`
  é o sítio natural da medição da Fase 3.

### E6. Reutilização direta (não reinventar)
| Precisa o transplante de… | Já existe em… |
|---|---|
| Centro + raio da íris | `contato::diametro_iris` (`contato.rs:305`), `overlay::diametro_iris` (`overlay.rs:833`, privada — duplicada; a unificação está pendente, `correcao.rs:44-46`) |
| Para onde a íris deve ir | `correcao::alvo_iris` (`:1015`) / `overlay::alvo_iris` (`:846`) — mesma fórmula, duplicada |
| Caixa do olho 96×64 + geometria | `correcao::caixa_olho_geometria` (`:404`, devolve `GeometriaOlho` com eixos) / `overlay::caixa_olho` (`:782`, só o retângulo) |
| Recorte f32 + amostragem bilinear | `overlay::ler_recorte_f32` (`:1171`), `overlay::amostrar_bilinear` (`:1150`), `correcao::amostrar_u8` (`:264`) |
| Máscara da pálpebra (9 pts / elipse) | `overlay::mascara_olho` (`:879`), `PALPEBRAS` (`:104`), `elipse_mascara` (`:952`) |
| Cor da esclera amostrada | bloco em `overlay.rs:488-509` (mediana fora da íris) |
| Fade / pupila / brilhos / lentes | `overlay::EstadoFade` (`:190`), `EstadoPupila` (`:248`), `rgb_lente` (`:86`), `ContextoOverlay` (`:144`) |
| Preservar o reflexo (glint) | `correcao::levantar_reflexo` (`:1072`) — separa o reflexo **antes** de deformar |
| Recorte alinhado 96×64 p/ modelo | `correcao::recortar_entrada` (`:472`) — se o transplante vier a usar ONNX |
| Não alocar no caminho quente | padrão B4 do `Corretor` (`:1219+` buffers reutilizados); notar que `desenhar_overlay` **aloca** por olho e por quadro (`recorte.clone()`, `mascara`, `dist_*`) — o transplante deve decidir de que lado fica |

---

## 5. Dependências e medição de ms/frame

### 5.1 Dependências (`Cargo.toml`, versões pinadas onde indicado)
- `mediapipe =0.1.0` — deteção/landmarks (única fonte de landmarks; §1).
- `ort =2.0.0-rc.15` (`load-dynamic`, `ndarray`, `std`, `api-31`) +
  `ndarray =0.17` — ONNX Runtime para `warp.onnx` (e para `meu_modelo.onnx`,
  hoje ausente). `ORT_DYLIB_PATH` tem de apontar para
  `~/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0`
  (o download padrão do `ort-sys` é bloqueado, cdn.pyke.io 403).
- `nokhwa =0.10.11` (`input-native`) — webcam (MediaFoundation no Windows).
- `egui =0.38.0` / `eframe =0.38.0` — janela única.
- `virtualcam =1.0.0` — câmara virtual (licença AGPL-3.0, decisão pendente —
  ver `CAMERA_VIRTUAL_LICENCA.md`; não é tema desta frente).
- `serde / serde_json` — `config.json`. `libc =0.2` — SIGINT.
- **Não há:** OpenCV (`opencv`/`cv2`) em lado nenhum do Rust — todo o desenho
  é manual (Bresenham, `fillPoly`/`polylines`/`GaussianBlur` reimplementados
  em `overlay.rs:986-1149`); não há crate `image`, nem `tract` (mencionado só
  como rota não provada), nem `rand` (há `RngSimples`, xorshift64*, em
  `src/contato.rs:133-181`).

### 5.2 Como o programa mede ms/frame hoje
- **Loop (`src/main.rs:1070-1340`, `Programa::rodar`):** `t0 = Instant::now()`
  **depois** de ler o quadro (a espera pela câmara não conta,
  `src/main.rs:1106-1113`); `ms = t0.elapsed()` no fim do quadro
  (`:1259-1271`).
- **Médias:** `ema` (`src/main.rs:495-502`): `atual×0,9 + novo×0,1`;
  `ms_medio` (total), `ms_rosto_medio` (só deteção, timer `t_det`, `:1150-1165`)
  e `ms_corr_medio` (só correção, timer `t_corr`, `:1191-1230`).
- **p90:** `p90()` (`src/main.rs:504-513`) sobre `amostras_ms` (máx. 600,
  ao encher descarta metade, `:1263-1265`); mesma fórmula em `gravacao.rs`.
- **Estrutura:** `Medidas { ms_quadro, ms_media, ms_p90, quadros, detectados }`
  (`src/tipos.rs`), escrita na UI por `escrever_status` (`src/ui.rs:432`) e
  na linha de estado (`src/main.rs:1020-1035`: `"{:.0} ms (rosto {:.0} +
  corrige {:.0})"`).
- **Limiares automáticos:** `AUTO_PULAR_LENTO_MS = 28,0` / `RAPIDO = 15,0`
  (janela 60 quadros, `:146-148`) ajustam `pular`; `AUTO_GEOMETRICO_MS = 40,0`
  (`:149`) troca Warp → Geometrico uma vez por sessão (`:979-995`).
  Orçamento de referência: **< 33 ms/quadro**.
- **Contadores por modo:** `Estatisticas` (`src/correcao.rs:1189-1218`:
  `vezes_reuso`, `vezes_plano_b`, `vezes_overlay_perfil`, `vezes_expandir`, …),
  lida pela Fase 3 via `Corretor::estatisticas()` (`:1666-1708`).
- **Para a Fase 3 (transplante):** o que já existe mede total / rosto /
  correção, **mas não separa por modo nem por olho** — para comparar o
  transplante com warp/geométrico/overlay no mesmo protocolo será preciso
  (a) um contador `vezes_transplante` em `Estatisticas` e/ou (b) um timer
  próprio dentro do ramo novo de `corrigir` (o `t_corr` atual agrega o modo
  ativo com o plano B e o contorno fora dele). O protocolo de bateria por
  modo já existe em `tests/correcao_bateria_*.rs` e em
  `medir_7_videos_3_modos.py` (na raiz do crate).

---

## 6. Lacunas — o que falta hoje para o Path A

| # | Lacuna | Onde dói | O que é preciso acrescentar |
|---|---|---|---|
| L1 | **Íris sem identidade própria.** Só os centros (468/473) têm nome; 469–477 só existem como `i+1 … i+4` dentro de `diametro_iris`. Não há função que devolva os 5 pontos, o centro + raio juntos, ou a elipse da íris; não há validação de que os 5 pontos formam uma íris sã. | `contato.rs:93-94`, `contato.rs:305-323`, `overlay.rs:833-841` | Um helper (ex. em `contato.rs`, junto a `diametro_iris`): `iris_pontos(p, olho) -> [Ponto; 5]` ou `struct Iris { centro, raio, pontos }`, + constantes `IRIS_ESQ_*`/`IRIS_DIR_*` no `mod lm`. Decidir também o que cada ponto 469–472 significa geometricamente (o código atual só os usa aos pares, sem direção atribuída). |
| L2 | **O corretor não vê o quadro nativo.** `corrigir` recebe só o quadro de trabalho (640×480); o nativo (`bruto`) morre no loop. A íris a 640×480 tem poucos pixels para amostrar textura real. | `main.rs:1196` vs `main.rs:1106-1126` | Ou (a) amostrar no quadro de trabalho (sem mudar assinaturas; aceitar a resolução), ou (b) passar o quadro nativo + fatores de escala a `corrigir`/`desenhar_transplante` e mapear os landmarks nativo↔trabalho (o inverso de `escalar_pontos`). A deteção já corre no nativo (§1.3) — os landmarks nativos existem antes da escala. |
| L3 | **Não há amostragem de textura da íris.** Existe amostragem de cor da **esclera** (mediana, `overlay.rs:488-509`) e do **reflexo** (`levantar_reflexo`), mas nada que recorte a íris real (disco centrado em 468/473, raio `r_iris`) para a re-renderizar noutro centro. | `overlay.rs:488-575` | Função nova de amostragem do disco da íris (bilinear, com máscara circular e exclusão do glint/pupila), a construir sobre `ler_recorte_f32` + `amostrar_bilinear` + `mascara_olho`. |
| L4 | **Não há preenchimento da área vacada.** O overlay resolve-o pintando esclera amostrada (§3.2 camada 1) — mas fá-lo **antes** de mover a íris, no mesmo recorte. O transplante precisa da mesma ordem (esclera primeiro, íris redesenhada depois) e de decidir o que acontece quando a íris nova cobre pálpebra/cantos. | `overlay.rs:522-575` | Reutilizar a camada 1 (esclera) como base; validar o aspeto quando o deslocamento é grande (o teto atual é 0,35 larguras de olho). |
| L5 | **Não há modo novo em lado nenhum.** Nem enum, nem config, nem UI, nem CLI, nem dispatch, nem estatísticas, nem testes. | §4 (E1–E5) | E1–E5, por essa ordem. |
| L6 | **Duplicações que o transplante vai herdar se copiar o sítio errado.** `OLHOS`, `diametro_iris`, `alvo_iris` e `caixa_olho(_geometria)` existem em **duas** cópias (`contato.rs`/`overlay.rs`/`correcao.rs`) — a unificação está pendente (`correcao.rs:44-46`). | `contato.rs:93`, `overlay.rs:99`, `overlay.rs:833`, `correcao.rs:1015` | O transplante deve importar de **um** sítio (recomendado: `contato.rs` para índices/diâmetro, `correcao.rs` para `alvo_iris`/`GeometriaOlho`) e não criar uma terceira cópia. |
| L7 | **A rede pessoal (`meu_modelo.onnx`) não existe em disco.** O único precedente de "redesenho" no código é um resíduo ONNX por cima do warp — e está inerte por falta do ficheiro. Não confundir com o Path A (que é amostragem + re-renderização, sem modelo novo). | `correcao.rs:744-753, 812-849` | Nada a fazer para o Path A; só não assumir que `sessao_redesenho` existe. Se um dia o transplante usar ONNX, o padrão de sessão é `criar_sessao` (`:755-770`, 1 thread intra/inter-op). |
| L8 | **Medição sem desagregação por modo.** `ms_corr_medio` agrega o modo ativo; não há tempo por olho nem por modo. | `main.rs:1191-1230`, `correcao.rs:1189-1218` | Contador + (idealmente) timer próprio no ramo novo; bateria nova `tests/correcao_bateria_transplante.rs` no protocolo dos 7 vídeos. |
| L9 | **Landmarks com cadência menor que os quadros.** Com `pular = 1`, a deteção corre de 2 em 2 quadros e os pontos são reutilizados; o transplante amostra textura com landmarks potencialmente de 1 quadro atrás (mais o hold de 0,25 s). | `main.rs:1147-1165`, `correcao.rs:1781+` | Aceitar (o overlay/warp vivem com o mesmo), ou forçar `pular = 0` no modo transplante — decisão da Fase 1, com custo medido em ms. |

---

## 7. Formato final

### Feito
- Lido o programa Rust em `~/workspace/prototipo-teste/teste-03/contato-visual/`
  (`src/*.rs`, `Cargo.toml`, `config.json` local) — só leitura, sem edições,
  sem compilar, sem correr o binário.
- Fluxo dos landmarks mapeado (§1): 478 pontos, `mediapipe` 0.1.0,
  `face_landmarker.task`, conversão para pixels, deteção no quadro nativo com
  escala para o trabalho 640×480; íris 468–477 presentes no vetor, centros
  468/473 nomeados, contorno só por offset.
- Modos atuais mapeados (§2): enum `Modo` (`tipos.rs:68`), escolha (config /
  tecla V / rádios / CLI), dispatch único em `Corretor::corrigir`
  (`correcao.rs:2136`), warp (`girar_olho`/`inferir_warp`/`aplicar_mapa`),
  geométrico (`girar_geometrico`/`aplicar_geometrico`), overlay
  (`desenhar_overlay_olho` → `overlay.rs`), plano B e fallback B18.
- Overlay dissecado (§3): ordem das 8 camadas com linhas, cores das lentes,
  `expandEyes` (+0,25/+0,40/+2,0), fade 0,5 s, pupila que respira, brilhos,
  máscara de 9 pontos — e a tabela do que o transplante reutiliza (§4 E6).
- Pontos de extensão exatos (§4 E1–E6): ficheiro:linha de cada sítio a mudar
  (enum, validação do config, dispatch, UI, CLI, estatísticas, testes).
- Dependências e medição de ms/frame (§5): `mediapipe`/`ort`/`ndarray`/
  `nokhwa`/`egui`/`virtualcam`/serde; sem OpenCV; EMA + p90 + `ms_rosto` /
  `ms_corr` separados; limiares 28/15/40 ms.
- Lacunas listadas (§6 L1–L9) com o sítio exato e o que falta acrescentar.
- Entrega escrita em
  `~/workspace/prototipo-teste/teste-03/redesenho-fase1/MAPA_CODIGO_RUST.md`
  (este ficheiro).

### Não encontrado e motivo
- **Nenhuma estrutura/função da íris além de centro+diâmetro** — o código usa
  os 5 pontos só aos pares para o diâmetro; não há `Iris`, `iris_pontos` nem
  constantes 469–477 (L1). Motivo: o overlay e o geométrico só precisam de
  centro e raio.
- **`modelos/` em `contato-visual/`** — não existe; os modelos vêm do
  teste-02 por fallback em `config.rs:313-334`. Motivo: o crate espera os
  modelos ao lado do executável no PC do Tony.
- **`meu_modelo.onnx`** — não existe em `contato-visual/` nem em
  `teste-02/programa/modelos/`; a sessão de redesenho residual fica `None`
  (L7). Motivo: a rede pessoal nunca foi treinada/entregue.
- **Amostragem de textura da íris / redesenho generativo** — não existe
  (L3/L4); o overlay move pixels e o warp deforma pixels. Motivo: é
  precisamente o que o Path A vai criar.
- **Tempo por modo/olho** — não existe desagregação (L8). Motivo: a medição
  atual separa só rosto vs. correção.

### Problemas
- **Duplicações** (`OLHOS`, `diametro_iris`, `alvo_iris`, `caixa_olho`) em
  2 cópias cada — risco de o transplante copiar a cópia errada ou criar uma
  terceira (L6).
- **O quadro nativo não chega ao corretor** — a amostragem da íris em alta
  resolução exige mudar a assinatura de `corrigir` ou aceitar 640×480
  (L2). É a decisão arquitetural mais importante da Fase 1, antes de escrever
  o desenho.
- **Plano B e temporizador são específicos do overlay** — o transplante tem
  de decidir se herda esse comportamento ou se define o seu; hoje o código
  chama `desenhar_overlay_olho` por nome nesses caminhos (§4 E3).
- Nenhum problema de leitura: todos os ficheiros pedidos (`correcao.rs`,
  `contato.rs`, `config.rs`, `main.rs`, `ui.rs`, `Cargo.toml`, `deteccao.rs`,
  `tipos.rs`, `overlay.rs`, `cli.rs`, `webcam.rs`, `lib.rs`) existem e foram
  lidos. Nada foi mexido em `inspecao-broadcast/` nem no índice/checklist
  do Broadcast.
