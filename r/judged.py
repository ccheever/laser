"""For the class Body: a loop with blocks, once the checker has said yes to them."""


class Judged:
    def shown(self, s):
        """A loop with blocks that the checker has said yes to. It is a C function of its own, printed from what was judged."""
        p, c = self.g.shown[self.d[2]]
        name = f"loop_{self.d[2]}"
        self.g.helpers[name] = f"static const int spots_{self.d[2]}[] = {{{', '.join(f'AT_{x}' if self.g.apart else str(x) for x in p.spots or [0])}}};\n{c}"
        t, x, y = self.span(s)
        if t != "u32":
            self.fail(s[1], "a loop with blocks counts with u32")
        lo, hi, r, ret, sets = *(self.fresh() for _ in range(4)), {a[2] for a in p.body if a[0] == "set"}
        self.put(f"{{ u32 {lo} = {x}, {hi} = {y}, {r} = 0; {self.g.c(self.gives) if self.gives else 'bool'} {ret} = 0;")
        given, back = [], []
        for n, (k, ty) in p.outer.items():
            place, own = self.find(n), self.fresh()
            self.put(f"{self.g.c(ty)} {own} = {place.c if place else 0};")      # `let _ = 0` has no name here
            given.append(f"&{own}")
            back += [f"{place.c} = {own};"] if place and k in sets else []
        for n, (_, ty) in p.pieces.items():
            base, size = self.elements(self.find(n), s[1])
            given += [f"(u{p.bits(ty)}_ *){base}", size]
        self.put(f"if ({lo} < {hi}) {r} = {name}({', '.join([lo, f'{hi} - {lo}', *given, f'&{ret}'])});")
        self.put(f"if ({r} > 1) stops(spots_{self.d[2]}[{r} - 2]);")
        if self.gives:                                      # the loop has returned, and lists end as with `return`
            self.put(f"if ({r}) {{")
            self.ends(reversed(self.path))
            self.put(f"{'me->at_ = DONE; ' * self.waiting}return {ret}; }}")
        self.put(" ".join([*back, "}"]))
