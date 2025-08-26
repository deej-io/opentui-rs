use std::{error::Error, thread::sleep, time::Duration};

use opentui::renderer::Renderer;

fn main() -> Result<(), Box<dyn Error>> {
    let mut renderer = Renderer::new(480, 360)?;
    renderer.clear();
    sleep(Duration::from_secs(2));
    Ok(())
}
