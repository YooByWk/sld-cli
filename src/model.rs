use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const CONTENT_DIR: &str = "content";

/// 기본 상태 설정 헬퍼
fn default_status() -> String {
    "TODO".to_string()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpecNode {
    pub id: String,
    pub depth: usize,
    pub title: String,
    #[serde(rename = "type")]
    pub node_type: String, // 명세 질문 학습 메타질문 재고
    #[serde(default = "default_status")] // default_status 헬퍼 사용을 위해 추가
    pub status: String,
    pub content_path: Option<String>,
    pub children: Option<Vec<SpecNode>>,
    #[serde(default)]
    pub memo: String,
}

impl SpecNode {
    /// 새로운 노드를 생성 & UUID 부여
    pub fn new(depth: usize, title: String, node_type: String) -> Self {
        let id = format!("n-{}", Uuid::new_v4());
        let content_path = if ["학습", "재학습", "재고"].contains(&node_type.as_str()) {
            Some(format!("{}/{}.md", CONTENT_DIR, id))
        } else {
            None
        };

        SpecNode {
            id,
            depth,
            title,
            node_type,
            status: default_status(),
            content_path,
            children: Some(Vec::new()),
            memo: String::new()

        }
    } // new

    /// 노드 상태 토글
    pub fn toggle_status(&mut self) {
        if self.status == "TODO" {
            self.status = "DONE".to_string();
        } else {
            self.status = "TODO".to_string();
        }
    } // toggle_status

    /// TUI 문자열 포멧
    pub fn display_string(&self, is_selected: bool) -> String {
        let status_symbol = if self.status == "DONE" {
            "[X]"
        } else {
            "[O]"
        };
        let indent = "  ".repeat(self.depth);
        let prefix = if is_selected { "> " } else { "  " }; // ▶
        let memo_symbol = if !self.memo.is_empty() { " @" } else { "X" };        format!(
            "{}{}{} [{}] {}, 메모: [{}]",
            prefix, indent, status_symbol, self.node_type, self.title, memo_symbol
        )
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SLDProject {
    pub root: SpecNode,
}
