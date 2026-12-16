//! One ARM game running on a private Xvfb display inside Docker.
use anyhow::{Context, Result, ensure};
use std::{
    ffi::OsString,
    os::unix::{fs::PermissionsExt, net::UnixStream},
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant},
};
use tempfile::TempDir;
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{ConnectionExt, ImageFormat, KEY_PRESS_EVENT, KEY_RELEASE_EVENT},
        xtest::ConnectionExt as _,
    },
    rust_connection::{DefaultStream, RustConnection},
};

pub const WIDTH: u16 = 320;
pub const HEIGHT: u16 = 240;

fn command() -> Command {
    Command::new(concat!(env!("CARGO_MANIFEST_DIR"), "/simulator/guest"))
}

pub fn build() -> Result<()> {
    ensure!(
        command().arg("build").status()?.success(),
        "Docker build failed"
    );
    Ok(())
}

pub enum Update {
    Starting,
    Frame(Vec<u8>),
    Exited(ExitStatus),
}

pub struct Guest {
    child: Child,
    socket_dir: TempDir,
    started: Instant,
    display: Option<RustConnection>,
    held: Vec<u8>,
}

impl Guest {
    pub fn launch(args: &[OsString]) -> Result<Self> {
        // Xvfb sets its socket directory to 1777. Keep that directory inside
        // a private parent so only this user can reach the display.
        let socket_dir = tempfile::Builder::new()
            .prefix("bitburrow-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()?;
        let sockets = socket_dir.path().join("x11");
        std::fs::create_dir(&sockets)?;
        let child = command()
            .args(args)
            .env("BITBURROW_SOCKET_DIR", sockets)
            .stdin(Stdio::piped())
            .spawn()
            .context("starting ARM game")?;
        Ok(Self {
            child,
            socket_dir,
            started: Instant::now(),
            display: None,
            held: Vec::new(),
        })
    }

    pub fn update(&mut self, pressed: Vec<u8>) -> Result<Update> {
        if let Some(status) = self.child.try_wait()? {
            return Ok(Update::Exited(status));
        }
        match self.frame(pressed) {
            Ok(frame) => Ok(frame),
            Err(err) => {
                // Xvfb can disappear before Docker returns the game's exit status.
                // Allow Docker to finish, but never mask a live display failure.
                for _ in 0..50 {
                    if let Some(status) = self.child.try_wait()? {
                        return Ok(Update::Exited(status));
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(err)
            }
        }
    }

    // Xvfb uses a depth-24 display stored as BGRX. Convert the padding to opaque alpha.
    fn frame(&mut self, pressed: Vec<u8>) -> Result<Update> {
        if self.display.is_none() {
            let path = self.socket_dir.path().join("x11/X99");
            let stream = match UnixStream::connect(path) {
                Ok(stream) => stream,
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                    ) =>
                {
                    ensure!(
                        self.started.elapsed() < Duration::from_secs(15),
                        "Timed out waiting for the game display"
                    );
                    return Ok(Update::Starting);
                }
                Err(err) => return Err(err.into()),
            };
            let (stream, _) = DefaultStream::from_unix_stream(stream)?;
            self.display = Some(RustConnection::connect_to_stream(stream, 0)?);
        }
        let display = self.display.as_ref().unwrap();
        let root = display.setup().roots[0].root;
        for (event, keys, previous) in [
            (KEY_RELEASE_EVENT, &self.held, &pressed),
            (KEY_PRESS_EVENT, &pressed, &self.held),
        ] {
            for &key in keys {
                if !previous.contains(&key) {
                    display.xtest_fake_input(event, key, 0, root, 0, 0, 0)?;
                }
            }
        }
        self.held = pressed;
        let mut frame = display
            .get_image(ImageFormat::Z_PIXMAP, root, 0, 0, WIDTH, HEIGHT, u32::MAX)?
            .reply()?
            .data;
        ensure!(
            frame.len() == WIDTH as usize * HEIGHT as usize * 4,
            "Unexpected framebuffer size"
        );
        for alpha in frame.iter_mut().skip(3).step_by(4) {
            *alpha = 255;
        }
        Ok(Update::Frame(frame))
    }
}

impl Drop for Guest {
    fn drop(&mut self) {
        // EOF tells the container to exit even when the game ignores Escape.
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}
