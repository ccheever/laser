import SInline.ScanSync
import SInline.ExtendControl
import SInline.CallerDeclarations
import S4Shape.V2.Scan.Loaded

-- @ref LLP 0002.003#118-s4-the-route — execute both real initialized byte loads before exposing an inline token-route checkpoint.
namespace SInline.ScanLoaded
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def rest (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) : List Task :=
  .stmt (ScanCode.rewrite frontRest) :: .stmt (ScanCode.rewrite leftTail) ::
    .stmt (ScanCode.rewrite rightTail) :: ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) where
  logical : LoadedPoint o b.logical
  actual : Config
  projected : logical.variant = ScanRelation.shadow entry actual (variantReadRest o b.logical)
  actualTodo : actual.todo = rest o entry b
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  actualByte : Inputs actual [("c@1484",.bits .w8
    (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)))]

theorem reads (r : Point o entry b) :
    Operational.Reads id r.logical.variant.frame r.logical.variant.state r.actual.frame r.actual.state := by
  rw [r.projected]
  exact ProjectionObservations.reads _ _ _ _ r.live.distinct

theorem body_shape : ScanCode.body =
    .seq (.seq (.seq readCode (ScanCode.rewrite frontRest))
      (ScanCode.rewrite leftTail)) (ScanCode.rewrite rightTail) := by rfl

theorem load (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) :
    ∃ r : Point o entry b,
      ScanRelation.PairedPath o b.logical.frozen b.actual r.logical.frozen r.actual := by
  let cf := {b.logical.frozen with todo := frozenReadRest o b.logical}
  let cv := {b.actual with todo := rest o entry b}
  obtain ⟨f,checkedF,frameF,liveF,inv,effectF,byteF⟩ := Scan.read_checked o.af cf o.initial b.logical.current
    o.start o.finish b.logical.cursor o.available (Split.live_todo b.logical.sync.frozenLive _)
    b.logical.sync.frozenInv b.logical.sync.endRead b.logical.inside
  have hn : o.av.n ≤ 16777214 := by
    have hnF : o.af.n ≤ 16777214 := b.logical.sync.frozenInv.1.1.1.1
    have := o.same.2.2.2.2.1
    omega
  have boundF : b.logical.cursor < o.af.n+64 := by
    have := b.logical.inside; have := b.logical.sync.finish_bound; omega
  have boundV : b.logical.cursor < o.av.n+64 := by have := o.same.2.2.2.2.1; omega
  have cursor : Inputs cv [("i@1393",u64 b.logical.cursor)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (ScanBody.named_read b "i@1393" (by decide +kernel)).symm.trans
      (b.logical.sync.cursorRead ("i@1393",u64 b.logical.cursor) (by simp))
  have executed := ExtendControl.read S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan
    Scan.scanReadonly (Scan.sourceLengths o.av)
    (byteFetch "b" o.av.source (o.av.n+64) b.actual.state.mem) readCode _ _ _
    (literal_read_exec o.av b.actual.state.mem b.logical.cursor hn boundV)
  obtain ⟨v,checkedV,frameV,readV,agreeV,_⟩ := execControlRead_sound inlineProgram o.av readCode cv
    b.live.shape b.live.distinct (agrees_of_inputs cursor)
    (ScanResources.source_lengths b) (ScanResources.source_fetch b) executed
  have callersV : v.callers = b.actual.callers := by cases checkedV.segment <;> assumption
  have effectV : Effect inlineScan b.actual v (fun _ => False) :=
    effect_of_read b.live frameV callersV (by simpa only [scan_params,params_eq,Scan.scan_readonly,cv] using readV)
  have liveV : LiveFrame inlineScan v := b.live.after frameV callersV effectV.2.2.1 effectV.2.2.2.1
  have cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    b.effect.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))
  have cursorV : Inputs v [("i@1393",u64 b.logical.cursor)] := by
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    simp [literalReadEnv,Symbolic.read_cons]
  have byteV : Inputs v [("c@1484",.bits .w8
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)))] := by
    have eq := (b.logical.sync.source_bytes b.logical.cursor boundF).1
    rw [b.projected] at eq
    change b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) =
      b.actual.state.mem (o.av.source+BitVec.ofNat 64 b.logical.cursor) at eq
    rw [eq]
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    simp [literalReadEnv,Symbolic.read_cons]
  have endF : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (b.logical.sync.endRead ("end@1289",u64 o.finish) (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((b.logical.sync.formals name member).trans
        ((ScanBody.named_read b name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simp)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) f v := by
    intro addr member
    have prior := b.logical.sync.memory addr member
    rw [b.projected] at prior
    obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
    exact ⟨memF.trans (prior.1.trans (congrFun readV.1.2.1 addr).symm),
      initF.trans (prior.2.trans (congrFun readV.1.2.2.1 addr).symm)⟩
  have sync := ScanSync.of_frozen o entry f v b.logical.current b.logical.cursor originFrame entryLive liveV
    liveF inv b.logical.sync.flags endF
    (b.logical.sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp)))
    (immutable_trans b.logical.sync.frozenImmutable checkedF.immutable) cumulative formals cursorV memory
  have todoF : f.todo = frozenReadRest o b.logical := by cases checkedF.segment <;> assumption
  have todoV : v.todo = rest o entry b := by cases checkedV.segment <;> assumption
  have byteProjected : Inputs (ScanRelation.shadow entry v (variantReadRest o b.logical))
      [("c@1484",.bits .w8 (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)))] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    change (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v).frame.read
      (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v).state "c@1484" = _
    rw [PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      liveV.shape liveV.distinct "c@1484" (by decide +kernel)]
    exact byteV ("c@1484",_) (by simp)
  let logical : LoadedPoint o b.logical :=
    ⟨f,ScanRelation.shadow entry v (variantReadRest o b.logical),
      sync.with_todo f.todo _,byteF,byteProjected,todoF,rfl⟩
  let r : Point o entry b := ⟨logical,v,rfl,todoV,liveV,cumulative,byteV⟩
  have pathF : Path lexerS3 o.af b.logical.frozen f := by
    rw [(Split.restore_todo b.logical.frozenTodo).symm]
    exact (read_spine lexerS3 o.af b.logical.frozen Scan.readPrefixCode frozenFrontRest Scan.bodyLeftTail
      Scan.bodyRightTail (ScanSplit.marker o.finish b.logical.cursor (frozenTail o))).trans
      (Path.of_checked checkedF frameF)
  have pathV : Path inlineProgram o.av b.actual v := by
    have start : b.actual = {b.actual with todo := (.stmt ScanCode.body ::
      ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))} := (Split.restore_todo b.actualTodo).symm
    rw [start,body_shape]
    exact (read_spine inlineProgram o.av b.actual readCode (ScanCode.rewrite frontRest)
      (ScanCode.rewrite leftTail) (ScanCode.rewrite rightTail)
      (ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))).trans
      (Path.of_checked checkedV frameV)
  exact ⟨r,pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
    (effectV.weaken (fun _ impossible => impossible.elim))⟩

#print axioms load
end SInline.ScanLoaded
