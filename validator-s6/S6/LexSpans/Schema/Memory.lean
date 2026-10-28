import S6.LexSpans.Schema.Contexts

/-!
[inferred] Successful layout reads return primitive source values. State field
reads retain the recursively checked name schema from their source record.
-- @ref LLP 0002.003.001#8-the-s6-pilot — preserve schema across shared memory operations.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
variable {context : Surface.Context} {target : Target}

theorem field_value (run : fieldValue fieldTy (fieldTy.read memory addr) = .ok value) : ValueOK value := by
  cases fieldTy with
  | bool => cases run; trivial
  | lane128 => cases run
  | int width sign tag =>
    cases width <;> cases sign <;> cases tag <;> cases run <;> rfl

theorem read_field (run : readField fullLayouts context b i field = .ok value) : ValueOK value := by
  obtain ⟨tuple,address,read⟩ := except_bind_ok run
  rcases tuple with ⟨buffer,fld,addr⟩
  exact field_value read

theorem target_read (contextOK : ContextOK context) (_targetOK : TargetOK target op)
    (run : target.read context = .ok value) : ValueOK value := by
  cases target with
  | «local» name => exact context_read contextOK run
  | memory buffer field address => exact field_value run
  | field name field =>
    obtain ⟨record,read,selected⟩ := except_bind_ok run
    exact get_field_ok (context_read contextOK read) selected

theorem target_lhs (contextOK : ContextOK context)
    (run : target.read context = .ok value) : LhsOK target op value := by
  cases target with
  | «local» name | memory buffer field address => trivial
  | field name field =>
    intro _ named
    obtain ⟨record,read,selected⟩ := except_bind_ok run
    exact get_field_type (context_read contextOK read) selected named
end S6.LexSpans.Schema
