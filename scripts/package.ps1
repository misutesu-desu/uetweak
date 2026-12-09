# Builds the release exe and packs dist\UETweak-<version>-win64.zip.
# Run from a shell where the MSVC linker is found, for example after vcvars64.bat.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$name = "UETweak-$version-win64"
$stage = Join-Path $root "dist\$name"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force (Join-Path $stage 'licenses') | Out-Null

Copy-Item target\release\uetweak.exe (Join-Path $stage 'UETweak.exe')
Copy-Item README.md, LICENSE $stage
Copy-Item assets\fonts\chakra-petch\OFL.txt (Join-Path $stage 'licenses\OFL-ChakraPetch.txt')
Copy-Item assets\fonts\ibm-plex\OFL.txt (Join-Path $stage 'licenses\OFL-IBMPlex.txt')

$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
# tar.exe writes forward slashes; Compress-Archive in Windows PowerShell 5.1 writes backslashes
# that some unzip tools turn into file names.
tar.exe -a -c -f $zip -C $stage *
if ($LASTEXITCODE -ne 0) { throw "tar failed" }
Get-Item $zip | Select-Object Name, Length
