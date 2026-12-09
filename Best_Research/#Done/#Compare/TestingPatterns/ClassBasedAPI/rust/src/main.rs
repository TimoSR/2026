mod graphics_engine;

type AnyError = Box<dyn std::error::Error>;

fn main() -> Result<(), AnyError>
{
    graphics_engine::run()?;
    return Ok(());
}
