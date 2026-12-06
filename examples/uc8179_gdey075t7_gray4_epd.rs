//! # GDEY075T7 7.5" 4-Level Grayscale (Gray4) E-Paper Example (`epdsi`)
//!
//! Companion to `uc8179_gdey075t7_epd` (1-bit monochrome): same board, panel and wiring, but it
//! drives the panel's **4-level grayscale** mode, White/Light/Dark/Black, through
//! `Uc8179RefreshMode::Gray4`. The unit is a SeekInk `HINK-T075A04-A0` module used through the
//! `GDEY075T7` alias.
//!
//! **Not yet bench verified.** Good Display's `A32-GDEY075T7-FP4G-20241217` demo ships
//! `EPD_Init_4G()` and `EPD_WhiteScreen_ALL_4G()`. The init is the fast init with a forced temperature
//! of `0x5F`, which the demo's comment says selects 4 Gray. There is no LUT upload. The two planes
//! carry the 2-bit pixel code: epdsi's `BlackWhite` plane goes to the chip's old plane and
//! `RedYellow` to the new plane, both with `Gray4Polarity::ADAFRUIT_SSD1677` (white is `1`).
//!
//! ## What to look for
//!
//! - Screen 1: four swatches. Left to right they should read Black, Dark, Light, White, with the
//!   two middle ones clearly different from each other.
//! - Screen 2: concentric rounded rectangles in Light, Dark, Black and White.
//! - If the Dark and Light swatches look swapped, that is a plane-mapping finding, not a bug in
//!   the example.
//!
//! ## Hardware
//!
//! - **Board:** Seeed Studio XIAO ESP32-C3
//! - **Carrier:** [ePaper Driver Board for XIAO](https://www.seeedstudio.com/ePaper-breakout-Board-for-XIAO-V2-p-6374.html) (24-pin FPC). Its dual-contact ZIF takes either flex face.
//! - **Display:** SeekInk HINK-T075A04-A0 7.5" Monochrome (800x480), used through the `GDEY075T7` alias
//!
//! ## Wiring
//!
//! Fixed by the driver board; nothing to wire by hand.
//!
//! | Signal | XIAO pin | ESP32-C3 GPIO |
//! |--------|----------|---------------|
//! | RST    | D0       | GPIO2         |
//! | CS     | D1       | GPIO3         |
//! | BUSY   | D2       | GPIO4         |
//! | DC     | D3       | GPIO5         |
//! | SCK    | D8       | GPIO8         |
//! | MOSI   | D10      | GPIO10        |
//!
//! ```bash
//! cargo run --release --example uc8179_gdey075t7_gray4_epd
//! ```

#![no_std]
#![no_main]

use embedded_graphics::geometry::{Point, Size};
use embedded_graphics::mono_font::ascii::FONT_10X20;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyle, Rectangle, RoundedRectangle};
use embedded_graphics::text::Text;
use embedded_hal::delay::DelayNs;
use embedded_hal_bus::spi::ExclusiveDevice;
use epdsi::prelude::*;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::main;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::spi::Mode;
use esp_hal::time::Rate;

esp_bootloader_esp_idf::esp_app_desc!();

/// Frame buffer size per bit-plane: 100 bytes per row x 480 rows = 48,000 bytes.
const FRAME_BYTES: usize = GDEY075T7::WIDTH.div_ceil(8) as usize * GDEY075T7::HEIGHT as usize;

const VIEW_W: u32 = GDEY075T7::WIDTH;
const VIEW_H: u32 = GDEY075T7::HEIGHT;

/// Both planes have white as `1`, the same as the SSD1683 Gray4 examples.
const POLARITY: Gray4Polarity = Gray4Polarity::ADAFRUIT_SSD1677;

/// Screen 1: a title block and four swatches, one per gray level.
fn draw_banner(page: &mut GrayBufferPair) {
    let title = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);
    let dark = MonoTextStyle::new(&FONT_10X20, Gray4Color::Dark);
    let light = MonoTextStyle::new(&FONT_10X20, Gray4Color::Light);
    let on_dark = MonoTextStyle::new(&FONT_10X20, Gray4Color::White);
    let on_light = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);

    Text::new("UC8179 Gray4", Point::new(24, 40), title)
        .draw(page)
        .unwrap();
    Text::new("GDEY075T7 800x480", Point::new(24, 72), dark)
        .draw(page)
        .unwrap();
    Text::new("epdsi Gray4 demo", Point::new(24, 104), light)
        .draw(page)
        .unwrap();

    const BAR_Y: i32 = 140;
    const BAR_H: u32 = 300;
    const BAR_W: u32 = VIEW_W / 4;

    let bands = [
        (0u32, Gray4Color::Black, "Black", on_dark),
        (1u32, Gray4Color::Dark, "Dark", on_dark),
        (2u32, Gray4Color::Light, "Light", on_light),
        (3u32, Gray4Color::White, "White", on_light),
    ];
    for (index, fill, label, label_style) in bands {
        let x = (index * BAR_W) as i32;
        Rectangle::new(Point::new(x, BAR_Y), Size::new(BAR_W, BAR_H))
            .into_styled(PrimitiveStyle::with_fill(fill))
            .draw(page)
            .unwrap();
        Text::new(label, Point::new(x + 16, BAR_Y + 150), label_style)
            .draw(page)
            .unwrap();
    }
    // Outline the White swatch so it reads against the white background.
    Rectangle::new(Point::new(3 * BAR_W as i32, BAR_Y), Size::new(BAR_W, BAR_H))
        .into_styled(PrimitiveStyle::with_stroke(Gray4Color::Black, 2))
        .draw(page)
        .unwrap();
}

/// Screen 2: concentric rounded rectangles through all four levels.
fn draw_geometric(page: &mut GrayBufferPair) {
    let stroke = PrimitiveStyle::with_stroke(Gray4Color::Black, 2);
    Rectangle::new(Point::new(0, 0), Size::new(VIEW_W, VIEW_H))
        .into_styled(stroke)
        .draw(page)
        .unwrap();

    let rings: [(u32, u32, Gray4Color); 4] = [
        (24, 32, Gray4Color::Light),
        (72, 24, Gray4Color::Dark),
        (120, 24, Gray4Color::Black),
        (168, 16, Gray4Color::White),
    ];
    for (pad, radius, fill) in rings {
        let rect = Rectangle::new(
            Point::new(pad as i32, pad as i32),
            Size::new(VIEW_W - 2 * pad, VIEW_H - 2 * pad),
        );
        RoundedRectangle::with_equal_corners(rect, Size::new(radius, radius))
            .into_styled(PrimitiveStyle::with_fill(fill))
            .draw(page)
            .unwrap();
    }

    let label = "4-Level Gray";
    let style = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);
    let width = label.len() as i32 * 10;
    Text::new(
        label,
        Point::new((VIEW_W as i32 - width) / 2, VIEW_H as i32 / 2),
        style,
    )
    .draw(page)
    .unwrap();
}

/// Writes the two planes, A (`BlackWhite`) then B (`RedYellow`).
fn write_planes<BUS, C, P>(epd: &mut EpdDriver<BUS, C, P>, plane_a: &[u8], plane_b: &[u8])
where
    C: EpdController<BUS>,
    C::Error: core::fmt::Debug,
    P: EpdPanel,
{
    epd.set_window(0, 0, GDEY075T7::WIDTH - 1, GDEY075T7::HEIGHT - 1)
        .unwrap();
    epd.write_frame(ColorChannel::BlackWhite, plane_a).unwrap();
    epd.write_frame(ColorChannel::RedYellow, plane_b).unwrap();
}

/// Two bit-plane buffers, held as statics rather than on the stack.
static mut PLANE_A: [u8; FRAME_BYTES] = [0u8; FRAME_BYTES];
static mut PLANE_B: [u8; FRAME_BYTES] = [0u8; FRAME_BYTES];

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut delay = Delay::new();
    delay.delay_ms(100);

    esp_println::println!(
        "Starting GDEY075T7 7.5\" 4-Level Grayscale (Gray4) EPD example (epdsi UC8179)"
    );

    // Pin assignments are fixed by the ePaper Driver Board for XIAO.
    let cs = Output::new(peripherals.GPIO3, Level::High, OutputConfig::default());
    let dc = Output::new(peripherals.GPIO5, Level::Low, OutputConfig::default());
    let rst = Output::new(peripherals.GPIO2, Level::High, OutputConfig::default());

    // UC8179 BUSY is active-LOW. Pull it up so a missing or unpowered panel reads "idle" rather
    // than "busy forever", which would otherwise present as a hang rather than a blank screen.
    let busy = Input::new(
        peripherals.GPIO4,
        InputConfig::default().with_pull(Pull::Up),
    );

    let spi = Spi::new(
        peripherals.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_mhz(4))
            .with_mode(Mode::_0),
    )
    .expect("SPI2 config")
    .with_sck(peripherals.GPIO8)
    .with_mosi(peripherals.GPIO10);

    let spi_device = ExclusiveDevice::new_no_delay(spi, cs).expect("SpiDevice");
    let epd_bus = SpiBusWrapper::new(spi_device, dc, rst, busy);
    // Gray4 is the chip's built-in waveform, so there is no LUT bundle to pass.
    let controller = Uc8179Controller::new(GDEY075T7::WIDTH, GDEY075T7::HEIGHT)
        .with_refresh_mode(Uc8179RefreshMode::Gray4);
    let mut epd = EpdBuilder::<_, GDEY075T7>::new(controller).build(epd_bus);

    esp_println::println!("Initializing UC8179 epdsi EPD driver (Gray4)...");
    epd.init(&mut delay).unwrap();

    // SAFETY: single-threaded example, and these are the only references taken to the planes.
    let plane_a_buf: &'static mut [u8; FRAME_BYTES] =
        unsafe { &mut *core::ptr::addr_of_mut!(PLANE_A) };
    let plane_b_buf: &'static mut [u8; FRAME_BYTES] =
        unsafe { &mut *core::ptr::addr_of_mut!(PLANE_B) };

    esp_println::println!("--- Screen 1: Banner & 4-Level Swatch ---");
    {
        let mut page = GrayBufferPair::new(
            &mut plane_a_buf[..],
            &mut plane_b_buf[..],
            GDEY075T7::WIDTH,
            GDEY075T7::HEIGHT,
            0,
            POLARITY,
        );
        page.clear();
        draw_banner(&mut page);

        esp_println::println!("Gray4 refresh (expect about 4 s)...");
        write_planes(
            &mut epd,
            page.plane_a().as_slice(),
            page.plane_b().as_slice(),
        );
        epd.refresh(&mut delay).unwrap();
    }

    delay.delay_ms(8000);

    esp_println::println!("--- Screen 2: Concentric Geometric Grayscale Test Pattern ---");
    {
        let mut page = GrayBufferPair::new(
            &mut plane_a_buf[..],
            &mut plane_b_buf[..],
            GDEY075T7::WIDTH,
            GDEY075T7::HEIGHT,
            0,
            POLARITY,
        );
        page.clear();
        draw_geometric(&mut page);

        esp_println::println!("Gray4 refresh (expect about 4 s)...");
        write_planes(
            &mut epd,
            page.plane_a().as_slice(),
            page.plane_b().as_slice(),
        );
        epd.refresh(&mut delay).unwrap();
    }

    // Deep sleep. init() must be called again before any further frame.
    epd.sleep(&mut delay).unwrap();
    esp_println::println!("Display complete, controller asleep.");

    esp_println::println!("Display complete, controller asleep.");

    loop {
        delay.delay_ms(1_000);
    }
}
