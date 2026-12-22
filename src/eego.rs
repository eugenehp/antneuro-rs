//! The eego amplifier SDK (eemagine / ANT Neuro), loaded at runtime: its C
//! API (`eemagine/sdk/wrapper.h`, SDK 1.3.29), as the SDK's C++ wrapper
//! calls it.
//!
//! The library is ANT Neuro's and is not shipped here: `eego-SDK.dll` on
//! Windows, `libeego-SDK.so` on Linux (the platforms it exists for), found
//! at `EEGO_SDK_PATH`, next to the executable, or on the library search path.

#![allow(non_camel_case_types, missing_docs)]

use std::ffi::{c_char, c_int};
use std::path::{Path, PathBuf};

use libloading::Library;

use crate::core::{Error, Result};

/// The SDK build the C API is checked against (`EEGO_SDK_VERSION`).
pub const EEGO_SDK_VERSION: c_int = 57168;

/// `eemagine_sdk_amplifier_info`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AmplifierInfo {
    pub id: c_int,
    pub serial: [c_char; 64],
}

/// `eemagine_sdk_channel_info`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelInfo {
    pub index: c_int,
    pub r#type: c_int,
}

/// `eemagine_sdk_channel_type`.
pub mod channel_type {
    use std::ffi::c_int;
    pub const REFERENCE: c_int = 0;
    pub const BIPOLAR: c_int = 1;
    pub const ACCELEROMETER: c_int = 2;
    pub const GYROSCOPE: c_int = 3;
    pub const MAGNETOMETER: c_int = 4;
    pub const TRIGGER: c_int = 5;
    pub const SAMPLE_COUNTER: c_int = 6;
    pub const IMPEDANCE_REFERENCE: c_int = 7;
    pub const IMPEDANCE_GROUND: c_int = 8;
}

macro_rules! sdk {
    ($($field:ident = $sym:literal: $ty:ty;)*) => {
        /// The eego SDK functions, resolved from the library.
        pub struct Eego {
            _lib: Library,
            $(pub $field: $ty,)*
        }

        impl Eego {
            fn resolve(lib: Library) -> Result<Self> {
                // SAFETY: each symbol is looked up by the name and C signature
                // the SDK's wrapper.h declares.
                unsafe {
                    $(
                        let $field: $ty = *lib
                            .get::<$ty>(concat!($sym, "\0").as_bytes())
                            .map_err(|e| Error::General(format!("Can't load function: {}: {e}", $sym)))?;
                    )*
                    Ok(Self { _lib: lib, $($field,)* })
                }
            }
        }
    };
}

sdk! {
    init = "eemagine_sdk_init": unsafe extern "C" fn();
    exit = "eemagine_sdk_exit": unsafe extern "C" fn();
    get_version = "eemagine_sdk_get_version": unsafe extern "C" fn() -> c_int;
    get_amplifiers_info = "eemagine_sdk_get_amplifiers_info": unsafe extern "C" fn(*mut AmplifierInfo, c_int) -> c_int;
    open_amplifier = "eemagine_sdk_open_amplifier": unsafe extern "C" fn(c_int) -> c_int;
    close_amplifier = "eemagine_sdk_close_amplifier": unsafe extern "C" fn(c_int) -> c_int;
    get_amplifier_channel_list = "eemagine_sdk_get_amplifier_channel_list": unsafe extern "C" fn(c_int, *mut ChannelInfo, c_int) -> c_int;
    get_amplifier_serial = "eemagine_sdk_get_amplifier_serial": unsafe extern "C" fn(c_int, *mut c_char, c_int) -> c_int;
    get_amplifier_version = "eemagine_sdk_get_amplifier_version": unsafe extern "C" fn(c_int) -> c_int;
    get_amplifier_type = "eemagine_sdk_get_amplifier_type": unsafe extern "C" fn(c_int, *mut c_char, c_int) -> c_int;
    get_amplifier_power_state = "eemagine_sdk_get_amplifier_power_state": unsafe extern "C" fn(c_int, *mut c_int, *mut c_int, *mut c_int) -> c_int;
    get_amplifier_sampling_rates_available = "eemagine_sdk_get_amplifier_sampling_rates_available": unsafe extern "C" fn(c_int, *mut c_int, c_int) -> c_int;
    get_amplifier_reference_ranges_available = "eemagine_sdk_get_amplifier_reference_ranges_available": unsafe extern "C" fn(c_int, *mut f64, c_int) -> c_int;
    get_amplifier_bipolar_ranges_available = "eemagine_sdk_get_amplifier_bipolar_ranges_available": unsafe extern "C" fn(c_int, *mut f64, c_int) -> c_int;
    open_eeg_stream = "eemagine_sdk_open_eeg_stream": unsafe extern "C" fn(c_int, c_int, f64, f64, *const ChannelInfo, c_int) -> c_int;
    open_impedance_stream = "eemagine_sdk_open_impedance_stream": unsafe extern "C" fn(c_int, *const ChannelInfo, c_int) -> c_int;
    close_stream = "eemagine_sdk_close_stream": unsafe extern "C" fn(c_int) -> c_int;
    get_stream_channel_list = "eemagine_sdk_get_stream_channel_list": unsafe extern "C" fn(c_int, *mut ChannelInfo, c_int) -> c_int;
    get_stream_channel_count = "eemagine_sdk_get_stream_channel_count": unsafe extern "C" fn(c_int) -> c_int;
    prefetch = "eemagine_sdk_prefetch": unsafe extern "C" fn(c_int) -> c_int;
    get_data = "eemagine_sdk_get_data": unsafe extern "C" fn(c_int, *mut f64, c_int) -> c_int;
    get_error_string = "eemagine_sdk_get_error_string": unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
}

/// The library's file name on this platform.
pub fn library_name() -> Option<&'static str> {
    let wide = cfg!(target_pointer_width = "64");
    if cfg!(windows) {
        Some(if wide {
            "eego-SDK.dll"
        } else {
            "eego-SDK32.dll"
        })
    } else if cfg!(target_os = "linux") {
        Some(if wide {
            "libeego-SDK.so"
        } else {
            "libeego-SDK32.so"
        })
    } else {
        None
    }
}

/// A NUL-terminated C buffer as a `String`.
pub fn c_string(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

impl Eego {
    /// Loads the SDK (`path`, else `EEGO_SDK_PATH`, next to the executable,
    /// the search path), checks its version and calls `eemagine_sdk_init`
    /// (the C++ wrapper's `factory`).
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let name = library_name()
            .ok_or_else(|| Error::Unsupported("ANT Neuro boards need Windows or Linux".into()))?;
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(p) = path {
            candidates.push(p.to_path_buf());
        }
        if let Some(p) = std::env::var_os("EEGO_SDK_PATH") {
            candidates.push(PathBuf::from(p));
        }
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf))
        {
            candidates.push(dir.join(name));
        }
        candidates.push(PathBuf::from(name));
        let mut last = String::new();
        for c in &candidates {
            // SAFETY: loading the SDK runs its initialisers.
            match unsafe { Library::new(c) } {
                Ok(lib) => {
                    let sdk = Self::resolve(lib)?;
                    // SAFETY: a resolved SDK function, no arguments.
                    let v = unsafe { (sdk.get_version)() };
                    if v != EEGO_SDK_VERSION {
                        return Err(Error::BoardNotReady(format!(
                            "Eego SDK version mismatch ({v}, need {EEGO_SDK_VERSION})"
                        )));
                    }
                    // SAFETY: as above.
                    unsafe { (sdk.init)() };
                    return Ok(sdk);
                }
                Err(e) => last = e.to_string(),
            }
        }
        Err(Error::BoardNotReady(format!(
            "Could not load Library: {name}: {last}"
        )))
    }

    /// The SDK's message for its last error.
    pub fn last_error(&self) -> String {
        let mut buf = [0 as c_char; 1024];
        // SAFETY: the buffer is as long as the size passed.
        unsafe { (self.get_error_string)(buf.as_mut_ptr(), buf.len() as c_int) };
        c_string(&buf)
    }

    /// `_return_value_guard`: negative codes are errors, with the SDK's
    /// message.
    pub fn guard(&self, rv: c_int) -> Result<c_int> {
        let kind = match rv {
            -1 => "not connected",
            -2 => "already exists",
            -3 => "not found",
            -4 => "incorrect value",
            -5 => "internal error",
            -6 => "unknown",
            _ => return Ok(rv),
        };
        let msg = self.last_error();
        Err(if rv == -3 {
            Error::BoardNotReady(format!("{kind}: {msg}"))
        } else {
            Error::General(format!("{kind}: {msg}"))
        })
    }
}

impl Drop for Eego {
    fn drop(&mut self) {
        // SAFETY: the factory's destructor.
        unsafe { (self.exit)() };
    }
}
