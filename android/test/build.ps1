#requires -Version 7.2
param([string]$Sdk = 'E:/TideAndroid/sdk')
$ErrorActionPreference = 'Stop'
function Run([string]$Tool, [string[]]$Options) {
    & $Tool @Options
    if ($LASTEXITCODE) { throw "Failed: $Tool ($LASTEXITCODE)" }
}
$tools = "$Sdk/build-tools/35.0.0"
$android = "$Sdk/platforms/android-35/android.jar"
$work = Join-Path $PSScriptRoot ('build/' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Force -Path "$work/classes", "$work/dex"
Run javac @('-encoding','UTF-8','-source','8','-target','8','-Xlint:-options','-bootclasspath',$android,'-d',"$work/classes","$PSScriptRoot/TwoFingers.java")
Run jar @('cf',"$work/test.jar",'-C',"$work/classes",'.')
Run java @('-cp',"$tools/lib/d8.jar",'com.android.tools.r8.D8','--release','--min-api','24','--lib',$android,'--output',"$work/dex","$work/test.jar")
Run "$tools/aapt2.exe" @('link','-I',$android,'--manifest',"$PSScriptRoot/AndroidManifest.xml",'-o',"$work/test.apk")
$zip = [IO.Compression.ZipFile]::Open("$work/test.apk", 'Update')
try {
    $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$work/dex/classes.dex",'classes.dex',[IO.Compression.CompressionLevel]::NoCompression)
} finally { $zip.Dispose() }
Run "$tools/zipalign.exe" @('4',"$work/test.apk","$work/aligned.apk")
# 仅复用已经存在的本机开发签名；不创建密钥，不访问设备。
$pass = Get-Content -Raw -LiteralPath 'E:/TideAndroid/tideisle-local.dpapi' | ConvertTo-SecureString
try {
    $env:TIDE_TEST_PASS = [Net.NetworkCredential]::new('', $pass).Password
    Run java @('-jar',"$tools/lib/apksigner.jar",'sign','--ks','E:/TideAndroid/tideisle-local.p12','--ks-key-alias','tide-local',
        '--ks-pass','env:TIDE_TEST_PASS','--v4-signing-enabled','false','--out',"$work/signed.apk","$work/aligned.apk")
} finally { $env:TIDE_TEST_PASS = $null; $pass.Dispose() }
Run java @('-jar',"$tools/lib/apksigner.jar",'verify','--verbose',"$work/signed.apk")
Run "$tools/zipalign.exe" @('-c','4',"$work/signed.apk")
Run "$tools/aapt2.exe" @('dump','xmltree',"$work/signed.apk",'--file','AndroidManifest.xml')
Copy-Item -LiteralPath "$work/signed.apk" -Destination "$PSScriptRoot/TwoFingers.apk" -Force
Get-FileHash -LiteralPath "$PSScriptRoot/TwoFingers.apk" | Format-List
