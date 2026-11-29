use crate::window_shape::WindowShapeRectangle;
use std::{error::Error, io, sync::Mutex};
use tauri::WebviewWindow;
use x11rb::{
    connection::Connection,
    protocol::{
        shape::{ConnectionExt as ShapeConnectionExt, SK, SO},
        xproto::{ClipOrdering, ConnectionExt as XprotoConnectionExt, Rectangle, Window},
    },
    rust_connection::RustConnection,
};

use super::{log_x11, x11_dock::native_window_id};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) struct WindowShape {
    connection: RustConnection,
    last_application: Mutex<Option<ShapeApplication>>,
    root: Window,
    window: Window,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ShapeApplication {
    parent: Window,
    rectangles: Vec<WindowShapeRectangle>,
}

impl WindowShape {
    pub(crate) fn connect(window: &WebviewWindow) -> Result<Self> {
        let window = native_window_id(window)?;
        let (connection, screen_number) = x11rb::connect(None)?;
        let root = connection.setup().roots[screen_number].root;
        let version = connection.shape_query_version()?.reply()?;

        log_x11(format!(
            "X11 SHAPE available: version={}.{}",
            version.major_version, version.minor_version,
        ));

        Ok(Self {
            connection,
            last_application: Mutex::new(None),
            root,
            window,
        })
    }

    pub(crate) fn apply(&self, rectangles: &[WindowShapeRectangle]) -> Result<()> {
        let parent = self.connection.query_tree(self.window)?.reply()?.parent;
        let mut last_application = self
            .last_application
            .lock()
            .map_err(|_| io::Error::other("window shape state is poisoned"))?;
        if !shape_changed(last_application.as_ref(), parent, rectangles) {
            return Ok(());
        }

        let x11_rectangles = to_x11_rectangles(rectangles)?;
        let targets = shape_targets(self.root, self.window, parent);

        for target in &targets {
            self.connection
                .shape_rectangles(
                    SO::SET,
                    SK::BOUNDING,
                    ClipOrdering::UNSORTED,
                    *target,
                    0,
                    0,
                    &x11_rectangles,
                )?
                .check()?;
        }
        self.connection.flush()?;
        *last_application = Some(ShapeApplication {
            parent,
            rectangles: rectangles.to_vec(),
        });

        log_x11(format!(
            "X11 window shape updated: rectangles={}, targets={}",
            x11_rectangles.len(),
            targets.len(),
        ));
        Ok(())
    }
}

fn shape_changed(
    previous: Option<&ShapeApplication>,
    parent: Window,
    rectangles: &[WindowShapeRectangle],
) -> bool {
    previous.is_none_or(|previous| previous.parent != parent || previous.rectangles != rectangles)
}

fn shape_targets(root: Window, client: Window, parent: Window) -> Vec<Window> {
    let mut targets = vec![client];
    if parent != root && parent != client {
        targets.push(parent);
    }
    targets
}

fn to_x11_rectangles(rectangles: &[WindowShapeRectangle]) -> Result<Vec<Rectangle>> {
    rectangles
        .iter()
        .filter(|rectangle| rectangle.width > 0 && rectangle.height > 0)
        .map(|rectangle| {
            Ok(Rectangle {
                x: i16::try_from(rectangle.x).map_err(invalid_rectangle)?,
                y: i16::try_from(rectangle.y).map_err(invalid_rectangle)?,
                width: u16::try_from(rectangle.width).map_err(invalid_rectangle)?,
                height: u16::try_from(rectangle.height).map_err(invalid_rectangle)?,
            })
        })
        .collect()
}

fn invalid_rectangle(error: impl Error + Send + Sync + 'static) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_visible_islands_to_x11_rectangles() {
        let rectangles = to_x11_rectangles(&[
            WindowShapeRectangle {
                x: 8,
                y: 6,
                width: 254,
                height: 40,
            },
            WindowShapeRectangle {
                x: 0,
                y: 0,
                width: 0,
                height: 40,
            },
        ])
        .unwrap();

        assert_eq!(rectangles.len(), 1);
        assert_eq!(rectangles[0].x, 8);
        assert_eq!(rectangles[0].y, 6);
        assert_eq!(rectangles[0].width, 254);
        assert_eq!(rectangles[0].height, 40);
    }

    #[test]
    fn targets_the_client_and_its_window_manager_frame() {
        assert_eq!(
            shape_targets(0x324, 0x1000003, 0xc0031c),
            vec![0x1000003, 0xc0031c]
        );
    }

    #[test]
    fn skips_only_an_identical_shape_on_the_same_window_manager_frame() {
        let rectangles = vec![WindowShapeRectangle {
            x: 8,
            y: 6,
            width: 254,
            height: 40,
        }];
        let previous = ShapeApplication {
            parent: 0xc0031c,
            rectangles: rectangles.clone(),
        };

        assert!(!shape_changed(Some(&previous), 0xc0031c, &rectangles));
        assert!(shape_changed(Some(&previous), 0xc0031d, &rectangles));

        let mut resized = rectangles;
        resized[0].width += 32;
        assert!(shape_changed(Some(&previous), 0xc0031c, &resized));
    }
}
