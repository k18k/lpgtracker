# Installs the app, puts a newer version over it and removes it, as people do. It changes the
# computer it runs on, so it is for those of GitHub. Usage: test.ps1 -Old a.msi -New b.msi -Version 3.0.12
param([Parameter(Mandatory)][string]$Old, [Parameter(Mandatory)][string]$New, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = "Stop"
$folder = "$env:LOCALAPPDATA\Programs\Zwrot LPG"
$link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Zwrot LPG.lnk"
$data = "$env:LOCALAPPDATA\pl.zwrotlpg.lpgtracker3\Data"

function Invoke-Installer($action, $file) {
    $log = "$env:TEMP\msi.log"
    $run = Start-Process msiexec -ArgumentList $action, "`"$(Resolve-Path $file)`"", "/qn", "/l*v", "`"$log`"" -Wait -PassThru
    if ($run.ExitCode -ne 0) { Get-Content $log -Tail 60; throw "msiexec $action ended with $($run.ExitCode)" }
}
function Get-Listed {
    Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" | Where-Object DisplayName -eq "Zwrot LPG"
}
function Assert($what, $is) { if (-not $is) { throw "not so: $what" }; "ok: $what" }

New-Item -ItemType Directory -Force $data | Out-Null
Set-Content "$data\entries.txt" "of the owner"

Invoke-Installer /i $Old
Assert "the program is there" (Test-Path "$folder\Zwrot LPG.exe")
Assert "its fonts are there" (Test-Path "$folder\fonts\Barlow-Regular.ttf")
Assert "it is in the start menu" (Test-Path $link)
Assert "Windows lists it once" (@(Get-Listed).Count -eq 1)

Invoke-Installer /i $New
Assert "the new version has taken the place of the old one" (@(Get-Listed).Count -eq 1 -and (Get-Listed).DisplayVersion -eq $Version)
Assert "the program is still there" (Test-Path "$folder\Zwrot LPG.exe")

Invoke-Installer /x $New
Assert "Windows does not list it any more" (@(Get-Listed).Count -eq 0)
Assert "the folder is gone" (-not (Test-Path $folder))
Assert "the start menu is clean" (-not (Test-Path $link))
Assert "its links are gone" (-not (Test-Path "HKCU:\Software\Classes\lpgtracker3"))
Assert "the entries of the owner stay" (Test-Path "$data\entries.txt")
