import S4Shape.V2.IdentReadExec

-- @ref LLP 0002.003#118-s4-the-route — the range loop fetches only initialized source bytes.
namespace S4Shape.V2.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic

def shapeFetch (a : EntryInput) (m : Mem) : Fetch := byteFetch "b" a.source (a.n+64) m

theorem shape_fetch_sound (a : EntryInput) (c : Config) (source : VSource a c)
    (_pools : PoolsReady a c) :
    FetchSound shapeProgram a c.frame c.state.mem c.state.initialized (shapeFetch a c.state.mem) :=
  v_source_fetch source

#print axioms shape_fetch_sound
end S4Shape.V2.IdentProof
