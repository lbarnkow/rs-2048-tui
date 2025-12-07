use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::Text,
    widgets::Block,
};

use crate::{board::Board, controller::Controller};

const CELL_WIDTH: u16 = 7;
const CELL_HEIGHT: u16 = 4;

const COLOR_BACKDROP: Color = Color::Rgb(24, 26, 27);
const COLOR_BOARD_BACKDROP: Color = Color::Rgb(156, 139, 124);
const COLORS: [Color; 12] = [
    Color::Rgb(189, 172, 151),
    Color::Rgb(238, 228, 218),
    Color::Rgb(237, 224, 200),
    Color::Rgb(242, 177, 121),
    Color::Rgb(245, 149, 99),
    Color::Rgb(246, 124, 96),
    Color::Rgb(246, 94, 59),
    Color::Rgb(237, 207, 115),
    Color::Rgb(237, 204, 98),
    Color::Rgb(237, 200, 80),
    Color::Rgb(237, 197, 63),
    Color::Rgb(237, 194, 45),
];

pub fn render(frame: &mut Frame, controller: &Controller) {
    render_backdrop(frame);

    let b_w =
        u16::try_from(controller.board().width()).expect("Integer overflow!") * CELL_WIDTH + 2;
    let b_h =
        u16::try_from(controller.board().height()).expect("Integer overflow!") * CELL_HEIGHT + 2;
    let rect = Rect::new(0, 0, b_w, b_h);
    render_board(frame, rect, controller);

    let exit_label = Text::raw("Ctrl + q -> Quit game")
        .bg(COLOR_BACKDROP)
        .fg(Color::White);
    frame.render_widget(
        exit_label,
        Rect::new(rect.x + rect.width + 2, rect.y + 2, 100, 100), //Rect::new(rect.x + rect.width + 2, rect.y + rect.height + 2, 100, 1),
    );
}

fn render_backdrop(frame: &mut Frame) {
    frame.render_widget(Block::default().bg(COLOR_BACKDROP), frame.area());
}

fn render_board(frame: &mut Frame, rect: Rect, controller: &Controller) {
    render_board_border(frame, rect);
    render_board_cells(
        frame,
        Rect::new(rect.x + 1, rect.y + 1, rect.width - 2, rect.height - 2),
        controller.board(),
    );
}

fn render_board_border(frame: &mut Frame, rect: Rect) {
    let w = (rect.width - 2) as usize;

    let widget = Text::raw(format!("▗{:▄^w$}▖", ""))
        .bg(COLOR_BACKDROP)
        .fg(COLOR_BOARD_BACKDROP);
    frame.render_widget(widget, Rect::new(rect.x, rect.y, rect.width, 1));

    for y in 1..(rect.height - 1) {
        let widget = Text::raw(format!("▐{:█^w$}▌", ""))
            .bg(COLOR_BACKDROP)
            .fg(COLOR_BOARD_BACKDROP);
        frame.render_widget(widget, Rect::new(rect.x, rect.y + y, rect.width, 1));
    }

    let widget = Text::raw(format!("▝{:▀^w$}▘", ""))
        .bg(COLOR_BACKDROP)
        .fg(COLOR_BOARD_BACKDROP);
    frame.render_widget(
        widget,
        Rect::new(rect.x, rect.y + rect.height - 1, rect.width, 1),
    );
}

fn render_board_cells(frame: &mut Frame, rect: Rect, board: &Board) {
    let b_h = u16::try_from(board.height()).expect("Integer overflow!");
    let b_w = u16::try_from(board.width()).expect("Integer overflow!");

    let c_w = (CELL_WIDTH - 2) as usize;

    for y in 0..b_h {
        for x in 0..b_w {
            let cell_idx = y as usize * board.width() + x as usize;

            let fg = if board.cells()[cell_idx] >= 8 {
                Color::White
            } else {
                Color::Rgb(119, 110, 101)
            };
            let bg = match board.cells()[cell_idx] {
                2 => COLORS[1],
                4 => COLORS[2],
                8 => COLORS[3],
                16 => COLORS[4],
                32 => COLORS[5],
                64 => COLORS[6],
                128 => COLORS[7],
                256 => COLORS[8],
                512 => COLORS[9],
                1024 => COLORS[10],
                2048 => COLORS[11],
                _ => COLORS[0],
            };

            frame.render_widget(
                Text::raw(format!("▗{:▄^c_w$}▖", ""))
                    .fg(bg)
                    .bg(COLOR_BOARD_BACKDROP),
                Rect::new(x * CELL_WIDTH + 1, y * CELL_HEIGHT + 1, CELL_WIDTH, 1),
            );
            frame.render_widget(
                Text::raw(format!("▐{:█^c_w$}▌", ""))
                    .fg(bg)
                    .bg(COLOR_BOARD_BACKDROP),
                Rect::new(x * CELL_WIDTH + 1, y * CELL_HEIGHT + 1 + 1, CELL_WIDTH, 1),
            );
            frame.render_widget(
                Text::raw(format!("▐{:█^c_w$}▌", ""))
                    .fg(bg)
                    .bg(COLOR_BOARD_BACKDROP),
                Rect::new(x * CELL_WIDTH + 1, y * CELL_HEIGHT + 2 + 1, CELL_WIDTH, 1),
            );

            frame.render_widget(
                Text::raw(format!(
                    "{: ^c_w$}",
                    if board.cells()[cell_idx] > 0 {
                        board.cells()[cell_idx].to_string()
                    } else {
                        String::new()
                    }
                ))
                .fg(fg)
                .bg(bg)
                .bold(),
                Rect::new(
                    x * CELL_WIDTH + 1 + 1,
                    y * CELL_HEIGHT + 2 + 1,
                    CELL_WIDTH - 2,
                    1,
                ),
            );
            frame.render_widget(
                Text::raw(format!("▝{:▀^c_w$}▘", ""))
                    .fg(bg)
                    .bg(COLOR_BOARD_BACKDROP),
                Rect::new(x * CELL_WIDTH + 1, y * CELL_HEIGHT + 3 + 1, CELL_WIDTH, 1),
            );
        }
    }
}
