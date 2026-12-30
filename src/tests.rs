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
        Scale::new(ScaleRootNote::G, ScaleType::PentatonicMajor),
        "scale"
    );
}

#[test]
fn test_settings_synth_slots() {
    use crate::settings::Settings;
    let settings =
        Settings::from_bytes(include_bytes!("testdata/various-params/settings")).unwrap();
    let synths = settings.synth_slots();

    assert_eq!(synths[0].engine_id_raw(), 2, "[0].engine_id_raw"); // VAP
    assert_eq!(synths[0].polyphony(), 3, "[0].polyphony");
    assert_eq!(synths[0].gain_db(), -9.0, "[0].gain_db");
    assert_eq!(synths[0].panning(), 0.0, "[0].panning");

    assert_eq!(synths[1].engine_id_raw(), 0, "[1].engine_id_raw"); // ACD
    assert_eq!(synths[1].polyphony(), 1, "[1].polyphony");
    assert_eq!(synths[1].gain_db(), 0.0, "[1].gain_db");
    assert_eq!(synths[1].panning(), -100.0, "[1].panning");

    assert_eq!(synths[2].engine_id_raw(), 3, "[2].engine_id_raw"); // WTFM
    assert_eq!(synths[2].polyphony(), 0, "[2].polyphony");
    assert_eq!(synths[2].gain_db(), 12.0, "[2].gain_db");
    assert_eq!(synths[2].panning(), 100.0, "[2].panning");
}

#[test]
fn test_samples_metadata_basic() {
    use crate::sample_metadata::SamplesMetadata;
    let meta = SamplesMetadata::from_bytes(include_bytes!("testdata/samplesMetadata0")).unwrap();
    let samples = meta.samples();
    let folder_names = meta.folder_names();
    let folder_indices: Vec<usize> = samples.iter().map(|s| s.folder_index()).collect();
    assert_eq!(
        folder_indices,
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3,
            3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5,
            5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7,
            7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ]
    );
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
    use crate::patterns::Pattern;
    let pattern = Pattern::from_bytes(include_bytes!("testdata/pattern0")).unwrap();
    let tracks = pattern.tracks();
    assert_eq!(tracks.len(), 16, "pattern.tracks().len");
    let track0 = &tracks[0];
    let steps = track0.steps();
    assert_eq!(steps.len(), 64, "pattern.tracks()[0].steps().len");
}

#[test]
fn test_vp_cc_mappings() {
    use crate::settings::Settings;
    let settings =
        Settings::from_bytes(include_bytes!("testdata/various-params/settings")).unwrap();
    let cc_maps = settings.midi_cc_mappings();
    let cc_map = &cc_maps[0];
    // The Jack Channel 1 CC mapping in the "various-params" project has
    // these intentionally mapped in this order (the order the corresponding
    // parameters appear in the elements of a MIDI step) to help verify that
    // the indices in these functions are correct, since the mappings are
    // unfortunately stored in a different order in the settings.
    assert_eq!(cc_map.filter_cutoff_cc(), 1, "filter_cutoff_cc");
    assert_eq!(cc_map.filter_resonance_cc(), 2, "filter_resonance_cc");
    assert_eq!(cc_map.bit_depth_cc(), 3, "bit_depth_cc");
    assert_eq!(cc_map.overdrive_cc(), 4, "overdrive_cc");
    assert_eq!(cc_map.delay_send_cc(), 5, "delay_send_cc");
    assert_eq!(cc_map.reverb_send_cc(), 6, "reverb_send_cc");
    assert_eq!(cc_map.sample_attack_cc(), 7, "sample_attack_cc");
    assert_eq!(cc_map.sample_decay_cc(), 8, "sample_decay_cc");
}

#[test]
fn test_vp_track_tempo() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = &pattern.tracks()[0..8];
    let got: Vec<(u8, u8)> = tracks.iter().map(|t| t.play_speed()).collect();
    let want: &[(u8, u8)] = &[
        (1, 1),
        (2, 3),
        (1, 2),
        (1, 3),
        (3, 2),
        (2, 1),
        (3, 1),
        (4, 1),
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_sample_volume() {
    use crate::patterns::{Pattern, SampleVolume};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[2]; // "various-patterns" has a selection of volume values encoded in the steps of this track
    let got: Vec<SampleVolume> = track
        .steps()
        .iter()
        .map(|s| s.sample_params().volume().unwrap())
        .collect();
    let want: &[SampleVolume] = &[
        SampleVolume::from_decibels(-8.0).unwrap(),
        SampleVolume::from_decibels(-7.0).unwrap(),
        SampleVolume::from_decibels(-6.0).unwrap(),
        SampleVolume::from_decibels(-5.0).unwrap(),
        SampleVolume::from_decibels(-4.0).unwrap(),
        SampleVolume::from_decibels(-3.0).unwrap(),
        SampleVolume::from_decibels(-2.0).unwrap(),
        SampleVolume::from_decibels(-1.0).unwrap(),
        SampleVolume::from_decibels(-0.0).unwrap(),
        SampleVolume::from_decibels(1.0).unwrap(),
        SampleVolume::from_decibels(2.0).unwrap(),
        SampleVolume::from_decibels(3.0).unwrap(),
        SampleVolume::from_decibels(4.0).unwrap(),
        SampleVolume::from_decibels(5.0).unwrap(),
        SampleVolume::from_decibels(6.0).unwrap(),
        SampleVolume::from_decibels(7.0).unwrap(),
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_midi_velocity() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[10]; // "various-patterns" has a selection of velocity values encoded in the steps of this track
    let got: Vec<u8> = track
        .steps()
        .iter()
        .map(|s| s.midi_params().velocity().unwrap())
        .collect();
    let want: &[u8] = &[
        0, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 127,
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_notes() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let sample_track = &tracks[0];
    let midi_track = &tracks[8];
    let sample_steps = sample_track.steps();
    let midi_steps = midi_track.steps();
    assert!(sample_steps.len() >= 13, "not enough sample steps");
    assert!(midi_steps.len() >= 13, "not enough sample steps");
    for idx in 0..13 {
        // MIDI note 60 is our starting note, which is C4 in the Play/Play+,
        // following the Roland numbering convention.
        let want = (60 + idx) as u8;
        let sample_step = &sample_steps[idx];
        let midi_step = &midi_steps[idx];
        assert!(sample_step.active(), "sample step {idx} is not active");
        assert!(midi_step.active(), "MIDI step {idx} is not active");
        assert_eq!(
            sample_step.sample_params().note(),
            Some(want),
            "wrong note value for sample step"
        );
        assert_eq!(
            midi_step.midi_params().note(),
            Some(want),
            "wrong note value for MIDI step"
        );
    }
    let no_note_step = &midi_steps[15];
    assert!(no_note_step.active(), "MIDI 'no note' step is not active");
    // The Play/Play+ seem to encode "No Note" as zero, even though that is
    // a valid MIDI note in principle. But it seems like 12 is the lowest
    // MIDI note it actually supports for playback, so values 0-11 are
    // essentially sentinel values.
    assert_eq!(
        no_note_step.midi_params().note(),
        Some(0),
        "wrong note value for MIDI 'no note' step"
    );
}

#[test]
fn test_vp_midi_channel() {
    use crate::patterns::{MidiChannel, Pattern};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[12]; // "various-patterns" has all of the "Channel"/"Device" values encoded in the steps of this track
    let got: Vec<MidiChannel> = track
        .steps()
        .iter()
        .map(|s| s.midi_params().channel().unwrap())
        .collect();
    let want: &[MidiChannel] = &[
        MidiChannel::Jack(0),
        MidiChannel::Jack(1),
        MidiChannel::Jack(2),
        MidiChannel::Jack(3),
        MidiChannel::Jack(4),
        MidiChannel::Jack(5),
        MidiChannel::Jack(6),
        MidiChannel::Jack(7),
        MidiChannel::Jack(8),
        MidiChannel::Jack(9),
        MidiChannel::Jack(10),
        MidiChannel::Jack(11),
        MidiChannel::Jack(12),
        MidiChannel::Jack(13),
        MidiChannel::Jack(14),
        MidiChannel::Jack(15),
        MidiChannel::Usb(0),
        MidiChannel::Usb(1),
        MidiChannel::Usb(2),
        MidiChannel::Usb(3),
        MidiChannel::Usb(4),
        MidiChannel::Usb(5),
        MidiChannel::Usb(6),
        MidiChannel::Usb(7),
        MidiChannel::Usb(8),
        MidiChannel::Usb(9),
        MidiChannel::Usb(10),
        MidiChannel::Usb(11),
        MidiChannel::Usb(12),
        MidiChannel::Usb(13),
        MidiChannel::Usb(14),
        MidiChannel::Usb(15),
        MidiChannel::Synth(0),
        MidiChannel::Synth(1),
        MidiChannel::Synth(2),
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_bit_depth() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[1]; // "various-patterns" has a selection of bit depth values encoded in the steps of this track
    let got: Vec<Option<u8>> = track
        .steps()
        .iter()
        .map(|s| s.sample_params().bit_depth())
        .collect();
    let want: &[Option<u8>] = &[
        Some(16),
        Some(15),
        Some(14),
        Some(13),
        Some(12),
        Some(11),
        Some(10),
        Some(9),
        Some(8),
        Some(7),
        Some(6),
        Some(5),
        Some(4),
        None,
        None,
        None,
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_micro_move() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[4]; // "various-patterns" has a selection of "micro move" values encoded in the steps of this track
    let got: Vec<i16> = track
        .steps()
        .iter()
        .map(|s| s.midi_params().micro_move().unwrap())
        .collect();
    let want: &[i16] = &[-8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7];
    assert_eq!(got, want);
}

#[test]
fn test_vp_repeat_mode_sample() {
    use crate::patterns::{Pattern, SampleRepeatType};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[6]; // "various-patterns" has a selection of repeat type values encoded in the steps of this track
    let got: Vec<SampleRepeatType> = track
        .steps()
        .iter()
        .map(|s| s.sample_params().repeat_type().unwrap())
        .collect();
    let want: &[SampleRepeatType] = &[
        SampleRepeatType::Off,
        SampleRepeatType::Straight,
        SampleRepeatType::Fade,
        SampleRepeatType::Raise,
        SampleRepeatType::Pong,
        SampleRepeatType::ArpDown,
        SampleRepeatType::ArpUp,
        SampleRepeatType::Tank,
        SampleRepeatType::Alien,
        SampleRepeatType::Echo,
        SampleRepeatType::YourCrush,
        SampleRepeatType::Glitter,
        SampleRepeatType::Effectron,
        SampleRepeatType::ToAndFrom,
        SampleRepeatType::RoundTrip,
        SampleRepeatType::Octaves,
        SampleRepeatType::GameOver,
        SampleRepeatType::DownAndUp,
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_repeat_mode_midi() {
    use crate::patterns::{MidiRepeatType, Pattern};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[14]; // "various-patterns" has a selection of repeat type values encoded in the steps of this track
    let got: Vec<MidiRepeatType> = track
        .steps()
        .iter()
        .filter_map(|s| s.midi_params().repeat_type())
        .collect();
    let want: &[MidiRepeatType] = &[
        MidiRepeatType::Off,
        MidiRepeatType::Straight,
        MidiRepeatType::Fade,
        MidiRepeatType::Raise,
        MidiRepeatType::Broken,
        MidiRepeatType::Fixed,
        MidiRepeatType::Tank,
        MidiRepeatType::Alien,
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_repeat_grid() {
    use crate::patterns::{Pattern, RepeatGrid};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[15]; // "various-patterns" has a selection of repeat grid values encoded in the steps of this track
    let got: Vec<(u8, u8)> = track
        .steps()
        .iter()
        .map(|s| s.repeat_grid().unwrap().as_hits_steps())
        .collect();
    let want: &[(u8, u8)] = &[
        (2, 1),
        (3, 1),
        (4, 1),
        (8, 1),
        (3, 4),
        (4, 4),
        (6, 4),
        (8, 4),
        (16, 4),
        (2, 8),
        (3, 8),
        (4, 8),
        (6, 8),
        (8, 8),
        (16, 8),
        (32, 8),
    ];
    assert_eq!(got, want);
}

#[test]
fn test_vp_chance_type() {
    use crate::patterns::{ChanceType, Pattern};
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[7]; // "various-patterns" has a selection of chance type values encoded in the steps of this track
    let got: Vec<ChanceType> = track
        .steps()
        .iter()
        .map(|s| s.midi_params().chance_type().unwrap().as_chance_type())
        .collect();
    let want: &[ChanceType] = &[
        ChanceType::Always,
        ChanceType::Percent(90),
        ChanceType::Percent(80),
        ChanceType::Percent(70),
        ChanceType::Percent(60),
        ChanceType::Percent(50),
        ChanceType::Percent(40),
        ChanceType::Percent(30),
        ChanceType::Percent(20),
        ChanceType::Percent(10),
        ChanceType::GroupWithLast,
        ChanceType::PlaySkip { play: 1, skip: 1 },
        ChanceType::PlaySkip { play: 1, skip: 2 },
        ChanceType::PlaySkip { play: 1, skip: 3 },
        ChanceType::PlaySkip { play: 1, skip: 4 },
        ChanceType::PlaySkip { play: 2, skip: 1 },
        ChanceType::PlaySkip { play: 2, skip: 2 },
        ChanceType::PlaySkip { play: 2, skip: 3 },
        ChanceType::PlaySkip { play: 2, skip: 4 },
        ChanceType::PlaySkip { play: 3, skip: 1 },
        ChanceType::PlaySkip { play: 3, skip: 2 },
        ChanceType::PlaySkip { play: 3, skip: 3 },
        ChanceType::PlaySkip { play: 3, skip: 4 },
        ChanceType::PlaySkip { play: 4, skip: 1 },
        ChanceType::PlaySkip { play: 4, skip: 2 },
        ChanceType::PlaySkip { play: 4, skip: 3 },
        ChanceType::PlaySkip { play: 4, skip: 4 },
        ChanceType::SkipPlay { skip: 1, play: 1 },
        ChanceType::SkipPlay { skip: 1, play: 2 },
        ChanceType::SkipPlay { skip: 1, play: 3 },
        ChanceType::SkipPlay { skip: 1, play: 4 },
        ChanceType::SkipPlay { skip: 2, play: 1 },
        ChanceType::SkipPlay { skip: 2, play: 2 },
        ChanceType::SkipPlay { skip: 2, play: 3 },
        ChanceType::SkipPlay { skip: 2, play: 4 },
        ChanceType::SkipPlay { skip: 3, play: 1 },
        ChanceType::SkipPlay { skip: 3, play: 2 },
        ChanceType::SkipPlay { skip: 3, play: 3 },
        ChanceType::SkipPlay { skip: 3, play: 4 },
        ChanceType::SkipPlay { skip: 4, play: 1 },
        ChanceType::SkipPlay { skip: 4, play: 2 },
        ChanceType::SkipPlay { skip: 4, play: 3 },
        ChanceType::SkipPlay { skip: 4, play: 4 },
    ];
    assert_eq!(got, want);
}

#[test]
fn test_synth_patch_acd() {
    use crate::synths::SynthPatch;
    let patch = SynthPatch::from_bytes(include_bytes!("testdata/acd/1.patch")).unwrap();
    assert_eq!(patch.instrument_type_raw(), 1, "instrument_type_raw");
    let param_values: Vec<Option<f32>> =
        patch.param_values().iter().map(|v| v.as_float()).collect();
    assert_eq!(
        param_values,
        &[
            Some(0.99),
            Some(0.02),
            Some(0.03),
            Some(0.03999996),
            Some(0.54999995),
            Some(0.0),
            Some(0.089999914),
            Some(0.06999993),
            Some(0.06999993),
            Some(400.00003),
            Some(0.5),
            Some(1.0),
            Some(1.0),
            Some(0.0),
            Some(0.14),
            Some(0.0),
            Some(0.5),
            Some(0.0),
            Some(0.5),
            Some(0.0),
            Some(0.5),
            Some(0.0),
            Some(0.5),
            Some(1.0),
            Some(1.0),
            Some(2.0),
            Some(0.0),
            Some(0.0),
            Some(1.0)
        ],
        "param_values"
    );
    let macros = patch.macros();
    let macro0 = &macros[0];
    assert_eq!(macro0.name(), "Attack", "macros[0].name");
    assert_eq!(macro0.is_bipolar(), true, "macros[0].is_bipolar");
    let modifiers: Vec<(i32, f32)> = macro0
        .modifiers()
        .iter()
        .map(|m| (m.param_id(), m.amount()))
        .collect();
    assert_eq!(modifiers, &[(19, 1.0), (15, 1.0)]);
}

#[test]
fn test_vp_midi_note_length() {
    use crate::patterns::Pattern;
    let pattern =
        Pattern::from_bytes(include_bytes!("testdata/various-params/patterns/0.pattern")).unwrap();
    let tracks = pattern.tracks();
    let track = &tracks[9]; // "various-patterns" has a selection of note lengths encoded in the steps of this track
    // (the first four steps in this track are inactive and so note_length
    // returns None for them)
    let got: Vec<u8> = track
        .steps()
        .iter()
        .filter_map(|s| s.midi_params().note_length().map(|l| l.as_quarter_steps()))
        .collect();
    let want: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    assert_eq!(got, want);
}
