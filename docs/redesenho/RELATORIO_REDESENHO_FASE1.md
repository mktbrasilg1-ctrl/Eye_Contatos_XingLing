# RELATÓRIO DE DESENHO — REDESENHO DOS OLHOS, FASE 1
## Path A: transplante de íris (motor de redesenho, programa Rust)

**Data:** 2026-12-07 (noite) / 2026-12-08
**Âmbito:** só desenho. Nada de código, nada de compilação, nada de protótipo, nada baixado, nada ao GitHub. Nada mexido em `inspecao-broadcast/` nem no índice/checklist do Broadcast.
**Ordem:** Silvio, 2026-12-07 ~21:33 — orientação FECHADA, criar o projeto. Broadcast continua em paralelo.
**Base:** D1 `redesenho-fase1/ENTRADAS_DESENHO.md` (geometria Broadcast + parâmetros AICONTACT + conclusões da pesquisa + 20 perguntas abertas); D2 `redesenho-fase1/PESQUISA_TRANSPLANTE_IRIS.md` (fontes novas: `gaze-effect`, Hsu et al. 2019, Mirada, Intel ECC-Net, 5 técnicas T1–T5); D3 `redesenho-fase1/MAPA_CODIGO_RUST.md` (fluxo dos landmarks, modos actuais, pontos E1–E6, lacunas L1–L9).
**Regra de leitura:** só parâmetros e metodologia mapeados; nenhum texto/código proprietário copiado. Números com fonte (ficheiro:item ou relatório). Tudo o que não foi medido está marcado como tal — **nunca se afirma como testado o que não foi**.
**Estado deste documento:** desenho para a Fase 3 (implementação + medição). Não é prova de nada; é o plano contra o qual a Fase 3 se mede.

## Decisões tomadas neste desenho (resumo — detalhe nas secções)

| # | Decisão | Secção |
|---|---|---|
| D-01 | **L2 resolvida:** o transplante amostra a textura da íris a partir do **quadro nativo** (referência sem cópia + landmarks nativos, passados como parâmetro opcional a `corrigir`); renderiza/compõe no quadro de trabalho 640×480 (caixa 96×64 por olho). Se o nativo não estiver disponível, cai para amostragem no quadro de trabalho (mesma função, fonte seleccionável por config). | §3(a), §4 |
| D-02 | **Feather:** feather linear suavizado (curva smoothstep em S) na largura do halo mapeado, v1. **Poisson adiado:** só se a costura for visível com smoothstep a s=3. | §3(f) |
| D-03 | **Inpainting:** **nenhum modelo neural na v1 do Path A.** Área vacada = esclera amostrada + preenchimento por difusão leve nosso (tipo Telea, sem modelo). MI-GAN/LaMa só como segunda linha, se a medição mostrar costura. | §3(d) |
| D-04 | **Glint:** separa-se o reflexo antes de amostrar (padrão `levantar_reflexo`) e volta a desenhar-se um glint sintético na posição relativa do overlay. Não se copiam píxeis de glint. | §3(b)(c) |
| D-05 | **Gating:** conservador, por olho e por quadro; quando falha, **passa o original** nesse olho. Nunca se congela um olho aberto antigo quando o olho fecha. | §3(g) |
| D-06 | **Estabilização temporal:** reutiliza rampa de força 150 ms + fade 0,5 s; acrescenta One Euro só sobre centro + raio da íris (constantes = ponto de partida por medir). | §3(h) |
| D-07 | **Herança:** pupila a respirar 0,5–1,2×, fade 0,5 s, lentes (tint sobre a íris amostrada) e temporizador Semi 5–10 s / 3–5 s aplicam-se ao transplante. | §3(i) |
| D-08 | **Plano B:** não muda na v1 — continua a ser overlay a 0,7 para warp/geométrico. O transplante **não** passa a ser o plano B do warp; em modo transplante, olho com gate fechado passa o original. | §3(i), §4 |
| D-09 | **expandEyes:** mantém-se o comportamento actual do Rust, mas as constantes +0,25x/+0,40y são **nossas** (interpretação de unidades Unity), não mapeadas do AICONTACT — ver correcção no §2.4. | §2.4 |
| D-10 | **Centros dos olhos:** hipótese de trabalho = média de **4 pontos sem cantos** (CHECKLIST R41-O7); confirmar em vídeo real. | §2.3 |
| D-11 | **Quadro dador (calibração pessoal):** v2, atrás de flag, por defeito desligado. A v1 usa só a íris do quadro actual. | §3, §8 |
| D-12 | **Resíduo `inferir_redesenho` / `meu_modelo.onnx`:** fica inerte e intocado na v1; o nome "redesenho" não é reutilizado para o transplante. | §4.6 |
| D-13 | **Normalização pela pose:** v1 só correcção de rolagem (o que o AICONTACT faz e o nosso código já tem); `solvePnP` 6DOF completo adiado, com gatilho de revisita definido. | §3, §8 |
| D-14 | **Deslocamento:** `(alvo − centro) × força`, tecto 0,35 × largura do olho. O `FATOR_OLHAR 1,5` do overlay **não** é herdado automaticamente — é constante de afinação do overlay; mede-se se o transplante precisa dele. | §3(c) |

---

## §1 Objectivo e âmbito

### 1.1 O que o Broadcast faz (o alvo)

O NVIDIA Broadcast corrige o olhar por **regeneração**: frame → detecção + 68 landmarks iBUG → pose 6DOF → normalização → corte de um patch único 256×64 (dois olhos juntos) → modelo (decoder) regenera os olhos a olhar para a câmara → transformada inversa → composição com feather do halo(s) → nó `blend-layer` terminal mistura as camadas de todos os efeitos (D1 §a.1; R54 OL-4, item 1723; R54 OL-3, item 1722). Custo do modelo: <5 ms por quadro em GPU via TensorRT; treino em ~4M imagens, 25% sintéticas (blog NVIDIA 2023-01-12, via D1 §a.4). O efeito trabalha dentro de um cone de ~20° pitch/yaw; fora do cone transita gradualmente para o olhar estimado e desliga-se; pestanejos e oclusões são detectados e preservam-se (D1 §a.4). A geometria (patch, halo, feather) vive **dentro do modelo fechado**, não no código que liga os parâmetros — o Core não faz geometria de olhos (D1 §a.3, correcção C618).

### 1.2 O que vamos fazer de forma diferente

Não temos o modelo dele, nem GPU RTX, nem os pesos — e a pesquisa confirmou que **não existe nenhum modelo generativo público, com pesos pré-treinados e licença permissiva (MIT/Apache/BSD), pronto a usar para redesenhar olhos em CPU** (D1 §c.1, CONFIRMADO; D2 §6). Por isso o Path A **não é um modelo**: é código nosso que **redesenha** os olhos com a textura real da pessoa — amostra-se a íris real do próprio quadro e re-renderiza-se centrada a olhar para a câmara, preenchendo a área vacada com esclera amostrada (D1 §c.3; D2 §5 T1–T5). É redesenho, não movimento de píxel: ao contrário do `warp.onnx` (que prevê fluxo + brilho e remapa píxeis — D1 §c.2) e do modo geométrico actual (que move a íris como disco rígido — D3 §2.4), o transplante **não estica** a íris: volta a desenhá-la noutro sítio, com a textura real, e preenche o que ficou vazio com esclera real. O brilho especular viaja com a íris (D2 T1) — ao contrário do warp, que o arrasta.

Diferenças assumidas, com honestidade:

| Aspecto | Broadcast | Path A (nosso) |
|---|---|---|
| Motor de regeneração | Decoder neuronal, GPU RTX, TensorRT, <5 ms | Amostragem + re-renderização, CPU, sem inferência nova |
| Conteúdo novo | Sintetiza esclera/pálpebra nunca vistas | **Não sintetiza conteúdo novo** — só re-arranja o que o quadro tem; em ângulo grande, olho fechado ou óculos fica aquém (D1 §c.3) |
| Patch | Único 256×64, dois olhos juntos | Por olho, caixa 96×64 (a que o código já tem — D3 §3.2), com máscara por olho |
| Normalização | Pose 6DOF completa | v1: só rolagem (D-13); 6DOF adiado |
| Halo/feather | Halo que cresce com a sensibilidade (estrutura provada; progressão linear = escolha nossa) | Mesma regra de largura do halo; curva smoothstep (escolha nossa, por validar) |
| Custo | <5 ms em GPU | Estimativa 2–4 ms em CPU, por medir (§5) |

O Path B (UNet 128×64 supervisionada, §6) é o passo que sintetizaria conteúdo novo — desenho apenas nesta fase.

### 1.3 Âmbito e limites

- **PC do Tony (o único alvo):** Windows 10, Xeon E5-2630 v3 (8 núcleos / 16 threads, 2,4/3,2 GHz, AVX2+FMA3 — correcção à premissa 6C/12T, D1 §c.4), 16 GB RAM, AMD RX 580 8 GB (Polaris/GCN 4, sem RTX/NPU/CUDA). **Motor: CPU, <33 ms/frame, ao vivo em reuniões, via OBS Virtual Camera.**
- **RX 580 só como acelerador opcional a medir depois** (D1 §c.8): DirectML é o candidato nº 1 a medir, mas não há prova pública de que ganhe do CPU num patch tão pequeno (contra-exemplo: DirectML numa RX 6600 foi 5,82×–59,93× mais lento que o CPU num LSTM pequeno). O Path A **não tem modelo para acelerar** — corre em CPU por definição. A medição DirectML só faz sentido quando houver modelo (Path B), e nessa altura segue a ordem: (1) DirectML via `ort` vs CPU; (2) NCNN+Vulkan se falhar; (3) resto só se 1 e 2 falharem.
- **Windows só.** Nada da versão Mac entra (ordem do Silvio, 2026-12-05 ~02:53).
- **O nosso programa é totalmente gratuito, sem pagamento** — o mapeamento do pagamento do AICONTACT diz-nos o que NÃO construir (MEMORY.md). O transplante não tem nenhuma camada de pagamento, trial ou subscrição.
- **Paridade com o AICONTACT:** mesma função, mesmas telas (excepto pagamento), mesmo comportamento e parâmetros — o transplante herda pupila, fade, lentes, temporizador e máscara dele (§3(i)).
- **Nada de código alheio:** as fontes do D2 (gaze-effect, Mirada, Hsu, MI-GAN, etc.) informam o desenho; **o nosso código é nosso**. Não se lê código GPL/LGPL/AGPL (regra A8); não se copiam reivindicações de patentes (Intel US 11.699.217; US 20240242458 — só referência de formulação). **Aviso de segurança (D2):** um fetch directo das páginas `gaze-effect`/Mirada foi assinalado pelo sistema como não tendo passado uma verificação de segurança — não se seguiu nenhum link nem se baixou nada disso; usam-se só os factos cruzados pela busca web. A licença BSD do checkpoint Hsu é **POR RE-VERIFICAR** no repo de origem antes de qualquer uso (D2 §2.2, 60%).
- **Não citar o "GazeGAN (CVPR 2022, Chen et al., NVIDIA)"** — esse paper não existe (D1 §c.7; D2 §3.9, 100%). O nome "GazeGAN" existe sim, mas é o do próprio Zhang et al. 2019 (arXiv:1906.00805).

---

## §2 Geometria

### 2.1 O patch e a largura do olho

| Parâmetro | Valor | Fonte |
|---|---|---|
| Patch do modelo (Broadcast) | **256×64 px, fixo, proporção 4:1**, dois olhos juntos, cortado do quadro normalizado pela pose 6DOF | R53-OLHOS.md OL-3 (85%); R45 item 1028 |
| Largura do patch | **W = 5w**, w = largura de um olho = \|36−39\| = \|42−45\| (índices iBUG) | R54 OL-4 (item 1723, POR INTEIRO 85%) |
| Altura do patch | **H = 1,25w** (= W/4; olho ≈ 0,5w de altura, sobra ≈ 0,375w de margem vertical em cima/em baixo) | R54 OL-4 (item 1723) |
| w no patch normalizado | **w ≈ 51 px** (256/5) | R54 OL-4 (item 1723) |
| Distância entre centros | **d ≈ 2w**; de canto externo 36 a canto externo 45 ≈ 4w, mais 0,5w de cada lado = 5w | R54 OL-4 (item 1723) |
| Landmarks | **68 landmarks, esquema público iBUG**; olhos: direito 36–41, esquerdo 42–47; `Landmarks_Size` = 68 fixo no cliente | R45 item 1028; R33 §2.2; R53 (item 1675) |
| Pipeline completo (8 passos) | frame → detecção + 68 landmarks → pose 6DOF → normalização → corte 256×64 → regeneração → transformada inversa → composição com feather do halo(s) → `blend-layer` terminal | R54 OL-4 (item 1723) |
| Caixa de trabalho nossa (por olho) | **96×64 px**, `FRACAO_CANTOS = 0,55`, margem ±2 px, rejeita se < 8 px ou eixo < 10 px | D3 §2.3 (`correcao.rs:404-470`); D3 §3.2 (`overlay.rs:782-830`) |
| Escala do patch no nosso programa | "fixo 4:1 escalado à face" — escalado a **w** (largura do olho). Exemplo: frame 640×480, w ≈ 60 px → patch 300×75 = 22 500 px | D1 §a.2; D1 §d.4 Q18 (parcialmente por decidir — ver §8 Q18) |

**Tradução para o Path A:** o transplante trabalha **por olho** (não no patch único de dois olhos), na caixa 96×64 que o código já tem, porque o gating é por olho (D-05) e um olho pode estar tapado enquanto o outro não (D1 §d.2 Q10). A relação 4:1 do patch do Broadcast é preservada ao nível do par de olhos: duas caixas 96×64 lado a lado com a distância inter-ocular d ≈ 2w reproduzem a geometria W = 5w. A resolução de trabalho do transplante é a da caixa (96×64 por olho); a resolução de **amostragem** é a nativa (D-01). A resolução final de renderização no patch (256×64 do Broadcast vs 128×64 do Path B vs 96×64 por olho aqui) é uma decisão de desenho registada — ver §8 Q18.

### 2.2 Sensibilidade e halo — a regra CPU

| Parâmetro | Valor | Fonte |
|---|---|---|
| `EyeSizeSensitivity` | **Gama 2–6, padrão 3** (AR SDK latest diz 2–5; NIM e cliente dizem 2–6 — divergência registada) | R33 §2.2; R53 (item 1675, correcção OL-C-5); R54 OL-2 (item 1721) |
| Setter (único ponto de entrada) | Vtable `NvMaxineGazeWarp` slot 3, fn `0x13cd00`: clamp **−1→3, <2→2, >6→6**; escreve `obj+0x1a8`, byte `obj+0x1ac = 1` (dirty → reload), copia `params+0x40` → `obj+0x1ad` (EnableLookAway); `obj+0x10 = 0`. Sítio de chamada virtual DESCONHECIDO (item 1721, 0%) | R54 OL-2 (item 1721) |
| Passagem ao motor | `NvAR_SetU32(…, "EyeSizeSensitivity", …)`, valor verbatim; única ocorrência de `EyeSize` no Core é o nome do parâmetro | R54 OL-3 (item 1722) |
| O que a sensibilidade muda | **NÃO muda os olhos dentro do patch — muda o HALO fora do rect do patch** (região de blend). Controlo de esconder a costura, NÃO de força | R54 OL-4 (item 1723); doc NIM |
| Regra do halo | **halo(s) = w × (0,25 + 0,25 × (s − 2))**, s 2–6 | R54 OL-4 (item 1723) |
| Halo por valor de s | s=2 → **0,25w**; s=3 (padrão) → **0,50w**; s=4 → 0,75w; s=5 → 1,00w; s=6 → **1,25w**. No patch normalizado (w≈51 px): ≈ 13 px / 26 px / 64 px | R54 OL-4 (item 1723) |
| Área tocada pela composição | (W + 2·halo) × (H + 2·halo): s=2 → **1,5×** a área do patch; s=3 → **2,2×**; s=4 → 2,9×; s=5 → 3,6×; s=6 → **4,5×** | R54 OL-4 (item 1723) |
| Exemplo concreto | Frame 640×480, w ≈ 60 px → patch 300×75; s=3 → composição toca 360×135 = 48 600 px ≈ **16% do frame**; s=6 → 450×225 ≈ **33% do frame** — sempre só mistura alfa por píxel, sem trabalho de modelo, dentro de <33 ms/frame em CPU | R54 OL-4 (item 1723) |
| Guia prático | Subir s quando o ângulo de olhar é grande (a costura vê-se mais); baixar s quando a textura da pele tem de ficar intacta (s alto substitui mais pele e pode amaciá-la) | R54 OL-4 (item 1723) |

**Estatuto honesto:** a progressão **linear** do halo é **ESCOLHA NOSSA** — o mapeamento exacto da NVIDIA vive dentro do modelo fechado e não é publicado. O que o binário e os documentos provam é a estrutura (patch fixo + halo que cresce para fora + padrão 3 + gama 2–6). Item 1723: POR INTEIRO 85% (D1 §a.2). O transplante adopta a regra tal e qual, com o mesmo clamp (−1→3, <2→2, >6→6) e o mesmo padrão 3 — é o parâmetro de sensibilidade do nosso programa, com o mesmo nome e a mesma semântica (largura do halo, não força).

### 2.3 Centros dos olhos — divergência registada

**Divergência (não resolvida nas fontes):** a R54 OL-4 (item 1723) diz centros = média de 36–41 / 42–47 (**6 pontos, incluindo cantos**); o CHECKLIST R41-O7 (item 698) diz centros = média de (37, 38, 40, 41) e (43, 44, 46, 47) — **4 pontos, sem cantos**.

**Decisão D-10:** usar a versão de **4 pontos (sem cantos)** como hipótese de trabalho. Justificação: os cantos (36/39/42/45) definem w (a largura do olho), não o centro — o centro geométrico da abertura da pálpebra é melhor estimado pelos 4 pontos da pálpebra superior/inferior, sem os cantos que puxam o centro para fora. **Confirmação:** em vídeo real, na Fase 3 — comparar o centro de 4 pontos com o centro de 6 pontos contra o centro da íris quando a pessoa olha em frente (nessa posição os três devem coincidir dentro de ~1–2 px no quadro de trabalho; a divergência que persistir decide). No nosso código Rust actual os centros usados são os da íris (468/473) e os cantos (33/133/263/362) — o transplante calcula o centro do olho a partir dos 4 pontos da pálpebra (equivalentes FaceMesh: ver §3(a)) e usa-o como referência do vector do olhar (centro da íris − centro do olho, em coordenadas normalizadas pela pose — D1 §b.2).

### 2.4 Correcção registada: o `expandEyes` NÃO tem factores +0,25x/+0,40y nas fontes

**Correcção (D1 §5.1, a registar neste desenho e a não repetir):** o enunciado original pedia "`expandEyes` (+0,25x/+0,40y)". **Esses factores não existem nas rondas A1–A5 nem no índice.** O que existe:

- `expandEyes` mapeado é **só um booleano + condição de disparo**: fica `true` quando a íris está no **terço de baixo da tela E** o contato está ligado (A2 §A45; A4 §A67 item [N] v0.8; A5 §A72 item 11 [N] v0.8). GOs `lookingDownwardTracking` 602–605.
- O `0,25` que existe nas fontes é o factor do **`xAxisOffset`** (ângulo de rolagem × 0,25 — A2 §A34/A42). É outra coisa.
- Nenhum factor de escala de expansão (nem +0,25x nem +0,40y) foi encontrado em A1–A5 nem no índice.

**Proveniência do código Rust actual:** `contato.rs:411-413` tem `EXPANDIR_X = 0,25`, `EXPANDIR_Y = 0,40`, `EXPANDIR_OFFSET = 2,0 px` — e **a íris não muda de tamanho; a esclera/máscara/delineador alargam** (D3 §3.3). **Estes números são interpretação nossa de unidades Unity, não mapeamento do AICONTACT.** Registam-se aqui como nossos, não dele.

**Decisão D-09:** o transplante mantém o comportamento actual do Rust (alargar esclera/máscara/delineador quando a íris está no terço de baixo e `cfg.expandir_baixo`, via `deve_expandir` em `contato.rs:392-405`) com as constantes actuais — mas **etiquetadas como nossas** no código e neste desenho — e a Fase 3 mede se o alargamento ajuda ou prejudica o transplante quando se olha para baixo (D1 §d.2 Q11: o Path A precisa de alargar a abertura ao olhar para baixo? De quanto? Com que forma? — por medir; ver §8 Q11). Se a medição mostrar que o alargamento actual degrada o transplante, as constantes ajustam-se ou o alargamento desliga-se no modo transplante — decisão da Fase 3, não deste desenho.

### 2.5 Limiares de olhar e de cabeça + look-away (para o gating, §3(g))

| Parâmetro | Valor | Fonte / estatuto |
|---|---|---|
| Limiares de olhar (gaze) | pitch/yaw **low 20°, high 30°** | R33 §2.2 (tabela NIM 1.0.0, docs) — **não há constantes 20/30 no cliente; vivem no modelo/SDK**. CHECKLIST R41-O8 (perfil `nvidia-20-30`, E2 [x]) |
| Limiares de cabeça | pitch **low 15° / high 25°**; yaw **low 25° / high 30°** | R33 §2.2 (NIM docs) — idem, não estão no cliente |
| Cone de trabalho | **~20° pitch/yaw**; fora do cone, a redirecção transita gradualmente para o olhar estimado e desliga-se | R54 OL-4 (item 1723); blog NVIDIA 2023-01-12 |
| `EnableLookAway` | Parâmetro de **setup** (não de quadro): enviado **uma vez** no setup (`0x1672a0`), nunca re-enviado a quente; enviado =1 sempre que o eye contact está ligado (R44, C304). **O que o efeito faz com ele lá dentro é DESCONHECIDO** (desconhecido nº 6) | R54 §0 (item 1100 / OL-12); R33 §2.2 |
| `LookAwayOffsetMax` / `IntervalMin` / `IntervalRange` | 0–10, padrão 5 / 1–600, padrão 100 / 1–600, padrão 250 | R33 §2.2 — **docs; não verificados no binário** |
| `DetectClosure` | Padrão **On** no AR SDK; padrão **0** no NIM; o Broadcast **nunca ajusta** → vale o padrão do SDK: **ligado** | R33 §2.2 |
| Ângulo de rolagem (AICONTACT) | `angle = Atan2(pos[4] − pos[168]).y, .x) × 57,29578 + 90`, landmarks FaceMesh **4 e 168**; rosto reto = 0° | A2 §§A34/A42–A45 |
| `faceDirection` / `straightFace` | `angle >= 20` → `"Right"`; `angle <= −20` → `"Left"`; senão `"Straight"`. Histerese de 2° (sai de reto a \|angle\| > 20°, só volta a reto a \|angle\| ≤ 18°) | A2 §A42 |
| Campo morto | `straightFaceBuffer` (cena: 2,25, Range 0–3) **nunca é lido**; `threshold` (0,075) **nunca é lido** | A2 §A48 |
| Centro do rosto | `Distance(landmark 195, faceInCenter[0])` vs `distanceBuffer` = **15** (unidades Unity, 2D); acima de 15 → `faceNotInCentered` + "Face Center" | A2 §A45 |
| Olho aberto/fechado | Landmarks **190/133/159**; ângulo entre duas orientações (`Quaternion.Angle − 80`); acima de **90°** → `eyesOpen = false`; abaixo de **85°** → `eyesOpen = true` (**histerese de 5°**) | A2 §§A34/A42–A45 |
| Rígido por olho | `\|angle\| < 10°` → a íris volta a seguir a íris real | A2 §A41 |

### 2.6 Dois blends, não confundir (item 1722, 85%)

- **Blend do patch** (transformada inversa + feather do patch 256×64): **dentro do modelo NvAR fechado** — zero strings `feather`/`iris`/`Iris` no Core inteiro; `0x1672a0` (Setup/Run do gaze, 6066 B) só define parâmetros NvAR e ponteiros de saída, sem geometria de patch, sem constante 256/64, sem código de blend, sem transformada inversa (R54 OL-3, item 1722, PARCIAL 85%).
- **Blend do grafo** (compositor terminal de camadas): fn `0x141280` constrói o nó `'blend-layer'`; 12 kernels `blendSingleLayerGPU_DarkenAlpha/Multiply` + `compositeBlendSingleLayer(OverZero)GPU_*` no `.nv_fatb`; zero kernels de gaze/olhos/warp (R54 OL-3, item 1722).
- Correcção C618: o `blend-layer` do Core é o compositor terminal do grafo de efeitos, **não** o feather do patch. Tradução CPU: os efeitos produzem cada um a sua camada de saída e **UM passo terminal de blend** as compõe (modos DarkenAlpha/Multiply), na ordem camadas por efeito → um só blend final. E: o Core não faz geometria de olhos — a geometria vive no motor/regenerador.

**Tradução para o nosso programa (D1 §d.3 Q15):** o nosso programa Rust hoje **não tem grafo de efeitos nem passo terminal de blend** — o overlay compõe directo no frame (`saida = recorte×(1−a) + desenhado×a`, D3 §3.2 camada 5). **Decisão:** o transplante v1 compõe directo no frame, como o overlay — **não** se desenha um grafo/blend terminal antes do Path A entrar. O "blend do patch" do Path A é a nossa composição com feather do halo (§3(f)); o passo terminal fica como trabalho futuro explícito (se um dia houver mais do que um efeito a compor — por exemplo transplante + virtual background — aí sim desenha-se o terminal). Registar isto evita construir infra-estrutura para um só efeito.

---

## §3 Algoritmo Path A passo a passo, por olho e por frame

Ordem de execução por olho (olho 0 = esquerdo, olho 1 = direito; os índices seguem `OLHOS` em `contato.rs:93-94` / `overlay.rs:99-100`). O transplante corre **depois** do cálculo de `alvo`/`forca` no `corrigir` (o mesmo ponto onde hoje entra o `match` dos modos — D3 §2.2 passo 3) e **antes** do contorno do rosto (que o loop desenha depois — D3 §2.2 passo 4). Se `forca < 0,005`, não se aplica nada (regra actual, D3 §2.2 passo 2) — e em modo transplante **não** dispara o plano B (D-08).

Pré-condições (iguais às do overlay, D3 §3.1): `olho ≤ 1`, `p.len() >= 478`, mesmas dimensões de entrada/saída; sai logo se `forca < 0,05` ou `alfa <= 0`.

### (a) Centro + raio da íris a partir dos 5 landmarks (468–477)

**O que existe hoje (D3 §1.2):** os 478 pontos chegam todos ao `Corretor`; só os centros têm nome (468 = esquerdo, 473 = direito). Os 4 pontos do contorno só são usados por offset `+1 … +4` dentro de `diametro_iris` (`contato.rs:305-323`): com `i` = 468 ou 473, `d1 = |p[i+1] − p[i+3]|`, `d2 = |p[i+2] − p[i+4]|`, diâmetro = média(d1, d2). Ou seja: esq. 469−471 e 470−472; dir. 474−476 e 475−477. Cópia idêntica em `overlay.rs:833-841`. **Não existe** nenhuma estrutura `Iris { centro, raio, pontos }`, nenhuma função que devolva os 5 pontos, e nenhuma constante com os nomes 469–477. O código nunca distingue a direcção de cada ponto do contorno — só os usa aos pares (lacuna L1, D3 §6).

**Desenho (passo a):**

1. Criar o helper em falta (L1): `iris_pontos(p, olho) -> [Ponto; 5]` (ou `struct Iris { centro, raio, pontos: [Ponto; 5] }`), com constantes `IRIS_ESQ_*` / `IRIS_DIR_*` no `mod lm` (`contato.rs:71-90`). **Importar de um só sítio** (D3 L6): `contato.rs` para índices/diâmetro — não criar uma terceira cópia de `diametro_iris`/`alvo_iris`/`caixa_olho`.
2. **Centro** = `p[468]` (esq.) / `p[473]` (dir.) — o centro MediaPipe da íris, já nomeado.
3. **Raio** = `diametro_iris / 2`, com `diametro_iris` = média dos dois diâmetros (fórmula actual). Conversão para o raio de desenho: o overlay usa `r_iris = |p[i+1] − p[i+3]| / 2` (só um diâmetro, `overlay.rs:438-441`); o geométrico usa `raio = diametro_iris × 12,0/11,7 / 2` (`correcao.rs:1015-1063`). **Decisão:** o transplante usa o **diâmetro médio dos dois pares** (mais estável que um só par) com o factor 12,0/11,7 do geométrico — o mesmo `alvo_iris` que os três modos já partilham — para não introduzir uma terceira definição de raio.
4. **Direcção dos pontos do contorno (469–472 / 474–477): por verificar.** O código actual não atribui direcção (cima/baixo/esquerda/direita) a cada ponto. **O desenho não inventa a atribuição:** a Fase 3 verifica-a contra a especificação pública do MediaPipe Iris (ou empiricamente, num quadro com a pessoa a olhar em frente e para os lados) antes de a usar. Consequência prática: a íris é tratada como **disco circular** de raio `r_iris` (os dois diâmetros dão o raio médio); a forma **elíptica visível** vem da abertura da pálpebra (máscara de 9 pontos, passo (e)), não da direcção dos pontos do contorno. Se a verificação mostrar que os pontos têm direcções estáveis e úteis (por exemplo, para detectar íris cortada pela pálpebra), a elipse passa a usá-los — ver §8 Q6/M.
5. **Validação de sanidade (parte do gating, §3(g)):** a íris só é válida se: diâmetro dentro de uma faixa plausível face à largura do olho (a calibrar na Fase 3 a partir dos 7 vídeos; ponto de partida por medir: diâmetro entre ~0,25× e ~0,55× a largura do olho); centro dentro do polígono da pálpebra; os dois diâmetros de acordo entre si (desacordo grande = contorno mal detectado → gate). Sem esta validação, um raio a tremer quadro a quadro faz o transplante tremer (D1 §d.1 Q3).
6. **Centro do olho (referência do vector do olhar):** média dos 4 pontos da pálpebra sem cantos (D-10, §2.3). Vector do olhar = centro da íris − centro do olho, em coordenadas normalizadas pela pose (D1 §b.2). O alvo (para onde a íris deve ir) vem de `alvo_iris` (existente, duplicado — importar de um sítio só): centro calibrado (`centro_iris_cal`) ou, sem calibrar, meio do olho subido por `camera_acima` (10°) — D3 §2.4.

### (b) Amostragem da textura real da íris

**Decisão L2 (D-01) — a decisão crítica deste desenho.** O corrector só recebe hoje o quadro de trabalho 640×480 (`main.rs:1196`: `corrigir(&quadro, …)`); a detecção corre no quadro **nativo** e os pontos são escalados (`main.rs:911-941`; `escalar_pontos` em `tipos.rs`). O quadro nativo (`bruto`) existe no loop (`main.rs:1106-1126`) mas não é passado ao corrector (D3 §1.3, lacuna L2).

| Opção | Custo | Risco | Veredicto |
|---|---|---|---|
| **(A) Amostrar no quadro de trabalho 640×480** | Zero — sem mudar assinaturas. Amostragem bilinear já existe (`amostrar_bilinear`, `overlay.rs:1150-1169`). | **Pouco detalhe.** Com w ≈ 60 px, a íris tem diâmetro ≈ 21–24 px (≈ 350–450 px de textura); o glint tem 2–3 px. Re-amostrar isto para a posição centrada perde o detalhe que distingue o transplante do overlay — o transplante pode ficar indistinguível de "mover píxel com outro nome". | Fallback / primeiro marco |
| **(B) Passar o quadro nativo inteiro ao corrector** | Referência sem cópia (zero-copy): o quadro nativo já existe no loop; passar `&Quadro` não copia píxeis. Custo de amostragem igual (o nº de píxeis de saída não muda). | O corrector passa a depender de coordenadas nativas; é preciso mapear landmarks nativo↔trabalho (o inverso de `escalar_pontos`) e manter o `bruto` vivo até `corrigir` retornar (ele vive — é um local do loop — mas a assinatura tem de o garantir). | Viável, mas mais superfície que o necessário |
| **(C) Passar nativo + landmarks nativos; o transplante extrai o crop do olho (RECOMENDADO)** | Igual a (B) no essencial — referência sem cópia + fatia de landmarks nativos — mas o corrector não precisa de saber coordenadas nativas: o módulo de transplante extrai o crop do olho em coordenadas nativas e amostra a partir dele. O crop por olho é ~270×135 px a 1920×1080 (≈ 110 KB por olho, só lido, não copiado para lado nenhum — a amostragem lê directo do quadro nativo). | Exige: (1) `main.rs` guardar os pontos nativos antes de os escalar (hoje só guarda os escalados em `self.pontos`); (2) `corrigir` ganhar um parâmetro opcional com a fonte nativa; (3) se a webcam nativa for 640×480, nativo = trabalho (fx=fy=1) — o código tem de tratar isto sem caso especial (a matemática é a mesma). | **Recomendado** |

**Recomendação D-01 (final): opção (C).** `corrigir` recebe um parâmetro opcional com a fonte nativa (quadro nativo + landmarks nativos, ambos por referência); o módulo `transplante.rs` extrai o crop do olho em coordenadas nativas e amostra a textura daí; **a renderização/composição continua no quadro de trabalho** (caixa 96×64 por olho), porque a amostragem bilinear a partir da fonte nativa para a saída de trabalho **é** o downsampling — não é preciso renderizar em nativo e reduzir depois. Se a fonte nativa estiver ausente (`None`), a mesma função amostra do quadro de trabalho — o que dá à Fase 3 um caminho de fallback sem reescrever nada e permite **medir A vs C nos mesmos 7 vídeos** (ver §5 e §7). A escolha da fonte é um campo de config (`transplante_fonte: "nativo" | "trabalho"`, por defeito `"nativo"`).

**Como se amostra (detalhe):**

1. **Disco da íris:** centrado no centro (passo (a)), raio `r_iris`, amostragem bilinear a partir da fonte nativa (reutilizar `amostrar_bilinear` / `ler_recorte_f32`, D3 §4 E6). Só a parte visível: a máscara do passo (e) corta o que a pálpebra tapa — amostra-se o disco inteiro e recorta-se na composição, não na amostragem (mais simples e evita amostrar duas vezes).
2. **Glint excluído da textura (D-04):** antes de amostrar, separar o reflexo — padrão `levantar_reflexo` (`correcao.rs:1072-1188`, que já separa o glint real antes de deformar). Os píxeis de glint (os mais brilhantes do disco) não entram na textura amostrada; o glint volta a desenhar-se no passo (c) como ponto sintético. Motivo: copiar píxeis de glint arrisca glint duplicado (o original fica na esclera de preenchimento + o copiado na íris nova) e o glint copiado é um artefacto de 2–3 px que não sobrevive ao re-escalonamento.
3. **Cor da íris como parâmetro RGB robusto (D2 T1):** estimar a cor média da íris com perda robusta ρ(e)=min(√T,e) (GazeDirector, D2 §2.8) — ou, na prática equivalente e mais simples, a **mediana** dos píxeis do disco fora da pupila e fora do glint (o mesmo padrão da mediana da esclera em `overlay.rs:488-509`). Esta cor serve (i) à correspondência de cor do passo T4 (§3, fim) e (ii) como fallback se a textura amostrada falhar (disco de cor lisa). A íris é tratada como RGB τ_iris recuperado do quadro, com a perda robusta a atenuar os brilhos especulares (D2 §2.8).
4. **Pupila excluída da textura:** o interior `r < 0,45 × r_iris` é a pupila (o overlay usa `r_pupila = r_iris × 0,45 × pupila_escala`, D3 §3.2 camada 6) — amostra-se a textura do anel 0,45r–1,0r; a pupila redesenha-se no passo (c) como disco escuro, com a respiração (§3(i)). Isto evita transplantar a pupila deformada junto com a íris.
5. **O que NÃO se amostra:** pálpebra, pestanas, pele — tudo fora do disco fica fora da textura. A íris amostrada é só íris.

### (c) Re-renderização centrada olhando para a câmera

1. **Alvo:** `alvo_iris` (existente) — centro calibrado ou meio do olho subido por `camera_acima` (10°). O alvo é o mesmo dos três modos actuais (D3 §2.4, §4 E6).
2. **Deslocamento (D-14):** `desloc = (alvo − centro) × força`, travado a **0,35 × largura do olho** (`DESLOC_TETO`, D3 §2.4). O `FATOR_OLHAR 1,5` do overlay (`overlay.rs:126`) **não** é herdado: é uma constante de afinação do overlay para fazer a íris desenhada chegar visualmente ao alvo; o transplante mede na Fase 3 se precisa dele (se a íris transplantada ficar sistematicamente aquém do alvo, ajusta-se — com medição, não por cópia).
3. **Renderização:** a textura amostrada (anel da íris, passo (b)) é desenhada centrada no alvo, com a forma dada pela abertura da pálpebra (passo (e)): disco circular de raio `r_iris`, recortado pela máscara da pálpebra. A íris **não muda de tamanho** ao recentrar (tal como no `expandEyes` actual, a íris não muda de tamanho — D3 §3.3). A forma elíptica visível é a intersecção disco ∩ abertura — não se deforma a textura (deformar a textura é o que o warp faz; o transplante redesenha).
4. **Pupila:** disco `r_pupila = r_iris × 0,45 × pupila_escala` (mín. 1 px), escurecido por `0,45 + 0,55×brilho_pupila` (ou `0,30 + 0,70×` em `claro_auto`) — igual ao overlay (D3 §3.2 camada 6). A pupila respira (§3(i)).
5. **Glint (D-04):** ponto brilhante `(245,245,245)` em `(tx − 0,3r, ty − 0,35r)`, raio `max(r_iris×0,14, 1)` — igual ao overlay (D3 §3.2 camada 7). **Pergunta em aberto (D1 §d.1 Q4):** o glint real depende da posição da luz e do olho — ao recentrar a íris, o glint recentrado fica no sítio fisicamente certo, ou devia ficar fixo (a luz não se moveu)? A v1 desenha o glint sintético na posição relativa do overlay (fixo em relação à íris nova) — é o comportamento que o nosso programa já tem e já foi validado visualmente no overlay. A física correcta (glint fixo no espaço, íris a mover-se por baixo) fica como pergunta aberta (§8 Q4) a validar em vídeo real: se o glint sintético parecer "colado" de forma errada em ângulos grandes, revê-se.
6. **Lente (tint):** se `Lente != Real`, aplica-se a cor da lente sobre o anel 0,30–1,00 r (perfil actual do overlay: 0 até 0,30 r, sobe a 0,85 a 0,45 r, plano até 0,85 r, desce a 0 a 1,00 r), pesada pelo disco desenhado, sem tocar no glint; cor × `brilho_iris` (D3 §3.2 camada 8). Cores: Marrom `(180,99,36) #B46323`, Verde `(176,185,143) #B0B88F`, Azul `(177,195,211) #B1C2D2`, Cinza `(156,172,176) #9CACAF` (D3 §3.3). **Decisão:** a lente aplica-se (o transplante preserva a opção de lente — D1 §d.1 Q5 — porque a lente é um tint sobre o disco da íris, e o disco transplantado é um disco da íris; a cor base continua a ser a real quando `Lente::Real`).
7. **Sombra e delineador:** sombra (faixa escura sob a pálpebra de cima, RGB `(30,35,40)`, peso ≤ 0,25 × máscara, só se `cfg.sombra`) e delineador (polilinha dos 9 pontos da pálpebra de cima, espessura `round(r_iris×0,12) ≥ 1`, blur `max(r_iris×0,15, 0,8)`, cor `(20,25,30)`, peso 0,4 × máscara, só se `cfg.delineador`) — iguais ao overlay (D3 §3.2 camadas 3–4). São camadas da pálpebra, não da íris — não mudam com o transplante.

### (d) Preenchimento da área vacada com esclera amostrada (+ inpainting leve se justificado)

A área vacada é o crescente de esclera que fica visível onde a íris estava — no máximo com a largura do deslocamento (travado a 0,35 × largura do olho, passo (c)). **Ordem: esclera primeiro, íris redesenhada depois** (D3 L4: o overlay já resolve isto pintando esclera antes de mover a íris, `overlay.rs:522-575`; o transplante mantém a mesma ordem).

1. **Esclera amostrada (primeira linha):** reutilizar o bloco existente (`overlay.rs:488-509`): mediana dos píxeis com `mascara > 0,5` e `dist_orig > 1,3 × r_iris`; fallback `[235,235,235]`; exige ≥ 5 píxeis, senão sai (`dentro_iris < 5`, `overlay.rs:475-490`). Onde a íris saiu vira esclera: `peso = 1 − suavizar_subida(dist_orig/r_iris, 0,8, 1,0)` × cor amostrada × `brilho_esclera` (D3 §3.2 camada 1). **Questão em aberto (D1 §d.1 Q1):** de que região se amostra exactamente (anel à volta da íris? faixas laterais junto aos cantos? média de cor?) e como se evita amostrar vasos sanguíneos, sombra da pálpebra ou o glint? A v1 usa o bloco existente tal e qual (anel `dist > 1,3r`, mediana — a mediana já é robusta a vasos); a Fase 3 mede se a esclera amostrada chega ou se mostra artefactos (vasos arrastados, sombra) — ver §8 Q1.
2. **Inpainting leve (D-03) — decisão:** **nenhum modelo neural na v1.** Justificação: a área vacada é um crescente estreito (≤ 0,35 larguras de olho ≈ ≤ 21 px a 640×480); LaMa (208 MB, ~0,47–2,1 s por crop em CPU; variante quantizada 93 MB, 2,5 s a 512×512) e MI-GAN (28 MB, ~0,8–1 s a 1024²) são **ordens de grandeza acima** do que um crescente precisa — e a velocidade de ambos a 128×64 **não foi medida** em nenhuma fonte (D2 §3.4/§3.5). Trazer um modelo ONNX de 28 MB + sessão para preencher um crescente de esclera é desproporcionado. O "inpainting leve" da v1 é **nosso, sem modelo**: preenchimento por difusão iterativa a partir dos píxeis vizinhos de esclera amostrada (família Telea/fast-marching — o Telea mede <50 ms por imagem a 1024², D2 §3.4, e o nosso crop é 96×64, ~100× mais pequeno), aplicado só ao crescente, dentro da máscara da pálpebra. Custo estimado: <1 ms por olho (por medir, §5).
3. **Segunda linha (só se a medição justificar):** MI-GAN-ONNX (MIT confirmada, 716 estrelas; `LICENSE-WEIGHTS` existe mas o conteúdo **não foi lido** — verificar antes de qualquer uso; variante `migan_256_ffhq` a mais relevante para a região do olho, D2 §3.5) sobre o **crop do olho** (nunca o quadro inteiro — D2 §3.4: crop local bate resize). Gatilho: se o lado-a-lado da Fase 3 mostrar costura visível no crescente com esclera amostrada + difusão, e só aí, mede-se o MI-GAN a 128×64 e decide-se. LaMa fica como terceira linha (pesos Places2, uso comercial não garantido — D2 §3.4).
4. **O que o Path A não faz:** não sintetiza esclera que nunca foi vista nem muda a forma da pálpebra (D1 §c.3). Se o deslocamento é tão grande que o crescente não tem esclera vizinha para amostrar (olho quase fechado, ângulo extremo), o gating (§3(g)) reduz a força ou passa o original — não se inventa textura.

### (e) Recorte pela máscara da pálpebra de 9 pontos

Reutilizar `mascara_olho` (`overlay.rs:879-950`): polígono dos **9+9 pontos** das pálpebras (`PALPEBRAS`, `overlay.rs:104-115`), com fallback para elipse (`elipse_mascara`, `overlay.rs:952-984`); blur gaussiano `sigma = max(1,5, r_iris×0,2)`; `cfg.mascara_9_pontos = false` usa só a elipse (D3 §3.3). Listas (A2 §A47):

| Lista | Índices FaceMesh |
|---|---|
| `leftEyeUpper` | 133, 173, 157, 158, 159, 160, 161, 246, 33 |
| `leftEyeLower` | 133, 155, 154, 153, 145, 144, 163, 7, 33 |
| `rightEyeUpper` | 263, 466, 388, 387, 386, 385, 384, 398, 362 |
| `rightEyeLower` | 263, 249, 390, 373, 374, 380, 381, 382, 362 |

**Regra de composição nº 1 (D2 T3, EditGaze):** todo o conteúdo sintético é cortado à abertura entre as pálpebras; as pálpebras/pestanas ficam por cima. A pilha de camadas é: **esclera → íris → pupila → sombra → highlight**, cortada à máscara de abertura (D2 §2.9). A íris transplantada nunca cobre pálpebra nem cantos: o alfa final é `mascara × forca × fade` (clamp 0–1); `saida = recorte×(1−a) + desenhado×a` (D3 §3.2 camada 5). **Questão em aberto (D1 §d.1 Q2):** quando o olho está semi-aberto, o disco da íris está cortado pela pálpebra — amostra-se só a parte visível (elipse truncada)? A v1 amostra o disco inteiro e recorta-o pela máscara da pálpebra **na renderização** (a parte tapada pela pálpebra simplesmente não aparece); a parte da textura que estava tapada na origem e fica visível no destino é preenchida com a cor robusta τ_iris (§3(b) ponto 3) — registado como limitação honesta a validar em vídeo (olho semi-aberto é o caso que mais pode denunciar o transplante).

### (f) Blend/feather das bordas — decisão: smoothstep (Poisson adiado)

**O que está mapeado:** a **largura** do halo (regra do §2.2). **O que não está mapeado em nenhuma fonte:** a **curva** do feather (linear? gaussiana? suave em S? em quantos passos?) — vive dentro do modelo NvAR fechado (D1 §d.3 Q12).

**Decisão D-02: feather com curva smoothstep (S) na largura do halo, v1.** Justificação:

- **Custo:** a mistura alfa por píxel é a operação mais barata do pipeline (a área tocada a s=3 é ~16% do frame — D1 §a.2 — e é só multiplicação por píxel). Smoothstep custa uma multiplicação extra por píxel face ao linear — negligenciável.
- **Qualidade:** a curva em S esconde a costura melhor que a linear à mesma largura (derivada zero nas duas extremidades: nem rebordo no interior nem corte seco no exterior). É a escolha standard quando a curva real é desconhecida e não se pode medir a original.
- **O que se faz:** dentro do patch, alfa = 1; na faixa do halo (largura `halo(s)`), alfa cai de 1 a 0 segundo smoothstep; fora, alfa = 0. A largura segue a regra mapeada `halo(s) = w × (0,25 + 0,25 × (s−2))`, s 2–6, padrão 3.
- **Desfoque da fronteira:** adicionalmente, desfocar a fronteira pele/globo na composição (GazeDirector: "blur the boundary between the skin and eyeball to soften the transition", D2 §2.8) — o blur gaussiano da máscara (`sigma = max(1,5, r_iris×0,2)`, D3 §3.3) já faz isto; não se acrescenta outro blur na v1.

**Poisson adiado:** o Poisson blending é o método de composição do próprio GazeFlow ("crop eyes and paste with poisson blending", D2 §3.1 — segunda fonte independente a confirmá-lo) e é superior em teoria (preserva gradientes, costura invisível). Mas resolver uma equação de Poisson por olho e por quadro em Rust, sem OpenCV, é um módulo novo com custo **por medir** — e o feather smoothstep pode já chegar. **Gatilho:** se o lado-a-lado da Fase 3 mostrar costura visível a s=3 com smoothstep, implementa-se Poisson como alternativa e mede-se (custo + qualidade) antes de decidir. Não se paga o custo do Poisson antes de saber que o feather não chega.

**Dois blends:** ver §2.6 — o transplante compõe directo no frame (como o overlay); não há blend terminal na v1.

### (g) Gating conservador por olho — quando NÃO aplicar e passar o original

**Princípio (D2 T4; `gaze-effect` §2.1):** gating por qualidade **por olho** — resolução, desfoque, desacordo na fronteira da íris, reflexo, aberto/fechado, oclusão — e quando falha, **deixa passar o quadro original** (não guarda imagem antiga de olho aberto). O ComfyUI-Maxine-EyeContact faz o mesmo (salta olhos incertos, pequenos ou fechados — D2 §2.11). O Broadcast tem `DetectClosure` (padrão On no AR SDK) e preserva pestanejos (D1 §a.4).

**Gate (todos por olho, por quadro; basta um falhar para esse olho passar o original):**

| # | Condição de passagem do original | Critério (fonte) |
|---|---|---|
| G1 | Olho fechado / pestanejo | Limiar AICONTACT: landmarks 190/133/159; > 90° → fechado; < 85° → aberto; histerese 5° (D1 §b.5). É a métrica que o nosso programa já tem (`abertura_olho_dele`, `contato.rs:247-266`; `olhos_abertos` da máquina de contato). Ao fechar: fade `Immediately` (alfa = 0 já — D1 §b.4), não gradual |
| G2 | Íris inválida | Validação do passo (a): diâmetro fora da faixa plausível; centro fora do polígono da pálpebra; desacordo entre os dois diâmetros (D2 T4: "desacordo na fronteira da íris") |
| G3 | Confiança baixa | Confidências do detector (detecção/presença/tracking 0,5 — D3 §1.1); landmarks da íris com `z` incoerente ou centro a saltar > limiar entre quadros (One Euro do passo (h) detecta o salto — se o salto exceder o que o filtro explica, gate) |
| G4 | Perfil / ângulo grande | Fora do cone ~20°: a força cai progressivamente entre 20° e 30° (perfil `nvidia-20-30` — D1 §a.4/§a.5); além de 30° desliga-se (como o Broadcast). A forma exacta da queda (linear? suave?) está por definir — ver §8 Q8. A cabeça usa os limiares pitch 15°/25°, yaw 25°/30° (R33 §2.2) |
| G5 | Óculos / oclusão / reflexo | Heurística existente de oclusão (cor de pele > 0,65 por 4 quadros pode desligar com armação grossa — D1 §d.2 Q9; R33 §2.2 nota E2); reflexo da lente a tapar a íris → gate (não se amostra através do reflexo); óculos escuros → gate (não há íris visível). O número interno de confiança da NVIDIA é DESCONHECIDO — o nosso gate é heurístico e conservador |
| G6 | Um olho tapado, outro visível | Gate por olho: o olho tapado passa o original, o visível transplanta-se (D1 §d.2 Q10). O patch único do Broadcast obrigaria a tratar os dois juntos; o nosso desenho por olho não obriga |
| G7 | Rosto pequeno / íris pequena | Se a íris tem poucos píxeis para amostrar com qualidade (raio abaixo de um mínimo a fixar na Fase 3 a partir dos 7 vídeos — ponto de partida por medir: r < 6 px no quadro de trabalho), passa o original. É o equivalente ao "olhos pequenos são saltados" do ComfyUI-Maxine-EyeContact (D2 §2.11) |

**Latência de detecção do fecho (D1 §d.2 Q7):** o limiar é por quadro, mas a íris some antes do ângulo passar 90° — a v1 usa o limiar existente (90°/85°) e aceita 1–2 quadros de transição em que o transplante ainda tenta amostrar uma íris a desaparecer; o fade `Immediately` ao fechar esconde a transição. Se a bateria da Fase 3 mostrar artefacto nesses quadros, acrescenta-se um gate antecipado (íris a encolher rapidamente → gate) — por medir, não por adivinhar.

**O que o gate NÃO faz:** nunca congela o último patch de olho aberto; nunca inventa íris; nunca aplica a um olho e "adivinha" o outro a partir dele. O original é sempre o fallback seguro.

### (h) Estabilização temporal (One Euro / fade)

**O problema (D1 §d.3 Q13):** o que impede o transplante de tremer quadro a quadro (raio da íris, centro, pose)? O Broadcast tem `Temporal` (1/0; padrão `0xffffffff` no NIM — R33 §2.2). O AICONTACT tem a temporização liga/desliga 5–10 s / 3–5 s (D1 §b.8). O Mirada usa One Euro + fade + gate (D2 §2.3). O `gaze-effect` estabiliza posição-alvo, tamanho, força de correcção e a componente de esclera completada (D2 §2.1).

**Decisão D-06 — três camadas, por ordem de actuação:**

1. **One Euro sobre centro + raio da íris** (novo, ~30 linhas, sem dependência — não há crate One Euro no projecto e não se acrescenta uma para isto). Só estas duas quantidades são filtradas — são as que tremem (o raio, D1 §d.1 Q3) e as que o transplante amplifica. **Constantes = ponto de partida por medir, não mapeadas:** `min_cutoff = 1,0 Hz`, `beta = 0,007`, `d_cutoff = 1,0 Hz` (os valores canónicos do filtro One Euro, Casiez et al. — ponto de partida, não medição nossa). A Fase 3 afina-os nos 7 vídeos: se o transplante tremer, baixa-se o `min_cutoff`; se ficar "pesado" (atraso visível ao virar a cabeça), sobe-se.
2. **Rampa de força 150 ms** (existente, `RAMPA_FORCA_S`, `correcao.rs:1990+`, `forca_atual[i]`) e **reutilização de mapa** (`reusar_mapa_giro = 2,0°`, `reusar_mapa_forca = 0,05` — D3 §2.3): a força não salta de 0 a 1 num quadro; a geometria não se recalcula se o giro mudou menos de 2°. Aplicam-se ao transplante tal e qual.
3. **Fade 0,5 s** (existente, `EstadoFade` — D1 §b.4): rampa linear do alfa, `fadeSpeed = 0,2`, passo a cada 0,1 s, 5 passos; overshoot sem clamp (1,2 / −0,2) — o chamador passa `alfa.clamp(0,1)` ao desenhar. Fechar o olho some na hora (`Immediately`); perder o alinhamento some devagar (`Gradually`).

**Landmarks com cadência menor que os quadros (D3 L9):** com `pular = 1` a detecção corre de 2 em 2 quadros e os pontos são reutilizados (+ hold de 0,25 s, `SEGURAR_ROSTO_S`). O transplante amostra textura com landmarks potencialmente de 1 quadro atrás. **Decisão:** aceitar na v1 (o overlay/warp vivem com o mesmo). Forçar `pular = 0` no modo transplante só se a medição mostrar tremor atribuível a isto — com o custo medido em ms (a detecção é 9–11 ms; correr em todos os quadros pode custar ~5 ms extra por quadro).

**Calibração pessoal (D2 T5):** o `gaze-effect` tem calibração pessoal (olhar para a lente 2+ s, 36+ quadros, perfil por pessoa) e o EyeOpener sugere o **quadro dador** (outro quadro da mesma pessoa a olhar para a câmara como dador de olhos). **Decisão D-11:** a v1 usa só a íris do quadro actual; o quadro dador é v2, atrás da flag `transplante_doador` (por defeito `false`). Motivo: guardar o "melhor quadro de olhar-para-a-câmara" exige critérios de selecção (qual é o melhor? como se sabe que a pessoa está a olhar para a câmara?) que não estão mapeados — e o dador da própria sessão é um refinamento, não um pré-requisito do transplante.

### (i) Reutilização do que já existe e interacção com o plano B

| O que já existe | Aplica-se ao transplante? | Como |
|---|---|---|
| Pupila 0,5–1,2×, passo 0,01 / 0,1 s, limites sorteados (`Random.Range(0,5;1,0)` / `(1,0;1,2)`) — D1 §b.3 | **Sim** | A pupila redesenhada respira com `EstadoPupila` (`overlay.rs:248-304`). Nota: hoje a respiração só corre no modo Overlay (`correcao.rs:1997-2009`) — o transplante liga-a também (ver §4 E3) |
| Fade 0,5 s, linear, 5 passos — D1 §b.4 | **Sim** | `EstadoFade` tal e qual; `Immediately` ao fechar, `Gradually` ao perder alinhamento |
| Lentes (marrom/verde/azul/cinza) + brilhos por camada (íris 0,5 / esclera 1,0 / pupila 0,5) — D1 §b.7 | **Sim** | Tint sobre o disco transplantado (§3(c) ponto 6); brilhos via `brilho_iris/esclera/pupila` (`config.rs:230-232`); `claro_auto` põe íris 1,5 / esclera 0,7 / pupila 0,6 (`overlay.rs:510-520`) |
| `brilho_auto` = só aviso (`lightIntensity < 0,5`, primeiros 5 s, 1 tick/s) — D1 §b.7, correcção C-A4 | **Sim (só aviso)** | Não ajusta brilho; o transplante não muda isto |
| Temporizador 5–10 s / 3–5 s (`EyeContactTiming`, `Random.Range(5,11)` / `(3,6)`) e estados Semi=0 / No=1 / Full=2 — D1 §b.8 | **Sim** | O transplante segue a mesma `MaquinaContato`: Semi alterna corrigido/natural; No = olhar natural sempre; Full = contato sempre. **Decisão de desenho (D1 §d.3 Q14):** ao vivo em reunião, o olhar alterna (olhar "vivo", não fixo) — os tempos dele (5–10 / 3–5) são o ponto de partida; se o teste vivo mostrar que a alternância distrai, ajusta-se — não se decide aqui sem ver |
| Contagem regressiva 5:00 → `NoEyeContact` — D1 §b.8 | **Sim, sem mudança** | Fora do desenho do redesenho; registado só para não se perder. O bloqueio da tecla G durante a contagem (B12) aplica-se igual |
| Plano B (overlay a 0,7 quando warp/geométrico não aplica, `correcao.rs:2105-2135`) — D3 §2.2 | **Não muda (D-08)** | O plano B continua a ser overlay e continua a ser chamado por nome nos caminhos warp/geométrico. Em modo transplante, olho com gate fechado **passa o original** — não chama o overlay — para o comportamento ser previsível e medível (o transplante não se esconde atrás do overlay). Revisitado depois da Fase 3: se o transplante provar ser mais fiável que o overlay como fallback, aí sim pondera-se torná-lo o plano B do warp |
| Overlay de perfil (`overlay_perfil`, cabeça travada → overlay a 0,7) — D3 §2.2 | **Não se aplica ao transplante** | O perfil é tratado pelo gate G4 (força a cair 20°→30°, desligar além de 30°), não por overlay |
| `auto_geometrico` (ms médio > 40 ms com Warp → Geometrico, uma vez por sessão, `main.rs:979-995`) | **Não se aplica na v1** | O transplante não é Warp, logo a regra actual não lhe toca. Se a Fase 3 medir o transplante acima de 40 ms, acrescenta-se um fallback próprio — com medição, não por antecipação |
| Máscara 9 pontos / elipse, `caixa_olho` 96×64, `amostrar_bilinear`, `ler_recorte_f32`, `levantar_reflexo`, `suavizar_subida` | **Sim, reutilização directa** | Tabela E6 do D3 §4 — não reinventar |

**Correspondência de cor da íris (D2 T4, passo extra barato):** depois do transplante, um passo de correspondência de cor entre a íris transplantada e a íris de origem (ComfyUI-Maxine-EyeContact §2.11: passo experimental CPU de `iris-colour matching`, com salto em olhos incertos/pequenos/fechados). **Decisão:** inclui-se como passo opcional na v1 (flag `transplante_cor_match`, por defeito `true`), porque a íris amostrada e a íris renderizada podem divergir em brilho (a textura vem do quadro nativo, a composição vai para o quadro de trabalho com outra exposição). O passo é barato (ajuste de ganho RGB por canal sobre o disco) e usa a cor robusta τ_iris do passo (b). Mede-se com e sem na Fase 3; se não ajudar, desliga-se por defeito.

---

## §4 Integração no Rust

Base: D3 (lido em `~/workspace/prototipo-teste/teste-03/contato-visual/`). Todas as referências `ficheiro.rs:linha` são do D3. Ordem: do contrato para a UI (E1–E6), como no D3 §4.

### 4.1 E1 — `src/tipos.rs:68-78`: nova variante do enum

```rust
pub enum Modo { Warp, Geometrico, Overlay, TransplanteIris, Desligado }
```

- Serde: `"transplante_iris"` (manter `#[serde(alias = "geometric")]` do Geométrico). Nome da variante fixado neste desenho: `TransplanteIris`.
- **Todos os `match` exaustivos sobre `Modo` têm de a aceitar** (verificados por grep no D3 §4 E1):

| Sítio | Linhas | O que lá está |
|---|---|---|
| `src/correcao.rs` `estado_texto` | 1724–1730 | nome do modo no texto de estado |
| `src/correcao.rs` `corrigir` (dispatch) | 2136–2155 | **o ramo novo: `Modo::TransplanteIris => desenhar_transplante_olho(...)`** |
| `src/main.rs` `nome_modo` | 514–520 | nome para o status |
| `src/ui.rs` texto do Estado | 1193–1198 | nome para a UI |
| `src/config.rs` `Config::carregar` | 289–301 | validação — **adicionar a variante, senão um `config.json` com o modo novo volta a Warp em silêncio** |
| `src/cli.rs` `modo_de_texto` + ajuda | 107–114, 69 | aceitar o nome na linha de comando |

### 4.2 E2 — `src/config.rs`: campos do transplante

`Config.modo` já existe (`:77`, defeito `Modo::Warp`, `:215`). Campos novos (todos com `#[serde(default)]` — retrocompatíveis; `Config::salvar`/`carregar`, `:289-311`, são genéricos):

| Campo | Tipo | Defeito | Para quê |
|---|---|---|---|
| `transplante_fonte` | texto | `"nativo"` | Fonte de amostragem da íris: `"nativo"` (D-01) ou `"trabalho"` (fallback) |
| `transplante_sensibilidade` | inteiro | `3` | Largura do halo, gama 2–6, mesmo clamp do setter (`−1→3, <2→2, >6→6` — §2.2) |
| `transplante_one_euro` | bool | `true` | One Euro sobre centro + raio (§3(h)) |
| `transplante_cor_match` | bool | `true` | Correspondência de cor da íris (§3(i)) |
| `transplante_doador` | bool | `false` | Quadro dador de referência — v2 (D-11) |

**Armadilha registada (D3 §4 E2):** um campo novo no `Config` que não seja copiado em `Corretor::atualizar_config` (`src/correcao.rs:1559-1610`) **nunca chega ao `Corretor`** quando muda na UI. Os campos do transplante têm de ser copiados ali, campo a campo (os campos de fonte/câmara/gravação não são copiados de propósito; os do transplante seriam).

### 4.3 E3 — `src/correcao.rs`: o ramo novo no `Corretor`

- **Dispatch:** `corrigir`, `src/correcao.rs:2136-2155` — o ramo novo entra no loop por olho, com acesso a `forca_atual[i]`, `fade[i]`, `pupila[i]`, `giro_caixa`, `centro_iris_cal`, `alvo_iris` e `olho_coberto`.
- **Assinatura da função nova** (espelho de `girar_geometrico` `:2354-2400` / `desenhar_overlay_olho` `:2401-2430`): `desenhar_transplante_olho(&mut self, saida, quadro, p, i, forca, alfa, giro_caixa) -> bool`, a devolver `true` quando aplicou (para `corrigiu_neste_quadro` e para o aviso B10 de rosto pequeno não disparar em falso, como o geométrico já faz). O trabalho de desenho vive no ficheiro novo (§4.5); o método no `Corretor` é só o adaptador.
- **Parâmetro novo em `corrigir` (D-01):** a fonte nativa opcional — quadro nativo + landmarks nativos, por referência — para a amostragem do passo (b). `main.rs` guarda os pontos nativos antes de os escalar (hoje só guarda os escalados em `self.pontos`); o `bruto` vive no loop até `corrigir` retornar. Se `None`, amostra-se do quadro de trabalho.
- **Decisões registadas (D3 §4 E3):**
  - Temporizador Semi/pausa e respiração da pupila, hoje **só no Overlay** (`:1997-2009`, `:2078-2086`): **aplicam-se ao transplante** (§3(i) — D-07).
  - Plano B (`:2105-2135`): **não muda**; o transplante não é o plano B do warp na v1 (D-08).
  - `auto_geometrico` (`main.rs:979-995`): **não se aplica** ao transplante na v1 (§3(i)).
  - `Estatisticas` (`src/correcao.rs:1189-1218`, lida por `estatisticas()`, `:1666-1708`): acrescentar `vezes_transplante: u64` (espelho de `vezes_plano_b` / `vezes_overlay_perfil`) **e** `vezes_transplante_gate: u64` (olhos em que o gate passou o original — para a Fase 3 medir a taxa de gate por vídeo). Sem estes contadores não se mede o transplante.
  - **Medição sem desagregação (D3 L8):** `ms_corr_medio` agrega o modo activo; não há tempo por olho nem por modo. Para comparar o transplante com warp/geométrico/overlay no mesmo protocolo é preciso (a) os contadores acima e (b) um timer próprio dentro do ramo novo de `corrigir` (o `t_corr` actual agrega o modo activo com o plano B; o contorno fica fora dele). O protocolo de bateria por modo já existe em `tests/correcao_bateria_*.rs` e em `medir_7_videos_3_modos.py` (na raiz do crate).
- **Onde pôr o desenho — decisão:** **novo ficheiro `src/transplante.rs`** (opção (a) do D3 §4 E3, recomendada), com `pub fn desenhar_transplante` de assinatura gémea de `overlay::desenhar_overlay` (`overlay.rs:369`), e registo em `src/lib.rs:9-19`. Motivo: o overlay vive separado do corretor pelo mesmo motivo; `correcao.rs` já tem 2560 linhas e o desenho não vai inline em `corrigir`. A opção (b) — dentro de `src/overlay.rs` como segunda função pública — fica como alternativa se a Fase 3 mostrar que a separação duplica demasiado código; a decisão é (a) salvo prova em contrário na implementação.

### 4.4 E4 — `src/ui.rs`: janela de controle

- **Rádio novo** na secção "Contato" (`src/ui.rs:1002-1006`, `CollapsingHeader`, `:958-1030`, `default_open(true)`), a seguir ao Overlay: `Transplante de íris (V)`. O rótulo exacto é decisão de UI; o desenho fixa só o texto proposto.
- **Tecla V:** `MODOS_ORDEM` (`src/ui.rs:140-145`) passa de `[Warp, Geometrico, Overlay, Desligado]` a **5 elementos**: `[Warp, Geometrico, Overlay, TransplanteIris, Desligado]`; o ciclo em `src/ui.rs:677-682` é genérico (`(i + 1) % len`) e não precisa de mudar.
- `DesejoUi.modo` (`:193-194`), `da_config` (`:258-297`) e `escrever_persistente` (`:299-330`) já transportam `Modo` — **não precisam de mudar** para um modo novo sem parâmetros. Sliders/checkboxes próprios do transplante (sensibilidade 2–6; One Euro; cor-match; fonte) vão para uma secção nova a seguir a "Contato" ou para "Brilho dos olhos (overlay)" (`:880-896`) — decisão de UI na Fase 3; o desenho não fixa a posição.
- Secções existentes (referência, D3 §4 E4): Fonte de vídeo `:831`, Cor da íris `:869`, Brilho `:880`, Resolução `:897`, Tela dividida `:941`, Contorno `:951`, Contato `:958`, Temporização `:1031`, Calibração `:1061`, Protecções `:1080`, Câmara `:1088`, Câmara virtual `:1117`, Centro e olhar para baixo `:1148`, Prévia e saída `:1159`, Estado `:1177`.

### 4.5 E5 — `src/main.rs` + `src/cli.rs`: o resto do caminho

- `src/main.rs:606-625` (`aplicar_desejo`): o modo novo passa por aqui sem código novo, **salvo** guarda tipo B18 — o transplante não tem pré-requisito de ficheiro (não precisa de `warp.onnx` nem de modelo), logo **não precisa de guarda B18** (se a fonte nativa faltar, o fallback é amostrar do trabalho — D-01 — não outro modo).
- `src/main.rs:1028-1030` (`texto_status` usa `nome_modo`) e `src/main.rs:1600-1611` (linha de arranque) — nomes, ver E1.
- `src/cli.rs:69,107-114` — aceitar `--modo transplante` (e alias `transplante_iris`).
- **Testes:** espelhar o padrão existente — `tests/correcao_bateria_warp.rs`, `tests/correcao_bateria_geometrico.rs`, `tests/correcao_bateria_overlay.rs` (baterias por modo) + `tests/unidades.rs`. Um **`tests/correcao_bateria_transplante.rs`** é o sítio natural da medição da Fase 3 (§7). Testes unitários da geometria (§7 A6): centro/raio da íris a partir dos 5 pontos; tabela do halo s=2..6; tecto de deslocamento 0,35×; máscara 9 pontos; clamp da sensibilidade.

### 4.6 O resíduo inerte `inferir_redesenho` / `meu_modelo.onnx` (D-12)

Existe já uma função `inferir_redesenho` (`src/correcao.rs:812-849`) e uma sessão `sessao_redesenho` (`meu_modelo.onnx`, entradas `movido/original/giro`, saída `residuo [1,3,64,96]`) — é a **rede pessoal residual por cima do warp**, não o transplante de íris. Está inerte: `meu_modelo.onnx` **não existe** em `contato-visual/modelos/` (a pasta nem existe) nem em `teste-02/programa/modelos/` (só `face_landmarker.task`, `warp.onnx` e os dois `blaze_face_*.tflite`). `usar_redesenho` nasce `true` (`src/correcao.rs:1621-1627`), mas sem o ficheiro a sessão fica `None` (D3 §2.3, L7).

**Decisão D-12:** **deixar intocado na v1.** Não se remove (remover mexe no caminho do warp e arrisca regressões sem benefício), não se reutiliza o nome "redesenho" para o transplante (colisão de nomes garantida: `inferir_redesenho` é a rede residual; o transplante é amostragem + re-renderização, sem modelo). Se um dia o transplante vier a usar ONNX (segunda linha MI-GAN, §3(d)), o padrão de sessão a seguir é `criar_sessao` (`correcao.rs:755-770`, 1 thread intra/inter-op). A limpeza do resíduo fica para a fase de limpeza geral do projecto (ordem do Silvio: só depois dos 100% — MEMORY.md, TRANSFUSION ORDER), não para a Fase 3.

### 4.7 E6 — Reutilização directa (não reinventar; D3 §4 E6)

| Precisa o transplante de… | Já existe em… |
|---|---|
| Centro + raio da íris | `contato::diametro_iris` (`contato.rs:305`), `overlay::diametro_iris` (`overlay.rs:833`, privada — duplicada; a unificação está pendente, `correcao.rs:44-46`) — importar de **um** sítio (D3 L6) |
| Para onde a íris deve ir | `correcao::alvo_iris` (`:1015`) / `overlay::alvo_iris` (`:846`) — mesma fórmula, duplicada |
| Caixa do olho 96×64 + geometria | `correcao::caixa_olho_geometria` (`:404`, devolve `GeometriaOlho` com eixos) / `overlay::caixa_olho` (`:782`, só o retângulo) |
| Recorte f32 + amostragem bilinear | `overlay::ler_recorte_f32` (`:1171`), `overlay::amostrar_bilinear` (`:1150`), `correcao::amostrar_u8` (`:264`) |
| Máscara da pálpebra (9 pts / elipse) | `overlay::mascara_olho` (`:879`), `PALPEBRAS` (`:104`), `elipse_mascara` (`:952`) |
| Cor da esclera amostrada | bloco em `overlay.rs:488-509` (mediana fora da íris) |
| Fade / pupila / brilhos / lentes | `overlay::EstadoFade` (`:190`), `EstadoPupila` (`:248`), `rgb_lente` (`:86`), `ContextoOverlay` (`:144`) |
| Preservar o reflexo (glint) | `correcao::levantar_reflexo` (`:1072`) — separa o reflexo **antes** de deformar |
| Recorte alinhado 96×64 p/ modelo | `correcao::recortar_entrada` (`:472`) — se o transplante vier a usar ONNX |
| Não alocar no caminho quente | padrão B4 do `Corretor` (`:1219+` buffers reutilizados); notar que `desenhar_overlay` **aloca** por olho e por quadro (`recorte.clone()`, `mascara`, `dist_*`) — o transplante decide de que lado fica: **reutilizar buffers (lado B4)**, porque o transplante corre em todos os quadros do modo |

### 4.8 Dependências — nada de novo na v1

`Cargo.toml` (56 linhas, D3 §5.1): `mediapipe =0.1.0`, `ort =2.0.0-rc.15` + `ndarray =0.17`, `nokhwa =0.10.11`, `egui/eframe =0.38.0`, `virtualcam =1.0.0` (licença AGPL-3.0, decisão pendente — ver `CAMERA_VIRTUAL_LICENCA.md`; não é tema desta frente), `serde/serde_json`, `libc =0.2`. **Não há** OpenCV, nem crate `image`, nem `tract`, nem `rand` (há `RngSimples`, xorshift64*, em `contato.rs:133-181`). **A v1 do Path A não acrescenta nenhuma dependência** — todo o desenho é manual, como o resto do programa (Bresenham, `fillPoly`/`polylines`/`GaussianBlur` reimplementados em `overlay.rs:986-1149`). O One Euro é ~30 linhas nossas. Se a segunda linha MI-GAN for algum dia activada, aí sim usa-se o `ort` que já existe — nenhuma dependência nova mesmo aí.

---

## §5 Orçamento de desempenho (<33 ms/frame)

Orçamento de referência: **< 33 ms/quadro** (D3 §5.2). Medição actual do programa: `t0 = Instant::now()` depois de ler o quadro (a espera pela câmara não conta, `main.rs:1106-1113`); `ms = t0.elapsed()` no fim (`:1259-1271`); médias por EMA (`atual×0,9 + novo×0,1`, `:495-502`): `ms_medio` (total), `ms_rosto_medio` (só detecção), `ms_corr_medio` (só correcção); p90 sobre `amostras_ms` (máx. 600, ao encher descarta metade, `:1263-1265`); limiares automáticos `AUTO_PULAR_LENTO_MS = 28,0` / `RAPIDO = 15,0` (janela 60 quadros) e `AUTO_GEOMETRICO_MS = 40,0` (D3 §5.2).

### 5.1 Números medidos nossos (para o orçamento)

| Medição | Valor | Origem |
|---|---|---|
| `warp.onnx` 64×96, ort CPU, esta VM | Média **4,727 ms** (p50 1,483 ms) | Fase 1 PoC Rust, `teste-03/poc/resultados/RELATORIO_FASE1.md:42` (D1 §c.10) |
| Detecção MediaPipe | **9,21–11,10 ms/quadro** | Fase 1 PoC (D1 §c.10) |
| UNet 128×64 no Xeon | **5–15 ms — ESTIMATIVA por escala, NÃO medida** | D1 §c.4; ALTERNATIVAS §5.3 |
| Path A (transplante) | **Sem medição** — só MediaPipe (já medido acima) + desenho; custo do desenho por medir | — |

### 5.2 Custo estimado por passo do transplante — ESTIMATIVAS, NÃO MEDIDAS

Todas as linhas abaixo são **estimativas por ordem de grandeza, por medir na Fase 3**. Nenhuma é um número medido. O método de estimativa: nº de píxeis tocados × custo de operações simples por píxel, calibrado pelo tecto medido do `warp.onnx` (4,727 ms para uma inferência 64×96 completa — qualquer passo nosso que seja só aritmética por píxel tem de ficar muito abaixo disto).

| Passo (§3) | Píxeis tocados (s=3, w≈60 px, 640×480) | Estimativa por quadro (2 olhos) | Base da estimativa |
|---|---|---|---|
| (a) Centro + raio (5 landmarks) | ~0 (aritmética sobre 10 pontos) | **< 0,05 ms** | Só aritmética escalar |
| (b) Amostragem da íris (bilinear, fonte nativa) | Disco ≈ π×11² ≈ 380 px/olho a 640×480 (o anel 0,45r–1,0r ≈ 300 px/olho) | **< 0,2 ms** | Bilinear = ~10 operações/px; 600 px totais |
| (c) Re-renderização (disco + pupila + glint + lente) | Disco ≈ 380 px/olho + pupila ≈ 80 px/olho | **< 0,3 ms** | Escrita directa + multiplicações |
| (d) Preenchimento esclera + difusão leve | Crescente ≤ 0,35w × altura do olho ≈ 21×30 ≈ 630 px/olho | **< 0,8 ms** | Mediana (janela pequena) + difusão iterativa sobre < 1 300 px |
| (e) Máscara 9 pontos + blur gaussiano | Polígono ≈ 96×64 = 6 144 px/olho; blur sigma ≈ 2 | **0,5–1,0 ms** | O overlay já paga isto hoje; é o passo mais caro a seguir ao blend |
| (f) Blend/feather smoothstep | (W+2halo)×(H+2halo) a s=3: 360×135 = 48 600 px ≈ 16% do frame | **1,0–2,0 ms** | Mistura alfa por píxel; a s=6 (450×225 ≈ 33% do frame) ≈ 2,0–4,0 ms |
| (g) Gating (7 testes por olho) | ~0 | **< 0,05 ms** | Comparações escalares |
| (h) One Euro (centro + raio) + rampa + fade | ~0 | **< 0,05 ms** | 2 filtros passa-baixo por quantidade |
| **Total transplante (estimativa)** | | **≈ 2–4 ms** | Soma dos passos; a s=6 ≈ 3–6 ms |
| **Total do quadro (estimativa)** | | **≈ 12–16 ms** | Detecção 9–11 ms + transplante 2–4 ms + resto do loop ~1 ms |

**Leitura do orçamento:** mesmo no pior caso estimado (s=6, ≈ 6 ms de transplante + 11 ms de detecção ≈ 18 ms), o quadro fica a ~15 ms do tecto de 33 ms. **Isto é uma estimativa, não uma promessa** — a Fase 3 mede e o §7 fixa os critérios que a confirmam ou refutam. O passo que mais pode fugir ao estimado é (e) o blur da máscara (se o sigma crescer com o raio) e (f) o blend a s alto — ambos escalam com a área, e a área a s=6 é 2× a de s=3.

### 5.3 O que medir na Fase 3 (protocolo de medição)

1. **Timers por passo:** acrescentar um timer próprio dentro do ramo novo de `corrigir` (D3 L8 — o `t_corr` actual agrega o modo activo com o plano B). Medir cada passo (a)–(h) separadamente na primeira bateria; depois, só o total do transplante por quadro.
2. **Métricas:** média + p50 + **p90** por quadro (a mesma fórmula `p90()` de `main.rs:504-513`), nos 7 vídeos, nos 4 modos (warp / geométrico / overlay / transplante) no mesmo protocolo (`medir_7_videos_3_modos.py` + `tests/correcao_bateria_transplante.rs`).
3. **Comparações A/B obrigatórias:** fonte nativa vs trabalho (D-01 — decide-se com números qual fica por defeito); cor-match ligado vs desligado; halo s=2..6 (tabela custo × qualidade); `pular = 0` vs `pular = 1` (D3 L9).
4. **Memória:** pico ≤ 1 GB (limiar do PoC Rust — MEMORY.md, THRESHOLDS). O transplante não acrescenta modelo nenhum; os buffers seguem o padrão B4 (reutilizados, não alocados no caminho quente — §4.7). Medir o pico na bateria e registar.
5. **Onde se mede:** nesta VM primeiro (números indicativos); **os números que contam são os do PC do Tony** (Xeon E5-2630 v3, Windows 10) — o teste vivo E8 continua devido (§7 A9). Nenhum número desta VM é apresentado como número do Tony.

---

## §6 Path B — SÓ DESENHO (UNet 128×64 supervisionada + Columbia Gaze)

**Âmbito desta secção: desenho apenas.** Sem baixar datasets, sem criar contas, sem treinar, sem compilar. Tudo o que segue é proposta por validar; as decisões que pertencem ao Silvio estão listadas no §6.5 como decisões dele — **não decididas por este desenho**.

### 6.1 Formulação

Formulação do GazeAnimation/TIP 2022 (Zhang et al., DOI 10.1109/TIP.2022.3191852 — inpainting: GCM + GAM + PAM), reduzida ao patch (D1 §c.4): entrada **patch do olho 128×64×3 + olhar-alvo (2 floats) → patch regenerado 128×64×3**. É a única alternativa que **sintetiza conteúdo novo** (esclera nunca vista, pálpebra) — o que o Path A não faz. Ideias de condicionamento transferíveis (D2): **mapas de âncora de 12 canais** como entrada extra (Mirada §2.3) e **gazemap** pictórico + ângulos numéricos (CFGR, D2 §2.10); a injecção do olhar nas **características de alta frequência** (não nas de baixa — a ablação do RTGaze mostra que injectar em baixa degrada o FID de 38,346 para 67,298 e o erro de olhar de 9,047° para 18,973°; D2 §3.6). A decomposição "warp grosso + residual fino" (CFGR) é a ponte entre A e B: o transplante faz o grosso; um residual pequeno faria o fino.

### 6.2 Arquitectura e custo (estimativas, não medidas)

- **UNet pequena, ~1M parâmetros**, a 128×64 ≈ 0,5–1,5 GFLOPs → **~5–15 ms no Xeon (ESTIMATIVA por escala a partir dos 4,727 ms medidos do `warp.onnx` a 64×96)**. Caberia no orçamento, **a confirmar com medição**. A estimativa não foi verificada em nenhuma fonte — plausível em ordem de grandeza, por medir (D1 §c.4).
- **Treino — versão supervisionada simples (recomendada):** sem GAN/discriminador/VGG — muito mais leve que um GAN completo. Cálculo explícito com hipóteses declaradas (**não medido**): Columbia 5.880 img × 100 épocas ≈ 0,88 PFLOP → **≈2,7 h ideais, ~0,5–1 dia com overhead** no Xeon; subconjunto GazeCapture 100k × 20 épocas → ~1–2 dias. GAN completo estilo ST-ED/GazeAnimation: 1 dia GPU → 10–30 dias CPU; 2 dias → 20–60 dias por corrida, ×3–5 corridas — **desaconselhado como primeiro passo**. Pico FP32 do Xeon E5-2630 v3 ≈ 307 GFLOPS (cálculo, não medido; 8 núcleos / 16 threads, 2,4/3,2 GHz, AVX2+FMA3). Não há GPU nesta máquina para treinar (D1 §c.4).
- **Resolução:** não existe um mínimo publicado para UNet de inpainting de olho. Referências: He et al. 64×64 (qualidade aceite, preferência 91% vs DeepWarp); GazeFlow 64×32; GazeAnimation máscara 30×50/46×80 + CFM. O 128×64 do Path B está acima desses pontos — **o risco é qualidade/generalização (Columbia só tem 56 sujeitos), não resolução** (D1 §c.4).
- **Veredicto do Path B:** fazível, mas só na versão pequena supervisionada. Confiança ~75% (D1 §c.4).

### 6.3 Dados — nenhum é permissivo (D1 §c.5)

| Dataset | Tamanho | Licença | Uso privado (só Tony)? |
|---|---|---|---|
| **Columbia Gaze** | 5.880 img, 56 subj, 21 olhares | "non-commercial use only" (CAVE, sem licença-padrão) | **Sim, com ressalva — o mais defensável** (não exige "research"). **Único com PARES** (mesmo sujeito, 21 olhares) — ideal para treino supervisionado pareado |
| **GazeCapture** | 2.445.504 frames, 1.474 subj, ~200 GB | LICENSE.md própria, research-only, non-transferable | Sim, com ressalva maior ("research use only" + só colegas da mesma instituição); **proíbe expressamente incluir "models trained on dataset" em aplicações comerciais** |
| **ETH-XGaze** | 1.083.492 img; 130 GB a 224px | CC BY-NC-SA 4.0 + termos adicionais | **Provavelmente não obtenível**: registo exige e-mail institucional, pedidos não-institucionais "rejected without further notice"; termos exigem "non-commercial academic purposes" e proíbem treinar redes para uso comercial e redistribuir o modelo |
| **CelebA / CelebGaze / CelebHQGaze** | — | Acordo MMLAB: non-commercial research only; proíbe explorar comercialmente imagens **e dados derivados** | Sim, com ressalva; CelebGaze é não-pareado e sem rótulo de ângulo (não serve o treino pareado do Path B). Código GazeAnimationV2 é Apache-2.0 — código ≠ dados |
| **MPIIGaze / MPIIFaceGaze / RT-GENE / Gaze360** | — | Todos CC BY-NC-SA 4.0 ou licença própria research-only (Gaze360: research/non-commercial, sem redistribuição) | Sim, com ressalva ("scientific purposes"); pouco úteis para o Path B (rosto inteiro / estimação, não redirecção pareada) |

**Correcção importante (D1 §c.5):** os textos dizem quase todos "research/scientific/academic purposes", não "personal use" — o uso privado do Tony é não-comercial mas cai numa **zona cinzenta literal**. Única fonte 100% limpa para publicar um dia seriam **dados próprios** (gravar Tony/voluntários com consentimento, protocolo tipo Columbia) — proposta, não facto. Pesos pré-treinados herdam a contaminação NC.

**Alternativa limpa para pares (D2 §2.4/§2.5):** treino bidireccional + dados sintéticos com rótulos perfeitos — o Intel ECC-Net usou o UnityEyes exactamente assim (3.200 conjuntos × 40 olhares = 128.000 imagens, ~2,5 M pares). O UnityEyes 2 (ETRA 2025) é open source e personalizável — **licença do framework NÃO verificada nesta tarefa; verificar antes de usar**. É a rota para gerar pares sem depender de datasets NC.

### 6.4 Nuvem gratuita (Dez 2026, sem contas criadas)

Kaggle é a melhor — 2×T4, ~30 GPU-h/semana, sessões 12 h, mas só **20 GB de disco** (Columbia cabe; GazeCapture/ETH-XGaze não). Colab free: T4 sem quota publicada, 12 h, morre ao fechar o browser. Lightning: ~30 créditos (≈75 h T4) (D1 §c.4). **Nenhuma conta foi criada**; criar conta Kaggle exige verificação por telefone — decisão do Silvio (§6.5).

### 6.5 Decisões pendentes — DO SILVIO, não deste desenho

Estas são as decisões herdadas do D1 §d.4 Q20 + D1 §c.8/§c.9. O desenho regista-as e não as decide:

1. **Motor:** manter o CPU como motor por defeito e a RX 580 como acelerador opcional a medir — sim ou não? (Recomendação deste desenho: sim — §1.3 — mas a decisão é do Silvio.)
2. **Zona cinzenta dos datasets:** aceitar treinar só no Columbia Gaze (o mais defensável), ou exigir dados próprios 100% limpos antes de treinar?
3. **Nuvem:** aceitar nuvem gratuita (criar conta Kaggle + verificação por telefone) ou manter tudo local em CPU?
4. **Âmbito do Path B:** UNet supervisionada simples (recomendado) vs GAN completo?
5. **Publicação futura:** modelo treinado nestes datasets não pode ser distribuído — treinar desde já só com dados próprios, ou aceitar ficar preso ao uso privado?
6. **OTA (D-L2-1, A8):** decisão do Tonny continua pendente — nada disto depende dela.

**Outros candidatos — estado:** GazeFlow (CVI-SZU) re-verificado 2026-12-08: MIT (código), TF 2.3 + CUDA, sem ONNX, sem caminho CPU; licença dos pesos por declarar; pesos treinados em ETH-XGaze (NC). Avaliar **DEPOIS do Path A** (portar TF 2.3 → ONNX, medir em CPU, esclarecer licença dos pesos por escrito). ST-ED: referência de arquitectura apenas, bloqueado por licença (GPL/MIT dual com excepções NVIDIA; pesos sem licença declarada); repo real `zhengyuf/STED-gaze` (não `zhengyuf/ST-ED`, que dá 404); tempo de treino "1–2 dias" **NÃO confirmado** no paper/suplemento. GazeAnimationV2: código Apache-2.0, pesos pré-treinados **não encontrados** no README. RTGaze: repo vazio (só README), 61 ms/imagem numa RTX 3090 — já >33 ms. Roll Your Eyes: research-only, CUDA, por sujeito. **Nenhuma alternativa entrega, hoje, qualidade igual à do Broadcast com prova** (D1 §c.9).

---

## §7 Critérios de aceitação da Fase 3

A Fase 3 é implementação + medição do desenho acima. Um critério só conta como passado com **número medido** no protocolo indicado; estimativas deste desenho não passam critérios.

| # | Critério | Protocolo / limiar |
|---|---|---|
| A1 | **Detecção %** no modo transplante igual à do modo warp (a detecção é a mesma MediaPipe; o critério guarda regressões de `pular`/assinatura) | 7 vídeos, protocolo `medir_7_videos_3_modos.py` + `tests/correcao_bateria_transplante.rs`; diferença **≤ 2 pp** face ao warp nos mesmos vídeos |
| A2 | **Correcção %** igual ou superior à do warp | Mesmo protocolo; métrica de % de correcção do protocolo existente; **limiar numérico exacto a fixar antes de medir** (proposta: ≥ warp nos mesmos 7 vídeos). Quem decide que "chegou ao igual" é o Silvio, com o lado-a-lado visual + a métrica (D1 §d.4 Q17) |
| A3 | **ms/frame: média < 33 ms e p90 < 33 ms** | 7 vídeos, 4 modos, mesma máquina; média + p50 + p90 (fórmula `p90()` de `main.rs:504-513`). Números desta VM são indicativos; os do PC do Tony são os decisivos |
| A4 | **Custo do transplante ≤ 5 ms/quadro (média)** | Timer próprio no ramo novo (§4.3, D3 L8); se passar, discrimina-se por passo (a)–(h) e corta-se onde fugiu (§5.2) |
| A5 | **Memória: pico ≤ 1 GB** | Limiar do PoC Rust (MEMORY.md, THRESHOLDS); medir o pico na bateria e registar |
| A6 | **Testes unitários da geometria** | `tests/unidades.rs`: centro/raio da íris a partir dos 5 pontos; tabela do halo s=2..6 (0,25w/0,50w/0,75w/1,00w/1,25w); tecto de deslocamento 0,35×; máscara 9 pontos; clamp da sensibilidade (−1→3, <2→2, >6→6). Todos passam |
| A7 | **`cargo test` + `clippy` + build limpos** | Sem warnings novos; sem `unwrap` novo no caminho quente sem justificação registada |
| A8 | **Lado-a-lado visual vs warp nos 7 vídeos** | A íris visível é a real, sem distorção de esticamento ("olho derretido"); sem costura visível a s=3; sem glint duplicado; sem tremor visível. Julgamento do Silvio |
| A9 | **Taxa de gate registada** | `vezes_transplante_gate` por vídeo (olhos em que o gate passou o original, por motivo G1–G7); taxa alta num vídeo é um achado, não um falhanço — regista-se o motivo dominante |
| A10 | **Teste vivo E8 continua devido** | O transplante **não** se declara feito sem o teste vivo no PC do Tony (webcam real, reunião real). A Fase 3 fecha a implementação + medição em vídeo; o E8 fecha a prova ao vivo |

**O que NÃO é critério de aceitação da Fase 3:** qualidade igual ao Broadcast (não provado por nenhuma alternativa — D1 §c.9); Path B treinado; DirectML medido (não há modelo no Path A para acelerar); quadro dador (v2, D-11); Poisson (só se o gatilho do §3(f) disparar).

---

## §8 Perguntas abertas que o desenho NÃO fecha

### 8.1 Herdadas do D1 — as 20 perguntas (D1 §d.1–§d.4)

**d.1 Amostragem da esclera e da íris**

- **Q1 — Amostragem da esclera:** de que região se amostra (anel? faixas laterais? média?), com que raio, e como se evita amostrar vasos, sombra da pálpebra ou glint? **O que a fecharia:** bateria da Fase 3 com inspecção do crescente; se houver artefactos, afinar a região de amostragem (por exemplo, só faixas laterais junto aos cantos) e medir de novo.
- **Q2 — Íris sem levar a pálpebra junto:** quando o olho está semi-aberto, o disco está cortado. Amostra-se só a parte visível? **O que a fecharia:** vídeo real com olho semi-aberto; a v1 amostra o disco inteiro e recorta na renderização (§3(e)) — se a parte tapada-na-origem e visível-no-destino denunciar o transplante, passa-se a amostrar só a parte visível + preencher o resto com τ_iris.
- **Q3 — Raio da íris instável?** A precisão do raio em vídeo real 640×480 não foi confirmada. **O que a fecharia:** medir a estabilidade do raio (desvio-padrão quadro a quadro) nos 7 vídeos, com e sem One Euro (§3(h)).
- **Q4 — Glint viaja com a íris — mas para onde?** O glint recentrado fica no sítio fisicamente certo, ou devia ficar fixo (a luz não se moveu)? **O que a fecharia:** lado-a-lado em vídeo real com luz lateral; a v1 usa glint sintético na posição relativa do overlay (§3(c) ponto 5).
- **Q5 — Cor da íris vs. lentes:** o transplante deve preservar a opção de lente (tint sobre a íris amostrada) ou a lente fica para depois? **Fechada neste desenho:** preserva-se — tint sobre o disco transplantado (§3(c) ponto 6, D-07).
- **Q6 — Íris elíptica vs. circular:** que elipse, exactamente (raio horizontal/vertical, centro, rotação pela pose)? **O que a fecharia:** verificar a direcção dos pontos 469–472/474–477 (D3 L1) e medir se a elipse da abertura difere do disco circular de forma visível. A v1 usa disco circular + máscara da pálpebra (§3(a) ponto 4).

**d.2 Olho fechado, pestanejo, perfil, óculos**

- **Q7 — Olho fechado / pestanejo:** o que o Path A faz no quadro em que o olho está fechado — congela? some (fade-out imediato)? Com que latência se detecta o fecho? **Fechada em parte neste desenho:** passa o original com fade `Immediately` (G1, §3(g)); a latência (1–2 quadros de transição) é por medir na bateria.
- **Q8 — Perfil / ângulo grande (20°–30°):** reduz-se a opacidade linearmente? Mistura-se transplante + original? Além de 30° desliga-se ou mantém-se parcial? **O que a fecharia:** medir a queda progressiva nos 7 vídeos com ângulos conhecidos; a v1 usa a queda do perfil `nvidia-20-30` (G4, §3(g)) com a forma exacta por definir — candidata: queda linear da força entre 20° e 30°, a validar.
- **Q9 — Óculos:** armação a tapar parte da íris, reflexo a tapar a íris, óculos escuros — amostra-se através do reflexo? Desliga-se? **Fechada em parte:** desliga-se (gate G5, §3(g)) — não se amostra através do reflexo. O número interno de confiança da NVIDIA é DESCONHECIDO; o nosso gate é heurístico.
- **Q10 — Um olho tapado / um olho visível:** aplica-se só a um olho? **Fechada neste desenho:** sim — gate por olho (G6, §3(g)); o desenho por olho não obriga a tratar os dois juntos, ao contrário do patch único do Broadcast.
- **Q11 — Olho a olhar para baixo (`expandEyes`):** o Path A precisa de alargar a abertura? De quanto, com que forma? **O que a fecharia:** medição na Fase 3 com as constantes actuais (+0,25x/+0,40y — **nossas**, §2.4, D-09); se degradarem o transplante, ajustam-se ou desligam-se no modo transplante.

**d.3 Composição, feather e estabilidade temporal**

- **Q12 — Feather do halo:** a curva do feather (linear? gaussiana? em S?) não está em nenhuma fonte. **Fechada como escolha neste desenho:** smoothstep (§3(f), D-02), a validar em vídeo; Poisson só se o gatilho disparar.
- **Q13 — Estabilidade temporal:** suavização de quê, com que constante de tempo? **Fechada em parte:** One Euro sobre centro + raio (constantes = ponto de partida por medir) + rampa 150 ms + fade 0,5 s (§3(h), D-06).
- **Q14 — Transição olhar natural ↔ corrigido:** alternar 5–10 s / 3–5 s ou ficar sempre corrigido? **Fechada neste desenho:** alternar, com os tempos dele (D-07, §3(i)) — ponto de partida; o teste vivo decide se a alternância distrai.
- **Q15 — Dois blends no nosso programa:** onde vive o blend terminal? **Fechada neste desenho:** não há blend terminal na v1; o transplante compõe directo no frame (§2.6).
- **Q16 — Normalização pela pose:** `solvePnP` + rotação inversa completa, ou só correcção de rolagem? **Fechada como decisão neste desenho (D-13):** v1 só rolagem (o que o AICONTACT faz e o código já tem); `solvePnP` adiado. **Gatilho de revisita:** se a bateria mostrar inclinação/distorção sistemática do olho transplantado em guinada (yaw) grande, desenha-se a normalização 6DOF como trabalho próprio.

**d.4 Qualidade, medição e decisão**

- **Q17 — Critério de "igual ao Broadcast":** quem decide — comparação visual do Silvio? métrica numérica? Qual a métrica de % de correcção do Path A? **Fechada em parte:** Silvio + métrica do protocolo existente (§7 A2/A8); o limiar numérico fixa-se antes de medir.
- **Q18 — Raio da íris e escala do patch em vídeo real:** escalado a QUÊ (w? d ≈ 2w? largura da face?) e a que resolução se faz o transplante (patch nativo? 128×64? 256×64)? **Fechada em parte:** escalado a w; amostragem nativa, renderização na caixa 96×64 por olho (D-01, §2.1). A resolução óptima de renderização (96×64 vs 128×64) é por medir na Fase 3.
- **Q19 — Custo real do Path A:** cabe nos <33 ms com detecção + transplante? **O que a fecharia:** medição da Fase 3 (§5.3, §7 A3/A4). Estimativa deste desenho: 2–4 ms de transplante, total 12–16 ms — por confirmar.
- **Q20 — Decisões pendentes herdadas:** as 6 do §6.5 — **do Silvio**, não deste desenho.

### 8.2 Por medir, vindas do D2

- **M1 — Estabilidade do raio da íris nos 7 vídeos** (D2 §6 problema 6; = Q3). Sem isto não se sabe se o One Euro chega.
- **M2 — Velocidade do MI-GAN / LaMa a 128×64.** Nenhuma fonte a mediu (D2 §3.4/§3.5). Só interessa se o gatilho do §3(d) disparar.
- **M3 — Custo do preenchimento por difusão leve (tipo Telea) no crop 96×64.** O Telea mede <50 ms a 1024² (D2 §3.4) — o nosso crop é ~100× mais pequeno; o custo real é por medir.
- **M4 — Física do glint** (= Q4). Por validar em vídeo com luz lateral.
- **M5 — Constantes do One Euro** (ponto de partida §3(h)). Por afinar nos 7 vídeos.
- **M6 — Critérios de selecção do quadro dador** (D-11). Por definir antes da v2 — qual é o "melhor quadro de olhar-para-a-câmara" e como se sabe que a pessoa está a olhar para a câmara?
- **M7 — Direcção dos pontos 469–472 / 474–477** (D3 L1; = Q6). Por verificar contra a especificação pública do MediaPipe Iris ou empiricamente.
- **M8 — `pular = 0` vs `pular = 1` no modo transplante** (D3 L9). Por medir: se o tremor vier dos landmarks de 1 quadro atrás, força-se `pular = 0` e mede-se o custo.
- **M9 — DirectML na RX 580.** Só quando houver modelo (Path B). Ordem de medição: DirectML → NCNN+Vulkan → resto (D1 §c.8). Nada a medir no Path A — não há modelo para acelerar.

---

## Formato final

### Feito
- Documento de desenho escrito: `~/workspace/prototipo-teste/teste-03/RELATORIO_REDESENHO_FASE1.md` (este ficheiro).
- Lidos na íntegra e sintetizados: D1 `ENTRADAS_DESENHO.md` (geometria Broadcast, parâmetros AICONTACT, conclusões da pesquisa, 20 perguntas), D2 `PESQUISA_TRANSPLANTE_IRIS.md` (13 fontes novas/re-verificadas, 5 técnicas T1–T5), D3 `MAPA_CODIGO_RUST.md` (fluxo dos landmarks, modos actuais, E1–E6, L1–L9).
- **14 decisões tomadas e justificadas** (D-01–D-14), incluindo a decisão crítica L2 (amostragem a partir do quadro nativo, com fallback no quadro de trabalho), o feather smoothstep com Poisson adiado, nenhum modelo neural de inpainting na v1, gating conservador por olho, e a herança de pupila/fade/lentes/temporizador/plano B.
- **Correcção registada:** os factores +0,25x/+0,40y do `expandEyes` **não existem** em A1–A5; o 0,25 que existe é o factor do `xAxisOffset`; as constantes em `contato.rs:411-413` são interpretação nossa de unidades Unity — proveniência registada como nossa, não dele (§2.4, D-09).
- Divergência dos centros dos olhos registada (R54: 6 pontos; CHECKLIST R41-O7: 4 pontos) com hipótese de trabalho e método de confirmação (§2.3, D-10).
- Integração Rust especificada (E1–E6): enum, config, dispatch, UI, CLI, testes, ficheiro novo `src/transplante.rs`, resíduo `inferir_redesenho`/`meu_modelo.onnx` deixado inerte (D-12).
- Orçamento de desempenho com custo estimado por passo (§5.2), Path B só desenho (§6), critérios de aceitação da Fase 3 (§7), perguntas abertas (§8: 20 do D1 + 9 por medir do D2).
- Nada mexido em `inspecao-broadcast/` nem no índice/checklist do Broadcast. Nada compilado, nada baixado, nada ao GitHub, nenhuma conta criada.

### Testado, com números
- **Nada neste documento foi testado.** É um desenho, não uma medição. Os únicos números medidos citados são de outros trabalhos e estão atribuídos às suas fontes: `warp.onnx` 4,727 ms média (p50 1,483 ms) em CPU nesta VM (Fase 1 PoC Rust, `teste-03/poc/resultados/RELATORIO_FASE1.md:42`); detecção MediaPipe 9,21–11,10 ms/quadro (Fase 1 PoC); detecção nativa vs 640×480 (v07 26,6%→100%, v03 8,6%→62,1%, v05 81,8%→100% — `main.rs:900-910`); Mirada (M2 Max, 1280×720: landmarks 8 ms p50, FLX 0,4 ms, warp+blend 0,9 ms, 29,8 fps, ~21,5 ms/quadro — auto-reportado pelo autor); LaMa/MI-GAN/Telea a 1024² (hackcv, benchmark independente); `gaze-effect`: variação da posição da íris reduzida ~83% **medida em imagem, não em ângulo de referência** (auto-reportado).

### Não testado e motivo
- **Custo do transplante por passo (§5.2):** estimativas por ordem de grandeza (2–4 ms), não medidas. Motivo: o transplante ainda não foi implementado; a medição é a Fase 3 (§7 A3/A4).
- **Custo da UNet 128×64 (5–15 ms) e do treino (0,88 PFLOP, ~2,7 h ideais):** estimativas por escala/cálculo, não medidas (D1 §c.4).
- **Estabilidade do raio da íris, eficácia do One Euro, curva do feather, física do glint, queda 20°→30°:** por medir em vídeo real (Fase 3) — ver §8.
- **MI-GAN/LaMa a 128×64:** nenhuma fonte mediu; só interessa se o gatilho do §3(d) disparar.
- **DirectML na RX 580:** nada a medir no Path A (sem modelo); ordem de medição registada para o Path B (§6, §8 M9).
- **Licença BSD do checkpoint Hsu:** por re-verificar no repo de origem antes de qualquer uso (D2 §2.2). Licenças por verificar: framework UnityEyes/UnityEyes 2; `LICENSE` do Mirada (NOASSERTION); `LICENSE-WEIGHTS` do MI-GAN (conteúdo não lido); repo Roll Your Eyes (research-only declarado).
- **Linhagem do `warp.onnx`:** pista forte (~70%, Hsu 48×64 vs nosso 64×96), não confirmação ao nível do ficheiro (D2 §2.2).
- **Discrepância de grafia do repo Hsu:** `gaze-correction` (paper) vs `gaze_correction` (`THIRD_PARTY.md`) — por resolver, sem adivinhar URL.

### Problemas
1. **Correcção ao enunciado original (§2.4):** os factores +0,25x/+0,40y do `expandEyes` não existem nas fontes A1–A5. Se entrassem no desenho sem fonte, seria invenção. Registado com proveniência (nossa, não dele).
2. **Divergência nos centros dos olhos** (6 vs 4 pontos) — por confirmar em vídeo real (§2.3).
3. **Zona cinzenta jurídica em todos os datasets de olhar** (§6.3) — decisão do Silvio (§6.5).
4. **Regra do halo linear = escolha nossa** (§2.2); **curva do feather = escolha nossa** (§3(f)). Nenhuma das duas é medição NVIDIA.
5. **Duplicações no código** (`OLHOS`, `diametro_iris`, `alvo_iris`, `caixa_olho` em 2 cópias cada — D3 L6): risco de o transplante copiar a cópia errada ou criar uma terceira. Mitigação: importar de um só sítio (§4.7).
6. **O corrector não vê o quadro nativo hoje** (D3 L2): a decisão D-01 exige mudar a assinatura de `corrigir` e guardar os pontos nativos em `main.rs` — é a mudança mais invasiva da Fase 3, mitigada pelo fallback (fonte de trabalho).
7. **Fetch directo assinalado pelo sistema** (páginas `gaze-effect`/Mirada — D2): não se seguiu nada dele nem se descarregou nada; factos cruzados com excertos da busca web.
8. **Nenhuma alternativa entrega, hoje, qualidade igual à do Broadcast com prova** (D1 §c.9) — o Path A é o primeiro passo para a construir, não a prova de que chega lá. O teste vivo E8 continua devido (§7 A10).
9. **Patentes em redor do tema** (Intel US 11.699.217; US 20240242458) — não copiar reivindicações.

### Decisão necessária (do Silvio — não decididas por este desenho)
1. As 6 decisões do §6.5 (CPU por defeito + RX 580 opcional; zona cinzenta dos datasets; Kaggle vs local; UNet supervisionada vs GAN; publicação futura; OTA do Tonny — pendente, nada disto depende dela).
2. Limiar numérico exacto da % de correcção (§7 A2) — a fixar antes de medir.
3. Se a Fase 3 mostrar que o alargamento `expandEyes` actual degrada o transplante ao olhar para baixo: ajustar as constantes (nossas) ou desligar o alargamento no modo transplante (§2.4, §8 Q11).
4. Se o gatilho do §3(f) disparar (costura visível a s=3 com smoothstep): autorizar a implementação do Poisson como alternativa medida.
5. Se o gatilho do §3(d) disparar (costura visível no crescente com esclera + difusão): autorizar a medição do MI-GAN a 128×64 como segunda linha (depois de verificadas as licenças do §6 — `LICENSE-WEIGHTS` por ler).

## Fontes

- D1: `~/workspace/prototipo-teste/teste-03/redesenho-fase1/ENTRADAS_DESENHO.md` (geometria Broadcast R53/R54/R45/R33 + parâmetros AICONTACT A1–A5 + pesquisa REDESENHO_CPU_PESQUISA / VERIFICACAO / ALTERNATIVAS_REDESENHO_RX580_CPU).
- D2: `~/workspace/prototipo-teste/teste-03/redesenho-fase1/PESQUISA_TRANSPLANTE_IRIS.md` (gaze-effect, Hsu et al. 2019, Mirada, Intel ECC-Net, UnityEyes 1/2, EyeOpener, Banf & Blanz 2009, GazeDirector, EditGaze, CFGR, ComfyUI-Maxine-EyeContact, SecNet, patente US 20240242458, GazeFlow re-verificado, ST-ED, LaMa, MI-GAN, RTGaze, Roll Your Eyes, GazeGaussian v2).
- D3: `~/workspace/prototipo-teste/teste-03/redesenho-fase1/MAPA_CODIGO_RUST.md` (programa Rust em `~/workspace/prototipo-teste/teste-03/contato-visual/`: `src/*.rs`, `Cargo.toml`, `config.json` local).
- Medições nossas citadas: `~/workspace/prototipo-teste/teste-03/poc/resultados/RELATORIO_FASE1.md:42` (warp.onnx 4,727 ms; detecção 9,21–11,10 ms).
