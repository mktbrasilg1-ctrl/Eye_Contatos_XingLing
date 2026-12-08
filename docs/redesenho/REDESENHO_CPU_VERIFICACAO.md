# VERIFICAÇÃO do relatório REDESENHO_CPU_PESQUISA.md

**Data:** 2026-12-07
**Verificado por:** subagente de verificação (ordem do Silvio, 2026-12-07 ~09:08 — confirmar primeiro, não prototipar)
**Relatório verificado:** `~/workspace/prototipo-teste/teste-03/REDESENHO_CPU_PESQUISA.md` (17.480 B, 119 linhas, 2026-12-07)
**Método:** cada afirmação foi conferida com fonte independente (ficheiro local + comando, repo/README/ficheiros de licença no GitHub, arXiv, proceedings CVPR 2022, API do Hugging Face). Só se leram READMEs/metadados/ficheiros de licença — nenhum código GPL/LGPL/AGPL foi lido (regra A8). Nada foi compilado, nenhum peso foi descarregado, nada ao GitHub.

## Resumo dos veredictos

| # | Afirmação do relatório | Veredicto |
|---|---|---|
| 1 | `warp.onnx` é DeepWarp-style (fluxo + brilho, remapa píxeis), NÃO regenerativo | **CONFIRMADO** |
| 2 | O paper "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" não existe | **CONFIRMADO** (não encontrado) |
| 3 | Linhagem pública: blog NVIDIA 2023-01-12 + ST-ED 2020 + Zhang TIP 2022 + CUDA-GHR WACV 2023 | **CONFIRMADO**, excepto a sub-afirmação sobre CUDA-GHR → **NÃO VERIFICADO** |
| 4 | ST-ED: pesos existem; dupla GPL/MIT com excepções NVIDIA não-comerciais; licença dos pesos por declarar | **CONFIRMADO** |
| 5a | GazeCorrection 2019: sem LICENSE | **REFUTADO** (estado actual: repo redirecciona para GazeAnimationV2, Apache-2.0) |
| 5b | GazeAnimation/V2: sem LICENSE; pesos existem; dados não-comerciais; GPU | **PARCIALMENTE REFUTADO** — os dois repos têm de ser distinguidos (ver §5) |
| 5c | interpGaze: MIT, pesos no BaiduYun com palavra-passe (inobtíveis) | **NÃO VERIFICADO** (só uma fonte; repo não localizado) |
| 5d | HzDmS/gaze_redirection: MIT, sem pesos | **CONFIRMADO** |
| 5e | GazeGaussian: sem LICENSE; dados ETH-XGaze CC BY-NC-SA 4.0; precisa CUDA | **CONFIRMADO** |
| 5f | LivePortrait: ~636 MB; detector InsightFace não-comercial; orientado a GPU | **CONFIRMADO** |
| 5g | Hugging Face: nenhum modelo ONNX de redireccionamento em tempo real | **CONFIRMADO** (nas buscas feitas; busca não exaustiva) |
| 5h | NITEC / OpenVINO `gaze-estimation-adas-0002` (estimação, não redireccionamento) | **NÃO VERIFICADO** (não conferido nesta tarefa) |
| 6 | Conclusão central: não existe modelo generativo público + pesos + licença permissiva, pronto a usar em CPU | **CONFIRMADO** na formulação completa — com uma ressalva material: o relatório **não levantou o GazeFlow**, o quase-candidato mais próximo (ver §6) |

## 1. `warp.onnx` — CONFIRMADO

- Ficheiro: `teste-02/programa/modelos/warp.onnx`, **2.531.703 B**, SHA256 `74bbd301288d2bd9c32f806ec32e6a10fee6e0b35c88c388739eb9c2d093c43a` — igual ao relatório (o mesmo hash na cópia canónica em `repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/modelos/warp.onnx`).
- Estrutura (parse próprio com `onnx` 1.23.2, `/tmp/onnxvenv`): ir_version 8, produtor pytorch 2.15.0, opset 17, **111 nós**, 24 initializers; entradas `img [1,3,64,96]` float + `turn [1,2]` float; saídas `flow` (2 canais) + `bright` (1 canal). **Não existe nenhuma saída de imagem RGB** — a rede não pode devolver uma imagem regenerada. Ops: 14 Conv, 11 Relu, 1 Tanh, 3 Resize.
- Código que o usa: Python `rodar_warp`/`deformar` (`teste-02/programa/contato_visual.py:879–888`) corre `["flow","bright"]` e remapa os píxeis com o fluxo + soma o brilho; Rust `inferir_warp` (`teste-03/contato-visual/src/correcao.rs:772`) faz o mesmo, com amostragem bilinear na convenção do `cv2.remap`.
- Custo: **4,727 ms médios** confirmado em `teste-03/poc/resultados/RELATORIO_FASE1.md:42` ("Warp (ort): média 4,727 ms, p50 1,483 ms, p90 …").
- DeepWarp confirmado como a arquitectura: Ganin et al., ECCV 2016, arXiv:1607.07215 — "coarse-to-fine warping with an additional intensity correction of individual pixels"; "the task of the network is therefore the prediction of the warping field".
- Notas de precisão: (a) as dimensões exactas das saídas `[1,2,64,96]`/`[1,1,64,96]` vêm do comportamento em execução/código, não do grafo estático — no grafo as dims são simbólicas (`Mulflow_dim_*`); (b) a proveniência do ficheiro a partir do repo Icontact **não foi confirmada ao nível do ficheiro** — o repo existe e é MIT/Apache-2.0 (ver abaixo), mas o `warp.onnx` não foi localizado dentro dele. O repo Icontact: github.com/berkayozdemr/icontact, licença Apache-2.0 (ficheiros `LICENSE-APACHE` + `LICENSE-MIT`), README: "Runs on the processor alone; no graphics card needed" e "ask a small model how to shift the pixels of each eye" — ou seja, deslocamento de píxeis, coerente com warp, não com regeneração.

## 2. "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" — CONFIRMADO que não foi encontrado

- A única fonte dessa afirmação é o blogue secundário frameandfocal.com ("NVIDIA's GazeGAN architecture, first introduced in the 2022 CVPR paper 'Gaze Correction via Generative Adversarial Networks' (Chen et al., NVIDIA Research)"), sem ligação nem DOI.
- CVPR 2022 (openaccess.thecvf.com, sessão GAZE + trabalhos principais): só papers de **estimação** do olhar (Chen et al. "Characterizing Target-Absent Human Attention", O Oh et al., Gupta et al., Qin et al., GaTector) — nenhum "Gaze Correction via GANs", nenhum Chen/NVIDIA. No arXiv também não aparece.
- Colisões de nome confirmadas (o que existe de facto com o nome "GazeGAN"):
  - **Saliência:** Che et al., arXiv:1905.06803 — "GazeGAN", gerador UNet modificado, prevê mapas de saliência, não corrige o olhar.
  - **Correcção do olhar (Zhang et al.):** o paper TIP 2022 cita o seu próprio "GazeGAN [13]" — que é o trabalho de Zhang et al.: arXiv:1906.00805 "GazeCorrection: Self-Guided Eye Manipulation…" (2019, projecto nips2019.wixsite.com/gazegan) e ACM MM 2020 "Dual In-painting Model for Unsupervised Gaze Correction and Animation in the Wild" (código em `zhangqianhui/GazeAnimation`, ficheiro `GazeGAN.py`). Não é Chen, não é NVIDIA, não é CVPR 2022.
- **Não citar esse paper como fonte.** A correcção do relatório está certa.

## 3. Linhagem pública — CONFIRMADO, excepto CUDA-GHR

- **Blog NVIDIA 2023-01-12 — CONFIRMADO** (fetch directo): patch 256×64 cortado do quadro normalizado pela pose; encoder-decoder desemaranhado; o decoder faz o redireccionamento; blending de volta com transformação inversa; cone de trabalho ~20° pitch/yaw; região de transição com queda suave; <5 ms por quadro em GPU via TensorRT; treino em ~4M imagens, 25% sintéticas.
- **ST-ED, NeurIPS 2020 — CONFIRMADO:** "Self-Learning Transformations for Improving Gaze and Head Redirection", Zheng/Park/Zhang/De Mello [NVIDIA]/Hilliges, ETH + NVIDIA, arXiv:2010.12307, projecto ait.ethz.ch/projects/2020/STED-gaze/.
- **Zhang et al., TIP 2022 — CONFIRMADO:** DOI 10.1109/TIP.2022.3191852, IEEE TIP vol. 31, pp. 5272–5286, arXiv:2207.00256; formulação como inpainting (GCM + GAM); datasets CelebGaze (256×256) / CelebHQGaze (512×512); código em `zhangqianhui/GazeAnimationV2`.
- **CUDA-GHR, WACV 2023 — paper CONFIRMADO, sub-afirmação NÃO VERIFICADA:** o paper existe (Jindal & Wang, WACV 2023, pp. 467–477, arXiv:2106.10852, código em github.com/jswati31/cuda-ghr), mas nada do que foi encontrado o liga ao patch 256×64 nem à "linhagem Park et al.". A frase do relatório "Confirma que o pipeline do patch 256×64 tem código público na linhagem Park et al." fica por provar.

## 4. ST-ED — CONFIRMADO

- Repo `zhengyuf/sted-gaze` (só README/metadados/ficheiros de licença lidos, sem ler código — A8): GitHub detecta GPL-3.0; ficheiros na raiz incluem `LICENSE_GPL`, `LICENSE_MIT`, `LICENSE_NVIDIA`; README: "This code base is dual-licensed under GPL or MIT licenses, with exceptions for files with NVIDIA Source Code License headers which are under Nvidia license."
- Pesos existem: README, secção "Pre-trained Models" — "You can download pretrained models here: Our fully-supervised gaze redirector model [Google Drive], VGG gaze estimator [Google Drive], ResNet gaze estimator [Google Drive]". **Nenhuma licença é declarada para os pesos** no README — "licença dos pesos por declarar" confirmado por ausência.
- Rosto inteiro 128×128 ("We use full-face images with size 128x128") e "Training of redirector will take 1–2 days on a single GPU" — ambos confirmados no README.

## 5. Shortlist — veredictos por linha

- **GazeCorrection 2019 (linha 3) — licença REFUTADA (estado actual):** o paper existe (arXiv:1906.00805, inpainting auto-guiado, "Code is available at https://github.com/zhangqianhui/GazeCorrection"), mas esse URL **redirecciona hoje para `zhangqianhui/GazeAnimationV2`**, que TEM ficheiro `LICENSE` e o GitHub detecta **Apache-2.0**. O repo foi renomeado; "sem ficheiro LICENSE" já não é verdade para o estado actual. Confirmado: Python 2.7 / TensorFlow 1.4+ (README do fork NIPS-2019/GazeCorrection).
- **GazeAnimation / V2 (linha 4) — PARCIALMENTE REFUTADO:** o relatório funde dois repos diferentes.
  - `GazeAnimation` (2020, ACM MM 2020, criado 2020-08-06): **sem ficheiro LICENSE** na raiz — CONFIRMADO; pesos pré-treinados V1/V2 no Google Drive — CONFIRMADO pelo README ("pretained model can be downloaded [V1][V2]… Unzip pretrained.zip", mais "Pretrained model for PAM module" no Drive); Python 3.6 / tensorflow-gpu 1.9 — CONFIRMADO.
  - `GazeAnimationV2` (TIP 2022, criado 2018-12-14): **TEM ficheiro `LICENSE`, Apache-2.0** — a afirmação "sem ficheiro LICENSE" está REFUTADA para o V2; pesos pré-treinados **não foram encontrados** no README do V2 (só downloads dos datasets CelebGaze/CelebHQGaze) — NÃO VERIFICADO; "dados CelebA/CelebGaze não-comerciais" — NÃO VERIFICADO (a página da licença CelebA não foi aberta nesta verificação).
- **interpGaze (linha 5) — NÃO VERIFICADO (licença e pesos):** o paper existe — arXiv:2010.04513, "Controllable Continuous Gaze Redirection", Xia et al., ACM MM 2020, encoder-controlador-decoder — CONFIRMADO. Mas a afirmação "código MIT, pesos no BaiduYun com palavra-passe" tem **uma única fonte encontrada: o WIRING-gaze.md**, que o relatório já citava; o repositório não foi localizado por busca e a página do arXiv não traz link de código. Não é possível confirmar de forma independente.
- **HzDmS/gaze_redirection (linha 6) — CONFIRMADO:** GitHub detecta **MIT**, ficheiro `LICENSE` na raiz; README só tem instruções de **treino** (`python main.py --mode train …`) + pesos VGG-16 de backbone — nenhum peso pré-treinado do modelo de olhar. Dependências: tensorflow 1.7.
- **DeepWarp (linha 7) — CONFIRMADO:** Ganin et al., ECCV 2016, arXiv:**1607.07215** (o relatório não dá o ID; o ID 1605.09361 que chegou a ser aventado está errado). "Não se encontrou código/pesos públicos verificados" — coerente com as buscas (nenhum repo oficial surgiu).
- **GazeDirector (linha 8) — CONFIRMADO em substância:** Wood et al., arXiv:1704.08763, Eurographics 2018; abstract: ajuste de modelo 3D multi-parte da região do olho por analysis-by-synthesis, deforma as pálpebras com fluxo derivado do modelo + "rendering and compositing synthesized 3D eyeballs onto the output image". O detalhe "textura real da íris" é a formulação do relatório — o abstract confirma o mecanismo (globos 3D sintetizados e compostos); o pormenor da textura não foi re-verificado palavra a palavra no corpo do paper.
- **GazeGaussian (linha 9) — CONFIRMADO:** ICCV 2025 Highlight, arXiv:2411.12981; repo `ucwxb/GazeGaussian` **sem ficheiro LICENSE** na raiz (lista de ficheiros conferida); checkpoint `gazegaussian_ckp.pth` no Hugging Face (confirmado pelas linhas `wget` do README); ambiente python 3.8, cuda 11.6, torch 1.12.0, pytorch3d, kaolin — **precisa CUDA**; dados ETH-XGaze **CC BY-NC-SA 4.0 com condições adicionais** — CONFIRMADO na página oficial (ait.ethz.ch/xgaze) e nos termos de registo ("made available… for non-commercial academic purposes… prohibits commercial use… including… training of neural networks… for commercial use").
- **LivePortrait (linha 10) — CONFIRMADO:** Kuaishou, arXiv:2407.03168; LICENSE MIT para código/pesos **MAS** os modelos InsightFace incluídos são "for non-commercial research purposes only" (o próprio LICENSE manda remover e substituir os detectores); **~636 MB** — o valor do relatório coincide com o do WIRING ("the remaining ~636 MB of Kuaishou weights") e com o espelho aimi-models (~630 MB: base ~522 MB fp32 + retargeting ~2 MB + landmark ~109 MB + buffalo_l ~21 MB; o repo HF completo tem 2,14 GB); orientado a GPU (12,8 ms/quadro numa RTX 4090, treino em 8× A100); é um **animador de retrato, não um corrector de contacto ocular**.
- **CUDA-GHR (linha 11):** ver §3 — paper confirmado, sub-afirmação do patch NÃO VERIFICADA.
- **NITEC / OpenVINO `gaze-estimation-adas-0002` (linha 12) — NÃO VERIFICADO:** não foram feitas verificações sobre estes dois nesta tarefa.
- **Hugging Face (linha 13) — CONFIRMADO (nas buscas feitas):** API do HF — `search=gaze redirection` → `[]`; `search=gaze correction` → `[]`; `search=eye contact` → só 2 modelos de **classificação de vídeo** para detecção de contacto ocular em ASD (kanlo/videomae-base-ASD_Eye_Contact_v1/v2, cc-by-nc-4.0), não redireccionamento. A busca web só devolveu modelos de **estimação** do olhar (EyeGaze, L2CS-Gaze360, GazeDetector, InsightUX). As menções específicas do relatório ("LoRA Eyes Direction", "studiocast") não foram re-verificadas. A busca não foi exaustiva.
- **NVIDIA Maxine Eye Contact (linha 14) — CONFIRMADO por remissão:** proprietário, pesos OTA, GPU RTX — estabelecido nas rondas de inspecção Broadcast R41–R45 (não re-verificado nesta tarefa).

## 6. Conclusão central — CONFIRMADO, com uma ressalva: o GazeFlow

A conclusão central, na sua formulação completa — "não existe nenhum modelo generativo público, com pesos pré-treinados e licença permissiva, **pronto a usar para redesenhar os olhos em CPU**" — **mantém-se**. Nenhum dos 14 candidatos do relatório a refuta, e as verificações independentes (repos, READMEs, arXiv, API do HF) confirmam os bloqueios um a um.

**Mas o levantamento está incompleto: o relatório não inclui o GazeFlow**, o quase-candidato mais próximo, encontrado nesta verificação:

- **GazeFlow** — "Gaze Redirection with Normalizing Flows", repo `CVI-SZU/GazeFlow`: **licença MIT** (metadados GitHub + ficheiro `LICENSE` na raiz); **modelo pré-treinado ETH-XGaze no Google Drive** + demo Colab ("We provided a ETH-XGaze pre-trained GazeFlow demo… Pre-trained model will be downloaded by running the notebook"); **generativo** (normalizing flow, `encode`/`decode` para redireccionamento).
- Porque NÃO refuta a conclusão: é **TensorFlow 2.3 + CUDA** (`CUDA_VISIBLE_DEVICES=0` em todos os comandos), sem ONNX, sem caminho de inferência em CPU documentado, demo a correr em Colab (GPU) — ou seja, **não está pronto a usar em CPU**; a licença dos pesos **não está declarada** (o MIT cobre o código; o README não declara licença para os pesos); e os pesos foram treinados em **ETH-XGaze (CC BY-NC-SA 4.0, não-comercial)**.
- Consequência: o GazeFlow **não é o candidato nº 1** (não cumpre "pronto a usar em CPU"), mas passa a ser o **candidato a avaliar depois do Caminho A** — exigiria portar TF 2.3 → ONNX e medir o custo em CPU, e esclarecer a licença dos pesos. O relatório deve ser corrigido para o incluir.

**Correcção metodológica:** o relatório diz que a conclusão "coincide com um levantamento independente (Reframe, WIRING-gaze.md)". A verificação mostra que o WIRING **é a fonte** dos veredictos do shortlist — a tabela do relatório reproduz a tabela do WIRING quase literalmente (mesmos veredictos por candidato, mesmo valor "~636 MB" do LivePortrait). Não é uma confirmação independente; é a mesma cadeia de fontes. A conclusão continua sustentada, mas pelas verificações primárias feitas aqui (repos, READMEs, arXiv, API do HF), não pela coincidência com o WIRING.

## 7. Correcções a aplicar ao relatório (resumo)

1. **GazeAnimation/V2 (linha 4):** separar os dois repos. `GazeAnimation` (2020) não tem LICENSE e tem pesos V1/V2 no Drive; `GazeAnimationV2` (TIP 2022) **tem LICENSE Apache-2.0** e os pesos pré-treinados não foram encontrados no README.
2. **GazeCorrection 2019 (linha 3):** o repo `zhangqianhui/GazeCorrection` redirecciona hoje para o GazeAnimationV2 (Apache-2.0) — "sem ficheiro LICENSE" já não vale no estado actual.
3. **CUDA-GHR (linha 11 / §3):** retirar ou marcar como por provar a frase "confirma que o pipeline do patch 256×64 tem código público na linhagem Park et al.".
4. **interpGaze (linha 5):** marcar "MIT + BaiduYun com palavra-passe" como **não verificado de forma independente** (só o WIRING diz isto).
5. **Adicionar o GazeFlow** ao shortlist (MIT, pesos ETH-XGaze no Drive, generativo por normalizing flow, TF 2.3/CUDA, sem ONNX, licença dos pesos por declarar) — quase-candidato, não pronto para CPU.
6. **§1:** corrigir "levantamento independente (Reframe)" — o WIRING é fonte, não confirmação independente.
7. **DeepWarp:** arXiv ID correcto é **1607.07215**.
8. **NITEC/OpenVINO (linha 12):** não verificado nesta tarefa — fica por confirmar ou retira-se a afirmação de licença/custo.

## 8. O que ficou NÃO VERIFICADO (com o que faltou)

- interpGaze: licença MIT e pesos no BaiduYun com palavra-passe — faltou localizar o repositório (não surge por busca; o arXiv não traz link de código).
- GazeAnimationV2: existência de pesos pré-treinados — não há link no README; faltaria procurar noutra fonte (paper, Drive).
- CelebA/CelebGaze não-comercial — faltou abrir a página da licença CelebA.
- NITEC / OpenVINO `gaze-estimation-adas-0002` — não conferido nesta tarefa.
- CUDA-GHR e o patch 256×64 — faltou fonte que ligue o paper ao pipeline do patch.
- Proveniência do `warp.onnx` a partir do repo Icontact ao nível do ficheiro — o repo é MIT/Apache-2.0 e CPU-only (confirmado), mas o ficheiro em si não foi localizado nele.
- Caminho B (§5): a estimativa de 5–15 ms no Xeon é uma estimativa por escala, correctamente assinalada como NÃO medida no próprio relatório — continua por medir.

## Fontes

- Local: `teste-02/programa/modelos/warp.onnx` (2.531.703 B, SHA256 `74bbd301…`); parse ONNX (onnx 1.23.2, `/tmp/onnxvenv`); `teste-02/programa/contato_visual.py:879–888`; `teste-03/contato-visual/src/correcao.rs:772`; `teste-03/poc/resultados/RELATORIO_FASE1.md:42`.
- GitHub (README + metadados + ficheiros, sem ler código): `berkayozdemr/icontact`; `zhengyuf/sted-gaze`; `zhangqianhui/GazeAnimation`; `zhangqianhui/GazeAnimationV2` (ex-`GazeCorrection`, redireccionamento confirmado); `HzDmS/gaze_redirection`; `ucwxb/GazeGaussian`; `CVI-SZU/GazeFlow`; `prekzursil/reframe` (`docs/wiring/WIRING-gaze.md`, lido na íntegra).
- arXiv: 1607.07215 (DeepWarp), 1704.08763 (GazeDirector), 1905.06803 (GazeGAN saliência), 1906.00805 (GazeCorrection), 2010.04513 (interpGaze), 2010.12307 (ST-ED), 2106.10852 (CUDA-GHR), 2207.00256 (Zhang TIP 2022), 2411.12981 (GazeGaussian), 2407.03168 (LivePortrait).
- Outros: blog técnico NVIDIA 2023-01-12; CVPR 2022 Open Access (openaccess.thecvf.com/CVPR2022_workshops/GAZE); frameandfocal.com (única fonte da afirmação falsa do "GazeGAN CVPR 2022"); DOI 10.1109/TIP.2022.3191852; ait.ethz.ch/xgaze (licença ETH-XGaze); API Hugging Face (`huggingface.co/api/models?search=gaze%20redirection|gaze%20correction|eye%20contact`).
