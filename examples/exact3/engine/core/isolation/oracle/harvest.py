"""Vectors for the isolation group: a probe appended to a scratch copy of the
unmodified sources records what K is told and what Rust decided while the
crate's own tests and the SDUI host's run, one at a time. The copy renames
the wrapped methods and marks where `create_text`'s admission passed;
nothing else changes."""
dependencies = []
native_cases = []
# No test's ledger refuses a save, so core_poison_restore is reached only
# by the edge tests and their seeds.
required = ["core_sub_register", "core_sub_word", "core_sub_state", "core_sub_scope", "core_sub_quota",
            "core_sub_set_quota", "core_sub_unregister", "core_sub_admit", "core_sub_created",
            "core_sub_replace", "core_sub_set_bytes", "core_sub_unchange", "core_sub_removed",
            "core_sub_batches_words", "core_sub_ack", "core_sub_release", "core_sub_uncreate",
            "core_sub_unremove", "core_sub_detach", "core_sub_restore", "core_poison_find",
            "core_poison_quarantined", "core_poison_room", "core_poison_words", "core_poison_begin",
            "core_poison_bless", "core_poison_quarantine", "core_poison_merge",
            "core_poison_entry", "core_poison_saved"]
dependents = []
# exact-core-plan keeps its own map of anchored arena ids and never reaches
# the sub-arena table, so it makes no isolation call. The SDUI host is the
# dependent that registers arenas, admits and removes their slots, releases
# them on acks and keeps the poison table: each of these must run there.
plan_calls = False
required_calls = [("exact-sdui-host", s) for s in [
    "core_sub_register", "core_sub_scope", "core_sub_admit", "core_sub_created", "core_sub_replace",
    "core_sub_set_bytes", "core_sub_removed", "core_sub_ack", "core_sub_release", "core_sub_detach",
    "core_sub_unregister", "core_sub_uncreate", "core_poison_begin", "core_poison_bless",
    "core_poison_quarantine", "core_poison_quarantined", "core_poison_merge"]]
focus_keys = {"arena": ["arenas", "acks", "slots", "arena_edges"], "poison": ["poisons", "poison_edges"]}

FILE_WORDS = 24000
WORDS = 256
RENAMES = ["    pub fn register(\n", "    pub fn update_quota(\n", "    pub fn unregister(&mut self, id: SubArenaId)",
           "    pub fn advance_ack(&mut self, epoch: u64)", "    pub fn begin_widget_attempt(\n",
           "    pub fn bless_widget(&mut self,", "    pub fn quarantine_widget(&mut self,",
           "    pub fn is_quarantined(&self,", "    pub fn set_poison_ledger(&mut self,",
           "    fn detach_slot_at(\n", "    pub fn create_text(&mut self, text: &str)",
           "    fn check_replace_bytes(\n", "    pub fn set_quota(&mut self,", "    pub fn remove(&mut self, id: SlotId)"]


def patch(path, old, new, count=1):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == count, (path, old)
    Path(path).write_text(text.replace(old, new))


def renamed(head):
    import re
    return re.sub(r"fn (\w+)", r"fn \1_original", head, count=1)


def prepare(rust, group, generated, run):
    import os, shutil, subprocess
    from pathlib import Path
    shutil.copytree(rust, "ws", symlinks=True, ignore=shutil.ignore_patterns("target"))
    log = Path("isolation.log").resolve()
    assert len(str(log)) < 300 and '"' not in str(log), log
    src = "ws/engine/core/src/sub_arena.rs"
    for head in RENAMES:
        patch(src, head, renamed(head))
    patch(src, "        self.undo.try_reserve(1)?;\n        let id = self.turn.create_text(text)?;",
          "        k_probe::admitted();\n        self.undo.try_reserve(1)?;\n        let id = self.turn.create_text(text)?;")
    shutil.copyfile(group / "oracle/isolation_probe.rs", "ws/engine/core/src/k_isolation.rs")
    patch("ws/engine/core/src/k_isolation.rs", "\"K_ISOLATION_LOG_PATH\"", "\"%s\"" % log)
    with Path(src).open("a") as f:
        f.write("\n#[path = \"k_isolation.rs\"]\nmod k_probe;\n")
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"] + "/isolation-harvest")
    for args in (["-p", "exact-core", "--", "--test-threads=1", "--skip", "core_builds_with_no_std_sysroot"],
                 ["-p", "exact-sdui-host", "--", "--test-threads=1"]):
        print("cargo test --offline --locked " + " ".join(args) + " (isolation log)")
        p = subprocess.run(["cargo", "test", "--offline", "--locked"] + args, cwd="ws", env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode:
            print(p.stdout[-4000:])
            p.check_returncode()
    vectors(log)


def pack(name, chosen, files):
    """Spread records over the named files, each to the smallest so far, under
    FILE_WORDS words. A file opens with its count."""
    import struct
    from pathlib import Path
    parts = [[] for _ in files]
    for r in chosen:
        min(parts, key=lambda p: sum(map(len, p))).append(r)
    for path, part in zip(files, parts):
        words = [len(part)] + [w for r in part for w in r]
        assert part and len(words) <= FILE_WORDS, (path, len(words))
        Path(path + ".bin").write_bytes(struct.pack("<%dQ" % len(words), *words))
    print(name, "kept", len(chosen), "files", len(files))


def vectors(log):
    import struct
    data = log.read_bytes()
    words = struct.unpack("<%dQ" % (len(data) // 8), data)
    assert len(words) % WORDS == 0
    by = {}
    for i in range(0, len(words), WORDS):
        r = words[i:i + WORDS]
        by.setdefault(r[0], []).append(r)
    for tag in sorted(by):
        print("tag", tag, "records", len(by[tag]), "distinct", len(set(by[tag])))
    distinct = {t: list(dict.fromkeys(rs)) for t, rs in by.items()}

    def keep(rs, cls, each):
        classes = {}
        for r in rs:
            group = classes.setdefault(cls(r), [])
            if len(group) < each:
                group.append(r)
        return [r for g in classes.values() for r in g]

    def at_limit(a, b):
        return (a > b) - (a < b)
    # Arena accounting, as 48 words: by tag, status and how each count meets its bound.
    def acls(r):
        e = r[8:15]
        if r[0] == 4:
            return (4, r[1], r[3], r[4], e[1], at_limit(e[4], e[2]), at_limit(e[6] + r[2], e[3]),
                    min(r[17], 8192) == 8192)
        if r[0] == 5:
            return (5, r[1], r[4], r[5], r[3] > 0xffffffff, at_limit(e[6] - min(r[2], e[6]) + r[3], e[3]))
        if r[0] == 7:
            return (7, r[1], r[3], r[5], e[1], r[2] == 0)
        if r[0] in (2, 6):
            return (r[0], r[1], r[5] if r[0] == 2 else r[4], at_limit(e[4], r[3 if r[0] == 2 else 2]))
        return (r[0], r[1], r[2], r[6] if r[0] == 1 else 0)
    # A removal's replay holds up to 399 batches (oracle/arena_tests.lsrk).
    arenas = keep([r for t in range(1, 8) for r in distinct.get(t, []) if t != 7 or r[18] <= 399], acls, 12)
    pack("arenas", [r[:48] for r in arenas], ["arenas", "arenas_b"])
    acks = keep(distinct.get(8, []), lambda r: (r[2] - r[3], r[3] > 0, r[4], r[8 + 1] > 0), 8)
    pack("acks", acks, ["acks"])
    poisons = keep(distinct.get(9, []), lambda r: (r[1], r[4], r[5], r[6], r[10] == r[11]), 12)
    pack("poisons", [r[:176] for r in poisons], ["poisons", "poisons_b"])
    slots = keep(distinct.get(10, []), lambda r: (r[1] == r[2] + 1, r[3] == 0, min(r[1], 3)), 16)
    pack("slots", [r[:72] for r in slots], ["slots"])
