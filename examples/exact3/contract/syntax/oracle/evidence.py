"""Publish evidence only after every check from this run succeeded."""
from collections import Counter
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import struct
import sys
import subprocess

src = Path(__file__).resolve().parents[1]
rust = Path(os.environ["RUST_TREE"])
crate = rust / "contract/syntax"

def get(path):
    return Path(path).read_text().strip()

def numbers(path, pattern):
    m = re.search(pattern, get(path))
    assert m, (path,pattern)
    return tuple(map(int,m.groups()))

def digest(path):
    return sha256(Path(path).read_bytes()).hexdigest()

def suite(path):
    log = get(path)
    counts = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;",log)
    assert counts and "FAILED" not in log
    return sum(map(int,counts))

def check_join():
    # Check the actual module independently after removing comments
    # and byte literals, including the vendored sources.
    code = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', get("syntax.lsrk"))
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',code,re.M)
    duplicates = [name for name,n in Counter(names).items() if n>1]
    assert not duplicates, duplicates
    calls = set(re.findall(r'\b(\w+)\(',code))
    builtins = set(("as_i64 as_mut_slice as_slice as_u32 as_u64 as_u8 clz32 clz64 "
                    "f32_to_bits f64_to_bits f64_to_f32 fixed_new i64_to_f64 "
                    "read_u32_le tail tail_mut take take_mut").split())
    missing = calls-set(names)-builtins
    assert not missing, missing
    return len(names)

def aggregate():
    claims = json.loads(get("claims.json"))
    with (src/"GROUPS.tsv").open() as f:
        groups = list(csv.DictReader(f, delimiter="\t"))
    owners = {p:g["group"] for g in groups for p in g["paths"].split(",")}
    with Path("coverage.csv").open("w",newline="") as f:
        writer = csv.DictWriter(f,fieldnames="rust_path rust_lines kind status rung k_paths notes".split(),lineterminator="\n")
        writer.writeheader()
        for path,owner in sorted(owners.items()):
            # Normalize physical line counts to the lead brief's split convention.
            lines = (rust/path).read_text().split("\n")
            kind = "test" if "/tests/" in path or path.endswith(("/tests.rs","_tests.rs")) else "src"
            row = claims.get(path,dict(rust_path=path,kind=kind,status="untouched",rung="0",k_paths="",notes=owner))
            assert kind==row["kind"], path
            if path in claims:
                assert int(row["rust_lines"]) in (len(lines),len(lines)-1), path
            writer.writerow(dict(row,rust_lines=len(lines)))

def ledger():
    with Path("coverage.csv").open(newline="") as f:
        rows = list(csv.DictReader(f))
    assert len(rows)==len(set(r['rust_path'] for r in rows))==93
    assert {rust/r['rust_path'] for r in rows}==set(crate.rglob("*.rs"))
    assert sum(int(r['rust_lines']) for r in rows)==41181
    with (src/"GROUPS.tsv").open() as f:
        ownership = list(csv.DictReader(f, delimiter="\t"))
    totals = {}
    for row in rows:
        path = rust / row["rust_path"]
        assert int(row['rust_lines'])==len(path.read_text().split('\n')), path
        for item in row["k_paths"].split():
            assert (src / item).is_file(), item
        rung = int(row["rung"])
        status = row["status"]
        assert 0<=rung<=3 and (status=="untouched")== (rung==0)
        if rung==3 and row["kind"]=="src":
            group = next(r["group"] for r in ownership if row["rust_path"] in r["paths"].split(","))
            assert group in get("groups.txt").splitlines(), (row["rust_path"],group)
            table = src/"coverage.csv" if group in ("lex","cursor") else src/group/"coverage.csv"
            with table.open(newline="") as f:
                claim = next(r for r in csv.DictReader(f) if r["rust_path"]==row["rust_path"])
            assert claim["rung"]=="3" and claim["status"]==status, row["rust_path"]
        key = f"{status} at rung {rung}"
        total = totals.setdefault(key,dict(files=0, lines=0))
        total["files"] += 1
        total["lines"] += int(row["rust_lines"])
    return rows,totals

def case_counts(rows):
    # The two stack tests use unnamed threads. Identify their distinct
    # generated sources, including size and the first nested construct.
    anonymous = Counter()
    with open("harvest.bin","rb") as f:
        while header:=f.read(20):
            tn,n,_,_,_ = struct.unpack("<5I",header)
            name = f.read(tn)
            if name==b'-':
                anonymous[(n,f.read(n).splitlines()[3].strip())] += 1
            else:
                f.seek(n,1)
    assert anonymous=={(68117,b"column"):2,(535990,b"match some(1)"):2}
    named = set(get("producers.txt").splitlines())-{"-"}
    names = {n.split("::")[-1] for n in named}
    names.update(["declaration_ranges_fit_the_existing_parse_stack",
                  "declaration_ranges_fit_the_existing_match_stack"])
    passed = {n.split("::")[-1] for n in re.findall(r"^test (\S+) \.\.\. ok$",get("integrated.log"),re.M)}
    cases = {}
    for row in rows:
        if row["kind"]!="test":
            continue
        path = rust / row["rust_path"]
        assert path.read_bytes()==(Path("work")/row["rust_path"]).read_bytes()
        tests = set(re.findall(r"#\[test\]\s*fn (\w+)\(",path.read_text()))
        assert tests<=passed and len(tests)==path.read_text().count("#[test]")
        missing = sorted(tests-names)
        key = str(path.relative_to(crate))
        cases[key] = dict(tests=len(tests),lexer_inputs_seen=len(tests)-len(missing))
        if missing:
            cases[key]["without_lexical_inputs"] = missing
            assert key=="src/inline/tests.rs" and len(missing)==4, (key,missing)
    assert len(cases)==12 and sum("without_lexical_inputs" in c for c in cases.values())==1
    assert sum(cases["tests/it/"+s+".rs"]["tests"] for s in ["fmt","migrate","parse"])==93
    cases["tests/it/main.rs"]["includes"] = "93 cases counted in fmt, migrate and parse"
    return cases

def shared_consumers():
    result={}
    for name,minimum,probes in [
        ("equality",1,{"comparisons":(19,r"(\d+) Wasm cleared-file and expression comparisons matched")}),
        ("expanded",1,{"handles":(5,r"(\d+) Wasm expansion handle, scope and ambiguous call checks matched")}),
        ("parser",7,{"requests":(15,r"(\d+) Wasm parser and child requests matched")}),
        ("source",103,{
            "parsed":(2897,r"(\d+) Wasm source projections matched pinned Rust"),
            "page_results":(24,r"(\d+) page result expression trees matched Rust"),
            "function_results":(30,r"(\d+) indented function result trees matched Rust"),
            "diagnostics":(561,r"(\d+) ordered source diagnostic lists matched Rust"),
            "limits":(17,r"(\d+) refusal and component checks passed"),
            "views":(6,r"(\d+) source-to-expansion checks passed"),
            "operands":(174,r"(\d+) expanded operand paths, spellings and spans matched Rust"),
            "errors":(26,r"(\d+) ordered expansion refusals matched Rust"),
            "action_roots":(46,r"(\d+) action roots and ordered cycle errors matched Rust"),
            "action_graphs":(193,r"(\d+) checked and hygienic action graphs matched Rust"),
            "retained":(386,r"(\d+) retained action graphs through checked regions matched Rust"),
            "file_actions":(208,r"(\d+) file-local action lists matched Rust"),
            "stale_actions":(1,r"(\d+) stale plan refused"),
            "action_limits":(6,r"(\d+) action capacity and stale view refusals passed"),
            "actions":(16,r"(\d+) expanded calls, parameters, locals and reads matched Rust"),
            "guards":(23,r"(\d+) guard resource name lists matched Rust"),
            "guard_limits":(6,r"(\d+) invalid input or capacity checks passed"),
            "thunk_tables":(471,r"(\d+) instance and thunk tables matched Rust"),
            "expansion_retries":(2,r"(\d+) small expansion loans retried"),
            "derive_tables":(51,r"(\d+) prepared derive tables matched Rust"),
            "derive_capacity":(1,r"(\d+) short scratch check passed"),
            "derive_errors":(5,r"(\d+) ordered derive refusals matched Rust"),
            "regions":(50,r"(\d+) expanded region visits, operands and instances matched Rust"),
        }),
    ]:
        log=name+".log"
        passed,total=numbers(log,r"3-arm parity test \S+: (\d+)/(\d+) passed")
        assert passed==total and passed>=minimum,log
        counts={}
        for key,(least,pattern) in probes.items():
            n,=numbers(log,pattern)
            assert n>=least,(log,key,n)
            counts[key]=n
        result[name]=dict(command=f"bash shared/{name}-check.sh",tests=passed,wasm=counts,
                          log_sha256=digest(log))
    files,=numbers("source.log",r"(\d+) pinned Contract files in source suite")
    assert files>=210
    result["source"]["pinned_files"]=files
    extra,=numbers("source.log",r"(\d+) additional pinned files in Rust comparison")
    assert extra>=933
    result["source"]["additional_files"]=extra
    result["source"]["unfinished_files"]=0
    native,=numbers("source.log",r"(\d+) native source and expansion results matched Wasm byte for byte")
    assert native==sum(result["source"]["wasm"].values())
    result["source"]["native"]=native
    return result

def combined():
    approved,total,residual = numbers('joined.native.log',r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual')
    assert approved+residual==total and approved>0
    assert numbers('joined.verify.log',r'(\d+)/(\d+) sites Lean-certified')==(approved,total)
    assert numbers('joined.wasm.log',r'LEAN (\d+)/(\d+)')==(approved,total)
    graph=json.loads(get("graph.json"))
    assert graph["sites"]+graph["standalone_calls"]==total
    assert graph["residual"]+graph["standalone_residual"]==residual
    assert graph["approved"]+graph["residual"]==graph["sites"]
    assert numbers("graph.replay.log",r"(\d+) Wasm scans matched (\d+) raw tokens")==numbers("wasm.log",r"(\d+) Wasm scans matched (\d+) raw tokens")
    graph["replay"]="node oracle/wasm.js graph.wasm"
    accepted,declared,sums=numbers("records.log",r"(\d+)/(\d+) records accepted (\d+) sums")
    passed,attempted=numbers("records.log",r"(\d+)/(\d+) passed")
    records=json.loads(get("records/imports.json"))
    assert not records["rejected"] and accepted==declared==passed==attempted==len(records["accepted"])
    assert records["accepted"]==re.findall(r"^pub record (\w+):",get("syntax_fields.lsrk"),re.M)
    assert set(graph["imports"])<=set(records["accepted"])
    graph["records"]=dict(command="python3 -B oracle/imports.py",declared=declared,
                          passed=passed,local_sums=sums)
    checked,all_tests=numbers("shared.log",r"(\d+)/(\d+) passed")
    wasm,=numbers("shared.log",r"(\d+) Wasm session probes matched")
    storage,=numbers("shared.log",r"(\d+) Wasm storage probes matched")
    assert checked==all_tests and checked>=5 and wasm>=22 and storage>=6
    for module in (src/"shared/sources.txt").read_text().splitlines():
        assert graph["sha256"][module]==digest(src/"shared"/module)
        assert module in graph["modules"]
    assert graph["sha256"]["motion_slots.lsrk"]==digest(src/"shared/motion_slots.lsrk")
    assert "motion_slots.lsrk" in graph["modules"]
    assert numbers("motion.log",r"3-arm parity test test_motion_slots.lsrk: (\d+)/(\d+) passed")==(3,3)
    generated,=numbers("motion.log",r"matched (\d+) generated inputs")
    boundaries,invalid,quoted=numbers("motion.log",r"compared (\d+) invalid (\d+) quoted (\d+)")
    wasm,links=numbers("motion.log",r"wasm (\d+) links (\d+)")
    assert generated==boundaries==1000000 and invalid and quoted
    assert (wasm,links)==(193,7)
    graph["motion"]=dict(command="bash shared/motion-check.sh",tests=3,generated=generated,
                         boundaries=boundaries,invalid_utf8=invalid,quoted_refusals=quoted,
                         wasm=wasm,links=links,log_sha256=digest("motion.log"))
    assert graph["sha256"]["session.lsrk"]==digest(src/"shared/session.lsrk")
    graph_sessions,=numbers("graph.session.log",r"(\d+) Wasm parser session cases matched")
    span_cases,=numbers("graph.session.log",r"(\d+) Wasm span and extent cases matched")
    assert span_cases==8
    for kind in ("occurrence","range precondition"):
        assert (4,)==numbers("shared.log",r"(\d+) Wasm "+kind+" probes matched")
    assert graph_sessions==29 and "native session loans matched" in get("actions.log")
    graph["session"]=dict(command="bash shared/check.sh",tests=checked,wasm=wasm,storage=storage,
                          graph_command="node cursor/oracle/session.js graph.wasm",graph_cases=graph_sessions,span_cases=span_cases,occurrence=4,range_precondition=4)
    roots,refusals,controls=numbers("actions.log",r"(\d+) Wasm statement rows, (\d+) refusals, (\d+) control requests")
    assert roots+refusals+controls==115 and roots and refusals and controls==2
    assert (roots,refusals,controls)==(44,69,2)
    branches=numbers("actions.log",r"BRANCHES (\d+) Wasm control rows, (\d+) refusals")
    matches=numbers("actions.log",r"MATCHES (\d+) Wasm control rows, (\d+) refusals")
    assert branches==(40,47) and matches==(36,55)
    native,=numbers("actions.log",r"(\d+) native statement traces matched")
    assert native==115+sum(branches)+sum(matches)
    doc_tests,doc_total=numbers("document.log",r"(\d+)/(\d+) passed")
    probes={kind:numbers("document.log",r"(\d+) Wasm "+kind+" leases matched")[0]
            for kind in ("expression","attribute","file","expansion and write")}
    assert doc_tests==doc_total and doc_tests>=5 and probes["expansion and write"]==9
    assert probes["expression"]>=5 and probes["attribute"]>=4 and probes["file"]>=10
    assert graph["sha256"]["document.lsrk"]==digest(src/"shared/document.lsrk")
    assert "document.lsrk" in graph["modules"]
    loans,stmts,exprs=numbers("actions.log",r"(\d+) Wasm syntax leases, (\d+) statements, (\d+) expressions")
    assert (loans,stmts,exprs)==(120,279,256)
    assert (loans,)==numbers("actions.log",r"(\d+) native syntax leases matched")
    assert loans==roots+branches[0]+matches[0]
    graph["document"]=dict(command="bash shared/document-check.sh",tests=doc_tests,
                           wasm=probes,live=loans,statements=stmts,expressions=exprs,
                           trace_sha256=digest("leased.bin"))
    for log,minimum in (("diagnostics",1),("partial",1),("inspection",4)):
        passed,total_tests=numbers(log+".log",r"(\d+)/(\d+) passed")
        assert passed==total_tests and passed>=minimum
        graph["document"][log]=dict(tests=passed)
    assert (13,)==numbers("diagnostics.log",r"(\d+) Wasm diagnostic loans matched")
    assert (69,)==numbers("diagnostics.log",r"(\d+) Wasm statement refusals matched")
    assert (19,)==numbers("partial.log",r"(\d+) Wasm raw and normalized File responses matched")
    graph["document"]["diagnostics"].update(command="bash shared/diagnostics-check.sh",
        wasm=13,captured=69,sha256=digest(src/"shared/diagnostics.lsrk"))
    graph["document"]["partial"].update(command="bash shared/partial-check.sh",
        wasm=19,sha256=digest(src/"shared/partial.lsrk"))
    graph["document"]["inspection"].update(command="python3 -B oracle/inspection.py")
    graph["document"]["consumers"]=shared_consumers()
    graph["actions"]=dict(commands=["node oracle/actions.js actions.bin","K_ACTION_ABI=$PWD/graph_abi/graph.rs rustc --edition 2024 -O -L $PWD -l static=graph oracle/actions.rs -o actions","./actions"],
                          rows=roots,refusals=refusals,requests=controls,native=native,
                          branches=dict(rows=branches[0],refusals=branches[1]),
                          matches=dict(rows=matches[0],refusals=matches[1]),trace_sha256=digest("actions.bin"))
    n,volume,ok,errors,peak=numbers("nested.log",r"(\d+) nested inputs, (\d+) bytes, (\d+) roots, (\d+) refusals, (\d+) peak rows")
    branches,options,patterns=numbers("nested.log",r"(\d+) if, (\d+) option, (\d+) multi-arm")
    assert n==ok+errors==1000000 and branches+options+patterns==ok
    assert (branches,options,patterns,errors)==(242883,46266,44543,666308)
    graph["actions"]["generated"]=dict(command="./nested",seed="0x5ca7103d",
        source_sha256=digest(src/"oracle/nested.rs"),inputs=n,bytes=volume,roots=ok,
        conditionals=branches,options=options,patterns=patterns,refusals=errors,peak_rows=peak)
    tests,total_tests=numbers("assembled.log",r"(\d+)/(\d+) passed")
    assert tests==total_tests and tests>=24
    mutations=get("assembly.negative.log").splitlines()
    assert len(mutations)>=73 and all(s.endswith(" rejected") for s in mutations)
    graph["assembly"]=dict(commands=["laser test assembled.lsrk --native-timeout-ms 3600000","python3 oracle/assembly.py"],
                           sha256=digest("assembled.lsrk"),tests=tests,mutations_rejected=len(mutations))
    groups = {}
    for group in get("groups.txt").splitlines():
        if group=="lex":
            groups[group] = "See root rungs"
            continue
        from groups import result
        groups[group]=result(group)
    return dict(commands=["python3 oracle/join.py .","laser verify joined.lsrk --lean --target=native64",
                          "laser build joined.lsrk --release --lean --target=native64 --emit-abi all_abi --static-lib libjoined.a",
                          "laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lex"],
                sources=json.loads(get("joined.json")),sha256=digest("joined.lsrk"),groups=groups,graph=graph,
                approved=approved,sites=total,residual=residual)

def build():
    rows,totals = ledger()
    approved,total,residual = numbers('native.log',r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual')
    assert approved+residual==total and approved>0
    assert 'LEAN CHECKED' in get('verify.log')
    assert numbers('verify.log',r'(\d+)/(\d+) sites Lean-certified')==(approved,total)
    assert numbers('wasm.log',r'LEAN (\d+)/(\d+)')==(approved,total)
    vectors,raw,tokens,errors = numbers('vectors.txt',r'(\d+) vectors, (\d+) raw, (\d+) tokens, (\d+) errors')
    files,constructed = numbers('vectors.txt',r'(\d+) UTF-8 repository files plus (\d+) constructed cases')
    calls,unique,producers,largest = numbers('harvest.txt',r'boundary calls (\d+) unique (\d+) producers (\d+) max bytes (\d+)')
    assert vectors==files+constructed+unique+27
    assert numbers('compare.log',r'(\d+) native vectors matched')==(vectors,)
    assert numbers('wasm.log',r'(\d+) Wasm scans matched (\d+) raw tokens')==(vectors,raw)
    assert numbers('wasm.log',r'(\d+) wasm unit queries passed')==(4,)
    assert numbers('compare.log',r'(\d+) matched unit queries')==(1022,)
    assert numbers('compare.log',r'(\d+) ordered tables, (\d+) split queries matched')==(8,102)
    assert numbers('compare.log',r'(\d+) typed events matched')==(20,)
    tests,all_tests = numbers('parity.log',r': (\d+)/(\d+) passed')
    assert tests==all_tests and tests>0
    smoke,batches,short_names = numbers('pilot.txt',r'(\d+) three-arm vectors in (\d+) batches covering (\d+)')
    type_tests,type_batches = numbers('pilot.txt',r'(\d+) three-arm type vectors in (\d+) batches')
    assert numbers('types.txt',r'(\d+) type display vectors')==(type_tests,)
    parts,attempted = numbers('corpus.log',r'(\d+) shards for (\d+) vectors')
    groups = re.findall(r'corpus_(\d+)\.lsrk (\d+) vectors (\d+) replay batches (\d+) checks',get('corpus.log'))
    assert sorted(int(g[0]) for g in groups)==list(range(parts))
    assert sum(int(g[1]) for g in groups)==attempted==vectors
    checks = sum(int(g[3]) for g in groups)
    replay_batches = sum(int(g[2]) for g in groups)
    mutations = re.findall(r'^seed (\d+) rejected by (\w+)',get('mutations.log'),re.M)
    assert [int(m[0]) for m in mutations]==list(range(25))
    comparisons,refused,messages=numbers("generated.log",r"(\d+) lexical comparisons, (\d+) refusals, (\d+) diagnostics")
    malformed,=numbers("generated.log",r"(\d+) malformed byte comparisons")
    assert comparisons>=1000000 and malformed==comparisons and 0<refused<comparisons and messages>=refused
    omissions=[line.split()[1] for line in get("skips.txt").splitlines()]
    assert len(set(omissions))==len(omissions)>=17
    assert get("skipped.log").splitlines()==["Rejected omission "+name for name in omissions]
    deployed = Path("work/contract/syntax/src")
    for name in ("grammar_table.rs","lex_raw.rs","lexer.rs"):
        assert (deployed/name).read_bytes().endswith((src/"oracle/adapter"/name).read_bytes()), name
    adapter=src/"oracle/adapter"
    assert (deployed/"type_rows.rs").read_bytes()==(adapter/"type_rows.rs").read_bytes()
    for part in ("lib_impl.rs","type_impl.rs"):
        assert (adapter/part).read_text() in (deployed/"lib.rs").read_text()
    assert numbers("projections.log",r"(\d+) coordinate pairs, (\d+) event selections, (\d+) type displays matched")==(64,48,110)
    syntax = suite('harvest.log')
    assert syntax==167 and suite('integrated.log')==syntax+1
    assert 'allowlist_regressions.rs' in get('integrated.log')
    return {
        "crate":"contract-syntax",
        "combined":combined(),
        "scope":"Root rungs cover the lex group. Integrated bodies replaced in grammar_table.rs, lex_raw.rs and lexer.rs. K also handles span coordinates, type display and typed events. Rust retains parsing and downstream operations.",
        "exact3_pin":get('exact3-pin'),"compiler_pin":get('compiler-pin'),
        "host":{"system":platform.system(),"release":platform.release(),"machine":platform.machine(),
                "rustc":get('rustc'),"node":subprocess.check_output(['node','--version'],text=True).strip()},
        "sha256":{file:digest(file) for file in ('syntax.lsrk','cases.bin','types.bin')},
        "coverage":totals,
        "rungs":{
            "1":{"commands":["laser verify syntax.lsrk --lean --target=native64",
                             "laser build syntax.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsyntax.a"],
                 "joined_names":check_join(),"sites":total,"approved":approved,"residual":residual},
            "2":{"commands":["cargo build --offline --locked --release -p contract-syntax",
                             "python3 oracle/harvest.py setup","cargo test --offline --locked -p contract-syntax",
                             "python3 oracle/harvest.py collect","./vectors","./types","./types ranges","./queries",
                             "python3 oracle/replay.py","laser test cases.lsrk",
                             "python3 oracle/corpus.py (laser test corpus_NNN.lsrk per shard)",
                             "python3 oracle/mutate.py (laser test seedN.lsrk per mutation)","./compare"],
                 "test_cases_during_capture":syntax,"boundary_calls":calls,"unique_inputs_with_origin":unique,
                 "producer_names_including_anonymous":producers,"largest_bytes":largest,
                 "repository_files":files,"boundary":constructed+27-3000,"seeded":3000,
                 "raw_rows":raw,"public_tokens":tokens,"diagnostics":errors,
                 "native_vectors":vectors,"three_arm_vectors":attempted,"shards":parts,"reused_shards":get("corpus.log").count("(cached)"),
                 "corpus_checks_including_repeated_base_tests":checks,"replay_batches":replay_batches,
                 "focused_checks":tests,"focused_vectors_also_in_corpus":smoke,"focused_batches":batches,
                 "focused_producer_names":short_names,"type_display_vectors":type_tests,"type_batches":type_batches,
                 "unit_queries":1022,"ordered_tables":8,"split_queries":102,"typed_events":20,
                 "mutations_rejected":len(mutations)},
            "3":{"commands":["python3 oracle/adapter/install.py",
                             "rustc --edition 2024 --crate-name syntax_ffi --crate-type rlib ffi/abi/syntax.rs -O -L . -l static=syntax -o libsyntax_ffi.rlib",
                             "cargo test --offline --locked -j 1 -p contract-syntax -p contract-validate","source oracle/adapter/compare.sh",
                             "source oracle/paired.sh","source oracle/generate.sh"],
                 "generated_sources":comparisons,"generated_refusals":refused,"generated_messages":messages,
                 "malformed_bytes":malformed,"rejected_omissions":omissions,
                 "coordinate_pairs":64,"event_selections":48,"type_displays":110,"contract-syntax":syntax,"contract-validate":1,"lexical_replay_by_file":case_counts(rows)}
        },
        "wasm":{"commands":["laser build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex","node oracle/wasm.js"],
                "bytes":Path('syntax.wasm').stat().st_size,"unit_queries":4,"vectors":vectors,"approved":approved,"residual":residual}
    }

if __name__=="__main__":
    if sys.argv[1:]==["--ledger"]:
        aggregate()
        print("Combined inventory",ledger()[1])
        sys.exit(0)
    result = build()
    (src/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")
    print("evidence.json",result["coverage"])
