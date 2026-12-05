use iced::{Element, widget::{column, text}};

use crate::components::utils::router::Message;

#[derive(Debug, Default)]
pub struct ChatPage;

impl ChatPage {
    pub fn view(&self) -> Element<'_, Message> {
        column![text("Chats").size(28), text("WhatsApp is connected.")]
            .spacing(20)
            .padding(20)
            .into()
    }
}
