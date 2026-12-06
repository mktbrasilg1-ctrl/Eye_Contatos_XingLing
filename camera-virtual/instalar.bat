@echo off
REM instalar.bat — instala a "Contato Visual Virtual Camera" no Windows.
REM
REM Copia as DLLs para C:\Program Files\ContatoVisual\ e registra com
REM regsvr32. Precisa de administrador (o script pede elevação UAC
REM sozinho, como o Install.bat do UnityCapture).
REM
REM Uso: colocar ContatoVisualCam64.dll (e ContatoVisualCam32.dll, se
REM houver) na mesma pasta deste .bat e rodar. Depois de instalar,
REM REINICIAR o Zoom/Teams/Meet — eles só enumeram as câmeras ao abrir.
REM Para remover: desinstalar.bat.
REM
REM O nome registrado é "Contato Visual Virtual Camera" (o padrão do
REM nosso patch). Para registrar com outro nome sem recompilar:
REM     regsvr32 "ContatoVisualCam64.dll" "/i:UnityCaptureName=Outro Nome"

:: BatchGotAdmin (como o Install.bat do UnityCapture)
:-------------------------------------
REM  --> Check for permissions
>nul 2>&1 "%SYSTEMROOT%\system32\cacls.exe" "%SYSTEMROOT%\system32\config\system"

REM --> If error flag set, we do not have admin.
if '%errorlevel%' NEQ '0' (
    echo Requesting administrative privileges...
    goto UACPrompt
) else ( goto gotAdmin )

:UACPrompt
    echo Set UAC = CreateObject^("Shell.Application"^) > "%temp%\getadmin.vbs"
    set params = %*:"=""
    echo UAC.ShellExecute "cmd.exe", "/c %~s0 %params%", "", "runas", 1 >> "%temp%\getadmin.vbs"

    "%temp%\getadmin.vbs"
    del "%temp%\getadmin.vbs"
    exit /B

:gotAdmin
    pushd "%CD%"
    CD /D "%~dp0"
    set "DESTINO=%ProgramFiles%\ContatoVisual"
    if not exist "%DESTINO%" mkdir "%DESTINO%"
    if exist "ContatoVisualCam64.dll" (
        copy /Y "ContatoVisualCam64.dll" "%DESTINO%\ContatoVisualCam64.dll"
        regsvr32 /s "%DESTINO%\ContatoVisualCam64.dll"
        if %errorlevel% neq 0 (
            echo ERRO ao registrar a DLL 64 bits. Veja o aviso do regsvr32.
            exit /b 1
        )
        echo Registrada (64 bits): Contato Visual Virtual Camera
    ) else (
        echo AVISO: ContatoVisualCam64.dll nao encontrada nesta pasta.
    )
    if exist "ContatoVisualCam32.dll" (
        copy /Y "ContatoVisualCam32.dll" "%DESTINO%\ContatoVisualCam32.dll"
        regsvr32 /s "%DESTINO%\ContatoVisualCam32.dll"
        if %errorlevel% neq 0 (
            echo ERRO ao registrar a DLL 32 bits.
            exit /b 1
        )
        echo Registrada (32 bits): Contato Visual Virtual Camera
    ) else (
        echo Sem DLL 32 bits — so apps 64 bits vao ver a camera (Zoom/Teams/Chrome atuais sao 64 bits).
    )
    echo.
    echo OK. Reinicie o Zoom/Teams/Meet para a camera aparecer na lista.
    echo Validacao: python validar_camera.py
:--------------------------------------
