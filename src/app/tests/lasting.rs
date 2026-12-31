use super::*;
use iced::advanced::clipboard;
use iced::advanced::renderer::{Headless, Style as Ink};
use iced::mouse::Cursor;
use iced::window;
use iced::window::Event::RedrawRequested;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use std::collections::HashMap;
use std::sync::Once;

static FONTS: Once = Once::new();

pub struct Lasting {
    renderer: iced::Renderer,
    windows: HashMap<window::Id, Cache>,
}

impl Lasting {
    pub fn new() -> Self {
        FONTS.call_once(|| {
            let settings = iced::Settings {
                fonts: crate::fonts(),
                ..iced::Settings::default()
            };
            let empty = iced::widget::space();
            let _ = Simulator::<Message>::with_size(settings, Size::new(10.0, 10.0), empty);
        });
        let backend = std::env::var("ICED_TEST_BACKEND").ok();
        let size = iced::Settings::default().default_text_size;
        let made = iced::Renderer::new(Font::DEFAULT, size, backend.as_deref());
        Self {
            renderer: iced::futures::executor::block_on(made).unwrap(),
            windows: HashMap::new(),
        }
    }

    pub fn look(&mut self, app: &App) {
        let own = app.panes.iter().map(|pane| (pane.id, pane.size));
        let all: Vec<_> = own.chain([(app.home, app.size)]).collect();
        self.windows
            .retain(|id, _| all.iter().any(|own| own.0 == *id));
        for (id, size) in all {
            let known = self.windows.remove(&id).unwrap_or_default();
            let view = app.view_in(id);
            let mut shown = UserInterface::build(view, size, known, &mut self.renderer);
            let events = [iced::Event::Window(RedrawRequested(Instant::now()))];
            let _ = shown.update(
                &events,
                Cursor::Unavailable,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            let ink = Ink {
                text_color: app.style.text,
            };
            let theme = app.style.theme();
            shown.draw(&mut self.renderer, &theme, &ink, Cursor::Unavailable);
            self.windows.insert(id, shown.into_cache());
        }
    }
}
