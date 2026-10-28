import SInline.RootRestoreSetup
import SInline.RootSuccessCode

-- @ref LLP 0002.003#118-s4-the-route — pair the actual nonzero refusal conditional before restoring the saved stack.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def refusalEnv (code : Nat) : Hoare.CoreRules.Symbolic.Env := [("refusal@6753",u32 code)]
def prepEnv (code : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("$equalityRight270",u32 0),("$equalityLeft269",u32 code)] ++ refusalEnv code

theorem prep_execF (code : Nat) :
    Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals Structural.keep Hoare.CoreRules.Symbolic.noLengths
      (refusalEnv code) Recovery.preparation = .ok (prepEnv code,none) := by
  have shape : Recovery.preparation = .seq (.assign "$equalityLeft269" (.local "refusal@6753"))
    (.assign "$equalityRight270" (.lit (u32 0))) := rfl
  rw [shape]
  simp [Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    prepEnv,refusalEnv,Structural.keep,Ty.accepts,u32,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem prep_execV (code : Nat) :
    Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals Structural.keep Hoare.CoreRules.Symbolic.noLengths
      (refusalEnv code) Refusal.preparation = .ok (refusalEnv code,none) := rfl

theorem select_replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (old depth code badCol : Nat) (scanned : ScannedReady a c l s old depth code badCol)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (todoV : d.todo = .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n)
    (nonzero : code ≠ 0) :
    ∃ t u, Path a c t ∧ Nonempty (RootPath.Prefix (rootWrites a) d u) ∧
      Effect inlineRoot d u (rootWrites a) ∧ Stages.StatePair a (.recovery l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      Hoare.CoreRules.LocalEffect c.frame Structural.keep c.state t.state ∧
      Inputs t (commonEnv a s old l.header.count depth l.next code badCol) ∧
      t.todo = .stmt Recovery.refused :: .stmt advance :: marker l.header.s.base a.n ∧
      u.todo = .stmt CopyCode.refused :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n := by
  have live := scanned.2.1.2.1
  have reads := scanned_reads scanned
  have codeF : Inputs c (refusalEnv code) := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact reads _ (by simp [commonEnv])
  have codeV : Inputs d (refusalEnv code) := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact ProjectionObservations.plain_reads _ _ _ "refusal@6753" _
      ((pair.reads "refusal@6753" (by simp [Stages.readNames])).symm.trans (codeF ("refusal@6753",u32 code) (by simp [refusalEnv])))
  let restF := .stmt advance :: marker l.header.s.base a.n
  let restV := .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n
  obtain ⟨p,q,h,g,e,f,paired,k,j,agreeF,agreeV,localF,localV⟩ :=
    RootScalarLocal.block (stage := .recovery l.header.s.base) (target := .recovery l.header.s.base) a
      {c with todo := .branch Recovery.test Recovery.refused Recovery.noRecovery :: restF}
      {d with todo := .branch Refusal.test CopyCode.refused RootSuccessCode.success :: restV}
      Recovery.preparation Refusal.preparation _ _ _ _ Structural.keep
      (by intro name member; exact Or.inr ⟨AttributeStep.recovery_names name member,member⟩)
      (by have params : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
          rw [params]; simp [Structural.keep]) (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
      (agrees_of_inputs codeF) (agrees_of_inputs codeV) (prep_execF code) (prep_execV code)
  have upper : code ≤ 7 := scanned.2.2.2.2.2.2.2.2.1
  have symbolicF : Hoare.CoreRules.Symbolic.eval (prepEnv code) Hoare.CoreRules.Symbolic.noLengths Recovery.test = .ok (.bool true) := by
    have expr : Recovery.test = .boolNot (.andThen (.lit (.bool true))
      (.binary .eq .unsigned (.local "$equalityLeft269") (.local "$equalityRight270"))) := rfl
    rw [expr]
    simp [prepEnv,refusalEnv,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,u32,
      Hoare.CoreRules.unsigned_eq,Hoare.CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show code < 2^32 by omega),nonzero,Value.asBool,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have symbolicV : Hoare.CoreRules.Symbolic.eval (refusalEnv code) Hoare.CoreRules.Symbolic.noLengths Refusal.test = .ok (.bool true) := by
    rw [test_shape]
    simp [refusalEnv,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,u32,
      Hoare.CoreRules.unsigned_eq,Hoare.CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show code < 2^32 by omega),nonzero,Value.asBool,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have testedF : evalBool p.frame p.state Recovery.test = .ok true := by
    unfold evalBool
    rw [Hoare.CoreRules.Symbolic.eval_sound agreeF (Hoare.CoreRules.Symbolic.noLengths_sound _ _) _ _ symbolicF]
    rfl
  have testedV : evalBool q.frame q.state Refusal.test = .ok true := by
    unfold evalBool
    rw [Hoare.CoreRules.Symbolic.eval_sound agreeV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) _ _ symbolicV]
    rfl
  let t := {p with todo := .stmt Recovery.refused :: restF}
  let u := {q with todo := .stmt CopyCode.refused :: restV}
  have todoF : c.todo = .stmt recovery :: restF := by
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,last⟩ := scanned; exact last
  have source_shape : recovery = .ite Recovery.preparation Recovery.test Recovery.refused Recovery.noRecovery := rfl
  have firstF : step lexerS3 c = .next {c with todo := .stmt Recovery.preparation :: .branch Recovery.test Recovery.refused Recovery.noRecovery :: restF} := by
    simp only [step,perform,todoF,source_shape,performStmt,Pure.pure,Except.pure]
  have variantShape : RootSuccessCode.recovery = .ite Refusal.preparation Refusal.test CopyCode.refused RootSuccessCode.success := rfl
  have firstV : step inlineProgram d = .next {d with todo := .stmt Refusal.preparation :: .branch Refusal.test CopyCode.refused RootSuccessCode.success :: restV} := by
    simp only [step,perform,todoV,variantShape,performStmt,Pure.pure,Except.pure]; rfl
  have selectedF : step lexerS3 p = .next t := by simp only [step,perform,normal_todo h,testedF,t]; rfl
  have selectedV : step inlineProgram q = .next u := by simp only [step,perform,normal_todo g,testedV,u]; rfl
  have pathF : Path a c t :=
    (Split.Path.todoStep a live firstF).trans ((path_of_checked h (e.weaken (fun _ h => h.elim))).trans
      (Split.Path.todoStep a (Split.live_after (Split.live_todo live _) e) selectedF))
  have pathV : RootPath.Prefix (rootWrites a) d u :=
    ⟨g.count+2,(Steps.cons firstV g.segment.path).trans (.single selectedV),
      CallLockstep.effect_bytes (f.weaken (fun _ h => h.elim))⟩
  have finalReads : Inputs t (commonEnv a s old l.header.count depth l.next code badCol) := by
    intro nv member
    have kept : nv.1 ∈ Structural.keep := by
      simp only [commonEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;> simp [Structural.keep]
    exact (k nv.1 kept).trans (reads nv member)
  exact ⟨t,u,pathF,⟨pathV⟩,f.weaken (fun _ h => h.elim),AttributeStep.pair_todo paired _ _,
    e.1,e.2.1,localF,finalReads,rfl,rfl⟩

#print axioms select_replay
end SInline.RootRefusal
