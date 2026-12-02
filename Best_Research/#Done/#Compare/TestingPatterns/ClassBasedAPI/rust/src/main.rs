mod graphics_engine;

fn main() -> Result<(), String>
{
    graphics_engine::run()?;
    return Ok(());
}
