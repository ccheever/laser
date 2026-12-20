"""Counterexamples and admissible renames, in the proof model only."""
import time

import schedules


def general(code):
    return ["theorem changed : Quad.Linked p := by", *schedules.dispatch("p", code)]


def refute(code, projection, returned):
    # A concrete witness to a false universal law. Even a tactic timeout fails
    # the suite. Use just the failing observable so we can distinguish which.
    pc = schedules.branch_target(55, code[55][1])
    # Require an actual return. Both clobber examples must also return the
    # right answer at all four possible first hits.
    control = []
    for k in (range(4) if returned == 0 else [0]):
        value = 16*k + returned
        control += [
            f"    (Reach.run p (fun _ => 0) {pc} 20 state (bank {k})).map",
            f"      (fun y => (y.pc, y.s.r 0, y.b.log)) = some (0, {value}, []) ∧",
            f"    (Switch.select (bank {k}) " + " ".join(f"(Switch.target state (bank {k}) {q})"
                                                        for q in range(4)) + f").2.2.1 = {16*k} ∧",
        ]
    control[-1] = control[-1].removesuffix(" ∧") + " := by"
    return [
        "def bank (k : Nat) : Wide.Bank := ⟨fun i => Masks.fill (if i == k then 255 else if i == 8 then 42 else 0), [], fun _ _ => false⟩",
        "def state : Route.State := { r := fun i => if i == 1 || i == 2 then 80 else if i == 19 then 7 else 0 }",
        f"theorem returns : Quad.Test p {pc} ∧",
        *control, "  constructor", "  · intro m s b n; rfl", "  · decide +kernel",
        "#print axioms returns",
        f"theorem changed : ¬Switch.Valid p {pc} := by",
        "  intro valid",
        "  have eq := valid (fun _ => 0) state (bank 0) 0",
        f"  have bad := congrArg (Option.map fun x => {projection}) eq",
        "  clear valid eq",
        "  revert bad",
        "  decide +kernel",
    ]


def exercise(meta, candidate, folder, lean):
    def vector(r):
        # SHRN and FMOV must agree.
        return {105: lambda w: w-4+r, 109: lambda w: w+(r-4)*32}

    def scalar(r):
        # Rename the producer, the branch condition and the final MOV.
        return {110: lambda w: w-10+r, 114: lambda w: w-10+r, 79: lambda w: w+((r-10)<<16)}

    result = "x.2.2.1"
    for arm, edits, projection, returned in [
        ("late", {110: lambda w: w+5*32}, result, 32),
        ("rename", scalar(19), "x.2.1.1[1]?", 0),
        ("exact", vector(8), "x.2.1.2[0]?.map (fun v => (v 0).toNat)", 0),
        ("serial", {106: lambda w: w-32}, result, 64),
        ("split", {81: lambda w: w ^ (1 << 24)}, result, 64),
        ("rename", scalar(17), None, None),
        ("exact", vector(23), None, None),
    ]:
        key = arm + "_a"
        code = candidate(key, meta[key]["leaf"])
        for i, change in edits.items():
            pc, word = code[i]
            code[i] = pc, change(word)
        lines = ["import Quad", "set_option maxRecDepth 12000", "set_option maxHeartbeats 2400000",
                 f"def p : ByteLeaf.Text := ⟨{code[0][0]},{code}⟩"]
        lines += refute(code, projection, returned) if projection else general(code)
        path = folder/"Edit.lean"
        path.write_text("\n".join([*lines, "#print axioms changed", ""]))
        start = time.monotonic()
        schedules.audit(lean(path), 2 if projection else 1)
        print(arm, list(edits), "refuted" if projection else "accepted",
              round(time.monotonic()-start, 3), flush=True)
