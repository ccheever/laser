import S6.ScanLine.Entry

/-!
[inferred] Observe State by field lookup, since a source field assignment moves
the updated field to the front. Preserve the field-name schema as well, so the
actual, unnormalized record satisfies the supplementary emit_fields entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — preserve every State field and bad_col.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def stateNames : List String := ["ntok","nref","depth","line","base","seen","first","second"]

structure FieldsAgree (context : Surface.Context) (s : LexState) : Prop where
  known : ∀ field value, (field,value) ∈ stateFields s →
    (do getField (← context.read "s") field) = .ok value
  missing : ∀ field, field ∉ stateNames →
    (do getField (← context.read "s") field) = getField (.record (stateFields s)) field

instance : CoeFun (FieldsAgree context s) (fun _ => ∀ field value, (field,value) ∈ stateFields s →
    (do getField (← context.read "s") field) = .ok value) := ⟨FieldsAgree.known⟩

theorem state_missing (absent : field ∉ stateNames) :
    getField (.record (stateFields before)) field = getField (.record (stateFields after_)) field := by
  have ne : "ntok" ≠ field ∧ "nref" ≠ field ∧ "depth" ≠ field ∧ "line" ≠ field ∧
      "base" ≠ field ∧ "seen" ≠ field ∧ "first" ≠ field ∧ "second" ≠ field := by
    simpa [stateNames,eq_comm] using absent
  simp only [getField,stateFields,List.find?,
    beq_eq_false_iff_ne.mpr ne.1,beq_eq_false_iff_ne.mpr ne.2.1,
    beq_eq_false_iff_ne.mpr ne.2.2.1,beq_eq_false_iff_ne.mpr ne.2.2.2.1,
    beq_eq_false_iff_ne.mpr ne.2.2.2.2.1,beq_eq_false_iff_ne.mpr ne.2.2.2.2.2.1,
    beq_eq_false_iff_ne.mpr ne.2.2.2.2.2.2.1,beq_eq_false_iff_ne.mpr ne.2.2.2.2.2.2.2]

theorem fields_of_state (read : context.read "s" = .ok (.record (stateFields s))) :
    FieldsAgree context s := by
  constructor
  · intro field value member
    simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
    rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ <;>
      simp [read,getField,stateFields,List.find?,Surface.lift,Except.mapError,Option.toExcept,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
  · intro field _
    simp only [read,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem fields_read (fields : FieldsAgree context s) (name : String) (value : Val)
    (member : (name,value) ∈ stateFields s) :
    (do getField (← context.read "s") name) = .ok value := fields name value member

theorem bind_ok_then {input : Except α β} {f : β → Except α γ} {value : γ}
    (success : input >>= f = .ok value) (g : γ → Except α δ) :
    (input >>= fun x => f x >>= g) = g value := by
  cases input with
  | error e => cases success
  | ok x => change f x = .ok value at success; change f x >>= g = _; rw [success]; rfl

theorem scalarized_state (fields : FieldsAgree context s) (name : String) (value : Val)
    (member : (name,value) ∈ stateFields s) (fullName : String)
    (root : ((fullName.splitOn "@").head?).getD fullName = "s")
    (hasField : (fullName.splitOn ".").length > 1)
    (field : (fullName.splitOn ".").getLast! = name) :
    scalarizedValue context fullName = scalarValue value := by
  simp only [scalarizedValue,root,hasField,↓reduceIte,field]
  exact bind_ok_then (fields_read fields name value member) scalarValue

theorem state_inouts (fields : FieldsAgree context s)
    (bad : context.read "bad_col" = .ok (Val.nat .u32 badCol))
    (inputs : Inputs c (s.values "s@1319" ++ [("bad_col@1360",u32 badCol)])) :
    InoutsAgree scanLineFn c.frame c.state context := by
  have params : scanLineFn.params = [
      .buffer ⟨"b","u8",false⟩,.value "end@1289",.value "start@1300",
      .inout (LexState.names "s@1319"),.buffer ⟨"toks","Token",true⟩,
      .inout ["bad_col@1360"]] := rfl
  intro param member names equal name nameMember
  rw [params] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> cases equal
  · simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at nameMember
    rcases nameMember with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · refine ⟨u64 s.ntok,?_,inputs ("s@1319.ntok",u64 s.ntok) (by simp [LexState.values])⟩
      exact scalarized_state fields "ntok" (Val.nat .size s.ntok) (by simp [stateFields]) "s@1319.ntok" (by cbv) (by cbv) (by cbv)
    · refine ⟨u64 s.nref,?_,inputs ("s@1319.nref",u64 s.nref) (by simp [LexState.values])⟩
      exact scalarized_state fields "nref" (Val.nat .size s.nref) (by simp [stateFields]) "s@1319.nref" (by cbv) (by cbv) (by cbv)
    · refine ⟨u64 s.depth,?_,inputs ("s@1319.depth",u64 s.depth) (by simp [LexState.values])⟩
      exact scalarized_state fields "depth" (Val.nat .size s.depth) (by simp [stateFields]) "s@1319.depth" (by cbv) (by cbv) (by cbv)
    · refine ⟨u32 s.line,?_,inputs ("s@1319.line",u32 s.line) (by simp [LexState.values])⟩
      exact scalarized_state fields "line" (Val.nat .u32 s.line) (by simp [stateFields]) "s@1319.line" (by cbv) (by cbv) (by cbv)
    · refine ⟨u64 s.base,?_,inputs ("s@1319.base",u64 s.base) (by simp [LexState.values])⟩
      exact scalarized_state fields "base" (Val.nat .size s.base) (by simp [stateFields]) "s@1319.base" (by cbv) (by cbv) (by cbv)
    · refine ⟨u64 s.seen,?_,inputs ("s@1319.seen",u64 s.seen) (by simp [LexState.values])⟩
      exact scalarized_state fields "seen" (Val.nat .size s.seen) (by simp [stateFields]) "s@1319.seen" (by cbv) (by cbv) (by cbv)
    · refine ⟨u32 s.first,?_,inputs ("s@1319.first",u32 s.first) (by simp [LexState.values])⟩
      exact scalarized_state fields "first" (Val.nat .u32 s.first) (by simp [stateFields]) "s@1319.first" (by cbv) (by cbv) (by cbv)
    · refine ⟨u32 s.second,?_,inputs ("s@1319.second",u32 s.second) (by simp [LexState.values])⟩
      exact scalarized_state fields "second" (Val.nat .u32 s.second) (by simp [stateFields]) "s@1319.second" (by cbv) (by cbv) (by cbv)
  · have equalName := List.mem_singleton.mp nameMember
    subst name
    exact ⟨u32 badCol,by
      simp only [scalarizedValue,
        show (("bad_col@1360".splitOn "@").head?).getD "bad_col@1360" = "bad_col" from by cbv,
        show ("bad_col@1360".splitOn ".").length = 1 from by cbv,
        Nat.lt_irrefl,↓reduceIte]
      simp [bad,Bind.bind,Except.bind,Pure.pure,Except.pure,scalarValue,Val.nat,u32,IntTy.width,Width.bits],inputs ("bad_col@1360",u32 badCol) (by simp)⟩

/-- A single field assignment already breaks declaration-order equality.
This is an entry-predicate limitation, not a counterexample to refinement. -/
theorem seen_write_changes_record_order (s : LexState) :
    (Target.field "s" "seen").write
      {locals := [("s",.record (stateFields s))],buffers := [],heap := {mem := fun _ => 0,initialized := fun _ => false}}
      (Val.nat .size (s.seen+1)) ≠
    .ok {locals := [("s",.record (stateFields {s with seen := s.seen+1}))],buffers := [],heap := {mem := fun _ => 0,initialized := fun _ => false}} := by
  intro equal
  have records := congrArg (fun result => result.map (fun c => c.locals)) equal
  simp [Target.write,Surface.Context.read,List.find?,Bind.bind,Except.bind,
    Pure.pure,Except.pure,Surface.Context.set,stateFields,Except.map] at records

#print axioms fields_of_state
#print axioms state_inouts
#print axioms seen_write_changes_record_order
end S6.ScanLine
