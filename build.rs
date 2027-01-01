use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-changed=resources/app.rc");
    println!("cargo:rerun-if-changed=ui");

    slint_build::compile("ui/app.slint").unwrap();

    let env_path = Path::new(".env");
    if let Ok(content) = fs::read_to_string(env_path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((key, val)) = trimmed.split_once('=') {
                let k = key.trim();
                let v = val.trim().trim_matches('"').trim_matches('\'');
                if k == "TURSO_DATABASE_URL"
                    || k == "TURSO_AUTH_TOKEN"
                    || k == "BOARDMARK_SECRET_SALT"
                    || k == "BOARDMARK_CATBOX_USERHASH"
                {
                    println!("cargo:rustc-env={}={}", k, v);
                }
            }
        }
    }

    if cfg!(target_os = "windows") {
        let out_dir_str = std::env::var("OUT_DIR").unwrap_or_else(|_| "target/release".to_string());
        let out_dir = Path::new(&out_dir_str);
        let res_out = out_dir.join("app.res");
        let rc_src = Path::new("resources/app.rc");

        let rc_exe = find_rc_exe();

        if let Some(rc) = rc_exe {
            let status = Command::new(&rc)
                .arg(format!("/fo{}", res_out.display()))
                .arg(rc_src)
                .status();

            if let Ok(s) = status {
                if s.success() {
                    println!("cargo:rustc-link-arg={}", res_out.display());
                }
            }
        }
    }
}

fn find_rc_exe() -> Option<String> {
    let candidates = [
        r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe",
        r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x86\rc.exe",
        r"C:\Program Files (x86)\Windows Kits\10\bin\arm64\rc.exe",
    ];
    for c in &candidates {
        if Path::new(c).exists() {
            return Some(c.to_string());
        }
    }
    None
}
