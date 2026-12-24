use ratatui::{
    widgets::{Block, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame) {
    let option = "l: local\no: online\nh: help\nEsc: back\nq: exit";

    let widget = Paragraph::new(option)
        .block(Block::bordered().title(" Help "));

    frame.render_widget(widget, frame.area());
}