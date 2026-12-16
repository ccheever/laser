import json
from pathlib import Path


def replay():
    tests = []
    for i, line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        tag, *args = json.loads(line)
        title = f"pub fn test_ses_resident_{tag}_{i}() -> bool:"
        if tag == "mount":
            site, uid, addr, want, use = args
            present = str(uid is not None).lower()
            body = [f"let m=ses_resident_mount(site: {site}, present: {present}, id: {uid or 0}, keys: 9)",
                    f"if m.keys!=9 or m.address!={addr}: return false",
                    f"return ses_resident_site(m.address)=={want} and ses_resident_use(m.address)=={use if use is not None else 2**32}"]
        elif tag == "digest":
            prefix, data, expected = args
            body = [f"return ses_resident_digest(prefix: {prefix}, data: b{json.dumps(data)})=={expected}"]
        elif tag == "auth":
            claim, held, archived, counts, verdict = args
            def cap(row):
                a, b, c, d, e = row or [0]*5
                return f"SesCapability(session: {a}, generation: {b}, owner: {c}, kind: {d}, ticket: {e})"
            body = [f"let claim={cap(claim)}", f"let held={cap(held)}", f"let retired={cap(archived)}",
                    f"let initial=ses_resident_holder(claim:, present: {str(bool(held)).lower()}, held:)",
                    f"if (initial==0 or initial==6)!={str(bool(counts[1])).lower()}: return false",
                    f"if (initial!=0)!={str(bool(counts[2])).lower()}: return false",
                    f"return ses_resident_refusal(initial:, claim:, present: {str(bool(archived)).lower()}, retired:, evicted: false)=={verdict}"]
        elif tag == "presented":
            (e,p), wanted, engine, shown, count, met, text = args
            expected = len(text) + (0 if met else 5 << 32)
            body = ["var dst: FixedArray[u8,256]=fixed_new()",
                    f"if ses_resident_may_drain(engine: {e}, presented: {p})!={str(count==2).lower()}: return false",
                    f"let result=ses_holds(engine: {engine}, presented: {shown}, explicit: {str(wanted is not None).lower()}, wanted: {wanted or 0}, edit dst: dst.as_mut_slice())",
                    f'return result=={expected} and dst.as_slice().eq_at(0,b"{text}")']
        elif tag == "delta":
            before, now, added, removed, ended = args
            body = ["var a: FixedArray[u32,4]=fixed_new()", "var b: FixedArray[u32,4]=fixed_new()"]
            for name, sites in [("prev",before),("next",now)]:
                body.append(f"var {name}: FixedArray[SesMount,4]=fixed_new()")
                for j, site in enumerate(sites):
                    body.append(f"{name}[{j}]=SesMount(address: {site<<32}, keys: 1)")
            body += [f"let d=ses_resident_delta(before: prev.as_slice(), now: next.as_slice(), prior: {len(before)}, current: {len(now)}, edit added: a.as_mut_slice(), edit removed: b.as_mut_slice())",
                     f"if d.added!={len(added)} or d.removed!={len(removed)}: return false"]
            for name, rows, data in [("a",added,now),("b",removed,before)]:
                for j, site in enumerate(rows):
                    body.append(f"if {name}[{j}]!={data.index(site)}: return false")
            body.append(f"return d.ended=={int(ended)}")
        else:
            raise ValueError(line)
        tests.append(title + "\n\t" + "\n\t".join(body))
    tests.append(Path("oracle/private.lsrk").read_text())
    return "\n\n".join(tests) + "\n"
