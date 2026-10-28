import SInline.Emit
import Validator.Showcase.LexerLeaf.Simple.TokenStores

-- @ref LLP 0002.003#118-s4-the-route — instantiate one helper-body theorem under each actual caller's declaration and alias map.
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof

def callerStateName (site : Call) : Name := if site.caller == "scan_line" then "s@1319" else "s@5117"

def sourceFunction (site : Call) : Function :=
  if site.caller == "scan_line" then S4Shape.V2.shapeScan else S4Shape.V2.shapeRoot

def targetFunction (site : Call) : Function :=
  if site.caller == "scan_line" then inlineScan else inlineRoot

def protectedCaller (site : Call) (p : Plan) : List Name :=
  ((sourceFunction site).locals.map (·.name)).filter (· != p.name "s@989.ntok")

theorem declarations_of_types (locals targetLocals : List Local) (names : Name → Name)
    (types : ∀ decl ∈ locals, (targetLocals.find? (·.name == names decl.name)).map (·.ty) = some decl.ty) :
    ∀ n decl, locals.find? (·.name == n) = some decl →
      ∃ target, targetLocals.find? (·.name == names n) = some target ∧ target.ty = decl.ty := by
  intro n decl found
  have named : decl.name = n := beq_iff_eq.mp (@List.find?_some Local (fun d => d.name == n) decl locals found)
  have checked := types decl (List.mem_of_find?_eq_some found)
  rw [named] at checked
  cases targetFound : targetLocals.find? (·.name == names n) with
  | none => simp only [targetFound,Option.map_none] at checked; contradiction
  | some target =>
    exact ⟨target,rfl,by simpa only [targetFound,Option.map_some,Option.some.injEq] using checked⟩

theorem store_lookup_inline (a : EntryInput) (c : Config) (tokens : Tokens a c) :
    StoreLookupSound inlineProgram a c.frame (tokenLookup a) := by
  have original := token_lookup_sound tokens
  exact ⟨original.address,original.allowed,original.immutable⟩

structure EmitCertificate (site : Call) where
  expansion : Plan
  sourceStatement : site.statement = .call [] "emit" site.arguments site.site
  stateMap : ∀ s : LexState, Alpha.renameEnv expansion.name (s.values "s@989") = s.values (callerStateName site)
  ntokName : expansion.name "s@989.ntok" = callerStateName site++".ntok"
  planned : plan site = some expansion
  expanded : site.expanded = expansion.code
  sourceBody : expansion.callee.body = flatCode
  noResults : expansion.destinations = []
  buffers : expansion.buffer = id
  injective : Function.Injective expansion.name
  types : ∀ decl ∈ flatLocals,
    ((targetFunction site).locals.find? (·.name == expansion.name decl.name)).map (·.ty) = some decl.ty
  writable : ∀ n, n ∉ emitProtected → expansion.name n ∉ protectedCaller site expansion
  snapshotLength : expansion.snapshots.length = 4
  snapshotOrder : expansion.snapshots.map Prod.fst = [expansion.name "kind@937",expansion.name "begin@948",
    expansion.name "end@961",expansion.name "col@972"]
  snapshotUnique : (expansion.snapshots.map Prod.fst).Nodup
  snapshotFresh : ∀ pair ∈ expansion.snapshots, ∀ n ∈ ReadSupport.used pair.2, n ∉ expansion.snapshots.map Prod.fst
  stateSeparate : ∀ n ∈ LexState.names "s@989", expansion.name n ∉ expansion.snapshots.map Prod.fst
  protectedSeparate : ∀ pair ∈ expansion.snapshots, pair.1 ∉ protectedCaller site expansion

theorem prepared_emit_body (site : Call) (certificate : EmitCertificate site)
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (shape : c.frame.bindings.map (·.decl) = (targetFunction site).locals)
    (distinct : CellDistinct c.frame)
    (inputs : Inputs c (Alpha.renameEnv certificate.expansion.name (emitEnv kind begin finish col s)))
    (tokens : Tokens a c) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final,
      Checked inlineProgram a (_root_.returnsTo certificate.expansion.destinations certificate.expansion.body .skip)
        c .normal [] final ∧ final.frame = c.frame ∧
      (∀ n ∈ protectedCaller site certificate.expansion, final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (certificate.expansion.name n,v)) := by
  have declarations := declarations_of_types flatLocals (targetFunction site).locals
    certificate.expansion.name certificate.types
  rw [←shape] at declarations
  have code : certificate.expansion.body = Alpha.statement certificate.expansion.name id flatCode := by
    unfold Plan.body
    rw [certificate.sourceBody,certificate.buffers]
  rw [code,certificate.noResults]
  exact Emit.body inlineProgram a c certificate.expansion.name s kind begin finish col available
    (protectedCaller site certificate.expansion) certificate.injective certificate.writable declarations distinct
    inputs (store_lookup_inline a c tokens) (token_lengths tokens) bounds

end SInline.Sites
