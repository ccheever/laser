import SInline.PunctCall
import SInline.ScanSync
import Validator.Showcase.LexerCore.ScanPunctSite

-- @ref LLP 0002.003#118-s4-the-route — join the real frozen punct call to the generic cloned body, with local early returns and exact caller effects.
namespace SInline.ScanPunctCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem call (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config) (current : LexState) (cursor : Nat)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (left right : BitVec 8)
    (argumentsF : Inputs f [(Scan.punctuationSite.leftArgument,.bits .w8 left),
      (Scan.punctuationSite.rightArgument,.bits .w8 right)])
    (argumentsV : Inputs v [("c@1484",.bits .w8 left),("$ifResult367",.bits .w8 right)])
    (todoF : f.todo = .stmt Scan.punctuationStatement :: restF)
    (todoV : v.todo = .stmt Sites.punct00.expanded :: restV) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Inputs t [("$callResult377",u32 (punctCode left.toNat right.toNat))] ∧
      Inputs u [("$callResult377",u32 (punctCode left.toNat right.toNat))] ∧
      punctCode left.toNat right.toNat ≤ 41 ∧
      (0 < punctCode left.toNat right.toNat → punctCode left.toNat right.toNat ≤ 22 → right ≠ 0) ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name, name ≠ "$callResult377" → t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ Punct.readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  let baseF := {f with todo := restF}
  let baseV := {v with todo := restV}
  obtain ⟨t,checkedF,liveF,inv,effectF,resultF,bound,two,keepF⟩ := Scan.punctuation_preserves_scan o.af
    (helper_summaries o.af) baseF o.initial current o.start o.finish cursor o.available left right
    (Split.live_todo sync.frozenLive _) sync.frozenInv argumentsF
  have targetArguments : ∀ item ∈ Punct.items left right,
      eval baseV.frame baseV.state item.expression = .ok item.value := by
    intro item member
    change item ∈ [⟨_,.local "c@1484",.bits .w8 left⟩,⟨_,.local "$ifResult367",.bits .w8 right⟩] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact argumentsV ("c@1484",.bits .w8 left) (by simp)
    · exact argumentsV ("$ifResult367",.bits .w8 right) (by simp)
  obtain ⟨u,checkedV,frameV,localV,resultV⟩ := Punct.inline_call o.av baseV left right live.shape live.distinct targetArguments
  have callersV : u.callers = v.callers := by cases checkedV.segment <;> assumption
  have keepParams : ∀ name ∈ inlineScan.params.flatMap paramNames, name ∈ Punct.readonly := by decide +kernel
  have readParams : Hoare.CoreRules.LocalEffect v.frame (inlineScan.params.flatMap paramNames) v.state u.state :=
    ⟨localV.1,localV.2.1,localV.2.2.1,localV.2.2.2.1,localV.2.2.2.2.1,
      (fun name member => localV.2.2.2.2.2 name (keepParams name member))⟩
  have effectV : Effect inlineScan v u (fun _ => False) :=
    effect_of_local live frameV callersV readParams
  have liveU : LiveFrame inlineScan u := live.after frameV callersV effectV.2.2.1 effectV.2.2.2.1
  have completeF := sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp))
  have completeV := cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((sync.formals name member).trans
        ((PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
          live.shape live.distinct name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simp)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) t u := by
    intro addr member
    obtain ⟨mf,if_⟩ := effectF.2.2.2.2.1 addr (by simp)
    obtain ⟨m,i⟩ := sync.memory addr member
    exact ⟨mf.trans (m.trans (congrFun localV.2.1 addr).symm),
      if_.trans (i.trans (congrFun localV.2.2.1 addr).symm)⟩
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (by decide +kernel)]
    exact (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct "i@1393" (by decide +kernel)).symm.trans (sync.cursorRead ("i@1393",u64 cursor) (by simp))
  have nextSync := ScanSync.of_frozen o entry t u current cursor originFrame entryLive liveU liveF inv sync.flags endRead
    completeF (immutable_trans sync.frozenImmutable checkedF.immutable) completeV formals cursorRead memory
  have sourcePath : Path lexerS3 o.af f t := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {f with todo := (.stmt Scan.punctuationStatement :: restF)} t at steps
    change AccessSafe lexerS3 o.af _ {f with todo := (.stmt Scan.punctuationStatement :: restF)} at safe
    rw [Split.restore_todo todoF] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,effectF.1,effectF.2.1⟩
  have targetPath : Path inlineProgram o.av v u := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps inlineProgram _ {v with todo := (.stmt Sites.punct00.expanded :: restV)} u at steps
    change AccessSafe inlineProgram o.av _ {v with todo := (.stmt Sites.punct00.expanded :: restV)} at safe
    rw [Split.restore_todo todoV] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  exact ⟨t,u,⟨sourcePath,targetPath,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (effectV.weaken (fun _ h => h.elim))⟩,nextSync,liveU,completeV,
    (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact resultF),
    (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact resultV),bound,two,
    (by cases checkedF.segment <;> assumption),(by cases checkedV.segment <;> assumption),
    keepF,(fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member)⟩

#print axioms call
end SInline.ScanPunctCall
