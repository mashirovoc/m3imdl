# インストーラー(自作)を作る: アプリを release ビルドして payload.zip にまとめ、インストーラーをビルドして out/ に置く
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$dev = "$root/dev"
Push-Location $dev
cargo build --release
$ok = $LASTEXITCODE
Pop-Location
if ($ok -ne 0) { exit 1 }

# 配るものだけを stage/ に集める (エンジンは初回起動時にアプリが取得するので入れない)
$stage = "$PSScriptRoot/stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force "$stage/assets/fonts" | Out-Null
Copy-Item "$dev/target/release/m3imdl.exe" $stage
Copy-Item "$dev/assets/chibi_n.png", "$dev/assets/icon.png", "$dev/assets/icon.ico" "$stage/assets"
Copy-Item "$dev/assets/fonts/LINESeedJP_OTF_Rg.otf", "$dev/assets/fonts/LINESeedJP_OTF_Bd.otf", "$dev/assets/fonts/OFL-LINESeedJP.txt" "$stage/assets/fonts"

$zip = "$PSScriptRoot/payload.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path "$stage/*" -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force

Set-Location $PSScriptRoot
cargo build --release
if ($LASTEXITCODE -ne 0) { exit 1 }
$ver = (Select-String -Path "$dev/Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force out | Out-Null
Copy-Item target/release/m3imdl-setup.exe "out/m3imdl-setup-$ver.exe" -Force
Write-Host "setup/out/m3imdl-setup-$ver.exe を作りました"
