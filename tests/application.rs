use quick_shelf::{document::DocumentApp, Application, KeyEvent, MouseEvent};
use ratatui::{backend::TestBackend, Terminal};
use serde_json::json;

#[test]
fn nested_input_focus_pointer_navigation_and_persistence() {
    let dir = tempfile::tempdir().unwrap();
    let spec = json!({"name":"test","start":"edit","screens":{"edit":{"kind":"panel","text":"Editor","children":[{"kind":"row","children":[{"kind":"input","bind":"text"},{"kind":"button","text":"Save","on":{"click":"save","right_click":"next"}}]}]},"done":{"kind":"label","bind":"text"}},"actions":{"save":{"type":"save"},"next":{"type":"screen","target":"done"}}});
    let create = || {
        DocumentApp::new(
            serde_json::from_value(spec.clone()).unwrap(),
            dir.path().into(),
            dir.path().into(),
            false,
        )
        .unwrap()
    };
    let mut app = create();
    let mut term = Terminal::new(TestBackend::new(40, 8)).unwrap();
    term.draw(|f| app.render(f, f.area())).unwrap();
    for k in [
        KeyEvent::Char('é'),
        KeyEvent::Right,
        KeyEvent::Char('界'),
        KeyEvent::Backspace,
        KeyEvent::Tab,
        KeyEvent::Enter,
    ] {
        app.handle_key(k);
    }
    let state: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("test.json")).unwrap()).unwrap();
    assert_eq!(state["text"], "é");
    let mut app = create();
    term.draw(|f| app.render(f, f.area())).unwrap();
    app.handle_mouse(MouseEvent::RightClick { x: 30, y: 2 });
    term.draw(|f| app.render(f, f.area())).unwrap();
    assert_eq!(term.backend().buffer()[(0, 0)].symbol(), "é");
}
#[test]
fn unknown_action_is_rejected_before_entering_terminal() {
    let spec = json!({"name":"test","start":"a","screens":{"a":{"kind":"button","on":{"click":"missing"}}}});
    assert!(DocumentApp::new(
        serde_json::from_value(spec).unwrap(),
        ".".into(),
        ".".into(),
        false
    )
    .is_err());
}
