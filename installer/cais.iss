; Script do Instalador Windows (Inno Setup 6) — Cais Messenger

#define MyAppName "Cais Messenger"
#define MyAppVersion "0.2.0"
#define MyAppPublisher "Alef De Araujo Dias"
#define MyAppExeName "cais-messenger.exe"

[Setup]
AppId={{8F4C2E91-7B3A-4D5E-9A12-6C8E4F1B2D30}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppCopyright=Copyright (C) 2026 {#MyAppPublisher}
VersionInfoCompany={#MyAppPublisher}
DefaultDirName={autopf}\Cais Messenger
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=..\dist-installer
OutputBaseFilename=Cais-Messenger-Setup-{#MyAppVersion}
SetupIconFile=..\design\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=no
InfoBeforeFile=LEIA-ME-ANTES.txt
InfoAfterFile=LEIA-ME-DEPOIS.txt
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
; Libera a porta 47800/TCP e o executável (TCP/UDP para chamadas) apenas em redes locais (domain,private)
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""Cais Messenger"" dir=in action=allow protocol=TCP localport=47800 profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "Configurando regra de firewall (porta 47800/TCP)..."
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""Cais Messenger (app)"" dir=in action=allow program=""{app}\{#MyAppExeName}"" enable=yes profile=domain,private"; Flags: runhidden waituntilterminated; StatusMsg: "Configurando regra de firewall do aplicativo (chamadas)..."
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Remove as duas regras de firewall criadas na instalação (sem falhar se não existirem)
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""Cais Messenger"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallRule"
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""Cais Messenger (app)"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallAppRule"

