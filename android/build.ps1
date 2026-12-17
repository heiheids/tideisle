#requires -Version 7.2
<##
  从项目根目录运行：pwsh -File android/build.ps1 -Arm64 <lib.so> -X86_64 <lib.so> -Out <game.apk>
  只校验 Java、DEX 和资源：pwsh -File android/build.ps1 -CheckShell
  不使用 Gradle、不下载依赖。密钥是本机开发用途，绝不能用于正式商店发布。
##>
[CmdletBinding()]
param(
    [string]$Arm64,
    [string]$X86_64,
    [string]$Out = "$PSScriptRoot/build/tideisle.apk",
    [string]$Sdk = 'E:/TideAndroid/sdk',
    [string]$Version,
    [int]$VersionCode,
    [switch]$CheckShell
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
function Invoke-Tool([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool returned $LASTEXITCODE" }
}
function Require-File([string]$Name) {
    if (!(Test-Path -LiteralPath $Name -PathType Leaf)) { throw "File not found: $Name" }
    return (Resolve-Path -LiteralPath $Name).Path
}
function Test-Library([string]$So, [int]$Machine) {
    # ELF64，小端，ET_DYN；防止把两个输出目录传反。
    $header = [byte[]]::new(20)
    $inputFile = [IO.File]::OpenRead($So)
    try { $n = $inputFile.Read($header, 0, $header.Length) } finally { $inputFile.Dispose() }
    if ($n -ne 20 -or [BitConverter]::ToUInt32($header, 0) -ne 0x464c457f -or $header[4] -ne 2 -or
        $header[5] -ne 1 -or [BitConverter]::ToUInt16($header, 16) -ne 3 -or [BitConverter]::ToUInt16($header, 18) -ne $Machine) {
        throw "Invalid ELF or wrong Android ABI: $So"
    }
    # Rust 的 cdylib 需要保留全部 Java_* 导出。发现漏符号时不要产出启动即崩溃的 APK。
    $symbols = Invoke-Tool $nm @('-D','--defined-only','-j',$So)
    foreach ($symbol in $required) {
        if ($symbols -cnotcontains $symbol) { throw "Missing export $symbol in $So" }
    }
}
function Sign-Local([string]$Source, [string]$Destination) {
    # 签名文件和 DPAPI 加密口令只保留在 E:/TideAndroid，供同一 Windows 用户覆盖安装。
    $keystore = 'E:/TideAndroid/tideisle-local.p12'
    $protected = 'E:/TideAndroid/tideisle-local.dpapi'
    if ((Test-Path -LiteralPath $keystore) -and !(Test-Path -LiteralPath $protected)) {
        throw 'Existing local key lacks its protected password; refusing to overwrite.'
    }
    if (!(Test-Path -LiteralPath $protected)) {
        $token = [Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
        ConvertTo-SecureString $token -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -LiteralPath $protected -NoNewline
    }
    $password = Get-Content -Raw -LiteralPath $protected | ConvertTo-SecureString
    try {
        $env:TIDE_LOCAL_SIGN = [Net.NetworkCredential]::new('', $password).Password
        if (!(Test-Path -LiteralPath $keystore)) {
            Invoke-Tool keytool @('-genkeypair','-storetype','PKCS12','-keystore',$keystore,'-alias','tide-local',
                '-storepass:env','TIDE_LOCAL_SIGN','-keyalg','RSA','-keysize','3072','-validity','3650',
                '-dname','CN=TideIsle Local Development','-noprompt')
        }
        Invoke-Tool java @('-jar',$signer,'sign','--ks',$keystore,'--ks-key-alias','tide-local',
            '--ks-pass','env:TIDE_LOCAL_SIGN','--v4-signing-enabled','false','--out',$Destination,$Source)
    } finally { $env:TIDE_LOCAL_SIGN = $null; $password.Dispose() }
    Invoke-Tool java @('-jar',$signer,'verify','--verbose','--print-certs',$Destination)
}
if (!$CheckShell -and !$Arm64 -and !$X86_64) { throw 'Specify -Arm64, -X86_64 or -CheckShell' }
if (!$Version) {
    $manifest = Get-Content -Raw -LiteralPath "$PSScriptRoot/../Cargo.toml"
    if ($manifest -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Missing Cargo package version' }
    $Version = $Matches[1]
}
if (!$VersionCode) {
    $v = [version]$Version
    $VersionCode = $v.Major * 1000000 + $v.Minor * 1000 + $v.Build
}
if ($VersionCode -le 0) { throw 'Invalid APK version code' }
$tools = "$Sdk/build-tools/35.0.0"
$android = Require-File "$Sdk/platforms/android-35/android.jar"
$aapt = Require-File "$tools/aapt2.exe"
$d8 = Require-File "$tools/lib/d8.jar"
$libs = [ordered]@{}
if (!$CheckShell) {
    $destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
    if ([IO.Path]::GetExtension($destination) -ine '.apk') { throw 'Expected an .apk output path' }
    $align = Require-File "$tools/zipalign.exe"
    $signer = Require-File "$tools/lib/apksigner.jar"
    $nm = Require-File "$Sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-nm.exe"
    $required = @('JNI_OnLoad','quad_main')
    $bindings = Get-Content -Raw -LiteralPath "$PSScriptRoot/java/quad_native/QuadNative.java"
    foreach ($m in [regex]::Matches($bindings, 'native void (\w+)\(')) {
        $required += 'Java_quad_1native_QuadNative_' + $m.Groups[1].Value
    }
    if ($Arm64) { $libs['arm64-v8a'] = Require-File $Arm64; Test-Library $libs['arm64-v8a'] 183 }
    if ($X86_64) { $libs['x86_64'] = Require-File $X86_64; Test-Library $libs['x86_64'] 62 }
}
# 每次独立构建目录，避免单架构包混入上次生成的 DEX 或其他 ABI。
$work = Join-Path $PSScriptRoot ('build/' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path "$work/classes", "$work/dex" -Force
Push-Location $PSScriptRoot
try {
    $sources = @(Get-ChildItem java -Recurse -Filter '*.java' -File | ForEach-Object FullName)
    # javac 需要 LambdaMetafactory；部分 SDK 仅在单独的 stubs 中提供。
    $boot = $android
    if (Test-Path -LiteralPath "$tools/core-lambda-stubs.jar") { $boot += ";$tools/core-lambda-stubs.jar" }
    Invoke-Tool javac (@('-encoding','UTF-8','-source','8','-target','8','-Xlint:-options','-bootclasspath',$boot,'-d',"$work/classes") + $sources)
    Invoke-Tool jar @('cf',"$work/shell.jar",'-C',"$work/classes",'.')
    Invoke-Tool java @('-cp',$d8,'com.android.tools.r8.D8','--release','--min-api','24','--lib',$android,'--output',"$work/dex","$work/shell.jar")
    Invoke-Tool $aapt @('compile','--dir','res','-o',"$work/resources.zip")
    $raw = "$work/base.apk"
    Invoke-Tool $aapt @('link','-o',$raw,'-I',$android,'--manifest','AndroidManifest.xml',
        '--version-name',$Version,'--version-code',$VersionCode,"$work/resources.zip")
    if ($CheckShell) { Write-Host "Shell/DEX/resources OK: $work"; return }
    $zip = [IO.Compression.ZipFile]::Open($raw, [IO.Compression.ZipArchiveMode]::Update)
    try {
        $store = [IO.Compression.CompressionLevel]::NoCompression
        $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$work/dex/classes.dex",'classes.dex',$store)
        foreach ($abi in $libs.Keys) {
            $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$libs[$abi],"lib/$abi/libtideisle.so",$store)
        }
    } finally { $zip.Dispose() }
    $aligned = "$work/aligned.apk"
    $signed = "$work/signed.apk"
    Invoke-Tool $align @('-P','16','4',$raw,$aligned)
    Sign-Local $aligned $signed
    Invoke-Tool $align @('-c','-P','16','4',$signed)
    $info = Invoke-Tool $aapt @('dump','badging',$signed)
    $info | Where-Object { $_ -match '^(package:|launchable-activity:|sdkVersion:|targetSdkVersion:|native-code:)' }
    foreach ($abi in $libs.Keys) {
        if (!($info -match "^native-code:.*'$abi'")) { throw "Missing ABI $abi" }
    }
    $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination))
    Copy-Item -LiteralPath $signed -Destination $destination -Force
    Get-FileHash -LiteralPath $destination | Format-List
} finally { Pop-Location }
