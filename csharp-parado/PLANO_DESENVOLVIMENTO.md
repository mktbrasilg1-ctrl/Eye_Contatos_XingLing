# PLANO DE DESENVOLVIMENTO — Contato Visual em C# (teste-03)

**Data:** 2026-12-05 · **Decisão do Silvio (~16:07):** refazer o programa do começo do zero em C#, na mesma tecnologia dele (Unity 2022.3.62f1 / C#), tudo igual a ele — mesmas funções, mesmo layout, mesmas informações, botões e posições dos botões. A única diferença é que o nosso código vai ser um pouquinho diferente (para não ser 100% o código dele). **Ordem (~16:08–16:09):** tirar o plano com todas as etapas, verificação, qualificação e o fluxo, colocar na esteira e executar tudo até 100% funcional, igual ao dele, sem buraco — e avisar quando estiver 100%.

**O que este documento é:** o plano completo da reconstrução (E0–E9), com a verificação de cada etapa, os critérios de pronto, o fluxo e as decisões já tomadas com base na especificação. O programa novo vive em `~/workspace/prototipo-teste/teste-03/` (teste-03 = base C#/Unity). O Python v1.2 (`teste-02/`) está CONGELADO como referência medida de comportamento — não se mexe nele.

---

## 1. A base — o que já sabemos (não reinventar nada)

A especificação é o mapa completo do programa dele, já verificado:

| Fonte | O que tem | Onde |
|---|---|---|
| Rodadas A1–A5 | 75 itens (A1–A75), 0 desconhecidos | `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` … `A5.md` + `INDICE_ITENS_AICONTACT.md` |
| Auditoria de parâmetros v1 | 72 parâmetros | `teste-02/indicadores/PARAMETROS_VERIFICADOS.md` |
| Auditoria de paridade v2 | 52 IGUAL / 8 DIFERENTE / 0 FALTA / 1 DESCONHECIDO / 11 N/A (contra o Python v1.2) | `teste-02/indicadores/AUDITORIA_PARIDADE_V2.md` |
| Agenda v1.3 | 21 linhas abertas = 16 itens únicos (4 fazíveis aqui, 3 só E7, 2 fechados com motivo, 7 pausados) | `teste-02/indicadores/AGENDA_V13.md` |
| Layout dele | Janela única, painel Settings, ordem dos controles | `teste-02/indicadores/LAYOUT_AICONTACT.md` |
| Pilha / tecnologia | Comparação lado a lado + o que a reescrita em Unity exige (com o ambiente medido aqui) | `teste-02/indicadores/PILHA_TECNOLOGIA.md` |
| Relatórios de teste v0.5–v1.2 | Medições nos 7 vídeos, todos os modos | `teste-02/indicadores/RELATORIO_TESTE02.md` … `TESTE12.md` + `resultados_*.json` |
| Roteiro E7 | Teste ao vivo no PC do Tony (o que só ele fecha) | `teste-02/teste_ao_vivo/ROTEIRO_E7.md` |
| Verificação v1.3 (Python) | Relatório com os bugs do Python (para o C# não repetir nenhum) — **ENTREGUE 2026-12-05 ~16:12** | `teste-02/indicadores/RELATORIO_TESTE13.md` (41.918 B, §0–§8) |
| Fechamento v1.3 | A rodada v1.3 fechou como REDIRECIONAMENTO para o C#, não como v1.3 entregue | Ver "O que a v1.3 deixou para o C#" abaixo |
| Câmera virtual própria | Pacote pronto (UnityCapture, MIT) | `teste-02/camera-virtual/` |

**Referência de comportamento (Python v1.2, medido nos 7 vídeos):** corrigindo warp 100/0/95,3/90,6/86,7/0%; overlay 67,3/82,3/67,2/54,0%; detecção 0/100/37,3/100/96/99,3/65,7%; p90 com janela única 40–48 ms NESTA VM (acima dos 33 ms aqui — o E7 decide no PC do Tony). O programa C# tem que, no mínimo, igualar esses números — e o alvo continua **<33 ms/quadro**.

**Os 8 DIFERENTE já nascem IGUAIS no C# (valores exatos dele, auditoria v2 §5 + §1):**

| # | Item | Valor exato dele (aplicar desde o começo) |
|---|---|---|
| 1 | Olho aberto (A43) | `Quaternion.Angle − 80`, landmarks 190/133/159, fecha > 90°, reabre < 85°, histerese 5° |
| 2 | Centragem dos offsets (A41) | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` |
| 3 | Lentes 1–4 — RGB exato (§5.1) | Marrom `#B46323` (180,99,36), verde `#B0B88F` (176,185,143), azul `#B1C2D2` (177,195,211), cinza `#9CACAF` (156,172,176); mecanismo: sprite claro por cima da íris (não tint escuro multiplicativo) |
| 4 | Resoluções (A46) | Low 2 MP / Medium 3 MP / High 4 MP (valores de `megaPixels` da cena) |
| 5 | Gravação padrão (A61) | 1920×990 @30 por padrão (ver ressalva D5) |
| 6 | `face_landmark` (A32) | TFLite separado, 1.212.479 B |
| 7 | `iris_landmark` (A32) | TFLite separado, 2.539.984 B |
| 8 | `face_detection_short_range` (A32) | TFLite separado, 222.634 B |
| + | `expandEyes` (§5.2, bônus) | ADITIVO: esclera +0,25 (x) / +0,40 (y), delineador/máscara +2,0 de offset; a íris NÃO muda de tamanho |

**O 1 DESCONHECIDO restante:** escala do `distanceBuffer = 15` (centro do rosto, A44 — equivalência Unity→px). Só fecha com teste ao vivo (E7/E8).

### O que a v1.3 deixou para o C# (rodada fechada 2026-12-05 ~16:12 como redirecionamento)

A frente V rodou o Python v1.2 de verdade (Xvfb, .venv pinado, 7 vídeos × 3 modos, janela única, ~30 controles + 22 teclas) e achou **18 buracos B1–B18** (`teste-02/indicadores/BURACOS_V12.md` + `testar_v13_buracos.py`, 16 `resultados_v13_*.json`, 74 PNGs em `quadros_v13/`). **O C# NÃO pode repetir nenhum deles** — a verificação de cada etapa (E7) confere esta lista:

- **2 QUEBRA:** B1 — `--duas-janelas` trava ~5 s (thread presa em `detect_for_video` → `future.result()`, CPU ~0%); B2 — as teclas de atalho são revertidas pela janela única (`aplicar_ui` sobrescreve o cfg a cada quadro; G/V/I/D/X/N/T/B/A/H/O/+/- revertidas, C/K/L/M/E/R/S/Q/Esc sobrevivem).
- **4 DEGRADA:** B3 — a contagem 5:00 pula 5,11 s num quadro ao religar; B5 — troca de fonte que falha tenta de novo a cada quadro e o rótulo mente; B4 — p90 com janela acima de 33 ms em 4/7 vídeos (v02 37–46, v04 37–44, v05 32–44, v06 38–43 ms); + 1 degrada (ver BURACOS_V12.md).
- **8 COSMÉTICO, 4 NÃO TESTÁVEL** (ver o relatório).
- **O que funciona no Python (manter no C#):** controles da janela, calibração, gravação (botão + R, mp4 h264+aac, 0 descartes), corte da contagem, loop de arquivo, proteções, saída limpa sem webcam.
- A frente C foi CANCELADA antes de qualquer edição — **zero linhas de código mudadas no Python** (congelamento conferido: `contato_visual.py` md5 `cbe50a71…`, VERSAO = "1.2"). Os 8 DIFERENTE não foram corrigidos no Python — o C# já nasce com os valores exatos dele.
- Docs atualizados pela v1.3: LISTA_PRIORIDADES.md (md5 `20feb654…`, v1.2 congelada, 4 itens v1.3 [N] → [N→C#], E7 do Python superado — o teste ao vivo agora é a etapa E8 do C#); ROTEIRO_CONSTRUCAO.md (R-C10 CONCLUÍDA como redirecionamento); CHECKLIST_NOSSO.md (md5 `9b6528c8…`, 7 itens migrando para o C#).
- **RAM do servidor (alerta para a E0):** checagem ~16:12 mostra **122 MB livres / 200 MB disponíveis de 7.934 MB** — a memória está quase esgotada (a PILHA já media 740 MiB livres). A E0 tem que medir a RAM de novo antes de instalar qualquer coisa; se não houver memória para o Editor, isso é bloqueador registrado, não falha escondida.

---

## 2. Regras absolutas (valem para todas as etapas)

- **Sem pagamento:** nada de trial, assinatura, PayPal, conta, IAP ou Termos — nunca. As 4 telas de pagamento dele NÃO existem no nosso.
- **Nada de copiar dele:** código, DLLs, imagens, textos, assets ou o executável — o código é NOSSO, escrito por nós, um pouquinho diferente do dele por construção. O que usamos dele são os NÚMEROS e a ORGANIZAÇÃO mapeados (parâmetros, layout, fluxo) e as tecnologias ABERTAS sob suas licenças (MediaPipe Apache-2.0, UnityCapture MIT, MediaPipe Unity Plugin Apache-2.0).
- **Nada de burlar verificação de licença/GPU.** Não existe trava de GPU no programa dele (A16) e não há nada para burlar no nosso.
- **Nada pago, nada de cartão.** Unity Personal (grátis, receita US$ 0 — ver D6).
- **Alvo:** <33 ms/quadro, CPU, Windows 10/11, PC do Tony (Xeon E5-2630 v3, 16 GB, RX 580, webcam USB, sem RTX, sem NPU).
- **Honestidade de ambiente:** este servidor é Linux, sem Windows/webcam/GPU — o que não der para construir/testar aqui fica registrado no relatório da etapa com o motivo e o que o E7 vai medir. Nunca fingir teste ao vivo aqui.
- **Nada apagado; nada ao GitHub sem ordem do agente principal.**
- **Nada pode piorar:** cada etapa mede antes/depois contra a referência (Python v1.2). O que piorar, reverte ou registra com números para o Silvio decidir.

---

## 3. Decisões já tomadas (registradas — não reabrir sem ordem)

| # | Decisão | Motivo (com evidência) |
|---|---|---|
| D1 | **Warp e geométrico ENTRAM no C# como modos nossos** (E3), além do overlay dele | O warp corrige mais que o overlay (v1.2: warp 87–100% vs overlay 54–82% corrigindo). Descartá-los faria o nosso PIOR que o Python v1.2. O overlay é o modo primário para a paridade com ele; warp (padrão) e geométrico são os nossos. |
| D2 | **Warp no Unity = risco a provar** (E3): precisa de runtime ONNX no Unity (ONNX Runtime via pacote NuGet/plugin, ou Barracuda com importação ONNX — opset 17). Compatibilidade NÃO garantida — tem que ser provada com teste na E3. Se o ONNX no Unity se provar inviável, o warp vira limitação documentada (geométrico + overlay cobrem) e o Silvio decide com os números. | PILHA §2.3: o warp não existe nele (A15), não há referência no mapa; o modelo usa opset 17 e saída de fluxo. |
| D3 | **Modelos em 3 arquivos separados** (E1), como ele — **CONDICIONADO ao achado da pesquisa E1 (2026-12-05)**: o MediaPipe Unity Plugin **removeu as soluções legadas na v0.15.0** — não há mais FaceMesh/Iris separados; o caminho suportado é a Task API (`FaceLandmarker`, 478 landmarks = 468 + 10 da íris, bundle único). E1 implementa primeiro com a Task API (mesmos landmarks, mesma família de modelos, CPU, um rosto); a via legada de 3 modelos só é avaliada se algum parâmetro do AICONTACT provar ser inalcançável por ela, com números. A paridade formal dos 3 arquivos fica como item registrado, não como bloqueio. | Paridade formal (A32). Os arquivos são os TFLite públicos do MediaPipe, baixados das fontes oficiais — nada vem do pacote dele. Pesquisa: `PESQUISA_MEDIAPIPE_UNITY.md` (v0.16.3 recomendada). |
| D4 | **PlayerPrefs para a persistência** (E2/E4), com as 4 chaves funcionais dele (LENS_NUMBER 1 = marrom; brilhos 0,5 / 1,0 / 0,5) | É o mecanismo dele (A68) e o trivial em Unity. As 4 chaves de licença não existem. |
| D5 | **Gravação 1920×990 @30 por padrão, como ele** (E6) — com a ressalva medida: no Python, com 1920 ligada o p90 estourou 37→73 ms (v1.1) porque o encoder compete com o detector pela CPU. No C#, medir o p90 com a gravação ligada; se estourar aqui, o padrão continua o dele no código e o E7 decide se fica ligado no PC do Tony (pergunta 6 do roteiro E7). | A61 + v1.1 medido. Não esconder o custo. |
| D6 | **Unity Personal** (grátis, receita US$ 0) | Preços oficiais Unity: Personal é grátis abaixo de US$ 200.000/12 meses. Nosso programa é utilitário de vídeo para desktop, não jogo — o enquadramento exato de utilitário não-jogo é questão dos termos da Unity, não decidida aqui; registrado. |
| D7 | **Splash "Made with Unity" (Personal, 2022.3): limitação conhecida** | No Unity 2022.3 LTS o Personal NÃO pode desativar o splash da Unity (só no Unity 6). O build Personal mostra o splash da Unity antes do nosso splash de 2,5 s. Diferença visível aceita por ora; não trocar a versão dele (2022.3.62f1) por causa disso. |
| D8 | **Versão do Editor: exatamente 2022.3.62f1, Mono** (não IL2CPP) | É a versão dele (A2) — mesma versão, mesmo backend. Módulo Windows Build Support (Mono). |
| D9 | **Uma cena (`Main Scene`), como ele** | A arquitetura dele é uma cena só; a nossa segue a mesma. |
| D10 | **Câmera virtual: UnityCapture (MIT) embutida + OBS como alternativa** | O UnityCam dele é proprietário e não reutilizável; o UnityCapture é o mesmo protocolo (ancestral do UnityCam) e já está pesquisado com pacote pronto em `teste-02/camera-virtual/`. Compilar/instalar a DLL só existe no Windows (E5/E8). |

---

## 3.5 A sequência certa — a ordem de trabalho (Silvio, 2026-12-05 ~16:28)

A ordem é esta, e o plano a segue. Não inverter:

**FASE 1 — TRANSFUSÃO (primeiro).** Antes de copiar qualquer coisa, entender que existe um PROGRAMA FUNCIONANDO: o Python v1.2, medido, referência de comportamento. A transfusão é passar esse programa de uma tecnologia para outra (Python → a tecnologia nova), onde fica mais rápido, melhor, com qualidade. Fazer TODAS as mudanças, TODAS as situações, na tecnologia nova. Nada copiado dele (A8) — transfunde-se o COMPORTAMENTO, com código nosso. As etapas E1–E6 são a transfusão.

**FASE 2 — VERIFICAÇÃO (depois).** Verificar os furos, as dificuldades, o que foi feito, o que não foi feito, o que está fazendo, até finalizar TUDO, 100%, sem buraco, sem nada. Isso inclui resolver na tecnologia nova TODOS os buracos que o Python tinha (B1–B18) e todas as situações pendentes (agenda, parâmetros, §5). A etapa E7 é a verificação.

**FASE 3 — COMPILAR E TESTAR (por último).** Compilar e executar é a ÚLTIMA coisa. Não compilar nem testar antes. (Correção da ordem anterior: a avaliação do Rust é SÓ pesquisa e documentação agora — sem teste de compilação. A compilação só acontece depois da transfusão escrita e verificada.) A verificação de compilação da E0 é só do esqueleto vazio (a ferramenta), não do programa — o programa só compila na Fase 3.

**FASE 4 — LIMPEZA (só depois dos 100%).** Quando a tecnologia nova estiver 100%, não há necessidade de manter a estrutura do Python nem de outras tecnologias — APAGAR tudo isso da base local e manter APENAS a tecnologia nova com a configuração nova + os arquivos de referência (os mapas de inspeção — A1–A5, Broadcast, parâmetros — o arquivo principal e as informações dele). O resto já está salvo no GitHub (repositório organizado, 180 arquivos) e qualquer coisa pode ser buscada de lá diretamente. NADA é apagado do GitHub — só da base local — e NADA é apagado antes dos 100%. A limpeza é a etapa E10.

## 4. O fluxo (esteira)

```
E0 Ambiente (preparação — ferramenta; compilar o esqueleto vazio, não o programa)
        │
FASE 1 — TRANSFUSÃO: E1 Núcleo → E2 Lógica → E3 Olhos → E4 Interface → E5 Câmera virtual → E6 Gravação
        │   (passar o programa funcionando para a tecnologia nova, com código nosso)
FASE 2 — VERIFICAÇÃO: E7 (7 vídeos, números, <33 ms) ──► até 100%, sem buraco
        │   (resolver na tecnologia nova todos os B1–B18 e as situações pendentes)
FASE 3 — COMPILAR E TESTAR (por último)
        │
E8 QUALIFICAÇÃO (E7 ao vivo no PC do Tony) ──► fecha o programa
        │
E9 Documentação + upload organizado ao GitHub
        │
FASE 4 — LIMPEZA (E10, só após 100%): apagar Python/outras tecnologias da base LOCAL
```

Paralelizável com E0: a especificação consolidada (SPEC) e a pesquisa da API do plugin (E1-pesquisa). O código das E1–E6 é sequencial (cada etapa constrói sobre a anterior). A verificação (E7) roda ao fim de CADA etapa, não só no fim.

**Estado das etapas** (atualizar a cada fechamento):

| Etapa | Estado | Relatório |
|---|---|---|
| E0 Ambiente | FECHADA 2026-12-05 — BLOQUEADA EM H7 (licença) | [RELATORIO_E0.md](RELATORIO_E0.md) — Editor 2022.3.62f1 instalado e verificado; plugin v0.16.3 + 3 modelos baixados e verificados; projeto em esqueleto; falta ativação Unity Personal (`.alf` gerado, precisa de Unity ID) |
| E1-pesquisa (API do plugin) | CONCLUÍDA 2026-12-05 | `PESQUISA_MEDIAPIPE_UNITY.md` — v0.16.3 recomendada; Task API é o caminho suportado (478 landmarks); via legada de 3 modelos removida na v0.15.0 (ver D3) |
| SPEC (especificação consolidada) | CONCLUÍDA 2026-12-05 | `ESPECIFICACAO_CSHARP.md` (586 linhas) — 72 parâmetros, 108 funções Python → classes C#, layout, 18 buracos B1–B18 como "não repetir", RELATORIO_TESTE13.md totalmente incorporado |
| E1 Núcleo | NA ESTEIRA (aguarda E0) | — |
| E2 Lógica do contato | NA ESTEIRA | — |
| E3 Olhos em camadas | NA ESTEIRA | — |
| E4 Interface | NA ESTEIRA | — |
| E5 Câmera virtual | NA ESTEIRA | — |
| E6 Gravação | NA ESTEIRA | — |
| E7 Verificação | NA ESTEIRA | — |
| E8 Qualificação (E7 ao vivo) | SÓ NO PC DO TONY | — |
| E9 Docs + upload | NA ESTEIRA (após E7) | — |

---

## 5. As etapas, uma por uma

### E0 — Ambiente: Unity Hub + Editor 2022.3.62f1 + MediaPipe Unity Plugin + projeto

**Objetivo:** o ambiente de build existe e o projeto Unity abre e compila.

**Tarefas:**
1. Verificar o ambiente (disco, RAM, SO, GPU, ferramentas) e registrar com evidência.
2. Baixar e instalar o Unity Hub (fonte oficial: unity3d.com/get-unity/download) e o Editor **2022.3.62f1** (aba Archive do Hub) com o módulo **Windows Build Support (Mono)**.
3. Ativar a licença Unity Personal. **Atenção:** criar Unity ID e ativar a licença pode exigir conta do usuário — se travar em conta/credencial, PARAR e reportar ao agente principal (não pedir nem usar credencial nenhuma).
4. Baixar o **MediaPipe Unity Plugin** (homuler, Apache-2.0 — pacote pré-compilado `MediaPipeUnityPlugin-all.zip` da release pública; compilar do zero com Bazel só se o pacote não servir) e importar no projeto.
5. Criar o projeto Unity em `teste-03/ContatoVisual/` (uma cena `Main Scene`, Mono), com a estrutura de pastas (`Assets/Scripts/`, `Assets/StreamingAssets/mediapipe/` com os 3 TFLite públicos, `Assets/Scenes/`).
6. Verificar: o Editor abre o projeto; os scripts compilam sem erro (batchmode, se a interface não abrir aqui).

**Verificação:** Editor instalado (versão exata conferida); projeto abre; compilação de scripts OK (ou o erro exato registrado); plugin importado (versão registrada).

**Critério de pronto:** projeto Unity criado, scripts compilando, plugin presente — ou, se o ambiente não deixar, o relatório diz EXATAMENTE o que travou (com a evidência) e o que passa para o PC do Tony.

**Ambiente medido aqui (PILHA §2.2, 2026-12-05 — o ponto de partida, não a conclusão):** Ubuntu 24.04.5 LTS (fora da lista suportada do Unity 2022.3: só 20.04/18.04); 7,7 GiB RAM, 740 MiB livres (abaixo dos 8 GB recomendados); 1,5 CPU compartilhada; 145 GB livres em disco (espaço não é problema: ~7–10 GB para Editor + módulo Windows); sem GPU (`/dev/dri` ausente — o Editor exige OpenGL 3.2+/Vulkan, a interface pode não abrir); sem webcam; `DISPLAY` vazio (só Xvfb); mono 6.8.0.105 e gcc/g++ presentes; sem Unity Hub/Editor, dotnet SDK, msbuild, Bazel, Docker ou NuGet. **A E0 TESTA tudo isso de novo, na prática, em vez de assumir o pior** — baixar, instalar, tentar abrir em batchmode e registrar o que acontece. Se a interface não abrir aqui, o trabalho segue em batchmode (compilação de scripts + build do player, se possível) e a interface só se vê no Windows.

### E1 — Núcleo: webcam → MediaPipe CPU (detecção + 468 landmarks + íris)

**Objetivo:** o programa pega a imagem da webcam e devolve os landmarks do rosto e da íris, em CPU, um rosto por vez.

**Tarefas:**
1. Entrada de vídeo: webcam (WebCamTexture) + modo arquivo de vídeo (como ele tem: fonte webcam/vídeo).
2. Pipeline MediaPipe via plugin: `FaceDetection` (short-range) → `FaceMesh` (468 landmarks) → `IrisTracking` — os 3 modelos separados em `StreamingAssets/mediapipe/` (face_detection_short_range 222.634 B, face_landmark 1.212.479 B, iris_landmark 2.539.984 B).
3. Grafos **CPU** (`iris_tracking_cpu` — o grafo de GPU existe no pacote dele mas nunca é usado no Windows; aqui também nunca).
4. Um rosto por vez (o grafo dele só trata um rosto, A10).
5. Resoluções Low 2 MP / Medium 3 MP / High 4 MP (valores dele; padrão 640×480 na prática — ver D5 e o medido: 1080p já passa de 33 ms em luz fraca no Python).

**Verificação:** landmarks chegando por quadro (468 + íris esq/dir); detecção medida nos 7 vídeos (comparar com a referência Python: 0/100/37,3/100/96/99,3/65,7% de cobertura); ms/quadro da detecção registrado; nenhum crash sem rosto na tela.

**Critério de pronto:** pipeline completo rodando (em batchmode/teste aqui, ou no PC do Tony se o Editor não rodar aqui), com os números de detecção medidos e comparados com o Python v1.2.

### E2 — Lógica do contato: temporização, estados, rolagem, olho, centro, expansão

**Objetivo:** a lógica que decide quando e como o olhar corrige — com os valores EXATOS dele.

**Tarefas (todas com os valores dele, sem "mais ou menos"):**
1. Temporização (`EyeContactTiming`): contato **5–10 s** / pausa **3–5 s**, aleatório; estados **Semi / No / Full** (inicial Semi).
2. Rolagem: `Atan2` dos landmarks 4/168 (×57,29578); limite **±20°**, volta dentro de **±18°** (histerese 2°).
3. Olho aberto — métrica EXATA dele (item 1 da §1): `Quaternion.Angle − 80`, landmarks 190/133/159, fecha > 90°, reabre < 85°.
4. Centragem (item 2): `(xAxisOffset − 3)` / `(yAxisOffset − 3)`; `xAxisOffset = ângulo × 0,25`; `yAxisOffset` 8/9/11 por terço.
5. `straightFace`: por olho, |ângulo| < 10°.
6. Centro do rosto: landmark 195 vs centro, `distanceBuffer = 15` + aviso "centralize o rosto" — a escala Unity→px é o DESCONHECIDO; usar o valor 15 em unidades da cena e calibrar o equivalente em px no E7 (o Python usa 60 px a 640 como equivalente calibrado — registrar a equivalência adotada e o que o E7 vai confirmar).
7. Expansão ao olhar para baixo — ADITIVA (item bônus): íris no terço de baixo + contato → esclera +0,25 (x) / +0,40 (y), delineador/máscara +2,0 de offset; a íris NÃO muda de tamanho.
8. Pupila: respira **0,5–1,2×**, passo 0,01 a cada 0,1 s, limites aleatórios; `dilationSpeed = 0,01`.
9. Persistência: PlayerPrefs (LENS_NUMBER 1 = marrom; brilhos 0,5 / 1,0 / 0,5).

**Verificação:** cada valor conferido contra a auditoria (tabela de 72 parâmetros); testes unitários da lógica (rolagem, olho aberto, temporização, expansão) com landmarks sintéticos + os 7 vídeos.

**Critério de pronto:** todos os parâmetros da §1 aplicados e testados; a tabela de paridade da E2 marca 0 DIFERENTE nos parâmetros de lógica.

### E3 — Olhos em camadas (overlay) + warp + geométrico

**Objetivo:** os olhos corrigidos, desenhados como ele faz — e os nossos dois modos.

**Tarefas:**
1. **Overlay (técnica dele, primária):** desenhar em camadas alinhadas aos landmarks da íris — esclera, íris superior/inferior, sombra, delineador, máscara (9 pontos por pálpebra, listas idênticas às dele, A47), pupila, glint, lentes 1–4 (RGB exatos da §1, item 3; mecanismo de sprite claro por cima da íris).
2. Fade de **0,5 s** (passo 0,2 a cada 0,1 s, sem clamp — vai a 1,2 / −0,2 no último passo, como ele); a máquina de decisão dele (último tipo de fade: olho fecha → some de uma vez; perde o alinhamento → some devagar).
3. **Warp (nosso, padrão — D1/D2):** deslocar os olhos para o centro via ONNX (`warp.onnx`, opset 17). Provar a compatibilidade do runtime ONNX no Unity com teste ANTES de integrar; se inviável, documentar e seguir com geométrico + overlay.
4. **Geométrico (nosso):** mover a íris por geometria, sem ONNX — portável por construção.
5. Brilhos por camada (sliders): íris 0,5 / esclera 1,0 / pupila 0,5 (padrão); `brilho_auto` só aviso de pouca luz (média (r+g+b)/3 < 0,5, só nos 5 s iniciais — NÃO ajusta brilho).

**Verificação:** comparação visual (quadros antes/depois nos 7 vídeos, como os `quadros_v*` do Python) + `diff_olho` e naturalidade medidos por modo; corrigindo % por modo comparado com o Python v1.2 (warp 100/0/95,3/90,6/86,7/0%; overlay 67,3/82,3/67,2/54,0%).

**Critério de pronto:** os 3 modos desenhando corretamente, com os números medidos; o overlay igual ao dele (camadas, RGB, fade); o warp com a compatibilidade ONNX provada ou a limitação documentada.

### E4 — Interface: janela única, layout dele, splash, contagem, telas

**Objetivo:** a janela dele — mesma organização, mesmos botões, mesmas posições.

**Tarefas:**
1. Janela única: vídeo à esquerda, painel Settings à direita (Canvas uGUI), nesta ordem (LAYOUT_AICONTACT.md §1): **Fonte** (webcam/vídeo) → **cor da íris** (4 botões em anel: marrom, verde, azul, cinza) → **brilhos** (3 sliders: íris, esclera, pupila) → **resolução** (Low 2 MP / Medium 3 MP / High 4 MP) → **tela dividida** (toggle, desligado por padrão) → **contorno do rosto** (toggle, ligado por padrão) → **contato** (botão Semi/No/Full, com a **contagem 5:00** ao lado) → **temporização** → **calibração** → **proteções** → **câmera** (0–3) → **câmera virtual** → **centro** (mensagem quando fora do centro) → **prévia** → **estado** (ms/quadro).
2. Splash de **2,5 s** ("Contato Visual" + versão + "carregando o detector..."), janela nascendo antes do modelo (ver D7 sobre o splash da Unity).
3. Contagem **5:00 COM O CORTE**: MM:SS visível, botão de contato desabilitado durante a contagem, ao zero o contato desliga forçado (o equivalente ao `CameraEyeContact(1)` = NoEyeContact dele).
4. Tela dividida (real | efeito, com linha e rótulos) — só na prévia; a câmera virtual manda o quadro inteiro com o efeito.
5. Contorno do rosto: oval de 36 pontos (FaceMesh), linha fina, na saída (prévia + câmera virtual), ligado por padrão.
6. Indicador de baixa resolução (Low → aparece nos 5 s iniciais; Medium/High → não).
7. Telas: **splash + principal** — SEM as telas de pagamento (trial, PayPal, IAP, Termos), SEM login, SEM botão de site, SEM painel de debug (resto de exemplo dele — não fazer).
8. Atalhos: Esc fecha; X tela dividida; A brilho auto; S traz a janela para frente; R grava; Q sai (os dele, já aplicados no Python v1.0).

**Verificação:** print da janela única (como o `print_v11_unica.png` do Python) comparado com o layout mapeado; cada botão/slider/teste exercitado (a frente de verificação da v1.3 tem o roteiro — `testar_v13_buracos.py` como referência de comportamento).

**Critério de pronto:** uma janela só, com todos os controles na ordem dele, todos funcionando; print conferido.

### E5 — Câmera virtual: DirectShow "Contato Visual Virtual Camera" + OBS

**Objetivo:** a saída com o efeito chega ao Zoom/Meet/Teams como câmera.

**Tarefas:**
1. Câmera própria: filtro DirectShow **"Contato Visual Virtual Camera"** (UnityCapture, MIT — pacote já pesquisado e pronto em `teste-02/camera-virtual/`: CLSIDs próprios, build.bat, install/uninstall.bat, Inno Setup, `validar_camera.py`). Interop C# com o plugin nativo; o app registra a câmera sozinho (como ele faz — sem instalador separado no pacote dele).
2. Alternativa: saída via OBS Virtual Camera (o caminho do Python v1.2, que funciona).
3. Seleção de backend na interface (própria / OBS), com o estado visível.

**Verificação:** a câmera aparece como dispositivo no sistema; o quadro com o efeito chega (validado por `validar_camera.py` adaptado); troca de backend sem reiniciar e sem travar.

**Critério de pronto:** câmera própria registrada e transmitindo (no Windows — compilar/instalar/validar a DLL só existe no Windows; se não der aqui, o pacote fica pronto e o E8 valida no PC do Tony).

### E6 — Gravação: tecla R, 1920×990 @30, FFmpeg, mux

**Objetivo:** gravar a sessão como ele grava.

**Tarefas:**
1. Tecla R (com a tela principal ativa) + botão "Record" na janela; grava a **tela do app 1920×990 @30, COM os olhos AR** (não a webcam crua).
2. FFmpeg embutido (público — o `ffmpeg.exe` dele é do RockVR, proprietário, não reutilizável): H.264 **CRF 18, preset ultrafast, tune zerolatency**, 30 fps; áudio `.wav` silencioso (f32le 48 kHz estéreo — o dele grava silêncio: zero `Microphone` no código, A64).
3. Pasta `%USERPROFILE%\Videos\ContatoVisual\Gravacoes\`; nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios, diferentes para vídeo e áudio); ao parar, mux para o mp4 final com nome novo e **intermediários apagados**.
4. Escrita em thread própria com fila (nunca travar o loop — o Python v0.7 aprendeu isso com medição: escrever direto no pipe travou até 46 ms).
5. Padrão 1920×990 (D5) com a medição de p90 registrada; se estourar, o E7 decide.

**Verificação:** 120 quadros gravados, 0 descartes, final 1920×990 h264+aac com o tempo certo; nome no padrão; intermediários apagados; o loop não passa de 33 ms por causa da gravação.

**Critério de pronto:** gravação fim a fim medida e conferida, com os números no relatório.

### E7 — Verificação: testes de cada etapa, 7 vídeos, <33 ms

**Objetivo:** provar, com números, que cada etapa funciona — e que o programa inteiro funciona.

**Tarefas:**
1. Verificação por etapa (E0–E6), ao fim de cada uma — não só no fim do projeto.
2. Harness de verificação no C# (o equivalente ao `testar_teste02.py` do Python): roda os 7 vídeos (v01–v07, 960×540, em `.../projeto-contato-visual/teste_video/videos/`), nos 3 modos, e mede corrigindo %, detecção % (as DUAS taxas: cobertura com reuso e direta por quadro, com os nomes certos — correção da v1.2), ms/quadro e p90 (com e sem janela).
3. Testes unitários (lógica E2, fade, pupila, expansão, temporização, contagem) — o equivalente ao `testar_v12_testes.py` (26/26 no Python).
4. Comparação contra a referência Python v1.2 (números da §1): nada pode piorar sem registro.
5. Quadros antes/depois (como os `quadros_v*` do Python) + prints da janela única.

**Verificação:** RELATORIO_TESTE_CSHARP.md com os números de cada etapa; JSONs de resultados; testes unitários passando.

**Critério de pronto:** todas as etapas executáveis aqui verificadas com números; a lista de buracos encontrados e corrigidos documentada; o que só o E7 fecha, listado com o motivo.

### E8 — QUALIFICAÇÃO: teste ao vivo E7 no PC do Tony (é o que fecha o programa)

**Objetivo:** o programa provado ao vivo, no Windows, com webcam de verdade.

**O que só o E7 mede (não existe aqui):** p90 fim a fim com janela única no Xeon (3 corridas — pergunta 1 do roteiro); ms a 1280×720 e 1920×1080; gravação 1920 ao vivo (pergunta 6 — decide o padrão D5); câmera virtual própria instalada e validada; escala do `distanceBuffer = 15` (o DESCONHECIDO — calibrar o equivalente em px ao vivo); claro automático com luz real; a pergunta 7 (a outra pessoa vê o contato?); instalar e usar pelo `INSTALACAO.md`.

**Tarefas (preparação, feita aqui):** roteiro E7 atualizado para o C# (`teste-03/teste_ao_vivo/ROTEIRO_E7_CSHARP.md` — baseado no `ROTEIRO_E7.md` do Python), script de medição, `.bat` de execução, pacote da câmera virtual pronto, build do player Windows (tentar em batchmode aqui na E6/E7; se não der, o build é feito no PC do Tony com o passo a passo documentado).

**Critério de pronto:** E7 executado no PC do Tony com o roteiro, números registrados, perguntas 1–7 respondidas. **Sem o E7, o programa não está fechado — e o relatório diz isso com clareza.**

### E9 — Documentação + upload organizado ao GitHub

**Objetivo:** tudo documentado e subido, organizado, sem perder nada.

**Tarefas:**
1. `INSTALACAO.md` completo para o C# (instalar o Editor, abrir o projeto, build do player, instalar a câmera virtual, baixar os 3 modelos públicos com os links oficiais e os hashes, rodar) — mesmo padrão do `INSTALACAO.md` do Python.
2. README da raiz do teste-03 (o que é o programa, o que funcionou, o que não funcionou, qual é o teste).
3. Upload organizado ao GitHub (mesmo padrão da árvore organizada: README na raiz, programa / docs / testes / inspeções separados — sem .exe, sem pesos, sem binários fora do permitido).
4. Atualizar LISTA_PRIORIDADES / ROTEIRO / CHECKLIST do projeto (o C# vira a versão corrente).

**Verificação:** documentos conferidos (links, hashes, caminhos); upload verificado no GitHub (commits + arquivos presentes).

**Critério de pronto:** documentação completa e upload confirmado — ou a lista do que ficou para depois do E7, registrada.

### E10 — Limpeza (FASE 4, só após 100%)

**Objetivo:** deixar a base local só com a tecnologia nova — sem bagunça, sem tecnologia velha.

**Regra dura:** NADA é apagado antes dos 100%. A limpeza só acontece quando a tecnologia nova estiver 100% (transfusão + verificação + compilação/teste + qualificação prontas).

**Tarefas:**
1. Apagar da base LOCAL a estrutura do Python (teste-01, teste-02 e seus ambientes/arquivos de trabalho) e de qualquer outra tecnologia que não seja a nova — manter APENAS a tecnologia nova com a configuração nova.
2. Manter os arquivos de referência: os mapas de inspeção (A1–A5 do AICONTACT, Broadcast rodadas 33–40 + mestres, parâmetros, auditorias) — o arquivo principal e as informações dele.
3. NADA é apagado do GitHub — só da base local. O resto já está salvo no GitHub (repositório organizado, 180 arquivos) e qualquer coisa pode ser buscada de lá diretamente.
4. Antes de apagar, conferir que tudo o que vale está no GitHub ou na tecnologia nova (lista de conferência no relatório da E10).

**Verificação:** lista do que foi apagado (local) e do que foi mantido (tecnologia nova + referências); conferência de que nada do GitHub foi tocado.

**Critério de pronto:** base local limpa — só a tecnologia nova + configuração nova + arquivos de referência; GitHub intacto.

**Nota honesta:** apagar arquivos libera DISCO (já há 143 GB livres), não RAM — o aperto de RAM na compilação é sobre o que está rodando, não o que está guardado. A limpeza organiza e libera disco.

---

## 6. O que NÃO dá para fazer aqui (lista honesta — vai para o E7)

| # | Item | Por quê | Onde fecha |
|---|---|---|---|
| H1 | Abrir a interface do Editor Unity e ver a janela do programa | Sem GPU (o Editor exige OpenGL 3.2+/Vulkan); `DISPLAY` vazio | PC do Tony (E8) — ou batchmode aqui, sem ver |
| H2 | Build do player Windows e teste do `.exe` | Build em batchmode: tentar na E6/E7; rodar o `.exe` precisa de Windows | E7/E8 — build aqui (se der) + teste no PC do Tony |
| H3 | Compilar/instalar a DLL DirectShow da câmera virtual | Precisa de Windows + MSVC/Windows SDK | PC do Tony (E5/E8) |
| H4 | Teste ao vivo com webcam real | Sem webcam aqui (A16) | E8 |
| H5 | p90 final com janela única | Só vale no hardware dele (Xeon, Windows nativo) | E8 |
| H6 | Escala do `distanceBuffer = 15` | Precisa da cena ao vivo | E8 |
| H7 | Ativação da licença Unity (se exigir conta) | Pode exigir Unity ID do usuário | Agente principal / Silvio — se a E0 travar nisso, reportar e não pedir credencial |

**"100% do que dá para fazer aqui"** = E0–E7 + E9 executados e verificados neste servidor, com H1–H7 listados e preparados para o E8. Quando chegar lá, o agente principal avisa o Silvio.

---

## 7. Riscos (registrados — não escondidos)

| # | Risco | O que fazemos |
|---|---|---|
| R1 | Editor Unity não roda aqui (sem GPU, RAM baixa, SO fora do suportado) | E0 testa na prática (batchmode). Se não rodar, o código C# é escrito e conferido com as ferramentas disponíveis (mono/csc) e o projeto é montado para abrir no Windows — registrado como limitação, não como falha escondida. |
| R2 | Runtime ONNX (warp) incompatível no Unity | D2: provar com teste na E3 antes de integrar; se inviável, documentar e seguir com geométrico + overlay. |
| R3 | MediaPipe Unity Plugin: versão/build | Usar o pacote pré-compilado público; compilar do zero (Bazel) só se preciso — e o build Windows do plugin pode exigir Docker/MSVC (só no Windows). |
| R4 | Licença/ativação Unity exigir conta | H7: parar e reportar; nada de credencial. |
| R5 | Splash "Made with Unity" (Personal 2022.3) | D7: limitação conhecida, aceita. |
| R6 | p90 com janela única estourar (como no Python: 40–48 ms nesta VM) | Medir em cada etapa; a contingência do Python (prévia 480/66, depois 320/66) vale como referência; o número que vale é o do PC do Tony (E8). |

---

## 8. REAVALIAÇÃO DA PILHA — RUST (decisão pendente, 2026-12-05 ~16:18)

**Ordem do Silvio (~16:18):** o Unity/C# não funciona aqui (o servidor não aguenta o Editor), então verificar as possibilidades de algo mais próximo deles com qualidade. Ele propõe **RUST** como alternativa (todo mundo migrando para Rust; Python e JavaScript migrando para Rust; mais agilidade, menos gargalo, resolve os problemas).

**O que está acontecendo:** uma frente de AVALIAÇÃO do Rust (**só pesquisa e documentação agora — SEM teste de compilação**, correção da ordem ~16:28: compilar é a Fase 3, depois da transfusão escrita e verificada) — `RUST_AVALIACAO.md` nesta pasta. Dimensões: MediaPipe em Rust (FFI? tract/ort/tflite — o que roda `face_landmarker.task` e `warp.onnx`, oficial vs comunidade); webcam (nokhwa); câmera virtual no Windows (DirectShow via windows-rs ou OBS); interface (egui/iced/tauri/slint); gravação (ffmpeg); o que compila e testa NESTE servidor vs o que só o Windows/PC do Tony fecha; comparação honesta Python vs Unity/C# vs Rust; custo da troca (recomeçar do zero pela terceira vez — Python → C# → Rust).

**Capacidade do servidor para o Rust (medido pelo agente principal ~16:19):** cargo/rustc NÃO instalados (download do rustup alcançável, crates.io alcançável). Disco: 143 GB livres. CPU: 4 núcleos, carga 0,19. **RAM é o gargalo: 7.934 MB totais, só 158 MB livres / 367 MB disponíveis; swap de 1.024 MB com 447 MB já em uso — a máquina já está fazendo swap.** Instalar o Rust não é problema (~1 GB); compilar um programa Rust PEQUENO deve funcionar; compilar um projeto GRANDE (FFI MediaPipe / tract / ort / crates de UI) é arriscado agora — o rustc come memória (crates pesados levam 1–2 GB cada) e precisaria de `-j1` + paciência ou memória liberada. Rodar um binário Rust já compilado aqui (modo arquivo de vídeo nos 7 vídeos) seria leve (dezenas de MB) — é a COMPILAÇÃO que pesa. **Nota honesta:** apagar arquivos libera DISCO (já há 143 GB livres), não RAM — o aperto de RAM na compilação é sobre o que está RODANDO, não o que está guardado; a limpeza (E10) organiza e libera disco.

**TRAVA:** o código Unity está SEGURADO até a decisão. A E0 (ambiente) termina e o plano está pronto, mas NENHUM código Unity do programa é escrito antes do Silvio decidir com os fatos. O que o Rust NÃO é: a pilha dele — o que é igual são os MODELOS públicos do MediaPipe; o framework é outro. Isso fica registrado na avaliação.

**Estado das etapas (atualizado):**

| Etapa | Estado | Relatório |
|---|---|---|
| E0 Ambiente | FECHADA 2026-12-05 — BLOQUEADA EM H7 (licença) | [RELATORIO_E0.md](RELATORIO_E0.md) — Editor 2022.3.62f1 instalado e verificado; plugin v0.16.3 + 3 modelos baixados e verificados; projeto em esqueleto; falta ativação Unity Personal (`.alf` gerado, precisa de Unity ID) |
| E1-pesquisa (API do plugin) | CONCLUÍDA 2026-12-05 | `PESQUISA_MEDIAPIPE_UNITY.md` |
| SPEC (especificação consolidada) | CONCLUÍDA 2026-12-05 | `ESPECIFICACAO_CSHARP.md` (586 linhas) |
| RUST — avaliação da pilha | CONCLUÍDA 2026-12-05 (só pesquisa/documentação, SEM compilação) | `RUST_AVALIACAO.md` (542 linhas, 9 seções) — ver §8.1 |
| DECISÃO DA PILHA | **RUST — DECIDIDO 2026-12-05 ~16:39** (C# em espera como referência) | `INSTRUCOES_MIGRACAO_RUST.md` |
| FASE 0 (ambiente Rust) | CONCLUÍDA 2026-12-05 ~19:40 (dados confirmados) | RAM 98 Mi disponíveis; Rust em ~/.rustup+~/.cargo; disco 140G livres |
| FASE 1 — PROVA DE CONCEITO | EM PREPARAÇÃO (frente FASE 1-PREP) — **LIMITES COMBINADOS (16:42, decisão por delegação): média ≤ 2 px / máx ≤ 8 px; detecção ±2 pp; ms/quadro ≤ Python 7,8–14,0 ms; pico ≤ 1 GB — trava do teste LIBERADA** | `teste-03/poc/` (a sair) |
| FASE 1 — TRANSFUSÃO (E1–E6, código) | **EM ESPERA — só após aprovação da Fase 1** | — |
| FASE 2 — VERIFICAÇÃO (E7) | NA ESTEIRA (após a transfusão) | — |
| FASE 3 — COMPILAR E TESTAR | POR ÚLTIMO (após transfusão escrita e verificada) | — |
| E8 Qualificação (E7 ao vivo) | SÓ NO PC DO TONY | — |
| E9 Docs + upload | NA ESTEIRA (após E7) | — |
| FASE 4 — LIMPEZA (E10) | SÓ APÓS 100% (nada apagado antes) | — |

### 8.1 Resultado da avaliação do Rust (CONCLUÍDA 2026-12-05)

Documento: `RUST_AVALIACAO.md` (542 linhas, 9 seções, com fontes e versões). Só pesquisa e documentação — nenhum teste de compilação foi executado até o fim (a correção ~16:28 interrompeu o build; processo morto, nenhum binário existe).

1. **MediaPipe em Rust — VIÁVEL, com ressalvas.** Não há API oficial do Google em Rust. Rota primária real: crate `mediapipe` **0.1.0** (nikicat/mediapipe-rs, Apache-2.0, MediaPipe 0.10.35) — bindings da Tasks C API com FaceDetector + FaceLandmarker, **478 landmarks** (468+10 da íris), `detect_for_video`, delegate CPU; a lib nativa (~34 MB) é baixada na 1ª execução do wheel oficial PyPI com SHA-256 fixado em código, pré-compilada para linux-x86_64 / windows-x86_64 / macOS arm64. Risco: v0.1.0, ~310 downloads, mantenedor único. Fallbacks: **tract 0.23.11** (Sonos, produção real; carrega TFLite "legacy" — mas exige reimplementar a lógica do grafo Tasks e a cobertura de ops para BlazeFace/FaceMesh V2 **não está provada**) e **ort 2.0.0-rc.15** (ONNX Runtime 1.31; para o `warp.onnx` é o caminho natural; para o rosto existe conversão de terceiros, dentro de 3e-4 do TFLite — artefato de terceiro, exige fixar hash). WasmEdge e `tauri-plugin-mediapipe` descartados (WASM, não nativo). O bundle `face_landmarker.task` serve como está; o modelo separado `iris_landmark` não é necessário na via Task API.
2. **Webcam:** `nokhwa` **0.10.11** (Apache-2.0, V4L2/Linux + MediaFoundation/Windows, uma API) — resolve, com ressalvas conhecidas.
3. **Câmera virtual:** `virtualcam` **1.0.0** (jul/2026, **AGPL-3.0** — obrigação de copyleft forte a assumir e documentar) com backend OBS e Win11 MediaFoundation; ou escrever a fila OBS própria via `windows-rs` (protocolo público, sem AGPL); ou UnityCapture via FFI. DirectShow do zero é o caminho mais difícil e a Microsoft o marca como legado. Validação só no Windows (E8).
4. **Interface:** **egui 0.38.0** (primária — immediate mode, textura por quadro natural) ou **slint 1.19.1** (único 1.x estável; opção de licença GPL-3.0). Iced 0.14.0 experimental; Tauri descartado (webview soma latência ao vídeo; plugin MediaPipe é WASM pré-alfa).
5. **Gravação:** ffmpeg por CLI (`std::process::Command`), o **mesmo comando** do Python (CRF 18, 1920×990 @30) — risco zero. `ffmpeg-next` 8.1.0 exigiria FFmpeg 7–8 dev libs (Ubuntu 24.04 empacota 6.x); ffmpeg 8.1.2 já está no servidor.
6. **Aqui vs Windows/Tony (fatos medidos):** RAM 7.934 MB, 158 MB livres / 367 MB disponíveis, swap 1 GB com 447 MB em uso; `/tmp` é tmpfs de 512 MB (encheu a 100% na tentativa — build não pode ficar lá); **a tentativa de swap de 75 GB foi feita e está BLOQUEADA em nível de plataforma** (`swapon` recusado mesmo como root com `CAP_SYS_ADMIN`; arquivo removido; disco de volta a 141 GB livres) — NÃO tentar de novo; a RAM da Fase 3 é a que existe, e a saída é liberar RAM ou compilar com `-j1`. O download padrão do `ort` está bloqueado aqui (cdn.pyke.io 403); contorno identificado, **não verificado**: `load-dynamic` + lib do wheel PyPI. Dá aqui (Fase 3): compilar (pequeno/médio, `-j1`, target fora do `/tmp`), rodar em modo arquivo nos 7 vídeos, `cargo test`. Não dá aqui: webcam, câmera virtual, `.exe` final, p90 final, escala do `distanceBuffer`, E7 — tudo no PC do Tony.
7. **Comparação + custo da terceira troca:** tabela lado a lado (11 camadas). Honestidade central: a detecção roda no mesmo núcleo nativo nas 3 pilhas — o Python já mede 7,8–14,0 ms/quadro sem janela; o estouro do p90 está na janela + contenção da VM, não no Python; o ganho do Rust é **plausível, não medido** (só a Fase 3 mede). Custo: reescrever ~4.005 linhas de programa + ~8.914 de testes + E7, remediar tudo, re-verificar os 18 buracos B1–B18; o trabalho C# já pronto (spec 586 linhas, pesquisa do plugin, plano E0–E9) sobrevive como referência agnóstica, mas o porte teria de ser refeito. O que só o Rust resolve: compilar/testar aqui, binário único, sem GC/interpretador, sem conta/licença. O que só o C# tem: ser a pilha dele.
8. **Evidência parcial do build interrompido (§6.4 do documento, NÃO é teste):** toolchain instala (rustup minimal, stable 1.100.1); `cargo build --release -j1` levou 3m28s até o `ort-sys` falhar no download (403 do CDN); a troca para `load-dynamic` foi escrita no `Cargo.toml` mas o build **não foi retomado** — não está verificado. Nenhum número de ms/quadro em Rust existe. Toolchain instalada em `~/.rustup` (600 MB) + `~/.cargo` (195 MB); artefatos parciais apagados (`target/` removido); fonte do teste guardada (não compilada) em `~/.cache/rust-avaliacao/teste/` + `libonnxruntime.so.1.32.0` em `~/.cache/rust-avaliacao/wheel/` para a Fase 3.

**Recomendação da avaliação (§7.4 — não é ordem):** Rust é viável e a melhor alternativa **se** a decisão for trocar de pilha — única que compila/testa aqui, gratuita — com 4 condições: aceitar o 3º recomeço do zero seguindo a ordem da transfusão; aceitar o risco do crate `mediapipe` 0.1.0 (com fallbacks tract/ort); decidir a licença da câmera virtual (AGPL ou fila OBS própria); aceitar que o ganho de desempenho é plausível, não medido. Se a prioridade for "mais próximo dele", continua sendo C# (nada construível/testável aqui); se for "não recomeçar", ficar no Python v1.2.

### 8.2 DECISÃO: VAMOS DE RUST (Silvio, 2026-12-05 ~16:39)

Documento de instruções: `INSTRUCOES_MIGRACAO_RUST.md` (nesta pasta — ler inteiro e seguir). O C# fica em espera como referência (a especificação sobrevive); o Python v1.2 continua CONGELADO como referência.

**Condição:** primeiro a PROVA DE CONCEITO (Fase 1). Se ela falhar, PARAR e apresentar os resultados antes de continuar. Fases 2, 3 e 4 NÃO começam sem a aprovação após a Fase 1.

**Regras novas (absolutas, do documento):** (1) NÃO tentar criar swap novo nem contornar o bloqueio — inclui zram sem autorização do administrador. (2) NÃO apagar, mover ou sobrescrever o Python, outras tecnologias ou mapas de referência sem aprovação explícita. (3) NÃO contratar serviço pago, criar conta ou aceitar licença em nome do Silvio. (4) NÃO encerrar processos que você não iniciou — se consumirem muita memória, INFORMAR quais são. (5) Se algo falhar, registrar o comando e o erro. NÃO declarar como testado o que não foi.

**FASE 0 — dados confirmados pelo coordenador (2026-12-05 ~19:40, antes de usar):** RAM 7,7 Gi totais, 132 Mi livres, **98 Mi disponíveis** (pior que os ~226 MB do documento); swap 1,0 Gi com 479 Mi em uso; CPU 4 núcleos; disco grande /home/hatch (/dev/mapper/rv, btrfs, 150G, **140G livres**); raiz `/` overlay 7,5G, 6,8G livres; /tmp tmpfs 512M, 296M livres (NÃO usar para build). Rust JÁ instalado em ~/.rustup (600 MB) + ~/.cargo (195 MB) — JÁ no disco grande, NÃO mover; RUSTUP_HOME/CARGO_HOME vazios e `cargo`/`rustc` fora do PATH (usar `export PATH="$HOME/.cargo/bin:$PATH"`). Processo pesado em andamento: a frente E0 baixando o Unity Editor (curl desde 19:18) — não interferir. Uma tarefa pesada por vez. CARGO_BUILD_JOBS=1 (RAM curta). CARGO_TARGET_DIR e TMPDIR no disco grande.

**FASE 1 — prova de conceito (em preparação):** ler RUST_AVALIACAO.md + PLANO + INSTRUCOES; testar o crate `mediapipe` 0.1.0 fixado; se falhar, avaliar `ort` e `tract`; processar os 7 vídeos e comparar com o Python v1.2 (478 pontos, diferença, quadros por segundo, pico de memória com `/usr/bin/time -v`); conferir as licenças (em especial `virtualcam`); PARAR E APRESENTAR o resultado. **LIMITES DA FASE 1 COMBINADOS — DECISÃO POR DELEGAÇÃO (Silvio, 2026-12-05 ~16:42):** o Silvio disse que não vai dar o posicionamento dos limites — é o agente principal quem analisa e decide. A prova de conceito **PASSA** se, nos 7 vídeos, comparando com o Python v1.2: (1) 478 pontos por rosto, diferença média ≤ 2 px e máxima ≤ 8 px entre Rust e Python (critério da v0.9, erro médio < 2,0 px); (2) detecção igual à do Python em cada vídeo (diferença ≤ 2 pontos percentuais); (3) tempo por quadro não pior que o Python (loop sem janela 7,8–14,0 ms); (4) pico de memória ≤ 1 GB, rodando sem travar neste servidor. **Se algum limite estourar, a prova FALHA — parar e apresentar os resultados, sem continuar.** **TRAVA DO TESTE DE COMPARAÇÃO LIBERADA:** pode rodar quando a prova estiver pronta. **PRIORIDADE DO SILVIO (mesma mensagem):** a primeira coisa é ARRUMAR A QUESTÃO DO CÓDIGO — é o mais importante. Foco na transfusão do programa que funciona para o Rust, com o código certo, resolvendo os 18 buracos B1–B18 na nova tecnologia; analisar e ir melhorando, passo a passo. **DECISÃO FASE 2 (Silvio, 2026-12-05 ~16:41): NÃO, TESTAR SÓ NO FINAL.** A mudança proposta no documento (compilar e testar a cada parte) foi REJEITADA. Vale a ordem original das 16:28: transfusão completa primeiro, verificação, e compilar/testar POR ÚLTIMO. Nada de teste por parte na Fase 2.

**Formato de cada relatório (do documento):** Feito / Testado, com números / Não testado e motivo / Problemas / Decisão necessária.

## 9. Fontes e proveniência (para não perder nada)

- Modelos: os 3 TFLite públicos do MediaPipe (Google) — baixar das fontes oficiais, conferir os tamanhos (222.634 / 1.212.479 / 2.539.984 B). Nada vem do pacote dele.
- MediaPipe Unity Plugin: homuler/MediaPipeUnityPlugin, Apache-2.0 (público).
- UnityCapture: MIT (pacote já em `teste-02/camera-virtual/`).
- FFmpeg: binário público (o dele é do RockVR, proprietário — não reutilizar).
- Parâmetros e layout: do mapa dele (A1–A75, 72 parâmetros, LAYOUT_AICONTACT.md) — números e organização, não código.
- Comportamento medido: Python v1.2 (relatórios TESTE02–TESTE12, JSONs, quadros) — a referência que o C# tem que igualar ou superar.

---

*Plano escrito 2026-12-05. Atualizar o quadro de estado (§4) a cada etapa fechada. Quando todas as etapas executáveis aqui estiverem prontas, testadas e qualificadas, o coordenador reporta "100% do que dá para fazer aqui" com a lista H1–H7 — o agente principal avisa o Silvio.*
