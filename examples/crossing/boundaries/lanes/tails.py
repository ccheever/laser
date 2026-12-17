"""Optional follow-up, using the fixed batch harness's emitted libraries."""
from bench import HERE, study, os, sys, Path, shutil, re, json


def build(w, args):
    t = w/"tails"
    t.mkdir()
    for name in ("carry", "fast", "wide", "scalar", "plain"):
        (t/name).symlink_to(w/name, target_is_directory=True)
    shutil.copyfile(w/"external.o", t/"external.o")
    shutil.copyfile(HERE/"controls.rs", t/"controls.rs")
    shutil.copyfile(HERE/"read.lsrk", t/"read.lsrk")
    prefix = (HERE/"lanes.lsrk").read_text().split("pub fn paired(")[0]
    body = (HERE/"fold.lsrk.in").read_text()
    loop = body.index("    for j")
    odd = body.index("    if n%8")
    total = body.index("    t=t")
    early = body[:loop]+body[odd:total]+body[loop:odd]+body[total:]
    for arm, code in [("folded", body), ("ahead", early)]:
        (t/"lanes.lsrk").write_text(prefix+code)
        (t/(arm+".source")).write_text(prefix+code)
        result = study.command([os.environ["LASER"], "build", "read.lsrk", "--release",
            "--prove-asm", "--asm-only", "lanes.split,lanes.duo,lanes.both",
            "--symbol-prefix", arm+"_", "--value-result", "read.pair,lanes.paired",
            "--value-calls", "--codegen-group", "lanes,read",
            "--require-loop-words", "read.value_pair=lanes.duo",
            "--emit-abi", arm, "--static-lib", arm+"/lib.a", "--json"], t)
        print(arm, json.loads(result)["native"]["loop_words"]["instructions"])
    base = (study.HERE/"driver.rs").read_text()
    driver = (base[:base.index("#[cfg(")] + "type Row = [u64;4];\n" +
              base[base.index("fn truth("):base.index("fn edges(")] +
              base[base.index("fn run("):base.index("fn batch(")] +
              (HERE/"tails.rs").read_text() +
              base[base.index("fn main()"):].replace("edges();", "check_tails();"))
    (t/"driver.rs").write_text(driver)
    arms = ["carry", "ahead", "folded", "fast", "wide", "scalar", "plain"]
    study.link(t, args+["-Clinker="+str(study.HERE/"relink.py")], arms, "order0")
    for arm in arms[:3]:
        obj = (t/arm/"read.value_pair.leaf.txt").read_text()
        def words(listing):
            return re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", listing, re.M)
        expected = [v for _,v in words(obj)]
        assert expected and not re.search(r"\bsp\b", obj)
        addresses = []
        for i in range(4):
            listing = study.command(["llvm-objdump", "--disassemble-symbols=_"+arm+"_value_pair",
                                     "order"+str(i)], t)
            actual = words(listing)
            assert [v for _,v in actual] == expected
            addresses.append(actual[0][0])
        assert len(set(addresses)) > 1
        print(arm, addresses)
    for i in range(4):
        study.command([t/f"order{i}", "check"], t)


def time_cases(w, apps):
    t = w/"tails"
    with (t/"times.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(24):
            for j in range(4):
                i = (trial+j)%4
                rows = study.command([t/f"order{i}", str(trial), *apps], t).splitlines()
                assert len(rows) == 60
                for row in rows:
                    print(i,row,sep=",",file=out)


if __name__ == "__main__":
    assert __debug__
    work = Path(sys.argv[1]).resolve()
    flags, files = study.applications(work, Path(os.environ["IBEX3"]).resolve(), False)
    build(work, flags)
    time_cases(work, files)
