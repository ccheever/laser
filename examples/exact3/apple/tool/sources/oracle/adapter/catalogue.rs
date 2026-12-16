// Exactly one immutable loan per publisher pair. K supplies the whole index.
const CATALOGUE: [(&str, &str); 32] = {
    use exact_scene as s;
    use exact_scene_images as i;
    [
        (s::C_HEADER, s::SWIFT),
        (s::TYPOGRAPHY_C_HEADER, s::TYPOGRAPHY_SWIFT),
        (s::NATIVE_C_HEADER, s::NATIVE_SWIFT),
        s::ADMISSION_HEADERS[0],
        (i::C_HEADER, i::SWIFT),
        (i::TYPOGRAPHY_C_HEADER, i::TYPOGRAPHY_SWIFT),
        (s::NATIVE_IMAGES_C_HEADER, s::NATIVE_IMAGES_SWIFT),
        s::ADMISSION_HEADERS[1],
        s::VECTORS_HEADERS[0],
        s::VECTORS_HEADERS[1],
        s::VECTORS_HEADERS[2],
        s::VECTORS_HEADERS[3],
        (i::VECTORS_C_HEADER, i::VECTORS_SWIFT),
        (i::VECTORS_TYPOGRAPHY_C_HEADER, i::VECTORS_TYPOGRAPHY_SWIFT),
        (i::VECTORS_NATIVE_C_HEADER, i::VECTORS_NATIVE_SWIFT),
        i::VECTORS_ADMISSION_HEADERS,
        s::TIER2_HEADERS[0],
        s::TIER2_HEADERS[1],
        s::TIER2_HEADERS[2],
        s::TIER2_HEADERS[3],
        i::TIER2_IMAGES_HEADERS[0],
        i::TIER2_IMAGES_HEADERS[1],
        i::TIER2_IMAGES_HEADERS[2],
        i::TIER2_IMAGES_HEADERS[3],
        s::TIER2_VECTORS_HEADERS[0],
        s::TIER2_VECTORS_HEADERS[1],
        s::TIER2_VECTORS_HEADERS[2],
        s::TIER2_VECTORS_HEADERS[3],
        i::TIER2_VECTORS_HEADERS[0],
        i::TIER2_VECTORS_HEADERS[1],
        i::TIER2_VECTORS_HEADERS[2],
        i::TIER2_VECTORS_HEADERS[3],
    ]
};
