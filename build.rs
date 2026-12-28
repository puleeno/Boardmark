use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=.env");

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
                if k == "TURSO_DATABASE_URL" || k == "TURSO_AUTH_TOKEN" {
                    println!("cargo:rustc-env={}={}", k, v);
                }
            }
        }
    }
}
