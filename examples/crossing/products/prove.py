"""Instantiate the original consumer verbatim with a different worker proof."""
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
reference = (here.parent/"composition/Score.lean.in").read_text()


def tree(terms, carry):
    layer = terms.copy()
    if carry:
        for j, name in enumerate("abcd"):
            layer[j] = f"({name} + {layer[j]})"
    while len(layer) > (4 if carry else 1):
        mid = len(layer)//2
        layer = [f"({a} + {b})" for a,b in zip(layer[:mid],layer[mid:])]
    return layer


def packet(n, carry):
    def load(j):
        f = "hi" if j%2 else "lo"
        i = j-j%2
        return f"{f} x{i} x{i+1} * {f} y{i} y{i+1}"

    def names(letter, sep):
        return sep.join(f"{letter}{i}" for i in range(n))

    terms = [f"p{i}" for i in range(n)]
    lhs = tree(terms, carry)
    if carry:
        a,b,c,d = lhs
        lhs = [f"(({a} + {b}) + ({c} + {d}))"]
    inputs = "a b c d " if carry else ""
    initial = "((a+b)+(c+d)) + " if carry else ""
    rhs = " + (".join(terms) + " + r" + ")"*(n-1)
    if carry:
        rhs = initial + "(" + rhs + ")"
    fields = dict(N=str(n), BINDERS=names("v"," "), CONS=names("v","::"),
        WITNESSES="_,"*n, XS=names("x",","), YS=names("y",","),
        PARAMS=inputs+names("p"," "), LHS=lhs[0], RHS=rhs,
        INITIAL="(a b c d : Word) " if carry else "", OUT="u v w z" if carry else "v",
        IN=inputs, SUFFIX=" (x.drop 16) (y.drop 16)" if n==32 else "",
        RESULT="(u,v,w,z)" if carry else "v", TOTAL="(u+v)+(w+z)" if carry else "v",
        TOTALIN=initial, VALUES=",\n          ".join(tree([load(i) for i in range(n)], carry)),
        PRODUCTS=" ".join(f"(product x{i} y{i})" for i in range(n)))
    script = (here/"Packet.lean.in").read_text()
    for key, value in fields.items():
        script = script.replace("@"+key+"@", value)
    return script


def stage(n, slot):
    body = packet(n, False).replace(".site0", f".site{slot}")
    lemma = (here/"wide/Stage.lean.in").read_text()
    half = """rw [List.drop_drop, List.drop_drop] at call
      have mid : i+16 < 2^32 := by omega
      have mx : i+16 ≤ x.length := by omega
      have my : i+16 ≤ y.length := by omega"""
    lemma = lemma.replace("@N@",str(n)).replace("@S@",str(slot))
    lemma = lemma.replace("@HALF@", half if n==32 else "")
    lemma = lemma.replace("@EXTRA@", " mx, my, Nat.mod_eq_of_lt mid," if n==32 else "")
    return f"namespace Stage{slot}\n{body}end Stage{slot}\n{lemma}\n"


def proof(root):
    if (root/"client.lsrk").read_bytes() != (here.parent/"triples/ochre/selected/client.lsrk").read_bytes():
        raise ValueError("client changed")
    common = (here/"Traversal.lean.in").read_text()
    if root.resolve() == here:
        n, carry = 4, True
    elif root.resolve() == here/"wide":
        n, carry = 16, False
    else:
        n, carry = {"carry":(16,True), "double":(32,False), "staged":(32,False)}[root.name]
    if carry:
        worker = packet(n, True) + (here/"Worker.lean.in").read_text().replace("@N@", str(n))
    else:
        segments = stage(n, 0)
        worker = (here/"wide/Worker.lean.in").read_text()
        if root.name=="staged":
            segments += stage(16, 1)
            common = common.replace("invoke_turn1", "invoke_turn2")
            worker = worker.replace("@NEXT@", """obtain ⟨i,sum,other,fit,next⟩ :=
    stage1 fuel x y bound eq enough i sum fit
  have preserves := next.trans preserves""").replace("@ITER@", "other, ")
        worker = segments + worker.replace("@NEXT@", "").replace("@ITER@", "")
    return (reference[:reference.index("def mul")] +
            reference[reference.index("def Valid"):reference.index("theorem worker")] +
            common + worker +
            reference[reference.index("-- The observation"):reference.index("-- At fuel four")] +
            "#print axioms worker\n" + reference[reference.index("#print axioms wiring"):])


if __name__ == "__main__":
    print(proof(Path(sys.argv[1])))
