"""In the disposable probe only, substitute one original Scope method at a time."""
import os
import re
import subprocess

# Keep the public methods and the crate-visible push_name_at. install_frame
# is a private adapter helper with no corresponding Rust entry.
METHOD = re.compile(r"^    pub(?:\(crate\))? fn (\w+)\(.*?\) [^{\n]*\{", re.M)


def stock_body(name, body):
    if name == "suggest":
        return "let name = key;\n" + body
    # The adapter stores a write as five words instead of a (Span, u32)
    # pair. Convert only at this control's boundary. Selection, ordering
    # and insertion still execute the original Rust method body.
    if name == "write_id":
        return """
        let writes: Vec<_> = self.write_ids.chunks_exact(5).map(|w|
            (Span::at(w[0], w[1], w[2], w[3]), w[4])).collect();
        """ + body.replace("self.write_ids", "writes")
    if name == "push_write_id":
        return "let mut writes = Vec::new();\n" + body.replace("self.write_ids", "writes") + """
        for (at, id) in writes {
            self.write_ids.extend(dr_input::span(at));
            self.write_ids.push(id);
        }
        """
    return body


def install(src, original):
    reference = (original / "lib.rs").read_text().split("impl Scope {", 1)[1].split("\n}", 1)[0]
    bodies = {m[1]: reference[m.end():].split("\n    }", 1)[0]
              for m in METHOD.finditer(reference)}
    path = src / "dr_scope.rs"
    code = path.read_text()
    names = METHOD.findall(code)
    assert names and len(names) == len(set(names)) and set(names) == set(bodies)

    def inject(m):
        name = m[1]
        body = stock_body(name, bodies[name])
        return m[0] + f"""
        if std::env::var("CT_STOCK_METHOD").as_deref() == Ok("{name}") {{
            return {{ {body} }};
        }}
        """

    path.write_text(METHOD.sub(inject, code))
    return names


def compare(work, names, expected, stage):
    def trace(method):
        stage["commands"].append(f"CT_DRIVER_TRACE=1 CT_STOCK_METHOD={method} ./after")
        result = subprocess.run(["./after"], cwd=work, text=True, capture_output=True,
                                env=dict(os.environ, CT_DRIVER_TRACE="1", CT_STOCK_METHOD=method),
                                timeout=30, check=True)
        assert result.stdout == expected, ("stock substitution changed answers", method)
        calls = result.stderr.splitlines()
        assert calls and all(re.fullmatch(r"ct_driver_\w+ [0-9]+", s) for s in calls)
        return calls

    # Each Scope operation uses a different (export, selector) pair.
    # A stock replacement must remove precisely its calls from the trace,
    # even though every observed answer still agrees with stock Rust.
    baseline = trace("")
    rejected = {}
    for name in names:
        observed = trace(name)
        missing = set(baseline) - set(observed)
        assert len(missing) == 1, ("undetected method bypass", name, missing)
        selector, = missing
        assert observed == [v for v in baseline if v != selector], name
        rejected[name] = dict(selector=selector, omitted=len(baseline) - len(observed))
    assert len(names) == len({r["selector"] for r in rejected.values()}) == len(set(baseline))
    stage["stock_substitutions"] = rejected
    stage["traced_calls"] = len(baseline)
    print("Detected", len(rejected), "stock Scope substitutions across", len(baseline), "K calls")
