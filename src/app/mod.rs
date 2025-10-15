use crate::model::{SLDProject, SpecNode};
use anyhow;
use std::path::Path;
use anyhow::Error;

pub mod handler;

pub const SPEC_FILE: &str = "sld.yaml";
pub const MAX_DEPTH: usize = 5;

/// Update Trait 정의
pub trait Update {
    fn update(&mut self, msg: Msg) -> Result<(), anyhow::Error>;
}

/// MSG : 상태 변경 명령
#[derive(Debug)]
pub enum Msg {
    MoveUp,
    MoveDown,
    MoveRight, // 메모 확장
    MoveLeft,
    HandleEditContent, // Enter
    HandleAddChild,
    ToggleStatus,
    ToggleShowDone,
    HandleCopyId,
    HandleExport,
    HandleAddRoot,
    ForceRerender,
    ToggleHelpMessage,
}

/// 앱의 현재 상태
pub struct App {
    pub project: SLDProject,
    pub all_nodes: Vec<SpecNode>,
    pub selected_index: usize,
    pub show_done: bool,
    pub status_message: String,
    pub needs_init: bool,
    pub show_memo: bool,
    pub help_message: String,
}

impl App {
    pub fn new() -> Result<Self, anyhow::Error> {
        let needs_init = !Path::new(SPEC_FILE).exists();

        let project = if needs_init {
            SLDProject {
                root: SpecNode::new(
                    0,
                    "새 SLD 프로젝트 (i 키로 초기화)".to_string(),
                    "명세".to_string(),
                ),
            }
        } else {
            crate::app::handler::load_project()? // handler에서 I/O 수행
        };

        let mut app = App {
            project,
            all_nodes: Vec::new(),
            selected_index: 0,
            show_done: true,
            status_message: if needs_init {
                "i 키를 눌러 SLD 프로젝트를 초기화하세요."
            } else {
                "SLD TUI 시작됨. ↑↓로 이동."
            }
                .to_string(),
            needs_init,
            show_memo: false,
            help_message: "↑↓ 이동 | Enter 수정 | c 추가 | →/← 메모 | d/k 완료 | h 숨기기 | y 복사 | e 내보내기 | R 루트 추가 | ; 강제 리렌더링 | q 종료".to_string(),
        };
        if !needs_init {
            app.flatten_nodes();
        }
        Ok(app)
    }

    /// 노드 평탄화 및 필터링
    pub fn flatten_nodes(&mut self) {
        let selected_id = self
            .all_nodes
            .get(self.selected_index)
            .map(|n| n.id.clone());

        let flat_nodes = Self::recurse_flatten(&self.project.root);
        self.all_nodes = flat_nodes;

        //  완료 내용 표시/숨기기 필터링
        if !self.show_done {
            self.all_nodes.retain(|n| n.status == "TODO");
        }

        if let Some(id) = selected_id {
            if let Some(new_index) = self.all_nodes.iter().position(|n| n.id == id) {
                self.selected_index = new_index;
            } else {
                self.selected_index = self.all_nodes.len().saturating_sub(1);
            }
        } else {
            self.selected_index = self.all_nodes.len().saturating_sub(1);
        }
    }

    fn recurse_flatten(node: &SpecNode) -> Vec<SpecNode> {
        let mut result = vec![node.clone()];
        if let Some(children) = &node.children {
            for child in children {
                result.extend(Self::recurse_flatten(child));
            }
        }
        result
    }

    pub fn get_selected_id(&self) -> Option<String> {
        self.all_nodes
            .get(self.selected_index)
            .map(|n| n.id.clone())
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index < self.all_nodes.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }
}


impl Update for App {
    fn update(&mut self, msg: Msg) -> Result<(), anyhow::Error> {
        match msg {
            Msg::ToggleHelpMessage => handle_toggle_help_message(self),
            Msg::ForceRerender => handle_force_rerender(self),
            _ => self::handler::handle_update(self, msg)
        }
    }
}

fn handle_toggle_help_message(app: &mut App) -> Result<(), anyhow::Error> {
    app.status_message = app.help_message.clone();
    Ok(())
}

fn handle_force_rerender(app: &mut App) -> Result<(), anyhow::Error> {
    app.status_message = " 화면이 강제로 다시 그려졌습니다.".to_string();
    Ok(())
}