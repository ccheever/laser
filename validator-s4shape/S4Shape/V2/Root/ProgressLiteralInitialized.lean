import S4Shape.V2.Root.ProgressLiteralInitStores
import S4Shape.V2.Root.ProgressFrozenInit

/-!
[inferred] Finish the actual literal initialization with its two stores,
consumed assignment, sequence steps and first loop-head task.
-- @ref LLP 0002.003#118-s4-the-route — close concrete initialization before replaying the line loop.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def initialHeaderEnv (a : EntryInput) : Symbolic.Env := ("consumed@5293",u64 a.n) :: scalarEnv a

theorem consumed_exec (a : EntryInput) :
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames) Symbolic.noLengths
      (scalarEnv a) consumed = .ok (initialHeaderEnv a,none) := by rfl

theorem model_scratch (a b : EntryInput) (s : State) (scratch : a.scratch = b.scratch) :
    RootSplit.Init.model a s = RootSplit.Init.model b s := by
  simp only [RootSplit.Init.model,RootSplit.Init.levelBuffer,RootSplit.Init.levelAddress,scratch]

structure Initialized (a : EntryInput) (before after : Config) : Prop where
  live : LiveFrame shapeRoot after
  agree : Symbolic.Agrees after.frame after.state (initialHeaderEnv a)
  todo : after.todo = headTasks none
  frame : after.frame = before.frame
  callers : after.callers = []
  memory : after.state.mem = (RootSplit.Init.model a before.state).mem
  initialized : after.state.initialized = (RootSplit.Init.model a before.state).initialized

theorem finish_initialization (af av : EntryInput) (c d u : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (ready : StoresReady af d u) :
    ∃ v, Nonempty (ReplayPrefix av u v) ∧ Initialized af d v := by
  obtain ⟨_,m,input,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have sourceBuffer : c.frame.buffer "levels" = .ok (RootSplit.Init.levelBuffer af) := by
    rw [canonical]; rfl
  have descriptorD : d.frame.buffer "levels" = .ok (RootSplit.Init.levelBuffer af) :=
    (entries.buffers ⟨"levels","Level",true⟩ (by decide +kernel)).symm.trans sourceBuffer
  have scratch : af.scratch = av.scratch := same.2.2.2.1
  have descriptor : u.frame.buffer "levels" = .ok (RootSplit.Init.levelBuffer av) := by
    rw [ready.frame]
    simpa only [RootSplit.Init.levelBuffer,scratch] using descriptorD
  obtain ⟨t,⟨storesPrefix⟩,live,agrees,todo,frame,scope,memory,initialized⟩ :=
    literal_stores_prefix av d.state.mem u (scalarEnv af) [.stmt afterStores] contract descriptor
      ready.live ready.agree ready.todo
  let rest1 : Stmt := .seq consumed (.seq outer eof)
  let d0 := {t with todo := [.stmt rest1,.stmt returnSetup]}
  let q0 : ReplayPrefix av t d0 := sequence_prefix av t rest1 returnSetup []
    (by simpa only [after_stores_shape] using todo)
  let rest2 : Stmt := .seq outer eof
  let d1 := {t with todo := [.stmt consumed,.stmt rest2,.stmt returnSetup]}
  let q1 : ReplayPrefix av d0 d1 := sequence_prefix av d0 consumed rest2 [.stmt returnSetup] rfl
  have live1 : LiveFrame shapeRoot d1 := Split.live_todo live _
  obtain ⟨v,⟨consumedPrefix⟩,live2,agrees2,todo2,frame2,scope2,memory2,initialized2⟩ :=
    scalar_prefix av d1 consumed [.stmt rest2,.stmt returnSetup] (scalarEnv af) (initialHeaderEnv af)
      Symbolic.noLengths live1 rfl agrees (Symbolic.noLengths_sound _ _) (consumed_exec af)
  let d2 := {v with todo := [.stmt outer,.stmt eof,.stmt returnSetup]}
  let q2 : ReplayPrefix av v d2 := sequence_prefix av v outer eof [.stmt returnSetup] todo2
  let final := {v with todo := headTasks none}
  let q3 : ReplayPrefix av d2 final := .single av d2 final (by rfl)
    (Or.inl rfl) (fun _ _ _ _ _ => rfl)
  have bytes := FrozenInit.model_bytes af u.state d.state ready.memory ready.initialized
  have modelEq : RootSplit.Init.model av u.state = RootSplit.Init.model af u.state :=
    model_scratch av af u.state scratch.symm
  refine ⟨final,⟨storesPrefix.trans (q0.trans (q1.trans (consumedPrefix.trans (q2.trans q3))))⟩,?_⟩
  exact ⟨Split.live_todo live2 _,agrees2,rfl,frame2.trans (frame.trans ready.frame),
    scope2.trans (scope.trans (ready.callers.trans (variant_root_callers_empty entries))),
    memory2.trans (memory.trans ((congrArg State.mem modelEq).trans bytes.1)),
    initialized2.trans (initialized.trans ((congrArg State.initialized modelEq).trans bytes.2))⟩

#print axioms finish_initialization
end S4Shape.V2.RootProgress.Literal
