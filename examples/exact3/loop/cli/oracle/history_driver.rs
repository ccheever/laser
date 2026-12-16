// Run in a disposable sibling of timings.rs. The generator appends
// the original previous_seconds verbatim. Keep Timings and Unit private.
use super::*;
pub struct Reader(timings::Timings);
impl Reader {
    pub fn new(lines: &str) -> Self {
        Self(timings::Timings::parse_at(timings::FILE, lines, || {}).unwrap())
    }
    pub fn lookup(
        &self,
        name: &str,
        prep: Option<&str>,
        tool: Option<&str>,
        ms: Option<u64>,
    ) -> u64 {
        let command = Command {
            command: name.into(),
            ..Command::default()
        };
        let mut unit = crate::units::Unit::default();
        unit.build_prepare = prep.map(String::from);
        unit.tool_build = tool.map(String::from);
        unit.measured_ms = ms;
        previous_seconds(&self.0, &command, Some(&unit)).to_bits()
    }
}
