use std::{env, path::PathBuf, process::Command};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for size in [16, 32, 64] {
        println!("cargo:rerun-if-changed=assets/icon/{size}.rgba");
        std::fs::copy(
            format!("assets/icon/{size}.rgba"),
            out.join(format!("icon-{size}.rgba")),
        )
        .unwrap();
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/icon/tide.ico");
    println!("cargo:rerun-if-env-changed=RC");
    std::fs::copy("assets/icon/tide.ico", out.join("tide.ico")).unwrap();
    std::fs::write(out.join("icon.rc"), "1 ICON \"tide.ico\"\r\n").unwrap();
    let rc = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            let bin = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
            std::fs::read_dir(bin)
                .ok()?
                .flatten()
                .map(|e| e.path().join("x64/rc.exe"))
                .filter(|p| p.is_file())
                .max()
        })
        .unwrap_or_else(|| "rc.exe".into());
    assert!(
        Command::new(rc)
            .current_dir(&out)
            .args(["/nologo", "/foicon.res", "icon.rc"])
            .status()
            .unwrap()
            .success()
    );
    println!(
        "cargo:rustc-link-arg-bin=tideisle={}",
        out.join("icon.res").display()
    );
}
