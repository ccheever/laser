import Validator.Showcase.LexerCore.ScanDecimal.Stages
import Validator.Showcase.LexerCore.ScanDecimal.Column

/-!
[inferred] The common source load, skipped whitespace/comment tests and column
write establish the precise decimal entry without preinitialized temporaries.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — common scan-body prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem prefix_to_right (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (ready : ScanSplit.BodyReady a initial current start finish cursor available rest c)
    (digit : digitByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, ScanSplit.Path a initial start finish {c with todo := .stmt Scan.body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      t.todo = .stmt Scan.bodyRightTail :: c.todo ∧ t.state.mem = c.state.mem ∧
      Inputs t [("i@1393",u64 cursor),("end@1289",u64 finish),("begin@1610",u64 cursor),
        ("c@1484",u8 (byteAt a c.state.mem cursor)),
        ("bad_col@1360",u32 (cursor-initial.base+1))] := by
  rcases ready with ⟨live,inv,flags,initialBounds,endRead,inside,nonspace,noncomment,marker⟩
  have bounds := invariant_bounds inv
  have stateInputs : Inputs c (current.values "s@1319") := fun nv member =>
    invariant_inputs inv nv (List.mem_append_left _ member)
  let startConfig := {c with todo := .stmt Scan.body :: c.todo}
  let first := {c with todo := .stmt (.seq preCode Scan.bodyLeftTail) :: .stmt Scan.bodyRightTail :: c.todo}
  have firstPath : ScanSplit.Path a initial start finish startConfig first :=
    split_seq (Split.live_todo live _) rfl
  let entry := {c with todo := .stmt preCode :: .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail :: c.todo}
  have enterPath : ScanSplit.Path a initial start finish first entry :=
    split_seq (Split.live_todo live _) rfl
  have initialInputs : Inputs entry [("i@1393",u64 cursor),("end@1289",u64 finish),("s@1319.base",u64 current.base)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact invariant_inputs inv ("i@1393",u64 cursor) (by simp)
    · exact endRead ("end@1289",u64 finish) (by simp)
    · exact stateInputs ("s@1319.base",u64 current.base) (by simp [LexState.values])
  obtain ⟨fe,frontRun,frontI,frontEnd,frontBegin,frontLhs,frontRhs,frontByte⟩ :=
    front_certificate a c.state.mem cursor current.base finish bounds.2.2.2.1
      (by omega) inside bounds.2.2.1 digit
  have preNames : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ preKeep := by
    intro name member immutable
    rw [Scan.scan_readonly] at member
    have different : name ≠ "bad_col@1360" := by
      intro same; subst name; exact immutable (by simp [scanMutable])
    exact List.mem_filter.mpr ⟨member,by simpa using different⟩
  obtain ⟨f,frontPath,fLive,fTodo,fFrame,fEffect,fAgree⟩ := finite_stage
    (initial := initial) (start := start) (finish := finish)
    (c := entry) (Split.live_todo live _) inv.1 rfl initialInputs frontRun preNames
  have fSource : Source a f := Scan.source_of_read inv.1 fFrame fEffect
  have fState := preserved_inputs fFrame fEffect stateInputs (by
    intro nv member
    exact List.mem_filter.mpr ⟨values_names nv member,by
      simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp⟩)
  have columnInputs : Inputs f [("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact fAgree _ _ frontLhs
    · exact fAgree _ _ frontRhs
  obtain ⟨ce,columnRun,columnRead⟩ := column_certificate a f.state.mem cursor current.base (by omega) (by omega)
  have colNames : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ columnKeep := by
    intro name member immutable
    rw [Scan.scan_readonly] at member
    have different : name ≠ "bad_col@1360" := by
      intro same; subst name; exact immutable (by simp [scanMutable])
    apply List.mem_append_left
    apply List.mem_filter.mpr
    exact ⟨List.mem_append_left _ member,by simpa using different⟩
  obtain ⟨t,colPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := finite_stage
    (initial := initial) (start := start) (finish := finish) fLive fSource fTodo columnInputs columnRun colNames
  have fKnown : Inputs f [("i@1393",u64 cursor),("end@1289",u64 finish),("begin@1610",u64 cursor),
      ("c@1484",u8 (byteAt a c.state.mem cursor))] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact fAgree _ _ frontI
    · exact fAgree _ _ frontEnd
    · exact fAgree _ _ frontBegin
    · exact fAgree _ _ frontByte
  have tKnown := preserved_inputs tFrame tEffect fKnown (by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [columnKeep,Scan.Column.keep,Scan.scanKeep,Scan.scanReadonly])
  have tState := preserved_inputs tFrame tEffect fState (by
    intro nv member
    have ro := values_names nv member
    have different : nv.1 ≠ "bad_col@1360" := by
      simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp
    apply List.mem_append_left
    exact List.mem_filter.mpr ⟨List.mem_append_left _ ro,by simpa using different⟩)
  have mem : t.state.mem = c.state.mem := tEffect.1.2.1.trans fEffect.1.2.1
  have init : t.state.initialized = c.state.initialized := tEffect.1.2.2.1.trans fEffect.1.2.2.1
  have newInv : ScanInvariant a t initial current start finish cursor available := by
    apply invariant_at inv (tFrame.trans fFrame) mem init (Nat.le_refl _) bounds.2.1
    · intro nv member
      rcases List.mem_append.mp member with member | member
      · exact tState nv member
      · have eq := List.mem_singleton.mp member; subst nv
        exact tKnown ("i@1393",u64 cursor) (by simp)
    · intro nv member
      have eq := List.mem_singleton.mp member; subst nv
      exact tAgree _ _ columnRead
    · omega
    · omega
  refine ⟨t,firstPath.trans (enterPath.trans (frontPath.trans colPath)),tLive,newInv,tTodo,mem,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · simpa only [bounds.2.2.2.2] using tAgree _ _ columnRead

#print axioms prefix_to_right
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
