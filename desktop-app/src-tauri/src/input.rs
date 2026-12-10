use crate::protocol::InputEvent;
use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

pub struct InputController {
    enigo: Enigo,
    screen_w: i32,
    screen_h: i32,
}

impl InputController {
    pub fn new(screen_w: i32, screen_h: i32) -> Self {
        let enigo = Enigo::new(&Settings::default()).expect("Error iniciando Enigo");
        Self { enigo, screen_w, screen_h }
    }

    pub fn handle_event(&mut self, event: InputEvent) {
        match event {
            InputEvent::MouseMove { x, y } => {
                let abs_x = (x * self.screen_w as f64) as i32;
                let abs_y = (y * self.screen_h as f64) as i32;
                let _ = self.enigo.move_mouse(abs_x, abs_y, Coordinate::Abs);
            }
            InputEvent::MouseDown { button } => {
                let btn = parse_btn(&button);
                let _ = self.enigo.button(btn, Direction::Press);
            }
            InputEvent::MouseUp { button } => {
                let btn = parse_btn(&button);
                let _ = self.enigo.button(btn, Direction::Release);
            }
            InputEvent::KeyPress { key } => {
                if key.len() == 1 {
                    let _ = self.enigo.text(&key);
                } else if key == "Enter" {
                    let _ = self.enigo.key(Key::Return, Direction::Click);
                } else if key == "Backspace" {
                    let _ = self.enigo.key(Key::Backspace, Direction::Click);
                }
            }
        }
    }
}

fn parse_btn(b: &str) -> Button {
    match b {
        "right" => Button::Right,
        "middle" => Button::Middle,
        _ => Button::Left,
    }
}
