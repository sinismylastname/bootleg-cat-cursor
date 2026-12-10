use iced::widget::text;
use iced::{Color, Element, Length, Size};

fn main() -> iced::Result {
    iced::application(MyProgram::new, MyProgram::update, MyProgram::view)
        .title("My Program")
        .window_size(Size::new(300.0, 100.0))
        .run()
}

#[derive(Debug, Clone)]
pub enum Message {
    None,
}

pub struct MyProgram {
    message: String,
}

impl MyProgram {
    pub fn new() -> Self {
        Self {
            message: String::from("hello guys"),
        }
    }

    pub fn update(&mut self, _message: Message) {}

    pub fn view(&self) -> Element<'_, Message> {
        text(&self.message)
            .size(30)
            .color(Color::BLACK)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}