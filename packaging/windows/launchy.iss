[Setup]
AppName=Launchy
AppVersion=0.1.0
DefaultDirName={autopf}\Launchy
DefaultGroupName=Launchy
OutputBaseFilename=Launchy-Setup
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64

[Files]
Source: ".\dist\*"; DestDir: "{app}"; Flags: recursesubdirs

[Icons]
Name: "{group}\Launchy"; Filename: "{app}\launchy.exe"
Name: "{autodesktop}\Launchy"; Filename: "{app}\launchy.exe"
