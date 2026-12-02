use std::fmt::{Display, Formatter};

use crate::graphics::anti_aliasing::AntiAliasing;
use crate::graphics::quality_settings::{
    DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality,
};
use crate::graphics::render_engine_configuration::{build_options, RenderEngineConfiguration};
use crate::graphics::render_options::RenderOptions;
use crate::graphics::resolution::Resolution;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderProfile
{
    Balanced,
    Performance,
    Cinematic,
    Development,
}

#[derive(Clone, Debug)]
pub struct RenderProfileDescription
{
    pub profile: RenderProfile,
    pub intended_use: &'static str,
    pub options: RenderOptions,
}

impl Display for RenderProfile
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            RenderProfile::Balanced => "Balanced",
            RenderProfile::Performance => "Performance",
            RenderProfile::Cinematic => "Cinematic",
            RenderProfile::Development => "Development",
        };

        return formatter.write_str(display_name);
    }
}

pub fn profile_description(profile: RenderProfile) -> RenderProfileDescription
{
    let setup = match profile
    {
        RenderProfile::Balanced => balanced_setup(),
        RenderProfile::Performance => performance_setup(),
        RenderProfile::Cinematic => cinematic_setup(),
        RenderProfile::Development => development_setup(),
    };

    let options =
        build_options(&setup.configuration).expect("Internal profile configuration must be valid.");

    return RenderProfileDescription {
        profile,
        intended_use: setup.intended_use,
        options,
    };
}

/// What a profile is for and the configuration it starts from.
struct RenderProfileSetup
{
    intended_use: &'static str,
    configuration: RenderEngineConfiguration,
}

fn balanced_setup() -> RenderProfileSetup
{
    return RenderProfileSetup {
        intended_use: "General gameplay across typical desktop hardware.",
        configuration: RenderEngineConfiguration {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Medium,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync_enabled: true,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        },
    };
}

fn performance_setup() -> RenderProfileSetup
{
    return RenderProfileSetup {
        intended_use: "High FPS for competitive gameplay.",
        configuration: RenderEngineConfiguration {
            render_backend: RenderBackend::DirectX12,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Low,
            anti_aliasing: AntiAliasing::FXAA,
            target_frame_rate: FrameRate::Fps144,
            v_sync_enabled: false,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        },
    };
}

fn cinematic_setup() -> RenderProfileSetup
{
    return RenderProfileSetup {
        intended_use: "Visual quality focused scenes and demos.",
        configuration: RenderEngineConfiguration {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::QHD,
            shadow_quality: ShadowQuality::Ultra,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync_enabled: true,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        },
    };
}

fn development_setup() -> RenderProfileSetup
{
    return RenderProfileSetup {
        intended_use: "Debugging and validation while building features.",
        configuration: RenderEngineConfiguration {
            render_backend: RenderBackend::OpenGL,
            resolution: Resolution::new(1600, 900),
            shadow_quality: ShadowQuality::Off,
            anti_aliasing: AntiAliasing::NONE,
            target_frame_rate: FrameRate::Fps60,
            v_sync_enabled: false,
            diagnostics_level: DiagnosticsLevel::Full,
            ..RenderEngineConfiguration::default()
        },
    };
}

pub fn profile_configuration(profile: RenderProfile) -> RenderEngineConfiguration
{
    let options = profile_description(profile).options;

    let diagnostics_level = if options.debug_overlay_enabled && options.gpu_validation_enabled
    {
        DiagnosticsLevel::Full
    }
    else if options.debug_overlay_enabled
    {
        DiagnosticsLevel::Overlay
    }
    else if options.gpu_validation_enabled
    {
        DiagnosticsLevel::Validation
    }
    else
    {
        DiagnosticsLevel::Off
    };

    return RenderEngineConfiguration {
        render_backend: options.backend,
        resolution: Resolution::new(options.width, options.height),
        shadow_quality: options.shadow_quality,
        anti_aliasing: AntiAliasing::new(options.anti_aliasing_mode, options.msaa_samples),
        target_frame_rate: options.target_frame_rate,
        v_sync_enabled: options.v_sync_enabled,
        diagnostics_level,
        rendering_enabled: options.rendering_enabled,
        metadata: options.metadata,
    };
}
