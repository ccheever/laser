"""Compare outputs and refusal paths with the reference build script."""
from pathlib import Path
import os
import shutil
import subprocess


def compare_build(d, host, bindings, run):
    work = d/"fonts-test"
    work.mkdir(exist_ok=True)
    (work/"fonts").mkdir(exist_ok=True)
    path = Path("fonts/born2bsportyv2-16.bdf")
    original = (host/path).read_bytes()
    script = d/"stock-build"
    run("rustc","--edition=2021",host/"build.rs","-o",script)
    shutil.copy(bindings,work/"linux.rs")
    shutil.copy("oracle/forge.rs",work)
    run("rustc","--edition=2021",work/"forge.rs","-L",d,"-l","static=lx","-o",d/"forge")
    def execute(exe, mode="ok", fault=None):
        e = dict(os.environ, OUT_DIR=str(work))
        if fault: e["LX_REFUSE"] = fault
        if mode=="env": e.pop("OUT_DIR")
        if mode=="write": e["OUT_DIR"]=str(work/path)
        out = work/"glyphs.rs"
        out.unlink(missing_ok=True)
        proc = subprocess.run([exe],cwd=work,env=e,capture_output=True)
        return proc, out.read_bytes() if out.exists() else None

    line = b"FONT_ASCENT 1\nFONT_DESCENT 1\nBBX 1 1 0 0\n"
    pair = line+b"ENCODING 66\nDWIDTH 4\nBITMAP\n8\nENDCHAR\nENCODING 65\nDWIDTH 3\nBITMAP\n4\nENDCHAR"
    ok, refused = 0, 0
    cases = [
        (original,None), (pair,None), (pair.replace(b"\n",b"\r\n"),None),
        (pair.replace(b"\n8\n",b"\n+8\n"),None),
        (pair.replace(b"4\nENDCHAR",b"0000FFF0\nENDCHAR"),None),
        (b"ENCODING -1\nDWIDTH -2\nENDCHAR\n",None),
        (b"",b"the font has a glyph"),(b"\xff",b"read the BDF font"),
        (b"BITMAP",b"come first"),(b"FONT_ASCENT ?",b"needs a number"),
        (b"BBX 1 2 3",b"needs a number"),
        (pair.replace(b"66",b"65"),b"one unbroken range"),
        (pair.replace(b"66",b"67"),b"one unbroken range"),
        (pair.replace(b"BBX 1",b"BBX 17"),b"wider than"),
        (line+b"BITMAP\nQ",b"hexadecimal"),
        (b"FONT_ASCENT 13\nFONT_DESCENT 5\nBBX 65 -2147483648 -5 -5\nBITMAP\nENDCHAR",b"attempt to subtract with overflow"),
        (b"FONT_ASCENT 1\nBBX 17 2 17 -2\nBITMAP\nFFFFFFFF",b"attempt to shift right with overflow"),
        (b"FONT_ASCENT 1\nBITMAP\n000000000",b"attempt to subtract with overflow"),
        (b"FONT_ASCENT 1\nBITMAP\nfffffffff",b"PosOverflow"),
        (b"FONT_ASCENT 1\nBITMAP\n\n",b"Empty"),
        (b"ENCODING ?",b"needs a number"),
        (b"DWIDTH -",b"needs a number"),
        (b"FONT_DESCENT 2147483648",b"needs a number"),
        (b"FONT_ASCENT 1\nBBX 1 0 0 -2147483646\nBITMAP\n0",b"attempt to add with overflow"),
        (b"FONT_ASCENT 2147483647\nFONT_DESCENT 1\nENDCHAR",b"attempt to add with overflow"),
        (b"ENCODING -1\nENDCHAR\nENDCHAR",b"attempt to add with overflow"),
        (None,b"read the BDF font"),(original,b"OUT_DIR"),(original,b"write the table"),
    ]
    for data, error in cases:
        if data is None: (work/path).unlink(missing_ok=True)
        else: (work/path).write_bytes(data)
        mode = {b"OUT_DIR":"env",b"write the table":"write"}.get(error,"ok")
        rust, expected = execute(script,mode)
        k, actual = execute(d/"forge",mode)
        assert rust.stdout==k.stdout and expected==actual,(ok,refused,k.stderr)
        if error:
            assert rust.returncode and k.returncode and actual is None
            def payload(proc):
                return proc.stderr.split(b"panicked at ",1)[1].split(b"\n",1)[1].split(b"\nnote:",1)[0].split(b"\nstack backtrace:",1)[0].rstrip()
            assert error in payload(rust) and payload(rust)==payload(k),(data[:128] if data else None,rust.stderr,k.stderr)
            refused+=1
        else:
            assert not rust.returncode and not k.returncode and actual
            ok+=1
    names=["lx_build_step","lx_compile_font"]
    for name in names:
        fault, out = execute(d/"forge",fault=name)
        assert fault.returncode and b"ContractViolation" in fault.stderr and out is None
    return dict(outputs=ok,refused=refused,bypass=names)


def whole_fonts(d, host, run):
    # Preserve the stock parser, arithmetic, stable sort, assertions and
    # serializer verbatim. Supply the text and collect the String in RAM.
    stock = (host/"build.rs").read_text()
    body = stock[stock.index("    let (mut ascent"):stock.index("    let directory =")]
    code = Path("oracle/fonts.rs").read_text()
    assert code.count("// STOCK_BODY")==1
    (d/"fonts.rs").write_text(code.replace("// STOCK_BODY",body))
    run("rustc","--edition=2021","-Copt-level=2","-Coverflow-checks=yes",
        d/"fonts.rs","-L",d,"-l","static=lx","-o",d/"fonts")
    return run(d/"fonts")
