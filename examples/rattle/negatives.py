"""Extra negative controls, separate from the measured images."""
from build import HERE, LASER, Path, build, once, os, run, subprocess, sys


def reject(w, name, source, diagnostic):
    src = w/(name+".lsrk")
    src.write_text(source)
    p = subprocess.run([LASER,"build",src,"--release","--lean","--emit-abi",w/name,
                        "--static-lib",w/name/"lib.a"], capture_output=True, text=True)
    if not p.returncode or diagnostic not in p.stderr+p.stdout:
        raise ValueError(name, p.stderr)
    print(name, "refused", diagnostic)


def roles(w):
    # @ref LLP 0050.001.000#what-each-extra-tool-earns
    source = (HERE/"roles.lsrk").read_text()
    reject(w, "interchanged", once(source,"defs:,uses:", "defs:uses,uses:defs"), "LSR0105")
    views = source.replace("words: u64","words: Slice[u64]").replace(".words",".words[0]")
    views = views.replace("words:d[0]", "words:d").replace("words:u[0]", "words:u")
    reject(w, "views", views, "LSR1001")
    # A constructor can still receive the wrong role without a type error.
    bad = source.replace("words:d[0]", "words:u[0]").replace("Uses(words:u", "Uses(words:d")
    for name, text, expected in [("correct",source,1),("mislabel",bad,(1<<64)-1)]:
        out = build(w,name,text,"roles",prefix=False)
        c = """
#include "roles.h"
#include <assert.h>
int main(void) {
    uint64_t d=UINT64_MAX, u=1, result=0;
    assert(laser_run((LaserSliceU64){&d,1},(LaserSliceU64){&u,1},&result)==0);
    assert(result==UINT64_C(EXPECTED));
}
"""
        # Both words in the converse order produce all ones.
        (w/"roles.c").write_text(c.replace("EXPECTED",str(expected)))
        run("clang","-O2","-I",out,"roles.c",out/"lib.a","-o","role",cwd=w)
        run(w/"role")


def interruptions(w):
    # @ref LLP 0050.001.005#trial-b--retire-a-request
    src = (HERE.parent/"scroll_owner.lsrk").read_text()
    for name,old,new in [("duplicate","spent: true","spent: false"),
                         ("superseded","if row.ticket!=index+1: return 7","if row.ticket==0: return 7")]:
        out = build(w,name,once(src,old,new),"scroll_owner",["--owner","Store","--lean"],False)
        run("rustc","+1.99.1","--edition=2024","-O","--test","host.rs","-L",".","-l",
            "static="+name,"-o","mutant",cwd=w,env=dict(os.environ,LASER_OWNER_RS=str(out/"scroll_owner.rs")))
        baseline = ("tests::destroy_then_reuse_a_slot_while_the_other_stays_live" if name=="duplicate"
                    else "tests::row_frame_and_queue_are_independent")
        for test in ["tests::interleaved_restarts", baseline]:
            p = subprocess.run([w/"mutant","--exact",test],capture_output=True,text=True)
            if p.returncode != 101 or "assertion" not in p.stdout or "1 failed" not in p.stdout:
                raise ValueError(name, test, p.stdout)
            print(name,"detected",test)


if __name__ == "__main__":
    work = Path(sys.argv[1]).resolve()
    roles(work)
    interruptions(work)
