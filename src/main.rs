use std::io;
mod help;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};

#[derive(Default, Clone, Copy)]

enum Window {
    #[default]
    Menu,
    Local,
    Online,
    Help,
}

#[derive(Default)]
struct App {
    current_window: Window,
    exit: bool,
}

impl App {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                self.option(key.code);
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {

        let (title, text) = match self.current_window {
            Window::Menu => (" Menu ", "l: local | o: online | q: salir"),
            Window::Local => (" Local ", "Esc: back"),
            Window::Online => (" Online ", "Esc: back"),
            Window::Help => ("Help", "Esc: back"),
        };

        let widget = Paragraph::new(text)
            .centered()
            .block(Block::bordered().title(title));

        frame.render_widget(widget, frame.area());
    }

    fn option(&mut self, code: KeyCode) {
        match (self.current_window, code) {
            (Window::Menu, KeyCode::Char('l')) => self.current_window = Window::Local,
            (Window::Menu, KeyCode::Char('o')) => self.current_window = Window::Online,
            (Window::Menu, KeyCode::Char('q')) => self.exit = true,
            (Window::Menu, KeyCode::Char('h')) => self.current_window = Window::Help,
            (_, KeyCode::Esc) => self.current_window = Window::Menu,
            _ => {}
        }
    }
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}