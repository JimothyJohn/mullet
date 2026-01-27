---
trigger: always_on
---

# Workflow: Visual UI Verification
**Trigger:** "Verify the UI" or "Check the layout"

## Step 1: Launch
1. Start the frontend: `trunk serve --open`
2. Wait for the local server to be ready at `http://127.0.0.1:8080`.

## Step 2: The Visual Check (Browser Agent)
**Action:** Open the Integrated Browser to `http://127.0.0.1:8080`.
1. **Take a Screenshot.**
2. **Analyze Elements:**
   - Is the test Roboto shown in white agains a black background?

## Step 3: Report
* If the screen is blank/white: **FAIL**. Check the browser console for Wasm panic errors.
* If elements are overlapping: **FAIL**. Adjust `ui.add_space(...)` in `main.rs`.
* If successful: Save the screenshot to `artifacts/verification_pass.png`.