import Validator.Showcase.LexerCore.ScanDecimal.Exponent
import Validator.Showcase.LexerCore.ScanDecimal.Stable

/-!
[inferred] Assemble the three real numeric loops and establish the helper's
NumberSlice at the exact overflow-conditional boundary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric call-site syntax and cursor accounting.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem number_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish begin available : Nat) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish begin available)
    (known : Inputs c (tokenEnv begin begin finish initial.base))
    (inside : begin < finish) (digit : digitByte (byteAt a c.state.mem begin) = true)
    (pending : c.todo = .stmt arm :: tail) :
    ∃ t next flag, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish next available ∧
      Inputs t (tokenEnv begin next finish initial.base) ∧
      Inputs t [("exponent@2293",.bool flag)] ∧ begin < next ∧ next ≤ finish ∧
      (flag = true → NumberSlice a t.state.mem begin next) ∧
      t.todo = .stmt overflow :: .stmt kind :: tail := by
  have bounds := invariant_bounds inv
  let wholeEnd := endpoint a c.state.mem begin finish
  let marker := fractionEnd a c.state.mem wholeEnd finish
  have wholeSpec := endpoint_spec a c.state.mem begin finish (by omega)
  have fractionBounds := fraction_bounds a c.state.mem wholeEnd finish wholeSpec.2.1
  have progress := endpoint_progress a c.state.mem begin finish inside digit
  let afterMantissa : Stmt := .seq (.seq exponent overflow) kind
  let first := {c with todo := .stmt mantissa :: .stmt afterMantissa :: tail}
  have enterPath : ScanSplit.Path a initial start finish c first := split_seq live (by
    change c.todo = .stmt (.seq mantissa afterMantissa) :: tail
    exact pending)
  have initialInputs : Inputs first (numberEnv begin begin finish) := fun nv member =>
    known nv (List.mem_append_left _ member)
  obtain ⟨me,mantissaRun,mI,mEnd,mBegin,mFlag⟩ := mantissa_certificate a c.state.mem begin finish
    bounds.2.2.2.1 (by omega) bounds.2.2.1
  obtain ⟨m,mPath,mLive,mTodo,mFrame,mEffect,mAgree⟩ := number_stage
    (initial := initial) (start := start) (finish := finish) (c := first)
    (Split.live_todo live _) inv.1 rfl initialInputs mantissaRun
  have mmem : m.state.mem = c.state.mem := mEffect.1.2.1
  have mRead : m.frame.read m.state "i@1393" = .ok (u64 marker) := mAgree _ _ mI
  have mInv := invariant_after_read inv mFrame mEffect number_readonly (by omega) fractionBounds.2 mRead
  have mInputs : Inputs m (("exponent@2293",.bool false)::numberEnv begin marker finish) := by
    intro nv member
    simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact mAgree _ _ mFlag
    · exact mRead
    · exact mAgree _ _ mBegin
    · exact mAgree _ _ mEnd
  let pair := {m with todo := .stmt (.seq exponent overflow) :: .stmt kind :: tail}
  have pairPath : ScanSplit.Path a initial start finish m pair := split_seq mLive mTodo
  let expEntry := {m with todo := .stmt exponent :: .stmt overflow :: .stmt kind :: tail}
  have expPath : ScanSplit.Path a initial start finish pair expEntry := split_seq (Split.live_todo mLive _) rfl
  obtain ⟨ee,expRun,eI,eEnd,eBegin,eFlag⟩ := exponent_certificate a m.state.mem begin marker finish
    bounds.2.2.2.1 fractionBounds.2 bounds.2.2.1
  obtain ⟨t,tPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := number_stage
    (initial := initial) (start := start) (finish := finish) (c := expEntry)
    (Split.live_todo mLive _) mInv.1 rfl mInputs expRun
  let next := numberEnd a c.state.mem marker finish
  let accepted := exponentOK a c.state.mem marker finish
  have newBounds := number_bounds a c.state.mem marker finish fractionBounds.2
  have nextRead : t.frame.read t.state "i@1393" = .ok (u64 next) := by
    have read := tAgree _ _ eI
    simpa only [mmem,next] using read
  have tInv := invariant_after_read mInv tFrame tEffect number_readonly newBounds.1 newBounds.2 nextRead
  have beforeBad : Inputs c [("bad_col@1360",u32 (begin-initial.base+1))] := fun nv member =>
    known nv (List.mem_append_right _ member)
  have mBad := preserved_inputs mFrame mEffect beforeBad (by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    simp [numberKeep,Scan.scanReadonly])
  have tBad := preserved_inputs tFrame tEffect mBad (by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    simp [numberKeep,Scan.scanReadonly])
  have mem : t.state.mem = c.state.mem := tEffect.1.2.1.trans mmem
  refine ⟨t,next,accepted,enterPath.trans (mPath.trans (pairPath.trans (expPath.trans tPath))),
    tLive,tInv,?_,?_,by omega,newBounds.2,?_,tTodo⟩
  · intro nv member
    simp only [tokenEnv,numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl) | member
    · exact nextRead
    · exact tAgree _ _ eBegin
    · exact tAgree _ _ eEnd
    · exact tBad _ (by simpa using member)
  · intro nv member; have eq := List.mem_singleton.mp member; subst nv
    have read := tAgree _ _ eFlag
    simpa only [mmem,accepted] using read
  · intro accept
    rw [mem]
    exact scanned_number_slice a c.state.mem begin finish inside bounds.2.2.1 digit accept

#print axioms number_path
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
