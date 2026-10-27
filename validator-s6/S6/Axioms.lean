import S6.IdentRefinement
import S6.EmitRefinement
import S6.SurfaceTraps
import S6.SurfaceTests
import S6.Preparation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit S6 pilot headline axiom audit.
#print axioms S6.Pilot.ident_end_refines_surface
#print axioms S6.Pilot.emit_refines_surface
#print axioms S6.Surface.eager_predicate_simulation
#print axioms S6.Surface.short_circuit_preparation
#print axioms S6.Surface.structured_while_prefix
#print axioms S6.Pilot.record_store_scalarization
#print axioms S6.Surface.scalar_option_guard_trap
#print axioms S6.Surface.size_add_guard_trap
#print axioms S6.Surface.u32_shift8_guard_trap
#print axioms S6.Surface.memory_guard_trap
#print axioms S6.Surface.index_guard_trap
#print axioms S6.Pilot.ident_end_roundTrip
#print axioms S6.Pilot.emit_roundTrip
#print axioms S6.Pilot.tokenDecl_roundTrip
#print axioms S6.Pilot.stateDecl_roundTrip
