//! A loaded stage: its scene, notefield and static/dynamic split.

use chunithm_acroarts::{AfncScene, NoteFieldStyle};

/// Loaded stage scene + extracted notefield styling + full 3D `nf_*.afb` scene.
#[derive(Debug, Clone)]
pub struct LoadedStage {
    pub id: String,
    pub stage_scene: AfncScene,
    pub notefield: NoteFieldStyle,
    pub notefield_scene: Option<AfncScene>,
    pub stage_vertex_count: usize,
    /// Precomputed static/dynamic split for the default motion, the only one `BgStageObject` plays.
    pub stage_split: chunithm_acroarts::StageStaticSplit,
    /// Whether `notefield_scene` contains any time-varying animation (otherwise cached once).
    pub notefield_animated: bool,
}

impl LoadedStage {
    #[must_use]
    pub fn stage_split(&self) -> &chunithm_acroarts::StageStaticSplit {
        &self.stage_split
    }
}
