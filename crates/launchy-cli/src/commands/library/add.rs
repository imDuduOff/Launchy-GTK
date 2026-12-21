use crate::context::Context;
use launchy_core::Result;

pub fn run(context: &Context, title: String, executable: String) -> Result<()> {
    let game = context.library.add_local(title, executable)?;
    println!("added {} ({})", game.title, game.id);
    Ok(())
}
