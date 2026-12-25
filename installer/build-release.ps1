$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$pngIcon = Join-Path $repoRoot "icon.png"
$icoIcon = Join-Path $repoRoot "icon.ico"
$png256Icon = Join-Path $repoRoot "icon-256.png"

if (-not (Test-Path $icoIcon) -or -not (Test-Path $png256Icon)) {
    $ffmpeg = Get-Command ffmpeg -ErrorAction SilentlyContinue
    if (-not $ffmpeg) {
        throw "icon.ico is missing and ffmpeg was not found to convert icon.png."
    }
    if (-not (Test-Path $pngIcon)) {
        throw "icon.png was not found at $pngIcon"
    }
    & $ffmpeg.Source -y -i $pngIcon -frames:v 1 `
        -vf "scale=256:256:force_original_aspect_ratio=decrease,pad=256:256:(ow-iw)/2:(oh-ih)/2" `
        -update 1 $png256Icon
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $png256Icon)) {
        throw "Could not create icon-256.png."
    }
    & $ffmpeg.Source -y -i $pngIcon -frames:v 1 `
        -vf "scale=256:256:force_original_aspect_ratio=decrease,pad=256:256:(ow-iw)/2:(oh-ih)/2" `
        $icoIcon
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $icoIcon)) {
        throw "Could not convert icon.png to icon.ico."
    }
}

$innoCandidates = @(
    "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 7\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) }

if (-not $innoCandidates) {
    throw "Inno Setup 6 or 7 was not found. Install it from https://jrsoftware.org/isdl.php"
}

Set-Location $repoRoot
cargo build --release

New-Item -ItemType Directory -Force -Path "$repoRoot\dist" | Out-Null
$innoCompiler = [string]($innoCandidates | Select-Object -First 1)
Write-Host "Using Inno Setup compiler: $innoCompiler"
& ([string]$innoCompiler) "$PSScriptRoot\IdeaPad.iss"

Write-Host "Installer created in $repoRoot\dist"
