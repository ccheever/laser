"""For the class Body: a loop with blocks, once the checker has said yes to them."""
import re

from rows import hidden


class Judged:
    def shown(self, s):
        """A loop with blocks that the checker has said yes to. It is a C function of its own, printed from what was judged."""
        p, c = self.g.shown[self.d[2]]
        name = f"loop_{self.d[2]}"
        own = self.barrier(s, "u32")                        # `own 64` leaves it to C to make vectors of those turns, if it may: see rows.py. No other loop here is for that
        c = re.sub(r"(?m)^(?:top\d+: while|plain: for) \(.*\) \{$", r"\g<0> JUMP;", c)
        c = re.sub(r"(for \(u32 j = 0; .*?\) \{)(.*?\n\})", lambda m: f"{m[1]} {own}{m[2] if 'HALVES' in own or own == 'JUMP;' else m[2].replace('whole_(', '(')}", c, flags=re.S)
        self.g.helpers[name] = f"static const int spots_{self.d[2]}[] = {{{', '.join(f'AT${x}' if self.g.apart else str(x) for x in p.spots or [s[1]])}}};\n{c}"
        t, x, y = self.span(s)
        if t != "u32":
            self.fail(s[1], "a loop with blocks counts with u32")
        lo, hi, r, ret, sets = *(self.fresh() for _ in range(4)), {a[2] for a in p.body if a[0] == "set"}
        self.put(f"{{ u32 {lo} = {x}, {hi} = {y}, {r} = 0; {self.g.c(self.gives) if self.gives else 'bool'} {ret} = 0;")
        given, back = [], []
        for n, (k, ty) in p.outer.items():
            place, own = self.find(n), self.fresh()
            self.put(f"{self.g.c(ty)} {own} = {hidden(ty, place.c) if place else 0};")      # `let _ = 0` has no name here
            given.append(f"&{own}")
            back += [f"{place.c} = {own};"] if place and k in sets else []
        for n, (_, ty) in p.pieces.items():
            base, size = self.elements(self.find(n), s[1])
            given += [f"HIDDEN_((u{p.bits(ty)}_ *){base})", size]
        self.put(f"if ({lo} < {hi}) {r} = {name}({', '.join([lo, f'{hi} - {lo}', *given, f'&{ret}'])});")
        self.put(" ".join(back))                            # also before it stops, as JavaScript goes on then
        self.put(f"if ({r} > 1) stops(spots_{self.d[2]}[{r} - 2]);")
        if self.gives:                                      # the loop has returned, and lists end as with `return`
            self.put(f"if ({r}) {{")
            self.ends(reversed(self.path))
            self.put(f"{'me->at_ = DONE; ' * self.waiting}return {ret}; }}")
        self.put("}")
