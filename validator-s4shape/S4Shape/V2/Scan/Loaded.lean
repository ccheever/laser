import S4Shape.V2.Scan.Comment
import Validator.Showcase.LexerCore.ScanRead

/-!
[inferred] A smaller token-route boundary after both real initialized source
loads. The remaining route rows start with c initialized in both frames and
with the original Sync relation re-established; the load is not a premise.
-- @ref LLP 0002.003#118-s4-the-route — retain a proved assembly when later literal token routes remain open.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def frontRest : Stmt := .seq (.seq whiteCode afterWhite) capture

def frozenFrontRest : Stmt := match Scan.front with
  | .seq _ rest => rest | _ => .skip

def frozenReadRest (o : Origin) (b : BodyPoint o) : List Task :=
  .stmt frozenFrontRest :: .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail ::
    ScanSplit.marker o.finish b.cursor (frozenTail o)

def variantReadRest (o : Origin) (b : BodyPoint o) : List Task :=
  .stmt frontRest :: .stmt leftTail :: .stmt rightTail :: marker o.finish b.cursor (variantTail o)

structure LoadedPoint (o : Origin) (b : BodyPoint o) where
  frozen : Config
  variant : Config
  sync : Sync o frozen variant b.current b.cursor
  frozenByte : Inputs frozen [("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)))]
  variantByte : Inputs variant [("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)))]
  frozenTodo : frozen.todo = frozenReadRest o b
  variantTodo : variant.todo = variantReadRest o b

/-- Three administrative seq steps expose exactly the selected literal read.
This helper preserves state, frame and caller stack throughout. -/
theorem read_spine (p : Program) (a : EntryInput) (c : Config) (read rest left right : Stmt)
    (tail : List Task) :
    Path p a {c with todo := .stmt (.seq (.seq (.seq read rest) left) right) :: tail}
      {c with todo := .stmt read :: .stmt rest :: .stmt left :: .stmt right :: tail} := by
  have first := Path.todoStep p a _ (step_seq p {c with todo := tail} (.seq (.seq read rest) left) right)
  have second := Path.todoStep p a _ (step_seq p {c with todo := .stmt right :: tail} (.seq read rest) left)
  have third := Path.todoStep p a _ (step_seq p {c with todo := .stmt left :: .stmt right :: tail} read rest)
  exact first.trans (second.trans third)

theorem load_pair (o : Origin) (b : BodyPoint o) :
    ∃ r : LoadedPoint o b, Path lexerS3 o.af b.frozen r.frozen ∧
      Path shapeProgram o.av b.variant r.variant := by
  let cf := {b.frozen with todo := frozenReadRest o b}
  let cv := {b.variant with todo := variantReadRest o b}
  obtain ⟨f,checkedF,frameF,liveF,inv,effectF,byteF⟩ := Scan.read_checked o.af cf o.initial b.current
    o.start o.finish b.cursor o.available (Split.live_todo b.sync.frozenLive _)
    b.sync.frozenInv b.sync.endRead b.inside
  have hn : o.av.n ≤ 16777214 := by
    have hnF : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1
    have := o.same.2.2.2.2.1
    omega
  have boundF : b.cursor < o.af.n+64 := by have := b.inside; have := b.sync.finish_bound; omega
  have boundV : b.cursor < o.av.n+64 := by have := o.same.2.2.2.2.1; omega
  obtain ⟨v,checkedV,frameV,readV,agreeV,_⟩ := execControlRead_sound shapeProgram o.av readCode cv
    b.sync.variantLive.shape b.sync.variantLive.distinct (agrees_of_inputs b.sync.cursorRead)
    b.sync.source_lengths b.sync.source_fetch
    (literal_read_exec o.av b.variant.state.mem b.cursor hn boundV)
  have callersF : f.callers = b.frozen.callers := effectF.2.1
  have callersV : v.callers = b.variant.callers := by cases checkedV.segment <;> assumption
  have effectV : Effect shapeScan b.variant v (fun _ => False) :=
    effect_of_read b.sync.variantLive frameV callersV (by simpa only [params_eq] using readV)
  have memF : f.state.mem = b.frozen.state.mem := by
    funext addr; exact (effectF.2.2.2.2.1 addr (by simp)).1
  have initF : f.state.initialized = b.frozen.state.initialized := by
    funext addr; exact (effectF.2.2.2.2.1 addr (by simp)).2
  have memV : v.state.mem = b.variant.state.mem := readV.1.2.1
  have initV : v.state.initialized = b.variant.state.initialized := readV.1.2.2.1
  have cursorV : Inputs v [("i@1393",u64 b.cursor)] := by
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    simp [literalReadEnv,Symbolic.read_cons]
  have byteV : Inputs v [("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)))] := by
    have eq := (b.sync.source_bytes b.cursor boundF).1
    rw [eq]
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    simp [literalReadEnv,Symbolic.read_cons]
  have endF : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (b.sync.endRead ("end@1289",u64 o.finish) (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((b.sync.formals name member).trans (effectV.2.2.2.2.2.2.2.1 name
        (by rw [params_eq]; exact member) (by simp)).symm)
  have memory : PublicEqual (Public o.af) f v := by
    simpa only [PublicEqual,memF,initF,memV,initV] using b.sync.memory
  have sync : Sync o f v b.current b.cursor :=
    ⟨liveF,Split.live_after b.sync.variantLive effectV,inv,b.sync.flags,endF,
      frameF.trans b.sync.frozenFrame,frameV.trans b.sync.variantFrame,
      callersF.trans b.sync.frozenCallers,callersV.trans b.sync.variantCallers,
      formals,cursorV,memory,
      b.sync.frozenEffect.trans ((effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      b.sync.variantEffect.trans ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      immutable_trans b.sync.frozenImmutable checkedF.immutable,
      immutable_trans b.sync.variantImmutable checkedV.immutable,
      by rw [memV]; exact b.sync.contract,
      by simpa only [PoolsReady,frameV,memV,initV] using b.sync.pools⟩
  have todoF : f.todo = frozenReadRest o b := by cases checkedF.segment <;> assumption
  have todoV : v.todo = variantReadRest o b := by cases checkedV.segment <;> assumption
  let r : LoadedPoint o b := ⟨f,v,sync,byteF,byteV,todoF,todoV⟩
  refine ⟨r,?_,?_⟩
  · have start : b.frozen = {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} :=
      (Split.restore_todo b.frozenTodo).symm
    rw [start]
    have spine := read_spine lexerS3 o.af b.frozen Scan.readPrefixCode frozenFrontRest Scan.bodyLeftTail
      Scan.bodyRightTail (ScanSplit.marker o.finish b.cursor (frozenTail o))
    exact spine.trans (Path.of_checked checkedF frameF)
  · have start : b.variant = {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} :=
      (Split.restore_todo b.variantTodo).symm
    rw [start]
    have spine := read_spine shapeProgram o.av b.variant readCode frontRest leftTail rightTail
      (marker o.finish b.cursor (variantTail o))
    exact spine.trans (Path.of_checked checkedV frameV)

#print axioms load_pair
end S4Shape.V2.ScanProgress
