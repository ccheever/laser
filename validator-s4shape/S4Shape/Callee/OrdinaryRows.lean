import S4Shape.Callee.Ordinary
import S4Shape.Callee.SupportInstances

-- @ref LLP 0002.003#118-s4-the-route — expose only source coverage/confinement and public region facts beside the separate CallSites row.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}

def OrdinarySources (q : Program) (fn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ i : Invocation q fn fn P, OrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable

def OrdinaryRegions (q : Program) (fn : Function) (P : EntryInput → Config → Prop) : Prop :=
  ∀ i : Invocation q fn fn P, UsedRegions i

theorem body_rows_of_ordinary (interface : SameInterface q) (support : BodySupported fn)
    (regions : OrdinaryRegions q fn P) (source : OrdinarySources q fn P writes mutable) :
    BodyRows q fn fn P writes mutable (Sync writes mutable) :=
  sync_body_rows writes mutable support
    (fun i => internal_replay_of_source interface (regions i) (source i))

theorem unchanged_refines_of_ordinary (interface : SameInterface q) (support : BodySupported fn)
    (frozen : FrozenReturns fn P writes mutable)
    (regions : OrdinaryRegions q fn P) (source : OrdinarySources q fn P writes mutable)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : CallSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable) ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) :
    FunctionRefines q fn fn P writes mutable :=
  refines_of_bodyRows_callSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable) frozen
    (body_rows_of_ordinary interface support regions source) ι family allowed sites callees

namespace Round2
theorem punct_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_951 PunctPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_951 PunctPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface punct_supported regions source

theorem number_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_938 NumberPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_938 NumberPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface number_supported regions source

theorem template_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_947 TemplatePre)
    (source : OrdinarySources Lite.program LaserFragment.fn_947 TemplatePre templateWrites []) :
    BodyRows Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre
      templateWrites [] (Sync templateWrites []) :=
  body_rows_of_ordinary Lite.interface template_supported regions source

theorem trimmed_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_950 TrimmedPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_950 TrimmedPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface trimmed_supported regions source

theorem declaration_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_948 DeclarationPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_948 DeclarationPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface declaration_supported regions source

theorem vendor_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_949 VendorPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface vendor_supported regions source

theorem scan_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_934 ScanPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable) :
    BodyRows Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre
      scanWritesFor scanMutable (Sync scanWritesFor scanMutable) :=
  body_rows_of_ordinary Lite.interface scan_supported regions source

theorem root_body_rows (regions : OrdinaryRegions Lite.program LaserFragment.fn_935 RootPre)
    (source : OrdinarySources Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []) :
    BodyRows Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre
      (fun a _ => rootWrites a) [] (Sync (fun a _ => rootWrites a) []) :=
  body_rows_of_ordinary Lite.interface root_supported regions source
end Round2

#print axioms body_rows_of_ordinary
#print axioms unchanged_refines_of_ordinary
#print axioms Round2.scan_body_rows
#print axioms Round2.root_body_rows
end S4Shape.Callee
