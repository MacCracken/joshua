//! Logging initialization for joshua.

/// Initialize tracing with the `JOSHUA_LOG` environment variable.
///
/// Falls back to `warn` level if the variable is not set. Does nothing if the application
/// has already installed a `tracing` subscriber.
pub fn try_init() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_env("JOSHUA_LOG").unwrap_or_else(|_| EnvFilter::new("warn"));
    // `init` would panic if there is a subscriber.
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

#[cfg(test)]
mod tests {
    #[test]
    fn second_init_does_not_panic() {
        super::try_init();
        super::try_init();
    }
}
