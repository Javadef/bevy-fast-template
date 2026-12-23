# Bevy Fast Template

A starter project for [Bevy](https://bevyengine.org) 0.15 games, set up to keep rebuilds short while you work.

It opens a window with a square that bounces off the edges. Press **Space** to reverse it. The frame rate is printed in the terminal.

## Run it

You need a recent stable [Rust toolchain](https://rustup.rs). On Linux, also install `clang` and `mold`, which the build is set up to use.

```sh
git clone https://github.com/Javadef/bevy-fast-template.git
cd bevy-fast-template
cargo run
```

The first build compiles Bevy with optimisations on, so it takes a while. Later builds reuse that work.

## Project layout

The game is split into small crates, so a change only rebuilds the crates that depend on it.

| Crate | Put this here |
|---|---|
| `crates/game_core` | Components, resources, bundles and states |
| `crates/systems` | Game logic. You'll spend most of your time here. |
| `crates/plugins` | Plugins that register systems with the app |
| `crates/app` | The entry point, which rarely changes |

To add a feature, write the system in `systems`, then register it in `plugins`.

## What keeps builds short

- **Fewer Bevy features:** only windowing, rendering, sprites, text and UI are turned on. Add more in the root `Cargo.toml`.
- **Faster linkers:** `rust-lld` on Windows and `mold` on Linux.
- **Split optimisation:** your code builds unoptimised, while dependencies are fully optimised.
- **Less debug info:** line tables only, which speeds up linking.

## Build profiles

| Command | Use it for |
|---|---|
| `cargo run` | Everyday development |
| `cargo run --profile release-fast` | Testing optimised performance |
| `cargo build --release` | The final build, which is slowest to compile |

`.cargo/config.toml` also has commented-out settings for `sccache` and nightly Rust.
