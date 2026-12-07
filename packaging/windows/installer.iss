#define MyAppName "Gia Lô"
#define MyAppFullName "Gia Lô"
; Sentinel default: CI injects the real version from Cargo.toml at build time via
;   packaging/package-local.ps1
; A local build without that flag intentionally gets 0.0.0 instead of a stale version.
#ifndef MyAppVersion
#define MyAppVersion "0.0.0"
#endif
#define MyAppPublisher "Phạm Đức Hiếu"
#define MyAppURL "https://github.com/phamduchieu3112/hz"
#define MyAppExeName "hz.exe"
#ifndef VCRuntimeDir
#error VCRuntimeDir must point to the Visual Studio x64 redistributable CRT directory. Run packaging/package-local.ps1.
#endif
#if !FileExists(VCRuntimeDir + "\vcruntime140.dll")
#error VCRuntimeDir does not contain vcruntime140.dll.
#endif

[Setup]
AppId={{8F9E3B2A-6C4D-4E1F-9A7B-5D2C8E4F1A3B}
AppName={#MyAppName}
AppVerName={#MyAppFullName} v{#MyAppVersion}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
; Preserve the existing install directory, which also holds user data.
DefaultDirName={localappdata}\Programs\Hz
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\dist
OutputBaseFilename=Gia Lô-Setup-v{#MyAppVersion}
SetupIconFile=..\..\src\assets\app_icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppFullName}
; Use standard ZIP/DEFLATE non-solid packaging instead of solid LZMA2 streams and
; embed complete PE VersionInfo metadata so unsigned Inno Setup installers do not
; trigger Microsoft Defender ML Trojan false positives (#58).
Compression=zip/9
SolidCompression=no
SignedUninstaller=no
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppFullName} - Native Rust Zalo Desktop Client Installer
VersionInfoTextVersion={#MyAppVersion}
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}.0
VersionInfoCopyright=Copyright (C) 2026 Phạm Đức Hiếu (MIT OR Apache-2.0)
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
CloseApplicationsFilter=hz.exe,ffmpeg.exe
RestartApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
; App-local deployment preserves per-user installs and works offline.
Source: "{#VCRuntimeDir}\*.dll"; DestDir: "{app}"
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\docs\assets\app_icon_512.png"; DestDir: "{app}\docs\assets"; Flags: ignoreversion
Source: "..\..\docs\assets\security-vi.svg"; DestDir: "{app}\docs\assets"; Flags: ignoreversion
Source: "..\..\docs\assets\warning-vi.svg"; DestDir: "{app}\docs\assets"; Flags: ignoreversion
Source: "..\..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
#ifdef FfmpegPath
Source: "{#FfmpegPath}"; DestDir: "{app}"; DestName: "ffmpeg.exe"; Flags: ignoreversion
#endif

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
