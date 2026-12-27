$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
cargo test --release --locked
if ($LASTEXITCODE) { throw "Tests failed" }
cargo build --release --locked --workspace
if ($LASTEXITCODE) { throw "Build failed" }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\ChanduLocker.exe, target\release\chandu_shell.dll dist\ -Force
"{0:N0} bytes" -f (Get-Item dist\ChanduLocker.exe).Length
