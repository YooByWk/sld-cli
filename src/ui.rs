use crate::app::App;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::Text,
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

pub fn ui(frame: &mut Frame, app: &App) {
    let all_area = frame.size();

    let vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // 단축키 안내 (최상단 1줄 고정)
            Constraint::Min(1),    // 메인 영역 (트리, 상태, 메모)
        ])
        .split(all_area);

    let help_area = vertical_chunks[0]; // 맨 윗줄이 헬프 영역
    let main_area = vertical_chunks[1]; // 그 아래가 메인 영역

    // 헬프 텍스트 (최상단)
    let help_text = "↑↓ 이동 | Enter 수정 | c 추가 | →/← 메모 | d/k 완료 | h 숨기기 | y 복사 | e 내보내기 | R 루트 추가 | ; 강제 리렌더링 | q 종료";
    let help = Paragraph::new(help_text).style(Style::default().fg(Color::Cyan));
    frame.render_widget(help, help_area);

    let (list_status_area, memo_area);

    if app.show_memo {
        let horizontal_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(60), // 왼쪽: 트리 + 상태 (60%)
                Constraint::Percentage(40), // 오른쪽: 메모 뷰 (40%)
            ])
            .split(main_area);

        list_status_area = horizontal_chunks[0];
        memo_area = Some(horizontal_chunks[1]);
    } else {
        list_status_area = main_area;
        memo_area = None;
    }

    let list_status_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),    // 트리 리스트
            Constraint::Length(1), // 상태 메시지
        ])
        .split(list_status_area);

    let list_area = list_status_chunks[0];
    let status_area = list_status_chunks[1];

    let list_items: Vec<ListItem> = app
        .all_nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let is_selected = i == app.selected_index;

            let mut style = if n.status == "DONE" {
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(ratatui::style::Modifier::CROSSED_OUT)
            } else {
                Style::default().fg(Color::White)
            };

            if is_selected {
                style = style
                    .bg(Color::Rgb(50, 50, 50))
                    .add_modifier(ratatui::style::Modifier::BOLD);
            }

            ListItem::new(Text::from(n.display_string(is_selected))).style(style)
        })
        .collect();

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" SLD Specification Tree ")
                .border_type(BorderType::Rounded),
        )
        .highlight_style(Style::default().fg(Color::Yellow))
        .highlight_symbol("");

    frame.render_widget(list, list_area);

    let status_style = if app.status_message.starts_with("X") || app.status_message.starts_with("X")
    {
        Style::default().fg(Color::Red)
    } else if app.status_message.starts_with("W") || app.status_message.starts_with("⚠") {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Green)
    };

    let status = Paragraph::new(app.status_message.clone()).style(status_style);
    frame.render_widget(status, status_area);

    if let Some(area) = memo_area {
        let selected_node = &app.all_nodes[app.selected_index];

        let header = format!(" [{}] {}", selected_node.node_type, selected_node.title);
        let content = format!(" {}\n\n{}", header, selected_node.memo);

        let memo_paragraph = Paragraph::new(content)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" 📝 Node Memo ")
                    .border_type(BorderType::Rounded),
            )
            .style(Style::default().fg(Color::Yellow))
            .wrap(ratatui::widgets::Wrap { trim: false });

        frame.render_widget(memo_paragraph, area);
    }
}
