---
trigger: always_on
---

# Project Learnings & Gotchas

## 1. Trunk & WASM Configuration
*   **Ambiguous Artifacts**: If a crate defines both `[lib]` and `[[bin]]` targets, `trunk build` will fail with an ambiguity error.
    *   **Fix**: Explicitly specify the target in `index.html`: `<link data-trunk rel="rust" data-target-name="frontend" />`.
    *   **Avoid**: Do not use `data-cargo-features` in `index.html` unless the feature exists in `Cargo.toml`. Passing non-existent features causes build failures.

*   **WASM Entry Point**: `trunk` loads the WASM module but does not automatically call `main()` if it's a library.
    *   **Fix**: Use `#[wasm_bindgen(start)]` on an async function in `lib.rs` to initialize the app.
    *   **Pattern**:
        ```rust
        #[cfg(target_arch = "wasm32")]
        #[wasm_bindgen(start)]
        pub async fn start_wasm() -> Result<(), wasm_bindgen::JsValue> { ... }
        ```

## 2. AWS Lambda Deployment (Cross-Compilation)
*   **Architecture Mismatch**: AWS Lambda defaults to `x86_64`. M1/M2/M3 Macs build `arm64`.
*   **GLIBC Mismatch**: Cross-compiling for `x86_64-unknown-linux-gnu` on macOS often links against a newer `glibc` than Lambda provides (Amazon Linux 2), causing runtime errors like `version 'GLIBC_2.29' not found`.
*   **Fix**: ALWAYS compile for **`x86_64-unknown-linux-musl`** (static linking) when deploying from macOS.
    *   **Command**: `cargo lambda build --release --target x86_64-unknown-linux-musl --bin backend`


## 2. Dependencies
*   **Heapless & Serde**: The `heapless` crate does not enable `serde` support by default.
    *   **Fix**: Use `heapless = { version = "...", features = ["serde"] }` in `core/Cargo.toml`.

## 3. Workspace Architecture (Mullet Protocol)
*   **Separation**: Keep `core` strictly `no_std` and `frontend` dependent on `core`.
*   **Assets**: Ensure `assets/` folder is correctly referenced in `index.html` relative to where `trunk serve` is run.

## 4. Egui/Eframe
*   **Canvas ID**: Hardcode the canvas ID in `index.html` (e.g., `the_canvas_id`) and reference it explicitly in the `start_wasm` function using `document.get_element_by_id`.

## 5. Build & Deployment
*   **Trunk Target Ambiguity**: If your crate has both a `bin` and `lib` target, you MUST rename the `[[bin]]` to something distinct (e.g., `frontend_bin`) to allow Trunk to correctly identify the library artifact.
*   **Heapless Serde**: `heapless` crate requires `features = ["serde"]` to work with `serde` serialization in `core`.

## 6. Design & Aesthetic (Mullet System)
*   **Branding**: "mullet" (lowercase).
*   **Theme**: "Apple 80s" / Retro.
    *   **Background**: Warm Beige (`#F2F0E9`).
    *   **Text**: Brownish Grey (`#3B3430`).
    *   **Accent**: Retro Blue (`#0000D0`).
*   **Layout**:
    *   Global 10% padding for a "frame" effect.
    *   Floating elements (Hamburger, Back Button) instead of sticky bars.

## 7. Extensibility Patterns
*   **Generic Forms**: maintain a single `GenericForm` component that handles multiple `ItemType` variants (Project, Customer, Product) to avoid code duplication.
*   **State Management**: Use `heapless::Vec` in `AppState` for `no_std` compatible lists.

## 8. Wasm Assets Location
*   **Problem**: `trunk serve` failed because `Trunk.toml` and `index.html` were in the library crate (`mullet`) instead of the binary crate (`demo`).
*   **Solution**: Move `index.html`, `Trunk.toml`, and `assets/` to the directory containing the binary entry point.
*   **Reasoning**: `trunk` builds the application, so it needs the entry point configuration where the `main.rs` (or `bin` target) is defined.