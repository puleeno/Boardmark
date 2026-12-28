Unicode true

!define APP_NAME "Boardmark"
!define APP_PACKAGE "boardmark"
!define APP_VERSION "0.1.0"
!define APP_PUBLISHER "Boardmark Team"
!define APP_URL "https://boardmark.app"
!define APP_HELP_URL "https://boardmark.app/help"
!define APP_UPDATE_URL "https://boardmark.app/update"
!define APP_ICON "assets\images\Appicon.svg"

!define INSTALLER_NAME "Boardmark-Setup-${APP_VERSION}.exe"
!define INSTALL_REGISTRY_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
!define INSTALL_REGISTRY_WOW64_32_KEY "Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"

!define MUI_ABORTWARNING
!define MUI_ICON "assets\images\Appicon.ico"
!define MUI_UNICON "assets\images\Appicon.ico"

!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"
!include "LogicLib.nsh"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!define MUI_HEADER_IMAGE
!define MUI_HEADERIMAGE_BITMAP
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_UNCHECKED

!define MUI_WELCOMEFINISHPAGE_TITLE "${APP_NAME} Setup"
!define MUI_WELCOMEFINISHPAGE_SUBTITLE "Chào mừng đến với trình cài đặt ${APP_NAME}"

!define MUI_INSTFILESPAGE_TITLE "${APP_NAME} ${APP_VERSION}"
!define MUI_INSTFILESPAGE_SUBTITLE "Đang cài đặt..."

!define MUI_FINISHPAGE_TITLE "${APP_NAME} ${APP_VERSION}"
!define MUI_FINISHPAGE_SUBTITLE "Cài đặt hoàn tất"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.txt"
!define MUI_FINISHPAGE_LINK "Trang chủ"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"

!define MUI_UNWELCOMEPAGE_TITLE "${APP_NAME} Gỡ cài đặt"
!define MUI_UNWELCOMEPAGE_SUBTITLE "Bạn có chắc chắn muốn gỡ cài đặt ${APP_NAME}?"

!define MUI_UNFINISHPAGE_TITLE "${APP_NAME} Đã gỡ cài đặt"
!define MUI_UNFINISHPAGE_SUBTITLE "${APP_NAME} đã được gỡ cài đặt khỏi máy tính của bạn"

RequestExecutionLevel admin
InstallDir $PROGRAMFILES64\${APP_NAME}
ShowInstDetails show
ShowUninstDetails show
CRCCheck on
XPStyle on

Section "MainSection" SEC01
    SetOutPath "$INSTDIR"

    File /r "target\release\boardmark.exe"

    ${If} FileExists "target\release\boardmark.pdb"
        File /r "target\release\boardmark.pdb"
    ${EndIf}
    File /r ".env"

    ${If} FileExists "$INSTDIR\assets\images\*"
        CreateDirectory "$INSTDIR\assets\images"
        File /r "assets\images\*"
    ${EndIf}

    ${If} FileExists "$INSTDIR\workspace.json"
        CreateDirectory "$INSTDIR"
        File /r "workspace.json"
    ${EndIf}

    WriteUninstaller "$INSTDIR\Uninstall.exe"

    CreateShortCut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\boardmark.exe" "" "$INSTDIR\boardmark.exe" 0
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\boardmark.exe" "" "$INSTDIR\boardmark.exe" 0

    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "DisplayName" "${APP_NAME} ${APP_VERSION}"
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "UninstallString" "$INSTDIR\Uninstall.exe"
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "DisplayIcon" "$INSTDIR\boardmark.exe"
    WriteRegDWORD HKLM "${INSTALL_REGISTRY_KEY}" "NoModify" 1
    WriteRegDWORD HKLM "${INSTALL_REGISTRY_KEY}" "NoRepair" 1
    WriteRegDWORD HKLM "${INSTALL_REGISTRY_KEY}" "VersionMajor" 0
    WriteRegDWORD HKLM "${INSTALL_REGISTRY_KEY}" "VersionMinor" 1
    WriteRegDWORD HKLM "${INSTALL_REGISTRY_KEY}" "IsInstalled" 1

    ${If} ${RunningX64}
        WriteRegStr HKLM "${INSTALL_REGISTRY_WOW64_32_KEY}" "DisplayName" "${APP_NAME} ${APP_VERSION}"
        WriteRegStr HKLM "${INSTALL_REGISTRY_WOW64_32_KEY}" "UninstallString" "$INSTDIR\Uninstall.exe"
    ${EndIf}

SectionEnd

Section -Post
    WriteRegStr HKLM "${INSTALL_REGISTRY_KEY}" "QuietUninstallString" "$INSTDIR\Uninstall.exe /S"
SectionEnd

Function .onInit
    ${If} ${RunningX64}
        SetRegView 64
    ${EndIf}

    ${If} ${AtLeastWinVista}
        SetShellVarContext all
    ${Else}
        SetShellVarContext current
    ${EndIf}

    !insertmacro MUI_FUNCTION_GETINSTALLDIR
    ${If} $INSTDIR == ""
        StrCpy $INSTDIR "$PROGRAMFILES64\${APP_NAME}"
    ${EndIf}
FunctionEnd

Function un.onInit
    ${If} ${RunningX64}
        SetRegView 64
    ${EndIf}
    !insertmacro MUI_UNFUNCTION_GETINSTALLDIR
FunctionEnd

Section "Uninstall"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$INSTDIR\boardmark.exe"
    Delete "$INSTDIR\boardmark.pdb"
    Delete "$INSTDIR\.env"
    Delete "$INSTDIR\workspace.json"
    Delete "$INSTDIR\workspace_synced.json"
    Delete "$INSTDIR\window_state.json"
    Delete "$INSTDIR\README.txt"

    RMDir /r "$INSTDIR\assets"
    RMDir /r "$INSTDIR"

    Delete "$SMPROGRAMS\${APP_NAME}.lnk"
    Delete "$DESKTOP\${APP_NAME}.lnk"

    DeleteRegKey HKLM "${INSTALL_REGISTRY_KEY}"
    ${If} ${RunningX64}
        DeleteRegKey HKLM "${INSTALL_REGISTRY_WOW64_32_KEY}"
    ${EndIf}
SectionEnd

Function .onInitEnd
FunctionEnd

Function un.onInitEnd
FunctionEnd

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"
