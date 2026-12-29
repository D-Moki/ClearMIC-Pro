; ClearMIC Pro — Commercial-Grade Inno Setup 6 Installer Script
#define MyAppName "ClearMIC Pro"
#define MyAppVersion "3.6.0"
#define MyAppPublisher "ClearMIC Audio"
#define MyAppURL "https://github.com/D-Moki/ClearMIC-Pro"
#define MyAppExeName "ClearMIC_Pro.exe"
#define SourceDir "..\ClearMIC_Pro_Rust"

[Setup]
AppId={{8F3B12A9-6C4E-4D1B-9A25-5B8E774D3C01}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases/latest
AppCopyright=Copyright (C) 2026 {#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..
OutputBaseFilename=ClearMIC_Pro_Setup
SetupIconFile=src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} — Studio AI Noise Removal Installer
VersionInfoProductName={#MyAppName}
VersionInfoCopyright=Copyright (C) 2026 {#MyAppPublisher}

; Full professional wizard experience
WizardStyle=modern
WizardImageFile=installer\wizard_sidebar.bmp
WizardSmallImageFile=installer\wizard_small.bmp
WizardImageStretch=yes
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=no
DisableReadyPage=no
ShowLanguageDialog=yes
UsePreviousAppDir=yes
UsePreviousGroup=yes
UsePreviousTasks=yes

; No external popup dialog before the wizard opens — install mode lives INSIDE the wizard!
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=force
RestartApplications=no
Compression=lzma2/ultra64
SolidCompression=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "arabic"; MessagesFile: "compiler:Languages\Arabic.isl"

[CustomMessages]
english.AutoStartTask=Launch ClearMIC Pro automatically when Windows starts (recommended)
arabic.AutoStartTask=تشغيل ClearMIC Pro تلقائياً عند بدء تشغيل Windows (موصى به)
english.DesktopIconDesc=Create a &desktop shortcut
arabic.DesktopIconDesc=إنشاء اختصار على &سطح المكتب
english.GroupStartup=Startup Options:
arabic.GroupStartup=خيارات بدء التشغيل:
english.GroupShortcuts=Shortcuts:
arabic.GroupShortcuts=الاختصارات:
english.FinishLaunch=Launch ClearMIC Pro now
arabic.FinishLaunch=تشغيل ClearMIC Pro الآن
english.FinishVbCable=Open VB-Cable Virtual Mic page (for Discord, Zoom & OBS)
arabic.FinishVbCable=فتح صفحة المايك الوهمي VB-Cable (لـ Discord و Zoom و OBS)
english.StatusClosing=Closing any running ClearMIC Pro instance...
arabic.StatusClosing=جاري إغلاق أي نسخة قيد التشغيل من ClearMIC Pro...
english.ModePageTitle=Select Install Mode
arabic.ModePageTitle=اختيار نوع التثبيت
english.ModePageSubtitle=Choose whether to install ClearMIC Pro for your account or for everyone on this PC.
arabic.ModePageSubtitle=اختر ما إذا كنت تريد تثبيت ClearMIC Pro لحسابك فقط أم لجميع المستخدمين على الجهاز.
english.ModePagePrompt=Who should be able to use ClearMIC Pro?
arabic.ModePagePrompt=من يمكنه استخدام ClearMIC Pro؟
english.ModeCurrentUser=Install for me only (recommended — no admin password required)
arabic.ModeCurrentUser=التثبيت لحسابي فقط (موصى به — لا يتطلب صلاحيات مسؤول)
english.ModeAllUsers=Install for all users on this computer (requires Administrator)
arabic.ModeAllUsers=التثبيت لجميع المستخدمين على هذا الجهاز (يتطلب صلاحيات مسؤول)

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconDesc}"; GroupDescription: "{cm:GroupShortcuts}"; Flags: checkedonce
Name: "autostart"; Description: "{cm:AutoStartTask}"; GroupDescription: "{cm:GroupStartup}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\ClearMIC_Pro.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\denoiser_model.onnx"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\onnxruntime.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\onnxruntime_providers_shared.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\DirectML.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Comment: "Real-Time AI Noise Removal & Studio Voice Enhancer"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; Comment: "Real-Time AI Noise Removal & Studio Voice Enhancer"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "ClearMIC Pro"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:FinishLaunch}"; Flags: nowait postinstall skipifsilent
Filename: "https://vb-audio.com/Cable/"; Description: "{cm:FinishVbCable}"; Flags: shellexec postinstall unchecked skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\recordings"
Type: files; Name: "{app}\clearmic_config.json"
Type: files; Name: "{app}\clearmic_custom_presets.json"

[Code]
var
  InstallModePage: TInputOptionWizardPage;
  ElevatedAllUsers: Boolean;
  RelaunchingElevated: Boolean;

procedure InitializeWizard;
begin
  RelaunchingElevated := False;
  ElevatedAllUsers := (ExpandConstant('{param:MODE|}') = 'ALLUSERS') and IsAdmin;

  InstallModePage := CreateInputOptionPage(
    wpLicense,
    CustomMessage('ModePageTitle'),
    CustomMessage('ModePageSubtitle'),
    CustomMessage('ModePagePrompt'),
    True,
    False
  );
  InstallModePage.Add(CustomMessage('ModeCurrentUser'));
  InstallModePage.Add(CustomMessage('ModeAllUsers'));

  if ElevatedAllUsers then
  begin
    InstallModePage.SelectedValueIndex := 1;
    WizardForm.DirEdit.Text := ExpandConstant('{commonpf}\ClearMIC Pro');
  end
  else
  begin
    InstallModePage.SelectedValueIndex := 0;
  end;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := False;
  if (PageID = InstallModePage.ID) and (ExpandConstant('{param:MODE|}') = 'ALLUSERS') then
    Result := True;
end;

procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  if RelaunchingElevated then
  begin
    Cancel := True;
    Confirm := False;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  ErrCode: Integer;
  Params: String;
begin
  Result := True;
  if CurPageID = InstallModePage.ID then
  begin
    if InstallModePage.SelectedValueIndex = 1 then
    begin
      if not IsAdmin then
      begin
        Params := '/MODE=ALLUSERS /LANG=' + ActiveLanguage;
        if ShellExec('runas', ExpandConstant('{srcexe}'), Params, '', SW_SHOW, ewNoWait, ErrCode) then
        begin
          RelaunchingElevated := True;
          WizardForm.Close;
          Result := False;
        end
        else
        begin
          Result := False;
        end;
      end
      else
      begin
        WizardForm.DirEdit.Text := ExpandConstant('{commonpf}\ClearMIC Pro');
      end;
    end
    else
    begin
      WizardForm.DirEdit.Text := ExpandConstant('{localappdata}\Programs\ClearMIC Pro');
    end;
  end;
end;
