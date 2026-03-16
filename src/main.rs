use std::io;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
    DefaultTerminal, Frame,
};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

struct App {
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            should_quit: false,
        }
    }

    fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let [header_area, main_area, footer_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let title = Line::from(" Plausible CLI ")
            .bold()
            .centered();
        let header = Paragraph::new(title)
            .block(Block::bordered().style(Style::new().blue()));
        frame.render_widget(header, header_area);

        let body = Paragraph::new("Welcome to Plausible CLI. Press 'q' to quit.")
            .block(Block::bordered());
        frame.render_widget(body, main_area);

        let footer = Line::from(" q: quit ")
            .centered()
            .dim();
        frame.render_widget(footer, footer_area);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                self.should_quit = true;
            }
        }
        Ok(())
    }
}
