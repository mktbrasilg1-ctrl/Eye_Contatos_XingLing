# Olhos Contatos IA — Contato Visual (Rust)

**Contato ocular ao vivo na CPU, no Windows, sem pagar nada.**

Este repositório guarda o **Contato Visual em Rust**: um programa
que pega a imagem da webcam, corrige o olhar para a câmera e
entrega a imagem corrigida numa câmera virtual — para a pessoa do
outro lado ver você olhando para ela, no Zoom, no Meet e no
Teams. Funciona num PC comum, sem placa de vídeo cara, sem NPU,
sem assinatura, sem cartão de crédito, sem trial.

O objetivo é um só: **a pessoa do outro lado vê você olhando
para a câmera.** A tecnologia que faz isso é a nossa — a CPU
diretamente.

---

## QUAL É O PROGRAMA

**`programa-rust/` — Contato Visual em Rust** (Rust + ONNX
Runtime + MediaPipe, via `ort`).

- **O que faz:** corrige o olhar ao vivo (webcam → correção →
  câmera virtual → Zoom/Meet/Teams). Três modos: **warp** (desloca
  os olhos para o centro), **geométrico** e **overlay** (redesenha
  os olhos em camadas, como o AICONTACT faz).
- **Onde roda:** Windows 10 e 11, PC sem GPU — o alvo é o PC do
  Tony: CPU Xeon E5-2630 v3, 16 GB de RAM, AMD RX 580, webcam USB.
- **Meta de desempenho:** menos de **33 ms por quadro** (30 fps).
- **O que NÃO tem:** pagamento. Nada de trial, nada de assinatura,
  nada de conta, nada de PayPal. O programa simplesmente funciona.
- **Como compilar e usar:** ver `programa-rust/CONTRATO.md` e
  `programa-rust/EMPACOTAMENTO_ONNX_WINDOWS.md`.

**`programa/` — Contato Visual v1.2 (Python, CONGELADO).** É a
referência de onde o Rust saiu: o programa que funcionava em
Python (OpenCV + MediaPipe), congelado em v1.2. Não se mexe
nele — serve para comparar. A base atual é o Rust.

**`csharp-parado/` — a tentativa em C# (PARADA).** O plano C# /
Unity ficou parado por bloqueio de licença do Unity neste
servidor; ficam aqui o plano, a especificação, a avaliação que
escolheu o Rust, o esqueleto Unity e o PoC da Fase 1. Só
referência — nada disto é o programa.

## O QUE NÃO É O PROGRAMA

As outras duas pastas grandes **não são o programa** — são as
**inspeções** dos dois programas que serviram de referência para
construir o nosso. Elas estão aqui separadas, com o nome de cada
um bem visível, para ninguém confundir.

### `inspecao-aicontact/` — a inspeção do AICONTACT (FaceStream)

O **AICONTACT** (https://aicontact.ai/) é o programa que virou a
**base raiz** do nosso. Ele faz contato ocular ao vivo **sem
placa de vídeo** — usa MediaPipe na CPU e redesenha os olhos em
camadas (técnica AR overlay). Foi inspecionado sem instalar e sem
rodar: só análise do pacote (v1.0.1, Unity, Windows).

O que ele nos ensinou de mais importante:

1. **Contato ocular na CPU é possível num produto de verdade** —
   a trava de RTX do NVIDIA Broadcast é um **bloqueio, não uma
   necessidade técnica**.
2. Os modelos podem vir **dentro do pacote** (os 3 modelos
   MediaPipe dele, 3.975.097 B no total).
3. Existe uma terceira técnica além do warp: o **overlay AR**,
   mais barato na CPU.
4. A câmera virtual pode ser um filtro DirectShow simples.

**75 itens mapeados (A1–A75), 0 desconhecidos.** A inspeção está
fechada. O pagamento dele (trial de 13 dias + PayPal) foi só
**mapeado** — nunca contornado, desativado ou removido. O nosso
programa nasceu sem nenhuma camada de pagamento.

### `inspecao-nvidia-broadcast/` — a inspeção do NVIDIA Broadcast v2.3.0

O **NVIDIA Broadcast** foi a primeira referência (o nosso v0.4
nasceu da base dele). A inspeção dele está **pausada desde
2026-12-05** — o foco passou para o AICONTACT, que funciona sem
placa de vídeo. Os resultados estão guardados aqui, separados.

O que ele nos ensinou de mais importante: o pipeline de Eye
Contact dele (gaze warp), a estrutura do instalador (283 entradas,
**nenhum modelo dentro** — os pesos chegam por OTA) e o mapa
completo de como o programa dele pensa.

**8 desconhecidos originais: 3 resolvidos, 5 parciais, 0 sem
resposta.** Os 5 parciais vivem dentro do modelo OTA (que não
está no instalador e não é baixado sem decisão do Tony).

> **Resumo da diferença:** o AICONTACT montou tecnologia aberta
> (MediaPipe, do Google) e pôs o pagamento depois; a NVIDIA
> construiu tecnologia própria (modelos Maxine, trava de RTX).
> O nosso programa é feito com tecnologia aberta e parâmetros
> mapeados — **nada de código, DLL, modelo ou asset copiado
> de nenhum dos dois**.

---

## ESTADO ATUAL (2026-12-06)

A transfusão do programa Python v1.2 para Rust está **completa
e verificada por execução** neste servidor. Números medidos no
binário `target/release/contato_visual` (md5
`a213c4e3274c8bccb0afd48dc6b19b49` — o binário em si **não** está
neste repositório; ver `programa-rust/evidencias/`):

| Medida | Resultado |
|---|---|
| Fase 1 (prova de conceito) | **PASSOU** — 478 landmarks por rosto, diferença 0,000 px vs Python, 9–11 ms/quadro, 234 MB |
| Fase 2 | **COMPLETA** — programa inteiro transfundido, a compilar |
| Fase 3 | **COMPLETA** — 18 buracos B1–B18 resolvidos ou fechados por medição; verificação por execução |
| Fix da deteção | deteção em perfil corrigida (v03/v07 voltaram a detetar como na prova) |
| B12 | checkbox G **bloqueado** durante a contagem de 5:00 (como o botão e a tecla E) |
| overlay_perfil | **ligado** por padrão — correção do overlay em perfil: v03 0,0% → 92,8%, v07 2,6% → 99,6%, v06 62,8% → 97,0% |
| Fix do resize | resize bilinear separável: 13,9 → 7,6 ms/quadro, saída byte-idêntica |
| Bateria (7 vídeos × 4 modos) | **28/28, rc=0** |
| Testes de unidade | **56/56** (3 ignorados por desenho) |
| Tempo por quadro (médias) | **14,5–17,3 ms** (overlay 14,5; geométrico 15,3; warp 17,3) |
| p90 fim a fim | **0/7 vídeos acima de 33 ms** em todos os modos (p90 21,6–24,9 ms) |
| Memória (RSS) | **~166 MiB** |
| Deteção | idêntica ao Python em todos os vídeos (1,4 / 99,7 / 63,9 / 99,6 / 99,8 / 99,8 / 99,8%) |

Detalhes: `programa-rust/RELATORIO_BATERIA_FIX.md`,
`programa-rust/RELATORIO_DETECCAO_FIX.md`,
`programa-rust/RELATORIO_OVERLAY_PERFIL_V06.md`,
`programa-rust/RELATORIO_CONSOLIDACAO_FASE3.md` e a auditoria
de paridade V3 em `programa-rust/AUDITORIA_PARIDADE_V3_RUST.md`
(paridade contra os 75 itens A1–A75 do AICONTACT e os buracos
B1–B18 do Python v1.2).

**O que cada fase trouxe:**

- **Fase 1** — prova de conceito: o detector MediaPipe em Rust
  (`mediapipe` 0.1.0) acha os mesmos 478 landmarks que o Python,
  com diferença 0,000 px, em 9–11 ms/quadro.
- **Fase 2** — transfusão completa: correção (warp, geométrico,
  overlay), janela única, gravação, câmera virtual, CLI — tudo
  em Rust, a compilar, ~25 ms/quadro de média na primeira
  medição.
- **Fase 3** — verificação por execução: os 18 buracos B1–B18
  fechados com testes reais (56/56), bateria 28/28 nos 7 vídeos,
  fix da deteção, B12 bloqueado, overlay_perfil ligado, fix do
  resize (v06 p90 35,8 → 29,8 ms).

**O que ficou para o teste ao vivo (E8):** só o que este
servidor não pode provar — rodar com webcam de verdade, no
Windows, no PC do Tony: p90 com a janela aberta, ms a 1280×720,
gravação 1920 ao vivo e a câmera virtual (primeiro OBS, depois
a nossa). Ver `teste-ao-vivo/ROTEIRO_E7.md` (roteiro E7, da era
Python — o E8 é o mesmo roteiro aplicado ao programa Rust).

---

## O QUE NÃO FUNCIONOU

Tudo abaixo foi **tentado, medido e rejeitado** — com o motivo
registrado. Nada foi escondido: o que não funciona está aqui
para ninguém tentar de novo à toa. (Herança do Python v1.2 —
ver `testes/RELATORIO_TESTE02.md` … `RELATORIO_TESTE13.md`.)

| Item | Por que não funcionou |
|---|---|
| Detector de perfil full-range (v1.2) | O modelo piora em perfil: v07 acha 0% das caixas (short-range acha 81%); landmarks no crop full 8,0/13,5/6,5% contra 25,0/38,5/5,5% do short. O problema é o modelo, não a encanação. Limite aceito, como o AICONTACT (trava de cabeça + plano B). |
| Pular detecção a cada 3 quadros (`pular=2`, v1.0) | Corrigindo cai até 2,5 pp e o p90 **não** cai. Fica `pular=1`. |
| Íris ×0,35 (v1.0) | Não muda nem corrigindo nem a diferença no olho. Fica o 0,25 dele. |
| Centralização em 3 (v1.0) | Sem diferença clara. Fica o valor bruto, como o dele ao vivo. |
| Métrica de olho aberto dele (v1.0) | Diz "fechado" em 9–12% dos quadros com o olho aberto e "aberto" durante piscadas. Fica a nossa razão de abertura. |
| Detecção em dois passos (v1.0) | Piora (v03/v07: 0,3%) e custa ~24 ms. |
| Separar os modelos (v1.0) | O pacote único já tem o detector dele (229.746 B contra 222.634 B). |
| Naturalidade fator 2,0 / teto 0,50–0,70 (v1.1) | Olho âmbar assimétrico em close-up (v02, quadro 181). Fica fator 1,5 / teto 0,35. |
| 1080p com luz fraca (v1.0) | v06: 35,9 ms — estoura os 33 ms. **720p é o teto seguro em tempo real.** |
| Detecção em quadro reduzido (v0.9) | Tempo só 0,89–0,91× (precisava < 0,8×); o resize come quase todo o ganho. |
| Trava dura de cabeça >20° (v0.6) | Cortou o v04 de 95,3% para 84,5%. Ele não desliga com a cabeça torta — compensa e avisa. Revertido. |
| Espelho / rotação / Haar para perfil (v1.1) | 308–531 ms/quadro. Inviável. |
| Gravação 1920 como padrão (v1.1/v1.2) | p90 do loop 37,14 → 72,79 ms. Fica desligada; só vira padrão se o E8 medir p90 < 33 ms com ela ligada. |
| Contingência de p90 (v1.2) | Prévia menor / 15 fps economiza 7–10 ms, mas **nenhuma** variante chega a 33 ms nesta VM. Pronta, desligada por padrão. |

**Limites aceitos (não são defeitos a corrigir):** cabeça de
perfil (v01/v03/v07 corrigem 0% no warp — o landmarker não acha
landmarks com a cabeça virada, igual ao AICONTACT, que também
tem o limite); detecção direta por quadro é mais baixa que a
cobertura com reuso.

---

## QUAL É O TESTE

O teste é sempre o mesmo, para toda versão provar que não piorou:

- **7 vídeos** (Pexels, 960×540, até 20 s): v01 videoconferência,
  v02 olhando a tela, v03 fone olhando a tela, v04 telefone
  olhando a tela, v05 óculos olhando a tela, v06 óculos com luz
  fraca, v07 de lado com óculos.
- **O harness** roda os três modos (+ overlay) nos 7 vídeos e
  mede detecção %, corrigindo %, diferença no olho e ms/quadro
  — sempre nos mesmos quadros e landmarks. No Rust, o harness é
  `programa-rust/rodar_bateria_fix.sh` + `cargo test` (56/56);
  no Python era `testes/testar_teste02.py`.
- **Os vídeos não estão neste repositório** (licença Pexels,
  7,8 MB). Os números estão nos JSONs e relatórios em `testes/`
  (Python) e em `programa-rust/evidencias/` (Rust).

**O único item pendente é o E8 — o teste ao vivo no PC do Tony.**
Tudo o que dá para fazer neste servidor está feito. O E8 roda
no PC dele, com webcam de verdade e OBS Virtual Camera, e decide:
p90 com a janela única no Xeon (dentro dos 33 ms?), ms a
1280×720, gravação 1920 ao vivo e a câmera virtual (primeiro
OBS, depois a nossa).

---

## COMO COMPILAR E USAR (RUST)

Resumo — o passo a passo completo está em
**`programa-rust/CONTRATO.md`** e
**`programa-rust/EMPACOTAMENTO_ONNX_WINDOWS.md`**:

1. Instalar o Rust (estável) no Windows.
2. `cargo build --release` dentro de `programa-rust/`.
3. Baixar os modelos ONNX/MediaPipe para o sítio indicado no
   `EMPACOTAMENTO_ONNX_WINDOWS.md`. **Os modelos não estão
   neste repositório** (regra: nada de pesos no GitHub).
4. Rodar `target/release/contato_visual` (ou o `.exe` gerado
   no Windows).

Uso: escolher a fonte (webcam ou vídeo), o modo (warp,
geométrico ou overlay), a força e a cor da íris na janela única;
a saída vai para a câmera virtual do OBS (ou, depois do E8,
para a nossa câmera própria — ver `camera-virtual/`).

Para o Python v1.2 (referência congelada): ver
`programa/INSTALACAO.md`.

---

## MAPA DO REPOSITÓRIO

| Pasta | O que tem dentro |
|---|---|
| `programa-rust/` | **O programa** (Rust): código, testes, relatórios das Fases 1–3 e dos fixes, auditoria de paridade V3, evidências de execução. |
| `programa/` | **Referência congelada** (Python v1.2): código, janela, instaladores `.bat`, `INSTALACAO.md`. |
| `csharp-parado/` | A tentativa em C# / Unity (parada): plano, especificação, avaliação, esqueleto e PoC da Fase 1. |
| `docs/` | Lista de prioridades, checklist, comparativo, layout, roteiro de construção, auditorias. |
| `inspecao-aicontact/` | Inspeção do **AICONTACT** (rodadas A1–A5, 75 itens, 0 desconhecidos) + evidências. |
| `inspecao-nvidia-broadcast/` | Inspeção do **NVIDIA Broadcast v2.3.0** (rodadas 33–40 + mestres) — pausada. |
| `testes/` | Scripts de teste, JSONs de resultados, relatórios v0.5–v1.3 (Python), versões antigas, experimentos v1.2. |
| `teste-ao-vivo/` | O teste ao vivo no PC do Tony (E7/E8) — único item pendente. |
| `camera-virtual/` | O pacote da câmera virtual própria (UnityCapture, MIT) — pronto, entra depois do E8. |
| `README.md` (este arquivo) | O mapa geral. |
| `MANIFESTO_UPLOAD.md` | A lista exata do que sobe ao GitHub, com tamanhos e exclusões. |

Cada pasta tem um `README.md` curto explicando o que tem ali.

## O QUE NÃO ESTÁ NESTE REPOSITÓRIO (E POR QUÊ)

- **`programa-rust/target/`** — artefactos de compilação
  (~1,8 GiB, incluindo o binário). Regenera-se com
  `cargo build --release`. **Nenhum binário vai ao GitHub.**
- **`programa/modelos/`** — os dois modelos (pesos). Não subimos
  pesos ao GitHub (regra A9). Baixar pelos links da
  `INSTALACAO.md` §5.
- **`quadros*/`** — os PNGs de antes/depois dos testes (~800 MB).
  Ficam no servidor; os números estão nos JSONs e relatórios.
- **Vídeos de teste** (7,8 MB, Pexels) — não precisam estar aqui;
  o teste de verdade é com a webcam (E8). O upload por
  `push_files` só aceita texto UTF-8 — os vídeos nem são
  subíveis por esse caminho.
- **`.venv/`, `__pycache__/`, `*.log`, `config.json`, `.deb`** —
  ambiente instalado e arquivos do PC de quem usa.
- **Qualquer `.exe`** — nunca.
- **O instalador do Broadcast e o zip do AICONTACT** — só os
  relatórios da inspeção entram; os pacotes originais não.
- **`csharp-parado/instalacao/` (12,2 GiB)** — Unity Editor,
  pacotes e instaladores da tentativa C#. Só os relatórios vão.

## ORIGENS

- **O programa** é nosso, escrito do zero — primeiro em Python
  (OpenCV + MediaPipe do Google + modelo warp ONNX), depois
  transfundido para Rust (ONNX Runtime + MediaPipe). Nada de
  código, DLL, modelo ou asset copiado de nenhum dos dois
  programas inspecionados — só parâmetros e metodologia mapeados.
- **AICONTACT** (FaceStream, https://aicontact.ai/) — base raiz.
  Inspeção em `inspecao-aicontact/`.
- **NVIDIA Broadcast v2.3.0** — primeira referência. Inspeção em
  `inspecao-nvidia-broadcast/`.
- **MediaPipe** (Google) — detecção de rosto e landmarks
  (`face_landmarker.task`, link oficial na `INSTALACAO.md` §5).
- **warp.onnx** — do projeto Icontact (MIT); o arquivo que usamos
  está no repositório original (ver `INSTALACAO.md` §5 e §8).
- **Câmera virtual própria** — UnityCapture (MIT), compilado por
  nós com CLSID e nome próprios (ver `camera-virtual/`).

## HISTÓRICO (DE ONDE VEIO CADA PASTA)

- **2026-12-05:** repositório reorganizado a partir da pasta de
  trabalho `teste-02` (onde o programa foi construído em Python)
  e do repositório original (`tonnyrox/Nvidia_Broadcast_XingLing`,
  onde estão a inspeção do Broadcast e as listas atuais).
  Primeiro upload organizado: 180 arquivos, 18,9 MB (Python v1.2
  como base).
- **2026-12-05/06:** transfusão para Rust — Fase 1 (prova de
  conceito, PASSOU), Fase 2 (transfusão completa), Fase 3
  (verificação por execução, 56/56 testes, bateria 28/28).
- **2026-12-06:** esta árvore — a base passa a ser o Rust
  (`programa-rust/`); o Python v1.2 fica congelado como
  referência (`programa/`); o C# fica parado (`csharp-parado/`).

Mapa antigo → novo (Python, 2026-12-05):

| Antes (pasta de trabalho) | Agora (neste repositório) |
|---|---|
| `teste-02/programa/` | `programa/` |
| `teste-02/indicadores/` (documentos) | `docs/` |
| `teste-02/indicadores/` (relatórios e JSONs) | `testes/` |
| `teste-02/teste_ao_vivo/` | `teste-ao-vivo/` |
| `teste-02/camera-virtual/` | `camera-virtual/` |
| `teste-02/testar_*.py` | `testes/testar_*.py` |
| `~/workspace/icontact/` (A1–A5) | `inspecao-aicontact/` |
| clone `inspecao-broadcast/` (rodadas 33–40 + mestres) | `inspecao-nvidia-broadcast/` |
| clone `projeto-contato-visual/` (LISTA, CHECKLIST, COMPARATIVO) | `docs/` |
| `teste-03/contato-visual/` (Rust) | `programa-rust/` |
| `teste-03/` (C# parado) | `csharp-parado/` |

Os documentos históricos (`docs/LISTA_PRIORIDADES.md`,
`docs/ROTEIRO_CONSTRUCAO.md`, `docs/README_TESTE02.md` e os
relatórios em `testes/`) ainda citam os caminhos antigos — são
registros da época, não foram reescritos; a nota no topo de cada
um explica o mapa. Os arquivos vivos (programa, scripts de
teste, `INSTALACAO.md`, `ROTEIRO_E7.md`) já usam os caminhos
novos.

---

*Contato Visual (Rust) — Fase 3 completa, 2026-12-06. Único item
pendente: **E8, o teste ao vivo no PC do Tony**.*
