-- @ref LLP 0047.010.002#evidence-before-selection — apply only in
-- the model. Inspect both data and trace at the actual exit.
namespace Faults
open BlockStep Update

def first := sample 1 (0,0) (1,0)
def later := sample 2 (0,0) (1,0)
def upper := sample 2 (0,1) (0,1)

example : Update.Ready first true ∧ Update.Ready later false ∧
    Update.Ready different true ∧ Update.Ready upper true := by
  simp [Update.Ready, Fits, view, View.separated, View.consistent, View.previous, readPair,
    first, later, different, upper, sample, addIndex, Update.union, combine]

def inspect (ws : Words) (s : State) (n : Nat) (pc := 72) :=
  (run ws n pc s).map fun ⟨to,t⟩ =>
    (to,t.valid,t.mem 4,t.mem 5,t.mem 6,t.mem 0,t.mem 1,t.stores.length,(t.v 0).1)

-- Suppress first pass, or erase the distinction between first and later.
example : inspect image first 18 = some (90,true,0,0,0,1,0,2,1) := by rfl
example : inspect (image.set 86 0xf1000949) first 16 =
    some (90,true,0,0,0,0,0,0,1) := by rfl
example : inspect image later 16 = some (90,true,0,0,0,1,0,0,1) := by rfl
example : inspect (image.set 87 0x54000021) later 18 =
    some (90,true,0,0,0,1,0,2,1) := by rfl

-- Without consistency the correct program can also leave stale input.
def stale := {first with x := later.x}
example : Update.Ready stale true := by
  simp [Update.Ready, Fits, view, View.separated, first, later, stale, sample, addIndex]
example : ¬(view stale).consistent := by
  intro h
  have v := congrArg (fun p : Pair => p.1.1) h
  change (0 : Word) = 1 at v
  contradiction
example : inspect image stale 16 = some (90,true,0,0,0,0,0,0,1) := by rfl

-- The only change is high. Uses mask it out of the carried input.
example : inspect image upper 16 = some (90,true,0,1,0,0,1,2,0) := by rfl
example : inspect (image.set 84 (image.getD 82 0)) upper 16 =
    some (90,true,0,0,0,0,1,0,0) := by rfl

-- Same memory addresses and order, different payload. Also exercise
-- the upstream mask, an incorrect destination and OR replaced by XOR.
example : inspect image different 14 = some (90,true,5,0,0,5,0,2,5) := by rfl
example : inspect (image.set 88 0xad004171) different 14 =
    some (90,true,0,0,5,5,0,2,5) := by rfl
example : inspect image different 18 68 = some (90,true,5,0,0,5,0,2,5) := by rfl
example : inspect ((image.set 68 0x4e641c11).set 69 0x4e651c30) different 18 68 =
    some (90,true,0,0,5,1,0,2,1) := by rfl
example : inspect (image.set 72 0x8b080c8b) different 14 =
    some (90,true,0,0,0,5,0,2,5) := by rfl
example : inspect (image.set 75 0x6e261e00) different 14 =
    some (90,true,5,0,0,4,0,2,4) := by rfl
example : run (image.take 89) 14 72 different = none := by rfl
example : step 72 0 different = none := by rfl

-- Equivalent swap of two independent ORs must still admit all paths.
def reordered := (image.set 75 (image.getD 76 0)).set 76 (image.getD 75 0)
example : Transition reordered 72 90 true :=
  conditionalStep (by intro; exact ⟨rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩)

-- Earlier examples name selected values for readability. A lost
-- change, clobbered carry or damaged live register must still differ
-- under the complete, unprojected exit specification.
def agrees (ws : Words) (s : State) (n : Nat) :=
  value ws n 72 s = some (effect s (row s) 90 (Update.writes s true (row s)))

theorem wrong {ws s n} (f : Exit → Word) (x y : Word)
    (got : (value ws n 72 s).map f = some x)
    (want : f (effect s (row s) 90 (Update.writes s true (row s))) = y)
    (ne : x ≠ y) : ¬ agrees ws s n := by
  intro h
  unfold agrees at h
  rw [h,Option.map_some,want] at got
  exact ne (Option.some.inj got.symm)

example : agrees image different 14 := by rfl
example : ¬ agrees (image.set 79 (image.getD 80 0)) different 14 :=
  wrong (fun e => e.2.1.changed.1.1) 0 5 rfl rfl (by decide)
example : ¬ agrees (image.set 75 0x6e261e00) different 14 :=
  wrong (fun e => e.2.1.nextRow.1.1) 4 5 rfl rfl (by decide)
example : ¬ agrees (image.set 86 0xf1000548) later 16 :=
  wrong (fun e => e.2.1.saved.getD 8 0) 1 0 rfl rfl (by decide)
example : ¬ agrees (image.set 88 0xad004171) different 14 :=
  wrong (fun e => e.2.1.memory 4) 0 5 rfl rfl (by decide)

-- Separate base errors from substituting a different index.
def secondRow := { different with x := set different.x 8 4 }
example : Update.Ready secondRow true := by
  simp [Update.Ready, Fits, view, View.separated, secondRow, different, sample,
    addIndex, BlockStep.set]
example : agrees image secondRow 14 := by rfl
example : ¬ agrees (image.set 72 0x8b070cab) secondRow 14 :=
  wrong (fun e => e.2.1.memory 8) 0 5 rfl rfl (by decide)

-- A scratch register chosen inside a preserved vector cannot disappear
-- merely because the solver does not use it again.
def clobber := ((image.set 81 0x4eb31e48).set 82 0x4e083d09).set 84 0x4e183d09
example : ¬ agrees clobber different 14 :=
  wrong (fun e => e.2.1.saved.getD 11 0) 5 0 rfl rfl (by decide)

-- The search rejects a witness on fuel exhaustion. On these faults
-- it instead rules out every possible step count in the closed model.
example : ¬ Transition (image.set 86 0xf1000949) 72 90 true := by
  intro h
  exact refute 32 (returns 90 0 1) rfl rfl (h first)
example : ¬ Transition (image.set 84 (image.getD 82 0)) 72 90 true := by
  intro h
  exact refute 32 (returns 90 5 1) rfl rfl (h upper)
example : ¬ Transition (image.set 72 0x8b080c8b) 72 90 true := by
  intro h
  exact refute 32 (returns 90 4 5) rfl rfl (h different)
example : ¬ Transition (image.set 72 0x8b070cab) 72 90 true := by
  intro h
  exact refute 32 (returns 90 8 5) rfl rfl (h secondRow)
example : ¬ Transition clobber 72 90 true := by
  intro h
  exact refute 32 (fun e => e.1 == 90 && e.2.1.saved.getD 11 0 == 0) rfl rfl (h different)
example : ¬ Normal ((image.set 68 0x4e641c11).set 69 0x4e651c30) 68 90 101 true := by
  intro h
  have ok : Update.Ready different true := by
    simp [Update.Ready, Fits, view, View.separated, different, sample, addIndex]
  exact refute 32 (returns 90 4 5) rfl rfl ((h different ok).1 rfl)

end Faults

-- Even a valid schedule cannot be entered halfway from a different block.
def jumped := graph.modify 138 fun s =>
  { s with op := { s.op with edges := [(88,[])] } }
example : !(singleEntry jumped 72 90) := by decide +kernel
example : !(matchesTargets (image.set 100 0x17fffff4) graph) := by decide +kernel
example : !(matchesTargets image jumped) := by decide +kernel
