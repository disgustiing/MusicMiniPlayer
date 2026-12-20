param([switch]$Uninstall)
$ErrorActionPreference = 'Stop'
$root = 'HKCU:\Software\Mozilla\NativeMessagingHosts\musicminiplayer_yandex'
if ($Uninstall) {
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root }
    return
}
$exe = Join-Path $PSScriptRoot 'yandex-music-host.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Missing $exe" }
$manifest = Join-Path $PSScriptRoot 'musicminiplayer_yandex.json'
$json = [ordered]@{
    name = 'musicminiplayer_yandex'
    description = 'MusicMiniPlayer local Firefox host'
    path = $exe
    type = 'stdio'
    allowed_extensions = @('yandex-music@musicminiplayer.local')
} | ConvertTo-Json
[IO.File]::WriteAllText($manifest, $json, [Text.UTF8Encoding]::new($false))
New-Item -Path $root -Force | Out-Null
Set-Item -LiteralPath $root -Value $manifest
