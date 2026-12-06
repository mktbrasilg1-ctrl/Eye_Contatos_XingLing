; ContatoVisualVirtualCamera.iss — instalador Inno Setup da câmera virtual
; "Contato Visual Virtual Camera" (UnityCapture MIT, com o nosso patch).
;
; Uso (no Windows, com o Inno Setup 6 instalado):
;   1. Compilar as DLLs (ver build.bat) e copiar ContatoVisualCam64.dll
;      (e ContatoVisualCam32.dll) para esta pasta.
;   2. Compilar este script no Inno Setup Compiler (iscc.exe).
;   3. O instalador pede admin (PrivilegesRequired=admin), copia as DLLs
;      para {app} (C:\Program Files\ContatoVisual), registra com regsvr32
;      e cria o desinstalador (que desregistra com regsvr32 /u).
;   4. Assinar o instalador e as DLLs com Authenticode quando houver
;      certificado (recomendado — reduz avisos do SmartScreen; não é
;      obrigatório para funcionar e NÃO é assinatura de driver).
;
; Licença do filtro: MIT (UnityCapture, © 2018 Bernhard Schelling;
; baseado no UnityCam © 2016 MHD Yamen Saraiji). Manter o aviso MIT
; na distribuição (ver README.md).

#define MyAppName "Contato Visual Virtual Camera"
#define MyAppVersion "1.1"
#define MyAppPublisher "Contato Visual"
#define MyAppURL "https://github.com/mktbrasilg1-ctrl/mktbrasilg1-ctrl-Olhos_Contatos_IAs"

[Setup]
AppId={{41538128-EE05-4B37-92FE-039C222837EE}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
DefaultDirName={autopf}\ContatoVisual
DefaultGroupName=Contato Visual
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=.
OutputBaseFilename=ContatoVisualVirtualCamera-{#MyAppVersion}-Setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
; O filtro é uma DLL COM em modo usuário — não é driver, não precisa
; de assinatura de driver, modo de teste nem desligar Secure Boot.
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64

[Files]
Source: "ContatoVisualCam64.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 64bit
Source: "ContatoVisualCam32.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 32bit; Check: FileExists(ExpandConstant('{src}\ContatoVisualCam32.dll'))

[UninstallRun]
; O Inno já desregistra sozinho os arquivos com flag regserver na
; desinstalação; estas linhas são redundância explícita (não fazem mal).
Filename: "{sys}\regsvr32.exe"; Parameters: "/s /u ""{app}\ContatoVisualCam64.dll"""; Flags: runhidden
Filename: "{sys}\regsvr32.exe"; Parameters: "/s /u ""{app}\ContatoVisualCam32.dll"""; Flags: runhidden; Check: FileExists(ExpandConstant('{app}\ContatoVisualCam32.dll'))

[Messages]
FinishedLabel=A câmera virtual "Contato Visual Virtual Camera" foi instalada.%n%nReinicie o Zoom/Teams/Meet para ela aparecer na lista de câmeras.
