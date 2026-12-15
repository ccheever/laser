"""Instrument successful returns in a scratch copy of the generated binding."""
from pathlib import Path
import os, re, shutil

def start(tmp):
    folder = tmp/"calls"
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir()
    os.environ["TUI_CALLS"]=str(folder)

def observe(tmp):
    return {p.name for p in (tmp/"calls").iterdir()}

def instrument(tmp):
    path=tmp/"tui.rs"
    if not path.is_file():
        raise ValueError("missing generated bindings")
    src=path.read_text()
    required=set(re.findall(r"^pub fn (tui_\w+)\(",src,re.M))
    assert required
    def mark(match):
        name=match[2]
        return match[1]+'''
    static ONCE: std::sync::Once=std::sync::Once::new();
    ONCE.call_once(|| {
        let dir=std::env::var_os("TUI_CALLS").unwrap();
        std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"),b"returned").unwrap();
    });'''
    src,count=re.subn(r"(^pub fn (tui_\w+)\([^}]+?let st = unsafe [^\n]+\n    LaserError::from_status\(st\)\?;)",mark,src,flags=re.M)
    assert count==len(required)
    path.write_text(src)
    return required

def verify(expected,stock,tests,probes):
    def accept(seen):
        return expected.issubset(seen)
    assert not stock and not accept(stock)
    actual=tests|probes
    assert accept(actual),f"no calls to {expected-actual}"
    refused=[key for key in actual if not accept(actual-{key})]
    assert set(refused)==expected
    return dict(integration_tests=sorted(tests), probe_calls=sorted(probes),
                omitted_calls_refused=len(refused),stock_substitution_refused=True)
