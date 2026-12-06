# RELATÓRIO E0 — Ambiente (Unity + plugin + projeto)

**Data:** 2026-12-05 · **Frente:** E0 — Ambiente (reconstrução C#/Unity, teste-03)
**Ordem:** PLANO_DESENVOLVIMENTO.md § E0 + ordem do Silvio 2026-12-05 ~16:18 (segurar o código Unity; terminar o ambiente e entregar este relatório; nenhum script C# do programa foi escrito — só projeto/esqueleto e verificação).

## 0. Veredito

| Pergunta | Resposta |
|---|---|
| Editor Unity 2022.3.62f1 instalado? | **SIM** — extraído e verificado (`-version` → `2022.3.62f1`) |
| Editor abre o projeto? | **NÃO — BLOQUEADO POR LICENÇA (H7)** |
| Scripts compilam? | **NÃO TESTADO** — a compilação exige o Editor licenciado |
| Plugin MediaPipe importado? | **NÃO** — pacote baixado e verificado; a importação exige o Editor licenciado |
| Projeto criado? | **ESQUELETO** — pastas + `ProjectVersion.txt` + 3 modelos; `Main Scene`, `Library/` e `ProjectSettings` completos só são gerados pelo Editor licenciado no primeiro open |
| Bloqueador | **Licença Unity Personal exige Unity ID (conta).** Arquivo de ativação manual (`.alf`) já gerado; o próximo passo é subir o `.alf` em `license.unity3d.com` com uma Unity ID e devolver o `.ulf` — **isso é conta/credencial do usuário: PAREI aqui, como manda a regra dura. Nada foi pedido, usado ou inventado.** |

**Em uma frase:** tudo que dá para fazer sem conta está feito e verificado; o que falta é a ativação da licença, que só o Silvio (ou quem tiver a Unity ID) pode fazer — ou o projeto abre no PC do Tony com o Editor licenciado dele.

---

## 1. Ambiente medido (de novo, na prática — 2026-12-05 ~19:12)

| Item | Medido | Comando |
|---|---|---|
| SO | Ubuntu 24.04.5 LTS (`PRETTY_NAME="Ubuntu 24.04.5 LTS"`) | `cat /etc/os-release` |
| Kernel / CPU | `Linux htch-runtime 7.0.0-44-generic x86_64` · AMD EPYC 9D25 · 4 núcleos (`nproc`) | `uname -a`, `nproc` |
| RAM | **7,7 GiB total; 143–273 MiB livres, 151–727 MiB disponíveis** (varia com a carga; swap 1,0 GiB, ~470 MiB em uso) — abaixo dos 8 GB recomendados | `free -h` |
| Disco | `/home/hatch` em `/dev/mapper/rv` (btrfs, 150 GB): **144–145 GB livres**. Atenção: `df -h /home` sozinho mostra o overlay (7,5 GB) — o volume real é `/home/hatch` | `df -h` |
| GPU | **SEM GPU** — `/dev/dri` não existe | `ls /dev/dri` |
| Display | `DISPLAY` vazio; Xvfb presente (`/usr/bin/Xvfb`, `xvfb-run`) | `echo $DISPLAY`, `which Xvfb` |
| Ferramentas | mono **6.8.0.105**, gcc **13.3.0**, curl/wget/unzip/git/7z/python3 presentes; **sem** dotnet, bazel, docker, nuget, unityhub | `which ...` |
| GL | Mesa presente (`libGL.so.1`, `libgtk-3.so.0`, `libvulkan.so.1`, `libgl1-mesa-dri`) — renderização por software (llvmpipe) possível | `ls /usr/lib/x86_64-linux-gnu/`, `dpkg -l` |
| Privilégio | shell roda como **root (uid 0)**, `sudo -n true` OK, `CAP_SYS_ADMIN` presente — **mas `chown` e `swapon` são bloqueados para alguns processos** (ver §3 e §4) | `id`, `grep CapEff /proc/self/status` |

Diferença vs PILHA §2.2: disco confirmado (145 GB livres em `/home/hatch`); RAM ainda pior que os 740 MiB livres citados lá (agora 143–273 MiB livres). Ubuntu 24.04 continua fora da lista suportada do Unity 2022.3 (só 20.04/18.04) — mas o Editor **rodou** (`-version` OK, ver §4).

---

## 2. O que foi instalado / baixado

Tudo em `~/workspace/prototipo-teste/teste-03/instalacao/` (13 GB no total da pasta teste-03; 135 GB livres restantes).

| # | Item | Versão exata | Origem (oficial) | Tamanho | SHA-256 | Estado |
|---|---|---|---|---|---|---|
| 1 | Unity Hub | **3.22.6** (última com CLI; Hub 4.0 removeu o CLI) | `public-cdn.cloud.unity3d.com/hub/prod/3.22.6/UnityHub-3.22.6-x86_64.AppImage` | 203.315.704 B | — (AppImage extraído, ver §3) | Baixado e extraído; **NÃO RODA aqui** (§3) |
| 2 | Unity Editor (Linux) | **2022.3.62f1**, changeset **`4af31df58517`** (confirmado na página oficial de release: `Changeset: 4af31df58517`, link `unityhub://2022.3.62f1/4af31df58517`) | `download.unity3d.com/download_unity/4af31df58517/LinuxEditorInstaller/Unity-2022.3.62f1.tar.xz` | 4.150.243.344 B | `421f91441c4c7690a18af8acd58ba66389f4b0d8e518005dd8b9b5211e92d3c5` | **Instalado** em `instalacao/Unity-2022.3.62f1/` (7,1 GB), `-version` OK |
| 3 | MediaPipe Unity Plugin — pacote completo | **v0.16.3** (2025-11-08, MediaPipe v0.10.20, OpenCV 4.10.0, Apache-2.0) | `github.com/homuler/MediaPipeUnityPlugin/releases/download/v0.16.3/MediaPipeUnityPlugin-all.zip` | 524.073.269 B | — (`unzip -t`: OK, 0 erros; 1.859 arquivos, 709.842.531 B descomprimido) | Baixado e verificado; **não importado** (falta licença) |
| 4 | MediaPipe Unity Plugin — .unitypackage | **v0.16.3** (mesma release) | `.../releases/download/v0.16.3/MediaPipeUnity.0.16.3.unitypackage` | 289.085.202 B (exato do release) | `5c94738104bf27176b1503a4a0866405bd0c904c242100eff6e6bf6555942ac6` | Baixado e verificado (gzip/tar válido, 2.406 entradas; contém `mediapipe_c.dll` e `libmediapipe_c.so`) |
| 5 | face_detection_short_range.tflite | oficial Google, atual | `storage.googleapis.com/mediapipe-models/face_detector/blaze_face_short_range/float16/1/blaze_face_short_range.tflite` | **229.746 B** | `b4578f35940bf5a1a655214a1cce5cab13eba73c1297cd78e1a04c2380b0152f` | Baixado; magic `TFL3` OK; copiado para o projeto |
| 6 | face_landmark.tflite | oficial Google, atual | `storage.googleapis.com/mediapipe-assets/face_landmark.tflite` | **1.242.398 B** | `1055cb9d4a9ca8b8c688902a3a5194311138ba256bcc94e336d8373a5f30c814` | Baixado; magic `TFL3` OK; copiado para o projeto |
| 7 | iris_landmark.tflite | oficial Google, atual | `storage.googleapis.com/mediapipe-assets/iris_landmark.tflite` | **2.640.568 B** | `d1744d2a09c25f501d39eba4faff47e53ecca8852c5ce19bce8eeac39357521f` | Baixado; magic `TFL3` OK; copiado para o projeto |

**NADA veio do pacote do AICONTACT.** As libs nativas do plugin são as públicas dele (`Packages/com.github.homuler.mediapipe/Runtime/Plugins/`): `mediapipe_c.dll` 16.517.120 B (Windows), `libmediapipe_c.so` 39.598.552 B (Linux), `libmediapipe_c.dylib` 69.335.976 B (macOS) + `Google.Protobuf.dll`. O `mediapipe_c.dll` proprietário do AICONTACT **não** foi usado nem copiado.

### Atenção — tamanhos dos modelos vs o plano

O plano (§1, item 6–8) citava 222.634 / 1.212.479 / 2.539.984 B — os tamanhos da era do pacote do AICONTACT (MediaPipe antigo). Os arquivos baixados das fontes oficiais **atuais** são maiores (229.746 / 1.242.398 / 2.640.568 B). Isso é esperado: são as versões correntes do Google, compatíveis com o MediaPipe v0.10.20 que o plugin v0.16.3 usa. **Não é erro de download** — os 3 têm magic `TFL3` válido e SHA-256 registrado acima. Se a E1 quiser os bytes exatos da era dele, é decisão a registrar — o comportamento (mesmos grafos, mesmos índices de landmarks) não muda.

---

## 3. Unity Hub 3.22.6 — instalado, MAS NÃO RODA aqui

- Download: HTTP 200, `UnityHub-3.22.6-x86_64.AppImage` (ELF 64-bit). As URLs antigas (`.../hub/prod/UnityHub.AppImage` e `.../unityhub_amd64.deb`) dão **404** hoje; a URL válida veio da página oficial de Hub legado (`docs.unity.com/en-us/hub/install-legacy-hub`, link AppImage x86_64).
- Sem FUSE (`fusermount` ausente) → extraído com `--appimage-extract` (506 MB em `instalacao/squashfs-root/`).
- **Trava na inicialização (sempre, 3 tentativas, inclusive com `HOME` alternativo e `ELECTRON_DISABLE_SANDBOX=1`):**

```
Failed to load Bootstrap module: Error: EPERM: operation not permitted, chown
'/home/hatch/.config/unityhub/user-settings.json.e5b30c10-... '
    at Object.chownSync (node:fs:2216:11)
    at writeFileSync$1 (.../write-file-atomic-....js:215:7)
```

- Evidência: o mesmo `chown` feito à mão no shell (root) **funciona** no mesmo diretório; o processo Electron/Node do Hub não consegue — o container bloqueia `chown` para esse processo (mesma família de bloqueio do `swapon`, já registrado na memória 2026-12-05 ~16:31–16:33). Comando: `./unityhub --no-sandbox -- --headless --help` (o `--no-sandbox` é obrigatório como root: sem ele, `FATAL: Running as root without --no-sandbox is not supported`).
- Consequência: o Hub **não é usável aqui** (nem GUI, nem CLI headless). Contornado: Editor baixado direto do CDN oficial com o changeset confirmado (§2, item 2). A ativação de licença **não** passa pelo Hub — passa pelo Editor (§5).

---

## 4. Unity Editor 2022.3.62f1 — instalado e rodando (sem licença)

- **Extração — 1ª tentativa morta:** `tar -xJf` sem `--no-same-owner` tentou `chown` de cada arquivo para uid/gid 1000 (dono original do tarball) → `Operation not permitted` em **todos** os arquivos, 4,4 MB de stderr, processo morto por SIGTERM aos ~2,5 min (parcial: 4,0 GB, binário ausente).
- **2ª tentativa OK:** `tar --no-same-owner -xJf Unity-2022.3.62f1.tar.xz -C Unity-2022.3.62f1` → exit 0, 0 erros de ownership, 7,1 GB. Binário: `Unity-2022.3.62f1/Editor/Unity` (82.167.416 B).
- **Verificação da versão:**

```
$ ./Unity -version
2022.3.62f1
$ ./Unity -batchmode -nographics -quit -logFile /tmp/unity_version.log -version
2022.3.62f1
```

- `PlaybackEngines/` contém **só `LinuxStandaloneSupport`** — o Windows Build Support (Mono) **não** vem no tarball do Editor Linux (ver §6).

---

## 5. Licença — BLOQUEADOR H7 (parado aqui, por regra)

Tentativa de criar o projeto:

```
$ ./Unity -batchmode -nographics -createProject /home/hatch/workspace/prototipo-teste/teste-03/ContatoVisual -quit -logFile .../create_project.log
UNITY EXIT: 1
```

Trecho do log (`instalacao/create_project.log`):

```
[Licensing::Module] Trying to connect to existing licensing client channel...
[Licensing::Module] Successfully launched the LicensingClient (PId: 2205)
[Licensing::Client] Handshaking with LicensingClient:
  Version:                 1.16.2+bdef8f5
  ...
[Licensing::Module] Error: Access token is unavailable; failed to update
[Licensing::Client] Error: Code 500 while processing request (status: Unable to update licenses. Errors: No ULF license found.,Token not found in cache)
[Licensing::Client] Error: Code 404 while processing request (status: Found 0 entitlement groups and 0 free entitlements matching requested entitlement ids)
[Licensing::Module] Error: 'com.unity.editor.headless' was not found.
Pro License: NO
No valid Unity Editor license found. Please activate your license.
```

O LicensingClient **funciona** (lançou, conectou, handshake OK) — o que falta é a licença em si. **Nenhuma licença foi encontrada nem criada; nenhuma conta foi criada ou usada.**

**Passo dado (sem credencial):** arquivo de ativação manual gerado pelo próprio Editor:

```
$ ./Unity -batchmode -createManualActivationFile -logFile .../alf.log
ALF EXIT: 0
[Licensing::Module] Generating manual activation license file: .../Unity-2022.3.62f1/Editor/Unity_v2022.3.62f1.alf
[Licensing::Module] Manual activation license file successfully saved.
```

- `.alf` em `instalacao/Unity_v2022.3.62f1.alf` (813 B, cópia do original; XML com fingerprint da máquina: `Linux 7.0 Ubuntu 24.04 64bit`, usuário `root`).
- **Próximo passo (TRAVA — precisa de Unity ID):** subir o `.alf` em `https://license.unity3d.com/manual` (login com Unity ID) → baixar o `.ulf` → ativar com `./Unity -batchmode -manualLicenseFile <arquivo.ulf> -quit`. **Quem tiver a Unity ID faz isso; eu não peço, não uso e não invento credencial nenhuma.**
- Alternativa equivalente: abrir o Editor/Hub no PC do Tony (Windows, com a conta dele) e ativar lá — o projeto é portátil.

---

## 6. Windows Build Support (Mono) — NÃO EXISTE como tarball para host Linux

Testado (HEAD e GET com range — os dois dão o mesmo):

| URL testada | Resultado |
|---|---|
| `.../4af31df58517/LinuxEditorTargetInstaller/UnitySetup-Windows-Mono-Support-for-Editor-2022.3.62f1.tar.xz` | **404** |
| `.../4af31df58517/LinuxEditorTargetInstaller/UnitySetup-Windows-Support-for-Editor-2022.3.62f1.tar.xz` | **404** |
| `.../4af31df58517/LinuxEditorTargetInstaller/UnitySetup-Windows-Mono-Support-for-Editor-2022.3.62f1.pkg` | **404** |
| `.../5360b7cd7953/LinuxEditorTargetInstaller/UnitySetup-Windows-Mono-Support-for-Editor-6000.0.64f1.tar.xz` (teste de padrão, versão atual) | **404** |
| `.../5360b7cd7953/LinuxEditorTargetInstaller/UnitySetup-Windows-IL2CPP-Support-for-Editor-6000.0.64f1.tar.xz` | **404** |
| `.../4af31df58517/MacEditorTargetInstaller/UnitySetup-Windows-Mono-Support-for-Editor-2022.3.62f1.pkg` | **200** (existe — é o .pkg macOS) |

O metadado oficial do Hub (`public-cdn.cloud.unity3d.com/hub/prod/releases-linux.json`) lista o módulo `windows-mono` apontando para o **.pkg macOS** (`MacEditorTargetInstaller/...`, destino `{UNITY_PATH}/Editor/Data/PlaybackEngines/WindowsStandaloneSupport`, 309.445.627 B p/ 6000.0.64f1) — ou seja, a Unity não publica o módulo Windows como `.tar.xz` para host Linux.

**Caminho documentado para a E6/E7 (não tentado aqui — é trabalho de build Windows, não de ambiente):** baixar o `.pkg` macOS, extrair o `Payload` (xar + gzip/cpio) e colocar o conteúdo em `Editor/Data/PlaybackEngines/WindowsStandaloneSupport/` — os arquivos de dentro são os binários do player Windows + DLLs gerenciadas, independentes de host. A validar quando houver Editor licenciado. **Sem o módulo, o build do player Windows não existe neste servidor — vai para a lista do E7/E8.**

---

## 7. Projeto — esqueleto criado (sem Editor licenciado, é o máximo honesto)

`~/workspace/prototipo-teste/teste-03/ContatoVisual/`:

```
ContatoVisual/
├── Assets/
│   ├── Scripts/                 (vazio — NENHUM script do programa escrito, por ordem 16:18)
│   ├── Scenes/                  (vazio — Main Scene será criada pelo Editor licenciado)
│   └── StreamingAssets/
│       └── mediapipe/
│           ├── face_detection_short_range.tflite   (229.746 B)
│           ├── face_landmark.tflite                (1.242.398 B)
│           └── iris_landmark.tflite                (2.640.568 B)
└── ProjectSettings/
    └── ProjectVersion.txt       (m_EditorVersion: 2022.3.62f1 / m_EditorVersionWithRevision: 2022.3.62f1 (4af31df58517))
```

**Não existe ainda** (só o Editor licenciado gera): `Library/`, `ProjectSettings/ProjectSettings.asset`, `Packages/manifest.json`, `Assets/Scenes/Main Scene.unity`, `.meta` dos assets. **Nenhum arquivo foi escrito à mão para fingir que o projeto foi criado pelo Editor** — a `Main Scene` e o resto nascem no primeiro open licenciado (`File > New Scene`, salvar como `Main Scene` em `Assets/Scenes/`). O backend será Mono (D8) — a escolha é feita nas `Project Settings > Player` no primeiro open (o padrão do Editor 2022.3 Linux já é Mono para Windows Standalone).

---

## 8. Verificação de compilação — NÃO EXECUTADA (bloqueada por H7)

O comando que a E0 rodaria (e que fica pronto para rodar após a ativação) é:

```
./Unity -batchmode -nographics -projectPath ~/workspace/prototipo-teste/teste-03/ContatoVisual -importPackage ~/workspace/prototipo-teste/teste-03/instalacao/MediaPipeUnity.0.16.3.unitypackage -quit -logFile ~/workspace/prototipo-teste/teste-03/instalacao/import_plugin.log
./Unity -batchmode -nographics -projectPath ~/workspace/prototipo-teste/teste-03/ContatoVisual -quit -logFile ~/workspace/prototipo-teste/teste-03/instalacao/compile_check.log
```

(sem `-executeMethod` — só abrir/importar já força a compilação dos scripts; erros aparecem no log). **Não rodei nenhum dos dois: sem licença o Editor sai com exit 1 antes de tocar no projeto** (§5). A importação do plugin é o primeiro passo após a licença, antes de qualquer código.

Risco adicional registrado: com 143–727 MiB de RAM livre, a primeira importação do plugin (pacote grande, 412 MB descomprimido) pode esbarrar em RAM/swap — a registrar com números quando acontecer.

---

## 9. Regras cumpridas

- **Sem pagamento:** nada comprado, nada de trial/assinatura; Unity Personal é grátis (receita US$ 0) — mas a ativação dele exige conta, e aí paramos.
- **Nada copiado do AICONTACT:** código, DLLs, imagens, textos, assets ou executável — nada. Modelos e plugin vieram das fontes oficiais públicas (§2). O `mediapipe_c.dll` que o plugin traz é o build público do homuler, não o dele.
- **Nada de credenciais:** nenhuma conta criada, nenhuma senha/token usada ou pedida.
- **Nada apagado fora de `teste-03/`; nada ao GitHub.**
- **Nenhum código do programa escrito** (ordem 16:18 — segurar o código Unity até a decisão da pilha; a decisão Unity vs Rust está pendente da frente de avaliação do Rust).

## 10. O que vai para o E7 / próximos passos

| # | Item | Onde fecha |
|---|---|---|
| H7 | Ativação da licença Unity Personal (Unity ID) — `.alf` pronto em `instalacao/Unity_v2022.3.62f1.alf` | Silvio (conta dele) ou PC do Tony |
| H1 | Abrir a interface do Editor / ver a janela do programa | Sem GPU aqui; PC do Tony (E8) — ou batchmode aqui após a licença |
| H2 | Importar o plugin, abrir o projeto, compilar scripts | Após H7, neste servidor (batchmode) |
| H3 | Windows Build Support (Mono) — instalar via extração do .pkg macOS (§6) | Após H7; build Windows validado no E6/E7 |
| H4 | Teste ao vivo / webcam / p90 final | Só no PC do Tony (E8) — A16 |

## 11. Arquivos desta etapa

- Este relatório: `~/workspace/prototipo-teste/teste-03/RELATORIO_E0.md`
- Instalação: `~/workspace/prototipo-teste/teste-03/instalacao/` — Editor (`Unity-2022.3.62f1/`, 7,1 GB), tarball, Hub AppImage + extração, plugin (`.zip` + `.unitypackage`), 3 `.tflite`, `.alf`, logs (`create_project.log`, `alf.log`, `extract.log`)
- Projeto (esqueleto): `~/workspace/prototipo-teste/teste-03/ContatoVisual/`

*E0 encerrada 2026-12-05 ~20:00 como "ambiente pronto até o limite sem conta" — o travamento é H7 (licença), não falha escondida.*
