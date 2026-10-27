import SInline.RootEofScalar

-- @ref LLP 0002.003#118-s4-the-route — replay one literal dedent emission and the actual cursor increment.
namespace SInline.RootEofBody
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Sites S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks RootEofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem emit (a : EntryInput) (s : LexState) (count consumed available i : Nat)
    (enabled : s.nref = 0) (space : 1 ≤ available) :
    Block a Eof.call RootEofCode.call
      (At a s count consumed available (argsEnv a s count consumed i) (RootEofCode.loopEnv a s count consumed i))
      (LoopPair a (Eof.emitted s 1) count consumed (available-1) i) := by
  intro c d h
  have arguments : Inputs c [("$callArgument327",u32 8),("$callArgument328",u64 a.n),
      ("$callArgument329",u64 a.n),("$callArgument330",u64 1)] := by
    intro nv member
    apply h.2.1 nv
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> simp [argsEnv,argsEnv0]
  obtain ⟨t,u,pathF,pathV,after,keepF,keepV,tailF,tailV⟩ := RootEofPair.call emit05 emit05Certificate emit05_arguments rfl a
    {c with todo := .stmt Eof.call :: c.todo} {d with todo := .stmt RootEofCode.call :: d.todo}
    s count consumed available 8 "$callArgument327" "$callArgument328" "$callArgument329" "$callArgument330"
    ⟨"lexer.lsr",323,7,[]⟩ (h.1.todo _ _) enabled (by omega) space arguments
    (by rw [Eof.call_shape]) rfl
    (h.2.2 ("n@4773",u64 a.n) (by simp [RootEofCode.loopEnv,Eof.inputs]))
    (h.2.2 ("n@4773",u64 a.n) (by simp [RootEofCode.loopEnv,Eof.inputs])) rfl (by rw [RootEofCode.call_shape])
  have extraF : Inputs t [("$rangeCursor326",u64 i),("$rangeStart324",u64 1),("$rangeEnd325",u64 count)] := by
    intro nv member
    have ne : nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp
    rw [keepF nv.1 ne]
    apply h.2.1 nv
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [argsEnv,argsEnv0,Eof.loopEnv]
  have extraV : Inputs u [("$rangeCursor326",u64 i),("$rangeEnd325",u64 count)] := by
    intro nv member
    have ne : nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp
    have declared : nv.1 ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> dsimp only <;> decide +kernel
    rw [keepV nv.1 declared ne]
    exact h.2.2 nv (List.mem_append_left _ member)
  exact ⟨t,u,pathF,pathV,⟨after,extraF.join after.inputs,
    extraV.join (RootEofPair.inputs_variant after.paired after.inputs)⟩,tailF,tailV⟩

theorem replay (a : EntryInput) (s : LexState) (count consumed i : Nat)
    (enabled : s.nref = 0) (inside : i < count) (slots : count ≤ 5793) :
    Block a Eof.loopBody RootEofCode.loopBody
      (LoopPair a s count consumed (count-i+1) i)
      (LoopPair a (Eof.emitted s 1) count consumed (count-(i+1)+1) (i+1)) := by
  have called := emit a s count consumed (count-i+1) i enabled (by omega)
  have inc := increment a (Eof.emitted s 1) count consumed (count-i+1-1) i (by omega)
  have body := seq (args a s count consumed (count-i+1) i)
    (seq (col a s count consumed (count-i+1) i)
      (seq called inc at_stable at_stable) at_stable at_stable) at_stable at_stable
  have available : count-i+1-1 = count-(i+1)+1 := by omega
  simpa only [Eof.body_shape,RootEofCode.body_shape,available] using body

#print axioms emit
#print axioms replay
end SInline.RootEofBody
