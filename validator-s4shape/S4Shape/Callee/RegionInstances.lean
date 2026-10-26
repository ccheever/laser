import S4Shape.Callee.OrdinaryRows
import S4Shape.Callee.PublicRegions
import Validator.Showcase.LexerCore.RootInit.Entry

-- @ref LLP 0002.003#118-s4-the-route — close event-region transport for exactly the descriptors used by the eight bodies.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {i : Invocation q fn fn P}

theorem source_used_regions (interface : SameInterface q)
    (uses : bufferUses fn ["b"] = true) (source : Source i.af i.frozen) : UsedRegions i := by
  intro name member b descriptor
  have named : name = "b" := List.mem_singleton.mp (bufferUses_sound uses member)
  subst name
  rw [source.2] at descriptor
  cases descriptor
  exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)

theorem source_tokens_used_regions (interface : SameInterface q)
    (uses : bufferUses fn ["b","toks"] = true)
    (source : Source i.af i.frozen) (tokens : Tokens i.af i.frozen) : UsedRegions i := by
  intro name member b descriptor
  have names : name = "b" ∨ name = "toks" := by
    simpa only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] using bufferUses_sound uses member
  rcases names with rfl | rfl
  · rw [source.2] at descriptor
    cases descriptor
    exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)
  · rw [tokens.2] at descriptor
    cases descriptor
    exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)

namespace Round2
theorem punct_regions : OrdinaryRegions Lite.program LaserFragment.fn_951 PunctPre := by
  intro i name member b descriptor
  have impossible := bufferUses_sound punct_buffers member
  cases impossible

theorem number_regions : OrdinaryRegions Lite.program LaserFragment.fn_938 NumberPre := by
  intro i
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_regions Lite.interface number_buffers source

theorem template_regions : OrdinaryRegions Lite.program LaserFragment.fn_947 TemplatePre := by
  intro i
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,rest⟩ := i.pre
  exact source_tokens_used_regions Lite.interface template_buffers source tokens

theorem trimmed_regions : OrdinaryRegions Lite.program LaserFragment.fn_950 TrimmedPre := by
  intro i
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_regions Lite.interface trimmed_buffers source

theorem declaration_regions : OrdinaryRegions Lite.program LaserFragment.fn_948 DeclarationPre := by
  intro i
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_regions Lite.interface declaration_buffers source

theorem vendor_regions : OrdinaryRegions Lite.program LaserFragment.fn_949 VendorPre := by
  intro i
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_regions Lite.interface vendor_buffers source

theorem scan_regions : OrdinaryRegions Lite.program LaserFragment.fn_934 ScanPre := by
  intro i
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := i.pre
  exact source_tokens_used_regions Lite.interface scan_buffers ready.1 ready.2.1

theorem root_regions : OrdinaryRegions Lite.program LaserFragment.fn_935 RootPre := by
  intro i name member b descriptor
  obtain ⟨_,m,contract,entry⟩ := i.pre
  have canonical := RootSplit.Init.entry_config entry
  have names := bufferUses_sound root_buffers member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl
  all_goals rw [canonical] at descriptor
  all_goals cases descriptor
  all_goals exact publicRegionFor_nonconstant Lite.interface (by intro impossible; cases impossible)
end Round2

#print axioms Round2.number_regions
#print axioms Round2.scan_regions
#print axioms Round2.root_regions
end S4Shape.Callee
