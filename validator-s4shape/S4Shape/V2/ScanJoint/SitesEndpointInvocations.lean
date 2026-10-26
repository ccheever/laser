import S4Shape.V2.ScanJoint.SitesEndpointExecution

-- @ref LLP 0002.003#118-s4-the-route — expose closed vendor and ident execution relations at their original joint checkpoints, preserving exact paths, bounds, and continuations.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Identifier
open ScanProgress (BodyPoint LoadedPoint Sync)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

def VendorExecution : Prop :=
  ∀ (o : ScanProgress.Origin) current cursor byte bad c d restF restV,
    Sync o c d current cursor → Inputs c (carry byte cursor o.finish bad) →
    Inputs d (carry byte cursor o.finish bad) →
    Inputs c [("$callArgument38",u64 cursor),("$callArgument39",u64 o.finish)] →
    c.todo = .stmt (vendorCall false) :: restF → d.todo = .stmt (vendorCall true) :: restV →
    ∃ f v, PairedPath o c d f v ∧ VendorReturned o current cursor byte bad restF restV f v

def IdentExecution : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
      c d restF restV,
    ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true →
    p.vendor ≤ b.cursor →
    Sync o c d b.current b.cursor →
    Inputs c (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs d (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)) →
    Inputs c [("$callArgument69",u64 b.cursor),("$callArgument70",u64 o.finish)] →
    c.todo = .stmt (identCall false) :: restF → d.todo = .stmt (identCall true) :: restV →
    ∃ f v, PairedPath o c d f v ∧
      IdentReturned o b.current b.cursor (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
        (b.cursor-b.current.base+1) restF restV f v

theorem vendor_execution : VendorExecution := by
  intro o current cursor byte bad c d restF restV sync carryF carryV args todoF todoV
  obtain ⟨f,v,path,result,after_,resultF,resultV,guarantee,todoT,todoU,readsF,readsV⟩ :=
    endpoint_execution .vendor sync args todoF todoV
  exact ⟨f,v,path,result,after_,carry_after_endpoint .vendor carryF readsF,
    carry_after_endpoint .vendor carryV readsV,resultF,resultV,guarantee.1,guarantee.2.1,
    todoT,todoU⟩

theorem ident_execution : IdentExecution := by
  intro o b r p c d restF restV selected noVendor sync carryF carryV args todoF todoV
  obtain ⟨f,v,path,result,after_,resultF,resultV,guarantee,todoT,todoU,readsF,readsV⟩ :=
    endpoint_execution .ident sync args todoF todoV
  have inside : b.cursor < o.af.n+64 := by have := b.inside; have := sync.finish_bound; omega
  have regionInside := Hoare.CoreRules.region_offset_contains (Scan.sourceRegion o.af)
    (Scan.source_nowrap o.ready.1) b.cursor inside
  have cByte := sync.frozenImmutable (Scan.sourceRegion o.af) (Scan.sourceRegion_member o.af) rfl _ regionInside
  have bByte := b.sync.frozenImmutable (Scan.sourceRegion o.af) (Scan.sourceRegion_member o.af) rfl _ regionInside
  have sameByte : c.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) := cByte.trans bByte.symm
  have letterOrUnderscore : letterByte (byteAt o.af b.frozen.state.mem b.cursor) = true ∨
      byteAt o.af b.frozen.state.mem b.cursor = 95 := by
    simpa [ScanSplit.IdentPunct.identifierFlag,byteAt,show ¬p.vendor > b.cursor from by omega,Bool.or_eq_true_iff] using selected
  have wordBefore : wordByte (byteAt o.af b.frozen.state.mem b.cursor) = true := by
    rcases letterOrUnderscore with letter | underscore
    · simp [wordByte,letter]
    · simp [wordByte,underscore]
  have word : wordByte (byteAt o.af c.state.mem b.cursor) = true := by
    have equal : byteAt o.af c.state.mem b.cursor = byteAt o.af b.frozen.state.mem b.cursor := congrArg BitVec.toNat sameByte
    rw [equal]
    exact wordBefore
  exact ⟨f,v,path,result,after_,carry_after_endpoint .ident carryF readsF,
    carry_after_endpoint .ident carryV readsV,resultF,resultV,guarantee.2.2 b.inside word,
    guarantee.2.1,todoT,todoU⟩


#print axioms vendor_execution
#print axioms ident_execution
end S4Shape.V2.ScanJoint.Sites
