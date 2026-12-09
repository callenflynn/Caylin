mod cli;
mod config;
mod hyprland;
mod installer;
mod ui;

use gtk4::prelude::*;
use gtk4::Application;
use std::env;

const APP_ID: &str = "dev.caylin.Shell";

fn main() {
    if cli::run() {
        return;
    }
    installer::ensure_hyprland_lua();
    let config = config::load();
    if env::var_os("GSK_RENDERER").is_none() {
        env::set_var("GSK_RENDERER", &config.renderer);
    }
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| ui::build(app, config.clone()));
    app.run();
}
