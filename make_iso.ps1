param(
    [string]$BinPath = "target/x86_64-unknown-none/debug/bootimage-cometos.bin",
    [string]$OutputIso = "target/cometos.iso"
)

if (-not (Test-Path $BinPath)) {
    Write-Error "Boot image not found at $BinPath. Run 'cargo bootimage' first."
    exit 1
}

$bootBytes = [System.IO.File]::ReadAllBytes((Resolve-Path $BinPath).Path)
$bootSectors = [int][Math]::Ceiling($bootBytes.Length / 2048)

# ISO 9660 structures
$sectorSize = 2048
$bootCatalogSector = 19
$bootFileStartSector = 20
$rootDirSector = $bootFileStartSector
$volumeSpaceSize = $bootFileStartSector + $bootSectors + 10

function Write-BothEndian16([byte[]]$buffer, $offset, $value) {
    $buffer[$offset] = $value -band 0xFF
    $buffer[$offset+1] = ($value -shr 8) -band 0xFF
    $buffer[$offset+2] = ($value -shr 8) -band 0xFF
    $buffer[$offset+3] = $value -band 0xFF
}

function Write-BothEndian32([byte[]]$buffer, $offset, $value) {
    $buffer[$offset] = $value -band 0xFF
    $buffer[$offset+1] = ($value -shr 8) -band 0xFF
    $buffer[$offset+2] = ($value -shr 16) -band 0xFF
    $buffer[$offset+3] = ($value -shr 24) -band 0xFF
    $buffer[$offset+4] = ($value -shr 24) -band 0xFF
    $buffer[$offset+5] = ($value -shr 16) -band 0xFF
    $buffer[$offset+6] = ($value -shr 8) -band 0xFF
    $buffer[$offset+7] = $value -band 0xFF
}

$iso = New-Object byte[] ($volumeSpaceSize * $sectorSize)
for ($i = 0; $i -lt $iso.Length; $i++) { $iso[$i] = 0 }

function Write-Sector($sector, [byte[]]$data) {
    $offset = $sector * $sectorSize
    if ($data.Length -gt $sectorSize) { throw "Data too large for sector" }
    [Array]::Copy($data, 0, $iso, $offset, $data.Length)
}

# Sector 16: Primary Volume Descriptor
$pvd = New-Object byte[] $sectorSize
$pvd[0] = 1  # PVD type
$pvd[1] = 0x43  # "CD001"
$pvd[2] = 0x44
$pvd[3] = 0x30
$pvd[4] = 0x30
$pvd[5] = 0x31
$pvd[6] = 1
$pvd[7] = 0  # version 1
$pvd[8..39] = [byte[]][char[]]"COMETOS BOOT DISK".PadRight(32)
Write-BothEndian32 $pvd 40 $volumeSpaceSize  # volume space size
Write-BothEndian16 $pvd 80 1  # volume set size
Write-BothEndian16 $pvd 84 1  # volume sequence number
Write-BothEndian16 $pvd 88 $sectorSize  # logical block size
Write-BothEndian32 $pvd 92 $volumeSpaceSize  # path table size
$pvd[96] = 0  # L path table location (LE)
$pvd[97] = 0
$pvd[98] = 0
$pvd[99] = 0
$pvd[100] = 0  # L path table optional
$pvd[101] = 0
$pvd[102] = 0
$pvd[103] = 0
Write-BothEndian32 $pvd 104 0  # M path table location (BE)
$pvd[112..115] = [byte[]][char[]]"COMETOS".PadRight(32)
$pvd[144..175] = [byte[]][char[]]"CometOS 0.2.0".PadRight(32)
$pvd[176..207] = [byte[]][char[]]"CometOS".PadRight(32)
$pvd[208..239] = [byte[]][char[]]"CometOS".PadRight(32)

# Root directory record at byte 156
$dir = New-Object byte[] 34
$dir[0] = 34  # length
$dir[1] = 0   # extended attribute length
Write-BothEndian32 $dir 2 $rootDirSector  # extent location
Write-BothEndian32 $dir 10 $sectorSize  # data length
$dir[18] = 0x02  # directory flag
$dir[25] = 1     # record length
Write-BothEndian16 $dir 28 1  # volume sequence number
$dir[32] = 0     # file identifier length
$dir[33] = 0     # padding

Write-Sector 16 $pvd

# Sector 17: Boot Record Volume Descriptor
$brvd = New-object byte[] $sectorSize
$brvd[0] = 0     # Boot record
$brvd[1..5] = [byte[]][char[]]"CD001"
$brvd[6] = 1
$brvd[7] = 0x60  # El Torito spec
for ($i = 8; $i -lt 39; $i++) { $brvd[$i] = 0 }
$brvd[39] = 0x20  # "EL TORITO SPECIFICATION"
$brvd[40] = 0x00
$brvd[41] = 0x54
$brvd[42] = 0x4F
$brvd[43] = 0x52
$brvd[44] = 0x49
$brvd[45] = 0x54
$brvd[46] = 0x4F
$brvd[47] = 0x20
$brvd[48] = 0x53
$brvd[49] = 0x50
$brvd[50] = 0x45
$brvd[51] = 0x43
$brvd[52] = 0x49
$brvd[53] = 0x46
$brvd[54] = 0x49
$brvd[55] = 0x43
$brvd[56] = 0x41
$brvd[57] = 0x54
$brvd[58] = 0x49
$brvd[59] = 0x4F
$brvd[60] = 0x4E
$brvd[61..70] = [byte[]](,0) * 10
Write-BothEndian32 $brvd 71 $bootCatalogSector  # boot catalog sector
Write-Sector 17 $brvd

# Sector 18: Volume Descriptor Set Terminator
$vdst = New-Object byte[] $sectorSize
$vdst[0] = 255
$vdst[1..5] = [byte[]][char[]]"CD001"
$vdst[6] = 1
Write-Sector 18 $vdst

# Boot catalog at sector 19
$bc = New-Object byte[] $sectorSize
# Validation entry
$bc[0] = 1    # header ID
$bc[1] = 0    # platform ID (0 = x86)
$bc[2..3] = [byte[]](0,0)  # reserved
$bc[4..5] = [byte[]][char[]]"VE"  # manufacturer ID
$bc[6..7] = [byte[]][char[]]"TE"
$bc[8..9] = [byte[]][char[]]"OS"
$bc[10] = 0
$bc[11] = 0
$bc[12] = 0
$bc[13] = 0
$bc[14] = 0x55  # checksum byte 1
$bc[15] = 0xAA  # checksum byte 2
$bc[16..18] = [byte[]](0,0,0)
$bc[19] = 0     # key byte
# Compute checksum (sum of first 16 bytes should be 0)
$sum = 0
for ($i = 0; $i -lt 16; $i++) { $sum += $bc[$i] }
$bc[14] = (0x100 - ($sum -band 0xFF)) -band 0xFF

# Initial/Default entry at byte 32
$bc[32] = 1    # boot indicator (bootable)
$bc[33] = 0    # boot media type (0 = no emulation)
$bc[34] = 0    # load segment (0 = use default 0x7C0)
$bc[35] = 0
$bc[36] = 0x04  # system type (4 = FAT16 < 32MB? just use 0)
$bc[37] = 0    # reserved
$bc[38..39] = [byte[]](0,0)  # image sectors to load (0 = all)
Write-BothEndian16 $bc 40 1  # image sector count (1 or more)
Write-BothEndian32 $bc 44 $bootFileStartSector  # boot image location

# Section header at byte 64
$bc[64] = 0x90  # more entries follow
$bc[65] = 0     # platform
$bc[66..67] = [byte[]](0,0)
$bc[68..71] = [byte[]][char[]]"    "  # manufacturer

# Final entry at byte 72
$bc[72] = 0x91  # section entry, last
$bc[73] = 0
$bc[74..75] = [byte[]](0,0)
$bc[76..79] = [byte[]][char[]]"    "
$bc[80..83] = [byte[]][char[]]"    "

Write-Sector $bootCatalogSector $bc

# Write boot image file starting at bootFileStartSector
for ($i = 0; $i -lt $bootBytes.Length; $i += $sectorSize) {
    $sectorNum = $bootFileStartSector + ($i / $sectorSize)
    $chunkSize = [Math]::Min($sectorSize, $bootBytes.Length - $i)
    $sectorData = New-Object byte[] $sectorSize
    [Array]::Copy($bootBytes, $i, $sectorData, 0, $chunkSize)
    Write-Sector $sectorNum $sectorData
}

# Root directory entry: include the boot file
# Simplified: just write path table and directory entries
# Path table (little endian)
$pathTable = New-Object byte[] 28
$pathTable[0] = 1    # directory name length
$pathTable[1] = 0    # extended attribute
Write-BothEndian32 $pathTable 2 $rootDirSector
Write-BothEndian16 $pathTable 6 1  # parent (1 = root)
$pathTable[8] = 0    # directory name "."
# Next entry
$pathTable[10] = 0   # length = 0, end marker
Write-Sector ($rootDirSector+1) $pathTable  # simplified, put path table here

# Write final ISO
[System.IO.File]::WriteAllBytes((Resolve-Path -Path $OutputIso -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Path), $iso)

# Resolve output path
$outPath = if ([System.IO.Path]::IsPathRooted($OutputIso)) { $OutputIso } else { Join-Path (Get-Location) $OutputIso }
[System.IO.File]::WriteAllBytes($outPath, $iso)
Write-Host "ISO created: $outPath ($($iso.Length) bytes)"
