#![no_main]
#![no_std]

use stm32_can as _; // global logger + panicking-behavior + memory layout

#[cortex_m_rt::entry]
fn main() -> ! {
    defmt::println!("Hello, world!");

    stm32_can::exit()
}
