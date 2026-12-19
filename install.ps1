$ErrorActionPreference = "Stop"

$Repo = "woott07/rust-cli-toolkit"
$Url = "https://github.com/$Repo/releases/latest/download/rtr-x86_64-pc-windows-msvc.zip"
$InstallDir = "$env:LOCALAPPDATA\rtr"
$ZipPath = "$env:TEMP\rtr.zip"

Write-Host "Downloading rtr for Windows..."
Invoke-WebRequest -Uri $Url -OutFile $ZipPath

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Expand-Archive -Path $ZipPath -DestinationPath $InstallDir -Force
Remove-Item $ZipPath

# Add to User PATH if not already present
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    Write-Host "Added $InstallDir to your PATH. Restart your terminal to use 'rtr'."
}

Write-Host "Installed! Run 'rtr --version' to verify."
