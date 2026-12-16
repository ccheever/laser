"""Vectors for the session group: a probe appended to a scratch copy of the
unmodified sources records what K is told and what Rust decided while the
crate's own tests and the engine's library tests run, one at a time. The
copy wraps the turn's gates (computing each verdict as before, then
recording it), the window's queue and seek, and records each seek's plan
inside the original; nothing else changes."""
dependencies = []
native_cases = []
# No test of either crate refuses a turn's completion, so
# core_turn_finish_fault is reached only by the edge tests and its seeds.
required = ["core_turn_admit", "core_turn_effects", "core_turn_retire",
            "core_document_enter", "core_document_optional", "core_window_new", "core_window_word",
            "core_window_queue", "core_window_queue_grow", "core_window_queued", "core_window_take",
            "core_window_difference", "core_window_member", "core_window_member_words",
            "core_window_members_grow", "core_window_plan", "core_window_depart", "core_window_arrive",
            "core_window_settle"]
# The engine runs documents and windows through the session.
dependents = ["exact-core-engine", "exact-core-release"]
required_calls = []
focus_keys = {"turn": ["gates", "turn_edges"], "window": ["queues", "seeks", "seeks_b", "window_edges"]}

# Pilot runs each vector file under a fuel limit: cap the words a file holds.
FILE_WORDS = 24000
WORDS = 160


def patch(path, old, new, count=1):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == count, (path, old)
    Path(path).write_text(text.replace(old, new))


GATE_OLD = """        if self.door.writer {
            return Err(CoreVerdict::Door(DoorVerdict::Busy));
        }
        if self.scratch.document.is_some() {
            return Err(CoreVerdict::Refused(RefusalCause::Fault(
                CoreFault::InvalidPhase,
            )));
        }
        let epoch = self
            .scene
            .reader
            .epoch()
            .checked_add(1)
            .ok_or(CoreVerdict::ResourceExhausted)?;
"""
GATE_NEW = """        let k_gate = (|| -> Result<u64, CoreVerdict> {
""" + "".join("    " + line for line in GATE_OLD.splitlines(True)) + """            Ok(epoch)
        })();
        crate::window::k_probe::gate(self.door.writer, self.scratch.document.is_some(), self.scene.reader.epoch(), &k_gate);
        let epoch = k_gate?;
"""
EFFECTS_OLD = """        if self
            .effects
            .len()
            .checked_add(additional)
            .is_none_or(|n| n > self.limits.committed_effects)
        {"""
EFFECTS_NEW = """        let k_refused = self
            .effects
            .len()
            .checked_add(additional)
            .is_none_or(|n| n > self.limits.committed_effects);
        crate::window::k_probe::effects(self.effects.len(), additional, self.limits.committed_effects, k_refused);
        if k_refused {"""
RETIRE_OLD = "                    if self.scene.visible(id) {\n"
RETIRE_NEW = ("                    let k_visible = self.scene.visible(id);\n"
              "                    crate::window::k_probe::retire(k_visible);\n"
              "                    if k_visible {\n")


def finish(pad, head):
    """The completion's refusal mapping, recorded; `head` is the call the
    mapping follows on the same line (lib.rs) or nothing (stepped.rs)."""
    def lines(*rows):
        return "\n".join(pad + row for row in rows)
    old = lines(head + ".map_err(|error| match error {", "    CoreVerdict::Door(_) => CoreFault::StaleScope,",
                "    _ => CoreFault::ResourceExhausted,", "})?;")
    new = lines(head + ".map_err(|error| {", "    let door = matches!(error, CoreVerdict::Door(_));",
                "    let fault = match error {", "        CoreVerdict::Door(_) => CoreFault::StaleScope,",
                "        _ => CoreFault::ResourceExhausted,", "    };",
                "    crate::window::k_probe::finish(door, fault);", "    fault", "})?;")
    return old, new


def prepare(rust, group, generated, run):
    import os, shutil, subprocess
    from pathlib import Path
    shutil.copytree(rust, "ws", symlinks=True, ignore=shutil.ignore_patterns("target"))
    log = Path("session.log").resolve()
    assert len(str(log)) < 300 and '"' not in str(log), log
    src = "ws/engine/core/src/"
    for name in ("lib.rs", "stepped.rs"):
        patch(src + name, GATE_OLD, GATE_NEW)
        patch(src + name, EFFECTS_OLD, EFFECTS_NEW)
        patch(src + name, RETIRE_OLD, RETIRE_NEW)
    patch(src + "lib.rs", *finish(" " * 12, "self.finish(cap, None)"))
    patch(src + "stepped.rs", *finish(" " * 24, ""))
    patch(src + "document.rs", """        if s.scratch.document.is_some() && output.parent != s.scratch.document {
            return Err(CoreFault::InvalidPhase);
        }""", """        let k_refused = s.scratch.document.is_some() && output.parent != s.scratch.document;
        crate::window::k_probe::enter(s.scratch.document, output.parent, k_refused);
        if k_refused {
            return Err(CoreFault::InvalidPhase);
        }""")
    patch(src + "document.rs", """                Err(CoreFault::DivByZero | CoreFault::OutOfBounds | CoreFault::IntegerOverflow) => {
                    Ok(None)
                }
                Err(fault) => Err(fault),""", """                Err(fault @ (CoreFault::DivByZero | CoreFault::OutOfBounds | CoreFault::IntegerOverflow)) => {
                    crate::window::k_probe::optional(fault, true);
                    Ok(None)
                }
                Err(fault) => {
                    crate::window::k_probe::optional(fault, false);
                    Err(fault)
                }""")
    patch(src + "window.rs", "    pub fn queue_window(\n        &mut self,\n        root: SlotId,",
          "    pub fn queue_window_original(\n        &mut self,\n        root: SlotId,")
    patch(src + "window.rs", "    fn apply(\n", "    fn apply_original(\n")
    patch(src + "window.rs", """            WINDOW_END
        };
""", """            WINDOW_END
        };
        k_probe::plan(first, anchor);
""")
    shutil.copyfile(group / "oracle/session_probe.rs", src + "k_session.rs")
    patch(src + "k_session.rs", "\"K_SESSION_LOG_PATH\"", "\"%s\"" % log)
    with Path(src + "window.rs").open("a") as f:
        f.write("\n#[path = \"k_session.rs\"]\npub(crate) mod k_probe;\n")
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"] + "/session-harvest")
    for args in (["-p", "exact-core", "--", "--test-threads=1", "--skip", "core_builds_with_no_std_sysroot"],
                 ["-p", "exact-core-engine", "--lib", "--", "--test-threads=1"]):
        print("cargo test --offline --locked " + " ".join(args) + " (session log)")
        p = subprocess.run(["cargo", "test", "--offline", "--locked"] + args, cwd="ws", env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode:
            print(p.stdout[-4000:])
            p.check_returncode()
    vectors(log)


def pack(name, chosen, files):
    """Spread records over every named file, each to the smallest so far, and
    keep each file under FILE_WORDS words. A file opens with its count."""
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

    # Gates, effects, retirements, finishes, entries and optional reads:
    # every distinct verdict, up to 16 records each, as 8 words.
    gates = keep([r for t in range(1, 7) for r in distinct.get(t, [])],
                 lambda r: (r[0],) + ((r[1], r[2], r[3] == 0xffffffffffffffff, r[4]) if r[0] == 1 else
                                      (r[4], r[2] == 0, r[1] == 0) if r[0] == 2 else
                                      (r[3], r[1] == 0, r[2] == 0, r[1] == r[2]) if r[0] == 5 else r[1:3]), 16)
    pack("gates", [r[:8] for r in gates], ["gates"])

    # Queues: by kind, status, whether the queue was empty and the range empty
    # or full, as 33 words.
    queues = keep(distinct.get(7, []), lambda r: (r[1], r[2], r[16 + 2 * r[1]] == r[15 + 2 * r[1]],
                                                    r[3] == r[4], r[4] == r[11]), 16)
    pack("queues", [r[:33] for r in queues], ["queues"])

    # Seeks: by kind, status, whether a request was taken and planned, and
    # how the ranges meet, as the whole record trimmed to its members.
    def shape(r):
        ps, pe, ns, ne = r[12], r[13], r[3], r[4]
        return (min(ps, ns) == ps, max(pe, ne) == pe, max(ps, ns) < min(pe, ne), pe == ps, ne == ns)

    def trim(r):
        return r[:32] + r[32:32 + r[9]] + r[96:96 + r[10]]
    seeks = keep(distinct.get(8, []), lambda r: (r[1], r[2], r[5], r[8], r[7] == 0) + shape(r), 12)
    pack("seeks", [trim(r) for r in seeks], ["seeks", "seeks_b"])
