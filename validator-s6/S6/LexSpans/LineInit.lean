import S6.LexSpans.InitialJoint
import S6.LexSpans.State
import S6.LexSpans.PhysicalSource

/-!
[inferred] The real line increment moves line to the front of State; the next
cursor binding preserves that record and all other parameter permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — inhabited source State after the line prelude.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def raisedScope (s : Scope) (state : LexState) : Scope :=
  putField s "s" "line" (Val.nat .u32 (state.line+1))
def lineScope (s : Scope) (state : LexState) : Scope :=
  bind (raisedScope s state) "physical_end" true (Val.nat .size state.base)
def lineSource : List Surface.Stmt :=
  [.addAssign (.field "s" "line") (.num .u32 1),.letMut "physical_end" (.field "s" "base")]

theorem line_source (state : Joint.FieldEntry.state s current)
    (writable : (s.readonly.contains "s" || s.loans.contains "s") = false)
    (bound : current.line+1 ≤ IntTy.u32.max) :
    ScanLine.Prefix fullLayouts fullProgram lineSource s .normal (lineScope s current) := by
  have plain := (state_fields state) "line" (Val.nat .u32 current.line) (by simp [stateFields])
  have target := state_read state (by rfl : getField (.record (stateFields current)) "line" = .ok (Val.nat .u32 current.line))
  have next : Joint.FieldEntry.state (raisedScope s current) (RootPhysical.raised current) :=
    state_put state (by decide : "line" ∈ stateNames)
  have base : ExprPath fullLayouts fullProgram (.field "s" "base") (raisedScope s current)
      (Val.nat .size current.base) (raisedScope s current) :=
    ExprPath.field (state_read next (by rfl))
  apply ScanLine.Prefix.addField (value := Val.nat .u32 (current.line+1)) writable target plain (ExprPath.num (k := .u32) (n := 1) (by decide))
  · have small : current.line < 2^32 := by change current.line+1 ≤ 4294967295 at bound; omega
    exact (checked_nat .u32 current.line 1 small (by decide)).trans (by simpa only [bound,ite_true])
  · exact ScanLine.Prefix.letMut base ScanLine.Prefix.nil

theorem line_state (state : Joint.FieldEntry.state s current) :
    Joint.FieldEntry.state (lineScope s current) (RootPhysical.raised current) := by
  obtain ⟨actual,read,agree⟩ := state_put state (n := current.line+1) (by decide : "line" ∈ stateNames)
  exact ⟨actual,(read_bind_other (by decide : "s" ≠ "physical_end")).trans read,agree⟩

theorem line_effect (state : Joint.FieldEntry.state s current) :
    LocalEffect ["s","physical_end"] s (lineScope s current) := by
  have plain := (state_fields state) "line" (Val.nat .u32 current.line) (by simp [stateFields])
  have first := (field_effect (value := Val.nat .u32 (current.line+1)) plain).widen
    (by intro name member; simp only [List.mem_singleton] at member; subst name; simp : ∀ name ∈ ["s"], name ∈ ["s","physical_end"])
  exact first.trans (LocalEffect.bind (by simp))

theorem line_parameters (params : Parameters a s) (state : Joint.FieldEntry.state s current) :
    Parameters a (lineScope s current) :=
  (params.state_put state (by decide : "line" ∈ stateNames)).bind (by decide : "physical_end" ∉ parameterNames)

#print axioms line_source
#print axioms line_state
end S6.LexSpans
