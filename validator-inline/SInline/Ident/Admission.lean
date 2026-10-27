import SInline.Ident.Equivalence
import S4Shape.Callee.PrepEntry

/-!
[inferred] The original caller's live cells, initialized source view and
inherited canonical pool establish the identifier entry obligations. No
completed source or target helper execution is an admission premise.
-- @ref LLP 0002.003#118-s4-the-route — derive the scalar helper's actual preparation and old range context from caller facts.
-/
namespace SInline.Ident.Admission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem lookup : S4Shape.V2.shapeProgram.function "ident_end" = .ok S4Shape.V2.shapeIdent := by
  unfold Program.function
  rw [S4Shape.V2.functions_exact]
  rfl

 theorem prepare (a : EntryInput) (c : Config) (start limit : Nat)
    (live : LiveFrame S4Shape.V2.shapeScan c)
    (source : SourceView S4Shape.V2.shapeProgram a c)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (first : c.frame.read c.state "i@1393" = .ok (u64 start))
    (last : c.frame.read c.state "end@1289" = .ok (u64 limit)) :
    prepareCall S4Shape.V2.shapeProgram c ["$callResult71"] "ident_end" Sites.ident00.arguments =
      .ok {rangeIdentCallee a c "$callResult71" start limit with todo := [.stmt S4Shape.V2.shapeIdent.body]} := by
  have declared : S4Shape.V2.shapeScan.locals.find? (·.name == "$callResult71") =
      some ⟨"$callResult71",.int .w64 .unsigned .size,"$callResult71"⟩ := rfl
  obtain ⟨destination,found,type⟩ := binding_of_decl live.shape declared
  obtain ⟨firstBinding,firstFound⟩ := S4Shape.Callee.read_binding first
  obtain ⟨lastBinding,lastFound⟩ := S4Shape.Callee.read_binding last
  have rank : 1 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := by
    intro caller member
    have upper := live.callers caller member
    change 3 < callRank caller.frame.function at upper
    omega
  exact rangeIdent_prepare lookup source.2.1 names rank ranks
    (fun b member => (live.bounds b member).1) "i@1393" "end@1289" "$callResult71"
    firstBinding lastBinding destination firstFound first lastFound last found (by rw [type])

 theorem context (a : EntryInput) (c : Config) (start limit : Nat)
    (live : LiveFrame S4Shape.V2.shapeScan c)
    (source : SourceView S4Shape.V2.shapeProgram a c)
    (pools : S4Shape.Callee.PoolsReady S4Shape.V2.shapeProgram a c)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (prepared : prepareCall S4Shape.V2.shapeProgram c ["$callResult71"] "ident_end" Sites.ident00.arguments =
      .ok {rangeIdentCallee a c "$callResult71" start limit with todo := [.stmt S4Shape.V2.shapeIdent.body]}) :
    S4Shape.V2.IdentProof.RangeContext a (rangeIdentCallee a c "$callResult71" start limit) := by
  let base := rangeIdentCallee a c "$callResult71" start limit
  let caller := {c with todo := .stmt Sites.ident00.statement::c.todo}
  let setup : CallSetup S4Shape.V2.shapeProgram S4Shape.V2.shapeIdent caller base :=
    ⟨["$callResult71"],"ident_end",Sites.ident00.arguments,Sites.ident00.site,c.todo,rfl,rfl,prepared⟩
  have rank : 1 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := by
    intro caller member
    have upper := live.callers caller member
    change 3 < callRank caller.frame.function at upper
    omega
  have ready : FrameReady S4Shape.V2.shapeIdent base := rangeIdent_ready live.fresh rank ranks
  have sourceView : S4Shape.V2.IdentProof.VSource a base := ⟨source.1,rfl,source.2.2⟩
  have poolView : S4Shape.V2.PoolsReady a base := setup.pools pools
  have filtered : ((c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup :=
    (distinct_nodup names).sublist (List.filter_sublist.map (fun b : Buffer => b.name))
  have absent : "b" ∉ (c.frame.buffers.filter (·.role == .constant)).map (·.name) := by
    intro member
    obtain ⟨b,member,equal⟩ := List.mem_map.mp member
    exact source_pool_names source.2.1 names b member equal
  have unique : distinct (base.frame.buffers.map (·.name)) = true := by
    apply nodup_distinct
    exact List.nodup_cons.mpr ⟨absent,filtered⟩
  refine ⟨sourceView,poolView,ready.2.2.1,ready.2.2.2.1,?_,unique⟩
  refine ⟨fun b member => (ready.2.2.2.2.1 b member).1,ready.2.2.2.2.2.2.2.2.1,by change 0 < 1; decide,?_⟩
  intro saved member
  have bound := ready.2.2.2.2.2.2.2.2.2 saved member
  change 1 < callRank saved.frame.function at bound
  omega

#print axioms prepare
#print axioms context
end SInline.Ident.Admission
