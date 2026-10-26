import S4Shape.V2.ScanJoint.Trace
import S4Shape.V2.ScanValues.LockstepSpine

-- @ref LLP 0002.003#118-s4-the-route — restore the existing scan checkpoint after actual paired scalar chunks, without relating private roots.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- The existing continuation order also identifies normal checkpoints. This
lets a strengthened replay reuse S3's invariant at the same literal cut. -/
theorem paths_same_continuation (first : Steps p n c t) (second : Steps p k c u)
    (tasks : t.todo = u.todo) (callers : t.callers = u.callers) : t = u := by
  have stackEq : ScanMemory.ControlOrder.stack t = ScanMemory.ControlOrder.stack u := by
    simp only [ScanMemory.ControlOrder.stack,tasks,callers]
  by_cases bound : n ≤ k
  · have suffix_ := ScanMemory.ControlOrder.cancel_prefix first second bound
    rcases ScanMemory.ControlOrder.steps_decrease suffix_ with same | less
    · exact same.symm
    · exact False.elim (ScanMemory.ControlOrder.stack_irrefl _ (stackEq ▸ less))
  · have suffix_ := ScanMemory.ControlOrder.cancel_prefix second first (by omega)
    rcases ScanMemory.ControlOrder.steps_decrease suffix_ with same | less
    · exact same
    · exact False.elim (ScanMemory.ControlOrder.stack_irrefl _ (stackEq.symm ▸ less))

theorem sync_after_read (sync : Sync o f v current cursor)
    (path : PairedPath o f v t u)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False) changed)
    (effectV : Effect shapeScan v u (fun _ => False) changed)
    (mutable : ∀ name ∈ changed, name ∈ scanMutable)
    (inv : ScanInvariant o.af t o.initial current o.start o.finish cursor o.available)
    (endRead : Inputs t [("end@1289",u64 o.finish)])
    (cursorRead : Inputs u [("i@1393",u64 cursor)])
    (changedReads : ∀ name ∈ changed, t.frame.read t.state name = u.frame.read u.state name) :
    Sync o t u current cursor := by
  have localF : Effect LaserFragment.fn_934 f t
      (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectF.weaken (fun _ h => False.elim h)).allow_mutable mutable
  have localV : Effect shapeScan v u
      (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectV.weaken (fun _ h => False.elim h)).allow_mutable mutable
  have memV : u.state.mem = v.state.mem := funext fun addr => (effectV.2.2.2.2.1 addr (by simp)).1
  have initV : u.state.initialized = v.state.initialized := funext fun addr => (effectV.2.2.2.2.1 addr (by simp)).2
  refine ⟨Split.live_after sync.frozenLive effectF,Split.live_after sync.variantLive effectV,
    inv,sync.flags,endRead,effectF.1.trans sync.frozenFrame,effectV.1.trans sync.variantFrame,
    effectF.2.1.trans sync.frozenCallers,effectV.2.1.trans sync.variantCallers,?_,cursorRead,?_,
    sync.frozenEffect.trans localF,sync.variantEffect.trans localV,
    immutable_trans sync.frozenImmutable path.frozen.immutable,
    immutable_trans sync.variantImmutable path.variant.immutable,
    by rw [memV]; exact sync.contract,
    by simpa only [PoolsReady,effectV.1,memV,initV] using sync.pools⟩
  · intro name formal
    by_cases updated : name ∈ changed
    · exact changedReads name updated
    · exact (effectF.2.2.2.2.2.2.2.1 name formal updated).trans
        ((sync.formals name formal).trans
          (effectV.2.2.2.2.2.2.2.1 name (by rw [ScanProgress.params_eq]; exact formal) updated).symm)
  · obtain ⟨ws,traceF,traceV⟩ := path.stores
    intro addr visible
    obtain ⟨mem,init⟩ := sync.memory addr visible
    exact ScanMemory.traces_agree traceF traceV mem init

theorem todo_pair (o : ScanProgress.Origin) (c d : Config)
    (first : step lexerS3 c = .next {c with todo := tasksF})
    (second : step shapeProgram d = .next {d with todo := tasksV}) :
    PairedPath o c d {c with todo := tasksF} {d with todo := tasksV} :=
  ⟨Path.todoStep _ _ _ first,Path.todoStep _ _ _ second,[],.refl _,.refl _⟩

theorem seq_pair (o : ScanProgress.Origin) (c d : Config)
    (todoF : c.todo = .stmt (.seq leftF rightF) :: restF)
    (todoV : d.todo = .stmt (.seq leftV rightV) :: restV) :
    PairedPath o c d {c with todo := .stmt leftF :: .stmt rightF :: restF}
      {d with todo := .stmt leftV :: .stmt rightV :: restV} :=
  todo_pair o c d (by
    have next := step_seq lexerS3 {c with todo := restF} leftF rightF
    rwa [Split.restore_todo todoF] at next) (by
    have next := step_seq shapeProgram {d with todo := restV} leftV rightV
    rwa [Split.restore_todo todoV] at next)

theorem scalar_pair (sync : Sync o f v current cursor)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Symbolic.Agrees f.frame f.state envF) (agreeV : Symbolic.Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt codeV :: restV)
    (execF : Symbolic.exec LaserFragment.fn_934.locals readonly Symbolic.noLengths envF codeF = .ok (outF,none))
    (execV : Symbolic.exec shapeScan.locals readonly Symbolic.noLengths envV codeV = .ok (outV,none)) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Symbolic.Agrees t.frame t.state outF ∧ Symbolic.Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  obtain ⟨t,pathF,_,frameF,localF,afterF,todoT⟩ := ScanValues.Lockstep.scalar_path
    (p := lexerS3) (a := o.af) sync.frozenLive agreeF todoF execF
  obtain ⟨u,pathV,_,frameV,localV,afterV,todoU⟩ := ScanValues.Lockstep.scalar_path
    (p := shapeProgram) (a := o.av) sync.variantLive agreeV todoV execV
  have params (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) :
      name ∈ readonly := protects name (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local sync.frozenLive frameF pathF.callers (localF.restrict params)
  have effectV := effect_of_local sync.variantLive frameV pathV.callers
    (localV.restrict (by intro name member; apply params name; rwa [ScanProgress.params_eq] at member))
  have paired := paired_read pathF pathV effectF effectV
  have inv := Scan.invariant_of_local sync.frozenInv frameF (localF.restrict protects)
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (protects _ (by simp [Scan.scanKeep]))]
    exact sync.cursorRead ("i@1393",u64 cursor) (by simp)
  exact ⟨t,u,paired,sync_after_read sync paired effectF effectV (by simp)
    inv endRead cursorRead (by simp),afterF,afterV,todoT,todoU,
    (fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member),
    (fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member)⟩

#print axioms sync_after_read
#print axioms scalar_pair
end S4Shape.V2.ScanJoint
