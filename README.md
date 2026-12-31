# Dell Thrower 2 - Installation Guide

## Prerequisites

Install the following before building:

- Rust toolchain (1.75 or newer) via rustup
- System libraries (see distribution-specific commands below)
- For musl builds: `musl-tools` and `musl-dev`

## Clone the repository

```bash
git clone https://github.com/hakuxyz/dell-thrower.git
cd dell-thrower
```

## Install system dependencies (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

For Fedora:

```bash
sudo dnf install libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel
```

For Arch Linux:

```bash
sudo pacman -S pkg-config libx11 libxi mesa-libgl alsa-lib
```

## Install the Rust toolchain

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## Build for GNU/Linux

```bash
cargo build --release
```

The executable is written to `target/release/dell-thrower-2`.

## Run the game

```bash
./target/release/dell-thrower-2
```

Runtime requirements:

- A desktop environment with a display (X11/Wayland)
- OpenGL 3.2 or later (Mesa drivers)
- ALSA for audio (audio is disabled if unavailable)

## Build for musl

Install the musl toolchain:

```bash
sudo apt-get install -y musl-tools musl-dev
```

Add the musl target:

```bash
rustup target add x86_64-unknown-linux-musl
```

Build for musl:

```bash
cargo build --release --target x86_64-unknown-linux-musl
```

The executable is written to `target/x86_64-unknown-linux-musl/release/dell-thrower-2`.

System dependencies (X11, OpenGL, ALSA) must be available for the musl target. On Debian/Ubuntu, install the corresponding `-dev` packages as shown above; for musl, the packages must provide musl-linked libraries.
