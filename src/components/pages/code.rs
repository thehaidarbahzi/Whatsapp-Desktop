use iced::{
    Element,
    widget::{button, column, text},
};

use crate::{components::utils::router::Message, whatsapp::runtime::BackendEvent};

#[derive(Debug, Default)]
pub struct CodePage {
    code: Option<String>,
    status: String,
}

#[derive(Debug, Clone)]
pub enum CodePageMessage {
    ContentChanged(String),
}

impl CodePage {
    pub fn update(&mut self, event: BackendEvent) {
        match event {
            BackendEvent::QrReceived(_) => {}
            BackendEvent::CodeReceived(code) => {
                self.code = Some(code);
                self.status = "Enter this code on your phone".into();
            }
            BackendEvent::PairCodeFailed(error) => {
                self.code = None;
                self.status = error;
            }
            BackendEvent::Connected => {
                self.code = None;
                self.status = "Connected to WhatsApp!".into();
            }
            BackendEvent::LoggedOut => {
                self.code = None;
                self.status = "Logged out. Waiting for new QR...".into();
            }
        }
    }

    pub fn start_request(&mut self) {
        self.code = None;
        self.status = "Requesting pairing code...".into();
    }

    pub fn set_error(&mut self, error: String) {
        self.code = None;
        self.status = error;
    }

    pub fn view(&self, phone_number: &str) -> Element<'_, Message> {
        let code: Element<'_, Message> = match &self.code {
            Some(code) => text(code).size(72).into(),
            None => text(&self.status).into(),
        };

        column![
            text("Enter code on phone").size(28),
            text(format!("Linking WhatsApp account +{phone_number}")),
            code,
            text("Enter this code on your phone"),
            button("Log in with QR code").on_press(Message::ShowQrPage),
        ]
        .spacing(20)
        .padding(20)
        .into()
    }
}
