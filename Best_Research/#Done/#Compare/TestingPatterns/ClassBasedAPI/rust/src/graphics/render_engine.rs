use crate::graphics::render_options::RenderOptions;

/// The contract every render engine honours. Used as an interface: code and
/// tests that only need the lifecycle depend on `dyn IRenderEngineContract`
/// instead of the concrete `RenderEngine`.
///
/// Contract:
/// - A new engine is neither started nor disposed.
/// - `start` fails when the engine is disposed, already started, or rendering
///   is disabled; a failed `start` leaves the engine unchanged.
/// - `stop` and `dispose` never fail and are safe to call repeatedly.
/// - A disposed engine is never started, and can never be started again.
pub trait IRenderEngineContract
{
    fn start(&mut self) -> Result<(), String>;
    fn stop(&mut self);
    fn dispose(&mut self);
    fn is_started(&self) -> bool;
    fn is_disposed(&self) -> bool;
}

#[derive(Debug)]
pub struct RenderEngine
{
    options: RenderOptions,
    started: bool,
    disposed: bool,
}

impl RenderEngine
{
    pub fn new(options: RenderOptions) -> RenderEngine
    {
        return RenderEngine {
            options,
            started: false,
            disposed: false,
        };
    }

    pub fn start(&mut self) -> Result<(), String>
    {
        if self.disposed
        {
            return Err("The render engine is disposed.".to_string());
        }

        if self.started
        {
            return Err("The render engine has already been started.".to_string());
        }

        if !self.options.rendering_enabled
        {
            return Err("Rendering is disabled in the configured options.".to_string());
        }

        self.started = true;

        println!(
            "Renderer started. Backend={}, Resolution={}x{}, VSync={}, Shadows={}, AA={}, MSAA={}, TargetFPS={}, DebugOverlay={}, GpuValidation={}",
            self.options.backend,
            self.options.width,
            self.options.height,
            self.options.v_sync_enabled,
            self.options.shadow_quality,
            self.options.anti_aliasing_mode,
            self.options.msaa_samples,
            self.options.target_frame_rate,
            self.options.debug_overlay_enabled,
            self.options.gpu_validation_enabled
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

// Macro suggestion: this impl only forwards each contract method to the
// inherent method of the same name. A declarative macro (or a procedural
// derive such as the `delegate` crate) could generate the forwarding.
impl IRenderEngineContract for RenderEngine
{
    fn start(&mut self) -> Result<(), String>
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
