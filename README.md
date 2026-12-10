# Mi Escritorio Remoto (Rust + Tauri + WebRTC)

## 1. Compilar el `.exe` portable en Windows (sin permisos de administrador)
1. Asegúrate de tener instalados **Node.js** y **Rust** (`https://rustup.rs/`).
2. Descomprime este `.zip` en una carpeta nueva y limpia.
3. Entra en la carpeta `desktop-app/`.
4. Haz doble clic en **`compilar.bat`** (ya incluye saltos de línea de Windows y configura automáticamente el compilador GNU para no necesitar Visual Studio).
5. Al terminar, tu ejecutable portable estará en:
   `desktop-app/src-tauri/target/release/mi-escritorio-remoto.exe`

*(Si prefieres compilarlo a mano, abre `cmd` dentro de `desktop-app/` y ejecuta:)*
```bat
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
npm install
npm run tauri build -- --no-bundle
```

## 2. Desplegar el servidor en tu VPS (Docker + Coturn)
1. Edita `coturn/turnserver.conf` y sustituye `TU_IP_PUBLICA_VPS` por la IP real de tu servidor (y cambia la contraseña si lo deseas).
2. Abre los puertos en tu firewall: `8080/tcp`, `3478/tcp`, `3478/udp`, `49152-49252/udp`.
3. Ejecuta:
   ```bash
   docker compose up -d --build
   ```
