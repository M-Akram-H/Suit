# Tries the setup program as a person on Windows would: installs an older Suit if one is
# given, installs the new one (over it), and checks that Suit works there: that it uses the
# Python and LaTeX it brings, that Manim draws a text and a formula, that a deck becomes a
# PDF and a website, and that the window opens and shows the deck. Then removes it again.
#
#   packaging\windows\test-windows.ps1                        the newest setup in out\dist
#   packaging\windows\test-windows.ps1 -Older Suit-1.0.1-Setup.exe
#
# What the window showed is saved as out\windows-test\window.png. It also removes a Suit
# that is installed already, so it is for a computer that is thrown away afterwards, like
# GitHub's (.github/workflows/release.yml).
param([string]$Setup, [string]$Older)

$ErrorActionPreference = "Stop"
$root = (Get-Item "$PSScriptRoot\..\..").FullName
if (-not $Setup) {
    $Setup = (Get-Item "$root\out\dist\Suit-*-Setup.exe" | Sort-Object LastWriteTime)[-1].FullName
}
$version = [regex]::Match((Split-Path $Setup -Leaf), "\d+\.\d+\.\d+").Value
$folder = "$env:LOCALAPPDATA\Programs\Suit"
$cli = "$folder\suit-cli.exe"
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Suit"
$test = "$root\out\windows-test"
$work = Join-Path ([Environment]::GetFolderPath("MyDocuments")) "Suit test $PID"
New-Item -ItemType Directory -Force $test, $work | Out-Null

function Check($what, $holds) {
    if (-not $holds) { throw "Failed: $what" }
    Write-Output "ok   $what"
}

# Where suit-cli is when Windows stops it, as the debugger of the Windows SDK sees it.
function Where-It-Ended($arguments) {
    $debugger = "${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe"
    if (-not (Test-Path $debugger)) { Write-Host "     (no debugger here)"; return }
    $ask = "g; .echo ENDED HERE; .lastevent; r; u @rip-40 @rip+20; k 40; dps @rsp L60; lm; q"
    & $debugger -G -c $ask $cli @arguments 2>&1 | Select-Object -Last 260 | ForEach-Object { Write-Host $_ }
}

# Runs suit-cli, and when it fails says how it ended: a program that Windows stops says
# nothing itself.
function Suit-Cli {
    & $cli @args
    if ($LASTEXITCODE -eq 0) { return }
    $code = $LASTEXITCODE
    Write-Host ("     suit-cli {0} ended with {1} (0x{1:X8})" -f "$args", $code)
    if ($code -lt 0) { Where-It-Ended $args }
    $global:LASTEXITCODE = $code
}

# Runs a program with a window, or without one, and waits for it, but not for ever.
function Run($program, $arguments, $minutes) {
    $process = Start-Process $program -ArgumentList $arguments -WorkingDirectory $work -PassThru
    $null = $process.Handle # or its exit code is lost
    if (-not $process.WaitForExit($minutes * 60000)) {
        $process.Kill()
        throw "Failed: $program $arguments did not end within $minutes minutes"
    }
    Check "$(Split-Path $program -Leaf) $arguments" ($process.ExitCode -eq 0)
}

if ($Older) {
    Run $Older "/S" 15
    Write-Output "     Suit $((Get-ItemProperty $entry).DisplayVersion) is installed, and is updated now"
    Suit-Cli doctor # to compare with, whatever it says
}
Run $Setup "/S" 15
Check "Suit $version is installed" ((Get-ItemProperty $entry).DisplayVersion -eq $version)

Set-Location $work
Suit-Cli --version
Check "suit-cli starts" ($LASTEXITCODE -eq 0)
Suit-Cli doctor | Tee-Object "$test\doctor.log"
Check "suit-cli doctor" ($LASTEXITCODE -eq 0)
$doctor = Get-Content -Raw "$test\doctor.log"
Check "Suit uses the Python it brings" ($doctor.Contains("(the one that came with Suit)"))
Check "Suit uses the LaTeX it brings" ($doctor.Contains("TinyTeX\bin\windows"))

Copy-Item "$root\examples\sample.suit.json" $work
Suit-Cli pdf sample.suit.json
Check "a PDF" ($LASTEXITCODE -eq 0 -and (Get-Item sample.pdf).Length -gt 10000)
Copy-Item sample.pdf $test
Suit-Cli website sample.suit.json --height 270 --no-pdf | Select-Object -Last 1
Check "a website" ($LASTEXITCODE -eq 0 -and (Test-Path sample-website\index.html))

Run "$folder\suit.exe" "sample.suit.json --select 2:6 --screenshot `"$test\window.png`"" 10
Check "the window" (Test-Path "$test\window.png")
# A window that stays empty has a colour or two. Suit's has its bars, its panels and the
# slide: count the colours of every fourth pixel of it, and of the canvas in its middle.
Add-Type -AssemblyName System.Drawing
$picture = [System.Drawing.Bitmap]::new("$test\window.png")
$all = @{}; $canvas = @{}
for ($x = 0; $x -lt $picture.Width; $x += 4) {
    for ($y = 0; $y -lt $picture.Height; $y += 4) {
        $colour = $picture.GetPixel($x, $y).ToArgb()
        $all[$colour] = 1
        if ([Math]::Abs($x / $picture.Width - 0.5) -lt 0.2 -and [Math]::Abs($y / $picture.Height - 0.4) -lt 0.2) {
            $canvas[$colour] = 1
        }
    }
}
Write-Output "     $($picture.Width) x $($picture.Height), $($all.Count) colours, $($canvas.Count) of them on the canvas"
$picture.Dispose()
Check "the window shows something" ($all.Count -gt 50 -and $canvas.Count -gt 5)

# It copies itself first, so waiting for this process alone is not enough.
Set-Location $root
Run "$folder\uninstall.exe" "/S" 10
for ($second = 0; $second -lt 120 -and ((Test-Path "$folder\suit.exe") -or (Test-Path $entry)); $second++) {
    Start-Sleep 1
}
Check "it is removed again" (-not (Test-Path "$folder\suit.exe") -and -not (Test-Path $entry))
Check "the decks are still there" (Test-Path "$work\sample.suit.json")
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
Write-Output "Suit $version works on $((Get-CimInstance Win32_OperatingSystem).Caption): $test\window.png"
