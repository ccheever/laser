"""Freeze the adapter call sites and record which generated bindings Cargo reaches."""
from collections import Counter
from pathlib import Path
import json
import hashlib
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
    # Freeze the consumers too. The independent behavioral gates perturb
    # the actual value in the Rust unit test executable.
    digest = hashlib.sha256(source.encode()).hexdigest()
    assert digest == Path("oracle/adapter/overlay.sha256").read_text().strip(), "unexpected adapter body"
    return sorted(name for name in current if not name.startswith("tickets."))


def instrument(source, directory):
    """Perturb the generated binding before or after the native call, one per process."""
    expected = json.loads(Path("oracle/adapter/sites.json").read_text())

    def mark(m):
        name = ("tickets." if m["owner"] else "") + m["name"]
        if name not in expected:
            return m[0]
        altered = {"ses_resident_may_drain":"!value",
                   "tickets.lookup":"if value==0 {1} else {0}"}.get(name,"Default::default()")
        tag = json.dumps(name)
        return m["head"]+"""
    if crate::fault("skip", """+tag+""") { return Ok(Default::default()); }
    let value = (|| -> """+m["result"]+""" {"""+m["body"]+"""
    })()?;
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        let dir = std::env::var_os("RESIDENT_TRACE")
            .map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from("""+json.dumps(str(directory))+"""));
        std::fs::File::create(dir.join("""+tag+""")).unwrap();
    });
    if crate::fault("change", """+tag+""") { return Ok("""+altered+"""); }
    Ok(value)
"""+m["end"]

    return re.sub(r"(?P<head>^(?P<indent> *)pub fn (?P<owner>r#)?(?P<name>\w+)\([^\n]*?\) -> (?P<result>Result<[^\n]*?>) \{)"
                  r"(?P<body>.*?)(?P<end>^(?P=indent)\})",mark,source,flags=re.M|re.S)


def verify_fallbacks(source):
    """Reproduce both call-preserving substitutions from the review."""
    drain = 'resident_k::ses_resident_may_drain(self.seen.engine, self.seen.presented).unwrap()'
    contains = 'self.lookup(ticket).is_some()'
    for original, answer in [(drain, 'self.seen.presented == self.seen.engine'),
                             (contains, 'self.keys().contains(ticket)')]:
        assert source.count(original) == 1
        changed = source.replace(original, '{ let _ = '+original+'; '+answer+' }')
        assert sites(source)==sites(changed)
        try:
            entries(changed)
        except AssertionError:
            continue
        raise AssertionError("Rust fallback escaped the overlay check")
    return ["may_drain","contains"]
