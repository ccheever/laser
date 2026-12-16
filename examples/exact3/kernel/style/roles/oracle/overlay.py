"""Keep the public Rust types, host primitives and verbatim test module."""
from pathlib import Path
import re

here=Path(__file__).parent

def apply(dest):
    root=dest/'kernel/style/src/style'
    p=root/'roles.rs'
    original=p.read_text()
    def section(a,b):
        start=original.index(a)
        return original[start:original.index(b,start)]
    chunks=[
        section('use super::{Color, ColorValue}', 'use std::collections::BTreeMap'),
        section('use std::sync::atomic','fn strip_prefix_ascii_ci'),
        section('#[derive(Debug, Clone, Copy, PartialEq, Eq)]','/// The column this process'),
        section('static NEUTRAL:',"/// A role's light and dark"),
        section('#[derive(Debug, Clone, PartialEq, Eq)]','/// What a host reported'),
        section('mod session;', 'impl ColorValue {'),
    ]
    literal=re.search(r'KS_STYLE_ROLES_SCHEME_COLOR: Slice\[u8\]=b(".*")', (here.parent/"css.lsrk").read_text())[1]
    chunks.append("pub const SCHEME_COLOR: &str = "+literal+";")
    for name in ('role','report','adapter/output','adapter/color','adapter/resolve','adapter/css'):
        chunks.append((here/(name+'.rs')).read_text())
    chunks.append(original[original.index('#[cfg(test)]'):])
    p.write_text('\n'.join(chunks))
    p=root/'roles/session.rs'
    original=p.read_text()
    start=original.index("fn unbound(")
    p.write_text((here/"session.rs").read_text()+original[start:original.index("\n}",start)+2]+"\n")
