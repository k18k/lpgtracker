# Makes the installer from what `uxide build windows` has built. Needs WiX 3, which the computers of
# GitHub have. Usage: build.ps1 -Version 3.0.12 -Out zwrot-lpg.msi
param([Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
$app = "$root\target\uxide\zwrot-lpg\windows-release\Zwrot LPG"
if (-not (Test-Path "$app\Zwrot LPG.exe")) { throw "run ``uxide build windows`` first" }
$work = New-Item -ItemType Directory -Force "$root\target\msi"

# An icon file is a list of pictures, which may be PNG files as they are.
Add-Type -AssemblyName System.Drawing
$pictures = foreach ($side in 16, 32, 48, 256) {
    $source = [Drawing.Image]::FromFile("$root\assets\images\icon.png")
    $picture = New-Object Drawing.Bitmap $side, $side
    $canvas = [Drawing.Graphics]::FromImage($picture)
    $canvas.InterpolationMode = "HighQualityBicubic"
    $canvas.DrawImage($source, 0, 0, $side, $side)
    $file = New-Object IO.MemoryStream
    $picture.Save($file, [Drawing.Imaging.ImageFormat]::Png)
    $canvas, $picture, $source | ForEach-Object { $_.Dispose() }
    @{ side = $side; bytes = $file.ToArray() }
}
$icon = New-Object IO.MemoryStream
$writer = New-Object IO.BinaryWriter $icon
0, 1, $pictures.Count | ForEach-Object { $writer.Write([uint16]$_) }
$at = 6 + 16 * $pictures.Count
foreach ($picture in $pictures) {
    # A side of 256 is written as 0.
    $writer.Write([byte]($picture.side % 256)); $writer.Write([byte]($picture.side % 256))
    $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]32)
    $writer.Write([uint32]$picture.bytes.Length); $writer.Write([uint32]$at)
    $at += $picture.bytes.Length
}
foreach ($picture in $pictures) { $writer.Write([byte[]]$picture.bytes) }
[IO.File]::WriteAllBytes("$work\app.ico", $icon.ToArray())

function Invoke-Wix($tool) {
    & "${env:WIX}bin\$tool.exe" -nologo @args
    if ($LASTEXITCODE -ne 0) { throw "$tool failed" }
}
Invoke-Wix heat dir $app -cg Files -dr INSTALLFOLDER -srd -sreg -scom -ag -var var.App -out "$work\files.wxs"
Invoke-Wix candle -arch x64 "-dVersion=$Version" "-dApp=$app" "-dIcon=$work\app.ico" -out "$work\" "$work\files.wxs" "$PSScriptRoot\installer.wxs"
# These three want a key in the registry for every file, because a user could have a folder that
# moves between computers. The folder for local data never does.
Invoke-Wix light -sice:ICE38 -sice:ICE64 -sice:ICE91 -spdb -out $Out "$work\files.wixobj" "$work\installer.wixobj"
Get-Item $Out
