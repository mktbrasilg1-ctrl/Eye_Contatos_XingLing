# testes/experimentos-v12/ — EXPERIMENTO FULL-RANGE (v1.2)

Os dumps do experimento **E-V12-1** (v1.2): o detector de perfil
full-range, que foi **tentado e rejeitado** — o modelo piora em
perfil (v07: 0% de caixas contra 81% do short-range; landmarks
no crop full 8,0/13,5/6,5% contra 25,0/38,5/5,5% do short).
O problema é o modelo, não a encanação. Veredito: aceitar o
limite, como o AICONTACT (trava de cabeça + plano B).
Detalhes em `../RELATORIO_TESTE12.md` §1–§2.

| Arquivo | O que é | Tamanho |
|---|---|---|
| `litert_lb.json` | Dump do experimento (litert, variante lb) | ~4,5 MB |
| `litert_full.json` | Dump do experimento (litert, variante full) | ~4,5 MB |
| `task_dump.json` | Dump do `face_landmarker.task` | ~0,4 MB |

## O que ficou de fora (e por quê)

- **`.venv-v12-exp/` (314 MB)** e **`.scratch-v12/debs/`** — o
  ambiente virtual e os pacotes `.deb` do experimento (mediapipe
  1.3.0 + `libEGL.so.1`/`libGLESv2.so.2`). Não vão ao GitHub:
  são ambiente instalado, não código. O `.venv` pinado do
  programa (mediapipe 0.10.32) não precisa deles.
