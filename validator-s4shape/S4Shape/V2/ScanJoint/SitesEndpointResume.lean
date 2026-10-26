import S4Shape.V2.ScanJoint.SitesClosedHelpers

-- @ref LLP 0002.003#118-s4-the-route — discharge endpoint resumption independently of a heterogeneous caller's private-cell map; only its actual prepared entry remains a premise.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

def endpointPre : EndpointHelper → EntryInput → Config → Prop
  | .ident => IdentPre
  | .vendor => VendorPre

def endpointVariant : EndpointHelper → Function
  | .ident => shapeIdent
  | .vendor => LaserFragment.fn_949

theorem endpoint_result_shape (h : EndpointHelper) (pre : endpointPre h a c)
    (segment : Segment lexerS3 h.fn.body c .returned values t n) :
    ∃ result, values = [u64 result] ∧ result ≤ a.n := by
  have raw : ∃ begin finish, Entry h.fn c c ∧ Source a c ∧ begin ≤ finish ∧ finish ≤ a.n ∧
      Inputs c [(h.first,u64 begin),(h.last,u64 finish)] := by cases h <;> exact pre
  obtain ⟨begin,finish,entry,source,lower,upper,inputs⟩ := raw
  obtain ⟨exit_,vs,after_,count,run,post,_,_⟩ := endpoint_summary (helper_summaries a) h
    c begin finish h.fn (endpoint_lookup h) c ⟨entry.2.1,entry,source,lower,upper,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨result,shape,guarantee⟩ := post.1
    exact ⟨result,(ScanMemory.ControlOrder.returned_segment_values segment run).trans shape,
      Nat.le_trans guarantee.2.1 upper⟩

theorem u64_injective_bounded (lower : x < 2^64) (upper : y < 2^64) (equal : u64 x = u64 y) : x = y := by
  have bits := Value.bits.inj equal
  have natural := congrArg BitVec.toNat (eq_of_heq bits.2)
  simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt lower,Nat.mod_eq_of_lt upper] using natural

theorem sync_after_scalar_effects (sync : ScanProgress.Sync o c d current cursor)
    (effectF : Effect LaserFragment.fn_934 c f (fun _ => False))
    (effectV : Effect shapeScan d v (fun _ => False))
    (memory : PublicEqual (Public o.af) f v)
    (inv : ScanInvariant o.af f o.initial current o.start o.finish cursor o.available)
    (endRead : Inputs f [("end@1289",u64 o.finish)])
    (cursorRead : Inputs v [("i@1393",u64 cursor)]) : ScanProgress.Sync o f v current cursor := by
  have memF : f.state.mem = c.state.mem := funext fun addr => (effectF.2.2.2.2.1 addr (by simp)).1
  have memV : v.state.mem = d.state.mem := funext fun addr => (effectV.2.2.2.2.1 addr (by simp)).1
  have initV : v.state.initialized = d.state.initialized := funext fun addr => (effectV.2.2.2.2.1 addr (by simp)).2
  have localF : Effect LaserFragment.fn_934 c f (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp)
  have localV : Effect shapeScan d v (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp)
  refine ⟨Split.live_after sync.frozenLive effectF,Split.live_after sync.variantLive effectV,inv,sync.flags,endRead,
    effectF.1.trans sync.frozenFrame,effectV.1.trans sync.variantFrame,
    effectF.2.1.trans sync.frozenCallers,effectV.2.1.trans sync.variantCallers,?_,cursorRead,memory,
    sync.frozenEffect.trans localF,sync.variantEffect.trans localV,?_,?_,?_,?_⟩
  · intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((sync.formals name member).trans (effectV.2.2.2.2.2.2.2.1 name
        (by rw [ScanProgress.params_eq]; exact member) (by simp)).symm)
  · rw [memF]; exact sync.frozenImmutable
  · rw [memV]; exact sync.variantImmutable
  · rw [memV]; exact sync.contract
  · simpa only [PoolsReady,effectV.1,memV,initV] using sync.pools

def EndpointReturned (h : EndpointHelper) (o : ScanProgress.Origin) (current : LexState)
    (cursor : Nat) (beforeF beforeV : Config) (restF restV : List Task) (f v : Config) : Prop :=
  ∃ result, ScanProgress.Sync o f v current cursor ∧
    Inputs f [((Scan.endpointSite h).destination,u64 result)] ∧
    Inputs v [((Scan.endpointSite h).destination,u64 result)] ∧
    EndpointGuarantee h o.af beforeF.state.mem cursor o.finish result ∧
    f.todo = restF ∧ v.todo = restV ∧
    (∀ name, name ≠ (Scan.endpointSite h).destination → f.frame.read f.state name = beforeF.frame.read beforeF.state name) ∧
    (∀ name, name ≠ (Scan.endpointSite h).destination → v.frame.read v.state name = beforeV.frame.read beforeV.state name)

theorem endpoint_resume (h : EndpointHelper)
    (sync : ScanProgress.Sync o c d current cursor)
    (arguments : Inputs c [((Scan.endpointSite h).firstArgument,u64 cursor),((Scan.endpointSite h).lastArgument,u64 o.finish)])
    (pending : c.todo = .stmt (Scan.endpointStatement h) :: restF)
    (setup : PreparedPair shapeProgram h.fn (endpointVariant h) (endpointPre h) c d)
    (inputF : setup.entry.af = o.af) (inputV : setup.entry.av = o.av)
    (destinationV : setup.variant.destinations = [(Scan.endpointSite h).destination])
    (nameV : setup.variant.name = h.fn.name) :
    ResumeData setup (fun _ _ _ => False) [] (EndpointReturned h o current cursor c d restF setup.variant.rest) := by
  intro values t u n k segmentF segmentV exit_
  have pre : endpointPre h o.af setup.entry.frozen := inputF ▸ setup.entry.pre
  obtain ⟨result,shape,resultBound⟩ := endpoint_result_shape h pre segmentF
  have callF := setup_at_call setup.frozen pending
  have lookupF : lexerS3.function setup.frozen.name = .ok h.fn := by rw [callF.2.1]; exact endpoint_lookup h
  have lookupV : shapeProgram.function setup.variant.name = .ok (endpointVariant h) := by
    rw [nameV]; cases h <;> rfl
  obtain ⟨bdF,bindingF,typeF⟩ := binding_of_decl sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == (Scan.endpointSite h).destination) =
      some ⟨(Scan.endpointSite h).destination,.int .w64 .unsigned .size,(Scan.endpointSite h).destination⟩ from by cases h <;> rfl)
  obtain ⟨bdV,bindingV,typeV⟩ := binding_of_decl sync.variantLive.shape
    (show shapeScan.locals.find? (·.name == (Scan.endpointSite h).destination) =
      some ⟨(Scan.endpointSite h).destination,.int .w64 .unsigned .size,(Scan.endpointSite h).destination⟩ from by cases h <;> rfl)
  obtain ⟨f,returnedF,frameF,todoF,callersF,stateF⟩ := scalar_return setup.frozen exit_.2.2.2.1.2.1
    (by rw [exit_.2.2.2.1.1,setup.entry.entries.frozenReady.2.1]; exact endpoint_results h)
    callF.1 bindingF (congrArg Local.ty typeF) (show (Ty.int .w64 .unsigned .size).accepts (u64 result) = true from rfl)
  obtain ⟨v,returnedV,frameV,todoV,callersV,stateV⟩ := scalar_return setup.variant exit_.2.2.2.2.2.1
    (by rw [exit_.2.2.2.2.1,setup.entry.entries.variantReady.2.1]; cases h <;> rfl)
    destinationV bindingV (congrArg Local.ty typeV) (show (Ty.int .w64 .unsigned .size).accepts (u64 result) = true from rfl)
  have storageF := storage_of_live setup.frozen sync.frozenLive (by rw [sync.frozenFrame]; exact o.entries.frozenBindings)
  have storageV := storage_of_live setup.variant sync.variantLive (by rw [sync.variantFrame]; exact o.entries.variantBindings)
  have policyF : ReadonlyPolicy setup.frozen LaserFragment.fn_934 [] [] := by
    apply readonlyPolicy_no_inouts setup.frozen
      (by intro actual lookup; rw [lookupF] at lookup; cases lookup; cases h <;> rfl)
      (fun bd member => (sync.frozenLive.bounds bd member).1)
      (by rw [sync.frozenFrame]; exact frameReady_formal_bindings o.entries.frozenReady)
    intro name member _
    rw [callF.1]
    cases h <;> simp [Scan.endpointSite,LaserFragment.fn_934,paramNames] at member ⊢ <;>
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have policyV : ReadonlyPolicy setup.variant shapeScan [] [] := by
    apply readonlyPolicy_no_inouts setup.variant
      (by intro actual lookup; rw [lookupV] at lookup; cases lookup; cases h <;> rfl)
      (fun bd member => (sync.variantLive.bounds bd member).1)
      (by rw [sync.variantFrame]; exact frameReady_formal_bindings o.entries.variantReady)
    intro name member _
    rw [ScanProgress.params_eq] at member
    rw [destinationV]
    cases h <;> simp [Scan.endpointSite,LaserFragment.fn_934,paramNames] at member ⊢ <;>
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have effectF := call_effect_of_storage setup.frozen storageF sync.frozenLive.distinct policyF
    (show ∀ addr, False → False from fun _ h => h.elim) exit_.2.2.2.1 returnedF
  have effectV := call_effect_of_storage setup.variant storageV sync.variantLive.distinct policyV
    (show ∀ addr, False → False from fun _ h => h.elim) exit_.2.2.2.2 returnedV
  have readsF := no_inout_call_reads setup.frozen storageF sync.frozenLive.distinct lookupF
    (by cases h <;> rfl) exit_.2.2.2.1 returnedF
  have readsV := no_inout_call_reads setup.variant storageV sync.variantLive.distinct lookupV
    (by cases h <;> rfl) exit_.2.2.2.2 returnedV
  rw [callF.1] at readsF
  rw [destinationV] at readsV
  let parent := {c with todo := setup.frozen.rest}
  obtain ⟨canonical,next,checked,_,inv,_,resultRead,guarantee,_⟩ := Scan.endpoint_preserves_scan o.af (helper_summaries o.af)
    parent o.initial current o.start o.finish cursor o.available h cursor o.finish (Split.live_todo sync.frozenLive _)
    sync.frozenInv arguments sync.cursor_bound sync.finish_bound
  have start : {parent with todo := .stmt (Scan.endpointStatement h) :: parent.todo} = c := by
    have todo := pending
    rw [←callF.2.2.2] at todo
    exact Split.restore_todo todo
  have canonicalPath := checked.segment.path
  rw [start] at canonicalPath
  have canonicalTodo : canonical.todo = setup.frozen.rest := by cases checked.segment <;> assumption
  have canonicalCallers : canonical.callers = c.callers := by cases checked.segment <;> assumption
  have chosenPath := call_steps setup.frozen (shape ▸ segmentF) returnedF
  have same := paths_same_continuation chosenPath canonicalPath (todoF.trans canonicalTodo.symm)
    (callersF.trans canonicalCallers.symm)
  have actualRead : f.frame.read f.state (Scan.endpointSite h).destination = .ok (u64 result) := by
    rw [frameF,stateF]; exact read_setCell_same bindingF
  have canonicalRead : f.frame.read f.state (Scan.endpointSite h).destination = .ok (u64 next) := same ▸ resultRead
  have maxInput : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
  have resultEq : result = next := u64_injective_bounded (by omega)
    (by have := guarantee.2.1; have := sync.finish_bound; omega)
    (Except.ok.inj (actualRead.symm.trans canonicalRead))
  have resumed := sync_after_scalar_effects sync effectF effectV (inputF ▸ return_publicEqual exit_.1 returnedF returnedV)
    (same ▸ inv)
    (inputs_after_call sync.endRead frameF readsF (by intro nv member; rcases List.mem_singleton.mp member with rfl; cases h <;> simp [Scan.endpointSite]))
    (inputs_after_call sync.cursorRead frameV readsV (by intro nv member; rcases List.mem_singleton.mp member with rfl; cases h <;> simp [Scan.endpointSite]))
  refine ⟨f,v,shape ▸ returnedF,shape ▸ returnedV,result,resumed,?_,?_,?_,todoF.trans callF.2.2.2,todoV,?_,?_⟩
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    exact actualRead
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,stateV]; exact read_setCell_same bindingV
  · rw [resultEq]; exact guarantee
  · intro name different; exact readsF name (by simpa using different)
  · intro name different; exact readsV name (by simpa using different)

#print axioms endpoint_resume
end S4Shape.V2.ScanJoint.Sites
