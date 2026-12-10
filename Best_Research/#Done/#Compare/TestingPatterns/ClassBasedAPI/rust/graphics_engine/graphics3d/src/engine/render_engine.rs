use crate::engine::{Config, Error};

/// The lifecycle every render engine offers: start, stop, dispose.
pub(crate) trait IRenderEngineContract
{
    fn start(&mut self) -> Result<(), Error>;
    fn stop(&mut self);
    fn dispose(&mut self);
    fn is_started(&self) -> bool;
    fn is_disposed(&self) -> bool;
}

/// How every render engine is constructed from a `Config`.
///
/// `Self` is required here: a trait has no other way to name the type that
/// implements it.
pub(crate) trait IRenderEngineConstructionContract: Sized
{
    /// Validates `config` and creates an engine.
    fn new(config: Config) -> Result<Self, Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EngineState
{
    Idle,
    Started,
    Disposed,
}

#[derive(Debug)]
pub struct RenderEngine
{
    config: Config,
    state: EngineState,
}

impl RenderEngine
{
    /// Creates an engine from a configuration that is already known to be valid.
    pub(crate) fn from_validated_config(config: Config) -> RenderEngine
    {
        return RenderEngine {
            config,
            state: EngineState::Idle,
        };
    }
}

#[inherent::inherent]
impl IRenderEngineConstructionContract for RenderEngine
{
    pub fn new(config: Config) -> Result<RenderEngine, Error>
    {
        config.validate()?;

        return Ok(RenderEngine::from_validated_config(config));
    }
}

#[inherent::inherent]
impl IRenderEngineContract for RenderEngine
{
    pub fn start(&mut self) -> Result<(), Error>
    {
        match self.state
        {
            EngineState::Disposed => return Err(Error::Disposed),
            EngineState::Started => return Err(Error::AlreadyStarted),
            EngineState::Idle => {}
        }

        if !self.config.rendering_enabled
        {
            return Err(Error::RenderingDisabled);
        }

        self.state = EngineState::Started;

        println!(
            "Renderer started. Backend={}, Resolution={}x{}, VSync={}, Shadows={}, AA={}, TargetFPS={}, Diagnostics={}",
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
        if self.state != EngineState::Started
        {
            return;
        }

        self.state = EngineState::Idle;
        println!("Renderer stopped.");
    }

    pub fn dispose(&mut self)
    {
        if self.state == EngineState::Disposed
        {
            return;
        }

        self.stop();
        self.state = EngineState::Disposed;
    }

    pub fn is_started(&self) -> bool
    {
        return self.state == EngineState::Started;
    }

    pub fn is_disposed(&self) -> bool
    {
        return self.state == EngineState::Disposed;
    }
}

impl Default for RenderEngine
{
    fn default() -> RenderEngine
    {
        return RenderEngine::from_validated_config(Config::balanced());
    }
}

impl Drop for RenderEngine
{
    fn drop(&mut self)
    {
        self.dispose();
    }
}
