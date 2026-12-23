$ErrorActionPreference = "Stop"
$exe = "C:\Users\meli\AppData\Local\Temp\opencode\llm-target\debug\local-llm-tools.exe"
$ex = "C:\Users\meli\AppData\Local\Temp\opencode\examples"
$src = "$ex\sources"

function Invoke-Example {
    param($Tool, $OutDir, $Name, [string[]]$ToolArgs)
    $stage = Join-Path $OutDir "_stage_$Name"
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    $full = $ToolArgs + @("--out", $stage)
    & $exe $Tool @full
    $code = $LASTEXITCODE
    if ($code -eq 0) {
        $f = Get-ChildItem $stage -File -Filter "*.mp4" | Select-Object -First 1
        if ($f) {
            Move-Item $f.FullName (Join-Path $OutDir "$Name.mp4") -Force
            Write-Host "OK   $Tool $Name"
        } else { Write-Host "NOOUT $Tool $Name" }
    } else { Write-Host "FAIL($code) $Tool $Name" }
    Remove-Item $stage -Recurse -Force
}

# ---------- parts for merge / speed ----------
$parts = "$ex\merge\parts"
New-Item -ItemType Directory -Force -Path $parts | Out-Null
Invoke-Example trim $parts "l2a" @("--input", "$src\base-landscape.mp4", "--start", "0", "--end", "2")
Invoke-Example trim $parts "l2b" @("--input", "$src\base-landscape.mp4", "--start", "5", "--end", "7")
Invoke-Example trim $parts "l2c" @("--input", "$src\base-landscape.mp4", "--start", "8", "--end", "10")
Invoke-Example trim $parts "l2d" @("--input", "$src\base-landscape.mp4", "--start", "10", "--end", "12")
Invoke-Example trim $parts "p2a" @("--input", "$src\base-portrait.mp4", "--start", "0", "--end", "2")
Invoke-Example trim $parts "p2b" @("--input", "$src\base-portrait.mp4", "--start", "4", "--end", "6")
Invoke-Example trim $parts "s2"  @("--input", "$src\base-square.mp4", "--start", "0", "--end", "2")
Invoke-Example trim $parts "q2"  @("--input", "$src\base-square.mp4", "--start", "2", "--end", "4")
Invoke-Example trim $parts "sh2" @("--input", "$src\base-short.mp4", "--start", "0", "--end", "2")
Invoke-Example trim $parts "sq1" @("--input", "$src\base-square.mp4", "--start", "1", "--end", "2")

# ---------- trim: 10 ----------
$t = "$ex\trim"
Invoke-Example trim $t "01" @("--input", "$src\base-landscape.mp4", "--start", "0", "--end", "3")
Invoke-Example trim $t "02" @("--input", "$src\base-landscape.mp4", "--start", "2", "--duration", "4")
Invoke-Example trim $t "03" @("--input", "$src\base-landscape.mp4", "--start", "1", "--end", "5", "--mode", "fast")
Invoke-Example trim $t "04" @("--input", "$src\base-portrait.mp4", "--start", "0", "--end", "4")
Invoke-Example trim $t "05" @("--input", "$src\base-portrait.mp4", "--start", "2", "--end", "6", "--mode", "fast")
Invoke-Example trim $t "06" @("--input", "$src\base-scenes.mp4", "--start", "5", "--end", "10")
Invoke-Example trim $t "07" @("--input", "$src\base-scenes.mp4", "--start", "12", "--duration", "5")
Invoke-Example trim $t "08" @("--input", "$src\base-scenes.mp4", "--start", "3", "--end", "7", "--mode", "fast")
Invoke-Example trim $t "09" @("--input", "$src\base-short.mp4", "--start", "0", "--end", "2")
Invoke-Example trim $t "10" @("--input", "$src\base-square.mp4", "--start", "1", "--end", "4")

# ---------- merge: 10 ----------
$m = "$ex\merge"
Invoke-Example merge $m "01" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4")
Invoke-Example merge $m "02" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4", "--input", "$parts\l2c.mp4")
Invoke-Example merge $m "03" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4", "--input", "$parts\l2c.mp4", "--input", "$parts\l2d.mp4")
Invoke-Example merge $m "04" @("--input", "$parts\p2a.mp4", "--input", "$parts\p2b.mp4")
Invoke-Example merge $m "05" @("--input", "$parts\s2.mp4", "--input", "$parts\q2.mp4")
Invoke-Example merge $m "06" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4", "--crossfade", "0.5")
Invoke-Example merge $m "07" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4", "--crossfade", "1.0")
Invoke-Example merge $m "08" @("--input", "$parts\l2a.mp4", "--input", "$parts\l2b.mp4", "--input", "$parts\l2c.mp4", "--crossfade", "0.5")
Invoke-Example merge $m "09" @("--input", "$parts\l2a.mp4", "--input", "$parts\p2a.mp4", "--input", "$parts\s2.mp4", "--reencode")
Invoke-Example merge $m "10" @("--input", "$parts\l2a.mp4", "--input", "$parts\sh2.mp4", "--reencode")

# ---------- speed: 10 ----------
$s = "$ex\speed"
Invoke-Example speed $s "01" @("--input", "$src\base-short.mp4", "--speed", "0.5")
Invoke-Example speed $s "02" @("--input", "$src\base-landscape.mp4", "--speed", "2")
Invoke-Example speed $s "03" @("--input", "$src\base-landscape.mp4", "--speed", "4")
Invoke-Example speed $s "04" @("--input", "$parts\sq1.mp4", "--speed", "0.25")
Invoke-Example speed $s "05" @("--input", "$src\base-short.mp4", "--reverse")
Invoke-Example speed $s "06" @("--input", "$src\base-portrait.mp4", "--reverse")
Invoke-Example speed $s "07" @("--input", "$src\base-short.mp4", "--boomerang")
Invoke-Example speed $s "08" @("--input", "$parts\sq1.mp4", "--boomerang", "--mute")
Invoke-Example speed $s "09" @("--input", "$src\base-landscape.mp4", "--speed", "2", "--mute")
Invoke-Example speed $s "10" @("--input", "$src\base-short.mp4", "--speed", "1.5")

# ---------- transform: 10 ----------
$tr = "$ex\transform"
Invoke-Example transform $tr "01" @("--input", "$src\base-square.mp4", "--width", "640")
Invoke-Example transform $tr "02" @("--input", "$src\base-short.mp4", "--width", "1280", "--height", "720", "--fit", "contain", "--pad-color", "red")
Invoke-Example transform $tr "03" @("--input", "$src\base-portrait.mp4", "--width", "640", "--height", "360", "--fit", "cover")
Invoke-Example transform $tr "04" @("--input", "$src\base-square.mp4", "--crop", "320:320:100:100")
Invoke-Example transform $tr "05" @("--input", "$src\base-short.mp4", "--crop", "200:100:50:50")
Invoke-Example transform $tr "06" @("--input", "$src\base-short.mp4", "--rotate", "90")
Invoke-Example transform $tr "07" @("--input", "$src\base-square.mp4", "--rotate", "180")
Invoke-Example transform $tr "08" @("--input", "$src\base-portrait.mp4", "--rotate", "270")
Invoke-Example transform $tr "09" @("--input", "$src\base-square.mp4", "--flip-h")
Invoke-Example transform $tr "10" @("--input", "$src\base-short.mp4", "--flip-v")

Write-Host "ALL DONE"
