import S4Shape.V2.Scan.DecimalExponent

/-!
[inferred] The literal decimal body executes through all three digit loops to
the actual overflow conditional. Numerical models and endpoint bounds are S3's.
-- @ref LLP 0002.003#118-s4-the-route — compose actual literal numeric prefixes before helper substitution.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
open ScanDecimal (endpoint fractionEnd numberEnd exponentOK endpoint_spec fraction_bounds number_bounds)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

local notation "RPath" => Hoare.CoreRules.ReadPath

def numericMarker (a : EntryInput) (m : Mem) (begin finish : Nat) : Nat :=
  fractionEnd a m (endpoint a m begin finish) finish

def numericEnd (a : EntryInput) (m : Mem) (begin finish : Nat) : Nat :=
  numberEnd a m (numericMarker a m begin finish) finish

def numericExponent (a : EntryInput) (m : Mem) (begin finish : Nat) : Bool :=
  exponentOK a m (numericMarker a m begin finish) finish

/-- The result retains the exact checked prefix, bytes, initialization and all
formals. It assumes only cursor bounds and initialized source input. -/
theorem number_prefix (a : EntryInput) (c : Config) (begin finish : Nat)
    (shape : c.frame.bindings.map (·.decl) = shapeScan.locals) (distinct : CellDistinct c.frame)
    (source : VSource a c) (inputs : Inputs c (numberEnv begin begin finish))
    (lower : begin ≤ finish) (upper : finish ≤ a.n) :
    ∃ t, RPath shapeProgram a numberKeep {c with todo := .stmt arm :: c.todo} t ∧
      t.todo = .stmt overflow :: .stmt kind :: c.todo ∧
      Inputs t [("i@1393",u64 (numericEnd a c.state.mem begin finish)),
        ("begin@1610",u64 begin),("end@1289",u64 finish),
        ("exponent@2293",.bool (numericExponent a c.state.mem begin finish))] := by
  have hn := source_input_bound source
  let marker := numericMarker a c.state.mem begin finish
  have wholeBounds := endpoint_spec a c.state.mem begin finish lower
  have markerBounds := fraction_bounds a c.state.mem (endpoint a c.state.mem begin finish) finish wholeBounds.2.1
  let afterMantissa := Stmt.seq (.seq exponent overflow) kind
  let mBase := {c with todo := .stmt afterMantissa :: c.todo}
  have armShape : arm = .seq mantissa afterMantissa := rfl
  have first := Hoare.CoreRules.ReadPath.todoStep shapeProgram a numberKeep
    {c with todo := .stmt arm :: c.todo} (by rw [armShape]; exact step_seq shapeProgram c mantissa afterMantissa)
  obtain ⟨me,mRun,mI,mEnd,mBegin,mFlag⟩ := mantissa_certificate a c.state.mem begin finish hn lower upper
  obtain ⟨m,checkedM,frameM,effectM,agreeM,_⟩ := number_exec_sound a mBase mantissa _ _ shape distinct source
    (Simple.agrees_of_inputs inputs) mRun
  have readM := Hoare.CoreRules.Checked.readPath checkedM frameM effectM
  have todoM : m.todo = .stmt afterMantissa :: c.todo := by cases checkedM.segment <;> assumption
  have memM : m.state.mem = c.state.mem := effectM.1.2.1
  have initM : m.state.initialized = c.state.initialized := effectM.1.2.2.1
  have sourceM : VSource a m := by simpa only [VSource,frameM,memM,initM] using source
  have inputM : Inputs m (("exponent@2293",.bool false)::numberEnv begin marker finish) := by
    intro nv member
    simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact agreeM _ _ mFlag
    · exact agreeM _ _ mI
    · exact agreeM _ _ mBegin
    · exact agreeM _ _ mEnd
  have pairStep : step shapeProgram m = .next
      {m with todo := .stmt (.seq exponent overflow) :: .stmt kind :: c.todo} := by
    have next := step_seq shapeProgram {m with todo := c.todo} (.seq exponent overflow) kind
    change step shapeProgram {m with todo := .stmt afterMantissa :: c.todo} = _ at next
    rwa [Split.restore_todo todoM] at next
  let pair := {m with todo := .stmt (.seq exponent overflow) :: .stmt kind :: c.todo}
  have expStep := step_seq shapeProgram {m with todo := .stmt kind :: c.todo} exponent overflow
  let expBase := {m with todo := .stmt overflow :: .stmt kind :: c.todo}
  obtain ⟨ee,eRun,eI,eEnd,eBegin,eFlag⟩ := exponent_certificate a m.state.mem begin marker finish hn markerBounds.2 upper
  obtain ⟨t,checkedT,frameT,effectT,agreeT,_⟩ := number_exec_sound a expBase exponent _ _
    (by simpa only [expBase,frameM] using shape) (by simpa only [expBase,frameM] using distinct)
    sourceM (Simple.agrees_of_inputs inputM) eRun
  have readT := Hoare.CoreRules.Checked.readPath checkedT frameT effectT
  have total := first.trans (readM.trans
    ((Hoare.CoreRules.ReadPath.todoStep shapeProgram a numberKeep m pairStep).trans
      ((Hoare.CoreRules.ReadPath.todoStep shapeProgram a numberKeep pair expStep).trans readT)))
  have todoT : t.todo = .stmt overflow :: .stmt kind :: c.todo := by cases checkedT.segment <;> assumption
  refine ⟨t,total,todoT,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · simpa only [memM,numericEnd,marker] using agreeT _ _ eI
  · exact agreeT _ _ eBegin
  · exact agreeT _ _ eEnd
  · simpa only [memM,numericExponent,marker] using agreeT _ _ eFlag

#print axioms number_prefix
end S4Shape.V2.ScanProgress.Decimal
