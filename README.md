# cybakit_sdk

A rapid prototyping kit for Android apps with a Rust JNI backend.

## What's included

| Path | Description |
|------|-------------|
| `rust_engine/` | Rust crate that compiles to a native `.so` via JNI |
| `android/app/src/main/java/com/cybakit/NativeEngine.kt` | Kotlin object that loads the library and declares native functions |
| `build.sh` | Runs host tests and cross-compiles for `arm64-v8a` + `x86_64` |
| `GETTING_STARTED.md` | Step-by-step setup for a new project |

## Design system

The kit is styled after a dark ocean/terminal aesthetic:

- **Font** — JetBrains Mono throughout
- **Background** — `#080c10`
- **Cards** — `#0a1018` with a subtle cyan border
- **Status colors** — green / red / amber / cyan for active, error, warning, info states

Full color palette, spacing tokens, drawable shapes, and screen/component templates are documented in `GETTING_STARTED.md`.

## Quick start

```bash
# 1. Install cargo-ndk
cargo install cargo-ndk

# 2. Add Android targets
rustup target add aarch64-linux-android x86_64-linux-android

# 3. Build
./build.sh
```

See `GETTING_STARTED.md` for the full setup walkthrough.
