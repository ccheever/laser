import Layout.Dscan.Integration.StatementPins

-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — bind the measured v2 image without changing its proof.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms Layout.Dscan.headline
#print axioms Layout.Dscan.lexer_layout_dscan_refines
#print axioms Layout.Dscan.layoutImage_words_literal
run_cmd do
  SInline.Integration.audit "layout" `Layout.Dscan ``Layout.Dscan.lexer_layout_dscan_refines
    #[``Layout.Dscan.layoutImage_words_literal, ``Layout.Dscan.layoutImage_wordCount, ``Layout.Dscan.layoutImage_entryOffset_literal, ``Layout.Dscan.layoutImage_codeWords_literal, ``Layout.Dscan.layoutImage_codeBitmap_literal, ``Layout.Dscan.layoutImage_poolOffsets_literal, ``Layout.Dscan.layoutImage_frameBytes_literal, ``Layout.Dscan.layoutImage_frameAlign_literal, ``Layout.Dscan.headline]
