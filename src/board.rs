//! The ANT Neuro eego driver.
//!
//! It drives ANT Neuro's eego SDK (see [`crate::eego`]): it
//! takes the amplifier whose type matches the board (`AntNeuro` + the SDK's
//! type, e.g. `AntNeuroEE411`) and, if given, `params.serial_number`; streams
//! its reference channels into the EEG rows and bipolar ones into the EMG
//! rows at the board's rate, with the SDK's sample counter and trigger; and
//! in impedance mode streams impedances (Ω) into the resistance rows twice a
//! second.
//!
//! `config_board`: `sampling_rate:<Hz>`, `reference_range:<V>`,
//! `bipolar_range:<V>` (each one the amplifier offers),
//! `impedance_mode:<0|1>` (takes effect on the next `start_stream`), and
//! `get_info` (the amplifier's type, firmware, serial number, rates, ranges
//! and power state as JSON).
//!
//! The SDK exists for Windows and Linux; on macOS the board reports itself
//! unsupported.

use std::ffi::{c_char, c_int};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::core::{json_number, timestamp, Board, Buffers, Error, InputParams, Result};
use crate::descr::{self, BoardDescr, Preset};
use crate::eego::{c_string, channel_type, ChannelInfo, Eego};

/// The supported eego amplifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntNeuroBoard {
    Ee410,
    Ee411,
    Ee430,
    Ee211,
    Ee212,
    Ee213,
    Ee214,
    Ee215,
    Ee221,
    Ee222,
    Ee223,
    Ee224,
    Ee225,
    Ee511,
}

impl AntNeuroBoard {
    pub const ALL: [Self; 14] = [
        Self::Ee410,
        Self::Ee411,
        Self::Ee430,
        Self::Ee211,
        Self::Ee212,
        Self::Ee213,
        Self::Ee214,
        Self::Ee215,
        Self::Ee221,
        Self::Ee222,
        Self::Ee223,
        Self::Ee224,
        Self::Ee225,
        Self::Ee511,
    ];

    pub fn board_id(self) -> i32 {
        match self {
            Self::Ee410 => descr::ANTNEUROEE410_ID,
            Self::Ee411 => descr::ANTNEUROEE411_ID,
            Self::Ee430 => descr::ANTNEUROEE430_ID,
            Self::Ee211 => descr::ANTNEUROEE211_ID,
            Self::Ee212 => descr::ANTNEUROEE212_ID,
            Self::Ee213 => descr::ANTNEUROEE213_ID,
            Self::Ee214 => descr::ANTNEUROEE214_ID,
            Self::Ee215 => descr::ANTNEUROEE215_ID,
            Self::Ee221 => descr::ANTNEUROEE221_ID,
            Self::Ee222 => descr::ANTNEUROEE222_ID,
            Self::Ee223 => descr::ANTNEUROEE223_ID,
            Self::Ee224 => descr::ANTNEUROEE224_ID,
            Self::Ee225 => descr::ANTNEUROEE225_ID,
            Self::Ee511 => descr::ANTNEUROEE511_ID,
        }
    }

    pub fn presets(self) -> &'static [(Preset, BoardDescr)] {
        match self {
            Self::Ee410 => descr::ANTNEUROEE410,
            Self::Ee411 => descr::ANTNEUROEE411,
            Self::Ee430 => descr::ANTNEUROEE430,
            Self::Ee211 => descr::ANTNEUROEE211,
            Self::Ee212 => descr::ANTNEUROEE212,
            Self::Ee213 => descr::ANTNEUROEE213,
            Self::Ee214 => descr::ANTNEUROEE214,
            Self::Ee215 => descr::ANTNEUROEE215,
            Self::Ee221 => descr::ANTNEUROEE221,
            Self::Ee222 => descr::ANTNEUROEE222,
            Self::Ee223 => descr::ANTNEUROEE223,
            Self::Ee224 => descr::ANTNEUROEE224,
            Self::Ee225 => descr::ANTNEUROEE225,
            Self::Ee511 => descr::ANTNEUROEE511,
        }
    }

    pub fn for_board_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.board_id() == id)
    }

    /// The board's name, which the amplifier's type must give.
    pub fn name(self) -> &'static str {
        self.presets()[0].1.name
    }
}

/// `std::stoi` / `std::stod`: leading space, then the longest number prefix.
fn stod(s: &str) -> Option<f64> {
    let t = s.trim_start();
    (1..=t.len())
        .rev()
        .filter(|&e| t.is_char_boundary(e))
        .find_map(|e| t[..e].parse::<f64>().ok())
}

fn stoi(s: &str) -> Option<i32> {
    let t = s.trim_start();
    let (sign, digits) = match t.as_bytes().first() {
        Some(b'-') => (-1, &t[1..]),
        Some(b'+') => (1, &t[1..]),
        _ => (1, t),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    digits[..end]
        .parse::<i64>()
        .ok()
        .and_then(|v| i32::try_from(sign * v).ok())
}

/// Where each stream channel goes in a row.
/// `None` channels are dropped.
pub fn fill_row(
    types: &[c_int],
    sample: &[f64],
    d: &BoardDescr,
    impedance: bool,
    package: &mut [f64],
) {
    let (mut eeg, mut emg, mut res) = (0usize, 0usize, 0usize);
    for (j, &t) in types.iter().enumerate() {
        let v = sample[j];
        if t == channel_type::REFERENCE && eeg < d.eeg_channels.len() {
            package[d.eeg_channels[eeg]] = v;
            eeg += 1;
            if impedance {
                res += 1;
            }
        }
        if t == channel_type::BIPOLAR && emg < d.emg_channels.len() {
            package[d.emg_channels[emg]] = v;
            emg += 1;
            if impedance {
                res += 1;
            }
        }
        if t == channel_type::SAMPLE_COUNTER {
            if let Some(p) = d.package_num_channel {
                package[p] = v;
            }
        }
        if t == channel_type::TRIGGER {
            if let Some(&o) = d.other_channels.first() {
                package[o] = v;
            }
        }
        if (t == channel_type::IMPEDANCE_REFERENCE || t == channel_type::IMPEDANCE_GROUND)
            && res < d.resistance_channels.len()
        {
            package[d.resistance_channels[res]] = v;
            res += 1;
        }
    }
}

struct Amp {
    sdk: Arc<Eego>,
    id: c_int,
}

impl Amp {
    fn ints(
        &self,
        f: unsafe extern "C" fn(c_int, *mut c_int, c_int) -> c_int,
    ) -> Result<Vec<c_int>> {
        let mut buf = vec![0 as c_int; 1024];
        // SAFETY: the buffer holds the 1024 entries passed.
        let n = self
            .sdk
            .guard(unsafe { f(self.id, buf.as_mut_ptr(), 1024) })?;
        buf.truncate(n.max(0) as usize);
        Ok(buf)
    }

    fn doubles(
        &self,
        f: unsafe extern "C" fn(c_int, *mut f64, c_int) -> c_int,
    ) -> Result<Vec<f64>> {
        let mut buf = vec![0.0; 1024];
        // SAFETY: as above.
        let n = self
            .sdk
            .guard(unsafe { f(self.id, buf.as_mut_ptr(), 1024) })?;
        buf.truncate(n.max(0) as usize);
        Ok(buf)
    }

    fn text(&self, f: unsafe extern "C" fn(c_int, *mut c_char, c_int) -> c_int) -> Result<String> {
        let mut buf = vec![0 as c_char; 1024];
        // SAFETY: as above.
        self.sdk
            .guard(unsafe { f(self.id, buf.as_mut_ptr(), 1024) })?;
        Ok(c_string(&buf))
    }

    fn kind(&self) -> Result<String> {
        self.text(self.sdk.get_amplifier_type)
    }

    fn serial(&self) -> Result<String> {
        self.text(self.sdk.get_amplifier_serial)
    }

    fn sampling_rates(&self) -> Result<Vec<c_int>> {
        self.ints(self.sdk.get_amplifier_sampling_rates_available)
    }

    fn reference_ranges(&self) -> Result<Vec<f64>> {
        self.doubles(self.sdk.get_amplifier_reference_ranges_available)
    }

    fn bipolar_ranges(&self) -> Result<Vec<f64>> {
        self.doubles(self.sdk.get_amplifier_bipolar_ranges_available)
    }

    /// The reference (and, unless `impedance`, bipolar) channels: the C++
    /// wrapper's `getChannelList(ref_mask, bip_mask)` with full masks.
    fn channels(&self, impedance: bool) -> Result<Vec<ChannelInfo>> {
        let mut buf = vec![
            ChannelInfo {
                index: 0,
                r#type: 0
            };
            1024
        ];
        // SAFETY: the buffer holds the 1024 entries passed.
        let n = self.sdk.guard(unsafe {
            (self.sdk.get_amplifier_channel_list)(self.id, buf.as_mut_ptr(), 1024)
        })?;
        buf.truncate(n.max(0) as usize);
        Ok(buf
            .into_iter()
            .filter(|c| {
                c.r#type == channel_type::REFERENCE
                    || (!impedance && c.r#type == channel_type::BIPOLAR)
            })
            .collect())
    }
}

impl Drop for Amp {
    fn drop(&mut self) {
        // SAFETY: an amplifier the SDK opened, closed once.
        unsafe { (self.sdk.close_amplifier)(self.id) };
    }
}

/// An open eego stream.
struct Stream {
    sdk: Arc<Eego>,
    id: c_int,
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: a stream the SDK opened, closed once.
        unsafe { (self.sdk.close_stream)(self.id) };
    }
}

/// An ANT Neuro eego amplifier.
pub struct AntNeuro {
    board: AntNeuroBoard,
    params: InputParams,
    library: Option<PathBuf>,
    buffers: Buffers,
    amp: Option<Arc<Amp>>,
    sampling_rate: f64,
    reference_range: f64,
    bipolar_range: f64,
    impedance_mode: bool,
    keep_alive: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AntNeuro {
    pub fn new(board: AntNeuroBoard, params: InputParams) -> Self {
        Self {
            board,
            params,
            library: None,
            buffers: Buffers::new(board.presets()),
            amp: None,
            sampling_rate: f64::from(board.presets()[0].1.sampling_rate),
            reference_range: -1.0,
            bipolar_range: -1.0,
            impedance_mode: false,
            keep_alive: Arc::default(),
            thread: None,
        }
    }

    /// Loads the SDK from `path` rather than searching for it.
    pub fn with_library_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.library = Some(path.into());
        self
    }

    pub fn board(&self) -> AntNeuroBoard {
        self.board
    }

    fn amp(&self) -> Result<&Arc<Amp>> {
        self.amp
            .as_ref()
            .ok_or(Error::BoardNotReady("session is not prepared".into()))
    }

    fn info_json(&self) -> Result<String> {
        let amp = self.amp()?;
        let (mut powered, mut charging, mut level) = (0, 0, 0);
        // SAFETY: valid out-pointers.
        amp.sdk.guard(unsafe {
            (amp.sdk.get_amplifier_power_state)(amp.id, &mut powered, &mut charging, &mut level)
        })?;
        // SAFETY: plain query.
        let fw = amp
            .sdk
            .guard(unsafe { (amp.sdk.get_amplifier_version)(amp.id) })?;
        let doubles = |v: Vec<f64>| v.into_iter().map(json_number).collect::<Vec<_>>().join(",");
        let ints = |v: Vec<c_int>| {
            v.into_iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let esc = |s: String| s.replace('\\', "\\\\").replace('"', "\\\"");
        // nlohmann's dump: keys sorted, compact.
        Ok(format!(
            "{{\"bipolar_ranges\":[{}],\"firmware_version\":{fw},\"power_state\":{{\"charging_level\":{level},\"is_charging\":{charging},\"is_powered\":{powered}}},\"reference_ranges\":[{}],\"sampling_rates\":[{}],\"serial_number\":\"{}\",\"type\":\"{}\"}}",
            doubles(amp.bipolar_ranges()?),
            doubles(amp.reference_ranges()?),
            ints(amp.sampling_rates()?),
            esc(amp.serial()?),
            esc(amp.kind()?),
        ))
    }
}

impl Board for AntNeuro {
    fn board_id(&self) -> i32 {
        self.board.board_id()
    }

    fn buffers(&self) -> &Buffers {
        &self.buffers
    }

    fn is_prepared(&self) -> bool {
        self.amp.is_some()
    }

    fn get_board_sampling_rate(&self, preset: Preset) -> Result<u32> {
        if preset == Preset::Default {
            return Ok(self.sampling_rate as u32);
        }
        self.descr(preset)
            .map(|d| d.sampling_rate)
            .ok_or_else(|| Error::InvalidArguments(format!("no preset {preset:?} for this board")))
    }

    /// Loads the SDK and takes the matching amplifier.
    fn prepare_session(&mut self) -> Result<()> {
        if self.is_prepared() {
            return Ok(());
        }
        let sdk = Arc::new(Eego::load(self.library.as_deref())?);
        let mut infos = vec![
            crate::eego::AmplifierInfo {
                id: 0,
                serial: [0; 64]
            };
            64
        ];
        // SAFETY: the buffer holds the 64 entries passed.
        let n = unsafe { (sdk.get_amplifiers_info)(infos.as_mut_ptr(), 64) }.max(0) as usize;
        if n == 0 {
            return Err(Error::BoardNotReady("no ANT amplifiers found.".into()));
        }
        let expected_name = self.board.name();
        let expected_serial = self.params.serial_number.clone();
        let mut chosen = None;
        for info in infos.into_iter().take(n) {
            // The C++ wrapper opens each amplifier it lists.
            // SAFETY: an id the SDK listed.
            unsafe { (sdk.open_amplifier)(info.id) };
            let amp = Amp {
                sdk: Arc::clone(&sdk),
                id: info.id,
            };
            if chosen.is_some() {
                continue; // dropped: closed
            }
            let name = format!("AntNeuro{}", amp.kind().unwrap_or_default());
            let serial = amp.serial().unwrap_or_default();
            if name != expected_name || (!expected_serial.is_empty() && serial != expected_serial) {
                log::info!("Found non-matching amplifier (board name {name}, serial {serial})");
                continue;
            }
            log::info!("Found amplifier (board name {name}, serial {serial})");
            chosen = Some(amp);
        }
        let amp = chosen.ok_or_else(|| {
            Error::BoardNotReady(
                "no amplifier matched the given board name and serial number.".into(),
            )
        })?;
        self.reference_range = *amp
            .reference_ranges()?
            .first()
            .ok_or_else(|| Error::BoardNotReady("no reference ranges".into()))?;
        self.bipolar_range = *amp
            .bipolar_ranges()?
            .first()
            .ok_or_else(|| Error::BoardNotReady("no bipolar ranges".into()))?;
        if self.sampling_rate < 0.0 {
            self.sampling_rate = f64::from(
                *amp.sampling_rates()?
                    .first()
                    .ok_or_else(|| Error::BoardNotReady("no sampling rates".into()))?,
            );
        }
        self.impedance_mode = false;
        self.amp = Some(Arc::new(amp));
        Ok(())
    }

    fn start_stream(&mut self, buffer_size: usize, streamer_params: &str) -> Result<()> {
        if self.thread.is_some() {
            return Err(Error::StreamAlreadyRunning);
        }
        let amp = Arc::clone(self.amp()?);
        self.buffers.prepare(buffer_size, streamer_params)?;
        let impedance = self.impedance_mode;
        let channels = amp.channels(impedance)?;
        let sdk = &amp.sdk;
        // SAFETY: a live amplifier and a channel list of the length passed.
        let id = unsafe {
            if impedance {
                (sdk.open_impedance_stream)(amp.id, channels.as_ptr(), channels.len() as c_int)
            } else {
                log::info!(
                    "start eeg stream (sampling rate: {}, reference range: {}, bipolar range: {})",
                    self.sampling_rate,
                    self.reference_range,
                    self.bipolar_range
                );
                (sdk.open_eeg_stream)(
                    amp.id,
                    self.sampling_rate as c_int,
                    self.reference_range,
                    self.bipolar_range,
                    channels.as_ptr(),
                    channels.len() as c_int,
                )
            }
        };
        let id = sdk
            .guard(id)
            .map_err(|e| Error::General(format!("stream thread error: {e}")))?;
        let stream = Stream {
            sdk: Arc::clone(sdk),
            id,
        };
        self.keep_alive.store(true, Ordering::SeqCst);
        let (keep_alive, buffers) = (Arc::clone(&self.keep_alive), self.buffers.clone());
        let d = self.buffers.descr(Preset::Default).expect("default preset");
        self.thread = Some(std::thread::spawn(move || {
            let sdk = Arc::clone(&stream.sdk);
            let mut list = vec![
                ChannelInfo {
                    index: 0,
                    r#type: 0
                };
                1024
            ];
            // SAFETY: the buffer holds the 1024 entries passed.
            let n = unsafe { (sdk.get_stream_channel_list)(stream.id, list.as_mut_ptr(), 1024) };
            let types: Vec<c_int> = list
                .iter()
                .take(n.max(0) as usize)
                .map(|c| c.r#type)
                .collect();
            // SAFETY: plain query.
            let nch = unsafe { (sdk.get_stream_channel_count)(stream.id) }.max(1) as usize;
            let mut package = vec![0.0; d.num_rows];
            let mut imp_num = 0u64;
            while keep_alive.load(Ordering::SeqCst) {
                // SAFETY: a live stream.
                let bytes = unsafe { (sdk.prefetch)(stream.id) };
                let Ok(bytes) = sdk.guard(bytes) else {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                };
                let mut buf = vec![0.0; bytes.max(0) as usize / 8];
                // SAFETY: the buffer is `bytes` long.
                if sdk
                    .guard(unsafe { (sdk.get_data)(stream.id, buf.as_mut_ptr(), bytes) })
                    .is_err()
                {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                for sample in buf.chunks_exact(nch) {
                    package.iter_mut().for_each(|v| *v = 0.0);
                    fill_row(&types, sample, d, impedance, &mut package);
                    package[d.timestamp_channel] = timestamp();
                    if impedance {
                        if let Some(p) = d.package_num_channel {
                            package[p] = imp_num as f64;
                        }
                        imp_num += 1;
                    }
                    buffers.push_package(&mut package, Preset::Default);
                }
                std::thread::sleep(Duration::from_millis(1));
                if impedance {
                    // Twice a second is enough; unthrottled it gives ~64 Hz.
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
            drop(stream);
        }));
        Ok(())
    }

    fn stop_stream(&mut self) -> Result<()> {
        let t = self.thread.take().ok_or(Error::StreamThreadNotRunning)?;
        self.keep_alive.store(false, Ordering::SeqCst);
        let _ = t.join();
        Ok(())
    }

    fn release_session(&mut self) -> Result<()> {
        if self.is_prepared() {
            if self.thread.is_some() {
                let _ = self.stop_stream();
            }
            self.buffers.free();
        }
        self.amp = None;
        Ok(())
    }

    fn config_board(&mut self, config: &str) -> Result<String> {
        let amp = Arc::clone(self.amp()?);
        let after = |prefix: &str| config.get(prefix.len()..).unwrap_or("").to_string();
        let bad = |what: &str| Error::InvalidArguments(format!("invalid {what}: {config}"));
        if config.contains("sampling_rate:") {
            let v = stoi(&after("sampling_rate:")).ok_or_else(|| bad("sampling rate"))?;
            let allowed = amp.sampling_rates()?;
            if !allowed.contains(&v) {
                return Err(Error::InvalidArguments(format!(
                    "sampling rate {v} not in {allowed:?}"
                )));
            }
            self.sampling_rate = f64::from(v);
        } else if config.contains("reference_range:") {
            let v = stod(&after("reference_range:")).ok_or_else(|| bad("reference range"))?;
            let allowed = amp.reference_ranges()?;
            if !allowed.contains(&v) {
                return Err(Error::InvalidArguments(format!(
                    "reference range {v} not in {allowed:?}"
                )));
            }
            self.reference_range = v;
        } else if config.contains("bipolar_range:") {
            let v = stod(&after("bipolar_range:")).ok_or_else(|| bad("bipolar range"))?;
            let allowed = amp.bipolar_ranges()?;
            if !allowed.contains(&v) {
                return Err(Error::InvalidArguments(format!(
                    "bipolar range {v} not in {allowed:?}"
                )));
            }
            self.bipolar_range = v;
        } else if config.contains("impedance_mode:") {
            match after("impedance_mode:").as_str() {
                "0" => self.impedance_mode = false,
                "1" => self.impedance_mode = true,
                _ => return Err(bad("impedance mode")),
            }
        } else if config == "get_info" {
            return self.info_json();
        } else {
            return Err(Error::InvalidArguments(format!("unknown config {config}")));
        }
        Ok(String::new())
    }
}

impl Drop for AntNeuro {
    fn drop(&mut self) {
        let _ = self.release_session();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_and_names() {
        assert_eq!(AntNeuroBoard::for_board_id(51), Some(AntNeuroBoard::Ee511));
        assert_eq!(AntNeuroBoard::Ee411.name(), "AntNeuroEE411");
        assert_eq!(AntNeuroBoard::ALL.len(), 14);
        assert_eq!(stoi(" 2048abc"), Some(2048));
        assert_eq!(stod("0.15V"), Some(0.15));
    }

    #[test]
    fn rows_by_channel_type() {
        let d = &descr::ANTNEUROEE511[0].1;
        let types = [
            channel_type::REFERENCE,
            channel_type::REFERENCE,
            channel_type::BIPOLAR,
            channel_type::TRIGGER,
            channel_type::SAMPLE_COUNTER,
        ];
        let mut p = vec![0.0; d.num_rows];
        fill_row(&types, &[1.0, 2.0, 3.0, 4.0, 5.0], d, false, &mut p);
        assert_eq!(
            (
                p[d.eeg_channels[0]],
                p[d.eeg_channels[1]],
                p[d.emg_channels[0]]
            ),
            (1.0, 2.0, 3.0)
        );
        assert_eq!(p[d.other_channels[0]], 4.0);
        assert_eq!(p[d.package_num_channel.unwrap()], 5.0);
        // Impedance mode: the reference channels also advance the
        // resistance slot.
        let types = [channel_type::REFERENCE, channel_type::IMPEDANCE_REFERENCE];
        let mut p = vec![0.0; d.num_rows];
        fill_row(&types, &[7.0, 9.0], d, true, &mut p);
        assert_eq!(p[d.resistance_channels[1]], 9.0);
    }

    #[test]
    fn missing_library_is_an_error_not_a_crash() {
        let mut b = AntNeuro::new(AntNeuroBoard::Ee411, InputParams::default())
            .with_library_path("/nonexistent/libeego-SDK.so");
        assert!(b.prepare_session().is_err());
    }
}
