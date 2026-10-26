import S4Shape.V2.ScanJoint.ColorInvalid
import S4Shape.V2.ScanJoint.CheckedSelect
import S4Shape.V2.ScanJoint.AllocRead

-- @ref LLP 0002.003#118-s4-the-route — allocating read-only acceptance calls stay inside the common ordered-trace relation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem count_inputs (variant : Bool) (begin next finish count : Nat)
    (agree : CoreRules.Symbolic.Agrees c.frame c.state (countOut variant begin next finish count)) :
    Inputs c (countOut variant begin next finish count) := by
  apply inputs_of_agrees agree
  intro nv member
  cases variant
  case false =>
    simp [countOut,countInitOut,countInput,ScanSplit.Quoted.colorCaptureInput,
      ScanSplit.Quoted.colorPostInput] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals rfl
  case true =>
    simp [countOut,countInitOut,countInput,ScanSplit.Quoted.colorCaptureInput,
      ScanSplit.Quoted.colorPostInput] at member
    rcases member with rfl | rfl | rfl | rfl
    all_goals rfl

structure AcceptPoint {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .color (arm false .color) (arm true .color)} (pp : PostPoint q) (selected : Bool) where
  frozen : Config
  variant : Config
  path : PairedPath o pp.frozen pp.variant frozen variant
  invariant : ScanInvariant o.af frozen o.initial b.current o.start o.finish pp.next o.available
  frozenEffect : Effect LaserFragment.fn_934 pp.frozen frozen (fun _ => False)
  variantEffect : Effect shapeScan pp.variant variant (fun _ => False)
  frozenKnown : Inputs frozen (coordinates b.cursor pp.next o.finish o.initial.base)
  variantKnown : Inputs variant (coordinates b.cursor pp.next o.finish o.initial.base)
  frozenTodo : frozen.todo = .stmt (if selected then .ret [.lit (u32 7)] else .skip) :: .stmt (kindCode false) :: Identifier.commitRest false o b
  variantTodo : variant.todo = .stmt (if selected then .ret [.lit (u32 7)] else .skip) :: .stmt (kindCode true) :: Identifier.commitRest true o b

theorem coordinates_alloc (input : Inputs f (coordinates begin next finish base))
    (frame : t.frame = f.frame) (effect : AllocReadEffect postKeep f.frame f.state t.state) :
    Inputs t (coordinates begin next finish base) := by
  intro nv member
  rw [frame,effect.params nv.1 (by
    simp only [coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [postKeep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly])]
  exact input nv member

theorem accept_point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q) (cp : CounterPoint pp)
    (runF : CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom o.af cp.frozen.state.mem)
      LaserFragment.fn_934.locals postKeep CoreRules.Symbolic.noLengths
      (countOut false b.cursor pp.next o.finish pp.count) (acceptPrep false) = .ok (outF,.normal))
    (runV : Symbolic.execControl (atAtom o.av cp.variant.state.mem) shapeScan.locals postKeep Symbolic.noLengths
      (countOut true b.cursor pp.next o.finish pp.count) (acceptPrep true) = .ok (outV,.normal))
    (testF : CoreRules.Symbolic.eval outF CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool selected))
    (testV : Symbolic.eval outV Symbolic.noLengths (acceptCondition true) = .ok (.bool selected)) :
    Nonempty (AcceptPoint pp selected) := by
  have liveF := Split.live_after (Split.live_after q.sync.frozenLive pp.frozenEffect) cp.frozenEffect
  have liveV := Split.live_after (Split.live_after q.sync.variantLive pp.variantEffect) cp.variantEffect
  let restF := .stmt (kindCode false) :: Identifier.commitRest false o b
  let restV := .stmt (kindCode true) :: Identifier.commitRest true o b
  let beforeF := {cp.frozen with todo := .branch (acceptCondition false) (.ret [.lit (u32 7)]) .skip :: restF}
  let beforeV := {cp.variant with todo := .branch (acceptCondition true) (.ret [.lit (u32 7)]) .skip :: restV}
  obtain ⟨t,checkedF,frameF,readF,agreeF⟩ := ScanSplit.Quoted.color_at_exec o.af (helper_summaries o.af)
    beforeF o.initial b.current o.start o.finish pp.next o.available
    (Split.live_todo liveF _) cp.invariant (count_inputs false _ _ _ _ cp.frozenAgrees) runF
  have memory : cp.variant.state.mem = pp.variant.state.mem :=
    funext (fun a => (cp.variantEffect.2.2.2.2.1 a (by simp)).1)
  have initialized : cp.variant.state.initialized = pp.variant.state.initialized :=
    funext (fun a => (cp.variantEffect.2.2.2.2.1 a (by simp)).2)
  have source : IdentProof.VSource o.av beforeV := by
    simpa only [IdentProof.VSource,beforeV,cp.variantEffect.1,memory,initialized] using pp.facts.variant.source
  have names : distinct (beforeV.frame.buffers.map (·.name)) = true := by
    simpa only [beforeV,cp.variantEffect.1,pp.variantEffect.1,q.sync.variantFrame] using o.entries.variantBufferDistinct
  obtain ⟨u,checkedV,frameV,readV,agreeV,_⟩ := at_exec_sound beforeV (Split.live_todo liveV _) source names
    (count_inputs true _ _ _ _ cp.variantAgrees) runV
  have evalF : evalBool t.frame t.state (acceptCondition false) = .ok selected := by
    unfold evalBool
    rw [CoreRules.Symbolic.eval_sound agreeF (CoreRules.Symbolic.noLengths_sound _ _) _ _ testF]
    rfl
  have evalV : evalBool u.frame u.state (acceptCondition true) = .ok selected := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeV (Symbolic.noLengths_sound _ _) _ _ testV]
    rfl
  have pf := checked_select_path
    (cp.frozenTodo.trans (congrArg (fun s => Task.stmt s :: restF) (refuse_shape false))) checkedF frameF evalF
  have pv := checked_select_path
    (cp.variantTodo.trans (congrArg (fun s => Task.stmt s :: restV) (refuse_shape true))) checkedV frameV evalV
  have namesF (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := ScanValues.Lockstep.effect_of_alloc_read liveF frameF pf.callers (alloc_read_restrict readF namesF)
  have effV := ScanValues.Lockstep.effect_of_alloc_read liveV frameV pv.callers
    (alloc_read_restrict readV (by intro name member; apply namesF name; rwa [ScanProgress.params_eq] at member))
  have inv := invariant_alloc_read cp.invariant frameF readF (fun _ h => List.mem_append_left _ h)
  exact ⟨⟨_,_,cp.path.trans (paired_read pf pv effF effV),inv,
    cp.frozenEffect.trans effF,cp.variantEffect.trans effV,
    coordinates_alloc cp.frozenKnown frameF readF,coordinates_alloc cp.variantKnown frameV readV,rfl,rfl⟩⟩

#print axioms accept_point
end S4Shape.V2.ScanJoint.Quoted.Color
