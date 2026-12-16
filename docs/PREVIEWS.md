# Development previews

These are CI artifacts, not signed releases. Open [Incremental previews](https://github.com/GlitchSlayed/accelerated/actions/workflows/previews.yml) and choose a completed run for the commit you want. Signed-in GitHub users can download its artifacts from the run summary. The game does not need a GitHub login. Each archive is retained for five days. Extract the outer artifact, verify the inner ZIP against `SHA256SUMS`, then extract it. On Linux/macOS you may need `chmod +x accelerated` if your archive tool discarded the executable bit. Use matching builds in a room.

Every desktop job runs the compiled program for 600 simulation ticks before packaging. The inner ZIP includes one native executable (client and server), a build manifest with the full commit and binary hash, README, rights notice and upstream notices. A packaging check extracts the executable again and compares hashes. No signing credentials or publishing permissions are requested. A successful job is not a GPU or input-device test.

## Build targets

[Bevy](https://bevy.org/) lists six major platform families. The [0.17.3 examples](https://github.com/bevyengine/bevy/blob/v0.17.3/examples/README.md) and the [versioned mobile entry point](https://github.com/bevyengine/bevy/blob/v0.17.3/examples/mobile/src/lib.rs) show why a native executable is not sufficient everywhere. This table states what the workflow requests, not which builds have passed.

| Platform | Target | Job |
| --- | --- | --- |
| Linux | x86-64, ARM64 | Native desktop build + headless smoke + unsigned ZIP |
| Windows | x86-64, ARM64 | Native MSVC build + headless smoke + unsigned ZIP |
| macOS | Intel, Apple silicon | Native command-line executable with desktop client + smoke + unsigned ZIP |
| Browser | wasm32-unknown-unknown | Shared rules compile check only |
| Android | ARM64 | Shared rules compile check only |
| iOS | ARM64 device and simulator | Shared rules compile checks only |

[Portable rules](https://github.com/GlitchSlayed/accelerated/actions/workflows/ports.yml) reports these checks separately so a device port cannot block a desktop preview. The mobile checks are not APKs, IPAs or signed applications. They do not validate the renderer, touch controls or lifecycle. Browser players need a transport other than raw UDP and a replacement for native file persistence. [Rust's wasm32 notes](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) spell out the standard library limits. Do not advertise browser multiplayer from a compile check.

## Why this profile?

Use `cargo build --locked --profile preview` for local iterations. The [Cargo profile](https://doc.rust-lang.org/cargo/reference/profiles.html) keeps project code at optimization level 1, dependencies at 2, incremental compilation on, 128 codegen units and link-time optimization off. Caches are keyed by native platform, compiler, manifest and lockfile. This is a build-time compromise to measure on actual hardware, not a claim that these settings are fastest. CI uses [standard GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read-only checkout and pinned actions. While a build runs, the newest queued code change replaces older pending changes.
