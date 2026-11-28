// Release derlemede ayrıca konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    indirici::app::run();
}
