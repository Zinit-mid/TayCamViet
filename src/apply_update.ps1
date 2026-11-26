$ErrorActionPreference = 'Stop'
$target = $env:TCV_TARGET
$stage = $env:TCV_STAGE
$fresh = Join-Path $stage 'TayCamViet.exe'
$backup = Join-Path $stage 'previous.exe'
try {
    $old = Get-Process -Id ([int]$env:TCV_PARENT) -ErrorAction SilentlyContinue
    if ($old -and !$old.WaitForExit(60000)) {throw 'Ứng dụng cũ vẫn đang chạy.'}
    for ($i=0; $i -lt 30; $i++) {
        try {[IO.File]::Replace($fresh,$target,$backup); break}
        catch [IO.IOException] {if ($i -eq 29) {throw}; Start-Sleep -Milliseconds 200}
    }
    try {Start-Process -FilePath $target -WorkingDirectory ([IO.Path]::GetDirectoryName($target))}
    catch {[IO.File]::Replace($backup,$target,$null); Start-Process -FilePath $target; throw}
    [IO.Directory]::Delete($stage,$true)
} catch {
    Add-Type -AssemblyName System.Windows.Forms
    [void][Windows.Forms.MessageBox]::Show("Không hoàn tất cập nhật. $($_.Exception.Message)","Tay Cầm Việt")
}
