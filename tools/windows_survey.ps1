<# KoshOS Phase 0 - read-only Windows survey. UNTESTED (written on Linux; PowerShell was not available to run it).
   Reads hardware/OS facts only: nothing is installed, changed or sent anywhere. It writes koshos-survey.json next to
   this script. Open the file and check it before sharing; it excludes your user name and computer name.
   Run:  powershell -ExecutionPolicy Bypass -File .\windows_survey.ps1 #>
$ErrorActionPreference = 'SilentlyContinue'
$os   = Get-CimInstance Win32_OperatingSystem
$cpu  = Get-CimInstance Win32_Processor | Select-Object -First 1
$disk = Get-PhysicalDisk | Select-Object FriendlyName, MediaType, BusType, @{n='SizeGB';e={[math]::Round($_.Size/1GB)}}
$wv2  = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}').pv
$pnp  = Get-PnpDevice -PresentOnly | Where-Object { $_.Class -in 'Printer','Ports','HIDClass','Keyboard','USB','Bluetooth' } |
        Select-Object Class, FriendlyName, Manufacturer, Status
$out = [ordered]@{
  collected_utc = (Get-Date).ToUniversalTime().ToString('s')
  os            = "$($os.Caption) $($os.Version) build $($os.BuildNumber) $($os.OSArchitecture)"
  cpu           = "$($cpu.Name) cores=$($cpu.NumberOfCores) threads=$($cpu.NumberOfLogicalProcessors)"
  ram_gb        = [math]::Round($os.TotalVisibleMemorySize/1MB, 1)
  disks         = $disk
  webview2      = $wv2
  display       = (Get-CimInstance Win32_VideoController | Select-Object Name, CurrentHorizontalResolution, CurrentVerticalResolution)
  printers      = (Get-Printer | Select-Object Name, DriverName, PortName, Type)
  serial_ports  = (Get-CimInstance Win32_SerialPort | Select-Object DeviceID, Name, Description)
  attached      = $pnp
}
$path = Join-Path $PSScriptRoot 'koshos-survey.json'
$out | ConvertTo-Json -Depth 4 | Out-File -Encoding utf8 $path
Write-Host "Wrote $path - review it, then share it."
