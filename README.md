# BloodStudio

A mini, performance-first 3D editor inspired by Blender - built as a **native desktop app** (no web runtime).

> **Goal:** deliver the core 3D modeling/viewing workflow in a tiny, fast, native desktop app.

## Language

This project is written **100% in [Blood](https://github.com/jkindrix/blood)** (jkindrix/blood) - a systems programming language focused on no hidden costs, explicit effects, and memory safety (generational references).

## Principles

- **Performance first** - low latency, high FPS, minimal memory overhead.
- **Small surface area** - only the essentials: viewport, mesh primitives, transforms, selection.
- **Native desktop** - real desktop app target (Win32 platform layer), no Electron/webview.
- **Hackable** - clear module boundaries so features stay easy to add or remove.

## Current status

Early Blood scaffold:
- Desktop app entry + render loop (main.blood) with platform config
- Software renderer: framebuffer + depth buffer, Bresenham lines, flat-shaded solid triangles + wire overlay
- Minimal math: Vec3, dot/cross/normalize, trig, rotation helpers
- Mesh primitives: cube, plane, UV sphere, cylinder (vertices/edges/faces)
- Scene/object composition with per-object transform (position + rotation)
- Orbit camera helper
- Editor axis gizmo for selected object
- Desktop UI layout model (outliner/viewport/properties)
- Basic editor state (object/edit mode, selection)
- Platform-agnostic input command layer (orbit/select/move/rotate/toggles/quit) for desktop event mapping
- Win32 keymap (VK -> command) for desktop input
- OBJ export/import (.obj)
- Simple scene snapshot format (.bscene) with save/load
- Native platform layer stub for Win32 desktop target (platform_win32.blood)
- Real Win32 window+present module (win32_app.blood, bridge FFI)
- Native Win32 entry point (main_win32.blood) with real window create/show/render/present/input loop (seed-check passes)
- Note: Windows bootstrap lood.exe currently crashes on ridge "C" parsing; seed compiler typechecks the Win32 path. Build/run blocked until bridge codegen works on Windows target.
- BGRA bitmap preparation path for Win32 DIB present (present.blood)
- Demo output: loodstudio_frame.ppm + loodstudio_scene.obj

## Roadmap (short-term)

- [ ] Win32 window + real-time viewport presentation (FFI bridge)
- [ ] Orbit/pan/zoom camera
- [ ] Basic object selection & transform gizmos (move/rotate/scale)
- [ ] Editable mesh data structure (verts/edges/faces)
- [ ] More primitives (UV sphere, cylinder, cone)
- [ ] Import/export improvements (OBJ import, scene save)
- [ ] Input handling (mouse/keyboard) for editor interaction

## Build & run

Requires a Blood toolchain (see [jkindrix/blood](https://github.com/jkindrix/blood)).

`ash
# from src/
blood build main.blood -o bloodstudio
./bloodstudio
`

Current demo renders a solid+wireframe scene and writes loodstudio_frame.ppm and loodstudio_scene.obj.

> Note: the Win32 FFI bridge is staged in platform_win32.blood; full native window wiring depends on stable bridge/FFI support in the active toolchain.

## Project layout

`	ext
src/
  main.blood            # desktop app entry point / app loop (typecheck-safe)
  main_win32.blood      # native Win32 window entry (bridge path)
  app.blood             # app lifecycle state
  math.blood            # Vec3 + math helpers
  mesh.blood            # mesh data + primitives (verts/edges/faces)
  renderer.blood        # software rasterizer (wireframe + solid + depth) + PPM output
  viewport.blood        # viewport/render-target abstraction (desktop)
  present.blood         # BGRA bitmap prep for Win32 DIB presentation
  scene.blood           # scene/object composition
  camera.blood          # orbit camera helper
  editor.blood          # editor state / selection
  input.blood           # platform-agnostic desktop input commands
  export.blood          # OBJ export
  import.blood          # OBJ import (minimal parser)
  ui.blood              # desktop panel layout model (outliner/viewport/properties)
  keymap.blood          # Win32 virtual-key -> command mapping
  platform_win32.blood  # native desktop platform layer (Win32 target, safe stub)
  win32_app.blood       # real Win32 window + DIB present path (bridge FFI)
`

## License

MIT