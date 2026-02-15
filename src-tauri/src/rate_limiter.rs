use std::time::{Duration, Instant};

pub struct RateLimiter {
    second_window_start: Instant,
    second_count: u32,
    rolling_window_start: Instant,
    rolling_count: u32,
    blocked_until: Option<Instant>,
}

impl RateLimiter {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            second_window_start: now,
            second_count: 0,
            rolling_window_start: now,
            rolling_count: 0,
            blocked_until: None,
        }
    }

    pub fn retry_after(&mut self, seconds: u64) {
        self.blocked_until = Some(Instant::now() + Duration::from_secs(seconds.max(1)));
    }

    pub fn reserve_slot(&mut self) -> Option<Duration> {
        let now = Instant::now();

        if let Some(blocked_until) = self.blocked_until {
            if now < blocked_until {
                return Some(blocked_until.saturating_duration_since(now));
            }
            self.blocked_until = None;
        }

        if now.duration_since(self.second_window_start) >= Duration::from_secs(1) {
            self.second_window_start = now;
            self.second_count = 0;
        }

        if now.duration_since(self.rolling_window_start) >= Duration::from_secs(120) {
            self.rolling_window_start = now;
            self.rolling_count = 0;
        }

        if self.second_count >= 18 {
            return Some(
                Duration::from_secs(1)
                    .saturating_sub(now.saturating_duration_since(self.second_window_start)),
            );
        }

        if self.rolling_count >= 90 {
            return Some(
                Duration::from_secs(120)
                    .saturating_sub(now.saturating_duration_since(self.rolling_window_start)),
            );
        }

        self.second_count += 1;
        self.rolling_count += 1;

        None
    }
}
