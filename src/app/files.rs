use super::command::Command;
use super::popup::{Named, Popup};
use super::project::{Project, Section};
use super::{App, Message, PAGE, focus};
use crate::keeper::Keeper;
use crate::lore::Reader;
use crate::shelf::Shelf;
use iced::Task;
use quill_book::Book;
use quill_book::files::{ENDING, Store, Trouble, folder_for, pack, slug};
use std::path::{Path, PathBuf};
use std::process::Command as Program;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Open,
    Home,
    Pack(PathBuf),
    Copy,
    Export(String),
    Cover,
}

pub fn pick(ask: Ask, start: PathBuf) -> Task<Message> {
    let dialog = rfd::AsyncFileDialog::new().set_directory(&start);
    let asked = ask.clone();
    let chosen = async move {
        let chosen = match &asked {
            Ask::Open => {
                let dialog = dialog.set_title("Open a book");
                let dialog = dialog.add_filter("Books of zestquill", &[ENDING]);
                dialog.pick_file().await
            }
            Ask::Home => {
                let dialog = dialog.set_title("Folder for new books");
                dialog.pick_folder().await
            }
            Ask::Copy => {
                let dialog = dialog.set_title("Folder for a copy of the book");
                dialog.pick_folder().await
            }
            Ask::Pack(folder) => {
                let name = folder.file_name().unwrap_or_default().to_string_lossy();
                let dialog = dialog.set_title("Pack the book into one file");
                dialog
                    .set_file_name(format!("{name}.zip"))
                    .save_file()
                    .await
            }
            Ask::Export(name) => {
                let ending = name.rsplit('.').next().unwrap_or_default();
                let dialog = dialog.set_title("Export the book");
                let dialog = dialog.add_filter(ending.to_uppercase(), &[ending]);
                dialog.set_file_name(name).save_file().await
            }
            Ask::Cover => {
                let dialog = dialog.set_title("Picture for the cover");
                let dialog = dialog.add_filter("JPEG and PNG", &["jpg", "jpeg", "png"]);
                dialog.pick_file().await
            }
        };
        chosen.map(|file| file.path().to_owned())
    };
    Task::perform(chosen, move |path| Message::Picked(ask.clone(), path))
}

fn coded(path: &Path) -> String {
    let bytes = path.as_os_str().as_encoded_bytes().iter();
    bytes
        .map(|byte| match byte {
            b'/' | b'-' | b'_' | b'.' | b'~' => char::from(*byte).to_string(),
            byte if byte.is_ascii_alphanumeric() => char::from(*byte).to_string(),
            byte => format!("%{byte:02X}"),
        })
        .collect()
}

fn into_trash(folder: &Path, data_home: &Path) -> Result<(), String> {
    let trash = data_home.join("Trash");
    let (files, info) = (trash.join("files"), trash.join("info"));
    let told = |error: std::io::Error| error.to_string();
    std::fs::create_dir_all(&files).map_err(told)?;
    std::fs::create_dir_all(&info).map_err(told)?;
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let mut own = name.to_string();
    let mut count = 2;
    while files.join(&own).exists() || info.join(format!("{own}.trashinfo")).exists() {
        own = format!("{name} {count}");
        count += 1;
    }
    let path = coded(folder);
    let time = jiff::ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%S");
    let note = info.join(format!("{own}.trashinfo"));
    let text = format!("[Trash Info]\nPath={path}\nDeletionDate={time}\n");
    std::fs::write(&note, text).map_err(told)?;
    std::fs::rename(folder, files.join(&own)).map_err(|error| {
        let _ = std::fs::remove_file(&note);
        format!("The folder could not be moved to the trash: {error}")
    })
}

fn change_closed(folder: &Path, change: impl FnOnce(&mut Book)) -> Result<(), Trouble> {
    let mut opened = Store::open(folder)?;
    change(&mut opened.book);
    opened.store.close(&opened.book)?;
    Ok(())
}

impl App {
    fn home(&self) -> PathBuf {
        let home = self.settings.home(&self.dirs);
        let _ = std::fs::create_dir_all(&home);
        home
    }

    pub(crate) fn launch(&mut self, program: &mut Program) {
        match program.spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
            }
            Err(error) => {
                let name = program.get_program().to_string_lossy().into_owned();
                self.tell(format!("{name} could not be started: {error}"), None);
            }
        }
    }

    fn enter(&mut self, store: Store, book: Book) -> &mut Project {
        if let Some(mut old) = self.project.take() {
            old.close();
        }
        self.count += 1;
        self.press = None;
        let (number, news) = (self.count, self.news.clone());
        let folder = store.folder.clone();
        let folder = folder.canonicalize().unwrap_or(folder);
        Shelf::note(&self.dirs, &folder);
        self.settings.last.clone_from(&folder);
        let keeper = Keeper::start(store, move |new| {
            let _ = news.unbounded_send(Message::News(number, new));
        });
        let mut project = Project::new(book, folder, keeper);
        project.dress(self.settings.is_manuscript, self.settings.page_size);
        project.go_to_end();
        let desk = self.desk_of(&project);
        (project.pad, project.has_pad) = (desk.pad, desk.has_pad);
        project.split = self.settings.pads.split;
        self.popup = None;
        self.partner.sit(&project);
        self.reader.close();
        self.reader = Reader::of(&project.folder);
        self.project.insert(project)
    }

    pub fn open(&mut self, path: &Path) -> Result<(), Trouble> {
        let whole = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let folder = if whole.is_dir() {
            whole.as_path()
        } else {
            whole.parent().unwrap_or(&whole)
        };
        if self
            .project
            .as_ref()
            .is_some_and(|own| own.folder == folder)
        {
            return Ok(());
        }
        if !self.is_saved_first() {
            return Ok(());
        }
        let opened = Store::open(&whole)?;
        let project = self.enter(opened.store, opened.book);
        project.damages = opened.damages;
        if !opened.changed.is_empty() {
            let names = opened.changed.iter();
            let names =
                names.map(|(id, _)| format!("\u{201c}{}\u{201d}", project.book.heading(*id)));
            let names = names.collect::<Vec<_>>().join(", ");
            self.tell(
                format!("Changed by another program and taken over: {names}"),
                None,
            );
        }
        self.read_shelf();
        Ok(())
    }

    pub fn try_open(&mut self, path: &Path) -> Task<Message> {
        match self.open(path) {
            Ok(()) => {
                self.here = self.home;
                focus(self.paper_in_use().id())
            }
            Err(error) => {
                self.tell(error.to_string(), None);
                Task::none()
            }
        }
    }

    fn make_book(&mut self) -> Task<Message> {
        let Some(Popup::New(new)) = self.popup.clone() else {
            return Task::none();
        };
        if !self.is_saved_first() {
            return Task::none();
        }
        let title = new.title.trim();
        let title = if title.is_empty() { "New book" } else { title };
        let folder = folder_for(&self.home(), title);
        let now = crate::shelf::now();
        let mut book = Book::new(&format!("{now:x}-{}", slug(title)));
        (book.title, book.author) = (title.to_owned(), new.author.trim().to_owned());
        (book.made, book.changed) = (now, now);
        if new.genre != super::popup::NO_GENRE {
            new.genre.trim().clone_into(&mut book.genre.main);
        }
        book.way.mode = new.mode;
        let id = book.new_chapter("");
        match Store::create(&folder, &book) {
            Ok(store) => {
                let project = self.enter(store, book);
                project.section = Section::Chapters;
                project.go_to_chapter(id);
                self.settings.side.is_open = false;
                self.read_shelf();
                if new.is_lore {
                    return self.show_lore();
                }
                focus(PAGE)
            }
            Err(error) => {
                self.tell(error.to_string(), None);
                Task::none()
            }
        }
    }

    fn rename(&mut self, folder: &Path, title: String) {
        if title.is_empty() {
            return;
        }
        match &mut self.project {
            Some(project) if project.folder == folder => {
                project.set(|book| book.title = title.clone());
                project.save();
            }
            _ => {
                if let Err(error) = change_closed(folder, |book| book.title.clone_from(&title)) {
                    self.tell(error.to_string(), None);
                    return;
                }
            }
        }
        let known = self
            .shelf
            .books
            .iter_mut()
            .find(|book| book.folder == folder);
        if let Some(known) = known {
            known.title = title;
        }
    }

    fn take_popup_name(&mut self) -> Task<Message> {
        let Some(Popup::Name(named, text)) = self.popup.take() else {
            return Task::none();
        };
        let text = text.trim().to_owned();
        match named {
            Named::Chapter(id) => {
                if let Some(project) = &mut self.project {
                    project.change(|book| {
                        book.set_title(id, &text);
                    });
                }
                focus(PAGE)
            }
            Named::Pad(id) => {
                if let Some(project) = &mut self.project {
                    project.name_pad(id, &text);
                }
                focus(self.paper_in_use().id())
            }
            Named::Book(folder) => {
                self.rename(&folder, text);
                Task::none()
            }
            Named::Chat(id) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.name_chat(id, &text, true));
                }
                self.to_draft()
            }
        }
    }

    fn title_of(&self, folder: &Path) -> String {
        let known = self.shelf.books.iter().find(|book| book.folder == folder);
        known.map(|book| book.title.clone()).unwrap_or_default()
    }

    pub fn follow_files(&mut self, command: Command) -> Task<Message> {
        match command {
            Command::MakeBook => return self.make_book(),
            Command::OpenOther => return pick(Ask::Open, self.home()),
            Command::Open(folder) => return self.try_open(&folder),
            Command::OpenBeside(folder) => {
                let own = std::env::current_exe().unwrap_or_else(|_| crate::NAME.into());
                self.launch(Program::new(own).arg(folder));
            }
            Command::NameBook(folder) => {
                let title = self.title_of(&folder);
                return self.open_popup(Popup::Name(Named::Book(folder), title));
            }
            Command::TakeName => return self.take_popup_name(),
            Command::Archive(folder, is_archived) => {
                self.archive(&folder, is_archived);
                self.read_shelf();
            }
            Command::Pack(folder) => {
                if let Some(project) = &mut self.project
                    && project.folder == folder
                {
                    project.save();
                }
                return pick(Ask::Pack(folder), self.dirs.documents.clone());
            }
            Command::ShowFolder(folder) => self.launch(Program::new("xdg-open").arg(folder)),
            Command::AskTrash(folder) => {
                let title = self.title_of(&folder);
                return self.open_popup(Popup::Trash(folder, title));
            }
            Command::Trash(folder) => self.trash(&folder),
            Command::ChooseHome => return pick(Ask::Home, self.home()),
            Command::SaveCopy => return pick(Ask::Copy, self.dirs.documents.clone()),
            _ => {}
        }
        Task::none()
    }

    fn save_copy(&mut self, home: &Path) {
        let Some(project) = &self.project else {
            return;
        };
        let folder = folder_for(home, &project.book.title);
        match Store::create(&folder, &project.book) {
            Ok(_) => self.tell(
                format!("A copy is in {}", crate::settings::short_path(&folder)),
                None,
            ),
            Err(error) => self.tell(error.to_string(), None),
        }
    }

    fn is_saved_first(&mut self) -> bool {
        let saved = self.project.as_mut().map_or(Ok(()), Project::save_last);
        if let Err(error) = &saved {
            let text = format!("This book stays open because it could not be saved: {error}");
            self.tell(text, None);
        }
        saved.is_ok()
    }

    fn has_open(&self, folder: &Path) -> bool {
        let own = self.project.as_ref();
        own.is_some_and(|project| project.folder == folder)
    }

    fn archive(&mut self, folder: &Path, is_archived: bool) {
        let change = |book: &mut Book| book.is_archived = is_archived;
        if self.has_open(folder) {
            if let Some(project) = &mut self.project {
                project.set(change);
            }
            self.is_saved_first();
        } else if let Err(error) = change_closed(folder, change) {
            self.tell(error.to_string(), None);
        }
    }

    fn put_away(&mut self) {
        if let Some(mut old) = self.project.take() {
            old.close();
        }
        self.partner.stand_up();
        self.reader.close();
        self.reader = Reader::default();
        self.settings.last = PathBuf::new();
        self.here = self.home;
        self.press = None;
    }

    fn trash(&mut self, folder: &Path) {
        let is_open = self.has_open(folder);
        if is_open && !self.is_saved_first() {
            return;
        }
        if is_open {
            self.put_away();
        }
        let is_ours = quill_book::files::peek(folder).is_some();
        let data_home = self
            .dirs
            .data
            .parent()
            .unwrap_or(&self.dirs.data)
            .to_owned();
        let result = if is_ours {
            let lock = quill_book::files::lock(&folder.join("cache"));
            let lock = lock.map_err(|error| error.to_string());
            lock.and_then(|_lock| into_trash(folder, &data_home))
        } else {
            Err("This is not a book of zestquill.".into())
        };
        match result {
            Ok(()) => {
                Shelf::forget(&self.dirs, folder);
                self.tell("The book is in the trash.", None);
            }
            Err(error) => {
                if is_open {
                    let _ = self.open(folder);
                }
                self.tell(error, None);
            }
        }
        self.read_shelf();
    }

    pub fn picked(&mut self, ask: Ask, path: Option<PathBuf>) -> Task<Message> {
        let Some(path) = path else {
            return Task::none();
        };
        match ask {
            Ask::Open => return self.try_open(&path),
            Ask::Home => {
                self.settings.books = path;
                self.read_shelf();
            }
            Ask::Pack(folder) => match pack(&folder, &path) {
                Ok(count) => self.tell(format!("{count} files were packed."), None),
                Err(error) => self.tell(error.to_string(), None),
            },
            Ask::Copy => self.save_copy(&path),
            Ask::Export(_) => self.start_export(path),
            Ask::Cover => self.take_cover(&path),
        }
        Task::none()
    }
}
