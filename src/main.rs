use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box as GtkBox, Label, Orientation};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

const APP_ID: &str = "dev.caylin.Shell";

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Status {
    text: String,
}

fn socket_path() -> PathBuf {
    let runtime = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime).join("caylin.sock")
}

fn read_status() -> Status {
    let path = socket_path().with_extension("status.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or(Status {
            text: "Caylin".to_string(),
        })
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder().application(app).build();
    window.set_decorated(false);
    window.set_resizable(false);
    window.add_css_class("caylin-window");

    // The window is a true layer-shell surface: it stays above normal windows,
    // anchors to the top edge, and is centered without reserving screen space.
    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.set_namespace(Some("caylin"));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, false);
    window.set_anchor(Edge::Right, false);
    window.set_anchor(Edge::Bottom, false);
    window.set_margin(Edge::Top, 8);
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);

    let pill = GtkBox::new(Orientation::Horizontal, 0);
    pill.set_widget_name("notch");
    pill.set_size_request(180, 34);
    pill.set_halign(gtk4::Align::Center);
    pill.set_valign(gtk4::Align::Start);

    let label = Label::new(Some("Caylin"));
    label.set_widget_name("notch-label");
    pill.append(&label);
    window.set_child(Some(&pill));

    let css = gtk4::CssProvider::new();
    css.load_from_data(
        "#notch { background: #090909; border: 1px solid #242424; border-radius: 18px; padding: 0 18px; } #notch-label { color: #eeeeee; font: 600 13px sans-serif; }",
    );
    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::RootExt::display(&window),
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let label_for_timer = label.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(750), move || {
        let next = read_status();
        label_for_timer.set_text(&next.text);
        gtk4::glib::ControlFlow::Continue
    });

    window.present();
}
