use std::thread;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

struct Button {
    listeners: Vec<Box<dyn Fn()>>,
}

impl Button {
    fn new() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }

    fn subscribe<F>(&mut self, listener: F)
    where
        F: Fn() + 'static,
    {
        self.listeners.push(Box::new(listener));
    }

    fn click(&self) {
        for listener in &self.listeners {
            listener();
        }
    }
}

fn key_down(vk: i32) -> bool {
    unsafe {
        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
    }
}

fn main() {
    const VK_W: i32 = 0x57;
    const VK_A: i32 = 0x41;
    const VK_S: i32 = 0x53;
    const VK_D: i32 = 0x44;
    const VK_ESCAPE: i32 = 0x1B;

    let mut w = Button::new();
    let mut a = Button::new();
    let mut s = Button::new();
    let mut d = Button::new();

    w.subscribe(|| println!("W pressed"));
    a.subscribe(|| println!("A pressed"));
    s.subscribe(|| println!("S pressed"));
    d.subscribe(|| println!("D pressed"));

    println!("Listening...");
    println!("Press ESC to exit.");

    let mut old_w = false;
    let mut old_a = false;
    let mut old_s = false;
    let mut old_d = false;

    loop {
        let new_w = key_down(VK_W);
        let new_a = key_down(VK_A);
        let new_s = key_down(VK_S);
        let new_d = key_down(VK_D);

        // Detect key-down edge
        if new_w && !old_w {
            w.click();
        }

        if new_a && !old_a {
            a.click();
        }

        if new_s && !old_s {
            s.click();
        }

        if new_d && !old_d {
            d.click();
        }

        old_w = new_w;
        old_a = new_a;
        old_s = new_s;
        old_d = new_d;

        if key_down(VK_ESCAPE) {
            break;
        }

        thread::sleep(Duration::from_millis(1));
    }
}