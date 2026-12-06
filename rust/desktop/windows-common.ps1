#Requires -Version 7.0
Set-StrictMode -Version Latest

function Get-KrdsPeInfo {
    param([Parameter(Mandatory)][string]$Path)
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Path).Path)
    if ($bytes.Length -lt 64 -or $bytes[0] -ne 0x4d -or $bytes[1] -ne 0x5a) { throw 'Not a Windows PE executable: missing DOS header.' }
    $pe = [int][BitConverter]::ToUInt32($bytes, 0x3c)
    if ($pe -lt 64 -or [long]$pe + 24 -gt $bytes.Length -or [BitConverter]::ToUInt32($bytes, $pe) -ne 0x4550) { throw 'Invalid Windows PE signature or offset.' }
    $machine = [BitConverter]::ToUInt16($bytes, $pe + 4)
    $sectionCount = [BitConverter]::ToUInt16($bytes, $pe + 6)
    $optionalSize = [BitConverter]::ToUInt16($bytes, $pe + 20)
    $optional = $pe + 24
    if ($machine -ne 0x8664) { throw 'Expected an x86-64 Windows MSVC executable.' }
    if ($optionalSize -lt 128 -or [long]$optional + $optionalSize + 40 * $sectionCount -gt $bytes.Length) { throw 'Truncated Windows PE headers.' }
    if ([BitConverter]::ToUInt16($bytes, $optional) -ne 0x20b) { throw 'Expected PE32+ optional header.' }
    if ([BitConverter]::ToUInt16($bytes, $optional + 68) -ne 2) { throw 'Expected Windows GUI subsystem; console builds are not release packages.' }
    $sections = @(
        for ($i = 0; $i -lt $sectionCount; $i++) {
            $s = $optional + $optionalSize + 40 * $i
            [pscustomobject]@{
                Address = [BitConverter]::ToUInt32($bytes, $s + 12)
                Size = [BitConverter]::ToUInt32($bytes, $s + 16)
                Offset = [BitConverter]::ToUInt32($bytes, $s + 20)
            }
        }
    )
    function Convert-KrdsRva([uint32]$Rva) {
        $headerSize = [BitConverter]::ToUInt32($bytes, $optional + 60)
        if ($Rva -lt $headerSize -and $Rva -lt $bytes.Length) { return [int]$Rva }
        foreach ($section in $sections) {
            if ($Rva -ge $section.Address -and [long]$Rva -lt [long]$section.Address + $section.Size) {
                $offset = [long]$section.Offset + $Rva - $section.Address
                if ($offset -lt $bytes.Length) { return [int]$offset }
            }
        }
        throw 'Invalid Windows PE import address.'
    }
    $imports = [Collections.Generic.List[string]]::new()
    $importRva = [BitConverter]::ToUInt32($bytes, $optional + 120)
    if ($importRva -ne 0) {
        $descriptor = Convert-KrdsRva $importRva
        for ($count = 0; ; $count++) {
            if ($count -gt 512 -or [long]$descriptor + 20 -gt $bytes.Length) { throw 'Truncated Windows PE import table.' }
            $nameRva = [BitConverter]::ToUInt32($bytes, $descriptor + 12)
            if ($nameRva -eq 0) { break }
            $nameOffset = Convert-KrdsRva $nameRva
            $end = $nameOffset
            while ($end -lt $bytes.Length -and $bytes[$end] -ne 0 -and $end - $nameOffset -lt 512) { $end++ }
            if ($end -eq $bytes.Length -or $bytes[$end] -ne 0) { throw 'Invalid Windows PE import name.' }
            $imports.Add([Text.Encoding]::ASCII.GetString($bytes, $nameOffset, $end - $nameOffset))
            $descriptor += 20
        }
    }
    [pscustomobject]@{ Machine = 'AMD64'; Subsystem = 'Windows GUI'; Imports = $imports.ToArray() }
}

function Assert-KrdsSmokeReport {
    param([Parameter(Mandatory)][object]$Report)
    $w = $Report.window
    $v = $Report.webview
    if ($Report.passed -ne $true -or $Report.platform -ne 'windows' -or [string]::IsNullOrWhiteSpace($Report.webviewVersion)) { throw 'Smoke did not report a successful native Windows WebView2 run.' }
    if ($w.sizeKind -cne 'outer' -or $w.width -ne 1000 -or $w.height -ne 760 -or $w.minWidth -ne 640 -or $w.minHeight -ne 480 -or $w.title -cne 'KRDS UX 라이팅 검사기 (오프라인)') { throw 'Native Windows outer-window contract changed.' }
    if ($w.minTrack.passed -ne $true -or $w.minTrack.width -ne $w.minTrack.expectedWidth -or $w.minTrack.height -ne $w.minTrack.expectedHeight) { throw 'Native Windows minimum tracking size failed.' }
    if ($v.url -cne 'http://krds-offline.localhost/index.html' -or $v.title -cne $w.title -or $v.ready -ne $true) { throw 'WebView2 custom-protocol entry did not initialize.' }
    if ($v.result -notmatch '1행 3열' -or $v.exempt -notmatch '기관 승인 예외' -or $v.status -notmatch '서울😀시' -or $v.invalid -notmatch '실패' -or $v.retained -ne $true) { throw 'Rust WASM Korean/emoji or rulepack behavior failed.' }
    if ($v.clear -cne '' -or $v.empty -cne '검사 버튼을 누르면 결과가 여기에 표시됩니다.' -or $v.focus -cne 'input-text') { throw 'Clear/focus behavior failed.' }
    if ($v.node -cne 'undefined' -or $v.require -cne 'undefined' -or $v.ipc -cne 'undefined') { throw 'Renderer exposes an unexpected native or legacy API.' }
    $csp = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none';"
    if ($v.csp -cne $csp) { throw 'Offline CSP changed.' }
    $scripts = @(
        'http://krds-offline.localhost/dist/krds_web_product.js',
        'http://krds-offline.localhost/dist/offline-wasm-bytes.js',
        'http://krds-offline.localhost/dist/offline-loader.js'
    )
    if (@($v.scripts).Count -ne 3) { throw 'Expected only the three Rust WASM binding/bootstrap scripts.' }
    for ($i = 0; $i -lt 3; $i++) { if ($v.scripts[$i] -cne $scripts[$i]) { throw 'Unexpected renderer script.' } }
    for ($i = 0; $i -lt @($v.resources).Count; $i++) {
        $resource = $v.resources[$i]
        if ($resource -cmatch '^http://krds-offline\.localhost/(index\.html|dist/(offline-loader|offline-wasm-bytes|krds_web_product)\.js|dist/krds_web_product_bg\.wasm)([?#].*)?$') { continue }
        # WebView2 requests its default favicon independently of the page.
        # Require the actual denied response; the asset allowlist stays exact.
        if ($resource -ceq 'http://krds-offline.localhost/favicon.ico') {
            $responses = @($v.resourceResponses)
            if ($responses.Count -ne @($v.resources).Count) { throw 'Missing native resource response observations.' }
            for ($j = 0; $j -lt $responses.Count; $j++) {
                if ($responses[$j].url -cne $v.resources[$j]) { throw 'Native resource response URL does not match its request.' }
            }
            $status = $responses[$i].status
            if (($status -isnot [long] -and $status -isnot [int]) -or $status -ne 404) { throw 'Default favicon was not denied with the actual native 404 response.' }
            continue
        }
        throw 'Renderer requested an unexpected resource or network origin.'
    }
}
