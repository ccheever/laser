import S6.LexSpans.SourceAsserts
import S6.LexSpans.Parameters
import S6.ScanLine.EmitScope

/-!
[inferred] Execute the fresh State literal, count binding and both Level[0]
stores. The final Scope is the actual source update sequence, including readonly
metadata. The nine field bytes are initialized; Level padding is untouched.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual source root initialization.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev indentField : Field := ⟨"indent",0,.int .w64 .unsigned .size⟩
abbrev attributesField : Field := ⟨"attributes",8,.bool⟩

def literalScope (entry : Scope) : Scope :=
  bind entry "s" true (.record (stateFields freshState))
def countScope (entry : Scope) : Scope :=
  bind (literalScope entry) "count" true (Val.nat .size 1)
def indentScope (a : EntryInput) (entry : Scope) : Scope :=
  storeField (countScope entry) (recordAddress a.scratch 0 0) indentField (u64 0)
def attributesScope (a : EntryInput) (entry : Scope) : Scope :=
  storeField (indentScope a entry) (recordAddress a.scratch 0 8) attributesField (.bool true)
def initializedScope (a : EntryInput) (entry : Scope) : Scope :=
  bind (attributesScope a entry) "consumed" true (Val.nat .size a.n)

theorem initialized_parameters (params : Parameters a entry) :
    Parameters a (initializedScope a entry) :=
  (((params.bind (name := "s") (by decide)).bind (name := "count") (by decide)).store.store).bind
    (name := "consumed") (by decide)

theorem initialized_state (params : Parameters a entry) :
    Joint.FieldEntry.state (initializedScope a entry) freshState := by
  obtain ⟨actual,read,agree⟩ := state_literal_entry entry (params.locals "s" (by decide))
  have next : machineRead (countScope entry).context (countScope entry).loans "s" =
      .ok (.record actual) := (read_bind_other (by decide : "s" ≠ "count")).trans read
  have last : machineRead (initializedScope a entry).context (initializedScope a entry).loans "s" =
      .ok (.record actual) := (read_bind_other (by decide : "s" ≠ "consumed")).trans next
  exact ⟨actual,last,agree⟩

theorem source_initialization (contract : LexSpansEntry a c entry) :
    ScanLine.Prefix fullLayouts fullProgram (lexSpans.body.take 10) entry .normal (initializedScope a entry) := by
  have params := Parameters.of_entry contract
  have hn : a.n ≤ 16777214 := contract.1.1.1.1
  have nowrap := RootSplit.Init.level_nowrap contract.1
  have alignment := (contract.1.1.1.2.2.2.2.2.2.1 _ (RootSplit.Init.levelRegion_member a)).2.2
  have nBound : a.n ≤ IntTy.size.max := by change a.n ≤ 9007199254740991; omega
  have afterState := params.bind (name := "s") (value := .record (stateFields freshState)) (mutable_ := true) (by decide)
  have afterCount := afterState.bind (name := "count") (value := Val.nat .size 1) (mutable_ := true) (by decide)
  have afterIndent := afterCount.store (addr := recordAddress a.scratch 0 0) (fld := indentField) (value := u64 0)
  have target0 := full_level_address (ctx := (countScope entry).context)
    (buffer_of_machine_read afterCount.levels) (fld := indentField) (field := "indent") (index := 0) (write := true)
    rfl (by decide) nowrap alignment (by decide) (by decide) (by intro bad; cases bad)
  have target8 := full_level_address (ctx := (indentScope a entry).context)
    (buffer_of_machine_read afterIndent.levels) (fld := attributesField) (field := "attributes") (index := 0) (write := true)
    rfl (by decide) nowrap alignment (by decide) (by decide) (by intro bad; cases bad)
  have consumed : ScanLine.Prefix fullLayouts fullProgram [.letMut "consumed" (.var "n")]
      (attributesScope a entry) .normal (initializedScope a entry) :=
    ScanLine.Prefix.letMut (ExprPath.var afterIndent.store.n) ScanLine.Prefix.nil
  have stores : ScanLine.Prefix fullLayouts fullProgram
      [.set (.element "levels" (.num .size 0) "indent") (.num .size 0),
       .set (.element "levels" (.num .size 0) "attributes") (.boolean true),
       .letMut "consumed" (.var "n")]
      (countScope entry) .normal (initializedScope a entry) := by
    intro suffix flow final rest
    apply BodyPath.setElement (ExprPath.num (k := .size) (n := 0) (by decide)) (nat_value .size 0 (by decide)) target0
      (ExprPath.num (k := .size) (n := 0) (by decide)) (storeField_scalar (kind := .size) (by rfl))
    exact BodyPath.setElement (ExprPath.num (k := .size) (n := 0) (by decide)) (nat_value .size 0 (by decide)) target8
      ExprPath.boolean (storeField_bool (by rfl)) (consumed suffix flow final rest)
  have locals : ScanLine.Prefix fullLayouts fullProgram
      [.letMut "s" stateLiteral,.binding true "count" (some (.int .size)) (.num .size 1),
       .set (.element "levels" (.num .size 0) "indent") (.num .size 0),
       .set (.element "levels" (.num .size 0) "attributes") (.boolean true),
       .letMut "consumed" (.var "n")] entry .normal (initializedScope a entry) :=
    ScanLine.Prefix.letMut (state_literal_path entry)
      (ScanLine.Prefix.binding (ExprPath.num (k := .size) (n := 1) (by decide)) stores)
  exact (source_assertions contract).append locals

theorem initialization_memory :
    (initializedScope a entry).context.heap.mem = (RootSplit.Init.model a entry.context.heap).mem := rfl

theorem initialization_initialized :
    (initializedScope a entry).context.heap.initialized = (RootSplit.Init.model a entry.context.heap).initialized := rfl

#print axioms source_initialization
#print axioms initialized_state
end S6.LexSpans
