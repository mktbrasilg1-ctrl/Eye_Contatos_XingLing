# AGENDA v1.3 — inventário do que falta (Frente A, levantamento)

**Data:** 2026-12-05 ~14:55 · **Rodada de qualidade v1.3 (R-C10)**
**Regra desta frente:** só levantamento + preparação. Nada aqui edita
`contato_visual.py`, `janela_controle.py`, `testar_*.py`, `medir_e7.py`,
a `LISTA_PRIORIDADES.md`, o `ROTEIRO_CONSTRUCAO.md` nem o
`CHECKLIST_NOSSO.md` — a implementação e a atualização final da LISTA
são de outras frentes. Nada de status inventado: cada afirmação cita
arquivo + linha ou relatório + seção.

**Fontes lidas inteiras:** `teste-02/LISTA_PRIORIDADES.md` (todas as
linhas abertas conferidas por `grep`), `indicadores/RELATORIO_TESTE09.md`
§5, `indicadores/PARAMETROS_VERIFICADOS.md` (os 3 DESCONHECIDOS),
`indicadores/RELATORIO_TESTE12.md` §1 e §6, `teste_ao_vivo/ROTEIRO_E7.md`,
`teste_ao_vivo/medir_e7.py`, `teste_ao_vivo/rodar_e7.bat`,
`camera-virtual/README.md`, `testar_teste02.py` (linhas 243–400, 517–560),
`programa/contato_visual.py` (PADRAO linhas 263–264 e 390–391; argparse
linhas 2536–2580; `Rosto.achar` linhas 611–628).

## §1 — Tabela completa dos itens abertos da LISTA

**Contagem:** 21 linhas abertas na LISTA (`[ ]` 8 + `[N]` 6 + `[R]` 7;
98 linhas `[x]`) que correspondem a **16 itens únicos** — o E7 aparece
6 vezes (linhas 42, 88, 116, 210, 222, 233) e é um item só.

| # | Item (origem na LISTA) | Classe | O que falta / arquivo |
|---|---|---|---|
| 1 | **E7 — teste ao vivo no PC do Tony** (Prioridade 1, linha 42; repetido nas linhas 88, 116, 210, 222, 233) | **SÓ E7** | Windows 10/11 + webcam real + OBS Virtual Camera no PC do Tony (Xeon E5-2630 v3). Não executável aqui (regra A16). É o único item que fecha v0.4 até v1.2. Medir: p90 fim a fim com janela única (3 corridas, pergunta 1 do roteiro), ms a 1280×720 (Q5), gravação 1920 ao vivo (Q6), compatibilidade da câmera virtual, claro automático com luz real, e a pergunta 7 (a outra pessoa vê o contato?). Preparação: ver §4. |
| 2 | **F1 — Os pesos estão no instalador?** (Prioridade 2, linha 47) | **PAUSADO** | Pesquisa no Broadcast, pausada por ordem do Silvio (2026-12-05 ~03:00 — foco no AICONTACT/teste-02). Ressalva: a outra metade da resposta já existe — o AICONTACT embarca os 3 modelos no pacote (A1), então F1 tem as duas respostas (Broadcast não, AICONTACT sim); o que falta é só a re-varredura das 283 entradas do instalador do Broadcast, se o Silvio mandar voltar. |
| 3 | **F2 — Quando e para onde o OTA baixa cada modelo?** (linha 48) | **PAUSADO** | Idem — pesquisa no Broadcast, pausada. Nada medido aqui desde a R40. |
| 4 | **F3 — O que o modo offline precisa no disco?** (linha 49) | **PAUSADO** | Idem. |
| 5 | **F4 — Instalador vs instalado** (linha 50) | **PAUSADO** | Idem. |
| 6 | **P5 — Verificação de GPU: onde, qual API, o que faz se falhar** (linha 52) | **PAUSADO** | A pergunta "necessidade técnica ou bloqueio?" já foi respondida pelo AICONTACT: **bloqueio** (A1 — nenhum `GPU check` no código dele; CPU funciona num produto real). O que continua [R] é só o mapeamento no código do Broadcast (onde está, qual API) — só mapear, sem burlar (A8). Pesquisa pausada como as demais. |
| 7 | **L1 — Por que FaceDetect → FaceTrack → GazeWarp → nvARPose?** (linha 54) | **PAUSADO** | Idem — pesquisa no Broadcast, pausada. |
| 8 | **L7 — Para onde vai a saída, até a câmera virtual?** (linha 55) | **PAUSADO** | Idem. |
| 9 | **Atualizar a linha do v06 em `TESTE_VIDEOS.md`** (Montagem e teste, linha 84) | **FAZÍVEL AQUI** | Só documentação. Números novos (LISTA, linha 84): detecção 98,0%, corrigindo 90,9%, olho mudou 2,45. **Atenção:** o arquivo NÃO existe em `teste-02/` — ele está no clone `~/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/TESTE_VIDEOS.md` (linha 58 ainda com os números velhos do baseline: 56,4% / 82,1% / 0%) e em `teste-01/indicadores/TESTE_VIDEOS.md`. A atualização é na cópia do clone (a do teste-02 não existe para atualizar). |
| 10 | **[N] E1–E6: implementação em andamento** (Montagem e teste, linha 86) | **FECHADO COM MOTIVO** | Linha obsoleta: E1–E6 estão todos `[x]` na Prioridade 1 com os números da v0.4 (E1 warp p90 10–18 ms; E6, E3, E2, E4, E5 medidos). Não há nada para implementar — a linha só precisa ser baixada na atualização da LISTA (outra frente). |
| 11 | **Harness: usar um `Rosto()` novo por vídeo** (Montagem e teste, linha 90) | **FAZÍVEL AQUI** | Hoje o estado do detector carrega entre vídeos — v06: 90,9% na corrida completa vs 92,9% sozinho. Arquivo: `teste-02/testar_teste02.py`, função `processar_video` (o `rosto` é criado uma vez em `main`, linhas ~543–557, e reutilizado em todos os vídeos). O que falta: instanciar um `Rosto()` novo por vídeo (ou resetar o estado entre vídeos) e re-medir os 7 vídeos para confirmar que o v06 volta a 92,9% e nada muda nos demais. |
| 12 | **[N] v1.0 — Auditoria de parâmetros** (linha 171) | **FECHADO COM MOTIVO** | Entregue: `indicadores/PARAMETROS_VERIFICADOS.md` existe (72 parâmetros: 46 IGUAL, 12 DIFERENTE, 2 FALTA, 1 DESCONHECIDO +2 DIF/+2 DESC secundários, 11 NÃO APLICÁVEL) e os DIFERENTE + FALTA viraram os `[N]` da v1.0, hoje todos `[x]` (LISTA, seção "Auditoria de parâmetros"). A linha só precisa ser baixada na atualização da LISTA (outra frente). Restam só os 3 DESCONHECIDOS — ver §5. |
| 13 | **[N] v1.3 — Câmera virtual própria no PC do Tony** (linha 234) | **SÓ E7** | Compilar/instalar/validar DEPOIS do E7 (ordem: não trocar a câmera no mesmo passo do primeiro teste ao vivo — `ROTEIRO_E7.md` §4). Pacote pronto em `teste-02/camera-virtual/` (ver §4). Nada a fazer aqui além de manter o pacote pronto. |
| 14 | **[N] v1.3 — Gravação 1920 por padrão** (linha 235) | **SÓ E7** | Só vira padrão se o E7 medir p90 < 33 ms com ela ligada (pergunta 6 do roteiro; decisão registrada em `ROTEIRO_E7.md` §2.1 com os números da v1.1: loop p90 37,14 → 72,79 ms; fim a fim 52,88 → 77,62 ms). Aqui fica `False` (`programa/contato_visual.py`, PADRAO — `gravacao_1920`, padrão False). |
| 15 | **[N] v1.3 — Harness: registrar as duas taxas de detecção** (linha 236) | **FAZÍVEL AQUI** | Detalhe completo no §2.1. Arquivo: `teste-02/testar_teste02.py`. |
| 16 | **[N] v1.3 — `medir_e7.py`: flags `--previa-largura` e `--previa-intervalo-ms`** (linha 237) | **FAZÍVEL AQUI** | Detalhe completo no §2.2. Arquivo: `teste-02/teste_ao_vivo/medir_e7.py`. |

**Resumo por classe (16 itens únicos): FAZÍVEL AQUI 4** (nº 9, 11, 15, 16) ·
**SÓ E7 3** (nº 1, 13, 14) · **FECHADO COM MOTIVO 2** (nº 10, 12 — linhas
obsoletas a baixar na atualização da LISTA) · **PAUSADO 7** (nº 2–8 —
pesquisa no Broadcast, ordem do Silvio 2026-12-05 ~03:00).

## §2 — Detalhamento dos dois [N] da v1.3

### §2.1 Harness: registrar as duas taxas de detecção

**Origem:** correção metodológica E-V12-1 §1.1 (`RELATORIO_TESTE12.md`
§1 e §6): a "detecção %" do harness é a **cobertura com reuso** — os
quadros em que o programa tem landmarks para trabalhar (e corrige) —
não a taxa direta do detector. Sem reuso, o detector acerta ~8–11,5%
em v03 e ~28,5–38% em v07 (contra 37,3% e 65,7% de cobertura).
O corrigindo % não muda — é medido nos quadros em que o programa
corrige de fato.

**Como está hoje** (`testar_teste02.py`, função `processar_video`,
linhas ~298–390):

- Linha 310–311: nos quadros pulados (`pular=1`, padrão — linha 517,
  `default=1`), `p = ultimo_detectado` (reuso) e `ms_rosto` recebe 0,0.
- Linha 319 (`fresco = p is not None`): o reuso conta como "fresco".
- Linha 321–322: `n_rosto_fresco` soma quadros com `p` — **incluindo
  os de reuso**. É isso que alimenta a "detecção %" de hoje.
- Linha 387: `"deteccao_pct": 100 * n_rosto_fresco / n_amostrados`
  (cobertura com reuso).
- Linhas 325–330: `n_rosto` soma também os quadros cobertos pelo hold
  de 0,25 s do corretor (`tempo_ultimo_p`, `contato_visual.py` linhas
  1228–1239); linha 388: `"com_rosto_hold_pct"` (cobertura com hold —
  uma terceira leitura, que já existe e não deve sumir).

**O que falta fazer** (arquivo `testar_teste02.py`, mesma função):

1. Dois contadores novos no loop: `n_achar` (quadros em que
   `rosto.achar()` realmente rodou — só o ramo `else` das linhas
   313–317, nunca o ramo de reuso das linhas 310–311) e `n_achar_ok`
   (desses, os em que `achar()` devolveu landmarks, não `None`).
2. No dicionário de resultado (linha ~387): manter a cobertura com o
   nome certo — sugerido `"deteccao_cobertura_pct"` (valor igual ao
   `deteccao_pct` de hoje) — e acrescentar
   `"deteccao_direta_pct": 100 * n_achar_ok / max(n_achar, 1)`.
   Manter `"com_rosto_hold_pct"` como está (terceira leitura, já
   existente). Se a chave `deteccao_pct` for renomeada, atualizar
   também o `print` da linha ~560 e qualquer relatório que leia o
   JSON por esse nome.
3. Re-medir os 7 vídeos com o `.venv` pinado e registrar as duas
   taxas por vídeo no `resultados_teste13.json` (e no relatório).
   Valores esperados (E-V12-1, para conferir): v03 cobertura 37,3% vs
   direta ~8,0% (braço VIDEO) / 11,5% (braço IMAGE); v07 65,7% vs
   28,5% / 38,0%; frontais v02/v04/v05/v06 ~96–100% nas duas leituras.
   Com `pular=1`, o `achar()` roda em ~metade dos quadros amostrados
   (`idx % 2 == 1`) — a taxa direta é sucessos / chamadas, não
   sucessos / quadros amostrados.
4. **Não** mudar o comportamento do programa: o reuso continua
   existindo (`pular=1` + hold 0,25 s) — só o registro ganha o segundo
   número. A função `testar_gravacao` (linhas ~153–200) usa o mesmo
   reuso mas não registra detecção — fora deste item.

### §2.2 `medir_e7.py`: flags `--previa-largura` e `--previa-intervalo-ms`

**Origem:** `RELATORIO_TESTE12.md` §6 e `ROTEIRO_E7.md` §3.3 — a
contingência do p90 (480/66 primeiro, depois 320/66; nunca voltar para
duas janelas) hoje só entra pelo `config.json`, porque o script fixa o
`sys.argv`.

**Como está hoje** (`teste_ao_vivo/medir_e7.py`):

- Linha 161: `sys.argv = ["contato_visual.py", "--camera", "0",
  "--pular", "1"]` — fixo, sem repasse de prévia.
- As flags já existem no programa: `contato_visual.py` linhas
  2562–2580 (`--previa-largura` / `--previa-intervalo-ms`, padrão
  `None` → usa o config) e PADRAO linhas 390–391 (`previa_largura:
  640`, `previa_intervalo_ms: 33`).
- O JSON de saída (`resultados`, linhas ~213–224) não registra
  nenhuma configuração em vigor — nem prévia, nem `gravacao_1920`,
  nem backend da câmera virtual. O roteiro §3.3 e §5 pedem para o
  Tony "mandar qual variante foi usada", mas isso hoje depende de
  anotação manual dele.

**O que falta fazer** (arquivo `teste_ao_vivo/medir_e7.py`):

1. `argparse` em `main()` (linhas ~203–210): acrescentar
   `--previa-largura` (int, padrão `None`) e `--previa-intervalo-ms`
   (int, padrão `None`).
2. `fase2_programa_completo()` (linha ~133): receber os dois valores
   e incluí-los no `sys.argv` da linha 161 quando informados
   (ex.: `["contato_visual.py", "--camera", "0", "--pular", "1",
   "--previa-largura", "480", "--previa-intervalo-ms", "66"]`).
   Sem as flags, o comportamento não muda (o programa usa o config
   ou o padrão 640/33).
3. Registrar no JSON da fase 2 os valores efetivamente usados
   (`previa_largura`, `previa_intervalo_ms`) — e, de preferência, ler
   o `programa/config.json` (se existir — hoje **não existe** nenhum
   em `programa/`) e registrar também `gravacao_1920` e
   `camera_virtual_backend`, para o JSON dizer sozinho em que
   configuração o E7 rodou.
4. Testar a seco aqui (como o teste da v1.1: `v04, 5 s, 122 quadros,
   p90 43,91 ms` — LISTA linha 210) com e sem as flags, para provar
   que o repasse chega ao programa e aparece no JSON. O teste seco
   não prova nada no PC do Tony — só que o mecanismo funciona.

**O que falta ALÉM das flags** (não é o [N], mas o roteiro pede e o
script hoje não entrega — ver §4.2):

- Q5 (1280×720): o roteiro §2 manda "rodar com `--largura 1280
  --altura 720` na fase 2", mas o `medir_e7.py` não aceita esses
  argumentos — as flags existem no programa (`contato_visual.py`
  linhas 2541–2543) e não no script. Sem acrescentá-las (ou editar o
  `sys.argv` na mão), a Q5 não é executável pelo script.
- Q6 (gravação 1920): não há como ligar `gravacao_1920` pela fase 2 —
  só editando o `config.json` antes de rodar (e o JSON não registra
  que estava ligada).
- Fase 2 não registra `deteccao_pct` nem `corrigindo_pct` — só os
  intervalos entre prévias. As perguntas 3 e 4 do roteiro só são
  respondidas pela fase 1 (loop direto, sem janela, sem `pular`).
  A fase 1, por sua vez, já mede a taxa **direta** (conta só os
  quadros em que `achar()` devolveu rosto — linhas ~76–83) — o nome
  dela no JSON deveria ser alinhado com a nova nomenclatura do §2.1
  quando o harness mudar, para não confundir as leituras.
- `rodar_e7.bat` só repassa `--segundos` — não há como passar
  `--camera` por ele (o roteiro §6 manda rodar `medir_e7.py --camera
  1` na mão se a webcam não for a 0).

## §3 — Balanço do §5 do RELATORIO_TESTE09.md ("onde o dele ainda é melhor")

O §5 listou 13 itens [N] para a v1.0. Todos foram tratados na v1.0
(`RELATORIO_TESTE10.md`, experimentos E-V10-1 a E-V10-10) e na v1.1/v1.2
onde indicado. Balanço:

| §5 | Item [N] | Resultado (relatório + número) | Estado |
|---|---|---|---|
| 5.1 | p90: detectar a cada 3 quadros (`pular=2`) | **MEDIDO e NÃO ADOTADO** — corrigindo cai até 2,5 pp (v04 warp 95,3%→92,8%, overlay 82,3%→79,8%) e o p90 fim a fim NÃO cai (com janela 30,76 ms vs 30,07 ms com `pular=1`; sem janela 31,78 vs 31,40 ms). Fica `pular=1`. (`RELATORIO_TESTE10.md`; LISTA linha 166) | Fechado aqui |
| 5.1 | p90: custo do resize sozinho | **MEDIDO** (E-V10-2) — 640×480→320×240 LINEAR 0,125 ms (AREA 0,19 ms); →480×270 LINEAR 0,40 ms (AREA 1,95 ms). O resize é barato; não era ele que comia o ganho do quadro reduzido na v0.9. | Fechado aqui |
| 5.1 | p90: 3 corridas no PC do Tony | **SÓ E7** — pergunta 1 do roteiro E7. O p90 aqui varia 32–36 ms entre corridas no mesmo vídeo; o número que vale é no Xeon dele. | **ABERTO — SÓ E7** |
| 5.2 | Overlay: íris ×0,35 em vez de ×0,25 | **MEDIDO e NÃO ADOTADO** (E-V10-8) — fator 0,25→0,35 não muda corrigindo nem `diff_olho` (v04 2,61→2,60; v05 2,84→2,83). Fica o 0,25 dele. | Fechado aqui |
| 5.2 | Overlay: métrica de naturalidade | **DEFINIDA** (E-V10-6) — `desloc_rel` (teto 0,35) + borda (coroa r×1,0–1,3); v1.0: v02 0,042/1,98; v04 0,074/3,08; v05 0,173/3,15; v06 0,082/3,05 — máx ≤ 0,35 em todos. Depois refinada na v1.1 (E-V11-1: `overlay_olhar_fator = 1,5` adotado, teto 0,35; fator 2,0 e teto 0,50/0,70 rejeitados — olho âmbar assimétrico em close-up, v02 q181). | Fechado aqui |
| 5.2 | Overlay: claro no máximo em v06 | **MEDIDO** (E-V10-10) — tudo 1,5 dá diff 3,44 / lum +2,40 (padrão v1.0: 3,21 / +1,66) mas piora a borda em v04/v05 — sem mudança de código (slider manual + claro automático). | Fechado aqui |
| 5.3 | Perfil: detecção em dois passos | **MEDIDO e NÃO ADOTADO** (E-V10-5) — confiança 0,5→0,2 não ajuda (v03 5,3%→2,0%); dois passos piora (passo 2 v03/v07 0,3% — o recorte mata o landmarker) e custa ~24 ms. | Fechado aqui |
| 5.3 | Perfil: overlay em perfil a 0,7 | **MEDIDO e NÃO ADOTADO** (E-V10-9) — desenha 400× (v03) / 378× (v07), diff sobe (v03 2,90→3,59), mas o check visual mostra um ponto branco de glint flutuando sobre o olho fechado/de lado — o critério da v0.5 se mantém; fica `overlay_perfil = False`. | Fechado aqui |
| 5.3 | Perfil (continuação v1.1/v1.2) | **REJEITADO** (E-V12-1, `RELATORIO_TESTE12.md` §1) — full-range piora no perfil (caixas v07 0,0% vs 81,0% do curto; landmarks no recorte v03 8,0/13,5/6,5% vs 25,0/38,5/5,5% do curto). O problema é o modelo, não a plumbing. **Limite aceito** (igual ao AICONTACT — trava de cabeça, plano B cobre em warp/geometric). | Fechado aqui |
| 5.4 | Luz fraca: claro automático | **ADOTADO** — vai além dele (registrado como diferença de decisão, não fingido como igual ao dele). v06: overlay diff 2,55 (v0.9) → 3,26 (v1.0), lum +1,16 → +1,6. | Fechado aqui |
| 5.4 | Luz fraca: claro no máximo em v06 | **MEDIDO** (E-V10-10, acima) — sem mudança de código. | Fechado aqui |
| 5.4 | Luz fraca: reforço de contorno/pupila | **ADOTADO** — aro ×0,7, pupila 0,30+0,70×b em luz fraca. | Fechado aqui |
| 5.5 | Resolução: ms a 1280×720 e 1920×1080 | **MEDIDO** (E-V10-4) — detecção p90 plana (~13–14 ms); 720p dentro da meta (13,7–21,9 ms); 1080p estoura em luz fraca (v06 35,9 ms warp / 34,3 ms overlay). | Fechado aqui |
| 5.5 | Câmera virtual própria (pesquisa) | **PESQUISA FEITA** (`PESQUISA_CAMERA_VIRTUAL.md` — UnityCapture, MIT) + pacote pronto na v1.1 (`camera-virtual/`). A compilação/instalação/validação é SÓ E7, depois do E7 (§1 item 13). | Fechado aqui (pesquisa); execução SÓ E7 |

**Balanço do §5: 12 de 13 fechados aqui** (adotado, medido ou rejeitado
com número) e **1 aberto — SÓ E7**: as 3 corridas no PC do Tony
(pergunta 1). O p90 fim a fim em si continua em aberto como pergunta —
aqui ele fica no limite (v0.9: 32,13–35,63 ms; v1.0: 30,07 ms com
janela; v1.1 janela única: 39,97–47,93 ms nesta VM; v1.2 contingência
480/66: 37,57 ms, 320/66: 36,84 ms — nenhuma variante chega a 33 ms
aqui) — e só o E7 decide se é contenção desta VM ou problema real.

## §4 — Checklist de preparação do E7

### §4.1 O que está PRONTO

- [x] **Roteiro** — `teste_ao_vivo/ROTEIRO_E7.md` (173 linhas): §0
  preparação, §1 passo a passo (2 fases, 60 s, repetir 3×), §2 as 7
  perguntas com meta e como o JSON responde, §2.1 decisão da gravação
  1920 (fica False), §3 contingência do p90 (480/66 primeiro, depois
  320/66, nunca duas janelas — com os números medidos na v1.2, §3.1),
  §4 câmera própria pós-E7 (passo a passo completo), §5 o que mandar
  de volta, §6 se algo der errado.
- [x] **`medir_e7.py`** — fase 1 (loop direto, webcam → detector +
  correção, sem janela) e fase 2 (programa completo com janela única —
  fim por `pedir("sair")`, intervalos por `mostrar_previa_bgr`, rede de
  segurança pelo `waitKey`). Teste seco feito na v1.1 (v04, 5 s: 122
  quadros, p90 43,91 ms — LISTA linha 210).
- [x] **`rodar_e7.bat`** — acha o `.venv` em `teste-02\.venv` ou cai
  para o `python` do PATH; repassa `--segundos` (padrão 60).
- [x] **Pacote da câmera própria** — `camera-virtual/` completo:
  README.md, PATCH_CONTATO_VISUAL.md, build.bat, instalar.bat,
  desinstalar.bat, ContatoVisualVirtualCamera.iss, validar_camera.py.
  Licença MIT confirmada nos cabeçalhos do UnityCapture; CLSIDs
  próprios gerados (filtro 64 `{41538128-EE05-4B37-92FE-039C222837EE}`);
  nome "Contato Visual Virtual Camera". **Nada compilado, instalado ou
  testado aqui** (servidor Linux, sem Windows) — é o esperado; a
  compilação, o registro e a validação acontecem no PC do Tony.
- [x] **Documentação de instalação** — `programa/INSTALACAO.md`
  (procedência dos modelos verificada por md5) + `programa/verificar.py`
  (testado com a v1.2) + `programa/iniciar.bat` e `instalar.bat`.
- [x] **Modelos locais** — `programa/modelos/` tem os 4 arquivos
  (`face_landmarker.task`, `warp.onnx`, `blaze_face_short_range.tflite`,
  `blaze_face_full_range.tflite`) para copiar junto.
- [x] **Pasta de resultados** — `teste_ao_vivo/resultados/` existe
  (vazia — é onde os `e7_*.json` vão cair).

### §4.2 O que FALTA preparar (nada disso está pronto — não fingir)

1. **`medir_e7.py`: flags `--previa-largura` / `--previa-intervalo-ms`**
   — o [N] v1.3 do §2.2. Sem elas, a contingência do §3 do roteiro só
   entra editando o `config.json` na mão. (FAZÍVEL AQUI.)
2. **`medir_e7.py`: sem `--largura` / `--altura`** — a pergunta 5
   (1280×720) não é executável pelo script; o roteiro §2 manda "rodar
   com `--largura 1280 --altura 720` na fase 2", mas o script não
   aceita. (FAZÍVEL AQUI — mesmo padrão do item 1.)
3. **`medir_e7.py`: sem como ligar `gravacao_1920` na fase 2** — a
   pergunta 6 só é executável editando o `config.json` antes de rodar.
   (FAZÍVEL AQUI — mesmo padrão do item 1.)
4. **`medir_e7.py`: o JSON não registra a configuração em vigor** —
   nem `previa_*`, nem `gravacao_1920`, nem o backend da câmera
   virtual. O roteiro pede para mandar "qual variante foi usada", mas
   hoje isso depende de anotação manual do Tony. (FAZÍVEL AQUI.)
5. **`medir_e7.py` fase 2 não registra detecção/corrigindo** — só
   intervalos entre prévias. As perguntas 3 e 4 só são respondidas
   pela fase 1 (loop direto). Se a fase 2 for a única rodada, Q3/Q4
   ficam sem resposta. (FAZÍVEL AQUI — registrar, ou documentar no
   roteiro que Q3/Q4 são da fase 1.)
6. **`rodar_e7.bat` não repassa `--camera`** — se a webcam do Tony
   não for a 0, ele tem que rodar `medir_e7.py --camera N` na mão
   (roteiro §6). O cabeçalho do `.bat` também está desatualizado:
   diz que a opção 1 é o `.venv` de `projeto-contato-visual`, mas o
   código só procura `teste-02\.venv` e depois o PATH. (FAZÍVEL AQUI.)
7. **O `.venv` pinado NÃO está dentro de `teste-02/`** — ele vive só
   no clone (`~/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/.venv`).
   O roteiro §0.1 manda "copiar a pasta `teste-02` com o `.venv`
   junto" — quem preparar a cópia para o Tony tem que copiar o
   `.venv` do clone para dentro de `teste-02/` (ou o `rodar_e7.bat`
   cai para o `python` do PATH, que pode não ter os pacotes pinados:
   Python 3.12.3, mediapipe 0.10.32, pyvirtualcam 0.15.0).
   (PREPARAÇÃO — copiar na hora de montar o pacote para o Tony.)
8. **Não existe `programa/config.json`** — a contingência via config
   (§3.3 do roteiro) exige CRIAR o arquivo no PC do Tony com
   `"previa_largura"` / `"previa_intervalo_ms"` (o programa lê
   `config.json` se existir — `contato_visual.py` linha 233
   `ARQ_CONFIG`; sem ele, vale o PADRAO 640/33). (PREPARAÇÃO.)
9. **OBS Studio não instalado aqui** — pré-requisito do E7 (a câmera
   virtual da v1.1 é a do OBS). Só se resolve no PC do Tony.
   (SÓ E7.)
10. **Roteiro E7 desatualizado em 3 pontos** (só texto, mas confunde
    quem vai executar): título "fecha v0.4 até v1.0" (a v1.1 e a v1.2
    já concluíram — o E7 fecha v0.4 até v1.2); §0 "depois da v1.1
    pronta"; §5 "fecha a v1.0/v1.1 ... e decide a v1.2" (a v1.2 já foi
    decidida; agora o E7 decide os [N] da v1.3). (FAZÍVEL AQUI —
    correção de texto no `ROTEIRO_E7.md`, por outra frente.)
11. **Câmera própria: tudo por fazer no PC do Tony** — instalar o
    Visual Studio 2022 (C++ + Windows 10 SDK), clonar o UnityCapture
    no commit `3ed54c3`, aplicar o patch, rodar o `build.bat`
    (Release x64 + Win32), instalar como admin, validar com
    `validar_camera.py` (60 quadros), repetir o E7 com a nossa câmera
    e comparar o p90. Tudo documentado no roteiro §4 — nada a preparar
    aqui além de confirmar que os arquivos estão na pasta (estão).
    (SÓ E7, depois do E7.)

## §5 — Os 3 DESCONHECIDOS da auditoria (status, sem duplicar trabalho)

Fonte: `indicadores/PARAMETROS_VERIFICADOS.md` linhas 29, 34–42, 78, 89, 97.

| # | Desconhecido | Status | O que falta para fechar |
|---|---|---|---|
| D1 | **Escala do `distanceBuffer`** — o `15` dele (unidades do Unity, landmark 195, A44) não é 15 px a 640; a escala exata Unity → px não está no pacote | **SÓ E7** (não é frente P) | Resolveria a escala mundo→tela da cena (câmera ortográfica / canvas) ou um teste ao vivo. O nosso usa o equivalente calibrado: `centro_limite_px = 60 px a 640` (v0.8 — v06 centrado 0% fora; v02/v04/v05 100%, v03 87,9%, v07 99%). Nenhuma frente de inspeção pode fechar sem a cena ou o teste ao vivo. |
| D2 | **RGB exatos das lentes 1–4** (marrom/verde/azul/cinza, A13/A67) | **Em andamento na frente P** (inspeção) | Amostrar os sprites `lensSprite`/`scleraSprite` em `sharedassets0.assets`. O nosso já tem a função (tint preservando a luminância; unitário v0.8: marrom R/B 1,81, verde G/R 1,67, azul B/R 2,27, cinza 1,03) — falta só o RGB exato dele para igualar o tom. Não duplicar: aguardar a frente P. |
| D3 | **Fator exato do `expandEyes`** (olhar para baixo, A45) | **Em andamento na frente P** (inspeção) | Ler o fator no IL de `Iris.ScaleAndPosition`/`Update`. O nosso já tem a condição igual e usa o fator calibrado por nós: `expandir_fator = 1,15` (v0.8 — íris no terço de baixo: 0% nos 7 vídeos; provado por landmarks sintéticos). Não duplicar: aguardar a frente P. |

## §6 — Notas achadas no caminho (para a atualização da LISTA / docs, outra frente)

- A LISTA tem o E7 em 6 linhas (42, 88, 116, 210, 222, 233) — é um
  item só; na atualização, manter uma linha canônica e apontar as
  demais para ela.
- A linha `[N] E1–E6` (86) e a linha `[N] v1.0 — Auditoria` (171) estão
  obsoletas (ver §1, itens 10 e 12) — baixar na atualização.
- `TESTE_VIDEOS.md` não existe em `teste-02/` — o item 9 (§1) refere-se
  à cópia do clone.
- O `ROTEIRO_E7.md` precisa da atualização de versão (§4.2 item 10) e
  o cabeçalho do `rodar_e7.bat` precisa alinhar com o código (§4.2
  item 6).
- NÃO FAZER (sempre, em todas as versões): painel de debug
  `ModalButton`, IAP, PayPal/conta/trial — o nosso é aberto e livre,
  sem pagamento.
