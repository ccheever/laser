import S4Shape.V2.ScanJoint.SitesFrozenCalls

-- @ref LLP 0002.003#118-s4-the-route — close actual V2 target number/template preparation and ready frames separately from the remaining heterogeneous EntryPair and caller-resumption relations.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open ScanProgress (BodyPoint LoadedPoint)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem number_target_setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : Decimal.EntryPoint o b r) (np : Decimal.NumberPoint o b r entry)
    (cp : Decimal.CallPoint o b r entry np) :
    ∃ base, FrameReady LaserFragment.fn_938 base ∧ Nonempty (CallSetup shapeProgram LaserFragment.fn_938 cp.variant base) ∧
      Inputs base [("begin@4894",u64 b.cursor),("end@4907",u64 np.next)] ∧
      base.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
  let site := Scan.numberSite
  let parent := {cp.variant with todo := Decimal.callRest true o b}
  let base := {numberCallee o.av parent site.destination b.cursor np.next with todo := []}
  have live := cp.variantLive
  have rank : 1 < callRank cp.variant.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ cp.variant.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd,binding,type⟩ := Hoare.binding_of_decl live.shape
    (show shapeScan.locals.find? (·.name == site.destination) = some ⟨site.destination,.bool,site.destination⟩ from rfl)
  have buffer : cp.variant.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
    rw [cp.variantEffect.1]
    exact entry.sync.variant_source
  have names : distinct (cp.variant.frame.buffers.map (·.name)) = true := by
    rw [cp.variantEffect.1,entry.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  let setup : CallSetup shapeProgram LaserFragment.fn_938 cp.variant base :=
    ⟨[site.destination],"number_overflows",[.buffer "b",.value (.local "begin@1610"),.value (.local "i@1393")],
      site.site,Decimal.callRest true o b,cp.variantTodo,rfl,
      number_prepare_from_buffer shapeProgram (by rfl) o.av parent site.destination "begin@1610" "i@1393" b.cursor np.next
        binding (congrArg Local.ty type) (cp.variantArgs ("begin@1610",u64 b.cursor) (by simp))
        (cp.variantArgs ("i@1393",u64 np.next) (by simp)) buffer names
        (fun b member => (live.bounds b member).1) rank ranks⟩
  exact ⟨base,number_ready o.av parent site.destination b.cursor np.next live.fresh rank ranks,⟨setup⟩,
    number_inputs o.av parent site.destination b.cursor np.next,rfl⟩

 theorem template_target_setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Quoted.Point o b r .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : Quoted.Template.CallPoint q) :
    ∃ base, FrameReady LaserFragment.fn_947 base ∧ Nonempty (CallSetup shapeProgram LaserFragment.fn_947 tp.variant base) ∧
      Inputs base [("start@1450",u64 b.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.current.ntok)] ∧
      base.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ ∧
      base.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,o.av.tokens,o.av.tokenCapacity,"Token",true⟩ := by
  let site := Scan.templateSite
  let rest := .stmt (Quoted.Template.copies true) :: .stmt (Quoted.Template.post true) :: Identifier.commitRest true o b
  let parent := {tp.variant with todo := rest}
  let base := {templateCallee o.av parent site.firstDestination site.lastDestination b.cursor o.finish b.current.ntok with todo := []}
  have live := tp.sync.variantLive
  have rank : 1 < callRank tp.variant.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ tp.variant.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd0,binding0,type0⟩ := Hoare.binding_of_decl live.shape
    (show shapeScan.locals.find? (·.name == site.firstDestination) = some ⟨site.firstDestination,.bool,site.firstDestination⟩ from rfl)
  obtain ⟨bd1,binding1,type1⟩ := Hoare.binding_of_decl live.shape
    (show shapeScan.locals.find? (·.name == site.lastDestination) = some ⟨site.lastDestination,.int .w64 .unsigned .size,site.lastDestination⟩ from rfl)
  have tokens : tp.variant.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,o.av.tokens,o.av.tokenCapacity,"Token",true⟩ := by
    rw [tp.sync.variantFrame,←o.entries.buffers ⟨"toks","Token",true⟩ (by decide),o.ready.2.1.2]
    rw [o.same.2.1,o.same.2.2.2.2.2.1]
  have names : distinct (tp.variant.frame.buffers.map (·.name)) = true := by
    rw [tp.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  let setup : CallSetup shapeProgram LaserFragment.fn_947 tp.variant base :=
    ⟨[site.firstDestination,site.lastDestination],"template_end",
      [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289"),.value (.local "scratch_start@3421"),.buffer "toks"],
      site.site,rest,tp.variantTodo,rfl,
      template_prepare_from_buffers shapeProgram (by rfl) o.av parent site.firstDestination site.lastDestination
        "i@1393" "end@1289" "scratch_start@3421" b.cursor o.finish b.current.ntok
        binding0 binding1 (by decide) (congrArg Local.ty type0) (congrArg Local.ty type1)
        (tp.sync.header_inputs ("i@1393",u64 b.cursor) (by simp))
        (tp.sync.header_inputs ("end@1289",u64 o.finish) (by simp)) tp.variantScratch
        tp.sync.variant_source tokens names (fun b member => (live.bounds b member).1) rank ranks⟩
  exact ⟨base,template_ready o.av parent site.firstDestination site.lastDestination
    b.cursor o.finish b.current.ntok live.fresh rank ranks,⟨setup⟩,
    template_inputs o.av parent site.firstDestination site.lastDestination b.cursor o.finish b.current.ntok,rfl,rfl⟩

#print axioms number_target_setup
#print axioms template_target_setup
end S4Shape.V2.ScanJoint.Sites
