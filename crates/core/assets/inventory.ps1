
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$err=[ordered]@{}
$time=[ordered]@{}
$total=[Diagnostics.Stopwatch]::StartNew()
function Q([string]$n,[scriptblock]$b){$w=[Diagnostics.Stopwatch]::StartNew();try{$r=,@(& $b)}catch{$script:err[$n]="$($_.Exception.Message)".Trim();$r=,@()};$script:time[$n]=$w.ElapsedMilliseconds;$r}
function S($a){if($a){(-join($a|Where-Object{$_ -ne 0}|ForEach-Object{[char]$_})).Trim()}}
function I($d,[string]$f='s'){if($d){([datetime]$d).ToString($f)}}

$admin=$false
try{$admin=([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)}catch{}

$machine=Q 'machine' {Get-CimInstance Win32_ComputerSystem|Select-Object Manufacturer,Model,SystemFamily,SystemType,TotalPhysicalMemory,HypervisorPresent,PartOfDomain,Domain}
$bios=Q 'bios' {Get-CimInstance Win32_BIOS|ForEach-Object{[pscustomobject]@{Manufacturer=$_.Manufacturer;Version=$_.SMBIOSBIOSVersion;ReleaseDate=(I $_.ReleaseDate 'yyyy-MM-dd');SerialNumber=$_.SerialNumber}}}
$secureboot=Q 'secureboot' {[pscustomobject]@{Enabled=[bool](Confirm-SecureBootUEFI)}}
$os=Q 'os' {Get-CimInstance Win32_OperatingSystem|ForEach-Object{$r=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -ErrorAction SilentlyContinue;[pscustomobject]@{Caption=$_.Caption;SystemDrive=$_.SystemDrive;FirmwareType=$env:firmware_type;Version=$_.Version;BuildNumber=$_.BuildNumber;DisplayVersion=$r.DisplayVersion;OSArchitecture=$_.OSArchitecture;TotalVisibleMemorySize=$_.TotalVisibleMemorySize;FreePhysicalMemory=$_.FreePhysicalMemory;InstallDate=(I $_.InstallDate);LastBootUpTime=(I $_.LastBootUpTime)}}}
$cpu=Q 'cpu' {Get-CimInstance Win32_Processor|Select-Object Name,Manufacturer,NumberOfCores,NumberOfLogicalProcessors,MaxClockSpeed,CurrentClockSpeed,SocketDesignation,L2CacheSize,L3CacheSize,VirtualizationFirmwareEnabled,LoadPercentage}
$board=Q 'board' {Get-CimInstance Win32_BaseBoard|Select-Object Manufacturer,Product,Version,SerialNumber}
$ram=Q 'ram' {Get-CimInstance Win32_PhysicalMemory|Select-Object Manufacturer,PartNumber,SerialNumber,Capacity,Speed,ConfiguredClockSpeed,DeviceLocator,BankLabel,SMBIOSMemoryType,FormFactor}
$memoryarray=Q 'memoryarray' {Get-CimInstance Win32_PhysicalMemoryArray|Select-Object -First 1 MemoryDevices,MaxCapacity}

$vram=@{}
$null=Q 'vram' {Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' -ErrorAction SilentlyContinue|ForEach-Object{$m=$_.'HardwareInformation.qwMemorySize';if($m -is [byte[]]){if($m.Length -ge 8){$m=[BitConverter]::ToUInt64($m,0)}else{$m=$null}};if($m -and $_.DriverDesc){$vram[[string]$_.DriverDesc]=[uint64]$m}}}
$gpu=Q 'gpu' {Get-CimInstance Win32_VideoController|ForEach-Object{$k=[string]$_.Name;$v=$_.AdapterRAM;$s='AdapterRAM';if($vram.ContainsKey($k)){$v=$vram[$k];$s='registre'};[pscustomobject]@{Name=$_.Name;VRAM=$v;VRAMSource=$s;DriverVersion=$_.DriverVersion;DriverDate=(I $_.DriverDate 'yyyy-MM-dd');VideoModeDescription=$_.VideoModeDescription;RefreshRate=$_.CurrentRefreshRate}}}

$disks=Q 'disks' {Get-PhysicalDisk|ForEach-Object{$r=$null;try{$r=$_|Get-StorageReliabilityCounter -ErrorAction Stop}catch{};[pscustomobject]@{Model=$_.FriendlyName;MediaType="$($_.MediaType)";BusType="$($_.BusType)";Size=$_.Size;Health="$($_.HealthStatus)";Status="$($_.OperationalStatus)";SerialNumber="$($_.SerialNumber)".Trim();Firmware=$_.FirmwareVersion;Temperature=$r.Temperature;PowerOnHours=$r.PowerOnHours;Wear=$r.Wear;ReadErrors=$r.ReadErrorsTotal}}}
if(-not $disks.Count){$disks=Q 'disks_fallback' {Get-CimInstance Win32_DiskDrive|ForEach-Object{[pscustomobject]@{Model=$_.Model;MediaType='';BusType=$_.InterfaceType;Size=$_.Size;Status=$_.Status;SerialNumber="$($_.SerialNumber)".Trim()}}}}
$volumes=Q 'volumes' {Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3'|Select-Object DeviceID,VolumeName,FileSystem,Size,FreeSpace}
$bitlocker=Q 'bitlocker' {Get-BitLockerVolume|ForEach-Object{[pscustomobject]@{MountPoint=$_.MountPoint;Protection="$($_.ProtectionStatus)";Status="$($_.VolumeStatus)";Percent=$_.EncryptionPercentage}}}

$adapters=Q 'adapters' {Get-NetAdapter -Physical|ForEach-Object{[pscustomobject]@{Name=$_.Name;InterfaceDescription=$_.InterfaceDescription;Status="$($_.Status)";LinkSpeed="$($_.LinkSpeed)";MacAddress=$_.MacAddress}}}
$network=Q 'network' {Get-NetIPConfiguration|Where-Object{$_.NetAdapter.Status -eq 'Up'}|ForEach-Object{[pscustomobject]@{Name=$_.InterfaceAlias;IPv4=($_.IPv4Address.IPAddress -join ', ');IPv6=($_.IPv6Address.IPAddress -join ', ');Gateway=($_.IPv4DefaultGateway.NextHop -join ', ');DNS=($_.DNSServer.ServerAddresses -join ', ')}}}
$temperatures=Q 'temperatures' {Get-CimInstance MSAcpi_ThermalZoneTemperature -Namespace root/wmi|ForEach-Object{[pscustomobject]@{Name=$_.InstanceName;Celsius=[math]::Round(($_.CurrentTemperature/10)-273.15,1)}}}
$battery=Q 'battery' {Get-CimInstance Win32_Battery|ForEach-Object{$full=$null;$design=$null;try{$full=(Get-CimInstance -Namespace root/wmi BatteryFullChargedCapacity -ErrorAction Stop|Select-Object -First 1).FullChargedCapacity;$design=(Get-CimInstance -Namespace root/wmi BatteryStaticData -ErrorAction Stop|Select-Object -First 1).DesignedCapacity}catch{};[pscustomobject]@{Name=$_.Name;Charge=$_.EstimatedChargeRemaining;Status=$_.BatteryStatus;FullCapacity=$full;DesignCapacity=$design}}}
$monitors=Q 'monitors' {$p=@{};try{Get-CimInstance -Namespace root/wmi WmiMonitorBasicDisplayParams -ErrorAction Stop|ForEach-Object{$p[$_.InstanceName]=$_}}catch{};Get-CimInstance -Namespace root/wmi WmiMonitorID|ForEach-Object{$d=$p[$_.InstanceName];[pscustomobject]@{Name=(S $_.UserFriendlyName);Manufacturer=(S $_.ManufacturerName);SerialNumber=(S $_.SerialNumberID);Year=$_.YearOfManufacture;WidthCm=$d.MaxHorizontalImageSize;HeightCm=$d.MaxVerticalImageSize}}}
$audio=Q 'audio' {Get-CimInstance Win32_SoundDevice|Select-Object Name,Manufacturer,Status}
$tpm=Q 'tpm' {Get-CimInstance -Namespace root/cimv2/security/microsofttpm -ClassName Win32_Tpm|Select-Object IsEnabled_InitialValue,IsActivated_InitialValue,SpecVersion,ManufacturerVersion}
$pnp=Q 'pnp' {Get-CimInstance Win32_PnPEntity -Filter 'ConfigManagerErrorCode<>0'|Select-Object Name,PNPClass,ConfigManagerErrorCode}
$license=Q 'license' {Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL"|Select-Object Name,Description,LicenseStatus}

$json=[ordered]@{admin=$admin;machine=$machine;bios=$bios;secureboot=$secureboot;os=$os;cpu=$cpu;board=$board;ram=$ram;memoryarray=$memoryarray;gpu=$gpu;disks=$disks;volumes=$volumes;bitlocker=$bitlocker;adapters=$adapters;network=$network;temperatures=$temperatures;battery=$battery;monitors=$monitors;audio=$audio;tpm=$tpm;license=$license;pnp=$pnp;errors=$err;timings=$time;total_ms=$total.ElapsedMilliseconds}|ConvertTo-Json -Depth 6 -Compress
# Sortie en base64 : le JSON traverse intact n'importe quelle page de code console.
# Base64 output: the JSON passes intact through any console code page.
'ATLAS:'+[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($json))
