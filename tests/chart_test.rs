use tick::chart::BrailleCanvas;

#[test]
fn test_canvas_dimensions() {
    let canvas = BrailleCanvas::new(10, 5);
    assert_eq!(canvas.width, 10);
    assert_eq!(canvas.height, 5);
    assert_eq!(canvas.pixel_width(), 20);
    assert_eq!(canvas.pixel_height(), 20);
}

#[test]
fn test_set_pixel_top_left() {
    let mut canvas = BrailleCanvas::new(1, 1);
    canvas.set_pixel(0, 0);
    let lines = canvas.render();
    assert_eq!(lines.len(), 1);
    // Dot 1 (top-left) = bit 0 = 0x01, char = U+2801
    assert_eq!(lines[0], "\u{2801}");
}

#[test]
fn test_set_pixel_top_right() {
    let mut canvas = BrailleCanvas::new(1, 1);
    canvas.set_pixel(1, 0);
    let lines = canvas.render();
    // Dot 4 (top-right) = bit 3 = 0x08, char = U+2808
    assert_eq!(lines[0], "\u{2808}");
}

#[test]
fn test_set_pixel_bottom_left() {
    let mut canvas = BrailleCanvas::new(1, 1);
    canvas.set_pixel(0, 3);
    let lines = canvas.render();
    // Dot 7 (bottom-left) = bit 6 = 0x40, char = U+2840
    assert_eq!(lines[0], "\u{2840}");
}

#[test]
fn test_set_pixel_bottom_right() {
    let mut canvas = BrailleCanvas::new(1, 1);
    canvas.set_pixel(1, 3);
    let lines = canvas.render();
    // Dot 8 (bottom-right) = bit 7 = 0x80, char = U+2880
    assert_eq!(lines[0], "\u{2880}");
}

#[test]
fn test_set_all_pixels_in_cell() {
    let mut canvas = BrailleCanvas::new(1, 1);
    for py in 0..4 {
        for px in 0..2 {
            canvas.set_pixel(px, py);
        }
    }
    let lines = canvas.render();
    // All 8 dots = 0xFF, char = U+28FF
    assert_eq!(lines[0], "\u{28ff}");
}

#[test]
fn test_empty_canvas_renders_blank_braille() {
    let canvas = BrailleCanvas::new(3, 2);
    let lines = canvas.render();
    assert_eq!(lines.len(), 2);
    // U+2800 is the blank braille pattern
    for line in &lines {
        assert_eq!(line.chars().count(), 3);
        for ch in line.chars() {
            assert_eq!(ch, '\u{2800}');
        }
    }
}

#[test]
fn test_draw_horizontal_line() {
    let mut canvas = BrailleCanvas::new(5, 1);
    canvas.draw_line(0, 0, 9, 0);
    let lines = canvas.render();
    // Top row of each cell should be set in the left column
    // Pixels (0,0) through (9,0) span all 5 character cells
    for ch in lines[0].chars() {
        assert_ne!(ch, '\u{2800}', "Expected non-blank braille character");
    }
}

#[test]
fn test_draw_vertical_line() {
    let mut canvas = BrailleCanvas::new(1, 2);
    canvas.draw_line(0, 0, 0, 7);
    let lines = canvas.render();
    assert_eq!(lines.len(), 2);
    for line in &lines {
        let ch = line.chars().next().unwrap();
        assert_ne!(ch, '\u{2800}', "Expected non-blank braille character");
    }
}

#[test]
fn test_out_of_bounds_pixel_ignored() {
    let mut canvas = BrailleCanvas::new(2, 2);
    // These should not panic
    canvas.set_pixel(100, 100);
    canvas.set_pixel(0, 100);
    canvas.set_pixel(100, 0);
    let lines = canvas.render();
    // Canvas should still be blank
    for line in &lines {
        for ch in line.chars() {
            assert_eq!(ch, '\u{2800}');
        }
    }
}
