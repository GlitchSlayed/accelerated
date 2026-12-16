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
| Browser | wasm32-unknown-unknown | Shared rules check + separate experimental WebGPU game build |
| Android | ARM64 | Shared rules compile check only |
| iOS | ARM64 device and simulator | Shared rules compile checks only |

[Portable rules](https://github.com/GlitchSlayed/accelerated/actions/workflows/ports.yml) reports these checks separately so a device port cannot block a desktop preview. The mobile checks are not APKs, IPAs or signed applications. They do not validate the renderer, touch controls or lifecycle. The browser build uses local storage for loadouts. Its offline playlists do not use the native UDP sockets. [Rust's wasm32 notes](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) spell out the standard library limits. Do not advertise browser multiplayer from a compile check.

## Browser preview

[Browser preview](https://github.com/GlitchSlayed/accelerated/actions/workflows/browser.yml) builds the Bevy client for WebGPU. It is an experimental **offline** artifact, not a hosted service. Choose a successful run for your commit. Extract the downloaded artifact and then its inner ZIP into a new folder. From that folder:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Visit [localhost](http://127.0.0.1:8000/) in a WebGPU-capable desktop browser and choose **Enter Dispatch**. Do not open the HTML directly from disk. Arrow keys and Enter operate the menu. Mouse and keyboard are recommended. **Free Run** and **Controls** replace the room actions. Loadout saves use storage belonging to this origin. Browser input, audio, adapter compatibility and performance need device testing. Multiplayer remains native only.

The job compiles `--features browser --target wasm32-unknown-unknown`, selects the [wasm-bindgen CLI](https://wasm-bindgen.github.io/wasm-bindgen/reference/cli.html) matching Cargo.lock, generates the JavaScript bindings, validates module structure in Node and verifies every packaged asset by hash. It does not play a match in CI. The [Bevy WebGPU notes](https://github.com/bevyengine/bevy/blob/v0.17.3/examples/README.md#webgl2-and-webgpu) explain why WebGL-only browsers cannot use this artifact.

## Why this profile?

Use `cargo build --locked --profile preview` for local iterations. The [Cargo profile](https://doc.rust-lang.org/cargo/reference/profiles.html) keeps project code at optimization level 1, dependencies at 2, incremental compilation on, 128 codegen units and link-time optimization off. Caches are keyed by native platform, compiler, manifest and lockfile. This is a build-time compromise to measure on actual hardware, not a claim that these settings are fastest. CI uses [standard GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read-only checkout and pinned actions. While a build runs, the newest queued code change replaces older pending changes.
