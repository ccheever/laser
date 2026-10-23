1. **[P2] Default output uses the input directory instead of the package root** — [crates/laser-cli/src/native.rs:104](/Users/ccheever/projects/laser-lane-build/crates/laser-cli/src/native.rs:104)

   With `pkg/package.json` containing `{"laser":{}}` and `pkg/src/main.lsr` containing `fn main(caps: Caps) {}`, run:

   ```sh
   laser build pkg/src/main.lsr --target native
   ```

   This writes and reports `pkg/src/target/native/main-c`, violating C2’s `<package>/target/native/` rule. File paths are accepted by the CLI, and compilation already recognizes the enclosing package.

   **Fix:** Resolve the enclosing Laser package root before choosing the default directory; use the source’s parent only for standalone files outside a package. Add a CLI regression using a source file in a package subdirectory.