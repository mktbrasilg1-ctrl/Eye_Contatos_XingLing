# REDESENHAR os olhos no CPU — pesquisa de modelos e técnicas públicas

**Data:** 2026-12-07
**Decisão do Silvio (2026-12-07 ~09:02):** o nosso programa tem de fazer IGUAL ao NVIDIA Broadcast — REDESENHAR os olhos (regenerar o patch a olhar para a câmara), NÃO mover os píxeis que já lá estão (warp/geométrico distorce em ângulos maiores) — mas com o PROCESSADOR como motor (nada de placa de vídeo, nada de RTX/NPU; PC do Tony: Xeon E5-2630 v3, 16 GB RAM, RX 580 8 GB, Windows 10/11).
**Âmbito:** só pesquisa. Nada foi compilado nem testado nesta tarefa; nenhum peso foi descarregado; nenhum código GPL/LGPL/AGPL foi lido (regra A8) — do ST-ED só se leu o README e os metadados de licença do repositório, não o código. Nada ao GitHub.

## 1. Resposta em uma frase

**Não existe nenhum modelo generativo público, com pesos pré-treinados e licença permissiva (MIT/Apache/BSD), pronto a usar para redesenhar os olhos em CPU** — todos os redirectores generativos conhecidos estão bloqueados por licença, por falta de pesos, ou por serem modelos de investigação orientados a GPU. O redesenho tem de ser CONSTRUÍDO, não descarregado — e há dois caminhos para o construir (§5). Esta conclusão foi CONFIRMADA por verificações primárias (repos, READMEs, arXiv, API do Hugging Face — ver `REDESENHO_CPU_VERIFICACAO.md`). Correcção metodológica: o WIRING-gaze.md (Reframe) foi FONTE dos veredictos do shortlist, não confirmação independente — a tabela do §4 reproduz quase literalmente a tabela do WIRING. Ressalva: o GazeFlow (linha 13) é o quase-candidato mais próximo — MIT + pesos no Drive, mas TensorFlow 2.3/CUDA, sem ONNX e sem caminho de inferência em CPU; não refuta a conclusão.

## 2. O que o `warp.onnx` faz exactamente — NÃO é regenerativo

Verificado no ficheiro que já temos (`projeto-contato-visual/modelos/warp.onnx`, 2.531.703 B, SHA256 `74bbd301288d2bd9c32f806ec32e6a10fee6e0b35c88c388739eb9c2d093c43a`, do projeto Icontact — https://github.com/berkayozdemr/icontact, MIT/Apache-2.0):

- Entradas (verificado em `teste-02/programa/contato_visual.py:879–888`): `img [1,3,64,96]` float + `turn [1,2]` float; saídas: `flow [1,2,64,96]` + `bright [1,1,64,96]`; 111 nós.
- Nota (verificação, 2026-12-07): a proveniência do ficheiro a partir do repo Icontact NÃO foi confirmada ao nível do ficheiro — o repo existe (https://github.com/berkayozdemr/icontact, Apache-2.0 + MIT, CPU-only; README: "Runs on the processor alone; no graphics card needed" e "ask a small model how to shift the pixels of each eye"), mas o `warp.onnx` não foi localizado dentro dele. "Do projeto Icontact" acima é a procedência registada no cabeçalho do nosso `contato_visual.py`, não uma confirmação ao nível do ficheiro.
- Ou seja: a rede prevê um **campo de fluxo denso** (para onde cada píxel se move) + uma **correcção de brilho por píxel**, e o programa depois remapa os píxeis com esse fluxo. É a arquitectura DeepWarp (Ganin et al., ECCV 2016, arXiv:1607.07215): "coarse-to-fine warping with an additional intensity correction of individual pixels".
- Consequência: o `warp.onnx` é a melhor forma de **mover píxel** (fluxo aprendido + brilho, em vez de fluxo geométrico fixo), mas continua a mover píxel — **não sintetiza píxel novo**. Quando o olhar se desvia muito, não há esclera nova para revelar: o fluxo estica o que existe (o artefacto "olho derretido"). É exactamente o problema que o Silvio apontou.
- Custo medido (nosso, Fase 1 PoC, nesta VM, via `ort` CPU): média **4,727 ms** por inferência a 64×96. É o tecto de custo de referência para um modelo pequeno de patch.

## 3. CORRECÇÃO — o paper "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" não existe

O paper "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" **não existe** — CONFIRMADO pela verificação: no CVPR 2022 só há papers de **estimação** do olhar (nenhum "Gaze Correction via GANs", nenhum Chen/NVIDIA); não aparece no arXiv nem no site research.nvidia.com. A única fonte dessa afirmação é um blogue secundário (frameandfocal.com), sem ligação nem DOI. **Não citar esse paper como fonte.**

Há ainda uma **colisão de nomes**: o "GazeGAN" da literatura é outra coisa — um modelo de saliência (Che et al., arXiv:1905.06803), que prevê mapas de saliência, não corrige o olhar. E o paper TIP 2022 (Zhang et al.) cita o seu próprio "GazeGAN [13]" anterior — um terceiro uso do nome.

A linhagem pública VERIFICÁVEL da tecnologia de contacto ocular da NVIDIA é:

| Fonte | O que prova |
|---|---|
| Blogue técnico NVIDIA, 2023-01-12 | Encoder-decoder desemaranhado; patch único 256×64; normalização pela pose 6DOF; blending de volta com transformação inversa; efeito reduz com o desvio do olhar |
| ST-ED, NeurIPS 2020 (Zheng, Park, Zhang, De Mello [NVIDIA], Hilliges) | O paper afiliado à NVIDIA sobre redireccionamento de olhar/cabeça: self-transforming encoder-decoder, DenseNet, treino no GazeCapture |
| Zhang et al., TIP 2022 ("Unsupervised High-Resolution Portrait Gaze Correction") | Formulação como **inpainting**: GCM (correcção) + GAM (animação) + PAM (autoencoder de invariância ao ângulo); datasets CelebGaze / CelebHQGaze |
| CUDA-GHR, WACV 2023 (Jindal & Wang, arXiv:2106.10852) | O paper existe — mas NADA o liga ao patch 256×64 nem à "linhagem Park et al." (NÃO VERIFICADO). A frase anterior, de que confirma o pipeline do patch, fica por provar. |

## 4. Shortlist — modelos e técnicas públicas

Legenda de custo CPU: **medido** = medido por nós; **estimado** = estimativa, NÃO medida.

15 entradas após as correcções da verificação de 2026-12-07 (o levantamento original tinha 14: GazeAnimation separou-se em duas linhas, NITEC saiu por não verificado, GazeFlow entrou).

| # | Modelo / técnica | O que faz | Tamanho | Licença | Entrada / saída | Custo CPU conhecido | Veredicto |
|---|---|---|---|---|---|---|---|
| 1 | `warp.onnx` (Icontact) — JÁ NOSSO | Fluxo aprendido + brilho (DeepWarp-style) | 2,5 MB | MIT/Apache-2.0 (repo; proveniência do ficheiro NÃO confirmada — ver §2) | img 64×96×3 + giro (2) → flow 64×96×2 + bright 64×96 | **4,7 ms medido** (ort, esta VM) | É o modo warp actual. Move píxel — NÃO é o redesenho. Tecto do pixel-moving |
| 2 | ST-ED (NeurIPS 2020, ETH+NVIDIA) | Encoder-decoder generativo, olhar + cabeça, rosto inteiro 128×128 | Pesos no Google Drive (tamanho não verificado) | **Dupla GPL/MIT, com excepções NVIDIA** (ficheiros com cabeçalho NVIDIA sob licença NVIDIA, não-comercial) — README do repo: "dual-licensed under GPL or MIT licenses, with exceptions for files with NVIDIA Source Code License headers"; licença dos pesos NÃO declarada | Rosto 128×128 → rosto 128×128 redireccionado | Nenhum nº CPU; modelo de investigação para GPU; treino 1–2 dias numa GPU | **Referência de arquitectura apenas.** É o parente público mais próximo da tecnologia Maxine (mesma co-autora NVIDIA, mesmo desenho encoder-decoder). NÃO usar código (A8: GPL) nem pesos (licença por declarar) sem verificação ficheiro a ficheiro. Não li o código |
| 3 | GazeCorrection (Zhang et al., arXiv:1906.00805, 2019) | Inpainting auto-guiado do olhar | — | **Apache-2.0 (estado actual: o repo redirecciona hoje para GazeAnimationV2)** | Face → face corrigida | — | Paper existe; repo renomeado/redireccionado. Inutilizável como está (TF 1.4 / Python 2.7, dataset "coming soon") |
| 4 | GazeAnimation (Zhang et al., ACM MM 2020) | Inpainting dual GCM+GAM+PAM | Pesos pré-treinados V1/V2 no Google Drive (segundo o README) | **Sem ficheiro LICENSE na raiz** = sem concessão | Rosto 256×256 → corrigido/animado | GPU (Python 3.6 / tensorflow-gpu 1.9) | **Referência de formulação** (inpainting é a forma certa de pensar o redesenho). Não enviar pesos/código sem concessão de licença |
| 5 | GazeAnimationV2 (Zhang et al., TIP 2022, DOI 10.1109/TIP.2022.3191852) | Inpainting dual GCM+GAM+PAM, alta resolução | Pesos pré-treinados **não encontrados no README** (NÃO VERIFICADO) | **TEM ficheiro LICENSE, Apache-2.0** | Rosto 256×256 / 512×512 → corrigido/animado | GPU | **Referência de formulação.** Código com licença permissiva; pesos por confirmar |
| 6 | interpGaze (Xia et al., ACM MM 2020, arXiv:2010.04513) | Encoder-controlador-decoder, redireccionamento contínuo e controlável | — | Código MIT **(NÃO VERIFICADO de forma independente — única fonte: WIRING-gaze.md; repo não localizado)** | Imagem do olho → imagem redireccionada | — | Pesos no BaiduYun com palavra-passe = inobtíveis **(NÃO VERIFICADO de forma independente)**. Paper confirmado; só com re-treino |
| 7 | HzDmS/gaze_redirection | Redireccionamento do olhar | — | MIT (ficheiro LICENSE na raiz) | — | — | **Não traz pesos pré-treinados.** Só com re-treino |
| 8 | DeepWarp (Ganin et al., ECCV 2016, arXiv:1607.07215) | Warping coarse-to-fine + correcção de luz | — | — | Olho + ângulo → olho re-sintetizado | Tempo real (GPU, 2016) | Ideia JÁ em mão via `warp.onnx`. Não se encontrou código/pesos públicos verificados |
| 9 | GazeDirector (Wood et al., Eurographics 2017) | Ajuste de modelo 3D da região do olho; deforma as pálpebras com fluxo derivado do modelo + **renderiza globos oculares 3D sintetizados com a textura real da íris** e compõe-nos fotorealisticamente | — | Paper público (arXiv:1704.08763) | Vídeo → vídeo redireccionado, sem treino por pessoa | — | **Referência de TÉCNICA** — é a ideia do "redesenhar com a textura real da íris" (§5, caminho A). Não se encontrou implementação pública permissiva verificada; a implementação seria NOSSA |
| 10 | GazeGaussian (ICCV 2025 Highlight) | Redireccionamento com 3D Gaussian Splatting, dois fluxos (rosto + olhos) | Checkpoint no HF | Sem ficheiro LICENSE; dados ETH-XGaze CC BY-NC-SA 4.0 | Rosto → rosto redireccionado | Precisa CUDA/3DGS | **Excluído** (GPU, licença) |
| 11 | LivePortrait (Kuaishou, arXiv:2407.03168) | Animador de retrato (reenactment), com controlos de olhar | ~636 MB de pesos | Código MIT, MAS os modelos InsightFace incluídos são "for non-commercial research purposes only" | Retrato + condução → retrato animado | Orientado a GPU | **Excluído** como redirector (é animador, não corrector de contacto ocular; pesado; detector não-comercial por excisar) |
| 12 | CUDA-GHR (WACV 2023, Jindal & Wang, arXiv:2106.10852) | Redireccionamento olhar+cabeça, adaptação de domínio não-supervisionada | — | — | Patch 256×64 → patch redireccionado | GPU | Referência apenas. O paper existe; a ligação ao patch 256×64 e à "linhagem Park et al." **NÃO está verificada** |
| 13 | GazeFlow (`CVI-SZU/GazeFlow`, "Gaze Redirection with Normalizing Flows") | Redireccionamento por normalizing flow (encode/decode), generativo | Modelo pré-treinado ETH-XGaze no Google Drive + demo Colab | **MIT (código)**; licença dos **pesos por declarar**; pesos treinados em ETH-XGaze (CC BY-NC-SA 4.0, não-comercial) | — | TensorFlow 2.3 + CUDA; sem ONNX, sem caminho de inferência em CPU documentado | **Quase-candidato — NÃO é o nº 1.** Não está pronto a usar em CPU. Candidato a avaliar DEPOIS do Caminho A: exige portar TF 2.3 → ONNX, medir custo em CPU e esclarecer a licença dos pesos. **Confirmação directa:** repo lido directamente pelo agente principal em 2026-12-07 (link encontrado pelo Silvio) — MIT confirmado; TF 2.3 + `CUDA_VISIBLE_DEVICES=0` em todos os comandos; demo Colab + pesos ETH-XGaze no Drive confirmados no README; `evaluation.py` com `encode`/`decode`; sem ONNX, sem caminho CPU; ficheiro do Drive não testado a descarregar. **Colisão de nomes (2026-12-07):** existe OUTRO "GazeFlow" — arXiv:2602.19966v1, CHI EA '26, "Personalized Ambient Soundscape Generation for Passive Strabismus Self-Monitoring" (Chandra/Navneet/Zhang, Tsinghua) — monitorização de estrabismo por webcam + som ambiente; NÃO é redireccionamento do olhar, não serve para o nosso objectivo. Não confundir com este (CVI-SZU, 2020, normalizing flows). |
| 14 | Hugging Face (geral) | — | — | — | — | — | **Nada utilizável encontrado** (nas buscas feitas; busca não exaustiva): LoRA "Eyes Direction" é para geração de imagem (Flux, segundos por imagem, GPU); "studiocast" são só templates de metadados |
| 15 | NVIDIA Maxine Eye Contact | O alvo (regeneração por decoder) | Pesos OTA, proprietários | Proprietária | Patch 256×64 → patch regenerado | GPU RTX | **Excluído por definição** (pesos proprietários, OTA) |

## 5. Os dois caminhos para CONSTRUIR o redesenho (nada para descarregar)

### Caminho A — "Transplante de íris" (redesenho com a textura REAL, código nosso, sem modelo novo) — RECOMENDADO PRIMEIRO

A ideia, na linha do GazeDirector: em vez de desenhar uma íris estilizada (overlay actual) ou de mover os píxeis (warp), **amostrar a textura real da íris do próprio quadro e re-renderizá-la na posição centrada**.

- Base que já temos: MediaPipe FaceMesh 468 + Iris (5 landmarks por olho: centro + 4 pontos do contorno → centro e raio da íris; contorno das pálpebras; cantos dos olhos). Daí sai o vector do olhar (centro da íris vs. centro do olho), o raio da íris e a abertura da pálpebra.
- Passos: (1) extrair o patch do olho normalizado pela pose (como o Broadcast: normalizar pela pose 6DOF antes de cortar); (2) amostrar a textura da íris real (disco/elipse da íris, com o brilho especular incluído — o brilho viaja COM a íris, o que é correcto, ao contrário do warp, que o arrasta); (3) renderizar a íris amostrada na posição de olhar-para-a-câmara, com a forma elíptica dada pelos landmarks; (4) preencher a área desocupada com esclera amostrada do próprio olho (o overlay actual já faz isto); (5) misturar com máscara suave (o fade de 0,5 s e o limiar progressivo por ângulo do olhar, já mapeados no Broadcast: redução além de 20°/30°).
- Custo: **nenhuma inferência nova** — só o MediaPipe que já corre + desenho. É o único caminho que cabe no orçamento de <33 ms/frame sem risco, e ataca directamente a queixa do Silvio ("não ficou igual"): a íris que aparece é a íris REAL da pessoa, não um desenho nem píxeis esticados.
- Limites honestos: não sintetiza esclera que nunca foi vista nem muda a forma da pálpebra; em ângulos extremos continua limitado (oclusão). Só um modelo aprendido (caminho B) sintetiza conteúdo novo.

### Caminho B — UNet pequena de inpainting no patch do olho (treinar a nossa)

A formulação do GazeAnimation/TIP 2022 (inpainting), reduzida ao patch: entrada patch do olho 128×64×3 + olhar-alvo (2 floats) → patch regenerado 128×64×3. Treino em dados emparelhados por construção — Columbia Gaze (56 sujeitos × 21 direcções de olhar) é o ideal; GazeCapture é o maior conjunto público.

- Custo estimado (NÃO medido): UNet de ~1M parâmetros a 128×64 ≈ 0,5–1,5 GFLOPs → **~5–15 ms no Xeon** (estimativa por escala a partir dos 4,7 ms medidos do `warp.onnx` a 64×96). Caberia no orçamento, a confirmar com medição.
- Bloqueios honestos: (1) **não há GPU nesta máquina para treinar** — o desenho e a preparação dos dados fazem-se aqui, o treino não; (2) licenças dos datasets: Columbia Gaze (uso em investigação), ETH-XGaze CC BY-NC-SA 4.0 (não-comercial), CelebA/CelebGaze não-comercial — verificar cada uma antes de usar; para o âmbito actual (privado, só para o Tony) o uso em investigação pesa menos, mas qualquer publicação futura exigiria substituí-los; (3) é um projecto de treino (semanas), não um protótipo de dias.

## 6. Overlay AR (estilo AICONTACT): limites vs. regeneração

O overlay actual desenha camadas estilizadas (esclera, íris, sombra, eyeliner, máscara, pupila, glint, lentes) alinhadas aos landmarks da íris. Limites face à regeneração:

| Limite do overlay | Porquê | Quem resolve |
|---|---|---|
| Íris estilizada ≠ íris real da pessoa (cor/textura) | Desenha-se uma íris genérica; a auditoria de paridade já encontrou isto (a nossa lente era "tint multiplicativo escuro", a dele "sprite pastel claro") | Caminho A (amostrar a íris real) |
| Nada de novo onde a íris sai (só esclera amostrada) | Não há síntese de conteúdo | Caminho A (parcial) / B (total) |
| A pálpebra não muda de forma | O desenho não remodela a abertura | Só B (parcialmente) |
| Sem re-iluminação nem destaques novos | O brilho é desenhado, não sintetizado | B (parcialmente) |
| Tecto de ângulo do warp (~10–15°) | O warp estica a esclera — "não consegue sintetizar esclera, estica-a" | A reduz o artefacto (a íris é real); B remove-o |

## 7. MediaPipe como base da regeneração (468 landmarks + íris)

O que o MediaPipe já nos dá em CPU, e para que serve no redesenho:

- **468 landmarks da face**: pose da cabeça (para a normalização do patch, como o Broadcast), contorno dos olhos e das pálpebras, cantos dos olhos (referência do centro do olho).
- **10 landmarks da íris** (5 por olho): centro da íris + raio (distância centro–contorno) — é a medida directa do "onde está a íris" e "que tamanho tem".
- **Vector do olhar**: centro da íris − centro do olho (em coordenadas normalizadas pela pose) — é o sinal de entrada do redesenho (posição actual) e do alvo (centro = olhar para a câmara).
- Estes três sinais alimentam os dois caminhos: no A, dizem onde amostrar e onde renderizar; no B, dizem como extrair/normalizar o patch e qual o olhar-alvo a condicionar.

## 8. Recomendação — prototipar primeiro o Caminho A

1. **Primeiro: "redesenho por transplante de íris" (caminho A)** — novo modo no programa Rust (`redesenho`), ao lado de warp/geométrico/overlay. Sem modelo novo, sem licença nova, sem treino, sem GPU. Usa o `ort`+MediaPipe que já existem. Critério de sucesso: comparação lado a lado nos 7 vídeos contra o modo warp — a íris visível é a real, sem distorção de esticamento; medir ms/frame (tem de ficar <33 ms) e % de correcção (tem de igualar ou superar o warp).
2. **Depois (desenho apenas, sem treinar aqui): caminho B** — especificação da UNet de patch 128×64 + preparação dos dados (Columbia Gaze), pronta para treinar quando houver uma máquina com GPU. Só este caminho sintetiza conteúdo novo em ângulos grandes.
3. **Depois do Caminho A: avaliar o GazeFlow** (linha 13) — o quase-candidato mais próximo (MIT, generativo, pesos no Drive), mas exige portar TF 2.3 → ONNX, medir o custo em CPU e esclarecer a licença dos pesos antes de qualquer uso. Não é o candidato nº 1.
4. **Não gastar tempo com:** descarregar ST-ED/GazeAnimation/LivePortrait/GazeGaussian para "usar os pesos" — licença bloqueada ou por declarar, e nenhum deles é um modelo leve de CPU para este caso. Servem como referência de arquitectura (paper + desenho), não como artefacto.

## 9. O que ainda falta saber para decidir

- [] Medir o caminho A nos 7 vídeos (ms/frame, % de correcção, comparação visual lado a lado com o warp) — só a medição diz se o transplante chega ao "igual".
- [] Confirmar o raio da íris a partir dos 5 landmarks da íris do MediaPipe (precisão em vídeo real, 640×480) — se o raio for instável, o transplante treme.
- [] Verificar a licença do dataset Columbia Gaze (e do GazeCapture) antes de qualquer treino do caminho B.
- [] Verificar ficheiro a ficheiro a licença do ST-ED (que ficheiros têm cabeçalho NVIDIA vs. MIT) — só se se quiser reutilizar alguma ideia de código; para já, só o paper serve de referência.
- [] Confirmar o custo real da UNet 128×64 no Xeon (a estimativa de 5–15 ms é por escala, não medida).
- [] Decisão do Tonny sobre OTA (D-L2-1, A8) continua pendente e fora deste levantamento — nada disto depende dela.
- [] Avaliar o GazeFlow depois do Caminho A (portar TF 2.3 → ONNX, medir custo em CPU, esclarecer a licença dos pesos) — candidato, não prioridade.
- [] Confirmar os componentes de estimação do olhar (NITEC / OpenVINO `gaze-estimation-adas-0002`) — licença e custo CPU NÃO VERIFICADOS; a linha saiu do shortlist até haver confirmação.

## Fontes

- `teste-02/programa/contato_visual.py:879–888` e `teste-03/contato-visual/src/correcao.rs` (entradas/saídas do `warp.onnx`); cabeçalho de `contato_visual.py` (procedência Icontact, MIT/Apache-2.0) — proveniência ao nível do ficheiro NÃO confirmada (ver §2).
- Reframe, `docs/wiring/WIRING-gaze.md` — FONTE dos veredictos do shortlist (não confirmação independente — ver §1).
- ST-ED: repositório `zhengyuf/sted-gaze` (README + licenças) e paper NeurIPS 2020 (arXiv:2010.12307).
- DeepWarp: Ganin et al., ECCV 2016 (arXiv:1607.07215). GazeDirector: Wood et al., Eurographics 2017 (arXiv:1704.08763).
- GazeCorrection: Zhang et al., arXiv:1906.00805 (o repo redirecciona hoje para GazeAnimationV2, Apache-2.0). GazeAnimation (2020, ACM MM 2020, sem LICENSE) / GazeAnimationV2 (TIP 2022, DOI 10.1109/TIP.2022.3191852, Apache-2.0; pesos não encontrados no README).
- interpGaze: Xia et al., ACM MM 2020 (arXiv:2010.04513) — paper confirmado; licença MIT e pesos no BaiduYun NÃO VERIFICADOS de forma independente (única fonte: WIRING-gaze.md). GazeGaussian: ICCV 2025 (arXiv:2411.12981). LivePortrait: arXiv:2407.03168. CUDA-GHR: Jindal & Wang, WACV 2023 (arXiv:2106.10852) — a ligação ao patch 256×64 NÃO está verificada.
- GazeFlow: `CVI-SZU/GazeFlow`, "Gaze Redirection with Normalizing Flows" — MIT (código), pesos ETH-XGaze no Google Drive, TF 2.3/CUDA, sem ONNX.
- Verificação: `REDESENHO_CPU_VERIFICACAO.md` (2026-12-07) — veredictos por afirmação (CONFIRMADO / REFUTADO / NÃO VERIFICADO).
- Blogue técnico NVIDIA, 2023-01-12 (patch 256×64, encoder-decoder). Documentação NIM Maxine Eye Contact (parâmetros e intervalos).
- Medições nossas citadas: Fase 1 PoC Rust (`teste-03/poc/resultados/RELATORIO_FASE1.md`) — `warp.onnx` 4,727 ms médios; detecção MediaPipe 9,21–11,10 ms/quadro.
