import Validator.Showcase.LexerCore.ScanDecimal.Transport

/-!
[inferred] A proof-side least stopping index gives a stable name to the
existential endpoint of the checked loop. It supplies no execution premise.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — identify actual digit-loop endpoints.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def scanDigits (a : EntryInput) (m : Mem) (cursor : Nat) : Nat → Nat
  | 0 => cursor
  | remaining+1 => if digitByte (byteAt a m cursor) then scanDigits a m (cursor+1) remaining else cursor

def endpoint (a : EntryInput) (m : Mem) (start finish : Nat) : Nat :=
  scanDigits a m start (finish-start)

 theorem scanDigits_spec (a : EntryInput) (m : Mem) (remaining cursor : Nat) :
    cursor ≤ scanDigits a m cursor remaining ∧ scanDigits a m cursor remaining ≤ cursor+remaining ∧
      admit a m (scanDigits a m cursor remaining) (cursor+remaining) = false ∧
      (∀ j, cursor ≤ j → j < scanDigits a m cursor remaining → digitByte (byteAt a m j) = true) := by
  induction remaining generalizing cursor with
  | zero =>
    refine ⟨Nat.le_refl _,by simp [scanDigits],by simp [scanDigits,admit],?_⟩
    intro j lower upper; change j < cursor at upper; omega
  | succ remaining ih =>
    by_cases digit : digitByte (byteAt a m cursor) = true
    · simp only [scanDigits,digit,Bool.false_eq_true,↓reduceIte]
      have spec := ih (cursor+1)
      refine ⟨by omega,by omega,?_,?_⟩
      · simpa only [show cursor+1+remaining = cursor+(remaining+1) from by omega] using spec.2.2.1
      · intro j lower upper
        by_cases same : j = cursor
        · simpa only [same] using digit
        · exact spec.2.2.2 j (by omega) upper
    · simp only [scanDigits,digit,Bool.false_eq_true,↓reduceIte]
      refine ⟨Nat.le_refl _,by omega,?_,?_⟩
      · simp [admit,Bool.eq_false_iff.mpr digit]
      · intro j lower upper; omega

 theorem endpoint_spec (a : EntryInput) (m : Mem) (start finish : Nat) (hs : start ≤ finish) :
    start ≤ endpoint a m start finish ∧ endpoint a m start finish ≤ finish ∧
      admit a m (endpoint a m start finish) finish = false ∧
      (∀ j, start ≤ j → j < endpoint a m start finish → digitByte (byteAt a m j) = true) := by
  have spec := scanDigits_spec a m (finish-start) start
  simpa only [endpoint,show start+(finish-start) = finish from by omega] using spec

 theorem endpoint_unique (a : EntryInput) (m : Mem) (start finish next : Nat)
    (lower : start ≤ next) (upper : next ≤ finish)
    (stopped : admit a m next finish = false)
    (digits : ∀ j, start ≤ j → j < next → digitByte (byteAt a m j) = true) :
    next = endpoint a m start finish := by
  have model := endpoint_spec a m start finish (by omega)
  by_cases small : next < endpoint a m start finish
  · have atNext := model.2.2.2 next lower small
    have inside : next < finish := by omega
    simp [admit,inside,atNext] at stopped
  · by_cases large : endpoint a m start finish < next
    · have atModel := digits _ model.1 large
      have inside : endpoint a m start finish < finish := by omega
      have stop := model.2.2.1
      simp [admit,inside,atModel] at stop
    · omega

 theorem endpoint_progress (a : EntryInput) (m : Mem) (start finish : Nat)
    (hs : start < finish) (digit : digitByte (byteAt a m start) = true) :
    start < endpoint a m start finish := by
  have spec := endpoint_spec a m start finish (by omega)
  by_cases progress : start < endpoint a m start finish
  · exact progress
  have same : endpoint a m start finish = start := by omega
  have stopped := spec.2.2.1
  simp [same,admit,hs,digit] at stopped

 theorem digit_loop_exact (k : Loop) (a : EntryInput) (c : Config) (cursor finish : Nat)
    (facts : Facts a c cursor finish) (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    ∃ t, Checked lexerS3 a (loopCode k) c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧
      t.frame.read t.state "i@1393" = .ok (u64 (endpoint a c.state.mem cursor finish)) := by
  obtain ⟨t,next,path,frame,effect,after,lower,upper,stopped,digits⟩ := digit_loop k a c cursor finish facts hc hf
  have same := endpoint_unique a c.state.mem cursor finish next lower upper stopped digits
  subst next
  exact ⟨t,path,frame,effect,after.inputs ("i@1393",u64 (endpoint a c.state.mem cursor finish)) (by simp [env])⟩

#print axioms digit_loop_exact
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
