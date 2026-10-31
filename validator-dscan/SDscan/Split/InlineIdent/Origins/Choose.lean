import SDscan.Split.InlineIdent.Origins.ReturnRoute
import SDscan.Split.InlineIdent.Origins.Child
import SDscan.Split.InlineIdent.Origins.Context

/-! [inferred] A located post-PC selects a real graph child, including restored returns.
-- @ref LLP 0002.003#34-producers — no hypothetical completion supplies descriptor or control facts.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_actual_choice (a : EntryInput) (host : Addr) (number : Nat) (facts : OriginState)
    (node : OriginNodeFacts number facts) (s : FragmentV1Machine.State) (holds : facts.Holds a host s)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*(originRow number).index))
    (contextBound : ∀ call ∈ (originRow number).context, call < 4359)
    (next : Nat) (nextBound : next < 4359)
    (nextPC : (Word.exec (SShape.Certificate.target (originRow number).index) s).machine.pc =
      a.imageBase+BitVec.ofNat 64 (4*next))
    (outside : a.imageBase+BitVec.ofNat 64 (4*next) ≠ host) :
    ∃ nextContext,
      (originNextFor (originRow number).context (originRow number).index
        (SShape.Certificate.target (originRow number).index))[
          originChooseEdge (SShape.Certificate.target (originRow number).index) s.machine]? = some (nextContext,next) := by
  by_cases returned : ∃ r flag, SShape.Certificate.target (originRow number).index = .branchReg r flag
  · obtain ⟨r,flag,actual⟩ := returned
    rw [actual]
    exact ⟨_,origin_return_choice a host number facts node s holds r flag actual contextBound next nextBound
      (by simpa only [actual,Word.exec] using nextPC) outside⟩
  · obtain ⟨nextContext,choice⟩ := origin_nonreturn_choice a.imageBase (originRow number).context
      (originRow number).index (SShape.Certificate.target (originRow number).index) s.machine node.indexBound
      (fun r flag same => returned ⟨r,flag,same⟩)
    have target := origin_relative_index a.imageBase (originRow number).index next
      (SShape.Certificate.target (originRow number).index) s.machine nextBound pc nextPC
    rw [target] at choice
    exact ⟨nextContext,choice⟩

#print axioms origin_actual_choice
end SDscan.Split.InlineIdent
