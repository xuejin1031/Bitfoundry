param(
    [Parameter(Mandatory)][string]$ApiBase,
    [Parameter(Mandatory)][string]$SimulationBase,
    [Parameter(Mandatory)][long]$PlayerId
)
$ErrorActionPreference = 'Stop'
$player = "$ApiBase/api/player/$PlayerId"

function Check($ok, $label) {
    if (-not $ok) { throw "Flow failed at $label" }
}
function Post($path) { Invoke-RestMethod -Method Post -Uri "$player/$path" }

try {
    Invoke-RestMethod "$player/assets" | Out-Null
    throw "Use a new player in an isolated test database."
} catch {
    if ($_.Exception.Response.StatusCode.value__ -ne 404) { throw }
}

Check ((Invoke-RestMethod "$SimulationBase/health").status -eq 'ok') 'simulation health'
$r = Invoke-RestMethod "$SimulationBase/simulate-crawl" -Method Post -ContentType application/json -Body '{}'
Check ($r.risk_level -eq 1 -and $r.data_amount -ge 21 -and $r.data_amount -le 29) 'crawl defaults'
$r = Invoke-RestMethod "$SimulationBase/simulate-processing" -Method Post -ContentType application/json -Body '{"data_amount":20}'
Check ($r.cpu_level -eq 1 -and $r.gold_gain -ge 19 -and $r.gold_gain -le 24) 'processing defaults'
$a = Post 'initialize'
Check ($a.userId -eq $PlayerId -and $a.gold -eq 100 -and $a.storageCapacity -eq 500 -and $a.currentCpu -eq 1 -and $a.currentRam -eq 2) 'initial assets'
Check ((Post 'process').totalData -eq 0) 'empty storage'
try {
    Post 'upgrade/cpu' | Out-Null
    throw "Unfunded upgrade succeeded"
} catch {
    if ($_.Exception.Response.StatusCode.value__ -ne 400) { throw }
}
$a = Post 'collect?riskLevel=2'
Check ($a.totalData -ge 31 -and $a.totalData -le 39 -and $a.totalData -eq $a.usedStorage) 'risk-based collection'
Check ((Post 'initialize').totalData -eq $a.totalData) 'repeat initialization'
$a = Post 'collect?dataAmount=9999'
Check ($a.usedStorage -eq 500) 'storage limit'
$a = Post 'process?dataAmount=100'
Check ($a.totalData -eq 400 -and $a.usedStorage -eq 400 -and $a.gold -ge 197 -and $a.gold -le 224) 'partial processing'
foreach ($kind in 'cpu','storage','gold-efficiency','collector') {
    while ($a.gold -lt 400) {
        Post 'collect?dataAmount=9999' | Out-Null
        $a = Post 'process'
    }
    $before = $a.gold
    $a = Post "upgrade/$kind"
    $cost = if ($kind -in 'cpu','collector') { 300 } else { 400 }
    Check ($a.gold -eq $before - $cost) "$kind cost"
}
Check ($a.currentCpu -eq 2 -and $a.storageCapacity -eq 700 -and $a.goldEfficiencyLevel -eq 2 -and $a.collectorLevel -eq 1) 'upgrade levels'
$events = Invoke-RestMethod "$player/market-events"
Check ($events.Count -eq 3) 'market event count'
foreach ($event in $events) {
    Check ($event.name -and $event.description -and $event.modifier -in 1.35,0.85,1.10) 'market event fields'
}
$before = (Post 'process').gold
Start-Sleep -Seconds 11
$a = Invoke-RestMethod "$player/assets"
Check ($a.totalData -gt 0 -and $a.totalData -eq $a.usedStorage -and $a.gold -gt $before) 'automatic collection and processing'
Write-Output "PASS gameplay flow for player $PlayerId"
