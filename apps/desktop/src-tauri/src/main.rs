// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // WebKitGTK's DMA-BUF renderer leaves parts of the window unpainted on some graphics drivers
    // (NVIDIA especially): a dialog opens with only some of the window's tiles redrawn, the rest
    // showing what was there before. Drawing through shared memory instead avoids it, at no cost
    // that matters here (the card is drawn by the core, not by the GPU). Set the variable to 0 to
    // try the DMA-BUF renderer anyway. Done before any thread starts, as setting it must be.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    cardsmith_lib::run()
}
