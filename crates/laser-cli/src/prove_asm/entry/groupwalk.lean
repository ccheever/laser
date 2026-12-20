-- @ref LLP 0049.017.013.006#review-revision
namespace Batch
open Local Local.Final

structure Graph where
  code : Nat → Option Item
  start : Nat
  stop : Nat
  points : List Point
  writes : List Nat
  leaves : List Checked
  live : Env

def Graph.fetch (g : Graph) (pc : Nat) : Local.Check Item := do
  guard (g.start ≤ pc && pc < g.stop)
  let w ← get
  guard (w.spent < visitLimit)
  set {w with spent := w.spent+1, seen := w.seen ||| 2^pc}
  g.code pc

def Graph.invoke (g : Graph) (f : File) (to : Nat) : Local.Check File := do
  let sub ← g.leaves.find? (fun c => c.abi.pc == to)
  let values ← (sub.abi.inputs.mapM (datum f.regs) : Option (List E))
  guard (valid sub.abi.inputs.length 0 sub.summary.result)
  let v := instantiate (actuals values) (fun _ => .lit 0) sub.summary.result
  let w ← get
  guard (Group.small v && w.spent + sub.cost ≤ visitLimit)
  set {w with spent := w.spent+sub.cost, used := to::w.used}
  let regs := f.regs.filterMap fun (i,v) =>
    if sub.abi.writes.contains i then none else
    some (i, match v with | .whole x _ => .data x | val => val)
  return {f with regs := assignReg regs sub.abi.output (.data v)}

def File.window (f : File) (known : Option Nat) : Stored :=
  match known with
  | none => ⟨f.stores⟩
  | some n => ⟨f.stores.map fun (key,v) => (key,Counts.reduce n v)⟩

-- @ref LLP 0049.017.013.015#counter-representation
-- An edge entering p must reproduce the encoded count. The logical
-- count still governs every span, path, rank and proof of termination.
def Point.encode (p : Point) (n : E) : E :=
  if p.bias == 0 then n else .calc .minus n (.lit p.bias)

theorem Point.recover (p : Point) (n : E) (a m : Inputs) :
    (p.encode n).eval a m + BitVec.ofNat 32 p.bias = n.eval a m := by
  unfold Point.encode
  split
  · rename_i h
    simp [show p.bias = 0 from eq_of_beq h]
  · exact BitVec.sub_add_cancel _ _

-- Track only word differences from the original remaining count.
-- In particular, (R - bias) - width and (R - width) - bias
-- encode the same word. No unsigned ordering follows from this.
def displacement : E → Option Word
  | .arg 1 => some 0
  | .calc .minus x (.lit n) => (displacement x).map (· + BitVec.ofNat 32 n)
  | .calc .plus x (.lit n) => (displacement x).map (· - BitVec.ofNat 32 n)
  | _ => none

theorem displacement_ok {x : E} {d : Word} (a m : Inputs)
    (h : displacement x = some d) : x.eval a m = a 1 - d := by
  induction x generalizing d with
  | arg i =>
    unfold displacement at h
    split at h <;> simp_all [E.eval]
    rw [← h,BitVec.sub_zero]
  | «calc» op x y ih _ =>
    cases op <;> cases y <;> simp only [displacement,Option.map_eq_some_iff] at h <;> try contradiction
    · obtain ⟨j,hj,rfl⟩ := h
      rw [E.eval,operate,ih hj,E.eval,BitVec.sub_eq_add_neg,BitVec.sub_eq_add_neg,
          BitVec.sub_eq_add_neg,BitVec.neg_add,BitVec.sub_eq_add_neg,BitVec.neg_neg,BitVec.add_assoc]
    · obtain ⟨j,hj,rfl⟩ := h
      rw [E.eval,operate,ih hj,E.eval,BitVec.sub_sub]
  | _ => contradiction

-- Keep the original zero-flag rewrite for differences of other values.
def merged : E → E
  | .calc .minus (.calc .minus x (.lit i)) (.lit j) => .calc .minus x (.lit (i+j))
  | z => z

theorem merged_ok (z : E) (a m : Inputs) : (merged z).eval a m = z.eval a m := by
  unfold merged
  split
  · simp only [E.eval,operate,BitVec.ofNat_add,BitVec.sub_sub]
  · rfl

def counter (x : E) : E :=
  match displacement x with
  | none => x
  | some d => if d = 0 then .arg 1 else .calc .minus (.arg 1) (.lit d.toNat)

theorem counter_ok (x : E) (a m : Inputs) :
    (counter x).eval a m = x.eval a m := by
  unfold counter
  split
  · rfl
  · rename_i d eq
    rw [displacement_ok a m eq]
    split <;> simp_all [E.eval,operate]

-- @ref LLP 0049.017.013.007#one-rule-for-a-transition
def Graph.send (g : Graph) (f : File) (p : Point) (width : Nat) (known : Option Nat) : Local.Check Flow := do
  let c := p.cut
  let r := f.regs
  let k := if f.active then width else 0
  for (reg,val) in g.live do
    match val with
    | .addr b edit => guard (ptr r reg == some (b,k,edit))
    | .out => let some .out := r.lookup reg | failure
    | _ => failure
  let count ← datum r c.remaining
  let want := if k == 0 then E.arg 1 else E.calc .minus (.arg 1) (.lit k)
  guard (Counts.fold known (counter count) == Counts.fold known (counter (p.encode want)))
  let args ← (c.physical.mapM (datum r) : Option (List E))
  return .stop (.send c.pc k (f.window known) (args.map (Counts.fold known)))

-- @ref LLP 0049.017.013.009#one-final-transition
def Graph.finish (g : Graph) (f : File) (pc width : Nat) (miss : Bool) (known : Option Nat) : Local.Check Flow := do
  guard (!miss || (!f.active && f.stores.isEmpty && width == 0))
  let .plain (.arm (.basic (.mem false d a 0))) ← g.fetch pc | failure
  let .out ← f.regs.lookup a | failure
  let .plain (.arm (.basic (.imm true 0 0))) ← g.fetch (pc+1) | failure
  if !g.leaves.isEmpty then
    let .plain .pop ← g.fetch (pc+2) | failure
  let .plain (.arm (.basic .ret)) ← g.fetch (pc+2+g.start/2) | failure
  return .stop (.finish (if f.active then width else 0) (f.window known) (Counts.fold known (← datum f.regs d)))

-- @ref LLP 0049.017.013.009#comparison-lifetime
def Item.keeps : Item → Bool
  | .plain op => op.keeps
  | .access .. | .ext .. | .bif .. | .bit .. | .above .. | .extend .. | .unsigned .. => true

def Graph.path (g : Graph) (width : Nat) (miss : Bool) (known : Option Nat) :
    Nat → Nat → File → Option Snapshot → Bool → Local.Check Flow
  | 0, _, _, _, _ => failure
  | fuel+1, pc, f, flag, first => do
    if let some p := g.points.find? (fun p => p.cut.pc == pc) then
      if miss then
        guard (p.width == 0)
        return ← g.finish f pc width miss known
      if !first then return ← g.send f p width known
      if p.width == 0 then return ← g.finish f pc width miss known
    if let some (.plain (.arm (.basic (.mem false _ a 0)))) := g.code pc then
      if let some .out := f.regs.lookup a then return ← g.finish f pc width miss known
    let go := g.path width miss known fuel
    let item ← g.fetch pc
    if let .plain op := item then
      if let some p := op.predicate then
        let (env,s) ← predicateStep p g.writes f.regs flag pc
        let after ← match p with
          | .compare .. => some env
          | _ => wordResult env
        return ← go (pc+1) {f with regs := after} (some s) false
    let held := transport item.keeps flag
    match item with
    | .bit nonzero a k dst =>
      let some x := datum f.regs a | do
        dbg_trace "bit branch at pc {pc} requires a defined word"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if nonzero then .bit pc x (2^k) n y else .bit pc x (2^k) y n
    | .above hi dst =>
      let some (x,k) := flag.bind Snapshot.borrow | do
        dbg_trace "unsigned condition at pc {pc} requires a live unsigned comparison"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if hi then .branch (counter x) (k+1) n y else .branch (counter x) (k+1) y n
    | .unsigned d a b c =>
      let some (x,k) := flag.bind Snapshot.borrow | do
        dbg_trace "unsigned condition at pc {pc} requires a live unsigned comparison"
        failure
      let some raw := Counts.constant known x | do
        dbg_trace "unsigned select at pc {pc} needs known operands for the comparison"
        failure
      guard (g.writes.contains d)
      let u ← selectSource f.regs a
      let v ← selectSource f.regs b
      let n := raw % 2^32
      let take := match c with
        | 2 => decide (k ≤ n)
        | 3 => decide (n < k)
        | 8 => decide (k < n)
        | _ => decide (n ≤ k)
      go (pc+1) (f.word d (if take then u else v)) held false
    | .plain (.arm (.basic (.jump to))) => go to f held false
    | .plain (.call to) => go (pc+1) (← g.invoke f to) none false
    | .plain (.onZero eq dst) =>
      let some s := flag | do
        dbg_trace "conditional branch at pc {pc} requires a live zero comparison"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      let z := counter (merged s.zero)
      return if eq then .branch z 1 y n else .branch z 1 n y
    | .plain (.arm (.bound lo dst)) =>
      let some (x,k) := flag.bind Snapshot.borrow | do
        dbg_trace "group branch at pc {pc} requires a live unsigned comparison"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if lo then .branch (counter x) k y n else .branch (counter x) k n y
    | .plain (.arm (.basic (.test a zero dst))) =>
      let x ← datum f.regs a
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if zero then .branch (counter x) 1 y n else .branch (counter x) 1 n y
    | _ =>
      let some next := f.issue width known g.writes item | do
        if miss then dbg_trace "illegal operation on short-view exit at pc {pc} (no view access)"
        failure
      let rest ← go (pc+1) next held false
      return if !f.active && next.active then .requireSpan width rest else rest

-- @ref LLP 0049.017.013.012#work-and-evidence
-- A chunk is a result, never a premise. The same graph supplies
-- the operands, live roots and start file for every path.
abbrev Chunk := (Nat × Nat) × Option (Flow × Work)

def Graph.initial (g : Graph) (p : Point) : File :=
  let c := p.cut
  let count := (c.remaining, Value.data (p.encode (.arg 1)))
  { regs := count :: (c.physical.zipIdx.map fun (r,k) => (r,.data (.arg (2+k)))) ++ g.live }

def Graph.chunks (g : Graph) : List Chunk :=
  g.points.flatMap fun p =>
    if !p.byCount then
      [((p.cut.pc,0),g.path p.width false none 257 p.cut.pc (g.initial p) none true ⟨0,0,[]⟩)]
    else
    (List.range (p.hi-p.lo)).map fun i =>
      let n := p.lo+i
      ((p.cut.pc,n),g.path n false (some n) 257 p.cut.pc (g.initial p) none true ⟨0,0,[]⟩)

def charge (xs : List Chunk) (pc n : Nat) : Local.Check Flow := do
  let some (body,cost) ← xs.lookup (pc,n) | failure
  let w ← get
  guard (w.spent+cost.spent ≤ visitLimit)
  set (Work.mk (w.spent+cost.spent) (w.seen ||| cost.seen) (cost.used ++ w.used))
  return body

def Graph.explore (g : Graph) (env : Env) (xs : List Chunk) : Local.Check Network := do
  let cmp ← g.fetch g.start
  let br ← g.fetch (g.start+1)
  let (lo,dst) ← match cmp,br with
    | .plain (.arm (.basic (.decision (.compare 3 false 1)))), .plain (.arm (.bound lo dst)) => pure (lo,dst)
    | .plain (.arm (.basic (.decision (.compare 1 false 3)))), .above hi dst => pure (hi,dst)
    | _,_ => failure
  let (miss,hit) := if lo then (dst,g.start+2) else (g.start+2,dst)
  let s : File := {regs := env}
  -- Leave room to meet the next point after 256 distinct words.
  let .stop (.finish 0 _ bad) ← g.path 0 true none 257 miss s none false | failure
  let init ← g.path 0 false none 257 hit s none false
  let nodes ← g.points.zipIdx.mapM fun (p,j) => do
    let c := p.cut
    let regs := c.remaining :: c.physical
    guard ((regs ++ g.live.map Prod.fst).Nodup && regs.all Quad.valid)
    -- Charge each size to the same ledger, including calls and both arms.
    let flow ← if p.byCount then do
        let replay := charge xs c.pc
        let first ← replay p.lo
        let more ← (List.range (p.hi-p.lo-1)).mapM fun i => replay (p.lo+1+i)
        pure (Counts.join p.lo first more)
      else charge xs c.pc 0
    return Node.mk c.pc p.lo p.hi (g.points.length-(j+1)) (boundary c) flow
  return ⟨bad,init,nodes⟩

def prepare (params : List Param) (code : List Item) (procs : List Convention)
    (writes : List Nat) (cut : Cut) (points : List Point) : Option Graph := do
  let .view _ _::.view _ _::rest := params | none
  guard (rest.all fun p => match p with | .scalar _ => true | _ => false)
  guard (writes.contains 0 && writes.contains 64)
  let first := if procs.isEmpty then 0 else 2
  unless procs.isEmpty do
    let .plain .push::.plain .frame::_ := code | none
  let stop := (procs.head?.map Convention.pc).getD code.length
  guard ((procs.map Convention.id).Nodup)
  for p in points do
    guard (first+1 < p.cut.pc && p.cut.pc < stop && p.valid)
    guard (p.cut.carried.map Prod.fst == cut.carried.map Prod.fst)
  guard ((code.drop stop).all fun v => match v with | .plain _ => true | _ => false)
  let env := start false 0 params
  let live := env.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let subs ← contracts (scalarParts code) writes procs
  return ⟨CodeIndex.read code,first,stop,points,writes,subs,live⟩

def Graph.assemble (g : Graph) (params : List Param) (procs : List Convention)
    (xs : List Chunk) : Option Network := do
  let (route,work) ← g.explore (Laser.Entry.start false 0 params) xs ⟨g.start,2^g.start-1,[]⟩
  guard (work.seen == 2^g.stop-1 && procs.all (fun c => work.used.contains c.pc))
  return route

-- This equality includes the entry, every replay, called summaries,
-- epilogue peeks and the combined reachability and work checks.
def Graph.route (g : Graph) (params : List Param) (procs : List Convention) :=
  g.assemble params procs g.chunks

theorem Graph.sameRoute (g : Graph) (xs : List Item) (params : List Param)
    (procs : List Convention) :
    ({g with code := CodeIndex.read xs} : Graph).route params procs =
      ({g with code := fun i => xs.toArray[i]?} : Graph).route params procs :=
  CodeIndex.through xs (fun get => ({g with code := get} : Graph).route params procs)

end Batch
