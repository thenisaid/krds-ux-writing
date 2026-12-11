#Requires -Version 7.0
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '../windows-common.ps1')

# Exact stdout from the first hosted run that observed a denied favicon 404.
# Each control uses a fresh copy; the original capture is never modified.
$fixture = Join-Path $PSScriptRoot 'windows-smoke-report.asset'
$json = [IO.File]::ReadAllLines($fixture) | Where-Object { $_.StartsWith('{') } | Select-Object -First 1
$results = [Collections.Generic.List[object]]::new()

function Assert-Rejected {
    param([string]$Name, [scriptblock]$Mutation)
    $candidate = $json | ConvertFrom-Json
    & $Mutation $candidate
    $rejected = $false
    try { Assert-KrdsSmokeReport $candidate } catch { $rejected = $true }
    if (-not $rejected) { throw "Security control was accepted: $Name" }
    $results.Add([pscustomobject]@{ name = $Name; rejected = $true })
}

Assert-KrdsSmokeReport ($json | ConvertFrom-Json)
$results.Add([pscustomobject]@{ name = 'actual hosted native 404 report'; accepted = $true })
$withoutFavicon = $json | ConvertFrom-Json
$withoutFavicon.webview.resources = @($withoutFavicon.webview.resources)[0..2]
$withoutFavicon.webview.resourceResponses = @($withoutFavicon.webview.resourceResponses)[0..2]
Assert-KrdsSmokeReport $withoutFavicon
$results.Add([pscustomobject]@{ name = 'existing embedded resources without favicon'; accepted = $true })

Assert-Rejected 'successful favicon' { param($r) $r.webview.resourceResponses[3].status = 200 }
Assert-Rejected 'missing transport status' { param($r) $r.webview.resourceResponses[3].status = 0 }
Assert-Rejected 'different error response' { param($r) $r.webview.resourceResponses[3].status = 500 }
Assert-Rejected 'string status' { param($r) $r.webview.resourceResponses[3].status = '404' }
Assert-Rejected 'floating point status' { param($r) $r.webview.resourceResponses[3].status = [double]404 }
Assert-Rejected 'omitted status' { param($r) $r.webview.resourceResponses[3].PSObject.Properties.Remove('status') }
Assert-Rejected 'omitted response inventory' { param($r) $r.webview.PSObject.Properties.Remove('resourceResponses') }
Assert-Rejected 'short response inventory' { param($r) $r.webview.resourceResponses = @($r.webview.resourceResponses)[0..2] }
Assert-Rejected 'response order changed' { param($r) $r.webview.resourceResponses = @($r.webview.resourceResponses)[3, 0, 1, 2] }
Assert-Rejected 'response URL changed' { param($r) $r.webview.resourceResponses[3].url = 'http://krds-offline.localhost/other.ico' }
Assert-Rejected 'external origin' { param($r) $r.webview.resources[3] = 'https://example.test/favicon.ico'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }
Assert-Rejected 'different local port' { param($r) $r.webview.resources[3] = 'http://krds-offline.localhost:8080/favicon.ico'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }
Assert-Rejected 'query on denied path' { param($r) $r.webview.resources[3] += '?requested=1'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }
Assert-Rejected 'fragment on denied path' { param($r) $r.webview.resources[3] += '#icon'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }
Assert-Rejected 'different hostname spelling' { param($r) $r.webview.resources[3] = 'http://KRDS-offline.localhost/favicon.ico'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }
Assert-Rejected 'original runtime URL' { param($r) $r.webview.resources[3] = 'http://krds-offline.localhost/dist/krds-lint.js'; $r.webview.resourceResponses[3].url = $r.webview.resources[3] }

[pscustomobject]@{ passed = $true; total = $results.Count; checks = $results.ToArray() } | ConvertTo-Json -Depth 8 -Compress
