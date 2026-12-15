"""Each edit must build and return a concrete differing vector, never a trap."""
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from edges import check_edges
from vectors import pairs, packed

D = Path(os.environ["D"])
source = (D / "md.lsrk").read_text()
words, count, _ = (D / "sizes").read_text().split()
# Stable single-site faults, seeded in the named module.
seeds = [
    ("base", "pair", "as_u64(a)<<32", "as_u64(a)<<31"),
    ("base", "caret", "return md_range(a:, b: a)", "return md_range(a:, b: 0)"),
    ("base", "empty", "if kinds==0: return 1", "if kinds==0: return 0"),
    ("entry", "face-index", "var index: u32=0", "var index: u32=1"),
    ("entry", "reply-bytes", "s.len>2048", "s.len>=2048"),
    ("edit", "bad-name", "unknown command or invalid argument", "unknown command"),
    ("edit", "blocked", "command unavailable in a code block", "unavailable"),
    ("edit", "heading-max", "if n>6: return 0", "if n>=6: return 0"),
    ("json", "nesting", "if depth>16:", "if depth>=16:"),
    ("json", "surrogate", "if lo<56320", "if lo<=56320"),
    ("video", "suffix", "webm", "webo"),
    ("base", "utf16", "w.read_u32_le(4*i)>=240", "w.read_u32_le(4*i)>=245"),
    ("block", "heading", "h-base<=6", "h-base<=0"),
    ("inline", "emphasis", "var k=3-width", "var k=3"),
    ("inline", "code-space", "w.read_u32_le(4*x)==32 and w.read_u32_le(4*(y-1))==32", "w.read_u32_le(4*x)==33 and w.read_u32_le(4*(y-1))==32"),
    ("inline", "mail", "mailto:", "mailtu:"),
    ("dest", "title", "d==40: d=41", "d==40: d=42"),
    ("url", "autolink", 'b"*_~"', 'b"~"'),
    ("style", "reveal", "let show=reveal", "let show=not reveal"),
    ("style", "ordinal", "md_val(n: j+1", "md_val(n: j+2"),
    ("style", "plain", r'\xe2\x80\xa2', r'\xe2\x80\xa3'),
    ("segment", "provider", 'b"youtube"', 'b"youtubx"'),
    ("segment", "widget", 'b"widget"', 'b"widgit"'),
    ("segment", "table", "w.read_u32_le(4*(e-1))==124", "w.read_u32_le(4*(e-1))==125"),
    ("atoms", "relative", "priority==2", "priority==4"),
    ("atoms", "prefix", "if ok and f!=0", "if ok and f==0"),
    ("json", "role", 'w.read_u32_le(4*(t+4)), key: b"link"', 'w.read_u32_le(4*(t+4)), key: b"links"'),
    ("pieces", "scale", "f32=0.92", "f32=0.93"),
    ("reply", "limit", "w.read_u32_le(4*MD_NP)>32", "w.read_u32_le(4*MD_NP)>31"),
    ("wire", "quoting", r'b"\\n"', r'b"\\r"'),
    ("selection", "formats", 'b"bold"', 'b"Bold"'),
    ("edit", "command", 'b"bold"', 'b"Bold"'),
    ("edit", "bold", 'w.read_u32_le(4*MD_CMD)==1 or w.read_u32_le(4*MD_CMD)==4', 'w.read_u32_le(4*MD_CMD)==4'),
    ("edit", "italic", 'var c: u32=42', 'var c: u32=95'),
    ("edit", "strike", 'w.read_u32_le(4*MD_CMD)==4: c=126', 'w.read_u32_le(4*MD_CMD)==4: c=42'),
    ("edit", "ticks", 'return m+1', 'return m+2'),
    ("edit", "level", 'md_repeat(c: 35', 'md_repeat(c: 36'),
    ("edit", "bullet", 'b"- "', 'b"+ "'),
    ("edit", "outdent", 'b: base+2', 'b: base+1'),
    ("edit", "link", 'b"]("', 'b"]["'),
    ("edit", "task", 'b"- [ ] "', 'b"- [x] "'),
    ("edit", "toggle", "md_put(c: 120", "md_put(c: 88"),
    ("edit", "indent", 'b"  "', 'b"   "'),
    ("edit", "quote", 'b"> "', 'b">>"'),
    ("edit", "ordered", 'b". "', 'b") "'),
    ("edit", "fence", r'b"\x60\x60\x60\n"', r'b"~~~\n"'),
    ("edit", "figure", 'b"![]("', 'b"![]["'),
    ("edit", "footnote", 'md_lit(s: b"[^"', 'md_lit(s: b"[#"'),
    ("newline", "renumber", "number+=2", "number+=3"),
    ("values", "apply", "md_copy(a: t, b: w.read_u32_le(4*MD_ARGA)", "md_copy(a: t, b: t"),
    ("values", "spoken", "md_copy(a: label, b: w.read_u32_le(4*MD_ARGA)", "md_copy(a: label, b: label"),
    ("values", "styled", 'b"]}"', 'b"] "'),
]

def run(seed):
    module, name, old, new = seed
    part = Path(module + ".lsrk").read_text()
    assert source.count(part) == 1 and part.count(old) == 1, seed
    path = D / ("mut_" + name.replace("-", "_") + ".lsrk")
    path.write_text(source.replace(part, part.replace(old, new)))
    wasm = path.with_suffix(".wasm")
    subprocess.run([os.environ["LASER"], "build", str(path), "--target=wasm32",
                    "--release", "--lean", "-o", str(wasm)],
                   check=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    p = subprocess.run(["node", "oracle/wasm.js", wasm, D/"faults.bin", words, count],
                       capture_output=True, text=True)
    mismatch = re.search(r"Error: status 0 failed case (\d+)", p.stderr)
    if p.returncode and mismatch and 0 < int(mismatch[1]) <= int(count):
        return name + "=" + mismatch[1]
    print(name, p.stdout, p.stderr[-300:], flush=True)
    return None


# For faster first differences, put boundary vectors first, followed by
# every original request in capture order. Verify the unmodified build
# against the same stream before any mutation.
check_edges()
with (D/'faults.bin').open('wb') as f:
    f.write((D/'edges.bin').read_bytes())
    for row, _ in pairs():
        f.write(packed(row))
count=str(int(count)+int((D/'edge-count').read_text()))
subprocess.run(["node","oracle/wasm.js",D/"md.wasm",D/"faults.bin",words,count],check=True)
with ThreadPoolExecutor(max_workers=3) as pool:
    found = list(filter(None, pool.map(run, seeds)))
print(f"refused {len(found)}/{len(seeds)} mutations at 1-based cases", *found)
sys.exit(len(found) != len(seeds))
