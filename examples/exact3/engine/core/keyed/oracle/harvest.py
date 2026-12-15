"""Vectors for the keyed group: probes appended to a scratch copy of the
unmodified sources record what K is told and what Rust decided while the
crate's own tests (one at a time) and the plan and region crates' tests
run. The copy renames the wrapped functions and calls one hook at the start
of `apply_keyed`; nothing else changes."""
dependencies = []
native_cases = []
required = ["core_keyed_validate", "core_keyed_deletes", "core_keyed_replace",
            "core_keyed_replace_words"]
# The mount order, intervals and region forest serve the plan and region
# crates; the HTTP matcher is the only caller that applies a move-before.
dependents = ["exact-core-regions", "exact-core-http"]
required_calls = [("exact-core-http", "core_keyed_move_to"), ("exact-core-plan", "core_keyed_schedule"), ("exact-core-plan", "core_keyed_schedule_words"),
                  ("exact-core-plan", "core_keyed_contains"), ("exact-core-plan", "core_keyed_common"),
                  ("exact-core-plan", "core_keyed_topology"), ("exact-core-plan", "core_keyed_topology_words"),
                  ("exact-core-plan", "core_keyed_children"), ("exact-core-plan", "core_keyed_walk"),
                  ("exact-core-plan", "core_keyed_walk_words")]
focus_keys = {"receipt": ["receipts", "receipts_b", "replaces", "replaces_b", "replaces_c", "receipt_edges", "replace_edges"],
              "schedule": ["schedules", "schedules_b", "forests", "forests_b", "forests_c", "schedule_edges", "forest_edges", "walk_edges"]}

# Pilot runs each vector file under a fuel limit: cap the words a file holds.
FILE_WORDS = 24000


def patch(path, old, new, count=1):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == count, old
    Path(path).write_text(text.replace(old, new))


def prepare(rust, group, generated, run):
    import os, shutil, subprocess
    from pathlib import Path
    shutil.copytree(rust, "ws", symlinks=True, ignore=shutil.ignore_patterns("target"))
    log = Path("keyed.log").resolve()
    assert len(str(log)) < 300 and '"' not in str(log), log
    src = "ws/engine/core/src/keyed"
    patch(src + ".rs", "    fn validate(&self, receipt: &KeyedReceipt)", "    fn validate_original(&self, receipt: &KeyedReceipt)")
    patch(src + ".rs", "    pub fn apply_keyed(&mut self, receipt: KeyedReceipt) -> Result<(), CoreFault> {\n",
          "    pub fn apply_keyed(&mut self, receipt: KeyedReceipt) -> Result<(), CoreFault> {\n"
          "        k_probe::seen(&receipt, self.table_work().read().keys_compared);\n")
    patch(src + "/replace.rs", "    pub(super) fn replace_order(\n", "    pub(super) fn replace_order_original(\n")
    shutil.copyfile(group / "oracle/keyed_probe.rs", src + "/k_probe.rs")
    with Path(src + ".rs").open("a") as f:
        f.write("\n#[path = \"keyed/k_probe.rs\"]\nmod k_probe;\n")
    patch(src + "/schedule.rs", "pub fn schedule<I: Copy + Ord>(", "pub fn schedule_original<I: Copy + Ord>(")
    patch(src + "/schedule.rs", "    pub fn common(\n", "    pub fn common_original(\n")
    patch(src + "/schedule.rs", "    pub fn with_uses(\n", "    pub fn with_uses_original(\n")
    patch(src + "/schedule.rs", "    pub fn descendants_with_uses(\n", "    pub fn descendants_with_uses_original(\n")
    patch(src + "/schedule.rs", "        Self::with_uses(span, nodes, regions, &[], &[], &[])",
          "        Self::with_uses_original(span, nodes, regions, &[], &[], &[])")
    shutil.copyfile(group / "oracle/schedule_probe.rs", src + "/k_schedule.rs")
    with Path(src + "/schedule.rs").open("a") as f:
        f.write("\n#[path = \"k_schedule.rs\"]\nmod k_schedule;\npub use k_schedule::schedule;\n")
    for probe in ("/k_probe.rs", "/k_schedule.rs"):
        patch(src + probe, "\"K_KEYED_LOG_PATH\"", "\"%s\"" % log)
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"] + "/keyed-harvest")
    for args in (["-p", "exact-core", "--", "--test-threads=1", "--skip", "core_builds_with_no_std_sysroot"],
                 ["-p", "exact-core-plan", "--test", "hello", "--test", "regions", "--test", "row_slots",
                  "--test", "container_link", "--test", "state", "--", "--test-threads=1"],
                 ["-p", "exact-core-regions", "--lib", "--", "--test-threads=1"]):
        print("cargo test --offline --locked " + " ".join(args) + " (keyed log)")
        p = subprocess.run(["cargo", "test", "--offline", "--locked"] + args, cwd="ws", env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode:
            print(p.stdout[-4000:])
            p.check_returncode()
    vectors(log)


def records(words):
    """Split the log into records by tag."""
    i = 0
    while i < len(words):
        tag = words[i]
        if tag == 1:
            n = 6 + 4 * words[i + 1]
        elif tag == 2:
            n = 8 + 2 * (words[i + 1] + words[i + 2]) + 3 * words[i + 7]
        elif tag == 3:
            n = 8 + 3 * words[i + 1] + words[i + 5]
        elif tag == 4:
            n = 6 + 2 * (words[i + 1] + words[i + 2])
        elif tag == 5:
            n = 11 + 3 * sum(words[i + 1:i + 5]) + words[i + 5] + 3 * words[i + 10]
        elif tag == 6:
            n = 8 + 3 * words[i + 1] + 2 * (words[i + 3] + words[i + 4]) + words[i + 7]
        else:
            raise AssertionError("tag %d at %d" % (tag, i))
        yield tuple(words[i:i + n])
        i += n


def pack(name, chosen, files):
    """Spread records over every named file, each to the smallest so far, and
    keep each file under FILE_WORDS words."""
    import struct
    from pathlib import Path
    parts = [[] for _ in files]
    for r in chosen:
        min(parts, key=lambda p: sum(map(len, p))).append(r)
    for path, part in zip(files, parts):
        words = [w for r in part for w in r]
        assert part and len(words) <= FILE_WORDS, (path, len(words))
        Path(path + ".bin").write_bytes(struct.pack("<%dQ" % len(words), *words))
    print(name, "kept", len(chosen), "files", len(files))


def vectors(log):
    import struct
    data = log.read_bytes()
    words = struct.unpack("<%dQ" % (len(data) // 8), data)
    by = {}
    for r in records(words):
        by.setdefault(r[0], []).append(r)
    for tag in sorted(by):
        print("tag", tag, "records", len(by[tag]), "distinct", len(set(by[tag])))
    distinct = {t: list(dict.fromkeys(rs)) for t, rs in by.items()}

    def keep(rs, cls, each, fits):
        """Up to `each` records per class, smallest first, that fit the
        replay's fixed buffers (keyed/oracle/*_tests.lsrk)."""
        classes = {}
        for r in sorted(rs, key=len):
            if not fits(r):
                continue
            group = classes.setdefault(cls(r), [])
            if len(group) < each:
                group.append(r)
        return [r for g in classes.values() for r in g]

    # Receipts: by base, status, empty or not, and the edit kinds with facts.
    # A record of Rust's refused room for the deletes (AllocationRefused)
    # never reaches K: the adapter asks for the same room first.
    receipts = keep([r for r in distinct.get(1, []) if r[4] != 11], lambda r: (r[3], r[4], min(r[2], 1),
                    tuple(sorted({(r[6 + 4 * k], r[9 + 4 * k]) for k in range(r[1])}))), 24,
                    lambda r: r[1] <= 500)
    pack("receipts", receipts, ["receipts", "receipts_b"])

    # Reconciliations: by whether applied, the sizes' shape and edit kinds.
    def rcls(r):
        n, m, e = r[1], r[2], r[7]
        base = 8 + 2 * (n + m)
        kinds = tuple(sorted({r[base + 3 * k] for k in range(e)}))
        return (r[4], r[6], min(n, 3), min(m, 3), n == m, kinds)
    replaces = keep(distinct.get(2, []), rcls, 80, lambda r: r[1] <= 300 and r[2] <= 300)
    pack("replaces", replaces, ["replaces", "replaces_b", "replaces_c"])

    def sfits(r):
        if r[0] == 3:
            return r[1] <= 300
        return r[1] <= 300 and r[2] <= 600
    schedules = keep(distinct.get(3, []) + distinct.get(4, []),
                     lambda r: (r[0], min(r[1], 9), r[2] != 0, r[6] if r[0] == 3 else r[3] != 0), 12, sfits)
    pack("schedules", schedules, ["schedules", "schedules_b"])

    def ffits(r):
        if r[0] == 5:
            return sum(r[1:5]) <= 400 and r[5] <= 100
        return r[1] <= 600 and r[3] <= 100 and r[4] <= 100 and r[7] <= 600
    forests = keep(distinct.get(5, []) + distinct.get(6, []),
                   lambda r: (r[0], r[9] if r[0] == 5 else r[6], min(r[1], 9)), 12, ffits)
    pack("forests", forests, ["forests", "forests_b", "forests_c"])
