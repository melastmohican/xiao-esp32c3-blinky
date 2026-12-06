# xiao-esp32c3-blinky

Rust examples for the [Seeed Studio XIAO ESP32-C3](https://www.seeedstudio.com/Seeed-XIAO-ESP32C3-p-5431.html),
driving e-paper displays through the
[ePaper Driver Board for XIAO](https://www.seeedstudio.com/ePaper-breakout-Board-for-XIAO-V2-p-6374.html)
with the [`epdsi`](https://crates.io/crates/epdsi) driver framework.

![XIAO ESP32-C3 connected to a ZJY122250 e-paper display via FPC](images/jd79661_zjy122250.jpg)

## Why the C3

The XIAO ESP32-C6 does not work with this ePaper Driver Board — the stock Arduino
GxEPD2 sketch produces only noise on the C6, while the same sketch and the same panel
work correctly on the XIAO ESP32-C3, MG24 and nRF52840. The fault is board-level, not
in the driver software, so these examples target the C3.

## Hardware

- **Board:** Seeed Studio XIAO ESP32-C3 (`riscv32imc-unknown-none-elf`)
- **Carrier:** ePaper Driver Board for XIAO, 24-pin FPC
- **Displays verified:** Good Display GDEQ0426T82 (4.26" mono, 800x480, also 4-level grayscale and MacPaint demo),
  GDEM0213B74 and GDEY0213B74 (2.13" mono, 122x250), ZJY122250-0213AJH-E5 (2.13" quad-colour, 122x250),
  GDEM0154Z90 (1.54" tri-colour, 200x200), SE0352N14 (3.52" tri-colour),
  GDEY037T03 (3.7" mono), GDEY0266T90 (2.66" mono, 152x296, also 4-level grayscale),
  GDEY0266Z90 (2.66" tri-colour, 152x296), GDEM0154F51H (1.54" quad-colour, 200x200)

![XIAO ESP32-C3 connected to a GDEY0266T90 e-paper display via FPC](images/ssd1680_gdey0266t90.jpg)

### Pin mapping

Fixed by the driver board; nothing to wire by hand.

| Signal | XIAO pin | ESP32-C3 GPIO |
| :--- | :--- | :--- |
| RST | D0 | GPIO2 |
| CS | D1 | GPIO3 |
| BUSY | D2 | GPIO4 |
| DC | D3 | GPIO5 |
| SCK | D8 | GPIO8 |
| MOSI | D10 | GPIO10 |

MISO is unused — e-paper is write-only.

Note that these differ from the XIAO ESP32-C6, where the same `D` pins map to
GPIO0/1/2/21/19/18. The physical `D` positions are identical across the XIAO family;
only the underlying GPIO numbers change.

## Running

Build with `--release` — a debug image is over 5 MB against roughly 750 KB, and there is
no reason to flash the larger one.

### Why esp-hal is pinned

`esp-hal` is pinned to exactly `=1.0.0`. `esp-bootloader-esp-idf` 0.4.0 declares no
`esp-hal` dependency, so Cargo will happily resolve it alongside esp-hal 1.1.x — which
changes the image layout. The result builds without complaint but `espflash` then
rejects it:

```
Error: ESP-IDF App Descriptor missing in your `esp-hal` application
```

even though `esp_app_desc!()` is present and `ESP_APP_DESC` is in the binary. Two
combinations are valid:

| esp-hal | esp-bootloader-esp-idf |
| :--- | :--- |
| `1.0.0` | `0.4.0` — used here, matches the C6 project |
| `1.1.x` | `0.5.0` — declares `esp-hal ~1.1`, so Cargo enforces the pairing |

Upgrade both together or neither.

```bash
# Serial heartbeat, confirms toolchain and flashing work
cargo run --release

# Panel demos
cargo run --release --example ssd1677_gdeq0426t82_epd         # 4.26" mono, differential refresh
cargo run --release --example ssd1677_gdeq0426t82_gray4_epd   # 4.26" 4-level grayscale
cargo run --release --example ssd1677_gdeq0426t82_macpaint    # 4.26" mono, MacPaint canvas and fast partial cursive animation
cargo run --release --example ssd1680_gdem0213b74_epd         # 2.13" mono, banded partial refresh
cargo run --release --example ssd1680_gdem0213b74_gray4_epd   # 2.13" 4-level grayscale, 122x250
cargo run --release --example ssd1680_gdey0213b74_epd         # 2.13" mono, banded partial refresh (needs epdsi 0.10.4 or later)
cargo run --release --example ssd1680_gdey0213b74_gray4_epd   # 2.13" 4-level grayscale, 122x250 (needs epdsi 0.10.4 or later)
cargo run --release --example ssd1680_gdey0266t90_epd         # 2.66" mono, full + partial refresh
cargo run --release --example ssd1680_gdey0266t90_gray4_epd   # 2.66" 4-level grayscale
cargo run --release --example ssd1685_gdey0266t90h_epd        # 2.66" mono 184x360, SSD1685 (needs epdsi 0.8.0, verified on XIAO ESP32-C3; Phase 4 FastFull measured 1678 ms against 1191 ms for Full, so it is slower on this panel)
cargo run --release --example ssd1683_gdey042t81_epd        # 4.2" mono 400x300, SSD1683 (needs epdsi 0.10.1, verified on XIAO ESP32-C3: Full 1585 ms, Partial 411 ms, FastFull 1666 ms, so FastFull is slower)
cargo run --release --example ssd1683_gdey042t81_gray4_epd   # 4.2" 4-level grayscale on the SSD1683's built-in waveform (Gray4Otp), verified on XIAO ESP32-C3
cargo run --release --example ssd1680_gdey0266z90_epd         # 2.66" tri-colour, every refresh mode
cargo run --release --example ssd1680_gdey0266z90_tri_epd     # 2.66" tri-colour, PageBufferPair API
cargo run --release --example jd79661_zjy122250_epd           # 2.13" quad-colour; logs which panel it is (R70H), needs epdsi 0.8.1 or later
cargo run --release --example jd79661_gdey029f52_epd           # 2.9" quad-colour GDEY029F52 (sticker 029SW-F52-B2): geometry page, then the usual logo page, two refreshes per run; needs epdsi 0.10.2 or later
cargo run --release --example jd79667_gdey029f51h_epd           # 2.9" quad-colour GDEY029F51H, 168x384, JD79667 (sticker 029SW-F51H-B2, not F52): geometry page, then the usual logo page; needs epdsi 0.10.5 or later. The flex has rear contacts, which the Seeed driver board's dual-contact ZIF accepts
cargo run --release --example uc8179_gdey075t7_epd             # 7.5" mono 800x480, UC8179, a SeekInk HINK-T075A04 module through the GDEY075T7 alias: ten labelled screens (full, fast, base map, partial, windowed partial with swapping logos); needs epdsi 0.10.6 or later, verified on XIAO ESP32-C3
cargo run --release --example uc8179_gdey075t7_gray4_epd        # 7.5" 4-level grayscale on the chip's built-in waveform (Uc8179RefreshMode::Gray4), needs epdsi 0.10.6 or later, verified on XIAO ESP32-C3
cargo run --release --example uc8179_gdey075t7_macpaint         # 7.5" MacPaint "hello" animation with windowed partial updates, 5 points per update (73 updates, about 850 ms each), needs epdsi 0.10.6 or later, verified on XIAO ESP32-C3
cargo run --release --example jd79676_gdey0213f52_epd           # 2.13" quad-colour, JD79676A (F52 sticker, not F51); logs which panel it is (R70H); phase 2 uses `Jd7966xRefreshMode::Fast`, needs epdsi 0.8.1 or later
cargo run --release --example ist7163_gdem037f51_epd          # 3.7" quad-colour, IST7163 (needs epdsi 0.7.1, verified on XIAO ESP32-C3)
cargo run --release --example jd79660_gdem0154f51h_epd        # 1.54" quad-colour
cargo run --release --example ssd2681_gdem0154f61h_epd        # 1.54" quad-colour, SSD2681 (F61H sticker, not F51H); verified on this board on 17 Oct 2026: Full 20588 ms, Fast (`Ssd2681RefreshMode::Fast`) 12338 ms, clean colours; needs epdsi 0.9.2
cargo run --release --example ssd1681_gdem0154z90_epd         # 1.54" tri-colour (~90 s, do not interrupt)
cargo run --release --example ssd1681_gdem0154z90_tri_epd     # 1.54" tri-colour, PageBufferPair API
cargo run --release --example uc8253_gdey037t03_epd           # 3.7" mono, full + partial-window refresh
cargo run --release --example uc8151d_gdew0215t12_epd         # 2.15" mono 112x208, UC8151D (needs epdsi 0.9.1; 4 screens, about 20 s: full, whole-frame partial, windowed partial x2; verified on XIAO ESP32-C3)
cargo run --release --example uc8175_gdew0102i4fc_epd         # 1.02" mono 80x128, UC8175 (needs the unreleased epdsi patch; wired by hand to a DESPI-C102, same D pins; 2 full refreshes, about 15 s; verified on XIAO ESP32-C3)
cargo run --release --example uc8253_se0352n14_epd            # 3.52" tri-colour (~17 s/refresh, rated ~daily)
cargo run --release --example uc8253_se0352n14_tri_epd        # 3.52" tri-colour, PageBufferPair API
```

See **[BRINGUP.md](BRINGUP.md)** for reference timings, diagnostics, and the hardware
findings behind these examples.

### If a panel misbehaves

**Power-cycle the board and let the run finish uninterrupted before drawing any
conclusions.** E-paper retains whatever was last written, and a run cut short mid-write
leaves the panel in a state that makes the *next* run look broken — shifted content,
refreshes that return instantly, or refreshes that appear to hang. Several apparent
driver bugs during bring-up here turned out to be exactly that. The bring-up
diagnostics live on the `diagnostics` branch, not on `main`. They establish a clean baseline:
`epd_diag_213` proves the data path and geometry, `epd_diag_partial` times full against
partial refresh.

Reference timings for the 4.26" and 2.13" mono panels: full refresh ≈3.9 s, partial
refresh ≈1.0 s, and moving a 4,000-byte frame over SPI at 4 MHz ≈8 ms.

The XIAO ESP32-C3 has **no user-controllable onboard LED** (unlike the C6's GPIO15), so
`src/main.rs` prints a counter over USB serial and toggles D6 / GPIO6, where an external
LED can be wired. D6 is clear of every pin the ePaper board uses.

## Licence

MIT OR Apache-2.0.
