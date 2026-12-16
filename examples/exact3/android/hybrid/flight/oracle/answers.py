"""Challenge each scalar return after its real K call has completed.

In the disposable build only, select a Rust answer after the call. The
original targeted test must still pass on that answer. Changing the
returned K scalar must break the test until the Rust answer masks it.
This measures the same failure-to-refuse that would invalidate a bypass
check, even for entries which also write a loan.
"""
import os
import re
import subprocess
from pathlib import Path

# Rust witness expressions for the targeted fixtures. The normal adapter
# never contains these. Check equality with K before seeding either fault.
ANSWERS = {
    "ah_flight_copy": "src.len() as u32",
    "ah_flight_step": "match self { FlightState::Idle => 0, FlightState::InFlight{flight_seq,..} => flight_seq }",
    "ah_flight_state": "true",
    "ah_flight_roots": "!self.roots.is_empty()",
    "ah_flight_drive": "if self.flight[0] == 0 { 20 } else { 0 }",
    "ah_flight_revision": "if cfg!(exact_dynamic_colours) || (roles == 0 && inks.iter().all(|v| *v==0)) {1} else {3}",
    "ah_popped_publish": "if visits.len() > dst.len() { visits.len() as u64 } else { 0 }",
    "ah_flight_invalidate_encoder_caches": "8 + features.count_ones() + (features >> 7)",
}


def instrument(src, entries):
    assert entries.keys() == ANSWERS.keys()
    assert set(re.findall(r"k::(ah_\w+)\(", src)) == entries.keys()
    for name,(bad,_,_) in entries.items():
        prefix = "k::"+name+"("
        if name=="ah_flight_step":
            prefix += "&self.loan(), 10,"
        assert src.count(prefix) == 1
        start = src.index(prefix)
        end = src.index(".unwrap()",start)+len(".unwrap()")
        call = src[start:end]
        selector = "op == 8 && " if name=="ah_flight_drive" else ""
        replacement = f'''({{
            let actual = {call};
            if {selector}std::env::var("AH_CHALLENGE").as_deref()==Ok("{name}") {{
                let rust = {ANSWERS[name]};
                assert_eq!(actual, rust);
                eprintln!("challenged {name}");
                let perturbed = {bad};
                if std::env::var_os("AH_RUST_ANSWER").is_some() {{ rust }} else {{ perturbed }}
            }} else {{ actual }}
        }})'''
        src = src[:start]+replacement+src[end:]
    # Only the test binary can force short loans to exercise splitting.
    return src.replace("u32::MAX as usize", '(if std::env::var_os("AH_SHORT").is_some() {7usize} else {u32::MAX as usize})')


def challenge(work, entries):
    log = (work/"integrated.log").read_text()
    bins = [Path(s) for s in re.findall(r"Running .*? \(([^)]+)\)",log)]
    unit, = [p for p in bins if p.name.startswith("exact_android-")]
    p = subprocess.run([unit, "ah_flight_seed_storage"], cwd=work, text=True,
                       env=dict(os.environ, AH_SHORT="1"), stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, timeout=60)
    assert p.returncode==0 and "1 passed" in p.stdout,p.stdout[-1200:]
    refused = []
    for name,(_,target,case) in entries.items():
        if name in ("ah_flight_drive","ah_flight_copy"):
            target,case = "exact_android","ah_flight_seed_storage"
        exe, = [p for p in bins if p.name.startswith(target+"-")]

        def run(rust):
            env = dict(os.environ,AH_CHALLENGE=name,RUST_TEST_THREADS="1")
            env.pop("AH_RUST_ANSWER",None)
            if rust:
                env["AH_RUST_ANSWER"]="1"
            p = subprocess.run([exe,case,"--nocapture"],env=env,cwd=work,text=True,
                               stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=60)
            (work/f"answer-{name}-{rust}.log").write_text(p.stdout)
            assert "challenged "+name in p.stdout, p.stdout[-1200:]
            assert "test result:" in p.stdout and p.returncode in (0,101),p.stdout[-1200:]
            return p.returncode == 101

        # The dependence check requires failure on perturbation. It must
        # reject each variant in which the Rust result hides that fault.
        assert run(False), name+" did not consume K"
        assert not run(True), name+" Rust substitution did not restore the stock outcome"
        refused.append(name)

    return dict(short_loan=7,entries=len(entries),rust_replacements_refused=refused)
