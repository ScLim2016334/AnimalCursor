#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(any(windows, test))]
#[path = "../../windows/scale.rs"]
mod scale;

#[cfg(windows)]
#[path = "../../windows/host.rs"]
mod host;

#[cfg(windows)]
fn main() {
    let smoke = std::env::args_os().any(|a| a == "--smoke-test");
    if let Err(error) = host::run(smoke) {
        if !smoke {
            host::alert(&error);
        }
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This desktop host requires Windows. See native/windows/README.md.");
    std::process::exit(1);
}
