@echo off
REM rodar_e7.bat — roda a medição do teste ao vivo (E7) no PC do Tony.
REM
REM Uso: duplo clique, ou no terminal:
REM     rodar_e7.bat
REM
REM Procura o Python do projeto nesta ordem:
REM   1. .venv do programa (programa\.venv) — o que o Tony instala
REM      com o instalar.bat (ver programa\INSTALACAO.md);
REM   2. python do PATH.
REM
REM Mede 60 s por fase (loop direto + programa completo com janela) e
REM salva o JSON em teste-ao-vivo\resultados\e7_<data-hora>.json.
REM O Tony manda esse arquivo de volta. Para medir mais tempo:
REM     rodar_e7.bat 120

setlocal
set "SEGUNDOS=%~1"
if "%SEGUNDOS%"=="" set "SEGUNDOS=60"

set "PY="
REM 1. .venv do programa (criado por programa\instalar.bat).
if exist "%~dp0..\programa\.venv\Scripts\python.exe" (
    set "PY=%~dp0..\programa\.venv\Scripts\python.exe"
)
REM 2. python do PATH (se o .venv ja estiver ativado ou o Python do
REM    projeto for o padrao da maquina).
if "%PY%"=="" set "PY=python"

echo Usando: %PY%
"%PY%" "%~dp0medir_e7.py" --segundos %SEGUNDOS%
echo.
echo Se deu tudo certo, o JSON esta em teste-ao-vivo\resultados\
echo Mande o arquivo de volta (e o que voce viu na tela).
pause
endlocal
