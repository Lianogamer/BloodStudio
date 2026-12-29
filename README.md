# BloodStudio

**BloodStudio** is a mini, performance-first 3D editor inspired by Blender's core ideas, but much smaller and focused. It is a **real native desktop app project**, not a web app.

> **Migration in progress:** BloodStudio is being migrated to **anomalyco/blood** (`dev`) syntax/toolchain (`package.blood` + `namespace` style, checked with `blood check`). Legacy jkindrix-blood sources are kept outside the repo at `C:\Users\Liam\Documents\BloodStudio_legacy_jkindrix` for reference during porting.

## Current status
- **Active language/runtime:** [anomalyco/blood](https://github.com/anomalyco/blood)
- Native desktop direction (real OS window target, Win32 path planned)
- Anomalyco-blood baseline compiles and runs (`blood run`) and renders a frame (`bloodstudio_frame.ppm`)

## Roadmap
- [x] Anomalyco/blood package setup (`package.blood`)
- [x] Baseline render/frame output running on anomalyco/blood
- [ ] Port full editor modules (scene/mesh/renderer/camera/input/export) to anomalyco/blood syntax
- [ ] Native Win32 window + present loop on anomalyco/blood
- [ ] Viewport interaction (selection, gizmos, picking)
- [ ] OBJ import/export + scene save/load
- [ ] Performance passes

## Build / Run (anomalyco/blood)
```powershell
cd "C:\Users\Liam\Documents\BloodStudio"
& "C:\Users\Liam\.blood\bin\blood.exe" check
& "C:\Users\Liam\.blood\bin\blood.exe" run
```

## Blood compiler notes
- **Active toolchain:** anomalyco/blood (`C:\Users\Liam\Documents\blood-anomalyco`, `dev`, monitored every 10 min)
- **Installed compiler:** `C:\Users\Liam\.blood\bin\blood.exe` (anomalyco/blood v0.0.26 Windows release)
- Legacy bootstrap (jkindrix/blood) kept for reference: `C:\Users\Liam\Documents\blood-toolchain` / `C:\Users\Liam\.cargo\bin\blood.exe`

## Layout
```text
BloodStudio/
├─ package.blood
├─ src/
│  ├─ main.blood          # anomalyco/blood entry (baseline renderer/frame export)
│  └─ math.blood          # math module (anomalyco namespace)
└─ README.md
```