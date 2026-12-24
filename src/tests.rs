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
}

#[test]
fn test_samples_metadata_basic() {
    use crate::sample_metadata::{SampleMetadata, SamplesMetadata};
    let meta = SamplesMetadata::from_bytes(include_bytes!("testdata/samplesMetadata0")).unwrap();
    let samples = meta.samples();
    let folder_names = meta.folder_names();
    assert_eq!(
        folder_names,
        &[
            // The file actually has some redundant extra entries in its array,
            // which I assume come from it always saving the maximum number of
            // folders, but the format also includes a folder count which
            // represents what subset of the entries are valid, and so we only
            // return the valid ones here. (The extra ones seem to just be
            // whatever happened to be in memory when the project was saved,
            // and so can potentially duplicate names in the valid prefix.)
            "Bass", "HiHats", "Kick", "Perc", "Ride", "Shaker", "Snare", "Stab", "Synth",
        ]
    );
}

#[test]
fn test_pattern_basic() {
    use crate::patterns::{Pattern, Track};
    let pattern = Pattern::from_bytes(include_bytes!("testdata/pattern0")).unwrap();
    let tracks = pattern.tracks();
    assert_eq!(tracks.len(), 16, "pattern.tracks().len");
    let track0 = &tracks[0];
    let steps = track0.steps();
    assert_eq!(steps.len(), 64, "pattern.tracks()[0].steps().len");
}
