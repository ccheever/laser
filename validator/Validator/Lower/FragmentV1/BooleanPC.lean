import Validator.Lower.FragmentV1.Fallthrough

/-!
[inferred] A recursive Boolean path ends at the static recipe's end even
when nested short-circuit branches skip instructions. The branch displacement
is measured in the full static RHS, not the number of dynamically run words.
-- @ref LLP 0002.003#34-producers — resolved labels agree with dynamic control flow.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression
open Recipe
set_option backward.isDefEq.respectTransparency false

theorem BooleanTree.pc (tree : BooleanTree) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base : Addr) (hb : s.x 6 = base)
    (hfit : depth+tree.height < limit) (hd : SlotsDisjoint base slots limit)
    (hinputs : tree.RegisterInputs s) :
    (Lower.execList (tree.path slots depth) s).pc =
      s.pc+BitVec.ofNat 64 (4*(tree.code slots depth).length) := by
  induction tree generalizing depth s with
  | literal b => exact linear_pc _ s (compactConstant_linear 0 _)
  | «local» name r b h0 h1 => exact linear_pc _ s rfl
  | compare width sign op lhs rhs =>
    exact linear_pc (pairCode slots depth lhs rhs ++ comparisonCode width sign op) s
      (by simp [pairCode_linear])
  | not arg ih =>
    rw [path, Lower.execList_append, linear_pc _ _ boolNotCode_linear,
      ih (depth+1) s hb (by simp [height] at hfit; omega) hinputs]
    simpa only [code, List.length_append] using
      advance_add s.pc (arg.code slots (depth+1)).length boolNotCode.length
  | short shortTrue lhs rhs il ir =>
    let first := Lower.execList (lhs.path slots (depth+1)) s
    let off := BitVec.ofNat 64 (4*((rhs.code slots (depth+1)).length+1))
    let branch := boolBranch shortTrue off
    have hlpc : first.pc = s.pc+BitVec.ofNat 64 (4*(lhs.code slots (depth+1)).length) :=
      il (depth+1) s hb (by simp [height] at hfit; omega) hinputs.1
    have hlvalue : first.x 0 = valueBits (.bool lhs.value) :=
      lhs.correct slots (depth+1) limit s base hb (by simp [height] at hfit; omega) hd hinputs.1
    have hbranch : (Arm64.exec branch first).pc =
        if lhs.value == shortTrue then first.pc+off else first.pc+4 :=
      boolBranch_pc first shortTrue lhs.value off hlvalue
    have hbase : (Arm64.exec branch first).x 6 = base :=
      (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
    have hrinputs : rhs.RegisterInputs (Arm64.exec branch first) :=
      rhs.inputs_frame s _ hinputs.2 (fun r h0 h1 => lhs.register_frame slots (depth+1) s r h0 h1)
    simp only [path, Lower.execList_append, Lower.execList_cons, Lower.execList_nil]
    split
    · rename_i heq
      change (Arm64.exec branch first).pc = _
      simp only [hbranch, heq, ↓reduceIte, hlpc]
      simpa only [code, List.length_append, List.length_singleton,
        show (1 : Nat)+(rhs.code slots (depth+1)).length =
          (rhs.code slots (depth+1)).length+1 by omega, Nat.add_assoc]
        using advance_add s.pc (lhs.code slots (depth+1)).length
          ((rhs.code slots (depth+1)).length+1)
    · rename_i heq
      change (Lower.execList (rhs.path slots (depth+1)) (Arm64.exec branch first)).pc = _
      rw [ir (depth+1) (Arm64.exec branch first) hbase
        (by simp [height] at hfit; omega) hrinputs]
      simp only [hbranch, heq, hlpc]
      change s.pc+BitVec.ofNat 64 (4*(lhs.code slots (depth+1)).length)+
        BitVec.ofNat 64 (4*1)+BitVec.ofNat 64 (4*(rhs.code slots (depth+1)).length) = _
      rw [advance_add, advance_add]
      simp only [code, List.length_append, List.length_singleton, Nat.add_assoc]

#print axioms BooleanTree.pc
end Expression
end Validator.Lower.FragmentV1
