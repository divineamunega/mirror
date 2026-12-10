//! Compiles the control window's Slint markup into Rust.

fn main() -> Result<(), slint_build::CompileError> {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".to_owned());
    slint_build::compile_with_config("ui/main.slint", config)
}
