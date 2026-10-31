import SDscan.Split.InlineIdent.ScalarHelper.Loop

/-! [inferred] A complete bounded scalar scan has the same least-boundary specification.
-- @ref LLP 0002.003#34-producers — the source witness remains finite without requiring a false predicate at its logical limit.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem scalar_scan_boundary (keep : Nat → Bool) (fuel cursor : Nat)
    (inside : Spec.scan keep fuel cursor < cursor+fuel) :
    keep (Spec.scan keep fuel cursor) = false := by
  induction fuel generalizing cursor with
  | zero => simp [Spec.scan] at inside
  | succ fuel ih =>
    simp only [Spec.scan] at inside ⊢
    split
    · rename_i accepted
      rw [if_pos accepted] at inside
      exact ih (cursor+1) (by omega)
    · rename_i stopped
      simpa using stopped

theorem scalar_scan_least (keep : Nat → Bool) (start limit : Nat) (bound : start ≤ limit) :
    ScanSpec.LeastBoundary keep start limit (Spec.scan keep (limit-start) start) := by
  have bounds := Showcase.scan_bounds keep (limit-start) start
  refine ⟨bounds.1,by omega,Showcase.scan_before keep (limit-start) start,?_⟩
  intro inside
  exact scalar_scan_boundary keep (limit-start) start (by omega)

structure ScalarScanWitness (a : EntryInput) (base : Addr) (s : FragmentV1Machine.State) (start limit : Nat) where
  finish : Nat
  least : ScanSpec.LeastBoundary (ScanSpec.identKeep s.machine.mem a.source) start limit finish
  path : ScalarLoopWitness base s finish

theorem scalar_scan (a : EntryInput) (base : Addr) (s : FragmentV1Machine.State) (start limit : Nat)
    (context : ScalarContext a s.machine.mem limit s start) (startLimit : start ≤ limit)
    (pc : s.machine.pc = base+7328) : Nonempty (ScalarScanWitness a base s start limit) := by
  let finish := Spec.scan (ScanSpec.identKeep s.machine.mem a.source) (limit-start) start
  have least := scalar_scan_least (ScanSpec.identKeep s.machine.mem a.source) start limit startLimit
  obtain ⟨path⟩ := scalar_loop (finish-start+1) a s.machine.mem base finish limit start s context
    (by omega) least.1 least.2.1 least.2.2.1 least.2.2.2 pc
  exact ⟨⟨finish,least,path⟩⟩

#print axioms scalar_scan
end SDscan.Split.InlineIdent.ScalarHelper
