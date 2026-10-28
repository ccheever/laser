import S6.LexSpans.Schema.Machine
import S6.ScanLine.EmitScope
import S6.LexSpans.State

/-!
[inferred] The actual source State retains the field-name schema and the size
kind of its five size fields. Flattened inout equality then recovers each typed
field at the returned Scope, including all eight names and absent-name reads.
-- @ref LLP 0002.003.001#8-the-s6-pilot — recover actual scan_line copy-out for later emit_fields calls.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {context : Surface.Context} {frame : Frame}

def StateOK (s : Scope) : Prop := ∃ actual,
  machineRead s.context s.loans "s" = .ok (.record actual) ∧ ValueOK (.record actual)

theorem scalar_size (plain : ValueOK value) (typed : SizeValue value)
    (flat : scalarValue value = .ok (u64 n)) : value = Val.nat .size n := by
  obtain ⟨bits,rfl⟩ := typed
  have same : (.bits .w64 bits : Value) = u64 n := Except.ok.inj flat
  cases same
  rfl

theorem scalar_u32 (plain : ValueOK value) (flat : scalarValue value = .ok (u32 n)) :
    value = Val.nat .u32 n := by
  cases value with
  | scalar kind raw =>
    cases raw <;> simp only [ValueOK] at plain
    all_goals try contradiction
    rename_i width bits
    have same : (.bits width bits : Value) = u32 n := Except.ok.inj flat
    cases same
    cases kind <;> simp only [IntTy.width] at plain
    all_goals try cases plain
    rfl
  | bool flag => cases flat
  | _ => simp only [scalarValue] at flat; cases flat

theorem field_size (plain : ValueOK record) (named : field ∈ sizeNames)
    (flat : (do scalarValue (← getField record field)) = .ok (u64 n)) :
    getField record field = .ok (Val.nat .size n) := by
  obtain ⟨value,read,scalar⟩ := except_bind_ok flat
  have typed := get_field_type plain read named
  simpa only [scalar_size (get_field_ok plain read) typed scalar] using read

theorem field_u32 (plain : ValueOK record)
    (flat : (do scalarValue (← getField record field)) = .ok (u32 n)) :
    getField record field = .ok (Val.nat .u32 n) := by
  obtain ⟨value,read,scalar⟩ := except_bind_ok flat
  simpa only [scalar_u32 (get_field_ok plain read) scalar] using read

theorem field_missing (plain : ValueOK (.record fields)) (absent : name ∉ stateNames) :
    getField (.record fields) name = getField (.record (stateFields current)) name := by
  have missing : fields.find? (·.1 == name) = none := by
    apply List.find?_eq_none.mpr
    intro pair member
    have different : pair.1 ≠ name := fun same => absent (same ▸ (plain pair member).1)
    simpa using different
  have canonical : (stateFields current).find? (·.1 == name) = none := by
    apply List.find?_eq_none.mpr
    intro pair member
    have named : pair.1 ∈ stateNames := by
      simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateNames]
    simpa using (fun same => absent (same ▸ named) : pair.1 ≠ name)
  simp only [getField,missing,canonical]

theorem scalarized_field (read : context.read "s" = .ok (.record actual))
    (root : ((fullName.splitOn "@").head?).getD fullName = "s")
    (parts : (fullName.splitOn ".").length > 1) (last : (fullName.splitOn ".").getLast! = field) :
    scalarizedValue context fullName = (do scalarValue (← getField (.record actual) field)) := by
  simp only [scalarizedValue,root,parts,↓reduceIte,last,read,Bind.bind,Except.bind]

theorem state_from_inouts (contextOK : ContextOK context)
    (inouts : InoutsAgree scanLineFn frame ir context)
    (inputs : ∀ name value, (name,value) ∈ current.values "s@1319" → frame.read ir name = .ok value) :
    FieldsAgree context current := by
  have observe (name : String) (member : name ∈ LexState.names "s@1319") (value : Value)
      (input : frame.read ir name = .ok value) : scalarizedValue context name = .ok value := by
    obtain ⟨raw,read,irRead⟩ := inouts (.inout (LexState.names "s@1319")) (by simp [scanLineFn,LaserFragment.fn_934,LexState.names])
      _ rfl name member
    have same := Except.ok.inj (irRead.symm.trans input)
    exact same ▸ read
  have ntok := observe "s@1319.ntok" (by simp [LexState.names]) (u64 current.ntok)
    (inputs _ _ (by simp [LexState.values]))
  have ntokBind : (do
      let record ← context.read "s"
      scalarValue (← getField record "ntok")) = .ok (u64 current.ntok) := by
    simpa only [scalarizedValue,show (("s@1319.ntok".splitOn "@").head?).getD "s@1319.ntok" = "s" from by cbv,
      show ("s@1319.ntok".splitOn ".").length > 1 from by cbv,
      show ("s@1319.ntok".splitOn ".").getLast! = "ntok" from by cbv,↓reduceIte] using ntok
  obtain ⟨record,recordRead,ntokFlat⟩ := except_bind_ok ntokBind
  cases record with
  | record actual =>
    have plain := context_read contextOK recordRead
    constructor
    · intro field value member
      rw [recordRead]
      simp only [Bind.bind,Except.bind]
      simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
      rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
      all_goals first | apply field_size plain (by decide) | apply field_u32 plain
      · rw [←scalarized_field (fullName := "s@1319.ntok") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.nref") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.depth") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.line") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.base") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.seen") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.first") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
      · rw [←scalarized_field (fullName := "s@1319.second") recordRead (by cbv) (by cbv) (by cbv)]
        exact observe _ (by simp [LexState.names]) _ (inputs _ _ (by simp [LexState.values]))
    · intro field absent
      simp only [recordRead,Bind.bind,Except.bind]
      exact field_missing plain absent
  | _ => simp only [getField,Bind.bind,Except.bind] at ntokFlat; cases ntokFlat

#print axioms state_from_inouts
end S6.LexSpans.Schema
