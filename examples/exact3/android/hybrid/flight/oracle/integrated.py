"""Compare the unchanged package with flight and its published owners."""
from pathlib import Path
import json
import os
import re

import joined
import reset
import integration
import navigation
import check as c


def outcomes(path):
    return sorted(re.findall(r"^test (\S+) \.\.\. (\w+)", path.read_text(), re.M))


work = c.WORK
tree = c.workspace()
pkg = tree / "android/hybrid"
cargo = ["cargo", "test", "--offline", "--locked", "-p", "exact-android", *c.FEATURES]
cmd = [*cargo, "--no-fail-fast"]
env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="2", CARGO_NET_OFFLINE="true")
users = c.run(["cargo", "tree", "--offline", "--locked", "--workspace", "-i", "exact-android",
               "--depth", "1"], tree, env=env)
print(users, flush=True)
tier = [*cargo, "--features", "tier2-text"]
tier_cmd = [*tier, "--test", "flight_1247", "--test", "tier2_text"]
tier_env = dict(env, RUSTFLAGS=c.FLAGS+" --cfg exact_tier2_text")


def run(args, settings, label):
    c.LOG.append(" ".join(args))
    log = work / (label+".log")
    result = integration.suite(tree,args,settings,log)
    names = outcomes(log)
    assert len(names) == sum(result.values())
    return result, names


stock, cases = run(cmd,env,"stock")
stock_tier, tier_cases = run(tier_cmd,tier_env,"stock-tier")
original_visit = navigation.check_visits(c.ROOT,tree,work,cargo,env,c.LOG,integration.suite,False)
groups, inputs = joined.install(pkg, work)
for test in (pkg / "tests").rglob("*.rs"):
    assert test.read_bytes() == (Path(os.environ["RUST_TREE"]) / test.relative_to(tree)).read_bytes()
links = dict(AH_ABI=str(work / "abi"), AH_ADAPTER=str(work))
linked, actual = run(cmd,dict(env,**links),"linked")
# The text provider adds exactly one private reentrancy test in measure.rs.
# Require that additional pass and every original case by name and outcome.
extra = "measure::nested::reentrant_measurement_can_publish_before_its_caller"
assert actual == sorted(cases+[(extra,"ok")])
assert linked == dict(stock,passed=stock["passed"]+1)
linked_tier, actual_tier = run(tier_cmd,dict(tier_env,**links),"linked-tier")
assert actual_tier == tier_cases and linked_tier == stock_tier
visit = navigation.check_visits(c.ROOT,tree,work,cargo,dict(env,**links),c.LOG,integration.suite,True)
controls = reset.check(c,tree,work,tier,dict(tier_env,**links))
c.run(["rustc", "-O", "--edition=2021", str(c.ROOT/"flight/oracle/owners.rs"),
       "-L", ".", "-lstatic=fields", "-o", "owners"],work,env=dict(env,**links))
samples = int(c.run(["./owners", "1000000"],work))
assert samples == 1_000_000
data = dict(owner_sequences=samples, matched_tests=len(cases), extra_test=extra, groups=groups, inputs=inputs,
            stock=stock, linked=linked, commands=c.LOG, dependents=users.strip().splitlines()[1:],
            rustflags=c.FLAGS, tier2=dict(stock=stock_tier,linked=linked_tier,
                                        rustflags=tier_env["RUSTFLAGS"]),
            visits=dict(reference=original_visit,linked=visit,refused=navigation.VISIT_CALLS),
            reset=controls)
(work / "integrated.json").write_text(json.dumps(data, indent=2)+"\n")
