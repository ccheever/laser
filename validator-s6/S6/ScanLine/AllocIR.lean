import S6.ScanLine.ReadIR
import S6.ScanLine.CallScope
import Validator.Showcase.FragmentV1Rules.AllocLoops

/-!
[inferred] Read-only stages and real calls compose through one allocated path.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain caller locals across numeric helper allocation.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
variable {c t : Config}

theorem read_path_alloc (path : CoreRules.ReadPath lexerS3 a keep c t)
    (subset : ∀ name ∈ fewer, name ∈ keep) : AllocReadPath lexerS3 a fewer c t := by
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  exact ⟨n,steps,safe,immutable,frame,callers,AllocReadEffect.of_read (restrict_read effect subset)⟩

theorem alloc_path_shared (path : AllocReadPath lexerS3 a Scan.scanReadonly c t)
    (shared : SharedStateAgree scanLineFn c.frame c.state context) :
    SharedStateAgree scanLineFn c.frame t.state context := by
  obtain ⟨_,_,_,_,_,_,effect⟩ := path
  exact shared_alloc_read_effect shared effect

theorem alloc_path_live (path : AllocReadPath lexerS3 a keep c t) (live : LiveFrame scanLineFn c) : LiveFrame scanLineFn t := by
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := path
  exact live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)

theorem alloc_path_source (path : AllocReadPath lexerS3 a keep c t) (src : Source a c) : Source a t := by
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  exact source_of_same_bytes src frame effect.memory effect.initialized

theorem alloc_path_pool (path : AllocReadPath lexerS3 a keep c t) (pool : Pool a c) : Pool a t := by
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  exact pool_of_same_bytes pool frame effect.memory effect.initialized

theorem alloc_checked_normal (path : AllocReadPath lexerS3 a keep {c with todo := .stmt stmt::c.todo} t)
    (rest : t.todo = c.todo) : Checked lexerS3 a stmt c .normal [] t := by
  obtain ⟨n,steps,safe,immutable,_,callers,_⟩ := path
  exact ⟨n,.normal steps rest callers,safe,immutable⟩

theorem alloc_checked_return (path : AllocReadPath lexerS3 a keep {c with todo := .stmt stmt::c.todo} t)
    (pending : t.todo = .stmt (.ret expressions)::rest)
    (values : evalList t.frame t.state expressions = .ok result) : Checked lexerS3 a stmt c .returned result t := by
  obtain ⟨n,steps,safe,immutable,_,callers,_⟩ := path
  exact ⟨n,.returned steps pending callers values,safe,immutable⟩

end S6.ScanLine
