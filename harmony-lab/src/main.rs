mod app;
mod core;
mod ui;

use std::rc::Rc;

use app::MainApp;
use core::audio::Audio;
use ui::{piano, guitar};

fn build_app(cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
    // font setup / style
    piano::setup_custom_fonts(&cc.egui_ctx);

    // audio output is opened lazily on first note
    // (browsers only allow audio after a user gesture)
    let audio = Rc::new(Audio::default());

    // instruments app
    let piano_app = piano::AppPiano::new(audio.clone());
    let guitar_app = guitar::AppGuitar::new(audio);

    // mainapp / cc injection
    Box::new(MainApp::new(cc, piano_app, guitar_app))
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 850.0])
            .with_title("Harmony Lab"),
        ..Default::default()
    };

    eframe::run_native("Harmony Lab", options, Box::new(|cc| build_app(cc)))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    wasm_bindgen_futures::spawn_local(async {
        let result = eframe::WebRunner::new()
            .start("harmony_canvas", eframe::WebOptions::default(), Box::new(|cc| build_app(cc)))
            .await;

        let document = web_sys::window().and_then(|w| w.document());
        if let Some(loading) = document.as_ref().and_then(|d| d.get_element_by_id("loading")) {
            match result {
                Ok(_) => loading.remove(),
                Err(e) => loading.set_inner_html(&format!("Harmony Lab failed to start: {e:?}")),
            }
        }
    });
}
