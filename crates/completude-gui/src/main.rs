#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use completude_core::{
    BibleEngine, InterlinearWord, StrongEngine, StrongSearchResult, VerseReference,
};
use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, mouse_area, row, scrollable,
    text, text_input, Column, Row,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Task, Theme};
use std::collections::HashSet;
use std::sync::Arc;

const BIBLIA_PATH: &str = "biblia.xlsx";
const STRONG_PATH: &str = "Dicionário Strong AMG.docx";
const MAX_STRONG_RESULTS: usize = 60;

pub fn main() -> iced::Result {
    iced::application(
        "Completude — Plataforma de Exegese Bíblica",
        CompletudeApp::update,
        CompletudeApp::view,
    )
    .theme(CompletudeApp::theme)
    .window_size((1180.0, 760.0))
    .run_with(CompletudeApp::new)
}

#[derive(Debug, Clone)]
enum Message {
    BibleLoaded(Result<Arc<BibleEngine>, String>),
    StrongLoaded(Result<Arc<StrongEngine>, String>),
    VerseInputChanged(String),
    SubmitVerseSearch,
    ToggleWordCascade(usize),
    OpenStrongWithTerm(String),
    ToggleStrongPanel,
    StrongInputChanged(String),
    SubmitStrongSearch,
    ToggleTheme,
}

struct CompletudeApp {
    dark_mode: bool,

    bible_engine: Option<Arc<BibleEngine>>,
    bible_status: String,

    strong_engine: Option<Arc<StrongEngine>>,
    strong_status: String,

    verse_query: String,
    verse_title: String,
    verse_words: Vec<InterlinearWord>,
    expanded_indices: HashSet<usize>,

    strong_panel_open: bool,
    strong_query: String,
    strong_result: Option<StrongSearchResult>,
}

impl CompletudeApp {
    fn new() -> (Self, Task<Message>) {
        let app = Self {
            dark_mode: true,
            bible_engine: None,
            bible_status: "Carregando base bíblica...".to_string(),
            strong_engine: None,
            strong_status: "Carregando Strong...".to_string(),
            verse_query: String::new(),
            verse_title: "Digite uma referência bíblica acima (ex: Gn 1:1)".to_string(),
            verse_words: Vec::new(),
            expanded_indices: HashSet::new(),
            strong_panel_open: false,
            strong_query: String::new(),
            strong_result: None,
        };

        let load_bible = Task::perform(
            async {
                BibleEngine::load_from_xlsx(BIBLIA_PATH)
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            },
            Message::BibleLoaded,
        );

        let load_strong = Task::perform(
            async {
                StrongEngine::load_from_docx(STRONG_PATH)
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            },
            Message::StrongLoaded,
        );

        (app, Task::batch([load_bible, load_strong]))
    }

    fn theme(&self) -> Theme {
        if self.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::BibleLoaded(Ok(engine)) => {
                self.bible_status = format!(
                    "Bíblia: {} palavras ({} versículos)",
                    engine.total_words(),
                    engine.total_verses()
                );
                self.bible_engine = Some(engine);
                if self.verse_words.is_empty() && !self.verse_query.trim().is_empty() {
                    self.run_verse_search();
                }
            }
            Message::BibleLoaded(Err(err)) => {
                self.bible_status = format!("Erro Bíblia: {err}");
            }
            Message::StrongLoaded(Ok(engine)) => {
                self.strong_status = format!("Strong: {} parágrafos", engine.total_paragraphs());
                self.strong_engine = Some(engine);
                if self.strong_panel_open && !self.strong_query.trim().is_empty() {
                    self.run_strong_search();
                }
            }
            Message::StrongLoaded(Err(err)) => {
                self.strong_status = format!("Erro Strong: {err}");
            }
            Message::VerseInputChanged(val) => {
                self.verse_query = val;
            }
            Message::SubmitVerseSearch => {
                self.run_verse_search();
            }
            Message::ToggleWordCascade(idx) => {
                if !self.expanded_indices.remove(&idx) {
                    self.expanded_indices.insert(idx);
                }
            }
            Message::OpenStrongWithTerm(term) => {
                self.strong_panel_open = true;
                self.strong_query = term;
                self.run_strong_search();
            }
            Message::ToggleStrongPanel => {
                self.strong_panel_open = !self.strong_panel_open;
            }
            Message::StrongInputChanged(val) => {
                self.strong_query = val;
            }
            Message::SubmitStrongSearch => {
                self.run_strong_search();
            }
            Message::ToggleTheme => {
                self.dark_mode = !self.dark_mode;
            }
        }
        Task::none()
    }

    fn run_verse_search(&mut self) {
        self.expanded_indices.clear();
        self.verse_words.clear();

        let Some(engine) = &self.bible_engine else {
            self.verse_title = "Aguarde o carregamento da base bíblica...".to_string();
            return;
        };

        let Some(reference) = VerseReference::parse(&self.verse_query) else {
            self.verse_title = "Formato inválido. Use: Ge 1:1, Ge 1.1 ou Ge 1 1".to_string();
            return;
        };

        let words = engine.search_verse(&reference);
        if words.is_empty() {
            self.verse_title = format!("Versículo não encontrado: {}", reference.display_title());
        } else {
            self.verse_title = reference.display_title();
            self.verse_words = words;
        }
    }

    fn run_strong_search(&mut self) {
        let Some(engine) = &self.strong_engine else {
            self.strong_result = None;
            return;
        };

        if self.strong_query.trim().is_empty() {
            self.strong_result = None;
            return;
        }

        self.strong_result = Some(engine.search(&self.strong_query, MAX_STRONG_RESULTS));
    }

    fn view(&self) -> Element<'_, Message> {
        let header = self.view_header();

        let main_pane = self.view_bible_pane();

        let body: Element<'_, Message> = if self.strong_panel_open {
            row![
                container(main_pane).width(Length::FillPortion(6)).height(Length::Fill),
                container(self.view_strong_pane())
                    .width(Length::FillPortion(4))
                    .height(Length::Fill)
                    .padding(Padding {
                        top: 0.0,
                        right: 0.0,
                        bottom: 0.0,
                        left: 12.0,
                    }),
            ]
            .height(Length::Fill)
            .into()
        } else {
            container(main_pane)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        };

        let footer = row![
            text(&self.bible_status).size(12),
            text("  •  ").size(12),
            text(&self.strong_status).size(12),
            horizontal_space(),
            text("Clique esquerdo: transliteração  |  Clique direito: buscar no Strong").size(12),
        ]
        .padding([6, 14])
        .align_y(Alignment::Center);

        column![header, horizontal_rule(1), body, horizontal_rule(1), footer]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_header(&self) -> Element<'_, Message> {
        let strong_label = if self.strong_panel_open {
            "Fechar Strong"
        } else {
            "Dicionário Strong AMG"
        };

        let theme_label = if self.dark_mode { "Tema Claro" } else { "Tema Escuro" };

        row![
            text("אֵת Completude").size(22),
            text("Exegese Bíblica Nativa").size(13),
            horizontal_space(),
            button(text(strong_label).size(14))
                .on_press(Message::ToggleStrongPanel)
                .padding([8, 14]),
            button(text(theme_label).size(14))
                .on_press(Message::ToggleTheme)
                .padding([8, 14]),
        ]
        .spacing(12)
        .padding([12, 16])
        .align_y(Alignment::Center)
        .into()
    }

    fn view_bible_pane(&self) -> Element<'_, Message> {
        let search_row = row![
            text_input(
                "Referência Bíblica (ex: Gn 1:1, Gn 1.1 ou Gn 1 1)",
                &self.verse_query,
            )
            .on_input(Message::VerseInputChanged)
            .on_submit(Message::SubmitVerseSearch)
            .padding(12)
            .size(16)
            .width(Length::Fill),
            button(text("Buscar").size(16))
                .on_press(Message::SubmitVerseSearch)
                .padding([12, 20]),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let title = container(text(&self.verse_title).size(20))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding([8, 0]);

        // Render Hebrew word cards Right-to-Left (Posição 1 on the far right)
        let mut rtl_row = Row::new().spacing(10).align_y(Alignment::Start);
        rtl_row = rtl_row.push(horizontal_space());

        for (idx, word) in self.verse_words.iter().enumerate().rev() {
            rtl_row = rtl_row.push(self.view_word_card(idx, word));
        }

        let words_area = scrollable(
            container(rtl_row)
                .padding(16)
                .width(Length::Shrink)
                .align_x(Alignment::End),
        )
        .direction(scrollable::Direction::Both {
            vertical: scrollable::Scrollbar::default(),
            horizontal: scrollable::Scrollbar::default(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

        column![search_row, title, words_area]
            .spacing(12)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_word_card<'a>(&'a self, idx: usize, word: &'a InterlinearWord) -> Element<'a, Message> {
        let expanded = self.expanded_indices.contains(&idx);
        let dark = self.dark_mode;

        let mut card_col = Column::new()
            .spacing(4)
            .align_x(Alignment::Center)
            .push(text(&word.hebraico).size(30));

        if expanded {
            let translit_label = if word.transliteracao.trim().is_empty() {
                "(sem transliteração)"
            } else {
                word.transliteracao.as_str()
            };
            card_col = card_col.push(text(translit_label).size(13));
            card_col = card_col.push(
                button(text("Strong").size(11))
                    .on_press(Message::OpenStrongWithTerm(word.hebraico.clone()))
                    .padding([3, 8]),
            );
        }

        let card_btn = button(card_col)
            .on_press(Message::ToggleWordCascade(idx))
            .padding([10, 14])
            .style(move |_theme, status| {
                let (bg, border_color, txt_color) = if dark {
                    let bg = match status {
                        button::Status::Hovered => Color::from_rgb(0.18, 0.24, 0.32),
                        button::Status::Pressed => Color::from_rgb(0.14, 0.20, 0.28),
                        _ => Color::from_rgb(0.13, 0.15, 0.19),
                    };
                    let border = match status {
                        button::Status::Hovered => Color::from_rgb(0.29, 0.62, 0.90),
                        _ => Color::from_rgb(0.25, 0.29, 0.36),
                    };
                    (bg, border, Color::from_rgb(0.94, 0.96, 0.99))
                } else {
                    let bg = match status {
                        button::Status::Hovered => Color::from_rgb(0.91, 0.96, 0.98),
                        button::Status::Pressed => Color::from_rgb(0.84, 0.92, 0.97),
                        _ => Color::WHITE,
                    };
                    let border = match status {
                        button::Status::Hovered => Color::from_rgb(0.20, 0.59, 0.86),
                        _ => Color::from_rgb(0.74, 0.76, 0.78),
                    };
                    (bg, border, Color::from_rgb(0.17, 0.24, 0.31))
                };

                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color: txt_color,
                    border: Border {
                        color: border_color,
                        width: 1.5,
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                }
            });

        mouse_area(card_btn)
            .on_right_press(Message::OpenStrongWithTerm(word.hebraico.clone()))
            .into()
    }

    fn view_strong_pane(&self) -> Element<'_, Message> {
        let dark = self.dark_mode;

        let search_row = row![
            text_input("Strong (ex: H7225 ou palavra)", &self.strong_query)
                .on_input(Message::StrongInputChanged)
                .on_submit(Message::SubmitStrongSearch)
                .padding(10)
                .size(14)
                .width(Length::Fill),
            button(text("Pesquisar").size(14))
                .on_press(Message::SubmitStrongSearch)
                .padding([10, 14]),
        ]
        .spacing(8);

        let results_content: Element<'_, Message> = if self.strong_engine.is_none() {
            text("Carregando Dicionário Strong AMG...").size(14).into()
        } else if let Some(res) = &self.strong_result {
            if res.entries.is_empty() {
                text(format!("Nenhuma entrada encontrada para '{}'.", res.query))
                    .size(14)
                    .into()
            } else {
                let mut col = Column::new().spacing(10);
                let mut summary = format!(
                    "{} ocorrência(s) encontrada(s) (exibindo {})",
                    res.total_matches,
                    res.entries.len()
                );
                if res.used_unpointed_fallback {
                    summary.push_str(" • busca sem sinais massoréticos");
                }
                col = col.push(text(summary).size(12));

                for entry in &res.entries {
                    let card = container(text(entry).size(14))
                        .padding(12)
                        .width(Length::Fill)
                        .style(move |_theme| container::Style {
                            background: Some(Background::Color(if dark {
                                Color::from_rgb(0.13, 0.15, 0.19)
                            } else {
                                Color::from_rgb(0.96, 0.97, 0.98)
                            })),
                            border: Border {
                                color: if dark {
                                    Color::from_rgb(0.24, 0.27, 0.33)
                                } else {
                                    Color::from_rgb(0.82, 0.85, 0.88)
                                },
                                width: 1.0,
                                radius: 6.0.into(),
                            },
                            ..Default::default()
                        });
                    col = col.push(card);
                }
                col.into()
            }
        } else {
            text("Digite um código Strong (ex: H7225) ou clique com o botão direito em uma palavra hebraica.")
                .size(14)
                .into()
        };

        let scrollable_results = scrollable(results_content)
            .width(Length::Fill)
            .height(Length::Fill);

        container(
            column![
                text("Dicionário Strong AMG").size(18),
                search_row,
                scrollable_results,
            ]
            .spacing(10)
            .height(Length::Fill),
        )
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
