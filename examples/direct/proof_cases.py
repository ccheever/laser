"""Offline positive and negative controls for LLP 0046.019 on Darwin Arm64."""
import copy
import shutil
import subprocess
import tempfile
from pathlib import Path

from prove import LASER, LEAN, model_text, check_axioms, literal, observe, proof, query, require, script

HERE = Path(__file__).resolve().parent


def rejects(reason, fn, *args):
    try:
        fn(*args)
    except ValueError as e:
        require(reason in str(e), f"unexpected refusal: {e}")
    else:
        raise ValueError(f"missing refusal: {reason}")


def suite(file, names):
    packets = [query(HERE / (file + ".lsrk"), name) for name in names.split()]
    report = proof(packets)
    require(report["evidence"] == "model_equivalence" and not report["caller_verified"], file)
    print("proved", file, names)
    return packets


def linked(work, leaves):
    for name in ("bits.lsrk", "main.rs"):
        shutil.copyfile(HERE / name, work / name)
    subprocess.run([LASER, "build", "bits.lsrk", "--release", "--check-asm", "--emit-abi", ".",
                    "--static-lib", "libbits.a", "--json"], cwd=work, check=True, stdout=subprocess.PIPE)
    subprocess.run(["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
                    "-L", ".", "-l", "static=bits", "main.rs", "-o", "run"], cwd=work, check=True)
    exe = work / "run"
    data = exe.read_bytes()
    report = observe(data, leaves, None)
    bad = copy.deepcopy(leaves[0])
    bad["code"][0]["expected_word"] = "0x00000000"
    rejects("missing requested sequence", observe, data, [bad], None)
    rejects("Mach-O", observe, data[:12] + bytes(4) + data[16:], leaves, None)
    subprocess.run([exe, "0"], check=True, stdout=subprocess.PIPE)
    require(data == exe.read_bytes(), "image changed")
    print("checked leaves and Rust", report["sha256"])


def edits(work):
    path = work / "edit.lsrk"
    text = (HERE / "windows.lsrk").read_text()
    loads = '"ldr q3, [x9, #48]" "ldr q0, [x9]"'
    require(loads in text, "missing load pair")
    path.write_text(text.replace(loads, '"ldr q0, [x9]" "ldr q3, [x9, #48]"').replace("x9", "x13"))
    proof([query(path, "high64")])
    path.write_text('fn ident(a:u64) -> u64:\n  unsafe asm arm64 fixed "ret"\n  facets no_gc\n  return a\n')
    proof([query(path, "ident")])
    print("proved reordered loads, new base and identity leaf")
    for file, name, old, new, args in (
            ("windows", "high16", "0x8080808080808080", "0x8080808080808000", [128, 0]),
            ("placement", "difference", "inputs x12 x15", "inputs x15 x12", [1, 2, 1, 0, 0, 0]),
            ("bits", "minimum", "x0, x1, lo", "x0, x1, hs", [1, 2]),
            ("windows", "high64", "v0.16b, v3.16b", "v0.16b, v0.16b", [0] * 7 + [1 << 63])):
        text = (HERE / (file + ".lsrk")).read_text()
        require(old in text, "missing mutation site")
        path.write_text(text.replace(old, new, 1))
        packets = [query(path, name)]
        rejects("Lean did not close", proof, packets)
        require(proof(packets, args)["evidence"] == "model_counterexample", name)
        print("distinguished", name, args)


def negative(p, high):
    # Compare the public conclusion with deliberately weaker predicates.
    model = model_text()
    for old, new in (("agree (portable p) (machine p)", "True"),
                     ("k.map (eval w) = a.map (eval w)", "k.map (eval w) = k.map (eval w)"),
                     ("| _, _ => False", "| _, _ => True")):
        require(old in model, "missing claim")
        src = script(model.replace(old, new, 1), [p])
        out = subprocess.run(["lean", "--stdin"], cwd=LEAN, text=True, input=src,
                             capture_output=True, timeout=60)
        require(out.returncode == 1 and "error:" in out.stdout, f"accepted {new}")
    for bad in [dict(p, reads_nzcv=False), dict(p, writes_nzcv=False), dict(high, register_writes=[])]:
        rejects("unsupported machine computation", proof, [bad])
    rejects("invalid portable computation", proof, [dict(high, read_bytes=32, prefix_elements=32)])
    bad = copy.deepcopy(high)
    bad["code"][2]["expected_word"] = "0x0e003c8a"  # reserved lane width
    rejects("unsupported machine computation", proof, [bad])
    bad = copy.deepcopy(high)
    bad["proof_input"]["nodes"][0] = ["read", 1]
    rejects("invalid portable computation", proof, [bad])
    bad["code"][0]["expected_word"] = "0x00000000"
    rejects("invalid portable computation", proof, [bad])
    rejects("Lean did not close", proof, [bad], [0, 0])
    rejects("K signature", literal, dict(p, proof_input=dict(p["proof_input"], params=["u64"])))
    label = "'Laser.Machine.result0'"
    require(check_axioms(f"{label} does not depend on any axioms", 1) == [[]], "axiom-free")
    rejects("incomplete", check_axioms, "", 1)
    for dep in ("sorryAx", "Lean.ofReduceBool"):
        rejects("disallowed", check_axioms, f"{label} depends on axioms: [{dep}]", 1)
    print("weakened claims, invalid computations, effects, signature and axiom failures refused")


# @ref LLP 0046.026#second-review — test interpreter, ordered updates,
# direct word mutations and counterexamples independently of proof search.
def loop_cases(work):
    src = work / "step.lsrk"
    src.write_text("""record Result:
  first:u64
  second:u64

fn calc(x,inc:u64)->Result:
  unsafe asm arm64 block inputs x0 x1 outputs first x2 second x3 "add x2, x0, x0" "add x3, x2, x1" "add x2, x2, x3" "add x3, x2, x1"
  facets no_gc, fuel
  var a=x
  var b=x
  for i in 0..<2:
    let temp=a+%b
    a=temp
    b=a+%inc
  return Result(first:a,second:b)

@export_abi
pub fn pair(x,inc:u64)->Result:
  facets no_gc, fuel
  return calc(x:,inc:)

pub fn test_order()->bool:
  let p=pair(x:3,inc:1)
  return p.first==13 and p.second==14
""")
    subprocess.run([LASER, "test", src], check=True)
    trial = query(src, "calc")
    for flag in ("--portable-blocks", "--prove-asm"):
        d = work / flag[2:]
        subprocess.run([LASER, "build", src, "--release", flag, "--emit-abi", d,
                        "--static-lib", d/"libstep.a", "--json"], check=True, stdout=subprocess.PIPE)
        (d/"run.rs").write_text("""#![allow(dead_code)]
mod step;
fn main() {
    for v in 0..=65535 {
        let p=step::pair(v,1).unwrap();
        assert_eq!((p.first,p.second),(4*v+1,4*v+2));
    }
}""")
        subprocess.run(["rustc", "--edition=2024", "-O", "run.rs", "-L", ".", "-l", "static=step"],
                       cwd=d, check=True)
        subprocess.run([d/"run"], check=True)
    live = (HERE.parent/"ibex3/bytecode/live.lsrk").read_text()
    src.write_text(live)
    full = query(src, "count")
    shuffled = live.replace("    t=(((t+%(a&1))+%(b&1))+%(c&1))+%(d&1)",
                            "    let part=(d&1)+%(b&1)\n    t=(part+%t)+%((a&1)+%(c&1))")
    require(live != shuffled, "review reassociation")
    src.write_text(shuffled)
    proof([query(src, "count")])
    population = query(HERE/"bits.lsrk", "population")
    reverse = query(HERE/"bits.lsrk", "reverse")
    rejects("invalid register write", literal, dict(reverse, register_writes=[""]))
    program = model_text() + """
namespace Laser.Machine
def answers (side : Program → Option (List Value)) (p : Program) (ws : List Word) :=
  (side p).map (List.map (eval (fun i => ws[i]?.getD 0)))
"""
    checks = []

    def add(expr):
        i = len(checks)
        checks.append(f"theorem result{i} : {expr} := by decide +kernel\n#print axioms result{i}\n")

    def changed(p, index, word):
        q = copy.deepcopy(p)
        q["code"][index]["expected_word"] = word
        return q

    def diff(p, ws):
        add(f"disagrees {literal(p)} {ws} = true")

    for side in ("portable", "machine"):
        add(f"answers {side} {literal(trial)} [3,1] = some [13,14]")
    for p, i, w in [(full, -1, "0x0e063c0a"), (full, -2, "0x4e303800"),
                    (full, -3, "0x0e218400"), (full, -4, "0x0e205821"),
                    (reverse, 0, "0x5ac00800"), (reverse, 0, "0xdac00800")]:
        add(f"(machine {literal(changed(p, i, w))}).isNone = true")

    for bad in ([1, 2, 3, 4, 99], [99, 18, 19, 20, 16]):
        q = copy.deepcopy(full)
        q["proof_input"]["nodes"][5][-1] = bad
        add(f"(portable {literal(q)}).isNone = true")
    q = copy.deepcopy(full)
    q["proof_input"]["nodes"][5][3][0] = ["right",5,1]  # self reference
    add(f"(portable {literal(q)}).isNone = true")
    add(f"(portable {{ ({literal(reverse)} : Program) with body := List.replicate 257 (.lit 0) }}).isNone = true")
    for k, expected in ((252, "false"), (253, "true")):
        add(f"(portable {{ ({literal(reverse)} : Program) with results := [1], "
            f"body := [.arg 0, .loop 1 [0] ⟨List.replicate {k} (.lit 0),[0]⟩] }}).isNone = {expected}")
    q = copy.deepcopy(population)
    q["proof_input"]["nodes"][3][1] = 63
    diff(q, [1 << 63, 0])
    q = copy.deepcopy(reverse)
    q["proof_input"]["nodes"][2][3][1] = ["lit",254]
    diff(q, [1])
    diff(changed(full, -3, "0x4e208400"), [0,0,1,0])  # duplicate one half
    all_bits = [(1 << 64)-1]*4
    low = changed(full,-1,"0x0e013c0a")
    diff(changed(low,-2,"0x4e31b800"), all_bits)       # byte reduction wraps
    diff(low, all_bits)                                # byte transfer truncates
    for p, value in [(full, 256), (low, 0), (changed(full, -1, "0x0e033c0a"), 1)]:
        add(f"answers machine {literal(p)} {all_bits} = some [{value}]")
    data = [0x8080808080808080]*2
    q = copy.deepcopy(population)
    q["code"][1:4] = [{"expected_word":w} for w in ("0x6e3038e5","0x0e023ca0")]
    q["register_writes"].remove("v6")
    add(f"answers machine {literal(q)} {data} = some [2048]")
    # Extract halfword zero from a fully defined vector, with byte order visible.
    half = copy.deepcopy(full)
    half["code"] = half["code"][:2] + [half["code"][-1]]
    add(f"answers machine {literal(half)} [305419896,0,0,0] = some [22136]")
    q = changed(population,2,"0x6e30a8c5")              # max after CNT
    add(f"answers machine {literal(q)} {data} = some [1]")
    # @ref LLP 0046.029#revision — exercise the decoder before checking
    # final masks, so an unrelated clobber error cannot reject a bad opcode.
    for bits in (0x6d400520, 0xad000520, 0xac400520, 0xadc00520, 0xacc00520,
                 0xad7f8520, 0xad418520, 0xad400120, 0xad402120, 0xad400528,
                 0x29400520, 0x69400520, 0x2d400520, 0xa9000520, 0xa8400520,
                 0xa9c00520, 0xa8c00520, 0xa97f8520, 0xa9408520, 0xa9440520,
                 0xa9400120, 0xa9404120, 0xa9400530, 0xa9400500):
        add(f"(step {{base := fun i => if i == 9 then some (0,0,4) else none}} {bits}).isNone = true")
    for bits, mask in [(0xad400520,3), (0xad410520,12), (0xa9430520,8)]:
        add(f"((step {{base := fun i => if i == 9 then some (0,0,4) else none}} {bits}).map File.loads) = some {mask}")
    for bits in (0xa9400529, 0xa9402521):  # first or second destination is x9
        add(f"((step {{base := fun i => if i == 9 then some (0,0,4) else none}} {bits}).bind (fun s => step s 0xa9410520)).isNone = true")
        add(f"((step {{base := fun i => if i == 9 then some (0,0,4) else none}} {bits}).map (fun s => s.base 9)) = some none")
    add("(step {base := fun i => if i == 9 then some (0,0,4) else none, loads := 2} 0xad400520).isNone = true")
    src.write_text((HERE.parent/"ibex3/bytecode/words.lsrk").read_text())
    pair = query(src, "count")
    joined = query(src, "joined")
    proof([pair, joined])
    rejects("view unit", literal, dict(pair, element_bytes=1))
    rejects("K signature", literal, dict(pair, element_bytes=1, prefix_elements=32))
    for p, u in [(pair,1),(full,8),(pair,0),(joined,4)]:
        add(f"(portable {{ ({literal(p)} : Program) with layout := [({u},{p['read_bytes']})] }}).isNone = true")
    for p, answer in [(pair,6),(joined,15)]:
        for side in ("machine", "portable"):
            add(f"answers {side} {literal(p)} [3,5,8,2] = some [{answer}]")
    # @ref LLP 0046.031#revision — neither byte totals nor load counts
    # distinguish a pointer whose sibling's extent was accidentally used.
    transfer = query(HERE.parent/"ibex3/bytecode/transfer.lsrk", "transfer")
    proof([transfer])
    q = copy.deepcopy(transfer)
    q["views"][1]["register"] = "x8"
    rejects("view register", literal, q)
    q = copy.deepcopy(transfer)
    q["proof_input"]["nodes"][4][1] = 0
    add(f"(portable {literal(q)}).isNone = true")
    q = changed(transfer, 1, "0xad400d02")  # x8 twice
    add(f"(machine {literal(q)}).isNone = true")
    q = changed(transfer, 0, "0xad408500")  # valid offset for a larger view
    add(f"(machine {literal(q)}).isNone = true")
    bad_lane = changed(transfer, 17, "0x4e083ce7")
    witness = [0]*15 + [1 << 63]
    diff(bad_lane, witness)
    # Preserve offsets and the total footprint. Exchange the normal and
    # definition pointers or reverse the two BIC operands in the first half.
    swapped = changed(changed(transfer, 0, "0xad400520"), 1, "0xad400d02")
    diff(swapped, [1]+[0]*15)
    diff(changed(transfer, 4, "0x4e601c40"), [1]+[0]*15)
    add(f"disagrees {literal(bad_lane)} {witness[:-1]} = false")
    add(f"disagrees {literal(bad_lane)} {witness+[0]} = false")
    for index, bits in [(4,"0x4e221c00"), (10,"0x4e003c00"), (11,"0x4e1c3c01"),
                        (4,"0x4e228400")]:  # modular sum cannot use a word projection
        add(f"(machine {literal(changed(transfer,index,bits))}).isNone = true")
    # @ref LLP 0046.036#revision — distinguish OR and both BIC operand
    # orders, including the top bit in the last word of each half.
    step = query(HERE.parent/"ibex3/bytecode/walk.lsrk", "changed")
    proof([step])
    for pos in range(4):
        old = [0]*12
        old[pos+8] = 1 << 63
        same = old.copy()
        same[pos] = 1 << 63
        half = pos//2
        op = int(step["code"][5+half]["expected_word"],16)
        require(op == (0x6e211ca5 if half else 0x6e201c84), "review difference order")
        diff(changed(step,5+half,hex(op ^ 0x20800000)), same)  # OR
        diff(changed(step,5+half,hex(op ^ 0x20400000)), same[:8]+[0]*4)  # old BIC new
        diff(changed(step,5+half,hex(0x4e601c00 | ((half+4)<<16) | (half<<5) | (half+4))), old)
    for idx, word in [(5,"0x2e201c84"), (5,"0x6e201c88"), (5,"0x6e281c84"),
                      (5,"0x6e201d04"), (3,"0x4e228400"), (3,"0x6e30a800")]:
        add(f"(machine {literal(changed(step,idx,word))}).isNone = true")
    # Counted bytes are fully defined but have no D projection. Change
    # only a temporary source of EOR, which can never be returned directly.
    for eor in (0x6e201c84,0x6e241c04):
        q = changed(step,5,hex(eor))
        q["code"].insert(5,{"expected_word":"0x4e205884"})  # CNT v4.16b, v4.16b
        add(f"(machine {literal(q)}).isNone = true")
        q["code"][5]["expected_word"]="0x4ea41c84"  # ORR identity
        add(f"(machine {literal(q)}).isSome = true")
    # A kernel-checked implication from the actual decoded result in
    # declaration order, independent of the portable equivalence proof.
    i = len(checks)
    checks.append(f"""def delta (w : Nat → Word) : List Word :=
  ((machine {literal(step)}).getD []).map (eval w)
theorem result{i} (w : Nat → Word) :
    let r := delta w
    (r.getD 4 0 ||| r.getD 5 0 = 0#64) ↔
      w 8 = r.getD 0 0 ∧ w 9 = r.getD 1 0 ∧ w 10 = r.getD 2 0 ∧ w 11 = r.getD 3 0 := by
  let r := delta w
  change (((w 8 ^^^ r.getD 0 0) ||| (w 10 ^^^ r.getD 2 0)) |||
           ((w 9 ^^^ r.getD 1 0) ||| (w 11 ^^^ r.getD 3 0)) = 0#64) ↔ _
  simp only [BitVec.or_eq_zero_iff, BitVec.xor_eq_zero_iff]
  exact ⟨fun h => ⟨h.1.1,h.2.1,h.1.2,h.2.2⟩, fun h => ⟨⟨h.1,h.2.2.1⟩,h.2.1,h.2.2.2⟩⟩
#print axioms result{i}
""")
    # @ref LLP 0046.035#revision — a changed map alone is malformed.
    # A consistent change to map and instruction has a concrete witness.
    stores = query(HERE.parent/"ibex3/bytecode/stores.lsrk", "transfer")
    proof([stores])
    for key, n in (("result_stores",0),("result_stores",9),("write_bytes",56)):
        rejects("invalid numeric" if n == 9 else "result",literal,dict(stores,**{key:n}))
    q = copy.deepcopy(stores)
    q["declaration"]["fields"][-1]["offset"] = 48
    rejects("result layout",literal,q)
    for spell in ("x16","v8.d[0]","v7.d[2]"):
        q = copy.deepcopy(stores)
        q["outputs"][1]["register"] = spell
        rejects("invalid",literal,q)
    for i,word in [(-1,0xad010500),(-1,0xad000520),(-1,0xad000501),
                   (-2,0xad011d07),(-1,0x4e621c00),(-1,0xad400500)]:
        add(f"(machine {literal(changed(stores,i,hex(word)))}).isNone = true")
    for base,n in [(0,2),(8,1),(8,3),(8,0),(8,13),(16,2),(31,2)]:
        add(f"(machine {{ ({literal(stores)} : Program) with stores := some ({base},{n}) }}).isNone = true")
    # Keep the encoded stores in sync with each forged base.
    for base in [0, 8, 31]:
        q = copy.deepcopy(stores)
        for j in (-2,-1):
            w = int(q["code"][j]["expected_word"],16)
            q["code"][j]["expected_word"] = hex((w & ~(31<<5)) | (base<<5))
        if base == 8:
            q["register_writes"].append("x8")
            q["code"].insert(-2, {"expected_word":"0x4e083c08"})  # umov x8, v0.d[0]
        add(f"(machine {{ ({literal(q)} : Program) with stores := some ({base},2) }}).isNone = true")
    q = changed(stores,-2,"0xad011906")  # repeat q6 in the second pair
    q["outputs"][6]["register"], q["outputs"][7]["register"] = "v6.d[0]", "v6.d[1]"
    diff(q,witness)
    # Build a register-only packet. Changing just the high lane
    # into another distinct, live location is a value disagreement.
    p = copy.deepcopy(stores)
    for key in ("result_stores","result_base","store_target","exclusive_result"):
        del p[key]
    p["write_bytes"]=0
    p["code"]=p["code"][:-2]
    add(f"answers machine {literal(p)} {witness} = some {witness[8:]}")
    add(f"(machine {literal(changed(p,4,'0x4e228400'))}).isNone = true")
    p["outputs"][-1]["register"] = "v2.d[1]"
    diff(p,witness)
    p["outputs"][-1]["register"] = "v7.d[0]"
    add(f"(machine {literal(p)}).isNone = true")
    # Check stores in isolation so a second unrelated effect cannot
    # invalidate the packet first. Include post-index, STNP, D, S, STUR.
    for bits in (0xacf00500,0xac800500,0xad800500,0xac000500,0x6d000500,0x2d000500,
                 0x3c800100,0x3d000100,0xad200500,0xad3f8500,0xad0007e0,
                 0x3d800108,0xf900011f,0xa9007d00,0xf9002110,0x1ad000500):
        add(f"(storeMask 8 [16,17,18,19] 0 {bits}).isNone = true")
    for word,fields,mask in ((0xad000500,[16,17,18,19],15),(0x3d800500,[1,2,16,17],12),
                             (0xf9001d0f,[0]*7+[15],128),(0xa9008903,[0,3,2],6)):
        add(f"storeMask 8 {fields} 0 {word} = some {mask}")
        add(f"(storeMask 8 {fields} {mask} {word}).isNone = true")
    # The final chunk may not claim a bit from the next argument.
    add("(step {base := fun _ => some (0,0,4)} 0xad418520).isNone = true")
    add("(step {base := fun _ => some (0,4,1)} 0xad400520).isNone = true")
    add("((step {base := fun _ => some (3,8,2)} 0xad400520).map File.loads) = some 768")
    # A pair reading the second input destroys the first base, not the second.
    state = "{base := fun n => if n == 9 then some (0,0,1) else if n == 8 then some (2,4,2) else none}"
    add(f"((step {state} 0xa9400509).bind (fun s => step s 0xa9400520)).isNone = true")
    add(f"((step {state} 0xa9400509).bind (fun s => step s 0xa9410500)).isSome = true")
    # Outer step checks integer destinations, before vector dispatch.
    v = "{v := fun _ => some (.full (.word 0) (.word 1))}"
    for bits in (0x4e083c10, 0x4e183c1f, 0x0e013c10):
        add(f"(step {v} {bits}).isNone = true")
    # BICS, shifted BIC, 32-bit BIC and BIC with a nonzero shift amount.
    for bits in (0xea220020, 0x8a620020, 0x0a220020, 0x8a220420):
        add(f"(step {{x := fun i => some (.input i)}} {bits}).isNone = true")
    # A separate arithmetic claim for both remaining-length loops on u32
    # lengths. No assumption about the way the surrounding C was generated.
    i = len(checks)
    checks.append(f"""theorem result{i} (n i : Nat) (width : n < 2^32) (inv : i ≤ n)
    (active : 4 ≤ n - i) : i + 4 ≤ n ∧ i + 4 < 2^32 ∧ 8*4 ≤ 8*(n-i) := by omega
#print axioms result{i}
""")
    # @ref LLP 0046.038#revision — the high lane precedes a two-word
    # view and the low lane follows it. Use independent parameter values.
    arguments = [query(HERE/"arguments.lsrk", f) for f in ("scatter","save","reuse","discard")]
    proof(arguments)
    rejects("invalid numeric field", literal, dict(arguments[1], inputs=["x19:u64","x18:u64"]))
    # The last argument is intentionally unused in this closed program.
    # One missing peer must fail even when no instruction reads the vector.
    for regs in ([2,16],[2,2],[2,32]):
        add(f"(machine {{ ({literal(reverse)} : Program) with registers := {regs}, "
            f"layout := [(0,0),(0,0)], leaf := false, code := [0xdac00c40], "
            f"outputs := [0], xWrites := 1 }}).isNone = true")
    add(f"(machine {{ ({literal(reverse)} : Program) with registers := [2,3], "
        f"layout := [(0,0),(0,0)], leaf := false, code := [0xdac00c40], "
        f"outputs := [0], xWrites := 1 }}).isSome = true")
    paired = arguments[0]
    for side in ("machine", "portable"):
        add(f"answers {side} {literal(paired)} [128,4,2,8,1] = some [12,131]")
    diff(dict(paired, inputs=["v7.d[0]:u64","x7:base","v7.d[1]:u64","x6:u64"]),[1,2,4,8,16])
    add(f"(machine {{ ({literal(paired)} : Program) with leaf := true }}).isNone = true")
    for regs in ([30,7,30,6], [31,7,29,6], [32,7,30,6], [31,7,6,5],
                 [31,30,1,6], [31,7,30,16], [31,7,30,7]):
        add(f"(machine {{ ({literal(paired)} : Program) with registers := {regs} }}).isNone = true")
    add(f"(machine {{ ({literal(paired)} : Program) with vWrites := 1 }}).isNone = true")
    add(f"(machine {{ ({literal(arguments[1])} : Program) with vWrites := 2 }}).isNone = true")
    # Mutate portable subtraction only. Ordered's first result differs by two.
    ordered = query(HERE/"bits.lsrk", "ordered")
    mutated = program.replace("| .sub => a - b", "| .sub => a + b")
    require(program != mutated, "expected portable subtraction")
    test = f"disagrees {literal(ordered)} [3,1,1,0,0,0] = true"
    for body, n in ((program+"".join(checks), len(checks)),
                    (mutated+f"theorem result0 : {test} := by decide +kernel\n#print axioms result0\n", 1)):
        out = subprocess.run(["lean","-M","2048","-DwarningAsError=true","--stdin"],text=True,
                             input=body+"end Laser.Machine\n", cwd=LEAN, timeout=60, capture_output=True)
        diagnostic = "\n".join(line for line in (out.stdout+out.stderr).splitlines()
                               if "depends on axioms:" not in line)
        require(out.returncode == 0, diagnostic[:2000])
        check_axioms(out.stdout,n)
    print("loop projections, register aliases, rejected words and concrete witnesses", len(checks)+1)


def overwritten_base(work):
    # @ref LLP 0046.029#revision — neither result is the input register.
    # Exercise both destination positions, two units, and unaligned bytes.
    src = work/"overwrite.lsrk"
    src.write_text("""@export_abi
pub fn left(a:Slice[u64])->u64:
  unsafe asm arm64 block inputs x9 output x10 "ldp x9, x10, [x9]"
  facets no_gc
  let lo=a[0]
  let hi=a[1]
  return hi

@export_abi
pub fn right(a:Slice[u8])->u64:
  unsafe asm arm64 block inputs x11 output x12 "ldp x12, x11, [x11]"
  facets no_gc
  let lo=a.read_u64_le(0)
  let hi=a.read_u64_le(8)
  return lo
""")
    packets = [query(src, name) for name in ("left", "right")]
    proof(packets)
    for mode in ("--prove-asm", "--check-asm", "--asm"):
        d = work/("discard"+mode)
        subprocess.run([LASER,"build",src,"--release",mode,"--emit-abi",d,
                        "--static-lib",d/"liboverwrite.a","--json"],check=True,stdout=subprocess.PIPE)
        c = (d/"overwrite.c").read_text()
        for base in (9,11):
            require(f'"+&r"(kr{base})' in c, "base write must tie input even if discarded")
        (d/"run.rs").write_text("""#![allow(dead_code)]
mod overwrite;
fn main() {
    let a=[0x82764321abcdef12u64,0x119f123456aa9012];
    assert_eq!(overwrite::left(&a).unwrap(),a[1]);
    assert!(overwrite::left(&a[..1]).is_err());
    let mut bytes=[0u8;48];
    for offset in 0..16 {
        let b=&mut bytes[offset..];
        b[..8].copy_from_slice(&a[0].to_le_bytes());
        b[8..16].copy_from_slice(&a[1].to_le_bytes());
        for n in 0..=32 {
            let mut out=75;
            let view=overwrite::ffi::LaserSlice{ptr:b.as_ptr(),len:n};
            let st=unsafe{overwrite::ffi::laser_right(view,&mut out)};
            assert_eq!((st,out),if n<16{(1,75)}else{(0,a[0])});
        }
    }
}""")
        subprocess.run(["rustc","--edition=2024","-O","run.rs","-L",".","-l","static=overwrite"],
                       cwd=d,check=True)
        image = (d/"run").read_bytes()
        observe(image,packets,None)
        subprocess.run([d/"run"],check=True)
    print("both discarded bases tied, linked and executed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="laser-proof-") as wd:
        overwritten_base(Path(wd))
        loop_cases(Path(wd))
        leaves = suite("bits", "reverse population mix ordered shape rotate_mask last minimum add_if_fits")
        linked(Path(wd), leaves)
        suite("placement", "difference lower last_byte first_byte unchanged select")
        windows = suite("windows", "high16 high64")
        edits(Path(wd))
        negative(leaves[-2], windows[0])
