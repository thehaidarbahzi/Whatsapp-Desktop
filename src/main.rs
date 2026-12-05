use whatsapp_native_desktop_again::components::utils::router::Router;

pub fn main() -> iced::Result {
    iced::application("WhatsApp Desktop Native", Router::update, Router::view)
        .subscription(Router::subscription)
        .run()
}
