---
description: Consolidate session learnings into long-term memory rules.
---
# Workflow: Sleep (Consolidate & Ingest Learnings)

**Trigger:** "Go to sleep", "End session", "Ingest learnings"
**Description:** Analyzes the current session for architectural victories, repeated failures, and user corrections. Commits critical learnings to the permanent rulebooks (`.agent/rules/`) to prevent regression in future sessions.

---

## Step 1: The Retrospective (Analyze)
**Action:** Review the conversation history and terminal output.
**Checklist:**
1.  **Architecture:** Did we modify the core project protocol or boundaries?
2.  **Constraints:** Did we encounter new platform-specific constraints (e.g., Wasm, Mobile, Docker, No-Std)?
3.  **User Preferences:** Did the user mandate specific styling, naming conventions, or documentation standards?
4.  **Fixes:** What specific APIs or patterns caused recurring issues?

## Step 2: The Ingestion (Update Rules)
**Action:** Append new constraints to the relevant Rule Files in `.agent/rules/`. **CONFIRM with the user before overwriting existing rules.**

### A. If we discovered a new forbidden pattern or Constraint:
* **Target:** `.agent/rules/best_practices.md` or a specific constraint file (e.g., `wasm_safety.md`).
* **Format:** Add a bullet point to the relevant "Blocklist" or "Anti-Patterns" section.
* **Example:** `* ❌ Avoid [Pattern X]; usage results in [Error Y].`

### B. If we established a new architectural standard:
* **Target:** `.agent/rules/architecture.md`
* **Format:** Define the constraint clearly.
* **Example:** `* **Navigation:** Always use [Pattern Z] to ensure consistent state management.`

### C. If we found a general project learning:
*   **Target:** `.agent/rules/learnings.md`
*   **Format:** Add a concise note about the learning.

## Step 3: The Cleanup (Sanitize)
**Action:** Prepare the workspace for the next wake-up.
1.  Run the project's standard code formatter (e.g., `cargo fmt`, `prettier`, `black`).
2.  // turbo
    Delete any temporary "scratchpad" files (e.g., `test_main.rs`, `temp.py`, `scratch.js`).
3.  Ensure `README.md` reflects the current high-level state of the project.

## Step 4: Final Report
**Action:** Output a summary of what was learned.
* **Output:**
    > **Sleep Cycle Complete.**
    > I have updated the following long-term memory banks:
    > - [List files modified and why]
    >
    > I will respect these new constraints in the next session. Goodnight. 🌙