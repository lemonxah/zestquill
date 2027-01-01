use super::check::{Check, End};
use super::facts::{Fact, act};
use super::{Act, text_act};
use crate::app::App;
use crate::kit::{
    Element, Look, check, clipped, ended_small, ended_strong, input, line, row_button, scroll,
    small, symbol, text_button, wrapped,
};
use crate::pads::Paper;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Id, column, container, row};
use iced::{Center, Color, Fill, Padding, Right};
use quill_mate::{Claim, Claims, Stage, Verdict};

const PLACE: Padding = Padding {
    top: 4.0,
    right: 16.0,
    bottom: 4.0,
    left: 6.0,
};
const NONE: &str = "Nothing was found that can be looked up.";
const BARE: &str = "There is no model any more that could compare the articles.";

pub fn topic_id(paper: Paper, place: usize) -> Id {
    Id::from(format!("topic {paper:?} {place}"))
}

fn is_left_out(own: &Claim) -> bool {
    !own.is_on || own.topic.trim().is_empty()
}

fn state(own: &Claim, stage: Stage) -> &'static str {
    match (&own.verdict, stage) {
        (_, Stage::Naming | Stage::Choosing) => "",
        _ if is_left_out(own) => "left out",
        (Verdict::Agrees, _) => "agrees",
        (Verdict::Differs, _) => "differs",
        (Verdict::Silent | Verdict::Missing, _) => "not found",
        (Verdict::Failed(_), _) => "no answer",
        (Verdict::Open, Stage::Over) => "not compared",
        (Verdict::Open, _) => "waits",
    }
}

fn told(own: &Claim) -> String {
    match (&own.verdict, &own.page) {
        (Verdict::Agrees | Verdict::Differs, Some(page)) => {
            format!("{}: \u{201c}{}\u{201d}", page.title, own.says)
        }
        (Verdict::Silent, Some(page)) => {
            format!("{}: the article does not speak about it.", page.title)
        }
        (Verdict::Missing, _) => {
            format!("There is no article about \u{201c}{}\u{201d}.", own.topic)
        }
        (Verdict::Failed(why), _) => why.clone(),
        (_, Some(page)) => page.title.clone(),
        _ => own.topic.clone(),
    }
}

impl App {
    fn strip(&self, claims: &Claims) -> String {
        let site = self.site();
        match claims.stage() {
            Stage::Naming => "The model reads the text on this computer. Nothing is sent.".into(),
            Stage::Choosing => {
                format!("Only the ticked topics go to {site}, nothing else. Nothing was sent yet.")
            }
            Stage::Looking | Stage::Comparing => {
                format!("The ticked topics go to {site}, nothing else.")
            }
            Stage::Over if claims.all().is_empty() => String::new(),
            Stage::Over => "An article can be wrong as well. A press on it opens it.".into(),
        }
    }

    pub(super) fn claim_rows<'a>(
        &'a self,
        check: &'a Check,
        claims: &'a Claims,
        is_wide: bool,
    ) -> Element<'a> {
        let style = self.style;
        let note = match &check.end {
            End::Failed(why) => Some(why.as_str()),
            End::Bare => Some(BARE),
            _ if claims.stage() == Stage::Over && claims.all().is_empty() => Some(NONE),
            _ => None,
        };
        let mut rows = Column::new();
        rows = rows.push(note.map(|note| {
            let note = wrapped(style, note).color(style.muted);
            container(note).padding([10, 14])
        }));
        for (place, own) in &check.rows {
            let is_here = own.is_some();
            let claim = &claims.all()[*place];
            let stage = claims.stage();
            rows = rows.push(self.claim_row(check.paper, *place, claim, stage, is_here, is_wide));
        }
        let strip = small(style, self.strip(claims)).wrapping(Wrapping::WordOrGlyph);
        let lines = if is_wide { 1.0 } else { 2.0 };
        let strip = clipped(strip).height((style.size * 1.2 * lines).round());
        let strip = container(strip).padding([5, 14]);
        let rows = scroll(style, rows.width(Fill)).height(Fill);
        column![strip, line(style), rows].into()
    }

    fn claim_row<'a>(
        &'a self,
        paper: Paper,
        place: usize,
        own: &'a Claim,
        stage: Stage,
        is_here: bool,
        is_wide: bool,
    ) -> Element<'a> {
        let style = self.style;
        let is_choosing = stage == Stage::Choosing;
        let is_out = !is_choosing && is_left_out(own);
        let colour = if is_here && !is_out {
            style.text
        } else {
            style.muted
        };
        let lines = if is_wide { 2.0 } else { 3.0 };
        let high = (style.size * 1.3 * lines).round().max(style.size * 2.6);
        let wide = style.size * 6.5;
        let quote = format!("\u{201c}{}\u{201d}", own.quote.trim());
        let quote = ended_strong(style, &quote, colour);
        let said = small(style, state(own, stage)).color(self.tint(own));
        let said = container(said).width(wide).align_x(Right);
        let quote = row![quote, said].spacing(8).align_y(Center);
        let quote = row_button(style, quote, false, text_act(Act::Show(place)));
        let claim = if own.why.is_empty() {
            own.claim.as_str()
        } else {
            own.why.as_str()
        };
        let claim = ended_small(style, claim, style.muted);
        let second: Element = if is_choosing {
            let tick = check(style, "Topic", own.is_on, move |_| act(Fact::Tick(place)));
            let field = input(style, topic_id(paper, place), "", &own.topic, move |text| {
                act(Fact::Topic(place, text))
            });
            let field = field.on_submit(act(Fact::LookUp)).width(Fill);
            let tick = container(tick).width(wide);
            let parts = row![tick, field].spacing(8).align_y(Center);
            container(parts).padding([0, 8]).center_y(high).into()
        } else {
            let words = wrapped(style, told(own)).color(colour);
            let words = clipped(words).width(Fill).height(high);
            let sign = symbol("globe", 16.0, style.muted);
            let parts = row![sign, words].spacing(8).align_y(Center);
            let words: Element = match &own.page {
                Some(_) => row_button(style, parts, false, act(Fact::Link(place)))
                    .padding([0, 8])
                    .into(),
                None => container(parts).padding([0, 8]).into(),
            };
            let can_clear = own.verdict == Verdict::Differs;
            let clear = can_clear.then(|| {
                let clear = Some(text_act(Act::Fine(place)));
                text_button(style, "Not a mistake", Look::Outlined, clear)
            });
            let parts = row![words, clear].spacing(8).align_y(Center);
            container(parts).padding(Padding::default().right(8)).into()
        };
        let whole = column![quote, container(claim).padding([0, 8]), second];
        column![
            container(whole.spacing(3).width(Fill)).padding(PLACE),
            line(style)
        ]
        .into()
    }

    fn tint(&self, own: &Claim) -> Color {
        match own.verdict {
            Verdict::Agrees => self.style.success,
            Verdict::Differs => self.style.warning,
            _ => self.style.muted,
        }
    }

    pub(super) fn claims_head<'a>(&self, check: &Check, claims: &Claims) -> (Element<'a>, String) {
        let style = self.style;
        let close = |own: Act, name: &'static str| {
            text_button(style, name, Look::Outlined, Some(text_act(own)))
        };
        let button = match claims.stage() {
            Stage::Naming | Stage::Looking | Stage::Comparing => close(Act::Stop, "Stop"),
            Stage::Over => close(Act::Again, "Check again"),
            Stage::Choosing => {
                let can = !claims.topics().is_empty();
                let go = can.then(|| act(Fact::LookUp));
                text_button(style, "Look up", Look::Primary, go)
            }
        };
        let many = |wanted: &Verdict| {
            let all = check.rows.iter().map(|(place, _)| &claims.all()[*place]);
            all.filter(|own| own.verdict == *wanted).count()
        };
        let text = match (claims.stage(), check.rows.len()) {
            (Stage::Naming | Stage::Looking, _) => String::new(),
            (Stage::Choosing, _) => format!("{} chosen", claims.topics().len()),
            (_, 0) if check.has_ended() => "none found".into(),
            (_, 0) => String::new(),
            (stage, _) => match many(&Verdict::Differs) {
                0 if stage == Stage::Comparing => String::new(),
                1 => "1 differs".into(),
                many => format!("{many} differ"),
            },
        };
        (button.into(), text)
    }
}
