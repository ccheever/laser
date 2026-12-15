"""Compare additional driver targets with known failures on the stock pin."""
from pathlib import Path
import hashlib, json, re

known = {"contextual_attributes_are_refused_elsewhere", "plain_plans_keep_their_wire_image", "miswiring::a_template_location_names_its_path"}

def results(name):
    text = Path(name + ".log").read_text()
    outcomes = re.findall(r"^test (.+?) \.\.\. (ok|FAILED|ignored)$", text, re.M)
    assert len(outcomes)==len(dict(outcomes)) and outcomes
    failures = {case for case,status in outcomes if status=="FAILED"}
    assert failures<=known, failures
    assert text.count("test result: ") == len(re.findall(r"^ +Running tests/",text,re.M)) > 0
    assert int(Path(name+".status").read_text()) == (101 if failures else 0)
    messages = {}
    for case in failures:
        panic = text.split("---- "+case+" stdout ----",1)[1].split("\n\n",2)[1]
        # libtest's process-specific numeric thread ID is not a result.
        panic = re.sub(r" \(\d+\) panicked at ", " panicked at ", panic)
        assert "panicked at" in panic
        messages[case] = hashlib.sha256(panic.encode()).hexdigest()
    return dict(outcomes),messages

stock, errors = results("stock-driver")
actual, observed = results("adapter-driver")
assert actual == stock and errors == observed, (errors,observed)
report = {"passed":list(stock.values()).count("ok"), "failure_sha256":errors}
Path("comparison.json").write_text(json.dumps(report,indent=2))
print("Additional driver comparison, including stock failures",report)
