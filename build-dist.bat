@echo off
rem Gera o pacote do servidor em dist\windows-servidor\: vmsserver.exe, as DLLs
rem do FFmpeg e do ONNX e o modelo (de server\runtime\).
rem
rem O app (Windows e Android) e publicado pela IDE do Aylis, em client\dist.
setlocal
cd /d "%~dp0"
cargo build --release -p vmsserver || exit /b 1
if exist dist\windows-servidor rmdir /s /q dist\windows-servidor
mkdir dist\windows-servidor || exit /b 1
copy /y target\release\vmsserver.exe dist\windows-servidor\ >nul || exit /b 1
copy /y server\runtime\* dist\windows-servidor\ >nul || exit /b 1
echo.
echo Pacote em %~dp0dist
dir /s /b dist
