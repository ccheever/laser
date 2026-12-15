"""Run the original assertions against the unmodified crate, tapping inputs for K."""
import os
from pathlib import Path
s=Path(os.environ["S"])
r=Path(os.environ["R"])
dst=s/'checks'
dst.mkdir(exist_ok=True)
for path in (r/'tests/checks').glob('*.rs'):
    text=path.read_text().replace('Form::decode(', 'crate::compare::decode(')
    text=text.replace('include_str!("../../Cargo.toml")','include_str!(concat!(env!("R"), "/Cargo.toml"))')
    if path.name=='main.rs':
        text=text.replace('use exact_operation::{evaluate,', 'use compare::evaluate; use exact_operation::{')
        text+='\n#[path="'+str(Path('oracle/compare.rs').resolve())+'"] mod compare;\n'
        # Keep fixture logging outside the original allocation counter.
        text=text.replace('let (result, count) = allocation_count(work);','let (result, count) = allocation_count(work);')
    (dst/path.name).write_text(text)
