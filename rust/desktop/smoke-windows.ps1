#Requires -Version 7.0
[CmdletBinding()]
param(
    [string]$Executable = (Join-Path $PSScriptRoot 'krds-offline.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'smoke-evidence'),
    [ValidateRange(25, 300)][int]$TimeoutSeconds = 60
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'windows-common.ps1')
if (-not $IsWindows) { throw 'This smoke invocation requires an actual Windows desktop and WebView2 Runtime.' }
$binary = (Resolve-Path -LiteralPath $Executable).Path
Get-KrdsPeInfo $binary | Out-Null
$runtimeKey = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$runtimeVersion = $null
foreach ($key in @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$runtimeKey",
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$runtimeKey",
    "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$runtimeKey"
)) {
    $pv = Get-ItemPropertyValue -LiteralPath $key -Name pv -ErrorAction SilentlyContinue
    if ($pv -and [version]$pv -gt [version]'0.0.0.0') { $runtimeVersion = $pv; break }
}
if (-not $runtimeVersion) { throw 'Install Microsoft Edge WebView2 Evergreen x64 Runtime first: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution' }
$output = [IO.Path]::GetFullPath($OutputDirectory)
[IO.Directory]::CreateDirectory($output) | Out-Null
$stdout = Join-Path $output 'windows-smoke.stdout.log'
$stderr = Join-Path $output 'windows-smoke.stderr.log'
foreach ($path in @($stdout, $stderr, (Join-Path $output 'windows-smoke.json'))) {
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
}
# GUI-subsystem programs need an explicit process wait; bare invocation can return early.
$process = Start-Process -FilePath $binary -ArgumentList '--smoke' -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr
if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
    $process.Kill($true)
    $process.WaitForExit()
    throw "Native Windows smoke timed out after $TimeoutSeconds seconds; logs: $output"
}
$process.WaitForExit()
if ($process.ExitCode -ne 0) { throw "Native Windows smoke exited $($process.ExitCode); logs: $output" }
$utf8 = [Text.UTF8Encoding]::new($false)
$text = [IO.File]::ReadAllText($stdout, $utf8)
$reports = @($text -split '\r?\n' | Where-Object { $_.StartsWith('{') })
if ($reports.Count -ne 1 -or $text -notmatch '(?m)^Native desktop smoke: passed\r?$') { throw "Native Windows smoke did not emit its success report; logs: $output" }
$report = $reports[0] | ConvertFrom-Json -AsHashtable
Assert-KrdsSmokeReport $report
[IO.File]::WriteAllText((Join-Path $output 'windows-smoke.json'), ($report | ConvertTo-Json -Depth 12) + "`n", $utf8)
Write-Output "Native Windows smoke passed with installed WebView2 $runtimeVersion, active runtime $($report.webviewVersion); evidence: $output"
