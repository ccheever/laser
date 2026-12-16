"""Compare the two real Cargo suites. A failed build or a changed test
outcome must never be classified as an existing upstream test failure."""
import hashlib
import re

def suite_record(proc):
    log=proc.stdout
    totals=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    if not totals:
        raise RuntimeError("Cargo did not complete a test suite\n"+log[-1500:])
    counts=[sum(map(int,col)) for col in zip(*totals)]
    cases=sorted(re.findall(r'(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)(?:, .*?)?$',log))
    failed=[name for name,status in cases if status=="FAILED"]
    if (not counts[0] or counts!=[sum(s==w for _,s in cases) for w in ("ok","FAILED","ignored")]
        or proc.returncode!=(101 if failed else 0)):
        raise RuntimeError("Cargo status or test inventory incomplete\n"+log[-1500:])
    record=dict(zip(("passed","failed","ignored"),counts))
    record.update(code=proc.returncode,failures=failed,
                  tests_sha256=hashlib.sha256(repr(cases).encode()).hexdigest())
    if failed:
        lines=re.findall(r'(?m)^.*(?:FAILED|error:|panicked at|failures:|^  left: |^ right: ).*$',log)
        record["output"]=re.sub(r"\(\d+\) panicked","(thread) panicked","\n".join(lines))
        # Compare actual Bun diagnostics or both sides of the migration
        # assertion. Ignore thread ids, workspace paths and suite durations.
        record["diagnostic"]=re.findall(r"(?m)^(?:error: Bun .*older than the pinned Bun .*|  left: LoadReport .*| right: LoadReport .*)$",log)
    return record

def same_suite(name,before,after):
    for key in ("passed","failed","ignored","code","failures","tests_sha256","diagnostic"):
        if before.get(key)!=after.get(key):
            return False
    if not before["failed"]:
        return True
    # Only the independently reproduced, named upstream failures qualify.
    known={"exact-game-scene":"every_test_file_is_registered",
           "exact-game-asset-bake":"facts::tests::real_plant_life_barrel_facts_fit_contract_and_normalization",
           "exact-game-belfry":"kept_second_bell_reaches_the_pinned_summit"}
    if before["failures"]!=[known.get(name)]:
        return False
    detail=before["diagnostic"]
    if name=="exact-game-belfry":
        return (len(detail)==2 and detail[0].startswith("  left: LoadReport ") and
                detail[1].startswith(" right: LoadReport ") and
                "FieldChange { id: 7553442256161566905, tag: 0, changed: 2," in detail[0])
    return len(detail)==1 and detail[0].startswith("error: Bun ")

def compare_suites(stock,integrated):
    if stock.keys()!=integrated.keys() or not stock:
        raise RuntimeError("missing stock or integrated suite")
    changed=[name for name,control in stock.items() if not same_suite(name,control,integrated[name])]
    reproduced={name:r["failures"] for name,r in stock.items() if r["failed"] and name not in changed}
    return dict(passed=not changed,changed=changed,reproduced=reproduced)


def verify_comparator(records):
    # Keep the totals fixed while changing the failing test or its reason.
    # A count-only comparison would certify both of these regressions.
    assert compare_suites(records,records)["passed"]
    refused=0
    for name,control in records.items():
        for key,value in (("failures",["unexpected_failure"]),
                          ("tests_sha256","missing-test"),
                          ("diagnostic",["different panic"])):
            changed=dict(records)
            changed[name]=dict(control,**{key:value})
            if compare_suites(records,changed)["passed"]:
                raise RuntimeError("stock comparison ignored "+key)
            refused+=1
    return refused
