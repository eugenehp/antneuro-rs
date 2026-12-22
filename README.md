# antneuro

Rust driver for **ANT Neuro eego** amplifiers (board ids 24–36 and 51): the
amplifier
whose type matches the board (and `params.serial_number`, if given);
reference channels to the EEG rows and bipolar ones to the EMG rows, with
the sample counter and trigger; impedance mode (Ω, twice a second); and
`config_board` with `sampling_rate:`, `reference_range:`, `bipolar_range:`,
`impedance_mode:` and `get_info`.

It needs ANT Neuro's eego SDK library (1.3.29: `eego-SDK.dll` on Windows,
`libeego-SDK.so` on Linux), which is not distributed here: put it next to
the executable or point `EEGO_SDK_PATH` at it. The eego SDK has its own
licence (eemagine Medical Imaging Solutions GmbH). On macOS the board
reports itself unsupported.

Not verified against hardware.

```rust
use antneuro::prelude::*;

fn main() -> antneuro::Result<()> {
    let mut board = AntNeuro::new(AntNeuroBoard::Ee411, InputParams::default());
    board.prepare_session()?;
    board.start_stream(DEFAULT_BUFFER_SIZE, "")?;
    std::thread::sleep(std::time::Duration::from_secs(1));
    let data = board.get_board_data(None, Preset::Default)?;
    board.release_session()?;
    Ok(())
}
```

The API is one `Board` trait: `prepare_session`, `start_stream`,
`get_board_data` / `get_current_board_data`, `insert_marker`, `stop_stream`,
`release_session`. Data comes back as one `Vec<f64>` per row of the board
descriptor (`descr`).

Streamers: pass `file://<path>:w`,
`streaming_board://<multicast ip>:<port>` or `plotjuggler_udp://<ip>:<port>` to
`start_stream`, or add and remove them with `add_streamer` / `delete_streamer`.

With the `rlsl-013` feature, `lsl://<name>:<group>` streams a preset to a Lab
Streaming Layer outlet (through [`rlsl`](https://crates.io/crates/rlsl), re-exported
as `antneuro::rlsl`). `rlsl` is GPL-3.0, so a build with that feature is GPL-3.0.

MIT licensed.
