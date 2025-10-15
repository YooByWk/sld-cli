use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::Text,
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
    Frame,
};
use crate::app::App;

pub fn ui(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1), // 트리 리스트
            Constraint::Length(1), // 상태 메시지
            Constraint::Length(2), // 단축키 안내
        ])
        .split(frame.size());

    let list_items: Vec<ListItem> = app.all_nodes.iter().enumerate().map(|(i, n)| {
        let is_selected = i == app.selected_index;

        let mut style = if n.status == "DONE" {
            Style::default().fg(Color::DarkGray).add_modifier(ratatui::style::Modifier::CROSSED_OUT)
        } else {
            Style::default().fg(Color::White)
        };

        if is_selected {
            style = style.bg(Color::Rgb(50, 50, 50)).add_modifier(ratatui::style::Modifier::BOLD);
        }

        ListItem::new(Text::from(n.display_string(is_selected))).style(style)
    }).collect();

    let list = List::new(list_items)
        .block(Block::default().borders(Borders::ALL).title(" SLD Specification Tree ").border_type(BorderType::Rounded))
        .highlight_style(Style::default().fg(Color::Yellow))
        .highlight_symbol("");

    frame.render_widget(list, chunks[0]);


    let status_style = if app.status_message.starts_with("X") || app.status_message.starts_with("F") {
        Style::default().fg(Color::Red)
    } else if app.status_message.starts_with("W") {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Green)
    };

    let status = Paragraph::new(app.status_message.clone())
        .style(status_style);
    frame.render_widget(status, chunks[1]);

    let help_text = "↑↓ 이동 | Enter 편집 | c 추가 | d/k 완료 | h 숨기기 | y 복사 | e 내보내기 | i 초기화 | q 종료";
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Cyan));
    frame.render_widget(help, chunks[2]);
}