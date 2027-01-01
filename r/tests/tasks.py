"""Threads and the plain loop: python3 -B tests/tasks.py [SEED] [HOW MANY] [ROUNDS] [--thread | --address]. LLP 0068.030.

Random programs with 2 to 6 tasks and random lines between them. Threads write down in which order everything was done. Then the plain loop has to go in that very order: each step has to be one
that it may do, it has to end where the threads ended, and what is left behind has to be the same."""
import os, random, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
DRIVER = """
#include <stdio.h>
#include <sched.h>
#define play DOOR(play)
#define hash DOOR(hash)
#define end_All DOOR(end_All)
static u32 next_, ends_; static const char *bad_;
static u32 again_task_(u32 can) {
    if (next_ >= ends_) { bad_ = "the threads ended, and the loop could still do something"; return can & -can; }
    u32 step = tasks_log_[next_++];
    if (!(can >> step & 1)) { bad_ = "the threads did what the loop may not do"; return can & -can; }
    return 1u << step;
}
int main(int c, char **v) {
    u32 rounds = atoi(v[1]), most = 0;
    for (u32 k = 0; k < rounds; k++) {
        T_All a = {0}, b = {0};
        tasks_tickets_ = 0, setenv("LASER_HANDS", "8", 1), play(&a, k);
        ends_ = tasks_tickets_, next_ = 0, setenv("LASER_HANDS", "1", 1);
        if (ends_ >= TASKS_LOG) return puts("too many steps for the log"), 1;
        play(&b, k);
        if (!bad_ && next_ != ends_) bad_ = "the loop ended, and the threads did more";
        if (!bad_ && hash(&a) != hash(&b)) bad_ = "something else is left behind";
        if (bad_) return printf("round %u, step %u of %u: %s\\n", k, next_, ends_, bad_), 1;
        most = ends_ > most ? ends_ : most;
        end_All(&a), end_All(&b);
    }
    return printf("%u\\n", most), 0;
}
"""


def program(r):
    n = r.randrange(2, 7)
    lines = [(r.randrange(n), r.randrange(n)) for _ in range(r.randrange(1, min(13, 2 * n + 1)))]
    kinds = [r.choice(["Word", "Text", "Many"]) for _ in lines]
    text = ["use line", "record Word: n: u64", "record Text: n: u64, text: u8[+]", "record Many: n: u64, texts: Text[+]",
            "fn mix(a, b: u64) -> u64: return (a ^ b) *% 0x9e3779b97f4a7c15 ^ a >> 7", "record State:\n\tseen: u64\n\tleft: u32\n\tturns: u32"]
    text += ["fn made_word(n: u64) -> Word: return Word(n:)", "fn made_text(n: u64) -> Text:\n\tvar x = Text(n:)\n\tx.text.add_many(u32(n % 40), u8(n & 255))\n\treturn x",
             "fn made_many(n: u64) -> Many:\n\tvar x = Many(n:)\n\tfor i in 0..<u32(n % 3):\n\t\tvar t = made_text(n +% u64(i))\n\t\tx.texts.add(take(edit t))\n\treturn x",
             "fn read_word(x: Word) -> u64: return x.n", "fn read_text(x: Text) -> u64:\n\tvar h = x.n\n\tfor c in x.text: h = mix(h, u64(c))\n\treturn h",
             "fn read_many(x: Many) -> u64:\n\tvar h = x.n\n\tfor t in x.texts: h = mix(h, read_text(t))\n\treturn h"]
    calls = []
    for k in range(n):
        ins, outs = [j for j, (_, b) in enumerate(lines) if b == k], [j for j, (a, _) in enumerate(lines) if a == k]
        params = ["edit me: State", *(f"edit i{j}: Receiver[{kinds[j]}]" for j in ins), *(f"edit o{j}: Sender[{kinds[j]}]" for j in outs)]
        text.append(f"fn task{k}({', '.join(params)}) -> Turn:\n\tme.turns +%= 1")       # also in a turn that finds nothing
        jobs = []
        send = lambda j, x, by: f"{by}if o{j}.room():\n{by}\tvar m{j} = made_{kinds[j].lower()}({x})\n{by}\to{j}.send(edit m{j}) else: return Turn.Rest\n{by}else: me.seen +%= {j + 3}"       # what doesn't fit is lost, and that shows
        for j in ins:
            careful = [f"o{x}.room()" for x in outs if r.random() < .6]
            some = [x for x in outs if r.random() < .6]
            careful += ["me.left > 0"] if r.random() < .4 else []       # so some of it stays on its way when all is over
            jobs.append(f"\tif {' and '.join([f'i{j}.any_left()', *careful])}:\n\t\tlet x = i{j}.next() else: return Turn.Rest\n\t\tme.seen = mix(me.seen, read_{kinds[j].lower()}(x))\n" +
                        f"\t\tif me.left > 0:\n\t\t\tme.left -= 1\n" + "".join(send(x, f"me.seen +% {x}", "\t\t\t") + "\n" for x in some) + "\t\treturn Turn.Again")
        if outs and (not ins or r.random() < .7):
            j = r.choice(outs)
            jobs.append(f"\tif me.left > 0 and o{j}.room():\n\t\tme.left -= 1\n" + send(j, "me.seen +% u64(me.left)", "\t\t") + "\n\t\treturn Turn.Again")
        r.shuffle(jobs)
        text += jobs + ["\treturn Turn.Rest"]
        calls.append(f"\t\ttask{k}({', '.join([f'edit v.s{k}', *(f'edit v.l{j}.receiver' for j in ins), *(f'edit v.l{j}.sender' for j in outs)])})")
    text.append("record All:\n" + "\n".join([f"\ts{k}: State" for k in range(n)] + [f"\tl{j}: Line[{kinds[j]}]" for j in range(len(lines))]))
    text.append("pub fn play(edit v: All, seed: u32):\n" + "\n".join([f"\tv.s{k}.left = (seed *% {k + 3}) % 50 + 1\n\tv.s{k}.seen = {k + 1}" for k in range(n)] + [f"\tv.l{j}.sender.most = {r.choice([1, 1, 2, 3, 8])}" for j in range(len(lines))]) +
                "\n\tfor _ in 0..<2:\n\t\ttasks:\n" + "\n".join("\t" + c for c in calls) + "\n" + "\n".join(f"\t\tv.s{k}.left +%= 3" for k in range(n)) + "\n\ttasks:\n" + "\n".join(c for c in calls[::-1]))      # and once more with what the first time left in the lines
    whole = "\n".join(["pub fn hash(v: All) -> u64:\n\tvar h: u64 = 1"] + [f"\th = mix(mix(mix(h, v.s{k}.seen), u64(v.s{k}.left)), u64(v.s{k}.turns))" for k in range(n)] +
                      [f"\th = mix(h, u64(v.l{j}.receiver.at) + u64(v.l{j}.way.there) * 77)\n" + "\n".join(f"\tfor x in v.l{j}.{p}: h = mix(h, read_{kinds[j].lower()}(x))" for p in ("sender.sent", "way.held", "receiver.come")) for j in range(len(lines))] + ["\treturn h"])
    return "\n".join([*text, whole]) + "\n"


# Mistakes in tasks.h, and what notices each: a wrong order, a thread that sleeps for ever, or ThreadSanitizer.
PLANTS = {
    "the way is changed without the lock": [("if (!locked) pthread_mutex_lock(&c->lock);", ""), ("if (!locked) pthread_mutex_unlock(&c->lock);", "")],
    "no second look before it sleeps": [("if (tasks_carry_(c, me, 1)) {", "if (0) {")],
    "it arrives before all that came is taken": [("|| !tasks_ask_(c, c->n + 4 * j + 2 * in)) continue;", "|| !in && !tasks_ask_(c, c->n + 4 * j)) continue;")],
    "the end is seen too early": [("if (c->idle == c->n) {", "if (c->idle + 1 >= c->n) {")],
    "nobody wakes the other side": [("if (sleeps) tasks_call_(c, other);", "")],
    "who said Rest goes on": [("awake = !*c->gave[me];", "awake = !*c->gave[me] || tasks_tickets_ % 5 == 0;")],
    "what a line has from before is forgotten": [("c.there[j] = there[j];", "c.there[j] = 0;")],
}


def planted(text, d, plant):
    """The same program with a copy of the threads' part that has this mistake."""
    import shutil
    for h in ("once.h", "adds.h", "tasks.h"):
        shutil.copy(HERE.parent / h, d)
    t = Path(d, "tasks.h").read_text()
    for a, b in PLANTS[plant]:
        assert t.count(a) == 1, f"{plant}: {t.count(a)} times {a}"
        t = t.replace(a, b)
    Path(d, "tasks.h").write_text(t)
    return text.replace(f'#include "{HERE.parent}/once.h"', f'#include "{d}/once.h"')


def one(seed, rounds, flags, plant=None):
    r = random.Random(seed)
    text = program(r)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "x.lsr").write_text(text)
        made = sp.run([sys.executable, "-B", TOOL, "build", "x.lsr", "--cores", "-o", "x.c"], cwd=d, capture_output=True, text=True)
        if made.returncode:
            return f"seed {seed}: {made.stderr}\n{text}"
        text_ = Path(d, "x.c").read_text()
        Path(d, "all.c").write_text((planted(text_, d, plant) if plant else text_) + DRIVER)
        delay = r.choice(["((void)0)", "(tasks_tickets_ % 7 ? (void)0 : (void)sched_yield())", "(tasks_tickets_ * 2654435761u >> 29 ? (void)0 : (void)usleep(3))"])
        done = sp.run(["clang", "-w", "-O1", "-g", *NO_SLP, *flags, "-include", "sched.h", "-include", "unistd.h", "-DTASKS_LOG=(1<<18)", "-DTASKS_NEXT=again_task_", f"-DTASKS_DELAY={delay}", f"-I{HERE.parent}", "-o", "all", "all.c"], cwd=d, capture_output=True, text=True)
        if done.returncode:
            return f"seed {seed}: {done.stderr[:1500]}"
        try:
            got = sp.run(["./all", str(rounds)], cwd=d, capture_output=True, text=True, timeout=8 if plant else 120, env={**os.environ, "TSAN_OPTIONS": "symbolize=0", "ASAN_OPTIONS": "symbolize=0"})
        except sp.TimeoutExpired:
            return f"seed {seed}: it hangs"
        if got.returncode or "WARNING" in got.stderr:
            return f"seed {seed}: ended with {got.returncode}: {(got.stdout + got.stderr)[:900]}"
    return int(got.stdout)


# Found by a hunt: a task that called C waited until what it had sent was on its way, and the other one said `Again` until something came that was sent later. So neither got any further.
WAITS = """use line
extern fn tick()
fn a(edit n: u32, edit work: Sender[u32], edit start: Sender[bool]) -> Turn:
	if n == 4: return Turn.Rest
	tick()
	n += 1
	var x = n
	if n < 4:
		work.send(edit x) else: return Turn.Rest
	else:
		var yes = true
		start.send(edit yes) else: return Turn.Rest
	return Turn.Again
fn b(edit sum: u32, edit on: bool, edit work: Receiver[u32], edit start: Receiver[bool]) -> Turn:
	if not on:
		on = start.next() else: return Turn.Again
	let x = work.next() else: return Turn.Rest
	sum += x
	return Turn.Again
pub fn play() -> u32:
	var work: Line[u32]
	var start: Line[bool]
	var n, sum: u32
	var on = false
	work.sender.most = 8
	start.sender.most = 1
	tasks:
		a(edit n, edit work.sender, edit start.sender)
		b(edit sum, edit on, edit work.receiver, edit start.receiver)
	return sum
"""


def waits():
    with tempfile.TemporaryDirectory() as d:
        Path(d, "x.lsr").write_text(WAITS)
        sp.run([sys.executable, "-B", TOOL, "build", "x.lsr", "--cores", "-o", "x.c"], cwd=d, check=True)
        Path(d, "all.c").write_text(Path(d, "x.c").read_text() + "\n#include <unistd.h>\nvoid tick(void) {}\nint main(void) { alarm(20); for (u32 k = 0; k < 200; k++) if (DOOR(play)() != 6) return 1; return 0; }\n")
        sp.run(["clang", "-w", "-O1", *NO_SLP, f"-I{HERE.parent}", "-o", "all", "all.c"], cwd=d, check=True)
        return sp.run(["./all"], cwd=d).returncode


def main():
    numbers = [int(x) for x in sys.argv[1:] if x.isdigit()]
    seed, many, rounds = [*numbers, *[1, 6, 20][len(numbers):]]
    flags = ["-fsanitize=thread"] if "--thread" in sys.argv else ["-fsanitize=address,undefined"] if "--address" in sys.argv else []
    if "--plant" in sys.argv:                               # each has to be noticed in one of a few programs
        def look(plant):
            for s in range(seed, seed + many):
                for f in ([], ["-fsanitize=thread"]):
                    if isinstance(said := one(s, rounds, f, plant), str):
                        return f"{plant}: noticed. {said.splitlines()[0][:140]}"
            return f"{plant}: NOBODY NOTICED"
        with ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
            said = list(pool.map(look, PLANTS))
        print("\n".join(said))
        return any("NOBODY" in x for x in said)
    with ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
        got = list(pool.map(lambda s: one(s, rounds, flags), range(seed, seed + many)))
    bad = [x for x in got if isinstance(x, str)] + [f"a task that waits in C and one that never rests: {code}" for code in [waits()] if code]
    print("\n".join(bad[:3]) or f"{many} programs, {rounds} runs of each with threads, and the plain loop does the same in the same order. The longest had {max(got)} steps")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
