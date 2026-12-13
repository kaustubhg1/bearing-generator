wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::{
    commands,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

mod conrad;
mod thrust;
type Result<T> = std::result::Result<T, PluginError>;
struct Plugin;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}
fn run(id: &str, args: Value) -> Result<Value> {
    let reply = commands::run(id, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(id, e))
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

fn reference_balls(pitch: f64, ball: f64, count: usize) -> Result<()> {
    run(
        "solid.sphere",
        json!({"name":"Reference ball","body_name":"Ball 1",
        "center":[pitch,0,0],"diameter":ball,"operation":"new"}),
    )?;
    run(
        "solid.pattern.circular",
        json!({"name":"Rolling elements","axis":"Z",
        "count":count,"bodies":["Ball 1"],"body_name_template":"Ball {i}","body_name_start":2}),
    )?;
    let names: Vec<_> = (1..=count).map(|i| format!("Ball {i}")).collect();
    run(
        "appearance.assign",
        json!({"bodies":names,"color":"#A1ABBA","pbr":{"metallic":0.9,"roughness":0.2,"dielectric_ior":1.5}}),
    )?;
    Ok(())
}
// Only omit geometry on SolidCraft's disposable preview document.
struct Visible {
    first: bool,
    second: bool,
    cage: bool,
}
impl Visible {
    fn parts(p: &Value, first: &str, second: &str) -> Result<Self> {
        let cage_only = p["layout"] == "cage";
        let preview = !cage_only && run("plugin.preview", json!({}))?["preview"] == true;
        let show = |key: &str| !preview || p[key] != false;
        Ok(Self {
            first: !cage_only && show(first),
            second: !cage_only && show(second),
            cage: show("preview_cage"),
        })
    }
}

// Preserve the published command ID and use the form field to choose the model.
enum BearingType {
    DeepGroove,
    ThrustBall,
}

impl BearingType {
    fn from_params(params: &Value) -> Result<Self> {
        match params.get("bearing_type") {
            None => Ok(Self::DeepGroove),
            Some(value) if value == "deep-groove" => Ok(Self::DeepGroove),
            Some(value) if value == "thrust-ball" => Ok(Self::ThrustBall),
            _ => Err(invalid(
                "bearing_type",
                "Choose Deep Groove Ball Bearing or Thrust Ball Bearing.",
            )),
        }
    }
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String> {
        if entry != "deep-groove" {
            return Err(invalid("entry", "Unknown Bearing Generator command"));
        }
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let result = match BearingType::from_params(&p)? {
            BearingType::DeepGroove => conrad::generate(&p)?,
            BearingType::ThrustBall => thrust::generate(&p)?,
        };
        Ok(result.to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String> {
        if entry != "deep-groove" {
            return Ok("{}".to_string());
        }
        let p: Value = serde_json::from_str(&values).map_err(|e| invalid("params", e))?;
        let hints = match BearingType::from_params(&p)? {
            BearingType::DeepGroove => conrad::hints(&p),
            BearingType::ThrustBall => thrust::hints(&p),
        };
        Ok(hints.to_string())
    }
}
export!(Plugin);
