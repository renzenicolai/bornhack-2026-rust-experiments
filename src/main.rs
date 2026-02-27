#![no_std]
#![no_main]

use embedded_hal::digital::InputPin;
use embedded_hal::digital::OutputPin;
use embedded_hal::digital::PinState;
use nrf52840_hal as hal;
use nrf52840_hal::gpio::Level;
use rtt_target::{rprintln, rtt_init_print};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        cortex_m::asm::bkpt();
    }
}

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();
    let p = hal::pac::Peripherals::take().unwrap();
    let port0 = hal::gpio::p0::Parts::new(p.P0);
    let port1 = hal::gpio::p1::Parts::new(p.P1);

    let mut led_red = port1.p1_07.into_push_pull_output(Level::High);
    let mut led_green = port1.p1_15.into_push_pull_output(Level::High);
    let mut led_blue = port0.p0_02.into_push_pull_output(Level::High);

    let mut btn_cancel = port0.p0_06.into_pullup_input();
    let mut btn_execute = port0.p0_26.into_pullup_input();
    let mut btn_joy_up = port1.p1_04.into_pullup_input();
    let mut btn_joy_down = port1.p1_03.into_pullup_input();
    let mut btn_joy_left = port1.p1_05.into_pullup_input();
    let mut btn_joy_right = port1.p1_01.into_pullup_input();
    let mut btn_joy_press = port1.p1_02.into_pullup_input();

    rprintln!("Hello!");

    loop {
        if btn_execute.is_low().unwrap() {
            led_blue.set_low().unwrap();
            rprintln!("Execute!");
        } else {
            led_blue.set_high().unwrap();
        }
        if btn_cancel.is_low().unwrap() {
            led_red.set_low().unwrap();
            rprintln!("Cancel!");
        } else {
            led_red.set_high().unwrap();
        }

        led_green.set_state(!PinState::from(btn_joy_press.is_low().unwrap()));
    }
}
