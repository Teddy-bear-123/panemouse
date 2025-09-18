mod config;
mod display;
mod input;

use config::Config;
use display::MouseDisplay; 
use input::{InputHandler, NavigationAction};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load()?;

    let mut display = MouseDisplay::new(&config)?;
    let mut input_handler = InputHandler::new(&config)?;

    let running = Arc::new(AtomicBool::new(false));
    let running_clone = running.clone();

    // Handle Ctrl+C gracefully
    ctrlc::set_handler(move || {
        println!("\nShutting down PaneMouse...");
        running_clone.store(false, Ordering::SeqCst);
    })?;

    println!("PaneMouse started!");
    println!("Controls:");
    println!("  CapsLock (tap) or Alt+M: Activate navigation");
    println!("  h/j/k/l or Arrow keys: Navigate sectors");
    println!("  a/Space: Left click");
    println!("  s: Middle click"); 
    println!("  d: Right click");
    println!("  Backspace: Go back one level");
    println!("  Escape: Exit navigation");
    println!("  Alt+Q: Quit program");
    println!();

    loop {
        // Check for program exit
        if input_handler.check_end_key()? {
            println!("Exiting PaneMouse...");
            break;
        }

        // Check for navigation activation
        if input_handler.check_activation_key()? {
            println!("Navigation activated!");
            running.store(true, Ordering::SeqCst);
            display.start_navigation()?;

            // Navigation loop
            while running.load(Ordering::SeqCst) {
                if let Some(action) = input_handler.get_navigation_input()? {
                    match action {
                        NavigationAction::Move(direction) => {
                            display.navigate(direction)?;
                        }
                        NavigationAction::Click(button) => {
                            println!("Clicking {:?}", button);
                            display.click(button)?;
                            running.store(false, Ordering::SeqCst);
                        }
                        NavigationAction::Back => {
                            display.go_back()?;
                        }
                        NavigationAction::Exit => {
                            println!("Navigation exited");
                            running.store(false, Ordering::SeqCst);
                        }
                    }
                }
                
                // Small sleep to prevent excessive CPU usage
                thread::sleep(Duration::from_millis(16)); // ~60 FPS
            }

            display.end_navigation()?;
            println!("Navigation ended");
        }

        // Main loop sleep - longer since we're just waiting for activation
        thread::sleep(Duration::from_millis(50));
    }

    Ok(())
}
