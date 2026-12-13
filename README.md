<h1 align="center">Superslicer - Resin Slicing and Model Prep on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6f42c1?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Superslicer - resin slicing, support generation, model hollowing, STL repair</i></p>

<p align="center"><img src="./assets/cover.png" alt="Superslicer on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Open Install Guide</h2>

<p align="center">
  <a href="https://bettycosta.github.io/superslicer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Superslicer

Superslicer is an open-source slicing application maintained by the SuperSlicer project. It converts STL and 3MF models into layer-based print files, with dedicated tools for support generation, hollowing, and mesh repair targeting resin printers on Windows.
​
## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 4 GB | 16 GB |
| GPU | OpenGL 2.0 capable card | OpenGL 3.3 with 2 GB VRAM |
| Storage | 500 MB free | 2 GB SSD free space |
| Slicer format | STL, OBJ, 3MF import | 3MF with embedded supports |

## Recipes

### Recipe 1: Import and repair a broken STL mesh

Fix non-manifold edges and holes before slicing so the model prints solid.

1. Open File > Import and select the STL file.
2. Right-click the model and choose Repair Mesh.
3. Review the highlighted defects in the repair dialog and apply the fix.
4. Confirm the model shows closed volume in the object properties panel.

**Gotcha:** Aggressive hole filling can bridge intended cavities, so check thin walls visually after repair.

### Recipe 2: Hollow a solid model for resin printing

Reduce resin use and suction forces by shelling a closed mesh.

1. Select the model and open the Hollowing tool from the right toolbar.
2. Set wall thickness to 1.5 to 2.0 mm and confirm the shell preview.
3. Add at least two drain holes on the underside or hidden faces.
4. Apply the hollow operation and verify wall uniformity in the cross-section view.

**Gotcha:** Drain holes placed on detail faces leave visible marks, so reposition them before slicing.

### Recipe 3: Generate automatic supports for a miniature
​
Build a support structure that holds overhangs without scarring the surface.

1. Switch to the Support tab and enable support generation.
2. Set contact tip diameter to 0.4 mm and choose the auto-place option.
3. Run Generate Supports and inspect every red overhang marker.
4. Manually delete or add supports where the automatic result missed geometry.

**Gotcha:** Auto-placement often over-supports recessed details, so review undercuts before committing.

### Recipe 4: Add manual supports to a specific overhang

Place a single support exactly where the automatic pass missed.

1. Enter the support editing mode and select the Add Support brush.
2. Click the overhang surface at the point needing contact.
3. Drag the base of the new support to a stable spot on the build plate.
4. Set the contact tip size in the support properties panel.

**Gotcha:** Manual supports ignore island detection, so run the island check afterward.

### Recipe 5: Slice the plate and export for a resin printer

Produce a printable file and confirm layer exposure settings.

1. Select the resin printer profile in the printer dropdown.
2. Open Print Settings and verify layer height, exposure time, and lift speed.
3. Click Slice and scroll through the layer preview for defects.
4. Export the sliced file and save it to removable media or the printer folder.

**Gotcha:** A profile copied from another printer carries wrong exposure values, so confirm them per resin.

### Recipe 6: Arrange multiple models on the build plate

Fit several parts on one plate without overlaps or support collisions.

1. Import all models and open the Arrange tool.
2. Set spacing to at least 3 mm between parts.
3. Run Auto Arrange and inspect the result in the plate view.
4. Rotate any part that sits at a steep unsupported angle and re-run supports.

**Gotcha:** Auto Arrange ignores support geometry, so overlapping support trees can still occur.

## FAQ

### How do I change the layer height for a resin print?

Open Print Settings, go to the Layers and Perimeters tab, and edit the Layer Height field. Resin printers usually use 0.025 to 0.05 mm depending on the resin.

### Why does my model show red islands after slicing?

Red islands mark areas with no connection to the build plate or prior layers. Add supports under those regions or rotate the model before slicing again.

### Can Superslicer open 3MF files with multiple objects?

Yes. Importing a 3MF places each object on the plate separately, and you can select individual parts for repairs, hollowing, or supports.

### How do I save and reuse a support profile?

Configure supports, then use the profile save option in the support settings dropdown. The saved profile appears in the same list for future projects.

## Notes

Superslicer is an open-source project distributed under the GNU Affero General Public License. Windows, STL, OBJ, and 3MF are referenced as formats and platforms only. Product names and trademarks belong to their respective owners.

<!-- m:4b8211505f -->

