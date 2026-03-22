use crate::artifact::Artifact;
use crate::types::Aabb;

/// Result of validating an [`Artifact`] for structural correctness.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// `true` when no errors were found (warnings are non-fatal).
    pub valid: bool,
    /// Hard errors (e.g. overlapping bounding boxes).
    pub errors: Vec<String>,
    /// Soft warnings (e.g. children floating with no support below them).
    pub warnings: Vec<String>,
}

/// Validate an [`Artifact`] for overlap and gravity issues.
///
/// Two checks are performed:
///
/// 1. **Overlap** — any two children whose axis-aligned bounding boxes
///    intersect produce an error entry.
/// 2. **Floating** — a child whose bottom face is more than `0.01` m above
///    the origin and has no other child directly supporting it from below
///    produces a warning entry.
pub fn validate_artifact(artifact: &Artifact) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // Build world-space bounding boxes by adding the child's transform offset.
    let bboxes: Vec<(usize, Aabb)> = artifact
        .children
        .iter()
        .enumerate()
        .map(|(i, child)| {
            let mesh_bb = child.shape.mesh.bounding_box();
            let offset = child.transform.position;
            (i, Aabb::new(mesh_bb.min + offset, mesh_bb.max + offset))
        })
        .collect();

    // Overlap check: O(n²) pair comparison.
    for i in 0..bboxes.len() {
        for j in (i + 1)..bboxes.len() {
            if bboxes[i].1.intersects(&bboxes[j].1) {
                errors.push(format!(
                    "overlap: child {} and child {} bounding boxes intersect",
                    i, j
                ));
            }
        }
    }

    // Gravity / floating check.
    let ground_tolerance = 0.01;
    for (i, bb) in &bboxes {
        let bottom = bb.min.y;
        if bottom > ground_tolerance {
            // Check whether any other child's top face is within tolerance of
            // this child's bottom face and overlaps it in the XZ plane.
            let supported = bboxes.iter().any(|(j, other_bb)| {
                *j != *i
                    && (other_bb.max.y - bottom).abs() < ground_tolerance
                    && bb.min.x < other_bb.max.x
                    && bb.max.x > other_bb.min.x
                    && bb.min.z < other_bb.max.z
                    && bb.max.z > other_bb.min.z
            });
            if !supported {
                warnings.push(format!(
                    "floating: child {} (bottom y={:.3}) has no ground or support beneath",
                    i, bottom
                ));
            }
        }
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}
