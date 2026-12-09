# Zavrex Bedrock Launcher

Launcher nativo para Linux para iniciar **Minecraft Bedrock** usando `mcpelauncher`.

- Hecho con **Rust + C++ + GTK4**
- Proyecto de **Zavrex Tonal / IXTELAVAR S.A.S.**
- **No oficial**: no está afiliado ni respaldado por Mojang, Microsoft o Minecraft.

## Importante

- Minecraft Bedrock no tiene cliente oficial nativo para Linux.
- Este launcher **no incluye** el juego ni archivos de Mojang/Microsoft.
- Necesitas una **copia legítima** de Minecraft Bedrock y `mcpelauncher` instalado.
- Este proyecto lanza el backend nativo de `mcpelauncher` en Linux (no usa contenedor Android).

## Requisitos

- Linux
- GTK4 runtime
- Uno de estos backends:
  - `mcpelauncher-ui-qt`
  - `mcpelauncher-client`
  - Flatpak: `io.mrarm.mcpelauncher`

### Instalar backend recomendado (Flatpak)

```bash
flatpak install flathub io.mrarm.mcpelauncher
```

## Compilar

```bash
cargo build --release
```

El binario queda en:

```bash
target/release/zavrex-bedrock-launcher
```

## Ejecutar

```bash
./target/release/zavrex-bedrock-launcher
```

## Estructura

- `src/main.rs` — interfaz gráfica (Rust/GTK4)
- `cpp/backend.cpp` — detección y lanzamiento del backend (C++)
- `build.rs` — integra la compilación de C++ con Rust

## CLI

También incluye modo rápido por terminal:

```bash
./target/release/zavrex-bedrock-launcher --check
./target/release/zavrex-bedrock-launcher --help
./target/release/zavrex-bedrock-launcher --version
```

## Créditos y referencias

- Proyecto inspirado por el ecosistema de launchers para Bedrock en Linux.
- Referencia consultada: [BedrockOnLinux (MIT)](https://github.com/Wyze3306/BedrockOnLinux) por ideas de UX/documentación (sin copiar código del juego ni binarios propietarios).
- Backend recomendado: [mcpelauncher](https://mcpelauncher.readthedocs.io/).

## Licencia

MIT. Ver `LICENSE`.
