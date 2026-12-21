use crate::context::Context;
use launchy_core::service::LaunchService;
use launchy_core::util::parse_id;
use launchy_core::Result;

pub fn run(context: &Context, id: String) -> Result<()> {
    let id = parse_id(&id)?;
    let mut game = context.library.get(id)?;
    let mut child = LaunchService.launch(&game)?;
    game.mark_running();
    context.library.save(&game)?;
    println!("launched {} with pid {}", game.title, child.id());
    let status = child.wait()?;
    game.mark_stopped();
    context.library.save(&game)?;
    println!("stopped {} with {status}", game.title);
    Ok(())
}
