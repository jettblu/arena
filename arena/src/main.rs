use std::io;
use std::env;
use std::fs;
use std::path;

use color_eyre::eyre::{Result, WrapErr, ContextCompat };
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
use arena::types;
use arena::types::Selection;



fn get_local_bin_files() -> Result<Vec<(String, path::PathBuf)>> {
    let bin_dir = path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("bin");
    let mut files = Vec::new();

    let entries = fs::read_dir(&bin_dir)
        .wrap_err_with(|| format!("Failed to read src/bin directory: {}", bin_dir.display()))?;

    for entry in entries {
        let entry = entry.wrap_err("Failed to read directory entry")?;
        let path = entry.path();
        if path.is_file() {
            let name = entry
                .file_name()
                .into_string()
                .ok()
                .wrap_err_with(|| format!("Invalid UTF-8 file name at: {}", path.display()))?;

            files.push((name, path));
        }
    }

    Ok(files)
}


fn main() -> io::Result<()> {
    let mut program_options = Vec::new();
    match get_local_bin_files() {
        Ok(paths) => {
            for path in paths{
                program_options.push(types::Program{name:path.0, file_path: path.1})
            }
        }
        Err(err) => {
            eprintln!("Error: {:?}", err);
        }
    }
    let mut app = App {
        selection_index_programs: 0,
        selection_options_programs: program_options,
        exit: false
    };
    ratatui::run(|terminal| app.run(terminal))
}

pub struct App {
    selection_index_programs: usize,
    selection_options_programs: Vec<types::Program>,
    exit: bool,
}

impl App {
    /// runs the application's main loop until the app is quit
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// update application state based on input
    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Down => self.decrement_selection(),
            KeyCode::Up => self.increment_selection(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_selection(&mut self) {
        if self.selection_index_programs > 0{
            self.selection_index_programs -= 1;
        }
        else{
            self.selection_index_programs = self.selection_options_programs.len()-1;
        }
    }

    fn decrement_selection(&mut self) {
        if self.selection_index_programs<self.selection_options_programs.len()-1{
            self.selection_index_programs += 1;
        }
        else{
            self.selection_index_programs = 0;
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Arena Selection ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".green().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);
        let selection_text = selection_list_text(self.selection_index_programs, &self.selection_options_programs);
        Paragraph::new(selection_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn selection_list_text<T>(current_index:usize, options:&Vec<T>) ->Text<'_> where T: Selection {
    let mut options_out:Vec<Line> = vec![];
    let mut index_options = 0;
    for option in options {
        if index_options == current_index{
            options_out.push(Line::from(vec![option.format_name().clone().yellow()]))
        }
        else{
            options_out.push(Line::from(vec![option.format_name().clone().into()]))
        }
        index_options +=1;
    }
    Text::from(options_out)
}

