import S4Shape.V2.ScanJoint.SitesEndpointResume

-- @ref LLP 0002.003#118-s4-the-route — reduce vendor and ident caller obligations to actual entry admission; all return checks, lexical bounds and resumed scan relations are proved here.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Identifier
open ScanProgress (BodyPoint LoadedPoint Sync)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

def VendorAdmissions : Prop :=
  ∀ (o : ScanProgress.Origin) current cursor byte bad c d restF restV,
    Sync o c d current cursor → Inputs c (carry byte cursor o.finish bad) →
    Inputs d (carry byte cursor o.finish bad) →
    Inputs c [("$callArgument38",u64 cursor),("$callArgument39",u64 o.finish)] →
    c.todo = .stmt (vendorCall false) :: restF → d.todo = .stmt (vendorCall true) :: restV →
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_949 LaserFragment.fn_949 VendorPre c d,
      setup.entry.af = o.af ∧ setup.entry.av = o.av

def IdentAdmissions : Prop :=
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
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_945 shapeIdent IdentPre c d,
      setup.entry.af = o.af ∧ setup.entry.av = o.av

theorem carry_after_endpoint (h : EndpointHelper) (known : Inputs c (carry byte cursor finish bad))
    (reads : ∀ name, name ≠ (Scan.endpointSite h).destination → t.frame.read t.state name = c.frame.read c.state name) :
    Inputs t (carry byte cursor finish bad) := by
  intro nv member
  have different : nv.1 ≠ (Scan.endpointSite h).destination := by
    simp only [carry,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> cases h <;> simp [Scan.endpointSite]
  exact (reads nv.1 different).trans (known nv member)

theorem vendor_calls_of_admissions (admit : VendorAdmissions) : VendorCalls := by
  intro o current cursor byte bad c d restF restV sync carryF carryV args todoF todoV
  obtain ⟨setup,inputF,inputV⟩ := admit o current cursor byte bad c d restF restV sync carryF carryV args todoF todoV
  have target := setup_at_call setup.variant todoV
  have resume := endpoint_resume .vendor sync args todoF setup inputF inputV target.1 target.2.1
  refine ⟨setup,inputF,inputV,?_⟩
  intro values t u n k segmentF segmentV exit_
  obtain ⟨f,v,returnedF,returnedV,result,after_,resultF,resultV,guarantee,todoT,todoU,readsF,readsV⟩ :=
    resume values t u n k segmentF segmentV exit_
  exact ⟨f,v,returnedF,returnedV,result,after_,carry_after_endpoint .vendor carryF readsF,
    carry_after_endpoint .vendor carryV readsV,resultF,resultV,guarantee.1,guarantee.2.1,
    todoT,todoU.trans target.2.2.2⟩

theorem ident_calls_of_admissions (admit : IdentAdmissions) : IdentCalls := by
  intro o b r p c d restF restV selected noVendor sync carryF carryV args todoF todoV
  obtain ⟨setup,inputF,inputV⟩ := admit o b r p c d restF restV selected noVendor sync carryF carryV args todoF todoV
  have target := setup_at_call setup.variant todoV
  have resume := endpoint_resume .ident sync args todoF setup inputF inputV target.1 target.2.1
  refine ⟨setup,inputF,inputV,?_⟩
  intro values t u n k segmentF segmentV exit_
  obtain ⟨f,v,returnedF,returnedV,result,after_,resultF,resultV,guarantee,todoT,todoU,readsF,readsV⟩ :=
    resume values t u n k segmentF segmentV exit_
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
  exact ⟨f,v,returnedF,returnedV,result,after_,carry_after_endpoint .ident carryF readsF,
    carry_after_endpoint .ident carryV readsV,resultF,resultV,guarantee.2.2 b.inside word,
    guarantee.2.1,todoT,todoU.trans target.2.2.2⟩

theorem scan_refines_of_admissions (vendor : VendorAdmissions) (ident : IdentAdmissions) (emit : EmitCalls) : ScanRefines :=
  scan_refines_of_three_calls (vendor_calls_of_admissions vendor) (ident_calls_of_admissions ident) emit

theorem canonical_refines_of_admissions (vendor : VendorAdmissions) (ident : IdentAdmissions) (emit : EmitCalls)
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_prepared ⟨vendor_calls_of_admissions vendor,ident_calls_of_admissions ident,emit⟩ rootProgress rootMemory

#print axioms vendor_calls_of_admissions
#print axioms ident_calls_of_admissions
#print axioms canonical_refines_of_admissions
end S4Shape.V2.ScanJoint.Sites
