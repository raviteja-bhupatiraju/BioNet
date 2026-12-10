; Inno Setup definition. Stable AppId so upgrades replace in place. Defines come from make-installer.ps1.
; Default flavour: Julia bundled as {app}\julia (the app finds {app}\julia\bin\julia.exe itself), so every lesson
; runs out of the box. /DSlim=1 builds the slim flavour that expects Julia on PATH (or BIONET_JULIA).
; Runtime data (components, lessons, examples, the tutorial and the game) are embedded in bionet-app.exe; the folders
; below are for the Julia engine and for people who want to look (docs\html: the user guides as self-contained HTML pages, opened from the Help menu
; and from the Start menu; rendered by scripts\build-docs.sh). The slim flavour offers to install or update Julia with winget.
; Never the book PDF or SimTut.html.
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Slim
  #define BundleJulia
#endif
#ifdef GpuStage
  #ifndef BundleJulia
    #error GpuStage (make-installer.ps1 -WithGpu) needs the bundled flavour: the GPU packages live in the bundled Julia's depot
  #endif
#endif
#ifdef BundleJulia
  #ifndef JuliaDir
    #error JuliaDir is not defined: pass /DJuliaDir=<unpacked Julia 1.13>, or /DSlim=1 for the slim installer
  #endif
#endif
[Setup]
AppId={{B7E4C2A1-3F5D-4E8A-9C61-5A2D7F90E4B3}
AppName=BioNet
AppVersion={#AppVersion}
AppPublisher=BioNet
SetupIconFile={#SrcDir}\crates\bionet-app\assets\icon\bionet.ico
UninstallDisplayIcon={app}\bionet.ico
; Installs for the current user without administrator rights (into %LOCALAPPDATA%\Programs\BioNet). The setup offers
; "for all users" only when it is started as an administrator and the user picks it.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\BioNet
DefaultGroupName=BioNet
#ifndef OutName
  #define OutName "BioNet-Setup-" + AppVersion
#endif
OutputBaseFilename={#OutName}
Compression=lzma2
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
[Files]
Source: "{#BuildDir}\bionet-app.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SrcDir}\crates\bionet-app\assets\icon\bionet.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BuildDir}\bionet-cli.exe"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#BuildDir}\bionet-codegen-julia.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SrcDir}\engine-julia\*"; DestDir: "{app}\engine-julia"; Excludes: "Manifest.toml,bench\results-*,tools\dn1.sh"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SrcDir}\components\*"; DestDir: "{app}\components"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SrcDir}\lessons\*"; DestDir: "{app}\lessons"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#SrcDir}\examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#SrcDir}\book\reference\out\*"; DestDir: "{app}\book\reference\out"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#SrcDir}\docs\html\*"; DestDir: "{app}\docs\html"; Excludes: "companion\*"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SrcDir}\crates\bionet-app\assets\fonts\OFL-Inter.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion skipifsourcedoesntexist
#ifdef BundleJulia
Source: "{#JuliaDir}\*"; DestDir: "{app}\julia"; Flags: ignoreversion recursesubdirs createallsubdirs
#endif
#ifdef GpuStage
; -WithGpu: the GPU environment instantiated at build time. The Manifest makes engine-julia\gpu "instantiated" for the
; engine (backend.jl); the packages go into {app}\julia\local\share\julia, which is on the bundled Julia's default
; DEPOT_PATH, so no download and no admin rights are needed on the student machine.
Source: "{#GpuStage}\env\Manifest.toml"; DestDir: "{app}\engine-julia\gpu"; Flags: ignoreversion
Source: "{#GpuStage}\depot\*"; DestDir: "{app}\julia\local\share\julia"; Excludes: "registries\*,logs\*,clones\*"; Flags: ignoreversion recursesubdirs createallsubdirs
#endif
[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts:"
#ifndef BundleJulia
Name: "juliawinget"; Description: "Install or update Julia with winget (recommended; needs internet)"; GroupDescription: "Julia engine (runs every lesson):"; Check: WingetPresent
#endif
[Icons]
Name: "{group}\BioNet"; Filename: "{app}\bionet-app.exe"; IconFilename: "{app}\bionet.ico"
Name: "{group}\BioNet guide"; Filename: "{app}\docs\html\student-guide.html"
Name: "{autodesktop}\BioNet"; Filename: "{app}\bionet-app.exe"; IconFilename: "{app}\bionet.ico"; Tasks: desktopicon
[Run]
#ifndef BundleJulia
; winget upgrade fails when Julia is not installed (then install runs) and when it is already current (install then
; finds it present and changes nothing). Runs as the user who started the installer, so Julia lands in that user's profile;
; BioNet finds it there even before PATH is refreshed (hostclient::installed_julia).
Filename: "{cmd}"; Parameters: "/C winget upgrade --id Julialang.Julia -e --silent --accept-source-agreements --accept-package-agreements || winget install --id Julialang.Julia -e --silent --accept-source-agreements --accept-package-agreements"; StatusMsg: "Installing or updating Julia with winget (this can take a few minutes)..."; Flags: runhidden waituntilterminated runasoriginaluser; Tasks: juliawinget
#endif
Filename: "{app}\bionet-app.exe"; Description: "Launch BioNet"; Flags: nowait postinstall skipifsilent
[Code]
#ifndef BundleJulia
function WingetPresent(): Boolean;
var rc: Integer;
begin
  Result := Exec(ExpandConstant('{cmd}'), '/C winget --version >nul 2>&1', '', SW_HIDE, ewWaitUntilTerminated, rc) and (rc = 0);
end;
#endif

function InitializeSetup(): Boolean;
var rc: Integer;
begin
  Result := True;
#ifndef BundleJulia
  if (not Exec(ExpandConstant('{cmd}'), '/C where julia', '', SW_HIDE, ewWaitUntilTerminated, rc) or (rc <> 0)) and not WingetPresent() then
    Result := MsgBox('This is the slim BioNet installer. It uses Julia 1.13 from your computer. Julia was not found, and winget (which could install it for you) is not available.' + #13#10#13#10 + 'Without Julia, BioNet runs on its built-in engine: the simple neurons work, many course experiments are read-only. Install Julia from julialang.org/downloads, or use the standard installer, which includes Julia.' + #13#10#13#10 + 'Install anyway?', mbConfirmation, MB_YESNO) = IDYES;
#endif
end;
