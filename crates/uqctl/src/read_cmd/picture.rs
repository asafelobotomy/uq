//! A picture as grey levels: decoding, and what makes screen text readable to tesseract (dark on
//! light, and bigger: it wants letters some 30 pixels tall, a screen's are 10).

use std::io::Read;

/// A PNG larger than this is refused (a 5K screen is under 60 MB even when barely compressed).
const MAX_FILE: u64 = 96 * 1024 * 1024;
/// And one with more pixels than this (an 8K screen has 33 million).
const MAX_PIXELS: usize = 80_000_000;

pub(super) fn read_limited(r: impl Read) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    r.take(MAX_FILE + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > MAX_FILE {
        return Err("the picture is too big".into());
    }
    Ok(buf)
}

pub(super) struct Grey {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Grey {
    pub fn from_png(png: &[u8]) -> Result<Self, String> {
        let bad = |e: png::DecodingError| format!("not a readable PNG: {e}");
        let mut dec = png::Decoder::new(std::io::Cursor::new(png));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec.read_info().map_err(bad)?;
        let (w, h) = (reader.info().width as usize, reader.info().height as usize);
        if w * h > MAX_PIXELS {
            return Err("the picture is too big".into());
        }
        let size = reader
            .output_buffer_size()
            .ok_or("the picture is too big")?;
        let mut buf = vec![0; size];
        let info = reader.next_frame(&mut buf).map_err(bad)?;
        let n = info.color_type.samples();
        // See-through parts count as white, as on a page.
        let over = |v: u8, a: u8| (u32::from(v) * u32::from(a) / 255 + 255 - u32::from(a)) as u8;
        let luma = |c: &[u8]| {
            ((u32::from(c[0]) * 299 + u32::from(c[1]) * 587 + u32::from(c[2]) * 114) / 1000) as u8
        };
        let px = buf[..info.buffer_size()]
            .chunks_exact(n)
            .map(|c| match n {
                1 => c[0],
                2 => over(c[0], c[1]),
                3 => luma(c),
                _ => over(luma(c), c[3]),
            })
            .collect();
        Ok(Self { w, h, px })
    }

    /// Whether most of it is dark: light text on a dark background.
    pub fn dark(&self) -> bool {
        let sum: u64 = self.px.iter().map(|p| u64::from(*p)).sum();
        sum < 110 * self.px.len() as u64
    }

    pub fn inverted(&self) -> Self {
        Self {
            w: self.w,
            h: self.h,
            px: self.px.iter().map(|p| 255 - p).collect(),
        }
    }

    /// `n` times as big, smoothly, with `margin` pixels of its corner's colour around it (text at
    /// the very edge isn't recognised).
    pub fn enlarged(&self, n: usize, margin: usize) -> Self {
        let (w, h) = (self.w * n + margin * 2, self.h * n + margin * 2);
        let mut px = vec![self.px.first().copied().unwrap_or(255); w * h];
        // Where output pixel `i` falls between two source pixels: the first, and 256ths of the way.
        let at = |i: usize, len: usize| {
            let pos = ((i * 2 + 1) * 128 / n).saturating_sub(128);
            let a = (pos / 256).min(len - 1);
            (a, (a + 1).min(len - 1), pos % 256)
        };
        for y in 0..self.h * n {
            let (y0, y1, fy) = at(y, self.h);
            let (r0, r1) = (
                &self.px[y0 * self.w..][..self.w],
                &self.px[y1 * self.w..][..self.w],
            );
            let out = &mut px[(y + margin) * w + margin..][..self.w * n];
            for (x, o) in out.iter_mut().enumerate() {
                let (x0, x1, fx) = at(x, self.w);
                let mix = |a: u8, b: u8, f: usize| usize::from(a) * (256 - f) + usize::from(b) * f;
                let top = mix(r0[x0], r0[x1], fx);
                let low = mix(r1[x0], r1[x1], fx);
                *o = ((top * (256 - fy) + low * fy) >> 16) as u8;
            }
        }
        Self { w, h, px }
    }

    /// As a binary PGM file, which tesseract takes on standard input.
    pub fn pgm(&self) -> Vec<u8> {
        let mut out = format!("P5\n{} {}\n255\n", self.w, self.h).into_bytes();
        out.extend_from_slice(&self.px);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32, color: png::ColorType, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(color);
        e.write_header().unwrap().write_image_data(data).unwrap();
        out
    }

    #[test]
    fn colours_and_see_through_become_grey() {
        let g = Grey::from_png(&png(
            2,
            1,
            png::ColorType::Rgba,
            &[255, 0, 0, 255, 0, 0, 0, 0],
        ))
        .unwrap();
        assert_eq!((g.w, g.h, g.px), (2, 1, vec![76, 255]));
        assert!(Grey::from_png(b"not a png").is_err());
        assert!(read_limited(&b"ok"[..]).is_ok());
    }

    #[test]
    fn enlarging_keeps_the_ends_and_mixes_between() {
        let g = Grey {
            w: 2,
            h: 1,
            px: vec![0, 200],
        };
        let b = g.enlarged(4, 0);
        assert_eq!((b.w, b.h), (8, 4));
        assert_eq!((b.px[0], b.px[7]), (0, 200));
        assert!(
            b.px[..8].windows(2).all(|p| p[0] <= p[1]),
            "{:?}",
            &b.px[..8]
        );
        let m = g.enlarged(1, 2);
        assert_eq!((m.w, m.h, m.px[2 * 6 + 3]), (6, 5, 200));
        assert!(g.dark() && !g.inverted().dark());
        assert!(g.pgm().starts_with(b"P5\n2 1\n255\n"));
    }
}
