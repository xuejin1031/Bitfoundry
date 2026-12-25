$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Get-Command cargo | Out-Null
$node = Get-Command node.exe -ErrorAction SilentlyContinue
$npm = Get-Command npm.cmd -ErrorAction SilentlyContinue
$code = Join-Path $env:LOCALAPPDATA 'Programs/Microsoft VS Code/Code.exe'
$vite = Join-Path $root 'frontend/node_modules/vite/bin/vite.js'
if (-not $node -and -not (Test-Path -LiteralPath $code)) { throw 'Install Node.js with npm to start the frontend.' }

$active = [Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners()
foreach ($port in 5173,8001,8080) {
    if ($active.Port -contains $port) { throw "Port $port is in use. Stop the existing service before starting." }
}

$target = Join-Path $root 'rust/target'
cargo build --workspace --locked --manifest-path (Join-Path $root 'rust/Cargo.toml') --target-dir $target
if ($LASTEXITCODE) { throw 'Rust build failed.' }

function Wait-ServiceReady($process, $url) {
    for ($i = 0; $i -lt 60; $i++) {
        if ($process.HasExited) { throw "Service exited before serving $url. Check the PostgreSQL connection and service output." }
        try {
            Invoke-RestMethod $url -TimeoutSec 1 | Out-Null
            return
        } catch { Start-Sleep -Milliseconds 500 }
    }
    throw "Timed out waiting for $url"
}

Push-Location (Join-Path $root 'frontend')
$services = @()
try {
    if (-not (Test-Path -LiteralPath $vite)) {
        if (-not ($node -and $npm)) { throw 'Install Node.js with npm to download frontend dependencies on first launch.' }
        npm.cmd ci
        if ($LASTEXITCODE) { throw 'Frontend dependency installation failed.' }
    }
    $env:SIMULATION_BIND = '127.0.0.1:8001'
    $env:BACKEND_BIND = '127.0.0.1:8080'
    $env:SIMULATION_URL = 'http://127.0.0.1:8001'
    foreach ($name in 'simulation','backend') {
        $service = Start-Process -FilePath (Join-Path $target "debug/data-alchemist-$name.exe") -NoNewWindow -PassThru
        $services += $service
        $url = if ($name -eq 'simulation') { "$env:SIMULATION_URL/health" } else { 'http://127.0.0.1:8080/api/player/1/market-events' }
        Wait-ServiceReady $service $url
    }
    if ($node) {
        & $node.Source $vite --strictPort --open
    } else {
        $previousMode = $env:ELECTRON_RUN_AS_NODE
        try {
            $env:ELECTRON_RUN_AS_NODE = '1'
            & $code $vite --strictPort --open | Out-Host
        } finally {
            $env:ELECTRON_RUN_AS_NODE = $previousMode
        }
    }
    if ($LASTEXITCODE) { throw 'Frontend stopped with an error.' }
} finally {
    foreach ($service in $services) { if (-not $service.HasExited) { $service.Kill(); $service.WaitForExit() } }
    Pop-Location
}
