fn geometry(row: &Value) -> Vec<String> {
    let pairs = doubles(row, &["kernelHeight", "expectedHeight", "labelHeight", "expectedHeight",
        "frameHeight", "expectedFrameHeight", "kernelBaseline", "expectedBaseline",
        "labelBaseline", "expectedBaseline", "lineCount", "expectedLineCount"]);
    let flags = k::at_typography_geometry(&pairs, &exact(&row["baselines"]),
        &exact(&row["expectedBaselines"]), &exact(&row["pixels"]), &exact(&row["expectedPixels"])).unwrap();
    assert!(flags < 256);
    ["kernelHeight","labelHeight","frameHeight","kernelBaseline","labelBaseline","lineCount","baselines","pixels"]
        .into_iter().enumerate().filter(|(i,_)| flags & (1 << i) != 0)
        .map(|(_,name)| name.to_string()).collect()
}
