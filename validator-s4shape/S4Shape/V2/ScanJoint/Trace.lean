import S4Shape.V2.ScanJoint.Relation

-- @ref LLP 0002.003#118-s4-the-route — recover empty ordered store traces from actual safe paths and no-write effects.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Origin Path)
open ScanMemory (Trace Write)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem ty_bytes_positive (ty : Ty) : 0 < ty.bytes := by
  cases ty <;> simp [Ty.bytes,Width.bits] <;> split <;> decide

theorem trace_nil_of_effect (path : Path p a c t)
    (effect : Effect fn c t (fun _ => False) mutable) : Trace c.state t.state [] := by
  obtain ⟨ws,trace⟩ := ScanMemory.steps_trace path.steps path.safe
  obtain ⟨_,_,_,_,_,_,_,_,delta,accesses,bounded⟩ := effect
  have within := trace.within_of_log (allowed := fun _ => False) accesses bounded
  have empty : ws = [] := by
    apply List.eq_nil_iff_forall_not_mem.mpr
    intro w member
    exact within w member 0 (ty_bytes_positive w.ty)
  exact empty ▸ trace

theorem paired_read (frozen : Path lexerS3 o.af c f) (variant : Path shapeProgram o.av d v)
    (effectF : Effect LaserFragment.fn_934 c f (fun _ => False) mutableF)
    (effectV : Effect shapeScan d v (fun _ => False) mutableV) : PairedPath o c d f v :=
  ⟨frozen,variant,[],trace_nil_of_effect frozen effectF,trace_nil_of_effect variant effectV⟩

end S4Shape.V2.ScanJoint
