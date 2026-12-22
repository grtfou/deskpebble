//! Finds out where the app stops when it hangs while a window is built:
//! if the work is not done in time, the log says which step it was at.
//! Nothing is written when all goes well.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::WebviewWindow;

use crate::applog::log_error;

const LIMIT: Duration = Duration::from_secs(5);

/// Watches one piece of work, from `start` until it is dropped.
pub struct StallWatch {
    step: Arc<Mutex<&'static str>>,
    /// Never sent to: dropping it tells the waiting thread to stop.
    _running: Sender<()>,
}

impl StallWatch {
    pub fn start(what: &'static str, first_step: &'static str) -> Self {
        Self::with(LIMIT, first_step, move |step| {
            log_error!("{what}: not done after {} s, stopped at: {step}", LIMIT.as_secs());
        })
    }

    fn with(limit: Duration, first_step: &'static str, report: impl FnOnce(&str) + Send + 'static) -> Self {
        let step = Arc::new(Mutex::new(first_step));
        let (running, stopped) = mpsc::channel::<()>();
        let current = step.clone();
        // A thread of its own: when the app hangs, its main thread is stuck.
        std::thread::spawn(move || {
            if stopped.recv_timeout(limit) == Err(RecvTimeoutError::Timeout) {
                let step = *current.lock().unwrap();
                report(step);
            }
        });
        Self { step, _running: running }
    }

    pub fn step(&self, step: &'static str) {
        *self.step.lock().unwrap() = step;
    }

    /// The last calls on a window only queue work for the main thread; this
    /// keeps watching until the main thread has got through it.
    pub fn until_main_thread_is_free(self, window: &WebviewWindow) {
        self.step("main thread, after the window was built");
        let _ = window.run_on_main_thread(move || drop(self));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_step_it_stopped_at() {
        let (tx, rx) = mpsc::channel();
        let watch = StallWatch::with(Duration::from_millis(100), "one", move |step| tx.send(step.to_string()).unwrap());
        watch.step("two");
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "two");
    }

    #[test]
    fn says_nothing_when_the_work_is_done_in_time() {
        let (tx, rx) = mpsc::channel::<()>();
        let watch = StallWatch::with(Duration::from_secs(60), "one", move |_| tx.send(()).unwrap());
        drop(watch);
        // The thread ends without a report, which closes the channel.
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Err(RecvTimeoutError::Disconnected));
    }
}
