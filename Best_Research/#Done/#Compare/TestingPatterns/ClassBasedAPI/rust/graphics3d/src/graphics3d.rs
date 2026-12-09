use crate::render_engine::RenderEngine;
use crate::render_engine_configuration::{RenderEngineConfiguration, build_options};
use crate::render_profile::{RenderProfile, RenderProfileDescription, profile_description};

pub struct Graphics3D;

impl Graphics3D
{
    pub fn profiles() -> Vec<RenderProfileDescription>
    {
        let all_profiles = [
            RenderProfile::Balanced,
            RenderProfile::Performance,
            RenderProfile::Cinematic,
            RenderProfile::Development,
        ];

        let mut descriptions = Vec::new();
        for profile in all_profiles
        {
            descriptions.push(profile_description(profile));
        }

        return descriptions;
    }

    pub fn default() -> RenderEngine
    {
        return Graphics3D::default_profile(RenderProfile::Balanced);
    }

    pub fn default_profile(profile: RenderProfile) -> RenderEngine
    {
        return RenderEngine::from_options(profile_description(profile).options);
    }

    pub fn configure(configuration: RenderEngineConfiguration) -> Result<RenderEngine, String>
    {
        let options = build_options(&configuration)?;

        return Ok(RenderEngine::from_options(options));
    }
}
