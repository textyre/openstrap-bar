use crate::resize::HEIGHT;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{error::Error, io};
use tauri::WebviewWindow;
use x11rb::{
    connection::Connection,
    protocol::{
        randr::{ConnectionExt as RandrConnectionExt, NotifyMask},
        xproto::{Atom, AtomEnum, ConnectionExt as XprotoConnectionExt, PropMode, Window},
        Event,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as WrapperConnectionExt,
};

use super::log_x11;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct X11Dock {
    connection: RustConnection,
    root: Window,
    window: Window,
    atoms: Atoms,
}

impl X11Dock {
    pub fn connect(window: &WebviewWindow) -> Result<Self> {
        let window = native_window_id(window)?;
        let (connection, screen_number) = x11rb::connect(None)?;
        let root = connection.setup().roots[screen_number].root;
        let atoms = Atoms::new(&connection)?;

        log_x11(format!(
            "initializing: window={window}, root={root}, screen={screen_number}"
        ));

        Ok(Self {
            connection,
            root,
            window,
            atoms,
        })
    }

    pub fn screen_size(&self) -> Result<(u16, u16)> {
        let geometry = self.connection.get_geometry(self.root)?.reply()?;
        Ok((geometry.width, geometry.height))
    }

    pub fn apply_properties(&self, reason: &str) -> Result<()> {
        let (screen_width, screen_height) = self.screen_size()?;
        let screen_width_u32 = u32::from(screen_width);

        log_x11(format!(
            "X11 properties requested: reason={reason}, root={screen_width}x{screen_height}"
        ));

        self.connection.change_property32(
            PropMode::REPLACE,
            self.window,
            self.atoms.window_type,
            AtomEnum::ATOM,
            &[self.atoms.window_type_dock],
        )?;
        self.connection.change_property32(
            PropMode::REPLACE,
            self.window,
            self.atoms.window_state,
            AtomEnum::ATOM,
            &[
                self.atoms.window_state_above,
                self.atoms.window_state_sticky,
            ],
        )?;
        self.connection.change_property32(
            PropMode::REPLACE,
            self.window,
            self.atoms.strut,
            AtomEnum::CARDINAL,
            &[0, 0, HEIGHT, 0],
        )?;
        self.connection.change_property32(
            PropMode::REPLACE,
            self.window,
            self.atoms.strut_partial,
            AtomEnum::CARDINAL,
            &strut_partial(screen_width_u32),
        )?;
        self.connection.change_property32(
            PropMode::REPLACE,
            self.window,
            self.atoms.desktop,
            AtomEnum::CARDINAL,
            &[u32::MAX],
        )?;
        self.connection.flush()?;

        log_x11(format!(
            "X11 properties updated: reason={reason}, top-strut=0..{}",
            screen_width_u32.saturating_sub(1),
        ));

        Ok(())
    }

    pub fn subscribe_to_screen_changes(&self) -> Result<()> {
        self.connection
            .randr_select_input(self.root, NotifyMask::SCREEN_CHANGE)?;
        self.connection.flush()?;
        log_x11("subscribed to XRandR SCREEN_CHANGE events");
        Ok(())
    }

    pub fn wait_for_screen_change(&self) -> Result<()> {
        loop {
            match self.connection.wait_for_event()? {
                Event::RandrScreenChangeNotify(event) => {
                    log_x11(format!(
                        "XRandR screen change: event={}x{}, timestamps={}/{}",
                        event.width, event.height, event.timestamp, event.config_timestamp,
                    ));
                    return Ok(());
                }
                event => log_x11(format!("unexpected X11 event: {event:?}")),
            }
        }
    }
}

struct Atoms {
    window_type: Atom,
    window_type_dock: Atom,
    window_state: Atom,
    window_state_above: Atom,
    window_state_sticky: Atom,
    strut: Atom,
    strut_partial: Atom,
    desktop: Atom,
}

impl Atoms {
    fn new(connection: &RustConnection) -> Result<Self> {
        Ok(Self {
            window_type: intern(connection, b"_NET_WM_WINDOW_TYPE")?,
            window_type_dock: intern(connection, b"_NET_WM_WINDOW_TYPE_DOCK")?,
            window_state: intern(connection, b"_NET_WM_STATE")?,
            window_state_above: intern(connection, b"_NET_WM_STATE_ABOVE")?,
            window_state_sticky: intern(connection, b"_NET_WM_STATE_STICKY")?,
            strut: intern(connection, b"_NET_WM_STRUT")?,
            strut_partial: intern(connection, b"_NET_WM_STRUT_PARTIAL")?,
            desktop: intern(connection, b"_NET_WM_DESKTOP")?,
        })
    }
}

fn intern(connection: &RustConnection, name: &[u8]) -> Result<Atom> {
    Ok(connection.intern_atom(false, name)?.reply()?.atom)
}

pub(super) fn native_window_id(window: &WebviewWindow) -> Result<Window> {
    match window.window_handle()?.as_raw() {
        RawWindowHandle::Xlib(handle) => Ok(handle.window as Window),
        RawWindowHandle::Xcb(handle) => Ok(handle.window.get()),
        _ => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "OpenStrap Bar requires an X11 window",
        )
        .into()),
    }
}

fn strut_partial(screen_width: u32) -> [u32; 12] {
    [
        0,
        0,
        HEIGHT,
        0,
        0,
        0,
        0,
        0,
        0,
        screen_width.saturating_sub(1),
        0,
        0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_strut_spans_the_complete_screen_width() {
        assert_eq!(
            strut_partial(1644),
            [0, 0, 46, 0, 0, 0, 0, 0, 0, 1643, 0, 0]
        );
    }
}
