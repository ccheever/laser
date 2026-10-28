import S6.ScanLine.PunctHeadSource
import S6.ScanLine.PunctDepthJoint

/-!
[inferred] The one/two-byte charge uses the same generic conditional and checked
addition rules. All State fields survive the cursor-only source update.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation cursor progress.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s t : Scope} {state : LexState} {bad : Nat}

def punctAdvanceSource : Surface.Stmt := (punctuation[2]?).getD .breakLoop
def punctAdvanceFinal (s : Scope) (cursor code : Nat) : Scope := put s "i" (Val.nat .size (cursor+punctStep code))

theorem punct_advance_source_shape : punctAdvanceSource = .addAssign (.local "i")
    (.conditional (.binary .le (.var "kind") (.num .u32 22)) (.num .size 2) (.num .size 1)) := rfl

theorem punct_advance_source (header : CursorScope a s cursor finish)
    (kindRead : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 code)) (kindBound : code ≤ 41)
    (bound : cursor+punctStep code ≤ IntTy.size.max) :
    Prefix fullLayouts fullProgram [punctAdvanceSource] s .normal (punctAdvanceFinal s cursor code) := by
  rw [punct_advance_source_shape]
  have test := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (ExprPath.var kindRead)
    (ExprPath.num (k := .u32) (n := 22) (by decide)) (op := .le) rfl rfl
    (by change code < 2^32; omega) (by decide) rfl
  have amount : ExprPath fullLayouts fullProgram
      (.conditional (.binary .le (.var "kind") (.num .u32 22)) (.num .size 2) (.num .size 1)) s
      (Val.nat .size (punctStep code)) s := by
    apply ExprPath.conditional test
    by_cases pair : code ≤ 22
    · simpa only [pair,decide_true,ite_true,punctStep] using
        (ExprPath.num (layouts := fullLayouts) (p := fullProgram) (s := s) (k := .size) (n := 2) (by decide))
    · simpa only [pair,decide_false,Bool.false_eq_true,ite_false,punctStep] using
        (ExprPath.num (layouts := fullLayouts) (p := fullProgram) (s := s) (k := .size) (n := 1) (by decide))
  apply Prefix.addLocal (v := Val.nat .size (cursor+punctStep code)) header.writeCursor (context_read_of_machine_read header.cursor) amount
  · exact (size_add_range cursor (punctStep code)
      (by change cursor < 2^64; change cursor+punctStep code ≤ 9007199254740991 at bound; omega)
      (by change punctStep code < 2^64; unfold punctStep; split <;> decide)).trans (by simp [bound])
  · exact Prefix.nil

theorem fields_local (fields : FieldsAgree s.context state) (effect : LocalEffect writes s t) (untouched : "s" ∉ writes) :
    FieldsAgree t.context state := by
  constructor
  · intro name value member
    simp only [effect.reads "s" untouched]
    exact fields name value member
  · intro name absent
    simp only [effect.reads "s" untouched]
    exact fields.missing name absent

theorem state_bundle_kept : ∀ nv ∈ state.values "s@1319" ++ [("bad_col@1360",u32 bad)], nv.1 ∈ Scan.scanReadonly := by
  intro nv member
  simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl <;> simp [Scan.scanReadonly]

end S6.ScanLine
