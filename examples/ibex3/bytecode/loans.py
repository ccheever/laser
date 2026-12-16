"""@ref LLP 0047.001#follow-the-validated-field — check both solver
orders and the independent swaps example under one fixed Lean model."""
import re
import subprocess

from sweep import HERE, LASER, assembled, require


def check(unit, lean, accepted=True):
    p = subprocess.run(["lean", "-j2", "--stdin"], cwd=lean, text=True, input=unit,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if accepted:
        require(p.returncode == 0 and p.stdout.strip() ==
                "'checkedLoan' depends on axioms: [propext, Classical.choice, Quot.sound]",
                p.stdout[:800])
    else:
        require(p.returncode != 0 and "error:" in p.stdout and
                ("decide" in p.stdout or "omega" in p.stdout), p.stdout[:800])


def change(unit, old, new):
    require(unit.count(old) == 1, "not a unique edit " + old)
    return unit.replace(old, new)


def word(unit, pc, old, new):
    header, tail = unit.split("def words : List Nat := [")
    code, tail = tail.split("]", 1)
    words = code.split(", ")
    require(words[pc//4] == old, f"wrong word at +{pc}")
    words[pc//4] = new
    return header + "def words : List Nat := [" + ", ".join(words) + "]" + tail


def emit(w, lean, source, graph, request):
    path = w / "field.lsrm"
    path.write_text(graph)
    # A successful projected path is weaker than a visit on a
    # concrete input. Exercise the same two all-zero records as
    # projectedExample, including the actual preheader on a nonempty view.
    cases = w / "field.cases"
    if request.startswith("edges "):
        cases.write_text("[4294967295,4294967295,0,4] [0,0,0,0] [0,0,0,0] [0,0,0,0] "
                         "[0,0,0,0] [0,0,0,0] 1 => 1 [0,0,0,0] [0,0,0,0]\n")
        visits = 2
    else:
        cases.write_text("[0] [0,0] => 1 [0]\n")
        visits = 1
    unit = subprocess.check_output([LASER, "query", "region", source, path, "--strict",
                                    "--replay", cases, "--loan-proof", *request.split()], text=True)
    require(unit.startswith(f"-- replayed calls 1, access visits {visits}\n"), "missing witness")
    words = assembled(w, graph.split("  start:\n", 1)[1])
    require("def words : List Nat := [" + ", ".join(words) + "]" in unit, "disassembly drift")
    bounds = (lean / "LaserCheck/RegionBounds.lean").read_text()
    model = (lean / "LaserCheck/RegionLoan.lean").read_text()
    require(model.replace("import LaserCheck.RegionBounds", bounds) in unit, "prelude drift")
    check(unit, lean)
    return unit


def experiment(w, lean, graph, moved):
    solve = HERE / "carry.lsrk"
    a = emit(w, lean, solve, graph, "edges 580 0 incoming 588")
    b = emit(w, lean, solve, moved, "edges 580 0 incoming 588")
    # Mutate the actual word list after discovery. Also change the
    # operation proposal for SUBS. Decoding agrees, semantics must fail.
    wrong = change(change(b, "0xd1000908", "0xf1000908"),
                   ".cmp, .sub, .hs, .nz]", ".cmp, .subs, .hs, .nz]")
    check(wrong, lean, False)
    check(change(a, ", some 46⟩", ", some 45⟩"), lean, False)  # exempt a different edge
    for pc, old, new in [
        (580, "0x2940314b", "0x29402d4c"),  # reverse pair
        (584, "0x8b0b0c8a", "0x8b0b0c0a"),  # x0 in place of x4
        (584, "0x8b0b0c8a", "0x8b0b088a"),  # scale 4 in place of 8
        (204, "0x37080b4c", "0x37000b4c"),  # test bit zero twice
        (196, "0xb840856c", "0xb840456c"),  # increment by only one slot
    ]:
        check(word(a, pc, old, new), lean, False)

    d = HERE.parents[1] / "direct/holdouts"
    pairs = (d / "swaps.lsrm").read_text()
    for pc, lane in [(52, 0), (56, 1), (60, 0), (64, 1)]:
        unit = emit(w, lean, d / "swaps.lsrk", pairs, f"pairs 40 {lane} a {pc}")
    for old, new in [
        ("0x8b070c09", "0x8b060c09"),  # still in bounds, wrong lane
        ("0xf900010b", "0xf900004b"),  # intervening store via source
        ("0x34000243", "0x35000243"),  # nonempty exit, identical CFG
        ("0x34000243", "0x34000123"),  # jump from +4 to +40
        ("0x34000243", "0x34000143"),  # jump into the use window
        ("0x540001e2", "0x54000062"),  # validation reject continues
    ]:
        check(change(unit, old, new), lean, False)
    # Change both the loop form and six register assignments. The
    # portable interface and the user's field coordinates stay fixed.
    register = {4: 12, 5: 13, 6: 14, 7: 15, 8: 7, 9: 6}

    def rename(m):
        number = int(m[2])
        return m[1] + str(register.get(number, number))

    shifted = re.sub(r"\b([xw])(\d+)\b", rename, pairs)
    shifted = change(shifted, "b.hs invalid\n    subs x13, x13, #1\n    b.ne check",
                     "sub x13, x13, #1\n    b.hs invalid\n    cbnz x13, check")
    emit(w, lean, d / "swaps.lsrk", shifted, "pairs 40 1 a 64")
    print("conditional field obligations 7 accepted, 13 edited instances rejected")
