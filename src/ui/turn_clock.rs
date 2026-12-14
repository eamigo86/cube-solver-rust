use std::time::Duration;

use super::cube3d::turn_duration;
use crate::application::speed::AnimationSpeed;

/// Progress through a queue of quarter turns, in turns. Each frame adds `dt / turn_duration`
/// at the speed in force, so a speed change re-times the rest of the turn without moving it.
#[derive(Debug, Default)]
pub struct TurnClock {
    turns: f32,
}

impl TurnClock {
    pub fn reset(&mut self) {
        self.turns = 0.0;
    }

    pub fn advance(&mut self, dt: Duration, speed: AnimationSpeed) {
        self.turns += dt.as_secs_f32() / turn_duration(speed).as_secs_f32();
    }

    /// Whole turns finished since the last call; the fraction stays for the next turn.
    pub fn take_completed(&mut self) -> usize {
        let done = self.turns.floor();
        self.turns -= done;
        done as usize
    }

    /// Progress through the turn in flight, in 0..1.
    pub fn progress(&self) -> f32 {
        self.turns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn progress_follows_elapsed_time_over_the_turn_duration() {
        let mut clock = TurnClock::default();
        clock.advance(ms(260), AnimationSpeed::default());
        assert_eq!(clock.take_completed(), 0);
        assert!((clock.progress() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_speed_change_keeps_the_progress_made_and_re_times_the_rest() {
        let mut clock = TurnClock::default();
        clock.advance(ms(260), AnimationSpeed::default());
        let before = clock.progress();
        clock.advance(ms(0), AnimationSpeed::new(3.0));
        assert_eq!(clock.progress(), before);
        clock.advance(ms(130), AnimationSpeed::new(2.0));
        assert_eq!(clock.take_completed(), 1);
    }

    #[test]
    fn a_turn_completes_once_and_carries_the_overflow_into_the_next() {
        let mut clock = TurnClock::default();
        clock.advance(ms(676), AnimationSpeed::default());
        assert_eq!(clock.take_completed(), 1);
        assert!((clock.progress() - 0.3).abs() < 1e-3);
        assert_eq!(clock.take_completed(), 0);
    }

    #[test]
    fn a_long_frame_completes_several_turns() {
        let mut clock = TurnClock::default();
        clock.advance(ms(1300), AnimationSpeed::default());
        assert_eq!(clock.take_completed(), 2);
    }

    #[test]
    fn reset_starts_the_next_animation_from_zero() {
        let mut clock = TurnClock::default();
        clock.advance(ms(300), AnimationSpeed::default());
        clock.reset();
        assert_eq!(clock.progress(), 0.0);
    }
}
