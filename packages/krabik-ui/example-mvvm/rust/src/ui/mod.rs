//! The screens. Each is three files:
//!
//! - `state.rs`: what the screen shows, as plain data.
//! - `view_model.rs`: the state plus the injected dependencies; `update`
//!   turns a message into a state change and, for I/O, a repository task.
//! - `view.rs`: a function from the state to widgets. It reads the state and
//!   sends messages, nothing else.

pub mod common;
pub mod load;
pub mod new_post;
pub mod post_detail;
pub mod posts;
