; Inno Setup script for ShareCursor — produces a one-click Windows installer.
;
; Build (on Windows, after `cargo build --release --features tray,gui`):
;   iscc /DMyAppVersion=0.6.0 packaging\windows\sharecursor.iss
;
; Output: packaging\windows\Output\ShareCursor-Setup-<version>.exe

#ifndef MyAppVersion
  #define MyAppVersion "0.6.0"
#endif
#define MyAppName "ShareCursor"
#define MyAppPublisher "ShareCursor"
#define MyAppExeName "sharecursor.exe"
#define MyAppURL "https://sharecursor.com/"

[Setup]
AppId={{9F5B2C31-4E8A-4C1F-9A2D-7B3E6C1A0D42}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}support.html
AppUpdatesURL=https://github.com/eddielee214/ShareCursor-zh/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
; Install for the current user only → no admin prompt (nicer UX).
PrivilegesRequired=lowest
OutputDir=Output
OutputBaseFilename=ShareCursor-zh-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=sharecursor.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "附加快捷方式"
Name: "startupicon"; Description: "登录时自动启动 ShareCursor"; GroupDescription: "开机启动"; Flags: unchecked

[Files]
Source: "..\..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\卸载 {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
Name: "{userstartup}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: startupicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "立即运行 {#MyAppName}"; Flags: nowait postinstall skipifsilent
