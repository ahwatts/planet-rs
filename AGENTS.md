# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project overview

`planet-rs` is a procedural planet renderer written in Rust (edition 2024) using
**wgpu** for graphics and **winit** for windowing. It generates a terrain
icosphere displaced by Perlin-noise turbulence, an ocean sphere, and a
translucent atmosphere shell, and renders them in real time. It runs natively
and in the browser (wasm32 + WebGL2 / WebGPU via [Trunk](https://trunkrs.dev)).

There are no tests and no CI. It is a small hobby project (~3k lines).

## Layout

```
src/
  lib.rs              Crate root; declares the modules below.
  application.rs      winit ApplicationHandler, SceneState (CPU-side scene),
                      ApplicationState (scene + gfx), keyboard handling.
  camera.rs           Orbit camera (view/projection matrices, rotate).
  transform.rs        Model transform (model + normal matrices).
  curves.rs           CubicSpline used to reshape noise output.
  noise.rs            NoiseFunction trait, PerlinNoise, Turbulence, CurvedNoise.
  models.rs           Icosahedron / icosphere mesh generation, normals.
  terrain.rs          Terrain mesh: icosphere displaced by noise.
  ocean.rs            Ocean mesh: plain icosphere.
  gfx.rs              Graphics module root; re-exports.
  gfx/system.rs       wgpu device/surface setup, resize, render passes.
  gfx/*_renderer.rs   One renderer per object (terrain, ocean, atmosphere, curve).
  gfx/camera_uniform.rs, gfx/transform.rs
                      GPU uniform buffers (bytemuck `NoUninit` structs).
  gfx/texture.rs      Texture helpers incl. depth texture.
  gfx/shaders/*.wgsl  WGSL shaders, loaded with `include_wgsl!`.
  bin/planet.rs       Main app entry point (native + wasm).
  bin/perlintest.rs   Writes a 1000x1000 Perlin noise PNG to stdout.
index.html            Trunk entry point (builds the `planet` bin into a <canvas>).
```

## Build, run, check

```bash
cargo build --all-targets
cargo run --bin planet            # needs a display + GPU; RUST_LOG=debug for logs
cargo run --bin perlintest > noise.png
cargo clippy --all-targets
cargo +nightly fmt                 # rustfmt.toml uses nightly-only options
```

Web build (requires `rustup target add wasm32-unknown-unknown` and `trunk`):

```bash
trunk serve
```

Headless/cloud environments generally cannot run `planet` (no window or GPU).
Verify changes with `cargo build --all-targets` and `cargo clippy --all-targets`
instead; `perlintest` runs headless and is a good check for noise changes.
When touching wasm-gated code, also check
`cargo check --target wasm32-unknown-unknown --bin planet` if the target is
installed.

## Conventions

- **Formatting:** always format with `cargo +nightly fmt` (assume a nightly
  toolchain is available). `rustfmt.toml` sets the nightly-only options
  `imports_granularity = "Crate"` and `group_imports = "StdExternalCrate"`,
  which stable `cargo fmt` ignores. The result is one `use` per crate with
  nested braces, grouped std / external / `crate` with blank lines between
  groups.
- **Native vs. wasm:** platform differences are handled with
  `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(...))]` blocks (e.g.
  `web_time::Instant` vs `std::time::Instant`, async surface creation via an
  `EventLoopProxy` on wasm, `Limits::downlevel_webgl2_defaults()` on wasm).
  Keep both paths compiling and keep wasm-only deps in the
  `[target.'cfg(target_arch = "wasm32")'.dependencies]` section.
- **WebGL2 compatibility:** the wasm build uses WebGL2 limits. Avoid features
  beyond `downlevel_webgl2_defaults()` (e.g. storage buffers in vertex shaders,
  compute shaders) unless gated.
- **Renderers:** each renderer owns its vertex/index buffers, pipeline and bind
  groups, and exposes `new(device, surface_config, ..., &CameraUniform)`,
  `update(&mut self, scene, queue)` and `render(&self, &mut RenderPass)`. Wire
  new renderers into `gfx/system.rs` (construction, `update`, and the
  appropriate render pass). Draw order in the planet pass is terrain → ocean →
  atmosphere (atmosphere is blended, so it goes last).
- **Uniforms:** Rust uniform structs are `#[repr(C)]` + `bytemuck::NoUninit`
  and must match the WGSL struct layout, including std140-style padding (e.g.
  `vec3` fields padded to 16 bytes). Bind group 0 is the camera, group 1 is the
  model transform; keep shaders and Rust layouts in sync.
- **Math:** use `cgmath` types (`Vector3`, `Matrix4`, `Quaternion`, `Deg`/`Rad`).
- **Logging:** use `tracing` macros, not `println!` (except `perlintest`,
  which writes binary PNG data to stdout).
- **Errors:** `anyhow::Result` for fallible setup/render paths.

## Controls (for reference when changing input handling)

Space: toggle rotation · Arrow keys: orbit camera · Home/H: reset camera ·
C: toggle noise-curve overlay · Escape: quit (native).

## Git

Commit messages in this repo are short, imperative, sentence-case with a
trailing period (e.g. "Pad the thickness to 16 bytes.").
