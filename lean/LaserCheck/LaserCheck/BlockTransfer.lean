import LaserCheck.CallerModel

-- @ref LLP 0049.003#proposed-test — transfer an existing proof across
-- two numeric images. No local named register or listing is trusted.
namespace Laser.Values.Block
open Arm

-- A segment must run exactly the indicated number of instructions.
-- Stopping early is invalid here, even for a successful outer return.
def run (code : List Op) (acc : Access) : Nat → Link → State → Link × State
  | 0, pc, s => (pc,s)
  | n+1, .target pc, s =>
    match code[pc]? with
    | none => (.unknown,s)
    | some op =>
      let (to,t) := step acc pc s op
      run code acc n to t
  | _+1, _, s => (.unknown,s)

theorem splitRun {code acc out want len pc s to t fuel}
    (steps : run code acc len pc s = (to,t)) (valid : to ≠ .unknown) :
    meets code acc out want fuel pc s ↔
      len ≤ fuel ∧ meets code acc out want (fuel-len) to t := by
  induction len generalizing fuel pc s with
  | zero =>
    simp [run] at steps
    rcases steps with ⟨rfl,rfl⟩
    simp
  | succ n ih =>
    cases pc with
    | unknown | outside => simp [run] at steps; exact (valid steps.1.symm).elim
    | target i =>
      cases h : code[i]? with
      | none =>
          simp [run,h] at steps
          exact (valid steps.1.symm).elim
      | some op =>
          simp only [run,h] at steps
          cases fuel with
          | zero => simp [meets]
          | succ k =>
              simp only [meets,h,Nat.succ_le_succ_iff,Nat.succ_sub_succ_eq_sub]
              exact ih steps

theorem moreFuel {code acc out want fuel pc s larger}
    (ok : meets code acc out want fuel pc s) (le : fuel ≤ larger) :
    meets code acc out want larger pc s := by
  induction fuel generalizing pc s larger with
  | zero =>
    cases pc <;> simp [meets] at ok ⊢
    exact ok
  | succ n ih =>
    cases larger with
    | zero => omega
    | succ k =>
        cases pc with
        | outside => exact ok
        | unknown => exact ok
        | target i =>
          cases h : code[i]? with
          | none => simp [meets,h] at ok
          | some op =>
            simp only [meets,h] at ok ⊢
            exact ih ok (by omega)

abbrev Pins := List (Nat × Nat)

structure Span where
  oldPC : Nat
  newPC : Nat
  before : Nat
  after : Nat
  dead : List Nat
  deriving Repr, DecidableEq

def Span.live (b : Span) (pins : Pins) := pins.filter fun p => p.1 ∉ b.dead

def agree (pins : Pins) (s t : State) :=
  s.lr = .outside ∧ t.lr = .outside ∧ s.h = t.h ∧ (s.ok → t.ok) ∧
    ∀ p ∈ pins, s.x p.1 = t.x p.2

def next (plan : List Span) (pins : Pins) (oldOut newOut : Nat) :
    Link × State → Link × State → Prop
  | (.outside,s), (.outside,t) => (s.ok → t.ok) ∧ s.h = t.h ∧ s.x oldOut = t.x newOut
  | (.target i,s), (.target j,t) =>
      ∃ b ∈ plan, b.oldPC = i ∧ b.newPC = j ∧ agree (b.live pins) s t
  | _, _ => False

theorem beginAt {plan pins oldOut newOut s t}
    (entry : ∃ b ∈ plan, Span.oldPC b = 0 ∧ b.newPC = 0) (init : agree pins s t) :
    next plan pins oldOut newOut (.target 0,s) (.target 0,t) := by
  obtain ⟨b,mem,a,c⟩ := entry
  obtain ⟨l,r,h,o,regs⟩ := init
  exact ⟨b,mem,a,c,l,r,h,o,fun p yes => regs p (List.mem_filter.mp yes).1⟩

-- @ref LLP 0049.005#revision — the replacement can take one
-- more step on just one successor, still within the original cost.
-- The universal quantifier outside the choice covers both arms.
def checks (old new : List Op) (plan : List Span) (pins : Pins) (oldOut newOut : Nat) :=
  ∀ b ∈ plan, 0 < b.after ∧ b.after ≤ b.before ∧
    ∀ (acc : Access) (s t : State), agree (b.live pins) s t →
      next plan pins oldOut newOut
        (run old acc b.before (.target b.oldPC) s)
        (run new acc b.after (.target b.newPC) t) ∨
      b.after + 1 = b.before ∧ next plan pins oldOut newOut
        (run old acc b.before (.target b.oldPC) s)
        (run new acc (b.after+1) (.target b.newPC) t)

theorem simulate {old new plan pins oldOut newOut acc want}
    (proof : checks old new plan pins oldOut newOut)
    {fuel pc s dest t}
    (paired : next plan pins oldOut newOut (pc,s) (dest,t))
    (source : meets old acc oldOut want fuel pc s) :
    meets new acc newOut want fuel dest t := by
  induction fuel using Nat.strongRecOn generalizing pc s dest t with
  | ind fuel ih =>
    cases pc <;> cases dest <;> simp only [next] at paired <;> try contradiction
    · rw [meets] at source ⊢
      exact ⟨paired.1 source.1, by rw [← paired.2.1,← paired.2.2]; exact source.2⟩
    · obtain ⟨b,mem,rfl,rfl,same⟩ := paired
      obtain ⟨progress,cost,block⟩ := proof b mem
      have pick : ∃ k, 0 < k ∧ k ≤ b.before ∧ next plan pins oldOut newOut
          (run old acc b.before (.target b.oldPC) s)
          (run new acc k (.target b.newPC) t) := by
        rcases block acc s t same with path | ⟨eq,path⟩
        · exact ⟨_,progress,cost,path⟩
        · exact ⟨b.after+1,by omega,by omega,path⟩
      obtain ⟨k,_,bound,path⟩ := pick
      generalize left : run old acc b.before (.target b.oldPC) s = a at path
      generalize right : run new acc k (.target b.newPC) t = c at path
      obtain ⟨l,u⟩ := a
      obtain ⟨r,v⟩ := c
      have validL : l ≠ .unknown := by
        intro bad
        subst l
        cases r <;> contradiction
      have validR : r ≠ .unknown := by
        intro bad
        subst r
        cases l <;> contradiction
      obtain ⟨fits,rest⟩ := (splitRun left validL).mp source
      apply (splitRun right validR).mpr
      refine ⟨by omega,?_⟩
      exact moreFuel (ih _ (show fuel-b.before < fuel by omega) path rest) (by omega)

def initial (p : Problem) (a : Args) (h : Heap) (x : File) (z : Bool) : State :=
  ⟨p.entry.foldl (load a) x,h,z,.outside,.unknown,True⟩

-- Choose the old arbitrary scratch to agree with the new live-in values.
-- This transfer does not assume anything about the new scratch file.
def assigns (p q : Problem) (pins : Pins) :=
  ∀ a h x z, ∃ y, agree pins (initial p a h y z) (initial q a h x z)

structure Evidence (p q : Problem) (pins : Pins) (plan : List Span) : Prop where
  modes : p.modes = q.modes
  same : p.source = q.source
  registers : q.layout
  bind : assigns p q pins
  start : ∃ b ∈ plan, b.oldPC = 0 ∧ b.newPC = 0
  programs : ∃ old new, decode p.words = some old ∧ decode q.words = some new ∧
      checks old new plan pins p.output q.output

theorem transfer {p q pins plan pre}
    (verified : ClaimWhere p pre) (change : Evidence p q pins plan) :
    ClaimWhere q pre := by
  obtain ⟨_,code,h,body⟩ := verified
  obtain ⟨old,new,d,e,matchesCode⟩ := change.programs
  rw [h] at d
  cases d
  refine ⟨change.registers,new,e,?_⟩
  intro a valid heap x flag
  obtain ⟨y,bound⟩ := change.bind a heap x flag
  have before := body a valid heap y flag
  rw [← change.modes, ← change.same]
  exact simulate matchesCode (show next plan pins p.output q.output
    (.target 0,initial p a heap y flag) (.target 0,initial q a heap x flag)
    from beginAt change.start bound) before

theorem connected {p q pins plan f spec}
    (verified : Caller.Connected p f spec) (change : Evidence p q pins plan) :
    Caller.Connected q f spec := by
  obtain ⟨same,live,safe,_,code,h,outer⟩ := verified
  obtain ⟨old,new,d,e,matchesCode⟩ := change.programs
  rw [h] at d
  cases d
  refine ⟨same,live,change.modes ▸ safe,change.registers,new,e,?_⟩
  intro v valid scalars heap x flag
  have route := same v.len valid.1 scalars
  rw [route]
  cases call : spec v.len scalars with
  | trap =>
    have ok := safe _ valid.1 scalars
    rw [route,call] at ok
    exact False.elim ok
  | stop _ => rfl
  | enter vs =>
    let a := Caller.args v vs
    obtain ⟨y,bound⟩ := change.bind a heap x flag
    have before := outer v valid scalars heap y flag
    rw [route,call] at before
    simp only [Caller.meets, Caller.returns] at before ⊢
    rw [← change.modes, ← change.same]
    exact simulate matchesCode (show next plan pins p.output q.output
      (.target 0,initial p a heap y flag) (.target 0,initial q a heap x flag)
      from beginAt change.start bound) before

-- Hints only. Match entry and each condition's two successors in
-- listing order. Follow private calls until a condition or outer return.
-- A malformed hint must still prove every field of Evidence.
def starts (code : List Op) : List Nat :=
  (0 :: (code.zipIdx.flatMap fun (op,i) => match op with
    | .cbz _ dst | .cond _ dst => [i+1,dst]
    | _ => [])).eraseDups

def distance (code : List Op) : Nat → Nat → Link → Link → Nat
  | 0, _, _, _ => 0
  | n+1, i, lr, save =>
    match code[i]? with
    | none => 0
    | some op => 1 + match op with
      | .cbz .. | .cond .. => 0
      | .call j => distance code n j (.target (i+1)) save
      | .save => distance code n (i+1) lr lr
      | .restore => distance code n (i+1) save save
      | .ret => match lr with
        | .target j => distance code n j lr save
        | _ => 0
      | _ => distance code n (i+1) lr save

def reads : Op → List Nat
  | .copy _ a | .addImm _ a _ | .narrow _ a | .dec _ a | .cbz a _ | .load _ a _ => [a]
  | .store a b | .add _ a b | .xor64 _ a b => [a,b]
  | _ => []

-- Registers overwritten before use or discarded on a straight-line return.
-- Forgetting too many makes the next universal proof harder.
def dead (atExit : List Nat) : List Op → List Nat
  | [] => []
  | op::rest =>
    let ds := match op with
      | .mov d _ | .copy d _ | .addImm d _ _ | .narrow d _ | .add d _ _ | .xor64 d _ _
      | .load d _ _ | .dec d _ => d :: dead atExit rest
      | .store .. | .save | .restore => dead atExit rest
      | .ret => atExit
      | _ => []
    ds.filter fun i => i ∉ reads op

-- A branch which moved one step earlier can leave an extra
-- instruction at its fallthrough. Try including it in the previous
-- span. This hint has no authority to skip a state or edge.
def falls (code : List Op) (pc : Nat) : Bool :=
  match pc with
  | 0 => false
  | i+1 => match code[i]? with
    | some (.cbz ..) | some (.cond ..) => true
    | _ => false

def propose (old new : List Op) (out : Nat) : List Span :=
  let atExit := (old.flatMap reads).eraseDups.erase out
  (starts old).zipWith (fun i j =>
    let before := distance old old.length i .outside .unknown
    let after := distance new new.length j .outside .unknown
    let k := if falls old i && falls new j && after == before+1 then j+1 else j
    ⟨i,k,before,distance new new.length k .outside .unknown,
         dead atExit (old.drop i)⟩) (starts new)

def rename (pins : Pins) (i : Nat) :=
  ((pins.find? fun pair => pair.1 == i).getD (i,i)).2

def image (p : Problem) := (decode p.words).getD []

def bindings (p : Problem) (moves : Pins) : Pins :=
  (p.output :: (image p).flatMap reads).eraseDups.map fun i => (i, rename moves i)

theorem build {p q : Problem} (pins : Pins)
    (modes : p.modes = q.modes) (source : p.source = q.source) (layout : q.layout)
    (entry : assigns p q pins)
    (left : decode p.words = some (image p)) (right : decode q.words = some (image q))
    (start : ∃ b ∈ propose (image p) (image q) p.output, b.oldPC = 0 ∧ b.newPC = 0)
    (ok : checks (image p) (image q) (propose (image p) (image q) p.output) pins p.output q.output) :
    Evidence p q pins (propose (image p) (image q) p.output) :=
  ⟨modes,source,layout,entry,start,image p,image q,left,right,ok⟩

theorem commute (a b c : Word) : a + (b + c) = b + (a + c) := by
  rw [← BitVec.add_assoc, BitVec.add_comm a b, BitVec.add_assoc]

-- Derive candidate spans from the two decoded images. Simplification
-- checks the symbolic entry, then every span under arbitrary registers.
macro "check_blocks " p:ident q:ident m:ident : tactic =>
  `(tactic| (
    generalize pairs : bindings $p $m = pins
    cbv at pairs
    rw [←pairs]
    clear pairs
    refine build _ rfl rfl (by decide +kernel) ?_ ?_ ?_ ?_ ?_
    · intro a h x z
      refine ⟨fun i => x (rename $m i),?_⟩
      unfold initial $p $q $m
      simp [agree,rename,load,put]
    · decide +kernel
    · decide +kernel
    · generalize h : propose _ _ _ = spans
      cbv at h
      rw [←h]
      simp
    · generalize h : propose _ _ _ = spans
      generalize left : image $p = old
      generalize right : image $q = new
      cbv at h left right
      rw [←h,←left,←right]
      simp [checks]
      clear h left right
      repeat' apply And.intro
      all_goals
        intro ac s t rel
        simp [Span.live,agree] at rel
        unfold $p $q
        simp_all [run,step,State.set,put,next,BitVec.add_assoc,BitVec.add_comm,commute]
      all_goals split <;> simp [Span.live,agree] <;>
        simp_all [put,BitVec.add_assoc,BitVec.add_comm,commute]))

end Laser.Values.Block
