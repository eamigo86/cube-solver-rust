#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CameraStatus {
    Starting,
    Live { width: u32, height: u32 },
    Unavailable(String),
}

/// Each start attempt gets a generation so results from a replaced camera are dropped.
#[derive(Debug)]
pub struct CameraState {
    status: CameraStatus,
    generation: u64,
    active: Option<u32>,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            status: CameraStatus::Starting,
            generation: 0,
            active: None,
        }
    }
}

impl CameraState {
    pub fn status(&self) -> &CameraStatus {
        &self.status
    }

    pub fn begin(&mut self, camera: u32) -> u64 {
        self.generation += 1;
        self.active = Some(camera);
        self.status = CameraStatus::Starting;
        self.generation
    }

    /// Picking the camera already in use only matters as a retry after a failure.
    pub fn wants_switch_to(&self, camera: u32) -> bool {
        self.active != Some(camera) || matches!(self.status, CameraStatus::Unavailable(_))
    }

    /// Returns `false` when `generation` belongs to a replaced attempt.
    pub fn resolve(&mut self, generation: u64, result: Result<(u32, u32), String>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.status = match result {
            Ok((width, height)) => CameraStatus::Live { width, height },
            Err(reason) => CameraStatus::Unavailable(reason),
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_in_starting_status() {
        assert_eq!(CameraState::default().status(), &CameraStatus::Starting);
    }

    #[test]
    fn current_attempt_going_live_is_applied() {
        let mut state = CameraState::default();
        let attempt = state.begin(0);
        assert!(state.resolve(attempt, Ok((1280, 720))));
        assert_eq!(
            state.status(),
            &CameraStatus::Live {
                width: 1280,
                height: 720
            }
        );
    }

    #[test]
    fn current_attempt_failing_makes_camera_unavailable() {
        let mut state = CameraState::default();
        let attempt = state.begin(0);
        assert!(state.resolve(attempt, Err("denied".into())));
        assert_eq!(state.status(), &CameraStatus::Unavailable("denied".into()));
    }

    #[test]
    fn stale_attempt_results_are_ignored() {
        let mut state = CameraState::default();
        let old = state.begin(0);
        let current = state.begin(0);
        assert!(!state.resolve(old, Ok((640, 480))));
        assert_eq!(state.status(), &CameraStatus::Starting);
        assert!(state.resolve(current, Ok((1280, 720))));
    }

    #[test]
    fn beginning_again_returns_to_starting() {
        let mut state = CameraState::default();
        let attempt = state.begin(0);
        state.resolve(attempt, Err("gone".into()));
        state.begin(0);
        assert_eq!(state.status(), &CameraStatus::Starting);
    }

    #[test]
    fn choosing_the_active_camera_again_is_a_no_op_unless_it_failed() {
        let mut state = CameraState::default();
        assert!(state.wants_switch_to(0));
        let attempt = state.begin(0);
        assert!(!state.wants_switch_to(0));
        assert!(state.wants_switch_to(1));
        state.resolve(attempt, Err("busy".into()));
        assert!(state.wants_switch_to(0));
    }

    #[test]
    fn a_live_camera_can_be_lost() {
        let mut state = CameraState::default();
        let attempt = state.begin(0);
        state.resolve(attempt, Ok((1280, 720)));
        assert!(state.resolve(attempt, Err("stream stopped".into())));
        assert_eq!(
            state.status(),
            &CameraStatus::Unavailable("stream stopped".into())
        );
    }
}
