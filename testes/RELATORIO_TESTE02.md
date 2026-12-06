# Relatório — teste-02 (v0.5, base AICONTACT / overlay AR)

**Data:** 2026-12-05. **Programa:** `programa/contato_visual.py` v0.5
(base: teste-01 v0.4, sem mexer no teste-01 nem no original).
**Técnica:** overlay AR — ideia do AICONTACT (Rodada A1), só o caminho,
nada copiado do desenho deles. **Medido nos 7 vídeos**, passo 1 (quadros
seguidos, como ao vivo), threads 1, pular 1, neste Linux (CPU do servidor,
não o Xeon do Tony).

## O que foi construído

Mesmo esqueleto do nosso (captura → MediaPipe Face Landmarker →
correção → OBS Virtual Camera), com o modo **overlay** como alternativa
ao warp:

- **Overlay AR** (`_desenhar_overlay`): desenha o olho em camadas
  (esclera, íris com aro, pupila, glint) alinhadas aos landmarks da
  íris. A íris se move com os **pixels originais dela** (textura e cor
  reais); o lugar de onde ela saiu vira esclera com a cor amostrada do
  branco do olho. Mistura com máscara elíptica de borda suave, escalada
  pela força do contato.
- **Sliders de brilho por camada** (v0.5): `brilho_iris`, `brilho_pupila`,
  `brilho_esclera` (0.5–1.5) + `brilho_auto` (ajusta a base à luz
  ambiente do recorte). Tecla B liga/desliga o automático.
- **Temporizar o contato** (v0.5, EyeContactTiming deles): faz e desfaz
  o contato — `tempo_contato` 4.0 s olhando para a câmera, `tempo_pausa`
  1.2 s de pausa, em ciclo, com a rampa de 150 ms que já existia.
  Tecla T liga/desliga. Só vale no modo overlay.
- **Overlay como plano B** (v0.5): quando o warp não aplica (cabeça
  virada além da trava, força zero), desenha o overlay com força 0.7
  em vez de deixar o olho como está — desde que o olho esteja aberto
  e a íris seja válida. Contador `vezes_plano_b` para medir.

## Dois erros encontrados e corrigidos no caminho

1. **Disco de cor plana ficava falso ("olho morto").** A primeira
   versão desenhava a íris como um disco de cor chapada (mediana da
   íris amostrada). Verificado em vídeo (v06): o olho ficava uma bola
   escura sem textura. Corrigido: a íris agora se move com os pixels
   originais dela.
2. **Pupila chapada + aro escuro demais.** Pintar a pupila de preto
   (18,18,18) e o aro ×0.7 deixava o olho preto em luz fraca.
   Corrigido: a pupila só escurece os pixels movidos (×(0.45+0.55·slider))
   e o aro passou para ×0.85.

## Números — 7 vídeos (passo 1, max 300 quadros)

Total = detector + correção. Meta: < 33 ms/quadro.

| Vídeo | Detecção | warp total / corrigindo | geometric total / corrigindo | overlay total / corrigindo | overlay_claro total |
|---|---|---|---|---|---|
| v01 perfil de lado | 0.0% | 9.1 ms / 0% | 9.1 ms / 0% | 9.1 ms / 0% | 9.1 ms / 0% |
| v02 frontal tela | 100% | 11.4 ms / 100% | 9.4 ms / 100% | 10.2 ms / 81% | 10.0 ms / 81% |
| v03 fone, cabeça 58° | 37.3% | 10.5 ms / 0% | 10.2 ms / 0% | 9.3 ms / 0% | 9.3 ms / 0% |
| v04 telefone | 100% | 13.4 ms / 95.3% | 10.8 ms / 95.3% | 11.8 ms / 83% | 11.4 ms / 83% |
| v05 óculos | 96% | 12.9 ms / 90.6% | 10.7 ms / 90.6% | 10.7 ms / 71.6% | 11.4 ms / 71.6% |
| v06 óculos, luz fraca | 99.3% | 17.1 ms / 86% | 13.2 ms / 86% | 18.6 ms / 70.3% | 16.7 ms / 70.3% |
| v07 lado, óculos | 65.7% | 17.4 ms / 0% | 16.8 ms / 0% | 12.8 ms / 0% | 12.2 ms / 0% |

Quanto os olhos mudaram (diferença média / % de pixels mudados):

| Vídeo | warp | geometric | overlay | overlay_claro |
|---|---|---|---|---|
| v02 | 3.59 / 8% | 1.95 / 6% | 1.25 / 3% | 2.35 / 7% |
| v04 | 2.78 / 7% | 1.56 / 5% | 1.34 / 4% | 2.61 / 7% |
| v05 | 1.09 / 1% | 0.79 / 2% | 0.97 / 2% | 1.36 / 3% |
| v06 | 3.06 / 6% | 4.77 / 16% | 1.62 / 4% | 2.72 / 9% |
| v03 | 0.72 / 1% (só plano B) | 0.72 / 1% (só plano B) | 0.0 | 0.0 |
| v07 | 1.70 / 4% (só plano B) | 1.70 / 4% (só plano B) | 0.0 | 0.0 |

## O que cada item v0.5 provou

- **Sliders de brilho — FUNCIONAM, medido.** Luminância média da
  região dos olhos (antes → depois): overlay claro (íris 1.5, esclera
  0.7, pupila 0.6) contra overlay padrão — v02: +2.03 contra +0.58;
  v04: +2.30 contra +0.75; v05: +1.26 contra +0.89; v06: +2.49 contra
  +1.18. O variante claro clareia o olho de forma consistente, em
  todos os vídeos frontais.
- **Temporizar o contato — FUNCIONA, medido.** Tempo em contato:
  v02 79.7%, v04 86.6%, v05 79.6%, v06 79.7% (esperado 4.0/(4.0+1.2)
  = 76.9%; a diferença é a rampa de 150 ms e os quadros de hold).
  Trocas contato↔pausa por vídeo: 3–4 (12 s de vídeo, ciclo de 5.2 s).
  Por isso o "corrigindo" do overlay é menor que o do warp (81% contra
  100% no v02): é de propósito, não é falha — o olho descansa.
- **Overlay como plano B — FUNCIONA, medido.** Acionamentos nos modos
  warp/geometric: v03 414x, v07 586x, v06 84x, v05 56x, v04 22x, v02 0x.
  Nos vídeos de perfil de lado (v03, v07), o warp e o geometric dão 0%
  corrigindo e o plano B é a ÚNICA coisa que muda alguma coisa no olho
  (diferença 0.72–1.70). Nos frontais, quase não aciona.
- **Overlay como modo próprio — MAIS SUTIL que o warp.** Nos frontais,
  o overlay muda menos os pixels que o warp (1.25–1.62 contra 2.78–3.59)
  e que o geometric no v06 (1.62 contra 4.77). É da natureza da técnica:
  as cores vêm do próprio olho e o deslocamento é o mesmo, então o
  resultado parece mais natural — e menos visível. Coerente com o que
  o AICONTACT admite (80% não notam).
- **Custo — COMPARÁVEL, não mais barato.** Correção por quadro:
  overlay 2.5–10.0 ms, warp 4.7–8.5 ms, geometric 1.8–7.2 ms. No v06
  (olhos grandes) o overlay é o mais caro (10.0 ms) por causa do
  trabalho numpy no recorte. Totais todos < 33 ms: 9.1–18.6 ms.
  O valor do overlay é robustez (plano B) e sutileza, não velocidade.

## Limites honestos (o que não funciona)

- **Overlay não faz nada além da trava da cabeça.** Nos vídeos v03
  (cabeça 58°) e v07 (52°), o modo overlay dá 0% corrigindo — a força
  segue a trava geral, como o warp. O plano B cobre esses casos nos
  modos warp/geometric, mas o modo overlay em si não tem esse
  comportamento. Decisão registrada: manter a trava (o AICONTACT tem
  o mesmo limite — virar demais arruína o efeito); mudar isso seria
  desenhar um olho olhando para a câmera numa cabeça virada de lado.
- **v01 sem detecção nesta corrida (0.0%).** A detecção do MediaPipe
  varia entre execuções (já documentado na v0.4: v03 8%→44%). Sem rosto,
  nada é medido — não é falha do overlay.
- **Em luz fraca com íris escura (v06), o overlay fica discreto demais.**
  A íris desenhada mantém a cor real (escura) e o efeito é pequeno
  (1.62 de diferença). O slider claro compensa em parte (+2.49 de
  luminância).
- **E7 (teste ao vivo no PC do Tony) continua pendente** — não
  executável aqui (regra A16). É o único item que falta para fechar
  a v0.5, como era na v0.4.

## Comparação teste-02 (overlay) vs teste-01 (warp, v0.4)

| Ponto | teste-01 (warp v0.4) | teste-02 (overlay v0.5) |
|---|---|---|
| Total por quadro (frontais) | 15–20 ms | 10–19 ms |
| Corrigindo (frontais) | 86–100% | 70–83% (com pausas de propósito) |
| Perfil de lado | 0% (warp não aplica) | 0% no modo, mas plano B desenha (414–586x) |
| Recorte | warp deforma os pixels | redesenha com os pixels reais |
| Transição | curva em S (E6) | curva em S + pausas de contato |
| Brilho por camada | não tinha | sliders + auto (medido) |

## Arquivos

- `programa/contato_visual.py` v0.5 (py_compile OK; `--help` OK).
- `testar_teste02.py` — harness dos 4 modos nos mesmos quadros.
- `indicadores/resultados_teste02.json` — números completos por vídeo.
- `quadros/` — antes/depois por vídeo (antes, warp, geometric, overlay,
  overlay_claro, lado_a_lado).

## Pedidos para a pesquisa (não bloqueiam)

- A34 — o limite de ângulo da cabeça do AICONTACT em graus (para
  comparar com a nossa trava de 20°/35°).
- A32 — tamanho de cada modelo MediaPipe no pacote deles (para comparar
  com o nosso face_landmarker.task).
- A31 — onde vive o nome "FaceStream Virtual Camera" (para o nosso
  caminho de câmera virtual, se um dia trocar o OBS).
