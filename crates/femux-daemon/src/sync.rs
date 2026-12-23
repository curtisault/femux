//! What keeps one panic from ending the daemon (REQ-LIFE-001): locks a panic does not poison,
//! and long-lived tasks that start again after one. The panic hook logs the panic itself.

use std::future::Future;
use std::time::Duration;

/// `std::sync::Mutex` without poisoning. A panic while a lock is held may leave that one change
/// half made; refusing the lock ever after would leave a daemon that accepts connections,
/// answers none and cannot save its state.
#[derive(Debug, Default)]
pub struct Mutex<T>(std::sync::Mutex<T>);

impl<T> Mutex<T> {
    pub fn new(v: T) -> Mutex<T> {
        Mutex(std::sync::Mutex::new(v))
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Runs `task` until it returns, starting it again `pause` after a panic.
pub async fn keep_running<F>(pause: Duration, task: impl Fn() -> F)
where
    F: Future<Output = ()> + Send + 'static,
{
    while let Err(e) = tokio::spawn(task()).await {
        if !e.is_panic() {
            return;
        }
        tokio::time::sleep(pause).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn a_task_that_panics_starts_again_until_it_returns() {
        let runs = Arc::new(AtomicU32::new(0));
        let r = runs.clone();
        keep_running(Duration::from_millis(1), move || {
            let r = r.clone();
            async move {
                assert!(r.fetch_add(1, Ordering::SeqCst) == 2, "not yet");
            }
        })
        .await;
        assert_eq!(runs.load(Ordering::SeqCst), 3);
    }
}
