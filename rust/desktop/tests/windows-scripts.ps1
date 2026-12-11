#Requires -Version 7.0
param(
    [Parameter(Mandatory)][string]$Executable,
    [string]$WorkDirectory = (Join-Path $PSScriptRoot '../build/windows-script-tests')
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$desktop = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
. (Join-Path $desktop 'windows-common.ps1')
$script:checks = 0
function Assert-Throws([scriptblock]$Action) {
    $failed = $false
    try { & $Action | Out-Null } catch { $failed = $true }
    if (-not $failed) { throw 'Expected validation to reject this case.' }
    $script:checks++
}
$work = [IO.Path]::GetFullPath($WorkDirectory)
[IO.Directory]::CreateDirectory($work) | Out-Null
foreach ($name in @('windows-common.ps1', 'package-windows.ps1', 'smoke-windows.ps1')) {
    $tokens = $null; $errors = $null
    [Management.Automation.Language.Parser]::ParseFile((Join-Path $desktop $name), [ref]$tokens, [ref]$errors) | Out-Null
    if ($errors.Count -ne 0) { throw ($errors | Out-String) }
    $script:checks++
}
$pe = Get-KrdsPeInfo $Executable
if ($pe.Machine -ne 'AMD64' -or $pe.Subsystem -ne 'Windows GUI' -or $pe.Imports.Count -eq 0) { throw 'Real cross-built executable was not validated.' }
if (@($pe.Imports | Where-Object { $_ -match '(vcruntime|msvcp|api-ms-win-crt|WebView2Loader|electron|node|python)' }).Count -ne 0) { throw 'Unexpected actual release import.' }
$script:checks++
$bytes = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Executable).Path)
$peOffset = [int][BitConverter]::ToUInt32($bytes, 0x3c)
foreach ($case in @(
    @{ Name = 'not-pe.exe'; Offset = 0; Data = [byte[]]@(0, 0) },
    @{ Name = 'arm64.exe'; Offset = $peOffset + 4; Data = [BitConverter]::GetBytes([uint16]0xaa64) },
    @{ Name = 'console.exe'; Offset = $peOffset + 24 + 68; Data = [BitConverter]::GetBytes([uint16]3) },
    @{ Name = 'pe32.exe'; Offset = $peOffset + 24; Data = [BitConverter]::GetBytes([uint16]0x10b) },
    @{ Name = 'bad-offset.exe'; Offset = 0x3c; Data = [BitConverter]::GetBytes([uint32]0x7fffffff) }
)) {
    $changed = [byte[]]$bytes.Clone()
    [Array]::Copy($case.Data, 0, $changed, $case.Offset, $case.Data.Length)
    $path = Join-Path $work $case.Name
    [IO.File]::WriteAllBytes($path, $changed)
    Assert-Throws { Get-KrdsPeInfo $path }
}
$empty = Join-Path $work 'empty.exe'
[IO.File]::WriteAllBytes($empty, [byte[]]@())
Assert-Throws { Get-KrdsPeInfo $empty }
$missingAssets = Join-Path $work 'missing-assets'
[IO.Directory]::CreateDirectory($missingAssets) | Out-Null
Assert-Throws { & (Join-Path $desktop 'package-windows.ps1') -PrebuiltExecutable $Executable -AssetsDirectory $missingAssets -OutputDirectory (Join-Path $work 'bad-package') }
Assert-Throws { & (Join-Path $desktop 'package-windows.ps1') -PrebuiltExecutable (Join-Path $work 'console.exe') -OutputDirectory (Join-Path $work 'bad-package') }
# This is a driver-validator fixture, never evidence of a Windows runtime run.
$fixture = @{
    passed = $true; platform = 'windows'; webviewVersion = '130.0.0.0'
    window = @{ sizeKind = 'outer'; width = 1000; height = 760; minWidth = 640; minHeight = 480; title = 'KRDS UX 라이팅 검사기 (오프라인)'; minTrack = @{ passed = $true; width = 640; expectedWidth = 640; height = 480; expectedHeight = 480 } }
    webview = @{
        ready = $true; url = 'http://krds-offline.localhost/index.html'; title = 'KRDS UX 라이팅 검사기 (오프라인)'
        result = '오류1행 3열'; exempt = '기관 승인 예외'; status = '서울😀시'; invalid = '실패'; retained = $true
        clear = ''; empty = '검사 버튼을 누르면 결과가 여기에 표시됩니다.'; focus = 'input-text'; node = 'undefined'; require = 'undefined'; ipc = 'undefined'
        csp = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none';"
        scripts = @('http://krds-offline.localhost/dist/krds_web_product.js', 'http://krds-offline.localhost/dist/offline-wasm-bytes.js', 'http://krds-offline.localhost/dist/offline-loader.js')
        resources = @('http://krds-offline.localhost/dist/offline-loader.js')
    }
} | ConvertTo-Json -Depth 8
Assert-KrdsSmokeReport ($fixture | ConvertFrom-Json -AsHashtable)
$script:checks++
foreach ($case in @(
    @{ Key = 'result'; Value = '1행 2열' }, @{ Key = 'ipc'; Value = 'object' }, @{ Key = 'retained'; Value = $false },
    @{ Key = 'url'; Value = 'krds-offline://localhost/index.html' }, @{ Key = 'focus'; Value = 'clear-btn' },
    @{ Key = 'scripts'; Value = @() }, @{ Key = 'resources'; Value = @('https://example.test/app.js') },
    @{ Key = 'resources'; Value = @('http://krds-offline.localhost.evil.test/dist/offline-loader.js') }
)) {
    $report = $fixture | ConvertFrom-Json -AsHashtable
    $report.webview[$case.Key] = $case.Value
    Assert-Throws { Assert-KrdsSmokeReport $report }
}
$report = $fixture | ConvertFrom-Json -AsHashtable
$report.window.minTrack.width = 100
Assert-Throws { Assert-KrdsSmokeReport $report }
$report = $fixture | ConvertFrom-Json -AsHashtable
$report.window.sizeKind = 'content'
Assert-Throws { Assert-KrdsSmokeReport $report }
[ordered]@{ passed = $true; checks = $script:checks; nativeWindowsUiExecuted = $false; executable = [IO.Path]::GetFullPath($Executable) } | ConvertTo-Json
