//! Draw actual outlines into a bounded bitmap. No OS font registration or global font slots.
use cpui::Bitmap;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform as Tx};
use ttf_parser::{Face, OutlineBuilder};

struct Pen(PathBuilder);
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y)
    }
    fn quad_to(&mut self, x: f32, y: f32, a: f32, b: f32) {
        self.0.quad_to(x, y, a, b)
    }
    fn curve_to(&mut self, x: f32, y: f32, a: f32, b: f32, c: f32, d: f32) {
        self.0.cubic_to(x, y, a, b, c, d)
    }
    fn close(&mut self) {
        self.0.close()
    }
}
fn outline(face: &Face<'_>, text: &str) -> Option<Path> {
    let mut out = PathBuilder::new();
    let mut x = 0.;
    for ch in text.chars() {
        let id = face.glyph_index(ch)?;
        let mut pen = Pen(PathBuilder::new());
        if !ch.is_whitespace() {
            face.outline_glyph(id, &mut pen)?;
            out.push_path(&pen.0.finish()?.transform(Tx::from_translate(x, 0.))?);
        }
        x += face.glyph_hor_advance(id)? as f32;
    }
    out.finish()
}
fn fit(path: &Path, cx: f32, cy: f32, w: f32, h: f32) -> Tx {
    let r = path.bounds();
    let s = (w / r.width()).min(h / r.height());
    Tx::from_row(
        s,
        0.,
        0.,
        -s,
        cx - s * (r.x() + r.width() / 2.),
        cy + s * (r.y() + r.height() / 2.),
    )
}
fn ink(hex: u32, alpha: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, alpha);
    paint
}
fn bitmap(p: Pixmap) -> Bitmap {
    Bitmap::from_rgba(p.width(), p.height(), p.take_demultiplied()).unwrap()
}

pub struct Sample {
    pub name: String,
    pub small: Bitmap,
    pub large: Bitmap,
    pub alt: Option<Bitmap>,
    pub digits: Option<Bitmap>,
}
fn render(path: &Path, w: u32, h: u32) -> Bitmap {
    let mut p = Pixmap::new(w, h).unwrap();
    let tx = fit(
        path,
        w as f32 / 2.,
        h as f32 / 2.,
        w as f32 - 4.,
        h as f32 - 4.,
    );
    p.fill_path(path, &ink(0x272327, 255), FillRule::Winding, tx, None);
    bitmap(p)
}
#[cfg(target_arch = "wasm32")]
pub fn adjusted(
    bytes: &[u8],
    text: &str,
    axes: &[(ttf_parser::VariationAxis, f32)],
) -> Option<Bitmap> {
    let mut face = Face::parse(bytes, 0).ok()?;
    for (axis, value) in axes {
        face.set_variation(axis.tag, *value);
    }
    Some(render(&outline(&face, text)?, 510, 260))
}
pub fn sample(bytes: &[u8]) -> Option<Sample> {
    let f = Face::parse(bytes, 0).ok()?;
    let name = f
        .names()
        .into_iter()
        .filter(|n| n.name_id == ttf_parser::name_id::FAMILY)
        .find_map(|n| n.to_string())
        .unwrap_or_default();
    let path = outline(&f, "Aa")
        .or_else(|| outline(&f, "永"))
        .or_else(|| outline(&f, "01"))?;
    let alt = outline(&f, "永")
        .or_else(|| outline(&f, "Ag"))
        .map(|p| render(&p, 510, 260));
    let digits = outline(&f, "123").map(|p| render(&p, 510, 260));
    Some(Sample {
        name,
        small: render(&path, 104, 74),
        large: render(&path, 510, 260),
        alt,
        digits,
    })
}

// Artwork generation only. The desktop and web releases share the rendered PNGs.
#[cfg(test)]
pub mod artwork {
    use super::*;
    use tiny_skia::Rect;
    use ttf_parser::Tag;
    pub const SERIF: &[u8] = include_bytes!("../assets/fraunces.ttf");
    pub const SANS: &[u8] = include_bytes!("../assets/manrope.ttf");
    pub const SCRIPT: &[u8] = include_bytes!("../assets/lobster.ttf");

    fn rect(w: f32, h: f32, r: f32) -> Path {
        let (x, y) = (w / 2., h / 2.);
        let mut p = PathBuilder::new();
        p.move_to(-x + r, -y);
        p.line_to(x - r, -y);
        p.quad_to(x, -y, x, -y + r);
        p.line_to(x, y - r);
        p.quad_to(x, y, x - r, y);
        p.line_to(-x + r, y);
        p.quad_to(-x, y, -x, y - r);
        p.line_to(-x, -y + r);
        p.quad_to(-x, -y, -x + r, -y);
        p.close();
        p.finish().unwrap()
    }
    pub fn logo() -> Bitmap {
        let mut p = Pixmap::new(128, 128).unwrap();
        p.fill_path(
            &rect(128., 128., 34.),
            &ink(0xec4c31, 255),
            FillRule::Winding,
            Tx::from_translate(64., 64.),
            None,
        );
        let f = Face::parse(SCRIPT, 0).unwrap();
        let path = outline(&f, "f").unwrap();
        p.fill_path(
            &path,
            &ink(0xfff9ec, 255),
            FillRule::Winding,
            fit(&path, 62., 66., 91., 111.),
            None,
        );
        bitmap(p)
    }
    // Three miniature type specimens on the drop target.
    pub fn cover() -> Bitmap {
        let mut p = Pixmap::new(1260, 672).unwrap();
        let mut serif = Face::parse(SERIF, 0).unwrap();
        serif.set_variation(Tag::from_bytes(b"wght"), 580.);
        serif.set_variation(Tag::from_bytes(b"opsz"), 96.);
        let mut sans = Face::parse(SANS, 0).unwrap();
        sans.set_variation(Tag::from_bytes(b"wght"), 720.);
        let script = Face::parse(SCRIPT, 0).unwrap();
        for (cx, cy, angle, bg, fg, face, glyph, label) in [
            (112., 119., -14., 0xb8b6ff, 0x292457, &sans, "G", "OTF"),
            (308., 119., 14., 0xf7ce66, 0x543808, &script, "g", "TTF"),
            (210., 103., -2., 0xeb4a2f, 0xfff6df, &serif, "Aa", "WOFF2"),
        ] {
            let tx = Tx::from_rotate(angle)
                .post_translate(cx, cy)
                .post_scale(3., 3.);
            for i in 1..=14 {
                let j = i as f32;
                p.fill_path(
                    &rect(128. + j, 156. + j, 10. + j / 2.),
                    &ink(0x322237, 3),
                    FillRule::Winding,
                    tx.post_translate(0., 14. + j),
                    None,
                );
            }
            p.fill_path(
                &rect(128., 156., 10.),
                &ink(bg, 255),
                FillRule::Winding,
                tx,
                None,
            );
            for y in [-49., -16., 28., 50.] {
                p.fill_rect(
                    Rect::from_xywh(-56., y, 112., 0.7).unwrap(),
                    &ink(fg, 80),
                    tx,
                    None,
                );
            }
            for (txt, x, y, w, h, font) in [
                (glyph, 0., -8., 106., 76., face),
                (
                    label,
                    if cx < 200. {
                        -10.
                    } else if cx > 250. {
                        10.
                    } else {
                        0.
                    },
                    64.,
                    43.,
                    8.,
                    &sans,
                ),
            ] {
                let path = outline(font, txt).unwrap();
                p.fill_path(
                    &path,
                    &ink(fg, 255),
                    FillRule::Winding,
                    fit(&path, x, y, w, h).post_concat(tx),
                    None,
                );
            }
            for x in [-51., 51.] {
                for (w, h) in [(7., 1.), (1., 7.)] {
                    p.fill_rect(
                        Rect::from_xywh(x - w / 2., -63. - h / 2., w, h).unwrap(),
                        &ink(fg, 205),
                        tx,
                        None,
                    );
                }
            }
        }
        for (x, y, r, c) in [
            (43., 42., 10., 0xf45937),
            (383., 152., 8., 0x8d85df),
            (365., 135., 4., 0x8d85df),
        ] {
            let mut s = PathBuilder::new();
            s.move_to(0., -1.);
            s.quad_to(0.12, -0.12, 1., 0.);
            s.quad_to(0.12, 0.12, 0., 1.);
            s.quad_to(-0.12, 0.12, -1., 0.);
            s.quad_to(-0.12, -0.12, 0., -1.);
            s.close();
            p.fill_path(
                &s.finish().unwrap(),
                &ink(c, 255),
                FillRule::Winding,
                Tx::from_scale(3. * r, 3. * r).post_translate(x * 3., y * 3.),
                None,
            );
        }
        bitmap(p)
    }
}
