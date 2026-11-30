# Parcours de la fenêtre de test : lance Kado, rejoue des actions, capture sa seule fenêtre.
#   run-shot.ps1 "click 100 200;shot a.png;type abc;key 13"
param([string]$steps, [string]$data = "target\test-data")
Set-Location "$PSScriptRoot\.."
$env:KADO_DATA = $data
$env:SLINT_SCALE_FACTOR = "1"
$p = Start-Process target\debug\kado-mobile.exe -PassThru
Start-Sleep 3
foreach ($s in $steps.Split(';')) {
  $a = $s.Trim().Split(' ')
  if ($a[0] -eq 'shot') { & tools\ui-test\shot.ps1 "target\$($a[1])" }
  else { & tools\ui-test\input.ps1 @a }
  Start-Sleep -Milliseconds 500
}
if ($p.HasExited) { "PLANTAGE code $($p.ExitCode)" } else { Stop-Process $p }
