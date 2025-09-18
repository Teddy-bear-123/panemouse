use crate::config::Config;
use crate::display::{Direction, MouseButton};
use device_query::{DeviceQuery, DeviceState, Keycode};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum NavigationAction {
    Move(Direction),
    Click(MouseButton),
    Exit,
    Back, // New: go back one sector level
}

pub struct InputHandler {
    device_state: DeviceState,
    config: Config,
    last_keys: Vec<Keycode>,
    capslock_pressed_time: Option<Instant>,
    capslock_was_pressed: bool,
}

impl InputHandler {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(InputHandler {
            device_state: DeviceState::new(),
            config: config.clone(),
            last_keys: Vec::new(),
            capslock_pressed_time: None,
            capslock_was_pressed: false,
        })
    }

    /// Check if CapsLock is pressed (for activation)
    /// Returns true on CapsLock tap (press and release quickly)
    pub fn check_activation_key(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        let keys = self.device_state.get_keys();
        let capslock_pressed = keys.contains(&Keycode::CapsLock);
        
        // Handle CapsLock tap detection
        let activated = match (self.capslock_was_pressed, capslock_pressed) {
            (false, true) => {
                // CapsLock just pressed
                self.capslock_pressed_time = Some(Instant::now());
                self.capslock_was_pressed = true;
                false
            },
            (true, false) => {
                // CapsLock just released
                self.capslock_was_pressed = false;
                
                // Check if it was a quick tap (less than 300ms)
                if let Some(press_time) = self.capslock_pressed_time {
                    let tap_duration = press_time.elapsed();
                    tap_duration < Duration::from_millis(300)
                } else {
                    false
                }
            },
            _ => false, // CapsLock held down or not pressed
        };
        
        // Fallback: Alt+M for systems where CapsLock doesn't work well
        let alt_pressed = keys.contains(&Keycode::LAlt) || keys.contains(&Keycode::RAlt);
        let m_pressed = keys.contains(&Keycode::M);
        let alt_m_activated = alt_pressed && m_pressed && !self.was_key_pressed(&Keycode::M);
        
        self.last_keys = keys;
        Ok(activated || alt_m_activated)
    }

    /// Check for exit key combination (Alt+Q)
    pub fn check_end_key(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        let keys = self.device_state.get_keys();
        
        let alt_pressed = keys.contains(&Keycode::LAlt) || keys.contains(&Keycode::RAlt);
        let q_pressed = keys.contains(&Keycode::Q);
        
        // Fixed: was checking for Keycode::M instead of Keycode::Q
        let activated = alt_pressed && q_pressed && !self.was_key_pressed(&Keycode::Q);
        self.last_keys = keys;
        
        Ok(activated)
    }

    pub fn get_navigation_input(&mut self) -> Result<Option<NavigationAction>, Box<dyn std::error::Error>> {
        let keys = self.device_state.get_keys();
        
        // Check for newly pressed keys
        for key in &keys {
            if !self.last_keys.contains(key) {
                let action = match key {
                    // Navigation keys (vim-style)
                    Keycode::H => Some(NavigationAction::Move(Direction::Left)),
                    Keycode::J => Some(NavigationAction::Move(Direction::Down)), 
                    Keycode::K => Some(NavigationAction::Move(Direction::Up)),
                    Keycode::L => Some(NavigationAction::Move(Direction::Right)),
                    
                    // Click keys
                    Keycode::A => Some(NavigationAction::Click(MouseButton::Left)),
                    Keycode::S => Some(NavigationAction::Click(MouseButton::Middle)), // Changed from M to S
                    Keycode::D => Some(NavigationAction::Click(MouseButton::Right)), // Changed from F to D
                    
                    // Control keys
                    Keycode::Escape => Some(NavigationAction::Exit),
                    Keycode::Backspace => Some(NavigationAction::Back),
                    Keycode::Space => Some(NavigationAction::Click(MouseButton::Left)), // Space for left click
                    
                    // Arrow keys as alternative
                    Keycode::Left => Some(NavigationAction::Move(Direction::Left)),
                    Keycode::Down => Some(NavigationAction::Move(Direction::Down)),
                    Keycode::Up => Some(NavigationAction::Move(Direction::Up)),
                    Keycode::Right => Some(NavigationAction::Move(Direction::Right)),
                    
                    _ => None,
                };
                
                if action.is_some() {
                    self.last_keys = keys;
                    return Ok(action);
                }
            }
        }
        
        self.last_keys = keys;
        Ok(None)
    }

    /// Check if CapsLock is currently being held (for hold-based activation)
    pub fn is_capslock_held(&self) -> bool {
        let keys = self.device_state.get_keys();
        keys.contains(&Keycode::CapsLock)
    }

    fn was_key_pressed(&self, key: &Keycode) -> bool {
        self.last_keys.contains(key)
    }
}
