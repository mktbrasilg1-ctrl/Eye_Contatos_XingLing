# PESQUISA — Câmera virtual própria no Windows (filtro DirectShow)

- **Projeto:** Contato Visual v1.2 — repositório mktbrasilg1-ctrl-Olhos_Contatos_IAs (programa de contato visual) (Python + OpenCV, CPU, Windows 10/11, PC sem GPU: Xeon E5-2630 v3, RX 580, webcam USB)
- **Data da pesquisa:** 2026-12-05
- **Status:** só pesquisa e documentação. **Nada foi implementado, instalado, baixado nem testado nesta pesquisa.**
- **Contexto:** o programa de referência inspecionado (AICONTACT) usa um filtro DirectShow próprio chamado "UnityCam" (`UnityCamService.dll`, internamente `UnityCaptureService.dll`, 60.416 B, exports `DllMain`, `DllCanUnloadNow`, `DllGetClassObject`, `DllRegisterServer`, `DllUnregisterServer`, formatos RGB 24/32/ARGB; registro pelo próprio app via `RegisterVirtualCamera.cs`; **não há `.msi`, `.exe` de setup nem driver `.sys`/`.inf` no pacote** — ver `INSPECAO_AICONTACT_RODADA_A1.md` §4, A23). O nosso programa hoje depende do OBS Virtual Camera via `pyvirtualcam` (`programa/requirements.txt` fixa `pyvirtualcam==0.15.0`; `contato_visual.py:1816-1824` abre `pyvirtualcam.Camera(..., fmt=PixelFormat.BGR)` e, sem OBS instalado, cai para "só a prévia").
- **Pergunta:** como ter a NOSSA própria câmera virtual no Windows, sem depender do OBS?

## 0. Resumo em 30 segundos

Uma câmera virtual no Windows **não precisa de driver de kernel**. No caminho DirectShow ela é uma **DLL COM em modo usuário** (filtro de origem) registrada no Registro do Windows; o consumidor (Zoom/Teams/Meet) carrega essa DLL dentro do próprio processo e o filtro lê os quadros de **memória compartilhada** escrita pelo nosso programa Python. O registro exige **admin, uma única vez** (escrita em `HKLM`). **Não precisa de assinatura de driver nem de modo de teste** — assinatura (de código, Authenticode) só ajuda contra SmartScreen/antivírus. O caminho moderno da Microsoft (`MFCreateVirtualCamera`) só existe no **Windows 11** e por isso não pode ser o único caminho enquanto o alvo inclui Windows 10.

---

## 1. As opções encontradas

### 1.1 OBS Virtual Camera — o que usamos hoje (referência de comparação)

- **O quê:** filtro DirectShow `VCamFilter` dentro do plugin `win-dshow` do OBS Studio (`plugins/win-dshow/virtualcam-module/virtualcam-filter.cpp/.hpp`). Embutido no OBS desde a versão 26.0 (Windows).
- **Como funciona:** o filtro cria um dispositivo de origem DirectShow; uma thread busca quadros de uma fila em memória compartilhada (`video_queue_t`, ring buffer compartilhado com a saída do OBS), escala se preciso e empurra as amostras para o consumidor. Se não há quadros (OBS parado), mostra uma imagem placeholder estática.
- **Licença:** OBS Studio é **GPLv2 (ou posterior)** — README do projeto: "distributed under the GNU General Public License v2 (or any later version)". Isso vale para o código do OBS, incluindo o `virtualcam-module`.
- **Como o nosso programa usa hoje:** `pyvirtualcam` (ver §3) escreve quadros na memória compartilhada do OBS Virtual Camera. O OBS em si nem precisa estar rodando — basta a câmera virtual instalada/registrada.
- **Limitações conhecidas:**
  - **Uma única instância:** "OBS provides a single camera instance only" — não dá para o Python enviar para a câmera virtual do OBS e ao mesmo tempo capturar essa mesma câmera dentro do OBS e reemitir.
  - **Nome fixo "OBS Virtual Camera"** — não é a nossa marca; o usuário precisa instalar o OBS Studio inteiro (~100 MB, compositor, encoders, plugins) só para ter a câmera.
  - **Dependência externa:** se o OBS muda o protocolo da memória compartilhada ou o usuário desinstala o OBS, o nosso programa perde a saída.
  - **Embutir/reusar o filtro do OBS:** é possível tecnicamente (o código é aberto), mas quem **redistribuir** o filtro do OBS — modificado ou não — precisa cumprir a GPLv2: distribuir o código-fonte correspondente (ou oferta escrita válida por 3 anos). Ou seja: embutir o filtro do OBS "contamina" a distribuição com GPL. Usar o OBS já instalado, como programa separado que se comunica por memória compartilhada, é outra situação (não há linkagem; cada programa continua com sua licença) — mas isso **não é aconselhamento jurídico**; confirmar antes de distribuir qualquer coisa.
- **Fonte:** DeepWiki sobre `obsproject/obs-studio` (seção Virtual Camera Implementation) — https://deepwiki.com/obsproject/obs-studio/4.2.2-window-and-monitor-capture ; licença GPLv2 — https://wiki.licenseware.io/wiki/obs-project-licensing/ ; PyPI `pyvirtualcam` — https://pypi.org/project/pyvirtualcam/0.11.1/

### 1.2 UnityCapture (schellingb) — o candidato principal

- **O quê:** filtro DirectShow para Windows que faz um aplicativo simular uma webcam. Baseado no UnityCam original de Yamen Saraiji (`mrayy/UnityCam`), com melhorias de desempenho. **É a mesma linhagem do "UnityCam" do AICONTACT** (o PDB do AICONTACT aponta para `D:\Development\GitRepos\UnityCam\...`, e o namespace do `UnityWebcam.dll` é `mray` — ver A2).
- **Licença:** **permissiva e dividida em duas partes** — o filtro `UnityCaptureFilter` é **MIT**; o plugin Unity `UnityCapturePlugin` é **zlib**. Nenhuma das duas exige abrir o código do nosso programa. (Confirmar o texto da LICENSE no repositório no momento de adotar.)
- **Como funciona:** DLL(s) de filtro (`UnityCaptureFilter32.dll` / `UnityCaptureFilter64.dll`) + IPC por memória compartilhada; o lado emissor empurra texturas/quadros (ARGB) e o filtro os apresenta como webcam. Suporta **até 10 dispositivos simultâneos** (`CaptureDevice1`–`10`) e resoluções até 4K.
- **Instalação:** scripts `Install.bat` / `InstallMultipleDevices.bat` / `InstallCustomName.bat` que chamam `regsvr32` nas DLLs 32 e 64 bits, com elevação UAC. **Exige privilégio de administrador** para o registro COM.
- **Por que é o favorito:** licença permissiva; arquitetura idêntica à do AICONTACT (prova de que o modelo funciona para exatamente este caso de uso); pequeno e focado (só a câmera, sem um aplicativo de 100 MB junto); `pyvirtualcam` já lista "Unity Capture" como câmera virtual suportada no Windows (ver §3) — ou seja, há chance real de o nosso `contato_visual.py` continuar usando `pyvirtualcam` sem mudar o código Python, só trocando o backend instalado.
- **Link:** https://github.com/schellingb/UnityCapture (README e DeepWiki: https://deepwiki.com/schellingb/UnityCapture )

### 1.3 yushulx/virtual-camera — amostra MIT mínima e multiplataforma

- **O quê:** projeto de demonstração (artigo Dynamsoft, 2026) que constrói uma câmera virtual nas três plataformas com um controlador Qt 6 e três transportes: filtro DirectShow no Windows, `v4l2loopback` no Linux, extensão CMIO no macOS.
- **Licença:** **MIT** ("a few hundred lines per platform, has no runtime dependencies on Windows, and is MIT licensed").
- **Como funciona (Windows):** filtro DirectShow COM registrado na categoria de dispositivos de entrada de vídeo; o controlador escala o quadro, converte para **YUYV** e escreve a taxa fixa em memória compartilhada (`Local\VirtualCameraFrame`); o filtro roda **dentro do processo consumidor**. O artigo enfatiza: "A virtual camera is a frame-transport problem, not a driver problem."
- **Utilidade para nós:** é a referência mais didática do mecanismo completo (controlador + filtro + registro via `regsvr32`), boa para entender o protocolo antes de adotar o UnityCapture — ou como base mínima se quiséssemos escrever o nosso filtro do zero. Não traz vantagem sobre o UnityCapture para o uso real (o UnityCapture já é essa mesma ideia, mais maduro e com suporte a ARGB/múltiplos dispositivos).
- **Fonte:** https://www.dynamsoft.com/codepool/virtual-camera-barcode-testing-windows-linux-macos.html (o código completo está no GitHub `yushulx/virtual-camera`, citado no artigo)

### 1.4 Virtual-Camera-For-Windows (huahuahuage) — derivado do UnityCapture, com transparência

- **O quê:** filtro DirectShow COM derivado do UnityCapture, com suporte a transparência (**RGB32 e ARGB**) e customização.
- **Licença:** **MIT** (2025, `huahuahuage`), com atribuição ao UnityCapture.
- **Como funciona:** `HuahuaLiveCapture64.dll` (x64) / `HuahuaLiveCapture32.dll` (Win32), exports `DllGetClassObject`, `DllRegisterServer`, `DllUnregisterServer`, `DllCanUnloadNow`; `FillBuffer()` é o mecanismo de entrega de quadros; IPC por memória compartilhada com objetos nomeados `HuahualiveCapture_*`; CLSID próprio `CLSID_UnityCaptureService` (herdado); sufixo `CapNum` (0–9, a–z) permite **até 36 instâncias simultâneas**. Clientes em C#, Electron e Python.
- **Instalação:** Visual Studio 2022 + Windows 10 SDK para compilar; `regsvr32` como administrador para registrar.
- **Utilidade para nós:** plano B se o UnityCapture original não atender (ex.: se precisarmos de canal alfa/transparência ou de muitas instâncias). A transparência não é necessária para contato visual (o quadro final é opaco), então é reserva, não primeira opção.
- **Link:** https://github.com/huahuahuage/Virtual-Camera-For-Windows (DeepWiki: https://deepwiki.com/huahuahuage/Virtual-Camera-For-Windows )

### 1.5 Softcam (procGro) — API limpa em C e Python, feita para este uso

- **O quê:** biblioteca C++17 + filtro DirectShow cujo propósito declarado é criar aplicações de webcam virtual, com **binding Python oficial** (`softcam.pyd`, via pybind11).
- **Licença:** **NÃO VERIFICADA nesta pesquisa** — a tentativa de abrir o repositório no GitHub em 2026-12-05 retornou **HTTP 404** (`https://github.com/procGro/softcam`). A documentação secundária (DeepWiki) existe e descreve o projeto em detalhe, mas **não adotar sem antes confirmar que o repositório existe, está ativo e qual é a licença no arquivo LICENSE**.
- **Como funciona:** API de cinco funções (`scCreateCamera`, `scSendFrame`, `scWaitForConnection`, `scIsConnected`, …); o sender cria a câmera com largura/altura/fps e envia quadros **BGR24** (ordem OpenCV — casa direto com os `numpy` arrays do nosso programa, sem conversão de formato); um único processo emissor por câmera; IPC entre arquiteturas (emissor 32 bits ↔ consumidor 64 bits e vice-versa) via memória compartilhada.
- **Instalação:** compilar `softcam.dll` (VS 2019/2022 + Windows 10 SDK), escrever o caminho absoluto da DLL no Registro (o instalador de exemplo `softcam_installer` / `RegisterSoftcam.bat` faz isso; **não copia arquivos para diretórios de sistema**), com elevação de administrador (UAC). É preciso compilar as duas arquiteturas (x64 e Win32) para atender consumidores 32 bits.
- **Utilidade para nós:** a API Python nativa é o encaixe mais natural para o `contato_visual.py` (substituiria o `pyvirtualcam` por `softcam.camera(...)` + `send_frame(...)` com arrays BGR que já temos). Só vale se a licença for permissiva e o projeto estiver vivo — verificar antes.
- **Fonte (secundária):** https://deepwiki.com/procGro/softcam/2-getting-started

### 1.6 Câmera virtual Media Foundation — `MFCreateVirtualCamera` (Windows 11 apenas)

- **O quê:** API oficial da Microsoft (Windows 11, build 22000+) para criar uma câmera virtual: `MFCreateVirtualCamera(type, lifetime, access, friendlyName, sourceId, ...)` devolve um `IMFVirtualCamera`; o `sourceId` é o CLSID de uma **fonte de mídia (media source) COM** própria, implementada numa DLL.
- **Como funciona:** dois lados — o lado de controle (nosso app) chama `MFCreateVirtualCamera` e publica quadros num ring buffer de memória compartilhada; a media source (DLL COM registrada com `regsvr32`, como admin) é carregada pelo **Frame Server** do Windows (serviços `Local Service`/`Local System`) e pelos apps consumidores, que puxam os quadros dela (formatos típicos RGB32 e NV12).
- **Exemplos de referência:** amostra oficial Microsoft `Samples/VirtualCamera` em `microsoft/Windows-Camera`; `smourier/VCamSample` (com `VCamSampleSource.dll` + `VCamSample.exe`); `VCamManager` (Qt, baseado no VCamSample); pacote `VL.Video.VirtualCamera` (vvvv).
- **Requisitos/armadilhas específicas:**
  - **Só Windows 11.** A API não existe no Windows 10. Como o alvo do programa é Windows 10 **e** 11, ela não pode ser o único caminho.
  - **Admin** para registro da media source e para câmeras `AllUsers`; a DLL precisa ficar num local legível pelo Frame Server (`C:\Program Files\...` ou `%ProgramData%\...`, **não** dentro do perfil do usuário).
  - **Visibilidade inversa da DirectShow:** a câmera MF aparece no app Câmera do Windows, em Configurações e em apps UWP/MF — justamente onde a DirectShow **não** aparece. Em compensação, apps antigos que só enumeram DirectShow podem não vê-la.
  - **Assinatura:** é uma DLL COM em modo usuário, não um driver `.sys`; não há exigência de assinatura de driver de kernel. Uma fonte secundária afirma que o caminho MF "requer um pacote de driver assinado" — essa afirmação **não foi confirmada** nas fontes primárias consultadas (docs da Microsoft e amostras usam `regsvr32` comum) e parece confundir câmera virtual MF com driver de kernel; tratar como **não verificado**, não como fato.
- **Veredicto parcial:** caminho do futuro e único jeito oficial de aparecer no app Câmera/UWP, mas **fora do escopo da v1.1**: exige Windows 11, é mais complexo (media source + Frame Server) e não resolve o Windows 10. Reavaliar depois, como segundo transporte opcional.
- **Fontes:** https://learn.microsoft.com/en-us/windows/win32/api/mfvirtualcamera/nf-mfvirtualcamera-mfcreatevirtualcamera ; https://learn.microsoft.com/en-us/answers/questions/872883/which-api-to-use-for-creating-virtual-webcam ; https://deepwiki.com/smourier/VCamSample/5-installation-and-configuration ; https://www.nuget.org/packages/VL.Video.VirtualCamera

### 1.7 VisioForge Virtual Camera SDK — opção comercial (não recomendada)

- **O quê:** SDK pago para adicionar uma webcam e um microfone virtuais ao sistema (filtros DirectShow sink/source + API .NET `VirtualVideoWriter`/`VirtualAudioWriter` para empurrar quadros BGRA/BGR24/YUY2 por memória compartilhada; até 4096×2160, 1–60 fps; distribuição royalty-free).
- **Licença/preço:** comercial; trial de 30 dias com marca d'água até registrar a chave. **Não é open-source nem gratuito** — fora do orçamento do projeto (regra: sem gastos).
- **Limitação relevante:** a câmera aparece em apps DirectShow (Zoom, OBS, Chromium), **mas não** no app Câmera do Windows nem em apps UWP (que usam só Media Foundation).
- **Fonte:** https://www.visioforge.com/virtual-camera-sdk

### 1.8 O que NÃO é opção

- **Escrever um driver de kernel (`.sys` + `.inf`) do zero:** desnecessário para câmera virtual no Windows. Nem o OBS, nem o UnityCapture, nem o AICONTACT usam driver de kernel. Um driver de kernel exigiria assinatura EV + atestado Microsoft (WHQL/attestation signing), test-signing/modo de teste para rodar sem assinar, e traria risco de tela azul — tudo evitável.
- **Copiar o `UnityCamService.dll` do AICONTACT:** é um binário proprietário do pacote deles (ainda que derivado da linhagem UnityCam). Reutilizar o binário deles seria copiar código proprietário — **não fazer**. O caminho correto é usar o ancestral open-source (UnityCapture, MIT) e compilar o nosso.
- **"Câmera virtual" via captura de tela / janela:** não é câmera; Zoom/Teams não a listam como dispositivo de vídeo.

---

## 2. O que seria necessário para o nosso programa enviar quadros para a câmera própria

### 2.1 O filtro em si (lado Windows, nativo — não é Python)

1. **Uma DLL COM em modo usuário** (C/C++, compilada com Visual Studio + Windows SDK), que implementa um filtro de origem DirectShow (`CSource`/`CSourceStream` das base classes, ou equivalente). Ela exporta `DllGetClassObject`, `DllRegisterServer`, `DllUnregisterServer`, `DllCanUnloadNow` e se registra na categoria de dispositivos de entrada de vídeo (`CLSID_VideoInputDeviceCategory`, `AM_KSCATEGORY_CAPTURE`).
2. **Um CLSID próprio** (GUID gerado por nós) e um **nome amigável próprio** (ex.: "Contato Visual Virtual Camera"). **Não reutilizar** o CLSID/nome do UnityCapture nem do OBS — colisão de CLSID faz o Windows confundir os dois filtros.
3. **Duas arquiteturas:** build **x64** (obrigatório — Zoom/Teams/Chrome modernos são 64 bits) e, idealmente, **Win32** (para consumidores 32 bits). Um filtro 64 bits só é visto por apps 64 bits e vice-versa.
4. **Formatos:** o filtro precisa anunciar pelo menos um formato que os consumidores aceitem. Os projetos consultados usam RGB32/ARGB (UnityCapture), BGR24 (Softcam), YUYV (amostra Dynamsoft) ou RGB32/NV12 (MF). O nosso quadro já é BGR (OpenCV); o custo de converter BGR→RGB32/YUYV é desprezível perto do processamento atual (9–19 ms/quadro medidos nos testes).
5. **Memória compartilhada como transporte:** o filtro roda **dentro do processo consumidor** (Zoom, Teams…), então os quadros cruzam a fronteira de processo por memória compartilhada nomeada (o padrão de todos os projetos: `UnityCam_Read`/`UnityCam_Write`/`UnityCam_Data` no AICONTACT; `video_queue_t` no OBS; `Local\VirtualCameraFrame` na amostra Dynamsoft). Nada de socket por quadro, nada de rede.

### 2.2 O lado Python (nosso programa)

O Python **não pode ser o filtro** (o filtro é uma DLL nativa carregada pelo consumidor). O programa Python é o **emissor**: escreve cada quadro processado na memória compartilhada que o filtro lê. Três formas de fazer isso, em ordem de esforço:

| Forma | Esforço | Observação |
|---|---|---|
| **A. Manter `pyvirtualcam`, trocar o backend** | Mínimo | `pyvirtualcam` já suporta OBS **e Unity Capture** no Windows. Se o nosso filtro for compatível com o protocolo UnityCapture, o `contato_visual.py` atual pode continuar igual — só muda o que está instalado. **Verificar na prática** (compatibilidade de protocolo não foi testada aqui). |
| **B. Usar o binding Python do Softcam** | Baixo | `softcam.camera(w, h, fps)` + `send_frame(array_bgr)`; arrays BGR do OpenCV vão diretos. Exige compilar `softcam.pyd` e confirmar licença/projeto vivo (§1.5). |
| **C. Shim fino via `ctypes`/`cffi`** | Médio | Um pequeno módulo nativo (ou `ctypes` direto sobre a API C do filtro escolhido) que abre a memória compartilhada e copia o quadro. É o que os projetos fazem quando não há binding Python. |

Em qualquer forma, o loop continua o mesmo: capturar webcam → processar (MediaPipe + correção) → `send(frame)` a 30 fps. A latência do transporte é ~1 período de quadro (33 ms a 30 fps) + cópia/escala (poucos ms); o gargalo continua sendo o processamento, não a câmera virtual. **Nenhum número de latência do filtro próprio foi medido nesta pesquisa** (não há Windows/GPU neste servidor) — medir no PC do Tony na hora de adotar.

### 2.3 Registro e instalador — o que o instalador precisaria fazer

1. **Copiar a(s) DLL(s) do filtro** para um local estável e legível por todos os usuários, ex.: `C:\Program Files\ContatoVisual\` (não deixar dentro de pasta de usuário nem de pasta temporária — o filtro é carregado por outros processos).
2. **Registrar como administrador, uma única vez:** `regsvr32 "C:\Program Files\ContatoVisual\ContatoVisualCam64.dll"` (e a versão 32 bits, se houver). O `regsvr32` chama `DllRegisterServer`, que escreve o CLSID e a categoria em `HKLM\SOFTWARE\Classes\CLSID\...` (e `Wow6432Node` para 32 bits). **Sem admin, o registro falha** — o instalador precisa pedir elevação (UAC) ou o usuário precisa rodar o instalador como administrador. O programa em si, depois de instalado, **roda sem admin**.
3. **Desinstalador:** `regsvr32 /u ...` + apagar os arquivos + remover o CLSID. Sem isso, sobra uma câmera "fantasma" na lista do Zoom.
4. **Ferramenta de instalador:** Inno Setup, NSIS ou WiX — todos permitem ação customizada de `regsvr32` e elevação. Nada disso exige driver nem reinício do Windows (só **reiniciar o Zoom/Teams** depois de registrar — ver §3).
5. **Assinatura de código (recomendado, não obrigatório):** assinar a DLL e o instalador com certificado Authenticode reduz avisos do SmartScreen e bloqueios de antivírus. Sem assinatura, funciona, mas o usuário verá avisos — e alguns antivírus **bloqueiam silenciosamente o registro** enquanto o instalador reporta sucesso (fonte: fake-cam). Não confundir com assinatura de driver: **filtro DirectShow não precisa de assinatura de driver, não precisa de modo de teste e não precisa desligar Secure Boot**.

---

## 3. Limitações e riscos

### 3.1 Compatibilidade com Zoom / Teams / Meet

- **Zoom, Teams, Discord, OBS, Chrome, Firefox e apps Electron enumeram câmeras DirectShow** — um filtro DirectShow registrado aparece para todos eles, ao lado da webcam física. É por isso que o OBS Virtual Camera e o UnityCam funcionam nesses apps.
- **App Câmera do Windows, Configurações e apps UWP/Store NÃO veem câmeras DirectShow** — eles usam só Media Foundation. Isso não é defeito do nosso filtro: é a mesma limitação do OBS Virtual Camera e do UnityCam. (Só a câmera MF do Windows 11, §1.6, aparece lá.)
- **Zoom/Teams enumeram as câmeras na inicialização e param de procurar.** Uma câmera registrada depois que o app abriu **não aparece** até reiniciar o app — e fechar a janela não basta, porque eles continuam na bandeja do sistema: é preciso **sair de verdade (botão direito no ícone da bandeja → Sair)**, iniciar a câmera virtual e depois abrir o app.
- **Bitness:** filtro 64 bits só é visto por apps 64 bits. Zoom/Teams/Chrome atuais são 64 bits, então x64 cobre o alvo; a build Win32 é "por segurança", não obrigatória no dia 1.
- **Quadro preto/congelado:** se a câmera existe no Registro mas nenhum emissor está empurrando quadros, o app mostra quadro preto (o OBS mostra placeholder; o UnityCapture mostra o último quadro ou nada). O programa precisa estar rodando **antes** de o usuário selecionar a câmera na chamada.
- **Permissão de câmera do Windows** (Configurações → Privacidade e segurança → Câmera): vale para o caminho MF/Frame Server; no caminho DirectShow, o acesso é direto pelo app consumidor. Não contar com esse toggle como diagnóstico de filtro DirectShow.

### 3.2 Assinatura — o ponto que mais gera confusão

| Item | Precisa? |
|---|---|
| Driver de kernel assinado (EV/WHQL) | **Não** — não há driver de kernel em nenhum dos caminhos. |
| Modo de teste (`bcdedit /set testsigning on`) / desligar Secure Boot | **Não** — nada aqui é driver. |
| DLL assinada (Authenticode) | **Não é obrigatória para funcionar**, mas é recomendada para distribuição: sem assinatura, SmartScreen e antivírus podem alertar ou bloquear o registro. |
| Instalador assinado | Idem — recomendado, não obrigatório. |

### 3.3 Latência

- Transporte por memória compartilhada, sem cópia por rede e sem passar por kernel: o custo extra esperado é **poucos ms + até 1 quadro de atraso (33 ms a 30 fps)**, dominado pelo ritmo de 30 fps, não pelo filtro. O processamento atual (9–19 ms/quadro) continua sendo o gargalo.
- Ressalva honesta: **não há medição de latência de filtro próprio nesta pesquisa** — os números acima são a expectativa da arquitetura (a mesma do OBS e do UnityCapture), a confirmar com medição no PC do Tony (comparar antes/depois com o OBS Virtual Camera).

### 3.4 Riscos de cada caminho

- **Manter OBS:** risco de dependência externa (instalação de ~100 MB, nome de terceiros, instância única, protocolo fora do nosso controle). Risco baixo de quebrar, alto de "não é nosso".
- **UnityCapture (MIT):** risco baixo; projeto maduro e parado/estável (o que é bom para um protocolo que não deve mudar), mas é preciso **compilar e manter** a DLL (toolchain C++ no build) e **confirmar a compatibilidade com `pyvirtualcam`** antes de prometer "zero mudança no Python".
- **Softcam:** risco de projeto — repositório inacessível (404) no dia da pesquisa; só adotar após confirmar existência, atividade e licença.
- **MF (Win11):** risco de fragmentação (dois transportes para manter) e de excluir o Windows 10.
- **Escrever o filtro do zero:** risco alto e desnecessário na v1.1 — reinventar `CSourceStream`, negociação de formato e IPC, quando há dois projetos MIT prontos. Só faria sentido se nenhum deles couber (ex.: formato exótico ou instâncias demais).
- **Embutir o filtro do OBS:** risco jurídico (GPLv2 na redistribuição) + acoplamento ao protocolo interno do OBS + instância única. Não há vantagem sobre o UnityCapture MIT.

---

## 4. Comparação — OBS Virtual Camera vs. câmera própria (UnityCapture)

| Critério | OBS Virtual Camera (hoje) | Própria — UnityCapture MIT (proposta) |
|---|---|---|
| Licença da distribuição | GPLv2 (OBS); usar instalado é ok, redistribuir o filtro exige fonte GPL | MIT no filtro — sem copyleft sobre o nosso programa |
| Instalação p/ o usuário | Instalar o OBS Studio inteiro (~100 MB) | Nosso instalador instala só a DLL (~100 KB) + registra |
| Nome na lista de câmeras | "OBS Virtual Camera" | Nosso nome (ex.: "Contato Visual Virtual Camera") |
| Instâncias simultâneas | 1 | Até 10 |
| Código Python | `pyvirtualcam` (já funciona) | `pyvirtualcam` (se o protocolo for compatível — a verificar) ou shim fino |
| Windows 10 / 11 | Sim (DirectShow) | Sim (DirectShow) |
| App Câmera / UWP | Não aparece | Não aparece (mesma limitação) |
| Admin | Sim, na instalação do OBS | Sim, uma vez, no nosso instalador |
| Assinatura de driver / modo teste | Não precisa | Não precisa |
| Manutenção nossa | Nenhuma (dependemos do OBS) | Compilar e versionar a DLL; manter o instalador |
| Custo | Grátis | Grátis (só trabalho de build/empacotamento) |

---

## 5. Veredicto recomendado

### Para a v1.1 (ou logo depois): manter o OBS Virtual Camera e preparar a câmera própria em paralelo

1. **v1.1 continua com OBS + `pyvirtualcam`.** É o caminho que já funciona, já foi testado no fluxo do programa e não bloqueia nada (o teste ao vivo no PC do Tony é o próximo passo do projeto, não a troca de câmera). **Não trocar a câmera virtual na mesma versão em que se faz o primeiro teste ao vivo** — duas mudanças ao mesmo tempo impedem saber o que quebrou.
2. **Depois do teste ao vivo, adotar o UnityCapture (MIT) como câmera própria**, nesta ordem:
   a. Compilar `UnityCaptureFilter64.dll` (e `UnityCaptureFilter32.dll`) a partir do fonte MIT, com **CLSID e nome amigável próprios**; guardar o fonte/build no repositório com a LICENSE MIT e a atribuição.
   b. **Teste de compatibilidade com `pyvirtualcam`**: instalar o filtro, rodar o `contato_visual.py` sem mudar nada e verificar se o quadro aparece no Zoom/Meet. Se sim, a troca é só de instalador. Se não, implementar o shim fino (§2.2, forma C) falando o protocolo de memória compartilhada do UnityCapture.
   c. Empacotar num instalador (Inno Setup ou NSIS): copia a DLL para `Program Files`, executa `regsvr32` elevado, cria desinstalador com `regsvr32 /u`.
   d. Validar no PC do Tony: aparecer em Zoom, Teams e Meet; medir latência antes/depois vs. OBS; testar reinício do app após o registro; testar desinstalação (a câmera precisa sumir da lista).
   e. Só então remover a dependência do OBS da documentação/instalação (manter o OBS como fallback documentado, não como requisito).
3. **Softcam como segunda opção** se a licença for confirmada permissiva e o repositório estiver ativo — reavaliar na hora da adoção; a API Python nativa dele é atraente, mas hoje está atrás do UnityCapture por falta de verificação.
4. **Media Foundation (`MFCreateVirtualCamera`) fica para depois** — só se um dia for preciso aparecer no app Câmera/UWP, e só como segundo transporte no Windows 11, nunca como substituto do DirectShow enquanto houver Windows 10 no alvo.

### O que NÃO fazer

- Não copiar o `UnityCamService.dll` do AICONTACT nem nenhum binário proprietário.
- Não embutir/redistribuir o `virtualcam-module` do OBS (GPLv2 + instância única + acoplamento) quando há alternativa MIT.
- Não escrever filtro DirectShow do zero na v1.1.
- Não escrever driver de kernel (`.sys`/`.inf`), não pedir modo de teste nem desligar Secure Boot — nada disso é necessário.
- Não reutilizar CLSID, nome ou objetos de memória compartilhada de outro projeto — gerar os nossos.
- Não distribuir DLL/instalador sem assinatura sem avisar o usuário dos alertas do SmartScreen/antivírus (ou, preferencialmente, assinar quando houver certificado).
- Não prometer que a câmera aparece no app Câmera do Windows — ela não aparece (DirectShow), e isso é esperado.

---

## 6. Fontes consultadas (acesso em 2026-12-05)

1. OBS Studio — Virtual Camera / `virtualcam-module` (DeepWiki): https://deepwiki.com/obsproject/obs-studio/4.2.2-window-and-monitor-capture
2. OBS Studio — licenciamento GPLv2: https://wiki.licenseware.io/wiki/obs-project-licensing/
3. `pyvirtualcam` — PyPI (uso, backends Windows: OBS e Unity Capture; instância única do OBS): https://pypi.org/project/pyvirtualcam/0.11.1/
4. UnityCapture — README (licenças MIT/zlib, instalação via `Install.bat`/`regsvr32`): https://raw.githubusercontent.com/luoyikun/UnityCapture/master/README.md — repositório: https://github.com/schellingb/UnityCapture — DeepWiki: https://deepwiki.com/schellingb/UnityCapture
5. Dynamsoft — "How to Build a Virtual Camera for Testing Barcode Scanning on Windows, Linux and macOS" (MIT, memória compartilhada `Local\VirtualCameraFrame`, DirectShow vs. driver): https://www.dynamsoft.com/codepool/virtual-camera-barcode-testing-windows-linux-macos.html
6. Virtual-Camera-For-Windows (huahuahuage, MIT, derivado do UnityCapture): https://github.com/huahuahuage/Virtual-Camera-For-Windows — DeepWiki: https://deepwiki.com/huahuahuage/Virtual-Camera-For-Windows
7. Softcam (procGro) — guia de instalação/registro e API Python (DeepWiki; **repositório GitHub retornou 404 em 2026-12-05 — licença não verificada**): https://deepwiki.com/procGro/softcam/2-getting-started
8. Microsoft Learn — `MFCreateVirtualCamera`: https://learn.microsoft.com/en-us/windows/win32/api/mfvirtualcamera/nf-mfvirtualcamera-mfcreatevirtualcamera
9. Microsoft Q&A — "Which API to use for creating virtual webcam" (DirectShow vs. Media Foundation, bitness): https://learn.microsoft.com/en-us/answers/questions/872883/which-api-to-use-for-creating-virtual-webcam
10. VCamSample (smourier) — instalação/registro da câmera MF no Windows 11: https://deepwiki.com/smourier/VCamSample/5-installation-and-configuration
11. VL.Video.VirtualCamera — câmera MF no Windows 11 (NuGet): https://www.nuget.org/packages/VL.Video.VirtualCamera
12. VisioForge Virtual Camera SDK (comercial; visibilidade DirectShow vs. MF): https://www.visioforge.com/virtual-camera-sdk
13. fake-cam — "How to Use a Virtual Camera on Windows 10 and 11" (DirectShow vs. MF, admin, Zoom/Teams enumeram na inicialização, antivírus): https://fake-cam.com/virtual-camera-on-windows/
14. Microsoft Learn — DirectShow é legado, superseded por Media Foundation (contexto): https://learn.microsoft.com/en-us/windows/win32/directshow/about-video-capture-devices
15. Fontes internas do projeto (não públicas): `INSPECAO_AICONTACT_RODADA_A1.md` §4 / A23 e `A2` (UnityCam do AICONTACT); `programa/contato_visual.py:1816-1824` e `programa/requirements.txt` (`pyvirtualcam==0.15.0`).

### Ressalvas da pesquisa

- Nenhuma das opções foi compilada, instalada ou testada aqui (servidor sem Windows/GPU). Latências e compatibilidade com `pyvirtualcam` são expectativas da arquitetura, a confirmar no PC do Tony.
- Licenças: MIT (UnityCapture, yushulx, Huahua) e GPLv2 (OBS) conforme as fontes citadas; **reler o arquivo LICENSE de cada repositório no momento da adoção** — licenças de projeto podem mudar entre versões.
- A afirmação de uma fonte secundária de que a câmera MF "requer pacote de driver assinado" não foi confirmada nas fontes primárias e foi registrada como não verificada (§1.6).
- O repositório do Softcam estava inacessível (404) no dia da pesquisa; não usar como base sem revalidar.
- Nada neste relatório é aconselhamento jurídico; a leitura sobre GPL aqui é resumo das fontes, não parecer legal.
