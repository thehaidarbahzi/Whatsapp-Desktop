use iced::time::{self, Instant};
use iced::widget::{Space, canvas, column, container, row, svg, text};
use iced::{Alignment, Color, Element, Length, Rectangle, Renderer, Subscription, Theme};
use std::time::Duration;

#[derive(Debug)]
pub struct StartupPage {
    progress: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum StartupPageMessage {
    Tick(Instant),
}

impl Default for StartupPage {
    fn default() -> Self {
        Self { progress: 0.0 }
    }
}

const WHATSAPP_SVG: &str = r##"
<svg viewBox="0 0 33 33" xmlns="http://www.w3.org/2000/svg" fill="#8696a0" fill-rule="evenodd" clip-rule="evenodd">
  <path d="M16.6 0C7.4 0 0 7.4 0 16.5c0 2.9.8 5.7 2.2 8.2L.1 33l8.5-2.2c2.4 1.3 5.1 2 8 2 9.1 0 16.5-7.4 16.5-16.5S25.7 0 16.6 0zm0 2.8c7.6 0 13.7 6.1 13.7 13.7s-6.1 13.7-13.7 13.7c-2.5 0-4.9-.7-7-1.9l-.5-.3-5.1 1.3 1.4-4.9-.3-.5c-1.3-2.1-2-4.6-2-7.3C3 8.9 9.1 2.8 16.6 2.8z"/>
  <path transform="translate(16.6, 16.5) scale(0.85) translate(-16.6, -16.5)" d="M26.2 23.3c-.4 1.1-2.3 2.1-3.2 2.2-.8.1-1.9.2-3-.2-.7-.2-1.6-.5-2.8-1-4.9-2.1-8.1-7.1-8.3-7.4-.2-.3-2-2.6-2-5s1.2-3.6 1.7-4.1c.4-.5 1-.6 1.3-.6h.9c.3 0 .7-.1 1.1.8.4 1 1.4 3.4 1.5 3.6.1.2.2.5 0 .8-.2.3-.3.5-.5.8-.2.3-.5.6-.7.8-.2.2-.5.5-.2 1 .3.5 1.3 2.1 2.8 3.4 1.9 1.7 3.5 2.2 4 2.5.5.2.8.2 1.1-.1.3-.3 1.2-1.4 1.5-1.9.3-.5.6-.4 1.1-.2.4.2 2.8 1.3 3.3 1.6.5.2.8.4.9.6.1.2.1 1.2-.3 2.3z"/>
</svg>
"##;

const LOCK_SVG: &str = r##"
<svg viewBox="0 0 10 12" xmlns="http://www.w3.org/2000/svg" fill="#8696a0">
  <path d="M5.008 1.6c1.375 0 2.5 1.125 2.5 2.5v1.4h.625c.481 0 .875.394.875.875v3.75c0 .481-.394.875-.875.875H1.883a.878.878 0 0 1-.875-.875v-3.75c0-.481.394-.875.875-.875h.625V4.1c0-1.375 1.125-2.5 2.5-2.5zm0 1.2c-.719 0-1.3.581-1.3 1.3v1.4h2.6V4.1c0-.719-.581-1.3-1.3-1.3z"/>
</svg>
"##;

impl StartupPage {
    pub fn update(&mut self, _message: StartupPageMessage) {
        // 1.5s cycle at ~60fps (16ms per tick)
        self.progress = (self.progress + (0.016 / 1.5)) % 1.0;
    }

    pub fn subscription(&self) -> Subscription<StartupPageMessage> {
        time::every(Duration::from_millis(16)).map(StartupPageMessage::Tick)
    }

    pub fn view(&self) -> Element<'_, StartupPageMessage> {
        let wa_logo = svg(svg::Handle::from_memory(WHATSAPP_SVG.as_bytes()))
            .width(52)
            .height(52);

        let progress_bar = canvas(ProgressBar {
            progress: self.progress,
        })
        .width(300)
        .height(3);

        let title = text("WhatsApp")
            .size(16)
            .color(Color::from_rgb8(0xe9, 0xed, 0xef));

        let lock_icon = svg(svg::Handle::from_memory(LOCK_SVG.as_bytes()))
            .width(10)
            .height(12);

        let subtitle = row![
            lock_icon,
            text("End-to-end encrypted")
                .size(13)
                .color(Color::from_rgb8(0x86, 0x96, 0xa0)),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let content = column![
            wa_logo,
            Space::with_height(24),
            progress_bar,
            Space::with_height(16),
            title,
            Space::with_height(8),
            subtitle,
        ]
        .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Color::from_rgb8(0x11, 0x1b, 0x21).into()),
                ..Default::default()
            })
            .into()
    }
}

// Custom Canvas widget for smooth sliding & clipped progress bar
struct ProgressBar {
    progress: f32,
}

impl<Message> canvas::Program<Message> for ProgressBar {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // Track (#2a3942)
        frame.fill_rectangle(
            iced::Point::ORIGIN,
            bounds.size(),
            Color::from_rgb8(0x2a, 0x39, 0x42),
        );

        // Sliding green fill (#00a884) — 40% width sliding from -40% to 100%
        let fill_width = bounds.width * 0.4;
        let x = -fill_width + (bounds.width + fill_width) * self.progress;

        frame.fill_rectangle(
            iced::Point::new(x, 0.0),
            iced::Size::new(fill_width, bounds.height),
            Color::from_rgb8(0x00, 0xa8, 0x84),
        );

        vec![frame.into_geometry()]
    }
}
