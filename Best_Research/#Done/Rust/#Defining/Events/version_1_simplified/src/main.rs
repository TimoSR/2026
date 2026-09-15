use std::{thread, time::Duration};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

fn key_down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

fn main() {
    const VK_ESCAPE: i32 = 0x1B;

    let mut keys: [(i32, bool, Box<dyn Fn()>); 4] = [
        (0x57, false, Box::new(|| println!("W pressed"))),
        (0x41, false, Box::new(|| println!("A pressed"))),
        (0x53, false, Box::new(|| println!("S pressed"))),
        (0x44, false, Box::new(|| println!("D pressed"))),
    ];

    println!("Listening...\nPress ESC to exit.");

    loop {
        for (vk, was_down, on_press) in &mut keys {
            let is_down = key_down(*vk);

            if is_down && !*was_down {
                on_press();
            }

            *was_down = is_down;
        }

        if key_down(VK_ESCAPE) {
            break;
        }

        thread::sleep(Duration::from_millis(1));
    }
}