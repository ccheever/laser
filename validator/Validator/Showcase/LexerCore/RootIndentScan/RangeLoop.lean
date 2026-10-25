import Validator.Showcase.LexerCore.RootIndentScan.EqualSyntax
import Validator.Showcase.LexerCore.RootIndentScan.ScalarPath
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] A shared finite driver for the two frozen range loops. Every
invariant, test, rank and back edge is checked before invoking a body proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite dedent-emission and attribute-clearing ranges.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

structure RangeCode where
  cursor : Name
  start : Name
  finish : Name
  index : Name
  ann : LoopAnn
  body : Stmt
  invariantSite : Site
  invariants : ann.invariants = [⟨.binary .ge .unsigned (.local cursor) (.local start),invariantSite⟩]
  rank : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local cursor)
  iteration : ann.iterationInvariants = []
  checks : ann.rankChecks = []
  extra : ann.extraRanks = []
  indexDecl : LaserFragment.fn_935.locals.find? (·.name == index) = some ⟨index,.int .w64 .unsigned .size,index⟩
  cursorDecl : LaserFragment.fn_935.locals.find? (·.name == cursor) = some ⟨cursor,.int .w64 .unsigned .size,cursor⟩

def RangeCode.prep (r : RangeCode) : Stmt := .assign r.index (.local r.cursor)
def RangeCode.cond (r : RangeCode) : Expr := .binary .lt .unsigned (.local r.cursor) (.local r.finish)
def RangeCode.loop (r : RangeCode) : Stmt := .while r.prep r.cond r.ann r.body

def RangeCode.inputs (r : RangeCode) (i limit : Nat) : List (Name × Value) :=
  [(r.cursor,u64 i),(r.start,u64 0),(r.finish,u64 limit)]

theorem RangeCode.invariants_checked (r : RangeCode) (c : Config) (i limit : Nat)
    (inputs : Inputs c (r.inputs i limit)) (bound : i ≤ 5793) :
    checkClauses c.frame c.state r.ann.invariants = .ok none := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RangeCode.inputs])
  have start := inputs (r.start,u64 0) (by simp [RangeCode.inputs])
  simp [r.invariants,checkClauses,evalBool,eval,cursor,start,unsigned_ge,u64,Width.bits,
    Nat.mod_eq_of_lt (show i < 2^64 from by omega),Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RangeCode.condition_checked (r : RangeCode) (c : Config) (i limit : Nat)
    (inputs : Inputs c (r.inputs i limit)) (ibound : i ≤ 5793) (bound : limit ≤ 5793) :
    evalBool c.frame c.state r.cond = .ok (decide (i < limit)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RangeCode.inputs])
  have finish := inputs (r.finish,u64 limit) (by simp [RangeCode.inputs])
  simp [RangeCode.cond,evalBool,eval,cursor,finish,unsigned_lt,u64,Width.bits,
    Nat.mod_eq_of_lt (show i < 2^64 from by omega),Nat.mod_eq_of_lt (show limit < 2^64 from by omega),
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RangeCode.rank_sign (r : RangeCode) (c : Config) (live : LiveFrame LaserFragment.fn_935 c) :
    rankSign c.frame r.ann.rank = .ok .unsigned := by
  obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape r.cursorDecl
  simp [r.rank,rankSign,lookup,decl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RangeCode.rank_value (r : RangeCode) (c : Config) (i limit : Nat)
    (inputs : Inputs c (r.inputs i limit)) (bound : i ≤ 5793) :
    eval c.frame c.state r.ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RangeCode.inputs])
  have sub := ofNat64_sub 9007199254740991 i (by decide) (by omega)
  simp [r.rank,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem range_loop_path (a : EntryInput) (r : RangeCode) (limit : Nat) (bound : limit ≤ 5793)
    (readonly : List Name) (indexWritable : r.index ∉ readonly)
    (params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (Inv : Config → Nat → Prop)
    (live : ∀ c i, Inv c i → LiveFrame LaserFragment.fn_935 c)
    (inputs : ∀ c i, Inv c i → Inputs c (r.inputs i limit))
    (localInv : ∀ c t i, Inv c i → Path a c t → LocalEffect c.frame readonly c.state t.state → Inv t i)
    (body : ∀ c i rest rank, Inv c i → i < limit → Inputs c [(r.index,u64 i)] →
      c.todo = .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [rank] :: rest →
      ∃ t, Path a c t ∧ t.todo = .loopNext r.prep r.cond r.ann r.body [rank] :: rest ∧ Inv t (i+1)) :
    ∀ c i previous rest, Inv c i → i ≤ limit →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: rest →
      ∃ t, Path a c t ∧ t.todo = rest ∧ Inv t limit := by
  suffices ∀ remaining c i previous rest, limit-i = remaining → Inv c i → i ≤ limit →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: rest →
      ∃ t, Path a c t ∧ t.todo = rest ∧ Inv t limit by
    intro c i previous rest inv inside decrease todo
    exact this (limit-i) c i previous rest rfl inv inside decrease todo
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro c i previous rest equation inv inside decrease todo
    let d := {c with todo := .stmt r.prep :: .loopTest r.prep r.cond r.ann r.body previous :: rest}
    have hp : Path a c d := Split.Path.todoStep a (live c i inv) (by
      have rule := step_loopHead (prep := r.prep) (cond := r.cond) (body := r.body) (previous := previous)
        lexerS3 {c with todo := rest} (r.invariants_checked _ i limit (inputs c i inv) (by omega))
      simpa only [Split.restore_todo todo] using rule)
    have dinv := localInv c d i inv hp (LocalEffect.refl _ _ _)
    have cursorInput : Inputs d [(r.cursor,u64 i)] := by
      intro nv member; simp only [List.mem_singleton] at member; subst nv
      exact inputs d i dinv _ (by simp [RangeCode.inputs])
    have exec : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths [(r.cursor,u64 i)] r.prep =
        .ok ([(r.index,u64 i),(r.cursor,u64 i)],none) := by
      have declared := r.indexDecl
      simp only [BEq.beq] at declared
      simp [RangeCode.prep,Symbolic.exec,Symbolic.eval,Symbolic.read,declared,indexWritable,Ty.accepts,u64,
        Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    obtain ⟨prepared,pp,ptodo,pframe,pcallers,peffect,pagree⟩ := scalar_path a d r.prep
      (.loopTest r.prep r.cond r.ann r.body previous :: rest) (live d i dinv) rfl
      (agrees_of_inputs cursorInput) params exec
    have pinv := localInv d prepared i dinv pp peffect
    have test := r.condition_checked prepared i limit (inputs prepared i pinv) (by omega) bound
    by_cases more : i < limit
    · have trueTest : evalBool prepared.frame prepared.state r.cond = .ok true := by simpa only [more,decide_true] using test
      let b := {prepared with todo := .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [9007199254740991-i] :: rest}
      have bp : Path a prepared b := Split.Path.todoStep a (live prepared i pinv) (by
        have rule := step_loopTest_true (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (previous := previous) lexerS3 {prepared with todo := rest} (9007199254740991-i) trueTest
          (by rw [r.iteration]; rfl) (by rw [r.checks]; rfl) r.extra (r.rank_sign _ (Split.live_todo (live prepared i pinv) _))
          (r.rank_value _ i limit (inputs prepared i pinv) (by omega)) (by omega) decrease
        simpa only [Split.restore_todo ptodo] using rule)
      have binv := localInv prepared b i pinv bp (LocalEffect.refl _ _ _)
      have indexInput : Inputs b [(r.index,u64 i)] := by
        apply inputs_of_agrees pagree
        simp [Symbolic.read,Option.toExcept]
      obtain ⟨endBody,bodyPath,bodyTodo,bodyInv⟩ := body b i rest (9007199254740991-i) binv more indexInput rfl
      let next := {endBody with todo := .loopHead r.prep r.cond r.ann r.body (some [9007199254740991-i]) :: rest}
      have np : Path a endBody next := Split.Path.todoStep a (live endBody (i+1) bodyInv) (by
        have rule := step_loopNext (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (rank := [9007199254740991-i]) lexerS3 {endBody with todo := rest}
        simpa only [Split.restore_todo bodyTodo] using rule)
      have ninv := localInv endBody next (i+1) bodyInv np (LocalEffect.refl _ _ _)
      obtain ⟨t,tailPath,tailTodo,tailInv⟩ := ih (limit-(i+1)) (by omega) next (i+1)
        (some [9007199254740991-i]) rest rfl ninv (by omega)
        (Or.inr ⟨9007199254740991-i,rfl,by omega⟩) rfl
      exact ⟨t,hp.trans (pp.trans (bp.trans (bodyPath.trans (np.trans tailPath)))),tailTodo,tailInv⟩
    · have equal : i = limit := by omega
      have falseTest : evalBool prepared.frame prepared.state r.cond = .ok false := by simpa only [more,decide_false] using test
      let t := {prepared with todo := rest}
      have exitPath : Path a prepared t := Split.Path.todoStep a (live prepared i pinv) (by
        have rule := step_loopTest_false (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (previous := previous) lexerS3 {prepared with todo := rest} falseTest
        simpa only [Split.restore_todo ptodo] using rule)
      have tinv := localInv prepared t i pinv exitPath (LocalEffect.refl _ _ _)
      exact ⟨t,hp.trans (pp.trans exitPath),rfl,equal ▸ tinv⟩

#print axioms range_loop_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
