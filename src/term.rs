//! Minimal ANSI terminal-command shim with the slice of the
//! crossterm API the screen renderer (`ui.rs`) uses.
//!
//! The CLI build links real crossterm; every other build (the
//! WASM page) links this shim instead, so the exact same screen
//! code renders into an ANSI byte buffer that the page parses
//! back into cells with the Framebuffer Engine. One renderer,
//! every frontend: a screen that exists in the terminal exists
//! on the page, byte for byte.

use std::io::{self, Write};

/// A command that can be queued onto a writer, mirroring
/// crossterm's `QueueableCommand`.
pub trait QueueableCommand {
    /// Queue `command`, writing its escape sequence.
    ///
    /// # Errors
    /// Returns the writer's error, if any.
    fn queue<T: Command>(&mut self, command: T) -> io::Result<&mut Self>;
}

impl<W: Write> QueueableCommand for W {
    fn queue<T: Command>(&mut self, command: T) -> io::Result<&mut Self> {
        command.write_ansi(self)?;
        Ok(self)
    }
}

/// One terminal command, mirroring crossterm's `Command`.
pub trait Command {
    /// Write this command's ANSI escape sequence.
    ///
    /// # Errors
    /// Returns the writer's error, if any.
    fn write_ansi<W: Write>(&self, writer: &mut W) -> io::Result<()>;
}

pub mod cursor {
    use super::{Command, Write, io};

    /// Move the cursor to column `x`, row `y` (0-based).
    #[derive(Clone, Copy, Debug)]
    pub struct MoveTo(pub u16, pub u16);

    impl Command for MoveTo {
        fn write_ansi<W: Write>(&self, writer: &mut W) -> io::Result<()> {
            write!(writer, "\x1b[{};{}H", self.1 + 1, self.0 + 1)
        }
    }
}

pub mod style {
    use super::{Command, Write, io};

    /// The colors the screen renderer uses, mirroring crossterm.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Color {
        Reset,
        Black,
        DarkGrey,
        Red,
        DarkRed,
        Green,
        DarkGreen,
        Yellow,
        DarkYellow,
        Blue,
        DarkBlue,
        Magenta,
        DarkMagenta,
        Cyan,
        DarkCyan,
        White,
        Grey,
        Rgb { r: u8, g: u8, b: u8 },
    }

    impl Color {
        /// SGR parameter(s) selecting this color as foreground.
        fn fg_params(self) -> String {
            match self {
                Self::Reset => "39".to_string(),
                Self::Black => "30".to_string(),
                Self::DarkRed => "31".to_string(),
                Self::DarkGreen => "32".to_string(),
                Self::DarkYellow => "33".to_string(),
                Self::DarkBlue => "34".to_string(),
                Self::DarkMagenta => "35".to_string(),
                Self::DarkCyan => "36".to_string(),
                Self::Grey => "37".to_string(),
                Self::DarkGrey => "90".to_string(),
                Self::Red => "91".to_string(),
                Self::Green => "92".to_string(),
                Self::Yellow => "93".to_string(),
                Self::Blue => "94".to_string(),
                Self::Magenta => "95".to_string(),
                Self::Cyan => "96".to_string(),
                Self::White => "97".to_string(),
                Self::Rgb { r, g, b } => format!("38;2;{r};{g};{b}"),
            }
        }

        /// SGR parameter(s) selecting this color as background.
        fn bg_params(self) -> String {
            match self {
                Self::Rgb { r, g, b } => format!("48;2;{r};{g};{b}"),
                Self::Reset => "49".to_string(),
                other => {
                    let fg: u32 = other.fg_params().parse().unwrap_or(39);
                    (fg + 10).to_string()
                },
            }
        }
    }

    /// Set the foreground color.
    #[derive(Clone, Copy, Debug)]
    pub struct SetForegroundColor(pub Color);

    impl Command for SetForegroundColor {
        fn write_ansi<W: Write>(&self, writer: &mut W) -> io::Result<()> {
            write!(writer, "\x1b[{}m", self.0.fg_params())
        }
    }

    /// Set the background color.
    #[derive(Clone, Copy, Debug)]
    pub struct SetBackgroundColor(pub Color);

    impl Command for SetBackgroundColor {
        fn write_ansi<W: Write>(&self, writer: &mut W) -> io::Result<()> {
            write!(writer, "\x1b[{}m", self.0.bg_params())
        }
    }
}

impl From<crate::color::Color> for style::Color {
    fn from(color: crate::color::Color) -> Self {
        use crate::color::Color as C;
        match color {
            C::Reset => Self::Reset,
            C::Black => Self::Black,
            C::DarkGrey => Self::DarkGrey,
            C::Red => Self::Red,
            C::DarkRed => Self::DarkRed,
            C::Green => Self::Green,
            C::DarkGreen => Self::DarkGreen,
            C::Yellow => Self::Yellow,
            C::DarkYellow => Self::DarkYellow,
            C::Blue => Self::Blue,
            C::DarkBlue => Self::DarkBlue,
            C::Magenta => Self::Magenta,
            C::DarkMagenta => Self::DarkMagenta,
            C::Cyan => Self::Cyan,
            C::DarkCyan => Self::DarkCyan,
            C::White => Self::White,
            C::Grey => Self::Grey,
        }
    }
}

pub mod terminal {
    use super::{Command, Write, io};

    /// What part of the terminal to clear.
    #[derive(Clone, Copy, Debug)]
    pub enum ClearType {
        All,
    }

    /// Clear (part of) the terminal.
    #[derive(Clone, Copy, Debug)]
    pub struct Clear(pub ClearType);

    impl Command for Clear {
        fn write_ansi<W: Write>(&self, writer: &mut W) -> io::Result<()> {
            match self.0 {
                ClearType::All => write!(writer, "\x1b[2J"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::cursor::MoveTo;
    use super::style::{Color, SetBackgroundColor, SetForegroundColor};
    use super::terminal::{Clear, ClearType};
    use super::QueueableCommand;

    #[test]
    fn shim_emits_crossterm_shaped_escapes() {
        let mut buf: Vec<u8> = Vec::new();
        buf.queue(Clear(ClearType::All)).unwrap();
        buf.queue(MoveTo(3, 4)).unwrap();
        buf.queue(SetForegroundColor(Color::Cyan)).unwrap();
        buf.queue(SetForegroundColor(Color::Rgb { r: 1, g: 2, b: 3 }))
            .unwrap();
        buf.queue(SetBackgroundColor(Color::DarkGrey)).unwrap();
        buf.queue(SetForegroundColor(Color::Reset)).unwrap();
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "\x1b[2J\x1b[5;4H\x1b[96m\x1b[38;2;1;2;3m\x1b[100m\x1b[39m"
        );
    }
}
