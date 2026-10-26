import S4Shape.V2.RootJoint.SnapshotStep

-- @ref LLP 0002.003#118-s4-the-route — snapshot copy preparation preserves the frozen charged stack and initialized saved prefix.
namespace S4Shape.V2.RootJoint.SnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Inv (a : EntryInput) (c : Config) (count paid i : Nat) : Prop where
  live : LiveFrame LaserFragment.fn_935 c
  buffers : RootBuffers a c
  stack : IndentStack a c a.scratch count paid
  copied : CopiedPrefix a c i

theorem Inv.todo (h : Inv a c count paid i) (tasks : List Task) : Inv a {c with todo := tasks} count paid i :=
  ⟨Split.live_todo h.live _,h.buffers,h.stack,h.copied⟩

namespace Control
abbrev headerEnv := copyHeaderEnv
abbrev prep := SnapshotCopy.prep
abbrev test := SnapshotCopy.test
abbrev ann := SnapshotCopy.ann

theorem prep_same : prep = copyPrep := rfl
theorem test_same : test = copyCond := rfl
private theorem declV : shapeRoot.locals.find? (fun d => decide (d.name = "j@6629")) =
  some ⟨"j@6629",.int .w64 .unsigned .size,"j@6629"⟩ := rfl
private theorem declF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "j@6629")) =
  some ⟨"j@6629",.int .w64 .unsigned .size,"j@6629"⟩ := rfl

theorem prep_execV (i count : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (headerV i count) prep =
      .ok (("j@6629",u64 i)::headerV i count,none) := by
  rw [show prep = .assign "j@6629" (.local "$rangeCursor170") from rfl]
  apply Symbolic.pure_assign (value := u64 i) _ declV (by decide +kernel) rfl
  rfl

theorem prep_execF (i count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (headerEnv i count) copyPrep =
      .ok (("j@6629",u64 i)::headerEnv i count,none) := by
  rw [←prep_same,show prep = .assign "j@6629" (.local "$rangeCursor170") from rfl]
  apply Symbolic.pure_assign (value := u64 i) _ declF (by decide +kernel) rfl
  rfl

theorem pure_after (inv : Inv a c count paid i)
    (effect : Effect LaserFragment.fn_935 c t (fun _ => False))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) : Inv a t count paid i := by
  have memory : t.state.mem = c.state.mem := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1
  have initialized : t.state.initialized = c.state.initialized := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2
  refine ⟨Split.live_after inv.live effect,root_buffers_after inv.buffers effect.1 effect.2.2.2.2.2.1 immutable,
    stack_after_pure effect inv.stack,?_⟩
  simpa only [CopiedPrefix,LevelPrefix,Initialized,levelIndent,memory,initialized] using inv.copied

theorem checks (inputs : Inputs d (headerV i count)) : checkClauses d.frame d.state ann.invariants = .ok none := by
  have cursor := inputs ("$rangeCursor170",u64 i) (by simp [headerV])
  rw [invariants_shape]
  simp [checkClauses,evalBool,eval,cursor,u64,unsigned_ge,Value.asBool,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem condition (inputs : Inputs d (headerV i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool d.frame d.state test = .ok (decide (i < count)) := by
  have cursor := inputs ("$rangeCursor170",u64 i) (by simp [headerV])
  have finish := inputs ("$rangeEnd169",u64 count) (by simp [headerV])
  simp (disch := omega) [test_shape,evalBool,eval,cursor,finish,u64,unsigned_lt,Value.asBool,Width.bits,Nat.mod_eq_of_lt,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem measure (inputs : Inputs d (headerV i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval d.frame d.state ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs ("$rangeCursor170",u64 i) (by simp [headerV])
  have shaped : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor170") := rfl
  rw [shaped]
  simp only [eval,cursor,Bind.bind,Except.bind,unsigned_sub,u64,Pure.pure,Except.pure]
  exact congrArg Except.ok (congrArg (Value.bits .w64) (ofNat64_sub 9007199254740991 i (by omega) (by omega)))

#print axioms pure_after
end Control
end S4Shape.V2.RootJoint.SnapshotCopy
