!macro NSIS_HOOK_POSTINSTALL
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "$p = [Environment]::GetEnvironmentVariable(\"Path\", \"User\"); if ($p -notlike \"*$INSTDIR*\") { [Environment]::SetEnvironmentVariable(\"Path\", \"$p;$INSTDIR\", \"User\") }"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "$p = [Environment]::GetEnvironmentVariable(\"Path\", \"User\"); $new = ($p -split \";\" | Where-Object { $_ -ne \"$INSTDIR\" -and $_ -ne \"\" }) -join \";\"; [Environment]::SetEnvironmentVariable(\"Path\", $new, \"User\")"'
!macroend