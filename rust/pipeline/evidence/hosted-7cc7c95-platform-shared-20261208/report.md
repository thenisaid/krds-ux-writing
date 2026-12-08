# Shared generation source closure

At `7cc7c954c446cde6e444a82fa2c477a723870826`, the official executable builder, outer default builder and shipped isolated bootstrap all fail while compiling the generation library. Their retained compiler error identifies the missing relative `rust/server-rs/src/shared.rs` module. The same module also reads the existing sibling `generation-data.json` at compile time.

The assembler now copies both existing files into the explicit source inventory for `Vercel` and `Cloudflare`. The implementation change adds two inventory rows. The eight existing assembly controls and every original assertion remain byte-identical.

The eight controls pass in a fresh isolated source closure. Complete locked resolution succeeds for both generated projects, with 213 packages for `Vercel` and 166 for `Cloudflare`. The generated `Vercel` source compiles on the native `macOS` target; the generated `Cloudflare` source compiles for `wasm32-unknown-unknown`. All generated source bytes, modes, complete file inventories and lock bytes remain unchanged across those commands.

Final pinned formatting, strict locked release all-target `Clippy` and the explicit locked release `CLI` build pass. The checks bind all 282 compiled source rows and preserve all 273 original proof, profile, lock, history and bootstrap rows plus both observed indices. All 67 canonical locks retain their exact bytes and modes. The native reader, fixture and lock-transition controls remain covered by their retained source-bound results.

The previous three actual platform failures remain failures. Fresh complete Linux runtime and original-host qualification are pending in the primary task. The portable browser qualification remains the separately retained 98-scenario comparison; these compilation checks do not supply a new Linux runtime result.

Ordinary dashboard navigation reaches the enterprise filter. Standard deployment inspection with `vercel@68.7.0` reports `No existing credentials found. Starting login flow...` followed by `Error: fetch failed`. Exact command and streams are retained, and the external preview's first internal build error remains unobserved. The owner-provided error remains `Command "npm run verciel-build" exited with 1`.
