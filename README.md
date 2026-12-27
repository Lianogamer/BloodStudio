# BBS — Blender but small

A mini, performance-first 3D editor inspired by Blender.

> **Goal:** deliver the core 3D modeling/viewing workflow in a tiny, fast, native app.

## Principles

- **Performance first** — low latency, high FPS, minimal memory overhead.
- **Small surface area** — only the essentials: viewport, mesh primitives, transforms, selection.
- **Native & simple** — Rust, minimal dependencies, predictable builds.
- **Hackable** — clear module boundaries so features stay easy to add or remove.

## Current status

Early scaffold:
- Software-rendered 3D viewport (wireframe) to validate the core loop.
- Minimal math (`Vec3`, `Mat4`) and mesh primitives.
- Window/input via `minifb` for a lightweight, dependency-light base.

## Roadmap (short-term)

- [ ] Interactive orbit/pan/zoom camera
- [ ] Basic object selection & transform gizmos (move/rotate/scale)
- [ ] Editable mesh data structure (verts/edges/faces)
- [ ] Primitive creation (cube, plane, UV sphere, cylinder)
- [ ] Solid/wireframe shading + depth buffer
- [ ] Import/export (OBJ)

## Build & run

Requires a Rust toolchain (`stable`).

```bash
cargo run --release
```

## Project layout

```
src/
  main.rs      # app loop & input
  math.rs      # Vec3 / Mat4
  mesh.rs      # mesh data + primitives
  renderer.rs  # software rasterizer / wireframe
```

## License

MIT
