//! Run async code from synchronous code. Joshua's API is synchronous; some crates are not.

use std::future::Future;

use tokio::runtime::{Builder, Handle, Runtime};

use crate::error::Result;

/// A tokio runtime to block on, also if the caller is in another one.
#[derive(Debug)]
pub(crate) struct Blocking(Option<Runtime>);

impl Blocking {
    pub(crate) fn new() -> Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("joshua-async")
            .enable_all()
            .build()?;
        Ok(Self(Some(runtime)))
    }

    /// Wait for the result of a future.
    pub(crate) fn run<F>(&self, future: F) -> F::Output
    where
        F: Future + Send,
        F::Output: Send,
    {
        let Some(runtime) = &self.0 else {
            unreachable!("only `drop` takes the runtime");
        };
        if Handle::try_current().is_err() {
            return runtime.block_on(future);
        }
        // Tokio does not allow to block in a runtime. Another thread is not in one.
        std::thread::scope(
            |scope| match scope.spawn(|| runtime.block_on(future)).join() {
                Ok(output) => output,
                Err(panic) => std::panic::resume_unwind(panic),
            },
        )
    }
}

#[cfg(any(feature = "npc", feature = "multiplayer"))]
impl Blocking {
    /// Run a future in the background.
    pub(crate) fn spawn<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let Some(runtime) = &self.0 else {
            unreachable!("only `drop` takes the runtime");
        };
        runtime.spawn(future)
    }
}

impl Drop for Blocking {
    fn drop(&mut self) {
        // Dropping a runtime waits for its threads, which is not allowed in another one.
        if let Some(runtime) = self.0.take() {
            runtime.shutdown_background();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_inside_and_outside_of_a_runtime() {
        let blocking = Blocking::new().unwrap();
        assert_eq!(blocking.run(async { 1 }), 1);

        let outer = Builder::new_current_thread().build().unwrap();
        outer.block_on(async {
            assert_eq!(blocking.run(async { 2 }), 2);
            drop(blocking);
        });
    }
}
