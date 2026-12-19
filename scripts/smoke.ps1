# Installs the freshly built Windows version, cleans a throwaway folder with it and opens the app.
$ErrorActionPreference = 'Stop'
$slug = (Get-Content brand.json | ConvertFrom-Json).slug
$name = (Get-Content brand.json | ConvertFrom-Json).name
$cli = (Resolve-Path "release/$slug-cli.exe").Path
$realProfile = $env:USERPROFILE; $realAppData = $env:APPDATA
$demo = Join-Path $env:RUNNER_TEMP 'demo'

function New-Demo {
  New-Item -ItemType Directory -Force "$demo/code/shop/node_modules/a", "$demo/Documents", "$demo/AppData/Roaming" | Out-Null
  '{}' | Set-Content "$demo/code/shop/package.json"
  'keep' | Set-Content "$demo/Documents/note.txt"
  [IO.File]::WriteAllBytes("$demo/code/shop/node_modules/a/file", (New-Object byte[] 3000000))
}
function Check($ok, $what) { if ($ok) { "ok    $what" } else { throw "FAILED: $what" } }

New-Demo
$env:USERPROFILE = $demo; $env:APPDATA = "$demo/AppData/Roaming"
& $cli purge | Out-Host
Check (Test-Path "$demo/code/shop/node_modules/a/file") 'a preview removes nothing'
& $cli purge --yes | Out-Host
Check (-not (Test-Path "$demo/code/shop/node_modules")) 'node_modules moved to the Recycle Bin'
$run = (& $cli history --json | ConvertFrom-Json)[0].run
& $cli undo $run | Out-Host
Check (Test-Path "$demo/code/shop/node_modules/a/file") 'put back from the Recycle Bin'
& $cli purge --yes --permanent | Out-Host
Check (-not (Test-Path "$demo/code/shop/node_modules")) 'deleted permanently'
Check ((Test-Path "$demo/code/shop/package.json") -and (Test-Path "$demo/Documents/note.txt")) 'everything else is still there'
$env:USERPROFILE = $realProfile; $env:APPDATA = $realAppData
& $cli scan --node-modules | Select-Object -First 60 | Out-Host
& $cli status | Out-Host
& $cli optimize | Out-Host

$setup = Get-ChildItem release/*-setup.exe | Select-Object -First 1
Start-Process $setup.FullName '/S' -Wait
$exe = Get-ChildItem "$env:LOCALAPPDATA/$name/*.exe" | Where-Object Name -notlike 'unins*' | Select-Object -First 1
Check ($null -ne $exe) "installed to $($exe.FullName)"
$p = Start-Process $exe.FullName -PassThru
Start-Sleep 40
$p.Refresh()
Check (-not $p.HasExited) 'the app is still running after 40 seconds'
"window title: $($p.MainWindowTitle)"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$i = New-Object Drawing.Bitmap $b.Width, $b.Height
[Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
New-Item -ItemType Directory -Force smoke | Out-Null
$i.Save((Join-Path (Resolve-Path smoke).Path 'windows.png'))
$null = $p.CloseMainWindow(); Start-Sleep 6; $p.Refresh()
Check $p.HasExited 'closing the window quits the app'
