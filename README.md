# SLD - CLI 프로젝트

**SLD-TUI**는 **Self-Learning Driven Development** 프레임워크를 터미널 환경에서 지원하는 CLI 애플리케이션입니다.

이는 **TDD(Test-Driven Development)** 에서 영감을 받아, 학습 과정을 '명세(Specification)', '질문(Question)', '학습(Study/Action)'의 순환을 거치며 *
*효율적인 지식 습득**을 돕습니다.

해당 CLI 앱에서는 SLD를 진행하기 위한 과정을 지원합니다.

## 프로젝트 구성

```
sld/
├── Cargo.toml
└── src/
    ├── main.rs         // TUI 초기화, 이벤트 루프 (Msg 생성 및 App.update 호출)
    ├── models.rs       // SLD 데이터 모델 (SpecNode, SLDProject)
    ├── ui.rs           // View (App Model을 받아서 화면 렌더링)
    └── app/
        ├── mod.rs      // Model (App 상태), Msg (이벤트), Update Trait 정의
        └── handler.rs  // Side Effects 및 I/O (File, Editor, Clipboard) 로직
```

## 핵심 기능

1. **계층적 명세 관리**
2. **외부 에디터 사용**
3. **단방향 상태 관리**
4. **Markdown 내보내기**

## 아키텍처

프론트엔드의 **Flux/Redux** 패턴과 유사한 **단방향 데이터 흐름** 을 적용하여 TUI 앱의 복잡성을 관리합니다.

|   TEA 요소    | Rust 모듈 / 파일                      | 역할 및 프론트엔드 유사 개념                                                                  |
|:-----------:|:----------------------------------|:----------------------------------------------------------------------------------|
|  **Model**  | `src/app/mod.rs` (App Struct)     | **애플리케이션 상태 (State)**: 모든 데이터의 **단일 진실의 근원(SSoT)**. (유사: Redux Store, Vuex State) |
|   **Msg**   | `src/app/mod.rs` (Msg Enum)       | **사용자 의도 / 이벤트 (Action)**: 상태 변경의 선언적 요청.                                         |
| **Update**  | `src/app/mod.rs` (`Update` Trait) | **상태 변경 로직 (Reducer)**: `Msg`를 받아 `Model`을 순수하게 변경.                               |
| **Handler** | `src/app/handler.rs`              | **Side Effects / I/O 처리 (Thunk, Saga)**: 파일 저장, 외부 에디터 호출 등 비순수 작업을 전담.           |
|  **View**   | `src/ui.rs`                       | **렌더링 (Component)**: `Model`을 읽어와 화면에 표시. (유사: React/Vue Component Render)        |

## ⌨️ 사용 방법 및 단축키

### 시작 및 초기화

1. **빌드 및 실행:**
   ```bash
   cargo run --release
   ```
2. **프로젝트 초기화:**
    * 앱 실행 후 **`i`** 키를 눌러 `sld.yaml` 파일과 `content/` 디렉토리를 생성합니다.

### 메인 인터페이스 조작

|       키       | 기능                  | Handler / Side Effect | 설명                                     |
|:-------------:|:--------------------|:---------------------:|:---------------------------------------|
|   **↑ / ↓**   | 노드 상하 이동            |          No           | `App.selected_index` 변경                |
|   **Enter**   | 학습 내용 편집            |          Yes          | 외부 `$EDITOR` 호출 및 해당 노드의 Content 파일 수정 |
|     **c**     | 현재 노드의 **자식 추가**    |          Yes          | 노드 제목/타입을 입력받아 트리에 추가, YAML 파일 저장      |
| **d** / **k** | 노드 상태 토글            |          Yes          | `TODO` ↔ `DONE` 변경 및 YAML 파일 저장        |
|     **h**     | 완료 노드 표시/숨기기 토글     |          No           | 뷰 필터링 (`App.show_done` 변경)             |
|     **y**     | 선택된 노드의 ID 복사       |          Yes          | 클립보드 접근 (`arboard` 사용)                 |
|     **e**     | 전체 명세 Markdown 내보내기 |          Yes          | `sld_export.md` 파일 생성                  |
|     **q**     | 프로그램 종료             |          No           | TUI 루프 종료 및 터미널 복구                     |

## 빌드 환경

* **언어:** Rust 1.80+
* **프레임워크:** `ratatui` (TUI), `crossterm` (터미널 이벤트)
* **데이터 형식:** `serde_yaml` (프로젝트 저장), `edit` (외부 에디터 연동), `arboard` (클립보드)

## 개발자 노트

현재 클립보드는 지원하지 않습니다. 