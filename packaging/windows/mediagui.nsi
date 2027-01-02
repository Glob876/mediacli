; MediaGUI native Windows installer (NSIS MUI2)
; Build example:
;   makensis /DVERSION=2.1.1 /DARCH=x64 /DBUNDLE_DIR=npm\bin\win32-x64 /DOUT_FILE=dist\MediaGUI-Setup-2.1.1-x64.exe packaging\windows\mediagui.nsi

!ifndef VERSION
  !define VERSION "2.1.1"
!endif
!ifndef ARCH
  !define ARCH "x64"
!endif
!ifndef BUNDLE_DIR
  !define BUNDLE_DIR "..\..\npm\bin\win32-${ARCH}"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\..\dist\MediaGUI-Setup-${VERSION}-${ARCH}.exe"
!endif

!define APP_NAME "MediaGUI"
!define APP_PUBLISHER "Glob876"
!define APP_EXE "mediacli.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\MediaGUI"

Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true

Name "${APP_NAME} ${VERSION} (${ARCH})"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user

VIProductVersion "${VERSION}.0.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} Installer (${ARCH})"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT AND GPL-3.0-or-later"

!include "MUI2.nsh"

!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_ABORTWARNING

!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_PARAMETERS "gui"
!define MUI_FINISHPAGE_RUN_TEXT "$(LaunchAppText)"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

LangString LaunchAppText ${LANG_ENGLISH} "Launch ${APP_NAME}"
LangString LaunchAppText ${LANG_RUSSIAN} "Запустить ${APP_NAME}"

Section "MediaGUI" SecMain
  SectionIn RO

  SetOutPath "$INSTDIR"
  File "${BUNDLE_DIR}\mediacli.exe"
  File "${BUNDLE_DIR}\ffmpeg.exe"
  File "${BUNDLE_DIR}\ffprobe.exe"
  File "${BUNDLE_DIR}\deno.exe"
  File /nonfatal "${BUNDLE_DIR}\LICENSE"
  File /oname=mediagui.ico "icon.ico"

  SetOutPath "$INSTDIR\licenses"
  File /nonfatal /r "${BUNDLE_DIR}\licenses\*.*"

  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "gui" "$INSTDIR\mediagui.ico" 0 SW_SHOWNORMAL "" "${APP_NAME} ${VERSION}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\mediagui.ico" 0
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "gui" "$INSTDIR\mediagui.ico" 0 SW_SHOWNORMAL "" "${APP_NAME} ${VERSION}"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\mediagui.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$INSTDIR\mediacli.exe"
  Delete "$INSTDIR\ffmpeg.exe"
  Delete "$INSTDIR\ffprobe.exe"
  Delete "$INSTDIR\deno.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\mediagui.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR\licenses"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
