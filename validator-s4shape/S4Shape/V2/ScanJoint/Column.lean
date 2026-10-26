import S4Shape.V2.ScanJoint.State
import S4Shape.V2.ScanValues.Column
import Validator.Showcase.LexerCore.ScanIdentPunct.Column

-- @ref LLP 0002.003#118-s4-the-route — retain joint byte, cell and scalar facts through the common diagnostic-column update.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def columnKeep := Scan.Column.keep ++ ["c@1484","begin@1610"]

theorem column_pair (sync : Sync o f v current cursor)
    (argumentsF : Inputs f (Scan.Column.inputEnv cursor current.base))
    (argumentsV : Inputs v (ScanValues.Column.inputEnv cursor current.base))
    (todoF : f.todo = .stmt Scan.bodyLeftTail :: restF)
    (todoV : v.todo = .stmt ScanValues.Column.code :: restV) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      Inputs u [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      (∀ name ∈ ["c@1484","begin@1610"], t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ ["c@1484","begin@1610"], u.frame.read u.state name = v.frame.read v.state name) ∧
      t.todo = restF ∧ u.todo = restV := by
  have base : current.base ≤ cursor := by
    have baseEq := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
    have ordered := sync.frozenInv.2.2.2.2.1
    have initialBase : o.initial.base ≤ o.start := by
      obtain ⟨_,_,_,_,_,base,_⟩ := o.ready
      exact base
    omega
  have bound : cursor ≤ 16777214 := by
    have := sync.cursor_bound
    have := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have avoidF : ScanSplit.IdentPunct.Avoids ["c@1484","begin@1610"] Scan.bodyLeftTail := by
    simp [ScanSplit.IdentPunct.Avoids,Scan.Column.body_shape,Scan.Column.arithmetic_shape,
      Scan.Column.conversion_shape,Scan.Column.write_shape]
  have avoidV : ScanSplit.IdentPunct.Avoids ["c@1484","begin@1610"] ScanValues.Column.code := by
    simp [ScanSplit.IdentPunct.Avoids,ScanValues.Column.code_shape,ScanValues.Column.arithmetic_shape,
      ScanValues.Column.conversion_shape,ScanValues.Column.write_shape]
  have execF := (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.Column.keep
    LaserFragment.fn_934.locals noLengths Scan.bodyLeftTail avoidF
    (Scan.Column.inputEnv cursor current.base)).trans
      (Scan.Column.column_exec _ Scan.Column.declarations cursor current.base base bound)
  have execV := (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] ScanValues.Column.keep
    shapeScan.locals noLengths ScanValues.Column.code avoidV
    (ScanValues.Column.inputEnv cursor current.base)).trans
      (ScanValues.Column.column_exec cursor current.base base bound)
  obtain ⟨t,pathF,_,frameF,localF,agreeF,todoT⟩ := ScanValues.Lockstep.scalar_path
    (p := lexerS3) (a := o.af) sync.frozenLive (Simple.agrees_of_inputs argumentsF) todoF execF
  obtain ⟨u,pathV,_,frameV,localV,agreeV,todoU⟩ := ScanValues.Lockstep.scalar_path
    (p := shapeProgram) (a := o.av) sync.variantLive (Simple.agrees_of_inputs argumentsV) todoV execV
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (notBad : name ∉ ["bad_col@1360"]) : name ∈ columnKeep := by
    apply List.mem_append_left
    apply List.mem_filter.mpr
    refine ⟨List.mem_append_left _ (Scan.scan_readonly ▸ formal),?_⟩
    simpa using notBad
  have effectF : Effect LaserFragment.fn_934 f t (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except sync.frozenLive frameF pathF.callers localF protects
  have effectV : Effect shapeScan v u (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except sync.variantLive frameV pathV.callers localV
      (by intro name formal readonly; apply protects name; rwa [ScanProgress.params_eq] at formal; exact readonly)
  have paired := paired_read pathF pathV effectF effectV
  obtain ⟨known,checked,_,inv,knownEffect,_⟩ := Scan.Column.checked o.af {f with todo := restF}
    o.initial current o.start o.finish cursor o.available (Split.live_todo sync.frozenLive _)
    sync.frozenInv (by
      obtain ⟨_,_,_,_,_,base,rest⟩ := o.ready
      exact base) argumentsF
  have knownTodo : known.todo = restF := by cases checked.segment <;> assumption
  have knownSteps := checked.segment.path
  change Steps lexerS3 checked.count {f with todo := .stmt Scan.bodyLeftTail :: restF} known at knownSteps
  rw [Split.restore_todo todoF] at knownSteps
  have equal := paths_same_continuation pathF.steps knownSteps (todoT.trans knownTodo.symm)
    (pathF.callers.trans knownEffect.2.1.symm)
  have afterInv : ScanInvariant o.af t o.initial current o.start o.finish cursor o.available := equal ▸ inv
  have badF : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agreeF
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rfl
  have badV : Inputs u [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rfl
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (by simp [Scan.Column.keep,Scan.scanKeep,Scan.scanReadonly])]
    exact sync.cursorRead ("i@1393",u64 cursor) (by simp)
  have after := sync_after_read sync paired effectF effectV (by simp [scanMutable])
    afterInv endRead cursorRead (by
      intro name member; rcases List.mem_singleton.mp member with rfl
      exact (badF ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)).trans
        (badV ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)).symm)
  exact ⟨t,u,paired,after,badF,badV,
    (fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name (List.mem_append_right _ member)),
    (fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name (List.mem_append_right _ member)),todoT,todoU⟩

#print axioms column_pair
end S4Shape.V2.ScanJoint
