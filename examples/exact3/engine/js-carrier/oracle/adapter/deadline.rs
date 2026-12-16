use crate::k::*;
use std::io::{self, Read, Seek, SeekFrom};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

pub(super) struct Deadline {
    limit: [u64; 2],
    started: Instant,
}
impl Deadline {
    pub(super) fn new(limit: Duration) -> Self {
        Self {
            limit: [limit.as_secs(), limit.subsec_nanos().into()],
            started: Instant::now(),
        }
    }
    fn credit(&self) -> u32 {
        let t = self.started.elapsed();
        jc_clock(
            self.limit[0],
            self.limit[1] as u32,
            t.as_secs(),
            t.subsec_nanos(),
        )
        .unwrap()
    }
    pub(super) fn expired(&self) -> bool {
        self.credit() == 0
    }
    #[cfg(test)]
    pub(super) fn expire_now(&mut self) {
        assert!(jc_expire(&mut self.limit).unwrap())
    }

    pub(super) fn output(&self, command: &mut Command) -> io::Result<Output> {
        let (mut stdout, mut stderr, mut child, mut status) = (None, None, None, None);
        let mut output = Vec::new();
        let mut errors = Vec::new();
        let mut failure = None;
        let mut sleep = 0;
        let mut op = jc_output(0, 0).unwrap();
        loop {
            if op == 16 {
                return Ok(Output {
                    status: status.unwrap(),
                    stdout: output,
                    stderr: errors,
                });
            }
            if op == 17 {
                return Err(failure.unwrap());
            }
            let effect = (|| -> io::Result<u32> {
                match op {
                    1 | 7 => {
                        sleep = self.credit();
                        if sleep == 0 {
                            return Err(io::Error::new(io::ErrorKind::TimedOut, crate::literal(6)));
                        }
                    }
                    2 => stdout = Some(tempfile::tempfile()?),
                    3 => stderr = Some(tempfile::tempfile()?),
                    4 => {
                        command
                            .stdin(Stdio::null())
                            .stdout(stdout.as_ref().unwrap().try_clone()?);
                    }
                    5 => {
                        command.stderr(stderr.as_ref().unwrap().try_clone()?);
                    }
                    6 => child = Some(command.spawn()?),
                    8 => {
                        status = child.as_mut().unwrap().try_wait()?;
                        if status.is_none() {
                            return Ok(2);
                        }
                    }
                    9 => std::thread::sleep(Duration::from_nanos(sleep.into())),
                    10 => child.as_mut().unwrap().kill()?,
                    11 => {
                        child.as_mut().unwrap().wait()?;
                    }
                    12 => {
                        stdout.as_mut().unwrap().seek(SeekFrom::Start(0))?;
                    }
                    13 => {
                        stderr.as_mut().unwrap().seek(SeekFrom::Start(0))?;
                    }
                    14 => {
                        stdout.as_mut().unwrap().read_to_end(&mut output)?;
                    }
                    15 => {
                        stderr.as_mut().unwrap().read_to_end(&mut errors)?;
                    }
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            let result = effect.unwrap_or_else(|e| {
                failure = Some(e);
                1
            });
            op = jc_output(op, result).unwrap()
        }
    }
}
