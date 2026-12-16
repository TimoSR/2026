// Table of contents of the application's controllers.

#[path = "users/_mod.rs"]
mod users;

pub use users::{UserStore, UsersController};
