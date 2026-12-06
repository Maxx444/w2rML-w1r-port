//! Warcraft II's classic sprite file (`.grp`), read and written.
//!
//! The file: `u16` number of frames, `u16` canvas width, `u16` canvas height; then eight bytes
//! a frame: where its picture starts on the canvas (x, y), how large it is (width, height), one
//! byte each, and a `u32` offset of its data from the file's start. A frame's data is a `u16`
//! per line (where that line starts, counted from the frame's data) and then the lines. A line
//! is a run of codes until the width is full: `0x80 + n` leaves n pixels see-through,
//! `0x40 + n` and one byte is that colour n times, and n below `0x40` is n colours as they are.
//!
//! The game still reads these files with the HD graphics on, and takes two things from the
//! canvas there (read from the game's program, 2026-12-06): a unit or building standing on the
//! map is drawn with the middle of this canvas on the middle of its ground, and the picture
//! under the mouse when a worker chooses where to build is drawn with this canvas's corner on
//! the corner cell. For a building whose canvas is its ground the two agree. For one that is
//! given a smaller ground they do not, unless its canvas is made that ground's size too
//! (`classicart.rs` makes such a sprite from Warcraft I's classic picture).

type AnyError = Box<dyn std::error::Error>;

pub struct Frame {
    /// Where the picture starts on the canvas.
    pub at: (usize, usize),
    pub size: (usize, usize),
    /// Row after row; `None` is see-through.
    pub pixels: Vec<Option<u8>>,
}

pub struct Grp {
    pub canvas: (usize, usize),
    pub frames: Vec<Frame>,
}

impl Grp {
    /// What a sprite file says of itself before its frames: how many there are, and the canvas.
    pub fn head(bytes: &[u8]) -> Result<(usize, (usize, usize)), AnyError> {
        let word = |at: usize| bytes.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("the sprite file ends early");
        Ok((word(0)?, (word(2)?, word(4)?)))
    }

    pub fn read(bytes: &[u8]) -> Result<Grp, AnyError> {
        let word = |at: usize| bytes.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or("the sprite file ends early");
        let (count, canvas) = (word(0)?, (word(2)?, word(4)?));
        let mut frames = Vec::with_capacity(count);
        for i in 0..count {
            let head = bytes.get(6 + i * 8..14 + i * 8).ok_or("the sprite file ends in its list of frames")?;
            let (at, size) = ((head[0] as usize, head[1] as usize), (head[2] as usize, head[3] as usize));
            let data = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
            let mut pixels = Vec::with_capacity(size.0 * size.1);
            for line in 0..size.1 {
                let mut p = data + word(data + line * 2)?;
                let end = pixels.len() + size.0;
                while pixels.len() < end {
                    let code = *bytes.get(p).ok_or_else(|| format!("frame {i} ends early in line {line}"))? as usize;
                    p += 1;
                    if code >= 0x80 {
                        pixels.extend(std::iter::repeat_n(None, code - 0x80));
                    } else if code >= 0x40 {
                        let colour = *bytes.get(p).ok_or_else(|| format!("frame {i} ends early in line {line}"))?;
                        p += 1;
                        pixels.extend(std::iter::repeat_n(Some(colour), code - 0x40));
                    } else {
                        let colours = bytes.get(p..p + code).ok_or_else(|| format!("frame {i} ends early in line {line}"))?;
                        p += code;
                        pixels.extend(colours.iter().map(|&c| Some(c)));
                    }
                    if code == 0 || code == 0x40 || code == 0x80 {
                        return Err(format!("frame {i}, line {line}: a run of no pixels, which this reader does not know").into());
                    }
                }
                if pixels.len() != end {
                    return Err(format!("frame {i}, line {line} is longer than the frame is wide").into());
                }
            }
            frames.push(Frame { at, size, pixels });
        }
        Ok(Grp { canvas, frames })
    }

    pub fn write(&self) -> Result<Vec<u8>, AnyError> {
        let small = |n: usize, what: &str| u8::try_from(n).map_err(|_| format!("{what} {n} does not fit the sprite file's one byte"));
        let mut out = Vec::new();
        for n in [self.frames.len(), self.canvas.0, self.canvas.1] {
            out.extend(u16::try_from(n).map_err(|_| "too many frames or too large a canvas for a sprite file")?.to_le_bytes());
        }
        let mut data = Vec::new();
        let first = 6 + self.frames.len() * 8;
        for f in &self.frames {
            out.extend([small(f.at.0, "a frame's place")?, small(f.at.1, "a frame's place")?, small(f.size.0, "a frame's width")?, small(f.size.1, "a frame's height")?]);
            out.extend(((first + data.len()) as u32).to_le_bytes());
            let mut lines = Vec::new();
            let mut starts = Vec::with_capacity(f.size.1);
            for row in f.pixels.chunks(f.size.0.max(1)).take(f.size.1) {
                starts.push(f.size.1 * 2 + lines.len());
                let mut x = 0;
                while x < row.len() {
                    // as many alike as the code holds: see-through ones, or colours as they are
                    let clear = row[x].is_none();
                    let most = if clear { 0x7F } else { 0x3F };
                    let run = row[x..].iter().take(most).take_while(|p| p.is_none() == clear).count();
                    if clear {
                        lines.push(0x80 + run as u8);
                    } else {
                        lines.push(run as u8);
                        lines.extend(row[x..x + run].iter().map(|p| p.unwrap_or(0)));
                    }
                    x += run;
                }
            }
            for start in starts {
                data.extend(u16::try_from(start).map_err(|_| "a frame too large for a sprite file's line list")?.to_le_bytes());
            }
            data.extend(lines);
        }
        out.extend(data);
        Ok(out)
    }
}

impl Frame {
    /// The frame a whole canvas of pixels makes: cut to what is drawn on it. A canvas with
    /// nothing on it is one see-through pixel.
    pub fn of_canvas(whole: &[Option<u8>], canvas: (usize, usize)) -> Frame {
        let filled = |x: usize, y: usize| whole[y * canvas.0 + x].is_some();
        let rows: Vec<usize> = (0..canvas.1).filter(|&y| (0..canvas.0).any(|x| filled(x, y))).collect();
        let columns: Vec<usize> = (0..canvas.0).filter(|&x| (0..canvas.1).any(|y| filled(x, y))).collect();
        match (rows.first(), rows.last(), columns.first(), columns.last()) {
            (Some(&top), Some(&bottom), Some(&left), Some(&right)) => Frame {
                at: (left, top),
                size: (right - left + 1, bottom - top + 1),
                pixels: (top..=bottom).flat_map(|y| whole[y * canvas.0 + left..=y * canvas.0 + right].iter().copied()).collect(),
            },
            _ => Frame { at: (0, 0), size: (1, 1), pixels: vec![None] },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sprite of two frames on a 6 x 4 canvas: a filled block with a hole, and a single line.
    fn sprite() -> Grp {
        let block: Vec<Option<u8>> = (0..12).map(|i| if i == 5 { None } else { Some(10 + i as u8) }).collect();
        Grp { canvas: (6, 4), frames: vec![Frame { at: (1, 1), size: (4, 3), pixels: block }, Frame { at: (0, 3), size: (6, 1), pixels: vec![Some(7); 6] }] }
    }

    #[test]
    fn a_sprite_written_is_read_back_the_same() {
        let grp = sprite();
        let bytes = grp.write().unwrap();
        assert_eq!(Grp::head(&bytes).unwrap(), (2, (6, 4)));
        assert!(Grp::head(&bytes[..5]).is_err());
        // header: 2 frames, canvas 6 x 4; first frame at (1, 1), 4 x 3, its data right after the list
        assert_eq!(&bytes[..14], &[2, 0, 6, 0, 4, 0, 1, 1, 4, 3, 22, 0, 0, 0]);
        let back = Grp::read(&bytes).unwrap();
        assert_eq!(back.canvas, (6, 4));
        for (a, b) in back.frames.iter().zip(&grp.frames) {
            assert_eq!((a.at, a.size, &a.pixels), (b.at, b.size, &b.pixels));
        }
    }

    #[test]
    fn the_three_kinds_of_run_are_read() {
        // one frame 5 x 1: two see-through, colour 9 twice, colour 3 as it is
        let bytes = [1, 0, 5, 0, 1, 0, 0, 0, 5, 1, 14, 0, 0, 0, 2, 0, 0x82, 0x42, 9, 1, 3];
        let grp = Grp::read(&bytes).unwrap();
        assert_eq!(grp.frames[0].pixels, vec![None, None, Some(9), Some(9), Some(3)]);
        // a line that runs past the frame's width, and a file that stops short, are refused
        assert!(Grp::read(&[1, 0, 5, 0, 1, 0, 0, 0, 5, 1, 14, 0, 0, 0, 2, 0, 0x86]).is_err());
        assert!(Grp::read(&bytes[..18]).is_err());
    }

    #[test]
    fn a_frame_is_cut_to_what_is_drawn_on_its_canvas() {
        // 4 x 3, two pixels drawn: (1, 1) and (2, 2)
        let mut whole = vec![None; 12];
        (whole[5], whole[10]) = (Some(3), Some(4));
        let f = Frame::of_canvas(&whole, (4, 3));
        assert_eq!((f.at, f.size, &f.pixels), ((1, 1), (2, 2), &vec![Some(3), None, None, Some(4)]));
        // nothing drawn: one see-through pixel, which is still a file the reader takes
        let empty = Frame::of_canvas(&[None; 12], (4, 3));
        assert_eq!((empty.at, empty.size, &empty.pixels), ((0, 0), (1, 1), &vec![None]));
        let back = Grp::read(&Grp { canvas: (4, 3), frames: vec![f, empty] }.write().unwrap()).unwrap();
        assert_eq!((back.frames[0].at, &back.frames[0].pixels, &back.frames[1].pixels), ((1, 1), &vec![Some(3), None, None, Some(4)], &vec![None]));
    }
}
