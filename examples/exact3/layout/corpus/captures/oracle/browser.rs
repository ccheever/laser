use crate::{
    document::Node,
    geometry::{Frame, Frames},
    lc as k, lc_captures as wire,
    ranges::Corpus,
    scroll_hosts::OBSERVATION,
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

pub struct Browser {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    state: [u64; 6],
}
impl Browser {
    #[cfg(test)]
    pub fn start() -> Result<Self, String> {
        Self::start_for(crate::ranges::LEGACY)
    }
    pub fn start_for(corpus: Corpus) -> Result<Self, String> {
        let mut state = [0; 6];
        let mut script = [0; 64];
        let id = wire::id(corpus);
        let n = k::lc_browser_start_for(1, id, &mut state, &mut script).unwrap();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(std::str::from_utf8(&script[..n as usize]).unwrap());
        let child = Command::new("bun")
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn();
        wire::reply(&mut state, child.is_err() as u32);
        let mut child = child.map_err(|e| format!("start Bun for the pinned browser: {e}"))?;
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut browser = Self {
            child,
            input,
            output,
            state,
        };
        let startup = browser.line()?;
        if !k::lc_browser_ready(id, startup.as_bytes(), OBSERVATION.as_bytes()).unwrap() {
            let expected = if corpus.current() {
                OBSERVATION.trim_end()
            } else {
                "ready"
            };
            return Err(format!(
                "unexpected browser startup response {startup:?}; expected {expected:?}"
            ));
        }
        Ok(browser)
    }
    fn line(&mut self) -> Result<String, String> {
        assert_eq!(self.state[2], 2);
        let mut line = Vec::new();
        let read = self.output.read_until(b'\n', &mut line);
        let n = k::lc_browser_line(&line).unwrap();
        wire::reply(&mut self.state, (read.is_err() || n < 0) as u32);
        read.map_err(|e| format!("read browser: {e}"))?;
        if n == -3 {
            return Err("browser exited before replying; see its diagnostic".into());
        }
        if n < 0 {
            return Err("read browser: stream did not contain valid UTF-8".into());
        }
        line.truncate(n as usize);
        Ok(String::from_utf8(line).unwrap())
    }
    pub(crate) fn exchange(&mut self, bytes: &[u8]) -> Result<String, String> {
        if k::lc_browser_submit(&mut self.state, bytes.len().try_into().unwrap(), false).unwrap()
            != 1
        {
            return Err("browser exited before replying; see its diagnostic".into());
        }
        let write = self.input.as_mut().unwrap().write_all(bytes);
        wire::reply(&mut self.state, write.is_err() as u32);
        write.map_err(|e| format!("write browser request: {e}"))?;
        self.line()
    }
    #[cfg(test)]
    fn request(&mut self, value: Value) -> Result<Value, String> {
        let bytes = format!("{value}\n");
        serde_json::from_str(&self.exchange(bytes.as_bytes())?)
            .map_err(|e| format!("invalid browser response: {e}"))
    }
    #[cfg(test)]
    pub fn computed(
        &mut self,
        documents: &[&Node],
        names: &[&str],
    ) -> Result<Vec<Vec<Vec<Option<String>>>>, String> {
        let input = wire::request(documents, false, Some(names));
        wire::computed(&self.exchange(&input)?)
    }
    pub fn capture(&mut self, documents: &[&Node]) -> Result<Vec<Frames>, String> {
        self.capture_html(documents, false, true)?
            .into_iter()
            .collect()
    }
    #[cfg(test)]
    pub fn capture_percent_calc(&mut self, documents: &[&Node]) -> Result<Vec<Frames>, String> {
        self.capture_html(documents, true, true)?
            .into_iter()
            .collect()
    }
    pub fn capture_candidates(
        &mut self,
        documents: &[&Node],
    ) -> Result<Vec<Result<Frames, String>>, String> {
        self.capture_html(documents, false, false)
    }
    fn capture_html(
        &mut self,
        documents: &[&Node],
        calc: bool,
        strict: bool,
    ) -> Result<Vec<Result<Frames, String>>, String> {
        let input = wire::request(documents, calc, None);
        let counts: Vec<_> = documents
            .iter()
            .map(|d| d.count().try_into().unwrap())
            .collect();
        wire::candidates(&self.exchange(&input)?, &counts, strict)
    }
}

pub(crate) fn frame(value: &Value) -> Result<Option<Frame>, String> {
    wire::frame(&serde_json::to_vec(value).unwrap())
}
impl Drop for Browser {
    fn drop(&mut self) {
        let mut op = if self.state[5] == 1 {
            k::lc_browser_submit(&mut self.state, 0, true).unwrap()
        } else {
            self.state[2] as u32
        };
        while op != 8 {
            let status = match op {
                3 => {
                    drop(self.input.take());
                    0
                }
                4 => self.child.wait().is_err() as u32,
                _ => unreachable!(),
            };
            op = wire::reply(&mut self.state, status);
        }
    }
}
