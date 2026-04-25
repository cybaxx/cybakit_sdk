# Starting a New Android Project with cybakit_sdk

## Prerequisites

### Tools
- [Android Studio](https://developer.android.com/studio) (for the Android project)
- [Rust](https://rustup.rs/) — `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Android NDK (install via Android Studio → SDK Manager → SDK Tools → NDK)
- `cargo-ndk` — `cargo install cargo-ndk`

### Rust Android targets
```bash
rustup target add aarch64-linux-android x86_64-linux-android
```

---

## Step 1 — Create the Android project

In Android Studio: **New Project → Empty Views Activity**

| Setting | Value |
|---------|-------|
| Package name | `com.yourapp` |
| Language | Kotlin |
| Minimum SDK | API 26 (Android 8.0) |
| Build config | Kotlin DSL |

---

## Step 2 — Copy the Rust engine

Copy the `rust_engine/` folder from this repo into the root of your new project.

```
your_project/
├── rust_engine/        ← copy this
├── android/            ← your Android Studio project lives here (or project root)
└── build.sh            ← copy this too
```

---

## Step 3 — Update the NDK linker path

Open `rust_engine/.cargo/config.toml` and update the NDK version to match what you have installed.

Find your NDK version:
```bash
ls ~/Library/Android/sdk/ndk/
```

Then update the paths:
```toml
[target.aarch64-linux-android]
linker = "aarch64-linux-android26-clang"

[target.x86_64-linux-android]
linker = "x86_64-linux-android26-clang"
```

The NDK bin directory must be on your `PATH`. Add this to your shell profile (`~/.zshrc` or `~/.bashrc`), replacing the version number:
```bash
export PATH="$HOME/Library/Android/sdk/ndk/<version>/toolchains/llvm/prebuilt/darwin-x86_64/bin:$PATH"
```

---

## Step 4 — Rename the JNI symbols

The JNI function names in `rust_engine/src/lib.rs` must match your package name. Update every function signature:

```
Java_com_cybakit_NativeEngine_ping
         ↑ change this to your package
Java_com_yourapp_NativeEngine_ping
```

---

## Step 5 — Copy the Kotlin bridge

Copy `android/app/src/main/java/com/cybakit/NativeEngine.kt` into your project under your package path, and update the package declaration:

```kotlin
package com.yourapp   // ← your package

object NativeEngine {
    init { System.loadLibrary("cybakit_engine") }
    external fun ping(): String
    external fun add(a: Int, b: Int): Int
}
```

---

## Step 6 — Wire up the Android build

In your app's `build.gradle.kts`, add the jniLibs source set and the ABI filters:

```kotlin
android {
    defaultConfig {
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }
    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
}
```

---

## Step 7 — Update build.sh

Open `build.sh` and set `JNILIBS` to the correct path relative to your project root:

```bash
JNILIBS="android/app/src/main/jniLibs"   # adjust if your layout differs
```

---

## Step 8 — Build

```bash
./build.sh
```

This runs the host tests, then cross-compiles and drops the `.so` files into `jniLibs/`. Output should look like:

```
==> Running host tests...
test result: ok.

==> Building for Android (arm64-v8a, x86_64)...

==> Output .so files:
jniLibs/arm64-v8a/libcybakit_engine.so
jniLibs/x86_64/libcybakit_engine.so
```

Then build the Android app:
```bash
cd android && ./gradlew assembleDebug
```

---

## Adding a new native function

**1. Add the Rust function in `rust_engine/src/lib.rs`:**
```rust
#[no_mangle]
pub extern "C" fn Java_com_yourapp_NativeEngine_multiply(
    _env: JNIEnv,
    _class: JClass,
    a: jint,
    b: jint,
) -> jint {
    a * b
}
```

**2. Declare it in `NativeEngine.kt`:**
```kotlin
external fun multiply(a: Int, b: Int): Int
```

**3. Rebuild:**
```bash
./build.sh
```

---

## Applying the design system

The `DESIGN_SYSTEM.md` file in this repo contains the full fuxxy color palette, typography, spacing tokens, drawable shapes, and screen/component templates. Copy the values from there when setting up:

- `res/values/colors.xml`
- `res/values/themes.xml`
- `res/font/` (drop in JetBrains Mono)
- `res/drawable/card_bg.xml`, `dot_active.xml`, `dot_inactive.xml`

---

## JNI type reference

| Kotlin | Rust (`jni::sys`) |
|--------|-------------------|
| `Int` | `jint` |
| `Long` | `jlong` |
| `Double` | `jdouble` |
| `Float` | `jfloat` |
| `Boolean` | `jboolean` |
| `String` | `JString` (in) / `jstring` (out) |
| `ByteArray` | `JByteArray` (in) / `jbyteArray` (out) |
| `DoubleArray` | `jdoubleArray` |
