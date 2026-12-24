#[test]
fn test_settings_basic() {
    use crate::settings::Settings;
    let settings = Settings::from_bytes(include_bytes!("testdata/settings1")).unwrap();
    assert_eq!(settings.project_name(), "Stupendous lip", "project_name");
    assert_eq!(
        settings.project_dir(),
        "/Projects/My Projects",
        "project_dir"
    );
    panic!("settings are {settings:#?}");
}
