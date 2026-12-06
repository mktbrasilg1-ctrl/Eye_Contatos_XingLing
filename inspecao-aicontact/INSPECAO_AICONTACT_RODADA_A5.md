# INSPEÇÃO AICONTACT — RODADA A5 (FaceStream, Windows)

Data: 2026-12-05. Continuação da A4. Mesma metodologia das rodadas
do Broadcast: inspecionar sem instalar/rodar, análise estrutural,
Windows somente, cada achado com evidência, não achado =
DESCONHECIDO com o que resolveria.

Alvos: A70 (sobra da A4 — a ordem de `Start` entre `UIManager` e
a tela principal) + A71 (conferência final dos 69 itens do índice
contra os relatórios A1–A4) + A72 (adendo do Silvio: regra de
paridade — listar TODAS as telas e recursos dele e marcar o que o
nosso já tem e o que falta; as telas de pagamento ficam FORA).

**Isto é MAPEAMENTO, não remoção.** Nada aqui desliga, remove ou
contorna nenhuma verificação de licença/pagamento, nem no pacote
nem em programa recompilado; nenhum código dele foi extraído para
reutilizar. O que esta rodada faz é fechar o último desconhecido,
conferir tudo o que foi registrado e listar o que falta para o
nosso — só isso.

## §0. Resumo

- **A70 (ordem de `Start`): RESOLVIDO — cenário (a) da A4.** O
  `UIManager.Start` roda antes do `MainScreenHandler.Start`, e o
  `SpawnLens` só começa **após o portão**. Quatro ordenações
  independentes do pacote apontam para o mesmo lado, e não existe
  nenhum mecanismo no pacote que possa inverter a ordem: zero
  `DefaultExecutionOrder` no IL, zero `Script Execution Order` em
  toda a árvore extraída, e o `MonoManager` do
  `globalgamemanagers` só tem hashes + lista de scripts (sem
  campo de ordem). Detalhe novo e decisivo: a tela principal (GO
  427) é **neta** do `UI Manager` (GO 297) na hierarquia — `UI
  Manager [297] / Canvas [147] / MainScreenScreen [427]` — e o
  pai é carregado antes do filho. Ressalva honesta: o manual do
  Unity diz que a ordem padrão entre objetos diferentes não é um
  contrato garantido entre builds/versões — o veredicto vale para
  este build exato (Unity 2022.3.62f1, este `level0`); um log ao
  vivo com timestamps continua sendo a prova de 100% (não
  executável aqui, regra A16).
- **A71 (conferência final): FEITA.** Os 69 itens (A1–A69) estão
  todos no índice, sem número pulado e sem duplicata real (o A35
  aparece duas vezes de propósito: parcial na A2, resolvido na
  A3). A varredura achou **5 correções (C-A11–C-A15)** — uma de
  contagem (a A1 tem 30 itens resolvidos, não 34), uma de fato
  contradito (a A2 errou o sentido do `SubscriptionTimeOver`), e
  três lotes de marcadores desatualizados no índice (o A61 ainda
  dizia que os intermediários ficam; A14/A19/A6/A55 sem apontar
  para a resolução; a tabela §2 com o estado do nosso parado na
  v0.5). Todas aplicadas no índice e nos relatórios onde o erro
  vive. Verificações por amostragem do IL confirmaram: A42
  (57,29578), A48 (campos mortos), A54 (timeout 50.000), A68 (8
  chaves), A32 (soma 3.975.097 B) e as somas dos totais.
- **A72 (paridade): FEITA.** 6 telas e 27 recursos listados (33
  linhas). O nosso já tem **15** (14 recursos + a tela
  principal, v0.5–v0.7); **6 em andamento na v0.8**; **5 faltam
  e entram como [N] para a v0.9**: tela inicial (splash),
  contorno do rosto, contagem regressiva de 5:00, indicador de
  baixa resolução e botão de estado do contato (Semi/No/Full).
  As 4 telas de pagamento (trial, PayPal, IAP, Termos) ficam
  FORA, junto com logout, mensagem de login e o botão que abre o
  site. O painel de debug `ModalButton` continua NÃO FAZER.
- **3 itens novos (A73–A75)** — recursos dele que não estavam
  mapeados em nenhum relatório A1–A4: a contagem regressiva de
  5:00 (A73), o indicador de baixa resolução (A74) e o contorno
  do rosto (A75).
- **Total AICONTACT: 75 itens (A1–A75) — 74 por inteiro + 1
  parcial (A4). DESCONHECIDOS: 0.** A lista de paridade fecha a
  inspeção: tudo o que ele tem está mapeado; o que falta para o
  nosso está na lista de prioridades.
- **8 desconhecidos do Broadcast: INALTERADOS.**

## §1. Os alvos (A70–A72)

### A70 — A ordem de `Start` entre `UIManager` e `MainScreenHandler` (RESOLVIDO — cenário (a))

**Veredicto: o `UIManager.Start` roda primeiro. O `SpawnLens` só
começa depois do portão.** A tela principal nasce ativa, mas é
desativada pelo `SetupScreens` antes do seu `Start` rodar — e o
Unity não chama `Start` de um componente cujo GameObject está
inativo. O núcleo só liga quando a tela principal é ativada, ou
seja, após a validação.

#### 1. O que foi verificado no código (IL)

- `UIManager.Awake` (IL ~40660) é só a guarda do singleton: se
  `_instance` existe e não é este, destrói o GameObject; senão
  `_instance = this`. **Não mexe em telas.** Ou seja: mesmo que
  o `Awake` do `UIManager` rode primeiro, nada é desativado
  nele — a desativação só acontece no `Start`.
- `UIManager.Start` (IL ~40700) chama `SetupScreens()`, que
  monta o dicionário `UIScreensReferences` e chama
  `DisplaySpecificScreen(0)` (splash) — que desativa **todas**
  as telas, inclusive a principal (GO 427).
- `MainScreenHandler` **não tem `Awake`** — só `OnEnable` (IL,
  linha 1008) e `Start` (linha 1009). O `OnEnable` chama
  `AICONTACTManager.Setup()`, que só faz algo se as camadas já
  existirem (não existem na carga — ver A4) — não chama
  `SpawnLens`.
- `SpawnLens` só é chamado de UM lugar: `MainScreenHandler.
  Start` (IL, linha 43112) — confirmado de novo nesta rodada
  (grep por `SpawnLens` no IL inteiro: só a definição e a
  máquina de estados da corrotina).
- Zero `RuntimeInitializeOnLoadMethod` no IL inteiro
  (Assembly-CSharp.il e Mediapipe.Runtime.il) — nenhum gancho
  de inicialização poderia ligar nada antes da cena.

#### 2. As quatro ordenações do pacote (todas para o mesmo lado)

| # | Ordenação | Evidência | Resultado |
|---|---|---|---|
| 1 | Ordem no arquivo `level0` (byte_start) | `ordem_level0.py` / `verificacao_a70.py`: GO 297 byte_start 84.624 (posição #296 de 604 GameObjects); GO 427 byte_start 93.448 (posição #426) | UI Manager 130 GOs antes da tela principal |
| 2 | Ordem dos componentes MB no arquivo | MB 2159 (UIManager, GO 297) byte_start 391.672; MB 2297 (MainScreenHandler, GO 427) byte_start 415.952; ambos `enabled = 1` | UIManager MB antes do MainScreenHandler MB |
| 3 | Hierarquia (Transform.m_Father) | GO 427: `UI Manager [297] / Canvas [147] / MainScreenScreen [427]` — a tela principal é **neta** do UI Manager; GO 297 é raiz (pai 0). Na ordem depth-first da hierarquia (604 GOs): UI Manager é o **#7** e a tela principal é a **#192**. (Bônus: o SplashScreen GO 372 também é filho do mesmo Canvas — todas as telas vivem sob `UI Manager / Canvas`.) | O pai é carregado antes do filho — a tela principal não existe antes do UI Manager |
| 4 | pathID | 297 < 427 (indício já registrado na A4) | Concorda com as outras três |

#### 3. O que poderia inverter a ordem — e não existe no pacote

A ordem entre objetos diferentes só pode ser forçada por dois
mecanismos, e os dois foram procurados em tudo:

- **`[DefaultExecutionOrder]` no código:** zero ocorrências em
  `Assembly-CSharp.il` e em `Mediapipe.Runtime.il` (grep).
- **`Script Execution Order` do projeto:** zero ocorrências da
  string `executionorder` (qualquer caixa) em **toda a árvore
  extraída** (197 arquivos) e nos dois ILs. O manual do Unity
  diz que esses valores ficam nos arquivos de metadados dos
  scripts (lado do editor, não no build).
- **`MonoManager` do `globalgamemanagers`** (pathID 6, 85.600
  B): lido com UnityPy — só tem três chaves,
  `m_ScriptHashes` (1.860), `m_RuntimeClassHashes` (167) e
  `m_Scripts` (1.894). **Nenhum campo de ordem.** O dado de
  ordem não está no build.

#### 4. A ressalva honesta (o que continua valendo)

O manual do Unity ("Order of execution for event functions" e
`DefaultExecutionOrder`) diz que, sem ordem configurada, a
ordem de execução entre scripts diferentes **não é
determinística** — "você nunca deve confiar nisso, porque não é
garantido entre builds, máquinas ou versões do Unity". Isso é
um aviso sobre o **contrato geral**, não sobre este build: num
build fixo, o carregamento é determinístico, e aqui quatro
ordenações + a ausência de qualquer mecanismo de inversão
determinam o cenário (a) para **este build exato** (Unity
2022.3.62f1, este `level0`). A prova de 100% continuaria sendo
um log ao vivo com timestamps (não executável aqui, regra A16)
— mas o pacote não deixa nenhum caminho pelo qual o cenário
(b) aconteceria.

**Consequência para o A65:** a ressalva some. O portão é
completo: o núcleo só começa após a validação, e a tela
principal é o único caminho até ele.

### A71 — Conferência final dos 69 itens (FEITA)

**Método:** varredura mecânica (script em
`~/workspace/icontact/rodadaA5/conferencia_a71.py`) + leitura
comparada dos relatórios + verificações por amostragem direto
no IL.

#### 1. Contagem e numeração — o que foi conferido

- **Índice:** 71 linhas de tabela, 70 itens únicos (A1–A70),
  faixa completa 1–70, **nenhum número pulado de 1 a 69**.
  Duplicata: só o **A35** (duas linhas — parcial na A2,
  resolvido na A3; duplicata intencional, histórica).
- **Relatórios:** A1 tem 30 seções `### A` (A1–A30) + 6
  pendentes no §6 (A31–A36); A2 tem 17 cabeçalhos cobrindo
  A31–A56 (A42–A45, A52–A54 e A55–A56 agrupados; A49–A51
  dentro da seção A33 — ver observação O-A71-1); A3 tem 8
  cabeçalhos (A35, A57–A63); A4 tem 6 (A64–A69). Nenhum item
  sem seção, nenhum cabeçalho sem item no índice.
- **Correções:** C-A1–C-A10 todas presentes no índice e nos
  relatórios certos.
- **Totais:** A2 (30 + 26 = 56), A3 (56 + 7 = 63), A4 (63 + 6 =
  69) — todos certos. **Só a linha da A1 estava errada** (ver
  C-A11).
- **Verificações por amostragem no IL:** A42 (constante
  57,29578 existe, 5 ocorrências); A48 (`threshold` e
  `straightFaceBuffer` só têm a declaração do campo — nenhum
  `ldfld`, mortos mesmo); A54 (`_timeoutMicrosec = 50000` no
  MB 2472, já conferido na A2); A68 (as 8 chaves aparecem 2×
  cada no IL — getter + setter); A32 (1.212.479 + 2.539.984 +
  222.634 = 3.975.097 B ✓); A65 (o `SetActive(true)` no
  `mediaPipeSolution` está no `<SpawnLens>d__80.MoveNext`,
  IL 37619, `ldc.i4.1` — confirmado de novo).

#### 2. Correções encontradas (C-A11–C-A15)

| # | Correção | Onde foi aplicada |
|---|---|---|
| C-A11 | **A contagem da A1 estava errada.** O cabeçalho da A1 e a linha da A1 no §0 do índice dizem "34 itens (A1–A34) (30 por inteiro, 4 parciais)". A realidade: **30 itens resolvidos (A1–A30), 26 por inteiro + 4 parciais (A4, A6, A14, A19)** — e 6 pendentes (A31–A36) no §6. 30 + 6 = 36 itens numerados ao fim da A1, não 34. O "34" não fecha com nenhuma contagem. | Cabeçalho da A1 + §0 do índice |
| C-A12 | **O índice §1c, linha A61, ainda dizia "(intermediários ficam)".** Errado — a C-A10 (A4) já tinha corrigido: os intermediários são **apagados após o mux** (dois `File.Delete`, `VideoMergeThreadFunction` chama `Cleanup`, IL 58515); só o mp4 final fica. A correção tinha ido para o relatório A4 e para a lista de prioridades, mas a linha do índice ficou com o texto antigo. | Linha A61 do índice §1c |
| C-A13 | **Marcadores de estado desatualizados nas seções antigas do índice** (o total do §0 já dizia o estado novo, mas as linhas não): A14 e A19 ainda marcadas "(parcial)" — resolvidas na A2 (A34/A42 e A33); A6 sem apontar para a resolução (A35, A3); A55 ainda como "sem handler — provável resto" — tem handler (C-A9); A35 do §1b sem apontar para a resolução no §1c. Histórico preservado: o texto original fica e o apontamento é acrescentado. | Linhas A6, A14, A19 (§1), A35, A55 (§1b) |
| C-A14 | **A tabela §2 ("Os parâmetros dele") estava com o estado do nosso parado na v0.5.** Oito linhas desatualizadas: pupila ("Futuro (v0.6)"), temporização ("alinhar na v0.6"), ângulo, posição da íris, olho (9 pontos), filtros ("futuro") — todos **v0.6 [x]**; fade ("alinhar na v0.7") e gravação ("O nosso não grava — [N] v0.7") — **v0.7 [x]**. | Tabela §2 do índice |
| C-A15 | **A A2 errou o sentido do `SubscriptionTimeOver` (A51, item 2).** A A2 diz: "retorna verdadeiro se agora passou do `next_billing_time`". **É o contrário.** O método (IL 45429–45500) calcula `due − now`: se a diferença é negativa (vencido), algum componente (dias/horas/minutos/segundos) é < 0 e retorna **falso** (IL_009a); se é ≥ 0 (ainda vale), retorna **verdadeiro** (IL_0098). O chamador confirma (IL_0114–011d, `CallPayPalSubscriptionAPI`): verdadeiro → salva o id e vai para Termos/Principal; falso → erro 2. **O nome está invertido** — a A4 (A69 #3) estava certa e a A2 estava errada. O resto da A51 (o "Z" literal e a folga de fuso) continua certo: o `ParseExact` usa `DateTimeStyles` 0x40 e compara a data sem fuso com o relógio local. | Texto da A51 na A2 (nota de correção) + esta rodada |

#### 3. Observações (não são erros, ficam registradas)

- **O-A71-1:** A49, A50 e A51 não têm cabeçalho `### A`
  próprio na A2 — vivem como sub-itens em negrito dentro da
  seção A33 (linhas 90, 150 e 162). O conteúdo existe e bate
  com o índice; é só a estrutura que agrupa. Nada a corrigir.
- **O-A71-2:** o A35 aparece duas vezes no índice (§1b como
  PARCIAL, §1c como RESOLVIDO) — duplicata intencional,
  histórica. A C-A13 acrescenta o apontamento entre as duas
  para não confundir a contagem.
- **O-A71-3:** os relatórios A3 e A4 não trazem linha de
  "Status" com contagem no cabeçalho (só a A1 e a A2 trazem) —
  padronização, não erro. As contagens deles vivem no §0/§6 de
  cada um e no §0 do índice, e estão certas.

### A72 — Paridade: tudo que ele tem, o nosso tem que ter (FEITA)

Regra do Silvio (2026-12-05 ~04:02): tudo que o programa dele
tiver, o nosso tem que ter também, só que sem a parte de
pagamento. Todas as telas, tudo. Levantamento completo das
telas (enum `ScreenName`, IL 40868; GOs no `level0`) e dos
recursos (métodos de `MainScreenHandler` e
`AICONTACTManager`, campos serializados MB 2297/MB 2027, GOs
da cena). Estado do nosso: v0.5–v0.7 concluídas, v0.8 em
andamento (R-C5, 6 itens da A67).

#### Telas (6)

| # | Tela dele (GO) | O nosso | Estado |
|---|---|---|---|
| 1 | Splash — tela inicial, logo, 2,5 s (GO 372) | Não tem (o nosso abre direto na janela) | **[N] v0.9** — tela inicial com o nome/logo enquanto o detector carrega |
| 2 | Trial — 13 dias (GO 457) | — | **FORA** (pagamento) |
| 3 | PayPal — assinatura (GO 508) | — | **FORA** (pagamento) |
| 4 | IAP — loja (GO 557) | — | **FORA** (pagamento, ramo morto) |
| 5 | Termos — EULA/aceite (GO 157) | — | **FORA** (pagamento/portão) |
| 6 | Principal — a tela do programa (GO 427) | Janela de controle + prévia (`janela_controle.py`) | **[x]** v0.6 UI (R-C3) |

#### Recursos da tela principal e do núcleo

| # | Recurso dele | O nosso | Estado |
|---|---|---|---|
| 1 | Fonte webcam ao vivo (padrão) | Webcam ao vivo | **[x]** desde a v0.3.1 |
| 2 | Fonte arquivo de vídeo (`Mode()`/`SetMode()`) | Só nos testes, fora do ao vivo | **[N] v0.8** (A67) — em andamento |
| 3 | Botões de câmera (`WebCamTexture.devices`) | `--camera N` na linha de comando | **[N] v0.8** (A67) — em andamento |
| 4 | Cor da íris / lentes 1–4 (`LENS_NUMBER`, 4 anéis) | Mantém a cor real | **[N] v0.8** (A67) — em andamento |
| 5 | Sliders de brilho por camada (íris/esclera/pupila) | `brilho_iris/pupila/esclera` (0,5–1,5) | **[x]** v0.5 |
| 6 | Aviso de pouca luz (`autoBrightness`, média < 0,5, 5 s) | `brilho_auto` como aviso | **[x]** v0.6 |
| 7 | Tela dividida (real vs AR, `splitScreenToggle`) | Não tem | **[N] v0.8** (A67) — em andamento |
| 8 | Contorno do rosto (`FaceOutline`, `ToggleFilterOutline`) | Não tem | **[N] v0.9** (A75) |
| 9 | Filtros Low 2 MP / Medium 3 MP / High 4 MP | `--resolucao baixa/media/alta` | **[x]** v0.6 |
| 10 | Mensagem de centro (`Face Center Message`, 15) | Tem a trava, sem mensagem | **[N] v0.8** (A67) — em andamento |
| 11 | Expandir ao olhar para baixo (`expandEyes`) | Não tem | **[N] v0.8** (A67) — em andamento |
| 12 | Estados do contato Semi/No/Full (`CameraEyeContact`) | Ligar (G) + temporizar (T) cobrem os 3 na prática | **Parcial** — falta o botão único **[N] v0.9** (A72) |
| 13 | Contagem regressiva 5:00 (`CountdownCouroutine`) | Não tem | **[N] v0.9** (A73) |
| 14 | Indicador de baixa resolução (`lowResolution`) | Não tem | **[N] v0.9** (A74) |
| 15 | Gravação (tecla R, FFmpeg, mp4 + wav, mux) | Tecla R + botão, FFmpeg/`VideoWriter` | **[x]** v0.7 |
| 16 | Câmera virtual ("UnityCam", DirectShow) | OBS Virtual Camera | **[x]** (equivalente) |
| 17 | Temporização do contato (5–10 s / 3–5 s, aleatório) | Igual | **[x]** v0.6 |
| 18 | Dilatação da pupila (0,5–1,2×) | Igual | **[x]** v0.6 |
| 19 | Fade de 0,5 s (passo 0,2/0,1 s) | Igual | **[x]** v0.7 |
| 20 | Ângulo ±20° + compensação (não desliga) | Igual | **[x]** v0.6 |
| 21 | Deslocamento da íris (ângulo × 0,25; 8/9/11) | Igual | **[x]** v0.6 |
| 22 | Máscara de 9 pontos por pálpebra | Igual | **[x]** v0.6 |
| 23 | Painel de configurações (`ToggleSettingsPanel`) | Janela de controle por seções | **[x]** v0.6 UI |
| 24 | Painel de brilho (`ToggleBrightnessAdjuster`) | Sliders na janela | **[x]** v0.6 UI |
| 25 | Botão "AICONTACT" (abre `facestream.ai/aicontact`) | Não tem site para abrir | **N/A** — o nosso não tem site |
| 26 | Botão de logout / mensagem de login | Conta | **FORA** (conta) |
| 27 | Painel de debug `ModalButton` / Graph Config | Resto de exemplo | **NÃO FAZER** (A58/A63) |

**Contagem da paridade (33 linhas: 6 telas + 27 recursos):**
telas — 1 [x] (principal), 1 [N] v0.9 (splash), 4 FORA
(pagamento); recursos — 14 [x] concluídos (1, 5, 6, 9, 15, 16,
17, 18, 19, 20, 21, 22, 23, 24), 6 [N] v0.8 em andamento (2,
3, 4, 7, 10, 11), 4 [N] v0.9 (8, 12, 13, 14), 3 FORA/N/A
(25, 26, 27). Somando: 15 prontos + 6 em andamento + 5
faltando + 7 fora/não se aplica = 33.

## §2. Detalhamento novo (A73–A75)

### A73 — Contagem regressiva de 5:00 na tela principal (NOVO — não estava em A1–A4)

- `MainScreenHandler.countdownTime = 300.` (300 s, valor
  inicial no construtor, IL 44835) e `toggle = true`,
  `displayGlint = true` no mesmo construtor.
- `CountdownCouroutine` (IL 43469, máquina `d__40`, IL
  44881): mostra o objeto `countdown`, esconde o
  `cameraEyeContactButton`, e conta de 300 s até 0 em passos
  de 1 s (`WaitForSeconds(1)`), escrevendo MM:SS
  (`"{0:00}:{1:00}"`, `countdownText` TextMeshProUGUI).
  No zero: texto "00:00" e `CameraEyeContact(1)` =
  **NoEyeContact** (enum: Semi=0, No=1, Full=2, IL 38474) —
  ou seja, ao fim dos 5 minutos o contato forçado desliga e o
  olho volta a seguir a íris.
- Iniciada em dois lugares: `AICONTACTManager.Setup` (IL
  34731) e no fim do `SpawnLens` (IL 38331) — ou seja, começa
  junto com a tela principal.
- Para o nosso: **[N] v0.9** — o visor MM:SS + esconder o
  botão de contato durante a contagem. **Decisão registrada
  para o Silvio:** o corte aos 5:00 desliga o contato forçado
  — no nosso, que é livre e vale a chamada inteira, o corte
  vai como opção desligada por padrão (o visor vem igual ao
  dele; o corte, só se ele quiser).

### A74 — Indicador de baixa resolução (NOVO — citado na A2, sem o gatilho)

- A A2 (A38) citou o `DisableLowResolutionIndicator()`, mas
  não mapeou o que **liga** o indicador. O gatilho é
  `AICONTACTManager.ChooseFilterQuality(width, height)` (IL
  35592): com o filtro **"Low"** (2 MP),
  `lowResolution.SetActive(true)`; com "Medium" ou "High",
  `SetActive(false)`. O campo `lowResolution` é um GameObject
  (IL 34557). Depois dos 5 s da checagem de luz, a corrotina
  desliga os dois indicadores (luz e resolução) e fica
  repetindo isso (A38).
- Ou seja: o indicador é o aviso de "resolução baixa" do
  filtro Low — aparece quando o usuário escolhe Low e some
  depois dos 5 s iniciais.
- Para o nosso: **[N] v0.9** — aviso na tela quando a
  resolução escolhida é a baixa (`--resolucao baixa`).

### A75 — Contorno do rosto (NOVO — citado como classe, sem o recurso mapeado)

- A A1 citou `FaceOutline.cs` na lista de scripts e a A4 o
  pôs na tabela do núcleo, mas o **recurso** (o contorno do
  rosto desenhado na prévia, com interruptor) não estava
  mapeado como recurso do nosso.
- `AICONTACTManager.ToggleFilterOutline(bool)` (IL 35193)
  liga/desliga os contornos (`faceOutlines`, 4 GOs, MB 2027;
  interruptor `faceOutlineToggle`). No `Setup`, o padrão por
  versão é: build IAP com e-mail → tela dividida e contorno
  **ligados**; build PayPal (o nosso alvo) → a A4 registra
  que tela dividida e contorno vêm ligados por padrão
  (`AICONTACTManager.Update` lê o e-mail só para os padrões
  de UI por versão).
- Para o nosso: **[N] v0.9** — desenhar o contorno do rosto
  na prévia, com interruptor na janela (ligado por padrão,
  como no dele).

## §3. Correções às rodadas anteriores

| # | Correção |
|---|---|
| C-A11 | A1: "34 itens (A1–A34)" — ERRADO. São 30 resolvidos (A1–A30), 26 inteiros + 4 parciais, + 6 pendentes (A31–A36). |
| C-A12 | Índice §1c, A61: "(intermediários ficam)" — ERRADO. Apagados após o mux (C-A10); só o mp4 final fica. |
| C-A13 | Índice §1/§1b: A14, A19, A6, A55 e A35 sem apontar para a resolução posterior — acrescentados os apontamentos (histórico preservado). |
| C-A14 | Índice §2: 8 linhas com o estado do nosso parado na v0.5 — atualizadas para v0.6 [x] / v0.7 [x]. |
| C-A15 | A2, A51 item 2: o sentido do `SubscriptionTimeOver` estava invertido — retorna **verdadeiro** quando a assinatura **ainda vale** (`due − now ≥ 0`) e **falso** quando venceu; o nome está invertido (a A4 estava certa). |

## §4. O que ficou — para a próxima rodada (A6)

| Item | O que falta |
|---|---|
| — | Nada. **Zero desconhecidos.** A inspeção do AICONTACT está completa no que o pacote permite determinar: 75 itens, todos com evidência, 1 parcial (A4 — não há instalador da câmera virtual no pacote; o registro depende de um `Register.bat` que não existe neste zip). |
| Próximo | A v0.8 (R-C5, 6 itens) está em andamento; a v0.9 (5 itens [N] desta rodada) entra na fila quando a v0.8 fechar. E7 (teste ao vivo no PC do Tony) continua sendo o único item que fecha v0.4–v0.8 — não executável aqui (regra A16). Se surgir algo novo no programa dele (nova versão), abre-se a A6. |

## §5. Evidências

- `~/workspace/icontact/rodadaA5/ordem_level0.py`,
  `hierarquia_ordem.py`, `verificacao_a70.py` — ordem dos GOs
  e MBs no `level0`, hierarquia 297 → 147 → 427, MonoManager.
- `~/workspace/icontact/rodadaA5/conferencia_a71.py` —
  varredura mecânica do índice contra os relatórios.
- IL (`~/workspace/icontact/rodadaA2/Assembly-CSharp.il`):
  `UIManager.Awake/Start/SetupScreens` (~40660–40740),
  `MainScreenHandler` OnEnable/Start (43033–43199, sem
  `Awake`), `SpawnLens` (35558) e `<SpawnLens>d__80.MoveNext`
  (37587, `SetActive(true)` IL 37619), `SubscriptionTimeOver`
  (45429–45500) e o chamador (IL_0114–011d),
  `CountdownCouroutine` (43469) e `d__40` (44881),
  `countdownTime = 300.` no construtor (IL 44835),
  `EyeContactStates` (38474: Semi=0, No=1, Full=2),
  `ChooseFilterQuality` (35592), `ToggleFilterOutline`
  (35193), `lowResolution` (IL 34557),
  `OnAICONTACTButtonClick` (44813, abre
  `https://facestream.ai/aicontact`), `DefaultExecutionOrder`
  (0 ocorrências), `RuntimeInitializeOnLoadMethod` (0
  ocorrências), `57.29578` (5 ocorrências), `threshold` /
  `straightFaceBuffer` (só a declaração do campo).
- Docs do Unity (pesquisa, 2026-12-05): "Order of execution
  for event functions" (Awake sempre antes de Start; Start só
  se o script estiver habilitado) e `DefaultExecutionOrder`
  ("sem ordem configurada, a ordem entre scripts diferentes
  não é determinística — nunca confie nisso, pois não é
  garantido entre builds, máquinas ou versões do Unity");
  "Script Execution Order settings" ("o Editor guarda esses
  valores nos arquivos de metadados dos scripts").
- Grep por `executionorder` em toda a árvore extraída (197
  arquivos) e nos dois ILs: **zero ocorrências**.

## §6. Contagem

- Rodada A5: **A70, A71, A72 resolvidos (3)** + **3 itens
  novos (A73–A75)** + **5 correções (C-A11–C-A15)**.
- Total AICONTACT: **75 itens (A1–A75) — 74 por inteiro + 1
  parcial (A4). DESCONHECIDOS: 0.**
- 8 desconhecidos do Broadcast: **inalterados**.

## §7. Próxima rodada (A6)

Sem alvo pendente. A inspeção fecha aqui; reabre-se a A6 só se
o programa dele mudar (nova versão) ou se o Silvio pedir outro
alvo. O trabalho agora é a construção: v0.8 (R-C5) e v0.9
(R-C6, 5 itens [N] desta rodada).
