$ErrorActionPreference = 'Stop'
$global:ProgressPreference = 'SilentlyContinue'

$projectDirectory = $PSScriptRoot
$sourcePath = Join-Path $projectDirectory 'src\TrueMouseScroll.cs'
$installerSource = Join-Path $projectDirectory 'installer\TrueMouseScrollSetup.cs'
$testSource = Join-Path $projectDirectory 'tests\TrueMouseScrollTests.cs'
$iconPath = Join-Path $projectDirectory 'assets\TrueMouseScroll.ico'
$readmePath = Join-Path $projectDirectory 'README.md'
$licensePath = Join-Path $projectDirectory 'LICENSE'
$outputDirectory = Join-Path $projectDirectory 'dist'
$applicationPath = Join-Path $outputDirectory 'TrueMouseScroll.exe'
$installerPath = Join-Path $outputDirectory 'TrueMouseScrollSetup.exe'
$portableZip = Join-Path $outputDirectory 'TrueMouseScroll-portable.zip'
$testPath = Join-Path $outputDirectory 'TrueMouseScrollTests.exe'
$checksumPath = Join-Path $outputDirectory 'SHA256SUMS.txt'
$compilerCandidates = @(
    'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe',
    'C:\Windows\Microsoft.NET\Framework\v4.0.30319\csc.exe'
)
$compilerPath = $compilerCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1

if (-not $compilerPath) {
    throw 'The built-in .NET Framework C# compiler was not found.'
}

New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null

$applicationArguments = @(
    '/nologo',
    '/target:winexe',
    '/optimize+',
    '/platform:anycpu',
    "/win32icon:$iconPath",
    "/out:$applicationPath",
    '/reference:System.Windows.Forms.dll',
    '/reference:System.Drawing.dll',
    $sourcePath
)
& $compilerPath $applicationArguments
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll compilation failed with exit code $LASTEXITCODE."
}

$testArguments = @(
    '/nologo',
    '/target:exe',
    '/optimize+',
    '/platform:anycpu',
    '/define:TRUEMOUSESCROLL_TESTS',
    '/main:TrueMouseScrollTests',
    "/out:$testPath",
    '/reference:System.Windows.Forms.dll',
    '/reference:System.Drawing.dll',
    $sourcePath,
    $testSource
)
& $compilerPath $testArguments
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll tests failed to compile with exit code $LASTEXITCODE."
}
& $testPath (Join-Path $projectDirectory 'tests\traces\faulty-wheel-sample.csv')
if ($LASTEXITCODE -ne 0) {
    throw "True Mouse Scroll tests failed with exit code $LASTEXITCODE."
}

$installerArguments = @(
    '/nologo',
    '/target:winexe',
    '/optimize+',
    '/platform:anycpu',
    "/win32icon:$iconPath",
    "/out:$installerPath",
    '/reference:System.Windows.Forms.dll',
    '/reference:System.Drawing.dll',
    "/resource:$applicationPath,TrueMouseScroll.Payload.exe",
    "/resource:$readmePath,TrueMouseScroll.Payload.README.md",
    "/resource:$licensePath,TrueMouseScroll.Payload.LICENSE",
    $installerSource
)
& $compilerPath $installerArguments
if ($LASTEXITCODE -ne 0) {
    throw "Installer compilation failed with exit code $LASTEXITCODE."
}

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
