import SClean.Split.Projection
import SClean.Boundary
import SClean.TableInterpretation
import SClean.TableDomain
import SClean.PoolValues

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] A block's live interpretation uses one environment for the two
machines. Fixed pool names keep their distinct concrete bases when a load or
an aliasing store extends that environment.
-- @ref LLP 0002.003#34-producers — retain actual meanings for the checked finite value tables.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def sourcePool (base : Nat) : Addr := BitVec.ofNat 64 base+35940
def targetPool (a : EntryInput) : Addr := a.imageBase+24108

def Meaning (frame leftPool rightPool : Addr) (sourceLive targetLive : List Nat)
    (values : Symbolic.Pair) (source target : Arm64.State) : Prop :=
  ∃ environment : Environment, PoolValues.Bases environment leftPool rightPool ∧
    JointRows.Related sourceLive targetLive values environment frame source target

theorem meaning_initial (frame leftPool rightPool : Addr) (source target : Arm64.State)
    (live sourceLive targetLive : List Nat)
    (equal : ∀ q ∈ live, valid q = true → view frame source q = view frame target q)
    (stack : source.sp = target.sp) :
    Meaning frame leftPool rightPool sourceLive targetLive (Symbolic.initial live) source target := by
  have initial := ValueInterpretation.initial frame leftPool rightPool source target live equal stack
  exact ⟨ValueInterpretation.initialEnvironment frame leftPool rightPool source target,
    PoolValues.initial frame leftPool rightPool source target,
    (fun q _ allowed => initial.1 q trivial allowed),
    (fun q _ allowed => initial.2 q trivial allowed)⟩

theorem meaning_reify (frame leftPool rightPool : Addr) (keys sourceLive targetLive : List Nat)
    (values : Symbolic.Pair) (source target : Arm64.State)
    (meaning : Meaning frame leftPool rightPool sourceLive targetLive values source target)
    (sourceKeys : ∀ q ∈ sourceLive, q ∈ keys) (targetKeys : ∀ q ∈ targetLive, q ∈ keys)
    (stackKey : 33 ∈ keys) :
    Meaning frame leftPool rightPool sourceLive targetLive
      (Tables.interpret (Tables.reify keys values)) source target := by
  obtain ⟨environment,bases,related⟩ := meaning
  refine ⟨environment,bases,?_,?_⟩
  · apply TableInterpretation.represents keys _ values.source _ _ _ related.1
    intro q member
    exact member.elim (sourceKeys q) (fun same => same ▸ stackKey)
  · apply TableInterpretation.represents keys _ values.target _ _ _ related.2
    intro q member
    exact member.elim (targetKeys q) (fun same => same ▸ stackKey)

theorem meaning_restrict (frame leftPool rightPool : Addr) (sourceLive targetLive left right : List Nat)
    (values : Symbolic.Pair) (source target : Arm64.State)
    (meaning : Meaning frame leftPool rightPool sourceLive targetLive values source target)
    (leftSubset : ∀ q ∈ left, q ∈ sourceLive) (rightSubset : ∀ q ∈ right, q ∈ targetLive) :
    Meaning frame leftPool rightPool left right values source target := by
  obtain ⟨environment,bases,related⟩ := meaning
  refine ⟨environment,bases,?_,?_⟩
  · intro q member allowed
    exact related.1 q (member.elim (fun present => Or.inl (leftSubset q present)) Or.inr) allowed
  · intro q member allowed
    exact related.2 q (member.elim (fun present => Or.inl (rightSubset q present)) Or.inr) allowed

#print axioms meaning_initial
#print axioms meaning_reify
end SClean.Split.Memory.Cleanup
