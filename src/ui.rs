use crate::config::Config;
use crate::hyprland;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box as GtkBox, Label, Orientation};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use std::fmt::Write;
use std::time::Duration;

pub fn build(app: &Application, config: Config) {
    let Some(display) = gtk4::gdk::Display::default() else {
        eprintln!("Caylin: no Wayland display is available");
        return;
    };
    let monitors = display.monitors();

    for index in 0..monitors.n_items() {
        let Some(monitor) = monitors
            .item(index)
            .and_then(|object| object.downcast::<gtk4::gdk::Monitor>().ok())
        else {
            continue;
        };
        build_monitor_window(app, &config, &monitor);
    }
}

fn build_monitor_window(app: &Application, config: &Config, monitor: &gtk4::gdk::Monitor) {
    let window = ApplicationWindow::builder().application(app).build();
    window.set_decorated(false);
    window.set_resizable(false);
    window.set_hide_on_close(false);
    window.add_css_class("caylin-window");

    window.init_layer_shell();
    window.set_layer(Layer::Top);
    window.set_namespace(Some("caylin"));
    window.set_monitor(Some(monitor));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, false);
    window.set_anchor(Edge::Right, false);
    window.set_anchor(Edge::Bottom, false);
    window.set_margin(Edge::Top, config.top_margin);
    if config.reserve_space {
        // Hyprland applies gaps_out to windows after the exclusive zone. By
        // subtracting it here, the notch does not get a second large gap.
        let notch_bottom = config.height + config.top_margin;
        let reserved = (notch_bottom - hyprland::outer_gap() + config.safe_gap).max(0);
        window.set_exclusive_zone(reserved);
    }
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::None);

    let notch = GtkBox::new(Orientation::Horizontal, 0);
    notch.set_widget_name("notch");
    notch.set_size_request(config.width, config.height);
    notch.set_halign(gtk4::Align::Center);
    notch.set_valign(gtk4::Align::Start);

    let label = Label::new(Some(&hyprland::notch_text()));
    label.set_widget_name("notch-label");
    label.set_margin_start(18);
    label.set_margin_end(18);
    notch.append(&label);
    window.set_child(Some(&notch));

    let mut css = String::new();
    let _ = write!(
        css,
        "window.caylin-window, .caylin-window {{ background-color: transparent; background-image: none; box-shadow: none; }} #notch {{ background-color: {}; background-image: none; border: 1px solid {}; border-top-width: 0; border-radius: 0 0 {}px {}px; }} #notch-label {{ color: {}; font: {} {}px sans-serif; }}",
        config.background,
        config.border,
        config.height / 2,
        config.height / 2,
        config.foreground,
        config.font_weight,
        config.font_size
    );
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(&css);
    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::RootExt::display(&window),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let interval = Duration::from_millis(config.poll_ms.max(250));
    let label_for_timer = label.clone();
    gtk4::glib::timeout_add_local(interval, move || {
        label_for_timer.set_text(&hyprland::notch_text());
        gtk4::glib::ControlFlow::Continue
    });

    window.present();
}
