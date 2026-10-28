import SInline.ScanBody
import S4Shape.V2.Scan.Resources

-- @ref LLP 0002.003#118-s4-the-route — recover actual source-buffer authority and initialized loads from the reused scanner Sync.
namespace SInline.ScanResources
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem source_lengths (b : ScanBody.Point o entry) (name : Name) :
    Sound (Scan.sourceLengths o.av name) (eval b.actual.frame b.actual.state (.len name)) := by
   have prior := b.logical.sync.source_lengths name
   rw [b.projected] at prior
   exact prior

 theorem source_buffer (b : ScanBody.Point o entry) :
    b.actual.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
   have prior := b.logical.sync.variant_source
   rw [b.projected] at prior
   exact prior

 theorem source_initialized (b : ScanBody.Point o entry) (i : Nat) (bound : i < o.av.n+64) :
    b.actual.state.initialized (o.av.source+BitVec.ofNat 64 i) = true := by
   have prior := b.logical.sync.source_initialized i bound
   rw [b.projected] at prior
   exact prior

 theorem source_fetch (b : ScanBody.Point o entry) :
    FetchSound inlineProgram o.av b.actual.frame b.actual.state.mem b.actual.state.initialized
      (byteFetch "b" o.av.source (o.av.n+64) b.actual.state.mem) := by
   have memberOld : Scan.sourceRegion o.av ∈ entryRegions S4Shape.V2.shapeProgram o.av := by
     unfold entryRegions
     rw [S4Shape.V2.entry_eq]
     exact List.mem_append_left _ List.mem_cons_self
   have member : Scan.sourceRegion o.av ∈ entryRegions inlineProgram o.av := by
     rw [RootPath.regions]
     exact memberOld
   have nowrap := (b.logical.sync.contract.2.2.2.2.2.2.1 _ memberOld).1
   have layout : inlineProgram.layout "u8" = .ok sourceLayout := rfl
   exact byteFetch_sound inlineProgram o.av b.actual.frame b.actual.state.mem b.actual.state.initialized
     "b" (Scan.sourceRegion o.av) (source_buffer b) layout member nowrap (source_initialized b)

 theorem byte_eq (b : ScanBody.Point o entry) (i : Nat) (bound : i < o.af.n+64) :
    byteAt o.af b.logical.frozen.state.mem i = byteAt o.av b.actual.state.mem i := by
   have prior := b.logical.sync.byte_eq i bound
   rw [b.projected] at prior
   exact prior

 theorem contract (b : ScanBody.Point o entry) : InputContract inlineProgram o.av b.actual.state.mem := by
   rw [Ident.Primitive.interface.contract,←S4Shape.V2.input_contract_eq]
   have prior := b.logical.sync.contract
   rw [b.projected] at prior
   exact prior

 theorem names (b : ScanBody.Point o entry) :
    distinct (b.actual.frame.buffers.map (·.name)) = true := by
   have projected : b.logical.variant.frame.buffers = b.actual.frame.buffers := by rw [b.projected]; rfl
   rw [←projected,b.logical.sync.variantFrame]
   exact o.entries.variantBufferDistinct

 theorem source_view (b : ScanBody.Point o entry) : Ident.Primitive.VSource o.av b.actual :=
   ⟨contract b,source_buffer b,source_initialized b⟩

#print axioms source_fetch
end SInline.ScanResources
