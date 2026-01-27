#![warn(missing_docs)]
//! # Demo Application
//!
//! The frontend implementation for the Mullet framework demo.
//! This crate contains the logic for the WASM/Native application,
//! including state management, UI rendering, and API integration.
mod app;
mod components;
mod pages;

use app::DemoApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    mullet::start_native::<DemoApp>()
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub async fn start() -> Result<(), wasm_bindgen::JsValue> {
    mullet::start_wasm::<DemoApp>("the_canvas_id").await
}
