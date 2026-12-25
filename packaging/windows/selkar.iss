; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/02 09:11:29.644537
;+ Revised: 	2026/12/25 00:19:33.255763
; ------------------------------------------------------------------------------

; Selkar's installer: for all users, into Program Files with administrator rights. The dialog, or /CURRENTUSER, installs
; for one user alone instead, into %LOCALAPPDATA%\Programs\Selkar. An update keeps the mode the copy has. Built by build.py, which passes every define below.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\selkar.exe
#endif
#ifndef OutputDir
  #error OutputDir must be passed: /DOutputDir=folder
#endif
#ifndef OutputName
  #error OutputName must be passed: /DOutputName=<asset name without .exe>
#endif
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; Must equal RUNNING_MUTEX in crates/platform/desktop/src/running_mark.rs; the mutex checked is
; this name, a colon and the install folder (folder_mutex_name there), here and in every session (Global\).
#define RunningMutex "selkar-running"
#define AppDisplayName "Selkar"

[Setup]
; Never change: a newer installer upgrades in place, and the app updates this record
; (crates/platform/updater/src/registration.rs checks the two agree). Inno reads "{{" as one "{".
AppId={{B57E1ED4-5D15-42AE-ABCD-AF189A96ADA9}
AppName={#AppDisplayName}
AppVersion={#AppVersion}
; The plain name: "Selkar version X" would go stale after an in-app update.
AppVerName={#AppDisplayName}
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/selkar-frontend
AppSupportURL=https://github.com/Ran-n/selkar-frontend/issues
AppUpdatesURL=https://github.com/Ran-n/selkar-frontend/releases
; Program Files for an all-users install, %LOCALAPPDATA%\Programs for a per-user one.
DefaultDirName={autopf}\{#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=auto
; For all users, and the dialog says so first. "dialog" has to stay: without it Setup ignores
; UsePreviousPrivileges, which keeps an existing install in its own mode and folder. A per-user copy updating
; itself would then become a second, all-users one.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\icons\selkar.ico
UninstallDisplayIcon={app}\selkar.exe
UninstallDisplayName={#AppDisplayName}
LicenseFile={#LicenseFile}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup closes a running copy itself (Restart Manager, forced: the window of a running copy is
; not always one Restart Manager asks). RestartApplications=no: Setup never starts the app except
; the [Run] entry below and, for an update, the reopening in [Code].
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
; Not among the translations Inno Setup ships: its user-contributed one, kept unchanged, without a header of ours.
Name: "galician"; MessagesFile: "Galician.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
; off by default: the desktop shortcut is opt-in
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable release, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "selkar.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppDisplayName}"; Filename: "{app}\selkar.exe"
Name: "{autodesktop}\{#AppDisplayName}"; Filename: "{app}\selkar.exe"; Tasks: desktopicon

[Run]
; A normal install offers to open the app at the end; a silent one never does. runasoriginaluser: an all-users
; install runs with administrator rights, and the app must not inherit them.
Filename: "{app}\selkar.exe"; Description: "{cm:LaunchProgram,Selkar}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallDelete]
; What an in-app update set aside, or left from an interrupted one (crates/platform/desktop/src/swap.rs): the old program until the next restart, a staged copy, and the write probe.
Type: files; Name: "{app}\selkar.exe.old"
Type: files; Name: "{app}\selkar.exe.new"
Type: files; Name: "{app}\selkar.exe.probe"
Type: files; Name: "{app}\selkar.exe.checked"
; What an all-users update leaves here (crates/platform/updater/src/install): the setup it ran, which Windows only
; deletes at its next restart, its log, its process id, and why an administrator's run refused.
Type: files; Name: "{app}\selkar-update-setup*"
Type: files; Name: "{app}\selkar-setup.pid"
Type: files; Name: "{app}\selkar-update.reason"
Type: filesandordirs; Name: "{app}\selkar-update-temp"

; Uninstalling removes only what was installed. The settings stay in %APPDATA%\Breren\selkar.

[CustomMessages]
english.StillRunning=Selkar is running. Close it, then click OK to go on, or Cancel to stop.
galician.StillRunning=Selkar está aberto. Pécheo e prema Aceptar para seguir, ou Cancelar para parar.
spanish.StillRunning=Selkar está abierto. Ciérrelo y pulse Aceptar para seguir, o Cancelar para parar.
portuguese.StillRunning=O Selkar está aberto. Feche-o e clique em OK para continuar, ou em Cancelar para parar.
french.StillRunning=Selkar est ouvert. Fermez-le, puis cliquez sur OK pour continuer ou sur Annuler pour arrêter.
german.StillRunning=Selkar läuft noch. Schließen Sie es und klicken Sie auf OK, um fortzufahren, oder auf Abbrechen.
english.Elsewhere=Selkar is open in another person's session on this computer. Close it there, then try again.
galician.Elsewhere=Selkar está aberto na sesión doutra persoa neste ordenador. Pécheo alí e volva tentalo.
spanish.Elsewhere=Selkar está abierto en la sesión de otra persona en este ordenador. Ciérrelo allí y vuelva a intentarlo.
portuguese.Elsewhere=O Selkar está aberto na sessão de outra pessoa neste computador. Feche-o lá e tente de novo.
french.Elsewhere=Selkar est ouvert dans la session d’une autre personne sur cet ordinateur. Fermez-le là-bas, puis réessayez.
german.Elsewhere=Selkar ist auf diesem Computer in der Sitzung einer anderen Person geöffnet. Schließen Sie es dort und versuchen Sie es erneut.
english.Newer=Selkar %1 is installed, and this is the older %2. The older one may not read everything the newer one saved. Install it anyway?
galician.Newer=Selkar %1 está instalado e este é o %2, máis antigo. Pode que non saiba ler todo o que gardou o máis novo. Quere instalalo igualmente?
spanish.Newer=Selkar %1 está instalado y este es el %2, más antiguo. Puede que no sepa leer todo lo que guardó el más nuevo. ¿Quiere instalarlo de todos modos?
portuguese.Newer=O Selkar %1 está instalado e este é o %2, mais antigo. Pode não saber ler tudo o que o mais recente guardou. Quer instalá-lo mesmo assim?
french.Newer=Selkar %1 est installé et celui-ci est le %2, plus ancien. Il ne saura peut-être pas lire tout ce que le plus récent a enregistré. L’installer quand même ?
german.Newer=Selkar %1 ist installiert, und dies ist die ältere Version %2. Sie kann vielleicht nicht alles lesen, was die neuere gespeichert hat. Trotzdem installieren?

[Code]
// An older version over a newer one is asked about first; a silent install goes on.
function InitializeSetup(): Boolean;
var
  Installed: String;
  Theirs, Ours: Int64;
begin
  Result := True;
  if not RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{B57E1ED4-5D15-42AE-ABCD-AF189A96ADA9}_is1', 'DisplayVersion', Installed) then
    Exit;
  if StrToVersion(Installed, Theirs) and StrToVersion('{#NumericVersion}', Ours) and (ComparePackedVersion(Theirs, Ours) > 0) then
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('Newer'), [Installed, '{#AppVersion}']), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDYES) = IDYES;
end;

// The running mark of a copy in this folder, as the app names it (folder_mutex_name in
// crates/platform/desktop/src/running_mark.rs): a copy running anywhere else doesn't count.
function RunningName(const Folder: String): String;
var
  Path: String;
begin
  Path := Lowercase(Folder);
  StringChangeEx(Path, '\', '/', True);
  // CheckForMutexes takes a comma-separated list.
  StringChangeEx(Path, ',', ';', True);
  while (Length(Path) > 0) and (Path[Length(Path)] = '/') do
    Delete(Path, Length(Path), 1);
  Result := '{#RunningMutex}:' + Path;
end;

// The same in any session of this computer: a copy for everyone may be open in another person's.
function RunningAnywhere(const Folder: String): Boolean;
begin
  Result := CheckForMutexes(RunningName(Folder) + ',Global\' + RunningName(Folder));
end;

// Whether the app's shortcut in Folder (the Start menu's or the desktop's) is spelled as the
// current name. Windows keeps the spelling of a file written over, so Setup renames it.
procedure MatchShortcutName(const Folder: String);
var
  Found: TFindRec;
  OldName: String;
begin
  if not FindFirst(AddBackslash(Folder) + '{#AppDisplayName}.lnk', Found) then
    Exit;
  OldName := Found.Name;
  FindClose(Found);
  // Pascal Script compares strings with case.
  if (OldName <> '{#AppDisplayName}.lnk') and
    not RenameFile(AddBackslash(Folder) + OldName, AddBackslash(Folder) + '{#AppDisplayName}.lnk') then
    Log('A shortcut''s name could not be corrected: ' + OldName);
end;

// The app's own update runs Setup with these (crates/platform/updater/src/install/setup.rs): /WAITQUIT=<seconds>
// waits for the closing copy to end, /PENDING=<note> names the note to delete when Setup finishes, and
// /DIR is the folder the installed copy is in, and /REOPEN=no says not to open the app: this setup is another account's. A reinstall passes none of them.
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// The note goes only when the install finished: a failed or stopped update leaves it for the app. Setup run by an
// administrator only deletes one in the program's own folder: anywhere else, another program could make a link that
// leads the delete astray. The app clears a note of its own by itself.
procedure DeleteNote();
var
  Note: String;
begin
  Note := SwitchValue('PENDING');
  if (Note = '') or not FileExists(Note) then
    Exit;
  if IsAdmin and (CompareText(ExtractFileDir(Note), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0) then
    Log('The update''s note is outside the program''s folder, so it stays for the app: ' + Note)
  else if not DeleteFile(Note) then
    Log('The update''s note could not be deleted: ' + Note);
end;

// Setup closes a running copy itself (CloseApplications), but a copy closing to update is waited for:
// it ends on its own and keeps its last settings. Past the wait, Setup stops before changing anything.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
  Folder: String;
begin
  Result := '';
  Folder := ExpandConstant('{app}');
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and RunningAnywhere(Folder) do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  // Setup can close a copy in this session, not one in another person's.
  if RunningAnywhere(Folder) and not CheckForMutexes(RunningName(Folder)) then
    Result := CustomMessage('Elsewhere')
  else if (Seconds > 0) and RunningAnywhere(Folder) then
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    MatchShortcutName(ExpandConstant('{autoprograms}'));
    MatchShortcutName(ExpandConstant('{autodesktop}'));
  end
  else if CurStep = ssDone then
    DeleteNote();
end;

// After the app's own update, finished or not, the app comes back on its own, as a window. Nothing reopens after a plain install or reinstall. A copy still running (Setup stopped before
// it closed) is left alone: this program has no single-instance lock, so a second copy would show twice.
procedure DeinitializeSetup();
var
  Folder, ProgramPath: String;
  Code: Integer;
begin
  if (SwitchValue('PENDING') = '') or (SwitchValue('REOPEN') = 'no') then
    Exit;
  Folder := SwitchValue('DIR');
  if Folder = '' then
  begin
    Log('The app could not be reopened: no install folder was given.');
    Exit;
  end;
  if CheckForMutexes(RunningName(Folder)) then
  begin
    Log('The app is still running, so it is not reopened.');
    Exit;
  end;
  ProgramPath := AddBackslash(Folder) + 'selkar.exe';
  if not FileExists(ProgramPath) then
  begin
    Log('The app could not be reopened: ' + ProgramPath + ' is missing.');
    Exit;
  end;
  // An all-users setup runs as an administrator: Explorer starts the app with the person's own rights. It doesn't
  // pass on this setup's environment, which a test's per-user copy needs, so that one starts directly.
  if IsAdminInstallMode then
  begin
    if not Exec(ExpandConstant('{win}\explorer.exe'), '"' + ProgramPath + '"', '', SW_SHOWNORMAL, ewNoWait, Code) then
      Log('The app could not be reopened: ' + SysErrorMessage(Code));
  end
  else if not Exec(ProgramPath, '', '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('The app could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and Restart Manager only helps Setup: ask the user to quit
// first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
begin
  Result := True;
  while RunningAnywhere(ExpandConstant('{app}')) do
  begin
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;
