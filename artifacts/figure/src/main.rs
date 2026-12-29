use anyhow::{Result, ensure};
use plotters::coord::Shift;
use plotters::prelude::*;
use std::fs;
type Canvas<'a> = DrawingArea<SVGBackend<'a>, Shift>;
const INK: RGBColor = RGBColor(29, 42, 61);
const DIM: RGBColor = RGBColor(79, 96, 112);
const TEAL: RGBColor = RGBColor(0, 105, 111);
const PLUM: RGBColor = RGBColor(113, 56, 156);
const LINE: RGBColor = RGBColor(208, 216, 220);
fn label(c: &Canvas, s: &str, x: i32, y: i32, n: i32, color: RGBColor, bold: bool) -> Result<()> {
    let font = ("Helvetica", n).into_font().style(if bold {
        FontStyle::Bold
    } else {
        FontStyle::Normal
    });
    c.draw(&Text::new(s, (x, y), font.color(&color)))?;
    Ok(())
}
fn main() -> Result<()> {
    let data: serde_json::Value = serde_json::from_str(&fs::read_to_string("c2.json")?)?;
    let v = data["series"].as_array().unwrap();
    let freq = |i: usize| v[i - 1]["frequency_hz"].as_f64().unwrap();
    let key = |i: usize| v[i - 1]["midi"]["number"].as_i64().unwrap();
    let cents = |i: usize| 1200.0 * (freq(i + 1) / freq(i)).log2();
    let narrow = (1..v.len()).find(|&n| cents(n) < 100.).unwrap();
    let same = (1..v.len()).find(|&n| key(n) == key(n + 1)).unwrap();
    ensure!((narrow, same) == (17, 22) && key(same) == 90);
    let c = SVGBackend::new("thresholds.svg", (1000, 710)).into_drawing_area();
    c.fill(&WHITE)?;
    let x = |i: usize| 142 + (i as i32 - 14) * 78;
    let y = |val: f64| (241. - (val - 60.) * 2.5).round() as i32;
    label(
        &c,
        "A    Interval to the next partial",
        42,
        22,
        25,
        TEAL,
        true,
    )?;
    for n in [60, 80, 100, 120] {
        let h = y(n as f64);
        c.draw(&PathElement::new([(110, h), (950, h)], LINE))?;
        label(&c, &format!("{n:>3}"), 52, h - 11, 19, DIM, false)?;
    }
    label(&c, "cents", 46, 50, 17, DIM, false)?;
    for a in (110..950).step_by(14) {
        c.draw(&PathElement::new(
            [(a, y(100.)), (a + 8, y(100.))],
            DIM.stroke_width(2),
        ))?;
    }
    label(&c, "One semitone", 807, 109, 18, DIM, false)?;
    let points: Vec<_> = (14..=24).map(|n| (x(n), y(cents(n)))).collect();
    c.draw(&PathElement::new(points.clone(), TEAL.stroke_width(3)))?;
    for p in points {
        c.draw(&Circle::new(p, 6, TEAL.filled()))?;
    }
    c.draw(&Circle::new(
        (x(narrow), y(cents(narrow))),
        11,
        INK.stroke_width(2),
    ))?;
    c.draw(&PathElement::new([(384, 135), (445, 86), (471, 86)], INK))?;
    label(
        &c,
        &format!("17 to 18 ({:.2} cents)", cents(narrow)),
        480,
        72,
        21,
        INK,
        true,
    )?;
    for n in 14..=24 {
        label(&c, &n.to_string(), x(n) - 11, 256, 19, INK, false)?;
    }
    label(&c, "Lower partial number", 424, 287, 18, DIM, false)?;
    c.draw(&PathElement::new([(40, 329), (960, 329)], LINE))?;
    label(
        &c,
        "B    Nearest piano key for each partial",
        42,
        350,
        25,
        PLUM,
        true,
    )?;
    let row = |k: i64| 605 - (k as i32 - 82) * 23;
    for k in 82..=91 {
        let h = row(k);
        let name = v
            .iter()
            .find(|p| p["midi"]["number"].as_i64() == Some(k))
            .unwrap()["midi"]["name"]
            .as_str()
            .unwrap();
        if k == key(same) {
            c.draw(&Rectangle::new(
                [(110, h - 11), (950, h + 11)],
                RGBColor(238, 228, 246).filled(),
            ))?;
        }
        c.draw(&PathElement::new([(110, h), (950, h)], LINE))?;
        label(
            &c,
            name,
            50,
            h - 10,
            18,
            if k == key(same) { PLUM } else { DIM },
            k == key(same),
        )?;
    }
    let mut pts = vec![];
    for n in 14..=24 {
        let p = (x(n), row(key(n)));
        pts.push(p);
        c.draw(&Circle::new(p, 6, PLUM.filled()))?;
        label(&c, &n.to_string(), x(n) - 11, 628, 19, INK, false)?;
    }
    c.draw(&PathElement::new(pts, PLUM.stroke_width(2)))?;
    c.draw(&Rectangle::new(
        [(x(same) - 13, 408), (x(same + 1) + 13, 434)],
        PLUM.stroke_width(2),
    ))?;
    label(&c, "22 and 23", 761, 375, 19, PLUM, true)?;
    label(&c, "Partial number", 452, 665, 18, DIM, false)?;
    c.present()?;
    drop(c);
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_data(&fs::read("thresholds.svg")?, &opt)?;
    for (s, name) in [(1, "preview.png"), (2, "thresholds.png")] {
        let mut out = resvg::tiny_skia::Pixmap::new(1000 * s, 710 * s).unwrap();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(s as f32, s as f32),
            &mut out.as_mut(),
        );
        out.save_png(name)?;
    }
    Ok(())
}
