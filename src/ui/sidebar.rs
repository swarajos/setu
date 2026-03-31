use gtk::prelude::*;
use gtk::{Box, Orientation, Entry, ListBox, Label, Button, Separator};

pub struct Sidebar {
    pub container: Box,
    pub address_bar: Entry,
    pub collapse_btn: Button,
    pub back_btn: Button,
    pub forward_btn: Button,
    pub reload_btn: Button,
    pub tab_list: ListBox,
}

pub fn create_sidebar() -> Sidebar {
    let container = Box::builder()
        .orientation(Orientation::Vertical)
        .width_request(220)
        .spacing(12)
        .margin_start(12)
        .margin_end(12)
        .margin_top(15)
        .margin_bottom(15)
        .build();

    container.add_css_class("sidebar-container");

    // 1. Address Bar
    let address_entry = Entry::builder()
        .placeholder_text("Search or enter URL")
        .hexpand(true)
        .build();
    address_entry.set_text("https://www.google.com");

    // 2. Navigation Row
    let nav_row = Box::new(Orientation::Horizontal, 8);
    let back_btn = Button::builder().label("←").sensitive(false).build();
    let forward_btn = Button::builder().label("→").sensitive(false).build();
    let reload_btn = Button::builder().label("↻").build();
    let collapse_btn = Button::builder().label("«").build();
    
    nav_row.append(&back_btn);
    nav_row.append(&forward_btn);
    nav_row.append(&reload_btn);
    
    let spacer = Box::new(Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    nav_row.append(&spacer);
    nav_row.append(&collapse_btn);

    // 3. Tab List Header
    let section_label = Label::builder()
        .label("PERSONAL")
        .halign(gtk::Align::Start)
        .build();

    // 4. Tab List
    let tab_list = ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .build();
    
    add_mock_tab(&tab_list, "🎵 Spotify", "https://open.spotify.com");
    add_mock_tab(&tab_list, "📂 Travel Docs", "https://docs.google.com");
    add_mock_tab(&tab_list, "🏠 MMMHome", "https://www.mmmhome.io");

    // 5. New Tab Button
    let new_tab_btn = Button::builder()
        .label("+ New Tab")
        .halign(gtk::Align::Start)
        .build();

    // 6. Assembly
    container.append(&address_entry);
    container.append(&nav_row);
    container.append(&Separator::new(Orientation::Horizontal));
    container.append(&section_label);
    container.append(&tab_list);
    container.append(&new_tab_btn);

    Sidebar {
        container,
        address_bar: address_entry,
        collapse_btn,
        back_btn,
        forward_btn,
        reload_btn,
        tab_list,
    }
}

fn add_mock_tab(list_box: &ListBox, name: &str, url: &str) {
    let row = Box::new(Orientation::Horizontal, 10);
    row.set_margin_top(8);
    row.set_margin_bottom(8);
    row.set_margin_start(5);
    
    let label = Label::new(Some(name));
    row.append(&label);
    
    // Store URL in a way we can retrieve it. Since ListBoxRow can hold widgets, 
    // we'll just name it internally or use a custom container.
    // For now, we'll just use the text as a key in window.rs if needed, or better, 
    // set a property.
    row.set_widget_name(url);

    list_box.append(&row);
}
