use crate::context::Context;
use crate::output;
use launchy_core::Result;

pub fn run(context: &Context, json: bool) -> Result<()> {
    let games = context.library.list()?;
    if json {
        output::json::write(&games)?;
    } else {
        output::text::print_games(&games);
    }
    Ok(())
}
