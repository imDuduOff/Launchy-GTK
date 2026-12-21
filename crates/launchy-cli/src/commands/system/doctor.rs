use crate::context::Context;
use launchy_core::Result;

pub fn run(context: &Context) -> Result<()> {
    context.paths.ensure()?;
    let settings = context.settings.get()?;
    settings.validate()?;
    println!("data directory: {}", context.paths.base_dir().display());
    println!("library: {}", context.paths.library_file().display());
    println!("download directory: {}", settings.download_dir);
    println!(
        "gamecheck: {}",
        if settings.gamecheck.enabled {
            "enabled"
        } else {
            "disabled"
        }
    );
    Ok(())
}
