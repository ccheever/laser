import S4Shape.V2.Scan.DecimalNumber
import Validator.Showcase.LexerCore.ScanDecimal.Number

/-!
[inferred] Reuse S3's existing mantissa/exponent certificates and checked
executor, exposing the exact read-only prefix before its overflow conditional.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — retain real frozen execution and initialized-byte effects.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (endpoint fractionEnd numberEnd exponentOK endpoint_spec fraction_bounds number_bounds)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
local notation "RPath" => Hoare.CoreRules.ReadPath

/-- The result retains the exact checked prefix, bytes, initialization and all
formals. It assumes only cursor bounds and initialized source input. -/
theorem frozen_number_prefix (a : EntryInput) (c : Config) (begin finish : Nat)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals) (distinct : CellDistinct c.frame)
    (source : Source a c) (inputs : Inputs c (ScanDecimal.numberEnv begin begin finish))
    (lower : begin ≤ finish) (upper : finish ≤ a.n) :
    ∃ t, RPath lexerS3 a ScanDecimal.numberKeep {c with todo := .stmt ScanDecimal.arm :: c.todo} t ∧
      t.todo = .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: c.todo ∧
      Inputs t [("i@1393",u64 (numericEnd a c.state.mem begin finish)),
        ("begin@1610",u64 begin),("end@1289",u64 finish),
        ("exponent@2293",.bool (numericExponent a c.state.mem begin finish))] := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  let marker := numericMarker a c.state.mem begin finish
  have wholeBounds := endpoint_spec a c.state.mem begin finish lower
  have markerBounds := fraction_bounds a c.state.mem (endpoint a c.state.mem begin finish) finish wholeBounds.2.1
  let afterMantissa := Stmt.seq (.seq ScanDecimal.exponent ScanDecimal.overflow) ScanDecimal.kind
  let mBase := {c with todo := .stmt afterMantissa :: c.todo}
  have armShape : ScanDecimal.arm = .seq ScanDecimal.mantissa afterMantissa := rfl
  have first := Hoare.CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep
    {c with todo := .stmt ScanDecimal.arm :: c.todo} (by rw [armShape]; exact step_seq lexerS3 c ScanDecimal.mantissa afterMantissa)
  obtain ⟨me,mRun,mI,mEnd,mBegin,mFlag⟩ := ScanDecimal.mantissa_certificate a c.state.mem begin finish hn lower upper
  obtain ⟨m,checkedM,frameM,effectM,agreeM,_⟩ := ScanDecimal.number_exec_sound a mBase ScanDecimal.mantissa _ _ shape distinct source
    (Simple.agrees_of_inputs inputs) mRun
  have readM := Hoare.CoreRules.Checked.readPath checkedM frameM effectM
  have todoM : m.todo = .stmt afterMantissa :: c.todo := by cases checkedM.segment <;> assumption
  have memM : m.state.mem = c.state.mem := effectM.1.2.1
  have initM : m.state.initialized = c.state.initialized := effectM.1.2.2.1
  have sourceM : Source a m := source_of_same_bytes source frameM memM initM
  have inputM : Inputs m (("exponent@2293",.bool false)::ScanDecimal.numberEnv begin marker finish) := by
    intro nv member
    simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact agreeM _ _ mFlag
    · exact agreeM _ _ mI
    · exact agreeM _ _ mBegin
    · exact agreeM _ _ mEnd
  have pairStep : step lexerS3 m = .next
      {m with todo := .stmt (.seq ScanDecimal.exponent ScanDecimal.overflow) :: .stmt ScanDecimal.kind :: c.todo} := by
    have next := step_seq lexerS3 {m with todo := c.todo} (.seq ScanDecimal.exponent ScanDecimal.overflow) ScanDecimal.kind
    change step lexerS3 {m with todo := .stmt afterMantissa :: c.todo} = _ at next
    rwa [Split.restore_todo todoM] at next
  let pair := {m with todo := .stmt (.seq ScanDecimal.exponent ScanDecimal.overflow) :: .stmt ScanDecimal.kind :: c.todo}
  have expStep := step_seq lexerS3 {m with todo := .stmt ScanDecimal.kind :: c.todo} ScanDecimal.exponent ScanDecimal.overflow
  let expBase := {m with todo := .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: c.todo}
  obtain ⟨ee,eRun,eI,eEnd,eBegin,eFlag⟩ := ScanDecimal.exponent_certificate a m.state.mem begin marker finish hn markerBounds.2 upper
  obtain ⟨t,checkedT,frameT,effectT,agreeT,_⟩ := ScanDecimal.number_exec_sound a expBase ScanDecimal.exponent _ _
    (by simpa only [expBase,frameM] using shape) (by simpa only [expBase,frameM] using distinct)
    sourceM (Simple.agrees_of_inputs inputM) eRun
  have readT := Hoare.CoreRules.Checked.readPath checkedT frameT effectT
  have total := first.trans (readM.trans
    ((Hoare.CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep m pairStep).trans
      ((Hoare.CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep pair expStep).trans readT)))
  have todoT : t.todo = .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: c.todo := by cases checkedT.segment <;> assumption
  refine ⟨t,total,todoT,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · simpa only [memM,numericEnd,marker] using agreeT _ _ eI
  · exact agreeT _ _ eBegin
  · exact agreeT _ _ eEnd
  · simpa only [memM,numericExponent,marker] using agreeT _ _ eFlag

#print axioms frozen_number_prefix
end S4Shape.V2.ScanProgress.Decimal
