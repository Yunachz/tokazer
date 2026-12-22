# Use the installed stable compiler with project-local dependencies and outputs.
$ErrorActionPreference = 'Stop'
$keys = 'CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_ENCODED_RUSTFLAGS', 'CCUSAGE_TELEMETRY_DISABLED'
$previous = @{}
foreach ($key in $keys) { $previous[$key] = [Environment]::GetEnvironmentVariable($key) }
Push-Location -LiteralPath (Join-Path $PSScriptRoot 'rust')
try {
    $env:CARGO_HOME = Join-Path $PSScriptRoot '.cache/cargo-home'
    $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'rust/target'
    $flags = @('-C', 'debuginfo=0', "--remap-path-prefix=$PSScriptRoot=tokazer")
    if ($args -contains "x86_64-pc-windows-msvc") {
        $flags += @('-C', 'target-feature=+crt-static', '-C', 'link-arg=/Brepro')
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    $env:CCUSAGE_TELEMETRY_DISABLED = '1'
    & cargo +stable @args
    $result = $LASTEXITCODE
} finally {
    Pop-Location
    foreach ($key in $keys) { [Environment]::SetEnvironmentVariable($key, $previous[$key], 'Process') }
}
exit $result
