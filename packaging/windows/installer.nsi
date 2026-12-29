; Nubby Nibbles Windows installer (NSIS 3). Built by packaging/build.sh windows:
;   makensis -DVERSION=1.3.1 -DSRC=<NubbyNibbles folder> -DART=<packaging folder> -DOUTFILE=<setup.exe> installer.nsi
; Installs for the current user only (no administrator prompt) into
; %LOCALAPPDATA%\Programs\Nubby Nibbles, with a Start menu shortcut, an optional
; desktop shortcut and an entry in Settings > Apps for uninstalling.

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef ART
  !define ART "${__FILEDIR__}/.."
!endif
!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!define APP "Nubby Nibbles"
!define EXE "NubbyNibbles.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NubbyNibbles"

Name "${APP}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "Software\${APP}" "InstallDir"
RequestExecutionLevel user
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "techytj"
VIAddVersionKey "LegalCopyright" "MIT licence"

; ---- look ----
!define MUI_ICON "${ART}/icons/nubby-nibbles.ico"
!define MUI_UNICON "${ART}/icons/nubby-nibbles.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${ART}/windows/wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${ART}/windows/wizard.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "${ART}/windows/header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "${ART}/windows/header.bmp"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC

!define MUI_WELCOMEPAGE_TITLE "Welcome to ${APP}"
!define MUI_WELCOMEPAGE_TEXT "This will install ${APP} ${VERSION}, a neon maze-chase arcade game.$\r$\n$\r$\nGuide Nubby through the maze, eat every dot, grab a power pill to turn the tables on the four chasers, and earn your karate belts from white to black.$\r$\n$\r$\nPlays with keyboard, mouse or an Xbox or PlayStation controller.$\r$\n$\r$\nClick Next to continue."
!define MUI_FINISHPAGE_TITLE "Ready to play!"
!define MUI_FINISHPAGE_TEXT "${APP} is installed. You'll find it in your Start menu."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Play ${APP} now"

; ---- pages ----
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SRC}/LICENSE.txt"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; ---- install ----
Section "${APP} (required)" SecGame
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${SRC}/${EXE}"
  File "${SRC}/README.txt"
  File "${SRC}/LICENSE.txt"
  File "${SRC}/MUSIC-CREDITS.txt"
  ; software graphics fallback for PCs without a proper OpenGL driver
  SetOutPath "$INSTDIR\mesa"
  File "${SRC}/mesa/*.*"
  SetOutPath "$INSTDIR"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0

  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${EXE},0"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "techytj"
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "https://github.com/techytj/nubby-nibbles"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "Desktop shortcut" SecDesktop
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0
SectionEnd

; ---- uninstall (your scores and settings are kept) ----
Section "Uninstall"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\MUSIC-CREDITS.txt"
  RMDir /r "$INSTDIR\mesa"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\${APP}"
SectionEnd
