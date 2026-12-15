"""Inject one error per variant in scratch. Only a false K test counts."""
import os
from pathlib import Path
import subprocess
import sys

mutations = {
    "write_vectors": [
        ("end", "if not plan_writer_fits(mark:, width:, limit:):", "if false:", "writer_limits"),
        ("cursor", "if plan_sticky_failed(r): return empty", "if false: return empty", "writer_limits"),
        ("width", "if v>65535", "if v>65536", "writer_refusal"),
        ("word", "v>>(i*8)", "v>>(i*7)", "write_vectors_0"),
        ("signed", "edit dst:, v: as_u32(v)", "edit dst:, v: 0", "write_vectors_0"),
        ("nan", "return plan_writer_u64(edit dst:, v:)", "return plan_writer_u64(edit dst:, v: 0)", "write_vectors_0"),
        ("prefix", "edit dst:, v: s.len", "edit dst:, v: 0", "write_vectors_0"),
        ("raw", "dst.push(b[i])", "dst.push(0)", "write_vectors_0"),
        ("clone", "dst.push(src.at(i))", "dst.push(0)", "write_vectors_0"),
        ("owned", "r.pos=start", "r.pos=0+1", "writer_refusal"),
        ("rollback", "while dst.len>mark:", "while dst.len>mark+1:", "writer_refusal"),
        ("export", "result[i]=dst.at(i)", "result[i]=0", "writer_refusal"),
    ],
    "pool_vectors": [
        ("empty", "if nonempty and n==0", "if n==0", "pool_vectors_0"),
        ("loan", "if not lent: offset-=base", "if lent: offset-=base", "pool_vectors_0"),
        ("publication", "pool.pooled=n", "pool.pooled=0", "pool_vectors_0"),
        ("absent", "len: PLAN_NONE, lent: false", "len: 0, lent: false", "pool_vectors_0"),
        ("next", "return it.back", "return it.front", "pool_vectors_0"),
        ("extend", "pool.count=spans.len", "pool.count=0", "pool_vectors_0"),
        ("push", "pool.count+=1", "pool.count+=0", "pool_vectors_0"),
        ("equality", "if pool.count!=other.count: return false", "if pool.count!=other.count: return true", "pool_vectors_0"),
        ("clone", "pool.count=original.count", "pool.count=0", "pool_vectors_0"),
        ("replace", "if i==id: text.len=s.len", "if i==id: text.len=0", "pool_vectors_0"),
        ("identity", "pool.epoch+=1", "pool.epoch+=0", "pool_vectors_0"),
        ("debug", "if code==10: short=110", "if code==10: short=114", "pool_vectors_0"),
        ("quote_size", "if first>=224: size=2", "if first>224: size=2", "pool_short_quote"),
        ("quote_full", "if not dst.push(plan_text_byte(text:, owned:, data:, i: j)): return false",
         "if not dst.push(plan_text_byte(text:, owned:, data:, i: j)): return true", "pool_short_quote"),
        ("unicode", "hex[(code>>shift)&15]", "hex[0]", "pool_vectors_0"),
        ("retry", "r.pos=start\n\t\t\tr.error=plan_error(tag: PLAN_CAPACITY, x: as_u64(size)", "r.pos=0\n\t\t\tr.error=plan_error(tag: PLAN_CAPACITY, x: as_u64(size)", "pool_publication"),
    ],
    "read": [
        ("entry", "if i==0: return false", "if i==0: return true", "entry_identifier"),
        ("range", "span.len<=limit-span.start", "span.len<limit-span.start", "ranges"),
        ("code", "row:, field:, x: 0", "row: 0, field:, x: 0", "code_error_at"),
        ("endian", "(i*8)", "(i*4)", "reader"),
        ("short", "y: as_u64(available)", "y: 0", "reader"),
        ("peek", "if p>=data.len: return PLAN_NONE", "if p>=data.len: return 0", "reader"),
        ("reserve", "if width==0: width=1", "if width==0: width=2", "reader_counts"),
        ("ceiling", "n<=PLAN_MAX_COUNT", "n<PLAN_MAX_COUNT", "reader_counts"),
        ("left", "n<=remaining", "n<=PLAN_NONE", "reader_counts"),
        ("sticky", "if r.sticky: return empty", "if not r.sticky: return empty", "sticky"),
        ("first", "if not plan_sticky_failed(r): r.error=error", "r.error=error", "sticky"),
        ("surrogate", "lead==237 and b>=160", "lead==237 and b>160", "text_end"),
        ("overlong", "lead<194", "lead<192", "text_end"),
        ("utf8_end", "base_validate(tail.take(len))==as_u64(len)", "base_validate(tail)==as_u64(tail.len)", "text_end"),
    ],
}
group = sys.argv[1]
src = Path(group + ".lsrk").read_text()
failed = []
for name, old, new, test in mutations[group]:
    assert src.count(old) == 1, (name, old)
    path = Path(group + "_" + name + ".lsrk")
    path.write_text(src.replace(old, new))
    check = subprocess.run([os.environ["LASER"], "test", str(path), "--target=native64"],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    path.with_suffix(".log").write_text(check.stdout)
    if not check.returncode or f"FAIL test_plan_{test}:" not in check.stdout:
        failed.append(name)
        print(name, check.stdout)
print(group, len(mutations[group]) - len(failed), "of", len(mutations[group]), "mutations rejected")
if failed:
    sys.exit(1)
