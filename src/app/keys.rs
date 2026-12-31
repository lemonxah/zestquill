use super::Message;
use super::command::Command;
use crate::spelling::Act;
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
        ('q', false) => Command::Quit,
        ('z', false) => Command::Back,
        ('z', true) | ('y', false) => Command::Ahead,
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
        Key::Named(Named::Enter) if *keys == Modifiers::NONE => return Some(Message::Enter),
        Key::Named(Named::F4) => {
            let next = Act::Next(keys.shift());
            return Some(Message::Do(Command::Spell(next)));
        }
        Key::Named(Named::F7) => return Some(Message::Do(Command::Pads)),
        Key::Named(Named::F8) => return Some(Message::Play(crate::play::Message::Panel)),
        Key::Named(Named::F9) => return Some(Message::Do(Command::ListPanel)),
        Key::Named(Named::F10) => return Some(Message::Do(Command::SidePanel)),
        Key::Named(Named::F11) => return Some(Message::Do(Command::OnlyPage)),
        Key::Named(Named::F3) => return Some(Message::Do(Command::NextHit(keys.shift()))),
        Key::Named(Named::Space) if keys.command() && keys.shift() => {
            return Some(Message::Play(crate::play::Message::Switch));
        }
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
    if letter == 'w' && !keys.shift() {
        return Some(Message::Shut);
    }
    with_control(letter, *keys).map(Message::Do)
}

fn of_window(event: &window::Event, window: window::Id) -> Option<Message> {
    match event {
        window::Event::Opened { size, .. } => Some(Message::Opened(window, *size)),
        window::Event::Resized(size) => Some(Message::Sized(window, *size)),
        window::Event::Rescaled(scale) => Some(Message::Scaled(window, *scale)),
        window::Event::Focused => Some(Message::Focus(true)),
        window::Event::Unfocused => Some(Message::Focus(false)),
        window::Event::CloseRequested => Some(Message::Shut),
        _ => None,
    }
}

pub fn heard(event: Event, status: event::Status, window: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(event) => {
            let message = command(&event)?;
            let is_free = status == event::Status::Ignored || matches!(message, Message::Escape);
            is_free.then(|| Message::Heard(window, Box::new(message)))
        }
        Event::Window(event) => {
            let message = of_window(&event, window)?;
            Some(Message::In(window, Box::new(message)))
        }
        _ => None,
    }
}
