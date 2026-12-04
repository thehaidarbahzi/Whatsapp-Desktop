use std::thread;

use iced::{
    Element, Subscription, Theme,
    futures::{StreamExt, channel::mpsc, sink::SinkExt},
    stream,
    widget::{column, qr_code, text},
};

use iced::widget::qr_code::Data;

use whatsapp_native_desktop_again::whatsapp::runtime::{BackendEvent, run_whatsapp_backend};

pub fn main() -> iced::Result {
    iced::application("WhatsApp Native", update, view)
        .subscription(subscription)
        .run()
}

#[derive(Debug)]
enum Message {
    BackendReady(mpsc::UnboundedSender<BackendEvent>),
    Backend(BackendEvent),
}

#[derive(Default)]
struct State {
    qr: Option<Data>,
    status: String,
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::BackendReady(tx) => {
            thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .expect("Failed to create Tokio runtime");

                if let Err(e) = runtime.block_on(run_whatsapp_backend(tx)) {
                    eprintln!("WhatsApp backend error: {e}");
                }
            });
        }

        Message::Backend(event) => match event {
            BackendEvent::QrReceived(code) => {
                state.qr = Data::new(code.as_bytes()).ok();
                state.status = "Scan this QR code with WhatsApp".into();
            }

            BackendEvent::Connected => {
                state.qr = None;
                state.status = "Connected to WhatsApp!".into();
            }

            BackendEvent::LoggedOut => {
                state.qr = None;
                state.status = "Logged out. Waiting for new QR...".into();
            }
        },
    }
}

fn subscription(_: &State) -> Subscription<Message> {
    Subscription::run_with_id("whatsapp-backend", qr_listener())
}

fn qr_listener() -> impl iced::futures::Stream<Item = Message> {
    stream::channel(100, async |mut output| {
        let (tx, mut rx) = mpsc::unbounded::<BackendEvent>();

        // Start the backend.
        let _ = output.send(Message::BackendReady(tx)).await;

        // Receive backend events.
        while let Some(event) = rx.next().await {
            if output.send(Message::Backend(event)).await.is_err() {
                break;
            }
        }
    })
}

fn view(state: &State) -> Element<'_, Message> {
    let qr: Element<'_, Message> = match &state.qr {
        Some(data) => {
            let widget: qr_code::QRCode<'_, Theme> = qr_code(data);
            widget.into()
        }

        None => text("Waiting for QR code...").into(),
    };

    column![text("WhatsApp Native").size(28), text(&state.status), qr,]
        .spacing(20)
        .padding(20)
        .into()
}
