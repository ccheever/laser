import re
from pathlib import Path
from adapter.install import workspace


def integrate(rust, d, env, run, info, has_crc):
    from overflow import check as meter_test
    from r9.build import build as entry_test
    tree,n = workspace(rust,d,env)
    info["overflow"]=meter_test(rust,tree,d,run)
    info["entry_controls"]=entry_test(rust,tree,d,d/"harness",Path(env["CARGO_TARGET_DIR"]).resolve(),run,has_crc)
    env.update(EXACT_STORE_DRAIN="j1 64000:3000:10:d")
    for key in ["EXACT_STORE_WRITE_FIXTURE","EXACT_STORE_PARTS_DUMP","EXACT_STORE_BURST_ROWS"]:
        env.pop(key,None)
    args = ["cargo","test","--release","--offline","--locked","-p","exact-store-web","-p","exact-store-web-host"]
    info.update(adapter="A/oracle/adapter", exports=n, targets={}, replayed_files={})
    for name, options, flags in [
        ("ordinary",[],[]), ("observe",["--features","exact-store-web/observe"],[]),
        ("scheduled",[],["--ignored"]),
    ]:
        log = run("rung3",*args,*options,"--","--test-threads=2",*flags,cwd=tree)
        (d/(name+".log")).write_text(log)
        counts = re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored",log)
        assert len(counts)==4 and "FAILED" not in log, log[-1200:]
        rows = {key:dict(passed=int(p),ignored=int(i))
                for key,(p,i) in zip(("store","allocations","web_host","docs"),counts)}
        if name == "ordinary":
            assert all(rows[key]["passed"] for key in ("store","allocations","web_host"))
            ignored = set(re.findall(r"^test (\S+) \.\.\. ignored",log,re.M))
            for path, prefix in [("src/native/crc_tests.rs","native::crc_tests"),
                                 ("src/native/heads_tests.rs","native::heads_tests"),
                                 ("tests/native_parts/layout.rs","native::parts::checks::layout")]:
                key="store/web/"+path
                expected = re.findall(r"#\[test\]\s*fn (\w+)",(rust/key).read_text())
                cases = [prefix+"::"+t for t in expected]
                assert cases and all(f"test {t} ... ok" in log for t in cases),cases
                info["replayed_files"][key]=cases
        elif name == "observe":
            assert "test checks::read_checksum::writing_log_record_spans_uses_the_processor_checksum ... ok" in log
        else:
            assert set(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))==ignored
        info["targets"][name]=rows
        print(name,rows,flush=True)
    info["negative_control"] = {}
    for symbol,test in [
        ("sw_a_stream","native::crc_tests::crc32_forms_agree_at_every_length_and_alignment"),
        ("sw_a_register" if has_crc else "sw_a_stream","checks::read_checksum::portable_crc_matches_the_format_table"),
        ("sw_wide_new","checks::read_checksum::portable_crc_matches_the_format_table"),
        ("sw_a_open_slots","native::heads_tests::two_heads_of_one_generation_are_refused"),
        ("sw_layout_slot_bytes","native::parts::checks::layout::a_slot_holds_136_run_files_with_their_identities"),
    ]:
        log=run("rung3",*args,"--","--exact",test,cwd=tree,fail=True,
                extra={"EXACT_WEB_TEST_SKIP_K":symbol})
        assert f"test {test} ... FAILED" in log, log[-1000:]
        info["negative_control"][symbol]=test
    print("Bypasses rejected",len(info["negative_control"]),flush=True)
