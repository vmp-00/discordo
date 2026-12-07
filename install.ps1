# Pasang Discordo portable dari rilis GitHub terbaru, lalu tambahkan ke PATH pengguna.
#   irm https://raw.githubusercontent.com/vmp-00/discordo/main/install.ps1 | iex
$ErrorActionPreference = 'Stop'

$repo = 'vmp-00/discordo'
$name = 'discordo-desktop-windows-x64.exe'

$release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" `
  -Headers @{ 'User-Agent' = 'discordo-install' }
$asset = $release.assets | Where-Object { $_.name -eq $name } | Select-Object -First 1
if (-not $asset) { throw "Aset $name tidak ada di rilis $($release.tag_name)." }

$dir = Join-Path $env:LOCALAPPDATA 'Discordo'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$out = Join-Path $dir 'discordo.exe'

Write-Host "Mengunduh Discordo $($release.tag_name) ($([math]::Round($asset.size / 1MB, 1)) MB)"
Invoke-WebRequest $asset.browser_download_url -OutFile $out

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath -notlike "*$dir*") {
  [Environment]::SetEnvironmentVariable('Path', "$userPath;$dir", 'User')
  Write-Host "PATH pengguna ditambah $dir (berlaku di terminal baru)"
}

Write-Host "Terpasang: $out"
Write-Host "Jalankan: discordo"
