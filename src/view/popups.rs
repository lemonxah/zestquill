use crate::app::command::Command;
use crate::app::popup::{Item, NO_GENRE, Named, New, Popup, SHOWN, Seek, Target, line_id};
use crate::app::project::Project;
use crate::app::{App, FOUND, Line, Message};
use crate::kit::{
    Element, Look, SMALL, Style, check, choice, clipped, ended, ended_small, fade, filled, heading,
    input, label, line, muted, raised, row_button, scroll, small, symbol, symbol_button,
    text_button, wrapped,
};
use crate::look::Shade;
use crate::proof::{Act as Check, Fact, WIKIPEDIA};
use crate::settings::short_path;
use crate::spelling::Act;
use crate::symbols;
use iced::widget::{Column, column, container, mouse_area, opaque, pin, row, space, stack, svg};
use iced::{Center, Color, Fill, Point};
use quill_book::Quotes;
use quill_book::files::Version;
use quill_book::find::What;
use quill_book::genre::GUIDES;
use quill_spell::Kind;

const MENU: f32 = 250.0;

fn told(name: &str) -> String {
    let mut parts = name.splitn(3, ' ');
    let (day, time, why) = (parts.next(), parts.next(), parts.next());
    let time = time.map(|time| time.get(..5).unwrap_or(time).replace('-', ":"));
    let why = why.map(|why| why.replace('-', " "));
    let parts = [day.map(str::to_owned), time, why];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

const PAGE_SITE: &str = "https://github.com/lemonxah/zestquill";

pub fn menu_row(style: Style) -> f32 {
    (style.size * 2.1).round()
}

pub fn found_row(style: Style) -> f32 {
    (style.size * 3.2).round()
}

fn do_it(command: Command) -> Option<Message> {
    Some(Message::Do(command))
}

pub fn title<'a>(style: Style, text: &'a str) -> Element<'a> {
    let close = symbol_button(style, "x", "Close (Escape)", false, Some(Message::Close));
    row![heading(style, text), space().width(Fill), close]
        .align_y(Center)
        .into()
}

pub fn sheet<'a>(style: Style, width: f32, parts: Column<'a, Message>) -> Element<'a> {
    let width = width * style.size / 14.0;
    container(parts.spacing(12))
        .padding(18)
        .width(width)
        .style(move |_| raised(style))
        .into()
}

pub fn line_of<'a>(style: Style, name: &'a str, content: impl Into<Element<'a>>) -> Element<'a> {
    let name = container(label(style, name)).width(style.size * 11.0);
    row![name, container(content).width(Fill)]
        .align_y(Center)
        .spacing(12)
        .into()
}

fn symbol_of(what: &What) -> &'static str {
    match what {
        What::Chapter(_) => "book-open",
        What::Text(..) => "file-text",
        What::Card(_) => "user",
        What::Note(_) => "notebook",
        What::Point(_) => "git-branch",
        What::Thought(_) => "lightbulb",
        What::Chat(..) => "message",
    }
}

impl App {
    pub(super) fn popup<'a>(&'a self, popup: &'a Popup) -> Element<'a> {
        let style = self.style;
        let (content, from_top) = match popup {
            Popup::Menu(target, at) => return self.menu(target, *at),
            Popup::Seek(seek) => (self.seek_sheet(seek), Some(70.0)),
            Popup::New(new) => (self.new_sheet(new), None),
            Popup::Thought(text) => (self.thought_sheet(text), Some(120.0)),
            Popup::Name(named, text) => (self.name_sheet(named, text), Some(120.0)),
            Popup::Settings(size) => (self.settings_sheet(*size), None),
            Popup::About => (self.about_sheet(), None),
            Popup::Way => (self.way_sheet(), None),
            Popup::Ages => (self.ages_sheet(), None),
            Popup::Avoid => (self.avoid_sheet(), None),
            Popup::Minds => (self.minds_sheet(), None),
            Popup::Agree(program) => (self.agree_sheet(*program), None),
            Popup::Line(_, line) => (self.line_sheet(line), Some(120.0)),
            Popup::Again(ids, wish) => (self.again_sheet(ids, wish), None),
            Popup::Facts => (self.facts_sheet(), None),
            Popup::Entries => (self.entries_sheet(), None),
            Popup::Both(both) => (self.both_sheet(both), None),
            Popup::Versions(versions) => (self.versions_sheet(versions.as_deref()), None),
            Popup::Unsaved(error) => (self.unsaved_sheet(error), None),
            Popup::Trash(folder, title) => (
                self.trash_sheet(title, Command::Trash(folder.clone())),
                None,
            ),
        };
        let place = container(opaque(content)).center_x(Fill).padding(20);
        let place = match from_top {
            Some(top) => column![space().height(top), place].into(),
            None => Element::from(place.center_y(Fill)),
        };
        let shade = fade(Color::BLACK, if style.is_dark { 0.45 } else { 0.25 });
        let behind = container(space())
            .width(Fill)
            .height(Fill)
            .style(move |_| filled(shade));
        let behind = opaque(mouse_area(behind).on_press(Message::Close));
        stack![behind, place].into()
    }

    fn menu(&self, target: &Target, at: Point) -> Element<'_> {
        let style = self.style;
        let items = self.items(target);
        let (width, height) = (MENU * style.size / 14.0, menu_row(style));
        let whole = items.len() as f32 * height + 22.0;
        let room = self.size_of(self.popup_at);
        let x = at.x.min(room.width - width - 6.0).max(6.0);
        let y = at.y.min(room.height - whole - 6.0).max(6.0);
        let mut parts = column![];
        for (row, item) in items.into_iter().enumerate() {
            if item.is_apart {
                parts = parts.push(container(line(style)).padding([4, 6]));
            }
            parts = parts.push(menu_item(style, item, height, self.menu_row == Some(row)));
        }
        let most = room.height - 12.0;
        let parts: Element = if whole > most {
            scroll(style, parts).height(most - 10.0).into()
        } else {
            parts.into()
        };
        let card = container(parts)
            .padding(5)
            .width(width)
            .style(move |_| raised(style));
        let behind = mouse_area(space().width(Fill).height(Fill))
            .on_press(Message::Close)
            .on_right_press(Message::Close);
        let card = pin(opaque(card)).x(x).y(y).width(Fill).height(Fill);
        stack![opaque(behind), card].into()
    }

    fn new_sheet<'a>(&'a self, new: &'a New) -> Element<'a> {
        let style = self.style;
        let make = || Message::Do(Command::MakeBook);
        let own = input(
            style,
            line_id(Line::Title),
            "New book",
            &new.title,
            |text| Message::Type(Line::Title, text),
        );
        let author = input(
            style,
            line_id(Line::Author),
            "The name on the title page",
            &new.author,
            |text| Message::Type(Line::Author, text),
        );
        let mut genres = vec![NO_GENRE.to_owned()];
        genres.extend(GUIDES.iter().map(|(name, _)| (*name).to_owned()));
        let genre = if new.genre.is_empty() {
            NO_GENRE
        } else {
            &new.genre
        };
        let genre = choice(style, genres, Some(genre.to_owned()), |name| {
            Message::Type(Line::Genre, name)
        });
        let lore = check(style, "A text about its world", new.is_lore, |is_on| {
            Message::Lore(crate::lore::Message::Begin(is_on))
        });
        let home = self.settings.home(&self.dirs);
        let place = format!("A folder of its own in {}", short_path(&home));
        let place = ended_small(style, &place, style.muted);
        let buttons = row![
            text_button(style, "Cancel", Look::Outlined, Some(Message::Close)),
            text_button(style, "Create", Look::Primary, Some(make())),
        ];
        let parts = column![
            title(style, "New book"),
            line_of(style, "Title", own.on_submit(make())),
            line_of(style, "Author", author.on_submit(make())),
            line_of(style, "Genre", genre),
            line_of(style, "Written as", self.mode_row(new.mode)),
            line_of(style, "Begins with", lore),
            place,
            container(buttons.spacing(8)).align_right(Fill),
        ];
        sheet(style, 480.0, parts)
    }

    fn seek_sheet<'a>(&'a self, seek: &'a Seek) -> Element<'a> {
        let style = self.style;
        let hint = "Chapters, text, characters, pages, points, ideas";
        let words = input(style, line_id(Line::Seek), hint, &seek.words, |text| {
            Message::Type(Line::Seek, text)
        })
        .on_submit(Message::Do(Command::Pick(usize::MAX)));
        let height = found_row(style);
        let rows = seek.found.iter().enumerate().map(|(place, found)| {
            let is_chosen = place == seek.at;
            let colour = if is_chosen {
                style.selection_text
            } else {
                style.text
            };
            let first = label(style, found.title.as_str()).color(colour);
            let second = label(style, found.line.as_str())
                .size(style.size * SMALL)
                .color(fade(colour, 0.65));
            let sign = symbol(symbol_of(&found.what), 16.0, fade(colour, 0.8));
            let content = row![sign, clipped(column![first, second])]
                .spacing(10)
                .align_y(Center)
                .height(Fill);
            row_button(style, content, is_chosen, Message::Do(Command::Pick(place)))
                .height(height)
                .into()
        });
        let list = scroll(style, column(rows))
            .id(FOUND)
            .height(height * SHOWN as f32);
        let count = match (seek.words.trim().is_empty(), seek.found.len()) {
            (true, _) => String::new(),
            (false, 0) => "Nothing found".into(),
            (false, count) => format!("{count} found"),
        };
        let parts = column![words, list, small(style, count)];
        sheet(style, 560.0, parts)
    }

    fn thought_sheet<'a>(&'a self, text: &'a str) -> Element<'a> {
        let style = self.style;
        let id = line_id(Line::Thought);
        let field = input(style, id, "One line, Enter keeps it", text, |text| {
            Message::Type(Line::Thought, text)
        });
        let field = field.on_submit(Message::Do(Command::KeepThought));
        sheet(style, 560.0, column![title(style, "Keep an idea"), field])
    }

    fn name_sheet<'a>(&'a self, named: &Named, text: &'a str) -> Element<'a> {
        let style = self.style;
        let (own, hint) = match named {
            Named::Chapter(_) => ("Title of the chapter", "It may stay empty"),
            Named::Pad(_) => ("Name of the scratch pad", ""),
            Named::Book(_) => ("Title of the book", ""),
            Named::Chat(_) => ("Title of the side chat", ""),
        };
        let field = input(style, line_id(Line::Name), hint, text, |text| {
            Message::Type(Line::Name, text)
        });
        let field = field.on_submit(Message::Do(Command::TakeName));
        let buttons = row![
            text_button(style, "Cancel", Look::Outlined, Some(Message::Close)),
            text_button(style, "Rename", Look::Primary, do_it(Command::TakeName)),
        ];
        let buttons = container(buttons.spacing(8)).align_right(Fill);
        sheet(style, 460.0, column![title(style, own), field, buttons])
    }

    fn settings_sheet(&self, size: f32) -> Element<'_> {
        let style = Style { size, ..self.style };
        let own = &self.settings;
        let button = |name: &'static str, is_on: bool, message: Message| {
            let look = if is_on {
                Look::Selected
            } else {
                Look::Outlined
            };
            text_button(style, name, look, Some(message))
        };
        let shades = Shade::ALL.map(|shade| {
            let is_on = own.shade == shade;
            button(shade.name(), is_on, Message::Shade(shade)).into()
        });
        let step = |text: String, less: Message, more: Message| {
            row![
                symbol_button(style, "minus", "Smaller", false, Some(less)),
                container(label(style, text)).center_x(size * 5.0),
                symbol_button(style, "plus", "Larger", false, Some(more)),
            ]
            .align_y(Center)
        };
        let texts = step(
            format!("{:.0}", own.text_size),
            Message::TextSize(own.text_size - 1.0),
            Message::TextSize(own.text_size + 1.0),
        );
        let pages = step(
            format!("{:.0} %", own.page_size * 100.0),
            Message::Do(Command::Zoom(-1)),
            Message::Do(Command::Zoom(1)),
        );
        let dress = |is_manuscript: bool| {
            let is_same = own.is_manuscript == is_manuscript;
            if is_same {
                Message::Nothing
            } else {
                Message::Do(Command::Dress)
            }
        };
        let dresses = row![
            button("Book", !own.is_manuscript, dress(false)),
            button("Manuscript", own.is_manuscript, dress(true)),
        ];
        let switch = Message::Do(Command::Spell(Act::Switch));
        let switch = button("Mark unknown words", own.has_spelling, switch);
        let look_up = Message::Do(Command::Check(Check::Facts(Fact::Switch)));
        let look_up = button(WIKIPEDIA, own.is_looking_up, look_up);
        let author = input(style, line_id(Line::Author), "", &own.author, |text| {
            Message::Type(Line::Author, text)
        });
        let home = short_path(&own.home(&self.dirs));
        let choose = text_button(style, "Choose", Look::Outlined, do_it(Command::ChooseHome));
        let home = row![ended(style, &home, style.muted), choose]
            .spacing(8)
            .align_y(Center);
        let about = text_button(style, "About", Look::Flat, do_it(Command::About));
        let parts = column![
            title(style, "Settings"),
            line_of(style, "Colours", row(shades).spacing(6)),
            line_of(style, "Size of the texts", texts),
            line_of(style, "Size of the page", pages),
            line_of(style, "Look of the page", dresses.spacing(6)),
            line_of(style, "Spelling", switch),
            line_of(style, "English of this book", self.kinds_row(style)),
            line_of(style, "New quotation marks", self.quotes_row(style)),
            line_of(style, "Facts", look_up),
            line_of(style, "Your name", author),
            line_of(style, "New books go to", home),
            container(about).align_right(Fill),
        ];
        sheet(style, 560.0, parts)
    }

    fn kinds_row(&self, style: Style) -> Element<'_> {
        let kind = self.project.as_ref().and_then(Project::spelling_kind);
        let kinds = Kind::ALL.into_iter().map(|own| {
            let choose = do_it(Command::Spell(Act::Kind(own)));
            let choose = choose.filter(|_| self.has_spelling());
            let look = if kind == Some(own) {
                Look::Selected
            } else {
                Look::Outlined
            };
            text_button(style, own.name(), look, choose).into()
        });
        row(kinds).spacing(6).into()
    }

    fn quotes_row(&self, style: Style) -> Element<'_> {
        let all = Quotes::ALL.into_iter().map(|own| {
            let is_chosen = self.settings.quotes == own;
            let look = if is_chosen {
                Look::Selected
            } else {
                Look::Outlined
            };
            let choose = do_it(Command::Quotes(own));
            text_button(style, own.name(), look, choose).into()
        });
        row(all).spacing(6).into()
    }

    fn about_sheet(&self) -> Element<'_> {
        let style = self.style;
        let logo = svg(symbols::logo()).width(300).height(96);
        let texts = [
            format!("Version {}", crate::VERSION),
            PAGE_SITE.into(),
            "Licence: MIT".into(),
            "Fonts: Libertinus Serif and Courier Prime, OFL 1.1".into(),
            "Symbols: Lucide, ISC".into(),
            "List of words: harper-core, Apache 2.0, and SCOWL".into(),
        ];
        let texts = column(texts.map(|text| small(style, text).into())).spacing(4);
        let parts = column![
            title(style, "About"),
            container(logo).center_x(Fill),
            texts.align_x(Center).width(Fill),
        ];
        sheet(style, 460.0, parts)
    }

    fn versions_sheet<'a>(&'a self, versions: Option<&'a [Version]>) -> Element<'a> {
        let style = self.style;
        let hint = "One version of every day is kept, and one before each larger deletion. \
                    When an old one is taken back, the present one goes into this list.";
        let rows: Element = match versions {
            None => muted(style, "Reading the list \u{2026}").into(),
            Some([]) => muted(style, "There is no earlier version yet.").into(),
            Some(all) => {
                let rows = all.iter().enumerate().map(|(place, version)| {
                    let back = do_it(Command::Restore(place));
                    let back = text_button(style, "Take back", Look::Outlined, back);
                    row![clipped(label(style, told(&version.name))), back]
                        .align_y(Center)
                        .padding([2, 12])
                        .into()
                });
                scroll(style, column(rows).spacing(4)).into()
            }
        };
        let parts = column![
            title(style, "Earlier versions"),
            wrapped(style, hint)
                .size(style.size * SMALL)
                .color(style.muted),
            container(rows).height(340),
        ];
        sheet(style, 520.0, parts)
    }

    fn unsaved_sheet<'a>(&'a self, error: &'a str) -> Element<'a> {
        let style = self.style;
        let text = "What was changed since it was saved last is lost if the program is closed \
                    now. A copy of the book without its pictures can be saved in another folder, \
                    for example on another disk.";
        let copy = do_it(Command::SaveCopy);
        let buttons = row![
            text_button(
                style,
                "Close without saving",
                Look::Danger,
                Some(Message::Leave)
            ),
            space().width(Fill),
            text_button(style, "Keep it open", Look::Outlined, Some(Message::Close)),
            text_button(style, "Save a copy", Look::Outlined, copy),
            text_button(style, "Try again", Look::Primary, Some(Message::Quit)),
        ];
        let parts = column![
            title(style, "The book could not be saved"),
            wrapped(style, error).color(style.danger),
            wrapped(style, text),
            buttons.spacing(8),
        ];
        sheet(style, 620.0, parts)
    }

    fn trash_sheet<'a>(&'a self, name: &'a str, trash: Command) -> Element<'a> {
        let style = self.style;
        let text = format!(
            "The folder of \u{201c}{name}\u{201d} with all its files goes to the trash of the \
             desktop. It can be taken back from there."
        );
        let buttons = row![
            text_button(style, "Cancel", Look::Outlined, Some(Message::Close)),
            text_button(style, "Move to the trash", Look::Danger, do_it(trash)),
        ];
        let parts = column![
            title(style, "Move this book to the trash?"),
            wrapped(style, text),
            container(buttons.spacing(8)).align_right(Fill),
        ];
        sheet(style, 460.0, parts)
    }
}

fn menu_item<'a>(style: Style, item: Item, height: f32, is_chosen: bool) -> Element<'a> {
    let is_possible = item.message.is_some();
    let amount = if is_possible { 1.0 } else { 0.4 };
    let colour = if item.symbol == "trash-2" {
        style.danger
    } else {
        style.text
    };
    let colour = fade(colour, amount);
    let sign = container(symbol(item.symbol, 15.0, fade(colour, 0.85))).width(24);
    let name = clipped(label(style, item.name).color(colour));
    let content = row![sign, name].align_y(Center).height(Fill);
    iced::widget::button(content)
        .padding([0, 8])
        .width(Fill)
        .height(height)
        .on_press_maybe(item.message)
        .style(move |_, status| {
            let look = if is_chosen {
                Look::Selected
            } else {
                Look::Flat
            };
            let mut own = crate::kit::button_style(style, look, status);
            own.text_color = colour;
            own
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::told;

    #[test]
    fn names_of_versions_are_readable() {
        assert_eq!(told("2026-12-31"), "2026-12-31");
        let name = "2026-12-31 21-12-50 before-a-deletion";
        assert_eq!(told(name), "2026-12-31, 21:12, before a deletion");
    }
}
