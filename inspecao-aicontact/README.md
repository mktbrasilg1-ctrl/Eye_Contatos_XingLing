# inspecao-aicontact/ — INSPEÇÃO DO AICONTACT (FaceStream)

**Isto NÃO é o programa.** Isto é a inspeção do outro programa —
o **AICONTACT, da FaceStream** (https://aicontact.ai/), versão
**1.0.1** (build 2025-10-01), Windows 64 bits — o programa que
serve de **base raiz** para o nosso (ver o `README.md` da raiz).
Ele foi inspecionado **sem instalar e sem rodar**: só análise
estrutural do pacote baixado (zip de 117 MB, 197 arquivos, 270 MB
extraídos), com o código compilado (Unity 2022.3.62f1, Mono)
lido como IL.

## O que a inspeção encontrou (resumo)

- Técnica **AR overlay** (não warp, não generativa): ele redesenha
  os olhos em camadas (esclera, íris, pupila, brilho, lentes)
  alinhadas aos landmarks da íris — com os modelos **MediaPipe**
  (FaceDetection + FaceMesh 468 landmarks + IrisTracking)
  **dentro do pacote** (3 modelos TFLite, 3.975.097 B no total).
- Roda na **CPU, sem verificação de GPU** — a trava de RTX do
  NVIDIA Broadcast é um bloqueio, não uma necessidade técnica
  (o P5, respondido).
- Câmera virtual própria: filtro DirectShow "UnityCam".
- Pagamento: trial de 13 dias + PayPal ($6/mês ou $60 vitalício),
  com a checagem local. **A inspeção só mapeou o pagamento —
  nunca contornou, desativou ou removeu nada.** O nosso programa
  nasceu sem nenhuma camada de pagamento.

## Arquivos

| Arquivo | O que é |
|---|---|
| `INDICE_ITENS_AICONTACT.md` | Índice de todos os itens (A1–A75). |
| `INSPECAO_AICONTACT_RODADA_A1.md` | Rodada A1 — inventário, técnica, pipeline, licença (A1–A30). |
| `INSPECAO_AICONTACT_RODADA_A2.md` | Rodada A2 — modelos, backend, ângulo da cabeça, timing (A31–A56). |
| `INSPECAO_AICONTACT_RODADA_A3.md` | Rodada A3 — third-party-notices, IAP, fade, gravação (A35, A57–A63). |
| `INSPECAO_AICONTACT_RODADA_A4.md` | Rodada A4 — **o ponto do pagamento** (A64–A69): a porta é uma troca de tela; o núcleo nunca lê a licença. |
| `INSPECAO_AICONTACT_RODADA_A5.md` | Rodada A5 — checagem final de consistência + paridade (A70–A75). |
| `evidencias/` | Evidências pequenas: notas da cena (level0), grafos `.pbtxt` do MediaPipe, trechos de IL. |

## Resultado

**75 itens (A1–A75) — 74 resolvidos, 1 parcial (A4). Desconhecidos: 0.**
A inspeção está fechada no que o pacote permite determinar. Três
desconhecidos de nível de parâmetro (escala do `distanceBuffer`,
RGB exato das 4 lentes, fator exato do `expandEyes`) estão
registrados na lista de prioridades (`docs/LISTA_PRIORIDADES.md`).

## O que ficou de fora (e por quê)

- **`evidencias/rodadaA2/Mediapipe.Runtime.il` (20.040.039 B, ~20 MB)**
  — NÃO incluído: sozinho, é maior que o limite de transporte
  (~4,5 MB por arquivo já subiu bem; acima de ~10 MB não se
  tenta). As conclusões tiradas dele estão nos relatórios A2.
  O arquivo continua no servidor, em
  `~/workspace/icontact/rodadaA2/`.
- **`evidencias/rodadaA2/Assembly-CSharp.il` (4.439.061 B, ~4,4 MB)**
  — incluído: é o código da aplicação em IL (90.506 linhas);
  cabe no limite que já foi usado antes (4,53 MB).
- **O zip do AICONTACT e o pacote extraído (270 MB)** — não entram
  no repositório. Só os relatórios da inspeção.
- **Nenhum código, DLL, modelo ou asset dele foi copiado** para o
  nosso programa: o que usamos são os parâmetros e a metodologia
  mapeados + as tecnologias abertas (MediaPipe, do Google).
