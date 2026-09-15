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

type Subscriber = Box<dyn FnMut()>;

struct Button {
    vk: i32,
    was_down: bool,

    on_press: Vec<Subscriber>,
    on_release: Vec<Subscriber>,
    while_down: Vec<Subscriber>,
}

impl Button {
    fn new(vk: i32) -> Self {
        Self {
            vk,
            was_down: false,
            on_press: Vec::new(),
            on_release: Vec::new(),
            while_down: Vec::new(),
        }
    }

    fn on_press<F>(&mut self, callback: F)
    where
        F: FnMut() + 'static,
    {
        self.on_press.push(Box::new(callback));
    }

    fn on_release<F>(&mut self, callback: F)
    where
        F: FnMut() + 'static,
    {
        self.on_release.push(Box::new(callback));
    }

    fn while_down<F>(&mut self, callback: F)
    where
        F: FnMut() + 'static,
    {
        self.while_down.push(Box::new(callback));
    }

    fn update(&mut self) {
        let is_down = key_down(self.vk);

        // up -> down
        if is_down && !self.was_down {
            for subscriber in &mut self.on_press {
                subscriber();
            }
        }

        // down -> up
        if !is_down && self.was_down {
            for subscriber in &mut self.on_release {
                subscriber();
            }
        }

        // down -> down
        if is_down {
            for subscriber in &mut self.while_down {
                subscriber();
            }
        }

        self.was_down = is_down;
    }
}

fn listen_for_input() {
    let mut w = Button::new(VK_W);
    let mut a = Button::new(VK_A);
    let mut s = Button::new(VK_S);
    let mut d = Button::new(VK_D);

    // Multiple systems can subscribe to the same button.

    w.on_press(|| {
        println!("MovementSystem: W pressed");
    });

    w.on_press(|| {
        println!("AnimationSystem: start running forward");
    });

    w.while_down(|| {
        println!("MovementSystem: moving forward");
    });

    w.on_release(|| {
        println!("MovementSystem: W released");
    });

    w.on_release(|| {
        println!("AnimationSystem: stop running forward");
    });

    a.on_press(|| println!("A pressed"));
    s.on_press(|| println!("S pressed"));
    d.on_press(|| println!("D pressed"));

    let mut buttons = [w, a, s, d];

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