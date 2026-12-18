"""Second round. Generate two different loop-carried dependencies from the same client."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def window(persistent):
    n = 16 if persistent else 32
    src = (HERE/"patch.lsrk").read_text()
    args = "w,x,y,z:u64,a,b" if persistent else "a,b,c,d"
    head = src.split("fn acc")[0] if persistent else ""
    emit = [head + f"fn acc({args}:Slice[u32])->" + ("Four:" if persistent else "u64:")]
    params = ("inputs v0.d[0] v0.d[1] v1.d[0] v1.d[1] x0 x2 outputs "
              "w v0.d[0] x v0.d[1] y v1.d[0] z v1.d[1]" if persistent else
              "inputs x0 x2 x4 x6 output x8")
    ops = []
    for i in range(n // 4):
        x, y = 16+i, 16+n//4+i
        if i % 2 == 0:
            off = "" if i % 4 == 0 else ", #32"
            base = 4 * (i // 4)
            ops += [f"ldp q{x}, q{x+1}, [x{base}{off}]", f"ldp q{y}, q{y+1}, [x{base+2}{off}]"]
        d = (2*i) % 8
        op = "umlal" if i >= 4 or (persistent and i == 0) else "umull"
        ops.extend([f"{op} v{d}.2d, v{x}.2s, v{y}.2s",
                    f"{op}2 v{d+1}.2d, v{x}.4s, v{y}.4s"])
    for gap in (4,2) if persistent else (4,2,1):
        ops.extend(f"add v{i}.2d, v{i}.2d, v{i+gap}.2d" for i in range(gap))
    if not persistent:
        ops += ["umov x8, v0.d[0]", "umov x9, v0.d[1]", "add x8, x8, x9"]
    emit += ["  unsafe asm arm64 block inline " + params + " " + " ".join(f'"{op}"' for op in ops),
             "  facets no_gc, fuel", "  certify no_alloc"]
    for i in range(n):
        a,b = "ab" if i < 16 else "cd"
        emit.append(f"  let u{i}=as_u64({a}[{i%16}])")
        emit.append(f"  let v{i}=as_u64({b}[{i%16}])")
        emit.append(f"  let p{i}=u{i}*%v{i}")
    sums = [f"p{i}" for i in range(16)]
    if persistent:
        for i, name in enumerate("wxyz"):
            sums[i] = f"({name}+%p{i})"
    else:
        sums = [f"(p{i}+%p{i+16})" for i in range(16)]
    while len(sums) > (4 if persistent else 1):
        half = len(sums)//2
        sums = [f"({a}+%{b})" for a,b in zip(sums[:half], sums[half:])]
    if persistent:
        fields = ",".join(f"{k}:{v}" for k,v in zip("wxyz",sums))
        emit.append(f"  return Four({fields})")
        rest = src[src.index("pub fn plain"):].replace("a.len-i>=4","a.len-i>=16").replace("i+%4","i+%16")
    else:
        emit.append("  return " + sums[0])
        wide = (HERE/"wide/patch.lsrk").read_text()
        rest = wide[wide.index("pub fn plain"):].replace("a.len-i>=16","a.len-i>=32").replace(
            "i=i+%16","i=i+%32").replace("    sum=sum+%acc(", "    let j=i+%16\n    sum=sum+%acc(").replace(
            "b:b.tail(i))", "b:b.tail(i),c:a.tail(j),d:b.tail(j))")
    return "\n".join(emit) + "\n\n" + rest


def staged():
    extra = (HERE/"wide/patch.lsrk").read_text().split("pub fn plain")[0]
    extra = extra.replace("fn acc(", "fn extra(")
    step = """  while a.len-i>=16:
    invariant i<=a.len
    sum=sum+%extra(a:a.tail(i),b:b.tail(i))
    i=i+%16
"""
    base = window(False).replace("pub fn plain", extra+"pub fn plain")
    return base.replace("  while i<a.len:", step+"  while i<a.len:")


if __name__ == "__main__":
    for slot, source in (("carry", window(True)), ("double", window(False)), ("staged", staged())):
        root = Path(sys.argv[1])/slot
        root.mkdir()
        (root/"client.lsrk").write_bytes((HERE/"client.lsrk").read_bytes())
        (root/"patch.lsrk").write_text(source)
