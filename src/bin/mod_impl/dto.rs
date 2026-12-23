use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulateScenario {
    pub seed: u64,
    pub initial_map_id: u8,
    pub max_frames: u32,
    pub dt: f32,
    pub player_pos: Option<[f32; 2]>,
    pub inputs: Vec<InputBatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputBatch {
    pub start_frame: u32,
    pub end_frame: u32,
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameSnapshot {
    pub frame: u32,
    pub elapsed_time: f32,
    pub map_id: u8,
    pub player_pos: [f32; 2],
    pub player_dir: String,
    pub portal_blocking: bool,
    pub events: Vec<String>,
    pub violations: Vec<String>,
}
