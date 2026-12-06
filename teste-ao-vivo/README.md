# teste-ao-vivo/ — O TESTE AO VIVO NO PC DO TONY (E7/E8)

> **Nota (2026-12-06):** o roteiro aqui é o **E7**, escrito para
> o Python v1.2. O teste ao vivo atual é o **E8** — o mesmo
> roteiro, aplicado ao programa **Rust** (`../programa-rust/`):
> p90 com a janela única no Xeon, ms a 1280×720, gravação 1920
> ao vivo e a câmera virtual. Só o Tony executa — no PC dele,
> com a webcam dele.

**O único item pendente do projeto inteiro.** Tudo o que dá
para fazer neste servidor está feito e medido (v0.4–v1.2, Rust
Fase 1–3). O que falta é rodar o programa **ao vivo, no PC do Tony**
(Windows 10/11, webcam de verdade, OBS Virtual Camera) e medir
de verdade — porque aqui não tem Windows, nem webcam, nem GPU.

## O que o E7 decide

1. **p90 fim a fim com a janela única no Xeon** — está dentro
   dos 33 ms? (nesta VM: 39,97–47,93 ms, por contenção de CPU
   com o Xvfb; no PC dele, com 6 núcleos e Windows nativo,
   pode estar dentro — só o teste ao vivo diz).
2. ms/quadro a 1280×720 (720p é o teto seguro medido aqui).
3. Gravação 1920 — só vira padrão se o E7 medir p90 < 33 ms
   com ela ligada.
4. Câmera virtual — primeiro com o OBS; depois, a nossa própria
   (ver `../camera-virtual/`).

## Arquivos

| Arquivo | O que é |
|---|---|
| `ROTEIRO_E7.md` | O roteiro completo do teste ao vivo, passo a passo (preparação, 3 corridas, contingência de p90, câmera própria). |
| `medir_e7.py` | O script que mede (p90, ms/quadro, janelas) e salva o JSON em `teste-ao-vivo/resultados/`. |
| `rodar_e7.bat` | Atalho do Windows: roda o `medir_e7.py` com o `.venv` do programa. |

**Só o Tony executa** — no PC dele, com a webcam dele. Nada
disto roda neste servidor (regra A16).
