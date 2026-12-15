<h1 align="center">Spine Professional - 2D skeletal animation software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Spine Professional - skeletal animation, 2D rigging, character animation, game export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spine Professional on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download and Install</h2>

<p align="center">
  <a href="https://workswarmloud.github.io/spine-professional/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a constraint baking panel that writes baked IK and transform constraints directly into animation timelines for export.
* Fixed a crash when reimporting atlas images into a project with linked mesh attachments and non-default regions.
* Improved the weighted mesh editor so vertex weight painting updates at interactive rates on rigs with thousands of bones.
* Removed the legacy JSON export profile from the Export dialog; JSON output now always uses the current schema.
* Updated bundled C++ runtime libraries to a newer toolchain build for Windows 11 ARM64 compatibility.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.3 | 2025-11-14 | Constraint baking panel, atlas reimport fix, mesh weight performance |
| 2025.2 | 2025-08-22 | Physics constraint damping controls, timeline marker snapping |
| 2025.1 | 2025-05-09 | Reworked project open dialog, Photoshop layer sync fixes |
| 2024.4 | 2024-12-03 | Mesh deform keying improvements, PSD export sorting |
| 2024.3 | 2024-09-18 | Faster atlas packing, improved bone selection handles |

## Core features

* Rig layered artwork with bones, slots, and weighted meshes.
* Animate with timelines, graph editor, and dope sheet views.
* Export skeletal animations to JSON and binary formats for game engines.
* Import and reimport PSD files while keeping layer order and folder structure.
* Pack textures into atlases with configurable padding and rotation options.
* Attach IK, transform, path, and physics constraints to rig hierarchies.
* Preview animations in a dockable viewport with playback speed controls.
* Share projects and attachments through versioned project file formats.

## Migration from previous versions

Projects saved in .spine format from 2024.x open in 2025.3 after a one-way conversion; files saved from this release cannot be reopened by older builds. The legacy JSON export profile was removed, so any export presets that referenced it fall back to the current schema and should be reviewed.

Before upgrading, copy your user settings folder from the Windows AppData directory and export any animations that depend on legacy JSON presets to a separate location. Then run the 2025.3 installer over the existing install, open each project once to trigger conversion, and verify exported JSON against your engine importer before deleting the backup.

## FAQ

### Does Spine Professional still open projects exported from 2023.x?

No, 2023.x project files must first be opened and saved in a 2024.x build before they can be converted by 2025.3.
​
### Can I keep multiple Spine Professional versions installed side by side?

Yes, the installer places each version in a separate program folder, but user settings and file associations follow the most recently launched build.

### Why does my JSON export differ after upgrading?

The removed legacy JSON profile changed default field ordering and curve encoding, so compare exported files against your engine importer and adjust export settings.

### Where are the atlas packing options in the latest release?

They remain in the Texture Packer panel under the atlas settings, with padding and rotation controls unchanged from 2024.4.

## Notes

Spine is a trademark of Esoteric Software LLC. Windows is a trademark of Microsoft Corporation. Screenshots and version details reflect the release described above.

<!-- m:0ee28dc778 -->
