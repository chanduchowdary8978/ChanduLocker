$ErrorActionPreference = "Stop"
$src = Join-Path $PSScriptRoot "dist"
$dir = Join-Path $env:LOCALAPPDATA "ChanduLocker"
$exe = Join-Path $dir "ChanduLocker.exe"
$win11 = [Environment]::OSVersion.Version.Build -ge 22000
$hkcu = [Microsoft.Win32.Registry]::CurrentUser
$verb = "Software\Classes\Directory\shell\ChanduLocker"
$link = Join-Path ([Environment]::GetFolderPath("SendTo")) "ChanduLocker.lnk"
$mark = Join-Path $dir "cert-thumbprint"
$files = "ChanduLocker.exe", "chandu_shell.dll", "ChanduLocker.msix", "ChanduLocker.cer"

# Checks before anything is changed
foreach ($f in $files) { if (-not (Test-Path (Join-Path $src $f))) { throw "Missing dist\$f. Extract the whole ZIP first." } }
if (Get-Process ChanduLocker -ErrorAction SilentlyContinue) { throw "ChanduLocker is running. Run Quick lock and close its windows first." }

$undo = New-Object System.Collections.Stack
$backup = Join-Path $env:TEMP ("chandu-backup-" + [guid]::NewGuid())
try {
  New-Item -ItemType Directory -Force $dir, $backup | Out-Null
  foreach ($f in $files) {
    $to = Join-Path $dir $f
    $old = Join-Path $backup $f
    if (Test-Path $to) { Copy-Item $to $old }
    $undo.Push({ if (Test-Path $old) { Copy-Item $old $to -Force } else { Remove-Item $to -Force -ErrorAction SilentlyContinue } }.GetNewClosure())
    Copy-Item (Join-Path $src $f) $to -Force
  }

  if (-not $hkcu.OpenSubKey($verb)) { $undo.Push({ $hkcu.DeleteSubKeyTree($verb, $false) }) }
  $key = $hkcu.CreateSubKey($verb)
  $key.SetValue("", "ChanduLocker")
  $key.SetValue("Icon", $exe)
  $key.SetValue("MultiSelectModel", "Single")
  $key.CreateSubKey("command").SetValue("", "`"$exe`" `"%1`"")

  if (-not (Test-Path $link)) { $undo.Push({ Remove-Item $link -ErrorAction SilentlyContinue }) }
  $s = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
  $s.TargetPath = $exe
  $s.Save()

  $stale = $null
  if ($win11) {
    $cer = Join-Path $dir "ChanduLocker.cer"
    $msix = Join-Path $dir "ChanduLocker.msix"
    $thumb = (New-Object Security.Cryptography.X509Certificates.X509Certificate2 $cer).Thumbprint
    if (Test-Path $mark) { $previous = (Get-Content $mark).Trim(); if ($previous -ne $thumb) { $stale = $previous } }
    if (-not (Test-Path "Cert:\LocalMachine\TrustedPeople\$thumb")) {
      "Administrator approval is needed to trust the ChanduLocker certificate."
      $p = Start-Process certutil.exe -ArgumentList "-addstore TrustedPeople `"$cer`"" -Verb RunAs -Wait -PassThru
      if ($p.ExitCode -or -not (Test-Path "Cert:\LocalMachine\TrustedPeople\$thumb")) { throw "The certificate was not trusted." }
      $undo.Push({ Start-Process certutil.exe -ArgumentList "-delstore TrustedPeople $thumb" -Verb RunAs -Wait }.GetNewClosure())
    }
    $sig = Get-AuthenticodeSignature $msix
    if ($sig.Status -ne "Valid") { throw "Package signature check failed: $($sig.Status) $($sig.StatusMessage)" }

    $installed = Get-AppxPackage ChanduLocker.Shell
    if ($installed) {
      $oldMsix = Join-Path $backup "ChanduLocker.msix"
      if (Test-Path $oldMsix) { $undo.Push({ Add-AppxPackage -Path $oldMsix -ExternalLocation $dir }.GetNewClosure()) }
      $installed | Remove-AppxPackage
    }
    Add-AppxPackage -Path $msix -ExternalLocation $dir
    if (-not (Get-AppxPackage ChanduLocker.Shell)) { throw "The package is not registered." }
    $undo.Push({ Get-AppxPackage ChanduLocker.Shell | Remove-AppxPackage })
    Set-Content $mark $thumb
  }
}
catch {
  $reason = $_
  Write-Warning "Installation failed. Rolling back."
  while ($undo.Count) {
    try { & $undo.Pop() } catch { Write-Warning "Rollback step failed: $_" }
  }
  Remove-Item $backup -Recurse -Force -ErrorAction SilentlyContinue
  Write-Host "NOT INSTALLED: $reason" -ForegroundColor Red
  exit 1
}
Remove-Item $backup -Recurse -Force -ErrorAction SilentlyContinue
if ($stale) {
  try { Start-Process certutil.exe -ArgumentList "-delstore TrustedPeople $stale" -Verb RunAs -Wait }
  catch { Write-Warning "An older ChanduLocker certificate is still trusted: $stale" }
}
"Installed. Right-click a folder to check that ChanduLocker appears."
