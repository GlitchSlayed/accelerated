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
| Android | ARM64 | Shared rules check + experimental unsigned NativeActivity APK |
| iOS | ARM64 device and simulator | Shared rules checks + experimental unsigned device and simulator .app bundles |

[Portable rules](https://github.com/GlitchSlayed/accelerated/actions/workflows/ports.yml) reports these checks separately so a device port cannot block a desktop preview. A green rules check alone does not imply a buildable or playable application. The handheld workflow separately links the renderer and packages development builds. The browser build uses local storage for loadouts. Its offline playlists do not use the native UDP sockets. [Rust's wasm32 notes](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) spell out the standard library limits. Do not advertise browser multiplayer from a compile check.

## Handheld previews

[Handheld previews](https://github.com/GlitchSlayed/accelerated/actions/workflows/handheld.yml) requests three **unsigned, offline development packages**, separate from the rules checks. Use only a successful upload for the target and commit you want. These are not signed installs or store submissions. No signing keys, certificate profiles or distribution accounts are used. No mobile performance, device compatibility, lifecycle or online play claim is implied.

* Android: ARM64 NativeActivity, Android 9+ and Vulkan 1.1 requested. The build links a shared library with [Bevy’s mobile entry point](https://github.com/bevyengine/bevy/blob/v0.17.3/examples/mobile/src/lib.rs). It checks native exports, ELF alignment, [16 KB APK alignment](https://developer.android.com/guide/practices/page-sizes), the package ID, absent permissions and the embedded library hash. No Java app code or network permission.
* Apple: separate ARM64 iPhone/iPad and ARM64 simulator builds. [The iOS targets](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html) use the selected Xcode SDK. The job checks the architecture, linked platform, absence of a signature, executable and bundle metadata. Neither bundle is an IPA. The simulator build is not a device build.
* Both: packages contain the license, dependency notices, commit and SHA-256 checksums alongside the unsigned payload. Touch controls target **landscape**. The mobile render path disables multisampling and disables directional shadows on Android. Equipment is per-session.

To inspect the layout on a desktop, run `cargo run --locked -- --touch`. Use a touchscreen for simultaneous gestures. The capture command `accelerated --touch --court fusebox --capture touch.png --view play` renders the game with the overlay. A desktop capture cannot validate a mobile GPU or OS event path.

Tap a Dispatch row. The arrows adjust roster size or the selected setting, and **Court** switches eligible layouts. In play, drag on the left to run and on the right to look. Hold **Use** to act and drag while holding it to turn. **Grip** holds a tether, **Jump** hops, **Dash** boosts, and **Slide** crouches. In Freight Relay the same pad changes to **Board**, **Brake**, **Boost** and **Service**. **Pause** returns to Dispatch or resumes play.

## Browser preview

[Browser preview](https://github.com/GlitchSlayed/accelerated/actions/workflows/browser.yml) builds the Bevy client for WebGPU. It is an experimental **offline** artifact, not a hosted service. Choose a successful run for your commit. Extract the downloaded artifact and then its inner ZIP into a new folder. From that folder:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Visit [localhost](http://127.0.0.1:8000/) in a WebGPU-capable desktop browser and choose **Enter Dispatch**. Do not open the HTML directly from disk. Arrow keys and Enter operate the menu. Mouse and keyboard are recommended. **Free Run** and **Controls** replace the room actions. Loadout saves use storage belonging to this origin. Browser input, audio, adapter compatibility and performance need device testing. Multiplayer remains native only.

The job compiles `--features browser --target wasm32-unknown-unknown`, selects the [wasm-bindgen CLI](https://wasm-bindgen.github.io/wasm-bindgen/reference/cli.html) matching Cargo.lock, generates the JavaScript bindings, validates module structure in Node and verifies every packaged asset by hash. It does not play a match in CI. The [Bevy WebGPU notes](https://github.com/bevyengine/bevy/blob/v0.17.3/examples/README.md#webgl2-and-webgpu) explain why WebGL-only browsers cannot use this artifact.

## Why this profile?

Use `cargo build --locked --profile preview` for local iterations. The [Cargo profile](https://doc.rust-lang.org/cargo/reference/profiles.html) keeps project code at optimization level 1, dependencies at 2, incremental compilation on, 128 codegen units and link-time optimization off. Caches are keyed by native platform, compiler, manifest and lockfile. This is a build-time compromise to measure on actual hardware, not a claim that these settings are fastest. CI uses [standard GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read-only checkout and pinned actions. While a build runs, the newest queued code change replaces older pending changes.

## Geometry residency

The main menu and equipment showcase no longer construct the courts or Freight catalogue. The selected court warms when a room opens, stays mounted through play and pause, and releases its asset handles when you leave. Freight shares its catalogue across riders and mounts five chassis pieces per occupied or reservable slot. A shared pool of at most 80 moving wheels serves up to eight nearby ground vehicles. The next closest vehicles use static wheel geometry, so overflow does not lose a whole side. A court or catalogue is still built synchronously at entry, so this is not a promise of hitch-free loading.

To reproduce the asset-lifetime checks, including the full geometry survey:

```sh
cargo test --locked --bin accelerated client::deck -- --include-ignored --nocapture
```

At the five-court baseline the old eager set used 195,995,384 packed vertex/index bytes (the first two courts share one skyline). The largest single course, Ravel, uses 43,616,664 bytes. After the road-frame pass the two teams’ 224 Freight meshes add 42,734,592 bytes only in Freight Relay. The survey checks that handles survive repeated frames, that unused mesh and sky assets retire after a switch, and that other modes release **all** Freight meshes. These counts exclude textures, avatars, staging, allocator overhead and GPU copies. They are not process memory, startup time or frame-rate measurements.

Each road frame has three levels of detail. The moving set enters at 21 m and leaves at 24 m, with preference for already animated vehicles. The intermediate set has static hubs. Beyond 28 m a complete road frame costs 124 triangles. The moving set, including every wheel, costs 20,552 triangles for Needle, 21,332 for Bell Cart, 27,464 for Turnpike and 36,484 for Bedrock. These are mesh counts, not measured draw-call costs. Rotation, steering and body lean are local visual effects. They do not change the server’s contact proxy or network payload.

The additional surveys measure 51,043,992 packed vertex/index bytes on Lantern Cut and 37,749,144 on Bell Throat. Only the selected course is mounted. The five-course baseline above stays fixed for comparison.
