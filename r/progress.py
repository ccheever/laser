"""Finite loop ranks and checked modular phases. LLP 0068.032.001."""
from program import BITS


def rankings(words):
    """A bounded set of fixed orders on finite words, checked separately across every back edge."""
    ways = ["0"] + [f"{c} {way} {x}" for c, x in words for way in "><"]
    # Both priorities matter when a later cursor resets. Do not OR the candidates: switching orders permits a cycle.
    ways += [f"({c} {one} {x} || ({c} == {x} && {c2} {two} {x2}))"
             for c, x in words[:8] for c2, x2 in words[:8] if c != c2 for one in "><" for two in "><"]
    return ways


class Progress:
    """Proof-only candidates; each fact is checked initially and after a turn."""

    def modular_words(self, s, words):
        moving = list(dict.fromkeys(x for x in words if x[0].startswith("u")))[:6]
        bounds = [x for x in self.bounds(s[2]) if x not in words][:6]
        out = []
        for t, c in moving:
            if not any(x[0] == "set" and x[3] == "+%=" and x[2][0] == "name" and self.find(x[2][2])
                       and self.dry(lambda: self.quietly(x[2]))[1] == c for x in s[-1]):
                continue
            step = self.steps(s[-1], c)
            if not step or not 0 < step[0] < 1 << BITS[t] or step[0] & (step[0] - 1):
                continue
            for u, b in bounds:
                if u == t and b != c:
                    out.append((t, c, b, step[0]))
        return out

    def guesses_and_phases(self, start, s, changed, turn=None):
        tail = self.guesses(start, s, changed, turn)
        if turn or getattr(self.g, "partial", False):
            return tail
        # @ref LLP 0068.032.001#trial — residue facts are obligations, never assumptions by syntax alone.
        for t, c, step in dict.fromkeys((t, c, step) for t, c, _, step in self.modular_words(s, changed)):
            first = self.fresh("phase")
            k, self.tried = self.tried, self.tried + 1
            fact = f"({t})({c} - {first}) % {step}ull == 0"
            self.out[start:start] = [f"{t} {first} = {c};", f"SAY({k}, {fact});"]
            self.put(f"TAKE({k}, {fact});")
            tail.append(f"SAY({k}, {fact});")
        return tail

    def distances(self, s, words):
        out = []
        for t, c, b, _ in self.modular_words(s, words):
            distance = f"({t})({b} - {c})"
            old = self.hold(t, distance)
            out.append(f"{distance} < {old}")
        return out
