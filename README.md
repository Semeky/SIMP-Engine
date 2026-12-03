# SIMP Engine

**SIMP Engine** is a custom 3D game engine written in Rust, built from the ground up with a focus on learning, flexibility, and understanding the fundamentals of game engine development.

The project aims to become a standalone 3D game engine with its own editor, rendering system, scene management, and runtime environment.

> **Status:** Early Development — Work in Progress

---

## Overview

SIMP Engine is designed as a modular 3D game engine. Its architecture separates the editor, scene management, rendering, and engine systems to make future development easier and more organized.

The current version includes an initial editor interface and a working 3D viewport capable of rendering a scene containing multiple 3D objects.

## Features

### Currently Implemented

- Custom engine architecture written in Rust.
- 3D rendering powered by `wgpu`.
- Editor interface built with `egui`.
- 3D viewport integrated into the editor.
- Scene management system.
- Game objects and mesh representation.
- Transform system with position, rotation, and scale.
- Procedurally generated cube mesh.
- 3D camera with perspective projection.
- Directional lighting and Phong shading.
- Hierarchy panel.
- Inspector panel.
- Project and Console panels.
- Window and input system foundations.

### Planned Features

- 3D viewport grid and coordinate axes.
- Editor camera controls.
- Object selection.
- Transform gizmos (Move, Rotate, Scale).
- More primitive meshes and model importing.
- Material and texture system.
- Improved lighting and shadows.
- Physics system.
- Entity/component architecture.
- Scene serialization and loading.
- Asset management.
- Play mode and standalone game runtime.
- Scripting support.

---

## Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| wgpu | GPU rendering |
| WGSL | Graphics shaders |
| egui | Editor user interface |
| winit | Window management and events |
| glam | 3D mathematics |
| bytemuck | GPU data representation |

---

## Project Architecture

The engine is organized into several independent systems.

```text
SIMP-Engine/
│
├── assets/
│   └── fonts/
│
├── src/
│   ├── main.rs
│   │
│   └── engine/
│       ├── core.rs
│       ├── input.rs
│       ├── window.rs
│       │
│       ├── editor/
│       │   └── mod.rs
│       │
│       ├── renderer/
│       │   ├── camera.rs
│       │   ├── gpu.rs
│       │   ├── mod.rs
│       │   └── shaders/
│       │       └── triangle.wgsl
│       │
│       └── scene/
│           ├── game_object.rs
│           ├── mesh.rs
│           ├── scene.rs
│           ├── transform.rs
│           └── mod.rs
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

### Main Systems

**Core**

Provides the foundation for engine-level functionality.

**Editor**

Contains the graphical editor interface, including the Hierarchy, Inspector, Viewport, Project, and Console panels.

**Renderer**

Responsible for GPU initialization, 3D rendering, camera calculations, and shader execution.

**Scene**

Manages scenes, game objects, meshes, and object transforms.

**Input**

Provides the foundation for keyboard and mouse input handling.

**Window**

Handles application window creation and window events.

---

## Getting Started

### Requirements

- Windows
- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust)
- A GPU and graphics drivers compatible with `wgpu`

### Clone the Repository

```powershell
git clone https://github.com/Semeky/SIMP-Engine.git
cd SIMP-Engine
```

### Build the Project

```powershell
cargo build
```

### Run the Engine

```powershell
cargo run
```

---

## Development

SIMP Engine is actively being developed. The architecture and features may change as the project evolves.

The main development priorities are improving the editor, expanding the rendering system, implementing object interaction, and building the foundations for a complete game runtime.

---

## Goals

The long-term goal of SIMP Engine is to become a fully independent 3D game engine with:

- A complete visual editor.
- A flexible scene and object system.
- A modern rendering pipeline.
- Physics and collision systems.
- Asset and resource management.
- A standalone runtime for games.

---

## License

License information has not yet been specified.

---

**SIMP Engine** — Built from scratch with Rust.