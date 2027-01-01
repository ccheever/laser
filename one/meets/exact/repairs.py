"""My reading of the 46 commits that repaired checks on main, 12-24 to 12-31, item by item, from their commit messages.
L limit passed by the sum of additions   T hand-kept list or table that mirrors something else   V recorded value that can be computed
S test, stand-in or seeded fault that quotes or imitates code as it was   X two changes, each right alone   B a build the author did not compile
G guide example or link   O a fault of the product, the machine or the test itself: not from landing"""
import collections
R = """1 c318abeb31d O T O S O L
2 990bda68941 T T G V
3 3703f8b3d5c T T O S T S L
4 34f148f5632 S S O
5 f9ca26b256d S T L S S S T G
6 6934f1f8cae L G S O T T
7 5198586a46f T T T S G L T L
8 add3d8945f5 S T T S L T
9 0d255172d61 O S
10 415c867ceb1 S S S V S L
11 8f7e07e4b74 L S T T V T O L
12 4adc613e341 L L L O S
13 096ed36401a B B L S S O T S S S S S B S T G T O L V
14 35d0aec038f X T T G L
15 5c9f78c4b52 L S O O S O V T
16 4a79a6bdc89 B L S L T T O T T
17 04776e17e3f O T S S
18 a16cbe50f81 L S G S
19 7a71b3ebc3d T V O
20 d74dfadfab4 S V T
21 e19c6ab3195 L X S V O
22 53ccecdbdfc O T G S B S S T T V T L
23 08e529a238c O O V V S S T T B L
24 bac43741127 S S S V V T S S O B T G G L L
25 ef6d1b335f6 B S S S S T L
26 425d028c75d T V T T T T T V
27 d8617dbe41a O T G G
28 d4e55210cac B S S T
29 145ad4cadf9 L G S G
30 233d648951c L S T V V
31 222cb302a3d O L S S S S S L T L
32 87ec392a680 S T V T G V L L
33 1ca4e6381a0 O
34 8236d9333a0 X S T S S S S S V L
35 543dda0219c O
36 d4160b0ec24 O
37 dfa3d68beff O
38 51827d4d70a L S S S
39 ba5bd518775 T O G
40 42e37f2f479 L S V S
41 30ff9e96443 O S O S S S O T
42 05ff22389f7 O
43 7e1f0f4dd90 S S
44 a4f998257ec O
45 f9932334adc O
46 6a0f977474f O S O"""
rows = [l.split()[1:] for l in R.splitlines()]
items = collections.Counter(c for r in rows for c in r[1:])
commits = collections.Counter(c for r in rows for c in set(r[1:]))
n = sum(items.values()); m = n - items['O']
NAMES = dict(L='limit passed by the sum', T='hand-kept list or table', V='recorded value', S='test or stand-in that quotes the old code', X='two changes, each right alone', B='a build the author did not compile', G='guide example or link', O='not from landing')
print(len(rows), 'commits', n, 'items', m, 'of them from landing')
for c, k in items.most_common():
    print(f'{NAMES[c]:45} {k:4} items {100 * k / m if c != "O" else 0:5.1f}%   in {commits[c]:3} commits')
