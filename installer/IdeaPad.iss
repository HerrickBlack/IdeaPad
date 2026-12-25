; Inno Setup installer for IdeaPad 0.1.2
#ifndef AppVersion
  #define AppVersion "0.1.2"
#endif

[Setup]
AppId={{B35F9E4A-1CB9-4C91-9A2F-5E6C0E9A1007}
AppName=IdeaPad
AppVersion={#AppVersion}
AppPublisher=HerrickBlack
AppPublisherURL=https://github.com/HerrickBlack/IdeaPad
AppSupportURL=https://github.com/HerrickBlack/IdeaPad/issues
DefaultDirName={autopf}\IdeaPad
DefaultGroupName=IdeaPad
UninstallDisplayIcon={app}\IdeaPad.exe
OutputDir=..\dist
OutputBaseFilename=IdeaPad-{#AppVersion}-Setup
Compression=lzma2
SolidCompression=yes
SetupIconFile=..\icon.ico
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest

[Files]
Source: "..\target\release\IdeaPad.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\IdeaPad"; Filename: "{app}\IdeaPad.exe"; IconFilename: "..\icon.ico"
Name: "{autodesktop}\IdeaPad"; Filename: "{app}\IdeaPad.exe"; IconFilename: "..\icon.ico"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Run]
Filename: "{app}\IdeaPad.exe"; Description: "Launch IdeaPad"; Flags: nowait postinstall skipifsilent
