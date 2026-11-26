$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $base = 'https://raw.githubusercontent.com/Zinit-mid/TayCamViet/main'
    $manifest = Invoke-RestMethod -Uri "$base/update.json" -TimeoutSec 25 -Headers @{'Cache-Control'='no-cache'}
    $version = [string]$manifest.version
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or $manifest.sha256 -notmatch '^[a-fA-F0-9]{64}$') {throw 'GitHub trả về thông tin phiên bản không hợp lệ.'}
    if ([version]$version -le [version]$env:TCV_VERSION) {Write-Output 'CURRENT'; exit 0}
    $zip = Join-Path $env:TCV_STAGE 'update.zip'
    Invoke-WebRequest -UseBasicParsing -Uri "$base/dist/TayCamViet-$version.zip" -OutFile $zip -TimeoutSec 120
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $manifest.sha256) {throw 'Mã SHA-256 không khớp.'}
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $entry = $archive.GetEntry('TayCamViet.exe')
        if (!$entry -or $entry.Length -lt 2 -or $entry.Length -gt 100MB) {throw 'Tệp chương trình không hợp lệ.'}
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,(Join-Path $env:TCV_STAGE 'TayCamViet.exe'))
    } finally {$archive.Dispose()}
    Write-Output $version
} catch {[Console]::Error.WriteLine($_.Exception.Message); exit 1}
