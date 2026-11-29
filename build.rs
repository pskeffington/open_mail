use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=native/open_mail_gtk4.c");
    println!("cargo:rerun-if-changed=native/open_mail_gtk4.h");

    if env::var_os("CARGO_FEATURE_DESKTOP").is_none() {
        return;
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let cflags = output("pkg-config", &["--cflags", "gtk4"]);
    let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    cc.args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-fPIC", "-c"])
        .args(split_flags(&cflags))
        .arg("native/open_mail_gtk4.c")
        .arg("-o")
        .arg(out_dir.join("open_mail_gtk4.o"));
    run(cc, "C compiler for the GTK4 shim");

    let mut ar = Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()));
    ar.arg("crus")
        .arg(out_dir.join("libopen_mail_gtk4_shim.a"))
        .arg(out_dir.join("open_mail_gtk4.o"));
    run(ar, "archiver for the GTK4 shim");

    println!("cargo:rustc-link-search=native={}", out_dir.display());

    let libs = output("pkg-config", &["--libs", "gtk4"]);
    for required in ["-lgtk-4", "-lgio-2.0", "-lgobject-2.0"] {
        if !split_flags(&libs).contains(&required) {
            panic!("pkg-config gtk4 did not report required link flag {required}");
        }
    }
}

fn output(program: &str, args: &[&str]) -> String {
    let result = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("could not run {program}: {error}"));
    if !result.status.success() {
        panic!(
            "{program} {args:?} failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    String::from_utf8(result.stdout).expect("pkg-config outputs UTF-8 flags")
}

fn split_flags(flags: &str) -> Vec<&str> {
    flags.split_whitespace().collect()
}

fn run(mut command: Command, purpose: &str) {
    let status = command
        .status()
        .unwrap_or_else(|error| panic!("could not run {purpose}: {error}"));
    if !status.success() {
        panic!("{purpose} failed with {status}");
    }
}
