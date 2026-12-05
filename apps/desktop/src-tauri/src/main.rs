// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Settings › Safe drawing, which has to be decided before the window is made.
    cardsmith_lib::safe_drawing();
    cardsmith_lib::run()
}
