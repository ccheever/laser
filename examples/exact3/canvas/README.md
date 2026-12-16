# exact-canvas in Laser K

## Interface plan at fa6a2bcc

This table maps the intended surface. [Coverage](coverage.csv) tracks which parts actually run.
K borrows input slices for one call. The named owner controls mutation, logical
length, capacity checks, publication and release. A failed capacity check leaves
the unpublished suffix invalid. Discard scratch on traps. Indices are u32 and
byte totals are u64. Strings cross as validated UTF-8. Fields and variants keep
their source names or occupy ordered slots with those meanings. Reexports
refer to the defining row. Rust under oracle is test scaffolding only.

The host supplies text metrics, image answers and environment values.
The recorder retains successful calls before an exception. Handles must
refer to the issuing session. List checking preserves IDs registered before
failure. The color module alias and Rgba refer to the local canvas_color
boundary for exact-motion CSS and exact-color values. DomException and
DrawError render into caller bytes. From conversions select the error tag.
Images methods operate on the image table, TextEngine.measure on a run.


### src/context/image.rs

| Rust | Planned K | State owner |
|---|---|---|
| `Images` | `canvas_images_Images` | image table, pixel buffer or recorder |
| `Images::size` | `canvas_images_size` | image table, pixel buffer or recorder |
| Images::take_requests, pending, answer, broken, release | canvas_images_take_requests, pending, answer, broken, release | image table |
| `ImageSlot` | `canvas_ImageSlot` | image table, pixel buffer or recorder |
| `images_in` | `canvas_images_in` | image table, pixel buffer or recorder |
| `ImageTable` | `canvas_ImageTable` | image table, pixel buffer or recorder |
| `ColorSpace` | `canvas_ColorSpace` | image table, pixel buffer or recorder |
| `ImageData` | `canvas_ImageData` | image table, pixel buffer or recorder |
| `ImageData::new_with_sw` | `canvas_imagedata_new_with_sw` | image table, pixel buffer or recorder |
| `ImageData::new_with_u8_clamped_array_and_sh` | `canvas_imagedata_new_with_u8_clamped_array_and_sh` | image table, pixel buffer or recorder |
| `ImageData::with_color_space` | `canvas_imagedata_with_color_space` | image table, pixel buffer or recorder |
| `CanvasPattern` | `canvas_CanvasPattern` | image table, pixel buffer or recorder |
| `CanvasPattern::set_transform` | `canvas_canvaspattern_set_transform` | image table, pixel buffer or recorder |
| `Context2d::draw_image_with_image_handle` | `canvas_context2d_draw_image_with_image_handle` | image table, pixel buffer or recorder |
| `Context2d::draw_image_with_image_handle_and_dw_and_dh` | `canvas_context2d_draw_image_with_image_handle_and_dw_and_dh` | image table, pixel buffer or recorder |
| `Context2d::draw_image_with_image_handle_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh` | `canvas_context2d_draw_image_with_image_handle_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh` | image table, pixel buffer or recorder |
| `Context2d::create_pattern_with_image_handle` | `canvas_context2d_create_pattern_with_image_handle` | image table, pixel buffer or recorder |
| `Context2d::set_fill_style_canvas_pattern` | `canvas_context2d_set_fill_style_canvas_pattern` | image table, pixel buffer or recorder |
| `Context2d::set_stroke_style_canvas_pattern` | `canvas_context2d_set_stroke_style_canvas_pattern` | image table, pixel buffer or recorder |
| `Context2d::create_image_data_with_sw_and_sh` | `canvas_context2d_create_image_data_with_sw_and_sh` | image table, pixel buffer or recorder |
| `Context2d::create_image_data_with_imagedata` | `canvas_context2d_create_image_data_with_imagedata` | image table, pixel buffer or recorder |
| `Context2d::color_space` | `canvas_context2d_color_space` | image table, pixel buffer or recorder |
| `Context2d::put_image_data` | `canvas_context2d_put_image_data` | image table, pixel buffer or recorder |
| `Context2d::put_image_data_with_dirty_x_and_dirty_y_and_dirty_width_and_dirty_height` | `canvas_context2d_put_image_data_with_dirty_x_and_dirty_y_and_dirty_width_and_dirty_height` | image table, pixel buffer or recorder |
| ImageTable | inner | image table, pixel buffer or recorder |
| ColorSpace | Srgb, DisplayP3 | image table, pixel buffer or recorder |
| ImageData | width, height, data, color_space | image table, pixel buffer or recorder |
| CanvasPattern | pub, pub | image table, pixel buffer or recorder |

### src/context/text.rs

| Rust | K interface | State owner |
|---|---|---|
| `Context2d::set_font` | `canvas_parse_font` | recorder text state |
| `Context2d::font` | `canvas_serialize_font` | recorder text state |
| `Context2d::font_value` | `current packed font` | recorder text state |
| `Context2d::set_text_align` | `canvas_set_text (0)` | recorder text state |
| `Context2d::text_align` | `canvas_get_text (0)` | recorder text state |
| `Context2d::set_text_baseline` | `canvas_set_text (1)` | recorder text state |
| `Context2d::text_baseline` | `canvas_get_text (1)` | recorder text state |
| `Context2d::set_direction` | `canvas_set_text (2)` | recorder text state |
| `Context2d::direction` | `canvas_get_text (2)` | recorder text state |
| `Context2d::set_font_kerning` | `canvas_set_text (3)` | recorder text state |
| `Context2d::font_kerning` | `canvas_get_text (3)` | recorder text state |
| `Context2d::set_text_rendering` | `canvas_set_text (4)` | recorder text state |
| `Context2d::text_rendering` | `canvas_get_text (4)` | recorder text state |
| `Context2d::set_font_variant_caps` | `canvas_set_text (5)` | recorder text state |
| `Context2d::font_variant_caps` | `canvas_get_text (5)` | recorder text state |
| `Context2d::set_font_stretch` | `canvas_set_text (6)` | recorder text state |
| `Context2d::font_stretch` | `canvas_get_text (6)` | recorder text state |
| `Context2d::set_letter_spacing` | `canvas_spacing` | recorder text state |
| `Context2d::letter_spacing` | `canonical canvas_spacing bytes` | recorder text state |
| `Context2d::set_word_spacing` | `canvas_spacing` | recorder text state |
| `Context2d::word_spacing` | `canonical canvas_spacing bytes` | recorder text state |
| `Context2d::fill_text` | `canvas_text_drawable, canvas_measure_begin, canvas_position and canvas_font_command` | recorder text state |
| `Context2d::fill_text_with_max_width` | `canvas_text_drawable, canvas_measure_begin, canvas_position and canvas_font_command` | recorder text state |
| `Context2d::stroke_text` | `canvas_text_drawable, canvas_measure_begin, canvas_position and canvas_font_command` | recorder text state |
| `Context2d::stroke_text_with_max_width` | `canvas_text_drawable, canvas_measure_begin, canvas_position and canvas_font_command` | recorder text state |
| `Context2d::measure_text` | `canvas_measure_begin and canvas_metrics` | recorder text state |

### src/context.rs

| Rust | Planned K | State owner |
|---|---|---|
| `DomException` | `canvas_DomException` | recorder session, shared object IDs and saved states |
| `CanvasWindingRule` | `canvas_CanvasWindingRule` | recorder session, shared object IDs and saved states |
| `Style` | `canvas_Style` | recorder session, shared object IDs and saved states |
| `Env` | `canvas_Env` | recorder session, shared object IDs and saved states |
| `DomMatrix` | `canvas_DomMatrix` | recorder session, shared object IDs and saved states |
| `CanvasGradient` | `canvas_CanvasGradient` | recorder session, shared object IDs and saved states |
| `CanvasGradient::add_color_stop` | `canvas_canvasgradient_add_color_stop` | recorder session, shared object IDs and saved states |
| `CanvasGradient::add_color_stop_f64` | `canvas_canvasgradient_add_color_stop_f64` | recorder session, shared object IDs and saved states |
| `Context2d` | `canvas_Context2d` | recorder session, shared object IDs and saved states |
| `Context2d::new` | `canvas_context2d_new` | recorder session, shared object IDs and saved states |
| `Context2d::set_env` | `canvas_context2d_set_env` | recorder session, shared object IDs and saved states |
| `Context2d::env` | `canvas_context2d_env` | recorder session, shared object IDs and saved states |
| `Context2d::take_lists` | `canvas_context2d_take_lists` | recorder session, shared object IDs and saved states |
| `Context2d::take_notes` | `canvas_context2d_take_notes` | recorder session, shared object IDs and saved states |
| `Context2d::save` | `canvas_context2d_save` | recorder session, shared object IDs and saved states |
| `Context2d::restore` | `canvas_context2d_restore` | recorder session, shared object IDs and saved states |
| `Context2d::reset` | `canvas_context2d_reset` | recorder session, shared object IDs and saved states |
| `Context2d::translate` | `canvas_context2d_translate` | recorder session, shared object IDs and saved states |
| `Context2d::rotate` | `canvas_context2d_rotate` | recorder session, shared object IDs and saved states |
| `Context2d::scale` | `canvas_context2d_scale` | recorder session, shared object IDs and saved states |
| `Context2d::transform` | `canvas_context2d_transform` | recorder session, shared object IDs and saved states |
| `Context2d::set_transform` | `canvas_context2d_set_transform` | recorder session, shared object IDs and saved states |
| `Context2d::set_transform_with_dom_matrix_2d_init` | `canvas_context2d_set_transform_with_dom_matrix_2d_init` | recorder session, shared object IDs and saved states |
| `Context2d::reset_transform` | `canvas_context2d_reset_transform` | recorder session, shared object IDs and saved states |
| `Context2d::get_transform` | `canvas_context2d_get_transform` | recorder session, shared object IDs and saved states |
| `Context2d::begin_path` | `canvas_context2d_begin_path` | recorder session, shared object IDs and saved states |
| `Context2d::move_to` | `canvas_context2d_move_to` | recorder session, shared object IDs and saved states |
| `Context2d::line_to` | `canvas_context2d_line_to` | recorder session, shared object IDs and saved states |
| `Context2d::quadratic_curve_to` | `canvas_context2d_quadratic_curve_to` | recorder session, shared object IDs and saved states |
| `Context2d::bezier_curve_to` | `canvas_context2d_bezier_curve_to` | recorder session, shared object IDs and saved states |
| `Context2d::close_path` | `canvas_context2d_close_path` | recorder session, shared object IDs and saved states |
| `Context2d::rect` | `canvas_context2d_rect` | recorder session, shared object IDs and saved states |
| `Context2d::arc` | `canvas_context2d_arc` | recorder session, shared object IDs and saved states |
| `Context2d::arc_with_anticlockwise` | `canvas_context2d_arc_with_anticlockwise` | recorder session, shared object IDs and saved states |
| `Context2d::ellipse` | `canvas_context2d_ellipse` | recorder session, shared object IDs and saved states |
| `Context2d::ellipse_with_anticlockwise` | `canvas_context2d_ellipse_with_anticlockwise` | recorder session, shared object IDs and saved states |
| `Context2d::arc_to` | `canvas_context2d_arc_to` | recorder session, shared object IDs and saved states |
| `Context2d::round_rect` | `canvas_context2d_round_rect` | recorder session, shared object IDs and saved states |
| `Context2d::round_rect_with_f64` | `canvas_context2d_round_rect_with_f64` | recorder session, shared object IDs and saved states |
| `Context2d::round_rect_with_radii` | `canvas_context2d_round_rect_with_radii` | recorder session, shared object IDs and saved states |
| `Context2d::fill` | `canvas_context2d_fill` | recorder session, shared object IDs and saved states |
| `Context2d::fill_with_canvas_winding_rule` | `canvas_context2d_fill_with_canvas_winding_rule` | recorder session, shared object IDs and saved states |
| `Context2d::stroke` | `canvas_context2d_stroke` | recorder session, shared object IDs and saved states |
| `Context2d::clip` | `canvas_context2d_clip` | recorder session, shared object IDs and saved states |
| `Context2d::clip_with_canvas_winding_rule` | `canvas_context2d_clip_with_canvas_winding_rule` | recorder session, shared object IDs and saved states |
| `Context2d::fill_rect` | `canvas_context2d_fill_rect` | recorder session, shared object IDs and saved states |
| `Context2d::stroke_rect` | `canvas_context2d_stroke_rect` | recorder session, shared object IDs and saved states |
| `Context2d::clear_rect` | `canvas_context2d_clear_rect` | recorder session, shared object IDs and saved states |
| `Context2d::set_line_width` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::line_width` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_line_cap` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::line_cap` | `canvas_pen_name` | recorder session, shared object IDs and saved states |
| `Context2d::set_line_join` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::line_join` | `canvas_pen_name` | recorder session, shared object IDs and saved states |
| `Context2d::set_miter_limit` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::miter_limit` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_line_dash` | `canvas_pen_dash` | recorder session, shared object IDs and saved states |
| `Context2d::get_line_dash` | `canvas_context2d_get_line_dash` | recorder session, shared object IDs and saved states |
| `Context2d::set_line_dash_offset` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::line_dash_offset` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_fill_style_str` | `canvas_context2d_set_fill_style_str` | recorder session, shared object IDs and saved states |
| `Context2d::set_fill_style_canvas_gradient` | `canvas_context2d_set_fill_style_canvas_gradient` | recorder session, shared object IDs and saved states |
| `Context2d::fill_style` | `canvas_context2d_fill_style` | recorder session, shared object IDs and saved states |
| `Context2d::set_stroke_style_str` | `canvas_context2d_set_stroke_style_str` | recorder session, shared object IDs and saved states |
| `Context2d::set_stroke_style_canvas_gradient` | `canvas_context2d_set_stroke_style_canvas_gradient` | recorder session, shared object IDs and saved states |
| `Context2d::stroke_style` | `canvas_context2d_stroke_style` | recorder session, shared object IDs and saved states |
| `Context2d::create_linear_gradient` | `canvas_context2d_create_linear_gradient` | recorder session, shared object IDs and saved states |
| `Context2d::create_radial_gradient` | `canvas_context2d_create_radial_gradient` | recorder session, shared object IDs and saved states |
| `Context2d::create_conic_gradient` | `canvas_context2d_create_conic_gradient` | recorder session, shared object IDs and saved states |
| `Context2d::set_global_alpha` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::global_alpha` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_global_composite_operation` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::global_composite_operation` | `canvas_pen_name` | recorder session, shared object IDs and saved states |
| `Context2d::set_shadow_color` | `canvas_context2d_set_shadow_color` | recorder session, shared object IDs and saved states |
| `Context2d::shadow_color` | `canvas_context2d_shadow_color` | recorder session, shared object IDs and saved states |
| `Context2d::set_shadow_blur` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::shadow_blur` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_shadow_offset_x` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::shadow_offset_x` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_shadow_offset_y` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::shadow_offset_y` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_image_smoothing_enabled` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::image_smoothing_enabled` | `canvas_Pen` | recorder session, shared object IDs and saved states |
| `Context2d::set_image_smoothing_quality` | `canvas_pen_set` | recorder session, shared object IDs and saved states |
| `Context2d::image_smoothing_quality` | `canvas_pen_name` | recorder session, shared object IDs and saved states |
| DomException | name, message | recorder session, shared object IDs and saved states |
| CanvasWindingRule | Nonzero, Evenodd | recorder session, shared object IDs and saved states |
| Style | Color, Gradient, Pattern | recorder session, shared object IDs and saved states |
| Env | canvas, text, images, current_color, rtl, p3 | recorder session, shared object IDs and saved states |
| CanvasGradient | id, inner | recorder session, shared object IDs and saved states |
| Context2d | pub | recorder session, shared object IDs and saved states |

### src/font.rs

| Rust | K interface | State owner |
|---|---|---|
| `CAPS` | `canvas_text_name (5)` | font parser and run metrics |
| `KERNING` | `canvas_text_name (3)` | font parser and run metrics |
| `RENDERING` | `canvas_text_name (4)` | font parser and run metrics |
| `STRETCH` | `canvas_text_name (6)` | font parser and run metrics |
| `ALIGN` | `canvas_text_name (0)` | font parser and run metrics |
| `BASELINE` | `canvas_text_name (1)` | font parser and run metrics |
| `DIRECTION` | `canvas_text_name (2)` | font parser and run metrics |
| `GENERIC` | `canvas_text_name (7)` | font parser and run metrics |
| `BASE_SIZE` | `10.0 in canvas_font_size` | font parser and run metrics |
| `Font` | `canvas_default_font or canvas_parse_font bytes` | font parser and run metrics |
| `Font::serialize` | `canvas_serialize_font (false)` | font parser and run metrics |
| `Font::family_list` | `canvas_serialize_font (true)` | font parser and run metrics |
| `length_px` | `canvas_length_px` | font parser and run metrics |
| `parse` | `canvas_parse_font` | font parser and run metrics |
| `TextRun` | `canvas_measure_begin inputs` | font parser and run metrics |
| `RawMetrics` | `eleven f64 values` | font parser and run metrics |
| `RawMetrics::to_array` | `RawMetrics field order` | font parser and run metrics |
| `RawMetrics::from_slice` | `canvas_raw_metrics` | font parser and run metrics |
| `TextEngine` | `canvas_measure_begin request 2` | font parser and run metrics |
| `TextEngine::measure` | `canvas_measure_begin` | font parser and run metrics |
| `Estimate` | `canvas_measure` | font parser and run metrics |
| `TextMetrics` | `canvas_metrics output` | font parser and run metrics |
| `baseline_shift` | `canvas_baseline_shift` | font parser and run metrics |
| `align_fraction` | `canvas_align_fraction` | font parser and run metrics |
| `metrics` | `canvas_metrics` | font parser and run metrics |
| `prepare` | `canvas_prepare_text` | font parser and run metrics |
| Font | style, weight, stretch, caps, size, families | font parser and run metrics |
| TextRun | font, text, rtl, letter_spacing, word_spacing, kerning | font parser and run metrics |
| RawMetrics | width, left, right, ascent, descent, font_ascent, font_descent, em_ascent, em_descent, hanging, ideographic | font parser and run metrics |
| TextMetrics | width, actual_bounding_box_left, actual_bounding_box_right, font_bounding_box_ascent, font_bounding_box_descent, actual_bounding_box_ascent, actual_bounding_box_descent, em_height_ascent, em_height_descent, hanging_baseline, alphabetic_baseline, ideographic_baseline | font parser and run metrics |

### src/geom.rs

| Rust | K interface | State owner |
|---|---|---|
| `Matrix` | `canvas_Matrix` | caller value or segment buffer |
| `Matrix::IDENTITY` | `canvas_identity` | caller value or segment buffer |
| `Matrix::new` | `canvas_matrix (6)` | caller value or segment buffer |
| `Matrix::then` | `canvas_matrix_then` | caller value or segment buffer |
| `Matrix::apply` | `canvas_matrix_apply` | caller value or segment buffer |
| `Matrix::det` | `canvas_matrix_det` | caller value or segment buffer |
| `Matrix::invertible` | `canvas_matrix_invertible` | caller value or segment buffer |
| `Matrix::invert` | `canvas_matrix_invert` | caller value or segment buffer |
| `Matrix::operands` | `canvas_matrix_operands` | caller value or segment buffer |
| `Seg` | `canvas_curve segment words` | caller value or segment buffer |
| `angles` | `canvas_angles` | caller value or segment buffer |
| `ellipse` | `canvas_ellipse` | caller value or segment buffer |
| `arc_to` | `canvas_arc_to` | caller value or segment buffer |
| `Radius` | `canvas_round_rect radius pair` | caller value or segment buffer |
| `round_rect` | `canvas_round_rect` | caller value or segment buffer |
| Matrix | a, b, c, d, e, f | caller value or segment buffer |
| Seg | Line, Cubic | caller value or segment buffer |
| Radius | x, y | caller value or segment buffer |

### src/lib.rs

| Rust | Planned K | State owner |
|---|---|---|
| `context` | `canvas_context` | caller frame and error values |
| `font` | `canvas_font` | caller frame and error values |
| `geom` | `canvas_geom` | caller frame and error values |
| `list` | `canvas_list` | caller frame and error values |
| `path2d` | `canvas_path2d` | caller frame and error values |
| `seam` | `canvas_seam` | caller frame and error values |
| `COMPOSITE` | `canvas_COMPOSITE` | caller frame and error values |
| `composite_clips_extent` | `canvas_composite_clips_extent` | caller frame and error values |
| `Causes` | `canvas_Causes` | caller frame and error values |
| `Causes::MOUNT` | `canvas_causes_MOUNT` | caller frame and error values |
| `Causes::ARGS` | `canvas_causes_ARGS` | caller frame and error values |
| `Causes::SIZE` | `canvas_causes_SIZE` | caller frame and error values |
| `Causes::FRAME` | `canvas_causes_FRAME` | caller frame and error values |
| `Causes::IMAGE` | `canvas_causes_IMAGE` | caller frame and error values |
| `Causes::FONT` | `canvas_causes_FONT` | caller frame and error values |
| `Causes::STYLE` | `canvas_causes_STYLE` | caller frame and error values |
| `Causes::has` | `canvas_causes_has` | caller frame and error values |
| `Causes::with` | `canvas_causes_with` | caller frame and error values |
| `Causes::is_empty` | `canvas_causes_is_empty` | caller frame and error values |
| `Causes::primary` | `canvas_causes_primary` | caller frame and error values |
| `Causes::names` | `canvas_causes_names` | caller frame and error values |
| `Frame` | `canvas_Frame` | caller frame and error values |
| `DrawError` | `canvas_DrawError` | caller frame and error values |
| Frame | time, mounted, cause, width, height, pixel_width, pixel_height, scale | caller frame and error values |
| DrawError | Dom, Message | caller frame and error values |

### src/list.rs

| Rust | K interface | State owner |
|---|---|---|
| `MAGIC` | `canvas_MAGIC` | list writer or borrowing reader |
| `VERSION` | `canvas_VERSION` | list writer or borrowing reader |
| `HEADER` | `canvas_HEADER` | list writer or borrowing reader |
| `SEAL_BYTES` | `canvas_SEAL_BYTES` | list writer or borrowing reader |
| `Op` | `u32 opcode` | list writer or borrowing reader |
| `from_code` | `canvas_opcode` | list writer or borrowing reader |
| `arity` | `canvas_arity` | list writer or borrowing reader |
| `name` | `canvas_opcode` | list writer or borrowing reader |
| `text_operands` | `canvas_text_operands` | list writer or borrowing reader |
| `text_at` | `canvas_text_at` | list writer or borrowing reader |
| `Writer` | `packed count and cursor` | list writer or borrowing reader |
| `Writer::new` | `canvas_writer_new` | list writer or borrowing reader |
| `Writer::with_capacity` | `canvas_writer_capacity` | list writer or borrowing reader |
| `Writer::op` | `canvas_writer_push` | list writer or borrowing reader |
| `Writer::ops` | `canvas_writer_info (1)` | list writer or borrowing reader |
| `Writer::len` | `canvas_writer_info (0)` | list writer or borrowing reader |
| `Writer::is_empty` | `canvas_writer_info (2)` | list writer or borrowing reader |
| `Writer::finish` | `canvas_writer_info (0) and storage transfer` | list writer or borrowing reader |
| `Record` | `canvas_index span` | list writer or borrowing reader |
| `Record::at` | `canvas_record_word` | list writer or borrowing reader |
| `Record::len` | `canvas_record_len` | list writer or borrowing reader |
| `Record::is_empty` | `canvas_record_len == 0` | list writer or borrowing reader |
| `Record::operands` | `canvas_operand_next` | list writer or borrowing reader |
| `Malformed` | `canvas_malformed message bytes` | list writer or borrowing reader |
| `records` | `canvas_index` | list writer or borrowing reader |
| `draws_text` | `canvas_draws_text` | list writer or borrowing reader |
| `check` | `canvas_check` | list writer or borrowing reader |
| `describe` | `canvas_describe` | list writer or borrowing reader |
| Writer | bytes, ops | list writer or borrowing reader |
| Record | op, raw | list writer or borrowing reader |
| Op variants | Save, Restore, Reset, SetTransform, FillColor, FillGradient, StrokeColor, StrokeGradient, LineWidth, LineCap, LineJoin, MiterLimit, LineDash, LineDashOffset, GlobalAlpha, Composite, ShadowColor, ShadowBlur, ShadowOffset, ImageSmoothing, LinearGradient, RadialGradient, ColorStop, ConicGradient, Pattern, PatternTransform, FillPattern, StrokePattern, BeginPath, MoveTo, LineTo, QuadTo, CubicTo, ClosePath, AxisRectangle, Fill, Stroke, Clip, FillRect, StrokeRect, ClearRect, Font, FillText, StrokeText, Image, DrawImage, PutImageData, PathMoveTo, PathLineTo, PathQuadTo, PathCubicTo, PathClose, FillPath, StrokePath, ClipPath | immutable opcode table |

### src/outline.rs

| Rust | Planned K | State owner |
|---|---|---|
| `Outline::move_to` | `canvas_outline_move_to` | path owner |
| `Outline::line_to` | `canvas_outline_line_to` | path owner |
| `Outline::close` | `canvas_outline_close` | path owner |
| `Outline::other` | `canvas_outline_other` | path owner |
| `Outline::rect` | `canvas_outline_rect` | path owner |
| `Outline::through` | `canvas_outline_through` | path owner |
| `Outline::rectangle` | `canvas_outline_rectangle` | path owner |

### src/path2d.rs

| Rust | Planned K | State owner |
|---|---|---|
| `Path2d` | `canvas_Path2d` | path owner or recorder during replay |
| `Path2d::new` | `canvas_path2d_new` | path owner or recorder during replay |
| `Path2d::new_with_path_2d` | `canvas_path2d_new_with_path_2d` | path owner or recorder during replay |
| `Path2d::new_with_path_string` | `canvas_path2d_new_with_path_string` | path owner or recorder during replay |
| `Path2d::add_path` | `canvas_path2d_add_path` | path owner or recorder during replay |
| `Path2d::add_path_with_transformation` | `canvas_path2d_add_path_with_transformation` | path owner or recorder during replay |
| `Path2d::move_to` | `canvas_path2d_move_to` | path owner or recorder during replay |
| `Path2d::line_to` | `canvas_path2d_line_to` | path owner or recorder during replay |
| `Path2d::quadratic_curve_to` | `canvas_path2d_quadratic_curve_to` | path owner or recorder during replay |
| `Path2d::bezier_curve_to` | `canvas_path2d_bezier_curve_to` | path owner or recorder during replay |
| `Path2d::close_path` | `canvas_path2d_close_path` | path owner or recorder during replay |
| `Path2d::rect` | `canvas_path2d_rect` | path owner or recorder during replay |
| `Path2d::round_rect_with_radii` | `canvas_path2d_round_rect_with_radii` | path owner or recorder during replay |
| `Path2d::arc_with_anticlockwise` | `canvas_path2d_arc_with_anticlockwise` | path owner or recorder during replay |
| `Path2d::arc` | `canvas_path2d_arc` | path owner or recorder during replay |
| `Path2d::ellipse_with_anticlockwise` | `canvas_path2d_ellipse_with_anticlockwise` | path owner or recorder during replay |
| `Path2d::arc_to` | `canvas_path2d_arc_to` | path owner or recorder during replay |
| `Context2d::fill_with_path_2d` | `canvas_context2d_fill_with_path_2d` | path owner or recorder during replay |
| `Context2d::fill_with_path_2d_and_winding` | `canvas_context2d_fill_with_path_2d_and_winding` | path owner or recorder during replay |
| `Context2d::stroke_with_path` | `canvas_context2d_stroke_with_path` | path owner or recorder during replay |
| `Context2d::clip_with_path_2d` | `canvas_context2d_clip_with_path_2d` | path owner or recorder during replay |
| `Context2d::clip_with_path_2d_and_winding` | `canvas_context2d_clip_with_path_2d_and_winding` | path owner or recorder during replay |
| Path2d | data | path owner or recorder during replay |

### src/seam.rs

| Rust | Planned K | State owner |
|---|---|---|
| `SeamReply` | `canvas_SeamReply` | reply decoder and output spans |
| `base64_decode` | `canvas_base64_decode` | reply decoder and output spans |
| `reply` | `canvas_reply` | reply decoder and output spans |
| SeamReply | lists, frame, error, notes | reply decoder and output spans |

## Replay

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN (or LASER_PIN) and RUSTUP_TOOLCHAIN set. Use
RUST_TREE or EXACT3_BASE for the pinned Exact3 checkout. For an archive
without Git metadata, set EXACT3_PIN. The tool versions actually used
are in [evidence.json](evidence.json). The pinned Rust toolchain is
1.100.1. Run `./check.sh build` to build the native static library and
Wasm using just the committed sources and compiler tools.

Checks use Cargo offline and locked, with dependency paths from its
artifact messages. Both the reference and integration workspaces are
scratch copies. The reference routes platform math to libm 0.2.16 and
records the platform result on the same operands. The adapter tests
run against a separate copy with the original tests. Fresh reference
vectors must match `oracle/vectors.tsv.gz` decompressed. K replays them
on optimized native, ASan/UBSan, Pilot and Wasm. Numeric NaNs compare
by class. Other floating results and raw encoding payloads compare
bit for bit, including signed zeros. The platform comparison records
input count, differing results, class mismatches and maximum ULP distance.

After success the new evidence is in
`$CARGO_TARGET_DIR/port-canvas/evidence.json`. To refresh the tracked
copy after reviewing the run, copy that file here. Running the check
does not edit the checkout.

`./check.sh bench` runs a single pair of measurements.

### Audit checks

The full check compares one million seeded inputs per reader listed in
`native_differential`. A mismatch stops the run and prints the diagnostic.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the cases and limits.

The original Rust test sources stay unchanged. The overlay also runs
`oracle/probe.rs` against answers obtained from the unmodified API.

`oracle/trace.rs` instruments the scratch bindings. It records each test
that reached each successful K call. `oracle/trace.py` checks that the
caller locations match `oracle/entries.txt`, then runs each site with
a seeded early return. The fault must execute, the exact test must be
reported as failed and the process must exit unsuccessfully. A missing
trace, crash, timeout or successful return cannot satisfy that check.
The driver tries original tests before supplemental comparisons.
`bypass_faults` records the failing witness, its origin and exit status.
`original_passed` excludes the supplemental tests, and
`supplemental_only_sites` lists the sites with no original failure.

Cargo emits the dependency paths with release LTO disabled. The reference
collector streams math records through a pipe, counting each operation
and ULP distance. The platform totals include both harvested vectors and
the generated native checks.

Both build modes compare vendored base and libm files against snapshot
007 under `../base/snapshot`. Keep that sibling directory when extracting
an archive. Library builds need no reference source.

### Mutation sweep records

`oracle/kmutate.tsv` keeps one row per K file with the sweep's counts, the
compiler pin it ran under and a hash. `oracle/sweep_hash.py` computes the
hash from the program that the sweep command (`oracle/mutate.py
FAMILY...`) compiles on the unchanged tree: the replay calls of those
families' vectors, their private tests and every K declaration they
reach, vendored base and libm included, plus the whole swept file and the
pin. The full check runs `sweep_hash.py verify` and fails on a row whose
hash no longer matches or on an implementation file with no row; it does
not rerun the sweeps. Sweep a file again when its row goes stale, at most
40 faults and two jobs:

```sh
kmutate FILE.lsrk --root . --max 40 --jobs 2 --run 'python3 oracle/mutate.py FAMILY...'
python3 oracle/sweep_hash.py hash FILE.lsrk "$K_PIN" FAMILY...
```

## Shared records for other crates

[shared/list.lsrk](shared/list.lsrk) lends the decoded records of a list
(Rust's `list::Op` and `list::Record`) to `apple`, which keeps
`apple/canvas/commands.rs` and its session in Rust until it can read
them from K. The contract is in [EXPORTS.md](EXPORTS.md). The rows are
offsets into the caller's bytes, so the operands and text are read in
place for as long as the list lives. The `lend` vector family compares
the rows, text, finiteness and refusal text with Rust on every harvested
list, and `shared/list_tests.lsrk` imports the module as a sibling and
runs on three arms. The canvas crate's own list code does not yet call
the shared module; both are checked against the same Rust answers.

## EC2D and seam

canvas_writer_new and canvas_writer_op return the publication cursor, zero on
refusal. Supply raw u64 words for f64 operands. canvas_check takes generation
IDs and initial length, and returns the final ID count in the high word.
The low word is record count or the high bit and error category 1–13
(short header, magic, version, record header, opcode, arity, truncation,
missing ID, unknown ID, nonfinite, operand count, invalid value, capacity).
IDs published before a later error remain visible. Pass check_ids=false
for structural validation alone.

canvas_reply borrows JSON, scratch and output. Allow 4 times the input size
plus 64 bytes in each writable slice. Zero means invalid UTF-8 or insufficient
space. Otherwise publish the returned byte count. Byte 1 as the leading tag
means the remaining bytes are the Rust error string. Tag 0 precedes frame,
optional error (u32 length, all ones for absent), then lists and notes
(u32 count and u32 length before each item). Integers are little endian.
canvas_base64_decode uses the same tag and then the raw bytes or diagnostic.

### Fields of 2^32 bytes and more

A K slice length is a u32. The adapter passes a list of more than 1 MiB to
`canvas_window` one window at a time, with the window's absolute offset and
the total length as u64. The window starts at a record header. K returns
the next record's absolute offset, or zero with the outcome in `info`: text
found (mode 0), or the message length after writing the diagnostic with the
absolute byte position (modes 1 and 2). `info` also returns the opcode, the
new ID count and a flag for a record longer than the window. Such a record
is checked from its first 72 operand bytes, which hold every fixed-arity
check, and then `canvas_finite_window` scans its operands in 1 MiB parts.
The window must hold at least 80 bytes when a record extends past it.

`canvas_b64_part` decodes one part and carries the partial digit in
`carry`. `canvas_reply_part` reads one part of a reply and keeps 12 bytes
of lookahead, so no escape, surrogate pair or keyword is split. It returns
an event (fragment, key, completed error, list or note, array end, field
reset, frame value, syntax error, unknown field, end) with the fragment in
`dst`. The adapter keeps the fragments and calls `base64_decode` on each
list after its array closes, as Rust parses the array first. The replay
runs both readers on every vector in parts of 1 to 5 and 12 to 23 bytes,
and the list reader with windows of 80 and 96 bytes.

## Checked record views and diagnostics

canvas_index shares its walk with canvas_check. For structural reads
supply one offset slot per possible record. Each returned offset is
the byte position of an opcode. Each operand span begins eight bytes
later and ends at the next offset or at the end of the list. In the
ID-checking mode only the ID stream is updated. Pass two metadata
words and 768 message bytes. On failure the metadata gives the record
offset and the exact number of message bytes. An insufficient message
buffer returns category 13 and the required length. Object IDs already
observed remain published. Retain the initial ID state if retrying.
canvas_malformed adds the public error prefix.

canvas_writer_capacity applies the initial size limit. For a new list,
the header cursor is also the initial state of canvas_writer_push. Its
result holds the new record count above the byte length, or zero on
failure. canvas_record_word returns the original binary64 payload,
including the NaN bits. canvas_opcode writes arity then name. The
variable arity marker is 254. canvas_writer_info reports the length,
record count and emptiness for field numbers 0 through 2. Finishing
transfers the first length bytes. canvas_operand_next consumes one raw
word and returns the next index, or zero at the end.

canvas_text_operands validates and splits UTF-8. canvas_text_at takes a
record's little-endian operand bytes, skips the requested number of
operands and returns the required UTF-8 byte count. canvas_describe
writes length-prefixed lines with the Rust line and byte limits. A
negative result asks for a larger destination. The checked-in Unicode
18 scalar property table is generated by oracle/escape_table.rs.
Building or testing the K implementation does not regenerate it.

## Value operations

canvas_matrix_then, apply and invert take detached values and leave the
destination untouched for a singular inverse. canvas_causes_names writes
a comma-separated list or a primary name. canvas_error renders either
DrawError case. canvas_image_size checks direct and IDL dimensions before
canvas_image_new writes transparent RGBA. Pass the allocation byte limit
for the target. canvas_metrics reads eleven raw values and writes twelve
TextMetrics fields in declaration order. canvas_text_run writes measured
width followed by positioned text operands using the Estimate engine.

## Recording calls

canvas_record accepts a byte selecting current (0) or detached (1) path,
then calls with a byte opcode, byte operand count and little-endian f64s.
Supported EC2D codes are 1–4, 14, 17–20, 23, 40–45 and 50–55. Codes 90–94
are rect, translate, scale, transform and resetTransform. Pass twelve f64s
per saved frame including the initial state, detached segment storage and
an output byte buffer. The return is the output length. Eight means an
empty writer and zero discards the batch. K owns frame copying, path
state, validation, transforms, style suppression, dash doubling and
publication. This interface records one list and has no rollover.
This batch API omits rotation, arcs, object resources and SVG strings.
The live adapter separately calls canvas_next_id, canvas_same_object,
canvas_paint_code, canvas_seal_before, canvas_gradient_check,
canvas_stop_check and canvas_rotation. Host code retains the generation,
save stack, resource handles, paint references and list rollover. The batch
operation is tested at rung 2. The individual calls have integrated tests.

canvas_outline uses twelve u32s, initialized to zero. The first two hold
point count (six means Other) and closure. The rest are five pairs of
single precision bits. Operations 0–5 are move, line, close, other, rect,
through. canvas_rectangle tests the result. canvas_opposite either clamps
a matrix or computes its inverse with browser rounding. The scratch adapter
replaces the entire outline module, the seam cursor and both entry points,
the list writer's header and append operations, and draws_text. The
original tests and exact-canvas-painter-dash run against these replacements.

## Curves and strings

The matrix adapter calls canvas_matrix with operation 0 for identity,
1 for concatenation, 2 for point mapping, 3 for determinant, 4 for
invertibility, 5 for inverse and 6 for six-number input and output. canvas_angles writes the normalized
pair. canvas_curve selects ellipse (0), tangent arc (1) or rounded rectangle
(2) with packed f64 operands in Rust argument order, flattened coordinate
pairs and a numeric boolean. Supply 58 output words. A zero return means
no curve or insufficient storage. Otherwise read the initial point and
seven words per segment, consisting of tag 1 or 2, four control coordinates
and the final point. Lines skip the controls.

canvas_path_string parses UTF-8 SVG path data into EC2D segments. It keeps
the valid prefix on a parse error, returns zero for insufficient storage,
and writes the outline and subpath endpoints separately. Each detached
path holds EC2D bytes, four f64 cursor values and the twelve outline
words. canvas_path_step needs 512 free bytes for the longest command.
The low word of its result is the publication cursor, even on a domain
error. The high word identifies the exception. A zero result discards
unpublished work. canvas_path_append accepts a snapshot and any finite
matrix, including singular ones. canvas_detached_paint emits the draw.
The Rust handle provides the lock. K copies the snapshot. `canvas_path_error`
selects the offending operand and renders the exception name and UTF-8
message with a NUL separator. One byte short returns zero. The adapter
maps the name to a static string and forwards the message.

## Host calls and pixels

canvas_images consumes a length-delimited image event stream. The caller
keeps the byte tape live and supplies a word table and result bytes. K
maintains the pending, ready and broken entries and the subscribers during
the batch. canvas_image_resume imports a previous live pool followed
by new events, updates the three-word rows and compacts the live names,
answers and subscribers into a fresh pool. The adapter swaps pools after
success. The host still provides the mutex and provider
lifetime. canvas_repetition checks the pattern spelling and
canvas_pattern_matrix writes the transformed pattern command. canvas_draw_request checks the numeric command before acquiring an
image. Given natural dimensions, canvas_draw_image writes eight clipped
source and destination operands. Allocate an image ID only on success.

canvas_image_array checks a byte count against a width and optional height.
Success is a zero tag followed by a little-endian row count. Failure is
tag one followed by the UTF-8 exception. canvas_put_image takes RGBA bytes,
a mode (0 unchanged, 1 to P3, 2 to sRGB), destination and dirty rectangle.
A positive return publishes position, extent and packed pixel words.
Zero draws nothing. Negative one signals an invalid coordinate and
negative two signals invalid storage. Pattern identity and drawing state
are still host objects.

canvas_text_name uses field tags 0 through 7 for alignment, baseline,
direction, kerning, rendering, caps, stretch and generic families.
canvas_set_text and canvas_get_text operate on the first seven fields.
canvas_spacing returns the canonical UTF-8 spelling and px and em
coefficients. The parent context retains these slots and the last
font command. canvas_font_command resolves spacing at the active size
and returns zero for a duplicate. canvas_text_drawable and canvas_rtl
apply the draw and direction rules.

canvas_default_font and canvas_parse_font return a length-prefixed
family list after a 24-byte header of style, caps, weight, stretch, size
and family count. canvas_serialize_font writes the shorthand or family
names. canvas_measure_begin returns 0 for invalid input, 1 for a K
estimate or 2 to request the host engine with the resolved spacing.
The host passes back eleven values in RawMetrics field order.
canvas_raw_metrics sanitizes short or nonfinite answers.
canvas_position writes left, baseline, scale and direction.
canvas_metrics supplies the twelve public measurement fields.

canvas_parse_color accepts an explicit wide-colour flag
and an exact-alpha flag. Its low word is invalid (0), legacy (1), wide (2),
current (3) or short storage (4). Its high word is the wide CSS length.
Use four doubles for RGBA and 256 bytes for CSS. canvas_serialize_color
formats legacy getters. The adapter retains the public motion Rgba type.

## Live state on compiler update 6

The generated bindings use the public records in `fields.lsrk`.
`canvas_pen_default` initializes a saved pen. For `canvas_pen_set`,
pass the list opcode, a second-component flag, a double, a UTF-8
keyword and space for two doubles. A zero result suppresses publication.
Otherwise the upper half gives the operand count and the lower half
gives the opcode. Enabled and quality share opcode 25. X and Y share
opcode 24. Keyword getters read the K tables through `canvas_pen_name`.
A dash result of zero means ignore. Subtract one from any other result
for the normalized length, including zero for a reset.

`canvas_cached_color` edits eight swatches and a byte pool of keys and
wide spellings. Supply the used prefix plus key length plus 256 bytes
and keep the prefix named by size[0]. Invalid input and currentColor
never take a slot. Hits retain FIFO order. The host reads the wide
link flag and resolves currentColor from its environment.

`canvas_image_key` borrows the rows already published. Supply the key
pool with room for the new bytes, the sorted permutation with one
spare slot, and one operand plus space for one per input byte. A zero
high word reuses the low-word ID. On a miss K writes the new row and
returns its operand count in the high word. Only then publish the
row and advance the shared object sequence. `canvas_path_snapshot`
copies bytes, twelve outline words and four cursor values into separate
storage before acquiring the destination lock. `canvas_default_frame`
supplies the Rust Frame default.

## Scaffolding

Under oracle/ the harness has 4,712 text lines and the adapter has
1,524 more, counted recursively with wc -l. Counts exclude compressed
vectors, generated bindings, scratch copies and generated test functions. None
of the scaffolding contributes to implementation coverage. The named
faults run first against a checked subset, then against the full module
if needed. Each must produce a test failure. The extra private boundary
tests run in a separate module on all three native arms and Wasm with
their own Lean verification. Both Wasm links reserve a 1 MiB stack.

For the additional sampler set FILE and FAMILIES from the first two
fields in oracle/kmutate.tsv. Set MAX to 12. The sampler tries all eligible faults if there
are fewer. Run the following in this directory.

```sh
kmutate "$FILE" --root . --max "$MAX" --run "python3 oracle/mutate.py $FAMILIES"
```

For palette.lsrk append ` && python3 oracle/cache.py` inside the run
command. For snapshot.lsrk and image_key.lsrk append
` && python3 oracle/cache.py contracts`. These native checks exercise
the generated row ABI and invalid length preconditions. The last
column records the compiler pin for each sample.

The runner unpacks the committed vectors, joins the mutated copy and
runs the selected families and their private tests. The table records
the latest samples, including reruns of corrected families.
See mutation-survivors.tsv for changes with identical results. A
sampler refusal can include a rejected program. The named faults in
evidence.json require an actual failing test.

The default named mutation run is sequential. Set CANVAS_MUTATION_JOBS
to 2, 3 or 4 to use separate work directories for concurrent families.
Every reported name requires a failing test in its own log.
