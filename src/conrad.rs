use super::{invalid, run, Result};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_1_SQRT_2, PI};

const INNER: &str = "Inner race";
const OUTER: &str = "Outer race";
const CAGE: &str = "Ball cage";

struct Bearing {
    outside: f64,
    bore: f64,
    pitch: f64,
    gap: f64,
    offset: f64,
    limited: Vec<&'static str>,
    groove: f64,
    ball: f64,
    width: f64,
    wall: f64,
    pocket: f64,
    opening: f64,
    count: usize,
    max_count: usize,
}

impl Bearing {
    fn size(p: &Value) -> Result<Self> {
        let number = |key: &str, default: f64| -> Result<f64> {
            match p.get(key) {
                None => Ok(default),
                Some(v) => v
                    .as_f64()
                    .filter(|x| x.is_finite() && *x > 0.0)
                    .ok_or_else(|| invalid(key, "Enter a positive dimension in mm.")),
            }
        };
        let outside = number("D", 40.)? / 2.;
        let bore = number("d", 20.)? / 2.;
        let ball = number("ball", 4.)?;
        // All three fits are radial. Keep the nominal bore, OD and lip width
        // independent of print compensation. Report any clipped values to the UI.
        let offset = p["clearance_offset"].as_f64().unwrap_or(0.);
        let mut limited = Vec::new();
        let mut adjust = |name: &'static str, base: f64, low: f64, high: f64| {
            let requested = base + offset;
            let applied = requested.clamp(low, high);
            if (applied - requested).abs() > 1e-9 {
                limited.push(name);
            }
            applied
        };
        let race = adjust("race", number("clearance", 0.025)?, 0.01, 0.35);
        let groove = ball / 2. + race;
        let width = 2.14 * ball;
        let min_wall = (0.20 * ball).max(0.8);
        let max_gap = (0.67 * ball).min(2. * groove * FRAC_1_SQRT_2 - 0.1);
        let base_side = number("cage_clearance", 0.4)?;
        let max_side = (max_gap - min_wall) / 2.;
        if base_side > max_side + 1e-9 {
            return Err(invalid(
                "cage_clearance",
                format!(
                    "Cage wall is too thin. Set cage clearance to {:.2} mm or less.",
                    (max_side * 100. + 1e-9).floor() / 100.
                ),
            ));
        }
        let base_pocket = number("pocket_clearance", 0.18)?;
        let max_pocket = 0.12 * ball;
        if base_pocket > max_pocket + 1e-9 {
            return Err(invalid(
                "pocket_clearance",
                format!(
                "Use at most {max_pocket:.3} mm pocket clearance to leave material at the clips."),
            ));
        }
        let allowance = adjust("pocket", base_pocket, 0.01, max_pocket);
        // A shoulder thickness of zero lets the corresponding ring follow the
        // envelope. One pinned wall fixes the pitch, two also fix the gap.
        let inner = p["t_i"].as_f64().unwrap_or(0.);
        let outer = p["t_o"].as_f64().unwrap_or(0.);
        let span = outside - bore;
        let pinned = inner > 0. && outer > 0.;
        let fixed_gap = span - inner - outer;
        // A pinned pair cannot widen its shoulders to accommodate extra cage play.
        let side_limit = if pinned {
            ((fixed_gap - min_wall) / 2.).clamp(0.05, max_side)
        } else {
            max_side
        };
        if pinned && base_side > side_limit + 1e-9 {
            return Err(invalid(
                "t_o",
                "Set one race thickness to 0 to make room for the cage.",
            ));
        }
        let side = adjust("cage", base_side, 0.05, side_limit);
        let min_gap = (0.54 * ball).max(min_wall + 2. * side);
        let auto_gap = (0.55 * ball).max(min_gap);
        let gap = if pinned { fixed_gap } else { auto_gap };
        if gap < min_gap - 1e-9 || gap > max_gap + 1e-9 {
            return Err(invalid("t_o","These race thicknesses do not fit. Turn off Advanced settings or set both race values to 0."));
        }
        let wall = gap - 2. * side;
        // Keep printable material behind each groove. On a small bore the
        // pitch may need to move outward to leave room for four sets of clips.
        let depth = groove + (0.3 * ball).max(1.2);
        let min_pitch = (4. * 1.05 * ball / 2.6).max(1.10 * ball / FRAC_1_SQRT_2 + wall / 2.);
        let lowest = (bore + depth).max(min_pitch);
        let highest = outside - depth;
        if highest + 1e-9 < lowest {
            let minimum = ((lowest + depth) * 200. - 1e-7).ceil() / 100.;
            return Err(invalid(
                "D",
                format!(
                    "Use an outer diameter of at least {minimum:.2} mm, or reduce the bore or ball size."
                ),
            ));
        }
        let pitch = if inner > 0. {
            bore + inner + gap / 2.
        } else if outer > 0. {
            outside - outer - gap / 2.
        } else {
            ((bore + outside) / 2.).max(lowest)
        };
        if pitch < lowest - 1e-9 || pitch > highest + 1e-9 {
            if inner > 0. && outer > 0. {
                return Err(invalid("t_i","The groove would leave too little wall. Set both race values to 0 for automatic sizing."));
            }
            let (key, name) = if inner > 0. {
                ("t_i", "Inner")
            } else {
                ("t_o", "Outer")
            };
            return Err(invalid(key,format!(
                "Set {name} race to 0 for automatic sizing. The selected thickness leaves too little room.")));
        }
        let pocket = ball / 2. + allowance;
        // Use a full diametral measurement here, independent of radial clearances.
        // A zero value selects automatic scaling when the ball size changes.
        let requested = match p.get("lip_opening") {
            None => 0.,
            Some(value) => value.as_f64().filter(|v| v.is_finite()).ok_or_else(|| {
                invalid(
                    "lip_opening",
                    "Enter a width in mm, or 0 for automatic sizing.",
                )
            })?,
        };
        let opening = if requested == 0. {
            0.86 * ball
        } else {
            requested
        };
        if opening < 0.75 * ball - 1e-9 || opening > ball {
            return Err(invalid("lip_opening", format!(
                "Lip opening must be {:.3} to {ball:.3} mm for this ball. Use 0 for automatic ({:.3} mm).",
                0.75*ball, 0.86*ball)));
        }
        // Allocate less than half the pitch circle to the loading cluster.
        // Limit count again at the inner cage surface so adjacent slots never meet.
        let load = (2.6 * pitch / (1.05 * ball) + 1e-10).floor() as usize;
        let spacing =
            (PI / (1.10 * ball / (pitch - wall / 2.)).min(1.).asin() + 1e-10).floor() as usize;
        let max_count = load.min(spacing).min(48);
        if max_count < 4 {
            return Err(invalid("D","Pitch circle too small for four pockets. Increase D and d together or reduce ball size."));
        }
        let requested_count = p["ball_count"].as_u64().unwrap_or(0);
        let count = match requested_count {
            0 => max_count,
            3..=48 if requested_count <= max_count as u64 => requested_count as usize,
            _ => return Err(invalid(
                "ball_count",
                format!("Use 0 for automatic sizing or choose 3 to {max_count} balls for these dimensions."),
            )),
        };
        Ok(Self {
            outside,
            bore,
            pitch,
            gap,
            offset,
            limited,
            groove,
            ball,
            width,
            wall,
            pocket,
            opening,
            count,
            max_count,
        })
    }

    fn inner_wall(&self) -> f64 {
        self.pitch - self.gap / 2. - self.bore
    }
    fn outer_wall(&self) -> f64 {
        self.outside - self.pitch - self.gap / 2.
    }

    fn race(&self, body: &str, back: f64, sign: f64) -> Result<()> {
        let h = self.width / 2.;
        let r = self.groove;
        let a = r * FRAC_1_SQRT_2;
        let shoulder = self.pitch + sign * self.gap / 2.;
        let tangent = self.pitch + sign * a;
        let transition = 2. * a - self.gap / 2.;
        let sketch = format!("{body} section");
        run("sketch.create", json!({"name":sketch,"plane":"YZ"}))?;
        let line = run(
            "sketch.line",
            json!({"points":[
            [tangent,a],[shoulder,transition],[shoulder,h],[back,h],
            [back,-h],[shoulder,-h],[shoulder,-transition],[tangent,-a]
        ],"infer":false}),
        )?;
        let arc = run(
            "sketch.arc.three_point",
            json!({"start":[tangent,-a],
            "through":[self.pitch+sign*r,0.],"end":[tangent,a]}),
        )?;
        Self::finish_profile(&[line, arc])?;
        run(
            "solid.revolve",
            json!({"name":format!("Revolve {body}"),"sketch":sketch,
            "axis":"Z","operation":"new","body_name":body}),
        )?;
        Ok(())
    }

    fn finish_profile(curves: &[Value]) -> Result<()> {
        let mut ids = Vec::new();
        for reply in curves {
            let curves = reply["created"]["curves"]
                .as_array()
                .ok_or_else(|| invalid("profile", format!("Missing curve IDs in {reply}")))?;
            ids.extend(curves.iter().cloned());
        }
        run(
            "sketch.constraint.fix",
            json!({"entities":ids,"fixed":true}),
        )?;
        let solved = run("sketch.solve", json!({}))?;
        if solved["dof"] != 0 {
            return Err(invalid(
                "profile",
                format!("Section did not fully constrain: {solved}"),
            ));
        }
        run("sketch.finish", json!({}))?;
        Ok(())
    }

    // Revolve a spherical cavity and a tangent circular lead-in in one cut.
    // The two arcs meet on the line joining their centres. Their radii sum
    // to the centre distance, so changing the allowance keeps tangency.
    fn round_seat(&self, lip: f64, z: f64) -> Result<()> {
        let radius = self.pocket;
        let throat = self.opening / 2.;
        let centre = throat + lip;
        let scale = radius / (radius + lip);
        let contact = [centre * scale, z * scale];
        let sketch = "Rounded seat section";
        run(
            "sketch.create",
            json!({"name":sketch,"plane":"YZ","offset":self.pitch}),
        )?;
        let back = run(
            "sketch.line",
            json!({"points":[
            [centre,z+lip],[0.,z+lip],[0.,-radius]],"infer":false}),
        )?;
        let seat = run(
            "sketch.arc.three_point",
            json!({
            "start":[0.,-radius],"through":[radius,0.],"end":contact}),
        )?;
        let rim = run(
            "sketch.arc.three_point",
            json!({
            "start":contact,"through":[throat,z],"end":[centre,z+lip]}),
        )?;
        Self::finish_profile(&[back, seat, rim])?;
        run(
            "solid.revolve",
            json!({"name":"Ball seat","sketch":sketch,
            "axis":{"origin":[self.pitch,0,0],"dir":[0,0,1]},
            "operation":"cut","targets":[CAGE]}),
        )?;
        Ok(())
    }

    fn cage(&self) -> Result<()> {
        let b = self.ball;
        let x = self.pitch;
        let w = self.wall;
        let base = -0.9 * b;
        let lip = 0.09 * b;
        let lip_z = ((self.pocket + lip).powi(2) - (self.opening / 2. + lip).powi(2)).sqrt();
        // Run the cutter slightly above the stock to avoid a coincident face.
        let top = lip_z + 0.98 * lip;
        run(
            "solid.cylinder",
            json!({"name":"Cage outside","body_name":CAGE,
            "base":[0,0,base],"radius":x+w/2.,"height":top-base,"operation":"new"}),
        )?;
        run(
            "solid.cylinder",
            json!({"name":"Cage bore","base":[0,0,base-1.],
            "radius":x-w/2.,"height":top-base+2.,"operation":"cut","targets":[CAGE]}),
        )?;
        self.round_seat(lip, lip_z)?;
        // Move slots outward for oversized pockets to preserve the clip web.
        // Even at the limit, their outer edges stay within the 1.10*b spacing budget.
        let relief = 0.9 * b + (self.pocket - 0.59 * b).max(0.);
        for (name, y) in [("Left relief", -relief), ("Right relief", relief)] {
            run(
                "solid.box",
                json!({"name":name,"corner":[x-1.25*b,y-0.085*b,-0.48*b],
                "length":2.*b,"width":0.17*b,"height":top+0.6*b,"operation":"cut","targets":[CAGE]}),
            )?;
        }
        run(
            "solid.pattern.circular",
            json!({"name":"Snap pockets","axis":"Z","count":self.count,
            "features":["Ball seat","Left relief","Right relief"],"participants":[CAGE]}),
        )?;
        run(
            "appearance.assign",
            json!({"bodies":[CAGE],"color":"#285BBA"}),
        )?;
        Ok(())
    }
    fn references(&self) -> Result<()> {
        run(
            "solid.sphere",
            json!({"name":"Reference ball","body_name":"Ball 1",
            "center":[self.pitch,0,0],"diameter":self.ball,"operation":"new"}),
        )?;
        run(
            "solid.pattern.circular",
            json!({"name":"Rolling elements","axis":"Z",
            "count":self.count,"bodies":["Ball 1"],"body_name_template":"Ball {i}","body_name_start":2}),
        )?;
        let names: Vec<_> = (1..=self.count).map(|i| format!("Ball {i}")).collect();
        run(
            "appearance.assign",
            json!({"bodies":names,"color":"#A1ABBA","pbr":{"metallic":0.9,"roughness":0.2,"dielectric_ior":1.5}}),
        )?;
        Ok(())
    }
    fn place(&self) -> Result<()> {
        let h = self.width / 2.;
        for (body, x, z) in [
            (OUTER, 0., h),
            (INNER, -self.outside - self.pitch - 4., h),
            (
                CAGE,
                self.outside + self.pitch + self.wall / 2. + 4.,
                0.9 * self.ball,
            ),
        ] {
            run(
                "solid.move",
                json!({"name":format!("Place {body}"),"bodies":[body],"translate":[x,0,z]}),
            )?;
        }
        Ok(())
    }
}

// The form and the CAD command use the same calculations. Only the latter edits the document.
pub fn hints(p: &Value) -> Value {
    match Bearing::size(p) {
        Ok(b) => {
            let mut patch = json!({"ball":{"hint":format!("{} balls · Bearing width {:.2} mm",b.count,b.width)}});
            let notice = if b.limited.is_empty() {
                String::new()
            } else {
                format!(" · At limit: {}", b.limited.join(", "))
            };
            patch["clearance_offset"] = json!({"hint":format!(
                "Race {:.3} · Pocket {:.3} · Cage {:.3} mm per side{}",
                b.groove-b.ball/2., b.pocket-b.ball/2., (b.gap-b.wall)/2., notice)});
            if p["advanced"] == true {
                patch["ball_count"] = json!({"hint":format!(
                    "0 uses {} balls automatically. Manual range is 3 to {}.",
                    b.max_count, b.max_count)});
                patch["lip_opening"] = json!({"hint":if b.opening >= b.ball {
                    "No snap retention at this width.".to_string()
                } else {format!("Opening {:.2} mm · 0 for automatic",b.opening)}});
                for (key, val) in [("t_i", b.inner_wall()), ("t_o", b.outer_wall())] {
                    if p[key].as_f64().unwrap_or(0.) == 0. {
                        patch[key] = json!({"hint":format!("Auto · {val:.2} mm")});
                    }
                }
            }
            patch
        }
        Err(super::PluginError::InvalidInput(f)) => json!({(f.field):{"hint":f.reason}}),
        Err(_) => json!({}),
    }
}

pub fn generate(p: &Value) -> Result<Value> {
    let b = Bearing::size(p)?;
    let layout = p["layout"].as_str().unwrap_or("assembly");
    let existing = run("inspect.measure", json!({"names_only":true}))?;
    if existing["bodies"].as_array().is_some_and(|v| !v.is_empty()) {
        return Err(invalid(
            "layout",
            "Open a new design or undo the previous bearing, then run Bearing Generator again.",
        ));
    }
    if layout != "cage" {
        b.race(INNER, b.bore, -1.)?;
        b.race(OUTER, b.outside, 1.)?;
        run(
            "appearance.assign",
            json!({"bodies":[INNER,OUTER],"color":"#E5E9EA"}),
        )?;
    }
    b.cage()?;
    match layout {
        "balls" => b.references()?,
        "print" => b.place()?,
        "cage" => {
            run(
                "solid.move",
                json!({"name":"Place cage on bed","bodies":[CAGE],
                "translate":[0,0,0.9*b.ball]}),
            )?;
        }
        "assembly" => (),
        _ => return Err(invalid("layout", "Choose assembly, balls, print or cage.")),
    }
    Ok(
        json!({"balls":b.count,"ball_diameter":b.ball,"pitch_diameter":2.*b.pitch,
        "clearance_offset":b.offset,"limited_gaps":b.limited,
        "race_clearance":b.groove-b.ball/2.,"pocket_clearance":b.pocket-b.ball/2.,
        "t_i":b.inner_wall(),"t_o":b.outer_wall(),"width":b.width,"groove_radius":b.groove,"shoulder_gap":b.gap,"cage_wall":b.wall,
        "side_clearance":(b.gap-b.wall)/2.,"pocket_radius":b.pocket,"lip_radius":0.09*b.ball,"opening":b.opening,"layout":layout}),
    )
}
