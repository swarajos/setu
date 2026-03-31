use gtk::prelude::*;
use gtk::{Application, CssProvider, gdk::Display};
use crate::ui::window::create_window;

pub fn run() {
    let app = Application::builder()
        .application_id("com.swaraj.setu")
        .build();

    app.connect_activate(|app| {
        // Load Global CSS (for custom fonts and custom styling)
        let provider = CssProvider::new();
        let css_path = "/home/thecaptaan/Documents/swaraj/setu/src/ui/style.css";
        provider.load_from_path(css_path);

        // Apply CSS to the whole application
        if let Some(display) = Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let window = create_window(app);
        window.present();
    });

    app.run();
}
