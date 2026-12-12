use deck_protocol::model::{Appearance, Bindings, Config, Element, ElementKind, Folder, Page};

fn folder_button(target: Option<&str>) -> Element {
    Element {
        id: "el-folder".into(),
        col: 1,
        row: 0,
        col_span: 1,
        row_span: 1,
        kind: ElementKind::Folder,
        target: target.map(str::to_string),
        appearance: Appearance { title: "Sub".into(), icon: Some("folder".into()), color: None },
        bindings: Bindings::default(),
    }
}

fn with_folder(target: Option<&str>) -> Config {
    let mut cfg = Config::seed();
    let p = &mut cfg.profiles[0];
    p.folders[0].pages[0].elements.push(folder_button(target));
    p.folders.push(Folder {
        id: "folder-sub".into(),
        name: "Sub".into(),
        pages: vec![Page { id: "page-sub".into(), cols: 4, rows: 3, elements: vec![] }],
    });
    cfg
}

#[test]
fn folder_button_must_point_to_an_existing_folder() {
    assert!(with_folder(Some("folder-sub")).validate().is_ok());
    assert!(with_folder(Some("folder-missing")).validate().is_err());
    assert!(with_folder(None).validate().is_err());
}

#[test]
fn only_folder_buttons_may_have_a_target() {
    let mut cfg = Config::seed();
    cfg.profiles[0].folders[0].pages[0].elements[0].target = Some("folder-root".into());
    assert!(cfg.validate().is_err());
}
