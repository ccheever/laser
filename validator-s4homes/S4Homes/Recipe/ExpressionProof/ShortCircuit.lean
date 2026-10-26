import S4Homes.Recipe.ExpressionProof.Split
import S4Homes.Recipe.ExpressionProof.BuilderExpression
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Induction
import S4Homes.R3.ExpressionProof.ControlSlices
import S4Homes.Recipe.ExpressionProof.Shape

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/ShortCircuit.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Short-circuit execution retains both arms in the checked static
slice and runs only the source-selected RHS. Labels are resolved in the same
map as their branch; the RHS needs no source value on the skipped path.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve exact Boolean short-circuit behavior.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def shortExpr (shortTrue : Bool) (lhs rhs : Expr) : Expr :=
  if shortTrue then .orElse lhs rhs else .andThen lhs rhs

private theorem rhs_source (frame : Frame) (state : Showcase.FragmentV1.State) (rhs : Expr) (value : Value)
    (h : (do let v ← Showcase.FragmentV1.eval frame state rhs; pure (Value.bool (← v.asBool))) = .ok value) :
    ∃ right, Showcase.FragmentV1.eval frame state rhs = .ok (.bool right) ∧ value = .bool right := by
  cases hr : Showcase.FragmentV1.eval frame state rhs with
  | error e => simp [hr,bind,Except.bind] at h
  | ok right =>
    cases right with
    | bits w bits | lane128 bits => simp [hr,Value.asBool,bind,Except.bind] at h
    | bool rb =>
      have hv : value = .bool rb := by
        simpa [hr,Value.asBool,bind,Except.bind,pure,Except.pure] using h.symm
      exact ⟨rb,rfl,hv⟩

private theorem short_source (frame : Frame) (state : Showcase.FragmentV1.State)
    (shortTrue : Bool) (lhs rhs : Expr) (value : Value)
    (h : Showcase.FragmentV1.eval frame state (shortExpr shortTrue lhs rhs) = .ok value) :
    ∃ left, Showcase.FragmentV1.eval frame state lhs = .ok (.bool left) ∧
      (if left == shortTrue then value = .bool shortTrue
       else ∃ right, Showcase.FragmentV1.eval frame state rhs = .ok (.bool right) ∧ value = .bool right) := by
  cases hl : Showcase.FragmentV1.eval frame state lhs with
  | error e => cases shortTrue <;> simp [shortExpr, Showcase.FragmentV1.eval, hl, bind, Except.bind] at h
  | ok left =>
    cases left with
    | bits w bits | lane128 bits =>
      all_goals cases shortTrue <;> simp [shortExpr, Showcase.FragmentV1.eval, hl, Value.asBool, bind, Except.bind] at h
    | bool b =>
      refine ⟨b,rfl,?_⟩
      cases shortTrue <;> cases b
      all_goals simp only [shortExpr, Bool.false_eq_true, ite_false, ite_true, Showcase.FragmentV1.eval,
        hl,Value.asBool,bind,Except.bind,pure,Except.pure] at h
      all_goals first
        | exact (Except.ok.inj h).symm
        | exact rhs_source frame state rhs value h

private theorem relative_jump (base : Addr) (start finish : Nat) :
    base+BitVec.ofNat 64 start+BitVec.ofInt 64 (Int.ofNat finish-Int.ofNat start) = base+BitVec.ofNat 64 finish := by
  have ho (n : Nat) : BitVec.ofInt 64 (Int.ofNat n) = BitVec.ofNat 64 n := BitVec.ofInt_natCast 64 n
  rw [Int.sub_eq_add_neg, BitVec.ofInt_add, BitVec.ofInt_neg, ho finish, ho start]
  rw [← BitVec.sub_eq_add_neg]
  have he : BitVec.ofNat 64 start + (BitVec.ofNat 64 finish - BitVec.ofNat 64 start) = BitVec.ofNat 64 finish := by
    rw [BitVec.add_comm, BitVec.sub_add_cancel]
  rw [BitVec.add_assoc, he]

private theorem branch_result (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (shortTrue b : Bool) (off : Addr)
    (hd : DataRel p image a ir s)
    (hs : (image.intentions.drop (start/4)).take 1 = [boolBranch shortTrue off])
    (ha : start % 4 = 0) (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (hv : s.machine.x 0 = valueBits (.bool b))
    (hfinish : (Arm64.exec (boolBranch shortTrue off) s.machine).pc =
      a.imageBase+BitVec.ofNat 64 finish) : Result p image a ir s ctx depth finish (.bool b) := by
  have hentry : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  apply result_readOnly p image a ir s ctx depth finish (.bool b) [boolBranch shortTrue off] h.allocation hd
  · exact located_single image a s start _ hs ha hentry hpc
  · exact boolBranch_safe _ _ _
  · exact hfinish
  · exact hv
  · rfl
  · apply execute_initialized_of_noStores
    intro i hi state
    have he := List.mem_singleton.mp hi
    subst i
    rfl
  · rfl
  · rfl
  · intro r _ _ _ _; rfl

theorem short_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (shortTrue : Bool) (lhs rhs : Expr)
    (ihl : CorrectFor p image lhs) (ihr : CorrectFor p image rhs) :
    CorrectFor p image (shortExpr shortTrue lhs rhs) := by
  intro a ir s ctx depth start finish value hc hd hs hpc heval
  have hdepth := depth_bound image ctx depth (shortExpr shortTrue lhs rhs) start finish hs
  have hexpr : ExpressionProof.expression ctx depth (shortExpr shortTrue lhs rhs) = (do
      let doneLabel ← freshLabel
      ExpressionProof.expression ctx (depth+1) lhs
      emit (.compareBranch .x64 shortTrue 0 doneLabel)
      ExpressionProof.expression ctx (depth+1) rhs
      mark doneLabel) := by
    cases shortTrue <;> rw [shortExpr] <;> simp only [Bool.false_eq_true, ite_false, ite_true] <;>
      rw [ExpressionProof.expression] <;> simp only [show ¬ depth ≥ 64 by omega, ite_false] <;> rfl
  obtain ⟨code,all,hfixed⟩ := ActionSlice.fix image _ start finish hs
  rw [hexpr] at hfixed
  obtain ⟨label,hbody⟩ := ActionSliceAt.freshBind image code all _ start finish hfixed
  let branch : Build Unit := emit (.compareBranch .x64 shortTrue 0 label)
  let tail : Build Unit := do branch; ExpressionProof.expression ctx (depth+1) rhs; mark label
  have htail : Framed tail := (Framed.emit _).bind (fun _ =>
    (Framed.expression ctx (depth+1) rhs).bind (fun _ => Framed.emit _))
  obtain ⟨leftEnd,hleft,hrest⟩ := ActionSliceAt.sequence image code all
    (ExpressionProof.expression ctx (depth+1) lhs) tail start finish htail hbody
  obtain ⟨rightStart,hbranch,hrest⟩ := ActionSliceAt.sequence image code all branch
    (do ExpressionProof.expression ctx (depth+1) rhs; mark label) leftEnd finish
    ((Framed.expression ctx (depth+1) rhs).bind (fun _ => Framed.emit _)) hrest
  obtain ⟨rightEnd,hright,hmark⟩ := ActionSliceAt.sequence image code all
    (ExpressionProof.expression ctx (depth+1) rhs) (mark label) rightStart finish (Framed.emit _) hrest
  obtain ⟨hfinish,htarget⟩ := ActionSliceAt.mark image code all label rightEnd finish hmark
  subst rightEnd
  let off := BitVec.ofInt 64 (Int.ofNat finish-Int.ofNat leftEnd)
  have hresolve : resolveItem code all leftEnd (.compareBranch .x64 shortTrue 0 label) =
      .ok (some (boolBranch shortTrue off)) := by
    simp [resolveItem, relativeLabel, labelOffset, requireSome, htarget, boolBranch, off,
      bind, Except.bind, pure, Except.pure, show reg 0 = (0 : Arm64.Reg) by rfl]
  obtain ⟨hrightStart,halign,_,hcode⟩ := ActionSliceAt.emit_instruction image code all
    (.compareBranch .x64 shortTrue 0 label) (boolBranch shortTrue off) leftEnd rightStart hresolve hbranch
  obtain ⟨left,hleftValue,hchosen⟩ := short_source ir.frame ir.state shortTrue lhs rhs value heval
  have hlhs := ihl a ir s ctx (depth+1) start leftEnd (.bool left) hc hd
    (ActionSliceAt.forget image code all _ _ _ hleft) hpc hleftValue
  obtain ⟨t,hpath,hpct,hvaluet,hdatat,hframet,holdt⟩ := hlhs
  have htbranch := boolBranch_pc t.machine shortTrue left off hvaluet
  by_cases hshort : (left == shortTrue) = true
  · have same : left = shortTrue := by simpa using hshort
    subst left
    have hv : value = .bool shortTrue := by simpa using hchosen
    subst value
    have hpcu : (Arm64.exec (boolBranch shortTrue off) t.machine).pc = a.imageBase+BitVec.ofNat 64 finish := by
      rw [htbranch, if_pos hshort, hpct]
      exact relative_jump a.imageBase leftEnd finish
    have hresult := branch_result p candidate image h a ir t ctx (depth+1) leftEnd finish shortTrue shortTrue off
      hdatat hcode halign hpct hvaluet hpcu
    exact Result.lower p image a ir s ctx depth (depth+1) finish _ (by omega)
      (Result.prepend p image a ir s t ctx (depth+1) finish _ hpath hframet holdt hresult)
  · obtain ⟨right,hrightValue,hvalue⟩ : ∃ right,
        Showcase.FragmentV1.eval ir.frame ir.state rhs = .ok (.bool right) ∧ value = .bool right := by
      simpa only [if_neg hshort] using hchosen
    subst value
    have hpcu : (Arm64.exec (boolBranch shortTrue off) t.machine).pc = a.imageBase+BitVec.ofNat 64 rightStart := by
      rw [htbranch, if_neg hshort, hpct, hrightStart]
      rw [BitVec.ofNat_add, BitVec.add_assoc]
      rfl
    obtain ⟨u,hpathu,hpcu,hvalueu,hdatau,hframeu,holdu⟩ :=
      branch_result p candidate image h a ir t ctx (depth+1) leftEnd rightStart shortTrue left off
        hdatat hcode halign hpct hvaluet hpcu
    have hresult := ihr a ir u ctx (depth+1) rightStart finish (.bool right) hc hdatau
      (ActionSliceAt.forget image code all _ _ _ hright) hpcu hrightValue
    have hwhole := Result.prepend p image a ir t u ctx (depth+1) finish _ hpathu hframeu holdu hresult
    exact Result.lower p image a ir s ctx depth (depth+1) finish _ (by omega)
      (Result.prepend p image a ir s t ctx (depth+1) finish _ hpath hframet holdt hwhole)

#print axioms short_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
