
# SLD - CLI 프로젝트

SLD는 TDD에서 영감을 받아 학습을 진행하기 위한 학습-개발 과정입니다. 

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

