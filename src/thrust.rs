use super::{finish_profile, invalid, run, PluginError, Result};
use serde_json::{json, Value};
use std::f64::consts::PI;

const LOWER: &str = "Lower thrust washer";
const UPPER: &str = "Upper thrust washer";
const CAGE: &str = "Thrust cage";

struct CageSeat {
    throat: f64,
    top: f64,
    radius: f64,
    start: [f64; 2],
    contact: [f64; 2],
    end: [f64; 2],
    seating_travel: f64,
}

impl CageSeat {
    fn size(ball: f64, pocket: f64, requested: f64) -> Result<Self> {
        let opening = if requested == 0. {
            0.95 * ball
        } else {
            requested
        };
        if !(0.85 * ball - 1e-9..=0.98 * ball + 1e-9).contains(&opening) {
            let min = (85. * ball - 1e-7).ceil() / 100.;
            let max = (98. * ball + 1e-7).floor() / 100.;
            return Err(invalid("cage_opening_diameter", format!(
                "Use 0 for automatic or enter an opening from {min:.2} to {max:.2} mm for this ball."
            )));
        }
        let throat = opening / 2.;
        let ball_radius = ball / 2.;
        // In radial section the ball and the larger concave arc are internally
        // tangent. Their centres and the intended contact share a common normal.
        let contact_radius = (ball_radius + throat) / 2.;
        let contact_z = (ball_radius.powi(2) - contact_radius.powi(2)).sqrt();
        let seating_travel = 0.02 * ball_radius / contact_z;
        let radius = 1.6 * ball_radius;
        let cx = -0.6 * contact_radius;
        let cz = seating_travel - 0.6 * contact_z;
        let height = |r: f64| cz + (radius.powi(2) - (r - cx).powi(2)).sqrt();
        // Extend beyond the upper face. Stop below the contact circle before
        // the lower relief bore, keeping the cut monotone for printing.
        let start_r = throat - 0.02 * ball_radius;
        let end_r =
            ball_radius + (0.20 * (ball_radius - throat)).min(0.65 * (pocket - ball_radius));
        Ok(Self {
            throat,
            top: height(throat),
            radius,
            start: [start_r, height(start_r)],
            contact: [contact_radius, contact_z + seating_travel],
            end: [end_r, height(end_r)],
            seating_travel,
        })
    }
}

struct Bearing {
    outer: f64,
    bore: f64,
    pitch: f64,
    ball: f64,
    groove: f64,
    pocket: f64,
    land: f64,
    washer: f64,
    cage_height: f64,
    seat: CageSeat,
    cage_half_width: f64,
    count: usize,
    max_count: usize,
}

impl Bearing {
    fn size(p: &Value) -> Result<Self> {
        let outer = p["D"].as_f64().unwrap_or(40.) / 2.;
        let bore = p["d"].as_f64().unwrap_or(20.) / 2.;
        let ball = p["ball"].as_f64().unwrap_or(4.);
        let radius = ball / 2.;
        let offset = p["clearance_offset"].as_f64().unwrap_or(0.);
        let groove = radius + (0.08 + offset).clamp(0.02, 0.45);
        let pocket = radius + (0.18 + offset).clamp(0.05, 0.60);
        let land = 0.36 * ball;
        let opening = (groove.powi(2) - land.powi(2)).sqrt();
        let edge = (0.22 * ball).max(0.8);
        let cage_half_width = pocket + edge;
        let section_half_width = cage_half_width.max(opening + edge);
        if outer - bore < 2. * section_half_width + 0.10 - 1e-9 {
            let min_diameter =
                ((bore + 2. * section_half_width + 0.10) * 200. - 1e-7).ceil() / 100.;
            return Err(invalid(
                "D",
                format!("Use an outer diameter of at least {min_diameter:.2} mm for this bore, ball size and clearance."),
            ));
        }
        let pitch = (outer + bore) / 2.;
        let min_washer = groove - land + (0.28 * ball).max(1.2);
        let manual_washer = p["washer_thickness"].as_f64().unwrap_or(0.);
        let washer = if manual_washer == 0. {
            (0.65 * ball).max(2.).max(min_washer)
        } else {
            manual_washer
        };
        if washer + 1e-9 < min_washer {
            let suggested = ((min_washer * 100.) - 1e-7).ceil() / 100.;
            return Err(invalid(
                "washer_thickness",
                format!("Use 0 for automatic thickness or enter at least {suggested:.2} mm."),
            ));
        }
        let cage_height = 0.40 * ball;
        let requested_opening = p["cage_opening_diameter"].as_f64().unwrap_or(0.);
        let seat = CageSeat::size(ball, pocket, requested_opening)?;
        let min_center_distance = 2. * pocket + (0.30 * ball).max(0.8);
        let max_count = (PI / (min_center_distance / (2. * pitch)).asin()).floor() as usize;
        let max_count = max_count.min(48);
        if max_count < 3 {
            return Err(invalid(
                "D",
                "Increase the outer diameter to fit at least three balls.",
            ));
        }
        let requested = p["ball_count"].as_u64().unwrap_or(0);
        let count = match requested {
            0 => max_count,
            n if (3..=max_count as u64).contains(&n) => n as usize,
            _ => {
                return Err(invalid(
                    "ball_count",
                    format!("Choose 0 for automatic or 3 to {max_count} balls."),
                ))
            }
        };
        Ok(Self {
            outer,
            bore,
            pitch,
            ball,
            groove,
            pocket,
            land,
            washer,
            cage_height,
            seat,
            cage_half_width,
            count,
            max_count,
        })
    }

    fn washer(&self, body: &str, direction: f64) -> Result<()> {
        let mouth = (self.groove.powi(2) - self.land.powi(2)).sqrt();
        let inner_edge = self.pitch - mouth;
        let outer_edge = self.pitch + mouth;
        let face = direction * self.land;
        let back = direction * (self.land + self.washer);
        let sketch = format!("{body} section");
        run("sketch.create", json!({"name":sketch,"plane":"YZ"}))?;
        let outline = run(
            "sketch.line",
            json!({"points":[
            [inner_edge,face],[self.bore,face],[self.bore,back],
            [self.outer,back],[self.outer,face],[outer_edge,face]
        ],"infer":false}),
        )?;
        let groove = run(
            "sketch.arc.three_point",
            json!({
                "start":[outer_edge,face],"through":[self.pitch,direction*self.groove],
                "end":[inner_edge,face]
            }),
        )?;
        finish_profile(&[outline, groove])?;
        run(
            "solid.revolve",
            json!({"name":format!("Revolve {body}"),"sketch":sketch,
            "axis":"Z","operation":"new","body_name":body}),
        )?;
        Ok(())
    }

    fn cage(&self) -> Result<()> {
        let bottom = self.seat.top - self.cage_height;
        run(
            "solid.cylinder",
            json!({"name":"Thrust cage blank","body_name":CAGE,
            "base":[0,0,bottom],"radius":self.pitch+self.cage_half_width,
            "height":self.cage_height,"operation":"new"}),
        )?;
        run(
            "solid.cylinder",
            json!({"name":"Thrust cage bore","base":[0,0,bottom-1.],
            "radius":self.pitch-self.cage_half_width,"height":self.cage_height+2.,
            "operation":"cut","targets":[CAGE]}),
        )?;
        self.cut_cage_seat(bottom)?;
        run(
            "solid.pattern.circular",
            json!({"name":"Thrust pocket pattern","axis":"Z",
            "count":self.count,"features":["Thrust ball pocket"],"participants":[CAGE]}),
        )?;
        run(
            "appearance.assign",
            json!({"bodies":[CAGE],"color":"#285BBA"}),
        )?;
        Ok(())
    }

    fn cut_cage_seat(&self, bottom: f64) -> Result<()> {
        let seat = &self.seat;
        let cutter_bottom = bottom - 0.10;
        let sketch = "Curved thrust pocket section";
        run(
            "sketch.create",
            json!({"name":sketch,"plane":"YZ","offset":self.pitch}),
        )?;
        let section = run(
            "sketch.line",
            json!({"points":[seat.end,[self.pocket,seat.end[1]],
                [self.pocket,cutter_bottom],[0.,cutter_bottom],[0.,seat.start[1]],seat.start],
                "infer":false}),
        )?;
        let arc = run(
            "sketch.arc.three_point",
            json!({"start":seat.start,"through":seat.contact,"end":seat.end}),
        )?;
        finish_profile(&[section, arc])?;
        run(
            "solid.revolve",
            json!({"name":"Thrust ball pocket","sketch":sketch,
            "axis":{"origin":[self.pitch,0,0],"dir":[0,0,1]},
            "operation":"cut","targets":[CAGE]}),
        )?;
        Ok(())
    }

    fn print_layout(&self, visible: &super::Visible) -> Result<()> {
        let raise = self.land + self.washer;
        if visible.first {
            run(
                "solid.move",
                json!({"name":"Lay lower thrust washer flat","bodies":[LOWER],
            "translate":[-2.*self.outer-4.,0,raise]}),
            )?;
        }
        if visible.second {
            run(
                "solid.move",
                json!({"name":"Turn upper thrust washer groove up","bodies":[UPPER],
            "origin":[0,0,0],"axis":[1,0,0],"angle":180,"translate":[0,0,raise]}),
            )?;
        }
        if visible.cage {
            self.place_cage(self.outer + self.pitch + self.cage_half_width + 4.)?;
        }
        Ok(())
    }

    fn place_cage(&self, x: f64) -> Result<()> {
        // Print the narrow opening on the bed so each pocket widens upward.
        run(
            "solid.move",
            json!({"name":"Place thrust cage on bed","bodies":[CAGE],"origin":[0,0,0],
            "axis":[1,0,0],"angle":180,"translate":[x,0,self.seat.top]}),
        )?;
        Ok(())
    }
}

pub fn hints(p: &Value) -> Value {
    match Bearing::size(p) {
        Ok(b) => {
            let mut patch = json!({
                "ball":{"hint":format!("{} balls Â· {:.2} mm assembled height", b.count, 2.*(b.land+b.washer))},
                "clearance_offset":{"hint":format!("Ball to groove {:.2} mm Â· Ball to pocket {:.2} mm per side",
                    b.groove-b.ball/2.,b.pocket-b.ball/2.)}
            });
            if p["advanced"] == true {
                patch["ball_count"] = json!({"hint":format!("0 uses {} balls. Manual range is 3 to {}.",b.max_count,b.max_count)});
                patch["cage_opening_diameter"] = json!({"hint":format!(
                    "Opening Ã˜{:.2} mm for Ã˜{:.2} mm balls. 0 selects 95% automatically.",
                    2. * b.seat.throat, b.ball)});
                if p["washer_thickness"].as_f64().unwrap_or(0.) == 0. {
                    patch["washer_thickness"] =
                        json!({"hint":format!("Auto Â· {:.2} mm per washer",b.washer)});
                }
            }
            patch
        }
        Err(PluginError::InvalidInput(f)) => json!({(f.field):{"hint":f.reason}}),
        Err(_) => json!({}),
    }
}

pub fn generate(p: &Value) -> Result<Value> {
    let bearing = Bearing::size(p)?;
    let layout = p["layout"].as_str().unwrap_or("assembly");
    let existing = run("inspect.measure", json!({"names_only":true}))?;
    if existing["bodies"]
        .as_array()
        .is_some_and(|bodies| !bodies.is_empty())
    {
        return Err(invalid(
            "layout",
            "Start with an empty design or undo the previous bearing.",
        ));
    }
    let visible = super::Visible::parts(p, "preview_lower", "preview_upper")?;
    if visible.first {
        bearing.washer(LOWER, -1.)?;
    }
    if visible.second {
        bearing.washer(UPPER, 1.)?;
    }
    if visible.cage {
        bearing.cage()?;
    }
    match layout {
        "assembly" => {}
        "balls" => super::reference_balls(bearing.pitch, bearing.ball, bearing.count)?,
        "print" => bearing.print_layout(&visible)?,
        "cage" => bearing.place_cage(0.)?,
        _ => return Err(invalid("layout", "Choose assembly, balls, print or cage.")),
    }
    Ok(
        json!({"bearing_type":"thrust-ball","outer_diameter":2.*bearing.outer,"bore":2.*bearing.bore,
        "ball_diameter":bearing.ball,"pitch_diameter":2.*bearing.pitch,"balls":bearing.count,
        "washer_thickness":bearing.washer,"cage_thickness":bearing.cage_height,
        "height":2.*(bearing.land+bearing.washer),"race_clearance":bearing.groove-bearing.ball/2.,
        "pocket_clearance":bearing.pocket-bearing.ball/2.,
        "cage_opening_diameter":2.*bearing.seat.throat,"cage_seating_travel":bearing.seat.seating_travel,
          "seat_radius":bearing.seat.radius,"contact_diameter":2.*bearing.seat.contact[0],
        "layout":layout}),
    )
}
