# programa/ — O PROGRAMA (PYTHON v1.2, CONGELADO)

> **Nota (2026-12-06):** o programa atual é o **Rust**
> (`../programa-rust/`). Esta pasta é o **Python v1.2 congelado**
> — a referência de onde o Rust saiu. Não se mexe nele; serve
> para comparar. A instalação e o uso do programa atual estão
> em `../programa-rust/CONTRATO.md` e
> `../programa-rust/EMPACOTAMENTO_ONNX_WINDOWS.md`.

Isto aqui **era o programa**: o **Contato Visual v1.2** — contato ocular
ao vivo na CPU, Windows 10/11, sem pagamento, sem assinatura, sem
cartão. Ele pega a imagem da webcam, corrige o olhar para a câmera
e entrega a imagem corrigida numa câmera virtual (OBS Virtual
Camera), para usar no Zoom, Meet e Teams.

## Arquivos

| Arquivo | O que é |
|---|---|
| `contato_visual.py` | O programa (v1.2). Modos warp, geométrico e overlay (AR). |
| `janela_controle.py` | A janela única: vídeo à esquerda, painel Settings à direita. |
| `verificar.py` | Checa se está tudo instalado (Python, pacotes, modelos, câmera). |
| `requirements.txt` | Dependências pinadas (mediapipe 0.10.32, onnxruntime 1.32.0, numpy 2.5.5, opencv-contrib-python 5.1.0.95, pyvirtualcam 0.15.0). |
| `instalar.bat` | Cria o `.venv` e instala as dependências. |
| `iniciar.bat` | Abre o programa. |
| `verificar.bat` | Roda o `verificar.py`. |
| `INSTALACAO.md` | **Instalação completa, passo a passo** — comece por ele. |
| `COMO_LIGAR_JANELA.md` | Como a janela de controle se liga ao programa (4 passos). |
| `licencas/` | Origem e licenças de cada arquivo de terceiros (`ORIGEM.txt`). |

## Instalar e rodar (resumo)

1. Duplo clique em `instalar.bat` (cria o `.venv` e instala tudo).
2. Baixar os dois modelos para `programa\modelos\` — ver
   `INSTALACAO.md` §5 (links oficiais).
3. Duplo clique em `iniciar.bat`.

Detalhes, problemas comuns e como testar: `INSTALACAO.md`.

## Atenção

- **`modelos/` NÃO está neste repositório** (regra A9: nada de pesos
  no GitHub). O programa não roda sem os dois arquivos em
  `programa\modelos\`: `face_landmarker.task` (MediaPipe, link
  oficial na `INSTALACAO.md` §5) e `warp.onnx` (repositório
  original — ver `INSTALACAO.md` §5 e §8). O `verificar.bat`
  avisa se faltar algum.
- O programa escreve `contato-visual.log` e `config.json` na
  própria pasta `programa/` — esses dois arquivos são do PC de
  quem usa, não vão ao GitHub.
- Versões anteriores do código estão em
  `../testes/versoes-anteriores/` (só para consulta — não rodar
  a partir de lá).
