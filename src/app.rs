use std::fs::File;

use crate::{
    event::{AppEvent, Event, EventHandler},
    utils::get_todos,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{DefaultTerminal, widgets::ListState};

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Event handler.
    pub events: EventHandler,
    pub todos_files: Vec<String>,
    pub selected_files: ListState,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            events: EventHandler::new(),
            todos_files: vec![],
            selected_files: ListState::default(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self {
            todos_files: get_todos(),
            ..Default::default()
        }
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| self.render_app(frame))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Quit => self.quit(),
                    AppEvent::Create(file_name) => self.create_file(file_name),
                    AppEvent::Refresh => self.refresh_list(),
                    AppEvent::Down => self.down(),
                    AppEvent::Up => self.up(),
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Down | KeyCode::Char('j') => self.events.send(AppEvent::Down),
            KeyCode::Up | KeyCode::Char('k') => self.events.send(AppEvent::Up),
            KeyCode::Char('n' | 'N') => self.events.send(AppEvent::Create("mock".to_string())),
            KeyCode::Char('r' | 'R') => self.events.send(AppEvent::Refresh),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&self) {}

    pub fn refresh_list(&mut self) {
        self.todos_files = get_todos();
    }

    pub fn up(&mut self) {
        self.selected_files.select_previous();
    }

    pub fn down(&mut self) {
        self.selected_files.select_next();
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn create_file(&mut self, file_name: String) {
        let _ = File::create(format!("todos/{}.md", file_name)).unwrap();
        self.todos_files = get_todos();
    }
}
