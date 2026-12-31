; 保存为带 BOM 的 UTF-8，避免 NSIS 在其他编码的系统上误读中文。
; 安装短命令 ponymail。WindowsApps 默认已在当前用户的 PATH 中，
; 放一个转发脚本即可，不必修改 PATH，也就没有截断或覆盖它的风险。
!define PONYMAIL_COMMAND "$LOCALAPPDATA\Microsoft\WindowsApps\ponymail.cmd"

!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$LOCALAPPDATA\Microsoft\WindowsApps"
  ClearErrors
  FileOpen $0 "${PONYMAIL_COMMAND}" w
  ${IfNot} ${Errors}
    FileWrite $0 '@"$INSTDIR\ponymail-desktop.exe" %*$\r$\n'
    FileClose $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; 更新时旧版本的卸载程序也会运行，随后安装程序会重新写入。
  Delete "${PONYMAIL_COMMAND}"
!macroend
