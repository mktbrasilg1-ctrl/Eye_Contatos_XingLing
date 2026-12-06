# Instalação e replicação — Contato Visual v1.2

Documento completo para instalar o programa no PC do Tony e replicar
a instalação do zero, sem faltar nada. Versão 1.2 (R-C9), 2026-12-05.

- **Programa:** Contato Visual — correção do olhar ao vivo em
  videoconferências (como o "Eye Contact" do NVIDIA Broadcast e do
  Windows Studio Effects), sem NPU e sem placa NVIDIA.
- **Totalmente grátis:** sem pagamento, sem conta, sem cartão, sem
  trial. O programa funciona normalmente depois de instalado.
- **Computador alvo:** Windows 10 ou 11, Xeon E5-2630 v3 (X99),
  16 GB de RAM, AMD RX 580 8 GB. **O programa usa só o processador**
  (a placa de vídeo não é exigida). O processador precisa ter AVX2
  (os Xeon E5 v3 e v4 têm). Webcam USB 720p ou melhor.
- **Repositório:** https://github.com/mktbrasilg1-ctrl/mktbrasilg1-ctrl-Olhos_Contatos_IAs
- **Repositório original (modelos e inspeção do Broadcast):** https://github.com/tonnyrox/Nvidia_Broadcast_XingLing

## 1. O que precisa antes

| Item | Onde obter | Para que |
|---|---|---|
| Python 3.12, 64 bits | https://www.python.org/downloads/release/python-31210/ (3.12.10, testado na v0.3.1; o venv pinado aqui roda 3.12.3) | Rodar o programa |
| OBS Studio (gratuito) | https://obsproject.com | Fornece a câmera virtual. Não precisa ficar aberto. |
| Webcam USB | — | Entrada de vídeo ao vivo |
| Internet | — | Só na instalação (o `pip` baixa as dependências). Depois, o programa roda offline. |

Não instalar Python 3.13 nem 32 bits: o `instalar.bat` procura
`py -3.12` de 64 bits e falha sem ele.

## 2. Passo a passo (PC do Tony)

1. Baixe o repositório (ou o ZIP da release) e extraia numa pasta,
   por exemplo `C:\ContatoVisual`.
2. Dê dois cliques em `programa\instalar.bat` (precisa de internet).
   Ele cria o `.venv`, instala as dependências do
   `requirements.txt` e roda o `pip check` no fim. Se o `pip check`
   reclamar de conflito, rode o `verificar.bat` e copie a saída
   antes de continuar (ver §7).
3. Dê dois cliques em `programa\verificar.bat` e confira se está
   tudo OK (ver §3).
4. Dê dois cliques em `programa\iniciar.bat`. Abre uma janela só:
   vídeo à esquerda, painel de configurações à direita (igual à
   referência). Sem webcam, o programa abre a prévia com a splash e
   aguarda a câmera.
5. Na primeira reunião (Zoom/Meet/Teams), escolha como câmera
   **"OBS Virtual Camera"** (ou **"Contato Visual Virtual Camera"**,
   depois de instalada — ver §5). A outra pessoa tem que ver você
   olhando para a câmera.

O programa salva as configurações em `programa\config.json`
(criado na primeira vez que algo muda; não existe por padrão e
não precisa existir para rodar — os padrões valem sozinhos).
As gravações da sessão (tecla R) vão para
`Vídeos\ContatoVisual\Gravacoes`.

### Teclas principais (dentro da janela)

C calibrar | G liga/desliga o contato | V modo
warp/geometric/overlay/desligado | I cor da íris | X/D tela
dividida | N contorno do rosto | E estado do contato
(Semi/No/Full) | R gravar/parar | Q ou Esc sair.
A lista completa aparece no log do programa ao abrir.

### Opções úteis de linha de comando

```bat
iniciar.bat --duas-janelas
iniciar.bat --previa-largura 480 --previa-intervalo-ms 66
iniciar.bat --backend-camera unitycapture
```

- `--duas-janelas`: modo antigo (prévia OpenCV + painel separado).
  Só como fallback se a janela única não abrir. O padrão é a
  janela única.
- `--previa-largura 480 --previa-intervalo-ms 66`: contingência
  do p90 da janela única (prévia menor e/ou 15 fps). Só ligar se
  o teste ao vivo (E7) mostrar p90 acima de 33 ms — ver
  `teste-ao-vivo\ROTEIRO_E7.md` §3. Padrão: 640 px a cada 33 ms.
- `--backend-camera unitycapture`: usar a nossa câmera virtual
  em vez da do OBS. Só depois do E7 — ver §5.

## 3. Verificação (`verificar.bat`)

O `verificar.py` testa cada peça sem abrir janela de vídeo e sem
gravar nada. Saída 0 = tudo certo; saída 1 = alguma coisa falhou
(leia as linhas com FALHOU).

| Checagem | O que prova |
|---|---|
| Python 3.12 (64 bits) | Interpretador certo |
| arquivo `modelos/warp.onnx` | O modelo de warp está no lugar |
| arquivo `modelos/face_landmarker.task` | O detector/landmarker está no lugar |
| warp.onnx abre | Entradas `img [1,3,64,96]` + `turn [1,2]`; saídas `flow [1,2,64,96]` + `bright [1,1,64,96]` |
| warp.onnx responde ao giro | Giro zero = parado; giro 10/5 muda o mapa |
| MediaPipe Face Landmarker carrega | O detector abre sem câmera |
| Corretor sem rosto não trava | Sem rosto, devolve o quadro intacto |
| proteção do reflexo detecta o brilho | O reflexo especular é detectado e retirado |
| modo Geometric roda sem ONNX | A reserva funciona sem o modelo |
| webcam encontrada | Alguma webcam em 0–2 (só passa no PC com webcam) |
| câmera virtual do OBS | `pyvirtualcam` abre a OBS Virtual Camera (aviso, não erro fatal — ver §5) |
| pip check | Sem conflito de versões |

Verificado com a v1.2 em 2026-12-05 (neste servidor Linux, sem
webcam): tudo OK, exceto a webcam (FALHOU — esperado aqui, não
existe webcam neste servidor) e o aviso da câmera virtual (sem
`/dev/video` aqui). No PC do Tony, com webcam e OBS instalados,
o resultado tem que ser **"tudo certo"**.

## 4. Dependências (o que o `instalar.bat` instala)

`programa\requirements.txt` — 5 pacotes pinados, verificados
juntos em 2026-12-04 (Python 3.12, Linux; `pip check` sem
conflito):

| Pacote | Versão pinada | Para que |
|---|---|---|
| mediapipe | 0.10.32 | Face Landmarker (detector + 468 landmarks + íris) |
| onnxruntime | 1.32.0 | Rodar o `warp.onnx` no processador |
| numpy | 2.5.5 | Vetores e imagens |
| opencv-contrib-python | 5.1.0.95 | Captura, desenho, Haar (experimentos) |
| pyvirtualcam | 0.15.0 | Enviar o quadro para a câmera virtual |

Nenhum deles depende de scipy. Se o `pip check` no PC do Tony
reclamar de scipy 1.11.4 pedindo numpy<1.28, esse scipy veio de
outra coisa instalada no mesmo ambiente — não baixe o numpy sem
testar: rode o `verificar.bat` e veja a mensagem exata.

## 5. De onde vem cada modelo/peso

Nada aqui é baixado por OTA e nada é copiado de programa
proprietário. Cada arquivo tem origem e licença registradas em
`programa\licencas\ORIGEM.txt` (cópias das licenças em `programa\licencas\`).

| Arquivo | Tamanho / md5 | Origem | Licença | Como obter |
|---|---|---|---|---|
| `programa\modelos\face_landmarker.task` | 3.758.596 B / `b0e7274907a1644404fef66b28dd6d85` | Google MediaPipe (modelo público oficial) | Apache-2.0 | Download oficial: https://storage.googleapis.com/mediapipe-models/face_landmarker/face_landmarker/float16/1/face_landmarker.task — **verificado byte-idêntico** ao nosso arquivo (baixado do link oficial e comparado por md5 em 2026-12-05). Não está neste repositório — baixar pelo link oficial ao lado e colocar em `programa\modelos\` (no repositório original ele já estava desde o commit `3f1e7f4`; aqui não subimos pesos, ver §6). |
| `programa\modelos\warp.onnx` | 2.531.703 B / `98aa1fed051f40dc632f24a12d863c0c` | Projeto Icontact — https://github.com/berkayozdemr/icontact (base deste projeto; a lógica do `contato_visual.py` e a proteção do reflexo também foram portadas de lá) | MIT (cópia em `licencas\Icontact-MIT.txt`; o `ORIGEM.txt` registra "MIT ou Apache-2.0" e o repositório traz os dois textos) | Não está neste repositório — baixar do repositório original (`projeto-contato-visual/modelos/warp.onnx`, https://github.com/tonnyrox/Nvidia_Broadcast_XingLing) e colocar em `programa\modelos\`; ou baixar do projeto Icontact — ver ponto a decidir (a) no §8. Entradas/saídas verificadas: `img [1,3,64,96]` + `turn [1,2]` → `flow [1,2,64,96]` + `bright [1,1,64,96]`, opset 17. |
| `programa\modelos\blaze_face_full_range.tflite` | 1.083.786 B | Google MediaPipe (modelo público) | Apache-2.0 | Só experimento (v1.1/v1.2) — **não é usado pelo programa** e não precisa ser instalado. |
| `programa\modelos\blaze_face_short_range.tflite` | 229.746 B | Google MediaPipe (modelo público) | Apache-2.0 | Só experimento — o detector curto **já vem dentro** do `face_landmarker.task` (byte-idêntico, verificado na v1.1). Não precisa ser instalado. |
| Modelo pessoal (opcional) | — | Treinado com os próprios olhos do Tony (`coletar.py` + `treinar.py`, U-Net residual) | Próprio | Fica em `dados\` no PC dele. **Nunca vai ao GitHub.** Sem ele, o programa usa o `warp.onnx` base normalmente. |

**Regra que continua valendo (A9): NÃO subir `.exe` nem pesos
ao GitHub.** A documentação acima indica onde baixar/obter cada
arquivo, em vez de embutir os pesos no repositório. **Neste
repositório os dois modelos NÃO estão incluídos** — o Tony baixa
cada um pelos links da tabela acima. No repositório original
(tonnyrox) eles já estavam desde o commit `3f1e7f4`; aqui, nada
de peso novo.

## 6. O que vai ao GitHub e o que NÃO vai

Este repositório (mktbrasilg1-ctrl-Olhos_Contatos_IAs) leva código e documentação —
nunca `.exe`, nunca pesos novos. Árvore organizada (2026-12-05,
ver `README.md` da raiz e `MANIFESTO_UPLOAD.md`).

**Vai:**

- `programa/` — o programa v1.2 (`contato_visual.py`,
  `janela_controle.py`, `verificar.py`, `requirements.txt`,
  `instalar.bat`, `iniciar.bat`, `verificar.bat`, `INSTALACAO.md`,
  `COMO_LIGAR_JANELA.md`, `licencas/`)
- `docs/` — lista de prioridades, checklist, comparativo,
  layout, roteiro de construção e auditorias
- `testes/` — scripts de teste, JSONs de resultados e relatórios
  v0.5–v1.2 (inclui `experimentos-v12/` com os dumps do full-range
  e `versoes-anteriores/` com o código das v0.5–v1.1)
- `teste-ao-vivo/` — roteiro E7, `medir_e7.py`, `rodar_e7.bat`
- `camera-virtual/` — pacote da câmera própria (pronto)
- `inspecao-aicontact/` — inspeção do AICONTACT (rodadas A1–A5)
- `inspecao-nvidia-broadcast/` — inspeção do NVIDIA Broadcast
  (rodadas 33–40 + mestres)
- `README.md` (raiz) e `MANIFESTO_UPLOAD.md`

**Os dois modelos NÃO estão neste repositório.**
`modelos/face_landmarker.task` e `modelos/warp.onnx` ficam no
repositório original do Tony (`tonnyrox/Nvidia_Broadcast_XingLing`,
commit `3f1e7f4`, byte-idênticos aos arquivos do teste-02, md5
conferido) — e podem ser baixados pelos links da §5. O programa
não roda sem eles em `programa\modelos\` (o `verificar.bat`
avisa se faltar um deles).

**NÃO vai (não adicionar ao commit):**

- `programa/modelos/` (pesos — ver §5 para baixar)
- `.venv/` (ambiente instalado — cada PC cria o seu com o
  `instalar.bat`), `__pycache__/`, `contato-visual.log`
- `config.json` (configuração pessoal do PC)
- `dados/` (coleta/treino do modelo pessoal)
- Vídeos de teste (os 7 vídeos Pexels, 7,8 MB — não estão no
  repositório e não precisam estar; o teste é com a webcam, ver §7)
- `quadros*/` (PNGs antes/depois dos testes, ~800 MB — ficam no
  servidor; os números estão nos JSONs e relatórios em `testes/`)
- `.venv-v12-exp/`, `.scratch-v12/debs/` (venv e pacotes .deb do
  experimento full-range da v1.2 — não vão ao GitHub; os dumps
  JSON do experimento vão em `testes/experimentos-v12/`)
- Qualquer `.exe`, qualquer peso novo, qualquer arquivo do
  AICONTACT ou do NVIDIA Broadcast (o instalador e o zip
  extraído não entram; só os relatórios da inspeção)


## 7. Como testar

1. **Verificação:** `verificar.bat` — tem que dar "tudo certo"
   (ver §3).
2. **Teste ao vivo (E7):** é o único item que fecha v0.4 até
   v1.2 e só o Tony executa no PC dele. Roteiro completo em
   `teste-ao-vivo\ROTEIRO_E7.md` (`medir_e7.py` + `rodar_e7.bat`):
   2 fases de 60 s × 3 repetições, webcam real, OBS Virtual
   Camera, luz normal + trecho com luz fraca, e o teste na
   reunião ("você está me vendo olhar para a câmera?"). As
   perguntas que o E7 decide: p90 fim a fim com a janela única
   no Xeon fica dentro dos 33 ms? O que domina os quadros de
   detecção? 1280×720 aguenta? A gravação 1920 pesa ao vivo?
   A outra pessoa vê o contato?
3. **Se o E7 estourar o p90:** ver `teste-ao-vivo\ROTEIRO_E7.md`
   §3 (contingência: prévia 480 px a 15 fps, nunca voltar para
   duas janelas).

## 8. Pontos a decidir (registrados, sem subir nada por conta própria)

- **(a) Caminho exato do `warp.onnx` dentro do repositório
  Icontact:** não foi verificado aqui (a consulta à API do
  GitHub foi recusada em 2026-12-05). O arquivo que usamos está no repositório original (`tonnyrox/Nvidia_Broadcast_XingLing/projeto-contato-visual/modelos/warp.onnx`) — se um dia
  precisar ser baixado de novo do zero, confirmar o caminho
  dentro de https://github.com/berkayozdemr/icontact antes.
  Nada a subir por conta disso.
- **(b) Modelos no repositório para o Tony baixar:** NÃO ESTÃO
  neste repositório (não subimos pesos, regra A9) — o Tony baixa
  cada um pelos links da §5. No repositório original eles já
  estavam (desde o commit `3f1e7f4`, ver §6). Nenhuma decisão
  pendente de upload de pesos.
- **(c) `verificar.py`:** estava faltando em
  `programa/` (na pasta de trabalho teste-02, o `verificar.bat` chamava um arquivo
  inexistente ali). Copiado do projeto original e testado com a
  v1.2 em 2026-12-05 — só falhou a webcam, que não existe neste
  servidor (ver §3). Incluído no pacote para subir.
- **(d) Licença do Icontact:** o `ORIGEM.txt` registra "MIT ou
  Apache-2.0"; o repositório traz os dois textos
  (`licencas\Icontact-MIT.txt` e `licencas\Apache-2.0.txt`).
  Manter os dois arquivos no pacote.

## 9. Se algo der errado

| Sintoma | O que fazer |
|---|---|
| `instalar.bat`: "Python 3.12 de 64 bits nao encontrado" | Instalar o Python 3.12 64 bits (§1) e marcar "Add Python to PATH" |
| `pip check` com conflito (scipy/numpy) | Não baixar o numpy sem testar — rodar o `verificar.bat` e copiar a saída exata |
| `verificar.bat`: "Falta modelos/face_landmarker.task" | Baixar pelo link oficial (§5) e colocar em `programa\modelos\` |
| Webcam não aparece | Fechar outro programa usando a câmera; testar os índices 0–2 na seção Câmera da janela |
| Câmera virtual não aparece no Zoom/Meet/Teams | Instalar o OBS Studio (§1); sair do app de reunião de verdade e abrir de novo; no Teams, a câmera virtual precisa do OBS instalado |
| Programa lento (acima de 33 ms) | O `pular` automático já ajusta sozinho; se o E7 estourar, ver a contingência (§2 e ROTEIRO_E7.md §3) |
| `contato-visual.log` com erro | O arquivo fica ao lado do programa; copiar as últimas linhas para análise |

---
*Contato Visual v1.2 (R-C9) — instalação e replicação. Regras do
projeto em `inspecao-nvidia-broadcast\REGRAS.md`. Inspeção do AICONTACT (base) em
`inspecao-aicontact\INSPECAO_AICONTACT_RODADA_A*.md`. Teste ao vivo em
`teste-ao-vivo\ROTEIRO_E7.md`.*
