use crate::app::{App, MAX_DEPTH, Msg, SPEC_FILE};
use crate::model::{CONTENT_DIR, SLDProject, SpecNode};
use anyhow::{Result, anyhow};
use arboard::Clipboard;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::fs::{self, File};
use std::io::{self, Write, stdout};
use std::path::Path;
use std::usize::MAX;

/// IO 헬퍼 (FS 접근)
pub fn load_project() -> Result<SLDProject> {
    let content = fs::read_to_string(SPEC_FILE)?;
    let project: SLDProject = serde_yaml::from_str(&content)
        .map_err(|e| anyhow!("YAML 파싱에 오류가 발생했습니다: {}", e))?;
    Ok(project)
}

pub fn save_project(project: &SLDProject) -> Result<()> {
    let yaml_string = serde_yaml::to_string(&project)
        .map_err(|e| anyhow!("YAML 직렬화 과정에서 오류가 발생했습니다: {}",e))?;
    fs::write(SPEC_FILE, yaml_string)?;
    println!("저장되었습니다");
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

fn prompt_input(prompt: &str) -> String {
    println!("{}", prompt);
    let _ = stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().to_string()
}

pub fn handle_update(app: &mut App, msg: Msg) -> Result<()> {
    match msg {
        Msg::MoveUp => app.move_up(),
        Msg::MoveDown => app.move_down(),
        Msg::Init => handle_init(app)?,
        Msg::HandleEditContent => handle_edit_content(app)?,
        Msg::HandleAddChild => handle_add_child(app)?,
        Msg::ToggleStatus => toggle_status(app)?,
        Msg::ToggleShowDone => toggle_show_done(app),
        Msg::HandleCopyId => handle_copy_id(app),
        Msg::HandleExport => handle_export(app)?,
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

pub fn handle_edit_content(app: &mut App) -> Result<()> {
    if app.needs_init || app.all_nodes.is_empty() {
        return Ok(());
    }

    let selected_node = &app.all_nodes[app.selected_index];
    if let Some(path) = &selected_node.content_path {
        app.status_message = format!("편집 시작: {}. 저장 후 닫으세요.", path);

        // TUI를 끄고 $EDITOR를 실행합니다.
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);

        match edit::edit_file(path) {
            Ok(_) => app.status_message = "학습 기록 편집 완료.".to_string(),
            Err(e) => app.status_message = format!("편집 오류: {}", e),
        }

        // TUI를 다시 켭니다.
        let _ = enable_raw_mode();
        let _ = execute!(stdout(), EnterAlternateScreen);
    } else {
        app.status_message = format!(
            "[{}] 노드는 편집할 학습/재고 파일이 없습니다.",
            selected_node.node_type
        );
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

    let title = prompt_input("새 노드 제목");
    let node_type = prompt_input("노드 타입 (명세/질문/학습/메타질문/재고): ");

    let _ = enable_raw_mode();
    let _ = execute!(stdout(), EnterAlternateScreen);

    if title.is_empty() || node_type.is_empty() {
        app.status_message = "노드 추가 취소: 제목과 노드 타입은 필수입니다.".to_string();
        return Ok(());
    }

    // 노드 추가
    let new_node = SpecNode::new(
        parent_node.depth + 1,
        title.trim().to_string(),
        node_type.trim().to_string(),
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
            new_id, node_type
        );
    } else {
        app.status_message = "부모 노드를 찾을 수 없습니다.".to_string();
    }
    return Ok(());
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

    let export_filename = "sld_export.md";
    fs::write(export_filename, output)?;
    app.status_message = format!(
        " 명세와 기록이 '{}' 파일로 내보내졌습니다.",
        export_filename
    );
    Ok(())
}

fn recurse_export(node: &SpecNode, output: &mut String) -> Result<()> {
    let header_level = "#".repeat((node.depth + 1).min(6));
    output.push_str(&format!(
        "\n{} {}: {} ({})\n",
        header_level, node.node_type, node.title, node.status
    ));
    output.push_str(&format!("*ID: {} / Depth: {}*\n\n", node.id, node.depth));

    if let Some(path) = &node.content_path {
        if Path::new(path).exists() {
            let content = fs::read_to_string(path)?;
            output.push_str("```markdown\n");
            output.push_str(&content);
            output.push_str("\n```\n");
        }
    }

    if let Some(children) = &node.children {
        for child in children {
            recurse_export(child, output)?;
        }
    }

    Ok(())
}
