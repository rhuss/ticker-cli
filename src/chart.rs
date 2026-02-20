/// Braille dot pixel map: maps (sub_row, sub_col) to the bit to set.
/// Each braille character is U+2800 + bitmask, representing a 2x4 dot grid.
const PIXEL_MAP: [[u8; 2]; 4] = [
    [0x01, 0x08], // row 0 (top)
    [0x02, 0x10], // row 1
    [0x04, 0x20], // row 2
    [0x40, 0x80], // row 3 (bottom)
];

/// A canvas that renders to Unicode braille characters.
pub struct BrailleCanvas {
    cells: Vec<Vec<u8>>,
    pub width: usize,
    pub height: usize,
}

impl BrailleCanvas {
    /// Create a new canvas with the given character dimensions.
    /// Effective pixel resolution is (width * 2) x (height * 4).
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            cells: vec![vec![0u8; width]; height],
            width,
            height,
        }
    }

    /// Effective horizontal pixel resolution.
    pub fn pixel_width(&self) -> usize {
        self.width * 2
    }

    /// Effective vertical pixel resolution.
    pub fn pixel_height(&self) -> usize {
        self.height * 4
    }

    /// Set a pixel at braille-pixel coordinates (px, py).
    pub fn set_pixel(&mut self, px: usize, py: usize) {
        let cell_col = px / 2;
        let cell_row = py / 4;
        if cell_col < self.width && cell_row < self.height {
            let sub_row = py % 4;
            let sub_col = px % 2;
            self.cells[cell_row][cell_col] |= PIXEL_MAP[sub_row][sub_col];
        }
    }

    /// Draw a line between two braille-pixel coordinates using Bresenham's algorithm.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx: i32 = if x0 < x1 { 1 } else { -1 };
        let sy: i32 = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut cx = x0;
        let mut cy = y0;

        loop {
            if cx >= 0 && cy >= 0 {
                self.set_pixel(cx as usize, cy as usize);
            }

            if cx == x1 && cy == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    /// Render the canvas to a vector of strings, one per character row.
    pub fn render(&self) -> Vec<String> {
        self.cells
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&bits| char::from_u32(0x2800 + bits as u32).unwrap_or(' '))
                    .collect()
            })
            .collect()
    }
}
