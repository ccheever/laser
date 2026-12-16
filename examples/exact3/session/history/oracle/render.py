"""Render Rust observations. This module also runs in the lead's combined build."""
import json
from pathlib import Path


def flag(x):
    return str(bool(x)).lower()


def case(kind, xs):
    if kind == "between":
        at, tag, slot, arrival, src, call, change = xs
        yield f"let e=ses_between_new(turn: {at}, tag: {tag}, op: {slot}, arrival: {7 if arrival or tag!=1 else 0}, change: {8 if change is not None or tag!=0 else 0}, source: {9 if src is not None or tag!=0 else 0})"
        yield f"if e.turn!={at} or e.tag!={tag} or e.payload!={slot if call else 0}: return false"
        yield f"if e.arrival!={7 if arrival else 0} or e.edit!={8 if change is not None else 0} or e.source!={9 if src is not None else 0}: return false"
        if src is not None:
            yield f"let s=ses_history_source(argument: {flag(src)}, payload: {slot})"
            yield f"if s.tag!={src} or s.payload!={slot}: return false"
        yield f"let raw=SesBetween(turn: {at}, tag: {tag}, payload: {slot}, arrival: 7, edit: 8, source: 9)"
        yield f"if ses_between_call(raw)!={slot if call else 0} or ses_between_edit(raw)!={8 if tag==0 else 0}: return false"
        yield f"return ses_between_call(e)=={slot if call else 0} and ses_between_edit(e)=={8 if change is not None else 0}"
    else:
        raise ValueError(kind)


def replay():
    tests = []
    for i, line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        kind, *xs = json.loads(line)
        tests.append(f"pub fn test_ses_history_{kind}_{i}() -> bool:")
        tests.extend("\t"+s for s in case(kind, xs))
    return "\n".join(tests)+"\n"
