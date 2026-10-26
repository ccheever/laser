import S4Shape.Callee.SourceDescriptorInstances

-- @ref LLP 0002.003#118-s4-the-route — unchanged-body region transport needs only the surrounding program's existing interface.
namespace S4Shape.Callee.Round3
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Round2
variable {q : Program}
theorem punct_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_951 PunctPre := by
  intro i name member b descriptor
  have impossible := bufferUses_sound punct_buffers member
  cases impossible

theorem number_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_938 NumberPre := by
  intro i
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_regions interface number_buffers source

theorem template_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_947 TemplatePre := by
  intro i
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,rest⟩ := i.pre
  exact source_tokens_used_regions interface template_buffers source tokens

theorem trimmed_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_950 TrimmedPre := by
  intro i
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_regions interface trimmed_buffers source

theorem declaration_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_948 DeclarationPre := by
  intro i
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_regions interface declaration_buffers source

theorem vendor_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_949 VendorPre := by
  intro i
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_regions interface vendor_buffers source

theorem scan_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_934 ScanPre := by
  intro i
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := i.pre
  exact source_tokens_used_regions interface scan_buffers ready.1 ready.2.1

theorem root_regions (interface : SameInterface q) : OrdinaryRegions q LaserFragment.fn_935 RootPre := by
  intro i name member b descriptor
  obtain ⟨_,m,contract,entry⟩ := i.pre
  have canonical := RootSplit.Init.entry_config entry
  have names := bufferUses_sound root_buffers member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl
  all_goals rw [canonical] at descriptor
  all_goals cases descriptor
  all_goals exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)

end S4Shape.Callee.Round3
