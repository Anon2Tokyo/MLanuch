#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calc;
mod index;
mod model;
mod search;

#[cfg(windows)]
mod win_exec;
#[cfg(windows)]
mod win_ui;

fn main() {
    #[cfg(windows)]
    win_ui::run();

    #[cfg(not(windows))]
    {
        eprintln!("MLanuch is a Windows-native launcher.");
    }
}
