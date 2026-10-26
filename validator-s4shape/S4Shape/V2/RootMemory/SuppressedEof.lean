import S4Shape.V2.RootMemory.ScalarLockstep
import Validator.Showcase.LexerCore.RootEof.Stage

-- @ref LLP 0002.003#118-s4-the-route — close EOF replay after a refusal by executing the two literal suppression tests.
namespace S4Shape.V2.RootMemory.SuppressedEof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem left_decl : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft320")) =
    some ⟨"$equalityLeft320",.int .w64 .unsigned .size,"$equalityLeft320"⟩ := rfl
private theorem right_decl : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight321")) =
    some ⟨"$equalityRight321",.int .w64 .unsigned .size,"$equalityRight321"⟩ := rfl

theorem frozen_exec (a : EntryInput) (s : LexState) (count consumed : Nat)
    (bound : s.nref < 2^64) (nonzero : s.nref ≠ 0) :
    Symbolic.exec LaserFragment.fn_935.locals Stages.coreNames Symbolic.noLengths
      (Eof.inputs a s count consumed) RootSplit.eof = .ok (Eof.preparedEnv a s count consumed,none) := by
  have prep : Symbolic.exec LaserFragment.fn_935.locals Stages.coreNames Symbolic.noLengths
      (Eof.inputs a s count consumed) Eof.preparation = .ok (Eof.preparedEnv a s count consumed,none) := by
    rw [Eof.prep_shape]
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read,Eof.inputs,Eof.preparedEnv,LexState.values,
      left_decl,right_decl,Stages.coreNames,u64,Ty.accepts,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  have test : Symbolic.eval (Eof.preparedEnv a s count consumed) Symbolic.noLengths Eof.test = .ok (.bool false) := by
    simp [Eof.test_shape,Symbolic.eval,Symbolic.read,Eof.preparedEnv,u64,unsigned_eq,bits_beq,
      Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,nonzero,Value.asBool,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw [Eof.eof_shape]
  simp only [Symbolic.exec,prep,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool,Bool.false_eq_true,ite_false]

private def variantPrep : Stmt := match Stages.eof with | .ite p _ _ _ => p | _ => .skip
private def variantTest : Expr := match Stages.eof with | .ite _ e _ _ => e | _ => .lit (.bool false)
private def variantYes : Stmt := match Stages.eof with | .ite _ _ y _ => y | _ => .skip
private theorem variant_shape : Stages.eof = .ite variantPrep variantTest variantYes .skip := rfl
private theorem prep_shape : variantPrep = .seq .skip .skip := rfl
private theorem test_shape : variantTest = .binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 0)) := rfl

theorem variant_exec (a : EntryInput) (s : LexState) (count consumed : Nat)
    (bound : s.nref < 2^64) (nonzero : s.nref ≠ 0) :
    Symbolic.exec shapeRoot.locals Stages.coreNames Symbolic.noLengths
      (Eof.inputs a s count consumed) Stages.eof = .ok (Eof.inputs a s count consumed,none) := by
  have test : Symbolic.eval (Eof.inputs a s count consumed) Symbolic.noLengths variantTest = .ok (.bool false) := by
    simp [test_shape,Symbolic.eval,Symbolic.read,Eof.inputs,LexState.values,u64,unsigned_eq,bits_beq,
      Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,nonzero,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw [variant_shape]
  simp only [Symbolic.exec,prep_shape,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool,Bool.false_eq_true,ite_false]

private theorem input_names (a : EntryInput) (s : LexState) (count consumed : Nat) :
    ∀ nv ∈ Eof.inputs a s count consumed, nv.1 ∈ Stages.coreNames := by
  intro nv member
  simp only [Eof.inputs,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl) <;>
    simp [Stages.coreNames]

private theorem resources (ready : Eof.Ready a c s count consumed available) (bound : consumed ≤ a.n) :
    RootResources a c s count := by
  have reads : Inputs c (s.values "s@5117" ++ [("count@5214",u64 count)]) := by
    intro nv member
    apply ready.current.2.2.2.2.1 nv
    simpa only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] using
      (List.mem_append.mp member).elim Or.inl (fun h => Or.inr (Or.inl (by simpa using h)))
  exact ⟨ready.current.1,ready.bounded,reads,ready.current.2.2.2.2.2.1,
    ⟨by have := ready.credit.1; omega,ready.credit.2⟩,ready.current.2.2.2.2.2.2,
    Eof.stack_paid ready.stack bound (Nat.le_refl _)⟩

/-- The source stage invariant supplies all arithmetic and memory resources.
Only the literal scalar groups run here; no helper entry or callee premise is used. -/
theorem replay (a : EntryInput) :
    Stages.StageTransition a .eof (fun stage => stage = .returned)
      (fun c => c.frame.read c.state "s@5117.nref" ≠ .ok (u64 0)) := by
  intro c d aligned nonzero
  obtain ⟨source,pair,todoV⟩ := aligned
  obtain ⟨s,count,consumed,current,line,base,consumedBound,full,stack,budget,consumedRead,todoF⟩ := source
  have credit : Credit a s.ntok count := by
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok + ((count-1) + pendingNewline {s with base := consumed} + 2*(a.n-consumed) + 1) ≤ 2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a c s count consumed count := ⟨current,stack,consumedRead,credit⟩
  have nref : s.nref ≠ 0 := by
    intro zero
    apply nonzero
    simpa only [zero] using ready.reads ("s@5117.nref",u64 s.nref) (by simp [Eof.inputs,LexState.values])
  have bound : s.nref < 2^64 := by have := ready.bounded.2.1; omega
  have inputsV : Inputs d (Eof.inputs a s count consumed) := by
    intro nv member
    rw [← pair.reads nv.1 (input_names a s count consumed nv member)]
    exact ready.reads nv member
  obtain ⟨t,⟨frozen⟩,readsF,tailF⟩ := ScalarLockstep.block lexerS3 a LaserFragment.fn_935 Stages.coreNames
    c RootSplit.eof _ _ ready.live (agrees_of_inputs ready.reads) (frozen_exec a s count consumed bound nref) todoF
  obtain ⟨u,⟨variant⟩,readsV,tailV⟩ := ScalarLockstep.block shapeProgram a shapeRoot Stages.coreNames
    d Stages.eof _ _ pair.live (agrees_of_inputs inputsV) (variant_exec a s count consumed bound nref) todoV
  have inputsF : Inputs t (Eof.inputs a s count consumed) := by
    intro nv member
    rw [frozen.frame,frozen.effect.2.2.2.2.2 nv.1 (input_names a s count consumed nv member)]
    exact ready.reads nv member
  have tReady : Eof.Ready a t s count consumed count := ready.local frozen.frame frozen.callers frozen.effect
    rfl rfl ready.bounded ready.credit inputsF
  have positive : 0 < frozen.count := by
    cases number : frozen.count with
    | zero =>
      have same : c = t := by
        have path := frozen.path
        rw [number] at path
        cases path
        rfl
      have impossible : RootSplit.outerRest = [.stmt RootSplit.returnSetup] := todoF.symm.trans (same ▸ tailF)
      have lengths := congrArg List.length impossible
      change 2 = 1 at lengths
      omega
    | succ n => omega
  refine ⟨t,u,⟨⟨frozen.count,positive,frozen.path,variant.variant⟩⟩,.returned,rfl,?_,?_,tailV⟩
  · refine ⟨s,consumed,tReady.live,tReady.current.2.2.1,?_,tailF,bound⟩
    intro nv member
    apply tReady.reads nv
    simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [Eof.inputs,LexState.values]
  · refine ⟨ScalarLockstep.public_equal pair.memory frozen variant,?_,variant.live,
      variant.callers.trans pair.callers,?_,by rw [variant.frame]; exact pair.bufferDistinct⟩
    · intro name member
      rw [frozen.frame,variant.frame]
      exact pair.buffers name member
    · refine ScalarLockstep.reads_equal (names := Stages.readNames .returned) ?_ frozen variant ?_ ?_
      · intro name member
        exact pair.reads name (by
          simp only [Stages.readNames,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with rfl | rfl | rfl <;> decide)
      · intro name member
        simp only [Stages.readNames,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> decide
      · intro name member
        simp only [Stages.readNames,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> decide

#print axioms frozen_exec
#print axioms variant_exec
#print axioms replay
end S4Shape.V2.RootMemory.SuppressedEof
