# EQUIVALÊNCIA DO AMBIENTE DE MEDIÇÃO — v0.9 re-medida com o `.venv` pinado

Data: 2026-12-05. Origem: certificação da instalação (item A10) —
o harness rodava no `teste_video/venv` (mediapipe 1.3.0, sem
pyvirtualcam) enquanto o Tony instala o `.venv` pinado
(mediapipe 0.10.32 + pyvirtualcam 0.15.0). Os relatórios v0.5–v0.9
não registravam qual interpretador rodou o harness.

## O que foi feito

1. O harness (`testar_teste02.py`) passou a registrar o ambiente em
   todo JSON de saída (campo `"ambiente"`: interpretador, Python,
   mediapipe, opencv, onnxruntime, numpy, pyvirtualcam) e o
   docstring de uso passou a indicar o `.venv` pinado.
2. A v0.9 foi re-rodada inteira com o `.venv` pinado
   (`resultados_teste09_venv-pinado.json` + `quadros_v09_pinned/`,
   126 PNGs — mesma contagem que `quadros_v09/`) e comparada campo
   a campo com `resultados_teste09.json` (mediapipe 1.3.0).

Ambiente pinado registrado no JSON: interpretador
`.../projeto-contato-visual/.venv/bin/python`, Python 3.12.3,
mediapipe **0.10.32**, opencv 5.1.0, onnxruntime 1.32.0,
numpy 2.5.5, pyvirtualcam **0.15.0**.

## Resultado: EQUIVALENTE — os números se mantêm

| Métrica | mediapipe 1.3.0 | mediapipe 0.10.32 (pinado) | Veredicto |
|---|---|---|---|
| Detecção (%) nos 7 vídeos | 0,0 / 100 / 37,3 / 100 / 96,0 / 99,3 / 65,7 | **idêntica, quadro a quadro, nos 7 vídeos** | IGUAL |
| Corrigindo warp (%) | 0 / 100 / 0 / 95,3 / 90,6 / 86,0 / 0 | idêntico, exceto v06 86,7 (+0,7 pp = 1 quadro) | IGUAL* |
| Corrigindo overlay (%) | 0 / 67,3 / 0 / 82,3 / 67,2 / 53,3 / 0 | idêntico, exceto v06 54,0 (+0,7 pp = 1 quadro) | IGUAL* |
| ms/quadro total (todos os modos) | 7,3–13,4 ms | 7,9–13,8 ms (+0,1 a +1,2 ms) | MESMA FAIXA |
| ms_rosto média | 5,3–9,2 ms | 5,8–10,3 ms (+0,35 a +1,15 ms) | MESMA FAIXA |
| Gravação (v04, FFmpeg) | 120/120, 0 descartes, 0,22 ms | 120/120, 0 descartes, 0,08 ms | IGUAL |

\* O +0,7 pp na v06 é 1 quadro na borda do limiar — a mesma
variação entre corridas já documentada desde a v0.5 (o MediaPipe
varia entre rodadas; v01 deu 0% numa rodada). Não é efeito da
versão: detecção idêntica e ângulos de cabeça/rolagem iguais a
0,06° mostram que os landmarks são os mesmos.

Diferenças menores (todas dentro da variação entre corridas):
diff_olho ≤ 0,12; luminância do olho ≤ 0,34 (v03, região amostrada
varia um pouco entre corridas); plano B v04 22→20×, v06 84→80×
(quadros na borda); ms_rosto p90 até +2,6 ms (v04, p90 é ruidoso).

Ressalva honesta: 1 corrida de cada lado — a diferença de tempo
(+~0,5 ms em média) pode ser carga da máquina, não a versão do
mediapipe. A evidência forte é a identidade da detecção e da
correção. Conclusão prática: **os números das v0.5–v0.9 continuam
válidos; nenhuma versão precisa ser re-medida**.

## Decisão (vale daqui em diante)

- **As medições da v1.0 em diante rodam com o `.venv` pinado**
  (o mesmo que o Tony instala). O `teste_video/venv` (1.3.0)
  fica só como ambiente reserva.
- Todo relatório cita o interpretador (o JSON já traz `"ambiente"`).

## Caminho da câmera virtual

- `abrir_virtual` foi exercido com o `.venv` pinado e o
  pyvirtualcam 0.15.0 **instalado** (antes o harness nem tinha o
  pacote): sem `/dev/video` neste Linux, `Camera()` levanta,
  o `try/except` pega, volta `None` + aviso "só a prévia" —
  a degradação com elegância funciona com o pacote presente.
- Abrir uma câmera virtual de verdade continua **não verificável
  aqui** (sem v4l2loopback/OBS neste Linux; só no Windows com OBS
  — E7, no PC do Tony).
- Detalhe: na saída do `.venv` (mediapipe 0.10.32) aparece um
  `TypeError: 'NoneType' object is not callable` no `__del__` do
  `FaceLandmarker` ao encerrar o interpretador — ruído de
  desligamento do 0.10.32, não muda o código de saída (EXIT=0)
  nem os resultados.
