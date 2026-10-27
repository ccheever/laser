import Layout.Ordinary

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] a finite frame-offset check needs the frame register to remain the entry frame base.
namespace Layout.AddressUse
open Validator Arm64
set_option backward.isDefEq.respectTransparency false

theorem writeX_preserves6 (s : Arm64.State) (rd : Reg) (v : Addr) (sp : Bool) (other : rd ≠ 6) :
    (s.writeX rd v sp).x 6 = s.x 6 := by
  unfold State.writeX
  split
  · have unequal : (6 : Fin 31).val ≠ rd.toNat := by
      intro eq
      apply other
      apply BitVec.eq_of_toNat_eq
      change (6 : Nat) = rd.toNat at eq
      exact eq.symm
    simp [unequal]
  · split <;> rfl

def keepsFrame (i : Instr) : Bool :=
  match pureEffect i with
  | some effect => match effect.output with | none => true | some rd => decide (rd ≠ 6)
  | none => match i with
    | .adr _ rd _ => decide (rd ≠ 6)
    | .literal vector rt _ => vector || decide (rt ≠ 6)
    | .memory load size rt _ (.offset _) => !load || decide (size = .q) || decide (rt ≠ 6)
    | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
    | _ => false

theorem keepsFrame_sound (i : Instr) (checked : keepsFrame i = true) (s : Arm64.State) :
    (exec i s).x 6 = s.x 6 := by
  cases i
  case addSub w sub flags d a b =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    simp only [Lower.exec_add,execAdd]
    split <;> exact writeX_preserves6 s d _ _ other
  case logical w op inv d a b =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    simp only [Lower.exec_logical,execLogical]
    split <;> exact writeX_preserves6 s d _ _ other
  case moveWide w op d imm amount =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case bitfield w signed d a r t =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case shiftVar w op d a b =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case multiply w sub d a b c =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case adr page d off =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case branch link off =>
    cases link <;> rfl
  case branchCond => rfl
  case compareBranch => rfl
  case testBranch => rfl
  case branchReg => rfl
  case condCompare => rfl
  case select w op d a b cond =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case bit w op d a =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case memory load size rt rn mode =>
    cases mode <;> simp [keepsFrame,pureEffect] at checked
    case offset off =>
      cases load
      · rfl
      · cases size
        all_goals first
          | rfl
          | exact writeX_preserves6 s rt _ _ (by
              rcases checked with (bad | bad) | other
              · cases bad
              · cases bad
              · exact other)
  case pair => simp [keepsFrame,pureEffect] at checked
  case literal vector rt off =>
    cases vector
    · have other : rt ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
      exact writeX_preserves6 s rt _ _ other
    · rfl
  case vecMovi => rfl
  case vecDup => rfl
  case vecTbl => rfl
  case vecCompare => rfl
  case vecLogical => rfl
  case vecShift => rfl
  case vecShrn => rfl
  case vecReduce => rfl
  case vecToGP w bits d a index =>
    have other : d ≠ 6 := by simpa [keepsFrame,pureEffect] using checked
    exact writeX_preserves6 s d _ _ other
  case vecIns => rfl
  case vecExt => rfl

def checkFrameRegister (words : Array (BitVec 32)) (codeWords : Nat) : Bool :=
  (List.range codeWords).all fun word =>
    match words[word]?.bind decode with | some i => keepsFrame i | none => false

theorem frame_register_checked (words : Array (BitVec 32)) (codeWords : Nat)
    (checked : checkFrameRegister words codeWords = true) (word : Nat) (inside : word < codeWords) :
    ∃ i, words[word]?.bind decode = some i ∧ keepsFrame i = true := by
  have row := List.all_eq_true.mp checked word (List.mem_range.mpr inside)
  cases decoded : words[word]?.bind decode with
  | none => simp [decoded] at row
  | some i => exact ⟨i,rfl,by simpa [decoded] using row⟩

theorem frame_register_sequence (code : List Instr) (checked : code.all keepsFrame = true) (s : Arm64.State) :
    (Lower.execList code s).x 6 = s.x 6 := by
  induction code generalizing s with
  | nil => rfl
  | cons i code ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    rw [Lower.execList_cons,ih checked.2,keepsFrame_sound i checked.1 s]

end Layout.AddressUse
