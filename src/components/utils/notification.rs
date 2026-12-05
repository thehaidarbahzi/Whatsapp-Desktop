use notify_rust::{Notification, error::Error};

pub fn new_message(chat: &String, message: &String) -> Result<(), Error> {
    Notification::new()
        .appname("WhatsApp Desktop Native")
        .summary(chat)
        .body(message)
        .timeout(3000)
        .show()?;

    Ok(())
}
