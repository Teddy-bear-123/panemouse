use crate::config::Config;
use std::ffi::CString;
use std::ptr;
use x11::xlib::*;

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Left,
    Down,
    Up,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
}

pub struct MouseDisplay {
    display: *mut x11::xlib::_XDisplay,
    window: Window,
    screen_width: u32,
    screen_height: u32,
    current_sectors: Vec<Sector>,
    cursor_x: i32,
    cursor_y: i32,
    config: Config,
}

#[derive(Debug, Clone)]
struct Sector {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

impl MouseDisplay {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            let display = XOpenDisplay(ptr::null());
            if display.is_null() {
                return Err("Failed to open X display".into());
            }

            let screen = XDefaultScreen(display);
            let root = XRootWindow(display, screen);

            // Get screen dimensions
            let screen_width = XDisplayWidth(display, screen) as u32;
            let screen_height = XDisplayHeight(display, screen) as u32;

            // Create ARGB visual for transparency
            let visual_info = self::get_argb_visual(display, screen)?;
            let colormap = XCreateColormap(display, root, visual_info.visual, AllocNone);

            // Create overlay window with transparency support
            let mut attrs: XSetWindowAttributes = std::mem::zeroed();
            attrs.override_redirect = True;
            attrs.background_pixel = 0;
            attrs.border_pixel = 0;
            attrs.colormap = colormap;
            
            let window = XCreateWindow(
                display,
                root,
                0,
                0,
                screen_width,
                screen_height,
                0,
                visual_info.depth,
                InputOutput as u32,
                visual_info.visual,
                CWOverrideRedirect | CWBackPixel | CWBorderPixel | CWColormap,
                &mut attrs,
            );

            // Make window click-through and always on top
            self::setup_window_properties(display, window)?;

            // Make window transparent
            self::set_window_opacity(display, window, 0.3)?; // 30% opacity

            Ok(MouseDisplay {
                display,
                window,
                screen_width,
                screen_height,
                current_sectors: Vec::new(),
                cursor_x: (screen_width / 2) as i32,
                cursor_y: (screen_height / 2) as i32,
                config: config.clone(),
            })
        }
    }

    pub fn start_navigation(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            // Show the overlay window
            XMapWindow(self.display, self.window);
            XRaiseWindow(self.display, self.window);

            // Initialize with full screen as first sector
            self.current_sectors = vec![Sector {
                x: 0,
                y: 0,
                width: self.screen_width,
                height: self.screen_height,
            }];

            // Move cursor to center of screen
            self.cursor_x = (self.screen_width / 2) as i32;
            self.cursor_y = (self.screen_height / 2) as i32;
            self.move_cursor(self.cursor_x, self.cursor_y)?;

            self.draw_sectors()?;
            XFlush(self.display);
        }
        Ok(())
    }

    pub fn end_navigation(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            XUnmapWindow(self.display, self.window);
            XFlush(self.display);
        }
        Ok(())
    }

    pub fn navigate(&mut self, direction: Direction) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(current_sector) = self.current_sectors.last() {
            let new_sectors = self.subdivide_sector(current_sector);
            let selected_sector = match direction {
                Direction::Left => &new_sectors[0],  // Top-left (h)
                Direction::Down => &new_sectors[1],  // Top-right (j) 
                Direction::Up => &new_sectors[2],    // Bottom-left (k)
                Direction::Right => &new_sectors[3], // Bottom-right (l)
            };

            // Update cursor position to center of selected sector
            self.cursor_x = selected_sector.x + (selected_sector.width / 2) as i32;
            self.cursor_y = selected_sector.y + (selected_sector.height / 2) as i32;
            self.move_cursor(self.cursor_x, self.cursor_y)?;

            // Add the selected sector to the stack
            self.current_sectors.push(selected_sector.clone());

            self.draw_sectors()?;
        }
        Ok(())
    }

    pub fn click(&self, button: MouseButton) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            let button_num = match button {
                MouseButton::Left => 1,
                MouseButton::Middle => 2,
                MouseButton::Right => 3,
            };

            // Simulate mouse click at current position
            XTestFakeButtonEvent(self.display, button_num, True, 0);
            XFlush(self.display);
            std::thread::sleep(std::time::Duration::from_millis(10));
            XTestFakeButtonEvent(self.display, button_num, False, 0);
            XFlush(self.display);
        }
        Ok(())
    }

    pub fn go_back(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Remove the last sector if there's more than one (keep at least the root sector)
        if self.current_sectors.len() > 1 {
            self.current_sectors.pop();
            
            // Update cursor to center of current sector
            if let Some(current_sector) = self.current_sectors.last() {
                self.cursor_x = current_sector.x + (current_sector.width / 2) as i32;
                self.cursor_y = current_sector.y + (current_sector.height / 2) as i32;
                self.move_cursor(self.cursor_x, self.cursor_y)?;
            }
            
            self.draw_sectors()?;
        }
        Ok(())
    }

    fn subdivide_sector(&self, sector: &Sector) -> Vec<Sector> {
        let half_width = sector.width / 2;
        let half_height = sector.height / 2;

        vec![
            // Top-left (h)
            Sector {
                x: sector.x,
                y: sector.y,
                width: half_width,
                height: half_height,
            },
            // Top-right (j)
            Sector {
                x: sector.x + half_width as i32,
                y: sector.y,
                width: half_width,
                height: half_height,
            },
            // Bottom-left (k)
            Sector {
                x: sector.x,
                y: sector.y + half_height as i32,
                width: half_width,
                height: half_height,
            },
            // Bottom-right (l)
            Sector {
                x: sector.x + half_width as i32,
                y: sector.y + half_height as i32,
                width: half_width,
                height: half_height,
            },
        ]
    }

    fn draw_sectors(&self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.config.display.show_borders {
            return Ok(());
        }

        unsafe {
            // Clear window with transparent background
            XClearWindow(self.display, self.window);

            if let Some(current_sector) = self.current_sectors.last() {
                let sectors = self.subdivide_sector(current_sector);
                let gc = XCreateGC(self.display, self.window, 0, ptr::null_mut());

                // Parse border color 
                let color_value = u64::from_str_radix(
                    self.config.display.border_color.trim_start_matches('#'),
                    16,
                ).unwrap_or(0xFF0000);

                XSetForeground(self.display, gc, color_value);
                XSetLineAttributes(
                    self.display,
                    gc,
                    self.config.display.border_width,
                    LineSolid,
                    CapButt,
                    JoinMiter,
                );

                // Draw sector boundaries
                for sector in &sectors {
                    XDrawRectangle(
                        self.display,
                        self.window,
                        gc,
                        sector.x,
                        sector.y,
                        sector.width,
                        sector.height,
                    );
                }

                // Draw cursor position indicator
                let cursor_size = 10;
                XSetForeground(self.display, gc, 0x00FF00); // Green cursor
                XFillRectangle(
                    self.display,
                    self.window, 
                    gc,
                    self.cursor_x - cursor_size / 2,
                    self.cursor_y - cursor_size / 2,
                    cursor_size as u32,
                    cursor_size as u32,
                );

                XFreeGC(self.display, gc);
            }
            XFlush(self.display);
        }
        Ok(())
    }

    fn move_cursor(&self, x: i32, y: i32) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            let root = XRootWindow(self.display, XDefaultScreen(self.display));
            XWarpPointer(self.display, 0, root, 0, 0, 0, 0, x, y);
            XFlush(self.display);
        }
        Ok(())
    }
}

// Helper functions for transparency and window properties
unsafe fn get_argb_visual(display: *mut Display, screen: i32) -> Result<XVisualInfo, Box<dyn std::error::Error>> {
    let mut visual_info: XVisualInfo = std::mem::zeroed();
    let mut nitems = 0;
    
    let template = XVisualInfo {
        screen,
        depth: 32,
        class: TrueColor,
        red_mask: 0,
        green_mask: 0,
        blue_mask: 0,
        colormap_size: 0,
        bits_per_rgb: 0,
        visual: ptr::null_mut(),
        visualid: 0,
    };

    let visuals = XGetVisualInfo(
        display,
        (VisualScreenMask | VisualDepthMask | VisualClassMask) as i64,
        &template as *const _ as *mut _,
        &mut nitems,
    );

    if !visuals.is_null() && nitems > 0 {
        visual_info = *visuals;
        XFree(visuals as *mut _);
        Ok(visual_info)
    } else {
        Err("Failed to find ARGB visual".into())
    }
}

unsafe fn setup_window_properties(display: *mut Display, window: Window) -> Result<(), Box<dyn std::error::Error>> {
    // Make window always on top
    let wm_state = CString::new("_NET_WM_STATE")?;
    let wm_state_above = CString::new("_NET_WM_STATE_ABOVE")?;
    let wm_state_atom = XInternAtom(display, wm_state.as_ptr(), False);
    let wm_state_above_atom = XInternAtom(display, wm_state_above.as_ptr(), False);

    XChangeProperty(
        display,
        window,
        wm_state_atom,
        XA_ATOM,
        32,
        PropModeReplace,
        &wm_state_above_atom as *const _ as *const u8,
        1,
    );

    // Make window click-through (this is tricky and depends on window manager)
    let wm_window_type = CString::new("_NET_WM_WINDOW_TYPE")?;
    let wm_window_type_dock = CString::new("_NET_WM_WINDOW_TYPE_DOCK")?;
    let wm_window_type_atom = XInternAtom(display, wm_window_type.as_ptr(), False);
    let wm_window_type_dock_atom = XInternAtom(display, wm_window_type_dock.as_ptr(), False);

    XChangeProperty(
        display,
        window,
        wm_window_type_atom,
        XA_ATOM,
        32,
        PropModeReplace,
        &wm_window_type_dock_atom as *const _ as *const u8,
        1,
    );

    Ok(())
}

unsafe fn set_window_opacity(display: *mut Display, window: Window, opacity: f32) -> Result<(), Box<dyn std::error::Error>> {
    let net_wm_window_opacity = CString::new("_NET_WM_WINDOW_OPACITY")?;
    let opacity_atom = XInternAtom(display, net_wm_window_opacity.as_ptr(), False);
    
    let opacity_value = (opacity * 0xFFFFFFFFu32 as f32) as u32;
    
    XChangeProperty(
        display,
        window,
        opacity_atom,
        XA_CARDINAL,
        32,
        PropModeReplace,
        &opacity_value as *const _ as *const u8,
        1,
    );
    
    Ok(())
}

impl Drop for MouseDisplay {
    fn drop(&mut self) {
        unsafe {
            if !self.display.is_null() {
                XDestroyWindow(self.display, self.window);
                XCloseDisplay(self.display);
            }
        }
    }
}

// X11 Test extension functions
extern "C" {
    fn XTestFakeButtonEvent(
        display: *mut x11::xlib::_XDisplay,
        button: u32,
        is_press: i32,
        delay: u64,
    ) -> i32;
}
