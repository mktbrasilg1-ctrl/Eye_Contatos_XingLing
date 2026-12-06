# RELATÓRIO TESTE-10 — v1.0 (R-C7)

Contato Visual 1.0, teste-02, medido nos 7 vídeos em 2026-12-05.
Base: Rodadas A1–A5 do AICONTACT + §5 do RELATORIO_TESTE09.md ("ONDE O
DELE AINDA É MELHOR") + auditoria de parâmetros
(PARAMETROS_VERIFICADOS.md, 72 parâmetros).

Ambiente (EQUIVALENCIA_AMBIENTE.md — o .venv pinado, o que o Tony
instala): `.../projeto-contato-visual/.venv/bin/python`, Python 3.12.3,
mediapipe 0.10.32, opencv 5.1.0, onnxruntime 1.32.0, numpy 2.5.5,
pyvirtualcam 0.15.0. Todas as medições desta versão rodam nele; o
harness registra `"ambiente"` em todo JSON.

## 0. O que foi feito (os 24 itens)

13 da §5 do RELATORIO_TESTE09.md + 11 da auditoria de parâmetros.
Os 2 da certificação já estavam resolvidos antes (EQUIVALENCIA_AMBIENTE.md
+ sincronização da documentação).

### Auditoria de parâmetros (11 itens)

| Item | O que era | O que ficou | Veredicto |
|---|---|---|---|
| Brilhos padrão (A68) | iris/pupila 1,0 | iris 0,5 / esclera 1,0 / pupila 0,5 | ADOTADO, medido (§1) |
| Lente padrão (A68) | "real" | "marrom" (LENS_NUMBER 1) | ADOTADO, medido (§1) |
| Olho aberto (A43) | razão 0,18/0,10 | razão mantida | NÃO ADOTADO (§2, E-V10-1) |
| straightFace 10° (A41) | faltava | regra implementada | ADOTADO (§3) |
| Centragem em 3 (A41) | (terco−9) | cru, como o dele ao vivo | NÃO ADOTADO (§3, E-V10-7) |
| Delineador/sombra (A12) | faltavam | 2 camadas novas | ADOTADO (§3) |
| Luz (A38) | ponderada, 1×, sem limite | simples, 1×/s, some após 5 s | ADOTADO (§4) |
| Filtro "Alta" 4 MP (A46) | 2560×1440 rotulado 4 MP | rótulo 3,7 MP | ADOTADO (§6) |
| Gravação 1920×990 (A61) | resolução de trabalho | opção `gravacao_1920` | ADOTADO como opção (§6) |
| Atalhos (A44/A52) | Q/D/B/E | X/A/S/Esc (+ D/B antigos) | ADOTADO (§6) |
| Embalagem dos modelos (A32) | 1 bundle | 1 bundle mantido | NÃO ADOTADO (§6) |

### §5 do RELATORIO_TESTE09.md (13 itens)

| Item | Veredicto |
|---|---|
| p90: detectar a cada 3 quadros (pular=2) | MEDIDO, NÃO ADOTADO (§5) — p90 não cai, custa até 2,5 pp |
| p90: custo do resize sozinho | MEDIDO (E-V10-2, §5) — resize barato, LINEAR para 480×270 |
| p90: 3 corridas no PC do Tony | E7 — NÃO EXECUTÁVEL AQUI (A16) |
| Overlay: íris × 0,35 | NÃO ADOTADO (§3, E-V10-8) — fator 0,35 não muda corrigindo nem diff_olho; fica o 0,25 dele |
| Overlay: métrica de naturalidade | DEFINIDA v1 (§3, E-V10-6) — desloc_rel + borda; teto 0,35 confirmado |
| Overlay: claro no máximo em v06 | MEDIDO (§4, E-V10-10) — sem mudança de código (slider manual + claro automático) |
| Perfil: detecção em dois passos | NÃO ADOTADO (E-V10-5, §5) |
| Perfil: overlay em perfil a 0,7 | NÃO ADOTADO (§5, E-V10-9) — check visual: glint flutuando no olho de perfil |
| Luz fraca: claro automático | ADOTADO (§4) — além dele, registrado |
| Luz fraca: claro no máximo em v06 | MEDIDO (§4, E-V10-10) |
| Luz fraca: reforço contorno/pupila | ADOTADO (§4) |
| Resolução: ms a 1280×720 e 1920×1080 | MEDIDO (E-V10-4, §6) — 720p OK, 1080p estoura em luz fraca |
| Câmera virtual própria | PESQUISA (§6, PESQUISA_CAMERA_VIRTUAL.md) — [N] v1.1 |

## 1. Antes/depois — corrigindo % (v0.9 pinada → v1.0)

300 quadros por vídeo, `.venv` pinado (mediapipe 0.10.32).
Detecção idêntica à v0.9 pinada nos 7 vídeos
(0,0 / 100 / 37,3 / 100 / 96,0 / 99,3 / 65,7).

| vídeo | warp v0.9 → v1.0 | overlay v0.9 → v1.0 | overlay diff_olho v0.9 → v1.0 | overlay lum v1.0 |
|---|---|---|---|---|
| v01 | 0% → 0% | 0% → 0% | 0 → 0 | — |
| v02 | 100% → 100% | 67,3% → 67,3% | 1,50 → 1,99 | 71,9 → 72,4 (+0,5) |
| v03 | 0% → 0% | 0% → 0% | 2,90 → 2,90 | 77,3 → 80,2 |
| v04 | 95,3% → 95,3% | 82,3% → 82,3% | 1,16 → 2,15 | 86,9 → 87,2 (+0,3) |
| v05 | 90,6% → 90,6% | 67,2% → 67,2% | 2,22 → 2,40 | 65,9 → 66,6 (+0,7) |
| v06 | 86,7% → 86,7% | 54,0% → 54,0% | 2,55 → 3,26 | 59,7 → 61,3 (+1,6) |
| v07 | 0% → 0% | 0% → 0% | 0,15 → 0,15 | 72,3 → 72,4 |

**Nada piorou no caminho principal.** Corrigindo % idêntico em
todos os vídeos e modos (warp, geometric e overlay). O overlay ficou
mais forte: diff_olho subiu em todos os frontais (v02 +33%, v04 +85%,
v06 +28%) — delineador + sombra + claro automático + lente marrom —
e se aproximou do warp (v02 warp 3,71 vs overlay 1,99; v06 warp 4,63
vs overlay 3,26), sem perder a sutileza (continua abaixo do warp,
como o dele). Plano B idêntico (v03 414×, v07 576×, v06 80×,
v05 56×, v04 20×). Contadores novos: `vezes_cabeca_reta` (v02 396×,
v04 326×, v05 206×, v06 312× em 600 chamadas — 2 olhos × 300 quadros),
`vezes_claro_auto` (v02 396×, v04 430×, v06 312×), `vezes_overlay_perfil`
0× em todos (padrão False, §5).

## 2. Tempo — todos os modos (no harness)

ms/quadro total (detecção + correção), 300 quadros, `.venv` pinado:

| vídeo | warp v0.9 → v1.0 | geometric v1.0 | overlay v0.9 → v1.0 |
|---|---|---|---|
| v01 | 10,3 → 9,9 | 9,9 | 10,3 → 9,9 |
| v02 | 11,6 → 12,6 | 10,5 | 10,1 → 11,9 |
| v03 | 10,1 → 10,7 | 10,5 | 9,0 → 9,4 |
| v04 | 11,9 → 12,5 | 10,0 | 10,5 → 12,0 |
| v05 | 10,5 → 11,5 | 9,2 | 8,9 → 10,4 |
| v06 | 13,8 → 14,7 | 12,0 | 12,5 → 14,4 |
| v07 | 11,7 → 12,4 | 12,1 | 8,1 → 7,8 |

Todos os modos **7,8–14,7 ms/quadro no harness — abaixo de 33 ms
com folga**. O custo novo (delineador + sombra + claro automático)
é +1–2 ms no overlay e no warp (v06 overlay 12,5 → 14,4; v02
overlay 10,1 → 11,9). Detecção p90 12,9–14,9 ms (média 5,7–9,9 ms
com pular=1 — os quadros pulados entram como 0,0).

**Fim a fim com janela** (`testar_janela.py`, X virtual, câmera =
vídeo v04, 277 quadros, 2 passadas salvas em
`resultados_janela_v10.json`): SEM janela p90 **31,40 ms**, COM
janela p90 **30,07 ms**, custo da janela +0,01 ms/quadro, média em
regime 18,75 ms. Dentro da meta de 33 ms (v0.9: 32,13–35,63 ms com
janela — a v1.0 está dentro, mesmo com o custo novo; a variação entre
corridas domina). Com pular=2: SEM 31,78 / COM 30,76 ms — sem ganho
(§5).

## 3. O overlay na v1.0 (delineador, sombra, straightFace, centragem, ×0,35)

### 3.1 Delineador + sombra (A12) — ADOTADO

Duas camadas novas no `_desenhar_overlay`, depois do glint e antes
da mistura: (6) delineador — linha escura ao longo dos 9 pontos da
pálpebra de cima, espessura r_iris×0,12, borrada, alfa 0,4, só
dentro da máscara do olho, cor BGR (30,25,20); (7) sombra — faixa
escura sob a pálpebra de cima, peso ((meio_y − yy)/ry)², alfa máx
0,25, cor BGR (40,35,30). Testes unitários 35/35 passando
(`testar_v10_testes.py`): delineador sozinho e sombra sozinha mudam
o olho no quadro sintético; o efeito no harness está em §1 (diff_olho
e lum do overlay com os novos padrões).

### 3.2 straightFace 10° (A41) — ADOTADO

Com |rolagem| < 10°, a posição da íris desenhada é a íris real — a
compensação dx/dy não se aplica (como o `ScaleAndPosition` dele).
Contador `vezes_cabeca_reta`: em 200 quadros × 2 olhos = 400
chamadas, v02 396×, v04 304×, v05 206×, v06 310× — ou seja, na maior
parte dos quadros frontais a compensação nem entra (o que explica por
que a centragem abaixo quase não muda nada).

### 3.3 Métrica de naturalidade v1 (E-V10-6) — DEFINIDA

(a) `desloc_rel` = |deslocamento aplicado| / largura do olho, contra
o teto 0,35; (b) `borda` = |saída − original| médio na coroa
r_iris×1,0–1,3 ao redor do disco desenhado. Números da v1.0
(`resultados_v10_naturalidade.json`, re-medido depois da correção
abaixo):

| vídeo | desloc_rel médio / p90 / max | borda média / p90 |
|---|---|---|
| v02 | 0,042 / 0,092 / 0,110 | 1,98 / 2,96 |
| v04 | 0,074 / 0,171 / 0,242 | 3,08 / 5,83 |
| v05 | 0,173 / 0,350 / 0,350 | 3,15 / 5,90 |
| v06 | 0,082 / 0,158 / 0,245 | 3,05 / 6,11 |
| v01/v03/v07 | 0 / 0 / 0 | 0 / 0 |

**Bug achado e corrigido no caminho:** o teto 0,35 do deslocamento
TOTAL (E-V10-6) não segurava o max em v05 (0,486 na primeira medição).
A causa não era o teto — era a métrica lendo `desloc_ultimo` velho
nos quadros em que o olho não desenhava (força < 0,05, pausa/piscada).
Correção no programa: `_desenhar_overlay` zera `desloc_ultimo[i]`
no início de cada chamada; depois da correção o max é exatamente
0,35 em v05 (p90 também 0,35) e ≤ 0,35 em todos os vídeos. O teto
total funciona.

### 3.4 Centragem A41 (E-V10-7) — NÃO ADOTADO (fica o cru)

Centrado (dy = −(terço−9)×0,25) × cru (dy = −terço×0,25), 200 quadros
× 4 vídeos frontais, modo overlay. Corrigindo % idêntico nos 4
(100 / 93,5 / 100 / 79,9). diff_olho idêntico, exceto v05 (2,96
centrado vs 2,84 cru). desloc_rel: v04 0,057 vs 0,063; v05 0,176 vs
0,188 — centrado um pouco menor; borda mista (v05 média 3,56 vs
2,97, p90 7,32 vs 5,76; v04 2,70 vs 2,88). Sem diferença clara —
e o caminho AO VIVO dele aplica cru (o −3 só existe no caminho de
vídeo). **Padrão da v1.0: `deslocamento_centrado = False`** (cru,
como o dele ao vivo). Arquivo: `resultados_v10_centragem.json`.

### 3.5 Fator da compensação ×0,35 (E-V10-8) — NÃO ADOTADO (fica 0,25)

Fator 0,25 (o dele) × 0,35, 200 quadros × 4 vídeos frontais.
Corrigindo % idêntico (100 / 93,5 / 100 / 79,9). diff_olho idêntico
(v04 2,61 vs 2,60; v05 2,84 vs 2,83). desloc_rel sobe um pouco
(v04 0,063→0,074; v05 0,188→0,196; p90 v04 0,132→0,196) — a íris
mexe mais, mas sem mudar o efeito medido; borda praticamente igual
(v04 2,88→2,81; v05 2,97→3,00). Sem benefício medido — fica o
**0,25 dele** (`overlay_desloc_fator = 0,25`).
Arquivo: `resultados_v10_desloc.json`.

### 3.6 Olho aberto dele (E-V10-1) — NÃO ADOTADO (registrado aqui)

A métrica dele (V_4 = Quaternion.Angle − 80, fecha > 90° / reabre
< 85°, landmarks 190/133/159) diz "fechado" em 8,7% (v04) e 11,6%
(v03) dos quadros com o olho claramente aberto (razão 0,6–0,84), e
diz "aberto" durante piscadas reais (v07, V_4 médio −22,9 quando a
nossa razão < 0,10). A variante relativa à cabeça não corrige (falso
fechado 12,5% v03, 5,1% v04, 5,6% v05) — o erro vem do jitter dos
landmarks no segmento curto 159−133, não da rolagem. Adotar faria o
overlay sumir 9–12% do tempo sem motivo. Mantemos a nossa razão
(abre ≥ 0,18 / fecha ≤ 0,10). Arquivo: `resultados_v10_olho_aberto.json`.

## 4. Luz (fórmula, frequência, claro automático, claro no máximo)

### 4.1 Fórmula e frequência (A38, E-V10-3) — ADOTADO

A fórmula dele é a média simples (r+g+b)/3 sobre todos os pixels;
a nossa era a luminância ponderada. Medido nos 7 vídeos: as duas
dão praticamente o mesmo valor (diferenças ≤ 0,006) e o mesmo aviso
(v01/v02/v04/v06/v07 100% dos quadros < 0,5; v03 15%; v05 0%).
Reavaliar 1×/s nos 5 s iniciais também não muda nada nestes vídeos
(v03: 0,506/0,506/0,51/0,507/0,5 — sem aviso; v02 ~0,43 — aviso).
A mudança é um não-operação nos números — adotada mesmo assim, porque
é a fórmula dele. A única diferença visível é o aviso sumir depois
dos 5 s (antes ficava sem limite). `luz_media` e `luz_avaliacoes`
registrados no estado.

### 4.2 Claro automático em luz fraca (§5.4) — ADOTADO

Quando `aviso_luz_baixa` liga, o overlay usa o preset claro
(íris 1,5 / esclera 0,7 / pupila 0,6) automaticamente; contador
`vezes_claro_auto` (v02 396×, v04 430×, v06 312×). **Isto vai além
dele — ele só avisa (A2) — registrado como diferença de decisão,
não fingido que é igual.** Em v06 o overlay padrão v1.0 já é o claro
automático: diff 3,21 ≈ preset claro 3,17 (E-V10-10).

### 4.3 Reforço de contorno/pupila em luz fraca (§5.4) — ADOTADO

Com luz fraca: aro ×0,7 (em vez de ×0,85) e pupila
(0,30 + 0,70×b_pupila) em vez de (0,45 + 0,55×b_pupila). Medido
junto com o claro automático em v06: diff_olho 2,55 (v0.9) → 3,26
(v1.0), lum +1,16 → +1,6.

### 4.4 Claro no máximo em v06 (E-V10-10) — MEDIDO, sem mudança de código

Padrão v1.0 × preset claro (1,5/0,7/0,6) × tudo 1,5, em v06 e v02
(200 quadros, modo overlay):

| variante | v06 diff / lum | v02 diff / lum | borda v04 / v05 |
|---|---|---|---|
| padrão v1.0 | 3,21 / +1,66 | 1,98 / +0,47 | 3,08 / 3,15 |
| claro preset | 3,17 / +1,81 | 1,94 / +0,66 | 3,01 / 2,99 |
| tudo 1,5 | 3,44 / +2,40 | 2,33 / +1,36 | 3,65 / 3,90 |

O máximo ajuda um pouco em v06 (lum +2,40, diff 3,44) mas não alcança
o warp (diff 4,51) e piora a borda nos vídeos claros (v04 3,08→3,65;
v05 3,15→3,90). O máximo já existe como slider manual (tudo em 1,5)
e o claro automático já cobre a luz fraca — **nenhuma mudança de
código**. Arquivo: `resultados_v10_claro_max.json`.

## 5. p90 e perfil (pular=2, dois passos, confiança, overlay em perfil)

### 5.1 Detectar a cada 3 quadros (pular=2) — MEDIDO, NÃO ADOTADO

`testar_teste02.py --pular 2` (300 quadros, 7 vídeos,
`resultados_teste10_pular2.json`): corrigindo cai pouco — v04 warp
95,3% → 92,8% (−2,5 pp) e overlay 82,3% → 79,8% (−2,5 pp); v05
−0,3/−1,6 pp; v06 −1,0/−1,0 pp; v02 sem mudança. ms total médio cai
~1–2 ms (v02 warp 11,6 → 10,0; v06 warp 13,8 → 11,9). **Mas o p90
fim a fim não cai** (`testar_janela.py --pular 2`,
`resultados_janela_v10_pular2.json`): SEM janela 31,78 ms / COM
30,76 ms, contra 31,40 / 30,07 ms com pular=1 — dentro da variação
entre corridas. O p90 é dado pelos quadros de detecção (~14 ms) e
eles continuam existindo (1 em cada 3 em vez de 1 em cada 2). Custa
até 2,5 pp de correção sem ganhar p90: **fica pular=1** (padrão).

### 5.2 Custo do resize sozinho (E-V10-2) — MEDIDO

640×480→320×240 AREA 0,19 ms / LINEAR 0,125 ms (p90 ~0,14);
→480×270 AREA 1,95 ms / LINEAR 0,40 ms; 1280×720→640×360 AREA 0,43 /
LINEAR 0,50 ms. O resize é BARATO — não é ele que comeu o ganho do
quadro reduzido na v0.9 (o custo do detector é quase todo fixo).
Usar LINEAR para 480×270 (AREA é 5× mais lento ali). Arquivo:
`resultados_v10_resize.json`.

### 5.3 Detecção em dois passos e confiança (E-V10-5) — NÃO ADOTADO

Confiança 0,5→0,3→0,2 não ajuda o perfil (v03 5,3%→3,0%→2,0%;
v07 26,0%→22,0%→20,0%; frontal sem mudança) — fica 0,5. Dois passos
(0,5× detectar → ROI em resolução cheia): passo 1 v03 0,7% / v07
23,3% (o 0,5× já perde rostos de perfil contra 5,3%/26,0% em
resolução cheia); passo 2 v03 0,3% / v07 0,3% (o recorte apertado
mata o landmarker — ele precisa de contexto), v06 99,0%→90,3%;
custo ~24 ms (12+12, o dobro). O problema do perfil é o detector
em si, não a estrutura do pipeline. Ressalva: este experimento
detectou em TODOS os quadros com um Rosto novo por nível, enquanto
o harness detecta a cada 2 quadros com um Rosto só — v03 aqui 5,3%
contra 37,3% no harness; a detecção do MediaPipe varia muito entre
corridas (já documentado: v03 8%→44%). Arquivo:
`resultados_v10_deteccao.json`.

### 5.4 Overlay em perfil a 0,7 (E-V10-9) — NÃO ADOTADO

Com `overlay_perfil=True`, o overlay desenha em perfil: 400× em v03
e 378× em v07 (300 quadros); diff_olho v03 2,90→3,59 e v07
0,15→1,37; corrigindo continua 0% (a força é zero com a cabeça
travada — o desenho não conta como "corrigindo"); custo +1–2,4 ms
(v03 9,3→10,5; v07 8,0→10,4). **Check visual decidiu:** no zoom do
quadro q0 de v03, o overlay desenha um ponto branco de glint
flutuando sobre o olho fechado/para baixo de uma cabeça virada de
lado — desenhar um olho olhando para a câmera numa cabeça de lado
está errado (critério da v0.5, mantido). Em v07 o quadro q0 não
desenhou em nenhuma variante. **Fica `overlay_perfil = False`.**
Nota de coerência: o plano B nos modos warp/geometric continua
desenhando o overlay a 0,7 em perfil (414×/576×) — decisão da v0.5,
mantida; no modo overlay, que É o produto, a trava fica. Arquivo:
`resultados_v10_perfil.json`; PNGs em `quadros_v10_ab_perfil_on/` e
`quadros_v10_ab_perfil_off/`.

## 6. Resolução, gravação, atalhos, modelos (A46/A61/A44/A32 + E-V10-4)

### 6.1 ms a 1280×720 e 1920×1080 (E-V10-4) — MEDIDO

100 quadros por vídeo, pular=1, v02/v04/v06:

| resolução | vídeo | detecção p90 | correção warp / overlay | total warp / overlay |
|---|---|---|---|---|
| 1280×720 | v02 | 14,39 ms | 9,16 / 8,19 ms | 17,02 / 16,05 ms |
| 1280×720 | v04 | 12,94 ms | 6,52 / 6,63 ms | 13,65 / 13,76 ms |
| 1280×720 | v06 | 13,36 ms | 15,27 / 13,61 ms | 21,91 / 20,25 ms |
| 1920×1080 | v02 | 13,94 ms | 12,11 / 12,41 ms | 20,16 / 20,46 ms |
| 1920×1080 | v04 | 13,78 ms | 9,76 / 10,89 ms | 17,58 / 18,71 ms |
| 1920×1080 | v06 | 13,86 ms | 29,02 / 27,43 ms | **35,88 / 34,29 ms** |

A detecção p90 é PLANA com a resolução (~13–14 ms — o detector
reduz internamente). A correção cresce: 720p dentro da meta
(13,7–21,9 ms); **1080p estoura em luz fraca (v06 35,9 ms warp /
34,3 ms overlay)**. Uma resolução de trabalho de 4 MP seria pior.
Isto sustenta a correção do rótulo "Alta" (§6.2). Arquivo:
`resultados_v10_resolucao.json`.

### 6.2 Filtro "Alta" 4 MP (A46) — ADOTADO

A nossa "Alta" é 2560×1440 = 3,69 MP, não 4 MP — e o rótulo dizia
4 MP. Rótulo corrigido para "Alta — 3,7 MP (2560x1440)" na janela,
no `--help`, no PADRAO e no comentário de RESOLUCOES. Um 4 MP de
verdade (2560×1600) não é resolução padrão de webcam, e o
processamento a 1920×1080 já passa de 33 ms em luz fraca (§6.1).

### 6.3 Gravação 1920×990 (A61) — ADOTADO como opção

`GravadorSessao(pasta, tamanho_saida=(1920, 990))`: aumenta com
letterbox (640×480 → 1320×990 centrado em 1920×990 preto, sem
distorção); o custo do resize entra no `ms_gravar` medido. No
harness: ffmpeg_1920 120/120 quadros, 0 descartes, gravar 4,12 ms
média (p90 5,18, max 53,86), final 4.867.803 B, h264+aac, 4,0 s,
1920×990, intermediários apagados. `main()` passa (1920, 990) quando
`cfg["gravacao_1920"]`. **Padrão False** (o aumento não acrescenta
detalhe — só tamanho de arquivo). O teste unitário confirma
1920×990 no final (7,94 ms médio no sintético).

### 6.4 Atalhos (A44/A52) — ADOTADO

X = tela dividida (o x dele; D continua como atalho); A = brilho
automático (o a dele; B continua); S = trazer a janela de
configurações para frente (novo `JanelaControle.mostrar()` com
`lift`/`focus_force`); Esc fecha (27, já existia; Q continua).
Apagar calibração mudou de X para **K**. Texto de ajuda atualizado.
Testes unitários 35/35.

### 6.5 Embalagem dos modelos (A32) — NÃO ADOTADO (investigação)

`face_landmarker.task` é um Zip com: `face_detector.tflite` 229.746 B
(detector de curto alcance — o mesmo componente dele, 222.634 B, com
diferença de versão), `face_landmarks_detector.tflite` 2.553.590 B
(mesh+íris num só modelo), `face_blendshapes.tflite` 955.312 B
(não usado por nós) e metadados (total 3.758.596 B). O nosso bundle
JÁ contém o detector separado dele; separar só reembalaria os mesmos
bytes — nenhuma vantagem. Registrada a decisão, sem mudança de código.

## 7. Onde o dele ainda é melhor que o nosso (atualizado)

### 7.1 p90 fim a fim — MELHOROU, ainda no limite

- **Dele:** 30 fps lisos (gravação 1920×990 @30, log do desenvolvedor,
  A1). ms/quadro dele DESCONHECIDO (não está no pacote).
- **Nosso (v1.0, `testar_janela.py`, v04, 277 quadros):** p90 com
  janela **30,07 ms** (sem janela 31,40 ms); com pular=2: 30,76 /
  31,78 ms. v0.9 era 32,13–35,63 ms com janela. Estamos dentro da
  meta, mas no limite — e a variação entre corridas (±2 ms) é maior
  que qualquer ganho desta versão. O p90 é dominado pela detecção
  (~14 ms/quadro a 960×540). [N] v1.1: medir o p90 no PC do Tony
  (E7) — o número que vale é no hardware dele; investigar o que
  domina os quadros de detecção no nosso lado (o resize é barato,
  E-V10-2 — o custo está dentro do detector).

### 7.2 Overlay mais sutil que o warp — MELHOROU, ainda abaixo

- **Dele:** o overlay É o produto; o site admite que 80% não notam.
- **Nosso (v1.0, diff_olho):** v02 overlay 1,99 vs warp 3,71; v04
  2,15 vs 2,80; v06 3,26 vs 4,63. O overlay agora muda o olho
  ~54–77% do que o warp muda (v0.9: ~40–55%). O claro no máximo
  chega a 3,44 em v06 (lum +2,40, acima do warp +1,61) mas piora a
  borda nos vídeos claros. [N] v1.1: naturalidade v2 — a métrica v1
  existe (desloc_rel + borda), mas ainda não há um número de
  "estranho" validado contra olhar humano; medir o overlay com a
  íris ×0,35 NO OLHAR (não na compensação) — o deslocamento do olhar
  em si ainda não foi testado maior.

### 7.3 Detecção 0% nos vídeos de perfil — SEM MUDANÇA

- **Dele:** também tem o limite (sweet spot; rolagem ±20°), mas usa
  3 modelos separados (3.975.097 B).
- **Nosso:** detecção v01 0,0%, v03 37,3%, v07 65,7%; corrigindo 0%
  nos três. Confiança menor e dois passos NÃO recuperam o rosto
  (E-V10-5). O overlay em perfil foi medido e rejeitado pelo visual
  (E-V10-9). [N] v1.1: o plano B no warp cobre o perfil (414×/576×),
  mas o overlay em perfil continua sem solução — o que falta é um
  detector que ache rosto de perfil, não um ajuste nosso.

### 7.4 Overlay fraco em luz fraca — MELHOROU

- **Dele:** só avisa (autoBrightness); número de luminância dele em
  luz fraca DESCONHECIDO.
- **Nosso (v06):** overlay diff 2,55 (v0.9) → 3,26 (v1.0), lum
  +1,16 → +1,6; com tudo em 1,5: diff 3,44, lum +2,40. O claro
  automático (que ele NÃO faz) já cobre o caso. [N] v1.1: nada
  urgente — o gap agora é pequeno (diff 3,26 vs warp 4,63).

### 7.5 Resolução real e câmera virtual — PARCIAL

- **Dele:** filtros 2/3/4 MP no produto + UnityCam embutida.
- **Nosso:** 720p em tempo real OK (13,7–21,9 ms); 1080p estoura em
  luz fraca (35,9 ms); câmera virtual depende do OBS. [N] v1.1:
  câmera virtual própria (PESQUISA_CAMERA_VIRTUAL.md — UnityCapture,
  MIT, compilar com CLSID/nome próprios, testar com pyvirtualcam,
  validar no PC do Tony); medir ms/quadro a 1280×720 no PC do Tony.

## 8. Bugs achados no caminho (corrigidos)

1. **UnboundLocalError `c` em `corrigir()`** — `cabeca_travada` usava
   `c.get(...)` antes de `c = self.cfg` ser atribuído. Corrigido para
   `self.cfg.get(...)`. Achado pelo smoke test de 30 quadros.
2. **`desloc_ultimo` velho na métrica de naturalidade** — quando o
   olho não desenhava no quadro (força < 0,05), a métrica lia o
   valor do quadro anterior e o max de v05 saía 0,486, acima do teto
   0,35. Corrigido: `_desenhar_overlay` zera `desloc_ultimo[i]` no
   início de cada chamada; max agora é exatamente 0,35 (§3.3).
3. **Interpretação errada do item "íris ×0,35"** — implementado
   primeiro como multiplicador do deslocamento do olhar; a §5.2 do
   relatório v0.9 diz "ângulo × 0,35 em vez de × 0,25" — é o fator
   da COMPENSAÇÃO de rolagem. Corrigido antes da corrida do harness
   (`overlay_desloc_fator` agora multiplica dx/dy, padrão 0,25).
4. **Testes unitários (arquivo de teste, não o programa):** o rosto
   sintético disparava a oclusão (quadro cinza = "pele" + íris
   pequena) e os arcos de contorno/pálpebras sobrescreviam os
   landmarks dos olhos (lado da cabeça −180°); o fade começa em 0,
   então um só quadro não mostra o overlay. Corrigido no teste:
   oclusão desligada, arcos antes dos landmarks explícitos,
   helper `_rodar` com 15 quadros a 30 fps. 35/35 passando.

## 9. O que ficou faltando

- **E7 — teste ao vivo no PC do Tony** (único item que fecha v0.4
  até v1.0; não executável aqui, A16): Windows 10/11, webcam real,
  OBS Virtual Camera. Medir: p90 fim a fim com janela (3 corridas),
  ms a 1280×720, compatibilidade da câmera virtual.
- **[N] v1.1 (para R-C8):**
  - Câmera virtual própria no Windows (PESQUISA_CAMERA_VIRTUAL.md):
    compilar o UnityCapture com CLSID/nome próprios, testar com
    pyvirtualcam, empacotar com `regsvr32` elevado, validar no PC
    do Tony.
  - p90 no PC do Tony (E7) + o que domina os quadros de detecção.
  - Naturalidade v2: validar desloc_rel/borda contra olhar humano;
    testar o deslocamento do OLHAR maior no overlay (não só a
    compensação).
  - Detector de perfil: o que falta para achar rosto de perfil
    (v01 0%, v03 37,3%) — investigação, não ajuste.
  - Claro automático: avaliar se o "ir além dele" continua valendo
    no teste ao vivo (no PC do Tony, com luz real).
  - Gravação 1920: medir o custo fim a fim no PC do Tony antes de
    ligar por padrão (aqui: 4,12 ms/quadro médio, max 53,86 ms).
- Nada foi apagado, nada copiado dele, nada pago, nada ao GitHub.
  NÃO FEITO (como ordenado): painel de debug `ModalButton`, IAP,
  PayPal/conta/trial.

## 10. Arquivos

- `programa/contato_visual.py` v1.0 (+ backup `contato_visual_v10.py`, md5 e110ed56...)
- `programa/janela_controle.py` (rótulo Alta 3,7 MP; `mostrar()`; + backup `janela_controle_v10.py`)
- `testar_teste02.py` (harness v1.0: saída v10, base v0.9 pinada, `--cfg`; + backup `testar_teste02_v10.py`)
- `testar_v10.py` (experimentos E-V10-1 a E-V10-10)
- `testar_v10_testes.py` (testes unitários v1.0 — 35/35 passando)
- `testar_janela.py` (p90 fim a fim, agora com `--pular`)
- `indicadores/resultados_teste10.json` + `quadros_v10/` (126 PNGs)
- `indicadores/resultados_teste10_pular2.json` + `quadros_v10_pular2/` (126 PNGs)
- `indicadores/resultados_v10_*.json` (experimentos: olho_aberto, resize, luz, resolucao, deteccao, naturalidade, centragem, desloc, perfil, claro_max)
- `indicadores/resultados_v10_testes.json` (35/35)
- `indicadores/resultados_janela_v10.json` + `resultados_janela_v10_pular2.json` (p90 com/sem janela)
- `indicadores/PESQUISA_CAMERA_VIRTUAL.md` (agente de pesquisa)
