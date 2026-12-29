# BBS — Blender but small

A mini, performance-first 3D editor inspired by Blender.

> **Goal:** deliver the core 3D modeling/viewing workflow in a tiny, fast, native **desktop** app (no web runtime).

## Language

This project is written **100% in [Blood](https://github.com/jkindrix/blood)** (`jkindrix/blood`) — a systems programming language focused on no hidden costs, explicit effects, and memory safety (generational references).

## Principles

- **Performance first** — low latency, high FPS, minimal memory overhead.
- **Small surface area** — only the essentials: viewport, mesh primitives, transforms, selection.
- **Native & simple** — no runtime bloat, predictable builds.
- **Hackable** — clear module boundaries so features stay easy to add or remove.

## Current status

Early Blood scaffold:
- Software renderer (framebuffer + depth buffer, Bresenham lines, flat-shaded solid triangles)
- Minimal math (`Vec3`, dot/cross/normalize, trig, rotate helpers)
- Mesh primitives (cube, plane) with vertices/edges/faces
- Simple scene/object composition with per-object transform (position + rotation)
- OBJ export (mesh -> `.obj`)
- Headless demo render that writes `bloodstudio_frame.ppm` and exports `bloodstudio_scene.obj`

## Roadmap (short-term)

- [ ] Interactive windowed viewport (platform layer via Blood FFI)
- [ ] Orbit/pan/zoom camera
- [ ] Basic object selection & transform gizmos (move/rotate/scale)
- [ ] Editable mesh data structure (verts/edges/faces)
- [ ] Primitive creation (cube, plane, UV sphere, cylinder)
- [ ] Solid/wireframe shading + depth buffer
- [ ] Import/export (OBJ)

## Build & run

Requires a Blood toolchain (see the Blood repo for setup; LLVM 18 is required by the reference toolchain).

```bash
# from src/
blood build main.blood -o bloodstudio
./bloodstudio
```

The demo renders a wireframe scene and writes `bloodstudio_frame.ppm`.

## Project layout

```
src/
  main.blood            # desktop app entry point / app loop
  math.blood            # Vec3 + math helpers
  mesh.blood            # mesh data + primitives (verts/edges/faces)
  renderer.blood        # software rasterizer (wireframe + solid + depth) + PPM output
  scene.blood           # simple scene/object composition
  export.blood          # OBJ export
  platform_win32.blood  # native desktop platform layer (Win32 target)
```

## License

MIT
