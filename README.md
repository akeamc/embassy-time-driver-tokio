# An `embassy-time-driver` for Tokio

This crates makes it possible to use [`embassy-time`](https://docs.rs/embassy-time/latest/embassy_time/) inside of the [`tokio`](https://docs.rs/tokio/latest/tokio/) runtime.

It intentionally does not export any public API. To enable it across your application, just add an `use` statement like so:

```rust
use embassy_time_driver_tokio as _; // <- This enables embassy-time-driver-tokio

use embassy_time::{Duration, Instant, Timer};

#[tokio::main]
async fn main() {
    let t0 = Instant::now();
    Timer::after_millis(100).await;
    assert!(t0.elapsed() >= Duration::from_millis(100));
}
```
