//! State of an external service: its snapshot, or why it is unavailable.

/// Every service task stores one of these instead of panicking on failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState<T> {
    Ready(T),
    Unavailable(&'static str),
}
