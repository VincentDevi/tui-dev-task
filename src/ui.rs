use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout},
    style::Style,
    widgets::{Block, BorderType, List, Paragraph, Widget},
};

use crate::app::App;

impl App {
    pub fn render_app(&mut self, frame: &mut Frame) {
        let [left, right] = Layout::horizontal([Constraint::Percentage(25), Constraint::Fill(1)])
            .areas(frame.area());

        let block = Block::bordered()
            .title("todos")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let view_block = Block::bordered().title("viewer");

        Paragraph::new(format!("{:?}", self.selected_files))
            .block(view_block)
            .render(right, frame.buffer_mut());

        let list = List::new(self.todos_files.clone())
            .block(block)
            .highlight_style(Style::new().bold().italic())
            .highlight_symbol(">");

        frame.render_stateful_widget(list, left, &mut self.selected_files);
    }
}
