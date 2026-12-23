#[test]
fn test_settings_raw() {
    use crate::settings::Settings;
    let settings = Settings::from_bytes(include_bytes!("testdata/settings1")).unwrap();
    panic!("settings are {settings:?}");
}
