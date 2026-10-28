import S6.ScanLine.Field

/-!
[inferred] All eight State observations survive a selected field update. The
machine's record order is preserved rather than treated as declaration order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full State and bad_col correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope} {context : Surface.Context} {before after_ : LexState}

theorem fields_update (fields : FieldsAgree context before) (old : (name,oldValue) ∈ stateFields before)
    (changed : ∀ field value, (field,value) ∈ stateFields after_ →
      (field = name ∧ value = newValue) ∨ (field ≠ name ∧ (field,value) ∈ stateFields before)) :
    FieldsAgree (fieldContext context "s" name newValue) after_ := by
  have read := fields name oldValue old
  constructor
  · intro field value member
    rcases changed field value member with ⟨rfl,rfl⟩ | ⟨different,original⟩
    · exact field_read_same read
    · rw [field_read_other read different]
      exact fields field value original
  · intro field absent
    have named : name ∈ stateNames := by
      simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at old
      rcases old with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> decide
    rw [field_read_other (other := field) read (fun equal => absent (equal.symm ▸ named))]
    exact (fields.missing field absent).trans (state_missing absent)

theorem fields_depth (fields : FieldsAgree context before) :
    FieldsAgree (fieldContext context "s" "depth" (Val.nat .size depth)) {before with depth} := by
  apply fields_update fields (by simp [stateFields] : ("depth",Val.nat .size before.depth) ∈ stateFields before)
  intro field value member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
  rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
  all_goals first | exact Or.inl ⟨rfl,rfl⟩ | exact Or.inr ⟨by decide,by simp [stateFields]⟩

theorem fields_seen (fields : FieldsAgree context before) :
    FieldsAgree (fieldContext context "s" "seen" (Val.nat .size seen)) {before with seen} := by
  apply fields_update fields (by simp [stateFields] : ("seen",Val.nat .size before.seen) ∈ stateFields before)
  intro field value member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
  rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
  all_goals first | exact Or.inl ⟨rfl,rfl⟩ | exact Or.inr ⟨by decide,by simp [stateFields]⟩

theorem fields_first (fields : FieldsAgree context before) :
    FieldsAgree (fieldContext context "s" "first" (Val.nat .u32 first)) {before with first} := by
  apply fields_update fields (by simp [stateFields] : ("first",Val.nat .u32 before.first) ∈ stateFields before)
  intro field value member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
  rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
  all_goals first | exact Or.inl ⟨rfl,rfl⟩ | exact Or.inr ⟨by decide,by simp [stateFields]⟩

theorem fields_second (fields : FieldsAgree context before) :
    FieldsAgree (fieldContext context "s" "second" (Val.nat .u32 second)) {before with second} := by
  apply fields_update fields (by simp [stateFields] : ("second",Val.nat .u32 before.second) ∈ stateFields before)
  intro field value member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
  rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
  all_goals first | exact Or.inl ⟨rfl,rfl⟩ | exact Or.inr ⟨by decide,by simp [stateFields]⟩

theorem fields_ntok (fields : FieldsAgree context before) :
    FieldsAgree (fieldContext context "s" "ntok" (Val.nat .size ntok)) {before with ntok} := by
  apply fields_update fields (by simp [stateFields] : ("ntok",Val.nat .size before.ntok) ∈ stateFields before)
  intro field value member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
  rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
  all_goals first | exact Or.inl ⟨rfl,rfl⟩ | exact Or.inr ⟨by decide,by simp [stateFields]⟩

theorem field_machine_read (available : s.loans.contains root = false)
    (read : (do getField (← s.context.read root) name) = .ok value) :
    (do getField (← machineRead s.context s.loans root) name) = .ok value := by
  simpa only [machineRead,available,Bool.false_eq_true,↓reduceIte] using read

theorem CursorScope.put_field {cursor finish : Nat} (header : CursorScope a s cursor finish)
    (read : (do getField (← s.context.read root) field) = .ok old)
    (buffer : "b" ≠ root) (index : "i" ≠ root) (limit : "end" ≠ root) :
    CursorScope a (putField s root field value) cursor finish := by
  have effect := field_effect (value := value) read
  have sourceRead := (effect.machineRead (by simpa using buffer)).trans header.view.read
  have view : SourceView a (putField s root field value) := by
    refine ⟨?_,header.view.maxInput,header.view.nowrap,?_,sourceRead⟩
    · simp [Surface.Context.buffer,context_read_of_machine_read sourceRead,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · intro n bound
      simpa only [effect.heap] using header.view.initialized n bound
  exact ⟨view,(effect.machineRead (by simpa using index)).trans header.cursor,
    (effect.machineRead (by simpa using limit)).trans header.limit,header.writeCursor,
    ⟨header.caller.state,header.caller.column,header.caller.kind⟩,header.locals⟩

#print axioms fields_update
end S6.ScanLine
