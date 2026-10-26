import S4Shape.Callee.Family
import S4Shape.Callee.Frozen
import S4Shape.Callee.At
import S4Shape.V2.Ident
import Validator.Showcase.LexerLeaf.Scanners.IdentInvoke

-- @ref LLP 0002.003#118-s4-the-route — expose vendor_end's nested changed ident call and reuse its frozen admission facts.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners

def vendorRow : Row :=
  ⟨LaserFragment.fn_949,LaserFragment.fn_949,VendorPre,(fun _ _ _ => False),[]⟩

def atRow : Row :=
  ⟨LaserFragment.fn_944,LaserFragment.fn_944,AtPre,(fun _ _ _ => False),[]⟩

def identRow (ident : Function) : Row :=
  ⟨LaserFragment.fn_945,ident,IdentPre,(fun _ _ _ => False),[]⟩

def vendorCallees (ident : Function) : Bool → Row
  | false => atRow
  | true => identRow ident

theorem vendor_ident_pre (source : Source a c) (live : Live c)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function)
    (start prefixLen limit : Nat) (gap : start+prefixLen < limit) (upper : limit ≤ a.n)
    (dst : Name) : IdentPre a (identCallee a c dst (start+prefixLen) limit) := by
  exact ⟨start+prefixLen,limit,⟨rfl,ident_ready live.fresh rank ranks⟩,
    ident_source source,Nat.le_of_lt gap,upper,ident_inputs a c dst (start+prefixLen) limit⟩

/-- Exact assembly over two residual sub-rows: unchanged local body replay and
the prepared/admitted call sites. The only semantic callee hypothesis is ident;
the at row is closed for every shared-interface program. -/
theorem vendor_refines_of_rows (q : Program) (interface : SameInterface q)
    (atLookup : q.function "at" = .ok LaserFragment.fn_944) (ident : Function)
    (refines : IdentRefines q ident) (R : vendorRow.Related q)
    (body : BodyRows q vendorRow.frozen vendorRow.variant vendorRow.pre vendorRow.writes vendorRow.mutable R)
    (sites : CallSites q vendorRow R Bool (vendorCallees ident) (fun _ => True)) : VendorRefines q := by
  apply refines_of_bodyRows_callSites q vendorRow R vendor_frozen body Bool
    (vendorCallees ident) (fun _ => True) sites
  intro key _
  cases key
  · exact at_refines interface atLookup
  · exact refines

theorem vendor_refines_v2_of_rows (ident : V2.IdentRefines)
    (R : vendorRow.Related V2.shapeProgram)
    (body : BodyRows V2.shapeProgram vendorRow.frozen vendorRow.variant vendorRow.pre
      vendorRow.writes vendorRow.mutable R)
    (sites : CallSites V2.shapeProgram vendorRow R Bool (vendorCallees V2.shapeIdent) (fun _ => True)) :
    VendorRefines V2.shapeProgram :=
  vendor_refines_of_rows V2.shapeProgram ⟨V2.layouts_eq,V2.constants_eq,V2.entry_eq⟩
    V2.IdentProof.at_lookup V2.shapeIdent ident R body sites

/-- Concrete replacement for a vendor ident call cut once its prepared pair
and resumed-caller alignment are supplied. No ident execution premise remains. -/
theorem vendor_ident_cut_v2 (ident : V2.IdentRefines)
    (setup : PreparedPair V2.shapeProgram LaserFragment.fn_945 V2.shapeIdent IdentPre c d)
    (path : Steps lexerS3 budget c final)
    (resume : ResumeAligned setup (fun _ _ _ => False) [] R budget) :
    Nonempty (Cut lexerS3 V2.shapeProgram setup.entry.av R c d final budget) :=
  call_cut_of_refines (fun _ _ _ => False) [] ident setup path resume

#print axioms vendor_ident_pre
#print axioms vendor_refines_v2_of_rows
#print axioms vendor_ident_cut_v2
end S4Shape.Callee
