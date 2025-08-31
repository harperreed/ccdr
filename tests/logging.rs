use tracing_subscriber::{fmt, EnvFilter};

#[test]
fn test_tracing_subscriber_initialization() {
    // Initialize subscriber with test writer to capture logs
    let subscriber = fmt()
        .with_env_filter(EnvFilter::new("debug"))
        .with_test_writer()
        .finish();

    // Test that setting subscriber doesn't panic
    let _guard = tracing::subscriber::set_default(subscriber);

    // Test that we can emit a log without panicking
    tracing::debug!("test log message");
    tracing::info!("test info message");

    // If we reach here without panic, the test passes
}
