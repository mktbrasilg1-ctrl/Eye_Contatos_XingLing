# Relatório teste-02 — v0.6 (Rodada de construção R-C2)

Data: 2026-12-05. O que foi feito: os 7 itens [N] da v0.6 da lista de
prioridades, todos com os números já mapeados nas Rodadas A1/A2 do
AICONTACT. Nada copiado do código, modelo ou ativos proprietários
dele — só os números e o caminho mapeados na inspeção. O nosso
continua totalmente livre, sem cartão, sem trial, sem assinatura.

Medido nos mesmos 7 vídeos, nas mesmas condições da v0.5 (passo 1,
threads 1, pular 1, máx. 300 quadros por vídeo), com o mesmo harness
(`testar_teste02.py`, agora com semente fixa 1234 para a parte
aleatória ser reproduzível no teste — no programa ao vivo a
aleatoriedade é livre, como a dele). Arquivos: `programa/contato_visual.py`
VERSAO 0.6, `indicadores/resultados_teste06.json`, `quadros_v06/`
(108 PNGs antes/depois, igual à v0.5). Backup da v0.5 em
`programa/contato_visual_v05.py` e `testar_teste02_v05.py`.

## 1. O que foi implementado (7 itens)

1. **Temporização real do contato (A39, correção C-A6)** — o ciclo
   4,0 s / 1,2 s da v0.5 virou o dele: contato 5–10 s / pausa 3–5 s,
   aleatório (`Random.Range(5, 11)` / `Random.Range(3, 6)`), só no
   modo overlay. Medido: tempo em contato 66,6–86,3% (esperado
   ~65%: 7,5/(7,5+4)); 1 troca por vídeo numa janela de 12 s, como
   esperado para durações de 5–10 s.
2. **Dilatação da pupila (A37)** — a pupila "respira" no overlay:
   escala 0,5–1,2×, passo 0,01 a cada 0,1 s, limites aleatórios
   (mín. 0,5–1,0, máx. 1,0–1,2; `dilationSpeed` 0,01). Medido:
   escala observada 0,55–1,2× em todos os vídeos com overlay
   (o mínimo 0,5 não apareceu nesta semente — o primeiro limite
   sorteado foi 0,55).
3. **Ângulo da cabeça ±20° (A34/A42)** — rolagem calculada dos
   landmarks 4/168 (Atan2), com histerese: sai de "reta" acima de
   20°, volta dentro de ±18°. Olho aberto com histerese (fecha
   quando a abertura cai a 0,10, reabre a 0,18 — equivalente aos
   90°/85° dele). Medido: rolagem média v02 5,0°, v04 10,3°,
   v05 10,7°, v06 6,0°, v03 28,8° (> 20° em 100% dos quadros),
   v07 36,9° (> 20° em 93,3%). **Atenção:** em v03/v07 a rolagem
   é inflada pela virada de lado da cabeça (o vetor 4/168 inclina
   quando a cabeça gira) — a fórmula é a mesma dele, então o
   comportamento é o mesmo; não é erro nosso.
4. **Deslocamento da íris (A41)** — `xAxisOffset = ângulo × 0,25`
   e `yAxisOffset` 8/9/11 por terço da tela (pipeline
   `ScaleAndPosition` dele), aplicado no overlay junto com os
   pixels movidos da íris. Medido: deslocamento médio no overlay
   v02 1,36/0,25 px, v04 2,3/0,23 px, v05 2,68/0,2 px,
   v06 1,31/0,18 px. (No warp/geometric o valor é calculado mas
   não aplicado — o warp já desloca pelos próprios pontos.)
5. **Máscara pelos 9 pontos da pálpebra (A47)** — polígono com os
   9 landmarks por pálpebra (listas do relatório A2), com borda
   suave (GaussianBlur), em vez da elipse da v0.5; elipse mantida
   como fallback se os pontos falharem. Medido: a quantidade de
   mudança no olho não mudou (overlay 1,11–1,54 na v0.6 vs
   0,97–1,62 na v0.5) — a máscara nova desenha a mesma área, só
   segue o formato real da pálpebra.
6. **`brilho_auto` como aviso (A38)** — o `autoBrightness` dele
   NÃO ajusta brilho, só avisa pouca luz (média (r+g+b)/3 < 0,5,
   só nos 5 s iniciais). Implementado igual: `brilho_auto` agora
   só acende o aviso "pouca luz" na tela; não clareia mais o
   overlay sozinho. Medido: aviso disparou em v02, v04, v06, v07
   (não em v03/v05).
7. **Seleção de resolução (A46)** — filtros Low 2 MP / Medium 3 MP /
   High 4 MP: `--resolucao baixa|media|alta` (1920×1080, 2048×1536,
   2560×1440) ou `resolucao` no config.json. Padrão continua 640×480
   (mais leve no Xeon); o seletor é opt-in. Verificado na linha de
   comando: `media` abre 2048×1536, `alta` 2560×1440,
   `baixa` 1920×1080 (sem webcam aqui, a abertura falha depois —
   o mapeamento do argumento foi conferido no log).

## 2. Antes/depois — v0.5 vs v0.6 (mesmos vídeos, mesmas condições)

Detecção idêntica nas duas versões (v01 0%, v02 100%, v03 37,3%,
v04 100%, v05 96%, v06 99,3%, v07 65,7%).

| Vídeo | warp corrigindo v0.5 → v0.6 | warp ms v0.5 → v0.6 | overlay corrigindo v0.5 → v0.6 | overlay ms v0.5 → v0.6 | plano B (warp) v0.5 → v0.6 |
|---|---|---|---|---|---|
| v01 | 0% → 0% | 9,1 → 9,4 | 0% → 0% | 9,1 → 9,4 | 0 → 0 |
| v02 | 100% → 100% | 11,4 → 11,7 | 81% → 67,3% | 10,2 → 9,9 | 0 → 0 |
| v03 | 0% → 0% | 10,5 → 9,4 | 0% → 0% | 10,5 → 8,4 | 414 → 414 |
| v04 | 95,3% → 95,3% | 13,4 → 11,9 | 83% → 82,3% | 11,8 → 10,2 | 22 → 22 |
| v05 | 90,6% → 90,6% | 12,9 → 10,4 | 71,6% → 67,2% | 10,7 → 8,8 | 56 → 56 |
| v06 | 86% → 86% | 17,1 → 13,6 | 70,3% → 53,3% | 18,6 → 12,9 | 84 → 84 |
| v07 | 0% → 0% | 17,4 → 10,7 | 0% → 0% | 17,4 → 7,3 | 586 → 576 |

- **Tempo por quadro: todos os modos 7,3–13,6 ms — meta < 33 ms
  cumprida com folga em todos os vídeos.**
- **Warp/geometric: corrigindo IDÊNTICO à v0.5 em todos os 7
  vídeos.** Nada piorou no caminho principal.
- **Overlay corrigindo menor (81→67,3% no v02; 70,3→53,3% no v06):
  de propósito** — é a temporização aleatória nova (tempo em contato
  66,6–86,3% vs 79,6–86,6% da v0.5). O overlay só desenha durante o
  contato, como o dele; o warp continua corrigindo sempre.
- **Plano B: idêntico, exceto v07 (586→576)** — 10 acionamentos a
  menos: a histerese do olho aberto agora impede o plano B de
  disparar numa piscada. Melhoria pequena, sem custo.

## 3. O que foi REVERTIDO (regra: o que piorar, reverte)

**Trava dura de rolagem.** Na primeira medição da v0.6, a rolagem
> 20° zerava a correção (trava_geral = 0). Resultado: v04 caiu de
95,3% para 84,5% corrigindo e o plano B saltou de 22 para 80
acionamentos — 10,8 pontos perdidos sem benefício. O programa dele
NÃO desliga o efeito com a cabeça inclinada: ele COMPENSA
(deslocamento da íris, item 4) e só avisa. A trava foi removida do
código (comentário explicando a decisão em `corrigir()`); a rolagem
continua medida, com histerese, alimenta a compensação e o aviso
"cabeca inclinada" no estado. Depois da reversão, v04 voltou a
95,3% e o plano B a 22x — medido de novo nos 7 vídeos.

## 4. Custo honesto da mudança do `brilho_auto` (item 6)

Virar o `brilho_auto` em aviso (como o dele) tirou o clareamento
automático do overlay em vídeo escuro. Ganho de luminância do olho
(antes→depois), padrão vs claro:

| Vídeo | v0.5 padrão → v0.6 padrão | v0.5 claro → v0.6 claro |
|---|---|---|
| v02 | +0,58 → −0,09 | +2,03 → +0,90 |
| v04 | +0,75 → −0,13 | +2,30 → +0,93 |
| v05 | +0,89 → +0,24 | +1,26 → +0,26 |
| v06 | +1,18 → −0,07 | +2,49 → +0,69 |

Os sliders continuam funcionando (claro > padrão em todos os
frontais: v02 +0,99, v04 +1,06, v05 +0,02, v06 +0,76), mas no v06
(luz fraca, íris escura) o overlay padrão ficou sem nenhum ganho
de luz — o aviso dispara, mas o olho não clareia sozinho. É o
comportamento dele (sliders manuais, aviso só avisa), e foi o
pedido. **Decisão para o Silvio:** se quiser o olho mais visível
em luz fraca, o auto-ajuste da v0.5 pode voltar como opção
(config `brilho_auto_ajusta`), sem tocar no aviso. Não foi feito
nesta rodada porque o pedido era copiar o comportamento dele.

## 5. Limites que continuam (iguais à v0.5)

- v01 0% de detecção nesta rodada (o MediaPipe varia entre
  execuções, já documentado).
- Overlay não desenha além da trava da cabeça (0% em v03/v07,
  cabeça 52–58° — mesmo limite do AICONTACT; o plano B cobre
  esses casos nos modos warp/geometric).
- Em luz fraca com íris escura (v06) o overlay continua sutil
  (diferença 1,27; o slider claro compensa em parte).
- A rolagem medida em v03/v07 mistura virada de lado (yaw) com
  inclinação — mesma fórmula dele, mesmo comportamento.
- A seleção de resolução maior (2–4 MP) não foi medida em tempo
  real aqui (sem webcam): no Xeon, 640×480 continua o padrão por
  ser o mais leve; resolução maior deixa o detector mais lento.
- E7 — teste ao vivo no PC do Tony — continua pendente; é o único
  item que falta para fechar v0.4, v0.5 e v0.6. Não executável
  aqui (regra A16).

## 6. Bugs encontrados no caminho (corrigidos e medidos)

1. `NameError: dist` — ao trocar a elipse pela máscara de 9 pontos,
   a variável `dist` sumiu mas ainda era usada para amostrar o
   branco do olho. Corrigido: dentro do olho = dentro da máscara
   (`mascara > 0.5`). Encontrado na primeira medição (v02), corrigido
   antes da medição final.
2. `cfg` podia ficar sem valor se `carregar_config()` falhasse dentro
   do `try` da resolução — carregamento movido para fora do `try`.

## 7. Ligação da janela de controle (R-C3, depois da medição)

Depois desta medição, o patch de `programa/COMO_LIGAR_JANELA.md`
foi aplicado no `main()` do `contato_visual.py`: a janela de
controle (`janela_controle.py`, tkinter) agora abre junto com o
programa, aplica modo/força/brilho/perfil/temporização a cada
quadro e mostra o estado (ms/quadro, contato, trocas). Verificado:
`py_compile` OK, `--help` sai 0. O pipeline de correção não foi
tocado — os números desta medição continuam valendo. Falta só a
medição fim a fim do ms/quadro com a janela aberta (precisa de X
virtual + câmera de vídeo de teste). Conhecido: com a janela
aberta, a tecla G é sobrescrita a cada quadro pelo estado da
janela — o botão da janela é o controle que vale.

## 8. Arquivos

- `programa/contato_visual.py` — VERSAO 0.6 (py_compile OK)
- `programa/contato_visual_v05.py`, `testar_teste02_v05.py` — backup da v0.5
- `testar_teste02.py` — harness v0.6 (semente 1234; novas métricas:
  rolagem, pupila mín/máx, aviso de luz, deslocamento da íris,
  trocas de olho; saída em `resultados_teste06.json` + `quadros_v06/`)
- `indicadores/resultados_teste06.json` — números completos
- `quadros_v06/` — 108 PNGs antes/depois
- `indicadores/RELATORIO_TESTE06.md` — este relatório
