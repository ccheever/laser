import S4Shape.V2.ScanJoint.Trace
import S4Shape.V2.Scan.Loaded

-- @ref LLP 0002.003#118-s4-the-route — reuse the initialized paired load and retain its empty store traces for joint token routes.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem load_pair (o : ScanProgress.Origin) (b : BodyPoint o) :
    ∃ r : LoadedPoint o b, PairedPath o b.frozen b.variant r.frozen r.variant := by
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
  have fullF : Path lexerS3 o.af b.frozen r.frozen := by
    have start : b.frozen = {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} :=
      (Split.restore_todo b.frozenTodo).symm
    rw [start]
    have spine := read_spine lexerS3 o.af b.frozen Scan.readPrefixCode frozenFrontRest Scan.bodyLeftTail
      Scan.bodyRightTail (ScanSplit.marker o.finish b.cursor (frozenTail o))
    exact spine.trans (Path.of_checked checkedF frameF)
  have fullV : Path shapeProgram o.av b.variant r.variant := by
    have start : b.variant = {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} :=
      (Split.restore_todo b.variantTodo).symm
    rw [start]
    have spine := read_spine shapeProgram o.av b.variant readCode frontRest leftTail rightTail
      (marker o.finish b.cursor (variantTail o))
    exact spine.trans (Path.of_checked checkedV frameV)

  exact ⟨r,paired_read fullF fullV effectF effectV⟩

def LoadedResult (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) : Prop :=
  (∃ f v, PairedPath o r.frozen r.variant f v ∧ Finished o f v) ∨
  ∃ h : Header o, PairedPath o r.frozen r.variant h.frozen h.variant ∧ b.cursor < h.cursor

def LoadedRoute (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b),
    select (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → LoadedResult o b r

theorem route_of_loaded (route : LoadedRoute select) : Route select := by
  intro o b selected
  obtain ⟨r,prefix_⟩ := load_pair o b
  rcases route o b r selected with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,prefix_.trans path,finish⟩
  · exact Or.inr ⟨h,prefix_.trans path,larger⟩

#print axioms load_pair
#print axioms route_of_loaded
end S4Shape.V2.ScanJoint
