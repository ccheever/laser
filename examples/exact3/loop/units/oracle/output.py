"""Unit::missing_requirements through the published output table of
shared/process_output.lsrk.

The adapter keeps the stock body as lo_stock_missing_requirements for the
contract, and appends output_adapter.rs: each requirement's command and
Output go to K, which writes the message."""
from pathlib import Path


def adapter(dest):
    p = dest/'loop/src/units.rs'
    s = p.read_text()
    use = 'use crate::process::{capture, tail, Output};\n'
    assert s.count(use) == 1
    # Only the stock body, kept for the contract, still cuts a log in Rust.
    s = s.replace(use, 'use crate::process::{capture, Output};\n#[cfg(test)]\nuse crate::process::tail;\n')
    head = '    pub(crate) fn missing_requirements<E>(\n'
    assert s.count(head) == 1
    s = s.replace(head, '''    pub(crate) fn missing_requirements<E>(
        &self,
        mut run: impl FnMut(&str) -> Result<Output, E>,
    ) -> Result<Option<String>, E> {
        let mut runs = LoRequirementRuns::default();
        for command in &self.requires {
            let output = run(command)?;
            runs.push(command, &output);
        }
        Ok(runs.missing(2000))
    }

    #[cfg(test)]
    fn lo_stock_missing_requirements<E>(
''')
    assert s.count('tail(output.log.trim(), 2000)') == 1
    p.write_text(s+'\n'+Path('oracle/output_adapter.rs').read_text())
