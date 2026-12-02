//! Portfólio de Iago Leal: uma página em Rust puro, desenhada com Iced.

use iced::widget::{button, column, container, row, text};
use iced::{Center, Element, Fill, Theme};

fn main() -> iced::Result {
    iced::application(Portfolio::default, Portfolio::update, Portfolio::view)
        .title("Iago Leal — Portfólio")
        .theme(Portfolio::theme)
        .run()
}

/// Estado da página.
#[derive(Default)]
struct Portfolio {
    claro: bool,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    AlternarTema,
}

impl Portfolio {
    fn update(&mut self, message: Message) {
        match message {
            Message::AlternarTema => self.claro = !self.claro,
        }
    }

    fn theme(&self) -> Theme {
        if self.claro {
            Theme::Light
        } else {
            Theme::Dark
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let rotulo_tema = if self.claro {
            "Tema escuro"
        } else {
            "Tema claro"
        };

        let topo = row![
            text("Iago Leal").size(20),
            container(button(rotulo_tema).on_press(Message::AlternarTema)).align_right(Fill),
        ]
        .align_y(Center);

        let apresentacao = column![
            text("Iago Leal").size(56),
            text("Médico e desenvolvedor: sistemas em produção, à vista.").size(20),
            text("Vitrine em construção.").size(14),
        ]
        .spacing(12)
        .align_x(Center);

        column![topo, container(apresentacao).center(Fill)]
            .padding(24)
            .into()
    }
}
