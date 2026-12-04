use std::{
    error::Error,
    fs,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use iced::futures::channel::mpsc;
use tokio::time::sleep;
use whatsapp_rust::prelude::*;

#[derive(Debug)]
pub enum BackendEvent {
    QrReceived(String),
    Connected,
    LoggedOut,
}

pub async fn run_whatsapp_backend(
    tx: mpsc::UnboundedSender<BackendEvent>,
) -> Result<(), Box<dyn Error>> {
    let db_path = "whatsapp.db";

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
            .build()
            .await?;

        let reason = bot.run().await;

        println!("WhatsApp session ended: {reason:?}");

        if logged_out.load(Ordering::SeqCst) {
            println!("Resetting old WhatsApp session...");

            for suffix in ["", "-wal", "-shm"] {
                let path = format!("{db_path}{suffix}");

                match fs::remove_file(&path) {
                    Ok(()) => println!("Removed {path}"),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }

            println!("Session reset. Starting fresh pairing...");
        }

        sleep(Duration::from_secs(2)).await;
    }
}
