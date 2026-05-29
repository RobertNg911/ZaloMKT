pub mod models;
pub mod error_codes;
pub mod queue;

// handler module will be created in Task 2
#[cfg(not(test))]
pub mod handler;
#[cfg(test)]
pub mod handler {
    // Stub for compilation during Task 1 tests
}
