use super::{Message, PASTE, Reader};
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, clipped, label, muted, scroll, small, symbol, symbol_button, text_button,
    wrapped,
};
use crate::view::list::number;
use crate::view::side::field_style;
use iced::futures::channel::mpsc::UnboundedSender;
use iced::widget::{Id, column, container, row, space, text_editor};
use iced::{Center, Fill, Task};
use quill_import::ENDINGS;
use quill_mate::lore::{Lore, Source};
use std::path::{Path, PathBuf};

const ABOUT: &str = "Choose or paste a text that tells about the world of this book. The program \
                     reads it on this computer and proposes characters, places, storylines and \
                     ideas. Only what stands in the text is taken. Nothing gets into the book \
                     before it was looked through.";
const ROWS: f32 = 5.0;
const WIDTH: f32 = 54.0;
const MOST: usize = 40;

pub fn pick(start: PathBuf) -> Task<app::Message> {
    let dialog = rfd::AsyncFileDialog::new()
        .set_directory(start)
        .set_title("Texts about the world of the book")
        .add_filter("Texts", &ENDINGS);
    let chosen = async move {
        let files = dialog.pick_files().await.unwrap_or_default();
        files.iter().map(|file| file.path().to_owned()).collect()
    };
    Task::perform(chosen, |paths| app::Message::Lore(Message::Picked(paths)))
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn source(path: &Path) -> Result<Source, String> {
    let name = name_of(path);
    match quill_import::open(path) {
        Ok(paper) => Ok(Source {
            name: path
                .file_stem()
                .map_or(name, |own| own.to_string_lossy().into_owned()),
            text: paper.page(),
        }),
        Err(trouble) => Err(trouble.words(&name)),
    }
}

pub fn read(paths: Vec<PathBuf>, number: u64, news: UnboundedSender<app::Message>) {
    std::thread::spawn(move || {
        let files = paths.iter().take(MOST).map(|path| source(path)).collect();
        let _ = news.unbounded_send(app::Message::Lore(Message::Got(number, files)));
    });
}

impl Reader {
    pub(super) fn take_files(&mut self, files: Vec<Result<Source, String>>) {
        let mut refused = Vec::new();
        for file in files {
            match file {
                Ok(source) if self.texts.iter().any(|(own, _)| *own == source) => {}
                Ok(source) => {
                    let words = Lore::words(std::slice::from_ref(&source));
                    self.texts.push((source, words));
                }
                Err(why) => refused.push(why),
            }
        }
        self.trouble = (!refused.is_empty()).then(|| refused.join(" "));
        self.count();
    }
}

impl App {
    fn text_row<'a>(&'a self, place: usize, source: &'a Source, words: usize) -> Element<'a> {
        let style = self.style;
        let words = format!("{} words", number(words));
        let drop = Some(app::Message::Lore(Message::Drop(place)));
        let drop = symbol_button(style, "x", "Leave this text out", false, drop);
        row![
            symbol("file-text", 16.0, style.muted),
            clipped(label(style, source.name.as_str())),
            small(style, words),
            drop
        ]
        .spacing(8)
        .align_y(Center)
        .height(style.size * 2.4)
        .into()
    }

    pub(super) fn lore_notice(&self) -> Element<'_> {
        let style = self.style;
        let lack = self.partner.lack(&self.settings);
        let text = match (&self.reader.trouble, lack) {
            (Some(trouble), _) => trouble.clone(),
            (None, Some(lack)) => format!(
                "{lack} Without one, only what stands under headings and in lists can be sorted."
            ),
            (None, None) => String::new(),
        };
        let text = wrapped(style, text)
            .size(style.size * SMALL)
            .color(style.warning);
        container(text)
            .width(Fill)
            .height(style.size * SMALL * 2.8)
            .clip(true)
            .into()
    }

    pub(super) fn lore_choose(&self) -> Element<'_> {
        let style = self.style;
        let reader = &self.reader;
        let about = wrapped(style, ABOUT).color(style.muted);
        let paste = text_editor(reader.paste.content())
            .id(Id::new(PASTE))
            .placeholder("Paste the text here")
            .size(style.size)
            .font(style.font)
            .padding([8, 12])
            .height(Fill)
            .on_action(|action| app::Message::Lore(Message::Pasted(action)))
            .style(move |_, status| field_style(style, status, false));
        let files = Some(app::Message::Lore(Message::Files));
        let files = row![
            text_button(style, "Choose files \u{2026}", Look::Outlined, files),
            small(style, "TXT, Markdown, HTML, DOCX and ODT"),
        ];
        let list: Element = if reader.texts.is_empty() {
            muted(style, "No files yet").into()
        } else {
            let rows = reader.texts.iter().enumerate();
            let rows = rows.map(|(place, (source, words))| self.text_row(place, source, *words));
            scroll(style, column(rows)).width(Fill).height(Fill).into()
        };
        let list = container(list).height(style.size * 2.4 * ROWS).width(Fill);
        let parts = column![
            about,
            paste,
            files.spacing(10).align_y(Center),
            list,
            self.lore_notice(),
        ];
        let parts = parts.spacing(12).max_width(style.size * WIDTH);
        container(parts)
            .center_x(Fill)
            .height(Fill)
            .padding([20, 24])
            .into()
    }

    pub(super) fn lore_choose_foot(&self) -> Element<'_> {
        let style = self.style;
        let sum = self.reader.sum;
        let words = number(sum.words);
        let count = match sum.texts {
            0 => String::new(),
            1 => format!("1 text, {words} words"),
            many => format!("{many} texts, {words} words"),
        };
        let has_text = sum.texts > 0;
        let has_model = self.partner.mind(&self.settings).is_some();
        let read = |has_model: bool| Some(app::Message::Lore(Message::Read(has_model)));
        let models = app::Message::Play(crate::play::Message::Minds);
        row![
            container(muted(style, count)).width(Fill),
            text_button(style, "Models \u{2026}", Look::Flat, Some(models)),
            space().width(4),
            text_button(
                style,
                "Only headings and lists",
                Look::Outlined,
                read(false).filter(|_| has_text)
            ),
            text_button(
                style,
                "Read it",
                Look::Primary,
                read(true).filter(|_| has_text && has_model)
            ),
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    }
}
