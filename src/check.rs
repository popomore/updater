use std::{
    io::{self, Read, Seek},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

pub fn run(cmd: &mut Command, timeout: Duration) -> io::Result<Output> {
    // Anonymous files avoid pipe backpressure and waiting for inherited writers.
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            #[cfg(unix)]
            {
                use rustix::process::{Pid, Signal, kill_process_group};
                if let Some(group) = Pid::from_raw(child.id() as i32) {
                    let _ = kill_process_group(group, Signal::KILL);
                }
            }
            let _ = child.kill();
            child.wait()?;
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("check timed out after {}s", timeout.as_secs()),
            ));
        }
        thread::sleep(remaining.min(Duration::from_millis(20)));
    };
    let mut output = Output {
        status,
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    stdout.rewind()?;
    stderr.rewind()?;
    stdout.read_to_end(&mut output.stdout)?;
    stderr.read_to_end(&mut output.stderr)?;
    Ok(output)
}
