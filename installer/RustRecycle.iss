#define AppName "RustRecycle"
#define AppVersion "0.1.0"
[Setup]
AppId=RustRecycle
AppName={#AppName}
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\RustRecycle
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=RustRecycle-0.1.0-Setup-x64
UninstallDisplayIcon={app}\rustrecycle.exe
Compression=lzma2
SolidCompression=yes
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\rustrecycle.exe"; DestDir: "{app}"; Flags: ignoreversion
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
[Icons]
Name: "{autoprograms}\RustRecycle"; Filename: "{app}\rustrecycle.exe"
Name: "{autodesktop}\RustRecycle"; Filename: "{app}\rustrecycle.exe"; Tasks: desktopicon
