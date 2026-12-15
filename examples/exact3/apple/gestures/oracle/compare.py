from pathlib import Path
import os, subprocess
from native import d
from integrate import isolated

def compare(run):
    args=isolated()
    base=d/'isolated'
    with (base/'gestures.rs').open("a") as f:
        for file in ["oracle/adapt_probe.rs","oracle/probe.rs"]:
            f.write("\n"+Path(file).read_text())
    main=base/"main.rs"
    main.write_text(main.read_text().replace("fn main() {","fn main() { gestures::probe();"))
    run(*args,"-o",base/"adapted",env=dict(os.environ,GESTURE_BINDINGS=str(d/"gestures.rs")))
    output=run(base/"adapted")
    (base/"answers.txt").write_text(output)
    expected=Path("oracle/vectors.txt").read_text()
    assert output==expected, next((x for x in zip(output.splitlines(),expected.splitlines()) if x[0]!=x[1]),'different lengths')
    return len(output.splitlines())

if __name__=="__main__":
    print(compare(lambda *a,**kw:subprocess.check_output(a,text=True,**kw)))
