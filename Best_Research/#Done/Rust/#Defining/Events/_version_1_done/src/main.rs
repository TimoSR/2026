use std::{thread, time::Duration};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

const VK_ESCAPE: i32 = 0x1B;
const VK_W: i32 = 0x57;
const VK_A: i32 = 0x41;
const VK_S: i32 = 0x53;
const VK_D: i32 = 0x44;

fn key_down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

struct Button {
    vk: i32,
    was_down: bool,
    on_press: Box<dyn FnMut()>,
}

impl Button {
    fn new<F>(vk: i32, on_press: F) -> Self
    where
        F: FnMut() + 'static,
    {
        return Self {
            vk,
            was_down: false,
            on_press: Box::new(on_press),
        }
    }

    fn update(&mut self) {
        let is_down = key_down(self.vk);

        // Rising edge: up -> down
        if is_down && !self.was_down {
            (self.on_press)();
        }

        return self.was_down = is_down;
    }
}

fn listen_for_input() {
    let mut buttons = [
        Button::new(VK_W, || println!("W pressed")),
        Button::new(VK_A, || println!("A pressed")),
        Button::new(VK_S, || println!("S pressed")),
        Button::new(VK_D, || println!("D pressed")),
    ];

    println!("Listening...\nPress ESC to exit.");

    loop {
        for button in &mut buttons {
            button.update();
        }

        if key_down(VK_ESCAPE) {
            break;
        }

        thread::sleep(Duration::from_millis(1));
    }
}

fn main() {
    listen_for_input();
}