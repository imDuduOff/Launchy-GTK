param(
    [string]$Msys2Root = "C:\msys64"
)
$RepoPath = (Resolve-Path (Join-Path $PSScriptRoot "../..")).Path
$MsysPath = $RepoPath.Replace("\", "/").Replace("C:", "/c").Replace("D:", "/d")
& (Join-Path $Msys2Root "usr/bin/bash.exe") -lc "cd $MsysPath && cargo build --release --locked -p launchy-gtk -p launchy-cli -p launchy-gamecheck"
New-Item -ItemType Directory -Force -Path .\dist | Out-Null
Copy-Item .\target\release\launchy.exe .\dist\launchy.exe
Copy-Item .\target\release\launchy-cli.exe .\dist\launchy-cli.exe
Copy-Item .\target\release\launchy-gamecheck.exe .\dist\launchy-gamecheck.exe
