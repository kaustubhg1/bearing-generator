# Bearing Generator

Generate a Conrad deep groove ball bearing in SolidCraft. Choose the ring dimensions and ball size, then print the two races and snap cage separately. The generator calculates the pitch circle, pocket count and spacing.

[Download the plugin](https://github.com/kaustubhg1/bearing-generator/releases/latest) · [Inspiration and assembly video](https://www.youtube.com/watch?v=NIIVZcgJWPs)

![Inner race, outer race and snap cage in print layout](bearing-generator/views/print.png)

## Install and use

1. In SolidCraft, open **Preferences → Plugins**. Install from GitHub using `kaustubhg1/bearing-generator`, or select the **bearing-generator-0.1.2.zip** release asset. Keep the ZIP intact.
2. Open an empty design. On the **Model** tab choose **Bearing Generator**. The command is also available under **Plugins**.
3. Enter dimensions in millimetres. Use **Assembled · show reference balls** to check the fit and count, or **Print layout** to set all three printable bodies on the bed with at least 4 mm between them.
4. Export the print layout as 3MF, or export each body as an STL. Supply loose balls of the specified diameter. For another size, undo the plugin operation and run it again, or use a new design.

The default example takes **nine 4 mm balls**. The [release](https://github.com/kaustubhg1/bearing-generator/releases/latest) includes the SolidCraft assembly and print layout.

## Size the bearing

| Input | Default | Measurement |
|---|---:|---|
| D | 40 mm | Outside diameter |
| d | 20 mm | Bore diameter |
| t_o | 3.9 mm | Radial thickness from the outside to the outer race shoulder |
| t_i | 3.9 mm | Radial thickness from the bore to the inner race shoulder |
| Ball diameter | 4 mm | Measured diameter of a loose ball |

Measure race thickness at the flat shoulder. The groove cuts into this thickness. The radial gap between shoulders is `(D − d) / 2 − t_i − t_o`. Aim for about **55% of the ball diameter**. The command checks that a ball can pass through the wide side as the inner ring shifts off centre, and that each race has material left behind its groove.

For example, with a 52 mm OD, 24 mm bore and 6 mm balls, try 5.7 mm outer and 5 mm inner thicknesses. The gap is 3.3 mm, giving a 37.3 mm pitch diameter and seven pockets.

## Tune for your printer

Each setting under **Print clearances** is a distance **per side**. Change one at a time and reprint a test fit.

| Setting | Default | When to change it |
|---|---:|---|
| Ball to race | 0.025 mm | Increase if the balls bind between the rings. The default reproduces R2.025 for a 4 mm ball and may be tight on a filament printer. |
| Ball to pocket | 0.18 mm | Increase if a seated ball rubs in its pocket. Pocket radius changes while the clip opening stays at 86% of ball diameter. |
| Cage to each race | 0.40 mm | Increase if the cage rubs a shoulder. Increasing by 0.05 mm makes the cage wall 0.10 mm thinner. |

For a looser race fit, try 0.15 mm ball-to-race clearance. With 4 mm balls this gives R2.15 mm grooves. Use a material that can flex at the cage slots. Check for first-layer flare and remove burrs before assembly.

## Adjust how the balls snap in

**Lip opening** is the full gap across the narrowest part of the rounded entrance, in millimetres. Use **Cage only · test fit** to print just the cage. Keep the ball diameter and ring dimensions the same as the original bearing.

| Setting for a 4 mm ball | Opening | Nominal movement per lip during centred insertion |
|---|---:|---:|
| 0 (automatic) | 3.44 mm | 0.28 mm |
| 3.60 | 3.60 mm | 0.20 mm |
| 3.80 | 3.80 mm | 0.10 mm |
| 4.00 | 4.00 mm | No snap retention |

If insertion is too tight, try **3.80 mm** for a 4 mm ball. Reduce the opening in small steps if the cage comes loose. For other sizes, enter a width between 75% and 100% of ball diameter. Zero scales the gap automatically to 86%. Wider openings reduce retention. The lip height adjusts as the opening changes.

Each pocket has a spherical seat blended into round lips with a radius of 9% of the ball diameter. The **Ball to pocket** setting changes the radius of the seat independently of the entrance width. The example below uses 4 mm balls, 0.18 mm radial clearance and 0.36 mm lip radii.

| 3.44 mm opening | 3.80 mm opening |
|---|---|
| ![Default opening](docs/detail.png) | ![Wider opening](docs/wide-fit.png) |

The two cage STLs on the [release page](https://github.com/kaustubhg1/bearing-generator/releases/latest) fit the default 40 × 20 mm design with nine 4 mm balls on a 30 mm pitch circle. Each filename gives the entrance width. The SC and 3MF files use the automatic opening.

## Assemble

1. Place the rings flat with the grooves at the same height. Slide the inner race to one side.
2. Feed the balls through the wide gap and cluster them along the open side. Re-centre the inner race, then space the balls evenly.
3. Align the cage openings with the balls and press the cage in axially. Check each clip and turn the rings by hand. See the [assembly video that inspired the design](https://www.youtube.com/watch?v=NIIVZcgJWPs).

| Slotted cage | Balls seated with the outer race hidden |
|---|---|
| ![Nine pockets and paired flex slots](docs/cage-detail.png) | ![Balls in the cage around the inner ring](docs/inside.png) |

## Geometry and checks

Each race uses a fully constrained, closed section revolved 360° about Z. A circular groove blends into tangent 45° flanks. Bearing width is 2.14 times ball diameter. The default width is 8.56 mm, the pitch diameter is 30 mm and the cage wall is 1.4 mm. Pocket count is a conservative estimate based on room to cluster the balls and room between clip slots. It is limited to 4–48.

Tested with SolidCraft 0.61.0. All 17 host tests passed. The default assembly has 12 closed bodies including the nine reference balls. SolidCraft measured zero overlaps. All three default clearances and a second set of 0.15 / 0.25 / 0.30 mm were checked in CAD. The sample 3MF has three closed meshes. The 3.80 mm entrance also passed the interference check. Physical print fit, friction, snap force, loading motion, wear and load capacity remain untested.

## Build from source

Use Python 3.9+, Rust stable via rustup and SolidCraft CLI 0.61.0. Put the CLI on PATH or set `SOLIDCRAFT_CLI` to the executable. The build script also checks the standard Windows installation path.

```sh
rustup target add --toolchain stable wasm32-unknown-unknown
python build.py
```

This compiles the WebAssembly component, runs the host checks and test cases, then verifies the release ZIP. For additional bearing types, add a module alongside `src/conrad.rs`, dispatch its command in `src/lib.rs`, and register the new entry in `bearing-generator/plugin.json`.

The [SolidCraft plugin guide](https://docs.solidcraft.io/dev/plugins.html) describes the host interface. The bundled [WIT contract](https://github.com/tangency-labs/solidcraft/blob/v0.61.0/crates/craft-plugin/wit/plugin.wit) is from SolidCraft 0.61.0 and is covered by [its MIT license](wit/LICENSE-MIT).
