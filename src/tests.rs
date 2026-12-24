#[test]
fn test_settings_raw() {
    use crate::settings::Settings;
    let settings = Settings::from_bytes(include_bytes!("testdata/settings0")).unwrap();
    panic!("settings are {settings:#?}");
}
