use crate::patterns::factory::dialog::{
    gui::Dialog, html_gui::HtmlDialog, windows_gui::WindowsDialog,
};

pub fn initialize() -> &'static dyn Dialog {
    if cfg!(windows) {
        println!("-- Windows detected, creating Windows GUI --");
        &WindowsDialog
    } else {
        println!("-- No OS detected, creating the HTML GUI --");
        &HtmlDialog
    }
}
