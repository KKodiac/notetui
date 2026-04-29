mod app;
mod config;
mod event;
mod ui;
mod vault;
mod vim;

use anyhow::Result;
use app::App;

fn main() -> Result<()> {
    let mut app = App::new()?;
    app.run()
}
