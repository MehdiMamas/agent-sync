; NSIS hooks of the Windows installer (tauri.conf.json bundle.windows.nsis.installerHooks).

; Before an uninstall, remove the scheduled tasks of group jobs (\agent-sync\<id>, see
; docs/architecture.md section 16). An update runs no uninstaller, and this skips /UPDATE
; anyway, so updates keep the tasks. The acceptances stay in ~/.agent-sync/app/jobs.json: a
; reinstall registers the accepted jobs again.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$INSTDIR\agent-sync.exe" remove-jobs'
    Pop $0
  ${EndIf}
!macroend

; Before an install: v2.2.4 was installed as `claude-sync` (its own folder and uninstall key), so
; the new installer would leave two apps side by side. Run the old uninstaller silently, in
; /UPDATE mode: that keeps the user's data (~/.claude-sync is never touched by an uninstaller),
; the old start-at-login entry and the scheduled tasks. The app moves the login entry and
; re-registers the tasks at its first start (a new program path re-registers every task), and
; removes the old ones. The old shortcuts are removed here; /UPDATE leaves them. The key is
; HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\<productName> (currentUser mode).
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\claude-sync" "UninstallString"
  ${If} $R0 != ""
    StrCpy $R2 $R0 1
    ${If} $R2 == '"'
      StrCpy $R0 $R0 "" 1
      StrCpy $R0 $R0 -1
    ${EndIf}
    ; the install folder is stored quoted too
    ReadRegStr $R1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\claude-sync" "InstallLocation"
    StrCpy $R2 $R1 1
    ${If} $R2 == '"'
      StrCpy $R1 $R1 "" 1
      StrCpy $R1 $R1 -1
    ${EndIf}
    ; an empty folder would make `_?=` run the uninstaller detached; a failed uninstall leaves
    ; its files in place (nothing is deleted after it)
    ${If} $R1 != ""
    ${AndIf} ${FileExists} "$R0"
      ExecWait '"$R0" /S /UPDATE _?=$R1' $0
      ${If} $0 == 0
        Delete "$R0"
        RMDir "$R1"
        ; only after a good uninstall: the old app is gone, so its shortcuts are dead
        Delete "$SMPROGRAMS\claude-sync.lnk"
        Delete "$DESKTOP\claude-sync.lnk"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
