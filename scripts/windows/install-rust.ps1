param(
    [string]$Msys2Root = "C:\msys64"
)
winget install MSYS2.MSYS2
& (Join-Path $Msys2Root "usr/bin/bash.exe") -lc "pacman -S --needed mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf"
