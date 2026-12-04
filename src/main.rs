#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod pgn;
mod screenshot;
mod style;

use std::path::PathBuf;
use std::sync::LazyLock;

use iced::keyboard::{self, Key, key::Named};
use iced::widget::{
    button, center, column, container, mouse_area, opaque, radio, responsive, row, scrollable,
    space, stack, svg, text, text_input,
};
use iced::widget::selector;
use iced::window;
use iced::{Center, Color, Element, Fill, Rectangle, Size, Subscription, Task, Theme};
use shakmaty::{Board, Color as PieceColor, File, Rank, Role, Square};

use analysis::{Heatmap, Side, parse_board};
use pgn::Game;

const STARTING_POSITION: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
const GITHUB_URL: &str = "https://github.com/tlee753/chess-visualizer";
const WEBSITE_URL: &str = "http://tlee753.com/";

const BOARD_ID: &str = "board";
const BOARD_PADDING: f32 = 10.0;
const SIDEBAR_MIN_WIDTH: f32 = 420.0;
const MIN_BOARD_SIZE: f32 = 160.0;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Chess Visualizer")
        .theme(App::theme)
        .subscription(App::subscription)
        .window_size(Size::new(1600.0, 900.0))
        .font(style::LEXEND_BYTES)
        .default_font(style::LEXEND)
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dialog {
    About,
    Instructions,
    Shortcuts,
}

#[derive(Debug, Clone)]
enum Message {
    GamePathChanged(String),
    OpenFile,
    ImportGame,
    RestartGame,
    PreviousMove,
    NextMove,
    PositionChanged(String),
    ShowHeatmap,
    ResetBoard,
    ClearText,
    StartingPosition,
    SideSelected(Side),
    ToggleDarkMode,
    ToggleFullscreen,
    ShowDialog(Dialog),
    CloseDialog,
    OpenUrl(&'static str),
    Screenshot,
    ScreenshotTaken(window::Screenshot, Option<Rectangle>),
}

struct App {
    game_path: String,
    /// File stem of the imported game, used to name screenshots.
    game_name: Option<String>,
    game: Option<Game>,
    status: String,
    position: String,
    /// The position currently drawn, and whether its heat map is shown.
    board: Option<Board>,
    show_heat: bool,
    error: Option<String>,
    side: Side,
    notepad: String,
    dark_mode: bool,
    fullscreen: bool,
    dialog: Option<Dialog>,
}

impl App {
    fn new() -> Self {
        Self {
            game_path: String::new(),
            game_name: None,
            game: None,
            status: "No game imported".into(),
            position: String::new(),
            board: None,
            show_heat: false,
            error: None,
            side: Side::Both,
            notepad: EXAMPLE_POSITIONS.into(),
            dark_mode: true,
            fullscreen: false,
            dialog: None,
        }
    }

    fn theme(&self) -> Theme {
        if self.dark_mode { style::DARK.clone() } else { style::LIGHT.clone() }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::GamePathChanged(path) => self.game_path = path,
            Message::OpenFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Open PGN File")
                    .add_filter("PGN", &["pgn"])
                    .pick_file()
                {
                    self.game_path = path.display().to_string();
                    self.import_game();
                }
            }
            Message::ImportGame => self.import_game(),
            Message::RestartGame => self.step_game(Game::restart),
            Message::PreviousMove => self.step_game(Game::back),
            Message::NextMove => self.step_game(Game::forward),
            Message::PositionChanged(position) => self.position = position,
            Message::ShowHeatmap => self.show_heatmap(),
            Message::ResetBoard => self.show_heat = false,
            Message::ClearText => {
                self.position.clear();
                self.board = None;
                self.error = None;
            }
            Message::StartingPosition => {
                self.position = STARTING_POSITION.into();
                self.show_heatmap();
            }
            Message::SideSelected(side) => {
                self.side = side;
                self.show_heatmap();
            }
            Message::ToggleDarkMode => self.dark_mode = !self.dark_mode,
            Message::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                let mode = if self.fullscreen {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                return window::latest().and_then(move |id| window::set_mode(id, mode));
            }
            Message::ShowDialog(dialog) => self.dialog = Some(dialog),
            Message::CloseDialog => self.dialog = None,
            Message::OpenUrl(url) => {
                let _ = open::that_detached(url);
            }
            Message::Screenshot => {
                if self.dialog.is_some() {
                    return Task::none();
                }
                return selector::find(selector::id(BOARD_ID)).then(|target| {
                    let bounds = target.map(|t| t.bounds());
                    window::latest()
                        .and_then(window::screenshot)
                        .map(move |shot| Message::ScreenshotTaken(shot, bounds))
                });
            }
            Message::ScreenshotTaken(shot, bounds) => {
                self.status = match bounds
                    .ok_or_else(|| "Could not find the board".to_string())
                    .and_then(|b| screenshot::save(&shot, b, self.screenshot_name().as_deref()))
                {
                    Ok(path) => format!(
                        "Saved {} next to the program",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    Err(e) => format!("Screenshot failed: {e}"),
                };
            }
        }
        Task::none()
    }

    fn import_game(&mut self) {
        let raw = self.game_path.trim();
        if raw.is_empty() {
            return;
        }
        let mut path = PathBuf::from(raw);
        if path.extension().is_none_or(|ext| ext != "pgn") {
            path.set_extension("pgn");
        }

        let result = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| Game::parse(&text).map(|game| (text, game)));

        match result {
            Ok((text, game)) => {
                let file_name = path.file_name().unwrap_or_default().to_string_lossy();
                self.status = format!("Imported {file_name}");
                self.game_name = path.file_stem().map(|s| s.to_string_lossy().into_owned());
                self.notepad = text;
                self.position = game.fen();
                self.game = Some(game);
                self.show_heatmap();
            }
            Err(e) => self.status = format!("Could not import {}: {e}", path.display()),
        }
    }

    /// `<game>-ply-<n>` while showing a position from the imported game.
    fn screenshot_name(&self) -> Option<String> {
        let game = self.game.as_ref()?;
        if game.fen() != self.position {
            return None;
        }
        let name = self.game_name.as_deref().unwrap_or("game");
        Some(format!("{name}-ply-{}", game.progress().0))
    }

    fn step_game(&mut self, step: fn(&mut Game)) {
        if let Some(game) = &mut self.game {
            step(game);
            self.position = game.fen();
            self.show_heatmap();
        }
    }

    fn show_heatmap(&mut self) {
        if self.position.trim().is_empty() {
            return;
        }
        match parse_board(&self.position) {
            Ok(board) => {
                self.board = Some(board);
                self.show_heat = true;
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        // `listen` only yields keys no widget captured, so typing in a text
        // field never triggers a shortcut.
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. }
                if !modifiers.command() && !modifiers.alt() =>
            {
                shortcut(key)
            }
            _ => None,
        })
    }

    fn view(&self) -> Element<'_, Message> {
        let heatmap = self
            .board
            .as_ref()
            .filter(|_| self.show_heat)
            .map(|board| Heatmap::new(board, self.side));

        // The board takes the full height first; the sidebar gets what's left,
        // but never less than its minimum width.
        let content = responsive(move |size| {
            let side = (size.height - 2.0 * BOARD_PADDING)
                .min(size.width - SIDEBAR_MIN_WIDTH - 2.0 * BOARD_PADDING)
                .max(MIN_BOARD_SIZE);
            let square = ((side - 9.0 * style::SQUARE_GAP) / 8.0).floor();
            row![
                container(board_view(self.board.as_ref(), heatmap.as_ref(), square))
                    .padding(BOARD_PADDING),
                self.sidebar(),
            ]
            .into()
        });

        let page = container(column![self.toolbar(), content].spacing(6)).padding(8);

        match self.dialog {
            None => page.into(),
            Some(dialog) => stack![page, modal(dialog)].into(),
        }
    }

    fn toolbar(&self) -> Element<'_, Message> {
        let item = |label: &'static str, message: Message| {
            button(text(label).size(13))
                .padding([6, 10])
                .style(style::link_button)
                .on_press(message)
        };
        container(
            row![
                item("Open File", Message::OpenFile),
                item("Heatmap", Message::ShowHeatmap),
                item(
                    if self.fullscreen { "Exit Full Screen" } else { "Full Screen" },
                    Message::ToggleFullscreen
                ),
                item(
                    if self.dark_mode { "Light Mode" } else { "Dark Mode" },
                    Message::ToggleDarkMode
                ),
                space::horizontal(),
                item("Instructions", Message::ShowDialog(Dialog::Instructions)),
                item("Keyboard Shortcuts", Message::ShowDialog(Dialog::Shortcuts)),
                item("About", Message::ShowDialog(Dialog::About)),
            ]
            .spacing(2),
        )
        .padding(4)
        .width(Fill)
        .style(style::toolbar)
        .into()
    }

    fn sidebar(&self) -> Element<'_, Message> {
        let action = |label: &'static str, message: Message| {
            button(text(label).size(13))
                .padding([8, 14])
                .style(style::primary_button)
                .on_press(message)
        };

        let score = self
            .board
            .as_ref()
            .filter(|_| self.show_heat)
            .map_or(0, |board| Heatmap::new(board, self.side).score());

        let progress = self.game.as_ref().map(|game| {
            let (ply, total) = game.progress();
            text(format!("Move {} of {}", ply.div_ceil(2), total.div_ceil(2))).size(13)
        });

        let sides = row![
            radio("Both", Side::Both, Some(self.side), Message::SideSelected),
            radio("White", Side::White, Some(self.side), Message::SideSelected),
            radio("Black", Side::Black, Some(self.side), Message::SideSelected),
        ]
        .spacing(16);

        let footer = row![
            button(text("GitHub").size(13))
                .style(style::link_button)
                .on_press(Message::OpenUrl(GITHUB_URL)),
            button(text("tlee753.com").size(13))
                .style(style::link_button)
                .on_press(Message::OpenUrl(WEBSITE_URL)),
        ];

        column![
            row![
                text_input("Enter game file here", &self.game_path)
                    .on_input(Message::GamePathChanged)
                    .padding(8)
                    .style(style::input)
                    .on_submit(Message::ImportGame),
                action("Open File", Message::OpenFile),
            ]
            .spacing(8)
            .align_y(Center),
            row![
                action("Import Game", Message::ImportGame),
                action("Restart Game", Message::RestartGame),
                action("Previous Move", Message::PreviousMove),
                action("Next Move", Message::NextMove),
            ]
            .spacing(8)
            .wrap(),
            row![text(&self.status).size(13).style(style::muted).width(Fill)]
                .push(progress)
                .spacing(12),
            text_input("Enter position here", &self.position)
                .on_input(Message::PositionChanged)
                .padding(8)
                .style(style::input)
                .on_submit(Message::ShowHeatmap),
            self.error
                .as_ref()
                .map(|e| text(e).size(13).style(text::danger)),
            row![
                action("Display Heatmap", Message::ShowHeatmap),
                action("Reset Board", Message::ResetBoard),
                action("Clear Text", Message::ClearText),
                action("Starting Position", Message::StartingPosition),
                action("Screenshot", Message::Screenshot),
            ]
            .spacing(8)
            .wrap(),
            sides,
            text(format!("Score: {score}")),
            // Sized to its text; only scrolls once that no longer fits the window.
            container(scrollable(text(&self.notepad).size(13)).width(Fill))
                .padding(12)
                .width(Fill)
                .style(style::panel),
            space::vertical(),
            footer,
        ]
        .spacing(12)
        .padding([4, 10])
        .width(Fill)
        .into()
    }
}

fn shortcut(key: Key) -> Option<Message> {
    match key.as_ref() {
        Key::Named(Named::ArrowLeft | Named::ArrowDown) => Some(Message::PreviousMove),
        Key::Named(Named::ArrowRight | Named::ArrowUp) => Some(Message::NextMove),
        Key::Named(Named::Escape) => Some(Message::CloseDialog),
        Key::Character(c) => match c.to_ascii_lowercase().as_str() {
            "k" => Some(Message::PreviousMove),
            "j" => Some(Message::NextMove),
            "h" => Some(Message::ShowHeatmap),
            "r" => Some(Message::RestartGame),
            "c" => Some(Message::ResetBoard),
            "w" => Some(Message::SideSelected(Side::White)),
            "b" => Some(Message::SideSelected(Side::Black)),
            "t" => Some(Message::SideSelected(Side::Both)),
            "o" => Some(Message::OpenFile),
            "f" => Some(Message::ToggleFullscreen),
            "d" => Some(Message::ToggleDarkMode),
            "s" => Some(Message::Screenshot),
            _ => None,
        },
        _ => None,
    }
}

fn board_view<'a>(
    board: Option<&Board>,
    heatmap: Option<&Heatmap>,
    size: f32,
) -> Element<'a, Message> {
    let ranks = (0..8).rev().map(|rank| {
        let squares = (0..8).map(|file| {
            let square = Square::from_coords(File::new(file), Rank::new(rank));
            let color = heatmap
                .and_then(|map| heat_color(map, square))
                .unwrap_or(if square.is_light() { LIGHT_SQUARE } else { DARK_SQUARE });

            let piece = board.and_then(|b| b.piece_at(square)).map(|piece| {
                svg(PIECES[piece_index(piece.color, piece.role)].clone())
                    .width(Fill)
                    .height(Fill)
            });

            container(piece)
                .width(size)
                .height(size)
                .style(style::square(color))
                .into()
        });
        row(squares).spacing(style::SQUARE_GAP).into()
    });

    container(column(ranks).spacing(style::SQUARE_GAP))
        .padding(style::SQUARE_GAP)
        .style(style::board_frame)
        .id(BOARD_ID)
        .into()
}

const LIGHT_SQUARE: Color = Color::from_rgb8(0xf8, 0xf8, 0xff);
const DARK_SQUARE: Color = Color::from_rgb8(0xbb, 0xbb, 0xbb);
const TENSION: Color = Color::from_rgb8(0xff, 0xfc, 0x66);
const WHITE_SHADES: [Color; 4] = [
    Color::from_rgb8(0x88, 0xfa, 0x4e),
    Color::from_rgb8(0x61, 0xd8, 0x36),
    Color::from_rgb8(0x1d, 0xb1, 0x00),
    Color::from_rgb8(0x01, 0x71, 0x00),
];
const BLACK_SHADES: [Color; 4] = [
    Color::from_rgb8(0xff, 0x96, 0x8d),
    Color::from_rgb8(0xff, 0x64, 0x4e),
    Color::from_rgb8(0xee, 0x22, 0x0c),
    Color::from_rgb8(0xb5, 0x17, 0x00),
];

fn heat_color(map: &Heatmap, square: Square) -> Option<Color> {
    let control = map.control(square);
    let shade = |n: i32| (n.unsigned_abs() as usize).min(4) - 1;
    match control {
        0 if map.tension(square) => Some(TENSION),
        0 => None,
        n if n > 0 => Some(WHITE_SHADES[shade(n)]),
        n => Some(BLACK_SHADES[shade(n)]),
    }
}

fn piece_index(color: PieceColor, role: Role) -> usize {
    let offset = if color == PieceColor::White { 0 } else { 6 };
    offset + (role as usize - 1)
}

/// Indexed by `piece_index`: white pawn..king, then black pawn..king.
static PIECES: LazyLock<[svg::Handle; 12]> = LazyLock::new(|| {
    macro_rules! piece {
        ($name:literal) => {
            svg::Handle::from_memory(include_bytes!(concat!("pieces/", $name, ".svg")).as_slice())
        };
    }
    [
        piece!("wP"), piece!("wN"), piece!("wB"), piece!("wR"), piece!("wQ"), piece!("wK"),
        piece!("bP"), piece!("bN"), piece!("bB"), piece!("bR"), piece!("bQ"), piece!("bK"),
    ]
});

fn modal<'a>(dialog: Dialog) -> Element<'a, Message> {
    let (title, body) = match dialog {
        Dialog::About => ("About Chess Visualizer", ABOUT),
        Dialog::Instructions => ("Instructions", INSTRUCTIONS),
        Dialog::Shortcuts => ("Keyboard Shortcuts", SHORTCUTS),
    };

    let card = container(
        column![
            text(title).size(20),
            text(body),
            button("Close")
                .padding([8, 18])
                .style(style::primary_button)
                .on_press(Message::CloseDialog),
        ]
        .spacing(16)
        .align_x(Center),
    )
    .padding(24)
    .max_width(520)
    .style(style::card);

    opaque(
        mouse_area(center(opaque(card)).style(style::backdrop))
        .on_press(Message::CloseDialog),
    )
}

const EXAMPLE_POSITIONS: &str = "Example FEN positions:

Opera Game Mate:
1n1Rkb1r/p4ppp/4q3/4p1B1/4P3/8/PPP2PPP/2K5

Back Rank Checkmate:
R5k1/5ppp/8/8/8/8/8/6K1

Game of the Century Checkmate:
1Q6/5pk1/2p3p1/1p2N2p/1b5P/1bn5/2r3P1/2K5";

const ABOUT: &str = "Chess Visualizer was designed and created by tlee753. It is licensed under the MIT open source license for use, modification, and reproduction. Piece artwork by Colin M.L. Burnett (CC BY-SA 3.0).\n\nThank you for using Chess Visualizer!";

const INSTRUCTIONS: &str = "Choose a PGN game file with \"Open File\", or type the beginning of a FEN string into the position box, then click \"Display Heatmap\".\n\nGreen squares are controlled by white: the stronger the green, the stronger the control. Red squares are controlled by black. Yellow squares are under tension: white and black control them equally. Grey or white squares are not controlled by either side.\n\nUse J/K or the arrow keys to step through a game, R to restart, H to show the heatmap and C to clear it.";

const SHORTCUTS: &str = "J / → / ↑: Next move
K / ← / ↓: Previous move
H: Display heat map
R: Restart game
C: Clear heat map
W: White heat map
B: Black heat map
T: Combined heat map
O: Open file
F: Toggle full screen
D: Toggle dark mode
S: Save board screenshot
Esc: Close dialog";
