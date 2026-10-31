import SDscan.Split.InlineIdent.Origins.Route

/-! [inferred] Finite call contexts record only actual bounded call sites.
-- @ref LLP 0002.003#34-producers — call push and return pop preserve the context bounds.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_context_cases (context : List Nat) (index : Nat) (instruction : Instr)
    (nextContext : List Nat) (nextIndex : Nat)
    (member : (nextContext,nextIndex) ∈ originNextFor context index instruction) :
    nextContext = context ∨ nextContext = context++[index] ∨ nextContext = context.dropLast := by
  cases instruction with
  | branch link offset =>
    cases link <;> simp only [originNextFor,List.mem_singleton,Prod.mk.injEq] at member
    · exact Or.inl member.1
    · exact Or.inr (Or.inl member.1)
  | branchCond cond offset | compareBranch width nonzero r offset | testBranch nonzero r bit offset =>
    simp only [originNextFor,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
    rcases member with first | second
    · exact Or.inl first.1
    · exact Or.inl second.1
  | branchReg r returned =>
    cases reversed : context.reverse with
    | nil => simp [originNextFor,reversed] at member
    | cons call rest =>
      simp only [originNextFor,reversed,List.mem_singleton,Prod.mk.injEq] at member
      exact Or.inr (Or.inr member.1)
  | _ =>
    simp only [originNextFor,List.mem_singleton,Prod.mk.injEq] at member
    exact Or.inl member.1

theorem origin_context_bound (context : List Nat) (index : Nat) (instruction : Instr)
    (nextContext : List Nat) (nextIndex : Nat)
    (bound : ∀ call ∈ context, call < 4359) (indexBound : index < 4359)
    (member : (nextContext,nextIndex) ∈ originNextFor context index instruction) :
    ∀ call ∈ nextContext, call < 4359 := by
  rcases origin_context_cases context index instruction nextContext nextIndex member with same | pushed | popped
  · rw [same]; exact bound
  · rw [pushed]
    intro call present
    rcases List.mem_append.mp present with previous | current
    · exact bound call previous
    · exact List.mem_singleton.mp current ▸ indexBound
  · rw [popped]
    intro call present
    exact bound call (List.dropLast_subset context present)

#print axioms origin_context_bound
end SDscan.Split.InlineIdent
