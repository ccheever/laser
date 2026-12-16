"""One reproducible core gate. A failed stage leaves incomplete evidence."""
import csv
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform

from adapter.integrate import build_adapter, integrated
import roots
from mutate import mutations, reader
from replay import WIDTH, tests
from laser_tests import laser_test
from run import API, OUT, SOURCES, build, check_pin, generate, join, provenance, run, rust, verify
from workspace import RUST, harvest, suite

CLAIMS = {
    "types": [2,3,4,5,8,9,10,11,13], "ratio":[7],
    "host":[1,12], "job":[6], "leaf":[1,16,17],
    "pages":[22,"marks"], "lib":[23]
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def scope():
    with open("coverage.csv") as f:
        rows=list(csv.DictReader(f))
    from groups import inventory
    files=inventory()
    assert set(files)=={str(p.relative_to(RUST)) for p in (RUST/"layout/api").rglob("*.rs")}
    h=hashlib.sha256()
    for path,item in files.items():
        data=(RUST/path).read_bytes()
        assert int(item["rust_lines"])==len(data.split(b"\n")),path
        h.update(path.encode()+b"\0"+data)
    for row in rows:
        path=row["rust_path"]
        for k in row["k_paths"].split():
            assert Path(k).is_file(),k
        if row["rung"]!="0":
            assert path in {f"layout/api/src/{m}.rs" for m in CLAIMS} and int(row["rung"])<=3
    return h.hexdigest()


def checkpoint(e):
    # Until every requested stage succeeds this file reports passed=false.
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")


def main(e):
    from groups import combined
    combined(e,checkpoint=checkpoint)
    core(e)
    from session import check as session_check
    e["combined"]["session"]=session_check()
    e["combined"]["commands"].extend([
        "laser test session_test.lsrk --target=native64 --native-timeout-ms 3600000 --json for the control and each uncached isolated answer seed",
        "laser build session_test.lsrk --target=wasm32 --release --lean -o session_test.wasm --json",
        "node oracle/session.mjs session_test.wasm <test names>"])
    check_pin(e)
    e["core_passed"]=True
    failures=e["combined"]["failed_groups"]
    if failures:
        raise RuntimeError(f"group checks failed {failures}")
    e["passed"]=True


def core(e):
    """Run the standalone core replay and adapters against the joined fixtures."""
    from imports import probe
    e["imports"]=probe()
    if (API.parent/"block/shaping/cache.lsrk").is_file():
        from block_cache import check as check_block_cache
        e["block_cache"]=check_block_cache()
    if "RUST_TREE" not in os.environ:
        raise RuntimeError("set RUST_TREE for the differential and integrated tests")
    e["rust_files_sha256"]=scope()
    e["joined_sources"]=SOURCES
    e["joined_sha256"]=digest(join().encode())
    e["host"]={"platform":platform.platform(),"machine":platform.machine(),
               "rustc":run("rustc","--version",cwd=RUST,capture=True).strip(),
               "node":run("node","--version",capture=True).strip(),
               "jobs":int(os.environ["CARGO_BUILD_JOBS"])}
    stock=suite(RUST,"exact-layout","--","--include-ignored")
    trace=harvest()
    assert trace["passed"]==stock["passed"] and trace["ignored"]==stock["ignored"]==0
    wire=generate()
    from storage.typed import check as typed_check
    run("rustc",*rust(),API/"oracle/storage/tree.rs","-o",OUT/"tree_stock",cwd=RUST)
    stock_keys=run(OUT/"tree_stock",capture=True)
    assert stock_keys==Path("oracle/storage/tree.txt").read_text()
    assert len(stock_keys.splitlines())==e["combined"]["shared"]["stock_tree"]
    run("rustc",*rust(),API/"oracle/storage/calculations.rs","-o",OUT/"calc_stock",cwd=RUST)
    calc=run(OUT/"calc_stock",capture=True)
    assert calc==Path("oracle/storage/calculations.txt").read_text()
    assert len(calc.splitlines())==e["combined"]["shared"]["stock_calculations"]
    e["combined"]["commands"].append("compile oracle/storage/calculations.rs against stock and compare calculations.txt")
    from storage.layout_cli import stock as cli_stock
    frames=cli_stock()
    assert frames==Path("oracle/storage/layout_cli.txt").read_text()
    assert len(frames.splitlines())==e["combined"]["shared"]["stock_cli_frames"]
    e["combined"]["commands"].append("python3 -B oracle/storage/layout_cli.py compared with layout_cli.txt")
    e["typed_pages"]=typed_check()
    assert e["typed_pages"]["sha256"]==e["combined"]["accepted_roots"]["sha256"]
    e["combined"]["commands"].extend([
        "rustc with the stock generator flags against oracle/storage/typed.rs -o typed_stock",
        "compare ./typed_stock stdout with typed.bin and replay the control and each uncached typed page seed in Wasm"])
    from storage.marks import tests as mark_tests
    run("rustc",*rust(),API/"oracle/storage/session.rs","-o",OUT/"session",cwd=RUST)
    run(OUT/"session",OUT)
    from storage.maps import tests as map_tests
    run("rustc",*rust(),API/"oracle/storage/maps.rs","-o",OUT/"map_stock",cwd=RUST)
    maps=OUT/"maps.bin"
    run(OUT/"map_stock",maps, OUT/"maps.in")
    assert maps.read_bytes()==lzma.decompress(Path("oracle/storage/maps.xz").read_bytes())
    map_source,map_count=map_tests(maps.read_bytes())
    from storage.pages import tests as page_tests
    pages=OUT/"pages.bin"
    assert digest(pages.read_bytes())==Path("oracle/storage/pages.sha256").read_text().strip()
    page_source,directory=page_tests(pages.read_bytes())
    marks=OUT/"marks.bin"
    assert marks.read_bytes()==lzma.decompress(Path("oracle/storage/marks.xz").read_bytes())
    mark_source, operations=mark_tests(marks.read_bytes())
    data=wire.read_bytes()
    assert data==lzma.decompress(Path("oracle/vectors.xz").read_bytes()),"Rust vectors changed"
    from peers import check as peer_check
    peer_check(wire,e["combined"])
    source,counts=tests(wire,WIDTH)
    total=sum(counts.values())
    assert len(data)==516*total
    e["rung2"]={
        "commands":[
            "CARGO_PROFILE_RELEASE_LTO=false cargo build --release --offline --locked -p exact-layout --message-format=json "
            "--config 'target.\"cfg(all())\".rustflags=[\"-Cembed-bitcode=yes\"]'",
            "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=<rlib> oracle/check.rs -o make",
            "LA_QUERIES=lookups.txt ./make cases.bin inputs.txt",
            "laser test replay.lsrk --target=native64 --native-timeout-ms 3600000 --json",
            "oracle/mutate.py rebuilds each uncached vector seed with laser build --target=native64 --release --lean --static-lib liblayout.a, then ./read cases.bin",
            "laser test mutant/layout.lsrk --target=native64 --native-timeout-ms 3600000 --json for uncached private seeds",
            "rustc --edition=2024 -Copt-level=3 -Lnative=. -lstatic=layout oracle/read.rs -o read",
            "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=<rlib> oracle/storage/session.rs -o session",
            "rustc with the same flags against oracle/storage/maps.rs -o map_stock","./map_stock maps.bin maps.in","./session .", "./read cases.bin marks.bin pages.bin maps.bin", "node oracle/check.mjs layout.wasm cases.bin marks.bin pages.bin maps.bin",
            "oracle/storage/sanitize.py compiles the forced-check C with clang -O1 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all and runs the same native reader on the entire corpus"],
        "stock":stock,"observed":trace,"vectors":total,"vectors_by_tag":counts,
        "vectors_sha256":digest(data),"marks":operations,"mark_sha256":digest(marks.read_bytes()),
        "maps":map_count,"maps_sha256":digest(maps.read_bytes()),
        "directory":directory, "directory_sha256":digest(pages.read_bytes()),
        "directory_scope":"All tables in both ABI builds and sanitizer. Long Pilot replays are prefixes. No full directory rung 2 claim.",
        "lookup_trace":"Scratch cargo build plus rustc --cfg observed captures resolver queries. Stock lib supplies public results.",
    }
    test=OUT/"replay.lsrk"
    transport=["oracle/probe.lsrk","oracle/storage/marks.lsrk","oracle/storage/pages.lsrk","oracle/storage/maps.lsrk"]
    test.write_text(join(transport+["core/tests.lsrk","oracle/replay.lsrk"])+"\n"+source+"\n"+mark_source+"\n"+page_source+"\n"+map_source)
    report=laser_test(test)
    assert report["ok"] and not report["failed"] and set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print({k:report[k] for k in ("passed","failed","arms","elapsed_ms")})
    e["rung2"]["laser_test"]={k:report[k] for k in ("arms","passed","failed")}
    e["rung2"]["laser_test"]["vector_batches"]=source.count("fn test_la_vectors_")
    e["rung2"]["laser_test"]["private_tests"]=Path("core/tests.lsrk").read_text().count("fn test_")
    batches=mark_source.count("fn test_la_marks_")
    e["rung2"]["laser_test"]["mark_batches"]=batches
    e["rung2"]["laser_test"]["directory_batches"]=directory["three_arm_batches"]
    map_batches=map_source.count("fn test_la_buckets_")
    e["rung2"]["laser_test"]["map_batches"]=map_batches
    assert report["passed"]==map_batches+source.count("fn test_la_vectors_")+batches+directory["three_arm_batches"]+e["rung2"]["laser_test"]["private_tests"]

    from storage.checkpoint import extend, whole_owners
    e["rung2"]["directory_with_continuations"]=extend(pages.read_bytes(),directory)
    e["rung2"]["directory_full"]=whole_owners(pages.read_bytes(),directory)
    e["rung2"]["directory_scope"]="All owners in both ABI builds, sanitizer and the three arms. Count the original prefixes once."
    e["rung2"]["commands"].extend([
        "laser test whole_owner_<index>.lsrk --target=native64 --native-timeout-ms 3600000 --pilot-fuel 200000000 --json",
        "laser build checkpoint.lsrk --target=wasm32 --release --lean --force-all-checks -o checkpoint.wasm --json",
        "node oracle/storage/checkpoint.mjs checkpoint.wasm <stock rows> <images> <width> <index> <pool>",
        "laser test owner_<index>.lsrk --target=native64 --native-timeout-ms 3600000 --json"])
    core=OUT/"core.lsrk"
    probe=OUT/"layout.lsrk"
    core.write_text(join())
    probe.write_text(join(transport))
    os.environ["LA_BINDING"]=str(OUT/"layout.rs")
    e["rung1"]={"commands":[
        "laser verify {core,layout}.lsrk --target={native64,wasm32} --lean --json",
        "laser build layout.lsrk --target=native64 --release --lean --emit-abi . --static-lib liblayout.a --json",
        "laser build layout.lsrk --target=wasm32 --release --lean -o layout.wasm --json",
        "repeat both release builds with --force-all-checks"]}
    import hashes
    e["rung2"]["commands"].extend([
        "rustc against stock exact_layout and the generated native library for oracle/hash.rs, then ./hash hashes.bin",
        "node oracle/hash.mjs layout.wasm hashes.bin"])
    e["rung2"]["cross_target"]={}
    for target in ["native64","wasm32"]:
        e["rung1"][target]={p.stem:verify(p,target) for p in (core,probe)}
        for force in [True,False]:
            extra=["--force-all-checks"] if force else []
            if target=="native64":
                build(probe,target,["--emit-abi",OUT,"--static-lib",OUT/"liblayout.a",*extra])
                if not force:
                    e["rung2"]["hash_stream"]=hashes.native()
                reader(OUT)
                run(OUT/"read",wire,marks,pages,maps)
                if force:
                    from storage.sanitize import replay
                    replay()
                    e["rung2"]["sanitizer"]={"vectors":total,"marks":operations,"pages":directory["operations"],"maps":map_count}
            else:
                build(probe,target,["-o",OUT/"layout.wasm",*extra])
                run("node","oracle/check.mjs",OUT/"layout.wasm",wire,marks,pages,maps)
                hashes.wasm(e["rung2"]["hash_stream"])
                e["rung2"]["hash_stream"]["wasm_forced" if force else "wasm_release"]=True
            e["rung2"]["cross_target"][target+("_forced" if force else "_release")]={"vectors":total,"marks":operations,"pages":directory["operations"],"maps":map_count}
    killed=mutations(wire, e["rung2"].setdefault("sweeps", {}))
    e["rung2"].update(mutations_rejected=len(killed),mutations=killed)
    e["rung1"]["joined"]=build_adapter()
    e["rung1"]["commands"].extend([
        "laser verify joined.lsrk --target={native64,wasm32} --lean --json",
        "laser build joined.lsrk --target=native64 --release --lean --emit-abi . --static-lib libjoined.a --json",
        "laser build joined.lsrk --target=wasm32 --release --lean -o joined.wasm --json"])
    e["rung2"]["joined_host"]=roots.check(*roots.stock())
    e["rung2"]["commands"].extend([
        "rustc with the stock generator flags against oracle/roots.rs -o roots",
        "./roots roots.bin",
        "laser test roots.lsrk --target=native64 --native-timeout-ms 3600000 --json",
        "node oracle/roots.mjs joined.wasm roots.bin",
        "laser test mutant-roots.lsrk --target=native64 --native-timeout-ms 3600000 --json for uncached host seeds"])
    runs=integrated()
    assert runs[0]["passed"]==stock["passed"] and not any(r["ignored"] for r in runs)
    e["rung3"]={
        "commands":[
            "rustc --edition=2024 --crate-type=rlib --crate-name=layout_k -Copt-level=3 joined.rs -Lnative=. -lstatic=joined -o liblayout_k.rlib",
            "clang --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING -ffp-contract=off -std=c11 -O3 -c joined.c -o wasm/layout.o",
            "llvm-ar rcs wasm/libjoined.a wasm/layout.o",
            "repeat binding build for --target wasm32-unknown-unknown with the wasm archive",
            "oracle/adapter/integrate.py sets per-target Cargo rustflags to --extern=layout_k=<rlib>",
            "relink oracle/check.rs against the adapter and compare adapted.bin to cases.bin",
            "relink oracle/roots.rs against the adapter and compare to stock",
            "relink oracle/storage/session.rs against the adapter and compare both output streams to stock",
            "relink oracle/storage/maps.rs against the adapter and compare to stock"],
        "public_generator_matched":True,"storage_generator_matched":True,"maps_generator_matched":True,
        "roots_generator_matched":True,
        "suites":runs,"scope":"Core methods and host length resolution execute in K. Rust carries calculation rows and supplies external callbacks.",
        "row_vector_tags":{f"layout/api/src/{m}.rs":tags for m,tags in CLAIMS.items()}
    }
    from adapter.bypass import check as bypass_check
    e["rung3"]["bypasses"]=bypass_check(OUT/"integrated")
    e["rung3"]["commands"].extend([
        "rustc --edition=2024 oracle/adapter/bypass.rs against stock exact_layout",
        "rustc --edition=2021 --cfg test on a scratch adapter with test projections and an instrumented layout_k binding",
        "rustc --edition=2024 --cfg bypass on the same driver against this adapter",
        "compare the control with stock, then set LA_SKIP_K once per generated binding call"])


if __name__=="__main__":
    evidence=provenance()
    try:
        check_pin(evidence)
        checkpoint(evidence)
        main(evidence)
    finally:
        checkpoint(evidence)
    print("layout/api core passed")
