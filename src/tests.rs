#[test]
fn test_settings_basic() {
    use crate::settings::{Scale, ScaleRootNote, ScaleType, Settings};
    let settings = Settings::from_bytes(include_bytes!("testdata/settings1")).unwrap();
    assert_eq!(settings.project_name(), "Stupendous lip", "project_name");
    assert_eq!(
        settings.project_dir(),
        "/Projects/My Projects",
        "project_dir"
    );
    assert_eq!(
        settings.scale(),
        Ok(Scale::new(ScaleRootNote::G, ScaleType::PentatonicMajor)),
        "scale"
    );
    panic!("settings are {settings:#?}");
}
