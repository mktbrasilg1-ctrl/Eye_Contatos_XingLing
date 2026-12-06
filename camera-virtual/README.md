# Câmera virtual própria — "Contato Visual Virtual Camera" (UnityCapture, MIT)

- **Projeto:** Contato Visual v1.2 — repositório mktbrasilg1-ctrl-Olhos_Contatos_IAs (programa de contato visual) (Python + OpenCV, CPU, Windows 10/11)
- **Data:** 2026-12-05 (v1.1, R-C8)
- **Status:** pacote PREPARADO. Nada foi compilado, instalado ou testado aqui (servidor Linux, sem Windows/GPU). A compilação, o registro e a validação acontecem no PC do Tony (Windows 10/11) — ver `validar_camera.py` e o roteiro E7.
- **Decisão (LISTA_PRIORIDADES.md, v1.1):** a v1.1 MANTÉM OBS + pyvirtualcam (`camera_virtual_backend = "auto"`). A câmera própria só entra DEPOIS do primeiro teste ao vivo (E7) — não trocar a câmera no mesmo passo do teste.

## 1. O que é

Um filtro DirectShow (DLL COM em modo usuário, sem driver de kernel) que faz o nosso programa aparecer como webcam no Zoom/Teams/Meet. É o UnityCapture, compilado por nós com CLSID e nome próprios. O programa Python continua usando `pyvirtualcam` — só muda o backend instalado (`unitycapture` em vez de `obs`).

- **Base:** UnityCapture de Bernhard Schelling — https://github.com/schellingb/UnityCapture
- **Commit verificado:** `3ed54c325e0ad71afcf4f246c07e5e17b3d7f2d2` (HEAD em 2026-12-05)
- **Licença do filtro:** **MIT** — cabeçalho de `Source/UnityCaptureFilter.cpp` (Copyright © 2018 Bernhard Schelling; baseado no UnityCam © 2016 MHD Yamen Saraiji). **Não há arquivo LICENSE na raiz do repositório** — a licença vive nos cabeçalhos dos fontes; ao distribuir, manter os cabeçalhos e incluir o texto MIT (a licença exige o aviso em todas as cópias).
- **Licença do plugin Unity:** **zlib** — cabeçalho de `Source/UnityCapturePlugin.cpp` (não usamos o plugin; só o filtro).
- **O que NÃO é copiado:** nada do AICONTACT. O `UnityCamService.dll` dele é binário proprietário — não reutilizar. O caminho correto é o ancestral open-source (UnityCapture, MIT), compilado por nós.

## 2. O que muda em relação ao UnityCapture original

| Item | Original | Nosso |
|---|---|---|
| CLSID do filtro (64 bits) | `{5c2cd55c-92ad-4999-8666-912bd3e70010}` | `{41538128-EE05-4B37-92FE-039C222837EE}` |
| CLSID da página de propriedades (64 bits) | `{5c2cd55c-92ad-4999-8666-912bd3e70011}` | `{7D748EA2-FD0B-4AF9-84C3-E04655F0BA4B}` |
| CLSID do filtro (32 bits) | `{5c2cd55c-92ad-4999-8666-912bd3e70020}` | `{820EF618-58F2-438C-B3E0-F803311EBCB8}` |
| CLSID da página de propriedades (32 bits) | `{5c2cd55c-92ad-4999-8666-912bd3e70021}` | `{52DC2DEC-AE6D-412C-AD14-EE5ADB2118B5}` |
| Nome amigável | `Unity Video Capture` | `Contato Visual Virtual Camera` |
| Nomes da memória compartilhada | `UnityCapture_Mutx0/Want0/Sent0/Data0` | **OS MESMOS (não mudar — ver §3)** |
| Resoluções oferecidas | até 4K (3840×2160) | as mesmas |
| Instâncias simultâneas | até 10 (`#2` … `#10`) | as mesmas |

Os CLSIDs nossos foram gerados por `uuid4` em 2026-12-05. Não reutilizar o CLSID/nome do UnityCapture nem do OBS — colisão de CLSID faz o Windows confundir os dois filtros.

## 3. CORREÇÃO à pesquisa — os nomes da memória compartilhada NÃO mudam

A `PESQUISA_CAMERA_VIRTUAL.md` §5 ("O que NÃO fazer") diz para não reutilizar "objetos de memória compartilhada de outro projeto — gerar os nossos". **Isso está errado para o caminho via pyvirtualcam, e o patch desta pasta NÃO muda esses nomes.** Verificado no fonte (`Source/shared.inl`, lido em 2026-12-05):

- Os objetos são `UnityCapture_Mutx0`, `UnityCapture_Want0`, `UnityCapture_Sent0`, `UnityCapture_Data0` (o sufixo é o número da instância; `0` = primeira).
- O backend `unitycapture` do pyvirtualcam abre esses objetos **pelo nome**. Se o nosso filtro usasse outros nomes, o pyvirtualcam não o encontraria e a troca de backend não funcionaria sem escrever um emissor próprio.
- Os nomes são **protocolo**, não marca: o que identifica o nosso filtro no sistema é o CLSID + o nome amigável, e esses sim são nossos.
- Se um dia escrevêssemos o nosso emissor (shim próprio, sem pyvirtualcam), aí sim os nomes poderiam ser nossos — mas isso é outro trabalho, fora da v1.1.

## 4. Como compilar (no Windows, com Visual Studio)

1. Instalar o **Visual Studio 2022** (Community basta) com a carga **"Desenvolvimento para desktop com C++"** + **Windows 10 SDK**.
2. Baixar o UnityCapture no commit verificado:
   ```
   git clone https://github.com/schellingb/UnityCapture.git
   cd UnityCapture
   git checkout 3ed54c325e0ad71afcf4f246c07e5e17b3d7f2d2
   ```
3. Aplicar o patch (`PATCH_CONTATO_VISUAL.md`): trocar os 4 GUIDs e o `CaptureSourceName` em `Source/UnityCaptureFilter.cpp`. O parâmetro `/i:UnityCaptureName=` continua existindo como override no registro, mas o padrão passa a ser o nosso nome.
4. Rodar `build.bat` (nesta pasta) — compila `Release|x64` e `Release|Win32` do `UnityCaptureFilter.sln`. Saídas:
   - `Source\Build\Release-UnityCaptureFilter64\UnityCaptureFilter64.dll`
   - `Source\Build\Release-UnityCaptureFilter32\UnityCaptureFilter32.dll`
   - Renomear as cópias de distribuição para `ContatoVisualCam64.dll` e `ContatoVisualCam32.dll` (só o nome do arquivo; o conteúdo continua o mesmo).
5. **Atenção ao toolset:** o projeto original é VS 2013 (toolsets v110–v141). No VS 2022, o `build.bat` força o toolset v143; se falhar, abrir o `.sln` no Visual Studio e deixar ele retargetar, ou instalar o toolset v141 ("MSVC v141 - VS 2017 C++ x64/x86 build tools").

## 5. Como instalar / desinstalar (no Windows)

- Copiar `ContatoVisualCam64.dll` (+ `ContatoVisualCam32.dll`, se houver) para um local estável e legível por todos os usuários: `C:\Program Files\ContatoVisual\` (não deixar em pasta de usuário nem temporária — o filtro é carregado por outros processos).
- Rodar `instalar.bat` **como administrador** (ele pede elevação UAC sozinho): registra as DLLs com `regsvr32`. Sem admin, o registro falha.
- Para remover: `desinstalar.bat` (também como administrador): `regsvr32 /u` + apagar os arquivos. Sem isso, sobra uma câmera "fantasma" na lista do Zoom.
- **Depois de registrar, reiniciar o Zoom/Teams/Meet** — eles enumeram as câmeras na inicialização e param de procurar. Fechar a janela não basta: sair de verdade (botão direito no ícone da bandeja → Sair), depois abrir o app de novo.
- O programa em si, depois de instalado, **roda sem admin**.
- Assinatura: DLL/instalador **não precisam** de assinatura de driver (não há driver de kernel, não precisa de modo de teste nem desligar Secure Boot). Assinar com Authenticode (se houver certificado) só reduz avisos do SmartScreen/antivírus.

## 6. Como o programa usa

- `contato_visual.py` v1.1: config `camera_virtual_backend` (`"auto"` padrão | `"obs"` | `"unitycapture"`) e `camera_virtual_nome` (None = o primeiro dispositivo do backend). A janela de controle tem a seção "Câmera virtual" (troca e reabre sem reiniciar); a linha de comando tem `--backend-camera`.
- Com a nossa câmera instalada: na janela, backend `unitycapture` e nome `Contato Visual Virtual Camera` (ou deixar o nome vazio — o backend usa o primeiro dispositivo `unitycapture` que encontrar).
- O pyvirtualcam 0.15.0 registra os backends `obs` e `unitycapture` no Windows (`_native_windows_unity_capture.Camera`); o `device=` é o nome amigável ("Unity Video Capture, or the name you gave to the device" — docstring do `pyvirtualcam.Camera`). Verificado no `camera.py` do pyvirtualcam 0.15.0 instalado no .venv pinado.
- **Limitação conhecida (a mesma do OBS e do UnityCam):** o app Câmera do Windows, Configurações e apps UWP/Store NÃO veem câmeras DirectShow — só Zoom/Teams/Discord/OBS/Chrome e apps que enumeram DirectShow. Isso é esperado, não é defeito.

## 7. Validação (no PC do Tony, depois do E7)

Passo a passo completo no roteiro E7: `../teste-ao-vivo/ROTEIRO_E7.md` §4 ("Depois do E7: instalar a nossa câmera virtual").

1. `python validar_camera.py` — abre a nossa câmera pelo nome com backend `unitycapture`, envia 60 quadros e confirma que o dispositivo existe e aceita quadros.
2. No Zoom/Teams/Meet: a câmera `Contato Visual Virtual Camera` aparece na lista; selecionar e confirmar que o quadro com efeito aparece.
3. Medir a latência antes/depois vs. OBS Virtual Camera (comparar o p90 fim a fim do E7 com a câmera própria).
4. Desinstalar (`desinstalar.bat`) e confirmar que a câmera some da lista.

## 8. Arquivos desta pasta

| Arquivo | O quê |
|---|---|
| `README.md` | Este documento |
| `PATCH_CONTATO_VISUAL.md` | O patch exato sobre o commit verificado (GUIDs + nome) |
| `build.bat` | Compila o filtro x64 + Win32 (VS 2022, Release) |
| `instalar.bat` | Copia as DLLs para `C:\Program Files\ContatoVisual\` e registra (admin) |
| `desinstalar.bat` | Desregistra e apaga |
| `ContatoVisualVirtualCamera.iss` | Instalador Inno Setup (copia + regsvr32 + desinstalador) |
| `validar_camera.py` | Validação no PC do Tony (pyvirtualcam + nossa câmera) |
