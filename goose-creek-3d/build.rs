use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn run_git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn main() {
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs");
    println!("cargo:rerun-if-changed=design");

    let branch = {
        let b = run_git(&["rev-parse", "--abbrev-ref", "HEAD"]);
        if b.is_empty() { "main".to_string() } else { b }
    };

    // Format: hash|short|author|date|subject
    let log_raw = run_git(&[
        "log",
        "-n",
        "25",
        "--pretty=format:%H|%h|%an|%cs|%s",
    ]);

    let mut entries = Vec::new();
    for line in log_raw.lines() {
        let parts: Vec<&str> = line.splitn(5, '|').collect();
        if parts.len() == 5 {
            entries.push(format!(
                "GitLogEntry {{ hash: {:?}, short_hash: {:?}, author: {:?}, date: {:?}, message: {:?} }}",
                parts[0], parts[1], parts[2], parts[3], parts[4]
            ));
        }
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    let dest = Path::new(&out_dir).join("git_meta.rs");
    let code = format!(
        "pub const REPO_BRANCH: &str = {:?};\n\
         #[derive(Clone, Debug, PartialEq)]\n\
         pub struct GitLogEntry {{\n\
             pub hash: &'static str,\n\
             pub short_hash: &'static str,\n\
             pub author: &'static str,\n\
             pub date: &'static str,\n\
             pub message: &'static str,\n\
         }}\n\
         pub const REPO_GIT_LOG: &[GitLogEntry] = &[\n{}\n];\n",
        branch,
        entries.join(",\n")
    );
    fs::write(dest, code).unwrap();
}
