param(
    [string]$Msys2Root = "C:\msys64"
)
$RepoPath = (Resolve-Path (Join-Path $PSScriptRoot "../..")).Path
$MsysPath = $RepoPath.Replace("\", "/").Replace("C:", "/c").Replace("D:", "/d")
& (Join-Path $Msys2Root "usr/bin/bash.exe") -lc "cd $MsysPath && cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck"
