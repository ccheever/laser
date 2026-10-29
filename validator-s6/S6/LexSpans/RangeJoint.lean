import S6.LexSpans.RangePaths
import Validator.Showcase.LexerCore.RootIndentScan.RangeLoop

/-!
[inferred] One shared range induction pairs arbitrary root stores/emits with
the source range driver. Captured bounds and the prior local are restored at
the actual endpoint; S3's invariant and rank checks execute on every iteration.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source/IR root range composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootSplit RootSplit.IndentScan S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure RootRangeCode where
  cursor : Name
  start : Name
  finish : Name
  index : Name
  ann : LoopAnn
  body : Validator.Showcase.FragmentV1.Stmt
  invariantSite : Site
  invariants : ann.invariants = [⟨.binary .ge .unsigned (.local cursor) (.local start),invariantSite⟩]
  rank : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local cursor)
  iteration : ann.iterationInvariants = []
  checks : ann.rankChecks = []
  extra : ann.extraRanks = []
  indexDecl : LaserFragment.fn_935.locals.find? (·.name == index) = some ⟨index,.int .w64 .unsigned .size,index⟩
  cursorDecl : LaserFragment.fn_935.locals.find? (·.name == cursor) = some ⟨cursor,.int .w64 .unsigned .size,cursor⟩

def RootRangeCode.prep (r : RootRangeCode) : Validator.Showcase.FragmentV1.Stmt := .assign r.index (.local r.cursor)
def RootRangeCode.cond (r : RootRangeCode) : Validator.Showcase.FragmentV1.Expr := .binary .lt .unsigned (.local r.cursor) (.local r.finish)
def RootRangeCode.loop (r : RootRangeCode) : Validator.Showcase.FragmentV1.Stmt := .while r.prep r.cond r.ann r.body

def RootRangeCode.inputs (r : RootRangeCode) (start i limit : Nat) : List (Name × Value) :=
  [(r.cursor,u64 i),(r.start,u64 start),(r.finish,u64 limit)]

theorem RootRangeCode.invariants_checked (r : RootRangeCode) (c : Config) (start i limit : Nat)
    (inputs : Inputs c (r.inputs start i limit)) (bound : i ≤ 5793) (lower : start ≤ i) :
    checkClauses c.frame c.state r.ann.invariants = .ok none := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RootRangeCode.inputs])
  have startRead := inputs (r.start,u64 start) (by simp [RootRangeCode.inputs])
  simp [r.invariants,checkClauses,evalBool,Validator.Showcase.FragmentV1.eval,cursor,startRead,unsigned_ge,u64,Width.bits,
    Nat.mod_eq_of_lt (show i < 2^64 from by omega),Nat.mod_eq_of_lt (show start < 2^64 from by omega),lower,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RootRangeCode.condition_checked (r : RootRangeCode) (c : Config) (start i limit : Nat)
    (inputs : Inputs c (r.inputs start i limit)) (ibound : i ≤ 5793) (bound : limit ≤ 5793) :
    evalBool c.frame c.state r.cond = .ok (decide (i < limit)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RootRangeCode.inputs])
  have finish := inputs (r.finish,u64 limit) (by simp [RootRangeCode.inputs])
  simp [RootRangeCode.cond,evalBool,Validator.Showcase.FragmentV1.eval,cursor,finish,unsigned_lt,u64,Width.bits,
    Nat.mod_eq_of_lt (show i < 2^64 from by omega),Nat.mod_eq_of_lt (show limit < 2^64 from by omega),
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RootRangeCode.rank_sign (r : RootRangeCode) (c : Config) (live : LiveFrame LaserFragment.fn_935 c) :
    rankSign c.frame r.ann.rank = .ok .unsigned := by
  obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape r.cursorDecl
  simp [r.rank,rankSign,lookup,decl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem RootRangeCode.rank_value (r : RootRangeCode) (c : Config) (start i limit : Nat)
    (inputs : Inputs c (r.inputs start i limit)) (bound : i ≤ 5793) :
    eval c.frame c.state r.ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [RootRangeCode.inputs])
  have sub := ofNat64_sub 9007199254740991 i (by decide) (by omega)
  simp [r.rank,Validator.Showcase.FragmentV1.eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem range_loop_joint (a : EntryInput) (r : RootRangeCode) (start limit : Nat) (bound : limit ≤ 5793)
    (name : String) (sourceBody : List Surface.Stmt) (old : Option Val)
    (readonly : List Name) (indexWritable : r.index ∉ readonly)
    (params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (Inv : Config → Scope → Nat → Prop)
    (live : ∀ c s i, Inv c s i → LiveFrame LaserFragment.fn_935 c)
    (inputs : ∀ c s i, Inv c s i → Inputs c (r.inputs start i limit))
    (localInv : ∀ c t s i, Inv c s i → Path a c t → Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state → Inv t s i)
    (body : ∀ c s i rest rank, Inv c s i → i < limit → Inputs c [(r.index,u64 i)] →
      c.todo = .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [rank] :: rest →
      ∃ t final, Path a c t ∧ t.todo = .loopNext r.prep r.cond r.ann r.body [rank] :: rest ∧ Inv t final (i+1) ∧
        BodyPath fullLayouts fullProgram sourceBody (put s name (Val.nat .size i)) .normal final) :
    ∀ c s i previous rest, Inv c s i → start ≤ i → i ≤ limit →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: rest →
      ∃ t final, Path a c t ∧ t.todo = rest ∧ Inv t final limit ∧
      RangePrefix fullLayouts fullProgram name i limit old sourceBody s (restoreScope final name old) := by
  suffices ∀ remaining c s i previous rest, limit-i = remaining → Inv c s i → start ≤ i → i ≤ limit →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: rest →
      ∃ t final, Path a c t ∧ t.todo = rest ∧ Inv t final limit ∧
      RangePrefix fullLayouts fullProgram name i limit old sourceBody s (restoreScope final name old) by
    intro c s i previous rest inv lower inside decrease todo
    exact this (limit-i) c s i previous rest rfl inv lower inside decrease todo
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro c s i previous rest equation inv lower inside decrease todo
    let d := {c with todo := .stmt r.prep :: .loopTest r.prep r.cond r.ann r.body previous :: rest}
    have hp : Path a c d := Split.Path.todoStep a (live c s i inv) (by
      have rule := step_loopHead (prep := r.prep) (cond := r.cond) (body := r.body) (previous := previous)
        lexerS3 {c with todo := rest} (r.invariants_checked _ start i limit (inputs c s i inv) (by omega) lower)
      simpa only [Split.restore_todo todo] using rule)
    have dinv := localInv c d s i inv hp (Hoare.CoreRules.LocalEffect.refl _ _ _)
    have cursorInput : Inputs d [(r.cursor,u64 i)] := by
      intro nv member; simp only [List.mem_singleton] at member; subst nv
      exact inputs d s i dinv _ (by simp [RootRangeCode.inputs])
    have exec : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths [(r.cursor,u64 i)] r.prep =
        .ok ([(r.index,u64 i),(r.cursor,u64 i)],none) := by
      have declared := r.indexDecl
      simp only [BEq.beq] at declared
      simp [RootRangeCode.prep,Symbolic.exec,Symbolic.eval,Symbolic.read,declared,indexWritable,Ty.accepts,u64,
        Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    obtain ⟨prepared,pp,ptodo,pframe,pcallers,peffect,pagree⟩ := scalar_path a d r.prep
      (.loopTest r.prep r.cond r.ann r.body previous :: rest) (live d s i dinv) rfl
      (agrees_of_inputs cursorInput) params exec
    have pinv := localInv d prepared s i dinv pp peffect
    have test := r.condition_checked prepared start i limit (inputs prepared s i pinv) (by omega) bound
    by_cases more : i < limit
    · have trueTest : evalBool prepared.frame prepared.state r.cond = .ok true := by simpa only [more,decide_true] using test
      let b := {prepared with todo := .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [9007199254740991-i] :: rest}
      have bp : Path a prepared b := Split.Path.todoStep a (live prepared s i pinv) (by
        have rule := step_loopTest_true (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (previous := previous) lexerS3 {prepared with todo := rest} (9007199254740991-i) trueTest
          (by rw [r.iteration]; rfl) (by rw [r.checks]; rfl) r.extra (r.rank_sign _ (Split.live_todo (live prepared s i pinv) _))
          (r.rank_value _ start i limit (inputs prepared s i pinv) (by omega)) (by omega) decrease
        simpa only [Split.restore_todo ptodo] using rule)
      have binv := localInv prepared b s i pinv bp (Hoare.CoreRules.LocalEffect.refl _ _ _)
      have indexInput : Inputs b [(r.index,u64 i)] := by
        apply inputs_of_agrees pagree
        simp [Symbolic.read,Option.toExcept]
      obtain ⟨endBody,middle,bodyPath,bodyTodo,bodyInv,sourcePath⟩ := body b s i rest (9007199254740991-i) binv more indexInput rfl
      let next := {endBody with todo := .loopHead r.prep r.cond r.ann r.body (some [9007199254740991-i]) :: rest}
      have np : Path a endBody next := Split.Path.todoStep a (live endBody middle (i+1) bodyInv) (by
        have rule := step_loopNext (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (rank := [9007199254740991-i]) lexerS3 {endBody with todo := rest}
        simpa only [Split.restore_todo bodyTodo] using rule)
      have ninv := localInv endBody next middle (i+1) bodyInv np (Hoare.CoreRules.LocalEffect.refl _ _ _)
      obtain ⟨t,final,tailPath,tailTodo,tailInv,sourceTail⟩ := ih (limit-(i+1)) (by omega) next middle (i+1)
        (some [9007199254740991-i]) rest rfl ninv (by omega) (by omega)
        (Or.inr ⟨9007199254740991-i,rfl,by omega⟩) rfl
      refine ⟨t,final,hp.trans (pp.trans (bp.trans (bodyPath.trans (np.trans tailPath)))),tailTodo,tailInv,?_⟩
      have checked : checkedInt .size (i : Int) = .ok (Val.nat .size i) := by
        simp [checkedInt,IntTy.min,IntTy.max,IntTy.width,Val.nat,
          show (i : Int) ≤ 9007199254740991 by omega]
      exact RangePrefix.next (by exact_mod_cast more) checked sourcePath (Or.inl rfl)
        (by simpa only [Int.natCast_add,Int.natCast_one] using sourceTail)
    · have equal : i = limit := by omega
      have falseTest : evalBool prepared.frame prepared.state r.cond = .ok false := by simpa only [more,decide_false] using test
      let t := {prepared with todo := rest}
      have exitPath : Path a prepared t := Split.Path.todoStep a (live prepared s i pinv) (by
        have rule := step_loopTest_false (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body)
          (previous := previous) lexerS3 {prepared with todo := rest} falseTest
        simpa only [Split.restore_todo ptodo] using rule)
      have tinv := localInv prepared t s i pinv exitPath (Hoare.CoreRules.LocalEffect.refl _ _ _)
      exact ⟨t,s,hp.trans (pp.trans exitPath),rfl,equal ▸ tinv,RangePrefix.stop (by exact_mod_cast Nat.le_of_eq equal.symm)⟩

#print axioms range_loop_joint
end S6.LexSpans
