use gtk::prelude::*;
use gtk::{ApplicationWindow, Box, Orientation, Paned, Button, Revealer, RevealerTransitionType};
use webkit6::prelude::*;
use crate::browser::webview::create_webview;
use crate::ui::sidebar::create_sidebar;

pub fn create_window(app: &gtk::Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Setu Browser")
        .default_width(1200)
        .default_height(800)
        .build();

    // Resizable layout split
    let paned = Paned::builder()
        .orientation(Orientation::Horizontal)
        .wide_handle(true)
        .build();
    paned.set_position(250);

    let sidebar = create_sidebar();
    let webview = create_webview();
    
    // Smooth Transitions
    let revealer = Revealer::builder()
        .transition_type(RevealerTransitionType::SlideRight)
        .transition_duration(250)
        .reveal_child(true)
        .build();
    revealer.set_child(Some(&sidebar.container));

    // Right Column: Main View
    let main_view = Box::new(Orientation::Vertical, 0);
    main_view.set_hexpand(true);
    main_view.set_vexpand(true);
    
    let expand_btn = Button::builder()
        .label("»")
        .halign(gtk::Align::Start)
        .margin_start(5)
        .margin_top(5)
        .visible(false)
        .build();
    main_view.append(&expand_btn);

    webview.set_vexpand(true);
    webview.set_hexpand(true);
    main_view.append(&webview);

    paned.set_start_child(Some(&revealer));
    paned.set_end_child(Some(&main_view));

    // --- Navigation Logic ---

    // 1. Sidebar Address bar -> Web Navigation
    let webview_clone = webview.clone();
    sidebar.address_bar.connect_activate(move |entry| {
        let mut url = entry.text().to_string();
        if !url.contains("://") && !url.is_empty() {
            url = format!("https://{}", url);
        }
        if !url.is_empty() {
            webview_clone.load_uri(&url);
        }
    });

    // 2. Browser -> Sidebar Address bar Sync
    let address_bar_clone = sidebar.address_bar.clone();
    webview.connect_load_changed(move |webview, event| {
        if event == webkit6::LoadEvent::Finished {
            if let Some(uri) = webview.uri() {
                address_bar_clone.set_text(&uri);
            }
        }
    });

    // 3. Back, Forward, and Reload Buttons
    let webview_clone_back = webview.clone();
    sidebar.back_btn.connect_clicked(move |_| {
        webview_clone_back.go_back();
    });

    let webview_clone_forward = webview.clone();
    sidebar.forward_btn.connect_clicked(move |_| {
        webview_clone_forward.go_forward();
    });

    let webview_clone_reload = webview.clone();
    sidebar.reload_btn.connect_clicked(move |_| {
        webview_clone_reload.reload();
    });

    // 4. Update Button Sensitivity based on browser history
    let back_btn_clone = sidebar.back_btn.clone();
    let forward_btn_clone = sidebar.forward_btn.clone();
    webview.connect_load_changed(move |webview, _event| {
        back_btn_clone.set_sensitive(webview.can_go_back());
        forward_btn_clone.set_sensitive(webview.can_go_forward());
    });

    // 5. Interactive Mock Tabs
    let webview_tab = webview.clone();
    sidebar.tab_list.connect_row_activated(move |_lb, row| {
        if let Some(child) = row.child() {
            let url = child.widget_name();
            if !url.is_empty() {
                webview_tab.load_uri(&url);
            }
        }
    });

    // --- Sidebar UI Logic ---
    let revealer_clone = revealer.clone();
    sidebar.collapse_btn.connect_clicked(move |_| {
        revealer_clone.set_reveal_child(false);
    });

    let expand_btn_clone = expand_btn.clone();
    revealer.connect_child_revealed_notify(move |rev| {
        if !rev.reveals_child() && !rev.is_child_revealed() {
            rev.set_visible(false);
            expand_btn_clone.set_visible(true);
        }
    });

    let revealer_clone_2 = revealer.clone();
    let expand_btn_clone_2 = expand_btn.clone();
    expand_btn.connect_clicked(move |_| {
        revealer_clone_2.set_visible(true);
        revealer_clone_2.set_reveal_child(true);
        expand_btn_clone_2.set_visible(false);
    });

    window.set_child(Some(&paned));
    window
}
