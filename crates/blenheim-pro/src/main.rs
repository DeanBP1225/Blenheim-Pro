#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let code = blenheim_core::app::run();
    if code != 0 {
        std::process::exit(code);
    }
}
