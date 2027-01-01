use super::seat::{Seat, Tab};
use super::{Partner, minds};
use crate::app::popup::Popup;
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, check, choice, clipped, input, label, muted, named, text_button, wrapped,
};
use crate::settings::Settings;
use crate::view::popups::{sheet, title};
use iced::widget::{Column, Id, column, container, row, space};
use iced::{Center, Fill, Right, Task};
use quill_book::{Book, By};
use quill_local::{Account, Ai, Mind, Partner as Program, Who};
use quill_mate::{Home, Job, Pen, is_fine_line};

const ROOM: f32 = 13.0;
const LINE: &str = "line for a scene";
const KEPT: &str = "No model outside is asked for this book, and nothing of it is sent. For other \
                    books the choice under \u{201c}Who writes\u{201d} stays as it is.";
const ABOUT: &str = "They write the story with an account of their own, and what they get leaves \
                     this computer. Intimate and gory scenes are told by a model on this computer \
                     and are not sent.";
const WALLED: &str = "The open book stays on this computer, so none of these programs is asked. \
                      The switch is under \u{201c}How this book is written\u{201d}.";
const INSTEAD: &str = "A program with an account gets this sentence in place of the scene, and \
                       nothing of the scene itself. The model on this computer writes it. Left \
                       empty, it is written anew.";
const UNFIT: &str = "This sentence would be held back as well. A plain remark is sent instead.";

#[derive(Clone, Debug)]
pub enum Message {
    Check(Program),
    SignIn(Program),
    Choose(Program),
    Agree(Program),
    Leave,
    Model(Program, Option<String>),
    Keep(bool),
    Line(u32),
    Type(String),
    KeepLine,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Writers {
    pub mind: Option<Mind>,
    pub judge: Option<Mind>,
    pub program: Option<Who>,
}

impl Writers {
    pub fn is_empty(&self) -> bool {
        self.mind.is_none() && self.program.is_none()
    }

    pub fn pen(&self) -> Pen {
        match (&self.program, self.mind) {
            (None, _) => Pen::Own,
            (Some(_), Some(_)) => Pen::Both,
            (Some(_), None) => Pen::Hosted,
        }
    }

    pub fn of(&self, job: Job, can_leave: bool) -> Option<Who> {
        let mind = if job == Job::Check {
            self.judge
        } else {
            self.mind
        };
        let own = mind.map(|mind| Who::Own { mind });
        self.program.clone().filter(|_| can_leave).or(own)
    }
}

impl Partner {
    pub fn writers(&self, settings: &Settings, book: &Book) -> Writers {
        let chosen = settings.program.filter(|_| !book.is_private);
        let chosen = chosen.filter(|own| settings.agreed.contains(own));
        let program = chosen.map(|partner| Who::Hosted {
            partner,
            model: settings.models.get(&partner).cloned(),
        });
        let is_fine = self.has_program || program.is_none();
        Writers {
            mind: minds::ready(&self.states, settings).filter(|_| is_fine),
            judge: minds::judge(&self.states, settings).filter(|_| is_fine),
            program,
        }
    }

    pub(super) fn find_programs(&mut self, settings: &Settings, book: Option<&Book>) {
        self.accounts.find();
        let known = self.accounts.read();
        let chosen = settings.program.filter(|own| settings.agreed.contains(own));
        let chosen = chosen.filter(|own| known[*own as usize].account == Account::Unknown);
        if let Some(program) = chosen {
            let _ = self.accounts.look(program, book);
        }
    }
}

fn told(ai: &Ai) -> String {
    match &ai.account {
        _ if ai.is_signing_in => "Go on in the terminal".into(),
        _ if ai.is_looking => "Is asked for the account \u{2026}".into(),
        Account::Unknown => "Installed. Not asked yet whether you are signed in".into(),
        Account::Missing => "Not installed".into(),
        Account::Out => "Installed, not signed in".into(),
        Account::In(name) if name.is_empty() => "Signed in".into(),
        Account::In(name) => format!("Signed in as {name}"),
    }
}

fn hosted(message: Message) -> app::Message {
    app::Message::Play(super::Message::Hosted(message))
}

impl App {
    pub(crate) fn writers(&self) -> Writers {
        let project = self.project.as_ref();
        let own = project.map(|project| self.partner.writers(&self.settings, &project.book));
        own.unwrap_or_default()
    }

    pub(crate) fn has_writer(&self) -> bool {
        !self.writers().is_empty()
    }

    fn is_kept_here(&self) -> bool {
        let project = self.project.as_ref();
        project.is_some_and(|project| project.book.is_private)
    }

    pub(super) fn play_hosted(&mut self, message: Message) -> Task<app::Message> {
        let book = self.project.as_ref().map(|project| &project.book);
        let accounts = &self.partner.accounts;
        match message {
            Message::Check(program) => {
                self.partner.refused = accounts.look(program, book).err();
            }
            Message::SignIn(program) => {
                self.partner.refused = accounts.sign_in(program, book).err();
            }
            Message::Choose(program) if !self.settings.agreed.contains(&program) => {
                return self.open_popup(Popup::Agree(program));
            }
            Message::Choose(program) => self.settings.program = Some(program),
            Message::Leave => self.settings.program = None,
            Message::Agree(program) => {
                if !self.settings.agreed.contains(&program) {
                    self.settings.agreed.push(program);
                }
                self.settings.program = Some(program);
                return self.open_popup(Popup::Minds);
            }
            Message::Model(program, Some(model)) => {
                self.settings.models.insert(program, model);
            }
            Message::Model(program, None) => {
                self.settings.models.remove(&program);
            }
            Message::Keep(is_private) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.is_private = is_private);
                    self.partner.line.keep_to(&project.book);
                }
            }
            Message::Line(id) => {
                let piece = book.and_then(|book| Some(&book.pieces[book.place_of(id)?]));
                let line = piece.map(|piece| piece.neutral.clone());
                return self.open_popup(Popup::Line(id, line.unwrap_or_default()));
            }
            Message::Type(text) => {
                if let Some(Popup::Line(_, line)) = &mut self.popup {
                    *line = text;
                }
            }
            Message::KeepLine => {
                let (Some(project), Some(Popup::Line(id, line))) =
                    (&mut self.project, self.popup.take())
                else {
                    return Task::none();
                };
                project.set(|book| book.set_neutral(id, &line));
            }
        }
        Task::none()
    }

    fn program_buttons(&self, program: Program, ai: &Ai) -> Element<'_> {
        let style = self.style;
        let is_free = !self.is_kept_here();
        let button = |name: &'static str, look: Look, message: Option<Message>| {
            text_button(style, name, look, message.filter(|_| is_free).map(hosted))
        };
        let is_open = !ai.is_looking && !ai.is_signing_in;
        let sign_in = is_open.then_some(Message::SignIn(program));
        let is_used = self.settings.program == Some(program);
        let first = match ai.account {
            _ if is_used => button("Turn off", Look::Outlined, Some(Message::Leave)),
            Account::Missing => button("Get it", Look::Outlined, sign_in),
            Account::Out => button("Sign in", Look::Primary, sign_in),
            Account::Unknown => {
                let check = is_open.then_some(Message::Check(program));
                button("Check", Look::Outlined, check)
            }
            Account::In(_) => button("Choose", Look::Outlined, Some(Message::Choose(program))),
        };
        let is_in = matches!(ai.account, Account::In(_)) && is_free;
        let models: Element = if is_in && !ai.models.is_empty() {
            let mut models = vec![named(None, "Its own choice")];
            let known = ai.models.iter();
            models.extend(known.map(|own| named(Some(own.id.clone()), own.name.clone())));
            let chosen = self.settings.models.get(&program).cloned();
            let chosen = models.iter().find(|own| own.0 == chosen).cloned();
            choice(style, models, chosen, move |own| {
                hosted(Message::Model(program, own.0))
            })
        } else {
            space().into()
        };
        let models = container(models).center_y(style.size * 1.3 + 14.0);
        let parts = column![models, container(first).align_right(Fill)];
        container(parts.spacing(4))
            .width(style.size * ROOM)
            .align_x(Right)
            .into()
    }

    fn program_row(&self, program: Program, ai: &Ai) -> Element<'_> {
        let style = self.style;
        let about = match program {
            Program::Gemini => "From Google, by the program \u{201c}agy\u{201d} (Antigravity)",
            Program::Claude => "From Anthropic, by the program \u{201c}claude\u{201d}",
            Program::Grok => "From xAI, by the program \u{201c}grok\u{201d}",
        };
        let is_chosen = self.settings.program == Some(program);
        let (text, colour) = match (is_chosen, self.is_kept_here()) {
            (true, false) => (format!("Writes the answers. {}", told(ai)), style.text),
            (true, true) => ("Chosen, for other books".to_owned(), style.muted),
            (false, _) => (told(ai), style.muted),
        };
        let texts = column![
            label(style, program.name()).font(style.strong),
            muted(style, about).size(style.size * SMALL),
            wrapped(style, text).size(style.size * SMALL).color(colour),
        ];
        row![clipped(texts.spacing(2)), self.program_buttons(program, ai)]
            .spacing(10)
            .align_y(Center)
            .height(style.size * 5.6)
            .into()
    }

    pub(super) fn programs_part(&self, is_wide: bool) -> Column<'_, app::Message> {
        let style = self.style;
        let about = if self.is_kept_here() { WALLED } else { ABOUT };
        let mut parts = self.part_head("Programs with an account", about, is_wide);
        let known = self.partner.accounts.read();
        for (program, ai) in Program::ALL.into_iter().zip(&known) {
            parts = parts
                .push(crate::kit::line(style))
                .push(self.program_row(program, ai));
        }
        parts
    }

    pub(crate) fn agree_sheet(&self, program: Program) -> Element<'_> {
        let style = self.style;
        let (name, company) = (program.name(), program.company());
        let mind = minds::ready(&self.partner.states, &self.settings);
        let mind = mind.filter(|_| self.partner.has_program);
        let here = mind.map_or_else(
            || {
                "There is none. Scenes that stay here are not written, and no notes are taken \
                 from the text."
                    .to_owned()
            },
            |mind| {
                format!(
                    "{} writes the scenes that stay here. It also reads the text, takes the notes \
                     and checks the answers.",
                    mind.entry().name
                )
            },
        );
        let lines = [
            (
                "What is sent",
                "The newest text of the book (up to about 6000 words), a short account of what \
                 happened before, the characters, pages and points of the storyline that fit, and \
                 your wish. From the side chat: your question, the ones before it, passages of \
                 the book that fit to it, and the scratch pad if it is asked from one."
                    .to_owned(),
            ),
            (
                "What is not sent",
                "Intimate and gory scenes: one sentence stands for each of them, and the lock \
                 below the last turn of the scene shows and changes it. Characters and pages with \u{201c}Stays on \
                 this computer\u{201d}. Books with \u{201c}Keep this book on this \
                 computer\u{201d}. What a model on this computer answered in the side chat."
                    .to_owned(),
            ),
            (
                "To whom",
                format!(
                    "To {company}, by the program \u{201c}{}\u{201d} and the account that is \
                     signed in there. No key and no password is asked for or kept here.",
                    program.program()
                ),
            ),
            (
                "Rules and costs",
                format!(
                    "The rules, limits and prices of {company} apply. Their terms say how long \
                     they keep what was sent and what they use it for."
                ),
            ),
            ("The model here", here),
        ];
        let mut parts = column![title(style, "What leaves this computer")];
        for (name, text) in lines {
            let name = container(label(style, name)).width(style.size * 9.0);
            let text = container(wrapped(style, text)).width(Fill);
            parts = parts.push(row![name, text].spacing(12));
        }
        let agree = Some(hosted(Message::Agree(program)));
        let back = Some(app::Message::Play(super::Message::Minds));
        let buttons = row![
            text_button(style, "Cancel", Look::Outlined, back),
            text_button(style, format!("{name} writes"), Look::Primary, agree),
        ];
        parts = parts.push(container(buttons.spacing(8)).align_right(Fill));
        sheet(style, 620.0, parts)
    }

    pub(super) fn private_part(&self, is_private: bool) -> Element<'_> {
        let style = self.style;
        let name = "Keep this book on this computer";
        let own = check(style, name, is_private, |is_on| {
            hosted(Message::Keep(is_on))
        });
        let about = wrapped(style, KEPT)
            .size(style.size * SMALL)
            .color(style.muted);
        column![own, about].spacing(6).into()
    }

    pub(super) fn line_button<'a>(&self, id: u32) -> Element<'a> {
        let style = crate::kit::Style {
            text: self.style.muted,
            ..self.style
        };
        let hint = "This scene is not sent. See what is sent instead";
        crate::kit::sized_button(
            style,
            "lock",
            super::turn::TOOL,
            hint,
            false,
            Some(hosted(Message::Line(id))),
            iced::widget::tooltip::Position::Bottom,
        )
    }

    pub(crate) fn line_sheet<'a>(&'a self, line: &'a str) -> Element<'a> {
        let style = self.style;
        let faint = |text: &'a str| wrapped(style, text).size(style.size * SMALL);
        let is_fine = line.trim().is_empty() || is_fine_line(line);
        let warning = faint(if is_fine { "" } else { UNFIT }).color(style.warning);
        let field = input(
            style,
            Id::new(LINE),
            "They spend the night together.",
            line,
            |text| hosted(Message::Type(text)),
        );
        let keep = hosted(Message::KeepLine);
        let buttons = row![
            container(warning).width(Fill),
            text_button(style, "Cancel", Look::Outlined, Some(app::Message::Close)),
            text_button(style, "Keep", Look::Primary, Some(keep.clone())),
        ];
        let parts = column![
            title(style, "What is sent in place of the scene"),
            faint(INSTEAD).color(style.muted),
            field.on_submit(keep),
            buttons.spacing(8).align_y(Center).height(style.size * 3.4),
        ];
        sheet(style, 520.0, parts)
    }

    pub(super) fn next_place(&self, project: &Project, seat: &Seat, tab: Tab) -> Option<String> {
        let program = self.settings.program?;
        let writers = self.partner.writers(&self.settings, &project.book);
        let is_out = writers.program.is_some() && seat.home_of(project, tab).is_none();
        if is_out {
            return Some(format!("Next: {}, leaves this computer", program.name()));
        }
        writers.mind.map(|_| "Next: on this computer".into())
    }

    pub(super) fn next_writer(&self, project: &Project, seat: &Seat, tab: Tab) -> String {
        let writers = self.partner.writers(&self.settings, &project.book);
        let name = writers.mind.map(|mind| mind.entry().name);
        let here = |why: &str| match name {
            Some(name) => format!("{name}, on this computer{why}"),
            None => format!("No model on this computer{why}"),
        };
        let Some(program) = &writers.program else {
            let is_kept = project.book.is_private && self.settings.program.is_some();
            return here(if is_kept {
                ": this book stays here"
            } else {
                ""
            });
        };
        let program = program.name();
        match seat.home_of(project, tab) {
            None => format!("{program}: the text leaves this computer"),
            Some(Home::Scene) => here(": this scene is not sent"),
            Some(Home::Language) => here(": with adult stories on, only English is sent"),
            Some(Home::Declined) => here(&format!(": {program} declined, so this stays here")),
        }
    }
}

pub(super) fn is_closed(piece: &quill_book::Piece) -> bool {
    !piece.neutral.is_empty()
}

pub(crate) fn here_check<'a>(
    style: crate::kit::Style,
    is_local: bool,
    change: impl Fn(bool) -> app::Message + 'a,
) -> Element<'a> {
    let hint = "Nothing of this page is sent to a program with an account. What the story itself \
                tells about it is part of the text.";
    let own = check(style, "Stays on this computer", is_local, change);
    crate::kit::hinted(style, own, hint, iced::widget::tooltip::Position::Top)
}

pub(super) fn last_question(project: &Project, seat: &Seat) -> String {
    let pieces = project.book.leaf(seat.talk_desk());
    let last = pieces.last().filter(|piece| piece.by == By::Writer);
    last.map(|piece| piece.text.clone()).unwrap_or_default()
}
