-- @ref LLP 0049.017.011#moving-data-across-branches
import BlockTree

namespace ArmBlock.Region
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

inductive Reason where
  | sourceIncomplete
  | targetIncomplete
  | different
  deriving DecidableEq, Repr

-- Locate the obligation even when neither side finished exploring.
-- Only structurally identical, fully decoded trees discharge it here.
def compare (a b : Option Tree) : Option Reason :=
  match a,b with
  | none,_ => some .sourceIncomplete
  | _,none => some .targetIncomplete
  | some x,some y => if x = y then none else some .different

def terminal (l : Words) (i : Nat) :=
  match fetch l i with
  | some .ret | some (.output64 ..) => true
  | _ => false

def pending (l r : Words) (ps : Ports) (n : Nat) :=
  ps.filterMap fun (i,j) =>
    if terminal l i then none else
    (compare (tree (Path.decodeAll l) (source ps) n i)
      (tree (Path.decodeAll r) (target ps) n j)).map (i,j,·)

theorem certify {l r : Words} {ps : Ports} {n : Nat}
    (unique : (ps.map Prod.fst).Nodup)
    (rest : ∀ p ∈ pending l r ps n, subgraph l r ps p.1 p.2.1 n) : Valid l r ps := by
  refine ⟨unique,?_⟩
  intro i j atPort
  by_cases live : terminal l i = true
  · left
    intro op f
    unfold terminal at live
    rw [f] at live
    cases op <;> first | contradiction | exact fun _ _ => ⟨rfl,rfl⟩
  right
  have present : (i,j) ∈ ps := by
    obtain ⟨a,b,h,_⟩ := List.lookup_eq_some_iff.mp atPort
    rw [h]; simp
  refine ⟨n,n,reduce ?_⟩
  cases h : compare (tree (Path.decodeAll l) (source ps) n i)
      (tree (Path.decodeAll r) (target ps) n j) with
  | some reason =>
    refine rest (i,j,reason) ?_
    apply List.mem_filterMap.mpr
    exact ⟨(i,j),present,by simp [live,h]⟩
  | none =>
    unfold subgraph
    unfold compare at h
    split at h <;> try contradiction
    rename_i x y a b
    split at h <;> try contradiction
    rename_i eq
    rw [a,b,eq]
    exact fun _ _ _ p => p

-- Normalize the order of independent register updates. No equation
-- permits a load or a store to see a different address or value.
theorem ordered {α : Type} (i a b : Nat) (x y z : α) (lt : a < b) :
    (if i = b then y else if i = a then x else z) =
    (if i = a then x else if i = b then y else z) := by
  by_cases h : i = b
  · simp [h,show b ≠ a by omega]
  · simp [h]

macro "compare_blocks" : tactic => `(tactic| (
  unfold subgraph
  conv in tree _ _ _ _ => cbv
  conv in tree _ _ _ _ => cbv
  intro e s post
  simp (config := {maxSteps := 250000}) (disch := decide) [Tree.run,Path.step,Path.change,Path.ordinary,next,exec,Addr.get,
    State.low,State.flags,State.set,State.vec,Operand.get,clip,ordered]))

macro "align_blocks " bound:num : tactic => `(tactic| (
  apply ArmBlock.Region.certify (n:=$bound)
  · decide +kernel
  conv in pending _ _ _ _ => cbv
  try simp only [List.forall_mem_cons]
  repeat' apply And.intro
  all_goals first | exact List.forall_mem_nil _ | compare_blocks))

#print axioms certify
end ArmBlock.Region
