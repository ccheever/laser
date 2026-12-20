-- @ref LLP 0049.017.013.004#the-visit-contract
namespace Local

inductive Op where
  | arm (ins : Code)
  | pred (p : PredicateOp)
  | onZero (eq : Bool) (dst : Nat)
  | push | frame | pop
  | call (to : Nat)
  deriving DecidableEq

def decodeOp (pc w : Nat) : Option Op := do
  if w == 0xa9bf7bfd then return .push
  if w == 0x910003fd then return .frame
  if w == 0xa8c17bfd then return .pop
  if w / 2^26 == 37 then return .call (← relative pc 26 (w % 2^26))
  if let some value := decodeWord pc w then return .arm value
  let off := w/32%524288
  if w = 0x54000000 + 32*off ∨ w = 0x54000001 + 32*off then
    return .onZero (w%2 == 0) (← relative pc 19 off)
  return .pred (← PredicateOp.decode w)

-- @ref LLP 0049.017.013.010#predicate-effects
def Op.predicate : Op → Option PredicateOp
  | .pred p => some p
  | .arm (.basic (.decision (.compare a true k))) => some (.compare a k)
  | .arm (.basic (.decision (.select d a b eq))) => some (.select d a b eq)
  | _ => none

def predicateStep (p : PredicateOp) (writes : List Nat) (r : Env) (old : Option Snapshot)
    (pc : Nat) : Option (Env × Snapshot) := do
  if p.keeps && old.isNone then
    dbg_trace "conditional operation at pc {pc} requires a live zero comparison"
    none
  else if !p.keeps && !writes.contains 64 then
    dbg_trace "writer at pc {pc} needs nzcv authority"
    none
  else p.apply writes r old

def decodeProgram (ws : List Nat) := ws.zipIdx.mapM fun (w,i) => decodeOp i w

def dataStep (writes : List Nat) (env : Env) (op : Instr) : Option Env := do
  let put := fun d v => do
    guard (writes.contains d && Group.small v)
    return assignReg env d (.data v)
  match op with
  | .imm true d k => put d (.lit k)
  | .copy true d a => put d (← datum env a)
  | .offset true f d a k => put d (.calc f (← datum env a) (.lit k))
  | .binary true f d a b => put d (.calc f (← datum env a) (← datum env b))
  | _ => none

-- The only return in a leaf consumes the untouched incoming LR.
-- x29, x30 and SP are outside dataStep's decoded register space.
def leaf (writes : List Nat) (env : Env) : List Op → Option Env
  | [.arm (.basic .ret)] => some env
  | .arm (.basic op)::rest => do leaf writes (← dataStep writes env op) rest
  | _ => none

structure Checked where
  abi : Convention
  cost : Nat
  summary : Summary

def contracts (code : List Op) (writes : List Nat) :
    List Convention → Option (List Checked)
  | [] => some []
  | c::cs => do
    let stop := (cs.head?.map Convention.pc).getD code.length
    guard (c.pc < stop && stop ≤ code.length && c.writes.contains c.output &&
      c.writes.all writes.contains && c.inputs.all (· < 16) && c.inputs.Nodup)
    let env ← leaf c.writes (formal c.inputs) ((code.drop c.pc).take (stop-c.pc))
    let summary := Summary.mk c.id c.inputs.length (← datum env c.output)
    return ⟨c,stop-c.pc,summary⟩ :: (← contracts code writes cs)

def Checked.resume (sub : Checked) (env : Env) (n : Nat) : Env :=
  assignReg (env.filter (fun p => !sub.abi.writes.contains p.1)) sub.abi.output (.data (.sample n))

theorem lookupKept (r : Nat) (env : Env) (f : Nat → Bool) (hr : f r = true) :
    (env.filter (fun p => f p.1)).lookup r = env.lookup r := by
  induction env with
  | nil => rfl
  | cons p rest ih =>
    obtain ⟨a,v⟩ := p
    by_cases same : r = a
    · subst a
      simp only [List.filter_cons, hr, ite_true, List.lookup, beq_self_eq_true]
    · cases ha : f a <;>
        simp only [List.filter_cons, ha, Bool.false_eq_true, ite_false, ite_true, List.lookup,
          beq_eq_false_iff_ne.mpr same, ih]

theorem preserved (sub : Checked) (env : Env) (n r : Nat)
    (fresh : r ≠ sub.abi.output) (keep : sub.abi.writes.contains r = false) :
    (sub.resume env n).lookup r = env.lookup r := by
  simp only [Checked.resume, assignReg, List.lookup, beq_eq_false_iff_ne.mpr fresh]
  rw [lookupKept r _ (fun x => x != sub.abi.output) (by simp [fresh])]
  exact lookupKept r env (fun x => !sub.abi.writes.contains x) (by rw [keep]; rfl)

inductive Tree where
  | jump (index left : E) (values : List E)
  | done (v : E)
  | test (v : E) (yes no : Tree)
  | lower (a b : E) (yes no : Tree)
  | read (root : Nat) (rest : Tree)
  | write (root : Nat) (v : E) (rest : Tree)
  | call (leaf : Summary) (args : List E) (rest : Tree)

structure Context where
  code : Nat → Option Op
  limit : Nat
  cut : Cut
  writes : List Nat
  live : Env
  leaves : List Checked

-- One budget for all paths between the two starting points. A shared
-- tail is charged again. BL costs one plus the entire helper.
structure Work where
  spent : Nat
  seen : Nat
  used : List Nat

abbrev Check := StateT Work Option

def fetch (g : Context) (pc : Nat) : Check Op := do
  guard ((g.leaves.isEmpty || 2 ≤ pc) && pc < g.limit)
  let w ← get
  if w.spent ≥ 1024 then
    dbg_trace "paired entry exceeds 1024 path steps"
    failure
  set {w with spent := w.spent+1, seen := w.seen ||| 2^pc}
  g.code pc

def liveAt (env : Env) : Nat × Value → Bool
  | (r,.addr root edit) =>
    match env.lookup r with
    | some (.addr b e) => root == b && edit == e
    | _ => false
  | (r,.out) => match env.lookup r with | some .out => true | _ => false
  | _ => false

-- @ref LLP 0049.017.013.009#comparison-lifetime
-- Exhaustive over decoded classes. NZCV is an architectural assumption
-- of each lowering. The decoder admits non-S arithmetic here. Scalar
-- comparisons replace the snapshot. A procedure contract drops it.
def Op.keeps : Op → Bool
  | .pred p => p.keeps
  | .onZero .. => true
  | .arm (.basic (.decision (.compare ..))) | .call .. | .arm (.basic .ret)
  | .push | .frame | .pop => false
  | .arm (.basic (.decision (.select ..))) | .arm (.basic (.test ..))
  | .arm (.basic (.jump ..)) | .arm (.basic (.imm ..)) | .arm (.basic (.copy ..))
  | .arm (.basic (.offset ..)) | .arm (.basic (.binary ..)) | .arm (.basic (.mem ..))
  | .arm (.bound ..) | .arm (.indexed ..) => true
  | .arm (.quad q) =>
    match q with
    | .address .. | .load .. | .pair .. | .save .. | .savePair .. | .splat ..
    | .broadcast .. | .insert .. | .extract .. | .sum .. | .zero .. | .binary ..
    | .clear .. | .accumulate .. => true

def transport {α : Type} (keeps : Bool) (old : Option α) : Option α :=
  if keeps then old else none

theorem snapshot {α : Type} {old : Option α} {x : α} {keeps : Bool}
    (h : transport keeps old = some x) : keeps = true ∧ old = some x := by
  cases keeps <;> simp_all [transport]

def walkMode (g : Context) (values : Bool) : Nat → Nat → Env → Nat → Option Snapshot → Check Tree
  | 0, _, _, _, _ => failure
  | fuel+1, pc, regs, n, test => do
    if pc == g.cut.pc && fuel+1 != 256 then
      guard (g.live.all (liveAt regs))
      return .jump (← datum regs g.cut.index) (← datum regs g.cut.remaining)
        (← (g.cut.physical.mapM (datum regs) : Option (List E)))
    let op ← fetch g pc
    let resume := walkMode g values fuel
    let go := fun j s k => resume j s k none
    if let some p := op.predicate then
      guard values
      let (env,s) ← predicateStep p g.writes regs test pc
      return ← resume (pc+1) env n (some s)
    let held := transport op.keeps test
    let next := fun env => resume (pc+1) env n held
    match op with
    | .arm (.basic (.mem false d a 0)) =>
      let .out ← regs.lookup a | failure
      let result ← datum regs d
      -- The entire exit is atomic to the walker. No entry into its
      -- interior, no instructions between the output and the return.
      let last := if g.leaves.isEmpty then pc+2 else pc+3
      guard (g.writes.contains 0 && (g.cut.pc < pc || last < g.cut.pc))
      let .arm (.basic (.imm true 0 0)) ← fetch g (pc+1) | failure
      unless g.leaves.isEmpty do
        let .pop ← fetch g (pc+2) | failure
      let .arm (.basic .ret) ← fetch g last | failure
      return .done result
    | .arm (.basic (.jump dest)) => resume dest regs n held
    | .arm (.basic (.test r zero dest)) =>
      let v ← datum regs r
      let yes ← resume dest regs n held
      let no ← next regs
      return if zero then .test v yes no else .test v no yes
    | .onZero eq dst =>
      guard values
      let some s := test | do
        dbg_trace "conditional branch at pc {pc} requires a live zero comparison"
        failure
      let yes ← resume dst regs n held
      let no ← next regs
      return if eq then .test s.zero yes no else .test s.zero no yes
    | .arm (.basic (.decision (.compare a false b))) =>
      guard (g.writes.contains 64 && pc+1 != g.cut.pc)
      let .arm (.bound lower dest) ← fetch g (pc+1) | failure
      let x ← datum regs a
      let y ← datum regs b
      let yes ← go dest regs n
      let no ← go (pc+2) regs n
      return if lower then .lower x y yes no else .lower x y no yes
    | .arm (.indexed load d a i) =>
      let .addr root edit ← regs.lookup a | failure
      let .arg 0 ← datum regs i | failure
      if load then
        guard (g.writes.contains d)
        return .read root (← resume (pc+1) (assignReg regs d (.data (.sample n))) (n+1) held)
      guard edit
      return .write root (← datum regs d) (← next regs)
    | .call to =>
      let sub ← g.leaves.find? (fun item => item.abi.pc == to)
      let args ← (sub.abi.inputs.mapM (datum regs) : Option (List E))
      let w ← get
      guard (w.spent + sub.cost ≤ 1024)
      set {w with spent := w.spent + sub.cost, used := to :: w.used}
      -- PC is in words. The only continuation is the instruction
      -- whose byte address BL installed in LR, even with two callers.
      return .call sub.summary args (← go (pc+1) (sub.resume regs n) (n+1))
    | .arm (.basic ins) => next (← dataStep g.writes regs ins)
    | _ => failure

theorem sameWalkMode (g : Context) (xs : List Op) :
    walkMode {g with code := CodeIndex.read xs} =
      walkMode {g with code := fun i => xs.toArray[i]?} :=
  CodeIndex.through xs (fun get => walkMode {g with code := get})

def walk (g : Context) (fuel pc : Nat) (regs : Env) (n : Nat) : Check Tree :=
  walkMode g false fuel pc regs n none

def body : Tree → Option Visit
  | .jump (.calc .plus (.arg 0) (.lit 1)) (.calc .minus (.arg 1) (.lit 1)) xs => some (.next xs)
  | .test e y n => do return .branch e (← body y) (← body n)
  | .read b r => do return .read b (← body r)
  | .write b e r => do return .write b e (← body r)
  | .call d xs r => do return .call d xs (← body r)
  | _ => none

def assembleMode (values : Bool) (params : List Param) (code : List Op) (procs : List Convention)
    (writes : List Nat) (cut : Cut) : Option Plan := do
  let startPc := if procs.isEmpty then 0 else 2
  if procs.isEmpty then
    guard values
  else
    let .push::.frame::_ := code | none
  let .view _ _::.view _ _::tail := params | none
  guard (tail.all (fun p => match p with | .scalar _ => true | _ => false))
  let limit := (procs.head?.map Convention.pc).getD code.length
  guard (startPc < cut.pc && cut.pc < limit && code.length ≤ 256 && (procs.map Convention.id).Nodup)
  let boot := start false 0 params
  let live := boot.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let slots := cut.index::cut.remaining::cut.physical
  guard (slots ++ live.map Prod.fst).Nodup
  let g := Context.mk (CodeIndex.read code) limit cut writes live (← contracts code writes procs)
  let (intro,w) ← walkMode g values 256 startPc boot 0 none ⟨startPc,2^startPc-1,[]⟩
  let .lower (.arg 3) (.arg 1) (.done miss) (.jump (.lit 0) (.arg 1) init) := intro | none
  let (cycle,work) ← walkMode g values 256 cut.pc (formal slots ++ live) 0 none w
  guard (work.seen == 2^limit-1 && procs.all (fun c => work.used.contains c.pc))
  let .test (.arg 1) (.done result) active := cycle | none
  return ⟨miss,init,← body active,result⟩

def assemble := assembleMode false

end Local
open Local
