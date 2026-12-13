# Bearing Generator release notes

## 0.3.3 · 13 December 2026

### Added

- Choose **Thrust Ball Bearing** in the existing Bearing Generator command. It builds two grooved washers and a chamfered cage. The default 40 × 20 mm bearing uses sixteen 4 mm balls.
- Set washer thickness, ball count and cage opening diameter in **Advanced settings**. The opening defaults to 95% of the ball diameter so the cage rests on the balls. The wider pocket follows Clearance Offset independently.
- Toggle each race or washer and the cage below **Output**. For a quick inspection, choose **Assembly with balls** and uncheck **Preview outer race** or **Preview upper washer**.
- See the new exploded view, open assembly and pocket section in the [illustrated guide](https://github.com/kaustubhg1/bearing-generator#thrust-ball-bearing). The release includes a thrust assembly in SC format and a print layout in 3MF format.

### Changed

- Both bearing types share one dialog. Deep groove remains the default and existing scripts keep their command ID.
- The thrust print layout places both grooves up and the narrow cage openings on the bed. For assembly, flip the cage so the wide openings face the balls.
- Preview visibility leaves **Run** and print output unchanged. The type selector shows full-color examples. SolidCraft controls the yellow tint in the live viewport.
- All source artwork now lives in the images folder. The build packages dialog artwork automatically.

Update Bearing Generator in **Preferences → Plugins** or install the attached bearing-generator-0.3.3.zip. Existing designs keep their dimensions. Print fit and load capacity have not been tested.

[Conrad inspiration and assembly video](https://www.youtube.com/watch?v=NIIVZcgJWPs)
