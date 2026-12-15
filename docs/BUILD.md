# Build / Compilación

## English

Requirements: Rust 1.100.1 (`x86_64-pc-windows-msvc`), Visual Studio 2022 C++ Build Tools, and a Windows SDK. From `asi/` run:

```powershell
cargo test --locked --release
cargo build --locked --release
Copy-Item target/release/vi_radio.dll ../dist/apple_radio.asi
```

Build the Windows control panel from the repository root with Windows PowerShell and .NET Framework 4:

```powershell
./tools/build-controls.ps1
```

## Español

Requisitos: Rust 1.100.1 (`x86_64-pc-windows-msvc`), herramientas C++ de Visual Studio 2022 y Windows SDK. Desde `asi/`, ejecuta los comandos anteriores. Para compilar el panel, ejecuta `./tools/build-controls.ps1` desde la raíz con Windows PowerShell y .NET Framework 4.

## RC ZIP

From the repository root in PowerShell 7, run each step only if the preceding one succeeds. The packaging step replaces the two compiled files in `dist/` and writes the ZIP and checksum list to `out/`. Verify each build against its own list because build timestamps can differ.

Desde la raíz en PowerShell 7, continúa solo si el paso anterior tuvo éxito. El empaquetado reemplaza los dos binarios de `dist/` y escribe el ZIP y sus sumas en `out/`. Verifica cada compilación con su propia lista porque pueden variar las marcas de tiempo.

```powershell
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=/build"
Set-Location asi
cargo test --locked --release
cargo build --locked --release
Set-Location ..
./tools/package.ps1
```
