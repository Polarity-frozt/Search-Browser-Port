#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> wry::Result<()> {
    search_rs::run()
}
