import S4Shape.V2.ScanJoint.AllocRead
import S4Shape.V2.ScanJoint.IdentifierEntry
import S4Shape.V2.IdentReadExec

-- @ref LLP 0002.003#118-s4-the-route — lift literal read certificates into the same joint path, preserving the existing scan checkpoint.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScanProgress (Sync Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem read_pair (sync : Sync o f v current cursor)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt codeV :: restV)
    (execF : execControl (controlReadAtom LaserFragment.fn_934.locals readonly (sourceLengths o.af)
        (byteFetch "b" o.af.source (o.af.n+64) f.state.mem))
      LaserFragment.fn_934.locals readonly (sourceLengths o.af) envF codeF = .ok (outF,.normal))
    (execV : execControl (controlReadAtom shapeScan.locals readonly (sourceLengths o.av)
        (byteFetch "b" o.av.source (o.av.n+64) v.state.mem))
      shapeScan.locals readonly (sourceLengths o.av) envV codeV = .ok (outV,.normal)) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧ t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  obtain ⟨t,checkedF,frameF,readF,afterF,_⟩ := execControlRead_sound lexerS3 o.af codeF
    {f with todo := restF} sync.frozenLive.shape sync.frozenLive.distinct agreeF
    (source_lengths sync.frozenInv.1) (source_fetch sync.frozenInv.1) execF
  have sourceV : IdentProof.VSource o.av v :=
    ⟨sync.contract,sync.variant_source,sync.source_initialized⟩
  obtain ⟨u,checkedV,frameV,readV,afterV,_⟩ := execControlRead_sound shapeProgram o.av codeV
    {v with todo := restV} sync.variantLive.shape sync.variantLive.distinct agreeV
    (IdentProof.v_source_lengths sourceV) (IdentProof.v_source_fetch sourceV) execV
  have callersF : t.callers = f.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = v.callers := by cases checkedV.segment <;> assumption
  have allocF := AllocReadEffect.of_read readF
  have allocV := AllocReadEffect.of_read readV
  have params (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ readonly :=
    protects name (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := ScanValues.Lockstep.effect_of_alloc_read sync.frozenLive frameF callersF
    (alloc_read_restrict allocF params)
  have effectV := ScanValues.Lockstep.effect_of_alloc_read sync.variantLive frameV callersV
    (alloc_read_restrict allocV (by intro name member; apply params name; rwa [ScanProgress.params_eq] at member))
  have pathF : Path lexerS3 o.af f t := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {f with todo := .stmt codeF :: restF} t at steps
    change AccessSafe lexerS3 o.af _ {f with todo := .stmt codeF :: restF} at safe
    rw [Split.restore_todo todoF] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,frameF,callersF⟩
  have pathV : Path shapeProgram o.av v u := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {v with todo := .stmt codeV :: restV} u at steps
    change AccessSafe shapeProgram o.av _ {v with todo := .stmt codeV :: restV} at safe
    rw [Split.restore_todo todoV] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have paired := paired_read pathF pathV effectF effectV
  have inv := invariant_alloc_read sync.frozenInv frameF allocF protects
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,allocV.params "i@1393" (protects _ (by simp [Scan.scanKeep]))]
    exact sync.cursorRead ("i@1393",u64 cursor) (by simp)
  have after := sync_after_read sync paired effectF effectV (by simp) inv endRead cursorRead (by simp)
  exact ⟨t,u,paired,after,afterF,afterV,
    by cases checkedF.segment <;> assumption,by cases checkedV.segment <;> assumption,
    (fun name member => by rw [frameF]; exact allocF.params name member),
    (fun name member => by rw [frameV]; exact allocV.params name member)⟩

#print axioms read_pair
end S4Shape.V2.ScanJoint
