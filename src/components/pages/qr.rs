use iced::{
    Element,
    widget::{button, column, qr_code, text},
};

use crate::{components::utils::router::Message, whatsapp::runtime::BackendEvent};

#[derive(Default)]
pub struct QrPage {
    qr: Option<qr_code::Data>,
    status: String,
}

impl QrPage {
    pub fn update(&mut self, event: BackendEvent) {
        match event {
            BackendEvent::QrReceived(code) => {
                self.qr = qr_code::Data::new(code.as_bytes()).ok();
                self.status = "Scan this QR code with WhatsApp".into();
            }
            BackendEvent::CodeReceived(_) => {}
            BackendEvent::PairCodeFailed(_) => {}
            BackendEvent::Connected => {
                self.qr = None;
                self.status = "Connected to WhatsApp!".into();
            }
            BackendEvent::LoggedOut => {
                self.qr = None;
                self.status = "Logged out. Waiting for new QR...".into();
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let qr: Element<'_, Message> = match &self.qr {
            Some(data) => qr_code(data).into(),
            None => text("Waiting for QR code...").into(),
        };

        column![
            text("WhatsApp Desktop Native").size(28),
            text(&self.status),
            qr,
            button("Log in with phone number").on_press(Message::ShowPhonePage),
        ]
        .spacing(20)
        .padding(20)
        .into()
    }
}
