; Suit's setup program for Windows, made with NSIS (https://nsis.sourceforge.io):
;
;   makensis -DVERSION=1.0.0 -DBIN=<folder> -DROOT=<the source> -DOUT=<file> -DSIZE=<KB>
;            -DTERMS=<id> suit.nsi
;
; <folder> holds suit.exe and suit-cli.exe, and the Python and the LaTeX Suit brings with
; it, in python\ and TinyTeX\ (packaging/bundle.py puts those together). <id> names the
; wording of Suit's licence agreement (LICENSE): build-windows.sh, which runs this, makes
; it from the file's checksum.
;
; It installs for the person who runs it, into their own folders, and so needs no
; administrator. Where Suit is installed already it updates it in place, in its folder and
; with the choices made the first time, and asks nothing but to close Suit if it is open,
; and to accept the licence agreement if it is not the one accepted then.
; Run with /S it asks nothing at all (/D=<folder> chooses the folder, the last argument).

Unicode True
ManifestDPIAware true
ManifestSupportedOS all

!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"

!define NAME "Suit"
!define PUBLISHER "Mohamed Akram Hlali"
!define OWN_KEY "Software\${NAME}"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"
!define APP_PATHS "Software\Microsoft\Windows\CurrentVersion\App Paths\suit.exe"
!define CLASSES "Software\Classes"
!define PROGID "Suit.Deck"
!define /math SIZE_MB ${SIZE} / 1024

Name "${NAME}"
Caption "${NAME} ${VERSION}"
BrandingText "${NAME} ${VERSION}"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
InstallDirRegKey HKCU "${OWN_KEY}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 64
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${NAME} setup"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 ${PUBLISHER}. All rights reserved."

; The version installed already, if any; and the choices of the options page.
Var Installed
Var WantDesktop
Var WantDecks
Var FolderField
Var DesktopBox
Var DecksBox
Var WelcomeTitle
Var WelcomeText

; The look: white pages, Suit's ink for the text, the suit along the first and the last.
!define MUI_ICON "${ROOT}/packaging/windows/suit.ico"
!define MUI_UNICON "${ROOT}/packaging/windows/suit.ico"
!define MUI_BGCOLOR "FFFFFF"
!define MUI_TEXTCOLOR "1D1D1B"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${ROOT}/packaging/windows/sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${ROOT}/packaging/windows/sidebar.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "${ROOT}/packaging/windows/header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "${ROOT}/packaging/windows/header.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE_UNBITMAP_STRETCH AspectFitHeight
!define MUI_ABORTWARNING
!define MUI_ABORTWARNING_TEXT "Leave without installing Suit?"

!define MUI_WELCOMEPAGE_TITLE "$WelcomeTitle"
!define MUI_WELCOMEPAGE_TEXT "$WelcomeText"
!insertmacro MUI_PAGE_WELCOME

!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipWhenAccepted
!define MUI_PAGE_HEADER_TEXT "Licence agreement"
!define MUI_PAGE_HEADER_SUBTEXT "Suit is not open source. Read what its licence allows before you install it."
!define MUI_LICENSEPAGE_TEXT_TOP "Suit's licence agreement. Scroll down to read all of it."
!insertmacro MUI_PAGE_LICENSE "${ROOT}/LICENSE"

Page custom OptionsPage OptionsLeave

!define MUI_PAGE_HEADER_TEXT "Installing Suit"
!define MUI_PAGE_HEADER_SUBTEXT "Suit, its Python with Manim, and LaTeX: about ${SIZE_MB} MB."
!define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "Done"
!define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "Suit is ready."
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "Suit is ready"
!define MUI_FINISHPAGE_TEXT "Find it in the Start menu by typing its name.$\r$\n$\r$\nTo begin, open the sample deck from Suit's Menu, or choose New from a template… there."
!define MUI_FINISHPAGE_RUN "$INSTDIR\suit.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Suit now"
!insertmacro MUI_PAGE_FINISH

!define MUI_WELCOMEPAGE_TITLE "Remove Suit"
!define MUI_WELCOMEPAGE_TEXT "Suit, its Python and its LaTeX are taken off this computer.$\r$\n$\r$\nYour decks are yours and stay where they are. So do the pieces and templates you kept in Suit's library."
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
    ReadRegStr $Installed HKCU "${UNINSTALL_KEY}" "DisplayVersion"
    ; Not there yet: a shortcut on the desktop, and decks opened by Suit. Updating: the
    ; choices made then. Suit 0.2 asked nothing and made a desktop shortcut.
    StrCpy $WantDesktop 1
    StrCpy $WantDecks 1
    ${If} $Installed != ""
        ReadRegStr $0 HKCU "${OWN_KEY}" "DesktopShortcut"
        ${If} $0 != ""
            StrCpy $WantDesktop $0
        ${EndIf}
        ReadRegStr $0 HKCU "${OWN_KEY}" "OpenDecks"
        ${If} $0 != ""
            StrCpy $WantDecks $0
        ${EndIf}
        StrCpy $WelcomeTitle "Update Suit to ${VERSION}"
        StrCpy $WelcomeText "Suit $Installed is installed in$\r$\n$INSTDIR$\r$\n$\r$\nIt will be updated to ${VERSION}, in the same place. Your decks, your library and your settings are kept.$\r$\n$\r$\nClose Suit first if it is open, then click Next."
    ${Else}
        StrCpy $WelcomeTitle "Suit ${VERSION}"
        StrCpy $WelcomeText "A visual editor for Manim slides: animated mathematical presentations, made by clicking instead of writing Python.$\r$\n$\r$\nEverything Suit needs comes with it: a Python of its own with Manim in it, and LaTeX for formulas. They go into Suit's folder, for Suit alone. Nothing has to be downloaded afterwards, and no administrator is needed.$\r$\n$\r$\nClick Next to continue."
    ${EndIf}
FunctionEnd

; The licence agreement is asked again only when its wording changed since it was accepted
; (Suit 0.2 and earlier had another licence, and asked nothing).
Function SkipWhenAccepted
    ReadRegStr $0 HKCU "${OWN_KEY}" "LicenceAccepted"
    ${If} $0 == "${TERMS}"
        Abort
    ${EndIf}
FunctionEnd

; Where Suit goes and how it fits in, on one page.
Function OptionsPage
    ${If} $Installed != ""
        Abort
    ${EndIf}
    !insertmacro MUI_HEADER_TEXT "Where and how" "Suit's folder, and how it fits in with Windows."
    nsDialogs::Create 1018
    Pop $0
    ${If} $0 == error
        Abort
    ${EndIf}

    ${NSD_CreateLabel} 0 0 100% 10u "Suit goes into this folder, which is yours alone:"
    Pop $0
    ${NSD_CreateDirRequest} 0 13u 78% 13u "$INSTDIR"
    Pop $FolderField
    ${NSD_CreateBrowseButton} 80% 12u 20% 15u "Change…"
    Pop $0
    ${NSD_OnClick} $0 OnChangeFolder
    ${NSD_CreateLabel} 0 30u 100% 10u "It takes about ${SIZE_MB} MB there. No administrator is needed."
    Pop $0
    SetCtlColors $0 6B6B66 transparent

    ${NSD_CreateCheckbox} 0 52u 100% 12u "Put a shortcut to Suit on the desktop"
    Pop $DesktopBox
    ${If} $WantDesktop == 1
        ${NSD_Check} $DesktopBox
    ${EndIf}
    ${NSD_CreateCheckbox} 0 70u 100% 12u "Open Suit decks with a double-click"
    Pop $DecksBox
    ${If} $WantDecks == 1
        ${NSD_Check} $DecksBox
    ${EndIf}
    ${NSD_CreateLabel} 12u 84u 88% 30u "A deck is a .json file (name.suit.json). Suit opens .json files only if no other program has been chosen for them; it is offered under Open with in any case."
    Pop $0
    SetCtlColors $0 6B6B66 transparent

    nsDialogs::Show
FunctionEnd

Function OnChangeFolder
    ${NSD_GetText} $FolderField $0
    nsDialogs::SelectFolderDialog "The folder Suit goes into" "$0"
    Pop $0
    ${If} $0 == error
        Return
    ${EndIf}
    ; A folder of its own inside the one chosen, unless that is one already.
    StrCpy $1 $0 "" -5
    ${If} $1 != "\${NAME}"
        StrCpy $0 "$0\${NAME}"
    ${EndIf}
    ${NSD_SetText} $FolderField $0
FunctionEnd

Function OptionsLeave
    ${NSD_GetText} $FolderField $INSTDIR
    ${NSD_GetState} $DesktopBox $0
    ${If} $0 == ${BST_CHECKED}
        StrCpy $WantDesktop 1
    ${Else}
        StrCpy $WantDesktop 0
    ${EndIf}
    ${NSD_GetState} $DecksBox $0
    ${If} $0 == ${BST_CHECKED}
        StrCpy $WantDecks 1
    ${Else}
        StrCpy $WantDecks 0
    ${EndIf}
FunctionEnd

; Waits until nothing of Suit's in its folder is running: Windows does not let a running
; program be replaced. Suit itself, the command line, and the Python that draws for them.
!macro IsInUse FILE
    ClearErrors
    ${If} ${FileExists} "${FILE}"
        FileOpen $0 "${FILE}" a
        ${If} ${Errors}
            StrCpy $1 1
        ${Else}
            FileClose $0
        ${EndIf}
    ${EndIf}
!macroend

Function MakeWay
    StrCpy $2 0
    again:
        StrCpy $1 0
        !insertmacro IsInUse "$INSTDIR\suit.exe"
        !insertmacro IsInUse "$INSTDIR\suit-cli.exe"
        !insertmacro IsInUse "$INSTDIR\python\python.exe"
        ${If} $1 == 0
            Return
        ${EndIf}
        ${If} ${Silent}
            ; Asked nothing: wait a while for it to close, then give up.
            IntOp $2 $2 + 1
            ${If} $2 > 30
                SetErrorLevel 3
                Quit
            ${EndIf}
            Sleep 2000
            Goto again
        ${EndIf}
        MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Suit is open. Close it, and any presentation or export it is making, then click Retry." IDRETRY again
        Quit
FunctionEnd

Section "Suit" SecSuit
    SectionIn RO
    Call MakeWay
    SetOutPath "$INSTDIR"

    ; What older Suits put here and this one does not use, and the Python and LaTeX of
    ; the last one, which are replaced as a whole rather than mixed with the new ones.
    Delete "$INSTDIR\setup-manim.ps1"
    Delete "$INSTDIR\requirements.txt"
    Delete "$INSTDIR\constraints.txt"
    Delete "$INSTDIR\suit.ico"
    RMDir /r "$INSTDIR\python"
    RMDir /r "$INSTDIR\TinyTeX"
    RMDir /r "$INSTDIR\licenses"
    Delete "$INSTDIR\examples\*.suit.json"

    File "${BIN}/suit.exe"
    File "${BIN}/suit-cli.exe"
    File "/oname=LICENSE.txt" "${ROOT}/LICENSE"
    File "/oname=THIRD-PARTY.txt" "${ROOT}/packaging/THIRD-PARTY.md"
    File /r "${BIN}/python"
    File /r "${BIN}/TinyTeX"
    SetOutPath "$INSTDIR\licenses"
    File "${ROOT}/crates/ui/assets/fonts/Inter-LICENSE.txt"
    File "${ROOT}/packaging/licenses/Phosphor-LICENSE.txt"
    File "${ROOT}/packaging/licenses/RUST-CRATES.txt"
    SetOutPath "$INSTDIR\examples"
    File "${ROOT}/examples/*.suit.json"
    SetOutPath "$INSTDIR"

    WriteUninstaller "$INSTDIR\uninstall.exe"
    WriteRegStr HKCU "${OWN_KEY}" "InstallDir" "$INSTDIR"
    WriteRegStr HKCU "${OWN_KEY}" "Version" "${VERSION}"
    WriteRegStr HKCU "${OWN_KEY}" "DesktopShortcut" "$WantDesktop"
    WriteRegStr HKCU "${OWN_KEY}" "OpenDecks" "$WantDecks"
    WriteRegStr HKCU "${OWN_KEY}" "LicenceAccepted" "${TERMS}"

    ; One entry in the Start menu, found by typing its name. Suit 0.2 made a folder.
    Delete "$SMPROGRAMS\${NAME}\*.lnk"
    RMDir "$SMPROGRAMS\${NAME}"
    CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\suit.exe" "" "$INSTDIR\suit.exe" 0 SW_SHOWNORMAL "" "Make Manim slides by clicking"
    ${If} $WantDesktop == 1
        CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\suit.exe" "" "$INSTDIR\suit.exe" 0 SW_SHOWNORMAL "" "Make Manim slides by clicking"
    ${Else}
        Delete "$DESKTOP\${NAME}.lnk"
    ${EndIf}

    ; So that "suit" typed in Run (Windows+R) starts it.
    WriteRegStr HKCU "${APP_PATHS}" "" "$INSTDIR\suit.exe"
    WriteRegStr HKCU "${APP_PATHS}" "Path" "$INSTDIR"

    ; So that Windows lists it among the installed programs, in Settings → Apps.
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Comments" "A visual editor for Manim slides"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\suit.exe,0"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" ${SIZE}

    Call RegisterDecks

    ; Suit 0.1 had Manim installed separately, into a Python environment of its own. It
    ; is not used any more, and is several hundred megabytes: it goes if that is wanted.
    ${IfNot} ${Silent}
    ${AndIf} ${FileExists} "$LOCALAPPDATA\${NAME}\venv\Scripts\python.exe"
        MessageBox MB_YESNO|MB_ICONQUESTION "Suit brings Manim with it now. Remove the Manim that was set up for an earlier Suit?$\r$\n$\r$\n$LOCALAPPDATA\${NAME}\venv" IDNO +2
        RMDir /r "$LOCALAPPDATA\${NAME}\venv"
    ${EndIf}
SectionEnd

; Decks are files ending in .suit.json, and Windows goes by the last ending alone: there
; is no telling a deck from any other .json file. So Suit is a program that opens .json
; files, offered under Open with, and the one that opens them only where no other
; program has been chosen for them, by the person or by an installed program.
Function RegisterDecks
    WriteRegStr HKCU "${CLASSES}\${PROGID}" "" "Suit deck"
    WriteRegStr HKCU "${CLASSES}\${PROGID}" "FriendlyTypeName" "Suit deck"
    WriteRegStr HKCU "${CLASSES}\${PROGID}\DefaultIcon" "" "$INSTDIR\suit.exe,0"
    WriteRegStr HKCU "${CLASSES}\${PROGID}\shell\open\command" "" '"$INSTDIR\suit.exe" "%1"'
    WriteRegStr HKCU "${CLASSES}\Applications\suit.exe" "FriendlyAppName" "${NAME}"
    WriteRegStr HKCU "${CLASSES}\Applications\suit.exe\shell\open\command" "" '"$INSTDIR\suit.exe" "%1"'
    WriteRegStr HKCU "${CLASSES}\Applications\suit.exe\SupportedTypes" ".json" ""
    WriteRegStr HKCU "${CLASSES}\.json\OpenWithProgids" "${PROGID}" ""

    ${If} $WantDecks == 1
        ReadRegStr $0 HKCR ".json" ""
        ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.json\UserChoice" "ProgId"
        ${If} $0 == ""
        ${AndIf} $1 == ""
            WriteRegStr HKCU "${CLASSES}\.json" "" "${PROGID}"
        ${EndIf}
    ${Else}
        ReadRegStr $0 HKCU "${CLASSES}\.json" ""
        ${If} $0 == "${PROGID}"
            DeleteRegValue HKCU "${CLASSES}\.json" ""
        ${EndIf}
    ${EndIf}
    ; Tells Explorer the programs for files have changed.
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
FunctionEnd

Function un.onInit
    ; Suit cannot be removed while it runs; nor can it be removed from under the person.
    ${IfNot} ${FileExists} "$INSTDIR\suit.exe"
        Return
    ${EndIf}
    ClearErrors
    FileOpen $0 "$INSTDIR\suit.exe" a
    ${If} ${Errors}
        ${IfNot} ${Silent}
            MessageBox MB_OK|MB_ICONEXCLAMATION "Suit is open. Close it, then remove it again."
        ${EndIf}
        SetErrorLevel 3
        Quit
    ${EndIf}
    FileClose $0
FunctionEnd

Section "Uninstall"
    Delete "$INSTDIR\suit.exe"
    Delete "$INSTDIR\suit-cli.exe"
    Delete "$INSTDIR\suit.ico"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\THIRD-PARTY.txt"
    RMDir /r "$INSTDIR\python"
    RMDir /r "$INSTDIR\TinyTeX"
    RMDir /r "$INSTDIR\licenses"
    Delete "$INSTDIR\examples\*.suit.json"
    RMDir "$INSTDIR\examples"
    ; What Suit 0.1 left, should it be there still.
    Delete "$INSTDIR\setup-manim.ps1"
    Delete "$INSTDIR\requirements.txt"
    Delete "$INSTDIR\constraints.txt"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"

    Delete "$SMPROGRAMS\${NAME}.lnk"
    Delete "$SMPROGRAMS\${NAME}\*.lnk"
    RMDir "$SMPROGRAMS\${NAME}"
    Delete "$DESKTOP\${NAME}.lnk"

    ReadRegStr $0 HKCU "${CLASSES}\.json" ""
    ${If} $0 == "${PROGID}"
        DeleteRegValue HKCU "${CLASSES}\.json" ""
    ${EndIf}
    DeleteRegValue HKCU "${CLASSES}\.json\OpenWithProgids" "${PROGID}"
    DeleteRegKey /ifempty HKCU "${CLASSES}\.json\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "${CLASSES}\.json"
    DeleteRegKey HKCU "${CLASSES}\${PROGID}"
    DeleteRegKey HKCU "${CLASSES}\Applications\suit.exe"
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
    DeleteRegKey HKCU "${APP_PATHS}"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    DeleteRegKey HKCU "${OWN_KEY}"

    ; What Suit keeps for the person, in %LOCALAPPDATA%\Suit. Their own pieces and
    ; templates (library) and the copies of unsaved decks (recovery) are their work, and
    ; stay. The rest goes if that is wanted; a silent uninstall leaves it all.
    ${IfNot} ${Silent}
    ${AndIf} ${FileExists} "$LOCALAPPDATA\${NAME}\*.*"
        MessageBox MB_YESNO|MB_ICONQUESTION "Also remove what Suit kept to work faster: what Manim has typeset, the list of decks opened lately and the chosen theme?$\r$\n$\r$\nThe pieces and templates you kept in the library stay, in$\r$\n$LOCALAPPDATA\${NAME}\library" IDNO kept
        RMDir /r "$LOCALAPPDATA\${NAME}\cache"
        RMDir /r "$LOCALAPPDATA\${NAME}\venv"
        Delete "$LOCALAPPDATA\${NAME}\recent.json"
        Delete "$LOCALAPPDATA\${NAME}\settings.json"
        Delete "$LOCALAPPDATA\${NAME}\suit-did-not-start.txt"
        RMDir "$LOCALAPPDATA\${NAME}\recovery"
        RMDir "$LOCALAPPDATA\${NAME}"
        kept:
    ${EndIf}
SectionEnd
