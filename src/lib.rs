//! embassy-time driver backed by Tokio.
//!
//! Add this crate as a dependency to use [`embassy_time`] in a Tokio application.
//! No configuration is required; simply linking this crate registers the driver.
//!
//! The tick rate is fixed at 1 MHz (1 µs per tick).

use std::sync::OnceLock;
use std::task::Waker;
use std::time::Duration;

use embassy_time_driver::Driver;
use tokio::time::Instant;

struct TokioDriver {
    start: OnceLock<Instant>,
}

impl TokioDriver {
    const fn new() -> Self {
        Self {
            start: OnceLock::new(),
        }
    }

    fn start(&self) -> Instant {
        *self.start.get_or_init(Instant::now)
    }
}

impl Driver for TokioDriver {
    fn now(&self) -> u64 {
        self.start().elapsed().as_micros() as u64
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        let deadline = self.start() + Duration::from_micros(at);
        let waker = waker.clone();
        // Intentionally fire-and-forget: sleep_until and wake are infallible.
        drop(tokio::spawn(async move {
            tokio::time::sleep_until(deadline).await;
            waker.wake();
        }));
    }
}

embassy_time_driver::time_driver_impl!(static DRIVER: TokioDriver = TokioDriver::new());

#[cfg(test)]
mod tests {
    use embassy_time::{Duration, Timer};

    #[tokio::test]
    async fn timer_fires_after_delay() {
        let start = std::time::Instant::now();
        Timer::after(Duration::from_millis(50)).await;
        assert!(start.elapsed() >= std::time::Duration::from_millis(50));
    }

    #[tokio::test]
    async fn now_is_monotonic() {
        let a = embassy_time_driver::now();
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let b = embassy_time_driver::now();
        assert!(b > a);
    }
}
