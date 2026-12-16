"""Install the geometry and session adapters in a disposable copy of Exact3."""
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import shutil
import shlex
import subprocess
import regions
import host_provider


def overlay(rust, dest, target):
    excludes = shutil.ignore_patterns(".git", "target", "node_modules")

    def ignore(root, names):
        skip = excludes(root, names)
        for name in names:
            if (Path(root) / name).resolve() == target:
                skip.add(name)
        return skip

    shutil.copytree(rust, dest, symlinks=True, ignore=ignore)
    module = Path("engine/core-plan/src/lists/index/geometry.rs")
    original = (rust / module).read_bytes()
    assert original.count(b"#[test]") == 1
    tests = original[original.index(b"#[test]"):]
    (dest / module).write_bytes(Path("oracle/adapter/index.rs").read_bytes() + b"\n" + tests)
    for name in ["sum_tree.rs", "work.rs"]:
        (dest / module.parent / name).unlink()
    from session.oracle.adapter.overlay import install
    install(dest / "engine/core-plan")
    regions.install(dest)
    build = dest / "engine/core-plan/build.rs"
    source = build.read_text()
    assert source.count("fn main() {") == 1
    build.write_text(source.replace("fn main() {", '''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("INDEX_ABI"));
    println!("cargo:rustc-link-lib=static=cpindex");
    println!("cargo:rustc-link-search=native={}",env!("SESSION_ABI"));
    println!("cargo:rustc-link-lib=static=session");
    println!("cargo:rustc-link-search=native={}",env!("TIMER_ABI"));
    println!("cargo:rustc-link-lib=static=timer");
    std::fs::copy(concat!(env!("TIMER_ABI"),"/timer.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("timer.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/libtimer.a", env!("TIMER_ABI"));
    println!("cargo:rustc-link-search=native={}",env!("LIVE_ABI"));
    println!("cargo:rustc-link-lib=static=live");
    std::fs::copy(concat!(env!("LIVE_ABI"),"/live.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("live.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/liblive.a", env!("LIVE_ABI"));
    std::fs::copy(concat!(env!("SESSION_ABI"),"/session.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("session.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/libsession.a", env!("SESSION_ABI"));
    std::fs::copy(concat!(env!("INDEX_ABI"),"/idx.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("idx.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/libcpindex.a", env!("INDEX_ABI"));'''))


def adapted_session(work, dest, env, records):
    """Run the same public calls against the native overlay and compare every byte."""
    from session.oracle.inputs import harvest
    build = work / "adapted_session"
    build.mkdir()
    env = dict(env, CP_FIXTURES=str(build), CP_TRACE_NUMBERS="1")
    target = Path(env["CARGO_TARGET_DIR"])
    expected = Path("session/oracle/vectors.tsv").read_text()
    commands = []
    manifests = []

    def run(rung, *cmd, cwd=build, wrapper=None):
        config = env.copy()
        if cmd[-1] == "--boot-check":
            config.pop("CP_TRACE_NUMBERS", None)
            config["CP_BOOT_TRACE"] = "1"
        if wrapper:
            config.update(CP_INNER_WRAPPER=env["RUSTC_WORKSPACE_WRAPPER"], RUSTC_WORKSPACE_WRAPPER=str(wrapper))
        if cmd[0] == "rustc" and "live_probe" in cmd:
            config["OUT_DIR"] = env["LIVE_ABI"]
        if cmd[0] == "rustc":
            cmd = (*cmd, "-Ldependency=" + str(Path(env["REGIONS_RLIB"]).parent))
        proc = subprocess.run(cmd, cwd=cwd, env=config, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, text=True)
        label = shlex.join(list(map(str, cmd)))
        for src, name in [(target, "$CARGO_TARGET_DIR/cp_integration"), (work, "$BUILD")]:
            label = label.replace(str(src), name)
        commands.append(dict(command=label, cwd="$BUILD/overlay" if cwd == dest
                             else "$BUILD/adapted_session", exit=proc.returncode))
        if wrapper:
            commands[-1]["configuration"] = "exact_host_appkit"
        filename = "adapted-styles.log" if cmd[-1] == "--style-check" else "adapted-session.log"
        if cmd[-1] == "--mixed-check":
            filename = "adapted-mixed.log"
        if cmd[-1] == "--scope-check":
            filename = "adapted-scope.log"
        with (work / filename).open("a") as log:
            log.write(label + "\n" + proc.stderr)
        if proc.returncode:
            print(proc.stderr[-1500:], flush=True)
            raise RuntimeError("adapted session harvest failed")
        if cmd[0] == "cargo" and not wrapper:
            manifests.append(proc.stdout)
        return proc.stdout

    item = dict(command="adapted_session", steps=commands, exit=1)
    records.append(item)
    actual = harvest(run, dest, build)
    from live_probe import compare
    item["live_key_observations"] = compare(run, build, Path(os.environ["RUST_TREE"]), dest, env, manifests[0])
    (build / "actual.tsv").write_text(actual)
    from faults import check_boot, check_runs, check_style_calls, check_write_calls
    check_style_calls((work / "adapted-styles.log").read_text(), item)
    check_runs((work / "adapted-session.log").read_text(), item)
    providers = re.findall(r"^K provider (\d+) (\d+) (\d+)$",
                           (work / "adapted-session.log").read_text(), re.M)
    custom = [(branch, flags, selected) for branch, flags, selected in providers if flags != "0"]
    if custom != [("6", str(flag), "5") for flag in (1, 2, 3)]:
        raise RuntimeError(f"lost a linked action provider {custom}")
    item["custom_evaluators"] = custom
    from faults import check_mixed
    check_mixed((work / "adapted-mixed.log").read_text(), expected, item)
    from faults import check_scope
    check_scope((work / "adapted-scope.log").read_text(), expected, item)
    check_write_calls((work / "adapted-session.log").read_text(), item)
    check_boot((work / "adapted-session.log").read_text(), expected, item)
    calls = re.findall(r"^K action (\d+) stores (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    item.update(numeric_actions=len(calls), numeric_stores=sum(int(n) for _, n in calls))
    # Unknown ids, bad arity and nonfinite parameters fail before evaluation.
    # Division by zero and overflow still send their intents to settlement.
    # The live timer increments its key in one additional numeric action.
    wide = re.findall(r"^K wide begin (\d+) (\d+)\n(.*?)^K wide end$",
                      (work / "adapted-session.log").read_text(), re.M | re.S)
    projections = [line.split("\t") for line in expected.splitlines() if line.startswith("wide_step_")]
    if len(wide)!=8 or len(wide)!=len(projections):
        raise RuntimeError("missing wide action probes")
    for (count, kind, trace), row in zip(wide,projections):
        slots, mixed, *_ = row[4].split(",")
        result = list(map(int,row[6].split(",")))
        store = ("K action 0 stores 1" if kind=="0" else f"K scalar 0 stores {result[1:4]}")
        if (count,kind)!=(slots,mixed) or trace.splitlines().count(store)!=1:
            raise RuntimeError(f"unmatched projected action {slots} {mixed} {store}")
    numeric = sum(kind=="0" for _,kind,_ in wide)
    if numeric!=4 or len(calls)-numeric!=18 or item["numeric_stores"]-numeric!=31:
        raise RuntimeError(f"expected eighteen original numeric actions plus four wide actions, got {calls}")
    item["wide_projections"]=len(wide)
    batches = re.findall(r"^K journal (\d+) lines (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    item["journal_batches"] = [[int(before), int(after)] for before, after in batches]
    # The refused turn and empty batch do not submit any lines.
    if item["journal_batches"] != [[8, 4], [3, 2], [3, 2], [9, 9], [2, 1], [1, 1]]:
        raise RuntimeError(f"unexpected K journal batches {item['journal_batches']}")
    lookups = re.findall(r"^K geometry (\d+) missing (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    expected_flags = [line.split("\t")[-1].split(",")[-1] for line in expected.splitlines()
                      if line.startswith("geometry\t28\t")]
    item.update(geometry_calls=len(lookups), geometry_misses=lookups.count(("0", "1")))
    if not expected_flags or lookups != [("0", missing) for missing in expected_flags]:
        raise RuntimeError("geometry calls or availability differ from Rust")
    drains = re.findall(r"^K drain (\d+) selected (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    item["command_drains"] = [[int(before), int(after)] for before, after in drains]
    queue = re.findall(r"^K queue (\d+) (\d+) selected (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    item["queue_drains"] = [[int(mode), int(n), int(take)] for mode, n, take in queue]
    inserts = [tuple(map(int,m)) for m in re.findall(r"^K enqueue (\d+) (\d+) (\d+)$",
                (work / "adapted-session.log").read_text(), re.M)]
    if not any(a==1 for a,n,t in inserts) or not any(a==0 and n>1 for a,n,t in inserts) or sum(t for a,n,t in inserts)!=0:
        raise RuntimeError(f"unexercised typed command queue {inserts}")
    item.update(queued_commands=sum(n for a,n,t in inserts),exceptional_batches=sum(t for a,n,t in inserts))
    wide=re.findall(r"^K wide queue (\d+) (\d+)$",(work / "adapted-session.log").read_text(),re.M)
    if wide!=[("0","70010")]:
        raise RuntimeError(f"missing pooled 70,000-byte argument {wide}")
    want_predicate, want_queue = [], []
    for line in expected.splitlines():
        trace, op, _, args, msg, _, values = line.split("\t")
        if op == "29":
            want_predicate.append([0 if args == "-" else len(args.split(",")), int(values)])
        elif op == "48":
            taken, *order = values.split(",")
            if msg == "2":
                want_predicate.append([len(order), int(taken)])
            else:
                want_queue.append([int(msg), len(order), int(taken)])
        elif op == "230":
            want_queue.append([0,1,1])
        elif trace == "stateful":
            if op == "0":
                pending = 0
            elif op == "11":
                pending += 1
            elif op == "12":
                count = int(values)
                if msg.startswith("0,"):
                    want_queue.append([0, pending, count])
                else:
                    want_predicate.append([pending, count])
                pending -= count
    if not want_queue or not want_predicate or item["command_drains"] != want_predicate or item["queue_drains"] != want_queue:
        raise RuntimeError(f"unexpected K command drains {item['command_drains']}, {item['queue_drains']}")
    writes = re.findall(r"^K direct (\d+) at (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    item["direct_writes"] = [[int(slot), int(pos)] for slot, pos in writes]
    pending = [[0, 0], [0, 0], [1, 1], [0, 0], [2, 0], [1, 1], [0, 2], [2, 0], [0, 2]]
    pending.extend([[2,0],[0,1],[1,2],[3,3],[1,2],[0,1]])
    pending.extend([[0,0]]*8)
    direct_sizes = [(int(depth),int(size),row[6].split(",")[0]=="1")
                    for row in (line.split("\t") for line in expected.splitlines() if line.startswith("direct_step_"))
                    for depth,size in [row[4].split(",")]]
    assert len(direct_sizes)==9 and sum(ok for _,_,ok in direct_sizes)==8
    pending.extend([[0,0]]*len(direct_sizes))
    runtime=[bytes.fromhex(line.split("\t")[2]) for line in expected.splitlines() if line.startswith("runtime_step_")]
    assert len(runtime)==30
    pending.extend([[0,0]]*len(runtime))
    pending.extend([9-i,i] for i in range(10))
    pending.append([9,0])
    prefixes = re.findall(r"^K prefix \[([0-9, ]+)\]$", (work / "adapted-session.log").read_text(), re.M)
    observed = [list(map(int, words.split(","))) for words in prefixes]
    expected_prefix = [list(map(int, row.split("\t")[6].split(","))) for row in expected.splitlines()
                       if row.startswith("pending_prefix\t117\t")]
    if not expected_prefix or [row for row in observed if row[0]==4] != [expected_prefix[3],expected_prefix[-2]]:
        raise RuntimeError(f"mismatched pending prefix on retry {observed}")
    import json
    payloads=[(int(i),bytes(json.loads(data))) for i,data in re.findall(
        r"^K payload (\d+) (\[.*?\])$", (work / "adapted-session.log").read_text(), re.M)]
    pooled=[bytes.fromhex(line.split("\t")[2]) for line in expected.splitlines() if line.split("\t")[1]=="118"]
    if len(pooled)!=9 or payloads!=[(3,pooled[0]),(3,pooled[0]),(0,pooled[-1])]:
        raise RuntimeError(f"mismatched published direct values {payloads}")
    borrowed=[(int(i),bytes(json.loads(data))) for i,data in re.findall(
        r"^K borrowed (\d+) (\[.*?\])$", (work / "adapted-session.log").read_text(), re.M)]
    extended=[(0,b"\x05"*d+b"\x02"+n.to_bytes(4,"little")+bytes(n)) for d,n,_ in direct_sizes]
    extended.extend((0,wire) for wire in runtime)
    if borrowed!=[(3,pooled[0]),*((0,wire) for wire in pooled[1:]),*extended]:
        raise RuntimeError(f"mismatched borrowed direct values {borrowed}")
    item.update(extended_direct=len(extended),direct_batches=len(prefixes), pooled_reads=len(payloads), borrowed_reads=len(borrowed))
    if item["direct_writes"] != pending:
        raise RuntimeError(f"unexpected K direct positions {item['direct_writes']}")
    names = re.findall(r"^K name (\d+) result (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    requested = [line.split("\t") for line in expected.splitlines() if line.startswith("root_names\t33\t")]
    wanted = [(str(len(row[3].split(","))), row[6]) for row in requested]
    wanted.extend(("6", str(i)) for _ in lookups for i in range(6))
    resources = [line.split("\t") for line in expected.splitlines() if line.startswith("resource")]
    resource_names = [row for row in resources if row[1] == "33"]
    wanted.extend((str(len(row[3].split(","))), row[6]) for row in resource_names)
    log = (work / "adapted-session.log").read_text()
    import json
    chunks = [(int(start), int(end), json.loads(rows)) for start, end, rows in
              re.findall(r"^K snapshot (\d+) (\d+) (\[[0-9, ]*\])$", log, re.M)]
    wanted_chunks = []
    for line in expected.splitlines():
        if line.startswith("marked_snapshot\t94\t"):
            args, _, values = line.split("\t")[4:]
            end, size, *rows = map(int, values.split(","))
            assert size == len(rows)
            wanted_chunks.append((int(args.split(",")[0]), end, rows))
    if len(chunks) != 5 or chunks != wanted_chunks:
        raise RuntimeError(f"marked pending slots differ {chunks}")
    item.update(marked_chunks=len(chunks))
    resolved = re.findall(r"^K forward (\d+) (\d+) (\d+) (\d+)$", log, re.M)
    bindings = [tuple(row.split("\t")[6].split(",")[1:]) for row in expected.splitlines()
                if row.startswith("forward_") and row.split("\t")[6].startswith("3,")
                and row.split("\t")[4].split(",")[4] == "2"]
    if len(bindings) != 2 or bindings != resolved:
        raise RuntimeError(f"framed action targets {resolved} differ from {bindings}")
    item.update(frame_targets=resolved)
    turns = re.findall(r"^journal start\n(.*?)^journal finish$", log, re.M | re.S)
    pending = [row.split("\t") for row in expected.splitlines() if row.startswith("journal_changes\t96\t")]
    rows = [re.findall(r"^K written (\d+) 3 ([014])$", turn, re.M) for turn in turns]
    if len(turns) != 6 or len(pending) != 3 * len(turns):
        raise RuntimeError("missing journal change probes")
    for i, calls in enumerate(rows):
        wanted_slots = [row[4].split(",")[0] for row in pending[i*3:i*3+3] if row[6] == "1"]
        if [slot for slot, code in calls if code == "1"] != wanted_slots:
            raise RuntimeError(f"journal changes in turn {i} differ from stock")
    # The dynamic session reserves two delivered mutation cells
    # after the three authored roots and before the doubled count.
    stopped = [(i, slot) for i, calls in enumerate(rows) for slot, code in calls if code == "4"]
    if ("0", "0") not in rows[0] or ("1","0") not in rows[0] or stopped != [(i,"5") for i in [0,1,3,5]]:
        raise RuntimeError(f"missing zero-sign change or private cell {rows}")
    item.update(journal_choices=rows)
    url_calls = re.findall(r'^K window url (".*") ([01])$', log, re.M)
    requested_urls = []
    for line in expected.splitlines():
        if line.startswith("canonical_url\t98\t"):
            _, _, data, _, split, status, _ = line.split("\t")
            requested_urls.append((bytes.fromhex(data)[:int(split)].decode(), int(status == "0")))
    observed_urls = [(json.loads(name), int(valid)) for name, valid in url_calls]
    if (len(requested_urls) != 22 or observed_urls[-23:-1] != requested_urls
            or observed_urls[-1:] != [("/i/7",1)]):
        raise RuntimeError(f"window URLs differ from Rust {observed_urls}")
    item.update(window_urls=len(observed_urls))
    for case, indices, stage in [("resource_views", [0,1,2], 2), ("resource_page_views", [0,0,0], 3)]:
        body = re.findall(rf"^{case} start\n(.*?)^{case} end$", log, re.M | re.S)
        if len(body) != 1:
            raise RuntimeError(f"missing mounted {case}")
        answers = re.findall(r"^K answer (\d+) (\[.*?\]) (\[.*?\])$", body[0], re.M)
        observed = [(int(live), json.loads(targets), json.loads(order)) for live, targets, order in answers]
        wanted_answers = [(1, [(1 << 32) + i], [stage << 32]) for i in indices]
        if observed != wanted_answers:
            raise RuntimeError(f"{case} answer order {observed} != {wanted_answers}")
        item[case + "_answers"] = len(observed)
    # Map lengths onto their populated/empty cases from the original predicates.
    for case, n, results in [("prepare_work", "prepare", 1), ("prepare_panes", "styles", 2),
                             ("prepare_effects", "effects", 1)]:
        def key(args):
            if case == "prepare_work":
                args[0] &= 1 << 18
            return tuple(int(bool(v)) for v in args)
        table = {key(list(map(int, row[4].split(",")))): list(map(int,row[6].split(",")))
                 for row in (line.split("\t") for line in expected.splitlines()) if row[0] == case}
        calls = [list(map(int, call.split())) for call in re.findall(rf"^K {n} ([0-9 ]+)$", log, re.M)]
        if not calls:
            raise RuntimeError(f"no mounted {case}")
        for call in calls:
            if table.get(key(call[:-results])) != call[-results:]:
                raise RuntimeError(f"unexpected {case} {call}")
        item[case] = len(calls)
    changes = re.findall(r"^K region change (\[.*?\]) (\[.*?\]) (\[.*?\]) ([01])$",log,re.M)
    gates = re.findall(r"^K region gate (\d+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\d+)$",log,re.M)
    renders = re.findall(r"^K region render (\w+) (\w+) (\w+) (\w+) (\d+)$",log,re.M)
    for raw,keys,reads,hit in changes:
        ids = set(json.loads(raw))
        if json.loads(keys)!=sorted(ids) or bool(ids.intersection(json.loads(reads)))!=bool(int(hit)):
            raise RuntimeError(f"region loan {raw} {keys} {reads} {hit}")
    for selection,*flags,request in gates:
        data,hit,local,windows,pages,questions = [flag=="true" for flag in flags]
        mode = int(hit or local or (windows and int(selection)&65536!=0))
        if mode and data and questions:
            mode += 4 + 2*int(pages and int(selection)&524288!=0)
        if int(request)!=mode:
            raise RuntimeError(f"region callbacks {flags} {request}")
    for *flags,answer in renders:
        hit,outer,rows,program = [flag=="true" for flag in flags]
        if int(answer)!=(0 if not (hit or outer) else 1 if rows and program else 2):
            raise RuntimeError(f"region render {flags} {answer}")
    if not renders or len(changes)!=len(gates) or sum(row[-1]!="0" for row in gates)!=len(renders):
        raise RuntimeError(f"incomplete regions {len(changes)} {len(gates)} {len(renders)}")
    item.update(region_changes=len(changes),region_gates=len(gates),region_render=Counter(row[-1] for row in renders))
    agenda = re.findall(r"^K agenda (\d+) (\d+) (\[.*?\]) (\d+) (\d+)$", log, re.M)
    active = None
    deferred = []
    actions = Counter()
    for op, argument, loan, status, result in agenda:
        ids = json.loads(loan)
        if status != "0":
            raise RuntimeError(f"agenda request {op} refused with {status}")
        actions[op] += 1
        if op == "103":
            assert active is None
            active = set()
            deferred = []
            size = int(argument)
        elif active is None or any(i >= size for i in ids):
            raise RuntimeError(f"invalid binding loan {op} {ids}")
        elif op == "104":
            active.update(ids)
        elif op == "105":
            first = min(active, default=(1 << 64)-1)
            if int(result) != first:
                raise RuntimeError(f"expected binding {first}, got {result}")
            active.discard(first)
        elif op == "106":
            deferred.extend(ids)
        elif op == "107":
            assert not active
            active.update(deferred)
        elif op == "108":
            active = None
    if active is not None or any(actions[str(op)]==0 for op in range(103,109)):
        raise RuntimeError(f"incomplete binding queue {actions}")
    item.update(agenda=actions)
    parents = re.findall(r"^K parent (\d+) (\d+) ([01])$", log, re.M)
    direct = [answer for mask, _, answer in parents if mask == str(1 << 16)]
    expected_parent = [row.split("\t")[6] for row in expected.splitlines()
                       if row.startswith(("parent_on\t", "parent_off\t")) and row.split("\t")[4].startswith(str(1 << 16) + ",")]
    if "1" not in direct or "0" not in direct or direct != expected_parent:
        raise RuntimeError(f"windowed parents {direct} != {expected_parent}")
    item.update(window_parent_reads=len(parents), direct_parents=len(direct))
    views = re.findall(r"^K resource (\d+) decision (\d+)$", log, re.M)
    decisions = [("3" if row[1] == "92" else (row[4].split(",") + ["0"])[2], row[6])
                 for row in resources if row[1] in ("51", "92")]
    if sum(kind == "3" for kind, _ in decisions) < 2:
        raise RuntimeError("no pair of pending aggregate reads")
    failures = re.findall(r"^K failure ([01,]+) target (\d+)$", log, re.M)
    targets = [(row[4], row[6]) for row in resources if row[1] == "52"]
    if not resource_names or not decisions or views != decisions:
        raise RuntimeError(f"resource lookups or settlement decisions differ {views}")
    if not targets or failures != targets:
        raise RuntimeError(f"resource failure targets differ {failures}")
    reads = [(row[4], row[6]) for row in resources if row[1] == "65"]
    if not reads or re.findall(r"^K observe ([0-9,]+) ([01])$", log, re.M) != reads:
        raise RuntimeError("failure observer events differ from the stock reads")
    item["failure_reads"] = len(reads)
    arguments = [(row[4], row[6]) for row in resources if row[1] == "66"]
    if not arguments or re.findall(r"^K argument (\d+) (\d+)$", log, re.M) != arguments:
        raise RuntimeError("component argument resolution differs from the original calls")
    item["component_arguments"] = len(arguments)
    entries = [(row[4], row[6]) for row in resources if row[1] == "67"]
    if not entries or re.findall(r"^K enter ([0-9,]+) (\d+)$", log, re.M) != entries:
        raise RuntimeError("derive and component guard decisions differ from stock")
    item["observer_entries"] = len(entries)
    visits = [(row[4], row[6]) for row in resources if row[1] == "68"]
    measured = [(args.replace(" ", ""), result.replace(" ", "")) for args, result in
                re.findall(r"^K visit \[([0-9, ]+)\] \[([0-9, ]+)\]$", log, re.M)]
    if not visits or measured != visits:
        raise RuntimeError(f"failure path differs from stock {len(measured)} of {len(visits)}")
    item["failure_steps"] = len(visits)
    chains = []
    for line in expected.splitlines():
        row = line.split("\t")
        if row[1] == "64":
            chains.extend([row[6].split(",")[1:]] * (2 if row[0] in ("resource_components", "resource_arguments", "resource_condition") else 1))
    observed = [re.findall(r"\d+", row) for row in re.findall(r"^K component (.*)$", log, re.M)]
    if not chains or observed != chains:
        raise RuntimeError(f"component chains differ from Rust {observed}, expected {chains}")
    item["component_chains"] = len(chains)
    item.update(resource_queries=len(resource_names), resource_decisions=len(decisions),
                failure_targets=len(targets))
    item["named_lookups"] = len(names)
    if len(requested) != 16 or names != wanted:
        raise RuntimeError(f"unexpected K name lookups {len(names)}, first calls {names[:16]}")
    timers = re.findall(r"^K timers (\d+) armed (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    published = re.findall(r"^K timer publication (\d+) (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    counts = [(int(n), int(m)) for n, m in published]
    if not any(m for n,m in counts) or any(m>n for n,m in counts):
        raise RuntimeError(f"missing or invalid timer publications {counts}")
    item.update(timer_publications=len(counts), timer_changes=sum(m for _,m in counts))
    item["timer_views"] = [[int(n), int(active)] for n, active in timers]
    inherited = [[1, int(line.split("\t")[-1].split(",")[0])] for line in expected.splitlines()
                 if line.startswith("change_key\t38\t")]
    if len(inherited) != 12 or item["timer_views"] != [[6, 5], [6, 6]] + inherited:
        raise RuntimeError(f"unexpected K timer snapshots {item['timer_views']}")
    deadlines = re.findall(r"^K reschedule (\d+) deadline (\d+)$", log, re.M)
    due = [tuple(row[6].split(",")) for row in (line.split("\t") for line in expected.splitlines())
           if row[1] == "53"]
    if not due or deadlines != due:
        raise RuntimeError(f"unexpected K completion decisions {deadlines}")
    item.update(live_completions=len(deadlines))
    requests = [line.split("\t") for line in expected.splitlines() if line.startswith("site_")]
    wanted = [(r[4].split(",")[0], r[6]) for r in requests if r[1] == "54"]
    roles = [tuple(r[6].split(",")) for r in requests if r[1] == "55"]
    handlers = [(r[4].split(",")[3], r[6]) for r in requests if r[1] == "56"]
    # Each scene also reads its sites once in the encoder and once while
    # recording the input loans. Page reads reuse the same node facts.
    scene = [row for row in (line.split("\t") for line in expected.splitlines()) if row[1] == "62"]
    visits = [(r[4].split(",")[0], *r[6].split(",")[:3]) for r in scene if r[4].endswith(",0")]
    if not visits or re.findall(r"^K scene (\d+) (\d+) (\d+) (\d+)$", log, re.M) != visits:
        raise RuntimeError("canonical scene traversal differs from Rust")
    item["scene_visits"] = len(visits)
    preorder = [(r[4], r[6]) for r in (line.split("\t") for line in expected.splitlines()) if r[1] == "69"]
    if not preorder or re.findall(r"^K preorder (\d+) ([0-9,]+)$", log, re.M) != preorder:
        raise RuntimeError("canvas or design preorder differs from stock")
    item["preorder_steps"] = len(preorder)
    params = []
    for line in expected.splitlines():
        _, op, key, _, arg, _, status = line.split("\t")
        if op == "70":
            ty, _, size, _ = arg.split(",")
            name = bytes.fromhex(key)[:int(size)].decode()
            if not name.startswith("@"):
                params.append((name, ty, status))
    observed = re.findall(r"^K param (\S+) (\d+) (\d+)$", log, re.M)
    tested = {name for name, _, _ in params}
    if not params or [entry for entry in observed if entry[0] in tested] != params:
        raise RuntimeError("parameter errors differ from stock")
    item.update(checked_parameters=len(observed), parameter_cases=len(params))
    for name in dict.fromkeys(r[0] for r in scene):
        wanted.extend([("0", r[4].split(",")[1]) for r in scene
                       if r[0] == name and r[4].split(",")[2] == "0"] * 2)
    for row in resources:
        if row[1] == "54":
            wanted.extend([("0", row[6])] * 2)
    batches = []
    routers = 0
    for key, raw, status, chosen in re.findall(r"^K fold (\d+) (\[[0-9, ]*\]) (\d+) (\[[0-9, ]*\])$", log, re.M):
        ids = json.loads(raw)
        last = {slot: i for i, slot in enumerate(ids)}
        keys = sorted(last)
        position = keys.index(int(key)-1) + 1 if int(key)-1 in last else 0
        order = [last[i] for i in keys]
        if json.loads(chosen) != order or int(status) != (position << 32) + len(keys):
            raise RuntimeError(f"fold order or router mismatch for {raw} key {key}")
        batches.append((int(key), ids, [int(status)] + order))
        routers += position != 0
    authored = [(0, [] if r[3] == "-" else list(map(int, r[3].split(","))), list(map(int, r[6].split(","))))
                for r in (line.split("\t") for line in expected.splitlines()) if r[1] == "76" and r[4] == "0"]
    if not authored or not any(batches[i:i+len(authored)] == authored for i in range(len(batches))):
        raise RuntimeError(f"did not see the original write batches {authored}")
    item.update(folded_batches=len(batches), folded_routers=routers)
    scalar_writes = [(row[4].split(",")[0], list(map(int,row[6].split(",")[1:]))) for row in
                     (line.split("\t") for line in expected.splitlines()) if row[1]=="82"]
    scalars = [(id,json.loads(rows)) for id,rows in re.findall(r"^K scalar (\d+) stores (\[[0-9, ]*\])$", log, re.M)]
    if not scalar_writes or not any(scalars[i:i+len(scalar_writes)] == scalar_writes for i in range(len(scalars))):
        raise RuntimeError(f"typed store tags, payloads or sites differ from stock {scalars}")
    item.update(scalar_actions=len(scalars), scalar_stores=sum(len(v)//3 for _,v in scalars))
    accesses = re.findall(r"^K access ([0-3]) (\d+)$", log, re.M)
    if {kind for kind, code in accesses if code=="0"} != set("0123"):
        raise RuntimeError(f"missing write, send, command or demand {Counter(accesses)}")
    demands = re.findall(r"^K demands (\[[0-9, ]+\]) (\[[0-9, ]+\]) (\[[0-9, ]+\])$", log, re.M)
    if not demands:
        raise RuntimeError("no demand batches in mounted calls")
    for keys, tags, merged in demands:
        by_key = {}
        for resource, tag in zip(json.loads(keys), json.loads(tags), strict=True):
            prev = by_key.get(resource, 0)
            by_key[resource] = 4 if max(tag,prev) == 4 else (tag | prev)
        if json.loads(merged) != [word for key in sorted(by_key) for word in (key, by_key[key])]:
            raise RuntimeError(f"resource demand order differs for {keys} {tags}")
    item.update(callbacks=dict(Counter(kind for kind,_ in accesses)), demand_batches=len(demands))
    # Use the real Rust Image::slot replies, including distinct staged
    # values, duplicate reads and missing cells. Check every ordered set.
    sources = {}
    seen = set()
    for line in expected.splitlines():
        _, op, _, args, metadata, status, result = line.split("\t")
        if op != "127":
            continue
        key, bits, size = map(int, metadata.split(","))
        values = list(map(int, args.split(",")))
        if key in values[size:]:
            bits |= 8
        source, count, *reads = map(int, result.split(","))
        if status != "0" or count != len(reads) or reads != sorted(set(reads)):
            raise ValueError(f"bad image reference {line}")
        if (key, bits) in seen or sources.setdefault(str(bits), str(source)) != str(source):
            raise ValueError(f"inconsistent source for {line}")
        seen.add((key, bits))
    if seen != {(key, bits) for key in range(8) for bits in range(32)}:
        raise ValueError("incomplete image reference")
    item["image_vectors"] = len(seen)
    events = re.findall(r"^K image (\d+) (\d+) (\d+) (\d+) (\d+)$", log, re.M)
    slot_reads = []
    for _, bits, source, before, after in events:
        if bits == "32":
            if source != "5":
                raise RuntimeError("dropped direct subscription")
        else:
            slot_reads.append((bits, source))
            expected_source = sources[bits]
            if source != expected_source:
                raise RuntimeError(f"source mismatch {bits} {source} {expected_source}")
        if int(after)-int(before) not in ((0,1) if source in ("2","3","4","5") else (0,)):
            raise RuntimeError(f"invalid read count {before} {after}")
    if len(sources) != 32 or not slot_reads:
        raise RuntimeError("no image reads")
    item["image_reads"] = len(events)
    alias_vectors = {tuple(map(int,r[4].split(","))): r[6] for r in
                     (line.split("\t") for line in expected.splitlines()) if r[1]=="84"}
    alias_reads = re.findall(r"^K alias (\d+) (\d+) (\d) (\d) (\d+)$", log, re.M)
    if not alias_reads or len(alias_vectors) != 96:
        raise RuntimeError(f"missing mounted alias decisions {len(alias_reads)}")
    for id, deriving, kind, linked, result in alias_reads:
        # Only the relative order of these two indices matters.
        i, d = int(id), int(deriving)
        relative = 1 + (i > d) - (i < d)
        if alias_vectors[relative, 1, int(kind), int(linked)] != result:
            raise RuntimeError(f"alias decision mismatch {id} {deriving} {kind} {linked} {result}")
    item.update(slot_sources=dict(Counter(v for b,v in slot_reads)),
                alias_sources=dict(Counter(v for *_,v in alias_reads)))
    time_stages = re.findall(r"^K time (\d) (\d) (\d)$", log, re.M)
    requested = [v for live,tick,v in time_stages if live=="1" and tick=="0"]
    if "00101" not in "".join(requested):
        raise RuntimeError(f"missing countdown transitions {time_stages}")
    item.update(time_contexts=len(requested), time_stages=requested.count("1"))
    for stage in ("restore", "save"):
        reference, = [line.split("\t") for line in expected.splitlines()
                      if line.startswith(f"settings_{stage}\t86\t")]
        matches = re.findall(rf"^K settings {stage} (\d+) (\[[0-9, ]*\])$", log, re.M)
        selected = [slot for _, batch in matches for slot in json.loads(batch)]
        count, *store_slots = map(int, reference[6].split(","))
        if (len(selected) != count or selected != store_slots or
                sum(int(n) for n,_ in matches) != len(reference[3].split(","))):
            raise RuntimeError(f"settings {stage} differed from the stock store {matches}")
        item[f"settings_{stage}"] = selected
    replies = re.findall(r"^K setting reply (\d+) (\d+) (\d+)$", log, re.M)
    decisions = [tuple(map(int, row)) for row in replies]
    expected_replies = []
    for line in expected.splitlines():
        if line.startswith("settings_flow\t125\t"):
            _, _, _, _, args, _, values = line.split("\t")
            _, slot, status = map(int, args.split(","))
            decision = int(values.split(",")[-1])
            if decision != 2:
                expected_replies.append((slot, status, decision))
    if not expected_replies or decisions != expected_replies:
        raise RuntimeError(f"unexpected setting replies {decisions}")
    item["setting_replies"] = decisions
    starts = re.findall(r"^K viewport (\d) (\d) (\d+)$", log, re.M)
    sizes = re.findall(r"^K resize (\d+) (\d+)$", log, re.M)
    if ("1","1","71") not in starts or sizes != [("2","0"),("2","1"),("34","1"),("34","0")]:
        raise RuntimeError(f"missing mounted viewport transitions {len(starts)} {sizes}")
    item.update(viewport_boots=len(starts), viewport_resizes=len(sizes))
    graphs = re.findall(r"^K graph (\[[0-9, ]+\]) (\[[0-9, ]+\])$", log, re.M)
    stages = re.findall(r"^K init (\d) (\d) (\d) (\d+) (\d+) (\d)$", log, re.M)
    if not graphs or not stages or {line[0] for line in stages} != {"0","1"}:
        raise RuntimeError("no graph sizing or missing one of the mount passes")
    for inputs, outputs in graphs:
        slots, derives, resources, pages, readers, mutations, each, data, selection, mask = json.loads(inputs)
        pages = pages if data and (selection & (1<<19)) else 0
        first = slots + (4*resources + 5*pages + readers if data else 0)
        if json.loads(outputs) != [pages, first, first + derives + 2*mutations,
                                  bool(data and mask&1 and each > 1), bool(data and mask&2 and selection&2)]:
            raise RuntimeError(f"graph sizes differ {inputs} {outputs}")
    initializers = {tuple(r[4].split(",")): r[6] for r in
                    (line.split("\t") for line in expected.splitlines()) if r[1]=="90"}
    for second, owned, late, slot, router, phase in stages:
        key = (second, owned, late, "0", "0" if slot == router else "7")
        if initializers[key] != phase:
            raise RuntimeError(f"wrong initializer phase {key} {phase}")
    item.update(graph_sizes=len(graphs), initializers=len(stages))
    partitions = re.findall(r"^K boot order (\d+) (\[[0-9, ]*\])$",log,re.M)
    if ("1", "[0, 1]") not in partitions:
        raise RuntimeError(f"guarded boot did not defer the router-dependent derive {partitions}")
    item.update(guarded_boots=len(partitions))
    guards = {tuple(r[4].split(",")): r[6] for r in
              (line.split("\t") for line in expected.splitlines()) if r[1] == "79"}
    observed = re.findall(r"^K guard (\d) (\d) (\d) (\d) (\d) (\d+)$", log, re.M)
    if len(guards) != 64 or not {"2", "3"}.issubset({r[0] for r in observed}) or any(
            guards[r[:5]] != r[5] for r in observed):
        raise RuntimeError(f"guard writes differ from stock {observed}")
    deps = re.findall(r"^K before guard (\d) (\d)$", log, re.M)
    if not {("1", "1"), ("1", "0")}.issubset(deps):
        raise RuntimeError(f"missing ordered derives {deps}")
    item.update(guard_writes=len(observed), guard_dependencies=len(deps))
    spends = {tuple(r[4].split(",")): r[6] for r in
              (line.split("\t") for line in expected.splitlines()) if r[1] == "77"}
    observed = re.findall(r"^K spend ([01]) ([01]) ([012]) (\d+)$", log, re.M)
    if len(spends) != 12 or not observed or any(spends[(a,b,c)] != out for a,b,c,out in observed):
        raise RuntimeError(f"ticket outcomes differ from stock {observed}")
    item.update(ticket_outcomes=dict(Counter(out for _,_,_,out in observed)))
    candidates = re.findall(r"^K candidate ([123]) (\d+) (\d+)$", log, re.M)
    verdicts = {kind: [int(status) for k, _, status in candidates if k == kind] for kind in "123"}
    if not {0, 1, 2}.issubset(verdicts["1"]) or not {0, 2}.issubset(verdicts["2"]) or not {0, 4}.issubset(verdicts["3"]):
        raise RuntimeError(f"missing write, derive or reply statuses { {k: sorted(set(v)) for k, v in verdicts.items()} }")
    item.update(candidate_checks={k: len(v) for k, v in verdicts.items()},
                candidate_errors={k: sum(x != 0 for x in v) for k, v in verdicts.items()})
    refresh = [(bytes.fromhex(r[2])[:int(r[4].split(",")[0])].decode(), r[6]) for r in
               (line.split("\t") for line in expected.splitlines()) if r[1] == "74"]
    if not refresh or re.findall(r"^K refresh (\S+) (\d+)$", log, re.M) != refresh:
        raise RuntimeError("terminal refresh rows differ from Rust")
    item.update(terminal_rows=len(refresh))
    windows = [(r[4], r[6]) for r in (line.split("\t") for line in expected.splitlines()) if r[1] == "73"]
    replies = re.findall(r"^K window (\d+) (\d+) (\d+) \[([0-9, ]+)\]$", log, re.M)
    if not windows or [(f"{a},{b},{c}", d.replace(" ", "")) for a,b,c,d in replies] != windows:
        raise RuntimeError("window demand set differs from stock")
    item.update(window_pages=len(windows))
    surfaces = []
    literals = []
    import itertools
    for op, group in itertools.groupby((line.split("\t") for line in expected.splitlines()), key=lambda r: r[1] in ("71", "72") or (r[0] == "canvas_constants" and r[1] == "54")):
        if not op:
            continue
        nodes = []
        for r in group:
            if r[1] == "54":
                nodes.append(("0", r[6]))
                continue
            if r[1] == "72":
                if r[4] != "0":
                    continue
                literals.append(("0", *r[6].split(",")[1:]))
                continue
            args = r[4].split(",")
            if args[5] == "0":
                nodes.append(("0", args[7]))
            surfaces.append((args[5], *r[6].split(",")))
        wanted.extend(nodes * 2)
    if not surfaces or re.findall(r"^K surface (\d+) (\d+) (\d+)$", log, re.M) != surfaces:
        raise RuntimeError("surface requests differ from stock")
    if re.findall(r"^K surface literal (\d+) (\d+) (\d+)$", log, re.M) != literals:
        raise RuntimeError("static canvas arguments differ from stock")
    item.update(surface_requests=len(surfaces), surface_literals=len(literals))
    if not wanted or re.findall(r"^K site (\d+) result (\d+)$", log, re.M) != wanted:
        raise RuntimeError("site lookup calls differ from Rust")
    if not roles or re.findall(r"^K role (\d+) shown (\d+)$", log, re.M) != roles:
        raise RuntimeError("role calls differ from Rust")
    if not handlers or re.findall(r"^K handler (\d+) result (\d+)$", log, re.M) != handlers:
        raise RuntimeError("handler calls differ from Rust")
    payloads = [(r[4].split(",")[0], r[4].split(",")[1], r[6]) for r in
                (line.split("\t") for line in expected.splitlines()) if r[1] == "57"]
    if not payloads or re.findall(r"^K payload (\d+) kind (\d+) count (\d+)$", log, re.M) != payloads:
        raise RuntimeError("event argument counts differ from Rust")
    item.update(event_payloads=len(payloads))
    prefixes = [tuple(row[6].split(",")[:3]) for row in
                (line.split("\t") for line in expected.splitlines())
                if row[1] == "58" and row[4].startswith("0,")]
    if not prefixes or re.findall(r"^K canonical (\d+) (\d+) (\d+)$", log, re.M) != prefixes:
        raise RuntimeError("canonical prefix sizes, work or opaque markers differ from Rust")
    tails = [row[6].split(",")[0] for row in
             (line.split("\t") for line in expected.splitlines()) if row[1] == "59" and row[4] == "0"]
    if not tails or re.findall(r"^K modal-timer bytes (\d+)$", log, re.M) != tails:
        raise RuntimeError("canonical modal and timer sections differ from Rust")
    routers = [tuple(row[6].split(",")[:2]) for row in
               (line.split("\t") for line in expected.splitlines())
               if row[1] == "60" and row[4] in ("0,0,0", "0,1,0")]
    if not routers or re.findall(r"^K routes (\d+) visits (\d+)$", log, re.M) != routers:
        raise RuntimeError("canonical route bytes or visit map sizes differ from Rust")
    cells = [tuple(row[6].split(",")[:2]) for row in
             (line.split("\t") for line in expected.splitlines())
             if row[1] == "63" and row[4].startswith("0,")]
    if not cells or re.findall(r"^K data (\d+) work (\d+)$", log, re.M) != cells:
        raise RuntimeError("canonical data bytes or work counts differ from Rust")
    item["canonical_cells"] = len(cells)
    item.update(canonical_prefixes=len(prefixes), canonical_tails=len(tails),
                canonical_routes=len(routers))
    item.update(site_lookups=len(wanted), role_queries=len(roles), handler_queries=len(handlers))
    action_log = re.findall(r"^K active (\d+) (\d+) (\d+) (\d+) (\d+)$",log,re.M)
    running = None
    opened = stored = 0
    for op,slot,pc,present,packed in action_log:
        if op=="113":
            assert running is None
            running = int(slot)
            opened += 1
        elif op=="114":
            if int(present)!=int(running is not None) or (running is not None and int(packed)!=(running<<32)|int(pc)):
                raise RuntimeError(f"incorrect action attribution {running} {pc} {present} {packed}")
            stored+=int(present)
        elif op=="115":
            assert running is not None
            running=None
    if running is not None or opened==0 or stored==0:
        raise RuntimeError("incomplete action history")
    item.update(invocations=opened, tracked_stores=stored)
    oversized = re.findall(r"^K oversized start\n(.*?)^K oversized finish$", log, re.M | re.S)
    if len(oversized)!=1 or oversized[0].count("K access 2 0\n")!=1:
        raise RuntimeError("missing oversized command callback")
    emitted = re.findall(r"^K value 0 2 1 (\[.*?\])$", oversized[0], re.M)
    text = "雪".encode() * 900
    expected_command = bytes([6,1,0,0,0,2]) + len(text).to_bytes(4,"little") + text
    if len(emitted)!=1 or bytes(json.loads(emitted[0]))!=expected_command:
        raise RuntimeError("oversized command did not run in K")
    item["oversized_command_bytes"] = len(expected_command)
    repeated = re.findall(r"^K repeated start\n(.*?)^K repeated finish$", log, re.M | re.S)
    if len(repeated)!=1 or re.findall(r"^K value 0 40 1 (\[.*?\])$", repeated[0], re.M)!=[str([0,0,0,0,0,0,0,94,64])]:
        raise RuntimeError("missing 40-read K value action or incorrect 120.0 result")
    item["repeated_value_reads"]=40
    value_body = re.findall(r"^K value start\n(.*?)^K value finish$", log, re.M | re.S)
    if len(value_body)!=1:
        raise RuntimeError("missing value action range")
    projected = [(int(action),int(count),int(n),bytes(json.loads(data)))
                 for action,count,n,data in re.findall(r"^K value (\d+) (\d+) (\d+) (\[.*?\])$",value_body[0],re.M)]
    wanted_values=[]
    value_sites=0
    value_commands=0
    sites = re.findall(r"^K write site (\d+) present (\d+)$", (work / "adapted-session.log").read_text(), re.M)
    requested = []
    for line in expected.splitlines():
        _, op, raw, keys, args, status, values = line.split("\t")
        if op=="112" and status=="0":
            header=list(map(int,args.split(",")))
            words=list(map(int,values.split(",")))
            output=bytes.fromhex(raw)[sum(header[6:8]):]
            if len(words)!=2+3*words[0] or len(output)!=words[1]:
                raise RuntimeError("incomplete value stores")
            wanted_values.append((header[0], (len(keys.split(","))-header[5])//2,words[0],output))
            for dest in words[2::3]:
                if dest>>63:
                    value_commands+=1
                else:
                    value_sites+=1
                    requested.append((str(dest),"1"))
        if op == "23":
            requested.append((args, str(int(int(values.split(",")[1]) != 2**64 - 1))))
        if op == "40":
            requested.append((args, values.split(",")[0]))
        if op == "233":
            words = values.split(",")
            if len(words) != 5 or words[0] != "1":
                raise RuntimeError("incomplete wide store sequence")
            requested.append((str(int(words[1])&0xffffffff), "1"))
        if op == "82":
            words = values.split(",")
            if len(words) != 1+3*int(words[0]):
                raise RuntimeError("incomplete scalar store sequence")
            requested.extend((str(int(slot)&0xffffffff), "1") for slot in words[1::3])
    item["write_site_reads"] = len(sites)
    if len(projected)!=241 or projected!=wanted_values or value_sites!=443 or value_commands!=6:
        raise RuntimeError(f"unexpected value actions {len(projected)} or stores {value_sites}")
    item.update(value_actions=len(projected), value_stores=value_sites, value_commands=value_commands)
    if len(requested) != 116+8+value_sites or sites != requested:
        raise RuntimeError(f"unexpected K write-site reads {len(sites)}, first calls {sites[:8]}")
    log = (work / "adapted-session.log").read_text()
    views = re.findall(r"^K journal view (\d+) words (\d+)$", log, re.M)
    widths = {int(line.split("\t")[-1]) for line in expected.splitlines()
              if line.split("\t")[1] == "50" and "," not in line.split("\t")[-1]}
    observed = {int(size) for _, size in views}
    item.update(journal_views=len(views), journal_word_counts=sorted(observed))
    if not widths or observed - {0} != widths - {0}:
        raise RuntimeError(f"journal views {observed} differ from stock {widths}")
    dialogs = re.findall(r"^K dialog (\w+) (\d+)$", log, re.M)
    resets = re.findall(r"^K reset (\d+) (\d+) (\d+)$", log, re.M)
    want_dialogs, want_resets = [], []
    enabled = False
    for line in expected.splitlines():
        trace, op, name, _, args, status, result = line.split("\t")
        if trace != "committed_effects":
            continue
        # The companion reads every commit while the original defers
        # the read over a refusal or a superseding accepted action.
        if op == "42":
            enabled = args == "1"
        if op == "43" and enabled:
            want_dialogs.extend([(bytes.fromhex(name).decode(), status)] * 2)
        if op == "44":
            want_resets.extend([(*args.split(",")[1:], result)] * 2)
    item.update(dialog_queries=len(dialogs), reset_checks=len(resets))
    if not want_resets or not want_dialogs or dialogs != want_dialogs or resets != want_resets:
        raise RuntimeError(f"unexpected K target queries or reset checks {dialogs}, {resets}")
    item.update(operations=len(actual.splitlines()), same_vectors_as_stock=actual == expected,
                sha256=hashlib.sha256(actual.encode()).hexdigest(), exit=int(actual != expected))
    if actual != expected:
        raise RuntimeError("adapted session vectors diverged")


def integrated(work, rust, target, records):
    dest = work / "overlay"
    overlay(rust, dest, target)
    host_provider.install(dest)
    outcomes = {}
    totals = 0
    for mode, cwd in [("stock", rust), ("overlay", dest)]:
        env = os.environ.copy()
        env["SESSION_ABI"] = str(work / "session_abi")
        env["TIMER_ABI"] = str(work / "timer_abi")
        env["LIVE_ABI"] = str(work / "live_abi")
        env["INDEX_ABI"] = str(work / "abi")
        if mode == "overlay":
            env["CARGO_TARGET_DIR"] = str(target / "cp_integration")
            regions.configure(env, work / "regions_abi")
            host_provider.configure(env, work / "regions_abi")
        census = work / (mode + ".tsv")
        env["EXACT_CORE_PLAN_CENSUS_OUTPUT"] = str(census)
        for package in ["exact-core-plan", "exact-core-cost"]:
            cmd = ["cargo", "test", "--offline", "--locked", "--no-fail-fast",
                   "-p", package, "--", "--test-threads=2"]
            if package == "exact-core-cost":
                cmd.append("--show-output")
            log = work / f"{mode}-{package}.log"
            print(mode, package, flush=True)
            with log.open("w") as stream:
                proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=stream, stderr=subprocess.STDOUT)
            output = log.read_text()
            counts = re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;", output, re.M)
            passed, failed, ignored = (sum(int(v[i]) for v in counts) for i in range(3))
            tests = Counter(re.findall(r"^test (.*?) \.\.\. (ok|FAILED|ignored)", output, re.M))
            entry = dict(command=" ".join(cmd), cwd="$RUST_TREE" if mode == "stock" else "$BUILD/overlay",
                         exit=proc.returncode, passed=passed, failed=failed, ignored=ignored,
                         failures=[name for name, result in tests if result == "FAILED"])
            held = re.search(r"HELD first revision: one row (\d+) bytes, 10,000 rows (\d+), (\d+) a row", output)
            if held:
                entry["first_revision_bytes"] = dict(zip(("one", "ten_thousand", "per_row"), map(int, held.groups())))
            if proc.returncode:
                errors = [line for line in output.splitlines() if line.startswith("error[") or "panicked at" in line]
                if errors:
                    entry["errors"] = errors[:8]
            if package == "exact-core-plan" and census.is_file():
                entry["census_sha256"] = hashlib.sha256(census.read_bytes()).hexdigest()
                for line in output.splitlines():
                    if line.startswith("census differs at line"):
                        entry["diagnostic"] = line
            if mode == "stock":
                outcomes[package] = tests
            else:
                entry["same_outcomes_as_stock"] = tests == outcomes[package]
                if package == "exact-core-plan":
                    stock = work / "stock.tsv"
                    entry["same_census_as_stock"] = (stock.exists() and census.exists()
                                                       and stock.read_bytes() == census.read_bytes())
            print(entry, flush=True)
            records.append(entry)
            if (proc.returncode or failed or not passed or not entry.get("same_outcomes_as_stock", True)
                    or not entry.get("same_census_as_stock", True)):
                totals += 1
                print(output[-1200:], flush=True)
    if all(r["passed"] for r in records):
        adapted_session(work, dest, env, records)
        from faults import settings_faults, image_faults, run_faults, timer_faults, style_faults, region_faults
        settings_faults(work, dest, env, records)
        image_faults(work, dest, env, records)
        run_faults(work, dest, env, records)
        timer_faults(work, dest, env, records)
        style_faults(work, dest, env, records)
        region_faults(work, dest, env, records)
        from faults import hook_faults, live_faults, state_faults, write_faults
        live_faults(work, env, records)
        write_faults(work, dest, env, records)
        state_faults(work, dest, env, records)
        hook_faults(work, env, records)
        from faults import mixed_faults, curry_faults
        curry_faults(work, env, records)
        mixed_faults(work, env, records)
        from faults import door_faults
        door_faults(work, dest, env, records)
        from faults import finish_faults
        finish_faults(work, dest, env, records)
        from faults import before_faults
        before_faults(work, dest, env, records)
        from faults import install_faults, output_faults
        output_faults(work, dest, env, records)
        install_faults(work, dest, env, records)
    if totals:
        raise RuntimeError(f"{totals} integration runs failed or diverged. See rung 3.")
