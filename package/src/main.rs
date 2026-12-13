fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wasm = std::fs::read("target/wasm32-unknown-unknown/release/bearing_generator.wasm")?;
    let component = wit_component::ComponentEncoder::default()
        .module(&wasm)?.validate(true).encode()?;
    std::fs::write("bearing-generator/bearing-generator.wasm", component)?;
    Ok(())
}
