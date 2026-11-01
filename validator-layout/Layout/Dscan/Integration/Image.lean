import Layout.Dscan.SliceG.Map

-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — bind the measured v2 image without changing its proof.
namespace Layout.Dscan

-- [observed] This name lets the existing literal/export boundary refer to the
-- exact Candidate.image expression in lexer_layout_dscan_refines.
def layoutImage := Candidate.image ⟨SliceG.words, SliceG.map⟩

end Layout.Dscan
