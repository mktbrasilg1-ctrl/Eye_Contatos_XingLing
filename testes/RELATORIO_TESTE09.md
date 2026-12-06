# RELATÓRIO TESTE-02 v0.9 — R-C6 (2026-12-05)

Os 5 itens [N] da Rodada A5 (A72–A75) + o candidato da v0.8
(detecção em quadro reduzido para tirar o p90 do limite). Tudo
medido nos 7 vídeos, antes/depois, contra a v0.8. O que piorar,
reverte — nada piorou, nada foi revertido.

## 0. O que foi feito (os 5 itens)

1. **Tela inicial / splash (A72)** — como a dele: tela de abertura
   do programa antes da tela principal (a dele: GO 372, 2,5 s,
   depois o portão — o nosso não tem portão, só a tela de abertura).
   A janela nasce antes do carregamento do modelo (para o splash
   aparecer de verdade), mostra "Contato Visual" + versão +
   "carregando o detector...", e os 2,5 s se completam com um loop
   só de espera (sem gastar o contador de `waitKey` que o teste da
   janela usa para sair). Depois, a tela principal.
2. **Contorno do rosto (A75)** — `ToggleFilterOutline(bool)` +
   contorno do rosto, LIGADO por padrão (como no build PayPal
   dele). Oval do FaceMesh, 36 pontos (do 10, passando pelo queixo
   152, e de volta), linha verde fina desenhada na SAÍDA (prévia e
   câmera virtual — o contorno é da cena, não do efeito, então
   aparece até com o contato desligado). Tecla N + checkbox
   "Mostrar contorno do rosto (N)" na janela. Custo 0,034 ms por
   chamada (medido em 200 chamadas).
3. **Contagem regressiva 5:00 — COM O CORTE, igual ao dele (A73)**
   — decisão do Silvio (2026-12-05 ~04:11, corrigindo a A5): o
   corte vem junto, como o dele, não como opção desligada.
   `countdownTime = 300.`; visor MM:SS na tela (`"{0:00}:{1:00}"`,
   como o dele); durante a contagem o botão de estado do contato
   fica desabilitado (o dele esconde o botão); no zero,
   `CameraEyeContact(1)` = NoEyeContact — o contato forçado
   desliga (no nosso: `ligado = False`, desejo sincronizado na
   janela via `after(0, ...)`), e o visor mostra
   "00:00 — contato desligado". A contagem começa junto com a
   tela principal (como o `Setup`/`SpawnLens` dele).
4. **Indicador de baixa resolução (A74)** — liga com o filtro
   "Low" (2 MP) e desliga com "Medium"/"High", como o
   `ChooseFilterQuality` dele. No nosso: decidido nos 5 s iniciais
   (junto com o aviso de pouca luz, como a corrotina dele, que
   desliga os dois indicadores após os 5 s); aparece no estado
   (" | resolução baixa") só nesse período.
5. **Botão de estado do contato Semi/No/Full (A72/A40)** — botão
   único na janela mostrando o estado do contato (Semi=0, No=1,
   Full=2), como o `cameraEyeContactButton` dele. Ciclo do botão:
   Semi → Full → No → Semi (a ordem do ciclo é nossa — a inspeção
   mapeou os 3 estados e o que cada um faz, não a ordem do botão
   dele). Semi = ligado + temporizar (ciclo 5–10/3–5 s); Full =
   ligado, sem temporizar (contato sempre); No = desligado
   (olhar natural sempre). Estado inicial Semi, como o dele.
   Tecla E + botão na seção "Contato" da janela; o rótulo é
   derivado do desejo a cada 200 ms.

O candidato da v0.8 — **detecção em quadro reduzido** — foi
avaliado com regra pré-registrada (adotar só se detecção_reduzida
≥ detecção_inteiro − 5 pp E erro médio dos landmarks < 2,0 px E
tempo_reduzido < 0,8× tempo_inteiro): **NÃO ADOTADO** (§4).

## 1. Antes/depois — corrigindo % (idêntico à v0.8 em tudo)

| vídeo | warp v0.8 → v0.9 | overlay v0.8 → v0.9 |
|---|---|---|
| v02 | 100,0% → 100,0% | 67,3% → 67,3% |
| v03 | 0,0% → 0,0% | 0,0% → 0,0% |
| v04 | 95,3% → 95,3% | 82,3% → 82,3% |
| v05 | 90,6% → 90,6% | 67,2% → 67,2% |
| v06 | 86,0% → 86,0% | 53,3% → 53,3% |
| v07 | 0,0% → 0,0% | 0,0% → 0,0% |
| v01 | 0,0% → 0,0% | 0,0% → 0,0% |

Detecção % idêntica à v0.8 (v01 0,0; v02 100,0; v03 37,3; v04
100,0; v05 96,0; v06 99,3; v07 65,7). Plano B idêntico (v03 414x,
v07 576x, v06 84x, v05 56x, v04 22x). Nada piorou.

## 2. Tempo — todos os modos abaixo de 33 ms (no harness)

| vídeo | warp total | overlay total |
|---|---|---|
| v02 | 10,7 ms (v0.8: 11,3) | 9,5 ms (9,6) |
| v03 | 9,2 ms (9,4) | 8,2 ms (8,4) |
| v04 | 11,3 ms (11,3) | 9,3 ms (9,5) |
| v05 | 10,4 ms (10,5) | 8,5 ms (8,6) |
| v06 | 13,4 ms (13,8) | 12,1 ms (12,5) |
| v07 | 10,8 ms (10,9) | 7,4 ms (7,4) |

Todos os modos 7,3–13,4 ms/quadro (v0.8: 7,3–13,8). O p90 fim
a fim (com janela, §6) é outra história — é dominado pela
detecção, não por estes números.

## 3. As novidades, medidas

- **Contorno do rosto**: desenhado em todos os quadros com rosto
  (v02 300x, v03 207x, v04 277x, v05 299x, v06 300x, v07 299x;
  v01 0x — sem rosto, sem contorno). Teste sintético: 1506 px
  verdes desenhados, 0 px com o contorno desligado, diferença
  entre ligado/desligado só o contorno (média 0,43). Modo
  desligado também desenha (1506 px) — o contorno é da cena.
  Custo 0,034 ms por chamada.
- **Contagem 5:00**: teste com contagem de 5 s — corte aos 5,03 s
  (`tempo_corte` em [4,5; 5,6]), texto "00:05" → "00:00", o corte
  não se repete. Com 300 s, 12 s de vídeo não cortam (restante
  288 s, texto "04:48"). No harness (vídeos de ~12 s): restante
  288,0 s no fim (v02/v05/v06), 290,8–291,7 s (v03/v04, vídeos
  mais curtos), `cortou False` em todos — correto, nenhum vídeo
  tem 5 minutos.
- **Baixa resolução**: teste unitário — filtro Low → indicador
  True nos 5 s iniciais, aparece no estado, some depois dos 5 s;
  Medium → False; sem filtro → False. No harness: `baixa_res
  False` em todos os vídeos — esperado, o harness roda na
  resolução padrão (sem filtro Low); o comportamento Low foi
  provado nos testes unitários, não no harness.
- **Estados Semi/No/Full**: teste unitário — mapeamento
  (ligado, temporizar) → nome; ciclo Semi → Full → No → Semi →
  Full; corte da contagem = No. Na janela de verdade (X virtual):
  botão começa em Semi; Semi → Full (ligado, sem temporizar);
  Full → No (desligado); No → Semi (ligado + temporizar);
  checkbox do contorno muda o desejo nos dois sentidos;
  contando, o botão fica desabilitado e o visor mostra "03:20";
  cortou, o botão habilita de novo e o visor mostra
  "00:00 — contato desligado"; `desligar_contato` desmarca o
  checkbox e o desejo; tecla E (ciclar) Semi → Full.
- **Splash**: janela nasce antes do modelo, pinta com 1 `waitKey`
  e completa os 2,5 s sem gastar o contador do teste; funciona
  em 1280×720 também. No teste fim a fim (`--video`, 400 quadros
  num vídeo de ~300): 400 mostrados — o splash não come quadros.
- **Paridade (A72)**: depois da v0.9 o nosso tem 26 de 33 itens
  (6 telas + 27 recursos): 15 (antes) + 6 (v0.8) + 5 (v0.9). Os 7
  restantes são os fora/não se aplicam (4 telas de pagamento +
  logout/login + botão do site + debug) — paridade completa no
  que entra no nosso.

## 4. Detecção em quadro reduzido — tentado e NÃO adotado

Regra pré-registrada (em `testar_v09.py`, antes de medir): adotar
só se (1) detecção_reduzida ≥ detecção_inteiro − 5 pp, (2) erro
médio dos landmarks < 2,0 px, (3) tempo_reduzido < 0,8×
tempo_inteiro. Amostra: v02, v04, v06, v03, 1 quadro a cada 10,
até 30 por vídeo (118 quadros), pontos-chave 33, 133, 362, 263,
468, 473, 195, 4, 168, 152, 10, 234, 454; escala 0,5 (detectar a
320×240, landmarks já voltam na escala original porque o modelo
devolve coordenadas normalizadas).

| critério | inteiro | reduzido | passou? |
|---|---|---|---|
| detecção | 72,0% (85/118) | 71,2% (84/118) | sim (−0,8 pp) |
| erro médio dos landmarks | — | 1,75 px (máx 7,85 px) | sim (< 2,0 px) |
| tempo por detecção | 13,2 ms (2ª corrida; 15,21 ms na 1ª) | 12,03 ms (2ª; 13,55 ms na 1ª) | **não — 0,91× (0,89× na 1ª), precisa < 0,8×** |

O resize custa 1–2 ms e come quase todo o ganho: detectar num
quadro menor é mais rápido, mas não o bastante. Precisão mantida,
tempo insuficiente — **não adotado**. `detectar_reduzido`
continua `False` no padrão (o código e o teste guardam a opção
para o futuro; o harness roda com o quadro inteiro). O que foi
tentado fica registrado aqui; o próximo candidato para o p90 está
na §5.1.

## 5. ONDE O DELE AINDA É MELHOR QUE O NOSSO

Adendo do Silvio (2026-12-05 ~04:38): "vai testando, pois o dele
tá melhor que o nosso". Comparação com números — o número dele
quando mapeado nas rodadas A1–A5, o nosso número medido, e o que
falta para fechar a diferença (o que entra na lista da próxima
versão, v1.0 / R-C7, como item [N]).

### 5.1 p90 fim a fim no limite da meta — contra os 30 fps lisos dele

- **Dele:** gravação 1920×990 **@30 fps** (log de uma sessão de
  gravação na máquina do desenvolvedor, A1 §5; comando FFmpeg:
  `rawvideo rgb24 30 fps → libx264 crf 18`) — o produto entrega
  30 fps. O site promete "quase qualquer computador da última
  década" (A1). **Não há número de ms/quadro dele no pacote**
  (DESCONHECIDO como número — o que existe é a prova de entrega:
  vídeo a 30 fps; o app dele nunca rodou aqui, A16).
- **Nosso (v0.9, `testar_janela.py`, X virtual, câmera = vídeo
  v04, 277 quadros):** p90 fim a fim **com janela 32,13–35,63 ms
  em 2 corridas** (v0.8: 29,73–33,06); sem janela 31,56–32,12 ms.
  Média em regime ~19 ms. Ou seja: ~28–31 fps efetivos nos
  quadros de detecção — no limite da meta de 33 ms, ora dentro
  (32,13), ora fora (35,63). Custo da janela só +0,16–0,52
  ms/quadro — o p90 é dominado pela **detecção (~14 ms/quadro
  a 960×540)**, não pela janela e não pelas novidades da v0.9
  (contorno 0,034 ms; contagem e estados, desprezível).
- **O que falta:** tirar a detecção do caminho crítico.
  Tentado e não adotado: quadro reduzido 0,5x (§4 — 0,89–0,91×,
  precisa < 0,8×).
  - **[N] v1.0 — detectar a cada 3 quadros (`pular=2`)**: medir
    corrigindo % e frescor dos landmarks nos 7 vídeos; se não
    cair, fica (cada detecção a menos é ~14 ms a menos num
    quadro em cada 3).
  - **[N] v1.0 — custo do resize sozinho**: medir `INTER_AREA`
    vs `INTER_LINEAR` e detectar a 480×270 por outro caminho
    (o resize de 1–2 ms comeu o ganho do 0,5x — §4).
  - **[N] v1.0 — medir 3 corridas no PC do Tony (E7)**: o número
    que vale é no hardware dele (Xeon E5-2630 v3); aqui o p90
    varia 32–36 ms entre corridas no mesmo vídeo.

### 5.2 Overlay mais sutil que o warp

- **Dele:** o overlay **É** o produto dele — ele não tem warp;
  o site admite que **80% não notam** (20% notam) (A1). A
  sutileza é o ponto dele, não um defeito — o olho desenhado tem
  que passar despercebido.
- **Nosso (v0.9, `diff_olho` = mudança média no olho, `frac` =
  % de pixels do olho que mudaram):**

  | vídeo | warp diff_olho | overlay diff_olho | overlay claro |
  |---|---|---|---|
  | v02 | 3,59 (8%) | 1,50 (3%) | 2,12 (6%) |
  | v04 | 2,78 (7%) | 1,16 (2%) | 2,00 (6%) |
  | v06 | 4,51 (8%) | 2,53 (5%) | 3,07 (7%) |

  Corrigindo: overlay v02 67,3% vs warp 100%; v04 82,3% vs
  95,3%; v06 53,3% vs 86%. O overlay muda o olho ~40–55% do
  que o warp muda. O slider claro melhora (v02 1,50 → 2,12;
  v06 2,53 → 3,07), mas ainda fica abaixo do warp.
- **O que falta:** fechar a diferença SEM perder a naturalidade
  (o dele prova que sutil funciona — 80% não notam — mas o nosso
  precisa mudar o olhar o bastante para o outro lado perceber).
  - **[N] v1.0 — deslocamento maior da íris no overlay**: testar
    ângulo × 0,35 em vez de × 0,25 (o dele usa × 0,25, A2) e
    medir `diff_olho` e corrigindo % nos 7 vídeos; se deformar
    ou ficar estranho, reverte.
  - **[N] v1.0 — métrica de naturalidade**: hoje não temos como
    medir "estranho" — o warp deforma, o overlay não, mas não há
    número para isso; registrar o gap de métrica (comparar lado
    a lado nos quadros de `quadros_v09/` é o que temos hoje).
  - **[N] v1.0 — claro no máximo em v06**: medir o slider claro
    no máximo em luz fraca (o §5.4 detalha).

### 5.3 Detecção 0% nos vídeos de perfil (v01/v03/v07)

- **Dele:** também tem o limite — "sweet spot" no FAQ (sem
  número em graus no código); rolagem **±20°** (volta ±18°,
  histerese 2°), olho fecha > 90°, reabre < 85° (A2/A34). O
  pipeline dele usa **3 modelos separados** (detecção primeiro,
  landmarks depois): `face_detection_short_range` 222.634 B +
  `face_landmark` 1.212.479 B + `iris_landmark` 2.539.984 B =
  **3.975.097 B** (A2/A32).
- **Nosso:** detecção **v01 0,0%, v03 37,3%, v07 65,7%**;
  corrigindo **0% nos três** (cabeça 52–58° em v03/v07, além
  da trava). O nosso usa **1 modelo só** (`face_landmarker.task`,
  3.758.596 B) — detecção e landmarks no mesmo passo. Em v01 o
  rosto some por completo (0% — nem o plano B dispara, 0x).
  Em v03/v07 o rosto aparece às vezes, mas a correção é 0%.
- **O que falta:**
  - **[N] v1.0 — detecção em dois passos**: testar um
    FaceDetector de curto alcance primeiro (como o dele: detectar
    e depois os landmarks) e medir detecção % em v01/v03/v07; se
    recuperar o rosto, o plano B já cobre o resto (o plano B
    dispara 414x em v03 e 576x em v07 no modo warp).
  - **[N] v1.0 — overlay em perfil**: hoje o modo overlay não
    desenha nada em v03/v07 (0%), mas o plano B no modo warp
    desenha o overlay a 0,7 nos mesmos quadros — incoerência a
    resolver com número: medir o overlay a 0,7 no modo overlay
    em perfil (corrigindo % e `diff_olho` em v03/v07); se ficar
    errado, reverte — a decisão da v0.5 era manter a trava
    porque desenhar um olho olhando para a câmera numa cabeça
    de lado estaria errado; o plano B já faz isso no warp, então
    a decisão precisa ser uma só, medida.

### 5.4 Overlay fraco em luz fraca (v06)

- **Dele:** `autoBrightness` só avisa (média (r+g+b)/3 < 0,5, só
  nos 5 s iniciais — A2); o resto é slider manual. **Não há
  número de luminância dele em luz fraca no pacote**
  (DESCONHECIDO — nunca medimos o app dele rodando; não dá para
  rodar aqui, A16).
- **Nosso (v06, luz fraca, íris escura):** overlay `diff_olho`
  **2,53** (5% px), lum 59,78 → 60,94 (**+1,16**); claro 3,07
  (7%), **+1,86**. Warp no mesmo vídeo: diff 4,51 (8%), lum
  +1,61. É o overlay mais sutil de todos os modos (na v0.5 a
  diferença era 1,62; o slider claro compensa em parte).
- **O que falta:**
  - **[N] v1.0 — claro automático em luz fraca**: em luz fraca,
    subir o brilho da íris junto com o aviso (o dele NÃO faz
    isso — seria o nosso indo além dele; registrar a diferença
    de decisão, não fingir que é igual ao dele).
  - **[N] v1.0 — claro no máximo em v06**: medir o slider claro
    no máximo em luz fraca e comparar `diff_olho`/lum com o
    warp (4,51 / +1,61).
  - **[N] v1.0 — reforço de contorno/pupila em luz fraca**:
    testar rim/pupila mais contrastados quando `luz_baixa` e
    medir `diff_olho` em v06.

### 5.5 Resolução real e câmera virtual (extra, medido)

- **Dele:** filtros Low 2 MP / Medium 3 MP / High 4 MP rodando
  no produto (A2); câmera virtual própria embutida (DirectShow
  "UnityCam", A1/A31) — funciona sem instalar nada além do app.
- **Nosso:** `--resolucao` existe (baixa/media/alta = 1920×1080
  / 2048×1536 / 2560×1440), mas tempo real a 2–4 MP nunca medido
  aqui (sem webcam); padrão continua 640×480. Câmera virtual
  depende do OBS instalado.
- **O que falta:**
  - **[N] v1.0 — medir ms/quadro a 1280×720 e 1920×1080 no
    harness** (detecção a 1080p — o p90 da §5.1 foi medido a
    960×540).
  - **[N] v1.0 (pesquisa) — câmera virtual própria no Windows**:
    o que um filtro DirectShow próprio exigiria — item de
    investigação, não de implementação.

## 6. p90 fim a fim — re-medido na v0.9 (observação da R-C3)

`testar_janela.py`, X virtual, câmera = vídeo v04, 277 quadros,
2 corridas (o JSON guarda a última):

| corrida | sem janela (p90 regime) | com janela (p90 regime) | custo da janela |
|---|---|---|---|
| 1ª | 31,56 ms | **35,63 ms** | +0,52 ms/quadro |
| 2ª | 32,12 ms | **32,13 ms** | +0,16 ms/quadro |

v0.8 (2 corridas): com janela 29,73–33,06 ms. Ou seja: o p90
fica no limite da meta, ora dentro, ora fora, e varia 32–36 ms
entre corridas no mesmo vídeo — **não é regressão da v0.9**
(as novidades da v0.9 custam menos de 0,1 ms/quadro no total);
é variância de corrida + o custo da detecção. A média em regime
é ~19 ms nos dois casos. O §5.1 lista o que falta para fechar.

## 7. Bugs achados no caminho (corrigidos)

- **Teste, não programa — `botao["state"]` no ttk:** ler o
  estado de um botão ttk com `widget["state"]` devolve um
  `Tcl_Obj` ("index object") que imprime `"disabled"` mas
  `== "disabled"` é `False` — o teste dizia que o botão não
  tinha desabilitado quando ele tinha desabilitado de verdade.
  Corrigido no teste: usar `instate(['disabled'])` /
  `instate(['!disabled'])`. 2 testes passaram a passar; o
  programa não mudou.
- **O resto passou de primeira:** 48 de 49 testes em
  `testar_v09.py` (`resultados_v09_testes.json`). O 1 que
  "falha" é o critério de tempo do experimento de detecção
  reduzida (§4) — é o veredicto "não adotar", não um bug.

## 8. O que ficou faltando

- **E7 — teste ao vivo no PC do Tony** (único item que falta
  para fechar v0.4, v0.5, v0.6, v0.7, v0.8 e v0.9; não
  executável aqui, A16). É o teste real, com webcam de verdade
  e câmera virtual do OBS — e é onde o p90 (§5.1) e a detecção
  em perfil (§5.3) vão ser medidos de verdade.
- **v1.0 (R-C7)**: os itens [N] da §5 — p90 (3 itens), overlay
  mais forte (3 itens), perfil (2 itens), luz fraca (3 itens),
  resolução/câmera virtual (2 itens). A lista de prioridades tem
  todos, com a referência A.
- **Auditoria de parâmetros em paralelo**: um agente separado
  está verificando TODOS os parâmetros mapeados em A1–A5 contra
  a evidência (IL, level0, cena) e comparando com o nosso
  (`PARAMETROS_VERIFICADOS.md`, em `indicadores/`); o que ele
  achar DIFERENTE ou FALTANDO entra na lista de prioridades como
  [N] para a v1.0 também. Este relatório não cobre essa
  auditoria — só registra que ela existe.
- Tempo real a 2–4 MP não medido aqui (sem webcam); 640×480
  continua o padrão.
- NÃO FEITO (como mandado): painel de debug `ModalButton`, IAP,
  PayPal/conta/trial — o nosso é aberto e livre, sem pagamento.

## 9. Arquivos

- `programa/contato_visual.py` **v0.9** (+ backup
  `contato_visual_v08.py`) e `programa/janela_controle.py`
  (botão de estado, checkbox do contorno, visor da contagem).
- `testar_teste02.py` (v0.9: novas métricas por modo —
  `vezes_contorno`, `contagem_restante_s`, `contagem_cortou`,
  `tempo_corte_s`, `aviso_baixa_resolucao`; comparação com a
  v0.8) e `testar_v09.py` (48/49 testes + experimento de
  detecção reduzida).
- `indicadores/resultados_teste09.json` (7 vídeos, antes/depois
  vs v0.8) + `indicadores/resultados_v09_testes.json` (48/49) +
  `indicadores/resultados_janela.json` (p90, 2ª corrida) +
  `quadros_v09/` (126 PNGs antes/depois).
- `py_compile` OK nos 4 arquivos; `contato_visual.py --help`
  sai 0 e mostra "Contato Visual 0.9".
