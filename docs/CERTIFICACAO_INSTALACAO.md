# CERTIFICAÇÃO DA INSTALAÇÃO — teste-02

Data: 2026-12-05. Ordem do Silvio (~04:43): certificar que está
tudo instalado conforme foi passado — a análise tem que ser
impecável. Método: só leitura. Nenhum arquivo do programa foi
editado; a compilação foi feita para `/tmp` (nada escrito no
programa); o `--help` foi rodado com o Python do venv.

Snapshot do programa certificado: `programa/contato_visual.py`
VERSAO = "0.9", md5 `2d78a623b607198e21007a84a3ae27da`, mtime
2026-12-05 07:32:49 UTC — inalterado durante a certificação (o
agente da v1.0 ainda não tinha escrito no arquivo; conferir o md5
de novo se a v1.0 fechar depois desta certificação).

## Resumo da contagem

| Estado | Quantidade |
|---|---|
| OK | 26 |
| DIVERGENTE | 5 |
| FALTA | 0 |
| NÃO VERIFICÁVEL | 1 |
| **Total de itens verificados** | **32** |

Os 5 DIVERGENTE viram 2 itens [N] na `LISTA_PRIORIDADES.md`
(seção "Certificação da instalação", v1.0). Nada FALTA.

## A. Programa

| # | Item | Esperado | Encontrado | Estado |
|---|---|---|---|---|
| A1 | `programa/contato_visual.py` | v0.9, compila, `--help` sai 0 | VERSAO = "0.9", md5 `2d78a623…`, `py_compile` OK (para /tmp), `--help` sai 0 com o venv (mostra "Contato Visual 0.9" e `--camera/--video/--largura/--altura/--resolucao/--threads/--pular/--sem-virtual`) | OK |
| A2 | `programa/janela_controle.py` | Compila; botões/sliders da v0.9 | `py_compile` OK. Confirmados no código: Contato ligado (G), botão de estado Semi/No/Full, rádios de modo (V), escala de força 0–100, sliders de brilho 0,5–1,5, aviso de pouca luz (B), rádios de cor da íris (I), temporizar (T), tempos aleatórios 5–10/3–5 s, Calibrar (C), Apagar calibração (X), proteger reflexo (H), guarda de oclusão (O), rádios de resolução, "Abrir arquivo de vídeo...", Câmera 0–3, "centralize o rosto", "Expandir o olho ao olhar para baixo", "Mostrar contorno do rosto (N)", "Mostrar prévia", "Tela dividida (D)", "Gravar / parar gravação (R)", "Sair (Q)" | OK |
| A3 | Backups `contato_visual_v05.py` … `v08.py` | Um por versão, com a versão certa | Todos existem, com `VERSAO = "0.5"` … `"0.8"` e md5 distintos | OK |
| A4 | Harness: `testar_teste02.py`, `testar_teste02_v05.py` … `v08.py`, `testar_janela.py`, `testar_v08.py`, `testar_v09.py` | Todos compilam | `py_compile` OK nos 10 arquivos `.py` do teste-02 (programa + harness) | OK |
| A5 | Modelos `programa/modelos/` | `face_landmarker.task` + `warp.onnx` | `face_landmarker.task` 3.758.596 B; `warp.onnx` 2.531.703 B — iguais aos medidos pela auditoria de parâmetros | OK |
| A6 | `programa/requirements.txt` | 5 pacotes pinados | mediapipe 0.10.32, onnxruntime 1.32.0, numpy 2.5.5, opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0 | OK |
| A7 | `programa/iniciar.bat`, `instalar.bat`, `verificar.bat` | Existem, com guarda do venv | Existem; `iniciar.bat`/`verificar.bat` checam `.venv\Scripts\python.exe` e mandam rodar o `instalar.bat` | OK |
| A8 | `.venv` (instalação, em `projeto-contato-visual/`) | Igual ao `requirements.txt` | `pip list`: mediapipe 0.10.32, numpy 2.5.5, onnxruntime 1.32.0, opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0 — 5/5 pinados; `pip check` OK (RELATORIO_MONTAGEM_TESTE.md §1) | OK |
| A9 | `programa/contato-visual.log` | Log de execução presente | Existe (execuções da v0.6, erros de câmera sem webcam — esperado neste Linux) | OK |
| A10 | Ambiente de medição `teste_video/venv` (harness) | Igual à instalação | **DIVERGENTE:** mediapipe **1.3.0** (não o pinado 0.10.32) e **sem pyvirtualcam**. O `RELATORIO_MONTAGEM_TESTE.md` §1 registra que foi ele que rodou o teste dos 7 vídeos "para os números serem comparáveis" — escolha documentada, mas os números que certificam o programa (v0.5–v0.9) foram medidos com outro mediapipe que o Tony vai instalar. E os relatórios v0.5–v0.9 **não registram qual interpretador rodou o harness** (falta de rastreabilidade). O programa degrada com elegância sem pyvirtualcam (`abrir_virtual` tem try/except → só a prévia, com aviso) e o `--help` sai 0 nesse venv — mas o caminho da câmera virtual nunca foi exercido pelo harness aqui | DIVERGENTE |
| A11 | `--help` com o Python do sistema | Falha sem cv2 (esperado) | `python3` do sistema: `ModuleNotFoundError: No module named 'cv2'` — esperado; o programa roda pelo venv (`.venv`/instalar.bat), documentado | OK |

## B. Indicadores

| # | Item | Esperado | Encontrado | Estado |
|---|---|---|---|---|
| B1 | `RELATORIO_TESTE02.md` + `resultados_teste02.json` (v0.5) | Relatório + JSON válido, números da lista | JSON válido (lista, 7 vídeos); warp/overlay corrigindo: v02 100/81, v04 95,3/83, v05 90,6/71,6, v06 86/70,3, v01/v03/v07 0 — idênticos aos da lista | OK |
| B2 | `RELATORIO_TESTE06.md` + `resultados_teste06.json` (v0.6) | Números da v0.6 | JSON válido (lista, 7 vídeos); overlay v02 67,3 / v04 82,3 / v05 67,2 / v06 53,3; det v03 37,3%, v07 65,7%; relatório traz 66,6–86,3% em contato e pupila 0,55–1,2× | OK |
| B3 | `RELATORIO_TESTE07.md` + `resultados_teste07.json` (v0.7) | Gravação e fade medidos | JSON válido (dict: versao/videos/gravacao/comparacao_v06); gravação exata: FFmpeg 0,22/0,09/17,57 ms, 120/120 escritos, 0 descartes, 1.706.661 B, h264+aac, 4,0 s; OpenCV 0,08/0,09/0,44 ms, 850.336 B; relatório traz o fade 0,4 s | OK |
| B4 | `RELATORIO_TESTE08.md` + `resultados_teste08.json` + `resultados_v08_testes.json` (v0.8) | Números da v0.8 | JSONs válidos; testes 33/33 (`total_passou=33`, `total_falhou=0`); relatório traz p90 com janela 29,73–33,06 ms | OK |
| B5 | `RELATORIO_TESTE09.md` + `resultados_teste09.json` + `resultados_v09_testes.json` + `resultados_janela.json` (v0.9) | Números da v0.9 | JSONs válidos; testes 48/49 (`total_passou=48`, `total_falhou=1` — o 1 é o critério de tempo do experimento, veredicto "não adotar", não um bug); `resultados_v09_testes.json` traz as 48 asserções explícitas (splash 2,5 s, contorno 36 pontos e 1506 px verdes, corte aos 5,033 s, restante 288 s); `resultados_janela.json`: p90 sem janela 32,12 / com janela 32,13 ms (2ª corrida), custo da janela 0,16 ms | OK |
| B6 | `quadros/` (v0.5) | 108 PNGs antes/depois | 108 PNGs (6 vídeos com rosto × 3 quadros × 6 modos); v01 sem quadros (0% detecção — esperado) | OK |
| B7 | `quadros_v06/`, `quadros_v07/` | 108 PNGs cada | 108 PNGs cada | OK |
| B8 | `quadros_v08/`, `quadros_v09/` | 126 PNGs cada (com `overlay_cor`) | 126 PNGs cada (21 por vídeo × 6 vídeos, incluindo `overlay_cor`) | OK |
| B9 | `LAYOUT_AICONTACT.md` | Layout dele mapeado | Existe (5.379 B) | OK |
| B10 | `ROTEIRO_CONSTRUCAO.md` | Rodadas R-C1…R-C7 + fluxograma + lista de arquivos | R-C1…R-C6 CONCLUÍDA, R-C7 A FAZER; fluxograma presente; **DIVERGENTE (doc):** a lista "Arquivos desta pasta" não menciona `PARAMETROS_VERIFICADOS.md` (entregue 2026-12-05) nem este `CERTIFICACAO_INSTALACAO.md` | DIVERGENTE |
| B11 | Cópias dos relatórios A1–A5 em `indicadores/` | Idênticas aos originais em `~/workspace/icontact/` | md5 idênticos nos 5 (A1 `05b8856c…`, A2 `92702940…`, A3 `19eeb19c…`, A4 `3dc6452c…`, A5 `bfe8d348…`) | OK |

## C. Versões vs lista de prioridades (cada [x] tem que ter o número medido no relatório)

| # | Item | Esperado | Encontrado | Estado |
|---|---|---|---|---|
| C1 | v0.5 — 3 itens [x] (sliders, temporização 4,0/1,2 s, overlay plano B) | Números no RELATORIO_TESTE02 | Luminância claro vs padrão (v02 +2,03 vs +0,58; v04 +2,30 vs +0,75; v05 +1,26 vs +0,89; v06 +2,49 vs +1,18); tempo em contato 79,6–86,6%; plano B v03 414×, v07 586×; overlay 9,3–18,6 ms/quadro | OK |
| C2 | v0.6 — 7 itens [x] (temporização real, pupila, ângulo, deslocamento, máscara 9 pontos, brilho_auto aviso, resolução) | Números no RELATORIO_TESTE06 | Contato 66,6–86,3%; pupila 0,55–1,2×; rolagem média v02 5,0° … v07 36,9°; deslocamento v02 1,36/0,25 px …; máscara sem mudança no olho; aviso disparou v02/v04/v06/v07; resolução verificada na linha de comando | OK |
| C3 | v0.7 — 2 itens [x] (gravação, fade 0,5 s) | Números no RELATORIO_TESTE07 | Ver B3 (gravação exata; fade entrada 0,4 s; nada piorou) | OK |
| C4 | v0.8 — 6 itens [x] (lentes, tela dividida, vídeo, centro, botões de câmera, expandir) + p90 | Números no RELATORIO_TESTE08 | Lentes (unitário marrom R/B 1,81 etc.); tela dividida 1,34 ms/quadro; vídeo 400 quadros; centro v06 0% fora; botões testados sob X virtual; expandir só por landmarks sintéticos; p90 29,73–33,06 ms; bug do `pular = 0` achado e corrigido | OK |
| C5 | v0.9 — 5 itens [x] (splash, contorno, countdown com corte, indicador baixa resolução, botão Semi/No/Full) + detecção reduzida + paridade | Números no RELATORIO_TESTE09 | Splash 2,5 s; contorno 36 pontos, 1506 px, 0,034 ms; corte aos 5,03 s; indicador Low → True nos 5 s; botão ciclo Semi → Full → No; detecção reduzida tentada e NÃO ADOTADA (0,89–0,91×, precisa < 0,8×); paridade 26 de 33; testes 48/49 | OK |
| C6 | E7 — teste ao vivo no PC do Tony | Único item que fecha v0.4–v0.9 | **NÃO VERIFICÁVEL aqui:** sem webcam, sem GPU, sem Windows neste servidor (regra A16); já está na lista como [ ] — só no PC do Tony | NÃO VERIFICÁVEL |

## D. Parâmetros dele vs o nosso (base: `PARAMETROS_VERIFICADOS.md`, com spot-check próprio)

A auditoria separada entregou o arquivo (72 parâmetros: 46 IGUAL,
12 DIFERENTE, 2 FALTA, 1 DESCONHECIDO primário, 11 NÃO APLICÁVEL,
+ 2 DIFERENTE secundários e + 2 DESCONHECIDO secundários).
Spot-check desta certificação no código atual (`contato_visual.py`
v0.9, md5 acima): brilhos padrão 1,0/1,0/1,0 (linha 244);
`cor_iris` padrão "real" (linha 262); `RESOLUCOES` alta 2560×1440
(linha 309); `SPLASH_SEGUNDOS = 2.5` (linha 350);
`contagem_segundos = 300.0` (linha 282); `centro_limite_px = 60.0`
(linha 266); luminância ponderada 0.114B+0.587G+0.299R (linhas
739–740); `pyvirtualcam` com import preguiçoso + try/except
(linhas 1815–1826); modelos no disco com os tamanhos do arquivo.
Todos conferem com o que a auditoria registrou.

| # | Item | Esperado | Encontrado | Estado |
|---|---|---|---|---|
| D1 | Arquivo da auditoria | 72 parâmetros, um por linha, com evidência | Existe (17.021 B); tabela completa com valor dele, evidência, valor nosso e estado; verificações próprias no IL/level0/disco | OK |
| D2 | Cobertura dos DIFERENTE/FALTA na lista | 12 DIFERENTE + 2 FALTA + 2 DIFERENTE secundários → [N] v1.0 | Cobertura completa: 11 itens [N] na lista (agrupados — luz 3-em-1, filtros+resoluções juntos, 3 linhas de embalagem juntas) cobrem os 16 gaps | OK |
| D3 | Cabeçalho da seção "Auditoria de parâmetros" na lista | Contagem igual à do arquivo | **DIVERGENTE (doc):** a lista ainda diz "71 parâmetros — 44 IGUAL, 11 DIFERENTE, 3 FALTA, 3 DESCONHECIDO, 10 NÃO APLICÁVEL"; o arquivo atualizado diz 72 — 46/12/2/1 (+2 DIF e +2 DESC secundários)/11 | DIVERGENTE |
| D4 | Linha "Motor" no INDICE §2 (`~/workspace/icontact/INDICE_ITENS_AICONTACT.md`) | Tempo do nosso atualizado | **DIVERGENTE (doc):** diz "Nosso: CPU Xeon, 15–20 ms/quadro" — número da v0.4; v0.9 mede 7,3–13,4 ms/quadro no harness e p90 fim a fim 32–36 ms | DIVERGENTE |
| D5 | Comentários de `brilho_auto` no `contato_visual.py` | Comentário igual ao comportamento | **DIVERGENTE (doc):** comportamento certo (só aviso; `fator_auto = 1.0` sempre), mas 3 comentários velhos dizem que ajusta o brilho (linhas 111, 247, 1561; a linha 98 e a 1660 já dizem o certo). Observação nº 1 da auditoria: corrigir quando alguém mexer no arquivo — a v1.0 está mexendo nele agora | DIVERGENTE |

## Observações (não são divergências)

1. **O que ele fez diferente que o nosso não tem** — já está todo
   na auditoria (D2): regra `straightFace` por olho |ângulo| < 10°
   (FALTA), delineador e sombra no overlay (FALTA), e os 12
   DIFERENTE (brilhos padrão, lente padrão, métrica do olho aberto,
   centragem dos offsets em 3, luz, filtro "Alta" 4 MP, gravação
   1920×990, atalhos, embalagem dos modelos). Todos já são [N] v1.0.
2. **Itens [ ] e [R] já na lista** (não recriados aqui): E7 (C6);
   atualizar a linha do v06 em `TESTE_VIDEOS.md`; harness com um
   `Rosto()` novo por vídeo; perguntas [R] do Broadcast (F1–F4, P5,
   L1, L7 — em pausa por decisão do Silvio, foco no AICONTACT).
3. **Não verificável aqui (além do E7):** tempo real a 2–4 MP (sem
   webcam); saída da câmera virtual do OBS ao vivo (sem OBS/v4l2loopback
   neste Linux — o programa degrada para só a prévia); ms/quadro
   dele (não está no pacote — §5 do RELATORIO_TESTE09); escala
   exata Unity → px do `distanceBuffer = 15` (DESCONHECIDO da
   auditoria — resolveria a escala mundo→tela da cena ou teste ao vivo).
4. **`resultados_janela.json` guarda só a 2ª corrida** (p90 sem
   32,12 / com 32,13 ms); a 1ª corrida (com janela 35,63 ms) vive
   só no texto do RELATORIO_TESTE09. Não é divergência — o
   relatório tem as duas — mas a próxima medição devia guardar
   todas as corridas no JSON.
5. **A 1ª corrida da janela (35,63 ms) não é regressão da v0.9:**
   as novidades custam < 0,1 ms/quadro; a causa é a detecção
   (~14 ms/quadro a 960×540), como já registrado na v0.8/v0.9.

## O que entrou na lista de prioridades ([N] v1.0 — certificação)

Ver `LISTA_PRIORIDADES.md`, seção "Certificação da instalação":
ambiente de medição ≠ ambiente de instalação (mediapipe 1.3.0 no
harness vs 0.10.32 pinado; sem pyvirtualcam no harness) e
sincronização da documentação (D3, D4, D5 + lista de arquivos do
roteiro).
