@echo off
title Compilando Mi Escritorio Remoto (Portable)

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo [ERROR] Rust ^(cargo^) no esta instalado en este equipo.
    echo Descargalo desde https://rustup.rs/ y vuelve a ejecutar este archivo.
    pause
    exit /b 1
)

echo ==========================================
echo 1. Configurando compilador GNU ^(sin Visual Studio^)...
echo ==========================================
call rustup toolchain install stable-x86_64-pc-windows-gnu
call rustup default stable-x86_64-pc-windows-gnu

echo ==========================================
echo 2. Instalando dependencias de interfaz...
echo ==========================================
call npm install

echo ==========================================
echo 3. Compilando binario .exe portable...
echo ==========================================
call npm run tauri build -- --no-bundle

if %errorlevel% neq 0 (
    echo [ERROR] Fallo la compilacion. Revisa los mensajes anteriores.
    pause
    exit /b %errorlevel%
)

echo ==========================================
echo COMPILACION EXITOSA
echo Tu archivo portable esta en:
echo src-tauri\target\release\mi-escritorio-remoto.exe
echo ==========================================
explorer "src-tauri\target\release"
pause
