use crate::engine_error::EngineError;
use crate::render_engine_configuration::RenderConfig;

#[cfg(test)]
pub trait IRenderEngineContract
{
    fn start(&mut self) -> Result<(), EngineError>;
    fn stop(&mut self);
    fn dispose(&mut self);
    fn is_started(&self) -> bool;
    fn is_disposed(&self) -> bool;
}

#[derive(Debug)]
pub struct RenderEngine
{
    config: RenderConfig,
    started: bool,
    disposed: bool,
}

impl RenderEngine
{
    pub fn new(config: RenderConfig) -> Result<RenderEngine, EngineError>
    {
        config.validate()?;

        return Ok(RenderEngine {
            config,
            started: false,
            disposed: false,
        });
    }

    pub fn balanced() -> Result<RenderEngine, EngineError>
    {
        return RenderEngine::new(RenderConfig::balanced());
    }

    pub fn performance() -> Result<RenderEngine, EngineError>
    {
        return RenderEngine::new(RenderConfig::performance());
    }

    pub fn cinematic() -> Result<RenderEngine, EngineError>
    {
        return RenderEngine::new(RenderConfig::cinematic());
    }

    pub fn development() -> Result<RenderEngine, EngineError>
    {
        return RenderEngine::new(RenderConfig::development());
    }

    pub fn start(&mut self) -> Result<(), EngineError>
    {
        if self.disposed
        {
            return Err(EngineError::Disposed);
        }

        if self.started
        {
            return Err(EngineError::AlreadyStarted);
        }

        if !self.config.rendering_enabled
        {
            return Err(EngineError::RenderingDisabled);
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
            config: RenderConfig::balanced(),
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
    fn start(&mut self) -> Result<(), EngineError>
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
