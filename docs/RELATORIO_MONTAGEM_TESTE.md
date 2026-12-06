# Relatório — montagem, instalação e teste completo do nosso programa

**Data:** 2026-12-05. **Frente:** segunda vertente do nosso
(montar, instalar e testar todinho, comparando com os outros
programas). **Versão testada:** v0.3.1, código íntegro — snapshot
em `/tmp/nosso_v031_snapshot/`, `contato_visual.py` md5
`2376901e9cd0caaae898f9526c701765` (o outro agente da frente do
nosso já estava editando o arquivo depois do snapshot; os números
aqui são do código íntegro da v0.3.1, antes dos experimentos E1–E7).

**O que não dá para testar aqui (regra A16):** Windows, webcam
real, OBS Virtual Camera no Windows e ao vivo — isso é o E7, no PC
do Tonny. O que dá para testar aqui foi testado todinho.

## §1 — Montagem e instalação (instalar.bat adaptado para Linux)

O `instalar.bat` é Windows (`py -3.12`, `.venv\Scripts`). A
adaptação para este Linux foi: `python3 -m venv .venv` +
`pip install -r requirements.txt` + `pip check`.

- **Python:** 3.12.3 (64 bits) — OK.
- **Instalação:** os 5 pacotes pinados instalaram juntos —
  mediapipe 0.10.32, onnxruntime 1.32.0, numpy 2.5.5,
  opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0.
- **`pip check`:** "No broken requirements found" — OK, sem
  conflito (nem o caso scipy/numpy do PROJETO.md).
- **Ambiente de teste antigo:** `teste_video/venv` já existia com
  os mesmos pacotes (mediapipe 1.3.0, segundo o `pip show` dele) —
  foi ele que rodou o teste dos 7 vídeos, igual ao baseline, para
  os números serem comparáveis. O `.venv` novo serviu para validar
  a instalação limpa.
- **`py_compile`:** OK em `contato_visual.py`, `verificar.py`,
  `coletar.py`, `treinar.py`, `teste_video/testar_videos.py`.
- **CLI:** `contato_visual.py --help` abre e mostra
  `--camera/--largura/--altura/--threads/--pular/--sem-virtual`.

## §2 — Verificação (verificar.bat → verificar.py, nos dois venvs)

Rodado com o `.venv` novo e com o `teste_video/venv` antigo.
Mesmo resultado nos dois:

| Checagem | Resultado |
|---|---|
| Python 3.12 64 bits | OK |
| `modelos/warp.onnx` e `modelos/face_landmarker.task` | OK |
| warp.onnx abre (entradas `img [1,3,64,96]`, `turn [1,2]`; saídas `flow [1,2,64,96]`, `bright [1,1,64,96]`) | OK |
| warp.onnx responde ao giro (10/5 muda o mapa) | OK |
| MediaPipe Face Landmarker carrega | OK |
| Corretor sem rosto não trava | OK |
| Proteção do reflexo detecta o brilho | OK |
| Modo Geometric roda sem ONNX | OK |
| **Webcam encontrada** | **FALHOU — nenhuma em 0–2 (esperado: não há webcam neste Linux)** |
| Câmera virtual do OBS | AVISO — no venv antigo falta o `pyvirtualcam`; no `.venv` novo ele existe mas não há dispositivo `v4l2loopback` no Linux. Esperado aqui; no Windows usa o driver da OBS Virtual Camera. |
| pip check | OK |

O erro `FaceLandmarker.__del__` / `TypeError` ao fechar é o
mesmo já documentado no PROJETO.md — só na hora de fechar, pode
ignorar. O `iniciar.bat` (programa ao vivo) não roda aqui: sem
webcam e sem tela — fica para o E7, no PC do Tonny.

## §3 — Teste completo nos 7 vídeos (re-medição da v0.3.1)

Harness `teste_video/testar_videos.py`, 1 quadro em cada 5, máx.
300 por vídeo, 640×480, modos warp e geometric nos mesmos quadros
e pontos. Números em `teste_video/resultados_montagem_2026-12-05.json`.
A carga deste Linux estava alta durante o teste (outros trabalhos
rodando) — os ms são pessimistas; o que vale é a comparação dentro
da mesma rodada e as métricas de detecção/correção, que não
dependem da carga.

| Vídeo | Detecção | ms rosto (p90) | ms total warp | ms total geometric | Corrigindo (warp) | Força | Olho mudou warp / geometric |
|---|---|---|---|---|---|---|---|
| v01 videoconferência | 1,0% | 27,0 (69,5) | 28,4 | 28,3 | 0% | 0 | 0 / 0 |
| v02 olhando a tela | 98,8% | 39,8 (84,0) | 74,0 | 47,6 | 98,7% | 0,53 | 2,84 / 1,51 |
| v03 fone na tela | 8,2% | 44,5 (81,9) | 49,5 | 49,9 | 0% | 0 | 0 / 0 |
| v04 telefone na tela | 98,2% | 39,9 (81,6) | 71,0 | 48,9 | 92,9% | 0,51 | 1,90 / 0,90 |
| v05 óculos na tela | 89,0% | 34,9 (76,6) | 58,2 | 37,4 | 84,4% | 0,50 | 0,71 / 0,31 |
| v06 óculos luz fraca | **98,0%** | 40,5 (81,6) | 71,8 | 55,6 | **90,9%** | 0,32 | **2,45 / 2,84** |
| v07 lado óculos | 25,0% | 28,8 (70,2) | 37,3 | 33,6 | 0% | 0 | 0 / 0 |

Correção p90 (só a correção): warp **70–77 ms**, geometric
**3–27 ms** (v04 geo p90 27,4 e v06 geo p90 64,9 estão inflados
pela carga da máquina durante o teste; o padrão do geometric é
3–10 ms). Detector de rosto p90 **70–84 ms**.

**Comparação com o baseline v0.3.1 (`TESTE_VIDEOS.md` /
`resultados_v031_baseline.json`):** 6 dos 7 vídeos reproduzem
exatamente os mesmos números de detecção, corrigindo e olho
mudou (v01, v02, v03, v04, v05, v07). **Só o v06 diverge** — ver §4.

## §4 — O caso do v06 (divergência investigada, não é bug do código)

Baseline: v06 detecção 56,4%, corrigindo 0%, olho mudou 0.
Esta re-medição: detecção 98,0%, corrigindo 90,9%, olho mudou 2,45.

**Causa encontrada:** o arquivo de vídeo mudou. O v06 atual tem
**495 quadros (19,8 s)** — o baseline amostrou 78 quadros, o que
corresponde a ~390 quadros (~15,6 s). Os outros 6 vídeos têm o
mesmo número de quadros do baseline. Ou seja: o v06 foi
re-baixado/re-cortado com ~4 s a mais (arquivo de 2026-12-05
05:35, sha256 `70250ea202c121015ed8aa6fb61e952d5a218562d9d35157108f9dee4fbc47ac`),
e o trecho a mais é um trecho em que o rosto é detectável e a
correção aplica. Não é mudança de código nem de biblioteca.

**Prova:** rodei o v06 sozinho duas vezes, do zero (processo
novo, `Rosto()` novo): detecção **98,0%** nas duas, corrigindo
**92,9%** nas duas, força 0,30, olho mudou 2,3 (warp) / 2,78
(geometric) — idêntico nas duas corridas, só os ms variam
(72,5 vs 81,3 ms de total warp — carga). Determinístico.

**Consequência:** a linha do v06 na tabela do `TESTE_VIDEOS.md`
está desatualizada para o arquivo atual. Números novos do v06:
detecção 98,0%, com hold 100%, corrigindo 90,9% (corrida
completa) / 92,9% (sozinho), força média 0,32 (máx. 0,45), olho
mudou 2,45 (warp) / 2,84 (geometric). A pequena diferença entre
a corrida completa (90,9%) e sozinho (92,9%) é o estado do
rastreador do MediaPipe carregado dos vídeos anteriores — caveat
do harness, que usa um único `Rosto()` para os 7 vídeos.

**Imagem:** no quadro de maior força do v06 (mulher de óculos,
close extremo, rosto cortado na borda, olhando para baixo), antes
| warp | geometric são praticamente iguais — a correção não deforma
nada, mas também quase não aparece nesse quadro (olho para baixo,
cabeça virada). O programa não estraga a imagem; o efeito é que
fica invisível nesse trecho.

## §5 — Comparação com o Broadcast e o Windows NPU (olhos)

Verificado nas imagens antes/depois (quadros em
`/tmp/nosso_v031_snapshot/quadros/`, v02 e v04):

- **v02 (homem de frente, olhando para a tela):** no "antes" a
  íris desce para a tela; no warp e no geometric ela sobe para o
  centro, sem deformar a íris e sem apagar o brilho. O warp move
  um pouco mais que o geometric. Efeito visível e sutil — é o
  nosso melhor caso, e confirma o baseline.
- **Recorte:** o deles gera de novo o recorte 256×64 normalizado
  pela pose da cabeça; o nosso desloca os pixels de um recorte
  96×64 por olho, alinhado só pelos cantos, sem compensar o yaw
  (E3, do outro agente). No v06 (cabeça virada ~28° em média, máx.
  51,5°) o recorte entra torto e o efeito some.
- **Transição:** neles a transição é suave (rampa do próprio
  efeito); no nosso a trava usa rampa linear (`caindo()`), e a
  força liga/desliga em 150 ms — a mudança de olhar é brusca
  (E6, do outro agente).
- **Tempo:** neles o efeito cabe no orçamento (GPU/NPU); no nosso
  o warp p90 é 70–77 ms e o total por quadro nos vídeos frontais
  é 58–74 ms, contra a meta de < 33 ms (E1, do outro agente). O
  geometric é o plano B que já existe (3–10 ms quando a máquina
  não está carregada).

## §6 — O que ficou faltando

- **E1–E6:** implementação é do outro agente da frente do nosso
  (já em andamento — `contato_visual.py` e `testar_videos.py`
  já estavam modificados por ele quando este relatório fechou;
  ele também criou `resultados_e0_baseline.json`). Este relatório
  mede a v0.3.1 íntegra, antes dos experimentos.
- **E7:** teste ao vivo no PC do Tonny (Windows, webcam real,
  OBS Virtual Camera) — não executável aqui; fim da fila (A16).
- **TESTE_VIDEOS.md:** a linha do v06 está desatualizada para o
  arquivo atual (§4) — atualizar a tabela com os números novos.
- **Harness:** o `Rosto()` único para os 7 vídeos carrega estado
  entre vídeos (v06: 90,9% na corrida completa vs 92,9%
  sozinho) — medir com `Rosto()` novo por vídeo se quiser números
  independentes.
- **Pedido para a pesquisa:** nada novo — os pedidos existentes
  (número interno de oclusão, fórmula do blend, normalização
  exata da pose, verificação de GPU) continuam valendo e não
  bloqueiam nada aqui.

## §7 — Arquivos

- Este relatório: `projeto-contato-visual/RELATORIO_MONTAGEM_TESTE.md`
- Números da re-medição: `projeto-contato-visual/teste_video/resultados_montagem_2026-12-05.json`
- Baseline v0.3.1: `projeto-contato-visual/teste_video/resultados_v031_baseline.json` (idêntico a `resultados.json`)
- Snapshot do código testado: `/tmp/nosso_v031_snapshot/` (md5 do `contato_visual.py`: `2376901e9cd0caaae898f9526c701765`)
- Quadros antes/depois desta corrida: `/tmp/nosso_v031_snapshot/quadros/`
- Ambiente novo validado: `projeto-contato-visual/.venv/` (Python 3.12.3, 5 pacotes pinados, `pip check` OK)
