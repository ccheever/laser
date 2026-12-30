"""By hand what 0068.029.009 would do: each function that changes a word through its address gets a shell that takes and gives it by value. In the generated C, so that it can be measured before anybody touches the compiler."""
import re, sys
src, out = sys.argv[1:3]
C = open(src).read()
WORDS = {"u8": 1, "u16": 2, "u32": 4, "u64": 8, "i32": 4, "i64": 8, "bool": 1}
heads = list(re.finditer(r"^(static (?!INLINE)(?:APART )?)((?:[A-Za-z_]\w*) )(f_\w+)\(([^;{}\n]*)\) \{$", C, re.M))
done = []
def params(text):
    out, deep, now = [], 0, ""
    for ch in text:
        deep += ch in "(<["; deep -= ch in ")>]"
        if ch == "," and not deep: out.append(now.strip()); now = ""
        else: now += ch
    return out + [now.strip()] * bool(now.strip())
for m in reversed(heads):
    static, gives, name, text = m[1], m[2].strip(), m[3], m[4]
    ps = params(text)
    edits = [i for i, p in enumerate(ps) if re.fullmatch(r"(u8|u16|u32|u64|i32|i64|bool)_? \*p_\w+", p) and not p.startswith("const")]
    if not edits or gives not in ("void", *WORDS): continue
    room = 2 - (gives != "void")
    mine = edits[:room]
    if not mine: continue
    names = [re.search(r"(p_\w+)$", p)[1] for p in ps]
    types = [re.sub(r"_? ?\*?p_\w+$", "", p) for p in ps]
    R = f"R_{name}"
    fields = ("u64 r; " if gives != "void" else "") + " ".join(f"u64 v{i};" for i in mine)
    shell_params = ", ".join(f"{types[i]} {names[i]}" if i in mine else p for i, p in enumerate(ps))
    body = f"static __attribute__((always_inline)) inline {gives} b_{name}({text});"
    shell = (f"typedef struct {{ {fields} }} {R};\n{body}\n{static}{R} g_{name}({shell_params}) {{ {R} x; "
             + (f"x.r = (u64)" if gives != "void" else "") + f"b_{name}({', '.join('&' + n if i in mine else n for i, n in enumerate(names))}); "
             + " ".join(f"x.v{i} = {names[i]};" for i in mine) + " return x; }\n"
             + f"static __attribute__((always_inline)) inline {gives} {name}({text}) {{ {R} x = g_{name}({', '.join('*' + n if i in mine else n for i, n in enumerate(names))}); "
             + " ".join(f"*{names[i]} = ({types[i]})x.v{i};" for i in mine) + (f" return ({gives})x.r;" if gives != "void" else "") + " }\n")
    C = C[:m.start()] + shell + f"static __attribute__((always_inline)) inline {gives} b_{name}({text}) {{" + C[m.end():]
    done.append((name, gives, text))
for name, gives, text in done:                              # the heads that were declared before
    C = re.sub(rf"^static (?:APART )?{re.escape(gives)} {name}\([^;{{}}\n]*\);$", lambda m: f"static __attribute__((always_inline)) inline {gives} {name}({text});", C, count=1, flags=re.M)
open(out, "w").write(C)
print(len(done), "functions:", " ".join(x[0] for x in done))
