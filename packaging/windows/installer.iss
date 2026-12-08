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

#ifndef PayloadBytes
  #define _RootDir AddBackslash(SourcePath) + "..\..\"
  #define _TotalPayloadBytes 0
  #define _AddSize(str Path) Local[0] = FileSize(Path), Local[0] > 0 ? (_TotalPayloadBytes = _TotalPayloadBytes + Local[0]) : 0
  #expr _AddSize(_RootDir + "target\release\" + MyAppExeName)
  #expr _AddSize(_RootDir + "README.md")
  #expr _AddSize(_RootDir + "docs\assets\app_icon_512.png")
  #expr _AddSize(_RootDir + "docs\assets\security-vi.svg")
  #expr _AddSize(_RootDir + "docs\assets\warning-vi.svg")
  #expr _AddSize(_RootDir + "LICENSE-MIT")
  #expr _AddSize(_RootDir + "LICENSE-APACHE")
  #ifdef FfmpegPath
    #expr _AddSize(FfmpegPath)
  #endif
  #define _CrtHandle FindFirst(AddBackslash(VCRuntimeDir) + "*.dll", 0)
  #define _CrtOk 1
  #sub _AddCrtDll
    #define _CrtName FindGetFileName(_CrtHandle)
    #if _CrtName != "." && _CrtName != ".."
      #expr _AddSize(AddBackslash(VCRuntimeDir) + _CrtName)
    #endif
  #endsub
  #if _CrtHandle
    #for {_CrtOk = 1; _CrtOk; _CrtOk = FindNext(_CrtHandle)} _AddCrtDll
    #expr FindClose(_CrtHandle)
  #endif
  #define PayloadBytes Str(_TotalPayloadBytes)
  #undef _RootDir
  #undef _TotalPayloadBytes
  #undef _AddSize
  #undef _CrtHandle
  #undef _CrtOk
  #undef _CrtName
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
; Fallback only; FindInstallDrive selects the largest writable non-C fixed drive.
DefaultDirName={localappdata}\Programs\Hz
DefaultGroupName={#MyAppName}
DisableDirPage=no
AllowRootDirectory=no
UsePreviousAppDir=yes
UsePreviousLanguage=no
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
WizardSizePercent=145,125
WizardImageFile=installer-wizard-side.bmp
WizardSmallImageFile=installer-wizard-small.bmp
WizardImageStretch=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
CloseApplicationsFilter=hz.exe,ffmpeg.exe
RestartApplications=yes

[Languages]
Name: "vietnamese"; MessagesFile: "compiler:Default.isl,gia-lo-installer-vi.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
FixedDriveSpace=Available space on local fixed drives
DriveSpaceLine=%1   %2 GB free
DriveSpaceLineDisallowed=%1   %2 GB free (not allowed)
DriveSpaceUnavailable=No fixed-drive space information is available.
DriveCNotAllowed=Installing to drive C: is not allowed. Please choose a folder on another drive (for example, D:\Gia Lô).
InstallPathTooLong=Choose a shorter installation folder. The complete folder path can be at most %1 characters.
EstimatedRemaining=%1 min %2 sec

english.FixedDriveSpace=Available space on local fixed drives
english.DriveSpaceLine=%1   %2 GB free
english.DriveSpaceLineDisallowed=%1   %2 GB free (not allowed)
english.DriveSpaceUnavailable=No fixed-drive space information is available.
english.DriveCNotAllowed=Installing to drive C: is not allowed. Please choose a folder on another drive (for example, D:\Gia Lô).
english.InstallPathTooLong=Choose a shorter installation folder. The complete folder path can be at most %1 characters.
english.LegacyDataDirectoryError=Gia Lô could not select your previous data folder. Your saved data is still in %1.
english.EstimatedRemaining=%1 min %2 sec

vietnamese.FixedDriveSpace=Dung lượng còn trống trên các ổ đĩa cố định
vietnamese.DriveSpaceLine=%1   còn %2 GB
vietnamese.DriveSpaceLineDisallowed=%1   còn %2 GB (không được dùng)
vietnamese.DriveSpaceUnavailable=Không đọc được dung lượng của ổ đĩa cố định.
vietnamese.DriveCNotAllowed=Không được phép cài đặt vào ổ C:. Vui lòng chọn thư mục trên ổ đĩa khác (ví dụ: D:\Gia Lô).
vietnamese.InstallPathTooLong=Hãy chọn thư mục cài đặt ngắn hơn. Đường dẫn thư mục tối đa %1 ký tự.
vietnamese.LegacyDataDirectoryError=Gia Lô không thể chọn thư mục dữ liệu trước đây. Dữ liệu đã lưu vẫn nằm tại %1.
vietnamese.EstimatedRemaining=%1 phút %2 giây
vietnamese.AdditionalIcons=Lối tắt
vietnamese.CreateDesktopIcon=Tạo lối tắt trên màn hình nền
vietnamese.LaunchProgram=Mở %1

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
Source: "installer-logo.bmp"; Flags: dontcopy
Source: "installer-progress.bmp"; Flags: dontcopy

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--gui"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
const
  DriveFixed = 3;
  BytesPerGB = 1000000000.0;
  MaxInstallDirChars = 180;
  Ink = $00271811;
  Slate = $00554837;
  BrandBlue = $00D65800;
  TrackColor = $00EBE7E5;

var
  DriveInfo: TNewMemo;
  ProgressCard, ProgressTrack, ProgressFill: TPanel;
  ProgressLogo, ProgressGradient: TBitmapImage;
  BrandLabel, SpeedLabel, SizeLabel: TNewStaticText;
  LastSampleAt: Int64;
  LastSampleMB, SpeedMB: Extended;
  InstallMB: Extended;
  PreviousDataDir: String;

function WinDriveType(Root: String): LongWord;
  external 'GetDriveTypeW@kernel32.dll stdcall';
function UptimeMillis: Int64;
  external 'GetTickCount64@kernel32.dll stdcall';
function ProcessId: LongWord;
  external 'GetCurrentProcessId@kernel32.dll stdcall';
function CreateProbeFile(Name: String; Access, ShareMode, Security, Creation, Flags, Template: LongWord): LongWord;
  external 'CreateFileW@kernel32.dll stdcall';
function CloseProbeFile(Handle: LongWord): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';
function RoundRegion(Left, Top, Right, Bottom, CornerWidth, CornerHeight: Integer): LongWord;
  external 'CreateRoundRectRgn@gdi32.dll stdcall';
function SetControlRegion(Window, Region: LongWord; Redraw: Boolean): Integer;
  external 'SetWindowRgn@user32.dll stdcall';
function DeleteRegion(Region: LongWord): Boolean;
  external 'DeleteObject@gdi32.dll stdcall';

function Decimal1(Value: Extended): String;
var
  Tenths: Int64;
  Separator: String;
begin
  Tenths := Round(Value * 10);
  Separator := '.';
  if ActiveLanguage = 'vietnamese' then Separator := ',';
  Result := IntToStr(Tenths div 10) + Separator + IntToStr(Tenths mod 10);
end;

function IsDriveC(Path: String): Boolean;
var
  Normalized: String;
begin
  Normalized := Trim(Path);
  if Copy(Normalized, 1, 4) = '\\?\' then
    Delete(Normalized, 1, 4);
  Result := UpperCase(ExtractFileDrive(Normalized)) = 'C:';
end;

function CanWriteInstallPath(Root: String): Boolean;
var
  ProbeDirectory, ProbePath: String;
  Handle: LongWord;
begin
  ProbeDirectory := AddBackslash(Root);
  if DirExists(ProbeDirectory + 'Gia Lô') then
    ProbeDirectory := ProbeDirectory + 'Gia Lô\';
  ProbePath := ProbeDirectory + '.gia-lo-install-' + IntToStr(ProcessId) + '-' + IntToStr(UptimeMillis) + '.tmp';
  { CREATE_NEW and FILE_FLAG_DELETE_ON_CLOSE leave existing files alone and remove the probe automatically. }
  Handle := CreateProbeFile(ProbePath, $40000000, 0, 0, 1, $04000100, 0);
  Result := Handle <> $FFFFFFFF;
  if Result then CloseProbeFile(Handle);
end;

procedure FindInstallDrive;
var
  Drive, DriveCount: Integer;
  Root, SuggestedRoot, FreeLabel: String;
  FreeBytes, TotalBytes, BestBytes: Int64;
  AutoSelect: Boolean;
begin
  AutoSelect := ((WizardForm.PrevAppDir = '') or IsDriveC(WizardForm.PrevAppDir)) and
    (ExpandConstant('{param:DIR|}') = '') and (ExpandConstant('{param:LOADINF|}') = '');
  SuggestedRoot := '';
  FreeLabel := '';
  BestBytes := -1;
  DriveCount := 0;
  for Drive := Ord('C') to Ord('Z') do begin
    Root := Chr(Drive) + ':\';
    if WinDriveType(Root) <> DriveFixed then Continue;
    if not GetSpaceOnDisk64(Root, FreeBytes, TotalBytes) then Continue;
    DriveCount := DriveCount + 1;
    if FreeLabel <> '' then FreeLabel := FreeLabel + #13#10;
    if IsDriveC(Root) then
      FreeLabel := FreeLabel + FmtMessage(CustomMessage('DriveSpaceLineDisallowed'), [
        ExtractFileDrive(Root), Decimal1(FreeBytes / BytesPerGB)])
    else
      FreeLabel := FreeLabel + FmtMessage(CustomMessage('DriveSpaceLine'), [
        ExtractFileDrive(Root), Decimal1(FreeBytes / BytesPerGB)]);
    if AutoSelect and (not IsDriveC(Root)) and ((SuggestedRoot = '') or (FreeBytes > BestBytes)) then begin
      if CanWriteInstallPath(Root) then begin
        SuggestedRoot := Root;
        BestBytes := FreeBytes;
      end;
    end;
  end;
  if FreeLabel = '' then FreeLabel := CustomMessage('DriveSpaceUnavailable');
  DriveInfo.Text := FreeLabel;
  if DriveCount > 4 then
    DriveInfo.ScrollBars := ssVertical
  else
    DriveInfo.ScrollBars := ssNone;
  if SuggestedRoot <> '' then WizardForm.DirEdit.Text := SuggestedRoot + 'Gia Lô';
  Log('Gia Lô initial destination: ' + WizardDirValue);
end;

function FlatPanel(ParentControl: TWinControl; Color: TColor): TPanel;
begin
  Result := TPanel.Create(WizardForm);
  Result.Parent := ParentControl;
  Result.BevelOuter := bvNone;
  Result.BevelInner := bvNone;
  Result.ParentBackground := False;
  Result.StyleElements := [];
  Result.Color := Color;
end;

function FlatLabel(ParentControl: TWinControl; Color: TColor; Size: Integer): TNewStaticText;
begin
  Result := TNewStaticText.Create(WizardForm);
  Result.Parent := ParentControl;
  Result.AutoSize := False;
  Result.Font.Name := 'Segoe UI';
  Result.Font.Size := Size;
  Result.Font.Color := Color;
  Result.ShowAccelChar := False;
end;

procedure ClipToPill(Control: TPanel);
var
  Region: LongWord;
  Curve: Integer;
begin
  Curve := Control.Height;
  if Control.Width < Curve then Curve := Control.Width;
  Region := RoundRegion(0, 0, Control.Width + 1, Control.Height + 1, Curve, Curve);
  if (Region <> 0) and (SetControlRegion(Control.Handle, Region, True) = 0) then DeleteRegion(Region);
end;

procedure LayoutProgress;
var
  W, H, LogoWidth, LogoHeight, Margin, FooterY: Integer;
begin
  W := WizardForm.ClientWidth;
  H := WizardForm.ClientHeight;
  Margin := ScaleX(24);
  FooterY := H - ScaleY(39);
  LogoWidth := ScaleX(112);
  LogoHeight := ScaleY(112);
  ProgressCard.SetBounds(0, 0, W, H);
  ProgressLogo.SetBounds((W - LogoWidth) div 2, (H - LogoHeight) div 2 - ScaleY(20), LogoWidth, LogoHeight);
  BrandLabel.SetBounds(Margin, ProgressLogo.Top + LogoHeight + ScaleY(9), W - Margin * 2, ScaleY(30));
  ProgressTrack.SetBounds(Margin, FooterY - ScaleY(14), W - Margin * 2, ScaleY(7));
  ProgressGradient.SetBounds(0, 0, ProgressTrack.Width, ProgressTrack.Height);
  SpeedLabel.SetBounds(Margin, FooterY, W div 3 - Margin, ScaleY(23));
  SizeLabel.SetBounds(W div 3, FooterY, W - W div 3 - Margin, ScaleY(23));
  ClipToPill(ProgressTrack);
end;

procedure InitializeWizard;
var
  DriveHeading: TNewStaticText;
begin
  WizardForm.Color := clWhite;
  WizardForm.MainPanel.Color := clWhite;
  WizardForm.Bevel.Visible := False;
  WizardForm.Bevel1.Visible := False;
  WizardForm.BorderIcons := [biSystemMenu, biMinimize];
  WizardForm.PageNameLabel.Font.Color := BrandBlue;
  WizardForm.FinishedHeadingLabel.Font.Color := BrandBlue;
  WizardForm.TasksList.Color := clWhite;
  WizardForm.ReadyMemo.Color := clWhite;

  { Keep existing per-user data available when the previous install was on C:. }
  PreviousDataDir := WizardForm.PrevAppDir;
  if IsAdminInstallMode or (not IsDriveC(PreviousDataDir)) or
    FileExists(ExpandConstant('{localappdata}\hz\storage.json')) or
    (not (FileExists(AddBackslash(PreviousDataDir) + 'session.json') or
      FileExists(AddBackslash(PreviousDataDir) + 'zalo_history.db') or
      FileExists(AddBackslash(PreviousDataDir) + 'app_settings.json') or
      DirExists(AddBackslash(PreviousDataDir) + 'accounts') or
      DirExists(AddBackslash(PreviousDataDir) + 'profiles'))) then
    PreviousDataDir := '';

  DriveHeading := FlatLabel(WizardForm.DirEdit.Parent, Ink, 10);
  DriveHeading.Caption := CustomMessage('FixedDriveSpace');
  DriveHeading.Font.Style := [fsBold];
  DriveHeading.SetBounds(WizardForm.DirEdit.Left, WizardForm.DirEdit.Top + WizardForm.DirEdit.Height + ScaleY(16),
    WizardForm.DirEdit.Width, ScaleY(19));
  DriveInfo := TNewMemo.Create(WizardForm);
  DriveInfo.Parent := WizardForm.DirEdit.Parent;
  DriveInfo.Color := clWhite;
  DriveInfo.ReadOnly := True;
  DriveInfo.BorderStyle := bsNone;
  DriveInfo.ScrollBars := ssNone;
  DriveInfo.SetBounds(DriveHeading.Left, DriveHeading.Top + DriveHeading.Height + ScaleY(3),
    DriveHeading.Width, ScaleY(80));
  FindInstallDrive;

  ProgressCard := FlatPanel(WizardForm, clWhite);
  ProgressCard.Visible := False;
  ProgressLogo := TBitmapImage.Create(WizardForm);
  ProgressLogo.Parent := ProgressCard;
  ProgressLogo.Stretch := True;
  ExtractTemporaryFile('installer-logo.bmp');
  ProgressLogo.Bitmap.LoadFromFile(ExpandConstant('{tmp}\installer-logo.bmp'));
  BrandLabel := FlatLabel(ProgressCard, Ink, 20);
  BrandLabel.Font.Name := 'Segoe UI Semibold';
  BrandLabel.Alignment := taCenter;
  BrandLabel.Caption := 'Gia Lô';
  SpeedLabel := FlatLabel(ProgressCard, Slate, 10);
  SizeLabel := FlatLabel(ProgressCard, Slate, 10);
  SizeLabel.Alignment := taRightJustify;
  ProgressTrack := FlatPanel(ProgressCard, TrackColor);
  ProgressFill := FlatPanel(ProgressTrack, $00FF6800);
  ProgressFill.Visible := False;
  ProgressGradient := TBitmapImage.Create(WizardForm);
  ProgressGradient.Parent := ProgressFill;
  ProgressGradient.Stretch := True;
  ExtractTemporaryFile('installer-progress.bmp');
  ProgressGradient.Bitmap.LoadFromFile(ExpandConstant('{tmp}\installer-progress.bmp'));
  InstallMB := StrToInt64Def('{#PayloadBytes}', 0) / 1000000.0;
  LayoutProgress;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if ProgressCard = nil then Exit;
  ProgressCard.Visible := CurPageID = wpInstalling;
  if ProgressCard.Visible then begin
    LayoutProgress;
    ProgressCard.BringToFront;
    LastSampleAt := UptimeMillis;
    LastSampleMB := 0;
    SpeedMB := 0;
    SpeedLabel.Caption := '— MB/s';
    if InstallMB > 0 then
      SizeLabel.Caption := Decimal1(0) + ' MB / ' + Decimal1(InstallMB) + ' MB'
    else
      SizeLabel.Caption := '0%';
  end;
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Fraction, ExtractedMB, MeasuredSpeed: Extended;
  NowAt, Elapsed: Int64;
  FillWidth, SecondsLeft: Integer;
  Stats: String;
begin
  if (ProgressCard = nil) or (MaxProgress <= 0) then Exit;
  if ProgressTrack.Width <> WizardForm.ClientWidth - ScaleX(24) * 2 then LayoutProgress;
  Fraction := (CurProgress * 1.0) / MaxProgress;
  if Fraction < 0.0 then Fraction := 0.0;
  if Fraction > 1.0 then Fraction := 1.0;
  FillWidth := Round(Fraction * ProgressTrack.Width);
  if (FillWidth > 0) and ((ProgressFill.Width <> FillWidth) or (not ProgressFill.Visible)) then begin
    ProgressFill.SetBounds(0, 0, FillWidth, ProgressTrack.Height);
    ProgressGradient.Width := FillWidth;
    ClipToPill(ProgressFill);
    ProgressFill.Visible := True;
  end;
  NowAt := UptimeMillis;
  Elapsed := NowAt - LastSampleAt;
  if (Elapsed < 250) and (CurProgress < MaxProgress) then Exit;
  if InstallMB <= 0 then begin
    LastSampleAt := NowAt;
    SpeedLabel.Caption := '— MB/s';
    SizeLabel.Caption := IntToStr(Round(Fraction * 100)) + '%';
    Exit;
  end;
  ExtractedMB := Fraction * InstallMB;
  if Elapsed > 0 then begin
    MeasuredSpeed := 1000 * (ExtractedMB - LastSampleMB) / Elapsed;
    if SpeedMB <= 0 then SpeedMB := MeasuredSpeed
    else SpeedMB := 0.76 * SpeedMB + 0.24 * MeasuredSpeed;
  end;
  LastSampleAt := NowAt;
  LastSampleMB := ExtractedMB;
  Stats := Decimal1(ExtractedMB) + ' MB / ' + Decimal1(InstallMB) + ' MB';
  if SpeedMB > 0.05 then begin
    SpeedLabel.Caption := Decimal1(SpeedMB) + ' MB/s';
    SecondsLeft := Round((InstallMB - ExtractedMB) / SpeedMB);
    if SecondsLeft < 0 then SecondsLeft := 0;
    Stats := Stats + ' · ' + FmtMessage(CustomMessage('EstimatedRemaining'), [
      IntToStr(SecondsLeft div 60), IntToStr(SecondsLeft mod 60)]);
  end;
  SizeLabel.Caption := Stats;
end;

function InstallPathError: String;
begin
  Result := '';
  if IsDriveC(WizardDirValue) then begin
    Result := CustomMessage('DriveCNotAllowed');
    Exit;
  end;
  if Length(RemoveBackslashUnlessRoot(WizardDirValue)) > MaxInstallDirChars then
    Result := FmtMessage(CustomMessage('InstallPathTooLong'), [IntToStr(MaxInstallDirChars)]);
end;

function NextButtonClick(PageID: Integer): Boolean;
var
  Issue: String;
begin
  Result := True;
  if (PageID <> wpSelectDir) or WizardSilent then Exit;
  Issue := InstallPathError;
  if Issue = '' then Exit;
  MsgBox(Issue, mbError, MB_OK);
  Result := False;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := InstallPathError;
end;


procedure RegisterExtraCloseApplicationsResources;
begin
  if PreviousDataDir <> '' then
    RegisterExtraCloseApplicationsResource(False, AddBackslash(PreviousDataDir) + '{#MyAppExeName}');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ExitCode: Integer;
begin
  if (CurStep <> ssPostInstall) or (PreviousDataDir = '') or
    FileExists(ExpandConstant('{localappdata}\hz\storage.json')) then Exit;

  { Use the application's atomic, per-user storage preference writer. }
  if ExecAsOriginalUser(ExpandConstant('{app}\{#MyAppExeName}'), '--set-data-dir "' + PreviousDataDir + '"',
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, ExitCode) and (ExitCode = 0) then begin
    Log('Gia Lô retained the previous per-user data directory.');
    Exit;
  end;
  Log('Gia Lô could not select the previous per-user data directory.');
  SuppressibleMsgBox(FmtMessage(CustomMessage('LegacyDataDirectoryError'), [PreviousDataDir]), mbError, MB_OK, IDOK);
end;
