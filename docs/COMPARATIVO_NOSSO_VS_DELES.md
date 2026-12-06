# Comparativo — nosso programa vs NVIDIA Broadcast (e Windows NPU)

**Duas vertentes, em paralelo (Silvio, 2026-12-05 ~02:27):** (1) a
pesquisa no Broadcast, procurando a raiz e as respostas do
programador; (2) a criação do nosso, ao mesmo tempo. O método é o
vai-e-volta: o nosso levanta a dúvida, o dele responde, a gente
volta e arruma o nosso.

**O objetivo é o mesmo; só o motor muda:** o dele é a placa de
vídeo (GPU RTX), o do Windows é o NPU, o nosso é o processador
(CPU). Sem NPU e sem a placa exclusiva deles, o nosso tem que ficar
tão bom quanto o deles.

## O que o dele faz (parâmetros já mapeados — usar no nosso)

| Parâmetro dele | Valor mapeado | Onde usar no nosso |
|---|---|---|
| Landmarks | 68 fixos | Face Landmarker já usa 468; o recorte do olho usa os cantos |
| Pose | quaternion + translação 3D; normaliza antes da rede | Experimento E3 (girar a caixa pelo yaw) |
| QualityLevel padrão | 21 (STREAMING_MEDIUM) | Referência de qualidade; o nosso não tem esse controle |
| fps | presets 30/60 (29.97→30, 59.94→60) | Manter 30 fps no nosso caminho |
| Efeito dos olhos | GazeWarp, 15 parâmetros, slot 6 Run por quadro | Nosso warp.onnx + modo Geometric |
| Olhar | 20° total / 30° zero (perfil NIM) | Experimento E2 (perfil "nvidia-20-30") |
| Olho mínimo | EyeSizeSensitivity 2–6 | Experimento E5 (olho_min_px no config) |
| Oclusão | confiança de landmark (número interno DESCONHECIDO) | Experimento E4 (dois sinais) |
| Transição | suave (rampa do próprio efeito) | Experimento E6 (curva em S) |

## O nosso hoje (v0.4, 2026-12-05) — o que falta (minuciado)

Medido neste Linux de teste, com os 7 vídeos (`TESTE_VIDEOS.md`).
Meta: **< 33 ms/quadro no Xeon E5-2630 do Tony**, CPU, via OBS.
Detalhes em `RELATORIO_FALTAS_NOSSO.md`.

| Ponto | v0.3.1 (antes) | v0.4 (agora) | O dele / Windows |
|---|---|---|---|
| Warp (correção do olho) | p90 **72–76 ms** | p90 **10–18 ms** (quadros seguidos) | GPU/NPU, dentro do orçamento |
| Detector de rosto | p90 **70–85 ms** | média 8–18 ms (pula 1 quadro) | — |
| Total por quadro | **50–85 ms** | **15–20 ms** | < 33 ms |
| Modo Geometric | p90 **3–10 ms** | reserva (o warp agora cabe no orçamento) | — |
| Recorte do olho | sem normalizar pela pose | **gira com o yaw (E3)** | normaliza pela pose |
| Transição ao olhar para o lado | rampa linear | **curva em S (E6)** | recorte e transição perfeitos |
| Oclusão (óculos, sombra) | 1 sinal (pele > 0,65) | **2 sinais (E4)** — o sinal único desligava a correção em vídeo normal | confiança de landmark |
| Olho pequeno/longe | 18 px fixo | **olho_min_px no config (E5)**, 18 px confirmado | EyeSizeSensitivity 2–6 |
| Perfil de olhar | normal/amplo/nvidia | **"nvidia-20-30" é o padrão (E2)** | 20°/30° (NIM) |
| Teste ao vivo no PC do Tony | **nunca feito** | **nunca feito** | — |

## O que o dele e o Windows fazem perfeito e o nosso não

- **Recorte do olho:** perfeito nos dois; no nosso, o recorte não
  compensa a pose da cabeça (E3).
- **Transição:** perfeita nos dois; no nosso, a rampa é linear e a
  mudança de olhar é brusca (E6).
- **Tempo:** dentro do orçamento nos dois; no nosso, 50–85 ms
  contra a meta de 33 ms (E1).

## Regras desta frente

- Nada copiado do modelo Maxine; nada de burlar verificação de
  GPU; nada de OTA; nada de sugerir RTX, NPU ou gasto.
- O nosso roda em CPU no Xeon E5-2630 v3, 16 GB, RX 580 (a placa
  AMD não roda o Broadcast; se ela ajuda no nosso, é outra
  história, para depois).
- Cada mudança é medida nos 7 vídeos antes e depois; o que piorar,
  reverte.
