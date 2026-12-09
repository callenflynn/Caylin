mod config;
mod hyprland;
mod ui;

use gtk4::prelude::*;
use gtk4::Application;

const APP_ID: &str = "dev.caylin.Shell";

fn main() {
    let config = config::load();
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| ui::build(app, config.clone()));
    app.run();
}
