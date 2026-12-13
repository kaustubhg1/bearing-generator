wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::{
    commands,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::entry::Guest;
use serde_json::Value;

mod conrad;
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
impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let result = match entry.as_str() {
            "deep-groove" => conrad::generate(&p)?,
            _ => return Err(invalid("entry", "Unknown bearing type")),
        };
        Ok(result.to_string())
    }
}
impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String> {
        let p: Value = serde_json::from_str(&values).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "deep-groove" => Ok(conrad::hints(&p).to_string()),
            _ => Ok("{}".to_string()),
        }
    }
}
export!(Plugin);
