import S4Shape.Callee.SourceCoverage
import S4Shape.Callee.SourceDescriptorInstances

-- @ref LLP 0002.003#118-s4-the-route — discharge the source provenance and local-return bounds at the existing helper preconditions.
namespace S4Shape.Callee.Round3
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program}

theorem punct_authority (i : Invocation q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre) : UsedAuthority i := by
  intro name member b descriptor
  cases bufferUses_sound Round2.punct_buffers member

theorem punct_bound (i : Invocation q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre) :
    LocalPrefixBound (fun _ _ _ => False) [] i :=
  localPrefixBound_of_oldActivation (fun _ _ _ => False) [] i (punct_oldActivation i.entries.frozenReady)

theorem punct_bounded_source (i : Invocation q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre) :
    BoundedOrdinarySource LaserFragment.fn_951 i.af i.frozen ((fun _ _ _ => False) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.punct_syntax punct_continuation.1 punct_continuation.2
    (punct_oldActivation i.entries.frozenReady) (punct_descriptors i) (punct_authority i)

theorem punct_source : OrdinarySources q LaserFragment.fn_951 PunctPre (fun _ _ _ => False) [] :=
  fun i => ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i punct_frozen
    (punct_bound i) (punct_bounded_source i)

theorem number_authority (i : Invocation q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre) : UsedAuthority i := by
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact usedAuthority_of_context source.1

theorem number_bound (i : Invocation q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre) :
    LocalPrefixBound (fun _ _ _ => False) [] i :=
  localPrefixBound_of_oldActivation (fun _ _ _ => False) [] i (number_oldActivation i.entries.frozenReady)

theorem number_bounded_source (i : Invocation q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre) :
    BoundedOrdinarySource LaserFragment.fn_938 i.af i.frozen ((fun _ _ _ => False) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.number_syntax number_continuation.1 number_continuation.2
    (number_oldActivation i.entries.frozenReady) (number_descriptors i) (number_authority i)

theorem number_source : OrdinarySources q LaserFragment.fn_938 NumberPre (fun _ _ _ => False) [] :=
  fun i => ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i number_frozen
    (number_bound i) (number_bounded_source i)

theorem template_authority (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre) : UsedAuthority i := by
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,rest⟩ := i.pre
  exact usedAuthority_of_context source.1

theorem template_bound (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre) :
    LocalPrefixBound templateWrites [] i :=
  localPrefixBound_of_oldActivation templateWrites [] i (template_oldActivation i.entries.frozenReady)

theorem template_bounded_source (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre) :
    BoundedOrdinarySource LaserFragment.fn_947 i.af i.frozen (templateWrites i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.template_syntax template_continuation.1 template_continuation.2
    (template_oldActivation i.entries.frozenReady) (template_descriptors i) (template_authority i)

theorem template_source : OrdinarySources q LaserFragment.fn_947 TemplatePre templateWrites [] :=
  fun i => ordinarySource_of_bound_coverage templateWrites [] i template_frozen
    (template_bound i) (template_bounded_source i)

theorem trimmed_authority (i : Invocation q LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre) : UsedAuthority i := by
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact usedAuthority_of_context source.1

theorem trimmed_bound (i : Invocation q LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre) :
    LocalPrefixBound (fun _ _ _ => False) [] i :=
  localPrefixBound_of_oldActivation (fun _ _ _ => False) [] i (trimmed_oldActivation i.entries.frozenReady)

theorem trimmed_bounded_source (i : Invocation q LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre) :
    BoundedOrdinarySource LaserFragment.fn_950 i.af i.frozen ((fun _ _ _ => False) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.trimmed_syntax trimmed_continuation.1 trimmed_continuation.2
    (trimmed_oldActivation i.entries.frozenReady) (trimmed_descriptors i) (trimmed_authority i)

theorem trimmed_source : OrdinarySources q LaserFragment.fn_950 TrimmedPre (fun _ _ _ => False) [] :=
  fun i => ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i trimmed_frozen
    (trimmed_bound i) (trimmed_bounded_source i)

theorem declaration_authority (i : Invocation q LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre) : UsedAuthority i := by
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact usedAuthority_of_context source.1

theorem declaration_bound (i : Invocation q LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre) :
    LocalPrefixBound (fun _ _ _ => False) [] i :=
  localPrefixBound_of_oldActivation (fun _ _ _ => False) [] i (declaration_oldActivation i.entries.frozenReady)

theorem declaration_bounded_source (i : Invocation q LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre) :
    BoundedOrdinarySource LaserFragment.fn_948 i.af i.frozen ((fun _ _ _ => False) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.declaration_syntax declaration_continuation.1 declaration_continuation.2
    (declaration_oldActivation i.entries.frozenReady) (declaration_descriptors i) (declaration_authority i)

theorem declaration_source : OrdinarySources q LaserFragment.fn_948 DeclarationPre (fun _ _ _ => False) [] :=
  fun i => ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i declaration_frozen
    (declaration_bound i) (declaration_bounded_source i)

theorem vendor_authority (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre) : UsedAuthority i := by
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact usedAuthority_of_context source.1

theorem vendor_bound (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre) :
    LocalPrefixBound (fun _ _ _ => False) [] i :=
  localPrefixBound_of_oldActivation (fun _ _ _ => False) [] i (vendor_oldActivation i.entries.frozenReady)

theorem vendor_bounded_source (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre) :
    BoundedOrdinarySource LaserFragment.fn_949 i.af i.frozen ((fun _ _ _ => False) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.vendor_syntax vendor_continuation.1 vendor_continuation.2
    (vendor_oldActivation i.entries.frozenReady) (vendor_descriptors i) (vendor_authority i)

theorem vendor_source : OrdinarySources q LaserFragment.fn_949 VendorPre (fun _ _ _ => False) [] :=
  fun i => ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i vendor_frozen
    (vendor_bound i) (vendor_bounded_source i)

theorem scan_authority (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre) : UsedAuthority i := by
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := i.pre
  exact usedAuthority_of_context ready.1.1

theorem scan_bound (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre) :
    LocalPrefixBound scanWritesFor scanMutable i :=
  localPrefixBound_of_oldActivation scanWritesFor scanMutable i (scan_oldActivation i.entries.frozenReady)

theorem scan_bounded_source (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre) :
    BoundedOrdinarySource LaserFragment.fn_934 i.af i.frozen (scanWritesFor i.af i.frozen) scanMutable :=
  boundedOrdinarySource_of_syntax i Round2.scan_syntax scan_continuation.1 scan_continuation.2
    (scan_oldActivation i.entries.frozenReady) (scan_descriptors i) (scan_authority i)

theorem scan_source : OrdinarySources q LaserFragment.fn_934 ScanPre scanWritesFor scanMutable :=
  fun i => ordinarySource_of_bound_coverage scanWritesFor scanMutable i scan_frozen
    (scan_bound i) (scan_bounded_source i)

theorem root_authority (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre) : UsedAuthority i := by
  obtain ⟨_,m,contract,entry⟩ := i.pre
  apply usedAuthority_of_context
  rw [RootSplit.Init.entry_config entry]
  exact RootSplit.Init.context contract

theorem root_bound (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre) :
    LocalPrefixBound (fun a _ => rootWrites a) [] i :=
  localPrefixBound_of_oldActivation (fun a _ => rootWrites a) [] i (root_oldActivation i.entries.frozenReady)

theorem root_bounded_source (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre) :
    BoundedOrdinarySource LaserFragment.fn_935 i.af i.frozen ((fun a _ => rootWrites a) i.af i.frozen) [] :=
  boundedOrdinarySource_of_syntax i Round2.root_syntax root_continuation.1 root_continuation.2
    (root_oldActivation i.entries.frozenReady) (root_descriptors i) (root_authority i)

#print axioms vendor_source
#print axioms scan_source
#print axioms root_bounded_source
end S4Shape.Callee.Round3
