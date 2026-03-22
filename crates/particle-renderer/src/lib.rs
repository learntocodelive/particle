//! Particle Renderer -- wgpu-based headless renderer.
//!
//! Renders [`Artifact`] objects to PNG images from configurable camera angles
//! using GPU-accelerated offscreen rendering with basic diffuse lighting.
//!
//! # Example
//!
//! ```no_run
//! use particle_core::artifact::Artifact;
//! use particle_core::material::ParticleRegistry;
//! use particle_renderer::{render_preview, PreviewOptions, CameraAngle};
//!
//! let artifact = Artifact::new("cube", vec![]);
//! let registry = ParticleRegistry::new();
//! let png = render_preview(&artifact, &registry, &PreviewOptions {
//!     angle: CameraAngle::Perspective,
//!     width: 512,
//!     height: 512,
//! });
//! ```

mod renderer;

use particle_core::artifact::Artifact;
use particle_core::material::ParticleRegistry;

/// Camera angle for rendering an artifact preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraAngle {
    /// Looking at the artifact from +Z.
    Front,
    /// Looking at the artifact from -Z.
    Back,
    /// Looking at the artifact from -X.
    Left,
    /// Looking at the artifact from +X.
    Right,
    /// Looking at the artifact from +Y (bird's eye).
    Top,
    /// Looking at the artifact from -Y.
    Bottom,
    /// Looking at the artifact from a 3/4 perspective (+X, +Y, +Z).
    Perspective,
}

/// Options for controlling preview rendering.
#[derive(Debug, Clone)]
pub struct PreviewOptions {
    /// Camera angle to render from.
    pub angle: CameraAngle,
    /// Output image width in pixels.
    pub width: u32,
    /// Output image height in pixels.
    pub height: u32,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self {
            angle: CameraAngle::Perspective,
            width: 512,
            height: 512,
        }
    }
}

/// Errors that can occur during rendering.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// The artifact has no geometry to render.
    #[error("artifact contains no renderable geometry")]
    EmptyArtifact,

    /// No suitable GPU adapter was found.
    #[error("no suitable GPU adapter found (headless rendering requires GPU or software fallback)")]
    NoAdapter,

    /// Failed to create the GPU device.
    #[error("GPU device creation failed: {0}")]
    DeviceError(String),

    /// Failed to read pixels back from the GPU.
    #[error("failed to read rendered pixels from GPU")]
    ReadbackFailed,

    /// Failed to encode the image as PNG.
    #[error("PNG encoding failed")]
    ImageEncodeFailed,
}

/// Render an artifact to PNG bytes from the specified camera angle.
///
/// Returns the PNG-encoded image as a byte vector, or a [`RenderError`] if
/// rendering fails (e.g., no GPU adapter available in a headless CI environment).
///
/// # Arguments
///
/// * `artifact` - The artifact to render.
/// * `registry` - Particle registry for looking up material colors.
/// * `options` - Rendering options (camera angle, output dimensions).
pub fn render_preview(
    artifact: &Artifact,
    registry: &ParticleRegistry,
    options: &PreviewOptions,
) -> Result<Vec<u8>, RenderError> {
    renderer::render(artifact, registry, options)
}

/// Render an artifact from all six orthographic angles plus the perspective view.
///
/// Returns a vector of `(CameraAngle, PNG bytes)` pairs for each successfully
/// rendered angle. Angles that fail to render are silently skipped.
pub fn render_preview_all(
    artifact: &Artifact,
    registry: &ParticleRegistry,
    width: u32,
    height: u32,
) -> Vec<(CameraAngle, Vec<u8>)> {
    let angles = [
        CameraAngle::Front,
        CameraAngle::Back,
        CameraAngle::Left,
        CameraAngle::Right,
        CameraAngle::Top,
        CameraAngle::Bottom,
        CameraAngle::Perspective,
    ];

    angles
        .iter()
        .filter_map(|&angle| {
            let opts = PreviewOptions {
                angle,
                width,
                height,
            };
            render_preview(artifact, registry, &opts)
                .ok()
                .map(|png| (angle, png))
        })
        .collect()
}
