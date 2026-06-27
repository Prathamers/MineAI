# MineAI

MineAI is a Minecraft-inspired 3D voxel sandbox game built with Rust and the Bevy ECS engine.

## Why Rust and Bevy?
- **Rust** was chosen for its blazing-fast performance and memory safety. Voxel games require massive amounts of CPU processing for terrain generation and meshing, making Rust's zero-cost abstractions and fearless concurrency ideal.
- **Bevy Engine** was chosen because it provides a first-class, highly performant Entity Component System (ECS). Managing thousands of chunks, blocks, and complex AI state machines is incredibly robust in an ECS architecture.

## Current Features (Foundation)
- 3D Voxel Engine with chunk-based storage (16x256x16).
- Procedural terrain generation using 3D Perlin noise.
- Greedy meshing (Face Culling) for highly optimized GPU rendering.
- Infinite procedural world loading around the player.
- First-Person Camera with WASD movement and mouse look.

## Setup Instructions

### Prerequisites
- Install [Rust](https://rustup.rs/).
- On Linux, you may need some basic build dependencies for Bevy:
  ```bash
  sudo apt-get install g++ pkg-config libx11-dev libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
  ```

### Build and Run
1. Open a terminal in the project directory.
2. Run the game using Cargo:
   ```bash
   cargo run --release
   ```
   *Note: Always use `--release` when playing, as voxel meshing in debug mode is significantly slower.*

## Controls
- **W, A, S, D**: Move around
- **Space / Left Shift**: Fly Up / Fly Down
- **Mouse**: Look around
- **Left Click**: Lock mouse cursor
- **Escape**: Unlock mouse cursor
