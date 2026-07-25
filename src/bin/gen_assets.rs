// generates every image the game uses, straight into ./assets (own-assets
// bonus). writes real PNGs with a tiny homemade encoder - no image crate,
// just plain zlib "stored" (uncompressed) blocks, which the spec allows

use std::fs;
use std::io::Write;
use std::path::Path;

const W: usize = 1000;
const CENTER: f64 = 500.0;
const BOX_MIN: usize = 380;
const BOX_MAX: usize = 620;

// stop line paint: offset from the box edge, and thickness. keep these in
// step with STOP_LINE_GAP / STOP_LINE_THICK in config.rs - the physics
// parks waiting cars with their nose right on this paint
const STOP_GAP: usize = 3;
const STOP_THICK: usize = 5;

fn main() {
    fs::create_dir_all("assets").expect("cannot create assets dir");
    road();
    cars();
    println!("assets written to ./assets");
}

// ------------------------------------------------------------------ road

fn road() {
    let mut img = Canvas::new(W, W);

    // grass, with a light checker pattern so it's not just a flat green block
    for y in 0..W {
        for x in 0..W {
            let shade = if (x / 25 + y / 25) % 2 == 0 { 0 } else { 4 };
            img.put(x, y, [44 + shade, 84 + shade, 48 + shade, 255]);
        }
    }

    // the asphalt cross - drawing each pixel twice (x,y) and (y,x) mirrors
    // the vertical road into the horizontal one for free
    for y in 0..W {
        for x in BOX_MIN..BOX_MAX {
            img.put(x, y, asphalt(x, y));
            img.put(y, x, asphalt(y, x));
        }
    }

    // road borders, full length but skipped through the junction itself
    for t in 0..W {
        let outside = t < BOX_MIN || t >= BOX_MAX;
        if outside {
            for line in [BOX_MIN, BOX_MAX - 2] {
                img.rect(line, t, 2, 1, [230, 230, 230, 255]);
                img.rect(t, line, 1, 2, [230, 230, 230, 255]);
            }
        }
    }

    // dashed lane separators + the double yellow center line
    for t in (0..W).step_by(24) {
        if t + 14 >= BOX_MIN && t < BOX_MAX + 14 {
            continue; // keep the box itself clean, no dashes crossing it
        }
        for lane in [420, 460, 540, 580] {
            img.rect(lane - 1, t, 2, 14, [220, 220, 220, 255]);
            img.rect(t, lane - 1, 14, 2, [220, 220, 220, 255]);
        }
    }
    for t in 0..W {
        if t < BOX_MIN || t >= BOX_MAX {
            img.rect(496, t, 3, 1, [200, 170, 40, 255]);
            img.rect(501, t, 3, 1, [200, 170, 40, 255]);
            img.rect(t, 496, 1, 3, [200, 170, 40, 255]);
            img.rect(t, 501, 1, 3, [200, 170, 40, 255]);
        }
    }

    // stop lines, one per approach, sitting just outside the box on the
    // incoming half of each road
    let near = BOX_MAX + STOP_GAP; // south/east side: paint starts here
    let far = BOX_MIN - STOP_GAP - STOP_THICK; // north/west side
    let white = [235, 235, 235, 255];
    img.rect(502, near, 116, STOP_THICK, white); // south
    img.rect(382, far, 116, STOP_THICK, white); // north
    img.rect(near, 382, STOP_THICK, 116, white); // east
    img.rect(far, 502, STOP_THICK, 116, white); // west

    img.save("assets/road.png");
}

fn asphalt(x: usize, y: usize) -> [u8; 4] {
    // cheap deterministic noise so the asphalt isn't one flat gray
    let n = (x.wrapping_mul(31).wrapping_add(y.wrapping_mul(17))) % 7;
    let base = 50 + n as u8;
    [base, base, base + 3, 255]
}

// ------------------------------------------------------------------ cars

fn cars() {
    let colors: [(&str, [u8; 4]); 5] = [
        ("red", [200, 60, 55, 255]),
        ("blue", [70, 110, 200, 255]),
        ("green", [80, 170, 90, 255]),
        ("yellow", [210, 180, 70, 255]),
        ("purple", [150, 90, 190, 255]),
    ];
    for (name, body) in colors {
        car(&format!("assets/car_{name}.png"), body);
    }
}

// 40x20 top-down car, facing +x - has to face right since heading 0
// means "pointing right" over in path.rs
fn car(path: &str, body: [u8; 4]) {
    let mut img = Canvas::new(40, 20);

    // wheels go down first so the body slightly overlaps them
    for (wx, wy) in [(5, 0), (27, 0), (5, 17), (27, 17)] {
        img.rect(wx, wy, 8, 3, [25, 25, 25, 255]);
    }

    // the body, faking rounded corners by just skipping the 2x2 corner pixels
    for y in 2..18 {
        for x in 1..39 {
            let corner = (x <= 2 || x >= 37) && (y <= 3 || y >= 16);
            if !corner {
                img.put(x, y, body);
            }
        }
    }

    // roof + windshield up front + rear window
    let dark = |c: u8| c.saturating_sub(60);
    let roof = [dark(body[0]), dark(body[1]), dark(body[2]), 255];
    img.rect(12, 4, 14, 12, roof);
    img.rect(26, 4, 4, 12, [120, 160, 190, 255]); // windshield
    img.rect(9, 5, 3, 10, [100, 130, 160, 255]); // rear window

    // headlights
    img.rect(37, 4, 2, 3, [250, 240, 180, 255]);
    img.rect(37, 13, 2, 3, [250, 240, 180, 255]);

    img.save(path);
}

// -------------------------------------------------------- tiny png writer
// no image crate for this - just enough of the PNG spec to write valid
// files by hand

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>, // RGBA
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    fn put(&mut self, x: usize, y: usize, rgba: [u8; 4]) {
        if x < self.width && y < self.height {
            let i = (y * self.width + x) * 4;
            self.pixels[i..i + 4].copy_from_slice(&rgba);
        }
    }

    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                self.put(x + dx, y + dy, rgba);
            }
        }
    }

    fn save(&self, path: &str) {
        // raw scanlines, each one prefixed with a filter byte of 0 (none)
        let mut raw = Vec::with_capacity(self.height * (1 + self.width * 4));
        for y in 0..self.height {
            raw.push(0);
            let row = y * self.width * 4;
            raw.extend_from_slice(&self.pixels[row..row + self.width * 4]);
        }

        let mut png = Vec::new();
        png.extend_from_slice(b"\x89PNG\r\n\x1a\n");

        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&(self.width as u32).to_be_bytes());
        ihdr.extend_from_slice(&(self.height as u32).to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
        chunk(&mut png, b"IHDR", &ihdr);
        chunk(&mut png, b"IDAT", &zlib_stored(&raw));
        chunk(&mut png, b"IEND", &[]);

        let mut file = fs::File::create(Path::new(path)).expect("cannot create file");
        file.write_all(&png).expect("cannot write png");
        println!("wrote {path}");
    }
}

fn chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(tag);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

// zlib stream that just stores the bytes uncompressed (BTYPE=00 blocks) -
// writing a real deflate/huffman encoder felt like overkill for this
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut chunks = data.chunks(65535).peekable();
    while let Some(block) = chunks.next() {
        let last = chunks.peek().is_none();
        out.push(if last { 1 } else { 0 });
        let len = block.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

// keeps the compiler quiet about CENTER being unused - it's here to
// document the geometry even though nothing reads it right now
const _: f64 = CENTER;
