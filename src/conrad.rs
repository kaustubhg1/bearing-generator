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
    groove: f64,
    ball: f64,
    width: f64,
    wall: f64,
    pocket: f64,
    count: usize,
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
        let ti = number("t_i", 3.9)?;
        let to = number("t_o", 3.9)?;
        let ball = number("ball", 4.)?;
        let groove = ball / 2. + number("clearance", 0.025)?;
        let gap = outside - bore - ti - to;
        let pitch = bore + ti + gap / 2.;
        let width = 2.14 * ball;
        // Both shoulders must clear a ball when the inner ring is offset.
        // A nonzero straight tangent is required between the arc and each land.
        let min_gap = 0.54 * ball;
        let max_gap = (0.67 * ball).min(2. * groove * FRAC_1_SQRT_2 - 0.1);
        if gap + 1e-9 < min_gap || gap > max_gap + 1e-9 {
            return Err(invalid("t_o",format!("Shoulder gap is {gap:.3} mm. For these balls use {min_gap:.3}–{max_gap:.3} mm. Set t_i + t_o between {:.3} and {:.3} mm, or change D or d.",outside-bore-max_gap,outside-bore-min_gap)));
        }
        let min_t = groove - gap / 2. + (0.3 * ball).max(1.2);
        for (key, t) in [("t_o", to), ("t_i", ti)] {
            if t + 1e-9 < min_t {
                return Err(invalid(key,format!("Groove leaves too little material. Increase {key} to at least {min_t:.3} mm and preserve the shoulder gap.")));
            }
        }
        let side = number("cage_clearance", 0.4)?;
        let wall = gap - 2. * side;
        let min_wall = (0.20 * ball).max(0.8);
        if wall + 1e-9 < min_wall {
            return Err(invalid("cage_clearance", format!(
                "Cage wall must be at least {min_wall:.3} mm. Set the gap per side to at most {:.3} mm.",
                (gap-min_wall)/2.)));
        }
        let allowance = number("pocket_clearance", 0.18)?;
        if allowance > ball * 0.09 + 1e-9 {
            return Err(invalid("pocket_clearance",format!(
                "Use at most {:.3} mm pocket clearance for this size to leave material at the clips.",
                ball * 0.09)));
        }
        let pocket = ball / 2. + allowance;
        // Allocate less than half the pitch circle to the loading cluster.
        // Limit count again at the inner cage surface so adjacent slots never meet.
        let load = (2.6 * pitch / (1.05 * ball)).floor() as usize;
        let spacing = (PI / (1.10 * ball / (pitch - wall / 2.)).min(1.).asin()).floor() as usize;
        let count = load.min(spacing).min(48);
        if count < 4 {
            return Err(invalid("D","Pitch circle too small for four pockets. Increase D and d together or reduce ball size."));
        }
        Ok(Self {
            outside,
            bore,
            pitch,
            gap,
            groove,
            ball,
            width,
            wall,
            pocket,
            count,
        })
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
        let mut ids = Vec::new();
        for reply in [line, arc] {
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
        run(
            "solid.revolve",
            json!({"name":format!("Revolve {body}"),"sketch":sketch,
            "axis":"Z","operation":"new","body_name":body}),
        )?;
        Ok(())
    }

    fn cage(&self) -> Result<()> {
        let b = self.ball;
        let x = self.pitch;
        let w = self.wall;
        let base = -0.9 * b;
        let pocket = self.pocket;
        // Cut the cylinder at a chord 86% of the ball diameter. The clip
        // opening stays constant even when the pocket allowance changes.
        let top = (pocket.powi(2) - (0.43 * b).powi(2)).sqrt();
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
        // Each radial cylinder breaks out through the top, leaving two retaining lips.
        run(
            "solid.cylinder",
            json!({"name":"Ball seat","base":[x-1.25*b,0,0],"axis":"X",
            "radius":pocket,"height":2.*b,"operation":"cut","targets":[CAGE]}),
        )?;
        for (name, y) in [("Left relief", -0.9 * b), ("Right relief", 0.9 * b)] {
            run(
                "solid.box",
                json!({"name":name,"corner":[x-1.25*b,y-0.085*b,-0.48*b],
                "length":2.*b,"width":0.17*b,"height":b,"operation":"cut","targets":[CAGE]}),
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

pub fn generate(p: &Value) -> Result<Value> {
    let b = Bearing::size(p)?;
    let layout = p["layout"].as_str().unwrap_or("assembly");
    let existing = run("inspect.measure", json!({"names_only":true}))?;
    if existing["bodies"].as_array().is_some_and(|v| !v.is_empty()) {
        return Err(invalid(
            "layout",
            "Open an empty design to generate a bearing at the origin.",
        ));
    }
    b.race(INNER, b.bore, -1.)?;
    b.race(OUTER, b.outside, 1.)?;
    run(
        "appearance.assign",
        json!({"bodies":[INNER,OUTER],"color":"#E5E9EA"}),
    )?;
    b.cage()?;
    match layout {
        "balls" => b.references()?,
        "print" => b.place()?,
        "assembly" => (),
        _ => return Err(invalid("layout", "Choose assembly, balls or print.")),
    }
    Ok(
        json!({"balls":b.count,"ball_diameter":b.ball,"pitch_diameter":2.*b.pitch,
        "width":b.width,"groove_radius":b.groove,"shoulder_gap":b.gap,"cage_wall":b.wall,
        "side_clearance":(b.gap-b.wall)/2.,"pocket_radius":b.pocket,"opening":0.86*b.ball,"layout":layout}),
    )
}
