// Headless UI test for the Settings window: simulated clicks, no
// window, same widget code as the app (theme_settings_content in
// main.rs). The old Theme-menu popup no longer exists in the bar: the
// preferences are now ONE egui::Window (2.3.0).
// How-to, click simulation and the popup root-cause history:
// agent/settings-design.md.

use std::collections::HashMap;
use std::sync::{Mutex, Once};

use egui::{Color32, Event, Modifiers, PointerButton, Rect};

use crate::{Theme, theme_settings_content};

// egui and eframe report problems through the `log` crate, and without
// a logger installed those messages silently vanish. This tiny logger
// captures them, so the test can assert that the whole simulated flow
// produces no warnings (the real app printed two of them in console).
static CAPTURED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static INSTALL: Once = Once::new();

struct CapturingLogger;

impl log::Log for CapturingLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // capture warnings and errors, ignore the noisy info/debug
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            CAPTURED
                .lock()
                .unwrap()
                .push(format!("{}: {}", record.level(), record.args()));
        }
    }

    fn flush(&self) {}
}

fn install_logger() {
    INSTALL.call_once(|| {
        let _ = log::set_boxed_logger(Box::new(CapturingLogger));
        log::set_max_level(log::LevelFilter::Warn);
    });
}

/// Take everything captured so far, leaving the buffer empty.
fn drain_warnings() -> Vec<String> {
    std::mem::take(&mut CAPTURED.lock().unwrap())
}

/// One headless frame: builds the menu bar (with the Settings button)
/// and, when open, the Settings window exactly like the app does;
/// captures where the widgets ended up on screen.
#[allow(clippy::too_many_arguments)] // a test harness: clarity beats a struct
fn show(
    ctx: &egui::Context,
    events: Vec<Event>,
    theme: &mut Theme,
    custom_bg: &mut Color32,
    strings: &HashMap<&'static str, &'static str>,
    settings_button: &mut Option<Rect>,
    settings_open: &mut bool,
    layout: &mut crate::ThemeSettingsLayout,
) {
    let input = egui::RawInput {
        // a virtual 600x400 window: popup positions depend on this
        screen_rect: Some(Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(600.0, 400.0),
        )),
        events,
        ..Default::default()
    };
    // the output must not be dropped raw: egui panics if the
    // per-frame texture deltas are never applied (the headless test
    // is not a renderer, so we tell egui to forget them on purpose,
    // same as egui's own integration tests do)
    let output = ctx.run_ui(input, |ui| {
        // reset first: when the window is closed its content is not
        // built at all, and last frame's rects must not leak into the
        // assertions (stale data would lie)
        *layout = crate::ThemeSettingsLayout::EMPTY;
        egui::Panel::top("menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let response = ui.button("Settings");
                *settings_button = Some(response.rect);
                if response.clicked() {
                    *settings_open = true;
                }
            });
        });
        if *settings_open {
            egui::Window::new("Settings")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    *layout = theme_settings_content(ui, theme, custom_bg, strings);
                });
        }
    });
    output.drop_without_applying_deltas();
}

/// A full click on a widget: move the pointer there, press in one
/// frame, release in the next (egui counts a click when press and
/// release land on the same widget).
fn click_frames(button: Rect) -> [Vec<Event>; 2] {
    let center = button.center();
    [
        vec![
            Event::PointerMoved(center),
            Event::PointerButton {
                pos: center,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        vec![Event::PointerButton {
            pos: center,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    ]
}

#[test]
fn clicking_custom_keeps_settings_open_and_shows_picker() {
    install_logger();
    let ctx = egui::Context::default();
    let mut theme = Theme::System;
    let mut custom_bg = Color32::from_rgb(0x20, 0x22, 0x2B);
    let strings: HashMap<&'static str, &'static str> = HashMap::new(); // English keys
    let mut settings_button = None;
    let mut settings_open = false;
    let mut layout = crate::ThemeSettingsLayout::EMPTY;

    // 1. idle frame: the bar draws itself, we learn where the Settings
    //    button is (nothing is hard-coded)
    show(
        &ctx,
        vec![],
        &mut theme,
        &mut custom_bg,
        &strings,
        &mut settings_button,
        &mut settings_open,
        &mut layout,
    );
    let button = settings_button.expect("the Settings button must be laid out");

    // 2. click the button: the window opens
    let [press, release] = click_frames(button);
    for events in [press, release] {
        show(
            &ctx,
            events,
            &mut theme,
            &mut custom_bg,
            &strings,
            &mut settings_button,
            &mut settings_open,
            &mut layout,
        );
    }
    assert!(settings_open, "clicking Settings must open the window");

    // 3. window open: the Custom radio is laid out, the picker row is
    //    not there yet (theme is still System)
    show(
        &ctx,
        vec![],
        &mut theme,
        &mut custom_bg,
        &strings,
        &mut settings_button,
        &mut settings_open,
        &mut layout,
    );
    assert_eq!(theme, Theme::System);
    assert_ne!(
        layout.custom_radio,
        Rect::NOTHING,
        "the Custom radio must be visible while Settings is open"
    );
    assert!(
        !layout.picker_shown,
        "the color picker must be hidden while the theme is not Custom"
    );

    // 4. click "Custom": the window must stay open (it is a plain
    //    window, no menu that could close on click) and the inline
    //    picker must appear
    let custom_radio = layout.custom_radio;
    let [press, release] = click_frames(custom_radio);
    for events in [press, release] {
        show(
            &ctx,
            events,
            &mut theme,
            &mut custom_bg,
            &strings,
            &mut settings_button,
            &mut settings_open,
            &mut layout,
        );
    }
    show(
        &ctx,
        vec![],
        &mut theme,
        &mut custom_bg,
        &strings,
        &mut settings_button,
        &mut settings_open,
        &mut layout,
    );
    assert_eq!(theme, Theme::Custom, "the radio click must select Custom");
    assert!(settings_open, "the window must stay open after the click");
    assert!(
        layout.picker_shown,
        "the inline color picker must appear once the theme is Custom"
    );

    // 5. idle frames LATER (this is where the old swatch+popup picker
    //    used to die: opening its popup evicted the menu popup and the
    //    picker, built inside the menu closure, vanished the frame
    //    after). The inline picker must still be there, and the color
    //    must not have drifted just from being displayed
    for _ in 0..3 {
        show(
            &ctx,
            vec![],
            &mut theme,
            &mut custom_bg,
            &strings,
            &mut settings_button,
            &mut settings_open,
            &mut layout,
        );
    }
    assert!(
        settings_open,
        "the window must stay open while the user looks"
    );
    assert!(
        layout.picker_shown,
        "the inline color picker must keep being drawn frame after frame"
    );
    assert_eq!(
        custom_bg,
        Color32::from_rgb(0x20, 0x22, 0x2B),
        "just displaying the picker must not alter the color"
    );

    // 6. egui must not complain about anything we did here: whatever it
    //    logs at warn level or above is a real problem for the user
    let mut captured = drain_warnings();
    let total = captured.len();
    captured.sort();
    captured.dedup();
    assert!(
        captured.is_empty(),
        "egui logged {total} warning(s) while simulating Settings: {captured:#?}"
    );
}
