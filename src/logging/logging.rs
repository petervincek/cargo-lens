use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;

pub fn setup_tracing_logger() -> WorkerGuard {
    let file_appender = tracing_appender::rolling::never(".", "cargo-lens.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_max_level(Level::DEBUG)
        .init();
    guard
}
