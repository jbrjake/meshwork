//! The watch over a spawned verify (DESIGN §12b): its wall clock, its
//! output, and what it started. The process the binary spawns is seldom the
//! one doing the work — `cargo` runs the tests, a runner's command is a
//! script or an ssh — so two things that look alike are kept apart.
//!
//! A run is over when the process that was spawned exits. What it wrote
//! is in its pipes by then and is read; a process it left behind that
//! still holds a pipe open (an ssh master kept for the next call, a build
//! daemon) is left to itself, and the verb does not wait on it.
//!
//! A run that passes its clock is ended whole. It is started in a process
//! group of its own, and the timeout kills the group, so a wrapper's child
//! does not carry on after the close was refused. A group of its own is
//! out of reach of the terminal's interrupt, so the binary passes an
//! interrupt, a hangup or a termination on to the group before it dies of
//! the signal itself.
//!
//! Off Unix there is neither group nor signal: the clock ends the process
//! that was spawned, and the verb reads its pipes until they close.

use crate::verify_exec::SpawnError;
use std::process::{Child, Command, ExitStatus};
use std::time::Duration;

/// Start `cmd` where its clock can end everything it starts.
///
/// # Errors
/// The command could not be started.
pub fn spawn(cmd: &mut Command) -> std::io::Result<Child> {
    imp::spawn(cmd)
}

/// Watch `child`, started by [`spawn`], to its exit or to `timeout`: its
/// status, and its stdout and stderr, each kept to `cap` bytes. `name` is
/// the program, for the one error that needs it.
///
/// # Errors
/// The clock expired, and what the child started was ended with it; or
/// the child could not be waited on.
pub fn watch(
    child: Child,
    name: &str,
    timeout: Duration,
    cap: usize,
) -> Result<(ExitStatus, String, String), SpawnError> {
    imp::watch(child, name, timeout, cap)
}

#[cfg(unix)]
mod imp {
    use super::{Child, Command, Duration, ExitStatus, SpawnError};
    use std::io::Read;
    use std::os::fd::{AsRawFd, RawFd};
    use std::os::unix::process::CommandExt;
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::time::Instant;

    /// The process group of the run in flight, for [`pass_on`]; 0 between
    /// runs, when a signal has nothing of ours to end.
    static GROUP: AtomicI32 = AtomicI32::new(0);

    pub(super) fn spawn(cmd: &mut Command) -> std::io::Result<Child> {
        static HANDLERS: std::sync::Once = std::sync::Once::new();
        HANDLERS.call_once(|| {
            for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
                let handler = pass_on as extern "C" fn(libc::c_int) as libc::sighandler_t;
                // SAFETY: `pass_on` is a handler that calls only what a
                // handler may; a signal the caller chose to ignore stays
                // ignored.
                unsafe {
                    if libc::signal(signal, handler) == libc::SIG_IGN {
                        libc::signal(signal, libc::SIG_IGN);
                    }
                }
            }
        });
        let child = cmd.process_group(0).spawn()?;
        GROUP.store(i32::try_from(child.id()).unwrap_or(0), Ordering::SeqCst);
        Ok(child)
    }

    /// End the run in flight, then die of `signal` as if no handler stood.
    extern "C" fn pass_on(signal: libc::c_int) {
        let group = GROUP.load(Ordering::SeqCst);
        // SAFETY: `killpg`, `signal` and `raise` are async-signal-safe,
        // and an atomic load is all that precedes them.
        unsafe {
            if group > 0 {
                libc::killpg(group, libc::SIGKILL);
            }
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }

    pub(super) fn watch(
        mut child: Child,
        name: &str,
        timeout: Duration,
        cap: usize,
    ) -> Result<(ExitStatus, String, String), SpawnError> {
        let mut out = Pipe::of(child.stdout.take(), cap);
        let mut err = Pipe::of(child.stderr.take(), cap);
        let started = Instant::now();
        let ended = loop {
            await_output(out.fd(), err.fd());
            // Asked before the pipes are read: when the run has exited,
            // what it wrote is in them by now, and this read takes it.
            let state = child.try_wait();
            out.take();
            err.take();
            match state {
                Ok(Some(status)) => break Ok(status),
                Ok(None) if started.elapsed() >= timeout => {
                    if let Ok(group) = libc::pid_t::try_from(child.id()) {
                        // SAFETY: a signal to the group this child leads.
                        unsafe {
                            libc::killpg(group, libc::SIGKILL);
                        }
                    }
                    let _ = child.wait();
                    break Err(SpawnError::Timeout(timeout));
                }
                Ok(None) => {}
                Err(e) => break Err(SpawnError::Other(format!("wait {name}: {e}"))),
            }
        };
        GROUP.store(0, Ordering::SeqCst);
        Ok((ended?, out.text(), err.text()))
    }

    /// Sleep until either pipe has something to read, 25 ms at most. A
    /// pipe that has closed is `-1`, which `poll` passes over.
    fn await_output(out: RawFd, err: RawFd) {
        let watch = |fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let mut fds = [watch(out), watch(err)];
        // SAFETY: `fds` is two initialised entries, and two is the count.
        unsafe {
            libc::poll(fds.as_mut_ptr(), 2, 25);
        }
    }

    /// One of the child's pipes, read without blocking: what it holds now
    /// is taken, and a read that would wait returns to the clock.
    struct Pipe<R> {
        stream: Option<R>,
        kept: Vec<u8>,
        cap: usize,
    }

    impl<R: Read + AsRawFd> Pipe<R> {
        fn of(stream: Option<R>, cap: usize) -> Self {
            let stream = stream.filter(|stream| {
                let fd = stream.as_raw_fd();
                // SAFETY: `fd` is this process's open read end, and only
                // its status flags are read and set.
                unsafe {
                    let flags = libc::fcntl(fd, libc::F_GETFL);
                    flags >= 0 && libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) >= 0
                }
            });
            Self {
                stream,
                kept: Vec::new(),
                cap,
            }
        }

        fn fd(&self) -> RawFd {
            self.stream.as_ref().map_or(-1, AsRawFd::as_raw_fd)
        }

        /// Take what the pipe holds now, keeping it to the cap and
        /// dropping the rest so a chatty child never blocks on a full
        /// pipe. A megabyte a call at most, more than a pipe holds: a
        /// writer that never pauses does not keep the clock waiting.
        fn take(&mut self) {
            let mut buf = [0u8; 16_384];
            for _ in 0..64 {
                let Some(stream) = self.stream.as_mut() else {
                    return;
                };
                match stream.read(&mut buf) {
                    Ok(0) => self.stream = None,
                    Ok(n) => {
                        let room = self.cap.saturating_sub(self.kept.len());
                        self.kept.extend_from_slice(&buf[..n.min(room)]);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return,
                    Err(_) => self.stream = None,
                }
            }
        }

        fn text(&self) -> String {
            String::from_utf8_lossy(&self.kept).into_owned()
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use super::{Child, Command, Duration, ExitStatus, SpawnError};
    use std::io::Read;
    use std::time::Instant;

    pub(super) fn spawn(cmd: &mut Command) -> std::io::Result<Child> {
        cmd.spawn()
    }

    pub(super) fn watch(
        mut child: Child,
        name: &str,
        timeout: Duration,
        cap: usize,
    ) -> Result<(ExitStatus, String, String), SpawnError> {
        // Drain pipes on threads: the cap bounds what we keep, while the
        // drain keeps a chatty child from blocking on a full pipe.
        let stdout = drain(child.stdout.take(), cap);
        let stderr = drain(child.stderr.take(), cap);

        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() >= timeout => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(SpawnError::Timeout(timeout));
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                Err(e) => return Err(SpawnError::Other(format!("wait {name}: {e}"))),
            }
        };
        Ok((
            status,
            stdout.join().unwrap_or_default(),
            stderr.join().unwrap_or_default(),
        ))
    }

    /// Read a pipe to the byte cap, then keep draining into the void so the
    /// child never blocks; lossy-decode what was kept.
    fn drain<R: Read + Send + 'static>(
        stream: Option<R>,
        cap: usize,
    ) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let Some(mut stream) = stream else {
                return String::new();
            };
            let mut kept = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let room = cap.saturating_sub(kept.len());
                        kept.extend_from_slice(&buf[..n.min(room)]);
                    }
                }
            }
            String::from_utf8_lossy(&kept).into_owned()
        })
    }
}
