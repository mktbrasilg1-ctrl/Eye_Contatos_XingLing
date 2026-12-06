# BURACOS_V12.md — Verificação end-to-end do Contato Visual v1.2

Frente V da rodada de qualidade v1.3 (ordem do Silvio, 2026-12-05 ~14:51:
"o programa tem um monte de buraco e um monte de coisa não funciona").
**Só encontra e documenta — nenhum código foi corrigido nesta frente.**

## §0 Como foi testado

- Programa: `programa/contato_visual.py` (VERSAO = "1.2", 3081 linhas) +
  `programa/janela_controle.py`, rodado **de verdade** (a função `main()`),
  com a **janela única aberta**, sob Xvfb.
- Ambiente obrigatório: `.venv` pinado
  `~/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/.venv/bin/python`
  (Python 3.12.3, mediapipe 0.10.32, cv2 5.1.0, pyvirtualcam 0.15.0).
- Vídeos: `teste_video/videos/` v01–v07 (960×540), fonte `--video`
  (modo arquivo), `--sem-virtual` salvo onde indicado.
- Driver: `testar_v13_buracos.py` (novo, nesta pasta) — dirige a janela
  pelas `tk` vars/botões (o mesmo que o usuário faz), injeta teclas pela
  janela e grava cada passo em JSON + PNG. Comandos exatos:
  `xvfb-run -a -s "-screen 0 1280x1024x24" <venv>/bin/python testar_v13_buracos.py --cenario <nome>`
  com `--cenario` em: `controles`, `teclas`, `tecla_rq`, `checkboxes`,
  `contagem`, `sete --video <v0X_*.mp4>`, `sem_virtual`, `backend_obs`,
  `sem_webcam`, `duas_janelas`, `baixa_res` (+ Esc avulso em `/tmp/v13_esc.py`).
- Resultados: `indicadores/resultados_v13_*.json` (16 arquivos) +
  `quadros_v13/` (74 PNGs: prévia entregue à janela + captura da tela
  inteira via PIL.ImageGrab, que funciona sob Xvfb).
- **Detalhe do método (teclas):** sob Xvfb não há gerenciador de janelas
  para dar foco, e sem foco o `<Key>` gerado não dispara o bind
  (verificado isoladamente em `/tmp/test_tecla2.py`: sem foco nada,
  com `focus_force()` dispara). O driver faz `focus_force()` antes de
  cada tecla. O programa também não chama `focus_force()` ao abrir:
  sem clicar na janela, a primeira tecla se perde (ele mesmo avisa
  "clique na janela antes"). Na primeira rodada (`controles`) as 17
  teclas foram enviadas sem foco e **nenhuma** chegou — esse erro foi
  do driver, não do programa; a rodada `teclas` refez todas com foco.

## §1 Resumo

| | quantidade |
|---|---|
| Controles da janela testados | ~30 (checkboxes, rádios, sliders, menus, spins, botões, rótulos) |
| Teclas de atalho testadas | 22 (G V I D X N E T B A H O L M C K S + − R Q Esc) |
| Vídeos × modos com a janela aberta | 7 × 3 = 21 segmentos (~120 quadros cada) |
| Cenários executados | 11 + 1 avulso (Esc) |
| **Buracos QUEBRA** | **2** (B1, B2) |
| **Buracos DEGRADA** | **4** (B3–B6) |
| **Buracos COSMÉTICO** | **8** (B7–B13, B18) |
| **NÃO TESTÁVEL AQUI** | **4** (B14–B17) |
| **Total B1–B18** | **18** |

Os 5 piores, em ordem: **B1** (modo `--duas-janelas` trava o programa
inteiro), **B2** (quase todas as teclas de atalho não funcionam com a
janela única aberta — o modo padrão), **B3** (a contagem 5:00 salta
segundos inteiros quando o contato é desligado e religado), **B5**
(troca de fonte que falha tenta reabrir a câmera a cada quadro e deixa
a janela mentindo sobre a fonte), **B4** (p90 com a janela aberta acima
de 33 ms em 4 de 7 vídeos).

## §2 Números — 7 vídeos × 3 modos, com a janela única aberta

Janela aberta, `--video`, `--sem-virtual`, `--pular 1`, ~120 quadros por
modo (segmento curto). `corr%` = quadros com `forca_atual` média > 0,05
entre os quadros com rosto (mesma definição do harness). `p90` = p90 dos
intervalos entre prévias entregues à janela (fim a fim, regime).
Base = `RELATORIO_TESTE12.md` §5 (harness, 300 quadros amostrados).

| Vídeo | det | warp corr / base | geometric corr | overlay corr / base | p90 ms (3 modos) |
|---|---|---|---|---|---|
| v01 | 0% | 0% / 0% | 0% | 0% / 0% | 20–22 |
| v02 | 100% | 100% / 100% | 100% | 100% / 67,3% † | 37–46 |
| v03 | 31–46% | 0% / 0% | 0% | 0% / 0% | 21–26 |
| v04 | 100% | 100% / 95,3% | 86,7% | 100% / 82,3% † | 37–44 |
| v05 | 87–100% | 100% / 90,6% | 88,3% | 100% / 67,2% † | 32–44 |
| v06 | 100% | 65,3% / 86,7% ‡ | 100% | 100% / 54,0% † | 38–43 |
| v07 | 87–100% | 0% / 0% | 0% | 7,7% / 0% ‡ | 25–42 |

† O `overlay corr` 100% aqui é artefato da janela curta: cada segmento
tem ~120 quadros (~2–4 s de parede) e o ciclo de temporização é 5–10 s
em contato / 3–5 s em pausa — a fase de pausa não foi amostrada. A
temporização em si foi verificada à parte (controles: tempos fixos
2,0/1,0 s → 4 trocas em 8 s). Os números do harness (300 quadros,
vários ciclos) continuam valendo para o overlay.

‡ Diferenças de fatia, não de código: v06 warp 65,3% (força média 0,43)
numa fatia de ~120 quadros escuros (luz 0,205) contra 86,7% no harness
(300 quadros no vídeo inteiro); v07 overlay 7,7% (força média 0,03) é
o desenho em perfil (`overlay_perfil`), que o harness mediu 0% na
amostra dele. Nada disso foi classificado como buraco.

Outros números medidos: detecção v03 31–46% (base 37,3%), v07 87–100%
(base 65,7% — cobertura com reuso, ver RELATORIO_TESTE12 §1). Contorno
do rosto desenhado em todos os vídeos com rosto (contador sobe a cada
quadro). Plano B: v03 +188, v07 +539 (acumulado, por olho). Loop no fim
do vídeo confirmado em v02 e v04 (posição volta a 0, 1 volta detectada
em cada); nos vídeos mais longos a corrida acabou antes do fim (mesmo
código `ler_fonte`, verificado em v02/v04).

## §3 Buracos

### B1 — QUEBRA — `--duas-janelas` trava o programa (deadlock do detector)

- **Controle afetado:** modo antigo (duas janelas: prévia OpenCV + painel Tk).
- **Evidência:** corrida direta, sem remendo nenhum:
  `timeout -s ABRT 30 xvfb-run -a ... python -X faulthandler contato_visual.py --video .../v04_telefone_tela.mp4 --sem-virtual --duas-janelas`
  → `exit=124` (o `timeout` matou; o programa nunca saiu sozinho). O
  `faulthandler` mostra a thread principal parada em
  `contato_visual.py:2807 main` → `:622 Rosto.achar` →
  `face_landmarker.detect_for_video` → `concurrent/futures/_base.py:451 result`
  (espera um futuro que nunca completa), CPU ~0% em 4 min. O log para
  nos 2 primeiros "pouca luz" (só os 5 s iniciais) e silencia.
  A mesma corrida no cenário `duas_janelas` do driver: `exit=124` idem.
- **Controle (prova de que é a combinação Tk + OpenCV):** o mesmo comando
  com o módulo `janela_controle` trocado por um falso que levanta
  `RuntimeError` (igual a `testar_janela.py`, modo A — sem janela Tk):
  `OK apos 6.2 s | imshow: 200 | waitKey: 200`, saída limpa com Q.
  Ou seja: sem a janela Tk o modo antigo funciona; com a janela Tk real
  + a prévia OpenCV juntas, o `detect_for_video` nunca retorna.
- **Comportamento esperado:** o modo antigo rodar como nas v0.6–v1.0
  (duas janelas vivas, Q sai). **Caveat:** observado sob Xvfb/Linux;
  falta confirmar no Windows (E7) se é só daqui ou se trava lá também.
  O modo padrão (janela única) **não** trava — lá não há `imshow`/`waitKey`
  na thread principal.

### B2 — QUEBRA — teclas de atalho revertidas pela janela no modo padrão

- **Controles afetados:** G V I D X N T B A H O + − (todas as que escrevem
  um `cfg` que a janela também possui). Modo: qualquer (v04, warp).
- **Mecanismo (lido no código + confirmado na corrida):** `aplicar_ui`
  roda a cada quadro e copia o desejo da janela por cima do `cfg`
  (`if cfg.get(chave) != desejo[chave]: cfg[chave] = desejo[chave]`),
  e devolve `ligado` a partir do desejo — a tecla muda o `cfg`/local,
  e no quadro seguinte a janela desfaz. A tecla **imprime** a confirmação
  e (nos `cfg`) até salva no `config.json`, mas o efeito dura 1 quadro.
- **Evidência** (`indicadores/resultados_v13_teclas.json`, rodada `teclas`,
  1 tecla por vez, snap 6 quadros depois):

  | Tecla | O que imprimiu | Efeito duradouro |
  |---|---|---|
  | G | (nada) | **não desliga** — estado segue "corrigindo 70%", desejo `ligado` segue True |
  | V | `modo trocado para geometric` | corretor volta a `warp` (desejo `modo` segue warp) |
  | I | `Cor da iris: verde (lente 2)` | `cfg` volta a `marrom` no passo seguinte |
  | D | `Tela dividida: ligada` | `cfg` volta a False no passo seguinte |
  | X | `Tela dividida: ligada` (2ª vez — liga de novo, porque a 1ª foi revertida) | idem |
  | N | `Contorno do rosto: desligado` | `cfg` volta a True no passo seguinte |
  | T | `Temporizar contato: ligado` | revertido para o desejo (False após o E) |
  | B / A | `Brilho automatico: desligado` | `cfg` volta a True no passo seguinte |
  | H | `Protecao do reflexo: desligada` | revertido (o `brilho_auto` do passo anterior volta a True junto) |
  | O | `Guarda de oclusao: desligada` | `cfg` volta a True no passo seguinte |
  | + / − | (nada) | força volta a 0,7 (desejo do slider) |
  | C / K / L / M / E / R / S / Q / Esc | — | **funcionam** (agem sobre o que a janela não possui, ou passam pela janela: C calibra, K apaga, L troca o perfil e fica, M alterna `usar_redesenho`, E cicla Semi→Full, R grava/para, Q/Esc saem em 0,05 s) |

- **Comportamento esperado:** o que a tecla imprime é o que fica — como
  acontece sem a janela (`--duas-janelas` sem painel, onde não há
  `aplicar_ui` para desfazer). O usuário que usa o teclado no modo
  padrão hoje é enganado pela confirmação impressa.
- **Quadro:** `quadros_v13/teclas-inicio_previa.png` (estado antes das teclas).

### B3 — DEGRADA — contagem 5:00 salta segundos inteiros ao religar o contato

- **Controle afetado:** contagem regressiva 5:00 (visor + corte).
- **Evidência** (rodada `teclas`, v04, warp): contagem 299,019 →
  contato desligado pelo checkbox, 5 s de parede → 299,011 (congelada,
  correto: `corrigir()` não é chamado com o contato off) → contato
  religado → **293,910: salto de 5,11 s num único quadro**.
  Na rodada `controles` o mesmo mecanismo produziu um salto de ~90 s
  (o driver esperou 90 s por quadros enquanto o contato estava off —
  a espera foi artefato do driver, mas o salto é do programa).
  Causa: `corrigir()` faz `dt = tempo - self.tempo` sem limite; o
  primeiro quadro após qualquer intervalo sem `corrigir()` absorve o
  intervalo inteiro em `tempo_total` — e junto saltam `tempo_estado`
  (temporização troca de estado na hora) e a respiração da pupila
  (o `while tempo_pupila >= 0,1` gira ~50× por segundo de intervalo).
- **Comportamento esperado:** a contagem anda em tempo real — desligar
  o contato pausa o visor (como hoje) e religar continua de onde parou,
  sem pular. `dt` com teto (ex.: 1/30 s).

### B4 — DEGRADA — p90 com a janela única acima de 33 ms em 4 de 7 vídeos

- **Controle afetado:** estado ms/quadro (a meta < 33 ms/quadro do projeto).
- **Evidência** (rodada `sete`, §2): p90 fim a fim com a janela aberta:
  v02 37–46 ms, v04 37–44 ms, v05 32–44 ms, v06 38–43 ms
  (v01 20–22, v03 21–26, v07 25–42). Mesmo quadro da v1.2
  (`RELATORIO_TESTE12.md` §2: base 640/33 com p90 46,76 ms).
  A contingência (`previa_largura`/`previa_intervalo_ms`) existe e
  economiza ~7–10 ms, mas vem desligada por padrão.
- **Comportamento esperado:** < 33 ms com a janela aberta, ou a
  contingência ligada por padrão quando o p90 estoura. O E7 decide no
  PC do Tony se o p90 de lá é o daqui — aqui, não cumpre a meta.

### B5 — DEGRADA — troca de fonte que falha tenta reabrir a câmera a cada quadro (e a janela mente sobre a fonte)

- **Controles afetados:** Fonte de vídeo (rádio Webcam/Arquivo) + rótulo "Câmera atual / fonte".
- **Evidência** (rodada `controles`, v04→v02→webcam): ao pôr a fonte em
  `webcam` (sem webcam aqui), o log registra 12× em ~12 quadros:
  `WARNING camera 1 nao abriu (Nao consegui abrir a camera 1. ...)` +
  `WARNING nao consegui trocar a fonte (webcam); mantive a atual`.
  O desejo fica em `webcam`, então o loop tenta `abrir_fonte()` **a
  cada quadro** (cada tentativa abre a câmera 2× — com e sem MJPG —
  com o erro inteiro do OpenCV). Enquanto isso o rótulo mostra
  `Câmera atual: 1 | fonte: webcam` e o rádio fica em "Webcam",
  mas a prévia continua mostrando o arquivo — a janela diz uma fonte,
  o programa usa outra.
- **Comportamento esperado:** uma tentativa + aviso, e a janela volta
  a mostrar a fonte real (arquivo); sem retry a cada quadro.

### B6 — DEGRADA — botão Câmera 1 em modo arquivo reinicia o vídeo do começo

- **Controle afetado:** botões Câmera 0–3.
- **Evidência** (rodada `controles`): ao clicar em `Câmera 1` com a
  fonte em arquivo, o log registra `fonte trocada: arquivo (camera 1)`
  — o programa reabre o arquivo do quadro 0 (a troca de câmera reabre
  a fonte mesmo quando a fonte é arquivo e a câmera é irrelevante).
  O mesmo aconteceu na troca de arquivo v04→v02 (esperado lá).
- **Comportamento esperado:** em modo arquivo os botões de câmera não
  fazem nada (ou ficam desabilitados); a troca de câmera só reabre
  quando a fonte é webcam.

### B7 — COSMÉTICO — rótulos "real"/"efeito" da tela dividida cobertos pelo texto de estado

- **Controle afetado:** tela dividida.
- **Evidência:** `quadros_v13/06-dividida_previa.png` — a linha branca
  do meio existe (coluna x=320 branca em 97,5% das linhas) e a divisão
  funciona, mas os rótulos que `compor_previa` desenha em (8,22) e
  (328,22) somem: `main()` desenha as linhas de estado a partir de
  (8,22) por cima deles. Nenhum dos dois rótulos aparece na captura.
- **Comportamento esperado:** "real" | "efeito" visíveis, como na tela
  dividida dele (deslocar os rótulos ou as linhas de estado).

### B8 — COSMÉTICO — menu de perfil em branco na abertura (não mostra o perfil ativo)

- **Controle afetado:** Perfil de alcance (OptionMenu).
- **Evidência:** `janela_controle.py` (`_secao_contato`) inicializa
  `self._var_perfil = tk.StringVar(value="")`; em todos os snaps
  (`resultados_v13_sem_virtual.json`, `backend_obs`, `controles`
  "inicio") `rotulos.perfil_var == ""`, embora o perfil ativo seja
  `nvidia-20-30` (cfg). O usuário não vê qual perfil está valendo até
  escolher um.
- **Comportamento esperado:** o menu abrir mostrando o perfil ativo.

### B9 — COSMÉTICO — aviso "centralize o rosto" ligado em ~100% dos quadros de 5/7 vídeos

- **Controle afetado:** mensagem de centro.
- **Evidência** (rodada `sete`): distância média do landmark 195 ao
  centro vs limite 60 px — v02 96–112 px, v04 126–142 px, v05 73–77 px,
  v07 102–127 px → `fora_centro_pct = 100%` nesses vídeos; v06 11–26 px
  → 0% (correto, é o vídeo centrado); v03 misto (27,5–100%).
  O aviso aparece na linha de estado de praticamente todos os quadros
  (ver qualquer `quadros_v13/*_previa.png`).
- **Comportamento esperado:** o aviso significar "rosto fora do centro"
  — com o limite atual ele fica permanentemente ligado (fadiga de
  aviso). Caveat: os vídeos de teste são enquadrados fora do centro;
  o E7 deve conferir com um usuário enquadrado normalmente no PC do Tony.

### B10 — COSMÉTICO — "rosto pequeno: chegue mais perto da camera" em 100% do v05 enquanto o warp corrige 100%

- **Controle afetado:** proteção de distância (`olho_min_px` 18).
- **Evidência** (rodada `sete`, v05 warp): estado
  `rosto pequeno: chegue mais perto da camera` em 122/122 quadros,
  e ao mesmo tempo corrigindo 100%, força 0,70 (harness v1.2: 90,6%).
  O aviso dispara enquanto a correção funciona normalmente.
- **Comportamento esperado:** o aviso refletir um problema real (ou o
  limiar acompanhar onde a correção de fato degrada).

### B11 — COSMÉTICO — aviso de pouca luz dispara em vídeo normal (v04, luz 0,40–0,42)

- **Controle afetado:** aviso de pouca luz (`brilho_auto`).
- **Evidência:** `pouca luz no ambiente (lum 0.40); acenda mais luz`
  no log de **todas** as corridas em v04 (vídeo interno normal),
  v02 (0,43), v07 (0,31); o limiar é 0,5 e a luz média simples fica
  abaixo dele em cena interna comum. Só v06 (0,205) é escuridão de
  verdade. O aviso repete 1×/s nos 5 s iniciais.
- **Comportamento esperado:** o aviso distinguir cena escura (v06) de
  vídeo interno normal. O aviso continua sendo só aviso (não ajusta
  brilho — correto, igual ao dele).

### B12 — COSMÉTICO — tecla E cicla o estado durante a contagem mesmo com o botão desabilitado

- **Controle afetado:** botão "Estado do contato" + tecla E + checkboxes de contato.
- **Evidência** (rodada `teclas`): durante a contagem (visor 04:59→04:48)
  o botão fica `state=disabled`, mas a tecla E mudou o desejo
  `temporizar_contato` True→False (Semi→Full) e o rótulo do botão
  passou a "Estado do contato: Full (E)". Os checkboxes "Contato
  ligado" e "Temporizar contato" nunca são desabilitados — dá para
  mudar o estado por eles também.
- **Comportamento esperado:** se o estado não pode mudar durante a
  contagem, a trava vale para o botão, para o E e para os checkboxes —
  ou o botão não finge travar. (O dele esconde o botão; o nosso
  desabilita só o botão.)

### B13 — COSMÉTICO — mensagem da câmera virtual engana no Linux

- **Controle afetado:** câmera virtual (backend automático).
- **Evidência** (rodada `sem_virtual`, sem `--sem-virtual`):
  `AVISO: camera virtual indisponivel (backend automatico: 'v4l2loopback'
  backend: No v4l2 loopback device found at /dev/video[0-99]. Did you run
  'modprobe v4l2loopback'? ...). Instale o OBS Studio e rode de novo.
  Por enquanto so a previa.`
  No Linux o OBS não cria `/dev/video*` — a correção é o
  `modprobe v4l2loopback`, que o próprio erro cita. A mensagem manda
  instalar o OBS à toa. (A mensagem do backend `obs` está certa:
  `backend 'obs' nao existe nesta plataforma (disponiveis: ['v4l2loopback'])`.)
- **Comportamento esperado:** orientação por plataforma. O fallback em
  si funciona (segue só com a prévia, sem travar).

### B14 — NÃO TESTÁVEL AQUI — troca de câmera 0–3 com webcam de verdade

- **Motivo:** não há webcam nesta máquina (`/dev/video0` não existe;
  `abrir_camera` falha para qualquer índice). Os botões só puderam ser
  testados em modo arquivo (B6) e na falha (B5).
- **O que o E7 no PC do Tony tem que verificar:** cada botão Câmera 0–3
  abre o dispositivo certo; se falhar, mantém a câmera atual e avisa
  **uma vez**; o rótulo "Câmera atual" acompanha a câmera real.

### B15 — NÃO TESTÁVEL AQUI — câmera virtual ao vivo (OBS/UnityCapture)

- **Motivo:** sem dispositivo `v4l2loopback` aqui; o `pyvirtualcam`
  levanta `RuntimeError` e o programa cai para "só a prévia"
  (verificado, B13). A troca de backend/nome pela janela também não
  pôde ser testada ao vivo (com `--sem-virtual` ela é silenciosamente
  ignorada — o código só reabre a virtual quando `not args.sem_virtual`).
- **O que o E7 tem que verificar (Windows + OBS):** o Zoom/Teams recebe
  os quadros com o efeito; trocar backend/nome na janela reabre a
  virtual sem travar; a câmera própria (UnityCapture) após instalada.

### B16 — NÃO TESTÁVEL AQUI — fechar a janela pelo X e o diálogo "Abrir arquivo de vídeo..."

- **Motivo:** sob Xvfb não há gerenciador de janelas (sem barra de
  título nem botão fechar); o botão "Sair (Q)" e as teclas Q/Esc foram
  testadas (saem em 0,05 s) e o X usa o mesmo `pedir("sair")`, mas o
  clique no X em si não foi feito. O diálogo de arquivo precisa de
  clique do usuário (a troca por Entry + rádio foi testada).
- **O que o E7 tem que verificar:** fechar pelo X encerra o programa
  sem travar; o diálogo abre o vídeo escolhido e troca a fonte.

### B17 — NÃO TESTÁVEL AQUI — tudo que precisa de webcam real / Windows / GPU (E7)

- **Motivo:** regra A16 — sem equipamento aqui. Inclui: latência e p90
  reais no Xeon do Tony, gravação 1920 por padrão, calibração com pessoa
  real olhando para a câmera, oclusão com mão/cabelo de verdade, olhar
  para baixo + expandir, piscadas, e a confirmação no Windows de B1
  (o travamento do `--duas-janelas` é Linux/Xvfb ou geral?).

### B18 — COSMÉTICO — tecla M (meu modelo) não dá nenhum retorno quando o modelo não existe

- **Controle afetado:** tecla M / "MEU modelo".
- **Evidência** (rodada `teclas`): `usar_redesenho` alternou True→False,
  mas `redesenho` é None (`modelos/meu_modelo.onnx` não existe), a linha
  da prévia continua "modelo base" e nada é impresso. O usuário aperta
  M e nada acontece, sem saber por quê.
- **Comportamento esperado:** avisar "meu modelo não encontrado"
  (ou a tecla não fazer nada visível só quando o arquivo existe).

## §4 O que funciona (não mexer sem motivo)

Verificado nesta frente, com evidência nos JSONs/PNGs:

- **Janela única abre e mostra o que deve:** splash 2,5 s, vídeo com
  contorno verde do rosto, linhas de estado (`corrigindo 70% [warp]`,
  `17 ms (rosto 11 + corrige 6)`, `forca 70%`, `alcance nvidia-20-30`,
  `modelo base`, `modo warp`, `SEM calibrar (C)`, `contagem 04:59`) —
  `quadros_v13/01-inicio_janela.png`.
- **Todos os controles da janela chegam ao `cfg`:** contato on/off
  (estado `DESLIGADO`), modos warp/geometric/overlay/desligado, cores
  real/marrom/verde/azul/cinza, brilhos I/P/E (linha de estado mostra
  `I1.5 P1.5 E0.5`), tela dividida (linha branca no meio, 96,7%),
  contorno (contador 318→318 com off, →350 com on em 30 quadros),
  força (slider 0,3), perfil (amplo→nvidia-20-30), temporização fixa
  (2,0/1,0 s → 4 trocas em 8 s) e aleatória (desabilita os spins),
  centro/expandir/aviso-de-luz/reflexo/oclusão (checkboxes), resolução
  (`baixa` → `aviso_baixa_resolucao=True`), mostrar prévia
  ("prévia desligada").
- **Calibração:** botão e tecla C → `Calibrado e salvo.`
  (`[-5,01, -3,26]`, `centro_iris=[-0,058, -0,081]`); apagar (botão e K)
  zera (`calibrado=None`).
- **Gravação (botão e tecla R):** FFmpeg, final
  `2026-12-05-18-06-36-L8W9B.mp4` (2.439.795 bytes, h264 640×480 + aac,
  5,13 s, 120 quadros, 0 descartes) e `2026-12-05-18-11-07-YVK9R.mp4`
  (tecla R, 103 quadros, 0 descartes), nome no padrão
  `yyyy-MM-dd-HH-mm-ss-XXXXX`, intermediários apagados. (A duração maior
  que a parede é porque a fonte arquivo roda mais rápido que tempo real.)
- **Contagem 5:00 (teste acelerado, `contagem_segundos=8`):** visor
  00:07→00:00, corte aos 8,0 s (`contagem 5:00 zerou apos 8.0 s:
  contato desligado`), checkbox desliga, botão desabilitado durante e
  normal depois, religar funciona. O corte de 300 s em si não foi
  esperado em parede (mesmo código, mesmo comparador).
- **Fonte arquivo:** `--video` abre, loop no fim (v02/v04), troca
  v04→v02 sem reiniciar; sem webcam o programa sai limpo com
  `ERRO: Nao consegui abrir nenhuma fonte de video.`; sem câmera virtual
  segue só com a prévia.
- **Proteções aparecem no estado:** cabeça virada v07 (rolagem +41°,
  `sem correcao`), pouca luz (aviso), rosto pequeno (aviso), centro
  (aviso), contorno desenhado.
- **Teclas que funcionam:** C, K, L, M, E, R, S, Q, Esc (Q/Esc saem
  em 0,05 s).

## §5 Arquivos desta frente

- Este relatório: `indicadores/BURACOS_V12.md`.
- Driver: `testar_v13_buracos.py` (não corrige código — só instrumenta
  leitura: captura a instância da janela/corretor, registra cada
  `corrigir()` e cada prévia, dirige os controles).
- Evidência por cenário: `indicadores/resultados_v13_<cenario>.json`
  (16 arquivos: `controles`, `teclas`, `tecla_rq`, `checkboxes`,
  `contagem`, `sete_v01`…`sete_v07`, `sem_virtual`, `backend_obs`,
  `sem_webcam`, `duas_janelas` — este último **não existe**: a corrida
  foi morta pelo `timeout 300`, ver B1 — `baixa_res`).
- Quadros: `quadros_v13/` (74 PNGs, `*_previa.png` + `*_janela.png`).
- Gravações de teste: `~/Videos/ContatoVisual/Gravacoes/2026-12-05-18-06-36-L8W9B.mp4`
  e `...-18-11-07-YVK9R.mp4`.
- Estado da árvore após as corridas: `programa/config.json` **não
  existia antes** e foi removido ao fim (cada cenário começa com ele
  apagado); `programa/contato-visual.log` só ganhou linhas de log
  (comportamento normal do programa). Nada em `upload-organizado/`
  foi tocado. Nada foi enviado ao GitHub.

## §6 Ressalvas do método (ler antes de contestar um buraco)

1. **Teclas sem foco** na rodada `controles`: as 17 teclas não chegaram
   (falta de foco sob Xvfb, não defeito do programa). Todas foram
   refeitas com foco na rodada `teclas` — é dela que sai o B2.
2. **Contagem de 300 s não esperada em parede:** o corte foi verificado
   com `contagem_segundos=8` no config (mesmo código); o visor e o
   botão foram observados com os 300 s padrão.
3. **Números do overlay no §2** são de janelas curtas (~120 quadros):
   a temporização (5–10 s / 3–5 s) não cabe nelas — ver a nota †.
4. **B1** foi observado sob Xvfb/Linux; a confirmação no Windows é
   item do E7 (B17).
5. **A contagem "congelada" com o contato off** (B3) não é defeito em
   si — o defeito é o salto ao religar.
