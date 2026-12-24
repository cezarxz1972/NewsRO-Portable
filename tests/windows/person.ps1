# An employee without administrator rights unzips the folder, uses NewsRO, closes it and opens it
# again. Then: did anything land outside the folder?
param([Parameter(Mandatory)][string]$Zip)
. "$PSScriptRoot/tester.ps1"
New-Tester
$exe = Expand-App $Zip 'C:\Lucru\NewsRO test'
$folder = Split-Path $exe
$home2 = "C:\Users\angajat"
$list = { Get-ChildItem $home2 -Recurse -Force -File -ErrorAction SilentlyContinue | ForEach-Object FullName }
Start-Sleep -Seconds 3
$before = & $list
$programs = @("$env:ProgramData", $env:ProgramFiles, ${env:ProgramFiles(x86)}) | ForEach-Object { Get-ChildItem $_ -Force -Name }

$clock = [Diagnostics.Stopwatch]::StartNew()
$p = Start-App $exe
$window = Wait-Window $p
Say "Window after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s, started by an account without administrator rights"
$owner = (Get-CimInstance Win32_Process -Filter "ProcessId=$($p.Id)" | Invoke-CimMethod -MethodName GetOwnerSid).Sid
if ($owner -ne $Sid) { throw "NewsRO runs as $owner" }
# Give the news time to load and its thumbnails to reach the folder (slow runner networks vary).
$thumbs = Join-Path $folder 'NewsRO-Date\cache\thumbs'
$pictures = 0
for ($i = 0; $i -lt 24 -and $pictures -lt 2; $i++) {
  Start-Sleep -Seconds 2
  $p.Refresh()
  if ($p.HasExited) { throw "NewsRO closed by itself with code $($p.ExitCode)" }
  $pictures = @(Get-ChildItem $thumbs -Recurse -File -ErrorAction SilentlyContinue).Count
}
if ([NewsRO.Win32]::IsHungAppWindow($window)) { throw 'The window is not responding' }
Save-Desktop 'person.png'

$second = Start-App $exe
if (-not $second.WaitForExit(15000)) { throw 'A second copy stayed open' }

Close-App $p
Start-Sleep -Seconds 4

$data = Join-Path $folder 'NewsRO-Date'
foreach ($f in 'newsro.sqlite', 'cache\thumbs', 'cache\sitemaps', 'web\EBWebView', 'temp') { if (-not (Test-Path (Join-Path $data $f))) { throw "Missing from the portable folder: $f" } }
$pictures = @(Get-ChildItem (Join-Path $data 'cache\thumbs') -Recurse -File).Count
if ($pictures -lt 1) { throw "No pictures were cached in the folder in $((2*$i)) s: the news did not load" }
$size = [math]::Round((Get-ChildItem $folder -Recurse -File -Force | Measure-Object Length -Sum).Sum / 1MB)
Say "Everything is in the folder: $pictures pictures, $size MB in total"

$new = & $list | Where-Object { $before -notcontains $_ }
$ours = @($new | Where-Object { $_ -match 'newsro|EBWebView' })
Write-Host "New files in the account's profile (Windows writes its own while any program runs):"; $new | ForEach-Object { Write-Host "  $_" }
$ours += @($new | Where-Object { $_ -match '\\AppData\\Local\\Temp\\' })
if ($ours) { throw "Files outside the folder: $($ours -join ', ')" }
$programsNow = @("$env:ProgramData", $env:ProgramFiles, ${env:ProgramFiles(x86)}) | ForEach-Object { Get-ChildItem $_ -Force -Name }
if ($programsNow -match 'newsro') { throw 'Something was installed' }
# The account's whole registry. Windows keeps its own lists of the programs it started and of the
# notification-area icons it showed, for any program: those are printed, not counted.
$windowsOwn = 'MuiCache|AppCompatFlags|FeatureUsage|UserAssist|RunMRU|RecentDocs|NotifyIconSettings|Notifications\\Settings|TypedPaths|BagMRU|IrisService|CloudStore|Compatibility Assistant'
foreach ($hive in "HKU\$Sid", "HKU\${Sid}_Classes") {
  $key = ''
  foreach ($line in (& reg query $hive /s /f newsro 2>$null)) {
    if ($line -match '^HKEY_') { $key = $line }
    if ($line -notmatch 'newsro') { continue }
    Write-Host "  registry: $key | $line"
    if ($key -notmatch $windowsOwn) { throw "NewsRO is in the registry: $key $line" }
  }
}
Say 'Nothing of NewsRO in the account profile, its Temp folder, its registry, Program Files or ProgramData'

# The folder is moved (another laptop, a stick) and still works with its data.
Move-Item $folder 'C:\Lucru\Mutat'
$p = Start-App 'C:\Lucru\Mutat\NewsRO.exe'
Wait-Window $p | Out-Null
Start-Sleep -Seconds 5
Close-App $p
Say 'The moved folder still opens'
exit 0
