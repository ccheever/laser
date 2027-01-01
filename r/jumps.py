"""A `match` over a number, and how what ships goes from one of its arms to the next one without going back to the top of the loop."""
import re

from names import ends_with, leaves
from program import BITS, number
from readings import written


def bare(lines):
    """Does nothing happen in these lines between the start of a loop and what follows it, in what ships?"""
    text = re.sub(r"(?m)^ *#line .*\n", "", "\n".join(lines) + "\n")
    text = re.sub(r"(?ms)^ *#ifndef SHIP\n.*?^ *#endif\n", "", text)
    return bool(re.fullmatch(r"(    (\{|if \(!1\) goto \w+;|HIT\(\d+\);|(if \(.*\) )?JUMP;)\n)*", text))


class Jumps:
    def next_turn(self, s):
        """If a `match` ends a loop, what ships goes from each arm straight to the next one. So all from the top of the loop up to
        here stands at the end of each arm once more, because a processor guesses much better if each arm has a jump of its own.

        An arm may read what its turn has made through a pointer. By the rules of C that is gone after such a jump, but Clang lets
        everything live to the end of a function that has one. Should that change, tests/loops.py gets other answers."""
        loop = next((f for f in reversed(self.path) if f.loop), None)
        if not self.g.jumps or self.waiting or self.d[6:] == ("inline",) or len(s[3]) < 4 and not all(leaves(b) for _, b in s[3]) or not loop or loop.loop[-1][-1] is not s or any(f.own or f.undo for f in self.path[self.path.index(loop):]):
            return None
        lines = loop.top[1] + self.out[loop.top[0]:]
        return lines if len(lines) <= 32 and not any(re.search(r"\w:;", x) for x in lines) and (len(s[3]) >= 4 or bare(lines)) else None

    def by_table(self, first, label, again, step, c, blocks, arm):
        """Whoever goes to this label from an arm of a `match` does by himself what stands there, and goes to the next arm. `arm` gives the one for a number, if the line before says which. Gives how many
        don't know that before."""
        there, out, n = re.compile(rf"(?:#line .*\n)?    goto {label};"), self.out[:first], 0
        var = c.split(" > ")[0]
        for x in self.out[first:]:
            if there.fullmatch(x):
                was = re.fullmatch(rf"(?:#line .*\n)?    {re.escape(var)} = \(\(u\d+\)(\d+)ull\);", out[-1])
                if was and bare(again):                     # anything else might change it, by whatever name
                    out += ["    {", *again, f"    goto {arm(int(was[1]))[2:]}; {'}' * (blocks + 1)}"]
                    continue
                n += 1
                out += ["    {", *again, f'    const void *to = {step}[{c}]; __asm__ volatile("/* {label} {n} */" : "+r"(to)); goto *to; {"}" * (blocks + 1)}']
            else:
                out.append(x)
        self.out[:] = out
        return n

    def ends_two(self, s, first, again, step, c, arm):
        """If the loop that this `match` ends is itself the end of a loop, `break` leads to the top of that one, and from there into the `match` again. In an interpreter that is a call or a return."""
        k = max(i for i, f in enumerate(self.path) if f.loop)
        inner, outer = self.path[k], next((f for f in reversed(self.path[:k]) if f.loop), None)
        if outer and inner.loop[0] == "while" and outer.loop[-1] and outer.loop[-1][-1] is inner.loop:
            outer.last = inner.labels, inner.top[0], first, again, step, c, arm

    def after_two(self):
        """The same, now that all of the outer loop is there. Nothing may stand between the two ends."""
        outer = self.path[-1]
        if not outer.last:
            return
        (go, end), top, first, again, step, c, arm = outer.last
        begin = top - 1                                     # `go:;` stands there
        head, mine = outer.top[1] + self.out[outer.top[0]:begin], lambda lines: set(re.findall(r"\bt\d+[a-zA-Z]*\b", "\n".join(lines)))      # and not `t1_`, which is a field
        if self.out[-1].endswith(f"}} goto {go}; {end}:;") and self.out[begin].endswith(f"{go}:;") and len(head) + len(again) <= 48 and not any(re.search(r"\w:;", x) for x in head) and not mine(head) & mine(self.out[top:]):
            self.by_table(first, end, [*head, *again], step, c, 2, arm)

    def numbers_of(self, item, t, const=None):
        """The first and the last number that a part of an arm takes. `at..<end` may end behind the last number there is. Whoever asks again says with `const` what names mean where the arm stands."""
        if item[0] == "case" and item[3]:
            self.fail(item[1], f"{item[2]} is a number, and there is nothing in it to give a name to")
        x = item[3] if item[0] == "span" else ("name", item[1], item[4]) if item[0] == "case" else item[2]
        again, const = const is not None, const or self.const
        lo = const(x)
        n = const(item[4]) if item[0] == "span" else None
        if lo is None or item[0] == "span" and n is None:
            self.fail(item[1], "this is no number that is known now")
        hi = lo if item[0] != "span" else lo + n - 1 if item[2] == "..+" else n - 1
        if hi < lo:
            self.fail(item[1], "there is no number in this piece")
        if again:
            return lo, hi
        self.value(x, t)                                    # which says what is wrong with it
        if not self.fits(hi, t):
            self.fail(item[1], f"{hi} does not fit {t}")
        return lo, hi

    def as_table(self, arms, t, c, most, first):
        """If each arm only gives a constant back, what ships looks it up. Clang makes a table too, and takes it to pieces again wherever such a function becomes part of another one."""
        if self.waiting or self.owning() or self.torn() or self.undoes() or ends_with(self.d) or not (number(self.gives) or self.gives == "bool" or self.g.flat(self.gives)):
            return
        by, rest = {}, "0"
        only = lambda s: "" if (v := self.result(s[2], s[1])) and self.out else v      # `[1 / x, 2].len` is a constant too, but something happens on the way to it
        for items, body in arms:
            if len(body) != 1 or body[0][0] != "return" or not self.is_constant(v := self.dry(lambda: only(body[0]))):
                return
            for i in items:
                if i[0] == "case" and i[2] == "_":
                    rest = v
                else:
                    lo, hi = self.numbers_of(i, t)
                    by.update(dict.fromkeys(range(lo, min(hi, most) + 1), v))
        x = self.fresh("table")
        self.out[first:] = ["#ifdef SHIP", f"    static const {self.g.c(self.gives)} {x}[] = {{{', '.join(by.get(n, rest) for n in range(most + 1))}}}; return {x}[{c}];", "#else", *self.out[first:], "#endif"]

    def match_word(self, s, t, c):
        _, at, e, arms = s
        mask = self.const(e[4]) if t[0] == "u" and e[0] == "bin" and e[2] == "&" else None
        most = (1 << BITS[t]) - 1 if mask is None else mask  # no value is larger
        to, top, all_ = c, most if t[0] == "u" else (1 << BITS[t] - 1) - 1, most + 1 if t[0] == "u" else 1 << BITS[t]
        if t[0] == "u" and most >= 4096:                    # all behind the last number that an arm has go where `_` goes, so they share a place in the table
            last = max((self.numbers_of(i, t)[1] for items, _ in arms for i in items if i[0] != "case" or i[2] != "_"), default=0)
            most, to = (last + 1, f"{c} > {last}u ? {last + 1}u : {c}") if last < 4095 else (most, c)
        seen, spans, many, rest, again, first = {}, [], 0, "", self.next_turn(s) if most < 4096 and t[0] == "u" else None, len(self.out)
        step = self.fresh("step") if again else ""
        self.put(f"switch ({self.unrelated(t, c)}) {{")
        start, after = dict(self.over), []
        for k, (items, body) in enumerate(arms):
            self.over = dict(start)
            if rest:
                self.fail(items[0][1], "nothing gets here, because `_` takes the rest. So `_` comes last")
            for item in items:
                if item[0] == "case" and item[2] == "_":
                    rest = f"&&{step}_{k}"
                    self.put("default:")
                    continue
                lo, hi = self.numbers_of(item, t)
                twice = lo if lo in seen else next((max(a, lo) for a, b in spans if lo <= b and a <= hi), None)
                if twice is None and hi > lo:
                    twice = min((n for n in seen if lo < n <= hi), default=None)
                if twice is not None:
                    self.fail(item[1], f"{twice} is here twice")
                if mask is not None and lo == hi and lo & ~mask and not self.of_a_law():
                    self.refuse(item[1], f"`{written(e)}` is never {lo}")
                many += max(0, min(hi, top) - lo + 1)
                if hi > lo:
                    spans.append((lo, hi))
                    seen.update(dict.fromkeys(range(lo, min(hi, most) + 1), f"&&{step}_{k}") if again else {})
                else:
                    seen[lo] = f"&&{step}_{k}"
                self.put(" ".join(f"case {self.word_of(n, t)}:" for n in range(lo, hi + 1)) if hi - lo < 256 else f"case {self.word_of(lo, t)} ... {self.word_of(hi, t)}:")     # Clang makes no table of a piece of more than 64
            self.put(f"{step}_{k}:; {{" if again else "{")
            mark = len(self.out)
            self.block(body, empty_at=items[0][1])
            if again and not leaves(body):
                mine = lambda lines: set(re.findall(r"\bt\d+[a-zA-Z]*\b", "\n".join(lines)))      # and not `t1_`, which is a field
                assert not mine(again) & mine(self.out[mark:]), "an arm uses what only the top of the loop has"
                self.out += [*again, f'    const void *to = {step}[{to}]; __asm__ volatile("/* {step}_{k} */" : "+r"(to)); goto *to; }}']
            self.put("} break;")
            after += [] if leaves(body) else [self.over]
        self.over = {k: v for x in after or [start] for k, v in x.items()}
        if not rest and many < all_:
            self.fail(at, f"{t} has more numbers than these, so match needs `_`")
        self.put("}")
        if not again and t[0] == "u" and top < 256 and (spans or len(arms) > 3):
            self.as_table(arms, t, c, top, first)
        if again:
            arm = lambda n: seen.get(n, rest)
            was = self.out[:]
            open_ = self.by_table(first, self.loop(at).labels[0], again, step, to, 1, arm) or not all(leaves(body) for _, body in arms)
            if not open_ and bare(again):
                return                                      # each jump knows its arm, so this is code like any other
            if len(arms) < 4:                               # which are no reason for a table
                self.out[:] = was
                return
            self.out.insert(first, f"    static const void *const {step}[] = {{ {', '.join(arm(n) for n in range(most + 1))} }};")
            # The first time too, or Clang keeps the `switch`, and all that it needs for that. If it knew which arm that is, promised.py would see no table there.
            self.out.insert(first + 1, f'    {{ u32 one = (u32)({to}); __asm__ volatile("/* {step} */" : "+r"(one)); goto *{step}[one]; }}')
            self.ends_two(s, first, again, step, to, arm)
