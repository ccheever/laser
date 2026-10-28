import S6.LexSpans.ScanOutput

/-!
[inferred] The scan copy-out returns both mutable roots in written parameter
order, retaining all other root locals and the caller's permission lists.
-- @ref LLP 0002.003.001#8-the-s6-pilot — root scan source return and full shared heap.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {start finish : Nat} {frame : Frame}

structure ScanCaller (a : EntryInput) (before after_ : Scope) (current : LexState) (bad : Nat) : Prop where
  fields : Joint.FieldEntry.state after_ current
  schema : Schema.StateOK after_
  params : Parameters a after_
  badRead : machineRead after_.context after_.loans "bad_col" = .ok (Val.nat .u32 bad)
  other : ∀ name, name ≠ "s" → name ≠ "bad_col" →
    machineRead after_.context after_.loans name = machineRead before.context before.loans name
  loans : after_.loans = before.loans
  readonly : after_.readonly = before.readonly

theorem scan_source_copy (view : RootView a c source initial count)
    (endRead : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (posRead : machineRead source.context source.loans "pos" = .ok (Val.nat .size start))
    (badRead : machineRead source.context source.loans "bad_col" = .ok (Val.nat .u32 1))
    (badWritable : source.readonly.contains "bad_col" = false)
    (stateRead : machineRead source.context source.loans "s" = .ok (.record actual))
    (body : BodyPath fullLayouts fullProgram scanLine.body (rootScanScope source a actual start finish)
      (.returned (Val.nat .u32 code)) middle)
    (plain : Schema.ContextOK middle.context)
    (fields : FieldsAgree middle.context current)
    (column : middle.context.read "bad_col" = .ok (Val.nat .u32 bad)) :
    ∃ final, ExprPath fullLayouts fullProgram (.call "scan_line" rootScanArgs) source (Val.nat .u32 code) final ∧
      ScanCaller a source final current bad ∧ final.context.heap = middle.context.heap := by
  obtain ⟨actualFinal,recordRead,agree⟩ := fields_record fields
  let final := rootScanReturned source middle.context.heap actualFinal bad
  have copied : copyOut source.context middle.context [("s","s"),("bad_col","bad_col")] = .ok final.context :=
    root_scan_copy recordRead column
  have sourceCall : ExprPath fullLayouts fullProgram (.call "scan_line" rootScanArgs) source (Val.nat .u32 code) final :=
    ExprPath.call (fn := scanLine) rfl
      (root_scan_arguments view.params stateRead endRead posRead badRead (Bool.or_eq_false_iff.mp view.writableState).1 badWritable) body copied
  have noState := (Bool.or_eq_false_iff.mp view.writableState).2
  have noBad := read_loans_free badRead
  have finalRecord : machineRead final.context final.loans "s" = .ok (.record actualFinal) := by
    simp only [final,rootScanReturned,machineRead,noState,Bool.false_eq_true,↓reduceIte,
      read_set_other _ _ _ _ (by decide : "s" ≠ "bad_col"),read_set_record]
  have finalFields : Joint.FieldEntry.state final current := ⟨actualFinal,finalRecord,agree⟩
  have finalSchema : Schema.StateOK final :=
    ⟨actualFinal,finalRecord,Schema.context_read plain recordRead⟩
  have other : ∀ name, name ≠ "s" → name ≠ "bad_col" →
      machineRead final.context final.loans name = machineRead source.context source.loans name := by
    intro name stateDifferent badDifferent
    simp only [final,rootScanReturned,machineRead,read_set_other _ _ _ _ badDifferent,
      read_set_other _ _ _ _ stateDifferent,read_heap]
  have params : Parameters a final :=
    ⟨(other "b" (by decide) (by decide)).trans view.params.source,
      (other "toks" (by decide) (by decide)).trans view.params.tokens,
      (other "refs" (by decide) (by decide)).trans view.params.refs,
      (other "levels" (by decide) (by decide)).trans view.params.levels,
      (other "saved" (by decide) (by decide)).trans view.params.saved,
      (other "n" (by decide) (by decide)).trans view.params.n,
      (other "tok_cap" (by decide) (by decide)).trans view.params.cap,view.params.locals,view.params.free⟩
  have badFinal : machineRead final.context final.loans "bad_col" = .ok (Val.nat .u32 bad) := by
    simp only [final,rootScanReturned,machineRead,noBad,Bool.false_eq_true,↓reduceIte,Val.nat,read_set_scalar]
  exact ⟨final,sourceCall,⟨finalFields,finalSchema,params,badFinal,other,rfl,rfl⟩,rfl⟩

theorem ScanCaller.view (returned : ScanCaller a source final current bad)
    (view : RootView a c source initial count)
    (currentIR : RootSplit.Current a t current count)
    (consumedIR : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t final) : RootView a t final current count :=
  ⟨currentIR,returned.params,returned.fields,returned.schema,consumedIR,
    (returned.other "count" (by decide) (by decide)).trans view.countRead,
    (returned.other "consumed" (by decide) (by decide)).trans view.consumed,
    (by simpa only [returned.loans,returned.readonly] using view.writableState),
    (by simpa only [returned.loans,returned.readonly] using view.writableCount),
    (by simpa only [returned.loans,returned.readonly] using view.writableConsumed),heap⟩

theorem ScanCaller.root (returned : ScanCaller a source final current bad) : RootRest source final :=
  fun name absent => returned.other name (fun eq => absent (by simp [rootWorkingNames,eq]))
    (fun eq => absent (by simp [rootWorkingNames,eq]))

#print axioms scan_source_copy
end S6.LexSpans
