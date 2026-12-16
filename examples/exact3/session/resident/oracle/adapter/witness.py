"""Freeze the adapter call sites and record which generated bindings Cargo reaches."""
from collections import Counter
from pathlib import Path
import json
import re


def sites(source):
    calls = re.findall(r"resident_k::((?:ses_|sa_)\w+)\(", source)
    owner = source[source.index("struct ResidentIndex("):]
    calls.extend("tickets."+name for name in re.findall(r"\.(\w+)\(0(?:, [^\n;]*)?\)\.unwrap\(", owner) if name != "create")
    return Counter(calls)


def entries(source):
    current = sites(source)
    expected = json.loads(Path("oracle/adapter/sites.json").read_text())
    assert current == expected, (current, expected)
    return sorted(name for name in current if not name.startswith("tickets."))


def instrument(source, directory):
    def mark(m):
        name = ("tickets." if m[1] else "") + m[2]
        if not (m[1] or name.startswith(("sa_", "ses_"))):
            return m[0]
        path = json.dumps(str(directory / name))
        return m[0]+"""
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| { std::fs::File::create("""+path+""").unwrap(); });
"""
    return re.sub(r"^ *pub fn (r#)?(\w+)\(.*?\) -> Result<.*?> \{", mark, source, flags=re.M)
