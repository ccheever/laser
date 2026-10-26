import S4Shape.V2.ScanJoint.SitesAssembly
import S4Shape.V2.Prep.NumberEntry
import S4Shape.V2.Prep.TemplateEntry

-- @ref LLP 0002.003#118-s4-the-route — discharge the frozen half of V2's remaining number/template calls at their actual joint checkpoints, independently of heterogeneous caller maps and resumption.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open ScanProgress (BodyPoint LoadedPoint)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem number_frozen_setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : Decimal.EntryPoint o b r) (np : Decimal.NumberPoint o b r entry)
    (cp : Decimal.CallPoint o b r entry np) :
    ∃ base, NumberPre o.af base ∧ Nonempty (CallSetup lexerS3 LaserFragment.fn_938 cp.frozen base) ∧
      Inputs base [("begin@4894",u64 b.cursor),("end@4907",u64 np.next)] := by
  let site := Scan.numberSite
  let parent := {cp.frozen with todo := Decimal.callRest false o b}
  let base := {numberCallee o.af parent site.destination b.cursor np.next with todo := []}
  have live := cp.frozenLive
  have rank : 1 < callRank cp.frozen.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ cp.frozen.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd,binding,type⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.destination) = some ⟨site.destination,.bool,site.destination⟩ from rfl)
  let setup : CallSetup lexerS3 LaserFragment.fn_938 cp.frozen base :=
    ⟨[site.destination],"number_overflows",[.buffer "b",.value (.local site.firstArgument),.value (.local site.lastArgument)],
      site.site,Decimal.callRest false o b,cp.frozenTodo,rfl,
      number_call_prepared o.af parent site.destination site.firstArgument site.lastArgument b.cursor np.next
        binding (congrArg Local.ty type) (cp.frozenArgs ("$callArgument204",u64 b.cursor) (by simp)) (cp.frozenArgs ("$callArgument205",u64 np.next) (by simp)) cp.invariant.1
        (fun b member => (live.bounds b member).1) rank ranks⟩
  have ready : FrameReady LaserFragment.fn_938 base := number_ready o.af parent site.destination b.cursor np.next live.fresh rank ranks
  have pre : NumberPre o.af base :=
    ⟨b.cursor,np.next,⟨rfl,ready⟩,number_source (dst := site.destination) cp.invariant.1,
      number_pool (dst := site.destination) cp.invariant.1 cp.invariant.2.2.1,cp.number,number_inputs o.af parent site.destination b.cursor np.next⟩
  exact ⟨base,pre,⟨setup⟩,number_inputs o.af parent site.destination b.cursor np.next⟩

 theorem template_frozen_setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Quoted.Point o b r .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : Quoted.Template.CallPoint q) :
    ∃ base, TemplatePre o.af base ∧ Nonempty (CallSetup lexerS3 LaserFragment.fn_947 tp.frozen base) ∧
      Inputs base [("start@1450",u64 b.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.current.ntok)] := by
  let site := Scan.templateSite
  let rest := .stmt (Quoted.Template.copies false) :: .stmt (Quoted.Template.post false) :: Identifier.commitRest false o b
  let parent := {tp.frozen with todo := rest}
  let base := {templateCallee o.af parent site.firstDestination site.lastDestination b.cursor o.finish b.current.ntok with todo := []}
  have live := tp.sync.frozenLive
  have inv := tp.sync.frozenInv
  have rank : 1 < callRank tp.frozen.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ tp.frozen.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd0,binding0,type0⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.firstDestination) = some ⟨site.firstDestination,.bool,site.firstDestination⟩ from rfl)
  obtain ⟨bd1,binding1,type1⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.lastDestination) = some ⟨site.lastDestination,.int .w64 .unsigned .size,site.lastDestination⟩ from rfl)
  let setup : CallSetup lexerS3 LaserFragment.fn_947 tp.frozen base :=
    ⟨[site.firstDestination,site.lastDestination],"template_end",
      [.buffer "b",.value (.local site.startArgument),.value (.local site.limitArgument),.value (.local site.scratchArgument),.buffer "toks"],
      site.site,rest,tp.frozenTodo,rfl,
      template_call_prepared o.af parent site.firstDestination site.lastDestination site.startArgument site.limitArgument site.scratchArgument
        b.cursor o.finish b.current.ntok binding0 binding1 (by decide) (congrArg Local.ty type0) (congrArg Local.ty type1)
        (tp.frozenArguments ("$callArgument258",u64 b.cursor) (by simp)) (tp.frozenArguments ("$callArgument259",u64 o.finish) (by simp)) (tp.frozenArguments ("$callArgument260",u64 b.current.ntok) (by simp)) inv.1 inv.2.1
        (fun b member => (live.bounds b member).1) rank ranks⟩
  have ready : FrameReady LaserFragment.fn_947 base := template_ready o.af parent site.firstDestination site.lastDestination
    b.cursor o.finish b.current.ntok live.fresh rank ranks
  have inside : b.cursor < o.finish := b.inside
  have upper : o.finish ≤ o.af.n := tp.sync.finish_bound
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,credit,room,tail⟩ := inv
  have pre : TemplatePre o.af base :=
    ⟨b.cursor,o.finish,b.current.ntok,b.current.ntok,o.finish-b.cursor,⟨rfl,ready⟩,
      template_source (dst0 := site.firstDestination) (dst1 := site.lastDestination) tp.sync.frozenInv.1 tp.sync.frozenInv.2.1,
      template_tokens (dst0 := site.firstDestination) (dst1 := site.lastDestination) tp.sync.frozenInv.1 tp.sync.frozenInv.2.1,inside,upper,by omega,tail,Nat.le_refl _,
      template_prefix (dst0 := site.firstDestination) (dst1 := site.lastDestination) prefix_,template_inputs o.af parent site.firstDestination site.lastDestination b.cursor o.finish b.current.ntok⟩
  exact ⟨base,pre,⟨setup⟩,template_inputs o.af parent site.firstDestination site.lastDestination b.cursor o.finish b.current.ntok⟩

#print axioms number_frozen_setup
#print axioms template_frozen_setup
end S4Shape.V2.ScanJoint.Sites
