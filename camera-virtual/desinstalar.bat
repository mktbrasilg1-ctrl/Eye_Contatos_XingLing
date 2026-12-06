@echo off
REM desinstalar.bat — remove a "Contato Visual Virtual Camera" do Windows.
REM
REM Desregistra as DLLs com regsvr32 /u e apaga os arquivos de
REM C:\Program Files\ContatoVisual\. Precisa de administrador (pede
REM elevação UAC sozinho). Sem isso, sobra uma câmera "fantasma" na
REM lista do Zoom. Depois de desinstalar, reiniciar o Zoom/Teams/Meet.

:: BatchGotAdmin (como o Uninstall.bat do UnityCapture)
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
    if exist "%DESTINO%\ContatoVisualCam64.dll" (
        regsvr32 /s /u "%DESTINO%\ContatoVisualCam64.dll"
        del "%DESTINO%\ContatoVisualCam64.dll"
        echo Desregistrada (64 bits).
    )
    if exist "%DESTINO%\ContatoVisualCam32.dll" (
        regsvr32 /s /u "%DESTINO%\ContatoVisualCam32.dll"
        del "%DESTINO%\ContatoVisualCam32.dll"
        echo Desregistrada (32 bits).
    )
    echo.
    echo OK. A camera "Contato Visual Virtual Camera" nao deve mais aparecer.
    echo Reinicie o Zoom/Teams/Meet para a lista atualizar.
:--------------------------------------
