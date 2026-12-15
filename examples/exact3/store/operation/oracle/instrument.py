"""Tap fixture inputs in scratch, leaving Rust and its assertions intact."""
import os
import re
from pathlib import Path

s = Path(os.environ["S"])
r = Path(os.environ["R"])
dst = s / "checks"
dst.mkdir(exist_ok=True)


def agent_call(match):
    name, nonce, body = match.groups()
    args = [x.strip() for x in body.rstrip().rstrip(",").split(",")]
    ev = args.pop()
    epoch = args.pop() if nonce else "None"
    if name == "dry_run":
        func = "preview"
    elif name == "verify_receipt":
        func = "verify"
    elif name == "probe_affordances":
        func = "probe"
        args.insert(-1 if not nonce else len(args), epoch)
        return "crate::compare::probe(" + ",".join(args + [ev]) + ")"
    else:
        func = "authorize"
        if name == "dry_run_authorized":
            args.append("None")
        epoch += ", " + str(name == "authorize_and_evaluate").lower()
    return "crate::compare::" + func + "(" + ",".join(args + [epoch, ev]) + ")"


for path in (r / "tests/checks").glob("*.rs"):
    text = path.read_text().replace("Form::decode(", "crate::compare::decode(")
    text = text.replace('include_str!("../../Cargo.toml")',
                        'include_str!(concat!(env!("R"), "/Cargo.toml"))')
    if path.name == "main.rs":
        text = text.replace("use exact_operation::{evaluate,",
                            "use compare::evaluate; use exact_operation::{")
        text += '\n#[path="' + str(Path("oracle/compare.rs").resolve()) + '"] mod compare;\n'
    if path.name == "agent.rs":
        text = re.sub(r"(dry_run_authorized|dry_run|verify_receipt|authorize_and_evaluate|probe_affordances)(_with_nonce)?\((.*?)\)(?=\s*\.unwrap\(\))",
                      agent_call, text, flags=re.S)
        text = re.sub(r'([rwm])\.footprint\(\)', r'crate::compare::footprint(&\1)', text)
        text = text.replace('crate::compare::decode(&alt_bytes).unwrap().footprint()',
                            'crate::compare::footprint(&crate::compare::decode(&alt_bytes).unwrap())')
    (dst / path.name).write_text(text)
