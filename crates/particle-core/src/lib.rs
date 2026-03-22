//! Particle Core — foundational types for the Particle framework.
//!
//! Defines particles (materials), shapes (geometric forms), artifacts (composed objects),
//! and the operations vocabulary (shape, place, compose).

pub mod artifact;
pub mod factory;
pub mod material;
pub mod mesh_gen;
pub mod paint;
pub mod shape;
pub mod types;
pub mod validate;

pub use factory::ShapeFactory;
pub use material::Particle;
pub use material::ParticleRegistry;
pub use shape::Shape;
pub use artifact::Artifact;
