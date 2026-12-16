"""Verify that the shim uses every observed reply, even when K was called.

The generated bindings keep their real call and success check. Mutate
only an initialized answer, not host I/O or a fixture. A shim that calls
K for effect and then returns the stock answer survives this challenge,
which fails the audit. The original skip probes remain independent.
"""
from hashlib import sha256
import json
import re
import subprocess

# Conditions avoid length requests and keep mutated sizes inside the loan.
EDITS = {
    "cp_display_dictionary": "if out_ret>0 && out_ret as usize<=dst.len() { dst[0]=b'?'; }",
    "literal_string": "if out_ret!=u32::MAX { out_ret=u32::MAX; }",
    "control_kind": "if out_ret!=u32::MAX { out_ret=if out_ret==0 {1} else {0}; }",
    "image_page": "out_ret=0;",
    "app_drawers_requested": "if out_ret==1 { out_ret=0; }",
    "check_canvas_colour": "if out_ret>0 { out_ret=0; }",
    "canvas_entry": "if out_ret==1 { out_ret=0; }",
    "scan_required_links": "if out_ret==0 { result[2]^=1; }",
    "required_rows": "out_ret=0;",
    "opener": "out_ret^=1;",
    "registry": "out_ret^=2;",
    "style_visit": "if out_ret==2 { out_ret=0; }",
    "kind_refusals": "if out_ret>0 { out_ret=0; }",
    "vector_ids": "if out_ret>0 { out_ret=0; }",
    "tier2_text_promotions": "out_ret=0;",
    "drawer_roster": "if out_ret>0 { out_ret=0; }",
    "canvas_selection": "if out_ret>=0 && out_ret as usize<=dst.len() { rows[1]^=1; }",
    "drawing_worker": "if out_ret==5 { out_ret=3; }",
    "canvas_fetch": "if out_ret==6 { dst[0]=b'?'; }",
    "canvas": "if out_ret>0 { out_ret=0; }",
    "style_scope": "if out_ret==0 { flags.fill(0); }",
    "invalid_handles": "out_ret=0;",
    "style_requests": "out_ret=0;",
    "style_rows": "out_ret=0;",
    "drawer_error": "if out_ret>0 { dst[0]=b'?'; }",
    "origin_kind": "out_ret=(out_ret+1)%3;",
    "origin_recipe": "out_ret=0x100;",
    "origin_check": "if out_ret>0 { out_ret=0; }",
    "wire_sources": "if out_ret==0 { dst[0]=0; }",
    "wire_diagnostic": "if out_ret>0 && out_ret as usize<=output.len() { output[0]=b'?'; }",
    "wire_links": "if out_ret==0 { dst[2]^=1; }",
    "link_keys": "if out_ret==8 && &keys[..8]==b\"requests\" { keys[..8].copy_from_slice(b\"settings\"); }",
    "wire_registry": "if out_ret==0 { dst[1]^=1; }",
    "wire_origin": "if out_ret==0 { result[0]=(result[0]+1)%3; }",
    "wire_origin_registry": "if out_ret==0 { result[1]^=1; }",
    "clock_entries": "out_ret^=1;",
    "origin_facts": "out_ret^=32;",
    "typed_links": "if out_ret==0 { result[2]^=1; }",
    "code_pairs": "if out_ret>0 { dst.fill(0); }",
    "svg_roots": "if out_ret<u32::MAX-1 { out_ret=0; }",
}
for key in ("image_control_hit", "prompt_fields", "header_search", "press_haptics",
            "pinned_headers", "needs_tier2_text", "uses_box_transforms", "pan_conflict",
            "foreground_blur"):
    EDITS[key] = "if out_ret<2 { out_ret^=1; }"
for key in ("emit_registry", "link_border_grid", "origin_suffix"):
    EDITS[key] = "if out_ret>4 { dst[4]=b'?'; }"
for key in ("opener_text", "origin_arguments", "style_label"):
    EDITS[key] = "if out_ret>0 { dst[0]=b'?'; }"
for key in ("stamp_answers", "presentation_flags", "theme_words", "style_catalogue"):
    EDITS[key] = "if out_ret!=u32::MAX { for v in dst.iter_mut() { *v^=1; } }"


def instrument(text, names):
    selected = set(names)
    found = set()
    def wrap(match):
        symbol, kind, body = match.groups()
        key = symbol.removeprefix("at_")
        name = key.removeprefix("selection_")
        if key not in selected:
            return match[0]
        found.add(key)
        edit = "out_ret = !out_ret;" if kind == "bool" else EDITS[name]
        marker = "LaserError::from_status(st)?;"
        assert body.count(marker)==1 and body.index("laser_"+symbol+"(") < body.index(marker)
        snippet = '''
    if std::env::var("AT_ALTER").as_deref()==Ok("KEY") {
        EDIT
        eprintln!("altered KEY");
    }'''.replace("KEY",key).replace("EDIT",edit)
        return match[0].replace(marker,marker+snippet)
    result = re.sub(r"^pub fn (at_selection_\w+|cp_display_dictionary)\([^\n]*\) -> Result<(\w+), LaserError> \{(.*?^\})",
                    wrap,text,flags=re.M|re.S)
    if found != selected:
        raise ValueError(f"uncontrolled entries {selected-found}")
    return result


# Side-by-side controls in the Rust observer. On the first differing
# record after a successful selected call, feed the checker both the
# adapter answer and the matching answer harvested from unmodified Rust.
# Stop there, before a fixture can assert on a deliberately wrong value.
OBSERVER = r"""
thread_local! {
    static AT_REFERENCE: std::cell::RefCell<Option<(usize,std::io::Lines<std::io::BufReader<std::fs::File>>)>> =
        std::cell::RefCell::new(std::env::var_os("AT_ANSWERS").map(|path| {
            use std::io::BufRead;
            (0, std::io::BufReader::new(std::fs::File::open(path).unwrap()).lines())
        }));
}

fn at_observe(value: std::fmt::Arguments<'_>) {
    AT_REFERENCE.with(|source|{
        let mut state=source.borrow_mut();
        let Some((n,lines))=state.as_mut() else { std::println!("{value}"); return; };
        let stock=lines.next().expect("extra adapter record").unwrap();
        let actual=value.to_string();
        *n+=1;
        if actual!=stock {
            std::println!("{n}");
            if std::env::var_os("AT_RESTORE").is_some() {
                std::println!("{stock}");
            } else {
                std::println!("{actual}");
            }
            std::process::exit(0);
        }
    });
}

macro_rules! println {
    ($($arg:tt)*) => { crate::at_observe(format_args!($($arg)*)) };
}
"""


def verify(binary, tree, env, names, folder, reference):
    expected = reference.read_bytes().splitlines()
    records = {}
    def observe(name, restore):
        flags = dict(env, AT_BYPASS="", AT_ALTER=name, AT_ANSWERS=str(reference))
        flags.pop("AT_RESTORE", None)
        if restore:
            flags["AT_RESTORE"] = "1"
        trial = subprocess.run([binary], cwd=tree, capture_output=True, timeout=240, env=flags)
        lines = trial.stdout.splitlines()
        if trial.returncode or len(lines) != 2:
            raise RuntimeError(f"no observed change from {name}: {trial.returncode}, {trial.stderr[-700:]!r}")
        seq, answer = lines
        number = int(seq)
        if not 1 <= number <= len(expected):
            raise RuntimeError((name, number))
        calls = trial.stderr.splitlines()
        if b"K at_"+name.encode() not in calls or b"altered "+name.encode() not in calls:
            raise RuntimeError("missing successful call or perturbation: "+name)
        json.loads(answer)
        return number, answer

    for name in sorted(names):
        number, actual = observe(name, False)
        stock = expected[number-1]
        if actual == stock:
            raise RuntimeError("ignored K reply in "+name)
        # Use a separate invocation with the identical call and fault.
        # Substitute the corresponding unmodified Rust record at the
        # first observable output. The same dependency check must fail.
        retry, restored = observe(name, True)
        if retry != number or restored != stock:
            raise RuntimeError("undetected stock replacement in "+name)
        records[name] = dict(row=number, actual=sha256(actual).hexdigest(),
                             rust=sha256(stock).hexdigest())
    (folder/"observations.json").write_text(json.dumps(records,indent=2)+"\n")
    return dict(changed_returns=len(records), restored_records_rejected=len(records),
                witnesses=records)
