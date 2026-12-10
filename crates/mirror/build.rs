//! Compiles the control window's Slint markup into Rust, and on Windows
//! embeds the app icon in the executable.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".to_owned());
    slint_build::compile_with_config("ui/main.slint", config)?;
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../../assets/icons/icon.ico")
        .compile()?;
    Ok(())
}
