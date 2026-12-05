use std::thread;

use iced::{
    Subscription,
    futures::{StreamExt, channel::mpsc, sink::SinkExt},
    stream,
};

use crate::{
    components::pages::{chat::ChatPage, code::CodePage, qr::QrPage},
    whatsapp::runtime::{BackendEvent, run_whatsapp_backend},
};

#[derive(Debug, Clone)]
pub enum Message {
    ShowCodePage,
    ShowQrPage,
    Backend(BackendEvent),
}

#[derive(Debug, Default, Clone, Copy)]
enum Page {
    #[default]
    Starting,
    Qr,
    Code,
    Chat,
}

#[derive(Default)]
pub struct Router {
    page: Page,
    qr_page: QrPage,
    code_page: CodePage,
    chat_page: ChatPage,
}

impl Router {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::ShowCodePage => self.page = Page::Code,
            Message::ShowQrPage => self.page = Page::Qr,
            Message::Backend(event) => {
                self.page = match &event {
                    BackendEvent::QrReceived(_) | BackendEvent::LoggedOut => Page::Qr,
                    BackendEvent::Connected => Page::Chat,
                };

                self.qr_page.update(event);
            }
        }
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        match self.page {
            Page::Starting => iced::widget::text("Starting WhatsApp...")
                .size(24)
                .into(),
            Page::Qr => self.qr_page.view(),
            Page::Code => self.code_page.view(),
            Page::Chat => self.chat_page.view(),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run_with_id("whatsapp-backend", backend_listener())
    }
}

fn backend_listener() -> impl iced::futures::Stream<Item = Message> {
    stream::channel(100, async |mut output| {
        let (tx, mut rx) = mpsc::unbounded::<BackendEvent>();

        thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to create Tokio runtime");

            if let Err(error) = runtime.block_on(run_whatsapp_backend(tx)) {
                eprintln!("WhatsApp backend error: {error}");
            }
        });

        while let Some(event) = rx.next().await {
            if output.send(Message::Backend(event)).await.is_err() {
                break;
            }
        }
    })
}
