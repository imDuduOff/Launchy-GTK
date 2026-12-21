use crate::context::Context;
use crate::output;
use launchy_core::Result;

pub fn run(
    context: &Context,
    remote_id: String,
    title: String,
    file_name: String,
    destination: Option<String>,
) -> Result<()> {
    let request = context.download_request(remote_id, title, file_name, destination)?;
    let item = context.downloads.download(&request)?;
    output::json::write(&item)?;
    Ok(())
}
