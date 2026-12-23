$ErrorActionPreference = 'Stop'
$global:ProgressPreference = 'SilentlyContinue'

$projectDirectory = Split-Path -Parent $PSScriptRoot
$manifestPath = Join-Path $projectDirectory 'Cargo.toml'
$readmePath = Join-Path $projectDirectory 'README.md'
$licensePath = Join-Path $projectDirectory 'LICENSE'
$outputDirectory = Join-Path $projectDirectory 'dist'
$applicationPath = Join-Path $outputDirectory 'TrueMouseScroll.exe'
$installerPath = Join-Path $outputDirectory 'TrueMouseScrollSetup.exe'
$portableZip = Join-Path $outputDirectory 'TrueMouseScroll-portable.zip'
$checksumPath = Join-Path $outputDirectory 'SHA256SUMS.txt'

New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null

cargo test --locked --manifest-path $manifestPath --bin TrueMouseScroll
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll tests failed with exit code $LASTEXITCODE."
}

cargo build --locked --release --manifest-path $manifestPath --bin TrueMouseScroll
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll build failed with exit code $LASTEXITCODE."
}
Copy-Item -LiteralPath (Join-Path $projectDirectory 'target\release\TrueMouseScroll.exe') -Destination $applicationPath -Force

cargo build --locked --release --manifest-path $manifestPath --bin TrueMouseScrollSetup
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll Setup build failed with exit code $LASTEXITCODE."
}
Copy-Item -LiteralPath (Join-Path $projectDirectory 'target\release\TrueMouseScrollSetup.exe') -Destination $installerPath -Force

$stagingDirectory = Join-Path $outputDirectory 'portable-package'
New-Item -ItemType Directory -Path $stagingDirectory -Force | Out-Null
Copy-Item -LiteralPath $applicationPath,$readmePath,$licensePath -Destination $stagingDirectory -Force
if (Test-Path -LiteralPath $portableZip) {
    Remove-Item -LiteralPath $portableZip
}
Compress-Archive -Path (Join-Path $stagingDirectory '*') -DestinationPath $portableZip -CompressionLevel Optimal
Remove-Item -LiteralPath $stagingDirectory -Recurse

$releaseFiles = @($applicationPath, $installerPath, $portableZip)
$checksumLines = foreach ($file in $releaseFiles) {
    $hash = Get-FileHash -Algorithm SHA256 -LiteralPath $file
    '{0}  {1}' -f $hash.Hash.ToLowerInvariant(), (Split-Path -Leaf $file)
}
Set-Content -LiteralPath $checksumPath -Value $checksumLines -Encoding ascii

Get-Item -LiteralPath $applicationPath,$installerPath,$portableZip,$checksumPath |
    Select-Object FullName, Length, LastWriteTime
