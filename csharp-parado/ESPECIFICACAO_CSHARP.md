# ESPECIFICAÇÃO CONSOLIDADA — Contato Visual em C# (teste-03)

**Data:** 2026-12-05 · **Decisão do Silvio (~16:07):** refazer o programa do começo, do zero, em C#, na mesma tecnologia dele (Unity 2022.3.62f1 / C#), tudo igual a ele — mesmas funções, mesmo layout, mesmas informações, botões e posições dos botões. Só o nosso código é um pouco diferente, para não ser 100% o código dele.

**O que este documento é:** a especificação ÚNICA de construção do programa C# (teste-03). Os programadores do C# não precisam reler 10 arquivos — tudo o que já foi aprendido está aqui, com a fonte de cada valor (arquivo + seção). **Só documentação — nenhum código aqui, nada editado fora deste arquivo.**

**Regras que valem para a construção (PLANO_DESENVOLVIMENTO.md §2):**
- Sem pagamento — nada de trial, assinatura, PayPal, conta, IAP ou Termos, nunca.
- Nada copiado dele — código, DLLs, imagens, textos, assets ou o executável. O que se usa dele são os NÚMEROS e a ORGANIZAÇÃO mapeados (parâmetros, layout, fluxo) e as tecnologias ABERTAS sob suas licenças (MediaPipe Apache-2.0, UnityCapture MIT, MediaPipe Unity Plugin Apache-2.0).
- Nada de burlar verificação de licença/GPU. Não existe trava de GPU no programa dele (A16) e não há nada para burlar no nosso.
- Nada pago, nada de cartão. Unity Personal (grátis, receita US$ 0).
- Alvo: **< 33 ms/quadro, CPU, Windows 10/11, PC do Tony** (Xeon E5-2630 v3, 16 GB, RX 580, webcam USB, sem RTX, sem NPU).
- Honestidade de ambiente: este servidor é Linux, sem Windows/webcam/GPU — o que não der para construir/testar aqui fica registrado com o motivo; nunca fingir teste ao vivo.
- Nada apagado; nada ao GitHub sem ordem do agente principal.

## 0. Fontes (todas lidas para consolidar este documento)

| Fonte | O que traz | Caminho |
|---|---|---|
| Inspeção A1–A5 | 75 itens (A1–A75), 0 desconhecidos | `~/workspace/icontact/INSPECAO_AICONTACT_RODADA_A1.md` … `A5.md` + `INDICE_ITENS_AICONTACT.md` |
| Auditoria de parâmetros v1 | 72 parâmetros (46 IGUAL / 12 DIFERENTE / 2 FALTA / 1 DESCONHECIDO +2 DIF/+2 DESC secundários / 11 N/A) | `teste-02/indicadores/PARAMETROS_VERIFICADOS.md` |
| Auditoria de paridade v2 | 72 parâmetros contra o Python v1.2: **52 IGUAL / 8 DIFERENTE / 0 FALTA / 1 DESCONHECIDO / 11 N/A**; A1–A75: 33 IGUAL / 3 DIFERENTE / 0 FALTA / 1 PIOR / 38 N/A; A72: 24 IGUAL / 1 DIFERENTE / 1 PIOR / 7 fora | `teste-02/indicadores/AUDITORIA_PARIDADE_V2.md` |
| Agenda v1.3 | 21 linhas abertas = 16 itens únicos | `teste-02/indicadores/AGENDA_V13.md` |
| Layout dele | Janela única, painel Settings, ordem dos controles | `teste-02/indicadores/LAYOUT_AICONTACT.md` |
| Pilha / tecnologia | Comparação lado a lado + o que a reescrita exige | `teste-02/indicadores/PILHA_TECNOLOGIA.md` |
| Relatório teste v1.2 | Números de referência do Python v1.2 (§0–§7) | `teste-02/indicadores/RELATORIO_TESTE12.md` |
| Roteiro E7 | Teste ao vivo no PC do Tony — o que só o E7 mede | `teste-02/teste_ao_vivo/ROTEIRO_E7.md` |
| Relatório v1.3 (passagem) | Fechamento do Python v1.2 + buracos B1–B18 + especificação §4 (incorporada aqui — ver §0.1) | `teste-02/indicadores/RELATORIO_TESTE13.md` |
| Plano de desenvolvimento | Etapas E0–E9, decisões D1–D10 | `teste-03/PLANO_DESENVOLVIMENTO.md` |

**Estado do Python:** v1.2 CONGELADO como referência medida (diff zero, md5 conferido — RELATORIO_TESTE13 §7). Não se mexe nele. Os 8 DIFERENTE da auditoria v2, em vez de corrigidos no Python, viram a base desta especificação: **no C# eles já nascem IGUAIS**.

### 0.1 A v1.3 fechou como redirecionamento para o C# (RELATORIO_TESTE13.md, 2026-12-05 ~16:12, 41.918 B, §0–§8)

A rodada de qualidade v1.3 (R-C10) **não entregou uma v1.3 do Python — concluiu como redirecionamento para o C#** (RELATORIO_TESTE13 §0 e §8). O que isso significa, com os números conferidos:

- **Zero linhas mudadas no Python.** A frente C (correção dos 8 DIFERENTE no Python) foi **cancelada pela decisão do Silvio ~16:07 antes de qualquer edição** — nenhuma linha de código alterada. Congelamento verificado pela frente D (RELATORIO_TESTE13 §7) e reconferido aqui: `contato_visual.py` md5 `cbe50a719f2560a84458a65372fb8d56` (diff zero contra o backup v12), `janela_controle.py` md5 `65295edc0909732a3893f74ec5d437c4` (diff zero), `VERSAO = "1.2"`.
- **Os 8 DIFERENTE não foram corrigidos no Python** — continuam DIFERENTE na auditoria v2 (que NÃO foi alterada — é o registro medido do v1.2 contra ele). Eles entram iguais **aqui, no C#, desde o começo** (§1, itens 13, 17, 21, 35, 37, 43, 44, 45).
- **LISTA/ROTEIRO/CHECKLIST já foram atualizados** (RELATORIO_TESTE13 §8): `LISTA_PRIORIDADES.md` md5 `20feb65488c63df74a267d8febe44115` (v1.2 congelado; os 4 [N] da v1.3 Python viraram "[N→C#]"; o E7 do Python registrado como superado — o teste ao vivo passa a ser do programa C#, etapa E8; 2 linhas obsoletas baixadas); `ROTEIRO_CONSTRUCAO.md` — R-C10 CONCLUÍDA como redirecionamento; `CHECKLIST_NOSSO.md` (7 itens migrando para o C#).
- **A especificação do C# que o RELATORIO_TESTE13 traz (§4 dele) está incorporada aqui:** funções (§2 desta especificação), layout/botões/posições (§3), 52 IGUAL (§1), 8 DIFERENTE com os valores exatos dele (§1, itens 13/17/21/35/37/43/44/45), os 2 desconhecidos fechados (RGB das lentes §5.1 e `expandEyes` aditivo §5.2 da auditoria — §1, itens 21 e 18), o que NÃO vai para o C# — pagamento, ModalButton debug, nada copiado (§7) — e o que só o teste ao vivo fecha (§6.3).
- **Nada ao GitHub nesta rodada; nada copiado dele (A8); nada de pagamento; `upload-organizado/` intocado.** Os 8 desconhecidos do Broadcast seguem INALTERADOS (3 resolvidos, 5 parciais, 0 desconhecidos).

**Como ler as tabelas da §1:** coluna "Valor dele" = o valor exato medido no programa dele; coluna "Implementar no C#" = o que o programa novo faz — que é o valor dele, exceto onde a coluna diz explicitamente o contrário (os casos N/A e o 1 DESCONHECIDO). A coluna "Estado no Python v1.2" mostra de onde viemos (auditoria v2) e por que o C# não herda o valor do Python naquela linha.

---

## 1. Tabela dos 72 parâmetros — valor exato dele → valor a implementar

### 1.1 Temporização e estados — 4/4 (todos IGUAL no Python; entram iguais)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 1 | Contato ligado | 5–10 s, aleatório (`Random.Range(5, 11)`) | **5–10 s, aleatório** (`Random.Range(5, 11)`) | IGUAL | PARAMETROS_VERIFICADOS.md §Temporização; A39 |
| 2 | Pausa | 3–5 s, aleatório (`Random.Range(3, 6)`) | **3–5 s, aleatório** (`Random.Range(3, 6)`) | IGUAL | PARAMETROS_VERIFICADOS.md §Temporização; A39 |
| 3 | Estados do contato | Semi=0, No=1, Full=2 (`EyeContactStates`); estado inicial Semi | **Semi=0, No=1, Full=2; inicial Semi**. Botão único cicla Semi → Full → No → Semi (a ordem do ciclo é nossa — a inspeção mapeou os 3 estados, não a ordem do botão dele) | IGUAL | PARAMETROS_VERIFICADOS.md §Temporização; A40 |
| 4 | Contagem regressiva | 300 s (`countdownTime = 300.`), visor MM:SS, no zero `CameraEyeContact(1)` = NoEyeContact; **COM o corte** (decisão do Silvio ~04:11); dele esconde o botão de estado durante a contagem | **300 s, MM:SS, corte no zero (uma vez; o usuário pode ligar de novo); o botão de estado SOME durante a contagem** (igual ao dele — o Python desabilitava; no C# some) | IGUAL | PARAMETROS_VERIFICADOS.md §Temporização; A73; AUDITORIA_PARIDADE_V2 §1 |

### 1.2 Pupila — 4/4 (todos IGUAL; entram iguais)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 5 | Escala da pupila | 0,5–1,2× (respira) | **0,5–1,2×** | IGUAL | PARAMETROS_VERIFICADOS.md §Pupila; A37 |
| 6 | Passo da dilatação | 0,01 a cada 0,1 s | **0,01 a cada 0,1 s** | IGUAL | PARAMETROS_VERIFICADOS.md §Pupila; A37 |
| 7 | Limites aleatórios | min sorteado 0,5–1,0; max 1,0–1,2 | **min 0,5–1,0; max 1,0–1,2, sorteados** | IGUAL | PARAMETROS_VERIFICADOS.md §Pupila; A37 |
| 8 | `dilationSpeed` | 0,01 (cena) | **0,01** | IGUAL | PARAMETROS_VERIFICADOS.md §Pupila; A48 |

### 1.3 Cabeça, ângulo e olho — 3 IGUAL, 1 DIFERENTE (vira IGUAL), 1 DESCONHECIDO, 1 N/A

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 9 | Rolagem da cabeça | ±20° (volta a valer dentro de ±18°, histerese 2°) | **±20° / ±18°** | IGUAL | PARAMETROS_VERIFICADOS.md §Cabeça; A34/A42 |
| 10 | Fórmula da rolagem | `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168 | **Mesma fórmula** (`Atan2` dos landmarks 4/168 × 57,29578 + 90) | IGUAL (forma equivalente) | PARAMETROS_VERIFICADOS.md §Cabeça; A42 |
| 11 | `straightFace` por olho | Ângulo < 10° → reto por olho e posição = íris real (`ScaleAndPosition`) | **Ângulo < 10° → reto por olho; posição = íris real** | IGUAL (era FALTA na v1; implementado na v1.0) | AUDITORIA_PARIDADE_V2 §1; A41 |
| 12 | Centro do rosto | Landmark 195 vs centro, `distanceBuffer = 15` (unidades Unity) | **Landmark 195 vs centro, `distanceBuffer = 15` em unidades da cena** — a equivalência Unity→px é o ÚNICO DESCONHECIDO restante: **registrar a equivalência adotada e calibrar no teste ao vivo (E8)**. Referência calibrada do Python: 60 px a 640 (v06 centrado 0% fora; v02/v04/v05 100%, v03 87,9%, v07 99%). Nenhum número inventado. | DESCONHECIDO | AUDITORIA_PARIDADE_V2 §1 e §5.3; A44 |
| 13 | **Olho aberto — DIFERENTE nº 1** | Fecha > 90°, reabre < 85° (`Quaternion.Angle − 80`; landmarks 190/133/159; histerese 5°) | **A métrica exata dele: `Quaternion.Angle − 80`, landmarks 190/133/159, fecha > 90°, reabre < 85°** | DIFERENTE (Python usava razão: abre ≥ 0,18 / fecha ≤ 0,10) | AUDITORIA_PARIDADE_V2 §1; A43 |
| 14 | `threshold` / `straightFaceBuffer` | 0,075 / 2,25 — campos mortos, nunca lidos | **NÃO IMPLEMENTAR** (morto nele) | N/A | PARAMETROS_VERIFICADOS.md §Cabeça; A48 |

**Ressalva medida do item 13 (não apagar — RELATORIO_TESTE13 §0 e AUDITORIA_PARIDADE_V2 §1):** a métrica dele foi investigada na v1.0 (E-V10-1) e NÃO adotada no Python porque diz "fechado" em **8,7% (v04) / 11,6% (v03)** dos quadros com o olho aberto, e "aberto" durante piscadas reais — adotar faria o overlay sumir 9–12% do tempo sem motivo. A ordem do Silvio é aplicar o valor exato dele no C# desde o começo **e medir lá**; se piorar o medido, os números vão para o relatório da rodada do C# para o Silvio decidir, sem reverter unilateralmente.

### 1.4 Posição da íris — 3 IGUAL, 1 DIFERENTE (vira IGUAL)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 15 | `xAxisOffset` | Ângulo × 0,25 | **Ângulo × 0,25** | IGUAL | PARAMETROS_VERIFICADOS.md §Posição; A41/A42 |
| 16 | `yAxisOffset` | 8 (cima) / 9 (meio) / 11 (baixo) por terço da tela | **8 / 9 / 11 por terço** | IGUAL | PARAMETROS_VERIFICADOS.md §Posição; A45 |
| 17 | **Centragem dos offsets — DIFERENTE nº 2** | `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (centrados em 3) | **Aplicar o −3: `(xAxisOffset − 3)` / `(yAxisOffset − 3)`** | DIFERENTE (Python usava o cru) | AUDITORIA_PARIDADE_V2 §1; A41 |
| 18 | `expandEyes` (olhar para baixo) | Íris no terço de baixo + contato → alarga o olho. **NÃO é multiplicador: é ADITIVO** — esclera **+0,25 (x) / +0,40 (y)**, delineador/máscara **+2,0 de offset**; a **íris não muda de tamanho**. Condição: íris no terço de baixo (`y < altura/3`, com `yAxisOffset = 11`) **e** não seguindo a íris (`isFollowingIris = false`) → `expandEyes = true` | **O mecanismo aditivo dele, exatamente:** esclera +0,25/+0,40, delineador/máscara +2,0, íris sem mudança; mesma condição. A escala-base é medida **ao vivo, a cada quadro**, a partir dos landmarks — o efeito relativo varia com o tamanho do olho da pessoa e não se reduz a um × fixo sem medição ao vivo. | IGUAL (condição); o fator era DIFERENTE como mecanismo (Python ×1,15 na máscara) | AUDITORIA_PARIDADE_V2 §1 e §5.2; A45 |

**Ressalva do item 17 (AUDITORIA_PARIDADE_V2 §1, E-V10-7):** centrado × cru sem diferença clara nos vídeos; o −3 só existe no caminho de vídeo dele — o caminho AO VIVO dele é cru, como o nosso. Aplicar o −3 por ordem e medir no C#.
**Ressalva do item 18 (AUDITORIA_PARIDADE_V2 §5.2):** a condição quase não acontece nos 7 vídeos (0% de íris no terço de baixo) — a validação real é o teste ao vivo.

### 1.5 Máscara e camadas do olho — 3 IGUAL, 1 DIFERENTE (vira IGUAL)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 19 | Máscara de 9 pontos | 9 landmarks por pálpebra (listas A47) | **As mesmas 9 listas, ponto por ponto** (ver §2.3 — as listas exatas estão na §4.2) | IGUAL | PARAMETROS_VERIFICADOS.md §Máscara; A47 |
| 20 | Camadas do olho | Esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 | **Todas as 9 camadas** (a íris superior/inferior dele é uma só camada desenhada no nosso — mesma função) | IGUAL | PARAMETROS_VERIFICADOS.md §Máscara; A12 |
| 21 | **Lentes 1–4 (cores) — DIFERENTE nº 3** | Marrom/verde/azul/cinza (4 anéis, `LENS_NUMBER` 1–4). **RGB exatos do anel (amostrados em memória de `sharedassets0.assets`, texturas `Lens 1..4`, 500×500 px, DXT5): marrom #B46323 (180,2; 99,2; 35,8), verde #B0B88F (176,2; 185,0; 143,2), azul #B1C2D2 (177,2; 194,9; 210,5), cinza #9CACAF (156,4; 172,3; 175,8).** Centro (pupila) (27, 28, 27) opaco nas 4. Mecanismo: **sprite pastel claro desenhado POR CIMA da íris** | **RGB exatos do anel acima + mecanismo dele (sprite claro por cima da íris, não tint multiplicativo escuro).** Mapeamento número → cor confirmado no IL (`SetNewIrisColorAndBrightness`, linhas 44099–44117; `sliderSprites` na ordem 1, 2, 3, 4). Ordem de troca: real → marrom → verde → azul → cinza | DIFERENTE (Python usava tints escuros: marrom RGB 101,67,50; verde 60,110,70; azul 60,100,160; cinza 130,130,135) | AUDITORIA_PARIDADE_V2 §1 e §5.1; A13/A67 |
| 22 | `LENS_NUMBER` padrão | 1 (marrom) | **1 (marrom)** | IGUAL | PARAMETROS_VERIFICADOS.md §Máscara; A68 |

**Ressalva do item 21 (AUDITORIA_PARIDADE_V2 §5.1):** a cor efetiva na tela dele ainda passa por `PickColorFromSlider` (amostra o gradiente do slider na posição do usuário) e pelo slider de brilho — o RGB da textura é a cor-base, não a cor final em cada quadro. O tint atual do Python foi validado visualmente (v1.0: olho natural, sem "olho morto") — clarear sem medir pode piorar a naturalidade; medir `diff_olho`/naturalidade depois.

### 1.6 Fade — 4/4 IGUAL + 1 N/A (todos entram iguais)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 23 | `fadeSpeed` / passo | 0,2 a cada 0,1 s — 5 passos, 0,5 s total | **0,2 / 0,1 s, 0,5 s total** | IGUAL | PARAMETROS_VERIFICADOS.md §Fade; A60/A48 |
| 24 | Sem clamp | Fade-in vai a 1,2; fade-out a −0,2 no último passo | **Sem clamp: vai a 1,2 / −0,2** | IGUAL | PARAMETROS_VERIFICADOS.md §Fade; A60 |
| 25 | `lastFadeType` padrão | 0 = Gradually | **0 = Gradually** | IGUAL | PARAMETROS_VERIFICADOS.md §Fade; A48/A62 |
| 26 | Fecha o olho / perde alinhamento | Fecha → some na hora (`Immediately`); perde alinhamento → some devagar (`Gradually`); voltar mantém o último tipo | **Mesma máquina** (`lastFadeType`) | IGUAL | PARAMETROS_VERIFICADOS.md §Fade; A62 |
| 27 | `increment[]` | 9 constantes `[0; 0,5; 1; 1,5; 2; 1,5; 1; 0,5; 0]`, nunca lido | **NÃO IMPLEMENTAR** (morto nele) | N/A | PARAMETROS_VERIFICADOS.md §Fade; A62 |

### 1.7 Brilho e luz — 6/6 IGUAL (entram iguais)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 28 | Sliders por camada | Manuais (íris/esclera/pupila), faixa 0,5–1,5 | **3 sliders manuais, faixa 0,5–1,5** | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A13/A38 |
| 29 | Brilhos padrão | Íris 0,5 / esclera 1,0 / pupila 0,5 (PlayerPrefs) | **0,5 / 1,0 / 0,5** | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A68 |
| 30 | `autoBrightness` | **Só aviso de pouca luz: média (r+g+b)/3 < 0,5, só nos 5 s iniciais; NÃO ajusta brilho** | **Só aviso, 5 s iniciais, fórmula simples (r+g+b)/3, limiar 0,5. Nunca ajusta brilho.** (A opção `brilho_auto_ajusta` foi DESCARTADA por decisão do Silvio ~03:39 — `brilho_auto` fica como o dele: aviso só.) | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A38 |
| 31 | Checagem de luz | 1× por segundo, enquanto `seconds < 5` | **Reavaliar 1×/s nos 5 s iniciais** | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A38 |
| 32 | Indicadores após 5 s | `DisableLightIntensityIndicator()` + `DisableLowResolutionIndicator()` — os dois desligam | **Os dois somem após 5 s** | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A38/A74 |
| 33 | Indicador de baixa resolução | `ChooseFilterQuality` liga `lowResolution` com "Low", desliga com "Medium"/"High" | **Igual** | IGUAL | PARAMETROS_VERIFICADOS.md §Brilho; A74 |

**Nota nossa (não dele — AUDITORIA_PARIDADE_V2 §4.4):** o Python v1.0 adotou um "claro automático" que vai ALÉM dele (v06: overlay diff 2,55 → 3,26) + reforço de contorno/pupila em luz fraca (aro ×0,7, pupila 0,30+0,70×b). Isso é diferença de decisão registrada, não paridade fingida. No C#, manter como função nossa (decisão D1 — ver §5.4) e medir.

### 1.8 Filtros / resolução — 1 IGUAL, 1 DIFERENTE (vira IGUAL)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 34 | Filtros | Low 2 MP / Medium 3 MP / High 4 MP | **Low 2 MP / Medium 3 MP / High 4 MP** (nomes + valores) | IGUAL (os nomes) | PARAMETROS_VERIFICADOS.md §Filtros; A46 |
| 35 | **Resoluções — DIFERENTE nº 4** | Low **2 MP**, Medium **3 MP**, High **4 MP** (valores de `megaPixels` na cena) | **2 / 3 / 4 MP exatos** (High 4 MP de verdade = 2560×1600) | DIFERENTE (Python: alta 2560×1440 = 3,69 MP) | AUDITORIA_PARIDADE_V2 §1; A46 |

**Ressalva do item 35 (AUDITORIA_PARIDADE_V2 §1, E-V10-4):** um 4 MP de verdade (2560×1600) não é resolução padrão de webcam; 1080p já passa de 33 ms em luz fraca (v06 35,9 ms warp / 34,3 ms overlay). Resolução de trabalho padrão do Python era 640×480 — no C# o filtro é o dele; a resolução de trabalho é decisão do programa novo, a medir (PLANO §4.6).

### 1.9 Gravação — 6 IGUAL, 1 DIFERENTE (vira IGUAL)

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 36 | Tecla de gravação | R (com a tela principal ativa) | **R** (tecla + botão na janela) | IGUAL | PARAMETROS_VERIFICADOS.md §Gravação; A61 |
| 37 | **O que grava — DIFERENTE nº 5** | A tela do app **1920×990 @30, COM os olhos AR** (não a webcam crua) | **A tela do app 1920×990 @30, COM o efeito, POR PADRÃO** | DIFERENTE (Python: padrão era a resolução de trabalho 640×480; a opção 1920×990 existia) | AUDITORIA_PARIDADE_V2 §1; A61 |
| 38 | Codec | H.264 CRF 18, preset ultrafast, tune zerolatency, vflip | **libx264 CRF 18, ultrafast, zerolatency** (o `vflip` dele não se aplica — ver §5.1) | IGUAL | PARAMETROS_VERIFICADOS.md §Gravação; A61/A1 |
| 39 | Áudio | `.wav` f32le 48 kHz estéreo — capta o que o `AudioListener` ouve = **silêncio** (zero `Microphone` no IL) | **Faixa silenciosa 48 kHz estéreo** (efeito igual) | IGUAL | PARAMETROS_VERIFICADOS.md §Gravação; A61/A64 |
| 40 | Nome do arquivo | `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios; diferentes para vídeo e áudio) | **Mesmo padrão** | IGUAL | PARAMETROS_VERIFICADOS.md §Gravação; A61 |
| 41 | Pasta | `%USERPROFILE%\Videos\AICONTACT\Recordings\` | **`Videos/ContatoVisual/Gravacoes`** (pasta nossa; função igual) | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Gravação; A61 |
| 42 | Mux final | `VideoMuxing` junta vídeo + áudio num mp4 final com nome novo; intermediários **APAGADOS** após o mux | **Mux com nome novo; intermediários apagados** (só o mp4 final fica — correção C-A10) | IGUAL | PARAMETROS_VERIFICADOS.md §Gravação; A61/C-A10 |

**Ressalva do item 37 (AUDITORIA_PARIDADE_V2 §1; RELATORIO_TESTE12 §3; ROTEIRO_E7 §2.1):** com 1920 ligada o p90 estourou na v1.1: loop 37,14 → **72,79 ms**; fim a fim com janela 52,88 → **77,62 ms** (~+25 ms no p90 — o encoder FFmpeg a 1920×990 compete com o detector pela CPU). O padrão no código é o dele (1920×990); **só fica ligado de fato se o teste ao vivo (E8) medir p90 < 33 ms com ela ligada** — decisão D5 do plano. Medir no C# e registrar.

### 1.10 Modelos e grafos — 2 IGUAL, 3 DIFERENTE (viram IGUAL), 3 N/A

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 43 | **`face_landmark` — DIFERENTE nº 6** | **1.212.479 B** (TFLite, separado, em `StreamingAssets/mediapipe`) | **Arquivo separado `face_landmark.tflite`, 1.212.479 B** — modelo público do MediaPipe, baixado da fonte oficial; nada vem do pacote dele | DIFERENTE (Python: dentro do bundle único) | AUDITORIA_PARIDADE_V2 §1; A32 |
| 44 | **`iris_landmark` — DIFERENTE nº 7** | **2.539.984 B** (TFLite, separado) | **Arquivo separado `iris_landmark.tflite`, 2.539.984 B** (fonte oficial) | DIFERENTE | AUDITORIA_PARIDADE_V2 §1; A32 |
| 45 | **`face_detection_short_range` — DIFERENTE nº 8** | **222.634 B** (TFLite, separado) | **Arquivo separado `face_detection_short_range.tflite`, 222.634 B** (fonte oficial) | DIFERENTE | AUDITORIA_PARIDADE_V2 §1; A32 |
| 46 | Grafo no Windows | Sempre CPU (`iris_tracking_cpu`); GPU existe mas nunca usa (`_preferableInferenceMode = 1`) | **Sempre CPU** | IGUAL | PARAMETROS_VERIFICADOS.md §Modelos; A34 |
| 47 | Landmarks | 468 (FaceMesh) + íris | **468 + íris** | IGUAL | PARAMETROS_VERIFICADOS.md §Modelos; A10 |
| 48 | Timeout do grafo | 50.000 µs (`_timeoutMicrosec`) | N/A (API do plugin; não exposto) | N/A | PARAMETROS_VERIFICADOS.md §Modelos; A54 |
| 49 | `GpuManager` | Espera ≤ 100 quadros pelo contexto GL; nunca chamado no Windows | **Não existe** (só CPU) | N/A | PARAMETROS_VERIFICADOS.md §Modelos; A53 |
| 50 | `warp.onnx` | Não existe nele (técnica AR, não warp) | **Nosso** (ver §5.4, decisão D1/D2 — o warp é modo nosso, sem referência no mapa dele) | N/A (nosso, não dele) | PARAMETROS_VERIFICADOS.md §Modelos; A12/A15 |

Total dos 3 modelos dele: **3.975.097 B**. Procedência do nosso bundle (continua válida — RELATORIO_TESTE12 §4): `face_landmarker.task` 3.758.596 B, md5 `b0e7274907a1644404fef66b28dd6d85`, byte-idêntico ao download oficial do Google; `warp.onnx` 2.531.703 B, do projeto Icontact (MIT), entradas `img [1,3,64,96]` + `turn [1,2]`, saídas `flow` + `bright`, opset 17.

### 1.11 Telas, câmera virtual e interface — 16 IGUAL, 6 N/A

| # | Parâmetro | Valor dele | Implementar no C# | Estado no Python v1.2 | Fonte |
|---|---|---|---|---|---|
| 51 | Câmera virtual | Filtro DirectShow "UnityCam" (RGB 24/32/ARGB; registro via `Register.bat` ausente) | **Embutida, DirectShow, via UnityCapture (MIT)** com CLSIDs próprios e nome **"Contato Visual Virtual Camera"** (pacote pronto em `teste-02/camera-virtual/`; interop C# a escrever). OBS Virtual Camera como alternativa. Ver §5.2. | IGUAL (função) — mas PIOR na prática no Python (dependia do OBS instalado; A23) | PARAMETROS_VERIFICADOS.md §Telas; A23/A31/A49 |
| 52 | Splash | 2,5 s (GO 372, `SplashScreen`) | **2,5 s** | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A65/A72 |
| 53 | Portão do pagamento | `DisplayNextScreen` 2,5 s; só a tela 5 liga o núcleo | **NÃO EXISTE** (sem pagamento — ver §7) | N/A | PARAMETROS_VERIFICADOS.md §Telas; A65/A70 |
| 54 | Tela principal | GO 427 (`MainScreenScreen`) | **Janela única** (vídeo à esquerda + painel à direita) | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Telas; A65/A70/A72 |
| 55 | Painel Settings / painel de brilho | `ToggleSettingsPanel` / `ToggleBrightnessAdjuster` | **Painel único por seções, na ordem da §3** | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Telas; A72 |
| 56 | Tela dividida | `splitScreenToggle`, desligado por padrão (`isSplitScreen = 0`) | **Toggle, desligado por padrão** | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A67/A72 |
| 57 | Contorno do rosto | `faceOutlines` (4 GOs) + `faceOutlineToggle`, ligado por padrão | **Ligado por padrão**; oval de 36 pontos, traço fino (a geometria exata dos 4 GOs dele não foi mapeada — só existência, interruptor e padrão) | IGUAL (função + padrão) | PARAMETROS_VERIFICADOS.md §Telas; A75 |
| 58 | Botão de estado | `cameraEyeContactButton` (Semi/No/Full) | **Botão único** (tecla E) — ciclo Semi → Full → No → Semi | IGUAL (os estados; a ordem do ciclo é nossa) | PARAMETROS_VERIFICADOS.md §Telas; A40/A72 |
| 59 | Fonte arquivo de vídeo | `Mode()`/`SetMode()` (webcam ou vídeo pré-gravado) | **Webcam (padrão) ou arquivo de vídeo** com o efeito aplicado | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A67 |
| 60 | Botões de câmera | `WebCamTexture.devices` | **Câmera 0–3** na janela | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A67 |
| 61 | Mensagem de centro | "Face Center" / `faceNotInCentered` | **"centralize o rosto"** (rótulo nosso, em português; o limite é o DESCONHECIDO do item 12) | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Telas; A44/A67 |
| 62 | `currentEyeContactState` padrão | 0 = SemiEyeContact | **Semi** | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A48 |
| 63 | `isSplitScreen` padrão | 0 (desligado) | **Desligado** | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A48 |
| 64 | `mediaPipeSolution` | GO 592 nasce inativo; só o `SpawnLens` liga | **Detector carrega na abertura** (sem portão — liga direto) | IGUAL (função; sem portão) | PARAMETROS_VERIFICADOS.md §Telas; A65 |
| 65 | Atalhos | Esc fecha; x tela dividida; a brilho; s configurações | **Esc fecha; X tela dividida; A brilho auto; S traz a janela para frente; R grava; Q sai** (ver §3.3 — a lista completa) | IGUAL | PARAMETROS_VERIFICADOS.md §Telas; A44/A52 |
| 66 | `OnCameraChanged` | Para a solução, recria a fonte e dá `Play()` | **Troca de fonte/câmera sem reiniciar o programa** | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Telas; A56 |
| 67 | Debug `ModalButton` / Graph Config | 5 botões, painel de exemplo do MediaPipe (vivo no app) | **NÃO FAZER** (resto de exemplo — ver §7) | N/A | PARAMETROS_VERIFICADOS.md §Telas; A58 |
| 68 | Botão "AICONTACT" (abre o site) | Abre `facestream.ai/aicontact` | **NÃO EXISTE** (não temos site para abrir) | N/A | PARAMETROS_VERIFICADOS.md §Telas; A72 |
| 69 | Logout / login | Conta de usuário | **NÃO EXISTE** (sem conta) | N/A | PARAMETROS_VERIFICADOS.md §Telas; A72 |
| 70 | Trial / PayPal / IAP / Termos | Trial local 13 dias; PayPal `api.paypal.com`; IAP ramo morto; Termos | **NÃO EXISTE** (totalmente gratuito — ver §7) | N/A | PARAMETROS_VERIFICADOS.md §Telas; A18/A33/A36/A59 |
| 71 | `appVersion` | 0 = PayPal (cena) | **NÃO EXISTE** | N/A | PARAMETROS_VERIFICADOS.md §Telas; A48 |
| 72 | `PreferenceManager` (8 chaves) | `CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`, `LENS_NUMBER`, `IRIS/SCLERA/PUPIL_COLOR_BRIGHTNESS` | **PlayerPrefs com as 4 chaves funcionais** (ver §5.3); as 4 de licença não existem | IGUAL (função) | PARAMETROS_VERIFICADOS.md §Telas; A68 |

**Balanço da §1 (auditoria v2):** 52 IGUAL, 8 DIFERENTE (itens 13, 17, 21, 35, 37, 43, 44, 45 — todos já nascem IGUAIS no C#, com os valores exatos acima), 0 FALTA, 1 DESCONHECIDO (item 12), 11 N/A. **No C# o alvo é 0 DIFERENTE nos parâmetros**, restando só o DESCONHECIDO do centro (item 12) e as divergências com motivo de arquitetura (§5.4).

---

## 2. Lista de funções do programa — do Python (medido) para as classes C#

O Python v1.2 tem **4.005 linhas** (`contato_visual.py` 3.081 + `janela_controle.py` 924) e **108 entradas def/class** medidas por `grep` (67 em `contato_visual.py` + 41 em `janela_controle.py`; o plano cita "71 definições" — a contagem exata por arquivo está abaixo; o mapeamento cobre todas). Não existe conversor automático Python → C# — é reescrita, não tradução (PILHA_TECNOLOGIA.md §2.3). As classes C# abaixo são a proposta de organização; os nomes de classe são nossos (a estrutura dele é uma cena só com `AICONTACTManager`, `MainScreenHandler`, camadas `Iris`/`Sclera`/`Glint`/`EyeLiner`/`EyeMask`, `PreferenceManager` — A66).

### 2.1 Núcleo de visão — `Rosto` (Python `contato_visual.py` 576–620) → classe C# `FaceTracker`

| Função Python | O que faz | Classe C# / onde vai |
|---|---|---|
| `Rosto.__init__(escala_deteccao, confianca_minima)` | Cria o detector (Face Landmarker, `RunningMode.VIDEO`, `num_faces=1`) | `FaceTracker` — construtor; carrega os 3 TFLite separados (itens 43–45) |
| `Rosto.achar(bgr, tempo)` | Roda o detector no quadro; devolve landmarks (468 + íris) ou `None` | `FaceTracker.Detect(frame, timestamp)` |
| `angulos_cabeca(p)` | Ângulos da cabeça a partir dos landmarks | `FaceTracker.HeadAngles(landmarks)` |
| `rolagem_cabeca(p)` | Rolagem: `atan2` dos landmarks 4/168 em graus (fórmula do item 10) | `FaceTracker.HeadRoll(landmarks)` |
| `largura_olho(p)` | Largura do olho (para a escala-base do `expandEyes` e do contorno) | `FaceTracker.EyeWidth(landmarks)` |
| `abertura(p, olho)` | Abertura do olho — **no C# vira a métrica dele (item 13): `Quaternion.Angle − 80`, landmarks 190/133/159** | `FaceTracker.EyeOpenAngle(landmarks, eye)` |
| `diametro_iris(p, olho)` | Diâmetro da íris | `FaceTracker.IrisDiameter(landmarks, eye)` |
| `leitura_olhar(p)` | Leitura completa do olhar (posição da íris, terço da tela, etc.) | `FaceTracker.GazeReading(landmarks)` |

### 2.2 Correção — `Corretor` (Python `contato_visual.py` 920–2040) → classes C# `EyeContactCorrector` + `EyeLayerRenderer`

| Função Python | O que faz | Classe C# / onde vai |
|---|---|---|
| `Corretor.__init__(cfg, threads, semente)` | Estado do corretor (modo, temporização, pupila, fade, calibração) | `EyeContactCorrector` — construtor |
| `Corretor.reiniciar()` | Zera o estado (novo vídeo/fonte) | `EyeContactCorrector.Reset()` |
| `estado_contato_nome(ligado, temporizar)` / `proximo_estado_contato(ligado, temporizar)` | Nome do estado e próximo do ciclo Semi → Full → No → Semi | `EyeContactCorrector.StateName()` / `CycleState()` |
| `Corretor._sortear_tempo_contato()` | Sorteia 5–10 s / 3–5 s (itens 1–2) | `EyeContactCorrector.RollTiming()` |
| `Corretor.contagem_texto()` | Texto MM:SS da contagem de 300 s (item 4) | `EyeContactCorrector.CountdownText()` |
| `Corretor.comecar_calibracao()` / `Corretor._calibrar(leitura, olhos_abertos, p)` | Calibração do centro da íris (botão/tecla C) | `EyeContactCorrector.StartCalibration()` / `Calibrate(...)` |
| `Corretor._olho_coberto(quadro, p, olho, i, ...)` | Guarda de oclusão (dois sinais) — proteção NOSSA, sem correspondente nele | `EyeContactCorrector.IsEyeOccluded(...)` |
| `Corretor._atualizar_fade(i, alvo, dt)` | Fade 0,2/0,1 s, sem clamp (itens 23–26) | `EyeContactCorrector.UpdateFade(...)` |
| `Corretor.corrigir(quadro, p, tempo)` | **O loop principal da correção**: temporização, rolagem, olho aberto, centro, expansão, pupila, fade; decide warp/geometric/overlay por quadro | `EyeContactCorrector.Correct(frame, landmarks, time)` |
| `Corretor._alvo_iris(p, olho, i)` | Alvo da íris (offsets ×0,25, 8/9/11, centragem −3 — itens 15–17) | `EyeContactCorrector.IrisTarget(...)` |
| `Corretor._mascara_olho(p, i, ...)` | Máscara de 9 pontos por pálpebra (item 19) | `EyeLayerRenderer.EyeMask(...)` |
| `Corretor._desenhar_overlay(saida, quadro, p, olho, i, ...)` | **Overlay em camadas** (item 20): esclera, íris, sombra, delineador, máscara, pupila, glint, lentes (RGB item 21) | `EyeLayerRenderer.DrawOverlay(...)` |
| `Corretor._girar_geometrico(saida, quadro, p, olho, giro, i, ...)` | Modo geométrico (nosso — §5.4) | `EyeContactCorrector.GeometricShift(...)` |
| `Corretor._girar_olho(saida, quadro, canto_a, canto_b, giro, i, ...)` | Gira o olho recortado (base do warp e do geométrico) | `EyeContactCorrector.RotateEye(...)` |
| `Corretor._desenhar_contorno(saida, p)` | Contorno do rosto, oval de 36 pontos (item 57) | `EyeLayerRenderer.DrawFaceOutline(...)` |
| `OneEuro.__init__/__call__` | Filtro One Euro (suavização do movimento) | `OneEuroFilter` (classe utilitária) |
| `caindo/caindo_suave/subindo/suavizar_subida` | Curvas de interpolação (fade, transições) | Funções utilitárias em `EyeContactCorrector` / `MathUtils` |
| `cor_pele(p, quadro)` | Cor da pele (para o claro automático em luz fraca — função nossa) | `EyeContactCorrector.SkinColor(...)` |
| `levantar_reflexo(caixa_bgr, centro_iris, diametro)` | Proteção de reflexo — função NOSSA | `EyeContactCorrector.LiftReflection(...)` |
| `recortar(quadro, canto_a, canto_b, giro_caixa)` / `caixa_olho(...)` | Recorte do olho com giro | `EyeContactCorrector.CropEye(...)` |
| `borda(t)` | Métrica de borda (naturalidade — E-V10-6: `desloc_rel` teto 0,35 + borda) | `EyeContactCorrector.EdgeMetric(...)` |
| `criar_sessao(caminho, threads)` / `rodar_warp(sessao, entrada, giro)` / `deformar(entrada, mapa)` | **Warp ONNX** (nosso — §5.4, decisão D2: provar o runtime ONNX no Unity antes de integrar) | `WarpEngine` (classe nova; runtime ONNX a provar na E3) |

### 2.3 Entrada, saída e gravação

| Função Python | O que faz | Classe C# / onde vai |
|---|---|---|
| `abrir_camera(indice, largura, altura)` | Abre a webcam (índice 0–3) | `VideoSource.OpenCamera(index, w, h)` (WebCamTexture) |
| `abrir_fonte(fonte, camera, arquivo, largura, altura)` | Escolhe webcam ou arquivo de vídeo | `VideoSource.Open(...)` |
| `ler_fonte(cap, fonte)` | Lê um quadro da fonte | `VideoSource.ReadFrame()` |
| `abrir_virtual(largura, altura, backend, nome)` | Abre a câmera virtual (backend `auto`/`obs`/`unitycapture`) | `VirtualCamera.Open(...)` — interop C# com UnityCapture (§5.2) |
| `compor_previa(quadro, saida, dividida)` | Compõe a prévia (real \| efeito, com linha e rótulos) | `MainScreen.ComposePreview(...)` |
| `desenhar_splash(largura, altura)` | Splash 2,5 s | `SplashScreen.Draw()` (2,5 s — item 52) |
| `GravadorSessao.__init__/__init__` + `gravando/_aleatorio/_nome/_ajustar_tamanho/iniciar/_escrever/gravar/_fechar_entrada/parar/ms_media/ms_p90` | **Gravação da sessão** (itens 36–42): FFmpeg em thread com fila, nome data-hora + 5 aleatórios, mux final, intermediários apagados | `SessionRecorder` (classe C#: `System.Diagnostics.Process` + threads + fila; FFmpeg público) |
| `aplicar_ui(janela, cfg, corretor, ms_medio)` | Aplica o estado da janela ao loop (tecla e controle escrevem no MESMO estado — lição B2) | `MainScreen.ApplyUiState()` |
| `nome_perfil(cfg)` | Nome do perfil de alcance ativo | `EyeContactCorrector.ActiveProfileName()` |
| `carregar_config()` / `salvar_config(cfg)` / `configurar_log()` | Persistência — **no C# vira PlayerPrefs (§5.3)** | `PreferenceManager` (PlayerPrefs) |
| `main()` | Loop principal (30 fps, `time.monotonic()`) — **no C# vira corrotinas Unity** (`EyeContactTiming`, `PupilDilation`, `FadeFilter`, `CountdownCoroutine`) | `AicontactManager` / `MainScreenHandler` (nomes nossos; a cena é `Main Scene`, uma só — decisão D9) |

### 2.4 Interface — `JanelaControle` (Python `janela_controle.py` 116–880) → cena Unity `Main Scene` (uGUI)

| Função Python | O que faz | Equivalente C#/Unity |
|---|---|---|
| `JanelaControle.__init__/run/_construir(raiz)` | Janela única (thread Tk) + construção das 15 seções | Cena `Main Scene` (Canvas uGUI) — **uma só janela; sem modo de duas janelas** (lição B1) |
| `_secao_fonte/_secao_cor/_secao_brilho/_secao_resolucao/_secao_dividida/_secao_contorno/_secao_contato/_secao_temporizacao/_secao_calibracao/_secao_protecoes/_secao_camera/_secao_camera_virtual/_secao_centro/_secao_previa/_secao_estado` | As 15 seções, na ordem da §3 | Painel Settings, mesma ordem (§3) |
| `ler/consumir/pedir/mostrar_previa_bgr/ler_tecla/previa_ms` | Comunicação loop ↔ janela | Corrotinas + eventos Unity (sem thread separada) |
| `escrever_status(ms, estado, contato, trocas, calibrado, modo, ...)` | Linha de estado (ms, estado, contato) | Texto de estado na tela principal |
| `ciclar_estado/desligar_contato/_ciclar_estado_contato` | Botão único de estado (E) | `cameraEyeContactButton` (botão único, §3) |
| `mostrar/_trazer_para_frente` | Traz a janela para frente (tecla S) | `MainScreen.BringToFront()` |
| `_set/_ao_teclar/_ao_fechar/_atualizar_previa/_atualizar_rotulos/_ao_mudar_aleatorio/_escolher_arquivo/_rotulo_resolucao/_valor_resolucao` | Eventos de UI, atalhos, rótulos | Handlers uGUI (`Button.onClick`, sliders, toggles) |
| `_bgr_para_foto(quadro)` | Conversão do quadro para a prévia | RenderTexture da prévia |

**Contagem das funções (medida):** `contato_visual.py` 67 entradas def/class; `janela_controle.py` 41. O PLANO_DESENVOLVIMENTO.md §2.3 cita "71 definições" para o programa — a contagem por `grep` aqui é 108 no total; a diferença é de critério (o plano conta as definições do núcleo sem os métodos da janela). **O que importa: todas as funções acima estão mapeadas; nenhuma ficou sem classe de destino.**

### 2.5 Listas exatas que o C# precisa copiar (números, não texto dele)

**Máscara de 9 pontos por pálpebra (A47 — PARAMETROS_VERIFICADOS.md §Máscara; AUDITORIA_PARIDADE_V2 §1):**
- Olho 0, cima: `(133, 173, 157, 158, 159, 160, 161, 246, 33)`
- Olho 0, baixo: `(133, 155, 154, 153, 145, 144, 163, 7, 33)`
- Olho 1, cima: `(263, 466, 388, 387, 386, 385, 384, 398, 362)`
- Olho 1, baixo: `(263, 249, 390, 373, 374, 380, 381, 382, 362)`
- Cantos: olho 0 = 33/133; olho 1 = 362/263. Landmarks da rolagem: 4/168. Landmark do centro: 195. Landmarks do olho aberto: 190/133/159.

**Contorno do rosto (Python `contato_visual.py` 418, `CONTORNO_ROSTO`):** oval de 36 pontos FaceMesh (lista no código congelado — ler de lá na E4; a geometria exata dos 4 GOs dele não foi mapeada).

**Ordem das lentes (Python `contato_visual.py` 405, `CORES_IRIS_ORDEM`):** real → marrom → verde → azul → cinza → real. (`LENS_NUMBER` 1–4 = marrom/verde/azul/cinza; "real" é a nossa 5ª opção, sem lente.)

---

## 3. Telas e layout — uma janela só, painel à direita, na ordem do uso

Fonte principal: LAYOUT_AICONTACT.md §1–§2 + RELATORIO_TESTE13 §4.2 + AUDITORIA_PARIDADE_V2 §3 (A72).

### 3.1 As telas — só 2 existem

| Tela | O que é | Fonte |
|---|---|---|
| **Splash** | Tela inicial, 2,5 s, com o nome do programa + versão + "carregando o detector..." (a janela nasce antes do modelo). (Limitação conhecida — decisão D7 do plano: no Unity 2022.3 LTS o Personal NÃO pode desativar o splash "Made with Unity"; o build Personal mostra o splash da Unity ANTES do nosso splash de 2,5 s. Diferença visível aceita; não trocar a versão dele por causa disso.) | A72 (GO 372); PLANO D7 |
| **Principal** | A tela do programa (GO 427 dele). Vídeo ao vivo com os olhos AR à esquerda; painel Settings à direita. | A72 (GO 427) |

**Não existem:** trial (GO 457), PayPal (GO 508), IAP (GO 557), Termos (GO 157), login/logout, botão de site, painel de debug — ver §7.

### 3.2 Ordem exata dos controles no painel Settings

A ordem em que o usuário passa pela interface é o próprio fluxo de uso. **Na ordem (LAYOUT_AICONTACT.md §1; PLANO §E4):**

1. **Fonte** — dois ícones no lado direito do painel: **webcam** (padrão, selecionado — o efeito trabalha na webcam ao vivo) e **vídeo** (abre um vídeo pré-gravado e aplica o efeito nos olhos da pessoa do vídeo).
2. **Cor da íris** — **4 botões em anel** (`irisButtonRings`, 4 GOs na cena dele) — marrom, verde, azul, cinza; cada botão tem um anel que marca o selecionado. (No nosso, a 5ª opção "real" mantém a cor da pessoa.)
3. **Brilho por camada** — **3 sliders manuais**: íris, esclera, pupila (faixa 0,5–1,5; padrão 0,5 / 1,0 / 0,5 — item 29). O usuário ajusta cada um olhando a **visão em tela dividida** (split-screen): de um lado o olho real, do outro o olho AR, até os dois combinarem. O ajuste é visual, não numérico.
4. **Resolução** — filtro Low 2 MP / Medium 3 MP / High 4 MP (item 35).
5. **Tela dividida** — `splitScreenToggle`, **desligado por padrão** (`isSplitScreen = 0`). Só na prévia; a câmera virtual manda o quadro inteiro com o efeito.
6. **Contorno do rosto** — `faceOutlineToggle`, **ligado por padrão** (item 57).
7. **Contato** — botão único Semi/No/Full (tecla E), **com a contagem 5:00 ao lado** (MM:SS visível; botão some durante a contagem; corte no zero — item 4).
8. **Temporização** — contato 5–10 s / pausa 3–5 s, aleatório (ou fixo, como opção nossa herdada do Python).
9. **Calibração** — botão + tecla C (calibrar o centro da íris); apagar calibração = tecla K (o X era apagar calibração no Python e virou tela dividida, como o dele).
10. **Proteções** — proteger reflexo, guarda de oclusão (funções nossas — §5.4).
11. **Câmera** — botões câmera 0–3.
12. **Câmera virtual** — backend (própria / OBS) + nome; estado visível.
13. **Centro** — mensagem "centralize o rosto" quando o rosto não está no centro (item 61; limite = DESCONHECIDO, item 12).
14. **Prévia** — o vídeo com o efeito (grande, à esquerda); mostrar/ocultar prévia.
15. **Estado** — ms/quadro, estado do contato, trocas, calibrado, modo.

**Fora do painel:** mensagem de centro (item 61) e os avisos (pouca luz, baixa resolução — somem após 5 s, item 32).

**Regra do layout (LAYOUT_AICONTACT.md §2; RELATORIO_TESTE13 §4.2):** o vídeo fica grande e os controles ficam ao lado, **um por linha, cada um com nome e valor visível**. Nada escondido em menu, nada que exija lembrar tecla. Um painel só, à direita, na ordem do uso (fonte → cor do olho → brilho por camada → resto). Cada ajuste tem um controle visível (cor = 4 botões com anel; brilho = 3 sliders com nome e valor; fonte = 2 ícones). A tela dividida serve para calibrar. O aviso de pouca luz é só um aviso. O essencial fica fora do painel.

**O que o Python tinha a mais e o C# mantém como função (sem correspondente exato nele):** perfil de alcance, força do contato, proteger reflexo, guarda de oclusão, mostrar/ocultar prévia, sair — posicionados no mesmo painel, na mesma ordem de uso, sem quebrar a ordem dele (RELATORIO_TESTE13 §4.2).

**Detalhes da cena dele que confirmam a organização (LAYOUT_AICONTACT.md §1):** `_canvas` (GO 1153) e `_image` (GO 2137) no `AICONTACTManager` (GO 174); `dilationSpeed = 0,01`, `fadeSpeed = 0,2`, estado inicial `SemiEyeContact`.

### 3.3 Atalhos

| Tecla | Função | Fonte |
|---|---|---|
| **Esc** | Fecha o programa | PARAMETROS_VERIFICADOS.md §Telas; A44/A52 |
| **X** (e D, atalho antigo nosso) | Tela dividida | PARAMETROS_VERIFICADOS.md §Telas; A44/A52 |
| **A** (e B, atalho antigo nosso) | Brilho auto (liga/desliga o aviso) | PARAMETROS_VERIFICADOS.md §Telas; A44/A52 |
| **S** | Traz a janela para frente (o painel de configurações) | PARAMETROS_VERIFICADOS.md §Telas; A44/A52 |
| **R** | Grava (tecla + botão) | Item 36; A61 |
| **Q** | Sair | RELATORIO_TESTE13 §1 (frente V) |
| E | Cicla o estado Semi → Full → No → Semi | Item 58; A40 |
| C | Calibrar | RELATORIO_TESTE13 §1 |
| K | Apagar calibração | RELATORIO_TESTE13 §1 |
| N | Contorno do rosto (liga/desliga) | RELATORIO_TESTE13 §1 (A75) |
| V | Troca de modo (warp → geométrico → overlay) | Função nossa (Python `contato_visual.py`) |
| I | Troca a cor da íris (real → marrom → verde → azul → cinza) | Função nossa (A67) |
| T | Temporizar contato (liga/desliga) | Função nossa |
| H | Proteger reflexo (liga/desliga) | Função nossa |
| O | Guarda de oclusão (liga/desliga) | Função nossa |
| L | Próximo perfil de alcance | Função nossa |
| M | Meu modelo (redesenho — dá retorno visível mesmo sem modelo; lição B18) | Função nossa |
| G | Liga/desliga o contato (botão da janela) | Função nossa |
| + / − | Força do contato (+0,05 / −0,05) | Função nossa |

**Lição B2 (RELATORIO_TESTE13 §2 — buraco que o C# nasce sem):** tecla e controle da janela escrevem no **MESMO** estado — nunca um desfaz o outro. No Python, as teclas G V I D X N T B A H O + − mudavam o `cfg` e a janela desfazia no quadro seguinte.

---

## 4. Lógica — os números que fazem o olhar

### 4.1 Temporização e estados (A39/A40/A73)

- Contato **5–10 s** aleatório (`Random.Range(5, 11)`); pausa **3–5 s** aleatório (`Random.Range(3, 6)`).
- Estados **Semi=0, No=1, Full=2**; inicial **Semi**. Semi = ciclo (temporiza); No = segue a íris; Full = trava na câmera.
- Contagem **300 s**, visor MM:SS, **COM o corte**: no zero chama `CameraEyeContact(1)` = NoEyeContact; o botão de estado some durante a contagem. Começa no `Setup` e no fim do `SpawnLens` (quando as camadas nascem, ou seja, com o primeiro rosto) — no nosso, começa com o primeiro rosto.
- **Lição B3 (RELATORIO_TESTE13 §2):** `dt` com teto (ex.: 1/30 s) para a contagem nunca saltar segundos inteiros ao religar o contato (no Python saltou 299,019 → 293,910 num quadro; junto saltavam `tempo_estado` e a respiração da pupila).
- **Lição B12:** a trava da contagem vale para botão, tecla E e checkboxes (no Python a tecla E ciclava o estado durante a contagem mesmo com o botão desabilitado).

### 4.2 Cabeça, rolagem e centro (A34/A42/A44)

- Rolagem: `Atan2(pos[4] − pos[168]) × 57,29578 + 90`, landmarks 4/168. Limite **±20°**; volta a valer dentro de **±18°** (histerese 2°).
- `xAxisOffset = ângulo × 0,25`; `yAxisOffset` 8 (cima) / 9 (meio) / 11 (baixo) por terço da tela; centragem `(xAxisOffset − 3)` / `(yAxisOffset − 3)` (item 17).
- `straightFace`: por olho, |ângulo| **< 10°** → reto; posição = íris real.
- Centro: landmark **195** vs centro, `distanceBuffer = 15` + aviso "centralize o rosto" — **DESCONHECIDO de escala** (item 12): o valor 15 está em unidades do mundo Unity e a conversão mundo → tela depende da câmera ortográfica / canvas da cena — dado que não está no pacote. Só fecha medindo o app dele rodando ou aceitando o limite calibrado do Python (60 px a 640). **Registrar a equivalência adotada e o que o E8 vai confirmar.**
- **Lições B9/B10/B11 (RELATORIO_TESTE13 §2):** avisos com limiares que distingam problema real de cena normal. No Python: "centralize o rosto" ligado em ~100% dos quadros de 5/7 vídeos (distância 73–142 px vs limite 60 px); "rosto pequeno" em 100% do v05 enquanto o warp corrigia 100%; aviso de pouca luz disparando em vídeo normal (v04, luz 0,40–0,42 — limiar 0,5; só v06, 0,205, é escuridão de verdade).

### 4.3 Olho aberto (A43) — item 13

- `Quaternion.Angle − 80`; landmarks **190/133/159**; fecha **> 90°**, reabre **< 85°** (histerese 5°).
- Ressalva medida: a métrica dele erra 9–12% dos quadros com o olho aberto (E-V10-1) — medir no C# e decidir com número (ver §1.3, item 13).

### 4.4 Pupila (A37/A48)

- Escala **0,5–1,2×** (respira); passo **0,01 a cada 0,1 s** (`dilationSpeed = 0,01`); limites aleatórios min 0,5–1,0 / max 1,0–1,2.

### 4.5 Fade (A60/A62)

- Alfa linear, passo **0,2 a cada 0,1 s** — 5 passos, **0,5 s** total, RGB preservado, **sem clamp** (fade-in vai a 1,2; fade-out a −0,2 no último passo). `lastFadeType` padrão 0 = Gradually. Fecha o olho → some na hora (`Immediately`); perde alinhamento → some devagar (`Gradually`); voltar mantém o último tipo.

### 4.6 Expansão ao olhar para baixo (A45) — item 18

- Condição: íris no terço de baixo da tela (`y < altura/3`, com `yAxisOffset = 11`) **e** contato ligado (`isFollowingIris = false`) → `expandEyes = true`.
- Efeito **aditivo**: esclera **+0,25 (x) / +0,40 (y)**, delineador/máscara **+2,0 de offset**; a **íris não muda de tamanho**.

### 4.7 Brilhos e luz (A38/A68/A74)

- Sliders manuais por camada, faixa 0,5–1,5; padrão **íris 0,5 / esclera 1,0 / pupila 0,5**.
- `autoBrightness`: **só aviso** — média (r+g+b)/3 < 0,5, só nos 5 s iniciais; não ajusta brilho. Checagem 1×/s nos 5 s iniciais. Os dois indicadores (pouca luz + baixa resolução) somem após 5 s.
- Indicador de baixa resolução: liga com "Low", desliga com "Medium"/"High".

### 4.8 Calibração e setup (LAYOUT_AICONTACT.md §1)

- **Primeira vez:** prompts de setup e calibração — ajustar a luz do ambiente e a posição da câmera (nem acima das sobrancelhas, nem abaixo do queixo).
- Calibração do centro da íris (botão + tecla C); apagar calibração = tecla K.

---

## 5. Gravação, câmera virtual, persistência e modos

### 5.1 Gravação (A5/A61/A64)

- Tecla **R** (com a tela principal ativa) + botão na janela.
- Grava a **tela do app 1920×990 @30, COM os olhos AR** (não a webcam crua) — **por padrão** (item 37, com a ressalva do p90 — §1.9).
- FFmpeg embutido (**público** — o `ffmpeg.exe` dele é do RockVR, proprietário, não reutilizável): H.264 **CRF 18, preset ultrafast, tune zerolatency**, 30 fps. O `vflip` dele não se aplica no nosso caminho (o OpenCV já estava direito; no Unity, verificar a orientação do quadro gravado).
- Áudio: `.wav` f32le 48 kHz estéreo que capta **silêncio** (zero `Microphone` no código dele, A64 — os únicos sons são cliques curtos de UI).
- Nome `yyyy-MM-dd-HH-mm-ss-XXXXX` (5 aleatórios, diferentes para vídeo e áudio); pasta `Videos/ContatoVisual/Gravacoes`; ao parar, mux junta os dois num mp4 final com nome novo e os **intermediários são apagados** (C-A10).
- Escrita em thread própria com fila (nunca travar o loop — o Python v0.7 aprendeu isso com medição: escrever direto no pipe travou até 46 ms).
- Verificação (PLANO §E6): 120 quadros gravados, 0 descartes, final 1920×990 h264+aac com o tempo certo; nome no padrão; intermediários apagados; o loop não passa de 33 ms por causa da gravação.

### 5.2 Câmera virtual (A23/A24/A31/A49)

- **Embutida, DirectShow, via UnityCapture (MIT)** — o UnityCam dele é proprietário e não reutilizável; o UnityCapture é o mesmo protocolo (ancestral do UnityCam) e já está pesquisado com pacote pronto em `teste-02/camera-virtual/` (README, PATCH_CONTATO_VISUAL.md, build.bat, instalar/desinstalar.bat, ContatoVisualVirtualCamera.iss, validar_camera.py; CLSIDs próprios — filtro 64 `{41538128-EE05-4B37-92FE-039C222837EE}`; nome **"Contato Visual Virtual Camera"**).
- No C# a chamada muda: **interop C# com o plugin nativo** (o pyvirtualcam não existe em C#). O app registra a câmera sozinho (como ele faz — não há instalador no pacote dele, A4).
- Alternativa: saída via **OBS Virtual Camera** (o caminho do Python v1.2, que funciona). Seleção de backend na interface (própria / OBS), com o estado visível.
- Compilar/instalar/validar a DLL **só existe no Windows** (E5/E8) — Visual Studio 2022 (C++ + Windows 10 SDK), clone do UnityCapture no commit `3ed54c3`, aplicar o patch, `build.bat` (Release x64 + Win32), instalar como admin (`regsvr32`, `C:\Program Files\ContatoVisual\`), validar com 60 quadros. **Só depois do primeiro teste ao vivo, não no mesmo passo** (ROTEIRO_E7 §4).
- Caminho do quadro (A24): webcam → MediaPipe → render com olhos AR → DirectShow → Zoom/Teams/Meet.
- Limitação conhecida (a mesma do OBS): o app Câmera do Windows, Configurações e apps UWP/Store NÃO veem câmeras DirectShow — só Zoom/Teams/Discord/OBS/Chrome e apps que enumeram DirectShow. Isso é esperado, não é defeito.
- **Lição B5/B6 (RELATORIO_TESTE13 §2):** falha de fonte tenta **uma vez** e a janela mostra a fonte REAL (no Python, a troca que falhava tentava reabrir a câmera a cada quadro e o rótulo mentia sobre a fonte; o botão Câmera 1 em modo arquivo reiniciava o vídeo do começo).
- **Lição B13:** orientação por plataforma (no Linux a mensagem mandava instalar o OBS; a correção é `modprobe v4l2loopback`).

### 5.3 Persistência — PlayerPrefs, 4 chaves funcionais (A68)

| Chave PlayerPrefs | Valor padrão | Fonte |
|---|---|---|
| `LENS_NUMBER` | 1 (marrom) | A68 |
| `IRIS_COLOR_BRIGHTNESS` | 0,5 | A68 |
| `SCLERA_COLOR_BRIGHTNESS` | 1,0 | A68 |
| `PUPIL_COLOR_BRIGHTNESS` | 0,5 | A68 |

As outras 4 chaves dele (`CREDENTIALS`, `TRIAL_STARTING_DATE`, `SUBSCRIPTION_ID`, `TERMS_AND_CONDITIONS_STATUS`) são de licença — **não existem** no nosso (ver §7). O Python usava `config.json` + `PADRAO` — no C# é PlayerPrefs (decisão D4 do plano: é o mecanismo dele e o trivial em Unity).

### 5.4 Modos — overlay dele primário + warp e geométrico nossos (decisões D1/D2)

| Modo | Origem | Papel no C# |
|---|---|---|
| **Overlay (AR)** | **Dele (A12)** — desenha esclera, íris sup/inf, sombra, delineador, máscara, pupila, glint, lentes 1–4 alinhados aos landmarks da íris; não deforma pixel nenhum | **Modo primário para a paridade com ele.** É nesse modo que a comparação é 1:1. |
| **Warp** | **Nosso** — ONNX, deforma os pixels do olho (A15: ele não tem warp nem modelo generativo) | **Modo padrão** (decisão D1: o warp corrige mais que o overlay — v1.2: warp 87–100% vs overlay 54–82% corrigindo; descartá-lo faria o nosso PIOR que o Python v1.2). **Risco a provar (D2):** precisa de runtime ONNX no Unity (ONNX Runtime via pacote NuGet/plugin, ou Barracuda com importação ONNX — opset 17). Compatibilidade NÃO garantida — provar com teste na E3 ANTES de integrar. Se o ONNX no Unity se provar inviável, o warp vira limitação documentada (geométrico + overlay cobrem) e o Silvio decide com os números. |
| **Geométrico** | **Nosso** — move a íris por geometria, sem ONNX | Portável por construção; cobre o warp se o ONNX falhar. |

**Funções nossas sem correspondente no mapa dele (re-derivar do Python, não copiar de referência — RELATORIO_TESTE13 §4.1):** proteção de reflexo, guarda de oclusão (dois sinais), claro automático em luz fraca, perfil de alcance (nvidia-20-30 etc.), força do contato. O overlay em perfil fica **desligado** por decisão (E-V10-9: glint flutuando sobre olho de lado — medido); o plano B cobre em warp/geometric (v03 414×, v07 576×).

**Números do overlay que o C# herda como referência (AUDITORIA_PARIDADE_V2 §4.2):** `overlay_olhar_fator = 1,5`, teto 0,35 (E-V11-1 — naturalidade: diff +3–6% sem deformar; fator 2,0 e teto 0,50/0,70 REJEITADOS por olho âmbar assimétrico em close-up, v02 q181). Métrica de naturalidade (E-V10-6): `desloc_rel` teto 0,35 + borda; v1.0: máx ≤ 0,35 em todos os vídeos. Rejeitados com medida: íris ×0,35 (E-V10-8 — não muda corrigindo nem diff) e overlay em perfil a 0,7 (E-V10-9).

---

## 6. Números de aceitação — referência Python v1.2 e alvo

### 6.1 Referência Python v1.2 (RELATORIO_TESTE12 §0–§5 — harness, 7 vídeos, 300 quadros, `.venv` pinado: mediapipe 0.10.32, Python 3.12.3)

**Corrigindo % (idêntico à v1.1 em todos os vídeos e modos):**

| Vídeo | Detecção (cobertura c/ reuso) | Warp corrigindo | Overlay corrigindo |
|---|---|---|---|
| v01 | 0,0% | 0,0% | 0,0% |
| v02 | 100% | 100% | 67,3% |
| v03 | 37,3% | 0,0% | 0,0% |
| v04 | 100% | 95,3% | 82,3% |
| v05 | 96,0% | 90,6% | 67,2% |
| v06 | 99,3% | 86,7% | 54,0% |
| v07 | 65,7% | 0,0% | 0,0% |

**Detecção — as DUAS leituras (correção E-V12-1, RELATORIO_TESTE12 §1):** a "detecção %" do harness é a **cobertura com reuso** (os quadros em que o programa tem landmarks para trabalhar). A taxa **direta por quadro** (sem reuso) é menor: v03 **8,0%** (braço VIDEO) / 11,5% (braço IMAGE); v07 **28,5%** / 38,0%. O corrigindo % não muda — é medido nos quadros em que o programa corrige de fato. **O harness do C# registra as duas taxas com os nomes certos** (item [N] da v1.3, AGENDA §2.1).

**ms/quadro no harness:** 7,8–14,0 ms em todos os modos (v1.1: 8,0–14,5 ms). Gravação (harness, v04): FFmpeg 120/120, 0 descartes, gravar 0,46 ms; FFmpeg 1920: 120/120, 0 descartes, gravar 4,96 ms (p90 4,1, max 55,64), final 1920×990 h264+aac.

**Testes unitários:** v1.0 35/35, v1.1 33/33, v1.2 26/26.

**Perfil (limite aceito — E-V12-1, RELATORIO_TESTE12 §1):** full-range REJEITADO — v07 0% de caixas contra 81% do curto; v03 landmarks no recorte 8,0/13,5/6,5% contra 25,0/38,5/5,5% do curto. O problema é o MODELO, não a plumbing (dois caminhos validados: mediapipe 1.3.0 e LiteRT direto, IoU médio 0,88). **Aceitar o limite, igual ao AICONTACT** (trava de cabeça, plano B cobre em warp/geometric). Corrigindo **0% em v01/v03/v07** (cabeça 52–58° em v03/v07, além da trava).

**Resolução (E-V10-4, AUDITORIA_PARIDADE_V2 §4.5):** detecção p90 plana (~13–14 ms); 720p dentro da meta (13,7–21,9 ms); 1080p estoura em luz fraca (v06 35,9 ms warp / 34,3 ms overlay).

### 6.2 Alvo — < 33 ms/quadro

| Medida | Alvo | Referência Python (nesta VM — contenção, não o número que vale) |
|---|---|---|
| Loop sem janela (harness) | < 33 ms/quadro | 7,8–14,0 ms/quadro (todos os modos) |
| p90 fim a fim COM a janela única | **< 33 ms** | 36,84–46,76 ms nesta VM (v04, 300 quadros, regime após 30); nenhuma variante de contingência chega a 33 ms AQUI |
| p90 da janela única — contingência (pronta, desligada por padrão) | Primeiro 480/66, depois 320/66; **nunca voltar para duas janelas** | Base 640/33: 46,76 ms; 480/33: 38,24 ms; 640/66: 39,86 ms; 480/66: 37,57 ms; 320/66: 36,84 ms (economia ~7–10 ms) — ROTEIRO_E7 §3 |
| Gravação 1920 ligada | p90 < 33 ms com ela ligada (só vira padrão de fato se o E8 medir isso) | Loop 37,14 → 72,79 ms; fim a fim 52,88 → 77,62 ms (v1.1) |
| Verificação v1.3 (janela aberta, ~120 quadros) | p90 < 33 ms | Acima de 33 ms em 4 de 7 vídeos (v02 37–46, v04 37–44, v05 32–44, v06 38–43 ms) — RELATORIO_TESTE13 §1 |

**O número que vale é o do PC do Tony (Xeon E5-2630 v3, Windows nativo, 3 corridas) — E8.** Nesta VM o p90 estoura por contenção (1,5 CPU compartilhada + Xvfb); o E8 decide se é contenção da VM ou problema real (ROTEIRO_E7 §2, pergunta 1).

**O que o C# tem que, no mínimo, igualar (PLANO §1):** corrigindo warp 100/0/95,3/90,6/86,7/0%; overlay 67,3/82,3/67,2/54,0%; detecção 0/100/37,3/100/96/99,3/65,7%. **Nada pode piorar sem registro** (PLANO §2).

### 6.3 O que só o teste ao vivo (E8) fecha — não existe aqui

1. **p90 fim a fim com janela única no Xeon** (3 corridas — pergunta 1 do roteiro E7); ms a 1280×720 e 1920×1080; gravação 1920 ao vivo (pergunta 6 — decide o padrão D5); compatibilidade da câmera virtual; claro automático com luz real; **a pergunta 7 (a outra pessoa vê o contato?)**.
2. **Câmera virtual própria** — compilar/instalar/validar no Windows do Tony (depois do primeiro teste ao vivo, não no mesmo passo).
3. **Escala do `distanceBuffer`** (item 12) — medir, no app dele rodando, a quantos pixels correspondem os 15 — ou aceitar o limite calibrado (60 px a 640).
4. **Validação final ao vivo** — calibração com pessoa real, oclusão real, piscadas, detecção em perfil com webcam de verdade, olhar para baixo + expandir.
5. **Confirmação no Windows de B1** (o travamento do `--duas-janelas` é Linux/Xvfb ou geral?) — moot no C# (um só modo de janela), mas registrada para não se perder a pergunta.

---

## 7. O que NÃO entra

**Pagamento — fora por decisão do Silvio (2026-12-05 ~03:59–04:12): o nosso é gratuito, sem camada de pagamento, e nasceu sem ela.** Não entram:
- Trial de 13 dias (`TRIAL_STARTING_DATE`, A36)
- Assinatura PayPal (`SUBSCRIPTION_ID`, `api.paypal.com/v1/billing/subscriptions/{id}`, A33/A57)
- Compra no app / IAP (A59 — ramo morto nele mesmo)
- Termos/assinatura (`TERMS_AND_CONDITIONS_STATUS`, A68)
- Conta/servidor (`DatabaseManager`, `snapcamera-be.invo.zone`, A33)
- Login/restaurar, telas de assinatura (splash → trial → PayPal → IAP → Termos → principal; **só splash + principal existem no nosso**), botão do site, logout/login.

O ponto do pagamento (A65) é uma troca de telas — `SplashScreenHandler.DisplayNextScreen` (2,5 s) decide a tela; só a tela principal (5) liga o núcleo — e o núcleo nunca lê estado de licença. **O nosso não tem portão: abre direto na tela principal.** O pagamento ser posterior não torna o código dele livre (EULA: pessoal, não comercial) — o livre são as tecnologias abertas (MediaPipe etc., cada uma sob sua licença) e os parâmetros mapeados. Nenhuma credencial foi lida ou registrada (A57: `clientId`/`clientSecretKey` presentes na cena, valores NUNCA lidos).

**Debug — fora (A58):** 5 botões `ModalButton` de debug da cena de exemplo do MediaPipe (`ModalButton.OpenAndPause()`); resto de exemplo, não copiar. `Graph Config Button` (GO 583) também não entra.

**Nada copiado dele (A8):** nem código, nem DLLs (`Assembly-CSharp.dll`, `mediapipe_c.dll`, `UnityCamService.dll`, `UnityWebcam.dll`, `ffmpeg.exe` do RockVR), nem assets, nem imagens, nem textos, nem o executável.

**Campos mortos e restos de exemplo — fora:** `threshold` / `straightFaceBuffer` (0,075 / 2,25, nunca lidos), `increment[]` (9 constantes, nunca lido), `freeTrialOver` (escrito, nunca lido), classes `Testing*` (350 entradas), LeanTween/LeanAudio (terceiro), Firebase (resto nele, sem DLLs nem chamadas — C-A2), `GpuManager` (nunca chamado no Windows — A53).

**Pesquisa pausada do Broadcast — fora desta especificação (AGENDA §1, itens 2–8, PAUSADO por ordem do Silvio 2026-12-05 ~03:00):** F1–F4 (pesos no instalador, OTA, modo offline, instalador vs instalado), P5 (verificação de GPU no Broadcast — a pergunta "necessidade técnica ou bloqueio?" já foi respondida pelo AICONTACT: **bloqueio**, A16), L1, L7. Se o Silvio mandar voltar, reabre-se — não é alvo do teste-03.

---

## 8. Lições dos buracos do Python — o C# nasce sem eles (RELATORIO_TESTE13 §2)

Os 18 buracos B1–B18 são defeitos do Python congelado, não do C#. O C# tem que nascer sem eles. **Método da verificação (RELATORIO_TESTE13 §1, frente V):** programa rodado de verdade (`main()`), janela única aberta, sob Xvfb, `.venv` pinado (Python 3.12.3, mediapipe 0.10.32, cv2 5.1.0, pyvirtualcam 0.15.0); **~30 controles** da janela testados (checkboxes, rádios, sliders, menus, spins, botões, rótulos); **22 teclas** de atalho (G V I D X N E T B A H O L M C K S + − R Q Esc); **7 vídeos × 3 modos = 21 segmentos** (~120 quadros cada); **11 cenários + 1 avulso (Esc)**. Evidência: driver `testar_v13_buracos.py`, **16 JSONs** `indicadores/resultados_v13_*.json`, **74 PNGs** em `quadros_v13/`, 2 gravações de teste (`~/Videos/ContatoVisual/Gravacoes/2026-12-05-18-06-36-L8W9B.mp4` e `...-18-11-07-YVK9R.mp4`).

| # | Buraco (severidade) | O que o C# garante desde o começo |
|---|---|---|
| B1 | **QUEBRA** — `--duas-janelas` trava o programa: **trava ~5 s** (timeout 30 → exit 124); thread parada em `detect_for_video` esperando um futuro (`future.result()`), CPU ~0% — deadlock do detector. Sem a janela Tk o modo antigo funciona (OK em 6,2 s). Caveat: observado sob Xvfb/Linux; confirmar no Windows (E8) | Um só modo de janela, sem o modo antigo de duas janelas |
| B2 | **QUEBRA** — teclas de atalho revertidas pela janela única: as teclas mudam o `cfg` e a janela desfaz no quadro seguinte (`aplicar_ui` sobrescreve o `cfg` a cada quadro); a tecla imprime a confirmação mas o efeito dura 1 quadro. **Revertidas: G V I D X N T B A H O + −. Sobrevivem: C K L M E R S Q Esc** | Tecla e controle da janela escrevem no MESMO estado (nunca um desfaz o outro) |
| B3 | **DEGRADA** — contagem 5:00 salta segundos inteiros ao religar o contato: 299,019 → off 5 s → on → **293,910 (salto de 5,11 s num quadro)**; `dt` sem teto em `corrigir()`; junto saltam `tempo_estado` e a respiração da pupila | `dt` com teto (ex.: 1/30 s) para a contagem nunca saltar |
| B4 | **DEGRADA** — p90 com a janela única acima de 33 ms em 4 de 7 vídeos | Medir o p90 com a janela aberta desde a primeira versão e ligar a contingência quando estourar |
| B5 | **DEGRADA** — troca de fonte que falha tenta reabrir a câmera a cada quadro (e a janela mente sobre a fonte) | Falha de fonte tenta uma vez e a janela mostra a fonte REAL |
| B6 | **DEGRADA** — botão Câmera 1 em modo arquivo reinicia o vídeo do começo | A câmera é irrelevante em modo arquivo — não reabrir o arquivo |
| B7 | COSMÉTICO — rótulos "real"/"efeito" da tela dividida cobertos pelo texto de estado | Rótulos sempre visíveis |
| B8 | COSMÉTICO — menu de perfil em branco na abertura (não mostra o perfil ativo) | Perfil ativo sempre visível |
| B9 | COSMÉTICO — "centralize o rosto" ligado em ~100% dos quadros de 5/7 vídeos | Avisos com limiares que distingam problema real de cena normal |
| B10 | COSMÉTICO — "rosto pequeno" em 100% do v05 enquanto o warp corrige 100% | Idem |
| B11 | COSMÉTICO — aviso de pouca luz dispara em vídeo normal (v04, luz 0,40–0,42) | Idem |
| B12 | COSMÉTICO — tecla E cicla o estado durante a contagem mesmo com o botão desabilitado | A trava da contagem vale para botão, tecla E e checkboxes |
| B13 | COSMÉTICO — mensagem da câmera virtual engana no Linux | Orientação por plataforma |
| B14 | NÃO TESTÁVEL AQUI — troca de câmera 0–3 com webcam de verdade | E8 verifica cada botão, falha única e rótulo |
| B15 | NÃO TESTÁVEL AQUI — câmera virtual ao vivo (OBS/UnityCapture) | E8: Zoom/Teams recebe os quadros; troca de backend reabre sem travar |
| B16 | NÃO TESTÁVEL AQUI — fechar a janela pelo X e o diálogo "Abrir arquivo de vídeo..." | E8 |
| B17 | NÃO TESTÁVEL AQUI — tudo que precisa de webcam real / Windows / GPU (E7) | E8 |
| B18 | COSMÉTICO — tecla M (meu modelo) não dá nenhum retorno quando o modelo não existe | Todo comando dá retorno visível, mesmo quando não há nada para fazer |

**O que funciona no Python e não se mexe sem motivo (RELATORIO_TESTE13 §1):** janela única abre e mostra o estado; todos os controles chegam ao `cfg`; calibração (botão e tecla C); gravação (botão e R, 120/120 quadros, 0 descartes); contagem 5:00 com corte (teste acelerado, 8 s); fonte arquivo com loop; proteções no estado; teclas C, K, L, M, E, R, S, Q, Esc funcionam.

---

## 9. Ambiente e decisões registradas (PLANO_DESENVOLVIMENTO.md §3)

| # | Decisão | Motivo |
|---|---|---|
| D1 | Warp e geométrico ENTRAM no C# como modos nossos (E3), além do overlay dele | O warp corrige mais que o overlay; descartá-los faria o nosso PIOR que o Python v1.2 |
| D2 | Warp no Unity = risco a provar (E3): runtime ONNX a provar com teste antes de integrar; se inviável, limitação documentada | O warp não existe nele (A15), sem referência no mapa; modelo opset 17, saída de fluxo |
| D3 | Modelos em 3 arquivos separados (E1), como ele | Paridade formal (A32); arquivos públicos do MediaPipe |
| D4 | PlayerPrefs para a persistência, com as 4 chaves funcionais dele | É o mecanismo dele (A68) e o trivial em Unity |
| D5 | Gravação 1920×990 @30 por padrão, como ele — com a ressalva medida do p90 | A61 + v1.1 medido; só fica ligado de fato se o E8 medir p90 < 33 ms com ela ligada |
| D6 | Unity Personal (grátis, receita US$ 0) | Personal grátis abaixo de US$ 200.000/12 meses; o enquadramento exato de utilitário não-jogo é questão dos termos da Unity, não decidida aqui |
| D7 | Splash "Made with Unity" (Personal, 2022.3): limitação conhecida | No Unity 2022.3 LTS o Personal NÃO pode desativar o splash da Unity (só no Unity 6) |
| D8 | Versão do Editor: exatamente **2022.3.62f1, Mono** (não IL2CPP) | É a versão dele (A2); módulo Windows Build Support (Mono) |
| D9 | Uma cena (`Main Scene`), como ele | A arquitetura dele é uma cena só |
| D10 | Câmera virtual: UnityCapture (MIT) embutida + OBS como alternativa | O UnityCam dele é proprietário; o UnityCapture é o mesmo protocolo, já pesquisado |

**Ambiente (PILHA_TECNOLOGIA.md §2.1–§2.2):** Unity ID (conta) obrigatória; Unity Hub → Editor 2022.3.62f1 (aba Archive) + módulo Windows Build Support (Mono); licença Personal ativada no Hub. Editor ~3–5 GB de download, ~7–10 GB em disco. MediaPipe Unity Plugin (homuler, Apache-2.0) — pacote pré-compilado `MediaPipeUnityPlugin-all.zip` ou compilar do zero (Python ≥ 3.9, Bazel 4.2.1/5.2.0, GCC ≥ 8, NuGet; build para Windows exige Docker com containers Windows ou Windows 10 + MSVC; modo GPU não suportado no Windows). **Este servidor não é ambiente Unity viável** (Ubuntu 24.04.5 fora da lista suportada 20.04/18.04; 7,7 GiB RAM, abaixo dos 8 GB; sem GPU; sem webcam; sem Hub/Editor/dotnet/Bazel/Docker/NuGet) — a E0 testa tudo de novo na prática em vez de assumir o pior; o trabalho real de Unity só existe no Windows do Tony (ou numa máquina nova).

**Etapas (PLANO §4–§5):** E0 Ambiente → E1 Núcleo → E2 Lógica do contato → E3 Olhos em camadas → E4 Interface → E5 Câmera virtual → E6 Gravação → E7 Verificação (7 vídeos, < 33 ms) → E8 QUALIFICAÇÃO (teste ao vivo no PC do Tony — é o que fecha o programa) → E9 Documentação + upload organizado ao GitHub. A verificação (E7) roda ao fim de CADA etapa, não só no fim.

---

## 10. Checklist de fechamento desta especificação

- [x] 72 parâmetros com valor exato dele e valor a implementar (§1) — 8 DIFERENTE já nascem IGUAIS, com os valores exatos e as ressalvas medidas
- [x] Funções do programa mapeadas para as classes C# (§2) — todas as 108 entradas def/class do Python v1.2 (67 + 41), com as listas exatas (máscara de 9 pontos, contorno, ordem das lentes)
- [x] Telas e layout (§3) — splash 2,5 s, tela principal, ordem exata dos 15 controles, atalhos completos
- [x] Lógica (§4) — temporização, estados, rolagem, centro (DESCONHECIDO registrado), pupila, fade, expansão, brilhos
- [x] Gravação, câmera virtual, persistência, modos (§5) — com D1/D2
- [x] Números de aceitação (§6) — referência Python v1.2 + alvo < 33 ms + o que só o E8 fecha
- [x] O que NÃO entra (§7) — pagamento, login, botão de site, debug
- [x] Lições dos buracos B1–B18 (§8) e decisões D1–D10 (§9)
- [x] RELATORIO_TESTE13.md incorporado — não ficou como "pendente": §0.1 (v1.3 fechou como redirecionamento, congelamento com md5s, LISTA/ROTEIRO/CHECKLIST atualizados), §8 (B1–B18 com os detalhes medidos — B1 trava ~5 s, B2 teclas revertidas/sobreviventes, B3 salto de 5,11 s — e a evidência da frente V), §1–§7 (a especificação §4 do relatório: funções, layout, 52 IGUAL, 8 DIFERENTE, 2 desconhecidos fechados, o que NÃO vai, o que só o teste ao vivo fecha)
- [ ] **Pendente — só o teste ao vivo fecha:** escala do `distanceBuffer = 15` (item 12); p90 final no PC do Tony; câmera virtual própria validada; pergunta 7 do roteiro E7

*Documento criado 2026-12-05 pela frente SPEC (só documentação) e atualizado 2026-12-05 ~16:14 com a incorporação do RELATORIO_TESTE13.md (41.918 B, §0–§8 — existia quando este documento foi escrito; a atualização acrescentou a §0.1, os detalhes medidos de B1/B2/B3 e a evidência da frente V). Fontes citadas em cada tabela. Nada copiado dele — só números e organização.*
