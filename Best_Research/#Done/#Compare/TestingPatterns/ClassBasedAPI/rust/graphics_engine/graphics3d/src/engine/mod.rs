pub(crate) mod config;
mod error;

pub use config::Config;
pub use error::Error;

#[cfg(test)]
pub trait IRenderEngineContract
{
    fn start(&mut self) -> Result<(), Error>;
    fn stop(&mut self);
    fn dispose(&mut self);
    fn is_started(&self) -> bool;
    fn is_disposed(&self) -> bool;
}

#[derive(Debug)]
pub struct RenderEngine
{
    config: Config,
    started: bool,
    disposed: bool,
}

impl RenderEngine
{
    /// Validates `config` and creates a `RenderEngine`.
    pub fn new(config: Config) -> Result<RenderEngine, Error>
    {
        config.validate()?;

        return Ok(RenderEngine {
            config,
            started: false,
            disposed: false,
        });
    }

    /// Creates a `RenderEngine` configured with the `Balanced` profile.
    pub fn balanced() -> Result<RenderEngine, Error>
    {
        return RenderEngine::new(Config::balanced());
    }

    /// Creates a `RenderEngine` configured with the `Performance` profile.
    pub fn performance() -> Result<RenderEngine, Error>
    {
        return RenderEngine::new(Config::performance());
    }

    /// Creates a `RenderEngine` configured with the `Cinematic` profile.
    pub fn cinematic() -> Result<RenderEngine, Error>
    {
        return RenderEngine::new(Config::cinematic());
    }

    /// Creates a `RenderEngine` configured with the `Development` profile.
    pub fn development() -> Result<RenderEngine, Error>
    {
        return RenderEngine::new(Config::development());
    }

    pub fn start(&mut self) -> Result<(), Error>
    {
        if self.disposed
        {
            return Err(Error::Disposed);
        }

        if self.started
        {
            return Err(Error::AlreadyStarted);
        }

        if !self.config.rendering_enabled
        {
            return Err(Error::RenderingDisabled);
        }

        self.started = true;

        println!(
            "Renderer started. Backend={}, Resolution={}x{}, VSync={}, Shadows={}, AA={}, TargetFPS={}, Diagnostics={:?}",
            self.config.render_backend,
            self.config.resolution.width,
            self.config.resolution.height,
            self.config.v_sync,
            self.config.shadow_quality,
            self.config.anti_aliasing,
            self.config.target_frame_rate,
            self.config.diagnostics_level,
        );

        return Ok(());
    }

    pub fn stop(&mut self)
    {
        if self.disposed || !self.started
        {
            return;
        }

        self.started = false;
        println!("Renderer stopped.");
    }

    pub fn dispose(&mut self)
    {
        if self.disposed
        {
            return;
        }

        self.stop();
        self.disposed = true;
    }

    pub fn is_started(&self) -> bool
    {
        return self.started;
    }

    pub fn is_disposed(&self) -> bool
    {
        return self.disposed;
    }
}

impl Default for RenderEngine
{
    fn default() -> RenderEngine
    {
        return RenderEngine {
            config: Config::balanced(),
            started: false,
            disposed: false,
        };
    }
}

impl Drop for RenderEngine
{
    fn drop(&mut self)
    {
        self.dispose();
    }
}

#[cfg(test)]
impl IRenderEngineContract for RenderEngine
{
    fn start(&mut self) -> Result<(), Error>
    {
        return RenderEngine::start(self);
    }

    fn stop(&mut self)
    {
        RenderEngine::stop(self);
    }

    fn dispose(&mut self)
    {
        RenderEngine::dispose(self);
    }

    fn is_started(&self) -> bool
    {
        return RenderEngine::is_started(self);
    }

    fn is_disposed(&self) -> bool
    {
        return RenderEngine::is_disposed(self);
    }
}
