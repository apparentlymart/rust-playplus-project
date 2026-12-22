#[test]
fn test_settings_raw() {
    use crate::settings::Settings;
    let settings = Settings::for_bytes(include_bytes!("testdata/settings1"));

    let mut offset = 0;
    for item in settings.iter_raw() {
        match item {
            Ok(setting) => {
                offset += setting.body.len() + 1;
                println!(
                    "got 0x{:02x} with {:?} (length {})",
                    setting.code,
                    setting.body,
                    setting.body.len()
                );
            }
            Err(err) => panic!("unexpected error at offset 0x{offset:04x}: {err}"),
        }
    }

    panic!("boop");
}
