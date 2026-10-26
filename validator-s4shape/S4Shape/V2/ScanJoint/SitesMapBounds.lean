import S4Shape.V2.ScanJoint.SitesEndpointMaps

-- @ref LLP 0002.003#118-s4-the-route — state a checked cardinality requirement of suspended private-cell maps instead of silently assuming that unequal caller frames admit one.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

theorem CallerMap.card_bound (map : CallerMap c d) (distinct : CellDistinct c.frame) :
    c.frame.bindings.length ≤ d.state.nextCell := by
  let targets := c.frame.bindings.map (fun b => map.rename b.cell)
  have nodup : targets.Nodup := by
    apply List.pairwise_map.mpr
    have cells := List.pairwise_map.mp distinct
    apply cells.imp_of_mem
    intro b e memberB memberE different equal
    exact different (map.injective b.cell e.cell (map.current b memberB) (map.current e memberE) equal)
  have subset : targets ⊆ List.range d.state.nextCell := by
    intro target member
    obtain ⟨b,inBindings,same⟩ := List.mem_map.mp member
    subst target
    exact List.mem_range.mpr (map.bounds b.cell (map.current b inBindings)).2
  simpa only [targets,List.length_map,List.length_range] using nodup.length_le_of_subset subset

theorem no_callerMap_of_small_target (distinct : CellDistinct c.frame)
    (small : d.state.nextCell < c.frame.bindings.length) : ¬ Nonempty (CallerMap c d) := by
  rintro ⟨map⟩
  have bound := map.card_bound distinct
  omega

theorem scan_map_bound (live : LiveFrame LaserFragment.fn_934 c) (map : CallerMap c d) :
    LaserFragment.fn_934.locals.length ≤ d.state.nextCell := by
  have size := congrArg List.length live.shape
  simp only [List.length_map] at size
  rw [←size]
  exact map.card_bound live.distinct

theorem frozen_scan_local_count : LaserFragment.fn_934.locals.length = 455 := by decide +kernel
theorem variant_scan_local_count : shapeScan.locals.length = 88 := by decide +kernel

/-- This follows from the original EntryPair itself, independently of the
stronger pre-allocation CallerMap exposed by the endpoint adapter. -/
theorem prepared_caller_bound
    (setup : S4Shape.Callee.PreparedPair q fn vn P c d) (distinct : CellDistinct c.frame) :
    c.frame.bindings.length ≤ setup.entry.variant.state.nextCell := by
  let cells := setup.entry.entries.cells
  have owned : ∀ b ∈ c.frame.bindings, cells.owns b.cell := by
    intro b member
    apply cells.callers ⟨c.frame,setup.frozen.rest,setup.frozen.destinations⟩
    · rw [setup.frozen.callers]; simp
    · exact member
  let targets := c.frame.bindings.map (fun b => cells.rename b.cell)
  have nodup : targets.Nodup := by
    apply List.pairwise_map.mpr
    have source := List.pairwise_map.mp distinct
    apply source.imp_of_mem
    intro b e memberB memberE different equal
    exact different (cells.injective b.cell e.cell (owned b memberB) (owned e memberE) equal)
  have subset : targets ⊆ List.range setup.entry.variant.state.nextCell := by
    intro target member
    obtain ⟨b,inBindings,same⟩ := List.mem_map.mp member
    subst target
    exact List.mem_range.mpr (cells.bounds b.cell (owned b inBindings)).2
  simpa only [targets,List.length_map,List.length_range] using nodup.length_le_of_subset subset

theorem prepared_ident_requires_cells
    (live : LiveFrame LaserFragment.fn_934 c)
    (setup : S4Shape.Callee.PreparedPair shapeProgram LaserFragment.fn_945 shapeIdent IdentPre c d)
    (name : setup.variant.name = "ident_end") : 450 ≤ d.state.nextCell := by
  have required := prepared_caller_bound setup live.distinct
  have count := congrArg List.length live.shape
  simp only [List.length_map,frozen_scan_local_count] at count
  obtain ⟨_,_,_,actual,lookup,counter,_,_,_,_⟩ :=
    Validator.Lower.FragmentV1.Simulation.Frames.prepareCall_preserves shapeProgram
      {d with todo := setup.variant.rest} {setup.entry.variant with todo := [.stmt shapeIdent.body]}
      setup.variant.destinations setup.variant.name setup.variant.arguments setup.variant.prepared
  rw [name,show shapeProgram.function "ident_end" = .ok shapeIdent from rfl] at lookup
  cases lookup
  change setup.entry.variant.state.nextCell = d.state.nextCell + 5 at counter
  omega

#print axioms CallerMap.card_bound
#print axioms scan_map_bound
#print axioms prepared_ident_requires_cells
end S4Shape.V2.ScanJoint.Sites
