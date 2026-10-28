import S6.ScanLine.PunctDepthValues

/-!
[inferred] One generic record update handles every opening/closing bracket.
The false choices are empty prefixes; no per-bracket execution history exists.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source bracket-depth updates.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope} {byte : BitVec 8}

def punctOpened (s : Scope) (byte : BitVec 8) (depth : Nat) : Scope :=
  if opens byte then putField s "s" "depth" (Val.nat .size (depth+1)) else s

def punctClosed (s : Scope) (byte : BitVec 8) (depth : Nat) : Scope :=
  if closes byte && decide (0 < depth) then putField s "s" "depth" (Val.nat .size (depth-1)) else s

theorem punct_open_source (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (bound : state.depth+1 ≤ IntTy.size.max) :
    Prefix fullLayouts fullProgram [punctOpenSource] s .normal (punctOpened s byte state.depth) := by
  rw [punct_open_source_shape]
  apply Prefix.branch (punct_open_test byteRead)
  have read := fields "depth" (Val.nat .size state.depth) (by simp [stateFields])
  by_cases yes : opens byte = true
  · simp only [yes,ite_true,List.append_nil,punctOpened]
    apply Prefix.addField (value := Val.nat .size (state.depth+1)) header.caller.state (field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2 read) read
      (ExprPath.num (k := .size) (n := 1) (by decide))
    · exact (size_add_range state.depth 1 (by change state.depth < 2^64; change state.depth+1 ≤ 9007199254740991 at bound; omega) (by decide)).trans (by simp [bound])
    · exact Prefix.nil
  · have no : opens byte = false := Bool.eq_false_iff.mpr yes
    simp only [no,Bool.false_eq_true,ite_false,List.append_nil,punctOpened]
    exact Prefix.nil

theorem punct_open_fields (fields : FieldsAgree s.context state) :
    FieldsAgree (punctOpened s byte state.depth).context {state with depth := opened byte state.depth} := by
  cases yes : opens byte
  · simpa only [punctOpened,opened,yes,Bool.false_eq_true,ite_false] using fields
  · simpa only [punctOpened,opened,yes,ite_true,putField] using (fields_depth (depth := state.depth+1) fields)

theorem punct_open_header (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state) :
    CursorScope a (punctOpened s byte state.depth) cursor finish := by
  cases yes : opens byte
  · simpa only [punctOpened,yes,Bool.false_eq_true,ite_false] using header
  · simpa only [punctOpened,yes,ite_true] using
      (header.put_field (value := Val.nat .size (state.depth+1)) (fields "depth" (Val.nat .size state.depth) (by simp [stateFields])) (by decide) (by decide) (by decide))

theorem punct_open_effect (fields : FieldsAgree s.context state) : LocalEffect ["s"] s (punctOpened s byte state.depth) := by
  cases yes : opens byte
  · simpa only [punctOpened,yes,Bool.false_eq_true,ite_false] using (LocalEffect.refl (writes := ["s"]) (s := s))
  · simpa only [punctOpened,yes,ite_true] using
      (field_effect (value := Val.nat .size (state.depth+1)) (fields "depth" (Val.nat .size state.depth) (by simp [stateFields])))

theorem punct_close_source (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (bound : state.depth ≤ IntTy.size.max) :
    Prefix fullLayouts fullProgram [punctCloseSource] s .normal (punctClosed s byte state.depth) := by
  rw [punct_close_source_shape]
  have read := fields "depth" (Val.nat .size state.depth) (by simp [stateFields])
  have typed := field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2 read
  have small : state.depth < 2^64 := by change state.depth ≤ 9007199254740991 at bound; omega
  apply Prefix.branch (punct_close_test byteRead typed small)
  by_cases yes : (closes byte && decide (0 < state.depth)) = true
  · have positive : 1 ≤ state.depth := by
      have parts : closes byte = true ∧ 0 < state.depth := by simpa only [Bool.and_eq_true,decide_eq_true_eq] using yes
      omega
    simp only [yes,ite_true,List.append_nil,punctClosed]
    apply Prefix.subField (value := Val.nat .size (state.depth-1)) header.caller.state typed read (ExprPath.num (k := .size) (n := 1) (by decide))
    · exact (checked_nat (op := .sub) .size state.depth 1 small (by decide)).trans (by simp [positive])
    · exact Prefix.nil
  · have no : (closes byte && decide (0 < state.depth)) = false := Bool.eq_false_iff.mpr yes
    simp only [no,Bool.false_eq_true,ite_false,List.append_nil,punctClosed]
    exact Prefix.nil

theorem punct_close_fields (fields : FieldsAgree s.context state) :
    FieldsAgree (punctClosed s byte state.depth).context {state with depth := closed byte state.depth} := by
  cases yes : closes byte && decide (0 < state.depth)
  · simpa only [punctClosed,closed,yes,Bool.false_eq_true,ite_false] using fields
  · simpa only [punctClosed,closed,yes,ite_true,putField] using (fields_depth (depth := state.depth-1) fields)

theorem punct_close_header (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state) :
    CursorScope a (punctClosed s byte state.depth) cursor finish := by
  cases yes : closes byte && decide (0 < state.depth)
  · simpa only [punctClosed,yes,Bool.false_eq_true,ite_false] using header
  · simpa only [punctClosed,yes,ite_true] using
      (header.put_field (value := Val.nat .size (state.depth-1)) (fields "depth" (Val.nat .size state.depth) (by simp [stateFields])) (by decide) (by decide) (by decide))

theorem punct_close_effect (fields : FieldsAgree s.context state) : LocalEffect ["s"] s (punctClosed s byte state.depth) := by
  cases yes : closes byte && decide (0 < state.depth)
  · simpa only [punctClosed,yes,Bool.false_eq_true,ite_false] using (LocalEffect.refl (writes := ["s"]) (s := s))
  · simpa only [punctClosed,yes,ite_true] using
      (field_effect (value := Val.nat .size (state.depth-1)) (fields "depth" (Val.nat .size state.depth) (by simp [stateFields])))

#print axioms punct_open_source
#print axioms punct_close_source
end S6.ScanLine
