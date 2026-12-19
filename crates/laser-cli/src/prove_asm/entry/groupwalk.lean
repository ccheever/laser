-- @ref LLP 0049.017.013.006#review-revision
namespace Batch
open Local Local.Final

structure Graph where
  code : Array Item
  start : Nat
  stop : Nat
  full : Cut
  tail : Cut
  writes : List Nat
  leaves : List Checked
  live : Env

def Graph.fetch (g : Graph) (pc : Nat) : Local.Check Item := do
  guard (g.start ≤ pc && pc < g.stop)
  let w ← get
  guard (w.spent < 1024)
  set {w with spent := w.spent+1, seen := w.seen ||| 2^pc}
  g.code[pc]?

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

inductive Stop where
  | edge (cut : Cut) (width : Nat)
  | done

-- Both header edges start fresh. A declared slot can only be read
-- from an actual physical word, even when it carries a known fact.
def Graph.finish (g : Graph) (f : File) (dest : Stop) (pc : Nat) : Local.Check (List E) := do
  let r := f.regs
  match dest with
  | .edge c width =>
    guard (pc == c.pc)
    for (reg,val) in g.live do
      match val with
      | .addr b edit => guard (ptr r reg == some (b,width,edit))
      | .out => let some .out := r.lookup reg | failure
      | _ => failure
    let count ← datum r c.remaining
    let want := if width == 0 then E.arg 1 else E.calc .minus (.arg 1) (.lit width)
    guard (count == want)
    return ← (c.physical.mapM (datum r) : Option (List E))
  | .done =>
    let .plain (.arm (.basic (.mem false d a 0))) ← g.fetch pc | failure
    let .out ← r.lookup a | failure
    let .plain (.arm (.basic (.imm true 0 0))) ← g.fetch (pc+1) | failure
    if !g.leaves.isEmpty then
      let .plain .pop ← g.fetch (pc+2) | failure
    let .plain (.arm (.basic .ret)) ← g.fetch (pc+2+g.start/2) | failure
    return [← datum r d]

def Graph.path (g : Graph) (width : Nat) (dest : Stop) :
    Nat → Nat → File → Option E → Local.Check (File × List E)
  | 0, _, _, _ => failure
  | fuel+1, pc, f, flag => do
    if pc == g.full.pc || pc == g.tail.pc then
      return (f,← g.finish f dest pc)
    -- A terminal store is indivisible with its status, pop and return.
    if let some (.plain (.arm (.basic (.mem false _ a 0)))) := g.code[pc]? then
      if let some .out := f.regs.lookup a then
        return (f,← g.finish f dest pc)
    let go := g.path width dest fuel
    let item ← g.fetch pc
    match item with
    | .plain (.arm (.basic (.jump to))) => go to f none
    | .plain (.call to) => go (pc+1) (← g.invoke f to) none
    | .plain (.arm (.basic (.decision (.compare a true 0)))) =>
      go (pc+1) f (some (← datum f.regs a))
    | .plain (.arm (.basic (.decision (.select d a b eq)))) =>
      guard (g.writes.contains d)
      let some v := flag | failure
      let x ← selectSource f.regs a
      let y ← selectSource f.regs b
      let z := if eq then E.choose v x y else E.choose v y x
      guard (Group.small z)
      go (pc+1) (f.set d (.data z)) flag
    | _ => go (pc+1) (← f.issue width g.writes item) none

-- The taken and fall-through destinations, in semantic order.
def Graph.split (g : Graph) (pc : Nat) : Local.Check (Nat × Nat) := do
  let .plain (.arm (.bound lo dst)) ← g.fetch (pc+1) | failure
  return if lo then (dst,pc+2) else (pc+2,dst)

def Graph.test (g : Graph) (c : Cut) (k : Nat) : Local.Check (Nat × Nat) := do
  match ← g.fetch c.pc with
  | .plain (.arm (.basic (.decision (.compare a true size)))) =>
    guard (a == c.remaining && size == k)
    g.split c.pc
  | .plain (.arm (.basic (.test a zero to))) =>
    guard (a == c.remaining && k == 1)
    return if zero then (to,c.pc+1) else (c.pc+1,to)
  | _ => failure

def Graph.phase (g : Graph) (c : Cut) (k : Nat) (leave : Stop) :
    Local.Check (Phase × List E) := do
  let regs := c.remaining :: c.physical
  guard ((regs ++ g.live.map Prod.fst).Nodup && regs.all Quad.valid)
  let state : File := { regs := (regs.zipIdx.map fun (r,j) => (r,.data (.arg (1+j)))) ++ g.live }
  let (small,large) ← g.test c k
  let (f,next) ← g.path k (.edge c k) 256 large state none
  let (_,out) ← g.path 0 leave 256 small state none
  return (⟨k,boundary c,f.cells,next⟩,out)

def Graph.explore (g : Graph) (k : Nat) (env : Env) : Local.Check Route := do
  let .plain (.arm (.basic (.decision (.compare 3 false 1)))) ← g.fetch g.start | failure
  let (miss,hit) ← g.split g.start
  let s : File := {regs := env}
  let (_, [bad]) ← g.path 0 .done 256 miss s none | failure
  let (_, init) ← g.path 0 (.edge g.full 0) 256 hit s none
  let (bulk,pass) ← g.phase g.full k (.edge g.tail 0)
  let (tail,[v]) ← g.phase g.tail 1 .done | failure
  return ⟨bad,init,bulk,pass,tail,v⟩

def assemble (params : List Param) (code : List Item) (procs : List Convention)
    (writes : List Nat) (full tail : Cut) (k : Nat) : Option Route := do
  let .view _ _::.view _ _::rest := params | none
  guard (rest.all fun p => match p with | .scalar _ => true | _ => false)
  guard (writes.contains 0 && writes.contains 64 && k ≥ 2 && k ≤ 16)
  let first := if procs.isEmpty then 0 else 2
  unless procs.isEmpty do
    let .plain .push::.plain .frame::_ := code | none
  let stop := (procs.head?.map Convention.pc).getD code.length
  guard (first+1 < full.pc && first+1 < tail.pc && tail.pc != full.pc &&
    full.pc < stop && tail.pc < stop && code.length ≤ 256 && (procs.map Convention.id).Nodup)
  guard (full.carried.map Prod.fst == tail.carried.map Prod.fst)
  guard ((code.drop stop).all fun v => match v with | .plain _ => true | _ => false)
  let env := start false 0 params
  let live := env.filter (fun p => match p.2 with | .addr .. | .out => true | _ => false)
  let subs ← contracts (scalarParts code) writes procs
  let g : Graph := ⟨code.toArray,first,stop,full,tail,writes,subs,live⟩
  let (route,work) ← g.explore k env ⟨first,2^first-1,[]⟩
  guard (work.seen == 2^stop-1 && procs.all (fun c => work.used.contains c.pc))
  return route

end Batch
