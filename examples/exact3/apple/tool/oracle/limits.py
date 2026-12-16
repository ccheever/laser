"""Apply lane sweep ceilings only to isolated copies of older group drivers."""
import hashlib
from pathlib import Path

LIMITS = {
    "selection": ("drawing_audit.py", '"--max", "1000"', '"--max", "40"'),
    "seeds": ("mutations.py", "['kmutate',source,", "['kmutate',source,'--max','40',"),
    "haptics": ("mutate.py", '["kmutate",name+".lsrk",', '["kmutate",name+".lsrk","--max","40",'),
}


def bound(clone, group):
    if group not in LIMITS:
        return None
    name, before, after = LIMITS[group]
    file = Path(clone)/group/"oracle"/name
    if not file.is_file():
        return None
    text = file.read_text()
    if before not in text or (group != "selection" and "--max" in text):
        return None
    if text.count(before) != 1:
        raise ValueError("ambiguous sweep option in " + str(file))
    body = text.replace(before, after)
    file.write_text(body)
    print("K mutation limit of 40 in the private copy of", group, name, flush=True)
    return dict(file=name, limit=40, original=hashlib.sha256(text.encode()).hexdigest(),
                staged=hashlib.sha256(body.encode()).hexdigest())

def process_boundary(clone, group):
    # Never issue a termination request to a process we did not create.
    # Apply the same test filter to baseline and adapter library runs.
    skip="terminating_an_exited_process_is_done_and_a_refused_signal_is_not"
    if group == "seeds":
        file=clone/group/"oracle/integration.py"
        old="'--lib','--','--test-threads=1'],env,name)"
        new="'--lib','--','--test-threads=1','--skip','"+skip+"'],env,name)"
    elif group == "catalogue_inputs":
        file=clone/group/"oracle/workspace.py"
        old='    env[\'AT_CI_VECTORS\']='
        new='    if package=="exact-apple-tool" and not filters: args.extend(["--skip","'+skip+'"])\n'+old
    else:
        return None
    text=file.read_text()
    if skip in text:return None
    if text.count(old)!=1:raise ValueError("check process boundary for "+group)
    file.write_text(text.replace(old,new))
    print("Excluded",skip,"in",group,flush=True)
    return skip


def seed_workspace(clone):
    """Isolate the seed runner's private simctl set, compilers and user caches."""
    file=clone/"seeds/oracle/integration.py"
    text=file.read_text()
    marker="    # Socket fixtures on macOS"
    if "SEEDS_SIM" not in (file.parent/"wave.py").read_text() or "--set" not in text:
        raise ValueError("private device set required")
    if text.count(marker)!=1:raise ValueError("seed environment changed")
    file.write_text(text.replace(marker,'''    home=w/"home"
    home.mkdir(exist_ok=True)
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.update(HOME=str(home),CFFIXED_USER_HOME=str(home),SWIFTC_MAXIMUM_DETERMINISM="1")
'''+marker))
    driver=file.parent/"check.py"
    text=driver.read_text()
    a="        waves=pool.submit(integration.wave_runs,binaries)\n"
    b="        save(w/'libraries.json',integration.libraries())\n"
    if text.count(a+b)!=1:raise ValueError("seed schedule changed")
    driver.write_text(text.replace(a+b,b+a))
