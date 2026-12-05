#Requires -Version 7.0
[CmdletBinding()]
param(
    [string]$AssetsDirectory = (Join-Path $PSScriptRoot '../web-product/offline-dist'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'dist'),
    [string]$TargetDirectory = (Join-Path $PSScriptRoot 'build/windows-native'),
    [string]$PrebuiltExecutable,
    [string]$Toolchain = '1.99.1'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'windows-common.ps1')
$assets = (Resolve-Path -LiteralPath $AssetsDirectory).Path
$assetNames = @('index.html', 'dist/offline-loader.js', 'dist/offline-wasm-bytes.js', 'dist/krds_web_product.js', 'dist/krds_web_product_bg.wasm')
foreach ($name in $assetNames) {
    if (-not (Test-Path -LiteralPath (Join-Path $assets $name) -PathType Leaf)) { throw "Missing Rust offline asset: $name" }
}
if ($PrebuiltExecutable) {
    $binary = (Resolve-Path -LiteralPath $PrebuiltExecutable).Path
    $mode = 'prebuilt'
} else {
    if (-not $IsWindows) { throw 'Native packaging builds require Windows MSVC; use cross-windows.sh and -PrebuiltExecutable on macOS.' }
    $target = [IO.Path]::GetFullPath($TargetDirectory)
    $previousAssets = $env:KRDS_DESKTOP_ASSETS_DIR
    $previousFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
    try {
        $env:KRDS_DESKTOP_ASSETS_DIR = $assets
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
        & cargo "+$Toolchain" build --manifest-path (Join-Path $PSScriptRoot 'Cargo.toml') --target x86_64-pc-windows-msvc --target-dir $target --release --locked --bin krds-offline
        if ($LASTEXITCODE -ne 0) { throw "Native Windows MSVC build failed: $LASTEXITCODE" }
    } finally {
        $env:KRDS_DESKTOP_ASSETS_DIR = $previousAssets
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $previousFlags
    }
    $binary = Join-Path $target 'x86_64-pc-windows-msvc/release/krds-offline.exe'
    $mode = 'native-msvc'
}
$pe = Get-KrdsPeInfo $binary
foreach ($import in $pe.Imports) {
    if ($import -match '^(VCRUNTIME|MSVCP|api-ms-win-crt|WebView2Loader\.)' -or $import -match '(electron|node|python)') { throw "Unexpected runtime dependency: $import; build with static CRT and the locked WebView2 loader." }
}
$output = [IO.Path]::GetFullPath($OutputDirectory)
[IO.Directory]::CreateDirectory($output) | Out-Null
$staging = Join-Path $output ('.windows-staging-' + [Guid]::NewGuid())
$tempZip = $staging + '.zip'
[IO.Directory]::CreateDirectory($staging) | Out-Null
try {
    Copy-Item -LiteralPath $binary -Destination (Join-Path $staging 'krds-offline.exe')
    foreach ($name in @('smoke-windows.ps1', 'windows-common.ps1', 'WINDOWS.md')) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $staging $name)
    }
    $manifest = [ordered]@{
        target = 'x86_64-pc-windows-msvc'; mode = $mode; toolchain = $(if ($mode -eq 'native-msvc') { $Toolchain } else { $null })
        executableSha256 = (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash.ToLowerInvariant()
        imports = @($pe.Imports); webviewRuntime = 'Microsoft Edge WebView2 Evergreen x64 (installed separately)'
        assetInputs = @(
            foreach ($name in $assetNames) {
                [ordered]@{ path = $name; sha256 = (Get-FileHash -LiteralPath (Join-Path $assets $name) -Algorithm SHA256).Hash.ToLowerInvariant() }
            }
        )
    }
    [IO.File]::WriteAllText((Join-Path $staging 'manifest.json'), ($manifest | ConvertTo-Json -Depth 8) + "`n", [Text.UTF8Encoding]::new($false))
    $checksums = @(Get-ChildItem -LiteralPath $staging -File | Sort-Object Name | ForEach-Object { (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name })
    [IO.File]::WriteAllText((Join-Path $staging 'SHA256SUMS'), ($checksums -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
    # Stable entry order/timestamps make packaging the same EXE and inputs repeatable.
    $payloadFiles = @(Get-ChildItem -LiteralPath $staging -File | Sort-Object Name)
    foreach ($file in $payloadFiles) { [IO.File]::SetLastWriteTime($file.FullName, [datetime]'2000-01-01T00:00:00') }
    Compress-Archive -Path $payloadFiles.FullName -DestinationPath $tempZip -CompressionLevel Optimal
    $package = Join-Path $output 'krds-offline-windows-x64'
    $zip = $package + '.zip'
    if (Test-Path -LiteralPath $package) { Remove-Item -LiteralPath $package -Recurse -Force }
    Move-Item -LiteralPath $staging -Destination $package
    Move-Item -LiteralPath $tempZip -Destination $zip -Force
    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText(($zip + '.sha256'), "$hash  krds-offline-windows-x64.zip`n", [Text.UTF8Encoding]::new($false))
    [ordered]@{ artifact = $zip; sha256 = $hash; binary = (Join-Path $package 'krds-offline.exe'); imports = @($pe.Imports) } | ConvertTo-Json -Depth 4
} finally {
    if (Test-Path -LiteralPath $staging) { Remove-Item -LiteralPath $staging -Recurse -Force }
    if (Test-Path -LiteralPath $tempZip) { Remove-Item -LiteralPath $tempZip -Force }
}
