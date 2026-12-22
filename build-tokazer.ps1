# Run from PowerShell 7 with the stable MSVC toolchain and Windows SDK.
[CmdletBinding()]
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
$previous = @{}
foreach ($key in 'CCUSAGE_PRICING_JSON_PATH','CARGO_PROFILE_RELEASE_LTO','CARGO_PROFILE_RELEASE_CODEGEN_UNITS','CARGO_PROFILE_RELEASE_OPT_LEVEL') {
    $previous[$key] = [Environment]::GetEnvironmentVariable($key)
}
try {
    $snapshot = Join-Path $PSScriptRoot '.cache/litellm.json'
    if (!(Test-Path $snapshot)) {
        if ($Offline) { throw 'Missing .cache/litellm.json. Run once without -Offline.' }
        New-Item -ItemType Directory -Force .cache | Out-Null
        $url = (Get-Content -LiteralPath 'pricing-url.txt' -Raw).Trim()
        if ($url -notmatch '^https://raw.githubusercontent.com/BerriAI/litellm/[a-f0-9]{40}/model_prices_and_context_window.json$') { throw 'Unexpected pricing URL' }
        Invoke-WebRequest -Uri $url -OutFile $snapshot
    }
    if ((Get-FileHash $snapshot).Hash -ne 'E83119B048DEA987081FE95A715F44BC4B7C7EB1650A576C419C6B0CE957D126') { throw 'Verify pricing pin and snapshot checksum' }
    $env:CCUSAGE_PRICING_JSON_PATH = $snapshot
    $env:CARGO_PROFILE_RELEASE_LTO = 'off'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '12'
    $env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
    $target = 'x86_64-pc-windows-msvc'
    $flags = @('--locked','--target',$target,'-p','tokazer')
    if ($Offline) { $flags += '--offline' }
    ./tokazer-cargo.ps1 build --release @flags
    if ($LASTEXITCODE) { throw 'Build failed' }
    $tree = ./tokazer-cargo.ps1 tree @flags --edges normal --prefix none --format '{p}|{l}|{r}'
    if ($LASTEXITCODE) { throw 'Dependency list failed' }
    $version = (Get-Item "rust/target/$target/release/Tokazer.exe").VersionInfo.ProductVersion
    $folder = "dist/Tokazer-v$version-windows-x64"
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    Copy-Item "rust/target/$target/release/Tokazer.exe",LICENSE,rust/crates/tokazer/README.md -Destination $folder
    $notices = "$folder/THIRD-PARTY.txt"
    'Tokazer uses ccusage (MIT, see LICENSE), LiteLLM and models.dev pricing data.' | Set-Content $notices
    $cache = '.cache/cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f'
    $texts = [System.Text.StringBuilder]::new()
    foreach ($item in ($tree -replace ' \(\*\)$','' | Sort-Object -Unique)) {
        if ($item -notmatch '^([\w-]+) v([^ ]+?)(?: \(proc-macro\))?\|') { continue }
        $name = "$($Matches[1])-$($Matches[2])"
        $root = Join-Path $cache $name
        if (!(Test-Path $root)) { throw "Missing sources for $name" }
        [void]$texts.AppendLine($item)
        $files = Get-ChildItem $root -File | Where-Object Name -Match '^(LICENSE|COPYING|NOTICE|UNLICENSE|COPYRIGHT)'
        if ($name -like 'epaint_default_fonts-*') { $files = @($files) + @(Get-ChildItem "$root/fonts/*.txt") }
        if (!$files) {
            $notice = switch -Regex ($name) {
                "^(ecolor|eframe|egui|emath|epaint)[-_]" { "egui" }
                "^accesskit[-_]" { "accesskit" }
                "^profiling-" { "profiling" }
                "^clipboard-win-" { "clipboard-win" }
                default { throw "Check license for $name" }
            }
            $files = Get-Item "rust/crates/tokazer/notices/$notice.txt"
        }
        foreach ($file in $files) {
            [void]$texts.AppendLine($file.Name).AppendLine([IO.File]::ReadAllText($file.FullName))
        }
    }
    Add-Content $notices $texts.ToString()
    Add-Content $notices 'Source and model marks from @lobehub/icons-static-png 2.13.0, factory.ai and github.com/CodebuffAI. Marks belong to their owners.'
    Add-Content $notices (Get-Content rust/crates/tokazer/notices/lobe-icons.txt -Raw)
    $files = 'Tokazer.exe','LICENSE','README.md','THIRD-PARTY.txt' | ForEach-Object { Join-Path $folder $_ }
    Compress-Archive -LiteralPath $files -DestinationPath "$folder.zip" -Force
    Get-FileHash "$folder.zip","$folder/Tokazer.exe" | ForEach-Object { "$($_.Hash)  $([IO.Path]::GetFileName($_.Path))" } | Tee-Object -FilePath "$folder.sha256"
} finally {
    foreach ($key in $previous.Keys) { [Environment]::SetEnvironmentVariable($key,$previous[$key],'Process') }
    Pop-Location
}
