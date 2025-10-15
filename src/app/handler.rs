use crate::app::{App, MAX_DEPTH, Msg, SPEC_FILE};
use crate::model::{CONTENT_DIR, SLDProject, SpecNode};
use anyhow::{Result, anyhow};
use arboard::Clipboard;
use chrono::{DateTime, Utc};
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::fs::{self, File};
use std::io::{self, Write, stdout};
use std::path::Path;
use crossterm::terminal::ClearType;

/// IO 헬퍼 (FS 접근)
pub fn load_project() -> Result<SLDProject> {
    let content = fs::read_to_string(SPEC_FILE)?;
    let project: SLDProject = serde_yaml::from_str(&content)
        .map_err(|e| anyhow!("YAML 파싱에 오류가 발생했습니다: {}", e))?;
    Ok(project)
}

pub fn save_project(project: &SLDProject) -> Result<()> {
    let yaml_string = serde_yaml::to_string(&project)
        .map_err(|e| anyhow!("YAML 직렬화 과정에서 오류가 발생했습니다: {}", e))?;
    fs::write(SPEC_FILE, yaml_string)?;
    Ok(())
}

/// 재귀 트리 순회 -> 노드 변경
pub fn find_node_mut<F>(node: &mut SpecNode, target_id: &str, callback: &mut F) -> bool
where
    F: FnMut(&mut SpecNode),
{
    if node.id == target_id {
        callback(node);
        return true;
    }
    if let Some(children) = node.children.as_mut() {
        for child in children.iter_mut() {
            if find_node_mut(child, target_id, callback) {
                return true;
            }
        }
    }
    false
}

fn prompt_input(prompt: &str, default_value: &str) -> io::Result<String> {
    println!("{} (현재: {})", prompt, default_value);
    print!("> ");
    let _ = stdout().flush();
    let mut input = String::new();

    io::stdin().read_line(&mut input)?;

    let trimmed = input.trim().to_string();
    if trimmed.is_empty() {
        Ok(default_value.to_string())
    } else {
        Ok(trimmed)
    }
}

pub fn handle_update(app: &mut App, msg: Msg) -> Result<()> {
    match msg {
        Msg::MoveUp => app.move_up(),
        Msg::MoveDown => app.move_down(),
        Msg::HandleAddRoot => handle_add_root(app)?,
        Msg::HandleEditContent => handle_edit_attributes(app)?,
        Msg::HandleAddChild => handle_add_child(app)?,
        Msg::ToggleStatus => toggle_status(app)?,
        Msg::ToggleShowDone => toggle_show_done(app),
        Msg::HandleCopyId => handle_copy_id(app),
        Msg::HandleExport => handle_export(app)?,
        Msg::MoveLeft | Msg::MoveRight => handle_memo_toggle(app)?,
        _ => (),
    }
    Ok(())
}
fn handle_prompt_with_cancel(
    app: &mut App,
    prompt: &str,
    default_value: &str,
    cancel_msg: &str,
) -> Result<Option<String>> {
    match prompt_input(prompt, default_value) {
        Ok(val) => Ok(Some(val)),
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀
            let _ = enable_raw_mode();
            let _ = execute!(stdout(), EnterAlternateScreen);
            app.status_message = cancel_msg.to_string();
            Ok(None) // 취소 신호
        }
    }
}

pub fn handle_add_root(app: &mut App) -> Result<()> {
    let _ = fs::create_dir_all(CONTENT_DIR);
    let _ = disable_raw_mode();
    let _ = execute!(stdout(), LeaveAlternateScreen);

    // 1. 제목 입력
    let default_title = "새 명세";
    let title = match handle_prompt_with_cancel(
        app,
        "[새 명세 제목]",
        default_title,
        "X 새 명세 추가가 취소되었습니다.",
    )? {
        Some(val) => val,
        None => return Ok(()),
    };


    // TUI 복귀
    let _ = enable_raw_mode();
    let _ = execute!(stdout(), crossterm::terminal::Clear(ClearType::All), EnterAlternateScreen);

    if title.is_empty()  {
        app.status_message = "명세 추가 취소: 제목은 필수입니다.".to_string();
        return Ok(());
    }

    if app.needs_init {
        // Depth 0의 Project Container (더미 루트)를 생성합니다.
        app.project.root = SpecNode::new(
            0,
            "SLD Project Container".to_string(),
            "PROJECT_ROOT".to_string(),
        );
        app.needs_init = false;
    }

    let new_spec_node = SpecNode::new(1, title.trim().to_string(), "명세".to_string());
    let new_id = new_spec_node.id.clone();

    let root_node = &mut app.project.root;

    if root_node.children.is_none() {
        root_node.children = Some(Vec::new());
    }
    // 새 명세를 병렬 자식으로 push
    root_node
        .children
        .as_mut()
        .unwrap()
        .push(new_spec_node.clone());

    // 파일 생성 (콘텐츠 경로가 있다면)
    if let Some(path_str) = &new_spec_node.content_path {
        let _ = File::create(path_str);
    }

    save_project(&app.project)?;
    app.flatten_nodes();

    // 새로 추가된 노드 선택
    if let Some(new_idx) = app.all_nodes.iter().position(|n| n.id == new_id) {
        app.selected_index = new_idx;
    }

    let total_specs = app.project.root.children.as_ref().map_or(0, |c| c.len());
    app.status_message = format!(
        "✅ 새 명세 '{}'가 추가되었습니다. (총 {}개 명세)",
        title, total_specs
    );

    Ok(())
}

fn handle_memo_toggle(app: &mut App) -> Result<()> {
    if app.needs_init || app.all_nodes.is_empty() {
        return Ok(());
    }
    let selected_node = &app.all_nodes[app.selected_index];
    if !selected_node.memo.is_empty() {
        app.show_memo = !app.show_memo;
        if app.show_memo {
            app.status_message = "메모 보기 모드. (→/←로 닫기)".to_string();
        } else {
            app.status_message = "메모 보기 모드 종료.".to_string();
        }
    } else {
        app.show_memo = false;
        app.status_message = "⚠ 현재 노드는 메모가 없습니다. (Enter로 편집 가능)".to_string();
    }
    Ok(())
}

pub fn handle_init(app: &mut App) -> Result<()> {
    let _ = fs::create_dir_all(CONTENT_DIR);
    app.project.root = SpecNode::new(0, "첫번째 명세".to_string(), "명세".to_string());
    save_project(&app.project)?;
    app.needs_init = false;
    app.flatten_nodes();
    app.status_message =
        "프로젝트가 초기화 되었습니다. c를 눌러 질문을 추가할 수 있습니다.".to_string();
    Ok(())
}

pub fn handle_edit_attributes(app: &mut App) -> Result<()> {
    if app.needs_init || app.all_nodes.is_empty() {
        app.status_message = "[⚠] 프로젝트를 먼저 초기화하거나 노드를 추가하세요.".to_string();
        return Ok(());
    }

    let selected_id = app.get_selected_id().unwrap();

    let _ = disable_raw_mode();
    let _ = execute!(stdout(), LeaveAlternateScreen);

    let mut found = false;

    // 현재 노드의 기본값 가져오기
    let current_node = app.all_nodes[app.selected_index].clone();

    //사용자 입력 받기 (현재 값 표시)
    // 1. 새 제목 입력
    let new_title = match prompt_input("[새 제목]", &current_node.title) {
        Ok(val) => val,
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀 후 종료
            let _ = enable_raw_mode();
            let _ = execute!(stdout(), EnterAlternateScreen);
            app.status_message = "X 노드 수정이 취소되었습니다.".to_string();
            return Ok(());
        }
    };

    // 2. 새 타입 입력
    let new_type = match prompt_input(
        "[새로운 타입 (명세/질문/학습/메타질문/재고) ]",
        &current_node.node_type,
    ) {
        Ok(val) => val,
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀 후 종료
            let _ = enable_raw_mode();
            let _ = execute!(stdout(), EnterAlternateScreen);
            app.status_message = "X 노드 수정이 취소되었습니다.".to_string();
            return Ok(());
        }
    };

    // 3. 새 메모 입력
    let new_memo = match prompt_input("[새 메모]", &current_node.memo) {
        Ok(val) => val,
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀 후 종료
            let _ = enable_raw_mode();
            // let _ = execute!(stdout(), EnterAlternateScreen);
            let _ = execute!(stdout(), crossterm::terminal::Clear(ClearType::All), EnterAlternateScreen);
            app.status_message = "X 노드 수정이 취소되었습니다.".to_string();
            return Ok(());
        }
    };
    let _ = enable_raw_mode();
    // let _ = execute!(stdout(), EnterAlternateScreen);
    let _ = execute!(stdout(), crossterm::terminal::Clear(ClearType::All), EnterAlternateScreen);
    if new_title.is_empty() {
        app.status_message = "X : 제목은 필수입니다. 편집 취소.".to_string();
        return Ok(());
    }

    find_node_mut(&mut app.project.root, &selected_id, &mut |node| {
        // [수정]: 제목, 타입, 메모 업데이트
        node.title = new_title.clone();
        node.node_type = new_type.clone();
        node.memo = new_memo.clone();

        found = true;
    });

    if found {
        save_project(&app.project)?;
        app.flatten_nodes();
        app.status_message = format!("✅ 노드 '{}'가 업데이트되었습니다.", new_title);
    } else {
        app.status_message = "🔥 노드 업데이트에 실패했습니다.".to_string();
    }

    Ok(())
}

pub fn handle_add_child(app: &mut App) -> Result<()> {
    if app.needs_init || app.all_nodes.is_empty() {
        return Ok(());
    }

    let parent_node = app.all_nodes[app.selected_index].clone();

    if parent_node.depth >= MAX_DEPTH {
        app.status_message = format!(
            "최대 깊이 {}에 도달하여 노드 추가에 실패했습니다.",
            MAX_DEPTH
        );
        return Ok(());
    }

    let _ = disable_raw_mode();
    let _ = execute!(stdout(), LeaveAlternateScreen);

    // 1. 제목 입력
    let title = match prompt_input("[새 노드 제목]", "") {
        Ok(val) => val,
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀 후 종료
            let _ = enable_raw_mode();
            let _ = execute!(stdout(), EnterAlternateScreen);
            app.status_message = "X 노드 추가가 취소되었습니다.".to_string();
            return Ok(());
        }
    };

    // 2. 타입 입력
    let node_type = match prompt_input("[노드 타입 (명세/질문/학습/메타질문/재고): ]", "명세")
    {
        Ok(val) => val,
        Err(_) => {
            // 취소 (Ctrl+C) 시 TUI 복귀 후 종료
            let _ = enable_raw_mode();
            let _ = execute!(stdout(), EnterAlternateScreen);
            app.status_message = "X 노드 추가가 취소되었습니다.".to_string();
            return Ok(());
        }
    };

    let _ = enable_raw_mode();
    let _ = execute!(stdout(), EnterAlternateScreen);

    if title.is_empty() || node_type.is_empty() {
        app.status_message = "노드 추가 취소: 제목과 노드 타입은 필수입니다.".to_string();
        return Ok(());
    }

    // 노드 추가
    let new_node = SpecNode::new(
        parent_node.depth + 1,
        title.trim().to_string(),     // 이미 String 타입
        node_type.trim().to_string(), // 이미 String 타입
    );
    let mut found = false;
    let new_id = new_node.id.clone();

    find_node_mut(&mut app.project.root, &parent_node.id, &mut |parent_node| {
        if parent_node.children.is_none() {
            parent_node.children = Some(Vec::new());
        }
        if let Some(path_str) = &new_node.content_path {
            let _ = File::create(path_str);
        }
        parent_node
            .children
            .as_mut()
            .unwrap()
            .push(new_node.clone());
        found = true;
    });

    if found {
        save_project(&app.project)?;
        app.flatten_nodes();
        if let Some(new_idx) = app.all_nodes.iter().position(|n| n.id == new_id) {
            app.selected_index = new_idx;
        }
        app.status_message = format!(
            "노드가 추가되었습니다 [Id]: {}, [Type]: {}",
            new_id, new_node.node_type
        );
    } else {
        app.status_message = "부모 노드를 찾을 수 없습니다.".to_string();
    }
    Ok(())
}

pub fn toggle_status(app: &mut App) -> Result<()> {
    if app.needs_init || app.all_nodes.is_empty() {
        return Ok(());
    }
    let selected_id = app.get_selected_id().unwrap();
    let mut found = false;

    find_node_mut(&mut app.project.root, &selected_id, &mut |node| {
        node.toggle_status();
        found = true;
    });

    if found {
        save_project(&app.project)?;
        app.flatten_nodes();
        app.status_message = "노드 상태가 토글되었습니다.".to_string();
    }
    Ok(())
}

pub fn toggle_show_done(app: &mut App) {
    app.show_done = !app.show_done;
    app.flatten_nodes();
    app.status_message = if app.show_done {
        "완료된 노드가 표시됩니다. (h : 숨기기)"
    } else {
        "완료된 노드를 숨깁니다. (h : 표시)"
    }
        .to_string()
}

// 클립보드에 복사는 추후 구현예정.
pub fn handle_copy_id(app: &mut App) {}

pub fn handle_export(app: &mut App) -> Result<()> {
    let mut output = String::new();
    output.push_str(&format!(
        "---\ntitle: SLD Export - {}\n---\n\n",
        app.project.root.title
    ));

    recurse_export(&app.project.root, &mut output)?;

    let export_filename = format!("sld_export_{}.md", Utc::now().format("%F").to_string());
    fs::write(&export_filename, output)?;
    app.status_message = format!(
        " 명세와 기록이 '{}' 파일로 내보내졌습니다.",
        export_filename
    );
    Ok(())
}

fn recurse_export(node: &SpecNode, output: &mut String) -> Result<()> {
    let is_dummy_root = node.depth == 0 && node.node_type == "PROJECT_ROOT";

    if !is_dummy_root {
        let header_level = "#".repeat(node.depth.min(6));
        output.push_str(&format!(
            "\n{} {}: {} ({})\n",
            header_level, node.node_type, node.title, node.status
        ));
        output.push_str(&format!("*ID: {} / Depth: {}*\n\n", node.id, node.depth));

        if node.depth > 0 {
            // 더미 루트가 아닐 때만 콘텐츠 경로 확인
            if let Some(path) = &node.content_path {
                if Path::new(path).exists() {
                    let content = fs::read_to_string(path)?;
                    output.push_str("```markdown\n");
                    output.push_str(&content);
                    output.push_str("\n```\n");
                }
            }
        }
    }

    if let Some(children) = &node.children {
        for child in children {
            recurse_export(child, output)?;
        }
    }

    Ok(())
}
