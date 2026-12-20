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
  guard (w.spent < 1024)
  set {w with spent := w.spent+1, seen := w.seen ||| 2^pc}
  g.code pc

def Graph.invoke (g : Graph) (f : File) (to : Nat) : Local.Check File := do
  let sub ← g.leaves.find? (fun c => c.abi.pc == to)
  let values ← (sub.abi.inputs.mapM (datum f.regs) : Option (List E))
  guard (valid sub.abi.inputs.length 0 sub.summary.result)
  let v := instantiate (actuals values) (fun _ => .lit 0) sub.summary.result
  let w ← get
  guard (Group.small v && w.spent + sub.cost ≤ 1024)
  set {w with spent := w.spent+sub.cost, used := to::w.used}
  let regs := f.regs.filter (fun p => !sub.abi.writes.contains p.1)
  return {f with regs := assignReg regs sub.abi.output (.data v)}

def File.window (f : File) (known : Option Nat) : Window :=
  match known with
  | none => f.cells
  | some n => fun b i => Counts.reduce n (f.cells b i)

-- @ref LLP 0049.017.013.007#one-rule-for-a-transition
def Graph.send (g : Graph) (f : File) (c : Cut) (width : Nat) (known : Option Nat) : Local.Check Flow := do
  let r := f.regs
  let k := if f.active then width else 0
  for (reg,val) in g.live do
    match val with
    | .addr b edit => guard (ptr r reg == some (b,k,edit))
    | .out => let some .out := r.lookup reg | failure
    | _ => failure
  let count ← datum r c.remaining
  let want := if k == 0 then E.arg 1 else E.calc .minus (.arg 1) (.lit k)
  guard (Counts.fold known count == Counts.fold known want)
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
  | .access .. | .ext .. | .bif .. => true

def Graph.path (g : Graph) (width : Nat) (miss : Bool) (known : Option Nat) :
    Nat → Nat → File → Option Snapshot → Bool → Local.Check Flow
  | 0, _, _, _, _ => failure
  | fuel+1, pc, f, flag, first => do
    if let some p := g.points.find? (fun p => p.cut.pc == pc) then
      if miss then
        guard (p.width == 0)
        return ← g.finish f pc width miss known
      if !first then return ← g.send f p.cut width known
      if p.width == 0 then return ← g.finish f pc width miss known
    if let some (.plain (.arm (.basic (.mem false _ a 0)))) := g.code pc then
      if let some .out := f.regs.lookup a then return ← g.finish f pc width miss known
    let go := g.path width miss known fuel
    let item ← g.fetch pc
    if let .plain op := item then
      if let some p := op.predicate then
        let (env,s) ← predicateStep p g.writes f.regs flag pc
        return ← go (pc+1) {f with regs := env} (some s) false
    let held := transport item.keeps flag
    match item with
    | .plain (.arm (.basic (.jump to))) => go to f held false
    | .plain (.call to) => go (pc+1) (← g.invoke f to) none false
    | .plain (.onZero eq dst) =>
      let some s := flag | do
        dbg_trace "conditional branch at pc {pc} requires a live zero comparison"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if eq then .branch s.zero 1 y n else .branch s.zero 1 n y
    | .plain (.arm (.bound lo dst)) =>
      let some (x,k) := flag.bind Snapshot.borrow | do
        dbg_trace "group branch at pc {pc} requires a live unsigned comparison"
        failure
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if lo then .branch x k y n else .branch x k n y
    | .plain (.arm (.basic (.test a zero dst))) =>
      let x ← datum f.regs a
      let y ← go dst f held false
      let n ← go (pc+1) f held false
      return if zero then .branch x 1 y n else .branch x 1 n y
    | _ =>
      let some next := f.issue width known g.writes item | do
        if miss then dbg_trace "illegal operation on short-view exit at pc {pc} (no view access)"
        failure
      let rest ← go (pc+1) next held false
      return if !f.active && next.active then .requireSpan width rest else rest

def Graph.explore (g : Graph) (env : Env) : Local.Check Network := do
  let .plain (.arm (.basic (.decision (.compare 3 false 1)))) ← g.fetch g.start | failure
  let .plain (.arm (.bound lo dst)) ← g.fetch (g.start+1) | failure
  let (miss,hit) := if lo then (dst,g.start+2) else (g.start+2,dst)
  let s : File := {regs := env}
  -- Leave room to meet the next point after 256 distinct words.
  let .stop (.finish 0 _ bad) ← g.path 0 true none 257 miss s none false | failure
  let init ← g.path 0 false none 257 hit s none false
  let nodes ← g.points.zipIdx.mapM fun (p,j) => do
    let c := p.cut
    let regs := c.remaining :: c.physical
    guard ((regs ++ g.live.map Prod.fst).Nodup && regs.all Quad.valid)
    let state : File := { regs := (regs.zipIdx.map fun (r,k) => (r,.data (.arg (1+k)))) ++ g.live }
    -- @ref LLP 0049.017.013.011#implementation
    -- Keep one stateful ledger while replaying every size. No
    -- specialization is visible to the next group or its callees.
    let flow ← if p.byCount then do
        let replay := fun n => g.path n false (some n) 257 c.pc state none true
        let first ← replay p.lo
        let more ← (List.range (p.hi-p.lo-1)).mapM fun i => replay (p.lo+1+i)
        pure (Counts.join p.lo first more)
      else g.path p.width false none 257 c.pc state none true
    return Node.mk c.pc p.lo p.hi (g.points.length-(j+1)) (boundary c) flow
  return ⟨bad,init,nodes⟩

-- Includes the uncharged epilogue peek and every charged fetch.
theorem Graph.sameExplore (g : Graph) (xs : List Item) (env : Env) (w : Local.Work) :
    ({g with code := CodeIndex.read xs} : Graph).explore env w =
      ({g with code := fun i => xs.toArray[i]?} : Graph).explore env w :=
  CodeIndex.through xs (fun get => ({g with code := get} : Graph).explore env w)

def assemble (params : List Param) (code : List Item) (procs : List Convention)
    (writes : List Nat) (cut : Cut) (points : List Point) : Option Network := do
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
  let g : Graph := ⟨CodeIndex.read code,first,stop,points,writes,subs,live⟩
  let (route,work) ← g.explore env ⟨first,2^first-1,[]⟩
  guard (work.seen == 2^stop-1 && procs.all (fun c => work.used.contains c.pc))
  return route

end Batch
