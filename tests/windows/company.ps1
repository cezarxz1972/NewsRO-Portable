# What a managed laptop adds: a proxy named by a setup script (PAC), a folder without write
# access, and a machine without the WebView2 runtime.
param([Parameter(Mandatory)][string]$Zip)
. "$PSScriptRoot/tester.ps1"
New-Tester
$exe = Expand-App $Zip 'C:\Lucru'

# 1. The proxy from the setup script is used.
New-Item -ItemType Directory -Force report | Out-Null
$log = Join-Path (Resolve-Path report) 'proxy.log'
$proxy = Start-Process node -ArgumentList "`"$PSScriptRoot\proxy.mjs`" `"$log`"" -PassThru -WindowStyle Hidden
Set-ItemProperty "Registry::HKEY_USERS\$Sid\Software\Microsoft\Windows\CurrentVersion\Internet Settings" AutoConfigURL 'http://127.0.0.1:8899/proxy.pac'
$p = Start-App $exe
Wait-Window $p | Out-Null
Start-Sleep -Seconds 25
Save-Desktop 'proxy.png'
$p.CloseMainWindow() | Out-Null
if (-not $p.WaitForExit(15000)) { throw 'NewsRO did not close when asked' }
Stop-Process -Id $proxy.Id
$hosts = @(Get-Content $log | Where-Object { $_ -match '^CONNECT' } | Sort-Object -Unique)
$news = @($hosts | Where-Object { $_ -match 'digi24|protv|observator|agerpres|kanald|hotnews' })
if ($news.Count -lt 3) { throw "The company proxy was not used: $($hosts -join ', ')" }
Say "Company proxy (PAC): $($news.Count) news addresses went through it"
Remove-ItemProperty "Registry::HKEY_USERS\$Sid\Software\Microsoft\Windows\CurrentVersion\Internet Settings" AutoConfigURL

# 2. No write access: a clear message, and no files somewhere else.
New-Item -ItemType Directory -Force C:\Blocat | Out-Null
Copy-Item $exe C:\Blocat
& icacls C:\Blocat /inheritance:r /grant '*S-1-5-32-544:(OI)(CI)F' "*${Sid}:(OI)(CI)RX" | Out-Null
$p = Start-App 'C:\Blocat\NewsRO.exe'
$text = Read-Message
if ($text -notmatch 'nu poate scrie') { throw "Unexpected message: $text" }
if (-not $p.WaitForExit(10000)) { throw 'NewsRO stayed open after the message' }
if (Test-Path C:\Blocat\NewsRO-Date) { throw 'It wrote into the read-only folder' }
Say 'Folder without write access: explained, then closed'

# 3. No WebView2 runtime: a clear message. (An empty folder stands in for the missing runtime.)
New-Item -ItemType Directory -Force C:\FaraWebView | Out-Null
[Environment]::SetEnvironmentVariable('WEBVIEW2_BROWSER_EXECUTABLE_FOLDER', 'C:\FaraWebView', 'Machine')
$p = Start-App $exe
$text = Read-Message
if ($text -notmatch 'WebView2') { throw "Unexpected message: $text" }
if (-not $p.WaitForExit(10000)) { throw 'NewsRO stayed open after the message' }
Say 'Missing WebView2: explained, then closed'
exit 0
