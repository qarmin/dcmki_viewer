<#
.SYNOPSIS
    Registers dcmki_viewer as a handler for DICOM files on Windows.

.DESCRIPTION
    Writes a per-user (HKCU) file association, so no administrator rights are needed
    and nothing changes for other accounts on the machine. It registers:
      * a ProgID (dcmki_viewer.dcm) with an open command,
      * .dcm in the "Open with" list,
      * "Open with DICOM Viewer" in the context menu of any file
        (DICOM files exported from PACS often have no extension at all),
      * "Open folder in DICOM Viewer" in the context menu of folders.

    If .dcm has no default application yet, the script also makes dcmki_viewer the
    default. If another program already owns .dcm, Windows 8+ keeps that choice in a
    hash-protected UserChoice key that no third-party tool may write - in that case pick
    the viewer once by hand (the script prints how).

.PARAMETER ExePath
    Path to dcmki_viewer.exe. When omitted, the script looks for the executable next to
    itself and in the usual cargo output directories.

.PARAMETER Unregister
    Removes everything this script created.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-dicom-association.ps1

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-dicom-association.ps1 -ExePath "C:\Tools\dcmki_viewer.exe"

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-dicom-association.ps1 -Unregister
#>
[CmdletBinding()]
param(
    [string] $ExePath,
    [switch] $Unregister
)

$ErrorActionPreference = 'Stop'

$ProgId     = 'dcmki_viewer.dcm'
$AppName    = 'DICOM Viewer'
$VerbKey    = 'dcmki_viewer'
$FileVerb   = 'Open with DICOM Viewer'
$FolderVerb = 'Open folder in DICOM Viewer'
$Extension  = '.dcm'
$ExeNames   = @('dcmki_viewer.exe', 'windows_dcmki_viewer.exe')

# The registry PSProvider treats "*" in a path as a wildcard, so go through the .NET API.
function Set-RegValue([string] $KeyPath, [string] $Name, [string] $Value) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($KeyPath)
    try {
        $key.SetValue($Name, $Value, [Microsoft.Win32.RegistryValueKind]::String)
    } finally {
        $key.Dispose()
    }
}

function Get-RegValue([string] $KeyPath, [string] $Name) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($KeyPath)
    if ($null -eq $key) { return $null }
    try {
        return $key.GetValue($Name)
    } finally {
        $key.Dispose()
    }
}

function Remove-RegTree([string] $KeyPath) {
    [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree($KeyPath, $false)
}

function Remove-RegValue([string] $KeyPath, [string] $Name) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($KeyPath, $true)
    if ($null -eq $key) { return }
    try {
        $key.DeleteValue($Name, $false)
    } finally {
        $key.Dispose()
    }
}

# Delete a key only when it is empty - other applications share .dcm keys with us.
function Remove-RegKeyIfEmpty([string] $KeyPath) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($KeyPath)
    if ($null -eq $key) { return }
    $empty = ($key.SubKeyCount -eq 0) -and ($key.ValueCount -eq 0)
    $key.Dispose()
    if ($empty) { Remove-RegTree $KeyPath }
}

function Resolve-ExePath([string] $Candidate) {
    if ($Candidate) {
        if (-not (Test-Path -LiteralPath $Candidate -PathType Leaf)) {
            throw "Executable not found: $Candidate"
        }
        return (Resolve-Path -LiteralPath $Candidate).ProviderPath
    }

    $here   = Split-Path -Parent $PSCommandPath
    $repo   = Resolve-Path -LiteralPath (Join-Path $here '..\..') -ErrorAction SilentlyContinue
    $probes = @(
        (Join-Path $here 'dcmki_viewer.exe')
        (Join-Path $here 'windows_dcmki_viewer.exe')
    )
    if ($repo) {
        $probes += @(
            (Join-Path $repo 'binaries\windows_dcmki_viewer.exe')
            (Join-Path $repo 'target\release\dcmki_viewer.exe')
            (Join-Path $repo 'target\x86_64-pc-windows-gnu\release\dcmki_viewer.exe')
            (Join-Path $repo 'target\debug\dcmki_viewer.exe')
        )
    }
    foreach ($p in $probes) {
        if (Test-Path -LiteralPath $p -PathType Leaf) {
            return (Resolve-Path -LiteralPath $p).ProviderPath
        }
    }
    throw "dcmki_viewer.exe not found. Pass its location with -ExePath."
}

# Tell Explorer that associations changed, otherwise icons and menus lag until sign-out.
function Invoke-AssocChanged {
    if (-not ('Dcmki.Shell32' -as [type])) {
        Add-Type -Namespace Dcmki -Name Shell32 -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("shell32.dll")]
public static extern void SHChangeNotify(int eventId, uint flags, System.IntPtr item1, System.IntPtr item2);
'@
    }
    # SHCNE_ASSOCCHANGED, SHCNF_IDLIST
    [Dcmki.Shell32]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
}

if ($Unregister) {
    Remove-RegTree "Software\Classes\$ProgId"
    Remove-RegTree "Software\Classes\*\shell\$VerbKey"
    Remove-RegTree "Software\Classes\Directory\shell\$VerbKey"
    Remove-RegTree "Software\Classes\Directory\Background\shell\$VerbKey"
    foreach ($name in $ExeNames) {
        Remove-RegTree "Software\Classes\Applications\$name"
    }

    Remove-RegValue "Software\Classes\$Extension\OpenWithProgids" $ProgId
    Remove-RegKeyIfEmpty "Software\Classes\$Extension\OpenWithProgids"

    if ((Get-RegValue "Software\Classes\$Extension" '') -eq $ProgId) {
        Remove-RegValue "Software\Classes\$Extension" ''
    }
    Remove-RegKeyIfEmpty "Software\Classes\$Extension"

    Invoke-AssocChanged
    Write-Host "Unregistered $AppName." -ForegroundColor Green
    Write-Host "Windows may keep listing it under 'Open with' until you sign out and back in."
    return
}

$exe     = Resolve-ExePath $ExePath
$exeName = Split-Path -Leaf $exe
$command = '"{0}" "%1"' -f $exe
$icon    = '{0},0' -f $exe

Write-Host "Registering $AppName" -ForegroundColor Cyan
Write-Host "  executable : $exe"
Write-Host "  scope      : current user (HKCU, no admin rights needed)"

# ProgID: what Windows opens a .dcm file with.
Set-RegValue "Software\Classes\$ProgId" '' 'DICOM File'
Set-RegValue "Software\Classes\$ProgId" 'FriendlyTypeName' 'DICOM File'
Set-RegValue "Software\Classes\$ProgId\DefaultIcon" '' $icon
Set-RegValue "Software\Classes\$ProgId\shell\open\command" '' $command

# Offer the viewer in the "Open with" list for .dcm.
Set-RegValue "Software\Classes\$Extension\OpenWithProgids" $ProgId ''
Set-RegValue "Software\Classes\Applications\$exeName" 'FriendlyAppName' $AppName
Set-RegValue "Software\Classes\Applications\$exeName\shell\open\command" '' $command
Set-RegValue "Software\Classes\Applications\$exeName\SupportedTypes" $Extension ''

# Context menu for any file - PACS exports frequently carry no extension.
Set-RegValue "Software\Classes\*\shell\$VerbKey" '' $FileVerb
Set-RegValue "Software\Classes\*\shell\$VerbKey" 'Icon' $icon
Set-RegValue "Software\Classes\*\shell\$VerbKey\command" '' $command

# Context menu for folders - the viewer accepts a directory and scans it recursively.
Set-RegValue "Software\Classes\Directory\shell\$VerbKey" '' $FolderVerb
Set-RegValue "Software\Classes\Directory\shell\$VerbKey" 'Icon' $icon
Set-RegValue "Software\Classes\Directory\shell\$VerbKey\command" '' $command
Set-RegValue "Software\Classes\Directory\Background\shell\$VerbKey" '' $FolderVerb
Set-RegValue "Software\Classes\Directory\Background\shell\$VerbKey" 'Icon' $icon
Set-RegValue "Software\Classes\Directory\Background\shell\$VerbKey\command" '' ('"{0}" "%V"' -f $exe)

# Claim .dcm only when nothing else owns it; UserChoice always wins and cannot be forged.
$userChoice  = Get-RegValue "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\$Extension\UserChoice" 'ProgId'
$currentProg = Get-RegValue "Software\Classes\$Extension" ''
$isDefault   = $false

if ($userChoice) {
    $isDefault = ($userChoice -eq $ProgId)
} elseif (-not $currentProg -or $currentProg -eq $ProgId) {
    Set-RegValue "Software\Classes\$Extension" '' $ProgId
    $isDefault = $true
}

Invoke-AssocChanged

Write-Host ''
if ($isDefault) {
    Write-Host "Done - $Extension files now open in $AppName." -ForegroundColor Green
} else {
    Write-Host "Done - $AppName is registered, but another program still owns $Extension." -ForegroundColor Yellow
    Write-Host "Windows protects that choice, so set it once by hand:"
    Write-Host "  right-click any .dcm file -> Open with -> Choose another app"
    Write-Host "  -> $AppName -> tick 'Always use this app'"
    Write-Host "(or: Settings -> Apps -> Default apps -> Choose defaults by file type -> $Extension)"
}
Write-Host ''
Write-Host "Also added: '$FileVerb' for files and '$FolderVerb' for folders."
Write-Host "On Windows 11 those entries live under 'Show more options' (Shift+F10)."
Write-Host "Undo everything with: -Unregister"
