@echo off
REM build.bat — compila o filtro DirectShow "Contato Visual Virtual Camera"
REM (UnityCapture com o nosso patch) no Windows.
REM
REM Pre-requisitos: Visual Studio 2022 com "Desenvolvimento para desktop
REM com C++" + Windows 10 SDK; o UnityCapture clonado no commit verificado
REM e o patch aplicado (ver PATCH_CONTATO_VISUAL.md).
REM
REM Uso: a partir da pasta do UnityCapture clonado (onde esta este .bat
REM junto com a pasta Source):
REM     build.bat
REM
REM Saidas:
REM     Source\Build\Release-UnityCaptureFilter64\UnityCaptureFilter64.dll
REM     Source\Build\Release-UnityCaptureFilter32\UnityCaptureFilter32.dll
REM Renomear as copias de distribuicao para ContatoVisualCam64.dll e
REM ContatoVisualCam32.dll (so o nome do arquivo; o conteudo e o mesmo).
REM
REM O projeto original e VS 2013 (toolsets v110-v141). No VS 2022 o
REM MSBuild precisa do toolset v143 (forçado aqui com /p:PlatformToolset).
REM Se falhar, abrir o .sln no Visual Studio e deixar ele retargetar, ou
REM instalar o toolset v141 ("MSVC v141 - VS 2017 C++ x64/x86 build tools").

setlocal
set "SLN=%~dp0Source\UnityCaptureFilter.sln"
if not exist "%SLN%" (
    echo Nao achei %SLN%
    echo Rode este .bat a partir da pasta do UnityCapture clonado.
    exit /b 1
)

REM Acha o MSBuild do VS 2022 (Community, Professional ou Enterprise).
set "MSBUILD="
for %%E in (Community Professional Enterprise BuildTools) do (
    if exist "%ProgramFiles%\Microsoft Visual Studio\2022\%%E\MSBuild\Current\Bin\MSBuild.exe" (
        set "MSBUILD=%ProgramFiles%\Microsoft Visual Studio\2022\%%E\MSBuild\Current\Bin\MSBuild.exe"
    )
)
if "%MSBUILD%"=="" (
    where msbuild >nul 2>nul
    if %errorlevel%==0 set "MSBUILD=msbuild"
)
if "%MSBUILD%"=="" (
    echo MSBuild nao encontrado. Instale o Visual Studio 2022 com C++.
    exit /b 1
)
echo Usando: %MSBUILD%

"%MSBUILD%" "%SLN%" /p:Configuration=Release /p:Platform=x64 /p:PlatformToolset=v143 /m
if %errorlevel% neq 0 (
    echo Falhou a build x64. Tente abrir o .sln no Visual Studio e retargetar.
    exit /b 1
)
"%MSBUILD%" "%SLN%" /p:Configuration=Release /p:Platform=Win32 /p:PlatformToolset=v143 /m
if %errorlevel% neq 0 (
    echo Falhou a build Win32. A x64 (obrigatoria) ja esta pronta; a Win32 e opcional.
    exit /b 1
)

echo.
echo OK. DLLs em:
echo   Source\Build\Release-UnityCaptureFilter64\UnityCaptureFilter64.dll
echo   Source\Build\Release-UnityCaptureFilter32\UnityCaptureFilter32.dll
echo Renomeie as copias para ContatoVisualCam64.dll / ContatoVisualCam32.dll
echo e rode instalar.bat como administrador.
endlocal
