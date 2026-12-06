# ROTEIRO E7 — teste ao vivo no PC do Tony (o único item que fecha v0.4 até v1.0)

- **O que é:** o primeiro teste do programa com webcam de verdade, no PC do Tony (Xeon E5-2630 v3, 16 GB, RX 580, Windows 10/11). Tudo até aqui foi medido em vídeos gravados neste servidor; só o teste ao vivo prova o que acontece com a câmera real, a luz real e a reunião real.
- **O que NÃO é:** não é teste do NVIDIA Broadcast nem do AICONTACT (regra A16 — sem equipamento/GPU aqui; e o teste deles exigiria a assinatura PayPal, que o Silvio não vai fazer). É o teste do NOSSO programa.
- **Quando:** depois da v1.1 pronta. **Não trocar a câmera virtual no mesmo passo do teste** (a v1.1 mantém OBS + pyvirtualcam; a câmera própria vem depois — ver §4).

## 0. Antes de começar (preparação)

1. **Copiar o repositório para o PC do Tony** (ex.: `C:\ContatoVisual`), com o `.venv` do projeto junto (o mesmo `.venv` pinado: Python 3.12.3, mediapipe 0.10.32, pyvirtualcam 0.15.0 — ver `../docs/EQUIVALENCIA_AMBIENTE.md`). O programa não precisa instalar nada além disso + a câmera virtual.
2. **Câmera virtual:** instalar o **OBS Studio** (só para ter a "OBS Virtual Camera") — ou, se a câmera própria já estiver validada, ela. Sem câmera virtual instalada, o programa roda só com a prévia (e avisa).
3. **Webcam USB** conectada e livre (fechar outros apps que usam a câmera).
4. **Luz:** fazer o teste na luz normal de uso (de dia, luz da sala). Se der, repetir um trecho com luz mais fraca — o programa tem o aviso de pouca luz e o claro automático, e a gente quer ver se eles se comportam.

## 1. O teste (passo a passo)

1. Duplo clique em `teste-ao-vivo\rodar_e7.bat` (ou no terminal: `rodar_e7.bat 60`).
2. O script mede **60 s em duas fases**:
   - **Fase 1 — loop direto:** webcam → detector + correção, sem janela. Mede ms do detector, da correção e total, detecção % e corrigindo %.
   - **Fase 2 — programa completo:** o `contato_visual.py` de verdade, com a janela de controle aberta e a câmera virtual ligada. Mede o ms fim a fim (a prévia na tela). **Não mexer em nada durante a fase 2** — só olhar para a tela como numa chamada (olhar para a tela, não para a câmera, é o uso normal: o programa tem que trazer o olhar para a câmera).
3. Quando terminar, o script diz onde salvou o JSON: `teste-ao-vivo\resultados\e7_<data-hora>.json`.
4. **Repetir 3 vezes** (3 arquivos JSON) — a medição varia entre corridas; 3 repetições dão a média honesta.
5. **Teste na reunião (o que só o Tony pode fazer):** abrir o Zoom/Meet/Teams, escolher a câmera virtual ("OBS Virtual Camera" ou a nossa), entrar numa chamada com alguém e perguntar: **"você está me vendo olhar para a câmera?"** — essa é a pergunta que importa. Anotar a resposta (sim/não/mais ou menos) e em qual modo estava (warp/overlay).

## 2. O que o teste tem que responder (as perguntas em aberto)

| # | Pergunta | Como o JSON responde | Meta |
|---|---|---|---|
| 1 | O p90 fim a fim com janela fica abaixo de 33 ms no Xeon dele? | Fase 2: `ms_fim_a_fim_regime_apos_30.p90_ms` | < 33 ms |
| 2 | O que domina os quadros de detecção — o detector ou a correção? | Fase 1: `ms_rosto.p90_ms` vs `ms_corr.p90_ms` | — (diagnóstico) |
| 3 | A detecção ao vivo é parecida com a dos vídeos? | Fase 1: `deteccao_pct` | perto dos 96–100% dos vídeos frontais |
| 4 | O overlay corrige ao vivo como nos vídeos? | Fase 1: `corrigindo_pct`, `desloc_rel` | corrigindo > 70% |
| 5 | A 1280×720 o programa aguenta? (opcional, 2ª rodada) | Rodar com `--largura 1280 --altura 720` na fase 2 | p90 < 33 ms |
| 6 | A gravação 1920 pesa ao vivo? (opcional, 2ª rodada) | Ligar `gravacao_1920` no config e repetir a fase 2 | p90 < 33 ms |
| 7 | A outra pessoa vê o contato? (a pergunta principal) | Resposta anotada na chamada | sim |

### 2.1 Decisão registrada — gravação 1920 por padrão (v1.2)

- **Regra: `gravacao_1920` fica `False` por padrão.** Não vira padrão agora.
- **Por quê (números da v1.1, `RELATORIO_TESTE11.md` §4, vídeo v04 nesta VM):** no loop manual, o p90 foi de 37,14 ms (640) para **72,79 ms** (1920); fim a fim com a janela única, o p90 foi de 52,88 ms (1920 desligado) para **77,62 ms** (1920 ligado). O custo não é só o resize (~5,6 ms): a thread do encoder FFmpeg a 1920×990 compete com o detector pela CPU — o p90 fim a fim sobe ~25 ms.
- **Quem decide é o E7:** a pergunta 6 mede o custo ao vivo no PC do Tony (2ª rodada, opcional). Só se o p90 da fase 2 com `gravacao_1920` ligado ficar abaixo de 33 ms é que a gravação 1920 vira padrão. Se estourar, continua desligada por padrão (e continua existindo como opção no config).
- **Como ligar para medir:** em `programa\config.json`, trocar `"gravacao_1920": false` para `true` e repetir a fase 2 (rodar o `rodar_e7.bat` de novo). Depois da medição, voltar para `false` se a decisão for manter desligada.

## 3. Contingência do p90 da janela única — se o E7 estourar 33 ms no PC do Tony

A pergunta 1 do E7 decide se o p90 acima de 33 ms é só contenção desta VM (1,5 CPU compartilhada + Xvfb) ou problema real. Se no PC do Tony o p90 da fase 2 também estourar 33 ms, NÃO se volta para duas janelas (ordem do Silvio — a interface tem que ser igual à dele). O caminho é aliviar a thread Tk: prévia menor e/ou atualização mais espaçada. As duas flags já existem na v1.2 (padrões: `"previa_largura": 640`, `"previa_intervalo_ms": 33`, ~30 fps).

### 3.1 Os números medidos na v1.2 nesta VM (v04, 300 quadros, janela única, p90 em regime)

| Variante (largura / intervalo) | p90 fim a fim | Economia vs. base |
|---|---|---|
| 640 / 33 ms (base, padrão) | 46,76 ms | — |
| 480 / 33 ms | 38,24 ms | ~8,5 ms |
| 640 / 66 ms (~15 fps) | 39,86 ms | ~7 ms |
| **480 / 66 ms** | **37,57 ms** | **~9 ms** |
| 320 / 66 ms | 36,84 ms | ~10 ms |

- **Nenhuma variante chega a 33 ms AQUI** — a economia é de ~7–10 ms. Nesta VM o gargalo é a contenção (a thread Tk compete com o detector por 1,5 CPU); no PC do Tony (Xeon de 6 núcleos / 12 threads + render nativo do Windows, sem Xvfb) a mesma economia pode ser suficiente para cruzar os 33 ms. É o E7 que vai dizer.
- Arquivos das medições: `testes/resultados_janela_v12_*.json` (base, 480/33, 640/66, 480/66, 320/66).

### 3.2 Regra de decisão (nesta ordem)

1. **Primeiro tentar 480/66** (prévia de 480 px de largura, atualizada a ~15 fps): é a combinação que mais economiza sem deixar a prévia minúscula.
2. **Se ainda estourar, tentar 320/66** (prévia de 320 px, ~15 fps).
3. **NUNCA voltar para duas janelas.** O modo `--duas-janelas` existe só como fallback se a janela única não abrir (é a rede de segurança do `medir_e7.py` e do programa) — não é uma opção de desempenho.

### 3.3 Como ligar e desligar

**Atenção:** o `medir_e7.py` (fase 2) não repassa flags de prévia — ele só lê o `config.json`. Por isso, para medir a contingência no E7, a mudança é **no `config.json`**, não na linha de comando:

1. Abrir `programa\config.json` (na mesma pasta do `contato_visual.py`) e trocar:
   ```json
   "previa_largura": 480,
   "previa_intervalo_ms": 66
   ```
2. Rodar o E7 de novo (`rodar_e7.bat`) e anotar o novo p90 da fase 2 (`ms_fim_a_fim_regime_apos_30.p90_ms` no JSON).
3. Se for o caso, repetir com `"previa_largura": 320` (mantendo 66 ms).
4. **Para desligar (voltar ao padrão):** voltar os dois valores para `"previa_largura": 640` e `"previa_intervalo_ms": 33` no mesmo arquivo.

**Fora do E7** (rodando o programa direto, sem o `medir_e7.py`), a mesma coisa vale por linha de comando, sem editar o arquivo:
```
python contato_visual.py --previa-largura 480 --previa-intervalo-ms 66
```
E para voltar ao padrão: `--previa-largura 640 --previa-intervalo-ms 33` (ou simplesmente não passar as flags — o padrão já é 640/33).

**O que mandar de volta junto com o JSON:** qual variante foi usada (480/66 ou 320/66) e o p90 medido com ela — sem isso não dá para saber se a contingência resolveu.

## 4. Depois do E7: instalar a nossa câmera virtual

**SÓ DEPOIS do E7 — não trocar a câmera no mesmo passo do primeiro teste ao vivo.** O E7 roda com o OBS Virtual Camera (o que a v1.1 usa). Só depois que o E7 estiver medido e os JSONs mandados é que entra a nossa câmera — senão, se alguma coisa der errado, não dá para saber se o problema é o teste ao vivo ou a câmera nova. Detalhes do pacote em `../camera-virtual/README.md`.

### 4.1 O que é

Um filtro DirectShow (DLL COM em modo usuário, sem driver de kernel) — o UnityCapture, compilado por nós com CLSID e nome próprios: **"Contato Visual Virtual Camera"**. Licença **MIT** (cabeçalho dos fontes; não há arquivo LICENSE na raiz do repositório original). O programa Python continua usando `pyvirtualcam` — só muda o backend instalado (`unitycapture` em vez de `obs`). Nada de pagamento: sem trial, sem conta, sem assinatura.

### 4.2 Passo a passo

**Passo 1 — Compilar (`build.bat`)**

1. Instalar o **Visual Studio 2022** (Community basta) com a carga **"Desenvolvimento para desktop com C++"** + **Windows 10 SDK**.
2. Baixar o UnityCapture no commit verificado:
   ```
   git clone https://github.com/schellingb/UnityCapture.git
   cd UnityCapture
   git checkout 3ed54c325e0ad71afcf4f246c07e5e17b3d7f2d2
   ```
3. Aplicar o patch (`camera-virtual\PATCH_CONTATO_VISUAL.md`): trocar os 4 GUIDs e o `CaptureSourceName` em `Source\UnityCaptureFilter.cpp` (os nossos CLSIDs e o nome "Contato Visual Virtual Camera" — ver `camera-virtual\README.md` §2).
4. Copiar o `build.bat` da pasta `camera-virtual\` para a pasta do UnityCapture clonado e rodar — ele compila **Release x64 e Release Win32** (MSBuild do VS 2022, toolset v143). Saídas:
   - `Source\Build\Release-UnityCaptureFilter64\UnityCaptureFilter64.dll`
   - `Source\Build\Release-UnityCaptureFilter32\UnityCaptureFilter32.dll`
5. Renomear as cópias de distribuição para `ContatoVisualCam64.dll` e `ContatoVisualCam32.dll` (só o nome do arquivo; o conteúdo continua o mesmo).
6. **Se a build falhar:** abrir o `.sln` no Visual Studio e deixar ele retargetar, ou instalar o toolset v141 ("MSVC v141 - VS 2017 C++ x64/x86 build tools").

**Passo 2 — Instalar (`instalar.bat`, como administrador)**

1. Colocar `ContatoVisualCam64.dll` (e `ContatoVisualCam32.dll`, se houver) na mesma pasta do `instalar.bat` (a pasta `camera-virtual\`).
2. Rodar `instalar.bat` **como administrador** (ele pede a elevação UAC sozinho; sem admin, o registro falha).
3. O script copia as DLLs para **`C:\Program Files\ContatoVisual\`** (local estável, legível por todos os usuários — não deixar em pasta de usuário nem temporária, porque o filtro é carregado por outros processos) e registra cada uma com `regsvr32`.
4. Sem a DLL 32 bits, só os apps 64 bits veem a câmera (Zoom/Teams/Chrome atuais são 64 bits — é o caso normal).
5. **Depois de instalar, reiniciar o Zoom/Teams/Meet** — eles só enumeram as câmeras ao abrir. Fechar a janela não basta: sair de verdade (botão direito no ícone da bandeja → Sair) e abrir o app de novo.
6. O programa em si, depois de instalado, **roda sem admin**.

**Passo 3 — Validar (`validar_camera.py`, 60 quadros)**

1. No terminal, com o `.venv` do projeto:
   ```
   .venv\Scripts\python.exe camera-virtual\validar_camera.py
   ```
2. O script lista os backends do pyvirtualcam (esperado: `obs` e `unitycapture`), abre a nossa câmera pelo nome com backend `unitycapture` e envia **60 quadros** de gradiente animado. Se imprimir `OK: 60 quadros enviados`, a câmera existe e aceita quadros.
3. Se falhar com "device not found": a câmera não está instalada — rodar o `instalar.bat` como admin e tentar de novo. Se o backend `unitycapture` não existir na lista, o pyvirtualcam não é o 0.15.0 ou não está no Windows.
4. Prova final no Zoom/Teams/Meet: a câmera **"Contato Visual Virtual Camera"** aparece na lista; selecionar e confirmar que o quadro com efeito aparece.

**Passo 4 — Trocar o backend no programa**

Na janela de controle, seção **"Câmera virtual"**: backend `unitycapture` e nome `Contato Visual Virtual Camera` (ou deixar o nome vazio — o backend usa o primeiro dispositivo `unitycapture` que encontrar). A troca reabre a câmera sem reiniciar o programa.

Ou no `programa\config.json`:
```json
"camera_virtual_backend": "unitycapture",
"camera_virtual_nome": "Contato Visual Virtual Camera"
```
Ou por linha de comando: `--backend-camera unitycapture` (vale sobre o config).

**Limitação conhecida (a mesma do OBS):** o app Câmera do Windows, Configurações e apps UWP/Store NÃO veem câmeras DirectShow — só Zoom/Teams/Discord/OBS/Chrome e apps que enumeram DirectShow. Isso é esperado, não é defeito.

### 4.3 Como voltar para o OBS se der errado

1. Na janela de controle, seção "Câmera virtual": trocar o backend de volta para `obs` (ou `auto`, que é o padrão da v1.1) — ou no `config.json`, `"camera_virtual_backend": "auto"`.
2. Se quiser remover a nossa câmera do sistema: rodar `desinstalar.bat` **como administrador** (ele faz `regsvr32 /u` e apaga os arquivos de `C:\Program Files\ContatoVisual\`). Sem isso, sobra uma câmera "fantasma" na lista do Zoom.
3. Depois de desinstalar, confirmar que a "Contato Visual Virtual Camera" sumiu da lista do Zoom/Teams (reiniciar o app, como no passo 2.5) e que a "OBS Virtual Camera" continua lá.
4. Anotar o que deu errado e mandar junto com os JSONs — o dado do problema vale tanto quanto o do sucesso.

### 4.4 O que medir depois da troca

- Repetir o E7 (ou pelo menos a fase 2) com a nossa câmera e comparar o p90 fim a fim com o p90 medido com o OBS Virtual Camera — é a pergunta que falta para a câmera própria virar padrão.
- Mandar de volta: o JSON da repetição + se a câmera apareceu no Zoom e o quadro com efeito chegou.

## 5. O que mandar de volta

1. Os 3 arquivos `e7_*.json` de `teste-ao-vivo\resultados\`.
2. A resposta da pergunta 7 (a outra pessoa viu o contato? em qual modo?).
3. Qualquer coisa estranha que apareceu na tela (olho torto, piscada, travada, aviso de pouca luz, câmera que não apareceu no Zoom).
4. Se a contingência da §3 foi usada: qual variante (480/66 ou 320/66) e o p90 medido com ela. Se a câmera própria foi instalada (§4): o JSON da repetição com ela.

Com isso a gente fecha a v1.0/v1.1 (o E7 é o único item que faltava) e decide a v1.2 — incluindo se a câmera virtual própria entra (§4) e se a gravação 1920 vira padrão (§2.1). Se o p90 estourar, a contingência da §3 diz o que tentar antes de qualquer outra coisa — nunca voltar para duas janelas.

## 6. Se algo der errado

| Sintoma | O que fazer |
|---|---|
| "webcam 0 nao abriu" | Trocar o índice: `rodar_e7.bat` usa a câmera 0; rodar `medir_e7.py --camera 1` (ou 2) para testar os outros índices |
| "camera virtual indisponivel" | Instalar o OBS Studio (ou a nossa câmera, `../camera-virtual/instalar.bat` como admin — ver §4) e rodar de novo; o teste continua valendo só com a prévia, mas a pergunta 7 precisa da câmera virtual |
| A prévia trava / ms muito alto | Anotar o número e mandar o JSON mesmo assim — o dado do problema vale tanto quanto o do sucesso. Se o p90 da fase 2 estourar 33 ms, aplicar a contingência da §3 (primeiro 480/66, depois 320/66) e repetir o E7 |
| O programa fecha sozinho | Copiar o `contato-visual.log` da pasta `programa/` e mandar junto |
