//! Shared server state.

/// Application state shared across all route handlers.
///
/// Currently empty — will hold a database pool and other shared
/// resources once persistence is added.
#[derive(Debug, Clone)]
pub struct AppState {
    // Will hold DB pool, config, etc.
}

impl AppState {
    /// Create a new `AppState` instance.
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
