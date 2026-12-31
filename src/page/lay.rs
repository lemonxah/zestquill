use iced::advanced::graphics::text::cosmic_text::{
    Align, Attrs, Buffer, Color, Cursor, Family, FeatureTag, FontFeatures, FontSystem, LayoutRun,
    Metrics, Shaping, Style, Weight, Wrap,
};
use quill_book::pages::Para;
use std::ops::Range;
use std::sync::Arc;

const PAD: char = '\u{a0}';
const CAPS: usize = 3;
const NARROW: f32 = 40.0;
const FAR: f32 = 50_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Title,
    First,
    Text,
    Break,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub family: &'static str,
    pub size: f32,
    pub leading: f32,
    pub title: f32,
    pub indent: usize,
    pub is_first_indented: bool,
    pub is_justified: bool,
    pub has_caps: bool,
    pub ornament: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub line: usize,
    pub top: f32,
    pub height: f32,
    pub base: f32,
}

#[derive(Debug)]
pub struct Laid {
    pub buffer: Arc<Buffer>,
    pub height: f32,
    pub tint: Vec<Range<usize>>,
    pub role: Role,
    lead: usize,
    starts: Vec<usize>,
    length: usize,
    width: f32,
    is_centred: bool,
}

fn attributes(face: &Face) -> Attrs<'static> {
    Attrs::new().family(Family::Name(face.family))
}

fn caps(text: &str) -> usize {
    let mut words = 0;
    let mut was_space = true;
    for (at, letter) in text.char_indices() {
        if letter == '\n' || words == CAPS && letter.is_whitespace() {
            return at;
        }
        words += usize::from(was_space && !letter.is_whitespace());
        was_space = letter.is_whitespace();
    }
    text.len()
}

fn cuts(para: &Para, tint: &[Range<usize>], caps: usize) -> Vec<Range<usize>> {
    let mut cuts = vec![0, caps, para.shown.text.len()];
    cuts.extend(para.shown.runs.iter().map(|(range, _)| range.start));
    cuts.extend(tint.iter().flat_map(|range| [range.start, range.end]));
    cuts.retain(|cut| *cut <= para.shown.text.len());
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2).map(|pair| pair[0]..pair[1]).collect()
}

fn nearest(run: &LayoutRun, x: f32, is_last: bool) -> usize {
    let x = x.clamp(-FAR, FAR);
    let ends = run.glyphs.iter().flat_map(|glyph| {
        let (left, right) = if glyph.level.is_rtl() {
            (glyph.end, glyph.start)
        } else {
            (glyph.start, glyph.end)
        };
        [(glyph.x, left), (glyph.x + glyph.w, right)]
    });
    let far = |end: &(f32, usize)| (end.0 - x).abs();
    let near = ends.min_by(|one, two| far(one).total_cmp(&far(two)));
    let Some((_, index)) = near else {
        return 0;
    };
    let last = run.glyphs.iter().map(|glyph| glyph.end).max();
    if is_last || last != Some(index) {
        return index;
    }
    run.text[..index]
        .trim_end_matches(char::is_whitespace)
        .len()
}

impl Laid {
    pub fn new(
        fonts: &mut FontSystem,
        face: &Face,
        para: &Para,
        role: Role,
        width: f32,
        tint: Vec<Range<usize>>,
        colour: Color,
    ) -> Self {
        let size = if role == Role::Title {
            face.title
        } else {
            face.size
        };
        let leading = if role == Role::Title {
            1.25
        } else {
            face.leading
        };
        let metrics = Metrics::new(size, (size * leading).round());
        let mut buffer = Buffer::new_empty(metrics);
        let is_indented = role == Role::Text || role == Role::First && face.is_first_indented;
        let lead: String = if is_indented && !para.shown.text.is_empty() {
            std::iter::repeat_n(PAD, face.indent).collect()
        } else {
            String::new()
        };
        let base = attributes(face);
        let is_centred = matches!(role, Role::Title | Role::Break);
        let align = match role {
            Role::Title | Role::Break => Some(Align::Center),
            _ if face.is_justified => Some(Align::Justified),
            _ => None,
        };
        let text = para.shown.text.as_str();
        let caps = if role == Role::First && face.has_caps {
            caps(text)
        } else {
            0
        };
        let mut spans: Vec<(&str, Attrs)> = vec![(lead.as_str(), base.clone())];
        if role == Role::Break {
            spans.push((face.ornament, base.clone()));
        } else {
            for range in cuts(para, &tint, caps) {
                let mut own = base.clone();
                let run = para
                    .shown
                    .runs
                    .iter()
                    .find(|(run, _)| run.contains(&range.start));
                let look = run.map(|(_, look)| *look).unwrap_or_default();
                if look.is_italic {
                    own = own.style(Style::Italic);
                }
                if look.is_bold || role == Role::Title && face.has_caps {
                    own = own.weight(Weight::BOLD);
                }
                if tint.iter().any(|tint| tint.contains(&range.start)) {
                    own = own.color(colour);
                }
                if range.end <= caps {
                    let mut features = FontFeatures::new();
                    features.enable(FeatureTag::new(b"smcp"));
                    own = own.font_features(features);
                }
                spans.push((&text[range], own));
            }
        }
        buffer.set_wrap(fonts, Wrap::WordOrGlyph);
        buffer.set_size(fonts, Some(width.max(NARROW)), None);
        buffer.set_rich_text(fonts, spans, &base, Shaping::Advanced, align);
        buffer.shape_until_scroll(fonts, false);
        let runs = buffer.layout_runs();
        let height = runs.fold(0.0, |height: f32, run| {
            height.max(run.line_top + run.line_height)
        });
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
        Self {
            buffer: Arc::new(buffer),
            height: height.max(metrics.line_height),
            tint,
            role,
            lead: lead.len(),
            starts,
            length: text.len(),
            width,
            is_centred,
        }
    }

    fn cursor(&self, shown: usize) -> Cursor {
        if self.role == Role::Break {
            let end = self
                .buffer
                .lines
                .first()
                .map_or(0, |line| line.text().len());
            return Cursor::new(0, if shown == 0 { 0 } else { end });
        }
        let shown = shown.min(self.length);
        let line = self.starts.partition_point(|start| *start <= shown) - 1;
        let lead = if line == 0 { self.lead } else { 0 };
        Cursor::new(line, shown - self.starts[line] + lead)
    }

    fn shown(&self, cursor: Cursor) -> usize {
        if self.role == Role::Break {
            let half = self
                .buffer
                .lines
                .first()
                .map_or(0, |line| line.text().len())
                / 2;
            return if cursor.index > half { self.length } else { 0 };
        }
        let start = self.starts.get(cursor.line).copied().unwrap_or(0);
        let lead = if cursor.line == 0 { self.lead } else { 0 };
        (start + cursor.index.saturating_sub(lead)).min(self.length)
    }

    fn start_of(&self) -> f32 {
        if self.is_centred {
            self.width / 2.0
        } else {
            0.0
        }
    }

    pub fn caret(&self, shown: usize) -> (f32, Row) {
        let cursor = self.cursor(shown);
        let height = self.buffer.metrics().line_height;
        let mut best = None;
        let mut below = 0.0;
        for run in self.buffer.layout_runs() {
            let row = Row {
                line: run.line_i,
                top: run.line_top,
                height: run.line_height,
                base: run.line_y,
            };
            below = run.line_top + run.line_height;
            if run.line_i != cursor.line {
                continue;
            }
            let first = run.glyphs.iter().map(|glyph| glyph.start).min();
            if best.is_some() && first.is_none_or(|first| cursor.index < first) {
                break;
            }
            for glyph in run.glyphs {
                if (glyph.start..glyph.end).contains(&cursor.index) {
                    let part = (cursor.index - glyph.start) as f32;
                    let part = part / (glyph.end - glyph.start) as f32;
                    let part = if glyph.level.is_rtl() {
                        1.0 - part
                    } else {
                        part
                    };
                    return (glyph.x + glyph.w * part, row);
                }
            }
            let last = run.glyphs.iter().max_by_key(|glyph| glyph.end);
            let end = last.map_or(self.start_of(), |glyph| {
                glyph.x + if glyph.level.is_rtl() { 0.0 } else { glyph.w }
            });
            best = Some((end, row));
        }
        best.unwrap_or((
            self.start_of(),
            Row {
                line: cursor.line,
                top: (below - height).max(0.0),
                height,
                base: below,
            },
        ))
    }

    pub fn hit(&self, x: f32, y: f32) -> usize {
        if self.length == 0 {
            return 0;
        }
        let y = y.clamp(0.0, (self.height - 1.0).max(0.0));
        let runs: Vec<LayoutRun> = self.buffer.layout_runs().collect();
        let place = runs.iter().rposition(|run| run.line_top <= y).unwrap_or(0);
        let Some(run) = runs.get(place) else {
            return self.length;
        };
        let is_last = runs
            .get(place + 1)
            .is_none_or(|next| next.line_i != run.line_i);
        self.shown(Cursor::new(run.line_i, nearest(run, x, is_last)))
    }

    pub fn boxes(&self, range: Range<usize>, has_end: bool) -> Vec<(f32, f32, Row)> {
        let (from, until) = (self.cursor(range.start), self.cursor(range.end));
        let mut boxes = Vec::new();
        for run in self.buffer.layout_runs() {
            if run.line_i < from.line || run.line_i > until.line {
                continue;
            }
            let row = Row {
                line: run.line_i,
                top: run.line_top,
                height: run.line_height,
                base: run.line_y,
            };
            match run.highlight(from, until) {
                Some((x, wide)) if wide > 0.0 => boxes.push((x, wide, row)),
                None if run.glyphs.is_empty() => {
                    boxes.push((self.start_of(), row.height * 0.25, row));
                }
                _ => {}
            }
        }
        if has_end {
            let (x, row) = self.caret(range.end);
            boxes.push((x, row.height * 0.25, row));
        }
        boxes
    }
}
