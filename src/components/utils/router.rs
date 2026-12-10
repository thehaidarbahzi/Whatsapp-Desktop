use std::thread;

use iced::{
    Subscription,
    futures::{StreamExt, channel::mpsc, sink::SinkExt},
    stream,
};

use crate::{
    components::pages::{
        chat::ChatPage,
        code::CodePage,
        phone::{PhonePage, PhonePageMessage},
        qr::QrPage,
        startup::{StartupPage, StartupPageMessage},
    },
    whatsapp::runtime::{BackendCommand, BackendEvent, run_whatsapp_backend},
};

#[derive(Debug, Clone)]
pub enum Message {
    ShowCodePage,
    ShowPhonePage,
    ShowQrPage,
    Logout,
    BackendCommandSender(mpsc::UnboundedSender<BackendCommand>),
    Startup(StartupPageMessage),
    PhonePage(PhonePageMessage),
    Backend(BackendEvent),
}

#[derive(Debug, Default, Clone, Copy)]
enum Page {
    #[default]
    Starting,
    Qr,
    Code,
    Phone,
    Chat,
}

#[derive(Default)]
pub struct Router {
    pages: Pages,
    shared: SharedStates,
    backend_command_tx: Option<mpsc::UnboundedSender<BackendCommand>>,
}

#[derive(Default)]
pub struct Pages {
    page: Page,
    qr_page: QrPage,
    code_page: CodePage,
    phone_page: PhonePage,
    chat_page: ChatPage,
    startup_page: StartupPage,
}

#[derive(Default)]
pub struct SharedStates {
    phone_number_auth: String,
}

impl Router {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Startup(message) => self.pages.startup_page.update(message),
            Message::ShowCodePage => self.pages.page = Page::Code,
            Message::ShowPhonePage => self.pages.page = Page::Phone,
            Message::ShowQrPage => self.pages.page = Page::Qr,
            Message::BackendCommandSender(sender) => {
                self.backend_command_tx = Some(sender);
            }
            Message::Backend(event) => {
                match &event {
                    BackendEvent::QrReceived(_) => {
                        if matches!(self.pages.page, Page::Starting | Page::Qr) {
                            self.pages.page = Page::Qr;
                        }
                    }
                    BackendEvent::LoggedOut => self.pages.page = Page::Qr,
                    BackendEvent::CodeReceived(_) | BackendEvent::PairCodeFailed(_) => {
                        self.pages.page = Page::Code;
                    }
                    BackendEvent::Connected => self.pages.page = Page::Chat,
                }

                self.pages.code_page.update(event.clone());
                if matches!(
                    event,
                    BackendEvent::QrReceived(_) | BackendEvent::Connected | BackendEvent::LoggedOut
                ) {
                    self.pages.qr_page.update(event);
                }
            }
            Message::PhonePage(message) => {
                if let Some(phone) = self.pages.phone_page.update(message) {
                    self.shared.phone_number_auth = phone.clone();
                    self.pages.code_page.start_request();
                    self.pages.page = Page::Code;

                    match &self.backend_command_tx {
                        Some(sender) => {
                            if sender
                                .unbounded_send(BackendCommand::RequestPairCode {
                                    phone_number: phone,
                                })
                                .is_err()
                            {
                                self.pages
                                    .code_page
                                    .set_error("WhatsApp backend is not available.".to_string());
                            }
                        }
                        None => self.pages.code_page.set_error(
                            "WhatsApp backend is still starting. Try again shortly.".to_string(),
                        ),
                    }
                }
            }
            Message::Logout => match &self.backend_command_tx {
                Some(sender) => {
                    if sender.unbounded_send(BackendCommand::Logout).is_err() {
                        eprintln!(
                            "Could not send logout request: WhatsApp backend is unavailable."
                        );
                    }
                    self.pages.page = Page::Qr
                }
                None => {
                    eprintln!("Could not send logout request: WhatsApp backend is still starting.")
                }
            },
        }
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        match self.pages.page {
            Page::Starting => self.pages.startup_page.view().map(Message::Startup),
            Page::Qr => self.pages.qr_page.view(),
            Page::Code => self.pages.code_page.view(&self.shared.phone_number_auth),
            Page::Phone => self.pages.phone_page.view(),
            Page::Chat => self.pages.chat_page.view(),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            Subscription::run_with_id("whatsapp-backend", backend_listener()),
            self.pages
                .startup_page
                .subscription()
                .map(Message::Startup),
        ])
    }
}

fn backend_listener() -> impl iced::futures::Stream<Item = Message> {
    stream::channel(100, async |mut output| {
        let (tx, mut rx) = mpsc::unbounded::<BackendEvent>();
        let (command_tx, command_rx) = mpsc::unbounded::<BackendCommand>();

        if output
            .send(Message::BackendCommandSender(command_tx))
            .await
            .is_err()
        {
            return;
        }

        thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to create Tokio runtime");

            if let Err(error) = runtime.block_on(run_whatsapp_backend(tx, command_rx)) {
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
