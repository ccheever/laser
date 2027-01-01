import Blocks.Own
import Blocks.Read
import Blocks.Print
import Blocks.AheadC
import Blocks.AheadProof
import Blocks.Machine
import Blocks.Try
open Blocks Std.Tactic.BVDecide Std.Sat

/-- `blocks ask PROGRAM FOLDER` writes a question for a solver into each `N.cnf`, and into `N.alone` without what is known.
`blocks judge PROGRAM FOLDER NAME` reads what the solver wrote, `N.lrat`, and says yes or no. After a yes comes the C, as a function `NAME`.
`blocks ahead` reads loops from its input, and prints for each the C that does many turns of it at once, or why there is none: see `Blocks/Ahead.lean`.
`blocks print PROGRAM NAME` prints the C without any judgement, and `blocks run PROGRAM STATES` says what it has to do: both are for tests. -/
def asked (p : Program) : List (List Ask) :=
  p.loop.parts.map fun | (k, some b) => questions k b p.loop.body | (_, none) => []

/-- What each question is about, in the order of `questions`. Only for messages. -/
def about {Γ : Sig} (k : Nat) (block body : List (Step Γ)) : List String :=
  let b := symSteps false 0 block ({} : Sy Γ)
  let bc := symSteps true 0 block ({} : Sy Γ)
  let pc := (symTurns true body k 0 ({} : Sy Γ)).2
  let p := (symTurns false body k 0 ({} : Sy Γ)).2
  let place (c : Nat × Nat) := s!"mem {c.1} {c.2}"
  ((List.range k).map fun j => s!"the block goes on, and the plain loop leaves in turn i + {j}")
    ++ (vars (bc.var ++ pc.var)).map (fun x => s!"var {x} is not the same after the block")
    ++ (cells (bc.mem ++ pc.mem)).flatMap (fun c => (List.range ((Γ.mem c.1 + 7) / 8)).map fun _ => s!"{place c} is not the same after the block")
    ++ (if b.ret = .const 0 then [] else
      ["the block returns something, and the plain loop doesn't", "the block returns something else"]
        ++ (cells (b.mem ++ p.mem)).map fun c => s!"the block returns the right thing, but {place c} is not the same")
    ++ (vars b.var).map (fun x => s!"the block gives up, but var {x} has changed")
    ++ (cells b.mem).map (fun c => s!"the block gives up, but {place c} has changed")

/-! ## With machine code -/

/-- What was read: a loop, and machine code for it, from the largest blocks on. -/
structure Read where
  p : Program
  code : List (Arm.Code p.Γ × Asm p.Γ × List Nat)

def readAll (text : String) : Except String Read := do
  let (p, more) ← reading program text
  let (codes, _) ← (Arm.codes p.Γ).run more
  let code ← codes.mapM fun c => do
    let (asm, hints, wrote) ← c.kept.mapError (s!"arm64 {c.k}: " ++ ·)
    return (c, ({ asm, hints, early := c.early } : Asm p.Γ), wrote)
  return { p, code }

def Read.full (r : Read) : Full r.p.Γ := { loop := r.p.loop, asms := r.code.map (·.2.1) }

def Read.asks (r : Read) : List (List Ask) := asked r.p ++ r.code.flatMap fun (_, f, _) => [f.asm.enterQs f.hints, f.asm.blockQs f.hints r.p.loop.body]

/-- What the questions about machine code are about, in their order. Only for messages. -/
def aboutAsm {Γ : Sig} (a : Kept Γ) (h : Hints Γ) (body : List (Step Γ)) : List String :=
  let named (s s' : Sy Γ) (what : String) := (vars (s.var ++ s'.var)).flatMap fun x => (Q.apart (lookVar s'.var x) (lookVar s.var x)).map fun _ => s!"var {x} {what}"
  let cell (s s' : Sy Γ) (what : String) := (cells (s.mem ++ s'.mem)).flatMap fun (q, c) =>
    if lookMem s'.mem q c = lookMem s.mem q c then [] else (List.range ((Γ.mem q + 7) / 8)).map fun _ => s!"mem {q} {c} {what}"
  let stays (j : Nat) (s : Sy Γ) (what : String) :=
    let p := symRuns true j h.pre s
    ((List.range a.count).flatMap fun x => (List.range 16).flatMap fun l => (Q.apart (lookTmp s.tmp (a.base + x) l) (lookTmp p.tmp (a.base + x) l)).map fun _ => s!"register {x} is not what it was {what}")
      ++ h.keep.zipIdx.flatMap fun ((n, _), k) => (List.range n).map fun l => s!"keep {k} is not true {what}, in lane {l}"
  let e := a.holds (symRuns true 0 a.enter a.unknown)
  let s := a.before h
  let b := symRuns false 0 a.block s
  let p := symRuns true 0 a.leave s
  let c := a.holds (symRuns true 0 a.block s)
  let pc := (symTurns true body a.k 0 p).2
  let l := symRuns true a.k a.leave c
  named {} (symRuns true 0 a.leave e) "is not the same after `enter` and `leave` with no block between them"
    ++ stays 0 e "after `enter`" ++ (Q.apart (lookTmp e.tmp a.mark 0) (.const 0)).map (fun _ => "the count of blocks")
    ++ (List.range a.k).map (fun j => s!"the block goes on, and the plain loop leaves in turn i + {j}")
    ++ named l pc "is not the same after the block and `leave`" ++ cell l pc "is not the same after the block"
    ++ stays a.k c "after the block" ++ (Q.apart (lookTmp c.tmp a.mark 0) (.op .add (lookTmp s.tmp a.mark 0) (.const 1))).map (fun _ => "the count of blocks")
    ++ (if b.ret = .const 0 then [] else
      ["the block returns something, and the plain loop doesn't", "the block returns something else"]
        ++ cell b (symTurns false body a.k 0 p).2 "is not the same when the block returns")

/-- Does a block change a piece that the loop itself only reads? The proof takes each piece for memory of its own. But two that are only read may be the same one, others may read them meanwhile, and a text lies where
nobody can write. So a block that puts back what was there would still be wrong. -/
def Read.strays (r : Read) : Option String :=
  let into (l : List (Step r.p.Γ)) : List Nat := l.filterMap fun | .store _ _ p _ _ _ => some p | _ => none
  let mine := into r.p.loop.body
  let say (who : String) (l : List Nat) := (l.find? (! mine.contains ·)).map fun p => s!"{who}: the block changes mem {p} 0, and the plain loop only reads there"
  (r.p.loop.parts.findSome? fun (k, b) => say s!"{k}" (into (b.getD [])))
    <|> r.code.findSome? fun (_, f, _) => say s!"arm64 {f.asm.k}" (into (f.asm.enter ++ f.asm.block ++ f.asm.leave))

/-- A rule that needs no solver, if one is broken. -/
def broken {Γ : Sig} (a : Kept Γ) (h : Hints Γ) : Option String :=
  if a.shape h then none
  else if a.block.any fun s => ! s.keeps then some "a block can't set a variable"
  else if ! spare a.reach (reads a.leave) a.block then some "it gives up after it has changed memory, or something that `leave` needs"
  else some "it doesn't have the right shape"

/-- A state in the tests: where to begin, how many turns, the variables, and each piece of memory with its length. -/
partial def states (r : Read) : P (List String) := do
  let p := r.p
  if (← get).isEmpty then return []
  let lo ← num; let n ← num
  let var ← (List.range p.vars).mapM fun _ => num
  let mem ← (List.range p.mems).mapM fun _ => do
    let n ← num
    (List.range n).mapM fun _ => num
  let var := var.toArray; let mem := (mem.map List.toArray).toArray
  let σ : St p.Γ := { var := fun x => BitVec.ofNat _ (var.getD x 0), mem := fun q a => BitVec.ofNat _ ((mem.getD q #[]).getD a 0), len := fun q => (mem.getD q #[]).size, out := .go }
  let τ := r.full.run (fun i x l => BitVec.ofNat _ ((i + 7 * x + l + 1) * 0x9E3779B97F4A7C15F39CC0605CEDC835)) n lo σ
  let vars := fun (first : String) => " ".intercalate (first :: (List.range p.vars).map fun x => s!"{(τ.var x).toNat}")
  let out := match τ.out with | .go => vars "0" | .ret v => s!"1 {v.toNat}" | .stop l => vars s!"{l + 2}"
  let mem := (List.range p.mems).map fun q => " ".intercalate ((List.range (τ.len q)).map fun a => s!"{(τ.mem q a).toNat}")
  return " | ".intercalate (out :: mem) :: (← states r)

def ran (r : Read) (text : String) : Except String (List String) :=
  (·.1) <$> (states r).run ((text.split (·.isWhitespace)).toList.map (·.toString) |>.filter (· ≠ ""))

def Read.print (r : Read) (name : String) : Except String String := do
  let called (j : Nat) := if j = 0 then name else if j < r.code.length then s!"more{j}_{name}" else s!"rest_{name}"
  let loop ← r.p.loop.print (called r.code.length) r.p.vars r.p.mems
  let more ← r.code.zipIdx.reverse.mapM fun ((c, f, wrote), j) => c.print f.asm wrote (j = 0) (j + 1 = r.code.length) (called j) (called (j + 1)) (called r.code.length) r.p.vars r.p.mems
  return loop ++ String.join more

def main (args : List String) : IO UInt32 := do
  let load (file : String) : IO Read := do IO.ofExcept ((readAll (← IO.FS.readFile file)).mapError IO.userError)
  match args with
  | ["ask", file, dir] =>
    let put (n : Nat) (e : String) (q : Q) := IO.FS.writeFile ((dir : System.FilePath) / s!"{n}.{e}") (AIG.toCNF q.bitblast.relabelNat).dimacs
    let r ← load file
    let p := r.p
    if let some why := r.strays then throw (IO.userError why)
    for (_, f, _) in r.code do if let some why := broken f.asm f.hints then throw (IO.userError s!"arm64 {f.asm.k}: {why}")
    let qs := r.asks.flatten
    for ((q, sure), n) in (r.asks.flatMap (settle none)).zipIdx do
      if sure then IO.FS.writeFile ((dir : System.FilePath) / s!"{n}.lrat") "sums" else
        put n "cnf" (Q.and q.known q.wrong)
        put n "alone" q.wrong
    IO.println s!"{qs.length}"
    for (k, b) in p.loop.parts do
      if let some b := b then for l in about k b p.loop.body do IO.println s!"{k}: {l}"
    for (_, f, _) in r.code do for l in aboutAsm f.asm f.hints p.loop.body do IO.println s!"arm64 {f.asm.k}: {l}"
    return 0
  | ["judge", file, dir, name] =>
    let r ← load file
    let p := r.p
    let mut n := 0
    let mut certs := []
    for qs in r.asks do
      certs := certs ++ [← (List.range qs.length).mapM fun m => do
        let f := (dir : System.FilePath) / s!"{n + m}.lrat"
        if ← f.pathExists then IO.FS.readFile f else return ""]
      n := n + qs.length
    let blocks := (asked p).length
    let more := (List.range r.code.length).map fun j => (certs.getD (blocks + 2 * j) [], certs.getD (blocks + 2 * j + 1) [])
    unless r.strays.isNone && r.full.ok (certs.take blocks) more do IO.println "no"; return 1
    IO.println "yes"
    match r.print name with
    | .ok c => IO.print c; return 0
    | .error e => IO.println s!"no C: {e}"; return 3
  | ["print", file, name] =>
    match (← load file).print name with
    | .ok c => IO.print c; return 0
    | .error e => IO.println s!"no C: {e}"; return 3
  | ["run", file, states'] =>
    let all ← IO.ofExcept ((ran (← load file) (← IO.FS.readFile states')).mapError IO.userError)
    IO.println ("\n".intercalate all)
    return 0
  | ["ahead"] =>
    for a in ← IO.ofExcept ((Ahead.answers (← (← IO.getStdin).readToEnd)).mapError IO.userError) do IO.print a
    return 0
  | ["invent", count, seed] =>                                        -- the three below are for `tests/arm.py`
    for (p, s) in Arm.invent count.toNat! seed.toNat!.toUInt64 do IO.println s!"{s.show} {p}"
    return 0
  | ["try", file] =>
    let lines := (← IO.FS.readFile file).splitOn "\n" |>.filter (· ≠ "")
    let tasks := lines.zipIdx.map fun (l, n) => Task.spawn fun _ =>
      let a := (l.splitOn " ").map String.toNat!
      let s : Arm.Setting := { word := a.getD 0 0, ptr := a.getD 1 31, start := a.getD 2 31, idx := a.getD 3 31, bytes := a.getD 4 1 }
      match s.steps with
      | .error e => s!"refused {e}"
      | .ok r =>
        let steps := r.steps.reverse
        " ".intercalate ((List.range (a.getD 5 1)).map fun j => toString ((s.after r steps (1000003 * n + j).toUInt64).foldl Arm.mixIn 14695981039346656037))
    for t in tasks do IO.println t.get
    return 0
  | ["tell", word, ptr, start, idx, bytes, seed] =>
    let s : Arm.Setting := { word := word.toNat!, ptr := ptr.toNat!, start := start.toNat!, idx := idx.toNat!, bytes := bytes.toNat! }
    match s.steps with
    | .error e => IO.println s!"refused {e}"
    | .ok r => IO.println (" ".intercalate ((s.after r r.steps.reverse seed.toNat!.toUInt64).map toString))
    return 0
  | _ => IO.eprintln "blocks ask|judge|print|run PROGRAM …, or blocks ahead"; return 2
