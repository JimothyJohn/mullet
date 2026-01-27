---
trigger: always_on
---

# Architecture & Safety

## 1. Core Philosophy
- **Framework:** `egui` (Immediate Mode) ONLY.
- **Styling:** NO CSS. Styling must be done via `egui::Style` structs in Rust.
- **Portability:** Code must be maximally portable. Frontend compiles to WASM. Logic compiles to `no_std`.
- **Minimality:** `std` is a privilege, not a default, and dependencies are a liability.

## 2. Crate Structure (Strict Separation)
- **`app_core/` (The Data)**: 
  - **Constraint**: `no_std` is MANDATORY.
  - **Logic**: Pure business logic only. No async runtime dependencies.
  - **Data**: shared structs must derive `Serialize`, `Deserialize` (`serde`).
  - **Alloc**: `alloc` crate permitted (`Vec`/`String`), but prefer `heapless`.
  - **Note**: Renamed from `core` to avoid conflict with Rust `core` lib.

- **`mullet/` (The Framework)**: 
  - **Role**: Reusable Library (Crate).
  - **Stack**: `egui` + `eframe` + `ehttp`.
  - **Responsibility**: App Shell, Navigation, Theming, Window Management.
  - **Exports**: `MulletApp<S>`, `MulletState` trait.

- **`[app_name]/` (The Implementation - e.g., `demo`)**:
  - **Role**: Binary Application.
  - **Stack**: Consumes `mullet` + `app_core`.
  - **Responsibility**: Implements `MulletState` to define specific UI content.
  - **Target**: `wasm32-unknown-unknown` (primary) & Desktop.

- **`backend/` (The Muscle)**: 
  - **Platform**: AWS Lambda (Serverless).
  - **Runtime**: `tokio` (minimal) + `lambda_http`.
  - **State**: Stateless. Input -> core logic -> Output.

## 3. Wasm & Embedded Safety Protocol
> **The Golden Command**: After ANY change to `frontend/` or `core/`, you MUST run:
> `cargo check --target wasm32-unknown-unknown -p frontend`

### The Blocklist (Forbidden Imports)
Scan your code for these crate imports. If found, **DELETE THEM**:
* ❌ `std::fs` (No file system in browser)
* ❌ `tokio::fs` (No async I/O in browser)
* ❌ `std::thread` (No threading in Wasm)
* ❌ `std::time` (Use `web_time` or `instant` crates)
* ❌ `egui::InputState::screen_rect` (Deprecated: use `viewport_rect`)

## 4. Anti-Patterns
- ❌ **Async Logic**: Do not use `async` traits in `core`.
- ❌ **HTML/CSS**: Do not generate HTML or CSS files.
- ❌ **Global State**: Avoid `static mut`. Pass state explicitly.
- ❌ **Logic Leaks**: Putting calculation code inside `frontend`.

## 5. Development Mindset
When asked to implement a feature, think in this order:
1.  **Architecture Check**: Which crate? (Logic -> `core`, UI -> `frontend`).
2.  **Define Interface (`core`)**: What struct/enum is needed? Is it `no_std`?
3.  **Implement Logic**: Pure function implementation.
4.  **Connect UI**: How does `egui` visualize this state?

## 6. UI Implementation Patterns
- **Modals & Overlays**:
  - **Structure**: Use TWO separate `egui::Area`s.
    1.  `form_backdrop`: Full-screen, `Order::Foreground`, draws a semi-transparent rect. Handles "click-to-dismiss" via `ui.interact` (NOT `allocate_rect`).
    2.  `form_content`: Centered, `Order::Foreground` (called second), contains the actual window.
  - **Reason**: This prevents z-indexing issues and ensures the dismissal click doesn't consume the layout cursor for the content.