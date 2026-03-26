//! Logging initialization for joshua.

/// Initialize tracing with the `JOSHUA_LOG` environment variable.
///
/// Falls back to `warn` level if the variable is not set.
pub fn try_init() {
    use tracing_subscriber::EnvFilter;
    let filter =
        EnvFilter::try_from_env("JOSHUA_LOG").unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}
