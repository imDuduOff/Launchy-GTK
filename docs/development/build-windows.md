# Build Windows

Utilisez un environnement MSYS2 UCRT avec Rust, GTK4 et pkgconf.

```powershell
winget install MSYS2.MSYS2
C:\msys64\usr\bin\bash.exe -lc "pacman -S --needed mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf"
```

Depuis ce shell :

```bash
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```
