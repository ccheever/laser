import LaserCheck.RegionPlacement

-- @ref LLP 0047.010.004#revision — check a direct image against a
-- charged expansion. Addresses below are relative word indices.
namespace Laser.RegionCredits
namespace Private
open Placement

structure Routine where
  base : Nat
  size : Nat
  inputs : Nat
  writes : Nat
  tags : List Nat
  results : List Nat
  defined : List Nat

structure Call where
  save : Nat
  routine : Nat
  requested : List Nat

structure Layout where
  pc : List Nat
  routines : List Routine
  calls : List Call
  live : List Nat

def flags : Nat := 15 <<< 48

-- x17 and x30 are separate link state. No ordinary instruction
-- admitted by this decoder reads or writes either of them.
def useDef (w outputs : Nat) : Option (Nat × Nat) := do
  let (r,d) ← effects w outputs
  let cond := w &&& 0xff00001c == 0x54000000
  let set := compareW w || w &&& 0xffc0001f == 0x3100001f || w &&& 0xffc00000 == 0xf1000000
  return (if cond then bit (49 + bits w 1 1) else r, if set then d ||| flags else d)

def registerOnly (w : Nat) :=
  w != 0xd65f03c0 && w != 0xaa1e03f1 && w != 0xaa1103fe &&
  (w &&& 0xfc000000) != 0x94000000 &&
  (match scalarOperands w with
   | some (.access ..) => false
   | _ => true) &&
  (match decodeVector w with
   | some (.tuple ..) | some (.single ..) | some (.pairQ ..) => false
   | _ => true)

def span (w : Nat) :=
  if w &&& 0xfc000000 == 0x14000000 then 26
  else if w &&& 0x7e000000 == 0x36000000 then 14
  else if w &&& 0x7e000000 == 0x34000000 || w &&& 0xff00001c == 0x54000000 then 19
  else 0

def jump (w pc n : Nat) := (pc : Int) + signed (bits w (if n == 26 then 0 else 5) n) n

def next (w pc : Nat) : List Nat :=
  let n := span w
  if n == 0 then [pc+1] else
  let target := (jump w pc n).toNat
  if n == 26 then [target] else [target,pc+1]

-- Compare the declared effects with the decoded body. The read set
-- depends on the claimed definite writes, checked on every edge below.
def inferred (linked : Words) (r : Routine) : Nat × Nat :=
  (List.range r.size).foldl (fun acc i =>
    let (read,write) := (useDef (linked.getD (r.base+i) 0) 0).getD (0,0)
    let before := r.defined.getD i 0
    (acc.1 ||| (read ^^^ (read &&& before)), acc.2 ||| write)) (0,0)

-- Reconstruct the exact meet. An omitted definite write could
-- otherwise make a scratch register look like a required input.
def incoming (linked : Words) (r : Routine) : List (Option Nat) :=
  (List.range r.size).foldl (fun prior i =>
    let pc := r.base+i
    let w := linked.getD pc 0
    let after := r.defined.getD i 0 ||| ((useDef w 0).getD (0,0)).2
    (next w pc).foldl (fun xs to =>
      xs.modify (to-r.base) fun old => some (old.getD after &&& after)) prior)
    (some 0 :: List.replicate r.size none)

-- A definite-write certificate is local to a physical routine.
-- Require a subset on every edge, so a write on one branch alone
-- cannot justify an edit result at the common return.
def summary (p : Placement) (linked : Words) (r : Routine) : Bool :=
  r.size > 0 && r.base + r.size < linked.length &&
  linked[r.base + r.size]? == some 0xd65f03c0 &&
  r.defined.length == r.size+1 && r.defined[0]? == some 0 &&
  p.unique r.tags && p.unique r.results && !r.results.isEmpty &&
  r.results.all (fun t => t ≥ 64 && r.tags.contains t) &&
  incoming linked r == r.defined.map some &&
  inferred linked r == (r.inputs,r.writes) &&
  vectorFits (regs r.tags) r.inputs &&
  (regs r.tags ||| flags) == (r.inputs ||| r.writes ||| flags) &&
  vectorFits (r.defined.getD r.size 0) (regs r.results) &&
  (List.range r.size).all fun i =>
    let pc := r.base+i
    let w := linked.getD pc 0
    let before := r.defined.getD i 0
    registerOnly w && (useDef w 0).any fun ⟨read,write⟩ =>
      vectorFits (before ||| r.inputs) read && vectorFits r.writes write &&
      (next w pc).all fun to =>
        pc < to && to ≤ r.base + r.size &&
        vectorFits (before ||| write) (r.defined.getD (to-r.base) 0)

-- The legacy effect proof knows the expanded graph. Include flags
-- in this check and require every live successor value to be
-- accounted for, before using the continuation's live mask.
def carried (l : Layout) (p : Placement) (ws : Words) (code : List Site) :=
  l.live.length == ws.length && code.length == ws.length &&
  ws.zipIdx.all fun ⟨w,i⟩ =>
    let before := l.live.getD i 0
    (useDef w (regs p.results)).any fun ⟨read,write⟩ =>
      vectorFits before read && code[i]?.any fun s =>
        s.op.edges.all fun e => e.1 < code.length &&
          vectorFits (before ||| write) (l.live.getD e.1 0)

def finish (l : Layout) (c : Call) :=
  c.save + (l.routines[c.routine]?.map Routine.size).getD 0 + 3

def outside (l : Layout) (i : Nat) :=
  l.calls.all fun c => i ≤ c.save || finish l c < i

def root (l : Layout) (i : Nat) :=
  l.calls.all fun c => i ≤ c.save+1 || finish l c ≤ i

def addr (l : Layout) (i : Nat) := l.pc.getD i l.pc.length

-- Match an ordinary caller step, including the untaken edge.
def ordinary (l : Layout) (ws linked : Words) (i : Nat) :=
  let a := addr l i
  let w := ws.getD i 0
  let u := linked.getD a 0
  let n := span w
  let fall := i+1 < ws.length && outside l (i+1) && addr l (i+1) == a+1
  if n == 0 then w == u && (w == 0xd65f03c0 || fall) else
  let d := jump w i n
  let mask := (2^n - 1 : Nat) <<< (if n == 26 then 0 else 5)
  d ≥ 0 && d.toNat < ws.length && outside l d.toNat &&
    (u ||| mask) == (w ||| mask) && jump u a n == (addr l d.toNat : Int) &&
    (n == 26 || fall)

-- A link is not one of the ordinary scalar or vector cells.
-- The BL writes this site's next word, including on a second
-- invocation of exactly the same physical routine.
def link (linked : Words) (save base stop restore : Nat) :=
  let bl := linked.getD (save+1) 0
  linked[save]? == some 0xaa1e03f1 &&
    bl &&& 0xfc000000 == 0x94000000 && jump bl (save+1) 26 == (base : Int) &&
    linked[stop]? == some 0xd65f03c0 &&
    restore == save+2 && linked[restore]? == some 0xaa1103fe

def instanceOK (l : Layout) (p : Placement) (ws linked : Words) (c : Call) :=
  l.routines[c.routine]?.any fun r =>
    let s := c.save
    let f := finish l c
    let a := addr l s
    c.requested == r.results && f+1 < ws.length &&
    [s,s+1,f-1,f].all (fun i => ws[i]? == some 0x14000001) &&
    addr l (s+1) == a+1 && addr l (f-1) == r.base+r.size &&
    link linked a r.base (r.base+r.size) (addr l f) &&
    addr l (f+1) == addr l f+1 && outside l (f+1) &&
    vectorFits (regs r.results) (r.writes &&& l.live.getD (f+1) 0) &&
    (List.range r.size).all fun k =>
      let i := s+2+k
      let w := ws.getD i 0
      addr l i == r.base+k && linked[r.base+k]? == some w &&
      (useDef w 0).any fun ⟨read,write⟩ =>
        r.tags.all fun t => !((read ||| write).testBit (t%64)) || p.namedAt i (t%64) == t

def valid (l : Layout) (p : Placement) (ws linked : Words) (code : List Site) : Bool :=
  let sites := List.range ws.length
  let main := (sites.filter (root l)).map (addr l)
  let bodies := l.routines.flatMap fun r => (List.range (r.size+1)).map (r.base+·)
  !l.calls.isEmpty && l.pc.length == ws.length && linked.length ≤ ws.length &&
  linked.all (· < 2^32) && main ++ bodies == List.range linked.length &&
  l.calls.Pairwise (fun a b => finish l a < b.save) &&
  l.routines.zipIdx.all (fun ⟨r,i⟩ => summary p linked r && l.calls.any (·.routine == i)) &&
  carried l p ws code &&
  sites.all (fun i => !(outside l i) || l.calls.any (·.save == i) || ordinary l ws linked i) &&
  l.calls.all (instanceOK l p ws linked)

-- Link addresses are word indices. These are the four steps at the
-- boundary, with the body's data operations projected away. The body
-- is checked separately by summary and cannot name either link cell.
structure Links where
  pc : Nat
  saved : Nat
  lr : Nat

def transfer (ws : Words) (s : Links) : Option Links :=
  let w := ws.getD s.pc 0
  if w == 0xaa1e03f1 then some ⟨s.pc+1, s.lr, s.lr⟩
  else if w &&& 0xfc000000 == 0x94000000 then
    some ⟨(jump w s.pc 26).toNat, s.saved, s.pc+1⟩
  else if w == 0xd65f03c0 then some ⟨s.lr, s.saved, s.lr⟩
  else if w == 0xaa1103fe then some ⟨s.pc+1, s.saved, s.saved⟩
  else none

def Returns (ws : Words) (save base stop restore after : Nat) : Prop :=
  ∀ incoming scratch,
    transfer ws ⟨save, scratch, incoming⟩ = some ⟨save+1,incoming,incoming⟩ ∧
    transfer ws ⟨save+1,incoming,incoming⟩ = some ⟨base,incoming,restore⟩ ∧
    transfer ws ⟨stop,incoming,restore⟩ = some ⟨restore,incoming,restore⟩ ∧
    transfer ws ⟨restore,incoming,restore⟩ = some ⟨after,incoming,incoming⟩

theorem returnsAt {ws save base stop restore after}
    (ok : link ws save base stop restore) (fall : after = restore+1) :
    Returns ws save base stop restore after := by
  simp only [link, Bool.and_eq_true, beq_iff_eq] at ok
  obtain ⟨⟨⟨⟨⟨store,call⟩,target⟩,ret⟩,site⟩,load⟩ := ok
  have ne : ws.getD (save+1) 0 ≠ 0xaa1e03f1 := by
    intro eq
    rw [eq] at call
    contradiction
  have word : ∀ i w, ws[i]? = some w → ws.getD i 0 = w := by
    intro i w h
    simp [List.getD, h]
  intro incoming scratch
  simp only [transfer, word _ _ store, call, target, word _ _ ret, word _ _ load, beq_iff_eq]
  simp only [ne, ↓reduceIte, Int.toNat_natCast, fall]
  simp [← site]

-- The abstract machine tracks word offsets and two link cells.
-- Project ordinary register operations away after decoding. Every
-- conditional may go either way. This proves control for arbitrary
-- decisions, without assuming anything about flag or data values.
def chooseNext (w pc : Nat) (taken : Bool) : Nat :=
  let n := span w
  if n == 0 then pc+1 else if n == 26 || taken then (jump w pc n).toNat else pc+1

theorem choice (w pc : Nat) (taken : Bool) :
    chooseNext w pc taken ∈ next w pc := by
  unfold chooseNext next
  by_cases h : span w = 0
  · simp [h]
  by_cases b : span w = 26
  · simp [b]
  cases taken <;> simp [h,b]

def through (ws : Words) (stop : Nat) (branch : Nat → Bool) : Nat → Links → Option Links
  | 0, s => if s.pc == stop then some s else none
  | fuel + 1, s =>
    if s.pc == stop then some s else
    let w := ws.getD s.pc 0
    if registerOnly w && (useDef w 0).isSome then
      through ws stop branch fuel { s with pc := chooseNext w s.pc (branch s.pc) }
    else none

theorem reachesExit {p ws r} (good : summary p ws r)
    (branch : Nat → Bool) (saved lr : Nat) :
    ∀ fuel pc, r.base ≤ pc → pc ≤ r.base+r.size → r.base+r.size ≤ pc+fuel →
    through ws (r.base+r.size) branch fuel ⟨pc,saved,lr⟩ =
      some ⟨r.base+r.size,saved,lr⟩ := by
  simp only [summary, Bool.and_eq_true] at good
  intro fuel
  induction fuel with
  | zero =>
    intro pc _ hi budget
    have eq : pc = r.base+r.size := by omega
    simp [through, eq]
  | succ n ih =>
    intro pc lo hi budget
    by_cases last : pc = r.base+r.size
    · simp [through, last]
    have site := List.all_eq_true.mp good.2 (pc-r.base) (List.mem_range.mpr (by omega))
    rw [show r.base + (pc-r.base) = pc by omega] at site
    simp only [Bool.and_eq_true] at site
    have allowed := site.1
    cases decoded : useDef (ws.getD pc 0) 0 with
    | none => rw [decoded] at site; simp at site
    | some rw =>
      simp only [decoded, Option.any_some, Bool.and_eq_true] at site
      have edge := List.all_eq_true.mp site.2.2 _ (choice _ _ (branch pc))
      simp only [Bool.and_eq_true, decide_eq_true_eq] at edge
      simp only [through, beq_iff_eq, last, ↓reduceIte, allowed, decoded, Option.isSome_some,
        Bool.and_self]
      exact ih _ (by omega) (by omega) (by omega)

def runCall (ws : Words) (r : Routine) (save : Nat)
    (branch : Nat → Bool) (incoming scratch : Nat) : Option Links := do
  let s ← transfer ws ⟨save,scratch,incoming⟩
  let entry ← transfer ws s
  let leave ← through ws (r.base+r.size) branch r.size entry
  let back ← transfer ws leave
  transfer ws back

def AllReturn (l : Layout) (linked : Words) :=
  ∀ c ∈ l.calls, ∃ r, l.routines[c.routine]? = some r ∧
    ∀ branch incoming scratch,
      runCall linked r (addr l c.save) branch incoming scratch =
        some ⟨addr l (finish l c+1),incoming,incoming⟩

theorem returnsToCaller {l p ws linked code} (ok : valid l p ws linked code) :
    AllReturn l linked := by
  intro c mem
  simp only [valid, Bool.and_eq_true] at ok
  have one := List.all_eq_true.mp ok.2 c mem
  simp only [instanceOK] at one
  cases found : l.routines[c.routine]? with
  | none => simp [found] at one
  | some r =>
    simp only [found, Option.any_some, Bool.and_eq_true] at one
    refine ⟨r, rfl, ?_⟩
    intro branch incoming scratch
    have pair : (r,c.routine) ∈ l.routines.zipIdx := by
      exact List.mem_zipIdx_iff_getElem?.mpr found
    have checked := List.all_eq_true.mp ok.1.1.1.2 _ pair
    simp only [Bool.and_eq_true] at checked
    have pass := reachesExit checked.1 branch incoming (addr l (finish l c))
      r.size r.base (by omega) (by omega) (by omega)
    obtain ⟨store,call,ret,load⟩ :=
      returnsAt one.1.1.1.1.2 (beq_iff_eq.mp one.1.1.1.2) incoming scratch
    simp [runCall, store, call, pass, ret, load]

end Private
end Laser.RegionCredits
