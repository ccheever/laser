import S4Shape.Callee.RegionInstances
import S4Shape.Callee.MemoryFromFrozen

-- @ref LLP 0002.003#118-s4-the-route — used descriptors are public under the original eight entry predicates.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {i : Invocation q fn fn P}

theorem source_used_descriptors (uses : bufferUses fn ["b"] = true)
    (source : Source i.af i.frozen) : UsedDescriptors i := by
  intro name member b descriptor
  have named : name = "b" := List.mem_singleton.mp (bufferUses_sound uses member)
  subst name
  rw [source.2] at descriptor
  cases descriptor
  constructor <;> simp

theorem source_tokens_used_descriptors (uses : bufferUses fn ["b","toks"] = true)
    (source : Source i.af i.frozen) (tokens : Tokens i.af i.frozen) : UsedDescriptors i := by
  intro name member b descriptor
  have names : name = "b" ∨ name = "toks" := by
    simpa only [List.mem_cons,List.not_mem_nil,or_false] using bufferUses_sound uses member
  rcases names with rfl | rfl
  · rw [source.2] at descriptor
    cases descriptor
    constructor <;> simp
  · rw [tokens.2] at descriptor
    cases descriptor
    constructor <;> simp

namespace Round2
theorem punct_descriptors (i : Invocation Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre) :
    UsedDescriptors i := by
  intro name member b descriptor
  cases bufferUses_sound punct_buffers member

theorem number_descriptors (i : Invocation Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre) :
    UsedDescriptors i := by
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_descriptors number_buffers source

theorem template_descriptors (i : Invocation Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre) :
    UsedDescriptors i := by
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,rest⟩ := i.pre
  exact source_tokens_used_descriptors template_buffers source tokens

theorem trimmed_descriptors (i : Invocation Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre) :
    UsedDescriptors i := by
  obtain ⟨begin,finish,entry,source,rest⟩ := i.pre
  exact source_used_descriptors trimmed_buffers source

theorem declaration_descriptors (i : Invocation Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre) :
    UsedDescriptors i := by
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_descriptors declaration_buffers source

theorem vendor_descriptors (i : Invocation Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre) :
    UsedDescriptors i := by
  obtain ⟨start,limit,entry,source,rest⟩ := i.pre
  exact source_used_descriptors vendor_buffers source

theorem scan_descriptors (i : Invocation Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre) :
    UsedDescriptors i := by
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := i.pre
  exact source_tokens_used_descriptors scan_buffers ready.1 ready.2.1

theorem root_descriptors (i : Invocation Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre) :
    UsedDescriptors i := by
  intro name member b descriptor
  obtain ⟨_,m,contract,entry⟩ := i.pre
  have canonical := RootSplit.Init.entry_config entry
  have names := bufferUses_sound root_buffers member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl
  all_goals rw [canonical] at descriptor
  all_goals cases descriptor
  all_goals dsimp only [lexerS3,withFrameBytes,LaserFragment.program]
  all_goals decide +kernel
end Round2

#print axioms Round2.scan_descriptors
#print axioms Round2.root_descriptors
end S4Shape.Callee
