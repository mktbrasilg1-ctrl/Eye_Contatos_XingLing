# PESQUISA — Transplante de íris / inpainting de esclera / redesenho de olhar em CPU

**Data:** 2026-12-07 (noite) / 2026-12-08 ~00:40
**Frente:** D2 — nova pesquisa web (FRENTE D2 do NOVO PROJETO, motor de REDESENHO dos olhos, Rust)
**Ordem do Silvio (2026-12-07 ~21:33):** orientação FECHADA, criar o projeto. Broadcast continua em paralelo — nada foi mexido em `inspecao-broadcast/` nem no índice/checklist do Broadcast.
**Âmbito:** só pesquisa. Nada foi baixado, instalado, compilado, prototipado ou executado nesta tarefa; nenhuma conta criada. Só se leram papers, docs, READMEs e ficheiros de licença. Nenhum código-fonte GPL/LGPL/AGPL foi lido (regra A8). Nada ao GitHub.
**Base lida primeiro:** `REDESENHO_CPU_PESQUISA.md` (manhã) + `REDESENHO_CPU_VERIFICACAO.md` + `ALTERNATIVAS_REDESENHO_RX580_CPU.md` (noite) — este relatório NÃO repete os veredictos deles, só acrescenta o que é novo ou re-verificado.
**Nota de segurança:** um dos fetches directos desta tarefa (páginas do `gaze-effect`/`Mirada`) foi assinalado pelo sistema como não tendo passado uma verificação de segurança. Não se seguiu nada do que essas páginas pedem nem se descarregou/instalou nada a partir delas; os factos aí recolhidos foram cruzados com os excertos das mesmas páginas já devolvidos pela busca web antes do fetch. Recomenda-se re-verificar a licença do checkpoint Hsu no repo de origem antes de qualquer uso.

## 1. Resposta em uma frase

**A pesquisa nova encontrou o que a da manhã não tinha: existe, desde 2026, um projecto MIT (`gaze-effect`) que faz exactamente o redesenho não-neural que o Path A propõe (deformação local da íris + completamento da esclera, com landmarks da íris do MediaPipe) — e encontrou a linhagem do nosso `warp.onnx` (Hsu et al. 2019, fluxo + relighting, licença BSD em 3 cláusulas segundo o `THIRD_PARTY.md` do `gaze-effect`) — mas continua a não existir nenhum modelo generativo pronto para redesenhar olhos em CPU; o Path A sai desta ronda com 5 técnicas concretas e confirmadas por fontes independentes (§5).**

## 2. Por fonte — veredicto, o que informa o Path A, licença/pesos

Legenda: **ÚTIL** = informa directamente o desenho do Path A; **ÚTIL PARCIAL** = informa um aspecto ou serve de referência; **INÚTIL** = não serve como artefacto nem como desenho para o Path A. Confirmação % = grau de confirmação da afirmação central sobre a fonte (100% = provado no documento lido + fonte independente de acordo).

### 2.1 `gaze-effect` (daitomanabe, 2026) — ÚTIL (a fonte mais importante desta ronda)

- **O que faz:** efeito de contacto ocular em tempo real para macOS, **não-neural em primeiro lugar**: MediaPipe por quadro (face, íris, pálpebras, aberto/fechado, matriz de pose da cabeça); normaliza a região do olho (rotação/escala); calcula a posição-alvo a partir da pose da cabeça + modelo aproximado do globo ocular; faz **"deformação local da íris e completamento da esclera"**; compõe **só dentro das pálpebras**, em luz linear, com alfa correcto; estabiliza posição-alvo, tamanho, força de correcção e a componente de esclera completada (alinhada); em olho fechado, perda de seguimento ou qualidade insuficiente, **deixa passar o quadro original** (não guarda imagem antiga de olho aberto). Tem ainda calibração pessoal (olhar para a lente 2+ s, 36+ quadros, perfil por pessoa) e um modo "neural trial" opcional com o modelo de Hsu (ver §2.2). O teste de vídeo usa um modo de preenchimento por `inpaint` (offline, 12 fps amostrados).
- **Código/pesos:** repo público, 21 estrelas, 16 commits, criado 2026-05-05; Swift core + worker Python por pipe; 24 fps (Apple Silicon). **Só se leu o README e o `THIRD_PARTY.md`** — o código-fonte MIT existe e pode ser consultado na fase de desenho, mas não foi lido nesta tarefa.
- **Licença:** **MIT** (código do projecto); termos de modelos terceiros em separado (`THIRD_PARTY.md`).
- **O que informa o Path A:** quase tudo — é a prova de existência de que o redesenho não-neural funciona ao vivo: (1) deformar a íris localmente em vez de a mover como bloco; (2) completar a esclera como passo separado e estabilizado; (3) compor só dentro das pálpebras; (4) **gating por qualidade por olho** (resolução, desfoque, desacordo na fronteira da íris, reflexo, aberto/fechado, oclusão) com passagem do original quando falha; (5) calibração pessoal curta (2 s / 36 quadros a olhar para a lente) como perfil opcional; (6) medição honesta: variação da posição da íris reduzida ~83% **medida em imagem, não em ângulo de olhar de referência** — o próprio README diz que não é comparação com verdade de ângulo.
- **Confirmação:** 95% (README lido directamente; os números de desempenho são auto-reportados pelo autor, não verificados por nós).
- **Limite:** macOS/Apple Silicon; a câmara virtual (Core Media I/O) ainda não está implementada (só pré-visualização local); precisão "ainda em progresso" segundo o próprio README.

### 2.2 Hsu et al. 2019, "Look at Me! Correcting Eye Gaze in Live Video Communication" (ACM TOMM) — ÚTIL PARCIAL (linhagem do `warp.onnx`)

- **O que faz:** CNN de warping (extensão do DeepWarp + Dense blocks + 4 funções de perda novas: preservar a forma do globo/pálpebras forçando píxeis do mesmo componente a moverem-se de forma semelhante; minimizar mudanças de cor na periferia); estima dinamicamente os ângulos de rotação do globo a partir da geometria câmara–ecrã–olhos; tempo real num portátil comum (afirmação do paper, sem número de ms no texto lido).
- **Código/pesos:** o paper diz que se libertaram "source codes, the trained model, and the collected gaze dataset for public use" em `github.com/chihfanhsu/gaze-correction` (grafia do paper; o `THIRD_PARTY.md` do `gaze-effect` grafa `gaze_correction` — **discrepância de grafia por resolver, não adivinhar**). O modelo é BGR 48×64 e prevê **fluxo inverso + relighting** ("inverse flow and relighting") — a mesma formulação do nosso `warp.onnx` (flow + bright). Os assets ONNX foram convertidos pelo projecto `coreml-eye-contact` (segundo o `THIRD_PARTY.md`).
- **Licença:** o `THIRD_PARTY.md` do `gaze-effect` reproduz como "Original checkpoint license" um texto de licença BSD em 3 cláusulas ("Copyright 2019 Chih-Fan Hsu", redistribuição permitida com condições). **Re-verificar no repo de origem antes de qualquer uso** (ver nota de segurança no topo).
- **O que informa o Path A:** (1) é a **pista mais forte até agora para a proveniência do `warp.onnx`** — formulação idêntica (fluxo + brilho), mesmo domínio (correcção ao vivo em CPU) — mas **NÃO confirmada ao nível do ficheiro** (o nosso ficheiro é 64×96, o modelo Hsu é 48×64; pode ser variante/retreino do Icontact); (2) as 4 perdas de forma/cor são o desenho a copiar se algum dia se treinar um warp nosso; (3) confirma que o tecto do warp (~15°, ver Mirada §2.3) já era conhecido em 2019.
- **Confirmação:** paper existe 90% (lido via ar5iv + resumo); linhagem do `warp.onnx` **~70% (plausível, não provado)**; licença BSD do checkpoint 60% (só via documento terceiro, por re-verificar).

### 2.3 Mirada (jc-gt3rs/Mirada, 2026) — ÚTIL PARCIAL (engenharia do pipeline warp em tempo real)

- **O que faz:** app macOS (Apple Silicon) de correcção de olhar ao vivo e em ficheiro, com câmara virtual; usa a rede **FLX** (de Hsu et al. 2019) na Neural Engine + warp em resolução total num kernel Metal. Pipeline: Vision (face + 6 pontos por olho + pupilas) → suavização One Euro → gate (piscar? cabeça virada? face pequena?) → geometria θ (ângulo centro-do-ecrã → câmara, fórmula de Hsu 2019) → estimativa do olhar φ (pupilas + yaw da cabeça) → correcção α = clamp(θ − φ) · força · fade → dois crops de olho 64×48 **+ mapas de âncora de 12 canais** → FLX → fluxo + pesos de luz → warp em resolução total + correcção de luz + mistura com feather.
- **Números medidos pelo autor (M2 Max, 1280×720):** landmarks 8 ms p50; FLX 0,4 ms (1,4 ms com amostragem de crop); warp+blend 0,9 ms; 29,8 fps sustentados ao vivo, ~21,5 ms/quadro, 0,55% de quadros perdidos, memória ~53 MB em 30 min; ficheiros a 7,8× tempo real a 1080p.
- **Limites honestos (do próprio README):** até ~15° parece natural; acima de 20–25° a íris borra/abaúla; FLX treinado em 37 voluntários de uma só população; olhar vertical é a estimativa mais fraca; "não iguala o Maxine Eye Contact".
- **Código/pesos:** repo público, criado 2026-10-13, 0 estrelas, 2 commits; tem ficheiro `LICENSE`, mas o GitHub detecta "Other (NOASSERTION)" — **licença NÃO verificada como permissiva; não reutilizar código sem ler o `LICENSE`**.
- **O que informa o Path A:** (1) **mapas de âncora de 12 canais** como entrada extra da rede — ideia de condicionamento transferível para o Path B; (2) **aplicar o fluxo de baixa resolução aos píxeis originais em resolução total** (não fazer upscale do crop) — é o que preserva o detalhe nativo e é directamente aplicável ao nosso warp/transplante; (3) fórmulas fechadas para θ e φ (com ganhos g_h=4,0, g_v=7,5 e o factor τ que impede que uma íris virada para o canto leia como olhar vertical) — referência de calibração; (4) One Euro + fade + gate como padrão de estabilização temporal; (5) o tecto de ~15° do warp, medido na prática por um terceiro independente.
- **Confirmação:** 90% (README lido directamente; números auto-reportados pelo autor).

### 2.4 Intel ECC-Net (Isikdogan et al., arXiv:1906.05378, WACV 2020) — ÚTIL PARCIAL (formulação, não artefacto)

- **O que faz:** CNN que recebe um patch de **um só olho a 64×32** + vector de olhar-alvo e produz **campo vectorial + mapa de brilho** — a mesma formulação do `warp.onnx`. Não precisa do ângulo de redireccionamento (infere o olhar de entrada implicitamente). Treino **bidireccional** em dados sintéticos UnityEyes (3.200 conjuntos × 40 olhares = 128.000 imagens, ~2,5 M pares) refinados por GAN + dataset natural (3.125 pares, 200+ participantes). Mecanismos de controlo: força da correcção, anti-"creepy", consistência temporal. Afirma correr "end-to-end em tempo real num CPU comum, sem hardware dedicado" — **sem nenhum número de ms/fps no texto lido**.
- **Código/pesos:** **nenhum link de código/pesos no paper** (busca por "github" no texto: zero ocorrências); **nenhum número de latência** (buscas por "millisecond"/"fps": zero ocorrências).
- **Licença / patente:** o método está coberto pela patente US 11.699.217 (2023, "Generating gaze corrected images using bidirectionally trained network", Intel) — **não copiar as reivindicações; serve só como referência de formulação**.
- **O que informa o Path A:** (1) o patch por olho 64×32 + olhar-alvo como entrada é a granularidade certa para pensar o Path B; (2) treino bidireccional + dados sintéticos com rótulos perfeitos é a receita para gerar pares sem depender de datasets NC (ver UnityEyes §2.5); (3) os mecanismos de controlo (força, anti-creepy, temporal) são a checklist de segurança do Path A.
- **Confirmação:** paper existe 100% (lido); "tempo real em CPU" como afirmação do paper 100%, como medição **não verificado (0 números)**.

### 2.5 UnityEyes (Wood et al. 2016, ETRA) + UnityEyes 2 (ETRA 2025) — ÚTIL PARCIAL (para o Path B, não para o A)

- **O que faz:** gerador sintético de imagens da região do olho: modelo 3D generativo do olho + rendering em tempo real; 1 milhão de imagens com metadados JSON (olhar, landmarks). O UnityEyes 2 (Trovato & Tobin et al., ETRA 2025) é **open source e personalizável**: distribuições de pose do olho, intrínsecos/extrínsecos da câmara, multi-câmara, iluminação variada; baseado no código original do UnityEyes.
- **Código/pesos:** framework "disponibilizado gratuitamente para a comunidade de investigação" (cl.cam.ac.uk/research/rainbow/projects/unityeyes/). **Licença do framework NÃO verificada nesta tarefa** — verificar antes de usar.
- **O que informa o Path A:** directamente, pouco — a íris sintética não é a íris real da pessoa. Indirectamente: (1) é a **fonte de dados emparelhados com rótulos perfeitos para o Path B** sem datasets NC (o Intel ECC-Net usou-o exactamente assim); (2) o modelo 3D do olho (globo + pálpebras) é a referência de desenho para modelar a região do olho no Path A.
- **Confirmação:** 85% (papers + página do projecto lidos via busca; licença por verificar).

### 2.6 EyeOpener (Shu et al., ACM TOG 2016) — ÚTIL PARCIAL (variante "quadro de referência" do Path A)

- **O que faz:** edição de olhos por exemplo — encontra um conjunto de olhos "bons" na **colecção pessoal de fotos do utilizador** e transfere-os para a imagem-alvo. Pipeline: estimação 3D da face, warping, **relighting, harmonização**, segmentação, composição. Avaliação por crowd-sourcing.
- **Código/pesos:** paper de 2016 (ACM Trans. Graph. 36(1), art. 1); código/pesos não levantados nesta tarefa.
- **Licença:** não verificada.
- **O que informa o Path A:** a variante mais importante a seguir ao transplante do próprio quadro — **o dador pode ser outro quadro do mesmo vídeo** (um quadro de calibração em que a pessoa olha para a câmara), não só a íris do quadro actual. Em vídeo ao vivo isto é exequível: guardar o melhor quadro de olhar-para-a-câmara por pessoa/sessão e usar os olhos dele como dador. E a checklist de composição (relighting + harmonização) é a mesma que o Path A precisa.
- **Confirmação:** 90% (paper confirmado via PDF da Stony Brook).

### 2.7 Banf & Blanz 2009, "Example-based rendering of eye movements" (CGF 28(2):659–666) — ÚTIL PARCIAL (antepassado conceptual)

- **O que faz:** modelo morfável da face; deforma as pálpebras por exemplo e **desliza a íris pela superfície do modelo com interpolação de coordenadas de textura**. Malha única (face + olhos juntos), por isso só funciona quando a pessoa olha em frente (segundo o GazeDirector).
- **Código/pesos:** nenhum levantado; requer scans 3D / 3DMM.
- **O que informa o Path A:** é o antepassado conceptual directo do transplante de íris — "deslizar a íris com coordenadas de textura" é o transplante de íris em linguagem de 2009. Não é implementável directamente (precisa de modelo 3D), mas valida o desenho: a íris move-se sobre uma superfície, não se estica como píxel.
- **Confirmação:** 90% (citado e descrito de forma concordante no GazeDirector e no GazeAnimation/TIP 2022).

### 2.8 GazeDirector (Wood et al., Eurographics 2018, arXiv:1704.08763) — ÚTIL (blueprint de desenho, re-lido na íntegra)

- **O que faz (re-lido no texto integral):** taxonomia em 3 famílias — novel-view synthesis, **eye-replacement** ("os métodos mais realistas recolhem imagens dos olhos da mesma pessoa a olhar para a câmara e compõem-nas na face original"), eye-warping. Modelo em duas partes (face generativa + globo articulado); parâmetros Φ = forma, textura, pose, iluminação; ajuste por analysis-by-synthesis; redireccionamento em 2 passos: (1) warp das pálpebras com fluxo denso derivado do modelo; (2) renderização e composição dos globos redireccionados.
- **Detalhes novos para o Path A, extraídos do texto integral:** o modelo do globo capta a variação da **cor da íris como um RGB τ_iris** + reflexos de ambiente com mapas esféricos; a função robusta **ρ(e)=min(√T,e)** atenua outliers e "é importante para recuperar a cor da íris na presença de fortes brilhos especulares"; o modelo de cor da íris foi **simplificado para robustez**; **"blur the boundary between the skin and eyeball to soften the transition"** (desfocar a fronteira pele/globo). A palavra "sclera" **não ocorre** no paper — a esclera está dentro da textura do globo.
- **Código/pesos:** nenhuma implementação pública verificada (como na manhã).
- **O que informa o Path A:** o blueprint — (1) tratar globo e pálpebra como partes separadas; (2) a cor da íris como parâmetro RGB recuperado do quadro, com perda robusta contra brilhos especulares; (3) desfocar a fronteira pele/globo na composição; (4) fluxo das pálpebras derivado do modelo, não aprendido.
- **Confirmação:** 100% (texto integral lido).

### 2.9 EditGaze (editgaze.com, produto comercial) — ÚTIL PARCIAL (validação da arquitectura em camadas)

- **O que faz:** editor web que substitui o interior do olho por **camadas sintéticas controláveis (esclera, íris, pupila, sombra, highlight) cortadas à máscara de abertura do olho** definida por landmarks; mantém pálpebras, pestanas, pele; controlos de direcção do olhar, aspecto da íris, tamanho da pupila, brancos, sombras, highlights, máscaras de abertura.
- **Código/pesos/licença:** produto comercial (SaaS); **sem código nem licença** — só a descrição da técnica.
- **O que informa o Path A:** valida a arquitectura em camadas cortadas à abertura da pálpebra — a mesma do nosso overlay, mas com o detalhe-chave de que **todo o conteúdo sintético é cortado à abertura entre as pálpebras** e as pálpebras/pestanas ficam por cima. É a regra de composição nº 1 do Path A.
- **Confirmação:** 80% (guia do produto lido; é marketing de produto, não paper).

### 2.10 CFGR — Coarse-to-Fine Gaze Redirection (Chen et al., WACV 2021, arXiv:2004.03064) — ÚTIL PARCIAL (ideia, não artefacto)

- **O que faz:** ramo grosso aprende a transformação espacial (warp) + ramo fino é um gerador com aprendizagem residual condicional + discriminador multi-tarefa; módulo NPG (Numerical and Pictorial Guidance) que junta **gazemap pictórico + ângulos numéricos** como guia.
- **Código/pesos:** o repo `jingjingchen777/CFGR` existe mas contém **só o README ("Official Code will release soon")** — o código nunca foi libertado; 5 estrelas, 4 commits, criado 2020-11-05; sem ficheiro de licença.
- **O que informa o Path A:** (1) a decomposição "warp grosso + residual fino" é a ponte entre o Path A e o Path B (o transplante faz o grosso; um residual pequeno faria o fino); (2) o **gazemap** (representação pictórica do olhar) como condicionamento é uma ideia transferível para o Path B.
- **Confirmação:** 95% (paper + repo lidos directamente).

### 2.11 ComfyUI-Maxine-EyeContact (aifirst-studio, 2026) — ÚTIL PARCIAL (só o passo de cor da íris)

- **O que faz:** integração ComfyUI do NIM Maxine Eye Contact (NVIDIA, GPU, NGC — **inutilizável para nós**). O que interessa: passo experimental **CPU de correspondência da cor da íris** ("iris-colour matching") para reduzir as mudanças de cor introduzidas pelo redireccionamento, com condições conservadoras de salto (olhos incertos, pequenos ou fechados são saltados); usa um modelo MediaPipe de landmarks de 3,8 MB com checksum.
- **Código/pesos:** repo público, criado 2026-10-05, 0 estrelas; **licença MIT** (a integração; os termos NVIDIA aplicam-se em separado ao NIM). Só se leu o README — os ficheiros `iris_color.py` / `color_worker.py` (MIT) existem e podem ser consultados na fase de desenho.
- **O que informa o Path A:** a correspondência de cor da íris é um passo separado e barato em CPU, a seguir ao transplante — e com **gating conservador** (saltar quando incerto). É o passo 4 do §5.
- **Confirmação:** 90% (README lido directamente).

### 2.12 SecNet — Semantic Eye Completion in Implicit Field (NeurIPS 2022) — INÚTIL

- **O que faz:** completamento semântico de **imagens de profundidade** do olho (point cloud com rótulos pupila/íris/esclera); avaliado em scans sintéticos UnityEyes; aplicação em estimação do olhar.
- **Veredicto:** **inútil para o Path A** — é profundidade 3D, não RGB; não há técnica de preenchimento 2D aproveitável.
- **Confirmação:** 85% (abstract NeurIPS lido).

### 2.13 Patente US 20240242458 (2024), "Adjusting a digital representation of a head region" — ÚTIL PARCIAL (só como referência)

- **O que faz:** correcção do olhar com exigências mínimas de hardware ("at or near input frame rate") via **dados de referência + instruções de edição seleccionadas por vector de características** do patch-alvo — uma abordagem por tabela de consulta (lookup), não por rede.
- **Veredicto:** técnica de referência apenas; **é patente — não implementar a partir das reivindicações**. Regista-se como prior art da ideia "instruções pré-computadas por vector de características".
- **Confirmação:** 75% (resumo da patente lido).

## 3. Re-verificações pedidas (estado actual, Dez 2026)

### 3.1 GazeFlow (CVI-SZU) — estado INALTERADO; dois detalhes novos

- **Re-verificado directamente no repo (2026-12-08):** licença **MIT** (código); TF 2.3 + TFGENZOO; `CUDA_VISIBLE_DEVICES=0` em todos os comandos; modelo pré-treinado ETH-XGaze no Drive; licença dos pesos **por declarar**; 51 estrelas, 20 commits, último commit `bfe6fd1`.
- **Detalhes novos:** (1) o README diz que **"The other processed datasets (UT, ETH-XGaze) are lost"** — os datasets processados perderam-se (só o MPIIGaze processado está no Drive); (2) a demo de rosto inteiro faz **"crop eyes and paste with poisson blending"** — o **Poisson blending é o método de composição do próprio GazeFlow** (confirma a técnica do §5.3 a partir de uma segunda fonte independente).
- **Veredicto inalterado:** candidato depois do Path A, não pronto para CPU. Confirmação 95%.

### 3.2 GAZEFLOW (nome) — TERCEIRA colisão, não confundir

- Existe agora um **terceiro** "GazeFlow": **"GAZEFLOW: From Human Gaze Behavior to Generative Egocentric Gaze Prediction"** (NeurIPS 2026, arXiv:2609.38519) — **predição de olhar egocêntrico** por conditional flow matching, NÃO é redireccionamento do olhar. Não serve o objectivo. (As outras duas colisões já conhecidas: CVI-SZU 2021, redireccionamento; e o de estrabismo/CHI EA '26, arXiv:2602.19966v1.)

### 3.3 ST-ED — estado INALTERADO

- Busca dirigida por "ONNX export / fork 2025" não devolveu nada além do próprio paper (NeurIPS 2020, arXiv:2010.12307) e da página do projecto ETH. **Nenhuma exportação ONNX, nenhum fork, nenhuma actualização.** Continua referência de arquitectura apenas; bloqueado por licença (GPL/MIT dual com excepções NVIDIA; pesos sem licença declarada). Confirmação 90%.

### 3.4 LaMa — re-verificado; NOVO: variante quantizada OpenCV 2025 (93 MB)

- **Números frescos de CPU (benchmark independente, hackcv, Intel Mac 12 núcleos, ONNX Runtime CPU):** LaMa **2,1 s**, MI-GAN **0,8 s**, Telea **<50 ms** por imagem com máscara a 1024². Dois achados de engenharia: (1) o tempo é **aprox. independente da resolução de entrada** (o modelo normaliza internamente); (2) **crop local bate resize da imagem inteira** — preservar detalhe de alta frequência.
- **NOVO (2025):** o OpenCV fez quantização por blocos do LaMa → **`inpainting_lama_2025jan.onnx`, ~93 MB** (vs ~208 MB do big-lama FP32), **2,5 s em CPU a 512×512**; PRs para o opencv model zoo; licença Apache-2.0 (código). Pesos treinados no Places2 — uso comercial não garantido (aviso do FrameShift).
- **Outros números:** OpenSfM (M5 Pro, ORT CPU): big-lama **0,47 s** por crop de 512; tabela Springer: LaMa 50,98 M params, 132,25 GFLOPs, CPU **0,96 s** a 256×256.
- **Veredicto inalterado:** preenche a partir do contexto — **não desenha uma íris a olhar para a câmara**. Serve, no máximo, como backend de preenchimento da área vacada no Path A; a velocidade a 128×64 **não foi medida** em nenhuma fonte. Confirmação 90%.

### 3.5 MI-GAN — re-verificado directamente; licença MIT CONFIRMADA

- **Repo lido directamente (2026-12-08):** `Picsart-AI-Research/MI-GAN`, ICCV 2023, **licença MIT** (ficheiro `LICENSE` na raiz), 716 estrelas; existe ficheiro **`LICENSE-WEIGHTS`** (conteúdo não lido nesta tarefa); pesos pré-treinados no Drive (`migan_512_places2`, **`migan_256_ffhq`** — variante treinada em FFHQ, mais relevante para a região do olho do que Places2); `scripts/create_onnx_pipeline.py` converte o pipeline todo para ONNX (entrada: imagem uint8 + máscara uint8; o pipeline faz crop à volta da máscara, resize para 512, normalização e blending); ONNX pré-convertido no HF com **28.079.181 bytes**; nota do README: a implementação tem operações de resolução fixa (`filter_const`/`noise_const`) — para suporte totalmente convolucional é preciso torná-las dinâmicas.
- **Benchmarks (públicos):** 0,8 s a 1024² (hackcv); ~1 s num CPU de portátil, single-thread (dev.to).
- **Veredicto:** o **melhor inpainter leve com licença permissiva** para o passo de preenchimento da esclera no Path A; continua a ser preenchimento por contexto (não desenha íris); velocidade a 128×64 **não medida**. Confirmação 95% (licença MIT confirmada na página do repo).

### 3.6 RTGaze (AAAI 2026) — repo existe mas está VAZIO

- **O repo `hengfei-wang/RTGaze` existe** (criado 2025-11-13, 5 estrelas, 2 commits) mas contém **só o `README.md`** — sem código, sem licença, sem pesos. A nota papernotes ("Code: None", "Code Not Open-Sourced") está efectivamente certa.
- **Paper (arXiv:2511.11289):** triplane neural rendering + injecção do olhar nas **características de alta frequência** (não nas de baixa — a ablação mostra que injectar em baixa degrada o FID de 38,346 para 67,298 e o erro de olhar de 9,047° para 18,973°); destilação de prior 3D; **61 ms/imagem numa RTX 3090** (0,026 s encoding + 0,035 s rendering); FID 38,346 no ETH-XGaze.
- **Veredicto:** inútil como artefacto; referência de arquitectura apenas — e a ideia "olhar → características de alta frequência" é transferível para o Path B. Confirmação 95%.

### 3.7 Roll Your Eyes (ACM MM 2025) — repo CONFIRMADO, mas research-only + CUDA + por sujeito

- **O repo `rollyoureyes/Rollyoureyes` existe** (criado 2025-09-15, 3 estrelas, 4 commits) com código completo (`train.py`, `gaze_redirection.py`, ...). Tem ficheiro `LICENSE`, mas o GitHub detecta **"Other (NOASSERTION)"**; o README diz "released under its license (see LICENSE); **research use only**".
- **Exigências:** 3DGS (diff-gaussian-rasterization, licença não-comercial), 3DGazeNet, ETH-XGaze raw, licença BFM, CUDA 11.3 / torch 1.12 / PyTorch3D / Kaolin; **avatar treinado por sujeito** (um sujeito ETH-XGaze de cada vez).
- **Detalhe útil:** o output inclui **render só do globo ocular + visibilidade do globo** — a separação globo/rosto como renders independentes é uma ideia de composição transferível.
- **Veredicto:** inútil para nós (research-only, por sujeito, CUDA); referência de técnica apenas: rotação explícita do globo 3D + deformação adaptativa da face em redor. Confirmação 95%.

### 3.8 GazeGaussian v2 — estado inalterado

- arXiv:2411.12981v2 confirma: two-stream 3DGS (rosto + olhos separados), "Gaussian Eye Rotation Representation", código em `ucwxb.github.io/GazeGaussian`. Continua excluído (CUDA). Confirmação 90%.

### 3.9 Nota "GazeGAN" — precisão nova

- O paper de Zhang et al. 2019 (arXiv:1906.00805) chama o seu próprio modelo de **"GazeGAN"** na conclusão ("we have presented a simple and novel model, GazeGAN, for gaze correction"). Ou seja: o NOME existe na literatura (Zhang 2019, GAN de inpainting), mas a atribuição **"GazeGAN (CVPR 2022, Chen et al., NVIDIA)" continua a NÃO existir e não deve ser citada**. Confirmação 100% (texto do paper lido).

## 4. O que NÃO foi encontrado (e porquê)

- **Nenhum "transplante de íris" com esse nome na literatura:** a busca por "iris transplant / iris re-rendering / iris texture sampling" não devolveu nenhum paper ou repo com esse termo — a técnica existe dispersa (GazeDirector: globo 3D com textura recuperada; Banf & Blanz: deslizar a íris por coordenadas de textura; `gaze-effect`: deformação local da íris), mas ninguém a empacotou com esse nome. O Path A continua a ser uma construção nossa a partir destas peças, não um download.
- **Nenhum inpainting de esclera dedicado:** não há paper nem modelo de "sclera inpainting" — a esclera é sempre preenchida como parte do inpainting genérico (LaMa/MI-GAN) ou da textura do globo (GazeDirector/UnityEyes). O preenchimento da área vacada no Path A faz-se com esclera amostrada + inpainting genérico leve, não com um modelo dedicado.
- **Nenhum redireccionamento não-neural novo em 2025–2026:** os únicos projectos não-neurais activos são o `gaze-effect` (2026) e o Mirada (2026, híbrido: rede pequena + warp clássico). Todo o resto de 2025–2026 é 3DGS, NeRF/triplane ou difusão — GPU e pesado.
- **Nenhum modelo generativo público novo para CPU:** a conclusão da manhã mantém-se. RTGaze e Roll Your Eyes são os únicos trabalhos 2025–2026 de redireccionamento com código, e nenhum dos dois é utilizável (RTGaze: repo vazio; Roll Your Eyes: research-only, CUDA, por sujeito).

## 5. As 5 técnicas concretas que o Path A deve aproveitar

Estas são as peças que a pesquisa desta ronda confirma, cada uma com a sua fonte. Nenhuma foi testada — são desenho, não medição.

### T1 — Amostrar a íris real e re-renderizá-la centrada, com a íris como parâmetro de cor RGB
**Fontes:** GazeDirector (§2.8: cor da íris como RGB τ_iris recuperado do quadro; perda robusta ρ(e)=min(√T,e) contra brilhos especulares) + `gaze-effect` (§2.1: deformação local da íris) + Banf & Blanz (§2.7: deslizar a íris por coordenadas de textura).
**Desenho:** extrair o disco da íris do próprio quadro (landmarks da íris do MediaPipe → centro + raio), re-renderizá-lo na posição de olhar-para-a-câmara com a forma elíptica dada pela abertura da pálpebra, e transportar o brilho especular COM a íris (o brilho pertence à íris, não ao sítio onde ela estava). A cor da íris se estima como parâmetro RGB com perda robusta a outliers (brilhos).

### T2 — Preencher a área vacada com esclera amostrada + inpainting leve por camadas
**Fontes:** `gaze-effect` (§2.1: completamento da esclera como passo separado e estabilizado) + MI-GAN (§3.5: MIT, ONNX 28 MB, variante FFHQ-256) + LaMa (§3.4: variante quantizada 93 MB, 2025) + hackcv (§3.4: Telea <50 ms; **crop local bate resize**).
**Desenho:** primeiro esclera amostrada do próprio olho (o overlay actual já faz isto); o que faltar, preencher com inpainting — Telea (OpenCV, <50 ms, sem modelo) como primeira linha e MI-GAN-ONNX como segunda linha, sempre sobre o **crop do olho** (nunca sobre o quadro inteiro). Velocidade a 128×64 por medir.

### T3 — Compor por camadas cortadas à abertura da pálpebra + Poisson blending + desfoque da fronteira
**Fontes:** EditGaze (§2.9: camadas esclera/íris/pupila/sombra/highlight cortadas à máscara de abertura; pálpebras por cima) + GazeFlow (§3.1: "crop eyes and paste with poisson blending") + GazeDirector (§2.8: desfocar a fronteira pele/globo) + Mirada (§2.3: feathered blend; warp em resolução total a partir de fluxo de baixa resolução).
**Desenho:** pilha de camadas (esclera → íris → pupila → sombra → highlight) cortada à máscara da abertura entre as pálpebras; composição com Poisson blending (ou feather + desfoque da fronteira, a medir qual é mais barata); o fluxo/correção calcula-se no crop pequeno mas aplica-se aos píxeis originais em resolução total.

### T4 — Correspondência de cor da íris + gating conservador por qualidade, por olho
**Fontes:** ComfyUI-Maxine-EyeContact (§2.11: iris-colour matching em CPU, com salto em olhos incertos/pequenos/fechados) + GazeDirector (§2.8: perda robusta a brilhos) + Hsu et al. (§2.2: perdas de preservação de forma/cor) + `gaze-effect` (§2.1: gating por qualidade por olho + passagem do original).
**Desenho:** depois do transplante, um passo barato de correspondência de cor entre a íris transplantada e a íris de origem; por olho e por quadro, um gate de qualidade (resolução, desfoque, desacordo na fronteira da íris, reflexo, aberto/fechado, oclusão) — quando falha, passa o quadro original sem correcção nesse olho.

### T5 — Calibração pessoal por quadro de referência + estabilização temporal
**Fontes:** `gaze-effect` (§2.1: calibração 2 s / 36+ quadros a olhar para a lente, perfil por pessoa) + EyeOpener (§2.6: olhos dadores da colecção pessoal — em vídeo, outro quadro da mesma pessoa) + Mirada (§2.3: One Euro + fade + gate; fórmulas θ/φ com ganhos calibráveis) + Intel ECC-Net (§2.4: mecanismos de controlo — força, anti-creepy, consistência temporal).
**Desenho:** (a) opcional: guardar o melhor quadro de olhar-para-a-câmara da sessão como **dador de referência** (íris + esclera da própria pessoa, na sua luz); (b) estabilizar alvo/tamanho/força com One Euro (ou equivalente) e fade progressivo por ângulo (já mapeado no Broadcast: redução além de 20°/30°); (c) nunca "congelar" um olho aberto antigo quando o olho fecha — passar o original.

## 6. Formato final

### Feito
- Pasta criada: `~/workspace/prototipo-teste/teste-03/redesenho-fase1/`; relatório escrito: `PESQUISA_TRANSPLANTE_IRIS.md` (este ficheiro).
- 5 frentes pesquisadas: (1) transplante de íris / re-renderização da íris; (2) inpainting de esclera; (3) redireccionamento sem redes neurais; (4) edição/troca da região do olho; (5) re-verificação de GazeFlow, ST-ED, LaMa, MI-GAN + trabalhos 2025–2026.
- **13 fontes novas ou re-verificadas** (§2.1–§2.13 + §3), cada uma com veredicto, licença/pesos e o que informa o Path A; **5 técnicas concretas** para o desenho (§5).
- **Achados novos de maior valor:** (a) `gaze-effect` (MIT, 2026) — a implementação não-neural mais próxima do Path A; (b) Hsu et al. 2019 — pista forte da linhagem do `warp.onnx` (fluxo + relighting, licença BSD em 3 cláusulas segundo documento terceiro); (c) Mirada — engenharia do warp em tempo real com números medidos e o tecto de ~15°; (d) LaMa quantizado OpenCV 2025 (93 MB) + MI-GAN com licença MIT confirmada e variante FFHQ; (e) RTGaze com repo vazio + Roll Your Eyes com repo confirmado mas research-only/CUDA.
- A conclusão da manhã **mantém-se**: nenhum modelo generativo público, com pesos + licença permissiva, pronto para redesenhar olhos em CPU.

### Não encontrado e motivo
- Nenhum paper/repo com o nome "transplante de íris" — a técnica existe dispersa em 4 fontes (§2.1, §2.7, §2.8, §2.2), sem nome próprio.
- Nenhum inpainting dedicado à esclera — só inpainting genérico (LaMa/MI-GAN/Telea) ou textura do globo 3D.
- Nenhum redireccionamento não-neural novo em 2025–2026 além de `gaze-effect` e Mirada.
- Nenhum código/pesos do Intel ECC-Net (paper sem links) e nenhuma exportação ONNX do ST-ED.
- Nenhum número público de latência do ECC-Net em CPU (o paper afirma "tempo real" sem medir no texto) nem de LaMa/MI-GAN a 128×64.

### Problemas
1. **Um fetch directo foi assinalado pelo sistema** (páginas `gaze-effect`/`Mirada`): não se seguiu nada dele nem se descarregou nada; os factos foram cruzados com excertos da busca. Re-verificar a licença BSD do checkpoint Hsu no repo de origem antes de qualquer uso.
2. **Discrepância de grafia do repo Hsu:** o paper grafa `gaze-correction`, o `THIRD_PARTY.md` grafa `gaze_correction` — por resolver, sem adivinhar URL.
3. **Linhagem do `warp.onnx` continua por provar ao nível do ficheiro** (Hsu 48×64 vs nosso 64×96) — pista forte (~70%), não confirmação.
4. **Licenças por verificar antes de usar:** framework UnityEyes/UnityEyes 2; `LICENSE` do Mirada (GitHub: NOASSERTION); `LICENSE-WEIGHTS` do MI-GAN (ficheiro existe, conteúdo não lido); repo Roll Your Eyes (research-only declarado).
5. **Patentes em redor do tema:** Intel US 11.699.217 (ECC-Net bidireccional) e US 20240242458 (lookup por vector de características) — não copiar reivindicações.
6. **Nada foi medido nesta tarefa:** todas as latências citadas são de terceiros e auto-reportadas (Mirada, hackcv) ou afirmações de papers; a velocidade do Path A a 128×64, o custo do MI-GAN/LaMa no patch e a estabilidade do raio da íris continuam por medir no PC do Tony.
7. **Terceira colisão de nome "GazeFlow"** (NeurIPS 2026, predição egocêntrica) — registar para não confundir nas próximas rondas.

## Fontes

- `gaze-effect`: github.com/daitomanabe/gaze-effect (README + THIRD_PARTY.md, MIT, criado 2026-05-05).
- Hsu et al. 2019, "Look at Me! Correcting Eye Gaze in Live Video Communication", ACM TOMM (arXiv/look-at-me PDF; repo citado no paper: github.com/chihfanhsu/gaze-correction).
- Mirada: github.com/jc-gt3rs/Mirada (README, criado 2026-10-13; LICENSE presente, detecção NOASSERTION).
- Isikdogan et al., "Eye Contact Correction using Deep Neural Networks", arXiv:1906.05378, WACV 2020; patente US 11.699.217 (Intel, 2023).
- Wood et al. 2016, UnityEyes, ETRA 2016 (cl.cam.ac.uk/research/rainbow/projects/unityeyes/); UnityEyes 2, ETRA 2025 (Trovato & Tobin et al.).
- Shu et al. 2016, "EyeOpener: Editing Eyes in the Wild", ACM Trans. Graph. 36(1) (PDF Stony Brook).
- Banf & Blanz 2009, "Example-based rendering of eye movements", Computer Graphics Forum 28(2):659–666 (via GazeDirector e TIP 2022).
- Wood et al. 2018, GazeDirector, Eurographics (arXiv:1704.08763, texto integral ar5iv).
- EditGaze: editgaze.com/blog/guide (produto comercial).
- Chen et al. 2021, CFGR, WACV 2021 (arXiv:2004.03064; repo jingjingchen777/CFGR — só README).
- ComfyUI-Maxine-EyeContact: github.com/aifirst-studio/ComfyUI-Maxine-EyeContact (README, MIT, criado 2026-10-05).
- SecNet, NeurIPS 2022 (neurips.cc/virtual/2022/57765).
- Patente US 20240242458 (Justia Patents).
- GazeFlow (CVI-SZU): github.com/CVI-SZU/GazeFlow (re-verificado 2026-12-08; MIT); GAZEFLOW NeurIPS 2026, arXiv:2609.38519 (colisão de nome).
- ST-ED: arXiv:2010.12307 (re-verificado: sem novidades).
- LaMa: hackcv.com/en/posts/practice-erase-cpu-benchmark/ (benchmark CPU); opencv/inpainting_lama (variante 2025, 93 MB); FrameShift THIRD_PARTY_NOTICES.md (pesos Places2).
- MI-GAN: github.com/Picsart-AI-Research/MI-GAN (re-verificado 2026-12-08; MIT; LICENSE-WEIGHTS existe).
- RTGaze: arXiv:2511.11289 (AAAI 2026); repo github.com/hengfei-wang/RTGaze (só README); papernotes.org (Code: None).
- Roll Your Eyes: arXiv:2508.06136 (ACM MM 2025); repo github.com/rollyoureyes/Rollyoureyes (research use only); project page rollyoureyes.github.io.
- GazeGaussian: arXiv:2411.12981v2.
- Zhang et al. 2019, GazeCorrection, arXiv:1906.00805 (o nome "GazeGAN" é do próprio paper — não citar a atribuição falsa CVPR 2022/Chen/NVIDIA).
- Base: REDESENHO_CPU_PESQUISA.md + REDESENHO_CPU_VERIFICACAO.md + ALTERNATIVAS_REDESENHO_RX580_CPU.md (teste-03/).
