use super::Message;
use super::command::Command;
use iced::keyboard::key::{Key, Named};
use iced::keyboard::{self, Modifiers};
use iced::{Event, event, window};

fn with_control(letter: char, keys: Modifiers) -> Option<Command> {
    Some(match (letter, keys.shift()) {
        ('k', false) => Command::Seek,
        ('f', false) => Command::Find,
        ('i', false) => Command::Think,
        ('s', false) => Command::Save,
        ('n', false) => Command::NewBook,
        ('n', true) => Command::NewChapter,
        ('o', false) => Command::Books,
        ('p', false) => Command::Export,
        ('w' | 'q', false) => Command::Quit,
        ('z', false) => Command::Undo,
        ('z', true) | ('y', false) => Command::Redo,
        ('+' | '=', _) => Command::Zoom(1),
        ('-', _) => Command::Zoom(-1),
        ('0', _) => Command::Zoom(0),
        ('g', false) => Command::NextHit(false),
        ('g', true) => Command::NextHit(true),
        _ => return None,
    })
}

pub fn command(event: &keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers: keys,
        ..
    } = event
    else {
        return None;
    };
    match key.as_ref() {
        Key::Named(Named::Escape) => return Some(Message::Escape),
        Key::Named(Named::Tab) if !keys.command() => return Some(Message::Next(keys.shift())),
        Key::Named(Named::ArrowUp) => return Some(Message::Arrow(true)),
        Key::Named(Named::ArrowDown) => return Some(Message::Arrow(false)),
        Key::Named(Named::F8) => return Some(Message::Play(crate::play::Message::Panel)),
        Key::Named(Named::F9) => return Some(Message::Do(Command::ListPanel)),
        Key::Named(Named::F10) => return Some(Message::Do(Command::SidePanel)),
        Key::Named(Named::F11) => return Some(Message::Do(Command::OnlyPage)),
        Key::Named(Named::F3) => return Some(Message::Do(Command::NextHit(keys.shift()))),
        _ => {}
    }
    if !keys.command() || keys.alt() {
        return None;
    }
    let letter = match key.as_ref() {
        Key::Character("+") => '+',
        Key::Character("-") => '-',
        _ => key.to_latin(*physical_key)?,
    };
    with_control(letter, *keys).map(Message::Do)
}

pub fn heard(event: Event, status: event::Status, window: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(event) if status == event::Status::Ignored => command(&event),
        Event::Keyboard(event) => {
            let message = command(&event)?;
            matches!(message, Message::Escape).then_some(message)
        }
        Event::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
            Some(Message::Sized(window, size))
        }
        Event::Window(window::Event::Focused) => Some(Message::Focus(true)),
        Event::Window(window::Event::Unfocused) => Some(Message::Focus(false)),
        Event::Window(window::Event::CloseRequested) => Some(Message::Quit),
        _ => None,
    }
}
