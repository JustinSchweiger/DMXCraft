# Make a new release: bump the version, date the changelog, commit, tag and push.
#
# Usage (from anywhere in the repository):
#   .\scripts\release.ps1 0.4.2          # or v0.4.2
#   .\scripts\release.ps1 0.4.2 -SkipTests
#
# What changed must already be listed under "## Unreleased" in CHANGELOG.md
# (and committed). The script turns that section into "## v0.4.2 - <date>" and
# starts an empty "Unreleased" above it.
#
# Pushing the tag starts the GitHub release builds (installers, macOS DMG,
# install notes on the release page). The release page shows the changelog
# section of the version, and so does the update dialog in the app.

param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Version,
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

function Fail($msg) { Write-Host $msg -ForegroundColor Red; exit 1 }
function Run($exe, [string[]]$argv) {
    & $exe @argv
    if ($LASTEXITCODE -ne 0) { Fail "'$exe $($argv -join ' ')' failed." }
}

# --- Check the version -------------------------------------------------------
$Version = $Version.Trim().TrimStart("v", "V")
if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
    Fail "'$Version' is not a version like 0.4.2 (or 0.5.0-beta.1)."
}
$tag = "v$Version"

$toml = Get-Content Cargo.toml -Raw
$m = [regex]::Match($toml, '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')
if (-not $m.Success) { Fail "No version found in [workspace.package] of Cargo.toml." }
$current = $m.Groups[1].Value

function Core($v) { [version]($v -replace '-.*$', '') }
if ((Core $Version) -lt (Core $current) -or $Version -eq $current) {
    Fail "New version $Version must be higher than the current $current."
}

# --- Check the changelog -----------------------------------------------------
# The part between "## Unreleased" and the next "## " heading becomes the notes
# of this version; without at least one entry there is nothing to release.
$changelogPath = "CHANGELOG.md"
if (-not (Test-Path $changelogPath)) { Fail "CHANGELOG.md is missing." }
$changelog = (Get-Content $changelogPath -Raw) -replace "`r`n", "`n"
$u = [regex]::Match($changelog, '(?ms)^## Unreleased[ \t]*\n(?<body>.*?)(?=^## |\z)')
if (-not $u.Success) { Fail "CHANGELOG.md has no '## Unreleased' section." }
$notes = $u.Groups['body'].Value.Trim()
if ($notes -notmatch '(?m)^\s*[-*] \S') {
    Fail "Nothing is listed under '## Unreleased' in CHANGELOG.md. Add what changed (and commit it) first."
}
if ($changelog -match "(?m)^## \[?v?$([regex]::Escape($Version))\]?(\s|$)") {
    Fail "CHANGELOG.md already has a section for $Version."
}

# --- Check the repository ----------------------------------------------------
if (-not (git config user.name) -or -not (git config user.email)) {
    Fail ("Git doesn't know who you are yet. Run once:`n" +
          "  git config --global user.name  `"Your Name`"`n" +
          "  git config --global user.email `"you@example.com`"")
}

$branch = (git rev-parse --abbrev-ref HEAD).Trim()
if ($branch -ne "main") { Fail "Not on main (on '$branch')." }
if (git status --porcelain) { Fail "There are uncommitted changes. Commit or stash them first." }

Run git @("pull", "--ff-only")
Run git @("fetch", "--tags", "--quiet")
if (git tag --list $tag) { Fail "Tag $tag already exists." }

Write-Host "Releasing $current -> $Version" -ForegroundColor Cyan
Write-Host ""
Write-Host "Release notes (from CHANGELOG.md):" -ForegroundColor Cyan
Write-Host $notes
Write-Host ""

# --- Bump --------------------------------------------------------------------
# From here on, any failure before the push undoes the local changes.
function Undo {
    if (git tag --list $tag) { git tag -d $tag | Out-Null }
    if ((git log -1 --format=%s) -eq "Version $Version") { git reset --quiet --hard HEAD~1 }
    git reset --quiet
    git checkout -- Cargo.toml Cargo.lock CHANGELOG.md
}
function Step($exe, [string[]]$argv) {
    & $exe @argv
    if ($LASTEXITCODE -ne 0) { Undo; Fail "'$exe $($argv -join ' ')' failed - version change undone." }
}

$start = $m.Groups[1].Index
$toml = $toml.Substring(0, $start) + $Version + $toml.Substring($start + $current.Length)
[System.IO.File]::WriteAllText((Resolve-Path Cargo.toml), $toml)
Step cargo @("update", "--workspace", "--quiet")   # updates Cargo.lock

# "Unreleased" becomes this version; a new, empty "Unreleased" goes above it.
# The app embeds CHANGELOG.md, so this happens before the tests build it.
$date = Get-Date -Format "yyyy-MM-dd"
$head = $changelog.Substring(0, $u.Index)
$tail = $changelog.Substring($u.Index + $u.Length)
$changelog = $head + "## Unreleased`n`n## v$Version - $date`n`n" + $notes + "`n`n" + $tail
[System.IO.File]::WriteAllText((Resolve-Path $changelogPath), $changelog)

if (-not $SkipTests) {
    Write-Host "Running tests ..." -ForegroundColor Cyan
    & cargo test --workspace --quiet
    if ($LASTEXITCODE -ne 0) { Undo; Fail "Tests failed - version change undone." }
}

# --- Commit, tag, push -------------------------------------------------------
Step git @("add", "Cargo.toml", "Cargo.lock", "CHANGELOG.md")
Step git @("commit", "--quiet", "-m", "Version $Version")
Step git @("tag", "-a", $tag, "-m", "DMXCraft $Version")
Step git @("push", "--quiet", "origin", "main")
& git push --quiet origin $tag
if ($LASTEXITCODE -ne 0) { Fail "main is pushed, but the tag push failed. Retry with: git push origin $tag" }

$repo = "https://github.com/JustinSchweiger/DMXCraft"
Write-Host ""
Write-Host "Released $tag." -ForegroundColor Green
Write-Host "Builds:  $repo/actions"
Write-Host "Release: $repo/releases/tag/$tag (ready in about 15-20 minutes)"
