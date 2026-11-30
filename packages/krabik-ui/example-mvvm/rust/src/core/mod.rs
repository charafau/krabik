//! What every layer uses: the error type the UI sees, the railway toolkit,
//! and the bridge from tokio to the framework's commands.

pub mod error;
pub mod rail;
pub mod task;
