use iced::{
    Element,
    widget::{button, column, text},
};

use crate::components::utils::router::Message;

#[derive(Debug, Default)]
pub struct CodePage;

impl CodePage {
    pub fn view(&self) -> Element<'_, Message> {
        column![
            text("Pair with phone number").size(28),
            text("Enter your phone number to request a pairing code."),
            button("Back to QR").on_press(Message::ShowQrPage),
        ]
        .spacing(20)
        .padding(20)
        .into()
    }
}
