$ErrorActionPreference = "Stop"
if (Get-Process ChanduLocker -ErrorAction SilentlyContinue) { throw "ChanduLocker is running. Run Quick lock and close its windows first." }
$hkcu = [Microsoft.Win32.Registry]::CurrentUser
$dir = Join-Path $env:LOCALAPPDATA "ChanduLocker"
$hkcu.DeleteSubKeyTree("Software\Classes\Directory\shell\ChanduLocker", $false)
$run = $hkcu.OpenSubKey("Software\Microsoft\Windows\CurrentVersion\Run", $true)
if ($run) { $run.DeleteValue("ChanduLocker", $false) }
Get-AppxPackage ChanduLocker.Shell | Remove-AppxPackage
if (Get-AppxPackage ChanduLocker.Shell) { throw "The Windows 11 package could not be removed." }
Remove-Item (Join-Path ([Environment]::GetFolderPath("SendTo")) "ChanduLocker.lnk") -ErrorAction SilentlyContinue
$mark = Join-Path $dir "cert-thumbprint"
if (Test-Path $mark) {
  $thumb = (Get-Content $mark).Trim()
  $p = Start-Process certutil.exe -ArgumentList "-delstore TrustedPeople $thumb" -Verb RunAs -Wait -PassThru
  if ($p.ExitCode) { throw "The certificate could not be removed. Run UNINSTALL.ps1 again." }
  Remove-Item $mark
}
# the menu host may still hold the DLL for a few seconds
Start-Sleep 3
Remove-Item (Join-Path $dir "chandu_shell.dll") -ErrorAction SilentlyContinue
Remove-Item (Join-Path $dir "ChanduLocker.msix"), (Join-Path $dir "ChanduLocker.cer") -ErrorAction SilentlyContinue
Remove-Item (Join-Path $dir "ChanduLocker.exe") -ErrorAction SilentlyContinue
"Removed. Locked folders stay locked; keep a copy of ChanduLocker.exe to unlock them."
