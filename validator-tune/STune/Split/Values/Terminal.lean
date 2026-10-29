import STune.Split.Values.Advance

/-!
[inferred] The public root exit demands x0–x2 and x19–x28. Saved return
origins independently restore the target's original physical LR.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — conclude exactly the frozen values row.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal common nexts

def EndValues (run : STune.Run) (source target : FragmentV1Machine.State) : Prop :=
  (∀ r : Fin 31, r.val ∈ [0,1,2] → source.machine.x r = target.machine.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → source.machine.x r = target.machine.x r) ∧
  target.machine.x 30 = run.target.machine.x 30

theorem root_needed (block : Certificate.Block) (index : Nat) (last : index = block.stop-1)
    (bound : index < 1251) (exits : nexts index = []) (q : Nat)
    (member : q ∈ Checker.exitLive) (ordinary : q ≠ 30) : q ∈ exitNeeded block := by
  unfold exitNeeded
  rw [←last]
  change q ∈ 33 :: (if (nexts index).isEmpty then (if index < 1251 then Checker.exitLive.filter (· != 30) else []) else _)
  rw [exits]
  simp only [List.isEmpty_nil,↓reduceIte,if_pos bound,List.mem_cons,List.mem_filter,bne_iff_ne]
  exact Or.inr ⟨member,ordinary⟩

theorem terminal_values (run : STune.Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor) (root : RootStep run cursor.index cursor.sourceAfter cursor.targetAfter) :
    EndValues run cursor.sourceAfter cursor.targetAfter := by
  have lastOffset : cursor.offset+1 = cursor.block.stop-cursor.block.start := by
    by_cases inside : cursor.offset+1 < cursor.block.stop-cursor.block.start
    · have internal := cursor.certificate.internal cursor.offset inside
      rw [root.instruction] at internal
      contradiction
    · have := cursor.bound
      omega
  have last : cursor.index = cursor.block.stop-1 := by
    have := cursor.certificate.bounds
    dsimp only [Cursor.index]
    omega
  have output := cursor.certificate.output done.values (by rw [←lastOffset]; exact done.ran)
  obtain ⟨environment,based,adrs,left,right⟩ := done.meaning
  have equal (r : Fin 31) (ordinary : r.val ≠ 30) (member : r.val ∈ Checker.exitLive) :
      cursor.sourceAfter.machine.x r = cursor.targetAfter.machine.x r := by
    have terms := needed_equal cursor.block done.values output r.val
      (root_needed cursor.block cursor.index last root.bound root.exits r.val member ordinary)
    have actual := common_values done.values environment cursor.sourceAfter.machine cursor.targetAfter.machine left right r.val
      (Or.inl r.isLt) ordinary terms
    simpa only [SClean.Expressions.view,r.isLt,↓reduceDIte,Fin.eta] using actual
  refine ⟨?_,?_,root.link⟩
  · intro r member
    exact equal r (by simp at member; omega)
      (by simp only [Checker.exitLive,List.mem_cons,List.not_mem_nil,or_false]; simp at member; omega)
  · intro r lower upper
    exact equal r (by omega) (by simp only [Checker.exitLive,List.mem_cons,List.not_mem_nil,or_false]; omega)

#print axioms terminal_values
end STune.Split.Values
