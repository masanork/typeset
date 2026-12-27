// SPDX-License-Identifier: MIT OR Apache-2.0

//! Horizontal 2-tier ruby (`<ruby><rb>...</rb><rt>...</rt></ruby>`) layout.

use serde::Serialize;

use crate::{
    font::{FontBundle, FontId, ShapedGlyph},
    style::{RubyAlign, RubyPosition},
};

use super::{ColorRgba, InlineSpan, PaintColor, apply_letter_spacing, split_by_font};

/// Horizontal 2-tier ruby annotation specification carried on an [`InlineSpan`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InlineRuby {
    /// Base text (`<rb>` / direct text inside `<ruby>`).
    pub base_text: String,
    /// Annotation text (`<rt>`).
    pub ruby_text: String,
    /// Placement (`over` or `under`).
    pub position: RubyPosition,
    /// Alignment/justification within the wider of base and ruby.
    pub align: RubyAlign,
    /// Annotation foreground sRGBA color fallback.
    pub ruby_color: ColorRgba,
    /// Optional print-aware annotation paint color.
    pub ruby_paint: Option<PaintColor>,
}

/// A single font-homogeneous run inside a [`HorizontalRubyBox`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HorizontalRubyRun {
    /// Font face identifier inside [`FontBundle`].
    pub font_id: FontId,
    /// Font size in points (`pt`).
    pub font_size_pt: f32,
    /// Print-aware foreground paint color.
    pub color: PaintColor,
    /// UTF-8 text covered by this run.
    pub text: String,
    /// Shaped glyphs relative to this run's origin.
    pub glyphs: Vec<ShapedGlyph>,
    /// X offset from the ruby box inline-start in points (`pt`).
    pub x_pt: f32,
    /// Baseline Y offset relative to the enclosing line baseline (`pt`, negative = above).
    pub y_offset_pt: f32,
    /// Advance width of this run in points (`pt`).
    pub advance_pt: f32,
}

/// Laid-out horizontal 2-tier ruby box (`<ruby><rb>...</rb><rt>...</rt></ruby>`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HorizontalRubyBox {
    /// Shaped base runs positioned on the line baseline.
    pub base_runs: Vec<HorizontalRubyRun>,
    /// Shaped ruby annotation runs positioned above or below the base.
    pub ruby_runs: Vec<HorizontalRubyRun>,
    /// Total inline advance width of the ruby box (`max(base_w, ruby_w)`).
    pub width_pt: f32,
    /// Total ascent above the line baseline (`pt`).
    pub ascent_pt: f32,
    /// Total descent below the line baseline (`pt`).
    pub descent_pt: f32,
    /// Start X offset of the base content relative to box start (`pt`).
    pub base_start_x_pt: f32,
    /// Total span width of the base content (`pt`).
    pub base_width_pt: f32,
    /// Start X offset of the ruby annotation relative to box start (`pt`).
    pub ruby_start_x_pt: f32,
    /// Total span width of the ruby annotation (`pt`).
    pub ruby_width_pt: f32,
    /// Ruby placement (`over` or `under`).
    pub position: RubyPosition,
    /// Ruby alignment/justification mode.
    pub align: RubyAlign,
}

struct RubyPartStyle<'a> {
    font_size_pt: f32,
    font_family: Option<&'a str>,
    bold: bool,
    italic: bool,
    mono: bool,
    color: &'a PaintColor,
    letter_spacing_pt: f32,
}

fn shape_ruby_part(
    text: &str,
    style: &RubyPartStyle<'_>,
    fonts: &FontBundle,
) -> (Vec<HorizontalRubyRun>, f32, f32, f32) {
    let mut runs = Vec::new();
    let mut total_w = 0.0_f32;
    let mut max_ascent = 0.0_f32;
    let mut max_descent = 0.0_f32;
    for (fid, seg) in split_by_font(
        text,
        style.font_family,
        style.bold,
        style.italic,
        style.mono,
        fonts,
    ) {
        let mut shaped = fonts.shape_run(fid, seg, style.font_size_pt);
        let adv = apply_letter_spacing(
            &mut shaped.glyphs,
            shaped.advance_pt,
            style.letter_spacing_pt,
        );
        let m = fonts.metrics(fid, style.font_size_pt);
        max_ascent = max_ascent.max(m.ascent_pt);
        max_descent = max_descent.max(m.descent_pt);
        runs.push(HorizontalRubyRun {
            font_id: fid,
            font_size_pt: style.font_size_pt,
            color: style.color.clone(),
            text: seg.to_owned(),
            glyphs: shaped.glyphs,
            x_pt: total_w,
            y_offset_pt: 0.0,
            advance_pt: adv,
        });
        total_w += adv;
    }
    if max_ascent <= 0.0 {
        max_ascent = style.font_size_pt * 0.85;
    }
    if max_descent <= 0.0 {
        max_descent = style.font_size_pt * 0.25;
    }
    (runs, total_w, max_ascent, max_descent)
}

/// Position and optionally distribute glyphs inside `runs` across `target_w` according to `align`.
/// Returns `(visual_start_x, visual_span_width)`.
fn distribute_ruby_runs(
    runs: &mut [HorizontalRubyRun],
    target_w: f32,
    align: RubyAlign,
) -> (f32, f32) {
    let natural_w: f32 = runs.iter().map(|r| r.advance_pt).sum();
    if target_w <= natural_w + 0.001 || runs.is_empty() {
        let mut x = 0.0_f32;
        for r in runs.iter_mut() {
            r.x_pt = x;
            x += r.advance_pt;
        }
        return (0.0, natural_w);
    }
    let slack = target_w - natural_w;
    let total_glyphs: usize = runs.iter().map(|r| r.glyphs.len()).sum();
    match align {
        RubyAlign::Start => {
            let mut x = 0.0_f32;
            for r in runs.iter_mut() {
                r.x_pt = x;
                x += r.advance_pt;
            }
            (0.0, natural_w)
        }
        RubyAlign::Center => {
            let lead = slack * 0.5;
            let mut x = lead;
            for r in runs.iter_mut() {
                r.x_pt = x;
                x += r.advance_pt;
            }
            (lead, natural_w)
        }
        RubyAlign::SpaceBetween => {
            if total_glyphs <= 1 {
                let lead = slack * 0.5;
                let mut x = lead;
                for r in runs.iter_mut() {
                    r.x_pt = x;
                    x += r.advance_pt;
                }
                return (lead, natural_w);
            }
            let extra = slack / (total_glyphs - 1) as f32;
            let mut idx = 0usize;
            let mut x = 0.0_f32;
            for r in runs.iter_mut() {
                r.x_pt = x;
                for g in &mut r.glyphs {
                    if idx + 1 < total_glyphs {
                        g.x_advance_pt += extra;
                        r.advance_pt += extra;
                    }
                    idx += 1;
                }
                x += r.advance_pt;
            }
            (0.0, x)
        }
        RubyAlign::SpaceAround => {
            if total_glyphs == 0 {
                return (0.0, 0.0);
            }
            let extra = slack / total_glyphs as f32;
            let lead = extra * 0.5;
            let mut idx = 0usize;
            let mut x = lead;
            for r in runs.iter_mut() {
                r.x_pt = x;
                for g in &mut r.glyphs {
                    if idx + 1 < total_glyphs {
                        g.x_advance_pt += extra;
                        r.advance_pt += extra;
                    }
                    idx += 1;
                }
                x += r.advance_pt;
            }
            (lead, (x - lead).max(natural_w))
        }
    }
}

/// Lay out a horizontal 2-tier ruby annotation box (`<ruby><rb>...</rb><rt>...</rt></ruby>`).
pub fn layout_horizontal_ruby(
    ruby: &InlineRuby,
    span: &InlineSpan,
    fonts: &FontBundle,
) -> HorizontalRubyBox {
    let base_fs = span.font_size_pt.max(4.0);
    let ruby_fs = (base_fs * 0.5).max(4.5);
    let base_paint = span.effective_paint();
    let ruby_paint = ruby
        .ruby_paint
        .clone()
        .unwrap_or(PaintColor::Rgba(ruby.ruby_color));

    let (mut base_runs, base_w, base_ascent, base_descent) = shape_ruby_part(
        &ruby.base_text,
        &RubyPartStyle {
            font_size_pt: base_fs,
            font_family: span.font_family.as_deref(),
            bold: span.bold,
            italic: span.italic,
            mono: span.mono,
            color: &base_paint,
            letter_spacing_pt: span.letter_spacing_pt,
        },
        fonts,
    );
    let (mut ruby_runs, ruby_w, ruby_ascent, ruby_descent) = shape_ruby_part(
        &ruby.ruby_text,
        &RubyPartStyle {
            font_size_pt: ruby_fs,
            font_family: span.font_family.as_deref(),
            bold: false,
            italic: false,
            mono: false,
            color: &ruby_paint,
            letter_spacing_pt: 0.0,
        },
        fonts,
    );

    let box_w = base_w.max(ruby_w);
    let base_align = if base_w < box_w {
        RubyAlign::SpaceAround
    } else {
        RubyAlign::Start
    };
    let (base_start_x_pt, base_width_pt) = distribute_ruby_runs(&mut base_runs, box_w, base_align);
    let (ruby_start_x_pt, ruby_width_pt) = distribute_ruby_runs(&mut ruby_runs, box_w, ruby.align);

    let gap = (base_fs * 0.08).max(0.6);
    let (ruby_y, ascent_pt, descent_pt) = match ruby.position {
        RubyPosition::Over => (
            -(base_ascent + gap + ruby_descent),
            base_ascent + gap + ruby_descent + ruby_ascent,
            base_descent,
        ),
        RubyPosition::Under => (
            base_descent + gap + ruby_ascent,
            base_ascent,
            base_descent + gap + ruby_ascent + ruby_descent,
        ),
    };
    for rr in &mut ruby_runs {
        rr.y_offset_pt = ruby_y;
    }

    HorizontalRubyBox {
        base_runs,
        ruby_runs,
        width_pt: box_w,
        ascent_pt,
        descent_pt,
        base_start_x_pt,
        base_width_pt,
        ruby_start_x_pt,
        ruby_width_pt,
        position: ruby.position,
        align: ruby.align,
    }
}
