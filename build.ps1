#!/usr/bin/env pwsh
#Requires -Version 7.0

<#
.SYNOPSIS
    Build Hok and package release artifacts.

.DESCRIPTION
    Builds Hok with pixi for the requested platform and packages the
    resulting binaries into the release archives expected by the release
    workflow. This script is used by .github/workflows/build.yml but can be
    run locally on Windows.

    Extraction of the conda package produced by `pixi build` is delegated to
    `rattler-build package extract`.

    The build temporarily mutates `pixi.toml` (cargo profile override); the
    original manifest is always restored afterwards.

.PARAMETER Platform
    The build target to produce. One of: windows, windows-arm64. Defaults to
    the platform matching the current host.

.PARAMETER BuildType
    The artifact type: "release" or "nightly". Nightly builds use the "ci"
    cargo profile. Defaults to "release".

.PARAMETER OutputDir
    Directory the final packaged artifacts are written to. Defaults to "out".
    Intermediate files (conda packages, staging trees) are written to
    ".pixi/output" instead.
#>
[CmdletBinding()]
param(
    [ValidateSet('windows', 'windows-arm64')]
    [string] $Platform,

    [ValidateSet('release', 'nightly')]
    [string] $BuildType = 'release',

    [string] $OutputDir = 'out'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# The script reads/mutates pixi.toml relative to the repo root, and
# [System.IO.Path]::GetFullPath does not track PowerShell's location, so
# anchor to the script directory and resolve the output dir once.
Set-Location -LiteralPath $PSScriptRoot
$OutputDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDir)
# Intermediate build outputs (conda packages, staging trees) live under .pixi
# so that $OutputDir contains only uploadable release artifacts.
$PackageDir = Join-Path $PSScriptRoot '.pixi/output'

# Point kache's store and runtime directory at its per-user cache directory
# and keep CARGO_HOME on the host. The pixi-build sandbox receives these
# through `[package.build] secrets`.
. (Join-Path $PSScriptRoot 'scripts/env.ps1')

function Invoke-Checked {
    param(
        [Parameter(Mandatory)][string] $Command,
        [string[]] $Arguments = @()
    )

    & $Command @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Command failed with exit code ${LASTEXITCODE}: $Command $($Arguments -join ' ')"
    }
}

function Invoke-Pixi {
    param([string[]] $Arguments = @())

    Invoke-Checked -Command 'pixi' -Arguments $Arguments
}

function Invoke-RattlerBuild {
    param([string[]] $Arguments = @())

    Invoke-Pixi -Arguments (@('run', '-e', 'build', 'rattler-build') + $Arguments)
}

function Get-DefaultPlatform {
    if (-not $IsWindows) {
        throw 'Hok builds require a Windows host; pass -Platform explicitly.'
    }
    if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64') {
        return 'windows-arm64'
    }
    return 'windows'
}

function Get-TargetPlatform {
    # The conda target platform of the build.
    param([Parameter(Mandatory)][string] $PlatformValue)

    switch ($PlatformValue) {
        'windows' { return 'win-64' }
        'windows-arm64' { return 'win-arm64' }
    }
}

function Get-TargetTriple {
    # The Rust target triple, used to name the release archives.
    param([Parameter(Mandatory)][string] $PlatformValue)

    switch ($PlatformValue) {
        'windows' { return 'x86_64-pc-windows-msvc' }
        'windows-arm64' { return 'aarch64-pc-windows-msvc' }
    }
}

function Update-PixiManifest {
    param(
        [Parameter(Mandatory)][scriptblock] $Transform
    )

    $content = Get-Content -Path 'pixi.toml' -Raw
    Set-Content -Path 'pixi.toml' -Value (& $Transform $content) -NoNewline
}

function Set-CargoProfile {
    # The default profile is "release", which is what pixi.toml already
    # specifies. Non-release builds swap it for the "ci" profile.
    if ($BuildType -eq 'release') {
        return
    }

    Update-PixiManifest { param($content) $content -replace '"--profile", "release"', '"--profile", "ci"' }
}

function Build-CondaPackage {
    param([Parameter(Mandatory)][string] $TargetPlatform)

    Invoke-Pixi -Arguments @('run', '-e', 'build', 'package', '--target-platform', $TargetPlatform)

    $package = Get-ChildItem -Path . -Filter 'hok*.conda' -File | Select-Object -First 1
    if (-not $package) {
        throw "No conda package produced for $TargetPlatform."
    }

    # Normalize the package name so callers get a predictable path.
    $dest = Join-Path $PackageDir "hok-$TargetPlatform.conda"
    Move-Item -Path $package.FullName -Destination $dest -Force
    return $dest
}

function Expand-CondaPackage {
    param(
        [Parameter(Mandatory)][string] $PackageFile,
        [Parameter(Mandatory)][string] $Destination
    )

    if (Test-Path -Path $Destination) {
        Remove-Item -Path $Destination -Recurse -Force
    }
    Invoke-RattlerBuild -Arguments @('package', 'extract', $PackageFile, '--dest', $Destination)
}

function New-WindowsArtifacts {
    param(
        [Parameter(Mandatory)][string] $PackageFile,
        [Parameter(Mandatory)][string] $TargetTriple
    )

    $staging = Join-Path $PackageDir "staging-$TargetTriple"
    Expand-CondaPackage -PackageFile $PackageFile -Destination $staging

    $binDir = Join-Path $staging 'bin'
    $prefix = if ($BuildType -eq 'nightly') { "nightly-hok-$TargetTriple" } else { "hok-$TargetTriple" }
    $archive = Join-Path $OutputDir "$prefix.zip"
    Compress-Archive -Force -DestinationPath $archive -Path @(
        (Join-Path $binDir 'hok.exe'),
        (Join-Path $PSScriptRoot 'LICENSE'),
        (Join-Path $PSScriptRoot 'README.md')
    )

    if ($BuildType -eq 'release') {
        $pdb = Join-Path $binDir 'hok.pdb'
        if (-not (Test-Path -LiteralPath $pdb)) {
            throw "No PDB found at $pdb."
        }
        $symbols = Join-Path $OutputDir "hok-$TargetTriple-symbols.zip"
        Compress-Archive -Force -DestinationPath $symbols -Path $pdb
    }

    Remove-Item -Path $staging -Recurse -Force
}

function Get-WindowsBuildDirectory {
    param([Parameter(Mandatory)][string] $RepoRoot)

    # The short-path junction works around MAX_PATH limits on GitHub Actions
    # Windows runners. Only use it in CI: local checkouts build in place, so a
    # stale C:\w from another checkout can never be picked up.
    if ($env:GITHUB_ACTIONS -ne 'true') {
        return $RepoRoot
    }

    $junction = 'C:\w'
    $repoRoot = (Get-Item -LiteralPath $RepoRoot).FullName.TrimEnd('\', '/')

    if (Test-Path -LiteralPath $junction) {
        $item = Get-Item -LiteralPath $junction -Force
        $targetProp = $item.PSObject.Properties['Target']
        $target = if ($targetProp) { @($targetProp.Value) | Select-Object -First 1 } else { $item.LinkTarget }
        if (-not $target) {
            throw "The path '$junction' already exists but is not a junction to '$repoRoot'. Remove it and retry."
        }
        $target = [System.IO.Path]::GetFullPath($target).TrimEnd('\', '/')
        if ($target -ine $repoRoot) {
            throw "The existing junction '$junction' points to '$target', not '$repoRoot'. Remove it and retry."
        }
    }
    else {
        New-Item -ItemType Junction -Path $junction -Target $repoRoot | Out-Null
    }

    return $junction
}

# --------------------------------------------------------------------------
# Main
# --------------------------------------------------------------------------

$Platform = if ($Platform) { $Platform } else { Get-DefaultPlatform }
$targetPlatform = Get-TargetPlatform -PlatformValue $Platform
$targetTriple = Get-TargetTriple -PlatformValue $Platform

New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
New-Item -ItemType Directory -Path $PackageDir -Force | Out-Null

# The build mutates pixi.toml (cargo profile override); always restore the
# original manifest, even on failure, so local runs leave no diff.
$manifest = Get-Content -Path 'pixi.toml' -Raw
try {
    Set-CargoProfile

    $workingDir = Get-WindowsBuildDirectory -RepoRoot $PWD.Path
    Push-Location -LiteralPath $workingDir
    try {
        $package = Build-CondaPackage -TargetPlatform $targetPlatform
        New-WindowsArtifacts -PackageFile $package -TargetTriple $targetTriple
    }
    finally {
        Pop-Location
    }
}
finally {
    Set-Content -Path 'pixi.toml' -Value $manifest -NoNewline
}

Write-Host "Build and packaging completed for $Platform ($BuildType)."
