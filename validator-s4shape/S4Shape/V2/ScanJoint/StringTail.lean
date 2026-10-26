import S4Shape.V2.ScanJoint.StringLoopRow
import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — string setup, literal refusal and emit join are proved around one shared loop replay row.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem string_of_loop (emit : EmitRefines) (emits : EmitCalls) (row : LoopReplay) : ArmReplay .stringLiteral := by
  intro o b r q
  obtain ⟨sp⟩ := setup o b r q
  obtain ⟨lp⟩ := row o b r q sp
  have readF : ReadEffect Color.keep q.frozen.frame q.frozen.state lp.frozen.state :=
    sp.frozenRead.trans (by simpa only [sp.path.frozen.frame] using lp.frozenRead)
  have readV : ReadEffect Color.keep q.variant.frame q.variant.state lp.variant.state :=
    sp.variantRead.trans (by simpa only [sp.path.variant.frame] using lp.variantRead)
  have path := sp.path.trans lp.path
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Color.keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effectF := effect_of_read q.sync.frozenLive path.frozen.frame path.frozen.callers
    (ScanSplit.Quoted.read_restrict readF names)
  have effectV := effect_of_read q.sync.variantLive path.variant.frame path.variant.callers
    (ScanSplit.Quoted.read_restrict readV (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  rcases lp.result with ⟨restF,restV,todoF,todoV⟩ | ⟨closed,closedF,closedV,todoF,todoV⟩
  · exact Or.inl ⟨lp.frozen,lp.variant,path,finish_after_read_effects q.sync .escapeEnd effectF effectV todoF todoV⟩
  · have lower : b.cursor < lp.next := by have := lp.lower; omega
    have inv := ScanSplit.Quoted.invariant_of_read_cursor q.sync.frozenInv path.frozen.frame readF
      (fun _ member => List.mem_append_left _ member) (Nat.le_of_lt lower) lp.upper
      (lp.facts.frozen.inputs ("i@1393",u64 lp.next) (by simp [ScanSplit.Quoted.colorEnv]))
    obtain ⟨knownF,knownV⟩ := loop_coordinates o b r q path lp.facts readF readV
    let restF := .stmt (kindCode false) :: Identifier.commitRest false o b
    let restV := .stmt (kindCode true) :: Identifier.commitRest true o b
    let f0 := {lp.frozen with todo := .stmt (refusal false) :: restF}
    let v0 := {lp.variant with todo := .stmt (refusal true) :: restV}
    have splitPath : PairedPath o lp.frozen lp.variant f0 v0 := seq_pair o lp.frozen lp.variant
      (todoF.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b) (after_shape false)))
      (todoV.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest true o b) (after_shape true)))
    have liveF := Split.live_after q.sync.frozenLive effectF
    have liveV := Split.live_after q.sync.variantLive effectV
    obtain ⟨outF,runF,testF⟩ := refusal_certificate false closed
    obtain ⟨outV,runV,testV⟩ := refusal_certificate true closed
    have agreeF : Symbolic.Agrees f0.frame f0.state [("closed@2835",.bool closed)] :=
      Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedF)
    have agreeV : Symbolic.Agrees v0.frame v0.state [("closed@2835",.bool closed)] :=
      Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedV)
    obtain ⟨f,pf,_,frameF,localF,_,todoF⟩ := control_select_path (p := lexerS3) (a := o.af)
      (Split.live_todo liveF f0.todo) agreeF
      (congrArg (fun s => Task.stmt s :: restF) (refusal_shape false)) runF testF
    obtain ⟨v,pv,_,frameV,localV,_,todoV⟩ := control_select_path (p := shapeProgram) (a := o.av)
      (Split.live_todo liveV v0.todo) agreeV
      (congrArg (fun s => Task.stmt s :: restV) (refusal_shape true)) runV testV
    have formalNames (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep :=
      List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
    have effF := effect_of_local liveF frameF pf.callers (localF.restrict formalNames)
    have effV := effect_of_local liveV frameV pv.callers
      (localV.restrict (by intro name member; apply formalNames name; rwa [ScanProgress.params_eq] at member))
    have totalF := effectF.trans effF
    have totalV := effectV.trans effV
    have selectedPath := splitPath.trans (paired_read pf pv effF effV)
    have prefix_ := path.trans selectedPath
    cases closed
    · exact Or.inl ⟨f,v,prefix_,finish_after_read_effects q.sync .stringUnclosed totalF totalV todoF todoV⟩
    · let f1 := {f with todo := restF}
      let v1 := {v with todo := restV}
      have skipPath : PairedPath o f v f1 v1 := todo_pair o f v
        (by simp [step,perform,todoF,performStmt,f1,Pure.pure,Except.pure])
        (by simp [step,perform,todoV,performStmt,v1,Pure.pure,Except.pure])
      have afterInv := Scan.invariant_of_local inv frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
      have afterKnownF := Color.coordinates_after knownF frameF localF
      have afterKnownV := Color.coordinates_after knownV frameV localV
      obtain ⟨outF,runF,kindF⟩ := kind_certificate false
      obtain ⟨outV,runV,kindV⟩ := kind_certificate true
      obtain ⟨h,committed,larger⟩ := kind_join emit emits o b r q.sync totalF totalV afterInv afterKnownF afterKnownV
        lower lp.upper (by decide : 3 ≤ 41) (f := f1) (v := v1) rfl rfl runF runV kindF kindV
      exact Or.inr ⟨h,prefix_.trans (skipPath.trans committed),larger⟩

#print axioms string_of_loop
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
