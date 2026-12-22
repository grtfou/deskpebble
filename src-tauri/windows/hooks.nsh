; Extra steps of the Windows installer (`installerHooks` in tauri.conf.json).
;
; Quits a running DeskPebble the way its menu does, before the installer's
; own check closes it. That check makes the program exit at once: the notes
; are not asked to save, and when the new copy was started right after the
; installation, it hung on the first click on a date.
;
; A copy that does not go within 5 s (one too old to know `--quit`, or one
; that hangs) is left to the installer's own check.

!macro QUIT_RUNNING_COPY
  Push $0
  Push $1
  ; 0: found, 1: not found
  nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
  Pop $0
  ${If} $0 = 0
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    DetailPrint "Closing ${PRODUCTNAME}..."
    ; Not ExecWait: if the running copy went away just now, a copy that does
    ; not know `--quit` would start normally and never return.
    Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --quit'
    ; Up to 25 x 200 ms = 5 s.
    StrCpy $1 0
    ${Do}
      Sleep 200
      IntOp $1 $1 + 1
      nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
      Pop $0
      ${If} $0 <> 0
        ; It is gone. WebView2 runs in processes of its own, which may take
        ; a moment longer to let go of the shared data folder.
        Sleep 3000
        ${ExitDo}
      ${EndIf}
    ${LoopUntil} $1 >= 25
  ${EndIf}
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro QUIT_RUNNING_COPY
!macroend

; Also used when the installer's "uninstall first" choice is picked.
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro QUIT_RUNNING_COPY
!macroend
