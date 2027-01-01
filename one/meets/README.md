# Where two changes meet: the programs and what they said

Evidence for [LLP 0068.042](../../llp/0068.042-where-two-changes-meet.research.md). All of it is a trial and nothing that Laser ships uses it. What `cut.py` tries out is [withdrawn](../../llp/0068.042.003-a-question-holds-what-it-reads.rfc.md). It could still say [what to ask first](../../llp/0068.042.004-ask-only-where-they-meet.rfc.md#what-to-ask-first).

## Laser

Run from the top of the repository. CBMC has to be there, as for `stops`.

| | What it does |
|---|---|
| `questions.py PROGRAM.lsr OUT.pickle` | writes down every question that `stops` would ask, and asks none |
| `cut.py` | takes the text of a question and leaves out the fields that nothing in it reads |
| `planted.py [FILE.lsr …] [--cut CUT.py]` | **the tests that count:** asks the 198 wrong promises in `planted/` both ways. Each breaks because of a field that nobody names. 134 of them are by those who attacked the cutter |
| `forms.py [--cut CUT.py]` | the same for C that the compiler doesn't write today: 33 ways to read a field without its name |
| `small.py SEED MANY PROCESSES [--cut CUT.py] [--show]` | writes such functions itself, at random |
| `small2.py SEED SECONDS THREADS [--cut CUT.py] [--show]` | the same with other shapes. An attacker wrote it |
| `pairs.py [--cut CUT.py]` | twelve changes that a function doesn't read. Is its question the same as before? |
| `fits.py PROCESSES QUESTIONS… [--cut CUT.py]` | asks clang if the C of every question still fits together, whole and cut |
| `count.py BASE OURS THEIRS MERGED` | how many questions of the merged program had nobody asked, as they are today and cut? Takes four files from `questions.py`. `--work` also measures the prover's work on them |
| `answers.py QUESTIONS SEED MANY THREADS [--changed]` | asks questions both ways and compares. `--changed` first changes something at random in each |
| `field.py PROGRAM.lsr …` | one unused field more in the most shared record: how many questions are new? |
| `cases.py [NUMBER …]` | the fourteen crossings: builds them, merges them with git, and says who notices |
| `reach.py PROGRAM.lsr OUT.json` | Unison's rule: a hash of each function with all that it reaches |
| `declared.py REPOSITORY.git [--list]` | does all merges of a repository again by declaration, and compares with git and with the author |

The engine that the numbers in [0068.042.002](../../llp/0068.042.002-what-laser-merges-show.research.md) come from is private. What anybody can repeat:

```
python3 -B one/meets/planted.py
python3 -B one/meets/forms.py
python3 -B one/meets/small.py 1 240 8
python3 -B one/meets/small2.py 1 60 4
python3 -B one/meets/pairs.py
python3 -B one/meets/cases.py
python3 -B one/meets/field.py one/market/first/s{1,3,4}.lsr one/market/second/a{1,2}/market.lsr
```

[public.txt](public.txt) has what these and `answers.py` said.

**Six merges of the engine** (`count.py`, 31 December 2026). "New" are questions that neither side nor the base had asked.

| Merge | Questions | New today | New if cut | Characters each |
|---|---:|---:|---:|---:|
| 1 | 3,253 | 2,307 | 200 | 34,061 → 12,717 |
| 2 | 3,128 | 421 | 25 | 30,787 → 12,495 |
| 3 | 3,126 | 2,195 | 291 | 30,804 → 12,500 |
| 4 | 3,003 | 1,049 | 162 | 30,033 → 12,076 |
| 5 | 2,821 | 116 | 51 | 25,664 → 11,438 |
| 6 | 2,561 | 1,683 | 123 | 24,876 → 11,153 |

**This is the third cutter.** Both before it were wrong, and both are kept as controls. After it came a pass in the compiler that reads all C of a question with its types. Two attackers found nine ways around that one. It lies on the branch `research/smaller-questions`, with its tests, its searches and the programs of the attackers. That branch is kept and not published.

- `planted/first_cut.py` cut comparisons as well, and it took a record as a whole only where it knew that it was used as one. On the engine it gave the same answers, and in `planted/` it said *shown* of 20 wrong promises.
- `planted/second_cut.py` was attacked on 31 December 2026. It says *shown* of 14 wrong promises in `forms.py`, and it lost a proof because it put two helpers in the wrong order. The [review](../../llp/reviews/0068.042.003-a-question-holds-what-it-reads.opus.md) and the [RFC](../../llp/0068.042.003-a-question-holds-what-it-reads.rfc.md#the-first-attack) say more.

So a new idea for a cut goes through `planted.py --cut`, `forms.py --cut` and `small.py --cut` first. The tests have to complain about the two controls, or they aren't worth anything.

## Exact

`exact/` holds the programs for [0068.042.000](../../llp/0068.042.000-what-collides-in-exact.research.md), and [results.txt](exact/results.txt) what they said. They need `gh`, Git 2.41 or later and, for `definitions.py` and `inside.py`, the packages `tree-sitter` and its grammars for Rust, Swift, JavaScript, TypeScript and Kotlin. In an empty folder, with `P` as the path to `exact/`:

```
git clone --bare https://github.com/expo/exact exact.git
python3 $P/prs.py prs.jsonl 2026-12-28T08:00:00 2026-12-31T08:00:00 2
python3 -c "import json; [print('+refs/pull/%d/head:refs/pr/%d' % (2 * (json.loads(l)['number'],))) for l in open('prs.jsonl')]" | xargs -n 200 git -C exact.git fetch -q origin
python3 $P/merges.py exact.git merges.jsonl
python3 $P/pieces.py exact.git merges.jsonl hunks.jsonl
for i in 0 1 2; do python3 $P/definitions.py exact.git merges.jsonl defs.jsonl $i/3 & done; wait
for i in 0 1 2; do python3 $P/inside.py exact.git $i/3 & done; wait
```

Then each of `landings`, `kinds`, `bookkeeping`, `union`, `one_per_line`, `inserted`, `definitions_count`, `inside_count`. The raw data is 25 MB and isn't in here. `repairs.py` holds my reading of the 46 commits that repaired `main`, one letter for each item.

## The 50 readers

`probes/topics.py` has the 50 questions, and `probes/reports.jsonl` what DeepSeek V4.1 Flash (`deepseek/deepseek-v4.1-flash-1214`) made of them on 30 December 2026: for each a summary, findings with the words that they rest on, ideas, and what it couldn't find. `found` says if a program found these words again in the text that the reader had fetched. That was so for 2,110 of 2,115.

A quote that is there doesn't make a claim right. Use these reports to find a source, and then read the source.
