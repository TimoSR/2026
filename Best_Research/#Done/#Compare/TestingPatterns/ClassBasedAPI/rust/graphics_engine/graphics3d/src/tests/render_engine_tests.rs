//! How a render engine is constructed and how it behaves, described through
//! its contracts `IRenderEngineConstructionContract` and
//! `IRenderEngineContract`.
//!
//! Once an engine exists, every test talks to it as `IRenderEngine`, never as
//! the concrete `RenderEngine`, so these tests document the contract rather
//! than one implementation.
//!
//! Construction has no such alias: a constructor has no engine to be called
//! on, so it is always called on the concrete type (`RenderEngine::new`).

use crate::engine::{
    Config as RenderEngineConfiguration, Error as EngineError, IRenderEngineContract, RenderEngine,
    preconfig,
};
use crate::settings::Resolution;

type IRenderEngine = dyn IRenderEngineContract;

/// One call a caller can make on an engine. Matrix rows are sequences of these.
#[derive(Clone, Copy, Debug)]
enum LifecycleCall
{
    Start,
    Stop,
    Dispose,
}

fn engine_from(configuration: RenderEngineConfiguration) -> Result<RenderEngine, String>
{
    return Ok(RenderEngine::new(configuration)?);
}

fn apply_calls(engine: &mut IRenderEngine, calls: &[LifecycleCall]) -> Result<(), String>
{
    for call in calls
    {
        match call
        {
            LifecycleCall::Start => engine.start()?,
            LifecycleCall::Stop => engine.stop(),
            LifecycleCall::Dispose => engine.dispose(),
        }
    }

    return Ok(());
}

/// Matrix: every constructor in `IRenderEngineConstructionContract`.
/// A newly constructed engine is idle: neither started nor disposed.
#[test]
fn matrix_constructors_create_an_idle_engine() -> Result<(), String>
{
    struct ConstructionCase
    {
        scenario: &'static str,
        construct: fn() -> Result<RenderEngine, EngineError>,
    }

    fn new_with_the_default_configuration() -> Result<RenderEngine, EngineError>
    {
        return RenderEngine::new(RenderEngineConfiguration::default());
    }

    #[rustfmt::skip]
    let matrix = [
        ConstructionCase { scenario: "new with the default configuration", construct: new_with_the_default_configuration },
        ConstructionCase { scenario: "balanced profile",                   construct: || Ok(preconfig::balanced()) },
        ConstructionCase { scenario: "performance profile",                construct: || Ok(preconfig::performance()) },
        ConstructionCase { scenario: "cinematic profile",                  construct: || Ok(preconfig::cinematic()) },
        ConstructionCase { scenario: "development profile",                construct: || Ok(preconfig::development()) },
    ];

    for case in matrix
    {
        let render_engine = (case.construct)()?;
        let engine: &IRenderEngine = &render_engine;

        assert_eq!(engine.is_started(), false, "is_started: {}", case.scenario);
        assert_eq!(
            engine.is_disposed(),
            false,
            "is_disposed: {}",
            case.scenario
        );
    }

    return Ok(());
}

/// Matrix: every configuration `new` refuses, and the reason given.
/// `new` validates before it constructs, so a refusal creates no engine.
#[test]
fn matrix_refused_constructions()
{
    struct RefusedConstructionCase
    {
        scenario: &'static str,
        resolution: Resolution,
        expected_error: EngineError,
    }

    #[rustfmt::skip]
    let matrix = [
        RefusedConstructionCase { scenario: "zero width",      resolution: Resolution::new(0, 1080),  expected_error: EngineError::InvalidResolutionWidth },
        RefusedConstructionCase { scenario: "negative width",  resolution: Resolution::new(-1, 1080), expected_error: EngineError::InvalidResolutionWidth },
        RefusedConstructionCase { scenario: "zero height",     resolution: Resolution::new(1920, 0),  expected_error: EngineError::InvalidResolutionHeight },
        RefusedConstructionCase { scenario: "negative height", resolution: Resolution::new(1920, -1), expected_error: EngineError::InvalidResolutionHeight },
    ];

    for case in matrix
    {
        let configuration = RenderEngineConfiguration {
            resolution: case.resolution,
            ..RenderEngineConfiguration::default()
        };

        match RenderEngine::new(configuration)
        {
            Ok(_engine) => panic!("An engine must not be constructed: {}", case.scenario),
            Err(reason) => assert_eq!(reason, case.expected_error, "{}", case.scenario),
        }
    }
}

/// The intended lifecycle: start the engine, stop it when rendering should
/// pause, and dispose it once it will not be used again.
#[test]
fn typical_lifecycle_is_start_stop_dispose() -> Result<(), String>
{
    let mut render_engine = engine_from(RenderEngineConfiguration::default())?;
    let engine: &mut IRenderEngine = &mut render_engine;

    engine.start()?;
    assert_eq!(engine.is_started(), true);

    engine.stop();
    assert_eq!(engine.is_started(), false);

    engine.dispose();
    assert_eq!(engine.is_disposed(), true);

    return Ok(());
}

/// `start` does not panic when it cannot start. It returns the reason as an
/// `Err`, and the caller decides what to do with it.
#[test]
fn a_refused_start_is_reported_as_an_error() -> Result<(), String>
{
    let configuration = RenderEngineConfiguration {
        rendering_enabled: false,
        ..RenderEngineConfiguration::default()
    };
    let mut render_engine = engine_from(configuration)?;
    let engine: &mut IRenderEngine = &mut render_engine;

    match engine.start()
    {
        Ok(()) => panic!("An engine with rendering disabled must not start."),
        Err(reason) => assert_eq!(
            reason.to_string(),
            "Rendering is disabled in the configured options."
        ),
    }

    return Ok(());
}

/// Matrix: the state an engine is in after a sequence of calls.
/// `stop` and `dispose` are always safe to call, in any order, any number of times.
#[test]
fn matrix_state_after_a_sequence_of_calls() -> Result<(), String>
{
    struct LifecycleCase
    {
        scenario: &'static str,
        calls: Vec<LifecycleCall>,
        is_started: bool,
        is_disposed: bool,
    }

    use LifecycleCall::{Dispose, Start, Stop};

    #[rustfmt::skip]
    let matrix = [
        LifecycleCase { scenario: "a new engine",                calls: vec![],                   is_started: false, is_disposed: false },
        LifecycleCase { scenario: "started",                     calls: vec![Start],              is_started: true,  is_disposed: false },
        LifecycleCase { scenario: "started then stopped",        calls: vec![Start, Stop],        is_started: false, is_disposed: false },
        LifecycleCase { scenario: "stopped before any start",    calls: vec![Stop],               is_started: false, is_disposed: false },
        LifecycleCase { scenario: "stopped twice",               calls: vec![Start, Stop, Stop],  is_started: false, is_disposed: false },
        LifecycleCase { scenario: "restarted after a stop",      calls: vec![Start, Stop, Start], is_started: true,  is_disposed: false },
        LifecycleCase { scenario: "disposed while running",      calls: vec![Start, Dispose],     is_started: false, is_disposed: true  },
        LifecycleCase { scenario: "disposed without starting",   calls: vec![Dispose],            is_started: false, is_disposed: true  },
        LifecycleCase { scenario: "disposed twice",              calls: vec![Dispose, Dispose],   is_started: false, is_disposed: true  },
        LifecycleCase { scenario: "stopped after being disposed", calls: vec![Dispose, Stop],     is_started: false, is_disposed: true  },
    ];

    for case in matrix
    {
        let mut render_engine = engine_from(RenderEngineConfiguration::default())?;
        let engine: &mut IRenderEngine = &mut render_engine;

        apply_calls(engine, &case.calls)?;

        assert_eq!(
            engine.is_started(),
            case.is_started,
            "is_started: {}",
            case.scenario
        );
        assert_eq!(
            engine.is_disposed(),
            case.is_disposed,
            "is_disposed: {}",
            case.scenario
        );
    }

    return Ok(());
}

/// Matrix: every situation in which `start` is refused, and the reason given.
/// A refused `start` leaves the engine exactly as it was.
#[test]
fn matrix_refused_starts() -> Result<(), String>
{
    struct RefusedStartCase
    {
        scenario: &'static str,
        rendering_enabled: bool,
        calls_before_start: Vec<LifecycleCall>,
        expected_error: &'static str,
    }

    use LifecycleCall::{Dispose, Start};

    let matrix = [
        RefusedStartCase {
            scenario: "the engine is already started",
            rendering_enabled: true,
            calls_before_start: vec![Start],
            expected_error: "The render engine has already been started.",
        },
        RefusedStartCase {
            scenario: "the engine is disposed",
            rendering_enabled: true,
            calls_before_start: vec![Dispose],
            expected_error: "The render engine is disposed.",
        },
        RefusedStartCase {
            scenario: "the engine was started and then disposed",
            rendering_enabled: true,
            calls_before_start: vec![Start, Dispose],
            expected_error: "The render engine is disposed.",
        },
        RefusedStartCase {
            scenario: "rendering is disabled in the configuration",
            rendering_enabled: false,
            calls_before_start: vec![],
            expected_error: "Rendering is disabled in the configured options.",
        },
    ];

    for case in matrix
    {
        let configuration = RenderEngineConfiguration {
            rendering_enabled: case.rendering_enabled,
            ..RenderEngineConfiguration::default()
        };
        let mut render_engine = engine_from(configuration)?;
        let engine: &mut IRenderEngine = &mut render_engine;
        apply_calls(engine, &case.calls_before_start)?;

        let started_before = engine.is_started();
        let disposed_before = engine.is_disposed();

        let start_result = engine.start().map_err(|error| error.to_string());

        assert_eq!(
            start_result,
            Err(case.expected_error.to_string()),
            "{}",
            case.scenario
        );
        assert_eq!(
            engine.is_started(),
            started_before,
            "is_started unchanged: {}",
            case.scenario
        );
        assert_eq!(
            engine.is_disposed(),
            disposed_before,
            "is_disposed unchanged: {}",
            case.scenario
        );
    }

    return Ok(());
}
