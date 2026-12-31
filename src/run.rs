use crate::app::{App, Message, keys};
use crate::settings::{Dirs, LEAST_HEIGHT, LEAST_WIDTH, Settings};
use iced::futures::channel::mpsc::unbounded;
use iced::futures::{SinkExt, Stream};
use iced::window::settings::PlatformSpecific;
use iced::{Size, Subscription, Task, event, system, window};
use std::path::PathBuf;
use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};

const TICK: Duration = Duration::from_millis(300);

fn signals() -> impl Stream<Item = Message> {
    iced::stream::channel(
        1,
        async |mut told: iced::futures::channel::mpsc::Sender<Message>| {
            let kinds = [
                SignalKind::terminate(),
                SignalKind::interrupt(),
                SignalKind::hangup(),
            ];
            let [Ok(mut end), Ok(mut stop), Ok(mut gone)] = kinds.map(signal) else {
                return;
            };
            tokio::select! {
                _ = end.recv() => {}
                _ = stop.recv() => {}
                _ = gone.recv() => {}
            }
            let _ = told.send(Message::Quit).await;
        },
    )
}

fn first_window(settings: &Settings) -> window::Settings {
    window::Settings {
        size: Size::new(settings.width, settings.height),
        maximized: settings.is_large,
        min_size: Some(Size::new(LEAST_WIDTH, LEAST_HEIGHT)),
        exit_on_close_request: false,
        platform_specific: PlatformSpecific {
            application_id: crate::NAME.into(),
            ..PlatformSpecific::default()
        },
        ..window::Settings::default()
    }
}

impl App {
    fn boot(path: Option<&PathBuf>) -> (Self, Task<Message>) {
        let dirs = Dirs::system();
        let settings = Settings::read(&dirs);
        let (told, news) = unbounded();
        let mut app = Self::new(dirs, settings, told);
        let open = path.map_or(Task::none(), |path| app.try_open(path));
        let tasks = [
            Task::run(news, |message| message),
            system::theme().map(Message::Mode),
            open,
            app.enlarge(),
        ];
        (app, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<Message> {
        let ticks = if self.has_ticks() {
            iced::time::every(TICK).map(Message::Tick)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            event::listen_with(keys::heard),
            system::theme_changes().map(Message::Mode),
            Subscription::run(signals),
            ticks,
        ])
    }
}

pub fn run(path: Option<PathBuf>) -> iced::Result {
    let settings = Settings::read(&Dirs::system());
    let program = iced::application(move || App::boot(path.as_ref()), App::update, App::view)
        .title(App::title)
        .theme(|app: &App| app.style.theme())
        .subscription(App::subscription)
        .settings(iced::Settings {
            id: Some(crate::NAME.into()),
            fonts: crate::fonts(),
            antialiasing: true,
            ..iced::Settings::default()
        })
        .window(first_window(&settings));
    program.run()
}
