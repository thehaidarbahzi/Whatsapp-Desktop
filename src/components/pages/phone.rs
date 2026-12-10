use crate::components::utils::router::Message;
mod country_options;
pub use country_options::CountryOption;
use iced::{
    Element,
    widget::{button, column, combo_box, text, text_input},
};
use phonenumber::{self, Mode};

#[derive(Debug)]
pub struct PhonePage {
    phone: String,
    error_message: String,
    country_input: combo_box::State<CountryOption>,
    selected_country: Option<CountryOption>,
}

impl Default for PhonePage {
    fn default() -> Self {
        Self {
            phone: String::new(),
            error_message: String::new(),
            country_input: combo_box::State::new(country_options::COUNTRIES.to_vec()),
            selected_country: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum PhonePageMessage {
    ContentChanged(String),
    ValidateAndRedirect,
    CountrySelected(CountryOption),
}

impl PhonePage {
    pub fn view(&self) -> Element<'_, Message> {
        column![
            text("Pair with phone number").size(28),
            text("Enter your phone number to request a pairing code."),
            combo_box(
                &self.country_input,
                "Select your country",
                self.selected_country.as_ref(),
                |country| Message::PhonePage(PhonePageMessage::CountrySelected(country))
            ),
            text_input("Phone number", &self.phone)
                .on_input(|value| Message::PhonePage(PhonePageMessage::ContentChanged(value))),
            text(&self.error_message),
            button("Next").on_press(Message::PhonePage(PhonePageMessage::ValidateAndRedirect)),
            button("Log in with QR code").on_press(Message::ShowQrPage),
        ]
        .spacing(20)
        .padding(20)
        .into()
    }

    pub fn update(&mut self, message: PhonePageMessage) -> Option<String> {
        match message {
            PhonePageMessage::ContentChanged(phone) => {
                self.phone = phone;
                self.error_message.clear();
                None
            }
            PhonePageMessage::ValidateAndRedirect => {
                let phone = self.phone.trim();

                if phone.is_empty() {
                    self.error_message = "Tolong isi nomor HP.".to_string();
                } else if self.selected_country.is_none() {
                    self.error_message = "Pilih negara terlebih dahulu.".to_string();
                } else if !matches!(
                    phonenumber::parse(self.selected_country.map(|country| country.id), phone),
                    Ok(parsed) if parsed.is_valid()
                ) {
                    self.error_message = "Invalid phone number.".to_string();
                } else {
                    let country = self.selected_country.expect("country was checked above");
                    let parsed = phonenumber::parse(Some(country.id), phone)
                        .expect("phone number was validated above");
                    self.phone = parsed
                        .format()
                        .mode(Mode::E164)
                        .to_string()
                        .trim_start_matches('+')
                        .to_string();
                    self.error_message.clear();
                    return Some(self.phone.clone());
                }

                None
            }
            PhonePageMessage::CountrySelected(selected_country) => {
                self.selected_country = Some(selected_country);

                None
            }
        }
    }
}
