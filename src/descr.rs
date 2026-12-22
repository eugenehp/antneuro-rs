//! Board descriptors — the row layout every sample follows.
//! Regenerate rather than edit by hand.

/// Presets: which stream of the board a row belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Preset {
    Default,
    Auxiliary,
    Ancillary,
}

/// One preset's layout: which row of a sample holds what.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardDescr {
    pub name: &'static str,
    pub sampling_rate: u32,
    pub num_rows: usize,
    pub timestamp_channel: usize,
    pub marker_channel: usize,
    pub package_num_channel: Option<usize>,
    pub battery_channel: Option<usize>,
    pub eeg_channels: &'static [usize],
    pub emg_channels: &'static [usize],
    pub ecg_channels: &'static [usize],
    pub eog_channels: &'static [usize],
    pub eda_channels: &'static [usize],
    pub ppg_channels: &'static [usize],
    pub accel_channels: &'static [usize],
    pub rotation_channels: &'static [usize],
    pub gyro_channels: &'static [usize],
    pub magnetometer_channels: &'static [usize],
    pub temperature_channels: &'static [usize],
    pub resistance_channels: &'static [usize],
    pub analog_channels: &'static [usize],
    pub optical_channels: &'static [usize],
    pub other_channels: &'static [usize],
    /// Comma-separated electrode names, where known.
    pub eeg_names: Option<&'static str>,
}

/// Board id 24 (`AntNeuroEE410`).
pub const ANTNEUROEE410_ID: i32 = 24;

/// `AntNeuroEE410`'s presets.
pub static ANTNEUROEE410: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE410",
        sampling_rate: 2000,
        num_rows: 14,
        timestamp_channel: 12,
        marker_channel: 13,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[],
        emg_channels: &[1, 2, 3, 4, 5, 6, 7, 8],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[11],
        eeg_names: None,
    },
)];

/// Board id 25 (`AntNeuroEE411`).
pub const ANTNEUROEE411_ID: i32 = 25;

/// `AntNeuroEE411`'s presets.
pub static ANTNEUROEE411: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE411",
        sampling_rate: 2000,
        num_rows: 14,
        timestamp_channel: 12,
        marker_channel: 13,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[1, 2, 3, 4, 5, 6, 7, 8],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[11],
        eeg_names: None,
    },
)];

/// Board id 26 (`AntNeuroEE430`).
pub const ANTNEUROEE430_ID: i32 = 26;

/// `AntNeuroEE430`'s presets.
pub static ANTNEUROEE430: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE430",
        sampling_rate: 512,
        num_rows: 14,
        timestamp_channel: 12,
        marker_channel: 13,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[1, 2, 3, 4, 5, 6, 7, 8],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[11],
        eeg_names: None,
    },
)];

/// Board id 27 (`AntNeuroEE211`).
pub const ANTNEUROEE211_ID: i32 = 27;

/// `AntNeuroEE211`'s presets.
pub static ANTNEUROEE211: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE211",
        sampling_rate: 2000,
        num_rows: 70,
        timestamp_channel: 68,
        marker_channel: 69,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
        ],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[67],
        eeg_names: None,
    },
)];

/// Board id 28 (`AntNeuroEE212`).
pub const ANTNEUROEE212_ID: i32 = 28;

/// `AntNeuroEE212`'s presets.
pub static ANTNEUROEE212: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE212",
        sampling_rate: 2000,
        num_rows: 38,
        timestamp_channel: 36,
        marker_channel: 37,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32,
        ],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[35],
        eeg_names: None,
    },
)];

/// Board id 29 (`AntNeuroEE213`).
pub const ANTNEUROEE213_ID: i32 = 29;

/// `AntNeuroEE213`'s presets.
pub static ANTNEUROEE213: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE213",
        sampling_rate: 2000,
        num_rows: 22,
        timestamp_channel: 20,
        marker_channel: 21,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[19],
        eeg_names: None,
    },
)];

/// Board id 30 (`AntNeuroEE214`).
pub const ANTNEUROEE214_ID: i32 = 30;

/// `AntNeuroEE214`'s presets.
pub static ANTNEUROEE214: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE214",
        sampling_rate: 2000,
        num_rows: 62,
        timestamp_channel: 60,
        marker_channel: 61,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32,
        ],
        emg_channels: &[
            33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54,
            55, 56,
        ],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 57, 58,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[59],
        eeg_names: None,
    },
)];

/// Board id 31 (`AntNeuroEE215`).
pub const ANTNEUROEE215_ID: i32 = 31;

/// `AntNeuroEE215`'s presets.
pub static ANTNEUROEE215: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE215",
        sampling_rate: 2000,
        num_rows: 94,
        timestamp_channel: 92,
        marker_channel: 93,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
        ],
        emg_channels: &[
            65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86,
            87, 88,
        ],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 89, 90,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[91],
        eeg_names: None,
    },
)];

/// Board id 32 (`AntNeuroEE221`).
pub const ANTNEUROEE221_ID: i32 = 32;

/// `AntNeuroEE221`'s presets.
pub static ANTNEUROEE221: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE221",
        sampling_rate: 16000,
        num_rows: 22,
        timestamp_channel: 20,
        marker_channel: 21,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[19],
        eeg_names: None,
    },
)];

/// Board id 33 (`AntNeuroEE222`).
pub const ANTNEUROEE222_ID: i32 = 33;

/// `AntNeuroEE222`'s presets.
pub static ANTNEUROEE222: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE222",
        sampling_rate: 16000,
        num_rows: 38,
        timestamp_channel: 36,
        marker_channel: 37,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32,
        ],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[35],
        eeg_names: None,
    },
)];

/// Board id 34 (`AntNeuroEE223`).
pub const ANTNEUROEE223_ID: i32 = 34;

/// `AntNeuroEE223`'s presets.
pub static ANTNEUROEE223: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE223",
        sampling_rate: 16000,
        num_rows: 62,
        timestamp_channel: 60,
        marker_channel: 61,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32,
        ],
        emg_channels: &[
            33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54,
            55, 56,
        ],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 57, 58,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[59],
        eeg_names: None,
    },
)];

/// Board id 35 (`AntNeuroEE224`).
pub const ANTNEUROEE224_ID: i32 = 35;

/// `AntNeuroEE224`'s presets.
pub static ANTNEUROEE224: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE224",
        sampling_rate: 16000,
        num_rows: 70,
        timestamp_channel: 68,
        marker_channel: 69,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
        ],
        emg_channels: &[],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[67],
        eeg_names: None,
    },
)];

/// Board id 36 (`AntNeuroEE225`).
pub const ANTNEUROEE225_ID: i32 = 36;

/// `AntNeuroEE225`'s presets.
pub static ANTNEUROEE225: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE225",
        sampling_rate: 16000,
        num_rows: 94,
        timestamp_channel: 92,
        marker_channel: 93,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
        ],
        emg_channels: &[
            65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86,
            87, 88,
        ],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
            47, 48, 49, 50, 51, 52, 53, 54, 55, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 89, 90,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[91],
        eeg_names: None,
    },
)];

/// Board id 51 (`AntNeuroEE511`).
pub const ANTNEUROEE511_ID: i32 = 51;

/// `AntNeuroEE511`'s presets.
pub static ANTNEUROEE511: &[(Preset, BoardDescr)] = &[(
    Preset::Default,
    BoardDescr {
        name: "AntNeuroEE511",
        sampling_rate: 4096,
        num_rows: 34,
        timestamp_channel: 32,
        marker_channel: 33,
        package_num_channel: Some(0),
        battery_channel: None,
        eeg_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        ],
        emg_channels: &[25, 26, 27, 28],
        ecg_channels: &[],
        eog_channels: &[],
        eda_channels: &[],
        ppg_channels: &[],
        accel_channels: &[],
        rotation_channels: &[],
        gyro_channels: &[],
        magnetometer_channels: &[],
        temperature_channels: &[],
        resistance_channels: &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            29, 30,
        ],
        analog_channels: &[],
        optical_channels: &[],
        other_channels: &[31],
        eeg_names: None,
    },
)];
