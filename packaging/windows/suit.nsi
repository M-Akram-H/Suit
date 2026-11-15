; Suit's setup program for Windows, made with NSIS (https://nsis.sourceforge.io):
;
;   makensis -DVERSION=0.2.0 -DBIN=<folder> -DROOT=<the source> -DOUT=<file> -DSIZE=<KB> suit.nsi
;
; <folder> holds suit.exe and suit-cli.exe, and the Python and the LaTeX Suit brings with
; it, in python\ and TinyTeX\ (packaging/bundle.py puts those together). It installs for
; the person who runs it, into their own folders, and so needs no administrator.
; build-windows.sh runs it.

Unicode True
!include "MUI2.nsh"

!define NAME "Suit"
!define PUBLISHER "Mohamed Akram Hlali"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"

Name "${NAME}"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
InstallDirRegKey HKCU "Software\${NAME}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 64

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${NAME} setup"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 ${PUBLISHER}"

!define MUI_ICON "${ROOT}/packaging/windows/suit.ico"
!define MUI_UNICON "${ROOT}/packaging/windows/suit.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TEXT "Suit is a visual editor for Manim slides: animated mathematical presentations, made by clicking instead of writing Python.$\r$\n$\r$\nEverything Suit needs comes with it: a Python of its own with Manim in it, and LaTeX for formulas. They are put in Suit's folder, for Suit alone; nothing else on this computer is changed, and nothing has to be downloaded afterwards.$\r$\n$\r$\nClick Next to continue."
!define MUI_FINISHPAGE_RUN "$INSTDIR\suit.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Suit"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${ROOT}/LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Suit" SecSuit
    SectionIn RO
    SetOutPath "$INSTDIR"

    ; What Suit 0.1 put here and no longer uses, and an older Python and LaTeX, which
    ; are replaced as a whole rather than mixed with the new ones.
    Delete "$INSTDIR\setup-manim.ps1"
    Delete "$INSTDIR\requirements.txt"
    Delete "$INSTDIR\constraints.txt"
    Delete "$SMPROGRAMS\${NAME}\Set up Manim for Suit.lnk"
    RMDir /r "$INSTDIR\python"
    RMDir /r "$INSTDIR\TinyTeX"

    File "${BIN}/suit.exe"
    File "${BIN}/suit-cli.exe"
    File "${ROOT}/packaging/windows/suit.ico"
    File "/oname=LICENSE.txt" "${ROOT}/LICENSE"
    File "/oname=THIRD-PARTY.txt" "${ROOT}/packaging/THIRD-PARTY.md"
    File /r "${BIN}/python"
    File /r "${BIN}/TinyTeX"
    SetOutPath "$INSTDIR\examples"
    File "${ROOT}/examples/*.suit.json"
    SetOutPath "$INSTDIR"

    WriteUninstaller "$INSTDIR\uninstall.exe"
    WriteRegStr HKCU "Software\${NAME}" "InstallDir" "$INSTDIR"

    CreateDirectory "$SMPROGRAMS\${NAME}"
    CreateShortcut "$SMPROGRAMS\${NAME}\${NAME}.lnk" "$INSTDIR\suit.exe" "" "$INSTDIR\suit.ico"
    CreateShortcut "$SMPROGRAMS\${NAME}\Example decks.lnk" "$INSTDIR\examples"
    CreateShortcut "$SMPROGRAMS\${NAME}\Uninstall Suit.lnk" "$INSTDIR\uninstall.exe"
    CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\suit.exe" "" "$INSTDIR\suit.ico"

    ; So that Windows lists it among the installed programs.
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\suit.ico"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" ${SIZE}

    ; Suit 0.1 had Manim installed separately, into a Python environment of its own. It
    ; is not used any more, and is several hundred megabytes: it goes if that is wanted.
    IfSilent kept
    IfFileExists "$LOCALAPPDATA\${NAME}\venv\Scripts\python.exe" 0 kept
    MessageBox MB_YESNO|MB_ICONQUESTION "Suit now brings Manim with it. Remove the Manim that was set up for an earlier Suit?$\r$\n$\r$\n$LOCALAPPDATA\${NAME}\venv" IDNO kept
    RMDir /r "$LOCALAPPDATA\${NAME}\venv"
    kept:
SectionEnd

Section "Uninstall"
    Delete "$INSTDIR\suit.exe"
    Delete "$INSTDIR\suit-cli.exe"
    Delete "$INSTDIR\suit.ico"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\THIRD-PARTY.txt"
    RMDir /r "$INSTDIR\python"
    RMDir /r "$INSTDIR\TinyTeX"
    Delete "$INSTDIR\examples\*.suit.json"
    RMDir "$INSTDIR\examples"
    ; What Suit 0.1 left, should it be there still.
    Delete "$INSTDIR\setup-manim.ps1"
    Delete "$INSTDIR\requirements.txt"
    Delete "$INSTDIR\constraints.txt"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"

    Delete "$SMPROGRAMS\${NAME}\*.lnk"
    RMDir "$SMPROGRAMS\${NAME}"
    Delete "$DESKTOP\${NAME}.lnk"

    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    DeleteRegKey HKCU "Software\${NAME}"

    ; What Manim has typeset, and the decks opened lately, are the person's own: they go
    ; only if that is wanted. A silent uninstall leaves them.
    IfSilent done
    IfFileExists "$LOCALAPPDATA\${NAME}\*.*" 0 done
    MessageBox MB_YESNO|MB_ICONQUESTION "Also remove what Suit keeps for you: what Manim has typeset, and the list of decks opened lately?$\r$\n$\r$\n$LOCALAPPDATA\${NAME}" IDNO done
    RMDir /r "$LOCALAPPDATA\${NAME}"
    done:
SectionEnd
