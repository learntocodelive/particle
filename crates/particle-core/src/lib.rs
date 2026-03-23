//! Particle Core — foundational types for the Particle framework.
//!
//! Defines particles (materials), shapes (geometric forms), artifacts (composed objects),
//! and the operations vocabulary (shape, place, compose).

pub mod artifact;
pub mod binary;
pub mod chunk;
pub mod coordinates;
pub mod daynight;
pub mod factory;
pub mod material;
pub mod mesh_gen;
pub mod paint;
pub mod scene;
pub mod shape;
pub mod types;
pub mod validate;
pub mod world;

pub use factory::ShapeFactory;
pub use material::Particle;
pub use material::ParticleRegistry;
pub use shape::Shape;
pub use artifact::Artifact;
