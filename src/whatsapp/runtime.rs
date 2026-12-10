use std::{
    error::Error,
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use iced::futures::{StreamExt, channel::mpsc};
use tokio::time::sleep;
use whatsapp_rust::{pair_code::PairCodeOptions, prelude::*};

use crate::{
    components::utils::{assets::load_asset, notification::new_message},
    whatsapp::components::session_delete::delete_session,
};

#[derive(Debug, Clone)]
pub enum BackendEvent {
    QrReceived(String),
    CodeReceived(String),
    PairCodeFailed(String),
    Connected,
    LoggedOut,
}

#[derive(Debug, Clone)]
pub enum BackendCommand {
    RequestPairCode { phone_number: String },
    Logout,
}

pub async fn run_whatsapp_backend(
    tx: mpsc::UnboundedSender<BackendEvent>,
    command_rx: mpsc::UnboundedReceiver<BackendCommand>,
) -> Result<(), Box<dyn Error>> {
    let db_path = "whatsapp.db";
    let command_rx = Arc::new(tokio::sync::Mutex::new(command_rx));

    loop {
        println!("Starting WhatsApp backend...");

        let logged_out = Arc::new(AtomicBool::new(false));

        let bot = Bot::builder()
            .with_backend(SqliteStore::open(db_path).await?)
            .on_qr_code({
                let tx = tx.clone();

                move |code, _timeout| {
                    let tx = tx.clone();

                    async move {
                        let _ = tx.unbounded_send(BackendEvent::QrReceived(code));
                    }
                }
            })
            .on_connected({
                let tx = tx.clone();

                move |_event| {
                    let tx = tx.clone();

                    async move {
                        println!("Whatsapp connected");
                        let _ = tx.unbounded_send(BackendEvent::Connected);
                    }
                }
            })
            .on_logged_out({
                let tx = tx.clone();
                let logged_out = logged_out.clone();

                move |_event| {
                    let tx = tx.clone();
                    let logged_out = logged_out.clone();

                    async move {
                        println!("WhatsApp logged out!");
                        logged_out.store(true, Ordering::SeqCst);
                        let _ = tx.unbounded_send(BackendEvent::LoggedOut);
                    }
                }
            })
            .on_message(|ctx| async move {
                if ctx.info.source.is_from_me || ctx.info.is_offline {
                    return;
                }

                let msg = ctx.message.get_base_message();

                let msg_label = if msg.sticker_message.is_set() {
                    "💟 Sticker".to_string()
                } else if msg.image_message.is_set() {
                    let caption = ctx.message.get_caption().unwrap_or("");

                    if caption.is_empty() {
                        "📷 Sent a photo".to_string()
                    } else {
                        format!("📷 {caption}")
                    }
                } else if msg.audio_message.is_set() {
                    let audio_total = msg.audio_message.seconds.unwrap_or_default();
                    let audio_minutes = audio_total / 60;
                    let audio_seconds = audio_total % 60;

                    format!("🎤 Voice message ({audio_minutes}:{audio_seconds:02})")
                } else if msg.video_message.is_set() {
                    let vid_total = msg.video_message.seconds.unwrap_or_default();
                    let vid_minutes = vid_total / 60;
                    let vid_seconds = vid_total % 60;

                    let caption = ctx.message.get_caption().unwrap_or("");

                    if caption.is_empty() {
                        format!("🎥 Sent a video ({vid_minutes}:{vid_seconds:02})")
                    } else {
                        format!("🎥 {caption} ({vid_minutes}:{vid_seconds:02})")
                    }
                } else if msg.document_message.is_set() {
                    let file_name = msg
                        .document_message
                        .file_name
                        .as_deref()
                        .unwrap_or_default();

                    let caption = ctx.message.get_caption().unwrap_or("");

                    if caption.is_empty() {
                        format!("📄 {file_name}")
                    } else {
                        format!("📄 {caption}")
                    }
                } else {
                    ctx.message
                        .text_content()
                        .unwrap_or("New message")
                        .to_string()
                };

                let sender_name = if ctx.info.push_name.is_empty() {
                    ctx.info.source.sender.to_string()
                } else {
                    ctx.info.push_name.to_string()
                };

                match new_message(&sender_name, &msg_label.to_string()) {
                    Ok(_) => {
                        let jingle = load_asset()
                            .get("message_jingle.mp3")
                            .expect("message_jingle.mp3 is included in src/assets");

                        let sink_handle = rodio::DeviceSinkBuilder::open_default_sink()
                            .expect("open default audio stream");

                        let audio_data = Cursor::new(jingle.to_vec());
                        let _player = rodio::play(&sink_handle.mixer(), audio_data)
                            .expect("message_jingle.mp3 could not be decoded");

                        // The sound plays in a separate audio thread,
                        // so we need to keep the main thread alive while it's playing.
                        std::thread::sleep(std::time::Duration::from_secs(1));
                    }
                    Err(_) => {}
                }
            })
            .on_event(|event, _client| async move {
                if let Event::UndecryptableMessage(event) = event.as_ref() {
                    if event.unavailable_type
                        == whatsapp_rust::types::events::UnavailableType::ViewOnce
                    {
                        let sender_name = if event.info.push_name.is_empty() {
                            event.info.source.sender.to_string()
                        } else {
                            event.info.push_name.to_string()
                        };

                        if let Err(error) =
                            new_message(&sender_name, &"① Sent a view-once media".to_string())
                        {
                            eprintln!("Gagal menampilkan notifikasi: {error}");
                        }
                    }
                }
            })
            .build()
            .await?;

        // Handle pairing requests while this WhatsApp session stays alive.
        let client = bot.client();
        let command_rx = Arc::clone(&command_rx);
        let command_tx = tx.clone();
        let command_worker = tokio::spawn(async move {
            loop {
                let command = {
                    let mut receiver = command_rx.lock().await;
                    receiver.next().await
                };

                match command {
                    Some(BackendCommand::RequestPairCode { phone_number }) => {
                        let result = client
                            .pair_with_code(PairCodeOptions {
                                phone_number,
                                ..Default::default()
                            })
                            .await;

                        let event = match result {
                            Ok(code) => BackendEvent::CodeReceived(code),
                            Err(error) => BackendEvent::PairCodeFailed(error.to_string()),
                        };
                        let _ = command_tx.unbounded_send(event);
                    }
                    Some(BackendCommand::Logout) => {
                        // logout emits the LoggedOut callback and shuts down this
                        // client. The outer loop then removes the old session and
                        // builds a fresh client for pairing again.
                        let report = client.logout().await;
                        println!("WhatsApp logout finished: {report:?}");
                    }
                    None => break,
                }
            }
        });

        let reason = bot.run().await;
        command_worker.abort();
        let _ = command_worker.await;

        println!("WhatsApp session ended: {reason:?}");

        if logged_out.load(Ordering::SeqCst) {
            println!("Resetting old WhatsApp session...");

            if let Err(error) = delete_session() {
                eprintln!("Failed to delete WhatsApp session files: {error}");
                return Err(error.into());
            }

            println!("Session reset. Starting fresh pairing...");
            sleep(Duration::from_secs(2)).await;
            continue;
        }

        // A shutdown without a logout is terminal. Rebuilding the bot for it
        // would create an endless restart loop and repeatedly emit fresh QR events.
        if matches!(reason, RunCompletionReason::ShutdownRequested) {
            return Ok(());
        }

        sleep(Duration::from_secs(2)).await;
    }
}
