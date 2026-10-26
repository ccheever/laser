import S4Shape.V2.ScanJoint.Punct
import S4Shape.V2.ScanJoint.PunctCall

-- @ref LLP 0002.003#118-s4-the-route — discharge the actual unchanged punct invocation without another refinement or prepared-pair hypothesis.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScanProgress (Sync BodyPoint LoadedPoint Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem punct_invocation : PunctInvocation := by
  intro o b r p q cp
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  let baseF := {cp.frozen with todo := punctCallRest false o b}
  let baseV := {cp.variant with todo := punctCallRest true o b}
  obtain ⟨f,checkedF,liveF,inv,effectF,resultF,kb,two,otherF⟩ :=
    Scan.punctuation_preserves_scan o.af (helper_summaries o.af) baseF o.initial b.current
      o.start o.finish b.cursor o.available byte cp.right (Split.live_todo cp.sync.frozenLive baseF.todo)
      cp.sync.frozenInv cp.frozenArgs
  have declared : shapeScan.locals.find? (·.name == "$callResult377") =
      some ⟨"$callResult377",.int .w32 .unsigned .machine,"$callResult377"⟩ := rfl
  obtain ⟨binding,found,type⟩ := binding_of_decl cp.sync.variantLive.shape declared
  have leftV : baseV.frame.read baseV.state "c@1484" = .ok (.bits .w8 byte) :=
    cp.variantArgs ("c@1484",.bits .w8 byte) (by simp [punctArguments,byte])
  have rightV : baseV.frame.read baseV.state "$ifResult367" = .ok (.bits .w8 cp.right) :=
    cp.variantArgs ("$ifResult367",.bits .w8 cp.right) (by simp [punctArguments])
  have rank : 0 < callRank baseV.frame.function := by rw [cp.sync.variantLive.function]; decide
  have ranks : ∀ caller ∈ baseV.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have := cp.sync.variantLive.callers caller member
    change 3 < callRank caller.frame.function at this
    omega
  obtain ⟨v,checkedV,frameV,callersV,resultV,memV,initV,nextV,freshV,cellsV,accessV,_,_⟩ :=
    PunctCall.punct_call_checked o.av (PunctLeaf.punct o.av) baseV "$callResult377" "c@1484" "$ifResult367"
      ⟨"lexer.lsr",158,14,[]⟩ byte cp.right found (by rw [type])
      (cp.sync.variantLive.bounds binding (binding_member found)).1 leftV rightV
      (fun binding member => (cp.sync.variantLive.bounds binding member).1)
      cp.sync.variantLive.fresh rank ranks
  have otherV (name : Name) (different : name ≠ "$callResult377") :
      v.frame.read v.state name = baseV.frame.read baseV.state name :=
    read_preserved_except cp.sync.variantLive.distinct
      (fun binding member => (cp.sync.variantLive.bounds binding member).1)
      found frameV cellsV different
  have readV : AllocReadEffect routeKeep cp.variant.frame cp.variant.state v.state := by
    have grows : cp.variant.state.nextCell ≤ v.state.nextCell := by
      change cp.variant.state.nextCell+32 ≤ v.state.nextCell at nextV
      omega
    refine ⟨grows,memV,initV,?_,?_,fun _ _ => freshV,[],by simpa using accessV,by simp⟩
    · intro cell old outside
      exact cellsV cell old ((outside binding (binding_member found)).symm)
    · intro name member
      have different : name ≠ "$callResult377" := by
        intro same
        subst name
        simp [routeKeep,Scan.scanKeep,Scan.scanReadonly] at member
      simpa only [frameV] using otherV name different
  have effectV := ScanValues.Lockstep.effect_of_alloc_read cp.sync.variantLive frameV callersV
    (alloc_read_restrict readV (by
      intro name member
      rw [ScanProgress.params_eq] at member
      exact List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))))
  have pathF : Path lexerS3 o.af cp.frozen f := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {cp.frozen with todo := .stmt (punctCall false) :: punctCallRest false o b} f at steps
    change AccessSafe lexerS3 o.af _ {cp.frozen with todo := .stmt (punctCall false) :: punctCallRest false o b} at safe
    rw [Split.restore_todo cp.frozenTodo] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,effectF.1,effectF.2.1⟩
  have pathV : Path shapeProgram o.av cp.variant v := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {cp.variant with todo := .stmt (punctCall true) :: punctCallRest true o b} v at steps
    change AccessSafe shapeProgram o.av _ {cp.variant with todo := .stmt (punctCall true) :: punctCallRest true o b} at safe
    rw [Split.restore_todo cp.variantTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have paired := paired_read pathF pathV effectF effectV
  have endRead : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (cp.sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorV : Inputs v [("i@1393",u64 b.cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (otherV "i@1393" (by decide)).trans (cp.sync.cursorRead ("i@1393",u64 b.cursor) (by simp))
  have after := sync_after_read cp.sync paired effectF effectV (by simp) inv endRead cursorV (by simp)
  have carryF : Inputs f (carry byte b.cursor o.finish (b.cursor-b.current.base+1)) := by
    intro nv member
    have different : nv.1 ≠ Scan.punctuationSite.destination := by
      simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> simp [Scan.punctuationSite]
    exact (otherF nv.1 different).trans (cp.frozenReads nv member)
  have carryV : Inputs v (carry byte b.cursor o.finish (b.cursor-b.current.base+1)) := by
    intro nv member
    have different : nv.1 ≠ "$callResult377" := by
      simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> simp
    exact (otherV nv.1 different).trans (cp.variantReads nv member)
  have resultF' : Inputs f [("$callResult377",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact resultF
  have resultV' : Inputs v [("$callResult377",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact resultV
  exact ⟨⟨f,v,paired,after,carryF,carryV,resultF',resultV',kb,two,
    by cases checkedF.segment <;> assumption,by cases checkedV.segment <;> assumption⟩⟩

#print axioms punct_invocation
end S4Shape.V2.ScanJoint.Identifier
