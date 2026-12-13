# Bearing Generator

Design printable **Conrad deep-groove** and **single-direction thrust** ball bearings in SolidCraft. Enter the outside diameter, bore and ball diameter. Bearing Generator sizes the races or washers, spaces the balls and builds a matching cage.

[Download the plugin](https://github.com/kaustubhg1/bearing-generator/releases/latest) · [Inspiration and assembly video](https://www.youtube.com/watch?v=NIIVZcgJWPs)

| Deep groove · outer race hidden | Thrust · upper washer hidden |
|---|---|
| ![Snap cage and inner race](images/inside.png) | ![Thrust cage seated over the balls](images/views/thrust-open.png) |

[Release notes](CHANGELOG.md) · [Thrust assembly](#thrust-ball-bearing) · [Deep-groove sizing](#deep-groove-ball-bearing)

## Quick start

1. In SolidCraft, open **Preferences → Plugins** and install or update `kaustubhg1/bearing-generator`. You can also install the `bearing-generator-0.3.4.zip` release asset.
2. In an empty design, select **Model → Bearing Generator** and choose a **Bearing Type**.
3. Enter **Outer diameter**, **Bore** and **Ball diameter**. Leave **Clearance Offset** at 0 for the original fit, or try **+0.10 mm** if the printed parts bind.
4. Choose **Assembly** for the three parts, **Assembly with balls** to check the fit, **Print layout** for a flat 3MF export, or **Cage only** for a test print.

To resize, undo the generation step or start a new design. Previously saved solids keep their dimensions.

## Inspect the preview

Choose **Assembly with balls** to see the rolling elements. Uncheck **Preview outer race** to inspect the radial cage, or **Preview upper washer** to look down into the thrust bearing. Hide the cage to see the grooves. Each race or washer has its own checkbox.

These controls sit below **Output**. They affect only the live preview. **Run** builds every part in the selected output, even if you hid it. **Cage only** always shows the cage. SolidCraft tints new geometry yellow during live preview. The **Bearing Type** menu shows full-color examples.

## Thrust ball bearing

| Assembled | Exploded |
|---|---|
| ![Both grooved washers enclosing the balls and cage](images/views/thrust-assembly.png) | ![Top washer, cage, balls and bottom washer in assembly order](images/thrust-exploded.png) |

The default 40 × 20 mm bearing has sixteen 4 mm balls on a 30 mm pitch circle and an assembled height of 8.08 mm. Each washer is 2.60 mm thick and the cage is 1.60 mm thick.

| Setting | How to use it |
|---|---|
| Clearance Offset | Adjusts groove and wide pocket clearance per side. At zero, these are 0.08 and 0.18 mm respectively. The narrow opening stays fixed. |
| Ball Count | Under **Advanced settings**, choose 0 for automatic spacing or enter a count in the displayed range (3–16 at the default size). |
| Washer thickness | Set both washers together. Zero sizes them automatically. |
| Cage opening diameter | Zero gives 95% of the ball diameter. For a 4 mm ball the default is 3.80 mm and the manual range is 3.40–3.92 mm. A smaller opening gives more overlap. |

### Print and assemble the thrust bearing

1. Choose **Print layout**. Both washer grooves face up. The narrow cage openings face the bed. Check that first-layer flare has not closed the openings.
2. Place the balls in the lower washer groove. Turn the cage over so its wide pockets face down and lower it onto the balls.
3. Fit the upper washer groove down. Check by hand that the washers rotate freely.

The narrow opening supports the cage on the balls. A revolved circular arc forms a concave seat in each pocket. For a 4 mm ball the arc radius is 3.20 mm. With the default 3.80 mm opening, the cage can settle about 0.09 mm onto the balls. Nominal contact is on a 3.90 mm circle about 0.19 mm below the rim. The gap at the rim is only about 0.004 mm in CAD, so layer lines and print tolerances can shift contact. Test the fit with **Cage only** before printing the full set.

![SolidCraft section of a seated 4 mm ball on the left and the curved cage surface on the right](images/thrust-seat.png)

## Deep groove ball bearing

| Assembly with balls | Print layout |
|---|---|
| ![Assembled deep-groove bearing](images/views/balls.png) | ![Races and snap cage ready for printing](images/views/print.png) |

### Parameter diagrams

The dimension and lip-opening diagrams use the default 40 × 20 mm bearing with 4 mm balls. The clearance section uses a **+0.20 mm** offset to make the gaps easier to see.

![Bearing face and section showing outer diameter, bore, ball diameter, ball count and both race thicknesses](images/parameters/bearing-dimensions.png)

![Section showing the three per-side clearances adjusted by Clearance Offset](images/parameters/bearing-clearances.png)

![Cage section showing the full opening between the retaining lips](images/parameters/bearing-lip-opening.png)

![SolidCraft previews of the four output options and a list of the advanced settings](images/parameters/bearing-output-settings.png)

### Size the bearing

For a 41 mm bearing, change just **Outer diameter** to **41**. The default 20 mm bore and 4 mm balls stay the same. Each race grows by 0.25 mm and the cage follows the new ball positions.

| Outer diameter | Bore | Ball size | Each race at the shoulder | Ball pitch diameter | Balls |
|---|---|---|---|---|---|
| 39 mm | 20 mm | 4 mm | 3.65 mm | 29.5 mm | 9 |
| 40 mm | 20 mm | 4 mm | 3.90 mm | 30.0 mm | 9 |
| 41 mm | 20 mm | 4 mm | 4.15 mm | 30.5 mm | 9 |

If the parts cannot fit, the form suggests a minimum outer diameter. For example, a 20 mm bore and 4 mm balls need at least 32.90 mm with the default clearances.

### Clearance Offset

Adjust all three running gaps from the main form. Enter the extra space **per side** in millimetres. A positive offset loosens the fit and a negative offset tightens it. The outer diameter, bore, ball diameter and snap opening stay as entered.

| Offset | Ball to race | Ball to pocket | Cage to each race |
|---|---:|---:|---:|
| 0 mm | 0.025 mm | 0.180 mm | 0.400 mm |
| +0.10 mm | 0.125 mm | 0.280 mm | 0.500 mm |
| +0.20 mm | 0.225 mm | 0.380 mm | 0.600 mm |

These examples use the default 4 mm balls. The form shows the resulting gaps and flags any that reach a limit. The offset accepts −0.35 to +0.50 mm. Each gap stops independently to preserve running space and material for the cage. For example, with a −0.05 mm offset the default race gap stops at 0.010 mm, while the other two gaps tighten by the full 0.05 mm.

If the balls are difficult to press in but roll freely once seated, adjust **Lip opening** instead. Keep the offset the same when printing a replacement cage for an existing bearing.

### Advanced settings

Turn on **Advanced settings** for ball count, manual race dimensions, lip opening and printer clearances. Turning it off restores automatic sizing and the default base gaps. Clearance Offset stays active in both modes.

**Ball Count** sets the number of evenly spaced pockets in the cage and the number of balls in **Assembly with balls**. Leave it at 0 for automatic sizing. The form shows the range for your dimensions, based on room to load the balls and space between the cage slots. For the default 40 × 20 mm bearing with 4 mm balls, choose 3 to 9. Use the same count when generating a replacement cage.

**Inner race** and **Outer race** measure radial thickness at the flat shoulders. Zero means automatic. Set just one thickness to move the ball path while the other ring adjusts. To keep both thicknesses fixed, enter both. For example, a 52 mm bearing with a 24 mm bore and 6 mm balls can use a 5 mm inner race and a 5.7 mm outer race.

### Tune for your printer

A **0.2 mm nozzle** is recommended for printing the bearing cage. A **0.4 mm nozzle** should also work.

The plugin adds Clearance Offset to each value under **Base clearances per side**. Leave the offset at 0 to adjust these gaps individually.

| Setting | Default | When to change it |
|---|---:|---|
| Ball to race | 0.025 mm | Increase if the balls bind between the rings. The default reproduces R2.025 for a 4 mm ball and may be tight on a filament printer. |
| Ball to pocket | 0.18 mm | Increase if a seated ball rubs in its pocket. The lip opening stays independent of this setting. |
| Cage to each race | 0.40 mm | Increase if the cage rubs a shoulder. A larger gap thins the cage wall until automatic sizing widens the shoulder gap. |

For a looser race fit, try 0.15 mm ball-to-race clearance. With 4 mm balls this gives R2.15 mm grooves. Use a material that can flex at the cage slots. Check for first-layer flare and remove burrs before assembly.

### Adjust how the balls snap in

**Lip opening** is the full gap across the narrowest part of the rounded entrance, in millimetres. Use **Cage only** to print just the cage. Keep the ball diameter and ring dimensions the same as the original bearing.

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
| ![Default opening](images/detail.png) | ![Wider opening](images/wide-fit.png) |

The two cage STLs on the [release page](https://github.com/kaustubhg1/bearing-generator/releases/latest) fit the default 40 × 20 mm design with nine 4 mm balls on a 30 mm pitch circle. Each filename gives the entrance width. The SC and 3MF files use the automatic opening. The 41 mm example has a different pitch circle and needs its own cage.

### Assemble

1. Place the rings flat with the grooves at the same height. Slide the inner race to one side.
2. Feed the balls through the wide gap and cluster them along the open side. Re-centre the inner race, then space the balls evenly.
3. Align the cage openings with the balls and press the cage in axially. Check each clip and turn the rings by hand. See the [assembly video that inspired the design](https://www.youtube.com/watch?v=NIIVZcgJWPs).

| Slotted cage | Balls seated with the outer race hidden |
|---|---|
| ![Nine pockets and paired flex slots](images/cage-detail.png) | ![Balls in the cage around the inner ring](images/inside.png) |

## Geometry and checks

Each race uses a fully constrained, closed section revolved 360° about Z. A circular groove blends into tangent 45° flanks. Bearing width is 2.14 times ball diameter. The default width is 8.56 mm, the pitch diameter is 30 mm and the cage wall is 1.4 mm. Automatic ball count is a conservative estimate based on room to cluster the balls and room between clip slots. It is limited to 4–48.

Tested with SolidCraft 0.61.0. All 50 host tests passed, including resizing to 39 and 41 mm, changing the bore or ball size, and resetting manual values. The default radial assembly has 12 closed bodies including the nine reference balls. SolidCraft measured zero overlaps. All three default clearances and a second set of 0.15 / 0.25 / 0.30 mm were checked in CAD. The 40 and 41 mm print layouts each have three closed meshes. The 3.80 mm entrance also passed the interference check. The default thrust assembly has 19 closed bodies with no overlaps. The preview controls were checked separately from Run. Physical print fit, friction, snap force, loading motion, wear and load capacity remain untested.

## Build from source

Use Python 3.9+, Rust stable via rustup and SolidCraft CLI 0.61.0. Put the CLI on PATH or set `SOLIDCRAFT_CLI` to the executable. The build script also checks the standard Windows installation path.

```sh
rustup target add --toolchain stable wasm32-unknown-unknown
python build.py
```

This compiles the WebAssembly component, runs the host checks and test cases, then verifies the release ZIP. For additional bearing types, add a module alongside `src/conrad.rs`, extend the type selector in `src/lib.rs`, and add its fields to the shared command in `bearing-generator/plugin.json`.

The [SolidCraft plugin guide](https://docs.solidcraft.io/dev/plugins.html) describes the host interface. The bundled [WIT contract](https://github.com/tangency-labs/solidcraft/blob/v0.61.0/crates/craft-plugin/wit/plugin.wit) is from SolidCraft 0.61.0 and is covered by [its MIT license](wit/LICENSE-MIT).

## License

Bearing Generator is licensed under [Apache 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.
