import S4Shape.V2.ScanJoint.SitesEndpointEntries

-- @ref LLP 0002.003#118-s4-the-route — expose only suspended scalar-value maps at the two endpoint sites; all source resources, preparations and resumptions are constructed internally.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Identifier
open ScanProgress (BodyPoint LoadedPoint Sync)
set_option backward.isDefEq.respectTransparency false

def VendorMaps : Prop :=
  ∀ (o : ScanProgress.Origin) current cursor byte bad c d restF restV,
    Sync o c d current cursor → Inputs c (carry byte cursor o.finish bad) →
    Inputs d (carry byte cursor o.finish bad) →
    Inputs c [("$callArgument38",u64 cursor),("$callArgument39",u64 o.finish)] →
    c.todo = .stmt (vendorCall false) :: restF → d.todo = .stmt (vendorCall true) :: restV →
    Nonempty (CallerMap c d)

def IdentMaps : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
      c d restF restV,
    ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true →
    p.vendor ≤ b.cursor → Sync o c d b.current b.cursor →
    Inputs c (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs d (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs c [("$callArgument69",u64 b.cursor),("$callArgument70",u64 o.finish)] →
    c.todo = .stmt (identCall false) :: restF → d.todo = .stmt (identCall true) :: restV →
    Nonempty (CallerMap c d)

theorem vendor_admissions_of_maps (maps : VendorMaps) : VendorAdmissions := by
  intro o current cursor byte bad c d restF restV sync carryF carryV args todoF todoV
  obtain ⟨map⟩ := maps o current cursor byte bad c d restF restV sync carryF carryV args todoF todoV
  exact endpoint_prepared_of_map .vendor sync args todoF todoV map

theorem ident_admissions_of_maps (maps : IdentMaps) : IdentAdmissions := by
  intro o b r p c d restF restV selected noVendor sync carryF carryV args todoF todoV
  obtain ⟨map⟩ := maps o b r p c d restF restV selected noVendor sync carryF carryV args todoF todoV
  exact endpoint_prepared_of_map .ident sync args todoF todoV map

theorem vendor_calls_of_maps (maps : VendorMaps) : VendorCalls :=
  vendor_calls_of_admissions (vendor_admissions_of_maps maps)

theorem ident_calls_of_maps (maps : IdentMaps) : IdentCalls :=
  ident_calls_of_admissions (ident_admissions_of_maps maps)

theorem scan_refines_of_maps (vendor : VendorMaps) (ident : IdentMaps) (emit : EmitCalls) : ScanRefines :=
  scan_refines_of_admissions (vendor_admissions_of_maps vendor) (ident_admissions_of_maps ident) emit

theorem canonical_refines_of_maps (vendor : VendorMaps) (ident : IdentMaps) (emit : EmitCalls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_admissions (vendor_admissions_of_maps vendor) (ident_admissions_of_maps ident) emit rootProgress rootMemory

#print axioms vendor_calls_of_maps
#print axioms ident_calls_of_maps
#print axioms canonical_refines_of_maps
end S4Shape.V2.ScanJoint.Sites
