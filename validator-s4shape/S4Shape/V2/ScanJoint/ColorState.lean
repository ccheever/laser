import S4Shape.V2.ScanJoint.ColorFrozenCode

-- @ref LLP 0002.003#118-s4-the-route — a color-loop checkpoint carries both actual frames and source bytes inside the joint path relation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Path)
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Facts (o : ScanProgress.Origin) (f v : Config) (pos finish : Nat) : Prop where
  frozen : ScanSplit.Quoted.ColorFrame o.af finish f pos
  variant : ScanProgress.Decimal.Facts o.av v pos finish
  variantLive : LiveFrame shapeScan v
  bytes : ∀ i, i < o.af.n+64 → byteAt o.af f.state.mem i = byteAt o.av v.state.mem i

theorem Facts.with_todo (h : Facts o f v pos finish) (todoF todoV : List Task) :
    Facts o {f with todo := todoF} {v with todo := todoV} pos finish :=
  ⟨h.frozen.todo _,ScanProgress.Decimal.facts_todo h.variant _,Split.live_todo h.variantLive _,h.bytes⟩

theorem Facts.after (h : Facts o f v pos finish)
    (frameF : t.frame = f.frame) (frameV : u.frame = v.frame)
    (effectF : ReadEffect keep f.frame f.state t.state) (effectV : ReadEffect keep v.frame v.state u.state)
    (scopeF : t.callers = f.callers) (scopeV : u.callers = v.callers)
    (effect : Effect shapeScan v u (fun _ => False))
    (readF : t.frame.read t.state "i@1393" = .ok (u64 next))
    (readV : u.frame.read u.state "i@1393" = .ok (u64 next)) : Facts o t u next finish := by
  have memF : t.state.mem = f.state.mem := effectF.1.2.1
  have memV : u.state.mem = v.state.mem := effectV.1.2.1
  have initV : u.state.initialized = v.state.initialized := effectV.1.2.2.1
  refine ⟨ScanSplit.Quoted.color_frame_read h.frozen frameF scopeF effectF readF,?_,
    Split.live_after h.variantLive effect,?_⟩
  · refine ⟨by simpa only [frameV] using h.variant.shape,
      by simpa only [frameV] using h.variant.distinct,?_,?_⟩
    · simpa only [VSource,frameV,memV,initV] using h.variant.source
    · intro nv member
      simp only [ScanProgress.Decimal.env,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl
      · exact readV
      · rw [frameV]
        have kept : v.frame.read u.state "end@1289" = v.frame.read v.state "end@1289" :=
          effectV.1.2.2.2.2.2 "end@1289" (by simp [keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly])
        exact kept.trans (h.variant.inputs ("end@1289",u64 finish) (by simp [ScanProgress.Decimal.env]))
  · simpa only [memF,memV] using h.bytes

theorem read_exec_pair_env (h : Facts o f v pos finish)
    (inputF : Inputs f inputEnvF) (inputV : Inputs v inputEnvV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt codeV :: restV)
    (runF : Symbolic.execControl (controlReadAtom LaserFragment.fn_934.locals keep (Scan.sourceLengths o.af)
        (byteFetch "b" o.af.source (o.af.n+64) f.state.mem)) LaserFragment.fn_934.locals keep
      (Scan.sourceLengths o.af) inputEnvF codeF = .ok (outF,.normal))
    (runV : exec o.av v.state.mem inputEnvV codeV = .ok (outV,.normal))
    (cursorF : Symbolic.read outF "i@1393" = .ok (u64 next))
    (cursorV : Hoare.Symbolic.read outV "i@1393" = .ok (u64 next)) :
    ∃ t u, PairedPath o f v t u ∧ Facts o t u next finish ∧
      t.frame = f.frame ∧ u.frame = v.frame ∧
      ReadEffect keep f.frame f.state t.state ∧ ReadEffect keep v.frame v.state u.state ∧
      Agrees t.frame t.state outF ∧ Hoare.Symbolic.Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV := by
  obtain ⟨t,checkedF,frameF,readF,agreeF⟩ := ScanSplit.Quoted.read_exec
    (c := {f with todo := restF}) h.frozen.source (Split.live_todo h.frozen.live restF) inputF runF
  obtain ⟨u,checkedV,frameV,readV,agreeV,_⟩ := Hoare.Symbolic.execControlRead_sound shapeProgram o.av codeV
    {v with todo := restV} h.variant.shape h.variant.distinct (Simple.agrees_of_inputs inputV)
    (v_source_lengths h.variant.source) (v_source_fetch h.variant.source) runV
  have scopeF : t.callers = f.callers := by cases checkedF.segment <;> assumption
  have scopeV : u.callers = v.callers := by cases checkedV.segment <;> assumption
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effectF := effect_of_read h.frozen.live frameF scopeF (ScanSplit.Quoted.read_restrict readF names)
  have effectV := effect_of_read h.variantLive frameV scopeV (ScanSplit.Quoted.read_restrict readV
    (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have pathF : Path lexerS3 o.af f t := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {f with todo := .stmt codeF :: restF} t at steps
    change AccessSafe lexerS3 o.af _ {f with todo := .stmt codeF :: restF} at safe
    rw [Split.restore_todo todoF] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,frameF,scopeF⟩
  have pathV : Path shapeProgram o.av v u := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {v with todo := .stmt codeV :: restV} u at steps
    change AccessSafe shapeProgram o.av _ {v with todo := .stmt codeV :: restV} at safe
    rw [Split.restore_todo todoV] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,scopeV⟩
  exact ⟨t,u,paired_read pathF pathV effectF effectV,
    h.after frameF frameV readF readV scopeF scopeV effectV (agreeF _ _ cursorF) (agreeV _ _ cursorV),
    frameF,frameV,readF,readV,agreeF,agreeV,
    by cases checkedF.segment <;> assumption,by cases checkedV.segment <;> assumption⟩

theorem read_exec_pair (h : Facts o f v pos finish)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt codeV :: restV)
    (runF : Symbolic.execControl (controlReadAtom LaserFragment.fn_934.locals keep (Scan.sourceLengths o.af)
        (byteFetch "b" o.af.source (o.af.n+64) f.state.mem)) LaserFragment.fn_934.locals keep
      (Scan.sourceLengths o.af) (env pos finish) codeF = .ok (outF,.normal))
    (runV : exec o.av v.state.mem (env pos finish) codeV = .ok (outV,.normal))
    (cursorF : Symbolic.read outF "i@1393" = .ok (u64 next))
    (cursorV : Hoare.Symbolic.read outV "i@1393" = .ok (u64 next)) :
    ∃ t u, PairedPath o f v t u ∧ Facts o t u next finish ∧
      t.frame = f.frame ∧ u.frame = v.frame ∧
      ReadEffect keep f.frame f.state t.state ∧ ReadEffect keep v.frame v.state u.state ∧
      Agrees t.frame t.state outF ∧ Hoare.Symbolic.Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV :=
  read_exec_pair_env h h.frozen.inputs h.variant.inputs todoF todoV runF runV cursorF cursorV

#print axioms read_exec_pair
end S4Shape.V2.ScanJoint.Quoted.Color
