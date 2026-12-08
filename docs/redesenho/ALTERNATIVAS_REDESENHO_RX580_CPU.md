# ALTERNATIVAS AO CUDA — redesenhar os olhos com a mesma qualidade do Broadcast, no PC do Tony

**Data:** 2026-12-07 (noite)
**Ordem do Silvio (2026-12-07 ~21:18):** trabalhar só com CUDA não tem como na situação dele; buscar alternativas que façam o mesmo que o NVIDIA Broadcast, com a mesma qualidade, no que ele tem hoje — Windows 10, CPU Xeon E5-2630 v3, 16 GB RAM, placa AMD RX 580 8 GB (placa antiga, sem RTX, sem NPU, sem CUDA). Sem comprar placa nova. O importante é seguir o mesmo conteúdo que o Broadcast faz.
**Âmbito:** só pesquisa. Nada foi baixado, instalado, compilado, prototipado ou executado nesta tarefa; nenhuma conta criada. Só se leram documentação oficial, papers, READMEs e ficheiros de licença. Nenhum código GPL/LGPL/AGPL foi lido (regra A8). Nada ao GitHub.
**Base:** relatório da manhã `REDESENHO_CPU_PESQUISA.md` (22.123 B) + verificação `REDESENHO_CPU_VERIFICACAO.md`, e três frentes paralelas desta noite: provedores/RX 580 (`~/workspace/PROVEDORES_SEM_CUDA_RX580.md`), modelos (`~/workspace/pesquisa-olhar-2026-12-07/relatorio-revisita-onnx.md`), treino/datasets (`~/workspace/pesquisa-path-b-unet-datasets.md`).

## 0. Resposta em uma frase

**A RX 580 não muda a conclusão da manhã — continua a não existir modelo pronto para redesenhar os olhos em CPU — mas muda o mapa de execução: há provedores sem CUDA que correm na RX 580 (DirectML é o candidato nº 1 a medir), e o Caminho B (treinar a nossa UNet pequena 128×64 no Columbia Gaze) passou de "bloqueado por falta de GPU" a "fazível" na versão supervisionada pequena, em nuvem gratuita ou no próprio Xeon.** O motor continua a ser o CPU até uma medição no PC do Tony provar o contrário; a placa é um acelerador opcional, não a solução.

## 1. Correcções à premissa (verificadas nesta ronda)

| Premissa anterior | Correcção |
|---|---|
| Xeon E5-2630 v3 com 6 núcleos / 12 threads (tarefa) | **8 núcleos / 16 threads, 2,4/3,2 GHz, AVX2+FMA3** — confirmar no PC do Tony. Pico FP32 ≈307 GFLOPS (cálculo da frente de treino, não medido) |
| Repo ST-ED `zhengyuf/ST-ED` | O repo real é **`zhengyuf/STED-gaze`** — `zhengyuf/ST-ED` dá **404** (verificado) |
| "ST-ED levou 1–2 dias numa GPU" (manhã, do README) | **NÃO confirmado** — lidos o paper e o suplemento integral: nenhum publica tempo de treino em GPU (ST-ED: batch 20, 3 épocas, ~210k iterações, 128×128, DenseNet growth 32). Não citar |
| interpGaze "MIT + BaiduYun" (manhã) | **Degradado para alegação não re-verificada (<50%)** — o repo oficial não foi localizado nesta ronda (o arXiv não lista link de código; buscas sem URL de repo) |
| "GazeGAN (CVPR 2022, Chen et al., NVIDIA)" | **NÃO EXISTE** — não citar (confirmado de manhã) |

## 2. Provedores de execução sem CUDA — veredicto por provedor

| Provedor | RX 580 (Win 10)? | Xeon? | Veredicto |
|---|---|---|---|
| **ONNX Runtime CPU (actual)** | N/A | Sim, AVX2 | **Viável — base actual, manter como referência/fallback (95%)** |
| **ONNX Runtime DirectML** | Sim, em princípio (DX12 FL 12_0, GCN ≥1ª gen) | N/A | **Viável com trabalho — candidato nº 1 a medir; ganho no patch incerto (~40%)** |
| **NCNN + Vulkan** | Sim, em princípio (Vulkan 1.3) | Sim | **Viável com trabalho — 2º candidato**; exige conversão pnnx + FFI C++/Rust |
| **MNN** | Sim, em princípio (Vulkan FP16=A, OpenCL) | Sim | **Viável com trabalho — 3º candidato**; exige conversão `.mnn`, sem binding Rust oficial |
| **OpenVINO CPU** | Não (plugin GPU só Intel) | Provavelmente, mas **fora da lista validada actual** (só Xeon Scalable 1ª–5ª + Core 6ª–14ª; E5 v3 é pré-Scalable) | **Viável com trabalho / incerto** — ganho medido ≈0 vs ORT CPU |
| **tract (Rust)** | Não — sem GPU, confirmado pelos mantenedores | Sim | **Viável só como alternativa CPU pura**; ~85% testes ONNX, opset 9–18, inclui Conv/Resize/Concat/Sigmoid/Tanh |
| ROCm / HIP SDK | **Não** — Polaris sem suporte (cortada em v5.x / desde 4.5; HIP SDK reporta "no ROCm-capable device") | N/A | **Inviável (90%)** |
| CUDA / TensorRT | **Não** | N/A | **Inviável (100%)** |

### DirectML em concreto (o candidato nº 1)

- **DirectML 1.15.2, opset 20** (excepto GridSample 5D e DeformConv, doc oficial ORT) — risco de fallback para CPU em modelos de warping. Página oficial lida: DirectML está em **sustained engineering** — suportado, mas a Microsoft empurra projectos novos para WinML.
- Disponível desde **Windows 10 1903** (a página actual diz 1903; versões antigas diziam 1709 — prevalece 1903; confirmar o `winver` do Tony).
- Pacote: `pip install onnxruntime-directml` / NuGet `Microsoft.ML.OnnxRuntime.DirectML`; em Rust, feature `directml` da crate `ort` **+ build DirectML do ONNX Runtime** (não o build CPU 1.32.0 actual) — distribuir `onnxruntime.dll` + `DirectML.dll`. Sem CUDA/cuDNN/SDK.
- Obrigatório: `enable_mem_pattern=false`, `ORT_SEQUENTIAL`, **1 thread/Run por sessão**.
- Operadores de UNet pequena (expectativa, não prova): Conv ~90%, Resize/upsample ~80% (reserva no modo), Concat ~90%, Sigmoid/Tanh ~90%, ConvTranspose ~75%. O risco é o atributo exacto cair para CPU com cópias GPU↔CPU. **Só o profiling do ORT no nosso `.onnx` prova.**

### Números públicos de latência (nenhum é o nosso patch/UNet nem a RX 580 — não foi inventado nenhum)

- DirectML GTX 1650 Ti (YOLOX): **4,8–5,0 ms** inferência, 106–111 FPS vs CPU EP 8,8–9,3 ms. GTX 970 DirectML: 68–69 FPS vs CPU ~27 FPS (i5-6400).
- **Contra-exemplos (modelos pequenos):** DirectML RX 6600 (LSTM pequeno): **5,82×–59,93× mais lento que o CPU**; embedding 33M batch=1: DirectML 17,9 ms p50 vs CPU 18,9 ms — **empatado** (o despacho domina, não o cálculo).
- NCNN Vulkan GTX 1060 (NanoDet 320×320): **3,40 ms** vs CPU i7-8700 10,32 ms; DRUNet 1024×1024 Vulkan RTX 3060 3,66 s vs CPU Xeon 23 s.
- OpenVINO ≈ CPU: 67–73 vs 66–71 FPS.
- **Para patch 256×64 / 128×64 UNet na RX 580: não encontrado** em nenhum provedor. O único número interno é o da tarefa: `warp.onnx` 64×96 = **4,727 ms em CPU via `ort`** nesta VM.

## 3. A RX 580, especificamente — o que consegue e o que não consegue

| Capacidade | RX 580 (Polaris/GCN 4) |
|---|---|
| DirectX 12 | **FL 12_0** (não 12_1/12_2) — chega para DirectML |
| Vulkan | **1.3** (via drivers Adrenalin) — chega para NCNN/MNN |
| OpenCL | **2.1** |
| OpenGL | 4.6, Shader Model 6.7 |
| FP32 | ~6,2 TFLOPS |
| FP16 | ~6,175 TFLOPS — **1:1 com FP32, sem ganho 2×** |
| Tensor cores / INT8 / BF16 / RT cores | **Não tem** |
| Barramento | PCIe 3.0 x16, 256 GB/s |
| Driver | Legacy — último Adrenalin Win 10/11 indicado: **24.3.1** |
| CUDA / TensorRT | **Não** (100%) |
| ROCm / HIP SDK no Windows | **Não** — Polaris cortada (90%) |

Prova comunitária (não oficial) de que Vulkan compute funciona nela no Win 10: LLM a 17–18 tok/s vs 3–5 tok/s em CPU.

**Resposta honesta, com números:** a placa tem potência bruta de sobra, mas **não há prova pública de que ganhe do CPU num patch tão pequeno, quadro a quadro** — e há prova do contrário em modelos pequenos (DirectML RX 6600 5,82×–59,93× mais lento que o CPU num LSTM pequeno; embedding empatado a ~18 ms). **O motor continua a ser o CPU até uma medição no PC do Tony provar o contrário.** A RX 580 é um acelerador opcional a medir, não a solução — e hoje nem há modelo para acelerar: o `warp.onnx` já corre a 4,727 ms em CPU.

## 4. Modelos — revisita (exportação ONNX) + modelos novos

### 4.1 Revisita dos 7 da manhã, com o foco novo (ONNX / DirectML / pesos)

| Modelo | Exportável para ONNX? | Pesos? | Licença dos pesos? | Veredicto |
|---|---|---|---|---|
| **ST-ED** (NeurIPS 2020) | **Sim, tecnicamente (~70% plausível)** — PyTorch + DenseNet/ResNet standard, `torch.onnx.export` | No Drive | **Não declarada**; código dual GPL/MIT com ficheiros sob licença NVIDIA | **Bloqueado por licença** — usável só como referência de arquitectura |
| **GazeFlow** (CVI-SZU) | Não documentado — fluxo Glow-style (conv 1×1 invertível, log-det), sem exportação tf2onnx documentada | No Drive (ETH-XGaze) | **Não declarada** (MIT cobre só o código); pesos treinados em ETH-XGaze CC BY-NC-SA 4.0 | **Inutilizável** |
| **GazeAnimation v1** (ACM MM 2020) | — | V1/V2 no Drive | Sem ficheiro LICENSE = sem concessão | **Inutilizável** |
| **GazeAnimationV2** (TIP 2022) | — | **Não encontrados no README** | Código Apache-2.0 | **Inutilizável** (sem pesos) |
| **interpGaze** (ACM MM 2020) | — | Repo **não localizado** nesta ronda | MIT + BaiduYun = alegação da manhã, **não re-verificada (<50%)** | **Inutilizável** |
| **GazeGaussian** (ICCV 2025) | Não — kernels 3DGS próprios, sem op ONNX | Checkpoint no HF | Sem LICENSE; dados ETH-XGaze CC BY-NC-SA 4.0 | **Inutilizável** (CUDA) |
| **HzDmS / PRGAN** | — | **Sem pesos** (só treino) | Código MIT | **Inutilizável** |
| DirectML (geral) | Suporta até opset 20, excepto GridSample 20 (5D) e DeformConv (doc oficial ORT) | — | — | Risco de fallback CPU em modelos de warping |

**ST-ED é o único tecnicamente exportável** — e mesmo assim bloqueado pela licença dos pesos e do código. Nenhum dos 7 muda de veredicto com o foco ONNX.

### 4.2 Modelos novos (2023–2026) — nenhum usável

| Modelo novo | O que é | Porquê não serve |
|---|---|---|
| **RTGaze** (arXiv:2511.11289, AAAI 2026) | Redireccionamento | **61 ms/imagem numa RTX 3090** (já >33 ms); código **ainda não publicado** ("Code: None") |
| **Roll Your Eyes** (arXiv:2508.06136, ACM MM 2025) | Redireccionamento 3DGS | Código prometido; nenhum repo/pesos localizados |
| **GazeCtrl** (HF, novo) | Redireccionamento real, adapter Apache-2.0 | ControlNet **1.768 M params / 3,54 GB** + backbone Qwen obrigatório, 16 passos de difusão, **24–27 GiB VRAM**, erro ~56° em held-out |
| **Eyes Direction LoRA Flux 2** (HF, novo) | LoRA de difusão | Licença não visível no cartão; precisa da base Flux 4B |
| **GazeNeRF, CFGR, CUDA-GHR** | NeRF / CUDA / sem código | Sem código / sem licença / CUDA — inutilizáveis |
| **LaMa** (inpainting genérico, ONNX 208 MB, Apache-2.0) | Inpainting | ~1,6 s/erase em CPU a 512²; **preenche a partir do contexto, não desenha íris a olhar para a câmara**; no máximo preenchimento da área vacada no Caminho A; velocidade a 128×64 não medida |
| **MI-GAN** (inpainting genérico, 28,1 MB, MIT código+e-pesos) | Inpainting | ~1 s/fill em CPU; mesmo limite do LaMa; velocidade a 128×64 não medida |

**Não confundir:** L2CS-ONNX, MobileGaze, EyeGaze e Gaze-LLE são **estimação**, não redireccionamento. HF "eye contact" continua só com os 2 classificadores ASD. **Nenhum redireccionador em ONNX no HF nem no ONNX Model Zoo.**

### 4.3 Conclusão dos modelos (reforçada)

A conclusão da manhã **mantém-se e sai reforçada**: continua a não existir modelo generativo público com pesos + licença permissiva declarada + caminho CPU/ONNX pronto para redesenhar olhos ao vivo. **Os modelos novos de 2025 são todos 3D ou difusão** — pesados, com VRAM de gigabytes, e nenhum corre em <33 ms/frame no PC do Tony.

## 5. Caminho B — treinar a nossa UNet pequena 128×64

### 5.1 Datasets — nenhum é permissivo

| Dataset | Licença | Privado (só Tony)? | Se publicar? |
|---|---|---|---|
| **Columbia Gaze** (5.880 img, 56 subj, 21 olhares) | "non-commercial use only" (CAVE, sem licença-padrão) | **Sim, com ressalva — o mais defensável** (não exige "research"). **Único com PARES** (mesmo sujeito, 21 olhares) — ideal para treino supervisionado pareado | Não sem nova autorização |
| **GazeCapture** (2.445.504 frames, 1.474 subj, ~200 GB) | LICENSE.md própria, research-only, non-transferable | Sim, com ressalva maior ("research use only" + só colegas da mesma instituição de investigação) | **Não — proíbe expressamente incluir "models trained on dataset" em aplicações comerciais** |
| **ETH-XGaze** (1.083.492 img; 130 GB a 224px) | CC BY-NC-SA 4.0 + termos adicionais | **Provavelmente não obtenível**: registo exige e-mail institucional, pedidos não-institucionais "rejected without further notice"; termos exigem "non-commercial academic purposes" e proíbem treinar redes para uso comercial e redistribuir o modelo | Não (NC + SA + proibição de redistribuir modelo) |
| **CelebA / CelebGaze / CelebHQGaze** | Acordo MMLAB: non-commercial research only; proíbe explorar comercialmente imagens **e dados derivados** | Sim, com ressalva; CelebGaze é não-pareado e sem rótulo de ângulo (não serve o treino pareado do Path B). Código GazeAnimationV2 é Apache-2.0 — código ≠ dados | Não |
| **MPIIGaze / MPIIFaceGaze / RT-GENE / Gaze360** | Todos CC BY-NC-SA 4.0 ou licença própria research-only (Gaze360: research/non-commercial, sem redistribuição — resumos que dizem CC estão errados) | Sim, com ressalva ("scientific purposes"); pouco úteis para o Path B (rosto inteiro / estimação, não redirecção pareada) | Não |

**Correcção importante:** os textos dizem quase todos "research/scientific/academic purposes", não "personal use" — o uso privado do Tony é não-comercial mas cai numa **zona cinzenta literal**. Única fonte 100% limpa para publicar um dia seriam **dados próprios** (gravar Tony/voluntários com consentimento, protocolo tipo Columbia) — proposta, não facto. Pesos pré-treinados herdam a contaminação NC (o estatuto jurídico "não está resolvido", mas GazeCapture/ETH-XGaze/Gaze360 abrangem expressamente os modelos treinados).

### 5.2 Treino — o que seria preciso

- **GPU para treinar — não há nesta máquina** (VM Linux sem GPU; PC do Tony sem GPU de treino). **Nenhum paper publica tempo de treino em GPU** (ver §1).
- **CPU Xeon (cálculo explícito, não medido):** pico FP32 ≈307 GFLOPS vs T4 8,1 TFLOPS FP32 (26×); literatura medida: GPU vs CPU 11–246×, CycleGAN (generativo) 11×. Tabela condicional: 1 dia GPU → 10–30 dias CPU; 2 dias → 20–60 dias por corrida, ×3–5 corridas na prática (GAN instável). GazeCapture (200 GB) e ETH-XGaze (130 GB) não cabem em nuvem gratuita.
- **Distinção decisiva:** a UNet pequena **supervisionada** do Path B (sem GAN/discriminador/VGG) é muito mais leve. Cálculo explícito com hipóteses declaradas (não medido): Columbia 5.880 img × 100 épocas ≈ 0,88 PFLOP → **≈2,7 h ideais, ~0,5–1 dia com overhead** no Xeon; subconjunto GazeCapture 100k × 20 épocas → ~1–2 dias.
- **Nuvem gratuita (Dez 2026, sem contas criadas):** **Kaggle é a melhor — 2×T4, ~30 GPU-h/semana, sessões 12 h, mas só 20 GB de disco** (Columbia cabe; GazeCapture/ETH-XGaze não). Colab free: T4 sem quota publicada, 12 h, morre ao fechar o browser. Lightning: ~30 créditos (≈75 h T4). Paperspace free: M4000 fraco + notebooks públicos. ZeroGPU: 5 min/dia, inútil para treino.
- **Fine-tuning:** GazeFlow (código MIT, pesos sem licença declarada, TF 2.3 + CUDA, datasets processados perdidos), ST-ED (licença do código não encontrada, pesado demais para CPU), GazeAnimationV2 (Apache-2.0, mas TF 1.9/Python 3.6, dados NC). Nenhum é leve + limpo + moderno. **Destilação** (teacher grande → student UNet) é a única variante realista, herdando a contaminação NC.

### 5.3 Arquitectura mínima — não existe um mínimo publicado

**Não existe na literatura um mínimo publicado** para UNet de inpainting de olho. Pontos de referência: He et al. 64×64 (qualidade aceite, preferência 91% vs DeepWarp); GazeFlow 64×32; GazeAnimation máscara 30×50/46×80 + CFM; UNet de difusão com 160k params/32 canais iguala modelos de 450M em textura (mas não é gaze). O 128×64 do Path B está acima desses pontos — **o risco é qualidade/generalização (Columbia só tem 56 sujeitos), não resolução**. A estimativa "5–15 ms no Xeon" **não foi verificada** em nenhuma fonte — plausível em ordem de grandeza, por medir.

### 5.4 Veredicto do Caminho B

**Fazível, mas só na versão pequena supervisionada:** UNet 128×64 no Columbia Gaze, em Kaggle (grátis, horas) ou no Xeon (~0,5–1 dia/corrida, cálculo); inferência <33 ms plausível mas por medir. GAN completo estilo ST-ED/GazeAnimation desaconselhado como primeiro passo. Confiança ~75%.

## 6. Qualidade vs Broadcast — honestidade por alternativa

| Alternativa | Entrega a qualidade do Broadcast? |
|---|---|
| Caminho A (transplante de íris, código nosso) | **Não provado.** Redesenha com a íris real (não move píxel), mas não sintetiza conteúdo novo; em ângulo grande, olho fechado ou óculos pode ficar aquém. Só a medição e o teste vivo dizem |
| Caminho B (UNet 128×64 nossa, Columbia Gaze) | **Não provado.** É a única que sintetiza conteúdo novo; mas treinada em 56 sujeitos, a generalização é o risco; qualidade por medir |
| GazeFlow portado (TF 2.3 → ONNX) | **Não provado.** Modelo real e generativo, mas qualidade em CPU por medir; licença dos pesos por esclarecer; dados ETH-XGaze NC |
| ST-ED (pesos do Drive) | **Bloqueado por licença** — qualidade do paper não é usável aqui |
| DirectML / NCNN na RX 580 | **Não muda a qualidade** — só muda onde corre a inferência. Sem modelo, não há nada para acelerar |
| Modelos novos 2025 (difusão / 3DGS) | **Não** — pesados demais (gigabytes de VRAM, dezenas de ms em GPU RTX) para <33 ms/frame no PC do Tony |
| LaMa / MI-GAN (inpainting genérico) | **Não** — preenchem a partir do contexto; não desenham uma íris a olhar para a câmara |

**Nenhuma alternativa entrega, hoje, qualidade igual à do Broadcast com prova.** O que existe são caminhos para a construir (A e B) e um acelerador opcional para medir (DirectML).

## 7. Recomendação ordenada

1. **Caminho A primeiro (transplante de íris)** — código nosso, sem modelo novo, sem licença nova, sem treino, sem GPU. Usa o `ort`+MediaPipe que já existem. Critério: comparação lado a lado nos 7 vídeos contra o warp; medir ms/frame (<33 ms) e % de correcção. (Recomendação da manhã, inalterada.)
2. **Manter o CPU como motor por defeito** (ORT CPU, base actual) e medir o DirectML na RX 580 no PC do Tony como acelerador opcional — **só quando houver um modelo para acelerar** (hoje não há; o `warp.onnx` já corre a 4,727 ms em CPU). Ordem de medição: (1) DirectML via `ort` vs CPU; (2) NCNN+Vulkan se falhar; (3) OpenVINO/tract só como alternativas CPU, baixa prioridade; MNN só se 1 e 2 falharem. Critério: mediana + p90/p99 por quadro, com warm-up — "funciona na GPU" não conta como ganho.
3. **Caminho B em paralelo de desenho (sem treinar já):** especificação da UNet 128×64 supervisionada + preparação dos dados no Columbia Gaze, pronta para treinar em Kaggle (grátis) ou no Xeon (~0,5–1 dia/corrida). Só este caminho sintetiza conteúdo novo em ângulos grandes.
4. **GazeFlow só depois do Caminho A:** portar TF 2.3 → ONNX, medir custo em CPU e esclarecer a licença dos pesos antes de qualquer uso. Não é o candidato nº 1.
5. **Não gastar tempo com:** descarregar ST-ED/GazeAnimation/LivePortrait/GazeGaussian/GazeCtrl/RTGaze para "usar os pesos" — licença bloqueada ou por declarar, ou pesados demais; ROCm/HIP (Polaris sem suporte); plugin GPU do OpenVINO (só Intel); difusão/3DGS de 2025.

## 8. O que ainda falta saber / verificar

- [] Medir o Caminho A nos 7 vídeos (ms/frame, % de correcção, comparação visual com o warp) — só a medição diz se o transplante chega ao "igual".
- [] Medir DirectML vs CPU no PC do Tony (patch real, mediana + p90/p99) — nenhum número público cobre o caso exacto; confirmar antes: build Win 10 (≥1903?), driver Adrenalin (24.3.1?), cores reais do Xeon (8C/16T?), e se trocar o `ort` 1.32.0 CPU pelo build DirectML é aceitável.
- [] Licença do Columbia Gaze ao nível do texto exacto (o "non-commercial use only" cobre o uso privado do Tony? — zona cinzenta literal, ver §5.1).
- [] Licença dos pesos do GazeFlow (pedido de clarificação escrita aos autores) — só se se for portar.
- [] Confirmar o custo real da UNet 128×64 no Xeon (a estimativa de 5–15 ms é por escala, não medida).
- [] Decisão do Tonny sobre OTA (D-L2-1, A8) continua pendente e fora deste levantamento — nada disto depende dela.

## 9. Formato final

- **Feito:** três frentes paralelas de pesquisa (provedores/RX 580, modelos, treino/datasets) sintetizadas neste relatório; veredictos por provedor, por modelo e por dataset, com fontes; correcções à premissa (Xeon 8C/16T, repo ST-ED, tempo de treino ST-ED não confirmado, interpGaze degradado).
- **Testado, com números:** nenhum número novo foi medido nesta tarefa (só pesquisa). Números citados e a sua origem: `warp.onnx` 4,727 ms médios em CPU via `ort` (Fase 1 PoC, medido por nós); DirectML GTX 1650 Ti 4,8–5,0 ms vs CPU 8,8–9,3 ms (YOLOX, público); DirectML RX 6600 5,82×–59,93× mais lento que CPU em LSTM pequeno (público); NCNN Vulkan GTX 1060 3,40 ms vs CPU i7-8700 10,32 ms (NanoDet 320×320, público); RTGaze 61 ms/imagem em RTX 3090 (paper); GazeCtrl 24–27 GiB VRAM, 16 passos de difusão (HF); Columbia Gaze 5.880 img / 56 subj / 21 olhares; GazeCapture 2.445.504 frames / 1.474 subj / ~200 GB; ETH-XGaze 1.083.492 img / 130 GB; Kaggle 2×T4, ~30 GPU-h/semana, 20 GB de disco (Dez 2026).
- **Não testado e motivo:** nenhuma inferência, exportação ONNX, medição de latência ou treino foi executado — por ordem (só pesquisa) e por não haver aqui Windows/RX 580/PC do Tony nem GPU de treino. Todas as percentagens de plausibilidade são juízo sobre documentação/arquitectura, não medição. Por medir no PC do Tony: DirectML vs CPU no patch real; custo real da UNet 128×64 no Xeon; tempo real de treino.
- **Problemas:** (1) nenhum número público cobre o caso exacto (patch pequeno, RX 580, <33 ms/frame); evidência contraditória para modelos pequenos em GPU; (2) DirectML em sustained engineering (a Microsoft empurra projectos novos para WinML); (3) FP16 não ajuda na Polaris (1:1 com FP32); (4) zona cinzenta jurídica em todos os datasets de olhar (textos dizem "research", não "personal use"); (5) ETH-XGaze bloqueado sem e-mail institucional; GazeCapture/ETH-XGaze não cabem no disco gratuito; (6) interpGaze degradado — repo oficial não localizado; (7) ST-ED: repo real é `zhengyuf/STED-gaze`, não `zhengyuf/ST-ED` (404).
- **Decisão necessária:** (1) Manter o CPU como motor por defeito e a RX 580 como acelerador opcional a medir — sim ou não? (2) Aceitar a zona cinzenta e treinar só no Columbia Gaze, ou exigir dados próprios 100% limpos antes de treinar? (3) Aceitar nuvem gratuita (criar conta Kaggle + verificação por telefone) ou manter tudo local em CPU? (4) Âmbito do Caminho B: UNet supervisionada simples (recomendado) vs GAN completo? (5) Publicação futura: modelo treinado nestes datasets não pode ser distribuído — treinar desde já só com dados próprios para manter a porta aberta, ou aceitar ficar preso ao uso privado? Nenhuma destas decisões autoriza, por si, compilar/prototipar — a ordem do Silvio (só descobrir, confirmar e organizar até fechar a orientação) continua em vigor.

## Fontes

- Frentes desta ronda: `~/workspace/PROVEDORES_SEM_CUDA_RX580.md` (provedores/RX 580); `~/workspace/pesquisa-olhar-2026-12-07/relatorio-revisita-onnx.md` (modelos); `~/workspace/pesquisa-path-b-unet-datasets.md` (treino/datasets).
- Manhã: `REDESENHO_CPU_PESQUISA.md` (22.123 B) e `REDESENHO_CPU_VERIFICACAO.md`; `teste-03/poc/resultados/RELATORIO_FASE1.md:42` (warp.onnx 4,727 ms).
- Docs oficiais: ONNX Runtime (DirectML EP, opsets suportados); Microsoft Learn (DirectML); Intel OpenVINO (lista de hardware validado); NCNN / MNN / tract (READMEs).
- Papers: ST-ED arXiv:2010.12307; GazeFlow (CVI-SZU); Zhang et al. TIP 2022 (DOI 10.1109/TIP.2022.3191852); GazeAnimation ACM MM 2020; interpGaze arXiv:2010.04513; GazeGaussian arXiv:2411.12981; RTGaze arXiv:2511.11289; Roll Your Eyes arXiv:2508.06136; DeepWarp arXiv:1607.07215; GazeDirector arXiv:1704.08763.
- Datasets: Columbia Gaze (CAVE); GazeCapture (LICENSE.md); ETH-XGaze (ait.ethz.ch/xgaze, CC BY-NC-SA 4.0 + termos); CelebA/MMLAB; MPIIGaze / MPIIFaceGaze / RT-GENE / Gaze360.
- Hugging Face (API + busca): GazeCtrl, Eyes Direction LoRA Flux 2, LaMa, MI-GAN; "eye contact" continua só com os 2 classificadores ASD.
