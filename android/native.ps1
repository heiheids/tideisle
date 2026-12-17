# 编译 Android 动态库，不改用户的全局 Cargo 配置。从项目根目录运行。
param([string[]]$Targets=@('x86_64','aarch64'),[string]$Sdk='E:/TideAndroid/sdk')
$ErrorActionPreference='Stop'
foreach ($arch in $Targets) {
    if ($arch -notin @('aarch64','x86_64')) {throw 'Unsupported ABI'}
    $triple="$arch-linux-android"
    $bin="$Sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/windows-x86_64/bin"
    $key='CARGO_TARGET_'+$triple.ToUpper().Replace('-','_')+'_LINKER'
    Set-Item "env:$key" (Resolve-Path "$bin/${triple}24-clang.cmd").Path
    cargo rustc --release --locked --lib --target $triple -- -C link-arg=-Wl,-z,max-page-size=16384
    if($LASTEXITCODE){throw "Build failed: $arch"}
}
