use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct MapTransitionTracker {
    transition_frames: VecDeque<u32>,
    window_frames: u32,
}

impl MapTransitionTracker {
    pub fn new(window_frames: u32) -> Self {
        Self {
            transition_frames: VecDeque::new(),
            window_frames,
        }
    }

    pub fn record_and_check(&mut self, frame: u32) -> Option<String> {
        self.transition_frames.push_back(frame);
        while self.transition_frames.len() as u32 > self.window_frames {
            self.transition_frames.pop_front();
        }
        if self.transition_frames.len() >= 2 {
            Some(format!(
                "MapBounceLoopDetected: {} map transitions in {} frames",
                self.transition_frames.len(),
                self.window_frames
            ))
        } else {
            None
        }
    }
}


