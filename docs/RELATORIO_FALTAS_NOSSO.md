# Relatório de faltas — o nosso programa (v0.3.1 → v0.4)

**Data:** 2026-12-05. **Regra (Silvio, ~02:27):** antes de comparar
com o deles, minuciar o NOSSO — faltou isso, faltou aquilo — com os
números medidos. A comparação com o Broadcast e o Windows NPU está
em `COMPARATIVO_NOSSO_VS_DELES.md`; o que falta para chegar ao
mesmo resultado está em `CHECKLIST_NOSSO.md` (lista viva).

**Base medida:** teste interno nos 7 vídeos do Pexels
(`TESTE_VIDEOS.md`, `teste_video/resultados.json`), neste Linux de
teste — NÃO ao vivo, NÃO no Windows, NÃO com webcam real. Meta:
**< 33 ms/quadro no Xeon E5-2630 v3 do Tonny**, CPU, via OBS
Virtual Camera. Os ms deste Linux são pessimistas (poucos núcleos
compartilhados, carga de outros trabalhos); o número real só existe
no PC dele (E7).

## §0 — O nosso hoje, em uma frase

Funciona — entre aspas. Corrige o olhar nos casos bons (v02, v04),
não quebra nos casos ruins (v01, v03, v06, v07), mas é lento
(50–85 ms/quadro), o recorte não compensa a pose, a transição é
brusca, e a oclusão usa um único sinal. O deles e o do Windows são
perfeitos no recorte e na transição; o nosso não.

## §1 — Faltas, item por item (baseline v0.3.1)

### F1 — O warp é lento e oscila (o maior problema)
- **Número:** correção warp p90 **72–76 ms** nos vídeos frontais
  (v02/v04/v05); total por quadro **50–85 ms**; meta **< 33 ms**.
- **Onde dói:** o ONNX `warp.onnx` roda num recorte 96×64 por olho,
  com `threads=2` por padrão, e o mapa de fluxo é recalculado todo
  quadro, mesmo quando o giro quase não muda.
- **O que falta:** E1 — recorte menor quando o olho é pequeno,
  `--threads 4`, pular a inferência em quadros alternados
  reutilizando o mapa anterior. **Se não chegar a warp p90 < 20 ms
  e total < 33 ms, o modo Geometric (p90 3–10 ms) vira o padrão e o
  warp fica opcional.**

### F2 — O detector de rosto também oscila
- **Número:** rosto p90 **70–85 ms** (v02: 84,6; v04: 84,9; v05:
  82,5); média 34–51 ms. É quase metade do total por quadro.
- **Onde dói:** o MediaPipe roda em todo quadro (640×480) e o
  `pular` automático só sobe quando já está lento.
- **O que falta:** medir o detector com `pular=1` e `pular=2` nos
  7 vídeos (E1c) e registrar o custo real por quadro pulado.

### F3 — O recorte do olho não compensa a pose da cabeça
- **Número:** cabeça até **~41°** desliga a correção (v06); com a
  cabeça virada, o recorte entra torto no modelo.
- **Onde dói:** `recortar()` alinha a caixa só pelos cantos dos
  olhos; o yaw da cabeça não entra na geometria.
- **O que falta:** E3 — girar a caixa pelo yaw (compensar 50%
  primeiro) antes de mandar ao modelo; medir deformação com a
  cabeça virada; reverter se piorar.

### F4 — A transição ao olhar para o lado é brusca
- **Número:** subjetivo, em vídeo. A trava usa `caindo()` — rampa
  linear — nos limiares de olhar e cabeça; a força liga/desliga em
  150 ms (`passo = dt / 0.15`).
- **Onde dói:** ao olhar para o lado, a correção some de repente;
  o deles e o Windows têm transição suave (rampa do próprio efeito).
- **O que falta:** E6 — trocar a rampa linear por curva em S
  (`suavizar_subida`, que já existe) nos limiares de olhar/cabeça.

### F5 — A oclusão usa um único sinal
- **Número:** 1 sinal — fração de pele > 0,65 por 4 quadros.
  Não testado com mão real. Pode desligar com armação grossa de
  óculos ou sombra forte.
- **Onde dói:** `_olho_coberto()` não verifica se a íris ainda é
  visível; a NVIDIA usa confiança de landmark (número interno
  DESCONHECIDO — dentro do modelo; pedido à pesquisa, não bloqueio).
- **O que falta:** E4 — só considerar coberto se pele > 0,65 **e**
  o diâmetro da íris ficar inválido/muito pequeno.

### F6 — Olho pequeno/longe: 18 px fixo, sem adaptação
- **Número:** v05 (olho 12 px) — correção invisível nos pixels
  (diferença média 0,71; 0% dos pixels mudou > 10 níveis), mesmo
  com força 0,5 e "corrigindo 85%". Aviso aparece em 100% dos
  quadros com rosto de v01, v03 e v05.
- **Onde dói:** o limiar 18 px está fixo no código; o programa não
  se adapta à distância do Tonny.
- **O que falta:** E5 — `olho_min_px` no `config.json` (14–24),
  equivalente ao `EyeSizeSensitivity` 2–6 da NVIDIA.

### F7 — Perfil de olhar ainda não é o do NIM (20°/30°)
- **Número:** perfis hoje — `normal` (15, 30, 5, 12), `amplo`
  (15, 30, 10, 20), `nvidia` (15, 25, 15, 25). O NIM usa olhar
  20° total / 30° zero (pitch e yaw) e cabeça pitch 15°/25°,
  yaw 25°/30°.
- **Onde dói:** a trava de cabeça é um único 20°/35° (pitch e yaw
  misturados em `cabeca = hypot(lado, cima)`); o perfil "nvidia"
  atual não separa pitch de yaw.
- **O que falta:** E2 — perfil "nvidia-20-30" com os números exatos
  do NIM e trava de cabeça separada em pitch e yaw.

### F8 — Perfil some e volta fora do caso ideal
- **Número:** detecção v01 **1%**, v03 **8%**, v07 **25%**, v06
  **56%** (v06: 40 liga/desliga). Com hold de 0,25 s (v0.3.1):
  v06 56,4% → 82,1%, v07 25% → 42%, v03 8,2% → 16,3%.
- **Onde dói:** perfil, rosto cortado na borda, luz fraca. O hold
  ajuda mas não resolve perfil: passado 0,25 s sem rosto, desliga.
- **O que falta:** limite conhecido do detector (não há correção
  no código sem trocar o detector). Fica registrado, não é alvo
  de experimento — o programa é para webcam de frente.

### F9 — Rosto longe = correção invisível, e o aviso não aproxima
- **Número:** v05, v01, v03: 100% dos quadros com rosto pequeno.
- **Onde dói:** o aviso "chegue mais perto da camera" orienta,
  mas não corrige — é o Tonny quem precisa sentar mais perto.
- **O que falta:** E5 (F6) mitiga; o resto é posição na vida real.

### F10 — Nunca testado ao vivo no PC do Tonny
- **Número:** zero testes no Windows, com webcam real, ao vivo.
- **Onde dói:** não se sabe se fica natural ao vivo, quantos
  ms/quadro dá no Xeon, se a OBS Virtual Camera aparece, nem se a
  troca automática para o Geometric funciona quando precisa.
- **O que falta:** E7 — instalar.bat → verificar.bat → iniciar.bat
  no PC do Tonny. **Não executável aqui** (sem Windows, sem webcam,
  sem GPU — regra A16: vai para o fim da fila como pedido, não
  como bloqueio).

### F11 — O modo Geometric nunca foi comparado ao vivo
- **Número:** geometric p90 **3–10 ms** (estável e leve), mas o
  resultado pode parecer mais "colado" que o do warp — nunca
  testado com webcam real.
- **O que falta:** E7 cobre; até lá, o Geometric é reserva e
  plano B automático (v0.3.1).

### F12 — A rede pessoal não existe
- **Número:** `modelos/meu_modelo.onnx` não existe; `ARQ_MEU_MODELO`
  não encontrado → `redesenho = None`. O caminho generativo (E3 do
  OLHOS) depende de treino (meses + dados).
- **Onde dói:** sem ela, o warp só move pixels — não regenera
  detalhe.
- **O que falta:** fora do escopo desta rodada (treino é outra
  frente). Registrado, não bloqueia E1–E6.

## §2 — Baseline v0.3.1 (os 7 vídeos, antes dos experimentos)

| Vídeo | Detecção | ms rosto (p90) | ms total warp | ms total geometric | Corrigindo (warp) | Olho mudou warp |
|---|---|---|---|---|---|---|
| v01 videoconferência | 1,0% | 26,3 (64,2) | 38,5 | 30,5 | 0% | 0 |
| v02 olhando a tela | 98,8% | 51,3 (84,6) | 80,7 | 58,6 | 98,7% | 2,83 |
| v03 fone na tela | 8,2% | 23,7 (43,5) | 25,1 | 24,9 | 0% | 0 |
| v04 telefone na tela | 98,2% | 51,2 (84,9) | 84,8 | 59,2 | 92,9% | 1,90 |
| v05 óculos na tela | 89,0% | 46,0 (82,5) | 78,0 | 50,8 | 85,6% | 0,71 |
| v06 óculos luz fraca | 56,4% | 40,5 (74,3) | 45,3 | 48,3 | 0% | 0 |
| v07 lado óculos | 25,0% | 34,1 (70,1) | 40,1 | 37,3 | 0% | 0 |

Correção p90 (só a correção): warp 72–76 ms, geometric 3–10 ms.

## §3 — Experimentos E1–E7 (resultados, medidos nos 7 vídeos)

Medido em 2026-12-05 neste Linux de teste (4 CPUs compartilhadas,
com outros trabalhos rodando junto — os ms variam com a carga; o
que vale é a comparação dentro da mesma condição). Arquivos:
`teste_video/resultados_e0_baseline.json` (E0, v0.3.1),
`resultados_e1_base.json`, `resultados_e2.json`,
`resultados_e3.json`, `resultados_e5_14.json`,
`resultados_e5_24.json`, `resultados_v04_final.json` (tudo ligado).
Dois modos de medir: **passo 5** (1 quadro em 5, como o teste
original) e **passo 1** (quadros seguidos, como ao vivo — o modo
certo para medir o reuso do mapa).

### E1 — Warp mais rápido (o gargalo) — MANTIDO ✓
- **E1a (recorte menor no modelo): INVIÁVEL.** O `warp.onnx` tem
  entrada fixa [1,3,64,96] — o ONNX Runtime rejeita 48×64
  (`INVALID_ARGUMENT: Got: 48 Expected: 64`). Sem reexportar o
  modelo, não há como rodar o recorte menor. Não implementado.
- **E1b (threads): threads=1 vence.** `rodar_warp` num quadro:
  threads 1 = 4,9 ms; 2 = 10,2 ms; 4 = 12,6 ms (p90 4,0 / 16,3 /
  32,6 ms). O modelo é pequeno (111 nós) — o custo de threads
  domina. Padrão mudou para 1 (no `main()` e no `Corretor`).
- **E1c (reutilizar o mapa): o maior ganho.** Quando o giro muda
  menos de 2° e a força menos de 0,05, o quadro reutiliza o mapa
  de fluxo anterior sem rodar o modelo. Em quadros seguidos, o
  reuso dispara em ~50–87% dos olhos.
- **E1 (detector): pular 1 quadro por padrão.** O detector é a
  outra metade do total (p90 70–85 ms). Com `pular=1`, o custo
  médio do detector cai de ~28–35 ms para ~9–12 ms por quadro.
  `auto_pular` ajustado: sobe com ms > 28, desce com ms < 15.
- **Números (passo 1, quadros seguidos, v02/v04/v05):**
  warp p90 58,9/63,5/63,7 ms → **11,8/10,7/10,3 ms**;
  total 40,6/44,6/43,7 ms → **18,0/19,5/17,3 ms**.
  Limiar de reuso 1,0° → 2,0°: o v04 caiu de 46,1 para 10,7 ms
  de p90, com o olho mudando 1,81 → 1,65 (o mapa atrasa até 2° —
  aceitável; a força e o % corrigindo não mudam).
- **Veredicto: total < 33 ms ATINGIDO nos 3 vídeos frontais, e
  warp p90 < 20 ms também (em quadros seguidos).** No passo 5 o
  p90 fica maior (v04 32,5 ms) porque os quadros amostrados estão
  200 ms apartados e o olhar salta — ao vivo não é assim. O modo
  Geometric deixa de ser o padrão forçado e volta a ser reserva:
  o warp agora cabe no orçamento.

### E2 — Perfil "nvidia-20-30" — MANTIDO ✓ (vira o padrão)
- Olhar 20° total / 30° zero, cabeça pitch 15°/25°, yaw 25°/30°;
  trava da cabeça separada em pitch e yaw (antes: um único 20/35
  sobre a hipotenusa). Tecla L inclui o novo perfil.
- **Números (E1 → E1+E2):** v04 corrigindo 85,7% → 92,9%,
  força 0,47 → 0,53; v05 corrigindo 51,5% → 77,8%, força 0,28 →
  0,41; v02 igual (97,5%). v06: força 0,32 → 0,51, olho 2,61 →
  3,43 — quadro verificado visualmente (q2 lado a lado): sem
  deformação, olho natural, óculos e reflexo intactos.
- **Veredicto: o medo de deformar a 15°–20° (que veio de um teste
  com foto) não se confirma em vídeo. O perfil virou o padrão.**

### E3 — Normalizar o recorte pela pose — MANTIDO ✓
- A caixa do olho gira com o yaw da cabeça (compensa 50%),
  no `recortar()`, `caixa_olho()`, reflexo, oclusão e Geometric.
- **Números (E2 → E2+E3):** v06 (cabeça virada) olho 3,43 →
  2,90 (-15%) com força e % corrigindo iguais — menos
  deslocamento de pixels, mesma correção: o recorte normalizado
  deforma menos. v02/v04/v05 iguais. Quadro v06 q2 verificado:
  natural, sem deformação.
- **Veredicto: efeito pequeno e positivo no caso virado, neutro
  nos demais. Ligado por padrão (`compensar_pose: true`).**

### E4 — Oclusão com dois sinais — MANTIDO ✓ (achado grande)
- Só considera o olho coberto se pele > 0,65 **e** a íris
  estiver inválida (íris/largura do olho < 0,20). Olho aberto
  mede 0,38–0,58 nos 7 vídeos; olho fechado/coberto colapsa.
- **Números (sonda, 100 quadros amostrados por vídeo):**
  com 1 sinal, a guarda disparava em **40/80 quadros com rosto
  no v02, 32/97 no v06, 20/55 no v04** — rosto normal, sem mão
  nem cabelo! A caixa do olho é ~60% pele (pálpebras), e a
  fração passa de 0,65 em 37% das caixas. Com 2 sinais: **0
  disparos nos 4 vídeos testados** (v02/v04/v05/v06).
- **Veredicto: o sinal único estava desligando a correção
  silenciosamente em vídeos normais. Dois sinais é o padrão
  agora. Não testado com mão real sobre o olho (não há vídeo
  com mão) — o segundo sinal depende da íris sumir, o que uma
  mão faz; fica a ressalva.**

### E5 — olho_min_px no config — MANTIDO ✓ (18 px confirmado)
- O 18 px fixo virou `olho_min_px` no `config.json`.
- **Números (rosto pequeno %):** 14 px — v01 100% → 0% (para de
  avisar onde a correção é invisível) e v05 100% → 81,8%;
  24 px — v04 0% → 100% (avisa errado: o olho de 23 px corrige
  bem). 18 px acerta os três: v01/v03/v05 avisam, v02/v04/v06/v07
  não.
- **Veredicto: 18 px é o ponto certo. Parâmetro configurável,
  padrão 18.**

### E6 — Curva em S na transição — MANTIDO ✓ (ganho pequeno)
- `caindo_suave()` nos limiares de olhar e cabeça (antes:
  rampa linear). A rampa de força de 150 ms continua.
- **Números (|Δforça| por quadro, quadros seguidos):**
  v02 0,0035 → 0,0032; v04 0,0061 → 0,0040 (p90 0,0003 → 0,0);
  v06 0,0184 → 0,0172 (p90 0,037 → 0,0254). Força média igual
  (0,695/0,692→0,695/0,476). Ganho pequeno e consistente.
- **Veredicto: transição um pouco mais suave, sem custo. Mantido.**

### E7 — Primeiro teste ao vivo no PC do Tonny — PENDENTE
- Não executável aqui (sem Windows, sem webcam, sem GPU —
  regra A16). Pedido para a fase de teste no PC do Tonny:
  instalar.bat → verificar.bat → iniciar.bat, anotar ms/quadro
  por etapa com webcam real, e confirmar se os números deste
  Linux (Xeon de 8 núcleos) se confirmam ou melhoram.

## §4 — O que continua faltando depois desta rodada

**Resolvido nesta rodada (v0.3.1 → v0.4):**
- Tempo: total por quadro 50–85 ms → **15–20 ms** (passo 5) e
  17–20 ms (passo 1); warp p90 72–76 ms → **10–18 ms** (quadros
  seguidos). Meta < 33 ms atingida neste Linux de teste.
- Perfil de olhar agora é o do NIM (20°/30°), sem deformação.
- Recorte compensa a pose (E3); oclusão com dois sinais (E4);
  olho mínimo configurável e confirmado em 18 px (E5);
  transição em curva em S (E6).

**Ainda falta:**
- **F10 (E7):** o teste ao vivo no PC do Tonny — o único que
  prova naturalidade ao vivo, ms reais no Xeon, OBS Virtual
  Camera e a troca automática para o Geometric.
- **F8:** perfil / cabeça muito virada — o detector não acha o
  rosto de lado (v01 1%, v03 8–44%). Limite conhecido do
  detector; não há correção no código sem trocar o detector.
- **F9:** rosto longe — o aviso orienta, mas é o Tonny quem
  precisa sentar mais perto.
- **F12:** a rede pessoal (`meu_modelo.onnx`) não existe — o
  caminho generativo depende de treino (outra frente).
- **F11:** o Geometric nunca foi comparado ao vivo (só em vídeo).
- **v06:** o arquivo de vídeo mudou (495 quadros / 19,8 s agora
  contra ~390 no corte original de 2026-12-04) — detecção 98%
  contra 56,4% e corrigindo 90,9% contra 0%. Não é bug: o
  corte é outro. A linha do v06 em `TESTE_VIDEOS.md` está
  desatualizada.
- **Detecção varia entre execuções** (v03 8% → 44%, v07 25% →
  64%): o MediaPipe não é determinístico entre rodadas com o
  mesmo `Rosto()` compartilhado. Os ms e os % de correção são
  comparáveis dentro da mesma rodada; os % de detecção, não.

## §5 — Pedidos para a pesquisa (não bloqueiam)

- Número interno de oclusão dele (DESCONHECIDO — dentro do modelo).
- Fórmula por pixel do blend (DESCONHECIDO — precisa SASS).
- Normalização exata da pose (DESCONHECIDO — dentro do modelo).
- Verificação de GPU: onde, qual API, o que acontece se falha
  (P5 da lógica de perguntas) — para entender a regra, não para
  burlar.
- **Novo alvo: AICONTACT** (2026-12-05 ~02:50, só Windows) —
  técnica AR EYES (redesenha os olhos), sem placa de vídeo, e
  pode trazer parâmetros novos para o nosso. Quando a inspeção
  A1 trouxer os parâmetros, eles entram no checklist e viram
  experimentos aqui, com os mesmos critérios (medir antes/depois,
  reverter o que piorar).

## §5 — Pedidos para a pesquisa do Broadcast (não bloqueiam)

- Número interno de oclusão dele (DESCONHECIDO — dentro do modelo).
- Fórmula por pixel do blend (DESCONHECIDO — precisa SASS).
- Normalização exata da pose (DESCONHECIDO — dentro do modelo).
- Verificação de GPU: onde, qual API, o que acontece se falha
  (P5 da lógica de perguntas) — para entender a regra, não para
  burlar.
