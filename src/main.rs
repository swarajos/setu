mod app;
mod ui;
mod browser;

fn main() {
    // Disable WebKit sandbox to avoid "bwrap: Permission denied" error in some environments
    // unsafe: set_var is unsafe in recent Rust versions due to thread safety concerns. 
    // It is safe here at the start of main before other threads are spawned.
    unsafe {
        std::env::set_var("WEBKIT_FORCE_SANDBOX", "0");
        std::env::set_var("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS", "1");
    }
    
    app::run();
}
