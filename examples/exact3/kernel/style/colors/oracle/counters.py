from pathlib import Path
def matrix(c):
    source=(c.rust/"kernel/style/src/style/wide/reclaim.rs").read_text()
    start=source.index("    fn tick(&mut self)")
    tick=source[start:source.index("\n    }",start)+6]
    p=c.work/"overflow.rs"
    p.write_text(Path(__file__).with_name("overflow.inc").read_text().replace("// STOCK_TICK",tick))
    output=c.work/"overflow"
    cases={}
    for checked in ("yes","no"):
        for debug in ("yes","no"):
            c.run("rustc","--edition=2021","-O","-C","overflow-checks="+checked,"-C","debug-assertions="+debug,
                  "--extern","laser_style="+str(c.abi/"liblaser_style.rlib"),p,"-o",output,env=dict(KS_OVERFLOW_CHECKS=checked))
            cases[f"overflow={checked} debug={debug}"]=int(c.run(output))
    assert all(cases.values())
    return cases
