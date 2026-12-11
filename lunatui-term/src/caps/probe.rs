// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::io;
use std::ops::Range;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::time::Instant;

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::Errno;
use rustix::termios::OptionalActions;
use rustix::termios::{Termios, isatty, tcgetattr, tcsetattr};

use super::parse::{cursor_position_reply, from_replies, has_device_attributes};
use super::{
    CellPixels, GraphicsProtocol, Multiplexer, PROBE_BUDGET, ProbeEnv, ProbeReply, QUERIES,
};

/// Writes [`QUERIES`] to `fd`, reads until it can select a pixel layer or reaches [`PROBE_BUDGET`], and enables mode 2027 when it is reset.
///
/// On a terminal, local echo is cleared for the probe and restored before this returns.
/// A timeout is not an error: [`ProbeReply::saw_device_attributes`] is false.
///
/// # Errors
///
/// Returns an error when the write, the read, or restoring the terminal mode fails.
pub fn probe_fd(fd: BorrowedFd<'_>, env: &ProbeEnv) -> io::Result<ProbeReply> {
    let saved = prepare(fd)?;
    let result = nonblocking(fd, || exchange(fd, env));
    match (result, restore(fd, saved.as_ref())) {
        (Ok(reply), Ok(())) => Ok(reply),
        (Err(err), _) | (Ok(_), Err(err)) => Err(err),
    }
}

pub(crate) fn probe_vector(
    fd: BorrowedFd<'_>,
    query: &[u8],
    find_reply: impl Fn(&[u8]) -> Option<Range<usize>>,
) -> io::Result<(bool, Vec<u8>)> {
    nonblocking(fd, || {
        write_all(fd, b"\x1b[6n")?;
        let mut pending = collect(fd, |bytes| cursor_position_reply(bytes).is_some())?;
        let Some(barrier) = cursor_position_reply(&pending) else {
            return Ok((false, pending));
        };
        pending.drain(barrier);
        write_all(fd, query)?;
        let mut bytes = collect(fd, |buf| find_reply(buf).is_some())?;
        let reply =
            find_reply(&bytes).filter(|range| range.start < range.end && range.end <= bytes.len());
        let supported = reply.is_some();
        if let Some(reply) = reply {
            bytes.drain(reply);
        }
        pending.extend(bytes);
        Ok((supported, pending))
    })
}

fn nonblocking<T>(fd: BorrowedFd<'_>, exchange: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    let flags = fcntl_getfl(fd)?;
    let result = fcntl_setfl(fd, flags | OFlags::NONBLOCK)
        .map_err(io::Error::from)
        .and_then(|()| exchange());
    match (result, fcntl_setfl(fd, flags).map_err(io::Error::from)) {
        (Ok(reply), Ok(())) => Ok(reply),
        (Err(err), _) | (Ok(_), Err(err)) => Err(err),
    }
}

fn prepare(fd: BorrowedFd<'_>) -> io::Result<Option<Termios>> {
    if !isatty(fd) {
        return Ok(None);
    }
    let saved = tcgetattr(fd)?;
    let mut raw = saved.clone();
    raw.make_raw();
    tcsetattr(fd, OptionalActions::Now, &raw)?;
    Ok(Some(saved))
}

fn restore(fd: BorrowedFd<'_>, saved: Option<&Termios>) -> io::Result<()> {
    let Some(saved) = saved else {
        return Ok(());
    };
    tcsetattr(fd, OptionalActions::Now, saved)?;
    Ok(())
}

fn exchange(fd: BorrowedFd<'_>, env: &ProbeEnv) -> io::Result<ProbeReply> {
    const KITTY_QUERY: &[u8] = b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";
    if env.multiplexer == Multiplexer::Tmux
        && let Some(at) = QUERIES
            .windows(KITTY_QUERY.len())
            .position(|window| window == KITTY_QUERY)
    {
        write_all(fd, &QUERIES[..at])?;
        write_all(fd, &QUERIES[at + KITTY_QUERY.len()..])?;
    } else {
        write_all(fd, QUERIES)?;
    }
    let buf = collect(fd, |buf| {
        has_pixel_layer_capabilities(&from_replies(env, buf))
    })?;
    finish(fd, env, &buf)
}

fn collect(fd: BorrowedFd<'_>, complete: impl Fn(&[u8]) -> bool) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 256];
    let start = Instant::now();
    loop {
        if complete(&buf) || buf.len() >= 65_536 {
            return Ok(buf);
        }
        let left = PROBE_BUDGET.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Ok(buf);
        }
        let millis = i32::try_from(left.as_millis()).unwrap_or(i32::MAX);
        match wait_read(fd, millis)? {
            Wait::Timeout => return Ok(buf),
            Wait::Ready => match read_some(fd, &mut tmp) {
                Ok(Read::Eof) => return Ok(buf),
                Ok(Read::Bytes(n)) => buf.extend_from_slice(&tmp[..n]),
                Ok(Read::Again) => {}
                Err(error)
                    if error.kind() == io::ErrorKind::ConnectionReset
                        && has_device_attributes(&buf) =>
                {
                    return Ok(buf);
                }
                Err(error) => return Err(error),
            },
            Wait::Interrupted => {}
        }
    }
}

fn has_pixel_layer_capabilities(reply: &ProbeReply) -> bool {
    reply.saw_device_attributes
        && matches!(
            reply.caps.protocols.graphics,
            GraphicsProtocol::Kitty | GraphicsProtocol::Iterm2 | GraphicsProtocol::Sixel
        )
        && reply.caps.cell_pixels.is_some()
}

fn finish(fd: BorrowedFd<'_>, env: &ProbeEnv, buf: &[u8]) -> io::Result<ProbeReply> {
    let mut reply = from_replies(env, buf);
    if env.multiplexer == Multiplexer::Tmux
        && let Some(cell) = tmux_kitty_cell_pixels()
    {
        reply.caps.cell_pixels = Some(cell);
        reply.caps.protocols.graphics = GraphicsProtocol::Kitty;
        reply.caps.protocols.raster.kitty_placeholders = true;
    }
    if let Some(enable) = reply.caps.grapheme_enable() {
        write_all(fd, enable)?;
    }
    Ok(reply)
}

fn tmux_kitty_cell_pixels() -> Option<CellPixels> {
    let pane = std::env::var_os("TMUX_PANE")?;
    let report = std::process::Command::new("tmux")
        .args(["display-message", "-p", "-t"])
        .arg(pane)
        .arg("#{allow-passthrough}|#{client_termname}|#{client_termtype}|#{window_cell_width}|#{window_cell_height}")
        .output()
        .ok()?;
    if !report.status.success() {
        return None;
    }
    tmux_kitty_client(std::str::from_utf8(&report.stdout).ok()?)
}

fn tmux_kitty_client(report: &str) -> Option<CellPixels> {
    let mut fields = report.trim().split('|');
    if !matches!(fields.next(), Some("on" | "all" | "1" | "2")) {
        return None;
    }
    let term = fields.next()?;
    let identity = fields.next()?.to_ascii_lowercase();
    let cell = CellPixels::new(fields.next()?.parse().ok()?, fields.next()?.parse().ok()?)?;
    let (version, minimum) = if term == "xterm-ghostty" {
        (identity.strip_prefix("ghostty")?, (1, 4))
    } else {
        (identity.strip_prefix("kitty")?, (0, 28))
    };
    let mut numbers = version.trim_start_matches([' ', '(']).split('.');
    let major = numbers.next()?.parse::<u16>().ok()?;
    let minor = numbers.next()?.trim_end_matches(')').parse::<u16>().ok()?;
    ((major, minor) >= minimum).then_some(cell)
}

fn write_all(fd: BorrowedFd<'_>, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        match rustix::io::write(fd, bytes) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "capability probe write returned no bytes",
                ));
            }
            Ok(n) => bytes = &bytes[n..],
            Err(Errno::INTR) => {}
            Err(err) => return Err(err.into()),
        }
    }
    Ok(())
}

enum Read {
    Bytes(usize),
    Again,
    Eof,
}

fn read_some(fd: BorrowedFd<'_>, buf: &mut [u8]) -> io::Result<Read> {
    match rustix::io::read(fd, buf) {
        Ok(0) => Ok(Read::Eof),
        Ok(n) => Ok(Read::Bytes(n)),
        Err(Errno::INTR | Errno::AGAIN) => Ok(Read::Again),
        Err(err) => Err(err.into()),
    }
}

enum Wait {
    Ready,
    Timeout,
    Interrupted,
}

fn wait_read(fd: BorrowedFd<'_>, timeout_ms: i32) -> io::Result<Wait> {
    let mut poll_fd = libc::pollfd {
        fd: fd.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let ready = {
        // SAFETY: `poll_fd` refers to an open descriptor and lives for this call. `nfds` is 1.
        unsafe { libc::poll(&raw mut poll_fd, 1, timeout_ms) }
    };
    if ready < 0 {
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::Interrupted {
            return Ok(Wait::Interrupted);
        }
        return Err(err);
    }
    if ready == 0 {
        Ok(Wait::Timeout)
    } else {
        Ok(Wait::Ready)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Read, Write};
    use std::os::fd::AsFd;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    use super::{has_pixel_layer_capabilities, probe_vector, tmux_kitty_client};
    use crate::caps::ProbeEnv;
    use crate::caps::parse::from_replies;

    #[test]
    fn tmux_requires_passthrough_and_a_placeholder_capable_client() {
        for (report, supported) in [
            ("on|xterm-kitty|kitty(0.49.2)|10|19", true),
            ("2|xterm-ghostty|Ghostty 1.4.0|10|19", true),
            ("on|xterm-ghostty|Ghostty 1.3.1|10|19", false),
            ("on|xterm-kitty|kitty(0.27.0)|10|19", false),
            ("off|xterm-kitty|kitty(0.49.2)|10|19", false),
            ("on|screen|", false),
            ("on|xterm-256color|WezTerm 202509|10|19", false),
            ("on|xterm-kitty|kitty(0.49.2)|0|19", false),
        ] {
            assert_eq!(tmux_kitty_client(report).is_some(), supported, "{report}");
        }
    }

    #[test]
    fn pixel_mode_probe_finishes_on_graphics_and_cell_replies_without_background() {
        let env = ProbeEnv::default().term("xterm-256color");
        let reply = from_replies(&env, b"\x1b_Gi=31;OK\x1b\\\x1b[6;16;8t\x1b[?62c");

        assert!(reply.saw_device_attributes);
        assert!(reply.caps.background_rgb.is_none());
        assert!(has_pixel_layer_capabilities(&reply));
    }

    #[test]
    fn pixel_mode_probe_still_requires_graphics_and_cell_replies() {
        let env = ProbeEnv::default().term("xterm-256color");
        let no_cell = from_replies(&env, b"\x1b_Gi=31;OK\x1b\\\x1b[?62c");
        let no_graphics = from_replies(&env, b"\x1b[6;16;8t\x1b[?62c");

        assert!(!has_pixel_layer_capabilities(&no_cell));
        assert!(!has_pixel_layer_capabilities(&no_graphics));
    }

    #[test]
    fn vector_query_waits_for_the_screen_barrier_and_only_removes_its_reply() -> io::Result<()> {
        let (client, mut terminal) = UnixStream::pair()?;
        terminal.set_read_timeout(Some(Duration::from_secs(1)))?;
        std::thread::scope(|scope| {
            let peer = scope.spawn(|| -> io::Result<()> {
                let mut barrier = [0; 4];
                terminal.read_exact(&mut barrier)?;
                assert_eq!(&barrier, b"\x1b[6n");
                terminal.write_all(b"p\x1b[1;1R")?;
                let mut query = [0; 2];
                terminal.read_exact(&mut query)?;
                assert_eq!(&query, b"Q!");
                terminal.write_all(b"r[VECTOR]s")?;
                Ok(())
            });
            let (supported, pending) = probe_vector(client.as_fd(), b"Q!", |bytes| {
                bytes
                    .windows(8)
                    .position(|part| part == b"[VECTOR]")
                    .map(|start| start..start + 8)
            })?;
            assert!(supported);
            assert_eq!(pending, b"prs");
            peer.join()
                .map_err(|_| io::Error::other("probe peer panicked"))??;
            Ok(())
        })
    }
}
