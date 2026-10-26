import S4Shape.V2.RootJoint.Canonical
import S4Shape.V2.RootMemory.CallCellMap
import S4Shape.V2.Prep.RootClosed

-- @ref LLP 0002.003#118-s4-the-route — test actual compact caller storage before attempting to instantiate the root prepared-call families.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee (PreparedPair CallSetup)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Every prepared root call inherits all 375 source caller cells, even when
only a small live subset is needed after that call. -/
theorem prepared_root_caller_bound (setup : PreparedPair shapeProgram fn vn P c d)
    (live : LiveFrame LaserFragment.fn_935 c) :
    375 ≤ setup.entry.variant.state.nextCell := by
  let caller : Caller := ⟨c.frame,setup.frozen.rest,setup.frozen.destinations⟩
  have member : caller ∈ setup.entry.frozen.callers := by
    rw [setup.frozen.callers]
    exact List.mem_cons_self
  have bound := RootMemory.CallCellMap.caller_length_le setup.entry.entries caller member live.distinct
  have length : c.frame.bindings.length = 375 := by
    have eq := congrArg List.length live.shape
    simpa only [List.length_map,show LaserFragment.fn_935.locals.length = 375 from rfl] using eq
  simpa only [caller,length] using bound

/-- Preparation cannot invent additional caller storage. -/
theorem prepared_counter (setup : CallSetup p fn c base)
    (ready : FrameReady fn base) (lookup : p.function fn.name = .ok fn) :
    base.state.nextCell = c.state.nextCell + fn.locals.length := by
  obtain ⟨actual,frame,state,prepared,found,allocated,args,final⟩ := Frames.prepareCall_effect p
    {c with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have returnedName : base.frame.function = actual.name := by
    have field := congrArg (fun c : Config => c.frame.function) final
    exact field.trans ((Frames.prepareArgs_preserves c.frame _ prepared actual.params setup.arguments args).2.2.2.2.1.trans
      (Frames.allocateFrame_effect actual c.state frame state allocated).1)
  have name : actual.name = fn.name := returnedName.symm.trans ready.1
  have requested : setup.name = fn.name := (Frames.function_lookup p setup.name actual found).2.symm.trans name
  have equal : actual = fn := Except.ok.inj ((requested ▸ found).symm.trans lookup)
  subst actual
  have properties := Frames.prepareCall_preserves p {c with todo := setup.rest}
    {base with todo := [.stmt fn.body]} setup.destinations setup.name setup.arguments setup.prepared
  obtain ⟨_,_,_,actual,lookup',counter,function,_,_,_⟩ := properties
  have equal' : actual = fn := Except.ok.inj ((requested ▸ lookup').symm.trans lookup)
  subst actual
  exact counter

/-- Already the first trim admission needs at least 249 caller cells. The
126 fresh helper cells are included in this weaker necessary bound. -/
theorem trimmed_caller_bound
    (setup : PreparedPair shapeProgram LaserFragment.fn_950 LaserFragment.fn_950 S4Shape.Callee.TrimmedPre c d)
    (live : LiveFrame LaserFragment.fn_935 c) : 249 ≤ d.state.nextCell := by
  have size := prepared_root_caller_bound setup live
  have counter := prepared_counter setup.variant setup.entry.entries.variantReady
    (show shapeProgram.function LaserFragment.fn_950.name = .ok LaserFragment.fn_950 from rfl)
  change setup.entry.variant.state.nextCell = d.state.nextCell + 126 at counter
  omega

/-- The generic literal-root CallSites adapter is intentionally for V2-lite:
its scan lookup cannot be supplied for the compact V2 scan. -/
theorem no_v2_prepared_lookups : ¬ S4Shape.Callee.PreparedLookups shapeProgram := by
  intro lookups
  have same : shapeScan = LaserFragment.fn_934 := Except.ok.inj (scan_exact.symm.trans lookups.scan)
  have lengths := congrArg (fun f : Function => f.locals.length) same
  change 88 = 455 at lengths
  contradiction

#print axioms prepared_root_caller_bound
#print axioms prepared_counter
#print axioms trimmed_caller_bound
#print axioms no_v2_prepared_lookups
end S4Shape.V2.RootJoint
